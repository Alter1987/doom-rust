//! r_main.c: rendering main loop and setup functions, utility functions
//! (BSP, geometry, trigonometry).

use crate::*;
use core::ptr::null_mut;

/// Fineangles in the SCREENWIDTH wide window.
const FIELDOFVIEW: i32 = 2048;

pub static mut viewangleoffset: i32 = 0;

/// increment every time a check is made
pub static mut validcount: i32 = 1;

pub static mut fixedcolormap: *mut lighttable_t = null_mut();

pub static mut centerx: i32 = 0;
pub static mut centery: i32 = 0;
pub static mut centerxfrac: fixed_t = 0;
pub static mut centeryfrac: fixed_t = 0;
pub static mut projection: fixed_t = 0;

/// just for profiling purposes
pub static mut framecount: i32 = 0;
pub static mut sscount: i32 = 0;
pub static mut linecount: i32 = 0;
pub static mut loopcount: i32 = 0;

pub static mut viewx: fixed_t = 0;
pub static mut viewy: fixed_t = 0;
pub static mut viewz: fixed_t = 0;
pub static mut viewangle: angle_t = 0;
pub static mut viewcos: fixed_t = 0;
pub static mut viewsin: fixed_t = 0;
pub static mut viewplayer: *mut player_t = null_mut();

/// 0 = high, 1 = low
pub static mut detailshift: i32 = 0;

/// precalculated math tables
pub static mut clipangle: angle_t = 0;

/// The viewangletox[viewangle + FINEANGLES/4] lookup maps the visible view
/// angles to screen X coordinates, flattening the arc to a flat projection
/// plane. There will be many angles mapped to the same X.
pub static mut viewangletox: [i32; (FINEANGLES / 2) as usize] = [0; (FINEANGLES / 2) as usize];

/// The xtoviewangleangle[] table maps a screen pixel to the lowest
/// viewangle that maps back to x ranges from clipangle to -clipangle.
pub static mut xtoviewangle: [angle_t; (SCREENWIDTH + 1) as usize] = [0; (SCREENWIDTH + 1) as usize];

pub static mut scalelight: [[*mut lighttable_t; MAXLIGHTSCALE]; LIGHTLEVELS] =
    [[null_mut(); MAXLIGHTSCALE]; LIGHTLEVELS];
pub static mut scalelightfixed: [*mut lighttable_t; MAXLIGHTSCALE] = [null_mut(); MAXLIGHTSCALE];
pub static mut zlight: [[*mut lighttable_t; MAXLIGHTZ]; LIGHTLEVELS] = [[null_mut(); MAXLIGHTZ]; LIGHTLEVELS];

/// bumped light from gun blasts
pub static mut extralight: i32 = 0;

pub static mut colfunc: unsafe fn() = R_DrawColumn;
pub static mut basecolfunc: unsafe fn() = R_DrawColumn;
pub static mut fuzzcolfunc: unsafe fn() = R_DrawFuzzColumn;
pub static mut transcolfunc: unsafe fn() = R_DrawTranslatedColumn;
pub static mut spanfunc: unsafe fn() = R_DrawSpan;

/// Expand a given bbox so that it encloses a given point.
pub unsafe fn R_AddPointToBox(x: i32, y: i32, box_: *mut fixed_t) {
    if x < *box_.add(BOXLEFT) {
        *box_.add(BOXLEFT) = x;
    }
    if x > *box_.add(BOXRIGHT) {
        *box_.add(BOXRIGHT) = x;
    }
    if y < *box_.add(BOXBOTTOM) {
        *box_.add(BOXBOTTOM) = y;
    }
    if y > *box_.add(BOXTOP) {
        *box_.add(BOXTOP) = y;
    }
}

/// Traverse BSP (sub) tree, check point against partition plane.
/// Returns side 0 (front) or 1 (back).
pub unsafe fn R_PointOnSide(x: fixed_t, y: fixed_t, node: *const node_t) -> i32 {
    let n = &*node;
    if n.dx == 0 {
        if x <= n.x {
            return (n.dy > 0) as i32;
        }
        return (n.dy < 0) as i32;
    }
    if n.dy == 0 {
        if y <= n.y {
            return (n.dx < 0) as i32;
        }
        return (n.dx > 0) as i32;
    }
    let dx = x - n.x;
    let dy = y - n.y;

    // Try to quickly decide by looking at sign bits.
    if ((n.dy ^ n.dx ^ dx ^ dy) as u32) & 0x80000000 != 0 {
        if ((n.dy ^ dx) as u32) & 0x80000000 != 0 {
            // (left is negative)
            return 1;
        }
        return 0;
    }
    let left = FixedMul(n.dy >> FRACBITS, dx);
    let right = FixedMul(dy, n.dx >> FRACBITS);
    if right < left {
        // front side
        return 0;
    }
    // back side
    1
}

