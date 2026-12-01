//! p_map.c: movement, collision handling, shooting and aiming.

use crate::*;
use core::ffi::c_void;
use core::ptr::null_mut;

pub static mut tmbbox: [fixed_t; 4] = [0; 4];
pub static mut tmthing: *mut mobj_t = null_mut();
pub static mut tmflags: i32 = 0;
pub static mut tmx: fixed_t = 0;
pub static mut tmy: fixed_t = 0;

/// If "floatok" true, move would be ok if within "tmfloorz - tmceilingz".
pub static mut floatok: boolean = false;
pub static mut tmfloorz: fixed_t = 0;
pub static mut tmceilingz: fixed_t = 0;
pub static mut tmdropoffz: fixed_t = 0;

/// keep track of the line that lowers the ceiling, so missiles don't
/// explode against sky hack walls
pub static mut ceilingline: *mut line_t = null_mut();

/// keep track of special lines as they are hit, but don't process them
/// until the move is proven valid
const MAXSPECIALCROSS: usize = 8;
/// The C array has 8 entries and silently overflows into neighbouring
/// globals on busy maps; extra slack here keeps that from corrupting memory.
pub static mut spechit: [*mut line_t; MAXSPECIALCROSS * 8] = [null_mut(); MAXSPECIALCROSS * 8];
pub static mut numspechit: i32 = 0;

#[inline]
unsafe fn tm_bbox() -> *mut fixed_t {
    (&raw mut tmbbox) as *mut fixed_t
}

// TELEPORT MOVE

pub unsafe fn PIT_StompThing(thing: *mut mobj_t) -> boolean {
    if (*thing).flags & MF_SHOOTABLE == 0 {
        return true;
    }
    let blockdist = (*thing).radius + (*tmthing).radius;
    if abs((*thing).x - tmx) >= blockdist || abs((*thing).y - tmy) >= blockdist {
        // didn't hit it
        return true;
    }
    // don't clip against self
    if thing == tmthing {
        return true;
    }
    // monsters don't stomp things except on boss level
    if (*tmthing).player.is_null() && gamemap != 30 {
        return false;
    }
    P_DamageMobj(thing, tmthing, tmthing, 10000);
    true
}

pub unsafe fn P_TeleportMove(thing: *mut mobj_t, x: fixed_t, y: fixed_t) -> boolean {
    // kill anything occupying the position
    tmthing = thing;
    tmflags = (*thing).flags;
    tmx = x;
    tmy = y;
    tmbbox[BOXTOP] = y + (*tmthing).radius;
    tmbbox[BOXBOTTOM] = y - (*tmthing).radius;
    tmbbox[BOXRIGHT] = x + (*tmthing).radius;
    tmbbox[BOXLEFT] = x - (*tmthing).radius;

    let newsubsec = R_PointInSubsector(x, y);
    ceilingline = null_mut();

    // The base floor/ceiling is from the subsector that contains the point.
    // Any contacted lines the step closer together will adjust them.
    tmfloorz = (*(*newsubsec).sector).floorheight;
    tmdropoffz = tmfloorz;
    tmceilingz = (*(*newsubsec).sector).ceilingheight;

    validcount += 1;
    numspechit = 0;

    // stomp on any things contacted
    let xl = (tmbbox[BOXLEFT] - bmaporgx - MAXRADIUS) >> MAPBLOCKSHIFT;
    let xh = (tmbbox[BOXRIGHT] - bmaporgx + MAXRADIUS) >> MAPBLOCKSHIFT;
    let yl = (tmbbox[BOXBOTTOM] - bmaporgy - MAXRADIUS) >> MAPBLOCKSHIFT;
    let yh = (tmbbox[BOXTOP] - bmaporgy + MAXRADIUS) >> MAPBLOCKSHIFT;

    for bx in xl..=xh {
        for by in yl..=yh {
            if !P_BlockThingsIterator(bx, by, PIT_StompThing) {
                return false;
            }
        }
    }

    // the move is ok, so link the thing into its new position
    P_UnsetThingPosition(thing);
    (*thing).floorz = tmfloorz;
    (*thing).ceilingz = tmceilingz;
    (*thing).x = x;
    (*thing).y = y;
    P_SetThingPosition(thing);
    true
}

