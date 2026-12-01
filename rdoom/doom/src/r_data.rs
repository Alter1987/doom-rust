//! r_data.c: preparation of data for rendering, generation of lookups,
//! caching, retrieval by name.

use crate::*;
use core::ffi::c_void;
use core::mem::size_of;
use core::ptr::null_mut;

// Graphics. DOOM graphics for walls and sprites is stored in vertical runs
// of opaque pixels (posts). A column is composed of zero or more posts, a
// patch or sprite is composed of zero or more columns.

/// Each texture is composed of one or more patches, with patches being
/// lumps stored in the WAD. The lumps are referenced by number, and patched
/// into the rectangular texture space using origin and possibly other
/// attributes.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct texpatch_t {
    /// Block origin (allways UL), which has allready accounted for the
    /// internal origin of the patch.
    pub originx: i32,
    pub originy: i32,
    pub patch: i32,
}

/// A maptexturedef_t describes a rectangular texture, which is composed of
/// one or more mappatch_t structures that arrange graphic patches.
#[repr(C)]
pub struct texture_t {
    /// Keep name for switch changing, etc.
    pub name: [u8; 8],
    pub width: i16,
    pub height: i16,
    /// All the patches[patchcount] are drawn back to front into the cached
    /// texture.
    pub patchcount: i16,
    pub patches: [texpatch_t; 1],
}

// On-disk maptexture_t / mappatch_t layout (TEXTURE1/2 lumps):
//   maptexture_t: name[8] @0, masked(int) @8, width @12, height @14,
//                 columndirectory(4 bytes, obsolete) @16, patchcount @20,
//                 patches @22
//   mappatch_t:   originx @0, originy @2, patch @4, stepdir @6, colormap @8
const MAPTEX_PATCHES: usize = 22;
const MAPPATCH_SIZE: usize = 10;

#[inline]
unsafe fn rd16(p: *const u8) -> i16 {
    (p as *const i16).read_unaligned()
}
#[inline]
unsafe fn rd32(p: *const u8) -> i32 {
    (p as *const i32).read_unaligned()
}

pub static mut firstflat: i32 = 0;
pub static mut lastflat: i32 = 0;
pub static mut numflats: i32 = 0;

pub static mut firstpatch: i32 = 0;
pub static mut lastpatch: i32 = 0;
pub static mut numpatches: i32 = 0;

pub static mut firstspritelump: i32 = 0;
pub static mut lastspritelump: i32 = 0;
pub static mut numspritelumps: i32 = 0;

pub static mut numtextures: i32 = 0;
pub static mut textures: *mut *mut texture_t = null_mut();

pub static mut texturewidthmask: *mut i32 = null_mut();
/// needed for texture pegging
pub static mut textureheight: *mut fixed_t = null_mut();
pub static mut texturecompositesize: *mut i32 = null_mut();
pub static mut texturecolumnlump: *mut *mut i16 = null_mut();
pub static mut texturecolumnofs: *mut *mut u16 = null_mut();
pub static mut texturecomposite: *mut *mut u8 = null_mut();

/// for global animation
pub static mut flattranslation: *mut i32 = null_mut();
pub static mut texturetranslation: *mut i32 = null_mut();

/// needed for pre rendering
pub static mut spritewidth: *mut fixed_t = null_mut();
pub static mut spriteoffset: *mut fixed_t = null_mut();
pub static mut spritetopoffset: *mut fixed_t = null_mut();

pub static mut colormaps: *mut lighttable_t = null_mut();

// MAPTEXTURE_T CACHING: When a texture is first needed, it counts the
// number of composite columns required in the texture and allocates space
// for a column directory and any new columns. The directory will simply
// point inside other patches if there is only one patch in a given column,
// but any columns with multiple patches will have new column_ts generated.

/// Clip and draw a column from a patch into a cached post.
pub unsafe fn R_DrawColumnInCache(mut patch: *mut column_t, cache: *mut u8, originy: i32, cacheheight: i32) {
    while (*patch).topdelta != 0xff {
        let source = (patch as *mut u8).add(3);
        let mut count = (*patch).length as i32;
        let mut position = originy + (*patch).topdelta as i32;

        if position < 0 {
            count += position;
            position = 0;
        }
        if position + count > cacheheight {
            count = cacheheight - position;
        }
        if count > 0 {
            memcpy(cache.add(position as usize), source, count as usize);
        }
        patch = (patch as *mut u8).add((*patch).length as usize + 4) as *mut column_t;
    }
}

