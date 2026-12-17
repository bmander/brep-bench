"""Check the closed combinatorial surface before constructing STEP faces.

Run with the topology directory and clipped trace CSV. The test assumes the
loop nesting used by trim_panels. It does not test the geometry of chart
interiors, orient the shells relative to the material or certify coverage.
"""
import csv
import sys
from collections import defaultdict
from pathlib import Path

from trim_panels import read_supports, source_cycles


def read(path):
    with open(path) as f:
        yield from csv.DictReader(f)


def connected(graph, seed):
    stack = [seed]
    seen = set()
    while stack:
        i = stack.pop()
        if i not in seen:
            seen.add(i)
            stack.extend(graph[i])
    return seen


def audit(folder, traces):
    if not __debug__:
        raise RuntimeError("Topology audit requires assertions")
    curves = defaultdict(list)
    for row in read(traces):
        curves[int(row['arc'])].append(row)
    vertices = {}
    points = {}
    for row in read(folder / 'vertices.csv'):
        key = int(row['arc']), row['last'] == 'true'
        assert key not in vertices
        v = int(row['vertex'])
        point = tuple(float(row[k]) for k in 'xyz')
        assert points.setdefault(v, point) == point
        vertices[key] = v
    assert curves, 'empty sweep tracing'
    ends = {(arc, last) for arc in curves for last in (False, True)}
    missing = ends.difference(vertices)
    extra = vertices.keys() - ends
    assert not missing and not extra, (
        f'{len(missing)} unresolved trim ends, {len(extra)} unexpected ends. '
        f'First unresolved (arc, last) pairs {sorted(missing)[:8]}'
    )
    rings = defaultdict(list)
    for row in read(folder / 'wires.csv'):
        assert row['closed'] == 'true'
        rings[int(row['wire'])].append(row)
    supports = folder / 'supports.jsonl'
    if supports.is_file():
        charts = read_supports(supports)
        groups, pending = source_cycles(rings, curves, charts.angular, charts.edge_periods)
    else:
        groups, pending = source_cycles(rings, curves)
    assert not pending.difference(i for g in groups for i in g)
    parent = {i: g[0] for g in groups for i in g[1:]}
    pairs = defaultdict(list)
    links = defaultdict(lambda: defaultdict(list))

    def witness(row, at_end):
        last = (row['reversed'] == 'true') != at_end
        arc = int(row['arc'])
        p = curves[arc][-1 if last else 0]
        side = str(1 + int(row['side']))
        assert p['source' + side] == row['source']
        assert tuple(float(p[k]) for k in 'xyz') == points[vertices[arc, last]]
        return (arc, last), tuple(float(p[k + side]) for k in 'uvt')

    for i, ring in rings.items():
        # The link graph uses half-edges, so a loop back to a vertex
        # has two distinct incidences even when its 3D ends coincide.
        for x, y in zip(ring, ring[1:] + ring[:1]):
            p, a = witness(x, True)
            q, b = witness(y, False)
            v = vertices[p]
            assert v == vertices[q] and a == b and x['source'] == y['source']
            links[v][p].append(q)
            links[v][q].append(p)
            pairs[p[0]].append((parent.get(i, i), int(x['side']), p[1]))

    assert set(links) == set(points)
    assert set(pairs) == set(curves)
    for v, graph in links.items():
        assert all(len(row) == 2 for row in graph.values()), v
        assert len(connected(graph, next(iter(graph)))) == len(graph), v
    print('Vertex links', len(links), 'all single cycles')
    adj = defaultdict(list)
    for a, b in pairs.values():
        assert {a[1], b[1]} == {0, 1} and a[2] != b[2]
        adj[a[0]].append(b[0])
        adj[b[0]].append(a[0])
    print('Opposite edge uses', len(pairs))

    todo = set(adj)
    print('Faces', len(todo), 'holes', len(parent))
    while todo:
        component = connected(adj, min(todo))
        todo -= component
        edges = {e for e, (a, b) in pairs.items() if a[0] in component}
        verts = {vertices[e, x] for e in edges for x in [True, False]}
        holes = sum(j in component for j in parent.values())
        chi = len(verts) - len(edges) + len(component) - holes
        assert chi <= 2 and chi % 2 == 0
        print('component V E F holes chi', len(verts), len(edges), len(component),
              holes, chi, 'genus', 1 - chi // 2)


if __name__ == '__main__':
    audit(Path(sys.argv[1]), sys.argv[2])
