"""Build complementary projected panels with shared material folds."""
import numpy as np

import ruling_contact
from branch_surgery import Surgery
from fold_network import anchors,circuits,decompose,fold_jet
from moving_projection import Projection,has_return
from rotating_chart import contact,RotatingMap


def station(sample,p,q,z,side):
    out = sample.copy()
    for k,x in enumerate((p,q) if side==0 else (q,p)):
        out.update(zip([a+str(k+1) for a in 'uvt'],map(str,x)))
    out.update(zip('xyz',map(str,z)))
    return out


def partition(wire,traces,points,partners,branches,regions,world,index):
    """Retain the original ID on the first half in *trace* order."""
    base,order,sub,starts = 0,[],{},{}
    plan,cuts,vertices = Surgery(),{},{}
    for row in wire:
        a,side = int(row['arc']),int(row['side'])
        rev = row['reversed']=='true'
        seq = traces[a][::-1 if rev else 1]
        loc = [i for i in points if base<=i<base+len(seq)]
        if len(loc)>1 or (loc and (a in cuts or loc[0] not in partners)):
            raise ValueError('unsupported turn incidence')
        order.append(row)
        if loc:
            i = loc[0]
            k = i-base
            z = world(points[i][None])[0]
            middle = station(seq[k],points[i],partners[i],z,side)
            halves = [seq[:k+1]+[middle],[middle]+seq[k+1:]]
            if rev:
                halves = [line[::-1] for line in halves[::-1]]
                order[-1] = dict(row,arc=str(index))
            sub[a],sub[index] = halves
            starts[i] = len(order)
            order.append(dict(row,arc=str(a if rev else index)))
            h = vertices[i] = plan.vertex(z)
            plan.ends[a] = ((a,False),h)
            plan.ends[index] = (h,(a,True))
            cuts[a] = index
            index += 1
        base += len(seq)
    seam = {}
    name = wire[0]['source']
    for branch in branches:
        info = dict(source1=name,source2=name,kind='Fold')
        sub[index] = [station(info,q,q,z,0) for q,z in zip(branch.path,world(branch.path))]
        plan.ends[index] = (vertices[branch.start],vertices[branch.end])
        for side,j in enumerate([branch.start,branch.end]):
            seam[j] = dict(wire[0],arc=str(index),side=str(side),
                           reversed='true' if side else 'false')
        index += 1
    output = []
    for _,uses in regions:
        w = []
        for i,j,_ in uses:
            l,r = starts[i],starts[j]
            w.extend(order[l:r] if l<r else order[l:]+order[:r])
            w.append(seam[j])
        output.append(w)
    return output,sub,cuts,plan


def neighbor(wire,cuts):
    result = []
    for row in wire:
        a = int(row['arc'])
        if a in cuts:
            pair = [row,dict(row,arc=str(cuts[a]))]
            result.extend(pair[::-1] if row['reversed']=='true' else pair)
        else:
            result.append(row)
    return result


def merge(surgery,plan):
    if surgery.ends.keys() & plan.ends.keys():
        raise ValueError('overlapping trim edits')
    offset = len(surgery.points)
    surgery.points.extend(plan.points)
    surgery.ends.update({a:tuple(x if isinstance(x,tuple) else x+offset for x in ends)
                         for a,ends in plan.ends.items()})


def construct(wire,traces,data,fields,sources,ops,sampler):
    _,params = ops.wire_parameters(wire,traces)
    evaluate = fold_jet(data,params,fields)
    partners = {}
    points = anchors(data,params,fields,wire,traces,sources,partners)
    branches,regions = decompose(evaluate,params,points,step=.001)
    rings = circuits(params,branches,regions)
    ev = contact(data,params,fields)
    charts = [Projection(q,sign,ev,fields) for sign,q in rings]
    output,sub,cuts,plan = partition(wire,traces,points,partners,branches,regions,
                                     charts[0].world,max(traces)+1)
    new = {**traces,**sub}
    prepared,curves,maps = [],{},{}
    for chart,w in zip(charts,output):
        # The inverse edge can bend between solver stations even on a
        # spatially short smooth join. Test the material boundary too.
        smooth = any(new[int(r['arc'])][0]['kind']=='Smooth' for r in w)
        _,q = ops.wire_parameters(w,new)

        def prepare(net):
            sheet = ops.surface(*net.k,*net.t,net.c,[])
            uv = chart.transform(q)
            if len(charts)==2:
                uv = ruling_contact.project(net,uv,ruling_contact.targets(w,new))
            local,error = ops.prepare(lambda *_:(sheet,uv,'generator'),w,new,True,'atlas')
            sampler.register(sheet,*net.k,*net.t,net.c,[])
            return sheet,local,error

        pinch = has_return(w)
        sheet,local,error = chart.exchange(probe_boundary=smooth,prepare=prepare,pinch=pinch)
        prepared.append((w,error))
        curves.update(local)
        maps[sheet] = RotatingMap(chart.transform,chart.cap)
    return prepared,curves,maps,sub,cuts,plan


