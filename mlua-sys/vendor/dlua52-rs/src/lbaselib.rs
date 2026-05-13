use crate::ffi::c::{strspn, toupper};
use crate::ffi::lua_api::{
    luaL_argerror, luaL_checkany, luaL_checkinteger, luaL_checklstring, luaL_checkoption, luaL_checkstack,
    luaL_checktype, luaL_getmetafield, luaL_loadbufferx, luaL_optinteger, luaL_optlstring, luaL_setfuncs,
    luaL_tolstring, luaL_where, lua_callk, lua_checkstack, lua_concat, lua_copy, lua_error, lua_gc,
    lua_getctx, lua_getglobal, lua_getmetatable, lua_gettop, lua_insert,
    lua_isstringornumberconvertabletostring, lua_load, lua_next, lua_pcallk, lua_pushboolean,
    lua_pushcclosure, lua_pushinteger, lua_pushlstring, lua_pushnil, lua_pushnumber, lua_pushstring,
    lua_pushvalue, lua_rawequal, lua_rawget, lua_rawgeti, lua_rawlen, lua_rawset, lua_replace, lua_setfield,
    lua_setmetatable, lua_settop, lua_setupvalue, lua_toboolean, lua_tolstring, lua_tonumberx, lua_type,
    lua_typename,
};
pub use crate::lauxlib::luaL_Reg;
pub use crate::ldo::{lua_CFunction, lua_Number, lua_Reader, lua_State, ptrdiff_t, size_t};
pub use crate::lua_types::lua_Integer;
unsafe extern "C" fn luaB_print(mut L: *mut lua_State) -> ::core::ffi::c_int {
    unsafe {
        let mut n: ::core::ffi::c_int = lua_gettop(L);
        let mut i: ::core::ffi::c_int = 0;
        lua_getglobal(L, b"tostring\0".as_ptr() as *const ::core::ffi::c_char);
        i = 1 as ::core::ffi::c_int;
        while i <= n {
            let mut s: *const ::core::ffi::c_char = ::core::ptr::null::<::core::ffi::c_char>();
            let mut l: size_t = 0;
            lua_pushvalue(L, -(1 as ::core::ffi::c_int));
            lua_pushvalue(L, i);
            lua_callk(
                L,
                1 as ::core::ffi::c_int,
                1 as ::core::ffi::c_int,
                0 as ::core::ffi::c_int,
                None,
            );
            s = lua_tolstring(L, -(1 as ::core::ffi::c_int), &raw mut l);
            if s.is_null() {
                return crate::lauxlib::luaL_error(
                    L,
                    b"'tostring' must return a string to 'print'\0".as_ptr() as *const ::core::ffi::c_char,
                    &[],
                );
            }
            if i > 1 as ::core::ffi::c_int {
                crate::native_io::lua_writestring(b"\t".as_ptr() as *const ::core::ffi::c_char, 1 as usize);
            }
            crate::native_io::lua_writestring(s, l as usize);
            lua_settop(L, -(1 as ::core::ffi::c_int) - 1 as ::core::ffi::c_int);
            i += 1;
        }
        crate::native_io::lua_writeline();
        return 0 as ::core::ffi::c_int;
    }
}
unsafe extern "C" fn luaB_tonumber(mut L: *mut lua_State) -> ::core::ffi::c_int {
    unsafe {
        if lua_type(L, 2 as ::core::ffi::c_int) <= 0 as ::core::ffi::c_int {
            let mut isnum: ::core::ffi::c_int = 0;
            let mut n: lua_Number = lua_tonumberx(L, 1 as ::core::ffi::c_int, &raw mut isnum);
            if isnum != 0 {
                lua_pushnumber(L, n);
                return 1 as ::core::ffi::c_int;
            }
            luaL_checkany(L, 1 as ::core::ffi::c_int);
        } else {
            let mut l: size_t = 0;
            let mut s: *const ::core::ffi::c_char = luaL_checklstring(L, 1 as ::core::ffi::c_int, &raw mut l);
            let mut e: *const ::core::ffi::c_char = s.offset(l as isize);
            let mut base: ::core::ffi::c_int =
                luaL_checkinteger(L, 2 as ::core::ffi::c_int) as ::core::ffi::c_int;
            let mut neg: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
            (2 as ::core::ffi::c_int <= base && base <= 36 as ::core::ffi::c_int
                || luaL_argerror(
                    L,
                    2 as ::core::ffi::c_int,
                    b"base out of range\0".as_ptr() as *const ::core::ffi::c_char,
                ) != 0) as ::core::ffi::c_int;
            s = s.offset(strspn(s, b" \x0C\n\r\t\x0B\0".as_ptr() as *const ::core::ffi::c_char) as isize);
            if *s as ::core::ffi::c_int == '-' as i32 {
                s = s.offset(1);
                neg = 1 as ::core::ffi::c_int;
            } else if *s as ::core::ffi::c_int == '+' as i32 {
                s = s.offset(1);
            }
            if crate::ascii_ctype::is_alnum(*s as ::core::ffi::c_uchar as ::core::ffi::c_int) {
                let mut n_0: lua_Number = 0 as ::core::ffi::c_int as lua_Number;
                loop {
                    let mut digit: ::core::ffi::c_int =
                        if crate::ascii_ctype::is_digit(*s as ::core::ffi::c_uchar as ::core::ffi::c_int) {
                            *s as ::core::ffi::c_int - '0' as i32
                        } else {
                            toupper(*s as ::core::ffi::c_uchar as ::core::ffi::c_int) - 'A' as i32
                                + 10 as ::core::ffi::c_int
                        };
                    if digit >= base {
                        break;
                    }
                    n_0 = n_0 * base as lua_Number + digit as lua_Number;
                    s = s.offset(1);
                    if !crate::ascii_ctype::is_alnum(*s as ::core::ffi::c_uchar as ::core::ffi::c_int) {
                        break;
                    }
                }
                s = s.offset(strspn(s, b" \x0C\n\r\t\x0B\0".as_ptr() as *const ::core::ffi::c_char) as isize);
                if s == e {
                    lua_pushnumber(L, if neg != 0 { -n_0 } else { n_0 });
                    return 1 as ::core::ffi::c_int;
                }
            }
        }
        lua_pushnil(L);
        return 1 as ::core::ffi::c_int;
    }
}
unsafe extern "C" fn luaB_error(mut L: *mut lua_State) -> ::core::ffi::c_int {
    unsafe {
        let mut level: ::core::ffi::c_int =
            luaL_optinteger(L, 2 as ::core::ffi::c_int, 1 as lua_Integer) as ::core::ffi::c_int;
        lua_settop(L, 1 as ::core::ffi::c_int);
        if lua_isstringornumberconvertabletostring(L, 1 as ::core::ffi::c_int) != 0
            && level > 0 as ::core::ffi::c_int
        {
            luaL_where(L, level);
            lua_pushvalue(L, 1 as ::core::ffi::c_int);
            lua_concat(L, 2 as ::core::ffi::c_int);
        }
        return lua_error(L);
    }
}
unsafe extern "C" fn luaB_getmetatable(mut L: *mut lua_State) -> ::core::ffi::c_int {
    unsafe {
        luaL_checkany(L, 1 as ::core::ffi::c_int);
        if lua_getmetatable(L, 1 as ::core::ffi::c_int) == 0 {
            lua_pushnil(L);
            return 1 as ::core::ffi::c_int;
        }
        luaL_getmetafield(
            L,
            1 as ::core::ffi::c_int,
            b"__metatable\0".as_ptr() as *const ::core::ffi::c_char,
        );
        return 1 as ::core::ffi::c_int;
    }
}
unsafe extern "C" fn luaB_setmetatable(mut L: *mut lua_State) -> ::core::ffi::c_int {
    unsafe {
        let mut t: ::core::ffi::c_int = lua_type(L, 2 as ::core::ffi::c_int);
        luaL_checktype(L, 1 as ::core::ffi::c_int, 5 as ::core::ffi::c_int);
        if t != 0 as ::core::ffi::c_int && t != 5 as ::core::ffi::c_int {
            let mut msg: *const ::core::ffi::c_char = crate::lapi::lua_pushfstring(
                L,
                b"nil or table expected got %s\0".as_ptr() as *const ::core::ffi::c_char,
                &[crate::fmtargs::LuaFmtArg::Str(
                    lua_typename(L, lua_type(L, 2 as ::core::ffi::c_int)) as *const ::core::ffi::c_char,
                )],
            );
            luaL_argerror(L, 2 as ::core::ffi::c_int, msg);
        }
        if luaL_getmetafield(
            L,
            1 as ::core::ffi::c_int,
            b"__metatable\0".as_ptr() as *const ::core::ffi::c_char,
        ) != 0
        {
            return crate::lauxlib::luaL_error(
                L,
                b"cannot change a protected metatable\0".as_ptr() as *const ::core::ffi::c_char,
                &[],
            );
        }
        lua_settop(L, 2 as ::core::ffi::c_int);
        lua_setmetatable(L, 1 as ::core::ffi::c_int);
        return 1 as ::core::ffi::c_int;
    }
}
unsafe extern "C" fn luaB_rawequal(mut L: *mut lua_State) -> ::core::ffi::c_int {
    unsafe {
        luaL_checkany(L, 1 as ::core::ffi::c_int);
        luaL_checkany(L, 2 as ::core::ffi::c_int);
        lua_pushboolean(
            L,
            lua_rawequal(L, 1 as ::core::ffi::c_int, 2 as ::core::ffi::c_int),
        );
        return 1 as ::core::ffi::c_int;
    }
}
unsafe extern "C" fn luaB_rawlen(mut L: *mut lua_State) -> ::core::ffi::c_int {
    unsafe {
        let mut t: ::core::ffi::c_int = lua_type(L, 1 as ::core::ffi::c_int);
        (t == 5 as ::core::ffi::c_int
            || t == 4 as ::core::ffi::c_int
            || luaL_argerror(
                L,
                1 as ::core::ffi::c_int,
                b"table or string expected\0".as_ptr() as *const ::core::ffi::c_char,
            ) != 0) as ::core::ffi::c_int;
        lua_pushinteger(L, lua_rawlen(L, 1 as ::core::ffi::c_int) as lua_Integer);
        return 1 as ::core::ffi::c_int;
    }
}
unsafe extern "C" fn luaB_rawget(mut L: *mut lua_State) -> ::core::ffi::c_int {
    unsafe {
        luaL_checktype(L, 1 as ::core::ffi::c_int, 5 as ::core::ffi::c_int);
        luaL_checkany(L, 2 as ::core::ffi::c_int);
        lua_settop(L, 2 as ::core::ffi::c_int);
        lua_rawget(L, 1 as ::core::ffi::c_int);
        return 1 as ::core::ffi::c_int;
    }
}
unsafe extern "C" fn luaB_rawset(mut L: *mut lua_State) -> ::core::ffi::c_int {
    unsafe {
        luaL_checktype(L, 1 as ::core::ffi::c_int, 5 as ::core::ffi::c_int);
        luaL_checkany(L, 2 as ::core::ffi::c_int);
        luaL_checkany(L, 3 as ::core::ffi::c_int);
        lua_settop(L, 3 as ::core::ffi::c_int);
        lua_rawset(L, 1 as ::core::ffi::c_int);
        return 1 as ::core::ffi::c_int;
    }
}
unsafe extern "C" fn luaB_collectgarbage(mut L: *mut lua_State) -> ::core::ffi::c_int {
    unsafe {
        static mut opts: [*const ::core::ffi::c_char; 12] = [
            b"stop\0".as_ptr() as *const ::core::ffi::c_char,
            b"restart\0".as_ptr() as *const ::core::ffi::c_char,
            b"collect\0".as_ptr() as *const ::core::ffi::c_char,
            b"count\0".as_ptr() as *const ::core::ffi::c_char,
            b"step\0".as_ptr() as *const ::core::ffi::c_char,
            b"setpause\0".as_ptr() as *const ::core::ffi::c_char,
            b"setstepmul\0".as_ptr() as *const ::core::ffi::c_char,
            b"setmajorinc\0".as_ptr() as *const ::core::ffi::c_char,
            b"isrunning\0".as_ptr() as *const ::core::ffi::c_char,
            b"generational\0".as_ptr() as *const ::core::ffi::c_char,
            b"incremental\0".as_ptr() as *const ::core::ffi::c_char,
            ::core::ptr::null::<::core::ffi::c_char>(),
        ];
        static mut optsnum: [::core::ffi::c_int; 11] = [
            0 as ::core::ffi::c_int,
            1 as ::core::ffi::c_int,
            2 as ::core::ffi::c_int,
            3 as ::core::ffi::c_int,
            5 as ::core::ffi::c_int,
            6 as ::core::ffi::c_int,
            7 as ::core::ffi::c_int,
            8 as ::core::ffi::c_int,
            9 as ::core::ffi::c_int,
            10 as ::core::ffi::c_int,
            11 as ::core::ffi::c_int,
        ];
        let mut o: ::core::ffi::c_int = optsnum[luaL_checkoption(
            L,
            1 as ::core::ffi::c_int,
            b"collect\0".as_ptr() as *const ::core::ffi::c_char,
            &raw const opts as *const *const ::core::ffi::c_char,
        ) as usize];
        let mut ex: ::core::ffi::c_int =
            luaL_optinteger(L, 2 as ::core::ffi::c_int, 0 as lua_Integer) as ::core::ffi::c_int;
        let mut res: ::core::ffi::c_int = lua_gc(L, o, ex);
        match o {
            3 => {
                let mut b: ::core::ffi::c_int = lua_gc(L, 4 as ::core::ffi::c_int, 0 as ::core::ffi::c_int);
                lua_pushnumber(
                    L,
                    res as lua_Number + b as lua_Number / 1024 as ::core::ffi::c_int as lua_Number,
                );
                lua_pushinteger(L, b as lua_Integer);
                return 2 as ::core::ffi::c_int;
            }
            5 | 9 => {
                lua_pushboolean(L, res);
                return 1 as ::core::ffi::c_int;
            }
            _ => {
                lua_pushinteger(L, res as lua_Integer);
                return 1 as ::core::ffi::c_int;
            }
        };
    }
}
unsafe extern "C" fn luaB_type(mut L: *mut lua_State) -> ::core::ffi::c_int {
    unsafe {
        luaL_checkany(L, 1 as ::core::ffi::c_int);
        lua_pushstring(L, lua_typename(L, lua_type(L, 1 as ::core::ffi::c_int)));
        return 1 as ::core::ffi::c_int;
    }
}
unsafe extern "C" fn pairsmeta(
    mut L: *mut lua_State,
    mut method: *const ::core::ffi::c_char,
    mut iszero: ::core::ffi::c_int,
    mut iter: lua_CFunction,
) -> ::core::ffi::c_int {
    unsafe {
        if luaL_getmetafield(L, 1 as ::core::ffi::c_int, method) == 0 {
            luaL_checktype(L, 1 as ::core::ffi::c_int, 5 as ::core::ffi::c_int);
            lua_pushcclosure(L, iter, 0 as ::core::ffi::c_int);
            lua_pushvalue(L, 1 as ::core::ffi::c_int);
            if iszero != 0 {
                lua_pushinteger(L, 0 as lua_Integer);
            } else {
                lua_pushnil(L);
            }
        } else {
            lua_pushvalue(L, 1 as ::core::ffi::c_int);
            lua_callk(
                L,
                1 as ::core::ffi::c_int,
                3 as ::core::ffi::c_int,
                0 as ::core::ffi::c_int,
                None,
            );
        }
        return 3 as ::core::ffi::c_int;
    }
}
unsafe extern "C" fn luaB_next(mut L: *mut lua_State) -> ::core::ffi::c_int {
    unsafe {
        luaL_checktype(L, 1 as ::core::ffi::c_int, 5 as ::core::ffi::c_int);
        lua_settop(L, 2 as ::core::ffi::c_int);
        if lua_next(L, 1 as ::core::ffi::c_int) != 0 {
            return 2 as ::core::ffi::c_int;
        } else {
            lua_pushnil(L);
            return 1 as ::core::ffi::c_int;
        };
    }
}
unsafe extern "C" fn luaB_pairs(mut L: *mut lua_State) -> ::core::ffi::c_int {
    unsafe {
        return pairsmeta(
            L,
            b"__pairs\0".as_ptr() as *const ::core::ffi::c_char,
            0 as ::core::ffi::c_int,
            Some(luaB_next as unsafe extern "C" fn(*mut lua_State) -> ::core::ffi::c_int),
        );
    }
}
unsafe extern "C" fn ipairsaux(mut L: *mut lua_State) -> ::core::ffi::c_int {
    unsafe {
        let mut i: ::core::ffi::c_int = luaL_checkinteger(L, 2 as ::core::ffi::c_int) as ::core::ffi::c_int;
        luaL_checktype(L, 1 as ::core::ffi::c_int, 5 as ::core::ffi::c_int);
        i += 1;
        lua_pushinteger(L, i as lua_Integer);
        lua_rawgeti(L, 1 as ::core::ffi::c_int, i);
        return if lua_type(L, -(1 as ::core::ffi::c_int)) == 0 as ::core::ffi::c_int {
            1 as ::core::ffi::c_int
        } else {
            2 as ::core::ffi::c_int
        };
    }
}
unsafe extern "C" fn luaB_ipairs(mut L: *mut lua_State) -> ::core::ffi::c_int {
    unsafe {
        return pairsmeta(
            L,
            b"__ipairs\0".as_ptr() as *const ::core::ffi::c_char,
            1 as ::core::ffi::c_int,
            Some(ipairsaux as unsafe extern "C" fn(*mut lua_State) -> ::core::ffi::c_int),
        );
    }
}
unsafe extern "C" fn load_aux(
    mut L: *mut lua_State,
    mut status: ::core::ffi::c_int,
    mut envidx: ::core::ffi::c_int,
) -> ::core::ffi::c_int {
    unsafe {
        if status == 0 as ::core::ffi::c_int {
            if envidx != 0 as ::core::ffi::c_int {
                lua_pushvalue(L, envidx);
                if lua_setupvalue(L, -(2 as ::core::ffi::c_int), 1 as ::core::ffi::c_int).is_null() {
                    lua_settop(L, -(1 as ::core::ffi::c_int) - 1 as ::core::ffi::c_int);
                }
            }
            return 1 as ::core::ffi::c_int;
        } else {
            lua_pushnil(L);
            lua_insert(L, -(2 as ::core::ffi::c_int));
            return 2 as ::core::ffi::c_int;
        };
    }
}
unsafe extern "C" fn generic_reader(
    mut L: *mut lua_State,
    _ud: *mut ::core::ffi::c_void,
    mut size: *mut size_t,
) -> *const ::core::ffi::c_char {
    unsafe {
        luaL_checkstack(
            L,
            2 as ::core::ffi::c_int,
            b"too many nested functions\0".as_ptr() as *const ::core::ffi::c_char,
        );
        lua_pushvalue(L, 1 as ::core::ffi::c_int);
        lua_callk(
            L,
            0 as ::core::ffi::c_int,
            1 as ::core::ffi::c_int,
            0 as ::core::ffi::c_int,
            None,
        );
        if lua_type(L, -(1 as ::core::ffi::c_int)) == 0 as ::core::ffi::c_int {
            lua_settop(L, -(1 as ::core::ffi::c_int) - 1 as ::core::ffi::c_int);
            *size = 0 as size_t;
            return ::core::ptr::null::<::core::ffi::c_char>();
        } else if lua_isstringornumberconvertabletostring(L, -(1 as ::core::ffi::c_int)) == 0 {
            crate::lauxlib::luaL_error(
                L,
                b"reader function must return a string\0".as_ptr() as *const ::core::ffi::c_char,
                &[],
            );
        }
        lua_replace(L, 5 as ::core::ffi::c_int);
        return lua_tolstring(L, 5 as ::core::ffi::c_int, size);
    }
}
unsafe extern "C" fn luaB_load(mut L: *mut lua_State) -> ::core::ffi::c_int {
    unsafe {
        let mut status: ::core::ffi::c_int = 0;
        let mut l: size_t = 0;
        let mut s: *const ::core::ffi::c_char = lua_tolstring(L, 1 as ::core::ffi::c_int, &raw mut l);
        let mut env: ::core::ffi::c_int =
            if !(lua_type(L, 4 as ::core::ffi::c_int) == -(1 as ::core::ffi::c_int)) {
                4 as ::core::ffi::c_int
            } else {
                0 as ::core::ffi::c_int
            };
        if !s.is_null() {
            let mut chunkname: *const ::core::ffi::c_char =
                luaL_optlstring(L, 2 as ::core::ffi::c_int, s, ::core::ptr::null_mut::<size_t>());
            status = luaL_loadbufferx(L, s, l, chunkname, b"t\0".as_ptr() as *const ::core::ffi::c_char);
        } else {
            let mut chunkname_0: *const ::core::ffi::c_char = luaL_optlstring(
                L,
                2 as ::core::ffi::c_int,
                b"=(load)\0".as_ptr() as *const ::core::ffi::c_char,
                ::core::ptr::null_mut::<size_t>(),
            );
            luaL_checktype(L, 1 as ::core::ffi::c_int, 6 as ::core::ffi::c_int);
            lua_settop(L, 5 as ::core::ffi::c_int);
            status = lua_load(
                L,
                Some(
                    generic_reader
                        as unsafe extern "C" fn(
                            *mut lua_State,
                            *mut ::core::ffi::c_void,
                            *mut size_t,
                        ) -> *const ::core::ffi::c_char,
                ),
                ::core::ptr::null_mut::<::core::ffi::c_void>(),
                chunkname_0,
                b"t\0".as_ptr() as *const ::core::ffi::c_char,
            );
        }
        return load_aux(L, status, env);
    }
}
unsafe extern "C" fn luaB_assert(mut L: *mut lua_State) -> ::core::ffi::c_int {
    unsafe {
        if lua_toboolean(L, 1 as ::core::ffi::c_int) == 0 {
            return crate::lauxlib::luaL_error(
                L,
                b"%s\0".as_ptr() as *const ::core::ffi::c_char,
                &[crate::fmtargs::LuaFmtArg::Str(luaL_optlstring(
                    L,
                    2 as ::core::ffi::c_int,
                    b"assertion failed!\0".as_ptr() as *const ::core::ffi::c_char,
                    ::core::ptr::null_mut::<size_t>(),
                )
                    as *const ::core::ffi::c_char)],
            );
        }
        return lua_gettop(L);
    }
}
unsafe extern "C" fn luaB_select(mut L: *mut lua_State) -> ::core::ffi::c_int {
    unsafe {
        let mut n: ::core::ffi::c_int = lua_gettop(L);
        if lua_type(L, 1 as ::core::ffi::c_int) == 4 as ::core::ffi::c_int
            && *lua_tolstring(L, 1 as ::core::ffi::c_int, ::core::ptr::null_mut::<size_t>())
                as ::core::ffi::c_int
                == '#' as i32
        {
            lua_pushinteger(L, (n - 1 as ::core::ffi::c_int) as lua_Integer);
            return 1 as ::core::ffi::c_int;
        } else {
            let mut i: ::core::ffi::c_int =
                luaL_checkinteger(L, 1 as ::core::ffi::c_int) as ::core::ffi::c_int;
            if i < 0 as ::core::ffi::c_int {
                i = n + i;
            } else if i > n {
                i = n;
            }
            (1 as ::core::ffi::c_int <= i
                || luaL_argerror(
                    L,
                    1 as ::core::ffi::c_int,
                    b"index out of range\0".as_ptr() as *const ::core::ffi::c_char,
                ) != 0) as ::core::ffi::c_int;
            return n - i;
        };
    }
}
unsafe extern "C" fn finishpcall(
    mut L: *mut lua_State,
    mut status: ::core::ffi::c_int,
) -> ::core::ffi::c_int {
    unsafe {
        if lua_checkstack(L, 1 as ::core::ffi::c_int) == 0 {
            lua_settop(L, 0 as ::core::ffi::c_int);
            lua_pushboolean(L, 0 as ::core::ffi::c_int);
            lua_pushstring(L, b"stack overflow\0".as_ptr() as *const ::core::ffi::c_char);
            return 2 as ::core::ffi::c_int;
        }
        lua_pushboolean(L, status);
        lua_replace(L, 1 as ::core::ffi::c_int);
        return lua_gettop(L);
    }
}
unsafe extern "C" fn pcallcont(mut L: *mut lua_State) -> ::core::ffi::c_int {
    unsafe {
        let mut status: ::core::ffi::c_int = lua_getctx(L, ::core::ptr::null_mut::<::core::ffi::c_int>());
        return finishpcall(L, (status == 1 as ::core::ffi::c_int) as ::core::ffi::c_int);
    }
}
unsafe extern "C" fn luaB_pcall(mut L: *mut lua_State) -> ::core::ffi::c_int {
    unsafe {
        let mut status: ::core::ffi::c_int = 0;
        luaL_checkany(L, 1 as ::core::ffi::c_int);
        lua_pushnil(L);
        lua_insert(L, 1 as ::core::ffi::c_int);
        status = lua_pcallk(
            L,
            lua_gettop(L) - 2 as ::core::ffi::c_int,
            -(1 as ::core::ffi::c_int),
            0 as ::core::ffi::c_int,
            0 as ::core::ffi::c_int,
            Some(pcallcont as unsafe extern "C" fn(*mut lua_State) -> ::core::ffi::c_int),
        );
        return finishpcall(L, (status == 0 as ::core::ffi::c_int) as ::core::ffi::c_int);
    }
}
unsafe extern "C" fn luaB_xpcall(mut L: *mut lua_State) -> ::core::ffi::c_int {
    unsafe {
        let mut status: ::core::ffi::c_int = 0;
        let mut n: ::core::ffi::c_int = lua_gettop(L);
        (n >= 2 as ::core::ffi::c_int
            || luaL_argerror(
                L,
                2 as ::core::ffi::c_int,
                b"value expected\0".as_ptr() as *const ::core::ffi::c_char,
            ) != 0) as ::core::ffi::c_int;
        lua_pushvalue(L, 1 as ::core::ffi::c_int);
        lua_copy(L, 2 as ::core::ffi::c_int, 1 as ::core::ffi::c_int);
        lua_replace(L, 2 as ::core::ffi::c_int);
        status = lua_pcallk(
            L,
            n - 2 as ::core::ffi::c_int,
            -(1 as ::core::ffi::c_int),
            1 as ::core::ffi::c_int,
            0 as ::core::ffi::c_int,
            Some(pcallcont as unsafe extern "C" fn(*mut lua_State) -> ::core::ffi::c_int),
        );
        return finishpcall(L, (status == 0 as ::core::ffi::c_int) as ::core::ffi::c_int);
    }
}
unsafe extern "C" fn luaB_tostring(mut L: *mut lua_State) -> ::core::ffi::c_int {
    unsafe {
        luaL_checkany(L, 1 as ::core::ffi::c_int);
        luaL_tolstring(L, 1 as ::core::ffi::c_int, ::core::ptr::null_mut::<size_t>());
        return 1 as ::core::ffi::c_int;
    }
}
static mut base_funcs: [luaL_Reg; 22] = [
    luaL_Reg {
        name: b"assert\0".as_ptr() as *const ::core::ffi::c_char,
        func: Some(luaB_assert as unsafe extern "C" fn(*mut lua_State) -> ::core::ffi::c_int),
    },
    luaL_Reg {
        name: b"collectgarbage\0".as_ptr() as *const ::core::ffi::c_char,
        func: Some(luaB_collectgarbage as unsafe extern "C" fn(*mut lua_State) -> ::core::ffi::c_int),
    },
    luaL_Reg {
        name: b"error\0".as_ptr() as *const ::core::ffi::c_char,
        func: Some(luaB_error as unsafe extern "C" fn(*mut lua_State) -> ::core::ffi::c_int),
    },
    luaL_Reg {
        name: b"getmetatable\0".as_ptr() as *const ::core::ffi::c_char,
        func: Some(luaB_getmetatable as unsafe extern "C" fn(*mut lua_State) -> ::core::ffi::c_int),
    },
    luaL_Reg {
        name: b"ipairs\0".as_ptr() as *const ::core::ffi::c_char,
        func: Some(luaB_ipairs as unsafe extern "C" fn(*mut lua_State) -> ::core::ffi::c_int),
    },
    luaL_Reg {
        name: b"load\0".as_ptr() as *const ::core::ffi::c_char,
        func: Some(luaB_load as unsafe extern "C" fn(*mut lua_State) -> ::core::ffi::c_int),
    },
    luaL_Reg {
        name: b"loadstring\0".as_ptr() as *const ::core::ffi::c_char,
        func: Some(luaB_load as unsafe extern "C" fn(*mut lua_State) -> ::core::ffi::c_int),
    },
    luaL_Reg {
        name: b"next\0".as_ptr() as *const ::core::ffi::c_char,
        func: Some(luaB_next as unsafe extern "C" fn(*mut lua_State) -> ::core::ffi::c_int),
    },
    luaL_Reg {
        name: b"pairs\0".as_ptr() as *const ::core::ffi::c_char,
        func: Some(luaB_pairs as unsafe extern "C" fn(*mut lua_State) -> ::core::ffi::c_int),
    },
    luaL_Reg {
        name: b"pcall\0".as_ptr() as *const ::core::ffi::c_char,
        func: Some(luaB_pcall as unsafe extern "C" fn(*mut lua_State) -> ::core::ffi::c_int),
    },
    luaL_Reg {
        name: b"print\0".as_ptr() as *const ::core::ffi::c_char,
        func: Some(luaB_print as unsafe extern "C" fn(*mut lua_State) -> ::core::ffi::c_int),
    },
    luaL_Reg {
        name: b"rawequal\0".as_ptr() as *const ::core::ffi::c_char,
        func: Some(luaB_rawequal as unsafe extern "C" fn(*mut lua_State) -> ::core::ffi::c_int),
    },
    luaL_Reg {
        name: b"rawlen\0".as_ptr() as *const ::core::ffi::c_char,
        func: Some(luaB_rawlen as unsafe extern "C" fn(*mut lua_State) -> ::core::ffi::c_int),
    },
    luaL_Reg {
        name: b"rawget\0".as_ptr() as *const ::core::ffi::c_char,
        func: Some(luaB_rawget as unsafe extern "C" fn(*mut lua_State) -> ::core::ffi::c_int),
    },
    luaL_Reg {
        name: b"rawset\0".as_ptr() as *const ::core::ffi::c_char,
        func: Some(luaB_rawset as unsafe extern "C" fn(*mut lua_State) -> ::core::ffi::c_int),
    },
    luaL_Reg {
        name: b"select\0".as_ptr() as *const ::core::ffi::c_char,
        func: Some(luaB_select as unsafe extern "C" fn(*mut lua_State) -> ::core::ffi::c_int),
    },
    luaL_Reg {
        name: b"setmetatable\0".as_ptr() as *const ::core::ffi::c_char,
        func: Some(luaB_setmetatable as unsafe extern "C" fn(*mut lua_State) -> ::core::ffi::c_int),
    },
    luaL_Reg {
        name: b"tonumber\0".as_ptr() as *const ::core::ffi::c_char,
        func: Some(luaB_tonumber as unsafe extern "C" fn(*mut lua_State) -> ::core::ffi::c_int),
    },
    luaL_Reg {
        name: b"tostring\0".as_ptr() as *const ::core::ffi::c_char,
        func: Some(luaB_tostring as unsafe extern "C" fn(*mut lua_State) -> ::core::ffi::c_int),
    },
    luaL_Reg {
        name: b"type\0".as_ptr() as *const ::core::ffi::c_char,
        func: Some(luaB_type as unsafe extern "C" fn(*mut lua_State) -> ::core::ffi::c_int),
    },
    luaL_Reg {
        name: b"xpcall\0".as_ptr() as *const ::core::ffi::c_char,
        func: Some(luaB_xpcall as unsafe extern "C" fn(*mut lua_State) -> ::core::ffi::c_int),
    },
    luaL_Reg {
        name: ::core::ptr::null::<::core::ffi::c_char>(),
        func: None,
    },
];
#[no_mangle]
pub unsafe extern "C" fn luaopen_base(mut L: *mut lua_State) -> ::core::ffi::c_int {
    unsafe {
        lua_rawgeti(
            L,
            -(1000000 as ::core::ffi::c_int) - 1000 as ::core::ffi::c_int,
            2 as ::core::ffi::c_int,
        );
        lua_rawgeti(
            L,
            -(1000000 as ::core::ffi::c_int) - 1000 as ::core::ffi::c_int,
            2 as ::core::ffi::c_int,
        );
        lua_setfield(
            L,
            -(2 as ::core::ffi::c_int),
            b"_G\0".as_ptr() as *const ::core::ffi::c_char,
        );
        luaL_setfuncs(
            L,
            &raw const base_funcs as *const luaL_Reg,
            0 as ::core::ffi::c_int,
        );
        lua_pushlstring(
            L,
            b"Lua 5.2\0".as_ptr() as *const ::core::ffi::c_char,
            (::core::mem::size_of::<[::core::ffi::c_char; 8]>() as size_t)
                .wrapping_div(::core::mem::size_of::<::core::ffi::c_char>() as size_t)
                .wrapping_sub(1 as size_t),
        );
        lua_setfield(
            L,
            -(2 as ::core::ffi::c_int),
            b"_VERSION\0".as_ptr() as *const ::core::ffi::c_char,
        );
        return 1 as ::core::ffi::c_int;
    }
}
