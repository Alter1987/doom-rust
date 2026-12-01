//! p_spec.c: implements special effects: texture animation, height or
//! lighting changes according to adjacent sectors, respective utility
//! functions, etc. Line Tag handling. Line and Sector triggers.

use crate::*;
use core::ffi::c_void;
use core::mem::size_of;
use core::ptr::null_mut;

#[derive(Clone, Copy)]
pub struct anim_t {
    pub istexture: boolean,
    pub picnum: i32,
    pub basepic: i32,
    pub numpics: i32,
    pub speed: i32,
}

pub struct animdef_t {
    pub istexture: i32, // -1 terminates the list
    pub endname: &'static [u8],
    pub startname: &'static [u8],
    pub speed: i32,
}

const MAXANIMS: usize = 32;

macro_rules! ad {
    ($t:expr, $e:literal, $s:literal) => {
        animdef_t { istexture: $t, endname: concat!($e, "\0").as_bytes(), startname: concat!($s, "\0").as_bytes(), speed: 8 }
    };
}

/// Floor/ceiling animation sequences, defined by first and last frame,
/// i.e. the flat (64x64 tile) name to be used. The full animation sequence
/// is given using all the flats between the start and end entry, in the
/// order found in the WAD file.
pub static animdefs: [animdef_t; 23] = [
    ad!(0, "NUKAGE3", "NUKAGE1"),
    ad!(0, "FWATER4", "FWATER1"),
    ad!(0, "SWATER4", "SWATER1"),
    ad!(0, "LAVA4", "LAVA1"),
    ad!(0, "BLOOD3", "BLOOD1"),
    // DOOM II flat animations.
    ad!(0, "RROCK08", "RROCK05"),
    ad!(0, "SLIME04", "SLIME01"),
    ad!(0, "SLIME08", "SLIME05"),
    ad!(0, "SLIME12", "SLIME09"),
    ad!(1, "BLODGR4", "BLODGR1"),
    ad!(1, "SLADRIP3", "SLADRIP1"),
    ad!(1, "BLODRIP4", "BLODRIP1"),
    ad!(1, "FIREWALL", "FIREWALA"),
    ad!(1, "GSTFONT3", "GSTFONT1"),
    ad!(1, "FIRELAVA", "FIRELAV3"),
    ad!(1, "FIREMAG3", "FIREMAG1"),
    ad!(1, "FIREBLU2", "FIREBLU1"),
    ad!(1, "ROCKRED3", "ROCKRED1"),
    ad!(1, "BFALL4", "BFALL1"),
    ad!(1, "SFALL4", "SFALL1"),
    ad!(1, "WFALL4", "WFALL1"),
    ad!(1, "DBRAIN4", "DBRAIN1"),
    ad!(-1, "", ""),
];

pub static mut anims: [anim_t; MAXANIMS] =
    [anim_t { istexture: false, picnum: 0, basepic: 0, numpics: 0, speed: 0 }; MAXANIMS];
pub static mut lastanim: *mut anim_t = null_mut();

const MAXLINEANIMS: usize = 64;

pub unsafe fn P_InitPicAnims() {
    // Init animation
    lastanim = &raw mut anims[0];
    let mut i = 0;
    while animdefs[i].istexture != -1 {
        let a = &animdefs[i];
        i += 1;
        if a.istexture != 0 {
            // different episode ?
            if R_CheckTextureNumForName(a.startname.as_ptr()) == -1 {
                continue;
            }
            (*lastanim).picnum = R_TextureNumForName(a.endname.as_ptr());
            (*lastanim).basepic = R_TextureNumForName(a.startname.as_ptr());
        } else {
            if W_CheckNumForName(a.startname.as_ptr()) == -1 {
                continue;
            }
            (*lastanim).picnum = R_FlatNumForName(a.endname.as_ptr());
            (*lastanim).basepic = R_FlatNumForName(a.startname.as_ptr());
        }

        (*lastanim).istexture = a.istexture != 0;
        (*lastanim).numpics = (*lastanim).picnum - (*lastanim).basepic + 1;

        if (*lastanim).numpics < 2 {
            I_Error!(
                "P_InitPicAnims: bad cycle from {} to {}",
                cstr(a.startname.as_ptr()),
                cstr(a.endname.as_ptr())
            );
        }
        (*lastanim).speed = a.speed;
        lastanim = lastanim.add(1);
    }
}

