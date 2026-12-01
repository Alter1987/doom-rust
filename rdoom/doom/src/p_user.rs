//! p_user.c: player related stuff. Bobbing POV/weapon, movement.
//! Pending weapon.

use crate::*;

/// Index of the special effects (INVUL inverse) map.
const INVERSECOLORMAP: i32 = 32;

/// 16 pixels of bob
const MAXBOB: i32 = 0x100000;

pub static mut onground: boolean = false;

/// Moves the given origin along a given angle.
pub unsafe fn P_Thrust(player: *mut player_t, angle: angle_t, move_: fixed_t) {
    let angle = (angle >> ANGLETOFINESHIFT) as usize;
    (*(*player).mo).momx += FixedMul(move_, finecosine[angle]);
    (*(*player).mo).momy += FixedMul(move_, finesine[angle]);
}

/// Calculate the walking / running height adjustment.
pub unsafe fn P_CalcHeight(player: *mut player_t) {
    let p = &mut *player;
    let mo = &mut *p.mo;

    // Regular movement bobbing (needs to be calculated for gun swing even
    // if not on ground).
    p.bob = FixedMul(mo.momx, mo.momx) + FixedMul(mo.momy, mo.momy);
    p.bob >>= 2;
    if p.bob > MAXBOB {
        p.bob = MAXBOB;
    }

    if (p.cheats & CF_NOMOMENTUM) != 0 || !onground {
        p.viewz = mo.z + VIEWHEIGHT;
        if p.viewz > mo.ceilingz - 4 * FRACUNIT {
            p.viewz = mo.ceilingz - 4 * FRACUNIT;
        }
        p.viewz = mo.z + p.viewheight;
        return;
    }

    let angle = ((FINEANGLES / 20 * leveltime) & FINEMASK) as usize;
    let bob = FixedMul(p.bob / 2, finesine[angle]);

    // move viewheight
    if p.playerstate == PST_LIVE {
        p.viewheight += p.deltaviewheight;
        if p.viewheight > VIEWHEIGHT {
            p.viewheight = VIEWHEIGHT;
            p.deltaviewheight = 0;
        }
        if p.viewheight < VIEWHEIGHT / 2 {
            p.viewheight = VIEWHEIGHT / 2;
            if p.deltaviewheight <= 0 {
                p.deltaviewheight = 1;
            }
        }
        if p.deltaviewheight != 0 {
            p.deltaviewheight += FRACUNIT / 4;
            if p.deltaviewheight == 0 {
                p.deltaviewheight = 1;
            }
        }
    }
    p.viewz = mo.z + p.viewheight + bob;
    if p.viewz > mo.ceilingz - 4 * FRACUNIT {
        p.viewz = mo.ceilingz - 4 * FRACUNIT;
    }
}

pub unsafe fn P_MovePlayer(player: *mut player_t) {
    let cmd = &raw mut (*player).cmd;
    let mo = (*player).mo;

    (*mo).angle = (*mo).angle.wrapping_add(((*cmd).angleturn as i32 as u32) << 16);

    // Do not let the player control movement if not onground.
    onground = (*mo).z <= (*mo).floorz;

    if (*cmd).forwardmove != 0 && onground {
        P_Thrust(player, (*mo).angle, (*cmd).forwardmove as i32 * 2048);
    }
    if (*cmd).sidemove != 0 && onground {
        P_Thrust(player, (*mo).angle.wrapping_sub(ANG90), (*cmd).sidemove as i32 * 2048);
    }
    if ((*cmd).forwardmove != 0 || (*cmd).sidemove != 0) && (*mo).state == &raw mut states[S_PLAY as usize] {
        P_SetMobjState(mo, S_PLAY_RUN1);
    }
}

const ANG5: u32 = ANG90 / 18;

/// Fall on your face when dying. Decrease POV height to floor height.
pub unsafe fn P_DeathThink(player: *mut player_t) {
    P_MovePsprites(player);

    // fall to the ground
    if (*player).viewheight > 6 * FRACUNIT {
        (*player).viewheight -= FRACUNIT;
    }
    if (*player).viewheight < 6 * FRACUNIT {
        (*player).viewheight = 6 * FRACUNIT;
    }
    (*player).deltaviewheight = 0;
    onground = (*(*player).mo).z <= (*(*player).mo).floorz;
    P_CalcHeight(player);

    let mo = (*player).mo;
    let attacker = (*player).attacker;
    if !attacker.is_null() && attacker != mo {
        let angle = R_PointToAngle2((*mo).x, (*mo).y, (*attacker).x, (*attacker).y);
        let delta = angle.wrapping_sub((*mo).angle);

        if delta < ANG5 || delta > ANG5.wrapping_neg() {
            // Looking at killer, so fade damage flash down.
            (*mo).angle = angle;
            if (*player).damagecount != 0 {
                (*player).damagecount -= 1;
            }
        } else if delta < ANG180 {
            (*mo).angle = (*mo).angle.wrapping_add(ANG5);
        } else {
            (*mo).angle = (*mo).angle.wrapping_sub(ANG5);
        }
    } else if (*player).damagecount != 0 {
        (*player).damagecount -= 1;
    }

    if (*player).cmd.buttons as i32 & BT_USE != 0 {
        (*player).playerstate = PST_REBORN;
    }
}

