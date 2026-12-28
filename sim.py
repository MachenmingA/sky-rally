"""Drive the same Rust flight and renderer through a small test-only DLL."""
from pathlib import Path
import sys,os,ctypes as C,statistics as stats,time,hashlib
from types import SimpleNamespace
from PIL import Image
ROOT=Path(__file__).resolve().parent
os.chdir(ROOT)
K_LEFT,K_RIGHT,K_UP,K_DOWN,K_BOOST,K_ENTER,K_ESC,K_P,K_R,K_H,K_MENU,K_NEXT=(1<<n for n in range(12))
KEYS='x y vx vy bank pitch distance speed time fuel mode done hits stars streak score shield course last turbo tx ty radius best award high_combo badge record reward goal theme difficulty'.split()
class Sim:
    def __init__(self,name='game'):
        self.dll=C.CDLL(str(ROOT/(name+'.dll')))
        self.pal=(C.c_uint32*256)();self.state=(C.c_float*len(KEYS))()
        d=self.dll
        d.image.argtypes=[C.POINTER(C.c_uint32)];d.image.restype=C.c_void_p
        d.read_state.argtypes=[C.POINTER(C.c_float)]
        d.place.argtypes=[C.c_float]*5
        d.drive.argtypes=[C.c_uint32,C.c_bool,C.c_bool]
        d.follow_pointer.argtypes=[C.c_uint32,C.c_bool]
        d.fresh.argtypes=[C.c_size_t]
        self.scale=d.draw_scale() if hasattr(d,"draw_scale") else 1
        self.size=(480*self.scale,270*self.scale)
        d.clear_all()
    def st(self):
        self.dll.read_state(self.state)
        return SimpleNamespace(**dict(zip(KEYS,self.state)))
    def fresh(self,idx):
        self.dll.fresh(idx)
    def action(self,k):
        self.dll.event(k)
    def start(self,idx=0):
        self.fresh(idx);self.action(K_ENTER)
    def step(self,k=0,n=1):
        self.dll.step_n(k,n)
    def packet_buffer(self):
        # Query the test DLL, so changing the packet size cannot overrun a
        # fixed-length Python buffer from a different release.
        d=self.dll
        d.packet_capacity.restype=C.c_size_t
        d.pack_frame.argtypes=[C.POINTER(C.c_uint8),C.c_size_t]
        d.pack_frame.restype=C.c_size_t
        data=(C.c_uint8*d.packet_capacity())()
        assert d.pack_frame(data,len(data)-1)==0
        return data
    def packet(self,buf):
        return self.dll.pack_frame(buf,len(buf))
    def raw(self):
        return C.string_at(self.dll.image(self.pal),self.size[0]*self.size[1])
    def display(self):
        img=Image.frombytes('P',self.size,self.raw())
        img.putpalette([c>>k&255 for c in self.pal for k in (16,8,0)])
        return img.convert('RGB')
    def save(self,name,N=2):
        self.display().resize((480*N,270*N),0).save(name+'.png')
    def cross(self,dist,dx=0):
        s=self.st()
        self.dll.place(s.tx+dist,s.ty,.00001,dx,0)
        self.step()
        return self.st()
    def auto(self,n,render=False,boost=False):
        return self.dll.drive(n,render,boost)
    def check(self):
        d=self.dll
        d.clear_all(); self.fresh(0)
        assert d.buttons()==4096+8192
        assert self.st().mode==0
        self.action(K_LEFT);assert self.st().course==3
        self.action(K_RIGHT);assert self.st().course==0
        self.action(K_H);assert self.st().mode==5
        self.action(K_ESC);assert self.st().mode==0
        self.action(K_BOOST);assert self.st().mode==1
        self.step(K_RIGHT|K_UP|K_BOOST,50);s=self.st()
        assert s.x>0 and s.y>12 and s.fuel<1 and s.turbo>.8 and s.speed>18
        self.action(K_P); assert self.st().mode==2
        frozen=self.raw();self.step(K_BOOST,720);assert frozen==self.raw()
        self.action(K_H);assert self.st().mode==5
        self.action(K_ESC);assert self.st().mode==2
        self.action(K_P);assert self.st().mode==1
        self.action(K_R);s=self.st();assert s.score==s.done==s.x==0 and s.shield==3
        self.action(K_ESC);self.action(K_ESC);assert self.st().mode==0
        self.start(0)
        assert self.cross(4.25).last==2
        assert self.cross(4.251).last==1 and self.st().shield==2
        for _ in range(5):self.cross(0)
        s=self.st();assert s.streak==5 and s.shield==3 and s.last==4
        self.cross(4.26);assert self.st().streak==0
        self.cross(4.26);self.cross(4.26);assert self.st().mode==4 and self.st().shield==0
        self.action(K_R);assert self.st().mode==1 and self.st().shield==3
        self.step(0,4200);assert self.st().mode==4
        self.start(0)
        # At high horizontal speed the crossing is interpolated inside the tick.
        assert self.cross(4.24,11.50).last==2
        self.start(1);self.step(K_RIGHT|K_DOWN,237);s=self.st()
        assert s.x==15 and 4.09<s.y<4.11
        self.step(K_LEFT|K_UP,460);s=self.st();assert s.x==-15 and 20.34<s.y<20.36
        print('Input, restart, boundaries, focus-equivalent pause, bonus, failure and collision: OK')
        d.clear_all()
        for i in range(3):
            for turbo in [False,True]:
                self.start(i)
                self.auto(6000,boost=turbo)
                s=self.st()
                print('Course',i,'boost',turbo,'hits',int(s.hits),'perfect',int(s.stars),'score',int(s.score),'seconds',round(s.time,2))
                assert s.hits==s.goal==s.done and s.mode==3 and s.shield==3 and s.award==3 and s.badge==3
                assert s.best>=s.score
                self.action(K_NEXT);assert self.st().course==(i+1)%4 and self.st().mode==1
        for i in range(3):
            for turbo in [False,True]:
                self.start(i)
                d.follow_pointer(4000,turbo)
                s=self.st()
                print('Pointer tracking',i,'boost',turbo,'hits',int(s.hits),'perfect',int(s.stars))
                assert s.hits==s.goal and s.mode==3
        self.start(3);self.auto(120*60*60,boost=True)
        s=self.st()
        print('Endless',round(s.time),'seconds',int(s.done),'gates',int(s.hits),'hits, mode',int(s.mode))
        assert s.mode==1 and s.done>4000 and s.difficulty==1
        self.start(3);self.step(0,6000);assert self.st().mode==4
        print('All functional checks passed.')
    def tour(self):
        for i in range(4):
            self.fresh(i);self.step(0,121);self.save('splash'+str(i))
            self.action(K_ENTER)
            for j in range(13):
                self.auto(79,False,False);self.save('fly'+str(i)+'_'+str(j))
            self.auto(5000);self.save('result'+str(i))
        self.start(0);self.step(K_RIGHT|K_BOOST,144);self.save('boost')
        self.step(K_DOWN,95);self.save('low')
        self.step(K_LEFT,182);self.save('skim')
        self.step(0,2000);self.save('lost')
def compare():
    names=sys.argv[2:] or ['game','full']
    sims=[Sim(n) for n in names]
    for i in range(4):
        for q in sims:q.fresh(i)
        for j in range(116):
            for q in sims:
                if j==6:q.action(K_BOOST)
                q.auto(24,boost=j%4==2) if j>=6 else q.step(0,44)
            data=[q.raw()+bytes(q.pal) for q in sims]
            assert all(d==data[0] for d in data),(i,j,[hashlib.sha256(d).hexdigest()[:6] for d in data])
    print('464 identical scenes including palette and all',sims[0].size[0]*sims[0].size[1],'pixels.')
    for name,a in zip(names,sims):
        samples=[]
        for i in range(7):
            a.start(2);a.auto(82)
            t0=time.perf_counter_ns();a.auto(740,True,False)
            samples.append((time.perf_counter_ns()-t0)/370e6)
        print(name,'state bytes',a.dll.bytes(),'median ms',round(stats.median(samples),3),'min/max',round(min(samples),3),round(max(samples),3))
if __name__=='__main__':
    s=Sim()
    if 'compare' in sys.argv:compare()
    elif 'tour' in sys.argv:s.tour()
    else:s.check()
