"""Float64 typed bipartite network and analytic backpropagation."""
import numpy as np

from graph import FEATURES, normalize

PAIR_INPUTS = 3 * FEATURES + 10
NET_INPUTS = 2 * FEATURES
HIDDEN = 16


def sigmoid(logit):
    return np.exp(-np.logaddexp(0., -logit))


class Batch:
    def __init__(self, graphs):
        features = [graph.features(graph.rails) for graph in graphs]
        self.device, self.net = map(np.concatenate, zip(*features))
        device_offsets = np.cumsum([0] + [len(graph.names) for graph in graphs[:-1]])
        net_offsets = np.cumsum([0] + [len(graph.nets) for graph in graphs[:-1]])
        self.pins = np.concatenate([g.pins + offset for g, offset in zip(graphs, net_offsets)])
        self.pairs = np.concatenate([g.pairs + offset for g, offset in zip(graphs, device_offsets)])
        self.context = np.concatenate([g.pair_context() for g in graphs])
        self.pair_target = np.concatenate([g.pair_target for g in graphs])
        self.net_target = np.concatenate([g.net_target for g in graphs])
        self.rails = np.concatenate([g.rails for g in graphs])
        degrees = np.concatenate([g.degrees for g in graphs])
        self.edge_weight = 1. / degrees[self.pins, np.arange(4)]

    def messages(self, device, net):
        # One net per terminal at a MOS, per-port mean at each net.
        n_inputs = np.zeros((len(net), 5, FEATURES))
        n_inputs[:, 0] = net
        for port, column in enumerate(self.pins.T):
            np.add.at(n_inputs[:, port + 1], column, device * self.edge_weight[:, port, None])
        return np.concatenate([device[:, None], net[self.pins]], axis=1), n_inputs

    def reverse_messages(self, device, net):
        dd = device[:, 0].copy()
        dn = net[:, 0].copy()
        for port, column in enumerate(self.pins.T):
            dd += net[column, port + 1] * self.edge_weight[:, port, None]
            np.add.at(dn, column, device[:, port + 1])
        return dd, dn


