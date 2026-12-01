//! g_game.c: none (the game loop, ticcmd building, level transitions,
//! demos, load/save).

use crate::*;
use core::ffi::c_void;
use core::ptr::null_mut;

/// The original uses 0x2c000 inside screens[1]; this build's structures
/// hold 64-bit pointers, so savegames get a larger, dedicated buffer.
pub const SAVEGAMESIZE: usize = 0x100000;
pub const SAVESTRINGSIZE: usize = 24;

pub static mut gameaction: gameaction_t = ga_nothing;
pub static mut gamestate: gamestate_t = GS_LEVEL;
pub static mut gameskill: skill_t = sk_baby;
pub static mut respawnmonsters: boolean = false;
pub static mut gameepisode: i32 = 0;
pub static mut gamemap: i32 = 0;

pub static mut paused: boolean = false;
/// send a pause event next tic
pub static mut sendpause: boolean = false;
/// send a save event next tic
pub static mut sendsave: boolean = false;
/// ok to save / end game
pub static mut usergame: boolean = false;

/// if true, exit with report on completion
pub static mut timingdemo: boolean = false;
/// for comparative timing purposes
pub static mut nodrawers: boolean = false;
pub static mut noblit: boolean = false;
pub static mut starttime: i32 = 0;

pub static mut viewactive: boolean = false;

/// only if started as net death (2 = altdeath)
pub static mut deathmatch: i32 = 0;
/// only true if packets are broadcast
pub static mut netgame: boolean = false;
pub static mut playeringame: [boolean; MAXPLAYERS] = [false; MAXPLAYERS];
pub static mut players: [player_t; MAXPLAYERS] = [zeroed(); MAXPLAYERS];

/// player taking events and displaying
pub static mut consoleplayer: i32 = 0;
/// view being displayed
pub static mut displayplayer: i32 = 0;
pub static mut gametic: i32 = 0;
/// gametic at level start
pub static mut levelstarttic: i32 = 0;
/// for intermission
pub static mut totalkills: i32 = 0;
pub static mut totalitems: i32 = 0;
pub static mut totalsecret: i32 = 0;

pub static mut demoname: [u8; 32] = [0; 32];
pub static mut demorecording: boolean = false;
pub static mut demoplayback: boolean = false;
pub static mut netdemo: boolean = false;
pub static mut demobuffer: *mut u8 = null_mut();
pub static mut demo_p: *mut u8 = null_mut();
pub static mut demoend: *mut u8 = null_mut();
/// quit after playing a demo from cmdline
pub static mut singledemo: boolean = false;

/// if true, load all graphics at start
pub static mut precache: boolean = true;

/// parms for world map / intermission
pub static mut wminfo: wbstartstruct_t = zeroed();

pub static mut consistancy: [[i16; BACKUPTICS]; MAXPLAYERS] = [[0; BACKUPTICS]; MAXPLAYERS];

pub static mut savebuffer: *mut u8 = null_mut();

// controls (have defaults)
pub static mut key_right: i32 = 0;
pub static mut key_left: i32 = 0;
pub static mut key_up: i32 = 0;
pub static mut key_down: i32 = 0;
pub static mut key_strafeleft: i32 = 0;
pub static mut key_straferight: i32 = 0;
pub static mut key_fire: i32 = 0;
pub static mut key_use: i32 = 0;
pub static mut key_strafe: i32 = 0;
pub static mut key_speed: i32 = 0;

pub static mut mousebfire: i32 = 0;
pub static mut mousebstrafe: i32 = 0;
pub static mut mousebforward: i32 = 0;

pub static mut joybfire: i32 = 0;
pub static mut joybstrafe: i32 = 0;
pub static mut joybuse: i32 = 0;
pub static mut joybspeed: i32 = 0;

const TURBOTHRESHOLD: i8 = 0x32;

pub static mut forwardmove: [fixed_t; 2] = [0x19, 0x32];
pub static mut sidemove: [fixed_t; 2] = [0x18, 0x28];
/// + slow turn
pub static mut angleturn: [fixed_t; 3] = [640, 1280, 320];

#[inline]
unsafe fn MAXPLMOVE() -> fixed_t {
    forwardmove[1]
}

const SLOWTURNTICS: i32 = 6;
const NUMKEYS: usize = 256;

pub static mut gamekeydown: [boolean; NUMKEYS] = [false; NUMKEYS];
/// for accelerative turning
pub static mut turnheld: i32 = 0;

/// mousebuttons = &mousearray[1] in C (allows index -1)
pub static mut mousearray: [boolean; 4] = [false; 4];
#[inline]
pub unsafe fn mousebuttons(i: i32) -> *mut boolean {
    &raw mut mousearray[(i + 1) as usize]
}

// mouse values are used once
pub static mut mousex: i32 = 0;
pub static mut mousey: i32 = 0;

pub static mut dclicktime: i32 = 0;
pub static mut dclickstate: i32 = 0;
pub static mut dclicks: i32 = 0;
pub static mut dclicktime2: i32 = 0;
pub static mut dclickstate2: i32 = 0;
pub static mut dclicks2: i32 = 0;

// joystick values are repeated
pub static mut joyxmove: i32 = 0;
pub static mut joyymove: i32 = 0;
/// joybuttons = &joyarray[1] in C (allows index -1)
pub static mut joyarray: [boolean; 5] = [false; 5];
#[inline]
pub unsafe fn joybuttons(i: i32) -> *mut boolean {
    &raw mut joyarray[(i + 1) as usize]
}

pub static mut savegameslot: i32 = 0;
pub static mut savedescription: [u8; 32] = [0; 32];

const BODYQUESIZE: usize = 32;

pub static mut bodyque: [*mut mobj_t; BODYQUESIZE] = [null_mut(); BODYQUESIZE];
pub static mut bodyqueslot: i32 = 0;

