//! sersetup: port of the DOOM II serial device driver (SERSETUP.C, PORT.C,
//! DOOMNET.C).
//!
//! The DOS driver programmed the 8250/16550 UART directly, framed packets
//! on the serial line, and served DOOM's network interrupt. Here the COM
//! port is opened through Win32, the same modem handling, connection
//! handshake and packet framing are kept, and rdoom is started with its UDP
//! driver pointed at a local relay socket:
//! `rdoom ... -port <gameport> -net <player> 127.0.0.1:<relayport>`.
//! Every UDP packet from rdoom is framed onto the serial line, and every
//! complete frame from the line is handed back to rdoom.
//!
//! Options: `-com1`..`-com4` (any `-com<n>` works), `-9600` `-14400` `-19200`
//! `-38400` `-57600` `-115200`, `-dial <number>`, `-answer` (both read
//! modem.cfg), `-player1`, `-player2`, `-gameport <n>` (rdoom's UDP port,
//! default 5029), `-relayport <n>` (default 5030), `@responsefile`.
//! `-port`, `-irq` and `-8250` are accepted and ignored. Every other
//! argument is passed through to rdoom.

use std::collections::VecDeque;
use std::net::{Ipv4Addr, SocketAddr, SocketAddrV4, UdpSocket};
use std::process::{exit, Command};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};
use w32::*;

const STR_DROPDTR: &str = "Dropping DTR";
const STR_CLEANEXIT: &str = "Clean exit from SERSETUP";
const STR_ATTEMPT: &str = "Attempting to connect across serial link, press escape to abort.";
const STR_NETABORT: &str = "Network game synchronization aborted.";
const STR_DUPLICATE: &str = "Duplicate id string, try again or check modem init string.";
const STR_MODEMCMD: &str = "Modem command : ";
const STR_MODEMRESP: &str = "Modem response: ";
const STR_RESPABORT: &str = "Modem response aborted.";
const STR_CANTREAD: &str = "Couldn't read MODEM.CFG";
const STR_DIALING: &str = "Dialing...";
const STR_CONNECT: &str = "CONNECT";
const STR_WAITRING: &str = "Waiting for ring...";
const STR_RING: &str = "RING";
const STR_NORESP: &str = "No such response file!";
const STR_DOOMSERIAL: &str = "DOOM II SERIAL DEVICE DRIVER v1.4";
const STR_RETURNED: &str = "Returned from DOOM II";
const STR_PORTSET: &str = "Setting port to";

const QUESIZE: usize = 2048;
const MAXPACKET: usize = 512;
const FRAMECHAR: u8 = 0x70;

const DEFAULT_GAMEPORT: u16 = 5029;
const DEFAULT_RELAYPORT: u16 = 5030;

/// The COM port handle, shared with the transmit thread.
#[derive(Clone, Copy)]
struct Handle(HANDLE);
unsafe impl Send for Handle {}
unsafe impl Sync for Handle {}

struct Ser {
    args: Vec<String>,
    port: Handle,
    comport: u32,
    baudbits: u32,

    inque: VecDeque<u8>,
    outque: Arc<Mutex<VecDeque<u8>>>,
    running: Arc<AtomicBool>,

    usemodem: bool,
    startup: String,
    shutdown: String,

    packet: [u8; MAXPACKET + 1],
    packetlen: usize,
    inescape: bool,
    newpacket: bool,

    consoleplayer: i32,
}

/// stricmp-style CheckParm; returns the argument index or 0.
fn check_parm(args: &[String], parm: &str) -> usize {
    args.iter().skip(1).position(|a| a.eq_ignore_ascii_case(parm)).map_or(0, |i| i + 1)
}

fn i_error(msg: &str) -> ! {
    println!("{}", msg);
    exit(1);
}

/// FindResponseFile: `@file` is replaced by the whitespace separated words
/// of the file (characters '!'..'z' form words, as in the original).
fn find_response_file(args: Vec<String>) -> Vec<String> {
    let Some(i) = args.iter().skip(1).position(|a| a.starts_with('@')).map(|i| i + 1) else {
        return args;
    };
    let name = &args[i][1..];
    let data = std::fs::read(name).unwrap_or_else(|_| i_error(STR_NORESP));
    println!("Found response file \"{}\"!", name.to_uppercase());
    let mut out = vec![args[0].clone()];
    for word in data.split(|&c| !(c > b' ' && c <= b'z')).filter(|w| !w.is_empty()) {
        out.push(String::from_utf8_lossy(word).into_owned());
    }
    out.extend(args[i + 1..].iter().cloned());
    out
}

