//! st_stuff.c: status bar code. Does the face/direction indicator
//! animatin. Does palette indicators as well (red pain/berserk, bright
//! pickup).

use crate::*;
use core::ffi::c_void;
use core::ptr::null_mut;

// Size of statusbar. Now sensitive for scaling.
pub const ST_HEIGHT: i32 = 32 * SCREEN_MUL;
pub const ST_WIDTH: i32 = SCREENWIDTH;
pub const ST_Y: i32 = SCREENHEIGHT - ST_HEIGHT;

// States for status bar code.
pub type st_stateenum_t = i32;
pub const AutomapState: i32 = 0;
pub const FirstPersonState: i32 = 1;

// States for the chat code.
pub type st_chatstateenum_t = i32;
pub const StartChatState: i32 = 0;
pub const WaitDestState: i32 = 1;
pub const GetChatState: i32 = 2;

// STATUS BAR DATA

/// Palette indices. For damage/bonus red-/gold-shifts
const STARTREDPALS: i32 = 1;
const STARTBONUSPALS: i32 = 9;
const NUMREDPALS: i32 = 8;
const NUMBONUSPALS: i32 = 4;
/// Radiation suit, green shift.
const RADIATIONPAL: i32 = 13;

// N/256*100% probability that the normal face state will change
const ST_FACEPROBABILITY: i32 = 96;

// For Responder
const ST_TOGGLECHAT: i32 = KEY_ENTER;

// Location of status bar
const ST_X: i32 = 0;
const ST_X2: i32 = 104;

const ST_FX: i32 = 143;
const ST_FY: i32 = 169;

/// Background and foreground screen numbers
const BG: i32 = 4;
const FG: i32 = 0;

// Number of status faces.
const ST_NUMPAINFACES: i32 = 5;
const ST_NUMSTRAIGHTFACES: i32 = 3;
const ST_NUMTURNFACES: i32 = 2;
const ST_NUMSPECIALFACES: i32 = 3;

const ST_FACESTRIDE: i32 = ST_NUMSTRAIGHTFACES + ST_NUMTURNFACES + ST_NUMSPECIALFACES;

const ST_NUMEXTRAFACES: i32 = 2;

const ST_NUMFACES: usize = (ST_FACESTRIDE * ST_NUMPAINFACES + ST_NUMEXTRAFACES) as usize;

const ST_TURNOFFSET: i32 = ST_NUMSTRAIGHTFACES;
const ST_OUCHOFFSET: i32 = ST_TURNOFFSET + ST_NUMTURNFACES;
const ST_EVILGRINOFFSET: i32 = ST_OUCHOFFSET + 1;
const ST_RAMPAGEOFFSET: i32 = ST_EVILGRINOFFSET + 1;
const ST_GODFACE: i32 = ST_NUMPAINFACES * ST_FACESTRIDE;
const ST_DEADFACE: i32 = ST_GODFACE + 1;

const ST_FACESX: i32 = 143;
const ST_FACESY: i32 = 168;

const ST_EVILGRINCOUNT: i32 = 2 * TICRATE;
const ST_STRAIGHTFACECOUNT: i32 = TICRATE / 2;
const ST_TURNCOUNT: i32 = 1 * TICRATE;
const ST_OUCHCOUNT: i32 = 1 * TICRATE;
const ST_RAMPAGEDELAY: i32 = 2 * TICRATE;

const ST_MUCHPAIN: i32 = 20;

// Location and size of statistics, justified according to widget type.

// AMMO number pos.
const ST_AMMOWIDTH: i32 = 3;
const ST_AMMOX: i32 = 44;
const ST_AMMOY: i32 = 171;

// HEALTH number pos.
const ST_HEALTHWIDTH: i32 = 3;
const ST_HEALTHX: i32 = 90;
const ST_HEALTHY: i32 = 171;

// Weapon pos.
const ST_ARMSX: i32 = 111;
const ST_ARMSY: i32 = 172;
const ST_ARMSBGX: i32 = 104;
const ST_ARMSBGY: i32 = 168;
const ST_ARMSXSPACE: i32 = 12;
const ST_ARMSYSPACE: i32 = 10;

// Frags pos.
const ST_FRAGSX: i32 = 138;
const ST_FRAGSY: i32 = 171;
const ST_FRAGSWIDTH: i32 = 2;

// ARMOR number pos.
const ST_ARMORWIDTH: i32 = 3;
const ST_ARMORX: i32 = 221;
const ST_ARMORY: i32 = 171;

// Key icon positions.
const ST_KEY0X: i32 = 239;
const ST_KEY0Y: i32 = 171;
const ST_KEY1X: i32 = 239;
const ST_KEY1Y: i32 = 181;
const ST_KEY2X: i32 = 239;
const ST_KEY2Y: i32 = 191;

// Ammunition counter.
const ST_AMMO0WIDTH: i32 = 3;
const ST_AMMO0X: i32 = 288;
const ST_AMMO0Y: i32 = 173;
const ST_AMMO1X: i32 = 288;
const ST_AMMO1Y: i32 = 179;
const ST_AMMO2X: i32 = 288;
const ST_AMMO2Y: i32 = 191;
const ST_AMMO3X: i32 = 288;
const ST_AMMO3Y: i32 = 185;