pub unsafe fn P_PlayerThink(player: *mut player_t) {
    let p = &mut *player;

    // fixme: do this in the cheat code
    if p.cheats & CF_NOCLIP != 0 {
        (*p.mo).flags |= MF_NOCLIP;
    } else {
        (*p.mo).flags &= !MF_NOCLIP;
    }

    // chain saw run forward
    if (*p.mo).flags & MF_JUSTATTACKED != 0 {
        p.cmd.angleturn = 0;
        p.cmd.forwardmove = (0xc800 / 512) as i8;
        p.cmd.sidemove = 0;
        (*p.mo).flags &= !MF_JUSTATTACKED;
    }

    if p.playerstate == PST_DEAD {
        P_DeathThink(player);
        return;
    }

    // Move around. Reactiontime is used to prevent movement for a bit
    // after a teleport.
    if (*p.mo).reactiontime != 0 {
        (*p.mo).reactiontime -= 1;
    } else {
        P_MovePlayer(player);
    }

    P_CalcHeight(player);

    if (*(*(*p.mo).subsector).sector).special != 0 {
        P_PlayerInSpecialSector(player);
    }

    // Check for weapon change. A special event has no other buttons.
    if p.cmd.buttons as i32 & BT_SPECIAL != 0 {
        p.cmd.buttons = 0;
    }

    if p.cmd.buttons as i32 & BT_CHANGE != 0 {
        // The actual changing of the weapon is done when the weapon psprite
        // can do it (read: not in the middle of an attack).
        let mut newweapon = (p.cmd.buttons as i32 & BT_WEAPONMASK) >> BT_WEAPONSHIFT;

        if newweapon == wp_fist
            && p.weaponowned[wp_chainsaw as usize]
            && !(p.readyweapon == wp_chainsaw && p.powers[pw_strength as usize] != 0)
        {
            newweapon = wp_chainsaw;
        }

        if gamemode == commercial
            && newweapon == wp_shotgun
            && p.weaponowned[wp_supershotgun as usize]
            && p.readyweapon != wp_supershotgun
        {
            newweapon = wp_supershotgun;
        }

        if p.weaponowned[newweapon as usize] && newweapon != p.readyweapon {
            // Do not go to plasma or BFG in shareware, even if cheated.
            if (newweapon != wp_plasma && newweapon != wp_bfg) || gamemode != shareware {
                p.pendingweapon = newweapon;
            }
        }
    }

    // check for use
    if p.cmd.buttons as i32 & BT_USE != 0 {
        if p.usedown == 0 {
            P_UseLines(player);
            p.usedown = 1;
        }
    } else {
        p.usedown = 0;
    }

    // cycle psprites
    P_MovePsprites(player);

    // Counters, time dependend power ups.

    // Strength counts up to diminish fade.
    if p.powers[pw_strength as usize] != 0 {
        p.powers[pw_strength as usize] += 1;
    }
    if p.powers[pw_invulnerability as usize] != 0 {
        p.powers[pw_invulnerability as usize] -= 1;
    }
    if p.powers[pw_invisibility as usize] != 0 {
        p.powers[pw_invisibility as usize] -= 1;
        if p.powers[pw_invisibility as usize] == 0 {
            (*p.mo).flags &= !MF_SHADOW;
        }
    }
    if p.powers[pw_infrared as usize] != 0 {
        p.powers[pw_infrared as usize] -= 1;
    }
    if p.powers[pw_ironfeet as usize] != 0 {
        p.powers[pw_ironfeet as usize] -= 1;
    }
    if p.damagecount != 0 {
        p.damagecount -= 1;
    }
    if p.bonuscount != 0 {
        p.bonuscount -= 1;
    }

    // Handling colormaps.
    let inv = p.powers[pw_invulnerability as usize];
    let ir = p.powers[pw_infrared as usize];
    if inv != 0 {
        p.fixedcolormap = if inv > 4 * 32 || (inv & 8) != 0 { INVERSECOLORMAP } else { 0 };
    } else if ir != 0 {
        // almost full bright
        p.fixedcolormap = if ir > 4 * 32 || (ir & 8) != 0 { 1 } else { 0 };
    } else {
        p.fixedcolormap = 0;
    }
}
