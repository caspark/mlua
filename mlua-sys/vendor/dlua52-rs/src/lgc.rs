use crate::ffi::c::strchr;
use crate::ffi::lua_core::{
    luaD_call, luaD_pcall, luaD_shrinkstack, luaD_throw, luaE_freeCI, luaE_freethread, luaE_setdebt,
    luaF_freeproto, luaF_freeupval, luaH_free, luaM_realloc_, luaM_toobig, luaS_resize, luaT_gettm,
    luaT_gettmbyobj, lua_linkgcobject, lua_unlinkgcobject,
};
pub use crate::ldo::{
    global_State, l_mem, lu_byte, lu_int32, lu_mem, lua_Alloc, lua_CFunction, lua_Debug, lua_Hook,
    lua_Number, lua_State, lua_TValue, lua_longjmp, ptrdiff_t, size_t, stringtable, CClosure, CallInfo,
    CallInfoC, CallInfoLua, CallInfoUnion, Closure, GCObject, GCheader, Instruction, LClosure, L_Umaxalign,
    LocVar, Mbuffer, Node, Pfunc, Proto, StkId, TKey, TKeyNodeKey, TString, TStringHeader, TValue, Table,
    Udata, UdataHeader, UpVal, UpValOpen, UpValUnion, Upvaldesc, Value, TMS,
};
pub const TM_N: TMS = 17;
pub const TM_CALL: TMS = 16;
pub const TM_CONCAT: TMS = 15;
pub const TM_LE: TMS = 14;
pub const TM_LT: TMS = 13;
pub const TM_UNM: TMS = 12;
pub const TM_POW: TMS = 11;
pub const TM_MOD: TMS = 10;
pub const TM_DIV: TMS = 9;
pub const TM_MUL: TMS = 8;
pub const TM_SUB: TMS = 7;
pub const TM_ADD: TMS = 6;
pub const TM_EQ: TMS = 5;
pub const TM_LEN: TMS = 4;
pub const TM_MODE: TMS = 3;
pub const TM_GC: TMS = 2;
pub const TM_NEWINDEX: TMS = 1;
pub const TM_INDEX: TMS = 0;
unsafe extern "C" fn removeentry(mut n: *mut Node) {
    unsafe {
        debug_assert!((*n).i_val.tt_ == 0 as ::core::ffi::c_int);
        if (*n).i_key.tvk.tt_ & (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int != 0 && {
            debug_assert!((*n).i_key.tvk.tt_ & (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int != 0);
            (*(*n).i_key.tvk.value_.gc).gch.marked as ::core::ffi::c_int
                & ((1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int
                    | (1 as ::core::ffi::c_int) << 1 as ::core::ffi::c_int)
                != 0
        } {
            (*n).i_key.tvk.tt_ = 9 as ::core::ffi::c_int + 2 as ::core::ffi::c_int;
        }
    }
}
unsafe extern "C" fn iscleared(mut g: *mut global_State, mut o: *const TValue) -> ::core::ffi::c_int {
    unsafe {
        if (*o).tt_ & (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int == 0 {
            return 0 as ::core::ffi::c_int;
        } else if (*o).tt_ & 0xf as ::core::ffi::c_int == 4 as ::core::ffi::c_int {
            debug_assert!((*o).tt_ & 0xf as ::core::ffi::c_int == 4 as ::core::ffi::c_int);
            if !(&raw mut (*(*o).value_.gc).ts).is_null() && {
                debug_assert!((*o).tt_ & 0xf as ::core::ffi::c_int == 4 as ::core::ffi::c_int);
                (*(&raw mut (*(*o).value_.gc).ts as *mut GCObject)).gch.marked as ::core::ffi::c_int
                    & ((1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int
                        | (1 as ::core::ffi::c_int) << 1 as ::core::ffi::c_int)
                    != 0
            } {
                debug_assert!((*o).tt_ & 0xf as ::core::ffi::c_int == 4 as ::core::ffi::c_int);
                reallymarkobject(g, &raw mut (*(*o).value_.gc).ts as *mut GCObject);
            }
            return 0 as ::core::ffi::c_int;
        } else {
            debug_assert!((*o).tt_ & (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int != 0);
            return (*(*o).value_.gc).gch.marked as ::core::ffi::c_int
                & ((1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int
                    | (1 as ::core::ffi::c_int) << 1 as ::core::ffi::c_int);
        };
    }
}
#[no_mangle]
pub unsafe extern "C" fn luaC_barrier_(mut L: *mut lua_State, mut o: *mut GCObject, mut v: *mut GCObject) {
    unsafe {
        let mut g: *mut global_State = (*L).l_G;
        debug_assert!(
            (*o).gch.marked as ::core::ffi::c_int & (1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int != 0
                && (*v).gch.marked as ::core::ffi::c_int
                    & ((1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int
                        | (1 as ::core::ffi::c_int) << 1 as ::core::ffi::c_int)
                    != 0
                && ((*v).gch.marked as ::core::ffi::c_int
                    ^ ((1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int
                        | (1 as ::core::ffi::c_int) << 1 as ::core::ffi::c_int))
                    & ((*g).currentwhite as ::core::ffi::c_int
                        ^ ((1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int
                            | (1 as ::core::ffi::c_int) << 1 as ::core::ffi::c_int))
                    != 0
                && ((*o).gch.marked as ::core::ffi::c_int
                    ^ ((1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int
                        | (1 as ::core::ffi::c_int) << 1 as ::core::ffi::c_int))
                    & ((*g).currentwhite as ::core::ffi::c_int
                        ^ ((1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int
                            | (1 as ::core::ffi::c_int) << 1 as ::core::ffi::c_int))
                    != 0
        );
        debug_assert!(
            (*g).gckind as ::core::ffi::c_int == 2 as ::core::ffi::c_int
                || (*g).gcstate as ::core::ffi::c_int != 5 as ::core::ffi::c_int
        );
        debug_assert!((*o).gch.tt as ::core::ffi::c_int != 5 as ::core::ffi::c_int);
        if (*g).gckind as ::core::ffi::c_int == 2 as ::core::ffi::c_int
            || (*g).gcstate as ::core::ffi::c_int <= 1 as ::core::ffi::c_int
        {
            reallymarkobject(g, v);
        } else {
            debug_assert!(
                2 as ::core::ffi::c_int <= (*g).gcstate as ::core::ffi::c_int
                    && (*g).gcstate as ::core::ffi::c_int <= 4 as ::core::ffi::c_int
            );
            (*o).gch.marked = ((*o).gch.marked as ::core::ffi::c_int
                & !((1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int
                    | (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int
                    | ((1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int
                        | (1 as ::core::ffi::c_int) << 1 as ::core::ffi::c_int))
                | ((*g).currentwhite as ::core::ffi::c_int
                    & ((1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int
                        | (1 as ::core::ffi::c_int) << 1 as ::core::ffi::c_int)) as lu_byte
                    as ::core::ffi::c_int) as lu_byte;
        };
    }
}
#[no_mangle]
pub unsafe extern "C" fn luaC_barrierback_(mut L: *mut lua_State, mut o: *mut GCObject) {
    unsafe {
        let mut g: *mut global_State = (*L).l_G;
        debug_assert!(
            (*o).gch.marked as ::core::ffi::c_int & (1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int != 0
                && ((*o).gch.marked as ::core::ffi::c_int
                    ^ ((1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int
                        | (1 as ::core::ffi::c_int) << 1 as ::core::ffi::c_int))
                    & ((*g).currentwhite as ::core::ffi::c_int
                        ^ ((1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int
                            | (1 as ::core::ffi::c_int) << 1 as ::core::ffi::c_int))
                    != 0
                && (*o).gch.tt as ::core::ffi::c_int == 5 as ::core::ffi::c_int
        );
        (*o).gch.marked = ((*o).gch.marked as ::core::ffi::c_int
            & !((1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int) as lu_byte as ::core::ffi::c_int)
            as lu_byte;
        debug_assert!((*o).gch.tt as ::core::ffi::c_int == 5 as ::core::ffi::c_int);
        let ref mut c2rust_fresh7 = (*&raw mut (*o).h).gclist;
        *c2rust_fresh7 = (*g).grayagain;
        (*g).grayagain = o;
    }
}
#[no_mangle]
pub unsafe extern "C" fn luaC_barrierproto_(mut L: *mut lua_State, mut p: *mut Proto, mut c: *mut Closure) {
    unsafe {
        let mut g: *mut global_State = (*L).l_G;
        debug_assert!(
            (*(p as *mut GCObject)).gch.marked as ::core::ffi::c_int
                & (1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int
                != 0
        );
        if (*p).cache.is_null() {
            if (*(c as *mut GCObject)).gch.marked as ::core::ffi::c_int
                & ((1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int
                    | (1 as ::core::ffi::c_int) << 1 as ::core::ffi::c_int)
                != 0
                && (*(p as *mut GCObject)).gch.marked as ::core::ffi::c_int
                    & (1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int
                    != 0
            {
                luaC_barrier_(L, p as *mut GCObject, c as *mut GCObject);
            }
        } else {
            let ref mut c2rust_fresh8 = (*(p as *mut GCObject)).gch.marked;
            *c2rust_fresh8 = (*c2rust_fresh8 as ::core::ffi::c_int
                & !((1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int) as lu_byte as ::core::ffi::c_int)
                as lu_byte;
            (*p).gclist = (*g).grayagain;
            (*g).grayagain = p as *mut GCObject;
        };
    }
}
#[no_mangle]
pub unsafe extern "C" fn luaC_checkupvalcolor(mut g: *mut global_State, mut uv: *mut UpVal) {
    unsafe {
        let mut o: *mut GCObject = uv as *mut GCObject;
        debug_assert!(
            (*o).gch.marked as ::core::ffi::c_int & (1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int == 0
        );
        if (*o).gch.marked as ::core::ffi::c_int
            & ((1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int
                | (1 as ::core::ffi::c_int) << 1 as ::core::ffi::c_int
                | (1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int)
            == 0
        {
            if (*g).gckind as ::core::ffi::c_int == 2 as ::core::ffi::c_int
                || (*g).gcstate as ::core::ffi::c_int <= 1 as ::core::ffi::c_int
            {
                (*o).gch.marked = ((*o).gch.marked as ::core::ffi::c_int
                    & !((1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int) as lu_byte
                        as ::core::ffi::c_int) as lu_byte;
                (*o).gch.marked = ((*o).gch.marked as ::core::ffi::c_int
                    | (1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int)
                    as lu_byte;
                if !((*(*uv).v).tt_ & (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int == 0 || {
                    debug_assert!((*(*uv).v).tt_ & (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int != 0);
                    (*(*uv).v).tt_ & 0x3f as ::core::ffi::c_int
                        == (*(*(*uv).v).value_.gc).gch.tt as ::core::ffi::c_int
                }) {
                    debug_assert!(0 as ::core::ffi::c_int != 0);
                }
                if (*(*uv).v).tt_ & (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int != 0 && {
                    debug_assert!((*(*uv).v).tt_ & (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int != 0);
                    (*(*(*uv).v).value_.gc).gch.marked as ::core::ffi::c_int
                        & ((1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int
                            | (1 as ::core::ffi::c_int) << 1 as ::core::ffi::c_int)
                        != 0
                } {
                    debug_assert!((*(*uv).v).tt_ & (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int != 0);
                    reallymarkobject(g, (*(*uv).v).value_.gc);
                }
            } else {
                debug_assert!(
                    2 as ::core::ffi::c_int <= (*g).gcstate as ::core::ffi::c_int
                        && (*g).gcstate as ::core::ffi::c_int <= 4 as ::core::ffi::c_int
                );
                (*o).gch.marked = ((*o).gch.marked as ::core::ffi::c_int
                    & !((1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int
                        | (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int
                        | ((1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int
                            | (1 as ::core::ffi::c_int) << 1 as ::core::ffi::c_int))
                    | ((*g).currentwhite as ::core::ffi::c_int
                        & ((1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int
                            | (1 as ::core::ffi::c_int) << 1 as ::core::ffi::c_int))
                        as lu_byte as ::core::ffi::c_int) as lu_byte;
            }
        }
    }
}
#[no_mangle]
pub unsafe extern "C" fn luaC_newobj(
    mut L: *mut lua_State,
    mut tt: ::core::ffi::c_int,
    mut sz: size_t,
    mut list: *mut *mut GCObject,
    mut offset: ::core::ffi::c_int,
) -> *mut GCObject {
    unsafe {
        let mut g: *mut global_State = (*L).l_G;
        let mut raw: *mut ::core::ffi::c_char = luaM_realloc_(
            L,
            ::core::ptr::null_mut::<::core::ffi::c_void>(),
            (tt & 0xf as ::core::ffi::c_int) as size_t,
            sz,
        ) as *mut ::core::ffi::c_char;
        let mut o: *mut GCObject = raw.offset(offset as isize) as *mut GCObject;
        if list.is_null() {
            list = &raw mut (*g).allgc;
        }
        (*o).gch.marked = ((*g).currentwhite as ::core::ffi::c_int
            & ((1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int
                | (1 as ::core::ffi::c_int) << 1 as ::core::ffi::c_int)) as lu_byte;
        (*o).gch.tt = tt as lu_byte;
        (*o).gch.previous = ::core::ptr::null_mut::<GCObject>();
        (*o).gch.next = ::core::ptr::null_mut::<GCObject>();
        lua_linkgcobject(list, o);
        return o;
    }
}
unsafe extern "C" fn reallymarkobject(mut g: *mut global_State, mut o: *mut GCObject) {
    unsafe {
        let mut size: lu_mem = 0;
        (*o).gch.marked = ((*o).gch.marked as ::core::ffi::c_int
            & !((1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int
                | (1 as ::core::ffi::c_int) << 1 as ::core::ffi::c_int) as lu_byte
                as ::core::ffi::c_int) as lu_byte;
        match (*o).gch.tt as ::core::ffi::c_int {
            4 | 20 => {
                debug_assert!(
                    (*o).gch.tt as ::core::ffi::c_int & 0xf as ::core::ffi::c_int == 4 as ::core::ffi::c_int
                );
                size = (::core::mem::size_of::<TString>() as usize).wrapping_add(
                    ((*&raw mut (*o).ts).tsv.len as usize)
                        .wrapping_add(1 as usize)
                        .wrapping_mul(::core::mem::size_of::<::core::ffi::c_char>() as usize),
                ) as lu_mem;
            }
            7 => {
                debug_assert!((*o).gch.tt as ::core::ffi::c_int == 7 as ::core::ffi::c_int);
                let mut mt: *mut Table = (*&raw mut (*o).u).uv.metatable as *mut Table;
                if !mt.is_null()
                    && (*(mt as *mut GCObject)).gch.marked as ::core::ffi::c_int
                        & ((1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int
                            | (1 as ::core::ffi::c_int) << 1 as ::core::ffi::c_int)
                        != 0
                {
                    reallymarkobject(g, mt as *mut GCObject);
                }
                debug_assert!((*o).gch.tt as ::core::ffi::c_int == 7 as ::core::ffi::c_int);
                if !(*&raw mut (*o).u).uv.env.is_null() && {
                    debug_assert!((*o).gch.tt as ::core::ffi::c_int == 7 as ::core::ffi::c_int);
                    (*((*&raw mut (*o).u).uv.env as *mut GCObject)).gch.marked as ::core::ffi::c_int
                        & ((1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int
                            | (1 as ::core::ffi::c_int) << 1 as ::core::ffi::c_int)
                        != 0
                } {
                    debug_assert!((*o).gch.tt as ::core::ffi::c_int == 7 as ::core::ffi::c_int);
                    reallymarkobject(g, (*&raw mut (*o).u).uv.env as *mut GCObject);
                }
                debug_assert!((*o).gch.tt as ::core::ffi::c_int == 7 as ::core::ffi::c_int);
                size = (::core::mem::size_of::<Udata>() as usize)
                    .wrapping_add((*&raw mut (*o).u).uv.len as usize) as lu_mem;
            }
            10 => {
                debug_assert!(
                    (*o).gch.tt as ::core::ffi::c_int == 9 as ::core::ffi::c_int + 1 as ::core::ffi::c_int
                );
                let mut uv: *mut UpVal = &raw mut (*o).uv;
                if !((*(*uv).v).tt_ & (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int == 0 || {
                    debug_assert!((*(*uv).v).tt_ & (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int != 0);
                    (*(*uv).v).tt_ & 0x3f as ::core::ffi::c_int
                        == (*(*(*uv).v).value_.gc).gch.tt as ::core::ffi::c_int
                }) {
                    debug_assert!(0 as ::core::ffi::c_int != 0);
                }
                if (*(*uv).v).tt_ & (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int != 0 && {
                    debug_assert!((*(*uv).v).tt_ & (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int != 0);
                    (*(*(*uv).v).value_.gc).gch.marked as ::core::ffi::c_int
                        & ((1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int
                            | (1 as ::core::ffi::c_int) << 1 as ::core::ffi::c_int)
                        != 0
                } {
                    debug_assert!((*(*uv).v).tt_ & (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int != 0);
                    reallymarkobject(g, (*(*uv).v).value_.gc);
                }
                if (*uv).v != &raw mut (*uv).u.value {
                    return;
                }
                size = ::core::mem::size_of::<UpVal>() as usize as lu_mem;
            }
            6 => {
                debug_assert!(
                    (*o).gch.tt as ::core::ffi::c_int
                        == 6 as ::core::ffi::c_int | (0 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int
                );
                let ref mut c2rust_fresh1 = (*&raw mut (*o).cl.l).gclist;
                *c2rust_fresh1 = (*g).gray;
                (*g).gray = o;
                return;
            }
            38 => {
                debug_assert!(
                    (*o).gch.tt as ::core::ffi::c_int
                        == 6 as ::core::ffi::c_int | (2 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int
                );
                let ref mut c2rust_fresh2 = (*&raw mut (*o).cl.c).gclist;
                *c2rust_fresh2 = (*g).gray;
                (*g).gray = o;
                return;
            }
            5 => {
                debug_assert!((*o).gch.tt as ::core::ffi::c_int == 5 as ::core::ffi::c_int);
                let ref mut c2rust_fresh3 = (*&raw mut (*o).h).gclist;
                *c2rust_fresh3 = (*g).gray;
                debug_assert!((*o).gch.tt as ::core::ffi::c_int == 5 as ::core::ffi::c_int);
                (*g).gray = &raw mut (*o).h as *mut GCObject;
                return;
            }
            8 => {
                debug_assert!((*o).gch.tt as ::core::ffi::c_int == 8 as ::core::ffi::c_int);
                let ref mut c2rust_fresh4 = (*&raw mut (*o).th).gclist;
                *c2rust_fresh4 = (*g).gray;
                (*g).gray = o;
                return;
            }
            9 => {
                debug_assert!((*o).gch.tt as ::core::ffi::c_int == 9 as ::core::ffi::c_int);
                let ref mut c2rust_fresh5 = (*&raw mut (*o).p).gclist;
                *c2rust_fresh5 = (*g).gray;
                (*g).gray = o;
                return;
            }
            _ => {
                debug_assert!(0 as ::core::ffi::c_int != 0);
                return;
            }
        }
        (*o).gch.marked = ((*o).gch.marked as ::core::ffi::c_int
            | (1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int) as lu_byte;
        (*g).GCmemtrav = (*g).GCmemtrav.wrapping_add(size);
    }
}
unsafe extern "C" fn markmt(mut g: *mut global_State) {
    unsafe {
        let mut i: ::core::ffi::c_int = 0;
        i = 0 as ::core::ffi::c_int;
        while i < 9 as ::core::ffi::c_int {
            if !(*g).mt[i as usize].is_null()
                && (*((*g).mt[i as usize] as *mut GCObject)).gch.marked as ::core::ffi::c_int
                    & ((1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int
                        | (1 as ::core::ffi::c_int) << 1 as ::core::ffi::c_int)
                    != 0
            {
                reallymarkobject(g, (*g).mt[i as usize] as *mut GCObject);
            }
            i += 1;
        }
    }
}
unsafe extern "C" fn markbeingfnz(mut g: *mut global_State) {
    unsafe {
        let mut o: *mut GCObject = ::core::ptr::null_mut::<GCObject>();
        o = (*g).tobefnz;
        while !o.is_null() {
            (*o).gch.marked = ((*o).gch.marked as ::core::ffi::c_int
                & !((1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int
                    | (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int
                    | ((1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int
                        | (1 as ::core::ffi::c_int) << 1 as ::core::ffi::c_int))
                | ((*g).currentwhite as ::core::ffi::c_int
                    & ((1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int
                        | (1 as ::core::ffi::c_int) << 1 as ::core::ffi::c_int)) as lu_byte
                    as ::core::ffi::c_int) as lu_byte;
            reallymarkobject(g, o);
            o = (*o).gch.next;
        }
    }
}
unsafe extern "C" fn remarkupvals(mut g: *mut global_State) {
    unsafe {
        let mut uv: *mut UpVal = ::core::ptr::null_mut::<UpVal>();
        uv = (*g).uvhead.u.l.next as *mut UpVal;
        while uv != &raw mut (*g).uvhead {
            if (*(uv as *mut GCObject)).gch.marked as ::core::ffi::c_int
                & ((1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int
                    | (1 as ::core::ffi::c_int) << 1 as ::core::ffi::c_int
                    | (1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int)
                == 0
            {
                if !((*(*uv).v).tt_ & (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int == 0 || {
                    debug_assert!((*(*uv).v).tt_ & (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int != 0);
                    (*(*uv).v).tt_ & 0x3f as ::core::ffi::c_int
                        == (*(*(*uv).v).value_.gc).gch.tt as ::core::ffi::c_int
                }) {
                    debug_assert!(0 as ::core::ffi::c_int != 0);
                }
                if (*(*uv).v).tt_ & (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int != 0 && {
                    debug_assert!((*(*uv).v).tt_ & (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int != 0);
                    (*(*(*uv).v).value_.gc).gch.marked as ::core::ffi::c_int
                        & ((1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int
                            | (1 as ::core::ffi::c_int) << 1 as ::core::ffi::c_int)
                        != 0
                } {
                    debug_assert!((*(*uv).v).tt_ & (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int != 0);
                    reallymarkobject(g, (*(*uv).v).value_.gc);
                }
            }
            uv = (*uv).u.l.next as *mut UpVal;
        }
    }
}
unsafe extern "C" fn markroot(mut g: *mut global_State) {
    unsafe {
        (*g).grayagain = ::core::ptr::null_mut::<GCObject>();
        (*g).gray = (*g).grayagain;
        (*g).ephemeron = ::core::ptr::null_mut::<GCObject>();
        (*g).allweak = (*g).ephemeron;
        (*g).weak = (*g).allweak;
        if !(*g).mainthread.is_null()
            && (*((*g).mainthread as *mut GCObject)).gch.marked as ::core::ffi::c_int
                & ((1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int
                    | (1 as ::core::ffi::c_int) << 1 as ::core::ffi::c_int)
                != 0
        {
            reallymarkobject(g, (*g).mainthread as *mut GCObject);
        }
        if !((*g).l_registry.tt_ & (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int == 0 || {
            debug_assert!((*g).l_registry.tt_ & (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int != 0);
            (*g).l_registry.tt_ & 0x3f as ::core::ffi::c_int
                == (*(*g).l_registry.value_.gc).gch.tt as ::core::ffi::c_int
        }) {
            debug_assert!(0 as ::core::ffi::c_int != 0);
        }
        if (*g).l_registry.tt_ & (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int != 0 && {
            debug_assert!((*g).l_registry.tt_ & (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int != 0);
            (*(*g).l_registry.value_.gc).gch.marked as ::core::ffi::c_int
                & ((1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int
                    | (1 as ::core::ffi::c_int) << 1 as ::core::ffi::c_int)
                != 0
        } {
            debug_assert!((*g).l_registry.tt_ & (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int != 0);
            reallymarkobject(g, (*g).l_registry.value_.gc);
        }
        markmt(g);
        markbeingfnz(g);
    }
}
unsafe extern "C" fn traverseweakvalue(mut g: *mut global_State, mut h: *mut Table) {
    unsafe {
        let mut n: *mut Node = ::core::ptr::null_mut::<Node>();
        let mut limit: *mut Node = (*h)
            .node
            .offset(((1 as ::core::ffi::c_int) << (*h).lsizenode as ::core::ffi::c_int) as size_t as isize)
            as *mut Node;
        let mut hasclears: ::core::ffi::c_int =
            ((*h).sizearray > 0 as ::core::ffi::c_int) as ::core::ffi::c_int;
        n = (*h).node.offset(0 as ::core::ffi::c_int as isize) as *mut Node;
        while n < limit {
            debug_assert!(
                !((*n).i_key.tvk.tt_ == 9 as ::core::ffi::c_int + 2 as ::core::ffi::c_int)
                    || (*n).i_val.tt_ == 0 as ::core::ffi::c_int
            );
            if (*n).i_val.tt_ == 0 as ::core::ffi::c_int {
                removeentry(n);
            } else {
                debug_assert!(!((*n).i_key.tvk.tt_ == 0 as ::core::ffi::c_int));
                if !((*n).i_key.tvk.tt_ & (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int == 0 || {
                    debug_assert!(
                        (*n).i_key.tvk.tt_ & (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int != 0
                    );
                    (*n).i_key.tvk.tt_ & 0x3f as ::core::ffi::c_int
                        == (*(*n).i_key.tvk.value_.gc).gch.tt as ::core::ffi::c_int
                }) {
                    debug_assert!(0 as ::core::ffi::c_int != 0);
                }
                if (*n).i_key.tvk.tt_ & (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int != 0 && {
                    debug_assert!(
                        (*n).i_key.tvk.tt_ & (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int != 0
                    );
                    (*(*n).i_key.tvk.value_.gc).gch.marked as ::core::ffi::c_int
                        & ((1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int
                            | (1 as ::core::ffi::c_int) << 1 as ::core::ffi::c_int)
                        != 0
                } {
                    debug_assert!(
                        (*n).i_key.tvk.tt_ & (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int != 0
                    );
                    reallymarkobject(g, (*n).i_key.tvk.value_.gc);
                }
                if hasclears == 0 && iscleared(g, &raw mut (*n).i_val) != 0 {
                    hasclears = 1 as ::core::ffi::c_int;
                }
            }
            n = n.offset(1);
        }
        if hasclears != 0 {
            (*h).gclist = (*g).weak;
            (*g).weak = h as *mut GCObject;
        } else {
            (*h).gclist = (*g).grayagain;
            (*g).grayagain = h as *mut GCObject;
        };
    }
}
unsafe extern "C" fn traverseephemeron(mut g: *mut global_State, mut h: *mut Table) -> ::core::ffi::c_int {
    unsafe {
        let mut marked: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
        let mut hasclears: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
        let mut prop: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
        let mut n: *mut Node = ::core::ptr::null_mut::<Node>();
        let mut limit: *mut Node = (*h)
            .node
            .offset(((1 as ::core::ffi::c_int) << (*h).lsizenode as ::core::ffi::c_int) as size_t as isize)
            as *mut Node;
        let mut i: ::core::ffi::c_int = 0;
        i = 0 as ::core::ffi::c_int;
        while i < (*h).sizearray {
            if (*(*h).array.offset(i as isize)).tt_ & (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int
                != 0
                && {
                    debug_assert!(
                        (*(*h).array.offset(i as isize)).tt_
                            & (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int
                            != 0
                    );
                    (*(*(*h).array.offset(i as isize)).value_.gc).gch.marked as ::core::ffi::c_int
                        & ((1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int
                            | (1 as ::core::ffi::c_int) << 1 as ::core::ffi::c_int)
                        != 0
                }
            {
                marked = 1 as ::core::ffi::c_int;
                debug_assert!(
                    (*(*h).array.offset(i as isize)).tt_
                        & (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int
                        != 0
                );
                reallymarkobject(g, (*(*h).array.offset(i as isize)).value_.gc);
            }
            i += 1;
        }
        n = (*h).node.offset(0 as ::core::ffi::c_int as isize) as *mut Node;
        while n < limit {
            debug_assert!(
                !((*n).i_key.tvk.tt_ == 9 as ::core::ffi::c_int + 2 as ::core::ffi::c_int)
                    || (*n).i_val.tt_ == 0 as ::core::ffi::c_int
            );
            if (*n).i_val.tt_ == 0 as ::core::ffi::c_int {
                removeentry(n);
            } else if iscleared(g, &raw mut (*n).i_key.tvk) != 0 {
                hasclears = 1 as ::core::ffi::c_int;
                if (*n).i_val.tt_ & (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int != 0 && {
                    debug_assert!((*n).i_val.tt_ & (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int != 0);
                    (*(*n).i_val.value_.gc).gch.marked as ::core::ffi::c_int
                        & ((1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int
                            | (1 as ::core::ffi::c_int) << 1 as ::core::ffi::c_int)
                        != 0
                } {
                    prop = 1 as ::core::ffi::c_int;
                }
            } else if (*n).i_val.tt_ & (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int != 0 && {
                debug_assert!((*n).i_val.tt_ & (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int != 0);
                (*(*n).i_val.value_.gc).gch.marked as ::core::ffi::c_int
                    & ((1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int
                        | (1 as ::core::ffi::c_int) << 1 as ::core::ffi::c_int)
                    != 0
            } {
                marked = 1 as ::core::ffi::c_int;
                debug_assert!((*n).i_val.tt_ & (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int != 0);
                reallymarkobject(g, (*n).i_val.value_.gc);
            }
            n = n.offset(1);
        }
        if (*g).gcstate as ::core::ffi::c_int != 1 as ::core::ffi::c_int || prop != 0 {
            (*h).gclist = (*g).ephemeron;
            (*g).ephemeron = h as *mut GCObject;
        } else if hasclears != 0 {
            (*h).gclist = (*g).allweak;
            (*g).allweak = h as *mut GCObject;
        } else {
            (*h).gclist = (*g).grayagain;
            (*g).grayagain = h as *mut GCObject;
        }
        return marked;
    }
}
unsafe extern "C" fn traversestrongtable(mut g: *mut global_State, mut h: *mut Table) {
    unsafe {
        let mut n: *mut Node = ::core::ptr::null_mut::<Node>();
        let mut limit: *mut Node = (*h)
            .node
            .offset(((1 as ::core::ffi::c_int) << (*h).lsizenode as ::core::ffi::c_int) as size_t as isize)
            as *mut Node;
        let mut i: ::core::ffi::c_int = 0;
        i = 0 as ::core::ffi::c_int;
        while i < (*h).sizearray {
            if !((*(*h).array.offset(i as isize)).tt_ & (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int
                == 0
                || {
                    debug_assert!(
                        (*(*h).array.offset(i as isize)).tt_
                            & (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int
                            != 0
                    );
                    (*(*h).array.offset(i as isize)).tt_ & 0x3f as ::core::ffi::c_int
                        == (*(*(*h).array.offset(i as isize)).value_.gc).gch.tt as ::core::ffi::c_int
                })
            {
                debug_assert!(0 as ::core::ffi::c_int != 0);
            }
            if (*(*h).array.offset(i as isize)).tt_ & (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int
                != 0
                && {
                    debug_assert!(
                        (*(*h).array.offset(i as isize)).tt_
                            & (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int
                            != 0
                    );
                    (*(*(*h).array.offset(i as isize)).value_.gc).gch.marked as ::core::ffi::c_int
                        & ((1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int
                            | (1 as ::core::ffi::c_int) << 1 as ::core::ffi::c_int)
                        != 0
                }
            {
                debug_assert!(
                    (*(*h).array.offset(i as isize)).tt_
                        & (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int
                        != 0
                );
                reallymarkobject(g, (*(*h).array.offset(i as isize)).value_.gc);
            }
            i += 1;
        }
        n = (*h).node.offset(0 as ::core::ffi::c_int as isize) as *mut Node;
        while n < limit {
            debug_assert!(
                !((*n).i_key.tvk.tt_ == 9 as ::core::ffi::c_int + 2 as ::core::ffi::c_int)
                    || (*n).i_val.tt_ == 0 as ::core::ffi::c_int
            );
            if (*n).i_val.tt_ == 0 as ::core::ffi::c_int {
                removeentry(n);
            } else {
                debug_assert!(!((*n).i_key.tvk.tt_ == 0 as ::core::ffi::c_int));
                if !((*n).i_key.tvk.tt_ & (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int == 0 || {
                    debug_assert!(
                        (*n).i_key.tvk.tt_ & (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int != 0
                    );
                    (*n).i_key.tvk.tt_ & 0x3f as ::core::ffi::c_int
                        == (*(*n).i_key.tvk.value_.gc).gch.tt as ::core::ffi::c_int
                }) {
                    debug_assert!(0 as ::core::ffi::c_int != 0);
                }
                if (*n).i_key.tvk.tt_ & (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int != 0 && {
                    debug_assert!(
                        (*n).i_key.tvk.tt_ & (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int != 0
                    );
                    (*(*n).i_key.tvk.value_.gc).gch.marked as ::core::ffi::c_int
                        & ((1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int
                            | (1 as ::core::ffi::c_int) << 1 as ::core::ffi::c_int)
                        != 0
                } {
                    debug_assert!(
                        (*n).i_key.tvk.tt_ & (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int != 0
                    );
                    reallymarkobject(g, (*n).i_key.tvk.value_.gc);
                }
                if !((*n).i_val.tt_ & (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int == 0 || {
                    debug_assert!((*n).i_val.tt_ & (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int != 0);
                    (*n).i_val.tt_ & 0x3f as ::core::ffi::c_int
                        == (*(*n).i_val.value_.gc).gch.tt as ::core::ffi::c_int
                }) {
                    debug_assert!(0 as ::core::ffi::c_int != 0);
                }
                if (*n).i_val.tt_ & (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int != 0 && {
                    debug_assert!((*n).i_val.tt_ & (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int != 0);
                    (*(*n).i_val.value_.gc).gch.marked as ::core::ffi::c_int
                        & ((1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int
                            | (1 as ::core::ffi::c_int) << 1 as ::core::ffi::c_int)
                        != 0
                } {
                    debug_assert!((*n).i_val.tt_ & (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int != 0);
                    reallymarkobject(g, (*n).i_val.value_.gc);
                }
            }
            n = n.offset(1);
        }
    }
}
unsafe extern "C" fn traversetable(mut g: *mut global_State, mut h: *mut Table) -> lu_mem {
    unsafe {
        let mut weakkey: *const ::core::ffi::c_char = ::core::ptr::null::<::core::ffi::c_char>();
        let mut weakvalue: *const ::core::ffi::c_char = ::core::ptr::null::<::core::ffi::c_char>();
        let mut mode: *const TValue = if (*h).metatable.is_null() {
            ::core::ptr::null::<TValue>()
        } else if (*(*h).metatable).flags as ::core::ffi::c_uint
            & (1 as ::core::ffi::c_uint) << TM_MODE as ::core::ffi::c_int
            != 0
        {
            ::core::ptr::null::<TValue>()
        } else {
            luaT_gettm(
                (*h).metatable as *mut Table,
                TM_MODE,
                (*g).tmname[TM_MODE as ::core::ffi::c_int as usize],
            )
        };
        if !(*h).metatable.is_null()
            && (*((*h).metatable as *mut GCObject)).gch.marked as ::core::ffi::c_int
                & ((1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int
                    | (1 as ::core::ffi::c_int) << 1 as ::core::ffi::c_int)
                != 0
        {
            reallymarkobject(g, (*h).metatable as *mut GCObject);
        }
        if !mode.is_null() && (*mode).tt_ & 0xf as ::core::ffi::c_int == 4 as ::core::ffi::c_int && {
            debug_assert!((*mode).tt_ & 0xf as ::core::ffi::c_int == 4 as ::core::ffi::c_int);
            weakkey = strchr(
                (&raw mut (*(*mode).value_.gc).ts).offset(1 as ::core::ffi::c_int as isize)
                    as *const ::core::ffi::c_char,
                'k' as i32,
            );
            debug_assert!((*mode).tt_ & 0xf as ::core::ffi::c_int == 4 as ::core::ffi::c_int);
            weakvalue = strchr(
                (&raw mut (*(*mode).value_.gc).ts).offset(1 as ::core::ffi::c_int as isize)
                    as *const ::core::ffi::c_char,
                'v' as i32,
            );
            !weakkey.is_null() || !weakvalue.is_null()
        } {
            let ref mut c2rust_fresh6 = (*(h as *mut GCObject)).gch.marked;
            *c2rust_fresh6 = (*c2rust_fresh6 as ::core::ffi::c_int
                & !((1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int) as lu_byte as ::core::ffi::c_int)
                as lu_byte;
            if weakkey.is_null() {
                traverseweakvalue(g, h);
            } else if weakvalue.is_null() {
                traverseephemeron(g, h);
            } else {
                (*h).gclist = (*g).allweak;
                (*g).allweak = h as *mut GCObject;
            }
        } else {
            traversestrongtable(g, h);
        }
        return (::core::mem::size_of::<Table>() as lu_mem)
            .wrapping_add((::core::mem::size_of::<TValue>() as lu_mem).wrapping_mul((*h).sizearray as lu_mem))
            .wrapping_add((::core::mem::size_of::<Node>() as lu_mem).wrapping_mul(
                ((1 as ::core::ffi::c_int) << (*h).lsizenode as ::core::ffi::c_int) as lu_mem,
            ));
    }
}
unsafe extern "C" fn traverseproto(mut g: *mut global_State, mut f: *mut Proto) -> ::core::ffi::c_int {
    unsafe {
        let mut i: ::core::ffi::c_int = 0;
        if !(*f).cache.is_null()
            && (*((*f).cache as *mut GCObject)).gch.marked as ::core::ffi::c_int
                & ((1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int
                    | (1 as ::core::ffi::c_int) << 1 as ::core::ffi::c_int)
                != 0
        {
            (*f).cache = ::core::ptr::null_mut::<Closure>();
        }
        if !(*f).source.is_null()
            && (*((*f).source as *mut GCObject)).gch.marked as ::core::ffi::c_int
                & ((1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int
                    | (1 as ::core::ffi::c_int) << 1 as ::core::ffi::c_int)
                != 0
        {
            reallymarkobject(g, (*f).source as *mut GCObject);
        }
        i = 0 as ::core::ffi::c_int;
        while i < (*f).sizek {
            if !((*(*f).k.offset(i as isize)).tt_ & (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int == 0
                || {
                    debug_assert!(
                        (*(*f).k.offset(i as isize)).tt_
                            & (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int
                            != 0
                    );
                    (*(*f).k.offset(i as isize)).tt_ & 0x3f as ::core::ffi::c_int
                        == (*(*(*f).k.offset(i as isize)).value_.gc).gch.tt as ::core::ffi::c_int
                })
            {
                debug_assert!(0 as ::core::ffi::c_int != 0);
            }
            if (*(*f).k.offset(i as isize)).tt_ & (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int != 0
                && {
                    debug_assert!(
                        (*(*f).k.offset(i as isize)).tt_
                            & (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int
                            != 0
                    );
                    (*(*(*f).k.offset(i as isize)).value_.gc).gch.marked as ::core::ffi::c_int
                        & ((1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int
                            | (1 as ::core::ffi::c_int) << 1 as ::core::ffi::c_int)
                        != 0
                }
            {
                debug_assert!(
                    (*(*f).k.offset(i as isize)).tt_ & (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int
                        != 0
                );
                reallymarkobject(g, (*(*f).k.offset(i as isize)).value_.gc);
            }
            i += 1;
        }
        i = 0 as ::core::ffi::c_int;
        while i < (*f).sizeupvalues {
            if !(*(*f).upvalues.offset(i as isize)).name.is_null()
                && (*((*(*f).upvalues.offset(i as isize)).name as *mut GCObject))
                    .gch
                    .marked as ::core::ffi::c_int
                    & ((1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int
                        | (1 as ::core::ffi::c_int) << 1 as ::core::ffi::c_int)
                    != 0
            {
                reallymarkobject(g, (*(*f).upvalues.offset(i as isize)).name as *mut GCObject);
            }
            i += 1;
        }
        i = 0 as ::core::ffi::c_int;
        while i < (*f).sizep {
            if !(*(*f).p.offset(i as isize)).is_null()
                && (*(*(*f).p.offset(i as isize) as *mut GCObject)).gch.marked as ::core::ffi::c_int
                    & ((1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int
                        | (1 as ::core::ffi::c_int) << 1 as ::core::ffi::c_int)
                    != 0
            {
                reallymarkobject(g, *(*f).p.offset(i as isize) as *mut GCObject);
            }
            i += 1;
        }
        i = 0 as ::core::ffi::c_int;
        while i < (*f).sizelocvars {
            if !(*(*f).locvars.offset(i as isize)).varname.is_null()
                && (*((*(*f).locvars.offset(i as isize)).varname as *mut GCObject))
                    .gch
                    .marked as ::core::ffi::c_int
                    & ((1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int
                        | (1 as ::core::ffi::c_int) << 1 as ::core::ffi::c_int)
                    != 0
            {
                reallymarkobject(g, (*(*f).locvars.offset(i as isize)).varname as *mut GCObject);
            }
            i += 1;
        }
        return (::core::mem::size_of::<Proto>() as usize)
            .wrapping_add(
                (::core::mem::size_of::<Instruction>() as usize).wrapping_mul((*f).sizecode as usize),
            )
            .wrapping_add((::core::mem::size_of::<*mut Proto>() as usize).wrapping_mul((*f).sizep as usize))
            .wrapping_add((::core::mem::size_of::<TValue>() as usize).wrapping_mul((*f).sizek as usize))
            .wrapping_add(
                (::core::mem::size_of::<::core::ffi::c_int>() as usize)
                    .wrapping_mul((*f).sizelineinfo as usize),
            )
            .wrapping_add((::core::mem::size_of::<LocVar>() as usize).wrapping_mul((*f).sizelocvars as usize))
            .wrapping_add(
                (::core::mem::size_of::<Upvaldesc>() as usize).wrapping_mul((*f).sizeupvalues as usize),
            ) as ::core::ffi::c_int;
    }
}
unsafe extern "C" fn traverseCclosure(mut g: *mut global_State, mut cl: *mut CClosure) -> lu_mem {
    unsafe {
        let mut i: ::core::ffi::c_int = 0;
        i = 0 as ::core::ffi::c_int;
        while i < (*cl).nupvalues as ::core::ffi::c_int {
            if !((*(&raw mut (*cl).upvalue as *mut TValue).offset(i as isize)).tt_
                & (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int
                == 0
                || {
                    debug_assert!(
                        (*(&raw mut (*cl).upvalue as *mut TValue).offset(i as isize)).tt_
                            & (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int
                            != 0
                    );
                    (*(&raw mut (*cl).upvalue as *mut TValue).offset(i as isize)).tt_
                        & 0x3f as ::core::ffi::c_int
                        == (*(*(&raw mut (*cl).upvalue as *mut TValue).offset(i as isize))
                            .value_
                            .gc)
                            .gch
                            .tt as ::core::ffi::c_int
                })
            {
                debug_assert!(0 as ::core::ffi::c_int != 0);
            }
            if (*(&raw mut (*cl).upvalue as *mut TValue).offset(i as isize)).tt_
                & (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int
                != 0
                && {
                    debug_assert!(
                        (*(&raw mut (*cl).upvalue as *mut TValue).offset(i as isize)).tt_
                            & (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int
                            != 0
                    );
                    (*(*(&raw mut (*cl).upvalue as *mut TValue).offset(i as isize))
                        .value_
                        .gc)
                        .gch
                        .marked as ::core::ffi::c_int
                        & ((1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int
                            | (1 as ::core::ffi::c_int) << 1 as ::core::ffi::c_int)
                        != 0
                }
            {
                debug_assert!(
                    (*(&raw mut (*cl).upvalue as *mut TValue).offset(i as isize)).tt_
                        & (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int
                        != 0
                );
                reallymarkobject(
                    g,
                    (*(&raw mut (*cl).upvalue as *mut TValue).offset(i as isize))
                        .value_
                        .gc,
                );
            }
            i += 1;
        }
        return (::core::mem::size_of::<CClosure>() as ::core::ffi::c_int
            + (::core::mem::size_of::<TValue>() as usize)
                .wrapping_mul(((*cl).nupvalues as ::core::ffi::c_int - 1 as ::core::ffi::c_int) as usize)
                as ::core::ffi::c_int) as lu_mem;
    }
}
unsafe extern "C" fn traverseLclosure(mut g: *mut global_State, mut cl: *mut LClosure) -> lu_mem {
    unsafe {
        let mut i: ::core::ffi::c_int = 0;
        if !(*cl).p.is_null()
            && (*((*cl).p as *mut GCObject)).gch.marked as ::core::ffi::c_int
                & ((1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int
                    | (1 as ::core::ffi::c_int) << 1 as ::core::ffi::c_int)
                != 0
        {
            reallymarkobject(g, (*cl).p as *mut GCObject);
        }
        i = 0 as ::core::ffi::c_int;
        while i < (*cl).nupvalues as ::core::ffi::c_int {
            if !(*(&raw mut (*cl).upvals as *mut *mut UpVal).offset(i as isize)).is_null()
                && (*(*(&raw mut (*cl).upvals as *mut *mut UpVal).offset(i as isize) as *mut GCObject))
                    .gch
                    .marked as ::core::ffi::c_int
                    & ((1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int
                        | (1 as ::core::ffi::c_int) << 1 as ::core::ffi::c_int)
                    != 0
            {
                reallymarkobject(
                    g,
                    *(&raw mut (*cl).upvals as *mut *mut UpVal).offset(i as isize) as *mut GCObject,
                );
            }
            i += 1;
        }
        return (::core::mem::size_of::<LClosure>() as ::core::ffi::c_int
            + (::core::mem::size_of::<*mut TValue>() as usize)
                .wrapping_mul(((*cl).nupvalues as ::core::ffi::c_int - 1 as ::core::ffi::c_int) as usize)
                as ::core::ffi::c_int) as lu_mem;
    }
}
unsafe extern "C" fn traversestack(mut g: *mut global_State, mut th: *mut lua_State) -> lu_mem {
    unsafe {
        let mut o: StkId = (*th).stack;
        if o.is_null() {
            return 1 as lu_mem;
        }
        while o < (*th).top {
            if !((*o).tt_ & (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int == 0 || {
                debug_assert!((*o).tt_ & (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int != 0);
                (*o).tt_ & 0x3f as ::core::ffi::c_int == (*(*o).value_.gc).gch.tt as ::core::ffi::c_int
            }) {
                debug_assert!(0 as ::core::ffi::c_int != 0);
            }
            if (*o).tt_ & (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int != 0 && {
                debug_assert!((*o).tt_ & (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int != 0);
                (*(*o).value_.gc).gch.marked as ::core::ffi::c_int
                    & ((1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int
                        | (1 as ::core::ffi::c_int) << 1 as ::core::ffi::c_int)
                    != 0
            } {
                debug_assert!((*o).tt_ & (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int != 0);
                reallymarkobject(g, (*o).value_.gc);
            }
            o = o.offset(1);
        }
        if (*g).gcstate as ::core::ffi::c_int == 1 as ::core::ffi::c_int {
            let mut lim: StkId = (*th).stack.offset((*th).stacksize as isize);
            while o < lim {
                (*o).tt_ = 0 as ::core::ffi::c_int;
                o = o.offset(1);
            }
        }
        return (::core::mem::size_of::<lua_State>() as lu_mem).wrapping_add(
            (::core::mem::size_of::<TValue>() as lu_mem).wrapping_mul((*th).stacksize as lu_mem),
        );
    }
}
unsafe extern "C" fn propagatemark(mut g: *mut global_State) {
    unsafe {
        let mut size: lu_mem = 0;
        let mut o: *mut GCObject = (*g).gray;
        debug_assert!(
            (*o).gch.marked as ::core::ffi::c_int
                & ((1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int
                    | (1 as ::core::ffi::c_int) << 1 as ::core::ffi::c_int
                    | (1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int)
                == 0
        );
        (*o).gch.marked = ((*o).gch.marked as ::core::ffi::c_int
            | (1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int) as lu_byte;
        match (*o).gch.tt as ::core::ffi::c_int {
            5 => {
                debug_assert!((*o).gch.tt as ::core::ffi::c_int == 5 as ::core::ffi::c_int);
                let mut h: *mut Table = &raw mut (*o).h;
                (*g).gray = (*h).gclist;
                size = traversetable(g, h);
            }
            6 => {
                debug_assert!(
                    (*o).gch.tt as ::core::ffi::c_int
                        == 6 as ::core::ffi::c_int | (0 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int
                );
                let mut cl: *mut LClosure = &raw mut (*o).cl.l;
                (*g).gray = (*cl).gclist;
                size = traverseLclosure(g, cl);
            }
            38 => {
                debug_assert!(
                    (*o).gch.tt as ::core::ffi::c_int
                        == 6 as ::core::ffi::c_int | (2 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int
                );
                let mut cl_0: *mut CClosure = &raw mut (*o).cl.c;
                (*g).gray = (*cl_0).gclist;
                size = traverseCclosure(g, cl_0);
            }
            8 => {
                debug_assert!((*o).gch.tt as ::core::ffi::c_int == 8 as ::core::ffi::c_int);
                let mut th: *mut lua_State = &raw mut (*o).th;
                (*g).gray = (*th).gclist;
                (*th).gclist = (*g).grayagain;
                (*g).grayagain = o;
                (*o).gch.marked = ((*o).gch.marked as ::core::ffi::c_int
                    & !((1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int) as lu_byte
                        as ::core::ffi::c_int) as lu_byte;
                size = traversestack(g, th);
            }
            9 => {
                debug_assert!((*o).gch.tt as ::core::ffi::c_int == 9 as ::core::ffi::c_int);
                let mut p: *mut Proto = &raw mut (*o).p;
                (*g).gray = (*p).gclist;
                size = traverseproto(g, p) as lu_mem;
            }
            _ => {
                debug_assert!(0 as ::core::ffi::c_int != 0);
                return;
            }
        }
        (*g).GCmemtrav = (*g).GCmemtrav.wrapping_add(size);
    }
}
unsafe extern "C" fn propagateall(mut g: *mut global_State) {
    unsafe {
        while !(*g).gray.is_null() {
            propagatemark(g);
        }
    }
}
unsafe extern "C" fn propagatelist(mut g: *mut global_State, mut l: *mut GCObject) {
    unsafe {
        debug_assert!((*g).gray.is_null());
        (*g).gray = l;
        propagateall(g);
    }
}
unsafe extern "C" fn retraversegrays(mut g: *mut global_State) {
    unsafe {
        let mut weak: *mut GCObject = (*g).weak;
        let mut grayagain: *mut GCObject = (*g).grayagain;
        let mut ephemeron: *mut GCObject = (*g).ephemeron;
        (*g).ephemeron = ::core::ptr::null_mut::<GCObject>();
        (*g).grayagain = (*g).ephemeron;
        (*g).weak = (*g).grayagain;
        propagateall(g);
        propagatelist(g, grayagain);
        propagatelist(g, weak);
        propagatelist(g, ephemeron);
    }
}
unsafe extern "C" fn convergeephemerons(mut g: *mut global_State) {
    unsafe {
        let mut changed: ::core::ffi::c_int = 0;
        loop {
            let mut w: *mut GCObject = ::core::ptr::null_mut::<GCObject>();
            let mut next: *mut GCObject = (*g).ephemeron;
            (*g).ephemeron = ::core::ptr::null_mut::<GCObject>();
            changed = 0 as ::core::ffi::c_int;
            loop {
                w = next;
                if w.is_null() {
                    break;
                }
                debug_assert!((*w).gch.tt as ::core::ffi::c_int == 5 as ::core::ffi::c_int);
                next = (*&raw mut (*w).h).gclist;
                debug_assert!((*w).gch.tt as ::core::ffi::c_int == 5 as ::core::ffi::c_int);
                if traverseephemeron(g, &raw mut (*w).h) != 0 {
                    propagateall(g);
                    changed = 1 as ::core::ffi::c_int;
                }
            }
            if !(changed != 0) {
                break;
            }
        }
    }
}
unsafe extern "C" fn clearkeys(mut g: *mut global_State, mut l: *mut GCObject, mut f: *mut GCObject) {
    unsafe {
        while l != f {
            debug_assert!((*l).gch.tt as ::core::ffi::c_int == 5 as ::core::ffi::c_int);
            let mut h: *mut Table = &raw mut (*l).h;
            let mut n: *mut Node = ::core::ptr::null_mut::<Node>();
            let mut limit: *mut Node = (*h).node.offset(
                ((1 as ::core::ffi::c_int) << (*h).lsizenode as ::core::ffi::c_int) as size_t as isize,
            ) as *mut Node;
            n = (*h).node.offset(0 as ::core::ffi::c_int as isize) as *mut Node;
            while n < limit {
                if !((*n).i_val.tt_ == 0 as ::core::ffi::c_int) && iscleared(g, &raw mut (*n).i_key.tvk) != 0
                {
                    (*n).i_val.tt_ = 0 as ::core::ffi::c_int;
                    removeentry(n);
                }
                n = n.offset(1);
            }
            debug_assert!((*l).gch.tt as ::core::ffi::c_int == 5 as ::core::ffi::c_int);
            l = (*&raw mut (*l).h).gclist;
        }
    }
}
unsafe extern "C" fn clearvalues(mut g: *mut global_State, mut l: *mut GCObject, mut f: *mut GCObject) {
    unsafe {
        while l != f {
            debug_assert!((*l).gch.tt as ::core::ffi::c_int == 5 as ::core::ffi::c_int);
            let mut h: *mut Table = &raw mut (*l).h;
            let mut n: *mut Node = ::core::ptr::null_mut::<Node>();
            let mut limit: *mut Node = (*h).node.offset(
                ((1 as ::core::ffi::c_int) << (*h).lsizenode as ::core::ffi::c_int) as size_t as isize,
            ) as *mut Node;
            let mut i: ::core::ffi::c_int = 0;
            i = 0 as ::core::ffi::c_int;
            while i < (*h).sizearray {
                let mut o: *mut TValue = (*h).array.offset(i as isize) as *mut TValue;
                if iscleared(g, o) != 0 {
                    (*o).tt_ = 0 as ::core::ffi::c_int;
                }
                i += 1;
            }
            n = (*h).node.offset(0 as ::core::ffi::c_int as isize) as *mut Node;
            while n < limit {
                if !((*n).i_val.tt_ == 0 as ::core::ffi::c_int) && iscleared(g, &raw mut (*n).i_val) != 0 {
                    (*n).i_val.tt_ = 0 as ::core::ffi::c_int;
                    removeentry(n);
                }
                n = n.offset(1);
            }
            debug_assert!((*l).gch.tt as ::core::ffi::c_int == 5 as ::core::ffi::c_int);
            l = (*&raw mut (*l).h).gclist;
        }
    }
}
unsafe extern "C" fn freeobj(mut L: *mut lua_State, mut o: *mut GCObject) {
    unsafe {
        let mut c2rust_current_block_9: u64;
        match (*o).gch.tt as ::core::ffi::c_int {
            9 => {
                debug_assert!((*o).gch.tt as ::core::ffi::c_int == 9 as ::core::ffi::c_int);
                luaF_freeproto(L, &raw mut (*o).p);
                c2rust_current_block_9 = 8236137900636309791;
            }
            6 => {
                debug_assert!(
                    (*o).gch.tt as ::core::ffi::c_int
                        == 6 as ::core::ffi::c_int | (0 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int
                );
                luaM_realloc_(
                    L,
                    o as *mut ::core::ffi::c_void,
                    (::core::mem::size_of::<LClosure>() as ::core::ffi::c_int
                        + (::core::mem::size_of::<*mut TValue>() as usize).wrapping_mul(
                            ((*&raw mut (*o).cl.l).nupvalues as ::core::ffi::c_int - 1 as ::core::ffi::c_int)
                                as usize,
                        ) as ::core::ffi::c_int) as size_t,
                    0 as size_t,
                );
                c2rust_current_block_9 = 8236137900636309791;
            }
            38 => {
                debug_assert!(
                    (*o).gch.tt as ::core::ffi::c_int
                        == 6 as ::core::ffi::c_int | (2 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int
                );
                luaM_realloc_(
                    L,
                    o as *mut ::core::ffi::c_void,
                    (::core::mem::size_of::<CClosure>() as ::core::ffi::c_int
                        + (::core::mem::size_of::<TValue>() as usize).wrapping_mul(
                            ((*&raw mut (*o).cl.c).nupvalues as ::core::ffi::c_int - 1 as ::core::ffi::c_int)
                                as usize,
                        ) as ::core::ffi::c_int) as size_t,
                    0 as size_t,
                );
                c2rust_current_block_9 = 8236137900636309791;
            }
            10 => {
                debug_assert!(
                    (*o).gch.tt as ::core::ffi::c_int == 9 as ::core::ffi::c_int + 1 as ::core::ffi::c_int
                );
                luaF_freeupval(L, &raw mut (*o).uv);
                c2rust_current_block_9 = 8236137900636309791;
            }
            5 => {
                debug_assert!((*o).gch.tt as ::core::ffi::c_int == 5 as ::core::ffi::c_int);
                luaH_free(L, &raw mut (*o).h);
                c2rust_current_block_9 = 8236137900636309791;
            }
            8 => {
                debug_assert!((*o).gch.tt as ::core::ffi::c_int == 8 as ::core::ffi::c_int);
                luaE_freethread(L, &raw mut (*o).th);
                c2rust_current_block_9 = 8236137900636309791;
            }
            7 => {
                debug_assert!((*o).gch.tt as ::core::ffi::c_int == 7 as ::core::ffi::c_int);
                luaM_realloc_(
                    L,
                    o as *mut ::core::ffi::c_void,
                    (::core::mem::size_of::<Udata>() as size_t).wrapping_add((*&raw mut (*o).u).uv.len),
                    0 as size_t,
                );
                c2rust_current_block_9 = 8236137900636309791;
            }
            4 => {
                (*(*L).l_G).strt.nuse = (*(*L).l_G).strt.nuse.wrapping_sub(1);
                c2rust_current_block_9 = 12209867499936983673;
            }
            20 => {
                c2rust_current_block_9 = 12209867499936983673;
            }
            _ => {
                debug_assert!(0 as ::core::ffi::c_int != 0);
                c2rust_current_block_9 = 8236137900636309791;
            }
        }
        match c2rust_current_block_9 {
            12209867499936983673 => {
                debug_assert!(
                    (*o).gch.tt as ::core::ffi::c_int & 0xf as ::core::ffi::c_int == 4 as ::core::ffi::c_int
                );
                luaM_realloc_(
                    L,
                    o as *mut ::core::ffi::c_void,
                    (::core::mem::size_of::<TString>() as size_t).wrapping_add(
                        (*&raw mut (*o).ts)
                            .tsv
                            .len
                            .wrapping_add(1 as size_t)
                            .wrapping_mul(::core::mem::size_of::<::core::ffi::c_char>() as size_t),
                    ),
                    0 as size_t,
                );
            }
            _ => {}
        };
    }
}
unsafe extern "C" fn sweepwholelist(mut L: *mut lua_State, mut list: *mut *mut GCObject) {
    unsafe {
        let mut p: *mut GCObject = *list;
        sweeplist(
            L,
            list,
            &raw mut p,
            (!(0 as ::core::ffi::c_int as lu_mem)).wrapping_sub(2 as lu_mem),
        );
    }
}
unsafe extern "C" fn sweepthread(mut L: *mut lua_State, mut L1: *mut lua_State) {
    unsafe {
        if (*L1).stack.is_null() {
            return;
        }
        sweepwholelist(L, &raw mut (*L1).openupval);
        luaE_freeCI(L1);
        if (*(*L).l_G).gckind as ::core::ffi::c_int != 1 as ::core::ffi::c_int {
            luaD_shrinkstack(L1);
        }
    }
}
unsafe extern "C" fn sweeplist(
    mut L: *mut lua_State,
    mut list: *mut *mut GCObject,
    mut p: *mut *mut GCObject,
    mut count: lu_mem,
) -> *mut *mut GCObject {
    unsafe {
        debug_assert!(list != p);
        let mut g: *mut global_State = (*L).l_G;
        let mut ow: ::core::ffi::c_int = (*g).currentwhite as ::core::ffi::c_int
            ^ ((1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int
                | (1 as ::core::ffi::c_int) << 1 as ::core::ffi::c_int);
        let mut toclear: ::core::ffi::c_int = 0;
        let mut toset: ::core::ffi::c_int = 0;
        let mut tostop: ::core::ffi::c_int = 0;
        if (*g).gckind as ::core::ffi::c_int == 2 as ::core::ffi::c_int {
            toclear = !(0 as ::core::ffi::c_int);
            toset = (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int;
            tostop = (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int;
        } else {
            toclear = !((1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int
                | (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int
                | ((1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int
                    | (1 as ::core::ffi::c_int) << 1 as ::core::ffi::c_int));
            toset = ((*g).currentwhite as ::core::ffi::c_int
                & ((1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int
                    | (1 as ::core::ffi::c_int) << 1 as ::core::ffi::c_int)) as lu_byte
                as ::core::ffi::c_int;
            tostop = 0 as ::core::ffi::c_int;
        }
        while !(*p).is_null() && {
            let c2rust_fresh0 = count;
            count = count.wrapping_sub(1);
            c2rust_fresh0 > 0 as lu_mem
        } {
            let mut curr: *mut GCObject = *p;
            let mut marked: ::core::ffi::c_int = (*curr).gch.marked as ::core::ffi::c_int;
            if (marked
                ^ ((1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int
                    | (1 as ::core::ffi::c_int) << 1 as ::core::ffi::c_int))
                & ow
                == 0
            {
                *p = (*curr).gch.next;
                lua_unlinkgcobject(list, curr);
                freeobj(L, curr);
            } else {
                if marked & tostop != 0 {
                    return ::core::ptr::null_mut::<*mut GCObject>();
                }
                if (*curr).gch.tt as ::core::ffi::c_int == 8 as ::core::ffi::c_int {
                    debug_assert!((*curr).gch.tt as ::core::ffi::c_int == 8 as ::core::ffi::c_int);
                    sweepthread(L, &raw mut (*curr).th);
                }
                (*curr).gch.marked = (marked & toclear | toset) as lu_byte;
                p = &raw mut (*curr).gch.next;
            }
        }
        return if (*p).is_null() {
            ::core::ptr::null_mut::<*mut GCObject>()
        } else {
            p
        };
    }
}
unsafe extern "C" fn sweeptolive(
    mut L: *mut lua_State,
    mut list: *mut *mut GCObject,
    mut p: *mut *mut GCObject,
    mut n: *mut ::core::ffi::c_int,
) -> *mut *mut GCObject {
    unsafe {
        let mut old: *mut *mut GCObject = p;
        let mut i: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
        loop {
            i += 1;
            p = sweeplist(L, list, p, 1 as lu_mem);
            if !(p == old) {
                break;
            }
        }
        if !n.is_null() {
            *n += i;
        }
        return p;
    }
}
unsafe extern "C" fn checkSizes(mut L: *mut lua_State) {
    unsafe {
        let mut g: *mut global_State = (*L).l_G;
        if (*g).gckind as ::core::ffi::c_int != 1 as ::core::ffi::c_int {
            let mut hs: ::core::ffi::c_int = (*g).strt.size / 2 as ::core::ffi::c_int;
            if (*g).strt.nuse < hs as lu_int32 {
                luaS_resize(L, hs);
            }
            (*g).buff.buffer = (if (0 as ::core::ffi::c_int + 1 as ::core::ffi::c_int) as usize
                > (!(0 as ::core::ffi::c_int as size_t) as usize)
                    .wrapping_sub(2 as usize)
                    .wrapping_div(::core::mem::size_of::<::core::ffi::c_char>() as usize)
            {
                luaM_toobig(L)
            } else {
                luaM_realloc_(
                    L,
                    (*g).buff.buffer as *mut ::core::ffi::c_void,
                    (*g).buff
                        .buffsize
                        .wrapping_mul(::core::mem::size_of::<::core::ffi::c_char>() as size_t),
                    (0 as size_t).wrapping_mul(::core::mem::size_of::<::core::ffi::c_char>() as size_t),
                )
            }) as *mut ::core::ffi::c_char;
            (*g).buff.buffsize = 0 as size_t;
        }
    }
}
unsafe extern "C" fn udata2finalize(mut g: *mut global_State) -> *mut GCObject {
    unsafe {
        let mut o: *mut GCObject = (*g).tobefnz;
        debug_assert!(
            (*o).gch.marked as ::core::ffi::c_int & (1 as ::core::ffi::c_int) << 3 as ::core::ffi::c_int != 0
        );
        lua_unlinkgcobject(&raw mut (*g).tobefnz, o);
        lua_linkgcobject(&raw mut (*g).allgc, o);
        (*o).gch.marked = ((*o).gch.marked as ::core::ffi::c_int
            & !((1 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int) as lu_byte as ::core::ffi::c_int)
            as lu_byte;
        debug_assert!(
            (*o).gch.marked as ::core::ffi::c_int & (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int == 0
        );
        if !((*g).gckind as ::core::ffi::c_int == 2 as ::core::ffi::c_int
            || (*g).gcstate as ::core::ffi::c_int <= 1 as ::core::ffi::c_int)
        {
            (*o).gch.marked = ((*o).gch.marked as ::core::ffi::c_int
                & !((1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int
                    | (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int
                    | ((1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int
                        | (1 as ::core::ffi::c_int) << 1 as ::core::ffi::c_int))
                | ((*g).currentwhite as ::core::ffi::c_int
                    & ((1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int
                        | (1 as ::core::ffi::c_int) << 1 as ::core::ffi::c_int)) as lu_byte
                    as ::core::ffi::c_int) as lu_byte;
        }
        return o;
    }
}
unsafe extern "C" fn dothecall(mut L: *mut lua_State, _ud: *mut ::core::ffi::c_void) {
    unsafe {
        luaD_call(
            L,
            (*L).top.offset(-(2 as ::core::ffi::c_int as isize)),
            0 as ::core::ffi::c_int,
            0 as ::core::ffi::c_int,
        );
    }
}
unsafe extern "C" fn GCTM(mut L: *mut lua_State, mut propagateerrors: ::core::ffi::c_int) {
    unsafe {
        let mut g: *mut global_State = (*L).l_G;
        let mut tm: *const TValue = ::core::ptr::null::<TValue>();
        let mut v: TValue = lua_TValue {
            value_: Value {
                gc: ::core::ptr::null_mut::<GCObject>(),
            },
            tt_: 0,
        };
        let mut io: *mut TValue = &raw mut v;
        let mut i_g: *mut GCObject = udata2finalize(g);
        (*io).value_.gc = i_g;
        (*io).tt_ =
            (*i_g).gch.tt as ::core::ffi::c_int | (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int;
        tm = luaT_gettmbyobj(L, &raw mut v, TM_GC);
        if !tm.is_null() && (*tm).tt_ & 0xf as ::core::ffi::c_int == 6 as ::core::ffi::c_int {
            let mut status: ::core::ffi::c_int = 0;
            let mut oldah: lu_byte = (*L).allowhook;
            let mut running: ::core::ffi::c_int = (*g).gcrunning as ::core::ffi::c_int;
            let mut gcblocked: ::core::ffi::c_int = (*g).gcblocked as ::core::ffi::c_int;
            (*L).allowhook = 0 as lu_byte;
            (*g).gcrunning = 0 as lu_byte;
            (*g).gcblocked = 1 as lu_byte;
            let mut io2: *const TValue = tm;
            let mut io1: *mut TValue = (*L).top as *mut TValue;
            (*io1).value_ = (*io2).value_;
            (*io1).tt_ = (*io2).tt_;
            if !((*io1).tt_ & (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int == 0 || {
                debug_assert!((*io1).tt_ & (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int != 0);
                (*io1).tt_ & 0x3f as ::core::ffi::c_int == (*(*io1).value_.gc).gch.tt as ::core::ffi::c_int
                    && {
                        debug_assert!((*io1).tt_ & (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int != 0);
                        ((*(*io1).value_.gc).gch.marked as ::core::ffi::c_int
                            ^ ((1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 1 as ::core::ffi::c_int))
                            & ((*(*L).l_G).currentwhite as ::core::ffi::c_int
                                ^ ((1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int
                                    | (1 as ::core::ffi::c_int) << 1 as ::core::ffi::c_int))
                            != 0
                    }
            }) {
                debug_assert!(0 as ::core::ffi::c_int != 0);
            }
            let mut io2_0: *const TValue = &raw mut v;
            let mut io1_0: *mut TValue = (*L).top.offset(1 as ::core::ffi::c_int as isize);
            (*io1_0).value_ = (*io2_0).value_;
            (*io1_0).tt_ = (*io2_0).tt_;
            if !((*io1_0).tt_ & (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int == 0 || {
                debug_assert!((*io1_0).tt_ & (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int != 0);
                (*io1_0).tt_ & 0x3f as ::core::ffi::c_int
                    == (*(*io1_0).value_.gc).gch.tt as ::core::ffi::c_int
                    && {
                        debug_assert!(
                            (*io1_0).tt_ & (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int != 0
                        );
                        ((*(*io1_0).value_.gc).gch.marked as ::core::ffi::c_int
                            ^ ((1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 1 as ::core::ffi::c_int))
                            & ((*(*L).l_G).currentwhite as ::core::ffi::c_int
                                ^ ((1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int
                                    | (1 as ::core::ffi::c_int) << 1 as ::core::ffi::c_int))
                            != 0
                    }
            }) {
                debug_assert!(0 as ::core::ffi::c_int != 0);
            }
            (*L).top = (*L).top.offset(2 as ::core::ffi::c_int as isize);
            status = luaD_pcall(
                L,
                Some(dothecall as unsafe extern "C" fn(*mut lua_State, *mut ::core::ffi::c_void) -> ()),
                ::core::ptr::null_mut::<::core::ffi::c_void>(),
                ((*L).top.offset(-(2 as ::core::ffi::c_int as isize)) as *mut ::core::ffi::c_char)
                    .offset_from((*L).stack as *mut ::core::ffi::c_char) as ptrdiff_t,
                0 as ptrdiff_t,
            );
            (*L).allowhook = oldah;
            debug_assert!((*g).gcrunning as ::core::ffi::c_int == 0 as ::core::ffi::c_int);
            debug_assert!((*g).gcblocked as ::core::ffi::c_int == 1 as ::core::ffi::c_int);
            (*g).gcblocked = gcblocked as lu_byte;
            (*g).gcrunning = running as lu_byte;
            if status != 0 as ::core::ffi::c_int && propagateerrors != 0 {
                if status == 2 as ::core::ffi::c_int {
                    let mut msg: *const ::core::ffi::c_char =
                        if (*(*L).top.offset(-(1 as ::core::ffi::c_int as isize))).tt_
                            & 0xf as ::core::ffi::c_int
                            == 4 as ::core::ffi::c_int
                        {
                            debug_assert!(
                                (*(*L).top.offset(-(1 as ::core::ffi::c_int as isize))).tt_
                                    & 0xf as ::core::ffi::c_int
                                    == 4 as ::core::ffi::c_int
                            );
                            (&raw mut (*(*(*L).top.offset(-(1 as ::core::ffi::c_int as isize))).value_.gc).ts)
                                .offset(1 as ::core::ffi::c_int as isize)
                                as *const ::core::ffi::c_char
                        } else {
                            b"no message\0".as_ptr() as *const ::core::ffi::c_char
                        };
                    crate::lobject::luaO_pushfstring(
                        L,
                        b"error in __gc metamethod (%s)\0".as_ptr() as *const ::core::ffi::c_char,
                        &[crate::fmtargs::LuaFmtArg::Str(msg as *const ::core::ffi::c_char)],
                    );
                    status = 5 as ::core::ffi::c_int;
                }
                luaD_throw(L, status);
            }
        }
    }
}
unsafe extern "C" fn separatetobefnz(mut L: *mut lua_State, mut all: ::core::ffi::c_int) {
    unsafe {
        let mut g: *mut global_State = (*L).l_G;
        let mut t: *mut GCObject = (*g).finobj;
        let mut p: *mut *mut GCObject = &raw mut t;
        let mut curr: *mut GCObject = ::core::ptr::null_mut::<GCObject>();
        let mut last: *mut *mut GCObject = &raw mut (*g).tobefnz;
        if !(*last).is_null() {
            while !(**last).gch.next.is_null() {
                last = &raw mut (**last).gch.next;
            }
        }
        loop {
            curr = *p;
            if curr.is_null() {
                break;
            }
            debug_assert!(
                (*curr).gch.marked as ::core::ffi::c_int
                    & (1 as ::core::ffi::c_int) << 3 as ::core::ffi::c_int
                    == 0
            );
            debug_assert!(
                (*curr).gch.marked as ::core::ffi::c_int
                    & (1 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int
                    != 0
            );
            if !(all != 0
                || (*curr).gch.marked as ::core::ffi::c_int
                    & ((1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int
                        | (1 as ::core::ffi::c_int) << 1 as ::core::ffi::c_int)
                    != 0)
            {
                p = &raw mut (*curr).gch.next;
            } else {
                (*curr).gch.marked = ((*curr).gch.marked as ::core::ffi::c_int
                    | (1 as ::core::ffi::c_int) << 3 as ::core::ffi::c_int)
                    as lu_byte;
                *p = (*curr).gch.next;
                lua_unlinkgcobject(&raw mut (*g).finobj, curr);
                if (*last).is_null() {
                    *last = curr;
                } else {
                    (**last).gch.next = curr;
                    (*curr).gch.previous = *last;
                    last = &raw mut (**last).gch.next;
                }
            }
        }
    }
}
#[no_mangle]
pub unsafe extern "C" fn luaC_checkfinalizer(
    mut L: *mut lua_State,
    mut o: *mut GCObject,
    mut mt: *mut Table,
) {
    unsafe {
        let mut g: *mut global_State = (*L).l_G;
        if (*o).gch.marked as ::core::ffi::c_int & (1 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int != 0
            || (*o).gch.marked as ::core::ffi::c_int & (1 as ::core::ffi::c_int) << 3 as ::core::ffi::c_int
                != 0
            || (if mt.is_null() {
                ::core::ptr::null::<TValue>()
            } else {
                if (*mt).flags as ::core::ffi::c_uint
                    & (1 as ::core::ffi::c_uint) << TM_GC as ::core::ffi::c_int
                    != 0
                {
                    ::core::ptr::null::<TValue>()
                } else {
                    luaT_gettm(mt, TM_GC, (*g).tmname[TM_GC as ::core::ffi::c_int as usize])
                }
            })
            .is_null()
        {
            return;
        } else {
            let mut ho: *mut GCheader = &raw mut (*o).gch;
            if (*g).sweepgc == &raw mut (*ho).next {
                debug_assert!(
                    2 as ::core::ffi::c_int <= (*g).gcstate as ::core::ffi::c_int
                        && (*g).gcstate as ::core::ffi::c_int <= 4 as ::core::ffi::c_int
                );
                (*g).sweepgc = sweeptolive(
                    L,
                    &raw mut (*g).allgc,
                    (*g).sweepgc,
                    ::core::ptr::null_mut::<::core::ffi::c_int>(),
                );
            }
            lua_unlinkgcobject(&raw mut (*g).allgc, o);
            lua_linkgcobject(&raw mut (*g).finobj, o);
            (*ho).marked = ((*ho).marked as ::core::ffi::c_int
                | (1 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int) as lu_byte;
            if !((*g).gckind as ::core::ffi::c_int == 2 as ::core::ffi::c_int
                || (*g).gcstate as ::core::ffi::c_int <= 1 as ::core::ffi::c_int)
            {
                (*o).gch.marked = ((*o).gch.marked as ::core::ffi::c_int
                    & !((1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int
                        | (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int
                        | ((1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int
                            | (1 as ::core::ffi::c_int) << 1 as ::core::ffi::c_int))
                    | ((*g).currentwhite as ::core::ffi::c_int
                        & ((1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int
                            | (1 as ::core::ffi::c_int) << 1 as ::core::ffi::c_int))
                        as lu_byte as ::core::ffi::c_int) as lu_byte;
            } else {
                (*o).gch.marked = ((*o).gch.marked as ::core::ffi::c_int
                    & !((1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int) as lu_byte
                        as ::core::ffi::c_int) as lu_byte;
            }
        };
    }
}
unsafe extern "C" fn entersweep(mut L: *mut lua_State) -> ::core::ffi::c_int {
    unsafe {
        let mut g: *mut global_State = (*L).l_G;
        let mut n: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
        (*g).gcstate = 2 as lu_byte;
        debug_assert!((*g).sweepgc.is_null() && (*g).sweepfin.is_null());
        (*g).sweepstrgc = 0 as ::core::ffi::c_int;
        let mut p: *mut GCObject = (*g).finobj;
        (*g).sweepfin = sweeptolive(L, &raw mut (*g).finobj, &raw mut p, &raw mut n);
        let mut p_0: *mut GCObject = (*g).allgc;
        (*g).sweepgc = sweeptolive(L, &raw mut (*g).allgc, &raw mut p_0, &raw mut n);
        return n;
    }
}
#[no_mangle]
pub unsafe extern "C" fn luaC_changemode(mut L: *mut lua_State, mut mode: ::core::ffi::c_int) {
    unsafe {
        let mut g: *mut global_State = (*L).l_G;
        if mode == (*g).gckind as ::core::ffi::c_int {
            return;
        }
        if mode == 2 as ::core::ffi::c_int {
            luaC_runtilstate(L, (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int);
            (*g).GCestimate = (*g).totalbytes.wrapping_add((*g).GCdebt as lu_mem);
            (*g).gckind = 2 as lu_byte;
        } else {
            (*g).gckind = 0 as lu_byte;
            entersweep(L);
            luaC_runtilstate(
                L,
                !((1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int
                    | (1 as ::core::ffi::c_int) << 3 as ::core::ffi::c_int
                    | (1 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int),
            );
        };
    }
}
unsafe extern "C" fn callallpendingfinalizers(
    mut L: *mut lua_State,
    mut propagateerrors: ::core::ffi::c_int,
) {
    unsafe {
        let mut g: *mut global_State = (*L).l_G;
        while !(*g).tobefnz.is_null() {
            (*(*g).tobefnz).gch.marked = ((*(*g).tobefnz).gch.marked as ::core::ffi::c_int
                & !((1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int) as lu_byte as ::core::ffi::c_int)
                as lu_byte;
            GCTM(L, propagateerrors);
        }
    }
}
#[no_mangle]
pub unsafe extern "C" fn luaC_freeallobjects(mut L: *mut lua_State) {
    unsafe {
        let mut g: *mut global_State = (*L).l_G;
        let mut i: ::core::ffi::c_int = 0;
        separatetobefnz(L, 1 as ::core::ffi::c_int);
        debug_assert!((*g).finobj.is_null());
        callallpendingfinalizers(L, 0 as ::core::ffi::c_int);
        (*g).currentwhite = ((1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int
            | (1 as ::core::ffi::c_int) << 1 as ::core::ffi::c_int) as lu_byte;
        (*g).gckind = 0 as lu_byte;
        sweepwholelist(L, &raw mut (*g).finobj);
        sweepwholelist(L, &raw mut (*g).allgc);
        i = 0 as ::core::ffi::c_int;
        while i < (*g).strt.size {
            sweepwholelist(L, (*g).strt.hash.offset(i as isize) as *mut *mut GCObject);
            i += 1;
        }
        debug_assert!((*g).strt.nuse == 0 as lu_int32);
    }
}
unsafe extern "C" fn atomic(mut L: *mut lua_State) -> l_mem {
    unsafe {
        let mut g: *mut global_State = (*L).l_G;
        let mut work: l_mem = -((*g).GCmemtrav as l_mem);
        let mut origweak: *mut GCObject = ::core::ptr::null_mut::<GCObject>();
        let mut origall: *mut GCObject = ::core::ptr::null_mut::<GCObject>();
        debug_assert!(
            (*((*g).mainthread as *mut GCObject)).gch.marked as ::core::ffi::c_int
                & ((1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int
                    | (1 as ::core::ffi::c_int) << 1 as ::core::ffi::c_int)
                == 0
        );
        if !L.is_null()
            && (*(L as *mut GCObject)).gch.marked as ::core::ffi::c_int
                & ((1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int
                    | (1 as ::core::ffi::c_int) << 1 as ::core::ffi::c_int)
                != 0
        {
            reallymarkobject(g, L as *mut GCObject);
        }
        if !((*g).l_registry.tt_ & (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int == 0 || {
            debug_assert!((*g).l_registry.tt_ & (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int != 0);
            (*g).l_registry.tt_ & 0x3f as ::core::ffi::c_int
                == (*(*g).l_registry.value_.gc).gch.tt as ::core::ffi::c_int
        }) {
            debug_assert!(0 as ::core::ffi::c_int != 0);
        }
        if (*g).l_registry.tt_ & (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int != 0 && {
            debug_assert!((*g).l_registry.tt_ & (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int != 0);
            (*(*g).l_registry.value_.gc).gch.marked as ::core::ffi::c_int
                & ((1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int
                    | (1 as ::core::ffi::c_int) << 1 as ::core::ffi::c_int)
                != 0
        } {
            debug_assert!((*g).l_registry.tt_ & (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int != 0);
            reallymarkobject(g, (*g).l_registry.value_.gc);
        }
        markmt(g);
        remarkupvals(g);
        propagateall(g);
        work = (work as lu_mem).wrapping_add((*g).GCmemtrav) as l_mem as l_mem;
        retraversegrays(g);
        work = (work as lu_mem).wrapping_sub((*g).GCmemtrav) as l_mem as l_mem;
        convergeephemerons(g);
        clearvalues(g, (*g).weak, ::core::ptr::null_mut::<GCObject>());
        clearvalues(g, (*g).allweak, ::core::ptr::null_mut::<GCObject>());
        origweak = (*g).weak;
        origall = (*g).allweak;
        work = (work as lu_mem).wrapping_add((*g).GCmemtrav) as l_mem as l_mem;
        separatetobefnz(L, 0 as ::core::ffi::c_int);
        markbeingfnz(g);
        propagateall(g);
        work = (work as lu_mem).wrapping_sub((*g).GCmemtrav) as l_mem as l_mem;
        convergeephemerons(g);
        clearkeys(g, (*g).ephemeron, ::core::ptr::null_mut::<GCObject>());
        clearkeys(g, (*g).allweak, ::core::ptr::null_mut::<GCObject>());
        clearvalues(g, (*g).weak, origweak);
        clearvalues(g, (*g).allweak, origall);
        (*g).currentwhite = ((*g).currentwhite as ::core::ffi::c_int
            ^ ((1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int
                | (1 as ::core::ffi::c_int) << 1 as ::core::ffi::c_int))
            as lu_byte;
        work = (work as lu_mem).wrapping_add((*g).GCmemtrav) as l_mem as l_mem;
        return work;
    }
}
unsafe extern "C" fn singlestep(mut L: *mut lua_State) -> lu_mem {
    unsafe {
        let mut g: *mut global_State = (*L).l_G;
        match (*g).gcstate as ::core::ffi::c_int {
            5 => {
                (*g).GCmemtrav = 0 as lu_mem;
                if !((*g).gckind as ::core::ffi::c_int == 2 as ::core::ffi::c_int) {
                    markroot(g);
                }
                debug_assert!(
                    (*((*g).mainthread as *mut GCObject)).gch.marked as ::core::ffi::c_int
                        & ((1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int
                            | (1 as ::core::ffi::c_int) << 1 as ::core::ffi::c_int)
                        == 0
                        && {
                            debug_assert!(
                                (*g).l_registry.tt_ & (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int
                                    != 0
                            );
                            (*(*g).l_registry.value_.gc).gch.marked as ::core::ffi::c_int
                                & ((1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int
                                    | (1 as ::core::ffi::c_int) << 1 as ::core::ffi::c_int)
                                == 0
                        }
                );
                (*g).gcstate = 0 as lu_byte;
                return (*g).GCmemtrav;
            }
            0 => {
                if !(*g).gray.is_null() {
                    let mut oldtrav: lu_mem = (*g).GCmemtrav;
                    propagatemark(g);
                    return (*g).GCmemtrav.wrapping_sub(oldtrav);
                } else {
                    let mut work: lu_mem = 0;
                    let mut sw: ::core::ffi::c_int = 0;
                    (*g).gcstate = 1 as lu_byte;
                    (*g).GCestimate = (*g).GCmemtrav;
                    work = atomic(L) as lu_mem;
                    (*g).GCestimate = (*g).GCestimate.wrapping_add(work);
                    sw = entersweep(L);
                    return work.wrapping_add(
                        (sw as lu_mem).wrapping_mul(
                            (::core::mem::size_of::<TString>() as lu_mem)
                                .wrapping_add(4 as lu_mem)
                                .wrapping_div(4 as lu_mem),
                        ),
                    );
                }
            }
            2 => {
                let mut i: ::core::ffi::c_int = 0;
                i = 0 as ::core::ffi::c_int;
                while i
                    < ((100 as usize).wrapping_mul(::core::mem::size_of::<TString>() as usize)
                        as ::core::ffi::c_int as usize)
                        .wrapping_div(
                            (::core::mem::size_of::<TString>() as usize)
                                .wrapping_add(4 as usize)
                                .wrapping_div(4 as usize),
                        )
                        .wrapping_div(4 as usize) as ::core::ffi::c_int
                    && (*g).sweepstrgc + i < (*g).strt.size
                {
                    sweepwholelist(
                        L,
                        (*g).strt.hash.offset(((*g).sweepstrgc + i) as isize) as *mut *mut GCObject,
                    );
                    i += 1;
                }
                (*g).sweepstrgc += i;
                if (*g).sweepstrgc >= (*g).strt.size {
                    (*g).gcstate = 3 as lu_byte;
                }
                return (i as lu_mem).wrapping_mul(
                    (::core::mem::size_of::<TString>() as lu_mem)
                        .wrapping_add(4 as lu_mem)
                        .wrapping_div(4 as lu_mem),
                );
            }
            3 => {
                if !(*g).sweepfin.is_null() {
                    (*g).sweepfin = sweeplist(
                        L,
                        &raw mut (*g).finobj,
                        (*g).sweepfin,
                        ((100 as usize).wrapping_mul(::core::mem::size_of::<TString>() as usize)
                            as ::core::ffi::c_int as usize)
                            .wrapping_div(
                                (::core::mem::size_of::<TString>() as usize)
                                    .wrapping_add(4 as usize)
                                    .wrapping_div(4 as usize),
                            )
                            .wrapping_div(4 as usize) as ::core::ffi::c_int as lu_mem,
                    );
                    return (((100 as usize).wrapping_mul(::core::mem::size_of::<TString>() as usize)
                        as ::core::ffi::c_int as usize)
                        .wrapping_div(
                            (::core::mem::size_of::<TString>() as usize)
                                .wrapping_add(4 as usize)
                                .wrapping_div(4 as usize),
                        )
                        .wrapping_div(4 as usize) as ::core::ffi::c_int
                        as lu_mem)
                        .wrapping_mul(
                            (::core::mem::size_of::<TString>() as lu_mem)
                                .wrapping_add(4 as lu_mem)
                                .wrapping_div(4 as lu_mem),
                        );
                } else {
                    (*g).gcstate = 4 as lu_byte;
                    return 0 as lu_mem;
                }
            }
            4 => {
                if !(*g).sweepgc.is_null() {
                    (*g).sweepgc = sweeplist(
                        L,
                        &raw mut (*g).allgc,
                        (*g).sweepgc,
                        ((100 as usize).wrapping_mul(::core::mem::size_of::<TString>() as usize)
                            as ::core::ffi::c_int as usize)
                            .wrapping_div(
                                (::core::mem::size_of::<TString>() as usize)
                                    .wrapping_add(4 as usize)
                                    .wrapping_div(4 as usize),
                            )
                            .wrapping_div(4 as usize) as ::core::ffi::c_int as lu_mem,
                    );
                    return (((100 as usize).wrapping_mul(::core::mem::size_of::<TString>() as usize)
                        as ::core::ffi::c_int as usize)
                        .wrapping_div(
                            (::core::mem::size_of::<TString>() as usize)
                                .wrapping_add(4 as usize)
                                .wrapping_div(4 as usize),
                        )
                        .wrapping_div(4 as usize) as ::core::ffi::c_int
                        as lu_mem)
                        .wrapping_mul(
                            (::core::mem::size_of::<TString>() as lu_mem)
                                .wrapping_add(4 as lu_mem)
                                .wrapping_div(4 as lu_mem),
                        );
                } else {
                    let mut mt1: *mut GCObject = (*g).mainthread as *mut GCObject;
                    let mut mt2: *mut GCObject = (*g).mainthread as *mut GCObject;
                    sweeplist(L, &raw mut mt1, &raw mut mt2, 1 as lu_mem);
                    checkSizes(L);
                    (*g).gcstate = 5 as lu_byte;
                    return (::core::mem::size_of::<TString>() as lu_mem)
                        .wrapping_add(4 as lu_mem)
                        .wrapping_div(4 as lu_mem);
                }
            }
            _ => {
                debug_assert!(0 as ::core::ffi::c_int != 0);
                return 0 as lu_mem;
            }
        };
    }
}
#[no_mangle]
pub unsafe extern "C" fn luaC_runtilstate(mut L: *mut lua_State, mut statesmask: ::core::ffi::c_int) {
    unsafe {
        let mut g: *mut global_State = (*L).l_G;
        while statesmask & (1 as ::core::ffi::c_int) << (*g).gcstate as ::core::ffi::c_int == 0 {
            singlestep(L);
        }
    }
}
unsafe extern "C" fn generationalcollection(mut L: *mut lua_State) {
    unsafe {
        let mut g: *mut global_State = (*L).l_G;
        if (*g).GCestimate == 0 as lu_mem {
            luaC_fullgc(L, 0 as ::core::ffi::c_int);
            (*g).GCestimate = (*g).totalbytes.wrapping_add((*g).GCdebt as lu_mem);
        } else {
            let mut estimate: lu_mem = (*g).GCestimate;
            luaC_runtilstate(L, !((1 as ::core::ffi::c_int) << 5 as ::core::ffi::c_int));
            luaC_runtilstate(L, (1 as ::core::ffi::c_int) << 5 as ::core::ffi::c_int);
            if (*g).totalbytes.wrapping_add((*g).GCdebt as lu_mem)
                > estimate
                    .wrapping_div(100 as lu_mem)
                    .wrapping_mul((*g).gcmajorinc as lu_mem)
            {
                (*g).GCestimate = 0 as lu_mem;
            }
        }
        luaE_setdebt(
            g,
            -((*g)
                .totalbytes
                .wrapping_add((*g).GCdebt as lu_mem)
                .wrapping_div(200 as lu_mem) as l_mem)
                * (*g).gcpause as l_mem,
        );
    }
}
unsafe extern "C" fn incstep(mut L: *mut lua_State) {
    unsafe {
        let mut g: *mut global_State = (*L).l_G;
        let mut debt: l_mem = (*g).GCdebt;
        let mut stepmul: ::core::ffi::c_int = (*g).gcstepmul;
        if stepmul < 40 as ::core::ffi::c_int {
            stepmul = 40 as ::core::ffi::c_int;
        }
        debt = debt / 200 as l_mem + 1 as l_mem;
        debt = if debt
            < ((!(0 as ::core::ffi::c_int as lu_mem)).wrapping_sub(2 as lu_mem) >> 1 as ::core::ffi::c_int)
                .wrapping_sub(2 as lu_mem) as l_mem
                / stepmul as l_mem
        {
            debt * stepmul as l_mem
        } else {
            ((!(0 as ::core::ffi::c_int as lu_mem)).wrapping_sub(2 as lu_mem) >> 1 as ::core::ffi::c_int)
                .wrapping_sub(2 as lu_mem) as l_mem
        };
        loop {
            let mut work: lu_mem = singlestep(L);
            debt = (debt as lu_mem).wrapping_sub(work) as l_mem as l_mem;
            if !(debt
                > -((100 as usize).wrapping_mul(::core::mem::size_of::<TString>() as usize)
                    as ::core::ffi::c_int) as l_mem
                && (*g).gcstate as ::core::ffi::c_int != 5 as ::core::ffi::c_int)
            {
                break;
            }
        }
        if (*g).gcstate as ::core::ffi::c_int == 5 as ::core::ffi::c_int {
            debt = -((*g).GCestimate.wrapping_div(200 as lu_mem) as l_mem) * (*g).gcpause as l_mem;
        } else {
            debt = debt / stepmul as l_mem * 200 as l_mem;
        }
        luaE_setdebt(g, debt);
    }
}
#[no_mangle]
pub unsafe extern "C" fn luaC_forcestep(mut L: *mut lua_State) {
    unsafe {
        let mut g: *mut global_State = (*L).l_G;
        let mut i: ::core::ffi::c_int = 0;
        if (*g).gckind as ::core::ffi::c_int == 2 as ::core::ffi::c_int {
            generationalcollection(L);
        } else {
            incstep(L);
        }
        i = 0 as ::core::ffi::c_int;
        while !(*g).tobefnz.is_null()
            && (i < 4 as ::core::ffi::c_int || (*g).gcstate as ::core::ffi::c_int == 5 as ::core::ffi::c_int)
        {
            GCTM(L, 1 as ::core::ffi::c_int);
            i += 1;
        }
    }
}
#[no_mangle]
pub unsafe extern "C" fn luaC_step(mut L: *mut lua_State) {
    unsafe {
        let mut g: *mut global_State = (*L).l_G;
        if (*g).gcrunning as ::core::ffi::c_int != 0 && (*g).gcblocked == 0 {
            luaC_forcestep(L);
        } else {
            luaE_setdebt(
                g,
                -((100 as usize).wrapping_mul(::core::mem::size_of::<TString>() as usize)
                    as ::core::ffi::c_int) as l_mem,
            );
        };
    }
}
#[no_mangle]
pub unsafe extern "C" fn luaC_fullgc(mut L: *mut lua_State, mut isemergency: ::core::ffi::c_int) {
    unsafe {
        let mut g: *mut global_State = (*L).l_G;
        let mut origkind: ::core::ffi::c_int = (*g).gckind as ::core::ffi::c_int;
        let mut someblack: ::core::ffi::c_int = ((*g).gckind as ::core::ffi::c_int == 2 as ::core::ffi::c_int
            || (*g).gcstate as ::core::ffi::c_int <= 1 as ::core::ffi::c_int)
            as ::core::ffi::c_int;
        debug_assert!(origkind != 1 as ::core::ffi::c_int);
        if isemergency != 0 {
            (*g).gckind = 1 as lu_byte;
        } else {
            (*g).gckind = 0 as lu_byte;
            callallpendingfinalizers(L, 1 as ::core::ffi::c_int);
        }
        if someblack != 0 {
            entersweep(L);
        }
        luaC_runtilstate(L, (1 as ::core::ffi::c_int) << 5 as ::core::ffi::c_int);
        luaC_runtilstate(L, !((1 as ::core::ffi::c_int) << 5 as ::core::ffi::c_int));
        luaC_runtilstate(L, (1 as ::core::ffi::c_int) << 5 as ::core::ffi::c_int);
        if origkind == 2 as ::core::ffi::c_int {
            luaC_runtilstate(L, (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int);
        }
        (*g).gckind = origkind as lu_byte;
        luaE_setdebt(
            g,
            -((*g)
                .totalbytes
                .wrapping_add((*g).GCdebt as lu_mem)
                .wrapping_div(200 as lu_mem) as l_mem)
                * (*g).gcpause as l_mem,
        );
        if isemergency == 0 {
            callallpendingfinalizers(L, 1 as ::core::ffi::c_int);
        }
    }
}
