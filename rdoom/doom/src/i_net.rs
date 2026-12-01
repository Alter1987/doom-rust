//! i_net.c: UDP network driver. Same command line and wire format as the
//! Linux version (`-net <playernum> <host> [<host> ...]`, `-port`,
//! `-dup`, `-extratic`), using std's UdpSocket instead of BSD sockets.

use crate::*;
use core::mem::size_of;
use std::net::{IpAddr, Ipv4Addr, SocketAddr, ToSocketAddrs, UdpSocket};

/// For some odd reason...
pub static mut DOOMPORT: u16 = 5000 /* IPPORT_USERRESERVED */ + 0x1d;

static mut insocket: Option<UdpSocket> = None;
static mut sendaddress: [Option<SocketAddr>; MAXNETNODES] = [None; MAXNETNODES];

static mut netget: Option<unsafe fn()> = None;
static mut netsend: Option<unsafe fn()> = None;

static mut doomcom_storage: doomcom_t = zeroed();

/// Serialise the packet in network byte order exactly like PacketSend.
unsafe fn encode(nb: &doomdata_t, len: usize) -> Vec<u8> {
    let mut b = Vec::with_capacity(size_of::<doomdata_t>());
    b.extend_from_slice(&nb.checksum.to_be_bytes());
    b.push(nb.retransmitfrom);
    b.push(nb.starttic);
    b.push(nb.player);
    b.push(nb.numtics);
    for c in nb.cmds.iter() {
        b.push(c.forwardmove as u8);
        b.push(c.sidemove as u8);
        b.extend_from_slice(&c.angleturn.to_be_bytes());
        b.extend_from_slice(&c.consistancy.to_be_bytes());
        b.push(c.chatchar);
        b.push(c.buttons);
    }
    b.truncate(len);
    b
}

unsafe fn decode(b: &[u8], nb: &mut doomdata_t) {
    let get = |i: usize| -> u8 { b.get(i).copied().unwrap_or(0) };
    nb.checksum = u32::from_be_bytes([get(0), get(1), get(2), get(3)]);
    nb.retransmitfrom = get(4);
    nb.starttic = get(5);
    nb.player = get(6);
    nb.numtics = get(7);
    for c in 0..(nb.numtics as usize).min(BACKUPTICS) {
        let o = 8 + c * 8;
        let cmd = &mut nb.cmds[c];
        cmd.forwardmove = get(o) as i8;
        cmd.sidemove = get(o + 1) as i8;
        cmd.angleturn = i16::from_be_bytes([get(o + 2), get(o + 3)]);
        cmd.consistancy = i16::from_be_bytes([get(o + 4), get(o + 5)]);
        cmd.chatchar = get(o + 6);
        cmd.buttons = get(o + 7);
    }
}

pub unsafe fn PacketSend() {
    let dc = &*doomcom;
    let pkt = encode(&*netbuffer, dc.datalength as usize);
    if let (Some(sock), Some(addr)) = ((*(&raw const insocket)).as_ref(), sendaddress[dc.remotenode as usize]) {
        let _ = sock.send_to(&pkt, addr);
    }
}

static mut first: bool = true;

pub unsafe fn PacketGet() {
    let mut buf = [0u8; size_of::<doomdata_t>() + 16];
    let Some(sock) = (*(&raw const insocket)).as_ref() else {
        (*doomcom).remotenode = -1;
        return;
    };
    let (c, from) = match sock.recv_from(&mut buf) {
        Ok(r) => r,
        Err(e) => {
            if e.kind() != std::io::ErrorKind::WouldBlock && e.kind() != std::io::ErrorKind::ConnectionReset {
                I_Error!("GetPacket: {}", e);
            }
            (*doomcom).remotenode = -1; // no packet
            return;
        }
    };

    if first {
        println!(
            "len={}:p=[0x{:x} 0x{:x}] ",
            c,
            u32::from_ne_bytes([buf[0], buf[1], buf[2], buf[3]]),
            u32::from_ne_bytes([buf[4], buf[5], buf[6], buf[7]])
        );
    }
    first = false;

    // find remote node number (the C code compares addresses only)
    let mut i = 0usize;
    while i < (*doomcom).numnodes as usize {
        if let Some(a) = sendaddress[i] {
            if a.ip() == from.ip() {
                break;
            }
        }
        i += 1;
    }

    if i == (*doomcom).numnodes as usize {
        // packet is not from one of the players (new game broadcast)
        (*doomcom).remotenode = -1; // no packet
        return;
    }

    (*doomcom).remotenode = i as i16; // good packet from a game player
    (*doomcom).datalength = c as i16;

    // byte swap
    decode(&buf[..c], &mut *netbuffer);
}

