//! wi_stuff.c: intermission/stat screens. Different between registered
//! DOOM (1994) and Ultimate DOOM - Final edition (retail, 1995?). This is
//! supposedly ignorant of display hardware.

use crate::*;
use core::ffi::c_void;
use core::ptr::null_mut;

// States for the intermission
pub type stateenum_t = i32;
pub const NoState: i32 = -1;
pub const StatCount: i32 = 0;
pub const ShowNextLoc: i32 = 1;

// Data needed to add patches to full screen intermission pics. Patches
// are statistics messages, and animations. Loads of by-pixel layout and
// placement, offsets etc.

const NUMEPISODES: usize = 4;
const NUMMAPS: usize = 9;

// in tics
// U #define PAUSELEN		(TICRATE*2)
// U #define SCORESTEP		100
// U #define ANIMPERIOD		32
// pixel distance from "(YOU)" to "PLAYER N"
// U #define STARDIST		10
// U #define WK 1

// GLOBAL LOCATIONS
const WI_TITLEY: i32 = 2;
const WI_SPACINGY: i32 = 33;

// SINGPLE-PLAYER STUFF
const SP_STATSX: i32 = 50;
const SP_STATSY: i32 = 50;

const SP_TIMEX: i32 = 16;
const SP_TIMEY: i32 = SCREENHEIGHT - 32;

// NET GAME STUFF
const NG_STATSY: i32 = 50;
unsafe fn NG_STATSX() -> i32 {
    32 + (*star).width as i32 / 2 + 32 * (dofrags == 0) as i32
}

const NG_SPACINGX: i32 = 64;

// DEATHMATCH STUFF
const DM_MATRIXX: i32 = 42;
const DM_MATRIXY: i32 = 68;

const DM_SPACINGX: i32 = 40;

const DM_TOTALSX: i32 = 269;

const DM_KILLERSX: i32 = 10;
const DM_KILLERSY: i32 = 100;
const DM_VICTIMSX: i32 = 5;
const DM_VICTIMSY: i32 = 50;

const ANIM_ALWAYS: i32 = 0;
const ANIM_RANDOM: i32 = 1;
const ANIM_LEVEL: i32 = 2;

#[derive(Clone, Copy)]
struct point_t {
    x: i32,
    y: i32,
}

/// Animation. There is another anim_t used in p_spec.
#[derive(Clone, Copy)]
struct wianim_t {
    type_: i32,
    /// period in tics between animations
    period: i32,
    /// number of animation frames
    nanims: i32,
    /// location of animation
    loc: point_t,
    /// ALWAYS: n/a, RANDOM: period deviation (<256), LEVEL: level
    data1: i32,
    /// ALWAYS: n/a, RANDOM: random base period, LEVEL: n/a
    data2: i32,
    /// actual graphics for frames of animations
    p: [*mut patch_t; 3],
    // following must be initialized to zero before use!
    /// next value of bcnt (used in conjunction with period)
    nexttic: i32,
    /// last drawn animation frame
    lastdrawn: i32,
    /// next frame number to animate
    ctr: i32,
    /// used by RANDOM and LEVEL when animating
    state: i32,
}

const fn pt(x: i32, y: i32) -> point_t {
    point_t { x, y }
}

static lnodes: [[point_t; NUMMAPS]; 3] = [
    // Episode 0 World Map
    [pt(185, 164), pt(148, 143), pt(69, 122), pt(209, 102), pt(116, 89), pt(166, 55), pt(71, 56), pt(135, 29), pt(71, 24)],
    // Episode 1 World Map should go here
    [pt(254, 25), pt(97, 50), pt(188, 64), pt(128, 78), pt(214, 92), pt(133, 130), pt(208, 136), pt(148, 140), pt(235, 158)],
    // Episode 2 World Map should go here
    [pt(156, 168), pt(48, 154), pt(174, 95), pt(265, 75), pt(130, 48), pt(279, 23), pt(198, 48), pt(140, 25), pt(281, 136)],
];

const fn an(type_: i32, period: i32, nanims: i32, x: i32, y: i32, data1: i32) -> wianim_t {
    wianim_t {
        type_,
        period,
        nanims,
        loc: point_t { x, y },
        data1,
        data2: 0,
        p: [null_mut(); 3],
        nexttic: 0,
        lastdrawn: 0,
        ctr: 0,
        state: 0,
    }
}

// Animation locations for episode 0 (1). Using patches saves a lot of
// space, as they replace 320x200 full screen frames.
static mut epsd0animinfo: [wianim_t; 10] = [
    an(ANIM_ALWAYS, TICRATE / 3, 3, 224, 104, 0),
    an(ANIM_ALWAYS, TICRATE / 3, 3, 184, 160, 0),
    an(ANIM_ALWAYS, TICRATE / 3, 3, 112, 136, 0),
    an(ANIM_ALWAYS, TICRATE / 3, 3, 72, 112, 0),
    an(ANIM_ALWAYS, TICRATE / 3, 3, 88, 96, 0),
    an(ANIM_ALWAYS, TICRATE / 3, 3, 64, 48, 0),
    an(ANIM_ALWAYS, TICRATE / 3, 3, 192, 40, 0),
    an(ANIM_ALWAYS, TICRATE / 3, 3, 136, 16, 0),
    an(ANIM_ALWAYS, TICRATE / 3, 3, 80, 16, 0),
    an(ANIM_ALWAYS, TICRATE / 3, 3, 64, 24, 0),
];

