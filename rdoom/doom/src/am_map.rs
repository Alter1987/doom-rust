//! am_map.c: the automap code.

use crate::*;
use core::ptr::null_mut;

/// Used by ST StatusBar stuff.
pub const AM_MSGHEADER: i32 = ((b'a' as i32) << 24) + ((b'm' as i32) << 16);
pub const AM_MSGENTERED: i32 = AM_MSGHEADER | ((b'e' as i32) << 8);
pub const AM_MSGEXITED: i32 = AM_MSGHEADER | ((b'x' as i32) << 8);

// For use if I do walls with outsides/insides
const REDS: i32 = 256 - 5 * 16;
const REDRANGE: i32 = 16;
const BLUES: i32 = 256 - 4 * 16 + 8;
const BLUERANGE: i32 = 8;
const GREENS: i32 = 7 * 16;
const GREENRANGE: i32 = 16;
const GRAYS: i32 = 6 * 16;
const GRAYSRANGE: i32 = 16;
const BROWNS: i32 = 4 * 16;
const BROWNRANGE: i32 = 16;
const YELLOWS: i32 = 256 - 32 + 7;
const YELLOWRANGE: i32 = 1;
const BLACK: i32 = 0;
const WHITE: i32 = 256 - 47;

// Automap colors
const BACKGROUND: i32 = BLACK;
const YOURCOLORS: i32 = WHITE;
const YOURRANGE: i32 = 0;
const WALLCOLORS: i32 = REDS;
const WALLRANGE: i32 = REDRANGE;
const TSWALLCOLORS: i32 = GRAYS;
const TSWALLRANGE: i32 = GRAYSRANGE;
const FDWALLCOLORS: i32 = BROWNS;
const FDWALLRANGE: i32 = BROWNRANGE;
const CDWALLCOLORS: i32 = YELLOWS;
const CDWALLRANGE: i32 = YELLOWRANGE;
const THINGCOLORS: i32 = GREENS;
const THINGRANGE: i32 = GREENRANGE;
const SECRETWALLCOLORS: i32 = WALLCOLORS;
const SECRETWALLRANGE: i32 = WALLRANGE;
const GRIDCOLORS: i32 = GRAYS + GRAYSRANGE / 2;
const GRIDRANGE: i32 = 0;
const XHAIRCOLORS: i32 = GRAYS;

// drawing stuff
const FB: i32 = 0;

const AM_PANDOWNKEY: i32 = KEY_DOWNARROW;
const AM_PANUPKEY: i32 = KEY_UPARROW;
const AM_PANRIGHTKEY: i32 = KEY_RIGHTARROW;
const AM_PANLEFTKEY: i32 = KEY_LEFTARROW;
const AM_ZOOMINKEY: i32 = b'=' as i32;
const AM_ZOOMOUTKEY: i32 = b'-' as i32;
const AM_STARTKEY: i32 = KEY_TAB;
const AM_ENDKEY: i32 = KEY_TAB;
const AM_GOBIGKEY: i32 = b'0' as i32;
const AM_FOLLOWKEY: i32 = b'f' as i32;
const AM_GRIDKEY: i32 = b'g' as i32;
const AM_MARKKEY: i32 = b'm' as i32;
const AM_CLEARMARKKEY: i32 = b'c' as i32;

const AM_NUMMARKPOINTS: usize = 10;

/// scale on entry
const INITSCALEMTOF: i32 = (0.2 * FRACUNIT as f64) as i32;
/// how much the automap moves window per tic in frame-buffer coordinates;
/// moves 140 pixels in 1 second
const F_PANINC: i32 = 4;
/// how much zoom-in per tic; goes to 2x in 1 second
const M_ZOOMIN: i32 = (1.02 * FRACUNIT as f64) as i32;
/// how much zoom-out per tic; pulls out to 0.5x in 1 second
const M_ZOOMOUT: i32 = (FRACUNIT as f64 / 1.02) as i32;

/// translates between frame-buffer and map distances
#[inline]
unsafe fn FTOM(x: i32) -> fixed_t {
    FixedMul(x << 16, scale_ftom)
}
#[inline]
unsafe fn MTOF(x: fixed_t) -> i32 {
    FixedMul(x, scale_mtof) >> 16
}
/// translates between frame-buffer and map coordinates
#[inline]
unsafe fn CXMTOF(x: fixed_t) -> i32 {
    f_x + MTOF(x - m_x)
}
#[inline]
unsafe fn CYMTOF(y: fixed_t) -> i32 {
    f_y + (f_h - MTOF(y - m_y))
}

/// the following is crap
const LINE_NEVERSEE: i32 = ML_DONTDRAW;

#[derive(Clone, Copy)]
pub struct fpoint_t {
    pub x: i32,
    pub y: i32,
}

#[derive(Clone, Copy)]
pub struct fline_t {
    pub a: fpoint_t,
    pub b: fpoint_t,
}

