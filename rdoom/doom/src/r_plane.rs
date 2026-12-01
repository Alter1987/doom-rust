//! r_plane.c: here is a core component: drawing the floors and ceilings,
//! while maintaining a per column clipping list only. Moreover, the sky
//! areas have to be determined.

use crate::*;
use core::ptr::null_mut;

const MAXVISPLANES: usize = 128;
pub static mut visplanes: [visplane_t; MAXVISPLANES] = [zeroed(); MAXVISPLANES];
pub static mut lastvisplane: *mut visplane_t = null_mut();
pub static mut floorplane: *mut visplane_t = null_mut();
pub static mut ceilingplane: *mut visplane_t = null_mut();

// ?
const MAXOPENINGS: usize = (SCREENWIDTH * 64) as usize;
pub static mut openings: [i16; MAXOPENINGS] = [0; MAXOPENINGS];
pub static mut lastopening: *mut i16 = null_mut();

/// Clip values are the solid pixel bounding the range.
/// floorclip starts out SCREENHEIGHT, ceilingclip starts out -1.
pub static mut floorclip: [i16; SCREENWIDTH as usize] = [0; SCREENWIDTH as usize];
pub static mut ceilingclip: [i16; SCREENWIDTH as usize] = [0; SCREENWIDTH as usize];

/// spanstart holds the start of a plane span, initialized to 0 at start
pub static mut spanstart: [i32; SCREENHEIGHT as usize] = [0; SCREENHEIGHT as usize];
pub static mut spanstop: [i32; SCREENHEIGHT as usize] = [0; SCREENHEIGHT as usize];

// texture mapping
pub static mut planezlight: *mut *mut lighttable_t = null_mut();
pub static mut planeheight: fixed_t = 0;

pub static mut yslope: [fixed_t; SCREENHEIGHT as usize] = [0; SCREENHEIGHT as usize];
pub static mut distscale: [fixed_t; SCREENWIDTH as usize] = [0; SCREENWIDTH as usize];
pub static mut basexscale: fixed_t = 0;
pub static mut baseyscale: fixed_t = 0;

pub static mut cachedheight: [fixed_t; SCREENHEIGHT as usize] = [0; SCREENHEIGHT as usize];
pub static mut cacheddistance: [fixed_t; SCREENHEIGHT as usize] = [0; SCREENHEIGHT as usize];
pub static mut cachedxstep: [fixed_t; SCREENHEIGHT as usize] = [0; SCREENHEIGHT as usize];
pub static mut cachedystep: [fixed_t; SCREENHEIGHT as usize] = [0; SCREENHEIGHT as usize];

/// Only at game startup.
pub unsafe fn R_InitPlanes() {
    // Doh!
}

/// Uses global vars: planeheight, ds_source, basexscale, baseyscale,
/// viewx, viewy.
/// BASIC PRIMITIVE
pub unsafe fn R_MapPlane(y: i32, x1: i32, x2: i32) {
    if x2 < x1 || x1 < 0 || x2 >= viewwidth || y as u32 > viewheight as u32 {
        I_Error!("R_MapPlane: {}, {} at {}", x1, x2, y);
    }
    let yu = y as usize;

    let distance;
    if planeheight != cachedheight[yu] {
        cachedheight[yu] = planeheight;
        distance = FixedMul(planeheight, yslope[yu]);
        cacheddistance[yu] = distance;
        ds_xstep = FixedMul(distance, basexscale);
        cachedxstep[yu] = ds_xstep;
        ds_ystep = FixedMul(distance, baseyscale);
        cachedystep[yu] = ds_ystep;
    } else {
        distance = cacheddistance[yu];
        ds_xstep = cachedxstep[yu];
        ds_ystep = cachedystep[yu];
    }

    let length = FixedMul(distance, distscale[x1 as usize]);
    let angle = (viewangle.wrapping_add(xtoviewangle[x1 as usize])) >> ANGLETOFINESHIFT;
    ds_xfrac = viewx + FixedMul(finecosine[angle as usize], length);
    ds_yfrac = -viewy - FixedMul(finesine[angle as usize], length);

    if !fixedcolormap.is_null() {
        ds_colormap = fixedcolormap;
    } else {
        let mut index = (distance >> LIGHTZSHIFT) as u32;
        if index >= MAXLIGHTZ as u32 {
            index = MAXLIGHTZ as u32 - 1;
        }
        ds_colormap = *planezlight.add(index as usize);
    }

    ds_y = y;
    ds_x1 = x1;
    ds_x2 = x2;

    // high or low detail
    spanfunc();
}

/// At begining of frame.
pub unsafe fn R_ClearPlanes() {
    // opening / clipping determination
    for i in 0..viewwidth as usize {
        floorclip[i] = viewheight as i16;
        ceilingclip[i] = -1;
    }

    lastvisplane = &raw mut visplanes[0];
    lastopening = &raw mut openings[0];

    // texture calculation
    cachedheight = [0; SCREENHEIGHT as usize];

    // left to right mapping
    let angle = (viewangle.wrapping_sub(ANG90)) >> ANGLETOFINESHIFT;

    // scale will be unit scale at SCREENWIDTH/2 distance
    basexscale = FixedDiv(finecosine[angle as usize], centerxfrac);
    baseyscale = -FixedDiv(finesine[angle as usize], centerxfrac);
}

