//! z_zone.c: zone memory allocation, a faithful port of the original
//! single-heap allocator with purge tags and owner back-pointers.

use crate::*;
use core::ffi::c_void;
use core::mem::size_of;
use core::ptr::null_mut;

const ZONEID: i32 = 0x1d4a11;
const MINFRAGMENT: i32 = 64;

#[repr(C)]
pub struct memblock_t {
    pub size: i32,
    pub user: *mut *mut c_void,
    pub tag: i32,
    pub id: i32,
    pub next: *mut memblock_t,
    pub prev: *mut memblock_t,
}

#[repr(C)]
pub struct memzone_t {
    pub size: i32,
    pub blocklist: memblock_t,
    pub rover: *mut memblock_t,
}

pub static mut mainzone: *mut memzone_t = null_mut();

const HDR: usize = size_of::<memblock_t>();

#[inline]
unsafe fn block_of(ptr: *mut c_void) -> *mut memblock_t {
    (ptr as *mut u8).sub(HDR) as *mut memblock_t
}

pub unsafe fn Z_ClearZone(zone: *mut memzone_t) {
    let block = (zone as *mut u8).add(size_of::<memzone_t>()) as *mut memblock_t;
    (*zone).blocklist.next = block;
    (*zone).blocklist.prev = block;
    (*zone).blocklist.user = zone as *mut *mut c_void;
    (*zone).blocklist.tag = PU_STATIC;
    (*zone).rover = block;
    (*block).prev = &raw mut (*zone).blocklist;
    (*block).next = &raw mut (*zone).blocklist;
    (*block).user = null_mut();
    (*block).size = (*zone).size - size_of::<memzone_t>() as i32;
}

pub unsafe fn Z_Init() {
    let mut size = 0;
    mainzone = I_ZoneBase(&mut size) as *mut memzone_t;
    (*mainzone).size = size;
    Z_ClearZone(mainzone);
}

pub unsafe fn Z_Free(ptr: *mut c_void) {
    let mut block = block_of(ptr);
    if (*block).id != ZONEID {
        I_Error!("Z_Free: freed a pointer without ZONEID");
    }
    if (*block).user as usize > 0x100 {
        // smaller values are not pointers; clear the user's mark
        *(*block).user = null_mut();
    }
    (*block).user = null_mut();
    (*block).tag = 0;
    (*block).id = 0;

    let other = (*block).prev;
    if (*other).user.is_null() {
        // merge with previous free block
        (*other).size += (*block).size;
        (*other).next = (*block).next;
        (*(*other).next).prev = other;
        if block == (*mainzone).rover {
            (*mainzone).rover = other;
        }
        block = other;
    }
    let other = (*block).next;
    if (*other).user.is_null() {
        // merge the next free block onto the end
        (*block).size += (*other).size;
        (*block).next = (*other).next;
        (*(*block).next).prev = block;
        if other == (*mainzone).rover {
            (*mainzone).rover = block;
        }
    }
}

/// `user` may be NULL if the tag is < PU_PURGELEVEL.
pub unsafe fn Z_Malloc(size: i32, tag: i32, user: *mut c_void) -> *mut c_void {
    // 8-byte granularity (C used 4): blocks hold 64-bit pointers here.
    let mut size = (size + 7) & !7;
    size += HDR as i32;

    // if there is a free block behind the rover, back up over them
    let mut base = (*mainzone).rover;
    if (*(*base).prev).user.is_null() {
        base = (*base).prev;
    }
    let mut rover = base;
    let start = (*base).prev;

    loop {
        if rover == start {
            I_Error!("Z_Malloc: failed on allocation of {} bytes", size);
        }
        if !(*rover).user.is_null() {
            if (*rover).tag < PU_PURGELEVEL {
                // hit a block that can't be purged, so move base past it
                rover = (*rover).next;
                base = rover;
            } else {
                // free the rover block (adding the size to base)
                base = (*base).prev;
                Z_Free((rover as *mut u8).add(HDR) as *mut c_void);
                base = (*base).next;
                rover = (*base).next;
            }
        } else {
            rover = (*rover).next;
        }
        if !(!(*base).user.is_null() || (*base).size < size) {
            break;
        }
    }

    // found a block big enough
    let extra = (*base).size - size;
    if extra > MINFRAGMENT {
        let newblock = (base as *mut u8).add(size as usize) as *mut memblock_t;
        (*newblock).size = extra;
        (*newblock).user = null_mut();
        (*newblock).tag = 0;
        (*newblock).id = 0;
        (*newblock).prev = base;
        (*newblock).next = (*base).next;
        (*(*newblock).next).prev = newblock;
        (*base).next = newblock;
        (*base).size = size;
    }

    if !user.is_null() {
        (*base).user = user as *mut *mut c_void;
        *(user as *mut *mut c_void) = (base as *mut u8).add(HDR) as *mut c_void;
    } else {
        if tag >= PU_PURGELEVEL {
            I_Error!("Z_Malloc: an owner is required for purgable blocks");
        }
        // mark as in use, but unowned
        (*base).user = 2 as *mut *mut c_void;
    }
    (*base).tag = tag;
    (*mainzone).rover = (*base).next;
    (*base).id = ZONEID;
    (base as *mut u8).add(HDR) as *mut c_void
}

