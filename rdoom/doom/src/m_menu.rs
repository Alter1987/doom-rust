//! m_menu.c: DOOM selection menu, options, episode etc. Sliders and icons.
//! Kinda widget stuff.

use crate::*;
use core::ptr::null_mut;

/// has default
pub static mut mouseSensitivity: i32 = 0;
/// Show messages has default, 0 = off, 1 = on
pub static mut showMessages: i32 = 0;
/// FPS counter (rdoom addition), 0 = off, 1 = on
pub static mut showFPS: i32 = 0;
/// FPS cap (rdoom addition), 0 = uncapped, 1 = 35 like the original
pub static mut fpsCap: i32 = 0;
/// Blocky mode, has default, 0 = high, 1 = normal
pub static mut detailLevel: i32 = 0;
/// has default
pub static mut screenblocks: i32 = 0;
/// temp for screenblocks (0-9)
pub static mut screenSize: i32 = 0;
/// -1 = no quicksave slot picked!
pub static mut quickSaveSlot: i32 = 0;
/// 1 = message to be printed
pub static mut messageToPrint: i32 = 0;
/// ...and here is the message string!
pub static mut messageString: *const u8 = core::ptr::null();
/// message x & y
pub static mut messx: i32 = 0;
pub static mut messy: i32 = 0;
pub static mut messageLastMenuActive: boolean = false;
/// timed message = no input from user
pub static mut messageNeedsInput: boolean = false;

pub static mut messageRoutine: Option<unsafe fn(i32)> = None;

pub static mut gammamsg: [*const u8; 5] = [GAMMALVL0, GAMMALVL1, GAMMALVL2, GAMMALVL3, GAMMALVL4];

// we are going to be entering a savegame string
pub static mut saveStringEnter: i32 = 0;
/// which slot to save in
pub static mut saveSlot: i32 = 0;
/// which char we're editing
pub static mut saveCharIndex: i32 = 0;
/// old save description before edit
pub static mut saveOldString: [u8; SAVESTRINGSIZE] = [0; SAVESTRINGSIZE];

pub static mut inhelpscreens: boolean = false;
pub static mut menuactive: boolean = false;

const SKULLXOFF: i32 = -32;
const LINEHEIGHT: i32 = 16;

pub static mut savegamestrings: [[u8; SAVESTRINGSIZE]; 10] = [[0; SAVESTRINGSIZE]; 10];

pub static mut endstring: [u8; 160] = [0; 160];

// MENU TYPEDEFS
#[derive(Clone, Copy)]
pub struct menuitem_t {
    /// 0 = no cursor here, 1 = ok, 2 = arrows ok
    pub status: i16,
    pub name: [u8; 10],
    /// choice = menu item #. if status = 2, choice=0:leftarrow,1:rightarrow
    pub routine: Option<unsafe fn(i32)>,
    /// hotkey in menu
    pub alphaKey: u8,
}

pub struct menu_t {
    /// # of menu items
    pub numitems: i16,
    /// previous menu
    pub prevMenu: *mut menu_t,
    /// menu items
    pub menuitems: *mut menuitem_t,
    /// draw routine
    pub routine: Option<unsafe fn()>,
    /// x,y of menu
    pub x: i16,
    pub y: i16,
    /// last item user was on in menu
    pub lastOn: i16,
}

/// menu item skull is on
pub static mut itemOn: i16 = 0;
/// skull animation counter
pub static mut skullAnimCounter: i16 = 0;
/// which skull to draw
pub static mut whichSkull: i16 = 0;

/// graphic name of skulls
static mut skullName: [*const u8; 2] = [c!("M_SKULL1"), c!("M_SKULL2")];

/// current menudef
pub static mut currentMenu: *mut menu_t = null_mut();

const fn nm(s: &[u8]) -> [u8; 10] {
    let mut n = [0u8; 10];
    let mut i = 0;
    while i < s.len() {
        n[i] = s[i];
        i += 1;
    }
    n
}

const fn mi(status: i16, name: &[u8], routine: Option<unsafe fn(i32)>, key: u8) -> menuitem_t {
    menuitem_t { status, name: nm(name), routine, alphaKey: key }
}

// DOOM MENU
const newgame: i32 = 0;
const options: i32 = 1;
const loadgame: i32 = 2;
const savegame: i32 = 3;
const readthis: i32 = 4;
const quitdoom: i32 = 5;
const main_end: i16 = 6;

pub static mut MainMenu: [menuitem_t; 6] = [
    mi(1, b"M_NGAME", Some(M_NewGame), b'n'),
    mi(1, b"M_OPTION", Some(M_Options), b'o'),
    mi(1, b"M_LOADG", Some(M_LoadGame), b'l'),
    mi(1, b"M_SAVEG", Some(M_SaveGame), b's'),
    // Another hickup with Special edition.
    mi(1, b"M_RDTHIS", Some(M_ReadThis), b'r'),
    mi(1, b"M_QUITG", Some(M_QuitDOOM), b'q'),
];

pub static mut MainDef: menu_t = menu_t {
    numitems: main_end,
    prevMenu: null_mut(),
    menuitems: (&raw mut MainMenu) as *mut menuitem_t,
    routine: Some(M_DrawMainMenu),
    x: 97,
    y: 64,
    lastOn: 0,
};

// EPISODE SELECT
const ep_end: i16 = 4;

pub static mut EpisodeMenu: [menuitem_t; 4] = [
    mi(1, b"M_EPI1", Some(M_Episode), b'k'),
    mi(1, b"M_EPI2", Some(M_Episode), b't'),
    mi(1, b"M_EPI3", Some(M_Episode), b'i'),
    mi(1, b"M_EPI4", Some(M_Episode), b't'),
];

pub static mut EpiDef: menu_t = menu_t {
    numitems: ep_end,                // # of menu items
    prevMenu: &raw mut MainDef,      // previous menu
    menuitems: (&raw mut EpisodeMenu) as *mut menuitem_t, // menuitem_t ->
    routine: Some(M_DrawEpisode),    // drawing routine ->
    x: 48,
    y: 63, // x,y
    lastOn: 0, // lastOn
};

