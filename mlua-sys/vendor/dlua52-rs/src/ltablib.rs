use crate::ffi::c::memcpy;
use crate::ffi::lua_api::{
    luaL_addlstring, luaL_addvalue, luaL_buffinit, luaL_checkinteger, luaL_checkstack, luaL_checktype,
    luaL_len, luaL_optinteger, luaL_optlstring, luaL_pushresult, luaL_setfuncs, lua_callk, lua_checkstack,
    lua_compare, lua_createtable, lua_getfield, lua_gettop, lua_isstringornumberconvertabletostring,
    lua_newuserdata, lua_next, lua_pushinteger, lua_pushlstring, lua_pushnil, lua_pushnumber, lua_pushvalue,
    lua_rawgeti, lua_rawseti, lua_remove, lua_replace, lua_setfield, lua_setglobal, lua_settop,
    lua_toboolean, lua_tolstring, lua_tonumberx, lua_type, lua_typename,
};
pub use crate::lauxlib::{luaL_Buffer, luaL_Reg};
pub use crate::ldo::{lua_CFunction, lua_Number, lua_State, ptrdiff_t, size_t};
pub use crate::lua_types::lua_Integer;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct luaL_SaneBuffer {
    pub b: *mut ::core::ffi::c_char,
    pub size: size_t,
    pub n: size_t,
    pub stackindex: ::core::ffi::c_int,
    pub initb: [::core::ffi::c_char; 8192],
}
unsafe extern "C" fn maxn(mut L: *mut lua_State) -> ::core::ffi::c_int {
    unsafe {
        let mut max: lua_Number = 0 as ::core::ffi::c_int as lua_Number;
        luaL_checktype(L, 1 as ::core::ffi::c_int, 5 as ::core::ffi::c_int);
        lua_pushnil(L);
        while lua_next(L, 1 as ::core::ffi::c_int) != 0 {
            lua_settop(L, -(1 as ::core::ffi::c_int) - 1 as ::core::ffi::c_int);
            if lua_type(L, -(1 as ::core::ffi::c_int)) == 3 as ::core::ffi::c_int {
                let mut v: lua_Number = lua_tonumberx(
                    L,
                    -(1 as ::core::ffi::c_int),
                    ::core::ptr::null_mut::<::core::ffi::c_int>(),
                );
                if v > max {
                    max = v;
                }
            }
        }
        lua_pushnumber(L, max);
        return 1 as ::core::ffi::c_int;
    }
}
unsafe extern "C" fn tinsert(mut L: *mut lua_State) -> ::core::ffi::c_int {
    unsafe {
        luaL_checktype(L, 1 as ::core::ffi::c_int, 5 as ::core::ffi::c_int);
        let mut e: ::core::ffi::c_int = luaL_len(L, 1 as ::core::ffi::c_int) + 1 as ::core::ffi::c_int;
        let mut pos: ::core::ffi::c_int = 0;
        match lua_gettop(L) {
            2 => {
                pos = e;
            }
            3 => {
                let mut i: ::core::ffi::c_int = 0;
                pos = luaL_checkinteger(L, 2 as ::core::ffi::c_int) as ::core::ffi::c_int;
                if pos > e {
                    e = pos;
                }
                i = e;
                while i > pos {
                    lua_rawgeti(L, 1 as ::core::ffi::c_int, i - 1 as ::core::ffi::c_int);
                    lua_rawseti(L, 1 as ::core::ffi::c_int, i);
                    i -= 1;
                }
            }
            _ => {
                return crate::lauxlib::luaL_error(
                    L,
                    b"wrong number of arguments to 'insert'\0".as_ptr() as *const ::core::ffi::c_char,
                    &[],
                );
            }
        }
        lua_rawseti(L, 1 as ::core::ffi::c_int, pos);
        return 0 as ::core::ffi::c_int;
    }
}
unsafe extern "C" fn tremove(mut L: *mut lua_State) -> ::core::ffi::c_int {
    unsafe {
        luaL_checktype(L, 1 as ::core::ffi::c_int, 5 as ::core::ffi::c_int);
        let mut e: ::core::ffi::c_int = luaL_len(L, 1 as ::core::ffi::c_int);
        let mut pos: ::core::ffi::c_int =
            luaL_optinteger(L, 2 as ::core::ffi::c_int, e as lua_Integer) as ::core::ffi::c_int;
        if !(1 as ::core::ffi::c_int <= pos && pos <= e) {
            return 0 as ::core::ffi::c_int;
        }
        lua_rawgeti(L, 1 as ::core::ffi::c_int, pos);
        while pos < e {
            lua_rawgeti(L, 1 as ::core::ffi::c_int, pos + 1 as ::core::ffi::c_int);
            lua_rawseti(L, 1 as ::core::ffi::c_int, pos);
            pos += 1;
        }
        lua_pushnil(L);
        lua_rawseti(L, 1 as ::core::ffi::c_int, e);
        return 1 as ::core::ffi::c_int;
    }
}
unsafe extern "C" fn addfield(mut L: *mut lua_State, mut b: *mut luaL_Buffer, mut i: ::core::ffi::c_int) {
    unsafe {
        lua_rawgeti(L, 1 as ::core::ffi::c_int, i);
        if lua_isstringornumberconvertabletostring(L, -(1 as ::core::ffi::c_int)) == 0 {
            crate::lauxlib::luaL_error(
                L,
                b"invalid value (%s) at index %d in table for 'concat'\0".as_ptr()
                    as *const ::core::ffi::c_char,
                &[
                    crate::fmtargs::LuaFmtArg::Str(lua_typename(L, lua_type(L, -(1 as ::core::ffi::c_int)))
                        as *const ::core::ffi::c_char),
                    crate::fmtargs::LuaFmtArg::Int(i as ::core::ffi::c_int),
                ],
            );
        }
        luaL_addvalue(b);
    }
}
unsafe extern "C" fn tconcat(mut L: *mut lua_State) -> ::core::ffi::c_int {
    unsafe {
        let mut b: luaL_Buffer = luaL_Buffer {
            b: ::core::ptr::null_mut::<::core::ffi::c_char>(),
            size: 0,
            n: 0,
            L: ::core::ptr::null_mut::<lua_State>(),
            initb: [0; 8192],
        };
        let mut lsep: size_t = 0;
        let mut i: ::core::ffi::c_int = 0;
        let mut last: ::core::ffi::c_int = 0;
        let mut sep: *const ::core::ffi::c_char = luaL_optlstring(
            L,
            2 as ::core::ffi::c_int,
            b"\0".as_ptr() as *const ::core::ffi::c_char,
            &raw mut lsep,
        );
        luaL_checktype(L, 1 as ::core::ffi::c_int, 5 as ::core::ffi::c_int);
        i = luaL_optinteger(L, 3 as ::core::ffi::c_int, 1 as lua_Integer) as ::core::ffi::c_int;
        last = if lua_type(L, 4 as ::core::ffi::c_int) <= 0 as ::core::ffi::c_int {
            luaL_len(L, 1 as ::core::ffi::c_int)
        } else {
            luaL_checkinteger(L, 4 as ::core::ffi::c_int) as ::core::ffi::c_int
        };
        luaL_buffinit(L, &raw mut b);
        while i < last {
            addfield(L, &raw mut b, i);
            luaL_addlstring(&raw mut b, sep, lsep);
            i += 1;
        }
        if i == last {
            addfield(L, &raw mut b, i);
        }
        luaL_pushresult(&raw mut b);
        return 1 as ::core::ffi::c_int;
    }
}
unsafe extern "C" fn luaL_init_SaneBuffer(mut L: *mut lua_State, mut B: *mut luaL_SaneBuffer) {
    unsafe {
        (*B).b = &raw mut (*B).initb as *mut ::core::ffi::c_char;
        (*B).n = 0 as size_t;
        (*B).size = 8192 as size_t;
        lua_pushnil(L);
        (*B).stackindex = lua_gettop(L);
    }
}
unsafe extern "C" fn luaL_destroy_SaneBuffer(mut L: *mut lua_State, mut B: *mut luaL_SaneBuffer) {
    unsafe {
        lua_remove(L, (*B).stackindex);
    }
}
unsafe extern "C" fn luaL_prep_SaneBuffer_size(
    mut L: *mut lua_State,
    mut B: *mut luaL_SaneBuffer,
    mut sz: size_t,
) -> *mut ::core::ffi::c_char {
    unsafe {
        if (*B).size.wrapping_sub((*B).n) < sz {
            let mut newsize: size_t = (*B).size.wrapping_mul(2 as size_t);
            if newsize.wrapping_sub((*B).n) < sz {
                newsize = (*B).n.wrapping_add(sz);
            }
            if newsize < (*B).n || newsize.wrapping_sub((*B).n) < sz {
                crate::lauxlib::luaL_error(
                    L,
                    b"buffer too large\0".as_ptr() as *const ::core::ffi::c_char,
                    &[],
                );
            }
            let mut newbuff: *mut ::core::ffi::c_char = lua_newuserdata(
                L,
                newsize.wrapping_mul(::core::mem::size_of::<::core::ffi::c_char>() as size_t),
            ) as *mut ::core::ffi::c_char;
            memcpy(
                newbuff as *mut ::core::ffi::c_void,
                (*B).b as *const ::core::ffi::c_void,
                (*B).n
                    .wrapping_mul(::core::mem::size_of::<::core::ffi::c_char>() as size_t),
            );
            lua_replace(L, (*B).stackindex);
            (*B).b = newbuff;
            (*B).size = newsize;
        }
        return (*B).b.offset((*B).n as isize) as *mut ::core::ffi::c_char;
    }
}
unsafe extern "C" fn luaL_add_lstring(
    mut L: *mut lua_State,
    mut B: *mut luaL_SaneBuffer,
    mut s: *const ::core::ffi::c_char,
    mut l: size_t,
) {
    unsafe {
        let mut b: *mut ::core::ffi::c_char = luaL_prep_SaneBuffer_size(L, B, l);
        memcpy(
            b as *mut ::core::ffi::c_void,
            s as *const ::core::ffi::c_void,
            l.wrapping_mul(::core::mem::size_of::<::core::ffi::c_char>() as size_t),
        );
        (*B).n = (*B).n.wrapping_add(l);
    }
}
unsafe extern "C" fn tpairsconcat(mut L: *mut lua_State) -> ::core::ffi::c_int {
    unsafe {
        let mut lsep: size_t = 0;
        let mut sep: *const ::core::ffi::c_char = luaL_optlstring(
            L,
            2 as ::core::ffi::c_int,
            b"\0".as_ptr() as *const ::core::ffi::c_char,
            &raw mut lsep,
        );
        luaL_checktype(L, 1 as ::core::ffi::c_int, 5 as ::core::ffi::c_int);
        let mut b: luaL_SaneBuffer = luaL_SaneBuffer {
            b: ::core::ptr::null_mut::<::core::ffi::c_char>(),
            size: 0,
            n: 0,
            stackindex: 0,
            initb: [0; 8192],
        };
        luaL_init_SaneBuffer(L, &raw mut b);
        let mut added: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
        lua_pushnil(L);
        while lua_next(L, 1 as ::core::ffi::c_int) != 0 {
            if lua_isstringornumberconvertabletostring(L, -(1 as ::core::ffi::c_int)) == 0 {
                crate::lauxlib::luaL_error(
                    L,
                    b"invalid value (%s) in table for 'pairs_concat'\0".as_ptr()
                        as *const ::core::ffi::c_char,
                    &[crate::fmtargs::LuaFmtArg::Str(
                        lua_typename(L, lua_type(L, -(1 as ::core::ffi::c_int)))
                            as *const ::core::ffi::c_char,
                    )],
                );
            }
            if added != 0 {
                luaL_add_lstring(L, &raw mut b, sep, lsep);
            }
            let mut l: size_t = 0;
            let mut s: *const ::core::ffi::c_char = lua_tolstring(L, -(1 as ::core::ffi::c_int), &raw mut l);
            luaL_add_lstring(L, &raw mut b, s, l);
            lua_remove(L, -(1 as ::core::ffi::c_int));
            added = 1 as ::core::ffi::c_int;
        }
        lua_pushlstring(L, b.b, b.n);
        luaL_destroy_SaneBuffer(L, &raw mut b);
        return 1 as ::core::ffi::c_int;
    }
}
unsafe extern "C" fn pack(mut L: *mut lua_State) -> ::core::ffi::c_int {
    unsafe {
        let mut n: ::core::ffi::c_int = lua_gettop(L);
        lua_createtable(L, n, 1 as ::core::ffi::c_int);
        lua_pushinteger(L, n as lua_Integer);
        lua_setfield(
            L,
            -(2 as ::core::ffi::c_int),
            b"n\0".as_ptr() as *const ::core::ffi::c_char,
        );
        if n > 0 as ::core::ffi::c_int {
            let mut i: ::core::ffi::c_int = 0;
            lua_pushvalue(L, 1 as ::core::ffi::c_int);
            lua_rawseti(L, -(2 as ::core::ffi::c_int), 1 as ::core::ffi::c_int);
            lua_replace(L, 1 as ::core::ffi::c_int);
            i = n;
            while i >= 2 as ::core::ffi::c_int {
                lua_rawseti(L, 1 as ::core::ffi::c_int, i);
                i -= 1;
            }
        }
        return 1 as ::core::ffi::c_int;
    }
}
unsafe extern "C" fn unpack(mut L: *mut lua_State) -> ::core::ffi::c_int {
    unsafe {
        let mut i: ::core::ffi::c_int = 0;
        let mut e: ::core::ffi::c_int = 0;
        let mut n: ::core::ffi::c_int = 0;
        luaL_checktype(L, 1 as ::core::ffi::c_int, 5 as ::core::ffi::c_int);
        i = luaL_optinteger(L, 2 as ::core::ffi::c_int, 1 as lua_Integer) as ::core::ffi::c_int;
        e = if lua_type(L, 3 as ::core::ffi::c_int) <= 0 as ::core::ffi::c_int {
            luaL_len(L, 1 as ::core::ffi::c_int)
        } else {
            luaL_checkinteger(L, 3 as ::core::ffi::c_int) as ::core::ffi::c_int
        };
        if i > e {
            return 0 as ::core::ffi::c_int;
        }
        n = e - i + 1 as ::core::ffi::c_int;
        if n <= 0 as ::core::ffi::c_int || lua_checkstack(L, n) == 0 {
            return crate::lauxlib::luaL_error(
                L,
                b"too many results to unpack\0".as_ptr() as *const ::core::ffi::c_char,
                &[],
            );
        }
        lua_rawgeti(L, 1 as ::core::ffi::c_int, i);
        loop {
            let c2rust_fresh0 = i;
            i = i + 1;
            if !(c2rust_fresh0 < e) {
                break;
            }
            lua_rawgeti(L, 1 as ::core::ffi::c_int, i);
        }
        return n;
    }
}
unsafe extern "C" fn set2(mut L: *mut lua_State, mut i: ::core::ffi::c_int, mut j: ::core::ffi::c_int) {
    unsafe {
        lua_rawseti(L, 1 as ::core::ffi::c_int, i);
        lua_rawseti(L, 1 as ::core::ffi::c_int, j);
    }
}
unsafe extern "C" fn sort_comp(
    mut L: *mut lua_State,
    mut a: ::core::ffi::c_int,
    mut b: ::core::ffi::c_int,
) -> ::core::ffi::c_int {
    unsafe {
        if !(lua_type(L, 2 as ::core::ffi::c_int) == 0 as ::core::ffi::c_int) {
            let mut res: ::core::ffi::c_int = 0;
            lua_pushvalue(L, 2 as ::core::ffi::c_int);
            lua_pushvalue(L, a - 1 as ::core::ffi::c_int);
            lua_pushvalue(L, b - 2 as ::core::ffi::c_int);
            lua_callk(
                L,
                2 as ::core::ffi::c_int,
                1 as ::core::ffi::c_int,
                0 as ::core::ffi::c_int,
                None,
            );
            res = lua_toboolean(L, -(1 as ::core::ffi::c_int));
            lua_settop(L, -(1 as ::core::ffi::c_int) - 1 as ::core::ffi::c_int);
            return res;
        } else {
            return lua_compare(L, a, b, 1 as ::core::ffi::c_int);
        };
    }
}
unsafe extern "C" fn auxsort(mut L: *mut lua_State, mut l: ::core::ffi::c_int, mut u: ::core::ffi::c_int) {
    unsafe {
        while l < u {
            let mut i: ::core::ffi::c_int = 0;
            let mut j: ::core::ffi::c_int = 0;
            lua_rawgeti(L, 1 as ::core::ffi::c_int, l);
            lua_rawgeti(L, 1 as ::core::ffi::c_int, u);
            if sort_comp(L, -(1 as ::core::ffi::c_int), -(2 as ::core::ffi::c_int)) != 0 {
                set2(L, l, u);
            } else {
                lua_settop(L, -(2 as ::core::ffi::c_int) - 1 as ::core::ffi::c_int);
            }
            if u - l == 1 as ::core::ffi::c_int {
                break;
            }
            i = (l + u) / 2 as ::core::ffi::c_int;
            lua_rawgeti(L, 1 as ::core::ffi::c_int, i);
            lua_rawgeti(L, 1 as ::core::ffi::c_int, l);
            if sort_comp(L, -(2 as ::core::ffi::c_int), -(1 as ::core::ffi::c_int)) != 0 {
                set2(L, i, l);
            } else {
                lua_settop(L, -(1 as ::core::ffi::c_int) - 1 as ::core::ffi::c_int);
                lua_rawgeti(L, 1 as ::core::ffi::c_int, u);
                if sort_comp(L, -(1 as ::core::ffi::c_int), -(2 as ::core::ffi::c_int)) != 0 {
                    set2(L, i, u);
                } else {
                    lua_settop(L, -(2 as ::core::ffi::c_int) - 1 as ::core::ffi::c_int);
                }
            }
            if u - l == 2 as ::core::ffi::c_int {
                break;
            }
            lua_rawgeti(L, 1 as ::core::ffi::c_int, i);
            lua_pushvalue(L, -(1 as ::core::ffi::c_int));
            lua_rawgeti(L, 1 as ::core::ffi::c_int, u - 1 as ::core::ffi::c_int);
            set2(L, i, u - 1 as ::core::ffi::c_int);
            i = l;
            j = u - 1 as ::core::ffi::c_int;
            loop {
                loop {
                    i += 1;
                    lua_rawgeti(L, 1 as ::core::ffi::c_int, i);
                    if !(sort_comp(L, -(1 as ::core::ffi::c_int), -(2 as ::core::ffi::c_int)) != 0) {
                        break;
                    }
                    if i >= u {
                        crate::lauxlib::luaL_error(
                            L,
                            b"invalid order function for sorting\0".as_ptr() as *const ::core::ffi::c_char,
                            &[],
                        );
                    }
                    lua_settop(L, -(1 as ::core::ffi::c_int) - 1 as ::core::ffi::c_int);
                }
                loop {
                    j -= 1;
                    lua_rawgeti(L, 1 as ::core::ffi::c_int, j);
                    if !(sort_comp(L, -(3 as ::core::ffi::c_int), -(1 as ::core::ffi::c_int)) != 0) {
                        break;
                    }
                    if j <= l {
                        crate::lauxlib::luaL_error(
                            L,
                            b"invalid order function for sorting\0".as_ptr() as *const ::core::ffi::c_char,
                            &[],
                        );
                    }
                    lua_settop(L, -(1 as ::core::ffi::c_int) - 1 as ::core::ffi::c_int);
                }
                if j < i {
                    lua_settop(L, -(3 as ::core::ffi::c_int) - 1 as ::core::ffi::c_int);
                    break;
                } else {
                    set2(L, i, j);
                }
            }
            lua_rawgeti(L, 1 as ::core::ffi::c_int, u - 1 as ::core::ffi::c_int);
            lua_rawgeti(L, 1 as ::core::ffi::c_int, i);
            set2(L, u - 1 as ::core::ffi::c_int, i);
            if i - l < u - i {
                j = l;
                i = i - 1 as ::core::ffi::c_int;
                l = i + 2 as ::core::ffi::c_int;
            } else {
                j = i + 1 as ::core::ffi::c_int;
                i = u;
                u = j - 2 as ::core::ffi::c_int;
            }
            auxsort(L, j, i);
        }
    }
}
unsafe extern "C" fn sort(mut L: *mut lua_State) -> ::core::ffi::c_int {
    unsafe {
        luaL_checktype(L, 1 as ::core::ffi::c_int, 5 as ::core::ffi::c_int);
        let mut n: ::core::ffi::c_int = luaL_len(L, 1 as ::core::ffi::c_int);
        luaL_checkstack(
            L,
            40 as ::core::ffi::c_int,
            b"\0".as_ptr() as *const ::core::ffi::c_char,
        );
        if !(lua_type(L, 2 as ::core::ffi::c_int) <= 0 as ::core::ffi::c_int) {
            luaL_checktype(L, 2 as ::core::ffi::c_int, 6 as ::core::ffi::c_int);
        }
        lua_settop(L, 2 as ::core::ffi::c_int);
        auxsort(L, 1 as ::core::ffi::c_int, n);
        return 0 as ::core::ffi::c_int;
    }
}
static mut tab_funcs: [luaL_Reg; 9] = [
    luaL_Reg {
        name: b"concat\0".as_ptr() as *const ::core::ffi::c_char,
        func: Some(tconcat as unsafe extern "C" fn(*mut lua_State) -> ::core::ffi::c_int),
    },
    luaL_Reg {
        name: b"pairs_concat\0".as_ptr() as *const ::core::ffi::c_char,
        func: Some(tpairsconcat as unsafe extern "C" fn(*mut lua_State) -> ::core::ffi::c_int),
    },
    luaL_Reg {
        name: b"maxn\0".as_ptr() as *const ::core::ffi::c_char,
        func: Some(maxn as unsafe extern "C" fn(*mut lua_State) -> ::core::ffi::c_int),
    },
    luaL_Reg {
        name: b"insert\0".as_ptr() as *const ::core::ffi::c_char,
        func: Some(tinsert as unsafe extern "C" fn(*mut lua_State) -> ::core::ffi::c_int),
    },
    luaL_Reg {
        name: b"pack\0".as_ptr() as *const ::core::ffi::c_char,
        func: Some(pack as unsafe extern "C" fn(*mut lua_State) -> ::core::ffi::c_int),
    },
    luaL_Reg {
        name: b"unpack\0".as_ptr() as *const ::core::ffi::c_char,
        func: Some(unpack as unsafe extern "C" fn(*mut lua_State) -> ::core::ffi::c_int),
    },
    luaL_Reg {
        name: b"remove\0".as_ptr() as *const ::core::ffi::c_char,
        func: Some(tremove as unsafe extern "C" fn(*mut lua_State) -> ::core::ffi::c_int),
    },
    luaL_Reg {
        name: b"sort\0".as_ptr() as *const ::core::ffi::c_char,
        func: Some(sort as unsafe extern "C" fn(*mut lua_State) -> ::core::ffi::c_int),
    },
    luaL_Reg {
        name: ::core::ptr::null::<::core::ffi::c_char>(),
        func: None,
    },
];
#[no_mangle]
pub unsafe extern "C" fn luaopen_table(mut L: *mut lua_State) -> ::core::ffi::c_int {
    unsafe {
        lua_createtable(
            L,
            0 as ::core::ffi::c_int,
            (::core::mem::size_of::<[luaL_Reg; 9]>() as usize)
                .wrapping_div(::core::mem::size_of::<luaL_Reg>() as usize)
                .wrapping_sub(1 as usize) as ::core::ffi::c_int,
        );
        luaL_setfuncs(
            L,
            &raw const tab_funcs as *const luaL_Reg,
            0 as ::core::ffi::c_int,
        );
        lua_getfield(
            L,
            -(1 as ::core::ffi::c_int),
            b"unpack\0".as_ptr() as *const ::core::ffi::c_char,
        );
        lua_setglobal(L, b"unpack\0".as_ptr() as *const ::core::ffi::c_char);
        return 1 as ::core::ffi::c_int;
    }
}