pub unsafe fn GetLocalAddress() -> IpAddr {
    IpAddr::V4(Ipv4Addr::LOCALHOST)
}

pub unsafe fn I_InitNetwork() {
    doomcom = &raw mut doomcom_storage;
    *doomcom = zeroed();
    let dc = &mut *doomcom;

    // set up for network
    let i = M_CheckParm(c!("-dup"));
    if i != 0 && i < myargc - 1 {
        dc.ticdup = (*argv(i + 1) as i16 - b'0' as i16).clamp(1, 9);
    } else {
        dc.ticdup = 1;
    }

    dc.extratics = if M_CheckParm(c!("-extratic")) != 0 { 1 } else { 0 };

    let p = M_CheckParm(c!("-port"));
    if p != 0 && p < myargc - 1 {
        DOOMPORT = atoi(argv(p + 1)) as u16;
        println!("using alternate port {}", DOOMPORT);
    }

    // parse network game options,
    //  -net <consoleplayer> <host> <host> ...
    let i = M_CheckParm(c!("-net"));
    if i == 0 {
        // single player game
        netgame = false;
        dc.id = DOOMCOM_ID;
        dc.numplayers = 1;
        dc.numnodes = 1;
        dc.deathmatch = 0;
        dc.consoleplayer = 0;
        return;
    }

    netsend = Some(PacketSend);
    netget = Some(PacketGet);
    netgame = true;

    // parse player number and host list
    dc.consoleplayer = (*argv(i + 1) - b'1') as i16;

    dc.numnodes = 1; // this node for sure

    let mut i = i + 1;
    loop {
        i += 1;
        if i >= myargc || *argv(i) == b'-' {
            break;
        }
        let host = cstr(argv(i)).into_owned();
        let addr = if let Some(ip) = host.strip_prefix('.') {
            match ip.parse::<Ipv4Addr>() {
                Ok(a) => SocketAddr::new(IpAddr::V4(a), DOOMPORT),
                Err(_) => I_Error!("bad address {}", host),
            }
        } else {
            // accept "host" or "host:port"
            let with_port = if host.contains(':') { host.clone() } else { format!("{}:{}", host, DOOMPORT) };
            match with_port.to_socket_addrs().ok().and_then(|mut it| it.find(|a| a.is_ipv4())) {
                Some(a) => a,
                None => I_Error!("gethostbyname: couldn't find {}", host),
            }
        };
        if dc.numnodes as usize >= MAXNETNODES {
            I_Error!("too many network nodes");
        }
        sendaddress[dc.numnodes as usize] = Some(addr);
        dc.numnodes += 1;
    }

    dc.id = DOOMCOM_ID;
    dc.numplayers = dc.numnodes;

    // build message to receive
    let sock = match UdpSocket::bind(("0.0.0.0", DOOMPORT)) {
        Ok(s) => s,
        Err(e) => I_Error!("BindToPort: bind: {}", e),
    };
    if sock.set_nonblocking(true).is_err() {
        I_Error!("can't make socket non-blocking");
    }
    insocket = Some(sock);
}

pub unsafe fn I_NetCmd() {
    match (*doomcom).command {
        CMD_SEND => {
            if let Some(f) = netsend {
                f();
            }
        }
        CMD_GET => {
            if let Some(f) = netget {
                f();
            }
        }
        c => I_Error!("Bad net cmd: {}\n", c),
    }
}
