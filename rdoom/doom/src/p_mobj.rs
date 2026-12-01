//! p_mobj.c: moving object handling, spawn functions.

use crate::*;
use core::ffi::c_void;
use core::mem::size_of;
use core::ptr::null_mut;

/// Returns true if the mobj is still present.
pub unsafe fn P_SetMobjState(mobj: *mut mobj_t, mut state: statenum_t) -> boolean {
    loop {
        if state == S_NULL {
            (*mobj).state = null_mut();
            P_RemoveMobj(mobj);
            return false;
        }
        let st = &raw mut states[state as usize];
        (*mobj).state = st;
        (*mobj).tics = (*st).tics;
        (*mobj).sprite = (*st).sprite;
        (*mobj).frame = (*st).frame;

        // Modified handling. Call action functions when the state is set
        if let actionf_t::Mobj(f) = (*st).action {
            f(mobj);
        }
        state = (*st).nextstate;
        if (*mobj).tics != 0 {
            break;
        }
    }
    true
}

pub unsafe fn P_ExplodeMissile(mo: *mut mobj_t) {
    (*mo).momx = 0;
    (*mo).momy = 0;
    (*mo).momz = 0;
    P_SetMobjState(mo, mobjinfo[(*mo).type_ as usize].deathstate);
    (*mo).tics -= P_Random() & 3;
    if (*mo).tics < 1 {
        (*mo).tics = 1;
    }
    (*mo).flags &= !MF_MISSILE;
    if (*(*mo).info).deathsound != 0 {
        S_StartSound(mo as *mut c_void, (*(*mo).info).deathsound);
    }
}

const STOPSPEED: i32 = 0x1000;
const FRICTION: i32 = 0xe800;

pub unsafe fn P_XYMovement(mo: *mut mobj_t) {
    if (*mo).momx == 0 && (*mo).momy == 0 {
        if (*mo).flags & MF_SKULLFLY != 0 {
            // the skull slammed into something
            (*mo).flags &= !MF_SKULLFLY;
            (*mo).momx = 0;
            (*mo).momy = 0;
            (*mo).momz = 0;
            P_SetMobjState(mo, (*(*mo).info).spawnstate);
        }
        return;
    }
    let player = (*mo).player;

    (*mo).momx = (*mo).momx.clamp(-MAXMOVE, MAXMOVE);
    (*mo).momy = (*mo).momy.clamp(-MAXMOVE, MAXMOVE);

    let mut xmove = (*mo).momx;
    let mut ymove = (*mo).momy;
    loop {
        let (ptryx, ptryy);
        if xmove > MAXMOVE / 2 || ymove > MAXMOVE / 2 {
            ptryx = (*mo).x + xmove / 2;
            ptryy = (*mo).y + ymove / 2;
            xmove >>= 1;
            ymove >>= 1;
        } else {
            ptryx = (*mo).x + xmove;
            ptryy = (*mo).y + ymove;
            xmove = 0;
            ymove = 0;
        }

        if !P_TryMove(mo, ptryx, ptryy) {
            // blocked move
            if !(*mo).player.is_null() {
                // try to slide along it
                P_SlideMove(mo);
            } else if (*mo).flags & MF_MISSILE != 0 {
                // explode a missile
                if !ceilingline.is_null()
                    && !(*ceilingline).backsector.is_null()
                    && (*(*ceilingline).backsector).ceilingpic as i32 == skyflatnum
                {
                    // Hack to prevent missiles exploding against the sky.
                    // Does not handle sky floors.
                    P_RemoveMobj(mo);
                    return;
                }
                P_ExplodeMissile(mo);
            } else {
                (*mo).momx = 0;
                (*mo).momy = 0;
            }
        }
        if xmove == 0 && ymove == 0 {
            break;
        }
    }

    // slow down
    if !player.is_null() && (*player).cheats & CF_NOMOMENTUM != 0 {
        // debug option for no sliding at all
        (*mo).momx = 0;
        (*mo).momy = 0;
        return;
    }
    if (*mo).flags & (MF_MISSILE | MF_SKULLFLY) != 0 {
        return; // no friction for missiles ever
    }
    if (*mo).z > (*mo).floorz {
        return; // no friction when airborne
    }
    if (*mo).flags & MF_CORPSE != 0 {
        // do not stop sliding if halfway off a step with some momentum
        if (*mo).momx > FRACUNIT / 4
            || (*mo).momx < -FRACUNIT / 4
            || (*mo).momy > FRACUNIT / 4
            || (*mo).momy < -FRACUNIT / 4
        {
            if (*mo).floorz != (*(*(*mo).subsector).sector).floorheight {
                return;
            }
        }
    }

    if (*mo).momx > -STOPSPEED
        && (*mo).momx < STOPSPEED
        && (*mo).momy > -STOPSPEED
        && (*mo).momy < STOPSPEED
        && (player.is_null() || ((*player).cmd.forwardmove == 0 && (*player).cmd.sidemove == 0))
    {
        // if in a walking frame, stop moving
        if !player.is_null() {
            let idx = (*(*player).mo).state.offset_from(&raw const states[0]) as i32;
            if ((idx - S_PLAY_RUN1) as u32) < 4 {
                P_SetMobjState((*player).mo, S_PLAY);
            }
        }
        (*mo).momx = 0;
        (*mo).momy = 0;
    } else {
        (*mo).momx = FixedMul((*mo).momx, FRICTION);
        (*mo).momy = FixedMul((*mo).momy, FRICTION);
    }
}