// UTILITIES

#[inline]
unsafe fn sec_line(currentSector: i32, line: i32) -> *mut line_t {
    *(*sectors.add(currentSector as usize)).lines.add(line as usize)
}

/// Will return a side_t* given the number of the current sector, the line
/// number, and the side (0/1) that you want.
pub unsafe fn getSide(currentSector: i32, line: i32, side: i32) -> *mut side_t {
    sides.add((*sec_line(currentSector, line)).sidenum[side as usize] as usize)
}

/// Will return a sector_t* given the number of the current sector, the
/// line number and the side (0/1) that you want.
pub unsafe fn getSector(currentSector: i32, line: i32, side: i32) -> *mut sector_t {
    (*getSide(currentSector, line, side)).sector
}

/// Given the sector number and the line number, it will tell you whether
/// the line is two-sided or not.
pub unsafe fn twoSided(sector: i32, line: i32) -> i32 {
    (*sec_line(sector, line)).flags as i32 & ML_TWOSIDED
}

/// Return sector_t * of sector next to current. NULL if not two-sided line.
pub unsafe fn getNextSector(line: *mut line_t, sec: *mut sector_t) -> *mut sector_t {
    if (*line).flags as i32 & ML_TWOSIDED == 0 {
        return null_mut();
    }
    if (*line).frontsector == sec {
        return (*line).backsector;
    }
    (*line).frontsector
}

unsafe fn for_neighbours(sec: *mut sector_t, mut f: impl FnMut(*mut sector_t)) {
    for i in 0..(*sec).linecount as usize {
        let check = *(*sec).lines.add(i);
        let other = getNextSector(check, sec);
        if !other.is_null() {
            f(other);
        }
    }
}

pub unsafe fn P_FindLowestFloorSurrounding(sec: *mut sector_t) -> fixed_t {
    let mut floor = (*sec).floorheight;
    for_neighbours(sec, |o| {
        if (*o).floorheight < floor {
            floor = (*o).floorheight;
        }
    });
    floor
}

pub unsafe fn P_FindHighestFloorSurrounding(sec: *mut sector_t) -> fixed_t {
    let mut floor = -500 * FRACUNIT;
    for_neighbours(sec, |o| {
        if (*o).floorheight > floor {
            floor = (*o).floorheight;
        }
    });
    floor
}

const MAX_ADJOINING_SECTORS: usize = 20;

/// Passed a sector and a floor height, returns the fixed point value of
/// the smallest floor height in a surrounding sector larger than the floor
/// height passed. If no such height exists the floorheight passed is
/// returned.
pub unsafe fn P_FindNextHighestFloor(sec: *mut sector_t, currentheight: i32) -> fixed_t {
    let height = currentheight;
    let mut heightlist = [0 as fixed_t; MAX_ADJOINING_SECTORS];
    let mut h = 0usize;

    for i in 0..(*sec).linecount as usize {
        let check = *(*sec).lines.add(i);
        let other = getNextSector(check, sec);
        if other.is_null() {
            continue;
        }
        if (*other).floorheight > height {
            heightlist[h] = (*other).floorheight;
            h += 1;
        }
        // Check for overflow. Exit.
        if h >= MAX_ADJOINING_SECTORS {
            eprintln!("Sector with more than 20 adjoining sectors");
            break;
        }
    }

    // Find lowest height in list
    if h == 0 {
        return currentheight;
    }
    let mut min = heightlist[0];
    for &v in &heightlist[1..h] {
        if v < min {
            min = v;
        }
    }
    min
}

pub unsafe fn P_FindLowestCeilingSurrounding(sec: *mut sector_t) -> fixed_t {
    let mut height = MAXINT;
    for_neighbours(sec, |o| {
        if (*o).ceilingheight < height {
            height = (*o).ceilingheight;
        }
    });
    height
}

pub unsafe fn P_FindHighestCeilingSurrounding(sec: *mut sector_t) -> fixed_t {
    let mut height = 0;
    for_neighbours(sec, |o| {
        if (*o).ceilingheight > height {
            height = (*o).ceilingheight;
        }
    });
    height
}

/// RETURN NEXT SECTOR # THAT LINE TAG REFERS TO
pub unsafe fn P_FindSectorFromLineTag(line: *mut line_t, start: i32) -> i32 {
    for i in (start + 1)..numsectors {
        if (*sectors.add(i as usize)).tag == (*line).tag {
            return i;
        }
    }
    -1
}

