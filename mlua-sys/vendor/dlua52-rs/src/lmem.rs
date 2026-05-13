use crate::ffi::lua_core::{luaC_fullgc, luaD_throw};
pub use crate::ldo::{
    global_State, l_mem, lu_byte, lu_int32, lu_mem, lua_Alloc, lua_CFunction, lua_Debug, lua_Hook,
    lua_Number, lua_State, lua_TValue, lua_longjmp, ptrdiff_t, size_t, stringtable, CClosure, CallInfo,
    CallInfoC, CallInfoLua, CallInfoUnion, Closure, GCObject, GCheader, Instruction, LClosure, L_Umaxalign,
    LocVar, Mbuffer, Node, Proto, StkId, TKey, TKeyNodeKey, TString, TStringHeader, TValue, Table, Udata,
    UdataHeader, UpVal, UpValOpen, UpValUnion, Upvaldesc, Value,
};
#[no_mangle]
pub unsafe extern "C" fn luaM_growaux_(
    mut L: *mut lua_State,
    mut block: *mut ::core::ffi::c_void,
    mut size: *mut ::core::ffi::c_int,
    mut size_elems: size_t,
    mut limit: ::core::ffi::c_int,
    mut what: *const ::core::ffi::c_char,
) -> *mut ::core::ffi::c_void {
    unsafe {
        let mut newblock: *mut ::core::ffi::c_void = ::core::ptr::null_mut::<::core::ffi::c_void>();
        let mut newsize: ::core::ffi::c_int = 0;
        if *size >= limit / 2 as ::core::ffi::c_int {
            if *size >= limit {
                crate::ldebug::luaG_runerror(
                    L,
                    b"too many %s (limit is %d)\0".as_ptr() as *const ::core::ffi::c_char,
                    &[
                        crate::fmtargs::LuaFmtArg::Str(what as *const ::core::ffi::c_char),
                        crate::fmtargs::LuaFmtArg::Int(limit as ::core::ffi::c_int),
                    ],
                );
            }
            newsize = limit;
        } else {
            newsize = *size * 2 as ::core::ffi::c_int;
            if newsize < 4 as ::core::ffi::c_int {
                newsize = 4 as ::core::ffi::c_int;
            }
        }
        newblock = if (newsize + 1 as ::core::ffi::c_int) as size_t
            > (!(0 as ::core::ffi::c_int as size_t))
                .wrapping_sub(2 as size_t)
                .wrapping_div(size_elems)
        {
            luaM_toobig(L)
        } else {
            luaM_realloc_(
                L,
                block,
                (*size as size_t).wrapping_mul(size_elems),
                (newsize as size_t).wrapping_mul(size_elems),
            )
        };
        *size = newsize;
        return newblock;
    }
}
#[no_mangle]
pub unsafe extern "C" fn luaM_toobig(mut L: *mut lua_State) -> ! {
    unsafe {
        crate::ldebug::luaG_runerror(
            L,
            b"memory allocation error: block too big\0".as_ptr() as *const ::core::ffi::c_char,
            &[],
        );
    }
}
#[no_mangle]
pub unsafe extern "C" fn luaM_realloc_(
    mut L: *mut lua_State,
    mut block: *mut ::core::ffi::c_void,
    mut osize: size_t,
    mut nsize: size_t,
) -> *mut ::core::ffi::c_void {
    unsafe {
        let mut newblock: *mut ::core::ffi::c_void = ::core::ptr::null_mut::<::core::ffi::c_void>();
        let mut g: *mut global_State = (*L).l_G;
        let mut realosize: size_t = if !block.is_null() { osize } else { 0 as size_t };
        debug_assert!(
            (realosize == 0 as size_t) as ::core::ffi::c_int == block.is_null() as ::core::ffi::c_int
        );
        newblock = Some((*g).frealloc.expect("non-null function pointer"))
            .expect("non-null function pointer")((*g).ud, block, osize, nsize);
        if newblock.is_null() && nsize > 0 as size_t {
            debug_assert!(nsize > realosize);
            if (*g).gcrunning as ::core::ffi::c_int != 0 && (*g).gcblocked == 0 {
                luaC_fullgc(L, 1 as ::core::ffi::c_int);
                newblock =
                    Some((*g).frealloc.expect("non-null function pointer"))
                        .expect("non-null function pointer")((*g).ud, block, osize, nsize);
            }
            if newblock.is_null() {
                luaD_throw(L, 4 as ::core::ffi::c_int);
            }
        }
        debug_assert!(
            (nsize == 0 as size_t) as ::core::ffi::c_int == newblock.is_null() as ::core::ffi::c_int
        );
        (*g).GCdebt = ((*g).GCdebt as size_t)
            .wrapping_add(nsize)
            .wrapping_sub(realosize) as l_mem;
        return newblock;
    }
}
