//! hu_stuff.c: heads-up displays.

use crate::*;
use core::ptr::null_mut;

// Globally visible constants.
/// the first font characters
pub const HU_FONTSTART: i32 = b'!' as i32;
/// the last font characters
pub const HU_FONTEND: i32 = b'_' as i32;

/// Calculate # of glyphs in font.
pub const HU_FONTSIZE: i32 = HU_FONTEND - HU_FONTSTART + 1;

pub const HU_BROADCAST: i32 = 5;

pub const HU_MSGREFRESH: i32 = KEY_ENTER;
pub const HU_MSGX: i32 = 0;
pub const HU_MSGY: i32 = 0;
/// in characters
pub const HU_MSGWIDTH: i32 = 64;
/// in lines
pub const HU_MSGHEIGHT: i32 = 1;

pub const HU_MSGTIMEOUT: i32 = 4 * TICRATE;

// Locally used constants, shortcuts.
const HU_TITLEHEIGHT: i32 = 1;
const HU_TITLEX: i32 = 0;
unsafe fn HU_TITLEY() -> i32 {
    167 - (*hu_font[0]).height as i32
}

const HU_INPUTTOGGLE: i32 = b't' as i32;
const HU_INPUTX: i32 = HU_MSGX;
unsafe fn HU_INPUTY() -> i32 {
    HU_MSGY + HU_MSGHEIGHT * ((*hu_font[0]).height as i32 + 1)
}
const HU_INPUTWIDTH: i32 = 64;
const HU_INPUTHEIGHT: i32 = 1;

pub static mut chat_macros: [*const u8; 10] = [
    HUSTR_CHATMACRO0,
    HUSTR_CHATMACRO1,
    HUSTR_CHATMACRO2,
    HUSTR_CHATMACRO3,
    HUSTR_CHATMACRO4,
    HUSTR_CHATMACRO5,
    HUSTR_CHATMACRO6,
    HUSTR_CHATMACRO7,
    HUSTR_CHATMACRO8,
    HUSTR_CHATMACRO9,
];

pub static mut player_names: [*const u8; 4] = [HUSTR_PLRGREEN, HUSTR_PLRINDIGO, HUSTR_PLRBROWN, HUSTR_PLRRED];

/// remove later.
pub static mut chat_char: u8 = 0;
static mut plr: *mut player_t = null_mut();
pub static mut hu_font: [*mut patch_t; HU_FONTSIZE as usize] = [null_mut(); HU_FONTSIZE as usize];
static mut w_title: hu_textline_t = EMPTY_TEXTLINE;
pub static mut chat_on: boolean = false;
static mut w_chat: hu_itext_t = hu_itext_t { l: EMPTY_TEXTLINE, lm: 0, on: null_mut(), laston: false };
static mut always_off: boolean = false;
static mut chat_dest: [u8; MAXPLAYERS] = [0; MAXPLAYERS];
static mut w_inputbuffer: [hu_itext_t; MAXPLAYERS] =
    [hu_itext_t { l: EMPTY_TEXTLINE, lm: 0, on: null_mut(), laston: false }; MAXPLAYERS];

static mut message_on: boolean = false;
pub static mut message_dontfuckwithme: boolean = false;
static mut message_nottobefuckedwith: boolean = false;

static mut w_message: hu_stext_t =
    hu_stext_t { l: [EMPTY_TEXTLINE; HU_MAXLINES], h: 0, cl: 0, on: null_mut(), laston: false };
static mut message_counter: i32 = 0;

static mut headsupactive: boolean = false;

// Builtin map names. The actual names can be found in DStrings.h.

/// DOOM shareware/registered/retail (Ultimate) names.
pub static mut mapnames: [*const u8; 45] = [
    HUSTR_E1M1, HUSTR_E1M2, HUSTR_E1M3, HUSTR_E1M4, HUSTR_E1M5, HUSTR_E1M6, HUSTR_E1M7, HUSTR_E1M8, HUSTR_E1M9,
    HUSTR_E2M1, HUSTR_E2M2, HUSTR_E2M3, HUSTR_E2M4, HUSTR_E2M5, HUSTR_E2M6, HUSTR_E2M7, HUSTR_E2M8, HUSTR_E2M9,
    HUSTR_E3M1, HUSTR_E3M2, HUSTR_E3M3, HUSTR_E3M4, HUSTR_E3M5, HUSTR_E3M6, HUSTR_E3M7, HUSTR_E3M8, HUSTR_E3M9,
    HUSTR_E4M1, HUSTR_E4M2, HUSTR_E4M3, HUSTR_E4M4, HUSTR_E4M5, HUSTR_E4M6, HUSTR_E4M7, HUSTR_E4M8, HUSTR_E4M9,
    c!("NEWLEVEL"), c!("NEWLEVEL"), c!("NEWLEVEL"), c!("NEWLEVEL"), c!("NEWLEVEL"), c!("NEWLEVEL"),
    c!("NEWLEVEL"), c!("NEWLEVEL"), c!("NEWLEVEL"),
];

