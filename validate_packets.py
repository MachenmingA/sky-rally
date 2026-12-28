"""Compare the bounded native bitmap encoder to the uncompressed renderer."""
from sim import Sim,C
import numpy as np
import sys
from PIL import Image
def run(name='game',count=100):
    buf=(C.c_uint8*49152)()
    s=Sim(name)
    s.dll.pack_test.argtypes=[C.POINTER(C.c_uint8)]
    s.dll.pack_test.restype=C.c_size_t
    sizes=[]
    seen=0
    for n in range(4):
        s.start(n)
        for j in range(count):
            if j==0:s.fresh(n)
            if j==4:s.action(512)
            if j==5:s.action(64);s.action(32)
            if j==8:s.action(128)
            if j==9:s.action(128)
            s.auto(11 if n!=3 else 68,boost=(j//12)%3==1)
            if s.st().mode in (3,4):s.start(n)
            q=s.dll.pack_test(buf)
            assert 0<q<=49152,(n,j,q)
            sizes.append(q)
            if j%4==0:
                code=np.ctypeslib.as_array(buf)[-q:].reshape(-1,2)
                assert (code[-1]==(0,1)).all()
                assert np.sum(code[:,0]==0)==271
                assert (np.diff(np.r_[0,np.cumsum(code[:,0])[code[:,0]==0]][:-1])==480).all()
                raw=np.repeat(code[:,1],code[:,0]).reshape(270,480)[::-1]
                assert raw.tobytes()==s.raw(),(n,j,q)
                seen+=1
    print('RLE frames',len(sizes),'verified byte for byte',seen,'min/median/max',min(sizes),int(np.median(sizes)),max(sizes),'bytes')
if __name__=='__main__':run(sys.argv[1],int(sys.argv[2]))