static mut epsd1animinfo: [wianim_t; 9] = [
    an(ANIM_LEVEL, TICRATE / 3, 1, 128, 136, 1),
    an(ANIM_LEVEL, TICRATE / 3, 1, 128, 136, 2),
    an(ANIM_LEVEL, TICRATE / 3, 1, 128, 136, 3),
    an(ANIM_LEVEL, TICRATE / 3, 1, 128, 136, 4),
    an(ANIM_LEVEL, TICRATE / 3, 1, 128, 136, 5),
    an(ANIM_LEVEL, TICRATE / 3, 1, 128, 136, 6),
    an(ANIM_LEVEL, TICRATE / 3, 1, 128, 136, 7),
    an(ANIM_LEVEL, TICRATE / 3, 3, 192, 144, 8),
    an(ANIM_LEVEL, TICRATE / 3, 1, 128, 136, 8),
];

static mut epsd2animinfo: [wianim_t; 6] = [
    an(ANIM_ALWAYS, TICRATE / 3, 3, 104, 168, 0),
    an(ANIM_ALWAYS, TICRATE / 3, 3, 40, 136, 0),
    an(ANIM_ALWAYS, TICRATE / 3, 3, 160, 96, 0),
    an(ANIM_ALWAYS, TICRATE / 3, 3, 104, 80, 0),
    an(ANIM_ALWAYS, TICRATE / 3, 3, 120, 32, 0),
    an(ANIM_ALWAYS, TICRATE / 4, 3, 40, 0, 0),
];

static NUMANIMS: [i32; NUMEPISODES] = [10, 9, 6, 0];

unsafe fn anims(epsd: i32, i: i32) -> *mut wianim_t {
    match epsd {
        0 => (&raw mut epsd0animinfo[0]).add(i as usize),
        1 => (&raw mut epsd1animinfo[0]).add(i as usize),
        _ => (&raw mut epsd2animinfo[0]).add(i as usize),
    }
}

// GENERAL DATA

// Locally used stuff.
const FB: i32 = 0;

// States for single-player
const SP_KILLS: i32 = 0;
const SP_ITEMS: i32 = 2;
const SP_SECRET: i32 = 4;
const SP_FRAGS: i32 = 6;
const SP_TIME: i32 = 8;

const SP_PAUSE: i32 = 1;

/// in seconds
const SHOWNEXTLOCDELAY: i32 = 4;

/// used to accelerate or skip a stage
static mut acceleratestage: i32 = 0;
/// wbs->pnum
static mut me: i32 = 0;
/// specifies current state
static mut wi_state: stateenum_t = StatCount;
/// contains information passed into intermission
static mut wbs: *mut wbstartstruct_t = null_mut();
/// wbs->plyr[]
static mut plrs: *mut wbplayerstruct_t = null_mut();
/// used for general timing
static mut cnt: i32 = 0;
/// used for timing of background animation
static mut bcnt: i32 = 0;
/// signals to refresh everything for one frame
static mut firstrefresh: i32 = 0;

static mut cnt_kills: [i32; MAXPLAYERS] = [0; MAXPLAYERS];
static mut cnt_items: [i32; MAXPLAYERS] = [0; MAXPLAYERS];
static mut cnt_secret: [i32; MAXPLAYERS] = [0; MAXPLAYERS];
static mut cnt_time: i32 = 0;
static mut cnt_par: i32 = 0;
static mut cnt_pause: i32 = 0;

/// # of commercial levels
static mut NUMCMAPS: i32 = 0;

// GRAPHICS

/// background (map of levels).
static mut bg: *mut patch_t = null_mut();
/// You Are Here graphic
static mut yah: [*mut patch_t; 2] = [null_mut(); 2];
/// splat
static mut splat: *mut patch_t = null_mut();
/// %, : graphics
static mut percent: *mut patch_t = null_mut();
static mut colon: *mut patch_t = null_mut();
/// 0-9 graphic
static mut wi_num: [*mut patch_t; 10] = [null_mut(); 10];
/// minus sign
static mut wiminus: *mut patch_t = null_mut();
/// "Finished!" graphics
static mut finished: *mut patch_t = null_mut();
/// "Entering" graphic
static mut entering: *mut patch_t = null_mut();
/// "secret"
static mut sp_secret: *mut patch_t = null_mut();
/// "Kills", "Scrt", "Items", "Frags"
static mut kills: *mut patch_t = null_mut();
static mut secret: *mut patch_t = null_mut();
static mut items: *mut patch_t = null_mut();
static mut wi_frags: *mut patch_t = null_mut();
/// Time sucks.
static mut wi_time: *mut patch_t = null_mut();
static mut par: *mut patch_t = null_mut();
static mut sucks: *mut patch_t = null_mut();
/// "killers", "victims"
static mut killers: *mut patch_t = null_mut();
static mut victims: *mut patch_t = null_mut();
/// "Total", your face, your dead face
static mut total: *mut patch_t = null_mut();
static mut star: *mut patch_t = null_mut();
static mut bstar: *mut patch_t = null_mut();
/// "red P[1..MAXPLAYERS]"
static mut wi_p: [*mut patch_t; MAXPLAYERS] = [null_mut(); MAXPLAYERS];
/// "gray P[1..MAXPLAYERS]"
static mut wi_bp: [*mut patch_t; MAXPLAYERS] = [null_mut(); MAXPLAYERS];
/// Name graphics of each level (centered)
static mut lnames: *mut *mut patch_t = null_mut();

// CODE

#[inline]
unsafe fn lname(i: i32) -> *mut patch_t {
    *lnames.add(i as usize)
}

/// slam background
/// UNUSED static unsigned char *background=0;
pub unsafe fn WI_slamBackground() {
    memcpy(screens[0], screens[1], (SCREENWIDTH * SCREENHEIGHT) as usize);
    V_MarkRect(0, 0, SCREENWIDTH, SCREENHEIGHT);
}

