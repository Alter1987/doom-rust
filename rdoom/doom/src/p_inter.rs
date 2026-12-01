//! p_inter.c: handling interactions (i.e., collisions): item pickups,
//! killing and damaging things.

use crate::*;
use core::ffi::c_void;
use core::ptr::null_mut;

const BONUSADD: i32 = 6;

/// a weapon is found with two clip loads, a big item has five clip loads
pub static mut maxammo: [i32; NUMAMMO] = [200, 50, 300, 50];
pub static mut clipammo: [i32; NUMAMMO] = [10, 4, 20, 1];

// GET STUFF

/// Num is the number of clip loads, not the individual count (0= 1/2 clip).
/// Returns false if the ammo can't be picked up at all.
pub unsafe fn P_GiveAmmo(player: *mut player_t, ammo: ammotype_t, mut num: i32) -> boolean {
    if ammo == am_noammo {
        return false;
    }
    if ammo < 0 || ammo > NUMAMMO as i32 {
        I_Error!("P_GiveAmmo: bad type {}", ammo);
    }
    let a = ammo as usize;
    if (*player).ammo[a] == (*player).maxammo[a] {
        return false;
    }
    if num != 0 {
        num *= clipammo[a];
    } else {
        num = clipammo[a] / 2;
    }
    if gameskill == sk_baby || gameskill == sk_nightmare {
        // give double ammo in trainer mode, you'll need in nightmare
        num <<= 1;
    }

    let oldammo = (*player).ammo[a];
    (*player).ammo[a] += num;
    if (*player).ammo[a] > (*player).maxammo[a] {
        (*player).ammo[a] = (*player).maxammo[a];
    }

    // If non zero ammo, don't change up weapons, player was lower on purpose.
    if oldammo != 0 {
        return true;
    }

    // We were down to zero, so select a new weapon.
    // Preferences are not user selectable.
    match ammo {
        am_clip => {
            if (*player).readyweapon == wp_fist {
                if (*player).weaponowned[wp_chaingun as usize] {
                    (*player).pendingweapon = wp_chaingun;
                } else {
                    (*player).pendingweapon = wp_pistol;
                }
            }
        }
        am_shell => {
            if ((*player).readyweapon == wp_fist || (*player).readyweapon == wp_pistol)
                && (*player).weaponowned[wp_shotgun as usize]
            {
                (*player).pendingweapon = wp_shotgun;
            }
        }
        am_cell => {
            if ((*player).readyweapon == wp_fist || (*player).readyweapon == wp_pistol)
                && (*player).weaponowned[wp_plasma as usize]
            {
                (*player).pendingweapon = wp_plasma;
            }
        }
        am_misl => {
            if (*player).readyweapon == wp_fist && (*player).weaponowned[wp_missile as usize] {
                (*player).pendingweapon = wp_missile;
            }
        }
        _ => {}
    }
    true
}

/// The weapon name may have a MF_DROPPED flag ored in.
pub unsafe fn P_GiveWeapon(player: *mut player_t, weapon: weapontype_t, dropped: boolean) -> boolean {
    let w = weapon as usize;
    if netgame && deathmatch != 2 && !dropped {
        // leave placed weapons forever on net games
        if (*player).weaponowned[w] {
            return false;
        }
        (*player).bonuscount += BONUSADD;
        (*player).weaponowned[w] = true;
        if deathmatch != 0 {
            P_GiveAmmo(player, weaponinfo[w].ammo, 5);
        } else {
            P_GiveAmmo(player, weaponinfo[w].ammo, 2);
        }
        (*player).pendingweapon = weapon;
        if player == &raw mut players[consoleplayer as usize] {
            S_StartSound(null_mut(), sfx_wpnup);
        }
        return false;
    }

    let gaveammo = if weaponinfo[w].ammo != am_noammo {
        // give one clip with a dropped weapon, two clips with a found weapon
        if dropped {
            P_GiveAmmo(player, weaponinfo[w].ammo, 1)
        } else {
            P_GiveAmmo(player, weaponinfo[w].ammo, 2)
        }
    } else {
        false
    };

    let gaveweapon = if (*player).weaponowned[w] {
        false
    } else {
        (*player).weaponowned[w] = true;
        (*player).pendingweapon = weapon;
        true
    };
    gaveweapon || gaveammo
}

