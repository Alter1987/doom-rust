//! Shared type definitions and constants translated from the linuxdoom
//! headers: doomtype.h, doomdef.h, doomdata.h, d_think.h, d_event.h,
//! d_ticcmd.h, d_items.h, d_player.h, d_net.h, p_mobj.h, p_pspr.h,
//! p_local.h, p_spec.h, r_defs.h, info.h, sounds.h, tables.h, m_fixed.h,
//! m_bbox.h, z_zone.h, w_wad.h.

use core::ffi::c_void;

pub type byte = u8;
pub type boolean = bool;
pub type fixed_t = i32;
pub type angle_t = u32;
pub type lighttable_t = u8;

/// All-zero value of a plain-data struct (raw pointers, ints, bools,
/// `actionf_t::Null`). Mirrors C static zero initialisation.
pub const fn zeroed<T>() -> T {
    unsafe { core::mem::zeroed() }
}

// doomtype.h
pub const MAXCHAR: i8 = 0x7f;
pub const MAXSHORT: i16 = 0x7fff;
pub const MAXINT: i32 = 0x7fffffff;
pub const MININT: i32 = 0x80000000u32 as i32;
pub const MINSHORT: i16 = 0x8000u16 as i16;

// ---------------------------------------------------------------- doomdef.h
pub const VERSION: i32 = 110;

pub type GameMode_t = i32;
pub const shareware: i32 = 0;
pub const registered: i32 = 1;
pub const commercial: i32 = 2;
pub const retail: i32 = 3;
pub const indetermined: i32 = 4;

pub type GameMission_t = i32;
pub const doom: i32 = 0;
pub const doom2: i32 = 1;
pub const pack_tnt: i32 = 2;
pub const pack_plut: i32 = 3;
pub const none: i32 = 4;

pub type Language_t = i32;
pub const english: i32 = 0;
pub const french: i32 = 1;
pub const german: i32 = 2;
pub const unknown: i32 = 3;

pub const BASE_WIDTH: i32 = 320;
pub const SCREEN_MUL: i32 = 1;
pub const SCREENWIDTH: i32 = 320;
pub const SCREENHEIGHT: i32 = 200;
pub const MAXPLAYERS: usize = 4;
pub const TICRATE: i32 = 35;

pub type gamestate_t = i32;
pub const GS_LEVEL: i32 = 0;
pub const GS_INTERMISSION: i32 = 1;
pub const GS_FINALE: i32 = 2;
pub const GS_DEMOSCREEN: i32 = 3;

pub const MTF_EASY: i32 = 1;
pub const MTF_NORMAL: i32 = 2;
pub const MTF_HARD: i32 = 4;
pub const MTF_AMBUSH: i32 = 8;

pub type skill_t = i32;
pub const sk_baby: i32 = 0;
pub const sk_easy: i32 = 1;
pub const sk_medium: i32 = 2;
pub const sk_hard: i32 = 3;
pub const sk_nightmare: i32 = 4;

pub type card_t = i32;
pub const it_bluecard: i32 = 0;
pub const it_yellowcard: i32 = 1;
pub const it_redcard: i32 = 2;
pub const it_blueskull: i32 = 3;
pub const it_yellowskull: i32 = 4;
pub const it_redskull: i32 = 5;
pub const NUMCARDS: usize = 6;

pub type weapontype_t = i32;
pub const wp_fist: i32 = 0;
pub const wp_pistol: i32 = 1;
pub const wp_shotgun: i32 = 2;
pub const wp_chaingun: i32 = 3;
pub const wp_missile: i32 = 4;
pub const wp_plasma: i32 = 5;
pub const wp_bfg: i32 = 6;
pub const wp_chainsaw: i32 = 7;
pub const wp_supershotgun: i32 = 8;
pub const NUMWEAPONS: usize = 9;
pub const wp_nochange: i32 = 10;

pub type ammotype_t = i32;
pub const am_clip: i32 = 0;
pub const am_shell: i32 = 1;
pub const am_cell: i32 = 2;
pub const am_misl: i32 = 3;
pub const NUMAMMO: usize = 4;
pub const am_noammo: i32 = 5;

pub type powertype_t = i32;
pub const pw_invulnerability: i32 = 0;
pub const pw_strength: i32 = 1;
pub const pw_invisibility: i32 = 2;
pub const pw_ironfeet: i32 = 3;
pub const pw_allmap: i32 = 4;
pub const pw_infrared: i32 = 5;
pub const NUMPOWERS: usize = 6;

pub const INVULNTICS: i32 = 30 * TICRATE;
pub const INVISTICS: i32 = 60 * TICRATE;
pub const INFRATICS: i32 = 120 * TICRATE;
pub const IRONTICS: i32 = 60 * TICRATE;

