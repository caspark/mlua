pub use crate::ffi::c::{__builtin_va_list, __va_list_tag, va_list};
use crate::ffi::c::{memcpy, strchr, strcmp, strlen, strstr};
use crate::ffi::lua_api::{
    lua_absindex, lua_atpanic, lua_callk, lua_checkstack, lua_concat, lua_copy, lua_createtable, lua_error,
    lua_getfield, lua_getinfo, lua_getmetatable, lua_getstack, lua_gettop, lua_insert, lua_len, lua_load,
    lua_newstate, lua_newuserdata, lua_next, lua_pushboolean, lua_pushcclosure, lua_pushinteger,
    lua_pushlstring, lua_pushnil, lua_pushnumber, lua_pushstring, lua_pushvalue, lua_rawequal, lua_rawget,
    lua_rawgeti, lua_rawlen, lua_rawseti, lua_remove, lua_setfield, lua_setglobal, lua_setmetatable,
    lua_settable, lua_settop, lua_toboolean, lua_tointegerx, lua_tolstring, lua_tonumberx, lua_tounsignedx,
    lua_touserdata, lua_type, lua_typename, lua_version,
};
pub use crate::ldo::{
    lua_Alloc, lua_CFunction, lua_Debug, lua_Number, lua_Reader, lua_State, ptrdiff_t, size_t, CallInfo,
};
pub use crate::lua_types::{lua_Integer, lua_Unsigned};
#[derive(Copy, Clone)]
#[repr(C)]
pub struct luaL_Reg {
    pub name: *const ::core::ffi::c_char,
    pub func: lua_CFunction,
}
pub struct LoadF {
    pub n: ::core::ffi::c_int,
    pub data: Vec<u8>,
    pub pos: usize,
    pub buff: [::core::ffi::c_char; 8192],
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct LoadS {
    pub s: *const ::core::ffi::c_char,
    pub size: size_t,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct luaL_Buffer {
    pub b: *mut ::core::ffi::c_char,
    pub size: size_t,
    pub n: size_t,
    pub L: *mut lua_State,
    pub initb: [::core::ffi::c_char; 8192],
}
unsafe extern "C" fn findfield(
    mut L: *mut lua_State,
    mut objidx: ::core::ffi::c_int,
    mut level: ::core::ffi::c_int,
) -> ::core::ffi::c_int {
    unsafe {
        if level == 0 as ::core::ffi::c_int
            || !(lua_type(L, -(1 as ::core::ffi::c_int)) == 5 as ::core::ffi::c_int)
        {
            return 0 as ::core::ffi::c_int;
        }
        lua_pushnil(L);
        while lua_next(L, -(2 as ::core::ffi::c_int)) != 0 {
            if lua_type(L, -(2 as ::core::ffi::c_int)) == 4 as ::core::ffi::c_int {
                if lua_rawequal(L, objidx, -(1 as ::core::ffi::c_int)) != 0 {
                    lua_settop(L, -(1 as ::core::ffi::c_int) - 1 as ::core::ffi::c_int);
                    return 1 as ::core::ffi::c_int;
                } else if findfield(L, objidx, level - 1 as ::core::ffi::c_int) != 0 {
                    lua_remove(L, -(2 as ::core::ffi::c_int));
                    lua_pushlstring(
                        L,
                        b".\0".as_ptr() as *const ::core::ffi::c_char,
                        (::core::mem::size_of::<[::core::ffi::c_char; 2]>() as size_t)
                            .wrapping_div(::core::mem::size_of::<::core::ffi::c_char>() as size_t)
                            .wrapping_sub(1 as size_t),
                    );
                    lua_insert(L, -(2 as ::core::ffi::c_int));
                    lua_concat(L, 3 as ::core::ffi::c_int);
                    return 1 as ::core::ffi::c_int;
                }
            }
            lua_settop(L, -(1 as ::core::ffi::c_int) - 1 as ::core::ffi::c_int);
        }
        return 0 as ::core::ffi::c_int;
    }
}
unsafe extern "C" fn pushglobalfuncname(mut L: *mut lua_State, mut ar: *mut lua_Debug) -> ::core::ffi::c_int {
    unsafe {
        let mut top: ::core::ffi::c_int = lua_gettop(L);
        lua_getinfo(L, b"f\0".as_ptr() as *const ::core::ffi::c_char, ar);
        lua_rawgeti(
            L,
            -(1000000 as ::core::ffi::c_int) - 1000 as ::core::ffi::c_int,
            2 as ::core::ffi::c_int,
        );
        if findfield(L, top + 1 as ::core::ffi::c_int, 2 as ::core::ffi::c_int) != 0 {
            lua_copy(L, -(1 as ::core::ffi::c_int), top + 1 as ::core::ffi::c_int);
            lua_settop(L, -(2 as ::core::ffi::c_int) - 1 as ::core::ffi::c_int);
            return 1 as ::core::ffi::c_int;
        } else {
            lua_settop(L, top);
            return 0 as ::core::ffi::c_int;
        };
    }
}
unsafe extern "C" fn pushfuncname(mut L: *mut lua_State, mut ar: *mut lua_Debug) {
    unsafe {
        if *(*ar).namewhat as ::core::ffi::c_int != '\0' as i32 {
            crate::lapi::lua_pushfstring(
                L,
                b"function '%s'\0".as_ptr() as *const ::core::ffi::c_char,
                &[crate::fmtargs::LuaFmtArg::Str(
                    (*ar).name as *const ::core::ffi::c_char,
                )],
            );
        } else if *(*ar).what as ::core::ffi::c_int == 'm' as i32 {
            crate::lapi::lua_pushfstring(L, b"main chunk\0".as_ptr() as *const ::core::ffi::c_char, &[]);
        } else if *(*ar).what as ::core::ffi::c_int == 'C' as i32 {
            if pushglobalfuncname(L, ar) != 0 {
                crate::lapi::lua_pushfstring(
                    L,
                    b"function '%s'\0".as_ptr() as *const ::core::ffi::c_char,
                    &[crate::fmtargs::LuaFmtArg::Str(lua_tolstring(
                        L,
                        -(1 as ::core::ffi::c_int),
                        ::core::ptr::null_mut::<size_t>(),
                    )
                        as *const ::core::ffi::c_char)],
                );
                lua_remove(L, -(2 as ::core::ffi::c_int));
            } else {
                lua_pushlstring(
                    L,
                    b"?\0".as_ptr() as *const ::core::ffi::c_char,
                    (::core::mem::size_of::<[::core::ffi::c_char; 2]>() as size_t)
                        .wrapping_div(::core::mem::size_of::<::core::ffi::c_char>() as size_t)
                        .wrapping_sub(1 as size_t),
                );
            }
        } else {
            crate::lapi::lua_pushfstring(
                L,
                b"function <%s:%d>\0".as_ptr() as *const ::core::ffi::c_char,
                &[
                    crate::fmtargs::LuaFmtArg::Str(
                        &raw mut (*ar).short_src as *mut ::core::ffi::c_char as *const ::core::ffi::c_char,
                    ),
                    crate::fmtargs::LuaFmtArg::Int((*ar).linedefined as ::core::ffi::c_int),
                ],
            );
        };
    }
}
unsafe extern "C" fn countlevels(mut L: *mut lua_State) -> ::core::ffi::c_int {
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
        let mut li: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
        let mut le: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
        while lua_getstack(L, le, &raw mut ar) != 0 {
            li = le;
            le *= 2 as ::core::ffi::c_int;
        }
        while li < le {
            let mut m: ::core::ffi::c_int = (li + le) / 2 as ::core::ffi::c_int;
            if lua_getstack(L, m, &raw mut ar) != 0 {
                li = m + 1 as ::core::ffi::c_int;
            } else {
                le = m;
            }
        }
        return le - 1 as ::core::ffi::c_int;
    }
}
#[no_mangle]
pub unsafe extern "C" fn luaL_traceback(
    mut L: *mut lua_State,
    mut L1: *mut lua_State,
    mut msg: *const ::core::ffi::c_char,
    mut level: ::core::ffi::c_int,
    mut stopat: *const CallInfo,
) {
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
        let mut top: ::core::ffi::c_int = lua_gettop(L);
        let mut numlevels: ::core::ffi::c_int = countlevels(L1);
        let mut mark: ::core::ffi::c_int =
            if numlevels > 12 as ::core::ffi::c_int + 10 as ::core::ffi::c_int && stopat.is_null() {
                12 as ::core::ffi::c_int
            } else {
                0 as ::core::ffi::c_int
            };
        if !msg.is_null() {
            crate::lapi::lua_pushfstring(
                L,
                b"%s\n\0".as_ptr() as *const ::core::ffi::c_char,
                &[crate::fmtargs::LuaFmtArg::Str(msg as *const ::core::ffi::c_char)],
            );
        }
        lua_pushlstring(
            L,
            b"stack traceback:\0".as_ptr() as *const ::core::ffi::c_char,
            (::core::mem::size_of::<[::core::ffi::c_char; 17]>() as size_t)
                .wrapping_div(::core::mem::size_of::<::core::ffi::c_char>() as size_t)
                .wrapping_sub(1 as size_t),
        );
        loop {
            let c2rust_fresh4 = level;
            level = level + 1;
            if !(lua_getstack(L1, c2rust_fresh4, &raw mut ar) != 0) {
                break;
            }
            if ar.i_ci == stopat as *mut CallInfo {
                break;
            }
            if level == mark {
                lua_pushlstring(
                    L,
                    b"\n\t...\0".as_ptr() as *const ::core::ffi::c_char,
                    (::core::mem::size_of::<[::core::ffi::c_char; 6]>() as size_t)
                        .wrapping_div(::core::mem::size_of::<::core::ffi::c_char>() as size_t)
                        .wrapping_sub(1 as size_t),
                );
                level = numlevels - 10 as ::core::ffi::c_int;
            } else {
                lua_getinfo(L1, b"Slnt\0".as_ptr() as *const ::core::ffi::c_char, &raw mut ar);
                crate::lapi::lua_pushfstring(
                    L,
                    b"\n\t%s:\0".as_ptr() as *const ::core::ffi::c_char,
                    &[crate::fmtargs::LuaFmtArg::Str(
                        &raw mut ar.short_src as *mut ::core::ffi::c_char as *const ::core::ffi::c_char,
                    )],
                );
                if ar.currentline > 0 as ::core::ffi::c_int {
                    crate::lapi::lua_pushfstring(
                        L,
                        b"%d:\0".as_ptr() as *const ::core::ffi::c_char,
                        &[crate::fmtargs::LuaFmtArg::Int(
                            ar.currentline as ::core::ffi::c_int,
                        )],
                    );
                }
                lua_pushlstring(
                    L,
                    b" in \0".as_ptr() as *const ::core::ffi::c_char,
                    (::core::mem::size_of::<[::core::ffi::c_char; 5]>() as size_t)
                        .wrapping_div(::core::mem::size_of::<::core::ffi::c_char>() as size_t)
                        .wrapping_sub(1 as size_t),
                );
                pushfuncname(L, &raw mut ar);
                if ar.istailcall != 0 {
                    lua_pushlstring(
                        L,
                        b"\n\t(...tail calls...)\0".as_ptr() as *const ::core::ffi::c_char,
                        (::core::mem::size_of::<[::core::ffi::c_char; 21]>() as size_t)
                            .wrapping_div(::core::mem::size_of::<::core::ffi::c_char>() as size_t)
                            .wrapping_sub(1 as size_t),
                    );
                }
                lua_concat(L, lua_gettop(L) - top);
            }
        }
        lua_concat(L, lua_gettop(L) - top);
    }
}
#[no_mangle]
pub unsafe extern "C" fn luaL_argerror(
    mut L: *mut lua_State,
    mut narg: ::core::ffi::c_int,
    mut extramsg: *const ::core::ffi::c_char,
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
        if lua_getstack(L, 0 as ::core::ffi::c_int, &raw mut ar) == 0 {
            return crate::lauxlib::luaL_error(
                L,
                b"bad argument #%d of %d (%s)\0".as_ptr() as *const ::core::ffi::c_char,
                &[
                    crate::fmtargs::LuaFmtArg::Int(lua_absindex(L, narg) as ::core::ffi::c_int),
                    crate::fmtargs::LuaFmtArg::Int(lua_gettop(L) as ::core::ffi::c_int),
                    crate::fmtargs::LuaFmtArg::Str(extramsg as *const ::core::ffi::c_char),
                ],
            );
        }
        lua_getinfo(L, b"n\0".as_ptr() as *const ::core::ffi::c_char, &raw mut ar);
        if strcmp(ar.namewhat, b"method\0".as_ptr() as *const ::core::ffi::c_char) == 0 as ::core::ffi::c_int
        {
            narg -= 1;
            if narg == 0 as ::core::ffi::c_int {
                return crate::lauxlib::luaL_error(
                    L,
                    b"calling '%s' on bad self\0".as_ptr() as *const ::core::ffi::c_char,
                    &[crate::fmtargs::LuaFmtArg::Str(
                        ar.name as *const ::core::ffi::c_char,
                    )],
                );
            }
        }
        if ar.name.is_null() {
            ar.name = if pushglobalfuncname(L, &raw mut ar) != 0 {
                lua_tolstring(L, -(1 as ::core::ffi::c_int), ::core::ptr::null_mut::<size_t>())
            } else {
                b"?\0".as_ptr() as *const ::core::ffi::c_char
            };
        }
        return crate::lauxlib::luaL_error(
            L,
            b"bad argument #%d of %d to '%s' (%s)\0".as_ptr() as *const ::core::ffi::c_char,
            &[
                crate::fmtargs::LuaFmtArg::Int(lua_absindex(L, narg) as ::core::ffi::c_int),
                crate::fmtargs::LuaFmtArg::Int(lua_gettop(L) as ::core::ffi::c_int),
                crate::fmtargs::LuaFmtArg::Str(ar.name as *const ::core::ffi::c_char),
                crate::fmtargs::LuaFmtArg::Str(extramsg as *const ::core::ffi::c_char),
            ],
        );
    }
}
#[no_mangle]
pub unsafe extern "C" fn luaL_argcounterror(
    mut L: *mut lua_State,
    mut msg: *const ::core::ffi::c_char,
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
        if lua_getstack(L, 0 as ::core::ffi::c_int, &raw mut ar) == 0 {
            return crate::lauxlib::luaL_error(
                L,
                b"Arguments count error: %s\0".as_ptr() as *const ::core::ffi::c_char,
                &[crate::fmtargs::LuaFmtArg::Str(msg as *const ::core::ffi::c_char)],
            );
        }
        lua_getinfo(L, b"n\0".as_ptr() as *const ::core::ffi::c_char, &raw mut ar);
        if ar.name.is_null() {
            ar.name = if pushglobalfuncname(L, &raw mut ar) != 0 {
                lua_tolstring(L, -(1 as ::core::ffi::c_int), ::core::ptr::null_mut::<size_t>())
            } else {
                b"?\0".as_ptr() as *const ::core::ffi::c_char
            };
        }
        return crate::lauxlib::luaL_error(
            L,
            b"Arguments count error for '%s': %s\0".as_ptr() as *const ::core::ffi::c_char,
            &[
                crate::fmtargs::LuaFmtArg::Str(ar.name as *const ::core::ffi::c_char),
                crate::fmtargs::LuaFmtArg::Str(msg as *const ::core::ffi::c_char),
            ],
        );
    }
}
unsafe extern "C" fn typeerror(
    mut L: *mut lua_State,
    mut narg: ::core::ffi::c_int,
    mut tname: *const ::core::ffi::c_char,
) -> ::core::ffi::c_int {
    unsafe {
        let mut msg: *const ::core::ffi::c_char = crate::lapi::lua_pushfstring(
            L,
            b"%s expected, got %s\0".as_ptr() as *const ::core::ffi::c_char,
            &[
                crate::fmtargs::LuaFmtArg::Str(tname as *const ::core::ffi::c_char),
                crate::fmtargs::LuaFmtArg::Str(
                    lua_typename(L, lua_type(L, narg)) as *const ::core::ffi::c_char
                ),
            ],
        );
        return luaL_argerror(L, narg, msg);
    }
}
unsafe extern "C" fn tag_error(
    mut L: *mut lua_State,
    mut narg: ::core::ffi::c_int,
    mut tag: ::core::ffi::c_int,
) {
    unsafe {
        typeerror(L, narg, lua_typename(L, tag));
    }
}
#[no_mangle]
pub unsafe extern "C" fn luaL_where(mut L: *mut lua_State, mut level: ::core::ffi::c_int) {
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
        if lua_getstack(L, level, &raw mut ar) != 0 {
            lua_getinfo(L, b"Sl\0".as_ptr() as *const ::core::ffi::c_char, &raw mut ar);
            if ar.currentline > 0 as ::core::ffi::c_int {
                crate::lapi::lua_pushfstring(
                    L,
                    b"%s:%d: \0".as_ptr() as *const ::core::ffi::c_char,
                    &[
                        crate::fmtargs::LuaFmtArg::Str(
                            &raw mut ar.short_src as *mut ::core::ffi::c_char as *const ::core::ffi::c_char,
                        ),
                        crate::fmtargs::LuaFmtArg::Int(ar.currentline as ::core::ffi::c_int),
                    ],
                );
                return;
            }
        }
        lua_pushlstring(
            L,
            b"\0".as_ptr() as *const ::core::ffi::c_char,
            (::core::mem::size_of::<[::core::ffi::c_char; 1]>() as size_t)
                .wrapping_div(::core::mem::size_of::<::core::ffi::c_char>() as size_t)
                .wrapping_sub(1 as size_t),
        );
    }
}
pub unsafe fn luaL_error(
    L: *mut lua_State,
    fmt: *const ::core::ffi::c_char,
    args: &[crate::fmtargs::LuaFmtArg],
) -> ::core::ffi::c_int {
    unsafe {
        luaL_where(L, 1 as ::core::ffi::c_int);
        crate::lapi::lua_pushfstring(L, fmt, args);
        lua_concat(L, 2 as ::core::ffi::c_int);
        return lua_error(L);
    }
}
#[no_mangle]
pub unsafe extern "C" fn luaL_fileresult(
    mut L: *mut lua_State,
    mut stat: ::core::ffi::c_int,
    mut fname: *const ::core::ffi::c_char,
) -> ::core::ffi::c_int {
    unsafe {
        if stat != 0 {
            lua_pushboolean(L, 1 as ::core::ffi::c_int);
            return 1 as ::core::ffi::c_int;
        }

        let err = std::io::Error::last_os_error();
        let errno = err.raw_os_error().unwrap_or(0) as ::core::ffi::c_int;
        let message = std::ffi::CString::new(err.to_string())
            .unwrap_or_else(|_| std::ffi::CString::new("I/O error").expect("literal has no nul"));

        lua_pushnil(L);
        if !fname.is_null() {
            crate::lapi::lua_pushfstring(
                L,
                b"%s: %s\0".as_ptr() as *const ::core::ffi::c_char,
                &[
                    crate::fmtargs::LuaFmtArg::Str(fname as *const ::core::ffi::c_char),
                    crate::fmtargs::LuaFmtArg::Str(message.as_ptr()),
                ],
            );
        } else {
            crate::lapi::lua_pushfstring(
                L,
                b"%s\0".as_ptr() as *const ::core::ffi::c_char,
                &[crate::fmtargs::LuaFmtArg::Str(message.as_ptr())],
            );
        }
        lua_pushinteger(L, errno as lua_Integer);
        return 3 as ::core::ffi::c_int;
    }
}
#[no_mangle]
pub unsafe extern "C" fn luaL_execresult(
    mut L: *mut lua_State,
    mut stat: ::core::ffi::c_int,
) -> ::core::ffi::c_int {
    unsafe {
        let mut what: *const ::core::ffi::c_char = b"exit\0".as_ptr() as *const ::core::ffi::c_char;
        if stat == -(1 as ::core::ffi::c_int) {
            return luaL_fileresult(
                L,
                0 as ::core::ffi::c_int,
                ::core::ptr::null::<::core::ffi::c_char>(),
            );
        } else {
            if *what as ::core::ffi::c_int == 'e' as i32 && stat == 0 as ::core::ffi::c_int {
                lua_pushboolean(L, 1 as ::core::ffi::c_int);
            } else {
                lua_pushnil(L);
            }
            lua_pushstring(L, what);
            lua_pushinteger(L, stat as lua_Integer);
            return 3 as ::core::ffi::c_int;
        };
    }
}
#[no_mangle]
pub unsafe extern "C" fn luaL_newmetatable(
    mut L: *mut lua_State,
    mut tname: *const ::core::ffi::c_char,
) -> ::core::ffi::c_int {
    unsafe {
        lua_getfield(
            L,
            -(1000000 as ::core::ffi::c_int) - 1000 as ::core::ffi::c_int,
            tname,
        );
        if !(lua_type(L, -(1 as ::core::ffi::c_int)) == 0 as ::core::ffi::c_int) {
            return 0 as ::core::ffi::c_int;
        }
        lua_settop(L, -(1 as ::core::ffi::c_int) - 1 as ::core::ffi::c_int);
        lua_createtable(L, 0 as ::core::ffi::c_int, 0 as ::core::ffi::c_int);
        lua_pushvalue(L, -(1 as ::core::ffi::c_int));
        lua_setfield(
            L,
            -(1000000 as ::core::ffi::c_int) - 1000 as ::core::ffi::c_int,
            tname,
        );
        return 1 as ::core::ffi::c_int;
    }
}
#[no_mangle]
pub unsafe extern "C" fn luaL_setmetatable(mut L: *mut lua_State, mut tname: *const ::core::ffi::c_char) {
    unsafe {
        lua_getfield(
            L,
            -(1000000 as ::core::ffi::c_int) - 1000 as ::core::ffi::c_int,
            tname,
        );
        lua_setmetatable(L, -(2 as ::core::ffi::c_int));
    }
}
#[no_mangle]
pub unsafe extern "C" fn luaL_testudata(
    mut L: *mut lua_State,
    mut ud: ::core::ffi::c_int,
    mut tname: *const ::core::ffi::c_char,
) -> *mut ::core::ffi::c_void {
    unsafe {
        let mut p: *mut ::core::ffi::c_void = lua_touserdata(L, ud);
        if !p.is_null() {
            if lua_getmetatable(L, ud) != 0 {
                lua_getfield(
                    L,
                    -(1000000 as ::core::ffi::c_int) - 1000 as ::core::ffi::c_int,
                    tname,
                );
                if lua_rawequal(L, -(1 as ::core::ffi::c_int), -(2 as ::core::ffi::c_int)) == 0 {
                    p = ::core::ptr::null_mut::<::core::ffi::c_void>();
                }
                lua_settop(L, -(2 as ::core::ffi::c_int) - 1 as ::core::ffi::c_int);
                return p;
            }
        }
        return ::core::ptr::null_mut::<::core::ffi::c_void>();
    }
}
#[no_mangle]
pub unsafe extern "C" fn luaL_checkudata(
    mut L: *mut lua_State,
    mut ud: ::core::ffi::c_int,
    mut tname: *const ::core::ffi::c_char,
) -> *mut ::core::ffi::c_void {
    unsafe {
        let mut p: *mut ::core::ffi::c_void = luaL_testudata(L, ud, tname);
        if p.is_null() {
            typeerror(L, ud, tname);
        }
        return p;
    }
}
#[no_mangle]
pub unsafe extern "C" fn luaL_checkoption(
    mut L: *mut lua_State,
    mut narg: ::core::ffi::c_int,
    mut def: *const ::core::ffi::c_char,
    mut lst: *const *const ::core::ffi::c_char,
) -> ::core::ffi::c_int {
    unsafe {
        let mut name: *const ::core::ffi::c_char = if !def.is_null() {
            luaL_optlstring(L, narg, def, ::core::ptr::null_mut::<size_t>())
        } else {
            luaL_checklstring(L, narg, ::core::ptr::null_mut::<size_t>())
        };
        let mut i: ::core::ffi::c_int = 0;
        i = 0 as ::core::ffi::c_int;
        while !(*lst.offset(i as isize)).is_null() {
            if strcmp(*lst.offset(i as isize), name) == 0 as ::core::ffi::c_int {
                return i;
            }
            i += 1;
        }
        return luaL_argerror(
            L,
            narg,
            crate::lapi::lua_pushfstring(
                L,
                b"invalid option '%s'\0".as_ptr() as *const ::core::ffi::c_char,
                &[crate::fmtargs::LuaFmtArg::Str(name as *const ::core::ffi::c_char)],
            ),
        );
    }
}
#[no_mangle]
pub unsafe extern "C" fn luaL_checkstack(
    mut L: *mut lua_State,
    mut space: ::core::ffi::c_int,
    mut msg: *const ::core::ffi::c_char,
) {
    unsafe {
        let extra: ::core::ffi::c_int = 20 as ::core::ffi::c_int;
        if lua_checkstack(L, space + extra) == 0 {
            if !msg.is_null() {
                crate::lauxlib::luaL_error(
                    L,
                    b"stack overflow (%s)\0".as_ptr() as *const ::core::ffi::c_char,
                    &[crate::fmtargs::LuaFmtArg::Str(msg as *const ::core::ffi::c_char)],
                );
            } else {
                crate::lauxlib::luaL_error(
                    L,
                    b"stack overflow\0".as_ptr() as *const ::core::ffi::c_char,
                    &[],
                );
            }
        }
    }
}
#[no_mangle]
pub unsafe extern "C" fn luaL_checktype(
    mut L: *mut lua_State,
    mut narg: ::core::ffi::c_int,
    mut t: ::core::ffi::c_int,
) {
    unsafe {
        if lua_type(L, narg) != t {
            tag_error(L, narg, t);
        }
    }
}
#[no_mangle]
pub unsafe extern "C" fn luaL_checkany(mut L: *mut lua_State, mut narg: ::core::ffi::c_int) {
    unsafe {
        if lua_type(L, narg) == -(1 as ::core::ffi::c_int) {
            luaL_argerror(
                L,
                narg,
                b"value expected\0".as_ptr() as *const ::core::ffi::c_char,
            );
        }
    }
}
#[no_mangle]
pub unsafe extern "C" fn luaL_checklstring(
    mut L: *mut lua_State,
    mut narg: ::core::ffi::c_int,
    mut len: *mut size_t,
) -> *const ::core::ffi::c_char {
    unsafe {
        let mut s: *const ::core::ffi::c_char = lua_tolstring(L, narg, len);
        if s.is_null() {
            tag_error(L, narg, 4 as ::core::ffi::c_int);
        }
        return s;
    }
}
#[no_mangle]
pub unsafe extern "C" fn luaL_optlstring(
    mut L: *mut lua_State,
    mut narg: ::core::ffi::c_int,
    mut def: *const ::core::ffi::c_char,
    mut len: *mut size_t,
) -> *const ::core::ffi::c_char {
    unsafe {
        if lua_type(L, narg) <= 0 as ::core::ffi::c_int {
            if !len.is_null() {
                *len = if !def.is_null() { strlen(def) } else { 0 as size_t };
            }
            return def;
        } else {
            return luaL_checklstring(L, narg, len);
        };
    }
}
#[no_mangle]
pub unsafe extern "C" fn luaL_checknumber(mut L: *mut lua_State, mut narg: ::core::ffi::c_int) -> lua_Number {
    unsafe {
        let mut isnum: ::core::ffi::c_int = 0;
        let mut d: lua_Number = lua_tonumberx(L, narg, &raw mut isnum);
        if isnum == 0 {
            tag_error(L, narg, 3 as ::core::ffi::c_int);
        }
        return d;
    }
}
#[no_mangle]
pub unsafe extern "C" fn luaL_optnumber(
    mut L: *mut lua_State,
    mut narg: ::core::ffi::c_int,
    mut def: lua_Number,
) -> lua_Number {
    unsafe {
        return if lua_type(L, narg) <= 0 as ::core::ffi::c_int {
            def
        } else {
            luaL_checknumber(L, narg)
        };
    }
}
#[no_mangle]
pub unsafe extern "C" fn luaL_checkinteger(
    mut L: *mut lua_State,
    mut narg: ::core::ffi::c_int,
) -> lua_Integer {
    unsafe {
        let mut isnum: ::core::ffi::c_int = 0;
        let mut d: lua_Integer = lua_tointegerx(L, narg, &raw mut isnum);
        if isnum == 0 {
            tag_error(L, narg, 3 as ::core::ffi::c_int);
        }
        return d;
    }
}
#[no_mangle]
pub unsafe extern "C" fn luaL_checkunsigned(
    mut L: *mut lua_State,
    mut narg: ::core::ffi::c_int,
) -> lua_Unsigned {
    unsafe {
        let mut isnum: ::core::ffi::c_int = 0;
        let mut d: lua_Unsigned = lua_tounsignedx(L, narg, &raw mut isnum);
        if isnum == 0 {
            tag_error(L, narg, 3 as ::core::ffi::c_int);
        }
        return d;
    }
}
#[no_mangle]
pub unsafe extern "C" fn luaL_optinteger(
    mut L: *mut lua_State,
    mut narg: ::core::ffi::c_int,
    mut def: lua_Integer,
) -> lua_Integer {
    unsafe {
        return if lua_type(L, narg) <= 0 as ::core::ffi::c_int {
            def
        } else {
            luaL_checkinteger(L, narg)
        };
    }
}
#[no_mangle]
pub unsafe extern "C" fn luaL_optunsigned(
    mut L: *mut lua_State,
    mut narg: ::core::ffi::c_int,
    mut def: lua_Unsigned,
) -> lua_Unsigned {
    unsafe {
        return if lua_type(L, narg) <= 0 as ::core::ffi::c_int {
            def
        } else {
            luaL_checkunsigned(L, narg)
        };
    }
}
#[no_mangle]
pub unsafe extern "C" fn luaL_prepbuffsize(
    mut B: *mut luaL_Buffer,
    mut sz: size_t,
) -> *mut ::core::ffi::c_char {
    unsafe {
        let mut L: *mut lua_State = (*B).L;
        if (*B).size.wrapping_sub((*B).n) < sz {
            let mut newbuff: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<::core::ffi::c_char>();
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
            newbuff = lua_newuserdata(
                L,
                newsize.wrapping_mul(::core::mem::size_of::<::core::ffi::c_char>() as size_t),
            ) as *mut ::core::ffi::c_char;
            memcpy(
                newbuff as *mut ::core::ffi::c_void,
                (*B).b as *const ::core::ffi::c_void,
                (*B).n
                    .wrapping_mul(::core::mem::size_of::<::core::ffi::c_char>() as size_t),
            );
            if (*B).b != &raw mut (*B).initb as *mut ::core::ffi::c_char {
                lua_remove(L, -(2 as ::core::ffi::c_int));
            }
            (*B).b = newbuff;
            (*B).size = newsize;
        }
        return (*B).b.offset((*B).n as isize) as *mut ::core::ffi::c_char;
    }
}
#[no_mangle]
pub unsafe extern "C" fn luaL_addlstring(
    mut B: *mut luaL_Buffer,
    mut s: *const ::core::ffi::c_char,
    mut l: size_t,
) {
    unsafe {
        let mut b: *mut ::core::ffi::c_char = luaL_prepbuffsize(B, l);
        memcpy(
            b as *mut ::core::ffi::c_void,
            s as *const ::core::ffi::c_void,
            l.wrapping_mul(::core::mem::size_of::<::core::ffi::c_char>() as size_t),
        );
        (*B).n = (*B).n.wrapping_add(l);
    }
}
#[no_mangle]
pub unsafe extern "C" fn luaL_addstring(mut B: *mut luaL_Buffer, mut s: *const ::core::ffi::c_char) {
    unsafe {
        luaL_addlstring(B, s, strlen(s));
    }
}
#[no_mangle]
pub unsafe extern "C" fn luaL_pushresult(mut B: *mut luaL_Buffer) {
    unsafe {
        let mut L: *mut lua_State = (*B).L;
        lua_pushlstring(L, (*B).b, (*B).n);
        if (*B).b != &raw mut (*B).initb as *mut ::core::ffi::c_char {
            lua_remove(L, -(2 as ::core::ffi::c_int));
        }
    }
}
#[no_mangle]
pub unsafe extern "C" fn luaL_pushresultsize(mut B: *mut luaL_Buffer, mut sz: size_t) {
    unsafe {
        (*B).n = (*B).n.wrapping_add(sz);
        luaL_pushresult(B);
    }
}
#[no_mangle]
pub unsafe extern "C" fn luaL_addvalue(mut B: *mut luaL_Buffer) {
    unsafe {
        let mut L: *mut lua_State = (*B).L;
        let mut l: size_t = 0;
        let mut s: *const ::core::ffi::c_char = lua_tolstring(L, -(1 as ::core::ffi::c_int), &raw mut l);
        if (*B).b != &raw mut (*B).initb as *mut ::core::ffi::c_char {
            lua_insert(L, -(2 as ::core::ffi::c_int));
        }
        luaL_addlstring(B, s, l);
        lua_remove(
            L,
            if (*B).b != &raw mut (*B).initb as *mut ::core::ffi::c_char {
                -(2 as ::core::ffi::c_int)
            } else {
                -(1 as ::core::ffi::c_int)
            },
        );
    }
}
#[no_mangle]
pub unsafe extern "C" fn luaL_buffinit(mut L: *mut lua_State, mut B: *mut luaL_Buffer) {
    unsafe {
        (*B).L = L;
        (*B).b = &raw mut (*B).initb as *mut ::core::ffi::c_char;
        (*B).n = 0 as size_t;
        (*B).size = 8192 as size_t;
    }
}
#[no_mangle]
pub unsafe extern "C" fn luaL_buffinitsize(
    mut L: *mut lua_State,
    mut B: *mut luaL_Buffer,
    mut sz: size_t,
) -> *mut ::core::ffi::c_char {
    unsafe {
        luaL_buffinit(L, B);
        return luaL_prepbuffsize(B, sz);
    }
}
#[no_mangle]
pub unsafe extern "C" fn luaL_ref(mut L: *mut lua_State, mut t: ::core::ffi::c_int) -> ::core::ffi::c_int {
    unsafe {
        let mut ref_0: ::core::ffi::c_int = 0;
        if lua_type(L, -(1 as ::core::ffi::c_int)) == 0 as ::core::ffi::c_int {
            lua_settop(L, -(1 as ::core::ffi::c_int) - 1 as ::core::ffi::c_int);
            return -(1 as ::core::ffi::c_int);
        }
        t = lua_absindex(L, t);
        lua_rawgeti(L, t, 0 as ::core::ffi::c_int);
        ref_0 = lua_tointegerx(
            L,
            -(1 as ::core::ffi::c_int),
            ::core::ptr::null_mut::<::core::ffi::c_int>(),
        ) as ::core::ffi::c_int;
        lua_settop(L, -(1 as ::core::ffi::c_int) - 1 as ::core::ffi::c_int);
        if ref_0 != 0 as ::core::ffi::c_int {
            lua_rawgeti(L, t, ref_0);
            lua_rawseti(L, t, 0 as ::core::ffi::c_int);
        } else {
            ref_0 = lua_rawlen(L, t) as ::core::ffi::c_int + 1 as ::core::ffi::c_int;
        }
        lua_rawseti(L, t, ref_0);
        return ref_0;
    }
}
#[no_mangle]
pub unsafe extern "C" fn luaL_unref(
    mut L: *mut lua_State,
    mut t: ::core::ffi::c_int,
    mut ref_0: ::core::ffi::c_int,
) {
    unsafe {
        if ref_0 >= 0 as ::core::ffi::c_int {
            t = lua_absindex(L, t);
            lua_rawgeti(L, t, 0 as ::core::ffi::c_int);
            lua_rawseti(L, t, ref_0);
            lua_pushinteger(L, ref_0 as lua_Integer);
            lua_rawseti(L, t, 0 as ::core::ffi::c_int);
        }
    }
}
unsafe extern "C" fn getF(
    _L: *mut lua_State,
    mut ud: *mut ::core::ffi::c_void,
    mut size: *mut size_t,
) -> *const ::core::ffi::c_char {
    unsafe {
        let lf = &mut *(ud as *mut LoadF);
        if lf.n > 0 as ::core::ffi::c_int {
            *size = lf.n as size_t;
            lf.n = 0 as ::core::ffi::c_int;
        } else if lf.pos >= lf.data.len() {
            return ::core::ptr::null::<::core::ffi::c_char>();
        } else {
            let remaining = lf.data.len() - lf.pos;
            let len = remaining.min(lf.buff.len());
            for i in 0..len {
                lf.buff[i] = lf.data[lf.pos + i] as ::core::ffi::c_char;
            }
            lf.pos += len;
            *size = len as size_t;
        }
        lf.buff.as_mut_ptr()
    }
}

