//! f_wipe.c: mission begin melt/wipe screen special effect.

use crate::*;
use core::ffi::c_void;
use core::ptr::null_mut;

pub const wipe_ColorXForm: i32 = 0;
pub const wipe_Melt: i32 = 1;
pub const wipe_NUMWIPES: i32 = 2;

// SCREEN WIPE PACKAGE

/// when zero, stop the wipe
static mut go: boolean = false;

static mut wipe_scr_start: *mut u8 = null_mut();
static mut wipe_scr_end: *mut u8 = null_mut();
static mut wipe_scr: *mut u8 = null_mut();

pub unsafe fn wipe_shittyColMajorXform(array: *mut i16, width: i32, height: i32) {
    let dest = Z_Malloc(width * height * 2, PU_STATIC, null_mut()) as *mut i16;

    for y in 0..height {
        for x in 0..width {
            *dest.add((x * height + y) as usize) = *array.add((y * width + x) as usize);
        }
    }

    memcpy(array, dest, (width * height * 2) as usize);

    Z_Free(dest as *mut c_void);
}

pub unsafe fn wipe_initColorXForm(width: i32, height: i32, _ticks: i32) -> i32 {
    memcpy(wipe_scr, wipe_scr_start, (width * height) as usize);
    0
}

pub unsafe fn wipe_doColorXForm(width: i32, height: i32, ticks: i32) -> i32 {
    let mut changed = false;
    let mut w = wipe_scr;
    let mut e = wipe_scr_end;
    let wend = wipe_scr.add((width * height) as usize);

    while w != wend {
        if *w != *e {
            if *w > *e {
                let newval = *w as i32 - ticks;
                *w = if newval < *e as i32 { *e } else { newval as u8 };
                changed = true;
            } else if *w < *e {
                let newval = *w as i32 + ticks;
                *w = if newval > *e as i32 { *e } else { newval as u8 };
                changed = true;
            }
        }
        w = w.add(1);
        e = e.add(1);
    }

    (!changed) as i32
}

pub unsafe fn wipe_exitColorXForm(_width: i32, _height: i32, _ticks: i32) -> i32 {
    0
}

static mut wipe_y: *mut i32 = null_mut();

pub unsafe fn wipe_initMelt(width: i32, height: i32, _ticks: i32) -> i32 {
    // copy start screen to main screen
    memcpy(wipe_scr, wipe_scr_start, (width * height) as usize);

    // makes this wipe faster (in theory) to have stuff in column-major
    // format
    wipe_shittyColMajorXform(wipe_scr_start as *mut i16, width / 2, height);
    wipe_shittyColMajorXform(wipe_scr_end as *mut i16, width / 2, height);

    // setup initial column positions (y<0 => not ready to scroll yet)
    wipe_y = Z_Malloc(width * core::mem::size_of::<i32>() as i32, PU_STATIC, null_mut()) as *mut i32;
    let y = wipe_y;
    *y = -(M_Random() % 16);
    for i in 1..width as usize {
        let r = (M_Random() % 3) - 1;
        *y.add(i) = *y.add(i - 1) + r;
        if *y.add(i) > 0 {
            *y.add(i) = 0;
        } else if *y.add(i) == -16 {
            *y.add(i) = -15;
        }
    }
    0
}

pub unsafe fn wipe_doMelt(mut width: i32, height: i32, mut ticks: i32) -> i32 {
    let mut done = true;
    let y = wipe_y;

    width /= 2;

    while ticks > 0 {
        ticks -= 1;
        for i in 0..width {
            let yi = y.add(i as usize);
            if *yi < 0 {
                *yi += 1;
                done = false;
            } else if *yi < height {
                let mut dy = if *yi < 16 { *yi + 1 } else { 8 };
                if *yi + dy >= height {
                    dy = height - *yi;
                }
                let mut s = (wipe_scr_end as *mut i16).add((i * height + *yi) as usize);
                let d = (wipe_scr as *mut i16).add((*yi * width + i) as usize);
                let mut idx = 0usize;
                for _ in 0..dy {
                    *d.add(idx) = *s;
                    s = s.add(1);
                    idx += width as usize;
                }
                *yi += dy;
                let mut s = (wipe_scr_start as *mut i16).add((i * height) as usize);
                let d = (wipe_scr as *mut i16).add((*yi * width + i) as usize);
                idx = 0;
                for _ in 0..(height - *yi) {
                    *d.add(idx) = *s;
                    s = s.add(1);
                    idx += width as usize;
                }
                done = false;
            }
        }
    }
    done as i32
}

pub unsafe fn wipe_exitMelt(_width: i32, _height: i32, _ticks: i32) -> i32 {
    Z_Free(wipe_y as *mut c_void);
    0
}

pub unsafe fn wipe_StartScreen(_x: i32, _y: i32, _width: i32, _height: i32) -> i32 {
    wipe_scr_start = screens[2];
    I_ReadScreen(wipe_scr_start);
    0
}

pub unsafe fn wipe_EndScreen(x: i32, y: i32, width: i32, height: i32) -> i32 {
    wipe_scr_end = screens[3];
    I_ReadScreen(wipe_scr_end);
    V_DrawBlock(x, y, 0, width, height, wipe_scr_start); // restore start scr.
    0
}

type wipefn = unsafe fn(i32, i32, i32) -> i32;

static wipes: [wipefn; 6] = [
    wipe_initColorXForm,
    wipe_doColorXForm,
    wipe_exitColorXForm,
    wipe_initMelt,
    wipe_doMelt,
    wipe_exitMelt,
];

pub unsafe fn wipe_ScreenWipe(wipeno: i32, _x: i32, _y: i32, width: i32, height: i32, ticks: i32) -> boolean {
    // initial stuff
    if !go {
        go = true;
        wipe_scr = screens[0];
        (wipes[(wipeno * 3) as usize])(width, height, ticks);
    }

    // do a piece of wipe-in
    V_MarkRect(0, 0, width, height);
    let rc = (wipes[(wipeno * 3 + 1) as usize])(width, height, ticks);

    // final stuff
    if rc != 0 {
        go = false;
        (wipes[(wipeno * 3 + 2) as usize])(width, height, ticks);
    }

    !go
}