/// Using the texture definition, the composite texture is created from the
/// patches, and each column is cached.
pub unsafe fn R_GenerateComposite(texnum: i32) {
    let t = texnum as usize;
    let texture = *textures.add(t);

    let block = Z_Malloc(*texturecompositesize.add(t), PU_STATIC, texturecomposite.add(t) as *mut c_void) as *mut u8;

    let collump = *texturecolumnlump.add(t);
    let colofs = *texturecolumnofs.add(t);

    // Composite the columns together.
    let patches = (*texture).patches.as_mut_ptr();
    for i in 0..(*texture).patchcount as usize {
        let patch = patches.add(i);
        let realpatch = W_CacheLumpNum((*patch).patch, PU_CACHE) as *mut patch_t;
        let x1 = (*patch).originx;
        let mut x2 = x1 + (*realpatch).width as i32;

        let mut x = if x1 < 0 { 0 } else { x1 };
        if x2 > (*texture).width as i32 {
            x2 = (*texture).width as i32;
        }

        while x < x2 {
            // Column does not have multiple patches?
            if *collump.add(x as usize) >= 0 {
                x += 1;
                continue;
            }
            let patchcol = (realpatch as *mut u8).add(patch_t::colofs(realpatch, x - x1) as usize) as *mut column_t;
            R_DrawColumnInCache(
                patchcol,
                block.add(*colofs.add(x as usize) as usize),
                (*patch).originy,
                (*texture).height as i32,
            );
            x += 1;
        }
    }

    // Now that the texture has been built in column cache, it is purgable
    // from zone memory.
    Z_ChangeTag(block, PU_CACHE);
}

pub unsafe fn R_GenerateLookup(texnum: i32) {
    let t = texnum as usize;
    let texture = *textures.add(t);

    // Composited texture not created yet.
    *texturecomposite.add(t) = null_mut();
    *texturecompositesize.add(t) = 0;

    let collump = *texturecolumnlump.add(t);
    let colofs = *texturecolumnofs.add(t);

    // Now count the number of columns that are covered by more than one
    // patch. Fill in the lump / offset, so columns with only a single patch
    // are all done.
    let width = (*texture).width as usize;
    let mut patchcount = vec![0u8; width];

    let patches = (*texture).patches.as_mut_ptr();
    for i in 0..(*texture).patchcount as usize {
        let patch = patches.add(i);
        let realpatch = W_CacheLumpNum((*patch).patch, PU_CACHE) as *mut patch_t;
        let x1 = (*patch).originx;
        let mut x2 = x1 + (*realpatch).width as i32;

        let mut x = if x1 < 0 { 0 } else { x1 };
        if x2 > width as i32 {
            x2 = width as i32;
        }
        while x < x2 {
            patchcount[x as usize] = patchcount[x as usize].wrapping_add(1);
            *collump.add(x as usize) = (*patch).patch as i16;
            *colofs.add(x as usize) = (patch_t::colofs(realpatch, x - x1) + 3) as u16;
            x += 1;
        }
    }

    for x in 0..width {
        if patchcount[x] == 0 {
            println!("R_GenerateLookup: column without a patch ({})", cstrn((*texture).name.as_ptr(), 8));
            return;
        }
        if patchcount[x] > 1 {
            // Use the cached block.
            *collump.add(x) = -1;
            *colofs.add(x) = *texturecompositesize.add(t) as u16;

            if *texturecompositesize.add(t) > 0x10000 - (*texture).height as i32 {
                I_Error!("R_GenerateLookup: texture {} is >64k", texnum);
            }
            *texturecompositesize.add(t) += (*texture).height as i32;
        }
    }
}

pub unsafe fn R_GetColumn(tex: i32, mut col: i32) -> *mut u8 {
    let t = tex as usize;
    col &= *texturewidthmask.add(t);
    let lump = *(*texturecolumnlump.add(t)).add(col as usize) as i32;
    let ofs = *(*texturecolumnofs.add(t)).add(col as usize) as usize;

    if lump > 0 {
        return (W_CacheLumpNum(lump, PU_CACHE) as *mut u8).add(ofs);
    }
    if (*texturecomposite.add(t)).is_null() {
        R_GenerateComposite(tex);
    }
    (*texturecomposite.add(t)).add(ofs)
}