/// DOOM 2 map names.
pub static mut mapnames2: [*const u8; 32] = [
    HUSTR_1, HUSTR_2, HUSTR_3, HUSTR_4, HUSTR_5, HUSTR_6, HUSTR_7, HUSTR_8, HUSTR_9, HUSTR_10, HUSTR_11,
    HUSTR_12, HUSTR_13, HUSTR_14, HUSTR_15, HUSTR_16, HUSTR_17, HUSTR_18, HUSTR_19, HUSTR_20, HUSTR_21,
    HUSTR_22, HUSTR_23, HUSTR_24, HUSTR_25, HUSTR_26, HUSTR_27, HUSTR_28, HUSTR_29, HUSTR_30, HUSTR_31,
    HUSTR_32,
];

/// Plutonia WAD map names.
pub static mut mapnamesp: [*const u8; 32] = [
    PHUSTR_1, PHUSTR_2, PHUSTR_3, PHUSTR_4, PHUSTR_5, PHUSTR_6, PHUSTR_7, PHUSTR_8, PHUSTR_9, PHUSTR_10,
    PHUSTR_11, PHUSTR_12, PHUSTR_13, PHUSTR_14, PHUSTR_15, PHUSTR_16, PHUSTR_17, PHUSTR_18, PHUSTR_19,
    PHUSTR_20, PHUSTR_21, PHUSTR_22, PHUSTR_23, PHUSTR_24, PHUSTR_25, PHUSTR_26, PHUSTR_27, PHUSTR_28,
    PHUSTR_29, PHUSTR_30, PHUSTR_31, PHUSTR_32,
];

/// TNT WAD map names.
pub static mut mapnamest: [*const u8; 32] = [
    THUSTR_1, THUSTR_2, THUSTR_3, THUSTR_4, THUSTR_5, THUSTR_6, THUSTR_7, THUSTR_8, THUSTR_9, THUSTR_10,
    THUSTR_11, THUSTR_12, THUSTR_13, THUSTR_14, THUSTR_15, THUSTR_16, THUSTR_17, THUSTR_18, THUSTR_19,
    THUSTR_20, THUSTR_21, THUSTR_22, THUSTR_23, THUSTR_24, THUSTR_25, THUSTR_26, THUSTR_27, THUSTR_28,
    THUSTR_29, THUSTR_30, THUSTR_31, THUSTR_32,
];

pub static mut shiftxform: *const u8 = core::ptr::null();

pub static french_shiftxform: [u8; 128] = [
    0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16, 17, 18, 19, 20, 21, 22, 23, 24, 25, 26, 27, 28,
    29, 30, 31, b' ', b'!', b'"', b'#', b'$', b'%', b'&', b'"', // shift-'
    b'(', b')', b'*', b'+', b'?', // shift-,
    b'_', // shift--
    b'>', // shift-.
    b'?', // shift-/
    b'0', // shift-0
    b'1', // shift-1
    b'2', // shift-2
    b'3', // shift-3
    b'4', // shift-4
    b'5', // shift-5
    b'6', // shift-6
    b'7', // shift-7
    b'8', // shift-8
    b'9', // shift-9
    b'/', b'.', // shift-;
    b'<', b'+', // shift-=
    b'>', b'?', b'@', b'A', b'B', b'C', b'D', b'E', b'F', b'G', b'H', b'I', b'J', b'K', b'L', b'M', b'N',
    b'O', b'P', b'Q', b'R', b'S', b'T', b'U', b'V', b'W', b'X', b'Y', b'Z', b'[', // shift-[
    b'!', // shift-backslash - OH MY GOD DOES WATCOM SUCK
    b']', // shift-]
    b'"', b'_', b'\'', // shift-`
    b'A', b'B', b'C', b'D', b'E', b'F', b'G', b'H', b'I', b'J', b'K', b'L', b'M', b'N', b'O', b'P', b'Q',
    b'R', b'S', b'T', b'U', b'V', b'W', b'X', b'Y', b'Z', b'{', b'|', b'}', b'~', 127,
];

