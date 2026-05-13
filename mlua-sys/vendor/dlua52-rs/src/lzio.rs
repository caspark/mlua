use crate::ffi::c::memcpy;
use crate::ffi::lua_core::{luaM_realloc_, luaM_toobig};
pub use crate::ldo::{
    global_State, l_mem, lu_byte, lu_int32, lu_mem, lua_Alloc, lua_CFunction, lua_Debug, lua_Hook,
    lua_Number, lua_Reader, lua_State, lua_TValue, lua_longjmp, ptrdiff_t, size_t, stringtable, CClosure,
    CallInfo, CallInfoC, CallInfoLua, CallInfoUnion, Closure, GCObject, GCheader, Instruction, LClosure,
    L_Umaxalign, LocVar, Mbuffer, Node, Proto, StkId, TKey, TKeyNodeKey, TString, TStringHeader, TValue,
    Table, Udata, UdataHeader, UpVal, UpValOpen, UpValUnion, Upvaldesc, Value, Zio, ZIO,
};
#[no_mangle]
pub unsafe extern "C" fn luaZ_fill(mut z: *mut ZIO) -> ::core::ffi::c_int {
    unsafe {
        let mut size: size_t = 0;
        let mut L: *mut lua_State = (*z).L;
        let mut buff: *const ::core::ffi::c_char = ::core::ptr::null::<::core::ffi::c_char>();
        buff = (*z).reader.expect("non-null function pointer")(L, (*z).data, &raw mut size);
        if buff.is_null() || size == 0 as size_t {
            return -(1 as ::core::ffi::c_int);
        }
        (*z).n = size.wrapping_sub(1 as size_t);
        (*z).p = buff;
        let c2rust_fresh0 = (*z).p;
        (*z).p = (*z).p.offset(1);
        return *c2rust_fresh0 as ::core::ffi::c_uchar as ::core::ffi::c_int;
    }
}
#[no_mangle]
pub unsafe extern "C" fn luaZ_init(
    mut L: *mut lua_State,
    mut z: *mut ZIO,
    mut reader: lua_Reader,
    mut data: *mut ::core::ffi::c_void,
) {
    unsafe {
        (*z).L = L;
        (*z).reader = reader;
        (*z).data = data;
        (*z).n = 0 as size_t;
        (*z).p = ::core::ptr::null::<::core::ffi::c_char>();
    }
}
#[no_mangle]
pub unsafe extern "C" fn luaZ_read(
    mut z: *mut ZIO,
    mut b: *mut ::core::ffi::c_void,
    mut n: size_t,
) -> size_t {
    unsafe {
        while n != 0 {
            let mut m: size_t = 0;
            if (*z).n == 0 as size_t {
                if luaZ_fill(z) == -(1 as ::core::ffi::c_int) {
                    return n;
                } else {
                    (*z).n = (*z).n.wrapping_add(1);
                    (*z).p = (*z).p.offset(-1);
                }
            }
            m = if n <= (*z).n { n } else { (*z).n };
            memcpy(b, (*z).p as *const ::core::ffi::c_void, m);
            (*z).n = (*z).n.wrapping_sub(m);
            (*z).p = (*z).p.offset(m as isize);
            b = (b as *mut ::core::ffi::c_char).offset(m as isize) as *mut ::core::ffi::c_void;
            n = n.wrapping_sub(m);
        }
        return 0 as size_t;
    }
}
#[no_mangle]
pub unsafe extern "C" fn luaZ_openspace(
    mut L: *mut lua_State,
    mut buff: *mut Mbuffer,
    mut n: size_t,
) -> *mut ::core::ffi::c_char {
    unsafe {
        if n > (*buff).buffsize {
            if n < 32 as size_t {
                n = 32 as size_t;
            }
            (*buff).buffer = (if n.wrapping_add(1 as size_t) as usize
                > (!(0 as ::core::ffi::c_int as size_t) as usize)
                    .wrapping_sub(2 as usize)
                    .wrapping_div(::core::mem::size_of::<::core::ffi::c_char>() as usize)
            {
                luaM_toobig(L)
            } else {
                luaM_realloc_(
                    L,
                    (*buff).buffer as *mut ::core::ffi::c_void,
                    (*buff)
                        .buffsize
                        .wrapping_mul(::core::mem::size_of::<::core::ffi::c_char>() as size_t),
                    n.wrapping_mul(::core::mem::size_of::<::core::ffi::c_char>() as size_t),
                )
            }) as *mut ::core::ffi::c_char;
            (*buff).buffsize = n;
        }
        return (*buff).buffer;
    }
}
