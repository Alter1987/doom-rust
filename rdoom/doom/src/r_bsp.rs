//! r_bsp.c: BSP traversal, handling of LineSegs for rendering. Also
//! r_sky.c (sky map setup).

use crate::*;
use core::ptr::null_mut;

pub static mut curline: *mut seg_t = null_mut();
pub static mut sidedef: *mut side_t = null_mut();
pub static mut linedef: *mut line_t = null_mut();
pub static mut frontsector: *mut sector_t = null_mut();
pub static mut backsector: *mut sector_t = null_mut();

pub static mut drawsegs: [drawseg_t; MAXDRAWSEGS] = [zeroed(); MAXDRAWSEGS];
pub static mut ds_p: *mut drawseg_t = null_mut();

pub unsafe fn R_ClearDrawSegs() {
    ds_p = &raw mut drawsegs[0];
}

/// ClipWallSegment: Clips the given range of columns and includes it in
/// the new clip list.
#[derive(Clone, Copy)]
pub struct cliprange_t {
    pub first: i32,
    pub last: i32,
}

const MAXSEGS: usize = 32;

/// newend is one past the last valid seg
pub static mut newend: *mut cliprange_t = null_mut();
/// Two spare entries: the crunch loop below reads one slot past `newend`,
/// exactly like the C code.
pub static mut solidsegs: [cliprange_t; MAXSEGS + 2] = [cliprange_t { first: 0, last: 0 }; MAXSEGS + 2];

/// Does handle solid walls, e.g. single sided LineDefs (middle texture)
/// that entirely block the view.
pub unsafe fn R_ClipSolidWallSegment(first: i32, last: i32) {
    // Find the first range that touches the range (adjacent pixels are touching).
    let mut start = &raw mut solidsegs[0];
    while (*start).last < first - 1 {
        start = start.add(1);
    }

    if first < (*start).first {
        if last < (*start).first - 1 {
            // Post is entirely visible (above start), so insert a new clippost.
            R_StoreWallRange(first, last);
            let mut next = newend;
            newend = newend.add(1);
            if newend > (&raw mut solidsegs[0]).add(MAXSEGS) {
                I_Error!("R_ClipSolidWallSegment: solidsegs overflow");
            }

            while next != start {
                *next = *next.sub(1);
                next = next.sub(1);
            }
            (*next).first = first;
            (*next).last = last;
            return;
        }

        // There is a fragment above *start.
        R_StoreWallRange(first, (*start).first - 1);
        // Now adjust the clip size.
        (*start).first = first;
    }

    // Bottom contained in start?
    if last <= (*start).last {
        return;
    }

    let mut next = start;
    let mut crunch = false;
    while last >= (*next.add(1)).first - 1 {
        // There is a fragment between two posts.
        R_StoreWallRange((*next).last + 1, (*next.add(1)).first - 1);
        next = next.add(1);

        if last <= (*next).last {
            // Bottom is contained in next. Adjust the clip size.
            (*start).last = (*next).last;
            crunch = true;
            break;
        }
    }

    if !crunch {
        // There is a fragment after *next.
        R_StoreWallRange((*next).last + 1, last);
        // Adjust the clip size.
        (*start).last = last;
    }

    // Remove start+1 to next from the clip list, because start now covers
    // their area.
    // crunch:
    if next == start {
        // Post just extended past the bottom of one post.
        return;
    }

    while next != newend {
        next = next.add(1);
        // Remove a post.
        start = start.add(1);
        *start = *next;
    }
    newend = start.add(1);
}

/// Clips the given range of columns, but does not includes it in the clip
/// list. Does handle windows, e.g. LineDefs with upper and lower texture.
pub unsafe fn R_ClipPassWallSegment(first: i32, last: i32) {
    // Find the first range that touches the range (adjacent pixels are touching).
    let mut start = &raw mut solidsegs[0];
    while (*start).last < first - 1 {
        start = start.add(1);
    }

    if first < (*start).first {
        if last < (*start).first - 1 {
            // Post is entirely visible (above start).
            R_StoreWallRange(first, last);
            return;
        }
        // There is a fragment above *start.
        R_StoreWallRange(first, (*start).first - 1);
    }

    // Bottom contained in start?
    if last <= (*start).last {
        return;
    }

    while last >= (*start.add(1)).first - 1 {
        // There is a fragment between two posts.
        R_StoreWallRange((*start).last + 1, (*start.add(1)).first - 1);
        start = start.add(1);
        if last <= (*start).last {
            return;
        }
    }

    // There is a fragment after *next.
    R_StoreWallRange((*start).last + 1, last);
}