class Model:
    def __init__(self, depth, seed):
        self.params = {}
        rng = np.random.default_rng(seed)
        for layer in range(depth):
            for kind in ("device", "net"):
                w = rng.normal(0., .16, (5, FEATURES, FEATURES))
                w[0] += .8 * np.eye(FEATURES)
                self.params[f"{kind}_{layer}_weights"] = w
                self.params[f"{kind}_{layer}_bias"] = np.zeros(FEATURES)
        for head, inputs in (("pair", PAIR_INPUTS), ("risk", NET_INPUTS)):
            self.params[f"{head}_hidden_weights"] = rng.normal(0., 1. / np.sqrt(inputs), (inputs, HIDDEN))
            self.params[f"{head}_hidden_bias"] = np.zeros(HIDDEN)
            self.params[f"{head}_output_weights"] = rng.normal(0., .25, HIDDEN)
            self.params[f"{head}_output_bias"] = np.zeros(1)
        self.depth = depth

    def forward(self, batch):
        p = self.params
        device, net = batch.device, batch.net
        layers = []
        for layer in range(self.depth):
            d_inputs, n_inputs = batch.messages(device, net)
            cache = []
            for kind, inputs in (("device", d_inputs), ("net", n_inputs)):
                w, b = p[f"{kind}_{layer}_weights"], p[f"{kind}_{layer}_bias"]
                raw = np.tanh(inputs.reshape(-1, 5 * FEATURES) @ w.reshape(-1, FEATURES) + b)
                cache.append((inputs, raw, normalize(raw)))
            device, net = (state[2] for state in cache)
            layers.append(cache)
        a, b = batch.pairs.T
        left, right = device[a], device[b]
        pair = np.column_stack([.5 * (left + right), np.abs(left - right),
                                left * right, batch.context])
        risk = np.column_stack([net, batch.net])
        heads = {}
        for head, inputs in (("pair", pair), ("risk", risk)):
            hidden = np.tanh(inputs @ p[f"{head}_hidden_weights"] + p[f"{head}_hidden_bias"])
            logit = hidden @ p[f"{head}_output_weights"] + p[f"{head}_output_bias"]
            heads[head] = inputs, hidden, logit
        return device, net, layers, heads

    def predict(self, batch):
        device, net, _, heads = self.forward(batch)
        pairs = sigmoid(heads["pair"][2])
        risk = np.where(batch.rails, 0., sigmoid(heads["risk"][2]))
        return device, net, pairs, risk

    def loss(self, batch, gradients=False):
        device, net, layers, heads = self.forward(batch)
        p = self.params
        grad = {}
        loss = 0.
        for head, target in (("pair", batch.pair_target), ("risk", batch.net_target)):
            inputs, hidden, logit = heads[head]
            # Joint mean binary cross entropy with equal weight for both tasks.
            loss += .5 * np.sum(np.logaddexp(0., logit) - target * logit) / max(1, len(target))
            if gradients:
                delta = .5 * (sigmoid(logit) - target) / max(1, len(target))
                grad[f"{head}_output_weights"] = hidden.T @ delta
                grad[f"{head}_output_bias"] = np.array([delta.sum()])
                delta = delta[:, None] * p[f"{head}_output_weights"] * (1. - hidden ** 2)
                grad[f"{head}_hidden_weights"] = inputs.T @ delta
                grad[f"{head}_hidden_bias"] = delta.sum(axis=0)
                grad[head] = delta @ p[f"{head}_hidden_weights"].T
        if not gradients:
            return loss
        a, b = batch.pairs.T
        mean_grad, abs_grad, mul_grad, _ = np.split(grad.pop("pair"), [8, 16, 24], axis=1)
        sign = np.sign(device[a] - device[b])
        dd = np.zeros_like(device)
        np.add.at(dd, a, .5 * mean_grad + sign * abs_grad + mul_grad * device[b])
        np.add.at(dd, b, .5 * mean_grad - sign * abs_grad + mul_grad * device[a])
        dn = grad.pop("risk")[:, :FEATURES]
        for layer in reversed(range(self.depth)):
            input_grads = []
            for kind, delta, (inputs, raw, normalized) in zip(
                ("device", "net"), (dd, dn), layers[layer]
            ):
                # d(u/||u||) = (I - h hᵀ) du / ||u|| for h = u/||u||.
                norm = np.linalg.norm(raw, axis=1, keepdims=True)
                delta = (delta - normalized * (delta * normalized).sum(axis=1, keepdims=True))
                delta = delta / np.where(norm > 0., norm, 1.) * (1. - raw ** 2)
                key = f"{kind}_{layer}_weights"
                grad[key] = (inputs.reshape(-1, 5 * FEATURES).T @ delta).reshape(p[key].shape)
                grad[f"{kind}_{layer}_bias"] = delta.sum(axis=0)
                input_grads.append((delta @ p[key].reshape(-1, FEATURES).T).reshape(inputs.shape))
            dd, dn = batch.reverse_messages(*input_grads)
        return loss, grad


class Adam:
    def __init__(self, params, learning_rate):
        self.learning_rate = learning_rate
        self.step = 0
        self.mean = {key: np.zeros_like(v) for key, v in params.items()}
        self.var = {key: np.zeros_like(v) for key, v in params.items()}

    def update(self, params, grads):
        self.step += 1
        for key, param in params.items():
            grad = grads[key]
            self.mean[key] = .9 * self.mean[key] + .1 * grad
            self.var[key] = .999 * self.var[key] + .001 * grad ** 2
            mean = self.mean[key] / (1. - .9 ** self.step)
            var = self.var[key] / (1. - .999 ** self.step)
            param -= self.learning_rate * mean / (np.sqrt(var) + 1.e-8)
