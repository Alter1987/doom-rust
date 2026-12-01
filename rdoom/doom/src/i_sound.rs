//! i_sound.c: system interface for sound.
//!
//! Both of the original's paths are ported:
//!  * the built-in 8-channel software mixer (the non-SNDSERV build), whose
//!    output goes to waveOut instead of /dev/dsp — this is the default;
//!  * the external sound server (SNDSERV build): with `-sndserver` the
//!    engine starts `sndserver.exe` and sends it the same text protocol
//!    over a pipe.
//!
//! Music is in i_music.rs.

use crate::*;
use core::ffi::c_void;
use core::ptr::null_mut;
use std::io::Write;
use std::process::{Child, Command, Stdio};

// SNDSERV
static mut sndserver: Option<Child> = None;
pub static mut sndserver_filename: *const u8 = c!("sndserver");
static mut use_sndserver: bool = false;

/// Needed for calling the actual sound output.
const SAMPLECOUNT: usize = 512;
const NUM_CHANNELS: usize = 8;
/// It is 2 for 16bit, and 2 for two channels.
const BUFMUL: usize = 4;
const MIXBUFFERSIZE: usize = SAMPLECOUNT * BUFMUL;

const SAMPLERATE: u32 = 11025; // Hz
const SAMPLESIZE: i32 = 2; // 16bit

/// The actual lengths of all sound effects.
pub static mut lengths: [i32; NUMSFX as usize] = [0; NUMSFX as usize];

/// The audio device (replaces audio_fd).
static mut audio: Option<w32::WaveOut> = None;

/// The global mixing buffer. Basically, samples from all active internal
/// channels are modifed and added, and stored in the buffer that is
/// submitted to the audio device.
pub static mut mixbuffer: [i16; MIXBUFFERSIZE] = [0; MIXBUFFERSIZE];

/// The channel step amount...
pub static mut channelstep: [u32; NUM_CHANNELS] = [0; NUM_CHANNELS];
/// ... and a 0.16 bit remainder of last step.
pub static mut channelstepremainder: [u32; NUM_CHANNELS] = [0; NUM_CHANNELS];

/// The channel data pointers, start and end.
pub static mut s_channels: [*mut u8; NUM_CHANNELS] = [null_mut(); NUM_CHANNELS];
pub static mut channelsend: [*mut u8; NUM_CHANNELS] = [null_mut(); NUM_CHANNELS];

/// Time/gametic that the channel started playing, used to determine
/// oldest, which automatically has lowest priority.
pub static mut channelstart: [i32; NUM_CHANNELS] = [0; NUM_CHANNELS];

/// The sound in channel handles, determined on registration, might be
/// used to unregister/stop/modify, currently unused.
pub static mut channelhandles: [i32; NUM_CHANNELS] = [0; NUM_CHANNELS];

/// SFX id of the playing sound effect. Used to catch duplicates (like
/// chainsaw).
pub static mut channelids: [i32; NUM_CHANNELS] = [0; NUM_CHANNELS];

/// Pitch to stepping lookup, unused.
pub static mut steptable: [i32; 256] = [0; 256];

/// Volume lookups.
pub static mut vol_lookup: [i32; 128 * 256] = [0; 128 * 256];

/// Hardware left and right channel volume lookup.
pub static mut channelleftvol_lookup: [*mut i32; NUM_CHANNELS] = [null_mut(); NUM_CHANNELS];
pub static mut channelrightvol_lookup: [*mut i32; NUM_CHANNELS] = [null_mut(); NUM_CHANNELS];

/// This function loads the sound data from the WAD lump, for single sound.
pub unsafe fn getsfx(sfxname: *const u8, len: *mut i32) -> *mut c_void {
    let name = leak_cstr(&format!("ds{}", cstr(sfxname)));

    // Now, there is a severe problem with the sound handling, in it is not
    // (yet/anymore) gamemode aware. That means, sounds from DOOM II will be
    // requested even with DOOM shareware. The sound list is wired into
    // sounds.c, which sets the external variable. I do not do runtime
    // patches to that variable. Instead, we will use a default sound for
    // replacement.
    let sfxlump = if W_CheckNumForName(name) == -1 {
        W_GetNumForName(c!("dspistol"))
    } else {
        W_GetNumForName(name)
    };
    free(name);

    let size = W_LumpLength(sfxlump);

    let sfx = W_CacheLumpNum(sfxlump, PU_STATIC) as *mut u8;

    // Pads the sound effect out to the mixing buffer size. The original
    // realloc would interfere with zone memory.
    let paddedsize = ((size - 8 + (SAMPLECOUNT as i32 - 1)) / SAMPLECOUNT as i32) * SAMPLECOUNT as i32;

    // Allocate from zone memory.
    let paddedsfx = Z_Malloc(paddedsize + 8, PU_STATIC, null_mut()) as *mut u8;

    // Now copy and pad.
    memcpy(paddedsfx, sfx, size as usize);
    for i in size..paddedsize + 8 {
        *paddedsfx.add(i as usize) = 128;
    }

    // Remove the cached lump.
    Z_Free(sfx as *mut c_void);

    // Preserve padded length.
    *len = paddedsize;

    // Return allocated padded data.
    paddedsfx.add(8) as *mut c_void
}

