//! m_misc.c: main loop menu stuff. Default Config File. PCX Screenshots.
//! File I/O helpers.

use crate::*;
use core::ffi::c_void;
use core::ptr::null_mut;
use std::io::Write;

pub unsafe fn M_DrawText(mut x: i32, y: i32, direct: boolean, mut string: *const u8) -> i32 {
    while *string != 0 {
        let c = toupper(*string as i32) - HU_FONTSTART;
        string = string.add(1);
        if c < 0 || c > HU_FONTSIZE {
            x += 4;
            continue;
        }
        let f = hu_font[c as usize];
        let w = (*f).width as i32;
        if x + w > SCREENWIDTH {
            break;
        }
        if direct {
            V_DrawPatchDirect(x, y, 0, f);
        } else {
            V_DrawPatch(x, y, 0, f);
        }
        x += w;
    }
    x
}

pub unsafe fn M_WriteFile(name: *const u8, source: *const c_void, length: i32) -> boolean {
    let path = cstr(name).into_owned();
    let data = core::slice::from_raw_parts(source as *const u8, length.max(0) as usize);
    match std::fs::File::create(&path) {
        Ok(mut f) => f.write_all(data).is_ok(),
        Err(_) => false,
    }
}

pub unsafe fn M_ReadFile(name: *const u8, buffer: *mut *mut u8) -> i32 {
    let path = cstr(name).into_owned();
    let data = match std::fs::read(&path) {
        Ok(d) => d,
        Err(_) => I_Error!("Couldn't read file {}", path),
    };
    let length = data.len() as i32;
    let buf = Z_Malloc(length, PU_STATIC, null_mut()) as *mut u8;
    core::ptr::copy_nonoverlapping(data.as_ptr(), buf, data.len());
    *buffer = buf;
    length
}

// DEFAULTS
pub static mut usemouse: i32 = 0;
pub static mut usejoystick: i32 = 0;

pub static mut mousetype: *const u8 = core::ptr::null();
pub static mut mousedev: *const u8 = core::ptr::null();

/// Where a default value lives: an int, or a C string (the C code stores
/// string pointers through an `int*`).
#[derive(Clone, Copy)]
pub enum defloc {
    Int(*mut i32, i32),
    Str(*mut *const u8, *const u8),
}

pub struct default_t {
    pub name: &'static str,
    pub location: defloc,
}

macro_rules! di {
    ($n:literal, $loc:expr, $def:expr) => {
        default_t { name: $n, location: defloc::Int(&raw mut $loc, $def) }
    };
}
macro_rules! ds {
    ($n:literal, $loc:expr, $def:expr) => {
        default_t { name: $n, location: defloc::Str((&raw mut $loc) as *mut *const u8, $def) }
    };
}

