//! Minimal hand-written Win32 bindings shared by the rdoom workspace, so the
//! port needs no external crates.
#![allow(non_snake_case, non_camel_case_types, dead_code, clippy::upper_case_acronyms)]

use core::ffi::c_void;

pub type HANDLE = *mut c_void;
pub type HWND = HANDLE;
pub type HDC = HANDLE;
pub type BOOL = i32;
pub type WNDPROC = unsafe extern "system" fn(HWND, u32, usize, isize) -> isize;

pub const INVALID_HANDLE_VALUE: HANDLE = -1isize as HANDLE;

#[repr(C)]
#[derive(Clone, Copy, Default)]
pub struct POINT {
    pub x: i32,
    pub y: i32,
}

#[repr(C)]
#[derive(Clone, Copy, Default)]
pub struct RECT {
    pub left: i32,
    pub top: i32,
    pub right: i32,
    pub bottom: i32,
}

#[repr(C)]
pub struct MSG {
    pub hwnd: HWND,
    pub message: u32,
    pub wParam: usize,
    pub lParam: isize,
    pub time: u32,
    pub pt: POINT,
}

#[repr(C)]
pub struct WNDCLASSW {
    pub style: u32,
    pub lpfnWndProc: Option<WNDPROC>,
    pub cbClsExtra: i32,
    pub cbWndExtra: i32,
    pub hInstance: HANDLE,
    pub hIcon: HANDLE,
    pub hCursor: HANDLE,
    pub hbrBackground: HANDLE,
    pub lpszMenuName: *const u16,
    pub lpszClassName: *const u16,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BITMAPINFOHEADER {
    pub biSize: u32,
    pub biWidth: i32,
    pub biHeight: i32,
    pub biPlanes: u16,
    pub biBitCount: u16,
    pub biCompression: u32,
    pub biSizeImage: u32,
    pub biXPelsPerMeter: i32,
    pub biYPelsPerMeter: i32,
    pub biClrUsed: u32,
    pub biClrImportant: u32,
}

/// A BITMAPINFO with a full 256 entry palette (for 8-bit DIBs).
#[repr(C)]
#[derive(Clone, Copy)]
pub struct BITMAPINFO256 {
    pub bmiHeader: BITMAPINFOHEADER,
    /// RGBQUAD as 0x00RRGGBB
    pub bmiColors: [u32; 256],
}

#[repr(C)]
pub struct WAVEFORMATEX {
    pub wFormatTag: u16,
    pub nChannels: u16,
    pub nSamplesPerSec: u32,
    pub nAvgBytesPerSec: u32,
    pub nBlockAlign: u16,
    pub wBitsPerSample: u16,
    pub cbSize: u16,
}

#[repr(C)]
pub struct WAVEHDR {
    pub lpData: *mut u8,
    pub dwBufferLength: u32,
    pub dwBytesRecorded: u32,
    pub dwUser: usize,
    pub dwFlags: u32,
    pub dwLoops: u32,
    pub lpNext: *mut WAVEHDR,
    pub reserved: usize,
}

/// Serial port configuration (DCB). The bit field is kept as a raw u32.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct DCB {
    pub DCBlength: u32,
    pub BaudRate: u32,
    pub bitfield: u32,
    pub wReserved: u16,
    pub XonLim: u16,
    pub XoffLim: u16,
    pub ByteSize: u8,
    pub Parity: u8,
    pub StopBits: u8,
    pub XonChar: i8,
    pub XoffChar: i8,
    pub ErrorChar: i8,
    pub EofChar: i8,
    pub EvtChar: i8,
    pub wReserved1: u16,
}

#[repr(C)]
#[derive(Clone, Copy, Default)]
pub struct COMMTIMEOUTS {
    pub ReadIntervalTimeout: u32,
    pub ReadTotalTimeoutMultiplier: u32,
    pub ReadTotalTimeoutConstant: u32,
    pub WriteTotalTimeoutMultiplier: u32,
    pub WriteTotalTimeoutConstant: u32,
}

