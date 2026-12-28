//! A small waveOut queue. Resolve WinMM from the Windows system directory on
//! first use only. Audio hardware is optional; graphics never wait for a mixer.
use crate::sfx::{Mixer, FRAMES, RATE};
use core::{
    mem::{size_of, transmute},
    ptr::*,
};
type H = usize;
#[repr(C)]
struct Format {
    tag: u16,
    channels: u16,
    hz: u32,
    rate: u32,
    block: u16,
    bits: u16,
    extra: u16,
}
#[repr(C)]
struct Header {
    data: *mut i16,
    bytes: u32,
    used: u32,
    client: usize,
    flags: u32,
    loops: u32,
    next: usize,
    reserved: usize,
}
#[repr(C)]
struct Block {
    hdr: Header,
    samples: [i16; FRAMES],
}
const N: usize = 3;
const PREPARED: u32 = 2;
const PLAYING: u32 = 16;
const SIZE: u32 = size_of::<Header>() as u32;
type Open = unsafe extern "system" fn(*mut H, u32, *const Format, usize, usize, u32) -> u32;
type Submit = unsafe extern "system" fn(H, *mut Header, u32) -> u32;
type Control = unsafe extern "system" fn(H) -> u32;
struct Api {
    library: H,
    play: Submit,
    unprepare: Submit,
    reset: Control,
    close: Control,
}
unsafe extern "system" {
    fn LoadLibraryExW(path: *const u16, file: H, flags: u32) -> H;
    fn GetProcAddress(lib: H, name: *const u8) -> *const ();
    fn FreeLibrary(lib: H) -> i32;
}
static mut QUEUE: [Block; N] = unsafe { core::mem::zeroed() };
pub struct Output {
    api: Option<Api>,
    device: H,
    mixer: Mixer,
    cursor: usize,
    pending: u16,
    failed: bool,
}
impl Output {
    pub fn new() -> Self {
        Self {
            api: None,
            device: 0,
            mixer: Mixer::default(),
            cursor: 0,
            pending: 0,
            failed: false,
        }
    }
    unsafe fn open(&mut self) -> bool {
        if self.device != 0 {
            return true;
        }
        if self.failed {
            return false;
        }
        self.failed = true;
        let wide = [119u16, 105, 110, 109, 109, 46, 100, 108, 108, 0];
        let lib = LoadLibraryExW(wide.as_ptr(), 0, 0x800);
        if lib == 0 {
            return false;
        }
        macro_rules! import {
            ($sym:literal,$ty:ty) => {{
                let addr = GetProcAddress(lib, concat!($sym, "\0").as_ptr());
                if addr.is_null() {
                    FreeLibrary(lib);
                    return false;
                }
                transmute::<*const (), $ty>(addr)
            }};
        }
        let open = import!("waveOutOpen", Open);
        let prepare = import!("waveOutPrepareHeader", Submit);
        let api = Api {
            library: lib,
            play: import!("waveOutWrite", Submit),
            unprepare: import!("waveOutUnprepareHeader", Submit),
            reset: import!("waveOutReset", Control),
            close: import!("waveOutClose", Control),
        };
        let fmt = Format {
            tag: 1,
            channels: 1,
            hz: RATE,
            rate: RATE * 2,
            block: 2,
            bits: 16,
            extra: 0,
        };
        let mut device = 0;
        if open(&mut device, u32::MAX, &fmt, 0, 0, 0) != 0 {
            FreeLibrary(lib);
            return false;
        }
        self.api = Some(api);
        self.device = device;
        let entries = addr_of_mut!(QUEUE).cast::<Block>();
        for n in 0..N {
            let b = entries.add(n);
            (*b).hdr.data = addr_of_mut!((*b).samples).cast::<i16>();
            (*b).hdr.bytes = (FRAMES * 2) as u32;
            (*b).hdr.flags = 0;
            if prepare(device, addr_of_mut!((*b).hdr), SIZE) != 0 {
                self.close();
                self.failed = true;
                return false;
            }
        }
        self.failed = false;
        true
    }
    pub unsafe fn close(&mut self) {
        if let Some(api) = self.api.take() {
            (api.reset)(self.device);
            let entries = addr_of_mut!(QUEUE).cast::<Block>();
            for i in 0..N {
                let b = entries.add(i);
                if read_volatile(addr_of!((*b).hdr.flags)) & PREPARED != 0 {
                    (api.unprepare)(self.device, addr_of_mut!((*b).hdr), SIZE);
                }
            }
            (api.close)(self.device);
            FreeLibrary(api.library);
        }
        self.device = 0;
        self.failed = false;
        self.cursor = 0;
        self.pending = 0;
        self.mixer = Mixer::default();
    }
    pub fn busy(&self) -> bool {
        self.device != 0 && (self.pending != 0 || self.mixer.alive())
    }
    pub unsafe fn pump(&mut self, flags: u16, enabled: bool) -> bool {
        if !enabled {
            if self.api.is_some() || self.failed {
                self.close();
            }
            return true;
        }
        if flags != 0 && !self.open() {
            return false;
        }
        let Some(api) = &self.api else {
            return !self.failed;
        };
        self.pending |= flags;
        let entries = addr_of_mut!(QUEUE).cast::<Block>();
        for _ in 0..N {
            let b = entries.add(self.cursor);
            if read_volatile(addr_of!((*b).hdr.flags)) & PLAYING != 0 {
                break;
            }
            if self.pending != 0 {
                self.mixer.begin(self.pending);
                self.pending = 0;
            }
            if !self.mixer.alive() {
                break;
            }
            self.mixer.fill(&mut *addr_of_mut!((*b).samples));
            #[cfg(silent_probe)]
            (*b).samples.fill(0);
            if (api.play)(self.device, addr_of_mut!((*b).hdr), SIZE) != 0 {
                self.close();
                self.failed = true;
                return false;
            }
            self.cursor = (self.cursor + 1) % N;
        }
        true
    }
}
