//! s_sound.c: none (the game side of the sound system: channel
//! allocation, positional volume/separation, music selection).

use crate::*;
use core::ffi::c_void;
use core::ptr::null_mut;

/// Purpose?
pub static snd_prefixen: [u8; 12] = [b'P', b'P', b'A', b'S', b'S', b'S', b'M', b'M', b'M', b'S', b'S', b'S'];

const S_MAX_VOLUME: i32 = 127;

/// when to clip out sounds. Does not fit the large outdoor areas.
const S_CLIPPING_DIST: i32 = 1200 * 0x10000;

/// Distance tp origin when sounds should be maxed out. This should relate
/// to movement clipping resolution (see BLOCKMAP handling). Originally:
/// (200*0x10000).
const S_CLOSE_DIST: i32 = 160 * 0x10000;

const S_ATTENUATOR: i32 = (S_CLIPPING_DIST - S_CLOSE_DIST) >> FRACBITS;

const NORM_PITCH: i32 = 128;
const NORM_PRIORITY: i32 = 64;
const NORM_SEP: i32 = 128;

const S_PITCH_PERTURB: i32 = 1;
const S_STEREO_SWING: i32 = 96 * 0x10000;

/// percent attenuation from front to back
const S_IFRACVOL: i32 = 30;

const NA: i32 = 0;
const S_NUMCHANNELS: i32 = 2;

// Current music/sfx card - index useless w/o a reference LUT in a sound
// module.
pub static mut snd_MusicDevice: i32 = 0;
pub static mut snd_SfxDevice: i32 = 0;
// Config file? Same disclaimer as above.
pub static mut snd_DesiredMusicDevice: i32 = 0;
pub static mut snd_DesiredSfxDevice: i32 = 0;

#[derive(Clone, Copy)]
pub struct channel_t {
    /// sound information (if null, channel avail.)
    pub sfxinfo: *mut sfxinfo_t,
    /// origin of sound
    pub origin: *mut c_void,
    /// handle of the sound being played
    pub handle: i32,
}

/// the set of channels available
static mut channels: *mut channel_t = null_mut();

/// These are not used, but should be (menu). Maximum volume of a sound
/// effect. Internal default is max out of 0-15.
pub static mut snd_SfxVolume: i32 = 15;

/// Maximum volume of music. Useless so far.
pub static mut snd_MusicVolume: i32 = 15;

/// whether songs are mus_paused
static mut mus_paused: boolean = false;

/// music currently being played
static mut mus_playing: *mut musicinfo_t = null_mut();

/// following is set by the defaults code in M_misc:
/// number of channels available
pub static mut numChannels: i32 = 0;

static mut nextcleanup: i32 = 0;

#[inline]
unsafe fn ch(i: i32) -> *mut channel_t {
    channels.add(i as usize)
}

/// Initializes sound stuff, including volume. Sets channels, SFX and music
/// volume, allocates channel buffer, sets S_sfx lookup.
pub unsafe fn S_Init(sfxVolume: i32, musicVolume: i32) {
    eprintln!("S_Init: default sfx volume {}", sfxVolume);

    // Whatever these did with DMX, these are rather dummies now.
    I_SetChannels();

    S_SetSfxVolume(sfxVolume);
    // No music with Linux - another dummy.
    S_SetMusicVolume(musicVolume);

    // Allocating the internal channels for mixing (the maximum numer of
    // sounds rendered simultaneously) within zone memory.
    channels = Z_Malloc(numChannels * core::mem::size_of::<channel_t>() as i32, PU_STATIC, null_mut())
        as *mut channel_t;

    // Free all channels for use
    for i in 0..numChannels {
        (*ch(i)).sfxinfo = null_mut();
        (*ch(i)).origin = null_mut();
        (*ch(i)).handle = 0;
    }

    // no sounds are playing, and they are not mus_paused
    mus_paused = false;

    // Note that sounds have not been cached (yet).
    for i in 1..NUMSFX as usize {
        S_sfx[i].lumpnum = -1;
        S_sfx[i].usefulness = -1;
    }
}