// MOVEMENT ITERATOR FUNCTIONS

/// Adjusts tmfloorz and tmceilingz as lines are contacted.
pub unsafe fn PIT_CheckLine(ld: *mut line_t) -> boolean {
    if tmbbox[BOXRIGHT] <= (*ld).bbox[BOXLEFT]
        || tmbbox[BOXLEFT] >= (*ld).bbox[BOXRIGHT]
        || tmbbox[BOXTOP] <= (*ld).bbox[BOXBOTTOM]
        || tmbbox[BOXBOTTOM] >= (*ld).bbox[BOXTOP]
    {
        return true;
    }
    if P_BoxOnLineSide(tm_bbox(), ld) != -1 {
        return true;
    }

    // A line has been hit. The moving thing's destination position will
    // cross the given line. If this should not be allowed, return false.
    // If the line is special, keep track of it to process later if the
    // move is proven ok. NOTE: specials are NOT sorted by order, so two
    // special lines that are only 8 pixels apart could be crossed in
    // either order.
    if (*ld).backsector.is_null() {
        return false; // one sided line
    }
    if (*tmthing).flags & MF_MISSILE == 0 {
        if (*ld).flags as i32 & ML_BLOCKING != 0 {
            return false; // explicitly blocking everything
        }
        if (*tmthing).player.is_null() && (*ld).flags as i32 & ML_BLOCKMONSTERS != 0 {
            return false; // block monsters only
        }
    }

    // set openrange, opentop, openbottom
    P_LineOpening(ld);

    // adjust floor / ceiling heights
    if opentop < tmceilingz {
        tmceilingz = opentop;
        ceilingline = ld;
    }
    if openbottom > tmfloorz {
        tmfloorz = openbottom;
    }
    if lowfloor < tmdropoffz {
        tmdropoffz = lowfloor;
    }

    // if contacted a special line, add it to the list
    if (*ld).special != 0 && (numspechit as usize) < spechit.len() {
        spechit[numspechit as usize] = ld;
        numspechit += 1;
    }
    true
}

pub unsafe fn PIT_CheckThing(thing: *mut mobj_t) -> boolean {
    if (*thing).flags & (MF_SOLID | MF_SPECIAL | MF_SHOOTABLE) == 0 {
        return true;
    }
    let blockdist = (*thing).radius + (*tmthing).radius;
    if abs((*thing).x - tmx) >= blockdist || abs((*thing).y - tmy) >= blockdist {
        // didn't hit it
        return true;
    }
    // don't clip against self
    if thing == tmthing {
        return true;
    }

    // check for skulls slamming into things
    if (*tmthing).flags & MF_SKULLFLY != 0 {
        let damage = ((P_Random() % 8) + 1) * (*(*tmthing).info).damage;
        P_DamageMobj(thing, tmthing, tmthing, damage);
        (*tmthing).flags &= !MF_SKULLFLY;
        (*tmthing).momx = 0;
        (*tmthing).momy = 0;
        (*tmthing).momz = 0;
        P_SetMobjState(tmthing, (*(*tmthing).info).spawnstate);
        return false; // stop moving
    }

    // missiles can hit other things
    if (*tmthing).flags & MF_MISSILE != 0 {
        // see if it went over / under
        if (*tmthing).z > (*thing).z + (*thing).height {
            return true; // overhead
        }
        if (*tmthing).z + (*tmthing).height < (*thing).z {
            return true; // underneath
        }
        let tgt = (*tmthing).target;
        if !tgt.is_null()
            && ((*tgt).type_ == (*thing).type_
                || ((*tgt).type_ == MT_KNIGHT && (*thing).type_ == MT_BRUISER)
                || ((*tgt).type_ == MT_BRUISER && (*thing).type_ == MT_KNIGHT))
        {
            // Don't hit same species as originator.
            if thing == tgt {
                return true;
            }
            if (*thing).type_ != MT_PLAYER {
                // Explode, but do no damage. Let players missile other players.
                return false;
            }
        }
        if (*thing).flags & MF_SHOOTABLE == 0 {
            // didn't do any damage
            return (*thing).flags & MF_SOLID == 0;
        }
        // damage / explode
        let damage = ((P_Random() % 8) + 1) * (*(*tmthing).info).damage;
        P_DamageMobj(thing, tmthing, (*tmthing).target, damage);
        // don't traverse any more
        return false;
    }

    // check for special pickup
    if (*thing).flags & MF_SPECIAL != 0 {
        let solid = (*thing).flags & MF_SOLID != 0;
        if tmflags & MF_PICKUP != 0 {
            // can remove thing
            P_TouchSpecialThing(thing, tmthing);
        }
        return !solid;
    }
    (*thing).flags & MF_SOLID == 0
}

