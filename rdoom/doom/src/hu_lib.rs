//! hu_lib.c: heads-up text and input code.

use crate::*;
use core::ptr::null_mut;

/// background and foreground screen numbers
pub const BG: i32 = 1;
pub const FG: i32 = 0;

/// font stuff
pub const HU_CHARERASE: i32 = KEY_BACKSPACE;

pub const HU_MAXLINES: usize = 4;
pub const HU_MAXLINELENGTH: usize = 80;

/// Text Line widget (parent of Scrolling Text and Input Text widgets)
#[derive(Clone, Copy)]
pub struct hu_textline_t {
    /// left-justified position of scrolling text window
    pub x: i32,
    pub y: i32,
    /// font
    pub f: *mut *mut patch_t,
    /// start character
    pub sc: i32,
    /// line of text
    pub l: [u8; HU_MAXLINELENGTH + 1],
    /// current line length
    pub len: i32,
    /// whether this line needs to be udpated
    pub needsupdate: i32,
}

/// Scrolling Text window widget (child of Text Line widget)
#[derive(Clone, Copy)]
pub struct hu_stext_t {
    /// text lines to draw
    pub l: [hu_textline_t; HU_MAXLINES],
    /// height in lines
    pub h: i32,
    /// current line number
    pub cl: i32,
    /// pointer to boolean stating whether to update window
    pub on: *mut boolean,
    /// last value of *->on.
    pub laston: boolean,
}

/// Input Text Line widget (child of Text Line widget)
#[derive(Clone, Copy)]
pub struct hu_itext_t {
    /// text line to input on
    pub l: hu_textline_t,
    /// left margin past which I am not to delete characters
    pub lm: i32,
    /// pointer to boolean stating whether to update window
    pub on: *mut boolean,
    /// last value of *->on;
    pub laston: boolean,
}

pub const EMPTY_TEXTLINE: hu_textline_t =
    hu_textline_t { x: 0, y: 0, f: null_mut(), sc: 0, l: [0; HU_MAXLINELENGTH + 1], len: 0, needsupdate: 0 };

pub unsafe fn HUlib_init() {}

pub unsafe fn HUlib_clearTextLine(t: *mut hu_textline_t) {
    (*t).len = 0;
    (*t).l[0] = 0;
    (*t).needsupdate = 1;
}

pub unsafe fn HUlib_initTextLine(t: *mut hu_textline_t, x: i32, y: i32, f: *mut *mut patch_t, sc: i32) {
    (*t).x = x;
    (*t).y = y;
    (*t).f = f;
    (*t).sc = sc;
    HUlib_clearTextLine(t);
}

pub unsafe fn HUlib_addCharToTextLine(t: *mut hu_textline_t, ch: u8) -> boolean {
    if (*t).len == HU_MAXLINELENGTH as i32 {
        false
    } else {
        (*t).l[(*t).len as usize] = ch;
        (*t).len += 1;
        (*t).l[(*t).len as usize] = 0;
        (*t).needsupdate = 4;
        true
    }
}

pub unsafe fn HUlib_delCharFromTextLine(t: *mut hu_textline_t) -> boolean {
    if (*t).len == 0 {
        false
    } else {
        (*t).len -= 1;
        (*t).l[(*t).len as usize] = 0;
        (*t).needsupdate = 4;
        true
    }
}

#[inline]
unsafe fn font(l: *mut hu_textline_t, c: i32) -> *mut patch_t {
    *(*l).f.add((c - (*l).sc) as usize)
}

pub unsafe fn HUlib_drawTextLine(l: *mut hu_textline_t, drawcursor: boolean) {
    // draw the new stuff
    let mut x = (*l).x;
    for i in 0..(*l).len as usize {
        let c = toupper((*l).l[i] as i32) as u8 as i32;
        if c != b' ' as i32 && c >= (*l).sc && c <= b'_' as i32 {
            let p = font(l, c);
            let w = (*p).width as i32;
            if x + w > SCREENWIDTH {
                break;
            }
            V_DrawPatchDirect(x, (*l).y, FG, p);
            x += w;
        } else {
            x += 4;
            if x >= SCREENWIDTH {
                break;
            }
        }
    }

    // draw the cursor if requested
    if drawcursor && x + (*font(l, b'_' as i32)).width as i32 <= SCREENWIDTH {
        V_DrawPatchDirect(x, (*l).y, FG, font(l, b'_' as i32));
    }
}

static mut lastautomapactive: boolean = true;

/// sorta called by HU_Erase and just better darn get things straight
pub unsafe fn HUlib_eraseTextLine(l: *mut hu_textline_t) {
    // Only erases when NOT in automap and the screen is reduced, and the
    // text must either need updating or refreshing (because of a recent
    // change back from the automap)
    if !automapactive && viewwindowx != 0 && (*l).needsupdate != 0 {
        let lh = (*font(l, (*l).sc)).height as i32 + 1;
        let mut y = (*l).y;
        let mut yoffset = y * SCREENWIDTH;
        while y < (*l).y + lh {
            if y < viewwindowy || y >= viewwindowy + viewheight {
                R_VideoErase(yoffset as u32, SCREENWIDTH); // erase entire line
            } else {
                R_VideoErase(yoffset as u32, viewwindowx); // erase left border
                R_VideoErase((yoffset + viewwindowx + viewwidth) as u32, viewwindowx);
                // erase right border
            }
            y += 1;
            yoffset += SCREENWIDTH;
        }
    }

    lastautomapactive = automapactive;
    if (*l).needsupdate != 0 {
        (*l).needsupdate -= 1;
    }
}