pub unsafe fn P_ZMovement(mo: *mut mobj_t) {
    // check for smooth step up
    if !(*mo).player.is_null() && (*mo).z < (*mo).floorz {
        (*(*mo).player).viewheight -= (*mo).floorz - (*mo).z;
        (*(*mo).player).deltaviewheight = (VIEWHEIGHT - (*(*mo).player).viewheight) >> 3;
    }

    // adjust height
    (*mo).z += (*mo).momz;

    if (*mo).flags & MF_FLOAT != 0 && !(*mo).target.is_null() {
        // float down towards target if too close
        if (*mo).flags & MF_SKULLFLY == 0 && (*mo).flags & MF_INFLOAT == 0 {
            let dist = P_AproxDistance((*mo).x - (*(*mo).target).x, (*mo).y - (*(*mo).target).y);
            let delta = ((*(*mo).target).z + ((*mo).height >> 1)) - (*mo).z;
            if delta < 0 && dist < -(delta * 3) {
                (*mo).z -= FLOATSPEED;
            } else if delta > 0 && dist < (delta * 3) {
                (*mo).z += FLOATSPEED;
            }
        }
    }

    // clip movement
    if (*mo).z <= (*mo).floorz {
        // hit the floor
        if (*mo).flags & MF_SKULLFLY != 0 {
            // the skull slammed into something
            (*mo).momz = -(*mo).momz;
        }
        if (*mo).momz < 0 {
            if !(*mo).player.is_null() && (*mo).momz < -GRAVITY * 8 {
                // Squat down. Decrease viewheight for a moment after
                // hitting the ground (hard), and utter appropriate sound.
                (*(*mo).player).deltaviewheight = (*mo).momz >> 3;
                S_StartSound(mo as *mut c_void, sfx_oof);
            }
            (*mo).momz = 0;
        }
        (*mo).z = (*mo).floorz;

        if (*mo).flags & MF_MISSILE != 0 && (*mo).flags & MF_NOCLIP == 0 {
            P_ExplodeMissile(mo);
            return;
        }
    } else if (*mo).flags & MF_NOGRAVITY == 0 {
        if (*mo).momz == 0 {
            (*mo).momz = -GRAVITY * 2;
        } else {
            (*mo).momz -= GRAVITY;
        }
    }

    if (*mo).z + (*mo).height > (*mo).ceilingz {
        // hit the ceiling
        if (*mo).momz > 0 {
            (*mo).momz = 0;
        }
        (*mo).z = (*mo).ceilingz - (*mo).height;

        if (*mo).flags & MF_SKULLFLY != 0 {
            // the skull slammed into something
            (*mo).momz = -(*mo).momz;
        }
        if (*mo).flags & MF_MISSILE != 0 && (*mo).flags & MF_NOCLIP == 0 {
            P_ExplodeMissile(mo);
        }
    }
}