// MOVEMENT CLIPPING

/// This is purely informative, nothing is modified (except things picked up).
pub unsafe fn P_CheckPosition(thing: *mut mobj_t, x: fixed_t, y: fixed_t) -> boolean {
    tmthing = thing;
    tmflags = (*thing).flags;
    tmx = x;
    tmy = y;
    tmbbox[BOXTOP] = y + (*tmthing).radius;
    tmbbox[BOXBOTTOM] = y - (*tmthing).radius;
    tmbbox[BOXRIGHT] = x + (*tmthing).radius;
    tmbbox[BOXLEFT] = x - (*tmthing).radius;

    let newsubsec = R_PointInSubsector(x, y);
    ceilingline = null_mut();

    // The base floor / ceiling is from the subsector that contains the point.
    tmfloorz = (*(*newsubsec).sector).floorheight;
    tmdropoffz = tmfloorz;
    tmceilingz = (*(*newsubsec).sector).ceilingheight;

    validcount += 1;
    numspechit = 0;

    if tmflags & MF_NOCLIP != 0 {
        return true;
    }

    // Check things first, possibly picking things up. The bounding box is
    // extended by MAXRADIUS because mobj_ts are grouped into mapblocks
    // based on their origin point, and can overlap into adjacent blocks by
    // up to MAXRADIUS units.
    let xl = (tmbbox[BOXLEFT] - bmaporgx - MAXRADIUS) >> MAPBLOCKSHIFT;
    let xh = (tmbbox[BOXRIGHT] - bmaporgx + MAXRADIUS) >> MAPBLOCKSHIFT;
    let yl = (tmbbox[BOXBOTTOM] - bmaporgy - MAXRADIUS) >> MAPBLOCKSHIFT;
    let yh = (tmbbox[BOXTOP] - bmaporgy + MAXRADIUS) >> MAPBLOCKSHIFT;

    for bx in xl..=xh {
        for by in yl..=yh {
            if !P_BlockThingsIterator(bx, by, PIT_CheckThing) {
                return false;
            }
        }
    }

    // check lines
    let xl = (tmbbox[BOXLEFT] - bmaporgx) >> MAPBLOCKSHIFT;
    let xh = (tmbbox[BOXRIGHT] - bmaporgx) >> MAPBLOCKSHIFT;
    let yl = (tmbbox[BOXBOTTOM] - bmaporgy) >> MAPBLOCKSHIFT;
    let yh = (tmbbox[BOXTOP] - bmaporgy) >> MAPBLOCKSHIFT;

    for bx in xl..=xh {
        for by in yl..=yh {
            if !P_BlockLinesIterator(bx, by, PIT_CheckLine) {
                return false;
            }
        }
    }
    true
}

