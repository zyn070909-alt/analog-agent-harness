"""Draw the SMIC55 basic opamp in a dedicated, already running Virtuoso CIW."""

import argparse
from contextlib import contextmanager
from dataclasses import asdict
from decimal import Decimal
import json
import re
import socket
import subprocess
import time

from virtuoso_bridge import VirtuosoClient
from virtuoso_bridge.virtuoso.schematic.ops import (
    schematic_create_inst_by_master_name,
    schematic_create_pin,
    schematic_create_wire,
    schematic_create_net_stub,
    schematic_create_wire_label,
)
from virtuoso_bridge.virtuoso.skill_output import parse_sexpr

HOST = "RFRLSERVER5"
PROFILE = "analog_harness_s5"
PROJECT = "/home/RFRL26/derived_runs/analog_harness_s5_rust_validation.J6BzPKZy"
LIBRARY_PREFIX = "AnalogHarnessOpamp"
PLACEMENT = {
    "MP1": (0.25, 3.25, "MY"),
    "MP2": (3.75, 3.25, "R0"),
    "MN1": (-0.25, 1.25, "R0"),
    "MN2": (4.25, 1.25, "MY"),
    "MNTAIL": (1.75, -1, "R0"),
    "MNREF": (-2.25, -1, "R0"),
}
SSH = ["ssh", "-o", "BatchMode=yes", "-o", "ControlPath=none"]
PORT_PLACEMENT = {
    "vinp": (-1.75, 1.25, "R0"),
    "vinn": (5.75, 1.25, "MY"),
    "vout": (5.75, 2.25, "R0"),
    "vdd": (2, 4.5, "R270"),
    "vss": (0, -2.5, "R90"),
    "ibias": (-4, -1, "R0"),
}


def evaluate(client, expression):
    result = client.execute_skill(expression)
    if result.status.value != "success" or result.errors:
        raise RuntimeError(f"Virtuoso rejected the operation: {result.errors or result.status}")
    return result.output


@contextmanager
def connect(executable):
    receipt = json.loads(subprocess.check_output(
        [executable, "--ssh", HOST, "--project", PROJECT, "sniff",
         "--bridge", "--profile", PROFILE, "--timeout", "30", "--json"],
        text=True,
    ))["bridge"]
    if (receipt["host"], receipt["user"], receipt["cds_lib"], receipt["profile"]) != (
        HOST, "RFRL26", f"{PROJECT}/cds.lib", PROFILE,
    ):
        raise RuntimeError("Bridge returned a different host, user, library table or profile")
    token = subprocess.check_output(
        [*SSH, HOST, 'cat "$HOME/.virtuoso-bridge/bridge_token"'], text=True, timeout=15,
    ).strip()
    with socket.socket() as listener:
        listener.bind(("127.0.0.1", 0))
        port = listener.getsockname()[1]
    with subprocess.Popen(
        [*SSH, "-o", "ExitOnForwardFailure=yes", "-NT", "-L",
         f"127.0.0.1:{port}:127.0.0.1:{receipt['daemon_port']}", HOST]
    ) as tunnel:
        try:
            deadline = time.monotonic() + 15
            while True:
                if tunnel.poll() is not None:
                    raise RuntimeError("Could not start the Bridge SSH forward")
                try:
                    with socket.create_connection(("127.0.0.1", port), timeout=0.5):
                        break
                except OSError:
                    if time.monotonic() > deadline:
                        raise
                    time.sleep(0.1)
            with VirtuosoClient(host="127.0.0.1", port=port, daemon_token=token) as client:
                identity = parse_sexpr(evaluate(client, "list(ipcGetPid() getWorkingDir())"))
                if [str(x).rstrip("/") for x in identity] != [
                    str(receipt["ciw_pid"]), receipt["workdir"].rstrip("/"),
                ]:
                    raise RuntimeError("The authenticated CIW does not match the probe result")
                yield client, receipt
        finally:
            if tunnel.poll() is None:
                tunnel.terminate()
                tunnel.wait(timeout=5)