pub unsafe fn P_NightmareRespawn(mobj: *mut mobj_t) {
    let x = ((*mobj).spawnpoint.x as i32) << FRACBITS;
    let y = ((*mobj).spawnpoint.y as i32) << FRACBITS;

    // somthing is occupying it's position?
    if !P_CheckPosition(mobj, x, y) {
        return; // no respwan
    }

    // spawn a teleport fog at old spot because of removal of the body?
    let mo = P_SpawnMobj((*mobj).x, (*mobj).y, (*(*(*mobj).subsector).sector).floorheight, MT_TFOG);
    // initiate teleport sound
    S_StartSound(mo as *mut c_void, sfx_telept);

    // spawn a teleport fog at the new spot
    let ss = R_PointInSubsector(x, y);
    let mo = P_SpawnMobj(x, y, (*(*ss).sector).floorheight, MT_TFOG);
    S_StartSound(mo as *mut c_void, sfx_telept);

    // spawn the new monster
    let mthing = &raw mut (*mobj).spawnpoint;

    // spawn it
    let z = if (*(*mobj).info).flags & MF_SPAWNCEILING != 0 { ONCEILINGZ } else { ONFLOORZ };

    // inherit attributes from deceased one
    let mo = P_SpawnMobj(x, y, z, (*mobj).type_);
    (*mo).spawnpoint = (*mobj).spawnpoint;
    (*mo).angle = ANG45.wrapping_mul(((*mthing).angle as i32 / 45) as u32);

    if (*mthing).options as i32 & MTF_AMBUSH != 0 {
        (*mo).flags |= MF_AMBUSH;
    }
    (*mo).reactiontime = 18;

    // remove the old monster,
    P_RemoveMobj(mobj);
}

#[inline]
unsafe fn removed(mobj: *mut mobj_t) -> bool {
    matches!((*mobj).thinker.function, actionf_t::Removed)
}

pub unsafe fn P_MobjThinker(mobj: *mut mobj_t) {
    // momentum movement
    if (*mobj).momx != 0 || (*mobj).momy != 0 || (*mobj).flags & MF_SKULLFLY != 0 {
        P_XYMovement(mobj);
        if removed(mobj) {
            return; // mobj was removed
        }
    }
    if (*mobj).z != (*mobj).floorz || (*mobj).momz != 0 {
        P_ZMovement(mobj);
        if removed(mobj) {
            return; // mobj was removed
        }
    }

    // cycle through states, calling action functions at transitions
    if (*mobj).tics != -1 {
        (*mobj).tics -= 1;
        // you can cycle through multiple states in a tic
        if (*mobj).tics == 0 && !P_SetMobjState(mobj, (*(*mobj).state).nextstate) {
            return; // freed itself
        }
    } else {
        // check for nightmare respawn
        if (*mobj).flags & MF_COUNTKILL == 0 {
            return;
        }
        if !respawnmonsters {
            return;
        }
        (*mobj).movecount += 1;
        if (*mobj).movecount < 12 * 35 {
            return;
        }
        if leveltime & 31 != 0 {
            return;
        }
        if P_Random() > 4 {
            return;
        }
        P_NightmareRespawn(mobj);
    }
}

pub unsafe fn P_SpawnMobj(x: fixed_t, y: fixed_t, z: fixed_t, type_: mobjtype_t) -> *mut mobj_t {
    let mobj = Z_Malloc(size_of::<mobj_t>() as i32, PU_LEVEL, null_mut()) as *mut mobj_t;
    memset(mobj, 0, size_of::<mobj_t>());
    R_InterpForget(mobj);
    let info = &raw mut mobjinfo[type_ as usize];

    (*mobj).type_ = type_;
    (*mobj).info = info;
    (*mobj).x = x;
    (*mobj).y = y;
    (*mobj).radius = (*info).radius;
    (*mobj).height = (*info).height;
    (*mobj).flags = (*info).flags;
    (*mobj).health = (*info).spawnhealth;

    if gameskill != sk_nightmare {
        (*mobj).reactiontime = (*info).reactiontime;
    }
    (*mobj).lastlook = P_Random() % MAXPLAYERS as i32;

    // do not set the state with P_SetMobjState,
    // because action routines can not be called yet
    let st = &raw mut states[(*info).spawnstate as usize];
    (*mobj).state = st;
    (*mobj).tics = (*st).tics;
    (*mobj).sprite = (*st).sprite;
    (*mobj).frame = (*st).frame;

    // set subsector and/or block links
    P_SetThingPosition(mobj);

    (*mobj).floorz = (*(*(*mobj).subsector).sector).floorheight;
    (*mobj).ceilingz = (*(*(*mobj).subsector).sector).ceilingheight;

    (*mobj).z = if z == ONFLOORZ {
        (*mobj).floorz
    } else if z == ONCEILINGZ {
        (*mobj).ceilingz - (*(*mobj).info).height
    } else {
        z
    };

    (*mobj).thinker.function = think!(P_MobjThinker as unsafe fn(*mut mobj_t));
    P_AddThinker(&raw mut (*mobj).thinker);
    mobj
}