/// Returns false if the body isn't needed at all.
pub unsafe fn P_GiveBody(player: *mut player_t, num: i32) -> boolean {
    if (*player).health >= MAXHEALTH {
        return false;
    }
    (*player).health += num;
    if (*player).health > MAXHEALTH {
        (*player).health = MAXHEALTH;
    }
    (*(*player).mo).health = (*player).health;
    true
}

/// Returns false if the armor is worse than the current armor.
pub unsafe fn P_GiveArmor(player: *mut player_t, armortype: i32) -> boolean {
    let hits = armortype * 100;
    if (*player).armorpoints >= hits {
        return false; // don't pick up
    }
    (*player).armortype = armortype;
    (*player).armorpoints = hits;
    true
}

pub unsafe fn P_GiveCard(player: *mut player_t, card: card_t) {
    if (*player).cards[card as usize] {
        return;
    }
    (*player).bonuscount = BONUSADD;
    (*player).cards[card as usize] = true;
}

pub unsafe fn P_GivePower(player: *mut player_t, power: i32) -> boolean {
    let p = power as usize;
    if power == pw_invulnerability {
        (*player).powers[p] = INVULNTICS;
        return true;
    }
    if power == pw_invisibility {
        (*player).powers[p] = INVISTICS;
        (*(*player).mo).flags |= MF_SHADOW;
        return true;
    }
    if power == pw_infrared {
        (*player).powers[p] = INFRATICS;
        return true;
    }
    if power == pw_ironfeet {
        (*player).powers[p] = IRONTICS;
        return true;
    }
    if power == pw_strength {
        P_GiveBody(player, 100);
        (*player).powers[p] = 1;
        return true;
    }
    if (*player).powers[p] != 0 {
        return false; // already got it
    }
    (*player).powers[p] = 1;
    true
}

