//! w_wad.c: WAD file I/O, lump directory and lump cache.

use crate::*;
use core::ffi::c_void;
use core::mem::size_of;
use core::ptr::null_mut;
use std::fs::File;
use std::io::{Read, Seek, SeekFrom};

pub static mut lumpinfo: *mut lumpinfo_t = null_mut();
pub static mut numlumps: i32 = 0;
pub static mut lumpcache: *mut *mut c_void = null_mut();

/// Open WAD handles; `lumpinfo_t::handle` indexes into this.
static mut wadfiles: Vec<File> = Vec::new();

static mut reloadlump: i32 = 0;
static mut reloadname: Option<String> = None;

fn ExtractFileBase(path: &str, dest: &mut [u8; 8]) {
    let base = path.rsplit(['\\', '/']).next().unwrap_or(path);
    *dest = [0; 8];
    for (length, ch) in base.bytes().take_while(|&c| c != b'.').enumerate() {
        if length + 1 == 9 {
            unsafe { I_Error!("Filename base of {} >8 chars", path) };
        }
        dest[length] = ch.to_ascii_uppercase();
    }
}

fn read_struct<T: Copy>(f: &mut File) -> std::io::Result<T> {
    let mut buf = vec![0u8; size_of::<T>()];
    f.read_exact(&mut buf)?;
    Ok(unsafe { (buf.as_ptr() as *const T).read_unaligned() })
}

fn read_dir(f: &mut File, ofs: i32, count: i32) -> Vec<filelump_t> {
    let mut v = Vec::with_capacity(count.max(0) as usize);
    if f.seek(SeekFrom::Start(ofs as u64)).is_err() {
        return v;
    }
    for _ in 0..count {
        match read_struct::<filelump_t>(f) {
            Ok(l) => v.push(l),
            Err(_) => break,
        }
    }
    v
}

pub unsafe fn W_AddFile(filename: &str) {
    let mut filename = filename;
    // handle reload indicator.
    if let Some(rest) = filename.strip_prefix('~') {
        filename = rest;
        reloadname = Some(filename.to_string());
        reloadlump = numlumps;
    }
    let mut file = match File::open(filename) {
        Ok(f) => f,
        Err(_) => {
            println!(" couldn't open {}", filename);
            return;
        }
    };
    println!(" adding {}", filename);
    let startlump = numlumps;

    let fileinfo: Vec<filelump_t> = if !filename.to_ascii_lowercase().ends_with("wad") {
        // single lump file
        let mut name = [0u8; 8];
        ExtractFileBase(filename, &mut name);
        let size = file.metadata().map(|m| m.len() as i32).unwrap_or(0);
        vec![filelump_t { filepos: 0, size, name }]
    } else {
        // WAD file
        let header: wadinfo_t = match read_struct(&mut file) {
            Ok(h) => h,
            Err(_) => {
                I_Error!("Wad file {} doesn't have IWAD or PWAD id\n", filename);
            }
        };
        if &header.identification != b"IWAD" && &header.identification != b"PWAD" {
            I_Error!("Wad file {} doesn't have IWAD or PWAD id\n", filename);
        }
        read_dir(&mut file, header.infotableofs, header.numlumps)
    };
    numlumps += fileinfo.len() as i32;

    lumpinfo = realloc(lumpinfo as *mut u8, numlumps as usize * size_of::<lumpinfo_t>()) as *mut lumpinfo_t;
    if lumpinfo.is_null() {
        I_Error!("Couldn't realloc lumpinfo");
    }

    let storehandle = if reloadname.is_some() {
        -1
    } else {
        wadfiles.push(file);
        wadfiles.len() as i32 - 1
    };
    for (k, fi) in fileinfo.iter().enumerate() {
        let lump_p = lumpinfo.add(startlump as usize + k);
        (*lump_p).handle = storehandle;
        (*lump_p).position = fi.filepos;
        (*lump_p).size = fi.size;
        let name = fi.name;
        strncpy((*lump_p).name.as_mut_ptr(), name.as_ptr(), 8);
    }
}

/// Flushes any of the reloadable lumps in memory and reloads the directory.
pub unsafe fn W_Reload() {
    let Some(name) = reloadname.clone() else { return };
    let mut file = match File::open(&name) {
        Ok(f) => f,
        Err(_) => I_Error!("W_Reload: couldn't open {}", name),
    };
    let header: wadinfo_t = read_struct(&mut file).unwrap_or(wadinfo_t {
        identification: [0; 4],
        numlumps: 0,
        infotableofs: 0,
    });
    let fileinfo = read_dir(&mut file, header.infotableofs, header.numlumps);
    for (k, fi) in fileinfo.iter().enumerate() {
        let i = reloadlump as usize + k;
        if !(*lumpcache.add(i)).is_null() {
            Z_Free(*lumpcache.add(i));
        }
        let lump_p = lumpinfo.add(i);
        (*lump_p).position = fi.filepos;
        (*lump_p).size = fi.size;
    }
}

/// All files are optional, but at least one file must be found.
pub unsafe fn W_InitMultipleFiles(filenames: &[String]) {
    numlumps = 0;
    lumpinfo = malloc(1) as *mut lumpinfo_t;
    for f in filenames {
        W_AddFile(f);
    }
    if numlumps == 0 {
        I_Error!("W_InitFiles: no files found");
    }
    let size = numlumps as usize * size_of::<*mut c_void>();
    lumpcache = malloc(size) as *mut *mut c_void;
    if lumpcache.is_null() {
        I_Error!("Couldn't allocate lumpcache");
    }
    memset(lumpcache, 0, size);
}

