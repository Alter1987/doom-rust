//! v_video.c: gamma correction LUT stuff. Functions to draw patches (by
//! post) directly to screen. Functions to blit a block to the screen.

use crate::*;
use core::ptr::null_mut;

pub const CENTERY: i32 = SCREENHEIGHT / 2;

/// Each screen is [SCREENWIDTH*SCREENHEIGHT];
pub static mut screens: [*mut u8; 5] = [null_mut(); 5];

pub static mut dirtybox: [i32; 4] = [0; 4];

pub static mut usegamma: i32 = 0;

pub unsafe fn V_MarkRect(x: i32, y: i32, width: i32, height: i32) {
    let b = (&raw mut dirtybox) as *mut fixed_t;
    M_AddToBox(b, x, y);
    M_AddToBox(b, x + width - 1, y + height - 1);
}

pub unsafe fn V_CopyRect(
    srcx: i32,
    srcy: i32,
    srcscrn: i32,
    width: i32,
    mut height: i32,
    destx: i32,
    desty: i32,
    destscrn: i32,
) {
    if srcx < 0
        || srcx + width > SCREENWIDTH
        || srcy < 0
        || srcy + height > SCREENHEIGHT
        || destx < 0
        || destx + width > SCREENWIDTH
        || desty < 0
        || desty + height > SCREENHEIGHT
        || srcscrn as u32 > 4
        || destscrn as u32 > 4
    {
        I_Error!("Bad V_CopyRect");
    }
    V_MarkRect(destx, desty, width, height);

    let mut src = screens[srcscrn as usize].add((SCREENWIDTH * srcy + srcx) as usize);
    let mut dest = screens[destscrn as usize].add((SCREENWIDTH * desty + destx) as usize);

    while height > 0 {
        memcpy(dest, src, width as usize);
        src = src.add(SCREENWIDTH as usize);
        dest = dest.add(SCREENWIDTH as usize);
        height -= 1;
    }
}

unsafe fn draw_patch_cols(desttop: *mut u8, patch: *mut patch_t, flipped: bool) {
    let w = (*patch).width as i32;
    for col in 0..w {
        let src_col = if flipped { w - 1 - col } else { col };
        let mut column = (patch as *mut u8).add(patch_t::colofs(patch, src_col) as usize) as *mut column_t;
        let dtop = desttop.add(col as usize);
        while (*column).topdelta != 0xff {
            let mut source = (column as *mut u8).add(3);
            let mut dest = dtop.add((*column).topdelta as usize * SCREENWIDTH as usize);
            let mut count = (*column).length;
            while count > 0 {
                *dest = *source;
                source = source.add(1);
                dest = dest.add(SCREENWIDTH as usize);
                count -= 1;
            }
            column = (column as *mut u8).add((*column).length as usize + 4) as *mut column_t;
        }
    }
}

/// Masks a column based masked pic to the screen.
pub unsafe fn V_DrawPatch(mut x: i32, mut y: i32, scrn: i32, patch: *mut patch_t) {
    y -= (*patch).topoffset as i32;
    x -= (*patch).leftoffset as i32;
    let pw = (*patch).width as i32;
    let ph = (*patch).height as i32;

    if x < 0 || x + pw > SCREENWIDTH || y < 0 || y + ph > SCREENHEIGHT || scrn as u32 > 4 {
        eprintln!("Patch at {},{} exceeds LFB", x, y);
        // No I_Error abort - what is up with TNT.WAD?
        eprintln!("V_DrawPatch: bad patch (ignored)");
        return;
    }

    if scrn == 0 {
        V_MarkRect(x, y, pw, ph);
    }

    let desttop = screens[scrn as usize].add((y * SCREENWIDTH + x) as usize);
    draw_patch_cols(desttop, patch, false);
}

/// Masks a column based masked pic to the screen. Flips horizontally,
/// e.g. to mirror face.
pub unsafe fn V_DrawPatchFlipped(mut x: i32, mut y: i32, scrn: i32, patch: *mut patch_t) {
    y -= (*patch).topoffset as i32;
    x -= (*patch).leftoffset as i32;
    let pw = (*patch).width as i32;
    let ph = (*patch).height as i32;

    if x < 0 || x + pw > SCREENWIDTH || y < 0 || y + ph > SCREENHEIGHT || scrn as u32 > 4 {
        eprintln!("Patch origin {},{} exceeds LFB", x, y);
        I_Error!("Bad V_DrawPatch in V_DrawPatchFlipped");
    }

    if scrn == 0 {
        V_MarkRect(x, y, pw, ph);
    }

    let desttop = screens[scrn as usize].add((y * SCREENWIDTH + x) as usize);
    draw_patch_cols(desttop, patch, true);
}

/// Draws directly to the screen on the pc.
pub unsafe fn V_DrawPatchDirect(x: i32, y: i32, scrn: i32, patch: *mut patch_t) {
    V_DrawPatch(x, y, scrn, patch);
}

/// Draw a linear block of pixels into the view buffer.
pub unsafe fn V_DrawBlock(x: i32, y: i32, scrn: i32, width: i32, mut height: i32, mut src: *const u8) {
    if x < 0 || x + width > SCREENWIDTH || y < 0 || y + height > SCREENHEIGHT || scrn as u32 > 4 {
        I_Error!("Bad V_DrawBlock");
    }

    V_MarkRect(x, y, width, height);

    let mut dest = screens[scrn as usize].add((y * SCREENWIDTH + x) as usize);

    while height > 0 {
        memcpy(dest, src, width as usize);
        src = src.add(width as usize);
        dest = dest.add(SCREENWIDTH as usize);
        height -= 1;
    }
}

/// Gets a linear block of pixels from the view buffer.
pub unsafe fn V_GetBlock(x: i32, y: i32, scrn: i32, width: i32, mut height: i32, mut dest: *mut u8) {
    if x < 0 || x + width > SCREENWIDTH || y < 0 || y + height > SCREENHEIGHT || scrn as u32 > 4 {
        I_Error!("Bad V_DrawBlock");
    }

    let mut src = screens[scrn as usize].add((y * SCREENWIDTH + x) as usize);

    while height > 0 {
        memcpy(dest, src, width as usize);
        src = src.add(SCREENWIDTH as usize);
        dest = dest.add(width as usize);
        height -= 1;
    }
}

pub unsafe fn V_Init() {
    // stick these in low dos memory on PCs
    let base = I_AllocLow(SCREENWIDTH * SCREENHEIGHT * 4);

    for i in 0..4 {
        screens[i] = base.add(i * (SCREENWIDTH * SCREENHEIGHT) as usize);
    }
}