// Window messages
pub const WM_DESTROY: u32 = 0x0002;
pub const WM_SIZE: u32 = 0x0005;
pub const WM_ACTIVATE: u32 = 0x0006;
pub const WM_SETFOCUS: u32 = 0x0007;
pub const WM_KILLFOCUS: u32 = 0x0008;
pub const WM_PAINT: u32 = 0x000F;
pub const WM_CLOSE: u32 = 0x0010;
pub const WM_QUIT: u32 = 0x0012;
pub const WM_ERASEBKGND: u32 = 0x0014;
pub const WM_KEYDOWN: u32 = 0x0100;
pub const WM_KEYUP: u32 = 0x0101;
pub const WM_CHAR: u32 = 0x0102;
pub const WM_SYSKEYDOWN: u32 = 0x0104;
pub const WM_SYSKEYUP: u32 = 0x0105;
pub const WM_MOUSEMOVE: u32 = 0x0200;
pub const WM_LBUTTONDOWN: u32 = 0x0201;
pub const WM_LBUTTONUP: u32 = 0x0202;
pub const WM_RBUTTONDOWN: u32 = 0x0204;
pub const WM_RBUTTONUP: u32 = 0x0205;
pub const WM_MBUTTONDOWN: u32 = 0x0207;
pub const WM_MBUTTONUP: u32 = 0x0208;
pub const WM_MOUSEWHEEL: u32 = 0x020A;
pub const WM_SETCURSOR: u32 = 0x0020;
pub const WM_SYSCHAR: u32 = 0x0106;
pub const WS_POPUP: u32 = 0x8000_0000;
pub const GWL_STYLE: i32 = -16;
pub const SWP_NOZORDER: u32 = 0x0004;
pub const SWP_FRAMECHANGED: u32 = 0x0020;
pub const MONITOR_DEFAULTTONEAREST: u32 = 2;

#[repr(C)]
#[derive(Clone, Copy, Default)]
pub struct MONITORINFO {
    pub cbSize: u32,
    pub rcMonitor: RECT,
    pub rcWork: RECT,
    pub dwFlags: u32,
}

pub const PM_REMOVE: u32 = 1;
pub const CS_VREDRAW: u32 = 0x0001;
pub const CS_HREDRAW: u32 = 0x0002;
pub const CS_OWNDC: u32 = 0x0020;
pub const WS_OVERLAPPEDWINDOW: u32 = 0x00CF_0000;
pub const WS_VISIBLE: u32 = 0x1000_0000;
pub const CW_USEDEFAULT: i32 = 0x8000_0000u32 as i32;
pub const IDC_ARROW: usize = 32512;
pub const SRCCOPY: u32 = 0x00CC_0020;
pub const BLACKNESS: u32 = 0x0000_0042;
pub const BLACK_BRUSH: i32 = 4;
pub const COLORONCOLOR: i32 = 3;
pub const DIB_RGB_COLORS: u32 = 0;
pub const BI_RGB: u32 = 0;

pub const MK_LBUTTON: usize = 0x0001;
pub const MK_RBUTTON: usize = 0x0002;
pub const MK_MBUTTON: usize = 0x0010;

pub const MB_OK: u32 = 0;
pub const MB_ICONERROR: u32 = 0x10;

// Virtual keys
pub const VK_BACK: usize = 0x08;
pub const VK_TAB: usize = 0x09;
pub const VK_RETURN: usize = 0x0D;
pub const VK_SHIFT: usize = 0x10;
pub const VK_CONTROL: usize = 0x11;
pub const VK_MENU: usize = 0x12;
pub const VK_PAUSE: usize = 0x13;
pub const VK_ESCAPE: usize = 0x1B;
pub const VK_SPACE: usize = 0x20;
pub const VK_LEFT: usize = 0x25;
pub const VK_UP: usize = 0x26;
pub const VK_RIGHT: usize = 0x27;
pub const VK_DOWN: usize = 0x28;
pub const VK_DELETE: usize = 0x2E;
pub const VK_SUBTRACT: usize = 0x6D;
pub const VK_F1: usize = 0x70;
pub const VK_F12: usize = 0x7B;
pub const VK_OEM_1: usize = 0xBA; // ;:
pub const VK_OEM_PLUS: usize = 0xBB; // =+
pub const VK_OEM_COMMA: usize = 0xBC;
pub const VK_OEM_MINUS: usize = 0xBD;
pub const VK_OEM_PERIOD: usize = 0xBE;
pub const VK_OEM_2: usize = 0xBF; // /?
pub const VK_OEM_3: usize = 0xC0; // `~
pub const VK_OEM_4: usize = 0xDB; // [{
pub const VK_OEM_5: usize = 0xDC; // \|
pub const VK_OEM_6: usize = 0xDD; // ]}
pub const VK_OEM_7: usize = 0xDE; // '"

