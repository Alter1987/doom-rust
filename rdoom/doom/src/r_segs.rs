//! r_segs.c: all the clipping: columns, horizontal spans, sky columns.

use crate::*;
use core::ptr::null_mut;

// OPTIMIZE: closed two sided lines as single sided

/// True if any of the segs textures might be visible.
pub static mut segtextured: boolean = false;
/// False if the back side is the same plane.
pub static mut markfloor: boolean = false;
pub static mut markceiling: boolean = false;

pub static mut maskedtexture: i32 = 0;
pub static mut toptexture: i32 = 0;
pub static mut bottomtexture: i32 = 0;
pub static mut midtexture: i32 = 0;

pub static mut rw_normalangle: angle_t = 0;
/// angle to line origin
pub static mut rw_angle1: i32 = 0;

// regular wall
pub static mut rw_x: i32 = 0;
pub static mut rw_stopx: i32 = 0;
pub static mut rw_centerangle: angle_t = 0;
pub static mut rw_offset: fixed_t = 0;
pub static mut rw_distance: fixed_t = 0;
pub static mut rw_scale: fixed_t = 0;
pub static mut rw_scalestep: fixed_t = 0;
pub static mut rw_midtexturemid: fixed_t = 0;
pub static mut rw_toptexturemid: fixed_t = 0;
pub static mut rw_bottomtexturemid: fixed_t = 0;

pub static mut worldtop: i32 = 0;
pub static mut worldbottom: i32 = 0;
pub static mut worldhigh: i32 = 0;
pub static mut worldlow: i32 = 0;

pub static mut pixhigh: fixed_t = 0;
pub static mut pixlow: fixed_t = 0;
pub static mut pixhighstep: fixed_t = 0;
pub static mut pixlowstep: fixed_t = 0;

pub static mut topfrac: fixed_t = 0;
pub static mut topstep: fixed_t = 0;

pub static mut bottomfrac: fixed_t = 0;
pub static mut bottomstep: fixed_t = 0;

pub static mut walllights: *mut *mut lighttable_t = null_mut();

pub static mut maskedtexturecol: *mut i16 = null_mut();

#[inline]
unsafe fn set_walllights(lightnum: i32) {
    let l = lightnum.clamp(0, LIGHTLEVELS as i32 - 1) as usize;
    walllights = scalelight[l].as_mut_ptr();
}

pub unsafe fn R_RenderMaskedSegRange(ds: *mut drawseg_t, x1: i32, x2: i32) {
    // Calculate light table. Use different light tables for horizontal /
    // vertical / diagonal. Diagonal?
    // OPTIMIZE: get rid of LIGHTSEGSHIFT globally
    curline = (*ds).curline;
    frontsector = (*curline).frontsector;
    backsector = (*curline).backsector;
    let texnum = *texturetranslation.add((*(*curline).sidedef).midtexture as usize);

    let mut lightnum = ((*frontsector).lightlevel as i32 >> LIGHTSEGSHIFT) + extralight;

    if (*(*curline).v1).y == (*(*curline).v2).y {
        lightnum -= 1;
    } else if (*(*curline).v1).x == (*(*curline).v2).x {
        lightnum += 1;
    }
    set_walllights(lightnum);

    maskedtexturecol = (*ds).maskedtexturecol;

    rw_scalestep = (*ds).scalestep;
    spryscale = (*ds).scale1 + (x1 - (*ds).x1) * rw_scalestep;
    mfloorclip = (*ds).sprbottomclip;
    mceilingclip = (*ds).sprtopclip;

    // find positioning
    if (*(*curline).linedef).flags as i32 & ML_DONTPEGBOTTOM != 0 {
        dc_texturemid = if (*frontsector).floorheight > (*backsector).floorheight {
            (*frontsector).floorheight
        } else {
            (*backsector).floorheight
        };
        dc_texturemid = dc_texturemid + *textureheight.add(texnum as usize) - viewz;
    } else {
        dc_texturemid = if (*frontsector).ceilingheight < (*backsector).ceilingheight {
            (*frontsector).ceilingheight
        } else {
            (*backsector).ceilingheight
        };
        dc_texturemid -= viewz;
    }
    dc_texturemid += (*(*curline).sidedef).rowoffset;

    if !fixedcolormap.is_null() {
        dc_colormap = fixedcolormap;
    }

    // draw the columns
    dc_x = x1;
    while dc_x <= x2 {
        // calculate lighting
        let mtc = maskedtexturecol.offset(dc_x as isize);
        if *mtc != MAXSHORT {
            if fixedcolormap.is_null() {
                let mut index = (spryscale >> LIGHTSCALESHIFT) as u32;
                if index >= MAXLIGHTSCALE as u32 {
                    index = MAXLIGHTSCALE as u32 - 1;
                }
                dc_colormap = *walllights.add(index as usize);
            }

            sprtopscreen = centeryfrac - FixedMul(dc_texturemid, spryscale);
            dc_iscale = (0xffffffffu32 / spryscale as u32) as i32;

            // draw the texture
            let col = R_GetColumn(texnum, *mtc as i32).sub(3) as *mut column_t;

            R_DrawMaskedColumn(col);
            *mtc = MAXSHORT;
        }
        spryscale += rw_scalestep;
        dc_x += 1;
    }
}

