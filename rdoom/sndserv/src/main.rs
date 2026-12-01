//! sndserver: the stand-alone sound server used by the original linuxdoom
//! release (sndserv/soundsrv.c, wadread.c, linux.c), ported to Windows.
//!
//! It reads the IWAD's sound effects itself and accepts the same text
//! commands on stdin as the original:
//!   `pSSPPVVSS\n`  play sound SS at pitch PP, volume VV, separation SS (hex)
//!   `q\n`          quit after the playing sounds finish
//!   `sNN`          dump sound NN to a file named NN
//! Output goes to waveOut (11025 Hz, 16-bit stereo) instead of /dev/dsp.

#![allow(non_snake_case, non_camel_case_types, non_upper_case_globals, static_mut_refs, dead_code)]

mod sounds_data;
use sounds_data::*;

use std::fs::File;
use std::io::{Read, Seek, SeekFrom, Write};
use std::sync::mpsc;

// soundsrv.h
const SAMPLECOUNT: usize = 512;
const MIXBUFFERSIZE: usize = SAMPLECOUNT * 2 * 2;
const SPEED: u32 = 11025;

// soundst.h types used by the generated tables
#[derive(Clone, Copy)]
pub struct sfxinfo_t {
    pub name: *const u8,
    pub singularity: i32,
    pub priority: i32,
    pub link: *mut sfxinfo_t,
    pub pitch: i32,
    pub volume: i32,
    pub data: *mut core::ffi::c_void,
    pub usefulness: i32,
    pub lumpnum: i32,
}

#[derive(Clone, Copy)]
pub struct musicinfo_t {
    pub name: *const u8,
    pub lumpnum: i32,
    pub data: *mut core::ffi::c_void,
    pub handle: i32,
}

fn cname(p: *const u8) -> String {
    let mut v = Vec::new();
    let mut q = p;
    unsafe {
        while *q != 0 {
            v.push(*q);
            q = q.add(1);
        }
    }
    String::from_utf8_lossy(&v).into_owned()
}

fn derror(msg: &str) -> ! {
    eprintln!("error: {}", msg);
    std::process::exit(-1);
}

// ------------------------------------------------------------- wadread.c

struct LumpInfo {
    filepos: u32,
    size: u32,
    name: [u8; 8],
}

struct Wad {
    file: File,
    lumps: Vec<LumpInfo>,
}

impl Wad {
    fn openwad(wadname: &str) -> Wad {
        let mut file = File::open(wadname).unwrap_or_else(|_| derror("Could not open wadfile"));
        let mut header = [0u8; 12];
        file.read_exact(&mut header).unwrap_or_else(|_| derror("wadfile has weirdo header"));
        if &header[0..4] != b"IWAD" {
            derror("wadfile has weirdo header");
        }
        let numlumps = i32::from_le_bytes(header[4..8].try_into().unwrap());
        let tableoffset = i32::from_le_bytes(header[8..12].try_into().unwrap());
        let mut table = vec![0u8; numlumps.max(0) as usize * 16];
        file.seek(SeekFrom::Start(tableoffset as u64)).ok();
        file.read_exact(&mut table).unwrap_or_else(|_| derror("could not read lump directory"));
        let lumps = table
            .chunks_exact(16)
            .map(|c| LumpInfo {
                filepos: u32::from_le_bytes(c[0..4].try_into().unwrap()),
                size: u32::from_le_bytes(c[4..8].try_into().unwrap()),
                name: c[8..16].try_into().unwrap(),
            })
            .collect();
        Wad { file, lumps }
    }

    fn loadlump(&mut self, lumpname: &str) -> Option<Vec<u8>> {
        let want = lumpname.to_ascii_uppercase();
        let l = self.lumps.iter().find(|l| {
            let n: Vec<u8> = l.name.iter().take_while(|&&c| c != 0).map(|c| c.to_ascii_uppercase()).collect();
            n == want.as_bytes()
        })?;
        let mut data = vec![0u8; l.size as usize];
        self.file.seek(SeekFrom::Start(l.filepos as u64)).ok()?;
        self.file.read_exact(&mut data).ok()?;
        Some(data)
    }