/// The ticker is used to detect keys because of timing issues in netgames.
pub unsafe fn WI_Responder(_ev: *mut event_t) -> boolean {
    false
}

/// Draws "<Levelname> Finished!"
pub unsafe fn WI_drawLF() {
    let mut y = WI_TITLEY;
    let l = lname((*wbs).last);

    // draw <LevelName>
    V_DrawPatch((SCREENWIDTH - (*l).width as i32) / 2, y, FB, l);

    // draw "Finished!"
    y += (5 * (*l).height as i32) / 4;

    V_DrawPatch((SCREENWIDTH - (*finished).width as i32) / 2, y, FB, finished);
}

/// Draws "Entering <LevelName>"
pub unsafe fn WI_drawEL() {
    let mut y = WI_TITLEY;
    let l = lname((*wbs).next);

    // draw "Entering"
    V_DrawPatch((SCREENWIDTH - (*entering).width as i32) / 2, y, FB, entering);

    // draw level
    y += (5 * (*l).height as i32) / 4;

    V_DrawPatch((SCREENWIDTH - (*l).width as i32) / 2, y, FB, l);
}

unsafe fn WI_drawOnLnode(n: i32, c: [*mut patch_t; 2]) {
    let node = lnodes[(*wbs).epsd as usize][n as usize];
    let mut fits = false;
    let mut i = 0;
    loop {
        let ci = c[i];
        let left = node.x - (*ci).leftoffset as i32;
        let top_ = node.y - (*ci).topoffset as i32;
        let right = left + (*ci).width as i32;
        let bottom_ = top_ + (*ci).height as i32;

        if left >= 0 && right < SCREENWIDTH && top_ >= 0 && bottom_ < SCREENHEIGHT {
            fits = true;
        } else {
            i += 1;
        }
        if fits || i == 2 {
            break;
        }
    }

    if fits && i < 2 {
        V_DrawPatch(node.x, node.y, FB, c[i]);
    } else {
        // DEBUG
        print!("Could not place patch on level {}", n + 1);
    }
}

pub unsafe fn WI_initAnimatedBack() {
    if gamemode == commercial {
        return;
    }
    if (*wbs).epsd > 2 {
        return;
    }

    for i in 0..NUMANIMS[(*wbs).epsd as usize] {
        let a = anims((*wbs).epsd, i);

        // init variables
        (*a).ctr = -1;

        // specify the next time to draw it
        if (*a).type_ == ANIM_ALWAYS {
            (*a).nexttic = bcnt + 1 + (M_Random() % (*a).period);
        } else if (*a).type_ == ANIM_RANDOM {
            (*a).nexttic = bcnt + 1 + (*a).data2 + (M_Random() % (*a).data1);
        } else if (*a).type_ == ANIM_LEVEL {
            (*a).nexttic = bcnt + 1;
        }
    }
}

pub unsafe fn WI_updateAnimatedBack() {
    if gamemode == commercial {
        return;
    }
    if (*wbs).epsd > 2 {
        return;
    }

    for i in 0..NUMANIMS[(*wbs).epsd as usize] {
        let a = anims((*wbs).epsd, i);

        if bcnt == (*a).nexttic {
            match (*a).type_ {
                ANIM_ALWAYS => {
                    (*a).ctr += 1;
                    if (*a).ctr >= (*a).nanims {
                        (*a).ctr = 0;
                    }
                    (*a).nexttic = bcnt + (*a).period;
                }
                ANIM_RANDOM => {
                    (*a).ctr += 1;
                    if (*a).ctr == (*a).nanims {
                        (*a).ctr = -1;
                        (*a).nexttic = bcnt + (*a).data2 + (M_Random() % (*a).data1);
                    } else {
                        (*a).nexttic = bcnt + (*a).period;
                    }
                }
                ANIM_LEVEL => {
                    // gawd-awful hack for level anims
                    if !(wi_state == StatCount && i == 7) && (*wbs).next == (*a).data1 {
                        (*a).ctr += 1;
                        if (*a).ctr == (*a).nanims {
                            (*a).ctr -= 1;
                        }
                        (*a).nexttic = bcnt + (*a).period;
                    }
                }
                _ => {}
            }
        }
    }
}

pub unsafe fn WI_drawAnimatedBack() {
    // (sic) the C code tests the enum constant `commercial` (always
    // true), which disables these animations entirely; the intended
    // `gamemode == commercial` test is used here.
    if gamemode == commercial {
        return;
    }
    if (*wbs).epsd > 2 {
        return;
    }

    for i in 0..NUMANIMS[(*wbs).epsd as usize] {
        let a = anims((*wbs).epsd, i);
        if (*a).ctr >= 0 {
            V_DrawPatch((*a).loc.x, (*a).loc.y, FB, (*a).p[(*a).ctr as usize]);
        }
    }
}

/// Draws a number. If digits > 0, then use that many digits minimum,
/// otherwise only use as many as necessary. Returns new x position.
pub unsafe fn WI_drawNum(mut x: i32, y: i32, mut n: i32, mut digits: i32) -> i32 {
    let fontwidth = (*wi_num[0]).width as i32;

    if digits < 0 {
        if n == 0 {
            // make variable-length zeros 1 digit long
            digits = 1;
        } else {
            // figure out # of digits in #
            digits = 0;
            let mut temp = n;
            while temp != 0 {
                temp /= 10;
                digits += 1;
            }
        }
    }

    let neg = n < 0;
    if neg {
        n = -n;
    }

    // if non-number, do not draw it
    if n == 1994 {
        return 0;
    }

    // draw the new number
    while digits > 0 {
        digits -= 1;
        x -= fontwidth;
        V_DrawPatch(x, y, FB, wi_num[(n % 10) as usize]);
        n /= 10;
    }

    // draw a minus sign if necessary
    if neg {
        x -= 8;
        V_DrawPatch(x, y, FB, wiminus);
    }
    x
}

