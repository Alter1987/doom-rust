//! p_enemy.c: enemy thinking, AI. Action pointer functions that are
//! associated with states/frames.

use crate::*;
use core::ffi::c_void;
use core::ptr::null_mut;

pub type dirtype_t = i32;
pub const DI_EAST: i32 = 0;
pub const DI_NORTHEAST: i32 = 1;
pub const DI_NORTH: i32 = 2;
pub const DI_NORTHWEST: i32 = 3;
pub const DI_WEST: i32 = 4;
pub const DI_SOUTHWEST: i32 = 5;
pub const DI_SOUTH: i32 = 6;
pub const DI_SOUTHEAST: i32 = 7;
pub const DI_NODIR: i32 = 8;
pub const NUMDIRS: i32 = 9;

/// P_NewChaseDir related LUT.
static opposite: [dirtype_t; 9] =
    [DI_WEST, DI_SOUTHWEST, DI_SOUTH, DI_SOUTHEAST, DI_EAST, DI_NORTHEAST, DI_NORTH, DI_NORTHWEST, DI_NODIR];

static diags: [dirtype_t; 4] = [DI_NORTHWEST, DI_NORTHEAST, DI_SOUTHWEST, DI_SOUTHEAST];

#[inline]
fn snd(m: *mut mobj_t) -> *mut c_void {
    m as *mut c_void
}

// ENEMY THINKING

pub static mut soundtarget: *mut mobj_t = null_mut();

/// Called by P_NoiseAlert. Recursively traverse adjacent sectors, sound
/// blocking lines cut off traversal.
pub unsafe fn P_RecursiveSound(sec: *mut sector_t, soundblocks: i32) {
    // wake up all monsters in this sector
    if (*sec).validcount == validcount && (*sec).soundtraversed <= soundblocks + 1 {
        return; // already flooded
    }
    (*sec).validcount = validcount;
    (*sec).soundtraversed = soundblocks + 1;
    (*sec).soundtarget = soundtarget;

    for i in 0..(*sec).linecount as usize {
        let check = *(*sec).lines.add(i);
        if (*check).flags as i32 & ML_TWOSIDED == 0 {
            continue;
        }
        P_LineOpening(check);
        if openrange <= 0 {
            continue; // closed door
        }
        let s0 = sides.add((*check).sidenum[0] as usize);
        let other = if (*s0).sector == sec {
            (*sides.add((*check).sidenum[1] as usize)).sector
        } else {
            (*s0).sector
        };
        if (*check).flags as i32 & ML_SOUNDBLOCK != 0 {
            if soundblocks == 0 {
                P_RecursiveSound(other, 1);
            }
        } else {
            P_RecursiveSound(other, soundblocks);
        }
    }
}

/// If a monster yells at a player, it will alert other monsters to the player.
pub unsafe fn P_NoiseAlert(target: *mut mobj_t, emmiter: *mut mobj_t) {
    soundtarget = target;
    validcount += 1;
    P_RecursiveSound((*(*emmiter).subsector).sector, 0);
}

pub unsafe fn P_CheckMeleeRange(actor: *mut mobj_t) -> boolean {
    if (*actor).target.is_null() {
        return false;
    }
    let pl = (*actor).target;
    let dist = P_AproxDistance((*pl).x - (*actor).x, (*pl).y - (*actor).y);
    if dist >= MELEERANGE - 20 * FRACUNIT + (*(*pl).info).radius {
        return false;
    }
    P_CheckSight(actor, (*actor).target)
}

pub unsafe fn P_CheckMissileRange(actor: *mut mobj_t) -> boolean {
    if !P_CheckSight(actor, (*actor).target) {
        return false;
    }
    if (*actor).flags & MF_JUSTHIT != 0 {
        // the target just hit the enemy, so fight back!
        (*actor).flags &= !MF_JUSTHIT;
        return true;
    }
    if (*actor).reactiontime != 0 {
        return false; // do not attack yet
    }

    // OPTIMIZE: get this from a global checksight
    let mut dist =
        P_AproxDistance((*actor).x - (*(*actor).target).x, (*actor).y - (*(*actor).target).y) - 64 * FRACUNIT;

    if (*(*actor).info).meleestate == 0 {
        dist -= 128 * FRACUNIT; // no melee attack, so fire more
    }
    dist >>= 16;

    if (*actor).type_ == MT_VILE && dist > 14 * 64 {
        return false; // too far away
    }
    if (*actor).type_ == MT_UNDEAD {
        if dist < 196 {
            return false; // close for fist attack
        }
        dist >>= 1;
    }
    if (*actor).type_ == MT_CYBORG || (*actor).type_ == MT_SPIDER || (*actor).type_ == MT_SKULL {
        dist >>= 1;
    }
    if dist > 200 {
        dist = 200;
    }
    if (*actor).type_ == MT_CYBORG && dist > 160 {
        dist = 160;
    }
    P_Random() >= dist
}

static xspeed: [fixed_t; 8] = [FRACUNIT, 47000, 0, -47000, -FRACUNIT, -47000, 0, 47000];
static yspeed: [fixed_t; 8] = [0, 47000, FRACUNIT, 47000, 0, -47000, -FRACUNIT, -47000];