    /// Returns the sound data (header stripped) padded to SAMPLECOUNT with
    /// silence, and the padded length.
    fn getsfx(&mut self, sfxname: &str) -> (Vec<u8>, i32) {
        let name = format!("ds{}", sfxname);
        let sfx = self.loadlump(&name).unwrap_or_default();
        let size = sfx.len() as i32;
        let paddedsize = ((size - 8 + (SAMPLECOUNT as i32 - 1)) / SAMPLECOUNT as i32) * SAMPLECOUNT as i32;
        let mut padded = sfx;
        padded.resize((paddedsize.max(0) + 8) as usize, 128);
        (padded.split_off(8.min(padded.len())), paddedsize)
    }
}

// ------------------------------------------------------------ soundsrv.c

struct Server {
    mytime: i32,
    lengths: [i32; NUMSFX as usize],
    data: Vec<Vec<u8>>,
    mixbuffer: [i16; MIXBUFFERSIZE],
    channels: [*const u8; 8],
    channelstep: [u32; 8],
    channelstepremainder: [u32; 8],
    channelsend: [*const u8; 8],
    channelstart: [i32; 8],
    channelhandles: [i32; 8],
    channelleftvol: [usize; 8],
    channelrightvol: [usize; 8],
    channelids: [i32; 8],
    steptable: [i32; 256],
    vol_lookup: Vec<i32>,
    handlenums: u16,
}

impl Server {
    fn mix(&mut self) {
        let step = 2;
        let mut leftout = 0;
        let mut rightout = 1;
        let leftend = SAMPLECOUNT * step;

        while leftout != leftend {
            let mut dl = 0i32;
            let mut dr = 0i32;

            for ch in 0..8 {
                if !self.channels[ch].is_null() {
                    unsafe {
                        let sample = *self.channels[ch] as usize;
                        dl += self.vol_lookup[self.channelleftvol[ch] + sample];
                        dr += self.vol_lookup[self.channelrightvol[ch] + sample];
                        self.channelstepremainder[ch] = self.channelstepremainder[ch].wrapping_add(self.channelstep[ch]);
                        self.channels[ch] = self.channels[ch].add((self.channelstepremainder[ch] >> 16) as usize);
                        self.channelstepremainder[ch] &= 65536 - 1;
                        if self.channels[ch] >= self.channelsend[ch] {
                            self.channels[ch] = core::ptr::null();
                        }
                    }
                }
            }

            self.mixbuffer[leftout] = dl.clamp(-0x8000, 0x7fff) as i16;
            self.mixbuffer[rightout] = dr.clamp(-0x8000, 0x7fff) as i16;

            leftout += step;
            rightout += step;
        }
    }

    fn addsfx(&mut self, sfxid: i32, volume: i32, step: i32, mut seperation: i32) -> i32 {
        if sfxid <= 0 || sfxid >= NUMSFX {
            return -1;
        }
        let mut oldest = self.mytime;
        let mut oldestnum = 0;

        if sfxid == sfx_sawup
            || sfxid == sfx_sawidl
            || sfxid == sfx_sawful
            || sfxid == sfx_sawhit
            || sfxid == sfx_stnmov
            || sfxid == sfx_pistol
        {
            for i in 0..8 {
                if !self.channels[i].is_null() && self.channelids[i] == sfxid {
                    self.channels[i] = core::ptr::null();
                    break;
                }
            }
        }

        let mut i = 0;
        while i < 8 && !self.channels[i].is_null() {
            if self.channelstart[i] < oldest {
                oldestnum = i;
                oldest = self.channelstart[i];
            }
            i += 1;
        }

        let slot = if i == 8 { oldestnum } else { i };

        let d = &self.data[sfxid as usize];
        self.channels[slot] = d.as_ptr();
        self.channelsend[slot] = unsafe { d.as_ptr().add((self.lengths[sfxid as usize] as usize).min(d.len())) };

        if self.handlenums == 0 {
            self.handlenums = 100;
        }

        let rc = self.handlenums as i32;
        self.channelhandles[slot] = rc;
        self.handlenums = self.handlenums.wrapping_add(1);
        self.channelstep[slot] = step as u32;
        self.channelstepremainder[slot] = 0;
        self.channelstart[slot] = self.mytime;

        seperation += 1;
        let leftvol = volume - (volume * seperation * seperation) / (256 * 256);
        seperation -= 257;
        let rightvol = volume - (volume * seperation * seperation) / (256 * 256);

        if !(0..=127).contains(&rightvol) {
            derror("rightvol out of bounds");
        }
        if !(0..=127).contains(&leftvol) {
            derror("leftvol out of bounds");
        }

        self.channelleftvol[slot] = (leftvol * 256) as usize;
        self.channelrightvol[slot] = (rightvol * 256) as usize;
        self.channelids[slot] = sfxid;
        rc
    }