pub static mut itemrespawnque: [mapthing_t; ITEMQUESIZE] = [zeroed(); ITEMQUESIZE];
pub static mut itemrespawntime: [i32; ITEMQUESIZE] = [0; ITEMQUESIZE];
pub static mut iquehead: i32 = 0;
pub static mut iquetail: i32 = 0;

pub unsafe fn P_RemoveMobj(mobj: *mut mobj_t) {
    if (*mobj).flags & MF_SPECIAL != 0
        && (*mobj).flags & MF_DROPPED == 0
        && (*mobj).type_ != MT_INV
        && (*mobj).type_ != MT_INS
    {
        itemrespawnque[iquehead as usize] = (*mobj).spawnpoint;
        itemrespawntime[iquehead as usize] = leveltime;
        iquehead = (iquehead + 1) & (ITEMQUESIZE as i32 - 1);

        // lose one off the end?
        if iquehead == iquetail {
            iquetail = (iquetail + 1) & (ITEMQUESIZE as i32 - 1);
        }
    }

    // unlink from sector and block lists
    P_UnsetThingPosition(mobj);
    // stop any playing sound
    S_StopSound(mobj as *mut c_void);
    // free block
    P_RemoveThinker(mobj as *mut thinker_t);
}

pub unsafe fn P_RespawnSpecials() {
    // only respawn items in deathmatch
    if deathmatch != 2 {
        return;
    }
    // nothing left to respawn?
    if iquehead == iquetail {
        return;
    }
    // wait at least 30 seconds
    if leveltime - itemrespawntime[iquetail as usize] < 30 * 35 {
        return;
    }

    let mthing = &raw mut itemrespawnque[iquetail as usize];
    let x = ((*mthing).x as i32) << FRACBITS;
    let y = ((*mthing).y as i32) << FRACBITS;

    // spawn a teleport fog at the new spot
    let ss = R_PointInSubsector(x, y);
    let mo = P_SpawnMobj(x, y, (*(*ss).sector).floorheight, MT_IFOG);
    S_StartSound(mo as *mut c_void, sfx_itmbk);

    // find which type to spawn
    let mut i = 0;
    while i < NUMMOBJTYPES {
        if (*mthing).type_ as i32 == mobjinfo[i as usize].doomednum {
            break;
        }
        i += 1;
    }

    // spawn it
    let z = if mobjinfo[i as usize].flags & MF_SPAWNCEILING != 0 { ONCEILINGZ } else { ONFLOORZ };
    let mo = P_SpawnMobj(x, y, z, i);
    (*mo).spawnpoint = *mthing;
    (*mo).angle = ANG45.wrapping_mul(((*mthing).angle as i32 / 45) as u32);

    // pull it from the que
    iquetail = (iquetail + 1) & (ITEMQUESIZE as i32 - 1);
}

