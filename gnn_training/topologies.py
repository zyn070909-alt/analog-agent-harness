"""Flat CMOS schematics with hand-annotated layout intent.

MOS rows are instance, polarity, D, G, S, W and L in micrometers.
Body connects to vss or vdd by polarity. Passive/bias rows use SPICE syntax.
Pairs carry d (differential), m (mirror), or s (other intentional symmetry).
Only nets represented by at least one MOS pin are labeled.
"""
from dataclasses import dataclass
from pathlib import Path


ROOT = Path(__file__).resolve().parents[1]
ROLES = {"d": "differential_pair", "m": "current_mirror", "s": "matched_pair"}


@dataclass(frozen=True)
class Circuit:
    name: str
    split: str
    devices: tuple
    sensitive: tuple
    pairs: tuple
    passives: tuple
    source: str | None = None


def annotations(text):
    return tuple((a, b, ROLES[role]) for a, b, role in
                 (item.split(":") for item in text.split()))


def schematic(name, split, mos, sensitive, pairs="", passives=""):
    devices = []
    for line in mos.strip().splitlines():
        instance, kind, drain, gate, source, width, length = line.split()
        bulk = "vss" if kind == "n" else "vdd"
        devices.append(("M" + instance, (drain, gate, source, bulk),
                        kind + "mos", float(width), float(length), None, 1., 1.))
    return Circuit(name, split, tuple(devices), tuple(sensitive.split()),
                   annotations(pairs), tuple(passives.strip().splitlines()))


def archived(name, folder, sensitive, pairs):
    path = ROOT / "docs/evidence" / folder / "source.cdl"
    devices, passives = [], []
    active = False
    for line in path.read_text().splitlines():
        row = line.split()
        if not row or row[0].startswith("*"):
            continue
        if row[0].lower() == ".subckt":
            active = row[1] == name
        elif row[0].lower() == ".ends":
            active = False
        elif active and row[0].lower().startswith("m"):
            instance, *pins, model, width, length, multiplicity = row
            assert width.endswith("u") and length[-1] in "un"
            length_um = float(length[2:-1]) * (0.001 if length.endswith("n") else 1.)
            devices.append((instance, tuple(pins), model, float(width[2:-1]),
                            length_um, None, 1., float(multiplicity[2:])))
        elif active:
            passives.append(line)
    assert devices, path
    return Circuit(name, "test", tuple(devices), tuple(sensitive.split()),
                   annotations(pairs), tuple(passives), str(path.relative_to(ROOT)))


