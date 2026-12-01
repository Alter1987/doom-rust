//! d_net.c: DOOM Network game communication and protocol, all OS
//! independend parts.

use crate::*;
use core::mem::offset_of;
use core::ptr::null_mut;
use std::io::Write;

const NCMD_EXIT: u32 = 0x80000000;
const NCMD_RETRANSMIT: u32 = 0x40000000;
const NCMD_SETUP: u32 = 0x20000000;
const NCMD_KILL: u32 = 0x10000000; // kill game
const NCMD_CHECKSUM: u32 = 0x0fffffff;

pub static mut doomcom: *mut doomcom_t = null_mut();
/// points inside doomcom
pub static mut netbuffer: *mut doomdata_t = null_mut();

// NETWORKING
//
// gametic is the tic about to (or currently being) run
// maketic is the tick that hasn't had control made for it yet
// nettics[] has the maketics for all players
//
// a gametic cannot be run until nettics[] > gametic for all players

const RESENDCOUNT: i32 = 10;
const PL_DRONE: u8 = 0x80; // bit flag in doomdata->player

pub static mut localcmds: [ticcmd_t; BACKUPTICS] = [zeroed(); BACKUPTICS];

pub static mut netcmds: [[ticcmd_t; BACKUPTICS]; MAXPLAYERS] = [[zeroed(); BACKUPTICS]; MAXPLAYERS];
pub static mut nettics: [i32; MAXNETNODES] = [0; MAXNETNODES];
/// set false as nodes leave game
pub static mut nodeingame: [boolean; MAXNETNODES] = [false; MAXNETNODES];
/// set when local needs tics
pub static mut remoteresend: [boolean; MAXNETNODES] = [false; MAXNETNODES];
/// set when remote needs tics
pub static mut resendto: [i32; MAXNETNODES] = [0; MAXNETNODES];
pub static mut resendcount: [i32; MAXNETNODES] = [0; MAXNETNODES];

pub static mut nodeforplayer: [i32; MAXPLAYERS] = [0; MAXPLAYERS];

pub static mut maketic: i32 = 0;
pub static mut lastnettic: i32 = 0;
pub static mut skiptics: i32 = 0;
pub static mut ticdup: i32 = 0;
/// BACKUPTICS/(2*ticdup)-1
pub static mut maxsend: i32 = 0;

pub static mut reboundpacket: boolean = false;
pub static mut reboundstore: doomdata_t = zeroed();

macro_rules! debug_out {
    ($($arg:tt)*) => {
        if let Some(f) = (*(&raw mut debugfile)).as_mut() {
            let _ = write!(f, $($arg)*);
        }
    };
}

pub unsafe fn NetbufferSize() -> i32 {
    (offset_of!(doomdata_t, cmds) + core::mem::size_of::<ticcmd_t>() * (*netbuffer).numtics as usize) as i32
}

/// Checksum
pub unsafe fn NetbufferChecksum() -> u32 {
    // The Linux (NORMALUNIX) build disables the checksum because of byte
    // order problems; packets are byte-swapped field by field in i_net.
    0
}

pub unsafe fn ExpandTics(low: i32) -> i32 {
    let delta = low - (maketic & 0xff);

    if (-64..=64).contains(&delta) {
        return (maketic & !0xff) + low;
    }
    if delta > 64 {
        return (maketic & !0xff) - 256 + low;
    }
    if delta < -64 {
        return (maketic & !0xff) + 256 + low;
    }
    I_Error!("ExpandTics: strange value {} at maketic {}", low, maketic);
}