// Indicate maximum ammunition. Only needed because backpack exists.
const ST_MAXAMMO0WIDTH: i32 = 3;
const ST_MAXAMMO0X: i32 = 314;
const ST_MAXAMMO0Y: i32 = 173;
const ST_MAXAMMO1X: i32 = 314;
const ST_MAXAMMO1Y: i32 = 179;
const ST_MAXAMMO2X: i32 = 314;
const ST_MAXAMMO2Y: i32 = 191;
const ST_MAXAMMO3X: i32 = 314;
const ST_MAXAMMO3Y: i32 = 185;

const ST_MSGWIDTH: usize = 52;

// main player in game
static mut plyr: *mut player_t = null_mut();

// ST_Start() has just been called
static mut st_firsttime: boolean = false;

// used to execute ST_Init() only once
static mut veryfirsttime: i32 = 1;

// lump number for PLAYPAL
static mut lu_palette: i32 = 0;

// used for timing
static mut st_clock: u32 = 0;

// used for making messages go away
static mut st_msgcounter: i32 = 0;

// used when in chat
static mut st_chatstate: st_chatstateenum_t = StartChatState;

// whether in automap or first-person
static mut st_gamestate: st_stateenum_t = FirstPersonState;

// whether left-side main status bar is active
static mut st_statusbaron: boolean = false;

// whether status bar chat is active
static mut st_chat: boolean = false;

// value of st_chat before message popped up
static mut st_oldchat: boolean = false;

// whether chat window has the cursor on
static mut st_cursoron: boolean = false;

// !deathmatch
static mut st_notdeathmatch: boolean = false;

// !deathmatch && st_statusbaron
static mut st_armson: boolean = false;

// !deathmatch
static mut st_fragson: boolean = false;

// main bar left
static mut sbar: *mut patch_t = null_mut();

// 0-9, tall numbers
static mut tallnum: [*mut patch_t; 10] = [null_mut(); 10];

// tall % sign
static mut tallpercent: *mut patch_t = null_mut();

// 0-9, short, yellow (,different!) numbers
static mut shortnum: [*mut patch_t; 10] = [null_mut(); 10];

// 3 key-cards, 3 skulls
static mut keys: [*mut patch_t; NUMCARDS] = [null_mut(); NUMCARDS];

// face status patches
static mut faces: [*mut patch_t; ST_NUMFACES] = [null_mut(); ST_NUMFACES];

// face background
static mut faceback: *mut patch_t = null_mut();

// main bar right
static mut armsbg: *mut patch_t = null_mut();

// weapon ownership patches
static mut arms: [[*mut patch_t; 2]; 6] = [[null_mut(); 2]; 6];

// ready-weapon widget
static mut w_ready: st_number_t = EMPTY_NUMBER;

// in deathmatch only, summary of frags stats
static mut w_frags: st_number_t = EMPTY_NUMBER;

// health widget
static mut w_health: st_percent_t = EMPTY_PERCENT;

// arms background
static mut w_armsbg: st_binicon_t = EMPTY_BINICON;

// weapon ownership widgets
static mut w_arms: [st_multicon_t; 6] = [EMPTY_MULTICON; 6];

// face status widget
static mut w_faces: st_multicon_t = EMPTY_MULTICON;

// keycard widgets
static mut w_keyboxes: [st_multicon_t; 3] = [EMPTY_MULTICON; 3];

// armor widget
static mut w_armor: st_percent_t = EMPTY_PERCENT;

// ammo widgets
static mut w_ammo: [st_number_t; 4] = [EMPTY_NUMBER; 4];

// max ammo widgets
static mut w_maxammo: [st_number_t; 4] = [EMPTY_NUMBER; 4];

// number of frags so far in deathmatch
static mut st_fragscount: i32 = 0;

// used to use appopriately pained face
static mut st_oldhealth: i32 = -1;

// used for evil grin
static mut oldweaponsowned: [boolean; NUMWEAPONS] = [false; NUMWEAPONS];

/// The C widgets read `(int *)&plyr->weaponowned[i+1]` directly; the port
/// stores booleans, so the weapon icons read this int mirror instead.
static mut weaponowned_int: [i32; NUMWEAPONS] = [0; NUMWEAPONS];

// count until face changes
static mut st_facecount: i32 = 0;

// current face index, used by w_faces
static mut st_faceindex: i32 = 0;

// holds key-type for each key box on bar
static mut keyboxes: [i32; 3] = [0; 3];

// a random number per tick
static mut st_randomnumber: i32 = 0;

