//! i_music.rs (rdoom addition): music.
//!
//! linuxdoom only had empty music functions. This plays the WAD's MUS songs
//! on the default Windows MIDI device, from a thread of its own so timing
//! does not depend on the frame rate.

use crate::*;
use core::ffi::c_void;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::{channel, Receiver, RecvTimeoutError, Sender};
use std::time::{Duration, Instant};

/// MUS scores run at 140 ticks per second.
const MUS_HZ: u64 = 140;

enum Cmd {
    Play(Vec<u8>, bool),
    Stop,
    Pause,
    Resume,
    Volume(i32),
    Quit(Sender<()>),
}

static mut player: Option<Sender<Cmd>> = None;
static mut song: Vec<u8> = Vec::new();
static PLAYING: AtomicBool = AtomicBool::new(false);

unsafe fn send(c: Cmd) {
    if let Some(p) = (*(&raw const player)).as_ref() {
        let _ = p.send(c);
    }
}

pub unsafe fn I_InitMusic() {
    if M_CheckParm(c!("-nomusic")) != 0 {
        return;
    }
    let (tx, rx) = channel();
    player = Some(tx);
    std::thread::spawn(move || {
        // opening the Windows synth can take a moment, so do it here
        match Midi::open() {
            Some(m) => run(m, rx),
            None => eprintln!("I_InitMusic: no MIDI device, music is off"),
        }
    });
}

pub unsafe fn I_ShutdownMusic() {
    let (tx, rx) = channel();
    send(Cmd::Quit(tx));
    let _ = rx.recv_timeout(Duration::from_millis(1000));
    player = None;
}

/// 0..15, the menu's range.
pub unsafe fn I_SetMusicVolume(volume: i32) {
    snd_MusicVolume = volume;
    send(Cmd::Volume(volume.clamp(0, 15)));
}

/// Copies the song, so the lump is free to be purged while it plays.
pub unsafe fn I_RegisterSong(data: *mut c_void) -> i32 {
    let p = data as *const u8;
    let s = &mut *(&raw mut song);
    s.clear();
    if std::slice::from_raw_parts(p, 4) != b"MUS\x1a" {
        eprintln!("I_RegisterSong: not a MUS song, skipped");
        return 0;
    }
    let u16_at = |o: usize| u16::from_le_bytes([*p.add(o), *p.add(o + 1)]) as usize;
    let (len, start) = (u16_at(4), u16_at(6));
    s.extend_from_slice(std::slice::from_raw_parts(p.add(start), len));
    1
}

pub unsafe fn I_UnRegisterSong(_handle: i32) {}

pub unsafe fn I_PlaySong(handle: i32, looping: i32) {
    if handle != 0 {
        send(Cmd::Play((*(&raw const song)).clone(), looping != 0));
    }
}

pub unsafe fn I_StopSong(_handle: i32) {
    send(Cmd::Stop);
}

pub unsafe fn I_PauseSong(_handle: i32) {
    send(Cmd::Pause);
}

pub unsafe fn I_ResumeSong(_handle: i32) {
    send(Cmd::Resume);
}

/// Is the song playing?
pub unsafe fn I_QrySongPlaying(_handle: i32) -> i32 {
    PLAYING.load(Ordering::Relaxed) as i32
}

// ----------------------------------------------------------------------
// MIDI output
// ----------------------------------------------------------------------

struct Midi {
    h: w32::HANDLE,
    volume: i32,
    /// The volume the song asked for on each channel.
    chanvol: [i32; 16],
    /// Last note velocity on each channel (MUS may leave it out).
    velocity: [u8; 16],
}

impl Midi {
    fn open() -> Option<Midi> {
        let mut h: w32::HANDLE = core::ptr::null_mut();
        if unsafe { w32::midiOutOpen(&mut h, w32::MIDI_MAPPER, 0, 0, 0) } != 0 {
            return None;
        }
        Some(Midi { h, volume: 8, chanvol: [100; 16], velocity: [100; 16] })
    }

    fn msg(&self, status: u8, a: u8, b: u8) {
        let m = status as u32 | ((a & 0x7f) as u32) << 8 | ((b & 0x7f) as u32) << 16;
        unsafe { w32::midiOutShortMsg(self.h, m) };
    }

    fn control(&self, ch: u8, num: u8, val: u8) {
        self.msg(0xb0 | ch, num, val);
    }

    fn send_volume(&self, ch: u8) {
        self.control(ch, 7, (self.chanvol[ch as usize] * self.volume / 15) as u8);
    }

    fn set_volume(&mut self, v: i32) {
        self.volume = v;
        for ch in 0..16 {
            self.send_volume(ch);
        }
    }

    fn silence(&self) {
        for ch in 0..16 {
            self.control(ch, 64, 0); // sustain off
            self.control(ch, 123, 0); // all notes off
            self.control(ch, 120, 0); // all sound off
        }
    }

    /// Back to a known state before a song.
    fn reset(&mut self) {
        self.silence();
        self.chanvol = [100; 16];
        self.velocity = [100; 16];
        for ch in 0..16u8 {
            self.control(ch, 121, 0); // reset controllers
            self.control(ch, 0, 0); // bank
            self.msg(0xc0 | ch, 0, 0); // program
            self.control(ch, 10, 64); // pan centre
            // pitch bend range: two semitones, as DMX used
            self.control(ch, 101, 0);
            self.control(ch, 100, 0);
            self.control(ch, 6, 2);
            self.control(ch, 38, 0);
            self.control(ch, 101, 127);
            self.control(ch, 100, 127);
            self.msg(0xe0 | ch, 0, 64); // bend centre
            self.send_volume(ch);
        }
    }
}

