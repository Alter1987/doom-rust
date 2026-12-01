//! r_things.c: refresh of things, i.e. objects represented by sprites.

use crate::*;
use core::ptr::null_mut;

const MINZ: i32 = FRACUNIT * 4;
const BASEYCENTER: i32 = 100;

/// constant arrays used for psprite clipping and initializing clipping
pub static mut negonearray: [i16; SCREENWIDTH as usize] = [0; SCREENWIDTH as usize];
pub static mut screenheightarray: [i16; SCREENWIDTH as usize] = [0; SCREENWIDTH as usize];

// INITIALIZATION FUNCTIONS

/// variables used to look up and range check thing_t sprites patches
pub static mut sprites: *mut spritedef_t = null_mut();
pub static mut numsprites: i32 = 0;

pub static mut sprtemp: [spriteframe_t; 29] = [zeroed(); 29];
pub static mut maxframe: i32 = 0;
pub static mut spritename: *const u8 = core::ptr::null();

pub static mut pspritescale: fixed_t = 0;
pub static mut pspriteiscale: fixed_t = 0;

pub static mut spritelights: *mut *mut lighttable_t = null_mut();

/// Local function for R_InitSprites.
pub unsafe fn R_InstallSpriteLump(lump: i32, frame: u32, mut rotation: u32, flipped: boolean) {
    if frame >= 29 || rotation > 8 {
        I_Error!("R_InstallSpriteLump: Bad frame characters in lump {}", lump);
    }

    if frame as i32 > maxframe {
        maxframe = frame as i32;
    }

    let st = &mut sprtemp[frame as usize];
    let fch = (b'A' + frame as u8) as char;

    if rotation == 0 {
        // the lump should be used for all rotations
        if st.rotate == 0 {
            I_Error!("R_InitSprites: Sprite {} frame {} has multip rot=0 lump", cstrn(spritename, 4), fch);
        }
        if st.rotate == 1 {
            I_Error!(
                "R_InitSprites: Sprite {} frame {} has rotations and a rot=0 lump",
                cstrn(spritename, 4),
                fch
            );
        }
        st.rotate = 0;
        for r in 0..8 {
            st.lump[r] = (lump - firstspritelump) as i16;
            st.flip[r] = flipped as u8;
        }
        return;
    }

    // the lump is only used for one rotation
    if st.rotate == 0 {
        I_Error!(
            "R_InitSprites: Sprite {} frame {} has rotations and a rot=0 lump",
            cstrn(spritename, 4),
            fch
        );
    }
    st.rotate = 1;

    // make 0 based
    rotation -= 1;
    if st.lump[rotation as usize] != -1 {
        I_Error!(
            "R_InitSprites: Sprite {} : {} : {} has two lumps mapped to it",
            cstrn(spritename, 4),
            fch,
            (b'1' + rotation as u8) as char
        );
    }

    st.lump[rotation as usize] = (lump - firstspritelump) as i16;
    st.flip[rotation as usize] = flipped as u8;
}