    fn initdata(&mut self) {
        self.channels = [core::ptr::null(); 8];
        for i in -128i32..128 {
            self.steptable[(i + 128) as usize] = (2.0f64.powf(i as f64 / 64.0) * 65536.0) as i32;
        }
        for i in 0..128 {
            for j in 0..256 {
                self.vol_lookup[(i * 256 + j) as usize] = (i * (j - 128) * 256) / 127;
            }
        }
    }
}

fn outputushort(num: i32) {
    let mut out = std::io::stdout();
    if num < 0 {
        let _ = out.write_all(b"xxxx\n");
    } else {
        let hex = |n: i32| {
            let n = (n & 0xf) as u8;
            if n > 9 {
                b'a' + n - 10
            } else {
                b'0' + n
            }
        };
        let _ = out.write_all(&[hex(num >> 12), hex(num >> 8), hex(num >> 4), hex(num), b'\n']);
    }
}

enum Cmd {
    Play([u8; 9]),
    Quit,
    Save([u8; 3]),
    Eof,
}

fn hexval(c: u8) -> i32 {
    (if c >= b'a' { c - (b'a' - 10) } else { c.wrapping_sub(b'0') }) as i32
}

fn main() {
    let args: Vec<String> = std::env::args().collect();
    let snd_verbose = !args.iter().skip(1).any(|a| a == "-quiet");

    // grabdata
    let doomwaddir = std::env::var("DOOMWADDIR").unwrap_or_else(|_| ".".to_string());
    let candidates = ["doom2f.wad", "doom2.wad", "doomu.wad", "doom.wad", "doom1.wad"];
    let name = candidates
        .iter()
        .map(|n| format!("{}/{}", doomwaddir, n))
        .find(|p| File::open(p).is_ok())
        .unwrap_or_else(|| {
            eprintln!("Could not find wadfile anywhere");
            std::process::exit(-1);
        });

    let mut wad = Wad::openwad(&name);
    if snd_verbose {
        eprintln!("loading from [{}]", name);
    }

    unsafe { init_sfx_links() };

    let mut srv = Server {
        mytime: 0,
        lengths: [0; NUMSFX as usize],
        data: vec![Vec::new(); NUMSFX as usize],
        mixbuffer: [0; MIXBUFFERSIZE],
        channels: [core::ptr::null(); 8],
        channelstep: [0; 8],
        channelstepremainder: [0; 8],
        channelsend: [core::ptr::null(); 8],
        channelstart: [0; 8],
        channelhandles: [0; 8],
        channelleftvol: [0; 8],
        channelrightvol: [0; 8],
        channelids: [0; 8],
        steptable: [0; 256],
        vol_lookup: vec![0; 128 * 256],
        handlenums: 0,
    };

    let mut longsound = 0;
    unsafe {
        for i in 1..NUMSFX as usize {
            let s = &S_sfx[i];
            if s.link.is_null() {
                let (d, len) = wad.getsfx(&cname(s.name));
                srv.data[i] = d;
                srv.lengths[i] = len;
                if longsound < len {
                    longsound = len;
                }
            } else {
                // (the C code divides the element index by sizeof again,
                // which gives linked sounds a length of 0)
                let li = s.link.offset_from(&raw const S_sfx[0]) as usize;
                srv.data[i] = srv.data[li].clone();
                srv.lengths[i] = srv.lengths[li];
            }
        }
    }

    srv.initdata();

    let mut audio = w32::WaveOut::open(SPEED, 2, 4, SAMPLECOUNT);
    if audio.is_none() {
        eprintln!("Could not open audio device");
    }
    unsafe { w32::timeBeginPeriod(1) };

    if snd_verbose {
        eprintln!("ready");
    }

    // stdin reader (replaces the zero-timeout select() on fd 0)
    let (tx, rx) = mpsc::channel::<Cmd>();
    std::thread::spawn(move || {
        let mut stdin = std::io::stdin().lock();
        loop {
            let mut c = [0u8; 1];
            match stdin.read(&mut c) {
                Ok(0) | Err(_) => {
                    let _ = tx.send(Cmd::Eof);
                    return;
                }
                Ok(_) => {}
            }
            let cmd = match c[0] {
                b'p' => {
                    let mut b = [0u8; 9];
                    if stdin.read_exact(&mut b).is_err() {
                        let _ = tx.send(Cmd::Eof);
                        return;
                    }
                    Cmd::Play(b)
                }
                b'q' => {
                    let mut b = [0u8; 1];
                    let _ = stdin.read_exact(&mut b);
                    Cmd::Quit
                }
                b's' => {
                    let mut b = [0u8; 3];
                    let _ = stdin.read_exact(&mut b);
                    Cmd::Save(b)
                }
                b'\n' | b'\r' => continue,
                other => {
                    eprintln!("Did not recognize command '{}'", other as char);
                    continue;
                }
            };
            if tx.send(cmd).is_err() {
                return;
            }
        }
    });

    let mut done = false;
    let mut waitingtofinish = false;

    while !done {
        srv.mytime += 1;

        if !waitingtofinish {
            while let Ok(cmd) = rx.try_recv() {
                match cmd {
                    Cmd::Eof => {
                        done = true;
                        break;
                    }
                    Cmd::Play(b) => {
                        if snd_verbose {
                            eprintln!("cmd: p{}", String::from_utf8_lossy(&b[..8]));
                        }
                        let sndnum = (hexval(b[0]) << 4) + hexval(b[1]);
                        let step = (hexval(b[2]) << 4) + hexval(b[3]);
                        let step = srv.steptable[(step & 0xff) as usize];
                        let vol = (hexval(b[4]) << 4) + hexval(b[5]);
                        let sep = (hexval(b[6]) << 4) + hexval(b[7]);
                        let _handle = srv.addsfx(sndnum, vol.min(127), step, sep.min(255));
                    }
                    Cmd::Quit => {
                        waitingtofinish = true;
                        break;
                    }
                    Cmd::Save(b) => {
                        let fname = String::from_utf8_lossy(&b[..2]).into_owned();
                        let sndnum = ((hexval(b[0]) << 4) + hexval(b[1])) as usize;
                        if sndnum < NUMSFX as usize {
                            if let Ok(mut f) = File::create(&fname) {
                                let n = (srv.lengths[sndnum] as usize).min(srv.data[sndnum].len());
                                let _ = f.write_all(&srv.data[sndnum][..n]);
                            }
                        }
                    }
                }
            }
        }

        // updatesounds: mix and submit one buffer, waiting for the device
        // like the blocking write to /dev/dsp did.
        srv.mix();
        match audio.as_mut() {
            Some(dev) => loop {
                if let Some(buf) = dev.free_buffer() {
                    buf.copy_from_slice(&srv.mixbuffer[..SAMPLECOUNT * 2]);
                    dev.submit();
                    break;
                }
                unsafe { w32::Sleep(1) };
            },
            None => unsafe { w32::Sleep((SAMPLECOUNT as u32 * 1000) / SPEED) },
        }

        if waitingtofinish && srv.channels.iter().all(|c| c.is_null()) {
            done = true;
        }
    }

    // quit
    let _ = outputushort;
    drop(audio);
}
