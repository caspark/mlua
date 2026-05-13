use crate::ffi::c::strchr;
use crate::ffi::lua_core::{
    luaC_step, luaD_throw, luaH_set, luaM_realloc_, luaM_toobig, luaO_chunkid, luaO_hexavalue, luaO_str2d,
    luaS_new, luaS_newlstr, luaZ_fill,
};
use crate::ffi::lua_statics::luai_ctype_;
pub use crate::ldo::{
    global_State, l_mem, lu_byte, lu_int32, lu_mem, lua_Alloc, lua_CFunction, lua_Debug, lua_Hook,
    lua_Number, lua_Reader, lua_State, lua_TValue, lua_longjmp, ptrdiff_t, size_t, stringtable, CClosure,
    CallInfo, CallInfoC, CallInfoLua, CallInfoUnion, Closure, Dyndata, DyndataActvar, GCObject, GCheader,
    Instruction, LClosure, L_Umaxalign, Labeldesc, Labellist, LocVar, Mbuffer, Node, Proto, StkId, TKey,
    TKeyNodeKey, TString, TStringHeader, TValue, Table, Udata, UdataHeader, UpVal, UpValOpen, UpValUnion,
    Upvaldesc, Value, Vardesc, Zio, ZIO,
};
pub use crate::lparser::{BlockCnt, FuncState, LexState, SemInfo, Token};
#[derive(Copy, Clone)]
#[repr(C)]
pub struct lconv {
    pub decimal_point: *mut ::core::ffi::c_char,
    pub thousands_sep: *mut ::core::ffi::c_char,
    pub grouping: *mut ::core::ffi::c_char,
    pub int_curr_symbol: *mut ::core::ffi::c_char,
    pub currency_symbol: *mut ::core::ffi::c_char,
    pub mon_decimal_point: *mut ::core::ffi::c_char,
    pub mon_thousands_sep: *mut ::core::ffi::c_char,
    pub mon_grouping: *mut ::core::ffi::c_char,
    pub positive_sign: *mut ::core::ffi::c_char,
    pub negative_sign: *mut ::core::ffi::c_char,
    pub int_frac_digits: ::core::ffi::c_char,
    pub frac_digits: ::core::ffi::c_char,
    pub p_cs_precedes: ::core::ffi::c_char,
    pub p_sep_by_space: ::core::ffi::c_char,
    pub n_cs_precedes: ::core::ffi::c_char,
    pub n_sep_by_space: ::core::ffi::c_char,
    pub p_sign_posn: ::core::ffi::c_char,
    pub n_sign_posn: ::core::ffi::c_char,
    pub int_p_cs_precedes: ::core::ffi::c_char,
    pub int_p_sep_by_space: ::core::ffi::c_char,
    pub int_n_cs_precedes: ::core::ffi::c_char,
    pub int_n_sep_by_space: ::core::ffi::c_char,
    pub int_p_sign_posn: ::core::ffi::c_char,
    pub int_n_sign_posn: ::core::ffi::c_char,
}
pub type RESERVED = ::core::ffi::c_uint;
pub const TK_STRING: RESERVED = 289;
pub const TK_NAME: RESERVED = 288;
pub const TK_NUMBER: RESERVED = 287;
pub const TK_EOS: RESERVED = 286;
pub const TK_DBCOLON: RESERVED = 285;
pub const TK_NE: RESERVED = 284;
pub const TK_LE: RESERVED = 283;
pub const TK_GE: RESERVED = 282;
pub const TK_EQ: RESERVED = 281;
pub const TK_DOTS: RESERVED = 280;
pub const TK_CONCAT: RESERVED = 279;
pub const TK_WHILE: RESERVED = 278;
pub const TK_UNTIL: RESERVED = 277;
pub const TK_TRUE: RESERVED = 276;
pub const TK_THEN: RESERVED = 275;
pub const TK_RETURN: RESERVED = 274;
pub const TK_REPEAT: RESERVED = 273;
pub const TK_OR: RESERVED = 272;
pub const TK_NOT: RESERVED = 271;
pub const TK_NIL: RESERVED = 270;
pub const TK_LOCAL: RESERVED = 269;
pub const TK_IN: RESERVED = 268;
pub const TK_IF: RESERVED = 267;
pub const TK_GOTO: RESERVED = 266;
pub const TK_FUNCTION: RESERVED = 265;
pub const TK_FOR: RESERVED = 264;
pub const TK_FALSE: RESERVED = 263;
pub const TK_END: RESERVED = 262;
pub const TK_ELSEIF: RESERVED = 261;
pub const TK_ELSE: RESERVED = 260;
pub const TK_DO: RESERVED = 259;
pub const TK_BREAK: RESERVED = 258;
pub const TK_AND: RESERVED = 257;
static mut luaX_tokens: [*const ::core::ffi::c_char; 33] = [
    b"and\0".as_ptr() as *const ::core::ffi::c_char,
    b"break\0".as_ptr() as *const ::core::ffi::c_char,
    b"do\0".as_ptr() as *const ::core::ffi::c_char,
    b"else\0".as_ptr() as *const ::core::ffi::c_char,
    b"elseif\0".as_ptr() as *const ::core::ffi::c_char,
    b"end\0".as_ptr() as *const ::core::ffi::c_char,
    b"false\0".as_ptr() as *const ::core::ffi::c_char,
    b"for\0".as_ptr() as *const ::core::ffi::c_char,
    b"function\0".as_ptr() as *const ::core::ffi::c_char,
    b"goto\0".as_ptr() as *const ::core::ffi::c_char,
    b"if\0".as_ptr() as *const ::core::ffi::c_char,
    b"in\0".as_ptr() as *const ::core::ffi::c_char,
    b"local\0".as_ptr() as *const ::core::ffi::c_char,
    b"nil\0".as_ptr() as *const ::core::ffi::c_char,
    b"not\0".as_ptr() as *const ::core::ffi::c_char,
    b"or\0".as_ptr() as *const ::core::ffi::c_char,
    b"repeat\0".as_ptr() as *const ::core::ffi::c_char,
    b"return\0".as_ptr() as *const ::core::ffi::c_char,
    b"then\0".as_ptr() as *const ::core::ffi::c_char,
    b"true\0".as_ptr() as *const ::core::ffi::c_char,
    b"until\0".as_ptr() as *const ::core::ffi::c_char,
    b"while\0".as_ptr() as *const ::core::ffi::c_char,
    b"..\0".as_ptr() as *const ::core::ffi::c_char,
    b"...\0".as_ptr() as *const ::core::ffi::c_char,
    b"==\0".as_ptr() as *const ::core::ffi::c_char,
    b">=\0".as_ptr() as *const ::core::ffi::c_char,
    b"<=\0".as_ptr() as *const ::core::ffi::c_char,
    b"~=\0".as_ptr() as *const ::core::ffi::c_char,
    b"::\0".as_ptr() as *const ::core::ffi::c_char,
    b"<eof>\0".as_ptr() as *const ::core::ffi::c_char,
    b"<number>\0".as_ptr() as *const ::core::ffi::c_char,
    b"<name>\0".as_ptr() as *const ::core::ffi::c_char,
    b"<string>\0".as_ptr() as *const ::core::ffi::c_char,
];
unsafe extern "C" fn save(mut ls: *mut LexState, mut c: ::core::ffi::c_int) {
    unsafe {
        let mut b: *mut Mbuffer = (*ls).buff;
        if (*b).n.wrapping_add(1 as size_t) > (*b).buffsize {
            let mut newsize: size_t = 0;
            if (*b).buffsize
                >= (!(0 as ::core::ffi::c_int as size_t))
                    .wrapping_sub(2 as size_t)
                    .wrapping_div(2 as size_t)
            {
                lexerror(
                    ls,
                    b"lexical element too long\0".as_ptr() as *const ::core::ffi::c_char,
                    0 as ::core::ffi::c_int,
                );
            }
            newsize = (*b).buffsize.wrapping_mul(2 as size_t);
            (*b).buffer = (if newsize.wrapping_add(1 as size_t) as usize
                > (!(0 as ::core::ffi::c_int as size_t) as usize)
                    .wrapping_sub(2 as usize)
                    .wrapping_div(::core::mem::size_of::<::core::ffi::c_char>() as usize)
            {
                luaM_toobig((*ls).L as *mut lua_State)
            } else {
                luaM_realloc_(
                    (*ls).L as *mut lua_State,
                    (*b).buffer as *mut ::core::ffi::c_void,
                    (*b).buffsize
                        .wrapping_mul(::core::mem::size_of::<::core::ffi::c_char>() as size_t),
                    newsize.wrapping_mul(::core::mem::size_of::<::core::ffi::c_char>() as size_t),
                )
            }) as *mut ::core::ffi::c_char;
            (*b).buffsize = newsize;
        }
        let c2rust_fresh35 = (*b).n;
        (*b).n = (*b).n.wrapping_add(1);
        *(*b).buffer.offset(c2rust_fresh35 as isize) = c as ::core::ffi::c_char;
    }
}
#[no_mangle]
pub unsafe extern "C" fn luaX_init(mut L: *mut lua_State) {
    unsafe {
        let mut i: ::core::ffi::c_int = 0;
        i = 0 as ::core::ffi::c_int;
        while i < TK_WHILE as ::core::ffi::c_int - 257 as ::core::ffi::c_int + 1 as ::core::ffi::c_int {
            let mut ts: *mut TString = luaS_new(L, luaX_tokens[i as usize]);
            (*ts).tsv.marked = ((*ts).tsv.marked as ::core::ffi::c_int
                | (1 as ::core::ffi::c_int) << 5 as ::core::ffi::c_int)
                as lu_byte;
            (*ts).tsv.extra = (i + 1 as ::core::ffi::c_int) as lu_byte;
            i += 1;
        }
    }
}
#[no_mangle]
pub unsafe extern "C" fn luaX_token2str(
    mut ls: *mut LexState,
    mut token: ::core::ffi::c_int,
) -> *const ::core::ffi::c_char {
    unsafe {
        if token < 257 as ::core::ffi::c_int {
            debug_assert!(token == token as ::core::ffi::c_uchar as ::core::ffi::c_int);
            return if luai_ctype_[(token + 1 as ::core::ffi::c_int) as usize] as ::core::ffi::c_int
                & (1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int
                != 0
            {
                crate::lobject::luaO_pushfstring(
                    (*ls).L as *mut lua_State,
                    b"'%c'\0".as_ptr() as *const ::core::ffi::c_char,
                    &[crate::fmtargs::LuaFmtArg::Char(token as ::core::ffi::c_int)],
                )
            } else {
                crate::lobject::luaO_pushfstring(
                    (*ls).L as *mut lua_State,
                    b"char(%d)\0".as_ptr() as *const ::core::ffi::c_char,
                    &[crate::fmtargs::LuaFmtArg::Int(token as ::core::ffi::c_int)],
                )
            };
        } else {
            let mut s: *const ::core::ffi::c_char = luaX_tokens[(token - 257 as ::core::ffi::c_int) as usize];
            if token < TK_EOS as ::core::ffi::c_int {
                return crate::lobject::luaO_pushfstring(
                    (*ls).L as *mut lua_State,
                    b"'%s'\0".as_ptr() as *const ::core::ffi::c_char,
                    &[crate::fmtargs::LuaFmtArg::Str(s as *const ::core::ffi::c_char)],
                );
            } else {
                return s;
            }
        };
    }
}
unsafe extern "C" fn txtToken(
    mut ls: *mut LexState,
    mut token: ::core::ffi::c_int,
) -> *const ::core::ffi::c_char {
    unsafe {
        match token {
            288 | 289 | 287 => {
                save(ls, '\0' as i32);
                return crate::lobject::luaO_pushfstring(
                    (*ls).L as *mut lua_State,
                    b"'%s'\0".as_ptr() as *const ::core::ffi::c_char,
                    &[crate::fmtargs::LuaFmtArg::Str(
                        (*(*ls).buff).buffer as *const ::core::ffi::c_char,
                    )],
                );
            }
            _ => return luaX_token2str(ls, token),
        };
    }
}
unsafe extern "C" fn lexerror(
    mut ls: *mut LexState,
    mut msg: *const ::core::ffi::c_char,
    mut token: ::core::ffi::c_int,
) -> ! {
    unsafe {
        let mut buff: [::core::ffi::c_char; 60] = [0; 60];
        luaO_chunkid(
            &raw mut buff as *mut ::core::ffi::c_char,
            (*ls).source.offset(1 as ::core::ffi::c_int as isize) as *const ::core::ffi::c_char,
            60 as size_t,
        );
        msg = crate::lobject::luaO_pushfstring(
            (*ls).L as *mut lua_State,
            b"%s:%d: %s\0".as_ptr() as *const ::core::ffi::c_char,
            &[
                crate::fmtargs::LuaFmtArg::Str(
                    &raw mut buff as *mut ::core::ffi::c_char as *const ::core::ffi::c_char,
                ),
                crate::fmtargs::LuaFmtArg::Int((*ls).linenumber as ::core::ffi::c_int),
                crate::fmtargs::LuaFmtArg::Str(msg as *const ::core::ffi::c_char),
            ],
        );
        if token != 0 {
            crate::lobject::luaO_pushfstring(
                (*ls).L as *mut lua_State,
                b"%s near %s\0".as_ptr() as *const ::core::ffi::c_char,
                &[
                    crate::fmtargs::LuaFmtArg::Str(msg as *const ::core::ffi::c_char),
                    crate::fmtargs::LuaFmtArg::Str(txtToken(ls, token) as *const ::core::ffi::c_char),
                ],
            );
        }
        luaD_throw((*ls).L as *mut lua_State, 3 as ::core::ffi::c_int);
    }
}
#[no_mangle]
pub unsafe extern "C" fn luaX_syntaxerror(mut ls: *mut LexState, mut msg: *const ::core::ffi::c_char) -> ! {
    unsafe {
        lexerror(ls, msg, (*ls).t.token);
    }
}
#[no_mangle]
pub unsafe extern "C" fn luaX_newstring(
    mut ls: *mut LexState,
    mut str: *const ::core::ffi::c_char,
    mut l: size_t,
) -> *mut TString {
    unsafe {
        let mut L: *mut lua_State = (*ls).L as *mut lua_State;
        let mut o: *mut TValue = ::core::ptr::null_mut::<TValue>();
        let mut ts: *mut TString = luaS_newlstr(L, str, l);
        let c2rust_fresh0 = (*L).top;
        (*L).top = (*L).top.offset(1);
        let mut io: *mut TValue = c2rust_fresh0;
        let mut x_: *mut TString = ts;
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
        o = luaH_set(
            L,
            (*(*ls).fs).h,
            (*L).top.offset(-(1 as ::core::ffi::c_int as isize)) as *const TValue,
        );
        if (*o).tt_ == 0 as ::core::ffi::c_int {
            let mut io_0: *mut TValue = o;
            (*io_0).value_.b = 1 as ::core::ffi::c_int;
            (*io_0).tt_ = 1 as ::core::ffi::c_int;
            if (*(*L).l_G).GCdebt > 0 as l_mem {
                luaC_step(L);
            }
        }
        (*L).top = (*L).top.offset(-1);
        return ts;
    }
}
unsafe extern "C" fn inclinenumber(mut ls: *mut LexState) {
    unsafe {
        let mut old: ::core::ffi::c_int = (*ls).current;
        debug_assert!((*ls).current == '\n' as i32 || (*ls).current == '\r' as i32);
        let c2rust_fresh59 = (*(*ls).z).n;
        (*(*ls).z).n = (*(*ls).z).n.wrapping_sub(1);
        (*ls).current = if c2rust_fresh59 > 0 as size_t {
            let c2rust_fresh60 = (*(*ls).z).p;
            (*(*ls).z).p = (*(*ls).z).p.offset(1);
            *c2rust_fresh60 as ::core::ffi::c_uchar as ::core::ffi::c_int
        } else {
            luaZ_fill((*ls).z)
        };
        if ((*ls).current == '\n' as i32 || (*ls).current == '\r' as i32) && (*ls).current != old {
            let c2rust_fresh61 = (*(*ls).z).n;
            (*(*ls).z).n = (*(*ls).z).n.wrapping_sub(1);
            (*ls).current = if c2rust_fresh61 > 0 as size_t {
                let c2rust_fresh62 = (*(*ls).z).p;
                (*(*ls).z).p = (*(*ls).z).p.offset(1);
                *c2rust_fresh62 as ::core::ffi::c_uchar as ::core::ffi::c_int
            } else {
                luaZ_fill((*ls).z)
            };
        }
        (*ls).linenumber += 1;
        if (*ls).linenumber >= 2147483647 as ::core::ffi::c_int - 2 as ::core::ffi::c_int {
            luaX_syntaxerror(
                ls,
                b"chunk has too many lines\0".as_ptr() as *const ::core::ffi::c_char,
            );
        }
    }
}
#[no_mangle]
pub unsafe extern "C" fn luaX_setinput(
    mut L: *mut lua_State,
    mut ls: *mut LexState,
    mut z: *mut ZIO,
    mut source: *mut TString,
    mut firstchar: ::core::ffi::c_int,
) {
    unsafe {
        (*ls).decpoint = '.' as i32 as ::core::ffi::c_char;
        (*ls).L = L as *mut lua_State;
        (*ls).current = firstchar;
        (*ls).lookahead.token = TK_EOS as ::core::ffi::c_int;
        (*ls).z = z;
        (*ls).fs = ::core::ptr::null_mut::<FuncState>();
        (*ls).linenumber = 1 as ::core::ffi::c_int;
        (*ls).lastline = 1 as ::core::ffi::c_int;
        (*ls).source = source;
        (*ls).envn = luaS_new(L, b"_ENV\0".as_ptr() as *const ::core::ffi::c_char);
        (*(*ls).envn).tsv.marked = ((*(*ls).envn).tsv.marked as ::core::ffi::c_int
            | (1 as ::core::ffi::c_int) << 5 as ::core::ffi::c_int)
            as lu_byte;
        (*(*ls).buff).buffer = (if (32 as ::core::ffi::c_int + 1 as ::core::ffi::c_int) as usize
            > (!(0 as ::core::ffi::c_int as size_t) as usize)
                .wrapping_sub(2 as usize)
                .wrapping_div(::core::mem::size_of::<::core::ffi::c_char>() as usize)
        {
            luaM_toobig((*ls).L as *mut lua_State)
        } else {
            luaM_realloc_(
                (*ls).L as *mut lua_State,
                (*(*ls).buff).buffer as *mut ::core::ffi::c_void,
                (*(*ls).buff)
                    .buffsize
                    .wrapping_mul(::core::mem::size_of::<::core::ffi::c_char>() as size_t),
                (32 as size_t).wrapping_mul(::core::mem::size_of::<::core::ffi::c_char>() as size_t),
            )
        }) as *mut ::core::ffi::c_char;
        (*(*ls).buff).buffsize = 32 as size_t;
    }
}
unsafe extern "C" fn check_next(
    mut ls: *mut LexState,
    mut set: *const ::core::ffi::c_char,
) -> ::core::ffi::c_int {
    unsafe {
        if (*ls).current == '\0' as i32 || strchr(set, (*ls).current).is_null() {
            return 0 as ::core::ffi::c_int;
        }
        save(ls, (*ls).current);
        let c2rust_fresh41 = (*(*ls).z).n;
        (*(*ls).z).n = (*(*ls).z).n.wrapping_sub(1);
        (*ls).current = if c2rust_fresh41 > 0 as size_t {
            let c2rust_fresh42 = (*(*ls).z).p;
            (*(*ls).z).p = (*(*ls).z).p.offset(1);
            *c2rust_fresh42 as ::core::ffi::c_uchar as ::core::ffi::c_int
        } else {
            luaZ_fill((*ls).z)
        };
        return 1 as ::core::ffi::c_int;
    }
}
unsafe extern "C" fn buffreplace(
    mut ls: *mut LexState,
    mut from: ::core::ffi::c_char,
    mut to: ::core::ffi::c_char,
) {
    unsafe {
        let mut n: size_t = (*(*ls).buff).n;
        let mut p: *mut ::core::ffi::c_char = (*(*ls).buff).buffer;
        loop {
            let c2rust_fresh40 = n;
            n = n.wrapping_sub(1);
            if !(c2rust_fresh40 != 0) {
                break;
            }
            if *p.offset(n as isize) as ::core::ffi::c_int == from as ::core::ffi::c_int {
                *p.offset(n as isize) = to;
            }
        }
    }
}
unsafe extern "C" fn trydecpoint(mut ls: *mut LexState, mut seminfo: *mut SemInfo) {
    unsafe {
        let mut old: ::core::ffi::c_char = (*ls).decpoint;
        (*ls).decpoint = b'.' as ::core::ffi::c_char;
        buffreplace(ls, old, (*ls).decpoint);
        if luaO_str2d(
            (*(*ls).buff).buffer,
            (*(*ls).buff).n.wrapping_sub(1 as size_t),
            &raw mut (*seminfo).r,
        ) == 0
        {
            buffreplace(ls, (*ls).decpoint, '.' as i32 as ::core::ffi::c_char);
            lexerror(
                ls,
                b"malformed number\0".as_ptr() as *const ::core::ffi::c_char,
                TK_NUMBER as ::core::ffi::c_int,
            );
        }
    }
}
unsafe extern "C" fn read_numeral(mut ls: *mut LexState, mut seminfo: *mut SemInfo) {
    unsafe {
        let mut expo: *const ::core::ffi::c_char = b"Ee\0".as_ptr() as *const ::core::ffi::c_char;
        let mut first: ::core::ffi::c_int = (*ls).current;
        debug_assert!(
            luai_ctype_[((*ls).current + 1 as ::core::ffi::c_int) as usize] as ::core::ffi::c_int
                & (1 as ::core::ffi::c_int) << 1 as ::core::ffi::c_int
                != 0
        );
        save(ls, (*ls).current);
        let c2rust_fresh36 = (*(*ls).z).n;
        (*(*ls).z).n = (*(*ls).z).n.wrapping_sub(1);
        (*ls).current = if c2rust_fresh36 > 0 as size_t {
            let c2rust_fresh37 = (*(*ls).z).p;
            (*(*ls).z).p = (*(*ls).z).p.offset(1);
            *c2rust_fresh37 as ::core::ffi::c_uchar as ::core::ffi::c_int
        } else {
            luaZ_fill((*ls).z)
        };
        if first == '0' as i32 && check_next(ls, b"Xx\0".as_ptr() as *const ::core::ffi::c_char) != 0 {
            expo = b"Pp\0".as_ptr() as *const ::core::ffi::c_char;
        }
        loop {
            if check_next(ls, expo) != 0 {
                check_next(ls, b"+-\0".as_ptr() as *const ::core::ffi::c_char);
            }
            if !(luai_ctype_[((*ls).current + 1 as ::core::ffi::c_int) as usize] as ::core::ffi::c_int
                & (1 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int
                != 0
                || (*ls).current == '.' as i32)
            {
                break;
            }
            save(ls, (*ls).current);
            let c2rust_fresh38 = (*(*ls).z).n;
            (*(*ls).z).n = (*(*ls).z).n.wrapping_sub(1);
            (*ls).current = if c2rust_fresh38 > 0 as size_t {
                let c2rust_fresh39 = (*(*ls).z).p;
                (*(*ls).z).p = (*(*ls).z).p.offset(1);
                *c2rust_fresh39 as ::core::ffi::c_uchar as ::core::ffi::c_int
            } else {
                luaZ_fill((*ls).z)
            };
        }
        save(ls, '\0' as i32);
        buffreplace(ls, '.' as i32 as ::core::ffi::c_char, (*ls).decpoint);
        if luaO_str2d(
            (*(*ls).buff).buffer,
            (*(*ls).buff).n.wrapping_sub(1 as size_t),
            &raw mut (*seminfo).r,
        ) == 0
        {
            trydecpoint(ls, seminfo);
        }
    }
}
unsafe extern "C" fn skip_sep(mut ls: *mut LexState) -> ::core::ffi::c_int {
    unsafe {
        let mut count: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
        let mut s: ::core::ffi::c_int = (*ls).current;
        debug_assert!(s == '[' as i32 || s == ']' as i32);
        save(ls, (*ls).current);
        let c2rust_fresh65 = (*(*ls).z).n;
        (*(*ls).z).n = (*(*ls).z).n.wrapping_sub(1);
        (*ls).current = if c2rust_fresh65 > 0 as size_t {
            let c2rust_fresh66 = (*(*ls).z).p;
            (*(*ls).z).p = (*(*ls).z).p.offset(1);
            *c2rust_fresh66 as ::core::ffi::c_uchar as ::core::ffi::c_int
        } else {
            luaZ_fill((*ls).z)
        };
        while (*ls).current == '=' as i32 {
            save(ls, (*ls).current);
            let c2rust_fresh67 = (*(*ls).z).n;
            (*(*ls).z).n = (*(*ls).z).n.wrapping_sub(1);
            (*ls).current = if c2rust_fresh67 > 0 as size_t {
                let c2rust_fresh68 = (*(*ls).z).p;
                (*(*ls).z).p = (*(*ls).z).p.offset(1);
                *c2rust_fresh68 as ::core::ffi::c_uchar as ::core::ffi::c_int
            } else {
                luaZ_fill((*ls).z)
            };
            count += 1;
        }
        return if (*ls).current == s {
            count
        } else {
            -count - 1 as ::core::ffi::c_int
        };
    }
}
unsafe extern "C" fn read_long_string(
    mut ls: *mut LexState,
    mut seminfo: *mut SemInfo,
    mut sep: ::core::ffi::c_int,
) {
    unsafe {
        save(ls, (*ls).current);
        let c2rust_fresh69 = (*(*ls).z).n;
        (*(*ls).z).n = (*(*ls).z).n.wrapping_sub(1);
        (*ls).current = if c2rust_fresh69 > 0 as size_t {
            let c2rust_fresh70 = (*(*ls).z).p;
            (*(*ls).z).p = (*(*ls).z).p.offset(1);
            *c2rust_fresh70 as ::core::ffi::c_uchar as ::core::ffi::c_int
        } else {
            luaZ_fill((*ls).z)
        };
        if (*ls).current == '\n' as i32 || (*ls).current == '\r' as i32 {
            inclinenumber(ls);
        }
        loop {
            match (*ls).current {
                -1 => {
                    lexerror(
                        ls,
                        if !seminfo.is_null() {
                            b"unfinished long string\0".as_ptr() as *const ::core::ffi::c_char
                        } else {
                            b"unfinished long comment\0".as_ptr() as *const ::core::ffi::c_char
                        },
                        TK_EOS as ::core::ffi::c_int,
                    );
                }
                93 => {
                    if !(skip_sep(ls) == sep) {
                        continue;
                    }
                    save(ls, (*ls).current);
                    let c2rust_fresh71 = (*(*ls).z).n;
                    (*(*ls).z).n = (*(*ls).z).n.wrapping_sub(1);
                    (*ls).current = if c2rust_fresh71 > 0 as size_t {
                        let c2rust_fresh72 = (*(*ls).z).p;
                        (*(*ls).z).p = (*(*ls).z).p.offset(1);
                        *c2rust_fresh72 as ::core::ffi::c_uchar as ::core::ffi::c_int
                    } else {
                        luaZ_fill((*ls).z)
                    };
                    break;
                }
                10 | 13 => {
                    save(ls, '\n' as i32);
                    inclinenumber(ls);
                    if seminfo.is_null() {
                        (*(*ls).buff).n = 0 as size_t;
                    }
                }
                _ => {
                    if !seminfo.is_null() {
                        save(ls, (*ls).current);
                        let c2rust_fresh73 = (*(*ls).z).n;
                        (*(*ls).z).n = (*(*ls).z).n.wrapping_sub(1);
                        (*ls).current = if c2rust_fresh73 > 0 as size_t {
                            let c2rust_fresh74 = (*(*ls).z).p;
                            (*(*ls).z).p = (*(*ls).z).p.offset(1);
                            *c2rust_fresh74 as ::core::ffi::c_uchar as ::core::ffi::c_int
                        } else {
                            luaZ_fill((*ls).z)
                        };
                    } else {
                        let c2rust_fresh75 = (*(*ls).z).n;
                        (*(*ls).z).n = (*(*ls).z).n.wrapping_sub(1);
                        (*ls).current = if c2rust_fresh75 > 0 as size_t {
                            let c2rust_fresh76 = (*(*ls).z).p;
                            (*(*ls).z).p = (*(*ls).z).p.offset(1);
                            *c2rust_fresh76 as ::core::ffi::c_uchar as ::core::ffi::c_int
                        } else {
                            luaZ_fill((*ls).z)
                        };
                    }
                }
            }
        }
        if !seminfo.is_null() {
            (*seminfo).ts = luaX_newstring(
                ls,
                (*(*ls).buff)
                    .buffer
                    .offset((2 as ::core::ffi::c_int + sep) as isize),
                (*(*ls).buff)
                    .n
                    .wrapping_sub((2 as ::core::ffi::c_int * (2 as ::core::ffi::c_int + sep)) as size_t),
            );
        }
    }
}
unsafe extern "C" fn escerror(
    mut ls: *mut LexState,
    mut c: *mut ::core::ffi::c_int,
    mut n: ::core::ffi::c_int,
    mut msg: *const ::core::ffi::c_char,
) {
    unsafe {
        let mut i: ::core::ffi::c_int = 0;
        (*(*ls).buff).n = 0 as size_t;
        save(ls, '\\' as i32);
        i = 0 as ::core::ffi::c_int;
        while i < n && *c.offset(i as isize) != -(1 as ::core::ffi::c_int) {
            save(ls, *c.offset(i as isize));
            i += 1;
        }
        lexerror(ls, msg, TK_STRING as ::core::ffi::c_int);
    }
}
unsafe extern "C" fn readhexaesc(mut ls: *mut LexState) -> ::core::ffi::c_int {
    unsafe {
        let mut c: [::core::ffi::c_int; 3] = [0; 3];
        let mut i: ::core::ffi::c_int = 0;
        let mut r: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
        c[0 as ::core::ffi::c_int as usize] = 'x' as i32;
        i = 1 as ::core::ffi::c_int;
        while i < 3 as ::core::ffi::c_int {
            let c2rust_fresh63 = (*(*ls).z).n;
            (*(*ls).z).n = (*(*ls).z).n.wrapping_sub(1);
            (*ls).current = if c2rust_fresh63 > 0 as size_t {
                let c2rust_fresh64 = (*(*ls).z).p;
                (*(*ls).z).p = (*(*ls).z).p.offset(1);
                *c2rust_fresh64 as ::core::ffi::c_uchar as ::core::ffi::c_int
            } else {
                luaZ_fill((*ls).z)
            };
            c[i as usize] = (*ls).current;
            if luai_ctype_[(c[i as usize] + 1 as ::core::ffi::c_int) as usize] as ::core::ffi::c_int
                & (1 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int
                == 0
            {
                escerror(
                    ls,
                    &raw mut c as *mut ::core::ffi::c_int,
                    i + 1 as ::core::ffi::c_int,
                    b"hexadecimal digit expected\0".as_ptr() as *const ::core::ffi::c_char,
                );
            }
            r = (r << 4 as ::core::ffi::c_int) + luaO_hexavalue(c[i as usize]);
            i += 1;
        }
        return r;
    }
}
unsafe extern "C" fn readdecesc(mut ls: *mut LexState) -> ::core::ffi::c_int {
    unsafe {
        let mut c: [::core::ffi::c_int; 3] = [0; 3];
        let mut i: ::core::ffi::c_int = 0;
        let mut r: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
        i = 0 as ::core::ffi::c_int;
        while i < 3 as ::core::ffi::c_int
            && luai_ctype_[((*ls).current + 1 as ::core::ffi::c_int) as usize] as ::core::ffi::c_int
                & (1 as ::core::ffi::c_int) << 1 as ::core::ffi::c_int
                != 0
        {
            c[i as usize] = (*ls).current;
            r = 10 as ::core::ffi::c_int * r + c[i as usize] - '0' as i32;
            let c2rust_fresh57 = (*(*ls).z).n;
            (*(*ls).z).n = (*(*ls).z).n.wrapping_sub(1);
            (*ls).current = if c2rust_fresh57 > 0 as size_t {
                let c2rust_fresh58 = (*(*ls).z).p;
                (*(*ls).z).p = (*(*ls).z).p.offset(1);
                *c2rust_fresh58 as ::core::ffi::c_uchar as ::core::ffi::c_int
            } else {
                luaZ_fill((*ls).z)
            };
            i += 1;
        }
        if r > 127 as ::core::ffi::c_int * 2 as ::core::ffi::c_int + 1 as ::core::ffi::c_int {
            escerror(
                ls,
                &raw mut c as *mut ::core::ffi::c_int,
                i,
                b"decimal escape too large\0".as_ptr() as *const ::core::ffi::c_char,
            );
        }
        return r;
    }
}
unsafe extern "C" fn read_string(
    mut ls: *mut LexState,
    mut del: ::core::ffi::c_int,
    mut seminfo: *mut SemInfo,
) {
    unsafe {
        let mut c2rust_current_block: u64;
        save(ls, (*ls).current);
        let c2rust_fresh43 = (*(*ls).z).n;
        (*(*ls).z).n = (*(*ls).z).n.wrapping_sub(1);
        (*ls).current = if c2rust_fresh43 > 0 as size_t {
            let c2rust_fresh44 = (*(*ls).z).p;
            (*(*ls).z).p = (*(*ls).z).p.offset(1);
            *c2rust_fresh44 as ::core::ffi::c_uchar as ::core::ffi::c_int
        } else {
            luaZ_fill((*ls).z)
        };
        while (*ls).current != del {
            match (*ls).current {
                -1 => {
                    lexerror(
                        ls,
                        b"unfinished string\0".as_ptr() as *const ::core::ffi::c_char,
                        TK_EOS as ::core::ffi::c_int,
                    );
                }
                10 | 13 => {
                    lexerror(
                        ls,
                        b"unfinished string\0".as_ptr() as *const ::core::ffi::c_char,
                        TK_STRING as ::core::ffi::c_int,
                    );
                }
                92 => {
                    let mut c: ::core::ffi::c_int = 0;
                    let c2rust_fresh45 = (*(*ls).z).n;
                    (*(*ls).z).n = (*(*ls).z).n.wrapping_sub(1);
                    (*ls).current = if c2rust_fresh45 > 0 as size_t {
                        let c2rust_fresh46 = (*(*ls).z).p;
                        (*(*ls).z).p = (*(*ls).z).p.offset(1);
                        *c2rust_fresh46 as ::core::ffi::c_uchar as ::core::ffi::c_int
                    } else {
                        luaZ_fill((*ls).z)
                    };
                    match (*ls).current {
                        97 => {
                            c = '\u{7}' as i32;
                            c2rust_current_block = 18353783028875989902;
                        }
                        98 => {
                            c = '\u{8}' as i32;
                            c2rust_current_block = 18353783028875989902;
                        }
                        102 => {
                            c = '\u{c}' as i32;
                            c2rust_current_block = 18353783028875989902;
                        }
                        110 => {
                            c = '\n' as i32;
                            c2rust_current_block = 18353783028875989902;
                        }
                        114 => {
                            c = '\r' as i32;
                            c2rust_current_block = 18353783028875989902;
                        }
                        116 => {
                            c = '\t' as i32;
                            c2rust_current_block = 18353783028875989902;
                        }
                        118 => {
                            c = '\u{b}' as i32;
                            c2rust_current_block = 18353783028875989902;
                        }
                        120 => {
                            c = readhexaesc(ls);
                            c2rust_current_block = 18353783028875989902;
                        }
                        10 | 13 => {
                            inclinenumber(ls);
                            c = '\n' as i32;
                            c2rust_current_block = 7864624028546014229;
                        }
                        92 | 34 | 39 => {
                            c = (*ls).current;
                            c2rust_current_block = 18353783028875989902;
                        }
                        -1 => {
                            continue;
                        }
                        122 => {
                            let c2rust_fresh47 = (*(*ls).z).n;
                            (*(*ls).z).n = (*(*ls).z).n.wrapping_sub(1);
                            (*ls).current = if c2rust_fresh47 > 0 as size_t {
                                let c2rust_fresh48 = (*(*ls).z).p;
                                (*(*ls).z).p = (*(*ls).z).p.offset(1);
                                *c2rust_fresh48 as ::core::ffi::c_uchar as ::core::ffi::c_int
                            } else {
                                luaZ_fill((*ls).z)
                            };
                            while luai_ctype_[((*ls).current + 1 as ::core::ffi::c_int) as usize]
                                as ::core::ffi::c_int
                                & (1 as ::core::ffi::c_int) << 3 as ::core::ffi::c_int
                                != 0
                            {
                                if (*ls).current == '\n' as i32 || (*ls).current == '\r' as i32 {
                                    inclinenumber(ls);
                                } else {
                                    let c2rust_fresh49 = (*(*ls).z).n;
                                    (*(*ls).z).n = (*(*ls).z).n.wrapping_sub(1);
                                    (*ls).current = if c2rust_fresh49 > 0 as size_t {
                                        let c2rust_fresh50 = (*(*ls).z).p;
                                        (*(*ls).z).p = (*(*ls).z).p.offset(1);
                                        *c2rust_fresh50 as ::core::ffi::c_uchar as ::core::ffi::c_int
                                    } else {
                                        luaZ_fill((*ls).z)
                                    };
                                }
                            }
                            continue;
                        }
                        _ => {
                            if luai_ctype_[((*ls).current + 1 as ::core::ffi::c_int) as usize]
                                as ::core::ffi::c_int
                                & (1 as ::core::ffi::c_int) << 1 as ::core::ffi::c_int
                                == 0
                            {
                                escerror(
                                    ls,
                                    &raw mut (*ls).current,
                                    1 as ::core::ffi::c_int,
                                    b"invalid escape sequence\0".as_ptr() as *const ::core::ffi::c_char,
                                );
                            }
                            c = readdecesc(ls);
                            c2rust_current_block = 7864624028546014229;
                        }
                    }
                    match c2rust_current_block {
                        18353783028875989902 => {
                            let c2rust_fresh51 = (*(*ls).z).n;
                            (*(*ls).z).n = (*(*ls).z).n.wrapping_sub(1);
                            (*ls).current = if c2rust_fresh51 > 0 as size_t {
                                let c2rust_fresh52 = (*(*ls).z).p;
                                (*(*ls).z).p = (*(*ls).z).p.offset(1);
                                *c2rust_fresh52 as ::core::ffi::c_uchar as ::core::ffi::c_int
                            } else {
                                luaZ_fill((*ls).z)
                            };
                        }
                        _ => {}
                    }
                    save(ls, c);
                }
                _ => {
                    save(ls, (*ls).current);
                    let c2rust_fresh53 = (*(*ls).z).n;
                    (*(*ls).z).n = (*(*ls).z).n.wrapping_sub(1);
                    (*ls).current = if c2rust_fresh53 > 0 as size_t {
                        let c2rust_fresh54 = (*(*ls).z).p;
                        (*(*ls).z).p = (*(*ls).z).p.offset(1);
                        *c2rust_fresh54 as ::core::ffi::c_uchar as ::core::ffi::c_int
                    } else {
                        luaZ_fill((*ls).z)
                    };
                }
            }
        }
        save(ls, (*ls).current);
        let c2rust_fresh55 = (*(*ls).z).n;
        (*(*ls).z).n = (*(*ls).z).n.wrapping_sub(1);
        (*ls).current = if c2rust_fresh55 > 0 as size_t {
            let c2rust_fresh56 = (*(*ls).z).p;
            (*(*ls).z).p = (*(*ls).z).p.offset(1);
            *c2rust_fresh56 as ::core::ffi::c_uchar as ::core::ffi::c_int
        } else {
            luaZ_fill((*ls).z)
        };
        (*seminfo).ts = luaX_newstring(
            ls,
            (*(*ls).buff).buffer.offset(1 as ::core::ffi::c_int as isize),
            (*(*ls).buff).n.wrapping_sub(2 as size_t),
        );
    }
}
unsafe extern "C" fn llex(mut ls: *mut LexState, mut seminfo: *mut SemInfo) -> ::core::ffi::c_int {
    unsafe {
        (*(*ls).buff).n = 0 as size_t;
        loop {
            let mut c2rust_current_block_86: u64;
            match (*ls).current {
                10 | 13 => {
                    inclinenumber(ls);
                    c2rust_current_block_86 = 13853033528615664019;
                }
                32 | 12 | 9 | 11 => {
                    let c2rust_fresh1 = (*(*ls).z).n;
                    (*(*ls).z).n = (*(*ls).z).n.wrapping_sub(1);
                    (*ls).current = if c2rust_fresh1 > 0 as size_t {
                        let c2rust_fresh2 = (*(*ls).z).p;
                        (*(*ls).z).p = (*(*ls).z).p.offset(1);
                        *c2rust_fresh2 as ::core::ffi::c_uchar as ::core::ffi::c_int
                    } else {
                        luaZ_fill((*ls).z)
                    };
                    c2rust_current_block_86 = 13853033528615664019;
                }
                45 => {
                    let c2rust_fresh3 = (*(*ls).z).n;
                    (*(*ls).z).n = (*(*ls).z).n.wrapping_sub(1);
                    (*ls).current = if c2rust_fresh3 > 0 as size_t {
                        let c2rust_fresh4 = (*(*ls).z).p;
                        (*(*ls).z).p = (*(*ls).z).p.offset(1);
                        *c2rust_fresh4 as ::core::ffi::c_uchar as ::core::ffi::c_int
                    } else {
                        luaZ_fill((*ls).z)
                    };
                    if (*ls).current != '-' as i32 {
                        return '-' as i32;
                    }
                    let c2rust_fresh5 = (*(*ls).z).n;
                    (*(*ls).z).n = (*(*ls).z).n.wrapping_sub(1);
                    (*ls).current = if c2rust_fresh5 > 0 as size_t {
                        let c2rust_fresh6 = (*(*ls).z).p;
                        (*(*ls).z).p = (*(*ls).z).p.offset(1);
                        *c2rust_fresh6 as ::core::ffi::c_uchar as ::core::ffi::c_int
                    } else {
                        luaZ_fill((*ls).z)
                    };
                    if (*ls).current == '[' as i32 {
                        let mut sep: ::core::ffi::c_int = skip_sep(ls);
                        (*(*ls).buff).n = 0 as size_t;
                        if sep >= 0 as ::core::ffi::c_int {
                            read_long_string(ls, ::core::ptr::null_mut::<SemInfo>(), sep);
                            (*(*ls).buff).n = 0 as size_t;
                            c2rust_current_block_86 = 13853033528615664019;
                        } else {
                            c2rust_current_block_86 = 3512920355445576850;
                        }
                    } else {
                        c2rust_current_block_86 = 3512920355445576850;
                    }
                    match c2rust_current_block_86 {
                        13853033528615664019 => {}
                        _ => {
                            while !((*ls).current == '\n' as i32 || (*ls).current == '\r' as i32)
                                && (*ls).current != -(1 as ::core::ffi::c_int)
                            {
                                let c2rust_fresh7 = (*(*ls).z).n;
                                (*(*ls).z).n = (*(*ls).z).n.wrapping_sub(1);
                                (*ls).current = if c2rust_fresh7 > 0 as size_t {
                                    let c2rust_fresh8 = (*(*ls).z).p;
                                    (*(*ls).z).p = (*(*ls).z).p.offset(1);
                                    *c2rust_fresh8 as ::core::ffi::c_uchar as ::core::ffi::c_int
                                } else {
                                    luaZ_fill((*ls).z)
                                };
                            }
                            c2rust_current_block_86 = 13853033528615664019;
                        }
                    }
                }
                91 => {
                    let mut sep_0: ::core::ffi::c_int = skip_sep(ls);
                    if sep_0 >= 0 as ::core::ffi::c_int {
                        read_long_string(ls, seminfo, sep_0);
                        return TK_STRING as ::core::ffi::c_int;
                    } else if sep_0 == -(1 as ::core::ffi::c_int) {
                        return '[' as i32;
                    } else {
                        lexerror(
                            ls,
                            b"invalid long string delimiter\0".as_ptr() as *const ::core::ffi::c_char,
                            TK_STRING as ::core::ffi::c_int,
                        );
                    }
                }
                61 => {
                    let c2rust_fresh9 = (*(*ls).z).n;
                    (*(*ls).z).n = (*(*ls).z).n.wrapping_sub(1);
                    (*ls).current = if c2rust_fresh9 > 0 as size_t {
                        let c2rust_fresh10 = (*(*ls).z).p;
                        (*(*ls).z).p = (*(*ls).z).p.offset(1);
                        *c2rust_fresh10 as ::core::ffi::c_uchar as ::core::ffi::c_int
                    } else {
                        luaZ_fill((*ls).z)
                    };
                    if (*ls).current != '=' as i32 {
                        return '=' as i32;
                    } else {
                        let c2rust_fresh11 = (*(*ls).z).n;
                        (*(*ls).z).n = (*(*ls).z).n.wrapping_sub(1);
                        (*ls).current = if c2rust_fresh11 > 0 as size_t {
                            let c2rust_fresh12 = (*(*ls).z).p;
                            (*(*ls).z).p = (*(*ls).z).p.offset(1);
                            *c2rust_fresh12 as ::core::ffi::c_uchar as ::core::ffi::c_int
                        } else {
                            luaZ_fill((*ls).z)
                        };
                        return TK_EQ as ::core::ffi::c_int;
                    }
                }
                60 => {
                    let c2rust_fresh13 = (*(*ls).z).n;
                    (*(*ls).z).n = (*(*ls).z).n.wrapping_sub(1);
                    (*ls).current = if c2rust_fresh13 > 0 as size_t {
                        let c2rust_fresh14 = (*(*ls).z).p;
                        (*(*ls).z).p = (*(*ls).z).p.offset(1);
                        *c2rust_fresh14 as ::core::ffi::c_uchar as ::core::ffi::c_int
                    } else {
                        luaZ_fill((*ls).z)
                    };
                    if (*ls).current != '=' as i32 {
                        return '<' as i32;
                    } else {
                        let c2rust_fresh15 = (*(*ls).z).n;
                        (*(*ls).z).n = (*(*ls).z).n.wrapping_sub(1);
                        (*ls).current = if c2rust_fresh15 > 0 as size_t {
                            let c2rust_fresh16 = (*(*ls).z).p;
                            (*(*ls).z).p = (*(*ls).z).p.offset(1);
                            *c2rust_fresh16 as ::core::ffi::c_uchar as ::core::ffi::c_int
                        } else {
                            luaZ_fill((*ls).z)
                        };
                        return TK_LE as ::core::ffi::c_int;
                    }
                }
                62 => {
                    let c2rust_fresh17 = (*(*ls).z).n;
                    (*(*ls).z).n = (*(*ls).z).n.wrapping_sub(1);
                    (*ls).current = if c2rust_fresh17 > 0 as size_t {
                        let c2rust_fresh18 = (*(*ls).z).p;
                        (*(*ls).z).p = (*(*ls).z).p.offset(1);
                        *c2rust_fresh18 as ::core::ffi::c_uchar as ::core::ffi::c_int
                    } else {
                        luaZ_fill((*ls).z)
                    };
                    if (*ls).current != '=' as i32 {
                        return '>' as i32;
                    } else {
                        let c2rust_fresh19 = (*(*ls).z).n;
                        (*(*ls).z).n = (*(*ls).z).n.wrapping_sub(1);
                        (*ls).current = if c2rust_fresh19 > 0 as size_t {
                            let c2rust_fresh20 = (*(*ls).z).p;
                            (*(*ls).z).p = (*(*ls).z).p.offset(1);
                            *c2rust_fresh20 as ::core::ffi::c_uchar as ::core::ffi::c_int
                        } else {
                            luaZ_fill((*ls).z)
                        };
                        return TK_GE as ::core::ffi::c_int;
                    }
                }
                126 => {
                    let c2rust_fresh21 = (*(*ls).z).n;
                    (*(*ls).z).n = (*(*ls).z).n.wrapping_sub(1);
                    (*ls).current = if c2rust_fresh21 > 0 as size_t {
                        let c2rust_fresh22 = (*(*ls).z).p;
                        (*(*ls).z).p = (*(*ls).z).p.offset(1);
                        *c2rust_fresh22 as ::core::ffi::c_uchar as ::core::ffi::c_int
                    } else {
                        luaZ_fill((*ls).z)
                    };
                    if (*ls).current != '=' as i32 {
                        return '~' as i32;
                    } else {
                        let c2rust_fresh23 = (*(*ls).z).n;
                        (*(*ls).z).n = (*(*ls).z).n.wrapping_sub(1);
                        (*ls).current = if c2rust_fresh23 > 0 as size_t {
                            let c2rust_fresh24 = (*(*ls).z).p;
                            (*(*ls).z).p = (*(*ls).z).p.offset(1);
                            *c2rust_fresh24 as ::core::ffi::c_uchar as ::core::ffi::c_int
                        } else {
                            luaZ_fill((*ls).z)
                        };
                        return TK_NE as ::core::ffi::c_int;
                    }
                }
                58 => {
                    let c2rust_fresh25 = (*(*ls).z).n;
                    (*(*ls).z).n = (*(*ls).z).n.wrapping_sub(1);
                    (*ls).current = if c2rust_fresh25 > 0 as size_t {
                        let c2rust_fresh26 = (*(*ls).z).p;
                        (*(*ls).z).p = (*(*ls).z).p.offset(1);
                        *c2rust_fresh26 as ::core::ffi::c_uchar as ::core::ffi::c_int
                    } else {
                        luaZ_fill((*ls).z)
                    };
                    if (*ls).current != ':' as i32 {
                        return ':' as i32;
                    } else {
                        let c2rust_fresh27 = (*(*ls).z).n;
                        (*(*ls).z).n = (*(*ls).z).n.wrapping_sub(1);
                        (*ls).current = if c2rust_fresh27 > 0 as size_t {
                            let c2rust_fresh28 = (*(*ls).z).p;
                            (*(*ls).z).p = (*(*ls).z).p.offset(1);
                            *c2rust_fresh28 as ::core::ffi::c_uchar as ::core::ffi::c_int
                        } else {
                            luaZ_fill((*ls).z)
                        };
                        return TK_DBCOLON as ::core::ffi::c_int;
                    }
                }
                34 | 39 => {
                    read_string(ls, (*ls).current, seminfo);
                    return TK_STRING as ::core::ffi::c_int;
                }
                46 => {
                    save(ls, (*ls).current);
                    let c2rust_fresh29 = (*(*ls).z).n;
                    (*(*ls).z).n = (*(*ls).z).n.wrapping_sub(1);
                    (*ls).current = if c2rust_fresh29 > 0 as size_t {
                        let c2rust_fresh30 = (*(*ls).z).p;
                        (*(*ls).z).p = (*(*ls).z).p.offset(1);
                        *c2rust_fresh30 as ::core::ffi::c_uchar as ::core::ffi::c_int
                    } else {
                        luaZ_fill((*ls).z)
                    };
                    if check_next(ls, b".\0".as_ptr() as *const ::core::ffi::c_char) != 0 {
                        if check_next(ls, b".\0".as_ptr() as *const ::core::ffi::c_char) != 0 {
                            return TK_DOTS as ::core::ffi::c_int;
                        } else {
                            return TK_CONCAT as ::core::ffi::c_int;
                        }
                    } else if luai_ctype_[((*ls).current + 1 as ::core::ffi::c_int) as usize]
                        as ::core::ffi::c_int
                        & (1 as ::core::ffi::c_int) << 1 as ::core::ffi::c_int
                        == 0
                    {
                        return '.' as i32;
                    }
                    c2rust_current_block_86 = 14222275374843753083;
                }
                48 | 49 | 50 | 51 | 52 | 53 | 54 | 55 | 56 | 57 => {
                    c2rust_current_block_86 = 14222275374843753083;
                }
                -1 => return TK_EOS as ::core::ffi::c_int,
                _ => {
                    if luai_ctype_[((*ls).current + 1 as ::core::ffi::c_int) as usize] as ::core::ffi::c_int
                        & (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int
                        != 0
                    {
                        let mut ts: *mut TString = ::core::ptr::null_mut::<TString>();
                        loop {
                            save(ls, (*ls).current);
                            let c2rust_fresh31 = (*(*ls).z).n;
                            (*(*ls).z).n = (*(*ls).z).n.wrapping_sub(1);
                            (*ls).current = if c2rust_fresh31 > 0 as size_t {
                                let c2rust_fresh32 = (*(*ls).z).p;
                                (*(*ls).z).p = (*(*ls).z).p.offset(1);
                                *c2rust_fresh32 as ::core::ffi::c_uchar as ::core::ffi::c_int
                            } else {
                                luaZ_fill((*ls).z)
                            };
                            if !(luai_ctype_[((*ls).current + 1 as ::core::ffi::c_int) as usize]
                                as ::core::ffi::c_int
                                & ((1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int
                                    | (1 as ::core::ffi::c_int) << 1 as ::core::ffi::c_int)
                                != 0)
                            {
                                break;
                            }
                        }
                        ts = luaX_newstring(ls, (*(*ls).buff).buffer, (*(*ls).buff).n);
                        (*seminfo).ts = ts;
                        if (*ts).tsv.tt as ::core::ffi::c_int
                            == 4 as ::core::ffi::c_int | (0 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int
                            && (*ts).tsv.extra as ::core::ffi::c_int > 0 as ::core::ffi::c_int
                        {
                            return (*ts).tsv.extra as ::core::ffi::c_int - 1 as ::core::ffi::c_int
                                + 257 as ::core::ffi::c_int;
                        } else {
                            return TK_NAME as ::core::ffi::c_int;
                        }
                    } else {
                        let mut c: ::core::ffi::c_int = (*ls).current;
                        let c2rust_fresh33 = (*(*ls).z).n;
                        (*(*ls).z).n = (*(*ls).z).n.wrapping_sub(1);
                        (*ls).current = if c2rust_fresh33 > 0 as size_t {
                            let c2rust_fresh34 = (*(*ls).z).p;
                            (*(*ls).z).p = (*(*ls).z).p.offset(1);
                            *c2rust_fresh34 as ::core::ffi::c_uchar as ::core::ffi::c_int
                        } else {
                            luaZ_fill((*ls).z)
                        };
                        return c;
                    }
                }
            }
            match c2rust_current_block_86 {
                13853033528615664019 => {}
                _ => {
                    read_numeral(ls, seminfo);
                    return TK_NUMBER as ::core::ffi::c_int;
                }
            }
        }
    }
}
#[no_mangle]
pub unsafe extern "C" fn luaX_next(mut ls: *mut LexState) {
    unsafe {
        (*ls).lastline = (*ls).linenumber;
        if (*ls).lookahead.token != TK_EOS as ::core::ffi::c_int {
            (*ls).t = (*ls).lookahead;
            (*ls).lookahead.token = TK_EOS as ::core::ffi::c_int;
        } else {
            (*ls).t.token = llex(ls, &raw mut (*ls).t.seminfo);
        };
    }
}
#[no_mangle]
pub unsafe extern "C" fn luaX_lookahead(mut ls: *mut LexState) -> ::core::ffi::c_int {
    unsafe {
        debug_assert!((*ls).lookahead.token == TK_EOS as ::core::ffi::c_int);
        (*ls).lookahead.token = llex(ls, &raw mut (*ls).lookahead.seminfo);
        return (*ls).lookahead.token;
    }
}
