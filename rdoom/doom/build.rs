//! Embeds res/rdoom.ico in rdoom.exe. Writes the Win32 .res file directly, so
//! no resource compiler or extra crate is needed (MSVC link.exe reads .res).

use std::{env, fs, path::Path};

fn resource(out: &mut Vec<u8>, kind: u16, id: u16, data: &[u8]) {
    out.extend((data.len() as u32).to_le_bytes());
    out.extend(32u32.to_le_bytes()); // header size
    for v in [0xffff, kind, 0xffff, id] {
        out.extend(v.to_le_bytes());
    }
    out.extend(0u32.to_le_bytes()); // data version
    out.extend(0x1010u16.to_le_bytes()); // memory flags
    out.extend(0x0409u16.to_le_bytes()); // language
    out.extend([0; 8]); // version, characteristics
    out.extend(data);
    while out.len() % 4 != 0 {
        out.push(0);
    }
}

fn main() {
    println!("cargo:rerun-if-changed=res/rdoom.ico");
    println!("cargo:rerun-if-changed=build.rs");
    if env::var("CARGO_CFG_TARGET_ENV").as_deref() != Ok("msvc") {
        return;
    }

    let ico = fs::read("res/rdoom.ico").expect("res/rdoom.ico");
    let u32_at = |o: usize| u32::from_le_bytes(ico[o..o + 4].try_into().unwrap()) as usize;
    let count = u16::from_le_bytes([ico[4], ico[5]]);

    let mut res = Vec::new();
    // every .res starts with an empty entry
    res.extend([0, 0, 0, 0, 0x20, 0, 0, 0, 0xff, 0xff, 0, 0, 0xff, 0xff, 0, 0]);
    res.extend([0; 16]);

    let mut group = ico[..6].to_vec();
    for i in 0..count {
        let e = 6 + 16 * i as usize;
        let (len, off) = (u32_at(e + 8), u32_at(e + 12));
        resource(&mut res, 3, i + 1, &ico[off..off + len]); // RT_ICON
        group.extend(&ico[e..e + 12]);
        group.extend((i + 1).to_le_bytes());
    }
    resource(&mut res, 14, 1, &group); // RT_GROUP_ICON

    let path = Path::new(&env::var("OUT_DIR").unwrap()).join("rdoom.res");
    fs::write(&path, res).unwrap();
    println!("cargo:rustc-link-arg-bins={}", path.display());
}
