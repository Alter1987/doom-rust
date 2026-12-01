//! p_telept.c: teleportation.

use crate::*;
use core::ffi::c_void;

pub unsafe fn EV_Teleport(line: *mut line_t, side: i32, thing: *mut mobj_t) -> i32 {
    // don't teleport missiles
    if (*thing).flags & MF_MISSILE != 0 {
        return 0;
    }

    // Don't teleport if hit back of line, so you can get out of teleporter.
    if side == 1 {
        return 0;
    }

    let tag = (*line).tag;
    let cap = &raw mut thinkercap;
    for i in 0..numsectors {
        if (*sectors.add(i as usize)).tag == tag {
            let mut thinker = thinkercap.next;
            while thinker != cap {
                let next = (*thinker).next;
                'cont: {
                    // not a mobj
                    if !is_mobj_thinker(thinker) {
                        break 'cont;
                    }
                    let m = thinker as *mut mobj_t;

                    // not a teleportman
                    if (*m).type_ != MT_TELEPORTMAN {
                        break 'cont;
                    }

                    let sector = (*(*m).subsector).sector;
                    // wrong sector
                    if sector.offset_from(sectors) as i32 != i {
                        break 'cont;
                    }

                    let oldx = (*thing).x;
                    let oldy = (*thing).y;
                    let oldz = (*thing).z;

                    if !P_TeleportMove(thing, (*m).x, (*m).y) {
                        return 0;
                    }

                    R_InterpForget(thing);
                    (*thing).z = (*thing).floorz; //fixme: not needed?
                    if !(*thing).player.is_null() {
                        (*(*thing).player).viewz = (*thing).z + (*(*thing).player).viewheight;
                    }

                    // spawn teleport fog at source and destination
                    let fog = P_SpawnMobj(oldx, oldy, oldz, MT_TFOG);
                    S_StartSound(fog as *mut c_void, sfx_telept);
                    let an = ((*m).angle >> ANGLETOFINESHIFT) as usize;
                    let fog = P_SpawnMobj(
                        (*m).x + 20 * finecosine[an],
                        (*m).y + 20 * finesine[an],
                        (*thing).z,
                        MT_TFOG,
                    );

                    // emit sound, where?
                    S_StartSound(fog as *mut c_void, sfx_telept);

                    // don't move for a bit
                    if !(*thing).player.is_null() {
                        (*thing).reactiontime = 18;
                    }

                    (*thing).angle = (*m).angle;
                    (*thing).momx = 0;
                    (*thing).momy = 0;
                    (*thing).momz = 0;
                    return 1;
                }
                thinker = next;
            }
        }
    }
    0
}
