//! p_tick.c: thinker list management and the per-tic play loop.

use crate::*;
use core::ffi::c_void;
use core::ptr::null_mut;

pub static mut leveltime: i32 = 0;

/// Both the head and tail of the thinker list.
pub static mut thinkercap: thinker_t = thinker_t { prev: null_mut(), next: null_mut(), function: actionf_t::Null };

pub unsafe fn P_InitThinkers() {
    thinkercap.prev = &raw mut thinkercap;
    thinkercap.next = &raw mut thinkercap;
}

/// Adds a new thinker at the end of the list.
pub unsafe fn P_AddThinker(thinker: *mut thinker_t) {
    (*thinkercap.prev).next = thinker;
    (*thinker).next = &raw mut thinkercap;
    (*thinker).prev = thinkercap.prev;
    thinkercap.prev = thinker;
}

/// Deallocation is lazy -- it will not actually be freed until its
/// thinking turn comes up.
pub unsafe fn P_RemoveThinker(thinker: *mut thinker_t) {
    (*thinker).function = actionf_t::Removed;
}

pub unsafe fn P_AllocateThinker(_thinker: *mut thinker_t) {}

pub unsafe fn P_RunThinkers() {
    let cap = &raw mut thinkercap;
    let mut currentthinker = thinkercap.next;
    while currentthinker != cap {
        match (*currentthinker).function {
            actionf_t::Removed => {
                // time to remove it
                (*(*currentthinker).next).prev = (*currentthinker).prev;
                (*(*currentthinker).prev).next = (*currentthinker).next;
                Z_Free(currentthinker as *mut c_void);
            }
            actionf_t::Think(f) => f(currentthinker),
            _ => {}
        }
        currentthinker = (*currentthinker).next;
    }
}

pub unsafe fn P_Ticker() {
    // run the tic
    if paused {
        return;
    }
    // pause if in menu and at least one tic has been run
    if !netgame && menuactive && !demoplayback && players[consoleplayer as usize].viewz != 1 {
        return;
    }
    for i in 0..MAXPLAYERS {
        if playeringame[i] {
            P_PlayerThink(&raw mut players[i]);
        }
    }
    P_RunThinkers();
    P_UpdateSpecials();
    P_RespawnSpecials();
    // for par times
    leveltime += 1;
}