/// Pass a null terminated list of sprite names (4 chars exactly) to be
/// used. Builds the sprite rotation matrixes to account for horizontally
/// flipped sprites. Will report an error if the lumps are inconsistant.
/// Only called at startup.
///
/// Sprite lump names are 4 characters for the actor, a letter for the
/// frame, and a number for the rotation. A sprite that is flippable will
/// have an additional letter/number appended. The rotation character can
/// be 0 to signify no rotations.
pub unsafe fn R_InitSpriteDefs(namelist: *mut *const u8) {
    // count the number of sprite names (the Rust table has no trailing NULL)
    numsprites = NUMSPRITES;
    if numsprites == 0 {
        return;
    }

    sprites = Z_Malloc(numsprites * core::mem::size_of::<spritedef_t>() as i32, PU_STATIC, null_mut()) as *mut spritedef_t;

    let start = firstspritelump - 1;
    let end = lastspritelump + 1;

    // scan all the lump names for each of the names, noting the highest
    // frame letter. Just compare 4 characters as ints
    for i in 0..numsprites as usize {
        spritename = *namelist.add(i);
        memset(sprtemp.as_mut_ptr(), 0xff, core::mem::size_of_val(&*(&raw const sprtemp)));

        maxframe = -1;
        let intname = (spritename as *const i32).read_unaligned();

        // scan the lumps, filling in the frames for whatever is found
        for l in (start + 1)..end {
            let li = &*lumpinfo.add(l as usize);
            let lname = li.name;
            if i32::from_ne_bytes([lname[0], lname[1], lname[2], lname[3]]) == intname {
                let frame = lname[4] as i32 - b'A' as i32;
                let rotation = lname[5] as i32 - b'0' as i32;

                let patched = if modifiedgame { W_GetNumForName(lname.as_ptr()) } else { l };

                R_InstallSpriteLump(patched, frame as u32, rotation as u32, false);

                if lname[6] != 0 {
                    let frame = lname[6] as i32 - b'A' as i32;
                    let rotation = lname[7] as i32 - b'0' as i32;
                    R_InstallSpriteLump(l, frame as u32, rotation as u32, true);
                }
            }
        }

        // check the frames that were found for completeness
        if maxframe == -1 {
            (*sprites.add(i)).numframes = 0;
            continue;
        }

        maxframe += 1;

        for frame in 0..maxframe as usize {
            match sprtemp[frame].rotate {
                -1 => {
                    // no rotations were found for that frame at all
                    I_Error!(
                        "R_InitSprites: No patches found for {} frame {}",
                        cstrn(spritename, 4),
                        (frame as u8 + b'A') as char
                    );
                }
                0 => {
                    // only the first rotation is needed
                }
                1 => {
                    // must have all 8 frames
                    for rotation in 0..8 {
                        if sprtemp[frame].lump[rotation] == -1 {
                            I_Error!(
                                "R_InitSprites: Sprite {} frame {} is missing rotations",
                                cstrn(spritename, 4),
                                (frame as u8 + b'A') as char
                            );
                        }
                    }
                }
                _ => {}
            }
        }

        // allocate space for the frames present and copy sprtemp to it
        let sd = sprites.add(i);
        (*sd).numframes = maxframe;
        (*sd).spriteframes = Z_Malloc(
            maxframe * core::mem::size_of::<spriteframe_t>() as i32,
            PU_STATIC,
            null_mut(),
        ) as *mut spriteframe_t;
        memcpy(
            (*sd).spriteframes,
            sprtemp.as_ptr(),
            maxframe as usize * core::mem::size_of::<spriteframe_t>(),
        );
    }
}

// GAME FUNCTIONS
pub static mut vissprites: [vissprite_t; MAXVISSPRITES] = [zeroed(); MAXVISSPRITES];
pub static mut vissprite_p: *mut vissprite_t = null_mut();
pub static mut newvissprite: i32 = 0;

/// Called at program start.
pub unsafe fn R_InitSprites(namelist: *mut *const u8) {
    for i in 0..SCREENWIDTH as usize {
        negonearray[i] = -1;
    }
    R_InitSpriteDefs(namelist);
}

/// Called at frame start.
pub unsafe fn R_ClearSprites() {
    vissprite_p = &raw mut vissprites[0];
}

pub static mut overflowsprite: vissprite_t = zeroed();

pub unsafe fn R_NewVisSprite() -> *mut vissprite_t {
    if vissprite_p == (&raw mut vissprites[0]).add(MAXVISSPRITES) {
        return &raw mut overflowsprite;
    }
    vissprite_p = vissprite_p.add(1);
    vissprite_p.sub(1)
}

/// Used for sprites and masked mid textures. Masked means: partly
/// transparent, i.e. stored in posts/runs of opaque pixels.
pub static mut mfloorclip: *mut i16 = null_mut();
pub static mut mceilingclip: *mut i16 = null_mut();
pub static mut spryscale: fixed_t = 0;
pub static mut sprtopscreen: fixed_t = 0;