/// Find minimum light from an adjacent sector.
pub unsafe fn P_FindMinSurroundingLight(sector: *mut sector_t, max: i32) -> i32 {
    let mut min = max;
    for_neighbours(sector, |c| {
        if ((*c).lightlevel as i32) < min {
            min = (*c).lightlevel as i32;
        }
    });
    min
}

// EVENTS: Events are operations triggered by using, crossing, or shooting
// special lines, or by timed thinkers.

/// Called every time a thing origin is about to cross a line with a non 0
/// special.
pub unsafe fn P_CrossSpecialLine(linenum: i32, side: i32, thing: *mut mobj_t) {
    let line = lines.add(linenum as usize);

    // Triggers that other things can activate
    if (*thing).player.is_null() {
        // Things that should NOT trigger specials...
        match (*thing).type_ {
            MT_ROCKET | MT_PLASMA | MT_BFG | MT_TROOPSHOT | MT_HEADSHOT | MT_BRUISERSHOT => return,
            _ => {}
        }
        match (*line).special {
            // TELEPORT TRIGGER / RETRIGGER / MONSTERONLY, RAISE DOOR,
            // PLAT DOWN-WAIT-UP-STAY TRIGGER / RETRIGGER
            39 | 97 | 125 | 126 | 4 | 10 | 88 => {}
            _ => return,
        }
    }

    let clear = || (*line).special = 0;

    // Note: could use some const's here.
    match (*line).special {
        // TRIGGERS. All from here to RETRIGGERS.
        2 => {
            EV_DoDoor(line, open);
            clear();
        }
        3 => {
            EV_DoDoor(line, close);
            clear();
        }
        4 => {
            EV_DoDoor(line, normal);
            clear();
        }
        5 => {
            EV_DoFloor(line, raiseFloor);
            clear();
        }
        6 => {
            EV_DoCeiling(line, fastCrushAndRaise);
            clear();
        }
        8 => {
            EV_BuildStairs(line, build8);
            clear();
        }
        10 => {
            EV_DoPlat(line, downWaitUpStay, 0);
            clear();
        }
        12 => {
            EV_LightTurnOn(line, 0);
            clear();
        }
        13 => {
            EV_LightTurnOn(line, 255);
            clear();
        }
        16 => {
            EV_DoDoor(line, close30ThenOpen);
            clear();
        }
        17 => {
            EV_StartLightStrobing(line);
            clear();
        }
        19 => {
            EV_DoFloor(line, lowerFloor);
            clear();
        }
        22 => {
            EV_DoPlat(line, raiseToNearestAndChange, 0);
            clear();
        }
        25 => {
            EV_DoCeiling(line, crushAndRaise);
            clear();
        }
        30 => {
            EV_DoFloor(line, raiseToTexture);
            clear();
        }
        35 => {
            EV_LightTurnOn(line, 35);
            clear();
        }
        36 => {
            EV_DoFloor(line, turboLower);
            clear();
        }
        37 => {
            EV_DoFloor(line, lowerAndChange);
            clear();
        }
        38 => {
            EV_DoFloor(line, lowerFloorToLowest);
            clear();
        }
        39 => {
            EV_Teleport(line, side, thing);
            clear();
        }
        40 => {
            EV_DoCeiling(line, raiseToHighest);
            EV_DoFloor(line, lowerFloorToLowest);
            clear();
        }
        44 => {
            EV_DoCeiling(line, lowerAndCrush);
            clear();
        }
        52 => G_ExitLevel(),
        53 => {
            EV_DoPlat(line, perpetualRaise, 0);
            clear();
        }
        54 => {
            EV_StopPlat(line);
            clear();
        }
        56 => {
            EV_DoFloor(line, raiseFloorCrush);
            clear();
        }
        57 => {
            EV_CeilingCrushStop(line);
            clear();
        }
        58 => {
            EV_DoFloor(line, raiseFloor24);
            clear();
        }
        59 => {
            EV_DoFloor(line, raiseFloor24AndChange);
            clear();
        }
        104 => {
            EV_TurnTagLightsOff(line);
            clear();
        }
        108 => {
            EV_DoDoor(line, blazeRaise);
            clear();
        }
        109 => {
            EV_DoDoor(line, blazeOpen);
            clear();
        }
        100 => {
            EV_BuildStairs(line, turbo16);
            clear();
        }
        110 => {
            EV_DoDoor(line, blazeClose);
            clear();
        }
        119 => {
            EV_DoFloor(line, raiseFloorToNearest);
            clear();
        }
        121 => {
            EV_DoPlat(line, blazeDWUS, 0);
            clear();
        }
        124 => G_SecretExitLevel(),
        125 => {
            if (*thing).player.is_null() {
                EV_Teleport(line, side, thing);
                clear();
            }
        }
        130 => {
            EV_DoFloor(line, raiseFloorTurbo);
            clear();
        }
        141 => {
            EV_DoCeiling(line, silentCrushAndRaise);
            clear();
        }

        // RETRIGGERS. All from here till end.
        72 => {
            EV_DoCeiling(line, lowerAndCrush);
        }
        73 => {
            EV_DoCeiling(line, crushAndRaise);
        }
        74 => {
            EV_CeilingCrushStop(line);
        }
        75 => {
            EV_DoDoor(line, close);
        }
        76 => {
            EV_DoDoor(line, close30ThenOpen);
        }
        77 => {
            EV_DoCeiling(line, fastCrushAndRaise);
        }
        79 => EV_LightTurnOn(line, 35),
        80 => EV_LightTurnOn(line, 0),
        81 => EV_LightTurnOn(line, 255),
        82 => {
            EV_DoFloor(line, lowerFloorToLowest);
        }
        83 => {
            EV_DoFloor(line, lowerFloor);
        }
        84 => {
            EV_DoFloor(line, lowerAndChange);
        }
        86 => {
            EV_DoDoor(line, open);
        }
        87 => {
            EV_DoPlat(line, perpetualRaise, 0);
        }
        88 => {
            EV_DoPlat(line, downWaitUpStay, 0);
        }
        89 => EV_StopPlat(line),
        90 => {
            EV_DoDoor(line, normal);
        }
        91 => {
            EV_DoFloor(line, raiseFloor);
        }
        92 => {
            EV_DoFloor(line, raiseFloor24);
        }
        93 => {
            EV_DoFloor(line, raiseFloor24AndChange);
        }
        94 => {
            EV_DoFloor(line, raiseFloorCrush);
        }
        95 => {
            EV_DoPlat(line, raiseToNearestAndChange, 0);
        }
        96 => {
            EV_DoFloor(line, raiseToTexture);
        }
        97 => {
            EV_Teleport(line, side, thing);
        }
        98 => {
            EV_DoFloor(line, turboLower);
        }
        105 => {
            EV_DoDoor(line, blazeRaise);
        }
        106 => {
            EV_DoDoor(line, blazeOpen);
        }
        107 => {
            EV_DoDoor(line, blazeClose);
        }
        120 => {
            EV_DoPlat(line, blazeDWUS, 0);
        }
        126 => {
            if (*thing).player.is_null() {
                EV_Teleport(line, side, thing);
            }
        }
        128 => {
            EV_DoFloor(line, raiseFloorToNearest);
        }
        129 => {
            EV_DoFloor(line, raiseFloorTurbo);
        }
        _ => {}
    }
}