/// Called when a player is spawned on the level. Most of the player
/// structure stays unchanged between levels.
pub unsafe fn P_SpawnPlayer(mthing: *mut mapthing_t) {
    let pnum = (*mthing).type_ as i32 - 1;
    // not playing?
    if !playeringame[pnum as usize] {
        return;
    }
    let p = &raw mut players[pnum as usize];

    if (*p).playerstate == PST_REBORN {
        G_PlayerReborn(pnum);
    }

    let x = ((*mthing).x as i32) << FRACBITS;
    let y = ((*mthing).y as i32) << FRACBITS;
    let z = ONFLOORZ;
    let mobj = P_SpawnMobj(x, y, z, MT_PLAYER);

    // set color translations for player sprites
    if (*mthing).type_ > 1 {
        (*mobj).flags |= pnum << MF_TRANSSHIFT;
    }

    (*mobj).angle = ANG45.wrapping_mul(((*mthing).angle as i32 / 45) as u32);
    (*mobj).player = p;
    (*mobj).health = (*p).health;

    (*p).mo = mobj;
    (*p).playerstate = PST_LIVE;
    (*p).refire = 0;
    (*p).message = core::ptr::null();
    (*p).damagecount = 0;
    (*p).bonuscount = 0;
    (*p).extralight = 0;
    (*p).fixedcolormap = 0;
    (*p).viewheight = VIEWHEIGHT;

    // setup gun psprite
    P_SetupPsprites(p);

    // give all cards in death match mode
    if deathmatch != 0 {
        for i in 0..NUMCARDS {
            (*p).cards[i] = true;
        }
    }

    if pnum == consoleplayer {
        // wake up the status bar
        ST_Start();
        // wake up the heads up text
        HU_Start();
    }
}

/// The fields of the mapthing should already be in host byte order.
pub unsafe fn P_SpawnMapThing(mthing: *mut mapthing_t) {
    let mtype = (*mthing).type_ as i32;

    // count deathmatch start positions
    if mtype == 11 {
        if deathmatch_p < (&raw mut deathmatchstarts[0]).add(10) {
            *deathmatch_p = *mthing;
            deathmatch_p = deathmatch_p.add(1);
        }
        return;
    }

    // check for players specially
    if mtype <= 4 {
        // save spots for respawning in network games
        playerstarts[(mtype - 1) as usize] = *mthing;
        if deathmatch == 0 {
            P_SpawnPlayer(mthing);
        }
        return;
    }

    // check for apropriate skill level
    if !netgame && ((*mthing).options as i32 & 16) != 0 {
        return;
    }
    let bit = if gameskill == sk_baby {
        1
    } else if gameskill == sk_nightmare {
        4
    } else {
        1 << (gameskill - 1)
    };
    if (*mthing).options as i32 & bit == 0 {
        return;
    }

    // find which type to spawn
    let mut i = 0;
    while i < NUMMOBJTYPES {
        if mtype == mobjinfo[i as usize].doomednum {
            break;
        }
        i += 1;
    }
    if i == NUMMOBJTYPES {
        I_Error!(
            "P_SpawnMapThing: Unknown type {} at ({}, {})",
            mtype,
            (*mthing).x,
            (*mthing).y
        );
    }

    // don't spawn keycards and players in deathmatch
    if deathmatch != 0 && mobjinfo[i as usize].flags & MF_NOTDMATCH != 0 {
        return;
    }

    // don't spawn any monsters if -nomonsters
    if nomonsters && (i == MT_SKULL || (mobjinfo[i as usize].flags & MF_COUNTKILL) != 0) {
        return;
    }

    // spawn it
    let x = ((*mthing).x as i32) << FRACBITS;
    let y = ((*mthing).y as i32) << FRACBITS;
    let z = if mobjinfo[i as usize].flags & MF_SPAWNCEILING != 0 { ONCEILINGZ } else { ONFLOORZ };

    let mobj = P_SpawnMobj(x, y, z, i);
    (*mobj).spawnpoint = *mthing;

    if (*mobj).tics > 0 {
        (*mobj).tics = 1 + (P_Random() % (*mobj).tics);
    }
    if (*mobj).flags & MF_COUNTKILL != 0 {
        totalkills += 1;
    }
    if (*mobj).flags & MF_COUNTITEM != 0 {
        totalitems += 1;
    }

    (*mobj).angle = ANG45.wrapping_mul(((*mthing).angle as i32 / 45) as u32);
    if (*mthing).options as i32 & MTF_AMBUSH != 0 {
        (*mobj).flags |= MF_AMBUSH;
    }
}

// GAME SPAWN FUNCTIONS

pub unsafe fn P_SpawnPuff(x: fixed_t, y: fixed_t, mut z: fixed_t) {
    z += (P_Random() - P_Random()) << 10;

    let th = P_SpawnMobj(x, y, z, MT_PUFF);
    (*th).momz = FRACUNIT;
    (*th).tics -= P_Random() & 3;
    if (*th).tics < 1 {
        (*th).tics = 1;
    }

    // don't make punches spark on the wall
    if attackrange == MELEERANGE {
        P_SetMobjState(th, S_PUFF3);
    }
}