/// Initializes the texture list with the textures from the world map.
pub unsafe fn R_InitTextures() {
    let mut name = [0u8; 9];

    // Load the patch names from pnames.lmp.
    let names = W_CacheLumpName(c!("PNAMES"), PU_STATIC) as *mut u8;
    let nummappatches = rd32(names);
    let name_p = names.add(4);
    let mut patchlookup = vec![0i32; nummappatches.max(0) as usize];

    for i in 0..nummappatches as usize {
        strncpy(name.as_mut_ptr(), name_p.add(i * 8), 8);
        patchlookup[i] = W_CheckNumForName(name.as_ptr());
    }
    Z_Free(names as *mut c_void);

    // Load the map texture definitions from textures.lmp.
    // The data is contained in one or two lumps, TEXTURE1 for shareware,
    // plus TEXTURE2 for commercial.
    let maptex1 = W_CacheLumpName(c!("TEXTURE1"), PU_STATIC) as *mut u8;
    let mut maptex = maptex1;
    let numtextures1 = rd32(maptex);
    let mut maxoff = W_LumpLength(W_GetNumForName(c!("TEXTURE1")));
    let mut directory = maptex.add(4);

    let (maptex2, numtextures2, maxoff2);
    if W_CheckNumForName(c!("TEXTURE2")) != -1 {
        maptex2 = W_CacheLumpName(c!("TEXTURE2"), PU_STATIC) as *mut u8;
        numtextures2 = rd32(maptex2);
        maxoff2 = W_LumpLength(W_GetNumForName(c!("TEXTURE2")));
    } else {
        maptex2 = null_mut();
        numtextures2 = 0;
        maxoff2 = 0;
    }
    numtextures = numtextures1 + numtextures2;

    let n = numtextures as usize;
    let ptrsz = size_of::<*mut u8>() as i32;
    textures = Z_Malloc(numtextures * ptrsz, PU_STATIC, null_mut()) as *mut *mut texture_t;
    texturecolumnlump = Z_Malloc(numtextures * ptrsz, PU_STATIC, null_mut()) as *mut *mut i16;
    texturecolumnofs = Z_Malloc(numtextures * ptrsz, PU_STATIC, null_mut()) as *mut *mut u16;
    texturecomposite = Z_Malloc(numtextures * ptrsz, PU_STATIC, null_mut()) as *mut *mut u8;
    texturecompositesize = Z_Malloc(numtextures * 4, PU_STATIC, null_mut()) as *mut i32;
    texturewidthmask = Z_Malloc(numtextures * 4, PU_STATIC, null_mut()) as *mut i32;
    textureheight = Z_Malloc(numtextures * 4, PU_STATIC, null_mut()) as *mut fixed_t;
    memset(texturecomposite, 0, n * ptrsz as usize);

    let mut totalwidth = 0;

    // Really complex printing shit...
    let temp1 = W_GetNumForName(c!("S_START")); // P_???????
    let temp2 = W_GetNumForName(c!("S_END")) - 1;
    let temp3 = ((temp2 - temp1 + 63) / 64) + ((numtextures + 63) / 64);
    print!("[");
    for _ in 0..temp3 {
        print!(" ");
    }
    print!("         ]");
    for _ in 0..temp3 {
        print!("\x08");
    }
    print!("\x08\x08\x08\x08\x08\x08\x08\x08\x08\x08");

    for i in 0..n {
        if i & 63 == 0 {
            print!(".");
        }

        if i as i32 == numtextures1 {
            // Start looking in second texture file.
            maptex = maptex2;
            maxoff = maxoff2;
            directory = maptex.add(4);
        }

        let offset = rd32(directory);
        directory = directory.add(4);

        if offset > maxoff {
            I_Error!("R_InitTextures: bad texture directory");
        }

        let mtexture = maptex.add(offset as usize);
        let patchcount = rd16(mtexture.add(20));

        let texture = Z_Malloc(
            (size_of::<texture_t>() + size_of::<texpatch_t>() * (patchcount as usize).saturating_sub(1)) as i32,
            PU_STATIC,
            null_mut(),
        ) as *mut texture_t;
        *textures.add(i) = texture;

        (*texture).width = rd16(mtexture.add(12));
        (*texture).height = rd16(mtexture.add(14));
        (*texture).patchcount = patchcount;

        memcpy((*texture).name.as_mut_ptr(), mtexture, 8);
        let mut mpatch = mtexture.add(MAPTEX_PATCHES);
        let patches = (*texture).patches.as_mut_ptr();

        for j in 0..patchcount as usize {
            let patch = patches.add(j);
            (*patch).originx = rd16(mpatch) as i32;
            (*patch).originy = rd16(mpatch.add(2)) as i32;
            (*patch).patch = patchlookup[rd16(mpatch.add(4)) as usize];
            if (*patch).patch == -1 {
                I_Error!("R_InitTextures: Missing patch in texture {}", cstrn((*texture).name.as_ptr(), 8));
            }
            mpatch = mpatch.add(MAPPATCH_SIZE);
        }
        let w = (*texture).width as i32;
        *texturecolumnlump.add(i) = Z_Malloc(w * 2, PU_STATIC, null_mut()) as *mut i16;
        *texturecolumnofs.add(i) = Z_Malloc(w * 2, PU_STATIC, null_mut()) as *mut u16;

        let mut j = 1;
        while j * 2 <= w {
            j <<= 1;
        }

        *texturewidthmask.add(i) = j - 1;
        *textureheight.add(i) = ((*texture).height as i32) << FRACBITS;

        totalwidth += w;
    }
    let _ = totalwidth;

    Z_Free(maptex1 as *mut c_void);
    if !maptex2.is_null() {
        Z_Free(maptex2 as *mut c_void);
    }

    // Precalculate whatever possible.
    for i in 0..numtextures {
        R_GenerateLookup(i);
    }

    // Create translation table for global animation.
    texturetranslation = Z_Malloc((numtextures + 1) * 4, PU_STATIC, null_mut()) as *mut i32;
    for i in 0..numtextures {
        *texturetranslation.add(i as usize) = i;
    }
}