pub unsafe fn R_PointOnSegSide(x: fixed_t, y: fixed_t, line: *const seg_t) -> i32 {
    let lx = (*(*line).v1).x;
    let ly = (*(*line).v1).y;
    let ldx = (*(*line).v2).x - lx;
    let ldy = (*(*line).v2).y - ly;

    if ldx == 0 {
        if x <= lx {
            return (ldy > 0) as i32;
        }
        return (ldy < 0) as i32;
    }
    if ldy == 0 {
        if y <= ly {
            return (ldx < 0) as i32;
        }
        return (ldx > 0) as i32;
    }
    let dx = x - lx;
    let dy = y - ly;

    // Try to quickly decide by looking at sign bits.
    if ((ldy ^ ldx ^ dx ^ dy) as u32) & 0x80000000 != 0 {
        if ((ldy ^ dx) as u32) & 0x80000000 != 0 {
            // (left is negative)
            return 1;
        }
        return 0;
    }
    let left = FixedMul(ldy >> FRACBITS, dx);
    let right = FixedMul(dy, ldx >> FRACBITS);
    if right < left {
        // front side
        return 0;
    }
    // back side
    1
}

/// To get a global angle from cartesian coordinates, the coordinates are
/// flipped until they are in the first octant of the coordinate system,
/// then the y (<=x) is scaled and divided by x to get a tangent (slope)
/// value which is looked up in the tantoangle[] table.
pub unsafe fn R_PointToAngle(mut x: fixed_t, mut y: fixed_t) -> angle_t {
    x -= viewx;
    y -= viewy;

    if x == 0 && y == 0 {
        return 0;
    }
    let t = |n: i32, d: i32| tantoangle[SlopeDiv(n as u32, d as u32) as usize];

    if x >= 0 {
        // x >=0
        if y >= 0 {
            // y>= 0
            if x > y {
                // octant 0
                t(y, x)
            } else {
                // octant 1
                (ANG90 - 1).wrapping_sub(t(x, y))
            }
        } else {
            // y<0
            y = -y;
            if x > y {
                // octant 8
                t(y, x).wrapping_neg()
            } else {
                // octant 7
                ANG270.wrapping_add(t(x, y))
            }
        }
    } else {
        // x<0
        x = -x;
        if y >= 0 {
            // y>= 0
            if x > y {
                // octant 3
                (ANG180 - 1).wrapping_sub(t(y, x))
            } else {
                // octant 2
                ANG90.wrapping_add(t(x, y))
            }
        } else {
            // y<0
            y = -y;
            if x > y {
                // octant 4
                ANG180.wrapping_add(t(y, x))
            } else {
                // octant 5
                (ANG270 - 1).wrapping_sub(t(x, y))
            }
        }
    }
}

pub unsafe fn R_PointToAngle2(x1: fixed_t, y1: fixed_t, x2: fixed_t, y2: fixed_t) -> angle_t {
    viewx = x1;
    viewy = y1;
    R_PointToAngle(x2, y2)
}

pub unsafe fn R_PointToDist(x: fixed_t, y: fixed_t) -> fixed_t {
    let mut dx = abs(x - viewx);
    let mut dy = abs(y - viewy);
    if dy > dx {
        core::mem::swap(&mut dx, &mut dy);
    }
    let angle = (tantoangle[(FixedDiv(dy, dx) >> DBITS) as usize].wrapping_add(ANG90)) >> ANGLETOFINESHIFT;

    // use as cosine
    FixedDiv(dx, finesine[angle as usize])
}

pub unsafe fn R_InitPointToAngle() {
    // UNUSED - now getting from tables.c
}

/// Returns the texture mapping scale for the current line (horizontal span)
/// at the given angle. rw_distance must be calculated first.
pub unsafe fn R_ScaleFromGlobalAngle(visangle: angle_t) -> fixed_t {
    let anglea = ANG90.wrapping_add(visangle.wrapping_sub(viewangle));
    let angleb = ANG90.wrapping_add(visangle.wrapping_sub(rw_normalangle));

    // both sines are allways positive
    let sinea = finesine[(anglea >> ANGLETOFINESHIFT) as usize];
    let sineb = finesine[(angleb >> ANGLETOFINESHIFT) as usize];
    let num = FixedMul(projection, sineb) << detailshift;
    let den = FixedMul(rw_distance, sinea);

    if den > num >> 16 {
        let mut scale = FixedDiv(num, den);
        if scale > 64 * FRACUNIT {
            scale = 64 * FRACUNIT;
        } else if scale < 256 {
            scale = 256;
        }
        scale
    } else {
        64 * FRACUNIT
    }
}

