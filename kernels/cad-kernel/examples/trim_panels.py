"""Audit closed trim loops as analytical panels sewn into open STEP shells.
This diagnostic exports partial results and reports missing panels.
It handles complete source rings. General nesting is unresolved.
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
from OCP.gp import gp_Vec, gp_Ax3, gp_Dir, gp_Pnt, gp_Pnt2d
from OCP.IFSelect import IFSelect_RetDone
from OCP.STEPControl import STEPControl_Reader, STEPControl_Writer, STEPControl_AsIs
from OCP.TColgp import TColgp_Array1OfPnt2d, TColgp_Array2OfPnt
from OCP.TColStd import TColStd_Array1OfReal, TColStd_Array1OfInteger, TColStd_Array2OfReal
from OCP.TopAbs import TopAbs_FACE, TopAbs_WIRE
from OCP.TopExp import TopExp_Explorer
from OCP.TopoDS import TopoDS_Compound

from OCP.TopLoc import TopLoc_Location
from OCP.TopoDS import TopoDS_Edge, TopoDS_Wire, TopoDS_Vertex, TopoDS_Shell
from OCP.TopAbs import TopAbs_EDGE, TopAbs_REVERSED, TopAbs_FORWARD

from OCP.TopTools import TopTools_IndexedMapOfShape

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

def edge_period(kind, data):
    if kind in ('circle','ellipse'):
        a,b = data[0]
        if abs(b-a-2*np.pi)<1.e-12:
            return b-a
    if kind=='spline':
        degree, knots, p, w = data
        if (np.array_equal(p[0],p[-1]) and (not len(w) or w[0]==w[-1])
                and knots[0]==knots[degree] and knots[-1]==knots[-1-degree]):
            return knots[-1]-knots[0]
    return None

def trim_net(data,coord,period):
    # Lift a closed curve to consecutive periods, then restrict
    # the control net by knot insertion before applying the motion.
    from scipy.interpolate import BSpline
    degree,u,p,w=data
    if len(w):
        w=np.array(w)
        p=np.c_[p*w[:,None],w]
    p=np.asarray(p)
    u=np.array(u)
    low,high=min(coord),max(coord)
    if period:
        start=np.floor((low-u[0])/period)
        count=int(np.ceil((high-u[-1])/period)-start)+1
        if count>4:
            raise ValueError("excessive winding")
        if start!=0 or count>1:
            p=np.concatenate([p]+[p[1:]]*(count-1))
            u=np.concatenate(
                [u[:degree+1]+start*period]+
                [u[degree+1:-1]+(start+i)*period for i in range(count-1)]+
                [u[degree+1:]+(start+count-1)*period])
    if len(p)>20:
        # Cut only at existing span boundaries to avoid sliver spans.
        a=max(u[0],u[max(0,np.searchsorted(u,low)-1)])
        b=min(u[-1],u[min(len(u)-1,np.searchsorted(u,high,side='right'))])
        c=BSpline(u,p,degree)
        for val in (a,b):
            m=degree+1-np.count_nonzero(c.t==val)
            if m>0:
                c=c.insert_knot(val,int(m))
        i,j=np.searchsorted(c.t,a),np.searchsorted(c.t,b,side='right')
        u,p=c.t[i:j],c.c[i:j-degree-1]
    if len(w):
        w=p[:,-1]
        p=p[:,:3]/w[:,None]
    return degree,u,p,w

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

    def implicit(kind, data, params, dense, profile=False):
        # On each regular time branch solve g(u,v,t)=0. Keep the
        # original source knots in the exchange surface. Rigid body
        # contact separates into a spatial and a temporal 6-vector.
        from scipy.interpolate import NdBSpline, BSpline
        if kind=='spline':
            du,dv,ku,kv,p,w = data
            p = np.asarray(p)
            w = np.array(w) if len(w) else np.ones(p.shape[:-1])
            net = NdBSpline((ku,kv),np.concatenate([p*w[...,None],w[...,None]],axis=-1),(du,dv))
            def source(x):
                a = net(x)
                p = a[:,:3]/a[:,3:]
                def tangent(dx):
                    b = net(x,nu=dx)
                    return b[:,:3]-p*b[:,3:]
                return p,np.cross(tangent((1,0)),tangent((0,1)))
        elif kind=='extrusion':
            z,du,ku,p,w = data
            kv = []
            w = np.array(w) if len(w) else np.ones(len(p))
            c = BSpline(ku,np.c_[p*w[:,None],w],du)
            def source(x):
                a,b = c(x[:,0]),c(x[:,0],nu=1)
                p = a[:,:3]/a[:,3:]
                return p+np.outer(x[:,1],z), np.cross(b[:,:3]-p*b[:,3:],z)
        else:
            (o,z,x),r,angle = data
            ku,kv = [],[]
            y = np.cross(z,x)
            def source(q):
                u,v = q.T
                radial = np.outer(np.cos(u),x)+np.outer(np.sin(u),y)
                d = np.sin(angle)*radial+np.cos(angle)*np.array(z)
                n = np.cos(angle)*radial-np.sin(angle)*np.array(z)
                return o+r*radial+v[:,None]*d,n

        def nodes(coords,knots):
            lo, hi = min(coords),max(coords)
            if hi <= lo:
                raise ValueError("singular parameter range")
            inside = [v for v in np.unique(knots) if lo+1.e-9<v<hi-1.e-9]
            k = 10 if dense else 7
            breaks = np.unique([lo,*inside,hi])
            widths = np.diff(breaks)
            breaks = np.r_[lo,np.concatenate([np.linspace(a,a+d,int(np.ceil(d*3/(hi-lo)))+1)[1:]
                               for a,d in zip(breaks,widths)])]
            knots = np.r_[lo,np.repeat(breaks,k),hi]
            grid = .5-.5*np.cos(np.arange(1,k+1)*np.pi/k)
            return np.r_[lo,(breaks[:-1,None]+np.outer(np.diff(breaks),grid)).ravel()],k,knots
        if profile:
            # If g_t changes sign, a regular contact can still be a
            # graph in (u,t). A quadratic rational profile gives a
            # cheap exact derivative in its remaining parameter v.
            if kind!='spline' or dv!=2 or len(kv)!=6:
                return None
            lo,hi=kv[2:4]
            c = BSpline(ku,net.c,du)
            u,k,us = nodes(params[:,0],ku)
            times = params[:,2]
            n = max(3,int(np.ceil(np.ptp(times)/(.019 if dense else .042))))
            t,l,ts = nodes(times,np.linspace(times.min(),times.max(),n+1))
            h0,h1,h2 = c(u).transpose(1,0,2)[:,:,None,:]
            a0,a1,a2 = c(u,nu=1).transpose(1,0,2)[:,:,None,:]
            speed,omega = fields[2](t), fields[3](t)
            fit = np.linalg.lstsq(np.c_[np.ones(len(params)),params[:,[0,2]]],
                                  (params[:,1]-lo)/(hi-lo),rcond=None)[0]
            v = (fit[0]+fit[1]*u[:,None]+fit[2]*t)[...,None]
            def evaluate(v):
                def quad(a,b,c):
                    return (1-v)**2*a+2*v*(1-v)*b+v**2*c
                def diff(a,b,c):
                    return 2*((1-v)*(b-a)+v*(c-b))
                h = quad(h0,h1,h2)
                p = h[...,:3]/h[...,3:]
                def project(a):
                    return a[...,:3]-p*a[...,3:]
                hu = quad(a0,a1,a2)
                hv = diff(h0,h1,h2)
                a,b = project(hu),project(hv)
                dv = b/h[...,3:]
                normal = np.cross(a,b)
                dn = np.cross(project(diff(a0,a1,a2)),b) + np.cross(a,
                     project(2*(h0-2*h1+h2))-dv*hv[...,3:])
                w = speed+np.cross(omega,p)
                def dot(x,y):
                    return np.sum(x*y,axis=-1,keepdims=True)
                d = dot(dn,w)+dot(normal,np.cross(omega,dv))
                g = dot(normal,w)
                return p,g/d,d
            with np.errstate(invalid='ignore',divide='ignore'):
                for _ in range(12):
                    p,delta,d = evaluate(v)
                    if np.max(abs(delta))<1.e-11:
                        break
                    v -= np.clip(delta,-.25,.25)
                else:
                    return None
            if (not np.isfinite(p).all() or d.min()*d.max()<=0
                    or v.min() < -1 or v.max()>2):
                return None
            world = np.einsum('utj,tjk->utk',p,fields[1](t))+fields[0](t)
            cu = make_interp_spline(u,world,k=k,t=us)
            ct = make_interp_spline(t,cu.c.transpose(1,0,2),k=l,t=ts)
            return surface(k,l,us,ts,ct.c.transpose(1,0,2),[]),params[:,[0,2]]
        u,du,ku = nodes(params[:,0],ku)
        v,dv,kv = nodes(params[:,1],kv)
        uv = np.stack(np.meshgrid(u,v,indexing='ij'),axis=-1).reshape(-1,2)
        p,n = source(uv)
        m = np.cross(p,n)
        fit = np.linalg.lstsq(np.c_[np.ones(len(params)),params[:,:2]],params[:,2],rcond=None)[0]
        t = fit[0]+uv@fit[1:]
        def speed(t,order):
            return np.sum(n*fields[2](t,nu=order)+m*fields[3](t,nu=order),axis=1)
        for _ in range(10):
            delta = speed(t,0)/speed(t,1)
            t -= np.clip(delta,-.05,.05)
            if np.max(np.abs(delta))<1.e-13:
                break
        if (not np.isfinite(t).all() or min(t)<-.15 or max(t)>1.15 or
                np.max(np.abs(delta))>1.e-10):
            return None
        pts = np.einsum('ij,ijk->ik',p,fields[1](t))+fields[0](t)
        cu = make_interp_spline(u,pts.reshape(len(u),len(v),3),k=du,t=ku)
        cv = make_interp_spline(v,cu.c.transpose(1,0,2),k=dv,t=kv)
        return surface(du,dv,ku,kv,cv.c.transpose(1,0,2),[]),params[:,:2]

    def contact(kind, data, params, dense):
        if kind in ("spline","extrusion","cone"):
            return implicit(kind,data,params,dense)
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
            return np.linspace(u.min(), u.max(), 49 if dense else (33 if np.ptp(t)>.07 else 17))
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


    def support(label, params, dense=False, profile=False):
        name, n = label[:-1].split('(')
        key = ('edge' if name == 'Edge' else 'face', int(n))
        if key not in src:
            return None
        kind, *data = src[key]
        if profile:
            return implicit(kind,data,params,dense,True) if name=='Face' and kind=='spline' else None
        if name == 'Face':
            return contact(kind, data, params, dense)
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
        period = edge_period(kind,data)
        coord = params[:,0]
        if period:
            coord=np.unwrap(coord,period=period)
            if abs(coord[-1]-coord[0])>period*.5:
                raise ValueError("unpaired winding")
        if kind == 'line':
            (lo, hi), p = data
            degree, u, w = 1, [lo, lo, hi, hi], []
        elif kind in ('circle', 'ellipse'):
            _, (o, x, y), *radii = data
            x, y = radii[0]*np.array(x), radii[-1]*np.array(y)
            lo, hi = min(coord), max(coord)
            if hi - lo < .98*np.pi:
                # tan((u-mid)/2) gives a single rational quadratic
                # with positive weights over a sub-semicircle.
                mid = (lo + hi)/2
                h = np.tan((hi-lo)/4)
                coord = np.tan((coord-mid)/2)
                radial = np.cos(mid)*x + np.sin(mid)*y
                tangent = np.cos(mid)*y - np.sin(mid)*x
                a, c = o + radial, o - radial
                w = np.array([1+h*h, 1-h*h, 1+h*h])
                p = np.array([a-2*h*tangent+h*h*c, a-h*h*c,
                              a+2*h*tangent+h*h*c])/w[:,None]
                degree, u = 2, [-h]*3 + [h]*3
            else:
                a = np.linspace(lo, hi, 49)
                q = o + np.outer(np.cos(a), x) + np.outer(np.sin(a), y)
                c = make_interp_spline(a, q, k=9)
                degree, u, p, w = c.k, c.t, c.c, []
        else:
            degree, u, p, w = trim_net(data,coord,period)
        t = params[:,2]
        ts = np.linspace(min(t),max(t),17 if np.ptp(t)<0.35 else 41)
        motion = make_interp_spline(ts, p @ fields[1](ts) + fields[0](ts)[:,None,:], k=9)
        poles = motion.c.transpose((1, 0, 2))
        if len(w):
            w = np.repeat(np.array(w)[:, None], len(motion.c), axis=1)
        return surface(degree, motion.k, u, motion.t, poles, w), np.c_[coord,t]
    return support

def refine(left, right, target=5.e-7):
    # Common chord parameter, in increasing trace order. Correct each
    # new station simultaneously on both supports. Only take the
    # minimum displacement normal to the local branch.
    (a, t, ua), (b, _, ub) = left, right
    q = np.column_stack((ua, ub))

    def diff(s, x):
        p, u, v = gp_Pnt(), gp_Vec(), gp_Vec()
        s.D1(*x, p, u, v)
        return np.array(p.Coord()), np.array([u.Coord(), v.Coord()]).T

    def correct(x,reach):
        start = x.copy()
        for k in range(10):
            p, l = diff(a,x[:2])
            z, r = diff(b,x[2:])
            err = p-z
            d = np.linalg.norm(err)
            if k==0:
                limit = max(1.e-6, reach*.15, d*6)
                origin = 0.5*(p+z)
            if np.linalg.norm(0.5*(p+z)-origin)>limit:
                return start
            if d<target/16:
                break
            jac = np.column_stack((l,-r))
            lengths = np.maximum(np.linalg.norm(jac,axis=0),1.e-15)
            step = np.linalg.lstsq(jac/lengths, err, rcond=1.e-5)[0]
            if np.linalg.norm(step)>limit*2:
                step = np.linalg.lstsq(jac/lengths, err, rcond=.1)[0]
            x = x-step/lengths
        return x if k<9 else start

    best = (np.inf,t,q)
    for _ in range(10):
        c = make_interp_spline(t, q, k=min(3,len(t)-1))
        u = t[:-1,None]+np.diff(t)[:,None]*np.array([.25,.5,.75])
        loc = c(u.ravel())
        dist = np.array([a.Value(*x[:2]).Distance(b.Value(*x[2:])) for x in loc]).reshape(-1,3)
        maximum = float(dist.max())
        if maximum < best[0]:
            best = (maximum,t,q)
        ids = np.flatnonzero(dist.max(axis=1)>target)
        if not len(ids) or len(t)>400:
            break
        extra = u[ids,1]
        new = np.array([correct(x,r) for x,r in zip(c(extra), np.diff(t)[ids])])
        t = np.r_[t,extra]
        order = np.argsort(t)
        t = t[order]
        q = np.vstack((q,new))[order]
    _,t,q = best
    return (a,t,q[:,:2]), (b,t,q[:,2:])


def prepare(get,wire,traces,dense=False,profile=False):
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
    s = get(name,params,dense,profile)
    if s is None:
        if name.startswith('Face') and not profile:
            return prepare(get,wire,traces,dense,True)
        raise ValueError('unsupported '+name.split('(')[0])
    if isinstance(s,tuple):
        s, coords = s
    else:
        coords = params[:,[0,2] if name.startswith('Edge') else [0,1]]
    start = 0
    curves = {}
    worst = 0.
    for row, samples in zip(wire,rows):
        pts = np.array([[float(q[k]) for k in 'xyz'] for q in samples])
        uv = coords[start:start+len(samples)]
        start += len(samples)
        for p, (a,b) in zip(pts, uv):
            worst = max(worst, s.Value(a,b).Distance(gp_Pnt(*p)))
        if worst > 1.e-6:
            if name.startswith('Face') and not dense and worst < 1.e-2:
                return prepare(get,wire,traces,True,profile)
            if name.startswith('Face') and not profile:
                return prepare(get,wire,traces,dense,True)
            raise ValueError('surface residual')
        if s.IsUPeriodic():
            uv[:,0] = np.unwrap(uv[:,0], period=s.UPeriod())
        chord = np.linalg.norm(np.diff(pts, axis=0),axis=1)
        if min(chord) < 1.e-9:
            raise ValueError('coincident stations')
        t = np.r_[0., np.cumsum(chord)]
        if row["reversed"]=="true":
            t,uv = t[-1]-t[::-1], uv[::-1]
        curves[int(row["arc"]),int(row["side"])] = (s,t,uv)
    return curves,worst

def panel(wire,curves):
    # Check each bounded face independently before using it in a shell.
    builder = BRepBuilderAPI_MakeWire()
    edge_checks = {}
    for row in wire:
        key = int(row["arc"]),int(row["side"])
        s,t,uv = curves[key]
        if row["reversed"] == "true":
            t,uv = t[-1]-t[::-1], uv[::-1]
        chord = np.diff(t)
        c = make_interp_spline(t, uv, k=min(3,len(t)-1))
        poles = array(TColgp_Array1OfPnt2d, c.c, lambda q: gp_Pnt2d(*q))
        pc = Geom2d_BSplineCurve(poles, *knots(c.t), c.k)
        # Compare paired uses in the common chord parameter, not
        # only at the samples that were used for interpolation.
        probes = (t[:-1,None] + chord[:,None]*np.arange(1,8)/8).ravel()
        xyz = np.array([s.Value(a,b).Coord() for a,b in c(probes)])
        edge_checks[int(row["arc"]),int(row["side"])] = (
            xyz[::-1] if row["reversed"] == "true" else xyz)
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
    return edge_checks

def source_cycles(folder, wires, traces):
    # A complete contact around a closed source edge has a winding
    # on the edge sweep. It cannot bound a disk on that sheet.
    # On the face, keep the original outer/inner ordering, and only
    # treat the region as one panel if every source loop is present.
    loops = {i: row[0] for kind,i,*row in map(json.loads,
             (folder/'supports.jsonl').read_text().splitlines()) if kind=='loops'}
    circular = defaultdict(dict)
    pending = set()
    for i,wire in wires.items():
        row = wire[0]
        p = traces[int(row['arc'])][0]
        if any(q['kind']!='Tangent' or q['source1']!=p['source1'] or
               q['source2']!=p['source2'] for q in
               (traces[int(r['arc'])][0] for r in wire)):
            continue
        pending.add(i)
        if p['source1'].startswith('Edge') and row['source']==p['source2']:
            f = int(p['source2'][5:-1])
            edge = int(p['source1'][5:-1])
            circular[f].setdefault(edge,[]).append(i)
    groups = []
    for f,edges in circular.items():
        source = loops.get(f,[])
        if source and all(len(l)==1 and len(edges.get(l[0],[]))==1 for l in source):
            group = [edges[l[0]][0] for l in source]
            groups.append(group)
    return groups,pending

def source_panel(get,group,traces):
    # All loops share a single time chart. The existing residual
    # test rejects boundaries arriving on distinct contact branches.
    curves,error = prepare(get,[r for w in group for r in w],traces)
    for i,wire in enumerate(group):
        uv = np.concatenate([curves[int(r['arc']),int(r['side'])][2][
                ::-1 if r['reversed']=='true' else 1] for r in wire])
        x,y = uv.T
        area = np.sum(x[:-1]*y[1:]-x[1:]*y[:-1])
        if area==0 or not np.array_equal(uv[0],uv[-1]):
            raise ValueError("irregular source circuit")
        if (area>0)==(i>0):
            wire.reverse()
            for row in wire:
                row['reversed'] = str(row['reversed']!='true').lower()
    return curves,error

def join(folder, active, curves, builder, holes):
    # Share topological vertices and edges strictly by solver ID.
    # eps is the exchange tolerance in mm, never a weld radius.
    vertices = {}
    ends = {}
    eps=1.e-6
    with open(folder/'vertices.csv') as f:
        for r in csv.DictReader(f):
            i = int(r['vertex'])
            if i not in vertices:
                vertex = TopoDS_Vertex()
                builder.MakeVertex(vertex,gp_Pnt(*(float(r[k]) for k in 'xyz')),eps)
                vertices[i] = vertex
            ends[int(r['arc']), r['last']=='true'] = i
    owners = defaultdict(list)
    for index,wire in enumerate(active):
        for row in wire:
            owners[int(row['arc'])].append((index,row))
    # Propagate a change in ring orientation to its neighbours.
    # Outer and inner wires of a common face flip together.
    adjacency = defaultdict(list)
    for i,inner in holes.items():
        for j in inner:
            adjacency[i].append((j,False))
            adjacency[j].append((i,False))
    for pairs in owners.values():
        if len(pairs)==2:
            (i,r),(j,t)=pairs
            same = r['reversed']==t['reversed']
            adjacency[i].append((j,same))
            adjacency[j].append((i,same))
    flips = {}
    for i in range(len(active)):
        if i in flips:
            continue
        flips[i]=False
        stack=[i]
        while stack:
            k=stack.pop()
            for j,same in adjacency[k]:
                flip = flips[k]^same
                if j not in flips:
                    flips[j]=flip
                    stack.append(j)
                elif flip!=flips[j]:
                    raise ValueError('inconsistent edge orientation')
    for i,flip in flips.items():
        if flip:
            active[i].reverse()
            for r in active[i]:
                r['reversed'] = str(r['reversed']!='true').lower()
    edges = {}
    for i,pairs in owners.items():
        edge = TopoDS_Edge()
        builder.MakeEdge(edge)
        returning = len(pairs) == 2 and pairs[0][0] == pairs[1][0]
        branches = {}
        for _,row in pairs:
            s,t,uv = curves[i,int(row['side'])]
            c = make_interp_spline(t,uv,k=min(3,len(t)-1))
            poles = array(TColgp_Array1OfPnt2d,c.c,lambda q:gp_Pnt2d(*q))
            pc = Geom2d_BSplineCurve(poles,*knots(c.t),c.k)
            if returning:
                branches[row['reversed']=='true'] = pc
            else:
                builder.UpdateEdge(edge,pc,s,TopLoc_Location(),eps)
        if returning:
            # A single swept edge can return at a different time on
            # its own sheet. Preserve its two parameter curves.
            builder.UpdateEdge(edge,branches[False],branches[True],s,TopLoc_Location(),eps)
        builder.Range(edge,t[0],t[-1])
        for k, orientation in enumerate([TopAbs_FORWARD,TopAbs_REVERSED]):
            vertex = vertices[ends[i,bool(k)]]
            builder.Add(edge,vertex.Oriented(orientation))
        if not BRepLib.BuildCurves3d_s(edge,1.e-7):
            raise ValueError('failed to lift shared edge')
        edges[i] = edge
    nb = defaultdict(list)
    parent = {j:i for i,inner in holes.items() for j in inner}
    for pairs in owners.values():
        if len(pairs)==2:
            (i,_),(j,_)=pairs
            i,j=parent.get(i,i),parent.get(j,j)
            nb[i].append(j)
            nb[j].append(i)
    faces = {}
    def make_wire(wire):
        w = TopoDS_Wire()
        builder.MakeWire(w)
        for row in wire:
            n = int(row['arc'])
            s,_,_ = curves[n,int(row['side'])]
            builder.Add(w,edges[n].Reversed() if row['reversed']=='true' else edges[n])
        w.Closed(True)
        return w
    inner = {i for group in holes.values() for i in group}
    for i,wire in enumerate(active):
        if i in inner:
            continue
        row = wire[-1]
        n = int(row['arc'])
        s,_,_ = curves[n,int(row['side'])]
        maker = BRepBuilderAPI_MakeFace(s,make_wire(wire),True)
        for h in holes.get(i,[]):
            maker.Add(make_wire(active[h]))
        face = maker.Face()
        e = TopExp_Explorer(face,TopAbs_EDGE)
        while e.More():
            if e.Current().IsSame(edges[n]):
                if (e.Current().Orientation()==TopAbs_REVERSED)!=(row['reversed']=='true'):
                    face.Reverse()
                break
            e.Next()
        faces[i]=face

    shape = TopoDS_Compound()
    builder.MakeCompound(shape)
    sizes=[]
    while faces:
        stack=[next(iter(faces))]
        shell=TopoDS_Shell()
        builder.MakeShell(shell)
        size=0
        while stack:
            i=stack.pop()
            if i in faces:
                builder.Add(shell,faces.pop(i))
                size+=1
                stack.extend(nb[i])
        sizes.append(size)
        builder.Add(shape,shell)
    if not BRepCheck_Analyzer(shape).IsValid():
        raise ValueError("invalid assembly of shared panels")
    print('sewn shells',len(sizes),'largest',sorted(sizes,reverse=True)[:8],
          flush=True)
    return shape

def hole_counts(part):
    exp = TopExp_Explorer(part,TopAbs_FACE)
    loops = Counter()
    while exp.More():
        inner = TopExp_Explorer(exp.Current(),TopAbs_WIRE)
        n = 0
        while inner.More():
            n += 1
            inner.Next()
        loops[n] += 1
        exp.Next()
    return loops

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
    ok, rejected = Counter(), Counter()
    active = []
    checks = {}
    gap = 0.
    curves, prepared = {}, []
    groups,pending = source_cycles(folder,wires,traces)
    holes = {}
    grouped = []
    for group in groups:
        rings = [wires[i] for i in group]
        try:
            sub,error = source_panel(get,rings,traces)
        except ValueError as exc:
            rejected[str(exc)] += len(group)
        else:
            curves.update(sub)
            grouped.append((rings,error))
        pending.difference_update(group)
    rejected['unpaired cycles'] += len(pending)
    for i,wire in wires.items():
        if i in pending or any(i in g for g in groups):
            continue
        name = wire[0]['source']
        try:
            sub,error = prepare(get,wire,traces)
            prepared.append((wire,error))
            curves.update(sub)
        except ValueError as exc:
            rejected[str(exc)] += 1
    original = curves.copy()
    def pair(i):
        if (i,0) in curves and (i,1) in curves:
            left, right = original[i,0],original[i,1]
            arc = traces[i]
            first = arc[0]
            if (first['kind']=='Crossing' and first['source1'].startswith('Edge')
                    and first['source1']==first['source2']):
                # Chord distance is quadratic in either source parameter
                # at an ordinary pinch. Reparameterize both inverse
                # branches together so each stays regular up to the tip.
                start,end = [p['t1']==p['t2'] and p['u1']==p['u2']
                             for p in (first,arc[-1])]
                s,t,uv = left
                length = t[-1]
                if start and end:
                    t = np.arccos(np.clip(1-2*t/length,-1,1))*length/np.pi
                elif start:
                    t = np.sqrt(length*t)
                elif end:
                    t = length-np.sqrt(length*(length-t))
                left = s,t,uv
            curves[i,0],curves[i,1] = refine(left,right)
    for i,side in curves:
        if not side:
            pair(i)
    # Smooth joins can agree at the supplied stations while the
    # time interpolation between them still needs refinement.
    retry = set()
    for (i,k),(s,t,uv) in curves.items():
        if k or (i,1) not in curves or traces[i][0]['kind']!='Smooth':
            continue
        b,_,other = curves[i,1]
        probe = (t[:-1,None]+np.diff(t)[:,None]*np.arange(1,8)/8).ravel()
        x,y = make_interp_spline(t,np.c_[uv,other],k=min(3,len(t)-1))(probe).reshape(-1,2,2).transpose(1,0,2)
        if any(s.Value(*u).Distance(b.Value(*v))>1.e-6 for u,v in zip(x,y)):
            retry.update([(i,0),(i,1)])
    changed = set()
    for j,(wire,_) in enumerate(prepared):
        if not any((int(r['arc']),int(r['side'])) in retry for r in wire):
            continue
        try:
            sub,error = prepare(get,wire,traces,True)
        except ValueError:
            continue
        prepared[j] = (wire,error)
        original.update(sub)
        curves.update(sub)
        changed.update(i for i,_ in sub)
    for i in changed:
        pair(i)
    for rings,error in grouped:
        try:
            paired = {k:v for ring in rings for k,v in panel(ring,curves).items()}
        except ValueError as exc:
            rejected[str(exc)] += len(rings)
            continue
        gap = max(gap,error)
        checks.update(paired)
        ok['Face'] += 1
        holes[len(active)] = list(range(len(active)+1,len(active)+len(rings)))
        active.extend(rings)
    print('source panels', len(holes),'holes',sum(map(len,holes.values())),flush=True)
    # Put complex knot nets first. OCCT uses the first pcurve for
    # lifting a shared edge. The simpler neighbour is less sensitive
    # to a new projection on STEP import.
    def complexity(item):
        r = item[0][0]
        s = curves[int(r['arc']),int(r['side'])][0]
        return s.NbUPoles()*s.NbVPoles() if hasattr(s,'NbUPoles') else 0
    for wire,error in sorted(prepared,key=complexity,reverse=True):
        name = wire[0]['source']
        try:
            paired = panel(wire,curves)
        except ValueError as exc:
            rejected[str(exc)] += 1
            continue
        gap = max(gap,error)
        ok[name.split('(')[0]] += 1
        active.append(wire)
        checks.update(paired)
    print('panels', ok, 'max station residual', gap, 'skipped', rejected,flush=True)
    gaps = {i:np.linalg.norm(pts-checks[i,1],axis=1).max()
            for (i,k),pts in checks.items() if not k and (i,1) in checks}
    if gaps:
        print("shared traces",len(gaps),"maximum sampled separation in mm",
              float(max(gaps.values())), "median",float(np.median(list(gaps.values()))),
              "within 1e-6",sum(d<=1.e-6 for d in gaps.values()),flush=True)
    if not active or max(gaps.values(),default=0.)>1.e-6:
        raise ValueError("no panels or unresolved shared trim")
    part = join(folder,active,curves,builder,holes)
    expected_wires = Counter(len(holes.get(i,[]))+1 for i in holes)
    expected_wires[1] += sum(ok.values())-len(holes)
    if hole_counts(part) != expected_wires:
        raise ValueError("missing inner or outer wire")
    writer = STEPControl_Writer()
    if (writer.Transfer(part,STEPControl_AsIs)!=IFSelect_RetDone or
            writer.Write(dest)!=IFSelect_RetDone):
        raise ValueError("STEP transfer failed")
    reader = STEPControl_Reader()
    if reader.ReadFile(dest)!=IFSelect_RetDone or not reader.TransferRoots():
        raise ValueError("STEP import failed")
    result = reader.OneShape()
    exp = TopExp_Explorer(result,TopAbs_FACE)
    count = 0
    while exp.More():
        count += 1
        exp.Next()
    if hole_counts(result) != expected_wires:
        raise ValueError("STEP readback changed the wire count per face")
    print("wires per face", expected_wires)
    valid = BRepCheck_Analyzer(result).IsValid()
    print('faces after STEP import',count,'valid',valid)
    exp = TopExp_Explorer(result,TopAbs_EDGE)
    ids = TopTools_IndexedMapOfShape()
    counts = Counter()
    while exp.More():
        counts[ids.Add(exp.Current())]+=1
        exp.Next()
    print("edge uses",Counter(counts.values()))
    expected = Counter(Counter(int(r["arc"]) for w in active for r in w).values())
    if count!=sum(ok.values()) or not valid or Counter(counts.values())!=expected:
        raise ValueError("STEP readback changed panel count, validity or incidence")

if __name__=='__main__':
    main(Path(sys.argv[1]),*sys.argv[2:])
