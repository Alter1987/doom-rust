//! p_floor.c: floor animation: raising stairs.

use crate::*;
use core::ffi::c_void;
use core::mem::size_of;
use core::ptr::null_mut;

/// Move a plane (floor or ceiling) and check for crushing.
pub unsafe fn T_MovePlane(
    sector: *mut sector_t,
    speed: fixed_t,
    dest: fixed_t,
    crush: boolean,
    floorOrCeiling: i32,
    direction: i32,
) -> result_e {
    let s = sector;
    match floorOrCeiling {
        0 => {
            // FLOOR
            match direction {
                -1 => {
                    // DOWN
                    if (*s).floorheight - speed < dest {
                        let lastpos = (*s).floorheight;
                        (*s).floorheight = dest;
                        if P_ChangeSector(s, crush) {
                            (*s).floorheight = lastpos;
                            P_ChangeSector(s, crush);
                        }
                        return pastdest;
                    } else {
                        let lastpos = (*s).floorheight;
                        (*s).floorheight -= speed;
                        if P_ChangeSector(s, crush) {
                            (*s).floorheight = lastpos;
                            P_ChangeSector(s, crush);
                            return crushed;
                        }
                    }
                }
                1 => {
                    // UP
                    if (*s).floorheight + speed > dest {
                        let lastpos = (*s).floorheight;
                        (*s).floorheight = dest;
                        if P_ChangeSector(s, crush) {
                            (*s).floorheight = lastpos;
                            P_ChangeSector(s, crush);
                        }
                        return pastdest;
                    } else {
                        // COULD GET CRUSHED
                        let lastpos = (*s).floorheight;
                        (*s).floorheight += speed;
                        if P_ChangeSector(s, crush) {
                            if crush {
                                return crushed;
                            }
                            (*s).floorheight = lastpos;
                            P_ChangeSector(s, crush);
                            return crushed;
                        }
                    }
                }
                _ => {}
            }
        }
        1 => {
            // CEILING
            match direction {
                -1 => {
                    // DOWN
                    if (*s).ceilingheight - speed < dest {
                        let lastpos = (*s).ceilingheight;
                        (*s).ceilingheight = dest;
                        if P_ChangeSector(s, crush) {
                            (*s).ceilingheight = lastpos;
                            P_ChangeSector(s, crush);
                        }
                        return pastdest;
                    } else {
                        // COULD GET CRUSHED
                        let lastpos = (*s).ceilingheight;
                        (*s).ceilingheight -= speed;
                        if P_ChangeSector(s, crush) {
                            if crush {
                                return crushed;
                            }
                            (*s).ceilingheight = lastpos;
                            P_ChangeSector(s, crush);
                            return crushed;
                        }
                    }
                }
                1 => {
                    // UP
                    if (*s).ceilingheight + speed > dest {
                        let lastpos = (*s).ceilingheight;
                        (*s).ceilingheight = dest;
                        if P_ChangeSector(s, crush) {
                            (*s).ceilingheight = lastpos;
                            P_ChangeSector(s, crush);
                        }
                        return pastdest;
                    } else {
                        (*s).ceilingheight += speed;
                        P_ChangeSector(s, crush);
                    }
                }
                _ => {}
            }
        }
        _ => {}
    }
    ok
}

/// MOVE A FLOOR TO IT'S DESTINATION (UP OR DOWN)
pub unsafe fn T_MoveFloor(floor: *mut floormove_t) {
    let f = floor;
    let res = T_MovePlane((*f).sector, (*f).speed, (*f).floordestheight, (*f).crush, 0, (*f).direction);

    if leveltime & 7 == 0 {
        S_StartSound(sndorg((*f).sector), sfx_stnmov);
    }

    if res == pastdest {
        (*(*f).sector).specialdata = null_mut();

        if (*f).direction == 1 {
            if (*f).type_ == donutRaise {
                (*(*f).sector).special = (*f).newspecial as i16;
                (*(*f).sector).floorpic = (*f).texture;
            }
        } else if (*f).direction == -1 && (*f).type_ == lowerAndChange {
            (*(*f).sector).special = (*f).newspecial as i16;
            (*(*f).sector).floorpic = (*f).texture;
        }
        P_RemoveThinker(&raw mut (*f).thinker);
        S_StartSound(sndorg((*f).sector), sfx_pstop);
    }
}