pub unsafe fn WI_drawPercent(x: i32, y: i32, p: i32) {
    if p < 0 {
        return;
    }
    V_DrawPatch(x, y, FB, percent);
    WI_drawNum(x, y, p, -1);
}

/// Display level completion time and par, or "sucks" message if overflow.
pub unsafe fn WI_drawTime(mut x: i32, y: i32, t: i32) {
    if t < 0 {
        return;
    }

    if t <= 61 * 59 {
        let mut div = 1;
        loop {
            let n = (t / div) % 60;
            x = WI_drawNum(x, y, n, 2) - (*colon).width as i32;
            div *= 60;

            // draw
            if div == 60 || t / div != 0 {
                V_DrawPatch(x, y, FB, colon);
            }
            if t / div == 0 {
                break;
            }
        }
    } else {
        // "sucks"
        V_DrawPatch(x - (*sucks).width as i32, y, FB, sucks);
    }
}

pub unsafe fn WI_End() {
    WI_unloadData();
}

pub unsafe fn WI_initNoState() {
    wi_state = NoState;
    acceleratestage = 0;
    cnt = 10;
}

pub unsafe fn WI_updateNoState() {
    WI_updateAnimatedBack();

    cnt -= 1;
    if cnt == 0 {
        WI_End();
        G_WorldDone();
    }
}

static mut snl_pointeron: boolean = false;

pub unsafe fn WI_initShowNextLoc() {
    wi_state = ShowNextLoc;
    acceleratestage = 0;
    cnt = SHOWNEXTLOCDELAY * TICRATE;

    WI_initAnimatedBack();
}

pub unsafe fn WI_updateShowNextLoc() {
    WI_updateAnimatedBack();

    cnt -= 1;
    if cnt == 0 || acceleratestage != 0 {
        WI_initNoState();
    } else {
        snl_pointeron = (cnt & 31) < 20;
    }
}

pub unsafe fn WI_drawShowNextLoc() {
    WI_slamBackground();

    // draw animated background
    WI_drawAnimatedBack();

    if gamemode != commercial {
        if (*wbs).epsd > 2 {
            WI_drawEL();
            return;
        }

        let last = if (*wbs).last == 8 { (*wbs).next - 1 } else { (*wbs).last };

        // draw a splat on taken cities.
        for i in 0..=last {
            WI_drawOnLnode(i, [splat, splat]);
        }

        // splat the secret level?
        if (*wbs).didsecret {
            WI_drawOnLnode(8, [splat, splat]);
        }

        // draw flashing ptr
        if snl_pointeron {
            WI_drawOnLnode((*wbs).next, yah);
        }
    }

    // draws which level you are entering..
    if gamemode != commercial || (*wbs).next != 30 {
        WI_drawEL();
    }
}

pub unsafe fn WI_drawNoState() {
    snl_pointeron = true;
    WI_drawShowNextLoc();
}

pub unsafe fn WI_fragSum(playernum: i32) -> i32 {
    let pl = &*plrs.add(playernum as usize);
    let mut frags = 0;
    for i in 0..MAXPLAYERS {
        if playeringame[i] && i as i32 != playernum {
            frags += pl.frags[i];
        }
    }

    // JDC hack - negative frags.
    frags -= pl.frags[playernum as usize];
    // UNUSED if (frags < 0) frags = 0;
    frags
}

static mut dm_state: i32 = 0;
static mut dm_frags: [[i32; MAXPLAYERS]; MAXPLAYERS] = [[0; MAXPLAYERS]; MAXPLAYERS];
static mut dm_totals: [i32; MAXPLAYERS] = [0; MAXPLAYERS];

pub unsafe fn WI_initDeathmatchStats() {
    wi_state = StatCount;
    acceleratestage = 0;
    dm_state = 1;

    cnt_pause = TICRATE;

    for i in 0..MAXPLAYERS {
        if playeringame[i] {
            for j in 0..MAXPLAYERS {
                if playeringame[j] {
                    dm_frags[i][j] = 0;
                }
            }
            dm_totals[i] = 0;
        }
    }

    WI_initAnimatedBack();
}

pub unsafe fn WI_updateDeathmatchStats() {
    WI_updateAnimatedBack();

    if acceleratestage != 0 && dm_state != 4 {
        acceleratestage = 0;

        for i in 0..MAXPLAYERS {
            if playeringame[i] {
                for j in 0..MAXPLAYERS {
                    if playeringame[j] {
                        dm_frags[i][j] = (*plrs.add(i)).frags[j];
                    }
                }
                dm_totals[i] = WI_fragSum(i as i32);
            }
        }

        S_StartSound(null_mut(), sfx_barexp);
        dm_state = 4;
    }

    if dm_state == 2 {
        if bcnt & 3 == 0 {
            S_StartSound(null_mut(), sfx_pistol);
        }

        let mut stillticking = false;

        for i in 0..MAXPLAYERS {
            if playeringame[i] {
                for j in 0..MAXPLAYERS {
                    if playeringame[j] && dm_frags[i][j] != (*plrs.add(i)).frags[j] {
                        if (*plrs.add(i)).frags[j] < 0 {
                            dm_frags[i][j] -= 1;
                        } else {
                            dm_frags[i][j] += 1;
                        }

                        dm_frags[i][j] = dm_frags[i][j].clamp(-99, 99);
                        stillticking = true;
                    }
                }
                dm_totals[i] = WI_fragSum(i as i32).clamp(-99, 99);
            }
        }
        if !stillticking {
            S_StartSound(null_mut(), sfx_barexp);
            dm_state += 1;
        }
    } else if dm_state == 4 {
        if acceleratestage != 0 {
            S_StartSound(null_mut(), sfx_slop);

            if gamemode == commercial {
                WI_initNoState();
            } else {
                WI_initShowNextLoc();
            }
        }
    } else if dm_state & 1 != 0 {
        cnt_pause -= 1;
        if cnt_pause == 0 {
            dm_state += 1;
            cnt_pause = TICRATE;
        }
    }
}