/// for statistics driver
pub static mut statcopy: *mut c_void = null_mut();

pub unsafe fn G_CmdChecksum(cmd: *mut ticcmd_t) -> i32 {
    let mut sum = 0i32;
    let n = core::mem::size_of::<ticcmd_t>() / 4 - 1;
    for i in 0..n {
        sum = sum.wrapping_add((cmd as *const i32).add(i).read_unaligned());
    }
    sum
}

/// Builds a ticcmd from all of the available inputs or reads it from the
/// demo buffer. If recording a demo, write it out.
/// Control scheme (rdoom addition), 0 = classic, 1 = modern:
/// WASD, mouse turns, left click fires, E / Space / right click uses, always
/// run with Shift to walk, wheel changes weapon.
pub static mut modernControls: i32 = 0;
static mut weapon_cycle: i32 = 0;

/// Mouse wheel: next (1) or previous (-1) weapon.
pub unsafe fn G_CycleWeapon(dir: i32) {
    if modernControls & 1 != 0 && gamestate == GS_LEVEL && !menuactive {
        weapon_cycle = (weapon_cycle + dir).clamp(-(NUMWEAPONS as i32), NUMWEAPONS as i32);
    }
}

/// Let go of every key and button (the window lost focus).
pub unsafe fn G_ReleaseInput() {
    gamekeydown = [false; NUMKEYS];
    mousex = 0;
    mousey = 0;
    weapon_cycle = 0;
    mousearray.fill(false);
}

/// The weapon slot (key 1-7, from 0) the wheel asks for, if any.
unsafe fn cycled_slot() -> Option<i32> {
    let steps = weapon_cycle;
    weapon_cycle = 0;
    let p = &raw const players[consoleplayer as usize];
    if steps == 0 || (*p).mo.is_null() || (*p).playerstate != PST_LIVE {
        return None;
    }
    let w = if (*p).pendingweapon != wp_nochange { (*p).pendingweapon } else { (*p).readyweapon };
    let slot_of = |w: i32| match w {
        wp_chainsaw => wp_fist,
        wp_supershotgun => wp_shotgun,
        w => w,
    };
    let owned = |s: i32| {
        (*p).weaponowned[s as usize]
            || (s == wp_fist && (*p).weaponowned[wp_chainsaw as usize])
            || (s == wp_shotgun && gamemode == commercial && (*p).weaponowned[wp_supershotgun as usize])
    };
    let have: Vec<i32> = (wp_fist..=wp_bfg)
        .filter(|&s| owned(s) && !(gamemode == shareware && (s == wp_plasma || s == wp_bfg)))
        .collect();
    let cur = have.iter().position(|&s| s == slot_of(w as i32))? as i32;
    let next = have[(cur + steps).rem_euclid(have.len() as i32) as usize];
    (next != slot_of(w as i32)).then_some(next)
}

pub unsafe fn G_BuildTiccmd(cmd: *mut ticcmd_t) {
    let base = I_BaseTiccmd(); // empty, or external driver
    *cmd = *base;

    (*cmd).consistancy = consistancy[consoleplayer as usize][(maketic % BACKUPTICS as i32) as usize];

    let kd = |k: i32| gamekeydown[(k as usize) & (NUMKEYS - 1)];

    let modern = modernControls & 1 != 0;
    // mousebuttons(-1) is never pressed
    let (mbfire, mbstrafe, mbforward) = if modern { (0, -1, -1) } else { (mousebfire, mousebstrafe, mousebforward) };
    let mk = |k: u8| modern && kd(k as i32);

    let strafe = (!modern && kd(key_strafe)) || *mousebuttons(mbstrafe) || *joybuttons(joybstrafe);
    // classic: Shift runs; modern: always run, Shift walks
    let speed = ((kd(key_speed) != modern) || *joybuttons(joybspeed)) as usize;

    let mut forward = 0;
    let mut side = 0;

    // use two stage accelerative turning on the keyboard and joystick
    if joyxmove < 0 || joyxmove > 0 || kd(key_right) || kd(key_left) {
        turnheld += ticdup;
    } else {
        turnheld = 0;
    }

    let tspeed = if turnheld < SLOWTURNTICS { 2 } else { speed }; // slow turn

    // let movement keys cancel each other out
    if strafe {
        if kd(key_right) {
            side += sidemove[speed];
        }
        if kd(key_left) {
            side -= sidemove[speed];
        }
        if joyxmove > 0 {
            side += sidemove[speed];
        }
        if joyxmove < 0 {
            side -= sidemove[speed];
        }
    } else {
        let mut at = (*cmd).angleturn as i32;
        if kd(key_right) {
            at -= angleturn[tspeed];
        }
        if kd(key_left) {
            at += angleturn[tspeed];
        }
        if joyxmove > 0 {
            at -= angleturn[tspeed];
        }
        if joyxmove < 0 {
            at += angleturn[tspeed];
        }
        (*cmd).angleturn = at as i16;
    }

    if kd(key_up) || mk(b'w') {
        forward += forwardmove[speed];
    }
    if kd(key_down) || mk(b's') {
        forward -= forwardmove[speed];
    }
    if joyymove < 0 {
        forward += forwardmove[speed];
    }
    if joyymove > 0 {
        forward -= forwardmove[speed];
    }
    if kd(key_straferight) || mk(b'd') {
        side += sidemove[speed];
    }
    if kd(key_strafeleft) || mk(b'a') {
        side -= sidemove[speed];
    }

    // buttons
    (*cmd).chatchar = HU_dequeueChatChar() as u8;

    if kd(key_fire) || *mousebuttons(mbfire) || *joybuttons(joybfire) {
        (*cmd).buttons |= BT_ATTACK as u8;
    }

    if kd(key_use) || mk(b'e') || mk(b' ') || (modern && *mousebuttons(1)) || *joybuttons(joybuse) {
        (*cmd).buttons |= BT_USE as u8;
        // clear double clicks if hit use button
        dclicks = 0;
    }

    // chainsaw overrides
    for i in 0..(NUMWEAPONS as i32 - 1) {
        if gamekeydown[(b'1' as i32 + i) as usize] {
            (*cmd).buttons |= BT_CHANGE as u8;
            (*cmd).buttons |= (i << BT_WEAPONSHIFT) as u8;
            break;
        }
    }

    // mouse wheel
    if let Some(slot) = cycled_slot() {
        if (*cmd).buttons & BT_CHANGE as u8 == 0 {
            (*cmd).buttons |= BT_CHANGE as u8;
            (*cmd).buttons |= (slot << BT_WEAPONSHIFT) as u8;
        }
    }

    // mouse
    if *mousebuttons(mbforward) {
        forward += forwardmove[speed];
    }

    // forward double click
    if *mousebuttons(mbforward) as i32 != dclickstate && dclicktime > 1 {
        dclickstate = *mousebuttons(mbforward) as i32;
        if dclickstate != 0 {
            dclicks += 1;
        }
        if dclicks == 2 {
            (*cmd).buttons |= BT_USE as u8;
            dclicks = 0;
        } else {
            dclicktime = 0;
        }
    } else {
        dclicktime += ticdup;
        if dclicktime > 20 {
            dclicks = 0;
            dclickstate = 0;
        }
    }

    // strafe double click
    let bstrafe = (*mousebuttons(mbstrafe) || *joybuttons(joybstrafe)) as i32;
    if bstrafe != dclickstate2 && dclicktime2 > 1 {
        dclickstate2 = bstrafe;
        if dclickstate2 != 0 {
            dclicks2 += 1;
        }
        if dclicks2 == 2 {
            (*cmd).buttons |= BT_USE as u8;
            dclicks2 = 0;
        } else {
            dclicktime2 = 0;
        }
    } else {
        dclicktime2 += ticdup;
        if dclicktime2 > 20 {
            dclicks2 = 0;
            dclickstate2 = 0;
        }
    }

    if !modern {
        forward += mousey;
    }
    if strafe {
        side += mousex * 2;
    } else {
        (*cmd).angleturn = ((*cmd).angleturn as i32 - mousex * 0x8) as i16;
    }

    mousex = 0;
    mousey = 0;

    forward = forward.clamp(-MAXPLMOVE(), MAXPLMOVE());
    side = side.clamp(-MAXPLMOVE(), MAXPLMOVE());

    (*cmd).forwardmove = ((*cmd).forwardmove as i32 + forward) as i8;
    (*cmd).sidemove = ((*cmd).sidemove as i32 + side) as i8;

    // special buttons
    if sendpause {
        sendpause = false;
        (*cmd).buttons = (BT_SPECIAL | BTS_PAUSE) as u8;
    }

    if sendsave {
        sendsave = false;
        (*cmd).buttons = (BT_SPECIAL | BTS_SAVEGAME | (savegameslot << BTS_SAVESHIFT)) as u8;
    }
}

