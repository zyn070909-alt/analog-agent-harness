"""Generate deterministic flat netlists and annotations from split-first schematics."""
import argparse
import itertools
import json
import math
import random
from collections import Counter, defaultdict
from pathlib import Path

from topologies import catalog

SEED = 551203
VARIANTS = {"train": 64, "val": 32, "test": 32}


def graph_signature(circuit):
    """Canonical typed MOS incidence, ignoring polarity, sizes, names and passives.

    Individualize nets only within indistinguishable color classes. A graph
    isomorphism preserves every color, and a complete assignment preserves
    exactly the four ordered MOS terminals. This also catches polarity duals.
    """
    pins = [device[1] for device in circuit.devices]
    nets = sorted({net for row in pins for net in row})
    colors = dict.fromkeys(nets, 0)
    for _ in nets:
        neighbors = defaultdict(list)
        for row in pins:
            typed_colors = tuple(colors[net] for net in row)
            for port, net in enumerate(row):
                neighbors[net].append((port, typed_colors))
        keys = {net: (colors[net], tuple(sorted(neighbors[net]))) for net in nets}
        palette = {key: index for index, key in enumerate(sorted(set(keys.values())))}
        refined = {net: palette[key] for net, key in keys.items()}
        if colors == refined:
            break
        colors = refined
    classes = defaultdict(list)
    for net in nets:
        classes[colors[net]].append(net)
    ordered = [classes[color] for color in sorted(classes)]
    return min(
        tuple(sorted(tuple(ids[net] for net in row) for row in pins))
        for ordering in itertools.product(*(itertools.permutations(group) for group in ordered))
        for ids in [{net: index for index, net in enumerate(itertools.chain.from_iterable(ordering))}]
    )


def audit_catalog(circuits):
    groups = defaultdict(list)
    for circuit in circuits:
        devices = {device[0] for device in circuit.devices}
        nets = {net for device in circuit.devices for net in device[1]}
        assert set(circuit.sensitive) <= nets, circuit.name
        pairs = {frozenset((a, b)) for a, b, _ in circuit.pairs}
        assert len(pairs) == len(circuit.pairs), circuit.name
        assert all(len(pair) == 2 and pair <= devices for pair in pairs), circuit.name
        groups[graph_signature(circuit)].append(circuit)
    for group in groups.values():
        assert len({c.split for c in group}) == 1, [c.name for c in group]
    return len(groups)


def aliases(names, prefix, rng):
    names = sorted(names)
    ids = list(range(len(names)))
    rng.shuffle(ids)
    return {name: f"{prefix}_{index:02d}" for name, index in zip(names, ids)}


def variant(circuit, rng, randomized, perturb, shuffle=True):
    records = list(circuit.devices)
    names = {row[0] for row in records}
    nets = {net for row in records for net in row[1]}
    for passive in circuit.passives:
        # XCC uses a two-terminal MOM subcircuit, Q uses three terminals.
        tokens = passive.split()
        terminals = 3 if tokens[0][0].lower() == "q" else 2
        nets.update(tokens[1:1 + terminals])
    instances = aliases(names, "M", rng) if randomized else {n: n for n in names}
    netnames = aliases(nets, "N", rng) if randomized else {n: n for n in nets}
    # Shared nominal geometries receive shared factors. Small local mismatch
    # preserves matched groups while exercising the dimensional tolerance.
    global_w, global_l = [math.exp(rng.uniform(-limit, limit)) if perturb else 1.
                          for limit in (0.20, 0.11)]
    size_factors = {}
    for _, _, model, w, l, *_ in records:
        key = model, w, l
        if key not in size_factors:
            size_factors[key] = [
                math.exp(rng.uniform(-limit, limit)) if perturb else 1.
                for limit in (0.14, 0.09)
            ]
    if randomized and shuffle:
        rng.shuffle(records)
    devices = []
    for name, pins, model, w, l, fw, nf, mult in records:
        group_w, group_l = size_factors[model, w, l]
        w, l = [float(f"{value * math.exp(rng.uniform(-0.009, 0.009) if perturb else 0):.10g}")
                for value in (w * global_w * group_w, l * global_l * group_l)]
        devices.append((instances[name], tuple(netnames[n] for n in pins),
                        model, w, l, fw, nf, mult))
    lines = [f"{name} {' '.join(pins)} {model} W={w:.10g}u L={l:.10g}u NF={nf:g} M={m:g}"
             for name, pins, model, w, l, _, nf, m in devices]
    for index, passive in enumerate(circuit.passives):
        instance, *tokens = passive.split()
        terminals = 3 if instance[0].lower() == "q" else 2
        pins = [netnames[net] for net in tokens[:terminals]]
        name = f"{instance[0]}_{index:02d}" if randomized else instance
        lines.append(" ".join([name, *pins, *tokens[terminals:]]))
    # Flatten the selected MOS scope. The archived originals themselves are
    # parsed by Rust from their existing CDL files in the parity test.
    return {
        "topology": circuit.name, "split": circuit.split,
        "naming": "randomized" if randomized else "original",
        "devices": devices, "netlist": "\n".join(lines) + "\n",
        "pairs": [(instances[a], instances[b], role) for a, b, role in circuit.pairs],
        "net_labels": {netnames[n]: n in circuit.sensitive
                       for n in sorted({pin for row in circuit.devices for pin in row[1]})},
    }


def generate(split, circuits):
    for circuit in circuits:
        if circuit.split != split:
            continue
        rng = random.Random(f"{SEED}:{circuit.name}")
        for _ in range(VARIANTS[split]):
            yield variant(circuit, rng, randomized=True, perturb=True)
        if circuit.source:
            yield variant(circuit, rng, randomized=False, perturb=False)


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("output", type=Path, help="Destination JSONL dataset")
    args = parser.parse_args()
    circuits = catalog()
    distinct = audit_catalog(circuits)
    counts = Counter()
    with args.output.open("w") as output:
        for split in VARIANTS:
            for record in generate(split, circuits):
                output.write(json.dumps(record) + "\n")
                counts[split] += 1
    print(f"{len(circuits)} schematics, {distinct} distinct polarity-blind MOS incidence graphs")
    print(dict(counts))


if __name__ == "__main__":
    main()
