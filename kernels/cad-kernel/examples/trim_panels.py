"""Audit individual trim loops as STEP panels. Does not create a solid.
Usage: python trim_panels.py topology_dir traces.csv panels.step
Requires cadquery-ocp, numpy and scipy.
"""
import csv
import json
import sys
from collections import Counter, defaultdict
from pathlib import Path

import numpy as np
from scipy.interpolate import make_interp_spline
from OCP.BRep import BRep_Builder
from OCP.BRepBuilderAPI import (BRepBuilderAPI_MakeEdge, BRepBuilderAPI_MakeFace,
                                BRepBuilderAPI_MakeWire)
from OCP.BRepCheck import BRepCheck_Analyzer
from OCP.BRepLib import BRepLib
from OCP.Geom import (Geom_BSplineSurface, Geom_Plane, Geom_CylindricalSurface,
                      Geom_ConicalSurface, Geom_SphericalSurface, Geom_ToroidalSurface)
from OCP.Geom2d import Geom2d_BSplineCurve
from OCP.gp import gp_Ax3, gp_Dir, gp_Pnt, gp_Pnt2d
from OCP.IFSelect import IFSelect_RetDone
from OCP.STEPControl import STEPControl_Reader, STEPControl_Writer, STEPControl_AsIs
from OCP.TColgp import TColgp_Array1OfPnt2d, TColgp_Array2OfPnt
from OCP.TColStd import TColStd_Array1OfReal, TColStd_Array1OfInteger, TColStd_Array2OfReal
from OCP.TopAbs import TopAbs_FACE
from OCP.TopExp import TopExp_Explorer
from OCP.TopoDS import TopoDS_Compound

def array(cls, vals, convert):
    a = cls(1, len(vals))
    for i, v in enumerate(vals, 1):
        a.SetValue(i, convert(v))
    return a

def matrix(cls, vals, convert):
    a = cls(1, len(vals), 1, len(vals[0]))
    for i, row in enumerate(vals, 1):
        for j, v in enumerate(row, 1):
            a.SetValue(i, j, convert(v))
    return a

def knots(values):
    k, m = np.unique(values, return_counts=True)
    return array(TColStd_Array1OfReal, k, float), array(TColStd_Array1OfInteger, m, int)

def surface(du, dv, u, v, poles, weights):
    p = matrix(TColgp_Array2OfPnt, poles, lambda q: gp_Pnt(*q))
    ku, mu = knots(u)
    kv, mv = knots(v)
    args = [p]
    if len(weights):
        args.append(matrix(TColStd_Array2OfReal, weights, float))
    return Geom_BSplineSurface(*args, ku, kv, mu, mv, du, dv)