const HEIGHTBITS: i32 = 12;
const HEIGHTUNIT: i32 = 1 << HEIGHTBITS;

/// Draws zero, one, or two textures (and possibly a masked texture) for
/// walls. Can draw or mark the starting pixel of floor and ceiling textures.
/// CALLED: CORE LOOPING ROUTINE.
pub unsafe fn R_RenderSegLoop() {
    let mut texturecolumn: fixed_t = 0;
    while rw_x < rw_stopx {
        let x = rw_x as usize;
        // mark floor / ceiling areas
        let mut yl = (topfrac + HEIGHTUNIT - 1) >> HEIGHTBITS;

        // no space above wall?
        if yl < ceilingclip[x] as i32 + 1 {
            yl = ceilingclip[x] as i32 + 1;
        }

        if markceiling {
            let top_ = ceilingclip[x] as i32 + 1;
            let mut bottom_ = yl - 1;
            if bottom_ >= floorclip[x] as i32 {
                bottom_ = floorclip[x] as i32 - 1;
            }
            if top_ <= bottom_ {
                (*ceilingplane).top[x] = top_ as u8;
                (*ceilingplane).bottom[x] = bottom_ as u8;
            }
        }

        let mut yh = bottomfrac >> HEIGHTBITS;
        if yh >= floorclip[x] as i32 {
            yh = floorclip[x] as i32 - 1;
        }

        if markfloor {
            let mut top_ = yh + 1;
            let bottom_ = floorclip[x] as i32 - 1;
            if top_ <= ceilingclip[x] as i32 {
                top_ = ceilingclip[x] as i32 + 1;
            }
            if top_ <= bottom_ {
                (*floorplane).top[x] = top_ as u8;
                (*floorplane).bottom[x] = bottom_ as u8;
            }
        }

        // texturecolumn and lighting are independent of wall tiers
        if segtextured {
            // calculate texture offset
            let angle = (rw_centerangle.wrapping_add(xtoviewangle[x])) >> ANGLETOFINESHIFT;
            // In tables.c finesine follows finetangent in memory, and the
            // angle can land just past the end of finetangent; read on into
            // finesine as the original does.
            let a = angle as usize;
            let tan = if a < finetangent.len() { finetangent[a] } else { finesine[(a - finetangent.len()) % finesine.len()] };
            texturecolumn = rw_offset - FixedMul(tan, rw_distance);
            texturecolumn >>= FRACBITS;
            // calculate lighting
            let mut index = (rw_scale >> LIGHTSCALESHIFT) as u32;
            if index >= MAXLIGHTSCALE as u32 {
                index = MAXLIGHTSCALE as u32 - 1;
            }
            dc_colormap = *walllights.add(index as usize);
            dc_x = rw_x;
            dc_iscale = (0xffffffffu32 / rw_scale as u32) as i32;
        }

        // draw the wall tiers
        if midtexture != 0 {
            // single sided line
            dc_yl = yl;
            dc_yh = yh;
            dc_texturemid = rw_midtexturemid;
            dc_source = R_GetColumn(midtexture, texturecolumn);
            colfunc();
            ceilingclip[x] = viewheight as i16;
            floorclip[x] = -1;
        } else {
            // two sided line
            if toptexture != 0 {
                // top wall
                let mut mid = pixhigh >> HEIGHTBITS;
                pixhigh += pixhighstep;

                if mid >= floorclip[x] as i32 {
                    mid = floorclip[x] as i32 - 1;
                }
                if mid >= yl {
                    dc_yl = yl;
                    dc_yh = mid;
                    dc_texturemid = rw_toptexturemid;
                    dc_source = R_GetColumn(toptexture, texturecolumn);
                    colfunc();
                    ceilingclip[x] = mid as i16;
                } else {
                    ceilingclip[x] = (yl - 1) as i16;
                }
            } else if markceiling {
                // no top wall
                ceilingclip[x] = (yl - 1) as i16;
            }

            if bottomtexture != 0 {
                // bottom wall
                let mut mid = (pixlow + HEIGHTUNIT - 1) >> HEIGHTBITS;
                pixlow += pixlowstep;

                // no space above wall?
                if mid <= ceilingclip[x] as i32 {
                    mid = ceilingclip[x] as i32 + 1;
                }
                if mid <= yh {
                    dc_yl = mid;
                    dc_yh = yh;
                    dc_texturemid = rw_bottomtexturemid;
                    dc_source = R_GetColumn(bottomtexture, texturecolumn);
                    colfunc();
                    floorclip[x] = mid as i16;
                } else {
                    floorclip[x] = (yh + 1) as i16;
                }
            } else if markfloor {
                // no bottom wall
                floorclip[x] = (yh + 1) as i16;
            }

            if maskedtexture != 0 {
                // save texturecol for backdrawing of masked mid texture
                *maskedtexturecol.offset(rw_x as isize) = texturecolumn as i16;
            }
        }

        rw_scale += rw_scalestep;
        topfrac += topstep;
        bottomfrac += bottomstep;
        rw_x += 1;
    }
}

