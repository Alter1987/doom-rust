//! p_pspr.c: weapon sprite animation, weapon objects. Action functions
//! for weapons.

use crate::*;
use core::ffi::c_void;
use core::ptr::null_mut;

const LOWERSPEED: i32 = FRACUNIT * 6;
const RAISESPEED: i32 = FRACUNIT * 6;
const WEAPONBOTTOM: i32 = 128 * FRACUNIT;
const WEAPONTOP: i32 = 32 * FRACUNIT;

/// plasma cells for a bfg attack
const BFGCELLS: i32 = 40;

#[inline]
fn snd(m: *mut mobj_t) -> *mut c_void {
    m as *mut c_void
}

pub unsafe fn P_SetPsprite(player: *mut player_t, position: usize, mut stnum: statenum_t) {
    let psp = &raw mut (*player).psprites[position];

    loop {
        if stnum == 0 {
            // object removed itself
            (*psp).state = null_mut();
            break;
        }
        let state = &raw mut states[stnum as usize];
        (*psp).state = state;
        (*psp).tics = (*state).tics; // could be 0

        if (*state).misc1 != 0 {
            // coordinate set
            (*psp).sx = (*state).misc1 << FRACBITS;
            (*psp).sy = (*state).misc2 << FRACBITS;
        }

        // Call action routine. Modified handling.
        if let actionf_t::Psp(f) = (*state).action {
            f(player, psp);
            if (*psp).state.is_null() {
                break;
            }
        }
        stnum = (*(*psp).state).nextstate;
        if (*psp).tics != 0 {
            break;
        }
    }
    // an initial state of 0 could cycle through
}

pub static mut swingx: fixed_t = 0;
pub static mut swingy: fixed_t = 0;

pub unsafe fn P_CalcSwing(player: *mut player_t) {
    // OPTIMIZE: tablify this. A LUT would allow for different modes, and
    // add flexibility.
    let swing = (*player).bob;
    let angle = ((FINEANGLES / 70 * leveltime) & FINEMASK) as usize;
    swingx = FixedMul(swing, finesine[angle]);
    let angle = ((FINEANGLES / 70 * leveltime + FINEANGLES / 2) & FINEMASK) as usize;
    swingy = -FixedMul(swingx, finesine[angle]);
}

/// Starts bringing the pending weapon up from the bottom of the screen.
pub unsafe fn P_BringUpWeapon(player: *mut player_t) {
    if (*player).pendingweapon == wp_nochange {
        (*player).pendingweapon = (*player).readyweapon;
    }
    if (*player).pendingweapon == wp_chainsaw {
        S_StartSound(snd((*player).mo), sfx_sawup);
    }
    let newstate = weaponinfo[(*player).pendingweapon as usize].upstate;

    (*player).pendingweapon = wp_nochange;
    (*player).psprites[ps_weapon].sy = WEAPONBOTTOM;

    P_SetPsprite(player, ps_weapon, newstate);
}