// Massive bunches of cheat shit to keep it from being easy to figure them
// out. Yeah. Right...
pub static mut cheat_mus_seq: [u8; 9] = [0xb2, 0x26, 0xb6, 0xae, 0xea, 1, 0, 0, 0xff];
pub static mut cheat_choppers_seq: [u8; 11] = [0xb2, 0x26, 0xe2, 0x32, 0xf6, 0x2a, 0x2a, 0xa6, 0x6a, 0xea, 0xff]; // id...
pub static mut cheat_god_seq: [u8; 6] = [0xb2, 0x26, 0x26, 0xaa, 0x26, 0xff]; // iddqd
pub static mut cheat_ammo_seq: [u8; 6] = [0xb2, 0x26, 0xf2, 0x66, 0xa2, 0xff]; // idkfa
pub static mut cheat_ammonokey_seq: [u8; 5] = [0xb2, 0x26, 0x66, 0xa2, 0xff]; // idfa

// Smashing Pumpkins Into Samml Piles Of Putried Debris.
pub static mut cheat_noclip_seq: [u8; 11] = [0xb2, 0x26, 0xea, 0x2a, 0xb2, 0xea, 0x2a, 0xf6, 0x2a, 0x26, 0xff]; // idspispopd
pub static mut cheat_commercial_noclip_seq: [u8; 7] = [0xb2, 0x26, 0xe2, 0x36, 0xb2, 0x2a, 0xff]; // idclip

pub static mut cheat_powerup_seq: [[u8; 10]; 7] = [
    [0xb2, 0x26, 0x62, 0xa6, 0x32, 0xf6, 0x36, 0x26, 0x6e, 0xff], // beholdv
    [0xb2, 0x26, 0x62, 0xa6, 0x32, 0xf6, 0x36, 0x26, 0xea, 0xff], // beholds
    [0xb2, 0x26, 0x62, 0xa6, 0x32, 0xf6, 0x36, 0x26, 0xb2, 0xff], // beholdi
    [0xb2, 0x26, 0x62, 0xa6, 0x32, 0xf6, 0x36, 0x26, 0x6a, 0xff], // beholdr
    [0xb2, 0x26, 0x62, 0xa6, 0x32, 0xf6, 0x36, 0x26, 0xa2, 0xff], // beholda
    [0xb2, 0x26, 0x62, 0xa6, 0x32, 0xf6, 0x36, 0x26, 0x36, 0xff], // beholdl
    [0xb2, 0x26, 0x62, 0xa6, 0x32, 0xf6, 0x36, 0x26, 0xff, 0], // behold
];

pub static mut cheat_clev_seq: [u8; 10] = [0xb2, 0x26, 0xe2, 0x36, 0xa6, 0x6e, 1, 0, 0, 0xff]; // idclev

// my position cheat
pub static mut cheat_mypos_seq: [u8; 8] = [0xb2, 0x26, 0xb6, 0xba, 0x2a, 0xf6, 0xea, 0xff]; // idmypos

macro_rules! cheat {
    ($seq:expr) => {
        cheatseq_t { sequence: (&raw mut $seq) as *mut u8, p: null_mut() }
    };
}

// Now what?
pub static mut cheat_mus: cheatseq_t = cheat!(cheat_mus_seq);
pub static mut cheat_god: cheatseq_t = cheat!(cheat_god_seq);
pub static mut cheat_ammo: cheatseq_t = cheat!(cheat_ammo_seq);
pub static mut cheat_ammonokey: cheatseq_t = cheat!(cheat_ammonokey_seq);
pub static mut cheat_noclip: cheatseq_t = cheat!(cheat_noclip_seq);
pub static mut cheat_commercial_noclip: cheatseq_t = cheat!(cheat_commercial_noclip_seq);

pub static mut cheat_powerup: [cheatseq_t; 7] = [
    cheatseq_t { sequence: unsafe { ((&raw mut cheat_powerup_seq) as *mut u8).add(0) }, p: null_mut() },
    cheatseq_t { sequence: unsafe { ((&raw mut cheat_powerup_seq) as *mut u8).add(10) }, p: null_mut() },
    cheatseq_t { sequence: unsafe { ((&raw mut cheat_powerup_seq) as *mut u8).add(20) }, p: null_mut() },
    cheatseq_t { sequence: unsafe { ((&raw mut cheat_powerup_seq) as *mut u8).add(30) }, p: null_mut() },
    cheatseq_t { sequence: unsafe { ((&raw mut cheat_powerup_seq) as *mut u8).add(40) }, p: null_mut() },
    cheatseq_t { sequence: unsafe { ((&raw mut cheat_powerup_seq) as *mut u8).add(50) }, p: null_mut() },
    cheatseq_t { sequence: unsafe { ((&raw mut cheat_powerup_seq) as *mut u8).add(60) }, p: null_mut() },
];

pub static mut cheat_choppers: cheatseq_t = cheat!(cheat_choppers_seq);
pub static mut cheat_clev: cheatseq_t = cheat!(cheat_clev_seq);
pub static mut cheat_mypos: cheatseq_t = cheat!(cheat_mypos_seq);

// STATUS BAR CODE

