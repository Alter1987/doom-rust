//! m_fixed.c, tables.c (code part), m_bbox.c, m_random.c, m_argv.c,
//! m_cheat.c, d_items.c, doomstat.c, dstrings.c.

use crate::*;

// ----------------------------------------------------------------- m_fixed.c
#[inline]
pub fn FixedMul(a: fixed_t, b: fixed_t) -> fixed_t {
    ((a as i64 * b as i64) >> FRACBITS) as fixed_t
}

#[inline]
pub fn FixedDiv(a: fixed_t, b: fixed_t) -> fixed_t {
    if (abs(a) >> 14) >= abs(b) {
        return if (a ^ b) < 0 { MININT } else { MAXINT };
    }
    FixedDiv2(a, b)
}

#[inline]
pub fn FixedDiv2(a: fixed_t, b: fixed_t) -> fixed_t {
    let c = (a as f64) / (b as f64) * FRACUNIT as f64;
    if c >= 2147483648.0 || c < -2147483648.0 {
        unsafe { I_Error!("FixedDiv: divide by zero") };
    }
    c as fixed_t
}

// ------------------------------------------------------------------ tables.c
pub static finecosine: &[fixed_t] = finesine.split_at((FINEANGLES / 4) as usize).1;

pub fn SlopeDiv(num: u32, den: u32) -> i32 {
    if den < 512 {
        return SLOPERANGE;
    }
    let ans = (num << 3) / (den >> 8);
    if ans <= SLOPERANGE as u32 {
        ans as i32
    } else {
        SLOPERANGE
    }
}

// ------------------------------------------------------------------ m_bbox.c
pub unsafe fn M_ClearBox(box_: *mut fixed_t) {
    *box_.add(BOXTOP) = MININT;
    *box_.add(BOXRIGHT) = MININT;
    *box_.add(BOXBOTTOM) = MAXINT;
    *box_.add(BOXLEFT) = MAXINT;
}

pub unsafe fn M_AddToBox(box_: *mut fixed_t, x: fixed_t, y: fixed_t) {
    if x < *box_.add(BOXLEFT) {
        *box_.add(BOXLEFT) = x;
    } else if x > *box_.add(BOXRIGHT) {
        *box_.add(BOXRIGHT) = x;
    }
    if y < *box_.add(BOXBOTTOM) {
        *box_.add(BOXBOTTOM) = y;
    } else if y > *box_.add(BOXTOP) {
        *box_.add(BOXTOP) = y;
    }
}

// ---------------------------------------------------------------- m_random.c
pub static rndtable: [u8; 256] = [
    0, 8, 109, 220, 222, 241, 149, 107, 75, 248, 254, 140, 16, 66, 74, 21, 211, 47, 80, 242, 154, 27,
    205, 128, 161, 89, 77, 36, 95, 110, 85, 48, 212, 140, 211, 249, 22, 79, 200, 50, 28, 188, 52,
    140, 202, 120, 68, 145, 62, 70, 184, 190, 91, 197, 152, 224, 149, 104, 25, 178, 252, 182, 202,
    182, 141, 197, 4, 81, 181, 242, 145, 42, 39, 227, 156, 198, 225, 193, 219, 93, 122, 175, 249, 0,
    175, 143, 70, 239, 46, 246, 163, 53, 163, 109, 168, 135, 2, 235, 25, 92, 20, 145, 138, 77, 69,
    166, 78, 176, 173, 212, 166, 113, 94, 161, 41, 50, 239, 49, 111, 164, 70, 60, 2, 37, 171, 75,
    136, 156, 11, 56, 42, 146, 138, 229, 73, 146, 77, 61, 98, 196, 135, 106, 63, 197, 195, 86, 96,
    203, 113, 101, 170, 247, 181, 113, 80, 250, 108, 7, 255, 237, 129, 226, 79, 107, 112, 166, 103,
    241, 24, 223, 239, 120, 198, 58, 60, 82, 128, 3, 184, 66, 143, 224, 145, 224, 81, 206, 163, 45,
    63, 90, 168, 114, 59, 33, 159, 95, 28, 139, 123, 98, 125, 196, 15, 70, 194, 253, 54, 14, 109,
    226, 71, 17, 161, 93, 186, 87, 244, 138, 20, 52, 123, 251, 26, 36, 17, 46, 52, 231, 232, 76, 31,
    221, 84, 37, 216, 165, 212, 106, 197, 242, 98, 43, 39, 175, 254, 145, 190, 84, 118, 222, 187,
    136, 120, 163, 236, 249,
];

pub static mut rndindex: i32 = 0;
pub static mut prndindex: i32 = 0;

pub unsafe fn P_Random() -> i32 {
    prndindex = (prndindex + 1) & 0xff;
    rndtable[prndindex as usize] as i32
}