pub unsafe fn G_DoLoadLevel() {
    // Set the sky map. First thing, we have a dummy sky texture name, a
    // flat. The data is in the WAD only because we look for an actual
    // index, instead of simply setting one.
    skyflatnum = R_FlatNumForName(SKYFLATNAME);

    // DOOM determines the sky texture to be used depending on the current
    // episode, and the game version.
    if gamemode == commercial || gamemode == pack_tnt || gamemode == pack_plut {
        skytexture = R_TextureNumForName(c!("SKY3"));
        if gamemap < 12 {
            skytexture = R_TextureNumForName(c!("SKY1"));
        } else if gamemap < 21 {
            skytexture = R_TextureNumForName(c!("SKY2"));
        }
    }

    levelstarttic = gametic; // for time calculation

    if wipegamestate == GS_LEVEL {
        wipegamestate = -1; // force a wipe
    }

    gamestate = GS_LEVEL;

    for i in 0..MAXPLAYERS {
        if playeringame[i] && players[i].playerstate == PST_DEAD {
            players[i].playerstate = PST_REBORN;
        }
        players[i].frags = [0; MAXPLAYERS];
    }

    P_SetupLevel(gameepisode, gamemap, 0, gameskill);
    R_InterpReset();
    displayplayer = consoleplayer; // view the guy you are playing
    starttime = I_GetTime();
    gameaction = ga_nothing;
    Z_CheckHeap();

    // clear cmd building stuff
    gamekeydown = [false; NUMKEYS];
    joyxmove = 0;
    joyymove = 0;
    mousex = 0;
    mousey = 0;
    sendpause = false;
    sendsave = false;
    paused = false;
    // (C clears sizeof(pointer) bytes from mousebuttons/joybuttons)
    mousearray[1..].fill(false);
    joyarray[1..].fill(false);
}