pub unsafe fn R_InitTables() {
    // UNUSED: now getting from tables.c
}

pub unsafe fn R_InitTextureMapping() {
    // Use tangent table to generate viewangletox:
    //  viewangletox will give the next greatest x after the view angle.
    //
    // Calc focallength so FIELDOFVIEW angles covers SCREENWIDTH.
    let focallength = FixedDiv(centerxfrac, finetangent[(FINEANGLES / 4 + FIELDOFVIEW / 2) as usize]);

    for i in 0..(FINEANGLES / 2) as usize {
        let t = if finetangent[i] > FRACUNIT * 2 {
            -1
        } else if finetangent[i] < -FRACUNIT * 2 {
            viewwidth + 1
        } else {
            let mut t = FixedMul(finetangent[i], focallength);
            t = (centerxfrac - t + FRACUNIT - 1) >> FRACBITS;
            t.clamp(-1, viewwidth + 1)
        };
        viewangletox[i] = t;
    }

    // Scan viewangletox[] to generate xtoviewangle[]:
    //  xtoviewangle will give the smallest view angle that maps to x.
    for x in 0..=viewwidth {
        let mut i = 0;
        while viewangletox[i] > x {
            i += 1;
        }
        xtoviewangle[x as usize] = ((i as u32) << ANGLETOFINESHIFT).wrapping_sub(ANG90);
    }

    // Take out the fencepost cases from viewangletox.
    for i in 0..(FINEANGLES / 2) as usize {
        if viewangletox[i] == -1 {
            viewangletox[i] = 0;
        } else if viewangletox[i] == viewwidth + 1 {
            viewangletox[i] = viewwidth;
        }
    }
    clipangle = xtoviewangle[0];
}

/// Only inits the zlight table, because the scalelight table changes with
/// view size.
const DISTMAP: i32 = 2;

pub unsafe fn R_InitLightTables() {
    // Calculate the light levels to use for each level / distance combination.
    for i in 0..LIGHTLEVELS as i32 {
        let smap = ((LIGHTLEVELS as i32 - 1 - i) * 2) * NUMCOLORMAPS / LIGHTLEVELS as i32;
        for j in 0..MAXLIGHTZ as i32 {
            let mut scale = FixedDiv(SCREENWIDTH / 2 * FRACUNIT, (j + 1) << LIGHTZSHIFT);
            scale >>= LIGHTSCALESHIFT;
            let level = (smap - scale / DISTMAP).clamp(0, NUMCOLORMAPS - 1);
            zlight[i as usize][j as usize] = colormaps.add((level * 256) as usize);
        }
    }
}

pub static mut setsizeneeded: boolean = false;
pub static mut setblocks: i32 = 0;
pub static mut setdetail: i32 = 0;

/// Do not really change anything here, because it might be in the middle
/// of a refresh. The change will take effect next refresh.
pub unsafe fn R_SetViewSize(blocks: i32, detail: i32) {
    setsizeneeded = true;
    setblocks = blocks;
    setdetail = detail;
}

