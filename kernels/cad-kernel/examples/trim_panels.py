"""Compile analytical trim loops into native shells or closed solids.
This diagnostic exports partial results as open shells and reports missing panels.
It checks containment on a common source chart. Winding edge
panels and incomplete trim circuits can still require additional cuts.
Usage: python trim_panels.py topology_dir traces.csv panels.step
Requires cadquery-ocp, numpy and scipy.
"""
import csv
import json
import os
import sys
from collections import Counter, defaultdict
from concurrent.futures import ThreadPoolExecutor
from pathlib import Path
from time import perf_counter

import numpy as np
from compact_chart import compact
from panel_atlas import Crossing, annuli, basis, crossing_keys, separated
from sweep_solid import assemble, solid_structure, topology_counts
from trim_sampling import TrimSampler
from trim_accel import correction, simple_wire
from chart_sampling import Motion, profile_grid, reference_profile
from rotating_chart import rotate, RotatingMap
from scipy.interpolate import BSpline, make_interp_spline
from OCP.BRep import BRep_Builder, BRep_Tool
from OCP.BRepBuilderAPI import (BRepBuilderAPI_MakeEdge, BRepBuilderAPI_MakeFace,
                                BRepBuilderAPI_MakeWire)
from OCP.BRepCheck import BRepCheck_Analyzer
from OCP.BRepLib import BRepLib
from OCP.Geom import (Geom_BSplineCurve, Geom_BSplineSurface, Geom_Plane, Geom_CylindricalSurface,
                      Geom_ConicalSurface, Geom_SphericalSurface, Geom_ToroidalSurface)
from OCP.Geom2d import Geom2d_BSplineCurve
from OCP.gp import gp_Vec, gp_Ax3, gp_Dir, gp_Pnt, gp_Pnt2d
from OCP.TColgp import TColgp_Array1OfPnt2d, TColgp_Array2OfPnt
from OCP.TColStd import TColStd_Array1OfReal, TColStd_Array1OfInteger, TColStd_Array2OfReal
from OCP.TopExp import TopExp_Explorer
from OCP.TopoDS import TopoDS_Compound

from OCP.TopLoc import TopLoc_Location
from OCP.TopoDS import TopoDS_Edge, TopoDS_Wire, TopoDS_Vertex, TopoDS_Shell
from OCP.TopAbs import TopAbs_EDGE, TopAbs_REVERSED, TopAbs_FORWARD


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
    if not len(weights) and len(poles)*len(poles[0]) >= 16384:
        try:
            from pole_transfer import transfer
            bulk = transfer(du, dv, u, v, np.asarray(poles), _surface_by_row)
        except (ImportError, AttributeError, RuntimeError, TypeError):
            # Bindings without a compatible BinTools stream interface.
            bulk = None
        if bulk is not None:
            return bulk
    return _surface_by_row(du, dv, u, v, poles, weights)


def _surface_by_row(du, dv, u, v, poles, weights):
    # SetValue copies each point. Reuse its Python wrapper and convert
    # one row at a time, avoiding a NumPy view per control point.
    p = TColgp_Array2OfPnt(1, len(poles), 1, len(poles[0]))
    point = gp_Pnt()
    put, assign = p.SetValue, point.SetCoord
    for i, row in enumerate(np.asarray(poles), 1):
        for j, (x, y, z) in enumerate(row.tolist(), 1):
            assign(x, y, z)
            put(i, j, point)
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

def lift_rings(coord, period, starts=()):
    """Lift closed loops separately, then align each hole to its outer loop."""
    result = coord.copy()
    for i,u in enumerate(np.split(result,starts)):
        u += period*np.rint((np.unwrap(u,period=period)-u)/period)
        if abs(u[-1]-u[0])>period*.5:
            raise ValueError("unpaired winding")
        mid = (u.min()+u.max())*.5
        if i==0:
            center = mid
        else:
            u += period*np.rint((center-mid)/period)
    return result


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

def interior_profile(c, lo, hi):
    """Continue the interior polynomial to a rounded trim endpoint.

    A repeated knot just inside a chart boundary can put a sample on
    the wrong side of a normal jump. Only use the adjacent piece for
    a short overhang. All station and shared lift checks still apply.
    """
    knots, counts = np.unique(c.t, return_counts=True)
    breaks = knots[(counts >= c.k) & (knots > lo) & (knots < hi)]
    for value in breaks:
        left, right = value-lo, hi-value
        if min(left, right) >= min(1.e-8, (hi-lo)*1.e-5):
            continue
        multiplicity = np.count_nonzero(c.t==value)
        if multiplicity <= c.k:
            c = c.insert_knot(value,c.k+1-multiplicity)
        if left < right:
            i = c.t.searchsorted(value)
            c = BSpline(c.t[i:],c.c[i:],c.k)
        else:
            i = c.t.searchsorted(value,side='right')
            c = BSpline(c.t[:i],c.c[:i-c.k-1],c.k)
    return c


def periodic_net(data, params, starts=()):
    """Lift a circuit crossing the cut of a closed, clamped u spline.

    Concatenate two copies with multiplicity degree at their common
    end row. Retain the full original profile, including rational weights.
    """
    du, dv, ku, kv, p, w = data
    u = params[:,0]
    period = ku[-1]-ku[0]
    if (not np.any(abs(np.diff(u)) > period*.5) or
            ku[du]!=ku[0] or ku[-1-du]!=ku[-1] or
            not np.allclose(p[0],p[-1],rtol=0,atol=1.e-12) or
            (len(w) and not np.allclose(w[0],w[-1],rtol=8*np.finfo(float).eps,atol=0.))):
        return data, params
    lifted = lift_rings(u,period,starts)
    if np.ptp(lifted)>=period:
        return data, params
    offset = period*np.floor((min(lifted)-ku[0])/period)
    knots = np.r_[ku[:-1],np.asarray(ku[du+1:])+period]+offset
    pts = np.concatenate([p,p[1:]])
    weights = np.concatenate([w,w[1:]]) if len(w) else []
    return (du,dv,knots.tolist(),kv,pts,weights),np.c_[lifted,params[:,1:]]