/// Get info needed to make ticcmd_ts for the players.
pub unsafe fn G_Responder(ev: *mut event_t) -> boolean {
    // allow spy mode changes even during the demo
    if gamestate == GS_LEVEL
        && (*ev).type_ == ev_keydown
        && (*ev).data1 == KEY_F12
        && (singledemo || deathmatch == 0)
    {
        // spy mode
        loop {
            displayplayer += 1;
            if displayplayer == MAXPLAYERS as i32 {
                displayplayer = 0;
            }
            if playeringame[displayplayer as usize] || displayplayer == consoleplayer {
                break;
            }
        }
        return true;
    }

    // any other key pops up menu if in demos
    if gameaction == ga_nothing && !singledemo && (demoplayback || gamestate == GS_DEMOSCREEN) {
        if (*ev).type_ == ev_keydown
            || ((*ev).type_ == ev_mouse && (*ev).data1 != 0)
            || ((*ev).type_ == ev_joystick && (*ev).data1 != 0)
        {
            M_StartControlPanel();
            return true;
        }
        return false;
    }

    if gamestate == GS_LEVEL {
        if HU_Responder(ev) {
            return true; // chat ate the event
        }
        if ST_Responder(ev) {
            return true; // status window ate it
        }
        if AM_Responder(ev) {
            return true; // automap ate it
        }
    }

    if gamestate == GS_FINALE && F_Responder(ev) {
        return true; // finale ate the event
    }

    match (*ev).type_ {
        ev_keydown => {
            if (*ev).data1 == KEY_PAUSE {
                sendpause = true;
                return true;
            }
            if ((*ev).data1 as u32) < NUMKEYS as u32 {
                gamekeydown[(*ev).data1 as usize] = true;
            }
            true // eat key down events
        }
        ev_keyup => {
            if ((*ev).data1 as u32) < NUMKEYS as u32 {
                gamekeydown[(*ev).data1 as usize] = false;
            }
            false // always let key up events filter down
        }
        ev_mouse => {
            *mousebuttons(0) = (*ev).data1 & 1 != 0;
            *mousebuttons(1) = (*ev).data1 & 2 != 0;
            *mousebuttons(2) = (*ev).data1 & 4 != 0;
            let (mx, my) = ((*ev).data2 * (mouseSensitivity + 5) / 10, (*ev).data3 * (mouseSensitivity + 5) / 10);
            if modernControls & 1 != 0 {
                // a click in the same tic must not throw the movement away
                mousex += mx;
                mousey += my;
            } else {
                mousex = mx;
                mousey = my;
            }
            true // eat events
        }
        ev_joystick => {
            *joybuttons(0) = (*ev).data1 & 1 != 0;
            *joybuttons(1) = (*ev).data1 & 2 != 0;
            *joybuttons(2) = (*ev).data1 & 4 != 0;
            *joybuttons(3) = (*ev).data1 & 8 != 0;
            joyxmove = (*ev).data2;
            joyymove = (*ev).data3;
            true // eat events
        }
        _ => false,
    }
}

static mut turbomessage: [u8; 80] = [0; 80];

/// Make ticcmd_ts for the players.
pub unsafe fn G_Ticker() {
    // do player reborns if needed
    for i in 0..MAXPLAYERS {
        if playeringame[i] && players[i].playerstate == PST_REBORN {
            G_DoReborn(i as i32);
        }
    }

    // do things to change the game state
    while gameaction != ga_nothing {
        match gameaction {
            ga_loadlevel => G_DoLoadLevel(),
            ga_newgame => G_DoNewGame(),
            ga_loadgame => G_DoLoadGame(),
            ga_savegame => G_DoSaveGame(),
            ga_playdemo => G_DoPlayDemo(),
            ga_completed => G_DoCompleted(),
            ga_victory => F_StartFinale(),
            ga_worlddone => G_DoWorldDone(),
            ga_screenshot => {
                M_ScreenShot();
                gameaction = ga_nothing;
            }
            _ => {}
        }
    }

    // get commands, check consistancy, and build new consistancy check
    let buf = ((gametic / ticdup) % BACKUPTICS as i32) as usize;

    for i in 0..MAXPLAYERS {
        if playeringame[i] {
            let cmd = &raw mut players[i].cmd;

            *cmd = netcmds[i][buf];

            if demoplayback {
                G_ReadDemoTiccmd(cmd);
            }
            if demorecording {
                G_WriteDemoTiccmd(cmd);
            }

            // check for turbo cheats
            if (*cmd).forwardmove > TURBOTHRESHOLD && (gametic & 31) == 0 && ((gametic >> 5) & 3) == i as i32 {
                sprintf!(turbomessage.as_mut_ptr(), "{} is turbo!", cstr(player_names[i]));
                players[consoleplayer as usize].message = turbomessage.as_ptr();
            }

            if netgame && !netdemo && (gametic % ticdup) == 0 {
                if gametic > BACKUPTICS as i32 && consistancy[i][buf] != (*cmd).consistancy {
                    I_Error!(
                        "consistency failure ({} should be {})",
                        (*cmd).consistancy,
                        consistancy[i][buf]
                    );
                }
                if !players[i].mo.is_null() {
                    consistancy[i][buf] = (*players[i].mo).x as i16;
                } else {
                    consistancy[i][buf] = rndindex as i16;
                }
            }
        }
    }

    // check for special buttons
    for i in 0..MAXPLAYERS {
        if playeringame[i] && players[i].cmd.buttons as i32 & BT_SPECIAL != 0 {
            match players[i].cmd.buttons as i32 & BT_SPECIALMASK {
                BTS_PAUSE => {
                    paused = !paused;
                    if paused {
                        S_PauseSound();
                    } else {
                        S_ResumeSound();
                    }
                }
                BTS_SAVEGAME => {
                    if savedescription[0] == 0 {
                        strcpy(savedescription.as_mut_ptr(), c!("NET GAME"));
                    }
                    savegameslot = (players[i].cmd.buttons as i32 & BTS_SAVEMASK) >> BTS_SAVESHIFT;
                    gameaction = ga_savegame;
                }
                _ => {}
            }
        }
    }

    // do main actions
    match gamestate {
        GS_LEVEL => {
            P_Ticker();
            ST_Ticker();
            AM_Ticker();
            HU_Ticker();
        }
        GS_INTERMISSION => WI_Ticker(),
        GS_FINALE => F_Ticker(),
        GS_DEMOSCREEN => D_PageTicker(),
        _ => {}
    }
}

// PLAYER STRUCTURE FUNCTIONS: also see P_SpawnPlayer in P_Things

/// Called at the start. Called by the game initialization functions.
pub unsafe fn G_InitPlayer(player: i32) {
    // clear everything else to defaults
    G_PlayerReborn(player);
}

