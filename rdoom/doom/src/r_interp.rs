//! r_interp.rs (rdoom addition): uncapped frame rate.
//!
//! The game still runs at exactly 35 tics per second, so game speed, demos
//! and net play are unchanged. The display draws as many frames as it can,
//! placing everything that moves between its position before and after the
//! last tic. The in-between values are swapped in only while the 3D view is
//! drawn and put back straight after, so the simulation never sees them.

use crate::*;
use std::collections::BTreeMap;

#[derive(Clone, Copy)]
struct MobjPos {
    x: fixed_t,
    y: fixed_t,
    z: fixed_t,
    angle: angle_t,
}

#[derive(Clone, Copy, Default)]
struct PlayerPos {
    mo: usize,
    viewz: fixed_t,
    psp: [(bool, fixed_t, fixed_t); NUMPSPRITES],
}

// State as it was just before the last tic.
static mut prev_mobjs: BTreeMap<usize, MobjPos> = BTreeMap::new();
static mut prev_sectors: Vec<(fixed_t, fixed_t)> = Vec::new();
static mut prev_players: [PlayerPos; MAXPLAYERS] = [PlayerPos { mo: 0, viewz: 0, psp: [(false, 0, 0); NUMPSPRITES] }; MAXPLAYERS];

// Real values to put back after drawing.
static mut saved_mobjs: Vec<(*mut mobj_t, MobjPos)> = Vec::new();
static mut saved_sectors: Vec<(*mut sector_t, fixed_t, fixed_t)> = Vec::new();

static mut last_tic_time: i32 = 0;
static mut fuzz_base: usize = 0;

/// Nothing moves further than this in one tic except by teleporting.
const MAXSTEP: i64 = (64 * FRACUNIT) as i64;

/// Forget everything (new level, loaded game).
pub unsafe fn R_InterpReset() {
    (*(&raw mut prev_mobjs)).clear();
    (*(&raw mut prev_sectors)).clear();
    prev_players = [PlayerPos::default(); MAXPLAYERS];
}

/// This thing was just created or teleported: don't slide it.
pub unsafe fn R_InterpForget(mo: *mut mobj_t) {
    (*(&raw mut prev_mobjs)).remove(&(mo as usize));
}

/// Remember where everything is. Called right before each tic.
pub unsafe fn R_InterpTic() {
    R_InterpReset();
    last_tic_time = I_GetTime();
    fuzz_base = fuzzpos;

    if singletics || gamestate != GS_LEVEL || thinkercap.next.is_null() {
        return;
    }

    let cap = &raw mut thinkercap;
    let mut th = thinkercap.next;
    while th != cap {
        if is_mobj_thinker(th) {
            let m = th as *mut mobj_t;
            (*(&raw mut prev_mobjs)).insert(m as usize, MobjPos { x: (*m).x, y: (*m).y, z: (*m).z, angle: (*m).angle });
        }
        th = (*th).next;
    }

    for i in 0..numsectors as usize {
        let s = sectors.add(i);
        (*(&raw mut prev_sectors)).push(((*s).floorheight, (*s).ceilingheight));
    }

    for i in 0..MAXPLAYERS {
        if playeringame[i] {
            let p = &raw mut players[i];
            let pp = &raw mut prev_players[i];
            (*pp).mo = (*p).mo as usize;
            (*pp).viewz = (*p).viewz;
            for j in 0..NUMPSPRITES {
                let psp = &raw mut (*p).psprites[j];
                (*pp).psp[j] = (!(*psp).state.is_null(), (*psp).sx, (*psp).sy);
            }
        }
    }
}

/// How far the display is between the last tic and the next one,
/// 0..FRACUNIT.
unsafe fn fraction() -> i64 {
    if singletics || fpsCap & 1 != 0 || ticdup != 1 || I_GetTime() != last_tic_time {
        return FRACUNIT as i64; // draw the current state as it is
    }
    I_GetTimeFrac() as i64
}