/// Move in the current direction, returns false if the move is blocked.
pub unsafe fn P_Move(actor: *mut mobj_t) -> boolean {
    if (*actor).movedir == DI_NODIR {
        return false;
    }
    if (*actor).movedir as u32 >= 8 {
        I_Error!("Weird actor->movedir!");
    }
    let md = (*actor).movedir as usize;
    let tryx = (*actor).x + (*(*actor).info).speed * xspeed[md];
    let tryy = (*actor).y + (*(*actor).info).speed * yspeed[md];

    let try_ok = P_TryMove(actor, tryx, tryy);

    if !try_ok {
        // open any specials
        if (*actor).flags & MF_FLOAT != 0 && floatok {
            // must adjust height
            if (*actor).z < tmfloorz {
                (*actor).z += FLOATSPEED;
            } else {
                (*actor).z -= FLOATSPEED;
            }
            (*actor).flags |= MF_INFLOAT;
            return true;
        }
        if numspechit == 0 {
            return false;
        }
        (*actor).movedir = DI_NODIR;
        let mut good = false;
        while numspechit > 0 {
            numspechit -= 1;
            let ld = spechit[numspechit as usize];
            // if the special is not a door that can be opened, return false
            if P_UseSpecialLine(actor, ld, 0) {
                good = true;
            }
        }
        return good;
    } else {
        (*actor).flags &= !MF_INFLOAT;
    }

    if (*actor).flags & MF_FLOAT == 0 {
        (*actor).z = (*actor).floorz;
    }
    true
}

/// Attempts to move actor on in its current (ob->moveangle) direction.
/// If blocked by either a wall or an actor returns FALSE. If move is either
/// clear or blocked only by a door, returns TRUE and sets... If a door is
/// in the way, an OpenDoor call is made to start it opening.
pub unsafe fn P_TryWalk(actor: *mut mobj_t) -> boolean {
    if !P_Move(actor) {
        return false;
    }
    (*actor).movecount = P_Random() & 15;
    true
}

pub unsafe fn P_NewChaseDir(actor: *mut mobj_t) {
    if (*actor).target.is_null() {
        I_Error!("P_NewChaseDir: called with no target");
    }

    let olddir = (*actor).movedir;
    let turnaround = opposite[olddir as usize];

    let deltax = (*(*actor).target).x - (*actor).x;
    let deltay = (*(*actor).target).y - (*actor).y;

    let mut d = [0i32; 3];
    d[1] = if deltax > 10 * FRACUNIT {
        DI_EAST
    } else if deltax < -10 * FRACUNIT {
        DI_WEST
    } else {
        DI_NODIR
    };
    d[2] = if deltay < -10 * FRACUNIT {
        DI_SOUTH
    } else if deltay > 10 * FRACUNIT {
        DI_NORTH
    } else {
        DI_NODIR
    };

    // try direct route
    if d[1] != DI_NODIR && d[2] != DI_NODIR {
        (*actor).movedir = diags[((((deltay < 0) as usize) << 1) + (deltax > 0) as usize)];
        if (*actor).movedir != turnaround && P_TryWalk(actor) {
            return;
        }
    }

    // try other directions
    if P_Random() > 200 || abs(deltay) > abs(deltax) {
        d.swap(1, 2);
    }
    if d[1] == turnaround {
        d[1] = DI_NODIR;
    }
    if d[2] == turnaround {
        d[2] = DI_NODIR;
    }

    if d[1] != DI_NODIR {
        (*actor).movedir = d[1];
        if P_TryWalk(actor) {
            // either moved forward or attacked
            return;
        }
    }
    if d[2] != DI_NODIR {
        (*actor).movedir = d[2];
        if P_TryWalk(actor) {
            return;
        }
    }

    // there is no direct path to the player, so pick another direction.
    if olddir != DI_NODIR {
        (*actor).movedir = olddir;
        if P_TryWalk(actor) {
            return;
        }
    }

    // randomly determine direction of search
    if P_Random() & 1 != 0 {
        for tdir in DI_EAST..=DI_SOUTHEAST {
            if tdir != turnaround {
                (*actor).movedir = tdir;
                if P_TryWalk(actor) {
                    return;
                }
            }
        }
    } else {
        let mut tdir = DI_SOUTHEAST;
        while tdir != DI_EAST - 1 {
            if tdir != turnaround {
                (*actor).movedir = tdir;
                if P_TryWalk(actor) {
                    return;
                }
            }
            tdir -= 1;
        }
    }

    if turnaround != DI_NODIR {
        (*actor).movedir = turnaround;
        if P_TryWalk(actor) {
            return;
        }
    }
    (*actor).movedir = DI_NODIR; // can not move
}

/// If allaround is false, only look 180 degrees in front.
/// Returns true if a player is targeted.
pub unsafe fn P_LookForPlayers(actor: *mut mobj_t, allaround: boolean) -> boolean {
    let mut c = 0;
    let stop = ((*actor).lastlook - 1) & 3;

    loop {
        'next: {
            if !playeringame[(*actor).lastlook as usize] {
                break 'next;
            }
            let cc = c;
            c += 1;
            if cc == 2 || (*actor).lastlook == stop {
                // done looking
                return false;
            }
            let player = &raw mut players[(*actor).lastlook as usize];
            if (*player).health <= 0 {
                break 'next; // dead
            }
            if !P_CheckSight(actor, (*player).mo) {
                break 'next; // out of sight
            }
            if !allaround {
                let an = R_PointToAngle2((*actor).x, (*actor).y, (*(*player).mo).x, (*(*player).mo).y)
                    .wrapping_sub((*actor).angle);
                if an > ANG90 && an < ANG270 {
                    let dist = P_AproxDistance((*(*player).mo).x - (*actor).x, (*(*player).mo).y - (*actor).y);
                    // if real close, react anyway
                    if dist > MELEERANGE {
                        break 'next; // behind back
                    }
                }
            }
            (*actor).target = (*player).mo;
            return true;
        }
        (*actor).lastlook = ((*actor).lastlook + 1) & 3;
    }
}

/// True if `th` is a map object thinker.
#[inline]
pub unsafe fn is_mobj_thinker(th: *mut thinker_t) -> bool {
    (*th).function.is(P_MobjThinker as *const ())
}