// waveOut
pub const WAVE_MAPPER: u32 = 0xFFFF_FFFF;
pub const MIDI_MAPPER: u32 = 0xFFFF_FFFF;
pub const WHDR_DONE: u32 = 0x0000_0001;
pub const WAVE_FORMAT_PCM: u16 = 1;

// files / serial
pub const GENERIC_READ: u32 = 0x8000_0000;
pub const GENERIC_WRITE: u32 = 0x4000_0000;
pub const OPEN_EXISTING: u32 = 3;
pub const NOPARITY: u8 = 0;
pub const ONESTOPBIT: u8 = 0;
pub const SETDTR: u32 = 5;
pub const CLRDTR: u32 = 6;
pub const PURGE_TXCLEAR: u32 = 0x0004;
pub const PURGE_RXCLEAR: u32 = 0x0008;
/// DCB bit field: fBinary | fDtrControl=ENABLE | fRtsControl=ENABLE
pub const DCB_BINARY_DTR_RTS: u32 = 0x0001 | (1 << 4) | (1 << 12);

#[link(name = "kernel32")]
extern "system" {
    pub fn EscapeCommFunction(h: HANDLE, func: u32) -> BOOL;
}

// Console keyboard polling from the C runtime (bioskey equivalent).
extern "C" {
    pub fn _kbhit() -> i32;
    pub fn _getch() -> i32;
}

/// Drain pending console keystrokes; true if ESC was pressed.
pub fn esc_pressed() -> bool {
    let mut esc = false;
    unsafe {
        while _kbhit() != 0 {
            if _getch() & 0xff == 27 {
                esc = true;
            }
        }
    }
    esc
}

#[link(name = "kernel32")]
extern "system" {
    pub fn GetModuleHandleW(name: *const u16) -> HANDLE;
    pub fn Sleep(ms: u32);
    pub fn CreateFileW(
        name: *const u16,
        access: u32,
        share: u32,
        security: *mut c_void,
        disposition: u32,
        flags: u32,
        template: HANDLE,
    ) -> HANDLE;
    pub fn ReadFile(h: HANDLE, buf: *mut c_void, n: u32, read: *mut u32, ov: *mut c_void) -> BOOL;
    pub fn WriteFile(h: HANDLE, buf: *const c_void, n: u32, written: *mut u32, ov: *mut c_void) -> BOOL;
    pub fn CloseHandle(h: HANDLE) -> BOOL;
    pub fn GetCommState(h: HANDLE, dcb: *mut DCB) -> BOOL;
    pub fn SetCommState(h: HANDLE, dcb: *const DCB) -> BOOL;
    pub fn SetCommTimeouts(h: HANDLE, t: *const COMMTIMEOUTS) -> BOOL;
    pub fn PurgeComm(h: HANDLE, flags: u32) -> BOOL;
    pub fn GetLastError() -> u32;
}

