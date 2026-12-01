//! st_lib.c: the status bar widget code.

use crate::*;
use core::ptr::null_mut;

/// Background and foreground screen numbers (status bar uses screen 4).
const BG: i32 = 4;
const FG: i32 = 0;

/// Number widget
#[derive(Clone, Copy)]
pub struct st_number_t {
    /// upper right-hand corner of the number (right-justified)
    pub x: i32,
    pub y: i32,
    /// max # of digits in number
    pub width: i32,
    /// last number value
    pub oldnum: i32,
    /// pointer to current value
    pub num: *mut i32,
    /// pointer to boolean stating whether to update number
    pub on: *mut boolean,
    /// list of patches for 0-9
    pub p: *mut *mut patch_t,
    /// user data
    pub data: i32,
}

/// Percent widget ("child" of number widget, or, more precisely, contains
/// a number widget.)
#[derive(Clone, Copy)]
pub struct st_percent_t {
    /// number information
    pub n: st_number_t,
    /// percent sign graphic
    pub p: *mut patch_t,
}

/// Multiple Icon widget
#[derive(Clone, Copy)]
pub struct st_multicon_t {
    /// center-justified location of icons
    pub x: i32,
    pub y: i32,
    /// last icon number
    pub oldinum: i32,
    /// pointer to current icon
    pub inum: *mut i32,
    /// pointer to boolean stating whether to update icon
    pub on: *mut boolean,
    /// list of icons
    pub p: *mut *mut patch_t,
    /// user data
    pub data: i32,
}

/// Binary Icon widget
#[derive(Clone, Copy)]
pub struct st_binicon_t {
    /// center-justified location of icon
    pub x: i32,
    pub y: i32,
    /// last icon value
    pub oldval: i32,
    /// pointer to current icon status
    pub val: *mut boolean,
    /// pointer to boolean stating whether to update icon
    pub on: *mut boolean,
    /// icon
    pub p: *mut patch_t,
    /// user data
    pub data: i32,
}

pub const EMPTY_NUMBER: st_number_t =
    st_number_t { x: 0, y: 0, width: 0, oldnum: 0, num: null_mut(), on: null_mut(), p: null_mut(), data: 0 };
pub const EMPTY_PERCENT: st_percent_t = st_percent_t { n: EMPTY_NUMBER, p: null_mut() };
pub const EMPTY_MULTICON: st_multicon_t =
    st_multicon_t { x: 0, y: 0, oldinum: 0, inum: null_mut(), on: null_mut(), p: null_mut(), data: 0 };
pub const EMPTY_BINICON: st_binicon_t =
    st_binicon_t { x: 0, y: 0, oldval: 0, val: null_mut(), on: null_mut(), p: null_mut(), data: 0 };

/// Hack display negative frags. Loads and store the stminus lump.
pub static mut sttminus: *mut patch_t = null_mut();

pub unsafe fn STlib_init() {
    sttminus = W_CacheLumpName(c!("STTMINUS"), PU_STATIC) as *mut patch_t;
}

pub unsafe fn STlib_initNum(
    n: *mut st_number_t,
    x: i32,
    y: i32,
    pl: *mut *mut patch_t,
    num: *mut i32,
    on: *mut boolean,
    width: i32,
) {
    (*n).x = x;
    (*n).y = y;
    (*n).oldnum = 0;
    (*n).width = width;
    (*n).num = num;
    (*n).on = on;
    (*n).p = pl;
}

