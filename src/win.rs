//! Thin Windows host. No graphics engine, GUI toolkit, runtime allocator or file I/O.
use crate::{draw::*, flight::*, hud, ExitProcess, FLIGHT, SCREEN};
use core::{mem::size_of, ptr::*};
type Handle = usize;
#[repr(C)]
#[derive(Clone, Copy, Default)]
struct Rect {
    l: i32,
    t: i32,
    r: i32,
    b: i32,
}
#[repr(C)]
struct WndClass {
    style: u32,
    proc: unsafe extern "system" fn(Handle, u32, usize, isize) -> isize,
    extra: i32,
    more: i32,
    instance: Handle,
    icon: Handle,
    cursor: Handle,
    brush: Handle,
    menu: *const u16,
    name: *const u16,
}
#[repr(C)]
#[derive(Default)]
struct Message {
    hwnd: Handle,
    id: u32,
    w: usize,
    l: isize,
    time: u32,
    x: i32,
    y: i32,
    private: u32,
}
#[repr(C)]
#[derive(Default)]
struct Monitor {
    size: u32,
    bounds: Rect,
    work: Rect,
    flags: u32,
}
unsafe extern "system" {
    fn GetModuleHandleW(module: *const u16) -> Handle;
    fn SetProcessDPIAware() -> i32;
    fn RegisterClassW(c: *const WndClass) -> u16;
    fn CreateWindowExW(
        ex: u32,
        class: *const u16,
        name: *const u16,
        style: u32,
        x: i32,
        y: i32,
        w: i32,
        h: i32,
        parent: Handle,
        menu: Handle,
        module: Handle,
        param: *mut u8,
    ) -> Handle;
    fn DefWindowProcW(hwnd: Handle, id: u32, w: usize, l: isize) -> isize;
    fn PostQuitMessage(code: i32);
    fn ShowWindow(hwnd: Handle, how: i32) -> i32;
    fn LoadCursorW(h: Handle, name: *const u16) -> Handle;
    fn LoadIconW(h: Handle, name: *const u16) -> Handle;
    fn PeekMessageW(msg: *mut Message, hwnd: Handle, low: u32, high: u32, remove: u32) -> i32;
    fn DispatchMessageW(msg: *const Message) -> isize;
    fn ValidateRect(hwnd: Handle, r: *const Rect) -> i32;
    fn GetClientRect(hwnd: Handle, r: *mut Rect) -> i32;
    fn GetWindowRect(hwnd: Handle, r: *mut Rect) -> i32;
    fn GetSystemMetrics(which: i32) -> i32;
    fn SystemParametersInfoW(action: u32, sz: u32, p: *mut Rect, w: u32) -> i32;
    fn GetDC(hwnd: Handle) -> Handle;
    fn ReleaseDC(hwnd: Handle, dc: Handle) -> i32;
    fn SetStretchBltMode(dc: Handle, mode: i32) -> i32;
    fn GdiFlush() -> i32;
    fn StretchDIBits(
        dc: Handle,
        dx: i32,
        dy: i32,
        dw: i32,
        dh: i32,
        sx: i32,
        sy: i32,
        sw: i32,
        sh: i32,
        bits: *const u8,
        bmi: *const Bitmap,
        use_: u32,
        op: u32,
    ) -> i32;
    fn PatBlt(dc: Handle, x: i32, y: i32, w: i32, h: i32, rop: u32) -> i32;
    fn AdjustWindowRect(rect: *mut Rect, style: u32, menu: i32) -> i32;
    fn SetWindowLongPtrW(hwnd: Handle, idx: i32, value: isize) -> isize;
    fn SetWindowPos(hwnd: Handle, after: Handle, x: i32, y: i32, w: i32, h: i32, flags: u32)
        -> i32;
    fn MonitorFromWindow(hwnd: Handle, mode: u32) -> Handle;
    fn GetMonitorInfoW(mon: Handle, info: *mut Monitor) -> i32;
    fn IsZoomed(hwnd: Handle) -> i32;
    fn IsIconic(hwnd: Handle) -> i32;
    fn SetCapture(hwnd: Handle) -> Handle;
    fn ReleaseCapture() -> i32;
    fn QueryPerformanceCounter(ptr: *mut i64) -> i32;
    fn QueryPerformanceFrequency(ptr: *mut i64) -> i32;
    fn MsgWaitForMultipleObjectsEx(
        n: u32,
        list: *const Handle,
        timeout: u32,
        mask: u32,
        flags: u32,
    ) -> u32;
    fn CreateWaitableTimerExW(attr: *const u8, name: *const u16, flags: u32, access: u32)
        -> Handle;
    fn SetWaitableTimer(
        timer: Handle,
        due: *const i64,
        period: i32,
        proc: usize,
        arg: usize,
        resume: i32,
    ) -> i32;
    fn CloseHandle(h: Handle) -> i32;
}
const STYLE: u32 = 0x00cf0000;
const POPUP: u32 = 0x80000000;
const WM_PAINT: u32 = 0x000f;
const WM_QUIT: u32 = 0x0012;
const SIZE_MINIMIZED: usize = 1;
const WM_SIZE: u32 = 5;
const WM_KILLFOCUS: u32 = 8;
const WM_SETFOCUS: u32 = 7;
const WM_KEYDOWN: u32 = 0x100;
const WM_KEYUP: u32 = 0x101;
const WM_MOUSEMOVE: u32 = 0x200;
const WM_LBUTTONDOWN: u32 = 0x201;
const WM_LBUTTONUP: u32 = 0x202;
const WM_RBUTTONDOWN: u32 = 0x204;
const WM_RBUTTONUP: u32 = 0x205;
const WM_PRINTCLIENT: u32 = 0x318;
const CLASS: &[u16] = &[83, 107, 121, 82, 97, 108, 108, 121, 87, 110, 100, 0];
const TITLE: &[u16] = &[
    '逐' as u16,
    '风' as u16,
    32,
    32,
    47,
    32,
    32,
    83,
    75,
    89,
    32,
    82,
    65,
    76,
    76,
    89,
    0,
];
static mut DIRTY: bool = true;
static mut INTERRUPTED: bool = false;
static mut INACTIVE: bool = false;
static mut IS_CLOSED: bool = false;
static mut SNAPSHOT: Flight = unsafe { core::mem::zeroed() };
static mut READY: bool = false;
#[cfg(packet)]
static mut PACK: crate::packet::Packet = unsafe { core::mem::zeroed() };