#[inline]
fn lerp(prev: fixed_t, cur: fixed_t, frac: i64) -> fixed_t {
    let d = cur as i64 - prev as i64;
    if d > MAXSTEP || d < -MAXSTEP {
        return cur;
    }
    (prev as i64 + ((d * frac) >> FRACBITS)) as fixed_t
}

#[inline]
fn lerp_angle(prev: angle_t, cur: angle_t, frac: i64) -> angle_t {
    let d = cur.wrapping_sub(prev) as i32 as i64;
    prev.wrapping_add(((d * frac) >> FRACBITS) as i32 as u32)
}

/// Draw the 3D view for this instant.
pub unsafe fn R_InterpRenderPlayerView(player: *mut player_t) {
    if !singletics {
        // the spectre shimmer keeps its 35 Hz pace
        fuzzpos = fuzz_base;
    }

    let frac = fraction();
    if frac >= FRACUNIT as i64 || (*(&raw const prev_mobjs)).is_empty() {
        R_RenderPlayerView(player);
        return;
    }

    let sm = &mut *(&raw mut saved_mobjs);
    let ss = &mut *(&raw mut saved_sectors);
    sm.clear();
    ss.clear();

    // things (the walk and the map are only touched here, not while drawing)
    let prev = &*(&raw const prev_mobjs);
    let cap = &raw mut thinkercap;
    let mut th = thinkercap.next;
    while th != cap {
        if is_mobj_thinker(th) {
            let m = th as *mut mobj_t;
            if let Some(o) = prev.get(&(m as usize)) {
                let c = MobjPos { x: (*m).x, y: (*m).y, z: (*m).z, angle: (*m).angle };
                if o.x != c.x || o.y != c.y || o.z != c.z || o.angle != c.angle {
                    sm.push((m, c));
                    (*m).x = lerp(o.x, c.x, frac);
                    (*m).y = lerp(o.y, c.y, frac);
                    (*m).z = lerp(o.z, c.z, frac);
                    (*m).angle = lerp_angle(o.angle, c.angle, frac);
                }
            }
        }
        th = (*th).next;
    }

    // doors, lifts, crushers
    let ps = &*(&raw const prev_sectors);
    if ps.len() == numsectors as usize {
        for (i, &(f, c)) in ps.iter().enumerate() {
            let s = sectors.add(i);
            if (*s).floorheight != f || (*s).ceilingheight != c {
                ss.push((s, (*s).floorheight, (*s).ceilingheight));
                (*s).floorheight = lerp(f, (*s).floorheight, frac);
                (*s).ceilingheight = lerp(c, (*s).ceilingheight, frac);
            }
        }
    }

    // eye height and weapon
    let pp = prev_players[player.offset_from(&raw mut players[0]) as usize];
    let saved_viewz = (*player).viewz;
    let saved_psp = (*player).psprites;
    if pp.mo == (*player).mo as usize && prev.contains_key(&pp.mo) {
        (*player).viewz = lerp(pp.viewz, saved_viewz, frac);
        for j in 0..NUMPSPRITES {
            let psp = &raw mut (*player).psprites[j];
            let (active, sx, sy) = pp.psp[j];
            if active && !(*psp).state.is_null() {
                (*psp).sx = lerp(sx, (*psp).sx, frac);
                (*psp).sy = lerp(sy, (*psp).sy, frac);
            }
        }
    }

    R_RenderPlayerView(player);

    // put the real values back
    (*player).viewz = saved_viewz;
    for j in 0..NUMPSPRITES {
        (*player).psprites[j].sx = saved_psp[j].sx;
        (*player).psprites[j].sy = saved_psp[j].sy;
    }
    for &(m, c) in sm.iter() {
        (*m).x = c.x;
        (*m).y = c.y;
        (*m).z = c.z;
        (*m).angle = c.angle;
    }
    for &(s, f, c) in ss.iter() {
        (*s).floorheight = f;
        (*s).ceilingheight = c;
    }
}