/// Called when a thing shoots a special line.
pub unsafe fn P_ShootSpecialLine(thing: *mut mobj_t, line: *mut line_t) {
    // Impacts that other things can activate.
    if (*thing).player.is_null() && (*line).special != 46 {
        return;
    }

    match (*line).special {
        24 => {
            // RAISE FLOOR
            EV_DoFloor(line, raiseFloor);
            P_ChangeSwitchTexture(line, 0);
        }
        46 => {
            // OPEN DOOR
            EV_DoDoor(line, open);
            P_ChangeSwitchTexture(line, 1);
        }
        47 => {
            // RAISE FLOOR NEAR AND CHANGE
            EV_DoPlat(line, raiseToNearestAndChange, 0);
            P_ChangeSwitchTexture(line, 0);
        }
        _ => {}
    }
}

/// Called every tic frame that the player origin is in a special sector.
pub unsafe fn P_PlayerInSpecialSector(player: *mut player_t) {
    let sector = (*(*(*player).mo).subsector).sector;

    // Falling, not all the way down yet?
    if (*(*player).mo).z != (*sector).floorheight {
        return;
    }

    let ironfeet = (*player).powers[pw_ironfeet as usize] != 0;
    // Has hitten ground.
    match (*sector).special {
        5 => {
            // HELLSLIME DAMAGE
            if !ironfeet && leveltime & 0x1f == 0 {
                P_DamageMobj((*player).mo, null_mut(), null_mut(), 10);
            }
        }
        7 => {
            // NUKAGE DAMAGE
            if !ironfeet && leveltime & 0x1f == 0 {
                P_DamageMobj((*player).mo, null_mut(), null_mut(), 5);
            }
        }
        16 | 4 => {
            // SUPER HELLSLIME DAMAGE / STROBE HURT
            if (!ironfeet || P_Random() < 5) && leveltime & 0x1f == 0 {
                P_DamageMobj((*player).mo, null_mut(), null_mut(), 20);
            }
        }
        9 => {
            // SECRET SECTOR
            (*player).secretcount += 1;
            (*sector).special = 0;
        }
        11 => {
            // EXIT SUPER DAMAGE! (for E1M8 finale)
            (*player).cheats &= !CF_GODMODE;
            if leveltime & 0x1f == 0 {
                P_DamageMobj((*player).mo, null_mut(), null_mut(), 20);
            }
            if (*player).health <= 10 {
                G_ExitLevel();
            }
        }
        s => I_Error!("P_PlayerInSpecialSector: unknown special {}", s),
    }
}