pub unsafe fn HSendPacket(node: i32, flags: u32) {
    (*netbuffer).checksum = NetbufferChecksum() | flags;

    if node == 0 {
        reboundstore = *netbuffer;
        reboundpacket = true;
        return;
    }

    if demoplayback {
        return;
    }

    if !netgame {
        I_Error!("Tried to transmit to another node");
    }

    (*doomcom).command = CMD_SEND;
    (*doomcom).remotenode = node as i16;
    (*doomcom).datalength = NetbufferSize() as i16;

    if debugfile.is_some() {
        let realretrans = if (*netbuffer).checksum & NCMD_RETRANSMIT != 0 {
            ExpandTics((*netbuffer).retransmitfrom as i32)
        } else {
            -1
        };
        debug_out!(
            "send ({} + {}, R {}) [{}] ",
            ExpandTics((*netbuffer).starttic as i32),
            (*netbuffer).numtics,
            realretrans,
            (*doomcom).datalength
        );
        for i in 0..(*doomcom).datalength as usize {
            debug_out!("{} ", *(netbuffer as *const u8).add(i));
        }
        debug_out!("\n");
    }

    I_NetCmd();
}

/// Returns false if no packet is waiting.
pub unsafe fn HGetPacket() -> boolean {
    if reboundpacket {
        *netbuffer = reboundstore;
        (*doomcom).remotenode = 0;
        reboundpacket = false;
        return true;
    }

    if !netgame {
        return false;
    }
    if demoplayback {
        return false;
    }

    (*doomcom).command = CMD_GET;
    I_NetCmd();

    if (*doomcom).remotenode == -1 {
        return false;
    }

    if (*doomcom).datalength as i32 != NetbufferSize() {
        debug_out!("bad packet length {}\n", (*doomcom).datalength);
        return false;
    }

    if NetbufferChecksum() != ((*netbuffer).checksum & NCMD_CHECKSUM) {
        debug_out!("bad packet checksum\n");
        return false;
    }

    if debugfile.is_some() {
        if (*netbuffer).checksum & NCMD_SETUP != 0 {
            debug_out!("setup packet\n");
        } else {
            let realretrans = if (*netbuffer).checksum & NCMD_RETRANSMIT != 0 {
                ExpandTics((*netbuffer).retransmitfrom as i32)
            } else {
                -1
            };
            debug_out!(
                "get {} = ({} + {}, R {})[{}] ",
                (*doomcom).remotenode,
                ExpandTics((*netbuffer).starttic as i32),
                (*netbuffer).numtics,
                realretrans,
                (*doomcom).datalength
            );
            for i in 0..(*doomcom).datalength as usize {
                debug_out!("{} ", *(netbuffer as *const u8).add(i));
            }
            debug_out!("\n");
        }
    }
    true
}

pub static mut exitmsg: [u8; 80] = [0; 80];

pub unsafe fn GetPackets() {
    while HGetPacket() {
        if (*netbuffer).checksum & NCMD_SETUP != 0 {
            continue; // extra setup packet
        }

        let netconsole = ((*netbuffer).player & !PL_DRONE) as usize;
        let netnode = (*doomcom).remotenode as usize;

        // to save bytes, only the low byte of tic numbers are sent; figure
        // out what the rest of the bytes are
        let realstart = ExpandTics((*netbuffer).starttic as i32);
        let realend = realstart + (*netbuffer).numtics as i32;

        // check for exiting the game
        if (*netbuffer).checksum & NCMD_EXIT != 0 {
            if !nodeingame[netnode] {
                continue;
            }
            nodeingame[netnode] = false;
            playeringame[netconsole] = false;
            strcpy(exitmsg.as_mut_ptr(), c!("Player 1 left the game"));
            exitmsg[7] += netconsole as u8;
            players[consoleplayer as usize].message = exitmsg.as_ptr();
            if demorecording {
                G_CheckDemoStatus();
            }
            continue;
        }

        // check for a remote game kill
        if (*netbuffer).checksum & NCMD_KILL != 0 {
            I_Error!("Killed by network driver");
        }

        nodeforplayer[netconsole] = netnode as i32;

        // check for retransmit request
        if resendcount[netnode] <= 0 && (*netbuffer).checksum & NCMD_RETRANSMIT != 0 {
            resendto[netnode] = ExpandTics((*netbuffer).retransmitfrom as i32);
            debug_out!("retransmit from {}\n", resendto[netnode]);
            resendcount[netnode] = RESENDCOUNT;
        } else {
            resendcount[netnode] -= 1;
        }

        // check for out of order / duplicated packet
        if realend == nettics[netnode] {
            continue;
        }

        if realend < nettics[netnode] {
            debug_out!("out of order packet ({} + {})\n", realstart, (*netbuffer).numtics);
            continue;
        }

        // check for a missed packet
        if realstart > nettics[netnode] {
            // stop processing until the other system resends the missed tics
            debug_out!("missed tics from {} ({} - {})\n", netnode, realstart, nettics[netnode]);
            remoteresend[netnode] = true;
            continue;
        }

        // update command store from the packet
        remoteresend[netnode] = false;

        let start = (nettics[netnode] - realstart) as usize;
        let mut src = start;

        while nettics[netnode] < realend {
            let dest = &raw mut netcmds[netconsole][(nettics[netnode] % BACKUPTICS as i32) as usize];
            nettics[netnode] += 1;
            *dest = (*netbuffer).cmds[src];
            src += 1;
        }
    }
}