#[link(name = "user32")]
extern "system" {
    pub fn RegisterClassW(wc: *const WNDCLASSW) -> u16;
    pub fn CreateWindowExW(
        ex_style: u32,
        class: *const u16,
        title: *const u16,
        style: u32,
        x: i32,
        y: i32,
        w: i32,
        h: i32,
        parent: HWND,
        menu: HANDLE,
        inst: HANDLE,
        param: *mut c_void,
    ) -> HWND;
    pub fn DestroyWindow(hwnd: HWND) -> BOOL;
    pub fn DefWindowProcW(hwnd: HWND, msg: u32, wp: usize, lp: isize) -> isize;
    pub fn PeekMessageW(msg: *mut MSG, hwnd: HWND, min: u32, max: u32, remove: u32) -> BOOL;
    pub fn TranslateMessage(msg: *const MSG) -> BOOL;
    pub fn DispatchMessageW(msg: *const MSG) -> isize;
    pub fn PostQuitMessage(code: i32);
    pub fn GetDC(hwnd: HWND) -> HDC;
    pub fn ValidateRect(hwnd: HWND, rc: *const RECT) -> BOOL;
    pub fn LoadCursorW(inst: HANDLE, name: *const u16) -> HANDLE;
    pub fn AdjustWindowRect(rc: *mut RECT, style: u32, menu: BOOL) -> BOOL;
    pub fn GetClientRect(hwnd: HWND, rc: *mut RECT) -> BOOL;
    pub fn GetCursorPos(p: *mut POINT) -> BOOL;
    pub fn SetCursorPos(x: i32, y: i32) -> BOOL;
    pub fn ClientToScreen(hwnd: HWND, p: *mut POINT) -> BOOL;
    pub fn ShowCursor(show: BOOL) -> i32;
    pub fn GetForegroundWindow() -> HWND;
    pub fn LoadIconW(inst: HANDLE, name: *const u16) -> HANDLE;
    pub fn SetCursor(c: HANDLE) -> HANDLE;
    pub fn GetWindowRect(hwnd: HWND, rc: *mut RECT) -> BOOL;
    pub fn SetWindowLongPtrW(hwnd: HWND, index: i32, v: isize) -> isize;
    pub fn SetWindowPos(hwnd: HWND, after: HWND, x: i32, y: i32, w: i32, h: i32, flags: u32) -> BOOL;
    pub fn MonitorFromWindow(hwnd: HWND, flags: u32) -> HANDLE;
    pub fn GetMonitorInfoW(m: HANDLE, mi: *mut MONITORINFO) -> BOOL;
    pub fn ClipCursor(rc: *const RECT) -> BOOL;
    pub fn SetCapture(hwnd: HWND) -> HWND;
    pub fn ReleaseCapture() -> BOOL;
    pub fn MessageBoxW(hwnd: HWND, text: *const u16, caption: *const u16, ty: u32) -> i32;
    pub fn MapVirtualKeyW(code: u32, map_type: u32) -> u32;
}

#[link(name = "gdi32")]
extern "system" {
    pub fn StretchDIBits(
        hdc: HDC,
        xd: i32,
        yd: i32,
        wd: i32,
        hd: i32,
        xs: i32,
        ys: i32,
        ws: i32,
        hs: i32,
        bits: *const c_void,
        bmi: *const c_void,
        usage: u32,
        rop: u32,
    ) -> i32;
    pub fn SetStretchBltMode(hdc: HDC, mode: i32) -> i32;
    pub fn GetStockObject(i: i32) -> HANDLE;
    pub fn PatBlt(hdc: HDC, x: i32, y: i32, w: i32, h: i32, rop: u32) -> BOOL;
}

#[link(name = "winmm")]
extern "system" {
    pub fn waveOutOpen(hwo: *mut HANDLE, dev: u32, fmt: *const WAVEFORMATEX, cb: usize, inst: usize, flags: u32) -> u32;
    pub fn waveOutPrepareHeader(hwo: HANDLE, hdr: *mut WAVEHDR, size: u32) -> u32;
    pub fn waveOutUnprepareHeader(hwo: HANDLE, hdr: *mut WAVEHDR, size: u32) -> u32;
    pub fn waveOutWrite(hwo: HANDLE, hdr: *mut WAVEHDR, size: u32) -> u32;
    pub fn waveOutReset(hwo: HANDLE) -> u32;
    pub fn waveOutClose(hwo: HANDLE) -> u32;
    pub fn midiOutOpen(h: *mut HANDLE, dev: u32, callback: usize, inst: usize, flags: u32) -> u32;
    pub fn midiOutShortMsg(h: HANDLE, msg: u32) -> u32;
    pub fn midiOutReset(h: HANDLE) -> u32;
    pub fn midiOutClose(h: HANDLE) -> u32;
    pub fn timeBeginPeriod(ms: u32) -> u32;
    pub fn timeEndPeriod(ms: u32) -> u32;
}