impl Drop for Midi {
    fn drop(&mut self) {
        self.silence();
        unsafe {
            w32::midiOutReset(self.h);
            w32::midiOutClose(self.h);
        }
    }
}

// ----------------------------------------------------------------------
// MUS score
// ----------------------------------------------------------------------

struct Score {
    data: Vec<u8>,
    pos: usize,
    looping: bool,
}

enum Step {
    Wait(u64),
    End,
}

impl Score {
    /// Past the end reads as an "end of score" event.
    fn byte(&mut self) -> u8 {
        let b = self.data.get(self.pos).copied().unwrap_or(0x60);
        self.pos += 1;
        b
    }

    /// Send events up to the next delay.
    fn step(&mut self, m: &mut Midi) -> Step {
        loop {
            if self.pos >= self.data.len() {
                return Step::End;
            }
            let ev = self.byte();
            // MUS percussion is channel 15, MIDI percussion is channel 9
            let ch = match ev & 15 {
                15 => 9,
                c if c >= 9 => c + 1,
                c => c,
            };
            match (ev >> 4) & 7 {
                0 => {
                    let n = self.byte();
                    m.msg(0x80 | ch, n, 64);
                }
                1 => {
                    let n = self.byte();
                    if n & 0x80 != 0 {
                        m.velocity[ch as usize] = self.byte() & 0x7f;
                    }
                    m.msg(0x90 | ch, n, m.velocity[ch as usize]);
                }
                2 => {
                    let bend = self.byte() as u32 * 64;
                    m.msg(0xe0 | ch, (bend & 0x7f) as u8, (bend >> 7) as u8);
                }
                3 => {
                    let num = match self.byte() {
                        10 => 120, // all sounds off
                        11 => 123, // all notes off
                        12 => 126, // mono
                        13 => 127, // poly
                        14 => 121, // reset controllers
                        _ => 0xff,
                    };
                    if num != 0xff {
                        m.control(ch, num, 0);
                    }
                }
                4 => {
                    let num = self.byte();
                    let val = self.byte().min(127);
                    match num {
                        0 => m.msg(0xc0 | ch, val, 0),
                        1 => m.control(ch, 0, val),
                        2 => m.control(ch, 1, val),
                        3 => {
                            m.chanvol[ch as usize] = val as i32;
                            m.send_volume(ch);
                        }
                        4 => m.control(ch, 10, val),
                        5 => m.control(ch, 11, val),
                        6 => m.control(ch, 91, val),
                        7 => m.control(ch, 93, val),
                        8 => m.control(ch, 64, val),
                        9 => m.control(ch, 67, val),
                        _ => {}
                    }
                }
                6 => return Step::End,
                _ => {} // end of measure / unused
            }

            if ev & 0x80 != 0 {
                let mut ticks = 0u64;
                loop {
                    let b = self.byte();
                    ticks = (ticks << 7 | (b & 0x7f) as u64) & 0xffff_ffff;
                    if b & 0x80 == 0 {
                        break;
                    }
                }
                if ticks > 0 {
                    return Step::Wait(ticks);
                }
            }
        }
    }
}

fn run(mut m: Midi, rx: Receiver<Cmd>) {
    let mut score: Option<Score> = None;
    let mut due = Instant::now();
    // time left until the next event while paused
    let mut paused_left: Option<Duration> = None;

    loop {
        let cmd = if score.is_some() && paused_left.is_none() {
            rx.recv_timeout(due.saturating_duration_since(Instant::now()))
        } else {
            rx.recv().map_err(|_| RecvTimeoutError::Disconnected)
        };

        match cmd {
            Ok(Cmd::Play(data, looping)) => {
                m.reset();
                score = Some(Score { data, pos: 0, looping });
                paused_left = None;
                due = Instant::now();
                PLAYING.store(true, Ordering::Relaxed);
            }
            Ok(Cmd::Stop) => {
                m.silence();
                score = None;
                paused_left = None;
                PLAYING.store(false, Ordering::Relaxed);
            }
            Ok(Cmd::Pause) => {
                if paused_left.is_none() {
                    m.silence();
                    paused_left = Some(due.saturating_duration_since(Instant::now()));
                }
            }
            Ok(Cmd::Resume) => {
                if let Some(left) = paused_left.take() {
                    due = Instant::now() + left;
                }
            }
            Ok(Cmd::Volume(v)) => m.set_volume(v),
            Ok(Cmd::Quit(ack)) => {
                drop(m);
                let _ = ack.send(());
                return;
            }
            Err(RecvTimeoutError::Disconnected) => return,
            Err(RecvTimeoutError::Timeout) => {
                let Some(s) = score.as_mut() else { continue };
                match s.step(&mut m) {
                    Step::Wait(ticks) => {
                        due += Duration::from_micros(ticks * 1_000_000 / MUS_HZ);
                        // after a long stall carry on from here, don't race
                        let now = Instant::now();
                        if now.saturating_duration_since(due) > Duration::from_millis(500) {
                            due = now;
                        }
                    }
                    Step::End if s.looping && s.pos > 1 => {
                        m.reset();
                        s.pos = 0;
                        // never spin on a song without any delays
                        due = due.max(Instant::now()) + Duration::from_micros(1_000_000 / MUS_HZ);
                    }
                    Step::End => {
                        m.silence();
                        score = None;
                        PLAYING.store(false, Ordering::Relaxed);
                    }
                }
            }
        }
    }
}