pub static english_shiftxform: [u8; 128] = [
    0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16, 17, 18, 19, 20, 21, 22, 23, 24, 25, 26, 27, 28,
    29, 30, 31, b' ', b'!', b'"', b'#', b'$', b'%', b'&', b'"', // shift-'
    b'(', b')', b'*', b'+', b'<', // shift-,
    b'_', // shift--
    b'>', // shift-.
    b'?', // shift-/
    b')', // shift-0
    b'!', // shift-1
    b'@', // shift-2
    b'#', // shift-3
    b'$', // shift-4
    b'%', // shift-5
    b'^', // shift-6
    b'&', // shift-7
    b'*', // shift-8
    b'(', // shift-9
    b':', b':', // shift-;
    b'<', b'+', // shift-=
    b'>', b'?', b'@', b'A', b'B', b'C', b'D', b'E', b'F', b'G', b'H', b'I', b'J', b'K', b'L', b'M', b'N',
    b'O', b'P', b'Q', b'R', b'S', b'T', b'U', b'V', b'W', b'X', b'Y', b'Z', b'[', // shift-[
    b'!', // shift-backslash - OH MY GOD DOES WATCOM SUCK
    b']', // shift-]
    b'"', b'_', b'\'', // shift-`
    b'A', b'B', b'C', b'D', b'E', b'F', b'G', b'H', b'I', b'J', b'K', b'L', b'M', b'N', b'O', b'P', b'Q',
    b'R', b'S', b'T', b'U', b'V', b'W', b'X', b'Y', b'Z', b'{', b'|', b'}', b'~', 127,
];

pub static frenchKeyMap: [u8; 128] = [
    0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16, 17, 18, 19, 20, 21, 22, 23, 24, 25, 26, 27, 28,
    29, 30, 31, b' ', b'!', b'"', b'#', b'$', b'%', b'&', b'%', b'(', b')', b'*', b'+', b';', b'-', b':', b'!',
    b'0', b'1', b'2', b'3', b'4', b'5', b'6', b'7', b'8', b'9', b':', b'M', b'<', b'=', b'>', b'?', b'@', b'Q',
    b'B', b'C', b'D', b'E', b'F', b'G', b'H', b'I', b'J', b'K', b'L', b',', b'N', b'O', b'P', b'A', b'R', b'S',
    b'T', b'U', b'V', b'Z', b'X', b'Y', b'W', b'^', b'\\', b'$', b'^', b'_', b'@', b'Q', b'B', b'C', b'D', b'E',
    b'F', b'G', b'H', b'I', b'J', b'K', b'L', b',', b'N', b'O', b'P', b'A', b'R', b'S', b'T', b'U', b'V', b'Z',
    b'X', b'Y', b'W', b'^', b'\\', b'$', b'^', 127,
];

pub fn ForeignTranslation(ch: u8) -> u8 {
    if ch < 128 {
        frenchKeyMap[ch as usize]
    } else {
        ch
    }
}

/// Use the french keyboard tables? The original tests the enum constant
/// `french` (always true) rather than `language == french`; the port
/// keeps the language check that was obviously intended, since the
/// literal behaviour makes chat unusable on English keyboards.
#[inline]
unsafe fn use_french() -> bool {
    language == french
}

pub unsafe fn HU_Init() {
    shiftxform = if use_french() { french_shiftxform.as_ptr() } else { english_shiftxform.as_ptr() };

    // load the heads-up font
    let mut j = HU_FONTSTART;
    for i in 0..HU_FONTSIZE as usize {
        let mut buffer = [0u8; 9];
        sprintf!(buffer.as_mut_ptr(), "STCFN{:03}", j);
        j += 1;
        hu_font[i] = W_CacheLumpName(buffer.as_ptr(), PU_STATIC) as *mut patch_t;
    }
}

pub unsafe fn HU_Stop() {
    headsupactive = false;
}