// NEW GAME
const killthings: i32 = 0;
const toorough: i32 = 1;
const hurtme: i32 = 2;
const violence: i32 = 3;
const nightmare: i32 = 4;
const newg_end: i16 = 5;

pub static mut NewGameMenu: [menuitem_t; 5] = [
    mi(1, b"M_JKILL", Some(M_ChooseSkill), b'i'),
    mi(1, b"M_ROUGH", Some(M_ChooseSkill), b'h'),
    mi(1, b"M_HURT", Some(M_ChooseSkill), b'h'),
    mi(1, b"M_ULTRA", Some(M_ChooseSkill), b'u'),
    mi(1, b"M_NMARE", Some(M_ChooseSkill), b'n'),
];

pub static mut NewDef: menu_t = menu_t {
    numitems: newg_end,             // # of menu items
    prevMenu: &raw mut EpiDef,      // previous menu
    menuitems: (&raw mut NewGameMenu) as *mut menuitem_t, // menuitem_t ->
    routine: Some(M_DrawNewGame),   // drawing routine ->
    x: 48,
    y: 63, // x,y
    lastOn: hurtme as i16, // lastOn
};

// OPTIONS MENU
const endgame: i32 = 0;
const messages: i32 = 1;
const detail: i32 = 2;
const scrnsize: i32 = 3;
const option_empty1: i32 = 4;
const mousesens: i32 = 5;
const option_empty2: i32 = 6;
const soundvol: i32 = 7;
const moreset: i32 = 8;
const opt_end: i16 = 9;

pub static mut OptionsMenu: [menuitem_t; 9] = [
    mi(1, b"M_ENDGAM", Some(M_EndGame), b'e'),
    mi(1, b"M_MESSG", Some(M_ChangeMessages), b'm'),
    mi(1, b"M_DETAIL", Some(M_ChangeDetail), b'g'),
    mi(2, b"M_SCRNSZ", Some(M_SizeDisplay), b's'),
    mi(-1, b"", None, 0),
    mi(2, b"M_MSENS", Some(M_ChangeSensitivity), b'm'),
    mi(-1, b"", None, 0),
    mi(1, b"M_SVOL", Some(M_Sound), b's'),
    mi(1, b"", Some(M_MoreSettings), b'r'), // no IWAD patch: M_DrawOptions writes it
];

pub static mut OptionsDef: menu_t = menu_t {
    numitems: opt_end,
    prevMenu: &raw mut MainDef,
    menuitems: (&raw mut OptionsMenu) as *mut menuitem_t,
    routine: Some(M_DrawOptions),
    x: 60,
    y: 21, // 37 in linuxdoom: moved up so the extra row clears the status bar
    lastOn: 0,
};

// MORE SETTINGS MENU (rdoom addition)
const more_fps: i32 = 0;
const more_cap: i32 = 1;
const more_full: i32 = 2;
const more_ctrl: i32 = 3;
const more_end: i16 = 4;

pub static mut MoreMenu: [menuitem_t; 4] = [
    mi(1, b"", Some(M_ChangeFPS), b'f'),
    mi(1, b"", Some(M_ChangeFPSCap), b'p'),
    mi(1, b"", Some(M_ChangeFullscreen), b's'),
    mi(1, b"", Some(M_ChangeControls), b'c'),
];

pub static mut MoreDef: menu_t = menu_t {
    numitems: more_end,
    prevMenu: &raw mut OptionsDef,
    menuitems: (&raw mut MoreMenu) as *mut menuitem_t,
    routine: Some(M_DrawMore),
    x: 70,
    y: 36,
    lastOn: 0,
};

// Read This! MENU 1 & 2
pub static mut ReadMenu1: [menuitem_t; 1] = [mi(1, b"", Some(M_ReadThis2), 0)];

pub static mut ReadDef1: menu_t = menu_t {
    numitems: 1,
    prevMenu: &raw mut MainDef,
    menuitems: (&raw mut ReadMenu1) as *mut menuitem_t,
    routine: Some(M_DrawReadThis1),
    x: 280,
    y: 185,
    lastOn: 0,
};

pub static mut ReadMenu2: [menuitem_t; 1] = [mi(1, b"", Some(M_FinishReadThis), 0)];

pub static mut ReadDef2: menu_t = menu_t {
    numitems: 1,
    prevMenu: &raw mut ReadDef1,
    menuitems: (&raw mut ReadMenu2) as *mut menuitem_t,
    routine: Some(M_DrawReadThis2),
    x: 330,
    y: 175,
    lastOn: 0,
};

// SOUND VOLUME MENU
const sfx_vol: i32 = 0;
const sfx_empty1: i32 = 1;
const music_vol: i32 = 2;
const sfx_empty2: i32 = 3;
const sound_end: i16 = 4;

pub static mut SoundMenu: [menuitem_t; 4] = [
    mi(2, b"M_SFXVOL", Some(M_SfxVol), b's'),
    mi(-1, b"", None, 0),
    mi(2, b"M_MUSVOL", Some(M_MusicVol), b'm'),
    mi(-1, b"", None, 0),
];

pub static mut SoundDef: menu_t = menu_t {
    numitems: sound_end,
    prevMenu: &raw mut OptionsDef,
    menuitems: (&raw mut SoundMenu) as *mut menuitem_t,
    routine: Some(M_DrawSound),
    x: 80,
    y: 64,
    lastOn: 0,
};

// LOAD GAME MENU
const load_end: i32 = 6;

pub static mut LoadMenu: [menuitem_t; 6] = [
    mi(1, b"", Some(M_LoadSelect), b'1'),
    mi(1, b"", Some(M_LoadSelect), b'2'),
    mi(1, b"", Some(M_LoadSelect), b'3'),
    mi(1, b"", Some(M_LoadSelect), b'4'),
    mi(1, b"", Some(M_LoadSelect), b'5'),
    mi(1, b"", Some(M_LoadSelect), b'6'),
];