pub const KEY_RIGHTARROW: i32 = 0xae;
pub const KEY_LEFTARROW: i32 = 0xac;
pub const KEY_UPARROW: i32 = 0xad;
pub const KEY_DOWNARROW: i32 = 0xaf;
pub const KEY_ESCAPE: i32 = 27;
pub const KEY_ENTER: i32 = 13;
pub const KEY_TAB: i32 = 9;
pub const KEY_F1: i32 = 0x80 + 0x3b;
pub const KEY_F2: i32 = 0x80 + 0x3c;
pub const KEY_F3: i32 = 0x80 + 0x3d;
pub const KEY_F4: i32 = 0x80 + 0x3e;
pub const KEY_F5: i32 = 0x80 + 0x3f;
pub const KEY_F6: i32 = 0x80 + 0x40;
pub const KEY_F7: i32 = 0x80 + 0x41;
pub const KEY_F8: i32 = 0x80 + 0x42;
pub const KEY_F9: i32 = 0x80 + 0x43;
pub const KEY_F10: i32 = 0x80 + 0x44;
pub const KEY_F11: i32 = 0x80 + 0x57;
pub const KEY_F12: i32 = 0x80 + 0x58;
pub const KEY_BACKSPACE: i32 = 127;
pub const KEY_PAUSE: i32 = 0xff;
pub const KEY_EQUALS: i32 = 0x3d;
pub const KEY_MINUS: i32 = 0x2d;
pub const KEY_RSHIFT: i32 = 0x80 + 0x36;
pub const KEY_RCTRL: i32 = 0x80 + 0x1d;
pub const KEY_RALT: i32 = 0x80 + 0x38;
pub const KEY_LALT: i32 = KEY_RALT;

// --------------------------------------------------------------- m_fixed.h
pub const FRACBITS: i32 = 16;
pub const FRACUNIT: i32 = 1 << FRACBITS;

// ---------------------------------------------------------------- tables.h
pub const PI: f64 = 3.141592657;
pub const FINEANGLES: i32 = 8192;
pub const FINEMASK: i32 = FINEANGLES - 1;
pub const ANGLETOFINESHIFT: i32 = 19;
pub const ANG45: u32 = 0x20000000;
pub const ANG90: u32 = 0x40000000;
pub const ANG180: u32 = 0x80000000;
pub const ANG270: u32 = 0xc0000000;
pub const SLOPERANGE: i32 = 2048;
pub const SLOPEBITS: i32 = 11;
pub const DBITS: i32 = FRACBITS - SLOPEBITS;

// ----------------------------------------------------------------- m_bbox.h
pub const BOXTOP: usize = 0;
pub const BOXBOTTOM: usize = 1;
pub const BOXLEFT: usize = 2;
pub const BOXRIGHT: usize = 3;

// --------------------------------------------------------------- doomdata.h
pub const ML_LABEL: i32 = 0;
pub const ML_THINGS: i32 = 1;
pub const ML_LINEDEFS: i32 = 2;
pub const ML_SIDEDEFS: i32 = 3;
pub const ML_VERTEXES: i32 = 4;
pub const ML_SEGS: i32 = 5;
pub const ML_SSECTORS: i32 = 6;
pub const ML_NODES: i32 = 7;
pub const ML_SECTORS: i32 = 8;
pub const ML_REJECT: i32 = 9;
pub const ML_BLOCKMAP: i32 = 10;

#[repr(C, packed)]
#[derive(Clone, Copy)]
pub struct mapvertex_t {
    pub x: i16,
    pub y: i16,
}

#[repr(C, packed)]
#[derive(Clone, Copy)]
pub struct mapsidedef_t {
    pub textureoffset: i16,
    pub rowoffset: i16,
    pub toptexture: [u8; 8],
    pub bottomtexture: [u8; 8],
    pub midtexture: [u8; 8],
    pub sector: i16,
}

#[repr(C, packed)]
#[derive(Clone, Copy)]
pub struct maplinedef_t {
    pub v1: i16,
    pub v2: i16,
    pub flags: i16,
    pub special: i16,
    pub tag: i16,
    pub sidenum: [i16; 2],
}

pub const ML_BLOCKING: i32 = 1;
pub const ML_BLOCKMONSTERS: i32 = 2;
pub const ML_TWOSIDED: i32 = 4;
pub const ML_DONTPEGTOP: i32 = 8;
pub const ML_DONTPEGBOTTOM: i32 = 16;
pub const ML_SECRET: i32 = 32;
pub const ML_SOUNDBLOCK: i32 = 64;
pub const ML_DONTDRAW: i32 = 128;
pub const ML_MAPPED: i32 = 256;

#[repr(C, packed)]
#[derive(Clone, Copy)]
pub struct mapsector_t {
    pub floorheight: i16,
    pub ceilingheight: i16,
    pub floorpic: [u8; 8],
    pub ceilingpic: [u8; 8],
    pub lightlevel: i16,
    pub special: i16,
    pub tag: i16,
}

