//! p_maputl.c: movement/collision utility functions, blockmap iterators,
//! and intercept traversal.

use crate::*;
use core::ptr::null_mut;

/// Gives an estimation of distance (not exact).
pub fn P_AproxDistance(dx: fixed_t, dy: fixed_t) -> fixed_t {
    let dx = abs(dx);
    let dy = abs(dy);
    if dx < dy {
        return dx + dy - (dx >> 1);
    }
    dx + dy - (dy >> 1)
}

/// Returns 0 or 1.
pub unsafe fn P_PointOnLineSide(x: fixed_t, y: fixed_t, line: *mut line_t) -> i32 {
    if (*line).dx == 0 {
        if x <= (*(*line).v1).x {
            return ((*line).dy > 0) as i32;
        }
        return ((*line).dy < 0) as i32;
    }
    if (*line).dy == 0 {
        if y <= (*(*line).v1).y {
            return ((*line).dx < 0) as i32;
        }
        return ((*line).dx > 0) as i32;
    }
    let dx = x - (*(*line).v1).x;
    let dy = y - (*(*line).v1).y;
    let left = FixedMul((*line).dy >> FRACBITS, dx);
    let right = FixedMul(dy, (*line).dx >> FRACBITS);
    if right < left {
        return 0; // front side
    }
    1 // back side
}

/// Considers the line to be infinite. Returns side 0 or 1, -1 if box
/// crosses the line.
pub unsafe fn P_BoxOnLineSide(tmbox: *mut fixed_t, ld: *mut line_t) -> i32 {
    let (mut p1, mut p2);
    let b = |i: usize| *tmbox.add(i);
    match (*ld).slopetype {
        ST_HORIZONTAL => {
            p1 = (b(BOXTOP) > (*(*ld).v1).y) as i32;
            p2 = (b(BOXBOTTOM) > (*(*ld).v1).y) as i32;
            if (*ld).dx < 0 {
                p1 ^= 1;
                p2 ^= 1;
            }
        }
        ST_VERTICAL => {
            p1 = (b(BOXRIGHT) < (*(*ld).v1).x) as i32;
            p2 = (b(BOXLEFT) < (*(*ld).v1).x) as i32;
            if (*ld).dy < 0 {
                p1 ^= 1;
                p2 ^= 1;
            }
        }
        ST_POSITIVE => {
            p1 = P_PointOnLineSide(b(BOXLEFT), b(BOXTOP), ld);
            p2 = P_PointOnLineSide(b(BOXRIGHT), b(BOXBOTTOM), ld);
        }
        _ => {
            p1 = P_PointOnLineSide(b(BOXRIGHT), b(BOXTOP), ld);
            p2 = P_PointOnLineSide(b(BOXLEFT), b(BOXBOTTOM), ld);
        }
    }
    if p1 == p2 {
        return p1;
    }
    -1
}

/// Returns 0 or 1.
pub unsafe fn P_PointOnDivlineSide(x: fixed_t, y: fixed_t, line: *const divline_t) -> i32 {
    if (*line).dx == 0 {
        if x <= (*line).x {
            return ((*line).dy > 0) as i32;
        }
        return ((*line).dy < 0) as i32;
    }
    if (*line).dy == 0 {
        if y <= (*line).y {
            return ((*line).dx < 0) as i32;
        }
        return ((*line).dx > 0) as i32;
    }
    let dx = x - (*line).x;
    let dy = y - (*line).y;

    // try to quickly decide by looking at sign bits
    if (((*line).dy ^ (*line).dx ^ dx ^ dy) as u32) & 0x80000000 != 0 {
        if (((*line).dy ^ dx) as u32) & 0x80000000 != 0 {
            return 1; // (left is negative)
        }
        return 0;
    }
    let left = FixedMul((*line).dy >> 8, dx >> 8);
    let right = FixedMul(dy >> 8, (*line).dx >> 8);
    if right < left {
        return 0; // front side
    }
    1 // back side
}

pub unsafe fn P_MakeDivline(li: *mut line_t, dl: *mut divline_t) {
    (*dl).x = (*(*li).v1).x;
    (*dl).y = (*(*li).v1).y;
    (*dl).dx = (*li).dx;
    (*dl).dy = (*li).dy;
}