/// Can when a player completes a level.
pub unsafe fn G_PlayerFinishLevel(player: i32) {
    let p = &raw mut players[player as usize];

    (*p).powers = [0; NUMPOWERS];
    (*p).cards = [false; NUMCARDS];
    (*(*p).mo).flags &= !MF_SHADOW; // cancel invisibility
    (*p).extralight = 0; // cancel gun flashes
    (*p).fixedcolormap = 0; // cancel ir gogles
    (*p).damagecount = 0; // no palette changes
    (*p).bonuscount = 0;
}

/// Called after a player dies. Almost everything is cleared and
/// initialized.
pub unsafe fn G_PlayerReborn(player: i32) {
    let pl = player as usize;
    let frags = players[pl].frags;
    let killcount = players[pl].killcount;
    let itemcount = players[pl].itemcount;
    let secretcount = players[pl].secretcount;

    let p = &raw mut players[pl];
    *p = zeroed();

    players[pl].frags = frags;
    players[pl].killcount = killcount;
    players[pl].itemcount = itemcount;
    players[pl].secretcount = secretcount;

    // don't do anything immediately
    (*p).usedown = 1;
    (*p).attackdown = 1;
    (*p).playerstate = PST_LIVE;
    (*p).health = MAXHEALTH;
    (*p).readyweapon = wp_pistol;
    (*p).pendingweapon = wp_pistol;
    (*p).weaponowned[wp_fist as usize] = true;
    (*p).weaponowned[wp_pistol as usize] = true;
    (*p).ammo[am_clip as usize] = 50;

    for i in 0..NUMAMMO {
        (*p).maxammo[i] = maxammo[i];
    }
}

/// Returns false if the player cannot be respawned at the given
/// mapthing_t spot because something is occupying it.
pub unsafe fn G_CheckSpot(playernum: i32, mthing: *mut mapthing_t) -> boolean {
    let pn = playernum as usize;
    if players[pn].mo.is_null() {
        // first spawn of level, before corpses
        for i in 0..pn {
            if (*players[i].mo).x == ((*mthing).x as i32) << FRACBITS
                && (*players[i].mo).y == ((*mthing).y as i32) << FRACBITS
            {
                return false;
            }
        }
        return true;
    }

    let x = ((*mthing).x as i32) << FRACBITS;
    let y = ((*mthing).y as i32) << FRACBITS;

    if !P_CheckPosition(players[pn].mo, x, y) {
        return false;
    }

    // flush an old corpse if needed
    if bodyqueslot >= BODYQUESIZE as i32 {
        P_RemoveMobj(bodyque[(bodyqueslot % BODYQUESIZE as i32) as usize]);
    }
    bodyque[(bodyqueslot % BODYQUESIZE as i32) as usize] = players[pn].mo;
    bodyqueslot += 1;

    // spawn a teleport fog
    let ss = R_PointInSubsector(x, y);
    let an = (ANG45.wrapping_mul(((*mthing).angle as i32 / 45) as u32)) >> ANGLETOFINESHIFT;

    let mo = P_SpawnMobj(
        x + 20 * finecosine[an as usize],
        y + 20 * finesine[an as usize],
        (*(*ss).sector).floorheight,
        MT_TFOG,
    );

    if players[consoleplayer as usize].viewz != 1 {
        S_StartSound(mo as *mut c_void, sfx_telept); // don't start sound on first frame
    }
    true
}

/// Spawns a player at one of the random death match spots. Called at
/// level load and each death.
pub unsafe fn G_DeathMatchSpawnPlayer(playernum: i32) {
    let selections = deathmatch_p.offset_from(&raw const deathmatchstarts[0]) as i32;
    if selections < 4 {
        I_Error!("Only {} deathmatch spots, 4 required", selections);
    }

    for _j in 0..20 {
        let i = (P_Random() % selections) as usize;
        if G_CheckSpot(playernum, &raw mut deathmatchstarts[i]) {
            deathmatchstarts[i].type_ = (playernum + 1) as i16;
            P_SpawnPlayer(&raw mut deathmatchstarts[i]);
            return;
        }
    }

    // no good spot, so the player will probably get stuck
    P_SpawnPlayer(&raw mut playerstarts[playernum as usize]);
}

pub unsafe fn G_DoReborn(playernum: i32) {
    if !netgame {
        // reload the level from scratch
        gameaction = ga_loadlevel;
    } else {
        // respawn at the start
        let pn = playernum as usize;

        // first dissasociate the corpse
        (*players[pn].mo).player = null_mut();

        // spawn at random spot if in death match
        if deathmatch != 0 {
            G_DeathMatchSpawnPlayer(playernum);
            return;
        }

        if G_CheckSpot(playernum, &raw mut playerstarts[pn]) {
            P_SpawnPlayer(&raw mut playerstarts[pn]);
            return;
        }

        // try to spawn at one of the other players spots
        for i in 0..MAXPLAYERS {
            if G_CheckSpot(playernum, &raw mut playerstarts[i]) {
                playerstarts[i].type_ = (playernum + 1) as i16; // fake as other player
                P_SpawnPlayer(&raw mut playerstarts[i]);
                playerstarts[i].type_ = (i + 1) as i16; // restore
                return;
            }
            // he's going to be inside something.  Too bad.
        }
        P_SpawnPlayer(&raw mut playerstarts[pn]);
    }
}

pub unsafe fn G_ScreenShot() {
    gameaction = ga_screenshot;
}

/// DOOM Par Times
pub static pars: [[i32; 10]; 4] = [
    [0; 10],
    [0, 30, 75, 120, 90, 165, 180, 180, 30, 165],
    [0, 90, 90, 90, 120, 90, 360, 240, 30, 170],
    [0, 90, 45, 90, 150, 90, 90, 165, 30, 135],
];

/// DOOM II Par Times
pub static cpars: [i32; 32] = [
    30, 90, 120, 120, 90, 150, 120, 120, 270, 90, //  1-10
    210, 150, 150, 150, 210, 150, 420, 150, 210, 150, // 11-20
    240, 150, 180, 150, 150, 300, 330, 420, 300, 180, // 21-30
    120, 30, // 31-32
];

