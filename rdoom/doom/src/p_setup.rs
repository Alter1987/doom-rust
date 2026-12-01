//! p_setup.c: do all the WAD I/O, get map description, set up initial
//! state and misc. LUTs.

use crate::*;
use core::ffi::c_void;
use core::mem::size_of;
use core::ptr::null_mut;

// MAP related Lookup tables. Store VERTEXES, LINEDEFS, SIDEDEFS, etc.
pub static mut numvertexes: i32 = 0;
pub static mut vertexes: *mut vertex_t = null_mut();
pub static mut numsegs: i32 = 0;
pub static mut segs: *mut seg_t = null_mut();
pub static mut numsectors: i32 = 0;
pub static mut sectors: *mut sector_t = null_mut();
pub static mut numsubsectors: i32 = 0;
pub static mut subsectors: *mut subsector_t = null_mut();
pub static mut numnodes: i32 = 0;
pub static mut nodes: *mut node_t = null_mut();
pub static mut numlines: i32 = 0;
pub static mut lines: *mut line_t = null_mut();
pub static mut numsides: i32 = 0;
pub static mut sides: *mut side_t = null_mut();

// BLOCKMAP: created from axis aligned bounding box of the map, a
// rectangular array of blocks of size ... Used to speed up collision
// detection by spatial subdivision in 2D.
pub static mut bmapwidth: i32 = 0;
pub static mut bmapheight: i32 = 0; // size in mapblocks
pub static mut blockmap: *mut i16 = null_mut(); // int for larger maps
/// offsets in blockmap are from here
pub static mut blockmaplump: *mut i16 = null_mut();
/// origin of block map
pub static mut bmaporgx: fixed_t = 0;
pub static mut bmaporgy: fixed_t = 0;
/// for thing chains
pub static mut blocklinks: *mut *mut mobj_t = null_mut();

/// REJECT: for fast sight rejection. Speeds up enemy AI by skipping
/// detailed LineOf Sight calculation. Without special effect, this could
/// be used as a PVS lookup as well.
pub static mut rejectmatrix: *mut u8 = null_mut();

// Maintain single and multi player starting spots.
pub const MAX_DEATHMATCH_STARTS: usize = 10;
pub static mut deathmatchstarts: [mapthing_t; MAX_DEATHMATCH_STARTS] = [zeroed(); MAX_DEATHMATCH_STARTS];
pub static mut deathmatch_p: *mut mapthing_t = null_mut();
pub static mut playerstarts: [mapthing_t; MAXPLAYERS] = [zeroed(); MAXPLAYERS];

#[inline]
unsafe fn level_alloc<T>(count: i32) -> *mut T {
    let p = Z_Malloc(count * size_of::<T>() as i32, PU_LEVEL, null_mut()) as *mut T;
    memset(p, 0, count as usize * size_of::<T>());
    p
}

pub unsafe fn P_LoadVertexes(lump: i32) {
    // Determine number of lumps: total lump length / vertex record length.
    numvertexes = W_LumpLength(lump) / size_of::<mapvertex_t>() as i32;
    vertexes = level_alloc(numvertexes);

    let data = W_CacheLumpNum(lump, PU_STATIC) as *mut u8;
    let ml = data as *const mapvertex_t;

    // Copy and convert vertex coordinates, internal representation as
    // fixed.
    for i in 0..numvertexes as usize {
        let m = ml.add(i).read_unaligned();
        let li = vertexes.add(i);
        (*li).x = (m.x as i32) << FRACBITS;
        (*li).y = (m.y as i32) << FRACBITS;
    }
    Z_Free(data as *mut c_void);
}

pub unsafe fn P_LoadSegs(lump: i32) {
    numsegs = W_LumpLength(lump) / size_of::<mapseg_t>() as i32;
    segs = level_alloc(numsegs);
    let data = W_CacheLumpNum(lump, PU_STATIC) as *mut u8;
    let ml = data as *const mapseg_t;

    for i in 0..numsegs as usize {
        let m = ml.add(i).read_unaligned();
        let li = segs.add(i);
        (*li).v1 = vertexes.add(m.v1 as u16 as usize);
        (*li).v2 = vertexes.add(m.v2 as u16 as usize);

        (*li).angle = ((m.angle as i32) << 16) as u32;
        (*li).offset = (m.offset as i32) << 16;
        let ldef = lines.add(m.linedef as u16 as usize);
        (*li).linedef = ldef;
        let side = m.side as usize;
        (*li).sidedef = sides.add((*ldef).sidenum[side] as usize);
        (*li).frontsector = (*sides.add((*ldef).sidenum[side] as usize)).sector;
        if (*ldef).flags as i32 & ML_TWOSIDED != 0 {
            (*li).backsector = (*sides.add((*ldef).sidenum[side ^ 1] as usize)).sector;
        } else {
            (*li).backsector = null_mut();
        }
    }
    Z_Free(data as *mut c_void);
}