static mut handlenums: u16 = 0;

/// This function adds a sound to the list of currently active sounds,
/// which is maintained as a given number (eight, usually) of internal
/// channels. Returns a handle.
pub unsafe fn addsfx(sfxid: i32, volume: i32, step: i32, mut seperation: i32) -> i32 {
    let mut oldest = gametic;
    let mut oldestnum = 0;

    // Chainsaw troubles. Play these sound effects only one at a time.
    if sfxid == sfx_sawup
        || sfxid == sfx_sawidl
        || sfxid == sfx_sawful
        || sfxid == sfx_sawhit
        || sfxid == sfx_stnmov
        || sfxid == sfx_pistol
    {
        // Loop all channels, check.
        for i in 0..NUM_CHANNELS {
            // Active, and using the same SFX?
            if !s_channels[i].is_null() && channelids[i] == sfxid {
                // Reset.
                s_channels[i] = null_mut();
                // We are sure that iff, there will only be one.
                break;
            }
        }
    }

    // Loop all channels to find oldest SFX.
    let mut i = 0;
    while i < NUM_CHANNELS && !s_channels[i].is_null() {
        if channelstart[i] < oldest {
            oldestnum = i;
            oldest = channelstart[i];
        }
        i += 1;
    }

    // Tales from the cryptic. If we found a channel, fine. If not, we
    // simply overwrite the first one, 0. Probably only happens at startup.
    let slot = if i == NUM_CHANNELS { oldestnum } else { i };

    // Okay, in the less recent channel, we will handle the new SFX. Set
    // pointer to raw data.
    s_channels[slot] = S_sfx[sfxid as usize].data as *mut u8;
    // Set pointer to end of raw data.
    channelsend[slot] = s_channels[slot].add(lengths[sfxid as usize] as usize);

    // Reset current handle number, limited to 0..100.
    if handlenums == 0 {
        // was !handlenums, so it started at 100.
        handlenums = 100;
    }

    // Assign current handle number. Preserved so sounds could be stopped
    // (unused).
    let rc = handlenums as i32;
    channelhandles[slot] = rc;
    handlenums = handlenums.wrapping_add(1);

    // Set stepping??? Kinda ugly, but works for now.
    channelstep[slot] = step as u32;
    // ???
    channelstepremainder[slot] = 0;
    // Should be gametic, I presume.
    channelstart[slot] = gametic;

    // Separation, that is, orientation/stereo. range is: 1 - 256
    seperation += 1;

    // Per left/right channel. x^2 seperation, adjust volume properly.
    let leftvol = volume - ((volume * seperation * seperation) >> 16); // /(256*256)
    seperation -= 257;
    let rightvol = volume - ((volume * seperation * seperation) >> 16);

    // Sanity check, clamp volume.
    if !(0..=127).contains(&rightvol) {
        I_Error!("rightvol out of bounds");
    }
    if !(0..=127).contains(&leftvol) {
        I_Error!("leftvol out of bounds");
    }

    // Get the proper lookup table piece for this volume level???
    channelleftvol_lookup[slot] = (&raw mut vol_lookup[0]).add((leftvol * 256) as usize);
    channelrightvol_lookup[slot] = (&raw mut vol_lookup[0]).add((rightvol * 256) as usize);

    // Preserve sound SFX id, e.g. for avoiding duplicates of chainsaw.
    channelids[slot] = sfxid;

    // You tell me.
    rc
}

