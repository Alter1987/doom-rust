//! i_system.c: system interface (timing, memory, error handling).
//! Windows port of the Linux version.

use crate::*;
use std::sync::OnceLock;
use std::time::Instant;

/// Zone size in megabytes (has default, see m_misc).
pub static mut mb_used: i32 = 16;

pub unsafe fn I_Tactile(_on: i32, _off: i32, _total: i32) {
    // UNUSED.
}

pub static mut emptycmd: ticcmd_t = zeroed();

pub unsafe fn I_BaseTiccmd() -> *mut ticcmd_t {
    &raw mut emptycmd
}

pub unsafe fn I_GetHeapSize() -> i32 {
    mb_used * 1024 * 1024
}

pub unsafe fn I_ZoneBase(size: *mut i32) -> *mut u8 {
    *size = mb_used * 1024 * 1024;
    malloc(*size as usize)
}

static BASETIME: OnceLock<Instant> = OnceLock::new();

/// Returns time in 1/70th second tics (1/35th, TICRATE).
pub unsafe fn I_GetTime() -> i32 {
    let base = *BASETIME.get_or_init(Instant::now);
    let e = base.elapsed();
    (e.as_secs() as i64 * TICRATE as i64 + e.subsec_micros() as i64 * TICRATE as i64 / 1_000_000) as i32
}

/// Position inside the current tic, 0..FRACUNIT-1.
pub unsafe fn I_GetTimeFrac() -> fixed_t {
    let base = *BASETIME.get_or_init(Instant::now);
    let us = base.elapsed().subsec_micros() as i64 * TICRATE as i64 % 1_000_000;
    (us * FRACUNIT as i64 / 1_000_000) as fixed_t
}

pub unsafe fn I_Init() {
    BASETIME.get_or_init(Instant::now);
    w32::timeBeginPeriod(1);
    I_InitSound();
    I_InitMusic();
    //  I_InitGraphics();
}

pub unsafe fn I_Quit() -> ! {
    D_QuitNetGame();
    I_ShutdownSound();
    I_ShutdownMusic();
    M_SaveDefaults();
    I_ShutdownGraphics();
    std::process::exit(0);
}

pub unsafe fn I_WaitVBL(count: i32) {
    w32::Sleep((count * (1000 / 70)) as u32);
}

/// Yield the CPU for roughly `ms` milliseconds.
pub fn I_Sleep(ms: u32) {
    unsafe { w32::Sleep(ms) };
}

pub unsafe fn I_BeginRead() {}

pub unsafe fn I_EndRead() {}

pub unsafe fn I_AllocLow(length: i32) -> *mut u8 {
    // malloc returns zeroed memory
    malloc(length as usize)
}

static mut in_error: bool = false;

/// I_Error with a preformatted message (the `I_Error!` macro formats).
pub fn I_Error_str(msg: &str) -> ! {
    unsafe {
        eprintln!("Error: {}", msg);

        // Shutdown. Here might be other errors.
        if !in_error {
            in_error = true;
            if demorecording {
                G_CheckDemoStatus();
            }
            D_QuitNetGame();
            I_ShutdownMusic();
            I_ShutdownGraphics();
        }

        // The console may not be visible when started from Explorer.
        let text = w32::wide(msg.trim_start_matches('\n'));
        let cap = w32::wide("rdoom error");
        w32::MessageBoxW(core::ptr::null_mut(), text.as_ptr(), cap.as_ptr(), w32::MB_OK | w32::MB_ICONERROR);
    }
    std::process::exit(-1);
}