pub static mut levelTimer: boolean = false;
pub static mut levelTimeCount: i32 = 0;

/// Animate planes, scroll walls, etc.
pub unsafe fn P_UpdateSpecials() {
    // LEVEL TIMER
    if levelTimer {
        levelTimeCount -= 1;
        if levelTimeCount == 0 {
            G_ExitLevel();
        }
    }

    // ANIMATE FLATS AND TEXTURES GLOBALLY
    let mut anim = &raw mut anims[0];
    while anim < lastanim {
        for i in (*anim).basepic..(*anim).basepic + (*anim).numpics {
            let pic = (*anim).basepic + ((leveltime / (*anim).speed + i) % (*anim).numpics);
            if (*anim).istexture {
                *texturetranslation.add(i as usize) = pic;
            } else {
                *flattranslation.add(i as usize) = pic;
            }
        }
        anim = anim.add(1);
    }

    // ANIMATE LINE SPECIALS
    for i in 0..numlinespecials as usize {
        let line = linespeciallist[i];
        if (*line).special == 48 {
            // EFFECT FIRSTCOL SCROLL +
            (*sides.add((*line).sidenum[0] as usize)).textureoffset += FRACUNIT;
        }
    }

    // DO BUTTONS
    for i in 0..MAXBUTTONS {
        if buttonlist[i].btimer != 0 {
            buttonlist[i].btimer -= 1;
            if buttonlist[i].btimer == 0 {
                let side = sides.add((*buttonlist[i].line).sidenum[0] as usize);
                match buttonlist[i].where_ {
                    top => (*side).toptexture = buttonlist[i].btexture as i16,
                    middle => (*side).midtexture = buttonlist[i].btexture as i16,
                    bottom => (*side).bottomtexture = buttonlist[i].btexture as i16,
                    _ => {}
                }
                // The C code passes the address of the soundorg field itself
                // (a bug that reads past the button); use the intended origin.
                S_StartSound(buttonlist[i].soundorg as *mut c_void, sfx_swtchn);
                buttonlist[i] = zeroed();
            }
        }
    }
}

