//! f_finale.c: game completion, final screen animation.

use crate::*;
use core::ptr::null_mut;

/// Stage of animation: 0 = text, 1 = art screen, 2 = character cast
pub static mut finalestage: i32 = 0;
pub static mut finalecount: i32 = 0;

const TEXTSPEED: i32 = 3;
const TEXTWAIT: i32 = 250;

pub static mut finaletext: *const u8 = core::ptr::null();
pub static mut finaleflat: *const u8 = core::ptr::null();

pub unsafe fn F_StartFinale() {
    gameaction = ga_nothing;
    gamestate = GS_FINALE;
    viewactive = false;
    automapactive = false;

    // Okay - IWAD dependend stuff. This has been changed severly, and
    // some stuff might have changed in the process.
    match gamemode {
        // DOOM 1 - E1, E3 or E4, but each nine missions
        shareware | registered | retail => {
            S_ChangeMusic(mus_victor, 1);
            match gameepisode {
                1 => {
                    finaleflat = c!("FLOOR4_8");
                    finaletext = E1TEXT;
                }
                2 => {
                    finaleflat = c!("SFLR6_1");
                    finaletext = E2TEXT;
                }
                3 => {
                    finaleflat = c!("MFLR8_4");
                    finaletext = E3TEXT;
                }
                4 => {
                    finaleflat = c!("MFLR8_3");
                    finaletext = E4TEXT;
                }
                _ => {} // Ouch.
            }
        }
        // DOOM II and missions packs with E1, M34
        commercial => {
            S_ChangeMusic(mus_read_m, 1);
            match gamemap {
                6 => {
                    finaleflat = c!("SLIME16");
                    finaletext = C1TEXT;
                }
                11 => {
                    finaleflat = c!("RROCK14");
                    finaletext = C2TEXT;
                }
                20 => {
                    finaleflat = c!("RROCK07");
                    finaletext = C3TEXT;
                }
                30 => {
                    finaleflat = c!("RROCK17");
                    finaletext = C4TEXT;
                }
                15 => {
                    finaleflat = c!("RROCK13");
                    finaletext = C5TEXT;
                }
                31 => {
                    finaleflat = c!("RROCK19");
                    finaletext = C6TEXT;
                }
                _ => {} // Ouch.
            }
        }
        // Indeterminate.
        _ => {
            S_ChangeMusic(mus_read_m, 1);
            finaleflat = c!("F_SKY1"); // Not used anywhere else.
            finaletext = C1TEXT; // FIXME - other text, music?
        }
    }

    finalestage = 0;
    finalecount = 0;
}

pub unsafe fn F_Responder(event: *mut event_t) -> boolean {
    if finalestage == 2 {
        return F_CastResponder(event);
    }
    false
}

pub unsafe fn F_Ticker() {
    // check for skipping
    if gamemode == commercial && finalecount > 50 {
        // go on to the next level
        let mut i = 0;
        while i < MAXPLAYERS {
            if players[i].cmd.buttons != 0 {
                break;
            }
            i += 1;
        }

        if i < MAXPLAYERS {
            if gamemap == 30 {
                F_StartCast();
            } else {
                gameaction = ga_worlddone;
            }
        }
    }

    // advance animation
    finalecount += 1;

    if finalestage == 2 {
        F_CastTicker();
        return;
    }

    if gamemode == commercial {
        return;
    }

    if finalestage == 0 && finalecount > strlen(finaletext) as i32 * TEXTSPEED + TEXTWAIT {
        finalecount = 0;
        finalestage = 1;
        wipegamestate = -1; // force a wipe
        if gameepisode == 3 {
            S_StartMusic(mus_bunny);
        }
    }
}