/// Builds ticcmds for console player, sends out a packet.
pub static mut gametime: i32 = 0;

pub unsafe fn NetUpdate() {
    // check time
    let nowtime = I_GetTime() / ticdup;
    let mut newtics = nowtime - gametime;
    gametime = nowtime;

    if newtics > 0 {
        if skiptics <= newtics {
            newtics -= skiptics;
            skiptics = 0;
        } else {
            skiptics -= newtics;
            newtics = 0;
        }

        (*netbuffer).player = consoleplayer as u8;

        // build new ticcmds for console player
        let gameticdiv = gametic / ticdup;
        for _i in 0..newtics {
            I_StartTic();
            D_ProcessEvents();
            if maketic - gameticdiv >= BACKUPTICS as i32 / 2 - 1 {
                break; // can't hold any more
            }
            G_BuildTiccmd(&raw mut localcmds[(maketic % BACKUPTICS as i32) as usize]);
            maketic += 1;
        }

        if singletics {
            return; // singletic update is syncronous
        }

        // send the packet to the other nodes
        for i in 0..(*doomcom).numnodes as usize {
            if nodeingame[i] {
                let realstart = resendto[i];
                (*netbuffer).starttic = realstart as u8;
                (*netbuffer).numtics = (maketic - realstart) as u8;
                if maketic - realstart > BACKUPTICS as i32 {
                    I_Error!("NetUpdate: netbuffer->numtics > BACKUPTICS");
                }

                resendto[i] = maketic - (*doomcom).extratics as i32;

                for j in 0..(*netbuffer).numtics as usize {
                    (*netbuffer).cmds[j] = localcmds[((realstart + j as i32) % BACKUPTICS as i32) as usize];
                }

                if remoteresend[i] {
                    (*netbuffer).retransmitfrom = nettics[i] as u8;
                    HSendPacket(i as i32, NCMD_RETRANSMIT);
                } else {
                    (*netbuffer).retransmitfrom = 0;
                    HSendPacket(i as i32, 0);
                }
            }
        }
    }

    // listen for other packets
    GetPackets();
}

pub unsafe fn CheckAbort() {
    let stoptic = I_GetTime() + 2;
    while I_GetTime() < stoptic {
        I_StartTic();
        I_WaitVBL(1);
    }

    I_StartTic();
    while eventtail != eventhead {
        let ev = &events[eventtail as usize];
        if ev.type_ == ev_keydown && ev.data1 == KEY_ESCAPE {
            I_Error!("Network game synchronization aborted.");
        }
        eventtail = (eventtail + 1) & (MAXEVENTS as i32 - 1);
    }
}