pub unsafe fn R_InitFlats() {
    firstflat = W_GetNumForName(c!("F_START")) + 1;
    lastflat = W_GetNumForName(c!("F_END")) - 1;
    numflats = lastflat - firstflat + 1;

    // Create translation table for global animation.
    flattranslation = Z_Malloc((numflats + 1) * 4, PU_STATIC, null_mut()) as *mut i32;
    for i in 0..numflats {
        *flattranslation.add(i as usize) = i;
    }
}

/// Finds the width and hoffset of all sprites in the wad, so the sprite
/// does not need to be cached completely just for having the header info
/// ready during rendering.
pub unsafe fn R_InitSpriteLumps() {
    firstspritelump = W_GetNumForName(c!("S_START")) + 1;
    lastspritelump = W_GetNumForName(c!("S_END")) - 1;

    numspritelumps = lastspritelump - firstspritelump + 1;
    spritewidth = Z_Malloc(numspritelumps * 4, PU_STATIC, null_mut()) as *mut fixed_t;
    spriteoffset = Z_Malloc(numspritelumps * 4, PU_STATIC, null_mut()) as *mut fixed_t;
    spritetopoffset = Z_Malloc(numspritelumps * 4, PU_STATIC, null_mut()) as *mut fixed_t;

    for i in 0..numspritelumps as usize {
        if i & 63 == 0 {
            print!(".");
        }
        let patch = W_CacheLumpNum(firstspritelump + i as i32, PU_CACHE) as *mut patch_t;
        *spritewidth.add(i) = ((*patch).width as i32) << FRACBITS;
        *spriteoffset.add(i) = ((*patch).leftoffset as i32) << FRACBITS;
        *spritetopoffset.add(i) = ((*patch).topoffset as i32) << FRACBITS;
    }
}

pub unsafe fn R_InitColormaps() {
    // Load in the light tables, 256 byte align tables.
    let lump = W_GetNumForName(c!("COLORMAP"));
    let length = W_LumpLength(lump) + 255;
    let raw = Z_Malloc(length, PU_STATIC, null_mut()) as *mut u8;
    colormaps = ((raw as usize + 255) & !0xff) as *mut u8;
    W_ReadLump(lump, colormaps as *mut c_void);
}

