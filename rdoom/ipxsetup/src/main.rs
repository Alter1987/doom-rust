//! ipxsetup: port of the DOOM II IPX network driver (IPXSETUP.C, IPXNET.C,
//! DOOMNET.C).
//!
//! The DOS driver found the other nodes with IPX broadcasts, hooked an
//! interrupt vector and ran DOOM with `-net <address of doomcom>`. Here the
//! same node discovery protocol (setupdata_t broadcast once a second until
//! every node has found every other node, console player chosen by address
//! order) runs over UDP broadcast, and rdoom is then started with its own
//! UDP driver: `-net <player> <host> <host> ...`.
//!
//! Options: `-nodes <n>` (default 2), `-port <n>` (UDP port, also passed to
//! rdoom, default 5029), `-bcast <addr>` (broadcast address, default
//! 255.255.255.255), `@responsefile`. `-vector` is accepted and ignored.
//! Every other argument is passed through to rdoom.

use std::net::{Ipv4Addr, SocketAddr, SocketAddrV4, UdpSocket};
use std::process::{exit, Command};
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

const MAXNETNODES: usize = 8;
const MAXPLAYERS: usize = 4;
/// rdoom's default DOOMPORT; setup and game share the port like IPX did.
const DEFAULT_PORT: u16 = 5029;

const STR_NETABORT: &str = "Network game synchronization aborted.";
const STR_UNKNOWN: &str = "Got an unknown game packet during setup";
const STR_FOUND: &str = "Found a node!";
const STR_LOOKING: &str = "Looking for a node";
const STR_NONESPEC: &str = "No players specified for game!";
const STR_NORESP: &str = "No such response file!";
const STR_FOUNDRESP: &str = "Found response file";
const STR_DOOMNETDRV: &str = "DOOM II NETWORK DEVICE DRIVER (UDP)";
const STR_USEALT: &str = "Using alternate port";
const STR_RETURNED: &str = "Returned from DOOM II";

/// Setup packets start with this tag; anything else from a known node is an
/// early game packet (the C code used time == -1 for setup packets).
const SETUP_MAGIC: &[u8; 4] = b"DSET";

#[derive(Clone, Copy, Default, Debug)]
struct SetupData {
    gameid: i16,
    drone: i16,
    nodesfound: i16,
    nodeswanted: i16,
}

struct Node {
    addr: Ipv4Addr,
    setup: SetupData,
}

fn error(msg: &str) -> ! {
    println!("{}", msg);
    exit(1);
}

/// stricmp-style CheckParm; returns the argument index or 0.
fn check_parm(args: &[String], parm: &str) -> usize {
    args.iter().skip(1).position(|a| a.eq_ignore_ascii_case(parm)).map_or(0, |i| i + 1)
}

/// FindResponseFile: `@file` is replaced by the whitespace separated words
/// of the file (characters '!'..'z' form words, as in the original).
fn find_response_file(args: Vec<String>) -> Vec<String> {
    let Some(i) = args.iter().skip(1).position(|a| a.starts_with('@')).map(|i| i + 1) else {
        return args;
    };
    let name = &args[i][1..];
    let data = std::fs::read(name).unwrap_or_else(|_| error(STR_NORESP));
    println!("{} \"{}\"!", STR_FOUNDRESP, name.to_uppercase());
    let mut out = vec![args[0].clone()];
    for word in data.split(|&c| !(c > b' ' && c <= b'z')).filter(|w| !w.is_empty()) {
        out.push(String::from_utf8_lossy(word).into_owned());
    }
    out.extend(args[i + 1..].iter().cloned());
    out
}

fn parse_num(s: &str) -> Option<u32> {
    if let Some(h) = s.strip_prefix("0x").or_else(|| s.strip_prefix("0X")) {
        u32::from_str_radix(h, 16).ok()
    } else {
        s.parse().ok()
    }
}

fn encode(nonce: u32, s: &SetupData) -> [u8; 16] {
    let mut b = [0u8; 16];
    b[0..4].copy_from_slice(SETUP_MAGIC);
    b[4..8].copy_from_slice(&nonce.to_le_bytes());
    b[8..10].copy_from_slice(&s.gameid.to_le_bytes());
    b[10..12].copy_from_slice(&s.drone.to_le_bytes());
    b[12..14].copy_from_slice(&s.nodesfound.to_le_bytes());
    b[14..16].copy_from_slice(&s.nodeswanted.to_le_bytes());
    b
}

