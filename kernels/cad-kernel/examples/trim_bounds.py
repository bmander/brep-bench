"""Limit oversized unused extensions of newly built panel supports."""
from collections import defaultdict
from scipy.ndimage import distance_transform_edt
from OCP.Bnd import Bnd_Box
from OCP.BRepBndLib import BRepBndLib
from OCP.TopAbs import TopAbs_FACE, TopAbs_VERTEX
from sweep_solid import explore
import numpy as np
from scipy.interpolate import BSpline

from OCP.BRep import BRep_Tool
from OCP.BRepTools import BRepTools_WireExplorer
from OCP.Geom import Geom_BSplineSurface
from OCP.Geom2d import Geom2d_BSplineCurve
from OCP.TopAbs import TopAbs_REVERSED,TopAbs_WIRE,TopAbs_EDGE
from OCP.TopoDS import TopoDS
from ruling_contact import cells


def cubics(c,axes):
    """Bézier hulls small enough to distinguish unused collar cells."""
    if (not isinstance(c,Geom2d_BSplineCurve) or c.IsRational() or
            c.IsPeriodic() or c.Degree()>3):
        raise ValueError('unsupported trim')
    k = c.Degree()
    t = np.array([c.Knot(i+1) for i in range(c.NbKnots())])
    m = np.array([c.Multiplicity(i+1) for i in range(len(t))])
    if m[0]!=k+1 or m[-1]!=k+1 or np.any(m[1:-1]>=k):
        raise ValueError('unsupported trim knot')
    p = np.array([c.Pole(i+1).Coord() for i in range(c.NbPoles())])
    s = BSpline(np.repeat(t,m),p,k)
    x,v = s(t),s(t,1)
    h = np.diff(t)[:,None]/3
    b = np.stack([x[:-1],x[:-1]+h*v[:-1],x[1:]-h*v[1:],x[1:]],axis=1)
    for _ in range(16):
        split = np.zeros(len(b),bool)
        for j,a in enumerate(axes):
            r = np.interp(b[:,:,j],a,np.arange(len(a)))
            split |= np.ptp(r,axis=1)>.5
        if not split.any():
            return b
        if len(b)>100000:
            break
        w = b[split]
        l = (w[:,:-1]+w[:,1:])/2
        mid = (l[:,1:]+l[:,:-1])/2
        h = mid.mean(1)
        n = np.ones(len(b),int)+split
        b = np.repeat(b,n,axis=0)
        ids = np.cumsum(n)[split]-2
        b[ids] = np.stack([w[:,0],l[:,0],mid[:,0],h],axis=1)
        b[ids+1] = np.stack([h,mid[:,1],l[:,2],w[:,-1]],axis=1)
    raise ValueError('trim subdivision limit')


def occupied(face,axes):
    # A cell outside every curve hull has the same winding with
    # respect to the endpoint polygon and the original trim. Include
    # all holes conservatively and mark every boundary hull separately.
    mask = np.zeros(tuple(len(a)-1 for a in axes),bool)
    for wire in explore(face,TopAbs_WIRE):
        it = BRepTools_WireExplorer(TopoDS.Wire_s(wire),face)
        ring = []
        count = 0
        while it.More():
            edge = it.Current()
            c = BRep_Tool.CurveOnSurface_s(edge,face,0.,0.)
            b = cubics(c,axes)
            if BRep_Tool.Range_s(edge,face)!=(c.FirstParameter(),c.LastParameter()):
                raise ValueError("partial trim")
            p = np.vstack([b[:,0],b[-1,-1]])
            if edge.Orientation()==TopAbs_REVERSED:
                p = p[::-1]
            ring.extend(p)
            bounds = []
            for j,a in enumerate(axes):
                low = np.searchsorted(a,b[:,:,j].min(1)-1.e-10)-1
                high = np.searchsorted(a,b[:,:,j].max(1)+1.e-10,side='right')
                bounds.append((np.clip(low,0,len(a)-2),np.clip(high,1,len(a)-1)))
            for l,r,d,t in zip(*bounds[0],*bounds[1]):
                mask[l:r,d:t] = True
            count += 1
            it.Next()
        if not ring or count!=sum(1 for _ in explore(wire,TopAbs_EDGE)):
            raise ValueError('incomplete trim traversal')
        poly = np.vstack([ring,ring[0]])
        for j,a in enumerate(axes):
            poly[:,j] = np.clip(poly[:,j],a[0],a[-1])
        mask |= cells(axes,poly)
    return mask


def active_poles(face):
    s = BRep_Tool.Surface_s(face)
    if (not isinstance(s,Geom_BSplineSurface) or s.IsUPeriodic() or s.IsVPeriodic()
            or s.NbUKnots()*s.NbVKnots()>500000):
        return None
    u,v,m,n = [np.array([fn(i+1) for i in range(count)]) for fn,count in
               [(s.UKnot,s.NbUKnots()),(s.VKnot,s.NbVKnots()),
                (s.UMultiplicity,s.NbUKnots()),(s.VMultiplicity,s.NbVKnots())]]
    du,dv = s.UDegree(),s.VDegree()
    if m[0]!=du+1 or m[-1]!=du+1 or n[0]!=dv+1 or n[-1]!=dv+1:
        return None
    try:
        a,b = np.where(occupied(face,(u,v)))
    except ValueError:
        return None
    if not len(a) or len(a)*(du+1)*(dv+1)>8000000:
        return None
    # Every nonzero basis function on an occupied cell contributes.
    # This includes the end span for extrapolation beyond a clamped
    # knot. The rational denominator uses the same local support.
    i = np.cumsum(m)[a]-du-1
    j = np.cumsum(n)[b]-dv-1
    active = np.zeros((s.NbUPoles(),s.NbVPoles()),bool)
    for di in range(du+1):
        for dj in range(dv+1):
            active[i+di,j+dj] = True
    return active


def limit_extensions(shape):
    """Modify private panel nets only, after their last fit and before validation.

    Large exterior coefficients can cause OCCT to spend minutes on
    line intersections far from the trimmed portion. Restrict changes
    to basis functions identically zero on all uses of the support.
    """
    groups = defaultdict(list)
    for f in explore(shape,TopAbs_FACE):
        if not f.Location().IsIdentity():
            return
        face = TopoDS.Face_s(f)
        groups[BRep_Tool.Surface_s(face)].append(face)
    vertices = [BRep_Tool.Pnt_s(TopoDS.Vertex_s(v)).Coord()
                for v in explore(shape,TopAbs_VERTEX)]
    if not vertices:
        return
    width = np.ptp(vertices,axis=0).max()
    for s,faces in groups.items():
        if not isinstance(s,Geom_BSplineSurface):
            continue
        box = Bnd_Box()
        BRepBndLib.Add_s(faces[0],box,False)
        if box.IsVoid() or box.IsOpen():
            continue
        # Vertex spread merely selects candidates for processing.
        if np.ptp(np.asarray(box.Get()).reshape(2,3),axis=0).max()<=4*width:
            continue
        masks = [active_poles(f) for f in faces]
        if any(mask is None for mask in masks):
            continue
        unused = ~np.logical_or.reduce(masks)
        x,y = distance_transform_edt(unused,return_indices=True,return_distances=False)
        for r,c in zip(*np.where(unused)):
            s.SetPole(int(r+1),int(c+1),s.Pole(int(x[r,c]+1),int(y[r,c]+1)))
