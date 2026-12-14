"""Fit both GNN depths, freeze validation decisions, then score held-out circuits once."""
import argparse
import json
import random
from collections import Counter, defaultdict
from pathlib import Path

import numpy as np

from dataset import SEED, VARIANTS, audit_catalog, generate, variant
from graph import Graph, disjoint, heuristic
from model import Adam, Batch, Model
from topologies import ROOT, catalog

OUT = Path(__file__).resolve().parent
EPOCHS = 100
BATCH_SIZE = 32
LEARNING_RATE = .008


def write_json(path, data):
    path.write_text(json.dumps(data, indent=2, allow_nan=False) + "\n")


def scores(model, graphs):
    device, net, pairs, risk = model.predict(Batch(graphs))
    pair_index, net_index = 0, 0
    for graph in graphs:
        n_pairs, n_nets = len(graph.pairs), len(graph.nets)
        yield (pairs[pair_index:pair_index + n_pairs], risk[net_index:net_index + n_nets])
        pair_index += n_pairs
        net_index += n_nets


def counts(graph, pairs, risk):
    return np.array([
        [len(pairs & graph.target_pairs), len(pairs - graph.target_pairs),
         len(graph.target_pairs - pairs)],
        [np.count_nonzero(risk & graph.net_target), np.count_nonzero(risk & ~graph.net_target),
         np.count_nonzero(~risk & graph.net_target)],
    ])


def metric(values):
    tp, fp, fn = map(int, values)
    return {"tp": tp, "fp": fp, "fn": fn,
            "precision": tp / (tp + fp) if tp + fp else 0.,
            "recall": tp / (tp + fn) if tp + fn else 0.,
            "f1": 2 * tp / (2 * tp + fp + fn) if 2 * tp + fp + fn else 0.}


def classify(graph, score, thresholds):
    pairs, risk = score
    return disjoint(graph.pairs, pairs, thresholds[0]), risk >= thresholds[1]


def choose_thresholds(model, validation):
    predictions = list(scores(model, validation))
    thresholds = [.50, .50]
    best = [(-1., 0.), (-1., 0.)]
    for step in range(1, 20):
        candidate = step / 20
        totals = sum(counts(g, *classify(g, p, (candidate, candidate)))
                     for g, p in zip(validation, predictions))
        for task, total in enumerate(totals):
            key = (metric(total)["f1"], -abs(candidate - .50))
            if key > best[task]:
                best[task], thresholds[task] = key, candidate
    return thresholds


def check_gradients(graphs):
    """Central differences for one direction spanning every parameter."""
    model = Model(3, SEED)
    batch = Batch(graphs)
    value, grad = model.loss(batch, gradients=True)
    rng = np.random.default_rng(SEED + 1)
    direction = {key: rng.normal(size=param.shape) for key, param in model.params.items()}
    expected = sum((direction[key] * delta).sum() for key, delta in grad.items())
    snapshots = {key: param.copy() for key, param in model.params.items()}
    epsilon = 1.e-6
    for key, param in model.params.items():
        param[:] = snapshots[key] + epsilon * direction[key]
    plus = model.loss(batch)
    for key, param in model.params.items():
        param[:] = snapshots[key] - epsilon * direction[key]
    minus = model.loss(batch)
    assert np.isfinite(value)
    np.testing.assert_allclose((plus - minus) / (2 * epsilon), expected, rtol=1e-5, atol=1e-8)


def fit(depth, training, validation):
    model = Model(depth, SEED)
    optimizer = Adam(model.params, LEARNING_RATE)
    rng = np.random.default_rng(SEED)
    all_train, all_val = Batch(training), Batch(validation)
    history, checkpoint = [], None
    best_loss = float("inf")
    for epoch in range(1, EPOCHS + 1):
        order = rng.permutation(len(training))
        for start in range(0, len(order), BATCH_SIZE):
            batch = Batch([training[i] for i in order[start:start + BATCH_SIZE]])
            _, grads = model.loss(batch, gradients=True)
            optimizer.update(model.params, grads)
        train_loss, val_loss = model.loss(all_train), model.loss(all_val)
        history.append({"epoch": epoch, "train_loss": train_loss, "val_loss": val_loss})
        if val_loss < best_loss:
            best_loss = val_loss
            checkpoint = epoch, {key: param.copy() for key, param in model.params.items()}
    epoch, model.params = checkpoint
    thresholds = choose_thresholds(model, validation)
    print(f"{depth} layer: validation checkpoint {epoch}, loss {best_loss:.6f}, "
          f"thresholds {thresholds}", flush=True)
    return model, thresholds, {"checkpoint_epoch": epoch, "thresholds": thresholds, "loss": history}


