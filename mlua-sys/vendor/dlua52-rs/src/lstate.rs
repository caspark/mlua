use crate::ffi::c::abort;
use crate::ffi::lua_api::lua_version;
use crate::ffi::lua_core::{
    luaC_freeallobjects, luaC_newobj, luaC_step, luaD_rawrunprotected, luaF_close, luaH_new, luaH_resize,
    luaH_setint, luaM_realloc_, luaM_toobig, luaS_newlstr, luaS_resize, luaT_init, luaX_init,
};
pub use crate::ldo::{
    global_State, l_mem, lu_byte, lu_int32, lu_mem, lua_Alloc, lua_CFunction, lua_Debug, lua_Hook,
    lua_Number, lua_State, lua_TValue, lua_longjmp, ptrdiff_t, size_t, stringtable, CClosure, CallInfo,
    CallInfoC, CallInfoLua, CallInfoUnion, Closure, GCObject, GCheader, Instruction, LClosure, L_Umaxalign,
    LocVar, Mbuffer, Node, Pfunc, Proto, StkId, TKey, TKeyNodeKey, TString, TStringHeader, TValue, Table,
    Udata, UdataHeader, UpVal, UpValOpen, UpValUnion, Upvaldesc, Value,
};
#[derive(Copy, Clone)]
#[repr(C)]
pub struct LG {
    pub l: LX,
    pub g: global_State,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct LX {
    pub l: lua_State,
}
pub type time_t = __time_t;
pub type __time_t = ::core::ffi::c_long;
extern "C" fn makeseed(mut _L: *mut lua_State) -> ::core::ffi::c_uint {
    0x12345678 as ::core::ffi::c_uint
}
static mut lua_user_trace_handler: Option<unsafe extern "C" fn(*const ::core::ffi::c_char) -> ()> = None;
#[no_mangle]
pub unsafe extern "C" fn luaE_setdebt(mut g: *mut global_State, mut debt: l_mem) {
    unsafe {
        (*g).totalbytes = (*g).totalbytes.wrapping_sub((debt - (*g).GCdebt) as lu_mem);
        (*g).GCdebt = debt;
    }
}
#[no_mangle]
pub unsafe extern "C" fn luaE_extendCI(mut L: *mut lua_State) -> *mut CallInfo {
    unsafe {
        let mut ci: *mut CallInfo = luaM_realloc_(
            L,
            ::core::ptr::null_mut::<::core::ffi::c_void>(),
            0 as size_t,
            ::core::mem::size_of::<CallInfo>() as size_t,
        ) as *mut CallInfo;
        debug_assert!((*(*L).ci).next.is_null());
        (*(*L).ci).next = ci as *mut CallInfo;
        (*ci).previous = (*L).ci as *mut CallInfo;
        (*ci).next = ::core::ptr::null_mut::<CallInfo>();
        return ci;
    }
}
#[no_mangle]
pub unsafe extern "C" fn luaE_freeCI(mut L: *mut lua_State) {
    unsafe {
        let mut ci: *mut CallInfo = (*L).ci;
        let mut next: *mut CallInfo = (*ci).next as *mut CallInfo;
        (*ci).next = ::core::ptr::null_mut::<CallInfo>();
        loop {
            ci = next;
            if ci.is_null() {
                break;
            }
            next = (*ci).next as *mut CallInfo;
            luaM_realloc_(
                L,
                ci as *mut ::core::ffi::c_void,
                ::core::mem::size_of::<CallInfo>() as size_t,
                0 as size_t,
            );
        }
    }
}
unsafe extern "C" fn stack_init(mut L1: *mut lua_State, mut L: *mut lua_State) {
    unsafe {
        let mut i: ::core::ffi::c_int = 0;
        let mut ci: *mut CallInfo = ::core::ptr::null_mut::<CallInfo>();
        (*L1).stack = (if (2 as ::core::ffi::c_int * 20 as ::core::ffi::c_int + 1 as ::core::ffi::c_int)
            as usize
            > (!(0 as ::core::ffi::c_int as size_t) as usize)
                .wrapping_sub(2 as usize)
                .wrapping_div(::core::mem::size_of::<TValue>() as usize)
        {
            luaM_toobig(L)
        } else {
            luaM_realloc_(
                L,
                ::core::ptr::null_mut::<::core::ffi::c_void>(),
                (0 as size_t).wrapping_mul(::core::mem::size_of::<TValue>() as size_t),
                ((2 as ::core::ffi::c_int * 20 as ::core::ffi::c_int) as size_t)
                    .wrapping_mul(::core::mem::size_of::<TValue>() as size_t),
            )
        }) as *mut TValue as StkId;
        (*L1).stacksize = 2 as ::core::ffi::c_int * 20 as ::core::ffi::c_int;
        i = 0 as ::core::ffi::c_int;
        while i < 2 as ::core::ffi::c_int * 20 as ::core::ffi::c_int {
            (*(*L1).stack.offset(i as isize)).tt_ = 0 as ::core::ffi::c_int;
            i += 1;
        }
        (*L1).top = (*L1).stack;
        (*L1).stack_last = (*L1)
            .stack
            .offset((*L1).stacksize as isize)
            .offset(-(5 as ::core::ffi::c_int as isize));
        ci = &raw mut (*L1).base_ci;
        (*ci).previous = ::core::ptr::null_mut::<CallInfo>();
        (*ci).next = (*ci).previous;
        (*ci).callstatus = 0 as lu_byte;
        (*ci).func = (*L1).top;
        let c2rust_fresh0 = (*L1).top;
        (*L1).top = (*L1).top.offset(1);
        (*c2rust_fresh0).tt_ = 0 as ::core::ffi::c_int;
        (*ci).top = (*L1).top.offset(20 as ::core::ffi::c_int as isize);
        (*L1).ci = ci;
    }
}
unsafe extern "C" fn freestack(mut L: *mut lua_State) {
    unsafe {
        if (*L).stack.is_null() {
            return;
        }
        (*L).ci = &raw mut (*L).base_ci;
        luaE_freeCI(L);
        if (0 as ::core::ffi::c_int + 1 as ::core::ffi::c_int) as usize
            > (!(0 as ::core::ffi::c_int as size_t) as usize)
                .wrapping_sub(2 as usize)
                .wrapping_div(::core::mem::size_of::<TValue>() as usize)
        {
            luaM_toobig(L);
        } else {
            luaM_realloc_(
                L,
                (*L).stack as *mut ::core::ffi::c_void,
                ((*L).stacksize as size_t).wrapping_mul(::core::mem::size_of::<TValue>() as size_t),
                (0 as size_t).wrapping_mul(::core::mem::size_of::<TValue>() as size_t),
            );
        };
    }
}
unsafe extern "C" fn init_registry(mut L: *mut lua_State, mut g: *mut global_State) {
    unsafe {
        let mut mt: TValue = lua_TValue {
            value_: Value {
                gc: ::core::ptr::null_mut::<GCObject>(),
            },
            tt_: 0,
        };
        let mut registry: *mut Table = luaH_new(L);
        let mut io: *mut TValue = &raw mut (*g).l_registry;
        (*io).value_.gc = registry as *mut GCObject;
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
        luaH_resize(L, registry, 2 as ::core::ffi::c_int, 0 as ::core::ffi::c_int);
        let mut io_0: *mut TValue = &raw mut mt;
        (*io_0).value_.gc = L as *mut GCObject;
        (*io_0).tt_ = 8 as ::core::ffi::c_int | (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int;
        if !((*io_0).tt_ & (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int == 0 || {
            debug_assert!((*io_0).tt_ & (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int != 0);
            (*io_0).tt_ & 0x3f as ::core::ffi::c_int == (*(*io_0).value_.gc).gch.tt as ::core::ffi::c_int && {
                debug_assert!((*io_0).tt_ & (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int != 0);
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
        luaH_setint(L, registry, 1 as ::core::ffi::c_int, &raw mut mt);
        let mut io_1: *mut TValue = &raw mut mt;
        (*io_1).value_.gc = luaH_new(L) as *mut GCObject;
        (*io_1).tt_ = 5 as ::core::ffi::c_int | (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int;
        if !((*io_1).tt_ & (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int == 0 || {
            debug_assert!((*io_1).tt_ & (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int != 0);
            (*io_1).tt_ & 0x3f as ::core::ffi::c_int == (*(*io_1).value_.gc).gch.tt as ::core::ffi::c_int && {
                debug_assert!((*io_1).tt_ & (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int != 0);
                ((*(*io_1).value_.gc).gch.marked as ::core::ffi::c_int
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
        luaH_setint(L, registry, 2 as ::core::ffi::c_int, &raw mut mt);
    }
}
unsafe extern "C" fn f_luaopen(mut L: *mut lua_State, _ud: *mut ::core::ffi::c_void) {
    unsafe {
        let mut g: *mut global_State = (*L).l_G;
        stack_init(L, L);
        init_registry(L, g);
        luaS_resize(L, 32 as ::core::ffi::c_int);
        luaT_init(L);
        luaX_init(L);
        (*g).memerrmsg = luaS_newlstr(
            L,
            b"not enough memory\0".as_ptr() as *const ::core::ffi::c_char,
            (::core::mem::size_of::<[::core::ffi::c_char; 18]>() as size_t)
                .wrapping_div(::core::mem::size_of::<::core::ffi::c_char>() as size_t)
                .wrapping_sub(1 as size_t),
        );
        (*(*g).memerrmsg).tsv.marked = ((*(*g).memerrmsg).tsv.marked as ::core::ffi::c_int
            | (1 as ::core::ffi::c_int) << 5 as ::core::ffi::c_int)
            as lu_byte;
        (*g).gcrunning = 1 as lu_byte;
    }
}
unsafe extern "C" fn preinit_state(mut L: *mut lua_State, mut g: *mut global_State) {
    unsafe {
        (*L).l_G = g;
        (*L).stack = ::core::ptr::null_mut::<TValue>();
        (*L).ci = ::core::ptr::null_mut::<CallInfo>();
        (*L).stacksize = 0 as ::core::ffi::c_int;
        (*L).errorJmp = ::core::ptr::null_mut::<lua_longjmp>();
        (*L).nCcalls = 0 as ::core::ffi::c_ushort;
        (*L).hook = None;
        (*L).hookmask = 0 as lu_byte;
        (*L).basehookcount = 0 as ::core::ffi::c_int;
        (*L).allowhook = 1 as lu_byte;
        (*L).hookcount = (*L).basehookcount;
        (*L).openupval = ::core::ptr::null_mut::<GCObject>();
        (*L).nny = 1 as ::core::ffi::c_ushort;
        (*L).status = 0 as lu_byte;
        (*L).errfunc = 0 as ptrdiff_t;
        (*L).userData1 = ::core::ptr::null_mut::<::core::ffi::c_void>();
        (*L).userData2 = ::core::ptr::null_mut::<::core::ffi::c_void>();
    }
}
unsafe extern "C" fn close_state(mut L: *mut lua_State) {
    unsafe {
        let mut g: *mut global_State = (*L).l_G;
        luaF_close(L, (*L).stack);
        luaC_freeallobjects(L);
        if (0 as ::core::ffi::c_int + 1 as ::core::ffi::c_int) as usize
            > (!(0 as ::core::ffi::c_int as size_t) as usize)
                .wrapping_sub(2 as usize)
                .wrapping_div(::core::mem::size_of::<*mut GCObject>() as usize)
        {
            luaM_toobig(L);
        } else {
            luaM_realloc_(
                L,
                (*(*L).l_G).strt.hash as *mut ::core::ffi::c_void,
                ((*(*L).l_G).strt.size as size_t)
                    .wrapping_mul(::core::mem::size_of::<*mut GCObject>() as size_t),
                (0 as size_t).wrapping_mul(::core::mem::size_of::<*mut GCObject>() as size_t),
            );
        };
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
        freestack(L);
        debug_assert!(
            ((*g).totalbytes as usize).wrapping_add((*g).GCdebt as usize)
                == ::core::mem::size_of::<LG>() as usize
        );
        Some((*g).frealloc.expect("non-null function pointer")).expect("non-null function pointer")(
            (*g).ud,
            (L as *mut lu_byte).offset(-(0 as ::core::ffi::c_ulong as isize)) as *mut LX
                as *mut ::core::ffi::c_void,
            ::core::mem::size_of::<LG>() as size_t,
            0 as size_t,
        );
    }
}
#[no_mangle]
pub unsafe extern "C" fn lua_newthread(mut L: *mut lua_State) -> *mut lua_State {
    unsafe {
        let mut L1: *mut lua_State = ::core::ptr::null_mut::<lua_State>();
        if (*(*L).l_G).GCdebt > 0 as l_mem {
            luaC_step(L);
        }
        L1 = &raw mut (*(luaC_newobj
            as unsafe extern "C" fn(
                *mut lua_State,
                ::core::ffi::c_int,
                size_t,
                *mut *mut GCObject,
                ::core::ffi::c_int,
            ) -> *mut GCObject)(
            L,
            8 as ::core::ffi::c_int,
            ::core::mem::size_of::<LX>() as size_t,
            ::core::ptr::null_mut::<*mut GCObject>(),
            0 as ::core::ffi::c_ulong as ::core::ffi::c_int,
        ))
        .th as *mut lua_State;
        let mut io: *mut TValue = (*L).top as *mut TValue;
        (*io).value_.gc = L1 as *mut GCObject;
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
        preinit_state(L1, (*L).l_G);
        (*L1).hookmask = (*L).hookmask;
        (*L1).basehookcount = (*L).basehookcount;
        (*L1).hook = (*L).hook;
        (*L1).hookcount = (*L1).basehookcount;
        stack_init(L1, L);
        return L1;
    }
}
#[no_mangle]
pub unsafe extern "C" fn luaE_freethread(mut L: *mut lua_State, mut L1: *mut lua_State) {
    unsafe {
        let mut l: *mut LX = (L1 as *mut lu_byte).offset(-(0 as ::core::ffi::c_ulong as isize)) as *mut LX;
        luaF_close(L1, (*L1).stack);
        debug_assert!((*L1).openupval.is_null());
        freestack(L1);
        luaM_realloc_(
            L,
            l as *mut ::core::ffi::c_void,
            ::core::mem::size_of::<LX>() as size_t,
            0 as size_t,
        );
    }
}
#[no_mangle]
pub unsafe extern "C" fn lua_registertracehandler(
    mut handler: Option<unsafe extern "C" fn(*const ::core::ffi::c_char) -> ()>,
) {
    unsafe {
        lua_user_trace_handler = handler;
    }
}
#[no_mangle]
pub unsafe extern "C" fn lua_trace(mut message: *const ::core::ffi::c_char) {
    unsafe {
        if let Some(handler) = lua_user_trace_handler {
            handler(message);
        }
    }
}
#[no_mangle]
pub unsafe extern "C" fn lua_traceandabort(mut message: *const ::core::ffi::c_char) -> ::core::ffi::c_int {
    unsafe {
        if let Some(handler) = lua_user_trace_handler {
            handler(message);
        }
        abort();
    }
}
#[no_mangle]
pub unsafe extern "C" fn lua_newstate(mut f: lua_Alloc, mut ud: *mut ::core::ffi::c_void) -> *mut lua_State {
    unsafe {
        let mut i: ::core::ffi::c_int = 0;
        let mut L: *mut lua_State = ::core::ptr::null_mut::<lua_State>();
        let mut g: *mut global_State = ::core::ptr::null_mut::<global_State>();
        let mut l: *mut LG = Some(f.expect("non-null function pointer")).expect("non-null function pointer")(
            ud,
            ::core::ptr::null_mut::<::core::ffi::c_void>(),
            8 as size_t,
            ::core::mem::size_of::<LG>() as size_t,
        ) as *mut LG;
        if l.is_null() {
            return ::core::ptr::null_mut::<lua_State>();
        }
        L = &raw mut (*l).l.l;
        g = &raw mut (*l).g;
        (*L).previous = ::core::ptr::null_mut::<GCObject>();
        (*L).next = ::core::ptr::null_mut::<GCObject>();
        (*L).tt = 8 as lu_byte;
        (*g).currentwhite = ((1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int
            | (1 as ::core::ffi::c_int) << 5 as ::core::ffi::c_int) as lu_byte;
        (*L).marked = ((*g).currentwhite as ::core::ffi::c_int
            & ((1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int
                | (1 as ::core::ffi::c_int) << 1 as ::core::ffi::c_int)) as lu_byte;
        (*g).gckind = 0 as lu_byte;
        preinit_state(L, g);
        (*g).frealloc = f;
        (*g).ud = ud;
        (*g).mainthread = L as *mut lua_State;
        (*g).seed = makeseed(L);
        (*g).uvhead.u.l.prev = &raw mut (*g).uvhead as *mut UpVal;
        (*g).uvhead.u.l.next = &raw mut (*g).uvhead as *mut UpVal;
        (*g).gcrunning = 0 as lu_byte;
        (*g).gcblocked = 0 as lu_byte;
        (*g).GCestimate = 0 as lu_mem;
        (*g).strt.size = 0 as ::core::ffi::c_int;
        (*g).strt.nuse = 0 as lu_int32;
        (*g).strt.hash = ::core::ptr::null_mut::<*mut GCObject>();
        (*g).l_registry.tt_ = 0 as ::core::ffi::c_int;
        (*g).buff.buffer = ::core::ptr::null_mut::<::core::ffi::c_char>();
        (*g).buff.buffsize = 0 as size_t;
        (*g).panic = None;
        (*g).version = lua_version(::core::ptr::null_mut::<lua_State>());
        (*g).gcstate = 5 as lu_byte;
        (*g).allgc = ::core::ptr::null_mut::<GCObject>();
        (*g).finobj = ::core::ptr::null_mut::<GCObject>();
        (*g).tobefnz = ::core::ptr::null_mut::<GCObject>();
        (*g).sweepfin = ::core::ptr::null_mut::<*mut GCObject>();
        (*g).sweepgc = (*g).sweepfin;
        (*g).grayagain = ::core::ptr::null_mut::<GCObject>();
        (*g).gray = (*g).grayagain;
        (*g).allweak = ::core::ptr::null_mut::<GCObject>();
        (*g).ephemeron = (*g).allweak;
        (*g).weak = (*g).ephemeron;
        (*g).totalbytes = ::core::mem::size_of::<LG>() as usize as lu_mem;
        (*g).GCdebt = 0 as l_mem;
        (*g).gcpause = 200 as ::core::ffi::c_int;
        (*g).gcmajorinc = 200 as ::core::ffi::c_int;
        (*g).gcstepmul = 200 as ::core::ffi::c_int;
        i = 0 as ::core::ffi::c_int;
        while i < 9 as ::core::ffi::c_int {
            (*g).mt[i as usize] = ::core::ptr::null_mut::<Table>();
            i += 1;
        }
        if luaD_rawrunprotected(
            L,
            Some(f_luaopen as unsafe extern "C" fn(*mut lua_State, *mut ::core::ffi::c_void) -> ()),
            ::core::ptr::null_mut::<::core::ffi::c_void>(),
        ) != 0 as ::core::ffi::c_int
        {
            close_state(L);
            L = ::core::ptr::null_mut::<lua_State>();
        }
        return L;
    }
}
#[no_mangle]
pub unsafe extern "C" fn lua_close(mut L: *mut lua_State) {
    unsafe {
        L = (*(*L).l_G).mainthread as *mut lua_State;
        let g: *mut global_State = (*L).l_G;
        let frealloc = (*g).frealloc;
        let ud = (*g).ud;
        close_state(L);
        if crate::dlua_alloc::is_thread_bump_alloc(frealloc) {
            crate::dlua_alloc::finish_thread_state(ud);
        }
    }
}