unsafe fn new_floor(sec: *mut sector_t) -> *mut floormove_t {
    let floor = Z_Malloc(size_of::<floormove_t>() as i32, PU_LEVSPEC, null_mut()) as *mut floormove_t;
    P_AddThinker(&raw mut (*floor).thinker);
    (*sec).specialdata = floor as *mut c_void;
    (*floor).thinker.function = think!(T_MoveFloor as unsafe fn(*mut floormove_t));
    floor
}

/// HANDLE FLOOR TYPES
pub unsafe fn EV_DoFloor(line: *mut line_t, floortype: floor_e) -> i32 {
    let mut secnum = -1;
    let mut rtn = 0;
    loop {
        secnum = P_FindSectorFromLineTag(line, secnum);
        if secnum < 0 {
            break;
        }
        let mut sec = sectors.add(secnum as usize);

        // ALREADY MOVING?  IF SO, KEEP GOING...
        if !(*sec).specialdata.is_null() {
            continue;
        }

        // new floor thinker
        rtn = 1;
        let floor = new_floor(sec);
        (*floor).type_ = floortype;
        (*floor).crush = false;

        match floortype {
            lowerFloor => {
                (*floor).direction = -1;
                (*floor).sector = sec;
                (*floor).speed = FLOORSPEED;
                (*floor).floordestheight = P_FindHighestFloorSurrounding(sec);
            }
            lowerFloorToLowest => {
                (*floor).direction = -1;
                (*floor).sector = sec;
                (*floor).speed = FLOORSPEED;
                (*floor).floordestheight = P_FindLowestFloorSurrounding(sec);
            }
            turboLower => {
                (*floor).direction = -1;
                (*floor).sector = sec;
                (*floor).speed = FLOORSPEED * 4;
                (*floor).floordestheight = P_FindHighestFloorSurrounding(sec);
                if (*floor).floordestheight != (*sec).floorheight {
                    (*floor).floordestheight += 8 * FRACUNIT;
                }
            }
            raiseFloorCrush | raiseFloor => {
                if floortype == raiseFloorCrush {
                    (*floor).crush = true;
                }
                (*floor).direction = 1;
                (*floor).sector = sec;
                (*floor).speed = FLOORSPEED;
                (*floor).floordestheight = P_FindLowestCeilingSurrounding(sec);
                if (*floor).floordestheight > (*sec).ceilingheight {
                    (*floor).floordestheight = (*sec).ceilingheight;
                }
                (*floor).floordestheight -= (8 * FRACUNIT) * (floortype == raiseFloorCrush) as i32;
            }
            raiseFloorTurbo => {
                (*floor).direction = 1;
                (*floor).sector = sec;
                (*floor).speed = FLOORSPEED * 4;
                (*floor).floordestheight = P_FindNextHighestFloor(sec, (*sec).floorheight);
            }
            raiseFloorToNearest => {
                (*floor).direction = 1;
                (*floor).sector = sec;
                (*floor).speed = FLOORSPEED;
                (*floor).floordestheight = P_FindNextHighestFloor(sec, (*sec).floorheight);
            }
            raiseFloor24 => {
                (*floor).direction = 1;
                (*floor).sector = sec;
                (*floor).speed = FLOORSPEED;
                (*floor).floordestheight = (*(*floor).sector).floorheight + 24 * FRACUNIT;
            }
            raiseFloor512 => {
                (*floor).direction = 1;
                (*floor).sector = sec;
                (*floor).speed = FLOORSPEED;
                (*floor).floordestheight = (*(*floor).sector).floorheight + 512 * FRACUNIT;
            }
            raiseFloor24AndChange => {
                (*floor).direction = 1;
                (*floor).sector = sec;
                (*floor).speed = FLOORSPEED;
                (*floor).floordestheight = (*(*floor).sector).floorheight + 24 * FRACUNIT;
                (*sec).floorpic = (*(*line).frontsector).floorpic;
                (*sec).special = (*(*line).frontsector).special;
            }
            raiseToTexture => {
                let mut minsize = MAXINT;
                (*floor).direction = 1;
                (*floor).sector = sec;
                (*floor).speed = FLOORSPEED;
                for i in 0..(*sec).linecount {
                    if twoSided(secnum, i) != 0 {
                        let side = getSide(secnum, i, 0);
                        if (*side).bottomtexture >= 0 {
                            let h = *textureheight.add((*side).bottomtexture as usize);
                            if h < minsize {
                                minsize = h;
                            }
                        }
                        let side = getSide(secnum, i, 1);
                        if (*side).bottomtexture >= 0 {
                            let h = *textureheight.add((*side).bottomtexture as usize);
                            if h < minsize {
                                minsize = h;
                            }
                        }
                    }
                }
                (*floor).floordestheight = (*(*floor).sector).floorheight + minsize;
            }
            lowerAndChange => {
                (*floor).direction = -1;
                (*floor).sector = sec;
                (*floor).speed = FLOORSPEED;
                (*floor).floordestheight = P_FindLowestFloorSurrounding(sec);
                (*floor).texture = (*sec).floorpic;

                for i in 0..(*sec).linecount {
                    if twoSided(secnum, i) != 0 {
                        if (*getSide(secnum, i, 0)).sector.offset_from(sectors) as i32 == secnum {
                            sec = getSector(secnum, i, 1);
                        } else {
                            sec = getSector(secnum, i, 0);
                        }
                        if (*sec).floorheight == (*floor).floordestheight {
                            (*floor).texture = (*sec).floorpic;
                            (*floor).newspecial = (*sec).special as i32;
                            break;
                        }
                    }
                }
            }
            _ => {}
        }
    }
    rtn
}