fn decode(b: &[u8]) -> Option<(u32, SetupData)> {
    if b.len() != 16 || &b[0..4] != SETUP_MAGIC {
        return None;
    }
    let s16 = |o: usize| i16::from_le_bytes([b[o], b[o + 1]]);
    Some((
        u32::from_le_bytes([b[4], b[5], b[6], b[7]]),
        SetupData { gameid: s16(8), drone: s16(10), nodesfound: s16(12), nodeswanted: s16(14) },
    ))
}

/// LookForNodes: returns (nodes, consoleplayer, numplayers). nodes[0] is this
/// machine.
fn look_for_nodes(sock: &UdpSocket, bcast: SocketAddr, numnetnodes: usize) -> (Vec<Node>, usize, usize) {
    println!("Attempting to find all players for {} player net play. Press ESC to exit.", numnetnodes);
    print!("{}", STR_LOOKING);
    flush();

    // A random id lets us recognise our own broadcast when it loops back,
    // which is also how we learn our own address as the LAN sees it.
    let nonce = {
        let t = SystemTime::now().duration_since(UNIX_EPOCH).unwrap_or_default();
        (t.as_nanos() as u32) ^ std::process::id().rotate_left(16)
    };

    let mut nodes: Vec<Node> = vec![Node {
        addr: Ipv4Addr::UNSPECIFIED,
        setup: SetupData { gameid: 0, drone: 0, nodesfound: 1, nodeswanted: numnetnodes as i16 },
    }];
    let mut nonces: Vec<u32> = vec![nonce];
    let mut self_known = numnetnodes == 1;
    let mut last_send: Option<Instant> = None;
    let mut buf = [0u8; 1024];

    loop {
        // check for aborting
        if w32::esc_pressed() {
            error(&format!("\n\n{}", STR_NETABORT));
        }

        // listen to the network
        while let Ok((len, from)) = sock.recv_from(&mut buf) {
            let SocketAddr::V4(from) = from else { continue };
            let pkt = decode(&buf[..len]);
            let known = match &pkt {
                Some((n, _)) => nonces.iter().position(|x| x == n),
                None => nodes.iter().position(|nd| nd.addr == *from.ip()),
            };

            let Some((n, setup)) = pkt else {
                // an early game packet, not a setup packet
                match known {
                    None => error(STR_UNKNOWN),
                    // if it already started, it must have found all nodes
                    Some(k) => nodes[k].setup.nodesfound = nodes[k].setup.nodeswanted,
                }
                continue;
            };

            if let Some(k) = known {
                // update setup info
                if k == 0 {
                    if !self_known {
                        nodes[0].addr = *from.ip();
                        self_known = true;
                    }
                    // keep our own counters
                } else {
                    nodes[k].setup = setup;
                }
                continue; // already know that node address
            }

            // this is a new node
            if nodes.len() >= MAXNETNODES {
                continue;
            }
            nodes.push(Node { addr: *from.ip(), setup });
            nonces.push(n);
            println!("\n{}", STR_FOUND);
            if nodes.len() < numnetnodes {
                print!("{}", STR_LOOKING);
                flush();
            }
        }

        // If our own broadcast never loops back, ask the stack which local
        // address it would use to reach another node.
        if !self_known && nodes.len() > 1 {
            let probe = UdpSocket::bind("0.0.0.0:0").and_then(|s| {
                s.connect(SocketAddrV4::new(nodes[1].addr, 9))?;
                s.local_addr()
            });
            if let Ok(SocketAddr::V4(a)) = probe {
                nodes[0].addr = *a.ip();
                self_known = true;
            }
        }

        // we are done if all nodes have found all other nodes
        let done = nodes.len() == nodes[0].setup.nodeswanted as usize
            && nodes.iter().all(|nd| nd.setup.nodesfound == nd.setup.nodeswanted)
            && self_known;
        if done {
            // Tell the others once more that we have everybody: unlike IPX,
            // our game packets go to rdoom, so a node that is still looking
            // would never see them.
            nodes[0].setup.nodesfound = nodes.len() as i16;
            let pkt = encode(nonce, &nodes[0].setup);
            for _ in 0..3 {
                let _ = sock.send_to(&pkt, bcast);
                std::thread::sleep(Duration::from_millis(100));
            }
            break;
        }

        // send out a broadcast packet every second
        if last_send.map_or(true, |t| t.elapsed() >= Duration::from_secs(1)) {
            last_send = Some(Instant::now());
            print!(".");
            flush();
            nodes[0].setup.nodesfound = nodes.len() as i16;
            let _ = sock.send_to(&encode(nonce, &nodes[0].setup), bcast);
        }
        std::thread::sleep(Duration::from_millis(10));
    }

    // count players
    let mut total = 0;
    let mut console = 0;
    for (i, nd) in nodes.iter().enumerate() {
        if nd.setup.drone != 0 {
            continue;
        }
        total += 1;
        if total > MAXPLAYERS {
            error(&format!("More than {} players specified!", MAXPLAYERS));
        }
        // lower address (ties broken by id) gets the lower player number
        if (nd.addr.octets(), nonces[i]) < (nodes[0].addr.octets(), nonces[0]) {
            console += 1;
        }
    }
    if total == 0 {
        error(STR_NONESPEC);
    }
    println!("Console is player {} of {}", console + 1, total);
    (nodes, console, total)
}