/// Returns the fractional intercept point along the first divline.
pub unsafe fn P_InterceptVector(v2: *const divline_t, v1: *const divline_t) -> fixed_t {
    let den = FixedMul((*v1).dy >> 8, (*v2).dx) - FixedMul((*v1).dx >> 8, (*v2).dy);
    if den == 0 {
        return 0;
    }
    let num = FixedMul(((*v1).x - (*v2).x) >> 8, (*v1).dy) + FixedMul(((*v2).y - (*v1).y) >> 8, (*v1).dx);
    FixedDiv(num, den)
}

pub static mut opentop: fixed_t = 0;
pub static mut openbottom: fixed_t = 0;
pub static mut openrange: fixed_t = 0;
pub static mut lowfloor: fixed_t = 0;

/// Sets opentop and openbottom to the window through a two sided line.
pub unsafe fn P_LineOpening(ld: *mut line_t) {
    if (*ld).sidenum[1] == -1 {
        // single sided line
        openrange = 0;
        return;
    }
    let front = (*ld).frontsector;
    let back = (*ld).backsector;

    opentop = if (*front).ceilingheight < (*back).ceilingheight {
        (*front).ceilingheight
    } else {
        (*back).ceilingheight
    };
    if (*front).floorheight > (*back).floorheight {
        openbottom = (*front).floorheight;
        lowfloor = (*back).floorheight;
    } else {
        openbottom = (*back).floorheight;
        lowfloor = (*front).floorheight;
    }
    openrange = opentop - openbottom;
}

// THING POSITION SETTING

/// Unlinks a thing from block map and sectors.
pub unsafe fn P_UnsetThingPosition(thing: *mut mobj_t) {
    if (*thing).flags & MF_NOSECTOR == 0 {
        // unlink from subsector
        if !(*thing).snext.is_null() {
            (*(*thing).snext).sprev = (*thing).sprev;
        }
        if !(*thing).sprev.is_null() {
            (*(*thing).sprev).snext = (*thing).snext;
        } else {
            (*(*(*thing).subsector).sector).thinglist = (*thing).snext;
        }
    }
    if (*thing).flags & MF_NOBLOCKMAP == 0 {
        // unlink from block map
        if !(*thing).bnext.is_null() {
            (*(*thing).bnext).bprev = (*thing).bprev;
        }
        if !(*thing).bprev.is_null() {
            (*(*thing).bprev).bnext = (*thing).bnext;
        } else {
            let blockx = ((*thing).x - bmaporgx) >> MAPBLOCKSHIFT;
            let blocky = ((*thing).y - bmaporgy) >> MAPBLOCKSHIFT;
            if blockx >= 0 && blockx < bmapwidth && blocky >= 0 && blocky < bmapheight {
                *blocklinks.add((blocky * bmapwidth + blockx) as usize) = (*thing).bnext;
            }
        }
    }
}

/// Links a thing into both a block and a subsector based on it's x y.
/// Sets thing->subsector properly.
pub unsafe fn P_SetThingPosition(thing: *mut mobj_t) {
    // link into subsector
    let ss = R_PointInSubsector((*thing).x, (*thing).y);
    (*thing).subsector = ss;

    if (*thing).flags & MF_NOSECTOR == 0 {
        // invisible things don't go into the sector links
        let sec = (*ss).sector;
        (*thing).sprev = null_mut();
        (*thing).snext = (*sec).thinglist;
        if !(*sec).thinglist.is_null() {
            (*(*sec).thinglist).sprev = thing;
        }
        (*sec).thinglist = thing;
    }

    // link into blockmap
    if (*thing).flags & MF_NOBLOCKMAP == 0 {
        let blockx = ((*thing).x - bmaporgx) >> MAPBLOCKSHIFT;
        let blocky = ((*thing).y - bmaporgy) >> MAPBLOCKSHIFT;
        if blockx >= 0 && blockx < bmapwidth && blocky >= 0 && blocky < bmapheight {
            let link = blocklinks.add((blocky * bmapwidth + blockx) as usize);
            (*thing).bprev = null_mut();
            (*thing).bnext = *link;
            if !(*link).is_null() {
                (**link).bprev = thing;
            }
            *link = thing;
        } else {
            // thing is off the map
            (*thing).bnext = null_mut();
            (*thing).bprev = null_mut();
        }
    }
}

// BLOCK MAP ITERATORS

