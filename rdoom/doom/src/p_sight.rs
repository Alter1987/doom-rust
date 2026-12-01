//! p_sight.c: line of sight checking (REJECT + BSP walk).

use crate::*;

pub static mut sightzstart: fixed_t = 0; // eye z of looker
pub static mut topslope: fixed_t = 0;
pub static mut bottomslope: fixed_t = 0; // slopes to top and bottom of target
pub static mut strace: divline_t = divline_t { x: 0, y: 0, dx: 0, dy: 0 }; // from t1 to t2
pub static mut t2x: fixed_t = 0;
pub static mut t2y: fixed_t = 0;
pub static mut sightcounts: [i32; 2] = [0; 2];

/// Returns side 0 (front), 1 (back), or 2 (on).
pub unsafe fn P_DivlineSide(x: fixed_t, y: fixed_t, node: *const divline_t) -> i32 {
    if (*node).dx == 0 {
        if x == (*node).x {
            return 2;
        }
        if x <= (*node).x {
            return ((*node).dy > 0) as i32;
        }
        return ((*node).dy < 0) as i32;
    }
    if (*node).dy == 0 {
        // (sic) the original compares x against node->y here
        if x == (*node).y {
            return 2;
        }
        if y <= (*node).y {
            return ((*node).dx < 0) as i32;
        }
        return ((*node).dx > 0) as i32;
    }
    let dx = x - (*node).x;
    let dy = y - (*node).y;
    let left = ((*node).dy >> FRACBITS) * (dx >> FRACBITS);
    let right = (dy >> FRACBITS) * ((*node).dx >> FRACBITS);
    if right < left {
        return 0; // front side
    }
    if left == right {
        return 2;
    }
    1 // back side
}

/// Returns the fractional intercept point along the first divline.
pub unsafe fn P_InterceptVector2(v2: *const divline_t, v1: *const divline_t) -> fixed_t {
    let den = FixedMul((*v1).dy >> 8, (*v2).dx) - FixedMul((*v1).dx >> 8, (*v2).dy);
    if den == 0 {
        return 0;
    }
    let num = FixedMul(((*v1).x - (*v2).x) >> 8, (*v1).dy) + FixedMul(((*v2).y - (*v1).y) >> 8, (*v1).dx);
    FixedDiv(num, den)
}

/// Returns true if strace crosses the given subsector successfully.
pub unsafe fn P_CrossSubsector(num: i32) -> boolean {
    if num >= numsubsectors {
        I_Error!("P_CrossSubsector: ss {} with numss = {}", num, numsubsectors);
    }
    let sub = subsectors.add(num as usize);

    // check lines
    let mut count = (*sub).numlines as i32;
    let mut seg = segs.add((*sub).firstline as u16 as usize);

    while count != 0 {
        let line = (*seg).linedef;

        // allready checked other side?
        if (*line).validcount == validcount {
            seg = seg.add(1);
            count -= 1;
            continue;
        }
        (*line).validcount = validcount;

        let v1 = (*line).v1;
        let v2 = (*line).v2;
        let s1 = P_DivlineSide((*v1).x, (*v1).y, &raw const strace);
        let s2 = P_DivlineSide((*v2).x, (*v2).y, &raw const strace);

        // line isn't crossed?
        if s1 == s2 {
            seg = seg.add(1);
            count -= 1;
            continue;
        }

        let divl = divline_t { x: (*v1).x, y: (*v1).y, dx: (*v2).x - (*v1).x, dy: (*v2).y - (*v1).y };
        let s1 = P_DivlineSide(strace.x, strace.y, &divl);
        let s2 = P_DivlineSide(t2x, t2y, &divl);

        // line isn't crossed?
        if s1 == s2 {
            seg = seg.add(1);
            count -= 1;
            continue;
        }

        // stop because it is not two sided anyway
        if (*line).flags as i32 & ML_TWOSIDED == 0 {
            return false;
        }

        // crosses a two sided line
        let front = (*seg).frontsector;
        let back = (*seg).backsector;

        // no wall to block sight with?
        if (*front).floorheight == (*back).floorheight && (*front).ceilingheight == (*back).ceilingheight {
            seg = seg.add(1);
            count -= 1;
            continue;
        }

        // possible occluder because of ceiling height differences
        let opentop_ = if (*front).ceilingheight < (*back).ceilingheight {
            (*front).ceilingheight
        } else {
            (*back).ceilingheight
        };
        // because of ceiling height differences
        let openbottom_ = if (*front).floorheight > (*back).floorheight {
            (*front).floorheight
        } else {
            (*back).floorheight
        };

        // quick test for totally closed doors
        if openbottom_ >= opentop_ {
            return false; // stop
        }

        let frac = P_InterceptVector2(&raw const strace, &divl);

        if (*front).floorheight != (*back).floorheight {
            let slope = FixedDiv(openbottom_ - sightzstart, frac);
            if slope > bottomslope {
                bottomslope = slope;
            }
        }
        if (*front).ceilingheight != (*back).ceilingheight {
            let slope = FixedDiv(opentop_ - sightzstart, frac);
            if slope < topslope {
                topslope = slope;
            }
        }
        if topslope <= bottomslope {
            return false; // stop
        }

        seg = seg.add(1);
        count -= 1;
    }
    // passed the subsector ok
    true
}