/// SFX API. Note: this was called by S_Init. However, whatever they did
/// in the old DPMS based DOS version, this were simply dummies in the
/// Linux version. See soundserver initdata().
pub unsafe fn I_SetChannels() {
    // Init internal lookups (raw data, mixing buffer, channels). This
    // function sets up internal lookups used during the mixing process.
    let steptablemid = (&raw mut steptable[0]).add(128);

    // This table provides step widths for pitch parameters. I fail to see
    // that this is currently used.
    for i in -128i32..128 {
        *steptablemid.offset(i as isize) = (2.0f64.powf(i as f64 / 64.0) * 65536.0) as i32;
    }

    // Generates volume lookup tables which also turn the unsigned samples
    // into signed samples.
    for i in 0..128 {
        for j in 0..256 {
            vol_lookup[(i * 256 + j) as usize] = (i * (j - 128) * 256) / 127;
        }
    }
}

pub unsafe fn I_SetSfxVolume(volume: i32) {
    // Identical to DOS. Basically, this should propagate the menu/config
    // file setting to the state variable used in the mixing.
    snd_SfxVolume = volume;
}

/// Retrieve the raw data lump index for a given SFX name.
pub unsafe fn I_GetSfxLumpNum(sfx: *mut sfxinfo_t) -> i32 {
    let name = leak_cstr(&format!("ds{}", cstr((*sfx).name)));
    let n = W_GetNumForName(name);
    free(name);
    n
}

/// Starting a sound means adding it to the current list of active sounds
/// in the internal channels. As the SFX info struct contains e.g. a
/// pointer to the raw data, it is ignored. As our sound handling does not
/// handle priority, it is ignored. Pitching (that is, increased speed of
/// playback) is set, but currently not used by mixing.
pub unsafe fn I_StartSound(id: i32, vol: i32, sep: i32, pitch: i32, _priority: i32) -> i32 {
    if use_sndserver {
        if let Some(child) = (*(&raw mut sndserver)).as_mut() {
            if let Some(stdin) = child.stdin.as_mut() {
                let _ = writeln!(stdin, "p{:02x}{:02x}{:02x}{:02x}", id & 0xff, pitch & 0xff, vol & 0xff, sep & 0xff);
                let _ = stdin.flush();
            }
        }
        return id;
    }

    // Returns a handle (not used).
    addsfx(id, vol, steptable[pitch as usize], sep)
}

pub unsafe fn I_StopSound(_handle: i32) {
    // You need the handle returned by StartSound. Would be looping all
    // channels, tracking down the handle, an setting the channel to zero.
}

pub unsafe fn I_SoundIsPlaying(handle: i32) -> boolean {
    // Ouch.
    gametic < handle
}

/// The mixer: one SAMPLECOUNT-frame chunk of all active channels into
/// mixbuffer (the body of the original I_UpdateSound).
unsafe fn I_MixSound() {
    // Left and right channel are in global mixbuffer, alternating.
    let mut leftout = 0usize;
    let mut rightout = 1usize;
    let step = 2usize;

    // Determine end, for left channel only (right channel is implicit).
    let leftend = SAMPLECOUNT * step;

    // Mix sounds into the mixing buffer. Loop over step*SAMPLECOUNT, that
    // is 512 values for two channels.
    while leftout != leftend {
        // Reset left/right value.
        let mut dl = 0i32;
        let mut dr = 0i32;

        // Love thy L2 chache - made this a loop. Now more channels could be
        // set at compile time as well. Thus loop those channels.
        for chan in 0..NUM_CHANNELS {
            // Check channel, if active.
            if !s_channels[chan].is_null() {
                // Get the raw data from the channel.
                let sample = *s_channels[chan] as usize;
                // Add left and right part for this channel (sound) to the
                // current data. Adjust volume accordingly.
                dl += *channelleftvol_lookup[chan].add(sample);
                dr += *channelrightvol_lookup[chan].add(sample);
                // Increment index ???
                channelstepremainder[chan] = channelstepremainder[chan].wrapping_add(channelstep[chan]);
                // MSB is next sample???
                s_channels[chan] = s_channels[chan].add((channelstepremainder[chan] >> 16) as usize);
                // Limit to LSB???
                channelstepremainder[chan] &= 65536 - 1;

                // Check whether we are done.
                if s_channels[chan] >= channelsend[chan] {
                    s_channels[chan] = null_mut();
                }
            }
        }

        // Clamp to range. Left hardware channel.
        mixbuffer[leftout] = dl.clamp(-0x8000, 0x7fff) as i16;
        // Same for right hardware channel.
        mixbuffer[rightout] = dr.clamp(-0x8000, 0x7fff) as i16;

        // Increment current pointers in mixbuffer.
        leftout += step;
        rightout += step;
    }
}