def export(model, thresholds):
    p = model.params

    def parameters(prefix):
        return {key.removeprefix(prefix): v.tolist() for key, v in p.items() if key.startswith(prefix)}

    write_json(ROOT / "configs/gnn_weights.json", {
        "layers": [{"device": parameters(f"device_{i}_"), "net": parameters(f"net_{i}_")}
                   for i in range(model.depth)],
        "pair": parameters("pair_"), "risk": parameters("risk_"),
        "pair_threshold": thresholds[0], "risk_threshold": thresholds[1],
    })


def refs(circuits, model, thresholds):
    output = []
    for circuit in (c for c in circuits if c.source):
        original = Graph(variant(circuit, random.Random(SEED), randomized=False, perturb=False))
        renamed = Graph(variant(circuit, random.Random(SEED), randomized=True, perturb=False,
                                shuffle=False))
        batch = Batch([original])
        device, net, pairs, risk = model.predict(batch)
        chosen, sensitive = classify(original, (pairs, risk), thresholds)
        output.append({
            "subckt": circuit.name, "original_devices": original.names, "original_nets": original.nets,
            "renamed_netlist": renamed.record["netlist"], "renamed_devices": renamed.names,
            "renamed_nets": renamed.nets,
            "device_embeddings": device.tolist(), "net_embeddings": net.tolist(),
            "pair_candidates": original.pairs.tolist(), "pair_probabilities": pairs.tolist(),
            "net_risks": risk.tolist(), "chosen_pairs": [list(map(int, pair)) for pair in sorted(chosen)],
            "sensitive_nets": np.flatnonzero(sensitive).tolist(),
        })
    write_json(OUT / "parity_reference.json", output)


def evaluate(test, fitted):
    methods = {"fixed_heuristic": (heuristic(graph) for graph in test)}
    for depth, (model, thresholds, _) in fitted.items():
        predictions = list(scores(model, test))
        methods[f"gnn_{depth}_layer"] = [classify(g, p, thresholds) for g, p in zip(test, predictions)]
    result = {}
    for name, predictions in methods.items():
        totals = defaultdict(lambda: np.zeros((2, 3), dtype=int))
        for graph, (pairs, risk) in zip(test, predictions, strict=True):
            values = counts(graph, pairs, risk)
            for group in ("all", graph.record["topology"], graph.record["naming"]):
                totals[group] += values
        result[name] = {key: {"pairs": metric(pairs), "nets": metric(nets)}
                        for key, (pairs, nets) in sorted(totals.items())}
    return result


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--fit-only", action="store_true", help="Fit and export without scoring test")
    args = parser.parse_args()
    circuits = catalog()
    unique = audit_catalog(circuits)
    training = [Graph(record) for record in generate("train", circuits)]
    validation = [Graph(record) for record in generate("val", circuits)]
    check_gradients(training[:3] + [next(g for g in training if len(g.pairs))])
    fitted = {depth: fit(depth, training, validation) for depth in (1, 3)}
    model, thresholds, _ = fitted[3]
    export(model, thresholds)
    if args.fit_only:
        return
    # No test records enter fitting, checkpoint selection, or threshold selection.
    test = [Graph(record) for record in generate("test", circuits)]
    result = {
        "seed": SEED, "numpy_version": np.__version__,
        "epochs": EPOCHS, "batch_size": BATCH_SIZE, "learning_rate": LEARNING_RATE,
        "polarity_blind_topologies": unique, "variants_per_topology": VARIANTS,
        "schematics": {split: [c.name for c in circuits if c.split == split] for split in VARIANTS},
        "counts": {split: len(graphs) for split, graphs in
                   (("train", training), ("val", validation), ("test", test))},
        "test_counts_by_naming": dict(Counter(g.record["naming"] for g in test)),
        "training": {f"gnn_{depth}_layer": fit_result[2] for depth, fit_result in fitted.items()},
        "test": evaluate(test, fitted),
    }
    write_json(OUT / "results.json", result)
    refs(circuits, model, thresholds)
    for name, metrics in result["test"].items():
        print(name, metrics["all"])


if __name__ == "__main__":
    main()