pub unsafe fn ST_refreshBackground() {
    if st_statusbaron {
        V_DrawPatch(ST_X, 0, BG, sbar);

        if netgame {
            V_DrawPatch(ST_FX, 0, BG, faceback);
        }

        V_CopyRect(ST_X, 0, BG, ST_WIDTH, ST_HEIGHT, ST_X, ST_Y, FG);
    }
}

static mut mypos_buf: [u8; ST_MSGWIDTH] = [0; ST_MSGWIDTH];

/// Respond to keyboard input events, intercept cheats.
pub unsafe fn ST_Responder(ev: *mut event_t) -> boolean {
    let p = plyr;
    // Filter automap on/off.
    if (*ev).type_ == ev_keyup && ((*ev).data1 as u32 & 0xffff0000) == AM_MSGHEADER as u32 {
        match (*ev).data1 {
            AM_MSGENTERED => {
                st_gamestate = AutomapState;
                st_firsttime = true;
            }
            AM_MSGEXITED => {
                st_gamestate = FirstPersonState;
            }
            _ => {}
        }
    }
    // if a user keypress...
    else if (*ev).type_ == ev_keydown {
        let key = (*ev).data1 as u8;
        if !netgame {
            // b. - enabled for more debug fun.
            // if (gameskill != sk_nightmare) {

            // 'dqd' cheat for toggleable god mode
            if cht_CheckCheat(&raw mut cheat_god, key) != 0 {
                (*p).cheats ^= CF_GODMODE;
                if (*p).cheats & CF_GODMODE != 0 {
                    if !(*p).mo.is_null() {
                        (*(*p).mo).health = 100;
                    }
                    (*p).health = 100;
                    (*p).message = STSTR_DQDON;
                } else {
                    (*p).message = STSTR_DQDOFF;
                }
            }
            // 'fa' cheat for killer fucking arsenal
            else if cht_CheckCheat(&raw mut cheat_ammonokey, key) != 0 {
                (*p).armorpoints = 200;
                (*p).armortype = 2;
                for i in 0..NUMWEAPONS {
                    (*p).weaponowned[i] = true;
                }
                for i in 0..NUMAMMO {
                    (*p).ammo[i] = (*p).maxammo[i];
                }
                (*p).message = STSTR_FAADDED;
            }
            // 'kfa' cheat for key full ammo
            else if cht_CheckCheat(&raw mut cheat_ammo, key) != 0 {
                (*p).armorpoints = 200;
                (*p).armortype = 2;
                for i in 0..NUMWEAPONS {
                    (*p).weaponowned[i] = true;
                }
                for i in 0..NUMAMMO {
                    (*p).ammo[i] = (*p).maxammo[i];
                }
                for i in 0..NUMCARDS {
                    (*p).cards[i] = true;
                }
                (*p).message = STSTR_KFAADDED;
            }
            // 'mus' cheat for changing music
            else if cht_CheckCheat(&raw mut cheat_mus, key) != 0 {
                let mut buf = [0u8; 3];
                (*p).message = STSTR_MUS;
                cht_GetParam(&raw mut cheat_mus, buf.as_mut_ptr());

                let b0 = buf[0] as i32;
                let b1 = buf[1] as i32;
                if gamemode == commercial {
                    let musnum = mus_runnin + (b0 - b'0' as i32) * 10 + b1 - b'0' as i32 - 1;
                    if ((b0 - b'0' as i32) * 10 + b1 - b'0' as i32) > 35 {
                        (*p).message = STSTR_NOMUS;
                    } else {
                        S_ChangeMusic(musnum, 1);
                    }
                } else {
                    let musnum = mus_e1m1 + (b0 - b'1' as i32) * 9 + (b1 - b'1' as i32);
                    if ((b0 - b'1' as i32) * 9 + b1 - b'1' as i32) > 31 {
                        (*p).message = STSTR_NOMUS;
                    } else {
                        S_ChangeMusic(musnum, 1);
                    }
                }
            }
            // Simplified, accepting both "noclip" and "idspispopd". no
            // clipping mode cheat
            else if cht_CheckCheat(&raw mut cheat_noclip, key) != 0
                || cht_CheckCheat(&raw mut cheat_commercial_noclip, key) != 0
            {
                (*p).cheats ^= CF_NOCLIP;
                if (*p).cheats & CF_NOCLIP != 0 {
                    (*p).message = STSTR_NCON;
                } else {
                    (*p).message = STSTR_NCOFF;
                }
            }
            // 'behold?' power-up cheats
            for i in 0..6 {
                if cht_CheckCheat(&raw mut cheat_powerup[i], key) != 0 {
                    if (*p).powers[i] == 0 {
                        P_GivePower(p, i as i32);
                    } else if i as i32 != pw_strength {
                        (*p).powers[i] = 1;
                    } else {
                        (*p).powers[i] = 0;
                    }
                    (*p).message = STSTR_BEHOLDX;
                }
            }

            // 'behold' power-up menu
            if cht_CheckCheat(&raw mut cheat_powerup[6], key) != 0 {
                (*p).message = STSTR_BEHOLD;
            }
            // 'choppers' invulnerability & chainsaw
            else if cht_CheckCheat(&raw mut cheat_choppers, key) != 0 {
                (*p).weaponowned[wp_chainsaw as usize] = true;
                (*p).powers[pw_invulnerability as usize] = 1;
                (*p).message = STSTR_CHOPPERS;
            }
            // 'mypos' for player position
            else if cht_CheckCheat(&raw mut cheat_mypos, key) != 0 {
                let mo = players[consoleplayer as usize].mo;
                sprintf!(
                    mypos_buf.as_mut_ptr(),
                    "ang=0x{:x};x,y=(0x{:x},0x{:x})",
                    (*mo).angle,
                    (*mo).x as u32,
                    (*mo).y as u32
                );
                (*p).message = mypos_buf.as_ptr();
            }
        }

        // 'clev' change-level cheat
        if cht_CheckCheat(&raw mut cheat_clev, key) != 0 {
            let mut buf = [0u8; 3];
            cht_GetParam(&raw mut cheat_clev, buf.as_mut_ptr());

            let (epsd, map);
            if gamemode == commercial {
                epsd = 0;
                map = (buf[0] as i32 - b'0' as i32) * 10 + buf[1] as i32 - b'0' as i32;
            } else {
                epsd = buf[0] as i32 - b'0' as i32;
                map = buf[1] as i32 - b'0' as i32;
            }

            // Catch invalid maps.
            if epsd < 1 {
                return false;
            }
            if map < 1 {
                return false;
            }
            // Ohmygod - this is not going to work.
            if gamemode == retail && (epsd > 4 || map > 9) {
                return false;
            }
            if gamemode == registered && (epsd > 3 || map > 9) {
                return false;
            }
            if gamemode == shareware && (epsd > 1 || map > 9) {
                return false;
            }
            if gamemode == commercial && (epsd > 1 || map > 34) {
                return false;
            }

            // So be it.
            (*p).message = STSTR_CLEV;
            G_DeferedInitNew(gameskill, epsd, map);
        }
    }
    false
}