/// DOOM II special, map 32. Uses special tag 666.
pub unsafe fn A_KeenDie(mo: *mut mobj_t) {
    A_Fall(mo);

    // scan the remaining thinkers to see if all Keens are dead
    let cap = &raw mut thinkercap;
    let mut th = thinkercap.next;
    while th != cap {
        if is_mobj_thinker(th) {
            let mo2 = th as *mut mobj_t;
            if mo2 != mo && (*mo2).type_ == (*mo).type_ && (*mo2).health > 0 {
                // other Keen not dead
                return;
            }
        }
        th = (*th).next;
    }

    let mut junk: line_t = zeroed();
    junk.tag = 666;
    EV_DoDoor(&mut junk, open);
}

// ACTION ROUTINES

/// Stay in state until a player is sighted.
pub unsafe fn A_Look(actor: *mut mobj_t) {
    (*actor).threshold = 0; // any shot will wake up
    let targ = (*(*(*actor).subsector).sector).soundtarget;

    let seeyou = 'check: {
        if !targ.is_null() && (*targ).flags & MF_SHOOTABLE != 0 {
            (*actor).target = targ;
            if (*actor).flags & MF_AMBUSH != 0 {
                if P_CheckSight(actor, (*actor).target) {
                    break 'check true;
                }
            } else {
                break 'check true;
            }
        }
        P_LookForPlayers(actor, false)
    };
    if !seeyou {
        return;
    }

    // go into chase state
    if (*(*actor).info).seesound != 0 {
        let sound = match (*(*actor).info).seesound {
            sfx_posit1 | sfx_posit2 | sfx_posit3 => sfx_posit1 + P_Random() % 3,
            sfx_bgsit1 | sfx_bgsit2 => sfx_bgsit1 + P_Random() % 2,
            s => s,
        };
        if (*actor).type_ == MT_SPIDER || (*actor).type_ == MT_CYBORG {
            // full volume
            S_StartSound(null_mut(), sound);
        } else {
            S_StartSound(snd(actor), sound);
        }
    }
    P_SetMobjState(actor, (*(*actor).info).seestate);
}

/// Actor has a melee attack, so it tries to close as fast as possible.
pub unsafe fn A_Chase(actor: *mut mobj_t) {
    if (*actor).reactiontime != 0 {
        (*actor).reactiontime -= 1;
    }

    // modify target threshold
    if (*actor).threshold != 0 {
        if (*actor).target.is_null() || (*(*actor).target).health <= 0 {
            (*actor).threshold = 0;
        } else {
            (*actor).threshold -= 1;
        }
    }

    // turn towards movement direction if not there yet
    if (*actor).movedir < 8 {
        (*actor).angle &= 7 << 29;
        let delta = (*actor).angle.wrapping_sub(((*actor).movedir as u32) << 29) as i32;
        if delta > 0 {
            (*actor).angle = (*actor).angle.wrapping_sub(ANG90 / 2);
        } else if delta < 0 {
            (*actor).angle = (*actor).angle.wrapping_add(ANG90 / 2);
        }
    }

    if (*actor).target.is_null() || (*(*actor).target).flags & MF_SHOOTABLE == 0 {
        // look for a new target
        if P_LookForPlayers(actor, true) {
            return; // got a new target
        }
        P_SetMobjState(actor, (*(*actor).info).spawnstate);
        return;
    }

    // do not attack twice in a row
    if (*actor).flags & MF_JUSTATTACKED != 0 {
        (*actor).flags &= !MF_JUSTATTACKED;
        if gameskill != sk_nightmare && !fastparm {
            P_NewChaseDir(actor);
        }
        return;
    }

    // check for melee attack
    if (*(*actor).info).meleestate != 0 && P_CheckMeleeRange(actor) {
        if (*(*actor).info).attacksound != 0 {
            S_StartSound(snd(actor), (*(*actor).info).attacksound);
        }
        P_SetMobjState(actor, (*(*actor).info).meleestate);
        return;
    }

    // check for missile attack
    if (*(*actor).info).missilestate != 0
        && !(gameskill < sk_nightmare && !fastparm && (*actor).movecount != 0)
        && P_CheckMissileRange(actor)
    {
        P_SetMobjState(actor, (*(*actor).info).missilestate);
        (*actor).flags |= MF_JUSTATTACKED;
        return;
    }

    // nomissile:
    // possibly choose another target
    if netgame && (*actor).threshold == 0 && !P_CheckSight(actor, (*actor).target) && P_LookForPlayers(actor, true)
    {
        return; // got a new target
    }

    // chase towards player
    (*actor).movecount -= 1;
    if (*actor).movecount < 0 || !P_Move(actor) {
        P_NewChaseDir(actor);
    }

    // make active sound
    if (*(*actor).info).activesound != 0 && P_Random() < 3 {
        S_StartSound(snd(actor), (*(*actor).info).activesound);
    }
}

pub unsafe fn A_FaceTarget(actor: *mut mobj_t) {
    if (*actor).target.is_null() {
        return;
    }
    (*actor).flags &= !MF_AMBUSH;
    (*actor).angle = R_PointToAngle2((*actor).x, (*actor).y, (*(*actor).target).x, (*(*actor).target).y);
    if (*(*actor).target).flags & MF_SHADOW != 0 {
        (*actor).angle = (*actor).angle.wrapping_add(((P_Random() - P_Random()) << 21) as u32);
    }
}

pub unsafe fn A_PosAttack(actor: *mut mobj_t) {
    if (*actor).target.is_null() {
        return;
    }
    A_FaceTarget(actor);
    let mut angle = (*actor).angle;
    let slope = P_AimLineAttack(actor, angle, MISSILERANGE);

    S_StartSound(snd(actor), sfx_pistol);
    angle = angle.wrapping_add(((P_Random() - P_Random()) << 20) as u32);
    let damage = ((P_Random() % 5) + 1) * 3;
    P_LineAttack(actor, angle, MISSILERANGE, slope, damage);
}

