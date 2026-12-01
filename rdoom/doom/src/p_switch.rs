//! p_switch.c: switches, buttons. Two-state animation. Exits.

use crate::*;
use core::ffi::c_void;
use core::ptr::null_mut;

macro_rules! sw {
    ($a:literal, $b:literal, $e:literal) => {
        switchlist_t { name1: concat!($a, "\0").as_bytes(), name2: concat!($b, "\0").as_bytes(), episode: $e }
    };
}

/// CHANGE THE TEXTURE OF A WALL SWITCH TO ITS OPPOSITE
pub static alphSwitchList: [switchlist_t; 41] = [
    // Doom shareware episode 1 switches
    sw!("SW1BRCOM", "SW2BRCOM", 1),
    sw!("SW1BRN1", "SW2BRN1", 1),
    sw!("SW1BRN2", "SW2BRN2", 1),
    sw!("SW1BRNGN", "SW2BRNGN", 1),
    sw!("SW1BROWN", "SW2BROWN", 1),
    sw!("SW1COMM", "SW2COMM", 1),
    sw!("SW1COMP", "SW2COMP", 1),
    sw!("SW1DIRT", "SW2DIRT", 1),
    sw!("SW1EXIT", "SW2EXIT", 1),
    sw!("SW1GRAY", "SW2GRAY", 1),
    sw!("SW1GRAY1", "SW2GRAY1", 1),
    sw!("SW1METAL", "SW2METAL", 1),
    sw!("SW1PIPE", "SW2PIPE", 1),
    sw!("SW1SLAD", "SW2SLAD", 1),
    sw!("SW1STARG", "SW2STARG", 1),
    sw!("SW1STON1", "SW2STON1", 1),
    sw!("SW1STON2", "SW2STON2", 1),
    sw!("SW1STONE", "SW2STONE", 1),
    sw!("SW1STRTN", "SW2STRTN", 1),
    // Doom registered episodes 2&3 switches
    sw!("SW1BLUE", "SW2BLUE", 2),
    sw!("SW1CMT", "SW2CMT", 2),
    sw!("SW1GARG", "SW2GARG", 2),
    sw!("SW1GSTON", "SW2GSTON", 2),
    sw!("SW1HOT", "SW2HOT", 2),
    sw!("SW1LION", "SW2LION", 2),
    sw!("SW1SATYR", "SW2SATYR", 2),
    sw!("SW1SKIN", "SW2SKIN", 2),
    sw!("SW1VINE", "SW2VINE", 2),
    sw!("SW1WOOD", "SW2WOOD", 2),
    // Doom II switches
    sw!("SW1PANEL", "SW2PANEL", 3),
    sw!("SW1ROCK", "SW2ROCK", 3),
    sw!("SW1MET2", "SW2MET2", 3),
    sw!("SW1WDMET", "SW2WDMET", 3),
    sw!("SW1BRIK", "SW2BRIK", 3),
    sw!("SW1MOD1", "SW2MOD1", 3),
    sw!("SW1ZIM", "SW2ZIM", 3),
    sw!("SW1STON6", "SW2STON6", 3),
    sw!("SW1TEK", "SW2TEK", 3),
    sw!("SW1MARB", "SW2MARB", 3),
    sw!("SW1SKULL", "SW2SKULL", 3),
    sw!("", "", 0),
];

pub static mut switchlist: [i32; MAXSWITCHES * 2] = [0; MAXSWITCHES * 2];
pub static mut numswitches: i32 = 0;
pub static mut buttonlist: [button_t; MAXBUTTONS] = [zeroed(); MAXBUTTONS];

/// Only called at game initialization.
pub unsafe fn P_InitSwitchList() {
    let episode = if gamemode == registered {
        2
    } else if gamemode == commercial {
        3
    } else {
        1
    };

    let mut index = 0usize;
    for i in 0..MAXSWITCHES.min(alphSwitchList.len()) {
        let s = &alphSwitchList[i];
        if s.episode == 0 {
            numswitches = (index / 2) as i32;
            switchlist[index] = -1;
            break;
        }
        if s.episode <= episode {
            switchlist[index] = R_TextureNumForName(s.name1.as_ptr());
            index += 1;
            switchlist[index] = R_TextureNumForName(s.name2.as_ptr());
            index += 1;
        }
    }
}

