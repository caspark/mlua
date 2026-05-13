use crate::ffi::c::{floor, memcpy};
use crate::ffi::lua_core::{
    custom_pow, luaC_barrier_, luaC_barrierback_, luaC_barrierproto_, luaC_step, luaD_call, luaD_growstack,
    luaD_hook, luaD_poscall, luaD_precall, luaD_throw, luaF_close, luaF_findupval, luaF_newLclosure,
    luaG_aritherror, luaG_concaterror, luaG_ordererror, luaG_typeerror, luaH_get, luaH_getn, luaH_new,
    luaH_newkey, luaH_resize, luaH_setlist, luaO_arith, luaO_fb2int, luaO_str2d, luaS_eqlngstr, luaS_newlstr,
    luaT_gettm, luaT_gettmbyobj, luaZ_openspace,
};
use crate::ffi::lua_statics::{luaO_nilobject_, luaP_opmodes};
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
pub const OP_EXTRAARG: OpCode = 39;
pub const OP_VARARG: OpCode = 38;
pub const OP_CLOSURE: OpCode = 37;
pub const OP_SETLIST: OpCode = 36;
pub const OP_TFORLOOP: OpCode = 35;
pub const OP_TFORCALL: OpCode = 34;
pub const OP_FORPREP: OpCode = 33;
pub const OP_FORLOOP: OpCode = 32;
pub const OP_RETURN: OpCode = 31;
pub const OP_TAILCALL: OpCode = 30;
pub const OP_CALL: OpCode = 29;
pub const OP_TESTSET: OpCode = 28;
pub const OP_TEST: OpCode = 27;
pub const OP_LE: OpCode = 26;
pub const OP_LT: OpCode = 25;
pub const OP_EQ: OpCode = 24;
pub const OP_JMP: OpCode = 23;
pub const OP_CONCAT: OpCode = 22;
pub const OP_LEN: OpCode = 21;
pub const OP_NOT: OpCode = 20;
pub const OP_UNM: OpCode = 19;
pub const OP_POW: OpCode = 18;
pub const OP_MOD: OpCode = 17;
pub const OP_DIV: OpCode = 16;
pub const OP_MUL: OpCode = 15;
pub const OP_SUB: OpCode = 14;
pub const OP_ADD: OpCode = 13;
pub const OP_SELF: OpCode = 12;
pub const OP_NEWTABLE: OpCode = 11;
pub const OP_SETTABLE: OpCode = 10;
pub const OP_SETUPVAL: OpCode = 9;
pub const OP_SETTABUP: OpCode = 8;
pub const OP_GETTABLE: OpCode = 7;
pub const OP_GETTABUP: OpCode = 6;
pub const OP_GETUPVAL: OpCode = 5;
pub const OP_LOADNIL: OpCode = 4;
pub const OP_LOADBOOL: OpCode = 3;
pub const OP_LOADKX: OpCode = 2;
pub const OP_LOADK: OpCode = 1;
pub const OP_MOVE: OpCode = 0;
pub type OpArgMask = ::core::ffi::c_uint;
pub const OpArgK: OpArgMask = 3;
pub const OpArgR: OpArgMask = 2;
pub const OpArgU: OpArgMask = 1;
pub const OpArgN: OpArgMask = 0;
#[no_mangle]
pub unsafe extern "C" fn luaV_tonumber(mut obj: *const TValue, mut n: *mut TValue) -> *const TValue {
    unsafe {
        let mut num: lua_Number = 0.;
        if (*obj).tt_ == 3 as ::core::ffi::c_int {
            return obj;
        }
        if (*obj).tt_ & 0xf as ::core::ffi::c_int == 4 as ::core::ffi::c_int && {
            debug_assert!((*obj).tt_ & 0xf as ::core::ffi::c_int == 4 as ::core::ffi::c_int);
            debug_assert!((*obj).tt_ & 0xf as ::core::ffi::c_int == 4 as ::core::ffi::c_int);
            luaO_str2d(
                (&raw mut (*(*obj).value_.gc).ts).offset(1 as ::core::ffi::c_int as isize)
                    as *const ::core::ffi::c_char,
                (*&raw mut (*(*obj).value_.gc).ts).tsv.len,
                &raw mut num,
            ) != 0
        } {
            let mut io: *mut TValue = n;
            (*io).value_.n = num;
            (*io).tt_ = 3 as ::core::ffi::c_int;
            return n;
        } else {
            return ::core::ptr::null::<TValue>();
        };
    }
}
#[no_mangle]
pub unsafe extern "C" fn luaV_tostring(mut L: *mut lua_State, mut obj: StkId) -> ::core::ffi::c_int {
    unsafe {
        if !((*obj).tt_ == 3 as ::core::ffi::c_int) {
            return 0 as ::core::ffi::c_int;
        } else {
            let mut s: [::core::ffi::c_char; 32] = [0; 32];
            debug_assert!((*obj).tt_ == 3 as ::core::ffi::c_int);
            let mut n: lua_Number = (*obj).value_.n;
            let mut l: ::core::ffi::c_int =
                crate::dlua_printf::write_lua_number_g14(&raw mut s as *mut ::core::ffi::c_char, n);
            let mut io: *mut TValue = obj as *mut TValue;
            let mut x_: *mut TString = luaS_newlstr(L, &raw mut s as *mut ::core::ffi::c_char, l as size_t);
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
            return 1 as ::core::ffi::c_int;
        };
    }
}
unsafe extern "C" fn traceexec(mut L: *mut lua_State) {
    unsafe {
        let mut ci: *mut CallInfo = (*L).ci;
        let mut mask: lu_byte = (*L).hookmask;
        let mut counthook: ::core::ffi::c_int =
            (mask as ::core::ffi::c_int & (1 as ::core::ffi::c_int) << 3 as ::core::ffi::c_int != 0
                && (*L).hookcount == 0 as ::core::ffi::c_int) as ::core::ffi::c_int;
        if counthook != 0 {
            (*L).hookcount = (*L).basehookcount;
        }
        if (*ci).callstatus as ::core::ffi::c_int & (1 as ::core::ffi::c_int) << 7 as ::core::ffi::c_int != 0
        {
            (*ci).callstatus = ((*ci).callstatus as ::core::ffi::c_int
                & !((1 as ::core::ffi::c_int) << 7 as ::core::ffi::c_int))
                as lu_byte;
            return;
        }
        if counthook != 0 {
            luaD_hook(L, 3 as ::core::ffi::c_int, -(1 as ::core::ffi::c_int));
        }
        if mask as ::core::ffi::c_int & (1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int != 0 {
            debug_assert!(
                (*(*ci).func).tt_
                    == 6 as ::core::ffi::c_int
                        | (0 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int
                        | (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int
            );
            let mut p: *mut Proto = (*&raw mut (*(*(*ci).func).value_.gc).cl.l).p as *mut Proto;
            let mut npc: ::core::ffi::c_int = (*ci).u.l.savedpc.offset_from((*p).code) as ::core::ffi::c_long
                as ::core::ffi::c_int
                - 1 as ::core::ffi::c_int;
            let mut newline: ::core::ffi::c_int = if !(*p).lineinfo.is_null() {
                *(*p).lineinfo.offset(npc as isize)
            } else {
                0 as ::core::ffi::c_int
            };
            if npc == 0 as ::core::ffi::c_int
                || (*ci).u.l.savedpc <= (*L).oldpc
                || newline
                    != (if !(*p).lineinfo.is_null() {
                        *(*p).lineinfo.offset(
                            ((*L).oldpc.offset_from((*p).code) as ::core::ffi::c_long as ::core::ffi::c_int
                                - 1 as ::core::ffi::c_int) as isize,
                        )
                    } else {
                        0 as ::core::ffi::c_int
                    })
            {
                luaD_hook(L, 2 as ::core::ffi::c_int, newline);
            }
        }
        (*L).oldpc = (*ci).u.l.savedpc;
        if (*L).status as ::core::ffi::c_int == 1 as ::core::ffi::c_int {
            if counthook != 0 {
                (*L).hookcount = 1 as ::core::ffi::c_int;
            }
            (*ci).u.l.savedpc = (*ci).u.l.savedpc.offset(-1);
            (*ci).callstatus = ((*ci).callstatus as ::core::ffi::c_int
                | (1 as ::core::ffi::c_int) << 7 as ::core::ffi::c_int)
                as lu_byte;
            (*ci).func = (*L).top.offset(-(1 as ::core::ffi::c_int as isize));
            luaD_throw(L, 1 as ::core::ffi::c_int);
        }
    }
}
unsafe extern "C" fn callTM(
    mut L: *mut lua_State,
    mut f: *const TValue,
    mut p1: *const TValue,
    mut p2: *const TValue,
    mut p3: *mut TValue,
    mut hasres: ::core::ffi::c_int,
) {
    unsafe {
        let mut result: ptrdiff_t =
            (p3 as *mut ::core::ffi::c_char).offset_from((*L).stack as *mut ::core::ffi::c_char) as ptrdiff_t;
        let mut io2: *const TValue = f;
        let c2rust_fresh0 = (*L).top;
        (*L).top = (*L).top.offset(1);
        let mut io1: *mut TValue = c2rust_fresh0;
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
        let mut io2_0: *const TValue = p1;
        let c2rust_fresh1 = (*L).top;
        (*L).top = (*L).top.offset(1);
        let mut io1_0: *mut TValue = c2rust_fresh1;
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
        let mut io2_1: *const TValue = p2;
        let c2rust_fresh2 = (*L).top;
        (*L).top = (*L).top.offset(1);
        let mut io1_1: *mut TValue = c2rust_fresh2;
        (*io1_1).value_ = (*io2_1).value_;
        (*io1_1).tt_ = (*io2_1).tt_;
        if !((*io1_1).tt_ & (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int == 0 || {
            debug_assert!((*io1_1).tt_ & (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int != 0);
            (*io1_1).tt_ & 0x3f as ::core::ffi::c_int == (*(*io1_1).value_.gc).gch.tt as ::core::ffi::c_int
                && {
                    debug_assert!((*io1_1).tt_ & (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int != 0);
                    ((*(*io1_1).value_.gc).gch.marked as ::core::ffi::c_int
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
        if hasres == 0 {
            let mut io2_2: *const TValue = p3;
            let c2rust_fresh3 = (*L).top;
            (*L).top = (*L).top.offset(1);
            let mut io1_2: *mut TValue = c2rust_fresh3;
            (*io1_2).value_ = (*io2_2).value_;
            (*io1_2).tt_ = (*io2_2).tt_;
            if !((*io1_2).tt_ & (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int == 0 || {
                debug_assert!((*io1_2).tt_ & (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int != 0);
                (*io1_2).tt_ & 0x3f as ::core::ffi::c_int
                    == (*(*io1_2).value_.gc).gch.tt as ::core::ffi::c_int
                    && {
                        debug_assert!(
                            (*io1_2).tt_ & (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int != 0
                        );
                        ((*(*io1_2).value_.gc).gch.marked as ::core::ffi::c_int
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
        if (*L).stack_last.offset_from((*L).top) as ::core::ffi::c_long <= 0 as ::core::ffi::c_long {
            luaD_growstack(L, 0 as ::core::ffi::c_int);
        }
        luaD_call(
            L,
            (*L).top.offset(-((4 as ::core::ffi::c_int - hasres) as isize)),
            hasres,
            (*(*L).ci).callstatus as ::core::ffi::c_int
                & (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int,
        );
        if hasres != 0 {
            p3 = ((*L).stack as *mut ::core::ffi::c_char).offset(result as isize) as *mut TValue;
            (*L).top = (*L).top.offset(-1);
            let mut io2_3: *const TValue = (*L).top as *const TValue;
            let mut io1_3: *mut TValue = p3;
            (*io1_3).value_ = (*io2_3).value_;
            (*io1_3).tt_ = (*io2_3).tt_;
            if !((*io1_3).tt_ & (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int == 0 || {
                debug_assert!((*io1_3).tt_ & (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int != 0);
                (*io1_3).tt_ & 0x3f as ::core::ffi::c_int
                    == (*(*io1_3).value_.gc).gch.tt as ::core::ffi::c_int
                    && {
                        debug_assert!(
                            (*io1_3).tt_ & (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int != 0
                        );
                        ((*(*io1_3).value_.gc).gch.marked as ::core::ffi::c_int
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
}
#[no_mangle]
pub unsafe extern "C" fn luaV_gettable(
    mut L: *mut lua_State,
    mut t: *const TValue,
    mut key: *mut TValue,
    mut val: StkId,
) {
    unsafe {
        let mut loop_0: ::core::ffi::c_int = 0;
        loop_0 = 0 as ::core::ffi::c_int;
        while loop_0 < 100 as ::core::ffi::c_int {
            let mut tm: *const TValue = ::core::ptr::null::<TValue>();
            if (*t).tt_ == 5 as ::core::ffi::c_int | (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int {
                debug_assert!(
                    (*t).tt_
                        == 5 as ::core::ffi::c_int | (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int
                );
                let mut h: *mut Table = &raw mut (*(*t).value_.gc).h;
                let mut res: *const TValue = luaH_get(::core::ptr::null_mut::<lua_State>(), h, key);
                if !((*res).tt_ == 0 as ::core::ffi::c_int) || {
                    tm = if (*h).metatable.is_null() {
                        ::core::ptr::null::<TValue>()
                    } else {
                        if (*(*h).metatable).flags as ::core::ffi::c_uint
                            & (1 as ::core::ffi::c_uint) << TM_INDEX as ::core::ffi::c_int
                            != 0
                        {
                            ::core::ptr::null::<TValue>()
                        } else {
                            luaT_gettm(
                                (*h).metatable as *mut Table,
                                TM_INDEX,
                                (*(*L).l_G).tmname[TM_INDEX as ::core::ffi::c_int as usize],
                            )
                        }
                    };
                    tm.is_null()
                } {
                    let mut io2: *const TValue = res;
                    let mut io1: *mut TValue = val as *mut TValue;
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
                    return;
                }
            } else {
                tm = luaT_gettmbyobj(L, t, TM_INDEX);
                if (*tm).tt_ == 0 as ::core::ffi::c_int {
                    luaG_typeerror(L, t, b"index\0".as_ptr() as *const ::core::ffi::c_char);
                }
            }
            if (*tm).tt_ & 0xf as ::core::ffi::c_int == 6 as ::core::ffi::c_int {
                callTM(L, tm, t, key, val as *mut TValue, 1 as ::core::ffi::c_int);
                return;
            }
            t = tm;
            loop_0 += 1;
        }
        crate::ldebug::luaG_runerror(
            L,
            b"loop in gettable\0".as_ptr() as *const ::core::ffi::c_char,
            &[],
        );
    }
}
#[no_mangle]
pub unsafe extern "C" fn luaV_settable(
    mut L: *mut lua_State,
    mut t: *const TValue,
    mut key: *mut TValue,
    mut val: StkId,
) {
    unsafe {
        let mut loop_0: ::core::ffi::c_int = 0;
        loop_0 = 0 as ::core::ffi::c_int;
        while loop_0 < 100 as ::core::ffi::c_int {
            let mut tm: *const TValue = ::core::ptr::null::<TValue>();
            if (*t).tt_ == 5 as ::core::ffi::c_int | (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int {
                debug_assert!(
                    (*t).tt_
                        == 5 as ::core::ffi::c_int | (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int
                );
                let mut h: *mut Table = &raw mut (*(*t).value_.gc).h;
                let mut oldval: *mut TValue = luaH_get(L, h, key) as *mut TValue;
                if !((*oldval).tt_ == 0 as ::core::ffi::c_int) || {
                    tm = if (*h).metatable.is_null() {
                        ::core::ptr::null::<TValue>()
                    } else {
                        if (*(*h).metatable).flags as ::core::ffi::c_uint
                            & (1 as ::core::ffi::c_uint) << TM_NEWINDEX as ::core::ffi::c_int
                            != 0
                        {
                            ::core::ptr::null::<TValue>()
                        } else {
                            luaT_gettm(
                                (*h).metatable as *mut Table,
                                TM_NEWINDEX,
                                (*(*L).l_G).tmname[TM_NEWINDEX as ::core::ffi::c_int as usize],
                            )
                        }
                    };
                    tm.is_null()
                        && (oldval != &raw const luaO_nilobject_ as *mut TValue || {
                            oldval = luaH_newkey(L, h, key);
                            1 as ::core::ffi::c_int != 0
                        })
                } {
                    let mut io2: *const TValue = val as *const TValue;
                    let mut io1: *mut TValue = oldval;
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
                    (*h).flags = 0 as lu_byte;
                    if (*val).tt_ & (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int != 0
                        && {
                            debug_assert!(
                                (*val).tt_ & (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int != 0
                            );
                            (*(*val).value_.gc).gch.marked as ::core::ffi::c_int
                                & ((1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int
                                    | (1 as ::core::ffi::c_int) << 1 as ::core::ffi::c_int)
                                != 0
                        }
                        && (*(h as *mut GCObject)).gch.marked as ::core::ffi::c_int
                            & (1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int
                            != 0
                    {
                        luaC_barrierback_(L, h as *mut GCObject);
                    }
                    return;
                }
            } else {
                tm = luaT_gettmbyobj(L, t, TM_NEWINDEX);
                if (*tm).tt_ == 0 as ::core::ffi::c_int {
                    luaG_typeerror(L, t, b"index\0".as_ptr() as *const ::core::ffi::c_char);
                }
            }
            if (*tm).tt_ & 0xf as ::core::ffi::c_int == 6 as ::core::ffi::c_int {
                callTM(L, tm, t, key, val as *mut TValue, 0 as ::core::ffi::c_int);
                return;
            }
            t = tm;
            loop_0 += 1;
        }
        crate::ldebug::luaG_runerror(
            L,
            b"loop in settable\0".as_ptr() as *const ::core::ffi::c_char,
            &[],
        );
    }
}
unsafe extern "C" fn call_binTM(
    mut L: *mut lua_State,
    mut p1: *const TValue,
    mut p2: *const TValue,
    mut res: StkId,
    mut event: TMS,
) -> ::core::ffi::c_int {
    unsafe {
        let mut tm: *const TValue = luaT_gettmbyobj(L, p1, event);
        if (*tm).tt_ == 0 as ::core::ffi::c_int {
            tm = luaT_gettmbyobj(L, p2, event);
        }
        if (*tm).tt_ == 0 as ::core::ffi::c_int {
            return 0 as ::core::ffi::c_int;
        }
        callTM(L, tm, p1, p2, res as *mut TValue, 1 as ::core::ffi::c_int);
        return 1 as ::core::ffi::c_int;
    }
}
unsafe extern "C" fn get_equalTM(
    mut L: *mut lua_State,
    mut mt1: *mut Table,
    mut mt2: *mut Table,
    mut event: TMS,
) -> *const TValue {
    unsafe {
        let mut tm1: *const TValue = if mt1.is_null() {
            ::core::ptr::null::<TValue>()
        } else if (*mt1).flags as ::core::ffi::c_uint
            & (1 as ::core::ffi::c_uint) << event as ::core::ffi::c_uint
            != 0
        {
            ::core::ptr::null::<TValue>()
        } else {
            luaT_gettm(mt1, event, (*(*L).l_G).tmname[event as usize])
        };
        let mut tm2: *const TValue = ::core::ptr::null::<TValue>();
        if tm1.is_null() {
            return ::core::ptr::null::<TValue>();
        }
        if mt1 == mt2 {
            return tm1;
        }
        tm2 = if mt2.is_null() {
            ::core::ptr::null::<TValue>()
        } else if (*mt2).flags as ::core::ffi::c_uint
            & (1 as ::core::ffi::c_uint) << event as ::core::ffi::c_uint
            != 0
        {
            ::core::ptr::null::<TValue>()
        } else {
            luaT_gettm(mt2, event, (*(*L).l_G).tmname[event as usize])
        };
        if tm2.is_null() {
            return ::core::ptr::null::<TValue>();
        }
        if (*tm1).tt_ == (*tm2).tt_ && luaV_equalobj_(::core::ptr::null_mut::<lua_State>(), tm1, tm2) != 0 {
            return tm1;
        }
        return ::core::ptr::null::<TValue>();
    }
}
unsafe extern "C" fn call_orderTM(
    mut L: *mut lua_State,
    mut p1: *const TValue,
    mut p2: *const TValue,
    mut event: TMS,
) -> ::core::ffi::c_int {
    unsafe {
        if call_binTM(L, p1, p2, (*L).top, event) == 0 {
            return -(1 as ::core::ffi::c_int);
        } else {
            return !((*(*L).top).tt_ == 0 as ::core::ffi::c_int
                || (*(*L).top).tt_ == 1 as ::core::ffi::c_int && {
                    debug_assert!((*(*L).top).tt_ == 1 as ::core::ffi::c_int);
                    (*(*L).top).value_.b == 0 as ::core::ffi::c_int
                }) as ::core::ffi::c_int;
        };
    }
}
unsafe extern "C" fn l_strcmp(mut ls: *const TString, mut rs: *const TString) -> ::core::ffi::c_int {
    unsafe {
        let l: *const lu_byte = ls.offset(1 as ::core::ffi::c_int as isize) as *const lu_byte;
        let ll: size_t = (*ls).tsv.len;
        let r: *const lu_byte = rs.offset(1 as ::core::ffi::c_int as isize) as *const lu_byte;
        let lr: size_t = (*rs).tsv.len;
        let limit = if ll < lr { ll } else { lr };
        let mut i: size_t = 0;
        while i < limit {
            let lc = *l.offset(i as isize) as ::core::ffi::c_int;
            let rc = *r.offset(i as isize) as ::core::ffi::c_int;
            if lc != rc {
                return lc - rc;
            }
            i = i.wrapping_add(1);
        }
        if ll == lr {
            0 as ::core::ffi::c_int
        } else if ll < lr {
            -(1 as ::core::ffi::c_int)
        } else {
            1 as ::core::ffi::c_int
        }
    }
}
#[no_mangle]
pub unsafe extern "C" fn luaV_lessthan(
    mut L: *mut lua_State,
    mut l: *const TValue,
    mut r: *const TValue,
) -> ::core::ffi::c_int {
    unsafe {
        let mut res: ::core::ffi::c_int = 0;
        if (*l).tt_ == 3 as ::core::ffi::c_int && (*r).tt_ == 3 as ::core::ffi::c_int {
            debug_assert!((*l).tt_ == 3 as ::core::ffi::c_int);
            debug_assert!((*r).tt_ == 3 as ::core::ffi::c_int);
            return ((*l).value_.n < (*r).value_.n) as ::core::ffi::c_int;
        } else if (*l).tt_ & 0xf as ::core::ffi::c_int == 4 as ::core::ffi::c_int
            && (*r).tt_ & 0xf as ::core::ffi::c_int == 4 as ::core::ffi::c_int
        {
            debug_assert!((*l).tt_ & 0xf as ::core::ffi::c_int == 4 as ::core::ffi::c_int);
            debug_assert!((*r).tt_ & 0xf as ::core::ffi::c_int == 4 as ::core::ffi::c_int);
            return (l_strcmp(&raw mut (*(*l).value_.gc).ts, &raw mut (*(*r).value_.gc).ts)
                < 0 as ::core::ffi::c_int) as ::core::ffi::c_int;
        } else {
            res = call_orderTM(L, l, r, TM_LT);
            if res < 0 as ::core::ffi::c_int {
                luaG_ordererror(L, l, r);
            }
        }
        return res;
    }
}
#[no_mangle]
pub unsafe extern "C" fn luaV_lessequal(
    mut L: *mut lua_State,
    mut l: *const TValue,
    mut r: *const TValue,
) -> ::core::ffi::c_int {
    unsafe {
        let mut res: ::core::ffi::c_int = 0;
        if (*l).tt_ == 3 as ::core::ffi::c_int && (*r).tt_ == 3 as ::core::ffi::c_int {
            debug_assert!((*l).tt_ == 3 as ::core::ffi::c_int);
            debug_assert!((*r).tt_ == 3 as ::core::ffi::c_int);
            return ((*l).value_.n <= (*r).value_.n) as ::core::ffi::c_int;
        } else if (*l).tt_ & 0xf as ::core::ffi::c_int == 4 as ::core::ffi::c_int
            && (*r).tt_ & 0xf as ::core::ffi::c_int == 4 as ::core::ffi::c_int
        {
            debug_assert!((*l).tt_ & 0xf as ::core::ffi::c_int == 4 as ::core::ffi::c_int);
            debug_assert!((*r).tt_ & 0xf as ::core::ffi::c_int == 4 as ::core::ffi::c_int);
            return (l_strcmp(&raw mut (*(*l).value_.gc).ts, &raw mut (*(*r).value_.gc).ts)
                <= 0 as ::core::ffi::c_int) as ::core::ffi::c_int;
        } else {
            res = call_orderTM(L, l, r, TM_LE);
            if res >= 0 as ::core::ffi::c_int {
                return res;
            } else {
                res = call_orderTM(L, r, l, TM_LT);
                if res < 0 as ::core::ffi::c_int {
                    luaG_ordererror(L, l, r);
                }
            }
        }
        return (res == 0) as ::core::ffi::c_int;
    }
}
#[no_mangle]
pub unsafe extern "C" fn luaV_equalobj_(
    mut L: *mut lua_State,
    mut t1: *const TValue,
    mut t2: *const TValue,
) -> ::core::ffi::c_int {
    unsafe {
        let mut tm: *const TValue = ::core::ptr::null::<TValue>();
        debug_assert!((*t1).tt_ == (*t2).tt_);
        match (*t1).tt_ & 0x3f as ::core::ffi::c_int {
            0 => return 1 as ::core::ffi::c_int,
            3 => {
                debug_assert!((*t1).tt_ == 3 as ::core::ffi::c_int);
                debug_assert!((*t2).tt_ == 3 as ::core::ffi::c_int);
                return ((*t1).value_.n == (*t2).value_.n) as ::core::ffi::c_int;
            }
            1 => {
                debug_assert!((*t1).tt_ == 1 as ::core::ffi::c_int);
                debug_assert!((*t2).tt_ == 1 as ::core::ffi::c_int);
                return ((*t1).value_.b == (*t2).value_.b) as ::core::ffi::c_int;
            }
            2 => {
                debug_assert!((*t1).tt_ == 2 as ::core::ffi::c_int);
                debug_assert!((*t2).tt_ == 2 as ::core::ffi::c_int);
                return ((*t1).value_.p == (*t2).value_.p) as ::core::ffi::c_int;
            }
            22 => {
                debug_assert!(
                    (*t1).tt_
                        == 6 as ::core::ffi::c_int | (1 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int
                );
                debug_assert!(
                    (*t2).tt_
                        == 6 as ::core::ffi::c_int | (1 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int
                );
                return match ((*t1).value_.f, (*t2).value_.f) {
                    (Some(f1), Some(f2)) => ::core::ptr::fn_addr_eq(f1, f2) as ::core::ffi::c_int,
                    (None, None) => 1 as ::core::ffi::c_int,
                    _ => 0 as ::core::ffi::c_int,
                };
            }
            4 => {
                debug_assert!((*t1).tt_ & 0xf as ::core::ffi::c_int == 4 as ::core::ffi::c_int);
                debug_assert!(
                    (*&raw mut (*(*t1).value_.gc).ts).tsv.tt as ::core::ffi::c_int
                        == 4 as ::core::ffi::c_int | (0 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int
                );
                debug_assert!((*t1).tt_ & 0xf as ::core::ffi::c_int == 4 as ::core::ffi::c_int);
                debug_assert!((*t2).tt_ & 0xf as ::core::ffi::c_int == 4 as ::core::ffi::c_int);
                return (&raw mut (*(*t1).value_.gc).ts == &raw mut (*(*t2).value_.gc).ts)
                    as ::core::ffi::c_int;
            }
            20 => {
                debug_assert!((*t1).tt_ & 0xf as ::core::ffi::c_int == 4 as ::core::ffi::c_int);
                debug_assert!((*t2).tt_ & 0xf as ::core::ffi::c_int == 4 as ::core::ffi::c_int);
                return luaS_eqlngstr(&raw mut (*(*t1).value_.gc).ts, &raw mut (*(*t2).value_.gc).ts);
            }
            7 => {
                debug_assert!(
                    (*t1).tt_
                        == 7 as ::core::ffi::c_int | (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int
                );
                debug_assert!(
                    (*t2).tt_
                        == 7 as ::core::ffi::c_int | (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int
                );
                if &raw mut (*&raw mut (*(*t1).value_.gc).u).uv
                    == &raw mut (*&raw mut (*(*t2).value_.gc).u).uv
                {
                    return 1 as ::core::ffi::c_int;
                } else if L.is_null() {
                    return 0 as ::core::ffi::c_int;
                }
                debug_assert!(
                    (*t1).tt_
                        == 7 as ::core::ffi::c_int | (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int
                );
                debug_assert!(
                    (*t2).tt_
                        == 7 as ::core::ffi::c_int | (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int
                );
                tm = get_equalTM(
                    L,
                    (*&raw mut (*(*t1).value_.gc).u).uv.metatable as *mut Table,
                    (*&raw mut (*(*t2).value_.gc).u).uv.metatable as *mut Table,
                    TM_EQ,
                );
            }
            5 => {
                debug_assert!(
                    (*t1).tt_
                        == 5 as ::core::ffi::c_int | (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int
                );
                debug_assert!(
                    (*t2).tt_
                        == 5 as ::core::ffi::c_int | (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int
                );
                if &raw mut (*(*t1).value_.gc).h == &raw mut (*(*t2).value_.gc).h {
                    return 1 as ::core::ffi::c_int;
                } else if L.is_null() {
                    return 0 as ::core::ffi::c_int;
                }
                debug_assert!(
                    (*t1).tt_
                        == 5 as ::core::ffi::c_int | (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int
                );
                debug_assert!(
                    (*t2).tt_
                        == 5 as ::core::ffi::c_int | (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int
                );
                tm = get_equalTM(
                    L,
                    (*&raw mut (*(*t1).value_.gc).h).metatable as *mut Table,
                    (*&raw mut (*(*t2).value_.gc).h).metatable as *mut Table,
                    TM_EQ,
                );
            }
            _ => {
                debug_assert!((*t1).tt_ & (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int != 0);
                debug_assert!((*t1).tt_ & (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int != 0);
                debug_assert!((*t2).tt_ & (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int != 0);
                return ((*t1).value_.gc == (*t2).value_.gc) as ::core::ffi::c_int;
            }
        }
        if tm.is_null() {
            return 0 as ::core::ffi::c_int;
        }
        callTM(L, tm, t1, t2, (*L).top as *mut TValue, 1 as ::core::ffi::c_int);
        return !((*(*L).top).tt_ == 0 as ::core::ffi::c_int
            || (*(*L).top).tt_ == 1 as ::core::ffi::c_int && {
                debug_assert!((*(*L).top).tt_ == 1 as ::core::ffi::c_int);
                (*(*L).top).value_.b == 0 as ::core::ffi::c_int
            }) as ::core::ffi::c_int;
    }
}
#[no_mangle]
pub unsafe extern "C" fn luaV_concat(mut L: *mut lua_State, mut total: ::core::ffi::c_int) {
    unsafe {
        if total < 2 as ::core::ffi::c_int {
            crate::ldebug::luaG_runerror(
                L,
                b"attempted to CONCAT less than 2 values (%d)\0".as_ptr() as *const ::core::ffi::c_char,
                &[crate::fmtargs::LuaFmtArg::Int(total as ::core::ffi::c_int)],
            );
        }
        loop {
            let mut top: StkId = (*L).top;
            let mut n: ::core::ffi::c_int = 2 as ::core::ffi::c_int;
            if !((*top.offset(-(2 as ::core::ffi::c_int as isize))).tt_ & 0xf as ::core::ffi::c_int
                == 4 as ::core::ffi::c_int
                || (*top.offset(-(2 as ::core::ffi::c_int as isize))).tt_ == 3 as ::core::ffi::c_int)
                || !((*top.offset(-(1 as ::core::ffi::c_int as isize))).tt_ & 0xf as ::core::ffi::c_int
                    == 4 as ::core::ffi::c_int
                    || luaV_tostring(L, top.offset(-(1 as ::core::ffi::c_int as isize))) != 0)
            {
                if call_binTM(
                    L,
                    top.offset(-(2 as ::core::ffi::c_int as isize)) as *const TValue,
                    top.offset(-(1 as ::core::ffi::c_int as isize)) as *const TValue,
                    top.offset(-(2 as ::core::ffi::c_int as isize)),
                    TM_CONCAT,
                ) == 0
                {
                    luaG_concaterror(
                        L,
                        top.offset(-(2 as ::core::ffi::c_int as isize)),
                        top.offset(-(1 as ::core::ffi::c_int as isize)),
                    );
                }
            } else {
                debug_assert!(
                    (*top.offset(-(1 as ::core::ffi::c_int as isize))).tt_ & 0xf as ::core::ffi::c_int
                        == 4 as ::core::ffi::c_int
                );
                if (*&raw mut (*(*top.offset(-(1 as ::core::ffi::c_int as isize))).value_.gc).ts)
                    .tsv
                    .len
                    == 0 as size_t
                {
                    ((*top.offset(-(2 as ::core::ffi::c_int as isize))).tt_ & 0xf as ::core::ffi::c_int
                        == 4 as ::core::ffi::c_int
                        || luaV_tostring(L, top.offset(-(2 as ::core::ffi::c_int as isize))) != 0)
                        as ::core::ffi::c_int;
                } else if (*top.offset(-(2 as ::core::ffi::c_int as isize))).tt_ & 0xf as ::core::ffi::c_int
                    == 4 as ::core::ffi::c_int
                    && {
                        debug_assert!(
                            (*top.offset(-(2 as ::core::ffi::c_int as isize))).tt_
                                & 0xf as ::core::ffi::c_int
                                == 4 as ::core::ffi::c_int
                        );
                        (*&raw mut (*(*top.offset(-(2 as ::core::ffi::c_int as isize))).value_.gc).ts)
                            .tsv
                            .len
                            == 0 as size_t
                    }
                {
                    let mut io2: *const TValue =
                        top.offset(-(1 as ::core::ffi::c_int as isize)) as *const TValue;
                    let mut io1: *mut TValue = top.offset(-(2 as ::core::ffi::c_int as isize));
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
                } else {
                    debug_assert!(
                        (*top.offset(-(1 as ::core::ffi::c_int as isize))).tt_ & 0xf as ::core::ffi::c_int
                            == 4 as ::core::ffi::c_int
                    );
                    let mut tl: size_t =
                        (*&raw mut (*(*top.offset(-(1 as ::core::ffi::c_int as isize))).value_.gc).ts)
                            .tsv
                            .len;
                    let mut buffer: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<::core::ffi::c_char>();
                    let mut i: ::core::ffi::c_int = 0;
                    i = 1 as ::core::ffi::c_int;
                    while i < total
                        && ((*top
                            .offset(-(i as isize))
                            .offset(-(1 as ::core::ffi::c_int as isize)))
                        .tt_ & 0xf as ::core::ffi::c_int
                            == 4 as ::core::ffi::c_int
                            || luaV_tostring(
                                L,
                                top.offset(-(i as isize))
                                    .offset(-(1 as ::core::ffi::c_int as isize)),
                            ) != 0)
                    {
                        debug_assert!(
                            (*top
                                .offset(-(i as isize))
                                .offset(-(1 as ::core::ffi::c_int as isize)))
                            .tt_ & 0xf as ::core::ffi::c_int
                                == 4 as ::core::ffi::c_int
                        );
                        let mut l: size_t = (*&raw mut (*(*top
                            .offset(-(i as isize))
                            .offset(-(1 as ::core::ffi::c_int as isize)))
                        .value_
                        .gc)
                            .ts)
                            .tsv
                            .len;
                        if l as usize
                            >= (!(0 as ::core::ffi::c_int as size_t) as usize)
                                .wrapping_sub(2 as usize)
                                .wrapping_div(::core::mem::size_of::<::core::ffi::c_char>() as usize)
                                .wrapping_sub(tl as usize)
                        {
                            crate::ldebug::luaG_runerror(
                                L,
                                b"string length overflow\0".as_ptr() as *const ::core::ffi::c_char,
                                &[],
                            );
                        }
                        tl = tl.wrapping_add(l);
                        i += 1;
                    }
                    buffer = luaZ_openspace(L, &raw mut (*(*L).l_G).buff, tl);
                    tl = 0 as size_t;
                    n = i;
                    loop {
                        debug_assert!(
                            (*top.offset(-(i as isize))).tt_ & 0xf as ::core::ffi::c_int
                                == 4 as ::core::ffi::c_int
                        );
                        let mut l_0: size_t =
                            (*&raw mut (*(*top.offset(-(i as isize))).value_.gc).ts).tsv.len;
                        debug_assert!(
                            (*top.offset(-(i as isize))).tt_ & 0xf as ::core::ffi::c_int
                                == 4 as ::core::ffi::c_int
                        );
                        memcpy(
                            buffer.offset(tl as isize) as *mut ::core::ffi::c_void,
                            (&raw mut (*(*top.offset(-(i as isize))).value_.gc).ts)
                                .offset(1 as ::core::ffi::c_int as isize)
                                as *const ::core::ffi::c_char
                                as *const ::core::ffi::c_void,
                            l_0.wrapping_mul(::core::mem::size_of::<::core::ffi::c_char>() as size_t),
                        );
                        tl = tl.wrapping_add(l_0);
                        i -= 1;
                        if !(i > 0 as ::core::ffi::c_int) {
                            break;
                        }
                    }
                    let mut io: *mut TValue = top.offset(-(n as isize));
                    let mut x_: *mut TString = luaS_newlstr(L, buffer, tl);
                    (*io).value_.gc = x_ as *mut GCObject;
                    (*io).tt_ = (*x_).tsv.tt as ::core::ffi::c_int
                        | (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int;
                    if !((*io).tt_ & (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int == 0 || {
                        debug_assert!((*io).tt_ & (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int != 0);
                        (*io).tt_ & 0x3f as ::core::ffi::c_int
                            == (*(*io).value_.gc).gch.tt as ::core::ffi::c_int
                            && {
                                debug_assert!(
                                    (*io).tt_ & (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int != 0
                                );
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
                }
            }
            total -= n - 1 as ::core::ffi::c_int;
            (*L).top = (*L).top.offset(-((n - 1 as ::core::ffi::c_int) as isize));
            if !(total > 1 as ::core::ffi::c_int) {
                break;
            }
        }
    }
}
#[no_mangle]
pub unsafe extern "C" fn luaV_objlen(mut L: *mut lua_State, mut ra: StkId, mut rb: *const TValue) {
    unsafe {
        let mut tm: *const TValue = ::core::ptr::null::<TValue>();
        match (*rb).tt_ & 0xf as ::core::ffi::c_int {
            5 => {
                debug_assert!(
                    (*rb).tt_
                        == 5 as ::core::ffi::c_int | (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int
                );
                let mut h: *mut Table = &raw mut (*(*rb).value_.gc).h;
                tm = if (*h).metatable.is_null() {
                    ::core::ptr::null::<TValue>()
                } else if (*(*h).metatable).flags as ::core::ffi::c_uint
                    & (1 as ::core::ffi::c_uint) << TM_LEN as ::core::ffi::c_int
                    != 0
                {
                    ::core::ptr::null::<TValue>()
                } else {
                    luaT_gettm(
                        (*h).metatable as *mut Table,
                        TM_LEN,
                        (*(*L).l_G).tmname[TM_LEN as ::core::ffi::c_int as usize],
                    )
                };
                if tm.is_null() {
                    let mut io: *mut TValue = ra as *mut TValue;
                    (*io).value_.n = luaH_getn(h) as lua_Number;
                    (*io).tt_ = 3 as ::core::ffi::c_int;
                    return;
                }
            }
            4 => {
                let mut io_0: *mut TValue = ra as *mut TValue;
                debug_assert!((*rb).tt_ & 0xf as ::core::ffi::c_int == 4 as ::core::ffi::c_int);
                (*io_0).value_.n = (*&raw mut (*(*rb).value_.gc).ts).tsv.len as lua_Number;
                (*io_0).tt_ = 3 as ::core::ffi::c_int;
                return;
            }
            _ => {
                tm = luaT_gettmbyobj(L, rb, TM_LEN);
                if (*tm).tt_ == 0 as ::core::ffi::c_int {
                    luaG_typeerror(L, rb, b"get length of\0".as_ptr() as *const ::core::ffi::c_char);
                }
            }
        }
        callTM(L, tm, rb, rb, ra as *mut TValue, 1 as ::core::ffi::c_int);
    }
}
#[no_mangle]
pub unsafe extern "C" fn luaV_arith(
    mut L: *mut lua_State,
    mut ra: StkId,
    mut rb: *const TValue,
    mut rc: *const TValue,
    mut op: TMS,
) {
    unsafe {
        let mut tempb: TValue = lua_TValue {
            value_: Value {
                gc: ::core::ptr::null::<GCObject>() as *mut GCObject,
            },
            tt_: 0,
        };
        let mut tempc: TValue = lua_TValue {
            value_: Value {
                gc: ::core::ptr::null::<GCObject>() as *mut GCObject,
            },
            tt_: 0,
        };
        let mut b: *const TValue = ::core::ptr::null::<TValue>();
        let mut c: *const TValue = ::core::ptr::null::<TValue>();
        b = luaV_tonumber(rb, &raw mut tempb);
        if !b.is_null() && {
            c = luaV_tonumber(rc, &raw mut tempc);
            !c.is_null()
        } {
            debug_assert!((*b).tt_ == 3 as ::core::ffi::c_int);
            debug_assert!((*c).tt_ == 3 as ::core::ffi::c_int);
            let mut res: lua_Number = luaO_arith(
                (op as ::core::ffi::c_uint)
                    .wrapping_sub(TM_ADD as ::core::ffi::c_int as ::core::ffi::c_uint)
                    .wrapping_add(0 as ::core::ffi::c_uint) as ::core::ffi::c_int,
                (*b).value_.n,
                (*c).value_.n,
            );
            let mut io: *mut TValue = ra as *mut TValue;
            (*io).value_.n = res;
            (*io).tt_ = 3 as ::core::ffi::c_int;
        } else if call_binTM(L, rb, rc, ra, op) == 0 {
            luaG_aritherror(L, rb, rc);
        }
    }
}
unsafe extern "C" fn getcached(
    mut p: *mut Proto,
    mut encup: *mut *mut UpVal,
    mut base: StkId,
) -> *mut Closure {
    unsafe {
        let mut c: *mut Closure = (*p).cache as *mut Closure;
        if !c.is_null() {
            let mut nup: ::core::ffi::c_int = (*p).sizeupvalues;
            let mut uv: *mut Upvaldesc = (*p).upvalues;
            let mut i: ::core::ffi::c_int = 0;
            i = 0 as ::core::ffi::c_int;
            while i < nup {
                let mut v: *mut TValue = if (*uv.offset(i as isize)).instack as ::core::ffi::c_int != 0 {
                    base.offset((*uv.offset(i as isize)).idx as ::core::ffi::c_int as isize)
                } else {
                    (**encup.offset((*uv.offset(i as isize)).idx as isize)).v
                };
                if (**(&raw mut (*c).l.upvals as *mut *mut UpVal).offset(i as isize)).v != v {
                    return ::core::ptr::null_mut::<Closure>();
                }
                i += 1;
            }
        }
        return c;
    }
}
unsafe extern "C" fn pushclosure(
    mut L: *mut lua_State,
    mut p: *mut Proto,
    mut encup: *mut *mut UpVal,
    mut base: StkId,
    mut ra: StkId,
) {
    unsafe {
        let mut nup: ::core::ffi::c_int = (*p).sizeupvalues;
        let mut uv: *mut Upvaldesc = (*p).upvalues;
        let mut i: ::core::ffi::c_int = 0;
        let mut ncl: *mut Closure = luaF_newLclosure(L, nup);
        (*ncl).l.p = p as *mut Proto;
        let mut io: *mut TValue = ra as *mut TValue;
        (*io).value_.gc = ncl as *mut GCObject;
        (*io).tt_ = 6 as ::core::ffi::c_int
            | (0 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int
            | (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int;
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
        i = 0 as ::core::ffi::c_int;
        while i < nup {
            if (*uv.offset(i as isize)).instack != 0 {
                let ref mut c2rust_fresh10 =
                    *(&raw mut (*ncl).l.upvals as *mut *mut UpVal).offset(i as isize);
                *c2rust_fresh10 = luaF_findupval(
                    L,
                    base.offset((*uv.offset(i as isize)).idx as ::core::ffi::c_int as isize),
                );
            } else {
                let ref mut c2rust_fresh11 =
                    *(&raw mut (*ncl).l.upvals as *mut *mut UpVal).offset(i as isize);
                *c2rust_fresh11 = *encup.offset((*uv.offset(i as isize)).idx as isize);
            }
            i += 1;
        }
        if (*(p as *mut GCObject)).gch.marked as ::core::ffi::c_int
            & (1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int
            != 0
        {
            luaC_barrierproto_(L, p, ncl);
        }
        (*p).cache = ncl as *mut Closure;
    }
}
#[no_mangle]
pub unsafe extern "C" fn luaV_finishOp(mut L: *mut lua_State) {
    unsafe {
        let mut ci: *mut CallInfo = (*L).ci;
        let mut base: StkId = (*ci).u.l.base;
        let mut inst: Instruction = *(*ci).u.l.savedpc.offset(-(1 as ::core::ffi::c_int as isize));
        let mut op: OpCode = (inst >> 0 as ::core::ffi::c_int
            & !(!(0 as ::core::ffi::c_int as Instruction) << 6 as ::core::ffi::c_int)
                << 0 as ::core::ffi::c_int) as OpCode;
        match op as ::core::ffi::c_uint {
            13 | 14 | 15 | 16 | 17 | 18 | 19 | 21 | 6 | 7 | 12 => {
                (*L).top = (*L).top.offset(-1);
                let mut io2: *const TValue = (*L).top as *const TValue;
                let mut io1: *mut TValue = base.offset(
                    (inst >> 0 as ::core::ffi::c_int + 6 as ::core::ffi::c_int
                        & !(!(0 as ::core::ffi::c_int as Instruction) << 8 as ::core::ffi::c_int)
                            << 0 as ::core::ffi::c_int) as ::core::ffi::c_int as isize,
                );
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
            26 | 25 | 24 => {
                let mut res: ::core::ffi::c_int = !((*(*L).top.offset(-(1 as ::core::ffi::c_int as isize)))
                    .tt_
                    == 0 as ::core::ffi::c_int
                    || (*(*L).top.offset(-(1 as ::core::ffi::c_int as isize))).tt_ == 1 as ::core::ffi::c_int
                        && {
                            debug_assert!(
                                (*(*L).top.offset(-(1 as ::core::ffi::c_int as isize))).tt_
                                    == 1 as ::core::ffi::c_int
                            );
                            (*(*L).top.offset(-(1 as ::core::ffi::c_int as isize))).value_.b
                                == 0 as ::core::ffi::c_int
                        }) as ::core::ffi::c_int;
                (*L).top = (*L).top.offset(-1);
                debug_assert!(
                    (inst
                        >> 0 as ::core::ffi::c_int
                            + 6 as ::core::ffi::c_int
                            + 8 as ::core::ffi::c_int
                            + 9 as ::core::ffi::c_int
                        & !(!(0 as ::core::ffi::c_int as Instruction) << 9 as ::core::ffi::c_int)
                            << 0 as ::core::ffi::c_int) as ::core::ffi::c_int
                        & (1 as ::core::ffi::c_int) << 9 as ::core::ffi::c_int - 1 as ::core::ffi::c_int
                        == 0
                );
                if op as ::core::ffi::c_uint == OP_LE as ::core::ffi::c_int as ::core::ffi::c_uint
                    && (*luaT_gettmbyobj(
                        L,
                        base.offset(
                            (inst
                                >> 0 as ::core::ffi::c_int
                                    + 6 as ::core::ffi::c_int
                                    + 8 as ::core::ffi::c_int
                                    + 9 as ::core::ffi::c_int
                                & !(!(0 as ::core::ffi::c_int as Instruction) << 9 as ::core::ffi::c_int)
                                    << 0 as ::core::ffi::c_int)
                                as ::core::ffi::c_int as isize,
                        ) as *const TValue,
                        TM_LE,
                    ))
                    .tt_ == 0 as ::core::ffi::c_int
                {
                    res = (res == 0) as ::core::ffi::c_int;
                }
                debug_assert!(
                    (*(*ci).u.l.savedpc >> 0 as ::core::ffi::c_int
                        & !(!(0 as ::core::ffi::c_int as Instruction) << 6 as ::core::ffi::c_int)
                            << 0 as ::core::ffi::c_int) as OpCode as ::core::ffi::c_uint
                        == OP_JMP as ::core::ffi::c_int as ::core::ffi::c_uint
                );
                if res
                    != (inst >> 0 as ::core::ffi::c_int + 6 as ::core::ffi::c_int
                        & !(!(0 as ::core::ffi::c_int as Instruction) << 8 as ::core::ffi::c_int)
                            << 0 as ::core::ffi::c_int) as ::core::ffi::c_int
                {
                    (*ci).u.l.savedpc = (*ci).u.l.savedpc.offset(1);
                }
            }
            22 => {
                let mut top: StkId = (*L).top.offset(-(1 as ::core::ffi::c_int as isize));
                let mut b: ::core::ffi::c_int = (inst
                    >> 0 as ::core::ffi::c_int
                        + 6 as ::core::ffi::c_int
                        + 8 as ::core::ffi::c_int
                        + 9 as ::core::ffi::c_int
                    & !(!(0 as ::core::ffi::c_int as Instruction) << 9 as ::core::ffi::c_int)
                        << 0 as ::core::ffi::c_int)
                    as ::core::ffi::c_int;
                let mut total: ::core::ffi::c_int =
                    top.offset(-(1 as ::core::ffi::c_int as isize))
                        .offset_from(base.offset(b as isize)) as ::core::ffi::c_long
                        as ::core::ffi::c_int;
                let mut io2_0: *const TValue = top as *const TValue;
                let mut io1_0: *mut TValue = top.offset(-(2 as ::core::ffi::c_int as isize));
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
                if total > 1 as ::core::ffi::c_int {
                    (*L).top = top.offset(-(1 as ::core::ffi::c_int as isize));
                    luaV_concat(L, total);
                }
                let mut io2_1: *const TValue =
                    (*L).top.offset(-(1 as ::core::ffi::c_int as isize)) as *const TValue;
                let mut io1_1: *mut TValue = (*ci).u.l.base.offset(
                    (inst >> 0 as ::core::ffi::c_int + 6 as ::core::ffi::c_int
                        & !(!(0 as ::core::ffi::c_int as Instruction) << 8 as ::core::ffi::c_int)
                            << 0 as ::core::ffi::c_int) as ::core::ffi::c_int as isize,
                );
                (*io1_1).value_ = (*io2_1).value_;
                (*io1_1).tt_ = (*io2_1).tt_;
                if !((*io1_1).tt_ & (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int == 0 || {
                    debug_assert!((*io1_1).tt_ & (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int != 0);
                    (*io1_1).tt_ & 0x3f as ::core::ffi::c_int
                        == (*(*io1_1).value_.gc).gch.tt as ::core::ffi::c_int
                        && {
                            debug_assert!(
                                (*io1_1).tt_ & (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int != 0
                            );
                            ((*(*io1_1).value_.gc).gch.marked as ::core::ffi::c_int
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
                (*L).top = (*ci).top;
            }
            34 => {
                debug_assert!(
                    (*(*ci).u.l.savedpc >> 0 as ::core::ffi::c_int
                        & !(!(0 as ::core::ffi::c_int as Instruction) << 6 as ::core::ffi::c_int)
                            << 0 as ::core::ffi::c_int) as OpCode as ::core::ffi::c_uint
                        == OP_TFORLOOP as ::core::ffi::c_int as ::core::ffi::c_uint
                );
                (*L).top = (*ci).top;
            }
            29 => {
                if (inst >> 0 as ::core::ffi::c_int + 6 as ::core::ffi::c_int + 8 as ::core::ffi::c_int
                    & !(!(0 as ::core::ffi::c_int as Instruction) << 9 as ::core::ffi::c_int)
                        << 0 as ::core::ffi::c_int) as ::core::ffi::c_int
                    - 1 as ::core::ffi::c_int
                    >= 0 as ::core::ffi::c_int
                {
                    (*L).top = (*ci).top;
                }
            }
            30 | 8 | 10 => {}
            _ => {
                debug_assert!(0 as ::core::ffi::c_int != 0);
            }
        };
    }
}
#[no_mangle]
pub unsafe extern "C" fn luaV_execute(mut L: *mut lua_State) {
    unsafe {
        let mut ci: *mut CallInfo = (*L).ci;
        let mut cl: *mut LClosure = ::core::ptr::null_mut::<LClosure>();
        let mut k: *mut TValue = ::core::ptr::null_mut::<TValue>();
        let mut base: StkId = ::core::ptr::null_mut::<TValue>();
        loop {
            debug_assert!(ci == (*L).ci);
            debug_assert!(
                (*(*ci).func).tt_
                    == 6 as ::core::ffi::c_int
                        | (0 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int
                        | (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int
            );
            cl = &raw mut (*(*(*ci).func).value_.gc).cl.l;
            k = (*(*cl).p).k;
            base = (*ci).u.l.base;
            loop {
                let c2rust_fresh4 = (*ci).u.l.savedpc;
                (*ci).u.l.savedpc = (*ci).u.l.savedpc.offset(1);
                let mut i: Instruction = *c2rust_fresh4;
                let mut ra: StkId = ::core::ptr::null_mut::<TValue>();
                if (*L).hookmask as ::core::ffi::c_int
                    & ((1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int
                        | (1 as ::core::ffi::c_int) << 3 as ::core::ffi::c_int)
                    != 0
                    && {
                        (*L).hookcount -= 1;
                        (*L).hookcount == 0 as ::core::ffi::c_int
                            || (*L).hookmask as ::core::ffi::c_int
                                & (1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int
                                != 0
                    }
                {
                    traceexec(L);
                    base = (*ci).u.l.base;
                }
                ra = base.offset(
                    (i >> 0 as ::core::ffi::c_int + 6 as ::core::ffi::c_int
                        & !(!(0 as ::core::ffi::c_int as Instruction) << 8 as ::core::ffi::c_int)
                            << 0 as ::core::ffi::c_int) as ::core::ffi::c_int as isize,
                );
                debug_assert!(base == (*ci).u.l.base);
                debug_assert!(base <= (*L).top && (*L).top < (*L).stack.offset((*L).stacksize as isize));
                match (i >> 0 as ::core::ffi::c_int
                    & !(!(0 as ::core::ffi::c_int as Instruction) << 6 as ::core::ffi::c_int)
                        << 0 as ::core::ffi::c_int) as OpCode as ::core::ffi::c_uint
                {
                    0 => {
                        debug_assert!(
                            (luaP_opmodes[(i >> 0 as ::core::ffi::c_int
                                & !(!(0 as ::core::ffi::c_int as Instruction) << 6 as ::core::ffi::c_int)
                                    << 0 as ::core::ffi::c_int)
                                as OpCode as usize] as ::core::ffi::c_int
                                >> 4 as ::core::ffi::c_int
                                & 3 as ::core::ffi::c_int) as OpArgMask
                                as ::core::ffi::c_uint
                                == OpArgR as ::core::ffi::c_int as ::core::ffi::c_uint
                        );
                        let mut io2: *const TValue = base.offset(
                            (i >> 0 as ::core::ffi::c_int
                                + 6 as ::core::ffi::c_int
                                + 8 as ::core::ffi::c_int
                                + 9 as ::core::ffi::c_int
                                & !(!(0 as ::core::ffi::c_int as Instruction) << 9 as ::core::ffi::c_int)
                                    << 0 as ::core::ffi::c_int)
                                as ::core::ffi::c_int as isize,
                        ) as *const TValue;
                        let mut io1: *mut TValue = ra as *mut TValue;
                        (*io1).value_ = (*io2).value_;
                        (*io1).tt_ = (*io2).tt_;
                        if !((*io1).tt_ & (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int == 0 || {
                            debug_assert!(
                                (*io1).tt_ & (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int != 0
                            );
                            (*io1).tt_ & 0x3f as ::core::ffi::c_int
                                == (*(*io1).value_.gc).gch.tt as ::core::ffi::c_int
                                && {
                                    debug_assert!(
                                        (*io1).tt_ & (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int
                                            != 0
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
                    1 => {
                        let mut rb: *mut TValue = k.offset(
                            (i >> 0 as ::core::ffi::c_int + 6 as ::core::ffi::c_int + 8 as ::core::ffi::c_int
                                & !(!(0 as ::core::ffi::c_int as Instruction)
                                    << 9 as ::core::ffi::c_int + 9 as ::core::ffi::c_int)
                                    << 0 as ::core::ffi::c_int)
                                as ::core::ffi::c_int as isize,
                        );
                        let mut io2_0: *const TValue = rb;
                        let mut io1_0: *mut TValue = ra as *mut TValue;
                        (*io1_0).value_ = (*io2_0).value_;
                        (*io1_0).tt_ = (*io2_0).tt_;
                        if !((*io1_0).tt_ & (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int == 0 || {
                            debug_assert!(
                                (*io1_0).tt_ & (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int != 0
                            );
                            (*io1_0).tt_ & 0x3f as ::core::ffi::c_int
                                == (*(*io1_0).value_.gc).gch.tt as ::core::ffi::c_int
                                && {
                                    debug_assert!(
                                        (*io1_0).tt_ & (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int
                                            != 0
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
                    }
                    2 => {
                        let mut rb_0: *mut TValue = ::core::ptr::null_mut::<TValue>();
                        debug_assert!(
                            (*(*ci).u.l.savedpc >> 0 as ::core::ffi::c_int
                                & !(!(0 as ::core::ffi::c_int as Instruction) << 6 as ::core::ffi::c_int)
                                    << 0 as ::core::ffi::c_int) as OpCode
                                as ::core::ffi::c_uint
                                == OP_EXTRAARG as ::core::ffi::c_int as ::core::ffi::c_uint
                        );
                        let c2rust_fresh5 = (*ci).u.l.savedpc;
                        (*ci).u.l.savedpc = (*ci).u.l.savedpc.offset(1);
                        rb_0 = k.offset(
                            (*c2rust_fresh5 >> 0 as ::core::ffi::c_int + 6 as ::core::ffi::c_int
                                & !(!(0 as ::core::ffi::c_int as Instruction)
                                    << 9 as ::core::ffi::c_int
                                        + 9 as ::core::ffi::c_int
                                        + 8 as ::core::ffi::c_int)
                                    << 0 as ::core::ffi::c_int)
                                as ::core::ffi::c_int as isize,
                        );
                        let mut io2_1: *const TValue = rb_0;
                        let mut io1_1: *mut TValue = ra as *mut TValue;
                        (*io1_1).value_ = (*io2_1).value_;
                        (*io1_1).tt_ = (*io2_1).tt_;
                        if !((*io1_1).tt_ & (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int == 0 || {
                            debug_assert!(
                                (*io1_1).tt_ & (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int != 0
                            );
                            (*io1_1).tt_ & 0x3f as ::core::ffi::c_int
                                == (*(*io1_1).value_.gc).gch.tt as ::core::ffi::c_int
                                && {
                                    debug_assert!(
                                        (*io1_1).tt_ & (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int
                                            != 0
                                    );
                                    ((*(*io1_1).value_.gc).gch.marked as ::core::ffi::c_int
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
                    3 => {
                        let mut io: *mut TValue = ra as *mut TValue;
                        (*io).value_.b = (i
                            >> 0 as ::core::ffi::c_int
                                + 6 as ::core::ffi::c_int
                                + 8 as ::core::ffi::c_int
                                + 9 as ::core::ffi::c_int
                            & !(!(0 as ::core::ffi::c_int as Instruction) << 9 as ::core::ffi::c_int)
                                << 0 as ::core::ffi::c_int)
                            as ::core::ffi::c_int;
                        (*io).tt_ = 1 as ::core::ffi::c_int;
                        if (i >> 0 as ::core::ffi::c_int + 6 as ::core::ffi::c_int + 8 as ::core::ffi::c_int
                            & !(!(0 as ::core::ffi::c_int as Instruction) << 9 as ::core::ffi::c_int)
                                << 0 as ::core::ffi::c_int) as ::core::ffi::c_int
                            != 0
                        {
                            (*ci).u.l.savedpc = (*ci).u.l.savedpc.offset(1);
                        }
                    }
                    4 => {
                        let mut b: ::core::ffi::c_int = (i
                            >> 0 as ::core::ffi::c_int
                                + 6 as ::core::ffi::c_int
                                + 8 as ::core::ffi::c_int
                                + 9 as ::core::ffi::c_int
                            & !(!(0 as ::core::ffi::c_int as Instruction) << 9 as ::core::ffi::c_int)
                                << 0 as ::core::ffi::c_int)
                            as ::core::ffi::c_int;
                        loop {
                            let c2rust_fresh6 = ra;
                            ra = ra.offset(1);
                            (*c2rust_fresh6).tt_ = 0 as ::core::ffi::c_int;
                            let c2rust_fresh7 = b;
                            b = b - 1;
                            if !(c2rust_fresh7 != 0) {
                                break;
                            }
                        }
                    }
                    5 => {
                        let mut b_0: ::core::ffi::c_int = (i
                            >> 0 as ::core::ffi::c_int
                                + 6 as ::core::ffi::c_int
                                + 8 as ::core::ffi::c_int
                                + 9 as ::core::ffi::c_int
                            & !(!(0 as ::core::ffi::c_int as Instruction) << 9 as ::core::ffi::c_int)
                                << 0 as ::core::ffi::c_int)
                            as ::core::ffi::c_int;
                        let mut io2_2: *const TValue =
                            (**(&raw mut (*cl).upvals as *mut *mut UpVal).offset(b_0 as isize)).v;
                        let mut io1_2: *mut TValue = ra as *mut TValue;
                        (*io1_2).value_ = (*io2_2).value_;
                        (*io1_2).tt_ = (*io2_2).tt_;
                        if !((*io1_2).tt_ & (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int == 0 || {
                            debug_assert!(
                                (*io1_2).tt_ & (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int != 0
                            );
                            (*io1_2).tt_ & 0x3f as ::core::ffi::c_int
                                == (*(*io1_2).value_.gc).gch.tt as ::core::ffi::c_int
                                && {
                                    debug_assert!(
                                        (*io1_2).tt_ & (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int
                                            != 0
                                    );
                                    ((*(*io1_2).value_.gc).gch.marked as ::core::ffi::c_int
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
                    6 => {
                        let mut b_1: ::core::ffi::c_int = (i
                            >> 0 as ::core::ffi::c_int
                                + 6 as ::core::ffi::c_int
                                + 8 as ::core::ffi::c_int
                                + 9 as ::core::ffi::c_int
                            & !(!(0 as ::core::ffi::c_int as Instruction) << 9 as ::core::ffi::c_int)
                                << 0 as ::core::ffi::c_int)
                            as ::core::ffi::c_int;
                        debug_assert!(
                            (luaP_opmodes[(i >> 0 as ::core::ffi::c_int
                                & !(!(0 as ::core::ffi::c_int as Instruction) << 6 as ::core::ffi::c_int)
                                    << 0 as ::core::ffi::c_int)
                                as OpCode as usize] as ::core::ffi::c_int
                                >> 2 as ::core::ffi::c_int
                                & 3 as ::core::ffi::c_int) as OpArgMask
                                as ::core::ffi::c_uint
                                == OpArgK as ::core::ffi::c_int as ::core::ffi::c_uint
                        );
                        luaV_gettable(
                            L,
                            (**(&raw mut (*cl).upvals as *mut *mut UpVal).offset(b_1 as isize)).v,
                            if (i
                                >> 0 as ::core::ffi::c_int
                                    + 6 as ::core::ffi::c_int
                                    + 8 as ::core::ffi::c_int
                                & !(!(0 as ::core::ffi::c_int as Instruction) << 9 as ::core::ffi::c_int)
                                    << 0 as ::core::ffi::c_int)
                                as ::core::ffi::c_int
                                & (1 as ::core::ffi::c_int)
                                    << 9 as ::core::ffi::c_int - 1 as ::core::ffi::c_int
                                != 0
                            {
                                k.offset(
                                    ((i >> 0 as ::core::ffi::c_int
                                        + 6 as ::core::ffi::c_int
                                        + 8 as ::core::ffi::c_int
                                        & !(!(0 as ::core::ffi::c_int as Instruction)
                                            << 9 as ::core::ffi::c_int)
                                            << 0 as ::core::ffi::c_int)
                                        as ::core::ffi::c_int
                                        & !((1 as ::core::ffi::c_int)
                                            << 9 as ::core::ffi::c_int - 1 as ::core::ffi::c_int))
                                        as isize,
                                )
                            } else {
                                base.offset(
                                    (i >> 0 as ::core::ffi::c_int
                                        + 6 as ::core::ffi::c_int
                                        + 8 as ::core::ffi::c_int
                                        & !(!(0 as ::core::ffi::c_int as Instruction)
                                            << 9 as ::core::ffi::c_int)
                                            << 0 as ::core::ffi::c_int)
                                        as ::core::ffi::c_int as isize,
                                )
                            },
                            ra,
                        );
                        base = (*ci).u.l.base;
                    }
                    7 => {
                        debug_assert!(
                            (luaP_opmodes[(i >> 0 as ::core::ffi::c_int
                                & !(!(0 as ::core::ffi::c_int as Instruction) << 6 as ::core::ffi::c_int)
                                    << 0 as ::core::ffi::c_int)
                                as OpCode as usize] as ::core::ffi::c_int
                                >> 4 as ::core::ffi::c_int
                                & 3 as ::core::ffi::c_int) as OpArgMask
                                as ::core::ffi::c_uint
                                == OpArgR as ::core::ffi::c_int as ::core::ffi::c_uint
                        );
                        debug_assert!(
                            (luaP_opmodes[(i >> 0 as ::core::ffi::c_int
                                & !(!(0 as ::core::ffi::c_int as Instruction) << 6 as ::core::ffi::c_int)
                                    << 0 as ::core::ffi::c_int)
                                as OpCode as usize] as ::core::ffi::c_int
                                >> 2 as ::core::ffi::c_int
                                & 3 as ::core::ffi::c_int) as OpArgMask
                                as ::core::ffi::c_uint
                                == OpArgK as ::core::ffi::c_int as ::core::ffi::c_uint
                        );
                        luaV_gettable(
                            L,
                            base.offset(
                                (i >> 0 as ::core::ffi::c_int
                                    + 6 as ::core::ffi::c_int
                                    + 8 as ::core::ffi::c_int
                                    + 9 as ::core::ffi::c_int
                                    & !(!(0 as ::core::ffi::c_int as Instruction) << 9 as ::core::ffi::c_int)
                                        << 0 as ::core::ffi::c_int)
                                    as ::core::ffi::c_int as isize,
                            ) as *const TValue,
                            if (i
                                >> 0 as ::core::ffi::c_int
                                    + 6 as ::core::ffi::c_int
                                    + 8 as ::core::ffi::c_int
                                & !(!(0 as ::core::ffi::c_int as Instruction) << 9 as ::core::ffi::c_int)
                                    << 0 as ::core::ffi::c_int)
                                as ::core::ffi::c_int
                                & (1 as ::core::ffi::c_int)
                                    << 9 as ::core::ffi::c_int - 1 as ::core::ffi::c_int
                                != 0
                            {
                                k.offset(
                                    ((i >> 0 as ::core::ffi::c_int
                                        + 6 as ::core::ffi::c_int
                                        + 8 as ::core::ffi::c_int
                                        & !(!(0 as ::core::ffi::c_int as Instruction)
                                            << 9 as ::core::ffi::c_int)
                                            << 0 as ::core::ffi::c_int)
                                        as ::core::ffi::c_int
                                        & !((1 as ::core::ffi::c_int)
                                            << 9 as ::core::ffi::c_int - 1 as ::core::ffi::c_int))
                                        as isize,
                                )
                            } else {
                                base.offset(
                                    (i >> 0 as ::core::ffi::c_int
                                        + 6 as ::core::ffi::c_int
                                        + 8 as ::core::ffi::c_int
                                        & !(!(0 as ::core::ffi::c_int as Instruction)
                                            << 9 as ::core::ffi::c_int)
                                            << 0 as ::core::ffi::c_int)
                                        as ::core::ffi::c_int as isize,
                                )
                            },
                            ra,
                        );
                        base = (*ci).u.l.base;
                    }
                    8 => {
                        let mut a: ::core::ffi::c_int = (i
                            >> 0 as ::core::ffi::c_int + 6 as ::core::ffi::c_int
                            & !(!(0 as ::core::ffi::c_int as Instruction) << 8 as ::core::ffi::c_int)
                                << 0 as ::core::ffi::c_int)
                            as ::core::ffi::c_int;
                        debug_assert!(
                            (luaP_opmodes[(i >> 0 as ::core::ffi::c_int
                                & !(!(0 as ::core::ffi::c_int as Instruction) << 6 as ::core::ffi::c_int)
                                    << 0 as ::core::ffi::c_int)
                                as OpCode as usize] as ::core::ffi::c_int
                                >> 4 as ::core::ffi::c_int
                                & 3 as ::core::ffi::c_int) as OpArgMask
                                as ::core::ffi::c_uint
                                == OpArgK as ::core::ffi::c_int as ::core::ffi::c_uint
                        );
                        debug_assert!(
                            (luaP_opmodes[(i >> 0 as ::core::ffi::c_int
                                & !(!(0 as ::core::ffi::c_int as Instruction) << 6 as ::core::ffi::c_int)
                                    << 0 as ::core::ffi::c_int)
                                as OpCode as usize] as ::core::ffi::c_int
                                >> 2 as ::core::ffi::c_int
                                & 3 as ::core::ffi::c_int) as OpArgMask
                                as ::core::ffi::c_uint
                                == OpArgK as ::core::ffi::c_int as ::core::ffi::c_uint
                        );
                        luaV_settable(
                            L,
                            (**(&raw mut (*cl).upvals as *mut *mut UpVal).offset(a as isize)).v,
                            if (i
                                >> 0 as ::core::ffi::c_int
                                    + 6 as ::core::ffi::c_int
                                    + 8 as ::core::ffi::c_int
                                    + 9 as ::core::ffi::c_int
                                & !(!(0 as ::core::ffi::c_int as Instruction) << 9 as ::core::ffi::c_int)
                                    << 0 as ::core::ffi::c_int)
                                as ::core::ffi::c_int
                                & (1 as ::core::ffi::c_int)
                                    << 9 as ::core::ffi::c_int - 1 as ::core::ffi::c_int
                                != 0
                            {
                                k.offset(
                                    ((i >> 0 as ::core::ffi::c_int
                                        + 6 as ::core::ffi::c_int
                                        + 8 as ::core::ffi::c_int
                                        + 9 as ::core::ffi::c_int
                                        & !(!(0 as ::core::ffi::c_int as Instruction)
                                            << 9 as ::core::ffi::c_int)
                                            << 0 as ::core::ffi::c_int)
                                        as ::core::ffi::c_int
                                        & !((1 as ::core::ffi::c_int)
                                            << 9 as ::core::ffi::c_int - 1 as ::core::ffi::c_int))
                                        as isize,
                                )
                            } else {
                                base.offset(
                                    (i >> 0 as ::core::ffi::c_int
                                        + 6 as ::core::ffi::c_int
                                        + 8 as ::core::ffi::c_int
                                        + 9 as ::core::ffi::c_int
                                        & !(!(0 as ::core::ffi::c_int as Instruction)
                                            << 9 as ::core::ffi::c_int)
                                            << 0 as ::core::ffi::c_int)
                                        as ::core::ffi::c_int as isize,
                                )
                            },
                            if (i
                                >> 0 as ::core::ffi::c_int
                                    + 6 as ::core::ffi::c_int
                                    + 8 as ::core::ffi::c_int
                                & !(!(0 as ::core::ffi::c_int as Instruction) << 9 as ::core::ffi::c_int)
                                    << 0 as ::core::ffi::c_int)
                                as ::core::ffi::c_int
                                & (1 as ::core::ffi::c_int)
                                    << 9 as ::core::ffi::c_int - 1 as ::core::ffi::c_int
                                != 0
                            {
                                k.offset(
                                    ((i >> 0 as ::core::ffi::c_int
                                        + 6 as ::core::ffi::c_int
                                        + 8 as ::core::ffi::c_int
                                        & !(!(0 as ::core::ffi::c_int as Instruction)
                                            << 9 as ::core::ffi::c_int)
                                            << 0 as ::core::ffi::c_int)
                                        as ::core::ffi::c_int
                                        & !((1 as ::core::ffi::c_int)
                                            << 9 as ::core::ffi::c_int - 1 as ::core::ffi::c_int))
                                        as isize,
                                )
                            } else {
                                base.offset(
                                    (i >> 0 as ::core::ffi::c_int
                                        + 6 as ::core::ffi::c_int
                                        + 8 as ::core::ffi::c_int
                                        & !(!(0 as ::core::ffi::c_int as Instruction)
                                            << 9 as ::core::ffi::c_int)
                                            << 0 as ::core::ffi::c_int)
                                        as ::core::ffi::c_int as isize,
                                )
                            },
                        );
                        base = (*ci).u.l.base;
                    }
                    9 => {
                        let mut uv: *mut UpVal = *(&raw mut (*cl).upvals as *mut *mut UpVal).offset(
                            (i >> 0 as ::core::ffi::c_int
                                + 6 as ::core::ffi::c_int
                                + 8 as ::core::ffi::c_int
                                + 9 as ::core::ffi::c_int
                                & !(!(0 as ::core::ffi::c_int as Instruction) << 9 as ::core::ffi::c_int)
                                    << 0 as ::core::ffi::c_int)
                                as ::core::ffi::c_int as isize,
                        );
                        let mut io2_3: *const TValue = ra as *const TValue;
                        let mut io1_3: *mut TValue = (*uv).v;
                        (*io1_3).value_ = (*io2_3).value_;
                        (*io1_3).tt_ = (*io2_3).tt_;
                        if !((*io1_3).tt_ & (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int == 0 || {
                            debug_assert!(
                                (*io1_3).tt_ & (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int != 0
                            );
                            (*io1_3).tt_ & 0x3f as ::core::ffi::c_int
                                == (*(*io1_3).value_.gc).gch.tt as ::core::ffi::c_int
                                && {
                                    debug_assert!(
                                        (*io1_3).tt_ & (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int
                                            != 0
                                    );
                                    ((*(*io1_3).value_.gc).gch.marked as ::core::ffi::c_int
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
                        if (*ra).tt_ & (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int != 0
                            && {
                                debug_assert!(
                                    (*ra).tt_ & (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int != 0
                                );
                                (*(*ra).value_.gc).gch.marked as ::core::ffi::c_int
                                    & ((1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int
                                        | (1 as ::core::ffi::c_int) << 1 as ::core::ffi::c_int)
                                    != 0
                            }
                            && (*(uv as *mut GCObject)).gch.marked as ::core::ffi::c_int
                                & (1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int
                                != 0
                        {
                            debug_assert!(
                                (*ra).tt_ & (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int != 0
                            );
                            luaC_barrier_(L, uv as *mut GCObject, (*ra).value_.gc);
                        }
                    }
                    10 => {
                        debug_assert!(
                            (luaP_opmodes[(i >> 0 as ::core::ffi::c_int
                                & !(!(0 as ::core::ffi::c_int as Instruction) << 6 as ::core::ffi::c_int)
                                    << 0 as ::core::ffi::c_int)
                                as OpCode as usize] as ::core::ffi::c_int
                                >> 4 as ::core::ffi::c_int
                                & 3 as ::core::ffi::c_int) as OpArgMask
                                as ::core::ffi::c_uint
                                == OpArgK as ::core::ffi::c_int as ::core::ffi::c_uint
                        );
                        debug_assert!(
                            (luaP_opmodes[(i >> 0 as ::core::ffi::c_int
                                & !(!(0 as ::core::ffi::c_int as Instruction) << 6 as ::core::ffi::c_int)
                                    << 0 as ::core::ffi::c_int)
                                as OpCode as usize] as ::core::ffi::c_int
                                >> 2 as ::core::ffi::c_int
                                & 3 as ::core::ffi::c_int) as OpArgMask
                                as ::core::ffi::c_uint
                                == OpArgK as ::core::ffi::c_int as ::core::ffi::c_uint
                        );
                        luaV_settable(
                            L,
                            ra as *const TValue,
                            if (i
                                >> 0 as ::core::ffi::c_int
                                    + 6 as ::core::ffi::c_int
                                    + 8 as ::core::ffi::c_int
                                    + 9 as ::core::ffi::c_int
                                & !(!(0 as ::core::ffi::c_int as Instruction) << 9 as ::core::ffi::c_int)
                                    << 0 as ::core::ffi::c_int)
                                as ::core::ffi::c_int
                                & (1 as ::core::ffi::c_int)
                                    << 9 as ::core::ffi::c_int - 1 as ::core::ffi::c_int
                                != 0
                            {
                                k.offset(
                                    ((i >> 0 as ::core::ffi::c_int
                                        + 6 as ::core::ffi::c_int
                                        + 8 as ::core::ffi::c_int
                                        + 9 as ::core::ffi::c_int
                                        & !(!(0 as ::core::ffi::c_int as Instruction)
                                            << 9 as ::core::ffi::c_int)
                                            << 0 as ::core::ffi::c_int)
                                        as ::core::ffi::c_int
                                        & !((1 as ::core::ffi::c_int)
                                            << 9 as ::core::ffi::c_int - 1 as ::core::ffi::c_int))
                                        as isize,
                                )
                            } else {
                                base.offset(
                                    (i >> 0 as ::core::ffi::c_int
                                        + 6 as ::core::ffi::c_int
                                        + 8 as ::core::ffi::c_int
                                        + 9 as ::core::ffi::c_int
                                        & !(!(0 as ::core::ffi::c_int as Instruction)
                                            << 9 as ::core::ffi::c_int)
                                            << 0 as ::core::ffi::c_int)
                                        as ::core::ffi::c_int as isize,
                                )
                            },
                            if (i
                                >> 0 as ::core::ffi::c_int
                                    + 6 as ::core::ffi::c_int
                                    + 8 as ::core::ffi::c_int
                                & !(!(0 as ::core::ffi::c_int as Instruction) << 9 as ::core::ffi::c_int)
                                    << 0 as ::core::ffi::c_int)
                                as ::core::ffi::c_int
                                & (1 as ::core::ffi::c_int)
                                    << 9 as ::core::ffi::c_int - 1 as ::core::ffi::c_int
                                != 0
                            {
                                k.offset(
                                    ((i >> 0 as ::core::ffi::c_int
                                        + 6 as ::core::ffi::c_int
                                        + 8 as ::core::ffi::c_int
                                        & !(!(0 as ::core::ffi::c_int as Instruction)
                                            << 9 as ::core::ffi::c_int)
                                            << 0 as ::core::ffi::c_int)
                                        as ::core::ffi::c_int
                                        & !((1 as ::core::ffi::c_int)
                                            << 9 as ::core::ffi::c_int - 1 as ::core::ffi::c_int))
                                        as isize,
                                )
                            } else {
                                base.offset(
                                    (i >> 0 as ::core::ffi::c_int
                                        + 6 as ::core::ffi::c_int
                                        + 8 as ::core::ffi::c_int
                                        & !(!(0 as ::core::ffi::c_int as Instruction)
                                            << 9 as ::core::ffi::c_int)
                                            << 0 as ::core::ffi::c_int)
                                        as ::core::ffi::c_int as isize,
                                )
                            },
                        );
                        base = (*ci).u.l.base;
                    }
                    11 => {
                        let mut b_2: ::core::ffi::c_int = (i
                            >> 0 as ::core::ffi::c_int
                                + 6 as ::core::ffi::c_int
                                + 8 as ::core::ffi::c_int
                                + 9 as ::core::ffi::c_int
                            & !(!(0 as ::core::ffi::c_int as Instruction) << 9 as ::core::ffi::c_int)
                                << 0 as ::core::ffi::c_int)
                            as ::core::ffi::c_int;
                        let mut c: ::core::ffi::c_int = (i
                            >> 0 as ::core::ffi::c_int + 6 as ::core::ffi::c_int + 8 as ::core::ffi::c_int
                            & !(!(0 as ::core::ffi::c_int as Instruction) << 9 as ::core::ffi::c_int)
                                << 0 as ::core::ffi::c_int)
                            as ::core::ffi::c_int;
                        let mut t: *mut Table = luaH_new(L);
                        let mut io_0: *mut TValue = ra as *mut TValue;
                        (*io_0).value_.gc = t as *mut GCObject;
                        (*io_0).tt_ =
                            5 as ::core::ffi::c_int | (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int;
                        if !((*io_0).tt_ & (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int == 0 || {
                            debug_assert!(
                                (*io_0).tt_ & (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int != 0
                            );
                            (*io_0).tt_ & 0x3f as ::core::ffi::c_int
                                == (*(*io_0).value_.gc).gch.tt as ::core::ffi::c_int
                                && {
                                    debug_assert!(
                                        (*io_0).tt_ & (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int
                                            != 0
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
                        if b_2 != 0 as ::core::ffi::c_int || c != 0 as ::core::ffi::c_int {
                            luaH_resize(L, t, luaO_fb2int(b_2), luaO_fb2int(c));
                        }
                        if (*(*L).l_G).GCdebt > 0 as l_mem {
                            (*L).top = ra.offset(1 as ::core::ffi::c_int as isize);
                            luaC_step(L);
                            (*L).top = (*ci).top;
                        }
                        base = (*ci).u.l.base;
                    }
                    12 => {
                        debug_assert!(
                            (luaP_opmodes[(i >> 0 as ::core::ffi::c_int
                                & !(!(0 as ::core::ffi::c_int as Instruction) << 6 as ::core::ffi::c_int)
                                    << 0 as ::core::ffi::c_int)
                                as OpCode as usize] as ::core::ffi::c_int
                                >> 4 as ::core::ffi::c_int
                                & 3 as ::core::ffi::c_int) as OpArgMask
                                as ::core::ffi::c_uint
                                == OpArgR as ::core::ffi::c_int as ::core::ffi::c_uint
                        );
                        let mut rb_1: StkId = base.offset(
                            (i >> 0 as ::core::ffi::c_int
                                + 6 as ::core::ffi::c_int
                                + 8 as ::core::ffi::c_int
                                + 9 as ::core::ffi::c_int
                                & !(!(0 as ::core::ffi::c_int as Instruction) << 9 as ::core::ffi::c_int)
                                    << 0 as ::core::ffi::c_int)
                                as ::core::ffi::c_int as isize,
                        );
                        let mut io2_4: *const TValue = rb_1 as *const TValue;
                        let mut io1_4: *mut TValue = ra.offset(1 as ::core::ffi::c_int as isize);
                        (*io1_4).value_ = (*io2_4).value_;
                        (*io1_4).tt_ = (*io2_4).tt_;
                        if !((*io1_4).tt_ & (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int == 0 || {
                            debug_assert!(
                                (*io1_4).tt_ & (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int != 0
                            );
                            (*io1_4).tt_ & 0x3f as ::core::ffi::c_int
                                == (*(*io1_4).value_.gc).gch.tt as ::core::ffi::c_int
                                && {
                                    debug_assert!(
                                        (*io1_4).tt_ & (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int
                                            != 0
                                    );
                                    ((*(*io1_4).value_.gc).gch.marked as ::core::ffi::c_int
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
                            (luaP_opmodes[(i >> 0 as ::core::ffi::c_int
                                & !(!(0 as ::core::ffi::c_int as Instruction) << 6 as ::core::ffi::c_int)
                                    << 0 as ::core::ffi::c_int)
                                as OpCode as usize] as ::core::ffi::c_int
                                >> 2 as ::core::ffi::c_int
                                & 3 as ::core::ffi::c_int) as OpArgMask
                                as ::core::ffi::c_uint
                                == OpArgK as ::core::ffi::c_int as ::core::ffi::c_uint
                        );
                        luaV_gettable(
                            L,
                            rb_1 as *const TValue,
                            if (i
                                >> 0 as ::core::ffi::c_int
                                    + 6 as ::core::ffi::c_int
                                    + 8 as ::core::ffi::c_int
                                & !(!(0 as ::core::ffi::c_int as Instruction) << 9 as ::core::ffi::c_int)
                                    << 0 as ::core::ffi::c_int)
                                as ::core::ffi::c_int
                                & (1 as ::core::ffi::c_int)
                                    << 9 as ::core::ffi::c_int - 1 as ::core::ffi::c_int
                                != 0
                            {
                                k.offset(
                                    ((i >> 0 as ::core::ffi::c_int
                                        + 6 as ::core::ffi::c_int
                                        + 8 as ::core::ffi::c_int
                                        & !(!(0 as ::core::ffi::c_int as Instruction)
                                            << 9 as ::core::ffi::c_int)
                                            << 0 as ::core::ffi::c_int)
                                        as ::core::ffi::c_int
                                        & !((1 as ::core::ffi::c_int)
                                            << 9 as ::core::ffi::c_int - 1 as ::core::ffi::c_int))
                                        as isize,
                                )
                            } else {
                                base.offset(
                                    (i >> 0 as ::core::ffi::c_int
                                        + 6 as ::core::ffi::c_int
                                        + 8 as ::core::ffi::c_int
                                        & !(!(0 as ::core::ffi::c_int as Instruction)
                                            << 9 as ::core::ffi::c_int)
                                            << 0 as ::core::ffi::c_int)
                                        as ::core::ffi::c_int as isize,
                                )
                            },
                            ra,
                        );
                        base = (*ci).u.l.base;
                    }
                    13 => {
                        debug_assert!(
                            (luaP_opmodes[(i >> 0 as ::core::ffi::c_int
                                & !(!(0 as ::core::ffi::c_int as Instruction) << 6 as ::core::ffi::c_int)
                                    << 0 as ::core::ffi::c_int)
                                as OpCode as usize] as ::core::ffi::c_int
                                >> 4 as ::core::ffi::c_int
                                & 3 as ::core::ffi::c_int) as OpArgMask
                                as ::core::ffi::c_uint
                                == OpArgK as ::core::ffi::c_int as ::core::ffi::c_uint
                        );
                        let mut rb_2: *mut TValue = if (i
                            >> 0 as ::core::ffi::c_int
                                + 6 as ::core::ffi::c_int
                                + 8 as ::core::ffi::c_int
                                + 9 as ::core::ffi::c_int
                            & !(!(0 as ::core::ffi::c_int as Instruction) << 9 as ::core::ffi::c_int)
                                << 0 as ::core::ffi::c_int)
                            as ::core::ffi::c_int
                            & (1 as ::core::ffi::c_int) << 9 as ::core::ffi::c_int - 1 as ::core::ffi::c_int
                            != 0
                        {
                            k.offset(
                                ((i >> 0 as ::core::ffi::c_int
                                    + 6 as ::core::ffi::c_int
                                    + 8 as ::core::ffi::c_int
                                    + 9 as ::core::ffi::c_int
                                    & !(!(0 as ::core::ffi::c_int as Instruction) << 9 as ::core::ffi::c_int)
                                        << 0 as ::core::ffi::c_int)
                                    as ::core::ffi::c_int
                                    & !((1 as ::core::ffi::c_int)
                                        << 9 as ::core::ffi::c_int - 1 as ::core::ffi::c_int))
                                    as isize,
                            )
                        } else {
                            base.offset(
                                (i >> 0 as ::core::ffi::c_int
                                    + 6 as ::core::ffi::c_int
                                    + 8 as ::core::ffi::c_int
                                    + 9 as ::core::ffi::c_int
                                    & !(!(0 as ::core::ffi::c_int as Instruction) << 9 as ::core::ffi::c_int)
                                        << 0 as ::core::ffi::c_int)
                                    as ::core::ffi::c_int as isize,
                            )
                        };
                        debug_assert!(
                            (luaP_opmodes[(i >> 0 as ::core::ffi::c_int
                                & !(!(0 as ::core::ffi::c_int as Instruction) << 6 as ::core::ffi::c_int)
                                    << 0 as ::core::ffi::c_int)
                                as OpCode as usize] as ::core::ffi::c_int
                                >> 2 as ::core::ffi::c_int
                                & 3 as ::core::ffi::c_int) as OpArgMask
                                as ::core::ffi::c_uint
                                == OpArgK as ::core::ffi::c_int as ::core::ffi::c_uint
                        );
                        let mut rc: *mut TValue = if (i
                            >> 0 as ::core::ffi::c_int + 6 as ::core::ffi::c_int + 8 as ::core::ffi::c_int
                            & !(!(0 as ::core::ffi::c_int as Instruction) << 9 as ::core::ffi::c_int)
                                << 0 as ::core::ffi::c_int)
                            as ::core::ffi::c_int
                            & (1 as ::core::ffi::c_int) << 9 as ::core::ffi::c_int - 1 as ::core::ffi::c_int
                            != 0
                        {
                            k.offset(
                                ((i >> 0 as ::core::ffi::c_int
                                    + 6 as ::core::ffi::c_int
                                    + 8 as ::core::ffi::c_int
                                    & !(!(0 as ::core::ffi::c_int as Instruction) << 9 as ::core::ffi::c_int)
                                        << 0 as ::core::ffi::c_int)
                                    as ::core::ffi::c_int
                                    & !((1 as ::core::ffi::c_int)
                                        << 9 as ::core::ffi::c_int - 1 as ::core::ffi::c_int))
                                    as isize,
                            )
                        } else {
                            base.offset(
                                (i >> 0 as ::core::ffi::c_int
                                    + 6 as ::core::ffi::c_int
                                    + 8 as ::core::ffi::c_int
                                    & !(!(0 as ::core::ffi::c_int as Instruction) << 9 as ::core::ffi::c_int)
                                        << 0 as ::core::ffi::c_int)
                                    as ::core::ffi::c_int as isize,
                            )
                        };
                        if (*rb_2).tt_ == 3 as ::core::ffi::c_int && (*rc).tt_ == 3 as ::core::ffi::c_int {
                            debug_assert!((*rb_2).tt_ == 3 as ::core::ffi::c_int);
                            let mut nb: lua_Number = (*rb_2).value_.n;
                            debug_assert!((*rc).tt_ == 3 as ::core::ffi::c_int);
                            let mut nc: lua_Number = (*rc).value_.n;
                            let mut io_1: *mut TValue = ra as *mut TValue;
                            (*io_1).value_.n = nb + nc;
                            (*io_1).tt_ = 3 as ::core::ffi::c_int;
                        } else {
                            luaV_arith(L, ra, rb_2, rc, TM_ADD);
                            base = (*ci).u.l.base;
                        }
                    }
                    14 => {
                        debug_assert!(
                            (luaP_opmodes[(i >> 0 as ::core::ffi::c_int
                                & !(!(0 as ::core::ffi::c_int as Instruction) << 6 as ::core::ffi::c_int)
                                    << 0 as ::core::ffi::c_int)
                                as OpCode as usize] as ::core::ffi::c_int
                                >> 4 as ::core::ffi::c_int
                                & 3 as ::core::ffi::c_int) as OpArgMask
                                as ::core::ffi::c_uint
                                == OpArgK as ::core::ffi::c_int as ::core::ffi::c_uint
                        );
                        let mut rb_3: *mut TValue = if (i
                            >> 0 as ::core::ffi::c_int
                                + 6 as ::core::ffi::c_int
                                + 8 as ::core::ffi::c_int
                                + 9 as ::core::ffi::c_int
                            & !(!(0 as ::core::ffi::c_int as Instruction) << 9 as ::core::ffi::c_int)
                                << 0 as ::core::ffi::c_int)
                            as ::core::ffi::c_int
                            & (1 as ::core::ffi::c_int) << 9 as ::core::ffi::c_int - 1 as ::core::ffi::c_int
                            != 0
                        {
                            k.offset(
                                ((i >> 0 as ::core::ffi::c_int
                                    + 6 as ::core::ffi::c_int
                                    + 8 as ::core::ffi::c_int
                                    + 9 as ::core::ffi::c_int
                                    & !(!(0 as ::core::ffi::c_int as Instruction) << 9 as ::core::ffi::c_int)
                                        << 0 as ::core::ffi::c_int)
                                    as ::core::ffi::c_int
                                    & !((1 as ::core::ffi::c_int)
                                        << 9 as ::core::ffi::c_int - 1 as ::core::ffi::c_int))
                                    as isize,
                            )
                        } else {
                            base.offset(
                                (i >> 0 as ::core::ffi::c_int
                                    + 6 as ::core::ffi::c_int
                                    + 8 as ::core::ffi::c_int
                                    + 9 as ::core::ffi::c_int
                                    & !(!(0 as ::core::ffi::c_int as Instruction) << 9 as ::core::ffi::c_int)
                                        << 0 as ::core::ffi::c_int)
                                    as ::core::ffi::c_int as isize,
                            )
                        };
                        debug_assert!(
                            (luaP_opmodes[(i >> 0 as ::core::ffi::c_int
                                & !(!(0 as ::core::ffi::c_int as Instruction) << 6 as ::core::ffi::c_int)
                                    << 0 as ::core::ffi::c_int)
                                as OpCode as usize] as ::core::ffi::c_int
                                >> 2 as ::core::ffi::c_int
                                & 3 as ::core::ffi::c_int) as OpArgMask
                                as ::core::ffi::c_uint
                                == OpArgK as ::core::ffi::c_int as ::core::ffi::c_uint
                        );
                        let mut rc_0: *mut TValue = if (i
                            >> 0 as ::core::ffi::c_int + 6 as ::core::ffi::c_int + 8 as ::core::ffi::c_int
                            & !(!(0 as ::core::ffi::c_int as Instruction) << 9 as ::core::ffi::c_int)
                                << 0 as ::core::ffi::c_int)
                            as ::core::ffi::c_int
                            & (1 as ::core::ffi::c_int) << 9 as ::core::ffi::c_int - 1 as ::core::ffi::c_int
                            != 0
                        {
                            k.offset(
                                ((i >> 0 as ::core::ffi::c_int
                                    + 6 as ::core::ffi::c_int
                                    + 8 as ::core::ffi::c_int
                                    & !(!(0 as ::core::ffi::c_int as Instruction) << 9 as ::core::ffi::c_int)
                                        << 0 as ::core::ffi::c_int)
                                    as ::core::ffi::c_int
                                    & !((1 as ::core::ffi::c_int)
                                        << 9 as ::core::ffi::c_int - 1 as ::core::ffi::c_int))
                                    as isize,
                            )
                        } else {
                            base.offset(
                                (i >> 0 as ::core::ffi::c_int
                                    + 6 as ::core::ffi::c_int
                                    + 8 as ::core::ffi::c_int
                                    & !(!(0 as ::core::ffi::c_int as Instruction) << 9 as ::core::ffi::c_int)
                                        << 0 as ::core::ffi::c_int)
                                    as ::core::ffi::c_int as isize,
                            )
                        };
                        if (*rb_3).tt_ == 3 as ::core::ffi::c_int && (*rc_0).tt_ == 3 as ::core::ffi::c_int {
                            debug_assert!((*rb_3).tt_ == 3 as ::core::ffi::c_int);
                            let mut nb_0: lua_Number = (*rb_3).value_.n;
                            debug_assert!((*rc_0).tt_ == 3 as ::core::ffi::c_int);
                            let mut nc_0: lua_Number = (*rc_0).value_.n;
                            let mut io_2: *mut TValue = ra as *mut TValue;
                            (*io_2).value_.n = nb_0 - nc_0;
                            (*io_2).tt_ = 3 as ::core::ffi::c_int;
                        } else {
                            luaV_arith(L, ra, rb_3, rc_0, TM_SUB);
                            base = (*ci).u.l.base;
                        }
                    }
                    15 => {
                        debug_assert!(
                            (luaP_opmodes[(i >> 0 as ::core::ffi::c_int
                                & !(!(0 as ::core::ffi::c_int as Instruction) << 6 as ::core::ffi::c_int)
                                    << 0 as ::core::ffi::c_int)
                                as OpCode as usize] as ::core::ffi::c_int
                                >> 4 as ::core::ffi::c_int
                                & 3 as ::core::ffi::c_int) as OpArgMask
                                as ::core::ffi::c_uint
                                == OpArgK as ::core::ffi::c_int as ::core::ffi::c_uint
                        );
                        let mut rb_4: *mut TValue = if (i
                            >> 0 as ::core::ffi::c_int
                                + 6 as ::core::ffi::c_int
                                + 8 as ::core::ffi::c_int
                                + 9 as ::core::ffi::c_int
                            & !(!(0 as ::core::ffi::c_int as Instruction) << 9 as ::core::ffi::c_int)
                                << 0 as ::core::ffi::c_int)
                            as ::core::ffi::c_int
                            & (1 as ::core::ffi::c_int) << 9 as ::core::ffi::c_int - 1 as ::core::ffi::c_int
                            != 0
                        {
                            k.offset(
                                ((i >> 0 as ::core::ffi::c_int
                                    + 6 as ::core::ffi::c_int
                                    + 8 as ::core::ffi::c_int
                                    + 9 as ::core::ffi::c_int
                                    & !(!(0 as ::core::ffi::c_int as Instruction) << 9 as ::core::ffi::c_int)
                                        << 0 as ::core::ffi::c_int)
                                    as ::core::ffi::c_int
                                    & !((1 as ::core::ffi::c_int)
                                        << 9 as ::core::ffi::c_int - 1 as ::core::ffi::c_int))
                                    as isize,
                            )
                        } else {
                            base.offset(
                                (i >> 0 as ::core::ffi::c_int
                                    + 6 as ::core::ffi::c_int
                                    + 8 as ::core::ffi::c_int
                                    + 9 as ::core::ffi::c_int
                                    & !(!(0 as ::core::ffi::c_int as Instruction) << 9 as ::core::ffi::c_int)
                                        << 0 as ::core::ffi::c_int)
                                    as ::core::ffi::c_int as isize,
                            )
                        };
                        debug_assert!(
                            (luaP_opmodes[(i >> 0 as ::core::ffi::c_int
                                & !(!(0 as ::core::ffi::c_int as Instruction) << 6 as ::core::ffi::c_int)
                                    << 0 as ::core::ffi::c_int)
                                as OpCode as usize] as ::core::ffi::c_int
                                >> 2 as ::core::ffi::c_int
                                & 3 as ::core::ffi::c_int) as OpArgMask
                                as ::core::ffi::c_uint
                                == OpArgK as ::core::ffi::c_int as ::core::ffi::c_uint
                        );
                        let mut rc_1: *mut TValue = if (i
                            >> 0 as ::core::ffi::c_int + 6 as ::core::ffi::c_int + 8 as ::core::ffi::c_int
                            & !(!(0 as ::core::ffi::c_int as Instruction) << 9 as ::core::ffi::c_int)
                                << 0 as ::core::ffi::c_int)
                            as ::core::ffi::c_int
                            & (1 as ::core::ffi::c_int) << 9 as ::core::ffi::c_int - 1 as ::core::ffi::c_int
                            != 0
                        {
                            k.offset(
                                ((i >> 0 as ::core::ffi::c_int
                                    + 6 as ::core::ffi::c_int
                                    + 8 as ::core::ffi::c_int
                                    & !(!(0 as ::core::ffi::c_int as Instruction) << 9 as ::core::ffi::c_int)
                                        << 0 as ::core::ffi::c_int)
                                    as ::core::ffi::c_int
                                    & !((1 as ::core::ffi::c_int)
                                        << 9 as ::core::ffi::c_int - 1 as ::core::ffi::c_int))
                                    as isize,
                            )
                        } else {
                            base.offset(
                                (i >> 0 as ::core::ffi::c_int
                                    + 6 as ::core::ffi::c_int
                                    + 8 as ::core::ffi::c_int
                                    & !(!(0 as ::core::ffi::c_int as Instruction) << 9 as ::core::ffi::c_int)
                                        << 0 as ::core::ffi::c_int)
                                    as ::core::ffi::c_int as isize,
                            )
                        };
                        if (*rb_4).tt_ == 3 as ::core::ffi::c_int && (*rc_1).tt_ == 3 as ::core::ffi::c_int {
                            debug_assert!((*rb_4).tt_ == 3 as ::core::ffi::c_int);
                            let mut nb_1: lua_Number = (*rb_4).value_.n;
                            debug_assert!((*rc_1).tt_ == 3 as ::core::ffi::c_int);
                            let mut nc_1: lua_Number = (*rc_1).value_.n;
                            let mut io_3: *mut TValue = ra as *mut TValue;
                            (*io_3).value_.n = nb_1 * nc_1;
                            (*io_3).tt_ = 3 as ::core::ffi::c_int;
                        } else {
                            luaV_arith(L, ra, rb_4, rc_1, TM_MUL);
                            base = (*ci).u.l.base;
                        }
                    }
                    16 => {
                        debug_assert!(
                            (luaP_opmodes[(i >> 0 as ::core::ffi::c_int
                                & !(!(0 as ::core::ffi::c_int as Instruction) << 6 as ::core::ffi::c_int)
                                    << 0 as ::core::ffi::c_int)
                                as OpCode as usize] as ::core::ffi::c_int
                                >> 4 as ::core::ffi::c_int
                                & 3 as ::core::ffi::c_int) as OpArgMask
                                as ::core::ffi::c_uint
                                == OpArgK as ::core::ffi::c_int as ::core::ffi::c_uint
                        );
                        let mut rb_5: *mut TValue = if (i
                            >> 0 as ::core::ffi::c_int
                                + 6 as ::core::ffi::c_int
                                + 8 as ::core::ffi::c_int
                                + 9 as ::core::ffi::c_int
                            & !(!(0 as ::core::ffi::c_int as Instruction) << 9 as ::core::ffi::c_int)
                                << 0 as ::core::ffi::c_int)
                            as ::core::ffi::c_int
                            & (1 as ::core::ffi::c_int) << 9 as ::core::ffi::c_int - 1 as ::core::ffi::c_int
                            != 0
                        {
                            k.offset(
                                ((i >> 0 as ::core::ffi::c_int
                                    + 6 as ::core::ffi::c_int
                                    + 8 as ::core::ffi::c_int
                                    + 9 as ::core::ffi::c_int
                                    & !(!(0 as ::core::ffi::c_int as Instruction) << 9 as ::core::ffi::c_int)
                                        << 0 as ::core::ffi::c_int)
                                    as ::core::ffi::c_int
                                    & !((1 as ::core::ffi::c_int)
                                        << 9 as ::core::ffi::c_int - 1 as ::core::ffi::c_int))
                                    as isize,
                            )
                        } else {
                            base.offset(
                                (i >> 0 as ::core::ffi::c_int
                                    + 6 as ::core::ffi::c_int
                                    + 8 as ::core::ffi::c_int
                                    + 9 as ::core::ffi::c_int
                                    & !(!(0 as ::core::ffi::c_int as Instruction) << 9 as ::core::ffi::c_int)
                                        << 0 as ::core::ffi::c_int)
                                    as ::core::ffi::c_int as isize,
                            )
                        };
                        debug_assert!(
                            (luaP_opmodes[(i >> 0 as ::core::ffi::c_int
                                & !(!(0 as ::core::ffi::c_int as Instruction) << 6 as ::core::ffi::c_int)
                                    << 0 as ::core::ffi::c_int)
                                as OpCode as usize] as ::core::ffi::c_int
                                >> 2 as ::core::ffi::c_int
                                & 3 as ::core::ffi::c_int) as OpArgMask
                                as ::core::ffi::c_uint
                                == OpArgK as ::core::ffi::c_int as ::core::ffi::c_uint
                        );
                        let mut rc_2: *mut TValue = if (i
                            >> 0 as ::core::ffi::c_int + 6 as ::core::ffi::c_int + 8 as ::core::ffi::c_int
                            & !(!(0 as ::core::ffi::c_int as Instruction) << 9 as ::core::ffi::c_int)
                                << 0 as ::core::ffi::c_int)
                            as ::core::ffi::c_int
                            & (1 as ::core::ffi::c_int) << 9 as ::core::ffi::c_int - 1 as ::core::ffi::c_int
                            != 0
                        {
                            k.offset(
                                ((i >> 0 as ::core::ffi::c_int
                                    + 6 as ::core::ffi::c_int
                                    + 8 as ::core::ffi::c_int
                                    & !(!(0 as ::core::ffi::c_int as Instruction) << 9 as ::core::ffi::c_int)
                                        << 0 as ::core::ffi::c_int)
                                    as ::core::ffi::c_int
                                    & !((1 as ::core::ffi::c_int)
                                        << 9 as ::core::ffi::c_int - 1 as ::core::ffi::c_int))
                                    as isize,
                            )
                        } else {
                            base.offset(
                                (i >> 0 as ::core::ffi::c_int
                                    + 6 as ::core::ffi::c_int
                                    + 8 as ::core::ffi::c_int
                                    & !(!(0 as ::core::ffi::c_int as Instruction) << 9 as ::core::ffi::c_int)
                                        << 0 as ::core::ffi::c_int)
                                    as ::core::ffi::c_int as isize,
                            )
                        };
                        if (*rb_5).tt_ == 3 as ::core::ffi::c_int && (*rc_2).tt_ == 3 as ::core::ffi::c_int {
                            debug_assert!((*rb_5).tt_ == 3 as ::core::ffi::c_int);
                            let mut nb_2: lua_Number = (*rb_5).value_.n;
                            debug_assert!((*rc_2).tt_ == 3 as ::core::ffi::c_int);
                            let mut nc_2: lua_Number = (*rc_2).value_.n;
                            let mut io_4: *mut TValue = ra as *mut TValue;
                            (*io_4).value_.n = nb_2 / nc_2;
                            (*io_4).tt_ = 3 as ::core::ffi::c_int;
                        } else {
                            luaV_arith(L, ra, rb_5, rc_2, TM_DIV);
                            base = (*ci).u.l.base;
                        }
                    }
                    17 => {
                        debug_assert!(
                            (luaP_opmodes[(i >> 0 as ::core::ffi::c_int
                                & !(!(0 as ::core::ffi::c_int as Instruction) << 6 as ::core::ffi::c_int)
                                    << 0 as ::core::ffi::c_int)
                                as OpCode as usize] as ::core::ffi::c_int
                                >> 4 as ::core::ffi::c_int
                                & 3 as ::core::ffi::c_int) as OpArgMask
                                as ::core::ffi::c_uint
                                == OpArgK as ::core::ffi::c_int as ::core::ffi::c_uint
                        );
                        let mut rb_6: *mut TValue = if (i
                            >> 0 as ::core::ffi::c_int
                                + 6 as ::core::ffi::c_int
                                + 8 as ::core::ffi::c_int
                                + 9 as ::core::ffi::c_int
                            & !(!(0 as ::core::ffi::c_int as Instruction) << 9 as ::core::ffi::c_int)
                                << 0 as ::core::ffi::c_int)
                            as ::core::ffi::c_int
                            & (1 as ::core::ffi::c_int) << 9 as ::core::ffi::c_int - 1 as ::core::ffi::c_int
                            != 0
                        {
                            k.offset(
                                ((i >> 0 as ::core::ffi::c_int
                                    + 6 as ::core::ffi::c_int
                                    + 8 as ::core::ffi::c_int
                                    + 9 as ::core::ffi::c_int
                                    & !(!(0 as ::core::ffi::c_int as Instruction) << 9 as ::core::ffi::c_int)
                                        << 0 as ::core::ffi::c_int)
                                    as ::core::ffi::c_int
                                    & !((1 as ::core::ffi::c_int)
                                        << 9 as ::core::ffi::c_int - 1 as ::core::ffi::c_int))
                                    as isize,
                            )
                        } else {
                            base.offset(
                                (i >> 0 as ::core::ffi::c_int
                                    + 6 as ::core::ffi::c_int
                                    + 8 as ::core::ffi::c_int
                                    + 9 as ::core::ffi::c_int
                                    & !(!(0 as ::core::ffi::c_int as Instruction) << 9 as ::core::ffi::c_int)
                                        << 0 as ::core::ffi::c_int)
                                    as ::core::ffi::c_int as isize,
                            )
                        };
                        debug_assert!(
                            (luaP_opmodes[(i >> 0 as ::core::ffi::c_int
                                & !(!(0 as ::core::ffi::c_int as Instruction) << 6 as ::core::ffi::c_int)
                                    << 0 as ::core::ffi::c_int)
                                as OpCode as usize] as ::core::ffi::c_int
                                >> 2 as ::core::ffi::c_int
                                & 3 as ::core::ffi::c_int) as OpArgMask
                                as ::core::ffi::c_uint
                                == OpArgK as ::core::ffi::c_int as ::core::ffi::c_uint
                        );
                        let mut rc_3: *mut TValue = if (i
                            >> 0 as ::core::ffi::c_int + 6 as ::core::ffi::c_int + 8 as ::core::ffi::c_int
                            & !(!(0 as ::core::ffi::c_int as Instruction) << 9 as ::core::ffi::c_int)
                                << 0 as ::core::ffi::c_int)
                            as ::core::ffi::c_int
                            & (1 as ::core::ffi::c_int) << 9 as ::core::ffi::c_int - 1 as ::core::ffi::c_int
                            != 0
                        {
                            k.offset(
                                ((i >> 0 as ::core::ffi::c_int
                                    + 6 as ::core::ffi::c_int
                                    + 8 as ::core::ffi::c_int
                                    & !(!(0 as ::core::ffi::c_int as Instruction) << 9 as ::core::ffi::c_int)
                                        << 0 as ::core::ffi::c_int)
                                    as ::core::ffi::c_int
                                    & !((1 as ::core::ffi::c_int)
                                        << 9 as ::core::ffi::c_int - 1 as ::core::ffi::c_int))
                                    as isize,
                            )
                        } else {
                            base.offset(
                                (i >> 0 as ::core::ffi::c_int
                                    + 6 as ::core::ffi::c_int
                                    + 8 as ::core::ffi::c_int
                                    & !(!(0 as ::core::ffi::c_int as Instruction) << 9 as ::core::ffi::c_int)
                                        << 0 as ::core::ffi::c_int)
                                    as ::core::ffi::c_int as isize,
                            )
                        };
                        if (*rb_6).tt_ == 3 as ::core::ffi::c_int && (*rc_3).tt_ == 3 as ::core::ffi::c_int {
                            debug_assert!((*rb_6).tt_ == 3 as ::core::ffi::c_int);
                            let mut nb_3: lua_Number = (*rb_6).value_.n;
                            debug_assert!((*rc_3).tt_ == 3 as ::core::ffi::c_int);
                            let mut nc_3: lua_Number = (*rc_3).value_.n;
                            let mut io_5: *mut TValue = ra as *mut TValue;
                            (*io_5).value_.n = nb_3
                                - floor(nb_3 as ::core::ffi::c_double / nc_3 as ::core::ffi::c_double)
                                    as lua_Number
                                    * nc_3;
                            (*io_5).tt_ = 3 as ::core::ffi::c_int;
                        } else {
                            luaV_arith(L, ra, rb_6, rc_3, TM_MOD);
                            base = (*ci).u.l.base;
                        }
                    }
                    18 => {
                        debug_assert!(
                            (luaP_opmodes[(i >> 0 as ::core::ffi::c_int
                                & !(!(0 as ::core::ffi::c_int as Instruction) << 6 as ::core::ffi::c_int)
                                    << 0 as ::core::ffi::c_int)
                                as OpCode as usize] as ::core::ffi::c_int
                                >> 4 as ::core::ffi::c_int
                                & 3 as ::core::ffi::c_int) as OpArgMask
                                as ::core::ffi::c_uint
                                == OpArgK as ::core::ffi::c_int as ::core::ffi::c_uint
                        );
                        let mut rb_7: *mut TValue = if (i
                            >> 0 as ::core::ffi::c_int
                                + 6 as ::core::ffi::c_int
                                + 8 as ::core::ffi::c_int
                                + 9 as ::core::ffi::c_int
                            & !(!(0 as ::core::ffi::c_int as Instruction) << 9 as ::core::ffi::c_int)
                                << 0 as ::core::ffi::c_int)
                            as ::core::ffi::c_int
                            & (1 as ::core::ffi::c_int) << 9 as ::core::ffi::c_int - 1 as ::core::ffi::c_int
                            != 0
                        {
                            k.offset(
                                ((i >> 0 as ::core::ffi::c_int
                                    + 6 as ::core::ffi::c_int
                                    + 8 as ::core::ffi::c_int
                                    + 9 as ::core::ffi::c_int
                                    & !(!(0 as ::core::ffi::c_int as Instruction) << 9 as ::core::ffi::c_int)
                                        << 0 as ::core::ffi::c_int)
                                    as ::core::ffi::c_int
                                    & !((1 as ::core::ffi::c_int)
                                        << 9 as ::core::ffi::c_int - 1 as ::core::ffi::c_int))
                                    as isize,
                            )
                        } else {
                            base.offset(
                                (i >> 0 as ::core::ffi::c_int
                                    + 6 as ::core::ffi::c_int
                                    + 8 as ::core::ffi::c_int
                                    + 9 as ::core::ffi::c_int
                                    & !(!(0 as ::core::ffi::c_int as Instruction) << 9 as ::core::ffi::c_int)
                                        << 0 as ::core::ffi::c_int)
                                    as ::core::ffi::c_int as isize,
                            )
                        };
                        debug_assert!(
                            (luaP_opmodes[(i >> 0 as ::core::ffi::c_int
                                & !(!(0 as ::core::ffi::c_int as Instruction) << 6 as ::core::ffi::c_int)
                                    << 0 as ::core::ffi::c_int)
                                as OpCode as usize] as ::core::ffi::c_int
                                >> 2 as ::core::ffi::c_int
                                & 3 as ::core::ffi::c_int) as OpArgMask
                                as ::core::ffi::c_uint
                                == OpArgK as ::core::ffi::c_int as ::core::ffi::c_uint
                        );
                        let mut rc_4: *mut TValue = if (i
                            >> 0 as ::core::ffi::c_int + 6 as ::core::ffi::c_int + 8 as ::core::ffi::c_int
                            & !(!(0 as ::core::ffi::c_int as Instruction) << 9 as ::core::ffi::c_int)
                                << 0 as ::core::ffi::c_int)
                            as ::core::ffi::c_int
                            & (1 as ::core::ffi::c_int) << 9 as ::core::ffi::c_int - 1 as ::core::ffi::c_int
                            != 0
                        {
                            k.offset(
                                ((i >> 0 as ::core::ffi::c_int
                                    + 6 as ::core::ffi::c_int
                                    + 8 as ::core::ffi::c_int
                                    & !(!(0 as ::core::ffi::c_int as Instruction) << 9 as ::core::ffi::c_int)
                                        << 0 as ::core::ffi::c_int)
                                    as ::core::ffi::c_int
                                    & !((1 as ::core::ffi::c_int)
                                        << 9 as ::core::ffi::c_int - 1 as ::core::ffi::c_int))
                                    as isize,
                            )
                        } else {
                            base.offset(
                                (i >> 0 as ::core::ffi::c_int
                                    + 6 as ::core::ffi::c_int
                                    + 8 as ::core::ffi::c_int
                                    & !(!(0 as ::core::ffi::c_int as Instruction) << 9 as ::core::ffi::c_int)
                                        << 0 as ::core::ffi::c_int)
                                    as ::core::ffi::c_int as isize,
                            )
                        };
                        if (*rb_7).tt_ == 3 as ::core::ffi::c_int && (*rc_4).tt_ == 3 as ::core::ffi::c_int {
                            debug_assert!((*rb_7).tt_ == 3 as ::core::ffi::c_int);
                            let mut nb_4: lua_Number = (*rb_7).value_.n;
                            debug_assert!((*rc_4).tt_ == 3 as ::core::ffi::c_int);
                            let mut nc_4: lua_Number = (*rc_4).value_.n;
                            let mut io_6: *mut TValue = ra as *mut TValue;
                            (*io_6).value_.n =
                                custom_pow(nb_4 as ::core::ffi::c_double, nc_4 as ::core::ffi::c_double)
                                    as lua_Number;
                            (*io_6).tt_ = 3 as ::core::ffi::c_int;
                        } else {
                            luaV_arith(L, ra, rb_7, rc_4, TM_POW);
                            base = (*ci).u.l.base;
                        }
                    }
                    19 => {
                        debug_assert!(
                            (luaP_opmodes[(i >> 0 as ::core::ffi::c_int
                                & !(!(0 as ::core::ffi::c_int as Instruction) << 6 as ::core::ffi::c_int)
                                    << 0 as ::core::ffi::c_int)
                                as OpCode as usize] as ::core::ffi::c_int
                                >> 4 as ::core::ffi::c_int
                                & 3 as ::core::ffi::c_int) as OpArgMask
                                as ::core::ffi::c_uint
                                == OpArgR as ::core::ffi::c_int as ::core::ffi::c_uint
                        );
                        let mut rb_8: *mut TValue = base.offset(
                            (i >> 0 as ::core::ffi::c_int
                                + 6 as ::core::ffi::c_int
                                + 8 as ::core::ffi::c_int
                                + 9 as ::core::ffi::c_int
                                & !(!(0 as ::core::ffi::c_int as Instruction) << 9 as ::core::ffi::c_int)
                                    << 0 as ::core::ffi::c_int)
                                as ::core::ffi::c_int as isize,
                        );
                        if (*rb_8).tt_ == 3 as ::core::ffi::c_int {
                            debug_assert!((*rb_8).tt_ == 3 as ::core::ffi::c_int);
                            let mut nb_5: lua_Number = (*rb_8).value_.n;
                            let mut io_7: *mut TValue = ra as *mut TValue;
                            (*io_7).value_.n = -nb_5;
                            (*io_7).tt_ = 3 as ::core::ffi::c_int;
                        } else {
                            luaV_arith(L, ra, rb_8, rb_8, TM_UNM);
                            base = (*ci).u.l.base;
                        }
                    }
                    20 => {
                        debug_assert!(
                            (luaP_opmodes[(i >> 0 as ::core::ffi::c_int
                                & !(!(0 as ::core::ffi::c_int as Instruction) << 6 as ::core::ffi::c_int)
                                    << 0 as ::core::ffi::c_int)
                                as OpCode as usize] as ::core::ffi::c_int
                                >> 4 as ::core::ffi::c_int
                                & 3 as ::core::ffi::c_int) as OpArgMask
                                as ::core::ffi::c_uint
                                == OpArgR as ::core::ffi::c_int as ::core::ffi::c_uint
                        );
                        let mut rb_9: *mut TValue = base.offset(
                            (i >> 0 as ::core::ffi::c_int
                                + 6 as ::core::ffi::c_int
                                + 8 as ::core::ffi::c_int
                                + 9 as ::core::ffi::c_int
                                & !(!(0 as ::core::ffi::c_int as Instruction) << 9 as ::core::ffi::c_int)
                                    << 0 as ::core::ffi::c_int)
                                as ::core::ffi::c_int as isize,
                        );
                        let mut res: ::core::ffi::c_int = ((*rb_9).tt_ == 0 as ::core::ffi::c_int
                            || (*rb_9).tt_ == 1 as ::core::ffi::c_int && {
                                debug_assert!((*rb_9).tt_ == 1 as ::core::ffi::c_int);
                                (*rb_9).value_.b == 0 as ::core::ffi::c_int
                            })
                            as ::core::ffi::c_int;
                        let mut io_8: *mut TValue = ra as *mut TValue;
                        (*io_8).value_.b = res;
                        (*io_8).tt_ = 1 as ::core::ffi::c_int;
                    }
                    21 => {
                        debug_assert!(
                            (luaP_opmodes[(i >> 0 as ::core::ffi::c_int
                                & !(!(0 as ::core::ffi::c_int as Instruction) << 6 as ::core::ffi::c_int)
                                    << 0 as ::core::ffi::c_int)
                                as OpCode as usize] as ::core::ffi::c_int
                                >> 4 as ::core::ffi::c_int
                                & 3 as ::core::ffi::c_int) as OpArgMask
                                as ::core::ffi::c_uint
                                == OpArgR as ::core::ffi::c_int as ::core::ffi::c_uint
                        );
                        luaV_objlen(
                            L,
                            ra,
                            base.offset(
                                (i >> 0 as ::core::ffi::c_int
                                    + 6 as ::core::ffi::c_int
                                    + 8 as ::core::ffi::c_int
                                    + 9 as ::core::ffi::c_int
                                    & !(!(0 as ::core::ffi::c_int as Instruction) << 9 as ::core::ffi::c_int)
                                        << 0 as ::core::ffi::c_int)
                                    as ::core::ffi::c_int as isize,
                            ) as *const TValue,
                        );
                        base = (*ci).u.l.base;
                    }
                    22 => {
                        let mut b_3: ::core::ffi::c_int = (i
                            >> 0 as ::core::ffi::c_int
                                + 6 as ::core::ffi::c_int
                                + 8 as ::core::ffi::c_int
                                + 9 as ::core::ffi::c_int
                            & !(!(0 as ::core::ffi::c_int as Instruction) << 9 as ::core::ffi::c_int)
                                << 0 as ::core::ffi::c_int)
                            as ::core::ffi::c_int;
                        let mut c_0: ::core::ffi::c_int = (i
                            >> 0 as ::core::ffi::c_int + 6 as ::core::ffi::c_int + 8 as ::core::ffi::c_int
                            & !(!(0 as ::core::ffi::c_int as Instruction) << 9 as ::core::ffi::c_int)
                                << 0 as ::core::ffi::c_int)
                            as ::core::ffi::c_int;
                        let mut rb_10: StkId = ::core::ptr::null_mut::<TValue>();
                        (*L).top = base.offset(c_0 as isize).offset(1 as ::core::ffi::c_int as isize);
                        luaV_concat(L, c_0 - b_3 + 1 as ::core::ffi::c_int);
                        base = (*ci).u.l.base;
                        ra = base.offset(
                            (i >> 0 as ::core::ffi::c_int + 6 as ::core::ffi::c_int
                                & !(!(0 as ::core::ffi::c_int as Instruction) << 8 as ::core::ffi::c_int)
                                    << 0 as ::core::ffi::c_int)
                                as ::core::ffi::c_int as isize,
                        );
                        rb_10 = base.offset(b_3 as isize);
                        let mut io2_5: *const TValue = rb_10 as *const TValue;
                        let mut io1_5: *mut TValue = ra as *mut TValue;
                        (*io1_5).value_ = (*io2_5).value_;
                        (*io1_5).tt_ = (*io2_5).tt_;
                        if !((*io1_5).tt_ & (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int == 0 || {
                            debug_assert!(
                                (*io1_5).tt_ & (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int != 0
                            );
                            (*io1_5).tt_ & 0x3f as ::core::ffi::c_int
                                == (*(*io1_5).value_.gc).gch.tt as ::core::ffi::c_int
                                && {
                                    debug_assert!(
                                        (*io1_5).tt_ & (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int
                                            != 0
                                    );
                                    ((*(*io1_5).value_.gc).gch.marked as ::core::ffi::c_int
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
                        if (*(*L).l_G).GCdebt > 0 as l_mem {
                            (*L).top = if ra >= rb_10 {
                                ra.offset(1 as ::core::ffi::c_int as isize)
                            } else {
                                rb_10
                            };
                            luaC_step(L);
                            (*L).top = (*ci).top;
                        }
                        base = (*ci).u.l.base;
                        (*L).top = (*ci).top;
                    }
                    23 => {
                        let mut a_0: ::core::ffi::c_int = (i
                            >> 0 as ::core::ffi::c_int + 6 as ::core::ffi::c_int
                            & !(!(0 as ::core::ffi::c_int as Instruction) << 8 as ::core::ffi::c_int)
                                << 0 as ::core::ffi::c_int)
                            as ::core::ffi::c_int;
                        if a_0 > 0 as ::core::ffi::c_int {
                            luaF_close(
                                L,
                                (*ci)
                                    .u
                                    .l
                                    .base
                                    .offset(a_0 as isize)
                                    .offset(-(1 as ::core::ffi::c_int as isize)),
                            );
                        }
                        (*ci).u.l.savedpc = (*ci).u.l.savedpc.offset(
                            ((i >> 0 as ::core::ffi::c_int
                                + 6 as ::core::ffi::c_int
                                + 8 as ::core::ffi::c_int
                                & !(!(0 as ::core::ffi::c_int as Instruction)
                                    << 9 as ::core::ffi::c_int + 9 as ::core::ffi::c_int)
                                    << 0 as ::core::ffi::c_int)
                                as ::core::ffi::c_int
                                - (((1 as ::core::ffi::c_int)
                                    << 9 as ::core::ffi::c_int + 9 as ::core::ffi::c_int)
                                    - 1 as ::core::ffi::c_int
                                    >> 1 as ::core::ffi::c_int)
                                + 0 as ::core::ffi::c_int) as isize,
                        );
                    }
                    24 => {
                        debug_assert!(
                            (luaP_opmodes[(i >> 0 as ::core::ffi::c_int
                                & !(!(0 as ::core::ffi::c_int as Instruction) << 6 as ::core::ffi::c_int)
                                    << 0 as ::core::ffi::c_int)
                                as OpCode as usize] as ::core::ffi::c_int
                                >> 4 as ::core::ffi::c_int
                                & 3 as ::core::ffi::c_int) as OpArgMask
                                as ::core::ffi::c_uint
                                == OpArgK as ::core::ffi::c_int as ::core::ffi::c_uint
                        );
                        let mut rb_11: *mut TValue = if (i
                            >> 0 as ::core::ffi::c_int
                                + 6 as ::core::ffi::c_int
                                + 8 as ::core::ffi::c_int
                                + 9 as ::core::ffi::c_int
                            & !(!(0 as ::core::ffi::c_int as Instruction) << 9 as ::core::ffi::c_int)
                                << 0 as ::core::ffi::c_int)
                            as ::core::ffi::c_int
                            & (1 as ::core::ffi::c_int) << 9 as ::core::ffi::c_int - 1 as ::core::ffi::c_int
                            != 0
                        {
                            k.offset(
                                ((i >> 0 as ::core::ffi::c_int
                                    + 6 as ::core::ffi::c_int
                                    + 8 as ::core::ffi::c_int
                                    + 9 as ::core::ffi::c_int
                                    & !(!(0 as ::core::ffi::c_int as Instruction) << 9 as ::core::ffi::c_int)
                                        << 0 as ::core::ffi::c_int)
                                    as ::core::ffi::c_int
                                    & !((1 as ::core::ffi::c_int)
                                        << 9 as ::core::ffi::c_int - 1 as ::core::ffi::c_int))
                                    as isize,
                            )
                        } else {
                            base.offset(
                                (i >> 0 as ::core::ffi::c_int
                                    + 6 as ::core::ffi::c_int
                                    + 8 as ::core::ffi::c_int
                                    + 9 as ::core::ffi::c_int
                                    & !(!(0 as ::core::ffi::c_int as Instruction) << 9 as ::core::ffi::c_int)
                                        << 0 as ::core::ffi::c_int)
                                    as ::core::ffi::c_int as isize,
                            )
                        };
                        debug_assert!(
                            (luaP_opmodes[(i >> 0 as ::core::ffi::c_int
                                & !(!(0 as ::core::ffi::c_int as Instruction) << 6 as ::core::ffi::c_int)
                                    << 0 as ::core::ffi::c_int)
                                as OpCode as usize] as ::core::ffi::c_int
                                >> 2 as ::core::ffi::c_int
                                & 3 as ::core::ffi::c_int) as OpArgMask
                                as ::core::ffi::c_uint
                                == OpArgK as ::core::ffi::c_int as ::core::ffi::c_uint
                        );
                        let mut rc_5: *mut TValue = if (i
                            >> 0 as ::core::ffi::c_int + 6 as ::core::ffi::c_int + 8 as ::core::ffi::c_int
                            & !(!(0 as ::core::ffi::c_int as Instruction) << 9 as ::core::ffi::c_int)
                                << 0 as ::core::ffi::c_int)
                            as ::core::ffi::c_int
                            & (1 as ::core::ffi::c_int) << 9 as ::core::ffi::c_int - 1 as ::core::ffi::c_int
                            != 0
                        {
                            k.offset(
                                ((i >> 0 as ::core::ffi::c_int
                                    + 6 as ::core::ffi::c_int
                                    + 8 as ::core::ffi::c_int
                                    & !(!(0 as ::core::ffi::c_int as Instruction) << 9 as ::core::ffi::c_int)
                                        << 0 as ::core::ffi::c_int)
                                    as ::core::ffi::c_int
                                    & !((1 as ::core::ffi::c_int)
                                        << 9 as ::core::ffi::c_int - 1 as ::core::ffi::c_int))
                                    as isize,
                            )
                        } else {
                            base.offset(
                                (i >> 0 as ::core::ffi::c_int
                                    + 6 as ::core::ffi::c_int
                                    + 8 as ::core::ffi::c_int
                                    & !(!(0 as ::core::ffi::c_int as Instruction) << 9 as ::core::ffi::c_int)
                                        << 0 as ::core::ffi::c_int)
                                    as ::core::ffi::c_int as isize,
                            )
                        };
                        if ((*rb_11).tt_ == (*rc_5).tt_ && luaV_equalobj_(L, rb_11, rc_5) != 0)
                            as ::core::ffi::c_int
                            != (i >> 0 as ::core::ffi::c_int + 6 as ::core::ffi::c_int
                                & !(!(0 as ::core::ffi::c_int as Instruction) << 8 as ::core::ffi::c_int)
                                    << 0 as ::core::ffi::c_int)
                                as ::core::ffi::c_int
                        {
                            (*ci).u.l.savedpc = (*ci).u.l.savedpc.offset(1);
                        } else {
                            i = *(*ci).u.l.savedpc;
                            let mut a_1: ::core::ffi::c_int = (i
                                >> 0 as ::core::ffi::c_int + 6 as ::core::ffi::c_int
                                & !(!(0 as ::core::ffi::c_int as Instruction) << 8 as ::core::ffi::c_int)
                                    << 0 as ::core::ffi::c_int)
                                as ::core::ffi::c_int;
                            if a_1 > 0 as ::core::ffi::c_int {
                                luaF_close(
                                    L,
                                    (*ci)
                                        .u
                                        .l
                                        .base
                                        .offset(a_1 as isize)
                                        .offset(-(1 as ::core::ffi::c_int as isize)),
                                );
                            }
                            (*ci).u.l.savedpc = (*ci).u.l.savedpc.offset(
                                ((i >> 0 as ::core::ffi::c_int
                                    + 6 as ::core::ffi::c_int
                                    + 8 as ::core::ffi::c_int
                                    & !(!(0 as ::core::ffi::c_int as Instruction)
                                        << 9 as ::core::ffi::c_int + 9 as ::core::ffi::c_int)
                                        << 0 as ::core::ffi::c_int)
                                    as ::core::ffi::c_int
                                    - (((1 as ::core::ffi::c_int)
                                        << 9 as ::core::ffi::c_int + 9 as ::core::ffi::c_int)
                                        - 1 as ::core::ffi::c_int
                                        >> 1 as ::core::ffi::c_int)
                                    + 1 as ::core::ffi::c_int) as isize,
                            );
                        }
                        base = (*ci).u.l.base;
                    }
                    25 => {
                        debug_assert!(
                            (luaP_opmodes[(i >> 0 as ::core::ffi::c_int
                                & !(!(0 as ::core::ffi::c_int as Instruction) << 6 as ::core::ffi::c_int)
                                    << 0 as ::core::ffi::c_int)
                                as OpCode as usize] as ::core::ffi::c_int
                                >> 4 as ::core::ffi::c_int
                                & 3 as ::core::ffi::c_int) as OpArgMask
                                as ::core::ffi::c_uint
                                == OpArgK as ::core::ffi::c_int as ::core::ffi::c_uint
                        );
                        debug_assert!(
                            (luaP_opmodes[(i >> 0 as ::core::ffi::c_int
                                & !(!(0 as ::core::ffi::c_int as Instruction) << 6 as ::core::ffi::c_int)
                                    << 0 as ::core::ffi::c_int)
                                as OpCode as usize] as ::core::ffi::c_int
                                >> 2 as ::core::ffi::c_int
                                & 3 as ::core::ffi::c_int) as OpArgMask
                                as ::core::ffi::c_uint
                                == OpArgK as ::core::ffi::c_int as ::core::ffi::c_uint
                        );
                        if luaV_lessthan(
                            L,
                            if (i
                                >> 0 as ::core::ffi::c_int
                                    + 6 as ::core::ffi::c_int
                                    + 8 as ::core::ffi::c_int
                                    + 9 as ::core::ffi::c_int
                                & !(!(0 as ::core::ffi::c_int as Instruction) << 9 as ::core::ffi::c_int)
                                    << 0 as ::core::ffi::c_int)
                                as ::core::ffi::c_int
                                & (1 as ::core::ffi::c_int)
                                    << 9 as ::core::ffi::c_int - 1 as ::core::ffi::c_int
                                != 0
                            {
                                k.offset(
                                    ((i >> 0 as ::core::ffi::c_int
                                        + 6 as ::core::ffi::c_int
                                        + 8 as ::core::ffi::c_int
                                        + 9 as ::core::ffi::c_int
                                        & !(!(0 as ::core::ffi::c_int as Instruction)
                                            << 9 as ::core::ffi::c_int)
                                            << 0 as ::core::ffi::c_int)
                                        as ::core::ffi::c_int
                                        & !((1 as ::core::ffi::c_int)
                                            << 9 as ::core::ffi::c_int - 1 as ::core::ffi::c_int))
                                        as isize,
                                )
                            } else {
                                base.offset(
                                    (i >> 0 as ::core::ffi::c_int
                                        + 6 as ::core::ffi::c_int
                                        + 8 as ::core::ffi::c_int
                                        + 9 as ::core::ffi::c_int
                                        & !(!(0 as ::core::ffi::c_int as Instruction)
                                            << 9 as ::core::ffi::c_int)
                                            << 0 as ::core::ffi::c_int)
                                        as ::core::ffi::c_int as isize,
                                )
                            },
                            if (i
                                >> 0 as ::core::ffi::c_int
                                    + 6 as ::core::ffi::c_int
                                    + 8 as ::core::ffi::c_int
                                & !(!(0 as ::core::ffi::c_int as Instruction) << 9 as ::core::ffi::c_int)
                                    << 0 as ::core::ffi::c_int)
                                as ::core::ffi::c_int
                                & (1 as ::core::ffi::c_int)
                                    << 9 as ::core::ffi::c_int - 1 as ::core::ffi::c_int
                                != 0
                            {
                                k.offset(
                                    ((i >> 0 as ::core::ffi::c_int
                                        + 6 as ::core::ffi::c_int
                                        + 8 as ::core::ffi::c_int
                                        & !(!(0 as ::core::ffi::c_int as Instruction)
                                            << 9 as ::core::ffi::c_int)
                                            << 0 as ::core::ffi::c_int)
                                        as ::core::ffi::c_int
                                        & !((1 as ::core::ffi::c_int)
                                            << 9 as ::core::ffi::c_int - 1 as ::core::ffi::c_int))
                                        as isize,
                                )
                            } else {
                                base.offset(
                                    (i >> 0 as ::core::ffi::c_int
                                        + 6 as ::core::ffi::c_int
                                        + 8 as ::core::ffi::c_int
                                        & !(!(0 as ::core::ffi::c_int as Instruction)
                                            << 9 as ::core::ffi::c_int)
                                            << 0 as ::core::ffi::c_int)
                                        as ::core::ffi::c_int as isize,
                                )
                            },
                        ) != (i >> 0 as ::core::ffi::c_int + 6 as ::core::ffi::c_int
                            & !(!(0 as ::core::ffi::c_int as Instruction) << 8 as ::core::ffi::c_int)
                                << 0 as ::core::ffi::c_int)
                            as ::core::ffi::c_int
                        {
                            (*ci).u.l.savedpc = (*ci).u.l.savedpc.offset(1);
                        } else {
                            i = *(*ci).u.l.savedpc;
                            let mut a_2: ::core::ffi::c_int = (i
                                >> 0 as ::core::ffi::c_int + 6 as ::core::ffi::c_int
                                & !(!(0 as ::core::ffi::c_int as Instruction) << 8 as ::core::ffi::c_int)
                                    << 0 as ::core::ffi::c_int)
                                as ::core::ffi::c_int;
                            if a_2 > 0 as ::core::ffi::c_int {
                                luaF_close(
                                    L,
                                    (*ci)
                                        .u
                                        .l
                                        .base
                                        .offset(a_2 as isize)
                                        .offset(-(1 as ::core::ffi::c_int as isize)),
                                );
                            }
                            (*ci).u.l.savedpc = (*ci).u.l.savedpc.offset(
                                ((i >> 0 as ::core::ffi::c_int
                                    + 6 as ::core::ffi::c_int
                                    + 8 as ::core::ffi::c_int
                                    & !(!(0 as ::core::ffi::c_int as Instruction)
                                        << 9 as ::core::ffi::c_int + 9 as ::core::ffi::c_int)
                                        << 0 as ::core::ffi::c_int)
                                    as ::core::ffi::c_int
                                    - (((1 as ::core::ffi::c_int)
                                        << 9 as ::core::ffi::c_int + 9 as ::core::ffi::c_int)
                                        - 1 as ::core::ffi::c_int
                                        >> 1 as ::core::ffi::c_int)
                                    + 1 as ::core::ffi::c_int) as isize,
                            );
                        }
                        base = (*ci).u.l.base;
                    }
                    26 => {
                        debug_assert!(
                            (luaP_opmodes[(i >> 0 as ::core::ffi::c_int
                                & !(!(0 as ::core::ffi::c_int as Instruction) << 6 as ::core::ffi::c_int)
                                    << 0 as ::core::ffi::c_int)
                                as OpCode as usize] as ::core::ffi::c_int
                                >> 4 as ::core::ffi::c_int
                                & 3 as ::core::ffi::c_int) as OpArgMask
                                as ::core::ffi::c_uint
                                == OpArgK as ::core::ffi::c_int as ::core::ffi::c_uint
                        );
                        debug_assert!(
                            (luaP_opmodes[(i >> 0 as ::core::ffi::c_int
                                & !(!(0 as ::core::ffi::c_int as Instruction) << 6 as ::core::ffi::c_int)
                                    << 0 as ::core::ffi::c_int)
                                as OpCode as usize] as ::core::ffi::c_int
                                >> 2 as ::core::ffi::c_int
                                & 3 as ::core::ffi::c_int) as OpArgMask
                                as ::core::ffi::c_uint
                                == OpArgK as ::core::ffi::c_int as ::core::ffi::c_uint
                        );
                        if luaV_lessequal(
                            L,
                            if (i
                                >> 0 as ::core::ffi::c_int
                                    + 6 as ::core::ffi::c_int
                                    + 8 as ::core::ffi::c_int
                                    + 9 as ::core::ffi::c_int
                                & !(!(0 as ::core::ffi::c_int as Instruction) << 9 as ::core::ffi::c_int)
                                    << 0 as ::core::ffi::c_int)
                                as ::core::ffi::c_int
                                & (1 as ::core::ffi::c_int)
                                    << 9 as ::core::ffi::c_int - 1 as ::core::ffi::c_int
                                != 0
                            {
                                k.offset(
                                    ((i >> 0 as ::core::ffi::c_int
                                        + 6 as ::core::ffi::c_int
                                        + 8 as ::core::ffi::c_int
                                        + 9 as ::core::ffi::c_int
                                        & !(!(0 as ::core::ffi::c_int as Instruction)
                                            << 9 as ::core::ffi::c_int)
                                            << 0 as ::core::ffi::c_int)
                                        as ::core::ffi::c_int
                                        & !((1 as ::core::ffi::c_int)
                                            << 9 as ::core::ffi::c_int - 1 as ::core::ffi::c_int))
                                        as isize,
                                )
                            } else {
                                base.offset(
                                    (i >> 0 as ::core::ffi::c_int
                                        + 6 as ::core::ffi::c_int
                                        + 8 as ::core::ffi::c_int
                                        + 9 as ::core::ffi::c_int
                                        & !(!(0 as ::core::ffi::c_int as Instruction)
                                            << 9 as ::core::ffi::c_int)
                                            << 0 as ::core::ffi::c_int)
                                        as ::core::ffi::c_int as isize,
                                )
                            },
                            if (i
                                >> 0 as ::core::ffi::c_int
                                    + 6 as ::core::ffi::c_int
                                    + 8 as ::core::ffi::c_int
                                & !(!(0 as ::core::ffi::c_int as Instruction) << 9 as ::core::ffi::c_int)
                                    << 0 as ::core::ffi::c_int)
                                as ::core::ffi::c_int
                                & (1 as ::core::ffi::c_int)
                                    << 9 as ::core::ffi::c_int - 1 as ::core::ffi::c_int
                                != 0
                            {
                                k.offset(
                                    ((i >> 0 as ::core::ffi::c_int
                                        + 6 as ::core::ffi::c_int
                                        + 8 as ::core::ffi::c_int
                                        & !(!(0 as ::core::ffi::c_int as Instruction)
                                            << 9 as ::core::ffi::c_int)
                                            << 0 as ::core::ffi::c_int)
                                        as ::core::ffi::c_int
                                        & !((1 as ::core::ffi::c_int)
                                            << 9 as ::core::ffi::c_int - 1 as ::core::ffi::c_int))
                                        as isize,
                                )
                            } else {
                                base.offset(
                                    (i >> 0 as ::core::ffi::c_int
                                        + 6 as ::core::ffi::c_int
                                        + 8 as ::core::ffi::c_int
                                        & !(!(0 as ::core::ffi::c_int as Instruction)
                                            << 9 as ::core::ffi::c_int)
                                            << 0 as ::core::ffi::c_int)
                                        as ::core::ffi::c_int as isize,
                                )
                            },
                        ) != (i >> 0 as ::core::ffi::c_int + 6 as ::core::ffi::c_int
                            & !(!(0 as ::core::ffi::c_int as Instruction) << 8 as ::core::ffi::c_int)
                                << 0 as ::core::ffi::c_int)
                            as ::core::ffi::c_int
                        {
                            (*ci).u.l.savedpc = (*ci).u.l.savedpc.offset(1);
                        } else {
                            i = *(*ci).u.l.savedpc;
                            let mut a_3: ::core::ffi::c_int = (i
                                >> 0 as ::core::ffi::c_int + 6 as ::core::ffi::c_int
                                & !(!(0 as ::core::ffi::c_int as Instruction) << 8 as ::core::ffi::c_int)
                                    << 0 as ::core::ffi::c_int)
                                as ::core::ffi::c_int;
                            if a_3 > 0 as ::core::ffi::c_int {
                                luaF_close(
                                    L,
                                    (*ci)
                                        .u
                                        .l
                                        .base
                                        .offset(a_3 as isize)
                                        .offset(-(1 as ::core::ffi::c_int as isize)),
                                );
                            }
                            (*ci).u.l.savedpc = (*ci).u.l.savedpc.offset(
                                ((i >> 0 as ::core::ffi::c_int
                                    + 6 as ::core::ffi::c_int
                                    + 8 as ::core::ffi::c_int
                                    & !(!(0 as ::core::ffi::c_int as Instruction)
                                        << 9 as ::core::ffi::c_int + 9 as ::core::ffi::c_int)
                                        << 0 as ::core::ffi::c_int)
                                    as ::core::ffi::c_int
                                    - (((1 as ::core::ffi::c_int)
                                        << 9 as ::core::ffi::c_int + 9 as ::core::ffi::c_int)
                                        - 1 as ::core::ffi::c_int
                                        >> 1 as ::core::ffi::c_int)
                                    + 1 as ::core::ffi::c_int) as isize,
                            );
                        }
                        base = (*ci).u.l.base;
                    }
                    27 => {
                        if if (i
                            >> 0 as ::core::ffi::c_int + 6 as ::core::ffi::c_int + 8 as ::core::ffi::c_int
                            & !(!(0 as ::core::ffi::c_int as Instruction) << 9 as ::core::ffi::c_int)
                                << 0 as ::core::ffi::c_int)
                            as ::core::ffi::c_int
                            != 0
                        {
                            ((*ra).tt_ == 0 as ::core::ffi::c_int
                                || (*ra).tt_ == 1 as ::core::ffi::c_int && {
                                    debug_assert!((*ra).tt_ == 1 as ::core::ffi::c_int);
                                    (*ra).value_.b == 0 as ::core::ffi::c_int
                                }) as ::core::ffi::c_int
                        } else {
                            !((*ra).tt_ == 0 as ::core::ffi::c_int
                                || (*ra).tt_ == 1 as ::core::ffi::c_int && {
                                    debug_assert!((*ra).tt_ == 1 as ::core::ffi::c_int);
                                    (*ra).value_.b == 0 as ::core::ffi::c_int
                                }) as ::core::ffi::c_int
                        } != 0
                        {
                            (*ci).u.l.savedpc = (*ci).u.l.savedpc.offset(1);
                        } else {
                            i = *(*ci).u.l.savedpc;
                            let mut a_4: ::core::ffi::c_int = (i
                                >> 0 as ::core::ffi::c_int + 6 as ::core::ffi::c_int
                                & !(!(0 as ::core::ffi::c_int as Instruction) << 8 as ::core::ffi::c_int)
                                    << 0 as ::core::ffi::c_int)
                                as ::core::ffi::c_int;
                            if a_4 > 0 as ::core::ffi::c_int {
                                luaF_close(
                                    L,
                                    (*ci)
                                        .u
                                        .l
                                        .base
                                        .offset(a_4 as isize)
                                        .offset(-(1 as ::core::ffi::c_int as isize)),
                                );
                            }
                            (*ci).u.l.savedpc = (*ci).u.l.savedpc.offset(
                                ((i >> 0 as ::core::ffi::c_int
                                    + 6 as ::core::ffi::c_int
                                    + 8 as ::core::ffi::c_int
                                    & !(!(0 as ::core::ffi::c_int as Instruction)
                                        << 9 as ::core::ffi::c_int + 9 as ::core::ffi::c_int)
                                        << 0 as ::core::ffi::c_int)
                                    as ::core::ffi::c_int
                                    - (((1 as ::core::ffi::c_int)
                                        << 9 as ::core::ffi::c_int + 9 as ::core::ffi::c_int)
                                        - 1 as ::core::ffi::c_int
                                        >> 1 as ::core::ffi::c_int)
                                    + 1 as ::core::ffi::c_int) as isize,
                            );
                        }
                    }
                    28 => {
                        debug_assert!(
                            (luaP_opmodes[(i >> 0 as ::core::ffi::c_int
                                & !(!(0 as ::core::ffi::c_int as Instruction) << 6 as ::core::ffi::c_int)
                                    << 0 as ::core::ffi::c_int)
                                as OpCode as usize] as ::core::ffi::c_int
                                >> 4 as ::core::ffi::c_int
                                & 3 as ::core::ffi::c_int) as OpArgMask
                                as ::core::ffi::c_uint
                                == OpArgR as ::core::ffi::c_int as ::core::ffi::c_uint
                        );
                        let mut rb_12: *mut TValue = base.offset(
                            (i >> 0 as ::core::ffi::c_int
                                + 6 as ::core::ffi::c_int
                                + 8 as ::core::ffi::c_int
                                + 9 as ::core::ffi::c_int
                                & !(!(0 as ::core::ffi::c_int as Instruction) << 9 as ::core::ffi::c_int)
                                    << 0 as ::core::ffi::c_int)
                                as ::core::ffi::c_int as isize,
                        );
                        if if (i
                            >> 0 as ::core::ffi::c_int + 6 as ::core::ffi::c_int + 8 as ::core::ffi::c_int
                            & !(!(0 as ::core::ffi::c_int as Instruction) << 9 as ::core::ffi::c_int)
                                << 0 as ::core::ffi::c_int)
                            as ::core::ffi::c_int
                            != 0
                        {
                            ((*rb_12).tt_ == 0 as ::core::ffi::c_int
                                || (*rb_12).tt_ == 1 as ::core::ffi::c_int && {
                                    debug_assert!((*rb_12).tt_ == 1 as ::core::ffi::c_int);
                                    (*rb_12).value_.b == 0 as ::core::ffi::c_int
                                }) as ::core::ffi::c_int
                        } else {
                            !((*rb_12).tt_ == 0 as ::core::ffi::c_int
                                || (*rb_12).tt_ == 1 as ::core::ffi::c_int && {
                                    debug_assert!((*rb_12).tt_ == 1 as ::core::ffi::c_int);
                                    (*rb_12).value_.b == 0 as ::core::ffi::c_int
                                }) as ::core::ffi::c_int
                        } != 0
                        {
                            (*ci).u.l.savedpc = (*ci).u.l.savedpc.offset(1);
                        } else {
                            let mut io2_6: *const TValue = rb_12;
                            let mut io1_6: *mut TValue = ra as *mut TValue;
                            (*io1_6).value_ = (*io2_6).value_;
                            (*io1_6).tt_ = (*io2_6).tt_;
                            if !((*io1_6).tt_ & (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int == 0
                                || {
                                    debug_assert!(
                                        (*io1_6).tt_ & (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int
                                            != 0
                                    );
                                    (*io1_6).tt_ & 0x3f as ::core::ffi::c_int
                                        == (*(*io1_6).value_.gc).gch.tt as ::core::ffi::c_int
                                        && {
                                            debug_assert!(
                                                (*io1_6).tt_
                                                    & (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int
                                                    != 0
                                            );
                                            ((*(*io1_6).value_.gc).gch.marked as ::core::ffi::c_int
                                                ^ ((1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int
                                                    | (1 as ::core::ffi::c_int) << 1 as ::core::ffi::c_int))
                                                & ((*(*L).l_G).currentwhite as ::core::ffi::c_int
                                                    ^ ((1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int
                                                        | (1 as ::core::ffi::c_int)
                                                            << 1 as ::core::ffi::c_int))
                                                != 0
                                        }
                                })
                            {
                                debug_assert!(0 as ::core::ffi::c_int != 0);
                            }
                            i = *(*ci).u.l.savedpc;
                            let mut a_5: ::core::ffi::c_int = (i
                                >> 0 as ::core::ffi::c_int + 6 as ::core::ffi::c_int
                                & !(!(0 as ::core::ffi::c_int as Instruction) << 8 as ::core::ffi::c_int)
                                    << 0 as ::core::ffi::c_int)
                                as ::core::ffi::c_int;
                            if a_5 > 0 as ::core::ffi::c_int {
                                luaF_close(
                                    L,
                                    (*ci)
                                        .u
                                        .l
                                        .base
                                        .offset(a_5 as isize)
                                        .offset(-(1 as ::core::ffi::c_int as isize)),
                                );
                            }
                            (*ci).u.l.savedpc = (*ci).u.l.savedpc.offset(
                                ((i >> 0 as ::core::ffi::c_int
                                    + 6 as ::core::ffi::c_int
                                    + 8 as ::core::ffi::c_int
                                    & !(!(0 as ::core::ffi::c_int as Instruction)
                                        << 9 as ::core::ffi::c_int + 9 as ::core::ffi::c_int)
                                        << 0 as ::core::ffi::c_int)
                                    as ::core::ffi::c_int
                                    - (((1 as ::core::ffi::c_int)
                                        << 9 as ::core::ffi::c_int + 9 as ::core::ffi::c_int)
                                        - 1 as ::core::ffi::c_int
                                        >> 1 as ::core::ffi::c_int)
                                    + 1 as ::core::ffi::c_int) as isize,
                            );
                        }
                    }
                    29 => {
                        let mut b_4: ::core::ffi::c_int = (i
                            >> 0 as ::core::ffi::c_int
                                + 6 as ::core::ffi::c_int
                                + 8 as ::core::ffi::c_int
                                + 9 as ::core::ffi::c_int
                            & !(!(0 as ::core::ffi::c_int as Instruction) << 9 as ::core::ffi::c_int)
                                << 0 as ::core::ffi::c_int)
                            as ::core::ffi::c_int;
                        let mut nresults: ::core::ffi::c_int = (i
                            >> 0 as ::core::ffi::c_int + 6 as ::core::ffi::c_int + 8 as ::core::ffi::c_int
                            & !(!(0 as ::core::ffi::c_int as Instruction) << 9 as ::core::ffi::c_int)
                                << 0 as ::core::ffi::c_int)
                            as ::core::ffi::c_int
                            - 1 as ::core::ffi::c_int;
                        if b_4 != 0 as ::core::ffi::c_int {
                            (*L).top = ra.offset(b_4 as isize);
                        }
                        if luaD_precall(L, ra, nresults) != 0 {
                            if nresults >= 0 as ::core::ffi::c_int {
                                (*L).top = (*ci).top;
                            }
                            base = (*ci).u.l.base;
                        } else {
                            ci = (*L).ci;
                            (*ci).callstatus = ((*ci).callstatus as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int)
                                as lu_byte;
                            break;
                        }
                    }
                    30 => {
                        let mut b_5: ::core::ffi::c_int = (i
                            >> 0 as ::core::ffi::c_int
                                + 6 as ::core::ffi::c_int
                                + 8 as ::core::ffi::c_int
                                + 9 as ::core::ffi::c_int
                            & !(!(0 as ::core::ffi::c_int as Instruction) << 9 as ::core::ffi::c_int)
                                << 0 as ::core::ffi::c_int)
                            as ::core::ffi::c_int;
                        if b_5 != 0 as ::core::ffi::c_int {
                            (*L).top = ra.offset(b_5 as isize);
                        }
                        debug_assert!(
                            (i >> 0 as ::core::ffi::c_int + 6 as ::core::ffi::c_int + 8 as ::core::ffi::c_int
                                & !(!(0 as ::core::ffi::c_int as Instruction) << 9 as ::core::ffi::c_int)
                                    << 0 as ::core::ffi::c_int)
                                as ::core::ffi::c_int
                                - 1 as ::core::ffi::c_int
                                == -(1 as ::core::ffi::c_int)
                        );
                        if luaD_precall(L, ra, -(1 as ::core::ffi::c_int)) != 0 {
                            base = (*ci).u.l.base;
                        } else {
                            let mut nci: *mut CallInfo = (*L).ci;
                            let mut oci: *mut CallInfo = (*nci).previous as *mut CallInfo;
                            let mut nfunc: StkId = (*nci).func;
                            let mut ofunc: StkId = (*oci).func;
                            debug_assert!(
                                (*nfunc).tt_
                                    == 6 as ::core::ffi::c_int
                                        | (0 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int
                                        | (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int
                            );
                            let mut lim: StkId = (*nci).u.l.base.offset(
                                (*(*&raw mut (*(*nfunc).value_.gc).cl.l).p).numparams as ::core::ffi::c_int
                                    as isize,
                            );
                            let mut aux: ::core::ffi::c_int = 0;
                            if (*(*cl).p).sizep > 0 as ::core::ffi::c_int {
                                luaF_close(L, (*oci).u.l.base);
                            }
                            aux = 0 as ::core::ffi::c_int;
                            while nfunc.offset(aux as isize) < lim {
                                let mut io2_7: *const TValue = nfunc.offset(aux as isize) as *const TValue;
                                let mut io1_7: *mut TValue = ofunc.offset(aux as isize);
                                (*io1_7).value_ = (*io2_7).value_;
                                (*io1_7).tt_ = (*io2_7).tt_;
                                if !((*io1_7).tt_ & (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int == 0
                                    || {
                                        debug_assert!(
                                            (*io1_7).tt_
                                                & (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int
                                                != 0
                                        );
                                        (*io1_7).tt_ & 0x3f as ::core::ffi::c_int
                                            == (*(*io1_7).value_.gc).gch.tt as ::core::ffi::c_int
                                            && {
                                                debug_assert!(
                                                    (*io1_7).tt_
                                                        & (1 as ::core::ffi::c_int)
                                                            << 6 as ::core::ffi::c_int
                                                        != 0
                                                );
                                                ((*(*io1_7).value_.gc).gch.marked as ::core::ffi::c_int
                                                    ^ ((1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int
                                                        | (1 as ::core::ffi::c_int)
                                                            << 1 as ::core::ffi::c_int))
                                                    & ((*(*L).l_G).currentwhite as ::core::ffi::c_int
                                                        ^ ((1 as ::core::ffi::c_int)
                                                            << 0 as ::core::ffi::c_int
                                                            | (1 as ::core::ffi::c_int)
                                                                << 1 as ::core::ffi::c_int))
                                                    != 0
                                            }
                                    })
                                {
                                    debug_assert!(0 as ::core::ffi::c_int != 0);
                                }
                                aux += 1;
                            }
                            (*oci).u.l.base = ofunc
                                .offset((*nci).u.l.base.offset_from(nfunc) as ::core::ffi::c_long as isize);
                            (*L).top =
                                ofunc.offset((*L).top.offset_from(nfunc) as ::core::ffi::c_long as isize);
                            (*oci).top = (*L).top;
                            (*oci).u.l.savedpc = (*nci).u.l.savedpc;
                            (*oci).callstatus = ((*oci).callstatus as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int)
                                as lu_byte;
                            (*L).ci = oci;
                            ci = (*L).ci;
                            debug_assert!(
                                (*ofunc).tt_
                                    == 6 as ::core::ffi::c_int
                                        | (0 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int
                                        | (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int
                            );
                            debug_assert!(
                                (*L).top
                                    == (*oci).u.l.base.offset(
                                        (*(*&raw mut (*(*ofunc).value_.gc).cl.l).p).maxstacksize
                                            as ::core::ffi::c_int
                                            as isize,
                                    )
                            );
                            break;
                        }
                    }
                    31 => {
                        let mut b_6: ::core::ffi::c_int = (i
                            >> 0 as ::core::ffi::c_int
                                + 6 as ::core::ffi::c_int
                                + 8 as ::core::ffi::c_int
                                + 9 as ::core::ffi::c_int
                            & !(!(0 as ::core::ffi::c_int as Instruction) << 9 as ::core::ffi::c_int)
                                << 0 as ::core::ffi::c_int)
                            as ::core::ffi::c_int;
                        if b_6 != 0 as ::core::ffi::c_int {
                            (*L).top = ra
                                .offset(b_6 as isize)
                                .offset(-(1 as ::core::ffi::c_int as isize));
                        }
                        if (*(*cl).p).sizep > 0 as ::core::ffi::c_int {
                            luaF_close(L, base);
                        }
                        b_6 = luaD_poscall(L, ra);
                        if (*ci).callstatus as ::core::ffi::c_int
                            & (1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int
                            == 0
                        {
                            return;
                        } else {
                            ci = (*L).ci;
                            if b_6 != 0 {
                                (*L).top = (*ci).top;
                            }
                            debug_assert!(
                                (*ci).callstatus as ::core::ffi::c_int
                                    & (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int
                                    != 0
                            );
                            debug_assert!(
                                (*(*ci).u.l.savedpc.offset(-(1 as ::core::ffi::c_int as isize))
                                    >> 0 as ::core::ffi::c_int
                                    & !(!(0 as ::core::ffi::c_int as Instruction) << 6 as ::core::ffi::c_int)
                                        << 0 as ::core::ffi::c_int) as OpCode
                                    as ::core::ffi::c_uint
                                    == OP_CALL as ::core::ffi::c_int as ::core::ffi::c_uint
                            );
                            break;
                        }
                    }
                    32 => {
                        if !((*ra.offset(2 as ::core::ffi::c_int as isize)).tt_ == 3 as ::core::ffi::c_int)
                            || !((*ra.offset(1 as ::core::ffi::c_int as isize)).tt_
                                == 3 as ::core::ffi::c_int)
                            || !((*ra).tt_ == 3 as ::core::ffi::c_int)
                        {
                            crate::ldebug::luaG_runerror(
                                L,
                                b"'for' bytecode error, control variables need to be numbers\0".as_ptr()
                                    as *const ::core::ffi::c_char,
                                &[],
                            );
                        }
                        debug_assert!(
                            (*ra.offset(2 as ::core::ffi::c_int as isize)).tt_ == 3 as ::core::ffi::c_int
                        );
                        let mut step: lua_Number = (*ra.offset(2 as ::core::ffi::c_int as isize)).value_.n;
                        debug_assert!((*ra).tt_ == 3 as ::core::ffi::c_int);
                        let mut idx: lua_Number = (*ra).value_.n + step;
                        debug_assert!(
                            (*ra.offset(1 as ::core::ffi::c_int as isize)).tt_ == 3 as ::core::ffi::c_int
                        );
                        let mut limit: lua_Number = (*ra.offset(1 as ::core::ffi::c_int as isize)).value_.n;
                        if if (0 as ::core::ffi::c_int as lua_Number) < step {
                            (idx <= limit) as ::core::ffi::c_int
                        } else {
                            (limit <= idx) as ::core::ffi::c_int
                        } != 0
                        {
                            (*ci).u.l.savedpc = (*ci).u.l.savedpc.offset(
                                ((i >> 0 as ::core::ffi::c_int
                                    + 6 as ::core::ffi::c_int
                                    + 8 as ::core::ffi::c_int
                                    & !(!(0 as ::core::ffi::c_int as Instruction)
                                        << 9 as ::core::ffi::c_int + 9 as ::core::ffi::c_int)
                                        << 0 as ::core::ffi::c_int)
                                    as ::core::ffi::c_int
                                    - (((1 as ::core::ffi::c_int)
                                        << 9 as ::core::ffi::c_int + 9 as ::core::ffi::c_int)
                                        - 1 as ::core::ffi::c_int
                                        >> 1 as ::core::ffi::c_int)) as isize,
                            );
                            let mut io_9: *mut TValue = ra as *mut TValue;
                            (*io_9).value_.n = idx;
                            (*io_9).tt_ = 3 as ::core::ffi::c_int;
                            let mut io_10: *mut TValue = ra.offset(3 as ::core::ffi::c_int as isize);
                            (*io_10).value_.n = idx;
                            (*io_10).tt_ = 3 as ::core::ffi::c_int;
                        }
                    }
                    33 => {
                        let mut init: *const TValue = ra as *const TValue;
                        let mut plimit: *const TValue =
                            ra.offset(1 as ::core::ffi::c_int as isize) as *const TValue;
                        let mut pstep: *const TValue =
                            ra.offset(2 as ::core::ffi::c_int as isize) as *const TValue;
                        if !((*init).tt_ == 3 as ::core::ffi::c_int || {
                            init = luaV_tonumber(init, ra as *mut TValue);
                            !init.is_null()
                        }) {
                            crate::ldebug::luaG_runerror(
                                L,
                                b"'for' initial value must be a number\0".as_ptr()
                                    as *const ::core::ffi::c_char,
                                &[],
                            );
                        } else if !((*plimit).tt_ == 3 as ::core::ffi::c_int || {
                            plimit = luaV_tonumber(plimit, ra.offset(1 as ::core::ffi::c_int as isize));
                            !plimit.is_null()
                        }) {
                            crate::ldebug::luaG_runerror(
                                L,
                                b"'for' limit must be a number\0".as_ptr() as *const ::core::ffi::c_char,
                                &[],
                            );
                        } else if !((*pstep).tt_ == 3 as ::core::ffi::c_int || {
                            pstep = luaV_tonumber(pstep, ra.offset(2 as ::core::ffi::c_int as isize));
                            !pstep.is_null()
                        }) {
                            crate::ldebug::luaG_runerror(
                                L,
                                b"'for' step must be a number\0".as_ptr() as *const ::core::ffi::c_char,
                                &[],
                            );
                        }
                        let mut io_11: *mut TValue = ra as *mut TValue;
                        debug_assert!((*ra).tt_ == 3 as ::core::ffi::c_int);
                        debug_assert!((*pstep).tt_ == 3 as ::core::ffi::c_int);
                        (*io_11).value_.n = (*ra).value_.n - (*pstep).value_.n;
                        (*io_11).tt_ = 3 as ::core::ffi::c_int;
                        (*ci).u.l.savedpc = (*ci).u.l.savedpc.offset(
                            ((i >> 0 as ::core::ffi::c_int
                                + 6 as ::core::ffi::c_int
                                + 8 as ::core::ffi::c_int
                                & !(!(0 as ::core::ffi::c_int as Instruction)
                                    << 9 as ::core::ffi::c_int + 9 as ::core::ffi::c_int)
                                    << 0 as ::core::ffi::c_int)
                                as ::core::ffi::c_int
                                - (((1 as ::core::ffi::c_int)
                                    << 9 as ::core::ffi::c_int + 9 as ::core::ffi::c_int)
                                    - 1 as ::core::ffi::c_int
                                    >> 1 as ::core::ffi::c_int)) as isize,
                        );
                    }
                    34 => {
                        let mut cb: StkId = ra.offset(3 as ::core::ffi::c_int as isize);
                        let mut io2_8: *const TValue =
                            ra.offset(2 as ::core::ffi::c_int as isize) as *const TValue;
                        let mut io1_8: *mut TValue = cb.offset(2 as ::core::ffi::c_int as isize);
                        (*io1_8).value_ = (*io2_8).value_;
                        (*io1_8).tt_ = (*io2_8).tt_;
                        if !((*io1_8).tt_ & (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int == 0 || {
                            debug_assert!(
                                (*io1_8).tt_ & (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int != 0
                            );
                            (*io1_8).tt_ & 0x3f as ::core::ffi::c_int
                                == (*(*io1_8).value_.gc).gch.tt as ::core::ffi::c_int
                                && {
                                    debug_assert!(
                                        (*io1_8).tt_ & (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int
                                            != 0
                                    );
                                    ((*(*io1_8).value_.gc).gch.marked as ::core::ffi::c_int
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
                        let mut io2_9: *const TValue =
                            ra.offset(1 as ::core::ffi::c_int as isize) as *const TValue;
                        let mut io1_9: *mut TValue = cb.offset(1 as ::core::ffi::c_int as isize);
                        (*io1_9).value_ = (*io2_9).value_;
                        (*io1_9).tt_ = (*io2_9).tt_;
                        if !((*io1_9).tt_ & (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int == 0 || {
                            debug_assert!(
                                (*io1_9).tt_ & (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int != 0
                            );
                            (*io1_9).tt_ & 0x3f as ::core::ffi::c_int
                                == (*(*io1_9).value_.gc).gch.tt as ::core::ffi::c_int
                                && {
                                    debug_assert!(
                                        (*io1_9).tt_ & (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int
                                            != 0
                                    );
                                    ((*(*io1_9).value_.gc).gch.marked as ::core::ffi::c_int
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
                        let mut io2_10: *const TValue = ra as *const TValue;
                        let mut io1_10: *mut TValue = cb as *mut TValue;
                        (*io1_10).value_ = (*io2_10).value_;
                        (*io1_10).tt_ = (*io2_10).tt_;
                        if !((*io1_10).tt_ & (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int == 0 || {
                            debug_assert!(
                                (*io1_10).tt_ & (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int != 0
                            );
                            (*io1_10).tt_ & 0x3f as ::core::ffi::c_int
                                == (*(*io1_10).value_.gc).gch.tt as ::core::ffi::c_int
                                && {
                                    debug_assert!(
                                        (*io1_10).tt_ & (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int
                                            != 0
                                    );
                                    ((*(*io1_10).value_.gc).gch.marked as ::core::ffi::c_int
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
                        (*L).top = cb.offset(3 as ::core::ffi::c_int as isize);
                        luaD_call(
                            L,
                            cb,
                            (i >> 0 as ::core::ffi::c_int + 6 as ::core::ffi::c_int + 8 as ::core::ffi::c_int
                                & !(!(0 as ::core::ffi::c_int as Instruction) << 9 as ::core::ffi::c_int)
                                    << 0 as ::core::ffi::c_int)
                                as ::core::ffi::c_int,
                            1 as ::core::ffi::c_int,
                        );
                        base = (*ci).u.l.base;
                        (*L).top = (*ci).top;
                        let c2rust_fresh8 = (*ci).u.l.savedpc;
                        (*ci).u.l.savedpc = (*ci).u.l.savedpc.offset(1);
                        i = *c2rust_fresh8;
                        ra = base.offset(
                            (i >> 0 as ::core::ffi::c_int + 6 as ::core::ffi::c_int
                                & !(!(0 as ::core::ffi::c_int as Instruction) << 8 as ::core::ffi::c_int)
                                    << 0 as ::core::ffi::c_int)
                                as ::core::ffi::c_int as isize,
                        );
                        if (i >> 0 as ::core::ffi::c_int
                            & !(!(0 as ::core::ffi::c_int as Instruction) << 6 as ::core::ffi::c_int)
                                << 0 as ::core::ffi::c_int) as OpCode
                            as ::core::ffi::c_uint
                            != OP_TFORLOOP as ::core::ffi::c_int as ::core::ffi::c_uint
                        {
                            crate::ldebug::luaG_runerror(
                                L,
                                b"'TFORCALL' must be followed by 'TFORLOOP'\0".as_ptr()
                                    as *const ::core::ffi::c_char,
                                &[],
                            );
                        }
                        if !((*ra.offset(1 as ::core::ffi::c_int as isize)).tt_ == 0 as ::core::ffi::c_int) {
                            let mut io2_11: *const TValue =
                                ra.offset(1 as ::core::ffi::c_int as isize) as *const TValue;
                            let mut io1_11: *mut TValue = ra as *mut TValue;
                            (*io1_11).value_ = (*io2_11).value_;
                            (*io1_11).tt_ = (*io2_11).tt_;
                            if !((*io1_11).tt_ & (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int == 0
                                || {
                                    debug_assert!(
                                        (*io1_11).tt_ & (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int
                                            != 0
                                    );
                                    (*io1_11).tt_ & 0x3f as ::core::ffi::c_int
                                        == (*(*io1_11).value_.gc).gch.tt as ::core::ffi::c_int
                                        && {
                                            debug_assert!(
                                                (*io1_11).tt_
                                                    & (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int
                                                    != 0
                                            );
                                            ((*(*io1_11).value_.gc).gch.marked as ::core::ffi::c_int
                                                ^ ((1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int
                                                    | (1 as ::core::ffi::c_int) << 1 as ::core::ffi::c_int))
                                                & ((*(*L).l_G).currentwhite as ::core::ffi::c_int
                                                    ^ ((1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int
                                                        | (1 as ::core::ffi::c_int)
                                                            << 1 as ::core::ffi::c_int))
                                                != 0
                                        }
                                })
                            {
                                debug_assert!(0 as ::core::ffi::c_int != 0);
                            }
                            (*ci).u.l.savedpc = (*ci).u.l.savedpc.offset(
                                ((i >> 0 as ::core::ffi::c_int
                                    + 6 as ::core::ffi::c_int
                                    + 8 as ::core::ffi::c_int
                                    & !(!(0 as ::core::ffi::c_int as Instruction)
                                        << 9 as ::core::ffi::c_int + 9 as ::core::ffi::c_int)
                                        << 0 as ::core::ffi::c_int)
                                    as ::core::ffi::c_int
                                    - (((1 as ::core::ffi::c_int)
                                        << 9 as ::core::ffi::c_int + 9 as ::core::ffi::c_int)
                                        - 1 as ::core::ffi::c_int
                                        >> 1 as ::core::ffi::c_int)) as isize,
                            );
                        }
                    }
                    35 => {
                        crate::ldebug::luaG_runerror(
                            L,
                            b"'TFORLOOP' must be preceeded by 'TFORCALL'\0".as_ptr()
                                as *const ::core::ffi::c_char,
                            &[],
                        );
                    }
                    36 => {
                        let mut n: ::core::ffi::c_int = (i
                            >> 0 as ::core::ffi::c_int
                                + 6 as ::core::ffi::c_int
                                + 8 as ::core::ffi::c_int
                                + 9 as ::core::ffi::c_int
                            & !(!(0 as ::core::ffi::c_int as Instruction) << 9 as ::core::ffi::c_int)
                                << 0 as ::core::ffi::c_int)
                            as ::core::ffi::c_int;
                        let mut c_1: ::core::ffi::c_int = (i
                            >> 0 as ::core::ffi::c_int + 6 as ::core::ffi::c_int + 8 as ::core::ffi::c_int
                            & !(!(0 as ::core::ffi::c_int as Instruction) << 9 as ::core::ffi::c_int)
                                << 0 as ::core::ffi::c_int)
                            as ::core::ffi::c_int;
                        let _last: ::core::ffi::c_int = 0;
                        let mut h: *mut Table = ::core::ptr::null_mut::<Table>();
                        if n == 0 as ::core::ffi::c_int {
                            n = (*L).top.offset_from(ra) as ::core::ffi::c_long as ::core::ffi::c_int
                                - 1 as ::core::ffi::c_int;
                        }
                        if c_1 == 0 as ::core::ffi::c_int {
                            debug_assert!(
                                (*(*ci).u.l.savedpc >> 0 as ::core::ffi::c_int
                                    & !(!(0 as ::core::ffi::c_int as Instruction) << 6 as ::core::ffi::c_int)
                                        << 0 as ::core::ffi::c_int) as OpCode
                                    as ::core::ffi::c_uint
                                    == OP_EXTRAARG as ::core::ffi::c_int as ::core::ffi::c_uint
                            );
                            let c2rust_fresh9 = (*ci).u.l.savedpc;
                            (*ci).u.l.savedpc = (*ci).u.l.savedpc.offset(1);
                            c_1 = (*c2rust_fresh9 >> 0 as ::core::ffi::c_int + 6 as ::core::ffi::c_int
                                & !(!(0 as ::core::ffi::c_int as Instruction)
                                    << 9 as ::core::ffi::c_int
                                        + 9 as ::core::ffi::c_int
                                        + 8 as ::core::ffi::c_int)
                                    << 0 as ::core::ffi::c_int)
                                as ::core::ffi::c_int;
                        }
                        if !((*ra).tt_
                            == 5 as ::core::ffi::c_int | (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int)
                        {
                            crate::ldebug::luaG_runerror(
                                L,
                                b"'SETLIST' arg 'A' must be a table\0".as_ptr() as *const ::core::ffi::c_char,
                                &[],
                            );
                        }
                        debug_assert!(
                            (*ra).tt_
                                == 5 as ::core::ffi::c_int
                                    | (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int
                        );
                        h = &raw mut (*(*ra).value_.gc).h as *mut Table;
                        let mut first: ::core::ffi::c_int = (c_1 - 1 as ::core::ffi::c_int)
                            * 50 as ::core::ffi::c_int
                            + 1 as ::core::ffi::c_int;
                        luaH_setlist(
                            L,
                            h,
                            first as ::core::ffi::c_uint,
                            ra.offset(1 as ::core::ffi::c_int as isize),
                            n as ::core::ffi::c_uint,
                        );
                        (*L).top = (*ci).top;
                    }
                    37 => {
                        let mut p: *mut Proto = *(*(*cl).p).p.offset(
                            (i >> 0 as ::core::ffi::c_int + 6 as ::core::ffi::c_int + 8 as ::core::ffi::c_int
                                & !(!(0 as ::core::ffi::c_int as Instruction)
                                    << 9 as ::core::ffi::c_int + 9 as ::core::ffi::c_int)
                                    << 0 as ::core::ffi::c_int)
                                as ::core::ffi::c_int as isize,
                        ) as *mut Proto;
                        let mut ncl: *mut Closure =
                            getcached(p, &raw mut (*cl).upvals as *mut *mut UpVal, base);
                        if ncl.is_null() {
                            pushclosure(L, p, &raw mut (*cl).upvals as *mut *mut UpVal, base, ra);
                        } else {
                            let mut io_12: *mut TValue = ra as *mut TValue;
                            (*io_12).value_.gc = ncl as *mut GCObject;
                            (*io_12).tt_ = 6 as ::core::ffi::c_int
                                | (0 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int;
                            if !((*io_12).tt_ & (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int == 0
                                || {
                                    debug_assert!(
                                        (*io_12).tt_ & (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int
                                            != 0
                                    );
                                    (*io_12).tt_ & 0x3f as ::core::ffi::c_int
                                        == (*(*io_12).value_.gc).gch.tt as ::core::ffi::c_int
                                        && {
                                            debug_assert!(
                                                (*io_12).tt_
                                                    & (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int
                                                    != 0
                                            );
                                            ((*(*io_12).value_.gc).gch.marked as ::core::ffi::c_int
                                                ^ ((1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int
                                                    | (1 as ::core::ffi::c_int) << 1 as ::core::ffi::c_int))
                                                & ((*(*L).l_G).currentwhite as ::core::ffi::c_int
                                                    ^ ((1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int
                                                        | (1 as ::core::ffi::c_int)
                                                            << 1 as ::core::ffi::c_int))
                                                != 0
                                        }
                                })
                            {
                                debug_assert!(0 as ::core::ffi::c_int != 0);
                            }
                        }
                        if (*(*L).l_G).GCdebt > 0 as l_mem {
                            (*L).top = ra.offset(1 as ::core::ffi::c_int as isize);
                            luaC_step(L);
                            (*L).top = (*ci).top;
                        }
                        base = (*ci).u.l.base;
                    }
                    38 => {
                        let mut b_7: ::core::ffi::c_int = (i
                            >> 0 as ::core::ffi::c_int
                                + 6 as ::core::ffi::c_int
                                + 8 as ::core::ffi::c_int
                                + 9 as ::core::ffi::c_int
                            & !(!(0 as ::core::ffi::c_int as Instruction) << 9 as ::core::ffi::c_int)
                                << 0 as ::core::ffi::c_int)
                            as ::core::ffi::c_int
                            - 1 as ::core::ffi::c_int;
                        let mut j: ::core::ffi::c_int = 0;
                        let mut n_0: ::core::ffi::c_int = base.offset_from((*ci).func) as ::core::ffi::c_long
                            as ::core::ffi::c_int
                            - (*(*cl).p).numparams as ::core::ffi::c_int
                            - 1 as ::core::ffi::c_int;
                        if b_7 < 0 as ::core::ffi::c_int {
                            b_7 = n_0;
                            if (*L).stack_last.offset_from((*L).top) as ::core::ffi::c_long
                                <= n_0 as ::core::ffi::c_long
                            {
                                luaD_growstack(L, n_0);
                            }
                            base = (*ci).u.l.base;
                            ra = base.offset(
                                (i >> 0 as ::core::ffi::c_int + 6 as ::core::ffi::c_int
                                    & !(!(0 as ::core::ffi::c_int as Instruction) << 8 as ::core::ffi::c_int)
                                        << 0 as ::core::ffi::c_int)
                                    as ::core::ffi::c_int as isize,
                            );
                            (*L).top = ra.offset(n_0 as isize);
                        }
                        j = 0 as ::core::ffi::c_int;
                        while j < b_7 {
                            if j < n_0 {
                                let mut io2_12: *const TValue =
                                    base.offset(-(n_0 as isize)).offset(j as isize) as *const TValue;
                                let mut io1_12: *mut TValue = ra.offset(j as isize);
                                (*io1_12).value_ = (*io2_12).value_;
                                (*io1_12).tt_ = (*io2_12).tt_;
                                if !((*io1_12).tt_ & (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int
                                    == 0
                                    || {
                                        debug_assert!(
                                            (*io1_12).tt_
                                                & (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int
                                                != 0
                                        );
                                        (*io1_12).tt_ & 0x3f as ::core::ffi::c_int
                                            == (*(*io1_12).value_.gc).gch.tt as ::core::ffi::c_int
                                            && {
                                                debug_assert!(
                                                    (*io1_12).tt_
                                                        & (1 as ::core::ffi::c_int)
                                                            << 6 as ::core::ffi::c_int
                                                        != 0
                                                );
                                                ((*(*io1_12).value_.gc).gch.marked as ::core::ffi::c_int
                                                    ^ ((1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int
                                                        | (1 as ::core::ffi::c_int)
                                                            << 1 as ::core::ffi::c_int))
                                                    & ((*(*L).l_G).currentwhite as ::core::ffi::c_int
                                                        ^ ((1 as ::core::ffi::c_int)
                                                            << 0 as ::core::ffi::c_int
                                                            | (1 as ::core::ffi::c_int)
                                                                << 1 as ::core::ffi::c_int))
                                                    != 0
                                            }
                                    })
                                {
                                    debug_assert!(0 as ::core::ffi::c_int != 0);
                                }
                            } else {
                                (*ra.offset(j as isize)).tt_ = 0 as ::core::ffi::c_int;
                            }
                            j += 1;
                        }
                    }
                    39 => {
                        crate::ldebug::luaG_runerror(
                            L,
                            b"attempted to execute 'EXTRAARG'\0".as_ptr() as *const ::core::ffi::c_char,
                            &[],
                        );
                    }
                    _ => {}
                }
            }
        }
    }
}