pub unsafe fn F_TextWrite() {
    // erase the entire screen to a tiled background
    let src = W_CacheLumpName(finaleflat, PU_CACHE) as *mut u8;
    let mut dest = screens[0];

    for y in 0..SCREENHEIGHT {
        for _x in 0..(SCREENWIDTH / 64) {
            memcpy(dest, src.add(((y & 63) << 6) as usize), 64);
            dest = dest.add(64);
        }
        if SCREENWIDTH & 63 != 0 {
            memcpy(dest, src.add(((y & 63) << 6) as usize), (SCREENWIDTH & 63) as usize);
            dest = dest.add((SCREENWIDTH & 63) as usize);
        }
    }

    V_MarkRect(0, 0, SCREENWIDTH, SCREENHEIGHT);

    // draw some of the text onto the screen
    let mut cx = 10;
    let mut cy = 10;
    let mut ch = finaletext;

    let mut count = (finalecount - 10) / TEXTSPEED;
    if count < 0 {
        count = 0;
    }
    while count > 0 {
        count -= 1;
        let mut c = *ch as i32;
        ch = ch.add(1);
        if c == 0 {
            break;
        }
        if c == b'\n' as i32 {
            cx = 10;
            cy += 11;
            continue;
        }

        c = toupper(c) - HU_FONTSTART;
        if c < 0 || c > HU_FONTSIZE {
            cx += 4;
            continue;
        }

        let w = (*hu_font[c as usize]).width as i32;
        if cx + w > SCREENWIDTH {
            break;
        }
        V_DrawPatch(cx, cy, 0, hu_font[c as usize]);
        cx += w;
    }
}

// Final DOOM 2 animation. Casting by id Software. in order of appearance
#[derive(Clone, Copy)]
pub struct castinfo_t {
    pub name: *const u8,
    pub type_: mobjtype_t,
}

pub static castorder: [castinfo_t; 18] = [
    castinfo_t { name: CC_ZOMBIE, type_: MT_POSSESSED },
    castinfo_t { name: CC_SHOTGUN, type_: MT_SHOTGUY },
    castinfo_t { name: CC_HEAVY, type_: MT_CHAINGUY },
    castinfo_t { name: CC_IMP, type_: MT_TROOP },
    castinfo_t { name: CC_DEMON, type_: MT_SERGEANT },
    castinfo_t { name: CC_LOST, type_: MT_SKULL },
    castinfo_t { name: CC_CACO, type_: MT_HEAD },
    castinfo_t { name: CC_HELL, type_: MT_KNIGHT },
    castinfo_t { name: CC_BARON, type_: MT_BRUISER },
    castinfo_t { name: CC_ARACH, type_: MT_BABY },
    castinfo_t { name: CC_PAIN, type_: MT_PAIN },
    castinfo_t { name: CC_REVEN, type_: MT_UNDEAD },
    castinfo_t { name: CC_MANCU, type_: MT_FATSO },
    castinfo_t { name: CC_ARCH, type_: MT_VILE },
    castinfo_t { name: CC_SPIDER, type_: MT_SPIDER },
    castinfo_t { name: CC_CYBER, type_: MT_CYBORG },
    castinfo_t { name: CC_HERO, type_: MT_PLAYER },
    castinfo_t { name: core::ptr::null(), type_: 0 },
];

// Sync for castorder being a static of raw pointers to 'static data.
unsafe impl Sync for castinfo_t {}

pub static mut castnum: usize = 0;
pub static mut casttics: i32 = 0;
pub static mut caststate: *mut state_t = null_mut();
pub static mut castdeath: boolean = false;
pub static mut castframes: i32 = 0;
pub static mut castonmelee: i32 = 0;
pub static mut castattacking: boolean = false;

#[inline]
unsafe fn cast_info() -> &'static mobjinfo_t {
    &*(&raw const mobjinfo[castorder[castnum].type_ as usize])
}

#[inline]
unsafe fn st(n: i32) -> *mut state_t {
    &raw mut states[n as usize]
}

pub unsafe fn F_StartCast() {
    wipegamestate = -1; // force a screen wipe
    castnum = 0;
    caststate = st(cast_info().seestate);
    casttics = (*caststate).tics;
    castdeath = false;
    finalestage = 2;
    castframes = 0;
    castonmelee = 0;
    castattacking = false;
    S_ChangeMusic(mus_evil, 1);
}

