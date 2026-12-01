//! i_video.c: DOOM graphics stuff. The original drove an X11 window with
//! MIT-SHM; this is the equivalent Win32 implementation: an 8-bit DIB with
//! a 256-colour palette blitted (scaled) with StretchDIBits.

use crate::*;
use core::ptr::null_mut;
use w32::*;

static mut hwnd: HWND = null_mut();
static mut hdc: HDC = null_mut();

static mut bmi: BITMAPINFO256 = BITMAPINFO256 {
    bmiHeader: BITMAPINFOHEADER {
        biSize: core::mem::size_of::<BITMAPINFOHEADER>() as u32,
        biWidth: SCREENWIDTH,
        biHeight: -SCREENHEIGHT, // top-down
        biPlanes: 1,
        biBitCount: 8,
        biCompression: BI_RGB,
        biSizeImage: 0,
        biXPelsPerMeter: 0,
        biYPelsPerMeter: 0,
        biClrUsed: 256,
        biClrImportant: 256,
    },
    bmiColors: [0; 256],
};

/// Window scale on startup (-1 .. -4). The X11 version defaulted to 1;
/// on modern displays 2 is the sensible default. The window can be resized.
static mut multiply: i32 = 2;

pub static mut grabMouse: boolean = false;
/// Full screen setting (rdoom addition), 0 = window, 1 = full screen
pub static mut fullScreen: i32 = 0;
static mut is_fullscreen: bool = false;
static mut windowed_rect: RECT = RECT { left: 0, top: 0, right: 0, bottom: 0 };
static mut mouse_captured: bool = false;
static mut has_focus: bool = true;
static mut mousebuttons_state: i32 = 0;
static mut quit_requested: bool = false;

/// Translate a Windows virtual key to a DOOM key code (see xlatekey()).
fn xlatekey(vk: usize, lparam: isize) -> i32 {
    let extended = (lparam >> 24) & 1 != 0;
    match vk {
        VK_LEFT => KEY_LEFTARROW,
        VK_RIGHT => KEY_RIGHTARROW,
        VK_DOWN => KEY_DOWNARROW,
        VK_UP => KEY_UPARROW,
        VK_ESCAPE => KEY_ESCAPE,
        VK_RETURN => KEY_ENTER,
        VK_TAB => KEY_TAB,
        0x70 => KEY_F1,
        0x71 => KEY_F2,
        0x72 => KEY_F3,
        0x73 => KEY_F4,
        0x74 => KEY_F5,
        0x75 => KEY_F6,
        0x76 => KEY_F7,
        0x77 => KEY_F8,
        0x78 => KEY_F9,
        0x79 => KEY_F10,
        0x7A => KEY_F11,
        0x7B => KEY_F12,
        VK_BACK | VK_DELETE => KEY_BACKSPACE,
        VK_PAUSE => KEY_PAUSE,
        VK_OEM_PLUS => KEY_EQUALS,
        VK_SUBTRACT | VK_OEM_MINUS => KEY_MINUS,
        VK_SHIFT | 0xA0 | 0xA1 => KEY_RSHIFT,
        VK_CONTROL | 0xA2 | 0xA3 => KEY_RCTRL,
        VK_MENU | 0xA4 | 0xA5 => KEY_RALT,
        VK_SPACE => b' ' as i32,
        VK_OEM_COMMA => b',' as i32,
        VK_OEM_PERIOD => b'.' as i32,
        VK_OEM_1 => b';' as i32,
        VK_OEM_2 => b'/' as i32,
        VK_OEM_3 => b'`' as i32,
        VK_OEM_4 => b'[' as i32,
        VK_OEM_5 => b'\\' as i32,
        VK_OEM_6 => b']' as i32,
        VK_OEM_7 => b'\'' as i32,
        // digits and letters map straight to lower-case ASCII
        0x30..=0x39 => vk as i32,
        0x41..=0x5A => vk as i32 - b'A' as i32 + b'a' as i32,
        _ => {
            let _ = extended;
            0
        }
    }
}

unsafe fn post(type_: evtype_t, data1: i32, data2: i32, data3: i32) {
    let ev = event_t { type_, data1, data2, data3 };
    D_PostEvent(&ev);
}

unsafe fn center_cursor() {
    let mut rc = RECT::default();
    GetClientRect(hwnd, &mut rc);
    let mut p = POINT { x: rc.right / 2, y: rc.bottom / 2 };
    ClientToScreen(hwnd, &mut p);
    SetCursorPos(p.x, p.y);
}