unsafe fn loadf_getc(lf: *mut LoadF) -> ::core::ffi::c_int {
    unsafe {
        let lf = &mut *lf;
        if lf.pos >= lf.data.len() {
            -(1 as ::core::ffi::c_int)
        } else {
            let c = lf.data[lf.pos];
            lf.pos += 1;
            c as ::core::ffi::c_int
        }
    }
}

unsafe fn errfile(
    mut L: *mut lua_State,
    mut what: *const ::core::ffi::c_char,
    mut fnameindex: ::core::ffi::c_int,
    message: &str,
) -> ::core::ffi::c_int {
    unsafe {
        let filename: *const ::core::ffi::c_char =
            lua_tolstring(L, fnameindex, ::core::ptr::null_mut::<size_t>())
                .offset(1 as ::core::ffi::c_int as isize);
        let message = std::ffi::CString::new(message)
            .unwrap_or_else(|_| std::ffi::CString::new("I/O error").expect("literal has no nul"));
        crate::lapi::lua_pushfstring(
            L,
            b"cannot %s %s: %s\0".as_ptr() as *const ::core::ffi::c_char,
            &[
                crate::fmtargs::LuaFmtArg::Str(what as *const ::core::ffi::c_char),
                crate::fmtargs::LuaFmtArg::Str(filename as *const ::core::ffi::c_char),
                crate::fmtargs::LuaFmtArg::Str(message.as_ptr()),
            ],
        );
        lua_remove(L, fnameindex);
        6 as ::core::ffi::c_int + 1 as ::core::ffi::c_int
    }
}
unsafe extern "C" fn skipBOM(mut lf: *mut LoadF) -> ::core::ffi::c_int {
    unsafe {
        let mut p: *const ::core::ffi::c_char = b"\xEF\xBB\xBF\0".as_ptr() as *const ::core::ffi::c_char;
        let mut c: ::core::ffi::c_int = 0;
        (*lf).n = 0 as ::core::ffi::c_int;
        loop {
            c = loadf_getc(lf);
            if c == -(1 as ::core::ffi::c_int) || {
                let c2rust_fresh2 = p;
                p = p.offset(1);
                c != *(c2rust_fresh2 as *mut ::core::ffi::c_uchar) as ::core::ffi::c_int
            } {
                return c;
            }
            let c2rust_fresh3 = (*lf).n;
            (*lf).n = (*lf).n + 1;
            (*lf).buff[c2rust_fresh3 as usize] = c as ::core::ffi::c_char;
            if !(*p as ::core::ffi::c_int != '\0' as i32) {
                break;
            }
        }
        (*lf).n = 0 as ::core::ffi::c_int;
        loadf_getc(lf)
    }
}
unsafe extern "C" fn skipcomment(mut lf: *mut LoadF, mut cp: *mut ::core::ffi::c_int) -> ::core::ffi::c_int {
    unsafe {
        *cp = skipBOM(lf);
        let mut c: ::core::ffi::c_int = *cp;
        if c == '#' as i32 {
            loop {
                c = loadf_getc(lf);
                if !(c != -(1 as ::core::ffi::c_int) && c != '\n' as i32) {
                    break;
                }
            }
            *cp = loadf_getc(lf);
            return 1 as ::core::ffi::c_int;
        } else {
            return 0 as ::core::ffi::c_int;
        };
    }
}
#[no_mangle]
#[cfg_attr(
    all(target_arch = "wasm32", target_os = "unknown"),
    allow(unreachable_code, unused_variables)
)]
pub unsafe extern "C" fn luaL_loadfilex(
    mut L: *mut lua_State,
    mut filename: *const ::core::ffi::c_char,
    mut mode: *const ::core::ffi::c_char,
) -> ::core::ffi::c_int {
    unsafe {
        let mut lf: LoadF = LoadF {
            n: 0,
            data: Vec::new(),
            pos: 0,
            buff: [0; 8192],
        };
        let mut status: ::core::ffi::c_int = 0;
        let mut c: ::core::ffi::c_int = 0;
        let mut fnameindex: ::core::ffi::c_int = lua_gettop(L) + 1 as ::core::ffi::c_int;
        if filename.is_null() {
            lua_pushlstring(
                L,
                b"=stdin\0".as_ptr() as *const ::core::ffi::c_char,
                (::core::mem::size_of::<[::core::ffi::c_char; 7]>() as size_t)
                    .wrapping_div(::core::mem::size_of::<::core::ffi::c_char>() as size_t)
                    .wrapping_sub(1 as size_t),
            );
            #[cfg(all(target_arch = "wasm32", target_os = "unknown"))]
            {
                return errfile(
                    L,
                    b"read\0".as_ptr() as *const ::core::ffi::c_char,
                    fnameindex,
                    "stdin is unavailable in the dlua deterministic wasm profile",
                );
            }
            #[cfg(not(all(target_arch = "wasm32", target_os = "unknown")))]
            match crate::native_io::read_stdin_to_end() {
                Ok(data) => lf.data = data,
                Err(err) => {
                    return errfile(
                        L,
                        b"read\0".as_ptr() as *const ::core::ffi::c_char,
                        fnameindex,
                        &err.to_string(),
                    );
                }
            }
        } else {
            crate::lapi::lua_pushfstring(
                L,
                b"@%s\0".as_ptr() as *const ::core::ffi::c_char,
                &[crate::fmtargs::LuaFmtArg::Str(
                    filename as *const ::core::ffi::c_char,
                )],
            );
            #[cfg(all(target_arch = "wasm32", target_os = "unknown"))]
            {
                return errfile(
                    L,
                    b"open\0".as_ptr() as *const ::core::ffi::c_char,
                    fnameindex,
                    "file loading is unavailable in the dlua deterministic wasm profile",
                );
            }
            #[cfg(not(all(target_arch = "wasm32", target_os = "unknown")))]
            {
                let path = std::ffi::CStr::from_ptr(filename);
                #[cfg(unix)]
                let path = {
                    use std::os::unix::ffi::OsStrExt;
                    std::path::Path::new(std::ffi::OsStr::from_bytes(path.to_bytes()))
                };
                #[cfg(not(unix))]
                let path_string = path.to_string_lossy().into_owned();
                #[cfg(not(unix))]
                let path = std::path::Path::new(&path_string);
                match std::fs::File::open(path) {
                    Ok(mut file) => {
                        use std::io::Read;
                        if let Err(err) = file.read_to_end(&mut lf.data) {
                            return errfile(
                                L,
                                b"read\0".as_ptr() as *const ::core::ffi::c_char,
                                fnameindex,
                                &err.to_string(),
                            );
                        }
                    }
                    Err(err) => {
                        return errfile(
                            L,
                            b"open\0".as_ptr() as *const ::core::ffi::c_char,
                            fnameindex,
                            &err.to_string(),
                        );
                    }
                }
            }
        }
        if skipcomment(&raw mut lf, &raw mut c) != 0 {
            let c2rust_fresh0 = lf.n;
            lf.n = lf.n + 1;
            lf.buff[c2rust_fresh0 as usize] = '\n' as i32 as ::core::ffi::c_char;
        }
        if c == b'\x1B' as ::core::ffi::c_int && !filename.is_null() {
            // C Lua reopens named binary chunks in "rb" mode, then repeats BOM/shebang
            // handling from the start of the file. Rust reads bytes without text-mode
            // translation, so rewinding the in-memory buffer preserves that control flow.
            lf.pos = 0;
            lf.n = 0;
            skipcomment(&raw mut lf, &raw mut c);
        }
        if c != -(1 as ::core::ffi::c_int) {
            let c2rust_fresh1 = lf.n;
            lf.n = lf.n + 1;
            lf.buff[c2rust_fresh1 as usize] = c as ::core::ffi::c_char;
        }
        status = lua_load(
            L,
            Some(
                getF as unsafe extern "C" fn(
                    *mut lua_State,
                    *mut ::core::ffi::c_void,
                    *mut size_t,
                ) -> *const ::core::ffi::c_char,
            ),
            &raw mut lf as *mut ::core::ffi::c_void,
            lua_tolstring(L, -(1 as ::core::ffi::c_int), ::core::ptr::null_mut::<size_t>()),
            mode,
        );
        lua_remove(L, fnameindex);
        return status;
    }
}
unsafe extern "C" fn getS(
    _L: *mut lua_State,
    mut ud: *mut ::core::ffi::c_void,
    mut size: *mut size_t,
) -> *const ::core::ffi::c_char {
    unsafe {
        let mut ls: *mut LoadS = ud as *mut LoadS;
        if (*ls).size == 0 as size_t {
            return ::core::ptr::null::<::core::ffi::c_char>();
        }
        *size = (*ls).size;
        (*ls).size = 0 as size_t;
        return (*ls).s;
    }
}
#[no_mangle]
pub unsafe extern "C" fn luaL_loadbufferx(
    mut L: *mut lua_State,
    mut buff: *const ::core::ffi::c_char,
    mut size: size_t,
    mut name: *const ::core::ffi::c_char,
    mut mode: *const ::core::ffi::c_char,
) -> ::core::ffi::c_int {
    unsafe {
        let mut ls: LoadS = LoadS {
            s: ::core::ptr::null::<::core::ffi::c_char>(),
            size: 0,
        };
        ls.s = buff;
        ls.size = size;
        return lua_load(
            L,
            Some(
                getS as unsafe extern "C" fn(
                    *mut lua_State,
                    *mut ::core::ffi::c_void,
                    *mut size_t,
                ) -> *const ::core::ffi::c_char,
            ),
            &raw mut ls as *mut ::core::ffi::c_void,
            name,
            mode,
        );
    }
}
#[no_mangle]
pub unsafe extern "C" fn luaL_loadstring(
    mut L: *mut lua_State,
    mut s: *const ::core::ffi::c_char,
) -> ::core::ffi::c_int {
    unsafe {
        return luaL_loadbufferx(L, s, strlen(s), s, ::core::ptr::null::<::core::ffi::c_char>());
    }
}
#[no_mangle]
pub unsafe extern "C" fn luaL_getmetafield(
    mut L: *mut lua_State,
    mut obj: ::core::ffi::c_int,
    mut event: *const ::core::ffi::c_char,
) -> ::core::ffi::c_int {
    unsafe {
        if lua_getmetatable(L, obj) == 0 {
            return 0 as ::core::ffi::c_int;
        }
        lua_pushstring(L, event);
        lua_rawget(L, -(2 as ::core::ffi::c_int));
        if lua_type(L, -(1 as ::core::ffi::c_int)) == 0 as ::core::ffi::c_int {
            lua_settop(L, -(2 as ::core::ffi::c_int) - 1 as ::core::ffi::c_int);
            return 0 as ::core::ffi::c_int;
        } else {
            lua_remove(L, -(2 as ::core::ffi::c_int));
            return 1 as ::core::ffi::c_int;
        };
    }
}
#[no_mangle]
pub unsafe extern "C" fn luaL_callmeta(
    mut L: *mut lua_State,
    mut obj: ::core::ffi::c_int,
    mut event: *const ::core::ffi::c_char,
) -> ::core::ffi::c_int {
    unsafe {
        obj = lua_absindex(L, obj);
        if luaL_getmetafield(L, obj, event) == 0 {
            return 0 as ::core::ffi::c_int;
        }
        lua_pushvalue(L, obj);
        lua_callk(
            L,
            1 as ::core::ffi::c_int,
            1 as ::core::ffi::c_int,
            0 as ::core::ffi::c_int,
            None,
        );
        return 1 as ::core::ffi::c_int;
    }
}
#[no_mangle]
pub unsafe extern "C" fn luaL_len(mut L: *mut lua_State, mut idx: ::core::ffi::c_int) -> ::core::ffi::c_int {
    unsafe {
        let mut l: ::core::ffi::c_int = 0;
        let mut isnum: ::core::ffi::c_int = 0;
        lua_len(L, idx);
        l = lua_tointegerx(L, -(1 as ::core::ffi::c_int), &raw mut isnum) as ::core::ffi::c_int;
        if isnum == 0 {
            crate::lauxlib::luaL_error(
                L,
                b"object length is not a number\0".as_ptr() as *const ::core::ffi::c_char,
                &[],
            );
        }
        lua_settop(L, -(1 as ::core::ffi::c_int) - 1 as ::core::ffi::c_int);
        return l;
    }
}
#[no_mangle]
pub unsafe extern "C" fn luaL_tolstring(
    mut L: *mut lua_State,
    mut idx: ::core::ffi::c_int,
    mut len: *mut size_t,
) -> *const ::core::ffi::c_char {
    unsafe {
        if luaL_callmeta(L, idx, b"__tostring\0".as_ptr() as *const ::core::ffi::c_char) == 0 {
            match lua_type(L, idx) {
                3 | 4 => {
                    lua_pushvalue(L, idx);
                }
                1 => {
                    lua_pushstring(
                        L,
                        if lua_toboolean(L, idx) != 0 {
                            b"true\0".as_ptr() as *const ::core::ffi::c_char
                        } else {
                            b"false\0".as_ptr() as *const ::core::ffi::c_char
                        },
                    );
                }
                0 => {
                    lua_pushlstring(
                        L,
                        b"nil\0".as_ptr() as *const ::core::ffi::c_char,
                        (::core::mem::size_of::<[::core::ffi::c_char; 4]>() as size_t)
                            .wrapping_div(::core::mem::size_of::<::core::ffi::c_char>() as size_t)
                            .wrapping_sub(1 as size_t),
                    );
                }
                _ => {
                    crate::lapi::lua_pushfstring(
                        L,
                        b"%s\0".as_ptr() as *const ::core::ffi::c_char,
                        &[crate::fmtargs::LuaFmtArg::Str(
                            lua_typename(L, lua_type(L, idx)) as *const ::core::ffi::c_char
                        )],
                    );
                }
            }
        }
        return lua_tolstring(L, -(1 as ::core::ffi::c_int), len);
    }
}
unsafe extern "C" fn luaL_findtable(
    mut L: *mut lua_State,
    mut idx: ::core::ffi::c_int,
    mut fname: *const ::core::ffi::c_char,
    mut szhint: ::core::ffi::c_int,
) -> *const ::core::ffi::c_char {
    unsafe {
        let mut e: *const ::core::ffi::c_char = ::core::ptr::null::<::core::ffi::c_char>();
        if idx != 0 {
            lua_pushvalue(L, idx);
        }
        loop {
            e = strchr(fname, '.' as i32);
            if e.is_null() {
                e = fname.offset(strlen(fname) as isize);
            }
            lua_pushlstring(L, fname, e.offset_from(fname) as ::core::ffi::c_long as size_t);
            lua_rawget(L, -(2 as ::core::ffi::c_int));
            if lua_type(L, -(1 as ::core::ffi::c_int)) == 0 as ::core::ffi::c_int {
                lua_settop(L, -(1 as ::core::ffi::c_int) - 1 as ::core::ffi::c_int);
                lua_createtable(
                    L,
                    0 as ::core::ffi::c_int,
                    if *e as ::core::ffi::c_int == '.' as i32 {
                        1 as ::core::ffi::c_int
                    } else {
                        szhint
                    },
                );
                lua_pushlstring(L, fname, e.offset_from(fname) as ::core::ffi::c_long as size_t);
                lua_pushvalue(L, -(2 as ::core::ffi::c_int));
                lua_settable(L, -(4 as ::core::ffi::c_int));
            } else if !(lua_type(L, -(1 as ::core::ffi::c_int)) == 5 as ::core::ffi::c_int) {
                lua_settop(L, -(2 as ::core::ffi::c_int) - 1 as ::core::ffi::c_int);
                return fname;
            }
            lua_remove(L, -(2 as ::core::ffi::c_int));
            fname = e.offset(1 as ::core::ffi::c_int as isize);
            if !(*e as ::core::ffi::c_int == '.' as i32) {
                break;
            }
        }
        return ::core::ptr::null::<::core::ffi::c_char>();
    }
}
unsafe extern "C" fn libsize(mut l: *const luaL_Reg) -> ::core::ffi::c_int {
    unsafe {
        let mut size: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
        while !l.is_null() && !(*l).name.is_null() {
            size += 1;
            l = l.offset(1);
        }
        return size;
    }
}
#[no_mangle]
pub unsafe extern "C" fn luaL_pushmodule(
    mut L: *mut lua_State,
    mut modname: *const ::core::ffi::c_char,
    mut sizehint: ::core::ffi::c_int,
) {
    unsafe {
        luaL_findtable(
            L,
            -(1000000 as ::core::ffi::c_int) - 1000 as ::core::ffi::c_int,
            b"_LOADED\0".as_ptr() as *const ::core::ffi::c_char,
            1 as ::core::ffi::c_int,
        );
        lua_getfield(L, -(1 as ::core::ffi::c_int), modname);
        if !(lua_type(L, -(1 as ::core::ffi::c_int)) == 5 as ::core::ffi::c_int) {
            lua_settop(L, -(1 as ::core::ffi::c_int) - 1 as ::core::ffi::c_int);
            lua_rawgeti(
                L,
                -(1000000 as ::core::ffi::c_int) - 1000 as ::core::ffi::c_int,
                2 as ::core::ffi::c_int,
            );
            if !luaL_findtable(L, 0 as ::core::ffi::c_int, modname, sizehint).is_null() {
                crate::lauxlib::luaL_error(
                    L,
                    b"name conflict for module '%s'\0".as_ptr() as *const ::core::ffi::c_char,
                    &[crate::fmtargs::LuaFmtArg::Str(
                        modname as *const ::core::ffi::c_char,
                    )],
                );
            }
            lua_pushvalue(L, -(1 as ::core::ffi::c_int));
            lua_setfield(L, -(3 as ::core::ffi::c_int), modname);
        }
        lua_remove(L, -(2 as ::core::ffi::c_int));
    }
}
#[no_mangle]
pub unsafe extern "C" fn luaL_openlib(
    mut L: *mut lua_State,
    mut libname: *const ::core::ffi::c_char,
    mut l: *const luaL_Reg,
    mut nup: ::core::ffi::c_int,
) {
    unsafe {
        luaL_checkversion_(L, 502 as ::core::ffi::c_int as lua_Number);
        if !libname.is_null() {
            luaL_pushmodule(L, libname, libsize(l));
            lua_insert(L, -(nup + 1 as ::core::ffi::c_int));
        }
        if !l.is_null() {
            luaL_setfuncs(L, l, nup);
        } else {
            lua_settop(L, -nup - 1 as ::core::ffi::c_int);
        };
    }
}
#[no_mangle]
pub unsafe extern "C" fn luaL_setfuncs(
    mut L: *mut lua_State,
    mut l: *const luaL_Reg,
    mut nup: ::core::ffi::c_int,
) {
    unsafe {
        luaL_checkversion_(L, 502 as ::core::ffi::c_int as lua_Number);
        luaL_checkstack(
            L,
            nup,
            b"too many upvalues\0".as_ptr() as *const ::core::ffi::c_char,
        );
        while !(*l).name.is_null() {
            let mut i: ::core::ffi::c_int = 0;
            i = 0 as ::core::ffi::c_int;
            while i < nup {
                lua_pushvalue(L, -nup);
                i += 1;
            }
            lua_pushcclosure(L, (*l).func, nup);
            lua_setfield(L, -(nup + 2 as ::core::ffi::c_int), (*l).name);
            l = l.offset(1);
        }
        lua_settop(L, -nup - 1 as ::core::ffi::c_int);
    }
}
#[no_mangle]
pub unsafe extern "C" fn luaL_getsubtable(
    mut L: *mut lua_State,
    mut idx: ::core::ffi::c_int,
    mut fname: *const ::core::ffi::c_char,
) -> ::core::ffi::c_int {
    unsafe {
        lua_getfield(L, idx, fname);
        if lua_type(L, -(1 as ::core::ffi::c_int)) == 5 as ::core::ffi::c_int {
            return 1 as ::core::ffi::c_int;
        } else {
            lua_settop(L, -(1 as ::core::ffi::c_int) - 1 as ::core::ffi::c_int);
            idx = lua_absindex(L, idx);
            lua_createtable(L, 0 as ::core::ffi::c_int, 0 as ::core::ffi::c_int);
            lua_pushvalue(L, -(1 as ::core::ffi::c_int));
            lua_setfield(L, idx, fname);
            return 0 as ::core::ffi::c_int;
        };
    }
}
#[no_mangle]
pub unsafe extern "C" fn luaL_requiref(
    mut L: *mut lua_State,
    mut modname: *const ::core::ffi::c_char,
    mut openf: lua_CFunction,
    mut glb: ::core::ffi::c_int,
) {
    unsafe {
        lua_pushcclosure(L, openf, 0 as ::core::ffi::c_int);
        lua_pushstring(L, modname);
        lua_callk(
            L,
            1 as ::core::ffi::c_int,
            1 as ::core::ffi::c_int,
            0 as ::core::ffi::c_int,
            None,
        );
        luaL_getsubtable(
            L,
            -(1000000 as ::core::ffi::c_int) - 1000 as ::core::ffi::c_int,
            b"_LOADED\0".as_ptr() as *const ::core::ffi::c_char,
        );
        lua_pushvalue(L, -(2 as ::core::ffi::c_int));
        lua_setfield(L, -(2 as ::core::ffi::c_int), modname);
        lua_settop(L, -(1 as ::core::ffi::c_int) - 1 as ::core::ffi::c_int);
        if glb != 0 {
            lua_pushvalue(L, -(1 as ::core::ffi::c_int));
            lua_setglobal(L, modname);
        }
    }
}
#[no_mangle]
pub unsafe extern "C" fn luaL_gsub(
    mut L: *mut lua_State,
    mut s: *const ::core::ffi::c_char,
    mut p: *const ::core::ffi::c_char,
    mut r: *const ::core::ffi::c_char,
) -> *const ::core::ffi::c_char {
    unsafe {
        let mut wild: *const ::core::ffi::c_char = ::core::ptr::null::<::core::ffi::c_char>();
        let mut l: size_t = strlen(p);
        let mut b: luaL_Buffer = luaL_Buffer {
            b: ::core::ptr::null_mut::<::core::ffi::c_char>(),
            size: 0,
            n: 0,
            L: ::core::ptr::null_mut::<lua_State>(),
            initb: [0; 8192],
        };
        luaL_buffinit(L, &raw mut b);
        loop {
            wild = strstr(s, p);
            if wild.is_null() {
                break;
            }
            luaL_addlstring(
                &raw mut b,
                s,
                wild.offset_from(s) as ::core::ffi::c_long as size_t,
            );
            luaL_addstring(&raw mut b, r);
            s = wild.offset(l as isize);
        }
        luaL_addstring(&raw mut b, s);
        luaL_pushresult(&raw mut b);
        return lua_tolstring(L, -(1 as ::core::ffi::c_int), ::core::ptr::null_mut::<size_t>());
    }
}
unsafe extern "C" fn panic(mut L: *mut lua_State) -> ::core::ffi::c_int {
    unsafe {
        crate::native_io::lua_writestringerror_fmt1(
            b"PANIC: unprotected error in call to Lua API (",
            lua_tolstring(L, -(1 as ::core::ffi::c_int), ::core::ptr::null_mut::<size_t>()),
            b")\n",
        );
        return 0 as ::core::ffi::c_int;
    }
}
#[no_mangle]
pub unsafe extern "C" fn luaL_newstate() -> *mut lua_State {
    crate::dlua_alloc::fatal(
        "dlua-rs requires dluaL_newstate_with_alloc_config; luaL_newstate has no deterministic allocator configuration",
    )
}

