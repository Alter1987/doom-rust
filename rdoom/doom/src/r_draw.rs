//! r_draw.c: the actual span/column drawing functions. Here find the main
//! potential for optimization, e.g. inline assembly, different algorithms.

use crate::*;
use core::ptr::null_mut;

/// status bar height at bottom of screen
const SBARHEIGHT: i32 = 32;

const MAXWIDTH: usize = 1120;
const MAXHEIGHT: usize = 832;

// All drawing to the view buffer is accomplished in this file. The other
// refresh files only know about ccordinates, not the architecture of the
// frame buffer. Conveniently, the frame buffer is a linear one, and we
// need only the base address, and the total size == width*height*depth/8.

pub static mut viewimage: *mut u8 = null_mut();
pub static mut viewwidth: i32 = 0;
pub static mut scaledviewwidth: i32 = 0;
pub static mut viewheight: i32 = 0;
pub static mut viewwindowx: i32 = 0;
pub static mut viewwindowy: i32 = 0;
pub static mut ylookup: [*mut u8; MAXHEIGHT] = [null_mut(); MAXHEIGHT];
pub static mut columnofs: [i32; MAXWIDTH] = [0; MAXWIDTH];

/// Color tables for different players, translate a limited part to another
/// (color ramps used for suit colors).
pub static mut translations: [[u8; 256]; 3] = [[0; 256]; 3];

// R_DrawColumn: Source is the top of the column to scale.
pub static mut dc_colormap: *mut lighttable_t = null_mut();
pub static mut dc_x: i32 = 0;
pub static mut dc_yl: i32 = 0;
pub static mut dc_yh: i32 = 0;
pub static mut dc_iscale: fixed_t = 0;
pub static mut dc_texturemid: fixed_t = 0;

/// first pixel in a column (possibly virtual)
pub static mut dc_source: *mut u8 = null_mut();

/// just for profiling
pub static mut dccount: i32 = 0;

#[inline]
unsafe fn check_column(name: &str) {
    if dc_x as u32 >= SCREENWIDTH as u32 || dc_yl < 0 || dc_yh >= SCREENHEIGHT {
        I_Error!("{}: {} to {} at {}", name, dc_yl, dc_yh, dc_x);
    }
}

/// A column is a vertical slice/span from a wall texture that, given the
/// DOOM style restrictions on the view orientation, will always have
/// constant z depth. Thus a special case loop for very fast rendering can
/// be used. It has also been used with Wolfenstein 3D.
pub unsafe fn R_DrawColumn() {
    let mut count = dc_yh - dc_yl;

    // Zero length, column does not exceed a pixel.
    if count < 0 {
        return;
    }
    check_column("R_DrawColumn");

    // Framebuffer destination address. Use ylookup LUT to avoid multiply
    // with ScreenWidth. Use columnofs LUT for subwindows?
    let mut dest = ylookup[dc_yl as usize].add(columnofs[dc_x as usize] as usize);

    // Determine scaling, which is the only mapping to be done.
    let fracstep = dc_iscale;
    let mut frac = dc_texturemid + (dc_yl - centery) * fracstep;

    // Inner loop that does the actual texture mapping, e.g. a DDA-lile
    // scaling. This is as fast as it gets.
    loop {
        // Re-map color indices from wall texture column using a lighting/
        // special effects LUT.
        *dest = *dc_colormap.add(*dc_source.add(((frac >> FRACBITS) & 127) as usize) as usize);
        dest = dest.add(SCREENWIDTH as usize);
        frac += fracstep;
        if count == 0 {
            break;
        }
        count -= 1;
    }
}

pub unsafe fn R_DrawColumnLow() {
    let mut count = dc_yh - dc_yl;

    // Zero length.
    if count < 0 {
        return;
    }
    check_column("R_DrawColumn");

    // Blocky mode, need to multiply by 2.
    dc_x <<= 1;

    let mut dest = ylookup[dc_yl as usize].add(columnofs[dc_x as usize] as usize);
    let mut dest2 = ylookup[dc_yl as usize].add(columnofs[dc_x as usize + 1] as usize);
    let fracstep = dc_iscale;
    let mut frac = dc_texturemid + (dc_yl - centery) * fracstep;

    loop {
        // Hack. Does not work corretly.
        let c = *dc_colormap.add(*dc_source.add(((frac >> FRACBITS) & 127) as usize) as usize);
        *dest = c;
        *dest2 = c;
        dest = dest.add(SCREENWIDTH as usize);
        dest2 = dest2.add(SCREENWIDTH as usize);
        frac += fracstep;
        if count == 0 {
            break;
        }
        count -= 1;
    }
}