unsafe fn capture_mouse(on: bool) {
    if on == mouse_captured {
        return;
    }
    mouse_captured = on;
    if on {
        ShowCursor(0);
        SetCapture(hwnd);
        let mut rc = RECT::default();
        GetClientRect(hwnd, &mut rc);
        let mut tl = POINT { x: rc.left, y: rc.top };
        let mut br = POINT { x: rc.right, y: rc.bottom };
        ClientToScreen(hwnd, &mut tl);
        ClientToScreen(hwnd, &mut br);
        let clip = RECT { left: tl.x, top: tl.y, right: br.x, bottom: br.y };
        ClipCursor(&clip);
        center_cursor();
    } else {
        ClipCursor(core::ptr::null());
        ReleaseCapture();
        ShowCursor(1);
    }
}

/// Make the window match the fullScreen setting (borderless, on whichever
/// monitor the window is on).
pub unsafe fn I_UpdateFullscreen() {
    let want = fullScreen & 1 != 0;
    if hwnd.is_null() || want == is_fullscreen {
        return;
    }
    capture_mouse(false); // the clip rectangle changes; recaptured next tic
    is_fullscreen = want;
    let (style, rc) = if want {
        GetWindowRect(hwnd, &raw mut windowed_rect);
        let mut mi = MONITORINFO { cbSize: core::mem::size_of::<MONITORINFO>() as u32, ..Default::default() };
        GetMonitorInfoW(MonitorFromWindow(hwnd, MONITOR_DEFAULTTONEAREST), &mut mi);
        (WS_POPUP | WS_VISIBLE, mi.rcMonitor)
    } else {
        (WS_OVERLAPPEDWINDOW | WS_VISIBLE, windowed_rect)
    };
    SetWindowLongPtrW(hwnd, GWL_STYLE, style as isize);
    SetWindowPos(
        hwnd,
        null_mut(),
        rc.left,
        rc.top,
        rc.right - rc.left,
        rc.bottom - rc.top,
        SWP_NOZORDER | SWP_FRAMECHANGED,
    );
}

/// Hold the mouse while it is being used to play, and let go of it in menus,
/// demos, pause and other programs.
unsafe fn update_mouse_capture() {
    let playing = gamestate == GS_LEVEL && usergame && !demoplayback && !menuactive && !paused;
    let want = grabMouse || (modernControls & 1 != 0 && playing);
    capture_mouse(want && has_focus && GetForegroundWindow() == hwnd);
}

unsafe extern "system" fn wndproc(h: HWND, msg: u32, wp: usize, lp: isize) -> isize {
    match msg {
        WM_CLOSE => {
            quit_requested = true;
            return 0;
        }
        WM_DESTROY => {
            return 0;
        }
        WM_KEYDOWN | WM_SYSKEYDOWN => {
            // ignore auto-repeat
            if (lp >> 30) & 1 == 0 {
                if msg == WM_SYSKEYDOWN && wp == VK_RETURN {
                    // Alt+Enter
                    fullScreen = 1 - (fullScreen & 1);
                    I_UpdateFullscreen();
                    return 0;
                }
                if msg == WM_SYSKEYDOWN && wp == 0x73 {
                    quit_requested = true; // Alt+F4
                    return 0;
                }
                let k = xlatekey(wp, lp);
                if k != 0 {
                    post(ev_keydown, k, 0, 0);
                }
            }
            return 0;
        }
        WM_KEYUP | WM_SYSKEYUP => {
            let k = xlatekey(wp, lp);
            if k != 0 {
                post(ev_keyup, k, 0, 0);
            }
            return 0;
        }
        WM_LBUTTONDOWN | WM_LBUTTONUP | WM_RBUTTONDOWN | WM_RBUTTONUP | WM_MBUTTONDOWN | WM_MBUTTONUP => {
            let b = ((wp & MK_LBUTTON != 0) as i32) | (if wp & MK_RBUTTON != 0 { 2 } else { 0 })
                | (if wp & MK_MBUTTON != 0 { 4 } else { 0 });
            mousebuttons_state = b;
            post(ev_mouse, b, 0, 0);
            return 0;
        }
        WM_ACTIVATE => {
            has_focus = (wp & 0xffff) != 0;
            if !has_focus {
                capture_mouse(false);
            }
            return 0;
        }
        WM_KILLFOCUS => {
            has_focus = false;
            capture_mouse(false);
            G_ReleaseInput(); // their key-up events go to another program
            mousebuttons_state = 0;
            return 0;
        }
        WM_MOUSEWHEEL => {
            let notch = (wp >> 16) as u16 as i16;
            if mouse_captured && notch != 0 {
                G_CycleWeapon(if notch > 0 { 1 } else { -1 });
            }
            return 0;
        }
        WM_SYSCHAR => return 0, // no beep for Alt+key
        WM_SETCURSOR => {
            if is_fullscreen && lp & 0xffff == 1 {
                SetCursor(null_mut());
                return 1;
            }
        }
        WM_ERASEBKGND => return 1,
        WM_PAINT => {
            blit();
            ValidateRect(h, core::ptr::null());
            return 0;
        }
        _ => {}
    }
    DefWindowProcW(h, msg, wp, lp)
}