def draw(client, library, design):
    devices = {device["name"]: device for device in design["instances"]}
    ports = {port["name"]: port["direction"] for port in design["ports"]}
    if devices.keys() != PLACEMENT.keys() or ports.keys() != PORT_PLACEMENT.keys():
        raise ValueError("The drawing placement does not match the design instance/port names")

    masters = {}
    for name in {device["cell"] for device in devices.values()}:
        rows = parse_sexpr(evaluate(client, f'''
let((master result)
  master=dbOpenCellViewByType({json.dumps(design["pdk_library"])} {json.dumps(name)} "symbol" nil "r")
  unless(master error("Missing PDK symbol"))
  result=mapcar(lambda((term)
    list(term~>name centerBox(car(term~>pins)~>fig~>bBox))) master~>terminals)
  dbClose(master)
  result)
'''))
        masters[name] = {term: tuple(map(float, point)) for term, point in rows}

    def terminal(name, pin):
        x, y, orientation = PLACEMENT[name]
        dx, dy = masters[devices[name]["cell"]][pin]
        return round(x + (-dx if orientation == "MY" else dx), 6), round(y + dy, 6)

    def net(name, pin):
        return devices[name]["pins"][pin]

    cell = design["cell"]
    info = client.library.create(
        library, f"{PROJECT}/{library}", technology_library=design["pdk_library"],
    )
    with client.schematic.modify(library, cell) as editor:
        for name, (x, y, orientation) in PLACEMENT.items():
            editor.add(schematic_create_inst_by_master_name(
                design["pdk_library"], devices[name]["cell"], "symbol", name, x, y, orientation,
            ))
            device = devices[name]
            for parameter, value in dimensions(device).items():
                # Record explicit CDF properties, including both per-finger and total
                # width. This kit's Spectre simW refers to total width using iPar("w").
                editor.add(
                    f'let((device) device=car(setof(i cv~>instances i~>name == {json.dumps(name)})) '
                    f'dbReplaceProp(device {json.dumps(parameter)} "string" {json.dumps(value)}))'
                )
        for name, (x, y, orientation) in PORT_PLACEMENT.items():
            editor.add(schematic_create_pin(name, x, y, orientation, direction=ports[name]))

        def wire(*points):
            if any(a[0] != b[0] and a[1] != b[1] for a, b in zip(points, points[1:])):
                raise ValueError(f"Non-orthogonal drawing segment: {points}")
            editor.add(schematic_create_wire(list(points)))

        def labeled_wire(start, end, name, x, y, rotation="R0"):
            label = schematic_create_wire_label(
                x, y, name, "lowerLeft", rotation, height=0.1, wire_expr="car(drawn)",
            )
            editor.add(f'let((drawn) drawn={schematic_create_wire([start, end])} {label})')

        def stub(point, name, direction, length=0.875):
            editor.add(schematic_create_net_stub(
                name, *point, direction=direction, length=length, height=0.1, label_anchor="midpoint",
            ))

        # Load and input branches. Tie the left diode-connected load to both PMOS gates.
        wire(terminal("MP1", "D"), (0, 2.25), terminal("MN1", "D"))
        wire(terminal("MP2", "D"), (4, 2.25), terminal("MN2", "D"))
        wire((4, 2.25), PORT_PLACEMENT["vout"][:2])
        wire(terminal("MP1", "G"), (1.25, 3.25))
        labeled_wire((1.25, 3.25), terminal("MP2", "G"), net("MP1", "D"), 1.625, 3.25)
        wire((0, 2.25), (1.25, 2.25), (1.25, 3.25))
        wire(PORT_PLACEMENT["vinp"][:2], terminal("MN1", "G"))
        wire(terminal("MN2", "G"), PORT_PLACEMENT["vinn"][:2])

        # Supply and common-source bus.
        wire(terminal("MP1", "S"), (0, 4.5), (4, 4.5), terminal("MP2", "S"))
        wire((-0.75, 4.5), (0, 4.5))
        wire(terminal("MP1", "B"), (-0.75, 3.25), (-0.75, 4.5))
        wire(terminal("MP2", "B"), (4.75, 3.25), (4.75, 4.5), (4, 4.5))
        wire(terminal("MN1", "S"), (0, 0.25))
        labeled_wire((0, 0.25), (2, 0.25), net("MNTAIL", "D"), 0.5, 0.25)
        wire((2, 0.25), (4, 0.25), terminal("MN2", "S"))
        wire((2, 0.25), terminal("MNTAIL", "D"))
        stub(terminal("MN1", "B"), net("MN1", "B"), "right")
        stub(terminal("MN2", "B"), net("MN2", "B"), "left")

        # Bias reference and tail return use a labeled bias connection.
        wire(terminal("MNREF", "D"), (-2, -0.25), (-3.125, -0.25),
             (-3.125, -1), terminal("MNREF", "G"))
        wire(PORT_PLACEMENT["ibias"][:2], (-3.125, -1))
        stub(terminal("MNTAIL", "G"), net("MNTAIL", "G"), "left")
        wire(terminal("MNREF", "S"), (-2, -2.5), (2, -2.5), terminal("MNTAIL", "S"))
        wire(terminal("MNREF", "B"), (-1.25, -1), (-1.25, -2.5))
        wire(terminal("MNTAIL", "B"), (2.75, -1), (2.75, -2.5), (2, -2.5))

    diagnostics = client.schematic.check_and_save(library, cell)
    if not diagnostics.ok or diagnostics.check_warning_count:
        raise RuntimeError(f"OA Check and Save failed: {diagnostics}")
    return {"library": asdict(info), "check": asdict(diagnostics)}


