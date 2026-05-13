use crate::ffi::lua_core::luaU_header;
pub use crate::ldo::{
    global_State, l_mem, lu_byte, lu_int32, lu_mem, lua_Alloc, lua_CFunction, lua_Debug, lua_Hook,
    lua_Number, lua_State, lua_TValue, lua_longjmp, ptrdiff_t, size_t, stringtable, CClosure, CallInfo,
    CallInfoC, CallInfoLua, CallInfoUnion, Closure, GCObject, GCheader, Instruction, LClosure, L_Umaxalign,
    LocVar, Mbuffer, Node, Proto, StkId, TKey, TKeyNodeKey, TString, TStringHeader, TValue, Table, Udata,
    UdataHeader, UpVal, UpValOpen, UpValUnion, Upvaldesc, Value,
};
pub use crate::lua_types::lua_Writer;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct DumpState {
    pub L: *mut lua_State,
    pub writer: lua_Writer,
    pub data: *mut ::core::ffi::c_void,
    pub strip: ::core::ffi::c_int,
    pub status: ::core::ffi::c_int,
}
unsafe extern "C" fn DumpBlock(mut b: *const ::core::ffi::c_void, mut size: size_t, mut D: *mut DumpState) {
    unsafe {
        if (*D).status == 0 as ::core::ffi::c_int {
            (*D).status = Some((*D).writer.expect("non-null function pointer"))
                .expect("non-null function pointer")((*D).L, b, size, (*D).data);
        }
    }
}
unsafe extern "C" fn DumpChar(mut y: ::core::ffi::c_int, mut D: *mut DumpState) {
    unsafe {
        let mut x: ::core::ffi::c_char = y as ::core::ffi::c_char;
        DumpBlock(
            &raw mut x as *const ::core::ffi::c_void,
            (1 as size_t).wrapping_mul(::core::mem::size_of::<::core::ffi::c_char>() as size_t),
            D,
        );
    }
}
unsafe extern "C" fn DumpInt(mut x: ::core::ffi::c_int, mut D: *mut DumpState) {
    unsafe {
        DumpBlock(
            &raw mut x as *const ::core::ffi::c_void,
            (1 as size_t).wrapping_mul(::core::mem::size_of::<::core::ffi::c_int>() as size_t),
            D,
        );
    }
}
unsafe extern "C" fn DumpNumber(mut x: lua_Number, mut D: *mut DumpState) {
    unsafe {
        DumpBlock(
            &raw mut x as *const ::core::ffi::c_void,
            (1 as size_t).wrapping_mul(::core::mem::size_of::<lua_Number>() as size_t),
            D,
        );
    }
}
unsafe extern "C" fn DumpVector(
    mut b: *const ::core::ffi::c_void,
    mut n: ::core::ffi::c_int,
    mut size: size_t,
    mut D: *mut DumpState,
) {
    unsafe {
        DumpInt(n, D);
        DumpBlock(b, (n as size_t).wrapping_mul(size), D);
    }
}
unsafe extern "C" fn DumpString(mut s: *const TString, mut D: *mut DumpState) {
    unsafe {
        if s.is_null() {
            let mut size: size_t = 0 as size_t;
            DumpBlock(
                &raw mut size as *const ::core::ffi::c_void,
                (1 as size_t).wrapping_mul(::core::mem::size_of::<size_t>() as size_t),
                D,
            );
        } else {
            let mut size_0: size_t = (*s).tsv.len.wrapping_add(1 as size_t);
            DumpBlock(
                &raw mut size_0 as *const ::core::ffi::c_void,
                (1 as size_t).wrapping_mul(::core::mem::size_of::<size_t>() as size_t),
                D,
            );
            DumpBlock(
                s.offset(1 as ::core::ffi::c_int as isize) as *const ::core::ffi::c_char
                    as *const ::core::ffi::c_void,
                size_0.wrapping_mul(::core::mem::size_of::<::core::ffi::c_char>() as size_t),
                D,
            );
        };
    }
}
unsafe extern "C" fn DumpConstants(mut f: *const Proto, mut D: *mut DumpState) {
    unsafe {
        let mut i: ::core::ffi::c_int = 0;
        let mut n: ::core::ffi::c_int = (*f).sizek;
        DumpInt(n, D);
        i = 0 as ::core::ffi::c_int;
        while i < n {
            let mut o: *const TValue = (*f).k.offset(i as isize) as *mut TValue;
            DumpChar((*o).tt_ & 0xf as ::core::ffi::c_int, D);
            match (*o).tt_ & 0xf as ::core::ffi::c_int {
                0 => {}
                1 => {
                    debug_assert!((*o).tt_ == 1 as ::core::ffi::c_int);
                    DumpChar((*o).value_.b, D);
                }
                3 => {
                    debug_assert!((*o).tt_ == 3 as ::core::ffi::c_int);
                    DumpNumber((*o).value_.n, D);
                }
                4 => {
                    debug_assert!((*o).tt_ & 0xf as ::core::ffi::c_int == 4 as ::core::ffi::c_int);
                    DumpString(&raw mut (*(*o).value_.gc).ts, D);
                }
                _ => {
                    debug_assert!(0 as ::core::ffi::c_int != 0);
                }
            }
            i += 1;
        }
        n = (*f).sizep;
        DumpInt(n, D);
        i = 0 as ::core::ffi::c_int;
        while i < n {
            DumpFunction(*(*f).p.offset(i as isize), D);
            i += 1;
        }
    }
}
unsafe extern "C" fn DumpUpvalues(mut f: *const Proto, mut D: *mut DumpState) {
    unsafe {
        let mut i: ::core::ffi::c_int = 0;
        let mut n: ::core::ffi::c_int = (*f).sizeupvalues;
        DumpInt(n, D);
        i = 0 as ::core::ffi::c_int;
        while i < n {
            DumpChar(
                (*(*f).upvalues.offset(i as isize)).instack as ::core::ffi::c_int,
                D,
            );
            DumpChar((*(*f).upvalues.offset(i as isize)).idx as ::core::ffi::c_int, D);
            i += 1;
        }
    }
}
unsafe extern "C" fn DumpDebug(mut f: *const Proto, mut D: *mut DumpState) {
    unsafe {
        let mut i: ::core::ffi::c_int = 0;
        let mut n: ::core::ffi::c_int = 0;
        DumpString(
            if (*D).strip != 0 {
                ::core::ptr::null_mut::<TString>()
            } else {
                (*f).source
            },
            D,
        );
        n = if (*D).strip != 0 {
            0 as ::core::ffi::c_int
        } else {
            (*f).sizelineinfo
        };
        DumpVector(
            (*f).lineinfo as *const ::core::ffi::c_void,
            n,
            ::core::mem::size_of::<::core::ffi::c_int>() as size_t,
            D,
        );
        n = if (*D).strip != 0 {
            0 as ::core::ffi::c_int
        } else {
            (*f).sizelocvars
        };
        DumpInt(n, D);
        i = 0 as ::core::ffi::c_int;
        while i < n {
            DumpString((*(*f).locvars.offset(i as isize)).varname, D);
            DumpInt((*(*f).locvars.offset(i as isize)).startpc, D);
            DumpInt((*(*f).locvars.offset(i as isize)).endpc, D);
            i += 1;
        }
        n = if (*D).strip != 0 {
            0 as ::core::ffi::c_int
        } else {
            (*f).sizeupvalues
        };
        DumpInt(n, D);
        i = 0 as ::core::ffi::c_int;
        while i < n {
            DumpString((*(*f).upvalues.offset(i as isize)).name, D);
            i += 1;
        }
    }
}
unsafe extern "C" fn DumpFunction(mut f: *const Proto, mut D: *mut DumpState) {
    unsafe {
        DumpInt((*f).linedefined, D);
        DumpInt((*f).lastlinedefined, D);
        DumpChar((*f).numparams as ::core::ffi::c_int, D);
        DumpChar((*f).is_vararg as ::core::ffi::c_int, D);
        DumpChar((*f).maxstacksize as ::core::ffi::c_int, D);
        DumpVector(
            (*f).code as *const ::core::ffi::c_void,
            (*f).sizecode,
            ::core::mem::size_of::<Instruction>() as size_t,
            D,
        );
        DumpConstants(f, D);
        DumpUpvalues(f, D);
        DumpDebug(f, D);
    }
}
unsafe extern "C" fn DumpHeader(mut D: *mut DumpState) {
    unsafe {
        let mut h: [lu_byte; 18] = [0; 18];
        luaU_header(&raw mut h as *mut lu_byte);
        DumpBlock(
            &raw mut h as *mut lu_byte as *const ::core::ffi::c_void,
            (::core::mem::size_of::<[::core::ffi::c_char; 5]>() as size_t)
                .wrapping_sub(::core::mem::size_of::<::core::ffi::c_char>() as size_t)
                .wrapping_add(2 as size_t)
                .wrapping_add(6 as size_t)
                .wrapping_add(::core::mem::size_of::<[::core::ffi::c_char; 7]>() as size_t)
                .wrapping_sub(::core::mem::size_of::<::core::ffi::c_char>() as size_t),
            D,
        );
    }
}
#[no_mangle]
pub unsafe extern "C" fn luaU_dump(
    mut L: *mut lua_State,
    mut f: *const Proto,
    mut w: lua_Writer,
    mut data: *mut ::core::ffi::c_void,
    mut strip: ::core::ffi::c_int,
) -> ::core::ffi::c_int {
    unsafe {
        let mut D: DumpState = DumpState {
            L: ::core::ptr::null_mut::<lua_State>(),
            writer: None,
            data: ::core::ptr::null_mut::<::core::ffi::c_void>(),
            strip: 0,
            status: 0,
        };
        D.L = L;
        D.writer = w;
        D.data = data;
        D.strip = strip;
        D.status = 0 as ::core::ffi::c_int;
        DumpHeader(&raw mut D);
        DumpFunction(f, &raw mut D);
        return D.status;
    }
}
