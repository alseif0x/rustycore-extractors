# SPDX-License-Identifier: GPL-3.0-or-later
"""Synthetic M2, WMO and tree cases: cases.py SEED COUNT OUTPUT."""
import random,struct,sys
seed,count,path=int(sys.argv[1]),int(sys.argv[2]),sys.argv[3]; R=random.Random(seed); P=struct.pack
def fb(v): return struct.unpack('<I',P('<f',v))[0]
BAD=[0x7f800000,0xff800000,0x7fc00000,0x7f7fffff,0xff7fffff,1,0x80000001]
def flt(m):
    if R.random()<.0002: return R.choice(BAD)
    if m==0: return R.choice([0,0x80000000])
    if m==1: return fb(R.randint(-3,3))
    if m==2: return fb(R.uniform(-1e4,1e4))
    if m==3: return fb(R.uniform(-1,1)*10**R.randint(-30,30))
    return fb(R.uniform(0,.01))
def box(m):
    a=[flt(m) for _ in range(6)]
    if R.random()>.002:
        for i in range(3):
            v=sorted((struct.unpack('<f',P('<I',a[i+k]))[0],a[i+k]) for k in (0,3)); a[i],a[i+3]=v[0][1],v[1][1]
    return P('<6I',*a)
def size(): return R.choice([1,2,3,5,9,R.randint(1,60),R.randint(1,400) if R.random()<.2 else 4])
def m2():
    n=size(); t=size(); m=R.choice([0,1,1,2,2,3,4]); pre=R.choice([b'',b'MD21\x00\x00\x00\x00',b'MMD2MD',R.randbytes(3)])
    h=bytearray(304); h[:4]=b'MD20'; vs=b''.join(P('<I',flt(m)) for _ in range(n*3)); ix=b''.join(P('<H',R.randrange(n)) for _ in range(t*3))
    if R.random()<.03: ix=ix[:-2]+P('<H',R.randint(0,n+1))
    gap=R.randbytes(R.randrange(3)); h[188:212]=box(m)
    struct.pack_into('<IIII',h,216,R.choice([len(ix)//2]*30+[0,1]),304+len(vs)+len(gap),n if R.random()>.02 else R.randint(0,n+2),304)
    b=pre+bytes(h)+vs+gap+ix
    return b if R.random()>.03 else b[:R.randrange(len(b))]
def ch(tag,b): return tag[::-1]+P('<I',len(b) if R.random()>.001 else R.randrange(99))+b
def mix(l):
    l=[x for x in l if x]
    if R.random()<.1: R.shuffle(l)
    if R.random()<.01 and l: l.append(R.choice(l))
    if R.random()<.1: l.insert(R.randrange(len(l)+1),ch(b'XTRA',R.randbytes(R.randrange(9))))
    return b''.join(l)
def wmo():
    ng=R.choice([1,1,2,3,5,R.randint(1,12)]); m=R.choice([0,1,1,2,2,3,4]); lod=R.choice([0,0,0,1,2,3]); rf=R.choice([0,4,8])|(16 if lod else 0)
    nl=1 if not lod else (lod if lod!=3 else 3); nh=0 if lod==3 else lod
    ids=[R.randint(1,9999) if R.random()>.05 else 0 for _ in range(ng)]; names=b'\0antiportal\0room\0'
    ns=R.choice([0,3,12]); byname=R.random()<.5; ks=[]
    if byname:
        t=b''
        for i in range(R.randint(1,20)): ks.append(len(t)); t+=b'm%d.m2'%i+b'\0' if R.random()>.05 else b'\0'
        if R.random()<.02: t=t[:-1]
        dn=ch(b'MODN',t)
    else: ks=list(range(R.randint(1,20))); dn=ch(b'MODI',b''.join(P('<I',R.choice([0,R.randint(1,9999)]) if R.random()<.2 else R.randint(1,9999)) for _ in ks))
    sp=b''.join(P('<I',(R.choice(ks) if R.random()>.05 else R.randrange(99))|R.randrange(256)<<24)+b''.join(P('<I',flt(m)) for _ in range(8))+R.randbytes(4) for _ in range(ns))
    sets=b''
    for _ in range(R.randint(0,4)): a=R.randint(0,ns); sets+=R.randbytes(20)+P('<II',a,R.randint(0,ns-a)+(R.random()<.01))+R.randbytes(4)
    head=P('<9I',1,ng,0,0,0,0,0,0,R.randrange(9999))+box(m)+P('<HH',rf,nh)
    gf=b''.join(P('<I',v) for v in ids)+R.randbytes(4*ng*(nl-1))
    root=mix([ch(b'MVER',P('<I',17)),ch(b'MOHD',head if R.random()>.01 else head[:-1]),ch(b'MOGN',names),ch(b'GFID',gf if R.random()>.01 else gf+b'aaaa'),ch(b'MODS',sets),dn,ch(b'MODD',sp)])
    groups=[]
    for _ in range(sum(1 for v in ids if v)+(R.random()<.01)): groups.append(group(m,ng,ns))
    return b''.join(P('<I',len(b))+b for b in [root]+groups)
def group(m,ng,ns):
    n=size(); t=size() if R.random()>.05 else 0; big=R.random()<.3; mp2=R.random()<.3
    fl=R.choice([0]*20+[0x80,0x4000000])|R.choice([0,0x80000]); at=R.choice([0,0,12,12,1,R.randint(-1,40)]) if R.random()<.3 else 0
    f=lambda: R.choice([8,0x20,0x20,0x24,0,4,0x28])
    mat=b''.join(P('<HH',f(),R.randrange(9)) if mp2 else bytes([f(),R.randrange(256)]) for _ in range(t))
    ix=[R.randrange(n) for _ in range(t*3)]
    if R.random()<.01 and ix: ix[-1]=n
    l=b''
    if R.random()<.4:
        x,y=R.randint(1,4),R.randint(1,4); d=[x+1,y+1,x,y]
        if R.random()<.04: d[R.randrange(4)]=R.randrange(5)
        k=R.choice([15,0,1,R.randrange(16)])
        l=ch(b'MLIQ',P('<4I',*d)+P('<3I',*[flt(m) for _ in range(3)])+P('<h',R.randrange(-5,99))+b''.join(R.randbytes(4)+P('<I',flt(m)) for _ in range(d[0]*d[1]))+bytes(R.choice([k,k,15,R.randrange(256)]) for _ in range(d[2]*d[3])))
    kids=mix([ch(b'MPY2' if mp2 else b'MOPY',mat),ch(b'MOVX' if big else b'MOVI',b''.join(P('<I' if big else '<H',v) for v in ix)),ch(b'MOVT',b''.join(P('<I',flt(m)) for _ in range(n*3))),
      ch(b'MOBA',R.randbytes(24*R.randrange(4))),ch(b'MODR',b''.join(P('<H',R.randrange(ns+2)) for _ in range(R.randrange(14)))) if R.random()<.7 else b'',l])
    h=P('<iiI',at,0,fl)+box(m)+P('<HHHHIIIIIhh',0,0,0,0,0,0,R.choice([0,1,2,3,4,15,20,21,R.randrange(700),0xffffffff]),R.randrange(9999),R.choice([0,0x80,0x80]),R.randint(-1,ng),-1)
    return (ch(b'MVER',P('<I',17)) if R.random()<.8 else b'')+ch(b'MOGP',h+kids)
def boxes():
    m=R.choice([0,1,1,2,2,3,4]); n=R.choice([0,1,2,4,R.randint(1,50),R.randint(1,900) if R.random()<.3 else 7]); same=R.random()<.05; b=box(m)
    return b''.join(b if same else box(m) for _ in range(n))
def word3(m): return b''.join(P('<I',flt(m)) for _ in range(3))
def cap_name(): return R.choice([b'a.m2',b'room.wmo',b'x',b'long'*9])
def coordinate(): return R.uniform(0,16000) if R.random()>.004 else R.choice([-1.,-.5,17066.6,18000.,1e9,136000.])
def place(i,wmo,ids):
    c=[coordinate(),coordinate()/(1 if R.random()>.02 else 9),R.uniform(-900,900)]; fl=R.choice([0,0,0,2,2,4]); s=R.choice([1.,1.,.5,2.75,R.uniform(.01,20)]) if R.random()>.01 else R.choice([0.,-1.,-.3])
    rot=b''.join(P('<f',R.choice([0.,90.,180.,-45.,R.uniform(-720,720)])) for _ in range(3)); b=b''
    if wmo:
        e=[R.uniform(0,R.choice([9,9,700,1500])) for _ in range(3)]; b=P('<6f',*(c[k]-min(e[k],c[k] if c[k]>0 else 0) for k in range(3)),*(c[k]+e[k] for k in range(3))); fl|=1
    n=cap_name() if R.random()>.002 else R.choice([b'',b'\xe9',b'z'*501])
    return bytes([fl,R.randrange(256)])+P('<I',R.choice(ids))+P('<3f',*c)+rot+P('<f',s)+b+P('<I',len(n))+n
def records():
    n=R.choice([0,1,2,3,8,R.randint(1,60)]); ids=[R.randrange(1,99999) for _ in range(max(1,n if R.random()>.3 else n//2))]
    return b''.join(place(i,R.random()<.5,ids) for i in range(n))
def modf(m): return P('<II',R.randrange(6),R.getrandbits(32))+word3(m)+word3(2)+box(m)+P('<4H',R.choice([0,1,4,5,8,8,12]),R.randrange(5),R.getrandbits(16),R.randrange(5000))
def mddf(m): return P('<II',R.randrange(6),R.getrandbits(32))+word3(m)+word3(2)+P('<HH',R.randrange(5000),R.choice([0,0x40,0x40,0]))
def objects(wdt):
    l=[ch(b'MVER',P('<I',18))]; m=R.choice([1,2,3])
    nm=lambda:b''.join(cap_name()+b'\0' for _ in range(R.choice([6,6,9,R.randrange(6)])))[:None if R.random()>.02 else -1]
    if wdt:
        for t,k in((b'MPHD',32),(b'MAIN',32768),(b'MAID',131072)):
            if R.random()<.15: l.append(ch(t,bytes(k if R.random()>.05 else k-1)))
        if R.random()<.02: l+=[ch(b'MPHD',bytes(32))]*2
    for _ in range(R.randint(1,3)):
        l+=[ch(b'MMDX',nm()),ch(b'MWMO',nm()),ch(b'MMID',R.randbytes(8)),ch(b'MDDF',b''.join(mddf(m) for _ in range(R.randrange(12)))),ch(b'MODF',b''.join(modf(m) for _ in range(R.randrange(5))))]
    b=b''.join(l); return b if R.random()>.03 else b+b'abc'
def numbers():
    ks=[R.getrandbits(32) for _ in range(R.randint(1,30))]+([0xFFFFFFFE-R.randrange(9)] if R.random()<.1 else []); big=R.random()<.1
    return b''.join(P('<IHBB',R.choice(ks) if not big else R.getrandbits(32),R.choice([0,0,1,R.randrange(65536)]),R.randrange(2),0) for _ in range(R.randint(1,60) if not big else 700))
def world():
    n=R.choice([0,0,1,4]); q=lambda:[R.uniform(-1,1) for _ in range(4)] if R.random()>.1 else R.choice([[0,0,0,1.],[0,0,0,0.],[1e25]*4,[0,.70710677,0,.70710677],[1.,0,0,0]])
    e=[R.uniform(0,40) for _ in range(6)]; sp=b''.join(P('<3f',*(R.uniform(-300,300) for _ in range(3)))+P('<4f',*q())+P('<f',R.choice([1.,.5,R.uniform(.1,9)])) for _ in range(n))
    c=[R.uniform(3000,9000) for _ in range(3)]; md=P('<II',1,2)+P('<3f',*c)+P('<3f',*(R.choice([0,90,-180,R.uniform(-400,400)]) for _ in range(3)))+P('<6f',*c,*(v+50 for v in c))+P('<4H',R.choice([0,4]),0,0,1024)
    return P('<6f',*(-v for v in e[:3]),*e[3:])+P('<I',n)+sp+md+records()
def rows():
    o=b''
    for _ in range(R.choice([0,1,2,3,6])):
        k=R.random()<.3; m=wmo() if k else m2(); n=cap_name() if R.random()>.01 else R.choice([b'',b'\xe9',b'z'*500]); o+=P('<4I',R.randrange(99),k,len(n),len(m))+n+m
    return o
def rays():
    k=R.random()<.6; m=wmo() if k else m2(); n=R.randint(1,25); z=R.choice([1,5,100,1e4]); o=P('<II',k,n)
    f=lambda:R.choice([0.,-0.,R.uniform(-z,z),R.uniform(-z,z),float(R.randint(-4,4))])
    for _ in range(n): o+=P('<6f',*(f() for _ in range(6)))+P('<I',R.choice([fb(1.),fb(1.),fb(2.),fb(1e6),0x7f800000,0x7f7fffff,fb(R.uniform(0,3)),0,0xbf800000 if R.random()<.1 else fb(9.)]))+P('<3I',R.randrange(8),R.getrandbits(16),R.getrandbits(16))
    s=R.choice([1.,.5,-1.,R.uniform(.01,9)]); w=max(z*4,1); p=bytes([1,0])+P('<I',4)+P('<3f',*(R.choice([0.,R.uniform(-z,z)]) for _ in range(3)))+P('<3f',*(R.choice([0.,90.,R.uniform(-720,720)]) for _ in range(3)))+P('<f',s if R.random()>.02 else R.choice([0.,1e-40,1e30]))+P('<6f',-w,-w,-w,w,w,w)+P('<I',1)+b'a'
    return o+P('<I',len(p))+p+m
with open(path,'wb') as f:
    for i in range(count):
        op=R.choice([0,0,1,2,2,2,3,4,4,6,7,7,8,9,9,9,10,11,11,11]); arg=0; mem=0
        if R.random()<.12: mem=R.choice([1,R.randrange(3000),R.randrange(60000)])
        if op in(0,1): d=m2(); arg=R.randrange(1,3000) if R.random()<.05 else 0
        elif op==4: d=boxes(); arg=R.choice([1,1,3,3,3,3]) if R.random()>.01 else 2; arg|=R.randrange(3000)<<8 if R.random()<.05 else 0
        elif op==7: arg=R.randrange(4); d=objects(arg&1); arg|=R.getrandbits(8)<<8 if R.random()<.05 else 0
        elif op==8: d=numbers(); arg=R.choice([0,0,0,R.randrange(1,9),R.randrange(1,40)<<8])
        elif op==9: d=world(); arg=R.getrandbits(3)|R.getrandbits(5)<<3|R.getrandbits(2)<<8
        elif op==10: d=rows(); arg=R.randrange(4)|(R.randrange(1,8)<<2 if R.random()<.1 else 0)|(R.randrange(900)<<8 if R.random()<.05 else 0)
        elif op==11: d=rays(); arg=R.choice([0]*9+[R.randrange(1,300),R.randrange(1,40)<<16])
        else: d=wmo(); arg=R.getrandbits(32)
        muts=[]
        if op in(1,3) or R.random()<(.5 if op!=7 else .15):
            for _ in range(R.choice([0,1,1,1,2])): muts.append((R.getrandbits(32) if R.random()<.7 else R.randrange(120),R.choice([0,0,1,2,3,4,5,6,7,8,8,8])<<24|R.getrandbits(24)))
        f.write(P('<5I',len(d),op,arg,mem,len(muts))+b''.join(P('<II',*x) for x in muts)+d)
