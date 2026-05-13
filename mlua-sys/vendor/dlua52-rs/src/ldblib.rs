use crate::ffi::c::{strchr, strcmp, strlen};
use crate::ffi::lua_api::{
    luaL_argerror, luaL_checkany, luaL_checkinteger, luaL_checklstring, luaL_checktype, luaL_getsubtable,
    luaL_loadbufferx, luaL_optinteger, luaL_optlstring, luaL_setfuncs, luaL_traceback, lua_callk,
    lua_createtable, lua_gethook, lua_gethookcount, lua_gethookmask, lua_getinfo, lua_getlocal,
    lua_getmetatable, lua_getstack, lua_getupvalue, lua_getuservalue, lua_insert, lua_iscfunction,
    lua_isnumberorstringconvertabletonumber, lua_pcallk, lua_pushboolean, lua_pushinteger,
    lua_pushlightuserdata, lua_pushlstring, lua_pushnil, lua_pushstring, lua_pushthread, lua_pushvalue,
    lua_rawget, lua_rawset, lua_remove, lua_setfield, lua_sethook, lua_setlocal, lua_setmetatable,
    lua_settop, lua_setupvalue, lua_setuservalue, lua_tointegerx, lua_tolstring, lua_tothread, lua_type,
    lua_typename, lua_upvalueid, lua_upvaluejoin, lua_xmove,
};
pub use crate::lauxlib::luaL_Reg;
pub use crate::ldo::{lua_CFunction, lua_Debug, lua_Hook, lua_State, ptrdiff_t, size_t, CallInfo};
pub use crate::lua_types::lua_Integer;
unsafe extern "C" fn db_getregistry(mut L: *mut lua_State) -> ::core::ffi::c_int {
    unsafe {
        lua_pushvalue(L, -(1000000 as ::core::ffi::c_int) - 1000 as ::core::ffi::c_int);
        return 1 as ::core::ffi::c_int;
    }
}
unsafe extern "C" fn db_getmetatable(mut L: *mut lua_State) -> ::core::ffi::c_int {
    unsafe {
        luaL_checkany(L, 1 as ::core::ffi::c_int);
        if lua_getmetatable(L, 1 as ::core::ffi::c_int) == 0 {
            lua_pushnil(L);
        }
        return 1 as ::core::ffi::c_int;
    }
}
unsafe extern "C" fn db_setmetatable(mut L: *mut lua_State) -> ::core::ffi::c_int {
    unsafe {
        let mut t: ::core::ffi::c_int = lua_type(L, 2 as ::core::ffi::c_int);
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
        lua_settop(L, 2 as ::core::ffi::c_int);
        lua_setmetatable(L, 1 as ::core::ffi::c_int);
        return 1 as ::core::ffi::c_int;
    }
}
unsafe extern "C" fn db_getuservalue(mut L: *mut lua_State) -> ::core::ffi::c_int {
    unsafe {
        if lua_type(L, 1 as ::core::ffi::c_int) != 7 as ::core::ffi::c_int {
            lua_pushnil(L);
        } else {
            lua_getuservalue(L, 1 as ::core::ffi::c_int);
        }
        return 1 as ::core::ffi::c_int;
    }
}
unsafe extern "C" fn db_setuservalue(mut L: *mut lua_State) -> ::core::ffi::c_int {
    unsafe {
        if lua_type(L, 1 as ::core::ffi::c_int) == 2 as ::core::ffi::c_int {
            luaL_argerror(
                L,
                1 as ::core::ffi::c_int,
                b"full userdata expected, got light userdata\0".as_ptr() as *const ::core::ffi::c_char,
            );
        }
        luaL_checktype(L, 1 as ::core::ffi::c_int, 7 as ::core::ffi::c_int);
        if !(lua_type(L, 2 as ::core::ffi::c_int) <= 0 as ::core::ffi::c_int) {
            luaL_checktype(L, 2 as ::core::ffi::c_int, 5 as ::core::ffi::c_int);
        }
        lua_settop(L, 2 as ::core::ffi::c_int);
        lua_setuservalue(L, 1 as ::core::ffi::c_int);
        return 1 as ::core::ffi::c_int;
    }
}
unsafe extern "C" fn settabss(
    mut L: *mut lua_State,
    mut i: *const ::core::ffi::c_char,
    mut v: *const ::core::ffi::c_char,
) {
    unsafe {
        lua_pushstring(L, v);
        lua_setfield(L, -(2 as ::core::ffi::c_int), i);
    }
}
unsafe extern "C" fn settabsi(
    mut L: *mut lua_State,
    mut i: *const ::core::ffi::c_char,
    mut v: ::core::ffi::c_int,
) {
    unsafe {
        lua_pushinteger(L, v as lua_Integer);
        lua_setfield(L, -(2 as ::core::ffi::c_int), i);
    }
}
unsafe extern "C" fn settabsb(
    mut L: *mut lua_State,
    mut i: *const ::core::ffi::c_char,
    mut v: ::core::ffi::c_int,
) {
    unsafe {
        lua_pushboolean(L, v);
        lua_setfield(L, -(2 as ::core::ffi::c_int), i);
    }
}
unsafe extern "C" fn getthread(mut L: *mut lua_State, mut arg: *mut ::core::ffi::c_int) -> *mut lua_State {
    unsafe {
        if lua_type(L, 1 as ::core::ffi::c_int) == 8 as ::core::ffi::c_int {
            *arg = 1 as ::core::ffi::c_int;
            return lua_tothread(L, 1 as ::core::ffi::c_int);
        } else {
            *arg = 0 as ::core::ffi::c_int;
            return L;
        };
    }
}
unsafe extern "C" fn treatstackoption(
    mut L: *mut lua_State,
    mut L1: *mut lua_State,
    mut fname: *const ::core::ffi::c_char,
) {
    unsafe {
        if L == L1 {
            lua_pushvalue(L, -(2 as ::core::ffi::c_int));
            lua_remove(L, -(3 as ::core::ffi::c_int));
        } else {
            lua_xmove(L1, L, 1 as ::core::ffi::c_int);
        }
        lua_setfield(L, -(2 as ::core::ffi::c_int), fname);
    }
}
unsafe extern "C" fn db_getinfo(mut L: *mut lua_State) -> ::core::ffi::c_int {
    unsafe {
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
        let mut arg: ::core::ffi::c_int = 0;
        let mut L1: *mut lua_State = getthread(L, &raw mut arg);
        let mut options: *const ::core::ffi::c_char = luaL_optlstring(
            L,
            arg + 2 as ::core::ffi::c_int,
            b"flnStu\0".as_ptr() as *const ::core::ffi::c_char,
            ::core::ptr::null_mut::<size_t>(),
        );
        if lua_isnumberorstringconvertabletonumber(L, arg + 1 as ::core::ffi::c_int) != 0 {
            if lua_getstack(
                L1,
                lua_tointegerx(
                    L,
                    arg + 1 as ::core::ffi::c_int,
                    ::core::ptr::null_mut::<::core::ffi::c_int>(),
                ) as ::core::ffi::c_int,
                &raw mut ar,
            ) == 0
            {
                lua_pushnil(L);
                return 1 as ::core::ffi::c_int;
            }
        } else if lua_type(L, arg + 1 as ::core::ffi::c_int) == 6 as ::core::ffi::c_int {
            crate::lapi::lua_pushfstring(
                L,
                b">%s\0".as_ptr() as *const ::core::ffi::c_char,
                &[crate::fmtargs::LuaFmtArg::Str(
                    options as *const ::core::ffi::c_char,
                )],
            );
            options = lua_tolstring(L, -(1 as ::core::ffi::c_int), ::core::ptr::null_mut::<size_t>());
            lua_pushvalue(L, arg + 1 as ::core::ffi::c_int);
            lua_xmove(L, L1, 1 as ::core::ffi::c_int);
        } else {
            return luaL_argerror(
                L,
                arg + 1 as ::core::ffi::c_int,
                b"function or level expected\0".as_ptr() as *const ::core::ffi::c_char,
            );
        }
        if lua_getinfo(L1, options, &raw mut ar) == 0 {
            return luaL_argerror(
                L,
                arg + 2 as ::core::ffi::c_int,
                b"invalid option\0".as_ptr() as *const ::core::ffi::c_char,
            );
        }
        lua_createtable(L, 0 as ::core::ffi::c_int, 2 as ::core::ffi::c_int);
        if !strchr(options, 'S' as i32).is_null() {
            settabss(L, b"source\0".as_ptr() as *const ::core::ffi::c_char, ar.source);
            settabss(
                L,
                b"short_src\0".as_ptr() as *const ::core::ffi::c_char,
                &raw mut ar.short_src as *mut ::core::ffi::c_char,
            );
            settabsi(
                L,
                b"linedefined\0".as_ptr() as *const ::core::ffi::c_char,
                ar.linedefined,
            );
            settabsi(
                L,
                b"lastlinedefined\0".as_ptr() as *const ::core::ffi::c_char,
                ar.lastlinedefined,
            );
            settabss(L, b"what\0".as_ptr() as *const ::core::ffi::c_char, ar.what);
        }
        if !strchr(options, 'l' as i32).is_null() {
            settabsi(
                L,
                b"currentline\0".as_ptr() as *const ::core::ffi::c_char,
                ar.currentline,
            );
        }
        if !strchr(options, 'p' as i32).is_null() {
            settabsi(
                L,
                b"currentpc\0".as_ptr() as *const ::core::ffi::c_char,
                ar.currentpc,
            );
        }
        if !strchr(options, 'u' as i32).is_null() {
            settabsi(
                L,
                b"nups\0".as_ptr() as *const ::core::ffi::c_char,
                ar.nups as ::core::ffi::c_int,
            );
            settabsi(
                L,
                b"nparams\0".as_ptr() as *const ::core::ffi::c_char,
                ar.nparams as ::core::ffi::c_int,
            );
            settabsb(
                L,
                b"isvararg\0".as_ptr() as *const ::core::ffi::c_char,
                ar.isvararg as ::core::ffi::c_int,
            );
        }
        if !strchr(options, 'n' as i32).is_null() {
            settabss(L, b"name\0".as_ptr() as *const ::core::ffi::c_char, ar.name);
            settabss(
                L,
                b"namewhat\0".as_ptr() as *const ::core::ffi::c_char,
                ar.namewhat,
            );
        }
        if !strchr(options, 't' as i32).is_null() {
            settabsb(
                L,
                b"istailcall\0".as_ptr() as *const ::core::ffi::c_char,
                ar.istailcall as ::core::ffi::c_int,
            );
        }
        if !strchr(options, 'L' as i32).is_null() {
            treatstackoption(L, L1, b"activelines\0".as_ptr() as *const ::core::ffi::c_char);
        }
        if !strchr(options, 'f' as i32).is_null() {
            treatstackoption(L, L1, b"func\0".as_ptr() as *const ::core::ffi::c_char);
        }
        return 1 as ::core::ffi::c_int;
    }
}
unsafe extern "C" fn db_getlocal(mut L: *mut lua_State) -> ::core::ffi::c_int {
    unsafe {
        let mut arg: ::core::ffi::c_int = 0;
        let mut L1: *mut lua_State = getthread(L, &raw mut arg);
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
        let mut name: *const ::core::ffi::c_char = ::core::ptr::null::<::core::ffi::c_char>();
        let mut nvar: ::core::ffi::c_int =
            luaL_checkinteger(L, arg + 2 as ::core::ffi::c_int) as ::core::ffi::c_int;
        if lua_type(L, arg + 1 as ::core::ffi::c_int) == 6 as ::core::ffi::c_int {
            lua_pushvalue(L, arg + 1 as ::core::ffi::c_int);
            lua_pushstring(L, lua_getlocal(L, ::core::ptr::null::<lua_Debug>(), nvar));
            return 1 as ::core::ffi::c_int;
        } else {
            if lua_getstack(
                L1,
                luaL_checkinteger(L, arg + 1 as ::core::ffi::c_int) as ::core::ffi::c_int,
                &raw mut ar,
            ) == 0
            {
                return luaL_argerror(
                    L,
                    arg + 1 as ::core::ffi::c_int,
                    b"level out of range\0".as_ptr() as *const ::core::ffi::c_char,
                );
            }
            name = lua_getlocal(L1, &raw mut ar, nvar);
            if !name.is_null() {
                lua_xmove(L1, L, 1 as ::core::ffi::c_int);
                lua_pushstring(L, name);
                lua_pushvalue(L, -(2 as ::core::ffi::c_int));
                return 2 as ::core::ffi::c_int;
            } else {
                lua_pushnil(L);
                return 1 as ::core::ffi::c_int;
            }
        };
    }
}
unsafe extern "C" fn db_setlocal(mut L: *mut lua_State) -> ::core::ffi::c_int {
    unsafe {
        let mut arg: ::core::ffi::c_int = 0;
        let mut L1: *mut lua_State = getthread(L, &raw mut arg);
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
        if lua_getstack(
            L1,
            luaL_checkinteger(L, arg + 1 as ::core::ffi::c_int) as ::core::ffi::c_int,
            &raw mut ar,
        ) == 0
        {
            return luaL_argerror(
                L,
                arg + 1 as ::core::ffi::c_int,
                b"level out of range\0".as_ptr() as *const ::core::ffi::c_char,
            );
        }
        luaL_checkany(L, arg + 3 as ::core::ffi::c_int);
        lua_settop(L, arg + 3 as ::core::ffi::c_int);
        lua_xmove(L, L1, 1 as ::core::ffi::c_int);
        lua_pushstring(
            L,
            lua_setlocal(
                L1,
                &raw mut ar,
                luaL_checkinteger(L, arg + 2 as ::core::ffi::c_int) as ::core::ffi::c_int,
            ),
        );
        return 1 as ::core::ffi::c_int;
    }
}
unsafe extern "C" fn auxupvalue(mut L: *mut lua_State, mut get: ::core::ffi::c_int) -> ::core::ffi::c_int {
    unsafe {
        let mut name: *const ::core::ffi::c_char = ::core::ptr::null::<::core::ffi::c_char>();
        let mut n: ::core::ffi::c_int = luaL_checkinteger(L, 2 as ::core::ffi::c_int) as ::core::ffi::c_int;
        luaL_checktype(L, 1 as ::core::ffi::c_int, 6 as ::core::ffi::c_int);
        if get == 0 && lua_iscfunction(L, 1 as ::core::ffi::c_int) != 0 {
            crate::lauxlib::luaL_error(
                L,
                b"Cannot set upvalue of C function\0".as_ptr() as *const ::core::ffi::c_char,
                &[],
            );
        }
        name = if get != 0 {
            lua_getupvalue(L, 1 as ::core::ffi::c_int, n)
        } else {
            lua_setupvalue(L, 1 as ::core::ffi::c_int, n)
        };
        if name.is_null() {
            return 0 as ::core::ffi::c_int;
        }
        lua_pushstring(L, name);
        lua_insert(L, -(get + 1 as ::core::ffi::c_int));
        return get + 1 as ::core::ffi::c_int;
    }
}
unsafe extern "C" fn db_getupvalue(mut L: *mut lua_State) -> ::core::ffi::c_int {
    unsafe {
        return auxupvalue(L, 1 as ::core::ffi::c_int);
    }
}
unsafe extern "C" fn db_setupvalue(mut L: *mut lua_State) -> ::core::ffi::c_int {
    unsafe {
        luaL_checkany(L, 3 as ::core::ffi::c_int);
        return auxupvalue(L, 0 as ::core::ffi::c_int);
    }
}
unsafe extern "C" fn checkupval(
    mut L: *mut lua_State,
    mut argf: ::core::ffi::c_int,
    mut argnup: ::core::ffi::c_int,
) -> ::core::ffi::c_int {
    unsafe {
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
        let mut nup: ::core::ffi::c_int = luaL_checkinteger(L, argnup) as ::core::ffi::c_int;
        luaL_checktype(L, argf, 6 as ::core::ffi::c_int);
        lua_pushvalue(L, argf);
        lua_getinfo(L, b">u\0".as_ptr() as *const ::core::ffi::c_char, &raw mut ar);
        (1 as ::core::ffi::c_int <= nup && nup <= ar.nups as ::core::ffi::c_int
            || luaL_argerror(
                L,
                argnup,
                b"invalid upvalue index\0".as_ptr() as *const ::core::ffi::c_char,
            ) != 0) as ::core::ffi::c_int;
        return nup;
    }
}
unsafe extern "C" fn db_upvalueid(mut L: *mut lua_State) -> ::core::ffi::c_int {
    unsafe {
        let mut n: ::core::ffi::c_int = checkupval(L, 1 as ::core::ffi::c_int, 2 as ::core::ffi::c_int);
        lua_pushlightuserdata(L, lua_upvalueid(L, 1 as ::core::ffi::c_int, n));
        return 1 as ::core::ffi::c_int;
    }
}
unsafe extern "C" fn db_upvaluejoin(mut L: *mut lua_State) -> ::core::ffi::c_int {
    unsafe {
        let mut n1: ::core::ffi::c_int = checkupval(L, 1 as ::core::ffi::c_int, 2 as ::core::ffi::c_int);
        let mut n2: ::core::ffi::c_int = checkupval(L, 3 as ::core::ffi::c_int, 4 as ::core::ffi::c_int);
        (lua_iscfunction(L, 1 as ::core::ffi::c_int) == 0
            || luaL_argerror(
                L,
                1 as ::core::ffi::c_int,
                b"Lua function expected\0".as_ptr() as *const ::core::ffi::c_char,
            ) != 0) as ::core::ffi::c_int;
        (lua_iscfunction(L, 3 as ::core::ffi::c_int) == 0
            || luaL_argerror(
                L,
                3 as ::core::ffi::c_int,
                b"Lua function expected\0".as_ptr() as *const ::core::ffi::c_char,
            ) != 0) as ::core::ffi::c_int;
        lua_upvaluejoin(L, 1 as ::core::ffi::c_int, n1, 3 as ::core::ffi::c_int, n2);
        return 0 as ::core::ffi::c_int;
    }
}
unsafe extern "C" fn hookf(mut L: *mut lua_State, mut ar: *mut lua_Debug) {
    unsafe {
        static mut hooknames: [*const ::core::ffi::c_char; 5] = [
            b"call\0".as_ptr() as *const ::core::ffi::c_char,
            b"return\0".as_ptr() as *const ::core::ffi::c_char,
            b"line\0".as_ptr() as *const ::core::ffi::c_char,
            b"count\0".as_ptr() as *const ::core::ffi::c_char,
            b"tail call\0".as_ptr() as *const ::core::ffi::c_char,
        ];
        luaL_getsubtable(
            L,
            -(1000000 as ::core::ffi::c_int) - 1000 as ::core::ffi::c_int,
            b"_HKEY\0".as_ptr() as *const ::core::ffi::c_char,
        );
        lua_pushthread(L);
        lua_rawget(L, -(2 as ::core::ffi::c_int));
        if lua_type(L, -(1 as ::core::ffi::c_int)) == 6 as ::core::ffi::c_int {
            lua_pushstring(L, hooknames[(*ar).event as usize]);
            if (*ar).currentline >= 0 as ::core::ffi::c_int {
                lua_pushinteger(L, (*ar).currentline as lua_Integer);
            } else {
                lua_pushnil(L);
            }
            debug_assert!(lua_getinfo(L, b"lS\0".as_ptr() as *const ::core::ffi::c_char, ar) != 0);
            lua_callk(
                L,
                2 as ::core::ffi::c_int,
                0 as ::core::ffi::c_int,
                0 as ::core::ffi::c_int,
                None,
            );
        }
    }
}
unsafe extern "C" fn makemask(
    mut smask: *const ::core::ffi::c_char,
    mut count: ::core::ffi::c_int,
) -> ::core::ffi::c_int {
    unsafe {
        let mut mask: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
        if !strchr(smask, 'c' as i32).is_null() {
            mask |= (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int;
        }
        if !strchr(smask, 'r' as i32).is_null() {
            mask |= (1 as ::core::ffi::c_int) << 1 as ::core::ffi::c_int;
        }
        if !strchr(smask, 'l' as i32).is_null() {
            mask |= (1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int;
        }
        if count > 0 as ::core::ffi::c_int {
            mask |= (1 as ::core::ffi::c_int) << 3 as ::core::ffi::c_int;
        }
        return mask;
    }
}
unsafe extern "C" fn unmakemask(
    mut mask: ::core::ffi::c_int,
    mut smask: *mut ::core::ffi::c_char,
) -> *mut ::core::ffi::c_char {
    unsafe {
        let mut i: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
        if mask & (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int != 0 {
            let c2rust_fresh0 = i;
            i = i + 1;
            *smask.offset(c2rust_fresh0 as isize) = 'c' as i32 as ::core::ffi::c_char;
        }
        if mask & (1 as ::core::ffi::c_int) << 1 as ::core::ffi::c_int != 0 {
            let c2rust_fresh1 = i;
            i = i + 1;
            *smask.offset(c2rust_fresh1 as isize) = 'r' as i32 as ::core::ffi::c_char;
        }
        if mask & (1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int != 0 {
            let c2rust_fresh2 = i;
            i = i + 1;
            *smask.offset(c2rust_fresh2 as isize) = 'l' as i32 as ::core::ffi::c_char;
        }
        *smask.offset(i as isize) = '\0' as i32 as ::core::ffi::c_char;
        return smask;
    }
}
unsafe extern "C" fn db_sethook(mut L: *mut lua_State) -> ::core::ffi::c_int {
    unsafe {
        let mut arg: ::core::ffi::c_int = 0;
        let mut mask: ::core::ffi::c_int = 0;
        let mut count: ::core::ffi::c_int = 0;
        let mut func: lua_Hook = None;
        let mut L1: *mut lua_State = getthread(L, &raw mut arg);
        if lua_type(L, arg + 1 as ::core::ffi::c_int) <= 0 as ::core::ffi::c_int {
            lua_settop(L, arg + 1 as ::core::ffi::c_int);
            func = None;
            mask = 0 as ::core::ffi::c_int;
            count = 0 as ::core::ffi::c_int;
        } else {
            let mut smask: *const ::core::ffi::c_char = luaL_checklstring(
                L,
                arg + 2 as ::core::ffi::c_int,
                ::core::ptr::null_mut::<size_t>(),
            );
            luaL_checktype(L, arg + 1 as ::core::ffi::c_int, 6 as ::core::ffi::c_int);
            count = luaL_optinteger(L, arg + 3 as ::core::ffi::c_int, 0 as lua_Integer) as ::core::ffi::c_int;
            func = Some(hookf as unsafe extern "C" fn(*mut lua_State, *mut lua_Debug) -> ()) as lua_Hook;
            mask = makemask(smask, count);
        }
        if luaL_getsubtable(
            L,
            -(1000000 as ::core::ffi::c_int) - 1000 as ::core::ffi::c_int,
            b"_HKEY\0".as_ptr() as *const ::core::ffi::c_char,
        ) == 0 as ::core::ffi::c_int
        {
            lua_pushstring(L, b"k\0".as_ptr() as *const ::core::ffi::c_char);
            lua_setfield(
                L,
                -(2 as ::core::ffi::c_int),
                b"__mode\0".as_ptr() as *const ::core::ffi::c_char,
            );
            lua_pushvalue(L, -(1 as ::core::ffi::c_int));
            lua_setmetatable(L, -(2 as ::core::ffi::c_int));
        }
        lua_pushthread(L1);
        lua_xmove(L1, L, 1 as ::core::ffi::c_int);
        lua_pushvalue(L, arg + 1 as ::core::ffi::c_int);
        lua_rawset(L, -(3 as ::core::ffi::c_int));
        lua_sethook(L1, func, mask, count);
        return 0 as ::core::ffi::c_int;
    }
}
unsafe extern "C" fn db_gethook(mut L: *mut lua_State) -> ::core::ffi::c_int {
    unsafe {
        let mut arg: ::core::ffi::c_int = 0;
        let mut L1: *mut lua_State = getthread(L, &raw mut arg);
        let mut buff: [::core::ffi::c_char; 5] = [0; 5];
        let mut mask: ::core::ffi::c_int = lua_gethookmask(L1);
        let mut hook: lua_Hook = lua_gethook(L1);
        if hook.is_some_and(|hook| {
            !::core::ptr::fn_addr_eq(
                hook,
                hookf as unsafe extern "C" fn(*mut lua_State, *mut lua_Debug) -> (),
            )
        }) {
            lua_pushlstring(
                L,
                b"external hook\0".as_ptr() as *const ::core::ffi::c_char,
                (::core::mem::size_of::<[::core::ffi::c_char; 14]>() as size_t)
                    .wrapping_div(::core::mem::size_of::<::core::ffi::c_char>() as size_t)
                    .wrapping_sub(1 as size_t),
            );
        } else {
            luaL_getsubtable(
                L,
                -(1000000 as ::core::ffi::c_int) - 1000 as ::core::ffi::c_int,
                b"_HKEY\0".as_ptr() as *const ::core::ffi::c_char,
            );
            lua_pushthread(L1);
            lua_xmove(L1, L, 1 as ::core::ffi::c_int);
            lua_rawget(L, -(2 as ::core::ffi::c_int));
            lua_remove(L, -(2 as ::core::ffi::c_int));
        }
        lua_pushstring(L, unmakemask(mask, &raw mut buff as *mut ::core::ffi::c_char));
        lua_pushinteger(L, lua_gethookcount(L1) as lua_Integer);
        return 3 as ::core::ffi::c_int;
    }
}
unsafe extern "C" fn db_debug(mut L: *mut lua_State) -> ::core::ffi::c_int {
    unsafe {
        loop {
            let mut buffer: [::core::ffi::c_char; 4096] = [0; 4096];
            crate::native_io::lua_writestringerror(b"lua_debug> \0".as_ptr() as *const ::core::ffi::c_char);
            if !crate::native_io::read_stdin_line(&mut buffer).unwrap_or(false)
                || strcmp(
                    &raw mut buffer as *mut ::core::ffi::c_char,
                    b"cont\n\0".as_ptr() as *const ::core::ffi::c_char,
                ) == 0 as ::core::ffi::c_int
            {
                return 0 as ::core::ffi::c_int;
            }
            if luaL_loadbufferx(
                L,
                &raw mut buffer as *mut ::core::ffi::c_char,
                strlen(&raw mut buffer as *mut ::core::ffi::c_char),
                b"=(debug command)\0".as_ptr() as *const ::core::ffi::c_char,
                b"t\0".as_ptr() as *const ::core::ffi::c_char,
            ) != 0
                || lua_pcallk(
                    L,
                    0 as ::core::ffi::c_int,
                    0 as ::core::ffi::c_int,
                    0 as ::core::ffi::c_int,
                    0 as ::core::ffi::c_int,
                    None,
                ) != 0
            {
                crate::native_io::lua_writestringerror_fmt1(
                    b"",
                    lua_tolstring(L, -(1 as ::core::ffi::c_int), ::core::ptr::null_mut::<size_t>()),
                    b"\n",
                );
            }
            lua_settop(L, 0 as ::core::ffi::c_int);
        }
    }
}
unsafe extern "C" fn db_traceback(mut L: *mut lua_State) -> ::core::ffi::c_int {
    unsafe {
        let mut arg: ::core::ffi::c_int = 0;
        let mut L1: *mut lua_State = getthread(L, &raw mut arg);
        let mut msg: *const ::core::ffi::c_char = lua_tolstring(
            L,
            arg + 1 as ::core::ffi::c_int,
            ::core::ptr::null_mut::<size_t>(),
        );
        if msg.is_null() && !(lua_type(L, arg + 1 as ::core::ffi::c_int) <= 0 as ::core::ffi::c_int) {
            lua_pushvalue(L, arg + 1 as ::core::ffi::c_int);
        } else {
            let mut level: ::core::ffi::c_int = luaL_optinteger(
                L,
                arg + 2 as ::core::ffi::c_int,
                (if L == L1 {
                    1 as ::core::ffi::c_int
                } else {
                    0 as ::core::ffi::c_int
                }) as lua_Integer,
            ) as ::core::ffi::c_int;
            luaL_traceback(L, L1, msg, level, ::core::ptr::null::<CallInfo>());
        }
        return 1 as ::core::ffi::c_int;
    }
}
static mut full_dblib: [luaL_Reg; 17] = [
    luaL_Reg {
        name: b"debug\0".as_ptr() as *const ::core::ffi::c_char,
        func: Some(db_debug as unsafe extern "C" fn(*mut lua_State) -> ::core::ffi::c_int),
    },
    luaL_Reg {
        name: b"getuservalue\0".as_ptr() as *const ::core::ffi::c_char,
        func: Some(db_getuservalue as unsafe extern "C" fn(*mut lua_State) -> ::core::ffi::c_int),
    },
    luaL_Reg {
        name: b"gethook\0".as_ptr() as *const ::core::ffi::c_char,
        func: Some(db_gethook as unsafe extern "C" fn(*mut lua_State) -> ::core::ffi::c_int),
    },
    luaL_Reg {
        name: b"getinfo\0".as_ptr() as *const ::core::ffi::c_char,
        func: Some(db_getinfo as unsafe extern "C" fn(*mut lua_State) -> ::core::ffi::c_int),
    },
    luaL_Reg {
        name: b"getlocal\0".as_ptr() as *const ::core::ffi::c_char,
        func: Some(db_getlocal as unsafe extern "C" fn(*mut lua_State) -> ::core::ffi::c_int),
    },
    luaL_Reg {
        name: b"getregistry\0".as_ptr() as *const ::core::ffi::c_char,
        func: Some(db_getregistry as unsafe extern "C" fn(*mut lua_State) -> ::core::ffi::c_int),
    },
    luaL_Reg {
        name: b"getmetatable\0".as_ptr() as *const ::core::ffi::c_char,
        func: Some(db_getmetatable as unsafe extern "C" fn(*mut lua_State) -> ::core::ffi::c_int),
    },
    luaL_Reg {
        name: b"getupvalue\0".as_ptr() as *const ::core::ffi::c_char,
        func: Some(db_getupvalue as unsafe extern "C" fn(*mut lua_State) -> ::core::ffi::c_int),
    },
    luaL_Reg {
        name: b"upvaluejoin\0".as_ptr() as *const ::core::ffi::c_char,
        func: Some(db_upvaluejoin as unsafe extern "C" fn(*mut lua_State) -> ::core::ffi::c_int),
    },
    luaL_Reg {
        name: b"upvalueid\0".as_ptr() as *const ::core::ffi::c_char,
        func: Some(db_upvalueid as unsafe extern "C" fn(*mut lua_State) -> ::core::ffi::c_int),
    },
    luaL_Reg {
        name: b"setuservalue\0".as_ptr() as *const ::core::ffi::c_char,
        func: Some(db_setuservalue as unsafe extern "C" fn(*mut lua_State) -> ::core::ffi::c_int),
    },
    luaL_Reg {
        name: b"sethook\0".as_ptr() as *const ::core::ffi::c_char,
        func: Some(db_sethook as unsafe extern "C" fn(*mut lua_State) -> ::core::ffi::c_int),
    },
    luaL_Reg {
        name: b"setlocal\0".as_ptr() as *const ::core::ffi::c_char,
        func: Some(db_setlocal as unsafe extern "C" fn(*mut lua_State) -> ::core::ffi::c_int),
    },
    luaL_Reg {
        name: b"setmetatable\0".as_ptr() as *const ::core::ffi::c_char,
        func: Some(db_setmetatable as unsafe extern "C" fn(*mut lua_State) -> ::core::ffi::c_int),
    },
    luaL_Reg {
        name: b"setupvalue\0".as_ptr() as *const ::core::ffi::c_char,
        func: Some(db_setupvalue as unsafe extern "C" fn(*mut lua_State) -> ::core::ffi::c_int),
    },
    luaL_Reg {
        name: b"traceback\0".as_ptr() as *const ::core::ffi::c_char,
        func: Some(db_traceback as unsafe extern "C" fn(*mut lua_State) -> ::core::ffi::c_int),
    },
    luaL_Reg {
        name: ::core::ptr::null::<::core::ffi::c_char>(),
        func: None,
    },
];
static mut partial_dblib: [luaL_Reg; 3] = [
    luaL_Reg {
        name: b"getinfo\0".as_ptr() as *const ::core::ffi::c_char,
        func: Some(db_getinfo as unsafe extern "C" fn(*mut lua_State) -> ::core::ffi::c_int),
    },
    luaL_Reg {
        name: b"traceback\0".as_ptr() as *const ::core::ffi::c_char,
        func: Some(db_traceback as unsafe extern "C" fn(*mut lua_State) -> ::core::ffi::c_int),
    },
    luaL_Reg {
        name: ::core::ptr::null::<::core::ffi::c_char>(),
        func: None,
    },
];
#[no_mangle]
pub unsafe extern "C" fn luaopen_fulldebug(mut L: *mut lua_State) -> ::core::ffi::c_int {
    unsafe {
        lua_createtable(
            L,
            0 as ::core::ffi::c_int,
            (::core::mem::size_of::<[luaL_Reg; 17]>() as usize)
                .wrapping_div(::core::mem::size_of::<luaL_Reg>() as usize)
                .wrapping_sub(1 as usize) as ::core::ffi::c_int,
        );
        luaL_setfuncs(
            L,
            &raw const full_dblib as *const luaL_Reg,
            0 as ::core::ffi::c_int,
        );
        return 1 as ::core::ffi::c_int;
    }
}
#[no_mangle]
pub unsafe extern "C" fn luaopen_partialdebug(mut L: *mut lua_State) -> ::core::ffi::c_int {
    unsafe {
        lua_createtable(
            L,
            0 as ::core::ffi::c_int,
            (::core::mem::size_of::<[luaL_Reg; 3]>() as usize)
                .wrapping_div(::core::mem::size_of::<luaL_Reg>() as usize)
                .wrapping_sub(1 as usize) as ::core::ffi::c_int,
        );
        luaL_setfuncs(
            L,
            &raw const partial_dblib as *const luaL_Reg,
            0 as ::core::ffi::c_int,
        );
        return 1 as ::core::ffi::c_int;
    }
}
