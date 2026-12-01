//! p_doors.c: door animation code (opening/closing). The abandoned
//! sliding-door code (#if 0 in the original) is not ported.

use crate::*;
use core::ffi::c_void;
use core::mem::size_of;
use core::ptr::null_mut;

pub unsafe fn T_VerticalDoor(door: *mut vldoor_t) {
    let d = door;
    match (*d).direction {
        0 => {
            // WAITING
            (*d).topcountdown -= 1;
            if (*d).topcountdown == 0 {
                match (*d).type_ {
                    blazeRaise => {
                        (*d).direction = -1; // time to go back down
                        S_StartSound(sndorg((*d).sector), sfx_bdcls);
                    }
                    normal => {
                        (*d).direction = -1; // time to go back down
                        S_StartSound(sndorg((*d).sector), sfx_dorcls);
                    }
                    close30ThenOpen => {
                        (*d).direction = 1;
                        S_StartSound(sndorg((*d).sector), sfx_doropn);
                    }
                    _ => {}
                }
            }
        }
        2 => {
            // INITIAL WAIT
            (*d).topcountdown -= 1;
            if (*d).topcountdown == 0 && (*d).type_ == raiseIn5Mins {
                (*d).direction = 1;
                (*d).type_ = normal;
                S_StartSound(sndorg((*d).sector), sfx_doropn);
            }
        }
        -1 => {
            // DOWN
            let res = T_MovePlane((*d).sector, (*d).speed, (*(*d).sector).floorheight, false, 1, (*d).direction);
            if res == pastdest {
                match (*d).type_ {
                    blazeRaise | blazeClose => {
                        (*(*d).sector).specialdata = null_mut();
                        P_RemoveThinker(&raw mut (*d).thinker); // unlink and free
                        S_StartSound(sndorg((*d).sector), sfx_bdcls);
                    }
                    normal | close => {
                        (*(*d).sector).specialdata = null_mut();
                        P_RemoveThinker(&raw mut (*d).thinker); // unlink and free
                    }
                    close30ThenOpen => {
                        (*d).direction = 0;
                        (*d).topcountdown = 35 * 30;
                    }
                    _ => {}
                }
            } else if res == crushed {
                match (*d).type_ {
                    blazeClose | close => {} // DO NOT GO BACK UP!
                    _ => {
                        (*d).direction = 1;
                        S_StartSound(sndorg((*d).sector), sfx_doropn);
                    }
                }
            }
        }
        1 => {
            // UP
            let res = T_MovePlane((*d).sector, (*d).speed, (*d).topheight, false, 1, (*d).direction);
            if res == pastdest {
                match (*d).type_ {
                    blazeRaise | normal => {
                        (*d).direction = 0; // wait at top
                        (*d).topcountdown = (*d).topwait;
                    }
                    close30ThenOpen | blazeOpen | open => {
                        (*(*d).sector).specialdata = null_mut();
                        P_RemoveThinker(&raw mut (*d).thinker); // unlink and free
                    }
                    _ => {}
                }
            }
        }
        _ => {}
    }
}

/// Move a locked door up/down.
pub unsafe fn EV_DoLockedDoor(line: *mut line_t, type_: vldoor_e, thing: *mut mobj_t) -> i32 {
    let p = (*thing).player;
    if p.is_null() {
        return 0;
    }
    let (c1, c2, msg) = match (*line).special {
        99 | 133 => (it_bluecard, it_blueskull, PD_BLUEO),     // Blue Lock
        134 | 135 => (it_redcard, it_redskull, PD_REDO),       // Red Lock
        136 | 137 => (it_yellowcard, it_yellowskull, PD_YELLOWO), // Yellow Lock
        _ => return EV_DoDoor(line, type_),
    };
    if !(*p).cards[c1 as usize] && !(*p).cards[c2 as usize] {
        (*p).message = msg;
        S_StartSound(null_mut(), sfx_oof);
        return 0;
    }
    EV_DoDoor(line, type_)
}

unsafe fn new_door(sec: *mut sector_t) -> *mut vldoor_t {
    let door = Z_Malloc(size_of::<vldoor_t>() as i32, PU_LEVSPEC, null_mut()) as *mut vldoor_t;
    P_AddThinker(&raw mut (*door).thinker);
    (*sec).specialdata = door as *mut c_void;
    (*door).thinker.function = think!(T_VerticalDoor as unsafe fn(*mut vldoor_t));
    (*door).sector = sec;
    door
}

