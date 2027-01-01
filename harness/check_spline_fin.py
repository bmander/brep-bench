"""Check both spline-fin roots in STEP: fillets at the equator, chamfers along the run."""
import argparse
import gzip
import math
from pathlib import Path
from tempfile import TemporaryDirectory

from OCP.BRep import BRep_Builder
from OCP.BRepBuilderAPI import BRepBuilderAPI_MakeVertex
from OCP.BRepExtrema import BRepExtrema_DistShapeShape
from OCP.IFSelect import IFSelect_RetDone
from OCP.STEPControl import STEPControl_Reader
from OCP.TopAbs import TopAbs_FACE
from OCP.TopExp import TopExp_Explorer
from OCP.TopoDS import TopoDS_Compound
from OCP.gp import gp_Pnt

WALL_RADIUS = 3.4
FEATURE_SIZE = 0.05
CHECK_TOL = 1e-6
# The outer stations approach the trims while both endpoints remain inside them.
CHAMFER_HEIGHTS = (1.012, 1.2, 1.65, 2.0, 2.35, 2.8, 2.988)


def fin(x):
    s = x - 2.5
    return 0.3 + s*(0.15 - (s-1)*(0.075 + 0.05*(s-2)))


def fin_rate(x):
    s = x - 2.5
    return -0.15*s*s + 0.15*s + 0.125


def bisect(increasing, low, high):
    if not increasing(low) <= 0 <= increasing(high):
        raise ValueError("failed to bracket a root of the reference geometry")
    for _ in range(64):
        middle = (low + high) / 2
        if increasing(middle) < 0:
            low = middle
        else:
            high = middle
    return (low + high) / 2


def fin_offset(x):
    length = math.hypot(1, fin_rate(x))
    return (x - FEATURE_SIZE*fin_rate(x)/length, fin(x) + FEATURE_SIZE/length)


def fillet_reference():
    x = bisect(lambda x: math.hypot(*fin_offset(x)) - WALL_RADIUS - FEATURE_SIZE, 3, 4)
    center = fin_offset(x)
    angle_fin = math.atan2(fin(x)-center[1], x-center[0])
    angle_wall = math.atan2(-center[1], -center[0])
    turn = math.remainder(angle_wall-angle_fin, math.tau)
    return [(center[0]+FEATURE_SIZE*math.cos(angle_fin+turn*t),
             center[1]+FEATURE_SIZE*math.sin(angle_fin+turn*t), 2.0)
            for t in (0.2, 0.5, 0.8)]


def wall_radius(z):
    return WALL_RADIUS - 0.05*abs(z-2)**3


def chamfer_reference(z0):
    """Endpoints and interior points of the ruling on the positive-y root."""
    radius = wall_radius(z0)
    root_x = bisect(lambda x: math.hypot(x, fin(x)) - radius, 3, 4)
    root_y = fin(root_x)
    root = (root_x, root_y, z0)
    # Differentiate x² + fin(x)² = radius(z)² for the root tangent (dx, dy, 1).
    slope = fin_rate(root_x)
    dr = -0.15*(z0-2)*abs(z0-2)
    dx = radius*dr/(root_x + root_y*slope)
    dy = slope*dx
    azimuth = math.atan2(root_y, root_x)

    def section_height(x, y):
        return z0 - dx*(x-root_x) - dy*(y-root_y)

    def fin_point(x):
        y = fin(x)
        return x, y, section_height(x, y)

    def wall_point(turn):
        c, s = math.cos(azimuth+turn), math.sin(azimuth+turn)

        def section_error(z):
            r = wall_radius(z)
            return z - section_height(r*c, r*s)

        z = bisect(section_error, z0-FEATURE_SIZE, z0+FEATURE_SIZE)
        r = wall_radius(z)
        return r*c, r*s, z

    def chord_error(point):
        return math.dist(point, root) - FEATURE_SIZE

    fin_x = bisect(lambda x: chord_error(fin_point(x)), root_x, root_x+FEATURE_SIZE)
    wall_turn = bisect(lambda turn: chord_error(wall_point(turn)), 0, 2*FEATURE_SIZE/radius)
    a, b = wall_point(wall_turn), fin_point(fin_x)
    if not all(1 < point[2] < 3 for point in (a, b)):
        raise ValueError(f"reference ruling at root z={z0:g} extends past a trim")
    return [tuple(x + t*(y-x) for x, y in zip(a, b)) for t in (0, 0.2, 0.5, 0.8, 1)]


def boundary(path):
    reader = STEPControl_Reader()
    with TemporaryDirectory() as temp:
        if path.suffix == '.gz':
            unpacked = Path(temp, 'result.step')
            unpacked.write_bytes(gzip.decompress(path.read_bytes()))
            path = unpacked
        if reader.ReadFile(str(path)) != IFSelect_RetDone or not reader.TransferRoots():
            raise ValueError(f"cannot read the STEP boundary in {path}")
    faces = TopExp_Explorer(reader.OneShape(), TopAbs_FACE)
    if not faces.More():
        raise ValueError(f"no faces in {path}")
    # Distance to the face compound measures to the boundary even for points inside.
    builder = BRep_Builder()
    shell = TopoDS_Compound()
    builder.MakeCompound(shell)
    while faces.More():
        builder.Add(shell, faces.Current())
        faces.Next()
    return shell


def measure(shape, points):
    for point in points:
        vertex = BRepBuilderAPI_MakeVertex(gp_Pnt(*point)).Vertex()
        distance = BRepExtrema_DistShapeShape(vertex, shape)
        if not distance.IsDone():
            raise ValueError(f"no distance to the STEP boundary at {point}")
        yield distance.Value()


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('feature', choices=('fillet', 'chamfer'))
    parser.add_argument('step', type=Path)
    args = parser.parse_args()
    shape = boundary(args.step)
    if args.feature == 'chamfer':
        sections = [(z, chamfer_reference(z)) for z in CHAMFER_HEIGHTS]
    else:
        sections = [(2.0, fillet_reference())]
    residuals = [0.0, 0.0]
    for z, points in sections:
        errors = [max(measure(shape, ((x, sign*y, h) for x, y, h in points))) for sign in (-1, 1)]
        if args.feature == 'chamfer':
            print(f'root z={z:g}: max errors {errors[0]:.8g}, {errors[1]:.8g}')
        residuals = [max(old, new) for old, new in zip(residuals, errors)]
    print(f'{args.step.name}: max errors {residuals[0]:.8g}, {residuals[1]:.8g}; '
          f'tolerance {CHECK_TOL:g}')
    raise SystemExit(int(max(residuals) > CHECK_TOL))


if __name__ == '__main__':
    main()
