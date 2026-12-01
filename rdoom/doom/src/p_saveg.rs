//! p_saveg.c: archiving: SaveGame I/O.
//!
//! Like the original, structures are copied into the save buffer as raw
//! memory with pointers replaced by indices. The resulting files are
//! specific to this (64-bit) build and are not compatible with DOS
//! savegames.

use crate::*;
use core::ffi::c_void;
use core::mem::size_of;
use core::ptr::null_mut;

pub static mut save_p: *mut u8 = null_mut();

/// Pad to 8-byte boundary (C pads to 4; our structs hold 64-bit pointers).
#[inline]
unsafe fn PADSAVEP() {
    let pad = (8 - (save_p as usize & 7)) & 7;
    save_p = save_p.add(pad);
}

#[inline]
unsafe fn put_struct<T>(src: *const T) -> *mut T {
    PADSAVEP();
    let dest = save_p as *mut T;
    memcpy(dest, src, size_of::<T>());
    save_p = save_p.add(size_of::<T>());
    dest
}

#[inline]
unsafe fn get_struct<T>(tag: i32) -> *mut T {
    PADSAVEP();
    let p = Z_Malloc(size_of::<T>() as i32, tag, null_mut()) as *mut T;
    memcpy(p, save_p, size_of::<T>());
    save_p = save_p.add(size_of::<T>());
    p
}

#[inline]
unsafe fn state_index(s: *mut state_t) -> *mut state_t {
    s.offset_from(&raw const states[0]) as usize as *mut state_t
}

#[inline]
unsafe fn state_from_index(s: *mut state_t) -> *mut state_t {
    &raw mut states[s as usize]
}

#[inline]
unsafe fn sector_index(s: *mut sector_t) -> *mut sector_t {
    s.offset_from(sectors) as usize as *mut sector_t
}

#[inline]
unsafe fn sector_from_index(s: *mut sector_t) -> *mut sector_t {
    sectors.add(s as usize)
}

pub unsafe fn P_ArchivePlayers() {
    for i in 0..MAXPLAYERS {
        if !playeringame[i] {
            continue;
        }
        let dest = put_struct(&raw const players[i]);
        for j in 0..NUMPSPRITES {
            if !(*dest).psprites[j].state.is_null() {
                (*dest).psprites[j].state = state_index((*dest).psprites[j].state);
            }
        }
    }
}

pub unsafe fn P_UnArchivePlayers() {
    for i in 0..MAXPLAYERS {
        if !playeringame[i] {
            continue;
        }
        PADSAVEP();
        memcpy(&raw mut players[i], save_p, size_of::<player_t>());
        save_p = save_p.add(size_of::<player_t>());

        // will be set when unarc thinker
        players[i].mo = null_mut();
        players[i].message = core::ptr::null();
        players[i].attacker = null_mut();

        for j in 0..NUMPSPRITES {
            if !players[i].psprites[j].state.is_null() {
                players[i].psprites[j].state = state_from_index(players[i].psprites[j].state);
            }
        }
    }
}

unsafe fn put16(v: i32) {
    (save_p as *mut i16).write_unaligned(v as i16);
    save_p = save_p.add(2);
}

unsafe fn get16() -> i16 {
    let v = (save_p as *const i16).read_unaligned();
    save_p = save_p.add(2);
    v
}

pub unsafe fn P_ArchiveWorld() {
    // do sectors
    for i in 0..numsectors as usize {
        let sec = sectors.add(i);
        put16((*sec).floorheight >> FRACBITS);
        put16((*sec).ceilingheight >> FRACBITS);
        put16((*sec).floorpic as i32);
        put16((*sec).ceilingpic as i32);
        put16((*sec).lightlevel as i32);
        put16((*sec).special as i32); // needed?
        put16((*sec).tag as i32); // needed?
    }

    // do lines
    for i in 0..numlines as usize {
        let li = lines.add(i);
        put16((*li).flags as i32);
        put16((*li).special as i32);
        put16((*li).tag as i32);
        for j in 0..2 {
            if (*li).sidenum[j] == -1 {
                continue;
            }
            let si = sides.add((*li).sidenum[j] as usize);
            put16((*si).textureoffset >> FRACBITS);
            put16((*si).rowoffset >> FRACBITS);
            put16((*si).toptexture as i32);
            put16((*si).bottomtexture as i32);
            put16((*si).midtexture as i32);
        }
    }
}