pub unsafe fn R_DrawMaskedColumn(mut column: *mut column_t) {
    let basetexturemid = dc_texturemid;

    while (*column).topdelta != 0xff {
        // calculate unclipped screen coordinates for post
        let topscreen = sprtopscreen + spryscale * (*column).topdelta as i32;
        let bottomscreen = topscreen + spryscale * (*column).length as i32;

        dc_yl = (topscreen + FRACUNIT - 1) >> FRACBITS;
        dc_yh = (bottomscreen - 1) >> FRACBITS;

        let fc = *mfloorclip.offset(dc_x as isize) as i32;
        let cc = *mceilingclip.offset(dc_x as isize) as i32;
        if dc_yh >= fc {
            dc_yh = fc - 1;
        }
        if dc_yl <= cc {
            dc_yl = cc + 1;
        }

        if dc_yl <= dc_yh {
            dc_source = (column as *mut u8).add(3);
            dc_texturemid = basetexturemid - (((*column).topdelta as i32) << FRACBITS);
            // Drawn by either R_DrawColumn or (SHADOW) R_DrawFuzzColumn.
            colfunc();
        }
        column = (column as *mut u8).add((*column).length as usize + 4) as *mut column_t;
    }
    dc_texturemid = basetexturemid;
}

/// mfloorclip and mceilingclip should also be set.
pub unsafe fn R_DrawVisSprite(vis: *mut vissprite_t, _x1: i32, _x2: i32) {
    let patch = W_CacheLumpNum((*vis).patch + firstspritelump, PU_CACHE) as *mut patch_t;

    dc_colormap = (*vis).colormap;

    if dc_colormap.is_null() {
        // NULL colormap = shadow draw
        colfunc = fuzzcolfunc;
    } else if (*vis).mobjflags & MF_TRANSLATION != 0 {
        colfunc = R_DrawTranslatedColumn;
        dc_translation = translationtables
            .offset(-256)
            .add((((*vis).mobjflags & MF_TRANSLATION) >> (MF_TRANSSHIFT - 8)) as usize);
    }

    dc_iscale = abs((*vis).xiscale) >> detailshift;
    dc_texturemid = (*vis).texturemid;
    let mut frac = (*vis).startfrac;
    spryscale = (*vis).scale;
    sprtopscreen = centeryfrac - FixedMul(dc_texturemid, spryscale);

    let width = (*patch).width as i32;
    dc_x = (*vis).x1;
    while dc_x <= (*vis).x2 {
        let texturecolumn = frac >> FRACBITS;
        if texturecolumn < 0 || texturecolumn >= width {
            I_Error!("R_DrawSpriteRange: bad texturecolumn");
        }
        let column = (patch as *mut u8).add(patch_t::colofs(patch, texturecolumn) as usize) as *mut column_t;
        R_DrawMaskedColumn(column);
        dc_x += 1;
        frac += (*vis).xiscale;
    }

    colfunc = basecolfunc;
}

