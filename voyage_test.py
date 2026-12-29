"""Exercise expedition progression, branches and UI through the real model."""
from battle_test import Sky, C, PLAY, WON, LOST, PAUSED, H, CHOICE, L, R, U, D, SPACE, ENTER, ESC, P, T, F, PICK, MENU, RETRY
import sys

BOOK, ROUTE, ATLAS = 1 << 22, 1 << 23, 7
DETAIL = ('route legs duration threat event elites wounds barrages dodges countdown layout danger '
          'lock pending page bullets aces elapsed health best').split()

class Voyage(Sky):
    def __init__(self, name='game'):
        super().__init__(name)
        self.detail=(C.c_uint32*(len(DETAIL)+12))()
        self.dll.voyage_state.argtypes=[C.POINTER(C.c_uint32)]
        self.dll.plan_for.argtypes=[C.c_size_t]
        self.dll.plan_for.restype=C.c_uint8
        self.dll.pending_card.argtypes=[C.c_size_t]
        self.dll.next_partner.argtypes=[C.c_size_t]
        self.dll.linked_count.argtypes=[C.c_size_t,C.c_size_t]

    def state_b(self):
        b=super().state_b()
        self.dll.voyage_state(self.detail)
        for k,i in zip(DETAIL,self.detail):
            setattr(b,k,i)
        b.path=tuple(self.detail[-12:-6])
        b.end=tuple(self.detail[-6:])
        return b

    def start(self,route=0,gun=0,auto=True,hard=False,seed=77,play=True):
        self.go(gun, auto, hard, seed, False)
        for _ in range((route-2)%4):
            self.action(ROUTE)
        assert self.state_b().route==route
        if play:
            self.action(ENTER)

