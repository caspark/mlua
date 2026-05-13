use crate::ffi::c::{memchr, memcmp, memcpy, strchr, strcpy, strlen, strpbrk, tolower, toupper};
use crate::ffi::lua_api::{
    luaL_addlstring, luaL_addstring, luaL_addvalue, luaL_argerror, luaL_buffinit, luaL_buffinitsize,
    luaL_checkinteger, luaL_checklstring, luaL_checknumber, luaL_checkstack, luaL_checktype, luaL_optinteger,
    luaL_optlstring, luaL_prepbuffsize, luaL_pushresult, luaL_pushresultsize, luaL_setfuncs, luaL_tolstring,
    lua_callk, lua_createtable, lua_dump, lua_gettable, lua_gettop, lua_isstringornumberconvertabletostring,
    lua_pushcclosure, lua_pushinteger, lua_pushlstring, lua_pushnil, lua_pushnumber, lua_pushvalue,
    lua_replace, lua_setfield, lua_setmetatable, lua_settop, lua_toboolean, lua_tointegerx, lua_tolstring,
    lua_type, lua_typename,
};
pub use crate::ldo::{lua_CFunction, lua_Number, lua_State, ptrdiff_t, size_t};
pub type __int64_t = ::core::ffi::c_long;
pub type int64_t = __int64_t;
pub use crate::lauxlib::{luaL_Buffer, luaL_Reg};
pub use crate::lua_types::{lua_Integer, lua_Writer};
pub const Knop: KOption = 10;
pub const Kpadding: KOption = 8;
pub const Kpaddalign: KOption = 9;
pub const Kzstr: KOption = 7;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct Header {
    pub L: *mut lua_State,
    pub islittle: ::core::ffi::c_int,
    pub maxalign: ::core::ffi::c_int,
}
pub const Kstring: KOption = 6;
pub const Kchar: KOption = 5;
#[derive(Copy, Clone)]
#[repr(C)]
pub union NativeEndian {
    pub dummy: ::core::ffi::c_int,
    pub little: ::core::ffi::c_char,
}
pub const Kdouble: KOption = 4;
pub const Knumber: KOption = 3;
pub const Kfloat: KOption = 2;
pub const Kint: KOption = 0;
pub type KOption = ::core::ffi::c_uint;
pub const Kuint: KOption = 1;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct cD {
    pub c: ::core::ffi::c_char,
    pub u: PackValue,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub union PackValue {
    pub n: lua_Number,
    pub u: ::core::ffi::c_double,
    pub s: *mut ::core::ffi::c_void,
    pub i: lua_Integer,
    pub l: int64_t,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct MatchState {
    pub src_init: *const ::core::ffi::c_char,
    pub src_end: *const ::core::ffi::c_char,
    pub p_end: *const ::core::ffi::c_char,
    pub L: *mut lua_State,
    pub level: ::core::ffi::c_int,
    pub capture: [MatchCapture; 32],
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct MatchCapture {
    pub init: *const ::core::ffi::c_char,
    pub len: ptrdiff_t,
}
unsafe extern "C" fn str_len(mut L: *mut lua_State) -> ::core::ffi::c_int {
    unsafe {
        let mut l: size_t = 0;
        luaL_checklstring(L, 1 as ::core::ffi::c_int, &raw mut l);
        lua_pushinteger(L, l as lua_Integer);
        return 1 as ::core::ffi::c_int;
    }
}
unsafe extern "C" fn posrelat(mut pos: ptrdiff_t, mut len: size_t) -> size_t {
    {
        if pos >= 0 as ptrdiff_t {
            return pos as size_t;
        } else if (0 as size_t).wrapping_sub(pos as size_t) > len {
            return 0 as size_t;
        } else {
            return len.wrapping_sub(-pos as size_t).wrapping_add(1 as size_t);
        };
    }
}
unsafe extern "C" fn str_sub(mut L: *mut lua_State) -> ::core::ffi::c_int {
    unsafe {
        let mut l: size_t = 0;
        let mut s: *const ::core::ffi::c_char = luaL_checklstring(L, 1 as ::core::ffi::c_int, &raw mut l);
        let mut start: size_t = posrelat(luaL_checkinteger(L, 2 as ::core::ffi::c_int) as ptrdiff_t, l);
        let mut end: size_t = posrelat(
            luaL_optinteger(
                L,
                3 as ::core::ffi::c_int,
                -(1 as ::core::ffi::c_int) as lua_Integer,
            ) as ptrdiff_t,
            l,
        );
        if start < 1 as size_t {
            start = 1 as size_t;
        }
        if end > l {
            end = l;
        }
        if start <= end {
            lua_pushlstring(
                L,
                s.offset(start as isize)
                    .offset(-(1 as ::core::ffi::c_int as isize)),
                end.wrapping_sub(start).wrapping_add(1 as size_t),
            );
        } else {
            lua_pushlstring(
                L,
                b"\0".as_ptr() as *const ::core::ffi::c_char,
                (::core::mem::size_of::<[::core::ffi::c_char; 1]>() as size_t)
                    .wrapping_div(::core::mem::size_of::<::core::ffi::c_char>() as size_t)
                    .wrapping_sub(1 as size_t),
            );
        }
        return 1 as ::core::ffi::c_int;
    }
}
unsafe extern "C" fn str_reverse(mut L: *mut lua_State) -> ::core::ffi::c_int {
    unsafe {
        let mut l: size_t = 0;
        let mut i: size_t = 0;
        let mut b: luaL_Buffer = luaL_Buffer {
            b: ::core::ptr::null_mut::<::core::ffi::c_char>(),
            size: 0,
            n: 0,
            L: ::core::ptr::null_mut::<lua_State>(),
            initb: [0; 8192],
        };
        let mut s: *const ::core::ffi::c_char = luaL_checklstring(L, 1 as ::core::ffi::c_int, &raw mut l);
        let mut p: *mut ::core::ffi::c_char = luaL_buffinitsize(L, &raw mut b, l);
        i = 0 as size_t;
        while i < l {
            *p.offset(i as isize) = *s.offset(l.wrapping_sub(i).wrapping_sub(1 as size_t) as isize);
            i = i.wrapping_add(1);
        }
        luaL_pushresultsize(&raw mut b, l);
        return 1 as ::core::ffi::c_int;
    }
}
unsafe extern "C" fn str_lower(mut L: *mut lua_State) -> ::core::ffi::c_int {
    unsafe {
        let mut l: size_t = 0;
        let mut i: size_t = 0;
        let mut b: luaL_Buffer = luaL_Buffer {
            b: ::core::ptr::null_mut::<::core::ffi::c_char>(),
            size: 0,
            n: 0,
            L: ::core::ptr::null_mut::<lua_State>(),
            initb: [0; 8192],
        };
        let mut s: *const ::core::ffi::c_char = luaL_checklstring(L, 1 as ::core::ffi::c_int, &raw mut l);
        let mut p: *mut ::core::ffi::c_char = luaL_buffinitsize(L, &raw mut b, l);
        i = 0 as size_t;
        while i < l {
            *p.offset(i as isize) =
                tolower(*s.offset(i as isize) as ::core::ffi::c_uchar as ::core::ffi::c_int)
                    as ::core::ffi::c_char;
            i = i.wrapping_add(1);
        }
        luaL_pushresultsize(&raw mut b, l);
        return 1 as ::core::ffi::c_int;
    }
}
unsafe extern "C" fn str_upper(mut L: *mut lua_State) -> ::core::ffi::c_int {
    unsafe {
        let mut l: size_t = 0;
        let mut i: size_t = 0;
        let mut b: luaL_Buffer = luaL_Buffer {
            b: ::core::ptr::null_mut::<::core::ffi::c_char>(),
            size: 0,
            n: 0,
            L: ::core::ptr::null_mut::<lua_State>(),
            initb: [0; 8192],
        };
        let mut s: *const ::core::ffi::c_char = luaL_checklstring(L, 1 as ::core::ffi::c_int, &raw mut l);
        let mut p: *mut ::core::ffi::c_char = luaL_buffinitsize(L, &raw mut b, l);
        i = 0 as size_t;
        while i < l {
            *p.offset(i as isize) =
                toupper(*s.offset(i as isize) as ::core::ffi::c_uchar as ::core::ffi::c_int)
                    as ::core::ffi::c_char;
            i = i.wrapping_add(1);
        }
        luaL_pushresultsize(&raw mut b, l);
        return 1 as ::core::ffi::c_int;
    }
}
unsafe extern "C" fn str_rep(mut L: *mut lua_State) -> ::core::ffi::c_int {
    unsafe {
        let mut l: size_t = 0;
        let mut lsep: size_t = 0;
        let mut s: *const ::core::ffi::c_char = luaL_checklstring(L, 1 as ::core::ffi::c_int, &raw mut l);
        let mut n: ::core::ffi::c_int = luaL_checkinteger(L, 2 as ::core::ffi::c_int) as ::core::ffi::c_int;
        let mut sep: *const ::core::ffi::c_char = luaL_optlstring(
            L,
            3 as ::core::ffi::c_int,
            b"\0".as_ptr() as *const ::core::ffi::c_char,
            &raw mut lsep,
        );
        if n <= 0 as ::core::ffi::c_int {
            lua_pushlstring(
                L,
                b"\0".as_ptr() as *const ::core::ffi::c_char,
                (::core::mem::size_of::<[::core::ffi::c_char; 1]>() as size_t)
                    .wrapping_div(::core::mem::size_of::<::core::ffi::c_char>() as size_t)
                    .wrapping_sub(1 as size_t),
            );
        } else if l.wrapping_add(lsep) < l
            || l.wrapping_add(lsep)
                >= (!(0 as ::core::ffi::c_int as size_t) >> 1 as ::core::ffi::c_int).wrapping_div(n as size_t)
        {
            return crate::lauxlib::luaL_error(
                L,
                b"resulting string too large\0".as_ptr() as *const ::core::ffi::c_char,
                &[],
            );
        } else {
            let mut totallen: size_t = (n as size_t)
                .wrapping_mul(l)
                .wrapping_add(((n - 1 as ::core::ffi::c_int) as size_t).wrapping_mul(lsep));
            let mut b: luaL_Buffer = luaL_Buffer {
                b: ::core::ptr::null_mut::<::core::ffi::c_char>(),
                size: 0,
                n: 0,
                L: ::core::ptr::null_mut::<lua_State>(),
                initb: [0; 8192],
            };
            let mut p: *mut ::core::ffi::c_char = luaL_buffinitsize(L, &raw mut b, totallen);
            loop {
                let c2rust_fresh11 = n;
                n = n - 1;
                if !(c2rust_fresh11 > 1 as ::core::ffi::c_int) {
                    break;
                }
                memcpy(
                    p as *mut ::core::ffi::c_void,
                    s as *const ::core::ffi::c_void,
                    l.wrapping_mul(::core::mem::size_of::<::core::ffi::c_char>() as size_t),
                );
                p = p.offset(l as isize);
                if lsep > 0 as size_t {
                    memcpy(
                        p as *mut ::core::ffi::c_void,
                        sep as *const ::core::ffi::c_void,
                        lsep.wrapping_mul(::core::mem::size_of::<::core::ffi::c_char>() as size_t),
                    );
                    p = p.offset(lsep as isize);
                }
            }
            memcpy(
                p as *mut ::core::ffi::c_void,
                s as *const ::core::ffi::c_void,
                l.wrapping_mul(::core::mem::size_of::<::core::ffi::c_char>() as size_t),
            );
            luaL_pushresultsize(&raw mut b, totallen);
        }
        return 1 as ::core::ffi::c_int;
    }
}
unsafe extern "C" fn str_byte(mut L: *mut lua_State) -> ::core::ffi::c_int {
    unsafe {
        let mut l: size_t = 0;
        let mut s: *const ::core::ffi::c_char = luaL_checklstring(L, 1 as ::core::ffi::c_int, &raw mut l);
        let mut posi: size_t = posrelat(
            luaL_optinteger(L, 2 as ::core::ffi::c_int, 1 as lua_Integer) as ptrdiff_t,
            l,
        );
        let mut pose: size_t = posrelat(
            luaL_optinteger(L, 3 as ::core::ffi::c_int, posi as lua_Integer) as ptrdiff_t,
            l,
        );
        let mut n: ::core::ffi::c_int = 0;
        let mut i: ::core::ffi::c_int = 0;
        if posi < 1 as size_t {
            posi = 1 as size_t;
        }
        if pose > l {
            pose = l;
        }
        if posi > pose {
            return 0 as ::core::ffi::c_int;
        }
        n = pose.wrapping_sub(posi).wrapping_add(1 as size_t) as ::core::ffi::c_int;
        if posi.wrapping_add(n as size_t) <= pose {
            return crate::lauxlib::luaL_error(
                L,
                b"string slice too long\0".as_ptr() as *const ::core::ffi::c_char,
                &[],
            );
        }
        luaL_checkstack(
            L,
            n,
            b"string slice too long\0".as_ptr() as *const ::core::ffi::c_char,
        );
        i = 0 as ::core::ffi::c_int;
        while i < n {
            lua_pushinteger(
                L,
                *s.offset(posi.wrapping_add(i as size_t).wrapping_sub(1 as size_t) as isize)
                    as ::core::ffi::c_uchar as lua_Integer,
            );
            i += 1;
        }
        return n;
    }
}
unsafe extern "C" fn str_char(mut L: *mut lua_State) -> ::core::ffi::c_int {
    unsafe {
        let mut n: ::core::ffi::c_int = lua_gettop(L);
        let mut i: ::core::ffi::c_int = 0;
        let mut b: luaL_Buffer = luaL_Buffer {
            b: ::core::ptr::null_mut::<::core::ffi::c_char>(),
            size: 0,
            n: 0,
            L: ::core::ptr::null_mut::<lua_State>(),
            initb: [0; 8192],
        };
        let mut p: *mut ::core::ffi::c_char = luaL_buffinitsize(L, &raw mut b, n as size_t);
        i = 1 as ::core::ffi::c_int;
        while i <= n {
            let mut c: ::core::ffi::c_int = luaL_checkinteger(L, i) as ::core::ffi::c_int;
            (c as ::core::ffi::c_uchar as ::core::ffi::c_int == c
                || luaL_argerror(
                    L,
                    i,
                    b"value out of range\0".as_ptr() as *const ::core::ffi::c_char,
                ) != 0) as ::core::ffi::c_int;
            *p.offset((i - 1 as ::core::ffi::c_int) as isize) =
                c as ::core::ffi::c_uchar as ::core::ffi::c_char;
            i += 1;
        }
        luaL_pushresultsize(&raw mut b, n as size_t);
        return 1 as ::core::ffi::c_int;
    }
}
unsafe extern "C" fn writer(
    _L: *mut lua_State,
    mut b: *const ::core::ffi::c_void,
    mut size: size_t,
    mut B: *mut ::core::ffi::c_void,
) -> ::core::ffi::c_int {
    unsafe {
        luaL_addlstring(B as *mut luaL_Buffer, b as *const ::core::ffi::c_char, size);
        return 0 as ::core::ffi::c_int;
    }
}
unsafe extern "C" fn str_dump(mut L: *mut lua_State) -> ::core::ffi::c_int {
    unsafe {
        let mut b: luaL_Buffer = luaL_Buffer {
            b: ::core::ptr::null_mut::<::core::ffi::c_char>(),
            size: 0,
            n: 0,
            L: ::core::ptr::null_mut::<lua_State>(),
            initb: [0; 8192],
        };
        luaL_checktype(L, 1 as ::core::ffi::c_int, 6 as ::core::ffi::c_int);
        lua_settop(L, 1 as ::core::ffi::c_int);
        luaL_buffinit(L, &raw mut b);
        if lua_dump(
            L,
            Some(
                writer
                    as unsafe extern "C" fn(
                        *mut lua_State,
                        *const ::core::ffi::c_void,
                        size_t,
                        *mut ::core::ffi::c_void,
                    ) -> ::core::ffi::c_int,
            ),
            &raw mut b as *mut ::core::ffi::c_void,
        ) != 0 as ::core::ffi::c_int
        {
            return crate::lauxlib::luaL_error(
                L,
                b"unable to dump given function\0".as_ptr() as *const ::core::ffi::c_char,
                &[],
            );
        }
        luaL_pushresult(&raw mut b);
        return 1 as ::core::ffi::c_int;
    }
}
unsafe extern "C" fn check_capture(mut ms: *mut MatchState, mut l: ::core::ffi::c_int) -> ::core::ffi::c_int {
    unsafe {
        l -= '1' as i32;
        if l < 0 as ::core::ffi::c_int
            || l >= (*ms).level
            || (*ms).capture[l as usize].len == -(1 as ::core::ffi::c_int) as ptrdiff_t
        {
            return crate::lauxlib::luaL_error(
                (*ms).L,
                b"invalid capture index %%%d\0".as_ptr() as *const ::core::ffi::c_char,
                &[crate::fmtargs::LuaFmtArg::Int(
                    l + 1 as ::core::ffi::c_int as ::core::ffi::c_int,
                )],
            );
        }
        return l;
    }
}
unsafe extern "C" fn capture_to_close(mut ms: *mut MatchState) -> ::core::ffi::c_int {
    unsafe {
        let mut level: ::core::ffi::c_int = (*ms).level;
        level -= 1;
        while level >= 0 as ::core::ffi::c_int {
            if (*ms).capture[level as usize].len == -(1 as ::core::ffi::c_int) as ptrdiff_t {
                return level;
            }
            level -= 1;
        }
        return crate::lauxlib::luaL_error(
            (*ms).L,
            b"invalid pattern capture\0".as_ptr() as *const ::core::ffi::c_char,
            &[],
        );
    }
}
unsafe extern "C" fn classend(
    mut ms: *mut MatchState,
    mut p: *const ::core::ffi::c_char,
) -> *const ::core::ffi::c_char {
    unsafe {
        let c2rust_fresh13 = p;
        p = p.offset(1);
        match *c2rust_fresh13 as ::core::ffi::c_int {
            37 => {
                if p == (*ms).p_end {
                    crate::lauxlib::luaL_error(
                        (*ms).L,
                        b"malformed pattern (ends with '%%')\0".as_ptr() as *const ::core::ffi::c_char,
                        &[],
                    );
                }
                return p.offset(1 as ::core::ffi::c_int as isize);
            }
            91 => {
                if *p as ::core::ffi::c_int == '^' as i32 {
                    p = p.offset(1);
                }
                loop {
                    if p == (*ms).p_end {
                        crate::lauxlib::luaL_error(
                            (*ms).L,
                            b"malformed pattern (missing ']')\0".as_ptr() as *const ::core::ffi::c_char,
                            &[],
                        );
                    }
                    let c2rust_fresh14 = p;
                    p = p.offset(1);
                    if *c2rust_fresh14 as ::core::ffi::c_int == '%' as i32 && p < (*ms).p_end {
                        p = p.offset(1);
                    }
                    if !(*p as ::core::ffi::c_int != ']' as i32) {
                        break;
                    }
                }
                return p.offset(1 as ::core::ffi::c_int as isize);
            }
            _ => return p,
        };
    }
}
unsafe extern "C" fn match_class(
    mut c: ::core::ffi::c_int,
    mut cl: ::core::ffi::c_int,
) -> ::core::ffi::c_int {
    unsafe {
        let res = match tolower(cl) {
            97 => crate::ascii_ctype::is_alpha(c),
            99 => crate::ascii_ctype::is_cntrl(c),
            100 => crate::ascii_ctype::is_digit(c),
            103 => crate::ascii_ctype::is_graph(c),
            108 => crate::ascii_ctype::is_lower(c),
            112 => crate::ascii_ctype::is_punct(c),
            115 => crate::ascii_ctype::is_space(c),
            117 => crate::ascii_ctype::is_upper(c),
            119 => crate::ascii_ctype::is_alnum(c),
            120 => crate::ascii_ctype::is_xdigit(c),
            122 => c == 0 as ::core::ffi::c_int,
            _ => return (cl == c) as ::core::ffi::c_int,
        };
        return if crate::ascii_ctype::is_lower(cl) {
            crate::ascii_ctype::to_lua_int(res)
        } else {
            crate::ascii_ctype::to_lua_int(!res)
        };
    }
}
unsafe extern "C" fn matchbracketclass(
    mut c: ::core::ffi::c_int,
    mut p: *const ::core::ffi::c_char,
    mut ec: *const ::core::ffi::c_char,
) -> ::core::ffi::c_int {
    unsafe {
        let mut sig: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
        if *p.offset(1 as ::core::ffi::c_int as isize) as ::core::ffi::c_int == '^' as i32 {
            sig = 0 as ::core::ffi::c_int;
            p = p.offset(1);
        }
        loop {
            p = p.offset(1);
            if !(p < ec) {
                break;
            }
            if *p as ::core::ffi::c_int == '%' as i32 {
                p = p.offset(1);
                if match_class(c, *p as ::core::ffi::c_uchar as ::core::ffi::c_int) != 0 {
                    return sig;
                }
            } else if *p.offset(1 as ::core::ffi::c_int as isize) as ::core::ffi::c_int == '-' as i32
                && p.offset(2 as ::core::ffi::c_int as isize) < ec
            {
                p = p.offset(2 as ::core::ffi::c_int as isize);
                if *p.offset(-(2 as ::core::ffi::c_int as isize)) as ::core::ffi::c_uchar
                    as ::core::ffi::c_int
                    <= c
                    && c <= *p as ::core::ffi::c_uchar as ::core::ffi::c_int
                {
                    return sig;
                }
            } else if *p as ::core::ffi::c_uchar as ::core::ffi::c_int == c {
                return sig;
            }
        }
        return (sig == 0) as ::core::ffi::c_int;
    }
}
unsafe extern "C" fn singlematch(
    mut c: ::core::ffi::c_int,
    mut p: *const ::core::ffi::c_char,
    mut ep: *const ::core::ffi::c_char,
) -> ::core::ffi::c_int {
    unsafe {
        match *p as ::core::ffi::c_int {
            46 => return 1 as ::core::ffi::c_int,
            37 => {
                return match_class(
                    c,
                    *p.offset(1 as ::core::ffi::c_int as isize) as ::core::ffi::c_uchar as ::core::ffi::c_int,
                );
            }
            91 => {
                return matchbracketclass(c, p, ep.offset(-(1 as ::core::ffi::c_int as isize)));
            }
            _ => {
                return (*p as ::core::ffi::c_uchar as ::core::ffi::c_int == c) as ::core::ffi::c_int;
            }
        };
    }
}
unsafe extern "C" fn matchbalance(
    mut ms: *mut MatchState,
    mut s: *const ::core::ffi::c_char,
    mut p: *const ::core::ffi::c_char,
) -> *const ::core::ffi::c_char {
    unsafe {
        if p >= (*ms).p_end.offset(-(1 as ::core::ffi::c_int as isize)) {
            crate::lauxlib::luaL_error(
                (*ms).L,
                b"malformed pattern (missing arguments to '%%b')\0".as_ptr() as *const ::core::ffi::c_char,
                &[],
            );
        }
        if *s as ::core::ffi::c_int != *p as ::core::ffi::c_int {
            return ::core::ptr::null::<::core::ffi::c_char>();
        } else {
            let mut b: ::core::ffi::c_int = *p as ::core::ffi::c_int;
            let mut e: ::core::ffi::c_int = *p.offset(1 as ::core::ffi::c_int as isize) as ::core::ffi::c_int;
            let mut cont: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
            loop {
                s = s.offset(1);
                if !(s < (*ms).src_end) {
                    break;
                }
                if *s as ::core::ffi::c_int == e {
                    cont -= 1;
                    if cont == 0 as ::core::ffi::c_int {
                        return s.offset(1 as ::core::ffi::c_int as isize);
                    }
                } else if *s as ::core::ffi::c_int == b {
                    cont += 1;
                }
            }
        }
        return ::core::ptr::null::<::core::ffi::c_char>();
    }
}
unsafe extern "C" fn max_expand(
    mut ms: *mut MatchState,
    mut s: *const ::core::ffi::c_char,
    mut p: *const ::core::ffi::c_char,
    mut ep: *const ::core::ffi::c_char,
) -> *const ::core::ffi::c_char {
    unsafe {
        let mut i: ptrdiff_t = 0 as ptrdiff_t;
        while s.offset(i as isize) < (*ms).src_end
            && singlematch(
                *s.offset(i as isize) as ::core::ffi::c_uchar as ::core::ffi::c_int,
                p,
                ep,
            ) != 0
        {
            i += 1;
        }
        while i >= 0 as ptrdiff_t {
            let mut res: *const ::core::ffi::c_char = match_0(
                ms,
                s.offset(i as isize),
                ep.offset(1 as ::core::ffi::c_int as isize),
            );
            if !res.is_null() {
                return res;
            }
            i -= 1;
        }
        return ::core::ptr::null::<::core::ffi::c_char>();
    }
}
unsafe extern "C" fn min_expand(
    mut ms: *mut MatchState,
    mut s: *const ::core::ffi::c_char,
    mut p: *const ::core::ffi::c_char,
    mut ep: *const ::core::ffi::c_char,
) -> *const ::core::ffi::c_char {
    unsafe {
        loop {
            let mut res: *const ::core::ffi::c_char =
                match_0(ms, s, ep.offset(1 as ::core::ffi::c_int as isize));
            if !res.is_null() {
                return res;
            } else if s < (*ms).src_end
                && singlematch(*s as ::core::ffi::c_uchar as ::core::ffi::c_int, p, ep) != 0
            {
                s = s.offset(1);
            } else {
                return ::core::ptr::null::<::core::ffi::c_char>();
            }
        }
    }
}
unsafe extern "C" fn start_capture(
    mut ms: *mut MatchState,
    mut s: *const ::core::ffi::c_char,
    mut p: *const ::core::ffi::c_char,
    mut what: ::core::ffi::c_int,
) -> *const ::core::ffi::c_char {
    unsafe {
        let mut res: *const ::core::ffi::c_char = ::core::ptr::null::<::core::ffi::c_char>();
        let mut level: ::core::ffi::c_int = (*ms).level;
        if level >= 32 as ::core::ffi::c_int {
            crate::lauxlib::luaL_error(
                (*ms).L,
                b"too many captures\0".as_ptr() as *const ::core::ffi::c_char,
                &[],
            );
        }
        (*ms).capture[level as usize].init = s;
        (*ms).capture[level as usize].len = what as ptrdiff_t;
        (*ms).level = level + 1 as ::core::ffi::c_int;
        res = match_0(ms, s, p);
        if res.is_null() {
            (*ms).level -= 1;
        }
        return res;
    }
}
unsafe extern "C" fn end_capture(
    mut ms: *mut MatchState,
    mut s: *const ::core::ffi::c_char,
    mut p: *const ::core::ffi::c_char,
) -> *const ::core::ffi::c_char {
    unsafe {
        let mut l: ::core::ffi::c_int = capture_to_close(ms);
        let mut res: *const ::core::ffi::c_char = ::core::ptr::null::<::core::ffi::c_char>();
        (*ms).capture[l as usize].len =
            s.offset_from((*ms).capture[l as usize].init) as ::core::ffi::c_long as ptrdiff_t;
        res = match_0(ms, s, p);
        if res.is_null() {
            (*ms).capture[l as usize].len = -(1 as ::core::ffi::c_int) as ptrdiff_t;
        }
        return res;
    }
}
unsafe extern "C" fn match_capture(
    mut ms: *mut MatchState,
    mut s: *const ::core::ffi::c_char,
    mut l: ::core::ffi::c_int,
) -> *const ::core::ffi::c_char {
    unsafe {
        let mut len: size_t = 0;
        l = check_capture(ms, l);
        len = (*ms).capture[l as usize].len as size_t;
        if (*ms).src_end.offset_from(s) as ::core::ffi::c_long as size_t >= len
            && memcmp(
                (*ms).capture[l as usize].init as *const ::core::ffi::c_void,
                s as *const ::core::ffi::c_void,
                len,
            ) == 0 as ::core::ffi::c_int
        {
            return s.offset(len as isize);
        } else {
            return ::core::ptr::null::<::core::ffi::c_char>();
        };
    }
}
unsafe extern "C" fn match_0(
    mut ms: *mut MatchState,
    mut s: *const ::core::ffi::c_char,
    mut p: *const ::core::ffi::c_char,
) -> *const ::core::ffi::c_char {
    unsafe {
        let mut c2rust_current_block: u64;
        loop {
            if p == (*ms).p_end {
                return s;
            }
            match *p as ::core::ffi::c_int {
                40 => {
                    if *p.offset(1 as ::core::ffi::c_int as isize) as ::core::ffi::c_int == ')' as i32 {
                        return start_capture(
                            ms,
                            s,
                            p.offset(2 as ::core::ffi::c_int as isize),
                            -(2 as ::core::ffi::c_int),
                        );
                    } else {
                        return start_capture(
                            ms,
                            s,
                            p.offset(1 as ::core::ffi::c_int as isize),
                            -(1 as ::core::ffi::c_int),
                        );
                    }
                }
                41 => {
                    return end_capture(ms, s, p.offset(1 as ::core::ffi::c_int as isize));
                }
                36 => {
                    if p.offset(1 as ::core::ffi::c_int as isize) == (*ms).p_end {
                        return if s == (*ms).src_end {
                            s
                        } else {
                            ::core::ptr::null::<::core::ffi::c_char>()
                        };
                    }
                }
                37 => match *p.offset(1 as ::core::ffi::c_int as isize) as ::core::ffi::c_int {
                    98 => {
                        c2rust_current_block = 11812396948646013369;
                        match c2rust_current_block {
                            11812396948646013369 => {
                                s = matchbalance(ms, s, p.offset(2 as ::core::ffi::c_int as isize));
                                if s.is_null() {
                                    return ::core::ptr::null::<::core::ffi::c_char>();
                                }
                                p = p.offset(4 as ::core::ffi::c_int as isize);
                                continue;
                            }
                            10599921512955367680 => {
                                let mut ep: *const ::core::ffi::c_char =
                                    ::core::ptr::null::<::core::ffi::c_char>();
                                let mut previous: ::core::ffi::c_char = 0;
                                p = p.offset(2 as ::core::ffi::c_int as isize);
                                if *p as ::core::ffi::c_int != '[' as i32 {
                                    crate::lauxlib::luaL_error(
                                        (*ms).L,
                                        b"missing '[' after '%%f' in pattern\0".as_ptr()
                                            as *const ::core::ffi::c_char,
                                        &[],
                                    );
                                }
                                ep = classend(ms, p);
                                previous = (if s == (*ms).src_init {
                                    '\0' as i32
                                } else {
                                    *s.offset(-(1 as ::core::ffi::c_int as isize)) as ::core::ffi::c_int
                                }) as ::core::ffi::c_char;
                                if matchbracketclass(
                                    previous as ::core::ffi::c_uchar as ::core::ffi::c_int,
                                    p,
                                    ep.offset(-(1 as ::core::ffi::c_int as isize)),
                                ) != 0
                                    || matchbracketclass(
                                        *s as ::core::ffi::c_uchar as ::core::ffi::c_int,
                                        p,
                                        ep.offset(-(1 as ::core::ffi::c_int as isize)),
                                    ) == 0
                                {
                                    return ::core::ptr::null::<::core::ffi::c_char>();
                                }
                                p = ep;
                                continue;
                            }
                            _ => {
                                s = match_capture(
                                    ms,
                                    s,
                                    *p.offset(1 as ::core::ffi::c_int as isize) as ::core::ffi::c_uchar
                                        as ::core::ffi::c_int,
                                );
                                if s.is_null() {
                                    return ::core::ptr::null::<::core::ffi::c_char>();
                                }
                                p = p.offset(2 as ::core::ffi::c_int as isize);
                                continue;
                            }
                        }
                    }
                    102 => {
                        c2rust_current_block = 10599921512955367680;
                        match c2rust_current_block {
                            11812396948646013369 => {
                                s = matchbalance(ms, s, p.offset(2 as ::core::ffi::c_int as isize));
                                if s.is_null() {
                                    return ::core::ptr::null::<::core::ffi::c_char>();
                                }
                                p = p.offset(4 as ::core::ffi::c_int as isize);
                                continue;
                            }
                            10599921512955367680 => {
                                let mut ep: *const ::core::ffi::c_char =
                                    ::core::ptr::null::<::core::ffi::c_char>();
                                let mut previous: ::core::ffi::c_char = 0;
                                p = p.offset(2 as ::core::ffi::c_int as isize);
                                if *p as ::core::ffi::c_int != '[' as i32 {
                                    crate::lauxlib::luaL_error(
                                        (*ms).L,
                                        b"missing '[' after '%%f' in pattern\0".as_ptr()
                                            as *const ::core::ffi::c_char,
                                        &[],
                                    );
                                }
                                ep = classend(ms, p);
                                previous = (if s == (*ms).src_init {
                                    '\0' as i32
                                } else {
                                    *s.offset(-(1 as ::core::ffi::c_int as isize)) as ::core::ffi::c_int
                                }) as ::core::ffi::c_char;
                                if matchbracketclass(
                                    previous as ::core::ffi::c_uchar as ::core::ffi::c_int,
                                    p,
                                    ep.offset(-(1 as ::core::ffi::c_int as isize)),
                                ) != 0
                                    || matchbracketclass(
                                        *s as ::core::ffi::c_uchar as ::core::ffi::c_int,
                                        p,
                                        ep.offset(-(1 as ::core::ffi::c_int as isize)),
                                    ) == 0
                                {
                                    return ::core::ptr::null::<::core::ffi::c_char>();
                                }
                                p = ep;
                                continue;
                            }
                            _ => {
                                s = match_capture(
                                    ms,
                                    s,
                                    *p.offset(1 as ::core::ffi::c_int as isize) as ::core::ffi::c_uchar
                                        as ::core::ffi::c_int,
                                );
                                if s.is_null() {
                                    return ::core::ptr::null::<::core::ffi::c_char>();
                                }
                                p = p.offset(2 as ::core::ffi::c_int as isize);
                                continue;
                            }
                        }
                    }
                    48 | 49 | 50 | 51 | 52 | 53 | 54 | 55 | 56 | 57 => {
                        c2rust_current_block = 12147880666119273379;
                        match c2rust_current_block {
                            11812396948646013369 => {
                                s = matchbalance(ms, s, p.offset(2 as ::core::ffi::c_int as isize));
                                if s.is_null() {
                                    return ::core::ptr::null::<::core::ffi::c_char>();
                                }
                                p = p.offset(4 as ::core::ffi::c_int as isize);
                                continue;
                            }
                            10599921512955367680 => {
                                let mut ep: *const ::core::ffi::c_char =
                                    ::core::ptr::null::<::core::ffi::c_char>();
                                let mut previous: ::core::ffi::c_char = 0;
                                p = p.offset(2 as ::core::ffi::c_int as isize);
                                if *p as ::core::ffi::c_int != '[' as i32 {
                                    crate::lauxlib::luaL_error(
                                        (*ms).L,
                                        b"missing '[' after '%%f' in pattern\0".as_ptr()
                                            as *const ::core::ffi::c_char,
                                        &[],
                                    );
                                }
                                ep = classend(ms, p);
                                previous = (if s == (*ms).src_init {
                                    '\0' as i32
                                } else {
                                    *s.offset(-(1 as ::core::ffi::c_int as isize)) as ::core::ffi::c_int
                                }) as ::core::ffi::c_char;
                                if matchbracketclass(
                                    previous as ::core::ffi::c_uchar as ::core::ffi::c_int,
                                    p,
                                    ep.offset(-(1 as ::core::ffi::c_int as isize)),
                                ) != 0
                                    || matchbracketclass(
                                        *s as ::core::ffi::c_uchar as ::core::ffi::c_int,
                                        p,
                                        ep.offset(-(1 as ::core::ffi::c_int as isize)),
                                    ) == 0
                                {
                                    return ::core::ptr::null::<::core::ffi::c_char>();
                                }
                                p = ep;
                                continue;
                            }
                            _ => {
                                s = match_capture(
                                    ms,
                                    s,
                                    *p.offset(1 as ::core::ffi::c_int as isize) as ::core::ffi::c_uchar
                                        as ::core::ffi::c_int,
                                );
                                if s.is_null() {
                                    return ::core::ptr::null::<::core::ffi::c_char>();
                                }
                                p = p.offset(2 as ::core::ffi::c_int as isize);
                                continue;
                            }
                        }
                    }
                    _ => {}
                },
                _ => {}
            }
            let mut ep_0: *const ::core::ffi::c_char = classend(ms, p);
            let mut m: ::core::ffi::c_int = (s < (*ms).src_end
                && singlematch(*s as ::core::ffi::c_uchar as ::core::ffi::c_int, p, ep_0) != 0)
                as ::core::ffi::c_int;
            match *ep_0 as ::core::ffi::c_int {
                63 => {
                    let mut res: *const ::core::ffi::c_char = ::core::ptr::null::<::core::ffi::c_char>();
                    if m != 0 && {
                        res = match_0(
                            ms,
                            s.offset(1 as ::core::ffi::c_int as isize),
                            ep_0.offset(1 as ::core::ffi::c_int as isize),
                        );
                        !res.is_null()
                    } {
                        return res;
                    }
                    p = ep_0.offset(1 as ::core::ffi::c_int as isize);
                }
                42 => return max_expand(ms, s, p, ep_0),
                43 => {
                    return if m != 0 {
                        max_expand(ms, s.offset(1 as ::core::ffi::c_int as isize), p, ep_0)
                    } else {
                        ::core::ptr::null::<::core::ffi::c_char>()
                    };
                }
                45 => return min_expand(ms, s, p, ep_0),
                _ => {
                    if m == 0 {
                        return ::core::ptr::null::<::core::ffi::c_char>();
                    }
                    s = s.offset(1);
                    p = ep_0;
                }
            }
        }
    }
}
unsafe extern "C" fn lmemfind(
    mut s1: *const ::core::ffi::c_char,
    mut l1: size_t,
    mut s2: *const ::core::ffi::c_char,
    mut l2: size_t,
) -> *const ::core::ffi::c_char {
    unsafe {
        if l2 == 0 as size_t {
            return s1;
        } else if l2 > l1 {
            return ::core::ptr::null::<::core::ffi::c_char>();
        } else {
            let mut init: *const ::core::ffi::c_char = ::core::ptr::null::<::core::ffi::c_char>();
            l2 = l2.wrapping_sub(1);
            l1 = l1.wrapping_sub(l2);
            while l1 > 0 as size_t && {
                init = memchr(s1 as *const ::core::ffi::c_void, *s2 as ::core::ffi::c_int, l1)
                    as *const ::core::ffi::c_char;
                !init.is_null()
            } {
                init = init.offset(1);
                if memcmp(
                    init as *const ::core::ffi::c_void,
                    s2.offset(1 as ::core::ffi::c_int as isize) as *const ::core::ffi::c_void,
                    l2,
                ) == 0 as ::core::ffi::c_int
                {
                    return init.offset(-(1 as ::core::ffi::c_int as isize));
                } else {
                    l1 = l1.wrapping_sub(init.offset_from(s1) as ::core::ffi::c_long as size_t);
                    s1 = init;
                }
            }
            return ::core::ptr::null::<::core::ffi::c_char>();
        };
    }
}
unsafe extern "C" fn push_onecapture(
    mut ms: *mut MatchState,
    mut i: ::core::ffi::c_int,
    mut s: *const ::core::ffi::c_char,
    mut e: *const ::core::ffi::c_char,
) {
    unsafe {
        if i >= (*ms).level {
            if i == 0 as ::core::ffi::c_int {
                lua_pushlstring((*ms).L, s, e.offset_from(s) as ::core::ffi::c_long as size_t);
            } else {
                crate::lauxlib::luaL_error(
                    (*ms).L,
                    b"invalid capture index\0".as_ptr() as *const ::core::ffi::c_char,
                    &[],
                );
            }
        } else {
            let mut l: ptrdiff_t = (*ms).capture[i as usize].len;
            if l == -(1 as ::core::ffi::c_int) as ptrdiff_t {
                crate::lauxlib::luaL_error(
                    (*ms).L,
                    b"unfinished capture\0".as_ptr() as *const ::core::ffi::c_char,
                    &[],
                );
            }
            if l == -(2 as ::core::ffi::c_int) as ptrdiff_t {
                lua_pushinteger(
                    (*ms).L,
                    (*ms).capture[i as usize].init.offset_from((*ms).src_init) as lua_Integer
                        + 1 as lua_Integer,
                );
            } else {
                lua_pushlstring((*ms).L, (*ms).capture[i as usize].init, l as size_t);
            }
        };
    }
}
unsafe extern "C" fn push_captures(
    mut ms: *mut MatchState,
    mut s: *const ::core::ffi::c_char,
    mut e: *const ::core::ffi::c_char,
) -> ::core::ffi::c_int {
    unsafe {
        let mut i: ::core::ffi::c_int = 0;
        let mut nlevels: ::core::ffi::c_int = if (*ms).level == 0 as ::core::ffi::c_int && !s.is_null() {
            1 as ::core::ffi::c_int
        } else {
            (*ms).level
        };
        luaL_checkstack(
            (*ms).L,
            nlevels,
            b"too many captures\0".as_ptr() as *const ::core::ffi::c_char,
        );
        i = 0 as ::core::ffi::c_int;
        while i < nlevels {
            push_onecapture(ms, i, s, e);
            i += 1;
        }
        return nlevels;
    }
}
unsafe extern "C" fn nospecials(mut p: *const ::core::ffi::c_char, mut l: size_t) -> ::core::ffi::c_int {
    unsafe {
        let mut upto: size_t = 0 as size_t;
        loop {
            if !strpbrk(
                p.offset(upto as isize),
                b"^$*+?.([%-\0".as_ptr() as *const ::core::ffi::c_char,
            )
            .is_null()
            {
                return 0 as ::core::ffi::c_int;
            }
            upto = upto.wrapping_add(strlen(p.offset(upto as isize)).wrapping_add(1 as size_t));
            if !(upto <= l) {
                break;
            }
        }
        return 1 as ::core::ffi::c_int;
    }
}
unsafe extern "C" fn str_find_aux(mut L: *mut lua_State, mut find: ::core::ffi::c_int) -> ::core::ffi::c_int {
    unsafe {
        let mut ls: size_t = 0;
        let mut lp: size_t = 0;
        let mut s: *const ::core::ffi::c_char = luaL_checklstring(L, 1 as ::core::ffi::c_int, &raw mut ls);
        let mut p: *const ::core::ffi::c_char = luaL_checklstring(L, 2 as ::core::ffi::c_int, &raw mut lp);
        let mut init: size_t = posrelat(
            luaL_optinteger(L, 3 as ::core::ffi::c_int, 1 as lua_Integer) as ptrdiff_t,
            ls,
        );
        if init < 1 as size_t {
            init = 1 as size_t;
        } else if init > ls.wrapping_add(1 as size_t) {
            lua_pushnil(L);
            return 1 as ::core::ffi::c_int;
        }
        if find != 0 && (lua_toboolean(L, 4 as ::core::ffi::c_int) != 0 || nospecials(p, lp) != 0) {
            let mut s2: *const ::core::ffi::c_char = lmemfind(
                s.offset(init as isize)
                    .offset(-(1 as ::core::ffi::c_int as isize)),
                ls.wrapping_sub(init).wrapping_add(1 as size_t),
                p,
                lp,
            );
            if !s2.is_null() {
                lua_pushinteger(L, s2.offset_from(s) as lua_Integer + 1 as lua_Integer);
                lua_pushinteger(
                    L,
                    (s2.offset_from(s) as ::core::ffi::c_long as size_t).wrapping_add(lp) as lua_Integer,
                );
                return 2 as ::core::ffi::c_int;
            }
        } else {
            let mut ms: MatchState = MatchState {
                src_init: ::core::ptr::null::<::core::ffi::c_char>(),
                src_end: ::core::ptr::null::<::core::ffi::c_char>(),
                p_end: ::core::ptr::null::<::core::ffi::c_char>(),
                L: ::core::ptr::null_mut::<lua_State>(),
                level: 0,
                capture: [MatchCapture {
                    init: ::core::ptr::null::<::core::ffi::c_char>(),
                    len: 0,
                }; 32],
            };
            let mut s1: *const ::core::ffi::c_char = s
                .offset(init as isize)
                .offset(-(1 as ::core::ffi::c_int as isize));
            let mut anchor: ::core::ffi::c_int =
                (*p as ::core::ffi::c_int == '^' as i32) as ::core::ffi::c_int;
            if anchor != 0 {
                p = p.offset(1);
                lp = lp.wrapping_sub(1);
            }
            ms.L = L;
            ms.src_init = s;
            ms.src_end = s.offset(ls as isize);
            ms.p_end = p.offset(lp as isize);
            loop {
                let mut res: *const ::core::ffi::c_char = ::core::ptr::null::<::core::ffi::c_char>();
                ms.level = 0 as ::core::ffi::c_int;
                res = match_0(&raw mut ms, s1, p);
                if !res.is_null() {
                    if find != 0 {
                        lua_pushinteger(L, s1.offset_from(s) as lua_Integer + 1 as lua_Integer);
                        lua_pushinteger(L, res.offset_from(s) as lua_Integer);
                        return push_captures(
                            &raw mut ms,
                            ::core::ptr::null::<::core::ffi::c_char>(),
                            ::core::ptr::null::<::core::ffi::c_char>(),
                        ) + 2 as ::core::ffi::c_int;
                    } else {
                        return push_captures(&raw mut ms, s1, res);
                    }
                }
                let c2rust_fresh12 = s1;
                s1 = s1.offset(1);
                if !(c2rust_fresh12 < ms.src_end && anchor == 0) {
                    break;
                }
            }
        }
        lua_pushnil(L);
        return 1 as ::core::ffi::c_int;
    }
}
unsafe extern "C" fn str_find(mut L: *mut lua_State) -> ::core::ffi::c_int {
    unsafe {
        return str_find_aux(L, 1 as ::core::ffi::c_int);
    }
}
unsafe extern "C" fn str_match(mut L: *mut lua_State) -> ::core::ffi::c_int {
    unsafe {
        return str_find_aux(L, 0 as ::core::ffi::c_int);
    }
}
unsafe extern "C" fn gmatch_aux(mut L: *mut lua_State) -> ::core::ffi::c_int {
    unsafe {
        let mut ms: MatchState = MatchState {
            src_init: ::core::ptr::null::<::core::ffi::c_char>(),
            src_end: ::core::ptr::null::<::core::ffi::c_char>(),
            p_end: ::core::ptr::null::<::core::ffi::c_char>(),
            L: ::core::ptr::null_mut::<lua_State>(),
            level: 0,
            capture: [MatchCapture {
                init: ::core::ptr::null::<::core::ffi::c_char>(),
                len: 0,
            }; 32],
        };
        let mut ls: size_t = 0;
        let mut lp: size_t = 0;
        let mut s: *const ::core::ffi::c_char = lua_tolstring(
            L,
            -(1000000 as ::core::ffi::c_int) - 1000 as ::core::ffi::c_int - 1 as ::core::ffi::c_int,
            &raw mut ls,
        );
        let mut p: *const ::core::ffi::c_char = lua_tolstring(
            L,
            -(1000000 as ::core::ffi::c_int) - 1000 as ::core::ffi::c_int - 2 as ::core::ffi::c_int,
            &raw mut lp,
        );
        let mut src: *const ::core::ffi::c_char = ::core::ptr::null::<::core::ffi::c_char>();
        ms.L = L;
        ms.src_init = s;
        ms.src_end = s.offset(ls as isize);
        ms.p_end = p.offset(lp as isize);
        src = s.offset(lua_tointegerx(
            L,
            -(1000000 as ::core::ffi::c_int) - 1000 as ::core::ffi::c_int - 3 as ::core::ffi::c_int,
            ::core::ptr::null_mut::<::core::ffi::c_int>(),
        ) as size_t as isize);
        while src <= ms.src_end {
            let mut e: *const ::core::ffi::c_char = ::core::ptr::null::<::core::ffi::c_char>();
            ms.level = 0 as ::core::ffi::c_int;
            e = match_0(&raw mut ms, src, p);
            if !e.is_null() {
                let mut newstart: lua_Integer = e.offset_from(s) as lua_Integer;
                if e == src {
                    newstart += 1;
                }
                lua_pushinteger(L, newstart);
                lua_replace(
                    L,
                    -(1000000 as ::core::ffi::c_int) - 1000 as ::core::ffi::c_int - 3 as ::core::ffi::c_int,
                );
                return push_captures(&raw mut ms, src, e);
            }
            src = src.offset(1);
        }
        return 0 as ::core::ffi::c_int;
    }
}
unsafe extern "C" fn gmatch(mut L: *mut lua_State) -> ::core::ffi::c_int {
    unsafe {
        luaL_checklstring(L, 1 as ::core::ffi::c_int, ::core::ptr::null_mut::<size_t>());
        luaL_checklstring(L, 2 as ::core::ffi::c_int, ::core::ptr::null_mut::<size_t>());
        lua_settop(L, 2 as ::core::ffi::c_int);
        lua_pushinteger(L, 0 as lua_Integer);
        lua_pushcclosure(
            L,
            Some(gmatch_aux as unsafe extern "C" fn(*mut lua_State) -> ::core::ffi::c_int),
            3 as ::core::ffi::c_int,
        );
        return 1 as ::core::ffi::c_int;
    }
}
unsafe extern "C" fn add_s(
    mut ms: *mut MatchState,
    mut b: *mut luaL_Buffer,
    mut s: *const ::core::ffi::c_char,
    mut e: *const ::core::ffi::c_char,
) {
    unsafe {
        let mut l: size_t = 0;
        let mut i: size_t = 0;
        let mut news: *const ::core::ffi::c_char =
            lua_tolstring((*ms).L, 3 as ::core::ffi::c_int, &raw mut l);
        i = 0 as size_t;
        while i < l {
            if *news.offset(i as isize) as ::core::ffi::c_int != '%' as i32 {
                ((*b).n < (*b).size || !luaL_prepbuffsize(b, 1 as size_t).is_null()) as ::core::ffi::c_int;
                let c2rust_fresh17 = (*b).n;
                (*b).n = (*b).n.wrapping_add(1);
                *(*b).b.offset(c2rust_fresh17 as isize) = *news.offset(i as isize);
            } else {
                i = i.wrapping_add(1);
                if !crate::ascii_ctype::is_digit(
                    *news.offset(i as isize) as ::core::ffi::c_uchar as ::core::ffi::c_int
                ) {
                    if *news.offset(i as isize) as ::core::ffi::c_int != '%' as i32 {
                        crate::lauxlib::luaL_error(
                            (*ms).L,
                            b"invalid use of '%c' in replacement string\0".as_ptr()
                                as *const ::core::ffi::c_char,
                            &[crate::fmtargs::LuaFmtArg::Char('%' as i32 as ::core::ffi::c_int)],
                        );
                    }
                    ((*b).n < (*b).size || !luaL_prepbuffsize(b, 1 as size_t).is_null())
                        as ::core::ffi::c_int;
                    let c2rust_fresh18 = (*b).n;
                    (*b).n = (*b).n.wrapping_add(1);
                    *(*b).b.offset(c2rust_fresh18 as isize) = *news.offset(i as isize);
                } else if *news.offset(i as isize) as ::core::ffi::c_int == '0' as i32 {
                    luaL_addlstring(b, s, e.offset_from(s) as ::core::ffi::c_long as size_t);
                } else {
                    push_onecapture(
                        ms,
                        *news.offset(i as isize) as ::core::ffi::c_int - '1' as i32,
                        s,
                        e,
                    );
                    luaL_addvalue(b);
                }
            }
            i = i.wrapping_add(1);
        }
    }
}
unsafe extern "C" fn add_value(
    mut ms: *mut MatchState,
    mut b: *mut luaL_Buffer,
    mut s: *const ::core::ffi::c_char,
    mut e: *const ::core::ffi::c_char,
    mut tr: ::core::ffi::c_int,
) {
    unsafe {
        let mut L: *mut lua_State = (*ms).L;
        match tr {
            6 => {
                let mut n: ::core::ffi::c_int = 0;
                lua_pushvalue(L, 3 as ::core::ffi::c_int);
                n = push_captures(ms, s, e);
                lua_callk(L, n, 1 as ::core::ffi::c_int, 0 as ::core::ffi::c_int, None);
            }
            5 => {
                push_onecapture(ms, 0 as ::core::ffi::c_int, s, e);
                lua_gettable(L, 3 as ::core::ffi::c_int);
            }
            _ => {
                add_s(ms, b, s, e);
                return;
            }
        }
        if lua_toboolean(L, -(1 as ::core::ffi::c_int)) == 0 {
            lua_settop(L, -(1 as ::core::ffi::c_int) - 1 as ::core::ffi::c_int);
            lua_pushlstring(L, s, e.offset_from(s) as ::core::ffi::c_long as size_t);
        } else if lua_isstringornumberconvertabletostring(L, -(1 as ::core::ffi::c_int)) == 0 {
            crate::lauxlib::luaL_error(
                L,
                b"invalid replacement value (a %s)\0".as_ptr() as *const ::core::ffi::c_char,
                &[crate::fmtargs::LuaFmtArg::Str(
                    lua_typename(L, lua_type(L, -(1 as ::core::ffi::c_int))) as *const ::core::ffi::c_char,
                )],
            );
        }
        luaL_addvalue(b);
    }
}
unsafe extern "C" fn str_gsub(mut L: *mut lua_State) -> ::core::ffi::c_int {
    unsafe {
        let mut srcl: size_t = 0;
        let mut lp: size_t = 0;
        let mut src: *const ::core::ffi::c_char =
            luaL_checklstring(L, 1 as ::core::ffi::c_int, &raw mut srcl);
        let mut p: *const ::core::ffi::c_char = luaL_checklstring(L, 2 as ::core::ffi::c_int, &raw mut lp);
        let mut tr: ::core::ffi::c_int = lua_type(L, 3 as ::core::ffi::c_int);
        let mut max_s: size_t = luaL_optinteger(
            L,
            4 as ::core::ffi::c_int,
            srcl.wrapping_add(1 as size_t) as lua_Integer,
        ) as size_t;
        let mut anchor: ::core::ffi::c_int = (*p as ::core::ffi::c_int == '^' as i32) as ::core::ffi::c_int;
        let mut n: size_t = 0 as size_t;
        let mut ms: MatchState = MatchState {
            src_init: ::core::ptr::null::<::core::ffi::c_char>(),
            src_end: ::core::ptr::null::<::core::ffi::c_char>(),
            p_end: ::core::ptr::null::<::core::ffi::c_char>(),
            L: ::core::ptr::null_mut::<lua_State>(),
            level: 0,
            capture: [MatchCapture {
                init: ::core::ptr::null::<::core::ffi::c_char>(),
                len: 0,
            }; 32],
        };
        let mut b: luaL_Buffer = luaL_Buffer {
            b: ::core::ptr::null_mut::<::core::ffi::c_char>(),
            size: 0,
            n: 0,
            L: ::core::ptr::null_mut::<lua_State>(),
            initb: [0; 8192],
        };
        (tr == 3 as ::core::ffi::c_int
            || tr == 4 as ::core::ffi::c_int
            || tr == 6 as ::core::ffi::c_int
            || tr == 5 as ::core::ffi::c_int
            || luaL_argerror(
                L,
                3 as ::core::ffi::c_int,
                b"string/function/table expected\0".as_ptr() as *const ::core::ffi::c_char,
            ) != 0) as ::core::ffi::c_int;
        luaL_buffinit(L, &raw mut b);
        if anchor != 0 {
            p = p.offset(1);
            lp = lp.wrapping_sub(1);
        }
        ms.L = L;
        ms.src_init = src;
        ms.src_end = src.offset(srcl as isize);
        ms.p_end = p.offset(lp as isize);
        while n < max_s {
            let mut e: *const ::core::ffi::c_char = ::core::ptr::null::<::core::ffi::c_char>();
            ms.level = 0 as ::core::ffi::c_int;
            e = match_0(&raw mut ms, src, p);
            if !e.is_null() {
                n = n.wrapping_add(1);
                add_value(&raw mut ms, &raw mut b, src, e, tr);
            }
            if !e.is_null() && e > src {
                src = e;
            } else {
                if !(src < ms.src_end) {
                    break;
                }
                (b.n < b.size || !luaL_prepbuffsize(&raw mut b, 1 as size_t).is_null()) as ::core::ffi::c_int;
                let c2rust_fresh15 = src;
                src = src.offset(1);
                let c2rust_fresh16 = b.n;
                b.n = b.n.wrapping_add(1);
                *b.b.offset(c2rust_fresh16 as isize) = *c2rust_fresh15;
            }
            if anchor != 0 {
                break;
            }
        }
        luaL_addlstring(
            &raw mut b,
            src,
            ms.src_end.offset_from(src) as ::core::ffi::c_long as size_t,
        );
        luaL_pushresult(&raw mut b);
        lua_pushinteger(L, n as lua_Integer);
        return 2 as ::core::ffi::c_int;
    }
}
unsafe extern "C" fn addquoted(mut L: *mut lua_State, mut b: *mut luaL_Buffer, mut arg: ::core::ffi::c_int) {
    unsafe {
        let mut l: size_t = 0;
        let mut s: *const ::core::ffi::c_char = luaL_checklstring(L, arg, &raw mut l);
        ((*b).n < (*b).size || !luaL_prepbuffsize(b, 1 as size_t).is_null()) as ::core::ffi::c_int;
        let c2rust_fresh24 = (*b).n;
        (*b).n = (*b).n.wrapping_add(1);
        *(*b).b.offset(c2rust_fresh24 as isize) = '"' as i32 as ::core::ffi::c_char;
        loop {
            let c2rust_fresh25 = l;
            l = l.wrapping_sub(1);
            if !(c2rust_fresh25 != 0) {
                break;
            }
            if *s as ::core::ffi::c_int == '"' as i32
                || *s as ::core::ffi::c_int == '\\' as i32
                || *s as ::core::ffi::c_int == '\n' as i32
            {
                ((*b).n < (*b).size || !luaL_prepbuffsize(b, 1 as size_t).is_null()) as ::core::ffi::c_int;
                let c2rust_fresh26 = (*b).n;
                (*b).n = (*b).n.wrapping_add(1);
                *(*b).b.offset(c2rust_fresh26 as isize) = '\\' as i32 as ::core::ffi::c_char;
                ((*b).n < (*b).size || !luaL_prepbuffsize(b, 1 as size_t).is_null()) as ::core::ffi::c_int;
                let c2rust_fresh27 = (*b).n;
                (*b).n = (*b).n.wrapping_add(1);
                *(*b).b.offset(c2rust_fresh27 as isize) = *s;
            } else if *s as ::core::ffi::c_int == '\0' as i32
                || crate::ascii_ctype::is_cntrl(*s as ::core::ffi::c_uchar as ::core::ffi::c_int)
            {
                let mut buff: [::core::ffi::c_char; 10] = [0; 10];
                if !crate::ascii_ctype::is_digit(*s.offset(1 as ::core::ffi::c_int as isize)
                    as ::core::ffi::c_uchar
                    as ::core::ffi::c_int)
                {
                    crate::dlua_printf::write_decimal_escape(
                        &raw mut buff as *mut ::core::ffi::c_char,
                        *s as ::core::ffi::c_uchar,
                        false,
                    );
                } else {
                    crate::dlua_printf::write_decimal_escape(
                        &raw mut buff as *mut ::core::ffi::c_char,
                        *s as ::core::ffi::c_uchar,
                        true,
                    );
                }
                luaL_addstring(b, &raw mut buff as *mut ::core::ffi::c_char);
            } else {
                ((*b).n < (*b).size || !luaL_prepbuffsize(b, 1 as size_t).is_null()) as ::core::ffi::c_int;
                let c2rust_fresh28 = (*b).n;
                (*b).n = (*b).n.wrapping_add(1);
                *(*b).b.offset(c2rust_fresh28 as isize) = *s;
            }
            s = s.offset(1);
        }
        ((*b).n < (*b).size || !luaL_prepbuffsize(b, 1 as size_t).is_null()) as ::core::ffi::c_int;
        let c2rust_fresh29 = (*b).n;
        (*b).n = (*b).n.wrapping_add(1);
        *(*b).b.offset(c2rust_fresh29 as isize) = '"' as i32 as ::core::ffi::c_char;
    }
}
unsafe extern "C" fn scanformat(
    mut L: *mut lua_State,
    mut strfrmt: *const ::core::ffi::c_char,
    mut form: *mut ::core::ffi::c_char,
) -> *const ::core::ffi::c_char {
    unsafe {
        let mut p: *const ::core::ffi::c_char = strfrmt;
        while *p as ::core::ffi::c_int != '\0' as i32
            && !strchr(
                b"-+ #0\0".as_ptr() as *const ::core::ffi::c_char,
                *p as ::core::ffi::c_int,
            )
            .is_null()
        {
            p = p.offset(1);
        }
        if p.offset_from(strfrmt) as ::core::ffi::c_long as usize
            >= (::core::mem::size_of::<[::core::ffi::c_char; 6]>() as usize)
                .wrapping_div(::core::mem::size_of::<::core::ffi::c_char>() as usize)
        {
            crate::lauxlib::luaL_error(
                L,
                b"invalid format (repeated flags)\0".as_ptr() as *const ::core::ffi::c_char,
                &[],
            );
        }
        if crate::ascii_ctype::is_digit(*p as ::core::ffi::c_uchar as ::core::ffi::c_int) {
            p = p.offset(1);
        }
        if crate::ascii_ctype::is_digit(*p as ::core::ffi::c_uchar as ::core::ffi::c_int) {
            p = p.offset(1);
        }
        if *p as ::core::ffi::c_int == '.' as i32 {
            p = p.offset(1);
            if crate::ascii_ctype::is_digit(*p as ::core::ffi::c_uchar as ::core::ffi::c_int) {
                p = p.offset(1);
            }
            if crate::ascii_ctype::is_digit(*p as ::core::ffi::c_uchar as ::core::ffi::c_int) {
                p = p.offset(1);
            }
        }
        if crate::ascii_ctype::is_digit(*p as ::core::ffi::c_uchar as ::core::ffi::c_int) {
            crate::lauxlib::luaL_error(
                L,
                b"invalid format (width or precision too long)\0".as_ptr() as *const ::core::ffi::c_char,
                &[],
            );
        }
        let c2rust_fresh30 = form;
        form = form.offset(1);
        *c2rust_fresh30 = '%' as i32 as ::core::ffi::c_char;
        memcpy(
            form as *mut ::core::ffi::c_void,
            strfrmt as *const ::core::ffi::c_void,
            ((p.offset_from(strfrmt) as ::core::ffi::c_long + 1 as ::core::ffi::c_long) as size_t)
                .wrapping_mul(::core::mem::size_of::<::core::ffi::c_char>() as size_t),
        );
        form =
            form.offset((p.offset_from(strfrmt) as ::core::ffi::c_long + 1 as ::core::ffi::c_long) as isize);
        *form = '\0' as i32 as ::core::ffi::c_char;
        return p;
    }
}
unsafe extern "C" fn addlenmod(mut form: *mut ::core::ffi::c_char, mut lenmod: *const ::core::ffi::c_char) {
    unsafe {
        let mut l: size_t = strlen(form);
        let mut lm: size_t = strlen(lenmod);
        let mut spec: ::core::ffi::c_char = *form.offset(l.wrapping_sub(1 as size_t) as isize);
        strcpy(
            form.offset(l as isize)
                .offset(-(1 as ::core::ffi::c_int as isize)),
            lenmod,
        );
        *form.offset(l.wrapping_add(lm).wrapping_sub(1 as size_t) as isize) = spec;
        *form.offset(l.wrapping_add(lm) as isize) = '\0' as i32 as ::core::ffi::c_char;
    }
}
unsafe extern "C" fn str_format(mut L: *mut lua_State) -> ::core::ffi::c_int {
    unsafe {
        let mut top: ::core::ffi::c_int = lua_gettop(L);
        let mut arg: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
        let mut sfl: size_t = 0;
        let mut strfrmt: *const ::core::ffi::c_char = luaL_checklstring(L, arg, &raw mut sfl);
        let mut strfrmt_end: *const ::core::ffi::c_char = strfrmt.offset(sfl as isize);
        let mut b: luaL_Buffer = luaL_Buffer {
            b: ::core::ptr::null_mut::<::core::ffi::c_char>(),
            size: 0,
            n: 0,
            L: ::core::ptr::null_mut::<lua_State>(),
            initb: [0; 8192],
        };
        luaL_buffinit(L, &raw mut b);
        while strfrmt < strfrmt_end {
            if *strfrmt as ::core::ffi::c_int != '%' as i32 {
                (b.n < b.size || !luaL_prepbuffsize(&raw mut b, 1 as size_t).is_null()) as ::core::ffi::c_int;
                let c2rust_fresh19 = strfrmt;
                strfrmt = strfrmt.offset(1);
                let c2rust_fresh20 = b.n;
                b.n = b.n.wrapping_add(1);
                *b.b.offset(c2rust_fresh20 as isize) = *c2rust_fresh19;
            } else {
                strfrmt = strfrmt.offset(1);
                if *strfrmt as ::core::ffi::c_int == '%' as i32 {
                    (b.n < b.size || !luaL_prepbuffsize(&raw mut b, 1 as size_t).is_null())
                        as ::core::ffi::c_int;
                    let c2rust_fresh21 = strfrmt;
                    strfrmt = strfrmt.offset(1);
                    let c2rust_fresh22 = b.n;
                    b.n = b.n.wrapping_add(1);
                    *b.b.offset(c2rust_fresh22 as isize) = *c2rust_fresh21;
                } else {
                    let mut form: [::core::ffi::c_char; 19] = [0; 19];
                    let mut buff: *mut ::core::ffi::c_char = luaL_prepbuffsize(&raw mut b, 512 as size_t);
                    let mut nb: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
                    arg += 1;
                    if arg > top {
                        luaL_argerror(L, arg, b"no value\0".as_ptr() as *const ::core::ffi::c_char);
                    }
                    strfrmt = scanformat(L, strfrmt, &raw mut form as *mut ::core::ffi::c_char);
                    let c2rust_fresh23 = strfrmt;
                    strfrmt = strfrmt.offset(1);
                    match *c2rust_fresh23 as ::core::ffi::c_int {
                        99 => {
                            nb = crate::dlua_printf::write_format_char(
                                buff,
                                &raw mut form as *mut ::core::ffi::c_char,
                                luaL_checkinteger(L, arg) as ::core::ffi::c_int,
                            );
                        }
                        100 | 105 | 111 | 117 | 120 | 88 => {
                            let mut n: lua_Integer = luaL_checkinteger(L, arg);
                            addlenmod(
                                &raw mut form as *mut ::core::ffi::c_char,
                                b"ll\0".as_ptr() as *const ::core::ffi::c_char,
                            );
                            nb = crate::dlua_printf::write_format_integer(
                                buff,
                                &raw mut form as *mut ::core::ffi::c_char,
                                n as i64,
                            );
                        }
                        101 | 69 | 102 | 97 | 65 | 103 | 71 => {
                            addlenmod(
                                &raw mut form as *mut ::core::ffi::c_char,
                                b"\0".as_ptr() as *const ::core::ffi::c_char,
                            );
                            nb = crate::dlua_printf::write_format_number(
                                buff,
                                &raw mut form as *mut ::core::ffi::c_char,
                                luaL_checknumber(L, arg),
                            );
                        }
                        113 => {
                            addquoted(L, &raw mut b, arg);
                        }
                        115 => {
                            let mut l: size_t = 0;
                            let mut s: *const ::core::ffi::c_char = luaL_tolstring(L, arg, &raw mut l);
                            if strchr(&raw mut form as *mut ::core::ffi::c_char, '.' as i32).is_null()
                                && l >= 100 as size_t
                            {
                                luaL_addvalue(&raw mut b);
                            } else {
                                nb = crate::dlua_printf::write_format_string(
                                    buff,
                                    &raw mut form as *mut ::core::ffi::c_char,
                                    s,
                                );
                                lua_settop(L, -(1 as ::core::ffi::c_int) - 1 as ::core::ffi::c_int);
                            }
                        }
                        _ => {
                            return crate::lauxlib::luaL_error(
                                L,
                                b"invalid option '%%%c' to 'format'\0".as_ptr() as *const ::core::ffi::c_char,
                                &[crate::fmtargs::LuaFmtArg::Char(
                                    *strfrmt.offset(-(1 as ::core::ffi::c_int as isize)) as ::core::ffi::c_int
                                        as ::core::ffi::c_int,
                                )],
                            );
                        }
                    }
                    b.n = b.n.wrapping_add(nb as size_t);
                }
            }
        }
        luaL_pushresult(&raw mut b);
        return 1 as ::core::ffi::c_int;
    }
}
static mut nativeendian: NativeEndian = NativeEndian {
    dummy: 1 as ::core::ffi::c_int,
};
unsafe extern "C" fn digit(mut c: ::core::ffi::c_int) -> ::core::ffi::c_int {
    {
        return ('0' as i32 <= c && c <= '9' as i32) as ::core::ffi::c_int;
    }
}
unsafe extern "C" fn getnum(
    mut fmt: *mut *const ::core::ffi::c_char,
    mut df: ::core::ffi::c_int,
) -> ::core::ffi::c_int {
    unsafe {
        if digit(**fmt as ::core::ffi::c_int) == 0 {
            return df;
        } else {
            let mut a: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
            loop {
                let c2rust_fresh4 = *fmt;
                *fmt = (*fmt).offset(1);
                a = a * 10 as ::core::ffi::c_int + (*c2rust_fresh4 as ::core::ffi::c_int - '0' as i32);
                if !(digit(**fmt as ::core::ffi::c_int) != 0
                    && a <= (2147483647 as ::core::ffi::c_int - 9 as ::core::ffi::c_int)
                        / 10 as ::core::ffi::c_int)
                {
                    break;
                }
            }
            return a;
        };
    }
}
unsafe extern "C" fn getnumlimit(
    mut h: *mut Header,
    mut fmt: *mut *const ::core::ffi::c_char,
    mut df: ::core::ffi::c_int,
) -> ::core::ffi::c_int {
    unsafe {
        let mut sz: ::core::ffi::c_int = getnum(fmt, df);
        if sz > 16 as ::core::ffi::c_int || sz <= 0 as ::core::ffi::c_int {
            return crate::lauxlib::luaL_error(
                (*h).L,
                b"integral size (%d) out of limits [1,%d]\0".as_ptr() as *const ::core::ffi::c_char,
                &[
                    crate::fmtargs::LuaFmtArg::Int(sz as ::core::ffi::c_int),
                    crate::fmtargs::LuaFmtArg::Int(16 as ::core::ffi::c_int as ::core::ffi::c_int),
                ],
            );
        }
        return sz;
    }
}
unsafe extern "C" fn initheader(mut L: *mut lua_State, mut h: *mut Header) {
    unsafe {
        (*h).L = L;
        (*h).islittle = nativeendian.little as ::core::ffi::c_int;
        (*h).maxalign = 1 as ::core::ffi::c_int;
    }
}
unsafe extern "C" fn getoption(
    mut h: *mut Header,
    mut fmt: *mut *const ::core::ffi::c_char,
    mut size: *mut ::core::ffi::c_int,
) -> KOption {
    unsafe {
        let c2rust_fresh3 = *fmt;
        *fmt = (*fmt).offset(1);
        let mut opt: ::core::ffi::c_int = *c2rust_fresh3 as ::core::ffi::c_int;
        *size = 0 as ::core::ffi::c_int;
        match opt {
            98 => {
                *size = ::core::mem::size_of::<::core::ffi::c_char>() as ::core::ffi::c_int;
                return Kint;
            }
            66 => {
                *size = ::core::mem::size_of::<::core::ffi::c_char>() as ::core::ffi::c_int;
                return Kuint;
            }
            104 => {
                *size = ::core::mem::size_of::<::core::ffi::c_short>() as ::core::ffi::c_int;
                return Kint;
            }
            72 => {
                *size = ::core::mem::size_of::<::core::ffi::c_short>() as ::core::ffi::c_int;
                return Kuint;
            }
            108 => {
                *size = ::core::mem::size_of::<int64_t>() as ::core::ffi::c_int;
                return Kint;
            }
            76 => {
                *size = ::core::mem::size_of::<int64_t>() as ::core::ffi::c_int;
                return Kuint;
            }
            106 => {
                *size = ::core::mem::size_of::<lua_Integer>() as ::core::ffi::c_int;
                return Kint;
            }
            74 => {
                *size = ::core::mem::size_of::<lua_Integer>() as ::core::ffi::c_int;
                return Kuint;
            }
            84 => {
                *size = ::core::mem::size_of::<size_t>() as ::core::ffi::c_int;
                return Kuint;
            }
            102 => {
                *size = ::core::mem::size_of::<::core::ffi::c_float>() as ::core::ffi::c_int;
                return Kfloat;
            }
            110 => {
                *size = ::core::mem::size_of::<lua_Number>() as ::core::ffi::c_int;
                return Knumber;
            }
            100 => {
                *size = ::core::mem::size_of::<::core::ffi::c_double>() as ::core::ffi::c_int;
                return Kdouble;
            }
            105 => {
                *size = getnumlimit(
                    h,
                    fmt,
                    ::core::mem::size_of::<::core::ffi::c_int>() as ::core::ffi::c_int,
                );
                return Kint;
            }
            73 => {
                *size = getnumlimit(
                    h,
                    fmt,
                    ::core::mem::size_of::<::core::ffi::c_int>() as ::core::ffi::c_int,
                );
                return Kuint;
            }
            115 => {
                *size = getnumlimit(h, fmt, ::core::mem::size_of::<size_t>() as ::core::ffi::c_int);
                return Kstring;
            }
            99 => {
                *size = getnum(fmt, -(1 as ::core::ffi::c_int));
                if *size == -(1 as ::core::ffi::c_int) {
                    crate::lauxlib::luaL_error(
                        (*h).L,
                        b"missing size for format option 'c'\0".as_ptr() as *const ::core::ffi::c_char,
                        &[],
                    );
                }
                return Kchar;
            }
            122 => return Kzstr,
            120 => {
                *size = 1 as ::core::ffi::c_int;
                return Kpadding;
            }
            88 => return Kpaddalign,
            32 => {}
            60 => {
                (*h).islittle = 1 as ::core::ffi::c_int;
            }
            62 => {
                (*h).islittle = 0 as ::core::ffi::c_int;
            }
            61 => {
                (*h).islittle = nativeendian.little as ::core::ffi::c_int;
            }
            33 => {
                let maxalign: ::core::ffi::c_int = 8 as ::core::ffi::c_ulong as ::core::ffi::c_int;
                (*h).maxalign = getnumlimit(h, fmt, maxalign);
            }
            _ => {
                crate::lauxlib::luaL_error(
                    (*h).L,
                    b"invalid format option '%c'\0".as_ptr() as *const ::core::ffi::c_char,
                    &[crate::fmtargs::LuaFmtArg::Char(opt as ::core::ffi::c_int)],
                );
            }
        }
        return Knop;
    }
}
unsafe extern "C" fn getdetails(
    mut h: *mut Header,
    mut totalsize: size_t,
    mut fmt: *mut *const ::core::ffi::c_char,
    mut psize: *mut ::core::ffi::c_int,
    mut ntoalign: *mut ::core::ffi::c_int,
) -> KOption {
    unsafe {
        let mut opt: KOption = getoption(h, fmt, psize);
        let mut align: ::core::ffi::c_int = *psize;
        if opt as ::core::ffi::c_uint == Kpaddalign as ::core::ffi::c_int as ::core::ffi::c_uint {
            if **fmt as ::core::ffi::c_int == '\0' as i32
                || getoption(h, fmt, &raw mut align) as ::core::ffi::c_uint
                    == Kchar as ::core::ffi::c_int as ::core::ffi::c_uint
                || align == 0 as ::core::ffi::c_int
            {
                luaL_argerror(
                    (*h).L,
                    1 as ::core::ffi::c_int,
                    b"invalid next option for option 'X'\0".as_ptr() as *const ::core::ffi::c_char,
                );
            }
        }
        if align <= 1 as ::core::ffi::c_int
            || opt as ::core::ffi::c_uint == Kchar as ::core::ffi::c_int as ::core::ffi::c_uint
        {
            *ntoalign = 0 as ::core::ffi::c_int;
        } else {
            if align > (*h).maxalign {
                align = (*h).maxalign;
            }
            if align & align - 1 as ::core::ffi::c_int != 0 as ::core::ffi::c_int {
                luaL_argerror(
                    (*h).L,
                    1 as ::core::ffi::c_int,
                    b"format asks for alignment not power of 2\0".as_ptr() as *const ::core::ffi::c_char,
                );
            }
            *ntoalign = align
                - (totalsize & (align - 1 as ::core::ffi::c_int) as size_t) as ::core::ffi::c_int
                & align - 1 as ::core::ffi::c_int;
        }
        return opt;
    }
}
unsafe extern "C" fn packint(
    mut b: *mut luaL_Buffer,
    mut n: size_t,
    mut islittle: ::core::ffi::c_int,
    mut size: ::core::ffi::c_int,
    mut neg: ::core::ffi::c_int,
) {
    unsafe {
        let mut buff: *mut ::core::ffi::c_char = luaL_prepbuffsize(b, size as size_t);
        let mut i: ::core::ffi::c_int = 0;
        *buff.offset(
            (if islittle != 0 {
                0 as ::core::ffi::c_int
            } else {
                size - 1 as ::core::ffi::c_int
            }) as isize,
        ) = (n & (((1 as ::core::ffi::c_int) << 8 as ::core::ffi::c_int) - 1 as ::core::ffi::c_int) as size_t)
            as ::core::ffi::c_char;
        i = 1 as ::core::ffi::c_int;
        while i < size {
            n >>= 8 as ::core::ffi::c_int;
            *buff.offset(
                (if islittle != 0 {
                    i
                } else {
                    size - 1 as ::core::ffi::c_int - i
                }) as isize,
            ) = (n
                & (((1 as ::core::ffi::c_int) << 8 as ::core::ffi::c_int) - 1 as ::core::ffi::c_int)
                    as size_t) as ::core::ffi::c_char;
            i += 1;
        }
        if neg != 0 && size > ::core::mem::size_of::<lua_Integer>() as ::core::ffi::c_int {
            i = ::core::mem::size_of::<lua_Integer>() as ::core::ffi::c_int;
            while i < size {
                *buff.offset(
                    (if islittle != 0 {
                        i
                    } else {
                        size - 1 as ::core::ffi::c_int - i
                    }) as isize,
                ) = (((1 as ::core::ffi::c_int) << 8 as ::core::ffi::c_int) - 1 as ::core::ffi::c_int)
                    as ::core::ffi::c_char;
                i += 1;
            }
        }
        (*b).n = (*b).n.wrapping_add(size as size_t);
    }
}
unsafe extern "C" fn copywithendian(
    mut dest: *mut ::core::ffi::c_char,
    mut src: *const ::core::ffi::c_char,
    mut size: ::core::ffi::c_int,
    mut islittle: ::core::ffi::c_int,
) {
    unsafe {
        if islittle == nativeendian.little as ::core::ffi::c_int {
            memcpy(
                dest as *mut ::core::ffi::c_void,
                src as *const ::core::ffi::c_void,
                size as size_t,
            );
        } else {
            dest = dest.offset((size - 1 as ::core::ffi::c_int) as isize);
            loop {
                let c2rust_fresh0 = size;
                size = size - 1;
                if !(c2rust_fresh0 != 0 as ::core::ffi::c_int) {
                    break;
                }
                let c2rust_fresh1 = src;
                src = src.offset(1);
                let c2rust_fresh2 = dest;
                dest = dest.offset(-1);
                *c2rust_fresh2 = *c2rust_fresh1;
            }
        };
    }
}
unsafe extern "C" fn str_pack(mut L: *mut lua_State) -> ::core::ffi::c_int {
    unsafe {
        let mut b: luaL_Buffer = luaL_Buffer {
            b: ::core::ptr::null_mut::<::core::ffi::c_char>(),
            size: 0,
            n: 0,
            L: ::core::ptr::null_mut::<lua_State>(),
            initb: [0; 8192],
        };
        let mut h: Header = Header {
            L: ::core::ptr::null_mut::<lua_State>(),
            islittle: 0,
            maxalign: 0,
        };
        let mut fmt: *const ::core::ffi::c_char =
            luaL_checklstring(L, 1 as ::core::ffi::c_int, ::core::ptr::null_mut::<size_t>());
        let mut arg: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
        let mut totalsize: size_t = 0 as size_t;
        initheader(L, &raw mut h);
        lua_pushnil(L);
        luaL_buffinit(L, &raw mut b);
        while *fmt as ::core::ffi::c_int != '\0' as i32 {
            let mut size: ::core::ffi::c_int = 0;
            let mut ntoalign: ::core::ffi::c_int = 0;
            let mut opt: KOption = getdetails(
                &raw mut h,
                totalsize,
                &raw mut fmt,
                &raw mut size,
                &raw mut ntoalign,
            );
            totalsize = totalsize.wrapping_add((ntoalign + size) as size_t);
            loop {
                let c2rust_fresh5 = ntoalign;
                ntoalign = ntoalign - 1;
                if !(c2rust_fresh5 > 0 as ::core::ffi::c_int) {
                    break;
                }
                (b.n < b.size || !luaL_prepbuffsize(&raw mut b, 1 as size_t).is_null()) as ::core::ffi::c_int;
                let c2rust_fresh6 = b.n;
                b.n = b.n.wrapping_add(1);
                *b.b.offset(c2rust_fresh6 as isize) = 0 as ::core::ffi::c_char;
            }
            arg += 1;
            let mut c2rust_current_block_33: u64;
            match opt as ::core::ffi::c_uint {
                0 => {
                    let mut n: lua_Integer = luaL_checkinteger(L, arg);
                    if size < ::core::mem::size_of::<lua_Integer>() as ::core::ffi::c_int {
                        let mut lim: lua_Integer = (1 as ::core::ffi::c_int as lua_Integer)
                            << size * 8 as ::core::ffi::c_int - 1 as ::core::ffi::c_int;
                        (-lim <= n && n < lim
                            || luaL_argerror(
                                L,
                                arg,
                                b"integer overflow\0".as_ptr() as *const ::core::ffi::c_char,
                            ) != 0) as ::core::ffi::c_int;
                    }
                    packint(
                        &raw mut b,
                        n as size_t,
                        h.islittle,
                        size,
                        (n < 0 as lua_Integer) as ::core::ffi::c_int,
                    );
                    c2rust_current_block_33 = 3222590281903869779;
                }
                1 => {
                    let mut n_0: lua_Integer = luaL_checkinteger(L, arg);
                    if size < ::core::mem::size_of::<lua_Integer>() as ::core::ffi::c_int {
                        ((n_0 as size_t)
                            < (1 as ::core::ffi::c_int as size_t) << size * 8 as ::core::ffi::c_int
                            || luaL_argerror(
                                L,
                                arg,
                                b"unsigned overflow\0".as_ptr() as *const ::core::ffi::c_char,
                            ) != 0) as ::core::ffi::c_int;
                    }
                    packint(
                        &raw mut b,
                        n_0 as size_t,
                        h.islittle,
                        size,
                        0 as ::core::ffi::c_int,
                    );
                    c2rust_current_block_33 = 3222590281903869779;
                }
                2 => {
                    let mut f: ::core::ffi::c_float = luaL_checknumber(L, arg) as ::core::ffi::c_float;
                    let mut buff: *mut ::core::ffi::c_char = luaL_prepbuffsize(
                        &raw mut b,
                        ::core::mem::size_of::<::core::ffi::c_float>() as size_t,
                    );
                    copywithendian(
                        buff,
                        &raw mut f as *mut ::core::ffi::c_char,
                        ::core::mem::size_of::<::core::ffi::c_float>() as ::core::ffi::c_int,
                        h.islittle,
                    );
                    b.n = b.n.wrapping_add(size as size_t);
                    c2rust_current_block_33 = 3222590281903869779;
                }
                3 => {
                    let mut f_0: lua_Number = luaL_checknumber(L, arg);
                    let mut buff_0: *mut ::core::ffi::c_char =
                        luaL_prepbuffsize(&raw mut b, ::core::mem::size_of::<lua_Number>() as size_t);
                    copywithendian(
                        buff_0,
                        &raw mut f_0 as *mut ::core::ffi::c_char,
                        ::core::mem::size_of::<lua_Number>() as ::core::ffi::c_int,
                        h.islittle,
                    );
                    b.n = b.n.wrapping_add(size as size_t);
                    c2rust_current_block_33 = 3222590281903869779;
                }
                4 => {
                    let mut f_1: ::core::ffi::c_double = luaL_checknumber(L, arg);
                    let mut buff_1: *mut ::core::ffi::c_char = luaL_prepbuffsize(
                        &raw mut b,
                        ::core::mem::size_of::<::core::ffi::c_double>() as size_t,
                    );
                    copywithendian(
                        buff_1,
                        &raw mut f_1 as *mut ::core::ffi::c_char,
                        ::core::mem::size_of::<::core::ffi::c_double>() as ::core::ffi::c_int,
                        h.islittle,
                    );
                    b.n = b.n.wrapping_add(size as size_t);
                    c2rust_current_block_33 = 3222590281903869779;
                }
                5 => {
                    let mut len: size_t = 0;
                    let mut s: *const ::core::ffi::c_char = luaL_checklstring(L, arg, &raw mut len);
                    (len <= size as size_t
                        || luaL_argerror(
                            L,
                            arg,
                            b"string longer than given size\0".as_ptr() as *const ::core::ffi::c_char,
                        ) != 0) as ::core::ffi::c_int;
                    luaL_addlstring(&raw mut b, s, len);
                    loop {
                        let c2rust_fresh7 = len;
                        len = len.wrapping_add(1);
                        if !(c2rust_fresh7 < size as size_t) {
                            break;
                        }
                        (b.n < b.size || !luaL_prepbuffsize(&raw mut b, 1 as size_t).is_null())
                            as ::core::ffi::c_int;
                        let c2rust_fresh8 = b.n;
                        b.n = b.n.wrapping_add(1);
                        *b.b.offset(c2rust_fresh8 as isize) = 0 as ::core::ffi::c_char;
                    }
                    c2rust_current_block_33 = 3222590281903869779;
                }
                6 => {
                    let mut len_0: size_t = 0;
                    let mut s_0: *const ::core::ffi::c_char = luaL_checklstring(L, arg, &raw mut len_0);
                    (size >= ::core::mem::size_of::<size_t>() as ::core::ffi::c_int
                        || len_0 < (1 as ::core::ffi::c_int as size_t) << size * 8 as ::core::ffi::c_int
                        || luaL_argerror(
                            L,
                            arg,
                            b"string length does not fit in given size\0".as_ptr()
                                as *const ::core::ffi::c_char,
                        ) != 0) as ::core::ffi::c_int;
                    packint(&raw mut b, len_0, h.islittle, size, 0 as ::core::ffi::c_int);
                    luaL_addlstring(&raw mut b, s_0, len_0);
                    totalsize = totalsize.wrapping_add(len_0);
                    c2rust_current_block_33 = 3222590281903869779;
                }
                7 => {
                    let mut len_1: size_t = 0;
                    let mut s_1: *const ::core::ffi::c_char = luaL_checklstring(L, arg, &raw mut len_1);
                    (strlen(s_1) == len_1
                        || luaL_argerror(
                            L,
                            arg,
                            b"string contains zeros\0".as_ptr() as *const ::core::ffi::c_char,
                        ) != 0) as ::core::ffi::c_int;
                    luaL_addlstring(&raw mut b, s_1, len_1);
                    (b.n < b.size || !luaL_prepbuffsize(&raw mut b, 1 as size_t).is_null())
                        as ::core::ffi::c_int;
                    let c2rust_fresh9 = b.n;
                    b.n = b.n.wrapping_add(1);
                    *b.b.offset(c2rust_fresh9 as isize) = '\0' as i32 as ::core::ffi::c_char;
                    totalsize = totalsize.wrapping_add(len_1.wrapping_add(1 as size_t));
                    c2rust_current_block_33 = 3222590281903869779;
                }
                8 => {
                    (b.n < b.size || !luaL_prepbuffsize(&raw mut b, 1 as size_t).is_null())
                        as ::core::ffi::c_int;
                    let c2rust_fresh10 = b.n;
                    b.n = b.n.wrapping_add(1);
                    *b.b.offset(c2rust_fresh10 as isize) = 0 as ::core::ffi::c_char;
                    c2rust_current_block_33 = 941308190605698136;
                }
                9 | 10 => {
                    c2rust_current_block_33 = 941308190605698136;
                }
                _ => {
                    c2rust_current_block_33 = 3222590281903869779;
                }
            }
            match c2rust_current_block_33 {
                941308190605698136 => {
                    arg -= 1;
                }
                _ => {}
            }
        }
        luaL_pushresult(&raw mut b);
        return 1 as ::core::ffi::c_int;
    }
}
unsafe extern "C" fn str_packsize(mut L: *mut lua_State) -> ::core::ffi::c_int {
    unsafe {
        let mut h: Header = Header {
            L: ::core::ptr::null_mut::<lua_State>(),
            islittle: 0,
            maxalign: 0,
        };
        let mut fmt: *const ::core::ffi::c_char =
            luaL_checklstring(L, 1 as ::core::ffi::c_int, ::core::ptr::null_mut::<size_t>());
        let mut totalsize: size_t = 0 as size_t;
        initheader(L, &raw mut h);
        while *fmt as ::core::ffi::c_int != '\0' as i32 {
            let mut size: ::core::ffi::c_int = 0;
            let mut ntoalign: ::core::ffi::c_int = 0;
            let mut opt: KOption = getdetails(
                &raw mut h,
                totalsize,
                &raw mut fmt,
                &raw mut size,
                &raw mut ntoalign,
            );
            (opt as ::core::ffi::c_uint != Kstring as ::core::ffi::c_int as ::core::ffi::c_uint
                && opt as ::core::ffi::c_uint != Kzstr as ::core::ffi::c_int as ::core::ffi::c_uint
                || luaL_argerror(
                    L,
                    1 as ::core::ffi::c_int,
                    b"variable-length format\0".as_ptr() as *const ::core::ffi::c_char,
                ) != 0) as ::core::ffi::c_int;
            size += ntoalign;
            (totalsize
                <= (!(0 as ::core::ffi::c_int as size_t) >> 1 as ::core::ffi::c_int)
                    .wrapping_sub(size as size_t)
                || luaL_argerror(
                    L,
                    1 as ::core::ffi::c_int,
                    b"format result too large\0".as_ptr() as *const ::core::ffi::c_char,
                ) != 0) as ::core::ffi::c_int;
            totalsize = totalsize.wrapping_add(size as size_t);
        }
        lua_pushinteger(L, totalsize as lua_Integer);
        return 1 as ::core::ffi::c_int;
    }
}
unsafe extern "C" fn unpackint(
    mut L: *mut lua_State,
    mut str: *const ::core::ffi::c_char,
    mut islittle: ::core::ffi::c_int,
    mut size: ::core::ffi::c_int,
    mut issigned: ::core::ffi::c_int,
) -> lua_Integer {
    unsafe {
        let mut res: size_t = 0 as size_t;
        let mut i: ::core::ffi::c_int = 0;
        let mut limit: ::core::ffi::c_int =
            if size <= ::core::mem::size_of::<lua_Integer>() as ::core::ffi::c_int {
                size
            } else {
                ::core::mem::size_of::<lua_Integer>() as ::core::ffi::c_int
            };
        i = limit - 1 as ::core::ffi::c_int;
        while i >= 0 as ::core::ffi::c_int {
            res <<= 8 as ::core::ffi::c_int;
            res |= *str.offset(
                (if islittle != 0 {
                    i
                } else {
                    size - 1 as ::core::ffi::c_int - i
                }) as isize,
            ) as ::core::ffi::c_uchar as size_t;
            i -= 1;
        }
        if size < ::core::mem::size_of::<lua_Integer>() as ::core::ffi::c_int {
            if issigned != 0 {
                let mut mask: size_t = (1 as ::core::ffi::c_int as size_t)
                    << size * 8 as ::core::ffi::c_int - 1 as ::core::ffi::c_int;
                res = (res ^ mask).wrapping_sub(mask);
            }
        } else if size > ::core::mem::size_of::<lua_Integer>() as ::core::ffi::c_int {
            let mut mask_0: ::core::ffi::c_int = if issigned == 0 || res as lua_Integer >= 0 as lua_Integer {
                0 as ::core::ffi::c_int
            } else {
                ((1 as ::core::ffi::c_int) << 8 as ::core::ffi::c_int) - 1 as ::core::ffi::c_int
            };
            i = limit;
            while i < size {
                if *str.offset(
                    (if islittle != 0 {
                        i
                    } else {
                        size - 1 as ::core::ffi::c_int - i
                    }) as isize,
                ) as ::core::ffi::c_uchar as ::core::ffi::c_int
                    != mask_0
                {
                    crate::lauxlib::luaL_error(
                        L,
                        b"%d-byte integer does not fit into Lua Integer\0".as_ptr()
                            as *const ::core::ffi::c_char,
                        &[crate::fmtargs::LuaFmtArg::Int(size as ::core::ffi::c_int)],
                    );
                }
                i += 1;
            }
        }
        return res as lua_Integer;
    }
}
unsafe extern "C" fn str_unpack(mut L: *mut lua_State) -> ::core::ffi::c_int {
    unsafe {
        let mut h: Header = Header {
            L: ::core::ptr::null_mut::<lua_State>(),
            islittle: 0,
            maxalign: 0,
        };
        let mut fmt: *const ::core::ffi::c_char =
            luaL_checklstring(L, 1 as ::core::ffi::c_int, ::core::ptr::null_mut::<size_t>());
        let mut ld: size_t = 0;
        let mut data: *const ::core::ffi::c_char = luaL_checklstring(L, 2 as ::core::ffi::c_int, &raw mut ld);
        let mut pos: size_t = posrelat(
            luaL_optinteger(L, 3 as ::core::ffi::c_int, 1 as lua_Integer) as ptrdiff_t,
            ld,
        )
        .wrapping_sub(1 as size_t);
        let mut n: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
        (pos <= ld
            || luaL_argerror(
                L,
                3 as ::core::ffi::c_int,
                b"initial position out of string\0".as_ptr() as *const ::core::ffi::c_char,
            ) != 0) as ::core::ffi::c_int;
        initheader(L, &raw mut h);
        while *fmt as ::core::ffi::c_int != '\0' as i32 {
            let mut size: ::core::ffi::c_int = 0;
            let mut ntoalign: ::core::ffi::c_int = 0;
            let mut opt: KOption =
                getdetails(&raw mut h, pos, &raw mut fmt, &raw mut size, &raw mut ntoalign);
            ((ntoalign as size_t).wrapping_add(size as size_t) <= ld.wrapping_sub(pos)
                || luaL_argerror(
                    L,
                    2 as ::core::ffi::c_int,
                    b"data string too short\0".as_ptr() as *const ::core::ffi::c_char,
                ) != 0) as ::core::ffi::c_int;
            pos = pos.wrapping_add(ntoalign as size_t);
            luaL_checkstack(
                L,
                2 as ::core::ffi::c_int,
                b"too many results\0".as_ptr() as *const ::core::ffi::c_char,
            );
            n += 1;
            match opt as ::core::ffi::c_uint {
                0 | 1 => {
                    let mut res: lua_Integer = unpackint(
                        L,
                        data.offset(pos as isize),
                        h.islittle,
                        size,
                        (opt as ::core::ffi::c_uint == Kint as ::core::ffi::c_int as ::core::ffi::c_uint)
                            as ::core::ffi::c_int,
                    );
                    lua_pushinteger(L, res);
                }
                2 => {
                    let mut f: ::core::ffi::c_float = 0.;
                    copywithendian(
                        &raw mut f as *mut ::core::ffi::c_char,
                        data.offset(pos as isize),
                        ::core::mem::size_of::<::core::ffi::c_float>() as ::core::ffi::c_int,
                        h.islittle,
                    );
                    lua_pushnumber(L, f as lua_Number);
                }
                3 => {
                    let mut f_0: lua_Number = 0.;
                    copywithendian(
                        &raw mut f_0 as *mut ::core::ffi::c_char,
                        data.offset(pos as isize),
                        ::core::mem::size_of::<lua_Number>() as ::core::ffi::c_int,
                        h.islittle,
                    );
                    lua_pushnumber(L, f_0);
                }
                4 => {
                    let mut f_1: ::core::ffi::c_double = 0.;
                    copywithendian(
                        &raw mut f_1 as *mut ::core::ffi::c_char,
                        data.offset(pos as isize),
                        ::core::mem::size_of::<::core::ffi::c_double>() as ::core::ffi::c_int,
                        h.islittle,
                    );
                    lua_pushnumber(L, f_1);
                }
                5 => {
                    lua_pushlstring(L, data.offset(pos as isize), size as size_t);
                }
                6 => {
                    let mut len: size_t = unpackint(
                        L,
                        data.offset(pos as isize),
                        h.islittle,
                        size,
                        0 as ::core::ffi::c_int,
                    ) as size_t;
                    (len <= ld.wrapping_sub(pos).wrapping_sub(size as size_t)
                        || luaL_argerror(
                            L,
                            2 as ::core::ffi::c_int,
                            b"data string too short\0".as_ptr() as *const ::core::ffi::c_char,
                        ) != 0) as ::core::ffi::c_int;
                    lua_pushlstring(L, data.offset(pos as isize).offset(size as isize), len);
                    pos = pos.wrapping_add(len);
                }
                7 => {
                    let mut len_0: size_t = strlen(data.offset(pos as isize));
                    (pos.wrapping_add(len_0) < ld
                        || luaL_argerror(
                            L,
                            2 as ::core::ffi::c_int,
                            b"unfinished string for format 'z'\0".as_ptr() as *const ::core::ffi::c_char,
                        ) != 0) as ::core::ffi::c_int;
                    lua_pushlstring(L, data.offset(pos as isize), len_0);
                    pos = pos.wrapping_add(len_0.wrapping_add(1 as size_t));
                }
                9 | 8 | 10 => {
                    n -= 1;
                }
                _ => {}
            }
            pos = pos.wrapping_add(size as size_t);
        }
        lua_pushinteger(L, pos.wrapping_add(1 as size_t) as lua_Integer);
        return n + 1 as ::core::ffi::c_int;
    }
}
static mut strlib: [luaL_Reg; 18] = [
    luaL_Reg {
        name: b"byte\0".as_ptr() as *const ::core::ffi::c_char,
        func: Some(str_byte as unsafe extern "C" fn(*mut lua_State) -> ::core::ffi::c_int),
    },
    luaL_Reg {
        name: b"char\0".as_ptr() as *const ::core::ffi::c_char,
        func: Some(str_char as unsafe extern "C" fn(*mut lua_State) -> ::core::ffi::c_int),
    },
    luaL_Reg {
        name: b"dump\0".as_ptr() as *const ::core::ffi::c_char,
        func: Some(str_dump as unsafe extern "C" fn(*mut lua_State) -> ::core::ffi::c_int),
    },
    luaL_Reg {
        name: b"find\0".as_ptr() as *const ::core::ffi::c_char,
        func: Some(str_find as unsafe extern "C" fn(*mut lua_State) -> ::core::ffi::c_int),
    },
    luaL_Reg {
        name: b"format\0".as_ptr() as *const ::core::ffi::c_char,
        func: Some(str_format as unsafe extern "C" fn(*mut lua_State) -> ::core::ffi::c_int),
    },
    luaL_Reg {
        name: b"gmatch\0".as_ptr() as *const ::core::ffi::c_char,
        func: Some(gmatch as unsafe extern "C" fn(*mut lua_State) -> ::core::ffi::c_int),
    },
    luaL_Reg {
        name: b"gsub\0".as_ptr() as *const ::core::ffi::c_char,
        func: Some(str_gsub as unsafe extern "C" fn(*mut lua_State) -> ::core::ffi::c_int),
    },
    luaL_Reg {
        name: b"len\0".as_ptr() as *const ::core::ffi::c_char,
        func: Some(str_len as unsafe extern "C" fn(*mut lua_State) -> ::core::ffi::c_int),
    },
    luaL_Reg {
        name: b"lower\0".as_ptr() as *const ::core::ffi::c_char,
        func: Some(str_lower as unsafe extern "C" fn(*mut lua_State) -> ::core::ffi::c_int),
    },
    luaL_Reg {
        name: b"match\0".as_ptr() as *const ::core::ffi::c_char,
        func: Some(str_match as unsafe extern "C" fn(*mut lua_State) -> ::core::ffi::c_int),
    },
    luaL_Reg {
        name: b"rep\0".as_ptr() as *const ::core::ffi::c_char,
        func: Some(str_rep as unsafe extern "C" fn(*mut lua_State) -> ::core::ffi::c_int),
    },
    luaL_Reg {
        name: b"reverse\0".as_ptr() as *const ::core::ffi::c_char,
        func: Some(str_reverse as unsafe extern "C" fn(*mut lua_State) -> ::core::ffi::c_int),
    },
    luaL_Reg {
        name: b"sub\0".as_ptr() as *const ::core::ffi::c_char,
        func: Some(str_sub as unsafe extern "C" fn(*mut lua_State) -> ::core::ffi::c_int),
    },
    luaL_Reg {
        name: b"upper\0".as_ptr() as *const ::core::ffi::c_char,
        func: Some(str_upper as unsafe extern "C" fn(*mut lua_State) -> ::core::ffi::c_int),
    },
    luaL_Reg {
        name: b"pack\0".as_ptr() as *const ::core::ffi::c_char,
        func: Some(str_pack as unsafe extern "C" fn(*mut lua_State) -> ::core::ffi::c_int),
    },
    luaL_Reg {
        name: b"packsize\0".as_ptr() as *const ::core::ffi::c_char,
        func: Some(str_packsize as unsafe extern "C" fn(*mut lua_State) -> ::core::ffi::c_int),
    },
    luaL_Reg {
        name: b"unpack\0".as_ptr() as *const ::core::ffi::c_char,
        func: Some(str_unpack as unsafe extern "C" fn(*mut lua_State) -> ::core::ffi::c_int),
    },
    luaL_Reg {
        name: ::core::ptr::null::<::core::ffi::c_char>(),
        func: None,
    },
];
unsafe extern "C" fn createmetatable(mut L: *mut lua_State) {
    unsafe {
        lua_createtable(L, 0 as ::core::ffi::c_int, 1 as ::core::ffi::c_int);
        lua_pushlstring(
            L,
            b"\0".as_ptr() as *const ::core::ffi::c_char,
            (::core::mem::size_of::<[::core::ffi::c_char; 1]>() as size_t)
                .wrapping_div(::core::mem::size_of::<::core::ffi::c_char>() as size_t)
                .wrapping_sub(1 as size_t),
        );
        lua_pushvalue(L, -(2 as ::core::ffi::c_int));
        lua_setmetatable(L, -(2 as ::core::ffi::c_int));
        lua_settop(L, -(1 as ::core::ffi::c_int) - 1 as ::core::ffi::c_int);
        lua_pushvalue(L, -(2 as ::core::ffi::c_int));
        lua_setfield(
            L,
            -(2 as ::core::ffi::c_int),
            b"__index\0".as_ptr() as *const ::core::ffi::c_char,
        );
        lua_settop(L, -(1 as ::core::ffi::c_int) - 1 as ::core::ffi::c_int);
    }
}
#[no_mangle]
pub unsafe extern "C" fn luaopen_string(mut L: *mut lua_State) -> ::core::ffi::c_int {
    unsafe {
        lua_createtable(
            L,
            0 as ::core::ffi::c_int,
            (::core::mem::size_of::<[luaL_Reg; 18]>() as usize)
                .wrapping_div(::core::mem::size_of::<luaL_Reg>() as usize)
                .wrapping_sub(1 as usize) as ::core::ffi::c_int,
        );
        luaL_setfuncs(L, &raw const strlib as *const luaL_Reg, 0 as ::core::ffi::c_int);
        createmetatable(L);
        return 1 as ::core::ffi::c_int;
    }
}