pub static mut secretexit: boolean = false;

pub unsafe fn G_ExitLevel() {
    secretexit = false;
    gameaction = ga_completed;
}

/// Here's for the german edition.
pub unsafe fn G_SecretExitLevel() {
    // IF NO WOLF3D LEVELS, NO SECRET EXIT!
    if gamemode == commercial && W_CheckNumForName(c!("map31")) < 0 {
        secretexit = false;
    } else {
        secretexit = true;
    }
    gameaction = ga_completed;
}

pub unsafe fn G_DoCompleted() {
    gameaction = ga_nothing;

    for i in 0..MAXPLAYERS {
        if playeringame[i] {
            G_PlayerFinishLevel(i as i32); // take away cards and stuff
        }
    }

    if automapactive {
        AM_Stop();
    }

    if gamemode != commercial {
        match gamemap {
            8 => {
                gameaction = ga_victory;
                return;
            }
            9 => {
                for i in 0..MAXPLAYERS {
                    players[i].didsecret = true;
                }
            }
            _ => {}
        }
    }

    wminfo.didsecret = players[consoleplayer as usize].didsecret;
    wminfo.epsd = gameepisode - 1;
    wminfo.last = gamemap - 1;

    // wminfo.next is 0 biased, unlike gamemap
    if gamemode == commercial {
        if secretexit {
            match gamemap {
                15 => wminfo.next = 30,
                31 => wminfo.next = 31,
                _ => {}
            }
        } else {
            match gamemap {
                31 | 32 => wminfo.next = 15,
                _ => wminfo.next = gamemap,
            }
        }
    } else if secretexit {
        wminfo.next = 8; // go to secret level
    } else if gamemap == 9 {
        // returning from secret level
        match gameepisode {
            1 => wminfo.next = 3,
            2 => wminfo.next = 5,
            3 => wminfo.next = 6,
            4 => wminfo.next = 2,
            _ => {}
        }
    } else {
        wminfo.next = gamemap; // go to next level
    }

    wminfo.maxkills = totalkills;
    wminfo.maxitems = totalitems;
    wminfo.maxsecret = totalsecret;
    wminfo.maxfrags = 0;
    if gamemode == commercial {
        wminfo.partime = 35 * cpars[(gamemap - 1) as usize];
    } else {
        wminfo.partime = 35 * pars[gameepisode as usize][gamemap as usize];
    }
    wminfo.pnum = consoleplayer;

    for i in 0..MAXPLAYERS {
        wminfo.plyr[i].in_ = playeringame[i];
        wminfo.plyr[i].skills = players[i].killcount;
        wminfo.plyr[i].sitems = players[i].itemcount;
        wminfo.plyr[i].ssecret = players[i].secretcount;
        wminfo.plyr[i].stime = leveltime;
        wminfo.plyr[i].frags = players[i].frags;
    }

    gamestate = GS_INTERMISSION;
    viewactive = false;
    automapactive = false;

    if !statcopy.is_null() {
        *(statcopy as *mut wbstartstruct_t) = wminfo;
    }

    WI_Start(&raw mut wminfo);
}

pub unsafe fn G_WorldDone() {
    gameaction = ga_worlddone;

    if secretexit {
        players[consoleplayer as usize].didsecret = true;
    }

    if gamemode == commercial {
        match gamemap {
            15 | 31 => {
                if secretexit {
                    F_StartFinale();
                }
            }
            6 | 11 | 20 | 30 => F_StartFinale(),
            _ => {}
        }
    }
}

pub unsafe fn G_DoWorldDone() {
    gamestate = GS_LEVEL;
    gamemap = wminfo.next + 1;
    G_DoLoadLevel();
    gameaction = ga_nothing;
    viewactive = true;
}

/// Can be called by the startup code or the menu task.
pub static mut savename: [u8; 256] = [0; 256];

pub unsafe fn G_LoadGame(name: *const u8) {
    strcpy(savename.as_mut_ptr(), name);
    gameaction = ga_loadgame;
}

const VERSIONSIZE: usize = 16;

pub unsafe fn G_DoLoadGame() {
    gameaction = ga_nothing;

    let length = M_ReadFile(savename.as_ptr(), &raw mut savebuffer);
    if length <= 0 {
        return;
    }
    save_p = savebuffer.add(SAVESTRINGSIZE);

    // skip the description field
    let mut vcheck = [0u8; VERSIONSIZE];
    sprintf!(vcheck.as_mut_ptr(), "version {}", VERSION);
    if strcmp(save_p, vcheck.as_ptr()) != 0 {
        return; // bad version
    }
    save_p = save_p.add(VERSIONSIZE);

    let mut next = || {
        let v = *save_p;
        save_p = save_p.add(1);
        v as i32
    };
    gameskill = next();
    gameepisode = next();
    gamemap = next();
    for i in 0..MAXPLAYERS {
        playeringame[i] = next() != 0;
    }

    // load a base level
    G_InitNew(gameskill, gameepisode, gamemap);

    // get the times
    let mut next = || {
        let v = *save_p;
        save_p = save_p.add(1);
        v as i32
    };
    let a = next();
    let b = next();
    let c = next();
    leveltime = (a << 16) + (b << 8) + c;

    // dearchive all the modifications
    P_UnArchivePlayers();
    P_UnArchiveWorld();
    P_UnArchiveThinkers();
    R_InterpReset();
    P_UnArchiveSpecials();

    if *save_p != 0x1d {
        I_Error!("Bad savegame");
    }

    // done
    Z_Free(savebuffer as *mut c_void);

    if setsizeneeded {
        R_ExecuteSetViewSize();
    }

    // draw the pattern into the back screen
    R_FillBackScreen();
}