/// The validcount flags are used to avoid checking lines that are marked
/// in multiple mapblocks, so increment validcount before the first call.
pub unsafe fn P_BlockLinesIterator(x: i32, y: i32, func: unsafe fn(*mut line_t) -> boolean) -> boolean {
    if x < 0 || y < 0 || x >= bmapwidth || y >= bmapheight {
        return true;
    }
    let offset = *blockmap.add((y * bmapwidth + x) as usize) as u16 as usize;
    let mut list = blockmaplump.add(offset);
    while *list != -1 {
        let ld = lines.add(*list as u16 as usize);
        if (*ld).validcount == validcount {
            list = list.add(1);
            continue; // line has already been checked
        }
        (*ld).validcount = validcount;
        if !func(ld) {
            return false;
        }
        list = list.add(1);
    }
    true // everything was checked
}

pub unsafe fn P_BlockThingsIterator(x: i32, y: i32, func: unsafe fn(*mut mobj_t) -> boolean) -> boolean {
    if x < 0 || y < 0 || x >= bmapwidth || y >= bmapheight {
        return true;
    }
    let mut mobj = *blocklinks.add((y * bmapwidth + x) as usize);
    while !mobj.is_null() {
        if !func(mobj) {
            return false;
        }
        mobj = (*mobj).bnext;
    }
    true
}

// INTERCEPT ROUTINES
pub static mut intercepts: [intercept_t; MAXINTERCEPTS] = [zeroed(); MAXINTERCEPTS];
pub static mut intercept_p: *mut intercept_t = null_mut();
pub static mut trace: divline_t = divline_t { x: 0, y: 0, dx: 0, dy: 0 };
pub static mut earlyout: boolean = false;
pub static mut ptflags: i32 = 0;

/// Looks for lines in the given block that intercept the given trace to
/// add to the intercepts list.
pub unsafe fn PIT_AddLineIntercepts(ld: *mut line_t) -> boolean {
    let (s1, s2);
    // avoid precision problems with two routines
    if trace.dx > FRACUNIT * 16 || trace.dy > FRACUNIT * 16 || trace.dx < -FRACUNIT * 16 || trace.dy < -FRACUNIT * 16 {
        s1 = P_PointOnDivlineSide((*(*ld).v1).x, (*(*ld).v1).y, &raw const trace);
        s2 = P_PointOnDivlineSide((*(*ld).v2).x, (*(*ld).v2).y, &raw const trace);
    } else {
        s1 = P_PointOnLineSide(trace.x, trace.y, ld);
        s2 = P_PointOnLineSide(trace.x + trace.dx, trace.y + trace.dy, ld);
    }
    if s1 == s2 {
        return true; // line isn't crossed
    }

    // hit the line
    let mut dl = divline_t { x: 0, y: 0, dx: 0, dy: 0 };
    P_MakeDivline(ld, &mut dl);
    let frac = P_InterceptVector(&raw const trace, &dl);
    if frac < 0 {
        return true; // behind source
    }

    // try to early out the check
    if earlyout && frac < FRACUNIT && (*ld).backsector.is_null() {
        return false; // stop checking
    }

    (*intercept_p).frac = frac;
    (*intercept_p).isaline = true;
    (*intercept_p).d.line = ld;
    intercept_p = intercept_p.add(1);
    true // continue
}

pub unsafe fn PIT_AddThingIntercepts(thing: *mut mobj_t) -> boolean {
    let tracepositive = (trace.dx ^ trace.dy) > 0;
    let (x1, y1, x2, y2);
    // check a corner to corner crossection for hit
    if tracepositive {
        x1 = (*thing).x - (*thing).radius;
        y1 = (*thing).y + (*thing).radius;
        x2 = (*thing).x + (*thing).radius;
        y2 = (*thing).y - (*thing).radius;
    } else {
        x1 = (*thing).x - (*thing).radius;
        y1 = (*thing).y - (*thing).radius;
        x2 = (*thing).x + (*thing).radius;
        y2 = (*thing).y + (*thing).radius;
    }

    let s1 = P_PointOnDivlineSide(x1, y1, &raw const trace);
    let s2 = P_PointOnDivlineSide(x2, y2, &raw const trace);
    if s1 == s2 {
        return true; // line isn't crossed
    }

    let dl = divline_t { x: x1, y: y1, dx: x2 - x1, dy: y2 - y1 };
    let frac = P_InterceptVector(&raw const trace, &dl);
    if frac < 0 {
        return true; // behind source
    }

    (*intercept_p).frac = frac;
    (*intercept_p).isaline = false;
    (*intercept_p).d.thing = thing;
    intercept_p = intercept_p.add(1);
    true // keep going
}