pub unsafe fn P_LoadSubsectors(lump: i32) {
    numsubsectors = W_LumpLength(lump) / size_of::<mapsubsector_t>() as i32;
    subsectors = level_alloc(numsubsectors);
    let data = W_CacheLumpNum(lump, PU_STATIC) as *mut u8;
    let ms = data as *const mapsubsector_t;

    for i in 0..numsubsectors as usize {
        let m = ms.add(i).read_unaligned();
        let ss = subsectors.add(i);
        (*ss).numlines = m.numsegs;
        (*ss).firstline = m.firstseg;
    }
    Z_Free(data as *mut c_void);
}

pub unsafe fn P_LoadSectors(lump: i32) {
    numsectors = W_LumpLength(lump) / size_of::<mapsector_t>() as i32;
    sectors = level_alloc(numsectors);
    let data = W_CacheLumpNum(lump, PU_STATIC) as *mut u8;
    let ms = data as *const mapsector_t;

    for i in 0..numsectors as usize {
        let m = ms.add(i).read_unaligned();
        let ss = sectors.add(i);
        (*ss).floorheight = (m.floorheight as i32) << FRACBITS;
        (*ss).ceilingheight = (m.ceilingheight as i32) << FRACBITS;
        (*ss).floorpic = R_FlatNumForName(m.floorpic.as_ptr()) as i16;
        (*ss).ceilingpic = R_FlatNumForName(m.ceilingpic.as_ptr()) as i16;
        (*ss).lightlevel = m.lightlevel;
        (*ss).special = m.special;
        (*ss).tag = m.tag;
        (*ss).thinglist = null_mut();
    }
    Z_Free(data as *mut c_void);
}

pub unsafe fn P_LoadNodes(lump: i32) {
    numnodes = W_LumpLength(lump) / size_of::<mapnode_t>() as i32;
    nodes = level_alloc(numnodes);
    let data = W_CacheLumpNum(lump, PU_STATIC) as *mut u8;
    let mn = data as *const mapnode_t;

    for i in 0..numnodes as usize {
        let m = mn.add(i).read_unaligned();
        let no = nodes.add(i);
        (*no).x = (m.x as i32) << FRACBITS;
        (*no).y = (m.y as i32) << FRACBITS;
        (*no).dx = (m.dx as i32) << FRACBITS;
        (*no).dy = (m.dy as i32) << FRACBITS;
        for j in 0..2 {
            (*no).children[j] = m.children[j];
            for k in 0..4 {
                (*no).bbox[j][k] = (m.bbox[j][k] as i32) << FRACBITS;
            }
        }
    }
    Z_Free(data as *mut c_void);
}

pub unsafe fn P_LoadThings(lump: i32) {
    let data = W_CacheLumpNum(lump, PU_STATIC) as *mut u8;
    let numthings = W_LumpLength(lump) / size_of::<mapthing_t>() as i32;
    let mt = data as *mut mapthing_t;

    for i in 0..numthings as usize {
        let mut thing = mt.add(i).read_unaligned();

        // Do not spawn cool, new monsters if !commercial
        if gamemode != commercial {
            match thing.type_ {
                68 | // Arachnotron
                64 | // Archvile
                88 | // Boss Brain
                89 | // Boss Shooter
                69 | // Hell Knight
                67 | // Mancubus
                71 | // Pain Elemental
                65 | // Former Human Commando
                66 | // Revenant
                84 // Wolf SS
                    => break,
                _ => {}
            }
        }

        // Do spawn all other stuff.
        P_SpawnMapThing(&mut thing);
    }
    Z_Free(data as *mut c_void);
}