pub static mut LoadDef: menu_t = menu_t {
    numitems: load_end as i16,
    prevMenu: &raw mut MainDef,
    menuitems: (&raw mut LoadMenu) as *mut menuitem_t,
    routine: Some(M_DrawLoad),
    x: 80,
    y: 54,
    lastOn: 0,
};

// SAVE GAME MENU
pub static mut SaveMenu: [menuitem_t; 6] = [
    mi(1, b"", Some(M_SaveSelect), b'1'),
    mi(1, b"", Some(M_SaveSelect), b'2'),
    mi(1, b"", Some(M_SaveSelect), b'3'),
    mi(1, b"", Some(M_SaveSelect), b'4'),
    mi(1, b"", Some(M_SaveSelect), b'5'),
    mi(1, b"", Some(M_SaveSelect), b'6'),
];

pub static mut SaveDef: menu_t = menu_t {
    numitems: load_end as i16,
    prevMenu: &raw mut MainDef,
    menuitems: (&raw mut SaveMenu) as *mut menuitem_t,
    routine: Some(M_DrawSave),
    x: 80,
    y: 54,
    lastOn: 0,
};

#[inline]
unsafe fn patch(name: *const u8) -> *mut patch_t {
    W_CacheLumpName(name, PU_CACHE) as *mut patch_t
}

unsafe fn savename(slot: i32) -> String {
    if M_CheckParm(c!("-cdrom")) != 0 {
        format!("c:\\doomdata\\{}{}.dsg", SAVEGAMENAME, slot)
    } else {
        format!("{}{}.dsg", SAVEGAMENAME, slot)
    }
}

/// read the strings from the savegame files
pub unsafe fn M_ReadSaveStrings() {
    use std::io::Read;
    for i in 0..load_end as usize {
        match std::fs::File::open(savename(i as i32)) {
            Err(_) => {
                strcpy(savegamestrings[i].as_mut_ptr(), EMPTYSTRING);
                LoadMenu[i].status = 0;
            }
            Ok(mut f) => {
                let _ = f.read(&mut savegamestrings[i]);
                LoadMenu[i].status = 1;
            }
        }
    }
}

pub unsafe fn M_DrawLoad() {
    V_DrawPatchDirect(72, 28, 0, patch(c!("M_LOADG")));
    for i in 0..load_end {
        let y = LoadDef.y as i32 + LINEHEIGHT * i;
        M_DrawSaveLoadBorder(LoadDef.x as i32, y);
        M_WriteText(LoadDef.x as i32, y, savegamestrings[i as usize].as_ptr());
    }
}

/// Draw border for the savegame description.
pub unsafe fn M_DrawSaveLoadBorder(mut x: i32, y: i32) {
    V_DrawPatchDirect(x - 8, y + 7, 0, patch(c!("M_LSLEFT")));
    for _ in 0..24 {
        V_DrawPatchDirect(x, y + 7, 0, patch(c!("M_LSCNTR")));
        x += 8;
    }
    V_DrawPatchDirect(x, y + 7, 0, patch(c!("M_LSRGHT")));
}

/// User wants to load this game.
pub unsafe fn M_LoadSelect(choice: i32) {
    let name = leak_cstr(&savename(choice));
    G_LoadGame(name);
    free(name);
    M_ClearMenus();
}

/// Selected from DOOM menu.
pub unsafe fn M_LoadGame(_choice: i32) {
    if netgame {
        M_StartMessage(LOADNET, None, false);
        return;
    }
    M_SetupNextMenu(&raw mut LoadDef);
    M_ReadSaveStrings();
}

pub unsafe fn M_DrawSave() {
    V_DrawPatchDirect(72, 28, 0, patch(c!("M_SAVEG")));
    for i in 0..load_end {
        let y = LoadDef.y as i32 + LINEHEIGHT * i;
        M_DrawSaveLoadBorder(LoadDef.x as i32, y);
        M_WriteText(LoadDef.x as i32, y, savegamestrings[i as usize].as_ptr());
    }

    if saveStringEnter != 0 {
        let i = M_StringWidth(savegamestrings[saveSlot as usize].as_ptr());
        M_WriteText(LoadDef.x as i32 + i, LoadDef.y as i32 + LINEHEIGHT * saveSlot, c!("_"));
    }
}

/// M_Responder calls this when user is finished.
pub unsafe fn M_DoSave(slot: i32) {
    G_SaveGame(slot, savegamestrings[slot as usize].as_ptr());
    M_ClearMenus();

    // PICK QUICKSAVE SLOT YET?
    if quickSaveSlot == -2 {
        quickSaveSlot = slot;
    }
}

/// User wants to save. Start string input for M_Responder.
pub unsafe fn M_SaveSelect(choice: i32) {
    // we are going to be intercepting all chars
    saveStringEnter = 1;

    saveSlot = choice;
    let s = savegamestrings[choice as usize].as_mut_ptr();
    strcpy(saveOldString.as_mut_ptr(), s);
    if strcmp(s, EMPTYSTRING) == 0 {
        *s = 0;
    }
    saveCharIndex = strlen(s) as i32;
}

/// Selected from DOOM menu.
pub unsafe fn M_SaveGame(_choice: i32) {
    if !usergame {
        M_StartMessage(SAVEDEAD, None, false);
        return;
    }
    if gamestate != GS_LEVEL {
        return;
    }
    M_SetupNextMenu(&raw mut SaveDef);
    M_ReadSaveStrings();
}

// M_QuickSave
pub static mut tempstring: [u8; 80] = [0; 80];

/// Format one of the "%s" prompt strings with a savegame description.
unsafe fn fmt_prompt(fmt: &str, arg: *const u8) {
    let s = fmt.replacen("%s", &cstr(arg), 1);
    let s: String = s.chars().take(79).collect();
    write_cstr(tempstring.as_mut_ptr(), &s);
}

pub unsafe fn M_QuickSaveResponse(ch: i32) {
    if ch == b'y' as i32 {
        M_DoSave(quickSaveSlot);
        S_StartSound(null_mut(), sfx_swtchx);
    }
}