/// Start a button counting down till it turns off.
pub unsafe fn P_StartButton(line: *mut line_t, w: bwhere_e, texture: i32, time: i32) {
    // See if button is already pressed
    for i in 0..MAXBUTTONS {
        if buttonlist[i].btimer != 0 && buttonlist[i].line == line {
            return;
        }
    }
    for i in 0..MAXBUTTONS {
        if buttonlist[i].btimer == 0 {
            buttonlist[i].line = line;
            buttonlist[i].where_ = w;
            buttonlist[i].btexture = texture;
            buttonlist[i].btimer = time;
            buttonlist[i].soundorg = (&raw mut (*(*line).frontsector).soundorg) as *mut mobj_t;
            return;
        }
    }
    I_Error!("P_StartButton: no button slots left!");
}

/// Function that changes wall texture. Tell it if switch is ok to use
/// again (1=yes, it's a button).
pub unsafe fn P_ChangeSwitchTexture(line: *mut line_t, useAgain: i32) {
    if useAgain == 0 {
        (*line).special = 0;
    }
    let side = sides.add((*line).sidenum[0] as usize);
    let texTop = (*side).toptexture as i32;
    let texMid = (*side).midtexture as i32;
    let texBot = (*side).bottomtexture as i32;

    let mut sound = sfx_swtchn;

    // EXIT SWITCH?
    if (*line).special == 11 {
        sound = sfx_swtchx;
    }

    // (sic) the original always uses buttonlist[0].soundorg here
    let org = buttonlist[0].soundorg as *mut c_void;

    for i in 0..(numswitches * 2) as usize {
        if switchlist[i] == texTop {
            S_StartSound(org, sound);
            (*side).toptexture = switchlist[i ^ 1] as i16;
            if useAgain != 0 {
                P_StartButton(line, top, switchlist[i], BUTTONTIME);
            }
            return;
        } else if switchlist[i] == texMid {
            S_StartSound(org, sound);
            (*side).midtexture = switchlist[i ^ 1] as i16;
            if useAgain != 0 {
                P_StartButton(line, middle, switchlist[i], BUTTONTIME);
            }
            return;
        } else if switchlist[i] == texBot {
            S_StartSound(org, sound);
            (*side).bottomtexture = switchlist[i ^ 1] as i16;
            if useAgain != 0 {
                P_StartButton(line, bottom, switchlist[i], BUTTONTIME);
            }
            return;
        }
    }
}