pub unsafe fn I_ShutdownGraphics() {
    if hwnd.is_null() {
        return;
    }
    capture_mouse(false);
    DestroyWindow(hwnd);
    hwnd = null_mut();
}

/// Called by D_DoomLoop, called before processing each tic in a frame.
pub unsafe fn I_StartFrame() {
    // er?
}

unsafe fn read_mouse() {
    if !mouse_captured {
        return;
    }
    let mut rc = RECT::default();
    GetClientRect(hwnd, &mut rc);
    let mut center = POINT { x: rc.right / 2, y: rc.bottom / 2 };
    ClientToScreen(hwnd, &mut center);
    let mut p = POINT::default();
    GetCursorPos(&mut p);
    let dx = p.x - center.x;
    let dy = p.y - center.y;
    if dx != 0 || dy != 0 {
        // same scaling as the X11 code: (delta) << 2, y inverted
        post(ev_mouse, mousebuttons_state, dx << 2, (-dy) << 2);
        SetCursorPos(center.x, center.y);
    }
}

/// Called by D_DoomLoop, called before processing any tics in a frame
/// (just after displaying a frame). Time consuming syncronous operations
/// are performed here (joystick reading). Can call D_PostEvent.
pub unsafe fn I_StartTic() {
    if hwnd.is_null() {
        return;
    }
    let mut msg: MSG = core::mem::zeroed();
    while PeekMessageW(&mut msg, null_mut(), 0, 0, PM_REMOVE) != 0 {
        TranslateMessage(&msg);
        DispatchMessageW(&msg);
    }
    if quit_requested {
        quit_requested = false;
        // Closing the window behaves like confirming quit.
        I_Quit();
    }
    update_mouse_capture();
    read_mouse();
}

pub unsafe fn I_UpdateNoBlit() {
    // what is this?
}

unsafe fn blit() {
    if hwnd.is_null() || screens[0].is_null() {
        return;
    }
    let mut rc = RECT::default();
    GetClientRect(hwnd, &mut rc);
    let (cw, ch) = (rc.right - rc.left, rc.bottom - rc.top);
    if cw <= 0 || ch <= 0 {
        I_Sleep(10); // minimised: nothing to draw, don't spin
        return;
    }
    // keep 4:3 (320x200 stretched to 320x240 like a CRT) with letterbox
    let mut w = cw;
    let mut h = cw * 3 / 4;
    if h > ch {
        h = ch;
        w = ch * 4 / 3;
    }
    let x = (cw - w) / 2;
    let y = (ch - h) / 2;
    if x > 0 {
        PatBlt(hdc, 0, 0, x, ch, BLACKNESS);
        PatBlt(hdc, x + w, 0, cw - x - w, ch, BLACKNESS);
    }
    if y > 0 {
        PatBlt(hdc, 0, 0, cw, y, BLACKNESS);
        PatBlt(hdc, 0, y + h, cw, ch - y - h, BLACKNESS);
    }
    StretchDIBits(
        hdc,
        x,
        y,
        w,
        h,
        0,
        0,
        SCREENWIDTH,
        SCREENHEIGHT,
        screens[0] as *const _,
        (&raw const bmi) as *const _,
        DIB_RGB_COLORS,
        SRCCOPY,
    );
}

static mut lasttic: i32 = 0;

pub unsafe fn I_FinishUpdate() {
    // draws little dots on the bottom of the screen
    if devparm {
        let i = I_GetTime();
        let mut tics = i - lasttic;
        lasttic = i;
        if tics > 20 {
            tics = 20;
        }
        let row = screens[0].add(((SCREENHEIGHT - 1) * SCREENWIDTH) as usize);
        let mut i = 0;
        while i < tics * 2 {
            *row.add(i as usize) = 0xff;
            i += 2;
        }
        while i < 20 * 2 {
            *row.add(i as usize) = 0x0;
            i += 2;
        }
    }

    draw_fps_and_blit();
}

const FPSBOX_W: usize = 80;
const FPSBOX_H: usize = 10;

