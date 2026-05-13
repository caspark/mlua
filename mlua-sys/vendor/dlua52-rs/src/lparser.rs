use crate::ffi::lua_core::{
    luaC_barrier_, luaC_step, luaD_growstack, luaF_newLclosure, luaF_newproto, luaH_new, luaK_checkstack,
    luaK_codeABC, luaK_codeABx, luaK_codek, luaK_concat, luaK_dischargevars, luaK_exp2RK, luaK_exp2anyreg,
    luaK_exp2anyregup, luaK_exp2nextreg, luaK_exp2val, luaK_fixline, luaK_getlabel, luaK_goiffalse,
    luaK_goiftrue, luaK_indexed, luaK_infix, luaK_jump, luaK_nil, luaK_numberK, luaK_patchclose,
    luaK_patchlist, luaK_patchtohere, luaK_posfix, luaK_prefix, luaK_reserveregs, luaK_ret, luaK_self,
    luaK_setlist, luaK_setoneret, luaK_setreturns, luaK_storevar, luaK_stringK, luaM_growaux_, luaM_realloc_,
    luaM_toobig, luaO_int2fb, luaS_eqstr, luaS_new, luaX_lookahead, luaX_newstring, luaX_next, luaX_setinput,
    luaX_syntaxerror, luaX_token2str,
};
pub use crate::ldo::{
    global_State, l_mem, lu_byte, lu_int32, lu_mem, lua_Alloc, lua_CFunction, lua_Debug, lua_Hook,
    lua_Number, lua_Reader, lua_State, lua_TValue, lua_longjmp, ptrdiff_t, size_t, stringtable, CClosure,
    CallInfo, CallInfoC, CallInfoLua, CallInfoUnion, Closure, Dyndata, DyndataActvar, GCObject, GCheader,
    Instruction, LClosure, L_Umaxalign, Labeldesc, Labellist, LocVar, Mbuffer, Node, OpCode, Proto, StkId,
    TKey, TKeyNodeKey, TString, TStringHeader, TValue, Table, Udata, UdataHeader, UpVal, UpValOpen,
    UpValUnion, Upvaldesc, Value, Vardesc, Zio, ZIO,
};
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
#[derive(Copy, Clone)]
#[repr(C)]
pub union SemInfo {
    pub r: lua_Number,
    pub ts: *mut TString,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct Token {
    pub token: ::core::ffi::c_int,
    pub seminfo: SemInfo,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct LexState {
    pub current: ::core::ffi::c_int,
    pub linenumber: ::core::ffi::c_int,
    pub lastline: ::core::ffi::c_int,
    pub t: Token,
    pub lookahead: Token,
    pub fs: *mut FuncState,
    pub L: *mut lua_State,
    pub z: *mut ZIO,
    pub buff: *mut Mbuffer,
    pub dyd: *mut Dyndata,
    pub source: *mut TString,
    pub envn: *mut TString,
    pub decpoint: ::core::ffi::c_char,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct FuncState {
    pub f: *mut Proto,
    pub h: *mut Table,
    pub prev: *mut FuncState,
    pub ls: *mut LexState,
    pub bl: *mut BlockCnt,
    pub pc: ::core::ffi::c_int,
    pub lasttarget: ::core::ffi::c_int,
    pub jpc: ::core::ffi::c_int,
    pub nk: ::core::ffi::c_int,
    pub np: ::core::ffi::c_int,
    pub firstlocal: ::core::ffi::c_int,
    pub nlocvars: ::core::ffi::c_short,
    pub nactvar: lu_byte,
    pub nups: lu_byte,
    pub freereg: lu_byte,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct BlockCnt {
    pub previous: *mut BlockCnt,
    pub firstlabel: ::core::ffi::c_short,
    pub firstgoto: ::core::ffi::c_short,
    pub nactvar: lu_byte,
    pub upval: lu_byte,
    pub isloop: lu_byte,
}
pub const OP_EXTRAARG: OpCode = 39;
pub const OP_VARARG: OpCode = 38;
pub const OP_CLOSURE: OpCode = 37;
pub const OP_SETLIST: OpCode = 36;
pub const OP_TFORLOOP: OpCode = 35;
pub const OP_TFORCALL: OpCode = 34;
pub const OP_FORPREP: OpCode = 33;
pub const OP_FORLOOP: OpCode = 32;
pub const OP_RETURN: OpCode = 31;
pub const OP_TAILCALL: OpCode = 30;
pub const OP_CALL: OpCode = 29;
pub const OP_TESTSET: OpCode = 28;
pub const OP_TEST: OpCode = 27;
pub const OP_LE: OpCode = 26;
pub const OP_LT: OpCode = 25;
pub const OP_EQ: OpCode = 24;
pub const OP_JMP: OpCode = 23;
pub const OP_CONCAT: OpCode = 22;
pub const OP_LEN: OpCode = 21;
pub const OP_NOT: OpCode = 20;
pub const OP_UNM: OpCode = 19;
pub const OP_POW: OpCode = 18;
pub const OP_MOD: OpCode = 17;
pub const OP_DIV: OpCode = 16;
pub const OP_MUL: OpCode = 15;
pub const OP_SUB: OpCode = 14;
pub const OP_ADD: OpCode = 13;
pub const OP_SELF: OpCode = 12;
pub const OP_NEWTABLE: OpCode = 11;
pub const OP_SETTABLE: OpCode = 10;
pub const OP_SETUPVAL: OpCode = 9;
pub const OP_SETTABUP: OpCode = 8;
pub const OP_GETTABLE: OpCode = 7;
pub const OP_GETTABUP: OpCode = 6;
pub const OP_GETUPVAL: OpCode = 5;
pub const OP_LOADNIL: OpCode = 4;
pub const OP_LOADBOOL: OpCode = 3;
pub const OP_LOADKX: OpCode = 2;
pub const OP_LOADK: OpCode = 1;
pub const OP_MOVE: OpCode = 0;
pub type expkind = ::core::ffi::c_uint;
pub const VVARARG: expkind = 13;
pub const VCALL: expkind = 12;
pub const VRELOCABLE: expkind = 11;
pub const VJMP: expkind = 10;
pub const VINDEXED: expkind = 9;
pub const VUPVAL: expkind = 8;
pub const VLOCAL: expkind = 7;
pub const VNONRELOC: expkind = 6;
pub const VKNUM: expkind = 5;
pub const VK: expkind = 4;
pub const VFALSE: expkind = 3;
pub const VTRUE: expkind = 2;
pub const VNIL: expkind = 1;
pub const VVOID: expkind = 0;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct expdesc {
    pub k: expkind,
    pub u: ExpdescUnion,
    pub t: ::core::ffi::c_int,
    pub f: ::core::ffi::c_int,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub union ExpdescUnion {
    pub ind: ExpdescIndex,
    pub info: ::core::ffi::c_int,
    pub nval: lua_Number,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct ExpdescIndex {
    pub idx: ::core::ffi::c_short,
    pub t: lu_byte,
    pub vt: lu_byte,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct LHS_assign {
    pub prev: *mut LHS_assign,
    pub v: expdesc,
}
pub type BinOpr = ::core::ffi::c_uint;
pub const OPR_NOBINOPR: BinOpr = 15;
pub const OPR_OR: BinOpr = 14;
pub const OPR_AND: BinOpr = 13;
pub const OPR_GE: BinOpr = 12;
pub const OPR_GT: BinOpr = 11;
pub const OPR_NE: BinOpr = 10;
pub const OPR_LE: BinOpr = 9;
pub const OPR_LT: BinOpr = 8;
pub const OPR_EQ: BinOpr = 7;
pub const OPR_CONCAT: BinOpr = 6;
pub const OPR_POW: BinOpr = 5;
pub const OPR_MOD: BinOpr = 4;
pub const OPR_DIV: BinOpr = 3;
pub const OPR_MUL: BinOpr = 2;
pub const OPR_SUB: BinOpr = 1;
pub const OPR_ADD: BinOpr = 0;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct BinOprPriority {
    pub left: lu_byte,
    pub right: lu_byte,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct ConsControl {
    pub v: expdesc,
    pub t: *mut expdesc,
    pub nh: ::core::ffi::c_int,
    pub na: ::core::ffi::c_int,
    pub tostore: ::core::ffi::c_int,
}
pub type UnOpr = ::core::ffi::c_uint;
pub const OPR_NOUNOPR: UnOpr = 3;
pub const OPR_LEN: UnOpr = 2;
pub const OPR_NOT: UnOpr = 1;
pub const OPR_MINUS: UnOpr = 0;
unsafe extern "C" fn anchor_token(mut ls: *mut LexState) {
    unsafe {
        debug_assert!(!(*ls).fs.is_null() || (*ls).t.token == TK_EOS as ::core::ffi::c_int);
        if (*ls).t.token == TK_NAME as ::core::ffi::c_int || (*ls).t.token == TK_STRING as ::core::ffi::c_int
        {
            let mut ts: *mut TString = (*ls).t.seminfo.ts;
            luaX_newstring(
                ls,
                ts.offset(1 as ::core::ffi::c_int as isize) as *const ::core::ffi::c_char,
                (*ts).tsv.len,
            );
        }
    }
}
unsafe extern "C" fn semerror(mut ls: *mut LexState, mut msg: *const ::core::ffi::c_char) -> ! {
    unsafe {
        (*ls).t.token = 0 as ::core::ffi::c_int;
        luaX_syntaxerror(ls, msg);
    }
}
unsafe extern "C" fn error_expected(mut ls: *mut LexState, mut token: ::core::ffi::c_int) -> ! {
    unsafe {
        luaX_syntaxerror(
            ls,
            crate::lobject::luaO_pushfstring(
                (*ls).L as *mut lua_State,
                b"%s expected\0".as_ptr() as *const ::core::ffi::c_char,
                &[crate::fmtargs::LuaFmtArg::Str(
                    luaX_token2str(ls, token) as *const ::core::ffi::c_char
                )],
            ),
        );
    }
}
unsafe extern "C" fn errorlimit(
    mut fs: *mut FuncState,
    mut limit: ::core::ffi::c_int,
    mut what: *const ::core::ffi::c_char,
) -> ! {
    unsafe {
        let mut L: *mut lua_State = (*(*fs).ls).L as *mut lua_State;
        let mut msg: *const ::core::ffi::c_char = ::core::ptr::null::<::core::ffi::c_char>();
        let mut line: ::core::ffi::c_int = (*(*fs).f).linedefined;
        let mut where_0: *const ::core::ffi::c_char = if line == 0 as ::core::ffi::c_int {
            b"main function\0".as_ptr() as *const ::core::ffi::c_char
        } else {
            crate::lobject::luaO_pushfstring(
                L,
                b"function at line %d\0".as_ptr() as *const ::core::ffi::c_char,
                &[crate::fmtargs::LuaFmtArg::Int(line as ::core::ffi::c_int)],
            )
        };
        msg = crate::lobject::luaO_pushfstring(
            L,
            b"too many %s (limit is %d) in %s\0".as_ptr() as *const ::core::ffi::c_char,
            &[
                crate::fmtargs::LuaFmtArg::Str(what as *const ::core::ffi::c_char),
                crate::fmtargs::LuaFmtArg::Int(limit as ::core::ffi::c_int),
                crate::fmtargs::LuaFmtArg::Str(where_0 as *const ::core::ffi::c_char),
            ],
        );
        luaX_syntaxerror((*fs).ls as *mut LexState, msg);
    }
}
unsafe extern "C" fn checklimit(
    mut fs: *mut FuncState,
    mut v: ::core::ffi::c_int,
    mut l: ::core::ffi::c_int,
    mut what: *const ::core::ffi::c_char,
) {
    unsafe {
        if v > l {
            errorlimit(fs, l, what);
        }
    }
}
unsafe extern "C" fn testnext(mut ls: *mut LexState, mut c: ::core::ffi::c_int) -> ::core::ffi::c_int {
    unsafe {
        if (*ls).t.token == c {
            luaX_next(ls);
            return 1 as ::core::ffi::c_int;
        } else {
            return 0 as ::core::ffi::c_int;
        };
    }
}
unsafe extern "C" fn check(mut ls: *mut LexState, mut c: ::core::ffi::c_int) {
    unsafe {
        if (*ls).t.token != c {
            error_expected(ls, c);
        }
    }
}
unsafe extern "C" fn checknext(mut ls: *mut LexState, mut c: ::core::ffi::c_int) {
    unsafe {
        check(ls, c);
        luaX_next(ls);
    }
}
unsafe extern "C" fn check_match(
    mut ls: *mut LexState,
    mut what: ::core::ffi::c_int,
    mut who: ::core::ffi::c_int,
    mut where_0: ::core::ffi::c_int,
) {
    unsafe {
        if testnext(ls, what) == 0 {
            if where_0 == (*ls).linenumber {
                error_expected(ls, what);
            } else {
                luaX_syntaxerror(
                    ls,
                    crate::lobject::luaO_pushfstring(
                        (*ls).L as *mut lua_State,
                        b"%s expected (to close %s at line %d)\0".as_ptr() as *const ::core::ffi::c_char,
                        &[
                            crate::fmtargs::LuaFmtArg::Str(
                                luaX_token2str(ls, what) as *const ::core::ffi::c_char
                            ),
                            crate::fmtargs::LuaFmtArg::Str(
                                luaX_token2str(ls, who) as *const ::core::ffi::c_char
                            ),
                            crate::fmtargs::LuaFmtArg::Int(where_0 as ::core::ffi::c_int),
                        ],
                    ),
                );
            }
        }
    }
}
unsafe extern "C" fn str_checkname(mut ls: *mut LexState) -> *mut TString {
    unsafe {
        let mut ts: *mut TString = ::core::ptr::null_mut::<TString>();
        check(ls, TK_NAME as ::core::ffi::c_int);
        ts = (*ls).t.seminfo.ts;
        luaX_next(ls);
        return ts;
    }
}
unsafe extern "C" fn init_exp(mut e: *mut expdesc, mut k: expkind, mut i: ::core::ffi::c_int) {
    unsafe {
        (*e).t = -(1 as ::core::ffi::c_int);
        (*e).f = (*e).t;
        (*e).k = k;
        (*e).u.info = i;
    }
}
unsafe extern "C" fn codestring(mut ls: *mut LexState, mut e: *mut expdesc, mut s: *mut TString) {
    unsafe {
        init_exp(e, VK, luaK_stringK((*ls).fs as *mut FuncState, s));
    }
}
unsafe extern "C" fn checkname(mut ls: *mut LexState, mut e: *mut expdesc) {
    unsafe {
        codestring(ls, e, str_checkname(ls));
    }
}
unsafe extern "C" fn registerlocalvar(
    mut ls: *mut LexState,
    mut varname: *mut TString,
) -> ::core::ffi::c_int {
    unsafe {
        let mut fs: *mut FuncState = (*ls).fs as *mut FuncState;
        let mut f: *mut Proto = (*fs).f;
        let mut oldsize: ::core::ffi::c_int = (*f).sizelocvars;
        if (*fs).nlocvars as ::core::ffi::c_int + 1 as ::core::ffi::c_int > (*f).sizelocvars {
            (*f).locvars = luaM_growaux_(
                (*ls).L as *mut lua_State,
                (*f).locvars as *mut ::core::ffi::c_void,
                &raw mut (*f).sizelocvars,
                ::core::mem::size_of::<LocVar>() as size_t,
                32767 as ::core::ffi::c_int,
                b"local variables\0".as_ptr() as *const ::core::ffi::c_char,
            ) as *mut LocVar;
        }
        while oldsize < (*f).sizelocvars {
            let c2rust_fresh6 = oldsize;
            oldsize = oldsize + 1;
            let ref mut c2rust_fresh7 = (*(*f).locvars.offset(c2rust_fresh6 as isize)).varname;
            *c2rust_fresh7 = ::core::ptr::null_mut::<TString>();
        }
        let ref mut c2rust_fresh8 = (*(*f).locvars.offset((*fs).nlocvars as isize)).varname;
        *c2rust_fresh8 = varname;
        if (*(varname as *mut GCObject)).gch.marked as ::core::ffi::c_int
            & ((1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int
                | (1 as ::core::ffi::c_int) << 1 as ::core::ffi::c_int)
            != 0
            && (*(f as *mut GCObject)).gch.marked as ::core::ffi::c_int
                & (1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int
                != 0
        {
            luaC_barrier_(
                (*ls).L as *mut lua_State,
                f as *mut GCObject,
                varname as *mut GCObject,
            );
        }
        let c2rust_fresh9 = (*fs).nlocvars;
        (*fs).nlocvars = (*fs).nlocvars + 1;
        return c2rust_fresh9 as ::core::ffi::c_int;
    }
}
unsafe extern "C" fn new_localvar(mut ls: *mut LexState, mut name: *mut TString) {
    unsafe {
        let mut fs: *mut FuncState = (*ls).fs as *mut FuncState;
        let mut dyd: *mut Dyndata = (*ls).dyd as *mut Dyndata;
        let mut reg: ::core::ffi::c_int = registerlocalvar(ls, name);
        checklimit(
            fs,
            (*dyd).actvar.n + 1 as ::core::ffi::c_int - (*fs).firstlocal,
            200 as ::core::ffi::c_int,
            b"local variables\0".as_ptr() as *const ::core::ffi::c_char,
        );
        if (*dyd).actvar.n + 1 as ::core::ffi::c_int + 1 as ::core::ffi::c_int > (*dyd).actvar.size {
            (*dyd).actvar.arr = luaM_growaux_(
                (*ls).L as *mut lua_State,
                (*dyd).actvar.arr as *mut ::core::ffi::c_void,
                &raw mut (*dyd).actvar.size,
                ::core::mem::size_of::<Vardesc>() as size_t,
                2147483647 as ::core::ffi::c_int - 2 as ::core::ffi::c_int,
                b"local variables\0".as_ptr() as *const ::core::ffi::c_char,
            ) as *mut Vardesc;
        }
        let c2rust_fresh5 = (*dyd).actvar.n;
        (*dyd).actvar.n = (*dyd).actvar.n + 1;
        (*(*dyd).actvar.arr.offset(c2rust_fresh5 as isize)).idx = reg as ::core::ffi::c_short;
    }
}
unsafe extern "C" fn new_localvarliteral_(
    mut ls: *mut LexState,
    mut name: *const ::core::ffi::c_char,
    mut sz: size_t,
) {
    unsafe {
        new_localvar(ls, luaX_newstring(ls, name, sz));
    }
}
unsafe extern "C" fn getlocvar(mut fs: *mut FuncState, mut i: ::core::ffi::c_int) -> *mut LocVar {
    unsafe {
        let mut idx: ::core::ffi::c_int = (*(*(*(*fs).ls).dyd)
            .actvar
            .arr
            .offset(((*fs).firstlocal + i) as isize))
        .idx as ::core::ffi::c_int;
        debug_assert!(idx < (*fs).nlocvars as ::core::ffi::c_int);
        return (*(*fs).f).locvars.offset(idx as isize) as *mut LocVar;
    }
}
unsafe extern "C" fn adjustlocalvars(mut ls: *mut LexState, mut nvars: ::core::ffi::c_int) {
    unsafe {
        let mut fs: *mut FuncState = (*ls).fs as *mut FuncState;
        (*fs).nactvar = ((*fs).nactvar as ::core::ffi::c_int + nvars) as lu_byte;
        while nvars != 0 {
            (*getlocvar(fs, (*fs).nactvar as ::core::ffi::c_int - nvars)).startpc = (*fs).pc;
            nvars -= 1;
        }
    }
}
unsafe extern "C" fn removevars(mut fs: *mut FuncState, mut tolevel: ::core::ffi::c_int) {
    unsafe {
        (*(*(*fs).ls).dyd).actvar.n -= (*fs).nactvar as ::core::ffi::c_int - tolevel;
        while (*fs).nactvar as ::core::ffi::c_int > tolevel {
            (*fs).nactvar = (*fs).nactvar.wrapping_sub(1);
            (*getlocvar(fs, (*fs).nactvar as ::core::ffi::c_int)).endpc = (*fs).pc;
        }
    }
}
unsafe extern "C" fn searchupvalue(mut fs: *mut FuncState, mut name: *mut TString) -> ::core::ffi::c_int {
    unsafe {
        let mut i: ::core::ffi::c_int = 0;
        let mut up: *mut Upvaldesc = (*(*fs).f).upvalues;
        i = 0 as ::core::ffi::c_int;
        while i < (*fs).nups as ::core::ffi::c_int {
            if luaS_eqstr((*up.offset(i as isize)).name, name) != 0 {
                return i;
            }
            i += 1;
        }
        return -(1 as ::core::ffi::c_int);
    }
}
unsafe extern "C" fn newupvalue(
    mut fs: *mut FuncState,
    mut name: *mut TString,
    mut v: *mut expdesc,
) -> ::core::ffi::c_int {
    unsafe {
        let mut f: *mut Proto = (*fs).f;
        let mut oldsize: ::core::ffi::c_int = (*f).sizeupvalues;
        checklimit(
            fs,
            (*fs).nups as ::core::ffi::c_int + 1 as ::core::ffi::c_int,
            127 as ::core::ffi::c_int * 2 as ::core::ffi::c_int + 1 as ::core::ffi::c_int,
            b"upvalues\0".as_ptr() as *const ::core::ffi::c_char,
        );
        if (*fs).nups as ::core::ffi::c_int + 1 as ::core::ffi::c_int > (*f).sizeupvalues {
            (*f).upvalues = luaM_growaux_(
                (*(*fs).ls).L as *mut lua_State,
                (*f).upvalues as *mut ::core::ffi::c_void,
                &raw mut (*f).sizeupvalues,
                ::core::mem::size_of::<Upvaldesc>() as size_t,
                127 as ::core::ffi::c_int * 2 as ::core::ffi::c_int + 1 as ::core::ffi::c_int,
                b"upvalues\0".as_ptr() as *const ::core::ffi::c_char,
            ) as *mut Upvaldesc;
        }
        while oldsize < (*f).sizeupvalues {
            let c2rust_fresh1 = oldsize;
            oldsize = oldsize + 1;
            let ref mut c2rust_fresh2 = (*(*f).upvalues.offset(c2rust_fresh1 as isize)).name;
            *c2rust_fresh2 = ::core::ptr::null_mut::<TString>();
        }
        (*(*f).upvalues.offset((*fs).nups as isize)).instack = ((*v).k as ::core::ffi::c_uint
            == VLOCAL as ::core::ffi::c_int as ::core::ffi::c_uint)
            as ::core::ffi::c_int as lu_byte;
        (*(*f).upvalues.offset((*fs).nups as isize)).idx = (*v).u.info as lu_byte;
        let ref mut c2rust_fresh3 = (*(*f).upvalues.offset((*fs).nups as isize)).name;
        *c2rust_fresh3 = name;
        if (*(name as *mut GCObject)).gch.marked as ::core::ffi::c_int
            & ((1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int
                | (1 as ::core::ffi::c_int) << 1 as ::core::ffi::c_int)
            != 0
            && (*(f as *mut GCObject)).gch.marked as ::core::ffi::c_int
                & (1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int
                != 0
        {
            luaC_barrier_(
                (*(*fs).ls).L as *mut lua_State,
                f as *mut GCObject,
                name as *mut GCObject,
            );
        }
        let c2rust_fresh4 = (*fs).nups;
        (*fs).nups = (*fs).nups.wrapping_add(1);
        return c2rust_fresh4 as ::core::ffi::c_int;
    }
}
unsafe extern "C" fn searchvar(mut fs: *mut FuncState, mut n: *mut TString) -> ::core::ffi::c_int {
    unsafe {
        let mut i: ::core::ffi::c_int = 0;
        i = (*fs).nactvar as ::core::ffi::c_int - 1 as ::core::ffi::c_int;
        while i >= 0 as ::core::ffi::c_int {
            if luaS_eqstr(n, (*getlocvar(fs, i)).varname) != 0 {
                return i;
            }
            i -= 1;
        }
        return -(1 as ::core::ffi::c_int);
    }
}
unsafe extern "C" fn markupval(mut fs: *mut FuncState, mut level: ::core::ffi::c_int) {
    unsafe {
        let mut bl: *mut BlockCnt = (*fs).bl as *mut BlockCnt;
        while (*bl).nactvar as ::core::ffi::c_int > level {
            bl = (*bl).previous as *mut BlockCnt;
        }
        (*bl).upval = 1 as lu_byte;
    }
}
unsafe extern "C" fn singlevaraux(
    mut fs: *mut FuncState,
    mut n: *mut TString,
    mut var: *mut expdesc,
    mut base: ::core::ffi::c_int,
) -> ::core::ffi::c_int {
    unsafe {
        if fs.is_null() {
            return VVOID as ::core::ffi::c_int;
        } else {
            let mut v: ::core::ffi::c_int = searchvar(fs, n);
            if v >= 0 as ::core::ffi::c_int {
                init_exp(var, VLOCAL, v);
                if base == 0 {
                    markupval(fs, v);
                }
                return VLOCAL as ::core::ffi::c_int;
            } else {
                let mut idx: ::core::ffi::c_int = searchupvalue(fs, n);
                if idx < 0 as ::core::ffi::c_int {
                    if singlevaraux((*fs).prev as *mut FuncState, n, var, 0 as ::core::ffi::c_int)
                        == VVOID as ::core::ffi::c_int
                    {
                        return VVOID as ::core::ffi::c_int;
                    }
                    idx = newupvalue(fs, n, var);
                }
                init_exp(var, VUPVAL, idx);
                return VUPVAL as ::core::ffi::c_int;
            }
        };
    }
}
unsafe extern "C" fn singlevar(mut ls: *mut LexState, mut var: *mut expdesc) {
    unsafe {
        let mut varname: *mut TString = str_checkname(ls);
        let mut fs: *mut FuncState = (*ls).fs as *mut FuncState;
        if singlevaraux(fs, varname, var, 1 as ::core::ffi::c_int) == VVOID as ::core::ffi::c_int {
            let mut key: expdesc = expdesc {
                k: VVOID,
                u: ExpdescUnion {
                    ind: ExpdescIndex { idx: 0, t: 0, vt: 0 },
                },
                t: 0,
                f: 0,
            };
            singlevaraux(fs, (*ls).envn, var, 1 as ::core::ffi::c_int);
            debug_assert!(
                (*var).k as ::core::ffi::c_uint == VLOCAL as ::core::ffi::c_int as ::core::ffi::c_uint
                    || (*var).k as ::core::ffi::c_uint == VUPVAL as ::core::ffi::c_int as ::core::ffi::c_uint
            );
            codestring(ls, &raw mut key, varname);
            luaK_indexed(fs, var, &raw mut key);
        }
    }
}
unsafe extern "C" fn adjust_assign(
    mut ls: *mut LexState,
    mut nvars: ::core::ffi::c_int,
    mut nexps: ::core::ffi::c_int,
    mut e: *mut expdesc,
) {
    unsafe {
        let mut fs: *mut FuncState = (*ls).fs as *mut FuncState;
        let mut extra: ::core::ffi::c_int = nvars - nexps;
        if (*e).k as ::core::ffi::c_uint == VCALL as ::core::ffi::c_int as ::core::ffi::c_uint
            || (*e).k as ::core::ffi::c_uint == VVARARG as ::core::ffi::c_int as ::core::ffi::c_uint
        {
            extra += 1;
            if extra < 0 as ::core::ffi::c_int {
                extra = 0 as ::core::ffi::c_int;
            }
            luaK_setreturns(fs, e, extra);
            if extra > 1 as ::core::ffi::c_int {
                luaK_reserveregs(fs, extra - 1 as ::core::ffi::c_int);
            }
        } else {
            if (*e).k as ::core::ffi::c_uint != VVOID as ::core::ffi::c_int as ::core::ffi::c_uint {
                luaK_exp2nextreg(fs, e);
            }
            if extra > 0 as ::core::ffi::c_int {
                let mut reg: ::core::ffi::c_int = (*fs).freereg as ::core::ffi::c_int;
                luaK_reserveregs(fs, extra);
                luaK_nil(fs, reg, extra);
            }
        };
    }
}
unsafe extern "C" fn enterlevel(mut ls: *mut LexState) {
    unsafe {
        let mut L: *mut lua_State = (*ls).L as *mut lua_State;
        (*L).nCcalls = (*L).nCcalls.wrapping_add(1);
        checklimit(
            (*ls).fs as *mut FuncState,
            (*L).nCcalls as ::core::ffi::c_int,
            200 as ::core::ffi::c_int,
            b"C levels\0".as_ptr() as *const ::core::ffi::c_char,
        );
    }
}
unsafe extern "C" fn closegoto(mut ls: *mut LexState, mut g: ::core::ffi::c_int, mut label: *mut Labeldesc) {
    unsafe {
        let mut i: ::core::ffi::c_int = 0;
        let mut fs: *mut FuncState = (*ls).fs as *mut FuncState;
        let mut gl: *mut Labellist = &raw mut (*(*ls).dyd).gt;
        let mut gt: *mut Labeldesc = (*gl).arr.offset(g as isize) as *mut Labeldesc;
        debug_assert!(luaS_eqstr((*gt).name, (*label).name) != 0);
        if ((*gt).nactvar as ::core::ffi::c_int) < (*label).nactvar as ::core::ffi::c_int {
            let mut vname: *mut TString = (*getlocvar(fs, (*gt).nactvar as ::core::ffi::c_int)).varname;
            let mut msg: *const ::core::ffi::c_char = crate::lobject::luaO_pushfstring(
                (*ls).L as *mut lua_State,
                b"<goto %s> at line %d jumps into the scope of local '%s'\0".as_ptr()
                    as *const ::core::ffi::c_char,
                &[
                    crate::fmtargs::LuaFmtArg::Str((*gt).name.offset(1 as ::core::ffi::c_int as isize)
                        as *const ::core::ffi::c_char
                        as *const ::core::ffi::c_char),
                    crate::fmtargs::LuaFmtArg::Int((*gt).line as ::core::ffi::c_int),
                    crate::fmtargs::LuaFmtArg::Str(vname.offset(1 as ::core::ffi::c_int as isize)
                        as *const ::core::ffi::c_char
                        as *const ::core::ffi::c_char),
                ],
            );
            semerror(ls, msg);
        }
        luaK_patchlist(fs, (*gt).pc, (*label).pc);
        i = g;
        while i < (*gl).n - 1 as ::core::ffi::c_int {
            *(*gl).arr.offset(i as isize) = *(*gl).arr.offset((i + 1 as ::core::ffi::c_int) as isize);
            i += 1;
        }
        (*gl).n -= 1;
    }
}
unsafe extern "C" fn findlabel(mut ls: *mut LexState, mut g: ::core::ffi::c_int) -> ::core::ffi::c_int {
    unsafe {
        let mut i: ::core::ffi::c_int = 0;
        let mut bl: *mut BlockCnt = (*(*ls).fs).bl as *mut BlockCnt;
        let mut dyd: *mut Dyndata = (*ls).dyd as *mut Dyndata;
        let mut gt: *mut Labeldesc = (*dyd).gt.arr.offset(g as isize) as *mut Labeldesc;
        i = (*bl).firstlabel as ::core::ffi::c_int;
        while i < (*dyd).label.n {
            let mut lb: *mut Labeldesc = (*dyd).label.arr.offset(i as isize) as *mut Labeldesc;
            if luaS_eqstr((*lb).name, (*gt).name) != 0 {
                if (*gt).nactvar as ::core::ffi::c_int > (*lb).nactvar as ::core::ffi::c_int
                    && ((*bl).upval as ::core::ffi::c_int != 0
                        || (*dyd).label.n > (*bl).firstlabel as ::core::ffi::c_int)
                {
                    luaK_patchclose(
                        (*ls).fs as *mut FuncState,
                        (*gt).pc,
                        (*lb).nactvar as ::core::ffi::c_int,
                    );
                }
                closegoto(ls, g, lb);
                return 1 as ::core::ffi::c_int;
            }
            i += 1;
        }
        return 0 as ::core::ffi::c_int;
    }
}
unsafe extern "C" fn newlabelentry(
    mut ls: *mut LexState,
    mut l: *mut Labellist,
    mut name: *mut TString,
    mut line: ::core::ffi::c_int,
    mut pc: ::core::ffi::c_int,
) -> ::core::ffi::c_int {
    unsafe {
        let mut n: ::core::ffi::c_int = (*l).n;
        if n + 1 as ::core::ffi::c_int > (*l).size {
            (*l).arr = luaM_growaux_(
                (*ls).L as *mut lua_State,
                (*l).arr as *mut ::core::ffi::c_void,
                &raw mut (*l).size,
                ::core::mem::size_of::<Labeldesc>() as size_t,
                32767 as ::core::ffi::c_int,
                b"labels/gotos\0".as_ptr() as *const ::core::ffi::c_char,
            ) as *mut Labeldesc;
        }
        let ref mut c2rust_fresh0 = (*(*l).arr.offset(n as isize)).name;
        *c2rust_fresh0 = name;
        (*(*l).arr.offset(n as isize)).line = line;
        (*(*l).arr.offset(n as isize)).nactvar = (*(*ls).fs).nactvar;
        (*(*l).arr.offset(n as isize)).pc = pc;
        (*l).n += 1;
        return n;
    }
}
unsafe extern "C" fn findgotos(mut ls: *mut LexState, mut lb: *mut Labeldesc) {
    unsafe {
        let mut gl: *mut Labellist = &raw mut (*(*ls).dyd).gt;
        let mut i: ::core::ffi::c_int = (*(*(*ls).fs).bl).firstgoto as ::core::ffi::c_int;
        while i < (*gl).n {
            if luaS_eqstr((*(*gl).arr.offset(i as isize)).name, (*lb).name) != 0 {
                closegoto(ls, i, lb);
            } else {
                i += 1;
            }
        }
    }
}
unsafe extern "C" fn movegotosout(mut fs: *mut FuncState, mut bl: *mut BlockCnt) {
    unsafe {
        let mut i: ::core::ffi::c_int = (*bl).firstgoto as ::core::ffi::c_int;
        let mut gl: *mut Labellist = &raw mut (*(*(*fs).ls).dyd).gt;
        while i < (*gl).n {
            let mut gt: *mut Labeldesc = (*gl).arr.offset(i as isize) as *mut Labeldesc;
            if (*gt).nactvar as ::core::ffi::c_int > (*bl).nactvar as ::core::ffi::c_int {
                if (*bl).upval != 0 {
                    luaK_patchclose(fs, (*gt).pc, (*bl).nactvar as ::core::ffi::c_int);
                }
                (*gt).nactvar = (*bl).nactvar;
            }
            if findlabel((*fs).ls as *mut LexState, i) == 0 {
                i += 1;
            }
        }
    }
}
unsafe extern "C" fn enterblock(mut fs: *mut FuncState, mut bl: *mut BlockCnt, mut isloop: lu_byte) {
    unsafe {
        (*bl).isloop = isloop;
        (*bl).nactvar = (*fs).nactvar;
        (*bl).firstlabel = (*(*(*fs).ls).dyd).label.n as ::core::ffi::c_short;
        (*bl).firstgoto = (*(*(*fs).ls).dyd).gt.n as ::core::ffi::c_short;
        (*bl).upval = 0 as lu_byte;
        (*bl).previous = (*fs).bl;
        (*fs).bl = bl as *mut BlockCnt;
        debug_assert!((*fs).freereg as ::core::ffi::c_int == (*fs).nactvar as ::core::ffi::c_int);
    }
}
unsafe extern "C" fn breaklabel(mut ls: *mut LexState) {
    unsafe {
        let mut n: *mut TString = luaS_new(
            (*ls).L as *mut lua_State,
            b"break\0".as_ptr() as *const ::core::ffi::c_char,
        );
        let mut l: ::core::ffi::c_int = newlabelentry(
            ls,
            &raw mut (*(*ls).dyd).label,
            n,
            0 as ::core::ffi::c_int,
            (*(*ls).fs).pc,
        );
        findgotos(ls, (*(*ls).dyd).label.arr.offset(l as isize) as *mut Labeldesc);
    }
}
unsafe extern "C" fn undefgoto(mut ls: *mut LexState, mut gt: *mut Labeldesc) -> ! {
    unsafe {
        let mut msg: *const ::core::ffi::c_char = if (*(*gt).name).tsv.tt as ::core::ffi::c_int
            == 4 as ::core::ffi::c_int | (0 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int
            && (*(*gt).name).tsv.extra as ::core::ffi::c_int > 0 as ::core::ffi::c_int
        {
            b"<%s> at line %d not inside a loop\0".as_ptr() as *const ::core::ffi::c_char
        } else {
            b"no visible label '%s' for <goto> at line %d\0".as_ptr() as *const ::core::ffi::c_char
        };
        msg = crate::lobject::luaO_pushfstring(
            (*ls).L as *mut lua_State,
            msg,
            &[
                crate::fmtargs::LuaFmtArg::Str((*gt).name.offset(1 as ::core::ffi::c_int as isize)
                    as *const ::core::ffi::c_char
                    as *const ::core::ffi::c_char),
                crate::fmtargs::LuaFmtArg::Int((*gt).line as ::core::ffi::c_int),
            ],
        );
        semerror(ls, msg);
    }
}
unsafe extern "C" fn leaveblock(mut fs: *mut FuncState) {
    unsafe {
        let mut bl: *mut BlockCnt = (*fs).bl as *mut BlockCnt;
        let mut ls: *mut LexState = (*fs).ls as *mut LexState;
        if !(*bl).previous.is_null() && (*bl).upval as ::core::ffi::c_int != 0 {
            let mut j: ::core::ffi::c_int = luaK_jump(fs);
            luaK_patchclose(fs, j, (*bl).nactvar as ::core::ffi::c_int);
            luaK_patchtohere(fs, j);
        }
        if (*bl).isloop != 0 {
            breaklabel(ls);
        }
        (*fs).bl = (*bl).previous;
        removevars(fs, (*bl).nactvar as ::core::ffi::c_int);
        debug_assert!((*bl).nactvar as ::core::ffi::c_int == (*fs).nactvar as ::core::ffi::c_int);
        (*fs).freereg = (*fs).nactvar;
        (*(*ls).dyd).label.n = (*bl).firstlabel as ::core::ffi::c_int;
        if !(*bl).previous.is_null() {
            movegotosout(fs, bl);
        } else if ((*bl).firstgoto as ::core::ffi::c_int) < (*(*ls).dyd).gt.n {
            undefgoto(
                ls,
                (*(*ls).dyd).gt.arr.offset((*bl).firstgoto as isize) as *mut Labeldesc,
            );
        }
    }
}
unsafe extern "C" fn addprototype(mut ls: *mut LexState) -> *mut Proto {
    unsafe {
        let mut clp: *mut Proto = ::core::ptr::null_mut::<Proto>();
        let mut L: *mut lua_State = (*ls).L as *mut lua_State;
        let mut fs: *mut FuncState = (*ls).fs as *mut FuncState;
        let mut f: *mut Proto = (*fs).f;
        if (*fs).np >= (*f).sizep {
            let mut oldsize: ::core::ffi::c_int = (*f).sizep;
            if (*fs).np + 1 as ::core::ffi::c_int > (*f).sizep {
                (*f).p = luaM_growaux_(
                    L,
                    (*f).p as *mut ::core::ffi::c_void,
                    &raw mut (*f).sizep,
                    ::core::mem::size_of::<*mut Proto>() as size_t,
                    ((1 as ::core::ffi::c_int) << 9 as ::core::ffi::c_int + 9 as ::core::ffi::c_int)
                        - 1 as ::core::ffi::c_int,
                    b"functions\0".as_ptr() as *const ::core::ffi::c_char,
                ) as *mut *mut Proto as *mut *mut Proto;
            }
            while oldsize < (*f).sizep {
                let c2rust_fresh10 = oldsize;
                oldsize = oldsize + 1;
                let ref mut c2rust_fresh11 = *(*f).p.offset(c2rust_fresh10 as isize);
                *c2rust_fresh11 = ::core::ptr::null_mut::<Proto>();
            }
        }
        clp = luaF_newproto(L);
        let c2rust_fresh12 = (*fs).np;
        (*fs).np = (*fs).np + 1;
        let ref mut c2rust_fresh13 = *(*f).p.offset(c2rust_fresh12 as isize);
        *c2rust_fresh13 = clp as *mut Proto;
        if (*(clp as *mut GCObject)).gch.marked as ::core::ffi::c_int
            & ((1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int
                | (1 as ::core::ffi::c_int) << 1 as ::core::ffi::c_int)
            != 0
            && (*(f as *mut GCObject)).gch.marked as ::core::ffi::c_int
                & (1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int
                != 0
        {
            luaC_barrier_(L, f as *mut GCObject, clp as *mut GCObject);
        }
        return clp;
    }
}
unsafe extern "C" fn codeclosure(mut ls: *mut LexState, mut v: *mut expdesc) {
    unsafe {
        let mut fs: *mut FuncState = (*(*ls).fs).prev as *mut FuncState;
        init_exp(
            v,
            VRELOCABLE,
            luaK_codeABx(
                fs,
                OP_CLOSURE,
                0 as ::core::ffi::c_int,
                ((*fs).np - 1 as ::core::ffi::c_int) as ::core::ffi::c_uint,
            ),
        );
        luaK_exp2nextreg(fs, v);
    }
}
unsafe extern "C" fn open_func(mut ls: *mut LexState, mut fs: *mut FuncState, mut bl: *mut BlockCnt) {
    unsafe {
        let mut L: *mut lua_State = (*ls).L as *mut lua_State;
        let mut f: *mut Proto = ::core::ptr::null_mut::<Proto>();
        (*fs).prev = (*ls).fs as *mut FuncState;
        (*fs).ls = ls as *mut LexState;
        (*ls).fs = fs as *mut FuncState;
        (*fs).pc = 0 as ::core::ffi::c_int;
        (*fs).lasttarget = 0 as ::core::ffi::c_int;
        (*fs).jpc = -(1 as ::core::ffi::c_int);
        (*fs).freereg = 0 as lu_byte;
        (*fs).nk = 0 as ::core::ffi::c_int;
        (*fs).np = 0 as ::core::ffi::c_int;
        (*fs).nups = 0 as lu_byte;
        (*fs).nlocvars = 0 as ::core::ffi::c_short;
        (*fs).nactvar = 0 as lu_byte;
        (*fs).firstlocal = (*(*ls).dyd).actvar.n;
        (*fs).bl = ::core::ptr::null_mut::<BlockCnt>();
        f = (*fs).f;
        (*f).source = (*ls).source;
        (*f).maxstacksize = 2 as lu_byte;
        (*fs).h = luaH_new(L);
        let mut io: *mut TValue = (*L).top as *mut TValue;
        (*io).value_.gc = (*fs).h as *mut GCObject;
        (*io).tt_ = 5 as ::core::ffi::c_int | (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int;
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
        enterblock(fs, bl, 0 as lu_byte);
    }
}
unsafe extern "C" fn close_func(mut ls: *mut LexState) {
    unsafe {
        let mut L: *mut lua_State = (*ls).L as *mut lua_State;
        let mut fs: *mut FuncState = (*ls).fs as *mut FuncState;
        let mut f: *mut Proto = (*fs).f;
        luaK_ret(fs, 0 as ::core::ffi::c_int, 0 as ::core::ffi::c_int);
        leaveblock(fs);
        (*f).code = (if ((*fs).pc + 1 as ::core::ffi::c_int) as usize
            > (!(0 as ::core::ffi::c_int as size_t) as usize)
                .wrapping_sub(2 as usize)
                .wrapping_div(::core::mem::size_of::<Instruction>() as usize)
        {
            luaM_toobig(L)
        } else {
            luaM_realloc_(
                L,
                (*f).code as *mut ::core::ffi::c_void,
                ((*f).sizecode as size_t).wrapping_mul(::core::mem::size_of::<Instruction>() as size_t),
                ((*fs).pc as size_t).wrapping_mul(::core::mem::size_of::<Instruction>() as size_t),
            )
        }) as *mut Instruction;
        (*f).sizecode = (*fs).pc;
        (*f).lineinfo = (if ((*fs).pc + 1 as ::core::ffi::c_int) as usize
            > (!(0 as ::core::ffi::c_int as size_t) as usize)
                .wrapping_sub(2 as usize)
                .wrapping_div(::core::mem::size_of::<::core::ffi::c_int>() as usize)
        {
            luaM_toobig(L)
        } else {
            luaM_realloc_(
                L,
                (*f).lineinfo as *mut ::core::ffi::c_void,
                ((*f).sizelineinfo as size_t)
                    .wrapping_mul(::core::mem::size_of::<::core::ffi::c_int>() as size_t),
                ((*fs).pc as size_t).wrapping_mul(::core::mem::size_of::<::core::ffi::c_int>() as size_t),
            )
        }) as *mut ::core::ffi::c_int;
        (*f).sizelineinfo = (*fs).pc;
        (*f).k = (if ((*fs).nk + 1 as ::core::ffi::c_int) as usize
            > (!(0 as ::core::ffi::c_int as size_t) as usize)
                .wrapping_sub(2 as usize)
                .wrapping_div(::core::mem::size_of::<TValue>() as usize)
        {
            luaM_toobig(L)
        } else {
            luaM_realloc_(
                L,
                (*f).k as *mut ::core::ffi::c_void,
                ((*f).sizek as size_t).wrapping_mul(::core::mem::size_of::<TValue>() as size_t),
                ((*fs).nk as size_t).wrapping_mul(::core::mem::size_of::<TValue>() as size_t),
            )
        }) as *mut TValue;
        (*f).sizek = (*fs).nk;
        (*f).p = (if ((*fs).np + 1 as ::core::ffi::c_int) as usize
            > (!(0 as ::core::ffi::c_int as size_t) as usize)
                .wrapping_sub(2 as usize)
                .wrapping_div(::core::mem::size_of::<*mut Proto>() as usize)
        {
            luaM_toobig(L)
        } else {
            luaM_realloc_(
                L,
                (*f).p as *mut ::core::ffi::c_void,
                ((*f).sizep as size_t).wrapping_mul(::core::mem::size_of::<*mut Proto>() as size_t),
                ((*fs).np as size_t).wrapping_mul(::core::mem::size_of::<*mut Proto>() as size_t),
            )
        }) as *mut *mut Proto as *mut *mut Proto;
        (*f).sizep = (*fs).np;
        (*f).locvars = (if ((*fs).nlocvars as ::core::ffi::c_int + 1 as ::core::ffi::c_int) as usize
            > (!(0 as ::core::ffi::c_int as size_t) as usize)
                .wrapping_sub(2 as usize)
                .wrapping_div(::core::mem::size_of::<LocVar>() as usize)
        {
            luaM_toobig(L)
        } else {
            luaM_realloc_(
                L,
                (*f).locvars as *mut ::core::ffi::c_void,
                ((*f).sizelocvars as size_t).wrapping_mul(::core::mem::size_of::<LocVar>() as size_t),
                ((*fs).nlocvars as size_t).wrapping_mul(::core::mem::size_of::<LocVar>() as size_t),
            )
        }) as *mut LocVar;
        (*f).sizelocvars = (*fs).nlocvars as ::core::ffi::c_int;
        (*f).upvalues = (if ((*fs).nups as ::core::ffi::c_int + 1 as ::core::ffi::c_int) as usize
            > (!(0 as ::core::ffi::c_int as size_t) as usize)
                .wrapping_sub(2 as usize)
                .wrapping_div(::core::mem::size_of::<Upvaldesc>() as usize)
        {
            luaM_toobig(L)
        } else {
            luaM_realloc_(
                L,
                (*f).upvalues as *mut ::core::ffi::c_void,
                ((*f).sizeupvalues as size_t).wrapping_mul(::core::mem::size_of::<Upvaldesc>() as size_t),
                ((*fs).nups as size_t).wrapping_mul(::core::mem::size_of::<Upvaldesc>() as size_t),
            )
        }) as *mut Upvaldesc;
        (*f).sizeupvalues = (*fs).nups as ::core::ffi::c_int;
        debug_assert!((*fs).bl.is_null());
        (*ls).fs = (*fs).prev as *mut FuncState;
        anchor_token(ls);
        (*L).top = (*L).top.offset(-1);
        if (*(*L).l_G).GCdebt > 0 as l_mem {
            luaC_step(L);
        }
    }
}
unsafe extern "C" fn block_follow(
    mut ls: *mut LexState,
    mut withuntil: ::core::ffi::c_int,
) -> ::core::ffi::c_int {
    unsafe {
        match (*ls).t.token {
            260 | 261 | 262 | 286 => return 1 as ::core::ffi::c_int,
            277 => return withuntil,
            _ => return 0 as ::core::ffi::c_int,
        };
    }
}
unsafe extern "C" fn statlist(mut ls: *mut LexState) {
    unsafe {
        while block_follow(ls, 1 as ::core::ffi::c_int) == 0 {
            if (*ls).t.token == TK_RETURN as ::core::ffi::c_int {
                statement(ls);
                return;
            }
            statement(ls);
        }
    }
}
unsafe extern "C" fn fieldsel(mut ls: *mut LexState, mut v: *mut expdesc) {
    unsafe {
        let mut fs: *mut FuncState = (*ls).fs as *mut FuncState;
        let mut key: expdesc = expdesc {
            k: VVOID,
            u: ExpdescUnion {
                ind: ExpdescIndex { idx: 0, t: 0, vt: 0 },
            },
            t: 0,
            f: 0,
        };
        luaK_exp2anyregup(fs, v);
        luaX_next(ls);
        checkname(ls, &raw mut key);
        luaK_indexed(fs, v, &raw mut key);
    }
}
unsafe extern "C" fn yindex(mut ls: *mut LexState, mut v: *mut expdesc) {
    unsafe {
        luaX_next(ls);
        expr(ls, v);
        luaK_exp2val((*ls).fs as *mut FuncState, v);
        checknext(ls, ']' as i32);
    }
}
unsafe extern "C" fn recfield(mut ls: *mut LexState, mut cc: *mut ConsControl) {
    unsafe {
        let mut fs: *mut FuncState = (*ls).fs as *mut FuncState;
        let mut reg: ::core::ffi::c_int = (*(*ls).fs).freereg as ::core::ffi::c_int;
        let mut key: expdesc = expdesc {
            k: VVOID,
            u: ExpdescUnion {
                ind: ExpdescIndex { idx: 0, t: 0, vt: 0 },
            },
            t: 0,
            f: 0,
        };
        let mut val: expdesc = expdesc {
            k: VVOID,
            u: ExpdescUnion {
                ind: ExpdescIndex { idx: 0, t: 0, vt: 0 },
            },
            t: 0,
            f: 0,
        };
        let mut rkkey: ::core::ffi::c_int = 0;
        if (*ls).t.token == TK_NAME as ::core::ffi::c_int {
            checklimit(
                fs,
                (*cc).nh,
                2147483647 as ::core::ffi::c_int - 2 as ::core::ffi::c_int,
                b"items in a constructor\0".as_ptr() as *const ::core::ffi::c_char,
            );
            checkname(ls, &raw mut key);
        } else {
            yindex(ls, &raw mut key);
        }
        (*cc).nh += 1;
        checknext(ls, '=' as i32);
        rkkey = luaK_exp2RK(fs, &raw mut key);
        expr(ls, &raw mut val);
        luaK_codeABC(
            fs,
            OP_SETTABLE,
            (*(*cc).t).u.info,
            rkkey,
            luaK_exp2RK(fs, &raw mut val),
        );
        (*fs).freereg = reg as lu_byte;
    }
}
unsafe extern "C" fn closelistfield(mut fs: *mut FuncState, mut cc: *mut ConsControl) {
    unsafe {
        if (*cc).v.k as ::core::ffi::c_uint == VVOID as ::core::ffi::c_int as ::core::ffi::c_uint {
            return;
        }
        luaK_exp2nextreg(fs, &raw mut (*cc).v);
        (*cc).v.k = VVOID;
        if (*cc).tostore == 50 as ::core::ffi::c_int {
            luaK_setlist(fs, (*(*cc).t).u.info, (*cc).na, (*cc).tostore);
            (*cc).tostore = 0 as ::core::ffi::c_int;
        }
    }
}
unsafe extern "C" fn lastlistfield(mut fs: *mut FuncState, mut cc: *mut ConsControl) {
    unsafe {
        if (*cc).tostore == 0 as ::core::ffi::c_int {
            return;
        }
        if (*cc).v.k as ::core::ffi::c_uint == VCALL as ::core::ffi::c_int as ::core::ffi::c_uint
            || (*cc).v.k as ::core::ffi::c_uint == VVARARG as ::core::ffi::c_int as ::core::ffi::c_uint
        {
            luaK_setreturns(fs, &raw mut (*cc).v, -(1 as ::core::ffi::c_int));
            luaK_setlist(fs, (*(*cc).t).u.info, (*cc).na, -(1 as ::core::ffi::c_int));
            (*cc).na -= 1;
        } else {
            if (*cc).v.k as ::core::ffi::c_uint != VVOID as ::core::ffi::c_int as ::core::ffi::c_uint {
                luaK_exp2nextreg(fs, &raw mut (*cc).v);
            }
            luaK_setlist(fs, (*(*cc).t).u.info, (*cc).na, (*cc).tostore);
        };
    }
}
unsafe extern "C" fn listfield(mut ls: *mut LexState, mut cc: *mut ConsControl) {
    unsafe {
        expr(ls, &raw mut (*cc).v);
        checklimit(
            (*ls).fs as *mut FuncState,
            (*cc).na,
            2147483647 as ::core::ffi::c_int - 2 as ::core::ffi::c_int,
            b"items in a constructor\0".as_ptr() as *const ::core::ffi::c_char,
        );
        (*cc).na += 1;
        (*cc).tostore += 1;
    }
}
unsafe extern "C" fn field(mut ls: *mut LexState, mut cc: *mut ConsControl) {
    unsafe {
        match (*ls).t.token {
            288 => {
                if luaX_lookahead(ls) != '=' as i32 {
                    listfield(ls, cc);
                } else {
                    recfield(ls, cc);
                }
            }
            91 => {
                recfield(ls, cc);
            }
            _ => {
                listfield(ls, cc);
            }
        };
    }
}
unsafe extern "C" fn constructor(mut ls: *mut LexState, mut t: *mut expdesc) {
    unsafe {
        let mut fs: *mut FuncState = (*ls).fs as *mut FuncState;
        let mut line: ::core::ffi::c_int = (*ls).linenumber;
        let mut pc: ::core::ffi::c_int = luaK_codeABC(
            fs,
            OP_NEWTABLE,
            0 as ::core::ffi::c_int,
            0 as ::core::ffi::c_int,
            0 as ::core::ffi::c_int,
        );
        let mut cc: ConsControl = ConsControl {
            v: expdesc {
                k: VVOID,
                u: ExpdescUnion {
                    ind: ExpdescIndex { idx: 0, t: 0, vt: 0 },
                },
                t: 0,
                f: 0,
            },
            t: ::core::ptr::null_mut::<expdesc>(),
            nh: 0,
            na: 0,
            tostore: 0,
        };
        cc.tostore = 0 as ::core::ffi::c_int;
        cc.nh = cc.tostore;
        cc.na = cc.nh;
        cc.t = t;
        init_exp(t, VRELOCABLE, pc);
        init_exp(&raw mut cc.v, VVOID, 0 as ::core::ffi::c_int);
        luaK_exp2nextreg((*ls).fs as *mut FuncState, t);
        checknext(ls, '{' as i32);
        loop {
            debug_assert!(
                cc.v.k as ::core::ffi::c_uint == VVOID as ::core::ffi::c_int as ::core::ffi::c_uint
                    || cc.tostore > 0 as ::core::ffi::c_int
            );
            if (*ls).t.token == '}' as i32 {
                break;
            }
            closelistfield(fs, &raw mut cc);
            field(ls, &raw mut cc);
            if !(testnext(ls, ',' as i32) != 0 || testnext(ls, ';' as i32) != 0) {
                break;
            }
        }
        check_match(ls, '}' as i32, '{' as i32, line);
        lastlistfield(fs, &raw mut cc);
        if cc.na > (1 as ::core::ffi::c_int) << 10 as ::core::ffi::c_int {
            cc.nh += cc.na - ((1 as ::core::ffi::c_int) << 10 as ::core::ffi::c_int);
            cc.na = (1 as ::core::ffi::c_int) << 10 as ::core::ffi::c_int;
        }
        *(*(*fs).f).code.offset(pc as isize) = *(*(*fs).f).code.offset(pc as isize)
            & !(!(!(0 as ::core::ffi::c_int as Instruction) << 9 as ::core::ffi::c_int)
                << 0 as ::core::ffi::c_int
                    + 6 as ::core::ffi::c_int
                    + 8 as ::core::ffi::c_int
                    + 9 as ::core::ffi::c_int)
            | (luaO_int2fb(cc.na as ::core::ffi::c_uint) as Instruction)
                << 0 as ::core::ffi::c_int
                    + 6 as ::core::ffi::c_int
                    + 8 as ::core::ffi::c_int
                    + 9 as ::core::ffi::c_int
                & !(!(0 as ::core::ffi::c_int as Instruction) << 9 as ::core::ffi::c_int)
                    << 0 as ::core::ffi::c_int
                        + 6 as ::core::ffi::c_int
                        + 8 as ::core::ffi::c_int
                        + 9 as ::core::ffi::c_int;
        *(*(*fs).f).code.offset(pc as isize) = *(*(*fs).f).code.offset(pc as isize)
            & !(!(!(0 as ::core::ffi::c_int as Instruction) << 9 as ::core::ffi::c_int)
                << 0 as ::core::ffi::c_int + 6 as ::core::ffi::c_int + 8 as ::core::ffi::c_int)
            | (luaO_int2fb(cc.nh as ::core::ffi::c_uint) as Instruction)
                << 0 as ::core::ffi::c_int + 6 as ::core::ffi::c_int + 8 as ::core::ffi::c_int
                & !(!(0 as ::core::ffi::c_int as Instruction) << 9 as ::core::ffi::c_int)
                    << 0 as ::core::ffi::c_int + 6 as ::core::ffi::c_int + 8 as ::core::ffi::c_int;
    }
}
unsafe extern "C" fn parlist(mut ls: *mut LexState) {
    unsafe {
        let mut fs: *mut FuncState = (*ls).fs as *mut FuncState;
        let mut f: *mut Proto = (*fs).f;
        let mut nparams: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
        (*f).is_vararg = 0 as lu_byte;
        if (*ls).t.token != ')' as i32 {
            loop {
                match (*ls).t.token {
                    288 => {
                        new_localvar(ls, str_checkname(ls));
                        nparams += 1;
                    }
                    280 => {
                        luaX_next(ls);
                        (*f).is_vararg = 1 as lu_byte;
                    }
                    _ => {
                        luaX_syntaxerror(
                            ls,
                            b"<name> or '...' expected\0".as_ptr() as *const ::core::ffi::c_char,
                        );
                    }
                }
                if !((*f).is_vararg == 0 && testnext(ls, ',' as i32) != 0) {
                    break;
                }
            }
        }
        adjustlocalvars(ls, nparams);
        (*f).numparams = (*fs).nactvar;
        luaK_reserveregs(fs, (*fs).nactvar as ::core::ffi::c_int);
    }
}
unsafe extern "C" fn body(
    mut ls: *mut LexState,
    mut e: *mut expdesc,
    mut ismethod: ::core::ffi::c_int,
    mut line: ::core::ffi::c_int,
) {
    unsafe {
        let mut new_fs: FuncState = FuncState {
            f: ::core::ptr::null_mut::<Proto>(),
            h: ::core::ptr::null_mut::<Table>(),
            prev: ::core::ptr::null_mut::<FuncState>(),
            ls: ::core::ptr::null_mut::<LexState>(),
            bl: ::core::ptr::null_mut::<BlockCnt>(),
            pc: 0,
            lasttarget: 0,
            jpc: 0,
            nk: 0,
            np: 0,
            firstlocal: 0,
            nlocvars: 0,
            nactvar: 0,
            nups: 0,
            freereg: 0,
        };
        let mut bl: BlockCnt = BlockCnt {
            previous: ::core::ptr::null_mut::<BlockCnt>(),
            firstlabel: 0,
            firstgoto: 0,
            nactvar: 0,
            upval: 0,
            isloop: 0,
        };
        new_fs.f = addprototype(ls);
        (*new_fs.f).linedefined = line;
        open_func(ls, &raw mut new_fs, &raw mut bl);
        checknext(ls, '(' as i32);
        if ismethod != 0 {
            new_localvarliteral_(
                ls,
                b"self\0".as_ptr() as *const ::core::ffi::c_char,
                (::core::mem::size_of::<[::core::ffi::c_char; 5]>() as size_t)
                    .wrapping_div(::core::mem::size_of::<::core::ffi::c_char>() as size_t)
                    .wrapping_sub(1 as size_t),
            );
            adjustlocalvars(ls, 1 as ::core::ffi::c_int);
        }
        parlist(ls);
        checknext(ls, ')' as i32);
        statlist(ls);
        (*new_fs.f).lastlinedefined = (*ls).linenumber;
        check_match(
            ls,
            TK_END as ::core::ffi::c_int,
            TK_FUNCTION as ::core::ffi::c_int,
            line,
        );
        codeclosure(ls, e);
        close_func(ls);
    }
}
unsafe extern "C" fn explist(mut ls: *mut LexState, mut v: *mut expdesc) -> ::core::ffi::c_int {
    unsafe {
        let mut n: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
        expr(ls, v);
        while testnext(ls, ',' as i32) != 0 {
            luaK_exp2nextreg((*ls).fs as *mut FuncState, v);
            expr(ls, v);
            n += 1;
        }
        return n;
    }
}
unsafe extern "C" fn funcargs(mut ls: *mut LexState, mut f: *mut expdesc, mut line: ::core::ffi::c_int) {
    unsafe {
        let mut fs: *mut FuncState = (*ls).fs as *mut FuncState;
        let mut args: expdesc = expdesc {
            k: VVOID,
            u: ExpdescUnion {
                ind: ExpdescIndex { idx: 0, t: 0, vt: 0 },
            },
            t: 0,
            f: 0,
        };
        let mut base: ::core::ffi::c_int = 0;
        let mut nparams: ::core::ffi::c_int = 0;
        match (*ls).t.token {
            40 => {
                luaX_next(ls);
                if (*ls).t.token == ')' as i32 {
                    args.k = VVOID;
                } else {
                    explist(ls, &raw mut args);
                    luaK_setreturns(fs, &raw mut args, -(1 as ::core::ffi::c_int));
                }
                check_match(ls, ')' as i32, '(' as i32, line);
            }
            123 => {
                constructor(ls, &raw mut args);
            }
            289 => {
                codestring(ls, &raw mut args, (*ls).t.seminfo.ts);
                luaX_next(ls);
            }
            _ => {
                luaX_syntaxerror(
                    ls,
                    b"function arguments expected\0".as_ptr() as *const ::core::ffi::c_char,
                );
            }
        }
        debug_assert!(
            (*f).k as ::core::ffi::c_uint == VNONRELOC as ::core::ffi::c_int as ::core::ffi::c_uint
        );
        base = (*f).u.info;
        if args.k as ::core::ffi::c_uint == VCALL as ::core::ffi::c_int as ::core::ffi::c_uint
            || args.k as ::core::ffi::c_uint == VVARARG as ::core::ffi::c_int as ::core::ffi::c_uint
        {
            nparams = -(1 as ::core::ffi::c_int);
        } else {
            if args.k as ::core::ffi::c_uint != VVOID as ::core::ffi::c_int as ::core::ffi::c_uint {
                luaK_exp2nextreg(fs, &raw mut args);
            }
            nparams = (*fs).freereg as ::core::ffi::c_int - (base + 1 as ::core::ffi::c_int);
        }
        init_exp(
            f,
            VCALL,
            luaK_codeABC(
                fs,
                OP_CALL,
                base,
                nparams + 1 as ::core::ffi::c_int,
                2 as ::core::ffi::c_int,
            ),
        );
        luaK_fixline(fs, line);
        (*fs).freereg = (base + 1 as ::core::ffi::c_int) as lu_byte;
    }
}
unsafe extern "C" fn primaryexp(mut ls: *mut LexState, mut v: *mut expdesc) {
    unsafe {
        match (*ls).t.token {
            40 => {
                let mut line: ::core::ffi::c_int = (*ls).linenumber;
                luaX_next(ls);
                expr(ls, v);
                check_match(ls, ')' as i32, '(' as i32, line);
                luaK_dischargevars((*ls).fs as *mut FuncState, v);
                return;
            }
            288 => {
                singlevar(ls, v);
                return;
            }
            _ => {
                luaX_syntaxerror(ls, b"unexpected symbol\0".as_ptr() as *const ::core::ffi::c_char);
            }
        };
    }
}
unsafe extern "C" fn suffixedexp(mut ls: *mut LexState, mut v: *mut expdesc) {
    unsafe {
        let mut fs: *mut FuncState = (*ls).fs as *mut FuncState;
        let mut line: ::core::ffi::c_int = (*ls).linenumber;
        primaryexp(ls, v);
        loop {
            match (*ls).t.token {
                46 => {
                    fieldsel(ls, v);
                }
                91 => {
                    let mut key: expdesc = expdesc {
                        k: VVOID,
                        u: ExpdescUnion {
                            ind: ExpdescIndex { idx: 0, t: 0, vt: 0 },
                        },
                        t: 0,
                        f: 0,
                    };
                    luaK_exp2anyregup(fs, v);
                    yindex(ls, &raw mut key);
                    luaK_indexed(fs, v, &raw mut key);
                }
                58 => {
                    let mut key_0: expdesc = expdesc {
                        k: VVOID,
                        u: ExpdescUnion {
                            ind: ExpdescIndex { idx: 0, t: 0, vt: 0 },
                        },
                        t: 0,
                        f: 0,
                    };
                    luaX_next(ls);
                    checkname(ls, &raw mut key_0);
                    luaK_self(fs, v, &raw mut key_0);
                    funcargs(ls, v, line);
                }
                40 | 289 | 123 => {
                    luaK_exp2nextreg(fs, v);
                    funcargs(ls, v, line);
                }
                _ => return,
            }
        }
    }
}
unsafe extern "C" fn simpleexp(mut ls: *mut LexState, mut v: *mut expdesc) {
    unsafe {
        match (*ls).t.token {
            287 => {
                init_exp(v, VKNUM, 0 as ::core::ffi::c_int);
                (*v).u.nval = (*ls).t.seminfo.r;
            }
            289 => {
                codestring(ls, v, (*ls).t.seminfo.ts);
            }
            270 => {
                init_exp(v, VNIL, 0 as ::core::ffi::c_int);
            }
            276 => {
                init_exp(v, VTRUE, 0 as ::core::ffi::c_int);
            }
            263 => {
                init_exp(v, VFALSE, 0 as ::core::ffi::c_int);
            }
            280 => {
                let mut fs: *mut FuncState = (*ls).fs as *mut FuncState;
                if (*(*fs).f).is_vararg == 0 {
                    luaX_syntaxerror(
                        ls,
                        b"cannot use '...' outside a vararg function\0".as_ptr()
                            as *const ::core::ffi::c_char,
                    );
                }
                init_exp(
                    v,
                    VVARARG,
                    luaK_codeABC(
                        fs,
                        OP_VARARG,
                        0 as ::core::ffi::c_int,
                        1 as ::core::ffi::c_int,
                        0 as ::core::ffi::c_int,
                    ),
                );
            }
            123 => {
                constructor(ls, v);
                return;
            }
            265 => {
                luaX_next(ls);
                body(ls, v, 0 as ::core::ffi::c_int, (*ls).linenumber);
                return;
            }
            _ => {
                suffixedexp(ls, v);
                return;
            }
        }
        luaX_next(ls);
    }
}
unsafe extern "C" fn getunopr(mut op: ::core::ffi::c_int) -> UnOpr {
    {
        match op {
            271 => return OPR_NOT,
            45 => return OPR_MINUS,
            35 => return OPR_LEN,
            _ => return OPR_NOUNOPR,
        };
    }
}
unsafe extern "C" fn getbinopr(mut op: ::core::ffi::c_int) -> BinOpr {
    {
        match op {
            43 => return OPR_ADD,
            45 => return OPR_SUB,
            42 => return OPR_MUL,
            47 => return OPR_DIV,
            37 => return OPR_MOD,
            94 => return OPR_POW,
            279 => return OPR_CONCAT,
            284 => return OPR_NE,
            281 => return OPR_EQ,
            60 => return OPR_LT,
            283 => return OPR_LE,
            62 => return OPR_GT,
            282 => return OPR_GE,
            257 => return OPR_AND,
            272 => return OPR_OR,
            _ => return OPR_NOBINOPR,
        };
    }
}
static mut priority: [BinOprPriority; 15] = [
    BinOprPriority {
        left: 6 as lu_byte,
        right: 6 as lu_byte,
    },
    BinOprPriority {
        left: 6 as lu_byte,
        right: 6 as lu_byte,
    },
    BinOprPriority {
        left: 7 as lu_byte,
        right: 7 as lu_byte,
    },
    BinOprPriority {
        left: 7 as lu_byte,
        right: 7 as lu_byte,
    },
    BinOprPriority {
        left: 7 as lu_byte,
        right: 7 as lu_byte,
    },
    BinOprPriority {
        left: 10 as lu_byte,
        right: 9 as lu_byte,
    },
    BinOprPriority {
        left: 5 as lu_byte,
        right: 4 as lu_byte,
    },
    BinOprPriority {
        left: 3 as lu_byte,
        right: 3 as lu_byte,
    },
    BinOprPriority {
        left: 3 as lu_byte,
        right: 3 as lu_byte,
    },
    BinOprPriority {
        left: 3 as lu_byte,
        right: 3 as lu_byte,
    },
    BinOprPriority {
        left: 3 as lu_byte,
        right: 3 as lu_byte,
    },
    BinOprPriority {
        left: 3 as lu_byte,
        right: 3 as lu_byte,
    },
    BinOprPriority {
        left: 3 as lu_byte,
        right: 3 as lu_byte,
    },
    BinOprPriority {
        left: 2 as lu_byte,
        right: 2 as lu_byte,
    },
    BinOprPriority {
        left: 1 as lu_byte,
        right: 1 as lu_byte,
    },
];
unsafe extern "C" fn subexpr(
    mut ls: *mut LexState,
    mut v: *mut expdesc,
    mut limit: ::core::ffi::c_int,
) -> BinOpr {
    unsafe {
        let mut op: BinOpr = OPR_ADD;
        let mut uop: UnOpr = OPR_MINUS;
        enterlevel(ls);
        uop = getunopr((*ls).t.token);
        if uop as ::core::ffi::c_uint != OPR_NOUNOPR as ::core::ffi::c_int as ::core::ffi::c_uint {
            let mut line: ::core::ffi::c_int = (*ls).linenumber;
            luaX_next(ls);
            subexpr(ls, v, 8 as ::core::ffi::c_int);
            luaK_prefix((*ls).fs as *mut FuncState, uop, v, line);
        } else {
            simpleexp(ls, v);
        }
        op = getbinopr((*ls).t.token);
        while op as ::core::ffi::c_uint != OPR_NOBINOPR as ::core::ffi::c_int as ::core::ffi::c_uint
            && priority[op as usize].left as ::core::ffi::c_int > limit
        {
            let mut v2: expdesc = expdesc {
                k: VVOID,
                u: ExpdescUnion {
                    ind: ExpdescIndex { idx: 0, t: 0, vt: 0 },
                },
                t: 0,
                f: 0,
            };
            let mut nextop: BinOpr = OPR_ADD;
            let mut line_0: ::core::ffi::c_int = (*ls).linenumber;
            luaX_next(ls);
            luaK_infix((*ls).fs as *mut FuncState, op, v);
            nextop = subexpr(ls, &raw mut v2, priority[op as usize].right as ::core::ffi::c_int);
            luaK_posfix((*ls).fs as *mut FuncState, op, v, &raw mut v2, line_0);
            op = nextop;
        }
        (*(*ls).L).nCcalls = (*(*ls).L).nCcalls.wrapping_sub(1);
        return op;
    }
}
unsafe extern "C" fn expr(mut ls: *mut LexState, mut v: *mut expdesc) {
    unsafe {
        subexpr(ls, v, 0 as ::core::ffi::c_int);
    }
}
unsafe extern "C" fn block(mut ls: *mut LexState) {
    unsafe {
        let mut fs: *mut FuncState = (*ls).fs as *mut FuncState;
        let mut bl: BlockCnt = BlockCnt {
            previous: ::core::ptr::null_mut::<BlockCnt>(),
            firstlabel: 0,
            firstgoto: 0,
            nactvar: 0,
            upval: 0,
            isloop: 0,
        };
        enterblock(fs, &raw mut bl, 0 as lu_byte);
        statlist(ls);
        leaveblock(fs);
    }
}
unsafe extern "C" fn check_conflict(mut ls: *mut LexState, mut lh: *mut LHS_assign, mut v: *mut expdesc) {
    unsafe {
        let mut fs: *mut FuncState = (*ls).fs as *mut FuncState;
        let mut extra: ::core::ffi::c_int = (*fs).freereg as ::core::ffi::c_int;
        let mut conflict: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
        while !lh.is_null() {
            if (*lh).v.k as ::core::ffi::c_uint == VINDEXED as ::core::ffi::c_int as ::core::ffi::c_uint {
                if (*lh).v.u.ind.vt as ::core::ffi::c_uint == (*v).k as ::core::ffi::c_uint
                    && (*lh).v.u.ind.t as ::core::ffi::c_int == (*v).u.info
                {
                    conflict = 1 as ::core::ffi::c_int;
                    (*lh).v.u.ind.vt = VLOCAL as ::core::ffi::c_int as lu_byte;
                    (*lh).v.u.ind.t = extra as lu_byte;
                }
                if (*v).k as ::core::ffi::c_uint == VLOCAL as ::core::ffi::c_int as ::core::ffi::c_uint
                    && (*lh).v.u.ind.idx as ::core::ffi::c_int == (*v).u.info
                {
                    conflict = 1 as ::core::ffi::c_int;
                    (*lh).v.u.ind.idx = extra as ::core::ffi::c_short;
                }
            }
            lh = (*lh).prev;
        }
        if conflict != 0 {
            let mut op: OpCode =
                (if (*v).k as ::core::ffi::c_uint == VLOCAL as ::core::ffi::c_int as ::core::ffi::c_uint {
                    OP_MOVE as ::core::ffi::c_int
                } else {
                    OP_GETUPVAL as ::core::ffi::c_int
                }) as OpCode;
            luaK_codeABC(fs, op, extra, (*v).u.info, 0 as ::core::ffi::c_int);
            luaK_reserveregs(fs, 1 as ::core::ffi::c_int);
        }
    }
}
unsafe extern "C" fn assignment(
    mut ls: *mut LexState,
    mut lh: *mut LHS_assign,
    mut nvars: ::core::ffi::c_int,
) {
    unsafe {
        let mut e: expdesc = expdesc {
            k: VVOID,
            u: ExpdescUnion {
                ind: ExpdescIndex { idx: 0, t: 0, vt: 0 },
            },
            t: 0,
            f: 0,
        };
        if !(VLOCAL as ::core::ffi::c_int as ::core::ffi::c_uint <= (*lh).v.k as ::core::ffi::c_uint
            && (*lh).v.k as ::core::ffi::c_uint <= VINDEXED as ::core::ffi::c_int as ::core::ffi::c_uint)
        {
            luaX_syntaxerror(ls, b"syntax error\0".as_ptr() as *const ::core::ffi::c_char);
        }
        if testnext(ls, ',' as i32) != 0 {
            let mut nv: LHS_assign = LHS_assign {
                prev: ::core::ptr::null_mut::<LHS_assign>(),
                v: expdesc {
                    k: VVOID,
                    u: ExpdescUnion {
                        ind: ExpdescIndex { idx: 0, t: 0, vt: 0 },
                    },
                    t: 0,
                    f: 0,
                },
            };
            nv.prev = lh;
            suffixedexp(ls, &raw mut nv.v);
            if nv.v.k as ::core::ffi::c_uint != VINDEXED as ::core::ffi::c_int as ::core::ffi::c_uint {
                check_conflict(ls, lh, &raw mut nv.v);
            }
            checklimit(
                (*ls).fs as *mut FuncState,
                nvars + (*(*ls).L).nCcalls as ::core::ffi::c_int,
                200 as ::core::ffi::c_int,
                b"C levels\0".as_ptr() as *const ::core::ffi::c_char,
            );
            assignment(ls, &raw mut nv, nvars + 1 as ::core::ffi::c_int);
        } else {
            let mut nexps: ::core::ffi::c_int = 0;
            checknext(ls, '=' as i32);
            nexps = explist(ls, &raw mut e);
            if nexps != nvars {
                adjust_assign(ls, nvars, nexps, &raw mut e);
                if nexps > nvars {
                    (*(*ls).fs).freereg =
                        ((*(*ls).fs).freereg as ::core::ffi::c_int - (nexps - nvars)) as lu_byte;
                }
            } else {
                luaK_setoneret((*ls).fs as *mut FuncState, &raw mut e);
                luaK_storevar((*ls).fs as *mut FuncState, &raw mut (*lh).v, &raw mut e);
                return;
            }
        }
        init_exp(
            &raw mut e,
            VNONRELOC,
            (*(*ls).fs).freereg as ::core::ffi::c_int - 1 as ::core::ffi::c_int,
        );
        luaK_storevar((*ls).fs as *mut FuncState, &raw mut (*lh).v, &raw mut e);
    }
}
unsafe extern "C" fn cond(mut ls: *mut LexState) -> ::core::ffi::c_int {
    unsafe {
        let mut v: expdesc = expdesc {
            k: VVOID,
            u: ExpdescUnion {
                ind: ExpdescIndex { idx: 0, t: 0, vt: 0 },
            },
            t: 0,
            f: 0,
        };
        expr(ls, &raw mut v);
        if v.k as ::core::ffi::c_uint == VNIL as ::core::ffi::c_int as ::core::ffi::c_uint {
            v.k = VFALSE;
        }
        luaK_goiftrue((*ls).fs as *mut FuncState, &raw mut v);
        return v.f;
    }
}
unsafe extern "C" fn gotostat(mut ls: *mut LexState, mut pc: ::core::ffi::c_int) {
    unsafe {
        let mut line: ::core::ffi::c_int = (*ls).linenumber;
        let mut label: *mut TString = ::core::ptr::null_mut::<TString>();
        let mut g: ::core::ffi::c_int = 0;
        if testnext(ls, TK_GOTO as ::core::ffi::c_int) != 0 {
            label = str_checkname(ls);
        } else {
            luaX_next(ls);
            label = luaS_new(
                (*ls).L as *mut lua_State,
                b"break\0".as_ptr() as *const ::core::ffi::c_char,
            );
        }
        g = newlabelentry(ls, &raw mut (*(*ls).dyd).gt, label, line, pc);
        findlabel(ls, g);
    }
}
unsafe extern "C" fn checkrepeated(mut fs: *mut FuncState, mut ll: *mut Labellist, mut label: *mut TString) {
    unsafe {
        let mut i: ::core::ffi::c_int = 0;
        i = (*(*fs).bl).firstlabel as ::core::ffi::c_int;
        while i < (*ll).n {
            if luaS_eqstr(label, (*(*ll).arr.offset(i as isize)).name) != 0 {
                let mut msg: *const ::core::ffi::c_char = crate::lobject::luaO_pushfstring(
                    (*(*fs).ls).L as *mut lua_State,
                    b"label '%s' already defined on line %d\0".as_ptr() as *const ::core::ffi::c_char,
                    &[
                        crate::fmtargs::LuaFmtArg::Str(label.offset(1 as ::core::ffi::c_int as isize)
                            as *const ::core::ffi::c_char
                            as *const ::core::ffi::c_char),
                        crate::fmtargs::LuaFmtArg::Int(
                            (*(*ll).arr.offset(i as isize)).line as ::core::ffi::c_int,
                        ),
                    ],
                );
                semerror((*fs).ls as *mut LexState, msg);
            }
            i += 1;
        }
    }
}
unsafe extern "C" fn skipnoopstat(mut ls: *mut LexState) {
    unsafe {
        while (*ls).t.token == ';' as i32 || (*ls).t.token == TK_DBCOLON as ::core::ffi::c_int {
            statement(ls);
        }
    }
}
unsafe extern "C" fn labelstat(mut ls: *mut LexState, mut label: *mut TString, mut line: ::core::ffi::c_int) {
    unsafe {
        let mut fs: *mut FuncState = (*ls).fs as *mut FuncState;
        let mut ll: *mut Labellist = &raw mut (*(*ls).dyd).label;
        let mut l: ::core::ffi::c_int = 0;
        checkrepeated(fs, ll, label);
        checknext(ls, TK_DBCOLON as ::core::ffi::c_int);
        l = newlabelentry(ls, ll, label, line, (*fs).pc);
        skipnoopstat(ls);
        if block_follow(ls, 0 as ::core::ffi::c_int) != 0 {
            (*(*ll).arr.offset(l as isize)).nactvar = (*(*fs).bl).nactvar;
        }
        findgotos(ls, (*ll).arr.offset(l as isize) as *mut Labeldesc);
    }
}
unsafe extern "C" fn whilestat(mut ls: *mut LexState, mut line: ::core::ffi::c_int) {
    unsafe {
        let mut fs: *mut FuncState = (*ls).fs as *mut FuncState;
        let mut whileinit: ::core::ffi::c_int = 0;
        let mut condexit: ::core::ffi::c_int = 0;
        let mut bl: BlockCnt = BlockCnt {
            previous: ::core::ptr::null_mut::<BlockCnt>(),
            firstlabel: 0,
            firstgoto: 0,
            nactvar: 0,
            upval: 0,
            isloop: 0,
        };
        luaX_next(ls);
        whileinit = luaK_getlabel(fs);
        condexit = cond(ls);
        enterblock(fs, &raw mut bl, 1 as lu_byte);
        checknext(ls, TK_DO as ::core::ffi::c_int);
        block(ls);
        luaK_patchlist(fs, luaK_jump(fs), whileinit);
        check_match(
            ls,
            TK_END as ::core::ffi::c_int,
            TK_WHILE as ::core::ffi::c_int,
            line,
        );
        leaveblock(fs);
        luaK_patchtohere(fs, condexit);
    }
}
unsafe extern "C" fn repeatstat(mut ls: *mut LexState, mut line: ::core::ffi::c_int) {
    unsafe {
        let mut condexit: ::core::ffi::c_int = 0;
        let mut fs: *mut FuncState = (*ls).fs as *mut FuncState;
        let mut repeat_init: ::core::ffi::c_int = luaK_getlabel(fs);
        let mut bl1: BlockCnt = BlockCnt {
            previous: ::core::ptr::null_mut::<BlockCnt>(),
            firstlabel: 0,
            firstgoto: 0,
            nactvar: 0,
            upval: 0,
            isloop: 0,
        };
        let mut bl2: BlockCnt = BlockCnt {
            previous: ::core::ptr::null_mut::<BlockCnt>(),
            firstlabel: 0,
            firstgoto: 0,
            nactvar: 0,
            upval: 0,
            isloop: 0,
        };
        enterblock(fs, &raw mut bl1, 1 as lu_byte);
        enterblock(fs, &raw mut bl2, 0 as lu_byte);
        luaX_next(ls);
        statlist(ls);
        check_match(
            ls,
            TK_UNTIL as ::core::ffi::c_int,
            TK_REPEAT as ::core::ffi::c_int,
            line,
        );
        condexit = cond(ls);
        if bl2.upval != 0 {
            luaK_patchclose(fs, condexit, bl2.nactvar as ::core::ffi::c_int);
        }
        leaveblock(fs);
        luaK_patchlist(fs, condexit, repeat_init);
        leaveblock(fs);
    }
}
unsafe extern "C" fn exp1(mut ls: *mut LexState) -> ::core::ffi::c_int {
    unsafe {
        let mut e: expdesc = expdesc {
            k: VVOID,
            u: ExpdescUnion {
                ind: ExpdescIndex { idx: 0, t: 0, vt: 0 },
            },
            t: 0,
            f: 0,
        };
        let mut reg: ::core::ffi::c_int = 0;
        expr(ls, &raw mut e);
        luaK_exp2nextreg((*ls).fs as *mut FuncState, &raw mut e);
        debug_assert!(e.k as ::core::ffi::c_uint == VNONRELOC as ::core::ffi::c_int as ::core::ffi::c_uint);
        reg = e.u.info;
        return reg;
    }
}
unsafe extern "C" fn forbody(
    mut ls: *mut LexState,
    mut base: ::core::ffi::c_int,
    mut line: ::core::ffi::c_int,
    mut nvars: ::core::ffi::c_int,
    mut isnum: ::core::ffi::c_int,
) {
    unsafe {
        let mut bl: BlockCnt = BlockCnt {
            previous: ::core::ptr::null_mut::<BlockCnt>(),
            firstlabel: 0,
            firstgoto: 0,
            nactvar: 0,
            upval: 0,
            isloop: 0,
        };
        let mut fs: *mut FuncState = (*ls).fs as *mut FuncState;
        let mut prep: ::core::ffi::c_int = 0;
        let mut endfor: ::core::ffi::c_int = 0;
        adjustlocalvars(ls, 3 as ::core::ffi::c_int);
        checknext(ls, TK_DO as ::core::ffi::c_int);
        prep = if isnum != 0 {
            luaK_codeABx(
                fs,
                OP_FORPREP,
                base,
                (-(1 as ::core::ffi::c_int)
                    + (((1 as ::core::ffi::c_int) << 9 as ::core::ffi::c_int + 9 as ::core::ffi::c_int)
                        - 1 as ::core::ffi::c_int
                        >> 1 as ::core::ffi::c_int)) as ::core::ffi::c_uint,
            )
        } else {
            luaK_jump(fs)
        };
        enterblock(fs, &raw mut bl, 0 as lu_byte);
        adjustlocalvars(ls, nvars);
        luaK_reserveregs(fs, nvars);
        block(ls);
        leaveblock(fs);
        luaK_patchtohere(fs, prep);
        if isnum != 0 {
            endfor = luaK_codeABx(
                fs,
                OP_FORLOOP,
                base,
                (-(1 as ::core::ffi::c_int)
                    + (((1 as ::core::ffi::c_int) << 9 as ::core::ffi::c_int + 9 as ::core::ffi::c_int)
                        - 1 as ::core::ffi::c_int
                        >> 1 as ::core::ffi::c_int)) as ::core::ffi::c_uint,
            );
        } else {
            luaK_codeABC(fs, OP_TFORCALL, base, 0 as ::core::ffi::c_int, nvars);
            luaK_fixline(fs, line);
            endfor = luaK_codeABx(
                fs,
                OP_TFORLOOP,
                base + 2 as ::core::ffi::c_int,
                (-(1 as ::core::ffi::c_int)
                    + (((1 as ::core::ffi::c_int) << 9 as ::core::ffi::c_int + 9 as ::core::ffi::c_int)
                        - 1 as ::core::ffi::c_int
                        >> 1 as ::core::ffi::c_int)) as ::core::ffi::c_uint,
            );
        }
        luaK_patchlist(fs, endfor, prep + 1 as ::core::ffi::c_int);
        luaK_fixline(fs, line);
    }
}
unsafe extern "C" fn fornum(mut ls: *mut LexState, mut varname: *mut TString, mut line: ::core::ffi::c_int) {
    unsafe {
        let mut fs: *mut FuncState = (*ls).fs as *mut FuncState;
        let mut base: ::core::ffi::c_int = (*fs).freereg as ::core::ffi::c_int;
        new_localvarliteral_(
            ls,
            b"(for index)\0".as_ptr() as *const ::core::ffi::c_char,
            (::core::mem::size_of::<[::core::ffi::c_char; 12]>() as size_t)
                .wrapping_div(::core::mem::size_of::<::core::ffi::c_char>() as size_t)
                .wrapping_sub(1 as size_t),
        );
        new_localvarliteral_(
            ls,
            b"(for limit)\0".as_ptr() as *const ::core::ffi::c_char,
            (::core::mem::size_of::<[::core::ffi::c_char; 12]>() as size_t)
                .wrapping_div(::core::mem::size_of::<::core::ffi::c_char>() as size_t)
                .wrapping_sub(1 as size_t),
        );
        new_localvarliteral_(
            ls,
            b"(for step)\0".as_ptr() as *const ::core::ffi::c_char,
            (::core::mem::size_of::<[::core::ffi::c_char; 11]>() as size_t)
                .wrapping_div(::core::mem::size_of::<::core::ffi::c_char>() as size_t)
                .wrapping_sub(1 as size_t),
        );
        new_localvar(ls, varname);
        checknext(ls, '=' as i32);
        exp1(ls);
        checknext(ls, ',' as i32);
        exp1(ls);
        if testnext(ls, ',' as i32) != 0 {
            exp1(ls);
        } else {
            luaK_codek(
                fs,
                (*fs).freereg as ::core::ffi::c_int,
                luaK_numberK(fs, 1 as ::core::ffi::c_int as lua_Number),
            );
            luaK_reserveregs(fs, 1 as ::core::ffi::c_int);
        }
        forbody(ls, base, line, 1 as ::core::ffi::c_int, 1 as ::core::ffi::c_int);
    }
}
unsafe extern "C" fn forlist(mut ls: *mut LexState, mut indexname: *mut TString) {
    unsafe {
        let mut fs: *mut FuncState = (*ls).fs as *mut FuncState;
        let mut e: expdesc = expdesc {
            k: VVOID,
            u: ExpdescUnion {
                ind: ExpdescIndex { idx: 0, t: 0, vt: 0 },
            },
            t: 0,
            f: 0,
        };
        let mut nvars: ::core::ffi::c_int = 4 as ::core::ffi::c_int;
        let mut line: ::core::ffi::c_int = 0;
        let mut base: ::core::ffi::c_int = (*fs).freereg as ::core::ffi::c_int;
        new_localvarliteral_(
            ls,
            b"(for generator)\0".as_ptr() as *const ::core::ffi::c_char,
            (::core::mem::size_of::<[::core::ffi::c_char; 16]>() as size_t)
                .wrapping_div(::core::mem::size_of::<::core::ffi::c_char>() as size_t)
                .wrapping_sub(1 as size_t),
        );
        new_localvarliteral_(
            ls,
            b"(for state)\0".as_ptr() as *const ::core::ffi::c_char,
            (::core::mem::size_of::<[::core::ffi::c_char; 12]>() as size_t)
                .wrapping_div(::core::mem::size_of::<::core::ffi::c_char>() as size_t)
                .wrapping_sub(1 as size_t),
        );
        new_localvarliteral_(
            ls,
            b"(for control)\0".as_ptr() as *const ::core::ffi::c_char,
            (::core::mem::size_of::<[::core::ffi::c_char; 14]>() as size_t)
                .wrapping_div(::core::mem::size_of::<::core::ffi::c_char>() as size_t)
                .wrapping_sub(1 as size_t),
        );
        new_localvar(ls, indexname);
        while testnext(ls, ',' as i32) != 0 {
            new_localvar(ls, str_checkname(ls));
            nvars += 1;
        }
        checknext(ls, TK_IN as ::core::ffi::c_int);
        line = (*ls).linenumber;
        adjust_assign(ls, 3 as ::core::ffi::c_int, explist(ls, &raw mut e), &raw mut e);
        luaK_checkstack(fs, 3 as ::core::ffi::c_int);
        forbody(
            ls,
            base,
            line,
            nvars - 3 as ::core::ffi::c_int,
            0 as ::core::ffi::c_int,
        );
    }
}
unsafe extern "C" fn forstat(mut ls: *mut LexState, mut line: ::core::ffi::c_int) {
    unsafe {
        let mut fs: *mut FuncState = (*ls).fs as *mut FuncState;
        let mut varname: *mut TString = ::core::ptr::null_mut::<TString>();
        let mut bl: BlockCnt = BlockCnt {
            previous: ::core::ptr::null_mut::<BlockCnt>(),
            firstlabel: 0,
            firstgoto: 0,
            nactvar: 0,
            upval: 0,
            isloop: 0,
        };
        enterblock(fs, &raw mut bl, 1 as lu_byte);
        luaX_next(ls);
        varname = str_checkname(ls);
        match (*ls).t.token {
            61 => {
                fornum(ls, varname, line);
            }
            44 | 268 => {
                forlist(ls, varname);
            }
            _ => {
                luaX_syntaxerror(
                    ls,
                    b"'=' or 'in' expected\0".as_ptr() as *const ::core::ffi::c_char,
                );
            }
        }
        check_match(
            ls,
            TK_END as ::core::ffi::c_int,
            TK_FOR as ::core::ffi::c_int,
            line,
        );
        leaveblock(fs);
    }
}
unsafe extern "C" fn test_then_block(mut ls: *mut LexState, mut escapelist: *mut ::core::ffi::c_int) {
    unsafe {
        let mut bl: BlockCnt = BlockCnt {
            previous: ::core::ptr::null_mut::<BlockCnt>(),
            firstlabel: 0,
            firstgoto: 0,
            nactvar: 0,
            upval: 0,
            isloop: 0,
        };
        let mut fs: *mut FuncState = (*ls).fs as *mut FuncState;
        let mut v: expdesc = expdesc {
            k: VVOID,
            u: ExpdescUnion {
                ind: ExpdescIndex { idx: 0, t: 0, vt: 0 },
            },
            t: 0,
            f: 0,
        };
        let mut jf: ::core::ffi::c_int = 0;
        luaX_next(ls);
        expr(ls, &raw mut v);
        checknext(ls, TK_THEN as ::core::ffi::c_int);
        if (*ls).t.token == TK_GOTO as ::core::ffi::c_int || (*ls).t.token == TK_BREAK as ::core::ffi::c_int {
            luaK_goiffalse((*ls).fs as *mut FuncState, &raw mut v);
            enterblock(fs, &raw mut bl, 0 as lu_byte);
            gotostat(ls, v.t);
            skipnoopstat(ls);
            if block_follow(ls, 0 as ::core::ffi::c_int) != 0 {
                leaveblock(fs);
                return;
            } else {
                jf = luaK_jump(fs);
            }
        } else {
            luaK_goiftrue((*ls).fs as *mut FuncState, &raw mut v);
            enterblock(fs, &raw mut bl, 0 as lu_byte);
            jf = v.f;
        }
        statlist(ls);
        leaveblock(fs);
        if (*ls).t.token == TK_ELSE as ::core::ffi::c_int || (*ls).t.token == TK_ELSEIF as ::core::ffi::c_int
        {
            luaK_concat(fs, escapelist, luaK_jump(fs));
        }
        luaK_patchtohere(fs, jf);
    }
}
unsafe extern "C" fn ifstat(mut ls: *mut LexState, mut line: ::core::ffi::c_int) {
    unsafe {
        let mut fs: *mut FuncState = (*ls).fs as *mut FuncState;
        let mut escapelist: ::core::ffi::c_int = -(1 as ::core::ffi::c_int);
        test_then_block(ls, &raw mut escapelist);
        while (*ls).t.token == TK_ELSEIF as ::core::ffi::c_int {
            test_then_block(ls, &raw mut escapelist);
        }
        if testnext(ls, TK_ELSE as ::core::ffi::c_int) != 0 {
            block(ls);
        }
        check_match(
            ls,
            TK_END as ::core::ffi::c_int,
            TK_IF as ::core::ffi::c_int,
            line,
        );
        luaK_patchtohere(fs, escapelist);
    }
}
unsafe extern "C" fn localfunc(mut ls: *mut LexState) {
    unsafe {
        let mut b: expdesc = expdesc {
            k: VVOID,
            u: ExpdescUnion {
                ind: ExpdescIndex { idx: 0, t: 0, vt: 0 },
            },
            t: 0,
            f: 0,
        };
        let mut fs: *mut FuncState = (*ls).fs as *mut FuncState;
        new_localvar(ls, str_checkname(ls));
        adjustlocalvars(ls, 1 as ::core::ffi::c_int);
        body(ls, &raw mut b, 0 as ::core::ffi::c_int, (*ls).linenumber);
        (*getlocvar(fs, b.u.info)).startpc = (*fs).pc;
    }
}
unsafe extern "C" fn localstat(mut ls: *mut LexState) {
    unsafe {
        let mut nvars: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
        let mut nexps: ::core::ffi::c_int = 0;
        let mut e: expdesc = expdesc {
            k: VVOID,
            u: ExpdescUnion {
                ind: ExpdescIndex { idx: 0, t: 0, vt: 0 },
            },
            t: 0,
            f: 0,
        };
        loop {
            new_localvar(ls, str_checkname(ls));
            nvars += 1;
            if !(testnext(ls, ',' as i32) != 0) {
                break;
            }
        }
        if testnext(ls, '=' as i32) != 0 {
            nexps = explist(ls, &raw mut e);
        } else {
            e.k = VVOID;
            nexps = 0 as ::core::ffi::c_int;
        }
        adjust_assign(ls, nvars, nexps, &raw mut e);
        adjustlocalvars(ls, nvars);
    }
}
unsafe extern "C" fn funcname(mut ls: *mut LexState, mut v: *mut expdesc) -> ::core::ffi::c_int {
    unsafe {
        let mut ismethod: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
        singlevar(ls, v);
        while (*ls).t.token == '.' as i32 {
            fieldsel(ls, v);
        }
        if (*ls).t.token == ':' as i32 {
            ismethod = 1 as ::core::ffi::c_int;
            fieldsel(ls, v);
        }
        return ismethod;
    }
}
unsafe extern "C" fn funcstat(mut ls: *mut LexState, mut line: ::core::ffi::c_int) {
    unsafe {
        let mut ismethod: ::core::ffi::c_int = 0;
        let mut v: expdesc = expdesc {
            k: VVOID,
            u: ExpdescUnion {
                ind: ExpdescIndex { idx: 0, t: 0, vt: 0 },
            },
            t: 0,
            f: 0,
        };
        let mut b: expdesc = expdesc {
            k: VVOID,
            u: ExpdescUnion {
                ind: ExpdescIndex { idx: 0, t: 0, vt: 0 },
            },
            t: 0,
            f: 0,
        };
        luaX_next(ls);
        ismethod = funcname(ls, &raw mut v);
        body(ls, &raw mut b, ismethod, line);
        luaK_storevar((*ls).fs as *mut FuncState, &raw mut v, &raw mut b);
        luaK_fixline((*ls).fs as *mut FuncState, line);
    }
}
unsafe extern "C" fn exprstat(mut ls: *mut LexState) {
    unsafe {
        let mut fs: *mut FuncState = (*ls).fs as *mut FuncState;
        let mut v: LHS_assign = LHS_assign {
            prev: ::core::ptr::null_mut::<LHS_assign>(),
            v: expdesc {
                k: VVOID,
                u: ExpdescUnion {
                    ind: ExpdescIndex { idx: 0, t: 0, vt: 0 },
                },
                t: 0,
                f: 0,
            },
        };
        suffixedexp(ls, &raw mut v.v);
        if (*ls).t.token == '=' as i32 || (*ls).t.token == ',' as i32 {
            v.prev = ::core::ptr::null_mut::<LHS_assign>();
            assignment(ls, &raw mut v, 1 as ::core::ffi::c_int);
        } else {
            if !(v.v.k as ::core::ffi::c_uint == VCALL as ::core::ffi::c_int as ::core::ffi::c_uint) {
                luaX_syntaxerror(ls, b"syntax error\0".as_ptr() as *const ::core::ffi::c_char);
            }
            *(*(*fs).f).code.offset(v.v.u.info as isize) = *(*(*fs).f).code.offset(v.v.u.info as isize)
                & !(!(!(0 as ::core::ffi::c_int as Instruction) << 9 as ::core::ffi::c_int)
                    << 0 as ::core::ffi::c_int + 6 as ::core::ffi::c_int + 8 as ::core::ffi::c_int)
                | (1 as ::core::ffi::c_int as Instruction)
                    << 0 as ::core::ffi::c_int + 6 as ::core::ffi::c_int + 8 as ::core::ffi::c_int
                    & !(!(0 as ::core::ffi::c_int as Instruction) << 9 as ::core::ffi::c_int)
                        << 0 as ::core::ffi::c_int + 6 as ::core::ffi::c_int + 8 as ::core::ffi::c_int;
        };
    }
}
unsafe extern "C" fn retstat(mut ls: *mut LexState) {
    unsafe {
        let mut fs: *mut FuncState = (*ls).fs as *mut FuncState;
        let mut e: expdesc = expdesc {
            k: VVOID,
            u: ExpdescUnion {
                ind: ExpdescIndex { idx: 0, t: 0, vt: 0 },
            },
            t: 0,
            f: 0,
        };
        let mut first: ::core::ffi::c_int = 0;
        let mut nret: ::core::ffi::c_int = 0;
        if block_follow(ls, 1 as ::core::ffi::c_int) != 0 || (*ls).t.token == ';' as i32 {
            nret = 0 as ::core::ffi::c_int;
            first = nret;
        } else {
            nret = explist(ls, &raw mut e);
            if e.k as ::core::ffi::c_uint == VCALL as ::core::ffi::c_int as ::core::ffi::c_uint
                || e.k as ::core::ffi::c_uint == VVARARG as ::core::ffi::c_int as ::core::ffi::c_uint
            {
                luaK_setreturns(fs, &raw mut e, -(1 as ::core::ffi::c_int));
                if e.k as ::core::ffi::c_uint == VCALL as ::core::ffi::c_int as ::core::ffi::c_uint
                    && nret == 1 as ::core::ffi::c_int
                {
                    *(*(*fs).f).code.offset(e.u.info as isize) = *(*(*fs).f).code.offset(e.u.info as isize)
                        & !(!(!(0 as ::core::ffi::c_int as Instruction) << 6 as ::core::ffi::c_int)
                            << 0 as ::core::ffi::c_int)
                        | (OP_TAILCALL as ::core::ffi::c_int as Instruction) << 0 as ::core::ffi::c_int
                            & !(!(0 as ::core::ffi::c_int as Instruction) << 6 as ::core::ffi::c_int)
                                << 0 as ::core::ffi::c_int;
                    debug_assert!(
                        (*(*(*fs).f).code.offset(e.u.info as isize)
                            >> 0 as ::core::ffi::c_int + 6 as ::core::ffi::c_int
                            & !(!(0 as ::core::ffi::c_int as Instruction) << 8 as ::core::ffi::c_int)
                                << 0 as ::core::ffi::c_int) as ::core::ffi::c_int
                            == (*fs).nactvar as ::core::ffi::c_int
                    );
                }
                first = (*fs).nactvar as ::core::ffi::c_int;
                nret = -(1 as ::core::ffi::c_int);
            } else if nret == 1 as ::core::ffi::c_int {
                first = luaK_exp2anyreg(fs, &raw mut e);
            } else {
                luaK_exp2nextreg(fs, &raw mut e);
                first = (*fs).nactvar as ::core::ffi::c_int;
                debug_assert!(nret == (*fs).freereg as ::core::ffi::c_int - first);
            }
        }
        luaK_ret(fs, first, nret);
        testnext(ls, ';' as i32);
    }
}
unsafe extern "C" fn statement(mut ls: *mut LexState) {
    unsafe {
        let mut line: ::core::ffi::c_int = (*ls).linenumber;
        enterlevel(ls);
        match (*ls).t.token {
            59 => {
                luaX_next(ls);
            }
            267 => {
                ifstat(ls, line);
            }
            278 => {
                whilestat(ls, line);
            }
            259 => {
                luaX_next(ls);
                block(ls);
                check_match(
                    ls,
                    TK_END as ::core::ffi::c_int,
                    TK_DO as ::core::ffi::c_int,
                    line,
                );
            }
            264 => {
                forstat(ls, line);
            }
            273 => {
                repeatstat(ls, line);
            }
            265 => {
                funcstat(ls, line);
            }
            269 => {
                luaX_next(ls);
                if testnext(ls, TK_FUNCTION as ::core::ffi::c_int) != 0 {
                    localfunc(ls);
                } else {
                    localstat(ls);
                }
            }
            285 => {
                luaX_next(ls);
                labelstat(ls, str_checkname(ls), line);
            }
            274 => {
                luaX_next(ls);
                retstat(ls);
            }
            258 | 266 => {
                gotostat(ls, luaK_jump((*ls).fs as *mut FuncState));
            }
            _ => {
                exprstat(ls);
            }
        }
        debug_assert!(
            (*(*(*ls).fs).f).maxstacksize as ::core::ffi::c_int >= (*(*ls).fs).freereg as ::core::ffi::c_int
                && (*(*ls).fs).freereg as ::core::ffi::c_int >= (*(*ls).fs).nactvar as ::core::ffi::c_int
        );
        (*(*ls).fs).freereg = (*(*ls).fs).nactvar;
        (*(*ls).L).nCcalls = (*(*ls).L).nCcalls.wrapping_sub(1);
    }
}
unsafe extern "C" fn mainfunc(mut ls: *mut LexState, mut fs: *mut FuncState) {
    unsafe {
        let mut bl: BlockCnt = BlockCnt {
            previous: ::core::ptr::null_mut::<BlockCnt>(),
            firstlabel: 0,
            firstgoto: 0,
            nactvar: 0,
            upval: 0,
            isloop: 0,
        };
        let mut v: expdesc = expdesc {
            k: VVOID,
            u: ExpdescUnion {
                ind: ExpdescIndex { idx: 0, t: 0, vt: 0 },
            },
            t: 0,
            f: 0,
        };
        open_func(ls, fs, &raw mut bl);
        (*(*fs).f).is_vararg = 1 as lu_byte;
        init_exp(&raw mut v, VLOCAL, 0 as ::core::ffi::c_int);
        newupvalue(fs, (*ls).envn, &raw mut v);
        luaX_next(ls);
        statlist(ls);
        check(ls, TK_EOS as ::core::ffi::c_int);
        close_func(ls);
    }
}
#[no_mangle]
pub unsafe extern "C" fn luaY_parser(
    mut L: *mut lua_State,
    mut z: *mut ZIO,
    mut buff: *mut Mbuffer,
    mut dyd: *mut Dyndata,
    mut name: *const ::core::ffi::c_char,
    mut firstchar: ::core::ffi::c_int,
) -> *mut Closure {
    unsafe {
        let mut lexstate: LexState = LexState {
            current: 0,
            linenumber: 0,
            lastline: 0,
            t: Token {
                token: 0,
                seminfo: SemInfo { r: 0. },
            },
            lookahead: Token {
                token: 0,
                seminfo: SemInfo { r: 0. },
            },
            fs: ::core::ptr::null_mut::<FuncState>(),
            L: ::core::ptr::null_mut::<lua_State>(),
            z: ::core::ptr::null_mut::<ZIO>(),
            buff: ::core::ptr::null_mut::<Mbuffer>(),
            dyd: ::core::ptr::null_mut::<Dyndata>(),
            source: ::core::ptr::null_mut::<TString>(),
            envn: ::core::ptr::null_mut::<TString>(),
            decpoint: 0,
        };
        let mut funcstate: FuncState = FuncState {
            f: ::core::ptr::null_mut::<Proto>(),
            h: ::core::ptr::null_mut::<Table>(),
            prev: ::core::ptr::null_mut::<FuncState>(),
            ls: ::core::ptr::null_mut::<LexState>(),
            bl: ::core::ptr::null_mut::<BlockCnt>(),
            pc: 0,
            lasttarget: 0,
            jpc: 0,
            nk: 0,
            np: 0,
            firstlocal: 0,
            nlocvars: 0,
            nactvar: 0,
            nups: 0,
            freereg: 0,
        };
        let mut cl: *mut Closure = luaF_newLclosure(L, 1 as ::core::ffi::c_int);
        let mut io: *mut TValue = (*L).top as *mut TValue;
        (*io).value_.gc = cl as *mut GCObject;
        (*io).tt_ = 6 as ::core::ffi::c_int
            | (0 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int
            | (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int;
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
        (*cl).l.p = luaF_newproto(L) as *mut Proto;
        funcstate.f = (*cl).l.p as *mut Proto;
        (*funcstate.f).source = luaS_new(L, name);
        lexstate.buff = buff;
        lexstate.dyd = dyd as *mut Dyndata;
        (*dyd).label.n = 0 as ::core::ffi::c_int;
        (*dyd).gt.n = (*dyd).label.n;
        (*dyd).actvar.n = (*dyd).gt.n;
        luaX_setinput(L, &raw mut lexstate, z, (*funcstate.f).source, firstchar);
        mainfunc(&raw mut lexstate, &raw mut funcstate);
        debug_assert!(
            funcstate.prev.is_null()
                && funcstate.nups as ::core::ffi::c_int == 1 as ::core::ffi::c_int
                && lexstate.fs.is_null()
        );
        debug_assert!(
            (*dyd).actvar.n == 0 as ::core::ffi::c_int
                && (*dyd).gt.n == 0 as ::core::ffi::c_int
                && (*dyd).label.n == 0 as ::core::ffi::c_int
        );
        return cl;
    }
}