#[derive(Clone, Copy)]
pub struct mpoint_t {
    pub x: fixed_t,
    pub y: fixed_t,
}

#[derive(Clone, Copy)]
pub struct mline_t {
    pub a: mpoint_t,
    pub b: mpoint_t,
}

#[derive(Clone, Copy)]
pub struct islope_t {
    pub slp: fixed_t,
    pub islp: fixed_t,
}

const fn ml(ax: i32, ay: i32, bx: i32, by: i32) -> mline_t {
    mline_t { a: mpoint_t { x: ax, y: ay }, b: mpoint_t { x: bx, y: by } }
}

// The vector graphics for the automap. A line drawing of the player
// pointing right, starting from the middle.
const R: i32 = (8 * PLAYERRADIUS) / 7;
static player_arrow: [mline_t; 7] = [
    ml(-R + R / 8, 0, R, 0), // -----
    ml(R, 0, R - R / 2, R / 4), // ----->
    ml(R, 0, R - R / 2, -R / 4),
    ml(-R + R / 8, 0, -R - R / 8, R / 4), // >---->
    ml(-R + R / 8, 0, -R - R / 8, -R / 4),
    ml(-R + 3 * R / 8, 0, -R + R / 8, R / 4), // >>--->
    ml(-R + 3 * R / 8, 0, -R + R / 8, -R / 4),
];

static cheat_player_arrow: [mline_t; 16] = [
    ml(-R + R / 8, 0, R, 0), // -----
    ml(R, 0, R - R / 2, R / 6), // ----->
    ml(R, 0, R - R / 2, -R / 6),
    ml(-R + R / 8, 0, -R - R / 8, R / 6), // >----->
    ml(-R + R / 8, 0, -R - R / 8, -R / 6),
    ml(-R + 3 * R / 8, 0, -R + R / 8, R / 6), // >>----->
    ml(-R + 3 * R / 8, 0, -R + R / 8, -R / 6),
    ml(-R / 2, 0, -R / 2, -R / 6), // >>-d--->
    ml(-R / 2, -R / 6, -R / 2 + R / 6, -R / 6),
    ml(-R / 2 + R / 6, -R / 6, -R / 2 + R / 6, R / 4),
    ml(-R / 6, 0, -R / 6, -R / 6), // >>-dd-->
    ml(-R / 6, -R / 6, 0, -R / 6),
    ml(0, -R / 6, 0, R / 4),
    ml(R / 6, R / 4, R / 6, -R / 7), // >>-ddt->
    ml(R / 6, -R / 7, R / 6 + R / 32, -R / 7 - R / 32),
    ml(R / 6 + R / 32, -R / 7 - R / 32, R / 6 + R / 10, -R / 7),
];

const RF: f64 = FRACUNIT as f64;
const fn fx(v: f64) -> i32 {
    (v * RF) as i32
}

static triangle_guy: [mline_t; 3] = [
    ml(fx(-0.867), fx(-0.5), fx(0.867), fx(-0.5)),
    ml(fx(0.867), fx(-0.5), 0, FRACUNIT),
    ml(0, FRACUNIT, fx(-0.867), fx(-0.5)),
];

static thintriangle_guy: [mline_t; 3] = [
    ml(fx(-0.5), fx(-0.7), FRACUNIT, 0),
    ml(FRACUNIT, 0, fx(-0.5), fx(0.7)),
    ml(fx(-0.5), fx(0.7), fx(-0.5), fx(-0.7)),
];

static mut cheating: i32 = 0;
static mut grid: i32 = 0;

/// kluge until AM_LevelInit() is called
static mut leveljuststarted: i32 = 1;

pub static mut automapactive: boolean = false;

// location of window on screen
static mut f_x: i32 = 0;
static mut f_y: i32 = 0;

// size of window on screen
static mut f_w: i32 = 0;
static mut f_h: i32 = 0;

/// used for funky strobing effect
static mut lightlev: i32 = 0;
/// pseudo-frame buffer
static mut fb: *mut u8 = null_mut();
static mut amclock: i32 = 0;

/// how far the window pans each tic (map coords)
static mut m_paninc: mpoint_t = mpoint_t { x: 0, y: 0 };
/// how far the window zooms in each tic (map coords)
static mut mtof_zoommul: fixed_t = 0;
/// how far the window zooms in each tic (fb coords)
static mut ftom_zoommul: fixed_t = 0;

/// LL x,y where the window is on the map (map coords)
static mut m_x: fixed_t = 0;
static mut m_y: fixed_t = 0;
/// UR x,y where the window is on the map (map coords)
static mut m_x2: fixed_t = 0;
static mut m_y2: fixed_t = 0;

/// width/height of window on map (map coords)
static mut m_w: fixed_t = 0;
static mut m_h: fixed_t = 0;

/// based on level size
static mut min_x: fixed_t = 0;
static mut min_y: fixed_t = 0;
static mut max_x: fixed_t = 0;
static mut max_y: fixed_t = 0;