static mut lastcalc: i32 = 0;
static mut oldhealth: i32 = -1;

pub unsafe fn ST_calcPainOffset() -> i32 {
    let health = if (*plyr).health > 100 { 100 } else { (*plyr).health };

    if health != oldhealth {
        lastcalc = ST_FACESTRIDE * (((100 - health) * ST_NUMPAINFACES) / 101);
        oldhealth = health;
    }
    lastcalc
}

static mut lastattackdown: i32 = -1;
static mut priority: i32 = 0;

/// This is a not-very-pretty routine which handles the face states and
/// their timing. the precedence of expressions is:
///  dead > evil grin > turned head > straight ahead
pub unsafe fn ST_updateFaceWidget() {
    let p = plyr;

    if priority < 10 {
        // dead
        if (*p).health == 0 {
            priority = 9;
            st_faceindex = ST_DEADFACE;
            st_facecount = 1;
        }
    }

    if priority < 9 && (*p).bonuscount != 0 {
        // picking up bonus
        let mut doevilgrin = false;

        for i in 0..NUMWEAPONS {
            if oldweaponsowned[i] != (*p).weaponowned[i] {
                doevilgrin = true;
                oldweaponsowned[i] = (*p).weaponowned[i];
            }
        }
        if doevilgrin {
            // evil grin if just picked up weapon
            priority = 8;
            st_facecount = ST_EVILGRINCOUNT;
            st_faceindex = ST_calcPainOffset() + ST_EVILGRINOFFSET;
        }
    }

    if priority < 8 && (*p).damagecount != 0 && !(*p).attacker.is_null() && (*p).attacker != (*p).mo {
        // being attacked
        priority = 7;

        if (*p).health - st_oldhealth > ST_MUCHPAIN {
            st_facecount = ST_TURNCOUNT;
            st_faceindex = ST_calcPainOffset() + ST_OUCHOFFSET;
        } else {
            let badguyangle = R_PointToAngle2((*(*p).mo).x, (*(*p).mo).y, (*(*p).attacker).x, (*(*p).attacker).y);
            let (diffang, i);
            if badguyangle > (*(*p).mo).angle {
                // whether right or left
                diffang = badguyangle.wrapping_sub((*(*p).mo).angle);
                i = diffang > ANG180;
            } else {
                // whether left or right
                diffang = (*(*p).mo).angle.wrapping_sub(badguyangle);
                i = diffang <= ANG180;
            } // confusing, aint it?

            st_facecount = ST_TURNCOUNT;
            st_faceindex = ST_calcPainOffset();

            if diffang < ANG45 {
                // head-on
                st_faceindex += ST_RAMPAGEOFFSET;
            } else if i {
                // turn face right
                st_faceindex += ST_TURNOFFSET;
            } else {
                // turn face left
                st_faceindex += ST_TURNOFFSET + 1;
            }
        }
    }

    if priority < 7 {
        // getting hurt because of your own damn stupidity
        if (*p).damagecount != 0 {
            if (*p).health - st_oldhealth > ST_MUCHPAIN {
                priority = 7;
                st_facecount = ST_TURNCOUNT;
                st_faceindex = ST_calcPainOffset() + ST_OUCHOFFSET;
            } else {
                priority = 6;
                st_facecount = ST_TURNCOUNT;
                st_faceindex = ST_calcPainOffset() + ST_RAMPAGEOFFSET;
            }
        }
    }

    if priority < 6 {
        // rapid firing
        if (*p).attackdown != 0 {
            if lastattackdown == -1 {
                lastattackdown = ST_RAMPAGEDELAY;
            } else {
                lastattackdown -= 1;
                if lastattackdown == 0 {
                    priority = 5;
                    st_faceindex = ST_calcPainOffset() + ST_RAMPAGEOFFSET;
                    st_facecount = 1;
                    lastattackdown = 1;
                }
            }
        } else {
            lastattackdown = -1;
        }
    }

    if priority < 5 {
        // invulnerability
        if (*p).cheats & CF_GODMODE != 0 || (*p).powers[pw_invulnerability as usize] != 0 {
            priority = 4;
            st_faceindex = ST_GODFACE;
            st_facecount = 1;
        }
    }

    // look left or look right if the facecount has timed out
    if st_facecount == 0 {
        st_faceindex = ST_calcPainOffset() + (st_randomnumber % 3);
        st_facecount = ST_STRAIGHTFACECOUNT;
        priority = 0;
    }

    st_facecount -= 1;
}