unsafe fn defaults() -> Vec<default_t> {
    vec![
        di!("mouse_sensitivity", mouseSensitivity, 5),
        di!("sfx_volume", snd_SfxVolume, 8),
        di!("music_volume", snd_MusicVolume, 8),
        di!("show_messages", showMessages, 1),
        di!("show_fps", showFPS, 0),
        di!("fps_cap", fpsCap, 0),
        di!("fullscreen", fullScreen, 0),
        di!("modern_controls", modernControls, 0),
        di!("key_right", key_right, KEY_RIGHTARROW),
        di!("key_left", key_left, KEY_LEFTARROW),
        di!("key_up", key_up, KEY_UPARROW),
        di!("key_down", key_down, KEY_DOWNARROW),
        di!("key_strafeleft", key_strafeleft, b',' as i32),
        di!("key_straferight", key_straferight, b'.' as i32),
        di!("key_fire", key_fire, KEY_RCTRL),
        di!("key_use", key_use, b' ' as i32),
        di!("key_strafe", key_strafe, KEY_RALT),
        di!("key_speed", key_speed, KEY_RSHIFT),
        ds!("sndserver", sndserver_filename, c!("sndserver")),
        // Linux shipped 2 MB here; 64-bit structures need more zone space.
        di!("mb_used", mb_used, 16),
        ds!("mousedev", mousedev, c!("/dev/ttyS0")),
        ds!("mousetype", mousetype, c!("microsoft")),
        di!("use_mouse", usemouse, 1),
        di!("mouseb_fire", mousebfire, 0),
        di!("mouseb_strafe", mousebstrafe, 1),
        di!("mouseb_forward", mousebforward, 2),
        di!("use_joystick", usejoystick, 0),
        di!("joyb_fire", joybfire, 0),
        di!("joyb_strafe", joybstrafe, 1),
        di!("joyb_use", joybuse, 3),
        di!("joyb_speed", joybspeed, 2),
        di!("screenblocks", screenblocks, 9),
        di!("detaillevel", detailLevel, 0),
        di!("snd_channels", numChannels, 3),
        di!("usegamma", usegamma, 0),
        ds!("chatmacro0", chat_macros[0], HUSTR_CHATMACRO0),
        ds!("chatmacro1", chat_macros[1], HUSTR_CHATMACRO1),
        ds!("chatmacro2", chat_macros[2], HUSTR_CHATMACRO2),
        ds!("chatmacro3", chat_macros[3], HUSTR_CHATMACRO3),
        ds!("chatmacro4", chat_macros[4], HUSTR_CHATMACRO4),
        ds!("chatmacro5", chat_macros[5], HUSTR_CHATMACRO5),
        ds!("chatmacro6", chat_macros[6], HUSTR_CHATMACRO6),
        ds!("chatmacro7", chat_macros[7], HUSTR_CHATMACRO7),
        ds!("chatmacro8", chat_macros[8], HUSTR_CHATMACRO8),
        ds!("chatmacro9", chat_macros[9], HUSTR_CHATMACRO9),
    ]
}

pub static mut numdefaults: i32 = 0;
pub static mut defaultfile: String = String::new();

pub unsafe fn M_SaveDefaults() {
    let Ok(mut f) = std::fs::File::create(&*(&raw const defaultfile)) else {
        return; // can't write the file, but don't complain
    };
    for d in defaults() {
        match d.location {
            defloc::Int(p, _) => {
                let _ = writeln!(f, "{}\t\t{}", d.name, *p);
            }
            defloc::Str(p, _) => {
                let _ = writeln!(f, "{}\t\t\"{}\"", d.name, cstr(*p));
            }
        }
    }
}

/// Parse an int the way `%i` / `%x` do: decimal, 0x hex, leading 0 octal.
fn parse_c_int(s: &str) -> Option<i32> {
    let s = s.trim();
    let (neg, s) = match s.strip_prefix('-') {
        Some(r) => (true, r),
        None => (false, s.strip_prefix('+').unwrap_or(s)),
    };
    let v = if let Some(h) = s.strip_prefix("0x").or_else(|| s.strip_prefix("0X")) {
        let digits: String = h.chars().take_while(|c| c.is_ascii_hexdigit()).collect();
        i64::from_str_radix(&digits, 16).ok()?
    } else if s.len() > 1 && s.starts_with('0') {
        let digits: String = s.chars().take_while(|c| ('0'..='7').contains(c)).collect();
        i64::from_str_radix(&digits, 8).ok()?
    } else {
        let digits: String = s.chars().take_while(|c| c.is_ascii_digit()).collect();
        digits.parse::<i64>().ok()?
    };
    Some(if neg { -v as i32 } else { v as i32 })
}

