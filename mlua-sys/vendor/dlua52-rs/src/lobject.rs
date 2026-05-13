pub use crate::ffi::c::{__builtin_va_list, __va_list_tag, va_list};
use crate::ffi::c::{floor, memcpy, strchr, strlen};
use crate::ffi::lua_core::{custom_pow, luaD_growstack, luaS_newlstr, luaV_concat};
use crate::ffi::lua_statics::luai_ctype_;
pub use crate::ldo::{
    global_State, l_mem, lu_byte, lu_int32, lu_mem, lua_Alloc, lua_CFunction, lua_Debug, lua_Hook,
    lua_Number, lua_State, lua_TValue, lua_longjmp, ptrdiff_t, size_t, stringtable, CClosure, CallInfo,
    CallInfoC, CallInfoLua, CallInfoUnion, Closure, GCObject, GCheader, Instruction, LClosure, L_Umaxalign,
    LocVar, Mbuffer, Node, Proto, StkId, TKey, TKeyNodeKey, TString, TStringHeader, TValue, Table, Udata,
    UdataHeader, UpVal, UpValOpen, UpValUnion, Upvaldesc, Value,
};
pub type l_uacNumber = ::core::ffi::c_double;
#[no_mangle]
pub static mut luaO_nilobject_: TValue = lua_TValue {
    value_: Value {
        gc: ::core::ptr::null::<GCObject>() as *mut GCObject,
    },
    tt_: 0 as ::core::ffi::c_int,
};
#[no_mangle]
pub unsafe extern "C" fn luaO_int2fb(mut x: ::core::ffi::c_uint) -> ::core::ffi::c_int {
    {
        let mut e: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
        if x < 8 as ::core::ffi::c_uint {
            return x as ::core::ffi::c_int;
        }
        while x >= 0x10 as ::core::ffi::c_uint {
            x = x.wrapping_add(1 as ::core::ffi::c_uint) >> 1 as ::core::ffi::c_int;
            e += 1;
        }
        return (e + 1 as ::core::ffi::c_int) << 3 as ::core::ffi::c_int
            | x as ::core::ffi::c_int - 8 as ::core::ffi::c_int;
    }
}
#[no_mangle]
pub unsafe extern "C" fn luaO_fb2int(mut x: ::core::ffi::c_int) -> ::core::ffi::c_int {
    {
        let mut e: ::core::ffi::c_int = x >> 3 as ::core::ffi::c_int & 0x1f as ::core::ffi::c_int;
        if e == 0 as ::core::ffi::c_int {
            return x;
        } else {
            return ((x & 7 as ::core::ffi::c_int) + 8 as ::core::ffi::c_int) << e - 1 as ::core::ffi::c_int;
        };
    }
}
#[no_mangle]
pub unsafe extern "C" fn luaO_ceillog2(mut x: ::core::ffi::c_uint) -> ::core::ffi::c_int {
    unsafe {
        static mut log_2: [lu_byte; 256] = [
            0 as ::core::ffi::c_int as lu_byte,
            1 as ::core::ffi::c_int as lu_byte,
            2 as ::core::ffi::c_int as lu_byte,
            2 as ::core::ffi::c_int as lu_byte,
            3 as ::core::ffi::c_int as lu_byte,
            3 as ::core::ffi::c_int as lu_byte,
            3 as ::core::ffi::c_int as lu_byte,
            3 as ::core::ffi::c_int as lu_byte,
            4 as ::core::ffi::c_int as lu_byte,
            4 as ::core::ffi::c_int as lu_byte,
            4 as ::core::ffi::c_int as lu_byte,
            4 as ::core::ffi::c_int as lu_byte,
            4 as ::core::ffi::c_int as lu_byte,
            4 as ::core::ffi::c_int as lu_byte,
            4 as ::core::ffi::c_int as lu_byte,
            4 as ::core::ffi::c_int as lu_byte,
            5 as ::core::ffi::c_int as lu_byte,
            5 as ::core::ffi::c_int as lu_byte,
            5 as ::core::ffi::c_int as lu_byte,
            5 as ::core::ffi::c_int as lu_byte,
            5 as ::core::ffi::c_int as lu_byte,
            5 as ::core::ffi::c_int as lu_byte,
            5 as ::core::ffi::c_int as lu_byte,
            5 as ::core::ffi::c_int as lu_byte,
            5 as ::core::ffi::c_int as lu_byte,
            5 as ::core::ffi::c_int as lu_byte,
            5 as ::core::ffi::c_int as lu_byte,
            5 as ::core::ffi::c_int as lu_byte,
            5 as ::core::ffi::c_int as lu_byte,
            5 as ::core::ffi::c_int as lu_byte,
            5 as ::core::ffi::c_int as lu_byte,
            5 as ::core::ffi::c_int as lu_byte,
            6 as ::core::ffi::c_int as lu_byte,
            6 as ::core::ffi::c_int as lu_byte,
            6 as ::core::ffi::c_int as lu_byte,
            6 as ::core::ffi::c_int as lu_byte,
            6 as ::core::ffi::c_int as lu_byte,
            6 as ::core::ffi::c_int as lu_byte,
            6 as ::core::ffi::c_int as lu_byte,
            6 as ::core::ffi::c_int as lu_byte,
            6 as ::core::ffi::c_int as lu_byte,
            6 as ::core::ffi::c_int as lu_byte,
            6 as ::core::ffi::c_int as lu_byte,
            6 as ::core::ffi::c_int as lu_byte,
            6 as ::core::ffi::c_int as lu_byte,
            6 as ::core::ffi::c_int as lu_byte,
            6 as ::core::ffi::c_int as lu_byte,
            6 as ::core::ffi::c_int as lu_byte,
            6 as ::core::ffi::c_int as lu_byte,
            6 as ::core::ffi::c_int as lu_byte,
            6 as ::core::ffi::c_int as lu_byte,
            6 as ::core::ffi::c_int as lu_byte,
            6 as ::core::ffi::c_int as lu_byte,
            6 as ::core::ffi::c_int as lu_byte,
            6 as ::core::ffi::c_int as lu_byte,
            6 as ::core::ffi::c_int as lu_byte,
            6 as ::core::ffi::c_int as lu_byte,
            6 as ::core::ffi::c_int as lu_byte,
            6 as ::core::ffi::c_int as lu_byte,
            6 as ::core::ffi::c_int as lu_byte,
            6 as ::core::ffi::c_int as lu_byte,
            6 as ::core::ffi::c_int as lu_byte,
            6 as ::core::ffi::c_int as lu_byte,
            6 as ::core::ffi::c_int as lu_byte,
            7 as ::core::ffi::c_int as lu_byte,
            7 as ::core::ffi::c_int as lu_byte,
            7 as ::core::ffi::c_int as lu_byte,
            7 as ::core::ffi::c_int as lu_byte,
            7 as ::core::ffi::c_int as lu_byte,
            7 as ::core::ffi::c_int as lu_byte,
            7 as ::core::ffi::c_int as lu_byte,
            7 as ::core::ffi::c_int as lu_byte,
            7 as ::core::ffi::c_int as lu_byte,
            7 as ::core::ffi::c_int as lu_byte,
            7 as ::core::ffi::c_int as lu_byte,
            7 as ::core::ffi::c_int as lu_byte,
            7 as ::core::ffi::c_int as lu_byte,
            7 as ::core::ffi::c_int as lu_byte,
            7 as ::core::ffi::c_int as lu_byte,
            7 as ::core::ffi::c_int as lu_byte,
            7 as ::core::ffi::c_int as lu_byte,
            7 as ::core::ffi::c_int as lu_byte,
            7 as ::core::ffi::c_int as lu_byte,
            7 as ::core::ffi::c_int as lu_byte,
            7 as ::core::ffi::c_int as lu_byte,
            7 as ::core::ffi::c_int as lu_byte,
            7 as ::core::ffi::c_int as lu_byte,
            7 as ::core::ffi::c_int as lu_byte,
            7 as ::core::ffi::c_int as lu_byte,
            7 as ::core::ffi::c_int as lu_byte,
            7 as ::core::ffi::c_int as lu_byte,
            7 as ::core::ffi::c_int as lu_byte,
            7 as ::core::ffi::c_int as lu_byte,
            7 as ::core::ffi::c_int as lu_byte,
            7 as ::core::ffi::c_int as lu_byte,
            7 as ::core::ffi::c_int as lu_byte,
            7 as ::core::ffi::c_int as lu_byte,
            7 as ::core::ffi::c_int as lu_byte,
            7 as ::core::ffi::c_int as lu_byte,
            7 as ::core::ffi::c_int as lu_byte,
            7 as ::core::ffi::c_int as lu_byte,
            7 as ::core::ffi::c_int as lu_byte,
            7 as ::core::ffi::c_int as lu_byte,
            7 as ::core::ffi::c_int as lu_byte,
            7 as ::core::ffi::c_int as lu_byte,
            7 as ::core::ffi::c_int as lu_byte,
            7 as ::core::ffi::c_int as lu_byte,
            7 as ::core::ffi::c_int as lu_byte,
            7 as ::core::ffi::c_int as lu_byte,
            7 as ::core::ffi::c_int as lu_byte,
            7 as ::core::ffi::c_int as lu_byte,
            7 as ::core::ffi::c_int as lu_byte,
            7 as ::core::ffi::c_int as lu_byte,
            7 as ::core::ffi::c_int as lu_byte,
            7 as ::core::ffi::c_int as lu_byte,
            7 as ::core::ffi::c_int as lu_byte,
            7 as ::core::ffi::c_int as lu_byte,
            7 as ::core::ffi::c_int as lu_byte,
            7 as ::core::ffi::c_int as lu_byte,
            7 as ::core::ffi::c_int as lu_byte,
            7 as ::core::ffi::c_int as lu_byte,
            7 as ::core::ffi::c_int as lu_byte,
            7 as ::core::ffi::c_int as lu_byte,
            7 as ::core::ffi::c_int as lu_byte,
            7 as ::core::ffi::c_int as lu_byte,
            7 as ::core::ffi::c_int as lu_byte,
            7 as ::core::ffi::c_int as lu_byte,
            7 as ::core::ffi::c_int as lu_byte,
            8 as ::core::ffi::c_int as lu_byte,
            8 as ::core::ffi::c_int as lu_byte,
            8 as ::core::ffi::c_int as lu_byte,
            8 as ::core::ffi::c_int as lu_byte,
            8 as ::core::ffi::c_int as lu_byte,
            8 as ::core::ffi::c_int as lu_byte,
            8 as ::core::ffi::c_int as lu_byte,
            8 as ::core::ffi::c_int as lu_byte,
            8 as ::core::ffi::c_int as lu_byte,
            8 as ::core::ffi::c_int as lu_byte,
            8 as ::core::ffi::c_int as lu_byte,
            8 as ::core::ffi::c_int as lu_byte,
            8 as ::core::ffi::c_int as lu_byte,
            8 as ::core::ffi::c_int as lu_byte,
            8 as ::core::ffi::c_int as lu_byte,
            8 as ::core::ffi::c_int as lu_byte,
            8 as ::core::ffi::c_int as lu_byte,
            8 as ::core::ffi::c_int as lu_byte,
            8 as ::core::ffi::c_int as lu_byte,
            8 as ::core::ffi::c_int as lu_byte,
            8 as ::core::ffi::c_int as lu_byte,
            8 as ::core::ffi::c_int as lu_byte,
            8 as ::core::ffi::c_int as lu_byte,
            8 as ::core::ffi::c_int as lu_byte,
            8 as ::core::ffi::c_int as lu_byte,
            8 as ::core::ffi::c_int as lu_byte,
            8 as ::core::ffi::c_int as lu_byte,
            8 as ::core::ffi::c_int as lu_byte,
            8 as ::core::ffi::c_int as lu_byte,
            8 as ::core::ffi::c_int as lu_byte,
            8 as ::core::ffi::c_int as lu_byte,
            8 as ::core::ffi::c_int as lu_byte,
            8 as ::core::ffi::c_int as lu_byte,
            8 as ::core::ffi::c_int as lu_byte,
            8 as ::core::ffi::c_int as lu_byte,
            8 as ::core::ffi::c_int as lu_byte,
            8 as ::core::ffi::c_int as lu_byte,
            8 as ::core::ffi::c_int as lu_byte,
            8 as ::core::ffi::c_int as lu_byte,
            8 as ::core::ffi::c_int as lu_byte,
            8 as ::core::ffi::c_int as lu_byte,
            8 as ::core::ffi::c_int as lu_byte,
            8 as ::core::ffi::c_int as lu_byte,
            8 as ::core::ffi::c_int as lu_byte,
            8 as ::core::ffi::c_int as lu_byte,
            8 as ::core::ffi::c_int as lu_byte,
            8 as ::core::ffi::c_int as lu_byte,
            8 as ::core::ffi::c_int as lu_byte,
            8 as ::core::ffi::c_int as lu_byte,
            8 as ::core::ffi::c_int as lu_byte,
            8 as ::core::ffi::c_int as lu_byte,
            8 as ::core::ffi::c_int as lu_byte,
            8 as ::core::ffi::c_int as lu_byte,
            8 as ::core::ffi::c_int as lu_byte,
            8 as ::core::ffi::c_int as lu_byte,
            8 as ::core::ffi::c_int as lu_byte,
            8 as ::core::ffi::c_int as lu_byte,
            8 as ::core::ffi::c_int as lu_byte,
            8 as ::core::ffi::c_int as lu_byte,
            8 as ::core::ffi::c_int as lu_byte,
            8 as ::core::ffi::c_int as lu_byte,
            8 as ::core::ffi::c_int as lu_byte,
            8 as ::core::ffi::c_int as lu_byte,
            8 as ::core::ffi::c_int as lu_byte,
            8 as ::core::ffi::c_int as lu_byte,
            8 as ::core::ffi::c_int as lu_byte,
            8 as ::core::ffi::c_int as lu_byte,
            8 as ::core::ffi::c_int as lu_byte,
            8 as ::core::ffi::c_int as lu_byte,
            8 as ::core::ffi::c_int as lu_byte,
            8 as ::core::ffi::c_int as lu_byte,
            8 as ::core::ffi::c_int as lu_byte,
            8 as ::core::ffi::c_int as lu_byte,
            8 as ::core::ffi::c_int as lu_byte,
            8 as ::core::ffi::c_int as lu_byte,
            8 as ::core::ffi::c_int as lu_byte,
            8 as ::core::ffi::c_int as lu_byte,
            8 as ::core::ffi::c_int as lu_byte,
            8 as ::core::ffi::c_int as lu_byte,
            8 as ::core::ffi::c_int as lu_byte,
            8 as ::core::ffi::c_int as lu_byte,
            8 as ::core::ffi::c_int as lu_byte,
            8 as ::core::ffi::c_int as lu_byte,
            8 as ::core::ffi::c_int as lu_byte,
            8 as ::core::ffi::c_int as lu_byte,
            8 as ::core::ffi::c_int as lu_byte,
            8 as ::core::ffi::c_int as lu_byte,
            8 as ::core::ffi::c_int as lu_byte,
            8 as ::core::ffi::c_int as lu_byte,
            8 as ::core::ffi::c_int as lu_byte,
            8 as ::core::ffi::c_int as lu_byte,
            8 as ::core::ffi::c_int as lu_byte,
            8 as ::core::ffi::c_int as lu_byte,
            8 as ::core::ffi::c_int as lu_byte,
            8 as ::core::ffi::c_int as lu_byte,
            8 as ::core::ffi::c_int as lu_byte,
            8 as ::core::ffi::c_int as lu_byte,
            8 as ::core::ffi::c_int as lu_byte,
            8 as ::core::ffi::c_int as lu_byte,
            8 as ::core::ffi::c_int as lu_byte,
            8 as ::core::ffi::c_int as lu_byte,
            8 as ::core::ffi::c_int as lu_byte,
            8 as ::core::ffi::c_int as lu_byte,
            8 as ::core::ffi::c_int as lu_byte,
            8 as ::core::ffi::c_int as lu_byte,
            8 as ::core::ffi::c_int as lu_byte,
            8 as ::core::ffi::c_int as lu_byte,
            8 as ::core::ffi::c_int as lu_byte,
            8 as ::core::ffi::c_int as lu_byte,
            8 as ::core::ffi::c_int as lu_byte,
            8 as ::core::ffi::c_int as lu_byte,
            8 as ::core::ffi::c_int as lu_byte,
            8 as ::core::ffi::c_int as lu_byte,
            8 as ::core::ffi::c_int as lu_byte,
            8 as ::core::ffi::c_int as lu_byte,
            8 as ::core::ffi::c_int as lu_byte,
            8 as ::core::ffi::c_int as lu_byte,
            8 as ::core::ffi::c_int as lu_byte,
            8 as ::core::ffi::c_int as lu_byte,
            8 as ::core::ffi::c_int as lu_byte,
            8 as ::core::ffi::c_int as lu_byte,
            8 as ::core::ffi::c_int as lu_byte,
            8 as ::core::ffi::c_int as lu_byte,
            8 as ::core::ffi::c_int as lu_byte,
            8 as ::core::ffi::c_int as lu_byte,
            8 as ::core::ffi::c_int as lu_byte,
            8 as ::core::ffi::c_int as lu_byte,
            8 as ::core::ffi::c_int as lu_byte,
        ];
        let mut l: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
        x = x.wrapping_sub(1);
        while x >= 256 as ::core::ffi::c_uint {
            l += 8 as ::core::ffi::c_int;
            x >>= 8 as ::core::ffi::c_int;
        }
        return l + log_2[x as usize] as ::core::ffi::c_int;
    }
}
#[no_mangle]
pub unsafe extern "C" fn luaO_arith(
    mut op: ::core::ffi::c_int,
    mut v1: lua_Number,
    mut v2: lua_Number,
) -> lua_Number {
    unsafe {
        match op {
            0 => return v1 + v2,
            1 => return v1 - v2,
            2 => return v1 * v2,
            3 => return v1 / v2,
            4 => {
                return v1
                    - floor(v1 as ::core::ffi::c_double / v2 as ::core::ffi::c_double) as lua_Number * v2;
            }
            5 => {
                return custom_pow(v1 as ::core::ffi::c_double, v2 as ::core::ffi::c_double) as lua_Number;
            }
            6 => return -v1,
            _ => {
                debug_assert!(0 as ::core::ffi::c_int != 0);
                return 0 as ::core::ffi::c_int as lua_Number;
            }
        };
    }
}
#[no_mangle]
pub unsafe extern "C" fn luaO_hexavalue(mut c: ::core::ffi::c_int) -> ::core::ffi::c_int {
    unsafe {
        if luai_ctype_[(c + 1 as ::core::ffi::c_int) as usize] as ::core::ffi::c_int
            & (1 as ::core::ffi::c_int) << 1 as ::core::ffi::c_int
            != 0
        {
            return c - '0' as i32;
        } else {
            return (c | 'A' as i32 ^ 'a' as i32) - 'a' as i32 + 10 as ::core::ffi::c_int;
        };
    }
}
#[no_mangle]
pub unsafe extern "C" fn luaO_str2d(
    mut s: *const ::core::ffi::c_char,
    mut len: size_t,
    mut result: *mut lua_Number,
) -> ::core::ffi::c_int {
    unsafe {
        match crate::dlua_parse::parse_lua_number(s, len) {
            Some(n) => {
                *result = n as lua_Number;
                return 1 as ::core::ffi::c_int;
            }
            None => return 0 as ::core::ffi::c_int,
        }
    }
}
unsafe extern "C" fn pushstr(mut L: *mut lua_State, mut str: *const ::core::ffi::c_char, mut l: size_t) {
    unsafe {
        let mut io: *mut TValue = (*L).top as *mut TValue;
        let mut x_: *mut TString = luaS_newlstr(L, str, l);
        (*io).value_.gc = x_ as *mut GCObject;
        (*io).tt_ = (*x_).tsv.tt as ::core::ffi::c_int | (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int;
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
        if (*L).stack_last.offset_from((*L).top) as ::core::ffi::c_long <= 0 as ::core::ffi::c_long {
            luaD_growstack(L, 0 as ::core::ffi::c_int);
        }
    }
}
pub unsafe fn luaO_pushvfstring(
    L: *mut lua_State,
    mut fmt: *const ::core::ffi::c_char,
    args: &[crate::fmtargs::LuaFmtArg],
) -> *const ::core::ffi::c_char {
    unsafe {
        let mut n: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
        let mut arg_index: usize = 0;
        loop {
            let mut e: *const ::core::ffi::c_char = strchr(fmt, '%' as i32);
            if e.is_null() {
                break;
            }
            let mut io: *mut TValue = (*L).top as *mut TValue;
            let mut x_: *mut TString =
                luaS_newlstr(L, fmt, e.offset_from(fmt) as ::core::ffi::c_long as size_t);
            (*io).value_.gc = x_ as *mut GCObject;
            (*io).tt_ =
                (*x_).tsv.tt as ::core::ffi::c_int | (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int;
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
            if (*L).stack_last.offset_from((*L).top) as ::core::ffi::c_long <= 0 as ::core::ffi::c_long {
                luaD_growstack(L, 0 as ::core::ffi::c_int);
            }
            match *e.offset(1 as ::core::ffi::c_int as isize) as ::core::ffi::c_int {
                115 => {
                    let mut s: *const ::core::ffi::c_char = match args.get(arg_index).copied() {
                        Some(crate::fmtargs::LuaFmtArg::Str(s)) => s,
                        _ => ::core::ptr::null(),
                    };
                    arg_index = arg_index.wrapping_add(1);
                    if s.is_null() {
                        s = b"(null)\0".as_ptr() as *const ::core::ffi::c_char;
                    }
                    pushstr(L, s, strlen(s));
                }
                99 => {
                    let mut buff: ::core::ffi::c_char = match args.get(arg_index).copied() {
                        Some(crate::fmtargs::LuaFmtArg::Char(c)) => c,
                        Some(crate::fmtargs::LuaFmtArg::Int(c)) => c,
                        _ => 0,
                    } as ::core::ffi::c_char;
                    arg_index = arg_index.wrapping_add(1);
                    pushstr(L, &raw mut buff, 1 as size_t);
                }
                100 => {
                    let narg = match args.get(arg_index).copied() {
                        Some(crate::fmtargs::LuaFmtArg::Int(i)) => i,
                        Some(crate::fmtargs::LuaFmtArg::Char(i)) => i,
                        _ => 0,
                    };
                    arg_index = arg_index.wrapping_add(1);
                    let mut io_0: *mut TValue = (*L).top as *mut TValue;
                    (*io_0).value_.n = narg as lua_Number;
                    (*io_0).tt_ = 3 as ::core::ffi::c_int;
                    (*L).top = (*L).top.offset(1);
                    if (*L).stack_last.offset_from((*L).top) as ::core::ffi::c_long
                        <= 0 as ::core::ffi::c_long
                    {
                        luaD_growstack(L, 0 as ::core::ffi::c_int);
                    }
                }
                102 => {
                    let narg = match args.get(arg_index).copied() {
                        Some(crate::fmtargs::LuaFmtArg::Num(n)) => n,
                        _ => 0.0,
                    };
                    arg_index = arg_index.wrapping_add(1);
                    let mut io_1: *mut TValue = (*L).top as *mut TValue;
                    (*io_1).value_.n = narg as l_uacNumber;
                    (*io_1).tt_ = 3 as ::core::ffi::c_int;
                    (*L).top = (*L).top.offset(1);
                    if (*L).stack_last.offset_from((*L).top) as ::core::ffi::c_long
                        <= 0 as ::core::ffi::c_long
                    {
                        luaD_growstack(L, 0 as ::core::ffi::c_int);
                    }
                }
                112 => {
                    let ptr = match args.get(arg_index).copied() {
                        Some(crate::fmtargs::LuaFmtArg::Ptr(p)) => p,
                        _ => ::core::ptr::null_mut(),
                    };
                    arg_index = arg_index.wrapping_add(1);
                    let mut buff_0: [::core::ffi::c_char; 40] = [0; 40];
                    let mut l: ::core::ffi::c_int = crate::dlua_printf::write_lua_pointer(
                        &raw mut buff_0 as *mut ::core::ffi::c_char,
                        ptr,
                    );
                    pushstr(L, &raw mut buff_0 as *mut ::core::ffi::c_char, l as size_t);
                }
                37 => {
                    pushstr(L, b"%\0".as_ptr() as *const ::core::ffi::c_char, 1 as size_t);
                }
                _ => {
                    crate::ldebug::luaG_runerror(
                        L,
                        b"invalid option '%%%c' to 'lua_pushfstring'\0".as_ptr()
                            as *const ::core::ffi::c_char,
                        &[crate::fmtargs::LuaFmtArg::Char(
                            *e.offset(1 as ::core::ffi::c_int as isize) as ::core::ffi::c_int
                                as ::core::ffi::c_int,
                        )],
                    );
                }
            }
            n += 2 as ::core::ffi::c_int;
            fmt = e.offset(2 as ::core::ffi::c_int as isize);
        }
        pushstr(L, fmt, strlen(fmt));
        if n > 0 as ::core::ffi::c_int {
            luaV_concat(L, n + 1 as ::core::ffi::c_int);
        }
        debug_assert!(
            (*(*L).top.offset(-(1 as ::core::ffi::c_int as isize))).tt_ & 0xf as ::core::ffi::c_int
                == 4 as ::core::ffi::c_int
        );
        return (&raw mut (*(*(*L).top.offset(-(1 as ::core::ffi::c_int as isize))).value_.gc).ts)
            .offset(1 as ::core::ffi::c_int as isize) as *const ::core::ffi::c_char;
    }
}
pub unsafe fn luaO_pushfstring(
    L: *mut lua_State,
    fmt: *const ::core::ffi::c_char,
    args: &[crate::fmtargs::LuaFmtArg],
) -> *const ::core::ffi::c_char {
    unsafe { luaO_pushvfstring(L, fmt, args) }
}
#[no_mangle]
pub unsafe extern "C" fn luaO_chunkid(
    mut out: *mut ::core::ffi::c_char,
    mut source: *const ::core::ffi::c_char,
    mut bufflen: size_t,
) {
    unsafe {
        let mut l: size_t = strlen(source);
        if *source as ::core::ffi::c_int == '=' as i32 {
            if l <= bufflen {
                memcpy(
                    out as *mut ::core::ffi::c_void,
                    source.offset(1 as ::core::ffi::c_int as isize) as *const ::core::ffi::c_void,
                    l.wrapping_mul(::core::mem::size_of::<::core::ffi::c_char>() as size_t),
                );
            } else {
                memcpy(
                    out as *mut ::core::ffi::c_void,
                    source.offset(1 as ::core::ffi::c_int as isize) as *const ::core::ffi::c_void,
                    bufflen
                        .wrapping_sub(1 as size_t)
                        .wrapping_mul(::core::mem::size_of::<::core::ffi::c_char>() as size_t),
                );
                out = out.offset(bufflen.wrapping_sub(1 as size_t) as isize);
                *out = '\0' as i32 as ::core::ffi::c_char;
            }
        } else if *source as ::core::ffi::c_int == '@' as i32 {
            if l <= bufflen {
                memcpy(
                    out as *mut ::core::ffi::c_void,
                    source.offset(1 as ::core::ffi::c_int as isize) as *const ::core::ffi::c_void,
                    l.wrapping_mul(::core::mem::size_of::<::core::ffi::c_char>() as size_t),
                );
            } else {
                memcpy(
                    out as *mut ::core::ffi::c_void,
                    b"...\0".as_ptr() as *const ::core::ffi::c_char as *const ::core::ffi::c_void,
                    (::core::mem::size_of::<[::core::ffi::c_char; 4]>() as size_t)
                        .wrapping_div(::core::mem::size_of::<::core::ffi::c_char>() as size_t)
                        .wrapping_sub(1 as size_t)
                        .wrapping_mul(::core::mem::size_of::<::core::ffi::c_char>() as size_t),
                );
                out = out.offset(
                    (::core::mem::size_of::<[::core::ffi::c_char; 4]>() as usize)
                        .wrapping_div(::core::mem::size_of::<::core::ffi::c_char>() as usize)
                        .wrapping_sub(1 as usize) as isize,
                );
                bufflen = (bufflen as ::core::ffi::c_ulong).wrapping_sub(
                    (::core::mem::size_of::<[::core::ffi::c_char; 4]>() as usize)
                        .wrapping_div(::core::mem::size_of::<::core::ffi::c_char>() as usize)
                        .wrapping_sub(1 as usize) as ::core::ffi::c_ulong,
                ) as size_t as size_t;
                memcpy(
                    out as *mut ::core::ffi::c_void,
                    source
                        .offset(1 as ::core::ffi::c_int as isize)
                        .offset(l as isize)
                        .offset(-(bufflen as isize)) as *const ::core::ffi::c_void,
                    bufflen.wrapping_mul(::core::mem::size_of::<::core::ffi::c_char>() as size_t),
                );
            }
        } else {
            let mut nl: *const ::core::ffi::c_char = strchr(source, '\n' as i32);
            memcpy(
                out as *mut ::core::ffi::c_void,
                b"[string \"\0".as_ptr() as *const ::core::ffi::c_char as *const ::core::ffi::c_void,
                (::core::mem::size_of::<[::core::ffi::c_char; 10]>() as size_t)
                    .wrapping_div(::core::mem::size_of::<::core::ffi::c_char>() as size_t)
                    .wrapping_sub(1 as size_t)
                    .wrapping_mul(::core::mem::size_of::<::core::ffi::c_char>() as size_t),
            );
            out = out.offset(
                (::core::mem::size_of::<[::core::ffi::c_char; 10]>() as usize)
                    .wrapping_div(::core::mem::size_of::<::core::ffi::c_char>() as usize)
                    .wrapping_sub(1 as usize) as isize,
            );
            bufflen = (bufflen as ::core::ffi::c_ulong).wrapping_sub(
                (::core::mem::size_of::<[::core::ffi::c_char; 15]>() as usize)
                    .wrapping_div(::core::mem::size_of::<::core::ffi::c_char>() as usize)
                    .wrapping_sub(1 as usize)
                    .wrapping_add(1 as usize) as ::core::ffi::c_ulong,
            ) as size_t as size_t;
            if l < bufflen && nl.is_null() {
                memcpy(
                    out as *mut ::core::ffi::c_void,
                    source as *const ::core::ffi::c_void,
                    l.wrapping_mul(::core::mem::size_of::<::core::ffi::c_char>() as size_t),
                );
                out = out.offset(l as isize);
            } else {
                if !nl.is_null() {
                    l = nl.offset_from(source) as ::core::ffi::c_long as size_t;
                }
                if l > bufflen {
                    l = bufflen;
                }
                memcpy(
                    out as *mut ::core::ffi::c_void,
                    source as *const ::core::ffi::c_void,
                    l.wrapping_mul(::core::mem::size_of::<::core::ffi::c_char>() as size_t),
                );
                out = out.offset(l as isize);
                memcpy(
                    out as *mut ::core::ffi::c_void,
                    b"...\0".as_ptr() as *const ::core::ffi::c_char as *const ::core::ffi::c_void,
                    (::core::mem::size_of::<[::core::ffi::c_char; 4]>() as size_t)
                        .wrapping_div(::core::mem::size_of::<::core::ffi::c_char>() as size_t)
                        .wrapping_sub(1 as size_t)
                        .wrapping_mul(::core::mem::size_of::<::core::ffi::c_char>() as size_t),
                );
                out = out.offset(
                    (::core::mem::size_of::<[::core::ffi::c_char; 4]>() as usize)
                        .wrapping_div(::core::mem::size_of::<::core::ffi::c_char>() as usize)
                        .wrapping_sub(1 as usize) as isize,
                );
            }
            memcpy(
                out as *mut ::core::ffi::c_void,
                b"\"]\0".as_ptr() as *const ::core::ffi::c_char as *const ::core::ffi::c_void,
                (::core::mem::size_of::<[::core::ffi::c_char; 3]>() as size_t)
                    .wrapping_div(::core::mem::size_of::<::core::ffi::c_char>() as size_t)
                    .wrapping_sub(1 as size_t)
                    .wrapping_add(1 as size_t)
                    .wrapping_mul(::core::mem::size_of::<::core::ffi::c_char>() as size_t),
            );
        };
    }
}
#[no_mangle]
pub unsafe extern "C" fn lua_unlinkgcobject(mut list: *mut *mut GCObject, mut item: *mut GCObject) {
    unsafe {
        debug_assert!(!list.is_null());
        debug_assert!(!(*item).gch.previous.is_null() || !(*item).gch.next.is_null() || *list == item);
        if *list == item {
            debug_assert!((*item).gch.previous.is_null());
            *list = (*item).gch.next;
        }
        if !(*item).gch.next.is_null() {
            (*(*item).gch.next).gch.previous = (*item).gch.previous;
        }
        if !(*item).gch.previous.is_null() {
            (*(*item).gch.previous).gch.next = (*item).gch.next;
        }
        (*item).gch.previous = ::core::ptr::null_mut::<GCObject>();
        (*item).gch.next = ::core::ptr::null_mut::<GCObject>();
    }
}
#[no_mangle]
pub unsafe extern "C" fn lua_linkgcobject(mut list: *mut *mut GCObject, mut item: *mut GCObject) {
    unsafe {
        debug_assert!((*item).gch.previous.is_null());
        debug_assert!((*item).gch.next.is_null());
        debug_assert!(!list.is_null());
        if (*list).is_null() {
            *list = item;
            return;
        }
        (**list).gch.previous = item;
        (*item).gch.next = *list;
        *list = item;
    }
}