pub unsafe fn M_Random() -> i32 {
    rndindex = (rndindex + 1) & 0xff;
    rndtable[rndindex as usize] as i32
}

pub unsafe fn M_ClearRandom() {
    rndindex = 0;
    prndindex = 0;
}

// ------------------------------------------------------------------ m_argv.c
pub static mut myargc: i32 = 0;
pub static mut myargv: *mut *mut u8 = core::ptr::null_mut();

pub unsafe fn M_CheckParm(check: *const u8) -> i32 {
    for i in 1..myargc {
        if strcasecmp(check, *myargv.add(i as usize)) == 0 {
            return i;
        }
    }
    0
}

/// Convenience accessor for `myargv[i]`.
#[inline]
pub unsafe fn argv(i: i32) -> *mut u8 {
    *myargv.add(i as usize)
}

// ----------------------------------------------------------------- m_cheat.c
#[derive(Clone, Copy)]
pub struct cheatseq_t {
    pub sequence: *mut u8,
    pub p: *mut u8,
}

pub const fn SCRAMBLE(a: u8) -> u8 {
    ((a & 1) << 7) + ((a & 2) << 5) + (a & 4) + ((a & 8) << 1) + ((a & 16) >> 1) + (a & 32)
        + ((a & 64) >> 5)
        + ((a & 128) >> 7)
}

static mut cheat_firsttime: bool = true;
static mut cheat_xlate_table: [u8; 256] = [0; 256];

pub unsafe fn cht_CheckCheat(cht: *mut cheatseq_t, key: u8) -> i32 {
    let mut rc = 0;
    if cheat_firsttime {
        cheat_firsttime = false;
        for i in 0..256 {
            cheat_xlate_table[i] = SCRAMBLE(i as u8);
        }
    }
    if (*cht).p.is_null() {
        (*cht).p = (*cht).sequence;
    }
    if *(*cht).p == 0 {
        *(*cht).p = key;
        (*cht).p = (*cht).p.add(1);
    } else if cheat_xlate_table[key as usize] == *(*cht).p {
        (*cht).p = (*cht).p.add(1);
    } else {
        (*cht).p = (*cht).sequence;
    }
    if *(*cht).p == 1 {
        (*cht).p = (*cht).p.add(1);
    } else if *(*cht).p == 0xff {
        (*cht).p = (*cht).sequence;
        rc = 1;
    }
    rc
}

pub unsafe fn cht_GetParam(cht: *mut cheatseq_t, mut buffer: *mut u8) {
    let mut p = (*cht).sequence;
    loop {
        let c = *p;
        p = p.add(1);
        if c == 1 {
            break;
        }
    }
    let mut c;
    loop {
        c = *p;
        *buffer = c;
        buffer = buffer.add(1);
        *p = 0;
        p = p.add(1);
        if !(c != 0 && *p != 0xff) {
            break;
        }
    }
    if *p == 0xff {
        *buffer = 0;
    }
}

// ----------------------------------------------------------------- d_items.c
const fn wi(ammo: i32, up_: i32, dn: i32, rd: i32, atk: i32, fl: i32) -> weaponinfo_t {
    weaponinfo_t { ammo, upstate: up_, downstate: dn, readystate: rd, atkstate: atk, flashstate: fl }
}

pub static mut weaponinfo: [weaponinfo_t; NUMWEAPONS] = [
    wi(am_noammo, S_PUNCHUP, S_PUNCHDOWN, S_PUNCH, S_PUNCH1, S_NULL),
    wi(am_clip, S_PISTOLUP, S_PISTOLDOWN, S_PISTOL, S_PISTOL1, S_PISTOLFLASH),
    wi(am_shell, S_SGUNUP, S_SGUNDOWN, S_SGUN, S_SGUN1, S_SGUNFLASH1),
    wi(am_clip, S_CHAINUP, S_CHAINDOWN, S_CHAIN, S_CHAIN1, S_CHAINFLASH1),
    wi(am_misl, S_MISSILEUP, S_MISSILEDOWN, S_MISSILE, S_MISSILE1, S_MISSILEFLASH1),
    wi(am_cell, S_PLASMAUP, S_PLASMADOWN, S_PLASMA, S_PLASMA1, S_PLASMAFLASH1),
    wi(am_cell, S_BFGUP, S_BFGDOWN, S_BFG, S_BFG1, S_BFGFLASH1),
    wi(am_noammo, S_SAWUP, S_SAWDOWN, S_SAW, S_SAW1, S_NULL),
    wi(am_shell, S_DSGUNUP, S_DSGUNDOWN, S_DSGUN, S_DSGUN1, S_DSGUNFLASH1),
];

// ---------------------------------------------------------------- doomstat.c
pub static mut gamemode: GameMode_t = indetermined;
pub static mut gamemission: GameMission_t = doom;
pub static mut language: Language_t = english;
pub static mut modifiedgame: boolean = false;