/// "n/a"
static mut largeammo: i32 = 1994;

unsafe fn update_weapon_mirror() {
    for i in 0..NUMWEAPONS {
        weaponowned_int[i] = (*plyr).weaponowned[i] as i32;
    }
}

pub unsafe fn ST_updateWidgets() {
    let p = plyr;

    // must redirect the pointer if the ready weapon has changed.
    let ammo = weaponinfo[(*p).readyweapon as usize].ammo;
    if ammo == am_noammo {
        w_ready.num = &raw mut largeammo;
    } else {
        w_ready.num = &raw mut (*p).ammo[ammo as usize];
    }
    w_ready.data = (*p).readyweapon;

    // update keycard multiple widgets
    for i in 0..3 {
        keyboxes[i] = if (*p).cards[i] { i as i32 } else { -1 };
        if (*p).cards[i + 3] {
            keyboxes[i] = i as i32 + 3;
        }
    }

    // refresh everything if this is him coming back to life
    ST_updateFaceWidget();

    // used by the w_armsbg widget
    st_notdeathmatch = deathmatch == 0;

    // used by w_arms[] widgets
    st_armson = st_statusbaron && deathmatch == 0;

    // used by w_frags widget
    st_fragson = deathmatch != 0 && st_statusbaron;
    st_fragscount = 0;

    for i in 0..MAXPLAYERS {
        if i as i32 != consoleplayer {
            st_fragscount += (*p).frags[i];
        } else {
            st_fragscount -= (*p).frags[i];
        }
    }

    update_weapon_mirror();

    // get rid of chat window if up because of message
    st_msgcounter -= 1;
    if st_msgcounter == 0 {
        st_chat = st_oldchat;
    }
}

pub unsafe fn ST_Ticker() {
    st_clock = st_clock.wrapping_add(1);
    st_randomnumber = M_Random();
    ST_updateWidgets();
    st_oldhealth = (*plyr).health;
}

static mut st_palette: i32 = 0;

pub unsafe fn ST_doPaletteStuff() {
    let p = plyr;
    let mut cnt = (*p).damagecount;

    if (*p).powers[pw_strength as usize] != 0 {
        // slowly fade the berzerk out
        let bzc = 12 - ((*p).powers[pw_strength as usize] >> 6);
        if bzc > cnt {
            cnt = bzc;
        }
    }

    let palette = if cnt != 0 {
        let mut palette = (cnt + 7) >> 3;
        if palette >= NUMREDPALS {
            palette = NUMREDPALS - 1;
        }
        palette + STARTREDPALS
    } else if (*p).bonuscount != 0 {
        let mut palette = ((*p).bonuscount + 7) >> 3;
        if palette >= NUMBONUSPALS {
            palette = NUMBONUSPALS - 1;
        }
        palette + STARTBONUSPALS
    } else if (*p).powers[pw_ironfeet as usize] > 4 * 32 || (*p).powers[pw_ironfeet as usize] & 8 != 0 {
        RADIATIONPAL
    } else {
        0
    };

    if palette != st_palette {
        st_palette = palette;
        let pal = (W_CacheLumpNum(lu_palette, PU_CACHE) as *mut u8).add((palette * 768) as usize);
        I_SetPalette(pal);
    }
}