/// Per level startup code. Kills playing sounds at start of level,
/// determines music if any, changes music.
pub unsafe fn S_Start() {
    // kill all playing sounds at start of level (trust me - a good idea)
    for cnum in 0..numChannels {
        if !(*ch(cnum)).sfxinfo.is_null() {
            S_StopChannel(cnum);
        }
    }

    // start new music for the level
    mus_paused = false;

    let mnum = if gamemode == commercial {
        mus_runnin + gamemap - 1
    } else {
        let spmus = [
            // Song - Who? - Where?
            mus_e3m4, // American	e4m1
            mus_e3m2, // Romero	e4m2
            mus_e3m3, // Shawn	e4m3
            mus_e1m5, // American	e4m4
            mus_e2m7, // Tim 	e4m5
            mus_e2m4, // Romero	e4m6
            mus_e2m6, // J.Anderson	e4m7 CHIRON.WAD
            mus_e2m5, // Shawn	e4m8
            mus_e1m9, // Tim		e4m9
        ];

        if gameepisode < 4 {
            mus_e1m1 + (gameepisode - 1) * 9 + gamemap - 1
        } else {
            spmus[(gamemap - 1) as usize]
        }
    };

    S_ChangeMusic(mnum, 1);

    nextcleanup = 15;
}

pub unsafe fn S_StartSoundAtVolume(origin_p: *mut c_void, sfx_id: i32, mut volume: i32) {
    let origin = origin_p as *mut mobj_t;

    // check for bogus sound #
    if sfx_id < 1 || sfx_id > NUMSFX {
        I_Error!("Bad sfx #: {}", sfx_id);
    }

    let sfx = &raw mut S_sfx[sfx_id as usize];

    // Initialize sound parameters
    let (mut pitch, priority);
    if !(*sfx).link.is_null() {
        pitch = (*sfx).pitch;
        priority = (*sfx).priority;
        volume += (*sfx).volume;

        if volume < 1 {
            return;
        }
        if volume > snd_SfxVolume {
            volume = snd_SfxVolume;
        }
    } else {
        pitch = NORM_PITCH;
        priority = NORM_PRIORITY;
    }

    // Check to see if it is audible, and if not, modify the params
    let mut sep = NORM_SEP;
    let me = players[consoleplayer as usize].mo;
    if !origin.is_null() && origin != me {
        let rc = S_AdjustSoundParams(me, origin, &mut volume, &mut sep, &mut pitch);

        if (*origin).x == (*me).x && (*origin).y == (*me).y {
            sep = NORM_SEP;
        }

        if rc == 0 {
            return;
        }
    } else {
        sep = NORM_SEP;
    }

    // hacks to vary the sfx pitches
    if sfx_id >= sfx_sawup && sfx_id <= sfx_sawhit {
        pitch += 8 - (M_Random() & 15);
        pitch = pitch.clamp(0, 255);
    } else if sfx_id != sfx_itemup && sfx_id != sfx_tink {
        pitch += 16 - (M_Random() & 31);
        pitch = pitch.clamp(0, 255);
    }

    // kill old sound
    S_StopSound(origin as *mut c_void);

    // try to find a channel
    let cnum = S_getChannel(origin as *mut c_void, sfx);

    if cnum < 0 {
        return;
    }

    // This is supposed to handle the loading/caching. For some odd reason,
    // the caching is done nearly each time the sound is needed?

    // get lumpnum if necessary
    if (*sfx).lumpnum < 0 {
        (*sfx).lumpnum = I_GetSfxLumpNum(sfx);
    }

    // increase the usefulness
    let u = (*sfx).usefulness;
    (*sfx).usefulness += 1;
    if u < 0 {
        (*sfx).usefulness = 1;
    }

    // Assigns the handle to one of the channels in the mix/output buffer.
    (*ch(cnum)).handle = I_StartSound(sfx_id, volume, sep, pitch, priority);
}