pub unsafe fn WI_drawDeathmatchStats() {
    WI_slamBackground();

    // draw animated background
    WI_drawAnimatedBack();
    WI_drawLF();

    // draw stat titles (top line)
    V_DrawPatch(DM_TOTALSX - (*total).width as i32 / 2, DM_MATRIXY - WI_SPACINGY + 10, FB, total);

    V_DrawPatch(DM_KILLERSX, DM_KILLERSY, FB, killers);
    V_DrawPatch(DM_VICTIMSX, DM_VICTIMSY, FB, victims);

    // draw P?
    let mut x = DM_MATRIXX + DM_SPACINGX;
    let mut y = DM_MATRIXY;

    for i in 0..MAXPLAYERS {
        if playeringame[i] {
            let pw = (*wi_p[i]).width as i32;
            V_DrawPatch(x - pw / 2, DM_MATRIXY - WI_SPACINGY, FB, wi_p[i]);
            V_DrawPatch(DM_MATRIXX - pw / 2, y, FB, wi_p[i]);

            if i as i32 == me {
                V_DrawPatch(x - pw / 2, DM_MATRIXY - WI_SPACINGY, FB, bstar);
                V_DrawPatch(DM_MATRIXX - pw / 2, y, FB, star);
            }
        }
        x += DM_SPACINGX;
        y += WI_SPACINGY;
    }

    // draw stats
    y = DM_MATRIXY + 10;
    let w = (*wi_num[0]).width as i32;

    for i in 0..MAXPLAYERS {
        x = DM_MATRIXX + DM_SPACINGX;

        if playeringame[i] {
            for j in 0..MAXPLAYERS {
                if playeringame[j] {
                    WI_drawNum(x + w, y, dm_frags[i][j], 2);
                }
                x += DM_SPACINGX;
            }
            WI_drawNum(DM_TOTALSX + w, y, dm_totals[i], 2);
        }
        y += WI_SPACINGY;
    }
}

static mut cnt_frags: [i32; MAXPLAYERS] = [0; MAXPLAYERS];
static mut dofrags: i32 = 0;
static mut ng_state: i32 = 0;

pub unsafe fn WI_initNetgameStats() {
    wi_state = StatCount;
    acceleratestage = 0;
    ng_state = 1;

    cnt_pause = TICRATE;

    for i in 0..MAXPLAYERS {
        if !playeringame[i] {
            continue;
        }
        cnt_kills[i] = 0;
        cnt_items[i] = 0;
        cnt_secret[i] = 0;
        cnt_frags[i] = 0;

        dofrags += WI_fragSum(i as i32);
    }

    dofrags = (dofrags != 0) as i32;

    WI_initAnimatedBack();
}

pub unsafe fn WI_updateNetgameStats() {
    WI_updateAnimatedBack();

    let maxk = (*wbs).maxkills;
    let maxi = (*wbs).maxitems;
    let maxs = (*wbs).maxsecret;

    if acceleratestage != 0 && ng_state != 10 {
        acceleratestage = 0;

        for i in 0..MAXPLAYERS {
            if !playeringame[i] {
                continue;
            }
            let pl = &*plrs.add(i);
            cnt_kills[i] = (pl.skills * 100) / maxk;
            cnt_items[i] = (pl.sitems * 100) / maxi;
            cnt_secret[i] = (pl.ssecret * 100) / maxs;

            if dofrags != 0 {
                cnt_frags[i] = WI_fragSum(i as i32);
            }
        }
        S_StartSound(null_mut(), sfx_barexp);
        ng_state = 10;
    }

    if ng_state == 2 {
        if bcnt & 3 == 0 {
            S_StartSound(null_mut(), sfx_pistol);
        }

        let mut stillticking = false;

        for i in 0..MAXPLAYERS {
            if !playeringame[i] {
                continue;
            }
            cnt_kills[i] += 2;
            let target = ((*plrs.add(i)).skills * 100) / maxk;
            if cnt_kills[i] >= target {
                cnt_kills[i] = target;
            } else {
                stillticking = true;
            }
        }

        if !stillticking {
            S_StartSound(null_mut(), sfx_barexp);
            ng_state += 1;
        }
    } else if ng_state == 4 {
        if bcnt & 3 == 0 {
            S_StartSound(null_mut(), sfx_pistol);
        }

        let mut stillticking = false;

        for i in 0..MAXPLAYERS {
            if !playeringame[i] {
                continue;
            }
            cnt_items[i] += 2;
            let target = ((*plrs.add(i)).sitems * 100) / maxi;
            if cnt_items[i] >= target {
                cnt_items[i] = target;
            } else {
                stillticking = true;
            }
        }
        if !stillticking {
            S_StartSound(null_mut(), sfx_barexp);
            ng_state += 1;
        }
    } else if ng_state == 6 {
        if bcnt & 3 == 0 {
            S_StartSound(null_mut(), sfx_pistol);
        }

        let mut stillticking = false;

        for i in 0..MAXPLAYERS {
            if !playeringame[i] {
                continue;
            }
            cnt_secret[i] += 2;
            let target = ((*plrs.add(i)).ssecret * 100) / maxs;
            if cnt_secret[i] >= target {
                cnt_secret[i] = target;
            } else {
                stillticking = true;
            }
        }

        if !stillticking {
            S_StartSound(null_mut(), sfx_barexp);
            ng_state += 1 + 2 * (dofrags == 0) as i32;
        }
    } else if ng_state == 8 {
        if bcnt & 3 == 0 {
            S_StartSound(null_mut(), sfx_pistol);
        }

        let mut stillticking = false;

        for i in 0..MAXPLAYERS {
            if !playeringame[i] {
                continue;
            }
            cnt_frags[i] += 1;

            let fsum = WI_fragSum(i as i32);
            if cnt_frags[i] >= fsum {
                cnt_frags[i] = fsum;
            } else {
                stillticking = true;
            }
        }

        if !stillticking {
            S_StartSound(null_mut(), sfx_pldeth);
            ng_state += 1;
        }
    } else if ng_state == 10 {
        if acceleratestage != 0 {
            S_StartSound(null_mut(), sfx_sgcock);
            if gamemode == commercial {
                WI_initNoState();
            } else {
                WI_initShowNextLoc();
            }
        }
    } else if ng_state & 1 != 0 {
        cnt_pause -= 1;
        if cnt_pause == 0 {
            ng_state += 1;
            cnt_pause = TICRATE;
        }
    }
}