fn flush() {
    use std::io::Write;
    let _ = std::io::stdout().flush();
}

fn delay(ms: u64) {
    std::thread::sleep(Duration::from_millis(ms));
}

impl Ser {
    fn check_parm(&self, parm: &str) -> usize {
        check_parm(&self.args, parm)
    }

    // ------------------------------------------------------------------
    // port.c
    // ------------------------------------------------------------------

    /// GetUart: pick the COM port.
    fn get_uart(&mut self) {
        self.comport = 1;
        for a in self.args.iter().skip(1) {
            let l = a.to_ascii_lowercase();
            if let Some(n) = l.strip_prefix("-com").and_then(|n| n.parse::<u32>().ok()) {
                self.comport = n;
                break;
            }
        }
        if self.check_parm("-port") != 0 || self.check_parm("-irq") != 0 {
            println!("-port and -irq have no meaning on this platform, ignored.");
        }
        println!("Using COM{}", self.comport);
    }

    /// InitPort
    fn init_port(&mut self) {
        self.get_uart();

        let name = wide(&format!("\\\\.\\COM{}", self.comport));
        let h = unsafe {
            CreateFileW(name.as_ptr(), GENERIC_READ | GENERIC_WRITE, 0, core::ptr::null_mut(), OPEN_EXISTING, 0, core::ptr::null_mut())
        };
        if h == INVALID_HANDLE_VALUE || h.is_null() {
            i_error(&format!("Couldn't open COM{} (error {})", self.comport, unsafe { GetLastError() }));
        }
        self.port = Handle(h);

        // init com port settings
        let baud = 115200 / self.baudbits.max(1);
        println!("{} {} baud", STR_PORTSET, baud);
        unsafe {
            let mut dcb: DCB = core::mem::zeroed();
            dcb.DCBlength = core::mem::size_of::<DCB>() as u32;
            if GetCommState(h, &mut dcb) == 0 {
                i_error("GetCommState failed");
            }
            dcb.BaudRate = baud;
            dcb.bitfield = DCB_BINARY_DTR_RTS; // N81, DTR+RTS on, no flow control
            dcb.ByteSize = 8;
            dcb.Parity = NOPARITY;
            dcb.StopBits = ONESTOPBIT;
            if SetCommState(h, &dcb) == 0 {
                i_error(&format!("SetCommState failed (error {})", GetLastError()));
            }
            // reads return at once with whatever is buffered
            let t = COMMTIMEOUTS {
                ReadIntervalTimeout: u32::MAX,
                ReadTotalTimeoutMultiplier: 0,
                ReadTotalTimeoutConstant: 0,
                WriteTotalTimeoutMultiplier: 0,
                WriteTotalTimeoutConstant: 2000,
            };
            SetCommTimeouts(h, &t);
            // clear out any pending uart events
            PurgeComm(h, PURGE_RXCLEAR | PURGE_TXCLEAR);
        }

        // The transmit "interrupt": drains outque onto the line, 16 bytes at
        // a time like isr_16550.
        let outque = self.outque.clone();
        let running = self.running.clone();
        let port = self.port;
        std::thread::spawn(move || {
            let port = port;
            let mut chunk = [0u8; 16];
            while running.load(Ordering::Relaxed) {
                let n = {
                    let mut q = outque.lock().unwrap();
                    let n = q.len().min(chunk.len());
                    for (i, c) in q.drain(..n).enumerate() {
                        chunk[i] = c;
                    }
                    n
                };
                if n == 0 {
                    delay(1);
                    continue;
                }
                let mut written = 0u32;
                unsafe { WriteFile(port.0, chunk.as_ptr() as *const _, n as u32, &mut written, core::ptr::null_mut()) };
            }
        });
    }

    /// ShutdownPort
    fn shutdown_port(&mut self) {
        // let queued bytes go out
        let until = Instant::now() + Duration::from_millis(500);
        while !self.outque.lock().unwrap().is_empty() && Instant::now() < until {
            delay(5);
        }
        self.running.store(false, Ordering::Relaxed);
        delay(20);
        if !self.port.0.is_null() {
            unsafe {
                EscapeCommFunction(self.port.0, CLRDTR);
                CloseHandle(self.port.0);
            }
            self.port = Handle(core::ptr::null_mut());
        }
    }