/// Called when a thing uses a special line. Only the front sides of lines
/// are usable.
pub unsafe fn P_UseSpecialLine(thing: *mut mobj_t, line: *mut line_t, side: i32) -> boolean {
    // Err... Use the back sides of VERY SPECIAL lines...
    if side != 0 {
        match (*line).special {
            124 => {} // Sliding door open&close (UNUSED?)
            _ => return false,
        }
    }

    // Switches that other things can activate.
    if (*thing).player.is_null() {
        // never open secret doors
        if (*line).flags as i32 & ML_SECRET != 0 {
            return false;
        }
        match (*line).special {
            1 | 32 | 33 | 34 => {} // MANUAL DOOR RAISE / BLUE / RED / YELLOW
            _ => return false,
        }
    }

    let sw = |did: bool, again: i32| {
        if did {
            P_ChangeSwitchTexture(line, again);
        }
    };

    // do something
    match (*line).special {
        // MANUALS
        1 | 26 | 27 | 28 | 31 | 32 | 33 | 34 | 117 | 118 => EV_VerticalDoor(line, thing),

        // SWITCHES
        7 => sw(EV_BuildStairs(line, build8) != 0, 0), // Build Stairs
        9 => sw(EV_DoDonut(line) != 0, 0),             // Change Donut
        11 => {
            // Exit level
            P_ChangeSwitchTexture(line, 0);
            G_ExitLevel();
        }
        14 => sw(EV_DoPlat(line, raiseAndChange, 32) != 0, 0), // Raise Floor 32 and change texture
        15 => sw(EV_DoPlat(line, raiseAndChange, 24) != 0, 0), // Raise Floor 24 and change texture
        18 => sw(EV_DoFloor(line, raiseFloorToNearest) != 0, 0), // Raise Floor to next highest floor
        20 => sw(EV_DoPlat(line, raiseToNearestAndChange, 0) != 0, 0), // Raise Plat next highest floor and change texture
        21 => sw(EV_DoPlat(line, downWaitUpStay, 0) != 0, 0), // PlatDownWaitUpStay
        23 => sw(EV_DoFloor(line, lowerFloorToLowest) != 0, 0), // Lower Floor to Lowest
        29 => sw(EV_DoDoor(line, normal) != 0, 0),           // Raise Door
        41 => sw(EV_DoCeiling(line, lowerToFloor) != 0, 0),  // Lower Ceiling to Floor
        71 => sw(EV_DoFloor(line, turboLower) != 0, 0),      // Turbo Lower Floor
        49 => sw(EV_DoCeiling(line, crushAndRaise) != 0, 0), // Ceiling Crush And Raise
        50 => sw(EV_DoDoor(line, close) != 0, 0),            // Close Door
        51 => {
            // Secret EXIT
            P_ChangeSwitchTexture(line, 0);
            G_SecretExitLevel();
        }
        55 => sw(EV_DoFloor(line, raiseFloorCrush) != 0, 0), // Raise Floor Crush
        101 => sw(EV_DoFloor(line, raiseFloor) != 0, 0),     // Raise Floor
        102 => sw(EV_DoFloor(line, lowerFloor) != 0, 0),     // Lower Floor to Surrounding floor height
        103 => sw(EV_DoDoor(line, open) != 0, 0),            // Open Door
        111 => sw(EV_DoDoor(line, blazeRaise) != 0, 0),      // Blazing Door Raise (faster than TURBO!)
        112 => sw(EV_DoDoor(line, blazeOpen) != 0, 0),       // Blazing Door Open (faster than TURBO!)
        113 => sw(EV_DoDoor(line, blazeClose) != 0, 0),      // Blazing Door Close (faster than TURBO!)
        122 => sw(EV_DoPlat(line, blazeDWUS, 0) != 0, 0),    // Blazing PlatDownWaitUpStay
        127 => sw(EV_BuildStairs(line, turbo16) != 0, 0),    // Build Stairs Turbo 16
        131 => sw(EV_DoFloor(line, raiseFloorTurbo) != 0, 0), // Raise Floor Turbo
        133 | 135 | 137 => sw(EV_DoLockedDoor(line, blazeOpen, thing) != 0, 0), // BlzOpenDoor BLUE/RED/YELLOW
        140 => sw(EV_DoFloor(line, raiseFloor512) != 0, 0), // Raise Floor 512

        // BUTTONS
        42 => sw(EV_DoDoor(line, close) != 0, 1),            // Close Door
        43 => sw(EV_DoCeiling(line, lowerToFloor) != 0, 1),  // Lower Ceiling to Floor
        45 => sw(EV_DoFloor(line, lowerFloor) != 0, 1),      // Lower Floor to Surrounding floor height
        60 => sw(EV_DoFloor(line, lowerFloorToLowest) != 0, 1), // Lower Floor to Lowest
        61 => sw(EV_DoDoor(line, open) != 0, 1),             // Open Door
        62 => sw(EV_DoPlat(line, downWaitUpStay, 1) != 0, 1), // PlatDownWaitUpStay
        63 => sw(EV_DoDoor(line, normal) != 0, 1),           // Raise Door
        64 => sw(EV_DoFloor(line, raiseFloor) != 0, 1),      // Raise Floor to ceiling
        66 => sw(EV_DoPlat(line, raiseAndChange, 24) != 0, 1), // Raise Floor 24 and change texture
        67 => sw(EV_DoPlat(line, raiseAndChange, 32) != 0, 1), // Raise Floor 32 and change texture
        65 => sw(EV_DoFloor(line, raiseFloorCrush) != 0, 1), // Raise Floor Crush
        68 => sw(EV_DoPlat(line, raiseToNearestAndChange, 0) != 0, 1), // Raise Plat to next highest floor and change texture
        69 => sw(EV_DoFloor(line, raiseFloorToNearest) != 0, 1), // Raise Floor to next highest floor
        70 => sw(EV_DoFloor(line, turboLower) != 0, 1),      // Turbo Lower Floor
        114 => sw(EV_DoDoor(line, blazeRaise) != 0, 1),      // Blazing Door Raise (faster than TURBO!)
        115 => sw(EV_DoDoor(line, blazeOpen) != 0, 1),       // Blazing Door Open (faster than TURBO!)
        116 => sw(EV_DoDoor(line, blazeClose) != 0, 1),      // Blazing Door Close (faster than TURBO!)
        123 => sw(EV_DoPlat(line, blazeDWUS, 0) != 0, 1),    // Blazing PlatDownWaitUpStay
        132 => sw(EV_DoFloor(line, raiseFloorTurbo) != 0, 1), // Raise Floor Turbo
        99 | 134 | 136 => sw(EV_DoLockedDoor(line, blazeOpen, thing) != 0, 1), // BlzOpenDoor BLUE/RED/YELLOW
        138 => {
            // Light Turn On
            EV_LightTurnOn(line, 255);
            P_ChangeSwitchTexture(line, 1);
        }
        139 => {
            // Light Turn Off
            EV_LightTurnOn(line, 35);
            P_ChangeSwitchTexture(line, 1);
        }
        _ => {}
    }
    true
}

#[allow(dead_code)]
fn _unused() -> *mut c_void {
    null_mut()
}