/// max_x-min_x,
static mut max_w: fixed_t = 0;
/// max_y-min_y
static mut max_h: fixed_t = 0;

/// based on player size
static mut min_w: fixed_t = 0;
static mut min_h: fixed_t = 0;

/// used to tell when to stop zooming out
static mut min_scale_mtof: fixed_t = 0;
/// used to tell when to stop zooming in
static mut max_scale_mtof: fixed_t = 0;

/// old stuff for recovery later
static mut old_m_w: fixed_t = 0;
static mut old_m_h: fixed_t = 0;
static mut old_m_x: fixed_t = 0;
static mut old_m_y: fixed_t = 0;

/// old location used by the Follower routine
static mut f_oldloc: mpoint_t = mpoint_t { x: 0, y: 0 };

/// used by MTOF to scale from map-to-frame-buffer coords
static mut scale_mtof: fixed_t = INITSCALEMTOF;
/// used by FTOM to scale from frame-buffer-to-map coords (=1/scale_mtof)
static mut scale_ftom: fixed_t = 0;

/// the player represented by an arrow
static mut plr: *mut player_t = null_mut();

/// numbers used for marking by the automap
static mut marknums: [*mut patch_t; 10] = [null_mut(); 10];
/// where the points are
static mut markpoints: [mpoint_t; AM_NUMMARKPOINTS] = [mpoint_t { x: 0, y: 0 }; AM_NUMMARKPOINTS];
/// next point to be assigned
static mut markpointnum: i32 = 0;

/// specifies whether to follow the player around
static mut followplayer: i32 = 1;

static mut cheat_amap_seq: [u8; 5] = [0xb2, 0x26, 0x26, 0x2e, 0xff];
static mut cheat_amap: cheatseq_t = cheatseq_t { sequence: (&raw mut cheat_amap_seq) as *mut u8, p: null_mut() };

static mut stopped: boolean = true;

/// Calculates the slope and slope according to the x-axis of a line
/// segment in map coordinates (with the upright y-axis n' all) so that it
/// can be used with the brain-dead drawing stuff.
pub unsafe fn AM_getIslope(ml_: *mut mline_t, is: *mut islope_t) {
    let dy = (*ml_).a.y - (*ml_).b.y;
    let dx = (*ml_).b.x - (*ml_).a.x;
    if dy == 0 {
        (*is).islp = if dx < 0 { -MAXINT } else { MAXINT };
    } else {
        (*is).islp = FixedDiv(dx, dy);
    }
    if dx == 0 {
        (*is).slp = if dy < 0 { -MAXINT } else { MAXINT };
    } else {
        (*is).slp = FixedDiv(dy, dx);
    }
}

pub unsafe fn AM_activateNewScale() {
    m_x += m_w / 2;
    m_y += m_h / 2;
    m_w = FTOM(f_w);
    m_h = FTOM(f_h);
    m_x -= m_w / 2;
    m_y -= m_h / 2;
    m_x2 = m_x + m_w;
    m_y2 = m_y + m_h;
}

pub unsafe fn AM_saveScaleAndLoc() {
    old_m_x = m_x;
    old_m_y = m_y;
    old_m_w = m_w;
    old_m_h = m_h;
}

pub unsafe fn AM_restoreScaleAndLoc() {
    m_w = old_m_w;
    m_h = old_m_h;
    if followplayer == 0 {
        m_x = old_m_x;
        m_y = old_m_y;
    } else {
        m_x = (*(*plr).mo).x - m_w / 2;
        m_y = (*(*plr).mo).y - m_h / 2;
    }
    m_x2 = m_x + m_w;
    m_y2 = m_y + m_h;

    // Change the scaling multipliers
    scale_mtof = FixedDiv(f_w << FRACBITS, m_w);
    scale_ftom = FixedDiv(FRACUNIT, scale_mtof);
}

/// adds a marker at the current location
pub unsafe fn AM_addMark() {
    markpoints[markpointnum as usize].x = m_x + m_w / 2;
    markpoints[markpointnum as usize].y = m_y + m_h / 2;
    markpointnum = (markpointnum + 1) % AM_NUMMARKPOINTS as i32;
}

/// Determines bounding box of all vertices, sets global variables
/// controlling zoom range.
pub unsafe fn AM_findMinMaxBoundaries() {
    min_x = MAXINT;
    min_y = MAXINT;
    max_x = -MAXINT;
    max_y = -MAXINT;

    for i in 0..numvertexes as usize {
        let v = &*vertexes.add(i);
        if v.x < min_x {
            min_x = v.x;
        } else if v.x > max_x {
            max_x = v.x;
        }
        if v.y < min_y {
            min_y = v.y;
        } else if v.y > max_y {
            max_y = v.y;
        }
    }

    max_w = max_x - min_x;
    max_h = max_y - min_y;

    min_w = 2 * PLAYERRADIUS; // const? never changed?
    min_h = 2 * PLAYERRADIUS;

    let a = FixedDiv(f_w << FRACBITS, max_w);
    let b = FixedDiv(f_h << FRACBITS, max_h);

    min_scale_mtof = if a < b { a } else { b };
    max_scale_mtof = FixedDiv(f_h << FRACBITS, 2 * PLAYERRADIUS);
}

