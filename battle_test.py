"""Deterministic simulation of combat through the actual game model and renderer."""
from sim import Sim,C,ROOT,Image
import sys,time,statistics,struct
from types import SimpleNamespace
FIELDS='mode tick area wave bosses chief score kills hp max_hp saves energy combo high level xp need cursor a b c rolls rare enemies shots gems auto hard gun hit_count projectiles spawned pickups pulse shield finish x y classic bonus fog boss_hp frenzy frenzies novas stop revived equipped'.split()
PLAY,PAUSED,WON,LOST,HELP,CHOICE=1,2,3,4,5,6
L,R,U,D,SPACE,ENTER,ESC,P,RETRY,H,MENU,NEXT,START,FULL,TAB,ONE,TWO,THREE,F,V,M,T=[1<<n for n in range(22)]
PICK=[ONE,TWO,THREE]
class Sky(Sim):
    def __init__(self,name='game'):
        super().__init__(name)
        self.rawdata=(C.c_uint32*(len(FIELDS)+18))()
        self.dll.battle_state.argtypes=[C.POINTER(C.c_uint32)]
        self.dll.combat_start.argtypes=[C.c_uint32,C.c_size_t,C.c_int,C.c_int,C.c_int]
    def go(self,gun=0,auto=False,hard=False,seed=77,play=True):
        self.dll.combat_start(seed,gun,hard,auto,play)
    def state_b(self):
        self.dll.battle_state(self.rawdata)
        b=SimpleNamespace(**dict(zip(FIELDS,self.rawdata)))
        b.rank=tuple(self.rawdata[len(FIELDS):])
        b.cards=(b.a,b.b,b.c)
        b.x,b.y=struct.unpack('ff',struct.pack('II',b.x,b.y))
        return b
    def run_for(self,frames,keys=0):
        self.step(keys,frames*2);return self.state_b()
    def summary(self,st):
        return ('%.1fs'% (st.tick/60),st.mode,st.area+1,st.bosses,st.kills,st.level,st.hp,st.saves,st.enemies,st.combo,st.rank[:6])
def profile(s,opt=''):
    for gun in range(3):
        s.go(gun,True)
        levels=[];boss=[];peak=0;pop=[];old=s.state_b()
        for j in range(1400):
            u=s.run_for(12)
            peak=max(peak,u.enemies)
            pop.append(u.enemies)
            if u.level!=old.level:levels.append(round(u.tick/60,1))
            if old.chief==255 and u.chief!=255:boss.append(round(u.tick/60,1))
            if old.bosses!=u.bosses:boss.append(round(u.tick/60,1))
            if u.mode!=PLAY:break
            old=u
        print('primary',gun,'final',s.summary(u),'peak,mean',peak,round(statistics.mean(pop),2))
        print('level',levels[:21],'boss',boss)
def visual_checks(s):
    import numpy as np
    s.go()
    s.dll.flight_pose.argtypes=[C.c_uint32,C.c_float]
    coverage=[]
    for roll in [-.56,0,.56]:
        for n in range(32):
            s.dll.flight_pose(n,roll)
            img=np.frombuffer(s.raw(),dtype='u1').reshape(270,480)[110:190,204:276]
            coverage.append(int(((img>=164)&(img<212)).sum()))
    assert min(coverage)>120 and max(coverage)<900,(min(coverage),max(coverage))
    for kind in (0,1,6):
        s.go()
        frames=set()
        for age in range(24):
            s.dll.craft_fx(kind,age)
            frames.add(s.display().crop((120,96,204,178)).tobytes())
        assert len(frames)>=10
    print('96 headings and rolls; center plane pixels',min(coverage),max(coverage),'; three distinct impact timelines OK')