// Spectre/Invisibility.
const FUZZTABLE: usize = 50;
const FUZZOFF: i32 = SCREENWIDTH;

static fuzzoffset: [i32; FUZZTABLE] = [
    FUZZOFF, -FUZZOFF, FUZZOFF, -FUZZOFF, FUZZOFF, FUZZOFF, -FUZZOFF, FUZZOFF, FUZZOFF, -FUZZOFF, FUZZOFF,
    FUZZOFF, FUZZOFF, -FUZZOFF, FUZZOFF, FUZZOFF, FUZZOFF, -FUZZOFF, -FUZZOFF, -FUZZOFF, -FUZZOFF, FUZZOFF,
    -FUZZOFF, -FUZZOFF, FUZZOFF, FUZZOFF, FUZZOFF, FUZZOFF, -FUZZOFF, FUZZOFF, -FUZZOFF, FUZZOFF, FUZZOFF,
    -FUZZOFF, -FUZZOFF, FUZZOFF, FUZZOFF, -FUZZOFF, -FUZZOFF, -FUZZOFF, -FUZZOFF, FUZZOFF, FUZZOFF, FUZZOFF,
    FUZZOFF, -FUZZOFF, FUZZOFF, FUZZOFF, -FUZZOFF, FUZZOFF,
];

pub static mut fuzzpos: usize = 0;

/// Framebuffer postprocessing. Creates a fuzzy image by copying pixels
/// from adjacent ones to left and right. Used with an all black colormap,
/// this could create the SHADOW effect, i.e. spectres and invisible
/// players.
pub unsafe fn R_DrawFuzzColumn() {
    // Adjust borders. Low...
    if dc_yl == 0 {
        dc_yl = 1;
    }
    // .. and high.
    if dc_yh == viewheight - 1 {
        dc_yh = viewheight - 2;
    }

    let mut count = dc_yh - dc_yl;

    // Zero length.
    if count < 0 {
        return;
    }
    check_column("R_DrawFuzzColumn");

    // Does not work with blocky mode.
    let mut dest = ylookup[dc_yl as usize].add(columnofs[dc_x as usize] as usize);

    // Looks familiar.
    let fracstep = dc_iscale;
    let mut frac = dc_texturemid + (dc_yl - centery) * fracstep;

    // Looks like an attempt at dithering, using the colormap #6 (of 0-31,
    // a bit brighter than average).
    loop {
        // Lookup framebuffer, and retrieve a pixel that is either one column
        // left or right of the current one. Add index from colormap to index.
        *dest = *colormaps.add(6 * 256 + *dest.offset(fuzzoffset[fuzzpos] as isize) as usize);

        // Clamp table lookup index.
        fuzzpos += 1;
        if fuzzpos == FUZZTABLE {
            fuzzpos = 0;
        }

        dest = dest.add(SCREENWIDTH as usize);
        frac += fracstep;
        if count == 0 {
            break;
        }
        count -= 1;
    }
    let _ = frac;
}

/// R_DrawTranslatedColumn: used to draw player sprites with the green
/// colorramp mapped to others. Could be used with different translation
/// tables, e.g. the lighter colored version of the BaronOfHell, the
/// HellKnight, uses identical sprites, kinda brightened up.
pub static mut dc_translation: *mut u8 = null_mut();
pub static mut translationtables: *mut u8 = null_mut();

pub unsafe fn R_DrawTranslatedColumn() {
    let mut count = dc_yh - dc_yl;
    if count < 0 {
        return;
    }
    check_column("R_DrawColumn");

    let mut dest = ylookup[dc_yl as usize].add(columnofs[dc_x as usize] as usize);

    // Looks familiar.
    let fracstep = dc_iscale;
    let mut frac = dc_texturemid + (dc_yl - centery) * fracstep;

    // Here we do an additional index re-mapping.
    loop {
        // Translation tables are used to map certain colorramps to other
        // ones, used with PLAY sprites. Thus the "green" ramp of the player
        // 0 sprite is mapped to gray, red, black/indigo.
        *dest = *dc_colormap.add(*dc_translation.add(*dc_source.add((frac >> FRACBITS) as usize) as usize) as usize);
        dest = dest.add(SCREENWIDTH as usize);
        frac += fracstep;
        if count == 0 {
            break;
        }
        count -= 1;
    }
}