pub unsafe fn HU_Start() {
    if headsupactive {
        HU_Stop();
    }

    plr = &raw mut players[consoleplayer as usize];
    message_on = false;
    message_dontfuckwithme = false;
    message_nottobefuckedwith = false;
    chat_on = false;

    let font = (&raw mut hu_font) as *mut *mut patch_t;

    // create the message widget
    HUlib_initSText(&raw mut w_message, HU_MSGX, HU_MSGY, HU_MSGHEIGHT, font, HU_FONTSTART, &raw mut message_on);

    // create the map title widget
    HUlib_initTextLine(&raw mut w_title, HU_TITLEX, HU_TITLEY(), font, HU_FONTSTART);

    let mut s = match gamemode {
        shareware | registered | retail => mapnames[((gameepisode - 1) * 9 + gamemap - 1) as usize],
        _ => mapnames2[(gamemap - 1) as usize],
    };

    while *s != 0 {
        HUlib_addCharToTextLine(&raw mut w_title, *s);
        s = s.add(1);
    }

    // create the chat widget
    HUlib_initIText(&raw mut w_chat, HU_INPUTX, HU_INPUTY(), font, HU_FONTSTART, &raw mut chat_on);

    // create the inputbuffer widgets
    for i in 0..MAXPLAYERS {
        HUlib_initIText(&raw mut w_inputbuffer[i], 0, 0, null_mut(), 0, &raw mut always_off);
    }

    headsupactive = true;
}

pub unsafe fn HU_Drawer() {
    HUlib_drawSText(&raw mut w_message);
    HUlib_drawIText(&raw mut w_chat);
    if automapactive {
        HUlib_drawTextLine(&raw mut w_title, false);
    }
}

pub unsafe fn HU_Erase() {
    HUlib_eraseSText(&raw mut w_message);
    HUlib_eraseIText(&raw mut w_chat);
    HUlib_eraseTextLine(&raw mut w_title);
}

pub unsafe fn HU_Ticker() {
    // tick down message counter if message is up
    if message_counter != 0 {
        message_counter -= 1;
        if message_counter == 0 {
            message_on = false;
            message_nottobefuckedwith = false;
        }
    }

    if showMessages != 0 || message_dontfuckwithme {
        // display message if necessary
        if (!(*plr).message.is_null() && !message_nottobefuckedwith)
            || (!(*plr).message.is_null() && message_dontfuckwithme)
        {
            HUlib_addMessageToSText(&raw mut w_message, core::ptr::null(), (*plr).message);
            (*plr).message = core::ptr::null();
            message_on = true;
            message_counter = HU_MSGTIMEOUT;
            message_nottobefuckedwith = message_dontfuckwithme;
            message_dontfuckwithme = false;
        }
    }

    // check for incoming chat characters
    if netgame {
        for i in 0..MAXPLAYERS {
            if !playeringame[i] {
                continue;
            }
            let mut c = players[i].cmd.chatchar;
            if i as i32 != consoleplayer && c != 0 {
                if c as i32 <= HU_BROADCAST {
                    chat_dest[i] = c;
                } else {
                    if c.is_ascii_lowercase() {
                        c = *shiftxform.add(c as usize);
                    }
                    let rc = HUlib_keyInIText(&raw mut w_inputbuffer[i], c);
                    if rc && c as i32 == KEY_ENTER {
                        if w_inputbuffer[i].l.len != 0
                            && (chat_dest[i] as i32 == consoleplayer + 1 || chat_dest[i] as i32 == HU_BROADCAST)
                        {
                            HUlib_addMessageToSText(
                                &raw mut w_message,
                                player_names[i],
                                w_inputbuffer[i].l.l.as_ptr(),
                            );

                            message_nottobefuckedwith = true;
                            message_on = true;
                            message_counter = HU_MSGTIMEOUT;
                            if gamemode == commercial {
                                S_StartSound(null_mut(), sfx_radio);
                            } else {
                                S_StartSound(null_mut(), sfx_tink);
                            }
                        }
                        HUlib_resetIText(&raw mut w_inputbuffer[i]);
                    }
                }
                players[i].cmd.chatchar = 0;
            }
        }
    }
}

const QUEUESIZE: usize = 128;

static mut chatchars: [u8; QUEUESIZE] = [0; QUEUESIZE];
static mut head: usize = 0;
static mut tail: usize = 0;

pub unsafe fn HU_queueChatChar(c: u8) {
    if ((head + 1) & (QUEUESIZE - 1)) == tail {
        (*plr).message = HUSTR_MSGU;
    } else {
        chatchars[head] = c;
        head = (head + 1) & (QUEUESIZE - 1);
    }
}

