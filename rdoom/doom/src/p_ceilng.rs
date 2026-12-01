//! p_ceilng.c: ceiling aninmation (lowering, crushing, raising).

use crate::*;
use core::ffi::c_void;
use core::mem::size_of;
use core::ptr::null_mut;

/// Sound origin of a sector, as the C `(mobj_t *)&sec->soundorg`.
#[inline]
pub unsafe fn sndorg(sec: *mut sector_t) -> *mut c_void {
    (&raw mut (*sec).soundorg) as *mut c_void
}

pub static mut activeceilings: [*mut ceiling_t; MAXCEILINGS] = [null_mut(); MAXCEILINGS];

pub unsafe fn T_MoveCeiling(ceiling: *mut ceiling_t) {
    let c = ceiling;
    match (*c).direction {
        0 => {} // IN STASIS
        1 => {
            // UP
            let res = T_MovePlane((*c).sector, (*c).speed, (*c).topheight, false, 1, (*c).direction);

            if leveltime & 7 == 0 && (*c).type_ != silentCrushAndRaise {
                S_StartSound(sndorg((*c).sector), sfx_stnmov);
            }

            if res == pastdest {
                match (*c).type_ {
                    raiseToHighest => P_RemoveActiveCeiling(c),
                    silentCrushAndRaise => {
                        S_StartSound(sndorg((*c).sector), sfx_pstop);
                        (*c).direction = -1;
                    }
                    fastCrushAndRaise | crushAndRaise => (*c).direction = -1,
                    _ => {}
                }
            }
        }
        -1 => {
            // DOWN
            let res = T_MovePlane((*c).sector, (*c).speed, (*c).bottomheight, (*c).crush, 1, (*c).direction);

            if leveltime & 7 == 0 && (*c).type_ != silentCrushAndRaise {
                S_StartSound(sndorg((*c).sector), sfx_stnmov);
            }

            if res == pastdest {
                match (*c).type_ {
                    silentCrushAndRaise => {
                        S_StartSound(sndorg((*c).sector), sfx_pstop);
                        (*c).speed = CEILSPEED;
                        (*c).direction = 1;
                    }
                    crushAndRaise => {
                        (*c).speed = CEILSPEED;
                        (*c).direction = 1;
                    }
                    fastCrushAndRaise => (*c).direction = 1,
                    lowerAndCrush | lowerToFloor => P_RemoveActiveCeiling(c),
                    _ => {}
                }
            } else if res == crushed {
                match (*c).type_ {
                    silentCrushAndRaise | crushAndRaise | lowerAndCrush => (*c).speed = CEILSPEED / 8,
                    _ => {}
                }
            }
        }
        _ => {}
    }
}

/// Move a ceiling up/down and all around!
pub unsafe fn EV_DoCeiling(line: *mut line_t, type_: ceiling_e) -> i32 {
    let mut secnum = -1;
    let mut rtn = 0;

    // Reactivate in-stasis ceilings...for certain types.
    match type_ {
        fastCrushAndRaise | silentCrushAndRaise | crushAndRaise => P_ActivateInStasisCeiling(line),
        _ => {}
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

        // new door thinker
        rtn = 1;
        let ceiling = Z_Malloc(size_of::<ceiling_t>() as i32, PU_LEVSPEC, null_mut()) as *mut ceiling_t;
        P_AddThinker(&raw mut (*ceiling).thinker);
        (*sec).specialdata = ceiling as *mut c_void;
        (*ceiling).thinker.function = think!(T_MoveCeiling as unsafe fn(*mut ceiling_t));
        (*ceiling).sector = sec;
        (*ceiling).crush = false;

        match type_ {
            fastCrushAndRaise => {
                (*ceiling).crush = true;
                (*ceiling).topheight = (*sec).ceilingheight;
                (*ceiling).bottomheight = (*sec).floorheight + 8 * FRACUNIT;
                (*ceiling).direction = -1;
                (*ceiling).speed = CEILSPEED * 2;
            }
            silentCrushAndRaise | crushAndRaise | lowerAndCrush | lowerToFloor => {
                if type_ == silentCrushAndRaise || type_ == crushAndRaise {
                    (*ceiling).crush = true;
                    (*ceiling).topheight = (*sec).ceilingheight;
                }
                (*ceiling).bottomheight = (*sec).floorheight;
                if type_ != lowerToFloor {
                    (*ceiling).bottomheight += 8 * FRACUNIT;
                }
                (*ceiling).direction = -1;
                (*ceiling).speed = CEILSPEED;
            }
            raiseToHighest => {
                (*ceiling).topheight = P_FindHighestCeilingSurrounding(sec);
                (*ceiling).direction = 1;
                (*ceiling).speed = CEILSPEED;
            }
            _ => {}
        }

        (*ceiling).tag = (*sec).tag as i32;
        (*ceiling).type_ = type_;
        P_AddActiveCeiling(ceiling);
    }
    rtn
}

/// Add an active ceiling.
pub unsafe fn P_AddActiveCeiling(c: *mut ceiling_t) {
    for i in 0..MAXCEILINGS {
        if activeceilings[i].is_null() {
            activeceilings[i] = c;
            return;
        }
    }
}

/// Remove a ceiling's thinker.
pub unsafe fn P_RemoveActiveCeiling(c: *mut ceiling_t) {
    for i in 0..MAXCEILINGS {
        if activeceilings[i] == c {
            (*(*activeceilings[i]).sector).specialdata = null_mut();
            P_RemoveThinker(&raw mut (*activeceilings[i]).thinker);
            activeceilings[i] = null_mut();
            break;
        }
    }
}

/// Restart a ceiling that's in-stasis.
pub unsafe fn P_ActivateInStasisCeiling(line: *mut line_t) {
    for i in 0..MAXCEILINGS {
        let c = activeceilings[i];
        if !c.is_null() && (*c).tag == (*line).tag as i32 && (*c).direction == 0 {
            (*c).direction = (*c).olddirection;
            (*c).thinker.function = think!(T_MoveCeiling as unsafe fn(*mut ceiling_t));
        }
    }
}

/// Stop a ceiling from crushing!
pub unsafe fn EV_CeilingCrushStop(line: *mut line_t) -> i32 {
    let mut rtn = 0;
    for i in 0..MAXCEILINGS {
        let c = activeceilings[i];
        if !c.is_null() && (*c).tag == (*line).tag as i32 && (*c).direction != 0 {
            (*c).olddirection = (*c).direction;
            (*c).thinker.function = actionf_t::Null;
            (*c).direction = 0; // in-stasis
            rtn = 1;
        }
    }
    rtn
}