    /// Pull whatever the driver has buffered into inque (the receive ISR).
    fn fill_inque(&mut self) {
        if self.port.0.is_null() {
            return;
        }
        let mut buf = [0u8; 512];
        loop {
            let mut got = 0u32;
            let ok = unsafe { ReadFile(self.port.0, buf.as_mut_ptr() as *mut _, buf.len() as u32, &mut got, core::ptr::null_mut()) };
            if ok == 0 || got == 0 {
                break;
            }
            self.inque.extend(&buf[..got as usize]);
            if self.inque.len() >= QUESIZE {
                break;
            }
        }
    }

    fn read_byte(&mut self) -> i32 {
        if self.inque.is_empty() {
            self.fill_inque();
        }
        self.inque.pop_front().map_or(-1, |c| c as i32)
    }

    // ------------------------------------------------------------------
    // sersetup.c
    // ------------------------------------------------------------------

    /// write_buffer
    fn write_buffer(&mut self, buffer: &[u8]) {
        let mut q = self.outque.lock().unwrap();
        // if this would overrun the buffer, throw everything else out
        if q.len() + buffer.len() > QUESIZE {
            q.clear();
        }
        q.extend(buffer);
    }

    /// Error: for abnormal program terminations (None = clean exit).
    fn error(&mut self, error: Option<&str>) -> ! {
        if self.usemodem && !self.port.0.is_null() {
            println!();
            println!("\n{}", STR_DROPDTR);
            unsafe { EscapeCommFunction(self.port.0, CLRDTR) };
            delay(1250);
            unsafe { EscapeCommFunction(self.port.0, SETDTR) };
            self.modem_command("+++");
            delay(1250);
            let s = self.shutdown.clone();
            self.modem_command(&s);
            delay(1250);
        }
        self.shutdown_port();

        if let Some(e) = error {
            println!("{}", e);
            exit(1);
        }
        println!("{}", STR_CLEANEXIT);
        exit(0);
    }

    /// ReadPacket: true once a complete frame is in packet[..packetlen].
    fn read_packet(&mut self) -> bool {
        self.fill_inque();
        // if the buffer has overflowed, throw everything out
        if self.inque.len() > QUESIZE - 4 {
            self.inque.clear();
            self.newpacket = true;
            return false;
        }

        if self.newpacket {
            self.packetlen = 0;
            self.newpacket = false;
        }

        loop {
            let c = self.read_byte();
            if c < 0 {
                return false; // haven't read a complete packet
            }
            let c = c as u8;
            if self.inescape {
                self.inescape = false;
                if c != FRAMECHAR {
                    self.newpacket = true;
                    return true; // got a good packet
                }
            } else if c == FRAMECHAR {
                self.inescape = true;
                continue; // don't know yet if it is a terminator
            } // or a literal FRAMECHAR

            if self.packetlen >= MAXPACKET {
                continue; // oversize packet
            }
            self.packet[self.packetlen] = c;
            self.packetlen += 1;
        }
    }

    /// WritePacket
    fn write_packet(&mut self, buffer: &[u8]) {
        if buffer.len() > MAXPACKET {
            return;
        }
        let mut local = Vec::with_capacity(MAXPACKET * 2 + 2);
        for &c in buffer {
            if c == FRAMECHAR {
                local.push(FRAMECHAR); // escape it for literal
            }
            local.push(c);
        }
        local.push(FRAMECHAR);
        local.push(0);
        self.write_buffer(&local);
    }