pub unsafe fn AM_changeWindowLoc() {
    if m_paninc.x != 0 || m_paninc.y != 0 {
        followplayer = 0;
        f_oldloc.x = MAXINT;
    }

    m_x += m_paninc.x;
    m_y += m_paninc.y;

    if m_x + m_w / 2 > max_x {
        m_x = max_x - m_w / 2;
    } else if m_x + m_w / 2 < min_x {
        m_x = min_x - m_w / 2;
    }

    if m_y + m_h / 2 > max_y {
        m_y = max_y - m_h / 2;
    } else if m_y + m_h / 2 < min_y {
        m_y = min_y - m_h / 2;
    }

    m_x2 = m_x + m_w;
    m_y2 = m_y + m_h;
}

static mut st_notify_entered: event_t = event_t { type_: ev_keyup, data1: AM_MSGENTERED, data2: 0, data3: 0 };

pub unsafe fn AM_initVariables() {
    automapactive = true;
    fb = screens[0];

    f_oldloc.x = MAXINT;
    amclock = 0;
    lightlev = 0;

    m_paninc.x = 0;
    m_paninc.y = 0;
    ftom_zoommul = FRACUNIT;
    mtof_zoommul = FRACUNIT;

    m_w = FTOM(f_w);
    m_h = FTOM(f_h);

    // find player to center on initially
    let mut pnum = consoleplayer as usize;
    if !playeringame[pnum] {
        pnum = 0;
        while pnum < MAXPLAYERS {
            if playeringame[pnum] {
                break;
            }
            pnum += 1;
        }
    }

    plr = &raw mut players[pnum];
    m_x = (*(*plr).mo).x - m_w / 2;
    m_y = (*(*plr).mo).y - m_h / 2;
    AM_changeWindowLoc();

    // for saving & restoring
    old_m_x = m_x;
    old_m_y = m_y;
    old_m_w = m_w;
    old_m_h = m_h;

    // inform the status bar of the change
    ST_Responder(&raw mut st_notify_entered);
}

pub unsafe fn AM_loadPics() {
    for i in 0..10 {
        let mut namebuf = [0u8; 9];
        sprintf!(namebuf.as_mut_ptr(), "AMMNUM{}", i);
        marknums[i] = W_CacheLumpName(namebuf.as_ptr(), PU_STATIC) as *mut patch_t;
    }
}

pub unsafe fn AM_unloadPics() {
    for i in 0..10 {
        Z_ChangeTag(marknums[i], PU_CACHE);
    }
}

pub unsafe fn AM_clearMarks() {
    for i in 0..AM_NUMMARKPOINTS {
        markpoints[i].x = -1; // means empty
    }
    markpointnum = 0;
}

/// should be called at the start of every level; right now, i figure it
/// out myself
pub unsafe fn AM_LevelInit() {
    leveljuststarted = 0;

    f_x = 0;
    f_y = 0;
    f_w = SCREENWIDTH; // finit_width
    f_h = SCREENHEIGHT - 32; // finit_height

    AM_clearMarks();

    AM_findMinMaxBoundaries();
    scale_mtof = FixedDiv(min_scale_mtof, (0.7 * FRACUNIT as f64) as i32);
    if scale_mtof > max_scale_mtof {
        scale_mtof = min_scale_mtof;
    }
    scale_ftom = FixedDiv(FRACUNIT, scale_mtof);
}

/// (sic) the C initialiser is `{ 0, ev_keyup, AM_MSGEXITED }`, i.e. a
/// keydown event with data1 = ev_keyup.
static mut st_notify_exited: event_t = event_t { type_: 0, data1: ev_keyup, data2: AM_MSGEXITED, data3: 0 };

pub unsafe fn AM_Stop() {
    AM_unloadPics();
    automapactive = false;
    ST_Responder(&raw mut st_notify_exited);
    stopped = true;
}

static mut lastlevel: i32 = -1;
static mut lastepisode: i32 = -1;

pub unsafe fn AM_Start() {
    if !stopped {
        AM_Stop();
    }
    stopped = false;
    if lastlevel != gamemap || lastepisode != gameepisode {
        AM_LevelInit();
        lastlevel = gamemap;
        lastepisode = gameepisode;
    }
    AM_initVariables();
    AM_loadPics();
}

/// set the window scale to the maximum size
pub unsafe fn AM_minOutWindowScale() {
    scale_mtof = min_scale_mtof;
    scale_ftom = FixedDiv(FRACUNIT, scale_mtof);
    AM_activateNewScale();
}

/// set the window scale to the minimum size
pub unsafe fn AM_maxOutWindowScale() {
    scale_mtof = max_scale_mtof;
    scale_ftom = FixedDiv(FRACUNIT, scale_mtof);
    AM_activateNewScale();
}