/// Returns true if there is enough ammo to shoot. If not, selects the next
/// weapon to use.
pub unsafe fn P_CheckAmmo(player: *mut player_t) -> boolean {
    let p = player;
    let ammo = weaponinfo[(*p).readyweapon as usize].ammo;

    // Minimal amount for one shot varies.
    let count = if (*p).readyweapon == wp_bfg {
        BFGCELLS
    } else if (*p).readyweapon == wp_supershotgun {
        2 // Double barrel.
    } else {
        1 // Regular.
    };

    // Some do not need ammunition anyway.
    // Return if current ammunition sufficient.
    if ammo == am_noammo || (*p).ammo[ammo as usize] >= count {
        return true;
    }

    // Out of ammo, pick a weapon to change to. Preferences are set here.
    let owned = |w: i32| unsafe { (*player).weaponowned[w as usize] };
    let am = |a: i32| unsafe { (*player).ammo[a as usize] };
    loop {
        (*p).pendingweapon = if owned(wp_plasma) && am(am_cell) != 0 && gamemode != shareware {
            wp_plasma
        } else if owned(wp_supershotgun) && am(am_shell) > 2 && gamemode == commercial {
            wp_supershotgun
        } else if owned(wp_chaingun) && am(am_clip) != 0 {
            wp_chaingun
        } else if owned(wp_shotgun) && am(am_shell) != 0 {
            wp_shotgun
        } else if am(am_clip) != 0 {
            wp_pistol
        } else if owned(wp_chainsaw) {
            wp_chainsaw
        } else if owned(wp_missile) && am(am_misl) != 0 {
            wp_missile
        } else if owned(wp_bfg) && am(am_cell) > 40 && gamemode != shareware {
            wp_bfg
        } else {
            // If everything fails.
            wp_fist
        };
        if (*p).pendingweapon != wp_nochange {
            break;
        }
    }

    // Now set appropriate weapon overlay.
    P_SetPsprite(player, ps_weapon, weaponinfo[(*p).readyweapon as usize].downstate);
    false
}

pub unsafe fn P_FireWeapon(player: *mut player_t) {
    if !P_CheckAmmo(player) {
        return;
    }
    P_SetMobjState((*player).mo, S_PLAY_ATK1);
    let newstate = weaponinfo[(*player).readyweapon as usize].atkstate;
    P_SetPsprite(player, ps_weapon, newstate);
    P_NoiseAlert((*player).mo, (*player).mo);
}

/// Player died, so put the weapon away.
pub unsafe fn P_DropWeapon(player: *mut player_t) {
    P_SetPsprite(player, ps_weapon, weaponinfo[(*player).readyweapon as usize].downstate);
}

/// The player can fire the weapon or change to another weapon at this
/// time. Follows after getting weapon up, or after previous attack/fire
/// sequence.
pub unsafe fn A_WeaponReady(player: *mut player_t, psp: *mut pspdef_t) {
    let mo = (*player).mo;
    // get out of attack state
    if (*mo).state == &raw mut states[S_PLAY_ATK1 as usize] || (*mo).state == &raw mut states[S_PLAY_ATK2 as usize]
    {
        P_SetMobjState(mo, S_PLAY);
    }

    if (*player).readyweapon == wp_chainsaw && (*psp).state == &raw mut states[S_SAW as usize] {
        S_StartSound(snd(mo), sfx_sawidl);
    }

    // check for change; if player is dead, put the weapon away
    if (*player).pendingweapon != wp_nochange || (*player).health == 0 {
        // change weapon (pending weapon should allready be validated)
        let newstate = weaponinfo[(*player).readyweapon as usize].downstate;
        P_SetPsprite(player, ps_weapon, newstate);
        return;
    }

    // check for fire; the missile launcher and bfg do not auto fire
    if (*player).cmd.buttons as i32 & BT_ATTACK != 0 {
        if (*player).attackdown == 0 || ((*player).readyweapon != wp_missile && (*player).readyweapon != wp_bfg) {
            (*player).attackdown = 1;
            P_FireWeapon(player);
            return;
        }
    } else {
        (*player).attackdown = 0;
    }

    // bob the weapon based on movement speed
    let mut angle = (128 * leveltime) & FINEMASK;
    (*psp).sx = FRACUNIT + FixedMul((*player).bob, finecosine[angle as usize]);
    angle &= FINEANGLES / 2 - 1;
    (*psp).sy = WEAPONTOP + FixedMul((*player).bob, finesine[angle as usize]);
}

/// The player can re-fire the weapon without lowering it entirely.
pub unsafe fn A_ReFire(player: *mut player_t, _psp: *mut pspdef_t) {
    // check for fire (if a weaponchange is pending, let it go through instead)
    if (*player).cmd.buttons as i32 & BT_ATTACK != 0 && (*player).pendingweapon == wp_nochange && (*player).health != 0
    {
        (*player).refire += 1;
        P_FireWeapon(player);
    } else {
        (*player).refire = 0;
        P_CheckAmmo(player);
    }
}