/// Typed convenience wrapper around `Z_Malloc`.
#[inline]
pub unsafe fn Z_New<T>(count: usize, tag: i32, user: *mut c_void) -> *mut T {
    Z_Malloc((count * size_of::<T>()) as i32, tag, user) as *mut T
}

pub unsafe fn Z_FreeTags(lowtag: i32, hightag: i32) {
    let mut block = (*mainzone).blocklist.next;
    while block != &raw mut (*mainzone).blocklist {
        let next = (*block).next;
        if !(*block).user.is_null() && (*block).tag >= lowtag && (*block).tag <= hightag {
            Z_Free((block as *mut u8).add(HDR) as *mut c_void);
        }
        block = next;
    }
}

pub unsafe fn Z_DumpHeap(lowtag: i32, hightag: i32) {
    println!("zone size: {}  location: {:p}", (*mainzone).size, mainzone);
    println!("tag range: {} to {}", lowtag, hightag);
    let mut block = (*mainzone).blocklist.next;
    loop {
        if (*block).tag >= lowtag && (*block).tag <= hightag {
            println!(
                "block:{:p}    size:{:7}    user:{:p}    tag:{:3}",
                block,
                (*block).size,
                (*block).user,
                (*block).tag
            );
        }
        if (*block).next == &raw mut (*mainzone).blocklist {
            break;
        }
        if (block as *mut u8).add((*block).size as usize) != (*block).next as *mut u8 {
            println!("ERROR: block size does not touch the next block");
        }
        if (*(*block).next).prev != block {
            println!("ERROR: next block doesn't have proper back link");
        }
        if (*block).user.is_null() && (*(*block).next).user.is_null() {
            println!("ERROR: two consecutive free blocks");
        }
        block = (*block).next;
    }
}

pub unsafe fn Z_CheckHeap() {
    let mut block = (*mainzone).blocklist.next;
    loop {
        if (*block).next == &raw mut (*mainzone).blocklist {
            break;
        }
        if (block as *mut u8).add((*block).size as usize) != (*block).next as *mut u8 {
            I_Error!("Z_CheckHeap: block size does not touch the next block\n");
        }
        if (*(*block).next).prev != block {
            I_Error!("Z_CheckHeap: next block doesn't have proper back link\n");
        }
        if (*block).user.is_null() && (*(*block).next).user.is_null() {
            I_Error!("Z_CheckHeap: two consecutive free blocks\n");
        }
        block = (*block).next;
    }
}

pub unsafe fn Z_ChangeTag2(ptr: *mut c_void, tag: i32) {
    let block = block_of(ptr);
    if (*block).id != ZONEID {
        I_Error!("Z_ChangeTag: freed a pointer without ZONEID");
    }
    if tag >= PU_PURGELEVEL && ((*block).user as usize) < 0x100 {
        I_Error!("Z_ChangeTag: an owner is required for purgable blocks");
    }
    (*block).tag = tag;
}

/// The C `Z_ChangeTag` macro (checks ZONEID before changing).
#[inline]
pub unsafe fn Z_ChangeTag<T>(ptr: *mut T, tag: i32) {
    let p = ptr as *mut c_void;
    if (*block_of(p)).id != 0x1d4a11 {
        I_Error!("Z_CT at z_zone");
    }
    Z_ChangeTag2(p, tag);
}

pub unsafe fn Z_FreeMemory() -> i32 {
    let mut free = 0;
    let mut block = (*mainzone).blocklist.next;
    while block != &raw mut (*mainzone).blocklist {
        if (*block).user.is_null() || (*block).tag >= PU_PURGELEVEL {
            free += (*block).size;
        }
        block = (*block).next;
    }
    free
}

/// Tag of the zone block holding `ptr` (used by W_Profile).
pub unsafe fn Z_BlockTag(ptr: *mut c_void) -> i32 {
    (*block_of(ptr)).tag
}