pub unsafe fn EV_DoDoor(line: *mut line_t, type_: vldoor_e) -> i32 {
    let mut secnum = -1;
    let mut rtn = 0;

    loop {
        secnum = P_FindSectorFromLineTag(line, secnum);
        if secnum < 0 {
            break;
        }
        let sec = sectors.add(secnum as usize);
        if !(*sec).specialdata.is_null() {
            continue;
        }

        // new door thinker
        rtn = 1;
        let door = new_door(sec);
        (*door).type_ = type_;
        (*door).topwait = VDOORWAIT;
        (*door).speed = VDOORSPEED;

        match type_ {
            blazeClose => {
                (*door).topheight = P_FindLowestCeilingSurrounding(sec) - 4 * FRACUNIT;
                (*door).direction = -1;
                (*door).speed = VDOORSPEED * 4;
                S_StartSound(sndorg((*door).sector), sfx_bdcls);
            }
            close => {
                (*door).topheight = P_FindLowestCeilingSurrounding(sec) - 4 * FRACUNIT;
                (*door).direction = -1;
                S_StartSound(sndorg((*door).sector), sfx_dorcls);
            }
            close30ThenOpen => {
                (*door).topheight = (*sec).ceilingheight;
                (*door).direction = -1;
                S_StartSound(sndorg((*door).sector), sfx_dorcls);
            }
            blazeRaise | blazeOpen => {
                (*door).direction = 1;
                (*door).topheight = P_FindLowestCeilingSurrounding(sec) - 4 * FRACUNIT;
                (*door).speed = VDOORSPEED * 4;
                if (*door).topheight != (*sec).ceilingheight {
                    S_StartSound(sndorg((*door).sector), sfx_bdopn);
                }
            }
            normal | open => {
                (*door).direction = 1;
                (*door).topheight = P_FindLowestCeilingSurrounding(sec) - 4 * FRACUNIT;
                if (*door).topheight != (*sec).ceilingheight {
                    S_StartSound(sndorg((*door).sector), sfx_doropn);
                }
            }
            _ => {}
        }
    }
    rtn
}

/// Open a door manually, no tag value.
pub unsafe fn EV_VerticalDoor(line: *mut line_t, thing: *mut mobj_t) {
    let side = 0; // only front sides can be used

    // Check for locks
    let player = (*thing).player;
    let lock = match (*line).special {
        26 | 32 => Some((it_bluecard, it_blueskull, PD_BLUEK)),     // Blue Lock
        27 | 34 => Some((it_yellowcard, it_yellowskull, PD_YELLOWK)), // Yellow Lock
        28 | 33 => Some((it_redcard, it_redskull, PD_REDK)),        // Red Lock
        _ => None,
    };
    if let Some((c1, c2, msg)) = lock {
        if player.is_null() {
            return;
        }
        if !(*player).cards[c1 as usize] && !(*player).cards[c2 as usize] {
            (*player).message = msg;
            S_StartSound(null_mut(), sfx_oof);
            return;
        }
    }

    // if the sector has an active thinker, use it
    let sec = (*sides.add((*line).sidenum[side ^ 1] as usize)).sector;

    if !(*sec).specialdata.is_null() {
        let door = (*sec).specialdata as *mut vldoor_t;
        match (*line).special {
            // ONLY FOR "RAISE" DOORS, NOT "OPEN"s
            1 | 26 | 27 | 28 | 117 => {
                if (*door).direction == -1 {
                    (*door).direction = 1; // go back up
                } else {
                    if (*thing).player.is_null() {
                        return; // JDC: bad guys never close doors
                    }
                    (*door).direction = -1; // start going down immediately
                }
                return;
            }
            _ => {}
        }
    }

    // for proper sound
    match (*line).special {
        117 | 118 => S_StartSound(sndorg(sec), sfx_bdopn), // BLAZING DOOR RAISE/OPEN
        _ => S_StartSound(sndorg(sec), sfx_doropn),        // NORMAL / LOCKED DOOR SOUND
    }

    // new door thinker
    let door = new_door(sec);
    (*door).direction = 1;
    (*door).speed = VDOORSPEED;
    (*door).topwait = VDOORWAIT;

    match (*line).special {
        1 | 26 | 27 | 28 => (*door).type_ = normal,
        31 | 32 | 33 | 34 => {
            (*door).type_ = open;
            (*line).special = 0;
        }
        117 => {
            // blazing door raise
            (*door).type_ = blazeRaise;
            (*door).speed = VDOORSPEED * 4;
        }
        118 => {
            // blazing door open
            (*door).type_ = blazeOpen;
            (*line).special = 0;
            (*door).speed = VDOORSPEED * 4;
        }
        _ => {}
    }

    // find the top and bottom of the movement range
    (*door).topheight = P_FindLowestCeilingSurrounding(sec) - 4 * FRACUNIT;
}

/// Spawn a door that closes after 30 seconds.
pub unsafe fn P_SpawnDoorCloseIn30(sec: *mut sector_t) {
    let door = new_door(sec);
    (*sec).special = 0;
    (*door).direction = 0;
    (*door).type_ = normal;
    (*door).speed = VDOORSPEED;
    (*door).topcountdown = 30 * 35;
}

/// Spawn a door that opens after 5 minutes.
pub unsafe fn P_SpawnDoorRaiseIn5Mins(sec: *mut sector_t, _secnum: i32) {
    let door = new_door(sec);
    (*sec).special = 0;
    (*door).direction = 2;
    (*door).type_ = raiseIn5Mins;
    (*door).speed = VDOORSPEED;
    (*door).topheight = P_FindLowestCeilingSurrounding(sec) - 4 * FRACUNIT;
    (*door).topwait = VDOORWAIT;
    (*door).topcountdown = 5 * 60 * 35;
}