/// Attempt to move to a new position, crossing special lines unless
/// MF_TELEPORT is set.
pub unsafe fn P_TryMove(thing: *mut mobj_t, x: fixed_t, y: fixed_t) -> boolean {
    floatok = false;
    if !P_CheckPosition(thing, x, y) {
        return false; // solid wall or thing
    }

    if (*thing).flags & MF_NOCLIP == 0 {
        if tmceilingz - tmfloorz < (*thing).height {
            return false; // doesn't fit
        }
        floatok = true;
        if (*thing).flags & MF_TELEPORT == 0 && tmceilingz - (*thing).z < (*thing).height {
            return false; // mobj must lower itself to fit
        }
        if (*thing).flags & MF_TELEPORT == 0 && tmfloorz - (*thing).z > 24 * FRACUNIT {
            return false; // too big a step up
        }
        if (*thing).flags & (MF_DROPOFF | MF_FLOAT) == 0 && tmfloorz - tmdropoffz > 24 * FRACUNIT {
            return false; // don't stand over a dropoff
        }
    }

    // the move is ok, so link the thing into its new position
    P_UnsetThingPosition(thing);

    let oldx = (*thing).x;
    let oldy = (*thing).y;
    (*thing).floorz = tmfloorz;
    (*thing).ceilingz = tmceilingz;
    (*thing).x = x;
    (*thing).y = y;

    P_SetThingPosition(thing);

    // if any special lines were hit, do the effect
    if (*thing).flags & (MF_TELEPORT | MF_NOCLIP) == 0 {
        while numspechit > 0 {
            numspechit -= 1;
            // see if the line was crossed
            let ld = spechit[numspechit as usize];
            let side = P_PointOnLineSide((*thing).x, (*thing).y, ld);
            let oldside = P_PointOnLineSide(oldx, oldy, ld);
            if side != oldside && (*ld).special != 0 {
                P_CrossSpecialLine(ld.offset_from(lines) as i32, oldside, thing);
            }
        }
    }
    true
}

/// Takes a valid thing and adjusts the thing->floorz, thing->ceilingz, and
/// possibly thing->z. This is called for all nearby monsters whenever a
/// sector changes height. If the thing doesn't fit, the z will be set to
/// the lowest value and false will be returned.
pub unsafe fn P_ThingHeightClip(thing: *mut mobj_t) -> boolean {
    let onfloor = (*thing).z == (*thing).floorz;

    P_CheckPosition(thing, (*thing).x, (*thing).y);
    // what about stranding a monster partially off an edge?

    (*thing).floorz = tmfloorz;
    (*thing).ceilingz = tmceilingz;

    if onfloor {
        // walking monsters rise and fall with the floor
        (*thing).z = (*thing).floorz;
    } else {
        // don't adjust a floating monster unless forced to
        if (*thing).z + (*thing).height > (*thing).ceilingz {
            (*thing).z = (*thing).ceilingz - (*thing).height;
        }
    }
    (*thing).ceilingz - (*thing).floorz >= (*thing).height
}

// SLIDE MOVE: allows the player to slide along any angled walls.
pub static mut bestslidefrac: fixed_t = 0;
pub static mut secondslidefrac: fixed_t = 0;
pub static mut bestslideline: *mut line_t = null_mut();
pub static mut secondslideline: *mut line_t = null_mut();
pub static mut slidemo: *mut mobj_t = null_mut();
pub static mut tmxmove: fixed_t = 0;
pub static mut tmymove: fixed_t = 0;

/// Adjusts the xmove / ymove so that the next move will slide along the wall.
pub unsafe fn P_HitSlideLine(ld: *mut line_t) {
    if (*ld).slopetype == ST_HORIZONTAL {
        tmymove = 0;
        return;
    }
    if (*ld).slopetype == ST_VERTICAL {
        tmxmove = 0;
        return;
    }

    let side = P_PointOnLineSide((*slidemo).x, (*slidemo).y, ld);
    let mut lineangle = R_PointToAngle2(0, 0, (*ld).dx, (*ld).dy);
    if side == 1 {
        lineangle = lineangle.wrapping_add(ANG180);
    }
    let moveangle = R_PointToAngle2(0, 0, tmxmove, tmymove);
    let mut deltaangle = moveangle.wrapping_sub(lineangle);
    if deltaangle > ANG180 {
        deltaangle = deltaangle.wrapping_add(ANG180);
    }
    lineangle >>= ANGLETOFINESHIFT;
    deltaangle >>= ANGLETOFINESHIFT;

    let movelen = P_AproxDistance(tmxmove, tmymove);
    let newlen = FixedMul(movelen, finecosine[deltaangle as usize]);

    tmxmove = FixedMul(newlen, finecosine[lineangle as usize]);
    tmymove = FixedMul(newlen, finesine[lineangle as usize]);
}