pub unsafe fn S_StartSound(origin: *mut c_void, sfx_id: i32) {
    S_StartSoundAtVolume(origin, sfx_id, snd_SfxVolume);
}

pub unsafe fn S_StopSound(origin: *mut c_void) {
    for cnum in 0..numChannels {
        if !(*ch(cnum)).sfxinfo.is_null() && (*ch(cnum)).origin == origin {
            S_StopChannel(cnum);
            break;
        }
    }
}

/// Stop and resume music, during game PAUSE.
pub unsafe fn S_PauseSound() {
    if !mus_playing.is_null() && !mus_paused {
        I_PauseSong((*mus_playing).handle);
        mus_paused = true;
    }
}

pub unsafe fn S_ResumeSound() {
    if !mus_playing.is_null() && mus_paused {
        I_ResumeSong((*mus_playing).handle);
        mus_paused = false;
    }
}

/// Updates music & sounds
pub unsafe fn S_UpdateSounds(listener_p: *mut c_void) {
    let listener = listener_p as *mut mobj_t;

    for cnum in 0..numChannels {
        let c = ch(cnum);
        let sfx = (*c).sfxinfo;

        if !sfx.is_null() {
            if I_SoundIsPlaying((*c).handle) {
                // initialize parameters
                let mut volume = snd_SfxVolume;
                let mut pitch = NORM_PITCH;
                let mut sep = NORM_SEP;

                if !(*sfx).link.is_null() {
                    pitch = (*sfx).pitch;
                    volume += (*sfx).volume;
                    if volume < 1 {
                        S_StopChannel(cnum);
                        continue;
                    } else if volume > snd_SfxVolume {
                        volume = snd_SfxVolume;
                    }
                }

                // check non-local sounds for distance clipping or modify
                // their params
                if !(*c).origin.is_null() && listener_p != (*c).origin {
                    let audible =
                        S_AdjustSoundParams(listener, (*c).origin as *mut mobj_t, &mut volume, &mut sep, &mut pitch);

                    if audible == 0 {
                        S_StopChannel(cnum);
                    } else {
                        I_UpdateSoundParams((*c).handle, volume, sep, pitch);
                    }
                }
            } else {
                // if channel is allocated but sound has stopped, free it
                S_StopChannel(cnum);
            }
        }
    }
}

pub unsafe fn S_SetMusicVolume(volume: i32) {
    if !(0..=127).contains(&volume) {
        I_Error!("Attempt to set music volume at {}", volume);
    }

    I_SetMusicVolume(127);
    I_SetMusicVolume(volume);
    snd_MusicVolume = volume;
}

pub unsafe fn S_SetSfxVolume(volume: i32) {
    if !(0..=127).contains(&volume) {
        I_Error!("Attempt to set sfx volume at {}", volume);
    }
    snd_SfxVolume = volume;
}

/// Starts some music with the music id found in sounds.h.
pub unsafe fn S_StartMusic(m_id: i32) {
    S_ChangeMusic(m_id, 0);
}

pub unsafe fn S_ChangeMusic(musicnum: i32, looping_: i32) {
    if musicnum <= mus_None || musicnum >= NUMMUSIC {
        I_Error!("Bad music number {}", musicnum);
    }
    let music = &raw mut S_music[musicnum as usize];

    if mus_playing == music {
        return;
    }

    // shutdown old music
    S_StopMusic();

    // get lumpnum if neccessary
    if (*music).lumpnum == 0 {
        let namebuf = leak_cstr(&format!("d_{}", cstr((*music).name)));
        (*music).lumpnum = W_GetNumForName(namebuf);
        free(namebuf);
    }

    // load & register it
    (*music).data = W_CacheLumpNum((*music).lumpnum, PU_MUSIC);
    (*music).handle = I_RegisterSong((*music).data);

    // play it
    I_PlaySong((*music).handle, looping_);

    mus_playing = music;
}

pub unsafe fn S_StopMusic() {
    if !mus_playing.is_null() {
        if mus_paused {
            I_ResumeSong((*mus_playing).handle);
        }

        I_StopSong((*mus_playing).handle);
        I_UnRegisterSong((*mus_playing).handle);
        Z_ChangeTag((*mus_playing).data, PU_CACHE);

        (*mus_playing).data = null_mut();
        mus_playing = null_mut();
    }
}

