"""Optional paired trim correction and UV crossing filters."""
import ctypes as ct
import numpy as np

from trim_sampling import KERNEL


class Patch(ct.Structure):
    _fields_ = [(name,ct.c_size_t) for name in ('pu','pv','nu','nv')]+[
        (name,ct.c_void_p) for name in ('ku','kv','poles','weights')]

    @classmethod
    def from_net(cls,net):
        du,dv,u,v,p,w = net
        return cls(du,dv,*p.shape[:2],u.ctypes.data,v.ctypes.data,
                   p.ctypes.data,w.ctypes.data if w.size else None)


_correct = getattr(KERNEL,'trim_correct',None)
if _correct is not None:
    _correct.argtypes = [ct.POINTER(Patch),ct.c_size_t,ct.c_void_p,ct.c_void_p,
                         ct.c_double,ct.c_bool,ct.c_bool,ct.c_void_p]
    _correct.restype = ct.c_bool


def correction(sampler,a,b,target,smooth,keep_best,reference):
    """Bind the two immutable registered nets once per refinement."""
    nets = getattr(sampler,'nets',{})
    if _correct is None or a not in nets or b not in nets:
        return lambda seeds,reach: np.array([reference(x,r) for x,r in zip(seeds,reach)])
    owners = (nets[a],nets[b])
    pair = (Patch*2)(*(Patch.from_net(net) for net in owners))
    # The descriptors contain raw addresses. Retain exactly the arrays
    # they point into, even if the sampler registers a new snapshot.
    pair.owners = owners

    def batch(seeds,reach):
        seeds,reach = [np.require(x,dtype=np.float64,requirements=['C','A'])
                       for x in (seeds,reach)]
        if seeds.shape!=(len(seeds),4) or reach.shape!=(len(seeds),):
            raise ValueError('invalid paired trim samples')
        out = np.empty_like(seeds)
        if not _correct(pair,len(seeds),seeds.ctypes.data,reach.ctypes.data,
                        target,smooth,keep_best,out.ctypes.data):
            out.fill(np.nan)
        for i in np.flatnonzero(~np.isfinite(out[:,0])):
            out[i] = reference(seeds[i],reach[i])
        return out
    return batch


_simple = getattr(KERNEL,'trim_simple_wire',None)
if _simple is not None:
    _simple.argtypes = [ct.c_size_t,ct.c_void_p]
    _simple.restype = ct.c_bool


def simple_wire(splines):
    """Test the actual polynomial spans, including between trim stations."""
    if not _simple or not splines:
        return False
    pieces = []
    for c,reverse in splines:
        if not 1<=c.k<=3:
            return False
        knots = c.t[c.k:-c.k]
        width = np.diff(knots)[:,None]
        if not np.all(width>0):
            return False
        # Hermite to Bezier conversion is exact through degree three.
        p = c(knots)
        d = c(knots,nu=1)
        net = np.stack((p[:-1],p[:-1]+d[:-1]*width/3,
                        p[1:]-d[1:]*width/3,p[1:]),axis=1)
        pieces.append(net[::-1,::-1] if reverse else net)
    spans = np.require(np.concatenate(pieces),dtype=np.float64,requirements=['C','A'])
    return spans.shape==(len(spans),4,2) and _simple(len(spans),spans.ctypes.data)


_sections = getattr(KERNEL,'trim_section_midpoints',None)
if _sections is not None:
    _sections.argtypes = [ct.POINTER(Patch),ct.c_size_t,ct.c_void_p,ct.c_void_p,
                          ct.c_size_t,ct.c_void_p]
    _sections.restype = ct.c_bool


def section_midpoints(sampler,a,b,pairs,scale,axis,reference):
    """Correct paired chords in batch, retrying unregistered charts in OCCT."""
    pairs,scale = [np.require(x,dtype=np.float64,requirements=['C','A'])
                   for x in (pairs,scale)]
    if pairs.shape!=(len(pairs),2,4) or scale.shape!=(4,) or axis not in range(5):
        raise ValueError('invalid section data')
    out = np.full((len(pairs),4),np.nan)
    nets = getattr(sampler,'nets',{})
    if _sections is not None and a in nets and b in nets:
        owners = nets[a],nets[b]
        patches = (Patch*2)(*(Patch.from_net(net) for net in owners))
        if not _sections(patches,len(pairs),pairs.ctypes.data,scale.ctypes.data,
                         axis,out.ctypes.data):
            out.fill(np.nan)
    for j in np.flatnonzero(~np.isfinite(out).all(1)):
        out[j] = reference(*pairs[j])
    return out