pub unsafe fn W_InitFile(filename: &str) {
    W_InitMultipleFiles(&[filename.to_string()]);
}

pub unsafe fn W_NumLumps() -> i32 {
    numlumps
}

/// Returns -1 if name not found.
pub unsafe fn W_CheckNumForName(name: *const u8) -> i32 {
    let mut name8 = [0u8; 9];
    strncpy(name8.as_mut_ptr(), name, 8);
    name8[8] = 0;
    strupr(name8.as_mut_ptr());
    let v1 = i32::from_ne_bytes([name8[0], name8[1], name8[2], name8[3]]);
    let v2 = i32::from_ne_bytes([name8[4], name8[5], name8[6], name8[7]]);

    // scan backwards so patch lump files take precedence
    let mut i = numlumps;
    while i > 0 {
        i -= 1;
        let n = &(*lumpinfo.add(i as usize)).name;
        if i32::from_ne_bytes([n[0], n[1], n[2], n[3]]) == v1
            && i32::from_ne_bytes([n[4], n[5], n[6], n[7]]) == v2
        {
            return i;
        }
    }
    -1
}

/// Calls W_CheckNumForName, but bombs out if not found.
pub unsafe fn W_GetNumForName(name: *const u8) -> i32 {
    let i = W_CheckNumForName(name);
    if i == -1 {
        I_Error!("W_GetNumForName: {} not found!", cstrn(name, 8));
    }
    i
}

pub unsafe fn W_LumpLength(lump: i32) -> i32 {
    if lump >= numlumps {
        I_Error!("W_LumpLength: {} >= numlumps", lump);
    }
    (*lumpinfo.add(lump as usize)).size
}

/// Loads the lump into the given buffer, which must be >= W_LumpLength().
pub unsafe fn W_ReadLump(lump: i32, dest: *mut c_void) {
    if lump >= numlumps {
        I_Error!("W_ReadLump: {} >= numlumps", lump);
    }
    let l = lumpinfo.add(lump as usize);
    let mut tmp;
    let file: &mut File = if (*l).handle == -1 {
        let name = reloadname.clone().unwrap_or_default();
        tmp = match File::open(&name) {
            Ok(f) => f,
            Err(_) => I_Error!("W_ReadLump: couldn't open {}", name),
        };
        &mut tmp
    } else {
        &mut (*(&raw mut wadfiles))[(*l).handle as usize]
    };
    let size = (*l).size as usize;
    let buf = core::slice::from_raw_parts_mut(dest as *mut u8, size);
    let mut c = 0usize;
    if file.seek(SeekFrom::Start((*l).position as u64)).is_ok() {
        while c < size {
            match file.read(&mut buf[c..]) {
                Ok(0) | Err(_) => break,
                Ok(n) => c += n,
            }
        }
    }
    if c < size {
        I_Error!("W_ReadLump: only read {} of {} on lump {}", c, size, lump);
    }
}

pub unsafe fn W_CacheLumpNum(lump: i32, tag: i32) -> *mut c_void {
    if lump as u32 >= numlumps as u32 {
        I_Error!("W_CacheLumpNum: {} >= numlumps", lump);
    }
    let slot = lumpcache.add(lump as usize);
    if (*slot).is_null() {
        // read the lump in
        Z_Malloc(W_LumpLength(lump), tag, slot as *mut c_void);
        W_ReadLump(lump, *slot);
    } else {
        Z_ChangeTag(*slot, tag);
    }
    *slot
}

pub unsafe fn W_CacheLumpName(name: *const u8, tag: i32) -> *mut c_void {
    W_CacheLumpNum(W_GetNumForName(name), tag)
}

/// Lump name as a NUL-terminated pointer (lumpinfo names may fill 8 chars,
/// so callers that need a terminator should copy first).
pub unsafe fn W_LumpName(lump: i32) -> *mut u8 {
    (*lumpinfo.add(lump as usize)).name.as_mut_ptr()
}

static mut profile_info: Vec<[u8; 10]> = Vec::new();
static mut profilecount: usize = 0;

pub unsafe fn W_Profile() {
    use std::io::Write;
    let info = &mut *(&raw mut profile_info);
    info.resize(numlumps as usize, [b' '; 10]);
    for i in 0..numlumps as usize {
        let ptr = *lumpcache.add(i);
        if ptr.is_null() {
            continue;
        }
        let ch = if Z_BlockTag(ptr) < PU_PURGELEVEL { b'S' } else { b'P' };
        if profilecount < 10 {
            info[i][profilecount] = ch;
        }
    }
    profilecount += 1;
    let Ok(mut f) = File::create("waddump.txt") else { return };
    for i in 0..numlumps as usize {
        let mut name = [b' '; 8];
        for (j, &c) in (*lumpinfo.add(i)).name.iter().enumerate() {
            if c == 0 {
                break;
            }
            name[j] = c;
        }
        let _ = write!(f, "{} ", String::from_utf8_lossy(&name));
        for j in 0..profilecount.min(10) {
            let _ = write!(f, "    {}", info[i][j] as char);
        }
        let _ = writeln!(f);
    }
}