pub unsafe fn P_TouchSpecialThing(special: *mut mobj_t, toucher: *mut mobj_t) {
    let delta = (*special).z - (*toucher).z;
    if delta > (*toucher).height || delta < -8 * FRACUNIT {
        // out of reach
        return;
    }

    let mut sound = sfx_itemup;
    let player = (*toucher).player;

    // Dead thing touching. Can happen with a sliding player corpse.
    if (*toucher).health <= 0 {
        return;
    }

    let p = &mut *player;
    let dropped = (*special).flags & MF_DROPPED != 0;

    // Identify by sprite.
    match (*special).sprite {
        // armor
        SPR_ARM1 => {
            if !P_GiveArmor(player, 1) {
                return;
            }
            p.message = GOTARMOR;
        }
        SPR_ARM2 => {
            if !P_GiveArmor(player, 2) {
                return;
            }
            p.message = GOTMEGA;
        }
        // bonus items
        SPR_BON1 => {
            p.health += 1; // can go over 100%
            if p.health > 200 {
                p.health = 200;
            }
            (*p.mo).health = p.health;
            p.message = GOTHTHBONUS;
        }
        SPR_BON2 => {
            p.armorpoints += 1; // can go over 100%
            if p.armorpoints > 200 {
                p.armorpoints = 200;
            }
            if p.armortype == 0 {
                p.armortype = 1;
            }
            p.message = GOTARMBONUS;
        }
        SPR_SOUL => {
            p.health += 100;
            if p.health > 200 {
                p.health = 200;
            }
            (*p.mo).health = p.health;
            p.message = GOTSUPER;
            sound = sfx_getpow;
        }
        SPR_MEGA => {
            if gamemode != commercial {
                return;
            }
            p.health = 200;
            (*p.mo).health = p.health;
            P_GiveArmor(player, 2);
            p.message = GOTMSPHERE;
            sound = sfx_getpow;
        }
        // cards: leave cards for everyone
        SPR_BKEY | SPR_YKEY | SPR_RKEY | SPR_BSKU | SPR_YSKU | SPR_RSKU => {
            let (card, msg) = match (*special).sprite {
                SPR_BKEY => (it_bluecard, GOTBLUECARD),
                SPR_YKEY => (it_yellowcard, GOTYELWCARD),
                SPR_RKEY => (it_redcard, GOTREDCARD),
                SPR_BSKU => (it_blueskull, GOTBLUESKUL),
                SPR_YSKU => (it_yellowskull, GOTYELWSKUL),
                _ => (it_redskull, GOTREDSKULL),
            };
            if !p.cards[card as usize] {
                p.message = msg;
            }
            P_GiveCard(player, card);
            if netgame {
                return;
            }
        }
        // medikits, heals
        SPR_STIM => {
            if !P_GiveBody(player, 10) {
                return;
            }
            p.message = GOTSTIM;
        }
        SPR_MEDI => {
            if !P_GiveBody(player, 25) {
                return;
            }
            if p.health < 25 {
                p.message = GOTMEDINEED;
            } else {
                p.message = GOTMEDIKIT;
            }
        }
        // power ups
        SPR_PINV => {
            if !P_GivePower(player, pw_invulnerability) {
                return;
            }
            p.message = GOTINVUL;
            sound = sfx_getpow;
        }
        SPR_PSTR => {
            if !P_GivePower(player, pw_strength) {
                return;
            }
            p.message = GOTBERSERK;
            if p.readyweapon != wp_fist {
                p.pendingweapon = wp_fist;
            }
            sound = sfx_getpow;
        }
        SPR_PINS => {
            if !P_GivePower(player, pw_invisibility) {
                return;
            }
            p.message = GOTINVIS;
            sound = sfx_getpow;
        }
        SPR_SUIT => {
            if !P_GivePower(player, pw_ironfeet) {
                return;
            }
            p.message = GOTSUIT;
            sound = sfx_getpow;
        }
        SPR_PMAP => {
            if !P_GivePower(player, pw_allmap) {
                return;
            }
            p.message = GOTMAP;
            sound = sfx_getpow;
        }
        SPR_PVIS => {
            if !P_GivePower(player, pw_infrared) {
                return;
            }
            p.message = GOTVISOR;
            sound = sfx_getpow;
        }
        // ammo
        SPR_CLIP => {
            if !P_GiveAmmo(player, am_clip, if dropped { 0 } else { 1 }) {
                return;
            }
            p.message = GOTCLIP;
        }
        SPR_AMMO => {
            if !P_GiveAmmo(player, am_clip, 5) {
                return;
            }
            p.message = GOTCLIPBOX;
        }
        SPR_ROCK => {
            if !P_GiveAmmo(player, am_misl, 1) {
                return;
            }
            p.message = GOTROCKET;
        }
        SPR_BROK => {
            if !P_GiveAmmo(player, am_misl, 5) {
                return;
            }
            p.message = GOTROCKBOX;
        }
        SPR_CELL => {
            if !P_GiveAmmo(player, am_cell, 1) {
                return;
            }
            p.message = GOTCELL;
        }
        SPR_CELP => {
            if !P_GiveAmmo(player, am_cell, 5) {
                return;
            }
            p.message = GOTCELLBOX;
        }
        SPR_SHEL => {
            if !P_GiveAmmo(player, am_shell, 1) {
                return;
            }
            p.message = GOTSHELLS;
        }
        SPR_SBOX => {
            if !P_GiveAmmo(player, am_shell, 5) {
                return;
            }
            p.message = GOTSHELLBOX;
        }
        SPR_BPAK => {
            if !p.backpack {
                for i in 0..NUMAMMO {
                    p.maxammo[i] *= 2;
                }
                p.backpack = true;
            }
            for i in 0..NUMAMMO as i32 {
                P_GiveAmmo(player, i, 1);
            }
            p.message = GOTBACKPACK;
        }
        // weapons
        SPR_BFUG => {
            if !P_GiveWeapon(player, wp_bfg, false) {
                return;
            }
            p.message = GOTBFG9000;
            sound = sfx_wpnup;
        }
        SPR_MGUN => {
            if !P_GiveWeapon(player, wp_chaingun, dropped) {
                return;
            }
            p.message = GOTCHAINGUN;
            sound = sfx_wpnup;
        }
        SPR_CSAW => {
            if !P_GiveWeapon(player, wp_chainsaw, false) {
                return;
            }
            p.message = GOTCHAINSAW;
            sound = sfx_wpnup;
        }
        SPR_LAUN => {
            if !P_GiveWeapon(player, wp_missile, false) {
                return;
            }
            p.message = GOTLAUNCHER;
            sound = sfx_wpnup;
        }
        SPR_PLAS => {
            if !P_GiveWeapon(player, wp_plasma, false) {
                return;
            }
            p.message = GOTPLASMA;
            sound = sfx_wpnup;
        }
        SPR_SHOT => {
            if !P_GiveWeapon(player, wp_shotgun, dropped) {
                return;
            }
            p.message = GOTSHOTGUN;
            sound = sfx_wpnup;
        }
        SPR_SGN2 => {
            if !P_GiveWeapon(player, wp_supershotgun, dropped) {
                return;
            }
            p.message = GOTSHOTGUN2;
            sound = sfx_wpnup;
        }
        _ => I_Error!("P_SpecialThing: Unknown gettable thing"),
    }

    if (*special).flags & MF_COUNTITEM != 0 {
        p.itemcount += 1;
    }
    P_RemoveMobj(special);
    p.bonuscount += BONUSADD;
    if player == &raw mut players[consoleplayer as usize] {
        S_StartSound(null_mut(), sound);
    }
}