static mut cheatstate: i32 = 0;
static mut bigstate: i32 = 0;
static mut am_buffer: [u8; 20] = [0; 20];

/// Handle events (user inputs) in automap mode
pub unsafe fn AM_Responder(ev: *mut event_t) -> boolean {
    let mut rc = false;

    if !automapactive {
        if (*ev).type_ == ev_keydown && (*ev).data1 == AM_STARTKEY {
            AM_Start();
            viewactive = false;
            rc = true;
        }
    } else if (*ev).type_ == ev_keydown {
        rc = true;
        match (*ev).data1 {
            AM_PANRIGHTKEY => {
                // pan right
                if followplayer == 0 {
                    m_paninc.x = FTOM(F_PANINC);
                } else {
                    rc = false;
                }
            }
            AM_PANLEFTKEY => {
                // pan left
                if followplayer == 0 {
                    m_paninc.x = -FTOM(F_PANINC);
                } else {
                    rc = false;
                }
            }
            AM_PANUPKEY => {
                // pan up
                if followplayer == 0 {
                    m_paninc.y = FTOM(F_PANINC);
                } else {
                    rc = false;
                }
            }
            AM_PANDOWNKEY => {
                // pan down
                if followplayer == 0 {
                    m_paninc.y = -FTOM(F_PANINC);
                } else {
                    rc = false;
                }
            }
            AM_ZOOMOUTKEY => {
                // zoom out
                mtof_zoommul = M_ZOOMOUT;
                ftom_zoommul = M_ZOOMIN;
            }
            AM_ZOOMINKEY => {
                // zoom in
                mtof_zoommul = M_ZOOMIN;
                ftom_zoommul = M_ZOOMOUT;
            }
            AM_ENDKEY => {
                bigstate = 0;
                viewactive = true;
                AM_Stop();
            }
            AM_GOBIGKEY => {
                bigstate = (bigstate == 0) as i32;
                if bigstate != 0 {
                    AM_saveScaleAndLoc();
                    AM_minOutWindowScale();
                } else {
                    AM_restoreScaleAndLoc();
                }
            }
            AM_FOLLOWKEY => {
                followplayer = (followplayer == 0) as i32;
                f_oldloc.x = MAXINT;
                (*plr).message = if followplayer != 0 { AMSTR_FOLLOWON } else { AMSTR_FOLLOWOFF };
            }
            AM_GRIDKEY => {
                grid = (grid == 0) as i32;
                (*plr).message = if grid != 0 { AMSTR_GRIDON } else { AMSTR_GRIDOFF };
            }
            AM_MARKKEY => {
                sprintf!(am_buffer.as_mut_ptr(), "{} {}", AMSTR_MARKEDSPOT_STR, markpointnum);
                (*plr).message = am_buffer.as_ptr();
                AM_addMark();
            }
            AM_CLEARMARKKEY => {
                AM_clearMarks();
                (*plr).message = AMSTR_MARKSCLEARED;
            }
            _ => {
                cheatstate = 0;
                rc = false;
            }
        }
        if deathmatch == 0 && cht_CheckCheat(&raw mut cheat_amap, (*ev).data1 as u8) != 0 {
            rc = false;
            cheating = (cheating + 1) % 3;
        }
    } else if (*ev).type_ == ev_keyup {
        rc = false;
        match (*ev).data1 {
            AM_PANRIGHTKEY | AM_PANLEFTKEY => {
                if followplayer == 0 {
                    m_paninc.x = 0;
                }
            }
            AM_PANUPKEY | AM_PANDOWNKEY => {
                if followplayer == 0 {
                    m_paninc.y = 0;
                }
            }
            AM_ZOOMOUTKEY | AM_ZOOMINKEY => {
                mtof_zoommul = FRACUNIT;
                ftom_zoommul = FRACUNIT;
            }
            _ => {}
        }
    }
    rc
}

/// Zooming
pub unsafe fn AM_changeWindowScale() {
    // Change the scaling multipliers
    scale_mtof = FixedMul(scale_mtof, mtof_zoommul);
    scale_ftom = FixedDiv(FRACUNIT, scale_mtof);

    if scale_mtof < min_scale_mtof {
        AM_minOutWindowScale();
    } else if scale_mtof > max_scale_mtof {
        AM_maxOutWindowScale();
    } else {
        AM_activateNewScale();
    }
}

pub unsafe fn AM_doFollowPlayer() {
    let mo = (*plr).mo;
    if f_oldloc.x != (*mo).x || f_oldloc.y != (*mo).y {
        m_x = FTOM(MTOF((*mo).x)) - m_w / 2;
        m_y = FTOM(MTOF((*mo).y)) - m_h / 2;
        m_x2 = m_x + m_w;
        m_y2 = m_y + m_h;
        f_oldloc.x = (*mo).x;
        f_oldloc.y = (*mo).y;
    }
}