pub unsafe fn ST_drawWidgets(refresh: boolean) {
    // used by w_arms[] widgets
    st_armson = st_statusbaron && deathmatch == 0;

    // used by w_frags widget
    st_fragson = deathmatch != 0 && st_statusbaron;

    update_weapon_mirror();

    STlib_updateNum(&raw mut w_ready, refresh);

    for i in 0..4 {
        STlib_updateNum(&raw mut w_ammo[i], refresh);
        STlib_updateNum(&raw mut w_maxammo[i], refresh);
    }

    STlib_updatePercent(&raw mut w_health, refresh);
    STlib_updatePercent(&raw mut w_armor, refresh);

    STlib_updateBinIcon(&raw mut w_armsbg, refresh);

    for i in 0..6 {
        STlib_updateMultIcon(&raw mut w_arms[i], refresh);
    }

    STlib_updateMultIcon(&raw mut w_faces, refresh);

    for i in 0..3 {
        STlib_updateMultIcon(&raw mut w_keyboxes[i], refresh);
    }

    STlib_updateNum(&raw mut w_frags, refresh);
}

pub unsafe fn ST_doRefresh() {
    st_firsttime = false;

    // draw status bar background to off-screen buff
    ST_refreshBackground();

    // and refresh all widgets
    ST_drawWidgets(true);
}

pub unsafe fn ST_diffDraw() {
    // update all widgets
    ST_drawWidgets(false);
}

pub unsafe fn ST_Drawer(fullscreen_: boolean, refresh: boolean) {
    st_statusbaron = !fullscreen_ || automapactive;
    st_firsttime = st_firsttime || refresh;

    // Do red-/gold-shifts from damage/items
    ST_doPaletteStuff();

    // If just after ST_Start(), refresh all
    if st_firsttime {
        ST_doRefresh();
    } else {
        // Otherwise, update as little as possible
        ST_diffDraw();
    }
}

unsafe fn lump(name: &str) -> *mut patch_t {
    let c = leak_cstr(name);
    let p = W_CacheLumpName(c, PU_STATIC) as *mut patch_t;
    free(c);
    p
}

pub unsafe fn ST_loadGraphics() {
    // Load the numbers, tall and short
    for i in 0..10 {
        tallnum[i] = lump(&format!("STTNUM{}", i));
        shortnum[i] = lump(&format!("STYSNUM{}", i));
    }

    // Load percent key. Note: why not load STMINUS here, too?
    tallpercent = lump("STTPRCNT");

    // key cards
    for i in 0..NUMCARDS {
        keys[i] = lump(&format!("STKEYS{}", i));
    }

    // arms background
    armsbg = lump("STARMS");

    // arms ownership widgets
    for i in 0..6 {
        arms[i][0] = lump(&format!("STGNUM{}", i + 2));
        // gray #
        // yellow #
        arms[i][1] = shortnum[i + 2];
    }

    // face backgrounds for different color players
    faceback = lump(&format!("STFB{}", consoleplayer));

    // status bar background bits
    sbar = lump("STBAR");

    // face states
    let mut facenum = 0;
    for i in 0..ST_NUMPAINFACES {
        for j in 0..ST_NUMSTRAIGHTFACES {
            faces[facenum] = lump(&format!("STFST{}{}", i, j));
            facenum += 1;
        }
        faces[facenum] = lump(&format!("STFTR{}0", i)); // turn right
        facenum += 1;
        faces[facenum] = lump(&format!("STFTL{}0", i)); // turn left
        facenum += 1;
        faces[facenum] = lump(&format!("STFOUCH{}", i)); // ouch!
        facenum += 1;
        faces[facenum] = lump(&format!("STFEVL{}", i)); // evil grin ;)
        facenum += 1;
        faces[facenum] = lump(&format!("STFKILL{}", i)); // pissed off
        facenum += 1;
    }
    faces[facenum] = lump("STFGOD0");
    facenum += 1;
    faces[facenum] = lump("STFDEAD0");
}

pub unsafe fn ST_loadData() {
    lu_palette = W_GetNumForName(c!("PLAYPAL"));
    ST_loadGraphics();
}

pub unsafe fn ST_unloadGraphics() {
    // unload the numbers, tall and short
    for i in 0..10 {
        Z_ChangeTag(tallnum[i], PU_CACHE);
        Z_ChangeTag(shortnum[i], PU_CACHE);
    }
    // unload tall percent
    Z_ChangeTag(tallpercent, PU_CACHE);

    // unload arms background
    Z_ChangeTag(armsbg, PU_CACHE);

    // unload gray #'s
    for i in 0..6 {
        Z_ChangeTag(arms[i][0], PU_CACHE);
    }

    // unload the key cards
    for i in 0..NUMCARDS {
        Z_ChangeTag(keys[i], PU_CACHE);
    }

    Z_ChangeTag(sbar, PU_CACHE);
    Z_ChangeTag(faceback, PU_CACHE);

    for i in 0..ST_NUMFACES {
        Z_ChangeTag(faces[i], PU_CACHE);
    }

    // Note: nobody ain't seen no unloading of stminus yet. Dude.
}

pub unsafe fn ST_unloadData() {
    ST_unloadGraphics();
}