/// Also counts secret lines for intermissions.
pub unsafe fn P_LoadLineDefs(lump: i32) {
    numlines = W_LumpLength(lump) / size_of::<maplinedef_t>() as i32;
    lines = level_alloc(numlines);
    let data = W_CacheLumpNum(lump, PU_STATIC) as *mut u8;
    let mld = data as *const maplinedef_t;

    for i in 0..numlines as usize {
        let m = mld.add(i).read_unaligned();
        let ld = lines.add(i);
        (*ld).flags = m.flags;
        (*ld).special = m.special;
        (*ld).tag = m.tag;
        let v1 = vertexes.add(m.v1 as u16 as usize);
        let v2 = vertexes.add(m.v2 as u16 as usize);
        (*ld).v1 = v1;
        (*ld).v2 = v2;
        (*ld).dx = (*v2).x - (*v1).x;
        (*ld).dy = (*v2).y - (*v1).y;

        (*ld).slopetype = if (*ld).dx == 0 {
            ST_VERTICAL
        } else if (*ld).dy == 0 {
            ST_HORIZONTAL
        } else if FixedDiv((*ld).dy, (*ld).dx) > 0 {
            ST_POSITIVE
        } else {
            ST_NEGATIVE
        };

        if (*v1).x < (*v2).x {
            (*ld).bbox[BOXLEFT] = (*v1).x;
            (*ld).bbox[BOXRIGHT] = (*v2).x;
        } else {
            (*ld).bbox[BOXLEFT] = (*v2).x;
            (*ld).bbox[BOXRIGHT] = (*v1).x;
        }
        if (*v1).y < (*v2).y {
            (*ld).bbox[BOXBOTTOM] = (*v1).y;
            (*ld).bbox[BOXTOP] = (*v2).y;
        } else {
            (*ld).bbox[BOXBOTTOM] = (*v2).y;
            (*ld).bbox[BOXTOP] = (*v1).y;
        }

        (*ld).sidenum[0] = m.sidenum[0];
        (*ld).sidenum[1] = m.sidenum[1];

        (*ld).frontsector = if (*ld).sidenum[0] != -1 {
            (*sides.add((*ld).sidenum[0] as usize)).sector
        } else {
            null_mut()
        };
        (*ld).backsector = if (*ld).sidenum[1] != -1 {
            (*sides.add((*ld).sidenum[1] as usize)).sector
        } else {
            null_mut()
        };
    }
    Z_Free(data as *mut c_void);
}

pub unsafe fn P_LoadSideDefs(lump: i32) {
    numsides = W_LumpLength(lump) / size_of::<mapsidedef_t>() as i32;
    sides = level_alloc(numsides);
    let data = W_CacheLumpNum(lump, PU_STATIC) as *mut u8;
    let msd = data as *const mapsidedef_t;

    for i in 0..numsides as usize {
        let m = msd.add(i).read_unaligned();
        let sd = sides.add(i);
        (*sd).textureoffset = (m.textureoffset as i32) << FRACBITS;
        (*sd).rowoffset = (m.rowoffset as i32) << FRACBITS;
        (*sd).toptexture = R_TextureNumForName(m.toptexture.as_ptr()) as i16;
        (*sd).bottomtexture = R_TextureNumForName(m.bottomtexture.as_ptr()) as i16;
        (*sd).midtexture = R_TextureNumForName(m.midtexture.as_ptr()) as i16;
        (*sd).sector = sectors.add(m.sector as usize);
    }
    Z_Free(data as *mut c_void);
}

pub unsafe fn P_LoadBlockMap(lump: i32) {
    blockmaplump = W_CacheLumpNum(lump, PU_LEVEL) as *mut i16;
    blockmap = blockmaplump.add(4);

    bmaporgx = (*blockmaplump as i32) << FRACBITS;
    bmaporgy = (*blockmaplump.add(1) as i32) << FRACBITS;
    bmapwidth = *blockmaplump.add(2) as i32;
    bmapheight = *blockmaplump.add(3) as i32;

    // clear out mobj chains
    let count = size_of::<*mut mobj_t>() as i32 * bmapwidth * bmapheight;
    blocklinks = Z_Malloc(count, PU_LEVEL, null_mut()) as *mut *mut mobj_t;
    memset(blocklinks, 0, count as usize);
}