def flight_keys(style,j,b):
    if style=='stay':
        return 0
    if style=='dodge':
        if b.countdown and b.danger and b.countdown<51:
            return [R,D,L,U][b.barrages%4]
        return 0
    if style=='right':
        return R
    return [R,R|U,U,U|L,L,D|L,D,D|R][(j//3)%8]

def sample(game,route=0,gun=0,hard=False,style='stay',seed=77,report=False,build='auto'):
    game.start(route,gun,build=='auto',hard,seed)
    b=game.state_b()
    stages=[]
    boss_at=0
    peak=0
    peakshots=0
    peakbullets=0
    next_stage=0
    picks=0
    for j in range(14000):
        k=flight_keys(style,j,b)
        if build!='auto' and (b.chief!=255 or b.enemies>18):k|=SPACE
        b=game.run_for(12,k)
        peak=max(peak,b.enemies)
        peakshots=max(peakshots,b.shots)
        peakbullets=max(peakbullets,b.bullets)
        if b.mode==CHOICE:
            if b.pending:
                idx=(seed+picks)%2
            else:
                picks+=1
                preferred={'defense':[9,16,17,11,8,5,3,14,6], 'focused':[gun,gun^1,7,6,13,10], 'random':[]}[build]
                idx=min(range(3),key=lambda i:preferred.index(b.cards[i]) if b.cards[i] in preferred else 30+(i*7+seed+picks)%3)
            game.action(PICK[idx])
        if not boss_at and b.chief!=255:boss_at=b.tick
        if b.bosses>next_stage or b.mode==LOST:
            row=(b.bosses,round(b.tick/60,1),round(b.elapsed/120,1),b.kills,b.level,b.hp,b.wounds,b.saves,b.elites,b.dodges,b.barrages,peak,peakshots,peakbullets,''.join(map(str,b.rank[:6])),round((b.tick-boss_at)/60,1) if boss_at else 0,b.bonus)
            if report:print(*row,flush=True)
            stages.append(row)
            peak=peakshots=peakbullets=boss_at=0
            next_stage=b.bosses
        if b.mode in (WON,LOST):break
    assert b.mode in (WON,LOST),(style,b)
    return b,stages

PARTNERS=1<<27
PAIRING=8
WEAPON_KEYS=[*PICK,1<<24,1<<25,1<<26]

def checks(game):
    g=game
    click=lambda x,y:g.action(g.dll.point_at(x,y))
    g.start(play=False)
    for route in [0,1,2,3,0]:
        b=g.state_b()
        assert b.route==route and b.legs==[9,12,3,6][route]
        if route==1:g.action(ROUTE)
        else:click(306,210)
    g.start(play=False)
    click(387,194)
    assert g.state_b().mode==ATLAS
    for i,key in enumerate(WEAPON_KEYS):
        g.action(key)
        assert g.state_b().page==i
    click(360,242)
    assert g.state_b().mode==PAIRING
    click(40,52)
    click(244,208)
    g.action(ESC);g.action(ENTER)
    b=g.run_for(1800)
    assert g.dll.next_partner(0)==5 and b.rank[5]>=2 and b.rank[0]>=2 and g.dll.linked_count(0,5)>0,b
    g.action(P)
    click(169,135)
    assert g.state_b().mode==PAIRING
    s=g.state_b()
    for _ in range(6):g.action(R)
    assert g.state_b().page==s.page
    old=g.raw()
    assert g.run_for(3600).elapsed==s.elapsed and g.raw()==old
    g.action(F);g.action(ESC);g.action(P)
    assert g.state_b().mode==PLAY
    print("All route and atlas controls, priority draft, pinned ICE, paused clock OK")

    # Drive every directional mapping using normal level-ups. Even unowned
    # trigger weapons can be requested before the first wave.
    for src in range(6):
        for dest in range(6):
            if src==dest:continue
            g.start(seed=1000+src*13+dest,play=False)
            g.action(PARTNERS)
            click(42+src*73,52)
            g.action(WEAPON_KEYS[dest])
            g.action(ESC);g.action(ENTER)
            for j in range(100):
                b=g.run_for(35, [R,R|U,U,U|L,L,D|L,D,D|R][j%8])
                if b.mode!=PLAY:break
            assert g.dll.next_partner(src)==dest,(src,dest,b)
            assert g.dll.linked_count(src,dest)>0,(src,dest,b)
            assert all(g.dll.linked_count(src,i)==0 for i in range(6) if i!=dest)
            g.action(RETRY)
            for j in range(100):
                b=g.run_for(35, [R,R|U,U,U|L,L,D|L,D,D|R][j%8])
                if b.mode!=PLAY:break
            assert g.dll.next_partner(src)==dest
            g.action(PARTNERS)
            g.action(RETRY);g.action(ESC)
            assert g.state_b().mode==PLAY
    g.start()
    for i in range(6):
        for _ in range(2-g.state_b().rank[i]):g.dll.test_card(i)
    for j in range(40):
        g.run_for(40, [R,R|U,U,U|L,L,D|L,D,D|R][j%8])
    for src in range(6):
        assert all(g.dll.linked_count(src,i)>0 for i in range(6) if i!=src)
        assert g.dll.linked_count(src,src)==0
    print("All 30 pinned partner directions with normal drafts, retry persistence and 6-way rotation OK")

    for weapon in range(6):
        for end in range(4):
            g.start(auto=False)
            if g.state_b().rank[weapon]==0:g.dll.test_card(weapon)
            for rank in range(2,8):
                g.dll.pending_card(weapon)
                before=g.state_b()
                g.action(PICK[0])
                if rank in (4,7):
                    s=g.state_b()
                    assert s.mode==CHOICE and s.pending and s.rank==before.rank
                    g.action(PICK[2]);assert g.state_b().pending
                    g.action(F)
                    assert g.state_b().rolls==s.rolls and not g.state_b().pending
                    g.action(PICK[0]);g.action(BOOK);g.action(ESC)
                    g.action(P);g.action(P)
                    s=g.state_b()
                    assert s.pending and s.mode==CHOICE and s.rank==before.rank
                    idx=end//2 if rank==4 else end%2
                    if weapon%2==0:click(114+215*idx,122)
                    else:g.action(PICK[idx])
                b=g.state_b()
                assert b.rank[weapon]==rank and b.mode==PLAY,(weapon,end,rank,b)
            assert b.path[weapon]==1+end//2 and b.end[weapon]==end+1
            b=g.run_for(160)
            assert b.kills>0 and b.shots<=120
            g.action(RETRY)
            assert all(v==0 for v in g.state_b().path+g.state_b().end)
    print("24/24 terminal forms, both keyboard and mouse, branch cancellation and retry OK")

    g.start(auto=False)
    g.dll.test_card(0);g.dll.test_card(0);g.dll.pending_card(0)
    g.action(PICK[0]);g.action(R);g.action(P);g.action(T);g.action(P)
    assert g.state_b().rank[0]==4 and g.state_b().path[0]==2 and g.state_b().mode==PLAY
    g.action(PARTNERS);g.action(BOOK);g.action(PARTNERS);g.action(ESC)
    assert g.state_b().mode==PLAY
    print("Suspended card to automatic fork and book navigation OK")
    for w in range(6):
        for branch in range(4):
            g.start(seed=71+w,play=False)
            g.action(BOOK)
            g.action(WEAPON_KEYS[w])
            if w%2:
                for _ in range(branch+1):g.action(F)
            else:
                click(116+215*(branch//2),184+21*(branch%2))
            assert g.dll.plan_for(w)==branch+1
            g.action(ESC);g.action(ENTER)
            for j in range(380):
                b=g.run_for(36, [R,R|U,U,U|L,L,D|L,D,D|R][j%8])
                if b.end[w]==branch+1 or b.mode!=PLAY:break
            assert b.end[w]==branch+1,(w,branch,b.end,b.mode,b.tick)
            g.action(RETRY)
            assert g.dll.plan_for(w)==branch+1
            g.action(BOOK);g.action(WEAPON_KEYS[w]);g.action(RETRY)
            assert g.dll.plan_for(w)==0
    print("24 terminal plans completed by ordinary drafts, retained and cleared")

    # No state injection here. Keep seed, input and draft priority unchanged.
    # Each terminal form must produce distinct combat telemetry even when its
    # name, rank and branch selection are omitted from the comparison.
    for w in range(6):
        variants=set()
        for end in range(4):
            g.start(gun=w if w<3 else 0,seed=117,play=False)
            g.action(BOOK);g.action(WEAPON_KEYS[w])
            click(116+215*(end//2),184+21*(end%2))
            g.action(ESC);g.action(ENTER)
            trace=[]
            for j in range(170):
                # Fire pulses regularly so charge-on-hit perks are observable.
                # Include the first three bosses for heavy-target variants.
                b=g.run_for(120,SPACE | [R,R|U,U,U|L,L,D|L,D,D|R][j%8])
                if b.end[w]:
                    trace.append((b.kills,b.hp,b.hit_count,b.shots,b.bullets,b.energy,
                                  b.shield,b.novas,b.projectiles,b.wounds,b.health))
            variants.add(tuple(trace))
        assert len(variants)==4,(w,len(variants))
    print("Distinct combat traces for all four terminal forms of every weapon")

def journey(game):
    # Standing still must lose even in Standard mode!
    for hard in (False, True):
        b, _ = sample(game, 0, 0, hard, 'stay', 31)
        assert b.mode == LOST, ('AFK should lose', hard, b.bosses, b.elapsed / 120)
        print('AFK hard=' + str(hard), 'LOST at', round(b.elapsed / 120, 1), 's, dodge', b.dodges, '/', b.barrages)
    for route in [0,1,3]:
        for i,build in enumerate(['auto','focused','random','defense']):
            b,stages=sample(game,route,i%3,False,'circle',912+i,build=build)
            assert b.mode==WON and b.bosses==b.legs and b.best==b.score,(route,build,b.mode,b.bosses,b.legs)
            assert 180<b.elapsed/120<1050 and b.elites>=b.legs and b.barrages>=30,(route,build,b.elapsed/120,b.elites,b.barrages)
            assert max(row[4] for row in stages)==b.level and 20<=b.level<=48 and b.bonus==0,(b.level,b.bonus)
            assert max(r[11] for r in stages)<=104 and max(r[12] for r in stages)<=120
            assert stages[-1][3]-stages[-2][3]>stages[0][3]*1.3,(stages[0][3],stages[-1][3]-stages[-2][3])
            assert b.dodges<=b.barrages
            print(route,build,'sec',round(b.elapsed/120,1),'kills',b.kills,'elites',b.elites,'lv',b.level,'ends',b.end,flush=True)
            game.action(SPACE)
            assert game.state_b().area==b.legs and game.state_b().end==b.end
            if not b.auto:game.action(T)
            v=game.run_for(6000, R|U)
            assert v.mode==PLAY and v.bosses>b.bosses and v.hp>0
    for style in ['stay','circle']:
        b,_=sample(game,0,0,True,style,31)
        if style=='stay':assert b.mode==LOST
        if style=='circle':assert b.mode==WON,(b.bosses,b.wounds,b.elapsed/120)
        print("Ace",style,"bosses",b.bosses,"dodge",b.dodges,"/",b.barrages,"time",round(b.elapsed/120,1))

def compare(g,samples=260):
    """Reconstruct packed frames from the real packet encoder byte for byte."""
    import numpy as np
    from time import perf_counter_ns
    from statistics import median
    full=Voyage('full')
    buf=g.packet_buffer()
    sizes=[]
    timings=[]
    def frame(label):
        before=perf_counter_ns()
        n=g.packet(buf)
        timings.append((perf_counter_ns()-before)*0.000001)
        assert 0<n<=len(buf),(label,n)
        sizes.append(n)
        encoded=np.ctypeslib.as_array(buf)[-n:].reshape(-1,2)
        actual=np.repeat(encoded[:,1],encoded[:,0]).reshape(270,480)[::-1]
        expected=np.frombuffer(full.raw(),dtype=np.uint8).reshape(270,480)
        if not np.array_equal(actual,expected):
            y,x=np.nonzero(actual!=expected)
            print("different pixels",label,n,len(y),list(zip(x.tolist(),y.tolist(),actual[y,x].tolist(),expected[y,x].tolist()))[:15])
            print('time',g.state_b().tick,'strike',g.state_b().countdown)
            g.save('test_band');full.save('test_full')
            raise AssertionError("RLE mismatch")
    for route in (0,1,3):
        for q in (g,full):q.start(route,route%3,True,False,832+route)
        highest=0
        for j in range(samples):
            key=[R,D,R|D,U,L,U|R,U|L,D|L][(j//4)%8]
            for q in (g,full):
                b=q.run_for([160,210,0,120][route],key)
            frame((route,j))
            if b.countdown and b.danger:highest=max(highest,b.layout)
            if b.mode==WON:break
        assert b.mode==WON and b.bosses==b.legs and highest>=1,(route,b.bosses,highest)
    for q in (g,full):
        q.start(auto=False,play=False)
    for key in [BOOK,*WEAPON_KEYS,PARTNERS,WEAPON_KEYS[1],ESC,ENTER]:
        for q in (g,full):q.action(key)
        frame(('menu',key))
    for i in range(6):
        for q in (g,full):
            for _ in range(3-q.state_b().rank[i]):q.dll.test_card(i)
            q.dll.pending_card(i)
        for key in [PICK[0],P,P,PICK[i%2]]:
            for q in (g,full):q.action(key)
            frame((i,key))
        for q in (g,full):
            q.dll.test_card(i);q.dll.test_card(i)
            q.dll.pending_card(i)
        for key in [PICK[0],BOOK,ESC,PICK[i//2%2]]:
            for q in (g,full):q.action(key)
            frame((i,key))
    for q in (g,full):q.action(T)
    for j in range(205):
        for q in (g,full):q.run_for(59,[0,U|L,D,R,U][j%5])
        frame(('max',j))
    print('Matched',len(sizes),'expedition frames. Packet bytes max',max(sizes),
        'render ms p50/p95',round(median(timings),3),round(sorted(timings)[int(len(timings)*.95)],3))

def balance_case(params):
    route,hard,style,build,index=params
    end,stages=sample(Voyage(),route,index%3,hard,style,31+index*8623,build=build)
    return (end.mode==WON,end.elapsed/120,end.kills,stages[0][3],
            stages[-1][3]-stages[-2][3] if len(stages)>1 else 0)

def balance():
    """Optional complete matrix used in PERF.md. Runs without displaying windows."""
    from concurrent.futures import ProcessPoolExecutor
    from statistics import median
    with ProcessPoolExecutor(max_workers=3) as pool:
        for route in [3,0,1]:
            relax=[]
            runs=[(False,'stay','auto'),(False,'circle','auto'),(False,'circle','random'),
                  (True,'stay','auto'),(True,'right','auto'),(True,'circle','auto')]
            if route==0:
                runs+=[(False,'stay','defense'),(False,'stay','focused'),
                       (True,'circle','random'),(True,'dodge','focused')]
            for hard,style,build in runs:
                series=list(pool.map(balance_case,[(route,hard,style,build,i) for i in range(9)]))
                wins=sum(r[0] for r in series)
                print('route',route,'challenge',hard,style,build,'clears',wins,'of',len(series),
                      'median kills in first/last section',median(r[3] for r in series),
                      median(r[4] for r in series),flush=True)
                if not hard:
                    assert wins==len(series)
                    relax.extend(series)
            times=[r[1] for r in relax]
            kills=[r[2] for r in relax]
            assert min(times)>600 and max(times)<1800
            print('Relax',route,len(relax),'seconds',round(min(times),2),round(max(times),2),
                  'kills',min(kills),max(kills))

if __name__=='__main__':
    g=Voyage()
    if 'balance' in sys.argv:
        balance()
        sys.exit()
    if 'compare' in sys.argv:
        compare(g)
        sys.exit()
    if 'profile' not in sys.argv:
        checks(g)
        if 'quick' not in sys.argv:journey(g)
        sys.exit()
    print('stage time real kills level hp hits respawns elites dodges strikes maxF maxS maxB build bossSecs bonus')
    for route,gun,hard,style in [(0,0,False,'stay'),(0,2,True,'stay'),(0,2,True,'circle'),(0,1,True,'dodge'),(3,0,False,'right'),(1,1,False,'circle')]:
        print(route,gun,hard,style)
        sample(g,route,gun,hard,style,report=True)
