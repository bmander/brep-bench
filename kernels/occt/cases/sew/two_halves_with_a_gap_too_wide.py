"""Try the same native sewing at the same tolerance, across a wider gap."""
from bench import other_case


def build():
    return other_case("sew/two-halves-with-a-gap").sew_halves(2.5e-6)