pub unsafe fn A_SPosAttack(actor: *mut mobj_t) {
    if (*actor).target.is_null() {
        return;
    }
    S_StartSound(snd(actor), sfx_shotgn);
    A_FaceTarget(actor);
    let bangle = (*actor).angle;
    let slope = P_AimLineAttack(actor, bangle, MISSILERANGE);

    for _ in 0..3 {
        let angle = bangle.wrapping_add(((P_Random() - P_Random()) << 20) as u32);
        let damage = ((P_Random() % 5) + 1) * 3;
        P_LineAttack(actor, angle, MISSILERANGE, slope, damage);
    }
}

pub unsafe fn A_CPosAttack(actor: *mut mobj_t) {
    if (*actor).target.is_null() {
        return;
    }
    S_StartSound(snd(actor), sfx_shotgn);
    A_FaceTarget(actor);
    let bangle = (*actor).angle;
    let slope = P_AimLineAttack(actor, bangle, MISSILERANGE);

    let angle = bangle.wrapping_add(((P_Random() - P_Random()) << 20) as u32);
    let damage = ((P_Random() % 5) + 1) * 3;
    P_LineAttack(actor, angle, MISSILERANGE, slope, damage);
}

pub unsafe fn A_CPosRefire(actor: *mut mobj_t) {
    // keep firing unless target got out of sight
    A_FaceTarget(actor);
    if P_Random() < 40 {
        return;
    }
    if (*actor).target.is_null() || (*(*actor).target).health <= 0 || !P_CheckSight(actor, (*actor).target) {
        P_SetMobjState(actor, (*(*actor).info).seestate);
    }
}

pub unsafe fn A_SpidRefire(actor: *mut mobj_t) {
    // keep firing unless target got out of sight
    A_FaceTarget(actor);
    if P_Random() < 10 {
        return;
    }
    if (*actor).target.is_null() || (*(*actor).target).health <= 0 || !P_CheckSight(actor, (*actor).target) {
        P_SetMobjState(actor, (*(*actor).info).seestate);
    }
}

pub unsafe fn A_BspiAttack(actor: *mut mobj_t) {
    if (*actor).target.is_null() {
        return;
    }
    A_FaceTarget(actor);
    // launch a missile
    P_SpawnMissile(actor, (*actor).target, MT_ARACHPLAZ);
}

pub unsafe fn A_TroopAttack(actor: *mut mobj_t) {
    if (*actor).target.is_null() {
        return;
    }
    A_FaceTarget(actor);
    if P_CheckMeleeRange(actor) {
        S_StartSound(snd(actor), sfx_claw);
        let damage = (P_Random() % 8 + 1) * 3;
        P_DamageMobj((*actor).target, actor, actor, damage);
        return;
    }
    // launch a missile
    P_SpawnMissile(actor, (*actor).target, MT_TROOPSHOT);
}

pub unsafe fn A_SargAttack(actor: *mut mobj_t) {
    if (*actor).target.is_null() {
        return;
    }
    A_FaceTarget(actor);
    if P_CheckMeleeRange(actor) {
        let damage = ((P_Random() % 10) + 1) * 4;
        P_DamageMobj((*actor).target, actor, actor, damage);
    }
}

pub unsafe fn A_HeadAttack(actor: *mut mobj_t) {
    if (*actor).target.is_null() {
        return;
    }
    A_FaceTarget(actor);
    if P_CheckMeleeRange(actor) {
        let damage = (P_Random() % 6 + 1) * 10;
        P_DamageMobj((*actor).target, actor, actor, damage);
        return;
    }
    // launch a missile
    P_SpawnMissile(actor, (*actor).target, MT_HEADSHOT);
}

pub unsafe fn A_CyberAttack(actor: *mut mobj_t) {
    if (*actor).target.is_null() {
        return;
    }
    A_FaceTarget(actor);
    P_SpawnMissile(actor, (*actor).target, MT_ROCKET);
}

pub unsafe fn A_BruisAttack(actor: *mut mobj_t) {
    if (*actor).target.is_null() {
        return;
    }
    if P_CheckMeleeRange(actor) {
        S_StartSound(snd(actor), sfx_claw);
        let damage = (P_Random() % 8 + 1) * 10;
        P_DamageMobj((*actor).target, actor, actor, damage);
        return;
    }
    // launch a missile
    P_SpawnMissile(actor, (*actor).target, MT_BRUISERSHOT);
}

pub unsafe fn A_SkelMissile(actor: *mut mobj_t) {
    if (*actor).target.is_null() {
        return;
    }
    A_FaceTarget(actor);
    (*actor).z += 16 * FRACUNIT; // so missile spawns higher
    let mo = P_SpawnMissile(actor, (*actor).target, MT_TRACER);
    (*actor).z -= 16 * FRACUNIT; // back to normal

    (*mo).x += (*mo).momx;
    (*mo).y += (*mo).momy;
    (*mo).tracer = (*actor).target;
}

pub static mut TRACEANGLE: u32 = 0xc000000;