pub unsafe fn M_QuickSave() {
    if !usergame {
        S_StartSound(null_mut(), sfx_oof);
        return;
    }
    if gamestate != GS_LEVEL {
        return;
    }
    if quickSaveSlot < 0 {
        M_StartControlPanel();
        M_ReadSaveStrings();
        M_SetupNextMenu(&raw mut SaveDef);
        quickSaveSlot = -2; // means to pick a slot now
        return;
    }
    fmt_prompt(QSPROMPT_STR, savegamestrings[quickSaveSlot as usize].as_ptr());
    M_StartMessage(tempstring.as_ptr(), Some(M_QuickSaveResponse), true);
}

pub unsafe fn M_QuickLoadResponse(ch: i32) {
    if ch == b'y' as i32 {
        M_LoadSelect(quickSaveSlot);
        S_StartSound(null_mut(), sfx_swtchx);
    }
}

pub unsafe fn M_QuickLoad() {
    if netgame {
        M_StartMessage(QLOADNET, None, false);
        return;
    }
    if quickSaveSlot < 0 {
        M_StartMessage(QSAVESPOT, None, false);
        return;
    }
    fmt_prompt(QLPROMPT_STR, savegamestrings[quickSaveSlot as usize].as_ptr());
    M_StartMessage(tempstring.as_ptr(), Some(M_QuickLoadResponse), true);
}

/// Read This Menus. Had a "quick hack to fix romero bug".
pub unsafe fn M_DrawReadThis1() {
    inhelpscreens = true;
    match gamemode {
        commercial => V_DrawPatchDirect(0, 0, 0, patch(c!("HELP"))),
        shareware | registered | retail => V_DrawPatchDirect(0, 0, 0, patch(c!("HELP1"))),
        _ => {}
    }
}

/// Read This Menus - optional second page.
pub unsafe fn M_DrawReadThis2() {
    inhelpscreens = true;
    match gamemode {
        retail | commercial => {
            // This hack keeps us from having to change menus.
            V_DrawPatchDirect(0, 0, 0, patch(c!("CREDIT")));
        }
        shareware | registered => V_DrawPatchDirect(0, 0, 0, patch(c!("HELP2"))),
        _ => {}
    }
}

/// Change Sfx & Music volumes.
pub unsafe fn M_DrawSound() {
    V_DrawPatchDirect(60, 38, 0, patch(c!("M_SVOL")));
    M_DrawThermo(SoundDef.x as i32, SoundDef.y as i32 + LINEHEIGHT * (sfx_vol + 1), 16, snd_SfxVolume);
    M_DrawThermo(SoundDef.x as i32, SoundDef.y as i32 + LINEHEIGHT * (music_vol + 1), 16, snd_MusicVolume);
}

pub unsafe fn M_Sound(_choice: i32) {
    M_SetupNextMenu(&raw mut SoundDef);
}

pub unsafe fn M_SfxVol(choice: i32) {
    match choice {
        0 => {
            if snd_SfxVolume != 0 {
                snd_SfxVolume -= 1;
            }
        }
        1 => {
            if snd_SfxVolume < 15 {
                snd_SfxVolume += 1;
            }
        }
        _ => {}
    }
    S_SetSfxVolume(snd_SfxVolume /* *8 */);
}

pub unsafe fn M_MusicVol(choice: i32) {
    match choice {
        0 => {
            if snd_MusicVolume != 0 {
                snd_MusicVolume -= 1;
            }
        }
        1 => {
            if snd_MusicVolume < 15 {
                snd_MusicVolume += 1;
            }
        }
        _ => {}
    }
    S_SetMusicVolume(snd_MusicVolume /* *8 */);
}

pub unsafe fn M_DrawMainMenu() {
    V_DrawPatchDirect(94, 2, 0, patch(c!("M_DOOM")));
}

pub unsafe fn M_DrawNewGame() {
    V_DrawPatchDirect(96, 14, 0, patch(c!("M_NEWG")));
    V_DrawPatchDirect(54, 38, 0, patch(c!("M_SKILL")));
}

pub unsafe fn M_NewGame(_choice: i32) {
    if netgame && !demoplayback {
        M_StartMessage(NEWGAME, None, false);
        return;
    }
    if gamemode == commercial {
        M_SetupNextMenu(&raw mut NewDef);
    } else {
        M_SetupNextMenu(&raw mut EpiDef);
    }
}

pub static mut epi: i32 = 0;

pub unsafe fn M_DrawEpisode() {
    V_DrawPatchDirect(54, 38, 0, patch(c!("M_EPISOD")));
}

pub unsafe fn M_VerifyNightmare(ch: i32) {
    if ch != b'y' as i32 {
        return;
    }
    G_DeferedInitNew(nightmare, epi + 1, 1);
    M_ClearMenus();
}

pub unsafe fn M_ChooseSkill(choice: i32) {
    if choice == nightmare {
        M_StartMessage(NIGHTMARE, Some(M_VerifyNightmare), true);
        return;
    }
    G_DeferedInitNew(choice, epi + 1, 1);
    M_ClearMenus();
}

pub unsafe fn M_Episode(mut choice: i32) {
    if gamemode == shareware && choice != 0 {
        M_StartMessage(SWSTRING, None, false);
        M_SetupNextMenu(&raw mut ReadDef1);
        return;
    }

    // Yet another hack...
    if gamemode == registered && choice > 2 {
        eprintln!("M_Episode: 4th episode requires UltimateDOOM");
        choice = 0;
    }

    epi = choice;
    M_SetupNextMenu(&raw mut NewDef);
}

static mut detailNames: [*const u8; 2] = [c!("M_GDHIGH"), c!("M_GDLOW")];
static mut msgNames: [*const u8; 2] = [c!("M_MSGOFF"), c!("M_MSGON")];