pub unsafe fn S_StopChannel(cnum: i32) {
    let c = ch(cnum);

    if !(*c).sfxinfo.is_null() {
        // stop the sound playing
        if I_SoundIsPlaying((*c).handle) {
            I_StopSound((*c).handle);
        }

        // check to see if other channels are playing the sound
        for i in 0..numChannels {
            if cnum != i && (*c).sfxinfo == (*ch(i)).sfxinfo {
                break;
            }
        }

        // degrade usefulness of sound data
        (*(*c).sfxinfo).usefulness -= 1;

        (*c).sfxinfo = null_mut();
    }
}

/// Changes volume, stereo-separation, and pitch variables from the norm
/// of a sound effect to be played. If the sound is not audible, returns a
/// 0. Otherwise, modifies parameters and returns 1.
pub unsafe fn S_AdjustSoundParams(
    listener: *mut mobj_t,
    source: *mut mobj_t,
    vol: &mut i32,
    sep: &mut i32,
    _pitch: &mut i32,
) -> i32 {
    // calculate the distance to sound origin and clip it if necessary
    let adx = abs((*listener).x - (*source).x);
    let ady = abs((*listener).y - (*source).y);

    // From _GG1_ p.428. Appox. eucledian distance fast.
    let mut approx_dist = adx + ady - ((if adx < ady { adx } else { ady }) >> 1);

    if gamemap != 8 && approx_dist > S_CLIPPING_DIST {
        return 0;
    }

    // angle of source to listener
    let mut angle = R_PointToAngle2((*listener).x, (*listener).y, (*source).x, (*source).y);

    if angle > (*listener).angle {
        angle = angle.wrapping_sub((*listener).angle);
    } else {
        angle = angle.wrapping_add(0xffffffffu32.wrapping_sub((*listener).angle));
    }

    angle >>= ANGLETOFINESHIFT;

    // stereo separation
    *sep = 128 - (FixedMul(S_STEREO_SWING, finesine[angle as usize]) >> FRACBITS);

    // volume calculation
    if approx_dist < S_CLOSE_DIST {
        *vol = snd_SfxVolume;
    } else if gamemap == 8 {
        if approx_dist > S_CLIPPING_DIST {
            approx_dist = S_CLIPPING_DIST;
        }
        *vol = 15 + ((snd_SfxVolume - 15) * ((S_CLIPPING_DIST - approx_dist) >> FRACBITS)) / S_ATTENUATOR;
    } else {
        // distance effect
        *vol = (snd_SfxVolume * ((S_CLIPPING_DIST - approx_dist) >> FRACBITS)) / S_ATTENUATOR;
    }

    (*vol > 0) as i32
}

/// If none available, return -1. Otherwise channel #.
pub unsafe fn S_getChannel(origin: *mut c_void, sfxinfo: *mut sfxinfo_t) -> i32 {
    // Find an open channel
    let mut cnum = 0;
    while cnum < numChannels {
        if (*ch(cnum)).sfxinfo.is_null() {
            break;
        } else if !origin.is_null() && (*ch(cnum)).origin == origin {
            S_StopChannel(cnum);
            break;
        }
        cnum += 1;
    }

    // None available
    if cnum == numChannels {
        // Look for lower priority
        cnum = 0;
        while cnum < numChannels {
            if (*(*ch(cnum)).sfxinfo).priority >= (*sfxinfo).priority {
                break;
            }
            cnum += 1;
        }

        if cnum == numChannels {
            // FUCK!  No lower priority.  Sorry, Charlie.
            return -1;
        } else {
            // Otherwise, kick out lower priority.
            S_StopChannel(cnum);
        }
    }

    let c = ch(cnum);

    // channel is decided to be cnum.
    (*c).sfxinfo = sfxinfo;
    (*c).origin = origin;

    cnum
}