pub unsafe fn ST_initData() {
    st_firsttime = true;
    plyr = &raw mut players[consoleplayer as usize];

    st_clock = 0;
    st_chatstate = StartChatState;
    st_gamestate = FirstPersonState;

    st_statusbaron = true;
    st_chat = false;
    st_oldchat = false;
    st_cursoron = false;

    st_faceindex = 0;
    st_palette = -1;

    st_oldhealth = -1;

    for i in 0..NUMWEAPONS {
        oldweaponsowned[i] = (*plyr).weaponowned[i];
    }

    for i in 0..3 {
        keyboxes[i] = -1;
    }

    STlib_init();
}

pub unsafe fn ST_createWidgets() {
    let p = plyr;
    let tall = (&raw mut tallnum) as *mut *mut patch_t;
    let short = (&raw mut shortnum) as *mut *mut patch_t;
    let sbon = &raw mut st_statusbaron;

    // ready weapon ammo
    STlib_initNum(
        &raw mut w_ready,
        ST_AMMOX,
        ST_AMMOY,
        tall,
        &raw mut (*p).ammo[weaponinfo[(*p).readyweapon as usize].ammo as usize & 3],
        sbon,
        ST_AMMOWIDTH,
    );

    // the last weapon type
    w_ready.data = (*p).readyweapon;

    // health percentage
    STlib_initPercent(&raw mut w_health, ST_HEALTHX, ST_HEALTHY, tall, &raw mut (*p).health, sbon, tallpercent);

    // arms background
    STlib_initBinIcon(&raw mut w_armsbg, ST_ARMSBGX, ST_ARMSBGY, armsbg, &raw mut st_notdeathmatch, sbon);

    // weapons owned
    update_weapon_mirror();
    for i in 0..6 {
        STlib_initMultIcon(
            &raw mut w_arms[i],
            ST_ARMSX + (i as i32 % 3) * ST_ARMSXSPACE,
            ST_ARMSY + (i as i32 / 3) * ST_ARMSYSPACE,
            arms[i].as_mut_ptr(),
            &raw mut weaponowned_int[i + 1],
            &raw mut st_armson,
        );
    }

    // frags sum
    STlib_initNum(&raw mut w_frags, ST_FRAGSX, ST_FRAGSY, tall, &raw mut st_fragscount, &raw mut st_fragson, ST_FRAGSWIDTH);

    // faces
    STlib_initMultIcon(
        &raw mut w_faces,
        ST_FACESX,
        ST_FACESY,
        (&raw mut faces) as *mut *mut patch_t,
        &raw mut st_faceindex,
        sbon,
    );

    // armor percentage - should be colored later
    STlib_initPercent(&raw mut w_armor, ST_ARMORX, ST_ARMORY, tall, &raw mut (*p).armorpoints, sbon, tallpercent);

    // keyboxes 0-2
    let keyp = (&raw mut keys) as *mut *mut patch_t;
    STlib_initMultIcon(&raw mut w_keyboxes[0], ST_KEY0X, ST_KEY0Y, keyp, &raw mut keyboxes[0], sbon);
    STlib_initMultIcon(&raw mut w_keyboxes[1], ST_KEY1X, ST_KEY1Y, keyp, &raw mut keyboxes[1], sbon);
    STlib_initMultIcon(&raw mut w_keyboxes[2], ST_KEY2X, ST_KEY2Y, keyp, &raw mut keyboxes[2], sbon);

    // ammo count (all four kinds)
    let ammox = [(ST_AMMO0X, ST_AMMO0Y), (ST_AMMO1X, ST_AMMO1Y), (ST_AMMO2X, ST_AMMO2Y), (ST_AMMO3X, ST_AMMO3Y)];
    for (i, (x, y)) in ammox.iter().enumerate() {
        STlib_initNum(&raw mut w_ammo[i], *x, *y, short, &raw mut (*p).ammo[i], sbon, ST_AMMO0WIDTH);
    }

    // max ammo count (all four kinds)
    let maxx = [
        (ST_MAXAMMO0X, ST_MAXAMMO0Y),
        (ST_MAXAMMO1X, ST_MAXAMMO1Y),
        (ST_MAXAMMO2X, ST_MAXAMMO2Y),
        (ST_MAXAMMO3X, ST_MAXAMMO3Y),
    ];
    for (i, (x, y)) in maxx.iter().enumerate() {
        STlib_initNum(&raw mut w_maxammo[i], *x, *y, short, &raw mut (*p).maxammo[i], sbon, ST_MAXAMMO0WIDTH);
    }
}

static mut st_stopped: boolean = true;

pub unsafe fn ST_Start() {
    if !st_stopped {
        ST_Stop();
    }
    ST_initData();
    ST_createWidgets();
    st_stopped = false;
}

pub unsafe fn ST_Stop() {
    if st_stopped {
        return;
    }
    I_SetPalette(W_CacheLumpNum(lu_palette, PU_CACHE) as *mut u8);
    st_stopped = true;
}

pub unsafe fn ST_Init() {
    veryfirsttime = 0;
    ST_loadData();
    screens[4] = Z_Malloc(ST_WIDTH * ST_HEIGHT, PU_STATIC, null_mut()) as *mut u8;
}

#[allow(dead_code)]
fn _unused() -> *mut c_void {
    null_mut()
}