/// Creates the translation tables to map the green color ramp to gray,
/// brown, red. Assumes a given structure of the PLAYPAL. Could be read
/// from a lump instead.
pub unsafe fn R_InitTranslationTables() {
    let raw = Z_Malloc(256 * 3 + 255, PU_STATIC, null_mut()) as *mut u8;
    translationtables = ((raw as usize + 255) & !255) as *mut u8;

    // translate just the 16 green colors
    for i in 0..256usize {
        if (0x70..=0x7f).contains(&i) {
            // map green ramp to gray, brown, red
            *translationtables.add(i) = (0x60 + (i & 0xf)) as u8;
            *translationtables.add(i + 256) = (0x40 + (i & 0xf)) as u8;
            *translationtables.add(i + 512) = (0x20 + (i & 0xf)) as u8;
        } else {
            // Keep all other colors as is.
            *translationtables.add(i) = i as u8;
            *translationtables.add(i + 256) = i as u8;
            *translationtables.add(i + 512) = i as u8;
        }
    }
}

// R_DrawSpan: With DOOM style restrictions on view orientation, the floors
// and ceilings consist of horizontal slices or spans with constant z
// depth. However, rotation around the world z axis is possible, thus this
// mapping, while simpler and faster than perspective correct texture
// mapping, has to traverse the texture at an angle in all but a few
// cases. In consequence, flats are not stored by column (like walls), and
// the inner loop has to step in texture space u and v.
pub static mut ds_y: i32 = 0;
pub static mut ds_x1: i32 = 0;
pub static mut ds_x2: i32 = 0;

pub static mut ds_colormap: *mut lighttable_t = null_mut();

pub static mut ds_xfrac: fixed_t = 0;
pub static mut ds_yfrac: fixed_t = 0;
pub static mut ds_xstep: fixed_t = 0;
pub static mut ds_ystep: fixed_t = 0;

/// start of a 64*64 tile image
pub static mut ds_source: *mut u8 = null_mut();

/// just for profiling
pub static mut dscount: i32 = 0;

#[inline]
unsafe fn check_span() {
    if ds_x2 < ds_x1 || ds_x1 < 0 || ds_x2 >= SCREENWIDTH || ds_y as u32 > SCREENHEIGHT as u32 {
        I_Error!("R_DrawSpan: {} to {} at {}", ds_x1, ds_x2, ds_y);
    }
}

/// Draws the actual span.
pub unsafe fn R_DrawSpan() {
    check_span();

    let mut xfrac = ds_xfrac;
    let mut yfrac = ds_yfrac;

    let mut dest = ylookup[ds_y as usize].add(columnofs[ds_x1 as usize] as usize);

    // We do not check for zero spans here?
    let mut count = ds_x2 - ds_x1;

    loop {
        // Current texture index in u,v.
        let spot = ((yfrac >> (16 - 6)) & (63 * 64)) + ((xfrac >> 16) & 63);

        // Lookup pixel from flat texture tile, re-index using light/colormap.
        *dest = *ds_colormap.add(*ds_source.add(spot as usize) as usize);
        dest = dest.add(1);

        // Next step in u,v.
        xfrac += ds_xstep;
        yfrac += ds_ystep;
        if count == 0 {
            break;
        }
        count -= 1;
    }
}

/// Again..
pub unsafe fn R_DrawSpanLow() {
    check_span();

    let mut xfrac = ds_xfrac;
    let mut yfrac = ds_yfrac;

    // Blocky mode, need to multiply by 2.
    ds_x1 <<= 1;
    ds_x2 <<= 1;

    let mut dest = ylookup[ds_y as usize].add(columnofs[ds_x1 as usize] as usize);

    let mut count = ds_x2 - ds_x1;
    loop {
        let spot = ((yfrac >> (16 - 6)) & (63 * 64)) + ((xfrac >> 16) & 63);
        // Lowres/blocky mode does it twice, while scale is adjusted
        // appropriately.
        let c = *ds_colormap.add(*ds_source.add(spot as usize) as usize);
        *dest = c;
        dest = dest.add(1);
        *dest = c;
        dest = dest.add(1);

        xfrac += ds_xstep;
        yfrac += ds_ystep;
        if count == 0 {
            break;
        }
        count -= 1;
    }
}