pub unsafe fn A_CheckReload(player: *mut player_t, _psp: *mut pspdef_t) {
    P_CheckAmmo(player);
}

/// Lowers current weapon, and changes weapon at bottom.
pub unsafe fn A_Lower(player: *mut player_t, psp: *mut pspdef_t) {
    (*psp).sy += LOWERSPEED;

    // Is already down.
    if (*psp).sy < WEAPONBOTTOM {
        return;
    }

    // Player is dead.
    if (*player).playerstate == PST_DEAD {
        (*psp).sy = WEAPONBOTTOM;
        // don't bring weapon back up
        return;
    }

    // The old weapon has been lowered off the screen, so change the weapon
    // and start raising it
    if (*player).health == 0 {
        // Player is dead, so keep the weapon off screen.
        P_SetPsprite(player, ps_weapon, S_NULL);
        return;
    }

    (*player).readyweapon = (*player).pendingweapon;
    P_BringUpWeapon(player);
}

pub unsafe fn A_Raise(player: *mut player_t, psp: *mut pspdef_t) {
    (*psp).sy -= RAISESPEED;
    if (*psp).sy > WEAPONTOP {
        return;
    }
    (*psp).sy = WEAPONTOP;

    // The weapon has been raised all the way, so change to the ready state.
    let newstate = weaponinfo[(*player).readyweapon as usize].readystate;
    P_SetPsprite(player, ps_weapon, newstate);
}

pub unsafe fn A_GunFlash(player: *mut player_t, _psp: *mut pspdef_t) {
    P_SetMobjState((*player).mo, S_PLAY_ATK2);
    P_SetPsprite(player, ps_flash, weaponinfo[(*player).readyweapon as usize].flashstate);
}

// WEAPON ATTACKS

pub unsafe fn A_Punch(player: *mut player_t, _psp: *mut pspdef_t) {
    let mo = (*player).mo;
    let mut damage = (P_Random() % 10 + 1) << 1;
    if (*player).powers[pw_strength as usize] != 0 {
        damage *= 10;
    }
    let mut angle = (*mo).angle;
    angle = angle.wrapping_add(((P_Random() - P_Random()) << 18) as u32);
    let slope = P_AimLineAttack(mo, angle, MELEERANGE);
    P_LineAttack(mo, angle, MELEERANGE, slope, damage);

    // turn to face target
    if !linetarget.is_null() {
        S_StartSound(snd(mo), sfx_punch);
        (*mo).angle = R_PointToAngle2((*mo).x, (*mo).y, (*linetarget).x, (*linetarget).y);
    }
}

pub unsafe fn A_Saw(player: *mut player_t, _psp: *mut pspdef_t) {
    let mo = (*player).mo;
    let damage = 2 * (P_Random() % 10 + 1);
    let mut angle = (*mo).angle;
    angle = angle.wrapping_add(((P_Random() - P_Random()) << 18) as u32);

    // use meleerange + 1 se the puff doesn't skip the flash
    let slope = P_AimLineAttack(mo, angle, MELEERANGE + 1);
    P_LineAttack(mo, angle, MELEERANGE + 1, slope, damage);

    if linetarget.is_null() {
        S_StartSound(snd(mo), sfx_sawful);
        return;
    }
    S_StartSound(snd(mo), sfx_sawhit);

    // turn to face target
    let angle = R_PointToAngle2((*mo).x, (*mo).y, (*linetarget).x, (*linetarget).y);
    let d = angle.wrapping_sub((*mo).angle);
    if d > ANG180 {
        // C: (angle - mo->angle < -ANG90/20), where -ANG90 is unsigned
        if d < ANG90.wrapping_neg() / 20 {
            (*mo).angle = angle.wrapping_add(ANG90 / 21);
        } else {
            (*mo).angle = (*mo).angle.wrapping_sub(ANG90 / 20);
        }
    } else if d > ANG90 / 20 {
        (*mo).angle = angle.wrapping_sub(ANG90 / 21);
    } else {
        (*mo).angle = (*mo).angle.wrapping_add(ANG90 / 20);
    }
    (*mo).flags |= MF_JUSTATTACKED;
}