pub unsafe fn D_ArbitrateNetStart() {
    let mut gotinfo = [false; MAXNETNODES];

    autostart = true;

    if (*doomcom).consoleplayer != 0 {
        // listen for setup info from key player
        println!("listening for network start info...");
        loop {
            CheckAbort();
            if !HGetPacket() {
                continue;
            }
            if (*netbuffer).checksum & NCMD_SETUP != 0 {
                if (*netbuffer).player as i32 != VERSION {
                    I_Error!("Different DOOM versions cannot play a net game!");
                }
                let r = (*netbuffer).retransmitfrom as i32;
                startskill = r & 15;
                deathmatch = (r & 0xc0) >> 6;
                nomonsters = (r & 0x20) > 0;
                respawnparm = (r & 0x10) > 0;
                startmap = (*netbuffer).starttic as i32 & 0x3f;
                startepisode = (*netbuffer).starttic as i32 >> 6;
                return;
            }
        }
    } else {
        // key player, send the setup info
        println!("sending network start info...");
        loop {
            CheckAbort();
            for i in 0..(*doomcom).numnodes as i32 {
                let mut r = startskill;
                if deathmatch != 0 {
                    r |= deathmatch << 6;
                }
                if nomonsters {
                    r |= 0x20;
                }
                if respawnparm {
                    r |= 0x10;
                }
                (*netbuffer).retransmitfrom = r as u8;
                (*netbuffer).starttic = (startepisode * 64 + startmap) as u8;
                (*netbuffer).player = VERSION as u8;
                (*netbuffer).numtics = 0;
                HSendPacket(i, NCMD_SETUP);
            }

            let mut i = 10;
            while i != 0 && HGetPacket() {
                if (((*netbuffer).player & 0x7f) as usize) < MAXNETNODES {
                    gotinfo[((*netbuffer).player & 0x7f) as usize] = true;
                }
                i -= 1;
            }

            let mut i = 1;
            while i < (*doomcom).numnodes as usize {
                if !gotinfo[i] {
                    break;
                }
                i += 1;
            }
            if i >= (*doomcom).numnodes as usize {
                break;
            }
        }
    }
}

/// Works out player numbers among the net participants.
pub unsafe fn D_CheckNetGame() {
    for i in 0..MAXNETNODES {
        nodeingame[i] = false;
        nettics[i] = 0;
        remoteresend[i] = false; // set when local needs tics
        resendto[i] = 0; // which tic to start sending
    }

    // I_InitNetwork sets doomcom and netgame
    I_InitNetwork();
    if (*doomcom).id != DOOMCOM_ID {
        I_Error!("Doomcom buffer invalid!");
    }

    netbuffer = &raw mut (*doomcom).data;
    consoleplayer = (*doomcom).consoleplayer as i32;
    displayplayer = consoleplayer;
    if netgame {
        D_ArbitrateNetStart();
    }

    println!(
        "startskill {}  deathmatch: {}  startmap: {}  startepisode: {}",
        startskill, deathmatch, startmap, startepisode
    );

    // read values out of doomcom
    ticdup = (*doomcom).ticdup as i32;
    maxsend = BACKUPTICS as i32 / (2 * ticdup) - 1;
    if maxsend < 1 {
        maxsend = 1;
    }

    for i in 0..(*doomcom).numplayers as usize {
        playeringame[i] = true;
    }
    for i in 0..(*doomcom).numnodes as usize {
        nodeingame[i] = true;
    }

    println!(
        "player {} of {} ({} nodes)",
        consoleplayer + 1,
        (*doomcom).numplayers,
        (*doomcom).numnodes
    );
}

/// Called before quitting to leave a net game without hanging the other
/// players.
pub unsafe fn D_QuitNetGame() {
    if let Some(f) = (*(&raw mut debugfile)).as_mut() {
        let _ = f.flush();
    }

    if !netgame || !usergame || consoleplayer == -1 || demoplayback {
        return;
    }

    // send a bunch of packets for security
    (*netbuffer).player = consoleplayer as u8;
    (*netbuffer).numtics = 0;
    for _i in 0..4 {
        for j in 1..(*doomcom).numnodes as usize {
            if nodeingame[j] {
                HSendPacket(j as i32, NCMD_EXIT);
            }
        }
        I_WaitVBL(1);
    }
}