pub unsafe fn HUlib_initSText(
    s: *mut hu_stext_t,
    x: i32,
    y: i32,
    h: i32,
    font: *mut *mut patch_t,
    startchar: i32,
    on: *mut boolean,
) {
    (*s).h = h;
    (*s).on = on;
    (*s).laston = true;
    (*s).cl = 0;
    for i in 0..h {
        HUlib_initTextLine(
            &raw mut (*s).l[i as usize],
            x,
            y - i * ((**font).height as i32 + 1),
            font,
            startchar,
        );
    }
}

pub unsafe fn HUlib_addLineToSText(s: *mut hu_stext_t) {
    // add a clear line
    (*s).cl += 1;
    if (*s).cl == (*s).h {
        (*s).cl = 0;
    }
    HUlib_clearTextLine(&raw mut (*s).l[(*s).cl as usize]);

    // everything needs updating
    for i in 0..(*s).h as usize {
        (*s).l[i].needsupdate = 4;
    }
}

pub unsafe fn HUlib_addMessageToSText(s: *mut hu_stext_t, mut prefix: *const u8, mut msg: *const u8) {
    HUlib_addLineToSText(s);
    let line = &raw mut (*s).l[(*s).cl as usize];
    if !prefix.is_null() {
        while *prefix != 0 {
            HUlib_addCharToTextLine(line, *prefix);
            prefix = prefix.add(1);
        }
    }
    while *msg != 0 {
        HUlib_addCharToTextLine(line, *msg);
        msg = msg.add(1);
    }
}

pub unsafe fn HUlib_drawSText(s: *mut hu_stext_t) {
    if !*(*s).on {
        return; // if not on, don't draw
    }

    // draw everything
    for i in 0..(*s).h {
        let mut idx = (*s).cl - i;
        if idx < 0 {
            idx += (*s).h; // handle queue of lines
        }
        let l = &raw mut (*s).l[idx as usize];
        // need a decision made here on whether to skip the draw
        HUlib_drawTextLine(l, false); // no cursor, please
    }
}

pub unsafe fn HUlib_eraseSText(s: *mut hu_stext_t) {
    for i in 0..(*s).h as usize {
        if (*s).laston && !*(*s).on {
            (*s).l[i].needsupdate = 4;
        }
        HUlib_eraseTextLine(&raw mut (*s).l[i]);
    }
    (*s).laston = *(*s).on;
}

pub unsafe fn HUlib_initIText(
    it: *mut hu_itext_t,
    x: i32,
    y: i32,
    font: *mut *mut patch_t,
    startchar: i32,
    on: *mut boolean,
) {
    (*it).lm = 0; // default left margin is start of text
    (*it).on = on;
    (*it).laston = true;
    HUlib_initTextLine(&raw mut (*it).l, x, y, font, startchar);
}

/// The following deletion routines adhere to the left margin restriction.
pub unsafe fn HUlib_delCharFromIText(it: *mut hu_itext_t) {
    if (*it).l.len != (*it).lm {
        HUlib_delCharFromTextLine(&raw mut (*it).l);
    }
}

pub unsafe fn HUlib_eraseLineFromIText(it: *mut hu_itext_t) {
    while (*it).lm != (*it).l.len {
        HUlib_delCharFromTextLine(&raw mut (*it).l);
    }
}

/// Resets left margin as well.
pub unsafe fn HUlib_resetIText(it: *mut hu_itext_t) {
    (*it).lm = 0;
    HUlib_clearTextLine(&raw mut (*it).l);
}

pub unsafe fn HUlib_addPrefixToIText(it: *mut hu_itext_t, mut str: *const u8) {
    while *str != 0 {
        HUlib_addCharToTextLine(&raw mut (*it).l, *str);
        str = str.add(1);
    }
    (*it).lm = (*it).l.len;
}

/// Wrapper function for handling general keyed input. Returns true if it
/// ate the key.
pub unsafe fn HUlib_keyInIText(it: *mut hu_itext_t, ch: u8) -> boolean {
    if ch >= b' ' && ch <= b'_' {
        HUlib_addCharToTextLine(&raw mut (*it).l, ch);
    } else if ch as i32 == KEY_BACKSPACE {
        HUlib_delCharFromIText(it);
    } else if ch as i32 != KEY_ENTER {
        return false; // did not eat key
    }
    true // ate the key
}

pub unsafe fn HUlib_drawIText(it: *mut hu_itext_t) {
    if !*(*it).on {
        return;
    }
    HUlib_drawTextLine(&raw mut (*it).l, true); // draw the line w/ cursor
}

pub unsafe fn HUlib_eraseIText(it: *mut hu_itext_t) {
    if (*it).laston && !*(*it).on {
        (*it).l.needsupdate = 4;
    }
    HUlib_eraseTextLine(&raw mut (*it).l);
    (*it).laston = *(*it).on;
}