pub unsafe fn M_LoadDefaults() {
    // set everything to base values
    let defs = defaults();
    numdefaults = defs.len() as i32;
    for d in &defs {
        match d.location {
            defloc::Int(p, v) => *p = v,
            defloc::Str(p, v) => *p = v,
        }
    }

    // check for a custom default file
    let i = M_CheckParm(c!("-config"));
    if i != 0 && i < myargc - 1 {
        defaultfile = cstr(argv(i + 1)).into_owned();
        println!("\tdefault file: {}", defaultfile);
    } else {
        defaultfile = basedefault.clone();
    }

    // read the file in, overriding any set defaults
    if let Ok(text) = std::fs::read_to_string(&*(&raw const defaultfile)) {
        for line in text.lines() {
            let line = line.trim_start();
            let mut it = line.splitn(2, char::is_whitespace);
            let (Some(def), Some(rest)) = (it.next(), it.next()) else { continue };
            let strparm = rest.trim();
            if def.is_empty() || strparm.is_empty() {
                continue;
            }
            let (isstring, newstring, parm) = if let Some(s) = strparm.strip_prefix('"') {
                let s = s.strip_suffix('"').unwrap_or(s);
                (true, leak_cstr(s) as *const u8, 0)
            } else {
                match parse_c_int(strparm) {
                    Some(v) => (false, core::ptr::null(), v),
                    None => continue,
                }
            };
            for d in &defs {
                if d.name == def {
                    match d.location {
                        defloc::Int(p, _) if !isstring => *p = parm,
                        defloc::Str(p, _) if isstring => *p = newstring,
                        // (C would store a pointer into an int or vice
                        // versa here; ignore mismatched entries instead)
                        _ => {}
                    }
                    break;
                }
            }
        }
    }
}

// SCREEN SHOTS

pub unsafe fn WritePCXfile(filename: &str, mut data: *const u8, width: i32, height: i32, mut palette: *const u8) {
    let mut pcx: Vec<u8> = Vec::with_capacity((width * height * 2 + 1000) as usize);
    let push16 = |v: &mut Vec<u8>, x: u16| v.extend_from_slice(&x.to_le_bytes());

    pcx.push(0x0a); // PCX id
    pcx.push(5); // 256 color
    pcx.push(1); // uncompressed
    pcx.push(8); // 256 color
    push16(&mut pcx, 0); // xmin
    push16(&mut pcx, 0); // ymin
    push16(&mut pcx, (width - 1) as u16);
    push16(&mut pcx, (height - 1) as u16);
    push16(&mut pcx, width as u16); // hres
    push16(&mut pcx, height as u16); // vres
    pcx.extend_from_slice(&[0u8; 48]); // palette
    pcx.push(0); // reserved
    pcx.push(1); // chunky image
    push16(&mut pcx, width as u16); // bytes_per_line
    push16(&mut pcx, 2); // not a grey scale
    pcx.extend_from_slice(&[0u8; 58]); // filler

    // pack the image
    for _ in 0..(width * height) {
        if (*data & 0xc0) != 0xc0 {
            pcx.push(*data);
        } else {
            pcx.push(0xc1);
            pcx.push(*data);
        }
        data = data.add(1);
    }

    // write the palette
    pcx.push(0x0c); // palette ID byte
    for _ in 0..768 {
        pcx.push(*palette);
        palette = palette.add(1);
    }

    // write output file
    let _ = std::fs::write(filename, &pcx);
}

pub unsafe fn M_ScreenShot() {
    // munge planar buffer to linear
    let linear = screens[2];
    I_ReadScreen(linear);

    // find a file name to save it to
    let mut found = None;
    for i in 0..=99 {
        let name = format!("DOOM{:02}.pcx", i);
        if !std::path::Path::new(&name).exists() {
            found = Some(name);
            break; // file doesn't exist
        }
    }
    let Some(lbmname) = found else {
        I_Error!("M_ScreenShot: Couldn't create a PCX");
    };

    // save the pcx file
    WritePCXfile(
        &lbmname,
        linear,
        SCREENWIDTH,
        SCREENHEIGHT,
        W_CacheLumpName(c!("PLAYPAL"), PU_CACHE) as *const u8,
    );

    players[consoleplayer as usize].message = c!("screen shot");
}