/// A fairly efficient way to draw a number based on differences from the
/// old number. Note: worth the trouble?
pub unsafe fn STlib_drawNum(n: *mut st_number_t, _refresh: boolean) {
    let mut numdigits = (*n).width;
    let mut num = *(*n).num;

    let p0 = *(*n).p;
    let w = (*p0).width as i32;
    let h = (*p0).height as i32;

    (*n).oldnum = *(*n).num;

    let neg = num < 0;

    if neg {
        if numdigits == 2 && num < -9 {
            num = -9;
        } else if numdigits == 3 && num < -99 {
            num = -99;
        }
        num = -num;
    }

    // clear the area
    let mut x = (*n).x - numdigits * w;

    if (*n).y - ST_Y < 0 {
        I_Error!("drawNum: n->y - ST_Y < 0");
    }

    V_CopyRect(x, (*n).y - ST_Y, BG, w * numdigits, h, x, (*n).y, FG);

    // if non-number, do not draw it
    if num == 1994 {
        return;
    }

    x = (*n).x;

    // in the special case of 0, you draw 0
    if num == 0 {
        V_DrawPatch(x - w, (*n).y, FG, p0);
    }

    // draw the new number
    while num != 0 && numdigits != 0 {
        numdigits -= 1;
        x -= w;
        V_DrawPatch(x, (*n).y, FG, *(*n).p.add((num % 10) as usize));
        num /= 10;
    }

    // draw a minus sign if necessary
    if neg {
        V_DrawPatch(x - 8, (*n).y, FG, sttminus);
    }
}

pub unsafe fn STlib_updateNum(n: *mut st_number_t, refresh: boolean) {
    if *(*n).on {
        STlib_drawNum(n, refresh);
    }
}

pub unsafe fn STlib_initPercent(
    p: *mut st_percent_t,
    x: i32,
    y: i32,
    pl: *mut *mut patch_t,
    num: *mut i32,
    on: *mut boolean,
    percent: *mut patch_t,
) {
    STlib_initNum(&raw mut (*p).n, x, y, pl, num, on, 3);
    (*p).p = percent;
}

pub unsafe fn STlib_updatePercent(per: *mut st_percent_t, refresh: boolean) {
    if refresh && *(*per).n.on {
        V_DrawPatch((*per).n.x, (*per).n.y, FG, (*per).p);
    }
    STlib_updateNum(&raw mut (*per).n, refresh);
}

pub unsafe fn STlib_initMultIcon(
    i: *mut st_multicon_t,
    x: i32,
    y: i32,
    il: *mut *mut patch_t,
    inum: *mut i32,
    on: *mut boolean,
) {
    (*i).x = x;
    (*i).y = y;
    (*i).oldinum = -1;
    (*i).inum = inum;
    (*i).on = on;
    (*i).p = il;
}

pub unsafe fn STlib_updateMultIcon(mi: *mut st_multicon_t, refresh: boolean) {
    if *(*mi).on && ((*mi).oldinum != *(*mi).inum || refresh) && *(*mi).inum != -1 {
        if (*mi).oldinum != -1 {
            let op = *(*mi).p.add((*mi).oldinum as usize);
            let x = (*mi).x - (*op).leftoffset as i32;
            let y = (*mi).y - (*op).topoffset as i32;
            let w = (*op).width as i32;
            let h = (*op).height as i32;

            if y - ST_Y < 0 {
                I_Error!("updateMultIcon: y - ST_Y < 0");
            }

            V_CopyRect(x, y - ST_Y, BG, w, h, x, y, FG);
        }
        V_DrawPatch((*mi).x, (*mi).y, FG, *(*mi).p.add(*(*mi).inum as usize));
        (*mi).oldinum = *(*mi).inum;
    }
}

pub unsafe fn STlib_initBinIcon(
    b: *mut st_binicon_t,
    x: i32,
    y: i32,
    i: *mut patch_t,
    val: *mut boolean,
    on: *mut boolean,
) {
    (*b).x = x;
    (*b).y = y;
    (*b).oldval = 0;
    (*b).val = val;
    (*b).on = on;
    (*b).p = i;
}

pub unsafe fn STlib_updateBinIcon(bi: *mut st_binicon_t, refresh: boolean) {
    if *(*bi).on && ((*bi).oldval != *(*bi).val as i32 || refresh) {
        let p = (*bi).p;
        let x = (*bi).x - (*p).leftoffset as i32;
        let y = (*bi).y - (*p).topoffset as i32;
        let w = (*p).width as i32;
        let h = (*p).height as i32;

        if y - ST_Y < 0 {
            I_Error!("updateBinIcon: y - ST_Y < 0");
        }

        if *(*bi).val {
            V_DrawPatch((*bi).x, (*bi).y, FG, p);
        } else {
            V_CopyRect(x, y - ST_Y, BG, w, h, x, y, FG);
        }

        (*bi).oldval = *(*bi).val as i32;
    }
}