pub unsafe fn M_DrawOptions() {
    V_DrawPatchDirect(108, 3, 0, patch(c!("M_OPTTTL")));

    V_DrawPatchDirect(
        OptionsDef.x as i32 + 175,
        OptionsDef.y as i32 + LINEHEIGHT * detail,
        0,
        patch(detailNames[(detailLevel & 1) as usize]),
    );

    V_DrawPatchDirect(
        OptionsDef.x as i32 + 120,
        OptionsDef.y as i32 + LINEHEIGHT * messages,
        0,
        patch(msgNames[(showMessages & 1) as usize]),
    );

    M_DrawThermo(OptionsDef.x as i32, OptionsDef.y as i32 + LINEHEIGHT * (mousesens + 1), 10, mouseSensitivity);

    M_DrawThermo(OptionsDef.x as i32, OptionsDef.y as i32 + LINEHEIGHT * (scrnsize + 1), 9, screenSize);

    M_WriteText(OptionsDef.x as i32, OptionsDef.y as i32 + LINEHEIGHT * moreset + 4, c!("MORE SETTINGS..."));
}

pub unsafe fn M_MoreSettings(_choice: i32) {
    M_SetupNextMenu(&raw mut MoreDef);
}

pub unsafe fn M_DrawMore() {
    V_DrawPatchDirect(108, 12, 0, patch(c!("M_OPTTTL")));

    let (x, y) = (MoreDef.x as i32, MoreDef.y as i32);
    let modern = modernControls & 1 != 0;
    let onoff = |v: i32| if v & 1 != 0 { c!("ON") } else { c!("OFF") };
    let row = |n: i32, name: *const u8, value: *const u8| {
        M_WriteText(x, y + LINEHEIGHT * n + 4, name);
        M_WriteText(x + 120, y + LINEHEIGHT * n + 4, value);
    };
    row(more_fps, c!("FPS COUNTER"), onoff(showFPS));
    row(more_cap, c!("FPS CAP (35)"), onoff(fpsCap));
    row(more_full, c!("FULL SCREEN"), onoff(fullScreen));
    row(more_ctrl, c!("CONTROLS"), if modern { c!("MODERN") } else { c!("CLASSIC") });

    let help = if modern {
        [
            c!("WASD MOVE, SHIFT WALK"),
            c!("MOUSE TURN, LEFT CLICK FIRE"),
            c!("E OR RIGHT CLICK USE, WHEEL WEAPON"),
        ]
    } else {
        [c!("ARROWS MOVE AND TURN, SHIFT RUN"), c!("CTRL FIRE, SPACE USE"), c!("ALT STRAFE, 1-7 WEAPON")]
    };
    for (i, h) in help.iter().enumerate() {
        M_WriteText(160 - M_StringWidth(*h) / 2, 116 + 14 * i as i32, *h);
    }
}

/// Toggle between uncapped and the original 35 fps.
pub unsafe fn M_ChangeFPSCap(_choice: i32) {
    fpsCap = 1 - (fpsCap & 1);
}

pub unsafe fn M_ChangeFullscreen(_choice: i32) {
    fullScreen = 1 - (fullScreen & 1);
    I_UpdateFullscreen();
}

pub unsafe fn M_ChangeControls(_choice: i32) {
    modernControls = 1 - (modernControls & 1);
}

/// Toggle the FPS counter on/off.
pub unsafe fn M_ChangeFPS(_choice: i32) {
    showFPS = 1 - (showFPS & 1);
}

pub unsafe fn M_Options(_choice: i32) {
    M_SetupNextMenu(&raw mut OptionsDef);
}

/// Toggle messages on/off.
pub unsafe fn M_ChangeMessages(_choice: i32) {
    showMessages = 1 - showMessages;

    if showMessages == 0 {
        players[consoleplayer as usize].message = MSGOFF;
    } else {
        players[consoleplayer as usize].message = MSGON;
    }

    message_dontfuckwithme = true;
}

pub unsafe fn M_EndGameResponse(ch: i32) {
    if ch != b'y' as i32 {
        return;
    }
    (*currentMenu).lastOn = itemOn;
    M_ClearMenus();
    D_StartTitle();
}

pub unsafe fn M_EndGame(_choice: i32) {
    if !usergame {
        S_StartSound(null_mut(), sfx_oof);
        return;
    }
    if netgame {
        M_StartMessage(NETEND, None, false);
        return;
    }
    M_StartMessage(ENDGAME, Some(M_EndGameResponse), true);
}

pub unsafe fn M_ReadThis(_choice: i32) {
    M_SetupNextMenu(&raw mut ReadDef1);
}

pub unsafe fn M_ReadThis2(_choice: i32) {
    M_SetupNextMenu(&raw mut ReadDef2);
}

pub unsafe fn M_FinishReadThis(_choice: i32) {
    M_SetupNextMenu(&raw mut MainDef);
}

static quitsounds: [i32; 8] =
    [sfx_pldeth, sfx_dmpain, sfx_popain, sfx_slop, sfx_telept, sfx_posit1, sfx_posit3, sfx_sgtatk];

static quitsounds2: [i32; 8] =
    [sfx_vilact, sfx_getpow, sfx_boscub, sfx_slop, sfx_skeswg, sfx_kntdth, sfx_bspact, sfx_sgtatk];

pub unsafe fn M_QuitResponse(ch: i32) {
    if ch != b'y' as i32 {
        return;
    }
    if !netgame {
        if gamemode == commercial {
            S_StartSound(null_mut(), quitsounds2[((gametic >> 2) & 7) as usize]);
        } else {
            S_StartSound(null_mut(), quitsounds[((gametic >> 2) & 7) as usize]);
        }
        I_WaitVBL(105);
    }
    I_Quit();
}

pub unsafe fn M_QuitDOOM(_choice: i32) {
    // We pick index 0 which is language sensitive, or one at random,
    // between 1 and maximum number.
    let msg = if language != english {
        endmsg[0]
    } else {
        endmsg[((gametic % (NUM_QUITMESSAGES as i32 - 2)) + 1) as usize]
    };
    sprintf!(endstring.as_mut_ptr(), "{}\n\n{}", cstr(msg), DOSY_STR);
    M_StartMessage(endstring.as_ptr(), Some(M_QuitResponse), true);
}

pub unsafe fn M_ChangeSensitivity(choice: i32) {
    match choice {
        0 => {
            if mouseSensitivity != 0 {
                mouseSensitivity -= 1;
            }
        }
        1 => {
            if mouseSensitivity < 9 {
                mouseSensitivity += 1;
            }
        }
        _ => {}
    }
}