def catalog():
    train, val, test = "train", "val", "test"
    s = schematic
    return [
        s("cmos_inverter", train, """
1 n out in vss 3 .13
2 p out in vdd 6 .13
""", "in out"),
        s("diode_connected_mos", train, """
1 n sense sense vss 8 .45
""", "sense", passives="Iref vdd sense 25u"),
        s("resistive_common_source", train, """
1 n out in vss 12 .50
""", "in out", passives="RL vdd out 30k"),
        s("active_load_common_source", train, """
1 n out in vss 18 .40
2 p out vb vdd 11 .45
3 p vb vb vdd 11 .45
""", "in out vb", "M2:M3:m", "Iref vb vss 40u"),
        s("common_gate", train, """
1 n out vb in 14 .35
""", "out", passives="RL out vdd 24k"),
        s("resistive_source_follower", train, """
1 n vdd in out 18 .30
""", "in", passives="RL out vss 15k"),
        s("simple_current_mirror", train, """
1 n ref ref vss 8 .50
2 n out ref vss 8 .50
""", "ref out", "M1:M2:m", "Iref vdd ref 35u"),
        s("cascode_current_mirror", train, """
1 n a a vss 12 .55
2 n b a vss 12 .55
3 n ref ref a 10 .55
4 n out ref b 10 .55
""", "ref a out", "M1:M2:m M3:M4:m", "Iref vdd ref 30u"),
        s("wilson_current_mirror", train, """
1 n ref x vss 10 .50
2 n x x vss 10 .50
3 n out ref x 18 .40
""", "ref x out", "M1:M2:m", "Iref vdd ref 30u"),
        s("wide_swing_current_mirror", train, """
1 n a ref vss 16 .50
2 n b ref vss 16 .50
3 n ref vb a 11 .45
4 n out vb b 11 .45
""", "ref out", "M1:M2:m M3:M4:s", "Iref vdd ref 40u"),
        s("resistively_loaded_diff_pair", train, """
1 n op ip tail 20 .70
2 n on im tail 20 .70
3 n tail vb vss 10 .50
""", "ip im op on", "M1:M2:d", "RP vdd op 20k\nRN vdd on 20k"),
        s("source_degenerated_diff_pair", train, """
1 n op ip sp 15 .60
2 n on im sn 15 .60
3 n tail vb vss 8 .55
""", "ip im op on", "M1:M2:d",
          "RP vdd op 24k\nRN vdd on 24k\nRSP sp tail 1k\nRSN sn tail 1k"),
        s("transmission_gate", train, """
1 n b en a 6 .18
2 p b enb a 12 .18
""", "a b"),
        s("cross_coupled_latch", train, """
1 n q qb vss 8 .18
2 n qb q vss 8 .18
3 p q qb vdd 12 .18
4 p qb q vdd 12 .18
""", "q qb", "M1:M2:s M3:M4:s"),
        s("cmos_schmitt_trigger", train, """
1 n out in ns 8 .18
2 n ns in vss 8 .18
3 n vdd out ns 5 .18
4 p out in ps 12 .18
5 p ps in vdd 12 .18
6 p vss out ps 7 .18
""", "in out"),
        s("complementary_source_follower", train, """
1 n vdd ip out 15 .30
2 p vss im out 24 .30
3 n ip ip im 6 .35
""", "ip im"),
        s("cmos_cascode_common_source", val, """
1 n x in vss 14 .55
2 n out vc x 11 .45
3 p out vp vdd 13 .50
""", "in out"),
        s("current_starved_inverter", val, """
1 n out in nl 10 .18
2 n nl bn vss 6 .25
3 p out in pl 16 .18
4 p pl bp vdd 9 .25
""", "in out"),
        s("gilbert_mixer", val, """
1 n a rf tail 18 .40
2 n b rfb tail 18 .40
3 n tail vb vss 12 .60
4 n outp lo a 8 .30
5 n outn lob a 8 .30
6 n outn lo b 8 .30
7 n outp lob b 8 .30
""", "rf rfb lo lob outp outn", "M1:M2:d M4:M5:d M6:M7:d",
          "RP vdd outp 8k\nRN vdd outn 8k"),
        s("telescopic_cascode_ota", val, """
1 n a ip t 20 .65
2 n b im t 20 .65
3 n t bn vss 10 .55
4 n op bcn a 12 .45
5 n on bcn b 12 .45
6 p op bcp c 15 .45
7 p on bcp d 15 .45
8 p c bp vdd 16 .60
9 p d bp vdd 16 .60
""", "ip im op on", "M1:M2:d M4:M5:s M6:M7:s M8:M9:s"),
        s("symmetrical_ota", val, """
1 n ap ip t 14 .60
2 n an im t 14 .60
3 n t bn vss 9 .50
4 p ap ap vdd 17 .50
5 p ac ap vdd 17 .50
6 p an an vdd 17 .50
7 p out an vdd 17 .50
8 n ac ac vss 10 .60
9 n out ac vss 10 .60
""", "ip im ap an ac out", "M1:M2:d M4:M5:m M6:M7:m M8:M9:m"),
        archived("basic_opamp", "smic55_opamp_pex", "vinp vinn mirror vout ibias",
                 "MN1:MN2:d MP1:MP2:m MNTAIL:MNREF:m"),
        archived("miller_ota_2stage", "smic55_miller_ota", "vinp vinn mirror out1 vout ibias",
                 "MN1:MN2:d MP1:MP2:m MNTAIL:MNREF:m"),
        s("five_transistor_ota", test, """
1 n m ip tail 16 .50
2 n out im tail 16 .50
3 n tail bn vss 9 .45
4 p m m vdd 21 .50
5 p out m vdd 21 .50
""", "ip im m out", "M1:M2:d M4:M5:m"),
        s("pmos_input_ota", test, """
1 p m ip tail 23 .65
2 p out im tail 23 .65
3 p tail bp vdd 15 .50
4 n m m vss 11 .55
5 n out m vss 11 .55
""", "ip im m out", "M1:M2:d M4:M5:m"),
        s("folded_cascode_ota", test, """
1 n a ip t 19 .65
2 n b im t 19 .65
3 n t bn vss 11 .55
4 p a bp vdd 21 .55
5 p b bp vdd 21 .55
6 p op bcp a 13 .50
7 p on bcp b 13 .50
8 n op bcn c 11 .50
9 n on bcn d 11 .50
10 n c bns vss 10 .55
11 n d bns vss 10 .55
""", "ip im op on", "M1:M2:d M4:M5:s M6:M7:s M8:M9:s M10:M11:s"),
        s("two_stage_comparator", test, """
1 n x ip t 18 .25
2 n y im t 18 .25
3 n t vb vss 11 .30
4 p x x vdd 9 .25
5 p y y vdd 9 .25
6 n op x u 15 .20
7 n on y u 15 .20
8 n u vb vss 13 .30
9 p op on vdd 12 .20
10 p on op vdd 12 .20
""", "ip im x y op on", "M1:M2:d M4:M5:s M6:M7:d M9:M10:s"),
        s("strongarm_comparator", test, """
1 n a ip tail 16 .20
2 n b im tail 16 .20
3 n tail clk vss 12 .15
4 n op on a 10 .15
5 n on op b 10 .15
6 p op on vdd 14 .15
7 p on op vdd 14 .15
8 p op clk vdd 9 .15
9 p on clk vdd 9 .15
10 p a clk vdd 6 .15
11 p b clk vdd 6 .15
""", "ip im a b op on",
          "M1:M2:d M4:M5:s M6:M7:s M8:M9:s M10:M11:s"),
        s("rail_to_rail_input_stage", test, """
1 n noutp ip tn 17 .45
2 n noutn im tn 17 .45
3 n tn bn vss 10 .55
4 p poutp ip tp 24 .45
5 p poutn im tp 24 .45
6 p tp bp vdd 13 .55
""", "ip im noutp noutn poutp poutn", "M1:M2:d M4:M5:d"),
        s("bandgap_ptat_core", test, """
1 p a fb vdd 18 .55
2 p b fb vdd 18 .55
3 p out fb vdd 18 .55
4 n fa b sense 12 .55
5 n fb a sense 12 .55
6 n sense bn vss 9 .55
7 p fa fa vdd 14 .55
8 p fb fa vdd 14 .55
""", "a b out fa fb", "M1:M2:s M1:M3:s M4:M5:d M7:M8:m",
          "Q1 a a vss pnp AREA=1\nQ2 e e vss pnp AREA=8\nRPTAT b e 12k\nRREF out q 45k\nQ3 q q vss pnp AREA=1"),
    ]