static mut nexttic: i32 = 0;
static litelevels: [i32; 8] = [0, 4, 7, 10, 12, 14, 15, 15];
static mut litelevelscnt: usize = 0;

pub unsafe fn AM_updateLightLev() {
    // Change light level
    if amclock > nexttic {
        lightlev = litelevels[litelevelscnt];
        litelevelscnt += 1;
        if litelevelscnt == litelevels.len() {
            litelevelscnt = 0;
        }
        nexttic = amclock + 6 - (amclock % 6);
    }
}

/// Updates on Game Tick
pub unsafe fn AM_Ticker() {
    if !automapactive {
        return;
    }

    amclock += 1;

    if followplayer != 0 {
        AM_doFollowPlayer();
    }

    // Change the zoom if necessary
    if ftom_zoommul != FRACUNIT {
        AM_changeWindowScale();
    }

    // Change x,y location
    if m_paninc.x != 0 || m_paninc.y != 0 {
        AM_changeWindowLoc();
    }
}

/// Clear automap frame buffer.
pub unsafe fn AM_clearFB(color: i32) {
    memset(fb, color as u8, (f_w * f_h) as usize);
}

/// Automap clipping of lines.
///
/// Based on Cohen-Sutherland clipping algorithm but with a slightly
/// faster reject and precalculated slopes. If the speed is needed, use a
/// hash algorithm to handle the common cases.
pub unsafe fn AM_clipMline(ml_: *mut mline_t, fl: *mut fline_t) -> boolean {
    const LEFT: i32 = 1;
    const RIGHT: i32 = 2;
    const BOTTOM: i32 = 4;
    const TOP: i32 = 8;

    let mut outcode1 = 0;
    let mut outcode2 = 0;

    let doutcode = |mx: i32, my: i32| -> i32 {
        let mut oc = 0;
        if my < 0 {
            oc |= TOP;
        } else if my >= f_h {
            oc |= BOTTOM;
        }
        if mx < 0 {
            oc |= LEFT;
        } else if mx >= f_w {
            oc |= RIGHT;
        }
        oc
    };

    // do trivial rejects and outcodes
    if (*ml_).a.y > m_y2 {
        outcode1 = TOP;
    } else if (*ml_).a.y < m_y {
        outcode1 = BOTTOM;
    }

    if (*ml_).b.y > m_y2 {
        outcode2 = TOP;
    } else if (*ml_).b.y < m_y {
        outcode2 = BOTTOM;
    }

    if outcode1 & outcode2 != 0 {
        return false; // trivially outside
    }

    if (*ml_).a.x < m_x {
        outcode1 |= LEFT;
    } else if (*ml_).a.x > m_x2 {
        outcode1 |= RIGHT;
    }

    if (*ml_).b.x < m_x {
        outcode2 |= LEFT;
    } else if (*ml_).b.x > m_x2 {
        outcode2 |= RIGHT;
    }

    if outcode1 & outcode2 != 0 {
        return false; // trivially outside
    }

    // transform to frame-buffer coordinates.
    (*fl).a.x = CXMTOF((*ml_).a.x);
    (*fl).a.y = CYMTOF((*ml_).a.y);
    (*fl).b.x = CXMTOF((*ml_).b.x);
    (*fl).b.y = CYMTOF((*ml_).b.y);

    outcode1 = doutcode((*fl).a.x, (*fl).a.y);
    outcode2 = doutcode((*fl).b.x, (*fl).b.y);

    if outcode1 & outcode2 != 0 {
        return false;
    }

    while outcode1 | outcode2 != 0 {
        // may be partially inside box; find an outside point
        let outside = if outcode1 != 0 { outcode1 } else { outcode2 };
        let mut tmp = fpoint_t { x: 0, y: 0 };

        // clip to each side
        // (the C code divides by zero on degenerate lines; reject instead)
        if outside & TOP != 0 {
            let dy = (*fl).a.y - (*fl).b.y;
            let dx = (*fl).b.x - (*fl).a.x;
            if dy == 0 {
                return false;
            }
            tmp.x = (*fl).a.x + (dx * (*fl).a.y) / dy;
            tmp.y = 0;
        } else if outside & BOTTOM != 0 {
            let dy = (*fl).a.y - (*fl).b.y;
            let dx = (*fl).b.x - (*fl).a.x;
            if dy == 0 {
                return false;
            }
            tmp.x = (*fl).a.x + (dx * ((*fl).a.y - f_h)) / dy;
            tmp.y = f_h - 1;
        } else if outside & RIGHT != 0 {
            let dy = (*fl).b.y - (*fl).a.y;
            let dx = (*fl).b.x - (*fl).a.x;
            if dx == 0 {
                return false;
            }
            tmp.y = (*fl).a.y + (dy * (f_w - 1 - (*fl).a.x)) / dx;
            tmp.x = f_w - 1;
        } else if outside & LEFT != 0 {
            let dy = (*fl).b.y - (*fl).a.y;
            let dx = (*fl).b.x - (*fl).a.x;
            if dx == 0 {
                return false;
            }
            tmp.y = (*fl).a.y + (dy * (-(*fl).a.x)) / dx;
            tmp.x = 0;
        }

        if outside == outcode1 {
            (*fl).a = tmp;
            outcode1 = doutcode((*fl).a.x, (*fl).a.y);
        } else {
            (*fl).b = tmp;
            outcode2 = doutcode((*fl).b.x, (*fl).b.y);
        }

        if outcode1 & outcode2 != 0 {
            return false; // trivially outside
        }
    }
    true
}