def read_supports(filename, sampler=None):
    def registered_surface(*args):
        sheet = surface(*args)
        if sampler is not None:
            sampler.register(sheet, *args)
        return sheet

    poses, src = [], {}
    with open(filename) as f:
        for kind, i, *data in map(json.loads, f):
            if kind == 'motion':
                poses.append((i, *data))
            else:
                src[kind, i] = data
    times, offsets, rotations, v0, omega = map(np.array, zip(*poses))
    # Keep the sweep parameter comparable with distances in the model.
    # STEP readers can collapse a short coedge when its UV extent falls
    # below their parametric precision. An affine knot transformation
    # and the same change to the pcurves leave every 3D point invariant.
    travel = np.linalg.norm(np.diff(offsets, axis=0), axis=1).sum()
    time_scale = 2.**np.round(np.log2(max(1., travel / np.ptp(times))))
    fields = [make_interp_spline(times, a, k=9) for a in (offsets, rotations, v0, omega)]

    body = Motion(fields)

    def chart_surface(du, dv, u, v, poles, weights):
        # Only fitted polynomial contact charts. Never change inherited
        # geometry, rational weights or the choice of the first STEP lift.
        count = poles.shape[0]*poles.shape[1]
        if count > 10000 and not len(weights):
            u, v, poles = compact(du, dv, u, v, poles)
        result = registered_surface(du, dv, u, v, poles, weights)
        if count != poles.shape[0]*poles.shape[1]:
            support.original_sizes[result] = count
        return result

    def implicit(kind, data, params, dense, profile=False, signed=False):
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
            return None
        def nodes(coords,knots,spans=6 if dense else 3):
            lo, hi = min(coords),max(coords)
            if hi <= lo:
                raise ValueError("singular parameter range")
            inside = [v for v in np.unique(knots) if lo+1.e-9<v<hi-1.e-9]
            k = 10 if dense else 7
            breaks = np.unique([lo,*inside,hi])
            widths = np.diff(breaks)
            breaks = np.r_[lo,np.concatenate([np.linspace(a,a+d,int(np.ceil(d*spans/(hi-lo)))+1)[1:]
                               for a,d in zip(breaks,widths)])]
            # Keep clamped endpoints identical even when a + (hi - a)
            # rounds to a neighbour of hi. OCCT treats those as distinct knots.
            breaks[-1] = hi
            from contact_chart import chart_nodes
            grid, knots = chart_nodes(breaks,k)
            return grid,k,knots
        if profile:
            # If g_t changes sign, a regular contact can still be a
            # graph in (u,t). A quadratic rational profile gives a
            # cheap exact derivative in its remaining parameter v.
            if kind!='spline' or dv!=2 or len(kv)!=6:
                return None
            lo,hi=kv[2:4]
            c = BSpline(ku,net.c,du)
            u,k,us = nodes(params[:,0],ku)
            if profile == "interior":
                c = interior_profile(c,u[0],u[-1])
            times = params[:,2]
            n = max(3,int(np.ceil(np.ptp(times)/(.019 if dense else .042))))
            t,l,ts = nodes(times,np.linspace(times.min(),times.max(),n+1))
            h, a = c(u), c(u,nu=1)
            speed,omega = fields[2](t), fields[3](t)
            fit = np.linalg.lstsq(np.c_[np.ones(len(params)),params[:,[0,2]]],
                                  (params[:,1]-lo)/(hi-lo),rcond=None)[0]
            v = (fit[0]+fit[1]*u[:,None]+fit[2]*t)[...,None]
            p = profile_grid(h,a,speed,omega,v)
            if p is None:
                p = reference_profile(h,a,speed,omega,v)
                if p is None:
                    return None
            world = np.einsum('utj,tjk->utk',p,fields[1](t))+fields[0](t)
            cu = make_interp_spline(u,world,k=k,t=us)
            ct = make_interp_spline(t,cu.c.transpose(1,0,2),k=l,t=ts)
            return chart_surface(k,l,us,ts,ct.c.transpose(1,0,2),[]),params[:,[0,2]]
        if signed:
            # A single branch needs a common time derivative sign along
            # the trim. A zero or sign change calls for another chart.
            point,normal = source(params[:,:2])
            _,rate = body.sample(params[:,2])
            jac = np.sum(normal*rate[:,:3]+np.cross(point,normal)*rate[:,3:],axis=1)
            orientation = np.sign(jac[0])
            if not np.all(orientation*jac>0):
                return None
            u,du,ku = nodes(params[:,0],ku)
            v,dv,kv = nodes(params[:,1],kv,10)
        elif dense and kind=='spline' and dv==1:
            # Spend extra spans along a rapidly turning ruled profile.
            # The inverse trim can extend just outside the sampled
            # parameter box on a nearly tangent join. Stay within the
            # original knot domain when giving the projection room.
            def padded(x, knots):
                margin = min(.0001,.002*np.ptp(x))
                return [min(x),max(x),max(knots[0],min(x)-margin),
                        min(knots[-1],max(x)+margin)]
            u,du,ku = nodes(padded(params[:,0],ku),ku,120)
            v,dv,kv = nodes(padded(params[:,1],kv),kv,8)
        else:
            u,du,ku = nodes(params[:,0],ku)
            v,dv,kv = nodes(params[:,1],kv)
        uv = np.stack(np.meshgrid(u,v,indexing='ij'),axis=-1).reshape(-1,2)
        p,n = source(uv)
        m = np.cross(p,n)
        if signed:
            from contact_sections import signed_times
            t = signed_times(body,n,m,params[:,2],orientation)
            if t is None:
                return None
        else:
            fit = np.linalg.lstsq(np.c_[np.ones(len(params)),params[:,:2]],params[:,2],rcond=None)[0]
            t = fit[0]+uv@fit[1:]
            def speed(twist):
                return np.sum(n*twist[:, :3]+m*twist[:, 3:],axis=1)
            for _ in range(10):
                twist, rate = body.sample(t)
                delta = speed(twist)/speed(rate)
                t -= np.clip(delta,-.05,.05)
                if np.max(np.abs(delta))<1.e-13:
                    break
            if (not np.isfinite(t).all() or min(t)<-.15 or max(t)>1.15 or
                    np.max(np.abs(delta))>1.e-10):
                return None
        pts = np.einsum('ij,ijk->ik',p,fields[1](t))+fields[0](t)
        cu = make_interp_spline(u,pts.reshape(len(u),len(v),3),k=du,t=ku)
        cv = make_interp_spline(v,cu.c.transpose(1,0,2),k=dv,t=kv)
        return chart_surface(du,dv,ku,kv,cv.c.transpose(1,0,2),[]),params[:,:2]

    def contact(kind, data, params, dense, extra_time=False):
        if kind in ("spline","extrusion"):
            return implicit(kind,data,params,dense)
        if kind not in ("plane", "cylinder","cone"):
            return None
        # Write a planar contact as its instantaneous straight line.
        # At a given generatrix distance and time, coneContact in
        # ContactDegree.lean reduces cone contact to q.radial = d.
        # radialRoots gives both unit solutions, including cylinders.
        o, z, x = np.asarray(data[0])
        y = np.cross(z, x)
        uv, t = params[:,:2], params[:,2]
        def velocity(t):
            return fields[2](t) + np.cross(fields[3](t), o)
        def axis(u):
            count = 49 if dense else (33 if np.ptp(t)>.07 else 17)
            return np.linspace(u.min(), u.max(), 129 if extra_time else count)
        # Long branches near the minimum radial speed can require
        # more resolution in time even on a narrow axial interval.
        if extra_time:
            # A radial branch can rotate sharply near either endpoint.
            # Cluster the interpolation nodes there while keeping
            # physical trajectory time as the spline parameter.
            angles = np.linspace(0., np.pi, 161)
            ts = t.min() + np.ptp(t) * (0.5 - 0.5*np.cos(angles))
            ts[0], ts[-1] = t.min(), t.max()
        else:
            ts = axis(t)
        trans, rot, _, omega = (f(ts) for f in fields)
        if kind == 'plane':
            ts = np.linspace(max(times[0],ts[0]-1.e-7), min(times[-1],ts[-1]+1.e-7), len(ts))
            trans,rot = fields[0](ts),fields[1](ts)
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
            u = np.array([min(coord)-4.e-5, max(coord)+4.e-5])
            q = origin + u[:,None,None] * direction
            pts = o + q @ np.array([x, y])
            degree = 1
        elif kind in ('cylinder','cone'):
            coord = uv[:,1]
            u = axis(coord)
            angle = data[2] if kind=='cone' else 0.
            sn, cs = np.sin(angle), np.cos(angle)
            def radial(t, v):
                w = velocity(t)
                q = cs*w + (v[...,None]+sn*data[1])*np.cross(fields[3](t),z)
                q = q - (q@z)[...,None]*z
                length = np.linalg.norm(q,axis=-1,keepdims=True)
                length = np.where(length>0.,length,np.nan)
                q = q/length
                a = sn*(w@z)[...,None]/length
                return q*a,np.cross(z,q)*np.sqrt(np.maximum(0.,1-a*a)),a
            known = np.outer(np.cos(uv[:,0]), x) + np.outer(np.sin(uv[:,0]), y)
            _, direction,_ = radial(t,coord)
            sign = np.sign(np.sum(direction*known, axis=-1))
            if sign[0]==0 or not np.all(sign==sign[0]):
                # At zero transverse speed the radial branches meet.
                # Contact is affine in the generatrix parameter, so
                # use angle and time when this other chart is regular.
                coord = np.unwrap(uv[:,0])
                u = axis(coord)
                n = np.outer(np.cos(u),x) + np.outer(np.sin(u),y)
                slope = n @ np.cross(omega,z).T
                if slope.min() <= 0 <= slope.max():
                    return None
                w = velocity(ts)
                v = (sn*(w@z)-cs*(n@w.T))/slope - sn*data[1]
                pts = o + v[...,None]*cs*z + (data[1]+sn*v[...,None])*n[:,None]
            else:
                q,d,a = radial(ts,u[:,None])
                if np.max(abs(a))>=1:
                    return None
                pts = o + u[:,None,None]*cs*z + (data[1]+sn*u[:,None,None])*(q+sign[0]*d)
            degree = 9
        else:
            return None
        if not np.isfinite(pts).all() or u[-1]<=u[0] or ts[-1]<=ts[0]:
            return None
        world = np.einsum('utj,tjk->utk',pts,rot) + trans
        cu = make_interp_spline(u,world,k=degree)
        ct = make_interp_spline(ts,cu.c.transpose(1,0,2),k=9)
        s = registered_surface(cu.k,ct.k,cu.t,ct.t,ct.c.transpose(1,0,2),[])
        return s, np.column_stack((coord,t)), True


    def support(label, params, dense=False, profile=False, pinches=(), starts=()):
        name, n = label[:-1].split('(')
        key = ('edge' if name == 'Edge' else 'face', int(n))
        if key not in src:
            return None
        kind, *data = src[key]
        if kind=='spline' and name!='Edge':
            data,params = periodic_net(data,params,starts)
        if profile is True and name=='Face' and kind=='extrusion':
            from ruled_chart import extrusion
            chart = extrusion(data,params,fields,time_scale,dense)
            if chart is None:
                return None
            net, coords = chart
            return registered_surface(*net), coords, 'generator'
        if profile=='adaptive':
            from contact_chart import cap_chart
            chart = cap_chart(data,params,fields,True,adaptive=True)
            if chart is None:
                return None
            net,coords = chart
            return chart_surface(*net),coords
        if profile=='oblique':
            if name=='Face' and kind=='cylinder':
                from ruled_chart import cylinder
                chart = cylinder(data,params,fields,time_scale)
                if chart is None:
                    return None
                net,coords = chart
                return registered_surface(*net),coords,True
            if name!='Face' or kind!='spline':
                return None
            from contact_chart import oblique, inverse_chart, cap_chart
            chart = inverse_chart(data,params,fields,dense)
            if chart is None:
                chart = oblique(data,params,fields,dense,recover=True)
            if chart is None:
                chart = cap_chart(data,params,fields,dense)
            if chart is None:
                chart = rotate(data,params,fields,dense,pinches)
            if chart is None:
                signed = implicit(kind,data,params,True,signed=True)
                if signed is not None:
                    return signed
                from contact_folds import folded_chart
                chart = folded_chart(data,params,fields)
                if chart is None:
                    return None
                net,uv,mapping = chart
                exchange = registered_surface(*net)
                support.cap_maps[exchange] = mapping
                return exchange,uv,'generator'
            net,uv,*mapping = chart
            exchange = chart_surface(*net)
            if mapping:
                if mapping[1:] == ['cap']:
                    support.cap_maps[exchange] = mapping[0]
                else:
                    support.mappings[exchange] = mapping[0]
            return exchange,uv
        if profile:
            if name=='Face' and kind in ('cylinder','cone') and dense:
                return contact(kind, data, params, dense, extra_time=True)
            return implicit(kind,data,params,dense,profile) if name=='Face' and kind=='spline' else None
        if name == 'Face':
            if kind in ('sphere','torus'):
                from round_chart import round_chart
                chart = round_chart(kind,data,params,fields,dense,time_scale,lift_rings,starts)
                if chart is None:
                    return None
                net, coords = chart
                return registered_surface(*net), coords, True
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
                return registered_surface(degree,1,knots,np.repeat(v,2),poles,w)
            if kind == 'spline':
                du, dv, u, v, p, w = data
                return registered_surface(du, dv, u, v, p @ rotation + origin, w),params[:,:2]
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
            coord = lift_rings(coord,period,starts)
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
        return registered_surface(degree, motion.k, u, motion.t*time_scale, poles, w), np.c_[coord,t*time_scale]
    def polar(label,params):
        from contact_sections import polar_chart
        _,*data = src['face',int(label[5:-1])]
        net,uv = polar_chart(data,params,fields)
        sheet = registered_surface(*net)
        sheet.SetUPeriodic()
        return sheet,uv
    support.polar = polar
    support.tori = {f'Face({i})' for (category,i),data in src.items()
                    if category=='face' and data[0]=='torus'}
    support.angular = {f'{prefix}({i})' for (category,i),data in src.items()
                       if category=='face' and data[0] in ('cylinder','cone')
                       for prefix in ('Start','End','Face')}
    support.edge_periods = {f'Edge({i})':period for (category,i),data in src.items()
                            if category=='edge' and (period:=edge_period(data[0],data[1:]))}
    support.ruled = {f'Face({i})' for (category,i),data in src.items()
                      if category=='face' and data[0]=='spline' and data[2]==1}
    support.original_sizes = {}
    support.material = src,fields
    support.time_scale = time_scale
    support.extrusions = {f'Face({i})' for (category,i),data in src.items()
                          if category=='face' and data[0]=='extrusion'}
    support.rulings = {}
    support.aligned = {}
    support.mappings = {}
    support.cap_maps = {}
    support.spline_contacts = {f'Face({i})' for (category,i),data in src.items()
                               if category=='face' and data[0]=='spline'}
    def resolve_turn(arc):
        row = arc[0]
        if row['kind']=='Crossing':
            for side in (1,2):
                a,b = row['source'+str(side)],row['source'+str(3-side)]
                if a in support.tori and b in support.spline_contacts:
                    from round_chart import crossing_stations
                    def data(label):
                        return src['face',int(label[5:-1])][1:]
                    try:
                        with np.errstate(invalid='raise',divide='raise',over='raise'):
                            return crossing_stations(arc,side,data(a),data(b),fields)
                    except (ValueError,ArithmeticError,np.linalg.LinAlgError):
                        return arc
        return arc
    support.resolve_turn = resolve_turn
    support.crease_knots = {}
    for (category,i),data in src.items():
        if category=='face' and data[0]=='spline':
            degree,knots = data[1],data[3]
            u,m = np.unique(knots,return_counts=True)
            support.crease_knots[f'Face({i})'] = u[m==degree]
    return support