pub unsafe fn P_UnArchiveWorld() {
    // do sectors
    for i in 0..numsectors as usize {
        let sec = sectors.add(i);
        (*sec).floorheight = (get16() as i32) << FRACBITS;
        (*sec).ceilingheight = (get16() as i32) << FRACBITS;
        (*sec).floorpic = get16();
        (*sec).ceilingpic = get16();
        (*sec).lightlevel = get16();
        (*sec).special = get16(); // needed?
        (*sec).tag = get16(); // needed?
        (*sec).specialdata = null_mut();
        (*sec).soundtarget = null_mut();
    }

    // do lines
    for i in 0..numlines as usize {
        let li = lines.add(i);
        (*li).flags = get16();
        (*li).special = get16();
        (*li).tag = get16();
        for j in 0..2 {
            if (*li).sidenum[j] == -1 {
                continue;
            }
            let si = sides.add((*li).sidenum[j] as usize);
            (*si).textureoffset = (get16() as i32) << FRACBITS;
            (*si).rowoffset = (get16() as i32) << FRACBITS;
            (*si).toptexture = get16();
            (*si).bottomtexture = get16();
            (*si).midtexture = get16();
        }
    }
}

// Thinkers
const tc_end: u8 = 0;
const tc_mobj: u8 = 1;

pub unsafe fn P_ArchiveThinkers() {
    // save off the current thinkers
    let cap = &raw mut thinkercap;
    let mut th = thinkercap.next;
    while th != cap {
        if is_mobj_thinker(th) {
            *save_p = tc_mobj;
            save_p = save_p.add(1);
            let mobj = put_struct(th as *const mobj_t);
            (*mobj).state = state_index((*mobj).state);
            if !(*mobj).player.is_null() {
                let idx = (*mobj).player.offset_from(&raw const players[0]) as usize + 1;
                (*mobj).player = idx as *mut player_t;
            }
        }
        // I_Error ("P_ArchiveThinkers: Unknown thinker function");
        th = (*th).next;
    }

    // add a terminating marker
    *save_p = tc_end;
    save_p = save_p.add(1);
}

pub unsafe fn P_UnArchiveThinkers() {
    // remove all the current thinkers
    let cap = &raw mut thinkercap;
    let mut currentthinker = thinkercap.next;
    while currentthinker != cap {
        let next = (*currentthinker).next;
        if is_mobj_thinker(currentthinker) {
            P_RemoveMobj(currentthinker as *mut mobj_t);
        } else {
            Z_Free(currentthinker as *mut c_void);
        }
        currentthinker = next;
    }
    P_InitThinkers();

    // read in saved thinkers
    loop {
        let tclass = *save_p;
        save_p = save_p.add(1);
        match tclass {
            tc_end => return, // end of list
            tc_mobj => {
                let mobj: *mut mobj_t = get_struct(PU_LEVEL);
                (*mobj).state = state_from_index((*mobj).state);
                (*mobj).target = null_mut();
                // The C code leaves tracer dangling; clear it instead.
                (*mobj).tracer = null_mut();
                if !(*mobj).player.is_null() {
                    (*mobj).player = &raw mut players[(*mobj).player as usize - 1];
                    (*(*mobj).player).mo = mobj;
                }
                P_SetThingPosition(mobj);
                (*mobj).info = &raw mut mobjinfo[(*mobj).type_ as usize];
                (*mobj).floorz = (*(*(*mobj).subsector).sector).floorheight;
                (*mobj).ceilingz = (*(*(*mobj).subsector).sector).ceilingheight;
                (*mobj).thinker.function = think!(P_MobjThinker as unsafe fn(*mut mobj_t));
                P_AddThinker(&raw mut (*mobj).thinker);
            }
            _ => I_Error!("Unknown tclass {} in savegame", tclass),
        }
    }
}

// Specials
const tc_ceiling: u8 = 0;
const tc_door: u8 = 1;
const tc_floor: u8 = 2;
const tc_plat: u8 = 3;
const tc_flash: u8 = 4;
const tc_strobe: u8 = 5;
const tc_glow: u8 = 6;
const tc_endspecials: u8 = 7;

