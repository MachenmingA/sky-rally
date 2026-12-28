"""Exercise only windows owned by our child process and collect actual OS counters."""
from pathlib import Path
import ctypes as C
from ctypes import wintypes as T
import time,subprocess,sys,os
from PIL import Image
import win32gui as ui,win32process as proc,win32ui,win32con as key,psutil
ROOT=Path(__file__).resolve().parent
os.chdir(ROOT)
app_path=ROOT/(sys.argv[1] if len(sys.argv)>1 else 'game.exe')
assert app_path.resolve().parent == ROOT and app_path.name=='game.exe'
mode=sys.argv[2] if len(sys.argv)>2 else 'quick'
info=subprocess.STARTUPINFO()
info.dwFlags|=subprocess.STARTF_USESHOWWINDOW
info.wShowWindow=0 if mode in ('stress','pilot','atomic','profile','large','battle','audio','marathon','expedition') else 4
child=subprocess.Popen([str(app_path)],startupinfo=info)
ps=psutil.Process(child.pid)
getGui=C.windll.user32.GetGuiResources
getGui.argtypes=[T.HANDLE,T.DWORD]
getGui.restype=T.DWORD
hwnd=0
def found(w,l):
    global hwnd
    if proc.GetWindowThreadProcessId(w)[1]==child.pid and ui.GetClassName(w)=='SkyRallyWnd':hwnd=w
def metrics(label):
    m=ps.memory_info()
    uss=ps.memory_full_info().uss
    print(label,'KiB: private',m.private//1024,'working',m.rss//1024,'peak',m.peak_wset//1024,'USS',uss//1024,
          'user/gdi',getGui(int(child._handle),1),getGui(int(child._handle),0),'handles',ps.num_handles(),flush=True)
def tap(v,delay=.12):
    if isinstance(v,str):v=ord(v)
    ui.PostMessage(hwnd,key.WM_KEYDOWN,v,0)
    time.sleep(.035)
    ui.PostMessage(hwnd,key.WM_KEYUP,v,0)
    time.sleep(delay)
def frame(name,flag=3):
    if not ui.IsWindow(hwnd) or child.poll() is not None:raise RuntimeError('The test window closed')
    l,t,w,h=ui.GetClientRect(hwnd)
    assert w>0 and h>0,'Test window has no client area'
    dc=ui.GetDC(hwnd);src=win32ui.CreateDCFromHandle(dc);tmp=src.CreateCompatibleDC()
    bmp=win32ui.CreateBitmap();bmp.CreateCompatibleBitmap(src,w,h)
    prev=tmp.SelectObject(bmp)
    printer=C.windll.user32.PrintWindow
    printer.argtypes=[T.HWND,T.HDC,T.UINT];printer.restype=T.BOOL
    # A nonvisible, layered desktop can return the previous composite first.
    # Request a fresh desktop image before the actual capture.
    printer(hwnd,tmp.GetSafeHdc(),3)
    time.sleep(.035)
    ok=printer(hwnd,tmp.GetSafeHdc(),flag)
    out=Image.frombuffer('RGB',(w,h),bmp.GetBitmapBits(True),'raw','BGRX',0,1)
    tmp.SelectObject(prev)
    ui.DeleteObject(bmp.GetHandle());tmp.DeleteDC();src.DeleteDC()
    ui.ReleaseDC(hwnd,dc)
    out.save(name+'.png')
    if mode not in ('atomic','pilot','profile','battle','audio','marathon','expedition'):print(name,ok,out.getpixel((30,50)),out.getextrema()[0],flush=True)
    assert out.getextrema()[0][1]>90 and out.getextrema()[0][0]<100,'empty image'
    return out
def click(x,y,seconds=.08):
    l,t,w,h=ui.GetClientRect(hwnd)
    q=x*w//480 + ((y*h//270)<<16)
    ui.PostMessage(hwnd,key.WM_MOUSEMOVE,0,q)
    ui.PostMessage(hwnd,key.WM_LBUTTONDOWN,1,q)
    time.sleep(seconds)
    ui.PostMessage(hwnd,key.WM_LBUTTONUP,0,q)
    time.sleep(.1)
def hold(v,seconds):
    if isinstance(v,str):v=ord(v)
    ui.PostMessage(hwnd,key.WM_KEYDOWN,v,0);time.sleep(seconds);ui.PostMessage(hwnd,key.WM_KEYUP,v,0)