/// Called by the menu task. Description is a 24 byte text string.
pub unsafe fn G_SaveGame(slot: i32, description: *const u8) {
    savegameslot = slot;
    strcpy(savedescription.as_mut_ptr(), description);
    sendsave = true;
}

static mut savebuf_storage: Vec<u8> = Vec::new();

pub unsafe fn G_DoSaveGame() {
    let name = if M_CheckParm(c!("-cdrom")) != 0 {
        format!("c:\\doomdata\\{}{}.dsg", SAVEGAMENAME, savegameslot)
    } else {
        format!("{}{}.dsg", SAVEGAMENAME, savegameslot)
    };
    let description = savedescription.as_ptr();

    let storage = &mut *(&raw mut savebuf_storage);
    if storage.len() < SAVEGAMESIZE {
        storage.resize(SAVEGAMESIZE, 0);
    }
    savebuffer = storage.as_mut_ptr();
    save_p = savebuffer;

    memcpy(save_p, description, SAVESTRINGSIZE);
    save_p = save_p.add(SAVESTRINGSIZE);
    let mut name2 = [0u8; VERSIONSIZE];
    sprintf!(name2.as_mut_ptr(), "version {}", VERSION);
    memcpy(save_p, name2.as_ptr(), VERSIONSIZE);
    save_p = save_p.add(VERSIONSIZE);

    let mut put = |v: i32| {
        *save_p = v as u8;
        save_p = save_p.add(1);
    };
    put(gameskill);
    put(gameepisode);
    put(gamemap);
    for i in 0..MAXPLAYERS {
        put(playeringame[i] as i32);
    }
    put(leveltime >> 16);
    put(leveltime >> 8);
    put(leveltime);

    P_ArchivePlayers();
    P_ArchiveWorld();
    P_ArchiveThinkers();
    P_ArchiveSpecials();

    *save_p = 0x1d; // consistancy marker
    save_p = save_p.add(1);

    let length = save_p.offset_from(savebuffer) as usize;
    if length > SAVEGAMESIZE {
        I_Error!("Savegame buffer overrun");
    }
    let cname = leak_cstr(&name);
    M_WriteFile(cname, savebuffer as *const c_void, length as i32);
    free(cname);
    gameaction = ga_nothing;
    savedescription[0] = 0;

    players[consoleplayer as usize].message = GGSAVED;

    // draw the pattern into the back screen
    R_FillBackScreen();
}

// G_InitNew: Can be called by the startup code or the menu task,
// consoleplayer, displayplayer, playeringame[] should be set.
pub static mut d_skill: skill_t = 0;
pub static mut d_episode: i32 = 0;
pub static mut d_map: i32 = 0;

pub unsafe fn G_DeferedInitNew(skill: skill_t, episode: i32, map: i32) {
    d_skill = skill;
    d_episode = episode;
    d_map = map;
    gameaction = ga_newgame;
}

pub unsafe fn G_DoNewGame() {
    demoplayback = false;
    netdemo = false;
    netgame = false;
    deathmatch = 0;
    playeringame[1] = false;
    playeringame[2] = false;
    playeringame[3] = false;
    respawnparm = false;
    fastparm = false;
    nomonsters = false;
    consoleplayer = 0;
    G_InitNew(d_skill, d_episode, d_map);
    gameaction = ga_nothing;
}

pub unsafe fn G_InitNew(mut skill: skill_t, mut episode: i32, mut map: i32) {
    if paused {
        paused = false;
        S_ResumeSound();
    }

    if skill > sk_nightmare {
        skill = sk_nightmare;
    }

    // This was quite messy with SPECIAL and commented parts. Supposedly
    // hacks to make the latest edition work. It might not work properly.
    if episode < 1 {
        episode = 1;
    }

    if gamemode == retail {
        if episode > 4 {
            episode = 4;
        }
    } else if gamemode == shareware {
        if episode > 1 {
            episode = 1; // only start episode 1 on shareware
        }
    } else if episode > 3 {
        episode = 3;
    }

    if map < 1 {
        map = 1;
    }
    if map > 9 && gamemode != commercial {
        map = 9;
    }

    M_ClearRandom();

    respawnmonsters = skill == sk_nightmare || respawnparm;

    if fastparm || (skill == sk_nightmare && gameskill != sk_nightmare) {
        for i in S_SARG_RUN1..=S_SARG_PAIN2 {
            states[i as usize].tics >>= 1;
        }
        mobjinfo[MT_BRUISERSHOT as usize].speed = 20 * FRACUNIT;
        mobjinfo[MT_HEADSHOT as usize].speed = 20 * FRACUNIT;
        mobjinfo[MT_TROOPSHOT as usize].speed = 20 * FRACUNIT;
    } else if skill != sk_nightmare && gameskill == sk_nightmare {
        for i in S_SARG_RUN1..=S_SARG_PAIN2 {
            states[i as usize].tics <<= 1;
        }
        mobjinfo[MT_BRUISERSHOT as usize].speed = 15 * FRACUNIT;
        mobjinfo[MT_HEADSHOT as usize].speed = 10 * FRACUNIT;
        mobjinfo[MT_TROOPSHOT as usize].speed = 10 * FRACUNIT;
    }

    // force players to be initialized upon first level load
    for i in 0..MAXPLAYERS {
        players[i].playerstate = PST_REBORN;
    }

    usergame = true; // will be set false if a demo
    paused = false;
    demoplayback = false;
    automapactive = false;
    viewactive = true;
    gameepisode = episode;
    gamemap = map;
    gameskill = skill;

    viewactive = true;

    // set the sky map for the episode
    if gamemode == commercial {
        skytexture = R_TextureNumForName(c!("SKY3"));
        if gamemap < 12 {
            skytexture = R_TextureNumForName(c!("SKY1"));
        } else if gamemap < 21 {
            skytexture = R_TextureNumForName(c!("SKY2"));
        }
    } else {
        match episode {
            1 => skytexture = R_TextureNumForName(c!("SKY1")),
            2 => skytexture = R_TextureNumForName(c!("SKY2")),
            3 => skytexture = R_TextureNumForName(c!("SKY3")),
            4 => skytexture = R_TextureNumForName(c!("SKY4")), // Special Edition sky
            _ => {}
        }
    }

    G_DoLoadLevel();
}

