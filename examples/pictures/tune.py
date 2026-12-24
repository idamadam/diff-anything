"""Twinkle, as written and as played: draws both, compares the notes, writes tune.json. Then page.sh draws tune.html."""
import json
T=.5;written=[(i*T,.46,n) for i,n in enumerate([60,60,67,67,69,69])]+[(3,.95,67)]+[(4+i*T,.46,n) for i,n in enumerate([65,65,64,64,62,62])]+[(7,.95,60)]
played=[list(n) for n in written];played[4][2]=71;played[8][0]+=.22;del played[11]
N={60:'C',62:'D',64:'E',65:'F',67:'G',69:'A',71:'B'};X=lambda t:70+t*104;Y=lambda n:40+(72-n)*22;box=lambda n:dict(left=round(X(n[0])),top=Y(n[2]),width=round(n[1]*104),height=22)
def pic(ns,f):
    s='<svg xmlns="http://www.w3.org/2000/svg" width="940" height="330" viewBox="0 0 940 330"><rect width="940" height="330" fill="#2a1b3d"/>'
    for n,l in N.items(): s+=f'<rect x="58" y="{Y(n)}" width="866" height="22" fill="#fff" opacity="{.07 if l in "CEG" else .03}"/><text x="38" y="{Y(n)+16}" font-family="sans-serif" font-size="15" font-weight="700" fill="#bfa8e0" text-anchor="middle">{l}</text>'
    for b in range(9): s+=f'<rect x="{X(b)-3}" y="40" width="{2 if b%4 else 3}" height="286" fill="#fff" opacity="{.09 if b%4 else .28}"/>'
    s+=''.join('<rect x="%d" y="%d" width="%d" height="%d" rx="6" fill="#ff9f6b"/>'%tuple(box(n).values()) for n in ns)+'</svg>';open(f,'w').write(s)
pic(written,'tune-before.svg');pic(played,'tune-after.svg')
left=[tuple(p) for p in played];changes=[];names='first second third fourth fifth sixth seventh eighth ninth tenth eleventh twelfth thirteenth last'.split()
for i,w in enumerate(written):
    name=f'The {names[i]} note';p=min(left,key=lambda p:abs(p[0]-w[0])+(p[2]!=w[2])*.05,default=None)
    if p is None or abs(p[0]-w[0])>.3: changes.append(dict(name=name,whereBefore=box(w),comment=f'{N[w[2]]} was skipped.'));continue
    left.remove(p);both=dict(name=name,whereBefore=box(w),whereAfter=box(p))
    if p[2]!=w[2]: changes.append(dict(both,measurements={'Note':{'from':N[w[2]],'to':N[p[2]]}},comment='One key too high.' if p[2]==w[2]+2 else ''))
    elif abs(p[0]-w[0])>.05: changes.append(dict(both,measurements={'Late by':f'{p[0]-w[0]:.2f} beats'}))
json.dump(dict(measuredBy='tune.py',changes=changes),open('tune.json','w'),indent=1)