def init():
    for _ in range(125):
        ui.EnumWindows(found,None)
        if hwnd:break
        if child.poll()!=None:raise RuntimeError('exited: '+str(child.returncode))
        time.sleep(.04)
    assert hwnd,'no game window'
    print('Game',ui.GetWindowText(hwnd),ui.GetClientRect(hwnd),'visible',ui.IsWindowVisible(hwnd),flush=True)
    time.sleep(.38)
def verify():
    if mode=='large':test_position()
    else:init()
    tap(key.VK_TAB)
    metrics('menu')
    frame('native_title')
    tap(32,.35);metrics('play')
    hold('D',.3)
    frame('native_play')
    tap('P');metrics('pause')
    p=frame('native_pause')
    time.sleep(.25);q=frame('native_still')
    print('frozen in pause',p.tobytes()==q.tobytes(),flush=True)
    assert p.tobytes()==q.tobytes()
    tap(27);tap('H');frame('native_guide');tap(27);tap(39);tap(13)
    click(353,64,.24)
    frame('native_drag')
    tap('R');tap(27);click(233,134)
    metrics('resumed')
    time.sleep(.45)
    if mode in ('extended','large'):
        w=ui.GetClientRect(hwnd)
        if mode=='large':
            box=ui.GetWindowRect(hwnd)
            original=(box[2]-box[0],box[3]-box[1])
            # Avoid WM_WINDOWPOSCHANGING shrinking this test client to the
            # monitor work area by the non-client height of its title bar.
            ui.SetWindowPos(hwnd,key.HWND_BOTTOM,-3900,-3000,original[0]-w[2]+2560,original[1]-w[3]+1440,key.SWP_NOACTIVATE|0x0400)
            time.sleep(.32)
        else:tap(key.VK_F11,.28)
        new=ui.GetClientRect(hwnd)
        frame('native_full')
        print('Client area',w,new,flush=True);assert new!=w
        if mode=='large':assert new[2:]==(2560,1440)
        metrics('full')
        if mode=='large':
            ui.SetWindowPos(hwnd,key.HWND_BOTTOM,-3400,-2900,*original,key.SWP_NOACTIVATE)
            time.sleep(.18)
        else:tap(key.VK_F11,.18)
        assert ui.GetClientRect(hwnd)==w
        tap('R');time.sleep(8.86);frame('native_lost');metrics('lost')
        tap('R');time.sleep(.3);frame('native_replay')
        if mode=='large':
            first=ps.memory_info().private
            g0=getGui(int(child._handle),0)
            for j in range(100):
                tap('R',.064)
                if j in (9,49,99):metrics(str(j+1)+' restarts')
            time.sleep(.15)
            assert ps.memory_info().private-first<=256*1024
            assert getGui(int(child._handle),0)<=g0+2
            frame('native_final')
        if mode=='extended':
            ui.ShowWindow(hwnd,key.SW_MINIMIZE);time.sleep(.4);metrics('minimized')
            ui.ShowWindow(hwnd,key.SW_SHOWNOACTIVATE);time.sleep(.2);frame('native_restored')
    metrics('end')
def stress():
    init();metrics('initial')
    tap(key.VK_TAB)
    tap(32);metrics('start')
    for i in range(10):
        tap('R',.12)
        tap(80,.05);tap(80,.05)
    metrics('10 restarts')
    for j in range(4):
        for _ in range(3):
            tap(key.VK_F11,.12)
            tap(key.VK_F11,.12)
        metrics(str((j+1)*3)+' cycles visible='+str(ui.IsWindowVisible(hwnd)))
    for j in range(3):
        for _ in range(25):tap('R',.07)
        metrics(str(25*(j+1))+' restarts')
    time.sleep(3)
    metrics('finish')
def test_position():
    init()
    # Hidden windows cannot be inspected via PrintWindow on Windows 11.
    # Show our test window on a nonvisible part of the desktop, without focus.
    ui.SetWindowPos(hwnd,key.HWND_BOTTOM,-3400,-2900,0,0,key.SWP_NOSIZE|key.SWP_NOACTIVATE|key.SWP_SHOWWINDOW)
    time.sleep(.25)