pub unsafe fn A_Tracer(actor: *mut mobj_t) {
    if gametic & 3 != 0 {
        return;
    }

    // spawn a puff of smoke behind the rocket
    P_SpawnPuff((*actor).x, (*actor).y, (*actor).z);

    let th = P_SpawnMobj((*actor).x - (*actor).momx, (*actor).y - (*actor).momy, (*actor).z, MT_SMOKE);
    (*th).momz = FRACUNIT;
    (*th).tics -= P_Random() & 3;
    if (*th).tics < 1 {
        (*th).tics = 1;
    }

    // adjust direction
    let dest = (*actor).tracer;
    if dest.is_null() || (*dest).health <= 0 {
        return;
    }

    // change angle
    let exact = R_PointToAngle2((*actor).x, (*actor).y, (*dest).x, (*dest).y);

    if exact != (*actor).angle {
        if exact.wrapping_sub((*actor).angle) > 0x80000000 {
            (*actor).angle = (*actor).angle.wrapping_sub(TRACEANGLE);
            if exact.wrapping_sub((*actor).angle) < 0x80000000 {
                (*actor).angle = exact;
            }
        } else {
            (*actor).angle = (*actor).angle.wrapping_add(TRACEANGLE);
            if exact.wrapping_sub((*actor).angle) > 0x80000000 {
                (*actor).angle = exact;
            }
        }
    }

    let exact = ((*actor).angle >> ANGLETOFINESHIFT) as usize;
    (*actor).momx = FixedMul((*(*actor).info).speed, finecosine[exact]);
    (*actor).momy = FixedMul((*(*actor).info).speed, finesine[exact]);

    // change slope
    let mut dist = P_AproxDistance((*dest).x - (*actor).x, (*dest).y - (*actor).y);
    dist /= (*(*actor).info).speed;
    if dist < 1 {
        dist = 1;
    }
    let slope = ((*dest).z + 40 * FRACUNIT - (*actor).z) / dist;

    if slope < (*actor).momz {
        (*actor).momz -= FRACUNIT / 8;
    } else {
        (*actor).momz += FRACUNIT / 8;
    }
}

pub unsafe fn A_SkelWhoosh(actor: *mut mobj_t) {
    if (*actor).target.is_null() {
        return;
    }
    A_FaceTarget(actor);
    S_StartSound(snd(actor), sfx_skeswg);
}

pub unsafe fn A_SkelFist(actor: *mut mobj_t) {
    if (*actor).target.is_null() {
        return;
    }
    A_FaceTarget(actor);
    if P_CheckMeleeRange(actor) {
        let damage = ((P_Random() % 10) + 1) * 6;
        S_StartSound(snd(actor), sfx_skepch);
        P_DamageMobj((*actor).target, actor, actor, damage);
    }
}

// PIT_VileCheck: detect a corpse that could be raised.
pub static mut corpsehit: *mut mobj_t = null_mut();
pub static mut vileobj: *mut mobj_t = null_mut();
pub static mut viletryx: fixed_t = 0;
pub static mut viletryy: fixed_t = 0;

pub unsafe fn PIT_VileCheck(thing: *mut mobj_t) -> boolean {
    if (*thing).flags & MF_CORPSE == 0 {
        return true; // not a monster
    }
    if (*thing).tics != -1 {
        return true; // not lying still yet
    }
    if (*(*thing).info).raisestate == S_NULL {
        return true; // monster doesn't have a raise state
    }
    let maxdist = (*(*thing).info).radius + mobjinfo[MT_VILE as usize].radius;
    if abs((*thing).x - viletryx) > maxdist || abs((*thing).y - viletryy) > maxdist {
        return true; // not actually touching
    }

    corpsehit = thing;
    (*corpsehit).momx = 0;
    (*corpsehit).momy = 0;
    (*corpsehit).height <<= 2;
    let check = P_CheckPosition(corpsehit, (*corpsehit).x, (*corpsehit).y);
    (*corpsehit).height >>= 2;

    if !check {
        return true; // doesn't fit here
    }
    false // got one, so stop checking
}

/// Check for ressurecting a body.
pub unsafe fn A_VileChase(actor: *mut mobj_t) {
    if (*actor).movedir != DI_NODIR {
        // check for corpses to raise
        let md = (*actor).movedir as usize;
        viletryx = (*actor).x + (*(*actor).info).speed * xspeed[md];
        viletryy = (*actor).y + (*(*actor).info).speed * yspeed[md];

        let xl = (viletryx - bmaporgx - MAXRADIUS * 2) >> MAPBLOCKSHIFT;
        let xh = (viletryx - bmaporgx + MAXRADIUS * 2) >> MAPBLOCKSHIFT;
        let yl = (viletryy - bmaporgy - MAXRADIUS * 2) >> MAPBLOCKSHIFT;
        let yh = (viletryy - bmaporgy + MAXRADIUS * 2) >> MAPBLOCKSHIFT;

        vileobj = actor;
        for bx in xl..=xh {
            for by in yl..=yh {
                // Call PIT_VileCheck to check whether object is a corpse
                // that canbe raised.
                if !P_BlockThingsIterator(bx, by, PIT_VileCheck) {
                    // got one!
                    let temp = (*actor).target;
                    (*actor).target = corpsehit;
                    A_FaceTarget(actor);
                    (*actor).target = temp;

                    P_SetMobjState(actor, S_VILE_HEAL1);
                    S_StartSound(snd(corpsehit), sfx_slop);
                    let info = (*corpsehit).info;

                    P_SetMobjState(corpsehit, (*info).raisestate);
                    (*corpsehit).height <<= 2;
                    (*corpsehit).flags = (*info).flags;
                    (*corpsehit).health = (*info).spawnhealth;
                    (*corpsehit).target = null_mut();
                    return;
                }
            }
        }
    }

    // Return to normal attack.
    A_Chase(actor);
}

pub unsafe fn A_VileStart(actor: *mut mobj_t) {
    S_StartSound(snd(actor), sfx_vilatk);
}

pub unsafe fn A_StartFire(actor: *mut mobj_t) {
    S_StartSound(snd(actor), sfx_flamst);
    A_Fire(actor);
}

pub unsafe fn A_FireCrackle(actor: *mut mobj_t) {
    S_StartSound(snd(actor), sfx_flame);
    A_Fire(actor);
}

/// Keep fire in front of player unless out of sight.
pub unsafe fn A_Fire(actor: *mut mobj_t) {
    let dest = (*actor).tracer;
    if dest.is_null() {
        return;
    }
    // don't move it if the vile lost sight
    if !P_CheckSight((*actor).target, dest) {
        return;
    }
    let an = ((*dest).angle >> ANGLETOFINESHIFT) as usize;

    P_UnsetThingPosition(actor);
    (*actor).x = (*dest).x + FixedMul(24 * FRACUNIT, finecosine[an]);
    (*actor).y = (*dest).y + FixedMul(24 * FRACUNIT, finesine[an]);
    (*actor).z = (*dest).z;
    P_SetThingPosition(actor);
}