pub unsafe fn P_SpawnBlood(x: fixed_t, y: fixed_t, mut z: fixed_t, damage: i32) {
    z += (P_Random() - P_Random()) << 10;
    let th = P_SpawnMobj(x, y, z, MT_BLOOD);
    (*th).momz = FRACUNIT * 2;
    (*th).tics -= P_Random() & 3;
    if (*th).tics < 1 {
        (*th).tics = 1;
    }
    if damage <= 12 && damage >= 9 {
        P_SetMobjState(th, S_BLOOD2);
    } else if damage < 9 {
        P_SetMobjState(th, S_BLOOD3);
    }
}

/// Moves the missile forward a bit and possibly explodes it right there.
pub unsafe fn P_CheckMissileSpawn(th: *mut mobj_t) {
    (*th).tics -= P_Random() & 3;
    if (*th).tics < 1 {
        (*th).tics = 1;
    }

    // move a little forward so an angle can be computed if it
    // immediately explodes
    (*th).x += (*th).momx >> 1;
    (*th).y += (*th).momy >> 1;
    (*th).z += (*th).momz >> 1;

    if !P_TryMove(th, (*th).x, (*th).y) {
        P_ExplodeMissile(th);
    }
}

pub unsafe fn P_SpawnMissile(source: *mut mobj_t, dest: *mut mobj_t, type_: mobjtype_t) -> *mut mobj_t {
    let th = P_SpawnMobj((*source).x, (*source).y, (*source).z + 4 * 8 * FRACUNIT, type_);

    if (*(*th).info).seesound != 0 {
        S_StartSound(th as *mut c_void, (*(*th).info).seesound);
    }

    (*th).target = source; // where it came from
    let mut an = R_PointToAngle2((*source).x, (*source).y, (*dest).x, (*dest).y);

    // fuzzy player
    if (*dest).flags & MF_SHADOW != 0 {
        an = an.wrapping_add(((P_Random() - P_Random()) << 20) as u32);
    }

    (*th).angle = an;
    an >>= ANGLETOFINESHIFT;
    (*th).momx = FixedMul((*(*th).info).speed, finecosine[an as usize]);
    (*th).momy = FixedMul((*(*th).info).speed, finesine[an as usize]);

    let mut dist = P_AproxDistance((*dest).x - (*source).x, (*dest).y - (*source).y);
    dist /= (*(*th).info).speed;
    if dist < 1 {
        dist = 1;
    }
    (*th).momz = ((*dest).z - (*source).z) / dist;
    P_CheckMissileSpawn(th);
    th
}

/// Tries to aim at a nearby monster.
pub unsafe fn P_SpawnPlayerMissile(source: *mut mobj_t, type_: mobjtype_t) {
    // see which target is to be aimed at
    let mut an = (*source).angle;
    let mut slope = P_AimLineAttack(source, an, 16 * 64 * FRACUNIT);

    if linetarget.is_null() {
        an = an.wrapping_add(1 << 26);
        slope = P_AimLineAttack(source, an, 16 * 64 * FRACUNIT);
        if linetarget.is_null() {
            an = an.wrapping_sub(2 << 26);
            slope = P_AimLineAttack(source, an, 16 * 64 * FRACUNIT);
        }
        if linetarget.is_null() {
            an = (*source).angle;
            slope = 0;
        }
    }

    let x = (*source).x;
    let y = (*source).y;
    let z = (*source).z + 4 * 8 * FRACUNIT;

    let th = P_SpawnMobj(x, y, z, type_);
    if (*(*th).info).seesound != 0 {
        S_StartSound(th as *mut c_void, (*(*th).info).seesound);
    }
    (*th).target = source;
    (*th).angle = an;
    (*th).momx = FixedMul((*(*th).info).speed, finecosine[(an >> ANGLETOFINESHIFT) as usize]);
    (*th).momy = FixedMul((*(*th).info).speed, finesine[(an >> ANGLETOFINESHIFT) as usize]);
    (*th).momz = FixedMul((*(*th).info).speed, slope);

    P_CheckMissileSpawn(th);
}