#[inline]
unsafe fn ready_ammo(player: *mut player_t) -> *mut i32 {
    &raw mut (*player).ammo[weaponinfo[(*player).readyweapon as usize].ammo as usize]
}

pub unsafe fn A_FireMissile(player: *mut player_t, _psp: *mut pspdef_t) {
    *ready_ammo(player) -= 1;
    P_SpawnPlayerMissile((*player).mo, MT_ROCKET);
}

pub unsafe fn A_FireBFG(player: *mut player_t, _psp: *mut pspdef_t) {
    *ready_ammo(player) -= BFGCELLS;
    P_SpawnPlayerMissile((*player).mo, MT_BFG);
}

pub unsafe fn A_FirePlasma(player: *mut player_t, _psp: *mut pspdef_t) {
    *ready_ammo(player) -= 1;
    P_SetPsprite(player, ps_flash, weaponinfo[(*player).readyweapon as usize].flashstate + (P_Random() & 1));
    P_SpawnPlayerMissile((*player).mo, MT_PLASMA);
}

/// Sets a slope so a near miss is at aproximately the height of the
/// intended target.
pub static mut bulletslope: fixed_t = 0;

pub unsafe fn P_BulletSlope(mo: *mut mobj_t) {
    // see which target is to be aimed at
    let mut an = (*mo).angle;
    bulletslope = P_AimLineAttack(mo, an, 16 * 64 * FRACUNIT);

    if linetarget.is_null() {
        an = an.wrapping_add(1 << 26);
        bulletslope = P_AimLineAttack(mo, an, 16 * 64 * FRACUNIT);
        if linetarget.is_null() {
            an = an.wrapping_sub(2 << 26);
            bulletslope = P_AimLineAttack(mo, an, 16 * 64 * FRACUNIT);
        }
    }
}

pub unsafe fn P_GunShot(mo: *mut mobj_t, accurate: boolean) {
    let damage = 5 * (P_Random() % 3 + 1);
    let mut angle = (*mo).angle;
    if !accurate {
        angle = angle.wrapping_add(((P_Random() - P_Random()) << 18) as u32);
    }
    P_LineAttack(mo, angle, MISSILERANGE, bulletslope, damage);
}

pub unsafe fn A_FirePistol(player: *mut player_t, _psp: *mut pspdef_t) {
    S_StartSound(snd((*player).mo), sfx_pistol);
    P_SetMobjState((*player).mo, S_PLAY_ATK2);
    *ready_ammo(player) -= 1;
    P_SetPsprite(player, ps_flash, weaponinfo[(*player).readyweapon as usize].flashstate);
    P_BulletSlope((*player).mo);
    P_GunShot((*player).mo, (*player).refire == 0);
}

pub unsafe fn A_FireShotgun(player: *mut player_t, _psp: *mut pspdef_t) {
    S_StartSound(snd((*player).mo), sfx_shotgn);
    P_SetMobjState((*player).mo, S_PLAY_ATK2);
    *ready_ammo(player) -= 1;
    P_SetPsprite(player, ps_flash, weaponinfo[(*player).readyweapon as usize].flashstate);
    P_BulletSlope((*player).mo);
    for _ in 0..7 {
        P_GunShot((*player).mo, false);
    }
}