unsafe extern "system" fn dispatch(h: Handle, id: u32, w: usize, l: isize) -> isize {
    match id {
        WM_PAINT => {
            ValidateRect(h, null());
            DIRTY = true;
            0
        }
        0x14 => 1, // WM_ERASEBKGND: every pixel is painted by present().
        WM_SIZE => {
            DIRTY = true;
            if w == SIZE_MINIMIZED {
                INTERRUPTED = true
            };
            0
        }
        WM_KILLFOCUS => {
            INACTIVE = true;
            INTERRUPTED = true;
            0
        }
        WM_SETFOCUS => {
            INACTIVE = false;
            DIRTY = true;
            0
        }
        0x231 => {
            INTERRUPTED = true;
            0
        } // interactive resizing
        0x232 => {
            DIRTY = true;
            0
        }
        0x317 | WM_PRINTCLIENT if READY => {
            paint(h, w);
            GdiFlush();
            0
        }
        2 => {
            IS_CLOSED = true;
            PostQuitMessage(0);
            0
        }
        _ => DefWindowProcW(h, id, w, l),
    }
}
fn bounds(w: i32, h: i32) -> (i32, i32, i32, i32) {
    let width = w.min(h * 16 / 9).max(1);
    let height = (width * 9 / 16).max(1);
    ((w - width) / 2, (h - height) / 2, width, height)
}
unsafe fn paint(h: Handle, dc: Handle) {
    let mut r = Rect::default();
    GetClientRect(h, &mut r);
    if r.r <= 0 || r.b <= 0 {
        return;
    }
    let (x, y, w, ht) = bounds(r.r, r.b);
    if x > 0 || x + w != r.r {
        PatBlt(dc, 0, 0, x, r.b, 0x42);
        PatBlt(dc, x + w, 0, r.r - w - x, r.b, 0x42);
    }
    if y > 0 || y + ht != r.b {
        PatBlt(dc, 0, 0, r.r, y, 0x42);
        PatBlt(dc, 0, y + ht, r.r, r.b - y - ht, 0x42);
    }
    SetStretchBltMode(dc, 3);
    READY = false;
    let s = &mut *addr_of_mut!(SCREEN);
    let f = &*addr_of!(SNAPSHOT);
    #[cfg(packet)]
    {
        let pack = &mut *addr_of_mut!(PACK);
        let n = pack.encode(s, f);
        if n != 0 {
            s.g.bmp.compression = 1;
            s.g.bmp.height = HEIGHT;
            s.g.bmp.bytes = n as u32;
            let data = pack.data[crate::packet::LIMIT - n..].as_ptr();
            let result = StretchDIBits(
                dc, x, y, w, ht, 0, 0, WIDTH, HEIGHT, data, &s.g.bmp, 0, 0x00cc0020,
            );
            s.g.bmp.compression = 0;
            s.g.bmp.height = -(ROWS as i32);
            s.g.bmp.bytes = 0;
            if result > 0 {
                READY = true;
                return;
            }
        }
    }
    for top in (0..H).step_by(ROWS) {
        s.render(f, top);
        let a = (top as i32 * ht + HEIGHT / 2) / HEIGHT;
        let b = ((top + ROWS) as i32 * ht + HEIGHT / 2) / HEIGHT;
        if a != b {
            StretchDIBits(
                dc,
                x,
                y + a,
                w,
                b - a,
                0,
                0,
                RW as i32,
                (ROWS * SS) as i32,
                s.g.px.as_ptr(),
                &s.g.bmp,
                0,
                0x00cc0020,
            );
        }
    }
    READY = true;
}
unsafe fn present(h: Handle) {
    let dc = GetDC(h);
    if dc != 0 {
        paint(h, dc);
        GdiFlush();
        ReleaseDC(h, dc);
    }
}
struct Window {
    h: Handle,
    full: bool,
    restore: Rect,
    zoom: bool,
}
impl Window {
    unsafe fn toggle(&mut self) {
        let h = self.h;
        if self.full {
            SetWindowLongPtrW(h, -16, (STYLE | 0x10000000) as isize);
            let r = self.restore;
            SetWindowPos(h, 0, r.l, r.t, r.r - r.l, r.b - r.t, 0x34);
            if self.zoom {
                ShowWindow(h, 3);
            }
            self.full = false;
        } else {
            let mut mi = Monitor {
                size: size_of::<Monitor>() as u32,
                ..Default::default()
            };
            if GetMonitorInfoW(MonitorFromWindow(h, 2), &mut mi) == 0 {
                return;
            }
            self.zoom = IsZoomed(h) != 0;
            if self.zoom {
                ShowWindow(h, 9);
            }
            GetWindowRect(h, &mut self.restore);
            SetWindowLongPtrW(h, -16, (POPUP | 0x10000000) as isize);
            let r = mi.bounds;
            SetWindowPos(h, 0, r.l, r.t, r.r - r.l, r.b - r.t, 0x34);
            self.full = true;
        }
        DIRTY = true;
    }
    unsafe fn create() -> Self {
        SetProcessDPIAware();
        let instance = GetModuleHandleW(null());
        let icon = LoadIconW(instance, 101usize as *const u16);
        let wc = WndClass {
            style: 3,
            proc: dispatch,
            extra: 0,
            more: 0,
            instance,
            icon,
            cursor: LoadCursorW(0, 32512usize as *const u16),
            brush: 0,
            menu: null(),
            name: CLASS.as_ptr(),
        };
        if RegisterClassW(&wc) == 0 {
            ExitProcess(2);
        }
        let mut desk = Rect::default();
        if SystemParametersInfoW(48, 0, &mut desk, 0) == 0 {
            desk.r = GetSystemMetrics(0);
            desk.b = GetSystemMetrics(1);
        }
        let (sw, sh) = (desk.r - desk.l, desk.b - desk.t);
        // A 3/2 stretch can pick different source rows as the window's
        // clip region changes. Use integral physical-pixel scaling at startup.
        // The user can still resize freely or fill the monitor with F11.
        let fit = ((sw - 58) / WIDTH).min((sh - 98) / HEIGHT);
        let zoom = if SS == 2 && fit >= 2 {
            (fit / 2).min(3) * 2
        } else {
            fit.clamp(1, 3)
        };
        let mut rect = Rect {
            l: 0,
            t: 0,
            r: WIDTH * zoom,
            b: HEIGHT * zoom,
        };
        AdjustWindowRect(&mut rect, STYLE, 0);
        let w = rect.r - rect.l;
        let ht = rect.b - rect.t;
        let h = CreateWindowExW(
            0,
            CLASS.as_ptr(),
            TITLE.as_ptr(),
            STYLE,
            desk.l + (sw - w) / 2,
            desk.t + (sh - ht) / 2,
            w,
            ht,
            0,
            0,
            instance,
            null_mut(),
        );
        if h == 0 {
            ExitProcess(3);
        }
        Self {
            h,
            full: false,
            restore: Rect::default(),
            zoom: false,
        }
    }
}
fn translate(vk: usize) -> u32 {
    use crate::{arsenal::*, battle::BOT};
    match vk {
        9 => SWAP,
        49 | 97 => ONE,
        50 | 98 => TWO,
        51 | 99 => THREE,
        70 => ROLL,
        86 => LEVEL,
        84 => BOT,
        67 => crate::battle::PARTNERS,
        71 => crate::evolution::BOOK,
        81 => crate::evolution::ROUTE,
        52..=54 => crate::evolution::TRACKS[vk - 49],
        100..=102 => crate::evolution::TRACKS[vk - 97],
        77 => SOUND,
        37 | 65 => LEFT,
        39 | 68 => RIGHT,
        38 | 87 => UP,
        40 | 83 => DOWN,
        32 => BOOST,
        13 => ACCEPT,
        27 => BACK,
        80 => PAUSE,
        82 => RETRY,
        72 | 112 => HELP,
        122 => hud::FULLSCREEN,
        _ => 0,
    }
}
unsafe fn input_event(win: &mut Window, f: &mut Flight, input: &mut Input, msg: &Message) -> bool {
    let id = msg.id;
    let mut k;
    match id {
        WM_KEYDOWN | WM_KEYUP => {
            let action = translate(msg.w);
            if action == 0 {
                return false;
            }
            if id == WM_KEYUP {
                input.held &= !action;
                return true;
            }
            if (msg.l as usize) & 0x40000000 != 0 {
                return true;
            }
            k = action;
            if f.mode == PLAY {
                input.held |= action;
            }
            if action == BACK && f.mode == MENU && win.full {
                k = hud::FULLSCREEN;
            }
        }
        WM_MOUSEMOVE | WM_LBUTTONDOWN | WM_LBUTTONUP | WM_RBUTTONDOWN | WM_RBUTTONUP => {
            let mut r = Rect::default();
            GetClientRect(win.h, &mut r);
            let (x, y, w, h) = bounds(r.r, r.b);
            input.mx = (msg.l as i16 as i32 - x) * WIDTH / w;
            input.my = ((msg.l >> 16) as i16 as i32 - y) * HEIGHT / h;
            let old = f.mouse_over;
            hud::cursor(f, input.mx, input.my);
            if f.mouse_over != old {
                DIRTY = true;
            }
            if id == WM_MOUSEMOVE {
                return true;
            }
            if id == WM_LBUTTONUP {
                input.pointer = false;
                ReleaseCapture();
                return true;
            }
            if id == WM_RBUTTONUP {
                input.held &= !BOOST;
                return true;
            }
            if id == WM_RBUTTONDOWN {
                if f.mode == PLAY {
                    input.held |= BOOST;
                    if !f.classic {
                        f.combat.activate();
                    }
                }
                return true;
            }
            k = hud::action_at(f, input.mx, input.my);
            if k == 0 && f.mode == PLAY {
                input.pointer = true;
                SetCapture(win.h);
            }
        }
        _ => return false,
    }
    if k == hud::FULLSCREEN {
        win.toggle();
    } else if k != 0 {
        let prior = f.mode;
        f.action(k);
        if prior != f.mode || k == RETRY {
            input.reset();
            ReleaseCapture();
            f.mouse_over = 0;
        }
        DIRTY = true;
    }
    true
}
unsafe fn now() -> i64 {
    let mut tick = 0;
    QueryPerformanceCounter(&mut tick);
    tick
}
unsafe fn wait(timer: Handle, seconds: f64) {
    if seconds <= 0. {
        return;
    }
    if seconds > 120. {
        MsgWaitForMultipleObjectsEx(0, null(), 0xffffffff, 0x04ff, 4);
    } else {
        let deadline = -((seconds * 10_000_000.) as i64).max(1);
        if timer != 0 && SetWaitableTimer(timer, &deadline, 0, 0, 0, 0) != 0 {
            MsgWaitForMultipleObjectsEx(1, &timer, 100, 0x04ff, 4);
        } else {
            MsgWaitForMultipleObjectsEx(0, null(), (seconds * 1000. + 0.75) as u32, 0x04ff, 4);
        }
    }
}
#[no_mangle]
pub unsafe extern "system" fn start() -> ! {
    let mut win = Window::create();
    let f = &mut *addr_of_mut!(FLIGHT);
    f.reset();
    f.sound = true;
    let mut audio = crate::sound::Output::new();
    let s = addr_of_mut!(SCREEN);
    (*s).init();
    SNAPSHOT = *f;
    READY = true;
    ShowWindow(win.h, 1);
    let mut hz = 0;
    QueryPerformanceFrequency(&mut hz);
    let timer = CreateWaitableTimerExW(null(), null(), 2, 0x00100002);
    let mut last = now();
    let mut next = last;
    let mut accumulator = 0.;
    let mut settling = 0u32;
    let mut keys = Input::default();
    let mut msg = Message::default();
    while !IS_CLOSED {
        let mut limit = 128;
        while limit > 0 && PeekMessageW(&mut msg, 0, 0, 0, 1) != 0 {
            limit -= 1;
            if msg.id == WM_QUIT {
                IS_CLOSED = true;
                break;
            }
            if !input_event(&mut win, f, &mut keys, &msg) {
                DispatchMessageW(&msg);
            }
        }
        if IS_CLOSED {
            break;
        }
        if INTERRUPTED {
            INTERRUPTED = false;
            keys.reset();
            ReleaseCapture();
            if f.mode == PLAY {
                f.action(PAUSE);
            }
            DIRTY = true;
            last = now();
            accumulator = 0.;
        }
        let minimized = IsIconic(win.h) != 0;
        let live = !minimized && (f.mode == PLAY || (f.mode == MENU && !INACTIVE));
        let audio_on = f.sound && !f.classic && !INACTIVE && !minimized;
        if !audio.pump(0, audio_on) {
            f.sound = false;
            DIRTY = true;
        }
        let mark = now();
        if minimized || (!live && !DIRTY && settling == 0) {
            wait(timer, if audio.busy() { 0.012 } else { 999. });
            last = now();
            next = last;
            continue;
        }
        if !DIRTY && mark < next {
            wait(timer, (next - mark) as f64 / hz as f64);
            continue;
        }
        // Flush the final frame across two desktop refreshes before the loop
        // blocks indefinitely. A covered window may miss its first repaint.
        if live || DIRTY {
            settling = 2;
        } else {
            settling = settling.saturating_sub(1);
        }
        DIRTY = false;
        let step = hz / if f.mode == PLAY { 60 } else { 30 };
        if mark - next > step || next > mark + step {
            next = mark;
        }
        if next <= mark {
            next += step
        }
        if live {
            accumulator += ((mark - last) as f64 / hz as f64).clamp(0., 0.08);
            while accumulator >= 1. / 120. {
                let prior = f.mode;
                f.tick(&keys);
                accumulator -= 1. / 120.;
                if prior != f.mode {
                    keys.reset();
                    ReleaseCapture();
                    f.mouse_over = 0;
                    accumulator = 0.;
                    break;
                }
            }
        } else {
            accumulator = 0.;
        }
        last = mark;
        let effects = core::mem::replace(&mut f.combat.sound_events, 0);
        if !audio.pump(effects, audio_on) {
            f.sound = false;
        }
        SNAPSHOT = *f;
        present(win.h);
    }
    audio.close();
    if timer != 0 {
        CloseHandle(timer);
    }
    ExitProcess(0)
}