pub unsafe fn P_KillMobj(source: *mut mobj_t, target: *mut mobj_t) {
    (*target).flags &= !(MF_SHOOTABLE | MF_FLOAT | MF_SKULLFLY);

    if (*target).type_ != MT_SKULL {
        (*target).flags &= !MF_NOGRAVITY;
    }
    (*target).flags |= MF_CORPSE | MF_DROPOFF;
    (*target).height >>= 2;

    let players_base = &raw mut players[0];
    if !source.is_null() && !(*source).player.is_null() {
        // count for intermission
        if (*target).flags & MF_COUNTKILL != 0 {
            (*(*source).player).killcount += 1;
        }
        if !(*target).player.is_null() {
            (*(*source).player).frags[(*target).player.offset_from(players_base) as usize] += 1;
        }
    } else if !netgame && (*target).flags & MF_COUNTKILL != 0 {
        // count all monster deaths, even those caused by other monsters
        players[0].killcount += 1;
    }

    if !(*target).player.is_null() {
        // count environment kills against you
        if source.is_null() {
            let idx = (*target).player.offset_from(players_base) as usize;
            (*(*target).player).frags[idx] += 1;
        }
        (*target).flags &= !MF_SOLID;
        (*(*target).player).playerstate = PST_DEAD;
        P_DropWeapon((*target).player);

        if (*target).player == &raw mut players[consoleplayer as usize] && automapactive {
            // don't die in auto map, switch view prior to dying
            AM_Stop();
        }
    }

    if (*target).health < -(*(*target).info).spawnhealth && (*(*target).info).xdeathstate != 0 {
        P_SetMobjState(target, (*(*target).info).xdeathstate);
    } else {
        P_SetMobjState(target, (*(*target).info).deathstate);
    }
    (*target).tics -= P_Random() & 3;
    if (*target).tics < 1 {
        (*target).tics = 1;
    }

    // Drop stuff. This determines the kind of object spawned during the
    // death frame of a thing.
    let item = match (*target).type_ {
        MT_WOLFSS | MT_POSSESSED => MT_CLIP,
        MT_SHOTGUY => MT_SHOTGUN,
        MT_CHAINGUY => MT_CHAINGUN,
        _ => return,
    };
    let mo = P_SpawnMobj((*target).x, (*target).y, ONFLOORZ, item);
    (*mo).flags |= MF_DROPPED; // special versions of items
}