pub unsafe fn HU_dequeueChatChar() -> u8 {
    if head != tail {
        let c = chatchars[tail];
        tail = (tail + 1) & (QUEUESIZE - 1);
        c
    } else {
        0
    }
}

static mut lastmessage: [u8; HU_MAXLINELENGTH + 1] = [0; HU_MAXLINELENGTH + 1];
static mut shiftdown: boolean = false;
static mut altdown: boolean = false;
static destination_keys: [i32; MAXPLAYERS] = [HUSTR_KEYGREEN, HUSTR_KEYINDIGO, HUSTR_KEYBROWN, HUSTR_KEYRED];
static mut num_nobrainers: i32 = 0;

pub unsafe fn HU_Responder(ev: *mut event_t) -> boolean {
    let mut eatkey = false;

    let mut numplayers = 0;
    for i in 0..MAXPLAYERS {
        numplayers += playeringame[i] as i32;
    }

    if (*ev).data1 == KEY_RSHIFT {
        shiftdown = (*ev).type_ == ev_keydown;
        return false;
    } else if (*ev).data1 == KEY_RALT || (*ev).data1 == KEY_LALT {
        altdown = (*ev).type_ == ev_keydown;
        return false;
    }

    if (*ev).type_ != ev_keydown {
        return false;
    }

    if !chat_on {
        if (*ev).data1 == HU_MSGREFRESH {
            message_on = true;
            message_counter = HU_MSGTIMEOUT;
            eatkey = true;
        } else if netgame && (*ev).data1 == HU_INPUTTOGGLE {
            eatkey = true;
            chat_on = true;
            HUlib_resetIText(&raw mut w_chat);
            HU_queueChatChar(HU_BROADCAST as u8);
        } else if netgame && numplayers > 2 {
            for i in 0..MAXPLAYERS {
                if (*ev).data1 == destination_keys[i] {
                    if playeringame[i] && i as i32 != consoleplayer {
                        eatkey = true;
                        chat_on = true;
                        HUlib_resetIText(&raw mut w_chat);
                        HU_queueChatChar((i + 1) as u8);
                        break;
                    } else if i as i32 == consoleplayer {
                        num_nobrainers += 1;
                        (*plr).message = if num_nobrainers < 3 {
                            HUSTR_TALKTOSELF1
                        } else if num_nobrainers < 6 {
                            HUSTR_TALKTOSELF2
                        } else if num_nobrainers < 9 {
                            HUSTR_TALKTOSELF3
                        } else if num_nobrainers < 32 {
                            HUSTR_TALKTOSELF4
                        } else {
                            HUSTR_TALKTOSELF5
                        };
                    }
                }
            }
        }
    } else {
        let mut c = (*ev).data1 as u8;
        // send a macro
        if altdown {
            c = c.wrapping_sub(b'0');
            if c > 9 {
                return false;
            }
            let mut macromessage = chat_macros[c as usize];

            // kill last message with a '\n'
            HU_queueChatChar(KEY_ENTER as u8); // DEBUG!!!

            // send the macro message
            while *macromessage != 0 {
                HU_queueChatChar(*macromessage);
                macromessage = macromessage.add(1);
            }
            HU_queueChatChar(KEY_ENTER as u8);

            // leave chat mode and notify that it was sent
            chat_on = false;
            strncpy(lastmessage.as_mut_ptr(), chat_macros[c as usize], HU_MAXLINELENGTH);
            (*plr).message = lastmessage.as_ptr();
            eatkey = true;
        } else {
            if use_french() {
                c = ForeignTranslation(c);
            }
            if (shiftdown || c.is_ascii_lowercase()) && c < 128 {
                c = *shiftxform.add(c as usize);
            }
            eatkey = HUlib_keyInIText(&raw mut w_chat, c);
            if eatkey {
                HU_queueChatChar(c);
            }
            if c as i32 == KEY_ENTER {
                chat_on = false;
                if w_chat.l.len != 0 {
                    strcpy(lastmessage.as_mut_ptr(), w_chat.l.l.as_ptr());
                    (*plr).message = lastmessage.as_ptr();
                }
            } else if c as i32 == KEY_ESCAPE {
                chat_on = false;
            }
        }
    }

    eatkey
}