pub unsafe fn R_ClearClipSegs() {
    solidsegs[0].first = -0x7fffffff;
    solidsegs[0].last = -1;
    solidsegs[1].first = viewwidth;
    solidsegs[1].last = 0x7fffffff;
    newend = (&raw mut solidsegs[0]).add(2);
}

/// Clips the given segment and adds any visible pieces to the line list.
pub unsafe fn R_AddLine(line: *mut seg_t) {
    curline = line;

    // OPTIMIZE: quickly reject orthogonal back sides.
    let mut angle1 = R_PointToAngle((*(*line).v1).x, (*(*line).v1).y);
    let mut angle2 = R_PointToAngle((*(*line).v2).x, (*(*line).v2).y);

    // Clip to view edges. OPTIMIZE: make constant out of 2*clipangle (FIELDOFVIEW).
    let span = angle1.wrapping_sub(angle2);

    // Back side? I.e. backface culling?
    if span >= ANG180 {
        return;
    }

    // Global angle needed by segcalc.
    rw_angle1 = angle1 as i32;
    angle1 = angle1.wrapping_sub(viewangle);
    angle2 = angle2.wrapping_sub(viewangle);

    let mut tspan = angle1.wrapping_add(clipangle);
    if tspan > clipangle.wrapping_mul(2) {
        tspan = tspan.wrapping_sub(clipangle.wrapping_mul(2));
        // Totally off the left edge?
        if tspan >= span {
            return;
        }
        angle1 = clipangle;
    }
    tspan = clipangle.wrapping_sub(angle2);
    if tspan > clipangle.wrapping_mul(2) {
        tspan = tspan.wrapping_sub(clipangle.wrapping_mul(2));
        // Totally off the left edge?
        if tspan >= span {
            return;
        }
        angle2 = clipangle.wrapping_neg();
    }

    // The seg is in the view range, but not necessarily visible.
    let angle1 = (angle1.wrapping_add(ANG90)) >> ANGLETOFINESHIFT;
    let angle2 = (angle2.wrapping_add(ANG90)) >> ANGLETOFINESHIFT;
    let x1 = viewangletox[angle1 as usize];
    let x2 = viewangletox[angle2 as usize];

    // Does not cross a pixel?
    if x1 == x2 {
        return;
    }

    backsector = (*line).backsector;

    // Single sided line?
    if backsector.is_null() {
        R_ClipSolidWallSegment(x1, x2 - 1);
        return;
    }

    // Closed door.
    if (*backsector).ceilingheight <= (*frontsector).floorheight
        || (*backsector).floorheight >= (*frontsector).ceilingheight
    {
        R_ClipSolidWallSegment(x1, x2 - 1);
        return;
    }

    // Window.
    if (*backsector).ceilingheight != (*frontsector).ceilingheight
        || (*backsector).floorheight != (*frontsector).floorheight
    {
        R_ClipPassWallSegment(x1, x2 - 1);
        return;
    }

    // Reject empty lines used for triggers and special events. Identical
    // floor and ceiling on both sides, identical light levels on both
    // sides, and no middle texture.
    if (*backsector).ceilingpic == (*frontsector).ceilingpic
        && (*backsector).floorpic == (*frontsector).floorpic
        && (*backsector).lightlevel == (*frontsector).lightlevel
        && (*(*curline).sidedef).midtexture == 0
    {
        return;
    }

    R_ClipPassWallSegment(x1, x2 - 1);
}

static checkcoord: [[usize; 4]; 12] = [
    [3, 0, 2, 1],
    [3, 0, 2, 0],
    [3, 1, 2, 0],
    [0, 0, 0, 0],
    [2, 0, 2, 1],
    [0, 0, 0, 0],
    [3, 1, 3, 0],
    [0, 0, 0, 0],
    [2, 0, 3, 1],
    [2, 1, 3, 1],
    [2, 1, 3, 0],
    [0, 0, 0, 0],
];