/// BUILD A STAIRCASE!
pub unsafe fn EV_BuildStairs(line: *mut line_t, type_: stair_e) -> i32 {
    let mut secnum = -1;
    let mut rtn = 0;
    loop {
        secnum = P_FindSectorFromLineTag(line, secnum);
        if secnum < 0 {
            break;
        }
        let mut sec = sectors.add(secnum as usize);

        // ALREADY MOVING?  IF SO, KEEP GOING...
        if !(*sec).specialdata.is_null() {
            continue;
        }

        // new floor thinker
        rtn = 1;
        let floor = new_floor(sec);
        (*floor).direction = 1;
        (*floor).sector = sec;
        let (speed, stairsize) = match type_ {
            build8 => (FLOORSPEED / 4, 8 * FRACUNIT),
            _ => (FLOORSPEED * 4, 16 * FRACUNIT), // turbo16
        };
        (*floor).speed = speed;
        let mut height = (*sec).floorheight + stairsize;
        (*floor).floordestheight = height;

        let texture = (*sec).floorpic;

        // Find next sector to raise
        // 1. Find 2-sided line with same sector side[0]
        // 2. Other side is the next sector to raise
        loop {
            let mut ok_ = false;
            for i in 0..(*sec).linecount as usize {
                let li = *(*sec).lines.add(i);
                if (*li).flags as i32 & ML_TWOSIDED == 0 {
                    continue;
                }
                let tsec = (*li).frontsector;
                let newsecnum = tsec.offset_from(sectors) as i32;
                if secnum != newsecnum {
                    continue;
                }
                let tsec = (*li).backsector;
                let newsecnum = tsec.offset_from(sectors) as i32;

                if (*tsec).floorpic != texture {
                    continue;
                }
                height += stairsize;

                if !(*tsec).specialdata.is_null() {
                    continue;
                }

                sec = tsec;
                secnum = newsecnum;
                let floor = new_floor(sec);
                (*floor).direction = 1;
                (*floor).sector = sec;
                (*floor).speed = speed;
                (*floor).floordestheight = height;
                ok_ = true;
                break;
            }
            if !ok_ {
                break;
            }
        }
    }
    rtn
}
