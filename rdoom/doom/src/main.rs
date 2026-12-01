//! rdoom: a Rust port of the linuxdoom-1.10 source release.
//!
//! The port keeps the original module structure (one Rust module per C
//! file), the original names, global state and data layout, so it can be
//! read side by side with the C code and stays demo-compatible.

#![allow(
    non_snake_case,
    non_camel_case_types,
    non_upper_case_globals,
    static_mut_refs,
    dead_code,
    unused_variables,
    unused_mut,
    unused_assignments,
    unused_unsafe,
    unused_parens,
    unknown_lints,
    dangerous_implicit_autorefs,
    clippy::all
)]

#[macro_use]
pub mod clib;
pub mod defs;

// generated data tables
pub mod dstrings;
pub mod gamma_data;
pub mod info;
pub mod sounds_data;
pub mod tables_data;

// core
pub mod m_misc_small;
pub mod w_wad;
pub mod z_zone;

// play simulation
pub mod p_ceilng;
pub mod p_doors;
pub mod p_enemy;
pub mod p_floor;
pub mod p_inter;
pub mod p_lights;
pub mod p_map;
pub mod p_maputl;
pub mod p_mobj;
pub mod p_plats;
pub mod p_pspr;
pub mod p_saveg;
pub mod p_setup;
pub mod p_sight;
pub mod p_spec;
pub mod p_switch;
pub mod p_telept;
pub mod p_tick;
pub mod p_user;

// renderer
pub mod r_bsp;
pub mod r_data;
pub mod r_draw;
pub mod r_interp;
pub mod r_main;
pub mod r_plane;
pub mod r_segs;
pub mod r_things;
pub mod v_video;

// game, UI
pub mod am_map;
pub mod d_main;
pub mod d_net;
pub mod f_finale;
pub mod f_wipe;
pub mod g_game;
pub mod hu_lib;
pub mod hu_stuff;
pub mod m_menu;
pub mod m_misc;
pub mod s_sound;
pub mod st_lib;
pub mod st_stuff;
pub mod wi_stuff;

// platform (Win32)
pub mod i_music;
pub mod i_net;
pub mod i_sound;
pub mod i_system;
pub mod i_video;

pub use clib::*;
pub use defs::*;

pub use dstrings::*;
pub use gamma_data::*;
pub use info::*;
pub use sounds_data::*;
pub use tables_data::*;

pub use m_misc_small::*;
pub use w_wad::*;
pub use z_zone::*;

pub use p_ceilng::*;
pub use p_doors::*;
pub use p_enemy::*;
pub use p_floor::*;
pub use p_inter::*;
pub use p_lights::*;
pub use p_map::*;
pub use p_maputl::*;
pub use p_mobj::*;
pub use p_plats::*;
pub use p_pspr::*;
pub use p_saveg::*;
pub use p_setup::*;
pub use p_sight::*;
pub use p_spec::*;
pub use p_switch::*;
pub use p_telept::*;
pub use p_tick::*;
pub use p_user::*;

pub use r_bsp::*;
pub use r_data::*;
pub use r_draw::*;
pub use r_interp::*;
pub use r_main::*;
pub use r_plane::*;
pub use r_segs::*;
pub use r_things::*;
pub use v_video::*;

pub use am_map::*;
pub use d_main::*;
pub use d_net::*;
pub use f_finale::*;
pub use f_wipe::*;
pub use g_game::*;
pub use hu_lib::*;
pub use hu_stuff::*;
pub use m_menu::*;
pub use m_misc::*;
pub use s_sound::*;
pub use st_lib::*;
pub use st_stuff::*;
pub use wi_stuff::*;

pub use i_music::*;
pub use i_net::*;
pub use i_sound::*;
pub use i_system::*;
pub use i_video::*;

/// i_main.c
fn main() {
    let args: Vec<String> = std::env::args().collect();
    unsafe {
        init_sfx_links();
        // myargc / myargv as NUL-terminated C strings that live forever.
        let mut v: Vec<*mut u8> = args.iter().map(|a| leak_cstr(a)).collect();
        v.push(core::ptr::null_mut());
        myargc = args.len() as i32;
        myargv = Box::leak(v.into_boxed_slice()).as_mut_ptr();

        D_DoomMain();
    }
}