pub unsafe fn WI_drawNetgameStats() {
    let pwidth = (*percent).width as i32;

    WI_slamBackground();

    // draw animated background
    WI_drawAnimatedBack();

    WI_drawLF();

    // draw stat titles (top line)
    let sx = NG_STATSX();
    V_DrawPatch(sx + NG_SPACINGX - (*kills).width as i32, NG_STATSY, FB, kills);
    V_DrawPatch(sx + 2 * NG_SPACINGX - (*items).width as i32, NG_STATSY, FB, items);
    V_DrawPatch(sx + 3 * NG_SPACINGX - (*secret).width as i32, NG_STATSY, FB, secret);

    if dofrags != 0 {
        V_DrawPatch(sx + 4 * NG_SPACINGX - (*wi_frags).width as i32, NG_STATSY, FB, wi_frags);
    }

    // draw stats
    let mut y = NG_STATSY + (*kills).height as i32;

    for i in 0..MAXPLAYERS {
        if !playeringame[i] {
            continue;
        }

        let mut x = sx;
        V_DrawPatch(x - (*wi_p[i]).width as i32, y, FB, wi_p[i]);

        if i as i32 == me {
            V_DrawPatch(x - (*wi_p[i]).width as i32, y, FB, star);
        }

        x += NG_SPACINGX;
        WI_drawPercent(x - pwidth, y + 10, cnt_kills[i]);
        x += NG_SPACINGX;
        WI_drawPercent(x - pwidth, y + 10, cnt_items[i]);
        x += NG_SPACINGX;
        WI_drawPercent(x - pwidth, y + 10, cnt_secret[i]);
        x += NG_SPACINGX;

        if dofrags != 0 {
            WI_drawNum(x, y + 10, cnt_frags[i], -1);
        }

        y += WI_SPACINGY;
    }
}

static mut sp_state: i32 = 0;

pub unsafe fn WI_initStats() {
    wi_state = StatCount;
    acceleratestage = 0;
    sp_state = 1;
    cnt_kills[0] = -1;
    cnt_items[0] = -1;
    cnt_secret[0] = -1;
    cnt_time = -1;
    cnt_par = -1;
    cnt_pause = TICRATE;

    WI_initAnimatedBack();
}

pub unsafe fn WI_updateStats() {
    WI_updateAnimatedBack();

    let pl = &*plrs.add(me as usize);
    let kt = (pl.skills * 100) / (*wbs).maxkills;
    let it = (pl.sitems * 100) / (*wbs).maxitems;
    let st = (pl.ssecret * 100) / (*wbs).maxsecret;

    if acceleratestage != 0 && sp_state != 10 {
        acceleratestage = 0;
        cnt_kills[0] = kt;
        cnt_items[0] = it;
        cnt_secret[0] = st;
        cnt_time = pl.stime / TICRATE;
        cnt_par = (*wbs).partime / TICRATE;
        S_StartSound(null_mut(), sfx_barexp);
        sp_state = 10;
    }

    if sp_state == 2 {
        cnt_kills[0] += 2;

        if bcnt & 3 == 0 {
            S_StartSound(null_mut(), sfx_pistol);
        }

        if cnt_kills[0] >= kt {
            cnt_kills[0] = kt;
            S_StartSound(null_mut(), sfx_barexp);
            sp_state += 1;
        }
    } else if sp_state == 4 {
        cnt_items[0] += 2;

        if bcnt & 3 == 0 {
            S_StartSound(null_mut(), sfx_pistol);
        }

        if cnt_items[0] >= it {
            cnt_items[0] = it;
            S_StartSound(null_mut(), sfx_barexp);
            sp_state += 1;
        }
    } else if sp_state == 6 {
        cnt_secret[0] += 2;

        if bcnt & 3 == 0 {
            S_StartSound(null_mut(), sfx_pistol);
        }

        if cnt_secret[0] >= st {
            cnt_secret[0] = st;
            S_StartSound(null_mut(), sfx_barexp);
            sp_state += 1;
        }
    } else if sp_state == 8 {
        if bcnt & 3 == 0 {
            S_StartSound(null_mut(), sfx_pistol);
        }

        cnt_time += 3;

        if cnt_time >= pl.stime / TICRATE {
            cnt_time = pl.stime / TICRATE;
        }

        cnt_par += 3;

        if cnt_par >= (*wbs).partime / TICRATE {
            cnt_par = (*wbs).partime / TICRATE;

            if cnt_time >= pl.stime / TICRATE {
                S_StartSound(null_mut(), sfx_barexp);
                sp_state += 1;
            }
        }
    } else if sp_state == 10 {
        if acceleratestage != 0 {
            S_StartSound(null_mut(), sfx_sgcock);

            if gamemode == commercial {
                WI_initNoState();
            } else {
                WI_initShowNextLoc();
            }
        }
    } else if sp_state & 1 != 0 {
        cnt_pause -= 1;
        if cnt_pause == 0 {
            sp_state += 1;
            cnt_pause = TICRATE;
        }
    }
}