def read_supports(filename):
    poses, src = [], {}
    with open(filename) as f:
        for kind, i, *data in map(json.loads, f):
            if kind == 'motion':
                poses.append((i, *data))
            else:
                src[kind, i] = data
    times, offsets, rotations, v0, omega = map(np.array, zip(*poses))
    fields = [make_interp_spline(times, a, k=9) for a in (offsets, rotations, v0, omega)]

    def contact(kind, data, params):
        if kind not in ("plane", "cylinder"):
            return None
        # Write a planar contact as its instantaneous straight line.
        # On a cylinder the angular velocity crossed with the radius
        # has no radial component. For each height, the contact radius
        # is perpendicular to the velocity of the axis point.
        o, z, x = np.asarray(data[0])
        y = np.cross(z, x)
        uv, t = params[:,:2], params[:,2]
        def velocity(t):
            return fields[2](t) + np.cross(fields[3](t), o)
        def axis(u):
            return np.linspace(u.min(), u.max(), 17)
        ts = axis(t)
        trans, rot, _, omega = (f(ts) for f in fields)
        if kind == 'plane':
            def line(t):
                w = fields[3](t)
                ab = np.cross(z, w) @ np.array([x, y]).T
                length = np.linalg.norm(ab, axis=-1, keepdims=True)
                direction = np.c_[-ab[:,1], ab[:,0]] / length
                origin = -ab * (velocity(t) @ z)[:,None] / length**2
                return direction, origin
            direction, origin = line(t)
            coord = np.sum(uv * direction, axis=1)
            direction, origin = line(ts)
            u = np.array([min(coord), max(coord)])
            q = origin + u[:,None,None] * direction
            pts = o + q @ np.array([x, y])
            degree = 1
        elif kind == 'cylinder':
            coord = uv[:,1]
            u = axis(coord)
            def radial(t, v):
                r = np.cross(z, velocity(t) + v[...,None]*np.cross(fields[3](t),z))
                return r / np.linalg.norm(r,axis=-1,keepdims=True)
            known = np.outer(np.cos(uv[:,0]), x) + np.outer(np.sin(uv[:,0]), y)
            sign = np.sign(np.sum(radial(t,coord)*known, axis=-1))
            if not np.all(sign==sign[0]):
                return None
            pts = o + u[:,None,None]*z + data[1]*sign[0]*radial(ts,u[:,None])
            degree = 9
        else:
            return None
        if not np.isfinite(pts).all() or u[-1]<=u[0] or ts[-1]<=ts[0]:
            return None
        world = np.einsum('utj,tjk->utk',pts,rot) + trans
        cu = make_interp_spline(u,world,k=degree)
        ct = make_interp_spline(ts,cu.c.transpose(1,0,2),k=9)
        s = surface(cu.k,ct.k,cu.t,ct.t,ct.c.transpose(1,0,2),[])
        return s, np.column_stack((coord,t))


    def support(label, params):
        name, n = label[:-1].split('(')
        key = ('edge' if name == 'Edge' else 'face', int(n))
        if key not in src:
            return None
        kind, *data = src[key]
        if name == 'Face':
            return contact(kind, data, params)
        if name != 'Edge':
            index = 0 if name == 'Start' else -1
            origin, rotation = offsets[index], rotations[index]
            if kind == 'extrusion':
                z, degree, knots, p, w = data
                v = [min(params[:,1]),max(params[:,1])]
                poles = (np.asarray(p)[:,None,:]+np.outer(v,z)) @ rotation + origin
                if len(w):
                    w = np.repeat(np.array(w)[:,None], 2, axis=1)
                return surface(degree,1,knots,np.repeat(v,2),poles,w)
            if kind == 'spline':
                du, dv, u, v, p, w = data
                return surface(du, dv, u, v, p @ rotation + origin, w)
            o, z, x = data[0]
            axes = gp_Ax3(gp_Pnt(*(o @ rotation + origin)), gp_Dir(*(z @ rotation)),
                          gp_Dir(*(x @ rotation)))
            if kind == 'cone':
                return Geom_ConicalSurface(axes, data[2], data[1])
            cls = dict(plane=Geom_Plane, cylinder=Geom_CylindricalSurface,
                       sphere=Geom_SphericalSurface, torus=Geom_ToroidalSurface)[kind]
            return cls(axes, *data[1:])
        # The only time dependence is the same rigid motion at every pole.
        # Interpolation here is for the STEP representation of that motion.
        if kind == 'line':
            (lo, hi), p = data
            degree, u, w = 1, [lo, lo, hi, hi], []
        elif kind == 'circle':
            (lo, hi), (o, x, y), r = data
            a = np.linspace(lo, hi, 49)
            q = o + r*(np.outer(np.cos(a), x) + np.outer(np.sin(a), y))
            c = make_interp_spline(a, q, k=9)
            degree, u, p, w = c.k, c.t, c.c, []
        else:
            degree, u, p, w = data
        t = params[:,2]
        ts = np.linspace(min(t),max(t),17 if np.ptp(t)<0.35 else 41)
        motion = make_interp_spline(ts, p @ fields[1](ts) + fields[0](ts)[:,None,:], k=9)
        poles = motion.c.transpose((1, 0, 2))
        if len(w):
            w = np.repeat(np.array(w)[:, None], len(motion.c), axis=1)
        return surface(degree, motion.k, u, motion.t, poles, w)
    return support