#[repr(C, packed)]
#[derive(Clone, Copy)]
pub struct mapsubsector_t {
    pub numsegs: i16,
    pub firstseg: i16,
}

#[repr(C, packed)]
#[derive(Clone, Copy)]
pub struct mapseg_t {
    pub v1: i16,
    pub v2: i16,
    pub angle: i16,
    pub linedef: i16,
    pub side: i16,
    pub offset: i16,
}

pub const NF_SUBSECTOR: i32 = 0x8000;

#[repr(C, packed)]
#[derive(Clone, Copy)]
pub struct mapnode_t {
    pub x: i16,
    pub y: i16,
    pub dx: i16,
    pub dy: i16,
    pub bbox: [[i16; 4]; 2],
    pub children: [u16; 2],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct mapthing_t {
    pub x: i16,
    pub y: i16,
    pub angle: i16,
    pub type_: i16,
    pub options: i16,
}

// ---------------------------------------------------------------- d_think.h
/// `actionf_t`: the C union of function-pointer types, made explicit.
/// `Removed` stands for the C sentinel `(actionf_v)-1`.
#[repr(C, u32)]
#[derive(Clone, Copy)]
pub enum actionf_t {
    Null,
    Removed,
    Mobj(unsafe fn(*mut mobj_t)),
    Psp(unsafe fn(*mut player_t, *mut pspdef_t)),
    Think(unsafe fn(*mut thinker_t)),
}

impl actionf_t {
    /// Identity comparison against a thinker function (C compares the
    /// function pointers, e.g. `th->function.acp1 == P_MobjThinker`).
    #[inline]
    pub fn is(&self, f: *const ()) -> bool {
        match *self {
            actionf_t::Think(g) => g as *const () == f,
            _ => false,
        }
    }
    #[inline]
    pub fn is_null(&self) -> bool {
        matches!(self, actionf_t::Null)
    }
}

/// Make a thinker function from any `unsafe fn(*mut T)` whose `T` starts
/// with a `thinker_t` (C casts these to `actionf_p1`).
#[macro_export]
macro_rules! think {
    ($f:expr) => {
        $crate::defs::actionf_t::Think(unsafe {
            core::mem::transmute::<*const (), unsafe fn(*mut $crate::defs::thinker_t)>($f as *const ())
        })
    };
}

pub type think_t = actionf_t;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct thinker_t {
    pub prev: *mut thinker_t,
    pub next: *mut thinker_t,
    pub function: think_t,
}

// ---------------------------------------------------------------- d_event.h
pub type evtype_t = i32;
pub const ev_keydown: i32 = 0;
pub const ev_keyup: i32 = 1;
pub const ev_mouse: i32 = 2;
pub const ev_joystick: i32 = 3;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct event_t {
    pub type_: evtype_t,
    pub data1: i32,
    pub data2: i32,
    pub data3: i32,
}

pub type gameaction_t = i32;
pub const ga_nothing: i32 = 0;
pub const ga_loadlevel: i32 = 1;
pub const ga_newgame: i32 = 2;
pub const ga_loadgame: i32 = 3;
pub const ga_savegame: i32 = 4;
pub const ga_playdemo: i32 = 5;
pub const ga_completed: i32 = 6;
pub const ga_victory: i32 = 7;
pub const ga_worlddone: i32 = 8;
pub const ga_screenshot: i32 = 9;

pub const BT_ATTACK: i32 = 1;
pub const BT_USE: i32 = 2;
pub const BT_SPECIAL: i32 = 128;
pub const BT_SPECIALMASK: i32 = 3;
pub const BT_CHANGE: i32 = 4;
pub const BT_WEAPONMASK: i32 = 8 + 16 + 32;
pub const BT_WEAPONSHIFT: i32 = 3;
pub const BTS_PAUSE: i32 = 1;
pub const BTS_SAVEGAME: i32 = 2;
pub const BTS_SAVEMASK: i32 = 4 + 8 + 16;
pub const BTS_SAVESHIFT: i32 = 2;

pub const MAXEVENTS: usize = 64;

// --------------------------------------------------------------- d_ticcmd.h
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ticcmd_t {
    pub forwardmove: i8,
    pub sidemove: i8,
    pub angleturn: i16,
    pub consistancy: i16,
    pub chatchar: u8,
    pub buttons: u8,
}

// ---------------------------------------------------------------- d_items.h
#[derive(Clone, Copy)]
pub struct weaponinfo_t {
    pub ammo: ammotype_t,
    pub upstate: i32,
    pub downstate: i32,
    pub readystate: i32,
    pub atkstate: i32,
    pub flashstate: i32,
}

// ------------------------------------------------------------------- info.h
pub type spritenum_t = i32;
pub type statenum_t = i32;
pub type mobjtype_t = i32;

#[derive(Clone, Copy)]
pub struct state_t {
    pub sprite: spritenum_t,
    pub frame: i32,
    pub tics: i32,
    pub action: actionf_t,
    pub nextstate: statenum_t,
    pub misc1: i32,
    pub misc2: i32,
}

#[derive(Clone, Copy)]
pub struct mobjinfo_t {
    pub doomednum: i32,
    pub spawnstate: i32,
    pub spawnhealth: i32,
    pub seestate: i32,
    pub seesound: i32,
    pub reactiontime: i32,
    pub attacksound: i32,
    pub painstate: i32,
    pub painchance: i32,
    pub painsound: i32,
    pub meleestate: i32,
    pub missilestate: i32,
    pub deathstate: i32,
    pub xdeathstate: i32,
    pub deathsound: i32,
    pub speed: i32,
    pub radius: i32,
    pub height: i32,
    pub mass: i32,
    pub damage: i32,
    pub activesound: i32,
    pub flags: i32,
    pub raisestate: i32,
}

// ----------------------------------------------------------------- sounds.h
#[derive(Clone, Copy)]
pub struct sfxinfo_t {
    pub name: *const u8,
    pub singularity: i32,
    pub priority: i32,
    pub link: *mut sfxinfo_t,
    pub pitch: i32,
    pub volume: i32,
    pub data: *mut c_void,
    pub usefulness: i32,
    pub lumpnum: i32,
}

#[derive(Clone, Copy)]
pub struct musicinfo_t {
    pub name: *const u8,
    pub lumpnum: i32,
    pub data: *mut c_void,
    pub handle: i32,
}

// ----------------------------------------------------------------- p_pspr.h
pub const FF_FULLBRIGHT: i32 = 0x8000;
pub const FF_FRAMEMASK: i32 = 0x7fff;

pub const ps_weapon: usize = 0;
pub const ps_flash: usize = 1;
pub const NUMPSPRITES: usize = 2;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pspdef_t {
    pub state: *mut state_t,
    pub tics: i32,
    pub sx: fixed_t,
    pub sy: fixed_t,
}

// ----------------------------------------------------------------- p_mobj.h
pub const MF_SPECIAL: i32 = 1;
pub const MF_SOLID: i32 = 2;
pub const MF_SHOOTABLE: i32 = 4;
pub const MF_NOSECTOR: i32 = 8;
pub const MF_NOBLOCKMAP: i32 = 16;
pub const MF_AMBUSH: i32 = 32;
pub const MF_JUSTHIT: i32 = 64;
pub const MF_JUSTATTACKED: i32 = 128;
pub const MF_SPAWNCEILING: i32 = 256;
pub const MF_NOGRAVITY: i32 = 512;
pub const MF_DROPOFF: i32 = 0x400;
pub const MF_PICKUP: i32 = 0x800;
pub const MF_NOCLIP: i32 = 0x1000;
pub const MF_SLIDE: i32 = 0x2000;
pub const MF_FLOAT: i32 = 0x4000;
pub const MF_TELEPORT: i32 = 0x8000;
pub const MF_MISSILE: i32 = 0x10000;
pub const MF_DROPPED: i32 = 0x20000;
pub const MF_SHADOW: i32 = 0x40000;
pub const MF_NOBLOOD: i32 = 0x80000;
pub const MF_CORPSE: i32 = 0x100000;
pub const MF_INFLOAT: i32 = 0x200000;
pub const MF_COUNTKILL: i32 = 0x400000;
pub const MF_COUNTITEM: i32 = 0x800000;
pub const MF_SKULLFLY: i32 = 0x1000000;
pub const MF_NOTDMATCH: i32 = 0x2000000;
pub const MF_TRANSLATION: i32 = 0xc000000;
pub const MF_TRANSSHIFT: i32 = 26;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct mobj_t {
    pub thinker: thinker_t,
    pub x: fixed_t,
    pub y: fixed_t,
    pub z: fixed_t,
    pub snext: *mut mobj_t,
    pub sprev: *mut mobj_t,
    pub angle: angle_t,
    pub sprite: spritenum_t,
    pub frame: i32,
    pub bnext: *mut mobj_t,
    pub bprev: *mut mobj_t,
    pub subsector: *mut subsector_t,
    pub floorz: fixed_t,
    pub ceilingz: fixed_t,
    pub radius: fixed_t,
    pub height: fixed_t,
    pub momx: fixed_t,
    pub momy: fixed_t,
    pub momz: fixed_t,
    pub validcount: i32,
    pub type_: mobjtype_t,
    pub info: *mut mobjinfo_t,
    pub tics: i32,
    pub state: *mut state_t,
    pub flags: i32,
    pub health: i32,
    pub movedir: i32,
    pub movecount: i32,
    pub target: *mut mobj_t,
    pub reactiontime: i32,
    pub threshold: i32,
    pub player: *mut player_t,
    pub lastlook: i32,
    pub spawnpoint: mapthing_t,
    pub tracer: *mut mobj_t,
}

// --------------------------------------------------------------- d_player.h
pub type playerstate_t = i32;
pub const PST_LIVE: i32 = 0;
pub const PST_DEAD: i32 = 1;
pub const PST_REBORN: i32 = 2;

pub const CF_NOCLIP: i32 = 1;
pub const CF_GODMODE: i32 = 2;
pub const CF_NOMOMENTUM: i32 = 4;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct player_t {
    pub mo: *mut mobj_t,
    pub playerstate: playerstate_t,
    pub cmd: ticcmd_t,
    pub viewz: fixed_t,
    pub viewheight: fixed_t,
    pub deltaviewheight: fixed_t,
    pub bob: fixed_t,
    pub health: i32,
    pub armorpoints: i32,
    pub armortype: i32,
    pub powers: [i32; NUMPOWERS],
    pub cards: [boolean; NUMCARDS],
    pub backpack: boolean,
    pub frags: [i32; MAXPLAYERS],
    pub readyweapon: weapontype_t,
    pub pendingweapon: weapontype_t,
    pub weaponowned: [boolean; NUMWEAPONS],
    pub ammo: [i32; NUMAMMO],
    pub maxammo: [i32; NUMAMMO],
    pub attackdown: i32,
    pub usedown: i32,
    pub cheats: i32,
    pub refire: i32,
    pub killcount: i32,
    pub itemcount: i32,
    pub secretcount: i32,
    pub message: *const u8,
    pub damagecount: i32,
    pub bonuscount: i32,
    pub attacker: *mut mobj_t,
    pub extralight: i32,
    pub fixedcolormap: i32,
    pub colormap: i32,
    pub psprites: [pspdef_t; NUMPSPRITES],
    pub didsecret: boolean,
}

#[derive(Clone, Copy)]
pub struct wbplayerstruct_t {
    pub in_: boolean,
    pub skills: i32,
    pub sitems: i32,
    pub ssecret: i32,
    pub stime: i32,
    pub frags: [i32; 4],
    pub score: i32,
}

#[derive(Clone, Copy)]
pub struct wbstartstruct_t {
    pub epsd: i32,
    pub didsecret: boolean,
    pub last: i32,
    pub next: i32,
    pub maxkills: i32,
    pub maxitems: i32,
    pub maxsecret: i32,
    pub maxfrags: i32,
    pub partime: i32,
    pub pnum: i32,
    pub plyr: [wbplayerstruct_t; MAXPLAYERS],
}

// ------------------------------------------------------------------ d_net.h
pub const DOOMCOM_ID: i32 = 0x12345678;
pub const MAXNETNODES: usize = 8;
pub const BACKUPTICS: usize = 12;
pub const CMD_SEND: i16 = 1;
pub const CMD_GET: i16 = 2;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct doomdata_t {
    pub checksum: u32,
    pub retransmitfrom: u8,
    pub starttic: u8,
    pub player: u8,
    pub numtics: u8,
    pub cmds: [ticcmd_t; BACKUPTICS],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct doomcom_t {
    pub id: i32,
    pub intnum: i16,
    pub command: i16,
    pub remotenode: i16,
    pub datalength: i16,
    pub numnodes: i16,
    pub ticdup: i16,
    pub extratics: i16,
    pub deathmatch: i16,
    pub savegame: i16,
    pub episode: i16,
    pub map: i16,
    pub skill: i16,
    pub consoleplayer: i16,
    pub numplayers: i16,
    pub angleoffset: i16,
    pub drone: i16,
    pub data: doomdata_t,
}

// ------------------------------------------------------------------ r_defs.h
pub const SIL_NONE: i32 = 0;
pub const SIL_BOTTOM: i32 = 1;
pub const SIL_TOP: i32 = 2;
pub const SIL_BOTH: i32 = 3;
pub const MAXDRAWSEGS: usize = 256;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct vertex_t {
    pub x: fixed_t,
    pub y: fixed_t,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct degenmobj_t {
    pub thinker: thinker_t,
    pub x: fixed_t,
    pub y: fixed_t,
    pub z: fixed_t,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct sector_t {
    pub floorheight: fixed_t,
    pub ceilingheight: fixed_t,
    pub floorpic: i16,
    pub ceilingpic: i16,
    pub lightlevel: i16,
    pub special: i16,
    pub tag: i16,
    pub soundtraversed: i32,
    pub soundtarget: *mut mobj_t,
    pub blockbox: [i32; 4],
    pub soundorg: degenmobj_t,
    pub validcount: i32,
    pub thinglist: *mut mobj_t,
    pub specialdata: *mut c_void,
    pub linecount: i32,
    pub lines: *mut *mut line_t,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct side_t {
    pub textureoffset: fixed_t,
    pub rowoffset: fixed_t,
    pub toptexture: i16,
    pub bottomtexture: i16,
    pub midtexture: i16,
    pub sector: *mut sector_t,
}

pub type slopetype_t = i32;
pub const ST_HORIZONTAL: i32 = 0;
pub const ST_VERTICAL: i32 = 1;
pub const ST_POSITIVE: i32 = 2;
pub const ST_NEGATIVE: i32 = 3;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct line_t {
    pub v1: *mut vertex_t,
    pub v2: *mut vertex_t,
    pub dx: fixed_t,
    pub dy: fixed_t,
    pub flags: i16,
    pub special: i16,
    pub tag: i16,
    pub sidenum: [i16; 2],
    pub bbox: [fixed_t; 4],
    pub slopetype: slopetype_t,
    pub frontsector: *mut sector_t,
    pub backsector: *mut sector_t,
    pub validcount: i32,
    pub specialdata: *mut c_void,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct subsector_t {
    pub sector: *mut sector_t,
    pub numlines: i16,
    pub firstline: i16,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct seg_t {
    pub v1: *mut vertex_t,
    pub v2: *mut vertex_t,
    pub offset: fixed_t,
    pub angle: angle_t,
    pub sidedef: *mut side_t,
    pub linedef: *mut line_t,
    pub frontsector: *mut sector_t,
    pub backsector: *mut sector_t,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct node_t {
    pub x: fixed_t,
    pub y: fixed_t,
    pub dx: fixed_t,
    pub dy: fixed_t,
    pub bbox: [[fixed_t; 4]; 2],
    pub children: [u16; 2],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct post_t {
    pub topdelta: u8,
    pub length: u8,
}
pub type column_t = post_t;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct drawseg_t {
    pub curline: *mut seg_t,
    pub x1: i32,
    pub x2: i32,
    pub scale1: fixed_t,
    pub scale2: fixed_t,
    pub scalestep: fixed_t,
    pub silhouette: i32,
    pub bsilheight: fixed_t,
    pub tsilheight: fixed_t,
    pub sprtopclip: *mut i16,
    pub sprbottomclip: *mut i16,
    pub maskedtexturecol: *mut i16,
}

/// On-disk patch header. Packed: lumps are read in place from the cache.
#[repr(C, packed)]
#[derive(Clone, Copy)]
pub struct patch_t {
    pub width: i16,
    pub height: i16,
    pub leftoffset: i16,
    pub topoffset: i16,
    pub columnofs: [i32; 8],
}

impl patch_t {
    #[inline]
    pub unsafe fn colofs(p: *const patch_t, col: i32) -> i32 {
        let base = (p as *const u8).add(8) as *const i32;
        base.add(col as usize).read_unaligned()
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct vissprite_t {
    pub prev: *mut vissprite_t,
    pub next: *mut vissprite_t,
    pub x1: i32,
    pub x2: i32,
    pub gx: fixed_t,
    pub gy: fixed_t,
    pub gz: fixed_t,
    pub gzt: fixed_t,
    pub startfrac: fixed_t,
    pub scale: fixed_t,
    pub xiscale: fixed_t,
    pub texturemid: fixed_t,
    pub patch: i32,
    pub colormap: *mut lighttable_t,
    pub mobjflags: i32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct spriteframe_t {
    /// C `boolean`, but R_InitSpriteDefs uses -1 as "unset".
    pub rotate: i32,
    pub lump: [i16; 8],
    pub flip: [u8; 8],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct spritedef_t {
    pub numframes: i32,
    pub spriteframes: *mut spriteframe_t,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct visplane_t {
    pub height: fixed_t,
    pub picnum: i32,
    pub lightlevel: i32,
    pub minx: i32,
    pub maxx: i32,
    pub pad1: u8,
    pub top: [u8; SCREENWIDTH as usize],
    pub pad2: u8,
    pub pad3: u8,
    pub bottom: [u8; SCREENWIDTH as usize],
    pub pad4: u8,
}

impl visplane_t {
    /// `pl->top[x]` allowing the C trick of indexing [-1] and [SCREENWIDTH]
    /// into the pad bytes.
    #[inline]
    pub unsafe fn top_at(pl: *mut visplane_t, x: i32) -> *mut u8 {
        (core::ptr::addr_of_mut!((*pl).top) as *mut u8).offset(x as isize)
    }
    #[inline]
    pub unsafe fn bottom_at(pl: *mut visplane_t, x: i32) -> *mut u8 {
        (core::ptr::addr_of_mut!((*pl).bottom) as *mut u8).offset(x as isize)
    }
}

// ----------------------------------------------------------------- p_local.h
pub const FLOATSPEED: i32 = FRACUNIT * 4;
pub const MAXHEALTH: i32 = 100;
pub const VIEWHEIGHT: i32 = 41 * FRACUNIT;
pub const MAPBLOCKUNITS: i32 = 128;
pub const MAPBLOCKSIZE: i32 = MAPBLOCKUNITS * FRACUNIT;
pub const MAPBLOCKSHIFT: i32 = FRACBITS + 7;
pub const MAPBMASK: i32 = MAPBLOCKSIZE - 1;
pub const MAPBTOFRAC: i32 = MAPBLOCKSHIFT - FRACBITS;
pub const PLAYERRADIUS: i32 = 16 * FRACUNIT;
pub const MAXRADIUS: i32 = 32 * FRACUNIT;
pub const GRAVITY: i32 = FRACUNIT;
pub const MAXMOVE: i32 = 30 * FRACUNIT;
pub const USERANGE: i32 = 64 * FRACUNIT;
pub const MELEERANGE: i32 = 64 * FRACUNIT;
pub const MISSILERANGE: i32 = 32 * 64 * FRACUNIT;
pub const BASETHRESHOLD: i32 = 100;
pub const ONFLOORZ: i32 = MININT;
pub const ONCEILINGZ: i32 = MAXINT;
pub const ITEMQUESIZE: usize = 128;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct divline_t {
    pub x: fixed_t,
    pub y: fixed_t,
    pub dx: fixed_t,
    pub dy: fixed_t,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub union intercept_d {
    pub thing: *mut mobj_t,
    pub line: *mut line_t,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct intercept_t {
    pub frac: fixed_t,
    pub isaline: boolean,
    pub d: intercept_d,
}

pub const MAXINTERCEPTS: usize = 128;
pub type traverser_t = unsafe fn(*mut intercept_t) -> boolean;
pub const PT_ADDLINES: i32 = 1;
pub const PT_ADDTHINGS: i32 = 2;
pub const PT_EARLYOUT: i32 = 4;

// ------------------------------------------------------------------ p_spec.h
pub const MO_TELEPORTMAN: i32 = 14;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct fireflicker_t {
    pub thinker: thinker_t,
    pub sector: *mut sector_t,
    pub count: i32,
    pub maxlight: i32,
    pub minlight: i32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct lightflash_t {
    pub thinker: thinker_t,
    pub sector: *mut sector_t,
    pub count: i32,
    pub maxlight: i32,
    pub minlight: i32,
    pub maxtime: i32,
    pub mintime: i32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct strobe_t {
    pub thinker: thinker_t,
    pub sector: *mut sector_t,
    pub count: i32,
    pub minlight: i32,
    pub maxlight: i32,
    pub darktime: i32,
    pub brighttime: i32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct glow_t {
    pub thinker: thinker_t,
    pub sector: *mut sector_t,
    pub minlight: i32,
    pub maxlight: i32,
    pub direction: i32,
}

pub const GLOWSPEED: i32 = 8;
pub const STROBEBRIGHT: i32 = 5;
pub const FASTDARK: i32 = 15;
pub const SLOWDARK: i32 = 35;

#[derive(Clone, Copy)]
pub struct switchlist_t {
    pub name1: &'static [u8],
    pub name2: &'static [u8],
    pub episode: i16,
}

pub type bwhere_e = i32;
pub const top: i32 = 0;
pub const middle: i32 = 1;
pub const bottom: i32 = 2;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct button_t {
    pub line: *mut line_t,
    pub where_: bwhere_e,
    pub btexture: i32,
    pub btimer: i32,
    pub soundorg: *mut mobj_t,
}

pub const MAXSWITCHES: usize = 50;
pub const MAXBUTTONS: usize = 16;
pub const BUTTONTIME: i32 = 35;

pub type plat_e = i32;
pub const up: i32 = 0;
pub const down: i32 = 1;
pub const waiting: i32 = 2;
pub const in_stasis: i32 = 3;

pub type plattype_e = i32;
pub const perpetualRaise: i32 = 0;
pub const downWaitUpStay: i32 = 1;
pub const raiseAndChange: i32 = 2;
pub const raiseToNearestAndChange: i32 = 3;
pub const blazeDWUS: i32 = 4;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct plat_t {
    pub thinker: thinker_t,
    pub sector: *mut sector_t,
    pub speed: fixed_t,
    pub low: fixed_t,
    pub high: fixed_t,
    pub wait: i32,
    pub count: i32,
    pub status: plat_e,
    pub oldstatus: plat_e,
    pub crush: boolean,
    pub tag: i32,
    pub type_: plattype_e,
}

pub const PLATWAIT: i32 = 3;
pub const PLATSPEED: i32 = FRACUNIT;
pub const MAXPLATS: usize = 30;

pub type vldoor_e = i32;
pub const normal: i32 = 0;
pub const close30ThenOpen: i32 = 1;
pub const close: i32 = 2;
pub const open: i32 = 3;
pub const raiseIn5Mins: i32 = 4;
pub const blazeRaise: i32 = 5;
pub const blazeOpen: i32 = 6;
pub const blazeClose: i32 = 7;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct vldoor_t {
    pub thinker: thinker_t,
    pub type_: vldoor_e,
    pub sector: *mut sector_t,
    pub topheight: fixed_t,
    pub speed: fixed_t,
    pub direction: i32,
    pub topwait: i32,
    pub topcountdown: i32,
}

pub const VDOORSPEED: i32 = FRACUNIT * 2;
pub const VDOORWAIT: i32 = 150;

pub type ceiling_e = i32;
pub const lowerToFloor: i32 = 0;
pub const raiseToHighest: i32 = 1;
pub const lowerAndCrush: i32 = 2;
pub const crushAndRaise: i32 = 3;
pub const fastCrushAndRaise: i32 = 4;
pub const silentCrushAndRaise: i32 = 5;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ceiling_t {
    pub thinker: thinker_t,
    pub type_: ceiling_e,
    pub sector: *mut sector_t,
    pub bottomheight: fixed_t,
    pub topheight: fixed_t,
    pub speed: fixed_t,
    pub crush: boolean,
    pub direction: i32,
    pub tag: i32,
    pub olddirection: i32,
}

pub const CEILSPEED: i32 = FRACUNIT;
pub const CEILWAIT: i32 = 150;
pub const MAXCEILINGS: usize = 30;

pub type floor_e = i32;
pub const lowerFloor: i32 = 0;
pub const lowerFloorToLowest: i32 = 1;
pub const turboLower: i32 = 2;
pub const raiseFloor: i32 = 3;
pub const raiseFloorToNearest: i32 = 4;
pub const raiseToTexture: i32 = 5;
pub const lowerAndChange: i32 = 6;
pub const raiseFloor24: i32 = 7;
pub const raiseFloor24AndChange: i32 = 8;
pub const raiseFloorCrush: i32 = 9;
pub const raiseFloorTurbo: i32 = 10;
pub const donutRaise: i32 = 11;
pub const raiseFloor512: i32 = 12;

pub type stair_e = i32;
pub const build8: i32 = 0;
pub const turbo16: i32 = 1;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct floormove_t {
    pub thinker: thinker_t,
    pub type_: floor_e,
    pub crush: boolean,
    pub sector: *mut sector_t,
    pub direction: i32,
    pub newspecial: i32,
    pub texture: i16,
    pub floordestheight: fixed_t,
    pub speed: fixed_t,
}

pub const FLOORSPEED: i32 = FRACUNIT;

pub type result_e = i32;
pub const ok: i32 = 0;
pub const crushed: i32 = 1;
pub const pastdest: i32 = 2;

// ------------------------------------------------------------------ r_main.h
pub const LIGHTLEVELS: usize = 16;
pub const LIGHTSEGSHIFT: i32 = 4;
pub const MAXLIGHTSCALE: usize = 48;
pub const LIGHTSCALESHIFT: i32 = 12;
pub const MAXLIGHTZ: usize = 128;
pub const LIGHTZSHIFT: i32 = 20;
pub const NUMCOLORMAPS: i32 = 32;

pub const MAXVISSPRITES: usize = 128;
pub const SKYFLATNAME: *const u8 = c!("F_SKY1");
pub const ANGLETOSKYSHIFT: i32 = 22;

// ------------------------------------------------------------------ z_zone.h
pub const PU_STATIC: i32 = 1;
pub const PU_SOUND: i32 = 2;
pub const PU_MUSIC: i32 = 3;
pub const PU_DAVE: i32 = 4;
pub const PU_LEVEL: i32 = 50;
pub const PU_LEVSPEC: i32 = 51;
pub const PU_PURGELEVEL: i32 = 100;
pub const PU_CACHE: i32 = 101;

// ------------------------------------------------------------------- w_wad.h
#[repr(C, packed)]
#[derive(Clone, Copy)]
pub struct wadinfo_t {
    pub identification: [u8; 4],
    pub numlumps: i32,
    pub infotableofs: i32,
}

#[repr(C, packed)]
#[derive(Clone, Copy)]
pub struct filelump_t {
    pub filepos: i32,
    pub size: i32,
    pub name: [u8; 8],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct lumpinfo_t {
    pub name: [u8; 8],
    pub handle: i32,
    pub position: i32,
    pub size: i32,
}