pub unsafe fn PTR_SlideTraverse(in_: *mut intercept_t) -> boolean {
    if !(*in_).isaline {
        I_Error!("PTR_SlideTraverse: not a line?");
    }
    let li = (*in_).d.line;

    let blocking = 'check: {
        if (*li).flags as i32 & ML_TWOSIDED == 0 {
            if P_PointOnLineSide((*slidemo).x, (*slidemo).y, li) != 0 {
                // don't hit the back side
                return true;
            }
            break 'check true;
        }
        // set openrange, opentop, openbottom
        P_LineOpening(li);
        if openrange < (*slidemo).height {
            break 'check true; // doesn't fit
        }
        if opentop - (*slidemo).z < (*slidemo).height {
            break 'check true; // mobj is too high
        }
        if openbottom - (*slidemo).z > 24 * FRACUNIT {
            break 'check true; // too big a step up
        }
        false
    };
    if !blocking {
        // this line doesn't block movement
        return true;
    }

    // the line does block movement, see if it is closer than best so far
    if (*in_).frac < bestslidefrac {
        secondslidefrac = bestslidefrac;
        secondslideline = bestslideline;
        bestslidefrac = (*in_).frac;
        bestslideline = li;
    }
    false // stop
}

/// The momx / momy move is bad, so try to slide along a wall. Find the
/// first line hit, move flush to it, and slide along it.
/// This is a kludgy mess.
pub unsafe fn P_SlideMove(mo: *mut mobj_t) {
    slidemo = mo;
    let mut hitcount = 0;

    'retry: loop {
        hitcount += 1;
        let stairstep = 'body: {
            if hitcount == 3 {
                break 'body true; // don't loop forever
            }

            // trace along the three leading corners
            let (leadx, trailx, leady, traily);
            if (*mo).momx > 0 {
                leadx = (*mo).x + (*mo).radius;
                trailx = (*mo).x - (*mo).radius;
            } else {
                leadx = (*mo).x - (*mo).radius;
                trailx = (*mo).x + (*mo).radius;
            }
            if (*mo).momy > 0 {
                leady = (*mo).y + (*mo).radius;
                traily = (*mo).y - (*mo).radius;
            } else {
                leady = (*mo).y - (*mo).radius;
                traily = (*mo).y + (*mo).radius;
            }

            bestslidefrac = FRACUNIT + 1;

            P_PathTraverse(leadx, leady, leadx + (*mo).momx, leady + (*mo).momy, PT_ADDLINES, PTR_SlideTraverse);
            P_PathTraverse(trailx, leady, trailx + (*mo).momx, leady + (*mo).momy, PT_ADDLINES, PTR_SlideTraverse);
            P_PathTraverse(leadx, traily, leadx + (*mo).momx, traily + (*mo).momy, PT_ADDLINES, PTR_SlideTraverse);

            // move up to the wall
            if bestslidefrac == FRACUNIT + 1 {
                // the move most have hit the middle, so stairstep
                break 'body true;
            }

            // fudge a bit to make sure it doesn't hit
            bestslidefrac -= 0x800;
            if bestslidefrac > 0 {
                let newx = FixedMul((*mo).momx, bestslidefrac);
                let newy = FixedMul((*mo).momy, bestslidefrac);
                if !P_TryMove(mo, (*mo).x + newx, (*mo).y + newy) {
                    break 'body true;
                }
            }

            // Now continue along the wall. First calculate remainder.
            bestslidefrac = FRACUNIT - (bestslidefrac + 0x800);
            if bestslidefrac > FRACUNIT {
                bestslidefrac = FRACUNIT;
            }
            if bestslidefrac <= 0 {
                return;
            }

            tmxmove = FixedMul((*mo).momx, bestslidefrac);
            tmymove = FixedMul((*mo).momy, bestslidefrac);

            P_HitSlideLine(bestslideline); // clip the moves

            (*mo).momx = tmxmove;
            (*mo).momy = tmymove;

            if !P_TryMove(mo, (*mo).x + tmxmove, (*mo).y + tmymove) {
                continue 'retry;
            }
            false
        };
        if stairstep && !P_TryMove(mo, (*mo).x, (*mo).y + (*mo).momy) {
            P_TryMove(mo, (*mo).x + (*mo).momx, (*mo).y);
        }
        return;
    }
}