pub static mut frametics: [i32; 4] = [0; 4];
pub static mut frameon: i32 = 0;
pub static mut frameskip: [i32; 4] = [0; 4];
pub static mut oldnettics: i32 = 0;

static mut oldentertics: i32 = 0;

pub unsafe fn TryRunTics() {
    // get real tics
    let entertic = I_GetTime() / ticdup;
    let realtics = entertic - oldentertics;

    // get available tics
    NetUpdate();

    let mut lowtic = MAXINT;
    let mut numplaying = 0;
    for i in 0..(*doomcom).numnodes as usize {
        if nodeingame[i] {
            numplaying += 1;
            if nettics[i] < lowtic {
                lowtic = nettics[i];
            }
        }
    }
    let availabletics = lowtic - gametic / ticdup;

    // The original waits here for the next tic, which capped the display at
    // 35 fps; with the FPS Cap option off, go draw another in-between frame instead (see r_interp.rs).
    if fpsCap & 1 == 0 && availabletics < 1 {
        // a stalled net game must still give the menu a chance to work
        if realtics >= 20 {
            oldentertics = entertic;
            M_Ticker();
        }
        return;
    }
    oldentertics = entertic;

    // decide how many tics to run
    let mut counts = if realtics < availabletics - 1 {
        realtics + 1
    } else if realtics < availabletics {
        realtics
    } else {
        availabletics
    };

    if counts < 1 {
        counts = 1;
    }

    frameon += 1;

    debug_out!("=======real: {}  avail: {}  game: {}\n", realtics, availabletics, counts);

    if !demoplayback {
        // ideally nettics[0] should be 1 - 3 tics above lowtic if we are
        // consistantly slower, speed up time
        let mut i = 0;
        while i < MAXPLAYERS {
            if playeringame[i] {
                break;
            }
            i += 1;
        }
        if consoleplayer != i as i32 && i < MAXPLAYERS {
            // the key player does not adapt
            let nfp = nodeforplayer[i] as usize;
            if nettics[0] <= nettics[nfp] {
                gametime -= 1;
            }
            frameskip[(frameon & 3) as usize] = (oldnettics > nettics[nfp]) as i32;
            oldnettics = nettics[0];
            if frameskip[0] != 0 && frameskip[1] != 0 && frameskip[2] != 0 && frameskip[3] != 0 {
                skiptics = 1;
            }
        }
    }

    // wait for new tics if needed
    while lowtic < gametic / ticdup + counts {
        NetUpdate();
        lowtic = MAXINT;

        for i in 0..(*doomcom).numnodes as usize {
            if nodeingame[i] && nettics[i] < lowtic {
                lowtic = nettics[i];
            }
        }

        if lowtic < gametic / ticdup {
            I_Error!("TryRunTics: lowtic < gametic");
        }

        // don't stay in here forever -- give the menu a chance to work
        if I_GetTime() / ticdup - entertic >= 20 {
            M_Ticker();
            return;
        }
        // (the C version spins here; yield the CPU while waiting)
        I_Sleep(1);
    }

    // run the count * ticdup dics
    while counts > 0 {
        counts -= 1;
        for i in 0..ticdup {
            if gametic / ticdup > lowtic {
                I_Error!("gametic>lowtic");
            }
            if advancedemo {
                D_DoAdvanceDemo();
            }
            M_Ticker();
            R_InterpTic();
            G_Ticker();
            gametic += 1;

            // modify command for duplicated tics
            if i != ticdup - 1 {
                let buf = ((gametic / ticdup) % BACKUPTICS as i32) as usize;
                for j in 0..MAXPLAYERS {
                    let cmd = &mut netcmds[j][buf];
                    cmd.chatchar = 0;
                    if cmd.buttons as i32 & BT_SPECIAL != 0 {
                        cmd.buttons = 0;
                    }
                }
            }
        }
        NetUpdate(); // check for new console commands
    }
    let _ = numplaying;
}