/// Things to handle:
///
/// T_MoveCeiling, (ceiling_t: sector_t * swizzle), - active list
/// T_VerticalDoor, (vldoor_t: sector_t * swizzle),
/// T_MoveFloor, (floormove_t: sector_t * swizzle),
/// T_LightFlash, (lightflash_t: sector_t * swizzle),
/// T_StrobeFlash, (strobe_t: sector_t *),
/// T_Glow, (glow_t: sector_t *),
/// T_PlatRaise, (plat_t: sector_t *), - active list
pub unsafe fn P_ArchiveSpecials() {
    macro_rules! save_as {
        ($th:expr, $tc:expr, $ty:ty) => {{
            *save_p = $tc;
            save_p = save_p.add(1);
            let p = put_struct($th as *const $ty);
            (*p).sector = sector_index((*p).sector);
        }};
    }

    // save off the current thinkers
    let cap = &raw mut thinkercap;
    let mut th = thinkercap.next;
    while th != cap {
        let f = &(*th).function;
        if f.is_null() {
            let mut i = 0;
            while i < MAXCEILINGS {
                if activeceilings[i] == th as *mut ceiling_t {
                    break;
                }
                i += 1;
            }
            if i < MAXCEILINGS {
                save_as!(th, tc_ceiling, ceiling_t);
            }
        } else if f.is(T_MoveCeiling as *const ()) {
            save_as!(th, tc_ceiling, ceiling_t);
        } else if f.is(T_VerticalDoor as *const ()) {
            save_as!(th, tc_door, vldoor_t);
        } else if f.is(T_MoveFloor as *const ()) {
            save_as!(th, tc_floor, floormove_t);
        } else if f.is(T_PlatRaise as *const ()) {
            save_as!(th, tc_plat, plat_t);
        } else if f.is(T_LightFlash as *const ()) {
            save_as!(th, tc_flash, lightflash_t);
        } else if f.is(T_StrobeFlash as *const ()) {
            save_as!(th, tc_strobe, strobe_t);
        } else if f.is(T_Glow as *const ()) {
            save_as!(th, tc_glow, glow_t);
        }
        th = (*th).next;
    }

    // add a terminating marker
    *save_p = tc_endspecials;
    save_p = save_p.add(1);
}

pub unsafe fn P_UnArchiveSpecials() {
    // read in saved thinkers
    loop {
        let tclass = *save_p;
        save_p = save_p.add(1);
        match tclass {
            tc_endspecials => return, // end of list
            tc_ceiling => {
                let ceiling: *mut ceiling_t = get_struct(PU_LEVEL);
                (*ceiling).sector = sector_from_index((*ceiling).sector);
                (*(*ceiling).sector).specialdata = ceiling as *mut c_void;
                if !(*ceiling).thinker.function.is_null() {
                    (*ceiling).thinker.function = think!(T_MoveCeiling as unsafe fn(*mut ceiling_t));
                }
                P_AddThinker(&raw mut (*ceiling).thinker);
                P_AddActiveCeiling(ceiling);
            }
            tc_door => {
                let door: *mut vldoor_t = get_struct(PU_LEVEL);
                (*door).sector = sector_from_index((*door).sector);
                (*(*door).sector).specialdata = door as *mut c_void;
                (*door).thinker.function = think!(T_VerticalDoor as unsafe fn(*mut vldoor_t));
                P_AddThinker(&raw mut (*door).thinker);
            }
            tc_floor => {
                let floor: *mut floormove_t = get_struct(PU_LEVEL);
                (*floor).sector = sector_from_index((*floor).sector);
                (*(*floor).sector).specialdata = floor as *mut c_void;
                (*floor).thinker.function = think!(T_MoveFloor as unsafe fn(*mut floormove_t));
                P_AddThinker(&raw mut (*floor).thinker);
            }
            tc_plat => {
                let plat: *mut plat_t = get_struct(PU_LEVEL);
                (*plat).sector = sector_from_index((*plat).sector);
                (*(*plat).sector).specialdata = plat as *mut c_void;
                if !(*plat).thinker.function.is_null() {
                    (*plat).thinker.function = think!(T_PlatRaise as unsafe fn(*mut plat_t));
                }
                P_AddThinker(&raw mut (*plat).thinker);
                P_AddActivePlat(plat);
            }
            tc_flash => {
                let flash: *mut lightflash_t = get_struct(PU_LEVEL);
                (*flash).sector = sector_from_index((*flash).sector);
                (*flash).thinker.function = think!(T_LightFlash as unsafe fn(*mut lightflash_t));
                P_AddThinker(&raw mut (*flash).thinker);
            }
            tc_strobe => {
                let strobe: *mut strobe_t = get_struct(PU_LEVEL);
                (*strobe).sector = sector_from_index((*strobe).sector);
                (*strobe).thinker.function = think!(T_StrobeFlash as unsafe fn(*mut strobe_t));
                P_AddThinker(&raw mut (*strobe).thinker);
            }
            tc_glow => {
                let glow: *mut glow_t = get_struct(PU_LEVEL);
                (*glow).sector = sector_from_index((*glow).sector);
                (*glow).thinker.function = think!(T_Glow as unsafe fn(*mut glow_t));
                P_AddThinker(&raw mut (*glow).thinker);
            }
            _ => I_Error!("P_UnarchiveSpecials:Unknown tclass {} in savegame", tclass),
        }
    }
}