/// Special Stuff that can not be categorized.
pub unsafe fn EV_DoDonut(line: *mut line_t) -> i32 {
    let mut secnum = -1;
    let mut rtn = 0;
    loop {
        secnum = P_FindSectorFromLineTag(line, secnum);
        if secnum < 0 {
            break;
        }
        let s1 = sectors.add(secnum as usize);

        // ALREADY MOVING?  IF SO, KEEP GOING...
        if !(*s1).specialdata.is_null() {
            continue;
        }

        rtn = 1;
        let s2 = getNextSector(*(*s1).lines, s1);
        for i in 0..(*s2).linecount as usize {
            let li = *(*s2).lines.add(i);
            // (sic) `!flags & ML_TWOSIDED` in the original is always 0
            if ((((*li).flags == 0) as i32) & ML_TWOSIDED) != 0 || (*li).backsector == s1 {
                continue;
            }
            let s3 = (*li).backsector;

            // Spawn rising slime
            let floor = Z_Malloc(size_of::<floormove_t>() as i32, PU_LEVSPEC, null_mut()) as *mut floormove_t;
            P_AddThinker(&raw mut (*floor).thinker);
            (*s2).specialdata = floor as *mut c_void;
            (*floor).thinker.function = think!(T_MoveFloor as unsafe fn(*mut floormove_t));
            (*floor).type_ = donutRaise;
            (*floor).crush = false;
            (*floor).direction = 1;
            (*floor).sector = s2;
            (*floor).speed = FLOORSPEED / 2;
            (*floor).texture = (*s3).floorpic;
            (*floor).newspecial = 0;
            (*floor).floordestheight = (*s3).floorheight;

            // Spawn lowering donut-hole
            let floor = Z_Malloc(size_of::<floormove_t>() as i32, PU_LEVSPEC, null_mut()) as *mut floormove_t;
            P_AddThinker(&raw mut (*floor).thinker);
            (*s1).specialdata = floor as *mut c_void;
            (*floor).thinker.function = think!(T_MoveFloor as unsafe fn(*mut floormove_t));
            (*floor).type_ = lowerFloor;
            (*floor).crush = false;
            (*floor).direction = -1;
            (*floor).sector = s1;
            (*floor).speed = FLOORSPEED / 2;
            (*floor).floordestheight = (*s3).floorheight;
            break;
        }
    }
    rtn
}

// SPECIAL SPAWNING
pub static mut numlinespecials: i16 = 0;
pub static mut linespeciallist: [*mut line_t; MAXLINEANIMS] = [null_mut(); MAXLINEANIMS];

/// After the map has been loaded, scan for specials that spawn thinkers.
/// Parses command line parameters.
pub unsafe fn P_SpawnSpecials() {
    // See if -TIMER needs to be used.
    levelTimer = false;

    let i = M_CheckParm(c!("-avg"));
    if i != 0 && deathmatch != 0 {
        levelTimer = true;
        levelTimeCount = 20 * 60 * 35;
    }

    let i = M_CheckParm(c!("-timer"));
    if i != 0 && deathmatch != 0 {
        let time = atoi(argv(i + 1)) * 60 * 35;
        levelTimer = true;
        levelTimeCount = time;
    }

    // Init special SECTORs.
    for i in 0..numsectors {
        let sector = sectors.add(i as usize);
        if (*sector).special == 0 {
            continue;
        }
        match (*sector).special {
            1 => P_SpawnLightFlash(sector),               // FLICKERING LIGHTS
            2 => P_SpawnStrobeFlash(sector, FASTDARK, 0), // STROBE FAST
            3 => P_SpawnStrobeFlash(sector, SLOWDARK, 0), // STROBE SLOW
            4 => {
                // STROBE FAST/DEATH SLIME
                P_SpawnStrobeFlash(sector, FASTDARK, 0);
                (*sector).special = 4;
            }
            8 => P_SpawnGlowingLight(sector), // GLOWING LIGHT
            9 => totalsecret += 1,            // SECRET SECTOR
            10 => P_SpawnDoorCloseIn30(sector), // DOOR CLOSE IN 30 SECONDS
            12 => P_SpawnStrobeFlash(sector, SLOWDARK, 1), // SYNC STROBE SLOW
            13 => P_SpawnStrobeFlash(sector, FASTDARK, 1), // SYNC STROBE FAST
            14 => P_SpawnDoorRaiseIn5Mins(sector, i), // DOOR RAISE IN 5 MINUTES
            17 => P_SpawnFireFlicker(sector),
            _ => {}
        }
    }

    // Init line EFFECTs
    numlinespecials = 0;
    for i in 0..numlines as usize {
        if (*lines.add(i)).special == 48 && (numlinespecials as usize) < MAXLINEANIMS {
            // EFFECT FIRSTCOL SCROLL+
            linespeciallist[numlinespecials as usize] = lines.add(i);
            numlinespecials += 1;
        }
    }

    // Init other misc stuff
    for i in 0..MAXCEILINGS {
        activeceilings[i] = null_mut();
    }
    for i in 0..MAXPLATS {
        activeplats[i] = null_mut();
    }
    for i in 0..MAXBUTTONS {
        buttonlist[i] = zeroed();
    }
}