pub unsafe fn M_ChangeDetail(_choice: i32) {
    detailLevel = 1 - detailLevel;

    // FIXME - does not work. Remove anyway?
    eprintln!("M_ChangeDetail: low detail mode n.a.");
}

pub unsafe fn M_SizeDisplay(choice: i32) {
    match choice {
        0 => {
            if screenSize > 0 {
                screenblocks -= 1;
                screenSize -= 1;
            }
        }
        1 => {
            if screenSize < 8 {
                screenblocks += 1;
                screenSize += 1;
            }
        }
        _ => {}
    }
    R_SetViewSize(screenblocks, detailLevel);
}

// Menu Functions
pub unsafe fn M_DrawThermo(x: i32, y: i32, thermWidth: i32, thermDot: i32) {
    let mut xx = x;
    V_DrawPatchDirect(xx, y, 0, patch(c!("M_THERML")));
    xx += 8;
    for _ in 0..thermWidth {
        V_DrawPatchDirect(xx, y, 0, patch(c!("M_THERMM")));
        xx += 8;
    }
    V_DrawPatchDirect(xx, y, 0, patch(c!("M_THERMR")));

    V_DrawPatchDirect((x + 8) + thermDot * 8, y, 0, patch(c!("M_THERMO")));
}

pub unsafe fn M_DrawEmptyCell(menu: *mut menu_t, item: i32) {
    V_DrawPatchDirect((*menu).x as i32 - 10, (*menu).y as i32 + item * LINEHEIGHT - 1, 0, patch(c!("M_CELL1")));
}

pub unsafe fn M_DrawSelCell(menu: *mut menu_t, item: i32) {
    V_DrawPatchDirect((*menu).x as i32 - 10, (*menu).y as i32 + item * LINEHEIGHT - 1, 0, patch(c!("M_CELL2")));
}

pub unsafe fn M_StartMessage(string: *const u8, routine: Option<unsafe fn(i32)>, input: boolean) {
    messageLastMenuActive = menuactive;
    messageToPrint = 1;
    messageString = string;
    messageRoutine = routine;
    messageNeedsInput = input;
    menuactive = true;
}

pub unsafe fn M_StopMessage() {
    menuactive = messageLastMenuActive;
    messageToPrint = 0;
}

/// Find string width from hu_font chars.
pub unsafe fn M_StringWidth(string: *const u8) -> i32 {
    let mut w = 0;
    for i in 0..strlen(string) {
        let c = toupper(*string.add(i) as i32) - HU_FONTSTART;
        if c < 0 || c >= HU_FONTSIZE {
            w += 4;
        } else {
            w += (*hu_font[c as usize]).width as i32;
        }
    }
    w
}

/// Find string height from hu_font chars.
pub unsafe fn M_StringHeight(string: *const u8) -> i32 {
    let height = (*hu_font[0]).height as i32;
    let mut h = height;
    for i in 0..strlen(string) {
        if *string.add(i) == b'\n' {
            h += height;
        }
    }
    h
}

/// Write a string using the hu_font.
pub unsafe fn M_WriteText(x: i32, y: i32, string: *const u8) {
    let mut ch = string;
    let mut cx = x;
    let mut cy = y;

    loop {
        let mut c = *ch as i32;
        ch = ch.add(1);
        if c == 0 {
            break;
        }
        if c == b'\n' as i32 {
            cx = x;
            cy += 12;
            continue;
        }

        c = toupper(c) - HU_FONTSTART;
        if c < 0 || c >= HU_FONTSIZE {
            cx += 4;
            continue;
        }

        let w = (*hu_font[c as usize]).width as i32;
        if cx + w > SCREENWIDTH {
            break;
        }
        V_DrawPatchDirect(cx, cy, 0, hu_font[c as usize]);
        cx += w;
    }
}

// CONTROL PANEL
static mut joywait: i32 = 0;
static mut mousewait: i32 = 0;
static mut m_mousey: i32 = 0;
static mut lasty: i32 = 0;
static mut m_mousex: i32 = 0;
static mut lastx: i32 = 0;

#[inline]
unsafe fn cur_item(i: i32) -> *mut menuitem_t {
    (*currentMenu).menuitems.add(i as usize)
}