/// Locates all the lumps that will be used by all views. Must be called
/// after W_Init.
pub unsafe fn R_InitData() {
    R_InitTextures();
    print!("\nInitTextures");
    R_InitFlats();
    print!("\nInitFlats");
    R_InitSpriteLumps();
    print!("\nInitSprites");
    R_InitColormaps();
    print!("\nInitColormaps");
}

/// Retrieval, get a flat number for a flat name.
pub unsafe fn R_FlatNumForName(name: *const u8) -> i32 {
    let i = W_CheckNumForName(name);
    if i == -1 {
        I_Error!("R_FlatNumForName: {} not found", cstrn(name, 8));
    }
    i - firstflat
}

/// Check whether texture is available. Filter out NoTexture indicator.
pub unsafe fn R_CheckTextureNumForName(name: *const u8) -> i32 {
    // "NoTexture" marker.
    if *name == b'-' {
        return 0;
    }
    for i in 0..numtextures {
        if strncasecmp((**textures.add(i as usize)).name.as_ptr(), name, 8) == 0 {
            return i;
        }
    }
    -1
}

/// Calls R_CheckTextureNumForName, aborts with error message.
pub unsafe fn R_TextureNumForName(name: *const u8) -> i32 {
    let i = R_CheckTextureNumForName(name);
    if i == -1 {
        I_Error!("R_TextureNumForName: {} not found", cstrn(name, 8));
    }
    i
}

pub static mut flatmemory: i32 = 0;
pub static mut texturememory: i32 = 0;
pub static mut spritememory: i32 = 0;

/// Preloads all relevant graphics for the level.
pub unsafe fn R_PrecacheLevel() {
    if demoplayback {
        return;
    }

    // Precache flats.
    let mut flatpresent = vec![0u8; numflats as usize];
    for i in 0..numsectors as usize {
        flatpresent[(*sectors.add(i)).floorpic as usize] = 1;
        flatpresent[(*sectors.add(i)).ceilingpic as usize] = 1;
    }

    flatmemory = 0;
    for i in 0..numflats {
        if flatpresent[i as usize] != 0 {
            let lump = firstflat + i;
            flatmemory += (*lumpinfo.add(lump as usize)).size;
            W_CacheLumpNum(lump, PU_CACHE);
        }
    }

    // Precache textures.
    let mut texturepresent = vec![0u8; numtextures as usize];
    for i in 0..numsides as usize {
        let s = &*sides.add(i);
        texturepresent[s.toptexture as usize] = 1;
        texturepresent[s.midtexture as usize] = 1;
        texturepresent[s.bottomtexture as usize] = 1;
    }

    // Sky texture is always present. Note that F_SKY1 is the name used to
    // indicate a sky floor/ceiling as a flat, while the sky texture is
    // stored like a wall texture, with an episode dependend name.
    texturepresent[skytexture as usize] = 1;

    texturememory = 0;
    for i in 0..numtextures as usize {
        if texturepresent[i] == 0 {
            continue;
        }
        let texture = *textures.add(i);
        let patches = (*texture).patches.as_ptr();
        for j in 0..(*texture).patchcount as usize {
            let lump = (*patches.add(j)).patch;
            texturememory += (*lumpinfo.add(lump as usize)).size;
            W_CacheLumpNum(lump, PU_CACHE);
        }
    }

    // Precache sprites.
    let mut spritepresent = vec![0u8; numsprites as usize];
    let cap = &raw mut thinkercap;
    let mut th = thinkercap.next;
    while th != cap {
        if is_mobj_thinker(th) {
            spritepresent[(*(th as *mut mobj_t)).sprite as usize] = 1;
        }
        th = (*th).next;
    }

    spritememory = 0;
    for i in 0..numsprites as usize {
        if spritepresent[i] == 0 {
            continue;
        }
        let sd = &*sprites.add(i);
        for j in 0..sd.numframes as usize {
            let sf = &*sd.spriteframes.add(j);
            for k in 0..8 {
                let lump = firstspritelump + sf.lump[k] as i32;
                spritememory += (*lumpinfo.add(lump as usize)).size;
                W_CacheLumpNum(lump, PU_CACHE);
            }
        }
    }
}