/// Generates a vissprite for a thing if it might be visible.
pub unsafe fn R_ProjectSprite(thing: *mut mobj_t) {
    // transform the origin point
    let tr_x = (*thing).x - viewx;
    let tr_y = (*thing).y - viewy;

    let mut gxt = FixedMul(tr_x, viewcos);
    let mut gyt = -FixedMul(tr_y, viewsin);

    let tz = gxt - gyt;

    // thing is behind view plane?
    if tz < MINZ {
        return;
    }

    let xscale = FixedDiv(projection, tz);

    gxt = -FixedMul(tr_x, viewsin);
    gyt = FixedMul(tr_y, viewcos);
    let mut tx = -(gyt + gxt);

    // too far off the side?
    if abs(tx) > (tz << 2) {
        return;
    }

    // decide which patch to use for sprite relative to player
    if (*thing).sprite as u32 >= numsprites as u32 {
        I_Error!("R_ProjectSprite: invalid sprite number {} ", (*thing).sprite);
    }
    let sprdef = sprites.add((*thing).sprite as usize);
    if ((*thing).frame & FF_FRAMEMASK) >= (*sprdef).numframes {
        I_Error!("R_ProjectSprite: invalid sprite frame {} : {} ", (*thing).sprite, (*thing).frame);
    }
    let sprframe = (*sprdef).spriteframes.add(((*thing).frame & FF_FRAMEMASK) as usize);

    let (lump, flip);
    if (*sprframe).rotate != 0 {
        // choose a different rotation based on player view
        let ang = R_PointToAngle((*thing).x, (*thing).y);
        let rot = (ang.wrapping_sub((*thing).angle).wrapping_add((ANG45 / 2).wrapping_mul(9))) >> 29;
        lump = (*sprframe).lump[rot as usize] as i32;
        flip = (*sprframe).flip[rot as usize] != 0;
    } else {
        // use single rotation for all views
        lump = (*sprframe).lump[0] as i32;
        flip = (*sprframe).flip[0] != 0;
    }

    // calculate edges of the shape
    tx -= *spriteoffset.add(lump as usize);
    let x1 = (centerxfrac + FixedMul(tx, xscale)) >> FRACBITS;

    // off the right side?
    if x1 > viewwidth {
        return;
    }

    tx += *spritewidth.add(lump as usize);
    let x2 = ((centerxfrac + FixedMul(tx, xscale)) >> FRACBITS) - 1;

    // off the left side
    if x2 < 0 {
        return;
    }

    // store information in a vissprite
    let vis = R_NewVisSprite();
    (*vis).mobjflags = (*thing).flags;
    (*vis).scale = xscale << detailshift;
    (*vis).gx = (*thing).x;
    (*vis).gy = (*thing).y;
    (*vis).gz = (*thing).z;
    (*vis).gzt = (*thing).z + *spritetopoffset.add(lump as usize);
    (*vis).texturemid = (*vis).gzt - viewz;
    (*vis).x1 = if x1 < 0 { 0 } else { x1 };
    (*vis).x2 = if x2 >= viewwidth { viewwidth - 1 } else { x2 };
    let iscale = FixedDiv(FRACUNIT, xscale);

    if flip {
        (*vis).startfrac = *spritewidth.add(lump as usize) - 1;
        (*vis).xiscale = -iscale;
    } else {
        (*vis).startfrac = 0;
        (*vis).xiscale = iscale;
    }

    if (*vis).x1 > x1 {
        (*vis).startfrac += (*vis).xiscale * ((*vis).x1 - x1);
    }
    (*vis).patch = lump;

    // get light level
    if (*thing).flags & MF_SHADOW != 0 {
        // shadow draw
        (*vis).colormap = null_mut();
    } else if !fixedcolormap.is_null() {
        // fixed map
        (*vis).colormap = fixedcolormap;
    } else if (*thing).frame & FF_FULLBRIGHT != 0 {
        // full bright
        (*vis).colormap = colormaps;
    } else {
        // diminished light
        let mut index = xscale >> (LIGHTSCALESHIFT - detailshift);
        if index >= MAXLIGHTSCALE as i32 {
            index = MAXLIGHTSCALE as i32 - 1;
        }
        (*vis).colormap = *spritelights.add(index as usize);
    }
}

#[inline]
unsafe fn set_spritelights(lightnum: i32) {
    let l = lightnum.clamp(0, LIGHTLEVELS as i32 - 1) as usize;
    spritelights = scalelight[l].as_mut_ptr();
}

/// During BSP traversal, this adds sprites by sector.
pub unsafe fn R_AddSprites(sec: *mut sector_t) {
    // BSP is traversed by subsector. A sector might have been split into
    // several subsectors during BSP building. Thus we check whether its
    // already added.
    if (*sec).validcount == validcount {
        return;
    }

    // Well, now it will be done.
    (*sec).validcount = validcount;

    let lightnum = ((*sec).lightlevel as i32 >> LIGHTSEGSHIFT) + extralight;
    set_spritelights(lightnum);

    // Handle all things in sector.
    let mut thing = (*sec).thinglist;
    while !thing.is_null() {
        R_ProjectSprite(thing);
        thing = (*thing).snext;
    }
}