def rotating_stations(left,right,arc,mappings,cap):
    """Resolve large parameter excursions even on short spatial edges."""
    (a,t,u),(b,_,v) = left,right
    raw = [np.array([[float(p[k+j]) for k in 'uvt'] for p in arc]) for j in '12']
    steps = np.ones(len(t)-1)
    for (sheet,_,q),material in zip((left,right),raw):
        if isinstance(mappings.get(sheet),RotatingMap):
            steps = np.maximum(steps,np.ceil(abs(np.diff(q,axis=0)).max(1)*175))
            steps = np.maximum(steps,np.ceil(abs(np.diff(material,axis=0)).max(1)*120))
    times = np.r_[t[0],np.concatenate([np.linspace(l,r,int(n)+1)[1:]
                                      for l,r,n in zip(t,t[1:],steps)])]
    kind = arc[0]['kind']
    # Sparse crossings can backtrack under cubic extrapolation from
    # the endpoint spans. Seed them linearly and correct on both faces.
    degree = 1 if kind=='Crossing' and len(t)<8 else min(3,len(t)-1)

    def point(sheet,j,q):
        if sheet not in mappings:
            return make_interp_spline(t,q,k=degree)(times)
        transform = mappings[sheet][0]
        return transform(make_interp_spline(t,raw[j],k=degree)(times))

    if cap:
        transform,solve = mappings[b][:2]
        station = solve(make_interp_spline(t,raw[1],k=degree)(times))
        if station is None:
            return None
        x,y = station[:,:2],transform(station)
    else:
        x,y = point(a,0,u),point(b,1,v)
    ids = np.searchsorted(times,t)
    x[ids],y[ids] = u,v
    return times,np.c_[x,y],True,kind in ('Smooth','Cap','Tangent')


def material_stations(left,right,arc,mappings):
    # Contact projection can vary rapidly even when a trim is short
    # in 3D. Subdivide in the material parameter, then map both uses
    # to their exchange charts at the same chord stations.
    (a,t,u),(b,_,v) = left,right
    info = arc[0]
    cap = (info['kind']=='Cap' and b in mappings and
           info['source1'].startswith(('Start','End')) and
           info['source2']=='Face('+info['source1'].split('(')[1])
    crossing = info['kind']=='Crossing' and a==b and b in mappings
    if any(isinstance(mappings.get(sheet),RotatingMap) for sheet in (a,b)):
        return rotating_stations(left,right,arc,mappings,cap)
    if not (cap or crossing):
        return None
    transform,solve,spacing = mappings[b]
    steps = np.ceil(np.maximum(abs(np.diff(u[:,0])),abs(np.diff(v[:,0])))/spacing)
    if max(steps)<=1 or sum(steps)>4000:
        return None
    times = np.r_[t[0],np.concatenate([np.linspace(l,r,max(1,int(n))+1)[1:]
                                     for l,r,n in zip(t,t[1:],steps)])]
    def interpolate(side):
        q = np.array([[float(p[k+side]) for k in 'uvt'] for p in arc])
        return make_interp_spline(t,q,k=min(3,len(t)-1))(times)
    if cap:
        q = interpolate('2')
        q[:,2] = float(info['t1'])
        station = solve(q)
        if station is None:
            return None
        x,y = station[:,:2],transform(station)
    else:
        x,y = (transform(interpolate(side)) for side in '12')
    x[[0,-1]],y[[0,-1]] = u[[0,-1]],v[[0,-1]]
    return times,np.c_[x,y],crossing,False


def surface_derivative(s, x):
    p, u, v = gp_Pnt(), gp_Vec(), gp_Vec()
    s.D1(*x, p, u, v)
    return np.array(p.Coord()), np.array([u.Coord(), v.Coord()]).T


