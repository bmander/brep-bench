"""Refine a trim mask by exact de Casteljau subdivision, without refitting."""
import numpy as np


def refine_arcs(arcs, depth):
    if not isinstance(depth,int) or not 0 <= depth <= 10:
        raise ValueError('invalid subdivision depth')
    counts = arcs['counts']
    # Unresolved endpoint extrapolation boxes must survive unchanged.
    # Winding is computed from a multiset of directed chords.
    out = [arcs['b'][counts==0]]
    for n in np.unique(counts[counts>0]):
        a = arcs['p'][counts==n,:n].copy()
        for _ in range(depth):
            children = np.empty((len(a),2,n,2))
            for j in range(int(n)):
                children[:,0,j] = a[:,0]
                children[:,1,-j-1] = a[:,-1]
                a = .5*(a[:,:-1]+a[:,1:])
            a = children.reshape(-1,n,2)
        out.append(np.stack([a.min(1),a.max(1),a[:,0],a[:,-1]],axis=1))
    return np.concatenate(out)