def install(wires,traces,get,sampler,ops,*,accepted=None):
    """Try the multi-fold atlas only after single-chart construction fails."""
    edits,prepared,curves,maps = {},[],{},{}
    sources,fields = get.material
    for i,wire in wires.items():
        name = wire[0]['source']
        if name not in get.spline_contacts:
            continue
        data = sources['face',int(name[5:-1])][1:]
        if min(data[:2])<2:
            continue
        _,q = ops.wire_parameters(wire,traces)
        if np.max(abs(q-.5))>.501:
            continue
        gradient = contact(data,q,fields)(q)[2]
        g = gradient[:,2]
        regular = np.all(gradient[:,0]*np.sign(gradient[0,0])>0)
        turns = np.count_nonzero(g[:-1]*g[1:]<0)
        adjacent = [(int(r['arc']),int(r['side'])) for r in wire
                    if (int(r['arc']),1-int(r['side'])) in curves]
        if turns<2 or (turns<4 and not adjacent and not regular):
            continue
        try:
            trial = ops.prepare(get,wire,traces)
            if accepted is not None:
                # Atlas edits replace affected rings and station lists.
                # Keep both alive until all neighbouring cuts are known.
                visits = [traces[int(r['arc'])] for r in wire]
                accepted[i] = (wire,visits,trial)
            continue
        except ValueError:
            pass
        if regular:
            from transverse_contact import construct as single
            try:
                local,error,sheet,mapping,aligned = single(wire,traces,data,fields,sources,ops,sampler)
            except (ValueError,ArithmeticError,np.linalg.LinAlgError) as exc:
                print('transverse projection rejected',name,exc,flush=True)
                if turns<4 and not adjacent:
                    continue
            else:
                if aligned is not None:
                    get.aligned[sheet] = aligned
                edits[i] = Surgery()
                prepared.append((wire,error))
                curves.update(local)
                maps[sheet] = get.cap_maps[sheet] = mapping
                continue
        try:
            # A short sequence of spatial stations can span a long
            # material crossing. Refine both visits before fitting the
            # adjacent chart and commit their updates together.
            trial,updated,dense = traces.copy(),{},{}
            for a,side in adjacent:
                arc = traces[a]
                name2 = arc[0]['source'+str(2-side)]
                if arc[0]['kind']!='Crossing' or name2 not in get.spline_contacts:
                    continue
                other = sources['face',int(name2[5:-1])]
                material = np.array([[float(p[k+str(side+1)]) for k in 'uvt'] for p in arc])
                if np.max(abs(np.diff(material,axis=0)))<=.05:
                    continue
                trial[a] = dense[a] = crossing_samples(data,other,fields,arc,side,spacing=.003)
                sheet = curves[a,1-side][0]
                row = next(r for w,_ in prepared for r in w if int(r['arc'])==a)
                xy = maps[sheet].transform(ops.wire_parameters([row],trial)[1])
                updated.update(ops.prepare(lambda *_:(sheet,xy,'generator'),[row],trial,True,'atlas')[0])
            panels,local,charts,sub,cuts,plan = construct(
                wire,trial,data,fields,sources,ops,sampler)
            sub = {**dense,**sub}
            local.update(updated)
            owners = [j for j,w in wires.items() if j!=i
                      for r in w if int(r['arc']) in cuts]
            if len(owners)!=len(cuts) or edits.keys() & set(owners):
                raise ValueError('ambiguous adjacent cuts')
        except (ValueError,ArithmeticError,np.linalg.LinAlgError) as exc:
            print('fold atlas rejected',name,exc,flush=True)
            continue
        for j in set(owners):
            wires[j] = neighbor(wires[j],cuts)
        traces.update(sub)
        edits[i] = plan
        prepared.extend(panels)
        curves.update(local)
        maps.update(charts)
        get.cap_maps.update(charts)
    ruling_contact.install(wires,traces,get,sampler,ops,edits,prepared,curves,maps)
    if accepted is not None:
        for i,(wire,visits,trial) in list(accepted.items()):
            if (wires[i] is wire and len(wire)==len(visits) and
                    all(traces[int(r['arc'])] is seq for r,seq in zip(wire,visits))):
                accepted[i] = trial
            else:
                del accepted[i]
    return edits,prepared,curves,maps