/// Spawn the hellfire.
pub unsafe fn A_VileTarget(actor: *mut mobj_t) {
    if (*actor).target.is_null() {
        return;
    }
    A_FaceTarget(actor);

    // (sic) the original passes target->x twice
    let fog = P_SpawnMobj((*(*actor).target).x, (*(*actor).target).x, (*(*actor).target).z, MT_FIRE);

    (*actor).tracer = fog;
    (*fog).target = actor;
    (*fog).tracer = (*actor).target;
    A_Fire(fog);
}

pub unsafe fn A_VileAttack(actor: *mut mobj_t) {
    if (*actor).target.is_null() {
        return;
    }
    A_FaceTarget(actor);

    if !P_CheckSight(actor, (*actor).target) {
        return;
    }

    S_StartSound(snd(actor), sfx_barexp);
    P_DamageMobj((*actor).target, actor, actor, 20);
    (*(*actor).target).momz = 1000 * FRACUNIT / (*(*(*actor).target).info).mass;

    let an = ((*actor).angle >> ANGLETOFINESHIFT) as usize;

    let fire = (*actor).tracer;
    if fire.is_null() {
        return;
    }

    // move the fire between the vile and the player
    (*fire).x = (*(*actor).target).x - FixedMul(24 * FRACUNIT, finecosine[an]);
    (*fire).y = (*(*actor).target).y - FixedMul(24 * FRACUNIT, finesine[an]);
    P_RadiusAttack(fire, actor, 70);
}

// Mancubus attack, firing three missiles (bruisers) in three different
// directions? Doesn't look like it.
const FATSPREAD: u32 = ANG90 / 8;

pub unsafe fn A_FatRaise(actor: *mut mobj_t) {
    A_FaceTarget(actor);
    S_StartSound(snd(actor), sfx_manatk);
}

unsafe fn fat_aim(mo: *mut mobj_t) {
    let an = ((*mo).angle >> ANGLETOFINESHIFT) as usize;
    (*mo).momx = FixedMul((*(*mo).info).speed, finecosine[an]);
    (*mo).momy = FixedMul((*(*mo).info).speed, finesine[an]);
}

pub unsafe fn A_FatAttack1(actor: *mut mobj_t) {
    A_FaceTarget(actor);
    // Change direction to ...
    (*actor).angle = (*actor).angle.wrapping_add(FATSPREAD);
    P_SpawnMissile(actor, (*actor).target, MT_FATSHOT);

    let mo = P_SpawnMissile(actor, (*actor).target, MT_FATSHOT);
    (*mo).angle = (*mo).angle.wrapping_add(FATSPREAD);
    fat_aim(mo);
}

pub unsafe fn A_FatAttack2(actor: *mut mobj_t) {
    A_FaceTarget(actor);
    // Now here choose opposite deviation.
    (*actor).angle = (*actor).angle.wrapping_sub(FATSPREAD);
    P_SpawnMissile(actor, (*actor).target, MT_FATSHOT);

    let mo = P_SpawnMissile(actor, (*actor).target, MT_FATSHOT);
    (*mo).angle = (*mo).angle.wrapping_sub(FATSPREAD * 2);
    fat_aim(mo);
}

pub unsafe fn A_FatAttack3(actor: *mut mobj_t) {
    A_FaceTarget(actor);

    let mo = P_SpawnMissile(actor, (*actor).target, MT_FATSHOT);
    (*mo).angle = (*mo).angle.wrapping_sub(FATSPREAD / 2);
    fat_aim(mo);

    let mo = P_SpawnMissile(actor, (*actor).target, MT_FATSHOT);
    (*mo).angle = (*mo).angle.wrapping_add(FATSPREAD / 2);
    fat_aim(mo);
}

// SkullAttack: fly at the player like a missile.
const SKULLSPEED: i32 = 20 * FRACUNIT;

pub unsafe fn A_SkullAttack(actor: *mut mobj_t) {
    if (*actor).target.is_null() {
        return;
    }
    let dest = (*actor).target;
    (*actor).flags |= MF_SKULLFLY;

    S_StartSound(snd(actor), (*(*actor).info).attacksound);
    A_FaceTarget(actor);
    let an = ((*actor).angle >> ANGLETOFINESHIFT) as usize;
    (*actor).momx = FixedMul(SKULLSPEED, finecosine[an]);
    (*actor).momy = FixedMul(SKULLSPEED, finesine[an]);
    let mut dist = P_AproxDistance((*dest).x - (*actor).x, (*dest).y - (*actor).y);
    dist /= SKULLSPEED;
    if dist < 1 {
        dist = 1;
    }
    (*actor).momz = ((*dest).z + ((*dest).height >> 1) - (*actor).z) / dist;
}

/// Spawn a lost soul and launch it at the target.
pub unsafe fn A_PainShootSkull(actor: *mut mobj_t, angle: angle_t) {
    // count total number of skull currently on the level
    let mut count = 0;
    let cap = &raw mut thinkercap;
    let mut currentthinker = thinkercap.next;
    while currentthinker != cap {
        if is_mobj_thinker(currentthinker) && (*(currentthinker as *mut mobj_t)).type_ == MT_SKULL {
            count += 1;
        }
        currentthinker = (*currentthinker).next;
    }

    // if there are allready 20 skulls on the level, don't spit another one
    if count > 20 {
        return;
    }

    // okay, there's playe for another one
    let an = (angle >> ANGLETOFINESHIFT) as usize;
    let prestep = 4 * FRACUNIT + 3 * ((*(*actor).info).radius + mobjinfo[MT_SKULL as usize].radius) / 2;

    let x = (*actor).x + FixedMul(prestep, finecosine[an]);
    let y = (*actor).y + FixedMul(prestep, finesine[an]);
    let z = (*actor).z + 8 * FRACUNIT;

    let newmobj = P_SpawnMobj(x, y, z, MT_SKULL);

    // Check for movements.
    if !P_TryMove(newmobj, (*newmobj).x, (*newmobj).y) {
        // kill it immediately
        P_DamageMobj(newmobj, actor, actor, 10000);
        return;
    }

    (*newmobj).target = (*actor).target;
    A_SkullAttack(newmobj);
}