// DEMO RECORDING
const DEMOMARKER: u8 = 0x80;

pub unsafe fn G_ReadDemoTiccmd(cmd: *mut ticcmd_t) {
    if *demo_p == DEMOMARKER {
        // end of demo data stream
        G_CheckDemoStatus();
        return;
    }
    (*cmd).forwardmove = *demo_p as i8;
    demo_p = demo_p.add(1);
    (*cmd).sidemove = *demo_p as i8;
    demo_p = demo_p.add(1);
    (*cmd).angleturn = ((*demo_p as u16) << 8) as i16;
    demo_p = demo_p.add(1);
    (*cmd).buttons = *demo_p;
    demo_p = demo_p.add(1);
}

pub unsafe fn G_WriteDemoTiccmd(cmd: *mut ticcmd_t) {
    if gamekeydown[b'q' as usize] {
        // press q to end demo recording
        G_CheckDemoStatus();
    }
    *demo_p = (*cmd).forwardmove as u8;
    *demo_p.add(1) = (*cmd).sidemove as u8;
    *demo_p.add(2) = (((*cmd).angleturn as i32 + 128) >> 8) as u8;
    *demo_p.add(3) = (*cmd).buttons;

    if demo_p > demoend.sub(16) {
        // no more space
        G_CheckDemoStatus();
        return;
    }

    G_ReadDemoTiccmd(cmd); // make SURE it is exactly the same
}

pub unsafe fn G_RecordDemo(name: *const u8) {
    usergame = false;
    strcpy(demoname.as_mut_ptr(), name);
    strcat(demoname.as_mut_ptr(), c!(".lmp"));
    let mut maxsize = 0x20000;
    let i = M_CheckParm(c!("-maxdemo"));
    if i != 0 && i < myargc - 1 {
        maxsize = atoi(argv(i + 1)) * 1024;
    }
    demobuffer = Z_Malloc(maxsize, PU_STATIC, null_mut()) as *mut u8;
    demoend = demobuffer.add(maxsize as usize);

    demorecording = true;
}

pub unsafe fn G_BeginRecording() {
    demo_p = demobuffer;
    let mut put = |v: i32| {
        *demo_p = v as u8;
        demo_p = demo_p.add(1);
    };

    put(VERSION);
    put(gameskill);
    put(gameepisode);
    put(gamemap);
    put(deathmatch);
    put(respawnparm as i32);
    put(fastparm as i32);
    put(nomonsters as i32);
    put(consoleplayer);

    for i in 0..MAXPLAYERS {
        put(playeringame[i] as i32);
    }
}

pub static mut defdemoname: *const u8 = core::ptr::null();

pub unsafe fn G_DeferedPlayDemo(name: *const u8) {
    defdemoname = name;
    gameaction = ga_playdemo;
}

pub unsafe fn G_DoPlayDemo() {
    gameaction = ga_nothing;
    demobuffer = W_CacheLumpName(defdemoname, PU_STATIC) as *mut u8;
    demo_p = demobuffer;

    let mut next = || {
        let v = *demo_p;
        demo_p = demo_p.add(1);
        v as i32
    };

    // v1.9 demos play identically on 1.10 (Freedoom ships 109 demos).
    let demover = next();
    if demover != VERSION && demover != 109 {
        eprintln!("Demo is from a different game version!");
        gameaction = ga_nothing;
        return;
    }

    let skill = next();
    let episode = next();
    let map = next();
    deathmatch = next();
    respawnparm = next() != 0;
    fastparm = next() != 0;
    nomonsters = next() != 0;
    consoleplayer = next();

    for i in 0..MAXPLAYERS {
        playeringame[i] = next() != 0;
    }
    if playeringame[1] {
        netgame = true;
        netdemo = true;
    }

    // don't spend a lot of time in loadlevel
    precache = false;
    G_InitNew(skill, episode, map);
    precache = true;

    usergame = false;
    demoplayback = true;
}

pub unsafe fn G_TimeDemo(name: *const u8) {
    nodrawers = M_CheckParm(c!("-nodraw")) != 0;
    noblit = M_CheckParm(c!("-noblit")) != 0;
    timingdemo = true;
    singletics = true;

    defdemoname = name;
    gameaction = ga_playdemo;
}

/// Called after a death or level completion to allow demos to be cleaned
/// up. Returns true if a new demo loop action will take place.
pub unsafe fn G_CheckDemoStatus() -> boolean {
    if timingdemo {
        let endtime = I_GetTime();
        I_Error!("timed {} gametics in {} realtics", gametic, endtime - starttime);
    }

    if demoplayback {
        if singledemo {
            I_Quit();
        }

        Z_ChangeTag(demobuffer, PU_CACHE);
        demoplayback = false;
        netdemo = false;
        netgame = false;
        deathmatch = 0;
        playeringame[1] = false;
        playeringame[2] = false;
        playeringame[3] = false;
        respawnparm = false;
        fastparm = false;
        nomonsters = false;
        consoleplayer = 0;
        D_AdvanceDemo();
        return true;
    }

    if demorecording {
        *demo_p = DEMOMARKER;
        demo_p = demo_p.add(1);
        M_WriteFile(demoname.as_ptr(), demobuffer as *const c_void, demo_p.offset_from(demobuffer) as i32);
        Z_Free(demobuffer as *mut c_void);
        demorecording = false;
        I_Error!("Demo {} recorded", cstr(demoname.as_ptr()));
    }

    false
}
