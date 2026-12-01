//! p_plats.c: plats (i.e. elevator platforms) code, raising/lowering.

use crate::*;
use core::ffi::c_void;
use core::mem::size_of;
use core::ptr::null_mut;

pub static mut activeplats: [*mut plat_t; MAXPLATS] = [null_mut(); MAXPLATS];

/// Move a plat up and down.
pub unsafe fn T_PlatRaise(plat: *mut plat_t) {
    let p = plat;
    match (*p).status {
        up => {
            let res = T_MovePlane((*p).sector, (*p).speed, (*p).high, (*p).crush, 0, 1);

            if ((*p).type_ == raiseAndChange || (*p).type_ == raiseToNearestAndChange) && leveltime & 7 == 0 {
                S_StartSound(sndorg((*p).sector), sfx_stnmov);
            }

            if res == crushed && !(*p).crush {
                (*p).count = (*p).wait;
                (*p).status = down;
                S_StartSound(sndorg((*p).sector), sfx_pstart);
            } else if res == pastdest {
                (*p).count = (*p).wait;
                (*p).status = waiting;
                S_StartSound(sndorg((*p).sector), sfx_pstop);

                match (*p).type_ {
                    blazeDWUS | downWaitUpStay | raiseAndChange | raiseToNearestAndChange => P_RemoveActivePlat(p),
                    _ => {}
                }
            }
        }
        down => {
            let res = T_MovePlane((*p).sector, (*p).speed, (*p).low, false, 0, -1);
            if res == pastdest {
                (*p).count = (*p).wait;
                (*p).status = waiting;
                S_StartSound(sndorg((*p).sector), sfx_pstop);
            }
        }
        waiting => {
            (*p).count -= 1;
            if (*p).count == 0 {
                if (*(*p).sector).floorheight == (*p).low {
                    (*p).status = up;
                } else {
                    (*p).status = down;
                }
                S_StartSound(sndorg((*p).sector), sfx_pstart);
            }
        }
        _ => {} // in_stasis
    }
}

/// Do Platforms. "amount" is only used for SOME platforms.
pub unsafe fn EV_DoPlat(line: *mut line_t, type_: plattype_e, amount: i32) -> i32 {
    let mut secnum = -1;
    let mut rtn = 0;

    // Activate all <type> plats that are in_stasis
    if type_ == perpetualRaise {
        P_ActivateInStasis((*line).tag as i32);
    }

    loop {
        secnum = P_FindSectorFromLineTag(line, secnum);
        if secnum < 0 {
            break;
        }
        let sec = sectors.add(secnum as usize);
        if !(*sec).specialdata.is_null() {
            continue;
        }

        // Find lowest & highest floors around sector
        rtn = 1;
        let plat = Z_Malloc(size_of::<plat_t>() as i32, PU_LEVSPEC, null_mut()) as *mut plat_t;
        P_AddThinker(&raw mut (*plat).thinker);

        (*plat).type_ = type_;
        (*plat).sector = sec;
        (*(*plat).sector).specialdata = plat as *mut c_void;
        (*plat).thinker.function = think!(T_PlatRaise as unsafe fn(*mut plat_t));
        (*plat).crush = false;
        (*plat).tag = (*line).tag as i32;

        match type_ {
            raiseToNearestAndChange => {
                (*plat).speed = PLATSPEED / 2;
                (*sec).floorpic = (*(*sides.add((*line).sidenum[0] as usize)).sector).floorpic;
                (*plat).high = P_FindNextHighestFloor(sec, (*sec).floorheight);
                (*plat).wait = 0;
                (*plat).status = up;
                // NO MORE DAMAGE, IF APPLICABLE
                (*sec).special = 0;
                S_StartSound(sndorg(sec), sfx_stnmov);
            }
            raiseAndChange => {
                (*plat).speed = PLATSPEED / 2;
                (*sec).floorpic = (*(*sides.add((*line).sidenum[0] as usize)).sector).floorpic;
                (*plat).high = (*sec).floorheight + amount * FRACUNIT;
                (*plat).wait = 0;
                (*plat).status = up;
                S_StartSound(sndorg(sec), sfx_stnmov);
            }
            downWaitUpStay | blazeDWUS => {
                (*plat).speed = if type_ == blazeDWUS { PLATSPEED * 8 } else { PLATSPEED * 4 };
                (*plat).low = P_FindLowestFloorSurrounding(sec);
                if (*plat).low > (*sec).floorheight {
                    (*plat).low = (*sec).floorheight;
                }
                (*plat).high = (*sec).floorheight;
                (*plat).wait = 35 * PLATWAIT;
                (*plat).status = down;
                S_StartSound(sndorg(sec), sfx_pstart);
            }
            perpetualRaise => {
                (*plat).speed = PLATSPEED;
                (*plat).low = P_FindLowestFloorSurrounding(sec);
                if (*plat).low > (*sec).floorheight {
                    (*plat).low = (*sec).floorheight;
                }
                (*plat).high = P_FindHighestFloorSurrounding(sec);
                if (*plat).high < (*sec).floorheight {
                    (*plat).high = (*sec).floorheight;
                }
                (*plat).wait = 35 * PLATWAIT;
                (*plat).status = P_Random() & 1;
                S_StartSound(sndorg(sec), sfx_pstart);
            }
            _ => {}
        }
        P_AddActivePlat(plat);
    }
    rtn
}

pub unsafe fn P_ActivateInStasis(tag: i32) {
    for i in 0..MAXPLATS {
        let p = activeplats[i];
        if !p.is_null() && (*p).tag == tag && (*p).status == in_stasis {
            (*p).status = (*p).oldstatus;
            (*p).thinker.function = think!(T_PlatRaise as unsafe fn(*mut plat_t));
        }
    }
}

pub unsafe fn EV_StopPlat(line: *mut line_t) {
    for j in 0..MAXPLATS {
        let p = activeplats[j];
        if !p.is_null() && (*p).status != in_stasis && (*p).tag == (*line).tag as i32 {
            (*p).oldstatus = (*p).status;
            (*p).status = in_stasis;
            (*p).thinker.function = actionf_t::Null;
        }
    }
}

pub unsafe fn P_AddActivePlat(plat: *mut plat_t) {
    for i in 0..MAXPLATS {
        if activeplats[i].is_null() {
            activeplats[i] = plat;
            return;
        }
    }
    I_Error!("P_AddActivePlat: no more plats!");
}

pub unsafe fn P_RemoveActivePlat(plat: *mut plat_t) {
    for i in 0..MAXPLATS {
        if plat == activeplats[i] {
            (*(*activeplats[i]).sector).specialdata = null_mut();
            P_RemoveThinker(&raw mut (*activeplats[i]).thinker);
            activeplats[i] = null_mut();
            return;
        }
    }
    I_Error!("P_RemoveActivePlat: can't find plat!");
}