pub unsafe fn A_FireShotgun2(player: *mut player_t, _psp: *mut pspdef_t) {
    S_StartSound(snd((*player).mo), sfx_dshtgn);
    P_SetMobjState((*player).mo, S_PLAY_ATK2);
    *ready_ammo(player) -= 2;
    P_SetPsprite(player, ps_flash, weaponinfo[(*player).readyweapon as usize].flashstate);
    P_BulletSlope((*player).mo);

    for _ in 0..20 {
        let damage = 5 * (P_Random() % 3 + 1);
        let mut angle = (*(*player).mo).angle;
        angle = angle.wrapping_add(((P_Random() - P_Random()) << 19) as u32);
        P_LineAttack((*player).mo, angle, MISSILERANGE, bulletslope + ((P_Random() - P_Random()) << 5), damage);
    }
}

pub unsafe fn A_FireCGun(player: *mut player_t, psp: *mut pspdef_t) {
    S_StartSound(snd((*player).mo), sfx_pistol);

    if *ready_ammo(player) == 0 {
        return;
    }
    P_SetMobjState((*player).mo, S_PLAY_ATK2);
    *ready_ammo(player) -= 1;

    let off = (*psp).state.offset_from(&raw const states[S_CHAIN1 as usize]) as i32;
    P_SetPsprite(player, ps_flash, weaponinfo[(*player).readyweapon as usize].flashstate + off);

    P_BulletSlope((*player).mo);
    P_GunShot((*player).mo, (*player).refire == 0);
}

pub unsafe fn A_Light0(player: *mut player_t, _psp: *mut pspdef_t) {
    (*player).extralight = 0;
}

pub unsafe fn A_Light1(player: *mut player_t, _psp: *mut pspdef_t) {
    (*player).extralight = 1;
}

pub unsafe fn A_Light2(player: *mut player_t, _psp: *mut pspdef_t) {
    (*player).extralight = 2;
}

/// Spawn a BFG explosion on every monster in view.
pub unsafe fn A_BFGSpray(mo: *mut mobj_t) {
    // offset angles from its attack angle
    for i in 0..40u32 {
        let an = (*mo).angle.wrapping_sub(ANG90 / 2).wrapping_add((ANG90 / 40).wrapping_mul(i));

        // mo->target is the originator (player) of the missile
        P_AimLineAttack((*mo).target, an, 16 * 64 * FRACUNIT);

        if linetarget.is_null() {
            continue;
        }
        P_SpawnMobj(
            (*linetarget).x,
            (*linetarget).y,
            (*linetarget).z + ((*linetarget).height >> 2),
            MT_EXTRABFG,
        );

        let mut damage = 0;
        for _ in 0..15 {
            damage += (P_Random() & 7) + 1;
        }
        P_DamageMobj(linetarget, (*mo).target, (*mo).target, damage);
    }
}

pub unsafe fn A_BFGsound(player: *mut player_t, _psp: *mut pspdef_t) {
    S_StartSound(snd((*player).mo), sfx_bfg);
}

/// Called at start of level for each player.
pub unsafe fn P_SetupPsprites(player: *mut player_t) {
    // remove all psprites
    for i in 0..NUMPSPRITES {
        (*player).psprites[i].state = null_mut();
    }
    // spawn the gun
    (*player).pendingweapon = (*player).readyweapon;
    P_BringUpWeapon(player);
}

/// Called every tic by player thinking routine.
pub unsafe fn P_MovePsprites(player: *mut player_t) {
    for i in 0..NUMPSPRITES {
        let psp = &raw mut (*player).psprites[i];
        // a null state means not active
        if !(*psp).state.is_null() {
            // drop tic count and possibly change state; a -1 tic count
            // never changes
            if (*psp).tics != -1 {
                (*psp).tics -= 1;
                if (*psp).tics == 0 {
                    P_SetPsprite(player, i, (*(*psp).state).nextstate);
                }
            }
        }
    }
    (*player).psprites[ps_flash].sx = (*player).psprites[ps_weapon].sx;
    (*player).psprites[ps_flash].sy = (*player).psprites[ps_weapon].sy;
}