// P_LineAttack
pub static mut linetarget: *mut mobj_t = null_mut(); // who got hit (or NULL)
pub static mut shootthing: *mut mobj_t = null_mut();
/// Height if not aiming up or down
pub static mut shootz: fixed_t = 0;
pub static mut la_damage: i32 = 0;
pub static mut attackrange: fixed_t = 0;
pub static mut aimslope: fixed_t = 0;

/// Sets linetaget and aimslope when a target is aimed at.
pub unsafe fn PTR_AimTraverse(in_: *mut intercept_t) -> boolean {
    if (*in_).isaline {
        let li = (*in_).d.line;
        if (*li).flags as i32 & ML_TWOSIDED == 0 {
            return false; // stop
        }
        // Crosses a two sided line. A two sided line will restrict the
        // possible target ranges.
        P_LineOpening(li);
        if openbottom >= opentop {
            return false; // stop
        }
        let dist = FixedMul(attackrange, (*in_).frac);
        if (*(*li).frontsector).floorheight != (*(*li).backsector).floorheight {
            let slope = FixedDiv(openbottom - shootz, dist);
            if slope > bottomslope {
                bottomslope = slope;
            }
        }
        if (*(*li).frontsector).ceilingheight != (*(*li).backsector).ceilingheight {
            let slope = FixedDiv(opentop - shootz, dist);
            if slope < topslope {
                topslope = slope;
            }
        }
        if topslope <= bottomslope {
            return false; // stop
        }
        return true; // shot continues
    }

    // shoot a thing
    let th = (*in_).d.thing;
    if th == shootthing {
        return true; // can't shoot self
    }
    if (*th).flags & MF_SHOOTABLE == 0 {
        return true; // corpse or something
    }

    // check angles to see if the thing can be aimed at
    let dist = FixedMul(attackrange, (*in_).frac);
    let mut thingtopslope = FixedDiv((*th).z + (*th).height - shootz, dist);
    if thingtopslope < bottomslope {
        return true; // shot over the thing
    }
    let mut thingbottomslope = FixedDiv((*th).z - shootz, dist);
    if thingbottomslope > topslope {
        return true; // shot under the thing
    }

    // this thing can be hit!
    if thingtopslope > topslope {
        thingtopslope = topslope;
    }
    if thingbottomslope < bottomslope {
        thingbottomslope = bottomslope;
    }
    aimslope = (thingtopslope + thingbottomslope) / 2;
    linetarget = th;
    false // don't go any farther
}

pub unsafe fn PTR_ShootTraverse(in_: *mut intercept_t) -> boolean {
    if (*in_).isaline {
        let li = (*in_).d.line;
        if (*li).special != 0 {
            P_ShootSpecialLine(shootthing, li);
        }

        let hitline = 'check: {
            if (*li).flags as i32 & ML_TWOSIDED == 0 {
                break 'check true;
            }
            // crosses a two sided line
            P_LineOpening(li);
            let dist = FixedMul(attackrange, (*in_).frac);
            if (*(*li).frontsector).floorheight != (*(*li).backsector).floorheight {
                let slope = FixedDiv(openbottom - shootz, dist);
                if slope > aimslope {
                    break 'check true;
                }
            }
            if (*(*li).frontsector).ceilingheight != (*(*li).backsector).ceilingheight {
                let slope = FixedDiv(opentop - shootz, dist);
                if slope < aimslope {
                    break 'check true;
                }
            }
            false
        };
        if !hitline {
            // shot continues
            return true;
        }

        // hit line: position a bit closer
        let frac = (*in_).frac - FixedDiv(4 * FRACUNIT, attackrange);
        let x = trace.x + FixedMul(trace.dx, frac);
        let y = trace.y + FixedMul(trace.dy, frac);
        let z = shootz + FixedMul(aimslope, FixedMul(frac, attackrange));

        if (*(*li).frontsector).ceilingpic as i32 == skyflatnum {
            // don't shoot the sky!
            if z > (*(*li).frontsector).ceilingheight {
                return false;
            }
            // it's a sky hack wall
            if !(*li).backsector.is_null() && (*(*li).backsector).ceilingpic as i32 == skyflatnum {
                return false;
            }
        }

        // Spawn bullet puffs.
        P_SpawnPuff(x, y, z);
        // don't go any farther
        return false;
    }

    // shoot a thing
    let th = (*in_).d.thing;
    if th == shootthing {
        return true; // can't shoot self
    }
    if (*th).flags & MF_SHOOTABLE == 0 {
        return true; // corpse or something
    }

    // check angles to see if the thing can be aimed at
    let dist = FixedMul(attackrange, (*in_).frac);
    let thingtopslope = FixedDiv((*th).z + (*th).height - shootz, dist);
    if thingtopslope < aimslope {
        return true; // shot over the thing
    }
    let thingbottomslope = FixedDiv((*th).z - shootz, dist);
    if thingbottomslope > aimslope {
        return true; // shot under the thing
    }

    // hit thing: position a bit closer
    let frac = (*in_).frac - FixedDiv(10 * FRACUNIT, attackrange);
    let x = trace.x + FixedMul(trace.dx, frac);
    let y = trace.y + FixedMul(trace.dy, frac);
    let z = shootz + FixedMul(aimslope, FixedMul(frac, attackrange));

    // Spawn bullet puffs or blod spots, depending on target type.
    if (*(*in_).d.thing).flags & MF_NOBLOOD != 0 {
        P_SpawnPuff(x, y, z);
    } else {
        P_SpawnBlood(x, y, z, la_damage);
    }
    if la_damage != 0 {
        P_DamageMobj(th, shootthing, shootthing, la_damage);
    }
    // don't go any farther
    false
}