/// Creats lookup tables that avoid multiplies and other hazzles for
/// getting the framebuffer address of a pixel to draw.
pub unsafe fn R_InitBuffer(width: i32, height: i32) {
    // Handle resize, e.g. smaller view windows with border and/or status bar.
    viewwindowx = (SCREENWIDTH - width) >> 1;

    // Column offset. For windows.
    for i in 0..width as usize {
        columnofs[i] = viewwindowx + i as i32;
    }

    // Samw with base row offset.
    if width == SCREENWIDTH {
        viewwindowy = 0;
    } else {
        viewwindowy = (SCREENHEIGHT - SBARHEIGHT - height) >> 1;
    }

    // Preclaculate all row offsets.
    for i in 0..height {
        ylookup[i as usize] = screens[0].add(((i + viewwindowy) * SCREENWIDTH) as usize);
    }
}

/// Fills the back screen with a pattern for variable screen sizes. Also
/// draws a beveled edge.
pub unsafe fn R_FillBackScreen() {
    if scaledviewwidth == 320 {
        return;
    }

    // DOOM border patch / DOOM II border patch.
    let name = if gamemode == commercial { c!("GRNROCK") } else { c!("FLOOR7_2") };

    let src = W_CacheLumpName(name, PU_CACHE) as *mut u8;
    let mut dest = screens[1];

    for y in 0..(SCREENHEIGHT - SBARHEIGHT) {
        for _x in 0..(SCREENWIDTH / 64) {
            memcpy(dest, src.add(((y & 63) << 6) as usize), 64);
            dest = dest.add(64);
        }
        if SCREENWIDTH & 63 != 0 {
            memcpy(dest, src.add(((y & 63) << 6) as usize), (SCREENWIDTH & 63) as usize);
            dest = dest.add((SCREENWIDTH & 63) as usize);
        }
    }

    let p = |n: *const u8| W_CacheLumpName(n, PU_CACHE) as *mut patch_t;

    let patch = p(c!("brdr_t"));
    let mut x = 0;
    while x < scaledviewwidth {
        V_DrawPatch(viewwindowx + x, viewwindowy - 8, 1, patch);
        x += 8;
    }
    let patch = p(c!("brdr_b"));
    let mut x = 0;
    while x < scaledviewwidth {
        V_DrawPatch(viewwindowx + x, viewwindowy + viewheight, 1, patch);
        x += 8;
    }
    let patch = p(c!("brdr_l"));
    let mut y = 0;
    while y < viewheight {
        V_DrawPatch(viewwindowx - 8, viewwindowy + y, 1, patch);
        y += 8;
    }
    let patch = p(c!("brdr_r"));
    let mut y = 0;
    while y < viewheight {
        V_DrawPatch(viewwindowx + scaledviewwidth, viewwindowy + y, 1, patch);
        y += 8;
    }

    // Draw beveled edge.
    V_DrawPatch(viewwindowx - 8, viewwindowy - 8, 1, p(c!("brdr_tl")));
    V_DrawPatch(viewwindowx + scaledviewwidth, viewwindowy - 8, 1, p(c!("brdr_tr")));
    V_DrawPatch(viewwindowx - 8, viewwindowy + viewheight, 1, p(c!("brdr_bl")));
    V_DrawPatch(viewwindowx + scaledviewwidth, viewwindowy + viewheight, 1, p(c!("brdr_br")));
}

/// Copy a screen buffer.
pub unsafe fn R_VideoErase(ofs: u32, count: i32) {
    // LFB copy. This might not be a good idea if memcpy is not optiomal,
    // e.g. byte by byte on a 32bit CPU, as GNU GCC/Linux libc did at one
    // point.
    memcpy(screens[0].add(ofs as usize), screens[1].add(ofs as usize), count as usize);
}

/// Draws the border around the view for different size windows?
pub unsafe fn R_DrawViewBorder() {
    if scaledviewwidth == SCREENWIDTH {
        return;
    }

    let top_ = ((SCREENHEIGHT - SBARHEIGHT) - viewheight) / 2;
    let mut side = (SCREENWIDTH - scaledviewwidth) / 2;

    // copy top and one line of left side
    R_VideoErase(0, top_ * SCREENWIDTH + side);

    // copy one line of right side and bottom
    let mut ofs = (viewheight + top_) * SCREENWIDTH - side;
    R_VideoErase(ofs as u32, top_ * SCREENWIDTH + side);

    // copy sides using wraparound
    ofs = top_ * SCREENWIDTH + SCREENWIDTH - side;
    side <<= 1;

    for _i in 1..viewheight {
        R_VideoErase(ofs as u32, side);
        ofs += SCREENWIDTH;
    }

    // ?
    V_MarkRect(0, 0, SCREENWIDTH, SCREENHEIGHT - SBARHEIGHT);
}