static mut fuck: i32 = 0;

/// Classic Bresenham w/ whatever optimizations needed for speed
pub unsafe fn AM_drawFline(fl: *mut fline_t, color: i32) {
    let f = &*fl;
    // For debugging only
    if f.a.x < 0 || f.a.x >= f_w || f.a.y < 0 || f.a.y >= f_h || f.b.x < 0 || f.b.x >= f_w || f.b.y < 0 || f.b.y >= f_h
    {
        eprint!("fuck {} \r", fuck);
        fuck += 1;
        return;
    }

    let putdot = |xx: i32, yy: i32, cc: i32| *fb.add((yy * f_w + xx) as usize) = cc as u8;

    let dx = f.b.x - f.a.x;
    let ax = 2 * dx.abs();
    let sx = if dx < 0 { -1 } else { 1 };

    let dy = f.b.y - f.a.y;
    let ay = 2 * dy.abs();
    let sy = if dy < 0 { -1 } else { 1 };

    let mut x = f.a.x;
    let mut y = f.a.y;

    if ax > ay {
        let mut d = ay - ax / 2;
        loop {
            putdot(x, y, color);
            if x == f.b.x {
                return;
            }
            if d >= 0 {
                y += sy;
                d -= ax;
            }
            x += sx;
            d += ay;
        }
    } else {
        let mut d = ax - ay / 2;
        loop {
            putdot(x, y, color);
            if y == f.b.y {
                return;
            }
            if d >= 0 {
                x += sx;
                d -= ay;
            }
            y += sy;
            d += ax;
        }
    }
}

static mut draw_fl: fline_t = fline_t { a: fpoint_t { x: 0, y: 0 }, b: fpoint_t { x: 0, y: 0 } };

/// Clip lines, draw visible part sof lines.
pub unsafe fn AM_drawMline(ml_: *mut mline_t, color: i32) {
    if AM_clipMline(ml_, &raw mut draw_fl) {
        AM_drawFline(&raw mut draw_fl, color); // draws it on frame buffer using fb coords
    }
}

/// Draws flat (floor/ceiling tile) aligned grid lines.
pub unsafe fn AM_drawGrid(color: i32) {
    let step = MAPBLOCKUNITS << FRACBITS;
    let mut l = ml(0, 0, 0, 0);

    // Figure out start of vertical gridlines
    let mut start = m_x;
    if (start - bmaporgx) % step != 0 {
        start += step - ((start - bmaporgx) % step);
    }
    let end = m_x + m_w;

    // draw vertical gridlines
    l.a.y = m_y;
    l.b.y = m_y + m_h;
    let mut x = start;
    while x < end {
        l.a.x = x;
        l.b.x = x;
        AM_drawMline(&mut l, color);
        x += step;
    }

    // Figure out start of horizontal gridlines
    let mut start = m_y;
    if (start - bmaporgy) % step != 0 {
        start += step - ((start - bmaporgy) % step);
    }
    let end = m_y + m_h;

    // draw horizontal gridlines
    l.a.x = m_x;
    l.b.x = m_x + m_w;
    let mut y = start;
    while y < end {
        l.a.y = y;
        l.b.y = y;
        AM_drawMline(&mut l, color);
        y += step;
    }
}

static mut walls_l: mline_t = ml(0, 0, 0, 0);

/// Determines visible lines, draws them. This is LineDef based, not
/// LineSeg based.
pub unsafe fn AM_drawWalls() {
    let l = &raw mut walls_l;
    for i in 0..numlines as usize {
        let li = &*lines.add(i);
        (*l).a.x = (*li.v1).x;
        (*l).a.y = (*li.v1).y;
        (*l).b.x = (*li.v2).x;
        (*l).b.y = (*li.v2).y;
        let flags = li.flags as i32;
        if cheating != 0 || flags & ML_MAPPED != 0 {
            if flags & LINE_NEVERSEE != 0 && cheating == 0 {
                continue;
            }
            if li.backsector.is_null() {
                AM_drawMline(l, WALLCOLORS + lightlev);
            } else if li.special == 39 {
                // teleporters
                AM_drawMline(l, WALLCOLORS + WALLRANGE / 2);
            } else if flags & ML_SECRET != 0 {
                // secret door
                if cheating != 0 {
                    AM_drawMline(l, SECRETWALLCOLORS + lightlev);
                } else {
                    AM_drawMline(l, WALLCOLORS + lightlev);
                }
            } else if (*li.backsector).floorheight != (*li.frontsector).floorheight {
                AM_drawMline(l, FDWALLCOLORS + lightlev); // floor level change
            } else if (*li.backsector).ceilingheight != (*li.frontsector).ceilingheight {
                AM_drawMline(l, CDWALLCOLORS + lightlev); // ceiling level change
            } else if cheating != 0 {
                AM_drawMline(l, TSWALLCOLORS + lightlev);
            }
        } else if (*plr).powers[pw_allmap as usize] != 0 && flags & LINE_NEVERSEE == 0 {
            AM_drawMline(l, GRAYS + 3);
        }
    }
}