fn flush() {
    use std::io::Write;
    let _ = std::io::stdout().flush();
}

/// LaunchDOOM: rdoom.exe next to this program, else from the current
/// directory / PATH.
fn doom_exe() -> std::path::PathBuf {
    if let Ok(me) = std::env::current_exe() {
        let p = me.with_file_name("rdoom.exe");
        if p.exists() {
            return p;
        }
    }
    "rdoom".into()
}

fn main() {
    println!("\n-----------------------------\n{}\n-----------------------------", STR_DOOMNETDRV);

    let args = find_response_file(std::env::args().collect());

    let mut numnetnodes = 2usize;
    let i = check_parm(&args, "-nodes");
    if i != 0 && i + 1 < args.len() {
        numnetnodes = args[i + 1].parse().unwrap_or(2);
    }
    if !(1..=MAXNETNODES).contains(&numnetnodes) {
        error(&format!("-nodes must be between 1 and {}", MAXNETNODES));
    }

    let i = check_parm(&args, "-vector");
    if i != 0 {
        println!("-vector has no meaning on this platform, ignored.");
    }

    let mut port = DEFAULT_PORT;
    let i = check_parm(&args, "-port");
    if i != 0 && i + 1 < args.len() {
        port = parse_num(&args[i + 1]).and_then(|p| u16::try_from(p).ok()).unwrap_or(DEFAULT_PORT);
        println!("{} {} for network", STR_USEALT, port);
    }

    let mut bcast_ip = Ipv4Addr::BROADCAST;
    let i = check_parm(&args, "-bcast");
    if i != 0 && i + 1 < args.len() {
        bcast_ip = args[i + 1].parse().unwrap_or_else(|_| error("bad -bcast address"));
    }
    let bcast = SocketAddr::V4(SocketAddrV4::new(bcast_ip, port));

    // InitNetwork
    let sock = UdpSocket::bind(("0.0.0.0", port)).unwrap_or_else(|e| error(&format!("Couldn't open UDP port {}: {}", port, e)));
    sock.set_broadcast(true).unwrap_or_else(|e| error(&format!("Couldn't enable broadcast: {}", e)));
    sock.set_nonblocking(true).unwrap_or_else(|e| error(&format!("{}", e)));

    let (nodes, console, _total) = look_for_nodes(&sock, bcast, numnetnodes);
    drop(sock); // rdoom binds the same port

    // build the argument list for DOOM, adding -net <player> <hosts>
    let mut newargs: Vec<String> = Vec::new();
    let mut k = 1;
    while k < args.len() {
        let a = args[k].to_ascii_lowercase();
        if matches!(a.as_str(), "-nodes" | "-port" | "-vector" | "-bcast") {
            k += 2;
            continue;
        }
        newargs.push(args[k].clone());
        k += 1;
    }
    if port != DEFAULT_PORT {
        newargs.push("-port".into());
        newargs.push(port.to_string());
    }
    newargs.push("-net".into());
    newargs.push((console + 1).to_string());
    for nd in nodes.iter().skip(1) {
        newargs.push(nd.addr.to_string());
    }

    let exe = doom_exe();
    println!("{} {}", exe.display(), newargs.join(" "));
    match Command::new(&exe).args(&newargs).status() {
        Ok(_) => println!("{}", STR_RETURNED),
        Err(e) => error(&format!("Couldn't run {}: {}", exe.display(), e)),
    }
}