pub unsafe fn F_CastTicker() {
    casttics -= 1;
    if casttics > 0 {
        return; // not time to change state yet
    }

    let mut stopattack = false;

    if (*caststate).tics == -1 || (*caststate).nextstate == S_NULL {
        // switch from deathstate to next monster
        castnum += 1;
        castdeath = false;
        if castorder[castnum].name.is_null() {
            castnum = 0;
        }
        if cast_info().seesound != 0 {
            S_StartSound(null_mut(), cast_info().seesound);
        }
        caststate = st(cast_info().seestate);
        castframes = 0;
    } else {
        // just advance to next state in animation
        if caststate == st(S_PLAY_ATK1) {
            stopattack = true; // Oh, gross hack!
        } else {
            let stn = (*caststate).nextstate;
            caststate = st(stn);
            castframes += 1;

            // sound hacks....
            let sfx = match stn {
                S_PLAY_ATK1 => sfx_dshtgn,
                S_POSS_ATK2 => sfx_pistol,
                S_SPOS_ATK2 => sfx_shotgn,
                S_VILE_ATK2 => sfx_vilatk,
                S_SKEL_FIST2 => sfx_skeswg,
                S_SKEL_FIST4 => sfx_skepch,
                S_SKEL_MISS2 => sfx_skeatk,
                S_FATT_ATK8 | S_FATT_ATK5 | S_FATT_ATK2 => sfx_firsht,
                S_CPOS_ATK2 | S_CPOS_ATK3 | S_CPOS_ATK4 => sfx_shotgn,
                S_TROO_ATK3 => sfx_claw,
                S_SARG_ATK2 => sfx_sgtatk,
                S_BOSS_ATK2 | S_BOS2_ATK2 | S_HEAD_ATK2 => sfx_firsht,
                S_SKULL_ATK2 => sfx_sklatk,
                S_SPID_ATK2 | S_SPID_ATK3 => sfx_shotgn,
                S_BSPI_ATK2 => sfx_plasma,
                S_CYBER_ATK2 | S_CYBER_ATK4 | S_CYBER_ATK6 => sfx_rlaunc,
                S_PAIN_ATK3 => sfx_sklatk,
                _ => 0,
            };

            if sfx != 0 {
                S_StartSound(null_mut(), sfx);
            }
        }
    }

    if !stopattack {
        if castframes == 12 {
            // go into attack frame
            castattacking = true;
            if castonmelee != 0 {
                caststate = st(cast_info().meleestate);
            } else {
                caststate = st(cast_info().missilestate);
            }
            castonmelee ^= 1;
            if caststate == st(S_NULL) {
                if castonmelee != 0 {
                    caststate = st(cast_info().meleestate);
                } else {
                    caststate = st(cast_info().missilestate);
                }
            }
        }

        if castattacking && (castframes == 24 || caststate == st(cast_info().seestate)) {
            stopattack = true;
        }
    }

    if stopattack {
        castattacking = false;
        castframes = 0;
        caststate = st(cast_info().seestate);
    }

    casttics = (*caststate).tics;
    if casttics == -1 {
        casttics = 15;
    }
}

pub unsafe fn F_CastResponder(ev: *mut event_t) -> boolean {
    if (*ev).type_ != ev_keydown {
        return false;
    }

    if castdeath {
        return true; // already in dying frames
    }

    // go into death frame
    castdeath = true;
    caststate = st(cast_info().deathstate);
    casttics = (*caststate).tics;
    castframes = 0;
    castattacking = false;
    if cast_info().deathsound != 0 {
        S_StartSound(null_mut(), cast_info().deathsound);
    }
    true
}

pub unsafe fn F_CastPrint(text: *const u8) {
    // find width
    let mut ch = text;
    let mut width = 0;

    while !ch.is_null() {
        let mut c = *ch as i32;
        ch = ch.add(1);
        if c == 0 {
            break;
        }
        c = toupper(c) - HU_FONTSTART;
        if c < 0 || c > HU_FONTSIZE {
            width += 4;
            continue;
        }
        width += (*hu_font[c as usize]).width as i32;
    }

    // draw it
    let mut cx = 160 - width / 2;
    ch = text;
    while !ch.is_null() {
        let mut c = *ch as i32;
        ch = ch.add(1);
        if c == 0 {
            break;
        }
        c = toupper(c) - HU_FONTSTART;
        if c < 0 || c > HU_FONTSIZE {
            cx += 4;
            continue;
        }
        let w = (*hu_font[c as usize]).width as i32;
        V_DrawPatch(cx, 180, 0, hu_font[c as usize]);
        cx += w;
    }
}