/// This function loops all active (internal) sound channels, retrieves a
/// given number of samples from the raw sound data, modifies it according
/// to the current (internal) channel parameters, mixes the per channel
/// samples into the global mixbuffer, clamping it to the allowed range,
/// and sets up everything for transferring the contents of the mixbuffer
/// to the (two) hardware channels (left and right, that is).
///
/// The Linux version mixed one chunk per frame and relied on a blocking
/// write to /dev/dsp; here a chunk is mixed for every waveOut buffer the
/// device has finished with, which keeps audio at the right rate.
pub unsafe fn I_UpdateSound() {
    if use_sndserver {
        return;
    }
    let Some(dev) = (*(&raw mut audio)).as_mut() else { return };
    while let Some(buf) = dev.free_buffer() {
        I_MixSound();
        buf.copy_from_slice(&mixbuffer[..SAMPLECOUNT * 2]);
        dev.submit();
    }
}

/// This would be used to write out the mixbuffer during each game loop
/// update. Submission happens in I_UpdateSound on this platform.
pub unsafe fn I_SubmitSound() {}

pub unsafe fn I_UpdateSoundParams(_handle: i32, _vol: i32, _sep: i32, _pitch: i32) {
    // I fail too see that this is used. Would be using the handle to
    // identify the internal channel, and modify the sound parameters.
}

pub unsafe fn I_ShutdownSound() {
    if use_sndserver {
        if let Some(mut child) = (*(&raw mut sndserver)).take() {
            if let Some(stdin) = child.stdin.as_mut() {
                let _ = writeln!(stdin, "q");
                let _ = stdin.flush();
            }
            let _ = child.wait();
        }
        return;
    }

    // Wait till all pending sounds are finished.
    eprintln!("I_ShutdownSound: NOT finishing pending sounds");

    // Cleaning up -releasing the DSP device.
    audio = None;
}

pub unsafe fn I_InitSound() {
    use_sndserver = M_CheckParm(c!("-sndserver")) != 0;

    if use_sndserver {
        // start sound process
        let name = cstr(sndserver_filename).trim().to_string();
        let path = match std::env::var("DOOMWADDIR") {
            Ok(dir) => format!("{}/{}", dir, name),
            Err(_) => name.clone(),
        };
        let child = Command::new(&path)
            .arg("-quiet")
            .stdin(Stdio::piped())
            .spawn()
            .or_else(|_| {
                // also look next to the executable
                let exe = std::env::current_exe().ok();
                let alt = exe.and_then(|e| e.parent().map(|d| d.join(&name)));
                match alt {
                    Some(a) => Command::new(a).arg("-quiet").stdin(Stdio::piped()).spawn(),
                    None => Err(std::io::Error::from(std::io::ErrorKind::NotFound)),
                }
            });
        match child {
            Ok(c) => sndserver = Some(c),
            Err(_) => eprintln!("Could not start sound server [{}]", path),
        }
        return;
    }

    eprint!("I_InitSound: ");

    audio = w32::WaveOut::open(SAMPLERATE, 2, 4, SAMPLECOUNT);
    if audio.is_none() {
        eprintln!("Could not open audio device");
    } else {
        eprintln!(" configured audio device");
    }

    // Initialize external data (all sounds) at start, keep static.
    eprint!("I_InitSound: ");

    for i in 1..NUMSFX as usize {
        // Alias? Example is the chaingun sound linked to pistol.
        if S_sfx[i].link.is_null() {
            // Load data from WAD file.
            S_sfx[i].data = getsfx(S_sfx[i].name, &raw mut lengths[i]);
        } else {
            // Previously loaded already?
            S_sfx[i].data = (*S_sfx[i].link).data;
            // (The C code divides the element offset by sizeof(sfxinfo_t)
            // again, which yields length 0 and silences linked sounds.)
            let li = S_sfx[i].link.offset_from(&raw const S_sfx[0]) as usize;
            lengths[i] = lengths[li];
        }
    }

    eprintln!(" pre-cached all sound data");

    // Now initialize mixbuffer with zero.
    mixbuffer = [0; MIXBUFFERSIZE];

    // Finished initialization.
    eprintln!("I_InitSound: sound module ready");
}