pub unsafe fn WI_drawStats() {
    // line height
    let lh = (3 * (*wi_num[0]).height as i32) / 2;

    WI_slamBackground();

    // draw animated background
    WI_drawAnimatedBack();

    WI_drawLF();

    V_DrawPatch(SP_STATSX, SP_STATSY, FB, kills);
    WI_drawPercent(SCREENWIDTH - SP_STATSX, SP_STATSY, cnt_kills[0]);

    V_DrawPatch(SP_STATSX, SP_STATSY + lh, FB, items);
    WI_drawPercent(SCREENWIDTH - SP_STATSX, SP_STATSY + lh, cnt_items[0]);

    V_DrawPatch(SP_STATSX, SP_STATSY + 2 * lh, FB, sp_secret);
    WI_drawPercent(SCREENWIDTH - SP_STATSX, SP_STATSY + 2 * lh, cnt_secret[0]);

    V_DrawPatch(SP_TIMEX, SP_TIMEY, FB, wi_time);
    WI_drawTime(SCREENWIDTH / 2 - SP_TIMEX, SP_TIMEY, cnt_time);

    if (*wbs).epsd < 3 {
        V_DrawPatch(SCREENWIDTH / 2 + SP_TIMEX, SP_TIMEY, FB, par);
        WI_drawTime(SCREENWIDTH - SP_TIMEX, SP_TIMEY, cnt_par);
    }
}

pub unsafe fn WI_checkForAccelerate() {
    // check for button presses to skip delays
    for i in 0..MAXPLAYERS {
        let player = &raw mut players[i];
        if playeringame[i] {
            if (*player).cmd.buttons as i32 & BT_ATTACK != 0 {
                if (*player).attackdown == 0 {
                    acceleratestage = 1;
                }
                (*player).attackdown = 1;
            } else {
                (*player).attackdown = 0;
            }
            if (*player).cmd.buttons as i32 & BT_USE != 0 {
                if (*player).usedown == 0 {
                    acceleratestage = 1;
                }
                (*player).usedown = 1;
            } else {
                (*player).usedown = 0;
            }
        }
    }
}

/// Updates stuff each tick
pub unsafe fn WI_Ticker() {
    // counter for general background animation
    bcnt += 1;

    if bcnt == 1 {
        // intermission music
        if gamemode == commercial {
            S_ChangeMusic(mus_dm2int, 1);
        } else {
            S_ChangeMusic(mus_inter, 1);
        }
    }

    WI_checkForAccelerate();

    match wi_state {
        StatCount => {
            if deathmatch != 0 {
                WI_updateDeathmatchStats();
            } else if netgame {
                WI_updateNetgameStats();
            } else {
                WI_updateStats();
            }
        }
        ShowNextLoc => WI_updateShowNextLoc(),
        NoState => WI_updateNoState(),
        _ => {}
    }
}

unsafe fn lump(name: &str, tag: i32) -> *mut patch_t {
    let c = leak_cstr(name);
    let p = W_CacheLumpName(c, tag) as *mut patch_t;
    free(c);
    p
}

pub unsafe fn WI_loadData() {
    let mut name = if gamemode == commercial {
        "INTERPIC".to_string()
    } else {
        format!("WIMAP{}", (*wbs).epsd)
    };

    if gamemode == retail && (*wbs).epsd == 3 {
        name = "INTERPIC".to_string();
    }

    // background
    bg = lump(&name, PU_CACHE);
    V_DrawPatch(0, 0, 1, bg);

    if gamemode == commercial {
        NUMCMAPS = 32;
        lnames = Z_Malloc(
            (core::mem::size_of::<*mut patch_t>() * NUMCMAPS as usize) as i32,
            PU_STATIC,
            null_mut(),
        ) as *mut *mut patch_t;
        for i in 0..NUMCMAPS {
            *lnames.add(i as usize) = lump(&format!("CWILV{:02}", i), PU_STATIC);
        }
    } else {
        lnames = Z_Malloc((core::mem::size_of::<*mut patch_t>() * NUMMAPS) as i32, PU_STATIC, null_mut())
            as *mut *mut patch_t;
        for i in 0..NUMMAPS {
            *lnames.add(i) = lump(&format!("WILV{}{}", (*wbs).epsd, i), PU_STATIC);
        }

        // you are here
        yah[0] = lump("WIURH0", PU_STATIC);

        // you are here (alt.)
        yah[1] = lump("WIURH1", PU_STATIC);

        // splat
        splat = lump("WISPLAT", PU_STATIC);

        if (*wbs).epsd < 3 {
            for j in 0..NUMANIMS[(*wbs).epsd as usize] {
                let a = anims((*wbs).epsd, j);
                for i in 0..(*a).nanims as usize {
                    // MONDO HACK!
                    if (*wbs).epsd != 1 || j != 8 {
                        // animations
                        (*a).p[i] = lump(&format!("WIA{}{:02}{:02}", (*wbs).epsd, j, i), PU_STATIC);
                    } else {
                        // HACK ALERT!
                        (*a).p[i] = (*anims(1, 4)).p[i];
                    }
                }
            }
        }
    }

    // More hacks on minus sign.
    wiminus = lump("WIMINUS", PU_STATIC);

    for i in 0..10 {
        // numbers 0-9
        wi_num[i] = lump(&format!("WINUM{}", i), PU_STATIC);
    }

    // percent sign
    percent = lump("WIPCNT", PU_STATIC);

    // "finished"
    finished = lump("WIF", PU_STATIC);

    // "entering"
    entering = lump("WIENTER", PU_STATIC);

    // "kills"
    kills = lump("WIOSTK", PU_STATIC);

    // "scrt"
    secret = lump("WIOSTS", PU_STATIC);

    // "secret"
    sp_secret = lump("WISCRT2", PU_STATIC);

    // Yuck. (The C code tests the constant `french`, always true.)
    if language == french {
        // "items"
        if netgame && deathmatch == 0 {
            items = lump("WIOBJ", PU_STATIC);
        } else {
            items = lump("WIOSTI", PU_STATIC);
        }
    } else {
        items = lump("WIOSTI", PU_STATIC);
    }

    // "frgs"
    wi_frags = lump("WIFRGS", PU_STATIC);

    // ":"
    colon = lump("WICOLON", PU_STATIC);

    // "time"
    wi_time = lump("WITIME", PU_STATIC);

    // "sucks"
    sucks = lump("WISUCKS", PU_STATIC);

    // "par"
    par = lump("WIPAR", PU_STATIC);

    // "killers" (vertical)
    killers = lump("WIKILRS", PU_STATIC);

    // "victims" (horiz)
    victims = lump("WIVCTMS", PU_STATIC);

    // "total"
    total = lump("WIMSTT", PU_STATIC);

    // your face
    star = lump("STFST01", PU_STATIC);

    // dead face
    bstar = lump("STFDEAD0", PU_STATIC);

    for i in 0..MAXPLAYERS {
        // "1,2,3,4"
        wi_p[i] = lump(&format!("STPB{}", i), PU_STATIC);

        // "1,2,3,4"
        wi_bp[i] = lump(&format!("WIBP{}", i + 1), PU_STATIC);
    }
}

