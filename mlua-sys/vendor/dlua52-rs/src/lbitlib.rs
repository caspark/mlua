use crate::ffi::lua_api::{
    luaL_argerror, luaL_checkinteger, luaL_checkunsigned, luaL_optinteger, luaL_setfuncs, lua_createtable,
    lua_gettop, lua_pushboolean, lua_pushunsigned,
};
pub use crate::lauxlib::luaL_Reg;
pub use crate::ldo::{lua_CFunction, lua_State, ptrdiff_t};
pub use crate::lua_types::{lua_Integer, lua_Unsigned};
pub type b_uint = lua_Unsigned;
unsafe extern "C" fn andaux(mut L: *mut lua_State) -> b_uint {
    unsafe {
        let mut i: ::core::ffi::c_int = 0;
        let mut n: ::core::ffi::c_int = lua_gettop(L);
        let mut r: b_uint = !(0 as ::core::ffi::c_int as b_uint);
        i = 1 as ::core::ffi::c_int;
        while i <= n {
            r &= luaL_checkunsigned(L, i);
            i += 1;
        }
        return r & !((!(0 as ::core::ffi::c_int as b_uint)
            << 32 as ::core::ffi::c_int - 1 as ::core::ffi::c_int)
            << 1 as ::core::ffi::c_int);
    }
}
unsafe extern "C" fn b_and(mut L: *mut lua_State) -> ::core::ffi::c_int {
    unsafe {
        let mut r: b_uint = andaux(L);
        lua_pushunsigned(L, r as lua_Unsigned);
        return 1 as ::core::ffi::c_int;
    }
}
unsafe extern "C" fn b_test(mut L: *mut lua_State) -> ::core::ffi::c_int {
    unsafe {
        let mut r: b_uint = andaux(L);
        lua_pushboolean(L, (r != 0 as b_uint) as ::core::ffi::c_int);
        return 1 as ::core::ffi::c_int;
    }
}
unsafe extern "C" fn b_or(mut L: *mut lua_State) -> ::core::ffi::c_int {
    unsafe {
        let mut i: ::core::ffi::c_int = 0;
        let mut n: ::core::ffi::c_int = lua_gettop(L);
        let mut r: b_uint = 0 as b_uint;
        i = 1 as ::core::ffi::c_int;
        while i <= n {
            r |= luaL_checkunsigned(L, i);
            i += 1;
        }
        lua_pushunsigned(
            L,
            r as lua_Unsigned
                & !((!(0 as ::core::ffi::c_int as lua_Unsigned)
                    << 32 as ::core::ffi::c_int - 1 as ::core::ffi::c_int)
                    << 1 as ::core::ffi::c_int),
        );
        return 1 as ::core::ffi::c_int;
    }
}
unsafe extern "C" fn b_xor(mut L: *mut lua_State) -> ::core::ffi::c_int {
    unsafe {
        let mut i: ::core::ffi::c_int = 0;
        let mut n: ::core::ffi::c_int = lua_gettop(L);
        let mut r: b_uint = 0 as b_uint;
        i = 1 as ::core::ffi::c_int;
        while i <= n {
            r ^= luaL_checkunsigned(L, i);
            i += 1;
        }
        lua_pushunsigned(
            L,
            r as lua_Unsigned
                & !((!(0 as ::core::ffi::c_int as lua_Unsigned)
                    << 32 as ::core::ffi::c_int - 1 as ::core::ffi::c_int)
                    << 1 as ::core::ffi::c_int),
        );
        return 1 as ::core::ffi::c_int;
    }
}
unsafe extern "C" fn b_not(mut L: *mut lua_State) -> ::core::ffi::c_int {
    unsafe {
        let mut r: b_uint = !(luaL_checkunsigned(L, 1 as ::core::ffi::c_int) as b_uint);
        lua_pushunsigned(
            L,
            r as lua_Unsigned
                & !((!(0 as ::core::ffi::c_int as lua_Unsigned)
                    << 32 as ::core::ffi::c_int - 1 as ::core::ffi::c_int)
                    << 1 as ::core::ffi::c_int),
        );
        return 1 as ::core::ffi::c_int;
    }
}
unsafe extern "C" fn b_shift(
    mut L: *mut lua_State,
    mut r: b_uint,
    mut i: ::core::ffi::c_int,
) -> ::core::ffi::c_int {
    unsafe {
        if i < 0 as ::core::ffi::c_int {
            i = -i;
            r = (r as lua_Unsigned
                & !((!(0 as ::core::ffi::c_int as lua_Unsigned)
                    << 32 as ::core::ffi::c_int - 1 as ::core::ffi::c_int)
                    << 1 as ::core::ffi::c_int)) as b_uint;
            if i >= 32 as ::core::ffi::c_int {
                r = 0 as b_uint;
            } else {
                r >>= i;
            }
        } else {
            if i >= 32 as ::core::ffi::c_int {
                r = 0 as b_uint;
            } else {
                r <<= i;
            }
            r = (r as lua_Unsigned
                & !((!(0 as ::core::ffi::c_int as lua_Unsigned)
                    << 32 as ::core::ffi::c_int - 1 as ::core::ffi::c_int)
                    << 1 as ::core::ffi::c_int)) as b_uint;
        }
        lua_pushunsigned(L, r as lua_Unsigned);
        return 1 as ::core::ffi::c_int;
    }
}
unsafe extern "C" fn b_lshift(mut L: *mut lua_State) -> ::core::ffi::c_int {
    unsafe {
        return b_shift(
            L,
            luaL_checkunsigned(L, 1 as ::core::ffi::c_int) as b_uint,
            luaL_checkinteger(L, 2 as ::core::ffi::c_int) as ::core::ffi::c_int,
        );
    }
}
unsafe extern "C" fn b_rshift(mut L: *mut lua_State) -> ::core::ffi::c_int {
    unsafe {
        return b_shift(
            L,
            luaL_checkunsigned(L, 1 as ::core::ffi::c_int) as b_uint,
            -(luaL_checkinteger(L, 2 as ::core::ffi::c_int) as ::core::ffi::c_int),
        );
    }
}
unsafe extern "C" fn b_arshift(mut L: *mut lua_State) -> ::core::ffi::c_int {
    unsafe {
        let mut r: b_uint = luaL_checkunsigned(L, 1 as ::core::ffi::c_int) as b_uint;
        let mut i: ::core::ffi::c_int = luaL_checkinteger(L, 2 as ::core::ffi::c_int) as ::core::ffi::c_int;
        if i < 0 as ::core::ffi::c_int
            || r & (1 as ::core::ffi::c_int as b_uint) << 32 as ::core::ffi::c_int - 1 as ::core::ffi::c_int
                == 0
        {
            return b_shift(L, r, -i);
        } else {
            if i >= 32 as ::core::ffi::c_int {
                r = !((!(0 as ::core::ffi::c_int as lua_Unsigned)
                    << 32 as ::core::ffi::c_int - 1 as ::core::ffi::c_int)
                    << 1 as ::core::ffi::c_int) as b_uint;
            } else {
                r = ((r as lua_Unsigned >> i | !(!(0 as ::core::ffi::c_int as lua_Unsigned) >> i))
                    & !((!(0 as ::core::ffi::c_int as lua_Unsigned)
                        << 32 as ::core::ffi::c_int - 1 as ::core::ffi::c_int)
                        << 1 as ::core::ffi::c_int)) as b_uint;
            }
            lua_pushunsigned(L, r as lua_Unsigned);
            return 1 as ::core::ffi::c_int;
        };
    }
}
unsafe extern "C" fn b_rot(mut L: *mut lua_State, mut i: ::core::ffi::c_int) -> ::core::ffi::c_int {
    unsafe {
        let mut r: b_uint = luaL_checkunsigned(L, 1 as ::core::ffi::c_int) as b_uint;
        i &= 32 as ::core::ffi::c_int - 1 as ::core::ffi::c_int;
        r = (r as lua_Unsigned
            & !((!(0 as ::core::ffi::c_int as lua_Unsigned)
                << 32 as ::core::ffi::c_int - 1 as ::core::ffi::c_int)
                << 1 as ::core::ffi::c_int)) as b_uint;
        r = r << i | r >> 32 as ::core::ffi::c_int - i;
        lua_pushunsigned(
            L,
            r as lua_Unsigned
                & !((!(0 as ::core::ffi::c_int as lua_Unsigned)
                    << 32 as ::core::ffi::c_int - 1 as ::core::ffi::c_int)
                    << 1 as ::core::ffi::c_int),
        );
        return 1 as ::core::ffi::c_int;
    }
}
unsafe extern "C" fn b_lrot(mut L: *mut lua_State) -> ::core::ffi::c_int {
    unsafe {
        return b_rot(
            L,
            luaL_checkinteger(L, 2 as ::core::ffi::c_int) as ::core::ffi::c_int,
        );
    }
}
unsafe extern "C" fn b_rrot(mut L: *mut lua_State) -> ::core::ffi::c_int {
    unsafe {
        return b_rot(
            L,
            -(luaL_checkinteger(L, 2 as ::core::ffi::c_int) as ::core::ffi::c_int),
        );
    }
}
unsafe extern "C" fn fieldargs(
    mut L: *mut lua_State,
    mut farg: ::core::ffi::c_int,
    mut width: *mut ::core::ffi::c_int,
) -> ::core::ffi::c_int {
    unsafe {
        let mut f: ::core::ffi::c_int = luaL_checkinteger(L, farg) as ::core::ffi::c_int;
        let mut w: ::core::ffi::c_int =
            luaL_optinteger(L, farg + 1 as ::core::ffi::c_int, 1 as lua_Integer) as ::core::ffi::c_int;
        (0 as ::core::ffi::c_int <= f
            || luaL_argerror(
                L,
                farg,
                b"field cannot be negative\0".as_ptr() as *const ::core::ffi::c_char,
            ) != 0) as ::core::ffi::c_int;
        ((0 as ::core::ffi::c_int) < w
            || luaL_argerror(
                L,
                farg + 1 as ::core::ffi::c_int,
                b"width must be positive\0".as_ptr() as *const ::core::ffi::c_char,
            ) != 0) as ::core::ffi::c_int;
        if f + w > 32 as ::core::ffi::c_int {
            crate::lauxlib::luaL_error(
                L,
                b"trying to access non-existent bits\0".as_ptr() as *const ::core::ffi::c_char,
                &[],
            );
        }
        *width = w;
        return f;
    }
}
unsafe extern "C" fn b_extract(mut L: *mut lua_State) -> ::core::ffi::c_int {
    unsafe {
        let mut w: ::core::ffi::c_int = 0;
        let mut r: b_uint = luaL_checkunsigned(L, 1 as ::core::ffi::c_int) as b_uint;
        let mut f: ::core::ffi::c_int = fieldargs(L, 2 as ::core::ffi::c_int, &raw mut w);
        r = (r as lua_Unsigned >> f
            & !((!((!(0 as ::core::ffi::c_int as lua_Unsigned)
                << 32 as ::core::ffi::c_int - 1 as ::core::ffi::c_int)
                << 1 as ::core::ffi::c_int)
                << 1 as ::core::ffi::c_int)
                << w - 1 as ::core::ffi::c_int)) as b_uint;
        lua_pushunsigned(L, r as lua_Unsigned);
        return 1 as ::core::ffi::c_int;
    }
}
unsafe extern "C" fn b_replace(mut L: *mut lua_State) -> ::core::ffi::c_int {
    unsafe {
        let mut w: ::core::ffi::c_int = 0;
        let mut r: b_uint = luaL_checkunsigned(L, 1 as ::core::ffi::c_int) as b_uint;
        let mut v: b_uint = luaL_checkunsigned(L, 2 as ::core::ffi::c_int) as b_uint;
        let mut f: ::core::ffi::c_int = fieldargs(L, 3 as ::core::ffi::c_int, &raw mut w);
        let mut m: ::core::ffi::c_int = !((!((!(0 as ::core::ffi::c_int as lua_Unsigned)
            << 32 as ::core::ffi::c_int - 1 as ::core::ffi::c_int)
            << 1 as ::core::ffi::c_int)
            << 1 as ::core::ffi::c_int)
            << w - 1 as ::core::ffi::c_int) as ::core::ffi::c_int;
        v &= m as b_uint;
        r = r & !(m << f) as b_uint | v << f;
        lua_pushunsigned(L, r as lua_Unsigned);
        return 1 as ::core::ffi::c_int;
    }
}
static mut bitlib: [luaL_Reg; 13] = [
    luaL_Reg {
        name: b"arshift\0".as_ptr() as *const ::core::ffi::c_char,
        func: Some(b_arshift as unsafe extern "C" fn(*mut lua_State) -> ::core::ffi::c_int),
    },
    luaL_Reg {
        name: b"band\0".as_ptr() as *const ::core::ffi::c_char,
        func: Some(b_and as unsafe extern "C" fn(*mut lua_State) -> ::core::ffi::c_int),
    },
    luaL_Reg {
        name: b"bnot\0".as_ptr() as *const ::core::ffi::c_char,
        func: Some(b_not as unsafe extern "C" fn(*mut lua_State) -> ::core::ffi::c_int),
    },
    luaL_Reg {
        name: b"bor\0".as_ptr() as *const ::core::ffi::c_char,
        func: Some(b_or as unsafe extern "C" fn(*mut lua_State) -> ::core::ffi::c_int),
    },
    luaL_Reg {
        name: b"bxor\0".as_ptr() as *const ::core::ffi::c_char,
        func: Some(b_xor as unsafe extern "C" fn(*mut lua_State) -> ::core::ffi::c_int),
    },
    luaL_Reg {
        name: b"btest\0".as_ptr() as *const ::core::ffi::c_char,
        func: Some(b_test as unsafe extern "C" fn(*mut lua_State) -> ::core::ffi::c_int),
    },
    luaL_Reg {
        name: b"extract\0".as_ptr() as *const ::core::ffi::c_char,
        func: Some(b_extract as unsafe extern "C" fn(*mut lua_State) -> ::core::ffi::c_int),
    },
    luaL_Reg {
        name: b"lrotate\0".as_ptr() as *const ::core::ffi::c_char,
        func: Some(b_lrot as unsafe extern "C" fn(*mut lua_State) -> ::core::ffi::c_int),
    },
    luaL_Reg {
        name: b"lshift\0".as_ptr() as *const ::core::ffi::c_char,
        func: Some(b_lshift as unsafe extern "C" fn(*mut lua_State) -> ::core::ffi::c_int),
    },
    luaL_Reg {
        name: b"replace\0".as_ptr() as *const ::core::ffi::c_char,
        func: Some(b_replace as unsafe extern "C" fn(*mut lua_State) -> ::core::ffi::c_int),
    },
    luaL_Reg {
        name: b"rrotate\0".as_ptr() as *const ::core::ffi::c_char,
        func: Some(b_rrot as unsafe extern "C" fn(*mut lua_State) -> ::core::ffi::c_int),
    },
    luaL_Reg {
        name: b"rshift\0".as_ptr() as *const ::core::ffi::c_char,
        func: Some(b_rshift as unsafe extern "C" fn(*mut lua_State) -> ::core::ffi::c_int),
    },
    luaL_Reg {
        name: ::core::ptr::null::<::core::ffi::c_char>(),
        func: None,
    },
];
#[no_mangle]
pub unsafe extern "C" fn luaopen_bit32(mut L: *mut lua_State) -> ::core::ffi::c_int {
    unsafe {
        lua_createtable(
            L,
            0 as ::core::ffi::c_int,
            (::core::mem::size_of::<[luaL_Reg; 13]>() as usize)
                .wrapping_div(::core::mem::size_of::<luaL_Reg>() as usize)
                .wrapping_sub(1 as usize) as ::core::ffi::c_int,
        );
        luaL_setfuncs(L, &raw const bitlib as *const luaL_Reg, 0 as ::core::ffi::c_int);
        return 1 as ::core::ffi::c_int;
    }
}