def panel(get, wire, traces):
    name = wire[0]['source']
    rows, args = [], []
    for row in wire:
        side = str(1 + int(row['side']))
        samples = traces[int(row['arc'])]
        if row['reversed'] == 'true':
            samples = samples[::-1]
        rows.append(samples)
        args.extend([[float(q[k+side]) for k in 'uvt'] for q in samples])
    params = np.array(args)
    s = get(name,params)
    if s is None:
        raise ValueError('unsupported '+name.split('(')[0])
    if isinstance(s,tuple):
        s, coords = s
    else:
        coords = params[:,[0,2] if name.startswith('Edge') else [0,1]]
    start = 0
    builder = BRepBuilderAPI_MakeWire()
    worst = 0.
    for samples in rows:
        pts = np.array([[float(q[k]) for k in 'xyz'] for q in samples])
        uv = coords[start:start+len(samples)]
        start += len(samples)
        for p, (a,b) in zip(pts, uv):
            worst = max(worst, s.Value(a,b).Distance(gp_Pnt(*p)))
        if worst > 1.e-6:
            raise ValueError('surface residual')
        if s.IsUPeriodic():
            uv[:,0] = np.unwrap(uv[:,0], period=s.UPeriod())
        chord = np.linalg.norm(np.diff(pts, axis=0),axis=1)
        if min(chord) < 1.e-9:
            raise ValueError('coincident stations')
        t = np.r_[0., np.cumsum(chord)]
        c = make_interp_spline(t, uv, k=min(3,len(t)-1))
        poles = array(TColgp_Array1OfPnt2d, c.c, lambda q: gp_Pnt2d(*q))
        pc = Geom2d_BSplineCurve(poles, *knots(c.t), c.k)
        edge = BRepBuilderAPI_MakeEdge(pc, s)
        if not edge.IsDone():
            raise ValueError('edge construction')
        builder.Add(edge.Edge())
        if not builder.IsDone():
            raise ValueError('wire connectivity')
    w = builder.Wire()
    if not w.Closed():
        raise ValueError('open wire')
    face = BRepBuilderAPI_MakeFace(s,w,True).Face()
    if not BRepLib.BuildCurves3d_s(face, 1.e-7):
        raise ValueError('3D lift')
    if not BRepCheck_Analyzer(face).IsValid():
        raise ValueError('invalid panel')
    return face, worst

def main(folder, csv_path, dest):
    get = read_supports(folder / 'supports.jsonl')
    wires, traces = defaultdict(list), defaultdict(list)
    with open(folder / 'wires.csv') as f:
        for r in csv.DictReader(f):
            if r['closed']=='true':
                wires[int(r['wire'])].append(r)
    with open(csv_path) as f:
        for r in csv.DictReader(f):
            traces[int(r['arc'])].append(r)
    builder = BRep_Builder()
    part = TopoDS_Compound()
    builder.MakeCompound(part)
    ok, rejected = Counter(), Counter()
    gap = 0.
    for wire in wires.values():
        name = wire[0]['source']
        try:
            face, error = panel(get,wire,traces)
        except ValueError as exc:
            rejected[str(exc)] += 1
            continue
        gap = max(gap,error)
        ok[name.split('(')[0]] += 1
        builder.Add(part, face)
    print('panels', ok, 'max station residual', gap, 'skipped', rejected,flush=True)
    writer = STEPControl_Writer()
    assert writer.Transfer(part,STEPControl_AsIs)==IFSelect_RetDone
    assert writer.Write(dest)==IFSelect_RetDone
    reader = STEPControl_Reader()
    assert reader.ReadFile(dest)==IFSelect_RetDone
    assert reader.TransferRoots()
    result = reader.OneShape()
    exp = TopExp_Explorer(result,TopAbs_FACE)
    count = 0
    while exp.More():
        count += 1
        exp.Next()
    valid = BRepCheck_Analyzer(result).IsValid()
    print('faces after STEP import',count,'valid',valid)
    assert count==sum(ok.values()) and valid

if __name__=='__main__':
    main(Path(sys.argv[1]),*sys.argv[2:])
