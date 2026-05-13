use crate::ffi::c::{_setjmp, abort, longjmp, strchr};
use crate::ffi::lua_core::{
    luaC_barrier_, luaC_step, luaE_extendCI, luaF_close, luaF_hasopenupval_at_or_above, luaF_newupval,
    luaG_typeerror, luaM_realloc_, luaM_toobig, luaS_newlstr, luaT_gettmbyobj, luaU_undump, luaV_execute,
    luaY_parser, luaZ_fill,
};
pub use crate::lua_types::*;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct SParser {
    pub z: *mut ZIO,
    pub buff: Mbuffer,
    pub dyd: Dyndata,
    pub mode: *const ::core::ffi::c_char,
    pub name: *const ::core::ffi::c_char,
}
pub const OP_TAILCALL: OpCode = 30;
pub type OpCode = ::core::ffi::c_uint;
pub const OP_EXTRAARG: OpCode = 39;
pub const OP_VARARG: OpCode = 38;
pub const OP_CLOSURE: OpCode = 37;
pub const OP_SETLIST: OpCode = 36;
pub const OP_TFORLOOP: OpCode = 35;
pub const OP_TFORCALL: OpCode = 34;
pub const OP_FORPREP: OpCode = 33;
pub const OP_FORLOOP: OpCode = 32;
pub const OP_RETURN: OpCode = 31;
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
unsafe extern "C" fn seterrorobj(mut L: *mut lua_State, mut errcode: ::core::ffi::c_int, mut oldtop: StkId) {
    unsafe {
        match errcode {
            4 => {
                let mut io: *mut TValue = oldtop as *mut TValue;
                let mut x_: *mut TString = (*(*L).l_G).memerrmsg;
                (*io).value_.gc = x_ as *mut GCObject;
                (*io).tt_ =
                    (*x_).tsv.tt as ::core::ffi::c_int | (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int;
                if !((*io).tt_ & (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int == 0 || {
                    debug_assert!((*io).tt_ & (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int != 0);
                    (*io).tt_ & 0x3f as ::core::ffi::c_int == (*(*io).value_.gc).gch.tt as ::core::ffi::c_int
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
            6 => {
                let mut io_0: *mut TValue = oldtop as *mut TValue;
                let mut x__0: *mut TString = luaS_newlstr(
                    L,
                    b"error in error handling\0".as_ptr() as *const ::core::ffi::c_char,
                    (::core::mem::size_of::<[::core::ffi::c_char; 24]>() as size_t)
                        .wrapping_div(::core::mem::size_of::<::core::ffi::c_char>() as size_t)
                        .wrapping_sub(1 as size_t),
                );
                (*io_0).value_.gc = x__0 as *mut GCObject;
                (*io_0).tt_ = (*x__0).tsv.tt as ::core::ffi::c_int
                    | (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int;
                if !((*io_0).tt_ & (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int == 0 || {
                    debug_assert!((*io_0).tt_ & (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int != 0);
                    (*io_0).tt_ & 0x3f as ::core::ffi::c_int
                        == (*(*io_0).value_.gc).gch.tt as ::core::ffi::c_int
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
            _ => {
                let mut io2: *const TValue =
                    (*L).top.offset(-(1 as ::core::ffi::c_int as isize)) as *const TValue;
                let mut io1: *mut TValue = oldtop as *mut TValue;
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
        }
        (*L).top = oldtop.offset(1 as ::core::ffi::c_int as isize);
    }
}
#[no_mangle]
pub unsafe extern "C" fn luaD_throw(mut L: *mut lua_State, mut errcode: ::core::ffi::c_int) -> ! {
    unsafe {
        if !(*L).errorJmp.is_null() {
            ::core::ptr::write_volatile(&mut (*(*L).errorJmp).status as *mut ::core::ffi::c_int, errcode);
            longjmp(
                &raw mut (*(*L).errorJmp).b as *mut __jmp_buf_tag,
                1 as ::core::ffi::c_int,
            );
        } else {
            (*L).status = errcode as lu_byte;
            if !(*(*(*L).l_G).mainthread).errorJmp.is_null() {
                let mut io2: *const TValue =
                    (*L).top.offset(-(1 as ::core::ffi::c_int as isize)) as *const TValue;
                let c2rust_fresh3 = (*(*(*L).l_G).mainthread).top;
                (*(*(*L).l_G).mainthread).top = (*(*(*L).l_G).mainthread).top.offset(1);
                let mut io1: *mut TValue = c2rust_fresh3;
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
                luaD_throw((*(*L).l_G).mainthread as *mut lua_State, errcode);
            } else {
                if (*(*L).l_G).panic.is_some() {
                    (*(*L).l_G).panic.expect("non-null function pointer")(L);
                }
                abort();
            }
        };
    }
}
#[no_mangle]
pub unsafe extern "C" fn luaD_rawrunprotected(
    mut L: *mut lua_State,
    mut f: Pfunc,
    mut ud: *mut ::core::ffi::c_void,
) -> ::core::ffi::c_int {
    unsafe {
        let mut oldnCcalls: ::core::ffi::c_ushort = (*L).nCcalls;
        let mut lj: lua_longjmp = lua_longjmp {
            previous: ::core::ptr::null_mut::<lua_longjmp>(),
            b: [__jmp_buf_tag {
                __jmpbuf: [0; 8],
                __mask_was_saved: 0,
                __saved_mask: __sigset_t { __val: [0; 16] },
            }; 1],
            status: 0,
        };
        ::core::ptr::write_volatile(&mut lj.status as *mut ::core::ffi::c_int, 0 as ::core::ffi::c_int);
        lj.previous = (*L).errorJmp;
        (*L).errorJmp = &raw mut lj;
        if _setjmp(&raw mut lj.b as *mut __jmp_buf_tag) == 0 as ::core::ffi::c_int {
            Some(f.expect("non-null function pointer")).expect("non-null function pointer")(L, ud);
        }
        (*L).errorJmp = lj.previous;
        (*L).nCcalls = oldnCcalls;
        return lj.status;
    }
}
unsafe extern "C" fn correctstack(mut L: *mut lua_State, mut oldstack: *mut TValue) {
    unsafe {
        let mut ci: *mut CallInfo = ::core::ptr::null_mut::<CallInfo>();
        let mut up: *mut GCObject = ::core::ptr::null_mut::<GCObject>();
        (*L).top = (*L)
            .stack
            .offset((*L).top.offset_from(oldstack) as ::core::ffi::c_long as isize);
        up = (*L).openupval;
        while !up.is_null() {
            debug_assert!(
                (*up).gch.tt as ::core::ffi::c_int == 9 as ::core::ffi::c_int + 1 as ::core::ffi::c_int
            );
            debug_assert!(
                (*up).gch.tt as ::core::ffi::c_int == 9 as ::core::ffi::c_int + 1 as ::core::ffi::c_int
            );
            let ref mut c2rust_fresh4 = (*&raw mut (*up).uv).v;
            *c2rust_fresh4 = (*L)
                .stack
                .offset((*&raw mut (*up).uv).v.offset_from(oldstack) as ::core::ffi::c_long as isize)
                as *mut TValue;
            up = (*up).gch.next;
        }
        ci = (*L).ci;
        while !ci.is_null() {
            (*ci).top = (*L)
                .stack
                .offset((*ci).top.offset_from(oldstack) as ::core::ffi::c_long as isize);
            (*ci).func = (*L)
                .stack
                .offset((*ci).func.offset_from(oldstack) as ::core::ffi::c_long as isize);
            if (*ci).callstatus as ::core::ffi::c_int & (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int
                != 0
            {
                (*ci).u.l.base = (*L)
                    .stack
                    .offset((*ci).u.l.base.offset_from(oldstack) as ::core::ffi::c_long as isize);
            }
            ci = (*ci).previous as *mut CallInfo;
        }
    }
}
#[no_mangle]
pub unsafe extern "C" fn luaD_reallocstack(mut L: *mut lua_State, mut newsize: ::core::ffi::c_int) {
    unsafe {
        let mut oldstack: *mut TValue = (*L).stack as *mut TValue;
        let mut lim: ::core::ffi::c_int = (*L).stacksize;
        debug_assert!(
            newsize <= 1000000 as ::core::ffi::c_int
                || newsize == 1000000 as ::core::ffi::c_int + 200 as ::core::ffi::c_int
        );
        debug_assert!(
            (*L).stack_last.offset_from((*L).stack) as ::core::ffi::c_long
                == ((*L).stacksize - 5 as ::core::ffi::c_int) as ::core::ffi::c_long
        );
        (*L).stack = (if (newsize + 1 as ::core::ffi::c_int) as usize
            > (!(0 as ::core::ffi::c_int as size_t) as usize)
                .wrapping_sub(2 as usize)
                .wrapping_div(::core::mem::size_of::<TValue>() as usize)
        {
            luaM_toobig(L)
        } else {
            luaM_realloc_(
                L,
                (*L).stack as *mut ::core::ffi::c_void,
                ((*L).stacksize as size_t).wrapping_mul(::core::mem::size_of::<TValue>() as size_t),
                (newsize as size_t).wrapping_mul(::core::mem::size_of::<TValue>() as size_t),
            )
        }) as *mut TValue as StkId;
        while lim < newsize {
            (*(*L).stack.offset(lim as isize)).tt_ = 0 as ::core::ffi::c_int;
            lim += 1;
        }
        (*L).stacksize = newsize;
        (*L).stack_last = (*L)
            .stack
            .offset(newsize as isize)
            .offset(-(5 as ::core::ffi::c_int as isize));
        correctstack(L, oldstack);
    }
}
#[no_mangle]
pub unsafe extern "C" fn luaD_growstack(mut L: *mut lua_State, mut n: ::core::ffi::c_int) {
    unsafe {
        let mut size: ::core::ffi::c_int = (*L).stacksize;
        if size > 1000000 as ::core::ffi::c_int {
            luaD_throw(L, 6 as ::core::ffi::c_int);
        } else {
            let mut needed: ::core::ffi::c_int = (*L).top.offset_from((*L).stack) as ::core::ffi::c_long
                as ::core::ffi::c_int
                + n
                + 5 as ::core::ffi::c_int;
            let mut newsize: ::core::ffi::c_int = 2 as ::core::ffi::c_int * size;
            if newsize > 1000000 as ::core::ffi::c_int {
                newsize = 1000000 as ::core::ffi::c_int;
            }
            if newsize < needed {
                newsize = needed;
            }
            if newsize > 1000000 as ::core::ffi::c_int {
                luaD_reallocstack(L, 1000000 as ::core::ffi::c_int + 200 as ::core::ffi::c_int);
                crate::ldebug::luaG_runerror(
                    L,
                    b"stack overflow\0".as_ptr() as *const ::core::ffi::c_char,
                    &[],
                );
            } else {
                luaD_reallocstack(L, newsize);
            }
        };
    }
}
unsafe extern "C" fn stackinuse(mut L: *mut lua_State) -> ::core::ffi::c_int {
    unsafe {
        let mut ci: *mut CallInfo = ::core::ptr::null_mut::<CallInfo>();
        let mut lim: StkId = (*L).top;
        ci = (*L).ci;
        while !ci.is_null() {
            debug_assert!((*ci).top <= (*L).stack_last);
            if lim < (*ci).top {
                lim = (*ci).top;
            }
            ci = (*ci).previous as *mut CallInfo;
        }
        return lim.offset_from((*L).stack) as ::core::ffi::c_long as ::core::ffi::c_int
            + 1 as ::core::ffi::c_int;
    }
}
#[no_mangle]
pub unsafe extern "C" fn luaD_shrinkstack(mut L: *mut lua_State) {
    unsafe {
        let mut inuse: ::core::ffi::c_int = stackinuse(L);
        let mut goodsize: ::core::ffi::c_int =
            inuse + inuse / 8 as ::core::ffi::c_int + 2 as ::core::ffi::c_int * 5 as ::core::ffi::c_int;
        if goodsize > 1000000 as ::core::ffi::c_int {
            goodsize = 1000000 as ::core::ffi::c_int;
        }
        if !(inuse > 1000000 as ::core::ffi::c_int || goodsize >= (*L).stacksize) {
            luaD_reallocstack(L, goodsize);
        }
    }
}
#[no_mangle]
pub unsafe extern "C" fn luaD_hook(
    mut L: *mut lua_State,
    mut event: ::core::ffi::c_int,
    mut line: ::core::ffi::c_int,
) {
    unsafe {
        let mut hook: lua_Hook = (*L).hook;
        if hook.is_some() && (*L).allowhook as ::core::ffi::c_int != 0 {
            let mut ci: *mut CallInfo = (*L).ci;
            let mut top: ptrdiff_t = ((*L).top as *mut ::core::ffi::c_char)
                .offset_from((*L).stack as *mut ::core::ffi::c_char)
                as ptrdiff_t;
            let mut ci_top: ptrdiff_t = ((*ci).top as *mut ::core::ffi::c_char)
                .offset_from((*L).stack as *mut ::core::ffi::c_char)
                as ptrdiff_t;
            let mut ar: lua_Debug = lua_Debug {
                event: 0,
                name: ::core::ptr::null::<::core::ffi::c_char>(),
                namewhat: ::core::ptr::null::<::core::ffi::c_char>(),
                what: ::core::ptr::null::<::core::ffi::c_char>(),
                source: ::core::ptr::null::<::core::ffi::c_char>(),
                currentline: 0,
                currentpc: 0,
                linedefined: 0,
                lastlinedefined: 0,
                nups: 0,
                nparams: 0,
                isvararg: 0,
                istailcall: 0,
                short_src: [0; 60],
                i_ci: ::core::ptr::null_mut::<CallInfo>(),
            };
            ar.event = event;
            ar.currentline = line;
            ar.i_ci = ci as *mut CallInfo;
            if (*L).stack_last.offset_from((*L).top) as ::core::ffi::c_long <= 20 as ::core::ffi::c_long {
                luaD_growstack(L, 20 as ::core::ffi::c_int);
            }
            (*ci).top = (*L).top.offset(20 as ::core::ffi::c_int as isize);
            debug_assert!((*ci).top <= (*L).stack_last);
            (*L).allowhook = 0 as lu_byte;
            (*ci).callstatus = ((*ci).callstatus as ::core::ffi::c_int
                | (1 as ::core::ffi::c_int) << 1 as ::core::ffi::c_int)
                as lu_byte;
            Some(hook.expect("non-null function pointer")).expect("non-null function pointer")(
                L,
                &raw mut ar,
            );
            debug_assert!((*L).allowhook == 0);
            (*L).allowhook = 1 as lu_byte;
            (*ci).top =
                ((*L).stack as *mut ::core::ffi::c_char).offset(ci_top as isize) as *mut TValue as StkId;
            (*L).top = ((*L).stack as *mut ::core::ffi::c_char).offset(top as isize) as *mut TValue as StkId;
            (*ci).callstatus = ((*ci).callstatus as ::core::ffi::c_int
                & !((1 as ::core::ffi::c_int) << 1 as ::core::ffi::c_int))
                as lu_byte;
        }
    }
}
unsafe extern "C" fn callhook(mut L: *mut lua_State, mut ci: *mut CallInfo) {
    unsafe {
        let mut hook: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
        (*ci).u.l.savedpc = (*ci).u.l.savedpc.offset(1);
        if (*(*ci).previous).callstatus as ::core::ffi::c_int
            & (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int
            != 0
            && (*(*(*ci).previous)
                .u
                .l
                .savedpc
                .offset(-(1 as ::core::ffi::c_int as isize))
                >> 0 as ::core::ffi::c_int
                & !(!(0 as ::core::ffi::c_int as Instruction) << 6 as ::core::ffi::c_int)
                    << 0 as ::core::ffi::c_int) as OpCode as ::core::ffi::c_uint
                == OP_TAILCALL as ::core::ffi::c_int as ::core::ffi::c_uint
        {
            (*ci).callstatus = ((*ci).callstatus as ::core::ffi::c_int
                | (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int)
                as lu_byte;
            hook = 4 as ::core::ffi::c_int;
        }
        luaD_hook(L, hook, -(1 as ::core::ffi::c_int));
        (*ci).u.l.savedpc = (*ci).u.l.savedpc.offset(-1);
    }
}
unsafe extern "C" fn adjust_varargs(
    mut L: *mut lua_State,
    mut p: *mut Proto,
    mut actual: ::core::ffi::c_int,
) -> StkId {
    unsafe {
        let mut i: ::core::ffi::c_int = 0;
        let mut nfixargs: ::core::ffi::c_int = (*p).numparams as ::core::ffi::c_int;
        let mut base: StkId = ::core::ptr::null_mut::<TValue>();
        let mut fixed: StkId = ::core::ptr::null_mut::<TValue>();
        debug_assert!(actual >= nfixargs);
        fixed = (*L).top.offset(-(actual as isize));
        base = (*L).top;
        i = 0 as ::core::ffi::c_int;
        while i < nfixargs {
            let mut io2: *const TValue = fixed.offset(i as isize) as *const TValue;
            let c2rust_fresh6 = (*L).top;
            (*L).top = (*L).top.offset(1);
            let mut io1: *mut TValue = c2rust_fresh6;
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
            (*fixed.offset(i as isize)).tt_ = 0 as ::core::ffi::c_int;
            i += 1;
        }
        return base;
    }
}
unsafe extern "C" fn tryfuncTM(mut L: *mut lua_State, mut func: StkId) -> StkId {
    unsafe {
        let mut tm: *const TValue = luaT_gettmbyobj(L, func as *const TValue, TM_CALL);
        let mut p: StkId = ::core::ptr::null_mut::<TValue>();
        let mut funcr: ptrdiff_t = (func as *mut ::core::ffi::c_char)
            .offset_from((*L).stack as *mut ::core::ffi::c_char)
            as ptrdiff_t;
        if !((*tm).tt_ & 0xf as ::core::ffi::c_int == 6 as ::core::ffi::c_int) {
            luaG_typeerror(
                L,
                func as *const TValue,
                b"call\0".as_ptr() as *const ::core::ffi::c_char,
            );
        }
        p = (*L).top;
        while p > func {
            let mut io2: *const TValue = p.offset(-(1 as ::core::ffi::c_int as isize)) as *const TValue;
            let mut io1: *mut TValue = p as *mut TValue;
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
            p = p.offset(-1);
        }
        (*L).top = (*L).top.offset(1);
        if (*L).stack_last.offset_from((*L).top) as ::core::ffi::c_long <= 0 as ::core::ffi::c_long {
            luaD_growstack(L, 0 as ::core::ffi::c_int);
        }
        func = ((*L).stack as *mut ::core::ffi::c_char).offset(funcr as isize) as *mut TValue as StkId;
        let mut io2_0: *const TValue = tm;
        let mut io1_0: *mut TValue = func as *mut TValue;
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
        return func;
    }
}
#[no_mangle]
pub unsafe extern "C" fn luaD_precall(
    mut L: *mut lua_State,
    mut func: StkId,
    mut nresults: ::core::ffi::c_int,
) -> ::core::ffi::c_int {
    unsafe {
        let mut f: lua_CFunction = None;
        let mut ci: *mut CallInfo = ::core::ptr::null_mut::<CallInfo>();
        let mut n: ::core::ffi::c_int = 0;
        let mut funcr: ptrdiff_t = (func as *mut ::core::ffi::c_char)
            .offset_from((*L).stack as *mut ::core::ffi::c_char)
            as ptrdiff_t;
        if luaF_hasopenupval_at_or_above(L, func) != 0 {
            crate::ldebug::luaG_runerror(
                L,
                b"bytecode error, cannot call stack level with open upval at that level or above\0".as_ptr()
                    as *const ::core::ffi::c_char,
                &[],
            );
        }
        match (*func).tt_ & 0x3f as ::core::ffi::c_int {
            22 => {
                debug_assert!(
                    (*func).tt_
                        == 6 as ::core::ffi::c_int | (1 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int
                );
                f = (*func).value_.f;
            }
            38 => {
                debug_assert!(
                    (*func).tt_
                        == 6 as ::core::ffi::c_int
                            | (2 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int
                            | (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int
                );
                f = (*&raw mut (*(*func).value_.gc).cl.c).f;
            }
            6 => {
                let mut base: StkId = ::core::ptr::null_mut::<TValue>();
                debug_assert!(
                    (*func).tt_
                        == 6 as ::core::ffi::c_int
                            | (0 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int
                            | (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int
                );
                let mut p: *mut Proto = (*&raw mut (*(*func).value_.gc).cl.l).p as *mut Proto;
                if (*L).stack_last.offset_from((*L).top) as ::core::ffi::c_long
                    <= (*p).maxstacksize as ::core::ffi::c_long
                {
                    luaD_growstack(L, (*p).maxstacksize as ::core::ffi::c_int);
                }
                func =
                    ((*L).stack as *mut ::core::ffi::c_char).offset(funcr as isize) as *mut TValue as StkId;
                n = (*L).top.offset_from(func) as ::core::ffi::c_long as ::core::ffi::c_int
                    - 1 as ::core::ffi::c_int;
                while n < (*p).numparams as ::core::ffi::c_int {
                    let c2rust_fresh5 = (*L).top;
                    (*L).top = (*L).top.offset(1);
                    (*c2rust_fresh5).tt_ = 0 as ::core::ffi::c_int;
                    n += 1;
                }
                base = if (*p).is_vararg == 0 {
                    func.offset(1 as ::core::ffi::c_int as isize)
                } else {
                    adjust_varargs(L, p, n)
                };
                (*L).ci = (if !(*(*L).ci).next.is_null() {
                    (*(*L).ci).next
                } else {
                    luaE_extendCI(L) as *mut CallInfo
                }) as *mut CallInfo;
                ci = (*L).ci;
                (*ci).nresults = nresults as ::core::ffi::c_short;
                (*ci).func = func;
                (*ci).u.l.base = base;
                (*ci).top = base.offset((*p).maxstacksize as ::core::ffi::c_int as isize);
                debug_assert!((*ci).top <= (*L).stack_last);
                (*ci).u.l.savedpc = (*p).code;
                (*ci).callstatus = ((1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int) as lu_byte;
                (*L).top = (*ci).top;
                if (*L).hookmask as ::core::ffi::c_int & (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int
                    != 0
                {
                    callhook(L, ci);
                }
                return 0 as ::core::ffi::c_int;
            }
            _ => {
                func = tryfuncTM(L, func);
                return luaD_precall(L, func, nresults);
            }
        }
        if (*L).stack_last.offset_from((*L).top) as ::core::ffi::c_long <= 20 as ::core::ffi::c_long {
            luaD_growstack(L, 20 as ::core::ffi::c_int);
        }
        (*L).ci = (if !(*(*L).ci).next.is_null() {
            (*(*L).ci).next
        } else {
            luaE_extendCI(L) as *mut CallInfo
        }) as *mut CallInfo;
        ci = (*L).ci;
        (*ci).nresults = nresults as ::core::ffi::c_short;
        (*ci).func = ((*L).stack as *mut ::core::ffi::c_char).offset(funcr as isize) as *mut TValue as StkId;
        (*ci).top = (*L).top.offset(20 as ::core::ffi::c_int as isize);
        debug_assert!((*ci).top <= (*L).stack_last);
        (*ci).callstatus = 0 as lu_byte;
        if (*L).hookmask as ::core::ffi::c_int & (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int != 0 {
            luaD_hook(L, 0 as ::core::ffi::c_int, -(1 as ::core::ffi::c_int));
        }
        n = Some(f.expect("non-null function pointer")).expect("non-null function pointer")(L);
        debug_assert!(
            (n as ::core::ffi::c_long) < (*L).top.offset_from((*(*L).ci).func) as ::core::ffi::c_long
        );
        luaD_poscall(L, (*L).top.offset(-(n as isize)));
        return 1 as ::core::ffi::c_int;
    }
}
#[no_mangle]
pub unsafe extern "C" fn luaD_poscall(mut L: *mut lua_State, mut firstResult: StkId) -> ::core::ffi::c_int {
    unsafe {
        let mut res: StkId = ::core::ptr::null_mut::<TValue>();
        let mut wanted: ::core::ffi::c_int = 0;
        let mut i: ::core::ffi::c_int = 0;
        let mut ci: *mut CallInfo = (*L).ci;
        if (*L).hookmask as ::core::ffi::c_int
            & ((1 as ::core::ffi::c_int) << 1 as ::core::ffi::c_int
                | (1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int)
            != 0
        {
            if (*L).hookmask as ::core::ffi::c_int & (1 as ::core::ffi::c_int) << 1 as ::core::ffi::c_int != 0
            {
                let mut fr: ptrdiff_t = (firstResult as *mut ::core::ffi::c_char)
                    .offset_from((*L).stack as *mut ::core::ffi::c_char)
                    as ptrdiff_t;
                luaD_hook(L, 1 as ::core::ffi::c_int, -(1 as ::core::ffi::c_int));
                firstResult =
                    ((*L).stack as *mut ::core::ffi::c_char).offset(fr as isize) as *mut TValue as StkId;
            }
            (*L).oldpc = (*(*ci).previous).u.l.savedpc;
        }
        res = (*ci).func;
        wanted = (*ci).nresults as ::core::ffi::c_int;
        ci = (*ci).previous as *mut CallInfo;
        (*L).ci = ci;
        i = wanted;
        while i != 0 as ::core::ffi::c_int && firstResult < (*L).top {
            let c2rust_fresh7 = firstResult;
            firstResult = firstResult.offset(1);
            let mut io2: *const TValue = c2rust_fresh7 as *const TValue;
            let c2rust_fresh8 = res;
            res = res.offset(1);
            let mut io1: *mut TValue = c2rust_fresh8;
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
            i -= 1;
        }
        loop {
            let c2rust_fresh9 = i;
            i = i - 1;
            if !(c2rust_fresh9 > 0 as ::core::ffi::c_int) {
                break;
            }
            let c2rust_fresh10 = res;
            res = res.offset(1);
            (*c2rust_fresh10).tt_ = 0 as ::core::ffi::c_int;
        }
        (*L).top = res;
        return wanted - -(1 as ::core::ffi::c_int);
    }
}
#[no_mangle]
pub unsafe extern "C" fn luaD_call(
    mut L: *mut lua_State,
    mut func: StkId,
    mut nResults: ::core::ffi::c_int,
    mut allowyield: ::core::ffi::c_int,
) {
    unsafe {
        (*L).nCcalls = (*L).nCcalls.wrapping_add(1);
        if (*L).nCcalls as ::core::ffi::c_int >= 200 as ::core::ffi::c_int {
            if (*L).nCcalls as ::core::ffi::c_int == 200 as ::core::ffi::c_int {
                crate::ldebug::luaG_runerror(
                    L,
                    b"C stack overflow\0".as_ptr() as *const ::core::ffi::c_char,
                    &[],
                );
            } else if (*L).nCcalls as ::core::ffi::c_int
                >= 200 as ::core::ffi::c_int + (200 as ::core::ffi::c_int >> 3 as ::core::ffi::c_int)
            {
                luaD_throw(L, 6 as ::core::ffi::c_int);
            }
        }
        if allowyield == 0 {
            (*L).nny = (*L).nny.wrapping_add(1);
        }
        if luaD_precall(L, func, nResults) == 0 {
            luaV_execute(L);
        }
        if allowyield == 0 {
            (*L).nny = (*L).nny.wrapping_sub(1);
        }
        (*L).nCcalls = (*L).nCcalls.wrapping_sub(1);
        if (*(*L).l_G).GCdebt > 0 as l_mem {
            luaC_step(L);
        }
    }
}
#[no_mangle]
pub unsafe extern "C" fn luaD_pcall(
    mut L: *mut lua_State,
    mut func: Pfunc,
    mut u: *mut ::core::ffi::c_void,
    mut old_top: ptrdiff_t,
    mut ef: ptrdiff_t,
) -> ::core::ffi::c_int {
    unsafe {
        let mut status: ::core::ffi::c_int = 0;
        let mut old_ci: *mut CallInfo = (*L).ci;
        let mut old_allowhooks: lu_byte = (*L).allowhook;
        let mut old_nny: ::core::ffi::c_ushort = (*L).nny;
        let mut old_errfunc: ptrdiff_t = (*L).errfunc;
        (*L).errfunc = ef;
        status = luaD_rawrunprotected(L, func, u);
        if status != 0 as ::core::ffi::c_int {
            let mut oldtop: StkId =
                ((*L).stack as *mut ::core::ffi::c_char).offset(old_top as isize) as StkId;
            luaF_close(L, oldtop);
            seterrorobj(L, status, oldtop);
            (*L).ci = old_ci;
            (*L).allowhook = old_allowhooks;
            (*L).nny = old_nny;
            luaD_shrinkstack(L);
        }
        (*L).errfunc = old_errfunc;
        return status;
    }
}
unsafe extern "C" fn checkmode(
    mut L: *mut lua_State,
    mut mode: *const ::core::ffi::c_char,
    mut x: *const ::core::ffi::c_char,
) {
    unsafe {
        if !mode.is_null()
            && strchr(
                mode,
                *x.offset(0 as ::core::ffi::c_int as isize) as ::core::ffi::c_int,
            )
            .is_null()
        {
            crate::lobject::luaO_pushfstring(
                L,
                b"attempt to load a %s chunk (mode is '%s')\0".as_ptr() as *const ::core::ffi::c_char,
                &[
                    crate::fmtargs::LuaFmtArg::Str(x as *const ::core::ffi::c_char),
                    crate::fmtargs::LuaFmtArg::Str(mode as *const ::core::ffi::c_char),
                ],
            );
            luaD_throw(L, 3 as ::core::ffi::c_int);
        }
    }
}
unsafe extern "C" fn f_parser(mut L: *mut lua_State, mut ud: *mut ::core::ffi::c_void) {
    unsafe {
        let mut i: ::core::ffi::c_int = 0;
        let mut cl: *mut Closure = ::core::ptr::null_mut::<Closure>();
        let mut p: *mut SParser = ud as *mut SParser;
        let c2rust_fresh0 = (*(*p).z).n;
        (*(*p).z).n = (*(*p).z).n.wrapping_sub(1);
        let mut c: ::core::ffi::c_int = if c2rust_fresh0 > 0 as size_t {
            let c2rust_fresh1 = (*(*p).z).p;
            (*(*p).z).p = (*(*p).z).p.offset(1);
            *c2rust_fresh1 as ::core::ffi::c_uchar as ::core::ffi::c_int
        } else {
            luaZ_fill((*p).z)
        };
        if c == ::core::mem::transmute::<[u8; 5], [::core::ffi::c_char; 5]>(*b"\x1BLua\0")
            [0 as ::core::ffi::c_int as usize] as ::core::ffi::c_int
        {
            checkmode(L, (*p).mode, b"binary\0".as_ptr() as *const ::core::ffi::c_char);
            cl = luaU_undump(L, (*p).z, &raw mut (*p).buff, (*p).name);
        } else {
            checkmode(L, (*p).mode, b"text\0".as_ptr() as *const ::core::ffi::c_char);
            cl = luaY_parser(L, (*p).z, &raw mut (*p).buff, &raw mut (*p).dyd, (*p).name, c);
        }
        debug_assert!((*cl).l.nupvalues as ::core::ffi::c_int == (*(*cl).l.p).sizeupvalues);
        i = 0 as ::core::ffi::c_int;
        while i < (*cl).l.nupvalues as ::core::ffi::c_int {
            let mut up: *mut UpVal = luaF_newupval(L);
            let ref mut c2rust_fresh2 = *(&raw mut (*cl).l.upvals as *mut *mut UpVal).offset(i as isize);
            *c2rust_fresh2 = up;
            if (*(up as *mut GCObject)).gch.marked as ::core::ffi::c_int
                & ((1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int
                    | (1 as ::core::ffi::c_int) << 1 as ::core::ffi::c_int)
                != 0
                && (*(cl as *mut GCObject)).gch.marked as ::core::ffi::c_int
                    & (1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int
                    != 0
            {
                luaC_barrier_(L, cl as *mut GCObject, up as *mut GCObject);
            }
            i += 1;
        }
    }
}
#[no_mangle]
pub unsafe extern "C" fn luaD_protectedparser(
    mut L: *mut lua_State,
    mut z: *mut ZIO,
    mut name: *const ::core::ffi::c_char,
    mut mode: *const ::core::ffi::c_char,
) -> ::core::ffi::c_int {
    unsafe {
        let mut p: SParser = SParser {
            z: ::core::ptr::null_mut::<ZIO>(),
            buff: Mbuffer {
                buffer: ::core::ptr::null_mut::<::core::ffi::c_char>(),
                n: 0,
                buffsize: 0,
            },
            dyd: Dyndata {
                actvar: DyndataActvar {
                    arr: ::core::ptr::null_mut::<Vardesc>(),
                    n: 0,
                    size: 0,
                },
                gt: Labellist {
                    arr: ::core::ptr::null_mut::<Labeldesc>(),
                    n: 0,
                    size: 0,
                },
                label: Labellist {
                    arr: ::core::ptr::null_mut::<Labeldesc>(),
                    n: 0,
                    size: 0,
                },
            },
            mode: ::core::ptr::null::<::core::ffi::c_char>(),
            name: ::core::ptr::null::<::core::ffi::c_char>(),
        };
        let mut status: ::core::ffi::c_int = 0;
        (*L).nny = (*L).nny.wrapping_add(1);
        p.z = z;
        p.name = name;
        p.mode = mode;
        p.dyd.actvar.arr = ::core::ptr::null_mut::<Vardesc>();
        p.dyd.actvar.size = 0 as ::core::ffi::c_int;
        p.dyd.gt.arr = ::core::ptr::null_mut::<Labeldesc>();
        p.dyd.gt.size = 0 as ::core::ffi::c_int;
        p.dyd.label.arr = ::core::ptr::null_mut::<Labeldesc>();
        p.dyd.label.size = 0 as ::core::ffi::c_int;
        p.buff.buffer = ::core::ptr::null_mut::<::core::ffi::c_char>();
        p.buff.buffsize = 0 as size_t;
        status = luaD_pcall(
            L,
            Some(f_parser as unsafe extern "C" fn(*mut lua_State, *mut ::core::ffi::c_void) -> ()),
            &raw mut p as *mut ::core::ffi::c_void,
            ((*L).top as *mut ::core::ffi::c_char).offset_from((*L).stack as *mut ::core::ffi::c_char)
                as ptrdiff_t,
            (*L).errfunc,
        );
        p.buff.buffer = (if (0 as ::core::ffi::c_int + 1 as ::core::ffi::c_int) as usize
            > (!(0 as ::core::ffi::c_int as size_t) as usize)
                .wrapping_sub(2 as usize)
                .wrapping_div(::core::mem::size_of::<::core::ffi::c_char>() as usize)
        {
            luaM_toobig(L)
        } else {
            luaM_realloc_(
                L,
                p.buff.buffer as *mut ::core::ffi::c_void,
                p.buff
                    .buffsize
                    .wrapping_mul(::core::mem::size_of::<::core::ffi::c_char>() as size_t),
                (0 as size_t).wrapping_mul(::core::mem::size_of::<::core::ffi::c_char>() as size_t),
            )
        }) as *mut ::core::ffi::c_char;
        p.buff.buffsize = 0 as size_t;
        if (0 as ::core::ffi::c_int + 1 as ::core::ffi::c_int) as usize
            > (!(0 as ::core::ffi::c_int as size_t) as usize)
                .wrapping_sub(2 as usize)
                .wrapping_div(::core::mem::size_of::<Vardesc>() as usize)
        {
            luaM_toobig(L);
        } else {
            luaM_realloc_(
                L,
                p.dyd.actvar.arr as *mut ::core::ffi::c_void,
                (p.dyd.actvar.size as size_t).wrapping_mul(::core::mem::size_of::<Vardesc>() as size_t),
                (0 as size_t).wrapping_mul(::core::mem::size_of::<Vardesc>() as size_t),
            );
        };
        if (0 as ::core::ffi::c_int + 1 as ::core::ffi::c_int) as usize
            > (!(0 as ::core::ffi::c_int as size_t) as usize)
                .wrapping_sub(2 as usize)
                .wrapping_div(::core::mem::size_of::<Labeldesc>() as usize)
        {
            luaM_toobig(L);
        } else {
            luaM_realloc_(
                L,
                p.dyd.gt.arr as *mut ::core::ffi::c_void,
                (p.dyd.gt.size as size_t).wrapping_mul(::core::mem::size_of::<Labeldesc>() as size_t),
                (0 as size_t).wrapping_mul(::core::mem::size_of::<Labeldesc>() as size_t),
            );
        };
        if (0 as ::core::ffi::c_int + 1 as ::core::ffi::c_int) as usize
            > (!(0 as ::core::ffi::c_int as size_t) as usize)
                .wrapping_sub(2 as usize)
                .wrapping_div(::core::mem::size_of::<Labeldesc>() as usize)
        {
            luaM_toobig(L);
        } else {
            luaM_realloc_(
                L,
                p.dyd.label.arr as *mut ::core::ffi::c_void,
                (p.dyd.label.size as size_t).wrapping_mul(::core::mem::size_of::<Labeldesc>() as size_t),
                (0 as size_t).wrapping_mul(::core::mem::size_of::<Labeldesc>() as size_t),
            );
        };
        (*L).nny = (*L).nny.wrapping_sub(1);
        return status;
    }
}