pub unsafe fn R_DrawPSprite(psp: *mut pspdef_t) {
    let st = (*psp).state;
    // decide which patch to use
    if (*st).sprite as u32 >= numsprites as u32 {
        I_Error!("R_ProjectSprite: invalid sprite number {} ", (*st).sprite);
    }
    let sprdef = sprites.add((*st).sprite as usize);
    if ((*st).frame & FF_FRAMEMASK) >= (*sprdef).numframes {
        I_Error!("R_ProjectSprite: invalid sprite frame {} : {} ", (*st).sprite, (*st).frame);
    }
    let sprframe = (*sprdef).spriteframes.add(((*st).frame & FF_FRAMEMASK) as usize);

    let lump = (*sprframe).lump[0] as i32;
    let flip = (*sprframe).flip[0] != 0;

    // calculate edges of the shape
    let mut tx = (*psp).sx - 160 * FRACUNIT;

    tx -= *spriteoffset.add(lump as usize);
    let x1 = (centerxfrac + FixedMul(tx, pspritescale)) >> FRACBITS;

    // off the right side
    if x1 > viewwidth {
        return;
    }

    tx += *spritewidth.add(lump as usize);
    let x2 = ((centerxfrac + FixedMul(tx, pspritescale)) >> FRACBITS) - 1;

    // off the left side
    if x2 < 0 {
        return;
    }

    // store information in a vissprite
    let mut avis: vissprite_t = zeroed();
    let vis = &mut avis;
    vis.mobjflags = 0;
    vis.texturemid = (BASEYCENTER << FRACBITS) + FRACUNIT / 2 - ((*psp).sy - *spritetopoffset.add(lump as usize));
    vis.x1 = if x1 < 0 { 0 } else { x1 };
    vis.x2 = if x2 >= viewwidth { viewwidth - 1 } else { x2 };
    vis.scale = pspritescale << detailshift;

    if flip {
        vis.xiscale = -pspriteiscale;
        vis.startfrac = *spritewidth.add(lump as usize) - 1;
    } else {
        vis.xiscale = pspriteiscale;
        vis.startfrac = 0;
    }

    if vis.x1 > x1 {
        vis.startfrac += vis.xiscale * (vis.x1 - x1);
    }
    vis.patch = lump;

    let invis = (*viewplayer).powers[pw_invisibility as usize];
    if invis > 4 * 32 || invis & 8 != 0 {
        // shadow draw
        vis.colormap = null_mut();
    } else if !fixedcolormap.is_null() {
        // fixed color
        vis.colormap = fixedcolormap;
    } else if (*st).frame & FF_FULLBRIGHT != 0 {
        // full bright
        vis.colormap = colormaps;
    } else {
        // local light
        vis.colormap = *spritelights.add(MAXLIGHTSCALE - 1);
    }

    let (a, b) = (vis.x1, vis.x2);
    R_DrawVisSprite(vis, a, b);
}

pub unsafe fn R_DrawPlayerSprites() {
    // get light level
    let lightnum =
        ((*(*(*(*viewplayer).mo).subsector).sector).lightlevel as i32 >> LIGHTSEGSHIFT) + extralight;
    set_spritelights(lightnum);

    // clip to screen bounds
    mfloorclip = screenheightarray.as_mut_ptr();
    mceilingclip = negonearray.as_mut_ptr();

    // add all active psprites
    for i in 0..NUMPSPRITES {
        let psp = &raw mut (*viewplayer).psprites[i];
        if !(*psp).state.is_null() {
            R_DrawPSprite(psp);
        }
    }
}

pub static mut vsprsortedhead: vissprite_t = zeroed();

pub unsafe fn R_SortVisSprites() {
    let base = &raw mut vissprites[0];
    let count = vissprite_p.offset_from(base);

    let mut unsorted: vissprite_t = zeroed();
    let uns = &raw mut unsorted;
    unsorted.next = uns;
    unsorted.prev = uns;

    if count == 0 {
        return;
    }

    let mut ds = base;
    while ds < vissprite_p {
        (*ds).next = ds.add(1);
        (*ds).prev = ds.wrapping_sub(1);
        ds = ds.add(1);
    }

    (*base).prev = uns;
    (*uns).next = base;
    (*vissprite_p.sub(1)).next = uns;
    (*uns).prev = vissprite_p.sub(1);

    // pull the vissprites out by scale
    let head = &raw mut vsprsortedhead;
    (*head).next = head;
    (*head).prev = head;
    for _ in 0..count {
        let mut bestscale = MAXINT;
        let mut best = (*uns).next;
        let mut ds = (*uns).next;
        while ds != uns {
            if (*ds).scale < bestscale {
                bestscale = (*ds).scale;
                best = ds;
            }
            ds = (*ds).next;
        }
        (*(*best).next).prev = (*best).prev;
        (*(*best).prev).next = (*best).next;
        (*best).next = head;
        (*best).prev = (*head).prev;
        (*(*head).prev).next = best;
        (*head).prev = best;
    }
}