/// Rotation in 2D. Used to rotate player arrow line character.
pub unsafe fn AM_rotate(x: *mut fixed_t, y: *mut fixed_t, a: angle_t) {
    let ai = (a >> ANGLETOFINESHIFT) as usize;
    let tmpx = FixedMul(*x, finecosine[ai]) - FixedMul(*y, finesine[ai]);
    *y = FixedMul(*x, finesine[ai]) + FixedMul(*y, finecosine[ai]);
    *x = tmpx;
}

pub unsafe fn AM_drawLineCharacter(
    lineguy: &[mline_t],
    scale: fixed_t,
    angle: angle_t,
    color: i32,
    x: fixed_t,
    y: fixed_t,
) {
    for g in lineguy {
        let mut l = *g;

        if scale != 0 {
            l.a.x = FixedMul(scale, l.a.x);
            l.a.y = FixedMul(scale, l.a.y);
        }
        if angle != 0 {
            AM_rotate(&mut l.a.x, &mut l.a.y, angle);
        }
        l.a.x += x;
        l.a.y += y;

        if scale != 0 {
            l.b.x = FixedMul(scale, l.b.x);
            l.b.y = FixedMul(scale, l.b.y);
        }
        if angle != 0 {
            AM_rotate(&mut l.b.x, &mut l.b.y, angle);
        }
        l.b.x += x;
        l.b.y += y;

        AM_drawMline(&mut l, color);
    }
}

static their_colors: [i32; 4] = [GREENS, GRAYS, BROWNS, REDS];

pub unsafe fn AM_drawPlayers() {
    let mo = (*plr).mo;
    if !netgame {
        if cheating != 0 {
            AM_drawLineCharacter(&cheat_player_arrow, 0, (*mo).angle, WHITE, (*mo).x, (*mo).y);
        } else {
            AM_drawLineCharacter(&player_arrow, 0, (*mo).angle, WHITE, (*mo).x, (*mo).y);
        }
        return;
    }

    let mut their_color = -1;
    for i in 0..MAXPLAYERS {
        their_color += 1;
        let p = &raw mut players[i];

        if (deathmatch != 0 && !singledemo) && p != plr {
            continue;
        }
        if !playeringame[i] {
            continue;
        }

        let color = if (*p).powers[pw_invisibility as usize] != 0 {
            246 // *close* to black
        } else {
            their_colors[their_color as usize]
        };

        AM_drawLineCharacter(&player_arrow, 0, (*(*p).mo).angle, color, (*(*p).mo).x, (*(*p).mo).y);
    }
}

pub unsafe fn AM_drawThings(colors: i32, _colorrange: i32) {
    for i in 0..numsectors as usize {
        let mut t = (*sectors.add(i)).thinglist;
        while !t.is_null() {
            AM_drawLineCharacter(&thintriangle_guy, 16 << FRACBITS, (*t).angle, colors + lightlev, (*t).x, (*t).y);
            t = (*t).snext;
        }
    }
}

pub unsafe fn AM_drawMarks() {
    for i in 0..AM_NUMMARKPOINTS {
        if markpoints[i].x != -1 {
            let w = 5; // because something's wrong with the wad, i guess
            let h = 6; // because something's wrong with the wad, i guess
            let fx_ = CXMTOF(markpoints[i].x);
            let fy_ = CYMTOF(markpoints[i].y);
            if fx_ >= f_x && fx_ <= f_w - w && fy_ >= f_y && fy_ <= f_h - h {
                V_DrawPatch(fx_, fy_, FB, marknums[i]);
            }
        }
    }
}

pub unsafe fn AM_drawCrosshair(color: i32) {
    *fb.add(((f_w * (f_h + 1)) / 2) as usize) = color as u8; // single point for now
}

pub unsafe fn AM_Drawer() {
    if !automapactive {
        return;
    }

    AM_clearFB(BACKGROUND);
    if grid != 0 {
        AM_drawGrid(GRIDCOLORS);
    }
    AM_drawWalls();
    AM_drawPlayers();
    if cheating == 2 {
        AM_drawThings(THINGCOLORS, THINGRANGE);
    }
    AM_drawCrosshair(XHAIRCOLORS);

    AM_drawMarks();

    V_MarkRect(f_x, f_y, f_w, f_h);
}
