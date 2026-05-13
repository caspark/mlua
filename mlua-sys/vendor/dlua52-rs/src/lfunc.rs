use crate::ffi::lua_core::{
    luaC_checkupvalcolor, luaC_newobj, luaM_realloc_, luaM_toobig, lua_linkgcobject, lua_unlinkgcobject,
};
pub use crate::ldo::{
    global_State, l_mem, lu_byte, lu_int32, lu_mem, lua_Alloc, lua_CFunction, lua_Debug, lua_Hook,
    lua_Number, lua_State, lua_TValue, lua_longjmp, ptrdiff_t, size_t, stringtable, CClosure, CallInfo,
    CallInfoC, CallInfoLua, CallInfoUnion, Closure, GCObject, GCheader, Instruction, LClosure, L_Umaxalign,
    LocVar, Mbuffer, Node, Proto, StkId, TKey, TKeyNodeKey, TString, TStringHeader, TValue, Table, Udata,
    UdataHeader, UpVal, UpValOpen, UpValUnion, Upvaldesc, Value,
};
#[no_mangle]
pub unsafe extern "C" fn luaF_newCclosure(mut L: *mut lua_State, mut n: ::core::ffi::c_int) -> *mut Closure {
    unsafe {
        let mut c: *mut Closure = &raw mut (*(luaC_newobj
            as unsafe extern "C" fn(
                *mut lua_State,
                ::core::ffi::c_int,
                size_t,
                *mut *mut GCObject,
                ::core::ffi::c_int,
            ) -> *mut GCObject)(
            L,
            6 as ::core::ffi::c_int | (2 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int,
            (::core::mem::size_of::<CClosure>() as ::core::ffi::c_int
                + (::core::mem::size_of::<TValue>() as usize)
                    .wrapping_mul((n - 1 as ::core::ffi::c_int) as usize)
                    as ::core::ffi::c_int) as size_t,
            ::core::ptr::null_mut::<*mut GCObject>(),
            0 as ::core::ffi::c_int,
        ))
        .cl;
        (*c).c.nupvalues = n as lu_byte;
        return c;
    }
}
#[no_mangle]
pub unsafe extern "C" fn luaF_newLclosure(mut L: *mut lua_State, mut n: ::core::ffi::c_int) -> *mut Closure {
    unsafe {
        let mut c: *mut Closure = &raw mut (*(luaC_newobj
            as unsafe extern "C" fn(
                *mut lua_State,
                ::core::ffi::c_int,
                size_t,
                *mut *mut GCObject,
                ::core::ffi::c_int,
            ) -> *mut GCObject)(
            L,
            6 as ::core::ffi::c_int | (0 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int,
            (::core::mem::size_of::<LClosure>() as ::core::ffi::c_int
                + (::core::mem::size_of::<*mut TValue>() as usize)
                    .wrapping_mul((n - 1 as ::core::ffi::c_int) as usize)
                    as ::core::ffi::c_int) as size_t,
            ::core::ptr::null_mut::<*mut GCObject>(),
            0 as ::core::ffi::c_int,
        ))
        .cl;
        (*c).l.p = ::core::ptr::null_mut::<Proto>();
        (*c).l.nupvalues = n as lu_byte;
        loop {
            let c2rust_fresh0 = n;
            n = n - 1;
            if !(c2rust_fresh0 != 0) {
                break;
            }
            let ref mut c2rust_fresh1 = *(&raw mut (*c).l.upvals as *mut *mut UpVal).offset(n as isize);
            *c2rust_fresh1 = ::core::ptr::null_mut::<UpVal>();
        }
        return c;
    }
}
#[no_mangle]
pub unsafe extern "C" fn luaF_newupval(mut L: *mut lua_State) -> *mut UpVal {
    unsafe {
        let mut uv: *mut UpVal = &raw mut (*(luaC_newobj
            as unsafe extern "C" fn(
                *mut lua_State,
                ::core::ffi::c_int,
                size_t,
                *mut *mut GCObject,
                ::core::ffi::c_int,
            ) -> *mut GCObject)(
            L,
            9 as ::core::ffi::c_int + 1 as ::core::ffi::c_int,
            ::core::mem::size_of::<UpVal>() as size_t,
            ::core::ptr::null_mut::<*mut GCObject>(),
            0 as ::core::ffi::c_int,
        ))
        .uv;
        (*uv).v = &raw mut (*uv).u.value;
        (*(*uv).v).tt_ = 0 as ::core::ffi::c_int;
        return uv;
    }
}
#[no_mangle]
pub unsafe extern "C" fn luaF_hasopenupval_at_or_above(
    mut L: *mut lua_State,
    mut level: StkId,
) -> ::core::ffi::c_int {
    unsafe {
        return (!(*L).openupval.is_null() && {
            debug_assert!(
                (*(*L).openupval).gch.tt as ::core::ffi::c_int
                    == 9 as ::core::ffi::c_int + 1 as ::core::ffi::c_int
            );
            (*&raw mut (*(*L).openupval).uv).v >= level
        }) as ::core::ffi::c_int;
    }
}
#[no_mangle]
pub unsafe extern "C" fn luaF_findupval(mut L: *mut lua_State, mut level: StkId) -> *mut UpVal {
    unsafe {
        let mut g: *mut global_State = (*L).l_G;
        let mut pp: *mut *mut GCObject = &raw mut (*L).openupval;
        let mut p: *mut UpVal = ::core::ptr::null_mut::<UpVal>();
        let mut uv: *mut UpVal = ::core::ptr::null_mut::<UpVal>();
        while !(*pp).is_null() && {
            debug_assert!(
                (**pp).gch.tt as ::core::ffi::c_int == 9 as ::core::ffi::c_int + 1 as ::core::ffi::c_int
            );
            p = &raw mut (**pp).uv as *mut UpVal;
            (*p).v >= level
        } {
            let mut o: *mut GCObject = p as *mut GCObject;
            debug_assert!((*p).v != &raw mut (*p).u.value);
            if (*p).v == level {
                if ((*o).gch.marked as ::core::ffi::c_int
                    ^ ((1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int
                        | (1 as ::core::ffi::c_int) << 1 as ::core::ffi::c_int))
                    & ((*g).currentwhite as ::core::ffi::c_int
                        ^ ((1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int
                            | (1 as ::core::ffi::c_int) << 1 as ::core::ffi::c_int))
                    == 0
                {
                    (*o).gch.marked = ((*o).gch.marked as ::core::ffi::c_int
                        ^ ((1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int
                            | (1 as ::core::ffi::c_int) << 1 as ::core::ffi::c_int))
                        as lu_byte;
                }
                return p;
            }
            (*o).gch.marked = ((*o).gch.marked as ::core::ffi::c_int
                & !((1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int) as lu_byte as ::core::ffi::c_int)
                as lu_byte;
            pp = &raw mut (*p).next;
        }
        uv = &raw mut (*(luaC_newobj
            as unsafe extern "C" fn(
                *mut lua_State,
                ::core::ffi::c_int,
                size_t,
                *mut *mut GCObject,
                ::core::ffi::c_int,
            ) -> *mut GCObject)(
            L,
            9 as ::core::ffi::c_int + 1 as ::core::ffi::c_int,
            ::core::mem::size_of::<UpVal>() as size_t,
            pp,
            0 as ::core::ffi::c_int,
        ))
        .uv as *mut UpVal;
        (*uv).v = level as *mut TValue;
        (*uv).u.l.prev = &raw mut (*g).uvhead as *mut UpVal;
        (*uv).u.l.next = (*g).uvhead.u.l.next;
        (*(*uv).u.l.next).u.l.prev = uv as *mut UpVal;
        (*g).uvhead.u.l.next = uv as *mut UpVal;
        debug_assert!((*(*uv).u.l.next).u.l.prev == uv && (*(*uv).u.l.prev).u.l.next == uv);
        return uv;
    }
}
unsafe extern "C" fn unlinkupval(mut uv: *mut UpVal) {
    unsafe {
        debug_assert!((*(*uv).u.l.next).u.l.prev == uv && (*(*uv).u.l.prev).u.l.next == uv);
        (*(*uv).u.l.next).u.l.prev = (*uv).u.l.prev;
        (*(*uv).u.l.prev).u.l.next = (*uv).u.l.next;
    }
}
#[no_mangle]
pub unsafe extern "C" fn luaF_freeupval(mut L: *mut lua_State, mut uv: *mut UpVal) {
    unsafe {
        if (*uv).v != &raw mut (*uv).u.value {
            unlinkupval(uv);
        }
        luaM_realloc_(
            L,
            uv as *mut ::core::ffi::c_void,
            ::core::mem::size_of::<UpVal>() as size_t,
            0 as size_t,
        );
    }
}
#[no_mangle]
pub unsafe extern "C" fn luaF_close(mut L: *mut lua_State, mut level: StkId) {
    unsafe {
        let mut uv: *mut UpVal = ::core::ptr::null_mut::<UpVal>();
        let mut g: *mut global_State = (*L).l_G;
        while !(*L).openupval.is_null() && {
            debug_assert!(
                (*(*L).openupval).gch.tt as ::core::ffi::c_int
                    == 9 as ::core::ffi::c_int + 1 as ::core::ffi::c_int
            );
            uv = &raw mut (*(*L).openupval).uv as *mut UpVal;
            (*uv).v >= level
        } {
            let mut o: *mut GCObject = uv as *mut GCObject;
            debug_assert!(
                (*o).gch.marked as ::core::ffi::c_int & (1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int
                    == 0
                    && (*uv).v != &raw mut (*uv).u.value
            );
            lua_unlinkgcobject(&raw mut (*L).openupval, o);
            if ((*o).gch.marked as ::core::ffi::c_int
                ^ ((1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int
                    | (1 as ::core::ffi::c_int) << 1 as ::core::ffi::c_int))
                & ((*g).currentwhite as ::core::ffi::c_int
                    ^ ((1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int
                        | (1 as ::core::ffi::c_int) << 1 as ::core::ffi::c_int))
                == 0
            {
                luaF_freeupval(L, uv);
            } else {
                unlinkupval(uv);
                let mut io2: *const TValue = (*uv).v;
                let mut io1: *mut TValue = &raw mut (*uv).u.value;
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
                (*uv).v = &raw mut (*uv).u.value;
                lua_linkgcobject(&raw mut (*g).allgc, o);
                luaC_checkupvalcolor(g, uv);
            }
        }
    }
}
#[no_mangle]
pub unsafe extern "C" fn luaF_newproto(mut L: *mut lua_State) -> *mut Proto {
    unsafe {
        let mut f: *mut Proto = &raw mut (*(luaC_newobj
            as unsafe extern "C" fn(
                *mut lua_State,
                ::core::ffi::c_int,
                size_t,
                *mut *mut GCObject,
                ::core::ffi::c_int,
            ) -> *mut GCObject)(
            L,
            9 as ::core::ffi::c_int,
            ::core::mem::size_of::<Proto>() as size_t,
            ::core::ptr::null_mut::<*mut GCObject>(),
            0 as ::core::ffi::c_int,
        ))
        .p;
        (*f).k = ::core::ptr::null_mut::<TValue>();
        (*f).sizek = 0 as ::core::ffi::c_int;
        (*f).p = ::core::ptr::null_mut::<*mut Proto>();
        (*f).sizep = 0 as ::core::ffi::c_int;
        (*f).code = ::core::ptr::null_mut::<Instruction>();
        (*f).cache = ::core::ptr::null_mut::<Closure>();
        (*f).sizecode = 0 as ::core::ffi::c_int;
        (*f).lineinfo = ::core::ptr::null_mut::<::core::ffi::c_int>();
        (*f).sizelineinfo = 0 as ::core::ffi::c_int;
        (*f).upvalues = ::core::ptr::null_mut::<Upvaldesc>();
        (*f).sizeupvalues = 0 as ::core::ffi::c_int;
        (*f).numparams = 0 as lu_byte;
        (*f).is_vararg = 0 as lu_byte;
        (*f).maxstacksize = 0 as lu_byte;
        (*f).locvars = ::core::ptr::null_mut::<LocVar>();
        (*f).sizelocvars = 0 as ::core::ffi::c_int;
        (*f).linedefined = 0 as ::core::ffi::c_int;
        (*f).lastlinedefined = 0 as ::core::ffi::c_int;
        (*f).source = ::core::ptr::null_mut::<TString>();
        return f;
    }
}
#[no_mangle]
pub unsafe extern "C" fn luaF_freeproto(mut L: *mut lua_State, mut f: *mut Proto) {
    unsafe {
        if (0 as ::core::ffi::c_int + 1 as ::core::ffi::c_int) as usize
            > (!(0 as ::core::ffi::c_int as size_t) as usize)
                .wrapping_sub(2 as usize)
                .wrapping_div(::core::mem::size_of::<Instruction>() as usize)
        {
            luaM_toobig(L);
        } else {
            luaM_realloc_(
                L,
                (*f).code as *mut ::core::ffi::c_void,
                ((*f).sizecode as size_t).wrapping_mul(::core::mem::size_of::<Instruction>() as size_t),
                (0 as size_t).wrapping_mul(::core::mem::size_of::<Instruction>() as size_t),
            );
        };
        if (0 as ::core::ffi::c_int + 1 as ::core::ffi::c_int) as usize
            > (!(0 as ::core::ffi::c_int as size_t) as usize)
                .wrapping_sub(2 as usize)
                .wrapping_div(::core::mem::size_of::<*mut Proto>() as usize)
        {
            luaM_toobig(L);
        } else {
            luaM_realloc_(
                L,
                (*f).p as *mut ::core::ffi::c_void,
                ((*f).sizep as size_t).wrapping_mul(::core::mem::size_of::<*mut Proto>() as size_t),
                (0 as size_t).wrapping_mul(::core::mem::size_of::<*mut Proto>() as size_t),
            );
        };
        if (0 as ::core::ffi::c_int + 1 as ::core::ffi::c_int) as usize
            > (!(0 as ::core::ffi::c_int as size_t) as usize)
                .wrapping_sub(2 as usize)
                .wrapping_div(::core::mem::size_of::<TValue>() as usize)
        {
            luaM_toobig(L);
        } else {
            luaM_realloc_(
                L,
                (*f).k as *mut ::core::ffi::c_void,
                ((*f).sizek as size_t).wrapping_mul(::core::mem::size_of::<TValue>() as size_t),
                (0 as size_t).wrapping_mul(::core::mem::size_of::<TValue>() as size_t),
            );
        };
        if (0 as ::core::ffi::c_int + 1 as ::core::ffi::c_int) as usize
            > (!(0 as ::core::ffi::c_int as size_t) as usize)
                .wrapping_sub(2 as usize)
                .wrapping_div(::core::mem::size_of::<::core::ffi::c_int>() as usize)
        {
            luaM_toobig(L);
        } else {
            luaM_realloc_(
                L,
                (*f).lineinfo as *mut ::core::ffi::c_void,
                ((*f).sizelineinfo as size_t)
                    .wrapping_mul(::core::mem::size_of::<::core::ffi::c_int>() as size_t),
                (0 as size_t).wrapping_mul(::core::mem::size_of::<::core::ffi::c_int>() as size_t),
            );
        };
        if (0 as ::core::ffi::c_int + 1 as ::core::ffi::c_int) as usize
            > (!(0 as ::core::ffi::c_int as size_t) as usize)
                .wrapping_sub(2 as usize)
                .wrapping_div(::core::mem::size_of::<LocVar>() as usize)
        {
            luaM_toobig(L);
        } else {
            luaM_realloc_(
                L,
                (*f).locvars as *mut ::core::ffi::c_void,
                ((*f).sizelocvars as size_t).wrapping_mul(::core::mem::size_of::<LocVar>() as size_t),
                (0 as size_t).wrapping_mul(::core::mem::size_of::<LocVar>() as size_t),
            );
        };
        if (0 as ::core::ffi::c_int + 1 as ::core::ffi::c_int) as usize
            > (!(0 as ::core::ffi::c_int as size_t) as usize)
                .wrapping_sub(2 as usize)
                .wrapping_div(::core::mem::size_of::<Upvaldesc>() as usize)
        {
            luaM_toobig(L);
        } else {
            luaM_realloc_(
                L,
                (*f).upvalues as *mut ::core::ffi::c_void,
                ((*f).sizeupvalues as size_t).wrapping_mul(::core::mem::size_of::<Upvaldesc>() as size_t),
                (0 as size_t).wrapping_mul(::core::mem::size_of::<Upvaldesc>() as size_t),
            );
        };
        luaM_realloc_(
            L,
            f as *mut ::core::ffi::c_void,
            ::core::mem::size_of::<Proto>() as size_t,
            0 as size_t,
        );
    }
}
#[no_mangle]
pub unsafe extern "C" fn luaF_getlocalname(
    mut f: *const Proto,
    mut local_number: ::core::ffi::c_int,
    mut pc: ::core::ffi::c_int,
) -> *const ::core::ffi::c_char {
    unsafe {
        let mut i: ::core::ffi::c_int = 0;
        i = 0 as ::core::ffi::c_int;
        while i < (*f).sizelocvars && (*(*f).locvars.offset(i as isize)).startpc <= pc {
            if pc < (*(*f).locvars.offset(i as isize)).endpc {
                local_number -= 1;
                if local_number == 0 as ::core::ffi::c_int {
                    return (*(*f).locvars.offset(i as isize))
                        .varname
                        .offset(1 as ::core::ffi::c_int as isize)
                        as *const ::core::ffi::c_char;
                }
            }
            i += 1;
        }
        return ::core::ptr::null::<::core::ffi::c_char>();
    }
}