pub unsafe fn F_CastDrawer() {
    // erase the entire screen to a background
    V_DrawPatch(0, 0, 0, W_CacheLumpName(c!("BOSSBACK"), PU_CACHE) as *mut patch_t);

    F_CastPrint(castorder[castnum].name);

    // draw the current frame in the middle of the screen
    let sprdef = sprites.add((*caststate).sprite as usize);
    let sprframe = (*sprdef).spriteframes.add(((*caststate).frame & FF_FRAMEMASK) as usize);
    let lump = (*sprframe).lump[0] as i32;
    let flip = (*sprframe).flip[0] != 0;

    let patch = W_CacheLumpNum(lump + firstspritelump, PU_CACHE) as *mut patch_t;
    if flip {
        V_DrawPatchFlipped(160, 170, 0, patch);
    } else {
        V_DrawPatch(160, 170, 0, patch);
    }
}

pub unsafe fn F_DrawPatchCol(x: i32, patch: *mut patch_t, col: i32) {
    let mut column = (patch as *mut u8).add(patch_t::colofs(patch, col) as usize) as *mut column_t;
    let desttop = screens[0].add(x as usize);

    // step through the posts in a column
    while (*column).topdelta != 0xff {
        let mut source = (column as *mut u8).add(3);
        let mut dest = desttop.add((*column).topdelta as usize * SCREENWIDTH as usize);
        let mut count = (*column).length;

        while count > 0 {
            *dest = *source;
            source = source.add(1);
            dest = dest.add(SCREENWIDTH as usize);
            count -= 1;
        }
        column = (column as *mut u8).add((*column).length as usize + 4) as *mut column_t;
    }
}

static mut laststage: i32 = 0;

pub unsafe fn F_BunnyScroll() {
    let p1 = W_CacheLumpName(c!("PFUB2"), PU_LEVEL) as *mut patch_t;
    let p2 = W_CacheLumpName(c!("PFUB1"), PU_LEVEL) as *mut patch_t;

    V_MarkRect(0, 0, SCREENWIDTH, SCREENHEIGHT);

    let scrolled = (320 - (finalecount - 230) / 2).clamp(0, 320);

    for x in 0..SCREENWIDTH {
        if x + scrolled < 320 {
            F_DrawPatchCol(x, p1, x + scrolled);
        } else {
            F_DrawPatchCol(x, p2, x + scrolled - 320);
        }
    }

    if finalecount < 1130 {
        return;
    }
    if finalecount < 1180 {
        V_DrawPatch(
            (SCREENWIDTH - 13 * 8) / 2,
            (SCREENHEIGHT - 8 * 8) / 2,
            0,
            W_CacheLumpName(c!("END0"), PU_CACHE) as *mut patch_t,
        );
        laststage = 0;
        return;
    }

    let mut stage = (finalecount - 1180) / 5;
    if stage > 6 {
        stage = 6;
    }
    if stage > laststage {
        S_StartSound(null_mut(), sfx_pistol);
        laststage = stage;
    }

    let mut name = [0u8; 10];
    sprintf!(name.as_mut_ptr(), "END{}", stage);
    V_DrawPatch(
        (SCREENWIDTH - 13 * 8) / 2,
        (SCREENHEIGHT - 8 * 8) / 2,
        0,
        W_CacheLumpName(name.as_ptr(), PU_CACHE) as *mut patch_t,
    );
}

pub unsafe fn F_Drawer() {
    if finalestage == 2 {
        F_CastDrawer();
        return;
    }

    if finalestage == 0 {
        F_TextWrite();
    } else {
        let pic = |n: *const u8| W_CacheLumpName(n, PU_CACHE) as *mut patch_t;
        match gameepisode {
            1 => {
                if gamemode == retail {
                    V_DrawPatch(0, 0, 0, pic(c!("CREDIT")));
                } else {
                    V_DrawPatch(0, 0, 0, pic(c!("HELP2")));
                }
            }
            2 => V_DrawPatch(0, 0, 0, pic(c!("VICTORY2"))),
            3 => F_BunnyScroll(),
            4 => V_DrawPatch(0, 0, 0, pic(c!("ENDPIC"))),
            _ => {}
        }
    }
}