/// Spawn a lost soul and launch it at the target.
pub unsafe fn A_PainAttack(actor: *mut mobj_t) {
    if (*actor).target.is_null() {
        return;
    }
    A_FaceTarget(actor);
    A_PainShootSkull(actor, (*actor).angle);
}

pub unsafe fn A_PainDie(actor: *mut mobj_t) {
    A_Fall(actor);
    A_PainShootSkull(actor, (*actor).angle.wrapping_add(ANG90));
    A_PainShootSkull(actor, (*actor).angle.wrapping_add(ANG180));
    A_PainShootSkull(actor, (*actor).angle.wrapping_add(ANG270));
}

pub unsafe fn A_Scream(actor: *mut mobj_t) {
    let sound = match (*(*actor).info).deathsound {
        0 => return,
        sfx_podth1 | sfx_podth2 | sfx_podth3 => sfx_podth1 + P_Random() % 3,
        sfx_bgdth1 | sfx_bgdth2 => sfx_bgdth1 + P_Random() % 2,
        s => s,
    };

    // Check for bosses.
    if (*actor).type_ == MT_SPIDER || (*actor).type_ == MT_CYBORG {
        // full volume
        S_StartSound(null_mut(), sound);
    } else {
        S_StartSound(snd(actor), sound);
    }
}

pub unsafe fn A_XScream(actor: *mut mobj_t) {
    S_StartSound(snd(actor), sfx_slop);
}

pub unsafe fn A_Pain(actor: *mut mobj_t) {
    if (*(*actor).info).painsound != 0 {
        S_StartSound(snd(actor), (*(*actor).info).painsound);
    }
}

pub unsafe fn A_Fall(actor: *mut mobj_t) {
    // actor is on ground, it can be walked over
    (*actor).flags &= !MF_SOLID;
    // So change this if corpse objects are meant to be obstacles.
}

pub unsafe fn A_Explode(thingy: *mut mobj_t) {
    P_RadiusAttack(thingy, (*thingy).target, 128);
}

/// Possibly trigger special effects if on first boss level.
pub unsafe fn A_BossDeath(mo: *mut mobj_t) {
    if gamemode == commercial {
        if gamemap != 7 {
            return;
        }
        if (*mo).type_ != MT_FATSO && (*mo).type_ != MT_BABY {
            return;
        }
    } else {
        match gameepisode {
            1 => {
                if gamemap != 8 || (*mo).type_ != MT_BRUISER {
                    return;
                }
            }
            2 => {
                if gamemap != 8 || (*mo).type_ != MT_CYBORG {
                    return;
                }
            }
            3 => {
                if gamemap != 8 || (*mo).type_ != MT_SPIDER {
                    return;
                }
            }
            4 => match gamemap {
                6 => {
                    if (*mo).type_ != MT_CYBORG {
                        return;
                    }
                }
                8 => {
                    if (*mo).type_ != MT_SPIDER {
                        return;
                    }
                }
                _ => return,
            },
            _ => {
                if gamemap != 8 {
                    return;
                }
            }
        }
    }

    // make sure there is a player alive for victory
    let mut i = 0;
    while i < MAXPLAYERS {
        if playeringame[i] && players[i].health > 0 {
            break;
        }
        i += 1;
    }
    if i == MAXPLAYERS {
        return; // no one left alive, so do not end game
    }

    // scan the remaining thinkers to see if all bosses are dead
    let cap = &raw mut thinkercap;
    let mut th = thinkercap.next;
    while th != cap {
        if is_mobj_thinker(th) {
            let mo2 = th as *mut mobj_t;
            if mo2 != mo && (*mo2).type_ == (*mo).type_ && (*mo2).health > 0 {
                // other boss not dead
                return;
            }
        }
        th = (*th).next;
    }

    // victory!
    let mut junk: line_t = zeroed();
    if gamemode == commercial {
        if gamemap == 7 {
            if (*mo).type_ == MT_FATSO {
                junk.tag = 666;
                EV_DoFloor(&mut junk, lowerFloorToLowest);
                return;
            }
            if (*mo).type_ == MT_BABY {
                junk.tag = 667;
                EV_DoFloor(&mut junk, raiseToTexture);
                return;
            }
        }
    } else {
        match gameepisode {
            1 => {
                junk.tag = 666;
                EV_DoFloor(&mut junk, lowerFloorToLowest);
                return;
            }
            4 => match gamemap {
                6 => {
                    junk.tag = 666;
                    EV_DoDoor(&mut junk, blazeOpen);
                    return;
                }
                8 => {
                    junk.tag = 666;
                    EV_DoFloor(&mut junk, lowerFloorToLowest);
                    return;
                }
                _ => {}
            },
            _ => {}
        }
    }
    G_ExitLevel();
}

pub unsafe fn A_Hoof(mo: *mut mobj_t) {
    S_StartSound(snd(mo), sfx_hoof);
    A_Chase(mo);
}

pub unsafe fn A_Metal(mo: *mut mobj_t) {
    S_StartSound(snd(mo), sfx_metal);
    A_Chase(mo);
}

pub unsafe fn A_BabyMetal(mo: *mut mobj_t) {
    S_StartSound(snd(mo), sfx_bspwlk);
    A_Chase(mo);
}