def pilot():
    test_position()
    tap(key.VK_TAB)
    metrics('initial')
    first=frame('pilot_menu')
    # A real-time keyboard replay, using the authored beginner route.
    xs=[0,4,8,6,0,-6,-9,-6,1,8,10,5,-3,-10,-8,-1,6,0]
    ys=[0,1,2,0,-2.5,-4,-1,3,4,2,-2,-4,-2,2,5,3,0,0]
    t0=time.perf_counter()
    tap(32,.14)
    def at(target):
        gap=target+t0-time.perf_counter()
        if gap>0:time.sleep(gap)
    samples=[]
    at(.8)
    frame('pilot_gate')
    metrics('before first gate')
    for i in range(1,len(xs)):
        dx=xs[i]-xs[i-1];dy=ys[i]-ys[i-1]
        t=2*i+.69
        a=ord('D' if dx>0 else 'A');b=ord('W' if dy>0 else 'S')
        actions=[(t,a,True),(t,b,True),(t+.036+abs(dx)/11.5,a,False),(t+.036+abs(dy)/8.65,b,False)]
        for timestamp,k,down in sorted(actions):
            at(timestamp)
            ui.PostMessage(hwnd,key.WM_KEYDOWN if down else key.WM_KEYUP,k,0)
        if i in (1,6,10,14):frame('pilot_turn'+str(i))
        samples.append(ps.memory_info().private//1024)
        if i in (3,9,16):metrics('gate '+str(i))
    at(38.)
    won=frame('pilot_direct',1)
    time.sleep(.30)
    second=frame('pilot_finish',3)
    print('Direct and composite match',won.tobytes()==second.tobytes(),flush=True)
    metrics('result')
    print('flight private min/max KiB',min(samples),max(samples),flush=True)
    tap(39,.5)
    frame('pilot_next')
    tap(27);tap(27)
    frame('pilot_return')
    # The 3-star panel has gold star pixels here, the next level has a sunset.
    small=won.resize((480,270),0)
    p=small.getpixel((213,91));print('First medal',p,flush=True)
    assert p[0]>234 and p[1]>174 and p[2]<125
    assert small.getpixel((143,169))[2]<95 and small.getpixel((258,186))[0]>225
    assert won.tobytes()==second.tobytes()
    assert Image.open('pilot_next.png').resize((480,270),0).getpixel((319,4))[0]>60
    assert max(samples)-min(samples)<512,'private commit drift > 512 KiB in one run'
def atomic():
    test_position()
    tap(key.VK_TAB)
    metrics('initial')
    tap(32,.5)
    wrong=[0,0]
    for i in range(12):
        tap('R',.165)
        tap('P',.10)
        for n,flag in enumerate([1,3]):
            img=frame('sw'+str(flag),flag).resize((480,270),0)
            bottom=img.crop((160,158,319,192))
            top=img.crop((170,84,320,111))
            if img.getpixel((3,251))[0]>50 or img.getpixel((10,18))[0]>60 or bottom.getpixel((12,13))!=(19,80,115) or top.getextrema()[0][1]<128:
                img.save('sw_bad'+str(flag)+'_'+str(i)+'.png')
                wrong[n]+=1
        if i%3==2:metrics('paused '+str(i))
    print('Incorrect frames for PW=1 and 3:',wrong,'of 12',flush=True)
    assert wrong==[0,0]
    metrics('end')
def profile():
    test_position()
    tap(key.VK_TAB)
    metrics('initial')
    tap(32,.45)
    m0=ps.cpu_times()
    start=time.perf_counter()
    frames=[];private=[];ws=[]
    for i in range(32):
        time.sleep(.10)
        now=ps.memory_info()
        private.append(now.private//1024);ws.append(now.rss//1024)
    end=time.perf_counter()
    m1=ps.cpu_times()
    print('single core CPU %',round(((m1.user-m0.user)+(m1.system-m0.system))/(end-start)*100,2),
       'private KiB',min(private),max(private),'working KiB',min(ws),max(ws))
    tap('P')
    pause1=frame('profile_pause',1).resize((480,270),0)
    pause2=frame('profile_dwm',3).resize((480,270),0)
    print('pause snapshots match',pause1.tobytes()==pause2.tobytes())
    metrics('paused')
    print('mapped memory',len(ps.memory_maps()),flush=True)
    metrics('end')
def battle():
    test_position()
    metrics('battle menu')
    if mode!='audio':tap('M')
    menu=frame('battle_menu')
    if mode=='expedition':
        tap('G')
        click(128,184)
        frame('voyage_plan')
        tap('C')
        frame('voyage_preflight')
        tap('6')
        frame('voyage_pin')
        tap(27)
        tap('T')
        tap(32)
        started=time.perf_counter()
        before=ps.cpu_times()
        for sec in [2,20,67,95,145,235,366,473,584,692,793,880,948]:
            time.sleep(max(.005,started+sec-time.perf_counter()))
            snap=frame('voyage_'+str(sec)).resize((480,270),0)
            assert snap.getpixel((11,12))[0]>160 or snap.getpixel((11,12))[1]>48, 'lost health display'
            metrics(str(sec)+'s')
        for _ in range(225):
            final=frame('voyage_result').resize((480,270),0)
            if final.getpixel((256,185))[0]>220 and final.getpixel((120,183))[0]<100 and final.getpixel((85,25))[0]>150:
                break
            time.sleep(1.)
        else:
            raise AssertionError('Victory overlay not observed')
        duration=time.perf_counter()-started
        after=ps.cpu_times()
        print('Expedition wall seconds',round(duration,2),'CPU relative to a single core',round((after.user+after.system-before.user-before.system)/duration*100,2),flush=True)
        metrics('cleared')
        tap(32)
        time.sleep(2.)
        live=frame('voyage_endless').resize((480,270),0)
        assert live.getpixel((11,12))[0]>208
        tap('P')
        frame('voyage_endless_pause')
        metrics('endless')
        return
    if mode in ('audio','marathon'):
        if mode=='marathon':
            tap('Q');tap('Q')
        tap('T');tap(32)
        started=time.perf_counter()
        moments=[1,10,33,51,69,85,104,115,122] if mode=='marathon' else [1,3,5,8]
        before=ps.cpu_times()
        for n in moments:
            time.sleep(max(.005,n+started-time.perf_counter()))
            assert child.poll()==None
            if n in (3,33,51,69,104,115,122):frame('battle_'+str(n))
            metrics(str(n)+'s')
        after=ps.cpu_times()
        print('CPU relative to a single core',round((after.user+after.system-before.user-before.system)/(time.perf_counter()-started)*100,2))
        if mode=='audio':
            tap('M');tap('P');frame('battle_audio_off');metrics('disabled')
        else:
            final=frame('battle_result').resize((480,270),0)
            assert final.getpixel((256,185))[0]>220 and final.getpixel((120,183))[0]<100
            tap(32)
            live=frame('battle_endless').resize((480,270),0)
            assert live.getpixel((11,12))[0]>208
            time.sleep(.25)
            tap('P');frame('battle_pause_endless')
        return
    tap('H')
    frame('battle_howto')
    tap(27);click(95,143);click(97,204)
    time.sleep(.24);frame('battle_missiles')
    tap(80);paused=frame('battle_pause')
    time.sleep(.25)
    assert frame('battle_still').tobytes()==paused.tobytes()
    click(163,185)
    # Wait for the draft border instead of assuming a fixed XP pickup time.
    # Both the random starting seed and the weapon change the first draft.
    for _ in range(32):
        time.sleep(.25)
        choice=frame('battle_pick')
        rgb=choice.resize((480,270),0)
        if any(all(min(rgb.getpixel((x+dx,111)))>166 for dx in (0,1,139,140))
               for x in (18,169,320)):
            break
    else:
        raise AssertionError('First draft did not appear')
    time.sleep(.22)
    assert choice.tobytes()==frame('battle_pick_still').tobytes()
    click(362,239)
    assert choice.tobytes()!=frame('battle_reroll').tobytes()
    click(231,133);hold('D',.33);click(372,110,.3)
    frame('battle_moving')
    tap(32);tap('T');hold('A',.7)
    metrics('running')
    for i in range(50):tap('R',.018)
    metrics('50 retries')
    tap(27);tap(27);tap(9);frame('battle_classic');tap(9);frame('battle_back')
    metrics('done')
try:
    if mode in ('battle','audio','marathon','expedition'):battle()
    elif mode=='stress':stress()
    elif mode=='pilot':pilot()
    elif mode=='atomic':atomic()
    elif mode=='profile':profile()
    else:verify()
finally:
    if hwnd and ui.IsWindow(hwnd) and proc.GetWindowThreadProcessId(hwnd)[1]==child.pid:
        ui.PostMessage(hwnd,key.WM_CLOSE,0,0)
    try:child.wait(timeout=3)
    except subprocess.TimeoutExpired:
        child.terminate()
        child.wait(timeout=2)
    print('Exit',child.returncode,flush=True)
    assert child.returncode==0