pub unsafe fn P_AimLineAttack(t1: *mut mobj_t, angle: angle_t, distance: fixed_t) -> fixed_t {
    let angle = (angle >> ANGLETOFINESHIFT) as usize;
    shootthing = t1;

    let x2 = (*t1).x + (distance >> FRACBITS) * finecosine[angle];
    let y2 = (*t1).y + (distance >> FRACBITS) * finesine[angle];
    shootz = (*t1).z + ((*t1).height >> 1) + 8 * FRACUNIT;

    // can't shoot outside view angles
    topslope = 100 * FRACUNIT / 160;
    bottomslope = -100 * FRACUNIT / 160;

    attackrange = distance;
    linetarget = null_mut();

    P_PathTraverse((*t1).x, (*t1).y, x2, y2, PT_ADDLINES | PT_ADDTHINGS, PTR_AimTraverse);

    if !linetarget.is_null() {
        return aimslope;
    }
    0
}

/// If damage == 0, it is just a test trace that will leave linetarget set.
pub unsafe fn P_LineAttack(t1: *mut mobj_t, angle: angle_t, distance: fixed_t, slope: fixed_t, damage: i32) {
    let angle = (angle >> ANGLETOFINESHIFT) as usize;
    shootthing = t1;
    la_damage = damage;
    let x2 = (*t1).x + (distance >> FRACBITS) * finecosine[angle];
    let y2 = (*t1).y + (distance >> FRACBITS) * finesine[angle];
    shootz = (*t1).z + ((*t1).height >> 1) + 8 * FRACUNIT;
    attackrange = distance;
    aimslope = slope;

    P_PathTraverse((*t1).x, (*t1).y, x2, y2, PT_ADDLINES | PT_ADDTHINGS, PTR_ShootTraverse);
}

// USE LINES
pub static mut usething: *mut mobj_t = null_mut();

pub unsafe fn PTR_UseTraverse(in_: *mut intercept_t) -> boolean {
    let line = (*in_).d.line;
    if (*line).special == 0 {
        P_LineOpening(line);
        if openrange <= 0 {
            S_StartSound(usething as *mut c_void, sfx_noway);
            // can't use through a wall
            return false;
        }
        // not a special line, but keep checking
        return true;
    }
    let mut side = 0;
    if P_PointOnLineSide((*usething).x, (*usething).y, line) == 1 {
        side = 1;
    }
    P_UseSpecialLine(usething, line, side);
    // can't use for than one special line in a row
    false
}

/// Looks for special lines in front of the player to activate.
pub unsafe fn P_UseLines(player: *mut player_t) {
    usething = (*player).mo;
    let angle = ((*(*player).mo).angle >> ANGLETOFINESHIFT) as usize;

    let x1 = (*(*player).mo).x;
    let y1 = (*(*player).mo).y;
    let x2 = x1 + (USERANGE >> FRACBITS) * finecosine[angle];
    let y2 = y1 + (USERANGE >> FRACBITS) * finesine[angle];

    P_PathTraverse(x1, y1, x2, y2, PT_ADDLINES, PTR_UseTraverse);
}

