"""Feature extraction, candidate construction, and the frozen 63b27b3 baseline."""
from itertools import combinations

import numpy as np

FEATURES = 8
D, G, S, B = range(4)
RAILS = set("0 gnd ground vss vdd vcc vee vdda vssa avdd avss dvdd dvss agnd dgnd".split())


def normalize(rows):
    norm = np.linalg.norm(rows, axis=-1, keepdims=True)
    return rows / np.where(norm > 0., norm, 1.)


def disjoint(pairs, scores, threshold, roles=None):
    eligible = [i for i, score in enumerate(scores) if score >= threshold]
    eligible.sort(key=lambda i: (0 if roles is None else roles[i], -scores[i], *pairs[i]))
    used = set()
    selected = set()
    for i in eligible:
        a, b = pairs[i]
        if a not in used and b not in used:
            selected.add((a, b))
            used.update((a, b))
    return selected


class Graph:
    def __init__(self, record):
        self.record = record
        self.names = [device[0] for device in record["devices"]]
        self.models = [device[2].lower() for device in record["devices"]]
        self.sizes = [device[3:] for device in record["devices"]]
        self.nets = list(dict.fromkeys(net for device in record["devices"] for net in device[1]))
        ids = {net: i for i, net in enumerate(self.nets)}
        self.pins = np.array([[ids[net] for net in device[1]] for device in record["devices"]])
        self.degrees = np.column_stack([np.bincount(column, minlength=len(ids))
                                        for column in self.pins.T])
        d, g, s, b = self.degrees.T
        self.rails = (b > 0) & (d == 0) & (g == 0)
        self.legacy_rails = ((b > 0) & (s > 0) & (d == 0) & (g == 0)) | np.array([
            net.rstrip("!").lower() in RAILS for net in self.nets
        ])
        self.diode = self.pins[:, D] == self.pins[:, G]
        self.pairs = np.array([
            (a, b) for a, b in combinations(range(len(self.names)), 2) if self.compatible(a, b)
        ], dtype=int).reshape(-1, 2)
        target_pairs = {frozenset((a, b)) for a, b, _ in record["pairs"]}
        self.target_pairs = {(a, b) for a, b in combinations(range(len(self.names)), 2)
                             if frozenset((self.names[a], self.names[b])) in target_pairs}
        self.pair_target = np.array([tuple(pair) in self.target_pairs for pair in self.pairs])
        self.net_target = np.array([record["net_labels"][net] for net in self.nets])

    def compatible(self, a, b):
        def close(x, y):
            if x is None or y is None:
                return x is y
            return abs(x - y) <= 0.05 * max(x, y)

        return (self.models[a] == self.models[b]
                and not np.array_equal(self.pins[a], self.pins[b])
                and all(close(x, y) for x, y in zip(self.sizes[a], self.sizes[b])))

    def features(self, rails):
        def log_size(x):
            return np.clip(np.log10(x), -4., 4.) * 0.25 if x is not None else 0.

        dev = [[1., 0., model.startswith(("nmos", "n12", "nfet")),
                model.startswith(("pmos", "p12", "pfet")), log_size(size[0]),
                log_size(size[1]), 0.35 * diode, 0.35 * rails[pins[S]]]
               for model, size, diode, pins in zip(self.models, self.sizes, self.diode, self.pins)]
        net = np.column_stack([np.zeros(len(rails)), np.ones(len(rails)),
                               np.log1p(self.degrees), rails, np.zeros(len(rails))])
        return normalize(np.array(dev)), normalize(net)

    def pair_context(self):
        a, b = self.pairs.T
        left, right = self.pins[a], self.pins[b]
        ld, rd = self.diode[a].astype(float), self.diode[b].astype(float)
        return np.column_stack([
            left == right, ld + rd, ld * rd,
            self.rails[left[:, S]].astype(float) + self.rails[right[:, S]],
            self.rails[left[:, G]].astype(float) + self.rails[right[:, G]],
            (left[:, D] == right[:, G]) & (right[:, D] == left[:, G]),
            np.all(self.degrees[left[:, D]] == self.degrees[right[:, D]], axis=1),
        ])


def heuristic(graph):
    """Faithful replay of the fixed Rust model, including greedy role priority."""
    device, net = graph.features(graph.legacy_rails)
    columns = np.arange(FEATURES)

    def project(previous, neighbors, layer):
        score = 1.25 * previous + 0.15 * previous[:, (columns + 1) % FEATURES]
        for port, gain in enumerate((.55, .70, .45, .25)):
            current = neighbors[:, port]
            score += gain * (.65 * current + .35 * current[:, (columns + port + layer + 1) % FEATURES])
        return normalize(np.tanh(score))

    for layer in range(3):
        neighbors = np.zeros((len(net), 4, FEATURES))
        for port, column in enumerate(graph.pins.T):
            np.add.at(neighbors[:, port], column, device / graph.degrees[column, port, None])
        device, net = project(device, net[graph.pins], layer), project(net, neighbors, layer)

    pairs, scores, roles = [], [], []
    rails = graph.legacy_rails
    for a, b in graph.pairs:
        left, right = graph.pins[a], graph.pins[b]
        diode_a, diode_b = graph.diode[[a, b]]
        if left[S] != right[S] or left[B] != right[B] or left[D] == right[D]:
            continue
        if left[G] == right[G] and diode_a != diode_b and not rails[left[G]]:
            role = 1
        elif (left[G] != right[G] and not rails[left[S]] and not diode_a and not diode_b
              and not rails[left[G]] and not rails[right[G]]):
            role = 0
        elif not diode_a and not diode_b:
            role = 2
        else:
            continue
        pairs.append((a, b))
        scores.append(np.clip(device[a] @ device[b], -1., 1.))
        roles.append(role)

    d, g, s, _ = graph.degrees.T
    base = np.select([rails, (d > 0) & (g > 0), g > 0, d >= 2, (d > 0) & (s == 0)],
                     [0., .77, .68, .64, .62], default=.33)
    similarities = np.maximum(0., np.minimum(1., (net[graph.pins] * device[:, None]).sum(axis=2)))
    total = np.bincount(graph.pins.ravel(), similarities.ravel(), minlength=len(net))
    risks = np.minimum(1., base * (1. + .20 * total / graph.degrees.sum(axis=1)))
    return disjoint(pairs, scores, .80, roles), risks >= .60