/// Returns true if strace crosses the given node successfully.
pub unsafe fn P_CrossBSPNode(bspnum: i32) -> boolean {
    if bspnum & NF_SUBSECTOR != 0 {
        if bspnum == -1 {
            return P_CrossSubsector(0);
        }
        return P_CrossSubsector(bspnum & !NF_SUBSECTOR);
    }

    let bsp = nodes.add(bspnum as usize);

    // decide which side the start point is on
    let mut side = P_DivlineSide(strace.x, strace.y, bsp as *const divline_t);
    if side == 2 {
        side = 0; // an "on" should cross both sides
    }

    // cross the starting side
    if !P_CrossBSPNode((*bsp).children[side as usize] as i32) {
        return false;
    }

    // the partition plane is crossed here
    if side == P_DivlineSide(t2x, t2y, bsp as *const divline_t) {
        // the line doesn't touch the other side
        return true;
    }

    // cross the ending side
    P_CrossBSPNode((*bsp).children[(side ^ 1) as usize] as i32)
}

/// Returns true if a straight line between t1 and t2 is unobstructed.
/// Uses REJECT.
pub unsafe fn P_CheckSight(t1: *mut mobj_t, t2: *mut mobj_t) -> boolean {
    // First check for trivial rejection.
    // Determine subsector entries in REJECT table.
    let s1 = (*(*t1).subsector).sector.offset_from(sectors) as i32;
    let s2 = (*(*t2).subsector).sector.offset_from(sectors) as i32;
    let pnum = s1 * numsectors + s2;
    let bytenum = pnum >> 3;
    let bitnum = 1 << (pnum & 7);

    // Check in REJECT table.
    if *rejectmatrix.add(bytenum as usize) as i32 & bitnum != 0 {
        sightcounts[0] += 1;
        // can't possibly be connected
        return false;
    }

    // An unobstructed LOS is possible.
    // Now look from eyes of t1 to any part of t2.
    sightcounts[1] += 1;
    validcount += 1;

    sightzstart = (*t1).z + (*t1).height - ((*t1).height >> 2);
    topslope = ((*t2).z + (*t2).height) - sightzstart;
    bottomslope = (*t2).z - sightzstart;

    strace.x = (*t1).x;
    strace.y = (*t1).y;
    t2x = (*t2).x;
    t2y = (*t2).y;
    strace.dx = (*t2).x - (*t1).x;
    strace.dy = (*t2).y - (*t1).y;

    // the head node is the last node output
    P_CrossBSPNode(numnodes - 1)
}