// RADIUS ATTACK
pub static mut bombsource: *mut mobj_t = null_mut();
pub static mut bombspot: *mut mobj_t = null_mut();
pub static mut bombdamage: i32 = 0;

/// "bombsource" is the creature that caused the explosion at "bombspot".
pub unsafe fn PIT_RadiusAttack(thing: *mut mobj_t) -> boolean {
    if (*thing).flags & MF_SHOOTABLE == 0 {
        return true;
    }
    // Boss spider and cyborg take no damage from concussion.
    if (*thing).type_ == MT_CYBORG || (*thing).type_ == MT_SPIDER {
        return true;
    }

    let dx = abs((*thing).x - (*bombspot).x);
    let dy = abs((*thing).y - (*bombspot).y);
    let mut dist = if dx > dy { dx } else { dy };
    dist = (dist - (*thing).radius) >> FRACBITS;
    if dist < 0 {
        dist = 0;
    }
    if dist >= bombdamage {
        return true; // out of range
    }
    if P_CheckSight(thing, bombspot) {
        // must be in direct path
        P_DamageMobj(thing, bombspot, bombsource, bombdamage - dist);
    }
    true
}

/// Source is the creature that caused the explosion at spot.
pub unsafe fn P_RadiusAttack(spot: *mut mobj_t, source: *mut mobj_t, damage: i32) {
    let dist = (damage + MAXRADIUS) << FRACBITS;
    let yh = ((*spot).y + dist - bmaporgy) >> MAPBLOCKSHIFT;
    let yl = ((*spot).y - dist - bmaporgy) >> MAPBLOCKSHIFT;
    let xh = ((*spot).x + dist - bmaporgx) >> MAPBLOCKSHIFT;
    let xl = ((*spot).x - dist - bmaporgx) >> MAPBLOCKSHIFT;
    bombspot = spot;
    bombsource = source;
    bombdamage = damage;

    for y in yl..=yh {
        for x in xl..=xh {
            P_BlockThingsIterator(x, y, PIT_RadiusAttack);
        }
    }
}

// SECTOR HEIGHT CHANGING
pub static mut crushchange: boolean = false;
pub static mut nofit: boolean = false;

pub unsafe fn PIT_ChangeSector(thing: *mut mobj_t) -> boolean {
    if P_ThingHeightClip(thing) {
        // keep checking
        return true;
    }

    // crunch bodies to giblets
    if (*thing).health <= 0 {
        P_SetMobjState(thing, S_GIBS);
        (*thing).flags &= !MF_SOLID;
        (*thing).height = 0;
        (*thing).radius = 0;
        // keep checking
        return true;
    }

    // crunch dropped items
    if (*thing).flags & MF_DROPPED != 0 {
        P_RemoveMobj(thing);
        // keep checking
        return true;
    }

    if (*thing).flags & MF_SHOOTABLE == 0 {
        // assume it is bloody gibs or something
        return true;
    }

    nofit = true;

    if crushchange && (leveltime & 3) == 0 {
        P_DamageMobj(thing, null_mut(), null_mut(), 10);
        // spray blood in a random direction
        let mo = P_SpawnMobj((*thing).x, (*thing).y, (*thing).z + (*thing).height / 2, MT_BLOOD);
        (*mo).momx = (P_Random() - P_Random()) << 12;
        (*mo).momy = (P_Random() - P_Random()) << 12;
    }
    // keep checking (crush other things)
    true
}

pub unsafe fn P_ChangeSector(sector: *mut sector_t, crunch: boolean) -> boolean {
    nofit = false;
    crushchange = crunch;

    // re-check heights for all things near the moving sector
    for x in (*sector).blockbox[BOXLEFT]..=(*sector).blockbox[BOXRIGHT] {
        for y in (*sector).blockbox[BOXBOTTOM]..=(*sector).blockbox[BOXTOP] {
            P_BlockThingsIterator(x, y, PIT_ChangeSector);
        }
    }
    nofit
}
