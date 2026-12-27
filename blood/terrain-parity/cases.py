# SPDX-License-Identifier: GPL-3.0-or-later
"""Synthetic ADT and WDT cases: cases.py SEED COUNT OUTPUT."""
import random,struct,sys
seed,count,path=int(sys.argv[1]),int(sys.argv[2]),sys.argv[3]; R=random.Random(seed); P=struct.pack
def frame(tag,b,size=None): return tag[::-1]+P('<I',len(b) if size is None else size)+b
def flt(mode):
    r=R.random()
    if r<.000001: return R.choice([0x7f800000,0xffc00000,0x7f7fffff,0xff7fffff])
    if mode==0: v=0.0
    elif mode==1: v=R.uniform(0,.9)
    elif mode==2: v=R.uniform(-300,900)
    elif mode==3: v=R.uniform(-2600,3000)
    elif mode==4: return R.choice([0,0x80000000])
    else: v=R.uniform(0,.004)
    return struct.unpack('<I',P('<f',v))[0]
def cell(ix,iy,mode,wet,base):
    h=bytearray(128); hi=R.random()<.3
    fl=(0x10000 if hi else 0)|(R.choice([0,4,8,16,12,28]) if wet else 0)
    P_=lambda o,v: struct.pack_into('<I',h,o,v&0xffffffff)
    P_(0,fl); P_(4,ix); P_(8,iy); P_(52,R.choice([5,5,5,R.getrandbits(32)])); P_(60,R.choice([0,0,R.getrandbits(32)])); P_(112,base)
    if hi and R.random()<.5: h[20:28]=R.randbytes(8)
    kids=b''
    if R.random()<.9: kids+=frame(b'MCVT',P('<145I',*[flt(mode) for _ in range(145)]))
    if R.random()<.2: kids+=frame(b'MCNR',R.randbytes(R.randrange(20)))
    if wet and R.random()<.7:
        q=bytearray(R.choice([804,804,804,900]) if R.random()>.002 else 803); m=R.choice([0,1,2,3])
        for i in range(81): struct.pack_into('<II',q,8+i*8,R.getrandbits(32),flt(m))
        for i in range(64): q[656+i]=R.choice([15,15,0,0x80,4,0x8f])
        P_(100,len(q)+8); kids+=frame(b'MCLQ',bytes(q))
        if R.random()<.0005: kids+=frame(b'MCLQ',bytes(q))
    elif R.random()<.1: P_(100,R.choice([8,9]))
    return frame(b'MCNK',bytes(h)+kids)
def mh2o():
    head=bytearray(3072); tail=bytearray()
    m=R.choice([0,1,2,3])
    for i in range(256):
        if R.random()<R.choice([.3,.9]): continue
        inst=bytearray(24); off=3072+len(tail); tail+=inst
        x,y=R.randrange(8),R.randrange(8); w,hh=R.randint(0,8-x),R.randint(0,8-y)
        if R.random()<.0003: w=9
        fmt=R.choice([0,1,2,3,4,5,42,43,60]) if R.random()>.0002 else 7
        typ=R.choice([1,2,3,4,5,10,13,14,R.randrange(700)])
        bm=vx=0
        if R.random()<.5: bm=3072+len(tail); tail+=R.randbytes(8)
        if R.random()<.8:
            vx=3072+len(tail); n=81 if fmt>=42 else (w+1)*(hh+1)
            for _ in range(n*2): tail+=P('<I',flt(m))
        if R.random()<.0002: vx=1<<30
        struct.pack_into('<HHIIBBBBII',tail,off-3072,typ,fmt,flt(2),flt(2),x,y,w,hh,bm,vx)
        at=0
        if R.random()<.5: at=3072+len(tail); tail+=R.choice([bytes(16),R.randbytes(16)])
        struct.pack_into('<III',head,i*12,off if R.random()>.02 else 0,R.choice([1,1,2,0]),at)
    return bytes(head+tail)
def wdt():
    grid=[R.choice([0,0,1,3,0x101,2]) if R.random()<.2 else 0 for _ in range(4096)]
    b=frame(b'MVER',P('<I',18 if R.random()>.05 else 17))
    if R.random()<.9: b+=frame(b'MPHD',P('<I',R.choice([0x200,0x200,0x2c0,0]))+R.randbytes(28 if R.random()>.05 else 24))
    if R.random()<.95: b+=frame(b'MAIN',b''.join(P('<II',v,R.getrandbits(32)) for v in grid))
    if R.random()<.8: b+=frame(b'MAID',R.randbytes(4096*32 if R.random()>.03 else 32))
    if R.random()<.05: b+=frame(R.choice([b'MAIN',b'MAID',b'MPHD',b'MODF']),b'')
    return b[:R.randrange(len(b))] if R.random()<.05 else b
if __name__=='__main__':
 with open(path,'wb') as f:
     for _ in range(count):
         if R.random()<.1:
             b=wdt(); f.write(P('<III BBBB IIII',len(b),9,0,0,0,0,0,0,16777216,4096,0)+b); continue
         mode=R.randrange(6); wet=R.random()<.4; base=flt(mode)
         b=frame(b'MVER',P('<I',18 if R.random()>.01 else 17))
         if R.random()<.5: b+=frame(b'MFBO',R.randbytes(36 if R.random()>.02 else 35))
         if R.random()<.5: b+=frame(b'MH2O',mh2o())
         full=R.random()<.7
         for i in range(256 if full else R.randrange(40)):
             ix,iy=(i%16,i//16) if full else (R.randrange(16),R.randrange(16))
             if R.random()<.00005: ix=16
             b+=cell(ix,iy,mode,wet,base if R.random()<.9 else flt(mode))
         r=R.random()
         if r<.04: b=b[:R.randrange(len(b))]
         elif r<.07:
             k=bytearray(b); k[R.randrange(len(k))]^=1<<R.randrange(8); b=bytes(k)
         elif r<.08: b+=frame(R.choice([b'MFBO',b'MVER',b'MH2O',b'ZZZZ']),b'')
         gate=R.randrange(4); build=[R.choice([70170,70205]),70374,70450,R.choice([71619,80000])][gate]
         if R.random()<.02: build=R.choice([70170,70862,1])
         lim=[16777216,4096,202112]
         if R.random()<.04: k=R.randrange(3); lim[k]=R.randrange(lim[k]+2)
         f.write(P('<III BBBB IIII',len(b),gate,R.choice([0,0,1,530]),R.choice([R.randrange(64),42,43,64 if R.random()<.05 else 3]),R.choice([R.randrange(64),39,22]),R.randrange(2),0,build,*lim)+b)