/// Blit the frame with the FPS counter (Options menu) in the top right
/// corner. The pixels under it are put back afterwards, so it never leaves
/// marks in areas the game does not redraw every frame.
unsafe fn draw_fps_and_blit() {
    static mut window_start: Option<std::time::Instant> = None;
    static mut frames: u32 = 0;
    static mut fps: u32 = 0;

    // average over half a second
    frames += 1;
    let now = std::time::Instant::now();
    let start = *window_start.get_or_insert(now);
    let secs = now.duration_since(start).as_secs_f64();
    if secs >= 0.5 {
        fps = (frames as f64 / secs).round() as u32;
        frames = 0;
        window_start = Some(now);
    }

    if showFPS & 1 == 0 || hu_font[0].is_null() {
        blit();
        return;
    }

    let mut saved = [0u8; FPSBOX_W * FPSBOX_H];
    let box_ = screens[0].add(SCREENWIDTH as usize - FPSBOX_W);
    for y in 0..FPSBOX_H {
        core::ptr::copy_nonoverlapping(box_.add(y * SCREENWIDTH as usize), saved.as_mut_ptr().add(y * FPSBOX_W), FPSBOX_W);
    }

    let mut text = [0u8; 16];
    let s = format!("FPS {}", fps.min(9999));
    text[..s.len()].copy_from_slice(s.as_bytes());
    let x = SCREENWIDTH - 2 - M_StringWidth(text.as_ptr());
    M_WriteText(x, 1, text.as_ptr());

    blit();

    for y in 0..FPSBOX_H {
        core::ptr::copy_nonoverlapping(saved.as_ptr().add(y * FPSBOX_W), box_.add(y * SCREENWIDTH as usize), FPSBOX_W);
    }
}

pub unsafe fn I_ReadScreen(scr: *mut u8) {
    memcpy(scr, screens[0], (SCREENWIDTH * SCREENHEIGHT) as usize);
}

/// Palette stuff: takes full 8 bit values, applies the gamma table.
pub unsafe fn I_SetPalette(mut palette: *mut u8) {
    let gt = &gammatable[usegamma as usize];
    for i in 0..256 {
        let r = gt[*palette as usize] as u32;
        let g = gt[*palette.add(1) as usize] as u32;
        let b = gt[*palette.add(2) as usize] as u32;
        palette = palette.add(3);
        bmi.bmiColors[i] = (r << 16) | (g << 8) | b;
    }
}

pub unsafe fn I_InitGraphics() {
    static mut firsttime: bool = true;
    if !firsttime {
        return;
    }
    firsttime = false;

    if M_CheckParm(c!("-1")) != 0 {
        multiply = 1;
    }
    if M_CheckParm(c!("-2")) != 0 {
        multiply = 2;
    }
    if M_CheckParm(c!("-3")) != 0 {
        multiply = 3;
    }
    if M_CheckParm(c!("-4")) != 0 {
        multiply = 4;
    }

    // check if the user wants to grab the mouse (quite unnice)
    grabMouse = M_CheckParm(c!("-grabmouse")) != 0;

    let inst = GetModuleHandleW(core::ptr::null());
    let class = wide("rdoom");
    let wc = WNDCLASSW {
        style: CS_HREDRAW | CS_VREDRAW | CS_OWNDC,
        lpfnWndProc: Some(wndproc),
        cbClsExtra: 0,
        cbWndExtra: 0,
        hInstance: inst,
        hIcon: LoadIconW(inst, 1 as *const u16), // from build.rs
        hCursor: LoadCursorW(null_mut(), IDC_ARROW as *const u16),
        hbrBackground: GetStockObject(BLACK_BRUSH),
        lpszMenuName: core::ptr::null(),
        lpszClassName: class.as_ptr(),
    };
    RegisterClassW(&wc);

    // 4:3 aspect window like the original monitor
    let mut rc = RECT { left: 0, top: 0, right: SCREENWIDTH * multiply, bottom: SCREENHEIGHT * multiply * 6 / 5 };
    AdjustWindowRect(&mut rc, WS_OVERLAPPEDWINDOW, 0);

    let title_w = wide(title.trim());
    hwnd = CreateWindowExW(
        0,
        class.as_ptr(),
        title_w.as_ptr(),
        WS_OVERLAPPEDWINDOW | WS_VISIBLE,
        CW_USEDEFAULT,
        CW_USEDEFAULT,
        rc.right - rc.left,
        rc.bottom - rc.top,
        null_mut(),
        null_mut(),
        inst,
        null_mut(),
    );
    if hwnd.is_null() {
        I_Error!("Error creating window");
    }
    hdc = GetDC(hwnd);
    SetStretchBltMode(hdc, COLORONCOLOR);

    if M_CheckParm(c!("-fullscreen")) != 0 {
        fullScreen = 1;
    }
    if M_CheckParm(c!("-window")) != 0 {
        fullScreen = 0;
    }
    I_UpdateFullscreen();
}