    /// Connect: figures out who is player 0 and 1.
    fn connect(&mut self) {
        println!("{}", STR_ATTEMPT);

        // build a (hopefully) unique id string
        let idnum: u32 = if self.check_parm("-player1") != 0 {
            0
        } else if self.check_parm("-player2") != 0 {
            999999
        } else {
            let t = SystemTime::now().duration_since(UNIX_EPOCH).unwrap_or_default();
            let mut h = t.as_millis() as u64;
            h = h.wrapping_mul(6364136223846793005).wrapping_add(std::process::id() as u64);
            (h % 1_000_000) as u32
        };
        let idstr = format!("{:06}", idnum);
        let mut remoteidstr = String::new();

        // the packet is:  ID000000_0
        // the first field is the idnum, the second is the acknowledge stage
        // ack stage starts out 0, is bumped to 1 after the other computer's id
        // is known, and is bumped to 2 after the other computer has raised to 1
        let mut last: Option<Instant> = None;
        let mut localstage = 0;
        loop {
            if esc_pressed() {
                self.error(Some(&format!("\n\n{}", STR_NETABORT)));
            }

            if self.read_packet() {
                let p = self.packet[..self.packetlen].to_vec();
                println!("read : {}", String::from_utf8_lossy(&p));
                if p.len() == 10 && p.starts_with(b"ID") {
                    if &p[2..8] == idstr.as_bytes() {
                        self.error(Some(&format!("\n\n{}", STR_DUPLICATE)));
                    }
                    remoteidstr = String::from_utf8_lossy(&p[2..8]).into_owned();
                    let remotestage = p[9] as i32 - b'0' as i32;
                    localstage = remotestage + 1;
                    last = None;
                }
                continue;
            }

            if last.map_or(true, |t| t.elapsed() >= Duration::from_secs(1)) {
                last = Some(Instant::now());
                let s = format!("ID{}_{}", idstr, localstage);
                self.write_packet(s.as_bytes());
                println!("wrote: {}", s);
            }
            if localstage >= 2 {
                break;
            }
            delay(1);
        }

        // decide who is who
        self.consoleplayer = if remoteidstr.as_str() > idstr.as_str() { 0 } else { 1 };

        // flush out any extras
        while self.read_packet() {}
    }

    /// ModemCommand
    fn modem_command(&mut self, s: &str) {
        print!("{}", STR_MODEMCMD);
        for c in s.bytes() {
            self.write_buffer(&[c]);
            print!("{}", c as char);
            flush();
            delay(100);
        }
        self.write_buffer(b"\r");
        println!();
    }

    /// ModemResponse: waits for OK, RING, CONNECT, etc.
    fn modem_response(&mut self, resp: &str) {
        loop {
            print!("{}", STR_MODEMRESP);
            flush();
            let mut response = Vec::new();
            loop {
                if esc_pressed() {
                    self.error(Some(&format!("\n{}", STR_RESPABORT)));
                }
                let c = self.read_byte();
                if c == -1 {
                    delay(1);
                    continue;
                }
                if c == b'\n' as i32 || response.len() == 79 {
                    println!("{}", String::from_utf8_lossy(&response));
                    break;
                }
                if c >= b' ' as i32 {
                    response.push(c as u8);
                }
            }
            if response.starts_with(resp.as_bytes()) {
                break;
            }
        }
    }

    /// ReadModemCfg
    fn read_modem_cfg(&mut self) {
        let text = match std::fs::read("modem.cfg") {
            Ok(t) => t,
            Err(_) => self.error(Some(STR_CANTREAD)),
        };
        let mut lines = text.split(|&c| c == b'\r' || c == b'\n');
        // ReadLine stops at the first \r or \n, so a CRLF leaves an empty line
        // between entries; skip those.
        let mut next = || loop {
            match lines.next() {
                Some(l) if l.is_empty() => continue,
                Some(l) => return String::from_utf8_lossy(l).into_owned(),
                None => return String::new(),
            }
        };
        self.startup = next();
        self.shutdown = next();
        let baudrate = next();
        let baud: u32 = baudrate.trim().parse().unwrap_or(0);
        if baud != 0 {
            self.baudbits = (115200 / baud).max(1);
        }
        self.usemodem = true;
    }

    /// Dial
    fn dial(&mut self) {
        let s = self.startup.clone();
        self.modem_command(&s);
        self.modem_response("OK");
        println!("\n{}\n", STR_DIALING);
        let p = self.check_parm("-dial");
        let number = self.args.get(p + 1).cloned().unwrap_or_default();
        self.modem_command(&format!("ATDT{}", number));
        self.modem_response(STR_CONNECT);
        self.consoleplayer = 1;
    }

    /// Answer
    fn answer(&mut self) {
        let s = self.startup.clone();
        self.modem_command(&s);
        self.modem_response("OK");
        println!("\n{}\n", STR_WAITRING);
        self.modem_response(STR_RING);
        self.modem_command("ATA");
        self.modem_response(STR_CONNECT);
        self.consoleplayer = 0;
    }

    // ------------------------------------------------------------------
    // doomnet.c
    // ------------------------------------------------------------------

    fn parm_value(&self, parm: &str) -> Option<String> {
        let p = self.check_parm(parm);
        if p != 0 {
            self.args.get(p + 1).cloned()
        } else {
            None
        }
    }