/// Builds sector line lists and subsector sector numbers.
/// Finds block bounding boxes for sectors.
pub unsafe fn P_GroupLines() {
    // look up sector number for each subsector
    for i in 0..numsubsectors as usize {
        let ss = subsectors.add(i);
        let seg = segs.add((*ss).firstline as u16 as usize);
        (*ss).sector = (*(*seg).sidedef).sector;
    }

    // count number of lines in each sector
    let mut total = 0;
    for i in 0..numlines as usize {
        let li = lines.add(i);
        total += 1;
        (*(*li).frontsector).linecount += 1;
        if !(*li).backsector.is_null() && (*li).backsector != (*li).frontsector {
            (*(*li).backsector).linecount += 1;
            total += 1;
        }
    }

    // build line tables for each sector
    let mut linebuffer =
        Z_Malloc(total * size_of::<*mut line_t>() as i32, PU_LEVEL, null_mut()) as *mut *mut line_t;
    for i in 0..numsectors as usize {
        let sector = sectors.add(i);
        let mut bbox = [0 as fixed_t; 4];
        M_ClearBox(bbox.as_mut_ptr());
        (*sector).lines = linebuffer;
        for j in 0..numlines as usize {
            let li = lines.add(j);
            if (*li).frontsector == sector || (*li).backsector == sector {
                *linebuffer = li;
                linebuffer = linebuffer.add(1);
                M_AddToBox(bbox.as_mut_ptr(), (*(*li).v1).x, (*(*li).v1).y);
                M_AddToBox(bbox.as_mut_ptr(), (*(*li).v2).x, (*(*li).v2).y);
            }
        }
        if linebuffer.offset_from((*sector).lines) as i32 != (*sector).linecount {
            I_Error!("P_GroupLines: miscounted");
        }

        // set the degenmobj_t to the middle of the bounding box
        (*sector).soundorg.x = (bbox[BOXRIGHT] + bbox[BOXLEFT]) / 2;
        (*sector).soundorg.y = (bbox[BOXTOP] + bbox[BOXBOTTOM]) / 2;

        // adjust bounding box to map blocks
        let mut block = (bbox[BOXTOP] - bmaporgy + MAXRADIUS) >> MAPBLOCKSHIFT;
        block = if block >= bmapheight { bmapheight - 1 } else { block };
        (*sector).blockbox[BOXTOP] = block;

        block = (bbox[BOXBOTTOM] - bmaporgy - MAXRADIUS) >> MAPBLOCKSHIFT;
        block = if block < 0 { 0 } else { block };
        (*sector).blockbox[BOXBOTTOM] = block;

        block = (bbox[BOXRIGHT] - bmaporgx + MAXRADIUS) >> MAPBLOCKSHIFT;
        block = if block >= bmapwidth { bmapwidth - 1 } else { block };
        (*sector).blockbox[BOXRIGHT] = block;

        block = (bbox[BOXLEFT] - bmaporgx - MAXRADIUS) >> MAPBLOCKSHIFT;
        block = if block < 0 { 0 } else { block };
        (*sector).blockbox[BOXLEFT] = block;
    }
}

pub unsafe fn P_SetupLevel(episode: i32, map: i32, _playermask: i32, _skill: skill_t) {
    totalkills = 0;
    totalitems = 0;
    totalsecret = 0;
    wminfo.maxfrags = 0;
    wminfo.partime = 180;
    for i in 0..MAXPLAYERS {
        players[i].killcount = 0;
        players[i].secretcount = 0;
        players[i].itemcount = 0;
    }

    // Initial height of PointOfView will be set by player think.
    players[consoleplayer as usize].viewz = 1;

    // Make sure all sounds are stopped before Z_FreeTags.
    S_Start();

    Z_FreeTags(PU_LEVEL, PU_PURGELEVEL - 1);

    P_InitThinkers();

    // if working with a devlopment map, reload it
    W_Reload();

    // find map name
    let mut lumpname = [0u8; 9];
    if gamemode == commercial {
        if map < 10 {
            sprintf!(lumpname.as_mut_ptr(), "map0{}", map);
        } else {
            sprintf!(lumpname.as_mut_ptr(), "map{}", map);
        }
    } else {
        lumpname[0] = b'E';
        lumpname[1] = b'0' + episode as u8;
        lumpname[2] = b'M';
        lumpname[3] = b'0' + map as u8;
        lumpname[4] = 0;
    }

    let lumpnum = W_GetNumForName(lumpname.as_ptr());

    leveltime = 0;

    // note: most of this ordering is important
    P_LoadBlockMap(lumpnum + ML_BLOCKMAP);
    P_LoadVertexes(lumpnum + ML_VERTEXES);
    P_LoadSectors(lumpnum + ML_SECTORS);
    P_LoadSideDefs(lumpnum + ML_SIDEDEFS);

    P_LoadLineDefs(lumpnum + ML_LINEDEFS);
    P_LoadSubsectors(lumpnum + ML_SSECTORS);
    P_LoadNodes(lumpnum + ML_NODES);
    P_LoadSegs(lumpnum + ML_SEGS);

    rejectmatrix = W_CacheLumpNum(lumpnum + ML_REJECT, PU_LEVEL) as *mut u8;
    P_GroupLines();

    bodyqueslot = 0;
    deathmatch_p = &raw mut deathmatchstarts[0];
    P_LoadThings(lumpnum + ML_THINGS);

    // if deathmatch, randomly spawn the active players
    if deathmatch != 0 {
        for i in 0..MAXPLAYERS {
            if playeringame[i] {
                players[i].mo = null_mut();
                G_DeathMatchSpawnPlayer(i as i32);
            }
        }
    }

    // clear special respawning que
    iquehead = 0;
    iquetail = 0;

    // set up world state
    P_SpawnSpecials();

    // preload graphics
    if precache {
        R_PrecacheLevel();
    }
}

pub unsafe fn P_Init() {
    P_InitSwitchList();
    P_InitPicAnims();
    R_InitSprites((&raw mut sprnames) as *mut *const u8);
}
