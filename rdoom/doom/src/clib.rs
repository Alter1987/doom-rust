//! Tiny subset of the C standard library that the original sources lean on.
//! Strings stay NUL-terminated byte strings so the game code can be
//! translated one-to-one.

use core::ptr;

/// A NUL-terminated string literal as `*const u8`.
#[macro_export]
macro_rules! c {
    ($s:expr) => {
        concat!($s, "\0").as_ptr()
    };
}

/// `sprintf(buf, ...)` using Rust formatting; writes a NUL-terminated string.
#[macro_export]
macro_rules! sprintf {
    ($buf:expr, $($arg:tt)*) => {
        $crate::clib::write_cstr($buf as *mut u8, &format!($($arg)*))
    };
}

/// `I_Error(...)`: print an error, shut down and exit.
#[macro_export]
macro_rules! I_Error {
    ($($arg:tt)*) => {
        $crate::i_system::I_Error_str(&format!($($arg)*))
    };
}

pub unsafe fn write_cstr(buf: *mut u8, s: &str) {
    ptr::copy_nonoverlapping(s.as_ptr(), buf, s.len());
    *buf.add(s.len()) = 0;
}

pub unsafe fn strlen(s: *const u8) -> usize {
    let mut n = 0;
    while *s.add(n) != 0 {
        n += 1;
    }
    n
}

/// View a C string as `&str` (lossy for non-UTF-8 bytes).
pub unsafe fn cstr<'a>(s: *const u8) -> std::borrow::Cow<'a, str> {
    if s.is_null() {
        return "(null)".into();
    }
    String::from_utf8_lossy(core::slice::from_raw_parts(s, strlen(s)))
}

/// View a fixed-size, possibly unterminated name (e.g. lump names) as text.
pub unsafe fn cstrn<'a>(s: *const u8, n: usize) -> std::borrow::Cow<'a, str> {
    let mut l = 0;
    while l < n && *s.add(l) != 0 {
        l += 1;
    }
    String::from_utf8_lossy(core::slice::from_raw_parts(s, l))
}

pub unsafe fn strcpy(d: *mut u8, s: *const u8) -> *mut u8 {
    let n = strlen(s);
    ptr::copy(s, d, n + 1);
    d
}

pub unsafe fn strncpy(d: *mut u8, s: *const u8, n: usize) -> *mut u8 {
    let mut i = 0;
    while i < n && *s.add(i) != 0 {
        *d.add(i) = *s.add(i);
        i += 1;
    }
    while i < n {
        *d.add(i) = 0;
        i += 1;
    }
    d
}

pub unsafe fn strcat(d: *mut u8, s: *const u8) -> *mut u8 {
    strcpy(d.add(strlen(d)), s);
    d
}

pub unsafe fn strcmp(a: *const u8, b: *const u8) -> i32 {
    strncmp(a, b, usize::MAX)
}

pub unsafe fn strncmp(a: *const u8, b: *const u8, n: usize) -> i32 {
    let mut i = 0;
    while i < n {
        let (x, y) = (*a.add(i), *b.add(i));
        if x != y {
            return x as i32 - y as i32;
        }
        if x == 0 {
            return 0;
        }
        i += 1;
    }
    0
}

pub fn toupper(c: i32) -> i32 {
    if (b'a' as i32..=b'z' as i32).contains(&c) {
        c - 32
    } else {
        c
    }
}

pub fn tolower(c: i32) -> i32 {
    if (b'A' as i32..=b'Z' as i32).contains(&c) {
        c + 32
    } else {
        c
    }
}

pub unsafe fn strncasecmp(a: *const u8, b: *const u8, n: usize) -> i32 {
    let mut i = 0;
    while i < n {
        let x = tolower(*a.add(i) as i32);
        let y = tolower(*b.add(i) as i32);
        if x != y {
            return x - y;
        }
        if x == 0 {
            return 0;
        }
        i += 1;
    }
    0
}

pub unsafe fn strcasecmp(a: *const u8, b: *const u8) -> i32 {
    strncasecmp(a, b, usize::MAX)
}

pub unsafe fn strupr(mut s: *mut u8) {
    while *s != 0 {
        *s = toupper(*s as i32) as u8;
        s = s.add(1);
    }
}

pub unsafe fn atoi(s: *const u8) -> i32 {
    let mut p = s;
    while *p == b' ' || *p == b'\t' {
        p = p.add(1);
    }
    let mut neg = false;
    if *p == b'-' || *p == b'+' {
        neg = *p == b'-';
        p = p.add(1);
    }
    let mut v: i32 = 0;
    while (*p).is_ascii_digit() {
        v = v.wrapping_mul(10).wrapping_add((*p - b'0') as i32);
        p = p.add(1);
    }
    if neg {
        -v
    } else {
        v
    }
}

#[inline]
pub unsafe fn memset<T>(d: *mut T, v: u8, bytes: usize) {
    ptr::write_bytes(d as *mut u8, v, bytes);
}

#[inline]
pub unsafe fn memcpy<T, U>(d: *mut T, s: *const U, bytes: usize) {
    ptr::copy_nonoverlapping(s as *const u8, d as *mut u8, bytes);
}

#[inline]
pub unsafe fn memmove<T, U>(d: *mut T, s: *const U, bytes: usize) {
    ptr::copy(s as *const u8, d as *mut u8, bytes);
}

/// Leak a Rust string as a C string (used for the handful of strings the
/// C code builds once at startup and keeps forever).
/// NUL-terminated copy of `s` allocated with `malloc` (so `free` works on it).
pub fn leak_cstr(s: &str) -> *mut u8 {
    unsafe {
        let p = malloc(s.len() + 1); // zeroed, so already terminated
        ptr::copy_nonoverlapping(s.as_ptr(), p, s.len());
        p
    }
}

/// `malloc`: zeroed, 16-byte aligned heap allocation that is never freed
/// unless passed to `free`.
pub unsafe fn malloc(size: usize) -> *mut u8 {
    let layout = std::alloc::Layout::from_size_align(size.max(1) + 16, 16).unwrap();
    let p = std::alloc::alloc_zeroed(layout);
    *(p as *mut usize) = size.max(1) + 16;
    p.add(16)
}

pub unsafe fn free(p: *mut u8) {
    if p.is_null() {
        return;
    }
    let base = p.sub(16);
    let size = *(base as *const usize);
    std::alloc::dealloc(base, std::alloc::Layout::from_size_align(size, 16).unwrap());
}

pub unsafe fn realloc(p: *mut u8, size: usize) -> *mut u8 {
    let n = malloc(size);
    if !p.is_null() {
        let old = *(p.sub(16) as *const usize) - 16;
        ptr::copy_nonoverlapping(p, n, old.min(size));
        free(p);
    }
    n
}

#[inline]
pub fn abs(x: i32) -> i32 {
    x.wrapping_abs()
}