pub unsafe fn A_OpenShotgun2(player: *mut player_t, _psp: *mut pspdef_t) {
    S_StartSound(snd((*player).mo), sfx_dbopn);
}

pub unsafe fn A_LoadShotgun2(player: *mut player_t, _psp: *mut pspdef_t) {
    S_StartSound(snd((*player).mo), sfx_dbload);
}

pub unsafe fn A_CloseShotgun2(player: *mut player_t, psp: *mut pspdef_t) {
    S_StartSound(snd((*player).mo), sfx_dbcls);
    A_ReFire(player, psp);
}

pub static mut braintargets: [*mut mobj_t; 32] = [null_mut(); 32];
pub static mut numbraintargets: i32 = 0;
pub static mut braintargeton: i32 = 0;

pub unsafe fn A_BrainAwake(_mo: *mut mobj_t) {
    // find all the target spots
    numbraintargets = 0;
    braintargeton = 0;

    let cap = &raw mut thinkercap;
    let mut thinker = thinkercap.next;
    while thinker != cap {
        if is_mobj_thinker(thinker) {
            let m = thinker as *mut mobj_t;
            if (*m).type_ == MT_BOSSTARGET && (numbraintargets as usize) < braintargets.len() {
                braintargets[numbraintargets as usize] = m;
                numbraintargets += 1;
            }
        }
        thinker = (*thinker).next;
    }
    S_StartSound(null_mut(), sfx_bossit);
}

pub unsafe fn A_BrainPain(_mo: *mut mobj_t) {
    S_StartSound(null_mut(), sfx_bospn);
}

pub unsafe fn A_BrainScream(mo: *mut mobj_t) {
    let mut x = (*mo).x - 196 * FRACUNIT;
    while x < (*mo).x + 320 * FRACUNIT {
        let y = (*mo).y - 320 * FRACUNIT;
        let z = 128 + P_Random() * 2 * FRACUNIT;
        let th = P_SpawnMobj(x, y, z, MT_ROCKET);
        (*th).momz = P_Random() * 512;

        P_SetMobjState(th, S_BRAINEXPLODE1);

        (*th).tics -= P_Random() & 7;
        if (*th).tics < 1 {
            (*th).tics = 1;
        }
        x += FRACUNIT * 8;
    }
    S_StartSound(null_mut(), sfx_bosdth);
}

pub unsafe fn A_BrainExplode(mo: *mut mobj_t) {
    let x = (*mo).x + (P_Random() - P_Random()) * 2048;
    let y = (*mo).y;
    let z = 128 + P_Random() * 2 * FRACUNIT;
    let th = P_SpawnMobj(x, y, z, MT_ROCKET);
    (*th).momz = P_Random() * 512;

    P_SetMobjState(th, S_BRAINEXPLODE1);

    (*th).tics -= P_Random() & 7;
    if (*th).tics < 1 {
        (*th).tics = 1;
    }
}

pub unsafe fn A_BrainDie(_mo: *mut mobj_t) {
    G_ExitLevel();
}

static mut brainspit_easy: i32 = 0;

pub unsafe fn A_BrainSpit(mo: *mut mobj_t) {
    brainspit_easy ^= 1;
    if gameskill <= sk_easy && brainspit_easy == 0 {
        return;
    }

    // shoot a cube at current target
    let targ = braintargets[braintargeton as usize];
    braintargeton = (braintargeton + 1) % numbraintargets;

    // spawn brain missile
    let newmobj = P_SpawnMissile(mo, targ, MT_SPAWNSHOT);
    (*newmobj).target = targ;
    (*newmobj).reactiontime = (((*targ).y - (*mo).y) / (*newmobj).momy) / (*(*newmobj).state).tics;

    S_StartSound(null_mut(), sfx_bospit);
}

/// travelling cube sound
pub unsafe fn A_SpawnSound(mo: *mut mobj_t) {
    S_StartSound(snd(mo), sfx_boscub);
    A_SpawnFly(mo);
}

pub unsafe fn A_SpawnFly(mo: *mut mobj_t) {
    (*mo).reactiontime -= 1;
    if (*mo).reactiontime != 0 {
        return; // still flying
    }

    let targ = (*mo).target;

    // First spawn teleport fog.
    let fog = P_SpawnMobj((*targ).x, (*targ).y, (*targ).z, MT_SPAWNFIRE);
    S_StartSound(snd(fog), sfx_telept);

    // Randomly select monster to spawn.
    let r = P_Random();

    // Probability distribution (kind of :), decreasing likelihood.
    let type_ = if r < 50 {
        MT_TROOP
    } else if r < 90 {
        MT_SERGEANT
    } else if r < 120 {
        MT_SHADOWS
    } else if r < 130 {
        MT_PAIN
    } else if r < 160 {
        MT_HEAD
    } else if r < 162 {
        MT_VILE
    } else if r < 172 {
        MT_UNDEAD
    } else if r < 192 {
        MT_BABY
    } else if r < 222 {
        MT_FATSO
    } else if r < 246 {
        MT_KNIGHT
    } else {
        MT_BRUISER
    };

    let newmobj = P_SpawnMobj((*targ).x, (*targ).y, (*targ).z, type_);
    if P_LookForPlayers(newmobj, true) {
        P_SetMobjState(newmobj, (*(*newmobj).info).seestate);
    }

    // telefrag anything in this spot
    P_TeleportMove(newmobj, (*newmobj).x, (*newmobj).y);

    // remove self (i.e., cube).
    P_RemoveMobj(mo);
}

pub unsafe fn A_PlayerScream(mo: *mut mobj_t) {
    // Default death sound.
    let mut sound = sfx_pldeth;
    if gamemode == commercial && (*mo).health < -50 {
        // IF THE PLAYER DIES LESS THAN -50% WITHOUT GIBBING
        sound = sfx_pdiehi;
    }
    S_StartSound(snd(mo), sound);
}