/// A wall segment will be drawn between start and stop pixels (inclusive).
pub unsafe fn R_StoreWallRange(start: i32, stop: i32) {
    // don't overflow and crash
    if ds_p == (&raw mut drawsegs[0]).add(MAXDRAWSEGS) {
        return;
    }

    if start >= viewwidth || start > stop {
        I_Error!("Bad R_RenderWallRange: {} to {}", start, stop);
    }

    sidedef = (*curline).sidedef;
    linedef = (*curline).linedef;

    // mark the segment as visible for auto map
    (*linedef).flags |= ML_MAPPED as i16;

    // calculate rw_distance for scale calculation
    rw_normalangle = (*curline).angle.wrapping_add(ANG90);
    let mut offsetangle = abs(rw_normalangle.wrapping_sub(rw_angle1 as u32) as i32) as u32;

    if offsetangle > ANG90 {
        offsetangle = ANG90;
    }

    let distangle = ANG90 - offsetangle;
    let hyp = R_PointToDist((*(*curline).v1).x, (*(*curline).v1).y);
    let sineval = finesine[(distangle >> ANGLETOFINESHIFT) as usize];
    rw_distance = FixedMul(hyp, sineval);

    let ds = &mut *ds_p;
    rw_x = start;
    ds.x1 = start;
    ds.x2 = stop;
    ds.curline = curline;
    rw_stopx = stop + 1;

    // calculate scale at both ends and step
    rw_scale = R_ScaleFromGlobalAngle(viewangle.wrapping_add(xtoviewangle[start as usize]));
    ds.scale1 = rw_scale;

    if stop > start {
        ds.scale2 = R_ScaleFromGlobalAngle(viewangle.wrapping_add(xtoviewangle[stop as usize]));
        rw_scalestep = (ds.scale2 - rw_scale) / (stop - start);
        ds.scalestep = rw_scalestep;
    } else {
        ds.scale2 = ds.scale1;
    }

    // calculate texture boundaries and decide if floor / ceiling marks are
    // needed
    worldtop = (*frontsector).ceilingheight - viewz;
    worldbottom = (*frontsector).floorheight - viewz;

    midtexture = 0;
    toptexture = 0;
    bottomtexture = 0;
    maskedtexture = 0;
    ds.maskedtexturecol = null_mut();

    let sd = sidedef;
    if backsector.is_null() {
        // single sided line
        midtexture = *texturetranslation.add((*sd).midtexture as usize);
        // a single sided line is terminal, so it must mark ends
        markfloor = true;
        markceiling = true;
        if (*linedef).flags as i32 & ML_DONTPEGBOTTOM != 0 {
            let vtop = (*frontsector).floorheight + *textureheight.add((*sd).midtexture as usize);
            // bottom of texture at bottom
            rw_midtexturemid = vtop - viewz;
        } else {
            // top of texture at top
            rw_midtexturemid = worldtop;
        }
        rw_midtexturemid += (*sd).rowoffset;

        ds.silhouette = SIL_BOTH;
        ds.sprtopclip = screenheightarray.as_mut_ptr();
        ds.sprbottomclip = negonearray.as_mut_ptr();
        ds.bsilheight = MAXINT;
        ds.tsilheight = MININT;
    } else {
        // two sided line
        ds.sprtopclip = null_mut();
        ds.sprbottomclip = null_mut();
        ds.silhouette = 0;

        let fs = &*frontsector;
        let bs = &*backsector;

        if fs.floorheight > bs.floorheight {
            ds.silhouette = SIL_BOTTOM;
            ds.bsilheight = fs.floorheight;
        } else if bs.floorheight > viewz {
            ds.silhouette = SIL_BOTTOM;
            ds.bsilheight = MAXINT;
        }

        if fs.ceilingheight < bs.ceilingheight {
            ds.silhouette |= SIL_TOP;
            ds.tsilheight = fs.ceilingheight;
        } else if bs.ceilingheight < viewz {
            ds.silhouette |= SIL_TOP;
            ds.tsilheight = MININT;
        }

        if bs.ceilingheight <= fs.floorheight {
            ds.sprbottomclip = negonearray.as_mut_ptr();
            ds.bsilheight = MAXINT;
            ds.silhouette |= SIL_BOTTOM;
        }

        if bs.floorheight >= fs.ceilingheight {
            ds.sprtopclip = screenheightarray.as_mut_ptr();
            ds.tsilheight = MININT;
            ds.silhouette |= SIL_TOP;
        }

        worldhigh = bs.ceilingheight - viewz;
        worldlow = bs.floorheight - viewz;

        // hack to allow height changes in outdoor areas
        if fs.ceilingpic as i32 == skyflatnum && bs.ceilingpic as i32 == skyflatnum {
            worldtop = worldhigh;
        }

        markfloor = worldlow != worldbottom || bs.floorpic != fs.floorpic || bs.lightlevel != fs.lightlevel;

        markceiling = worldhigh != worldtop || bs.ceilingpic != fs.ceilingpic || bs.lightlevel != fs.lightlevel;

        if bs.ceilingheight <= fs.floorheight || bs.floorheight >= fs.ceilingheight {
            // closed door
            markceiling = true;
            markfloor = true;
        }

        if worldhigh < worldtop {
            // top texture
            toptexture = *texturetranslation.add((*sd).toptexture as usize);
            if (*linedef).flags as i32 & ML_DONTPEGTOP != 0 {
                // top of texture at top
                rw_toptexturemid = worldtop;
            } else {
                let vtop = bs.ceilingheight + *textureheight.add((*sd).toptexture as usize);
                // bottom of texture
                rw_toptexturemid = vtop - viewz;
            }
        }
        if worldlow > worldbottom {
            // bottom texture
            bottomtexture = *texturetranslation.add((*sd).bottomtexture as usize);
            if (*linedef).flags as i32 & ML_DONTPEGBOTTOM != 0 {
                // bottom of texture at bottom, top of texture at top
                rw_bottomtexturemid = worldtop;
            } else {
                // top of texture at top
                rw_bottomtexturemid = worldlow;
            }
        }
        rw_toptexturemid += (*sd).rowoffset;
        rw_bottomtexturemid += (*sd).rowoffset;

        // allocate space for masked texture tables
        if (*sd).midtexture != 0 {
            // masked midtexture
            maskedtexture = 1;
            maskedtexturecol = lastopening.offset(-(rw_x as isize));
            ds.maskedtexturecol = maskedtexturecol;
            lastopening = lastopening.add((rw_stopx - rw_x) as usize);
        }
    }

    // calculate rw_offset (only needed for textured lines)
    segtextured = (midtexture | toptexture | bottomtexture | maskedtexture) != 0;

    if segtextured {
        let mut offsetangle = rw_normalangle.wrapping_sub(rw_angle1 as u32);

        if offsetangle > ANG180 {
            offsetangle = offsetangle.wrapping_neg();
        }
        if offsetangle > ANG90 {
            offsetangle = ANG90;
        }

        let sineval = finesine[(offsetangle >> ANGLETOFINESHIFT) as usize];
        rw_offset = FixedMul(hyp, sineval);

        if rw_normalangle.wrapping_sub(rw_angle1 as u32) < ANG180 {
            rw_offset = -rw_offset;
        }

        rw_offset += (*sd).textureoffset + (*curline).offset;
        rw_centerangle = ANG90.wrapping_add(viewangle).wrapping_sub(rw_normalangle);

        // calculate light table. use different light tables for horizontal
        // / vertical / diagonal
        // OPTIMIZE: get rid of LIGHTSEGSHIFT globally
        if fixedcolormap.is_null() {
            let mut lightnum = ((*frontsector).lightlevel as i32 >> LIGHTSEGSHIFT) + extralight;
            if (*(*curline).v1).y == (*(*curline).v2).y {
                lightnum -= 1;
            } else if (*(*curline).v1).x == (*(*curline).v2).x {
                lightnum += 1;
            }
            set_walllights(lightnum);
        }
    }

    // if a floor / ceiling plane is on the wrong side of the view plane, it
    // is definitely invisible and doesn't need to be marked.
    if (*frontsector).floorheight >= viewz {
        // above view plane
        markfloor = false;
    }
    if (*frontsector).ceilingheight <= viewz && (*frontsector).ceilingpic as i32 != skyflatnum {
        // below view plane
        markceiling = false;
    }

    // calculate incremental stepping values for texture edges
    worldtop >>= 4;
    worldbottom >>= 4;

    topstep = -FixedMul(rw_scalestep, worldtop);
    topfrac = (centeryfrac >> 4) - FixedMul(worldtop, rw_scale);

    bottomstep = -FixedMul(rw_scalestep, worldbottom);
    bottomfrac = (centeryfrac >> 4) - FixedMul(worldbottom, rw_scale);

    if !backsector.is_null() {
        worldhigh >>= 4;
        worldlow >>= 4;

        if worldhigh < worldtop {
            pixhigh = (centeryfrac >> 4) - FixedMul(worldhigh, rw_scale);
            pixhighstep = -FixedMul(rw_scalestep, worldhigh);
        }
        if worldlow > worldbottom {
            pixlow = (centeryfrac >> 4) - FixedMul(worldlow, rw_scale);
            pixlowstep = -FixedMul(rw_scalestep, worldlow);
        }
    }

    // render it
    if markceiling {
        ceilingplane = R_CheckPlane(ceilingplane, rw_x, rw_stopx - 1);
    }
    if markfloor {
        floorplane = R_CheckPlane(floorplane, rw_x, rw_stopx - 1);
    }

    R_RenderSegLoop();

    let ds = &mut *ds_p;
    // save sprite clipping info
    if (ds.silhouette & SIL_TOP != 0 || maskedtexture != 0) && ds.sprtopclip.is_null() {
        memcpy(lastopening, ceilingclip.as_ptr().add(start as usize), 2 * (rw_stopx - start) as usize);
        ds.sprtopclip = lastopening.offset(-(start as isize));
        lastopening = lastopening.add((rw_stopx - start) as usize);
    }

    if (ds.silhouette & SIL_BOTTOM != 0 || maskedtexture != 0) && ds.sprbottomclip.is_null() {
        memcpy(lastopening, floorclip.as_ptr().add(start as usize), 2 * (rw_stopx - start) as usize);
        ds.sprbottomclip = lastopening.offset(-(start as isize));
        lastopening = lastopening.add((rw_stopx - start) as usize);
    }

    if maskedtexture != 0 && ds.silhouette & SIL_TOP == 0 {
        ds.silhouette |= SIL_TOP;
        ds.tsilheight = MININT;
    }
    if maskedtexture != 0 && ds.silhouette & SIL_BOTTOM == 0 {
        ds.silhouette |= SIL_BOTTOM;
        ds.bsilheight = MAXINT;
    }
    ds_p = ds_p.add(1);
}