pub unsafe fn R_ExecuteSetViewSize() {
    setsizeneeded = false;

    if setblocks == 11 {
        scaledviewwidth = SCREENWIDTH;
        viewheight = SCREENHEIGHT;
    } else {
        scaledviewwidth = setblocks * 32;
        viewheight = (setblocks * 168 / 10) & !7;
    }

    detailshift = setdetail;
    viewwidth = scaledviewwidth >> detailshift;

    centery = viewheight / 2;
    centerx = viewwidth / 2;
    centerxfrac = centerx << FRACBITS;
    centeryfrac = centery << FRACBITS;
    projection = centerxfrac;

    if detailshift == 0 {
        colfunc = R_DrawColumn;
        basecolfunc = R_DrawColumn;
        fuzzcolfunc = R_DrawFuzzColumn;
        transcolfunc = R_DrawTranslatedColumn;
        spanfunc = R_DrawSpan;
    } else {
        colfunc = R_DrawColumnLow;
        basecolfunc = R_DrawColumnLow;
        fuzzcolfunc = R_DrawFuzzColumn;
        transcolfunc = R_DrawTranslatedColumn;
        spanfunc = R_DrawSpanLow;
    }

    R_InitBuffer(scaledviewwidth, viewheight);
    R_InitTextureMapping();

    // psprite scales
    pspritescale = FRACUNIT * viewwidth / SCREENWIDTH;
    pspriteiscale = FRACUNIT * SCREENWIDTH / viewwidth;

    // thing clipping
    for i in 0..viewwidth as usize {
        screenheightarray[i] = viewheight as i16;
    }

    // planes
    for i in 0..viewheight {
        let mut dy = ((i - viewheight / 2) << FRACBITS) + FRACUNIT / 2;
        dy = abs(dy);
        yslope[i as usize] = FixedDiv((viewwidth << detailshift) / 2 * FRACUNIT, dy);
    }

    for i in 0..viewwidth as usize {
        let cosadj = abs(finecosine[(xtoviewangle[i] >> ANGLETOFINESHIFT) as usize]);
        distscale[i] = FixedDiv(FRACUNIT, cosadj);
    }

    // Calculate the light levels to use for each level / scale combination.
    for i in 0..LIGHTLEVELS as i32 {
        let smap = ((LIGHTLEVELS as i32 - 1 - i) * 2) * NUMCOLORMAPS / LIGHTLEVELS as i32;
        for j in 0..MAXLIGHTSCALE as i32 {
            let level = (smap - j * SCREENWIDTH / (viewwidth << detailshift) / DISTMAP).clamp(0, NUMCOLORMAPS - 1);
            scalelight[i as usize][j as usize] = colormaps.add((level * 256) as usize);
        }
    }
}

pub unsafe fn R_Init() {
    R_InitData();
    print!("\nR_InitData");
    R_InitPointToAngle();
    print!("\nR_InitPointToAngle");
    R_InitTables();
    // viewwidth / viewheight / detailLevel are set by the defaults
    print!("\nR_InitTables");

    R_SetViewSize(screenblocks, detailLevel);
    R_InitPlanes();
    print!("\nR_InitPlanes");
    R_InitLightTables();
    print!("\nR_InitLightTables");
    R_InitSkyMap();
    print!("\nR_InitSkyMap");
    R_InitTranslationTables();
    print!("\nR_InitTranslationsTables");

    framecount = 0;
}

pub unsafe fn R_PointInSubsector(x: fixed_t, y: fixed_t) -> *mut subsector_t {
    // single subsector is a special case
    if numnodes == 0 {
        return subsectors;
    }
    let mut nodenum = numnodes - 1;
    while nodenum & NF_SUBSECTOR == 0 {
        let node = nodes.add(nodenum as usize);
        let side = R_PointOnSide(x, y, node);
        nodenum = (*node).children[side as usize] as i32;
    }
    subsectors.add((nodenum & !NF_SUBSECTOR) as usize)
}

pub unsafe fn R_SetupFrame(player: *mut player_t) {
    viewplayer = player;
    viewx = (*(*player).mo).x;
    viewy = (*(*player).mo).y;
    viewangle = (*(*player).mo).angle.wrapping_add(viewangleoffset as u32);
    extralight = (*player).extralight;

    viewz = (*player).viewz;

    viewsin = finesine[(viewangle >> ANGLETOFINESHIFT) as usize];
    viewcos = finecosine[(viewangle >> ANGLETOFINESHIFT) as usize];

    sscount = 0;

    if (*player).fixedcolormap != 0 {
        fixedcolormap = colormaps.add(((*player).fixedcolormap * 256) as usize);
        walllights = (&raw mut scalelightfixed) as *mut *mut lighttable_t;
        for i in 0..MAXLIGHTSCALE {
            scalelightfixed[i] = fixedcolormap;
        }
    } else {
        fixedcolormap = null_mut();
    }

    framecount += 1;
    validcount += 1;
}

pub unsafe fn R_RenderPlayerView(player: *mut player_t) {
    R_SetupFrame(player);

    // Clear buffers.
    R_ClearClipSegs();
    R_ClearDrawSegs();
    R_ClearPlanes();
    R_ClearSprites();

    // check for new console commands.
    NetUpdate();

    // The head node is the last node output.
    R_RenderBSPNode(numnodes - 1);

    // Check for new console commands.
    NetUpdate();

    R_DrawPlanes();

    // Check for new console commands.
    NetUpdate();

    R_DrawMasked();

    // Check for new console commands.
    NetUpdate();
}