#[no_mangle]
pub unsafe extern "C" fn dluaL_newstate_with_alloc_config(
    config: *const crate::dlua_alloc::dlua_AllocConfig,
) -> *mut lua_State {
    unsafe {
        let ud = crate::dlua_alloc::begin_thread_state(config);
        let L: *mut lua_State = lua_newstate(Some(crate::dlua_alloc::thread_bump_alloc), ud);
        if L.is_null() {
            crate::dlua_alloc::abandon_thread_state(ud);
            return L;
        }
        lua_atpanic(
            L,
            Some(panic as unsafe extern "C" fn(*mut lua_State) -> ::core::ffi::c_int),
        );
        return L;
    }
}
#[no_mangle]
pub unsafe extern "C" fn luaL_checkversion_(mut L: *mut lua_State, mut ver: lua_Number) {
    unsafe {
        let mut v: *const lua_Number = lua_version(L);
        if v != lua_version(::core::ptr::null_mut::<lua_State>()) {
            crate::lauxlib::luaL_error(
                L,
                b"multiple Lua VMs detected\0".as_ptr() as *const ::core::ffi::c_char,
                &[],
            );
        } else if *v != ver {
            crate::lauxlib::luaL_error(
                L,
                b"version mismatch: app. needs %f, Lua core provides %f\0".as_ptr()
                    as *const ::core::ffi::c_char,
                &[
                    crate::fmtargs::LuaFmtArg::Num(ver as ::core::ffi::c_double),
                    crate::fmtargs::LuaFmtArg::Num(*v as ::core::ffi::c_double),
                ],
            );
        }
        lua_pushnumber(L, -(0x1234 as ::core::ffi::c_int as lua_Number));
        if lua_tointegerx(
            L,
            -(1 as ::core::ffi::c_int),
            ::core::ptr::null_mut::<::core::ffi::c_int>(),
        ) != -(0x1234 as ::core::ffi::c_int) as lua_Integer
            || lua_tounsignedx(
                L,
                -(1 as ::core::ffi::c_int),
                ::core::ptr::null_mut::<::core::ffi::c_int>(),
            ) != -(0x1234 as ::core::ffi::c_int) as lua_Unsigned
        {
            crate::lauxlib::luaL_error(
                L,
                b"bad conversion number->int; must recompile Lua with proper settings\0".as_ptr()
                    as *const ::core::ffi::c_char,
                &[],
            );
        }
        lua_settop(L, -(1 as ::core::ffi::c_int) - 1 as ::core::ffi::c_int);
    }
}