def quantity(value):
    scalar = re.fullmatch(r"([+-]?\d+(?:\.\d+)?(?:[eE][+-]?\d+)?)([unp]?)", str(value))
    if not scalar:
        raise ValueError(f"Unsupported engineering value: {value!r}")
    number, unit = scalar.groups()
    return Decimal(number).scaleb({"": 0, "u": -6, "n": -9, "p": -12}[unit])


def dimensions(device):
    return {
        "w": f'{Decimal(str(device["w_um"])) * device["fingers"]:f}u',
        "fw": f'{device["w_um"]:g}u',
        "l": f'{device["l_um"]:g}u',
        "fingers": str(device["fingers"]),
        "m": str(device["m"]),
    }


def compare(payload, design, netlist):
    ports = {port["name"]: port["direction"] for port in design["ports"]}
    if ports != {name: pin["direction"] for name, pin in payload["pins"].items()}:
        raise ValueError("OA port names/directions differ from the run definition")
    for name, pin in payload["pins"].items():
        if pin["net"] != name:
            raise ValueError(f"OA port {name} is connected to {pin['net']}")
    devices = {device["name"]: device for device in design["instances"]}
    instances = {instance["name"]: instance for instance in payload["instances"]}
    if devices.keys() != instances.keys():
        raise ValueError("OA instance names differ from the run definition")
    lines = {line.split()[0]: line for line in netlist.splitlines() if line.split()}
    for name, device in devices.items():
        readback = instances[name]
        cdf = readback["param_evidence"]["cdf"]
        nets = readback["terms"]
        if (readback["lib"], readback["cell"], cdf["model"], nets) != (
            design["pdk_library"], device["cell"], device["cell"], device["pins"],
        ):
            raise ValueError(f"OA master, model or D/G/S/B mismatch for {name}")
        for parameter, value in dimensions(device).items():
            if quantity(cdf[parameter]) != quantity(value):
                raise ValueError(f"OA CDF dimension mismatch for {name}.{parameter}")
        match = re.fullmatch(r"\S+ \(([^)]+)\) (\S+) (.+)", lines[name])
        if not match:
            raise ValueError(f"No inspectable Spectre instance line for {name}")
        raw_nodes, model, raw_parameters = match.groups()
        nodes = [("vss" if node == "0" else node) for node in raw_nodes.split()]
        if nodes != [nets[term] for term in "DGSB"] or model != cdf["model"]:
            raise ValueError(f"Spectre model or D/G/S/B mismatch for {name}")
        parameters = dict(item.split("=", 1) for item in raw_parameters.split())
        for run_name, cdf_name in {"w": "fw", "l": "l", "nf": "fingers", "m": "m"}.items():
            if quantity(parameters[run_name]) != quantity(cdf[cdf_name]):
                raise ValueError(f"Spectre parameter mismatch for {name}.{run_name}")
    return {"ports": len(ports), "devices": len(devices), "device_terminals": 4 * len(devices)}


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("action", choices=["create", "read"])
    parser.add_argument("--harness", default="target/debug/ic-agent")
    parser.add_argument("--suffix", default="S5Basic")
    parser.add_argument("--run", required=True, help="S5 run name basic-opamp.XXXXXXXX")
    args = parser.parse_args()
    if re.fullmatch(r"[A-Za-z0-9_]{1,24}", args.suffix) is None:
        parser.error("library suffix must contain 1 to 24 ASCII letters, digits or underscores")
    if re.fullmatch(r"basic-opamp\.[A-Za-z0-9]{8}", args.run) is None:
        parser.error("use the basic-opamp.XXXXXXXX run name returned by design_opamp")
    library = LIBRARY_PREFIX + args.suffix
    run = f"{PROJECT}/{args.run}"
    design = json.loads(subprocess.check_output([*SSH, HOST, "cat", f"{run}/design.json"], text=True))
    netlist = subprocess.check_output([*SSH, HOST, "cat", f"{run}/input.scs"], text=True)
    with connect(args.harness) as (client, receipt):
        if args.action == "create":
            payload = draw(client, library, design)
        else:
            payload = {}
        readback = client.schematic.read(
            library, design["cell"], include_positions=True, include_param_evidence=True,
        )
        comparison = compare(readback, design, netlist)
        if args.action == "create":
            evaluate(
                client,
                f'deOpenCellView({json.dumps(library)} {json.dumps(design["cell"])} "schematic" "schematic" nil "r")',
            )
        print(json.dumps(
            {"bridge": receipt, "spectre_run": run, "comparison": comparison, **payload, **readback},
            indent=2, default=str,
        ))


if __name__ == "__main__":
    main()
