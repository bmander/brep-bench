"""Check a tighter tolerance on the parametric trim arcs of a STEP chart."""
import numpy as np


def capture(face):
    from compact_step import boxes
    nets = []
    b = boxes(face, False, allow_seams=True, arc_nets=nets)
    if b is None or len(b) != len(nets):
        raise ValueError('incomplete trim arcs')
    p = np.zeros((len(b),13,2))
    counts = np.zeros(len(b),dtype=np.uint8)
    for i,c in enumerate(nets):
        if c is not None:
            p[i,:len(c)] = c
            counts[i] = len(c)
    return dict(b=b,p=p,counts=counts)


def jobs(arcs,x,y,closed):
    """Enumerate every arc/cell pair with overlapping closed hulls."""
    boxes,p,count = (arcs[k] for k in ('b','p','counts'))
    if (not len(boxes) or boxes.shape!=(len(boxes),4,2)
            or p.shape!=(len(boxes),13,2) or count.shape!=(len(boxes),)
            or count.dtype!=np.uint8 or np.any((count==1)|(count>13))
            or not np.isfinite(p).all() or not np.isfinite(boxes).all()
            or np.any(boxes[:,0]>boxes[:,1])):
        raise ValueError('invalid trim data')
    i,j = np.where(np.arange(13)<count[:,None])
    if np.any(p[i,j]<boxes[i,0]) or np.any(p[i,j]>boxes[i,1]):
        raise ValueError('trim controls outside supplied hulls')
    rows=np.flatnonzero(count)
    if (not np.array_equal(p[rows,0],boxes[rows,2])
            or not np.array_equal(p[rows,count[rows]-1],boxes[rows,3])):
        raise ValueError('trim controls do not match the winding chords')
    p=np.array(p,dtype=float,copy=True)
    p[count==0,:2]=boxes[count==0,:2]
    period=x[-1]-x[0]
    copies=[0]
    if closed:
        lo=int(np.floor((boxes[:,0,0].min()-x[0])/period))
        hi=int(np.ceil((boxes[:,1,0].max()-x[-1])/period))
        if hi-lo>16:
            raise ValueError('excessive wrapping')
        copies=range(lo,hi+1)
    work=[]
    seen=np.zeros(len(p),bool)
    for h in copies:
        intervals=[]
        for d,grid in enumerate((x,y)):
            offset=0. if d else h*period
            lo=np.maximum(0,np.searchsorted(grid,boxes[:,0,d]-offset,'left')-1)
            hi=np.minimum(len(grid)-1,np.searchsorted(grid,boxes[:,1,d]-offset,'right'))
            intervals.append((lo,np.maximum(0,hi-lo)))
        (a,m),(b,n)=intervals
        size=m*n
        if size.sum()>2000000:
            raise ValueError('excessive trim overlap')
        arc=np.repeat(np.arange(len(p)),size)
        seen[arc]=True
        r=np.arange(len(arc))-(np.cumsum(size)-size)[arc]
        i,j=a[arc]+r//n[arc],b[arc]+r%n[arc]
        q=p[arc]
        q[:,:,0]-=h*period
        q-=np.stack((x[i],y[j]),axis=1)[:,None]
        q/=np.stack((np.diff(x)[i],np.diff(y)[j]),axis=1)[:,None]
        work.append((i,j,q,count[arc]))
    if not seen.all():
        raise ValueError('trim outside parameter cover')
    return tuple(map(np.concatenate,zip(*work)))


def trace_bounds(x,y,a,b,k,l,arcs,edge,closed):
    import ctypes as ct
    from trim_sampling import KERNEL
    if (any(not isinstance(h,(int,np.integer)) or not 1<=h<=12 for h in (k,l))
            or any(g.ndim!=1 or len(g)<2 or not np.isfinite(g).all()
                   or not np.all(np.diff(g)>0) for g in (x,y))
            or not 0<edge<np.inf):
        raise ValueError('invalid comparison grid')
    m,n=int(k)+1,int(l)+1
    if a.shape!=b.shape or a.shape!=((len(x)-1)*m,(len(y)-1)*n,3):
        raise ValueError('incompatible Bernstein arrays')
    i,j,uv,counts=jobs(arcs,x,y,closed)
    shape=(len(x)-1,len(y)-1)
    cells,which=np.unique(i*shape[1]+j,return_inverse=True)
    ii,jj=np.divmod(cells,shape[1])
    rows=ii[:,None,None]*m+np.arange(m)[:,None]
    cols=jj[:,None,None]*n+np.arange(n)
    diff=np.ascontiguousarray(a[rows,cols]-b[rows,cols],dtype=float)
    which=np.require(which,dtype=np.uintp,requirements=['C','A'])
    uv=np.require(uv,dtype=float,requirements=['C','A'])
    out=np.empty(len(cells))
    fn=KERNEL.trim_curve_guard
    fn.argtypes=[ct.c_size_t]*4+[ct.c_double]+[ct.c_void_p]*5
    fn.restype=ct.c_bool
    if not fn(len(cells),m,n,len(which),edge/np.sqrt(3.),
              *(w.ctypes.data for w in (diff,which,uv,counts,out))):
        raise ValueError('invalid curve comparison')
    result=np.zeros(shape)
    result[ii,jj]=out*np.sqrt(3.)
    return result


def check(src,fit,arcs,inner,edge,*,periodic=False):
    """Two independent tests. All occupied cells use the interior limit.
    Every represented boundary span also meets the tighter trace test."""
    from tangent_transport import compare
    if not 0<edge<=inner<np.inf:
        raise ValueError('invalid curve budgets')
    bounds=[]
    def on_cells(x,y,a,b):
        bounds.append(trace_bounds(x,y,a,b,src['k'],src['l'],arcs,edge,periodic))
    err,_,limit=compare(src,fit,arcs['b'],inner,inner,periodic=periodic,
                        transport=False,on_cells=on_cells)
    return err,bounds[0],(err>limit)|(bounds[0]>edge)


def sites(arcs,x,y,periodic):
    """Interior trim samples for directing knot restoration only."""
    from math import comb
    c=arcs['counts']
    # Evaluate once per parent arc with denser sampling when it
    # crosses many grid cells. Include endpoints and synthetic joins.
    b=arcs['b']
    lengths=np.ones(len(b),int)
    for d,g in enumerate((x,y)):
        lengths+=np.searchsorted(g,b[:,1,d])-np.searchsorted(g,b[:,0,d])
    levels=np.minimum(9,np.ceil(np.log2(lengths)).astype(int))
    pts=[b[:,2:].reshape(-1,2)]
    for count in np.unique(c):
        if count==0:
            continue
        mask=arcs['counts']==count
        for level in np.unique(levels[mask]):
            poles=arcs['p'][mask&(levels==level),:count]
            t=np.arange(1,8<<int(level))/(8<<int(level))
            k=int(count)-1
            basis=np.array([comb(k,r)*t**r*(1-t)**(k-r) for r in range(k+1)]).T
            pts.append((basis@poles).reshape(-1,2))
    uv=np.concatenate(pts)
    if periodic:
        uv[:,0]=(uv[:,0]-x[0])%(x[-1]-x[0])+x[0]
    return uv