/// Checks BSP node/subtree bounding box. Returns true if some part of the
/// bbox might be visible.
pub unsafe fn R_CheckBBox(bspcoord: *const fixed_t) -> boolean {
    let bc = |i: usize| *bspcoord.add(i);

    // Find the corners of the box that define the edges from current
    // viewpoint.
    let boxx = if viewx <= bc(BOXLEFT) {
        0
    } else if viewx < bc(BOXRIGHT) {
        1
    } else {
        2
    };
    let boxy = if viewy >= bc(BOXTOP) {
        0
    } else if viewy > bc(BOXBOTTOM) {
        1
    } else {
        2
    };

    let boxpos = (boxy << 2) + boxx;
    if boxpos == 5 {
        return true;
    }

    let x1 = bc(checkcoord[boxpos][0]);
    let y1 = bc(checkcoord[boxpos][1]);
    let x2 = bc(checkcoord[boxpos][2]);
    let y2 = bc(checkcoord[boxpos][3]);

    // check clip list for an open space
    let mut angle1 = R_PointToAngle(x1, y1).wrapping_sub(viewangle);
    let mut angle2 = R_PointToAngle(x2, y2).wrapping_sub(viewangle);

    let span = angle1.wrapping_sub(angle2);

    // Sitting on a line?
    if span >= ANG180 {
        return true;
    }

    let mut tspan = angle1.wrapping_add(clipangle);
    if tspan > clipangle.wrapping_mul(2) {
        tspan = tspan.wrapping_sub(clipangle.wrapping_mul(2));
        // Totally off the left edge?
        if tspan >= span {
            return false;
        }
        angle1 = clipangle;
    }
    tspan = clipangle.wrapping_sub(angle2);
    if tspan > clipangle.wrapping_mul(2) {
        tspan = tspan.wrapping_sub(clipangle.wrapping_mul(2));
        // Totally off the left edge?
        if tspan >= span {
            return false;
        }
        angle2 = clipangle.wrapping_neg();
    }

    // Find the first clippost that touches the source post (adjacent
    // pixels are touching).
    let angle1 = (angle1.wrapping_add(ANG90)) >> ANGLETOFINESHIFT;
    let angle2 = (angle2.wrapping_add(ANG90)) >> ANGLETOFINESHIFT;
    let sx1 = viewangletox[angle1 as usize];
    let mut sx2 = viewangletox[angle2 as usize];

    // Does not cross a pixel.
    if sx1 == sx2 {
        return false;
    }
    sx2 -= 1;

    let mut start = &raw mut solidsegs[0];
    while (*start).last < sx2 {
        start = start.add(1);
    }

    if sx1 >= (*start).first && sx2 <= (*start).last {
        // The clippost contains the new span.
        return false;
    }
    true
}

/// Determine floor/ceiling planes. Add sprites of things in sector. Draw
/// one or more line segments.
pub unsafe fn R_Subsector(num: i32) {
    if num >= numsubsectors {
        I_Error!("R_Subsector: ss {} with numss = {}", num, numsubsectors);
    }

    sscount += 1;
    let sub = subsectors.add(num as usize);
    frontsector = (*sub).sector;
    let mut count = (*sub).numlines as i32;
    let mut line = segs.add((*sub).firstline as u16 as usize);

    if (*frontsector).floorheight < viewz {
        floorplane = R_FindPlane(
            (*frontsector).floorheight,
            (*frontsector).floorpic as i32,
            (*frontsector).lightlevel as i32,
        );
    } else {
        floorplane = null_mut();
    }

    if (*frontsector).ceilingheight > viewz || (*frontsector).ceilingpic as i32 == skyflatnum {
        ceilingplane = R_FindPlane(
            (*frontsector).ceilingheight,
            (*frontsector).ceilingpic as i32,
            (*frontsector).lightlevel as i32,
        );
    } else {
        ceilingplane = null_mut();
    }

    R_AddSprites(frontsector);

    while count > 0 {
        count -= 1;
        R_AddLine(line);
        line = line.add(1);
    }
}

/// Renders all subsectors below a given node, traversing subtree
/// recursively. Just call with BSP root.
pub unsafe fn R_RenderBSPNode(bspnum: i32) {
    // Found a subsector?
    if bspnum & NF_SUBSECTOR != 0 {
        if bspnum == -1 {
            R_Subsector(0);
        } else {
            R_Subsector(bspnum & !NF_SUBSECTOR);
        }
        return;
    }

    let bsp = nodes.add(bspnum as usize);

    // Decide which side the view point is on.
    let side = R_PointOnSide(viewx, viewy, bsp) as usize;

    // Recursively divide front space.
    R_RenderBSPNode((*bsp).children[side] as i32);

    // Possibly divide back space.
    if R_CheckBBox((*bsp).bbox[side ^ 1].as_ptr()) {
        R_RenderBSPNode((*bsp).children[side ^ 1] as i32);
    }
}

// ------------------------------------------------------------------ r_sky.c
/// sky mapping
pub static mut skyflatnum: i32 = 0;
pub static mut skytexture: i32 = 0;
pub static mut skytexturemid: i32 = 0;

/// Called whenever the view size changes.
pub unsafe fn R_InitSkyMap() {
    skytexturemid = 100 * FRACUNIT;
}