pub unsafe fn R_FindPlane(mut height: fixed_t, picnum: i32, mut lightlevel: i32) -> *mut visplane_t {
    if picnum == skyflatnum {
        height = 0; // all skys map together
        lightlevel = 0;
    }

    let mut check = &raw mut visplanes[0];
    while check < lastvisplane {
        if height == (*check).height && picnum == (*check).picnum && lightlevel == (*check).lightlevel {
            break;
        }
        check = check.add(1);
    }

    if check < lastvisplane {
        return check;
    }

    if lastvisplane.offset_from(&raw const visplanes[0]) as usize == MAXVISPLANES {
        I_Error!("R_FindPlane: no more visplanes");
    }

    lastvisplane = lastvisplane.add(1);

    (*check).height = height;
    (*check).picnum = picnum;
    (*check).lightlevel = lightlevel;
    (*check).minx = SCREENWIDTH;
    (*check).maxx = -1;

    (*check).top = [0xff; SCREENWIDTH as usize];

    check
}

pub unsafe fn R_CheckPlane(mut pl: *mut visplane_t, start: i32, stop: i32) -> *mut visplane_t {
    let (intrl, unionl) = if start < (*pl).minx { ((*pl).minx, start) } else { (start, (*pl).minx) };
    let (intrh, unionh) = if stop > (*pl).maxx { ((*pl).maxx, stop) } else { (stop, (*pl).maxx) };

    let mut x = intrl;
    while x <= intrh {
        if (*pl).top[x as usize] != 0xff {
            break;
        }
        x += 1;
    }

    if x > intrh {
        (*pl).minx = unionl;
        (*pl).maxx = unionh;
        // use the same one
        return pl;
    }

    // The C code has no overflow check here and silently scribbles past
    // the visplanes array; fail loudly instead.
    if lastvisplane.offset_from(&raw const visplanes[0]) as usize == MAXVISPLANES {
        I_Error!("R_CheckPlane: no more visplanes");
    }

    // make a new visplane
    (*lastvisplane).height = (*pl).height;
    (*lastvisplane).picnum = (*pl).picnum;
    (*lastvisplane).lightlevel = (*pl).lightlevel;

    pl = lastvisplane;
    lastvisplane = lastvisplane.add(1);
    (*pl).minx = start;
    (*pl).maxx = stop;

    (*pl).top = [0xff; SCREENWIDTH as usize];

    pl
}

pub unsafe fn R_MakeSpans(x: i32, mut t1: i32, mut b1: i32, mut t2: i32, mut b2: i32) {
    while t1 < t2 && t1 <= b1 {
        R_MapPlane(t1, spanstart[t1 as usize], x - 1);
        t1 += 1;
    }
    while b1 > b2 && b1 >= t1 {
        R_MapPlane(b1, spanstart[b1 as usize], x - 1);
        b1 -= 1;
    }
    while t2 < t1 && t2 <= b2 {
        spanstart[t2 as usize] = x;
        t2 += 1;
    }
    while b2 > b1 && b2 >= t2 {
        spanstart[b2 as usize] = x;
        b2 -= 1;
    }
}

/// At the end of each frame.
pub unsafe fn R_DrawPlanes() {
    let base = &raw const drawsegs[0];
    if ds_p.offset_from(base) as usize > MAXDRAWSEGS {
        I_Error!("R_DrawPlanes: drawsegs overflow ({})", ds_p.offset_from(base));
    }
    if lastvisplane.offset_from(&raw const visplanes[0]) as usize > MAXVISPLANES {
        I_Error!("R_DrawPlanes: visplane overflow ({})", lastvisplane.offset_from(&raw const visplanes[0]));
    }
    if lastopening.offset_from(&raw const openings[0]) as usize > MAXOPENINGS {
        I_Error!("R_DrawPlanes: opening overflow ({})", lastopening.offset_from(&raw const openings[0]));
    }

    let mut pl = &raw mut visplanes[0];
    while pl < lastvisplane {
        let next = pl.add(1);
        if (*pl).minx > (*pl).maxx {
            pl = next;
            continue;
        }

        // sky flat
        if (*pl).picnum == skyflatnum {
            dc_iscale = pspriteiscale >> detailshift;

            // Sky is allways drawn full bright, i.e. colormaps[0] is used.
            // Because of this hack, sky is not affected by INVUL inverse
            // mapping.
            dc_colormap = colormaps;
            dc_texturemid = skytexturemid;
            for x in (*pl).minx..=(*pl).maxx {
                dc_yl = (*pl).top[x as usize] as i32;
                dc_yh = (*pl).bottom[x as usize] as i32;

                if dc_yl <= dc_yh {
                    let angle = (viewangle.wrapping_add(xtoviewangle[x as usize])) >> ANGLETOSKYSHIFT;
                    dc_x = x;
                    dc_source = R_GetColumn(skytexture, angle as i32);
                    colfunc();
                }
            }
            pl = next;
            continue;
        }

        // regular flat
        ds_source = W_CacheLumpNum(firstflat + *flattranslation.add((*pl).picnum as usize), PU_STATIC) as *mut u8;

        planeheight = abs((*pl).height - viewz);
        let light = (((*pl).lightlevel >> LIGHTSEGSHIFT) + extralight).clamp(0, LIGHTLEVELS as i32 - 1);

        planezlight = zlight[light as usize].as_mut_ptr();

        *visplane_t::top_at(pl, (*pl).maxx + 1) = 0xff;
        *visplane_t::top_at(pl, (*pl).minx - 1) = 0xff;

        let stop = (*pl).maxx + 1;

        for x in (*pl).minx..=stop {
            R_MakeSpans(
                x,
                *visplane_t::top_at(pl, x - 1) as i32,
                *visplane_t::bottom_at(pl, x - 1) as i32,
                *visplane_t::top_at(pl, x) as i32,
                *visplane_t::bottom_at(pl, x) as i32,
            );
        }

        Z_ChangeTag(ds_source, PU_CACHE);
        pl = next;
    }
}