/// Damages both enemies and players. "inflictor" is the thing that caused
/// the damage (creature or missile, can be NULL for slime etc). "source" is
/// the thing to target after taking damage (creature or NULL).
pub unsafe fn P_DamageMobj(target: *mut mobj_t, inflictor: *mut mobj_t, source: *mut mobj_t, mut damage: i32) {
    if (*target).flags & MF_SHOOTABLE == 0 {
        return; // shouldn't happen...
    }
    if (*target).health <= 0 {
        return;
    }
    if (*target).flags & MF_SKULLFLY != 0 {
        (*target).momx = 0;
        (*target).momy = 0;
        (*target).momz = 0;
    }

    let player = (*target).player;
    if !player.is_null() && gameskill == sk_baby {
        damage >>= 1; // take half damage in trainer mode
    }

    // Some close combat weapons should not inflict thrust and push the
    // victim out of reach, thus kick away unless using the chainsaw.
    if !inflictor.is_null()
        && (*target).flags & MF_NOCLIP == 0
        && (source.is_null() || (*source).player.is_null() || (*(*source).player).readyweapon != wp_chainsaw)
    {
        let mut ang = R_PointToAngle2((*inflictor).x, (*inflictor).y, (*target).x, (*target).y);
        let mut thrust = damage * (FRACUNIT >> 3) * 100 / (*(*target).info).mass;

        // make fall forwards sometimes
        if damage < 40
            && damage > (*target).health
            && (*target).z - (*inflictor).z > 64 * FRACUNIT
            && (P_Random() & 1) != 0
        {
            ang = ang.wrapping_add(ANG180);
            thrust *= 4;
        }
        ang >>= ANGLETOFINESHIFT;
        (*target).momx += FixedMul(thrust, finecosine[ang as usize]);
        (*target).momy += FixedMul(thrust, finesine[ang as usize]);
    }

    // player specific
    if !player.is_null() {
        // end of game hell hack
        if (*(*(*target).subsector).sector).special == 11 && damage >= (*target).health {
            damage = (*target).health - 1;
        }

        // Below certain threshold, ignore damage in GOD mode, or with INVUL power.
        if damage < 1000
            && ((*player).cheats & CF_GODMODE != 0 || (*player).powers[pw_invulnerability as usize] != 0)
        {
            return;
        }

        if (*player).armortype != 0 {
            let mut saved = if (*player).armortype == 1 { damage / 3 } else { damage / 2 };
            if (*player).armorpoints <= saved {
                // armor is used up
                saved = (*player).armorpoints;
                (*player).armortype = 0;
            }
            (*player).armorpoints -= saved;
            damage -= saved;
        }
        (*player).health -= damage; // mirror mobj health here for Dave
        if (*player).health < 0 {
            (*player).health = 0;
        }

        (*player).attacker = source;
        (*player).damagecount += damage; // add damage after armor / invuln
        if (*player).damagecount > 100 {
            (*player).damagecount = 100; // teleport stomp does 10k points...
        }
        let temp = if damage < 100 { damage } else { 100 };
        if player == &raw mut players[consoleplayer as usize] {
            I_Tactile(40, 10, 40 + temp * 2);
        }
    }

    // do the damage
    (*target).health -= damage;
    if (*target).health <= 0 {
        P_KillMobj(source, target);
        return;
    }

    if P_Random() < (*(*target).info).painchance && (*target).flags & MF_SKULLFLY == 0 {
        (*target).flags |= MF_JUSTHIT; // fight back!
        P_SetMobjState(target, (*(*target).info).painstate);
    }

    (*target).reactiontime = 0; // we're awake now...

    if ((*target).threshold == 0 || (*target).type_ == MT_VILE)
        && !source.is_null()
        && source != target
        && (*source).type_ != MT_VILE
    {
        // if not intent on another player, chase after this one
        (*target).target = source;
        (*target).threshold = BASETHRESHOLD;
        if (*target).state == &raw mut states[(*(*target).info).spawnstate as usize]
            && (*(*target).info).seestate != S_NULL
        {
            P_SetMobjState(target, (*(*target).info).seestate);
        }
    }
}

#[allow(dead_code)]
unsafe fn _unused(_: *mut c_void) {}
