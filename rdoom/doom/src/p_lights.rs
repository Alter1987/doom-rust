//! p_lights.c: handle sector based lighting updates.

use crate::*;
use core::mem::size_of;
use core::ptr::null_mut;

unsafe fn alloc_thinker<T>() -> *mut T {
    let p = Z_Malloc(size_of::<T>() as i32, PU_LEVSPEC, null_mut()) as *mut T;
    P_AddThinker(p as *mut thinker_t);
    p
}

// FIRELIGHT FLICKER

pub unsafe fn T_FireFlicker(flick: *mut fireflicker_t) {
    (*flick).count -= 1;
    if (*flick).count != 0 {
        return;
    }
    let amount = (P_Random() & 3) * 16;
    let sec = (*flick).sector;
    if (*sec).lightlevel as i32 - amount < (*flick).minlight {
        (*sec).lightlevel = (*flick).minlight as i16;
    } else {
        (*sec).lightlevel = ((*flick).maxlight - amount) as i16;
    }
    (*flick).count = 4;
}

pub unsafe fn P_SpawnFireFlicker(sector: *mut sector_t) {
    // Note that we are resetting sector attributes.
    // Nothing special about it during gameplay.
    (*sector).special = 0;

    let flick: *mut fireflicker_t = alloc_thinker();
    (*flick).thinker.function = think!(T_FireFlicker as unsafe fn(*mut fireflicker_t));
    (*flick).sector = sector;
    (*flick).maxlight = (*sector).lightlevel as i32;
    (*flick).minlight = P_FindMinSurroundingLight(sector, (*sector).lightlevel as i32) + 16;
    (*flick).count = 4;
}

// BROKEN LIGHT FLASHING

/// Do flashing lights.
pub unsafe fn T_LightFlash(flash: *mut lightflash_t) {
    (*flash).count -= 1;
    if (*flash).count != 0 {
        return;
    }
    let sec = (*flash).sector;
    if (*sec).lightlevel as i32 == (*flash).maxlight {
        (*sec).lightlevel = (*flash).minlight as i16;
        (*flash).count = (P_Random() & (*flash).mintime) + 1;
    } else {
        (*sec).lightlevel = (*flash).maxlight as i16;
        (*flash).count = (P_Random() & (*flash).maxtime) + 1;
    }
}

/// After the map has been loaded, scan each sector for specials that
/// spawn thinkers.
pub unsafe fn P_SpawnLightFlash(sector: *mut sector_t) {
    // nothing special about it during gameplay
    (*sector).special = 0;

    let flash: *mut lightflash_t = alloc_thinker();
    (*flash).thinker.function = think!(T_LightFlash as unsafe fn(*mut lightflash_t));
    (*flash).sector = sector;
    (*flash).maxlight = (*sector).lightlevel as i32;
    (*flash).minlight = P_FindMinSurroundingLight(sector, (*sector).lightlevel as i32);
    (*flash).maxtime = 64;
    (*flash).mintime = 7;
    (*flash).count = (P_Random() & (*flash).maxtime) + 1;
}

// STROBE LIGHT FLASHING

pub unsafe fn T_StrobeFlash(flash: *mut strobe_t) {
    (*flash).count -= 1;
    if (*flash).count != 0 {
        return;
    }
    let sec = (*flash).sector;
    if (*sec).lightlevel as i32 == (*flash).minlight {
        (*sec).lightlevel = (*flash).maxlight as i16;
        (*flash).count = (*flash).brighttime;
    } else {
        (*sec).lightlevel = (*flash).minlight as i16;
        (*flash).count = (*flash).darktime;
    }
}

pub unsafe fn P_SpawnStrobeFlash(sector: *mut sector_t, fastOrSlow: i32, inSync: i32) {
    let flash: *mut strobe_t = alloc_thinker();
    (*flash).sector = sector;
    (*flash).darktime = fastOrSlow;
    (*flash).brighttime = STROBEBRIGHT;
    (*flash).thinker.function = think!(T_StrobeFlash as unsafe fn(*mut strobe_t));
    (*flash).maxlight = (*sector).lightlevel as i32;
    (*flash).minlight = P_FindMinSurroundingLight(sector, (*sector).lightlevel as i32);

    if (*flash).minlight == (*flash).maxlight {
        (*flash).minlight = 0;
    }

    // nothing special about it during gameplay
    (*sector).special = 0;

    if inSync == 0 {
        (*flash).count = (P_Random() & 7) + 1;
    } else {
        (*flash).count = 1;
    }
}

/// Start strobing lights (usually from a trigger).
pub unsafe fn EV_StartLightStrobing(line: *mut line_t) {
    let mut secnum = -1;
    loop {
        secnum = P_FindSectorFromLineTag(line, secnum);
        if secnum < 0 {
            break;
        }
        let sec = sectors.add(secnum as usize);
        if !(*sec).specialdata.is_null() {
            continue;
        }
        P_SpawnStrobeFlash(sec, SLOWDARK, 0);
    }
}

/// TURN LINE'S TAG LIGHTS OFF
pub unsafe fn EV_TurnTagLightsOff(line: *mut line_t) {
    for j in 0..numsectors as usize {
        let sector = sectors.add(j);
        if (*sector).tag == (*line).tag {
            let mut min = (*sector).lightlevel;
            for i in 0..(*sector).linecount as usize {
                let templine = *(*sector).lines.add(i);
                let tsec = getNextSector(templine, sector);
                if tsec.is_null() {
                    continue;
                }
                if (*tsec).lightlevel < min {
                    min = (*tsec).lightlevel;
                }
            }
            (*sector).lightlevel = min;
        }
    }
}

/// TURN LINE'S TAG LIGHTS ON
pub unsafe fn EV_LightTurnOn(line: *mut line_t, mut bright: i32) {
    for i in 0..numsectors as usize {
        let sector = sectors.add(i);
        if (*sector).tag == (*line).tag {
            // bright = 0 means to search for highest light level surrounding sector
            if bright == 0 {
                for j in 0..(*sector).linecount as usize {
                    let templine = *(*sector).lines.add(j);
                    let temp = getNextSector(templine, sector);
                    if temp.is_null() {
                        continue;
                    }
                    if (*temp).lightlevel as i32 > bright {
                        bright = (*temp).lightlevel as i32;
                    }
                }
            }
            (*sector).lightlevel = bright as i16;
        }
    }
}

/// Spawn glowing light.
pub unsafe fn T_Glow(g: *mut glow_t) {
    let sec = (*g).sector;
    match (*g).direction {
        -1 => {
            // DOWN
            (*sec).lightlevel -= GLOWSPEED as i16;
            if (*sec).lightlevel as i32 <= (*g).minlight {
                (*sec).lightlevel += GLOWSPEED as i16;
                (*g).direction = 1;
            }
        }
        1 => {
            // UP
            (*sec).lightlevel += GLOWSPEED as i16;
            if (*sec).lightlevel as i32 >= (*g).maxlight {
                (*sec).lightlevel -= GLOWSPEED as i16;
                (*g).direction = -1;
            }
        }
        _ => {}
    }
}

pub unsafe fn P_SpawnGlowingLight(sector: *mut sector_t) {
    let g: *mut glow_t = alloc_thinker();
    (*g).sector = sector;
    (*g).minlight = P_FindMinSurroundingLight(sector, (*sector).lightlevel as i32);
    (*g).maxlight = (*sector).lightlevel as i32;
    (*g).thinker.function = think!(T_Glow as unsafe fn(*mut glow_t));
    (*g).direction = -1;
    (*sector).special = 0;
}