def refine(left, right, target=5.e-7, material=None, *, sampler, extended=False, redistribute=False, wide=False):
    # Common chord parameter, in increasing trace order. Correct each
    # new station simultaneously on both supports. Only take the
    # minimum displacement normal to the local branch.
    (a, t, ua), (b, _, ub) = left, right
    q = np.column_stack((ua, ub))

    smooth = material is not None and material[3]

    def correct(x,reach):
        nearest,best = x,np.inf
        start = x.copy()
        for k in range(10):
            p, l = surface_derivative(a,x[:2])
            z, r = surface_derivative(b,x[2:])
            err = p-z
            # An extrapolated Newton trial can overflow a squared
            # norm long before its coordinates become nonfinite.
            if np.max(np.abs(err))>1.e150:
                return start
            d = np.linalg.norm(err)
            if not np.isfinite(d) or not np.isfinite(l).all() or not np.isfinite(r).all():
                return start
            if k==0:
                limit = max(1.e-6, reach*.15, d*6)
                origin = 0.5*(p+z)
            if np.linalg.norm(0.5*(p+z)-origin)>limit:
                return start
            if d<best:
                nearest,best = x,d
            if d<target/16:
                break
            jac = np.column_stack((l,-r))
            lengths = np.maximum(np.linalg.norm(jac,axis=0),1.e-15)
            if not np.isfinite(lengths).all():
                return start
            step = np.linalg.lstsq(jac/lengths, err, rcond=.001 if smooth else 1.e-5)[0]
            if np.linalg.norm(step)>limit*2:
                step = np.linalg.lstsq(jac/lengths, err, rcond=.1)[0]
            x = x-step/lengths
        return nearest if extended or material is not None else (x if k<9 else start)

    batch = correction(sampler,a,b,target,smooth,extended or material is not None,correct)
    if material is not None:
        t,q,crossing,_ = material
        if crossing:
            # The interpolants above are Newton seeds only.
            if len(t)>2:
                q[1:-1] = batch(q[1:-1],t[2:]-t[:-2])
    best = (np.inf,t,q)
    probes = np.arange(1,8)/8 if redistribute else np.array([.25,.5,.75])
    if redistribute:
        scale = np.maximum(np.ptp(q,axis=0),1.e-6)
    for _ in range(32 if extended else 20):
        if redistribute:
            # A short spatial chord can straddle a long inverse turn.
            # Recompute the product-space lengths after *each* correction
            # so clustered inserts do not create an artificial cubic spike.
            sizes = np.linalg.norm(np.diff(q/scale,axis=0),axis=1)
            if not np.all(sizes>0):
                break
            t = np.r_[0,np.cumsum(sizes)]*(left[1][-1]/sum(sizes))
            if not np.all(np.diff(t)>0):
                break
        c = make_interp_spline(t, q, k=min(3,len(t)-1))
        u = t[:-1,None]+np.diff(t)[:,None]*probes
        loc = c(u.ravel())
        delta = sampler.evaluate(a,loc[:,:2]) - sampler.evaluate(b,loc[:,2:])
        dist = np.linalg.norm(delta,axis=1).reshape(-1,len(probes))
        # A few ulps can break ties between two refinement iterations
        # on a stationary branch. Keep the original OCCT ordering for
        # competing maxima and points very close to the split threshold.
        maximum = float(dist.max())
        if maximum >= target-1.e-10:
            near = (dist >= maximum-1.e-10) | (abs(dist-target)<=1.e-10)
            for j in np.flatnonzero(near):
                x = loc[j]
                dist.flat[j] = a.Value(*x[:2]).Distance(b.Value(*x[2:]))
            maximum = float(dist.max())
        # A cubic projection can run outside a tiny source knot span.
        # Stop a divergent refinement and allow the chart retry.
        if not np.isfinite(maximum) or maximum > max(50. if wide else .01,1000*best[0]):
            break
        if maximum < best[0]:
            best = (maximum,t,q)
        ids = np.flatnonzero(dist.max(axis=1)>target)
        if not len(ids) or len(t)>(9000 if wide else 4096 if extended else 2400 if material is not None else 400):
            break
        extra = u[ids,len(probes)//2]
        new = batch(c(extra),np.diff(t)[ids])
        t = np.r_[t,extra]
        order = np.argsort(t)
        t = t[order]
        q = np.vstack((q,new))[order]
    _,t,q = best
    return (a,t,q[:,:2]), (b,t,q[:,2:])


def cap_pair(left, right, arc, maps, sampler, target=5.e-7):
    """Follow a regular cap branch in its free source coordinate.

    Sampling the common spatial chord can make the source parameter
    double back. Bisect in material u and recover v at the fixed end
    time. Every inserted pair must agree on the two exchange supports.
    """
    (a,t,x), (b,_,y) = left,right
    if b not in maps or not arc[0]['source1'].startswith(('Start','End')):
        return None
    transform, solve = maps[b][:2]
    direction = np.sign(x[-1,0]-x[0,0])
    if not np.all(direction*np.diff(x[:,0]) > 0):
        return None
    q = np.c_[x,y]
    for _ in range(24):
        u = t[-1]*(q[:,0]-q[0,0])/(q[-1,0]-q[0,0])
        if len(q)>4096 or not np.all(np.diff(u)>0):
            return None
        fit = make_interp_spline(u,q,k=min(len(q)-1,3))
        probes = u[:-1,None]+np.diff(u)[:,None]*np.arange(1,8)/8
        xx = fit(probes.ravel())
        delta = sampler.evaluate(a,xx[:,:2])-sampler.evaluate(b,xx[:,2:])
        err = np.linalg.norm(delta,axis=1).reshape(-1,7)
        if not np.isfinite(err).all():
            return None
        ids = np.flatnonzero(err.max(1)>target)
        if not len(ids):
            return (a,u,q[:,:2]),(b,u,q[:,2:])
        mid = .5*(q[ids,:2]+q[ids+1,:2])
        roots = solve(np.c_[mid,np.full(len(ids),float(arc[0]['t1']))])
        if roots is None:
            return None
        extra = np.c_[roots[:,:2],transform(roots)]
        delta = sampler.evaluate(a,extra[:,:2])-sampler.evaluate(b,extra[:,2:])
        if not np.all(np.linalg.norm(delta,axis=1)<=target):
            return None
        q = np.insert(q,ids+1,extra,axis=0)
    return None


def section_pair(left, right, sampler, target=5.e-7, *, metric=None, boundary=False):
    """Subdivide an intersection in the product of its two parameter planes.

    Cubic interpolation across unequal knot spans can double back before
    Newton correction. Instead start at the midpoint of each failed chord
    and solve A(u,v)=B(s,t) in the plane normal to that chord. Recompute
    the common parameter from the corrected polygon. Original stations
    are never moved. A singular section gives no replacement.
    """
    (a,t,x), (b,_,y) = left,right
    q = np.column_stack((x,y))
    size = np.ptp(q,axis=0)
    fixed = (size<1.e-6) if boundary else np.zeros(4,dtype=bool)
    scale = np.where(size>1.e-10,size,1.)
    scale[fixed] = 1.
    if metric=='native':
        scale[:] = 1.

    def midpoint(l,r):
        x = .5*(l+r)
        n = (r-l)/scale
        frame = basis(n,fixed) if metric else None
        for _ in range(30 if metric else 15):
            p,ja = surface_derivative(a,x[:2])
            z,jb = surface_derivative(b,x[2:])
            d = z-p
            if np.linalg.norm(d)<target*(.08 if metric else .05):
                return x
            jac = np.column_stack((ja,-jb))*scale
            try:
                if frame is None:
                    dx = np.linalg.solve(np.vstack((jac,n)),np.r_[d,0.])
                else:
                    if not frame.size or not np.isfinite(jac).all():
                        return None
                    dx = frame@np.linalg.lstsq(jac@frame,d,rcond=1.e-9)[0]
            except np.linalg.LinAlgError:
                return None
            x += scale*dx
            if not np.isfinite(x).all() or np.linalg.norm((x-l)/scale)>2*np.linalg.norm(n):
                return None
        return None

    for _ in range(30):
        u = np.r_[0,np.cumsum(np.linalg.norm(np.diff(q/scale,axis=0),axis=1))]
        if len(u)>(4000 if metric else 1500) or not np.all(np.diff(u)>0):
            return None
        u *= t[-1]/u[-1]
        fit = make_interp_spline(u,q,k=min(len(u)-1,3))
        probes = (u[:-1,None]+np.diff(u)[:,None]*np.arange(1,8)/8).ravel()
        xx = fit(probes)
        gap = sampler.evaluate(a,xx[:,:2])-sampler.evaluate(b,xx[:,2:])
        if not np.isfinite(gap).all():
            return None
        err = np.linalg.norm(gap,axis=1).reshape(-1,7)
        ids = np.flatnonzero(err.max(1)>target)
        if not len(ids):
            return (a,u,q[:,:2]),(b,u,q[:,2:])
        extra = [midpoint(q[j],q[j+1]) for j in ids]
        if any(x is None for x in extra):
            return None
        q = np.insert(q,ids+1,extra,axis=0)
    return None


def bounded_step(uv, jac, delta, bounds):
    """Solve the two-variable linearized projection on a closed chart."""
    step = np.linalg.lstsq(jac,delta,rcond=1.e-8)[0]
    trial = uv + step
    clipped = np.clip(trial,*bounds.T)
    if np.array_equal(trial,clipped):
        return trial
    # Holding one coordinate at the boundary changes the optimum
    # along the other unless the two tangents are orthogonal.
    def cost(q):
        return np.linalg.norm(delta-jac@(q-uv))

    best = clipped
    for fixed in (0,1):
        free = 1-fixed
        tangent = jac[:,free]
        square = tangent@tangent
        if square <= 0.:
            continue
        for limit in bounds[fixed]:
            if abs(limit-uv[fixed])>1.e-4:
                continue
            residual = delta-jac[:,fixed]*(limit-uv[fixed])
            q = uv.copy()
            q[fixed] = limit
            q[free] = np.clip(uv[free]+(tangent@residual)/square,*bounds[free])
            if cost(q)<cost(best):
                best = q
    return best


def wire_parameters(wire,traces):
    rows, args = [], []
    for row in wire:
        side = str(1 + int(row['side']))
        samples = traces[int(row['arc'])]
        if row['reversed'] == 'true':
            samples = samples[::-1]
        rows.append(samples)
        args.extend([[float(q[k+side]) for k in 'uvt'] for q in samples])
    return rows,np.array(args)


def polar_groups(todo,errors,traces):
    """Pair only isolated opposite windings. A contractible circuit stands alone."""
    by_face = {}
    for i,wire in todo:
        if i not in errors:
            continue
        _,params = wire_parameters(wire,traces)
        angle = np.unwrap(params[:,0])
        winding = (angle[-1]-angle[0])/(2*np.pi)
        if abs(winding)<1.e-8:
            yield [(i,wire,params)]
        elif abs(abs(winding)-1)<1.e-8:
            by_face.setdefault(wire[0]['source'],[]).append((winding,(i,wire,params)))
    for group in by_face.values():
        if len(group)==2 and group[0][0]*group[1][0]<0:
            yield [row for _,row in group]


def polar_retry(get,group,traces):
    label = group[0][1][0]['source']
    sheet,uv = get.polar(label,np.vstack([p for _,_,p in group]))
    results = {}
    start = 0
    for i,wire,p in group:
        part = uv[start:start+len(p)].copy()
        start += len(p)
        results[i] = prepare(lambda *_: (sheet,part,True),wire,traces,True,'polar')
    return results


def prepare(get,wire,traces,dense=False,profile=False,*,starts=()):
    name = wire[0]['source']
    rows,params = wire_parameters(wire,traces)
    pinches = [int(sum(map(len,rows[:j]))) for j,r in enumerate(wire)
               if len(wire)>1 and r["arc"]==wire[j-1]["arc"]]
    s = get(name,params,dense,profile,pinches,starts)
    if s is None:
        if profile=='adaptive':
            raise ValueError('surface residual')
        if name.startswith('Face') and profile!='oblique':
            if not profile:
                return prepare(get,wire,traces,dense,True,starts=starts)
            return prepare(get,wire,traces,dense,'oblique',starts=starts)
        raise ValueError('unsupported '+name.split('(')[0])
    explicit_contact = False
    if isinstance(s,tuple):
        if len(s) == 3:
            s, coords, explicit_contact = s
        else:
            s, coords = s
    else:
        coords = params[:,[0,2] if name.startswith('Edge') else [0,1]]
    # Unwrap the ordered circuit before restoring individual coedge
    # directions. Each coedge needs the winding inherited from its
    # predecessor, including when the cut occurs exactly at a vertex.
    if s.IsUPeriodic():
        coords[:,0] = np.unwrap(coords[:,0], period=s.UPeriod())
    start = 0
    curves = {}
    worst = 0.
    for row, samples in zip(wire,rows):
        pts = np.array([[float(q[k]) for k in 'xyz'] for q in samples])
        uv = coords[start:start+len(samples)]
        start += len(samples)
        for i,(p,(a,b)) in enumerate(zip(pts,uv)):
            error = s.Value(a,b).Distance(gp_Pnt(*p))
            generator = explicit_contact == 'generator'
            if (profile=='oblique' or generator or (dense and name.startswith('Face'))) and 1.e-8 < error < (1.e-3 if generator else 2.e-4):
                # At a smooth join each face has its own time root.
                # Project the common 3D station onto this local chart.
                origin,du,dv = gp_Pnt(),gp_Vec(),gp_Vec()
                bounds = np.asarray(s.Bounds()).reshape(2,2)
                for _ in range(3):
                    s.D1(*uv[i],origin,du,dv)
                    jac = np.array([du.Coord(),dv.Coord()]).T
                    if i==0 or i==len(uv)-1:
                        q = bounded_step(uv[i],jac,p-origin.Coord(),bounds)
                    else:
                        step = np.linalg.lstsq(jac,p-origin.Coord(),rcond=1.e-8)[0]
                        q = np.clip(uv[i]+step,*bounds.T)
                    # Oblique coordinates can be strongly compressed
                    # in space. Permit a larger parameter correction
                    # only if the physical tangent step stays local.
                    travel = np.linalg.norm(q-[a,b])
                    if travel>1.e-4 and ((profile!='oblique' and not generator) or travel>1.e-3
                                          or np.linalg.norm(jac@(q-uv[i]))>4*error):
                        break
                    residual = s.Value(*q).Distance(gp_Pnt(*p))
                    if residual>=error:
                        break
                    uv[i],error = q,residual
            if explicit_contact and 1.e-6 < error < 1.e-5:
                # A shared smooth join carries the contact time of one
                # side. Recover the local coordinates on the other
                # surface without moving the common 3D target.
                origin,du,dv = gp_Pnt(),gp_Vec(),gp_Vec()
                s.D1(a,b,origin,du,dv)
                jac = np.array([du.Coord(),dv.Coord()]).T
                step = np.linalg.lstsq(jac,p-origin.Coord(),rcond=1.e-9)[0]
                bounds = np.asarray(s.Bounds()).reshape(2,2)
                if (np.linalg.norm(jac*step) < 4*error and abs(step[0]) < 4.e-5
                        and abs(step[1]) < 1.e-7):
                    q = np.clip(uv[i]+step,*bounds.T)
                    residual = s.Value(*q).Distance(gp_Pnt(*p))
                    if residual < error:
                        uv[i],error = q,residual
            if not np.isfinite(error):
                raise ValueError('nonfinite surface station')
            worst = max(worst,error)
        if worst > 1.e-6:
            if name.startswith('Face') and not dense and (worst < 1.e-2 or name in get.ruled or name in get.tori):
                return prepare(get,wire,traces,True,profile,starts=starts)
            if name.startswith('Face') and not profile:
                return prepare(get,wire,traces,dense,True,starts=starts)
            if name.startswith('Face') and profile is True:
                return prepare(get,wire,traces,dense,'oblique',starts=starts)
            if profile=='oblique' and name in get.spline_contacts and worst < .01:
                return prepare(get,wire,traces,True,'adaptive',starts=starts)
            raise ValueError('surface residual')
        chord = np.linalg.norm(np.diff(pts, axis=0),axis=1)
        if min(chord) < 1.e-9:
            raise ValueError('coincident stations')
        t = np.r_[0., np.cumsum(chord)]
        if row["reversed"]=="true":
            t,uv = t[-1]-t[::-1], uv[::-1]
        curves[int(row["arc"]),int(row["side"])] = (s,t,uv)
    return curves,worst

def pcurve(t, uv):
    c = make_interp_spline(t, uv, k=min(3,len(t)-1))
    poles = array(TColgp_Array1OfPnt2d, c.c, lambda q: gp_Pnt2d(*q))
    return c, Geom2d_BSplineCurve(poles, *knots(c.t), c.k)


def panel(wire,curves,lift_tol=1.e-7,*,check_face=True,sampler=None,cache=None,screen=False):
    # Check connectivity and paired samples even when full geometric
    # validation is deferred to the solid with shared spatial edges.
    builder = BRepBuilderAPI_MakeWire()
    edge_checks = {}
    ring = []
    chart = None
    edges = {}
    for row in wire:
        key = int(row["arc"]),int(row["side"])
        s,t,uv = curves[key]
        # Parameter increases in solver order on both faces. Reverse
        # traversal only, so the probes and the final lift use the same
        # clamped pcurve even if shell orientation changes later.
        c, pc = pcurve(t,uv)
        if screen:
            if chart is None:
                chart = s
            screen = chart is s and not s.IsUPeriodic() and not s.IsVPeriodic()
            ring.append((c,row["reversed"]=="true"))
        probes = (t[:-1,None] + np.diff(t)[:,None]*np.arange(1,8)/8).ravel()
        xy = c(probes)
        xyz = (sampler.evaluate(s,xy) if sampler is not None else
               np.array([s.Value(a,b).Coord() for a,b in xy]))
        if not np.isfinite(xyz).all():
            raise ValueError('nonfinite trim sample')
        edge_checks[key] = xyz
        if cache is not None:
            cache[key] = (curves[key],pc,None)
        edge = BRepBuilderAPI_MakeEdge(pc, s)
        if not edge.IsDone():
            raise ValueError('edge construction')
        use = edge.Edge()
        if row["reversed"] == "true":
            use.Reverse()
        builder.Add(use)
        edges[key] = builder.Edge()
        if not builder.IsDone():
            raise ValueError('wire connectivity')
    w = builder.Wire()
    if not w.Closed():
        raise ValueError('open wire')
    # Only the initial crossing search on a complete network may
    # defer this lift. Trial repairs and the final sewing stay strict.
    if not check_face or (screen and simple_wire(ring)):
        return edge_checks
    face = BRepBuilderAPI_MakeFace(s,w,True).Face()
    if not BRepLib.BuildCurves3d_s(face, lift_tol):
        raise ValueError('3D lift')
    if not BRepCheck_Analyzer(face).IsValid():
        # At a pinch the standard spatial lift can fail the
        # same-parameter check. Rebuild before rejecting the chart.
        if lift_tol>1.e-8:
            return panel(wire,curves,1.e-8,sampler=sampler,cache=cache)
        raise Crossing(crossing_keys(face,edges))
    # Retain only fully checked standard lifts. A seam, a tighter cut,
    # or a replacement pcurve must go through the ordinary shared lift.
    if cache is not None and lift_tol==1.e-7:
        for key,edge in edges.items():
            lift = BRep_Tool.Curve_s(edge,0.,0.)
            curve,pc,_ = cache[key]
            if (isinstance(lift,Geom_BSplineCurve) and not lift.IsPeriodic()
                    and (lift.FirstParameter(),lift.LastParameter())==BRep_Tool.Range_s(edge)
                    and BRep_Tool.Tolerance_s(edge)<=1.e-6):
                cache[key] = (curve,pc,lift)
    return edge_checks

def source_cycles(wires,traces,angular=(),edge_periods=None):
    # Classify nested loops on the same source chart before constructing
    # faces. A hole may touch many generators around its perimeter.
    # A complete turn on an edge sheet cannot bound a disk by itself.
    periods = {name:2*np.pi for name in angular}
    periods.update(edge_periods or {})
    by_source = defaultdict(dict)
    pending = set()
    for i,wire in wires.items():
        source = wire[0]['source']
        p = traces[int(wire[0]['arc'])][0]
        if all(q['kind']=='Tangent' and q['source1']==p['source1'] and
               q['source2']==p['source2'] for q in
               (traces[int(r['arc'])][0] for r in wire)):
            pending.add(i)
        uv = np.array([[float(q[k+str(1+int(r['side']))]) for k in 'uvt']
                       for r in wire for q in traces[int(r['arc'])][
                           ::-1 if r['reversed']=='true' else 1]])
        # Comparing raw angles draws a false chord through the entire
        # chart at its periodic cut. Lift the ordered loop first.
        if source.startswith('Edge'):
            # An edge sheet is parameterized by edge position and
            # trajectory time. The material v coordinate is unused.
            uv = uv[:,[0,2]]
        period = periods.get(source)
        if period:
            try:
                uv[:,0] = lift_rings(uv[:,0],period)
            except ValueError:
                continue
        by_source[source][i] = uv
    groups = []
    for source,loops in by_source.items():
        if len(loops)<2:
            continue
        period = periods.get(source)
        bounds = {i:(p.min(0),p.max(0)) for i,p in loops.items()}
        containers = defaultdict(list)
        for i,p in loops.items():
            a,b = bounds[i]
            for j,q in loops.items():
                c,d = bounds[j]
                if i==j:
                    continue
                shift = np.zeros_like(a)
                if period:
                    shift[0] = period*np.rint(((c[0]+d[0])-(a[0]+b[0]))/(2*period))
                if (np.any(a+shift<c) or np.any(b+shift>d)
                        or (np.array_equal(a+shift,c) and np.array_equal(b+shift,d))):
                    continue
                if encloses(q[:,:2],(p+shift)[:,:2]):
                    containers[i].append(j)
        # Alternate outer and inner loops in order of containment. Look
        # for exactly one immediate parent. source_panel will also
        # require a single regular contact chart on every grouped ring.
        parents = defaultdict(list)
        for i,candidates in list(containers.items()):
            depth = len(candidates)
            if depth%2:
                outer = [j for j in candidates if len(containers.get(j,()))==depth-1]
                if len(outer)==1:
                    parents[outer[0]].append(i)
        groups.extend([i,*holes] for i,holes in parents.items())
    return groups,pending


def encloses(outer,inner):
    # A half-open ray counts a vertex exactly once. Check every
    # station. OCCT independently checks the actual spline boundaries
    # on the assembled face, including intersections between wires.
    a,b = outer[:-1],outer[1:]
    if not np.array_equal(outer[0],outer[-1]):
        return False
    for x,y in inner[:-1]:
        side = (a[:,1]>y)!=(b[:,1]>y)
        left = (b[:,0]-a[:,0])*(y-a[:,1])-(b[:,1]-a[:,1])*(x-a[:,0])
        if np.count_nonzero(side & ((left>0)==(b[:,1]>a[:,1])))%2==0:
            return False
    return True


def ring_coordinates(wire,curves):
    return np.concatenate([curves[int(r['arc']),int(r['side'])][2][
        ::-1 if r['reversed']=='true' else 1] for r in wire])


def source_panel(get,group,traces):
    # Verify nesting again in the actual exchange chart. The support
    # residual check rejects incompatible time branches.
    sizes = [sum(len(traces[int(r['arc'])]) for r in w) for w in group]
    curves,error = prepare(get,[r for w in group for r in w],traces,starts=np.cumsum(sizes[:-1]))
    for i,wire in enumerate(group):
        uv = ring_coordinates(wire,curves)
        if i==0:
            outer = uv
        elif not encloses(outer,uv):
            if separated(group,curves):
                return curves,error,True
            raise ValueError('contact rings on different branches')
        x,y = uv.T
        area = np.sum(x[:-1]*y[1:]-x[1:]*y[:-1])
        if area==0 or not np.array_equal(uv[0],uv[-1]):
            raise ValueError("irregular source circuit")
        if (area>0)==(i>0):
            wire.reverse()
            for row in wire:
                row['reversed'] = str(row['reversed']!='true').lower()
    return curves,error,False

def cut_support(surface,ring,curves):
    # Restrict only at existing knots enclosing the convex hull of all
    # trim control points. This preserves every parameter and avoids
    # duplicating an entire spline net on each side of a pinch.
    if (not isinstance(surface,Geom_BSplineSurface)
            or surface.IsUPeriodic() or surface.IsVPeriodic()):
        return surface
    poles = []
    for row in ring:
        _,t,uv = curves[int(row['arc']),int(row['side'])]
        poles.append(make_interp_spline(t,uv,k=min(3,len(t)-1)).c)
    limits = []
    for x,knots in zip(np.concatenate(poles).T,(surface.UKnots(),surface.VKnots())):
        values = np.array(list(knots))
        l = np.searchsorted(values,min(x),side='left')-1
        r = np.searchsorted(values,max(x),side='right')
        limits.extend([values[max(0,l)],values[min(len(values)-1,r)]])
    if tuple(limits)!=surface.Bounds():
        surface.Segment(*limits)
    return surface


def crosses_trim(first, last, curves):
    """Screen a proposed straight cut against the actual UV splines.

    The signed distance to the line is a scalar spline in the same basis.
    A sign change brackets a crossing. Reject only if the entire bracket
    projects strictly inside the segment, using the convex hull of the
    active poles. Ambiguous contacts still get full OCCT validation.
    """
    delta = last-first
    length = np.linalg.norm(delta)
    if length<=1.e-10:
        return False
    along = delta/length
    normal = np.array([-along[1],along[0]])
    for _,t,uv in curves:
        offset = uv-first
        height = offset@normal
        crosses = (((height[1:] > 1.e-10) & (height[:-1] < -1.e-10)) |
                   ((height[1:] < -1.e-10) & (height[:-1] > 1.e-10)))
        if not crosses.any():
            continue
        # Interpolation knots form a subset of the input stations.
        spline = make_interp_spline(t,uv,k=min(3,len(t)-1))
        spans = np.searchsorted(spline.t,t[:-1][crosses],side='right')-1
        projection = (spline.c-first)@along
        active = projection[spans[:,None]-np.arange(spline.k+1)]
        if ((active>1.e-10) & (active<length-1.e-10)).all(1).any():
            return True
    return False


def tangent_pinches(prepared, traces, original, curves, sampler, next_id, grouped=()):
    """Split a tangent trim through a rank-one return on an edge sheet.

    The return has two opposite uses meeting at the singular station.
    When the generator velocity runs along the source edge it is also
    tangent to the incident source face. In this case a straight cut
    across the chart would cross the boundary. Split the tangent edge
    on both panels and use the existing return vertex on both pieces.
    """
    from scipy.optimize import least_squares
    owners = {}
    # The adjacent tangent can belong to an outer ring with holes.
    # Split it before any ring has entered the OCCT edge cache.
    circuits = [wire for wire,_ in prepared]
    circuits.extend(wire for rings,_ in grouped for wire in rings)
    for wire in circuits:
        for row in wire:
            owners[int(row['arc']), int(row['side'])] = wire
    cuts = {}
    result = []
    for wire, error in prepared:
        returns = [j for j,r in enumerate(wire) if r['arc']==wire[j-1]['arc']]
        if len(wire)<3 or len(returns)!=1 or not wire[0]['source'].startswith('Edge'):
            result.append((wire,error))
            continue
        j = returns[0]
        ring = wire[j:]+wire[:j]
        tip = ring[0]
        arc, side = int(tip['arc']),int(tip['side'])
        sheet, _, visits = original[arc,side]
        end = -1 if tip['reversed']=='true' else 0
        p = visits[end]
        if (traces[arc][0]['kind']!='Crossing' or
                not np.array_equal(p,original[arc,1-side][2][end])):
            result.append((wire,error))
            continue
        target, jac = surface_derivative(sheet,p)
        scale = np.linalg.norm(jac,axis=0)
        if np.any(scale==0) or np.linalg.norm(np.cross(*jac.T))>1.e-7*np.prod(scale):
            result.append((wire,error))
            continue
        candidates = []
        for pos,row in enumerate(ring[1:-1],1):
            i, k = int(row['arc']),int(row['side'])
            if i in cuts or traces[i][0]['kind']!='Tangent':
                continue
            other = owners.get((i,1-k))
            if not other or not other[0]['source'].startswith('Face'):
                continue
            _,_,uv = original[i,k]
            # Require a unique, interior material bracket on the
            # incident tangent. Never identify nearby points by XYZ.
            for n,(a,b) in enumerate(zip(uv,uv[1:]),1):
                if np.all((p-a)*(p-b)<0):
                    step = (b-a)*scale
                    fraction = ((p-a)*scale)@step/(step@step)
                    if np.linalg.norm((p-a)*scale-fraction*step)<.05*np.linalg.norm(step):
                        candidates.append((pos,i,k,other,n,fraction))
        if len(candidates)!=1:
            result.append((wire,error))
            continue
        pos,i,k,other,n,fraction = candidates[0]
        _,_,uv = original[i,k]
        face,_,xy = original[i,1-k]
        l,r = xy[n-1:n+1]
        root = least_squares(lambda q: surface_derivative(face,q)[0]-target,
                             l+fraction*(r-l),jac=lambda q: surface_derivative(face,q)[1],
                             gtol=1.e-13,xtol=1.e-13)
        if (not root.success or np.linalg.norm(root.fun)>1.e-8 or
                np.any((root.x-l)*(root.x-r)>0)):
            result.append((wire,error))
            continue

        def halves(row):
            pieces = [row,dict(row,arc=str(next_id))]
            return pieces[::-1] if row['reversed']=='true' else pieces

        first,last = halves(ring[pos])
        children = [ring[:pos]+[first],[last]+ring[pos+1:]]
        neighbor = [q for row in other for q in
                    (halves(row) if int(row['arc'])==i else [row])]
        trial = curves.copy()
        segments = [(np.vstack([uv[:n],p]), np.vstack([xy[:n],root.x])),
                    (np.vstack([p,uv[n:]]), np.vstack([root.x,xy[n:]]))]
        try:
            for index,(x,y) in zip((i,next_id),segments):
                xyz = sampler.evaluate(sheet,x)
                chord = np.linalg.norm(np.diff(xyz,axis=0),axis=1)
                if min(chord)<1.e-9:
                    raise ValueError('degenerate tangent split')
                t = np.r_[0.,np.cumsum(chord)]
                trial[index,k],trial[index,1-k] = refine((sheet,t,x),(face,t,y),sampler=sampler)
            # Each child carries one use of the returning edge. OCCT
            # distinguishes their two pcurves by support identity.
            for child in children:
                copy = sheet.Copy()
                for use in child:
                    key = int(use['arc']),int(use['side'])
                    _,t,x = trial[key]
                    trial[key] = copy,t,x
            checks = {key:x for part in [*children,neighbor]
                      for key,x in panel(part,trial,sampler=sampler).items()}
            if any(np.max(np.linalg.norm(checks[a,0]-checks[a,1],axis=1))>1.e-6
                   for a in (i,next_id,arc)):
                raise ValueError('inconsistent tangent split')
        except ValueError:
            result.append((wire,error))
            continue
        curves.update(trial)
        other[:] = neighbor
        result.extend((child,error) for child in children)
        # Record the inherited far end before shortening the old arc.
        cuts[next_id] = (tip,dict(arc=str(i),reversed='true'))
        cuts[i] = (dict(arc=str(i),reversed='false'),tip)
        next_id += 1
    return result,cuts,next_id


def split_pinch(wire, curves, index):
    # Two successive uses of one self-intersection on a nonperiodic
    # sheet cannot be exported as an ordinary seam. Divide the chart
    # at the pinch, retaining the two distinct pcurves on its support.
    def key(row):
        return int(row['arc']),int(row['side'])
    def area(ring,local):
        x,y = ring_coordinates(ring,local).T
        return np.sum(x[:-1]*y[1:] - x[1:]*y[:-1])
    def divide(wire, index, local):
        # Work on a local set of coedges so a failed second cut
        # cannot leave the first one attached to a different patch.
        for j,row in enumerate(wire):
            prev = wire[j-1]
            if row['arc']!=prev['arc'] or row['reversed']==prev['reversed']:
                continue
            ordered = wire[j:]+wire[:j]
            sheet = local[key(row)][0]
            def point(use):
                return local[key(use)][2][-1 if use['reversed']=='true' else 0]
            first = point(row)
            order = sorted(range(2,len(wire)-1),key=lambda k:np.linalg.norm(point(ordered[k])-first))
            for k in order:
                last = point(ordered[k])
                if np.array_equal(first,last):
                    continue
                def cut(side):
                    return dict(source=row['source'],arc=str(index),side=str(side),
                                reversed='true' if side==0 else 'false')
                left,right = ordered[:k]+[cut(0)],ordered[k:]+[cut(1)]
                trial = local.copy()
                for side in range(2):
                    trial[index,side] = sheet,np.array([0.,1.]),np.array([first,last])
                if area(left,trial)*area(right,trial)<=0:
                    continue
                if crosses_trim(first,last,(local[key(r)] for r in wire)):
                    continue
                try:
                    # Check simple children first to reject cuts crossing
                    # a trim before attempting any further subdivisions.
                    children = sorted((left,right),key=len)
                    pieces,checks,added = [],{},{index:(row,ordered[k])}
                    for child in children:
                        result = divide(child,index+len(added),trial)
                        if result is None:
                            break
                        sub,verified,extra,trial = result
                        pieces.extend(sub)
                        checks.update(verified)
                        added.update(extra)
                    else:
                        return pieces,checks,added,trial
                except ValueError:
                    pass
            return None
        return [wire],panel(wire,local),{},local

    local = {key(use):curves[key(use)] for use in wire}
    try:
        result = divide(wire,index,local)
    except ValueError:
        return None
    if result is None:
        return None
    rings,checks,added,trial = result
    surface = local[key(wire[0])][0]
    # OCCT keys pcurves by surface identity. A nonperiodic surface
    # needs a separate copy on each side of the self-intersection.
    for ring in rings:
        other = cut_support(surface.Copy(),ring,trial)
        for use in ring:
            _,t,p = trial[key(use)]
            curves[key(use)] = other,t,p
    return rings,checks,added


def join(folder, active, curves, builder, holes, cuts, cache, surgery=None):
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
    if surgery and surgery.ends:
        base = max(vertices)+1
        for j,xyz in enumerate(surgery.points):
            vertex = TopoDS_Vertex()
            builder.MakeVertex(vertex,gp_Pnt(*xyz),eps)
            vertices[base+j] = vertex
        # Read both old endpoints before assigning any new incidences.
        ends.update({(arc,bool(k)):ends[p] if isinstance(p,tuple) else base+p
                     for arc,pair in surgery.ends.items() for k,p in enumerate(pair)})
    for index,rows in cuts.items():
        for last,r in enumerate(rows):
            ends[index,bool(last)] = ends[int(r['arc']),r['reversed']=='true']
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
    # OCCT selects one of the two seam pcurves by edge orientation
    # *inside the forward face*. Normalize an annulus before binding
    # the pcurves, independently of the orientation in the shell.
    reverse_chart = set()
    for arc,pairs in owners.items():
        if len(pairs)!=2 or pairs[0][0]!=pairs[1][0] or arc not in cuts:
            continue
        index,r = pairs[0]
        if not curves[arc,int(r['side'])][0].IsUPeriodic():
            continue
        xy = ring_coordinates(active[index],curves)
        x,y = (xy-xy[0]).T
        if np.sum(x[:-1]*y[1:]-x[1:]*y[:-1])<0:
            reverse_chart.add(index)
    edges = {}
    for i,pairs in owners.items():
        edge = TopoDS_Edge()
        builder.MakeEdge(edge)
        returning = len(pairs) == 2 and pairs[0][0] == pairs[1][0]
        branches = {}
        saved = None
        for index,(_,row) in enumerate(pairs):
            key = i,int(row['side'])
            s,t,uv = curves[key]
            hit = cache.get(key)
            if hit is None or hit[0] is not curves[key]:
                _, pc = pcurve(t,uv)
            else:
                _,pc,lift = hit
                # OCCT lifts from the first support. Never substitute
                # the partner's curve, even on a very close seam.
                if index==0 and not returning and i not in cuts:
                    saved = lift
            if returning:
                branches[(row['reversed']=='true') ^ (pairs[0][0] in reverse_chart)] = pc
            else:
                builder.UpdateEdge(edge,pc,s,TopLoc_Location(),eps)
        if returning:
            # A single swept edge can return at a different time on
            # its own sheet. Preserve its two parameter curves.
            builder.UpdateEdge(edge,branches[False],branches[True],s,TopLoc_Location(),eps)
        if saved is not None and (saved.FirstParameter(),saved.LastParameter())==(t[0],t[-1]):
            builder.UpdateEdge(edge,saved,eps)
        builder.Range(edge,t[0],t[-1])
        for k, orientation in enumerate([TopAbs_FORWARD,TopAbs_REVERSED]):
            vertex = vertices[ends[i,bool(k)]]
            builder.Add(edge,vertex.Oriented(orientation))
        if not BRepLib.BuildCurves3d_s(edge,1.e-8 if i in cuts else 1.e-7):
            raise ValueError('failed to lift shared edge')
        # A STEP reader can trim a lift back to the nearest point to
        # its vertex, then insert a degenerate edge to cover the gap.
        # Interpolate the actual junctions on clamped exchange curves.
        # The endpoint basis functions are nonnegative and sum to at
        # most one. The displacement cannot exceed the larger change.
        lift = BRep_Tool.Curve_s(edge,0.,0.)
        if (isinstance(lift, Geom_BSplineCurve) and not lift.IsPeriodic()
                and lift.FirstParameter()==t[0] and lift.LastParameter()==t[-1]):
            for last,k,pole in [(False,1,1),(True,lift.NbKnots(),lift.NbPoles())]:
                point = BRep_Tool.Pnt_s(vertices[ends[i,last]])
                delta = point.Distance(lift.Pole(pole))
                if lift.Multiplicity(k)==lift.Degree()+1 and 1.e-8<delta<=eps:
                    lift.SetPole(pole,point)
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
    def make_wire(wire,reverse):
        w = TopoDS_Wire()
        builder.MakeWire(w)
        for row in (reversed(wire) if reverse else wire):
            n = int(row['arc'])
            s,_,_ = curves[n,int(row['side'])]
            builder.Add(w,edges[n].Reversed() if (row['reversed']=='true') ^ reverse else edges[n])
        w.Closed(True)
        return w
    inner = {i for group in holes.values() for i in group}
    for i,wire in enumerate(active):
        if i in inner:
            continue
        # Only a non-seam edge identifies the orientation unambiguously.
        row = next((r for r in reversed(wire)
                    if sum(j==i for j,_ in owners[int(r['arc'])])==1),wire[-1])
        n = int(row['arc'])
        s,_,_ = curves[n,int(row['side'])]
        # MakeFace normalizes the outer wire before holes are
        # added. Construct all rings in the common UV orientation,
        # then apply the shell orientation to the complete face.
        def ring(index):
            w = make_wire(active[index],i in reverse_chart)
            if i in holes and flips[i]:
                w.Reverse()
            return w
        maker = BRepBuilderAPI_MakeFace(s,ring(i),True)
        for h in holes.get(i,[]):
            maker.Add(ring(h))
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
    indexed_faces = faces.copy()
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
    print('sewn shells',len(sizes),'largest',sorted(sizes,reverse=True)[:8],
          flush=True)
    return shape, indexed_faces, edges


def report_crossings(faces, edges, active):
    """Map OCCT wire failures back to the two original solver arcs."""
    from OCP.BRepCheck import BRepCheck_Wire, BRepCheck_SelfIntersectingWire
    from OCP.TopAbs import TopAbs_WIRE
    from OCP.TopoDS import TopoDS
    from sweep_solid import explore

    def arc(edge):
        return next((i for i,e in edges.items() if edge.IsSame(e)), None)

    for i,face in faces.items():
        for wire in explore(face, TopAbs_WIRE):
            check = BRepCheck_Wire(TopoDS.Wire_s(wire))
            a,b = TopoDS_Edge(),TopoDS_Edge()
            if check.SelfIntersect(face,a,b)==BRepCheck_SelfIntersectingWire:
                print('Self-intersection on',active[i][0].get('source','cut'),
                      'between arcs',arc(a),arc(b),file=sys.stderr,flush=True)


def repair_crossings(prepared, curves, original, traces, sampler, cache, *, screen=False):
    """Retry a reported crossing on both sides before publishing either lift."""
    owners = {}
    ready = {}
    failures = []
    for wire,_ in prepared:
        for r in wire:
            owners[int(r['arc']),int(r['side'])] = wire
        if len(wire)>1 and any(r['arc']==wire[j-1]['arc'] for j,r in enumerate(wire)):
            continue
        try:
            ready[id(wire)] = panel(wire,curves,sampler=sampler,cache=cache,screen=screen)
        except Crossing as exc:
            failures.append((wire,exc.keys))
        except ValueError:
            pass
    for wire,keys in failures:
        if id(wire) in ready:
            continue
        for arc,side in keys:
            other = owners.get((arc,1-side))
            if not other or other is wire or (arc,side) not in original:
                continue
            if (arc,1-side) not in original:
                continue
            left,right = original[arc,0],original[arc,1]
            if left[0]!=curves[arc,0][0] or right[0]!=curves[arc,1][0]:
                continue
            boundary = traces[arc][0]['kind']=='Boundary'
            metrics = ['scaled','native','centripetal']
            if traces[arc][0]['kind']=='Crossing':
                metrics.append('chart')
            for metric in metrics:
                if metric=='chart':
                    from paired_section import paired_section
                    pair = paired_section(left,right,sampler,surface_derivative)
                elif metric=='centripetal':
                    # Uneven chord lengths can cause a loop even when
                    # every sampled point of both lifts agrees.
                    a,t,x = left
                    b,_,y = right
                    q = np.r_[0.,np.cumsum(np.sqrt(np.diff(t)))]
                    q *= t[-1]/q[-1]
                    if not np.all(np.diff(q)>0):
                        continue
                    pair = refine((a,q,x),(b,q,y),sampler=sampler,extended=True)
                else:
                    pair = section_pair(left,right,sampler,7.e-7,metric=metric,boundary=boundary)
                if pair is None:
                    continue
                trial = curves | {(arc,0):pair[0],(arc,1):pair[1]}
                pending = {}
                try:
                    first = panel(wire,trial,sampler=sampler,cache=pending)
                    pinched = len(other)>1 and any(r['arc']==other[j-1]['arc'] for j,r in enumerate(other))
                    if pinched:
                        # The neighbouring wire must remain splittable.
                        # The committed cut IDs are assigned later.
                        split = split_pinch(other,trial.copy(),max(i for i,_ in curves)+1)
                        if split is None:
                            continue
                        second = split[1]
                    else:
                        second = panel(other,trial,sampler=sampler,cache=pending)
                except ValueError:
                    continue
                gap = first[arc,side]-second[arc,1-side]
                if not np.all(np.linalg.norm(gap,axis=1)<=1.e-6):
                    continue
                curves[arc,0],curves[arc,1] = pair
                cache.update(pending)
                ready[id(wire)] = first
                if not pinched:
                    ready[id(other)] = second
                break
            if id(wire) in ready:
                break
    return ready,failures


def distinct_stations(arc):
    """Coalesce duplicate interior samples on both visits in solver order.

    Preserve the two vertices, material jumps and tangent reversals even
    if their images agree. A pinch needs both of its inverse branches.
    """
    if len(arc) <= 2:
        return arc
    xyz = np.array([[float(q[k]) for k in 'xyz'] for q in arc])
    if np.all(np.linalg.norm(np.diff(xyz, axis=0), axis=1) >= 1.e-9):
        return arc

    def duplicate(a, b):
        return (np.linalg.norm(xyz[a]-xyz[b]) < 1.e-9 and
                all(abs(float(arc[a][k])-float(arc[b][k])) < 1.e-9
                    for k in ('u1','v1','t1','u2','v2','t2')) and
                sum((float(arc[a][k])-float(arc[b][k]))**2
                    for k in ('tx','ty','tz')) < 1.e-8)

    def redundant_tip(a, b, c):
        # Junction clipping may leave the next station within the 3D
        # resolution of the vertex. Near a slow image the two inverse
        # lifts can still have a measurable displacement. Only remove
        # a station inside the same short initial material interval,
        # with the same direction and no visit change or wrap.
        if (arc[a].get('kind')!='Crossing' or np.linalg.norm(xyz[a]-xyz[b])>=1.e-9
                or np.dot(xyz[b]-xyz[a],xyz[c]-xyz[a])<=0.
                or sum((float(arc[a][k])-float(arc[b][k]))**2
                       for k in ('tx','ty','tz'))>=1.e-8):
            return False
        keys = ('u1','v1','t1','u2','v2','t2')
        x,y,z = np.array([[float(arc[i][k]) for k in keys] for i in (a,b,c)])
        d,v = y-x,z-x
        if np.max(abs(d))>1.e-8 or np.max(abs(d[[2,5]]))>=1.e-9:
            return False
        # Use one affine coordinate in the product chart. Independent
        # projection could pair different visits at a self contact.
        length2 = v@v
        advance = d@v
        return (0.<advance<1.e-4*length2
                and np.max(abs(d-(advance/length2)*v))<1.e-9)

    kept = [0]
    for i in range(1, len(arc)-1):
        if ((len(kept)==1 and redundant_tip(0,i,i+1)) or
                (i==len(arc)-2 and redundant_tip(-1,i,kept[-1]))):
            continue
        if not duplicate(kept[-1], i):
            kept.append(i)
    if len(kept)>1 and duplicate(kept[-1], -1):
        kept.pop()
    return [arc[i] for i in [*kept, -1]]


def main(folder, csv_path, dest=None, *, require_solid=False):
    start = perf_counter()
    sampler = TrimSampler()
    get = read_supports(folder / 'supports.jsonl', sampler)
    wires, traces = defaultdict(list), defaultdict(list)
    complete = True
    with open(folder / 'wires.csv') as f:
        for r in csv.DictReader(f):
            if r['closed']=='true':
                wires[int(r['wire'])].append(r)
            else:
                complete = False
    with open(csv_path) as f:
        for r in csv.DictReader(f):
            traces[int(r['arc'])].append(r)
    for i, arc in traces.items():
        traces[i] = get.resolve_turn(distinct_stations(arc))
    builder = BRep_Builder()
    ok, rejected = Counter(), Counter()
    active = []
    checks = {}
    gap = 0.
    curves, prepared = {}, []
    from fold_panels import install,merge,projected_pairs,reverses,resample
    incidence = defaultdict(set)
    with open(folder/'vertices.csv') as f:
        for row in csv.DictReader(f):
            incidence[row['vertex']].add((int(row['arc']),row['last']=='true'))
    get.two_way = {frozenset(v) for v in incidence.values() if len(v)==2}
    accepted = {}
    edits,regions,projected,charts = install(wires,traces,get,sampler,sys.modules[__name__],
                                             accepted=accepted)
    groups,pending = source_cycles({i:w for i,w in wires.items() if i not in edits},
                                   traces,get.angular,get.edge_periods)
    holes = {}
    grouped = []
    separate = []
    for group in groups:
        rings = [wires[i] for i in group]
        try:
            sub,error,disjoint = source_panel(get,rings,traces)
        except ValueError as exc:
            rejected[str(exc)] += len(group)
        else:
            curves.update(sub)
            (separate if disjoint else grouped).append((rings,error))
        pending.difference_update(group)
    rejected['unpaired cycles'] += len(pending)
    # Keep the main thread busy with ordinary supports while the
    # workers solve contact charts. Commit results in wire order so
    # STEP lifts and cut IDs do not depend on completion order.
    skip = pending.union(edits,*groups)
    todo = [(i,wire) for i,wire in wires.items() if i not in skip]
    with ThreadPoolExecutor(max_workers=min(4,os.cpu_count() or 1)) as pool:
        tasks = {i:pool.submit(prepare,get,wire,traces) for i,wire in todo
                 if i not in accepted and wire[0]['source'] in get.spline_contacts}
        ready = {i:accepted[i] for i,_ in todo if i in accepted}
        accepted.clear()
        retry_tori = {}
        for i,wire in todo:
            if i not in tasks and i not in ready:
                try:
                    ready[i] = prepare(get,wire,traces)
                except ValueError as exc:
                    if wire[0]['source'] in get.tori:
                        retry_tori[i] = exc
                    else:
                        rejected[str(exc)] += 1
        for group in polar_groups(todo,retry_tori,traces):
            try:
                ready.update(polar_retry(get,group,traces))
            except ValueError:
                pass
        for i,wire in todo:
            if i in retry_tori and i not in ready:
                exc = retry_tori[i]
                rejected[str(exc)] += 1
            if i in tasks:
                try:
                    ready[i] = tasks[i].result()
                except ValueError as exc:
                    rejected[str(exc)] += 1
            if i in ready:
                sub,error = ready.pop(i)
                prepared.append((wire,error))
                curves.update(sub)
    prepared.extend(regions)
    curves.update(projected)
    supports_done = perf_counter()
    original = curves.copy()
    def within_tolerance(left,right):
        a,t,x = left
        b,_,y = right
        probe = (t[:-1,None]+np.diff(t)[:,None]*np.arange(1,8)/8).ravel()
        fit = make_interp_spline(t,np.c_[x,y],k=min(3,len(t)-1))
        u,v = fit(probe).reshape(-1,2,2).transpose(1,0,2)
        delta = sampler.evaluate(a,u)-sampler.evaluate(b,v)
        return np.all(np.linalg.norm(delta,axis=1)<=1.e-6)

    def pair(i):
        if (i,0) in curves and (i,1) in curves:
            left, right = original[i,0],original[i,1]
            arc = traces[i]
            first = arc[0]
            if left[0] in get.rulings or right[0] in get.rulings:
                import ruling_contact
                result = ruling_contact.pair(left,right,arc,get,sampler,sys.modules[__name__],within_tolerance)
                if result is not None:
                    curves[i,0],curves[i,1] = result
                    return
            if (first['kind']=='Crossing' and first['source1'].startswith(('Edge','Face'))
                    and first['source1']==first['source2']):
                # Chord distance is quadratic in either source parameter
                # at an ordinary pinch. Reparameterize both inverse
                # branches together so each stays regular up to the tip.
                start,end = [p['t1']==p['t2'] and p['u1']==p['u2'] and p['v1']==p['v2']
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
            material = material_stations(left,right,arc,get.mappings)
            curves[i,0],curves[i,1] = refine(left,right,material=material,sampler=sampler)
    for i,side in curves:
        if not side:
            pair(i)
    def retry(i):
        # Near a stationary image, chord length poorly resolves the
        # two inverse visits. Use distance in the product of their
        # parameter planes. A cap instead has an exact time constraint.
        left,right = original[i,0],original[i,1]
        arc = traces[i]
        (a,t,x),(b,_,y) = left,right
        if arc[0]['kind']=='Cap':
            if b not in get.cap_maps:
                return
            candidate = cap_pair(left,right,arc,get.cap_maps,sampler)
            if candidate is not None and within_tolerance(*candidate):
                curves[i,0],curves[i,1] = candidate
                return
            material = material_stations(left,right,arc,get.cap_maps)
            if material is None:
                return
        else:
            if a==b:
                return
            steps = np.linalg.norm(np.diff(np.c_[x,y],axis=0),axis=1)
            if not np.all(np.isfinite(steps)) or steps.min()<=0:
                return
            q = np.r_[0.,np.cumsum(steps)]
            q *= t[-1]/q[-1]
            if np.any(np.diff(q)<=0):
                return
            left,right = (a,q,x),(b,q,y)
            material = None
        candidate = refine(left,right,material=material,sampler=sampler)
        if within_tolerance(*candidate):
            curves[i,0],curves[i,1] = candidate

    # Rebuilding a chart replaces its curve tuples. Do not repeat
    # seven probes per interval for pairs that have not changed.
    tested = {}
    def failed_pairs(kinds):
        # Use the same seven samples as panel(), including intervals
        # between the stations that were supplied by the tracer.
        failed = set()
        for i,side in curves:
            if side or (i,1) not in curves or traces[i][0]['kind'] not in kinds:
                continue
            left,right = curves[i,0],curves[i,1]
            old = tested.get(i)
            if old is None or old[0] is not left or old[1] is not right:
                tested[i] = left,right,within_tolerance(left,right)
            if not tested[i][2]:
                failed.add(i)
        return failed

    def rebuild(failed, time_retry):
        # Changing the graph of a face changes every trim on that
        # face. Recompute both pcurves from their original stations.
        changed = set()
        for j,(wire,_) in enumerate(prepared):
            ids = failed.intersection(int(r['arc']) for r in wire)
            if not ids:
                continue
            name = wire[0]['source']
            if int(wire[0]['wire']) in edits:
                continue
            if time_retry:
                if not name.startswith('Face') or name not in get.angular:
                    continue
                modes = [True]
            elif any(traces[i][0]['kind']=='Cap' for i in ids):
                if name not in get.spline_contacts:
                    continue
                modes = ['interior']
            elif any(traces[i][0]['kind']=='Smooth' for i in ids):
                modes = ['oblique',False]
            else:
                modes = [False]
            for mode in modes:
                try:
                    sub,error = prepare(get,wire,traces,True,mode)
                    break
                except ValueError:
                    pass
            else:
                continue
            prepared[j] = (wire,error)
            original.update(sub)
            curves.update(sub)
            changed.update(i for i,_ in sub)
        for i in changed:
            pair(i)

    # A dense graph can still miss a rapid change in contact time,
    # including on a transverse crossing. Use the time-refined chart
    # on affected cylinders and cones in the second pass.
    caps = failed_pairs({'Cap'})
    for i in caps:
        retry(i)
    # Keep the original supports when only the common cubic is
    # underresolved. Compare the best local projection at every
    # inserted station before changing either graph.
    for i in sorted(failed_pairs({'Boundary','Smooth','Tangent','Cap'})):
        left,right = original[i,0],original[i,1]
        candidate = refine(left,right,sampler=sampler,extended=True)
        if within_tolerance(*candidate):
            curves[i,0],curves[i,1] = candidate
    rebuild(failed_pairs({'Smooth','Tangent'}) |
            {i for i in caps if not within_tolerance(curves[i,0],curves[i,1])}, False)
    failed = failed_pairs({'Smooth','Tangent','Crossing'})
    rebuild(failed, True)
    for i in failed | caps:
        if traces[i][0]['kind'] in ('Cap','Crossing') and not within_tolerance(curves[i,0],curves[i,1]):
            retry(i)
    # Revisit only the remaining mismatches, using the original
    # stations so that unsuccessful projections do not accumulate.
    for i in sorted(failed_pairs({'Smooth','Tangent','Crossing','Cap','Boundary'})):
        left,right = original[i,0],original[i,1]
        candidate = section_pair(left,right,sampler)
        if candidate is None or not within_tolerance(*candidate):
            # Tangent supports can lose rank in a normal section.
            # Centripetal spacing reduces overshoot near short chords.
            a,t,x = left
            b,_,y = right
            q = np.r_[0.,np.cumsum(np.sqrt(np.diff(t)))]
            q *= t[-1]/q[-1]
            if np.any(np.diff(q)<=0):
                continue
            candidate = refine((a,q,x),(b,q,y),sampler=sampler)
        if not within_tolerance(*candidate) and traces[i][0]['kind']=='Crossing':
            candidate = refine(left,right,sampler=sampler,extended=True)
            if not within_tolerance(*candidate):
                candidate = refine(left,right,sampler=sampler,extended=True,redistribute=True)
        if within_tolerance(*candidate):
            curves[i,0],curves[i,1] = candidate
    for i in sorted(failed_pairs({'Fold','Smooth','Cap','Crossing'})):
        left,right = original[i,0],original[i,1]
        if left[0] not in charts and right[0] not in charts:
            continue
        candidate = refine(left,right,sampler=sampler,extended=True)
        if within_tolerance(*candidate):
            curves[i,0],curves[i,1] = candidate
            continue
        for candidate in projected_pairs(left,right,traces[i],{**get.mappings,**charts},
                                         sampler,sys.modules[__name__]):
            if within_tolerance(*candidate):
                curves[i,0],curves[i,1] = candidate
                break
    # A spatially accurate pair can still loop on one projected
    # sheet. Re-space corrections in the product of both UV planes.
    tested.clear()
    for i,k in projected:
        if (i,1-k) not in curves or traces[i][0]['kind']!='Crossing':
            continue
        if reverses(curves[i,k]):
            pair0 = original[i,0],original[i,1]
            candidate = refine(*pair0,sampler=sampler,extended=True,redistribute=True)
            if not any(map(reverses,candidate)) and within_tolerance(*candidate):
                curves[i,0],curves[i,1] = candidate
                continue
            for candidate in resample(pair0,traces[i],k,get,charts,sys.modules[__name__],sampler):
                if not any(map(reverses,candidate)) and within_tolerance(*candidate):
                    curves[i,0],curves[i,1] = candidate
                    break
    # A folded chart may leave a large gap between accurate stations.
    # Use constant-coordinate planes on a monotone crossing. At a
    # rank loss solve in both charts together, across the paired chord.
    from paired_section import paired_section
    for i in sorted(failed_pairs({'Fold','Smooth','Crossing'})):
        left,right = original[i,0],original[i,1]
        kind = traces[i][0]['kind']
        if kind=='Smooth' and (left[0] in get.rulings or right[0] in get.rulings):
            import ruling_contact
            try:
                (left,right),_ = ruling_contact.smooth(
                    (left,right),traces[i],int(left[0] not in get.rulings),
                    get,sampler,sys.modules[__name__])
            except (ValueError,ArithmeticError,np.linalg.LinAlgError):
                continue
        for axis in (range(4) if kind=='Crossing' else (4,)):
            candidate = paired_section(left,right,sampler,surface_derivative,axis)
            if candidate is not None and within_tolerance(*candidate):
                curves[i,0],curves[i,1] = candidate
                break
    # Try crossing repairs even for a complete network. If a local
    # lift fails, only a complete network can defer the final decision
    # to assemble() using its shared spatial edge.
    check_faces = (not complete or any(rejected.values())
                   or len(curves) != 2*len(traces))
    for rings,error in separate:
        if separated(rings,curves):
            prepared.extend((wire,error) for wire in rings)
        else:
            rejected['contact rings on different branches'] += len(rings)
    cache = {}
    def check_panel(wire):
        from ruling_contact import verify
        verify(wire,curves,get.rulings)
        if id(wire) in ready:
            return ready[id(wire)]
        return panel(wire,curves,check_face=check_faces,sampler=sampler,cache=cache)

    prepared,cuts,next_id = tangent_pinches(
        prepared,traces,original,curves,sampler,max(traces)+1,grouped)
    prepared,next_id = annuli(prepared,curves,cuts,next_id,panel)
    ready,failures = repair_crossings(prepared,curves,original,traces,sampler,cache,
                                      screen=not check_faces)
    from branch_surgery import attempt
    surgery,next_id = attempt(prepared,failures,ready,curves,original,traces,get,sampler,
                              cache,cuts,next_id,sys.modules[__name__])
    for plan in edits.values():
        merge(surgery,plan)
    from transverse_contact import split_creases
    next_id = split_creases(prepared,curves,original,traces,get.aligned,sampler,
                            sys.modules[__name__],surgery,ready,cache,next_id,within_tolerance)
    for rings,error in grouped:
        try:
            paired = {k:v for ring in rings for k,v in check_panel(ring).items()}
        except ValueError as exc:
            rejected[str(exc)] += len(rings)
            continue
        gap = max(gap,error)
        checks.update(paired)
        ok[rings[0][0]['source'].split('(')[0]] += 1
        holes[len(active)] = list(range(len(active)+1,len(active)+len(rings)))
        active.extend(rings)
    print('source panels', len(holes),'holes',sum(map(len,holes.values())),flush=True)
    # Put complex knot nets first. OCCT uses the first pcurve for
    # lifting a shared edge. The simpler neighbour is less sensitive
    # to a new projection on STEP import.
    def complexity(item):
        r = item[0][0]
        s = curves[int(r['arc']),int(r['side'])][0]
        if s in get.original_sizes:
            return get.original_sizes[s]
        return s.NbUPoles()*s.NbVPoles() if hasattr(s,'NbUPoles') else 0
    for wire,error in sorted(prepared,key=complexity,reverse=True):
        name = wire[0]['source']
        # A returning coedge can close in space even though the
        # two branches cannot form a seam on a nonperiodic support.
        pinch = len(wire)>1 and any(r['arc']==wire[j-1]['arc'] for j,r in enumerate(wire))
        if not pinch:
            try:
                paired = check_panel(wire)
            except ValueError as exc:
                rejected[str(exc)] += 1
                continue
            rings = [wire]
        else:
            split = split_pinch(wire,curves,next_id)
            if split is None:
                rejected['unresolved pinch'] += 1
                continue
            rings,paired,added = split
            cuts.update(added)
            next_id += len(added)
        gap = max(gap,error)
        ok[name.split('(')[0]] += len(rings)
        active.extend(rings)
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
    trims_done = perf_counter()
    part, faces, edges = join(folder,active,curves,builder,holes,cuts,cache,surgery)
    from trim_bounds import limit_extensions
    limit_extensions(part)
    for i,face in faces.items():
        if id(active[i]) in surgery.children and not BRepCheck_Analyzer(face).IsValid():
            raise ValueError("invalid face after branch surgery")
    expected_wires = Counter(len(holes.get(i,[]))+1 for i in holes)
    expected_wires[1] += sum(ok.values())-len(holes)
    expected = Counter(Counter(int(r["arc"]) for w in active for r in w).values())
    complete = complete and not any(rejected.values()) and set(gaps)==set(traces)|set(cuts)|set(surgery.ends)
    if complete and expected != Counter({2:len(gaps)}):
        raise ValueError('nonmanifold swept shell')
    try:
        part = finish(part, expected_wires, expected, complete=complete,
                      require_solid=require_solid, dest=dest)
    except ValueError:
        # Only diagnose rejected geometry. Preserve the original failure
        # even if OCCT cannot examine a malformed wire.
        try:
            report_crossings(faces, edges, active)
        except Exception as exc:
            print('Wire diagnostics failed',exc,file=sys.stderr)
        raise
    done = perf_counter()
    extra = ' and export' if dest is not None else ''
    print(f'Construction{extra} {done-start:.3f}s '
          f'(supports {supports_done-start:.3f}s, trims {trims_done-supports_done:.3f}s, '
          f'sewing, validation{extra} {done-trims_done:.3f}s)', flush=True)
    return part


def finish(part, expected_wires, expected_uses, *, complete, require_solid, dest):
    """Validate the sewn topology. Only diagnostic calls may keep open shells."""
    if complete:
        if require_solid and dest is not None:
            from step_export import export_solid
            part = export_solid(part, dest)
        else:
            part = assemble(part)
        print('shells per solid', solid_structure(part), flush=True)
    elif require_solid:
        raise ValueError("incomplete sweep cannot form a solid")
    elif not BRepCheck_Analyzer(part, theIsParallel=True).IsValid():
        raise ValueError("invalid assembly of shared panels")

    # Check the actual sewn B-rep against the trim network even when
    # there is no exchange file. OCCT indexes reversed edges together.
    actual_wires, actual_uses = topology_counts(part)
    if actual_wires != expected_wires:
        raise ValueError("sewn face or wire count differs from trim network")
    if actual_uses != expected_uses:
        raise ValueError("sewn edge incidence differs from trim network")
    print('native faces', sum(actual_wires.values()), 'wires per face', actual_wires,
          'edge uses', actual_uses, flush=True)
    if not require_solid and dest is not None:
        from step_export import write_step
        write_step(part, dest)
    return part


if __name__=='__main__':
    main(Path(sys.argv[1]), *sys.argv[2:])