    /// LaunchDOOM: start rdoom and serve its network packets (NetISR) until
    /// it exits.
    fn launch_doom(&mut self) {
        let gameport: u16 = self.parm_value("-gameport").and_then(|v| v.parse().ok()).unwrap_or(DEFAULT_GAMEPORT);
        let relayport: u16 = self.parm_value("-relayport").and_then(|v| v.parse().ok()).unwrap_or(DEFAULT_RELAYPORT);

        let relay = match UdpSocket::bind(("127.0.0.1", relayport)) {
            Ok(s) => s,
            Err(e) => self.error(Some(&format!("Couldn't open relay port {}: {}", relayport, e))),
        };
        let _ = relay.set_nonblocking(true);
        let game = SocketAddr::V4(SocketAddrV4::new(Ipv4Addr::LOCALHOST, gameport));
        println!("Communicating with rdoom through UDP port {}", relayport);

        // build the argument list for DOOM, adding -net
        let mut newargs: Vec<String> = Vec::new();
        let mut k = 1;
        while k < self.args.len() {
            let a = self.args[k].to_ascii_lowercase();
            if matches!(a.as_str(), "-port" | "-irq" | "-gameport" | "-relayport") {
                k += 2;
                continue;
            }
            newargs.push(self.args[k].clone());
            k += 1;
        }
        newargs.push("-port".into());
        newargs.push(gameport.to_string());
        newargs.push("-net".into());
        newargs.push((self.consoleplayer + 1).to_string());
        newargs.push(format!("127.0.0.1:{}", relayport));

        let exe = doom_exe();
        println!("{} {}", exe.display(), newargs.join(" "));
        let mut child = match Command::new(&exe).args(&newargs).spawn() {
            Ok(c) => c,
            Err(e) => self.error(Some(&format!("Couldn't run {}: {}", exe.display(), e))),
        };

        let mut buf = [0u8; 2048];
        loop {
            let mut idle = true;
            // CMD_SEND
            while let Ok((len, from)) = relay.recv_from(&mut buf) {
                if from.ip().is_loopback() {
                    let pkt = buf[..len].to_vec();
                    self.write_packet(&pkt);
                    idle = false;
                }
            }
            // CMD_GET
            while self.read_packet() {
                let _ = relay.send_to(&self.packet[..self.packetlen], game);
                idle = false;
            }
            if matches!(child.try_wait(), Ok(Some(_)) | Err(_)) {
                break;
            }
            if idle {
                delay(1);
            }
        }
        println!("{}", STR_RETURNED);
    }
}

/// rdoom.exe next to this program, else from the current directory / PATH.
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
    println!("\n---------------------------------\n{}\n---------------------------------", STR_DOOMSERIAL);

    let args = find_response_file(std::env::args().collect());

    let mut ser = Ser {
        args,
        port: Handle(core::ptr::null_mut()),
        comport: 1,
        // default to 14400 if not specified on cmd line or in modem.cfg
        baudbits: 0x08,
        inque: VecDeque::with_capacity(QUESIZE),
        outque: Arc::new(Mutex::new(VecDeque::with_capacity(QUESIZE))),
        running: Arc::new(AtomicBool::new(true)),
        usemodem: false,
        startup: String::new(),
        shutdown: String::new(),
        packet: [0; MAXPACKET + 1],
        packetlen: 0,
        inescape: false,
        newpacket: false,
        consoleplayer: 0,
    };

    // establish communications
    if ser.check_parm("-dial") != 0 || ser.check_parm("-answer") != 0 {
        ser.read_modem_cfg(); // may set baudbits
    }

    // allow command-line override of modem.cfg baud rate
    for (flag, bits) in [("-9600", 0x0c), ("-14400", 0x08), ("-19200", 0x06), ("-38400", 0x03), ("-57600", 0x02), ("-115200", 0x01)] {
        if ser.check_parm(flag) != 0 {
            ser.baudbits = bits;
            break;
        }
    }
    if ser.check_parm("-8250") != 0 {
        println!("-8250 has no meaning on this platform, ignored.");
    }

    ser.init_port();

    if ser.check_parm("-dial") != 0 {
        ser.dial();
    } else if ser.check_parm("-answer") != 0 {
        ser.answer();
    }

    ser.connect();

    // launch DOOM
    ser.launch_doom();
    ser.error(None);
}