pub unsafe fn M_Responder(ev: *mut event_t) -> boolean {
    let mut ch = -1;

    if (*ev).type_ == ev_joystick && joywait < I_GetTime() {
        if (*ev).data3 == -1 {
            ch = KEY_UPARROW;
            joywait = I_GetTime() + 5;
        } else if (*ev).data3 == 1 {
            ch = KEY_DOWNARROW;
            joywait = I_GetTime() + 5;
        }

        if (*ev).data2 == -1 {
            ch = KEY_LEFTARROW;
            joywait = I_GetTime() + 2;
        } else if (*ev).data2 == 1 {
            ch = KEY_RIGHTARROW;
            joywait = I_GetTime() + 2;
        }

        if (*ev).data1 & 1 != 0 {
            ch = KEY_ENTER;
            joywait = I_GetTime() + 5;
        }
        if (*ev).data1 & 2 != 0 {
            ch = KEY_BACKSPACE;
            joywait = I_GetTime() + 5;
        }
    } else if (*ev).type_ == ev_mouse && mousewait < I_GetTime() {
        m_mousey += (*ev).data3;
        if m_mousey < lasty - 30 {
            ch = KEY_DOWNARROW;
            mousewait = I_GetTime() + 5;
            lasty -= 30;
            m_mousey = lasty;
        } else if m_mousey > lasty + 30 {
            ch = KEY_UPARROW;
            mousewait = I_GetTime() + 5;
            lasty += 30;
            m_mousey = lasty;
        }

        m_mousex += (*ev).data2;
        if m_mousex < lastx - 30 {
            ch = KEY_LEFTARROW;
            mousewait = I_GetTime() + 5;
            lastx -= 30;
            m_mousex = lastx;
        } else if m_mousex > lastx + 30 {
            ch = KEY_RIGHTARROW;
            mousewait = I_GetTime() + 5;
            lastx += 30;
            m_mousex = lastx;
        }

        if (*ev).data1 & 1 != 0 {
            ch = KEY_ENTER;
            mousewait = I_GetTime() + 15;
        }

        if (*ev).data1 & 2 != 0 {
            ch = KEY_BACKSPACE;
            mousewait = I_GetTime() + 15;
        }
    } else if (*ev).type_ == ev_keydown {
        ch = (*ev).data1;
    }

    if ch == -1 {
        return false;
    }

    // Save Game string input
    if saveStringEnter != 0 {
        let s = savegamestrings[saveSlot as usize].as_mut_ptr();
        match ch {
            KEY_BACKSPACE => {
                if saveCharIndex > 0 {
                    saveCharIndex -= 1;
                    *s.add(saveCharIndex as usize) = 0;
                }
            }
            KEY_ESCAPE => {
                saveStringEnter = 0;
                strcpy(s, saveOldString.as_ptr());
            }
            KEY_ENTER => {
                saveStringEnter = 0;
                if *s != 0 {
                    M_DoSave(saveSlot);
                }
            }
            _ => {
                let ch = toupper(ch);
                if ch != 32 && (ch - HU_FONTSTART < 0 || ch - HU_FONTSTART >= HU_FONTSIZE) {
                    return true;
                }
                if (32..=127).contains(&ch)
                    && saveCharIndex < SAVESTRINGSIZE as i32 - 1
                    && M_StringWidth(s) < (SAVESTRINGSIZE as i32 - 2) * 8
                {
                    *s.add(saveCharIndex as usize) = ch as u8;
                    saveCharIndex += 1;
                    *s.add(saveCharIndex as usize) = 0;
                }
            }
        }
        return true;
    }

    // Take care of any messages that need input
    if messageToPrint != 0 {
        if messageNeedsInput
            && !(ch == b' ' as i32 || ch == b'n' as i32 || ch == b'y' as i32 || ch == KEY_ESCAPE)
        {
            return false;
        }

        menuactive = messageLastMenuActive;
        messageToPrint = 0;
        if let Some(r) = messageRoutine {
            r(ch);
        }

        menuactive = false;
        S_StartSound(null_mut(), sfx_swtchx);
        return true;
    }

    if devparm && ch == KEY_F1 {
        G_ScreenShot();
        return true;
    }

    // F-Keys
    if !menuactive {
        match ch {
            KEY_MINUS => {
                // Screen size down
                if automapactive || chat_on {
                    return false;
                }
                M_SizeDisplay(0);
                S_StartSound(null_mut(), sfx_stnmov);
                return true;
            }
            KEY_EQUALS => {
                // Screen size up
                if automapactive || chat_on {
                    return false;
                }
                M_SizeDisplay(1);
                S_StartSound(null_mut(), sfx_stnmov);
                return true;
            }
            KEY_F1 => {
                // Help key
                M_StartControlPanel();
                currentMenu = if gamemode == retail { &raw mut ReadDef2 } else { &raw mut ReadDef1 };
                itemOn = 0;
                S_StartSound(null_mut(), sfx_swtchn);
                return true;
            }
            KEY_F2 => {
                // Save
                M_StartControlPanel();
                S_StartSound(null_mut(), sfx_swtchn);
                M_SaveGame(0);
                return true;
            }
            KEY_F3 => {
                // Load
                M_StartControlPanel();
                S_StartSound(null_mut(), sfx_swtchn);
                M_LoadGame(0);
                return true;
            }
            KEY_F4 => {
                // Sound Volume
                M_StartControlPanel();
                currentMenu = &raw mut SoundDef;
                itemOn = sfx_vol as i16;
                S_StartSound(null_mut(), sfx_swtchn);
                return true;
            }
            KEY_F5 => {
                // Detail toggle
                M_ChangeDetail(0);
                S_StartSound(null_mut(), sfx_swtchn);
                return true;
            }
            KEY_F6 => {
                // Quicksave
                S_StartSound(null_mut(), sfx_swtchn);
                M_QuickSave();
                return true;
            }
            KEY_F7 => {
                // End game
                S_StartSound(null_mut(), sfx_swtchn);
                M_EndGame(0);
                return true;
            }
            KEY_F8 => {
                // Toggle messages
                M_ChangeMessages(0);
                S_StartSound(null_mut(), sfx_swtchn);
                return true;
            }
            KEY_F9 => {
                // Quickload
                S_StartSound(null_mut(), sfx_swtchn);
                M_QuickLoad();
                return true;
            }
            KEY_F10 => {
                // Quit DOOM
                S_StartSound(null_mut(), sfx_swtchn);
                M_QuitDOOM(0);
                return true;
            }
            KEY_F11 => {
                // gamma toggle
                usegamma += 1;
                if usegamma > 4 {
                    usegamma = 0;
                }
                players[consoleplayer as usize].message = gammamsg[usegamma as usize];
                I_SetPalette(W_CacheLumpName(c!("PLAYPAL"), PU_CACHE) as *mut u8);
                return true;
            }
            _ => {}
        }
    }

    // Pop-up menu?
    if !menuactive {
        if ch == KEY_ESCAPE {
            M_StartControlPanel();
            S_StartSound(null_mut(), sfx_swtchn);
            return true;
        }
        return false;
    }

    // Keys usable within menu
    let numitems = (*currentMenu).numitems;
    match ch {
        KEY_DOWNARROW => {
            loop {
                if itemOn + 1 > numitems - 1 {
                    itemOn = 0;
                } else {
                    itemOn += 1;
                }
                S_StartSound(null_mut(), sfx_pstop);
                if (*cur_item(itemOn as i32)).status != -1 {
                    break;
                }
            }
            true
        }
        KEY_UPARROW => {
            loop {
                if itemOn == 0 {
                    itemOn = numitems - 1;
                } else {
                    itemOn -= 1;
                }
                S_StartSound(null_mut(), sfx_pstop);
                if (*cur_item(itemOn as i32)).status != -1 {
                    break;
                }
            }
            true
        }
        KEY_LEFTARROW => {
            let it = cur_item(itemOn as i32);
            if let Some(r) = (*it).routine {
                if (*it).status == 2 {
                    S_StartSound(null_mut(), sfx_stnmov);
                    r(0);
                }
            }
            true
        }
        KEY_RIGHTARROW => {
            let it = cur_item(itemOn as i32);
            if let Some(r) = (*it).routine {
                if (*it).status == 2 {
                    S_StartSound(null_mut(), sfx_stnmov);
                    r(1);
                }
            }
            true
        }
        KEY_ENTER => {
            let it = cur_item(itemOn as i32);
            if let Some(r) = (*it).routine {
                if (*it).status != 0 {
                    (*currentMenu).lastOn = itemOn;
                    if (*it).status == 2 {
                        r(1); // right arrow
                        S_StartSound(null_mut(), sfx_stnmov);
                    } else {
                        r(itemOn as i32);
                        S_StartSound(null_mut(), sfx_pistol);
                    }
                }
            }
            true
        }
        KEY_ESCAPE => {
            (*currentMenu).lastOn = itemOn;
            M_ClearMenus();
            S_StartSound(null_mut(), sfx_swtchx);
            true
        }
        KEY_BACKSPACE => {
            (*currentMenu).lastOn = itemOn;
            if !(*currentMenu).prevMenu.is_null() {
                currentMenu = (*currentMenu).prevMenu;
                itemOn = (*currentMenu).lastOn;
                S_StartSound(null_mut(), sfx_swtchn);
            }
            true
        }
        _ => {
            for i in (itemOn as i32 + 1)..numitems as i32 {
                if (*cur_item(i)).alphaKey as i32 == ch {
                    itemOn = i as i16;
                    S_StartSound(null_mut(), sfx_pstop);
                    return true;
                }
            }
            for i in 0..=itemOn as i32 {
                if (*cur_item(i)).alphaKey as i32 == ch {
                    itemOn = i as i16;
                    S_StartSound(null_mut(), sfx_pstop);
                    return true;
                }
            }
            false
        }
    }
}