def endurance(s):
    s.go(0,True,False,452)
    for j in range(1500):
        k = [R,R|U,U,U|L,L,D|L,D,D|R][(j//4)%8]
        b = s.run_for(6, k)
        if b.mode == WON: break
    assert b.mode==WON, s.summary(b)
    s.action(SPACE)
    seen=[]
    buf=s.packet_buffer()
    for i in range(60):
        k = [R,R|U,U,U|L,L,D|L,D,D|R][(i//2)%8]
        b=s.run_for(120, k)
        assert b.mode==PLAY and b.hp>0, s.summary(b)
        size=s.packet(buf)
        assert size>0
        seen.append(size)
    print('Endless seconds',round(b.tick/60,1),'kills',b.kills,'bosses',b.bosses,'level',b.level,'largest RLE',max(seen))
    assert b.bosses>4 and b.kills>1000

def relax(s):
    # Standing still in Standard mode must lose; active dodging must win.
    s.go(0,True,False,89776)
    for _ in range(1200):
        b=s.run_for(8, 0)
        if b.mode==LOST: break
    assert b.mode==LOST, ('AFK should lose', s.summary(b))
    print('Standard AFK lost as expected at', round(b.tick/60, 1), 's')
    for weapon in range(3):
        s.go(weapon,False,False,89776+weapon)
        for j in range(1800):
            k = [R,R|U,U,U|L,L,D|L,D,D|R][(j//6)%8]
            if j % 20 == 0: k |= SPACE
            b=s.run_for(8, k)
            if b.mode==CHOICE:
                pick=max(range(3),key=lambda i:int(b.cards[i] in [weapon,9,11,16,17,18,7,6]))
                s.action(PICK[pick])
            if s.state_b().mode==CHOICE:s.action(ONE)
            if b.mode==WON:break
        assert b.mode==WON and b.tick<9000,s.summary(b)
        print('Active Standard run',weapon,'cleared',b.bosses,'bosses in',round(b.tick/60,1),'s')
def validate_offers(b):
    assert b.mode==CHOICE
    assert len(set(b.cards))==3
    for i in b.cards:
        assert 0<=i<21 and (i>=18 or b.rank[i]<(7 if i<6 else 2 if i<12 else 1))
    if b.rare:assert 12<=b.cards[0]<18

def controls(s):
    pos=s.dll.point_at
    s.go(play=False)
    assert pos(100,203)==START and pos(285,251)==TAB
    assert pos(354,250)==M and pos(437,252)==FULL
    for n in range(3):
        k=pos(50+n*54,145)
        assert k==PICK[n]
        s.action(k);assert s.state_b().gun==n
    s.action(H);assert s.state_b().mode==HELP
    s.action(ESC);s.action(TAB)
    assert s.state_b().classic and pos(378,252)==TAB
    s.action(TAB);s.action(L)
    assert s.state_b().gun==1
    s.action(V);assert s.state_b().hard
    s.action(V);s.action(ENTER)
    state=s.run_for(20,R|D)
    s.dll.drag(24,30,30)
    m=s.state_b()
    assert m.x<state.x and m.y<state.y
    s.action(P);frozen=s.raw()
    b=s.run_for(70,U)
    assert b.mode==PAUSED and frozen==s.raw()
    s.action(H);s.action(ESC);s.action(P)
    b=s.run_for(1000)
    validate_offers(b)
    prev=s.raw()
    for j in range(3):
        s.action(F);b=s.state_b()
        validate_offers(b)
        assert b.rolls==2-j and s.raw()!=prev
        prev=s.raw()
    s.action(F);st=s.run_for(5000,R)
    assert st.tick==b.tick and st.cards==b.cards and s.raw()==prev
    s.action(P);s.action(P)
    assert s.state_b().mode==CHOICE
    for j in range(3):
        assert pos(85+j*151,128)==PICK[j]
    picked=st.cards[2];s.action(THREE)
    assert s.state_b().rank[picked]==st.rank[picked]+1
    b=s.run_for(3500)
    validate_offers(b)
    s.action(P);s.action(T);s.action(P)
    assert s.state_b().mode==PLAY and s.state_b().auto
    s.action(RETRY)
    b=s.state_b()
    assert sum(b.rank)==1 and b.rolls==3 and b.kills==0
    s.action(ESC);s.action(ESC);assert s.state_b().mode==0
    print('Menu, keys, click, drag, reroll limit, frozen choice, pause, retry, legacy switch OK')

def life_and_caps(s):
    for hard,phoenix in [(False,False),(True,False),(True,True),(False,True)]:
        s.go(hard=hard)
        if phoenix:s.dll.test_card(17)
        s.dll.test_card(0)
        old=s.state_b()
        s.dll.test_hit()
        b=s.run_for(5)
        if not phoenix:
            assert b.mode==LOST
            s.action(ENTER);assert s.state_b().hp==(6 if hard else 8)
        else:
            assert b.hp==b.max_hp and b.rank==old.rank and b.novas>0 and b.revived
            s.dll.test_hit();b=s.run_for(10)
            assert b.mode==LOST
    s.go(0)
    for j in range(18):
        for _ in range(7):s.dll.test_card(j)
    st=s.state_b();assert st.rank==(7,)*6+(2,)*6+(1,)*6
    st=s.run_for(900)
    validate_offers(st)
    assert sorted(st.cards)==[18,19,20]
    s.action(PICK[st.cards.index(19)]);assert s.state_b().bonus==1
    print('Full restoration, one-shot revive, challenge failure, all 18 upgrade caps and fallback OK')

def run_many(s,n=24):
    reports=[]
    offers=set()
    for i in range(n):
        s.go(i%3,i%2==0,False,i*389+51)
        t0=s.state_b()
        for j in range(1100):
            k=[R,R|U,U,U|L,L,D|L,D,D|R][(j//3)%8]
            if j%12==0:k|=SPACE
            st=s.run_for(17,k)
            assert st.enemies<=104 and st.shots<=120 and st.gems<=100
            if st.mode==CHOICE:
                validate_offers(st);offers.update(st.cards)
                s.action(PICK[(i+j)%3])
                if s.state_b().mode==CHOICE:s.action(PICK[i%2])
            if st.mode in (WON,LOST):break
        assert st.mode==WON and st.bosses==3 and st.frenzies>0,(i,s.summary(st))
        reports.append([st.kills,st.tick/60,st.level,st.frenzies,st.saves])
        s.action(SPACE)
        assert s.state_b().area==3 and s.state_b().rank==st.rank
        if not st.auto:s.action(T)
        for j in range(100):
            st=s.run_for(32,[R,R|U,U,U|L,L,D|L,D,D|R][j%8])
            if st.mode!=PLAY:break
        assert st.bosses>=4 and st.mode==PLAY,(i,s.summary(st))
    stat=list(zip(*reports))
    print(n,'relax runs plus endless continuation, ranges for kills, seconds, level, frenzy, rescue',
          [(round(min(c),2),round(max(c),2)) for c in stat])
    assert set(range(18))<=offers,'Missing draft option '+str(set(range(18))-offers)

def combo_checks(s):
    import itertools
    for a,b in itertools.combinations(range(6),2):
        s.go(0 if a>=3 else a,auto=True)
        for i in (a,b):
            for _ in range(2-s.state_b().rank[i]):s.dll.test_card(i)
        assert s.dll.next_partner(a)==b and s.dll.next_partner(b)==a
        s.run_for(160)
        assert s.dll.linked_count(a,b)>0,(a,b)
        assert s.dll.linked_count(b,a)>0,(b,a)
        assert s.dll.linked_count(a,a)==0
    print('15 arbitrary pairs, all 30 directed payloads, no self-links')
def soundcheck(s):
    import numpy as np
    a=(C.c_int16*16000)();peaks=[]
    for flag in [1<<k for k in range(15)]+[32767]:
        s.dll.render_fx(a,len(a),flag)
        dat=np.ctypeslib.as_array(a).astype(np.float32)
        assert abs(dat[0])<4 and not dat[-100:].any()
        high=abs(dat).max();peaks.append(int(high))
        assert 128<high<27501
    s.go(2,True)
    s.run_for(150)
    assert s.dll.sound_events()&4
    print('15 effects and simultaneous playback OK, max absolute signed PCM sample',max(peaks))

def compare(s,limit=240):
    import numpy as np
    b=Sky('full')
    packets=s.packet_buffer()
    sizes=[];elapsed=[]
    def check(t):
        reference=b.raw()
        start=time.perf_counter_ns()
        n=s.packet(packets)
        elapsed.append((time.perf_counter_ns()-start)/1e6)
        assert n>0,(t,'packet overflow')
        sizes.append(n)
        code=np.ctypeslib.as_array(packets)[-n:].reshape(-1,2)
        screen=np.repeat(code[:,1],code[:,0]).reshape(270,480)[::-1].copy()
        screen2=np.frombuffer(reference,dtype='u1').reshape(270,480)
        if screen.tobytes()!=reference:
            yy,xx=np.nonzero(screen!=screen2)
            print('difference',t,len(yy),xx[:6],yy[:6],screen[yy[0],xx[0]],screen2[yy[0],xx[0]],flush=True)
            s.save('test_band');b.save('test_full')
            raise AssertionError('strip mismatch')
    for primary in range(3):
        for q in [s,b]:q.go(primary,True,False,primary*492+112)
        for j in range(limit):
            for q in [s,b]:
                v=q.run_for(31,[0,U,R,U|R,D,L][(j//3)%6])
                if v.mode==WON:q.action(ENTER)
            check((primary,j))
    for q in [s,b]:q.go(1,False,False,543,False)
    for k in [H,ESC,ENTER,0,F,F,P,H,ESC,P,THREE,0,ONE,P,P]:
        for q in [s,b]:
            if k:q.action(k)
            else:q.run_for(1200)
        check(('overlay',k))
    print(len(sizes),'complete frames match reference, max bytes',max(sizes),
          'ms p50/p95',round(statistics.median(elapsed),3),round(sorted(elapsed)[int(.95*len(elapsed))],3))

if __name__=='__main__':
    game=Sky()
    if 'endurance' in sys.argv:endurance(game)
    elif 'profile' in sys.argv:profile(game)
    elif 'compare' in sys.argv:compare(game)
    else:
        controls(game)
        life_and_caps(game)
        combo_checks(game)
        relax(game)
        visual_checks(game)
        soundcheck(game)
        run_many(game)
        print('Battle checks passed.')