pub unsafe fn WI_unloadData() {
    Z_ChangeTag(wiminus, PU_CACHE);

    for i in 0..10 {
        Z_ChangeTag(wi_num[i], PU_CACHE);
    }

    if gamemode == commercial {
        for i in 0..NUMCMAPS {
            Z_ChangeTag(lname(i), PU_CACHE);
        }
    } else {
        Z_ChangeTag(yah[0], PU_CACHE);
        Z_ChangeTag(yah[1], PU_CACHE);

        Z_ChangeTag(splat, PU_CACHE);

        for i in 0..NUMMAPS as i32 {
            Z_ChangeTag(lname(i), PU_CACHE);
        }

        if (*wbs).epsd < 3 {
            for j in 0..NUMANIMS[(*wbs).epsd as usize] {
                if (*wbs).epsd != 1 || j != 8 {
                    let a = anims((*wbs).epsd, j);
                    for i in 0..(*a).nanims as usize {
                        Z_ChangeTag((*a).p[i], PU_CACHE);
                    }
                }
            }
        }
    }

    Z_Free(lnames as *mut c_void);

    Z_ChangeTag(percent, PU_CACHE);
    Z_ChangeTag(colon, PU_CACHE);
    Z_ChangeTag(finished, PU_CACHE);
    Z_ChangeTag(entering, PU_CACHE);
    Z_ChangeTag(kills, PU_CACHE);
    Z_ChangeTag(secret, PU_CACHE);
    Z_ChangeTag(sp_secret, PU_CACHE);
    Z_ChangeTag(items, PU_CACHE);
    Z_ChangeTag(wi_frags, PU_CACHE);
    Z_ChangeTag(wi_time, PU_CACHE);
    Z_ChangeTag(sucks, PU_CACHE);
    Z_ChangeTag(par, PU_CACHE);

    Z_ChangeTag(victims, PU_CACHE);
    Z_ChangeTag(killers, PU_CACHE);
    Z_ChangeTag(total, PU_CACHE);
    for i in 0..MAXPLAYERS {
        Z_ChangeTag(wi_p[i], PU_CACHE);
    }
    for i in 0..MAXPLAYERS {
        Z_ChangeTag(wi_bp[i], PU_CACHE);
    }
}

pub unsafe fn WI_Drawer() {
    match wi_state {
        StatCount => {
            if deathmatch != 0 {
                WI_drawDeathmatchStats();
            } else if netgame {
                WI_drawNetgameStats();
            } else {
                WI_drawStats();
            }
        }
        ShowNextLoc => WI_drawShowNextLoc(),
        NoState => WI_drawNoState(),
        _ => {}
    }
}

pub unsafe fn WI_initVariables(wbstartstruct: *mut wbstartstruct_t) {
    wbs = wbstartstruct;

    acceleratestage = 0;
    cnt = 0;
    bcnt = 0;
    firstrefresh = 1;
    me = (*wbs).pnum;
    plrs = (*wbs).plyr.as_mut_ptr();

    if (*wbs).maxkills == 0 {
        (*wbs).maxkills = 1;
    }
    if (*wbs).maxitems == 0 {
        (*wbs).maxitems = 1;
    }
    if (*wbs).maxsecret == 0 {
        (*wbs).maxsecret = 1;
    }

    if gamemode != retail && (*wbs).epsd > 2 {
        (*wbs).epsd -= 3;
    }
}

pub unsafe fn WI_Start(wbstartstruct: *mut wbstartstruct_t) {
    WI_initVariables(wbstartstruct);
    WI_loadData();

    if deathmatch != 0 {
        WI_initDeathmatchStats();
    } else if netgame {
        WI_initNetgameStats();
    } else {
        WI_initStats();
    }
}