pub unsafe fn R_DrawSprite(spr: *mut vissprite_t) {
    let mut clipbot = [0i16; SCREENWIDTH as usize];
    let mut cliptop = [0i16; SCREENWIDTH as usize];

    for x in (*spr).x1..=(*spr).x2 {
        clipbot[x as usize] = -2;
        cliptop[x as usize] = -2;
    }

    // Scan drawsegs from end to start for obscuring segs.
    // The first drawseg that has a greater scale is the clip seg.
    let base = &raw mut drawsegs[0];
    let mut ds = ds_p.wrapping_sub(1);
    while ds >= base {
        let d = &*ds;
        // determine if the drawseg obscures the sprite
        if d.x1 > (*spr).x2 || d.x2 < (*spr).x1 || (d.silhouette == 0 && d.maskedtexturecol.is_null()) {
            // does not cover sprite
            ds = ds.wrapping_sub(1);
            continue;
        }

        let r1 = if d.x1 < (*spr).x1 { (*spr).x1 } else { d.x1 };
        let r2 = if d.x2 > (*spr).x2 { (*spr).x2 } else { d.x2 };

        let (lowscale, scale) = if d.scale1 > d.scale2 { (d.scale2, d.scale1) } else { (d.scale1, d.scale2) };

        if scale < (*spr).scale || (lowscale < (*spr).scale && R_PointOnSegSide((*spr).gx, (*spr).gy, d.curline) == 0)
        {
            // masked mid texture?
            if !d.maskedtexturecol.is_null() {
                R_RenderMaskedSegRange(ds, r1, r2);
            }
            // seg is behind sprite
            ds = ds.wrapping_sub(1);
            continue;
        }

        // clip this piece of the sprite
        let mut silhouette = d.silhouette;

        if (*spr).gz >= d.bsilheight {
            silhouette &= !SIL_BOTTOM;
        }
        if (*spr).gzt <= d.tsilheight {
            silhouette &= !SIL_TOP;
        }

        if silhouette == 1 {
            // bottom sil
            for x in r1..=r2 {
                if clipbot[x as usize] == -2 {
                    clipbot[x as usize] = *d.sprbottomclip.offset(x as isize);
                }
            }
        } else if silhouette == 2 {
            // top sil
            for x in r1..=r2 {
                if cliptop[x as usize] == -2 {
                    cliptop[x as usize] = *d.sprtopclip.offset(x as isize);
                }
            }
        } else if silhouette == 3 {
            // both
            for x in r1..=r2 {
                if clipbot[x as usize] == -2 {
                    clipbot[x as usize] = *d.sprbottomclip.offset(x as isize);
                }
                if cliptop[x as usize] == -2 {
                    cliptop[x as usize] = *d.sprtopclip.offset(x as isize);
                }
            }
        }
        ds = ds.wrapping_sub(1);
    }

    // all clipping has been performed, so draw the sprite

    // check for unclipped columns
    for x in (*spr).x1..=(*spr).x2 {
        if clipbot[x as usize] == -2 {
            clipbot[x as usize] = viewheight as i16;
        }
        if cliptop[x as usize] == -2 {
            cliptop[x as usize] = -1;
        }
    }

    mfloorclip = clipbot.as_mut_ptr();
    mceilingclip = cliptop.as_mut_ptr();
    R_DrawVisSprite(spr, (*spr).x1, (*spr).x2);
}

pub unsafe fn R_DrawMasked() {
    R_SortVisSprites();

    if vissprite_p > &raw mut vissprites[0] {
        // draw all vissprites back to front
        let head = &raw mut vsprsortedhead;
        let mut spr = (*head).next;
        while spr != head {
            R_DrawSprite(spr);
            spr = (*spr).next;
        }
    }

    // render any remaining masked mid textures
    let base = &raw mut drawsegs[0];
    let mut ds = ds_p.wrapping_sub(1);
    while ds >= base {
        if !(*ds).maskedtexturecol.is_null() {
            R_RenderMaskedSegRange(ds, (*ds).x1, (*ds).x2);
        }
        ds = ds.wrapping_sub(1);
    }

    // draw the psprites on top of everything but does not draw on side
    // views
    if viewangleoffset == 0 {
        R_DrawPlayerSprites();
    }
}