def projected_pairs(left,right,arc,maps,sampler,ops):
    """Avoid stationary spatial chords using both inverse trajectories."""
    (a,t,x),(b,_,y) = left,right
    xy = np.c_[x,y]
    raw = np.array([[float(p[k+i]) for i in '12' for k in 'uvt'] for p in arc])
    for coords in (xy,raw,xy/np.maximum(np.ptp(xy,axis=0),1.e-6)):
        u = np.r_[0.,np.cumsum(np.linalg.norm(np.diff(coords,axis=0),axis=1))]
        if not np.all(np.diff(u)>0):
            continue
        u = u/u[-1]*t[-1]
        if not np.all(np.diff(u)>0):
            continue
        l,r = (a,u,x),(b,u,y)
        stations = ops.material_stations(l,r,arc,maps)
        if stations is not None:
            yield ops.refine(l,r,material=stations,sampler=sampler,extended=True)
        yield ops.refine(l,r,sampler=sampler,extended=True)


def reverses(half):
    """Detect an inverse cubic pointing back past a chord endpoint.

    Only a retry trigger. A genuine turn can also fail this local check.
    """
    from scipy.interpolate import make_interp_spline
    _,t,xy = half
    v = make_interp_spline(t,xy,k=min(3,len(t)-1))(t,1)
    h = np.diff(xy,axis=0)
    return any(np.any(np.sum(d*h,axis=1)<0) for d in (v[:-1],v[1:]))


def crossing_samples(data,other,fields,arc,side,spacing=.0004):
    """Bisect a monotone u branch, imposing contact at both visit times."""
    from scipy.optimize import root
    from fold_network import crossing
    keys = [c+str(i) for i in (side+1,2-side) for c in 'uvt']
    q = np.array([[float(p[k]) for k in keys] for p in arc])
    if not np.all(np.diff(q[:,0])*(q[-1,0]-q[0,0])>0):
        raise ValueError('nonmonotone crossing')
    evaluate = contact(data,q[:,:3],fields)
    condition = crossing(data,q[:,:3],fields,other,q[:,3:])[-1]
    samples = list(arc)
    for _ in range(12):
        spans = abs(np.diff(q[:,:3],axis=0)).max(axis=1)
        ids = np.flatnonzero(spans>spacing)
        if not len(ids):
            return samples
        if len(q)+len(ids)>4096:
            break
        added = []
        for j,i in enumerate(ids):
            mid = (q[i]+q[i+1])/2
            def equations(z):
                _,g,d = evaluate(z[None,:3])
                return np.r_[condition(z[:3],z[3:]),g/np.linalg.norm(d),z[0]-mid[0]]
            result = root(equations,mid,tol=1.e-11)
            z = result.x
            if (not np.all(abs(result.fun)<1.e-9) or
                    not np.all(abs(z-mid)<=max(abs(q[i+1]-q[i]))) or
                    not np.all((z[[2,5]]>=0)&(z[[2,5]]<=1))):
                raise ValueError('unresolved crossing section')
            p = evaluate(z[None,:3])[0][0]
            xyz = p@fields[1](z[2])+fields[0](z[2])
            samples.insert(i+1+j,station(arc[0],z[:3],z[3:],xyz,side))
            added.append(z)
        q = np.insert(q,ids+1,added,axis=0)
    raise ValueError('crossing refinement limit')


def resample(pair,arc,side,get,charts,ops,sampler):
    """Recover the two pcurves from contact sections on a reversing crossing."""
    names = [arc[0]['source'+i] for i in '12']
    if names[0]==names[1] or not all(name in get.spline_contacts for name in names):
        return
    sources,fields = get.material
    a,b = [sources['face',int(names[j][5:-1])] for j in (side,1-side)]
    if min(*a[1:3],*b[1:3])<2:
        return
    try:
        dense = crossing_samples(a[1:],b,fields,arc,side)
        if len(dense)==len(arc):
            return
        result = []
        index = int(arc[0]['arc'])
        for j,(sheet,_,uv) in enumerate(pair):
            row = dict(arc=str(index),side=str(j),reversed='false',source=names[j])
            local = {index:dense}
            _,q = ops.wire_parameters([row],local)
            if sheet in charts:
                xy = charts[sheet].transform(q)
            else:
                # Only a direct material chart on the adjacent face.
                _,old = ops.wire_parameters([row],{index:arc})
                if np.max(abs(old[:,:2]-uv))>1.e-4:
                    return
                xy = q[:,:2].copy()
            curves,_ = ops.prepare(lambda *_:(sheet,xy,'generator'),[row],local,True,'atlas')
            result.append(curves[index,j])
        yield from projected_pairs(*result,dense,{**get.mappings,**charts},sampler,ops)
    except (ValueError,ArithmeticError,np.linalg.LinAlgError):
        return