/// Returns true if the traverser function returns true for all lines.
pub unsafe fn P_TraverseIntercepts(func: traverser_t, maxfrac: fixed_t) -> boolean {
    let base = &raw mut intercepts[0];
    let mut count = intercept_p.offset_from(base);
    let mut in_: *mut intercept_t = null_mut();

    while count > 0 {
        count -= 1;
        let mut dist = MAXINT;
        let mut scan = base;
        while scan < intercept_p {
            if (*scan).frac < dist {
                dist = (*scan).frac;
                in_ = scan;
            }
            scan = scan.add(1);
        }
        if dist > maxfrac {
            return true; // checked everything in range
        }
        if !func(in_) {
            return false; // don't bother going farther
        }
        (*in_).frac = MAXINT;
    }
    true // everything was traversed
}

/// Traces a line from x1,y1 to x2,y2, calling the traverser function for
/// each. Returns true if the traverser function returns true for all lines.
pub unsafe fn P_PathTraverse(
    mut x1: fixed_t,
    mut y1: fixed_t,
    mut x2: fixed_t,
    mut y2: fixed_t,
    flags: i32,
    trav: traverser_t,
) -> boolean {
    earlyout = flags & PT_EARLYOUT != 0;
    validcount += 1;
    intercept_p = &raw mut intercepts[0];

    if ((x1 - bmaporgx) & (MAPBLOCKSIZE - 1)) == 0 {
        x1 += FRACUNIT; // don't side exactly on a line
    }
    if ((y1 - bmaporgy) & (MAPBLOCKSIZE - 1)) == 0 {
        y1 += FRACUNIT; // don't side exactly on a line
    }

    trace.x = x1;
    trace.y = y1;
    trace.dx = x2 - x1;
    trace.dy = y2 - y1;

    x1 -= bmaporgx;
    y1 -= bmaporgy;
    let xt1 = x1 >> MAPBLOCKSHIFT;
    let yt1 = y1 >> MAPBLOCKSHIFT;

    x2 -= bmaporgx;
    y2 -= bmaporgy;
    let xt2 = x2 >> MAPBLOCKSHIFT;
    let yt2 = y2 >> MAPBLOCKSHIFT;

    let (mapxstep, mut partial, ystep);
    if xt2 > xt1 {
        mapxstep = 1;
        partial = FRACUNIT - ((x1 >> MAPBTOFRAC) & (FRACUNIT - 1));
        ystep = FixedDiv(y2 - y1, abs(x2 - x1));
    } else if xt2 < xt1 {
        mapxstep = -1;
        partial = (x1 >> MAPBTOFRAC) & (FRACUNIT - 1);
        ystep = FixedDiv(y2 - y1, abs(x2 - x1));
    } else {
        mapxstep = 0;
        partial = FRACUNIT;
        ystep = 256 * FRACUNIT;
    }
    let mut yintercept = (y1 >> MAPBTOFRAC) + FixedMul(partial, ystep);

    let (mapystep, xstep);
    if yt2 > yt1 {
        mapystep = 1;
        partial = FRACUNIT - ((y1 >> MAPBTOFRAC) & (FRACUNIT - 1));
        xstep = FixedDiv(x2 - x1, abs(y2 - y1));
    } else if yt2 < yt1 {
        mapystep = -1;
        partial = (y1 >> MAPBTOFRAC) & (FRACUNIT - 1);
        xstep = FixedDiv(x2 - x1, abs(y2 - y1));
    } else {
        mapystep = 0;
        partial = FRACUNIT;
        xstep = 256 * FRACUNIT;
    }
    let mut xintercept = (x1 >> MAPBTOFRAC) + FixedMul(partial, xstep);

    // Step through map blocks. Count is present to prevent a round off
    // error from skipping the break.
    let mut mapx = xt1;
    let mut mapy = yt1;

    for _count in 0..64 {
        if flags & PT_ADDLINES != 0 && !P_BlockLinesIterator(mapx, mapy, PIT_AddLineIntercepts) {
            return false; // early out
        }
        if flags & PT_ADDTHINGS != 0 && !P_BlockThingsIterator(mapx, mapy, PIT_AddThingIntercepts) {
            return false; // early out
        }
        if mapx == xt2 && mapy == yt2 {
            break;
        }
        if (yintercept >> FRACBITS) == mapy {
            yintercept += ystep;
            mapx += mapxstep;
        } else if (xintercept >> FRACBITS) == mapx {
            xintercept += xstep;
            mapy += mapystep;
        }
    }
    // go through the sorted list
    P_TraverseIntercepts(trav, FRACUNIT)
}