/// NUL-terminated UTF-16 for Win32 "W" APIs.
pub fn wide(s: &str) -> Vec<u16> {
    s.encode_utf16().chain(Some(0)).collect()
}

/// A simple multi-buffered waveOut stream of 16-bit PCM. Call `free_buffer`
/// to get a buffer the device has finished with, fill it, then `submit`.
pub struct WaveOut {
    hwo: HANDLE,
    hdrs: Vec<Box<WAVEHDR>>,
    bufs: Vec<Vec<i16>>,
    next: usize,
    pub samples_per_buffer: usize,
    pub channels: usize,
}

impl WaveOut {
    /// Opens the default device. Returns None if no audio device exists.
    pub fn open(rate: u32, channels: u16, nbuf: usize, frames_per_buffer: usize) -> Option<WaveOut> {
        let fmt = WAVEFORMATEX {
            wFormatTag: WAVE_FORMAT_PCM,
            nChannels: channels,
            nSamplesPerSec: rate,
            nAvgBytesPerSec: rate * 2 * channels as u32,
            nBlockAlign: 2 * channels,
            wBitsPerSample: 16,
            cbSize: 0,
        };
        let mut hwo: HANDLE = core::ptr::null_mut();
        unsafe {
            if waveOutOpen(&mut hwo, WAVE_MAPPER, &fmt, 0, 0, 0) != 0 {
                return None;
            }
        }
        let n = frames_per_buffer * channels as usize;
        let mut w = WaveOut {
            hwo,
            hdrs: (0..nbuf).map(|_| Box::new(unsafe { core::mem::zeroed::<WAVEHDR>() })).collect(),
            bufs: (0..nbuf).map(|_| vec![0i16; n]).collect(),
            next: 0,
            samples_per_buffer: frames_per_buffer,
            channels: channels as usize,
        };
        unsafe {
            for i in 0..nbuf {
                let data = w.bufs[i].as_mut_ptr() as *mut u8;
                let h: *mut WAVEHDR = &mut *w.hdrs[i];
                (*h).lpData = data;
                (*h).dwBufferLength = (n * 2) as u32;
                waveOutPrepareHeader(w.hwo, h, core::mem::size_of::<WAVEHDR>() as u32);
                // mark as done so it is handed out first
                (*h).dwFlags |= WHDR_DONE;
            }
        }
        Some(w)
    }

    /// The next buffer the device has finished playing, if any.
    pub fn free_buffer(&mut self) -> Option<&mut [i16]> {
        let flags = unsafe { core::ptr::read_volatile(&self.hdrs[self.next].dwFlags as *const u32) };
        if flags & WHDR_DONE == 0 {
            return None;
        }
        Some(&mut self.bufs[self.next][..])
    }

    /// Queue the buffer last returned by `free_buffer`.
    pub fn submit(&mut self) {
        unsafe {
            let h: *mut WAVEHDR = &mut *self.hdrs[self.next];
            (*h).dwFlags &= !WHDR_DONE;
            waveOutWrite(self.hwo, h, core::mem::size_of::<WAVEHDR>() as u32);
        }
        self.next = (self.next + 1) % self.hdrs.len();
    }
}

impl Drop for WaveOut {
    fn drop(&mut self) {
        unsafe {
            waveOutReset(self.hwo);
            for h in self.hdrs.iter_mut() {
                waveOutUnprepareHeader(self.hwo, &mut **h, core::mem::size_of::<WAVEHDR>() as u32);
            }
            waveOutClose(self.hwo);
        }
    }
}