pub unsafe fn M_StartControlPanel() {
    // intro might call this repeatedly
    if menuactive {
        return;
    }
    menuactive = true;
    currentMenu = &raw mut MainDef; // JDC
    itemOn = (*currentMenu).lastOn; // JDC
}

static mut draw_x: i16 = 0;
static mut draw_y: i16 = 0;

/// Called after the view has been rendered, but before it has been
/// blitted.
pub unsafe fn M_Drawer() {
    inhelpscreens = false;

    // Horiz. & Vertically center string and print it.
    if messageToPrint != 0 {
        let mut start = 0usize;
        draw_y = (100 - M_StringHeight(messageString) / 2) as i16;
        let mut string = [0u8; 40];
        while *messageString.add(start) != 0 {
            let rest = messageString.add(start);
            let restlen = strlen(rest);
            let mut i = 0usize;
            while i < restlen {
                if *rest.add(i) == b'\n' {
                    string = [0; 40];
                    strncpy(string.as_mut_ptr(), rest, i.min(39));
                    start += i + 1;
                    break;
                }
                i += 1;
            }
            if i == restlen {
                let n = restlen.min(39);
                string = [0; 40];
                strncpy(string.as_mut_ptr(), rest, n);
                start += i;
            }

            draw_x = (160 - M_StringWidth(string.as_ptr()) / 2) as i16;
            M_WriteText(draw_x as i32, draw_y as i32, string.as_ptr());
            draw_y += (*hu_font[0]).height;
        }
        return;
    }

    if !menuactive {
        return;
    }

    if let Some(r) = (*currentMenu).routine {
        r(); // call Draw routine
    }

    // DRAW MENU
    draw_x = (*currentMenu).x;
    draw_y = (*currentMenu).y;
    let max = (*currentMenu).numitems;

    for i in 0..max as i32 {
        let it = cur_item(i);
        if (*it).name[0] != 0 {
            V_DrawPatchDirect(draw_x as i32, draw_y as i32, 0, patch((*it).name.as_ptr()));
        }
        draw_y += LINEHEIGHT as i16;
    }

    // DRAW SKULL
    V_DrawPatchDirect(
        draw_x as i32 + SKULLXOFF,
        (*currentMenu).y as i32 - 5 + itemOn as i32 * LINEHEIGHT,
        0,
        patch(skullName[whichSkull as usize]),
    );
}

pub unsafe fn M_ClearMenus() {
    menuactive = false;
}

pub unsafe fn M_SetupNextMenu(menudef: *mut menu_t) {
    currentMenu = menudef;
    itemOn = (*currentMenu).lastOn;
}

pub unsafe fn M_Ticker() {
    skullAnimCounter -= 1;
    if skullAnimCounter <= 0 {
        whichSkull ^= 1;
        skullAnimCounter = 8;
    }
}

pub unsafe fn M_Init() {
    currentMenu = &raw mut MainDef;
    menuactive = false;
    itemOn = (*currentMenu).lastOn;
    whichSkull = 0;
    skullAnimCounter = 10;
    screenSize = screenblocks - 3;
    messageToPrint = 0;
    messageString = core::ptr::null();
    messageLastMenuActive = menuactive;
    quickSaveSlot = -1;

    // Here we could catch other version dependencies, like HELP1/2, and
    // four episodes.
    match gamemode {
        commercial => {
            // This is used because DOOM 2 had only one HELP page. I use
            // CREDIT as second page now, but kept this hack for
            // educational purposes.
            MainMenu[readthis as usize] = MainMenu[quitdoom as usize];
            MainDef.numitems -= 1;
            MainDef.y += 8;
            NewDef.prevMenu = &raw mut MainDef;
            ReadDef1.routine = Some(M_DrawReadThis1);
            ReadDef1.x = 330;
            ReadDef1.y = 165;
            ReadMenu1[0].routine = Some(M_FinishReadThis);
        }
        shareware | registered => {
            // We need to remove the fourth episode.
            EpiDef.numitems -= 1;
        }
        _ => {}
    }
}
