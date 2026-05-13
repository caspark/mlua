pub use crate::ffi::c::{__builtin_va_list, __va_list_tag, va_list};
use crate::ffi::c::{strchr, strcmp};
use crate::ffi::lua_core::{
    luaD_call, luaD_growstack, luaD_throw, luaF_getlocalname, luaH_new, luaH_setint, luaO_chunkid,
    luaV_tonumber,
};
use crate::ffi::lua_statics::{luaP_opmodes, luaT_typenames_};
pub use crate::ldo::{
    global_State, l_mem, lu_byte, lu_int32, lu_mem, lua_Alloc, lua_CFunction, lua_Debug, lua_Hook,
    lua_Number, lua_State, lua_TValue, lua_longjmp, ptrdiff_t, size_t, stringtable, CClosure, CallInfo,
    CallInfoC, CallInfoLua, CallInfoUnion, Closure, GCObject, GCheader, Instruction, LClosure, L_Umaxalign,
    LocVar, Mbuffer, Node, OpCode, Proto, StkId, TKey, TKeyNodeKey, TString, TStringHeader, TValue, Table,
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
pub const OP_CONCAT: OpCode = 22;
pub const OP_LE: OpCode = 26;
pub const OP_LT: OpCode = 25;
pub const OP_LEN: OpCode = 21;
pub const OP_UNM: OpCode = 19;
pub const OP_POW: OpCode = 18;
pub const OP_MOD: OpCode = 17;
pub const OP_DIV: OpCode = 16;
pub const OP_MUL: OpCode = 15;
pub const OP_SUB: OpCode = 14;
pub const OP_ADD: OpCode = 13;
pub const OP_EQ: OpCode = 24;
pub const OP_SETTABLE: OpCode = 10;
pub const OP_SETTABUP: OpCode = 8;
pub const OP_GETTABLE: OpCode = 7;
pub const OP_GETTABUP: OpCode = 6;
pub const OP_SELF: OpCode = 12;
pub const OP_TFORCALL: OpCode = 34;
pub const OP_LOADK: OpCode = 1;
pub const OP_EXTRAARG: OpCode = 39;
pub const OP_VARARG: OpCode = 38;
pub const OP_CLOSURE: OpCode = 37;
pub const OP_SETLIST: OpCode = 36;
pub const OP_TFORLOOP: OpCode = 35;
pub const OP_FORPREP: OpCode = 33;
pub const OP_FORLOOP: OpCode = 32;
pub const OP_RETURN: OpCode = 31;
pub const OP_TAILCALL: OpCode = 30;
pub const OP_CALL: OpCode = 29;
pub const OP_TESTSET: OpCode = 28;
pub const OP_TEST: OpCode = 27;
pub const OP_JMP: OpCode = 23;
pub const OP_NOT: OpCode = 20;
pub const OP_NEWTABLE: OpCode = 11;
pub const OP_SETUPVAL: OpCode = 9;
pub const OP_GETUPVAL: OpCode = 5;
pub const OP_LOADNIL: OpCode = 4;
pub const OP_LOADBOOL: OpCode = 3;
pub const OP_LOADKX: OpCode = 2;
pub const OP_MOVE: OpCode = 0;
unsafe extern "C" fn currentpc(mut ci: *mut CallInfo) -> ::core::ffi::c_int {
    unsafe {
        debug_assert!(
            (*ci).callstatus as ::core::ffi::c_int & (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int
                != 0
        );
        debug_assert!(
            (*(*ci).func).tt_
                == 6 as ::core::ffi::c_int
                    | (0 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int
                    | (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int
        );
        return (*ci)
            .u
            .l
            .savedpc
            .offset_from((*(*&raw mut (*(*(*ci).func).value_.gc).cl.l).p).code)
            as ::core::ffi::c_long as ::core::ffi::c_int
            - 1 as ::core::ffi::c_int;
    }
}
unsafe extern "C" fn currentline(mut ci: *mut CallInfo) -> ::core::ffi::c_int {
    unsafe {
        debug_assert!(
            (*(*ci).func).tt_
                == 6 as ::core::ffi::c_int
                    | (0 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int
                    | (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int
        );
        return if !(*(*&raw mut (*(*(*ci).func).value_.gc).cl.l).p)
            .lineinfo
            .is_null()
        {
            debug_assert!(
                (*(*ci).func).tt_
                    == 6 as ::core::ffi::c_int
                        | (0 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int
                        | (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int
            );
            *(*(*&raw mut (*(*(*ci).func).value_.gc).cl.l).p)
                .lineinfo
                .offset(currentpc(ci) as isize)
        } else {
            0 as ::core::ffi::c_int
        };
    }
}
#[no_mangle]
pub unsafe extern "C" fn lua_sethook(
    mut L: *mut lua_State,
    mut func: lua_Hook,
    mut mask: ::core::ffi::c_int,
    mut count: ::core::ffi::c_int,
) -> ::core::ffi::c_int {
    unsafe {
        if func.is_none() || mask == 0 as ::core::ffi::c_int {
            mask = 0 as ::core::ffi::c_int;
            func = None;
        }
        if (*(*L).ci).callstatus as ::core::ffi::c_int & (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int
            != 0
        {
            (*L).oldpc = (*(*L).ci).u.l.savedpc;
        }
        (*L).hook = func;
        (*L).basehookcount = count;
        (*L).hookcount = (*L).basehookcount;
        (*L).hookmask = mask as lu_byte;
        return 1 as ::core::ffi::c_int;
    }
}
#[no_mangle]
pub unsafe extern "C" fn lua_gethook(mut L: *mut lua_State) -> lua_Hook {
    unsafe {
        return (*L).hook;
    }
}
#[no_mangle]
pub unsafe extern "C" fn lua_gethookmask(mut L: *mut lua_State) -> ::core::ffi::c_int {
    unsafe {
        return (*L).hookmask as ::core::ffi::c_int;
    }
}
#[no_mangle]
pub unsafe extern "C" fn lua_gethookcount(mut L: *mut lua_State) -> ::core::ffi::c_int {
    unsafe {
        return (*L).basehookcount;
    }
}
#[no_mangle]
pub unsafe extern "C" fn lua_getstack(
    mut L: *mut lua_State,
    mut level: ::core::ffi::c_int,
    mut ar: *mut lua_Debug,
) -> ::core::ffi::c_int {
    unsafe {
        let mut status: ::core::ffi::c_int = 0;
        let mut ci: *mut CallInfo = ::core::ptr::null_mut::<CallInfo>();
        if level < 0 as ::core::ffi::c_int {
            return 0 as ::core::ffi::c_int;
        }
        ci = (*L).ci;
        while level > 0 as ::core::ffi::c_int && ci != &raw mut (*L).base_ci {
            level -= 1;
            ci = (*ci).previous as *mut CallInfo;
        }
        if level == 0 as ::core::ffi::c_int && ci != &raw mut (*L).base_ci {
            status = 1 as ::core::ffi::c_int;
            (*ar).i_ci = ci as *mut CallInfo;
        } else {
            status = 0 as ::core::ffi::c_int;
        }
        return status;
    }
}
unsafe extern "C" fn upvalname(mut p: *mut Proto, mut uv: ::core::ffi::c_int) -> *const ::core::ffi::c_char {
    unsafe {
        debug_assert!(uv < (*p).sizeupvalues);
        let mut s: *mut TString = (*(*p).upvalues.offset(uv as isize)).name;
        if s.is_null() {
            return b"?\0".as_ptr() as *const ::core::ffi::c_char;
        } else {
            return s.offset(1 as ::core::ffi::c_int as isize) as *const ::core::ffi::c_char;
        };
    }
}
unsafe extern "C" fn findvararg(
    mut ci: *mut CallInfo,
    mut n: ::core::ffi::c_int,
    mut pos: *mut StkId,
) -> *const ::core::ffi::c_char {
    unsafe {
        debug_assert!(
            (*(*ci).func).tt_
                == 6 as ::core::ffi::c_int
                    | (0 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int
                    | (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int
        );
        let mut nparams: ::core::ffi::c_int =
            (*(*&raw mut (*(*(*ci).func).value_.gc).cl.l).p).numparams as ::core::ffi::c_int;
        if n as ::core::ffi::c_long
            >= (*ci).u.l.base.offset_from((*ci).func) as ::core::ffi::c_long - nparams as ::core::ffi::c_long
        {
            return ::core::ptr::null::<::core::ffi::c_char>();
        } else {
            *pos = (*ci).func.offset(nparams as isize).offset(n as isize);
            return b"(*vararg)\0".as_ptr() as *const ::core::ffi::c_char;
        };
    }
}
unsafe extern "C" fn findlocal(
    mut L: *mut lua_State,
    mut ci: *mut CallInfo,
    mut n: ::core::ffi::c_int,
    mut pos: *mut StkId,
) -> *const ::core::ffi::c_char {
    unsafe {
        let mut name: *const ::core::ffi::c_char = ::core::ptr::null::<::core::ffi::c_char>();
        let mut base: StkId = ::core::ptr::null_mut::<TValue>();
        let mut limit: StkId = if ci == (*L).ci {
            (*L).top
        } else {
            (*(*ci).next).func
        };
        if (*ci).callstatus as ::core::ffi::c_int & (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int != 0
        {
            if n < 0 as ::core::ffi::c_int {
                return findvararg(ci, -n, pos);
            } else {
                base = (*ci).u.l.base;
                if limit.offset_from(base) as ::core::ffi::c_long >= n as ::core::ffi::c_long
                    && n > 0 as ::core::ffi::c_int
                {
                    debug_assert!(
                        (*(*ci).func).tt_
                            == 6 as ::core::ffi::c_int
                                | (0 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int
                    );
                    name = luaF_getlocalname((*&raw mut (*(*(*ci).func).value_.gc).cl.l).p, n, currentpc(ci));
                } else {
                    return ::core::ptr::null::<::core::ffi::c_char>();
                }
            }
        } else {
            base = (*ci).func.offset(1 as ::core::ffi::c_int as isize);
        }
        if name.is_null() {
            if limit.offset_from(base) as ::core::ffi::c_long >= n as ::core::ffi::c_long
                && n > 0 as ::core::ffi::c_int
            {
                name = b"(*temporary)\0".as_ptr() as *const ::core::ffi::c_char;
            } else {
                return ::core::ptr::null::<::core::ffi::c_char>();
            }
        }
        *pos = base.offset((n - 1 as ::core::ffi::c_int) as isize);
        return name;
    }
}
#[no_mangle]
pub unsafe extern "C" fn lua_getlocal(
    mut L: *mut lua_State,
    mut ar: *const lua_Debug,
    mut n: ::core::ffi::c_int,
) -> *const ::core::ffi::c_char {
    unsafe {
        let mut name: *const ::core::ffi::c_char = ::core::ptr::null::<::core::ffi::c_char>();
        if ar.is_null() {
            if !((*(*L).top.offset(-(1 as ::core::ffi::c_int as isize))).tt_
                == 6 as ::core::ffi::c_int
                    | (0 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int
                    | (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int)
            {
                name = ::core::ptr::null::<::core::ffi::c_char>();
            } else {
                debug_assert!(
                    (*(*L).top.offset(-(1 as ::core::ffi::c_int as isize))).tt_
                        == 6 as ::core::ffi::c_int
                            | (0 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int
                            | (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int
                );
                name = luaF_getlocalname(
                    (*&raw mut (*(*(*L).top.offset(-(1 as ::core::ffi::c_int as isize))).value_.gc)
                        .cl
                        .l)
                        .p,
                    n,
                    0 as ::core::ffi::c_int,
                );
            }
        } else {
            let mut pos: StkId = ::core::ptr::null_mut::<TValue>();
            name = findlocal(L, (*ar).i_ci as *mut CallInfo, n, &raw mut pos);
            if !name.is_null() {
                let mut io2: *const TValue = pos as *const TValue;
                let mut io1: *mut TValue = (*L).top as *mut TValue;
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
                (*L).top = (*L).top.offset(1);
                debug_assert!((*L).top <= (*(*L).ci).top);
            }
        }
        return name;
    }
}
#[no_mangle]
pub unsafe extern "C" fn lua_setlocal(
    mut L: *mut lua_State,
    mut ar: *const lua_Debug,
    mut n: ::core::ffi::c_int,
) -> *const ::core::ffi::c_char {
    unsafe {
        let mut pos: StkId = ::core::ptr::null_mut::<TValue>();
        let mut name: *const ::core::ffi::c_char = findlocal(L, (*ar).i_ci as *mut CallInfo, n, &raw mut pos);
        if !name.is_null() {
            let mut io2: *const TValue =
                (*L).top.offset(-(1 as ::core::ffi::c_int as isize)) as *const TValue;
            let mut io1: *mut TValue = pos as *mut TValue;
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
        return name;
    }
}
unsafe extern "C" fn funcinfo(mut ar: *mut lua_Debug, mut cl: *mut Closure) {
    unsafe {
        if cl.is_null()
            || (*cl).c.tt as ::core::ffi::c_int
                == 6 as ::core::ffi::c_int | (2 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int
        {
            (*ar).source = b"=[C]\0".as_ptr() as *const ::core::ffi::c_char;
            (*ar).linedefined = -(1 as ::core::ffi::c_int);
            (*ar).lastlinedefined = -(1 as ::core::ffi::c_int);
            (*ar).what = b"C\0".as_ptr() as *const ::core::ffi::c_char;
        } else {
            let mut p: *mut Proto = (*cl).l.p as *mut Proto;
            (*ar).source = if !(*p).source.is_null() {
                (*p).source.offset(1 as ::core::ffi::c_int as isize) as *const ::core::ffi::c_char
            } else {
                b"=?\0".as_ptr() as *const ::core::ffi::c_char
            };
            (*ar).linedefined = (*p).linedefined;
            (*ar).lastlinedefined = (*p).lastlinedefined;
            (*ar).what = if (*ar).linedefined == 0 as ::core::ffi::c_int {
                b"main\0".as_ptr() as *const ::core::ffi::c_char
            } else {
                b"Lua\0".as_ptr() as *const ::core::ffi::c_char
            };
        }
        luaO_chunkid(
            &raw mut (*ar).short_src as *mut ::core::ffi::c_char,
            (*ar).source,
            60 as size_t,
        );
    }
}
unsafe extern "C" fn collectvalidlines(mut L: *mut lua_State, mut f: *mut Closure) {
    unsafe {
        if f.is_null()
            || (*f).c.tt as ::core::ffi::c_int
                == 6 as ::core::ffi::c_int | (2 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int
        {
            (*(*L).top).tt_ = 0 as ::core::ffi::c_int;
            (*L).top = (*L).top.offset(1);
            if (*L).stack_last.offset_from((*L).top) as ::core::ffi::c_long <= 0 as ::core::ffi::c_long {
                luaD_growstack(L, 0 as ::core::ffi::c_int);
            }
        } else {
            let mut i: ::core::ffi::c_int = 0;
            let mut v: TValue = lua_TValue {
                value_: Value {
                    gc: ::core::ptr::null_mut::<GCObject>(),
                },
                tt_: 0,
            };
            let mut lineinfo: *mut ::core::ffi::c_int = (*(*f).l.p).lineinfo;
            let mut t: *mut Table = luaH_new(L);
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
            if (*L).stack_last.offset_from((*L).top) as ::core::ffi::c_long <= 0 as ::core::ffi::c_long {
                luaD_growstack(L, 0 as ::core::ffi::c_int);
            }
            let mut io_0: *mut TValue = &raw mut v;
            (*io_0).value_.b = 1 as ::core::ffi::c_int;
            (*io_0).tt_ = 1 as ::core::ffi::c_int;
            i = 0 as ::core::ffi::c_int;
            while i < (*(*f).l.p).sizelineinfo {
                luaH_setint(L, t, *lineinfo.offset(i as isize), &raw mut v);
                i += 1;
            }
        };
    }
}
unsafe extern "C" fn auxgetinfo(
    mut L: *mut lua_State,
    mut what: *const ::core::ffi::c_char,
    mut ar: *mut lua_Debug,
    mut f: *mut Closure,
    mut ci: *mut CallInfo,
) -> ::core::ffi::c_int {
    unsafe {
        let mut status: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
        while *what != 0 {
            match *what as ::core::ffi::c_int {
                83 => {
                    funcinfo(ar, f);
                }
                108 => {
                    (*ar).currentline = if !ci.is_null()
                        && (*ci).callstatus as ::core::ffi::c_int
                            & (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int
                            != 0
                    {
                        currentline(ci)
                    } else {
                        -(1 as ::core::ffi::c_int)
                    };
                }
                117 => {
                    (*ar).nups = (if f.is_null() {
                        0 as ::core::ffi::c_int
                    } else {
                        (*f).c.nupvalues as ::core::ffi::c_int
                    }) as ::core::ffi::c_uchar;
                    if f.is_null()
                        || (*f).c.tt as ::core::ffi::c_int
                            == 6 as ::core::ffi::c_int | (2 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int
                    {
                        (*ar).isvararg = 1 as ::core::ffi::c_char;
                        (*ar).nparams = 0 as ::core::ffi::c_uchar;
                    } else {
                        (*ar).isvararg = (*(*f).l.p).is_vararg as ::core::ffi::c_char;
                        (*ar).nparams = (*(*f).l.p).numparams as ::core::ffi::c_uchar;
                    }
                }
                116 => {
                    (*ar).istailcall = (if !ci.is_null() {
                        (*ci).callstatus as ::core::ffi::c_int
                            & (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int
                    } else {
                        0 as ::core::ffi::c_int
                    }) as ::core::ffi::c_char;
                }
                110 => {
                    if !ci.is_null()
                        && (*ci).callstatus as ::core::ffi::c_int
                            & (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int
                            == 0
                        && (*(*ci).previous).callstatus as ::core::ffi::c_int
                            & (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int
                            != 0
                    {
                        (*ar).namewhat = getfuncname(L, (*ci).previous as *mut CallInfo, &raw mut (*ar).name);
                    } else {
                        (*ar).namewhat = ::core::ptr::null::<::core::ffi::c_char>();
                    }
                    if (*ar).namewhat.is_null() {
                        (*ar).namewhat = b"\0".as_ptr() as *const ::core::ffi::c_char;
                        (*ar).name = ::core::ptr::null::<::core::ffi::c_char>();
                    }
                }
                112 => {
                    (*ar).currentpc = if !ci.is_null()
                        && (*ci).callstatus as ::core::ffi::c_int
                            & (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int
                            != 0
                    {
                        currentpc(ci)
                    } else {
                        -(1 as ::core::ffi::c_int)
                    };
                }
                76 | 102 => {}
                _ => {
                    status = 0 as ::core::ffi::c_int;
                }
            }
            what = what.offset(1);
        }
        return status;
    }
}
#[no_mangle]
pub unsafe extern "C" fn lua_getinfo(
    mut L: *mut lua_State,
    mut what: *const ::core::ffi::c_char,
    mut ar: *mut lua_Debug,
) -> ::core::ffi::c_int {
    unsafe {
        let mut status: ::core::ffi::c_int = 0;
        let mut cl: *mut Closure = ::core::ptr::null_mut::<Closure>();
        let mut ci: *mut CallInfo = ::core::ptr::null_mut::<CallInfo>();
        let mut func: StkId = ::core::ptr::null_mut::<TValue>();
        if *what as ::core::ffi::c_int == '>' as i32 {
            ci = ::core::ptr::null_mut::<CallInfo>();
            func = (*L).top.offset(-(1 as ::core::ffi::c_int as isize));
            debug_assert!((*func).tt_ & 0xf as ::core::ffi::c_int == 6 as ::core::ffi::c_int);
            what = what.offset(1);
            (*L).top = (*L).top.offset(-1);
        } else {
            ci = (*ar).i_ci as *mut CallInfo;
            func = (*ci).func;
            debug_assert!((*(*ci).func).tt_ & 0xf as ::core::ffi::c_int == 6 as ::core::ffi::c_int);
        }
        cl = (if (*func).tt_ & 0x1f as ::core::ffi::c_int == 6 as ::core::ffi::c_int {
            debug_assert!((*func).tt_ & 0x1f as ::core::ffi::c_int == 6 as ::core::ffi::c_int);
            &raw mut (*(*func).value_.gc).cl
        } else {
            ::core::ptr::null_mut::<Closure>()
        }) as *mut Closure;
        status = auxgetinfo(L, what, ar, cl, ci);
        if !strchr(what, 'f' as i32).is_null() {
            let mut io2: *const TValue = func as *const TValue;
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
            if (*L).stack_last.offset_from((*L).top) as ::core::ffi::c_long <= 0 as ::core::ffi::c_long {
                luaD_growstack(L, 0 as ::core::ffi::c_int);
            }
        }
        if !strchr(what, 'L' as i32).is_null() {
            collectvalidlines(L, cl);
        }
        return status;
    }
}
#[no_mangle]
pub unsafe extern "C" fn lua_getnresults(mut L: *mut lua_State) -> ::core::ffi::c_int {
    unsafe {
        return if !(*L).ci.is_null() {
            (*(*L).ci).nresults as ::core::ffi::c_int
        } else {
            0 as ::core::ffi::c_int
        };
    }
}
unsafe extern "C" fn kname(
    mut p: *mut Proto,
    mut pc: ::core::ffi::c_int,
    mut c: ::core::ffi::c_int,
    mut name: *mut *const ::core::ffi::c_char,
) {
    unsafe {
        if c & (1 as ::core::ffi::c_int) << 9 as ::core::ffi::c_int - 1 as ::core::ffi::c_int != 0 {
            let mut kvalue: *mut TValue = (*p).k.offset(
                (c & !((1 as ::core::ffi::c_int) << 9 as ::core::ffi::c_int - 1 as ::core::ffi::c_int))
                    as isize,
            ) as *mut TValue;
            if (*kvalue).tt_ & 0xf as ::core::ffi::c_int == 4 as ::core::ffi::c_int {
                debug_assert!((*kvalue).tt_ & 0xf as ::core::ffi::c_int == 4 as ::core::ffi::c_int);
                *name = (&raw mut (*(*kvalue).value_.gc).ts).offset(1 as ::core::ffi::c_int as isize)
                    as *const ::core::ffi::c_char;
                return;
            }
        } else {
            let mut what: *const ::core::ffi::c_char = getobjname(p, pc, c, name);
            if !what.is_null() && *what as ::core::ffi::c_int == 'c' as i32 {
                return;
            }
        }
        *name = b"?\0".as_ptr() as *const ::core::ffi::c_char;
    }
}
unsafe extern "C" fn findsetreg(
    mut p: *mut Proto,
    mut lastpc: ::core::ffi::c_int,
    mut reg: ::core::ffi::c_int,
) -> ::core::ffi::c_int {
    unsafe {
        let mut pc: ::core::ffi::c_int = 0;
        let mut setreg: ::core::ffi::c_int = -(1 as ::core::ffi::c_int);
        pc = 0 as ::core::ffi::c_int;
        while pc < lastpc {
            let mut i: Instruction = *(*p).code.offset(pc as isize);
            let mut op: OpCode = (i >> 0 as ::core::ffi::c_int
                & !(!(0 as ::core::ffi::c_int as Instruction) << 6 as ::core::ffi::c_int)
                    << 0 as ::core::ffi::c_int) as OpCode;
            let mut a: ::core::ffi::c_int = (i >> 0 as ::core::ffi::c_int + 6 as ::core::ffi::c_int
                & !(!(0 as ::core::ffi::c_int as Instruction) << 8 as ::core::ffi::c_int)
                    << 0 as ::core::ffi::c_int)
                as ::core::ffi::c_int;
            match op as ::core::ffi::c_uint {
                4 => {
                    let mut b: ::core::ffi::c_int =
                        (i >> 0 as ::core::ffi::c_int
                            + 6 as ::core::ffi::c_int
                            + 8 as ::core::ffi::c_int
                            + 9 as ::core::ffi::c_int
                            & !(!(0 as ::core::ffi::c_int as Instruction) << 9 as ::core::ffi::c_int)
                                << 0 as ::core::ffi::c_int) as ::core::ffi::c_int;
                    if a <= reg && reg <= a + b {
                        setreg = pc;
                    }
                }
                34 => {
                    if reg >= a + 2 as ::core::ffi::c_int {
                        setreg = pc;
                    }
                }
                29 | 30 => {
                    if reg >= a {
                        setreg = pc;
                    }
                }
                23 => {
                    let mut b_0: ::core::ffi::c_int = (i
                        >> 0 as ::core::ffi::c_int + 6 as ::core::ffi::c_int + 8 as ::core::ffi::c_int
                        & !(!(0 as ::core::ffi::c_int as Instruction)
                            << 9 as ::core::ffi::c_int + 9 as ::core::ffi::c_int)
                            << 0 as ::core::ffi::c_int)
                        as ::core::ffi::c_int
                        - (((1 as ::core::ffi::c_int) << 9 as ::core::ffi::c_int + 9 as ::core::ffi::c_int)
                            - 1 as ::core::ffi::c_int
                            >> 1 as ::core::ffi::c_int);
                    let mut dest: ::core::ffi::c_int = pc + 1 as ::core::ffi::c_int + b_0;
                    if pc < dest && dest <= lastpc {
                        pc += b_0;
                    }
                }
                27 => {
                    if reg == a {
                        setreg = pc;
                    }
                }
                _ => {
                    if luaP_opmodes[op as usize] as ::core::ffi::c_int
                        & (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int
                        != 0
                        && reg == a
                    {
                        setreg = pc;
                    }
                }
            }
            pc += 1;
        }
        return setreg;
    }
}
unsafe extern "C" fn getobjname(
    mut p: *mut Proto,
    mut lastpc: ::core::ffi::c_int,
    mut reg: ::core::ffi::c_int,
    mut name: *mut *const ::core::ffi::c_char,
) -> *const ::core::ffi::c_char {
    unsafe {
        let mut pc: ::core::ffi::c_int = 0;
        *name = luaF_getlocalname(p, reg + 1 as ::core::ffi::c_int, lastpc);
        if !(*name).is_null() {
            return b"local\0".as_ptr() as *const ::core::ffi::c_char;
        }
        pc = findsetreg(p, lastpc, reg);
        if pc != -(1 as ::core::ffi::c_int) {
            let mut i: Instruction = *(*p).code.offset(pc as isize);
            let mut op: OpCode = (i >> 0 as ::core::ffi::c_int
                & !(!(0 as ::core::ffi::c_int as Instruction) << 6 as ::core::ffi::c_int)
                    << 0 as ::core::ffi::c_int) as OpCode;
            match op as ::core::ffi::c_uint {
                0 => {
                    let mut b: ::core::ffi::c_int =
                        (i >> 0 as ::core::ffi::c_int
                            + 6 as ::core::ffi::c_int
                            + 8 as ::core::ffi::c_int
                            + 9 as ::core::ffi::c_int
                            & !(!(0 as ::core::ffi::c_int as Instruction) << 9 as ::core::ffi::c_int)
                                << 0 as ::core::ffi::c_int) as ::core::ffi::c_int;
                    if b < (i >> 0 as ::core::ffi::c_int + 6 as ::core::ffi::c_int
                        & !(!(0 as ::core::ffi::c_int as Instruction) << 8 as ::core::ffi::c_int)
                            << 0 as ::core::ffi::c_int) as ::core::ffi::c_int
                    {
                        return getobjname(p, pc, b, name);
                    }
                }
                6 | 7 => {
                    let mut k: ::core::ffi::c_int =
                        (i >> 0 as ::core::ffi::c_int + 6 as ::core::ffi::c_int + 8 as ::core::ffi::c_int
                            & !(!(0 as ::core::ffi::c_int as Instruction) << 9 as ::core::ffi::c_int)
                                << 0 as ::core::ffi::c_int) as ::core::ffi::c_int;
                    let mut t: ::core::ffi::c_int =
                        (i >> 0 as ::core::ffi::c_int
                            + 6 as ::core::ffi::c_int
                            + 8 as ::core::ffi::c_int
                            + 9 as ::core::ffi::c_int
                            & !(!(0 as ::core::ffi::c_int as Instruction) << 9 as ::core::ffi::c_int)
                                << 0 as ::core::ffi::c_int) as ::core::ffi::c_int;
                    let mut vn: *const ::core::ffi::c_char = if op as ::core::ffi::c_uint
                        == OP_GETTABLE as ::core::ffi::c_int as ::core::ffi::c_uint
                    {
                        luaF_getlocalname(p, t + 1 as ::core::ffi::c_int, pc)
                    } else {
                        upvalname(p, t)
                    };
                    kname(p, pc, k, name);
                    return if !vn.is_null()
                        && strcmp(vn, b"_ENV\0".as_ptr() as *const ::core::ffi::c_char)
                            == 0 as ::core::ffi::c_int
                    {
                        b"global\0".as_ptr() as *const ::core::ffi::c_char
                    } else {
                        b"field\0".as_ptr() as *const ::core::ffi::c_char
                    };
                }
                5 => {
                    *name = upvalname(
                        p,
                        (i >> 0 as ::core::ffi::c_int
                            + 6 as ::core::ffi::c_int
                            + 8 as ::core::ffi::c_int
                            + 9 as ::core::ffi::c_int
                            & !(!(0 as ::core::ffi::c_int as Instruction) << 9 as ::core::ffi::c_int)
                                << 0 as ::core::ffi::c_int) as ::core::ffi::c_int,
                    );
                    return b"upvalue\0".as_ptr() as *const ::core::ffi::c_char;
                }
                1 | 2 => {
                    let mut b_0: ::core::ffi::c_int = if op as ::core::ffi::c_uint
                        == OP_LOADK as ::core::ffi::c_int as ::core::ffi::c_uint
                    {
                        (i >> 0 as ::core::ffi::c_int + 6 as ::core::ffi::c_int + 8 as ::core::ffi::c_int
                            & !(!(0 as ::core::ffi::c_int as Instruction)
                                << 9 as ::core::ffi::c_int + 9 as ::core::ffi::c_int)
                                << 0 as ::core::ffi::c_int) as ::core::ffi::c_int
                    } else {
                        (*(*p).code.offset((pc + 1 as ::core::ffi::c_int) as isize)
                            >> 0 as ::core::ffi::c_int + 6 as ::core::ffi::c_int
                            & !(!(0 as ::core::ffi::c_int as Instruction)
                                << 9 as ::core::ffi::c_int
                                    + 9 as ::core::ffi::c_int
                                    + 8 as ::core::ffi::c_int)
                                << 0 as ::core::ffi::c_int) as ::core::ffi::c_int
                    };
                    if (*(*p).k.offset(b_0 as isize)).tt_ & 0xf as ::core::ffi::c_int
                        == 4 as ::core::ffi::c_int
                    {
                        debug_assert!(
                            (*(*p).k.offset(b_0 as isize)).tt_ & 0xf as ::core::ffi::c_int
                                == 4 as ::core::ffi::c_int
                        );
                        *name = (&raw mut (*(*(*p).k.offset(b_0 as isize)).value_.gc).ts)
                            .offset(1 as ::core::ffi::c_int as isize)
                            as *const ::core::ffi::c_char;
                        return b"constant\0".as_ptr() as *const ::core::ffi::c_char;
                    }
                }
                12 => {
                    let mut k_0: ::core::ffi::c_int =
                        (i >> 0 as ::core::ffi::c_int + 6 as ::core::ffi::c_int + 8 as ::core::ffi::c_int
                            & !(!(0 as ::core::ffi::c_int as Instruction) << 9 as ::core::ffi::c_int)
                                << 0 as ::core::ffi::c_int) as ::core::ffi::c_int;
                    kname(p, pc, k_0, name);
                    return b"method\0".as_ptr() as *const ::core::ffi::c_char;
                }
                _ => {}
            }
        }
        return ::core::ptr::null::<::core::ffi::c_char>();
    }
}
unsafe extern "C" fn getfuncname(
    mut L: *mut lua_State,
    mut ci: *mut CallInfo,
    mut name: *mut *const ::core::ffi::c_char,
) -> *const ::core::ffi::c_char {
    unsafe {
        let mut tm: TMS = TM_INDEX;
        debug_assert!(
            (*(*ci).func).tt_
                == 6 as ::core::ffi::c_int
                    | (0 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int
                    | (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int
        );
        let mut p: *mut Proto = (*&raw mut (*(*(*ci).func).value_.gc).cl.l).p as *mut Proto;
        let mut pc: ::core::ffi::c_int = currentpc(ci);
        let mut i: Instruction = *(*p).code.offset(pc as isize);
        match (i >> 0 as ::core::ffi::c_int
            & !(!(0 as ::core::ffi::c_int as Instruction) << 6 as ::core::ffi::c_int)
                << 0 as ::core::ffi::c_int) as OpCode as ::core::ffi::c_uint
        {
            29 | 30 => {
                return getobjname(
                    p,
                    pc,
                    (i >> 0 as ::core::ffi::c_int + 6 as ::core::ffi::c_int
                        & !(!(0 as ::core::ffi::c_int as Instruction) << 8 as ::core::ffi::c_int)
                            << 0 as ::core::ffi::c_int) as ::core::ffi::c_int,
                    name,
                );
            }
            34 => {
                *name = b"for iterator\0".as_ptr() as *const ::core::ffi::c_char;
                return b"for iterator\0".as_ptr() as *const ::core::ffi::c_char;
            }
            12 | 6 | 7 => {
                tm = TM_INDEX;
            }
            8 | 10 => {
                tm = TM_NEWINDEX;
            }
            24 => {
                tm = TM_EQ;
            }
            13 => {
                tm = TM_ADD;
            }
            14 => {
                tm = TM_SUB;
            }
            15 => {
                tm = TM_MUL;
            }
            16 => {
                tm = TM_DIV;
            }
            17 => {
                tm = TM_MOD;
            }
            18 => {
                tm = TM_POW;
            }
            19 => {
                tm = TM_UNM;
            }
            21 => {
                tm = TM_LEN;
            }
            25 => {
                tm = TM_LT;
            }
            26 => {
                tm = TM_LE;
            }
            22 => {
                tm = TM_CONCAT;
            }
            _ => return ::core::ptr::null::<::core::ffi::c_char>(),
        }
        *name = (*(*L).l_G).tmname[tm as usize].offset(1 as ::core::ffi::c_int as isize)
            as *const ::core::ffi::c_char;
        return b"metamethod\0".as_ptr() as *const ::core::ffi::c_char;
    }
}
unsafe extern "C" fn isinstack(mut ci: *mut CallInfo, mut o: *const TValue) -> ::core::ffi::c_int {
    unsafe {
        let mut p: StkId = ::core::ptr::null_mut::<TValue>();
        p = (*ci).u.l.base;
        while p < (*ci).top {
            if o == p as *const TValue {
                return 1 as ::core::ffi::c_int;
            }
            p = p.offset(1);
        }
        return 0 as ::core::ffi::c_int;
    }
}
unsafe extern "C" fn getupvalname(
    mut ci: *mut CallInfo,
    mut o: *const TValue,
    mut name: *mut *const ::core::ffi::c_char,
) -> *const ::core::ffi::c_char {
    unsafe {
        debug_assert!(
            (*(*ci).func).tt_
                == 6 as ::core::ffi::c_int
                    | (0 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int
                    | (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int
        );
        let mut c: *mut LClosure = &raw mut (*(*(*ci).func).value_.gc).cl.l;
        let mut i: ::core::ffi::c_int = 0;
        i = 0 as ::core::ffi::c_int;
        while i < (*c).nupvalues as ::core::ffi::c_int {
            if (**(&raw mut (*c).upvals as *mut *mut UpVal).offset(i as isize)).v == o as *mut TValue {
                *name = upvalname((*c).p as *mut Proto, i);
                return b"upvalue\0".as_ptr() as *const ::core::ffi::c_char;
            }
            i += 1;
        }
        return ::core::ptr::null::<::core::ffi::c_char>();
    }
}
#[no_mangle]
pub unsafe extern "C" fn luaG_typeerror(
    mut L: *mut lua_State,
    mut o: *const TValue,
    mut op: *const ::core::ffi::c_char,
) -> ! {
    unsafe {
        let mut ci: *mut CallInfo = (*L).ci;
        let mut name: *const ::core::ffi::c_char = ::core::ptr::null::<::core::ffi::c_char>();
        let mut t: *const ::core::ffi::c_char =
            luaT_typenames_[(((*o).tt_ & 0xf as ::core::ffi::c_int) + 1 as ::core::ffi::c_int) as usize];
        let mut kind: *const ::core::ffi::c_char = ::core::ptr::null::<::core::ffi::c_char>();
        if (*ci).callstatus as ::core::ffi::c_int & (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int != 0
        {
            kind = getupvalname(ci, o, &raw mut name);
            if kind.is_null() && isinstack(ci, o) != 0 {
                debug_assert!(
                    (*(*ci).func).tt_
                        == 6 as ::core::ffi::c_int
                            | (0 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int
                            | (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int
                );
                kind = getobjname(
                    (*&raw mut (*(*(*ci).func).value_.gc).cl.l).p as *mut Proto,
                    currentpc(ci),
                    o.offset_from((*ci).u.l.base) as ::core::ffi::c_long as ::core::ffi::c_int,
                    &raw mut name,
                );
            }
        }
        if !kind.is_null() {
            crate::ldebug::luaG_runerror(
                L,
                b"attempt to %s %s '%s' (a %s value)\0".as_ptr() as *const ::core::ffi::c_char,
                &[
                    crate::fmtargs::LuaFmtArg::Str(op as *const ::core::ffi::c_char),
                    crate::fmtargs::LuaFmtArg::Str(kind as *const ::core::ffi::c_char),
                    crate::fmtargs::LuaFmtArg::Str(name as *const ::core::ffi::c_char),
                    crate::fmtargs::LuaFmtArg::Str(t as *const ::core::ffi::c_char),
                ],
            );
        } else if (*o).tt_ & 0xf as ::core::ffi::c_int == 4 as ::core::ffi::c_int {
            debug_assert!((*o).tt_ & 0xf as ::core::ffi::c_int == 4 as ::core::ffi::c_int);
            crate::ldebug::luaG_runerror(
                L,
                b"attempt to %s a %s value \"%s\"\0".as_ptr() as *const ::core::ffi::c_char,
                &[
                    crate::fmtargs::LuaFmtArg::Str(op as *const ::core::ffi::c_char),
                    crate::fmtargs::LuaFmtArg::Str(t as *const ::core::ffi::c_char),
                    crate::fmtargs::LuaFmtArg::Str(
                        (&raw mut (*(*o).value_.gc).ts).offset(1 as ::core::ffi::c_int as isize)
                            as *const ::core::ffi::c_char
                            as *const ::core::ffi::c_char,
                    ),
                ],
            );
        } else {
            crate::ldebug::luaG_runerror(
                L,
                b"attempt to %s a %s value\0".as_ptr() as *const ::core::ffi::c_char,
                &[
                    crate::fmtargs::LuaFmtArg::Str(op as *const ::core::ffi::c_char),
                    crate::fmtargs::LuaFmtArg::Str(t as *const ::core::ffi::c_char),
                ],
            );
        };
    }
}
#[no_mangle]
pub unsafe extern "C" fn luaG_concaterror(mut L: *mut lua_State, mut p1: StkId, mut p2: StkId) -> ! {
    unsafe {
        if (*p1).tt_ & 0xf as ::core::ffi::c_int == 4 as ::core::ffi::c_int
            || (*p1).tt_ == 3 as ::core::ffi::c_int
        {
            p1 = p2;
        }
        debug_assert!(
            !((*p1).tt_ & 0xf as ::core::ffi::c_int == 4 as ::core::ffi::c_int)
                && !((*p2).tt_ == 3 as ::core::ffi::c_int)
        );
        luaG_typeerror(
            L,
            p1 as *const TValue,
            b"concatenate\0".as_ptr() as *const ::core::ffi::c_char,
        );
    }
}
#[no_mangle]
pub unsafe extern "C" fn luaG_aritherror(
    mut L: *mut lua_State,
    mut p1: *const TValue,
    mut p2: *const TValue,
) -> ! {
    unsafe {
        let mut temp: TValue = lua_TValue {
            value_: Value {
                gc: ::core::ptr::null_mut::<GCObject>(),
            },
            tt_: 0,
        };
        if luaV_tonumber(p1, &raw mut temp).is_null() {
            p2 = p1;
        }
        luaG_typeerror(
            L,
            p2,
            b"perform arithmetic on\0".as_ptr() as *const ::core::ffi::c_char,
        );
    }
}
#[no_mangle]
pub unsafe extern "C" fn luaG_ordererror(
    mut L: *mut lua_State,
    mut p1: *const TValue,
    mut p2: *const TValue,
) -> ! {
    unsafe {
        let mut t1: *const ::core::ffi::c_char =
            luaT_typenames_[(((*p1).tt_ & 0xf as ::core::ffi::c_int) + 1 as ::core::ffi::c_int) as usize];
        let mut t2: *const ::core::ffi::c_char =
            luaT_typenames_[(((*p2).tt_ & 0xf as ::core::ffi::c_int) + 1 as ::core::ffi::c_int) as usize];
        if t1 == t2 {
            crate::ldebug::luaG_runerror(
                L,
                b"attempt to compare two %s values\0".as_ptr() as *const ::core::ffi::c_char,
                &[crate::fmtargs::LuaFmtArg::Str(t1 as *const ::core::ffi::c_char)],
            );
        } else {
            crate::ldebug::luaG_runerror(
                L,
                b"attempt to compare %s with %s\0".as_ptr() as *const ::core::ffi::c_char,
                &[
                    crate::fmtargs::LuaFmtArg::Str(t1 as *const ::core::ffi::c_char),
                    crate::fmtargs::LuaFmtArg::Str(t2 as *const ::core::ffi::c_char),
                ],
            );
        };
    }
}
unsafe extern "C" fn addinfo(mut L: *mut lua_State, mut msg: *const ::core::ffi::c_char) {
    unsafe {
        let mut ci: *mut CallInfo = (*L).ci;
        if (*ci).callstatus as ::core::ffi::c_int & (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int != 0
        {
            let mut buff: [::core::ffi::c_char; 60] = [0; 60];
            let mut line: ::core::ffi::c_int = currentline(ci);
            debug_assert!(
                (*(*ci).func).tt_
                    == 6 as ::core::ffi::c_int
                        | (0 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int
                        | (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int
            );
            let mut src: *mut TString = (*(*&raw mut (*(*(*ci).func).value_.gc).cl.l).p).source;
            if !src.is_null() {
                luaO_chunkid(
                    &raw mut buff as *mut ::core::ffi::c_char,
                    src.offset(1 as ::core::ffi::c_int as isize) as *const ::core::ffi::c_char,
                    60 as size_t,
                );
            } else {
                buff[0 as ::core::ffi::c_int as usize] = '?' as i32 as ::core::ffi::c_char;
                buff[1 as ::core::ffi::c_int as usize] = '\0' as i32 as ::core::ffi::c_char;
            }
            crate::lobject::luaO_pushfstring(
                L,
                b"%s:%d: %s\0".as_ptr() as *const ::core::ffi::c_char,
                &[
                    crate::fmtargs::LuaFmtArg::Str(
                        &raw mut buff as *mut ::core::ffi::c_char as *const ::core::ffi::c_char,
                    ),
                    crate::fmtargs::LuaFmtArg::Int(line as ::core::ffi::c_int),
                    crate::fmtargs::LuaFmtArg::Str(msg as *const ::core::ffi::c_char),
                ],
            );
        }
    }
}
#[no_mangle]
pub unsafe extern "C" fn luaG_errormsg(mut L: *mut lua_State) -> ! {
    unsafe {
        if (*L).errfunc != 0 as ptrdiff_t {
            let mut errfunc: StkId =
                ((*L).stack as *mut ::core::ffi::c_char).offset((*L).errfunc as isize) as StkId;
            if !((*errfunc).tt_ & 0xf as ::core::ffi::c_int == 6 as ::core::ffi::c_int) {
                luaD_throw(L, 6 as ::core::ffi::c_int);
            }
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
            let mut io2_0: *const TValue = errfunc as *const TValue;
            let mut io1_0: *mut TValue = (*L).top.offset(-(1 as ::core::ffi::c_int as isize));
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
            (*L).top = (*L).top.offset(1);
            if (*L).stack_last.offset_from((*L).top) as ::core::ffi::c_long <= 0 as ::core::ffi::c_long {
                luaD_growstack(L, 0 as ::core::ffi::c_int);
            }
            luaD_call(
                L,
                (*L).top.offset(-(2 as ::core::ffi::c_int as isize)),
                1 as ::core::ffi::c_int,
                0 as ::core::ffi::c_int,
            );
        }
        luaD_throw(L, 2 as ::core::ffi::c_int);
    }
}
pub unsafe fn luaG_runerror(
    L: *mut lua_State,
    fmt: *const ::core::ffi::c_char,
    args: &[crate::fmtargs::LuaFmtArg],
) -> ! {
    unsafe {
        addinfo(L, crate::lobject::luaO_pushvfstring(L, fmt, args));
        luaG_errormsg(L);
    }
}
