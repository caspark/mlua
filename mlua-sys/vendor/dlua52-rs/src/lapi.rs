pub use crate::ffi::c::{__builtin_va_list, __va_list_tag, va_list};
use crate::ffi::c::{floor, pow, strlen};
use crate::ffi::lua_core::{
    luaC_barrier_, luaC_barrierback_, luaC_changemode, luaC_checkfinalizer, luaC_forcestep, luaC_fullgc,
    luaC_step, luaD_call, luaD_growstack, luaD_pcall, luaD_protectedparser, luaD_rawrunprotected,
    luaE_setdebt, luaF_newCclosure, luaG_errormsg, luaH_get, luaH_getint, luaH_getn, luaH_new, luaH_next,
    luaH_resize, luaH_set, luaH_setint, luaH_size, luaO_arith, luaS_new, luaS_newlstr, luaS_newudata,
    luaU_dump, luaV_arith, luaV_concat, luaV_equalobj_, luaV_gettable, luaV_lessequal, luaV_lessthan,
    luaV_objlen, luaV_settable, luaV_tonumber, luaV_tostring, luaZ_init,
};
use crate::ffi::lua_statics::{luaO_nilobject_, luaT_typenames_};
pub use crate::ldo::{
    global_State, l_mem, lu_byte, lu_int32, lu_mem, lua_Alloc, lua_CFunction, lua_Debug, lua_Hook,
    lua_Number, lua_Reader, lua_State, lua_TValue, lua_longjmp, ptrdiff_t, size_t, stringtable, CClosure,
    CallInfo, CallInfoC, CallInfoLua, CallInfoUnion, Closure, GCObject, GCheader, Instruction, LClosure,
    L_Umaxalign, LocVar, Mbuffer, Node, Pfunc, Proto, StkId, TKey, TKeyNodeKey, TString, TStringHeader,
    TValue, Table, Udata, UdataHeader, UpVal, UpValOpen, UpValUnion, Upvaldesc, Value, Zio, TMS, ZIO,
};
pub use crate::lua_types::{lua_Integer, lua_Unsigned, lua_Writer};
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
#[derive(Copy, Clone)]
#[repr(C)]
pub struct CallS {
    pub func: StkId,
    pub nresults: ::core::ffi::c_int,
}
#[no_mangle]
pub static mut lua_ident: [::core::ffi::c_char; 129] = unsafe {
    ::core::mem::transmute::<
        [u8; 129],
        [::core::ffi::c_char; 129],
    >(
        *b"$LuaVersion: Lua 5.2.1  Copyright (C) 1994-2012 Lua.org, PUC-Rio $$LuaAuthors: R. Ierusalimschy, L. H. de Figueiredo, W. Celes $\0",
    )
};
#[no_mangle]
pub unsafe extern "C" fn lua_isvalidIndex(
    mut L: *mut lua_State,
    mut idx: ::core::ffi::c_int,
) -> ::core::ffi::c_int {
    unsafe {
        let mut ci: *mut CallInfo = (*L).ci;
        if idx > 0 as ::core::ffi::c_int {
            if idx as ::core::ffi::c_long
                <= (*ci)
                    .top
                    .offset_from((*ci).func.offset(1 as ::core::ffi::c_int as isize))
                    as ::core::ffi::c_long
            {
                return 1 as ::core::ffi::c_int;
            }
            return 0 as ::core::ffi::c_int;
        }
        if idx > -(1000000 as ::core::ffi::c_int) - 1000 as ::core::ffi::c_int {
            if idx != 0 as ::core::ffi::c_int
                && -idx as ::core::ffi::c_long
                    <= (*L)
                        .top
                        .offset_from((*ci).func.offset(1 as ::core::ffi::c_int as isize))
                        as ::core::ffi::c_long
            {
                return 1 as ::core::ffi::c_int;
            }
            return 0 as ::core::ffi::c_int;
        }
        if idx == -(1000000 as ::core::ffi::c_int) - 1000 as ::core::ffi::c_int {
            return 1 as ::core::ffi::c_int;
        }
        if -(1000000 as ::core::ffi::c_int) - 1000 as ::core::ffi::c_int - idx
            <= 127 as ::core::ffi::c_int * 2 as ::core::ffi::c_int
                + 1 as ::core::ffi::c_int
                + 1 as ::core::ffi::c_int
        {
            return 1 as ::core::ffi::c_int;
        }
        return 0 as ::core::ffi::c_int;
    }
}
#[no_mangle]
pub unsafe extern "C" fn index2addr(mut L: *mut lua_State, mut idx: ::core::ffi::c_int) -> *mut TValue {
    unsafe {
        let mut ci: *mut CallInfo = (*L).ci;
        if idx > 0 as ::core::ffi::c_int {
            let mut o: *mut TValue = (*ci).func.offset(idx as isize);
            debug_assert!(
                idx as ::core::ffi::c_long
                    <= (*ci)
                        .top
                        .offset_from((*ci).func.offset(1 as ::core::ffi::c_int as isize))
                        as ::core::ffi::c_long
            );
            if o >= (*L).top {
                return &raw const luaO_nilobject_ as *mut TValue;
            } else {
                return o;
            }
        } else if idx > -(1000000 as ::core::ffi::c_int) - 1000 as ::core::ffi::c_int {
            debug_assert!(
                idx != 0 as ::core::ffi::c_int
                    && -idx as ::core::ffi::c_long
                        <= (*L)
                            .top
                            .offset_from((*ci).func.offset(1 as ::core::ffi::c_int as isize))
                            as ::core::ffi::c_long
            );
            return (*L).top.offset(idx as isize);
        } else if idx == -(1000000 as ::core::ffi::c_int) - 1000 as ::core::ffi::c_int {
            return &raw mut (*(*L).l_G).l_registry;
        } else {
            idx = -(1000000 as ::core::ffi::c_int) - 1000 as ::core::ffi::c_int - idx;
            debug_assert!(
                idx <= 127 as ::core::ffi::c_int * 2 as ::core::ffi::c_int
                    + 1 as ::core::ffi::c_int
                    + 1 as ::core::ffi::c_int
            );
            if (*(*ci).func).tt_
                == 6 as ::core::ffi::c_int | (1 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int
            {
                return &raw const luaO_nilobject_ as *mut TValue;
            } else {
                debug_assert!(
                    (*(*ci).func).tt_
                        == 6 as ::core::ffi::c_int
                            | (2 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int
                            | (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int
                );
                let mut func: *mut CClosure = &raw mut (*(*(*ci).func).value_.gc).cl.c;
                return if idx <= (*func).nupvalues as ::core::ffi::c_int {
                    (&raw mut (*func).upvalue as *mut TValue).offset((idx - 1 as ::core::ffi::c_int) as isize)
                        as *mut TValue
                } else {
                    &raw const luaO_nilobject_ as *mut TValue
                };
            }
        };
    }
}
unsafe extern "C" fn growstack(mut L: *mut lua_State, mut ud: *mut ::core::ffi::c_void) {
    unsafe {
        let mut size: ::core::ffi::c_int = *(ud as *mut ::core::ffi::c_int);
        luaD_growstack(L, size);
    }
}
unsafe extern "C" fn checkstack_locked(
    mut L: *mut lua_State,
    mut size: ::core::ffi::c_int,
) -> ::core::ffi::c_int {
    unsafe {
        let mut callInfo: *mut CallInfo = (*L).ci;
        let mut res: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
        if (*L).stack_last.offset_from((*L).top) as ::core::ffi::c_long > size as ::core::ffi::c_long {
            res = 1 as ::core::ffi::c_int;
        } else {
            let mut inuse: ::core::ffi::c_int = (*L).top.offset_from((*L).stack) as ::core::ffi::c_long
                as ::core::ffi::c_int
                + 5 as ::core::ffi::c_int;
            if inuse > 1000000 as ::core::ffi::c_int - size {
                res = 0 as ::core::ffi::c_int;
            } else {
                res = (luaD_rawrunprotected(
                    L,
                    Some(growstack as unsafe extern "C" fn(*mut lua_State, *mut ::core::ffi::c_void) -> ()),
                    &raw mut size as *mut ::core::ffi::c_void,
                ) == 0 as ::core::ffi::c_int) as ::core::ffi::c_int;
            }
        }
        if res != 0 && (*callInfo).top < (*L).top.offset(size as isize) {
            (*callInfo).top = (*L).top.offset(size as isize);
        }
        return res;
    }
}
#[no_mangle]
pub unsafe extern "C" fn lua_checkstack(
    mut L: *mut lua_State,
    mut size: ::core::ffi::c_int,
) -> ::core::ffi::c_int {
    unsafe {
        let mut res: ::core::ffi::c_int = checkstack_locked(L, size);
        return res;
    }
}
#[no_mangle]
pub unsafe extern "C" fn lua_xmove(
    mut from: *mut lua_State,
    mut to: *mut lua_State,
    mut n: ::core::ffi::c_int,
) {
    unsafe {
        let mut i: ::core::ffi::c_int = 0;
        if from == to {
            return;
        }
        debug_assert!(
            (n as ::core::ffi::c_long) < (*from).top.offset_from((*(*from).ci).func) as ::core::ffi::c_long
        );
        debug_assert!((*from).l_G == (*to).l_G);
        debug_assert!(
            (*(*to).ci).top.offset_from((*to).top) as ::core::ffi::c_long >= n as ::core::ffi::c_long
        );
        (*from).top = (*from).top.offset(-(n as isize));
        i = 0 as ::core::ffi::c_int;
        while i < n {
            let mut io2: *const TValue = (*from).top.offset(i as isize) as *const TValue;
            let c2rust_fresh1 = (*to).top;
            (*to).top = (*to).top.offset(1);
            let mut io1: *mut TValue = c2rust_fresh1;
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
                            & ((*(*to).l_G).currentwhite as ::core::ffi::c_int
                                ^ ((1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int
                                    | (1 as ::core::ffi::c_int) << 1 as ::core::ffi::c_int))
                            != 0
                    }
            }) {
                debug_assert!(0 as ::core::ffi::c_int != 0);
            }
            i += 1;
        }
    }
}
#[no_mangle]
pub unsafe extern "C" fn lua_atpanic(mut L: *mut lua_State, mut panicf: lua_CFunction) -> lua_CFunction {
    unsafe {
        let mut old: lua_CFunction = None;
        old = (*(*L).l_G).panic;
        (*(*L).l_G).panic = panicf;
        return old;
    }
}
#[no_mangle]
pub unsafe extern "C" fn lua_version(mut L: *mut lua_State) -> *const lua_Number {
    unsafe {
        static mut version: lua_Number = 502 as ::core::ffi::c_int as lua_Number;
        if L.is_null() {
            return &raw const version;
        } else {
            return (*(*L).l_G).version;
        };
    }
}
#[no_mangle]
pub unsafe extern "C" fn lua_absindex(
    mut L: *mut lua_State,
    mut idx: ::core::ffi::c_int,
) -> ::core::ffi::c_int {
    unsafe {
        return if idx > 0 as ::core::ffi::c_int
            || idx <= -(1000000 as ::core::ffi::c_int) - 1000 as ::core::ffi::c_int
        {
            idx
        } else {
            ((*L).top.offset_from((*(*L).ci).func) as ::core::ffi::c_long + idx as ::core::ffi::c_long)
                as ::core::ffi::c_int
        };
    }
}
#[no_mangle]
pub unsafe extern "C" fn lua_gettop(mut L: *mut lua_State) -> ::core::ffi::c_int {
    unsafe {
        return (*L)
            .top
            .offset_from((*(*L).ci).func.offset(1 as ::core::ffi::c_int as isize))
            as ::core::ffi::c_long as ::core::ffi::c_int;
    }
}
#[no_mangle]
pub unsafe extern "C" fn lua_settop(mut L: *mut lua_State, mut idx: ::core::ffi::c_int) {
    unsafe {
        let mut func: StkId = (*(*L).ci).func;
        if idx >= 0 as ::core::ffi::c_int {
            debug_assert!(
                idx as ::core::ffi::c_long
                    <= (*L)
                        .stack_last
                        .offset_from(func.offset(1 as ::core::ffi::c_int as isize))
                        as ::core::ffi::c_long
            );
            while (*L).top < func.offset(1 as ::core::ffi::c_int as isize).offset(idx as isize) {
                let c2rust_fresh0 = (*L).top;
                (*L).top = (*L).top.offset(1);
                (*c2rust_fresh0).tt_ = 0 as ::core::ffi::c_int;
            }
            (*L).top = func.offset(1 as ::core::ffi::c_int as isize).offset(idx as isize);
        } else {
            debug_assert!(
                -(idx + 1 as ::core::ffi::c_int) as ::core::ffi::c_long
                    <= (*L)
                        .top
                        .offset_from(func.offset(1 as ::core::ffi::c_int as isize))
                        as ::core::ffi::c_long
            );
            (*L).top = (*L).top.offset((idx + 1 as ::core::ffi::c_int) as isize);
        };
    }
}
#[no_mangle]
pub unsafe extern "C" fn lua_remove(mut L: *mut lua_State, mut idx: ::core::ffi::c_int) {
    unsafe {
        let mut p: StkId = ::core::ptr::null_mut::<TValue>();
        p = index2addr(L, idx) as StkId;
        debug_assert!(p != &raw const luaO_nilobject_ as StkId);
        loop {
            p = p.offset(1);
            if !(p < (*L).top) {
                break;
            }
            let mut io2: *const TValue = p as *const TValue;
            let mut io1: *mut TValue = p.offset(-(1 as ::core::ffi::c_int as isize));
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
        }
        (*L).top = (*L).top.offset(-1);
    }
}
#[no_mangle]
pub unsafe extern "C" fn lua_insert(mut L: *mut lua_State, mut idx: ::core::ffi::c_int) {
    unsafe {
        let mut p: StkId = ::core::ptr::null_mut::<TValue>();
        let mut q: StkId = ::core::ptr::null_mut::<TValue>();
        p = index2addr(L, idx) as StkId;
        debug_assert!(p != &raw const luaO_nilobject_ as StkId);
        q = (*L).top;
        while q > p {
            let mut io2: *const TValue = q.offset(-(1 as ::core::ffi::c_int as isize)) as *const TValue;
            let mut io1: *mut TValue = q as *mut TValue;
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
            q = q.offset(-1);
        }
        let mut io2_0: *const TValue = (*L).top as *const TValue;
        let mut io1_0: *mut TValue = p as *mut TValue;
        (*io1_0).value_ = (*io2_0).value_;
        (*io1_0).tt_ = (*io2_0).tt_;
        if !((*io1_0).tt_ & (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int == 0 || {
            debug_assert!((*io1_0).tt_ & (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int != 0);
            (*io1_0).tt_ & 0x3f as ::core::ffi::c_int == (*(*io1_0).value_.gc).gch.tt as ::core::ffi::c_int
                && {
                    debug_assert!((*io1_0).tt_ & (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int != 0);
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
    }
}
unsafe extern "C" fn moveto(mut L: *mut lua_State, mut fr: *mut TValue, mut idx: ::core::ffi::c_int) {
    unsafe {
        let mut to: *mut TValue = index2addr(L, idx);
        debug_assert!(to != &raw const luaO_nilobject_ as *mut TValue);
        let mut io2: *const TValue = fr;
        let mut io1: *mut TValue = to;
        (*io1).value_ = (*io2).value_;
        (*io1).tt_ = (*io2).tt_;
        if !((*io1).tt_ & (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int == 0 || {
            debug_assert!((*io1).tt_ & (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int != 0);
            (*io1).tt_ & 0x3f as ::core::ffi::c_int == (*(*io1).value_.gc).gch.tt as ::core::ffi::c_int && {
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
        if idx < -(1000000 as ::core::ffi::c_int) - 1000 as ::core::ffi::c_int {
            if (*fr).tt_ & (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int != 0
                && {
                    debug_assert!((*fr).tt_ & (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int != 0);
                    (*(*fr).value_.gc).gch.marked as ::core::ffi::c_int
                        & ((1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int
                            | (1 as ::core::ffi::c_int) << 1 as ::core::ffi::c_int)
                        != 0
                }
                && {
                    debug_assert!(
                        (*(*(*L).ci).func).tt_
                            == 6 as ::core::ffi::c_int
                                | (2 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int
                    );
                    (*(&raw mut (*(*(*(*L).ci).func).value_.gc).cl.c as *mut GCObject))
                        .gch
                        .marked as ::core::ffi::c_int
                        & (1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int
                        != 0
                }
            {
                debug_assert!(
                    (*(*(*L).ci).func).tt_
                        == 6 as ::core::ffi::c_int
                            | (2 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int
                            | (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int
                );
                debug_assert!((*fr).tt_ & (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int != 0);
                luaC_barrier_(
                    L,
                    &raw mut (*(*(*(*L).ci).func).value_.gc).cl.c as *mut GCObject,
                    (*fr).value_.gc,
                );
            }
        }
    }
}
#[no_mangle]
pub unsafe extern "C" fn lua_replace(mut L: *mut lua_State, mut idx: ::core::ffi::c_int) {
    unsafe {
        debug_assert!(
            (1 as ::core::ffi::c_long) < (*L).top.offset_from((*(*L).ci).func) as ::core::ffi::c_long
        );
        moveto(L, (*L).top.offset(-(1 as ::core::ffi::c_int as isize)), idx);
        (*L).top = (*L).top.offset(-1);
    }
}
#[no_mangle]
pub unsafe extern "C" fn lua_copy(
    mut L: *mut lua_State,
    mut fromidx: ::core::ffi::c_int,
    mut toidx: ::core::ffi::c_int,
) {
    unsafe {
        let mut fr: *mut TValue = ::core::ptr::null_mut::<TValue>();
        fr = index2addr(L, fromidx);
        debug_assert!(fr != &raw const luaO_nilobject_ as *mut TValue);
        moveto(L, fr, toidx);
    }
}
#[no_mangle]
pub unsafe extern "C" fn lua_pushvalue(mut L: *mut lua_State, mut idx: ::core::ffi::c_int) {
    unsafe {
        checkstack_locked(L, 1 as ::core::ffi::c_int);
        let mut io2: *const TValue = index2addr(L, idx);
        let mut io1: *mut TValue = (*L).top as *mut TValue;
        (*io1).value_ = (*io2).value_;
        (*io1).tt_ = (*io2).tt_;
        if !((*io1).tt_ & (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int == 0 || {
            debug_assert!((*io1).tt_ & (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int != 0);
            (*io1).tt_ & 0x3f as ::core::ffi::c_int == (*(*io1).value_.gc).gch.tt as ::core::ffi::c_int && {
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
        (*L).top = (*L).top.offset(1);
        debug_assert!((*L).top <= (*(*L).ci).top);
    }
}
#[no_mangle]
pub unsafe extern "C" fn lua_type(mut L: *mut lua_State, mut idx: ::core::ffi::c_int) -> ::core::ffi::c_int {
    unsafe {
        let mut o: StkId = index2addr(L, idx) as StkId;
        return if o != &raw const luaO_nilobject_ as StkId {
            (*o).tt_ & 0xf as ::core::ffi::c_int
        } else {
            -(1 as ::core::ffi::c_int)
        };
    }
}
#[no_mangle]
pub unsafe extern "C" fn lua_typename(
    _L: *mut lua_State,
    mut t: ::core::ffi::c_int,
) -> *const ::core::ffi::c_char {
    unsafe {
        return luaT_typenames_[(t + 1 as ::core::ffi::c_int) as usize];
    }
}
#[no_mangle]
pub unsafe extern "C" fn lua_iscfunction(
    mut L: *mut lua_State,
    mut idx: ::core::ffi::c_int,
) -> ::core::ffi::c_int {
    unsafe {
        let mut o: StkId = index2addr(L, idx) as StkId;
        return ((*o).tt_ == 6 as ::core::ffi::c_int | (1 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int
            || (*o).tt_
                == 6 as ::core::ffi::c_int
                    | (2 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int
                    | (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int)
            as ::core::ffi::c_int;
    }
}
#[no_mangle]
pub unsafe extern "C" fn lua_isnumberorstringconvertabletonumber(
    mut L: *mut lua_State,
    mut idx: ::core::ffi::c_int,
) -> ::core::ffi::c_int {
    unsafe {
        let mut n: TValue = lua_TValue {
            value_: Value {
                gc: ::core::ptr::null::<GCObject>() as *mut GCObject,
            },
            tt_: 0,
        };
        let mut o: *const TValue = index2addr(L, idx);
        return ((*o).tt_ == 3 as ::core::ffi::c_int || {
            o = luaV_tonumber(o, &raw mut n);
            !o.is_null()
        }) as ::core::ffi::c_int;
    }
}
#[no_mangle]
pub unsafe extern "C" fn lua_isstringornumberconvertabletostring(
    mut L: *mut lua_State,
    mut idx: ::core::ffi::c_int,
) -> ::core::ffi::c_int {
    unsafe {
        let mut t: ::core::ffi::c_int = lua_type(L, idx);
        return (t == 4 as ::core::ffi::c_int || t == 3 as ::core::ffi::c_int) as ::core::ffi::c_int;
    }
}
#[no_mangle]
pub unsafe extern "C" fn lua_isuserdata(
    mut L: *mut lua_State,
    mut idx: ::core::ffi::c_int,
) -> ::core::ffi::c_int {
    unsafe {
        let mut o: *const TValue = index2addr(L, idx);
        return ((*o).tt_ == 7 as ::core::ffi::c_int | (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int
            || (*o).tt_ == 2 as ::core::ffi::c_int) as ::core::ffi::c_int;
    }
}
#[no_mangle]
pub unsafe extern "C" fn lua_rawequal(
    mut L: *mut lua_State,
    mut index1: ::core::ffi::c_int,
    mut index2: ::core::ffi::c_int,
) -> ::core::ffi::c_int {
    unsafe {
        let mut o1: StkId = index2addr(L, index1) as StkId;
        let mut o2: StkId = index2addr(L, index2) as StkId;
        return if o1 != &raw const luaO_nilobject_ as StkId && o2 != &raw const luaO_nilobject_ as StkId {
            ((*o1).tt_ == (*o2).tt_
                && luaV_equalobj_(
                    ::core::ptr::null_mut::<lua_State>(),
                    o1 as *const TValue,
                    o2 as *const TValue,
                ) != 0) as ::core::ffi::c_int
        } else {
            0 as ::core::ffi::c_int
        };
    }
}
#[no_mangle]
pub unsafe extern "C" fn lua_arith(mut L: *mut lua_State, mut op: ::core::ffi::c_int) {
    unsafe {
        let mut o1: StkId = ::core::ptr::null_mut::<TValue>();
        let mut o2: StkId = ::core::ptr::null_mut::<TValue>();
        if op != 6 as ::core::ffi::c_int {
            debug_assert!(
                (2 as ::core::ffi::c_long) < (*L).top.offset_from((*(*L).ci).func) as ::core::ffi::c_long
            );
        } else {
            debug_assert!(
                (1 as ::core::ffi::c_long) < (*L).top.offset_from((*(*L).ci).func) as ::core::ffi::c_long
            );
            let mut io2: *const TValue =
                (*L).top.offset(-(1 as ::core::ffi::c_int as isize)) as *const TValue;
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
            (*L).top = (*L).top.offset(1);
        }
        o1 = (*L).top.offset(-(2 as ::core::ffi::c_int as isize));
        o2 = (*L).top.offset(-(1 as ::core::ffi::c_int as isize));
        if (*o1).tt_ == 3 as ::core::ffi::c_int && (*o2).tt_ == 3 as ::core::ffi::c_int {
            debug_assert!((*o1).tt_ == 3 as ::core::ffi::c_int);
            debug_assert!((*o1).tt_ == 3 as ::core::ffi::c_int);
            debug_assert!((*o2).tt_ == 3 as ::core::ffi::c_int);
            (*o1).value_.n = luaO_arith(op, (*o1).value_.n, (*o2).value_.n);
        } else {
            luaV_arith(
                L,
                o1,
                o1 as *const TValue,
                o2 as *const TValue,
                (op - 0 as ::core::ffi::c_int + TM_ADD as ::core::ffi::c_int) as TMS,
            );
        }
        (*L).top = (*L).top.offset(-1);
    }
}
#[no_mangle]
pub unsafe extern "C" fn lua_compare(
    mut L: *mut lua_State,
    mut index1: ::core::ffi::c_int,
    mut index2: ::core::ffi::c_int,
    mut op: ::core::ffi::c_int,
) -> ::core::ffi::c_int {
    unsafe {
        let mut o1: StkId = ::core::ptr::null_mut::<TValue>();
        let mut o2: StkId = ::core::ptr::null_mut::<TValue>();
        let mut i: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
        o1 = index2addr(L, index1) as StkId;
        o2 = index2addr(L, index2) as StkId;
        if o1 != &raw const luaO_nilobject_ as StkId && o2 != &raw const luaO_nilobject_ as StkId {
            match op {
                0 => {
                    i = ((*o1).tt_ == (*o2).tt_
                        && luaV_equalobj_(L, o1 as *const TValue, o2 as *const TValue) != 0)
                        as ::core::ffi::c_int;
                }
                1 => {
                    i = luaV_lessthan(L, o1 as *const TValue, o2 as *const TValue);
                }
                2 => {
                    i = luaV_lessequal(L, o1 as *const TValue, o2 as *const TValue);
                }
                _ => {
                    debug_assert!(0 as ::core::ffi::c_int != 0);
                }
            }
        }
        return i;
    }
}
#[no_mangle]
pub unsafe extern "C" fn lua_getstring(
    mut L: *mut lua_State,
    mut idx: ::core::ffi::c_int,
    mut len: *mut size_t,
) -> *const ::core::ffi::c_char {
    unsafe {
        let mut o: StkId = index2addr(L, idx) as StkId;
        if (*o).tt_ & 0xf as ::core::ffi::c_int == 4 as ::core::ffi::c_int {
            if !len.is_null() {
                debug_assert!((*o).tt_ & 0xf as ::core::ffi::c_int == 4 as ::core::ffi::c_int);
                *len = (*&raw mut (*(*o).value_.gc).ts).tsv.len;
            }
            debug_assert!((*o).tt_ & 0xf as ::core::ffi::c_int == 4 as ::core::ffi::c_int);
            return (&raw mut (*(*o).value_.gc).ts).offset(1 as ::core::ffi::c_int as isize)
                as *const ::core::ffi::c_char;
        }
        return ::core::ptr::null::<::core::ffi::c_char>();
    }
}
#[no_mangle]
pub unsafe extern "C" fn lua_tonumberx(
    mut L: *mut lua_State,
    mut idx: ::core::ffi::c_int,
    mut isnum: *mut ::core::ffi::c_int,
) -> lua_Number {
    unsafe {
        let mut n: TValue = lua_TValue {
            value_: Value {
                gc: ::core::ptr::null::<GCObject>() as *mut GCObject,
            },
            tt_: 0,
        };
        let mut o: *const TValue = index2addr(L, idx);
        if (*o).tt_ == 3 as ::core::ffi::c_int || {
            o = luaV_tonumber(o, &raw mut n);
            !o.is_null()
        } {
            if !isnum.is_null() {
                *isnum = 1 as ::core::ffi::c_int;
            }
            debug_assert!((*o).tt_ == 3 as ::core::ffi::c_int);
            return (*o).value_.n;
        } else {
            if !isnum.is_null() {
                *isnum = 0 as ::core::ffi::c_int;
            }
            return 0 as ::core::ffi::c_int as lua_Number;
        };
    }
}
#[no_mangle]
pub unsafe extern "C" fn lua_tointegerx(
    mut L: *mut lua_State,
    mut idx: ::core::ffi::c_int,
    mut isnum: *mut ::core::ffi::c_int,
) -> lua_Integer {
    unsafe {
        let mut n: TValue = lua_TValue {
            value_: Value {
                gc: ::core::ptr::null::<GCObject>() as *mut GCObject,
            },
            tt_: 0,
        };
        let mut o: *const TValue = index2addr(L, idx);
        if (*o).tt_ == 3 as ::core::ffi::c_int || {
            o = luaV_tonumber(o, &raw mut n);
            !o.is_null()
        } {
            let mut res: lua_Integer = 0;
            debug_assert!((*o).tt_ == 3 as ::core::ffi::c_int);
            let mut num: lua_Number = (*o).value_.n;
            res = num as lua_Integer;
            if !isnum.is_null() {
                *isnum = 1 as ::core::ffi::c_int;
            }
            return res;
        } else {
            if !isnum.is_null() {
                *isnum = 0 as ::core::ffi::c_int;
            }
            return 0 as lua_Integer;
        };
    }
}
#[no_mangle]
pub unsafe extern "C" fn lua_tounsignedx(
    mut L: *mut lua_State,
    mut idx: ::core::ffi::c_int,
    mut isnum: *mut ::core::ffi::c_int,
) -> lua_Unsigned {
    unsafe {
        let mut n: TValue = lua_TValue {
            value_: Value {
                gc: ::core::ptr::null::<GCObject>() as *mut GCObject,
            },
            tt_: 0,
        };
        let mut o: *const TValue = index2addr(L, idx);
        if (*o).tt_ == 3 as ::core::ffi::c_int || {
            o = luaV_tonumber(o, &raw mut n);
            !o.is_null()
        } {
            let mut res: lua_Unsigned = 0;
            debug_assert!((*o).tt_ == 3 as ::core::ffi::c_int);
            let mut num: lua_Number = (*o).value_.n;
            res = (num
                - floor(
                    num as ::core::ffi::c_double
                        / (!(0 as ::core::ffi::c_int as lua_Unsigned) as ::core::ffi::c_double
                            + 1 as ::core::ffi::c_int as ::core::ffi::c_double),
                ) as lua_Number
                    * (!(0 as ::core::ffi::c_int as lua_Unsigned) as lua_Number
                        + 1 as ::core::ffi::c_int as lua_Number)) as lua_Unsigned;
            if !isnum.is_null() {
                *isnum = 1 as ::core::ffi::c_int;
            }
            return res;
        } else {
            if !isnum.is_null() {
                *isnum = 0 as ::core::ffi::c_int;
            }
            return 0 as lua_Unsigned;
        };
    }
}
#[no_mangle]
pub unsafe extern "C" fn lua_toboolean(
    mut L: *mut lua_State,
    mut idx: ::core::ffi::c_int,
) -> ::core::ffi::c_int {
    unsafe {
        let mut o: *const TValue = index2addr(L, idx);
        return !((*o).tt_ == 0 as ::core::ffi::c_int
            || (*o).tt_ == 1 as ::core::ffi::c_int && {
                debug_assert!((*o).tt_ == 1 as ::core::ffi::c_int);
                (*o).value_.b == 0 as ::core::ffi::c_int
            }) as ::core::ffi::c_int;
    }
}
#[no_mangle]
pub unsafe extern "C" fn lua_tolstring(
    mut L: *mut lua_State,
    mut idx: ::core::ffi::c_int,
    mut len: *mut size_t,
) -> *const ::core::ffi::c_char {
    unsafe {
        let mut o: StkId = index2addr(L, idx) as StkId;
        if !((*o).tt_ & 0xf as ::core::ffi::c_int == 4 as ::core::ffi::c_int) {
            checkstack_locked(L, 1 as ::core::ffi::c_int);
            o = index2addr(L, idx) as StkId;
            if luaV_tostring(L, o) == 0 {
                if !len.is_null() {
                    *len = 0 as size_t;
                }
                return ::core::ptr::null::<::core::ffi::c_char>();
            }
            if (*(*L).l_G).GCdebt > 0 as l_mem {
                luaC_step(L);
            }
            o = index2addr(L, idx) as StkId;
        }
        if !len.is_null() {
            debug_assert!((*o).tt_ & 0xf as ::core::ffi::c_int == 4 as ::core::ffi::c_int);
            *len = (*&raw mut (*(*o).value_.gc).ts).tsv.len;
        }
        debug_assert!((*o).tt_ & 0xf as ::core::ffi::c_int == 4 as ::core::ffi::c_int);
        return (&raw mut (*(*o).value_.gc).ts).offset(1 as ::core::ffi::c_int as isize)
            as *const ::core::ffi::c_char;
    }
}
#[no_mangle]
pub unsafe extern "C" fn lua_uncheckedtolstring(
    mut L: *mut lua_State,
    mut idx: ::core::ffi::c_int,
    mut len: *mut size_t,
) -> *const ::core::ffi::c_char {
    unsafe {
        checkstack_locked(L, 1 as ::core::ffi::c_int);
        let mut o: StkId = index2addr(L, idx) as StkId;
        if luaV_tostring(L, o) == 0 {
            if !len.is_null() {
                *len = 0 as size_t;
            }
            return ::core::ptr::null::<::core::ffi::c_char>();
        }
        if (*(*L).l_G).GCdebt > 0 as l_mem {
            luaC_step(L);
        }
        o = index2addr(L, idx) as StkId;
        if !len.is_null() {
            debug_assert!((*o).tt_ & 0xf as ::core::ffi::c_int == 4 as ::core::ffi::c_int);
            *len = (*&raw mut (*(*o).value_.gc).ts).tsv.len;
        }
        debug_assert!((*o).tt_ & 0xf as ::core::ffi::c_int == 4 as ::core::ffi::c_int);
        return (&raw mut (*(*o).value_.gc).ts).offset(1 as ::core::ffi::c_int as isize)
            as *const ::core::ffi::c_char;
    }
}
#[no_mangle]
pub unsafe extern "C" fn lua_uncheckedaslstring(
    mut L: *mut lua_State,
    mut idx: ::core::ffi::c_int,
    mut len: *mut size_t,
) -> *const ::core::ffi::c_char {
    unsafe {
        let mut o: StkId = index2addr(L, idx) as StkId;
        if !len.is_null() {
            debug_assert!((*o).tt_ & 0xf as ::core::ffi::c_int == 4 as ::core::ffi::c_int);
            *len = (*&raw mut (*(*o).value_.gc).ts).tsv.len;
        }
        debug_assert!((*o).tt_ & 0xf as ::core::ffi::c_int == 4 as ::core::ffi::c_int);
        return (&raw mut (*(*o).value_.gc).ts).offset(1 as ::core::ffi::c_int as isize)
            as *const ::core::ffi::c_char;
    }
}
#[no_mangle]
pub unsafe extern "C" fn lua_rawlen(mut L: *mut lua_State, mut idx: ::core::ffi::c_int) -> size_t {
    unsafe {
        let mut o: StkId = index2addr(L, idx) as StkId;
        match (*o).tt_ & 0xf as ::core::ffi::c_int {
            4 => {
                debug_assert!((*o).tt_ & 0xf as ::core::ffi::c_int == 4 as ::core::ffi::c_int);
                return (*&raw mut (*(*o).value_.gc).ts).tsv.len;
            }
            7 => {
                debug_assert!(
                    (*o).tt_
                        == 7 as ::core::ffi::c_int | (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int
                );
                return (*&raw mut (*(*o).value_.gc).u).uv.len;
            }
            5 => {
                debug_assert!(
                    (*o).tt_
                        == 5 as ::core::ffi::c_int | (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int
                );
                return luaH_getn(&raw mut (*(*o).value_.gc).h) as size_t;
            }
            _ => return 0 as size_t,
        };
    }
}
#[no_mangle]
pub unsafe extern "C" fn lua_tocfunction(
    mut L: *mut lua_State,
    mut idx: ::core::ffi::c_int,
) -> lua_CFunction {
    unsafe {
        let mut o: StkId = index2addr(L, idx) as StkId;
        if (*o).tt_ == 6 as ::core::ffi::c_int | (1 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int {
            debug_assert!(
                (*o).tt_ == 6 as ::core::ffi::c_int | (1 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int
            );
            return (*o).value_.f;
        } else if (*o).tt_
            == 6 as ::core::ffi::c_int
                | (2 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int
                | (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int
        {
            debug_assert!(
                (*o).tt_
                    == 6 as ::core::ffi::c_int
                        | (2 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int
                        | (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int
            );
            return (*&raw mut (*(*o).value_.gc).cl.c).f;
        } else {
            return None;
        };
    }
}
#[no_mangle]
pub unsafe extern "C" fn lua_touserdata(
    mut L: *mut lua_State,
    mut idx: ::core::ffi::c_int,
) -> *mut ::core::ffi::c_void {
    unsafe {
        let mut o: StkId = index2addr(L, idx) as StkId;
        match (*o).tt_ & 0xf as ::core::ffi::c_int {
            7 => {
                debug_assert!(
                    (*o).tt_
                        == 7 as ::core::ffi::c_int | (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int
                );
                return (&raw mut (*(*o).value_.gc).u).offset(1 as ::core::ffi::c_int as isize)
                    as *mut ::core::ffi::c_void;
            }
            2 => {
                debug_assert!((*o).tt_ == 2 as ::core::ffi::c_int);
                return (*o).value_.p;
            }
            _ => return ::core::ptr::null_mut::<::core::ffi::c_void>(),
        };
    }
}
#[no_mangle]
pub unsafe extern "C" fn lua_tothread(mut L: *mut lua_State, mut idx: ::core::ffi::c_int) -> *mut lua_State {
    unsafe {
        let mut o: StkId = index2addr(L, idx) as StkId;
        return if !((*o).tt_
            == 8 as ::core::ffi::c_int | (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int)
        {
            ::core::ptr::null_mut::<lua_State>()
        } else {
            debug_assert!(
                (*o).tt_ == 8 as ::core::ffi::c_int | (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int
            );
            &raw mut (*(*o).value_.gc).th
        };
    }
}
#[no_mangle]
pub unsafe extern "C" fn lua_topointer(
    mut L: *mut lua_State,
    mut idx: ::core::ffi::c_int,
) -> *const ::core::ffi::c_void {
    unsafe {
        let mut o: StkId = index2addr(L, idx) as StkId;
        match (*o).tt_ & 0x3f as ::core::ffi::c_int {
            5 => {
                debug_assert!(
                    (*o).tt_
                        == 5 as ::core::ffi::c_int | (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int
                );
                return &raw mut (*(*o).value_.gc).h as *const ::core::ffi::c_void;
            }
            6 => {
                debug_assert!(
                    (*o).tt_
                        == 6 as ::core::ffi::c_int
                            | (0 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int
                            | (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int
                );
                return &raw mut (*(*o).value_.gc).cl.l as *const ::core::ffi::c_void;
            }
            38 => {
                debug_assert!(
                    (*o).tt_
                        == 6 as ::core::ffi::c_int
                            | (2 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int
                            | (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int
                );
                return &raw mut (*(*o).value_.gc).cl.c as *const ::core::ffi::c_void;
            }
            22 => {
                debug_assert!(
                    (*o).tt_
                        == 6 as ::core::ffi::c_int | (1 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int
                );
                return ::core::mem::transmute::<lua_CFunction, size_t>((*o).value_.f)
                    as *mut ::core::ffi::c_void;
            }
            8 => {
                debug_assert!(
                    (*o).tt_
                        == 8 as ::core::ffi::c_int | (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int
                );
                return &raw mut (*(*o).value_.gc).th as *const ::core::ffi::c_void;
            }
            7 | 2 => return lua_touserdata(L, idx),
            4 | 20 => {
                debug_assert!((*o).tt_ & 0xf as ::core::ffi::c_int == 4 as ::core::ffi::c_int);
                return (&raw mut (*(*o).value_.gc).ts).offset(1 as ::core::ffi::c_int as isize)
                    as *const ::core::ffi::c_char as *const ::core::ffi::c_void;
            }
            _ => return ::core::ptr::null::<::core::ffi::c_void>(),
        };
    }
}
#[no_mangle]
pub unsafe extern "C" fn lua_pushnil(mut L: *mut lua_State) {
    unsafe {
        checkstack_locked(L, 1 as ::core::ffi::c_int);
        (*(*L).top).tt_ = 0 as ::core::ffi::c_int;
        (*L).top = (*L).top.offset(1);
        debug_assert!((*L).top <= (*(*L).ci).top);
    }
}
#[no_mangle]
pub unsafe extern "C" fn lua_pushnumber(mut L: *mut lua_State, mut n: lua_Number) {
    unsafe {
        checkstack_locked(L, 1 as ::core::ffi::c_int);
        let mut io: *mut TValue = (*L).top as *mut TValue;
        (*io).value_.n = n;
        (*io).tt_ = 3 as ::core::ffi::c_int;
        (*L).top = (*L).top.offset(1);
        debug_assert!((*L).top <= (*(*L).ci).top);
    }
}
#[no_mangle]
pub unsafe extern "C" fn lua_pushinteger(mut L: *mut lua_State, mut n: lua_Integer) {
    unsafe {
        checkstack_locked(L, 1 as ::core::ffi::c_int);
        let mut io: *mut TValue = (*L).top as *mut TValue;
        (*io).value_.n = n as lua_Number;
        (*io).tt_ = 3 as ::core::ffi::c_int;
        (*L).top = (*L).top.offset(1);
        debug_assert!((*L).top <= (*(*L).ci).top);
    }
}
#[no_mangle]
pub unsafe extern "C" fn lua_pushunsigned(mut L: *mut lua_State, mut u: lua_Unsigned) {
    unsafe {
        let mut n: lua_Number = 0.;
        checkstack_locked(L, 1 as ::core::ffi::c_int);
        n = if u <= 2147483647 as ::core::ffi::c_int as lua_Unsigned {
            u as ::core::ffi::c_int as lua_Number
        } else {
            u as lua_Number
        };
        let mut io: *mut TValue = (*L).top as *mut TValue;
        (*io).value_.n = n;
        (*io).tt_ = 3 as ::core::ffi::c_int;
        (*L).top = (*L).top.offset(1);
        debug_assert!((*L).top <= (*(*L).ci).top);
    }
}
#[no_mangle]
pub unsafe extern "C" fn lua_pushlstring(
    mut L: *mut lua_State,
    mut s: *const ::core::ffi::c_char,
    mut len: size_t,
) -> *const ::core::ffi::c_char {
    unsafe {
        let mut ts: *mut TString = ::core::ptr::null_mut::<TString>();
        if (*(*L).l_G).GCdebt > 0 as l_mem {
            luaC_step(L);
        }
        ts = luaS_newlstr(L, s, len);
        checkstack_locked(L, 1 as ::core::ffi::c_int);
        let mut io: *mut TValue = (*L).top as *mut TValue;
        let mut x_: *mut TString = ts;
        (*io).value_.gc = x_ as *mut GCObject;
        (*io).tt_ = (*x_).tsv.tt as ::core::ffi::c_int | (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int;
        if !((*io).tt_ & (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int == 0 || {
            debug_assert!((*io).tt_ & (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int != 0);
            (*io).tt_ & 0x3f as ::core::ffi::c_int == (*(*io).value_.gc).gch.tt as ::core::ffi::c_int && {
                debug_assert!((*io).tt_ & (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int != 0);
                ((*(*io).value_.gc).gch.marked as ::core::ffi::c_int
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
        (*L).top = (*L).top.offset(1);
        debug_assert!((*L).top <= (*(*L).ci).top);
        return ts.offset(1 as ::core::ffi::c_int as isize) as *const ::core::ffi::c_char;
    }
}
#[no_mangle]
pub unsafe extern "C" fn lua_pushstring(
    mut L: *mut lua_State,
    mut s: *const ::core::ffi::c_char,
) -> *const ::core::ffi::c_char {
    unsafe {
        if s.is_null() {
            lua_pushnil(L);
            return ::core::ptr::null::<::core::ffi::c_char>();
        } else {
            let mut ts: *mut TString = ::core::ptr::null_mut::<TString>();
            if (*(*L).l_G).GCdebt > 0 as l_mem {
                luaC_step(L);
            }
            ts = luaS_new(L, s);
            checkstack_locked(L, 1 as ::core::ffi::c_int);
            let mut io: *mut TValue = (*L).top as *mut TValue;
            let mut x_: *mut TString = ts;
            (*io).value_.gc = x_ as *mut GCObject;
            (*io).tt_ =
                (*x_).tsv.tt as ::core::ffi::c_int | (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int;
            if !((*io).tt_ & (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int == 0 || {
                debug_assert!((*io).tt_ & (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int != 0);
                (*io).tt_ & 0x3f as ::core::ffi::c_int == (*(*io).value_.gc).gch.tt as ::core::ffi::c_int && {
                    debug_assert!((*io).tt_ & (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int != 0);
                    ((*(*io).value_.gc).gch.marked as ::core::ffi::c_int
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
            (*L).top = (*L).top.offset(1);
            debug_assert!((*L).top <= (*(*L).ci).top);
            return ts.offset(1 as ::core::ffi::c_int as isize) as *const ::core::ffi::c_char;
        };
    }
}
pub unsafe fn lua_pushfstring(
    L: *mut lua_State,
    fmt: *const ::core::ffi::c_char,
    args: &[crate::fmtargs::LuaFmtArg],
) -> *const ::core::ffi::c_char {
    unsafe {
        let mut ret: *const ::core::ffi::c_char = ::core::ptr::null::<::core::ffi::c_char>();
        if (*(*L).l_G).GCdebt > 0 as l_mem {
            luaC_step(L);
        }
        checkstack_locked(L, 1 as ::core::ffi::c_int);
        ret = crate::lobject::luaO_pushvfstring(L, fmt, args);
        return ret;
    }
}
#[no_mangle]
pub unsafe extern "C" fn lua_pushcclosure(
    mut L: *mut lua_State,
    mut fn_0: lua_CFunction,
    mut n: ::core::ffi::c_int,
) {
    unsafe {
        if n == 0 as ::core::ffi::c_int {
            checkstack_locked(L, 1 as ::core::ffi::c_int);
            let mut io: *mut TValue = (*L).top as *mut TValue;
            (*io).value_.f = fn_0;
            (*io).tt_ = 6 as ::core::ffi::c_int | (1 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int;
        } else {
            let mut cl: *mut Closure = ::core::ptr::null_mut::<Closure>();
            debug_assert!(
                (n as ::core::ffi::c_long) < (*L).top.offset_from((*(*L).ci).func) as ::core::ffi::c_long
            );
            debug_assert!(n <= 127 as ::core::ffi::c_int * 2 as ::core::ffi::c_int + 1 as ::core::ffi::c_int);
            if (*(*L).l_G).GCdebt > 0 as l_mem {
                luaC_step(L);
            }
            checkstack_locked(L, 1 as ::core::ffi::c_int);
            cl = luaF_newCclosure(L, n);
            (*cl).c.f = fn_0;
            (*L).top = (*L).top.offset(-(n as isize));
            loop {
                let c2rust_fresh2 = n;
                n = n - 1;
                if !(c2rust_fresh2 != 0) {
                    break;
                }
                let mut io2: *const TValue = (*L).top.offset(n as isize) as *const TValue;
                let mut io1: *mut TValue =
                    (&raw mut (*cl).c.upvalue as *mut TValue).offset(n as isize) as *mut TValue;
                (*io1).value_ = (*io2).value_;
                (*io1).tt_ = (*io2).tt_;
                if !((*io1).tt_ & (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int == 0 || {
                    debug_assert!((*io1).tt_ & (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int != 0);
                    (*io1).tt_ & 0x3f as ::core::ffi::c_int
                        == (*(*io1).value_.gc).gch.tt as ::core::ffi::c_int
                        && {
                            debug_assert!(
                                (*io1).tt_ & (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int != 0
                            );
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
            }
            let mut io_0: *mut TValue = (*L).top as *mut TValue;
            (*io_0).value_.gc = cl as *mut GCObject;
            (*io_0).tt_ = 6 as ::core::ffi::c_int
                | (2 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int
                | (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int;
            if !((*io_0).tt_ & (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int == 0 || {
                debug_assert!((*io_0).tt_ & (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int != 0);
                (*io_0).tt_ & 0x3f as ::core::ffi::c_int == (*(*io_0).value_.gc).gch.tt as ::core::ffi::c_int
                    && {
                        debug_assert!(
                            (*io_0).tt_ & (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int != 0
                        );
                        ((*(*io_0).value_.gc).gch.marked as ::core::ffi::c_int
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
        }
        (*L).top = (*L).top.offset(1);
        debug_assert!((*L).top <= (*(*L).ci).top);
    }
}
#[no_mangle]
pub unsafe extern "C" fn lua_pushboolean(mut L: *mut lua_State, mut b: ::core::ffi::c_int) {
    unsafe {
        checkstack_locked(L, 1 as ::core::ffi::c_int);
        let mut io: *mut TValue = (*L).top as *mut TValue;
        (*io).value_.b = (b != 0 as ::core::ffi::c_int) as ::core::ffi::c_int;
        (*io).tt_ = 1 as ::core::ffi::c_int;
        (*L).top = (*L).top.offset(1);
        debug_assert!((*L).top <= (*(*L).ci).top);
    }
}
#[no_mangle]
pub unsafe extern "C" fn lua_pushlightuserdata(mut L: *mut lua_State, mut p: *mut ::core::ffi::c_void) {
    unsafe {
        checkstack_locked(L, 1 as ::core::ffi::c_int);
        let mut io: *mut TValue = (*L).top as *mut TValue;
        (*io).value_.p = p;
        (*io).tt_ = 2 as ::core::ffi::c_int;
        (*L).top = (*L).top.offset(1);
        debug_assert!((*L).top <= (*(*L).ci).top);
    }
}
#[no_mangle]
pub unsafe extern "C" fn lua_pushthread(mut L: *mut lua_State) -> ::core::ffi::c_int {
    unsafe {
        checkstack_locked(L, 1 as ::core::ffi::c_int);
        let mut io: *mut TValue = (*L).top as *mut TValue;
        (*io).value_.gc = L as *mut GCObject;
        (*io).tt_ = 8 as ::core::ffi::c_int | (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int;
        if !((*io).tt_ & (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int == 0 || {
            debug_assert!((*io).tt_ & (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int != 0);
            (*io).tt_ & 0x3f as ::core::ffi::c_int == (*(*io).value_.gc).gch.tt as ::core::ffi::c_int && {
                debug_assert!((*io).tt_ & (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int != 0);
                ((*(*io).value_.gc).gch.marked as ::core::ffi::c_int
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
        (*L).top = (*L).top.offset(1);
        debug_assert!((*L).top <= (*(*L).ci).top);
        return ((*(*L).l_G).mainthread == L) as ::core::ffi::c_int;
    }
}
#[no_mangle]
pub unsafe extern "C" fn lua_getglobal(mut L: *mut lua_State, mut var: *const ::core::ffi::c_char) {
    unsafe {
        debug_assert!(
            (*(*L).l_G).l_registry.tt_
                == 5 as ::core::ffi::c_int | (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int
        );
        let mut reg: *mut Table = &raw mut (*(*(*L).l_G).l_registry.value_.gc).h;
        let mut gt: *const TValue = ::core::ptr::null::<TValue>();
        checkstack_locked(L, 1 as ::core::ffi::c_int);
        gt = luaH_getint(L, reg, 2 as ::core::ffi::c_int);
        let c2rust_fresh3 = (*L).top;
        (*L).top = (*L).top.offset(1);
        let mut io: *mut TValue = c2rust_fresh3;
        let mut x_: *mut TString = luaS_new(L, var);
        (*io).value_.gc = x_ as *mut GCObject;
        (*io).tt_ = (*x_).tsv.tt as ::core::ffi::c_int | (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int;
        if !((*io).tt_ & (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int == 0 || {
            debug_assert!((*io).tt_ & (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int != 0);
            (*io).tt_ & 0x3f as ::core::ffi::c_int == (*(*io).value_.gc).gch.tt as ::core::ffi::c_int && {
                debug_assert!((*io).tt_ & (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int != 0);
                ((*(*io).value_.gc).gch.marked as ::core::ffi::c_int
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
        luaV_gettable(
            L,
            gt,
            (*L).top.offset(-(1 as ::core::ffi::c_int as isize)),
            (*L).top.offset(-(1 as ::core::ffi::c_int as isize)),
        );
    }
}
#[no_mangle]
pub unsafe extern "C" fn lua_rawgetglobal(mut L: *mut lua_State, mut var: *const ::core::ffi::c_char) {
    unsafe {
        debug_assert!(
            (*(*L).l_G).l_registry.tt_
                == 5 as ::core::ffi::c_int | (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int
        );
        let mut reg: *mut Table = &raw mut (*(*(*L).l_G).l_registry.value_.gc).h;
        let mut gt: *const TValue = ::core::ptr::null::<TValue>();
        checkstack_locked(L, 1 as ::core::ffi::c_int);
        gt = luaH_getint(L, reg, 2 as ::core::ffi::c_int);
        let c2rust_fresh4 = (*L).top;
        (*L).top = (*L).top.offset(1);
        let mut io: *mut TValue = c2rust_fresh4;
        let mut x_: *mut TString = luaS_new(L, var);
        (*io).value_.gc = x_ as *mut GCObject;
        (*io).tt_ = (*x_).tsv.tt as ::core::ffi::c_int | (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int;
        if !((*io).tt_ & (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int == 0 || {
            debug_assert!((*io).tt_ & (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int != 0);
            (*io).tt_ & 0x3f as ::core::ffi::c_int == (*(*io).value_.gc).gch.tt as ::core::ffi::c_int && {
                debug_assert!((*io).tt_ & (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int != 0);
                ((*(*io).value_.gc).gch.marked as ::core::ffi::c_int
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
        debug_assert!(
            (*gt).tt_ == 5 as ::core::ffi::c_int | (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int
        );
        let mut io2: *const TValue = luaH_get(
            L,
            &raw mut (*(*gt).value_.gc).h,
            (*L).top.offset(-(1 as ::core::ffi::c_int as isize)) as *const TValue,
        );
        let mut io1: *mut TValue = (*L).top.offset(-(1 as ::core::ffi::c_int as isize));
        (*io1).value_ = (*io2).value_;
        (*io1).tt_ = (*io2).tt_;
        if !((*io1).tt_ & (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int == 0 || {
            debug_assert!((*io1).tt_ & (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int != 0);
            (*io1).tt_ & 0x3f as ::core::ffi::c_int == (*(*io1).value_.gc).gch.tt as ::core::ffi::c_int && {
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
    }
}
#[no_mangle]
pub unsafe extern "C" fn lua_gettable(mut L: *mut lua_State, mut idx: ::core::ffi::c_int) {
    unsafe {
        let mut t: StkId = ::core::ptr::null_mut::<TValue>();
        checkstack_locked(L, 1 as ::core::ffi::c_int);
        t = index2addr(L, idx) as StkId;
        debug_assert!(t != &raw const luaO_nilobject_ as StkId);
        luaV_gettable(
            L,
            t as *const TValue,
            (*L).top.offset(-(1 as ::core::ffi::c_int as isize)),
            (*L).top.offset(-(1 as ::core::ffi::c_int as isize)),
        );
    }
}
#[no_mangle]
pub unsafe extern "C" fn lua_getfield(
    mut L: *mut lua_State,
    mut idx: ::core::ffi::c_int,
    mut k: *const ::core::ffi::c_char,
) {
    unsafe {
        lua_getlfield(L, idx, k, strlen(k));
    }
}
#[no_mangle]
pub unsafe extern "C" fn lua_getlfield(
    mut L: *mut lua_State,
    mut idx: ::core::ffi::c_int,
    mut k: *const ::core::ffi::c_char,
    mut l: size_t,
) {
    unsafe {
        let mut t: StkId = ::core::ptr::null_mut::<TValue>();
        checkstack_locked(L, 2 as ::core::ffi::c_int);
        t = index2addr(L, idx) as StkId;
        debug_assert!(t != &raw const luaO_nilobject_ as StkId);
        let mut io: *mut TValue = (*L).top as *mut TValue;
        let mut x_: *mut TString = luaS_newlstr(L, k, l);
        (*io).value_.gc = x_ as *mut GCObject;
        (*io).tt_ = (*x_).tsv.tt as ::core::ffi::c_int | (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int;
        if !((*io).tt_ & (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int == 0 || {
            debug_assert!((*io).tt_ & (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int != 0);
            (*io).tt_ & 0x3f as ::core::ffi::c_int == (*(*io).value_.gc).gch.tt as ::core::ffi::c_int && {
                debug_assert!((*io).tt_ & (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int != 0);
                ((*(*io).value_.gc).gch.marked as ::core::ffi::c_int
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
        (*L).top = (*L).top.offset(1);
        debug_assert!((*L).top <= (*(*L).ci).top);
        luaV_gettable(
            L,
            t as *const TValue,
            (*L).top.offset(-(1 as ::core::ffi::c_int as isize)),
            (*L).top.offset(-(1 as ::core::ffi::c_int as isize)),
        );
    }
}
#[no_mangle]
pub unsafe extern "C" fn lua_rawget(mut L: *mut lua_State, mut idx: ::core::ffi::c_int) {
    unsafe {
        let mut t: StkId = ::core::ptr::null_mut::<TValue>();
        checkstack_locked(L, 1 as ::core::ffi::c_int);
        t = index2addr(L, idx) as StkId;
        debug_assert!(
            (*t).tt_ == 5 as ::core::ffi::c_int | (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int
        );
        debug_assert!(
            (*t).tt_ == 5 as ::core::ffi::c_int | (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int
        );
        let mut io2: *const TValue = luaH_get(
            L,
            &raw mut (*(*t).value_.gc).h,
            (*L).top.offset(-(1 as ::core::ffi::c_int as isize)) as *const TValue,
        );
        let mut io1: *mut TValue = (*L).top.offset(-(1 as ::core::ffi::c_int as isize));
        (*io1).value_ = (*io2).value_;
        (*io1).tt_ = (*io2).tt_;
        if !((*io1).tt_ & (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int == 0 || {
            debug_assert!((*io1).tt_ & (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int != 0);
            (*io1).tt_ & 0x3f as ::core::ffi::c_int == (*(*io1).value_.gc).gch.tt as ::core::ffi::c_int && {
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
    }
}
#[no_mangle]
pub unsafe extern "C" fn lua_rawgeti(
    mut L: *mut lua_State,
    mut idx: ::core::ffi::c_int,
    mut n: ::core::ffi::c_int,
) {
    unsafe {
        let mut t: StkId = ::core::ptr::null_mut::<TValue>();
        checkstack_locked(L, 1 as ::core::ffi::c_int);
        t = index2addr(L, idx) as StkId;
        debug_assert!(
            (*t).tt_ == 5 as ::core::ffi::c_int | (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int
        );
        debug_assert!(
            (*t).tt_ == 5 as ::core::ffi::c_int | (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int
        );
        let mut io2: *const TValue = luaH_getint(L, &raw mut (*(*t).value_.gc).h, n);
        let mut io1: *mut TValue = (*L).top as *mut TValue;
        (*io1).value_ = (*io2).value_;
        (*io1).tt_ = (*io2).tt_;
        if !((*io1).tt_ & (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int == 0 || {
            debug_assert!((*io1).tt_ & (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int != 0);
            (*io1).tt_ & 0x3f as ::core::ffi::c_int == (*(*io1).value_.gc).gch.tt as ::core::ffi::c_int && {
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
        (*L).top = (*L).top.offset(1);
        debug_assert!((*L).top <= (*(*L).ci).top);
    }
}
#[no_mangle]
pub unsafe extern "C" fn lua_rawgetp(
    mut L: *mut lua_State,
    mut idx: ::core::ffi::c_int,
    mut p: *const ::core::ffi::c_void,
) {
    unsafe {
        let mut t: StkId = ::core::ptr::null_mut::<TValue>();
        let mut k: TValue = lua_TValue {
            value_: Value {
                gc: ::core::ptr::null::<GCObject>() as *mut GCObject,
            },
            tt_: 0,
        };
        checkstack_locked(L, 1 as ::core::ffi::c_int);
        t = index2addr(L, idx) as StkId;
        debug_assert!(
            (*t).tt_ == 5 as ::core::ffi::c_int | (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int
        );
        let mut io: *mut TValue = &raw mut k;
        (*io).value_.p = p as *mut ::core::ffi::c_void;
        (*io).tt_ = 2 as ::core::ffi::c_int;
        debug_assert!(
            (*t).tt_ == 5 as ::core::ffi::c_int | (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int
        );
        let mut io2: *const TValue = luaH_get(L, &raw mut (*(*t).value_.gc).h, &raw mut k);
        let mut io1: *mut TValue = (*L).top as *mut TValue;
        (*io1).value_ = (*io2).value_;
        (*io1).tt_ = (*io2).tt_;
        if !((*io1).tt_ & (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int == 0 || {
            debug_assert!((*io1).tt_ & (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int != 0);
            (*io1).tt_ & 0x3f as ::core::ffi::c_int == (*(*io1).value_.gc).gch.tt as ::core::ffi::c_int && {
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
        (*L).top = (*L).top.offset(1);
        debug_assert!((*L).top <= (*(*L).ci).top);
    }
}
#[no_mangle]
pub unsafe extern "C" fn lua_createtable(
    mut L: *mut lua_State,
    mut narray: ::core::ffi::c_int,
    mut nrec: ::core::ffi::c_int,
) {
    unsafe {
        let mut t: *mut Table = ::core::ptr::null_mut::<Table>();
        if (*(*L).l_G).GCdebt > 0 as l_mem {
            luaC_step(L);
        }
        t = luaH_new(L);
        checkstack_locked(L, 1 as ::core::ffi::c_int);
        let mut io: *mut TValue = (*L).top as *mut TValue;
        (*io).value_.gc = t as *mut GCObject;
        (*io).tt_ = 5 as ::core::ffi::c_int | (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int;
        if !((*io).tt_ & (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int == 0 || {
            debug_assert!((*io).tt_ & (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int != 0);
            (*io).tt_ & 0x3f as ::core::ffi::c_int == (*(*io).value_.gc).gch.tt as ::core::ffi::c_int && {
                debug_assert!((*io).tt_ & (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int != 0);
                ((*(*io).value_.gc).gch.marked as ::core::ffi::c_int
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
        (*L).top = (*L).top.offset(1);
        debug_assert!((*L).top <= (*(*L).ci).top);
        if narray > 0 as ::core::ffi::c_int || nrec > 0 as ::core::ffi::c_int {
            luaH_resize(L, t, narray, nrec);
        }
    }
}
#[no_mangle]
pub unsafe extern "C" fn lua_getmetatable(
    mut L: *mut lua_State,
    mut objindex: ::core::ffi::c_int,
) -> ::core::ffi::c_int {
    unsafe {
        let mut obj: *const TValue = ::core::ptr::null::<TValue>();
        let mut mt: *mut Table = ::core::ptr::null_mut::<Table>();
        let mut res: ::core::ffi::c_int = 0;
        checkstack_locked(L, 1 as ::core::ffi::c_int);
        obj = index2addr(L, objindex);
        match (*obj).tt_ & 0xf as ::core::ffi::c_int {
            5 => {
                debug_assert!(
                    (*obj).tt_
                        == 5 as ::core::ffi::c_int | (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int
                );
                mt = (*&raw mut (*(*obj).value_.gc).h).metatable as *mut Table;
            }
            7 => {
                debug_assert!(
                    (*obj).tt_
                        == 7 as ::core::ffi::c_int | (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int
                );
                mt = (*&raw mut (*(*obj).value_.gc).u).uv.metatable as *mut Table;
            }
            _ => {
                mt = (*(*L).l_G).mt[((*obj).tt_ & 0xf as ::core::ffi::c_int) as usize] as *mut Table;
            }
        }
        if mt.is_null() {
            res = 0 as ::core::ffi::c_int;
        } else {
            let mut io: *mut TValue = (*L).top as *mut TValue;
            (*io).value_.gc = mt as *mut GCObject;
            (*io).tt_ = 5 as ::core::ffi::c_int | (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int;
            if !((*io).tt_ & (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int == 0 || {
                debug_assert!((*io).tt_ & (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int != 0);
                (*io).tt_ & 0x3f as ::core::ffi::c_int == (*(*io).value_.gc).gch.tt as ::core::ffi::c_int && {
                    debug_assert!((*io).tt_ & (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int != 0);
                    ((*(*io).value_.gc).gch.marked as ::core::ffi::c_int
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
            (*L).top = (*L).top.offset(1);
            debug_assert!((*L).top <= (*(*L).ci).top);
            res = 1 as ::core::ffi::c_int;
        }
        return res;
    }
}
#[no_mangle]
pub unsafe extern "C" fn lua_getuservalue(mut L: *mut lua_State, mut idx: ::core::ffi::c_int) {
    unsafe {
        let mut o: StkId = ::core::ptr::null_mut::<TValue>();
        checkstack_locked(L, 1 as ::core::ffi::c_int);
        o = index2addr(L, idx) as StkId;
        debug_assert!(o != &raw const luaO_nilobject_ as StkId);
        debug_assert!(
            (*o).tt_ == 7 as ::core::ffi::c_int | (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int
        );
        debug_assert!(
            (*o).tt_ == 7 as ::core::ffi::c_int | (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int
        );
        if !(*&raw mut (*(*o).value_.gc).u).uv.env.is_null() {
            let mut io: *mut TValue = (*L).top as *mut TValue;
            debug_assert!(
                (*o).tt_ == 7 as ::core::ffi::c_int | (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int
            );
            (*io).value_.gc = (*&raw mut (*(*o).value_.gc).u).uv.env as *mut GCObject;
            (*io).tt_ = 5 as ::core::ffi::c_int | (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int;
            if !((*io).tt_ & (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int == 0 || {
                debug_assert!((*io).tt_ & (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int != 0);
                (*io).tt_ & 0x3f as ::core::ffi::c_int == (*(*io).value_.gc).gch.tt as ::core::ffi::c_int && {
                    debug_assert!((*io).tt_ & (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int != 0);
                    ((*(*io).value_.gc).gch.marked as ::core::ffi::c_int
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
        } else {
            (*(*L).top).tt_ = 0 as ::core::ffi::c_int;
        }
        (*L).top = (*L).top.offset(1);
        debug_assert!((*L).top <= (*(*L).ci).top);
    }
}
#[no_mangle]
pub unsafe extern "C" fn lua_rawgettablesizes(
    mut L: *mut lua_State,
    mut idx: ::core::ffi::c_int,
    mut outarraysize: *mut ::core::ffi::c_int,
    mut outhashsize: *mut ::core::ffi::c_int,
) {
    unsafe {
        let mut t: StkId = ::core::ptr::null_mut::<TValue>();
        t = index2addr(L, idx) as StkId;
        debug_assert!(
            (*t).tt_ == 5 as ::core::ffi::c_int | (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int
        );
        debug_assert!(
            (*t).tt_ == 5 as ::core::ffi::c_int | (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int
        );
        let mut h: *mut Table = &raw mut (*(*t).value_.gc).h;
        *outarraysize = (*h).sizearray;
        *outhashsize = pow(
            2 as ::core::ffi::c_int as ::core::ffi::c_double,
            (*h).lsizenode as ::core::ffi::c_double,
        ) as ::core::ffi::c_int;
    }
}
#[no_mangle]
pub unsafe extern "C" fn lua_setglobal(mut L: *mut lua_State, mut var: *const ::core::ffi::c_char) {
    unsafe {
        debug_assert!(
            (*(*L).l_G).l_registry.tt_
                == 5 as ::core::ffi::c_int | (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int
        );
        let mut reg: *mut Table = &raw mut (*(*(*L).l_G).l_registry.value_.gc).h;
        let mut gt: *const TValue = ::core::ptr::null::<TValue>();
        debug_assert!(
            (1 as ::core::ffi::c_long) < (*L).top.offset_from((*(*L).ci).func) as ::core::ffi::c_long
        );
        gt = luaH_getint(L, reg, 2 as ::core::ffi::c_int);
        checkstack_locked(L, 1 as ::core::ffi::c_int);
        let c2rust_fresh5 = (*L).top;
        (*L).top = (*L).top.offset(1);
        let mut io: *mut TValue = c2rust_fresh5;
        let mut x_: *mut TString = luaS_new(L, var);
        (*io).value_.gc = x_ as *mut GCObject;
        (*io).tt_ = (*x_).tsv.tt as ::core::ffi::c_int | (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int;
        if !((*io).tt_ & (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int == 0 || {
            debug_assert!((*io).tt_ & (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int != 0);
            (*io).tt_ & 0x3f as ::core::ffi::c_int == (*(*io).value_.gc).gch.tt as ::core::ffi::c_int && {
                debug_assert!((*io).tt_ & (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int != 0);
                ((*(*io).value_.gc).gch.marked as ::core::ffi::c_int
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
        luaV_settable(
            L,
            gt,
            (*L).top.offset(-(1 as ::core::ffi::c_int as isize)),
            (*L).top.offset(-(2 as ::core::ffi::c_int as isize)),
        );
        (*L).top = (*L).top.offset(-(2 as ::core::ffi::c_int as isize));
    }
}
#[no_mangle]
pub unsafe extern "C" fn lua_rawsetglobal(mut L: *mut lua_State, mut var: *const ::core::ffi::c_char) {
    unsafe {
        debug_assert!(
            (*(*L).l_G).l_registry.tt_
                == 5 as ::core::ffi::c_int | (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int
        );
        let mut reg: *mut Table = &raw mut (*(*(*L).l_G).l_registry.value_.gc).h;
        let mut gt: *const TValue = ::core::ptr::null::<TValue>();
        debug_assert!(
            (1 as ::core::ffi::c_long) < (*L).top.offset_from((*(*L).ci).func) as ::core::ffi::c_long
        );
        gt = luaH_getint(L, reg, 2 as ::core::ffi::c_int);
        checkstack_locked(L, 1 as ::core::ffi::c_int);
        let c2rust_fresh7 = (*L).top;
        (*L).top = (*L).top.offset(1);
        let mut io: *mut TValue = c2rust_fresh7;
        let mut x_: *mut TString = luaS_new(L, var);
        (*io).value_.gc = x_ as *mut GCObject;
        (*io).tt_ = (*x_).tsv.tt as ::core::ffi::c_int | (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int;
        if !((*io).tt_ & (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int == 0 || {
            debug_assert!((*io).tt_ & (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int != 0);
            (*io).tt_ & 0x3f as ::core::ffi::c_int == (*(*io).value_.gc).gch.tt as ::core::ffi::c_int && {
                debug_assert!((*io).tt_ & (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int != 0);
                ((*(*io).value_.gc).gch.marked as ::core::ffi::c_int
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
        let mut io2: *const TValue = (*L).top.offset(-(2 as ::core::ffi::c_int as isize)) as *const TValue;
        debug_assert!(
            (*gt).tt_ == 5 as ::core::ffi::c_int | (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int
        );
        let mut io1: *mut TValue = luaH_set(
            L,
            &raw mut (*(*gt).value_.gc).h,
            (*L).top.offset(-(1 as ::core::ffi::c_int as isize)) as *const TValue,
        );
        (*io1).value_ = (*io2).value_;
        (*io1).tt_ = (*io2).tt_;
        if !((*io1).tt_ & (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int == 0 || {
            debug_assert!((*io1).tt_ & (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int != 0);
            (*io1).tt_ & 0x3f as ::core::ffi::c_int == (*(*io1).value_.gc).gch.tt as ::core::ffi::c_int && {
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
        debug_assert!(
            (*gt).tt_ == 5 as ::core::ffi::c_int | (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int
        );
        (*&raw mut (*(*gt).value_.gc).h).flags = 0 as lu_byte;
        if (*(*L).top.offset(-(2 as ::core::ffi::c_int as isize))).tt_
            & (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int
            != 0
            && {
                debug_assert!(
                    (*(*L).top.offset(-(2 as ::core::ffi::c_int as isize))).tt_
                        & (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int
                        != 0
                );
                (*(*(*L).top.offset(-(2 as ::core::ffi::c_int as isize))).value_.gc)
                    .gch
                    .marked as ::core::ffi::c_int
                    & ((1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int
                        | (1 as ::core::ffi::c_int) << 1 as ::core::ffi::c_int)
                    != 0
            }
            && {
                debug_assert!((*gt).tt_ & (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int != 0);
                (*(*gt).value_.gc).gch.marked as ::core::ffi::c_int
                    & (1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int
                    != 0
            }
        {
            debug_assert!((*gt).tt_ & (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int != 0);
            luaC_barrierback_(L, (*gt).value_.gc);
        }
        (*L).top = (*L).top.offset(-(2 as ::core::ffi::c_int as isize));
    }
}
#[no_mangle]
pub unsafe extern "C" fn lua_settable(mut L: *mut lua_State, mut idx: ::core::ffi::c_int) {
    unsafe {
        let mut t: StkId = ::core::ptr::null_mut::<TValue>();
        debug_assert!(
            (1 as ::core::ffi::c_long) < (*L).top.offset_from((*(*L).ci).func) as ::core::ffi::c_long
        );
        t = index2addr(L, idx) as StkId;
        debug_assert!(t != &raw const luaO_nilobject_ as StkId);
        luaV_settable(
            L,
            t as *const TValue,
            (*L).top.offset(-(2 as ::core::ffi::c_int as isize)),
            (*L).top.offset(-(1 as ::core::ffi::c_int as isize)),
        );
        (*L).top = (*L).top.offset(-(2 as ::core::ffi::c_int as isize));
    }
}
#[no_mangle]
pub unsafe extern "C" fn lua_setfield(
    mut L: *mut lua_State,
    mut idx: ::core::ffi::c_int,
    mut k: *const ::core::ffi::c_char,
) {
    unsafe {
        lua_setlfield(L, idx, k, strlen(k));
    }
}
#[no_mangle]
pub unsafe extern "C" fn lua_setlfield(
    mut L: *mut lua_State,
    mut idx: ::core::ffi::c_int,
    mut k: *const ::core::ffi::c_char,
    mut l: size_t,
) {
    unsafe {
        let mut t: StkId = ::core::ptr::null_mut::<TValue>();
        debug_assert!(
            (1 as ::core::ffi::c_long) < (*L).top.offset_from((*(*L).ci).func) as ::core::ffi::c_long
        );
        checkstack_locked(L, 1 as ::core::ffi::c_int);
        t = index2addr(L, idx) as StkId;
        debug_assert!(t != &raw const luaO_nilobject_ as StkId);
        let c2rust_fresh6 = (*L).top;
        (*L).top = (*L).top.offset(1);
        let mut io: *mut TValue = c2rust_fresh6;
        let mut x_: *mut TString = luaS_newlstr(L, k, l);
        (*io).value_.gc = x_ as *mut GCObject;
        (*io).tt_ = (*x_).tsv.tt as ::core::ffi::c_int | (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int;
        if !((*io).tt_ & (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int == 0 || {
            debug_assert!((*io).tt_ & (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int != 0);
            (*io).tt_ & 0x3f as ::core::ffi::c_int == (*(*io).value_.gc).gch.tt as ::core::ffi::c_int && {
                debug_assert!((*io).tt_ & (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int != 0);
                ((*(*io).value_.gc).gch.marked as ::core::ffi::c_int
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
        luaV_settable(
            L,
            t as *const TValue,
            (*L).top.offset(-(1 as ::core::ffi::c_int as isize)),
            (*L).top.offset(-(2 as ::core::ffi::c_int as isize)),
        );
        (*L).top = (*L).top.offset(-(2 as ::core::ffi::c_int as isize));
    }
}
#[no_mangle]
pub unsafe extern "C" fn lua_rawset(mut L: *mut lua_State, mut idx: ::core::ffi::c_int) {
    unsafe {
        let mut t: StkId = ::core::ptr::null_mut::<TValue>();
        debug_assert!(
            (2 as ::core::ffi::c_long) < (*L).top.offset_from((*(*L).ci).func) as ::core::ffi::c_long
        );
        t = index2addr(L, idx) as StkId;
        debug_assert!(
            (*t).tt_ == 5 as ::core::ffi::c_int | (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int
        );
        let mut io2: *const TValue = (*L).top.offset(-(1 as ::core::ffi::c_int as isize)) as *const TValue;
        debug_assert!(
            (*t).tt_ == 5 as ::core::ffi::c_int | (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int
        );
        let mut io1: *mut TValue = luaH_set(
            L,
            &raw mut (*(*t).value_.gc).h,
            (*L).top.offset(-(2 as ::core::ffi::c_int as isize)) as *const TValue,
        );
        (*io1).value_ = (*io2).value_;
        (*io1).tt_ = (*io2).tt_;
        if !((*io1).tt_ & (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int == 0 || {
            debug_assert!((*io1).tt_ & (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int != 0);
            (*io1).tt_ & 0x3f as ::core::ffi::c_int == (*(*io1).value_.gc).gch.tt as ::core::ffi::c_int && {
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
        debug_assert!(
            (*t).tt_ == 5 as ::core::ffi::c_int | (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int
        );
        (*&raw mut (*(*t).value_.gc).h).flags = 0 as lu_byte;
        if (*(*L).top.offset(-(1 as ::core::ffi::c_int as isize))).tt_
            & (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int
            != 0
            && {
                debug_assert!(
                    (*(*L).top.offset(-(1 as ::core::ffi::c_int as isize))).tt_
                        & (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int
                        != 0
                );
                (*(*(*L).top.offset(-(1 as ::core::ffi::c_int as isize))).value_.gc)
                    .gch
                    .marked as ::core::ffi::c_int
                    & ((1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int
                        | (1 as ::core::ffi::c_int) << 1 as ::core::ffi::c_int)
                    != 0
            }
            && {
                debug_assert!((*t).tt_ & (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int != 0);
                (*(*t).value_.gc).gch.marked as ::core::ffi::c_int
                    & (1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int
                    != 0
            }
        {
            debug_assert!((*t).tt_ & (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int != 0);
            luaC_barrierback_(L, (*t).value_.gc);
        }
        (*L).top = (*L).top.offset(-(2 as ::core::ffi::c_int as isize));
    }
}
#[no_mangle]
pub unsafe extern "C" fn lua_rawseti(
    mut L: *mut lua_State,
    mut idx: ::core::ffi::c_int,
    mut n: ::core::ffi::c_int,
) {
    unsafe {
        let mut t: StkId = ::core::ptr::null_mut::<TValue>();
        debug_assert!(
            (1 as ::core::ffi::c_long) < (*L).top.offset_from((*(*L).ci).func) as ::core::ffi::c_long
        );
        t = index2addr(L, idx) as StkId;
        debug_assert!(
            (*t).tt_ == 5 as ::core::ffi::c_int | (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int
        );
        debug_assert!(
            (*t).tt_ == 5 as ::core::ffi::c_int | (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int
        );
        luaH_setint(
            L,
            &raw mut (*(*t).value_.gc).h,
            n,
            (*L).top.offset(-(1 as ::core::ffi::c_int as isize)),
        );
        if (*(*L).top.offset(-(1 as ::core::ffi::c_int as isize))).tt_
            & (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int
            != 0
            && {
                debug_assert!(
                    (*(*L).top.offset(-(1 as ::core::ffi::c_int as isize))).tt_
                        & (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int
                        != 0
                );
                (*(*(*L).top.offset(-(1 as ::core::ffi::c_int as isize))).value_.gc)
                    .gch
                    .marked as ::core::ffi::c_int
                    & ((1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int
                        | (1 as ::core::ffi::c_int) << 1 as ::core::ffi::c_int)
                    != 0
            }
            && {
                debug_assert!((*t).tt_ & (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int != 0);
                (*(*t).value_.gc).gch.marked as ::core::ffi::c_int
                    & (1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int
                    != 0
            }
        {
            debug_assert!((*t).tt_ & (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int != 0);
            luaC_barrierback_(L, (*t).value_.gc);
        }
        (*L).top = (*L).top.offset(-1);
    }
}
#[no_mangle]
pub unsafe extern "C" fn lua_rawsetp(
    mut L: *mut lua_State,
    mut idx: ::core::ffi::c_int,
    mut p: *const ::core::ffi::c_void,
) {
    unsafe {
        let mut t: StkId = ::core::ptr::null_mut::<TValue>();
        let mut k: TValue = lua_TValue {
            value_: Value {
                gc: ::core::ptr::null::<GCObject>() as *mut GCObject,
            },
            tt_: 0,
        };
        debug_assert!(
            (1 as ::core::ffi::c_long) < (*L).top.offset_from((*(*L).ci).func) as ::core::ffi::c_long
        );
        t = index2addr(L, idx) as StkId;
        debug_assert!(
            (*t).tt_ == 5 as ::core::ffi::c_int | (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int
        );
        let mut io: *mut TValue = &raw mut k;
        (*io).value_.p = p as *mut ::core::ffi::c_void;
        (*io).tt_ = 2 as ::core::ffi::c_int;
        let mut io2: *const TValue = (*L).top.offset(-(1 as ::core::ffi::c_int as isize)) as *const TValue;
        debug_assert!(
            (*t).tt_ == 5 as ::core::ffi::c_int | (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int
        );
        let mut io1: *mut TValue = luaH_set(L, &raw mut (*(*t).value_.gc).h, &raw mut k);
        (*io1).value_ = (*io2).value_;
        (*io1).tt_ = (*io2).tt_;
        if !((*io1).tt_ & (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int == 0 || {
            debug_assert!((*io1).tt_ & (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int != 0);
            (*io1).tt_ & 0x3f as ::core::ffi::c_int == (*(*io1).value_.gc).gch.tt as ::core::ffi::c_int && {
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
        if (*(*L).top.offset(-(1 as ::core::ffi::c_int as isize))).tt_
            & (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int
            != 0
            && {
                debug_assert!(
                    (*(*L).top.offset(-(1 as ::core::ffi::c_int as isize))).tt_
                        & (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int
                        != 0
                );
                (*(*(*L).top.offset(-(1 as ::core::ffi::c_int as isize))).value_.gc)
                    .gch
                    .marked as ::core::ffi::c_int
                    & ((1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int
                        | (1 as ::core::ffi::c_int) << 1 as ::core::ffi::c_int)
                    != 0
            }
            && {
                debug_assert!((*t).tt_ & (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int != 0);
                (*(*t).value_.gc).gch.marked as ::core::ffi::c_int
                    & (1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int
                    != 0
            }
        {
            debug_assert!((*t).tt_ & (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int != 0);
            luaC_barrierback_(L, (*t).value_.gc);
        }
        (*L).top = (*L).top.offset(-1);
    }
}
#[no_mangle]
pub unsafe extern "C" fn lua_setmetatable(
    mut L: *mut lua_State,
    mut objindex: ::core::ffi::c_int,
) -> ::core::ffi::c_int {
    unsafe {
        let mut obj: *mut TValue = ::core::ptr::null_mut::<TValue>();
        let mut mt: *mut Table = ::core::ptr::null_mut::<Table>();
        debug_assert!(
            (1 as ::core::ffi::c_long) < (*L).top.offset_from((*(*L).ci).func) as ::core::ffi::c_long
        );
        obj = index2addr(L, objindex);
        debug_assert!(obj != &raw const luaO_nilobject_ as *mut TValue);
        if (*(*L).top.offset(-(1 as ::core::ffi::c_int as isize))).tt_ == 0 as ::core::ffi::c_int {
            mt = ::core::ptr::null_mut::<Table>();
        } else {
            debug_assert!(
                (*(*L).top.offset(-(1 as ::core::ffi::c_int as isize))).tt_
                    == 5 as ::core::ffi::c_int | (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int
            );
            debug_assert!(
                (*(*L).top.offset(-(1 as ::core::ffi::c_int as isize))).tt_
                    == 5 as ::core::ffi::c_int | (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int
            );
            mt =
                &raw mut (*(*(*L).top.offset(-(1 as ::core::ffi::c_int as isize))).value_.gc).h as *mut Table;
        }
        match (*obj).tt_ & 0xf as ::core::ffi::c_int {
            5 => {
                debug_assert!(
                    (*obj).tt_
                        == 5 as ::core::ffi::c_int | (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int
                );
                let ref mut c2rust_fresh8 = (*&raw mut (*(*obj).value_.gc).h).metatable;
                *c2rust_fresh8 = mt as *mut Table;
                if !mt.is_null() {
                    if (*(mt as *mut GCObject)).gch.marked as ::core::ffi::c_int
                        & ((1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int
                            | (1 as ::core::ffi::c_int) << 1 as ::core::ffi::c_int)
                        != 0
                        && {
                            debug_assert!(
                                (*obj).tt_ & (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int != 0
                            );
                            (*(*obj).value_.gc).gch.marked as ::core::ffi::c_int
                                & (1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int
                                != 0
                        }
                    {
                        debug_assert!((*obj).tt_ & (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int != 0);
                        luaC_barrierback_(L, (*obj).value_.gc);
                    }
                    debug_assert!((*obj).tt_ & (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int != 0);
                    luaC_checkfinalizer(L, (*obj).value_.gc, mt);
                }
            }
            7 => {
                debug_assert!(
                    (*obj).tt_
                        == 7 as ::core::ffi::c_int | (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int
                );
                let ref mut c2rust_fresh9 = (*&raw mut (*(*obj).value_.gc).u).uv.metatable;
                *c2rust_fresh9 = mt as *mut Table;
                if !mt.is_null() {
                    if (*(mt as *mut GCObject)).gch.marked as ::core::ffi::c_int
                        & ((1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int
                            | (1 as ::core::ffi::c_int) << 1 as ::core::ffi::c_int)
                        != 0
                        && {
                            debug_assert!(
                                (*obj).tt_
                                    == 7 as ::core::ffi::c_int
                                        | (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int
                            );
                            (*(&raw mut (*(*obj).value_.gc).u as *mut GCObject)).gch.marked
                                as ::core::ffi::c_int
                                & (1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int
                                != 0
                        }
                    {
                        debug_assert!(
                            (*obj).tt_
                                == 7 as ::core::ffi::c_int
                                    | (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int
                        );
                        luaC_barrier_(
                            L,
                            &raw mut (*(*obj).value_.gc).u as *mut GCObject,
                            mt as *mut GCObject,
                        );
                    }
                    debug_assert!((*obj).tt_ & (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int != 0);
                    luaC_checkfinalizer(L, (*obj).value_.gc, mt);
                }
            }
            _ => {
                (*(*L).l_G).mt[((*obj).tt_ & 0xf as ::core::ffi::c_int) as usize] = mt as *mut Table;
            }
        }
        (*L).top = (*L).top.offset(-1);
        return 1 as ::core::ffi::c_int;
    }
}
#[no_mangle]
pub unsafe extern "C" fn lua_setuservalue(mut L: *mut lua_State, mut idx: ::core::ffi::c_int) {
    unsafe {
        let mut o: StkId = ::core::ptr::null_mut::<TValue>();
        debug_assert!(
            (1 as ::core::ffi::c_long) < (*L).top.offset_from((*(*L).ci).func) as ::core::ffi::c_long
        );
        o = index2addr(L, idx) as StkId;
        debug_assert!(o != &raw const luaO_nilobject_ as StkId);
        debug_assert!(
            (*o).tt_ == 7 as ::core::ffi::c_int | (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int
        );
        if (*(*L).top.offset(-(1 as ::core::ffi::c_int as isize))).tt_ == 0 as ::core::ffi::c_int {
            debug_assert!(
                (*o).tt_ == 7 as ::core::ffi::c_int | (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int
            );
            let ref mut c2rust_fresh10 = (*&raw mut (*(*o).value_.gc).u).uv.env;
            *c2rust_fresh10 = ::core::ptr::null_mut::<Table>();
        } else {
            debug_assert!(
                (*(*L).top.offset(-(1 as ::core::ffi::c_int as isize))).tt_
                    == 5 as ::core::ffi::c_int | (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int
            );
            debug_assert!(
                (*(*L).top.offset(-(1 as ::core::ffi::c_int as isize))).tt_
                    == 5 as ::core::ffi::c_int | (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int
            );
            debug_assert!(
                (*o).tt_ == 7 as ::core::ffi::c_int | (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int
            );
            let ref mut c2rust_fresh11 = (*&raw mut (*(*o).value_.gc).u).uv.env;
            *c2rust_fresh11 = &raw mut (*(*(*L).top.offset(-(1 as ::core::ffi::c_int as isize))).value_.gc).h;
            debug_assert!(
                (*(*L).top.offset(-(1 as ::core::ffi::c_int as isize))).tt_
                    == 5 as ::core::ffi::c_int | (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int
            );
            if (*(&raw mut (*(*(*L).top.offset(-(1 as ::core::ffi::c_int as isize))).value_.gc).h
                as *mut GCObject))
                .gch
                .marked as ::core::ffi::c_int
                & ((1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int
                    | (1 as ::core::ffi::c_int) << 1 as ::core::ffi::c_int)
                != 0
                && {
                    debug_assert!((*o).tt_ & (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int != 0);
                    (*(*o).value_.gc).gch.marked as ::core::ffi::c_int
                        & (1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int
                        != 0
                }
            {
                debug_assert!((*o).tt_ & (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int != 0);
                debug_assert!(
                    (*(*L).top.offset(-(1 as ::core::ffi::c_int as isize))).tt_
                        == 5 as ::core::ffi::c_int | (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int
                );
                luaC_barrier_(
                    L,
                    (*o).value_.gc,
                    &raw mut (*(*(*L).top.offset(-(1 as ::core::ffi::c_int as isize))).value_.gc).h
                        as *mut GCObject,
                );
            }
        }
        (*L).top = (*L).top.offset(-1);
    }
}
#[no_mangle]
pub unsafe extern "C" fn lua_getctx(
    mut L: *mut lua_State,
    mut ctx: *mut ::core::ffi::c_int,
) -> ::core::ffi::c_int {
    unsafe {
        if (*(*L).ci).callstatus as ::core::ffi::c_int & (1 as ::core::ffi::c_int) << 3 as ::core::ffi::c_int
            != 0
        {
            if !ctx.is_null() {
                *ctx = (*(*L).ci).u.c.ctx;
            }
            return (*(*L).ci).u.c.status as ::core::ffi::c_int;
        } else {
            return 0 as ::core::ffi::c_int;
        };
    }
}
#[no_mangle]
pub unsafe extern "C" fn lua_callk(
    mut L: *mut lua_State,
    mut nargs: ::core::ffi::c_int,
    mut nresults: ::core::ffi::c_int,
    mut ctx: ::core::ffi::c_int,
    mut k: lua_CFunction,
) {
    unsafe {
        let mut func: StkId = ::core::ptr::null_mut::<TValue>();
        debug_assert!(
            k.is_none()
                || (*(*L).ci).callstatus as ::core::ffi::c_int
                    & (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int
                    == 0
        );
        debug_assert!(
            ((nargs + 1 as ::core::ffi::c_int) as ::core::ffi::c_long)
                < (*L).top.offset_from((*(*L).ci).func) as ::core::ffi::c_long
        );
        debug_assert!((*L).status as ::core::ffi::c_int == 0 as ::core::ffi::c_int);
        debug_assert!(
            nresults == -(1 as ::core::ffi::c_int)
                || (*(*L).ci).top.offset_from((*L).top) as ::core::ffi::c_long
                    >= (nresults - nargs) as ::core::ffi::c_long
        );
        func = (*L).top.offset(-((nargs + 1 as ::core::ffi::c_int) as isize));
        if k.is_some() && (*L).nny as ::core::ffi::c_int == 0 as ::core::ffi::c_int {
            (*(*L).ci).u.c.k = k;
            (*(*L).ci).u.c.ctx = ctx;
            luaD_call(L, func, nresults, 1 as ::core::ffi::c_int);
        } else {
            luaD_call(L, func, nresults, 0 as ::core::ffi::c_int);
        }
        if nresults == -(1 as ::core::ffi::c_int) && (*(*L).ci).top < (*L).top {
            (*(*L).ci).top = (*L).top;
        }
    }
}
unsafe extern "C" fn f_call(mut L: *mut lua_State, mut ud: *mut ::core::ffi::c_void) {
    unsafe {
        let mut c: *mut CallS = ud as *mut CallS;
        luaD_call(L, (*c).func, (*c).nresults, 0 as ::core::ffi::c_int);
    }
}
#[no_mangle]
pub unsafe extern "C" fn lua_pcallk(
    mut L: *mut lua_State,
    mut nargs: ::core::ffi::c_int,
    mut nresults: ::core::ffi::c_int,
    mut errfunc: ::core::ffi::c_int,
    mut ctx: ::core::ffi::c_int,
    mut k: lua_CFunction,
) -> ::core::ffi::c_int {
    unsafe {
        let mut c: CallS = CallS {
            func: ::core::ptr::null_mut::<TValue>(),
            nresults: 0,
        };
        let mut status: ::core::ffi::c_int = 0;
        let mut func: ptrdiff_t = 0;
        debug_assert!(
            k.is_none()
                || (*(*L).ci).callstatus as ::core::ffi::c_int
                    & (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int
                    == 0
        );
        debug_assert!(
            ((nargs + 1 as ::core::ffi::c_int) as ::core::ffi::c_long)
                < (*L).top.offset_from((*(*L).ci).func) as ::core::ffi::c_long
        );
        debug_assert!((*L).status as ::core::ffi::c_int == 0 as ::core::ffi::c_int);
        debug_assert!(
            nresults == -(1 as ::core::ffi::c_int)
                || (*(*L).ci).top.offset_from((*L).top) as ::core::ffi::c_long
                    >= (nresults - nargs) as ::core::ffi::c_long
        );
        if errfunc == 0 as ::core::ffi::c_int {
            func = 0 as ptrdiff_t;
        } else {
            let mut o: StkId = index2addr(L, errfunc) as StkId;
            debug_assert!(o != &raw const luaO_nilobject_ as StkId);
            func = (o as *mut ::core::ffi::c_char).offset_from((*L).stack as *mut ::core::ffi::c_char)
                as ::core::ffi::c_long as ptrdiff_t;
        }
        c.func = (*L).top.offset(-((nargs + 1 as ::core::ffi::c_int) as isize));
        if k.is_none() || (*L).nny as ::core::ffi::c_int > 0 as ::core::ffi::c_int {
            c.nresults = nresults;
            status = luaD_pcall(
                L,
                Some(f_call as unsafe extern "C" fn(*mut lua_State, *mut ::core::ffi::c_void) -> ()),
                &raw mut c as *mut ::core::ffi::c_void,
                (c.func as *mut ::core::ffi::c_char).offset_from((*L).stack as *mut ::core::ffi::c_char)
                    as ptrdiff_t,
                func,
            );
        } else {
            let mut ci: *mut CallInfo = (*L).ci;
            (*ci).u.c.k = k;
            (*ci).u.c.ctx = ctx;
            (*ci).extra = (c.func as *mut ::core::ffi::c_char)
                .offset_from((*L).stack as *mut ::core::ffi::c_char)
                as ::core::ffi::c_long as ptrdiff_t;
            (*ci).u.c.old_allowhook = (*L).allowhook;
            (*ci).u.c.old_errfunc = (*L).errfunc;
            (*L).errfunc = func;
            (*ci).callstatus = ((*ci).callstatus as ::core::ffi::c_int
                | (1 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int)
                as lu_byte;
            luaD_call(L, c.func, nresults, 1 as ::core::ffi::c_int);
            (*ci).callstatus = ((*ci).callstatus as ::core::ffi::c_int
                & !((1 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int))
                as lu_byte;
            (*L).errfunc = (*ci).u.c.old_errfunc;
            status = 0 as ::core::ffi::c_int;
        }
        if nresults == -(1 as ::core::ffi::c_int) && (*(*L).ci).top < (*L).top {
            (*(*L).ci).top = (*L).top;
        }
        return status;
    }
}
#[no_mangle]
pub unsafe extern "C" fn lua_load(
    mut L: *mut lua_State,
    mut reader: lua_Reader,
    mut data: *mut ::core::ffi::c_void,
    mut chunkname: *const ::core::ffi::c_char,
    mut mode: *const ::core::ffi::c_char,
) -> ::core::ffi::c_int {
    unsafe {
        let mut z: ZIO = Zio {
            n: 0,
            p: ::core::ptr::null::<::core::ffi::c_char>(),
            reader: None,
            data: ::core::ptr::null_mut::<::core::ffi::c_void>(),
            L: ::core::ptr::null_mut::<lua_State>(),
        };
        let mut status: ::core::ffi::c_int = 0;
        if chunkname.is_null() {
            chunkname = b"?\0".as_ptr() as *const ::core::ffi::c_char;
        }
        luaZ_init(L, &raw mut z, reader, data);
        status = luaD_protectedparser(L, &raw mut z, chunkname, mode);
        if status == 0 as ::core::ffi::c_int {
            debug_assert!(
                (*(*L).top.offset(-(1 as ::core::ffi::c_int as isize))).tt_
                    == 6 as ::core::ffi::c_int
                        | (0 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int
                        | (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int
            );
            let mut f: *mut LClosure =
                &raw mut (*(*(*L).top.offset(-(1 as ::core::ffi::c_int as isize))).value_.gc)
                    .cl
                    .l;
            if (*f).nupvalues as ::core::ffi::c_int == 1 as ::core::ffi::c_int {
                debug_assert!(
                    (*(*L).l_G).l_registry.tt_
                        == 5 as ::core::ffi::c_int | (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int
                );
                let mut reg: *mut Table = &raw mut (*(*(*L).l_G).l_registry.value_.gc).h;
                let mut gt: *const TValue = luaH_getint(L, reg, 2 as ::core::ffi::c_int);
                let mut io2: *const TValue = gt;
                let mut io1: *mut TValue =
                    (**(&raw mut (*f).upvals as *mut *mut UpVal).offset(0 as ::core::ffi::c_int as isize)).v;
                (*io1).value_ = (*io2).value_;
                (*io1).tt_ = (*io2).tt_;
                if !((*io1).tt_ & (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int == 0 || {
                    debug_assert!((*io1).tt_ & (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int != 0);
                    (*io1).tt_ & 0x3f as ::core::ffi::c_int
                        == (*(*io1).value_.gc).gch.tt as ::core::ffi::c_int
                        && {
                            debug_assert!(
                                (*io1).tt_ & (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int != 0
                            );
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
                if (*gt).tt_ & (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int != 0
                    && {
                        debug_assert!((*gt).tt_ & (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int != 0);
                        (*(*gt).value_.gc).gch.marked as ::core::ffi::c_int
                            & ((1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 1 as ::core::ffi::c_int)
                            != 0
                    }
                    && (*(*(&raw mut (*f).upvals as *mut *mut UpVal).offset(0 as ::core::ffi::c_int as isize)
                        as *mut GCObject))
                        .gch
                        .marked as ::core::ffi::c_int
                        & (1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int
                        != 0
                {
                    debug_assert!((*gt).tt_ & (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int != 0);
                    luaC_barrier_(
                        L,
                        *(&raw mut (*f).upvals as *mut *mut UpVal).offset(0 as ::core::ffi::c_int as isize)
                            as *mut GCObject,
                        (*gt).value_.gc,
                    );
                }
            }
        }
        return status;
    }
}
#[no_mangle]
pub unsafe extern "C" fn lua_dump(
    mut L: *mut lua_State,
    mut writer: lua_Writer,
    mut data: *mut ::core::ffi::c_void,
) -> ::core::ffi::c_int {
    unsafe {
        let mut status: ::core::ffi::c_int = 0;
        let mut o: *mut TValue = ::core::ptr::null_mut::<TValue>();
        debug_assert!(
            (1 as ::core::ffi::c_long) < (*L).top.offset_from((*(*L).ci).func) as ::core::ffi::c_long
        );
        o = (*L).top.offset(-(1 as ::core::ffi::c_int as isize)) as *mut TValue;
        if (*o).tt_
            == 6 as ::core::ffi::c_int
                | (0 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int
                | (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int
        {
            debug_assert!(
                (*o).tt_
                    == 6 as ::core::ffi::c_int
                        | (0 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int
                        | (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int
            );
            status = luaU_dump(
                L,
                (*&raw mut (*(*o).value_.gc).cl.l).p,
                writer,
                data,
                0 as ::core::ffi::c_int,
            );
        } else {
            status = 1 as ::core::ffi::c_int;
        }
        return status;
    }
}
#[no_mangle]
pub unsafe extern "C" fn lua_status(mut L: *mut lua_State) -> ::core::ffi::c_int {
    unsafe {
        return (*L).status as ::core::ffi::c_int;
    }
}
#[no_mangle]
pub unsafe extern "C" fn lua_gc(
    mut L: *mut lua_State,
    mut what: ::core::ffi::c_int,
    mut data: ::core::ffi::c_int,
) -> ::core::ffi::c_int {
    unsafe {
        let mut res: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
        let mut g: *mut global_State = ::core::ptr::null_mut::<global_State>();
        g = (*L).l_G;
        if (*g).gcblocked != 0 {
            return -(1 as ::core::ffi::c_int);
        }
        match what {
            0 => {
                (*g).gcrunning = 0 as lu_byte;
            }
            1 => {
                luaE_setdebt(g, 0 as l_mem);
                (*g).gcrunning = 1 as lu_byte;
            }
            2 => {
                luaC_fullgc(L, 0 as ::core::ffi::c_int);
            }
            3 => {
                res = ((*g).totalbytes.wrapping_add((*g).GCdebt as lu_mem) >> 10 as ::core::ffi::c_int)
                    as ::core::ffi::c_int;
            }
            4 => {
                res = ((*g).totalbytes.wrapping_add((*g).GCdebt as lu_mem) & 0x3ff as lu_mem)
                    as ::core::ffi::c_int;
            }
            5 => {
                if (*g).gckind as ::core::ffi::c_int == 2 as ::core::ffi::c_int {
                    res = ((*g).GCestimate == 0 as lu_mem) as ::core::ffi::c_int;
                    luaC_forcestep(L);
                } else {
                    let mut debt: lu_mem = (data as lu_mem).wrapping_mul(1024 as lu_mem).wrapping_sub(
                        (100 as usize).wrapping_mul(::core::mem::size_of::<TString>() as usize)
                            as ::core::ffi::c_int as lu_mem,
                    );
                    if (*g).gcrunning != 0 {
                        debt = debt.wrapping_add((*g).GCdebt as lu_mem);
                    }
                    luaE_setdebt(g, debt as l_mem);
                    luaC_forcestep(L);
                    if (*g).gcstate as ::core::ffi::c_int == 5 as ::core::ffi::c_int {
                        res = 1 as ::core::ffi::c_int;
                    }
                }
            }
            6 => {
                res = (*g).gcpause;
                (*g).gcpause = data;
            }
            8 => {
                res = (*g).gcmajorinc;
                (*g).gcmajorinc = data;
            }
            7 => {
                res = (*g).gcstepmul;
                (*g).gcstepmul = data;
            }
            9 => {
                res = (*g).gcrunning as ::core::ffi::c_int;
            }
            10 => {
                luaC_changemode(L, 2 as ::core::ffi::c_int);
            }
            11 => {
                luaC_changemode(L, 0 as ::core::ffi::c_int);
            }
            _ => {
                res = -(1 as ::core::ffi::c_int);
            }
        }
        return res;
    }
}
#[no_mangle]
pub unsafe extern "C" fn lua_error(mut L: *mut lua_State) -> ::core::ffi::c_int {
    unsafe {
        debug_assert!(
            (1 as ::core::ffi::c_long) < (*L).top.offset_from((*(*L).ci).func) as ::core::ffi::c_long
        );
        luaG_errormsg(L);
    }
}
#[no_mangle]
pub unsafe extern "C" fn lua_next(mut L: *mut lua_State, mut idx: ::core::ffi::c_int) -> ::core::ffi::c_int {
    unsafe {
        let mut t: StkId = ::core::ptr::null_mut::<TValue>();
        let mut more: ::core::ffi::c_int = 0;
        checkstack_locked(L, 1 as ::core::ffi::c_int);
        t = index2addr(L, idx) as StkId;
        debug_assert!(
            (*t).tt_ == 5 as ::core::ffi::c_int | (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int
        );
        debug_assert!(
            (*t).tt_ == 5 as ::core::ffi::c_int | (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int
        );
        more = luaH_next(
            L,
            &raw mut (*(*t).value_.gc).h,
            (*L).top.offset(-(1 as ::core::ffi::c_int as isize)),
        );
        if more != 0 {
            (*L).top = (*L).top.offset(1);
            debug_assert!((*L).top <= (*(*L).ci).top);
        } else {
            (*L).top = (*L).top.offset(-(1 as ::core::ffi::c_int as isize));
        }
        return more;
    }
}
#[no_mangle]
pub unsafe extern "C" fn lua_tablesize(
    mut L: *mut lua_State,
    mut idx: ::core::ffi::c_int,
    mut fuzzy: ::core::ffi::c_int,
) -> ::core::ffi::c_int {
    unsafe {
        let mut t: StkId = ::core::ptr::null_mut::<TValue>();
        let mut result: ::core::ffi::c_int = 0;
        t = index2addr(L, idx) as StkId;
        debug_assert!(
            (*t).tt_ == 5 as ::core::ffi::c_int | (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int
        );
        debug_assert!(
            (*t).tt_ == 5 as ::core::ffi::c_int | (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int
        );
        result = luaH_size(&raw mut (*(*t).value_.gc).h, fuzzy);
        return result;
    }
}
#[no_mangle]
pub unsafe extern "C" fn lua_getnparams(
    mut L: *mut lua_State,
    mut idx: ::core::ffi::c_int,
) -> ::core::ffi::c_int {
    unsafe {
        let mut f: StkId = index2addr(L, idx) as StkId;
        debug_assert!((*f).tt_ & 0xf as ::core::ffi::c_int == 6 as ::core::ffi::c_int);
        let mut result: ::core::ffi::c_int = -(1 as ::core::ffi::c_int);
        if (*f).tt_
            == 6 as ::core::ffi::c_int
                | (0 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int
                | (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int
        {
            debug_assert!(
                (*f).tt_
                    == 6 as ::core::ffi::c_int
                        | (0 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int
                        | (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int
            );
            let mut proto: *mut Proto = (*&raw mut (*(*f).value_.gc).cl.l).p as *mut Proto;
            if (*proto).is_vararg == 0 {
                result = (*proto).numparams as ::core::ffi::c_int;
            }
        }
        return result;
    }
}
#[no_mangle]
pub unsafe extern "C" fn lua_tableresize(
    mut L: *mut lua_State,
    mut idx: ::core::ffi::c_int,
    mut narr: ::core::ffi::c_int,
    mut nrec: ::core::ffi::c_int,
) {
    unsafe {
        let mut t: StkId = index2addr(L, idx) as StkId;
        debug_assert!(
            (*t).tt_ == 5 as ::core::ffi::c_int | (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int
        );
        debug_assert!(
            (*t).tt_ == 5 as ::core::ffi::c_int | (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int
        );
        luaH_resize(L, &raw mut (*(*t).value_.gc).h, narr, nrec);
    }
}
#[no_mangle]
pub unsafe extern "C" fn lua_concat(mut L: *mut lua_State, mut n: ::core::ffi::c_int) {
    unsafe {
        debug_assert!(
            (n as ::core::ffi::c_long) < (*L).top.offset_from((*(*L).ci).func) as ::core::ffi::c_long
        );
        if n >= 2 as ::core::ffi::c_int {
            if (*(*L).l_G).GCdebt > 0 as l_mem {
                luaC_step(L);
            }
            luaV_concat(L, n);
        } else if n == 0 as ::core::ffi::c_int {
            checkstack_locked(L, 1 as ::core::ffi::c_int);
            let mut io: *mut TValue = (*L).top as *mut TValue;
            let mut x_: *mut TString =
                luaS_newlstr(L, b"\0".as_ptr() as *const ::core::ffi::c_char, 0 as size_t);
            (*io).value_.gc = x_ as *mut GCObject;
            (*io).tt_ =
                (*x_).tsv.tt as ::core::ffi::c_int | (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int;
            if !((*io).tt_ & (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int == 0 || {
                debug_assert!((*io).tt_ & (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int != 0);
                (*io).tt_ & 0x3f as ::core::ffi::c_int == (*(*io).value_.gc).gch.tt as ::core::ffi::c_int && {
                    debug_assert!((*io).tt_ & (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int != 0);
                    ((*(*io).value_.gc).gch.marked as ::core::ffi::c_int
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
            (*L).top = (*L).top.offset(1);
            debug_assert!((*L).top <= (*(*L).ci).top);
        }
    }
}
#[no_mangle]
pub unsafe extern "C" fn lua_len(mut L: *mut lua_State, mut idx: ::core::ffi::c_int) {
    unsafe {
        let mut t: StkId = ::core::ptr::null_mut::<TValue>();
        checkstack_locked(L, 1 as ::core::ffi::c_int);
        t = index2addr(L, idx) as StkId;
        luaV_objlen(L, (*L).top, t as *const TValue);
        (*L).top = (*L).top.offset(1);
        debug_assert!((*L).top <= (*(*L).ci).top);
    }
}
#[no_mangle]
pub unsafe extern "C" fn lua_getallocf(
    mut L: *mut lua_State,
    mut ud: *mut *mut ::core::ffi::c_void,
) -> lua_Alloc {
    unsafe {
        let mut f: lua_Alloc = None;
        if !ud.is_null() {
            *ud = (*(*L).l_G).ud;
        }
        f = (*(*L).l_G).frealloc;
        return f;
    }
}
#[no_mangle]
pub unsafe extern "C" fn lua_setallocf(
    mut L: *mut lua_State,
    mut f: lua_Alloc,
    mut ud: *mut ::core::ffi::c_void,
) {
    unsafe {
        if crate::dlua_alloc::is_thread_bump_alloc((*(*L).l_G).frealloc) {
            crate::dlua_alloc::fatal("lua_setallocf is not supported for TLS allocator-backed dlua states");
        }
        (*(*L).l_G).ud = ud;
        (*(*L).l_G).frealloc = f;
    }
}
#[no_mangle]
pub unsafe extern "C" fn lua_newuserdata(
    mut L: *mut lua_State,
    mut size: size_t,
) -> *mut ::core::ffi::c_void {
    unsafe {
        let mut u: *mut Udata = ::core::ptr::null_mut::<Udata>();
        if (*(*L).l_G).GCdebt > 0 as l_mem {
            luaC_step(L);
        }
        u = luaS_newudata(L, size, ::core::ptr::null_mut::<Table>());
        checkstack_locked(L, 1 as ::core::ffi::c_int);
        let mut io: *mut TValue = (*L).top as *mut TValue;
        (*io).value_.gc = u as *mut GCObject;
        (*io).tt_ = 7 as ::core::ffi::c_int | (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int;
        if !((*io).tt_ & (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int == 0 || {
            debug_assert!((*io).tt_ & (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int != 0);
            (*io).tt_ & 0x3f as ::core::ffi::c_int == (*(*io).value_.gc).gch.tt as ::core::ffi::c_int && {
                debug_assert!((*io).tt_ & (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int != 0);
                ((*(*io).value_.gc).gch.marked as ::core::ffi::c_int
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
        (*L).top = (*L).top.offset(1);
        debug_assert!((*L).top <= (*(*L).ci).top);
        return u.offset(1 as ::core::ffi::c_int as isize) as *mut ::core::ffi::c_void;
    }
}
unsafe extern "C" fn aux_upvalue(
    mut fi: StkId,
    mut n: ::core::ffi::c_int,
    mut val: *mut *mut TValue,
    mut owner: *mut *mut GCObject,
) -> *const ::core::ffi::c_char {
    unsafe {
        match (*fi).tt_ & 0x3f as ::core::ffi::c_int {
            38 => {
                debug_assert!(
                    (*fi).tt_
                        == 6 as ::core::ffi::c_int
                            | (2 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int
                            | (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int
                );
                let mut f: *mut CClosure = &raw mut (*(*fi).value_.gc).cl.c;
                if !(1 as ::core::ffi::c_int <= n && n <= (*f).nupvalues as ::core::ffi::c_int) {
                    return ::core::ptr::null::<::core::ffi::c_char>();
                }
                *val = (&raw mut (*f).upvalue as *mut TValue).offset((n - 1 as ::core::ffi::c_int) as isize)
                    as *mut TValue;
                if !owner.is_null() {
                    *owner = f as *mut GCObject;
                }
                return b"\0".as_ptr() as *const ::core::ffi::c_char;
            }
            6 => {
                debug_assert!(
                    (*fi).tt_
                        == 6 as ::core::ffi::c_int
                            | (0 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int
                            | (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int
                );
                let mut f_0: *mut LClosure = &raw mut (*(*fi).value_.gc).cl.l;
                let mut name: *mut TString = ::core::ptr::null_mut::<TString>();
                let mut p: *mut Proto = (*f_0).p as *mut Proto;
                if !(1 as ::core::ffi::c_int <= n && n <= (*p).sizeupvalues) {
                    return ::core::ptr::null::<::core::ffi::c_char>();
                }
                *val = (**(&raw mut (*f_0).upvals as *mut *mut UpVal)
                    .offset((n - 1 as ::core::ffi::c_int) as isize))
                .v;
                if !owner.is_null() {
                    *owner = *(&raw mut (*f_0).upvals as *mut *mut UpVal)
                        .offset((n - 1 as ::core::ffi::c_int) as isize)
                        as *mut GCObject;
                }
                name = (*(*p).upvalues.offset((n - 1 as ::core::ffi::c_int) as isize)).name;
                return if name.is_null() {
                    b"\0".as_ptr() as *const ::core::ffi::c_char
                } else {
                    name.offset(1 as ::core::ffi::c_int as isize) as *const ::core::ffi::c_char
                };
            }
            _ => return ::core::ptr::null::<::core::ffi::c_char>(),
        };
    }
}
#[no_mangle]
pub unsafe extern "C" fn lua_getupvalue(
    mut L: *mut lua_State,
    mut funcindex: ::core::ffi::c_int,
    mut n: ::core::ffi::c_int,
) -> *const ::core::ffi::c_char {
    unsafe {
        let mut name: *const ::core::ffi::c_char = ::core::ptr::null::<::core::ffi::c_char>();
        let mut val: *mut TValue = ::core::ptr::null_mut::<TValue>();
        name = aux_upvalue(
            index2addr(L, funcindex) as StkId,
            n,
            &raw mut val,
            ::core::ptr::null_mut::<*mut GCObject>(),
        );
        if !name.is_null() {
            checkstack_locked(L, 1 as ::core::ffi::c_int);
            let mut io2: *const TValue = val;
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
            (*L).top = (*L).top.offset(1);
            debug_assert!((*L).top <= (*(*L).ci).top);
        }
        return name;
    }
}
#[no_mangle]
pub unsafe extern "C" fn lua_setupvalue(
    mut L: *mut lua_State,
    mut funcindex: ::core::ffi::c_int,
    mut n: ::core::ffi::c_int,
) -> *const ::core::ffi::c_char {
    unsafe {
        let mut name: *const ::core::ffi::c_char = ::core::ptr::null::<::core::ffi::c_char>();
        let mut val: *mut TValue = ::core::ptr::null_mut::<TValue>();
        let mut owner: *mut GCObject = ::core::ptr::null_mut::<GCObject>();
        let mut fi: StkId = ::core::ptr::null_mut::<TValue>();
        fi = index2addr(L, funcindex) as StkId;
        debug_assert!(
            (1 as ::core::ffi::c_long) < (*L).top.offset_from((*(*L).ci).func) as ::core::ffi::c_long
        );
        name = aux_upvalue(fi, n, &raw mut val, &raw mut owner);
        if !name.is_null() {
            (*L).top = (*L).top.offset(-1);
            let mut io2: *const TValue = (*L).top as *const TValue;
            let mut io1: *mut TValue = val;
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
            if (*(*L).top).tt_ & (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int != 0
                && {
                    debug_assert!(
                        (*(*L).top).tt_ & (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int != 0
                    );
                    (*(*(*L).top).value_.gc).gch.marked as ::core::ffi::c_int
                        & ((1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int
                            | (1 as ::core::ffi::c_int) << 1 as ::core::ffi::c_int)
                        != 0
                }
                && (*owner).gch.marked as ::core::ffi::c_int
                    & (1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int
                    != 0
            {
                debug_assert!((*(*L).top).tt_ & (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int != 0);
                luaC_barrier_(L, owner, (*(*L).top).value_.gc);
            }
        }
        return name;
    }
}
unsafe extern "C" fn getupvalref(
    mut L: *mut lua_State,
    mut fidx: ::core::ffi::c_int,
    mut n: ::core::ffi::c_int,
    mut pf: *mut *mut LClosure,
) -> *mut *mut UpVal {
    unsafe {
        let mut f: *mut LClosure = ::core::ptr::null_mut::<LClosure>();
        let mut fi: StkId = index2addr(L, fidx) as StkId;
        debug_assert!(
            (*fi).tt_
                == 6 as ::core::ffi::c_int
                    | (0 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int
                    | (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int
        );
        debug_assert!(
            (*fi).tt_
                == 6 as ::core::ffi::c_int
                    | (0 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int
                    | (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int
        );
        f = &raw mut (*(*fi).value_.gc).cl.l;
        debug_assert!(1 as ::core::ffi::c_int <= n && n <= (*(*f).p).sizeupvalues);
        if !pf.is_null() {
            *pf = f;
        }
        return (&raw mut (*f).upvals as *mut *mut UpVal).offset((n - 1 as ::core::ffi::c_int) as isize)
            as *mut *mut UpVal;
    }
}
#[no_mangle]
pub unsafe extern "C" fn lua_upvalueid(
    mut L: *mut lua_State,
    mut fidx: ::core::ffi::c_int,
    mut n: ::core::ffi::c_int,
) -> *mut ::core::ffi::c_void {
    unsafe {
        let mut fi: StkId = index2addr(L, fidx) as StkId;
        match (*fi).tt_ & 0x3f as ::core::ffi::c_int {
            6 => {
                return *getupvalref(L, fidx, n, ::core::ptr::null_mut::<*mut LClosure>())
                    as *mut ::core::ffi::c_void;
            }
            38 => {
                debug_assert!(
                    (*fi).tt_
                        == 6 as ::core::ffi::c_int
                            | (2 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int
                            | (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int
                );
                let mut f: *mut CClosure = &raw mut (*(*fi).value_.gc).cl.c;
                debug_assert!(1 as ::core::ffi::c_int <= n && n <= (*f).nupvalues as ::core::ffi::c_int);
                return (&raw mut (*f).upvalue as *mut TValue).offset((n - 1 as ::core::ffi::c_int) as isize)
                    as *mut TValue as *mut ::core::ffi::c_void;
            }
            _ => {
                debug_assert!(0 as ::core::ffi::c_int != 0);
                return ::core::ptr::null_mut::<::core::ffi::c_void>();
            }
        };
    }
}
#[no_mangle]
pub unsafe extern "C" fn lua_upvaluejoin(
    mut L: *mut lua_State,
    mut fidx1: ::core::ffi::c_int,
    mut n1: ::core::ffi::c_int,
    mut fidx2: ::core::ffi::c_int,
    mut n2: ::core::ffi::c_int,
) {
    unsafe {
        let mut f1: *mut LClosure = ::core::ptr::null_mut::<LClosure>();
        let mut up1: *mut *mut UpVal = getupvalref(L, fidx1, n1, &raw mut f1);
        let mut up2: *mut *mut UpVal = getupvalref(L, fidx2, n2, ::core::ptr::null_mut::<*mut LClosure>());
        *up1 = *up2;
        if (*(*up2 as *mut GCObject)).gch.marked as ::core::ffi::c_int
            & ((1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int
                | (1 as ::core::ffi::c_int) << 1 as ::core::ffi::c_int)
            != 0
            && (*(f1 as *mut GCObject)).gch.marked as ::core::ffi::c_int
                & (1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int
                != 0
        {
            luaC_barrier_(L, f1 as *mut GCObject, *up2 as *mut GCObject);
        }
    }
}
