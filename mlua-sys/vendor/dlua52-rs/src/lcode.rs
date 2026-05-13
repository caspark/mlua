use crate::ffi::c::abs;
use crate::ffi::lua_core::{
    luaC_barrier_, luaD_growstack, luaH_set, luaM_growaux_, luaO_arith, luaS_newlstr, luaV_equalobj_,
    luaX_syntaxerror,
};
use crate::ffi::lua_statics::luaP_opmodes;
pub use crate::ldo::{
    global_State, l_mem, lu_byte, lu_int32, lu_mem, lua_Alloc, lua_CFunction, lua_Debug, lua_Hook,
    lua_Number, lua_Reader, lua_State, lua_TValue, lua_longjmp, ptrdiff_t, size_t, stringtable, CClosure,
    CallInfo, CallInfoC, CallInfoLua, CallInfoUnion, Closure, Dyndata, DyndataActvar, GCObject, GCheader,
    Instruction, LClosure, L_Umaxalign, Labeldesc, Labellist, LocVar, Mbuffer, Node, OpCode, Proto, StkId,
    TKey, TKeyNodeKey, TString, TStringHeader, TValue, Table, Udata, UdataHeader, UpVal, UpValOpen,
    UpValUnion, Upvaldesc, Value, Vardesc, Zio, ZIO,
};
pub use crate::lparser::{
    expdesc, BlockCnt, ExpdescIndex, ExpdescUnion, FuncState, LexState, SemInfo, Token,
};
pub type OpMode = ::core::ffi::c_uint;
pub const iAx: OpMode = 3;
pub const iAsBx: OpMode = 2;
pub const iABx: OpMode = 1;
pub const iABC: OpMode = 0;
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
pub type OpArgMask = ::core::ffi::c_uint;
pub const OpArgK: OpArgMask = 3;
pub const OpArgR: OpArgMask = 2;
pub const OpArgU: OpArgMask = 1;
pub const OpArgN: OpArgMask = 0;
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
pub type UnOpr = ::core::ffi::c_uint;
pub const OPR_NOUNOPR: UnOpr = 3;
pub const OPR_LEN: UnOpr = 2;
pub const OPR_NOT: UnOpr = 1;
pub const OPR_MINUS: UnOpr = 0;
unsafe extern "C" fn isnumeral(mut e: *mut expdesc) -> ::core::ffi::c_int {
    unsafe {
        return ((*e).k as ::core::ffi::c_uint == VKNUM as ::core::ffi::c_int as ::core::ffi::c_uint
            && (*e).t == -(1 as ::core::ffi::c_int)
            && (*e).f == -(1 as ::core::ffi::c_int)) as ::core::ffi::c_int;
    }
}
#[no_mangle]
pub unsafe extern "C" fn luaK_nil(
    mut fs: *mut FuncState,
    mut from: ::core::ffi::c_int,
    mut n: ::core::ffi::c_int,
) {
    unsafe {
        let mut previous: *mut Instruction = ::core::ptr::null_mut::<Instruction>();
        let mut l: ::core::ffi::c_int = from + n - 1 as ::core::ffi::c_int;
        if (*fs).pc > (*fs).lasttarget {
            previous = (*(*fs).f)
                .code
                .offset(((*fs).pc - 1 as ::core::ffi::c_int) as isize)
                as *mut Instruction;
            if (*previous >> 0 as ::core::ffi::c_int
                & !(!(0 as ::core::ffi::c_int as Instruction) << 6 as ::core::ffi::c_int)
                    << 0 as ::core::ffi::c_int) as OpCode as ::core::ffi::c_uint
                == OP_LOADNIL as ::core::ffi::c_int as ::core::ffi::c_uint
            {
                let mut pfrom: ::core::ffi::c_int =
                    (*previous >> 0 as ::core::ffi::c_int + 6 as ::core::ffi::c_int
                        & !(!(0 as ::core::ffi::c_int as Instruction) << 8 as ::core::ffi::c_int)
                            << 0 as ::core::ffi::c_int) as ::core::ffi::c_int;
                let mut pl: ::core::ffi::c_int = pfrom
                    + (*previous
                        >> 0 as ::core::ffi::c_int
                            + 6 as ::core::ffi::c_int
                            + 8 as ::core::ffi::c_int
                            + 9 as ::core::ffi::c_int
                        & !(!(0 as ::core::ffi::c_int as Instruction) << 9 as ::core::ffi::c_int)
                            << 0 as ::core::ffi::c_int) as ::core::ffi::c_int;
                if pfrom <= from && from <= pl + 1 as ::core::ffi::c_int
                    || from <= pfrom && pfrom <= l + 1 as ::core::ffi::c_int
                {
                    if pfrom < from {
                        from = pfrom;
                    }
                    if pl > l {
                        l = pl;
                    }
                    *previous = *previous
                        & !(!(!(0 as ::core::ffi::c_int as Instruction) << 8 as ::core::ffi::c_int)
                            << 0 as ::core::ffi::c_int + 6 as ::core::ffi::c_int)
                        | (from as Instruction) << 0 as ::core::ffi::c_int + 6 as ::core::ffi::c_int
                            & !(!(0 as ::core::ffi::c_int as Instruction) << 8 as ::core::ffi::c_int)
                                << 0 as ::core::ffi::c_int + 6 as ::core::ffi::c_int;
                    *previous = *previous
                        & !(!(!(0 as ::core::ffi::c_int as Instruction) << 9 as ::core::ffi::c_int)
                            << 0 as ::core::ffi::c_int
                                + 6 as ::core::ffi::c_int
                                + 8 as ::core::ffi::c_int
                                + 9 as ::core::ffi::c_int)
                        | ((l - from) as Instruction)
                            << 0 as ::core::ffi::c_int
                                + 6 as ::core::ffi::c_int
                                + 8 as ::core::ffi::c_int
                                + 9 as ::core::ffi::c_int
                            & !(!(0 as ::core::ffi::c_int as Instruction) << 9 as ::core::ffi::c_int)
                                << 0 as ::core::ffi::c_int
                                    + 6 as ::core::ffi::c_int
                                    + 8 as ::core::ffi::c_int
                                    + 9 as ::core::ffi::c_int;
                    return;
                }
            }
        }
        luaK_codeABC(
            fs,
            OP_LOADNIL,
            from,
            n - 1 as ::core::ffi::c_int,
            0 as ::core::ffi::c_int,
        );
    }
}
#[no_mangle]
pub unsafe extern "C" fn luaK_jump(mut fs: *mut FuncState) -> ::core::ffi::c_int {
    unsafe {
        let mut jpc: ::core::ffi::c_int = (*fs).jpc;
        let mut j: ::core::ffi::c_int = 0;
        (*fs).jpc = -(1 as ::core::ffi::c_int);
        j = luaK_codeABx(
            fs,
            OP_JMP,
            0 as ::core::ffi::c_int,
            (-(1 as ::core::ffi::c_int)
                + (((1 as ::core::ffi::c_int) << 9 as ::core::ffi::c_int + 9 as ::core::ffi::c_int)
                    - 1 as ::core::ffi::c_int
                    >> 1 as ::core::ffi::c_int)) as ::core::ffi::c_uint,
        );
        luaK_concat(fs, &raw mut j, jpc);
        return j;
    }
}
#[no_mangle]
pub unsafe extern "C" fn luaK_ret(
    mut fs: *mut FuncState,
    mut first: ::core::ffi::c_int,
    mut nret: ::core::ffi::c_int,
) {
    unsafe {
        luaK_codeABC(
            fs,
            OP_RETURN,
            first,
            nret + 1 as ::core::ffi::c_int,
            0 as ::core::ffi::c_int,
        );
    }
}
unsafe extern "C" fn condjump(
    mut fs: *mut FuncState,
    mut op: OpCode,
    mut A: ::core::ffi::c_int,
    mut B: ::core::ffi::c_int,
    mut C: ::core::ffi::c_int,
) -> ::core::ffi::c_int {
    unsafe {
        luaK_codeABC(fs, op, A, B, C);
        return luaK_jump(fs);
    }
}
unsafe extern "C" fn fixjump(
    mut fs: *mut FuncState,
    mut pc: ::core::ffi::c_int,
    mut dest: ::core::ffi::c_int,
) {
    unsafe {
        let mut jmp: *mut Instruction = (*(*fs).f).code.offset(pc as isize) as *mut Instruction;
        let mut offset: ::core::ffi::c_int = dest - (pc + 1 as ::core::ffi::c_int);
        debug_assert!(dest != -(1 as ::core::ffi::c_int));
        if abs(offset)
            > ((1 as ::core::ffi::c_int) << 9 as ::core::ffi::c_int + 9 as ::core::ffi::c_int)
                - 1 as ::core::ffi::c_int
                >> 1 as ::core::ffi::c_int
        {
            luaX_syntaxerror(
                (*fs).ls as *mut LexState,
                b"control structure too long\0".as_ptr() as *const ::core::ffi::c_char,
            );
        }
        *jmp = *jmp
            & !(!(!(0 as ::core::ffi::c_int as Instruction)
                << 9 as ::core::ffi::c_int + 9 as ::core::ffi::c_int)
                << 0 as ::core::ffi::c_int + 6 as ::core::ffi::c_int + 8 as ::core::ffi::c_int)
            | ((offset
                + (((1 as ::core::ffi::c_int) << 9 as ::core::ffi::c_int + 9 as ::core::ffi::c_int)
                    - 1 as ::core::ffi::c_int
                    >> 1 as ::core::ffi::c_int)) as ::core::ffi::c_uint)
                << 0 as ::core::ffi::c_int + 6 as ::core::ffi::c_int + 8 as ::core::ffi::c_int
                & !(!(0 as ::core::ffi::c_int as Instruction)
                    << 9 as ::core::ffi::c_int + 9 as ::core::ffi::c_int)
                    << 0 as ::core::ffi::c_int + 6 as ::core::ffi::c_int + 8 as ::core::ffi::c_int;
    }
}
#[no_mangle]
pub unsafe extern "C" fn luaK_getlabel(mut fs: *mut FuncState) -> ::core::ffi::c_int {
    unsafe {
        (*fs).lasttarget = (*fs).pc;
        return (*fs).pc;
    }
}
unsafe extern "C" fn getjump(mut fs: *mut FuncState, mut pc: ::core::ffi::c_int) -> ::core::ffi::c_int {
    unsafe {
        let mut offset: ::core::ffi::c_int = (*(*(*fs).f).code.offset(pc as isize)
            >> 0 as ::core::ffi::c_int + 6 as ::core::ffi::c_int + 8 as ::core::ffi::c_int
            & !(!(0 as ::core::ffi::c_int as Instruction)
                << 9 as ::core::ffi::c_int + 9 as ::core::ffi::c_int)
                << 0 as ::core::ffi::c_int)
            as ::core::ffi::c_int
            - (((1 as ::core::ffi::c_int) << 9 as ::core::ffi::c_int + 9 as ::core::ffi::c_int)
                - 1 as ::core::ffi::c_int
                >> 1 as ::core::ffi::c_int);
        if offset == -(1 as ::core::ffi::c_int) {
            return -(1 as ::core::ffi::c_int);
        } else {
            return pc + 1 as ::core::ffi::c_int + offset;
        };
    }
}
unsafe extern "C" fn getjumpcontrol(mut fs: *mut FuncState, mut pc: ::core::ffi::c_int) -> *mut Instruction {
    unsafe {
        let mut pi: *mut Instruction = (*(*fs).f).code.offset(pc as isize) as *mut Instruction;
        if pc >= 1 as ::core::ffi::c_int
            && luaP_opmodes[(*pi.offset(-(1 as ::core::ffi::c_int as isize)) >> 0 as ::core::ffi::c_int
                & !(!(0 as ::core::ffi::c_int as Instruction) << 6 as ::core::ffi::c_int)
                    << 0 as ::core::ffi::c_int) as OpCode as usize] as ::core::ffi::c_int
                & (1 as ::core::ffi::c_int) << 7 as ::core::ffi::c_int
                != 0
        {
            return pi.offset(-(1 as ::core::ffi::c_int as isize));
        } else {
            return pi;
        };
    }
}
unsafe extern "C" fn need_value(mut fs: *mut FuncState, mut list: ::core::ffi::c_int) -> ::core::ffi::c_int {
    unsafe {
        while list != -(1 as ::core::ffi::c_int) {
            let mut i: Instruction = *getjumpcontrol(fs, list);
            if (i >> 0 as ::core::ffi::c_int
                & !(!(0 as ::core::ffi::c_int as Instruction) << 6 as ::core::ffi::c_int)
                    << 0 as ::core::ffi::c_int) as OpCode as ::core::ffi::c_uint
                != OP_TESTSET as ::core::ffi::c_int as ::core::ffi::c_uint
            {
                return 1 as ::core::ffi::c_int;
            }
            list = getjump(fs, list);
        }
        return 0 as ::core::ffi::c_int;
    }
}
unsafe extern "C" fn patchtestreg(
    mut fs: *mut FuncState,
    mut node: ::core::ffi::c_int,
    mut reg: ::core::ffi::c_int,
) -> ::core::ffi::c_int {
    unsafe {
        let mut i: *mut Instruction = getjumpcontrol(fs, node);
        if (*i >> 0 as ::core::ffi::c_int
            & !(!(0 as ::core::ffi::c_int as Instruction) << 6 as ::core::ffi::c_int)
                << 0 as ::core::ffi::c_int) as OpCode as ::core::ffi::c_uint
            != OP_TESTSET as ::core::ffi::c_int as ::core::ffi::c_uint
        {
            return 0 as ::core::ffi::c_int;
        }
        if reg != ((1 as ::core::ffi::c_int) << 8 as ::core::ffi::c_int) - 1 as ::core::ffi::c_int
            && reg
                != (*i
                    >> 0 as ::core::ffi::c_int
                        + 6 as ::core::ffi::c_int
                        + 8 as ::core::ffi::c_int
                        + 9 as ::core::ffi::c_int
                    & !(!(0 as ::core::ffi::c_int as Instruction) << 9 as ::core::ffi::c_int)
                        << 0 as ::core::ffi::c_int) as ::core::ffi::c_int
        {
            *i = *i
                & !(!(!(0 as ::core::ffi::c_int as Instruction) << 8 as ::core::ffi::c_int)
                    << 0 as ::core::ffi::c_int + 6 as ::core::ffi::c_int)
                | (reg as Instruction) << 0 as ::core::ffi::c_int + 6 as ::core::ffi::c_int
                    & !(!(0 as ::core::ffi::c_int as Instruction) << 8 as ::core::ffi::c_int)
                        << 0 as ::core::ffi::c_int + 6 as ::core::ffi::c_int;
        } else {
            *i = (OP_TEST as ::core::ffi::c_int as Instruction) << 0 as ::core::ffi::c_int
                | ((*i
                    >> 0 as ::core::ffi::c_int
                        + 6 as ::core::ffi::c_int
                        + 8 as ::core::ffi::c_int
                        + 9 as ::core::ffi::c_int
                    & !(!(0 as ::core::ffi::c_int as Instruction) << 9 as ::core::ffi::c_int)
                        << 0 as ::core::ffi::c_int) as ::core::ffi::c_int as Instruction)
                    << 0 as ::core::ffi::c_int + 6 as ::core::ffi::c_int
                | (0 as ::core::ffi::c_int as Instruction)
                    << 0 as ::core::ffi::c_int
                        + 6 as ::core::ffi::c_int
                        + 8 as ::core::ffi::c_int
                        + 9 as ::core::ffi::c_int
                | ((*i >> 0 as ::core::ffi::c_int + 6 as ::core::ffi::c_int + 8 as ::core::ffi::c_int
                    & !(!(0 as ::core::ffi::c_int as Instruction) << 9 as ::core::ffi::c_int)
                        << 0 as ::core::ffi::c_int) as ::core::ffi::c_int as Instruction)
                    << 0 as ::core::ffi::c_int + 6 as ::core::ffi::c_int + 8 as ::core::ffi::c_int;
        }
        return 1 as ::core::ffi::c_int;
    }
}
unsafe extern "C" fn removevalues(mut fs: *mut FuncState, mut list: ::core::ffi::c_int) {
    unsafe {
        while list != -(1 as ::core::ffi::c_int) {
            patchtestreg(
                fs,
                list,
                ((1 as ::core::ffi::c_int) << 8 as ::core::ffi::c_int) - 1 as ::core::ffi::c_int,
            );
            list = getjump(fs, list);
        }
    }
}
unsafe extern "C" fn patchlistaux(
    mut fs: *mut FuncState,
    mut list: ::core::ffi::c_int,
    mut vtarget: ::core::ffi::c_int,
    mut reg: ::core::ffi::c_int,
    mut dtarget: ::core::ffi::c_int,
) {
    unsafe {
        while list != -(1 as ::core::ffi::c_int) {
            let mut next: ::core::ffi::c_int = getjump(fs, list);
            if patchtestreg(fs, list, reg) != 0 {
                fixjump(fs, list, vtarget);
            } else {
                fixjump(fs, list, dtarget);
            }
            list = next;
        }
    }
}
unsafe extern "C" fn dischargejpc(mut fs: *mut FuncState) {
    unsafe {
        patchlistaux(
            fs,
            (*fs).jpc,
            (*fs).pc,
            ((1 as ::core::ffi::c_int) << 8 as ::core::ffi::c_int) - 1 as ::core::ffi::c_int,
            (*fs).pc,
        );
        (*fs).jpc = -(1 as ::core::ffi::c_int);
    }
}
#[no_mangle]
pub unsafe extern "C" fn luaK_patchlist(
    mut fs: *mut FuncState,
    mut list: ::core::ffi::c_int,
    mut target: ::core::ffi::c_int,
) {
    unsafe {
        if target == (*fs).pc {
            luaK_patchtohere(fs, list);
        } else {
            debug_assert!(target < (*fs).pc);
            patchlistaux(
                fs,
                list,
                target,
                ((1 as ::core::ffi::c_int) << 8 as ::core::ffi::c_int) - 1 as ::core::ffi::c_int,
                target,
            );
        };
    }
}
#[no_mangle]
pub unsafe extern "C" fn luaK_patchclose(
    mut fs: *mut FuncState,
    mut list: ::core::ffi::c_int,
    mut level: ::core::ffi::c_int,
) {
    unsafe {
        level += 1;
        while list != -(1 as ::core::ffi::c_int) {
            let mut next: ::core::ffi::c_int = getjump(fs, list);
            debug_assert!(
                (*(*(*fs).f).code.offset(list as isize) >> 0 as ::core::ffi::c_int
                    & !(!(0 as ::core::ffi::c_int as Instruction) << 6 as ::core::ffi::c_int)
                        << 0 as ::core::ffi::c_int) as OpCode as ::core::ffi::c_uint
                    == OP_JMP as ::core::ffi::c_int as ::core::ffi::c_uint
                    && ((*(*(*fs).f).code.offset(list as isize)
                        >> 0 as ::core::ffi::c_int + 6 as ::core::ffi::c_int
                        & !(!(0 as ::core::ffi::c_int as Instruction) << 8 as ::core::ffi::c_int)
                            << 0 as ::core::ffi::c_int) as ::core::ffi::c_int
                        == 0 as ::core::ffi::c_int
                        || (*(*(*fs).f).code.offset(list as isize)
                            >> 0 as ::core::ffi::c_int + 6 as ::core::ffi::c_int
                            & !(!(0 as ::core::ffi::c_int as Instruction) << 8 as ::core::ffi::c_int)
                                << 0 as ::core::ffi::c_int) as ::core::ffi::c_int
                            >= level)
            );
            *(*(*fs).f).code.offset(list as isize) = *(*(*fs).f).code.offset(list as isize)
                & !(!(!(0 as ::core::ffi::c_int as Instruction) << 8 as ::core::ffi::c_int)
                    << 0 as ::core::ffi::c_int + 6 as ::core::ffi::c_int)
                | (level as Instruction) << 0 as ::core::ffi::c_int + 6 as ::core::ffi::c_int
                    & !(!(0 as ::core::ffi::c_int as Instruction) << 8 as ::core::ffi::c_int)
                        << 0 as ::core::ffi::c_int + 6 as ::core::ffi::c_int;
            list = next;
        }
    }
}
#[no_mangle]
pub unsafe extern "C" fn luaK_patchtohere(mut fs: *mut FuncState, mut list: ::core::ffi::c_int) {
    unsafe {
        luaK_getlabel(fs);
        luaK_concat(fs, &raw mut (*fs).jpc, list);
    }
}
#[no_mangle]
pub unsafe extern "C" fn luaK_concat(
    mut fs: *mut FuncState,
    mut l1: *mut ::core::ffi::c_int,
    mut l2: ::core::ffi::c_int,
) {
    unsafe {
        if l2 == -(1 as ::core::ffi::c_int) {
            return;
        } else if *l1 == -(1 as ::core::ffi::c_int) {
            *l1 = l2;
        } else {
            let mut list: ::core::ffi::c_int = *l1;
            let mut next: ::core::ffi::c_int = 0;
            loop {
                next = getjump(fs, list);
                if !(next != -(1 as ::core::ffi::c_int)) {
                    break;
                }
                list = next;
            }
            fixjump(fs, list, l2);
        };
    }
}
unsafe extern "C" fn luaK_code(mut fs: *mut FuncState, mut i: Instruction) -> ::core::ffi::c_int {
    unsafe {
        let mut f: *mut Proto = (*fs).f;
        dischargejpc(fs);
        if (*fs).pc + 1 as ::core::ffi::c_int > (*f).sizecode {
            (*f).code = luaM_growaux_(
                (*(*fs).ls).L as *mut lua_State,
                (*f).code as *mut ::core::ffi::c_void,
                &raw mut (*f).sizecode,
                ::core::mem::size_of::<Instruction>() as size_t,
                2147483647 as ::core::ffi::c_int - 2 as ::core::ffi::c_int,
                b"opcodes\0".as_ptr() as *const ::core::ffi::c_char,
            ) as *mut Instruction;
        }
        *(*f).code.offset((*fs).pc as isize) = i;
        if (*fs).pc + 1 as ::core::ffi::c_int > (*f).sizelineinfo {
            (*f).lineinfo = luaM_growaux_(
                (*(*fs).ls).L as *mut lua_State,
                (*f).lineinfo as *mut ::core::ffi::c_void,
                &raw mut (*f).sizelineinfo,
                ::core::mem::size_of::<::core::ffi::c_int>() as size_t,
                2147483647 as ::core::ffi::c_int - 2 as ::core::ffi::c_int,
                b"opcodes\0".as_ptr() as *const ::core::ffi::c_char,
            ) as *mut ::core::ffi::c_int;
        }
        *(*f).lineinfo.offset((*fs).pc as isize) = (*(*fs).ls).lastline;
        let c2rust_fresh0 = (*fs).pc;
        (*fs).pc = (*fs).pc + 1;
        return c2rust_fresh0;
    }
}
#[no_mangle]
pub unsafe extern "C" fn luaK_codeABC(
    mut fs: *mut FuncState,
    mut o: OpCode,
    mut a: ::core::ffi::c_int,
    mut b: ::core::ffi::c_int,
    mut c: ::core::ffi::c_int,
) -> ::core::ffi::c_int {
    unsafe {
        debug_assert!(
            (luaP_opmodes[o as usize] as ::core::ffi::c_int & 3 as ::core::ffi::c_int) as OpMode
                as ::core::ffi::c_uint
                == iABC as ::core::ffi::c_int as ::core::ffi::c_uint
        );
        debug_assert!(
            (luaP_opmodes[o as usize] as ::core::ffi::c_int >> 4 as ::core::ffi::c_int
                & 3 as ::core::ffi::c_int) as OpArgMask as ::core::ffi::c_uint
                != OpArgN as ::core::ffi::c_int as ::core::ffi::c_uint
                || b == 0 as ::core::ffi::c_int
        );
        debug_assert!(
            (luaP_opmodes[o as usize] as ::core::ffi::c_int >> 2 as ::core::ffi::c_int
                & 3 as ::core::ffi::c_int) as OpArgMask as ::core::ffi::c_uint
                != OpArgN as ::core::ffi::c_int as ::core::ffi::c_uint
                || c == 0 as ::core::ffi::c_int
        );
        debug_assert!(
            a <= ((1 as ::core::ffi::c_int) << 8 as ::core::ffi::c_int) - 1 as ::core::ffi::c_int
                && b <= ((1 as ::core::ffi::c_int) << 9 as ::core::ffi::c_int) - 1 as ::core::ffi::c_int
                && c <= ((1 as ::core::ffi::c_int) << 9 as ::core::ffi::c_int) - 1 as ::core::ffi::c_int
        );
        return luaK_code(
            fs,
            (o as Instruction) << 0 as ::core::ffi::c_int
                | (a as Instruction) << 0 as ::core::ffi::c_int + 6 as ::core::ffi::c_int
                | (b as Instruction)
                    << 0 as ::core::ffi::c_int
                        + 6 as ::core::ffi::c_int
                        + 8 as ::core::ffi::c_int
                        + 9 as ::core::ffi::c_int
                | (c as Instruction)
                    << 0 as ::core::ffi::c_int + 6 as ::core::ffi::c_int + 8 as ::core::ffi::c_int,
        );
    }
}
#[no_mangle]
pub unsafe extern "C" fn luaK_codeABx(
    mut fs: *mut FuncState,
    mut o: OpCode,
    mut a: ::core::ffi::c_int,
    mut bc: ::core::ffi::c_uint,
) -> ::core::ffi::c_int {
    unsafe {
        debug_assert!(
            (luaP_opmodes[o as usize] as ::core::ffi::c_int & 3 as ::core::ffi::c_int) as OpMode
                as ::core::ffi::c_uint
                == iABx as ::core::ffi::c_int as ::core::ffi::c_uint
                || (luaP_opmodes[o as usize] as ::core::ffi::c_int & 3 as ::core::ffi::c_int) as OpMode
                    as ::core::ffi::c_uint
                    == iAsBx as ::core::ffi::c_int as ::core::ffi::c_uint
        );
        debug_assert!(
            (luaP_opmodes[o as usize] as ::core::ffi::c_int >> 2 as ::core::ffi::c_int
                & 3 as ::core::ffi::c_int) as OpArgMask as ::core::ffi::c_uint
                == OpArgN as ::core::ffi::c_int as ::core::ffi::c_uint
        );
        debug_assert!(
            a <= ((1 as ::core::ffi::c_int) << 8 as ::core::ffi::c_int) - 1 as ::core::ffi::c_int
                && bc
                    <= (((1 as ::core::ffi::c_int) << 9 as ::core::ffi::c_int + 9 as ::core::ffi::c_int)
                        - 1 as ::core::ffi::c_int) as ::core::ffi::c_uint
        );
        return luaK_code(
            fs,
            (o as Instruction) << 0 as ::core::ffi::c_int
                | (a as Instruction) << 0 as ::core::ffi::c_int + 6 as ::core::ffi::c_int
                | bc << 0 as ::core::ffi::c_int + 6 as ::core::ffi::c_int + 8 as ::core::ffi::c_int,
        );
    }
}
unsafe extern "C" fn codeextraarg(mut fs: *mut FuncState, mut a: ::core::ffi::c_int) -> ::core::ffi::c_int {
    unsafe {
        debug_assert!(
            a <= ((1 as ::core::ffi::c_int)
                << 9 as ::core::ffi::c_int + 9 as ::core::ffi::c_int + 8 as ::core::ffi::c_int)
                - 1 as ::core::ffi::c_int
        );
        return luaK_code(
            fs,
            (OP_EXTRAARG as ::core::ffi::c_int as Instruction) << 0 as ::core::ffi::c_int
                | (a as Instruction) << 0 as ::core::ffi::c_int + 6 as ::core::ffi::c_int,
        );
    }
}
#[no_mangle]
pub unsafe extern "C" fn luaK_codek(
    mut fs: *mut FuncState,
    mut reg: ::core::ffi::c_int,
    mut k: ::core::ffi::c_int,
) -> ::core::ffi::c_int {
    unsafe {
        if k <= ((1 as ::core::ffi::c_int) << 9 as ::core::ffi::c_int + 9 as ::core::ffi::c_int)
            - 1 as ::core::ffi::c_int
        {
            return luaK_codeABx(fs, OP_LOADK, reg, k as ::core::ffi::c_uint);
        } else {
            let mut p: ::core::ffi::c_int = luaK_codeABx(fs, OP_LOADKX, reg, 0 as ::core::ffi::c_uint);
            codeextraarg(fs, k);
            return p;
        };
    }
}
#[no_mangle]
pub unsafe extern "C" fn luaK_checkstack(mut fs: *mut FuncState, mut n: ::core::ffi::c_int) {
    unsafe {
        let mut newstack: ::core::ffi::c_int = (*fs).freereg as ::core::ffi::c_int + n;
        if newstack > (*(*fs).f).maxstacksize as ::core::ffi::c_int {
            if newstack >= 250 as ::core::ffi::c_int {
                luaX_syntaxerror(
                    (*fs).ls as *mut LexState,
                    b"function or expression too complex\0".as_ptr() as *const ::core::ffi::c_char,
                );
            }
            (*(*fs).f).maxstacksize = newstack as lu_byte;
        }
    }
}
#[no_mangle]
pub unsafe extern "C" fn luaK_reserveregs(mut fs: *mut FuncState, mut n: ::core::ffi::c_int) {
    unsafe {
        luaK_checkstack(fs, n);
        (*fs).freereg = ((*fs).freereg as ::core::ffi::c_int + n) as lu_byte;
    }
}
unsafe extern "C" fn freereg(mut fs: *mut FuncState, mut reg: ::core::ffi::c_int) {
    unsafe {
        if reg & (1 as ::core::ffi::c_int) << 9 as ::core::ffi::c_int - 1 as ::core::ffi::c_int == 0
            && reg >= (*fs).nactvar as ::core::ffi::c_int
        {
            (*fs).freereg = (*fs).freereg.wrapping_sub(1);
            debug_assert!(reg == (*fs).freereg as ::core::ffi::c_int);
        }
    }
}
unsafe extern "C" fn freeexp(mut fs: *mut FuncState, mut e: *mut expdesc) {
    unsafe {
        if (*e).k as ::core::ffi::c_uint == VNONRELOC as ::core::ffi::c_int as ::core::ffi::c_uint {
            freereg(fs, (*e).u.info);
        }
    }
}
unsafe extern "C" fn addk(
    mut fs: *mut FuncState,
    mut key: *mut TValue,
    mut v: *mut TValue,
) -> ::core::ffi::c_int {
    unsafe {
        let mut L: *mut lua_State = (*(*fs).ls).L as *mut lua_State;
        let mut idx: *mut TValue = luaH_set(L, (*fs).h, key);
        let mut f: *mut Proto = (*fs).f;
        let mut k: ::core::ffi::c_int = 0;
        let mut oldsize: ::core::ffi::c_int = 0;
        if (*idx).tt_ == 3 as ::core::ffi::c_int {
            debug_assert!((*idx).tt_ == 3 as ::core::ffi::c_int);
            let mut n: lua_Number = (*idx).value_.n;
            k = n as ::core::ffi::c_int;
            if (*(*f).k.offset(k as isize)).tt_ == (*v).tt_
                && luaV_equalobj_(
                    ::core::ptr::null_mut::<lua_State>(),
                    (*f).k.offset(k as isize) as *mut TValue,
                    v,
                ) != 0
            {
                return k;
            }
        }
        oldsize = (*f).sizek;
        k = (*fs).nk;
        let mut io: *mut TValue = idx;
        (*io).value_.n = k as lua_Number;
        (*io).tt_ = 3 as ::core::ffi::c_int;
        if k + 1 as ::core::ffi::c_int > (*f).sizek {
            (*f).k = luaM_growaux_(
                L,
                (*f).k as *mut ::core::ffi::c_void,
                &raw mut (*f).sizek,
                ::core::mem::size_of::<TValue>() as size_t,
                ((1 as ::core::ffi::c_int)
                    << 9 as ::core::ffi::c_int + 9 as ::core::ffi::c_int + 8 as ::core::ffi::c_int)
                    - 1 as ::core::ffi::c_int,
                b"constants\0".as_ptr() as *const ::core::ffi::c_char,
            ) as *mut TValue;
        }
        while oldsize < (*f).sizek {
            let c2rust_fresh1 = oldsize;
            oldsize = oldsize + 1;
            (*(*f).k.offset(c2rust_fresh1 as isize)).tt_ = 0 as ::core::ffi::c_int;
        }
        let mut io2: *const TValue = v;
        let mut io1: *mut TValue = (*f).k.offset(k as isize) as *mut TValue;
        (*io1).value_ = (*io2).value_;
        (*io1).tt_ = (*io2).tt_;
        if !((*io1).tt_ & (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int == 0 || {
            debug_assert!((*io1).tt_ & (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int != 0);
            (*io1).tt_ & 0x3f as ::core::ffi::c_int == (*(*io1).value_.gc).gch.tt as ::core::ffi::c_int && {
                debug_assert!((*io1).tt_ & (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int != 0);
                ((*(*io1).value_.gc).gch.marked as ::core::ffi::c_int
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
        (*fs).nk += 1;
        if (*v).tt_ & (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int != 0
            && {
                debug_assert!((*v).tt_ & (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int != 0);
                (*(*v).value_.gc).gch.marked as ::core::ffi::c_int
                    & ((1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int
                        | (1 as ::core::ffi::c_int) << 1 as ::core::ffi::c_int)
                    != 0
            }
            && (*(f as *mut GCObject)).gch.marked as ::core::ffi::c_int
                & (1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int
                != 0
        {
            debug_assert!((*v).tt_ & (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int != 0);
            luaC_barrier_(L, f as *mut GCObject, (*v).value_.gc);
        }
        return k;
    }
}
#[no_mangle]
pub unsafe extern "C" fn luaK_stringK(mut fs: *mut FuncState, mut s: *mut TString) -> ::core::ffi::c_int {
    unsafe {
        let mut o: TValue = lua_TValue {
            value_: Value {
                gc: ::core::ptr::null_mut::<GCObject>(),
            },
            tt_: 0,
        };
        let mut io: *mut TValue = &raw mut o;
        let mut x_: *mut TString = s;
        (*io).value_.gc = x_ as *mut GCObject;
        (*io).tt_ = (*x_).tsv.tt as ::core::ffi::c_int | (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int;
        if !((*io).tt_ & (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int == 0 || {
            debug_assert!((*io).tt_ & (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int != 0);
            (*io).tt_ & 0x3f as ::core::ffi::c_int == (*(*io).value_.gc).gch.tt as ::core::ffi::c_int && {
                debug_assert!((*io).tt_ & (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int != 0);
                ((*(*io).value_.gc).gch.marked as ::core::ffi::c_int
                    ^ ((1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int
                        | (1 as ::core::ffi::c_int) << 1 as ::core::ffi::c_int))
                    & ((*(*(*(*fs).ls).L).l_G).currentwhite as ::core::ffi::c_int
                        ^ ((1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int
                            | (1 as ::core::ffi::c_int) << 1 as ::core::ffi::c_int))
                    != 0
            }
        }) {
            debug_assert!(0 as ::core::ffi::c_int != 0);
        }
        return addk(fs, &raw mut o, &raw mut o);
    }
}
#[no_mangle]
pub unsafe extern "C" fn luaK_numberK(mut fs: *mut FuncState, mut r: lua_Number) -> ::core::ffi::c_int {
    unsafe {
        let mut n: ::core::ffi::c_int = 0;
        let mut L: *mut lua_State = (*(*fs).ls).L as *mut lua_State;
        let mut o: TValue = lua_TValue {
            value_: Value {
                gc: ::core::ptr::null_mut::<GCObject>(),
            },
            tt_: 0,
        };
        let mut io: *mut TValue = &raw mut o;
        (*io).value_.n = r;
        (*io).tt_ = 3 as ::core::ffi::c_int;
        if r == 0 as ::core::ffi::c_int as lua_Number || !(r == r) {
            let mut io_0: *mut TValue = (*L).top as *mut TValue;
            let mut x_: *mut TString = luaS_newlstr(
                L,
                &raw mut r as *mut ::core::ffi::c_char,
                ::core::mem::size_of::<lua_Number>() as size_t,
            );
            (*io_0).value_.gc = x_ as *mut GCObject;
            (*io_0).tt_ =
                (*x_).tsv.tt as ::core::ffi::c_int | (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int;
            if !((*io_0).tt_ & (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int == 0 || {
                debug_assert!((*io_0).tt_ & (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int != 0);
                (*io_0).tt_ & 0x3f as ::core::ffi::c_int == (*(*io_0).value_.gc).gch.tt as ::core::ffi::c_int
                    && {
                        debug_assert!(
                            (*io_0).tt_ & (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int != 0
                        );
                        ((*(*io_0).value_.gc).gch.marked as ::core::ffi::c_int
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
            n = addk(
                fs,
                (*L).top.offset(-(1 as ::core::ffi::c_int as isize)),
                &raw mut o,
            );
            (*L).top = (*L).top.offset(-1);
        } else {
            n = addk(fs, &raw mut o, &raw mut o);
        }
        return n;
    }
}
unsafe extern "C" fn boolK(mut fs: *mut FuncState, mut b: ::core::ffi::c_int) -> ::core::ffi::c_int {
    unsafe {
        let mut o: TValue = lua_TValue {
            value_: Value {
                gc: ::core::ptr::null_mut::<GCObject>(),
            },
            tt_: 0,
        };
        let mut io: *mut TValue = &raw mut o;
        (*io).value_.b = b;
        (*io).tt_ = 1 as ::core::ffi::c_int;
        return addk(fs, &raw mut o, &raw mut o);
    }
}
unsafe extern "C" fn nilK(mut fs: *mut FuncState) -> ::core::ffi::c_int {
    unsafe {
        let mut k: TValue = lua_TValue {
            value_: Value {
                gc: ::core::ptr::null_mut::<GCObject>(),
            },
            tt_: 0,
        };
        let mut v: TValue = lua_TValue {
            value_: Value {
                gc: ::core::ptr::null_mut::<GCObject>(),
            },
            tt_: 0,
        };
        v.tt_ = 0 as ::core::ffi::c_int;
        let mut io: *mut TValue = &raw mut k;
        (*io).value_.gc = (*fs).h as *mut GCObject;
        (*io).tt_ = 5 as ::core::ffi::c_int | (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int;
        if !((*io).tt_ & (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int == 0 || {
            debug_assert!((*io).tt_ & (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int != 0);
            (*io).tt_ & 0x3f as ::core::ffi::c_int == (*(*io).value_.gc).gch.tt as ::core::ffi::c_int && {
                debug_assert!((*io).tt_ & (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int != 0);
                ((*(*io).value_.gc).gch.marked as ::core::ffi::c_int
                    ^ ((1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int
                        | (1 as ::core::ffi::c_int) << 1 as ::core::ffi::c_int))
                    & ((*(*(*(*fs).ls).L).l_G).currentwhite as ::core::ffi::c_int
                        ^ ((1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int
                            | (1 as ::core::ffi::c_int) << 1 as ::core::ffi::c_int))
                    != 0
            }
        }) {
            debug_assert!(0 as ::core::ffi::c_int != 0);
        }
        return addk(fs, &raw mut k, &raw mut v);
    }
}
#[no_mangle]
pub unsafe extern "C" fn luaK_setreturns(
    mut fs: *mut FuncState,
    mut e: *mut expdesc,
    mut nresults: ::core::ffi::c_int,
) {
    unsafe {
        if (*e).k as ::core::ffi::c_uint == VCALL as ::core::ffi::c_int as ::core::ffi::c_uint {
            *(*(*fs).f).code.offset((*e).u.info as isize) = *(*(*fs).f).code.offset((*e).u.info as isize)
                & !(!(!(0 as ::core::ffi::c_int as Instruction) << 9 as ::core::ffi::c_int)
                    << 0 as ::core::ffi::c_int + 6 as ::core::ffi::c_int + 8 as ::core::ffi::c_int)
                | ((nresults + 1 as ::core::ffi::c_int) as Instruction)
                    << 0 as ::core::ffi::c_int + 6 as ::core::ffi::c_int + 8 as ::core::ffi::c_int
                    & !(!(0 as ::core::ffi::c_int as Instruction) << 9 as ::core::ffi::c_int)
                        << 0 as ::core::ffi::c_int + 6 as ::core::ffi::c_int + 8 as ::core::ffi::c_int;
        } else if (*e).k as ::core::ffi::c_uint == VVARARG as ::core::ffi::c_int as ::core::ffi::c_uint {
            *(*(*fs).f).code.offset((*e).u.info as isize) = *(*(*fs).f).code.offset((*e).u.info as isize)
                & !(!(!(0 as ::core::ffi::c_int as Instruction) << 9 as ::core::ffi::c_int)
                    << 0 as ::core::ffi::c_int
                        + 6 as ::core::ffi::c_int
                        + 8 as ::core::ffi::c_int
                        + 9 as ::core::ffi::c_int)
                | ((nresults + 1 as ::core::ffi::c_int) as Instruction)
                    << 0 as ::core::ffi::c_int
                        + 6 as ::core::ffi::c_int
                        + 8 as ::core::ffi::c_int
                        + 9 as ::core::ffi::c_int
                    & !(!(0 as ::core::ffi::c_int as Instruction) << 9 as ::core::ffi::c_int)
                        << 0 as ::core::ffi::c_int
                            + 6 as ::core::ffi::c_int
                            + 8 as ::core::ffi::c_int
                            + 9 as ::core::ffi::c_int;
            *(*(*fs).f).code.offset((*e).u.info as isize) = *(*(*fs).f).code.offset((*e).u.info as isize)
                & !(!(!(0 as ::core::ffi::c_int as Instruction) << 8 as ::core::ffi::c_int)
                    << 0 as ::core::ffi::c_int + 6 as ::core::ffi::c_int)
                | ((*fs).freereg as Instruction) << 0 as ::core::ffi::c_int + 6 as ::core::ffi::c_int
                    & !(!(0 as ::core::ffi::c_int as Instruction) << 8 as ::core::ffi::c_int)
                        << 0 as ::core::ffi::c_int + 6 as ::core::ffi::c_int;
            luaK_reserveregs(fs, 1 as ::core::ffi::c_int);
        }
    }
}
#[no_mangle]
pub unsafe extern "C" fn luaK_setoneret(mut fs: *mut FuncState, mut e: *mut expdesc) {
    unsafe {
        if (*e).k as ::core::ffi::c_uint == VCALL as ::core::ffi::c_int as ::core::ffi::c_uint {
            (*e).k = VNONRELOC;
            (*e).u.info = (*(*(*fs).f).code.offset((*e).u.info as isize)
                >> 0 as ::core::ffi::c_int + 6 as ::core::ffi::c_int
                & !(!(0 as ::core::ffi::c_int as Instruction) << 8 as ::core::ffi::c_int)
                    << 0 as ::core::ffi::c_int) as ::core::ffi::c_int;
        } else if (*e).k as ::core::ffi::c_uint == VVARARG as ::core::ffi::c_int as ::core::ffi::c_uint {
            *(*(*fs).f).code.offset((*e).u.info as isize) = *(*(*fs).f).code.offset((*e).u.info as isize)
                & !(!(!(0 as ::core::ffi::c_int as Instruction) << 9 as ::core::ffi::c_int)
                    << 0 as ::core::ffi::c_int
                        + 6 as ::core::ffi::c_int
                        + 8 as ::core::ffi::c_int
                        + 9 as ::core::ffi::c_int)
                | (2 as ::core::ffi::c_int as Instruction)
                    << 0 as ::core::ffi::c_int
                        + 6 as ::core::ffi::c_int
                        + 8 as ::core::ffi::c_int
                        + 9 as ::core::ffi::c_int
                    & !(!(0 as ::core::ffi::c_int as Instruction) << 9 as ::core::ffi::c_int)
                        << 0 as ::core::ffi::c_int
                            + 6 as ::core::ffi::c_int
                            + 8 as ::core::ffi::c_int
                            + 9 as ::core::ffi::c_int;
            (*e).k = VRELOCABLE;
        }
    }
}
#[no_mangle]
pub unsafe extern "C" fn luaK_dischargevars(mut fs: *mut FuncState, mut e: *mut expdesc) {
    unsafe {
        match (*e).k as ::core::ffi::c_uint {
            7 => {
                (*e).k = VNONRELOC;
            }
            8 => {
                (*e).u.info = luaK_codeABC(
                    fs,
                    OP_GETUPVAL,
                    0 as ::core::ffi::c_int,
                    (*e).u.info,
                    0 as ::core::ffi::c_int,
                );
                (*e).k = VRELOCABLE;
            }
            9 => {
                let mut op: OpCode = OP_GETTABUP;
                freereg(fs, (*e).u.ind.idx as ::core::ffi::c_int);
                if (*e).u.ind.vt as ::core::ffi::c_int == VLOCAL as ::core::ffi::c_int {
                    freereg(fs, (*e).u.ind.t as ::core::ffi::c_int);
                    op = OP_GETTABLE;
                }
                (*e).u.info = luaK_codeABC(
                    fs,
                    op,
                    0 as ::core::ffi::c_int,
                    (*e).u.ind.t as ::core::ffi::c_int,
                    (*e).u.ind.idx as ::core::ffi::c_int,
                );
                (*e).k = VRELOCABLE;
            }
            13 | 12 => {
                luaK_setoneret(fs, e);
            }
            _ => {}
        };
    }
}
unsafe extern "C" fn code_label(
    mut fs: *mut FuncState,
    mut A: ::core::ffi::c_int,
    mut b: ::core::ffi::c_int,
    mut jump: ::core::ffi::c_int,
) -> ::core::ffi::c_int {
    unsafe {
        luaK_getlabel(fs);
        return luaK_codeABC(fs, OP_LOADBOOL, A, b, jump);
    }
}
unsafe extern "C" fn discharge2reg(mut fs: *mut FuncState, mut e: *mut expdesc, mut reg: ::core::ffi::c_int) {
    unsafe {
        luaK_dischargevars(fs, e);
        match (*e).k as ::core::ffi::c_uint {
            1 => {
                luaK_nil(fs, reg, 1 as ::core::ffi::c_int);
            }
            3 | 2 => {
                luaK_codeABC(
                    fs,
                    OP_LOADBOOL,
                    reg,
                    ((*e).k as ::core::ffi::c_uint == VTRUE as ::core::ffi::c_int as ::core::ffi::c_uint)
                        as ::core::ffi::c_int,
                    0 as ::core::ffi::c_int,
                );
            }
            4 => {
                luaK_codek(fs, reg, (*e).u.info);
            }
            5 => {
                luaK_codek(fs, reg, luaK_numberK(fs, (*e).u.nval));
            }
            11 => {
                let mut pc: *mut Instruction =
                    (*(*fs).f).code.offset((*e).u.info as isize) as *mut Instruction;
                *pc = *pc
                    & !(!(!(0 as ::core::ffi::c_int as Instruction) << 8 as ::core::ffi::c_int)
                        << 0 as ::core::ffi::c_int + 6 as ::core::ffi::c_int)
                    | (reg as Instruction) << 0 as ::core::ffi::c_int + 6 as ::core::ffi::c_int
                        & !(!(0 as ::core::ffi::c_int as Instruction) << 8 as ::core::ffi::c_int)
                            << 0 as ::core::ffi::c_int + 6 as ::core::ffi::c_int;
            }
            6 => {
                if reg != (*e).u.info {
                    luaK_codeABC(fs, OP_MOVE, reg, (*e).u.info, 0 as ::core::ffi::c_int);
                }
            }
            _ => {
                debug_assert!(
                    (*e).k as ::core::ffi::c_uint == VVOID as ::core::ffi::c_int as ::core::ffi::c_uint
                        || (*e).k as ::core::ffi::c_uint == VJMP as ::core::ffi::c_int as ::core::ffi::c_uint
                );
                return;
            }
        }
        (*e).u.info = reg;
        (*e).k = VNONRELOC;
    }
}
unsafe extern "C" fn discharge2anyreg(mut fs: *mut FuncState, mut e: *mut expdesc) {
    unsafe {
        if (*e).k as ::core::ffi::c_uint != VNONRELOC as ::core::ffi::c_int as ::core::ffi::c_uint {
            luaK_reserveregs(fs, 1 as ::core::ffi::c_int);
            discharge2reg(
                fs,
                e,
                (*fs).freereg as ::core::ffi::c_int - 1 as ::core::ffi::c_int,
            );
        }
    }
}
unsafe extern "C" fn exp2reg(mut fs: *mut FuncState, mut e: *mut expdesc, mut reg: ::core::ffi::c_int) {
    unsafe {
        discharge2reg(fs, e, reg);
        if (*e).k as ::core::ffi::c_uint == VJMP as ::core::ffi::c_int as ::core::ffi::c_uint {
            luaK_concat(fs, &raw mut (*e).t, (*e).u.info);
        }
        if (*e).t != (*e).f {
            let mut final_0: ::core::ffi::c_int = 0;
            let mut p_f: ::core::ffi::c_int = -(1 as ::core::ffi::c_int);
            let mut p_t: ::core::ffi::c_int = -(1 as ::core::ffi::c_int);
            if need_value(fs, (*e).t) != 0 || need_value(fs, (*e).f) != 0 {
                let mut fj: ::core::ffi::c_int =
                    if (*e).k as ::core::ffi::c_uint == VJMP as ::core::ffi::c_int as ::core::ffi::c_uint {
                        -(1 as ::core::ffi::c_int)
                    } else {
                        luaK_jump(fs)
                    };
                p_f = code_label(fs, reg, 0 as ::core::ffi::c_int, 1 as ::core::ffi::c_int);
                p_t = code_label(fs, reg, 1 as ::core::ffi::c_int, 0 as ::core::ffi::c_int);
                luaK_patchtohere(fs, fj);
            }
            final_0 = luaK_getlabel(fs);
            patchlistaux(fs, (*e).f, final_0, reg, p_f);
            patchlistaux(fs, (*e).t, final_0, reg, p_t);
        }
        (*e).t = -(1 as ::core::ffi::c_int);
        (*e).f = (*e).t;
        (*e).u.info = reg;
        (*e).k = VNONRELOC;
    }
}
#[no_mangle]
pub unsafe extern "C" fn luaK_exp2nextreg(mut fs: *mut FuncState, mut e: *mut expdesc) {
    unsafe {
        luaK_dischargevars(fs, e);
        freeexp(fs, e);
        luaK_reserveregs(fs, 1 as ::core::ffi::c_int);
        exp2reg(
            fs,
            e,
            (*fs).freereg as ::core::ffi::c_int - 1 as ::core::ffi::c_int,
        );
    }
}
#[no_mangle]
pub unsafe extern "C" fn luaK_exp2anyreg(mut fs: *mut FuncState, mut e: *mut expdesc) -> ::core::ffi::c_int {
    unsafe {
        luaK_dischargevars(fs, e);
        if (*e).k as ::core::ffi::c_uint == VNONRELOC as ::core::ffi::c_int as ::core::ffi::c_uint {
            if !((*e).t != (*e).f) {
                return (*e).u.info;
            }
            if (*e).u.info >= (*fs).nactvar as ::core::ffi::c_int {
                exp2reg(fs, e, (*e).u.info);
                return (*e).u.info;
            }
        }
        luaK_exp2nextreg(fs, e);
        return (*e).u.info;
    }
}
#[no_mangle]
pub unsafe extern "C" fn luaK_exp2anyregup(mut fs: *mut FuncState, mut e: *mut expdesc) {
    unsafe {
        if (*e).k as ::core::ffi::c_uint != VUPVAL as ::core::ffi::c_int as ::core::ffi::c_uint
            || (*e).t != (*e).f
        {
            luaK_exp2anyreg(fs, e);
        }
    }
}
#[no_mangle]
pub unsafe extern "C" fn luaK_exp2val(mut fs: *mut FuncState, mut e: *mut expdesc) {
    unsafe {
        if (*e).t != (*e).f {
            luaK_exp2anyreg(fs, e);
        } else {
            luaK_dischargevars(fs, e);
        };
    }
}
#[no_mangle]
pub unsafe extern "C" fn luaK_exp2RK(mut fs: *mut FuncState, mut e: *mut expdesc) -> ::core::ffi::c_int {
    unsafe {
        luaK_exp2val(fs, e);
        let mut c2rust_current_block_8: u64;
        match (*e).k as ::core::ffi::c_uint {
            2 | 3 | 1 => {
                if (*fs).nk
                    <= ((1 as ::core::ffi::c_int) << 9 as ::core::ffi::c_int - 1 as ::core::ffi::c_int)
                        - 1 as ::core::ffi::c_int
                {
                    (*e).u.info = if (*e).k as ::core::ffi::c_uint
                        == VNIL as ::core::ffi::c_int as ::core::ffi::c_uint
                    {
                        nilK(fs)
                    } else {
                        boolK(
                            fs,
                            ((*e).k as ::core::ffi::c_uint
                                == VTRUE as ::core::ffi::c_int as ::core::ffi::c_uint)
                                as ::core::ffi::c_int,
                        )
                    };
                    (*e).k = VK;
                    return (*e).u.info
                        | (1 as ::core::ffi::c_int) << 9 as ::core::ffi::c_int - 1 as ::core::ffi::c_int;
                } else {
                    c2rust_current_block_8 = 7651349459974463963;
                }
            }
            5 => {
                (*e).u.info = luaK_numberK(fs, (*e).u.nval);
                (*e).k = VK;
                c2rust_current_block_8 = 13513818773234778473;
            }
            4 => {
                c2rust_current_block_8 = 13513818773234778473;
            }
            _ => {
                c2rust_current_block_8 = 7651349459974463963;
            }
        }
        match c2rust_current_block_8 {
            13513818773234778473 => {
                if (*e).u.info
                    <= ((1 as ::core::ffi::c_int) << 9 as ::core::ffi::c_int - 1 as ::core::ffi::c_int)
                        - 1 as ::core::ffi::c_int
                {
                    return (*e).u.info
                        | (1 as ::core::ffi::c_int) << 9 as ::core::ffi::c_int - 1 as ::core::ffi::c_int;
                }
            }
            _ => {}
        }
        return luaK_exp2anyreg(fs, e);
    }
}
#[no_mangle]
pub unsafe extern "C" fn luaK_storevar(mut fs: *mut FuncState, mut var: *mut expdesc, mut ex: *mut expdesc) {
    unsafe {
        match (*var).k as ::core::ffi::c_uint {
            7 => {
                freeexp(fs, ex);
                exp2reg(fs, ex, (*var).u.info);
                return;
            }
            8 => {
                let mut e: ::core::ffi::c_int = luaK_exp2anyreg(fs, ex);
                luaK_codeABC(fs, OP_SETUPVAL, e, (*var).u.info, 0 as ::core::ffi::c_int);
            }
            9 => {
                let mut op: OpCode = (if (*var).u.ind.vt as ::core::ffi::c_int == VLOCAL as ::core::ffi::c_int
                {
                    OP_SETTABLE as ::core::ffi::c_int
                } else {
                    OP_SETTABUP as ::core::ffi::c_int
                }) as OpCode;
                let mut e_0: ::core::ffi::c_int = luaK_exp2RK(fs, ex);
                luaK_codeABC(
                    fs,
                    op,
                    (*var).u.ind.t as ::core::ffi::c_int,
                    (*var).u.ind.idx as ::core::ffi::c_int,
                    e_0,
                );
            }
            _ => {
                debug_assert!(0 as ::core::ffi::c_int != 0);
            }
        }
        freeexp(fs, ex);
    }
}
#[no_mangle]
pub unsafe extern "C" fn luaK_self(mut fs: *mut FuncState, mut e: *mut expdesc, mut key: *mut expdesc) {
    unsafe {
        let mut ereg: ::core::ffi::c_int = 0;
        luaK_exp2anyreg(fs, e);
        ereg = (*e).u.info;
        freeexp(fs, e);
        (*e).u.info = (*fs).freereg as ::core::ffi::c_int;
        (*e).k = VNONRELOC;
        luaK_reserveregs(fs, 2 as ::core::ffi::c_int);
        luaK_codeABC(fs, OP_SELF, (*e).u.info, ereg, luaK_exp2RK(fs, key));
        freeexp(fs, key);
    }
}
unsafe extern "C" fn invertjump(mut fs: *mut FuncState, mut e: *mut expdesc) {
    unsafe {
        let mut pc: *mut Instruction = getjumpcontrol(fs, (*e).u.info);
        debug_assert!(
            luaP_opmodes[(*pc >> 0 as ::core::ffi::c_int
                & !(!(0 as ::core::ffi::c_int as Instruction) << 6 as ::core::ffi::c_int)
                    << 0 as ::core::ffi::c_int) as OpCode as usize] as ::core::ffi::c_int
                & (1 as ::core::ffi::c_int) << 7 as ::core::ffi::c_int
                != 0
                && (*pc >> 0 as ::core::ffi::c_int
                    & !(!(0 as ::core::ffi::c_int as Instruction) << 6 as ::core::ffi::c_int)
                        << 0 as ::core::ffi::c_int) as OpCode as ::core::ffi::c_uint
                    != OP_TESTSET as ::core::ffi::c_int as ::core::ffi::c_uint
                && (*pc >> 0 as ::core::ffi::c_int
                    & !(!(0 as ::core::ffi::c_int as Instruction) << 6 as ::core::ffi::c_int)
                        << 0 as ::core::ffi::c_int) as OpCode as ::core::ffi::c_uint
                    != OP_TEST as ::core::ffi::c_int as ::core::ffi::c_uint
        );
        *pc = *pc
            & !(!(!(0 as ::core::ffi::c_int as Instruction) << 8 as ::core::ffi::c_int)
                << 0 as ::core::ffi::c_int + 6 as ::core::ffi::c_int)
            | (((*pc >> 0 as ::core::ffi::c_int + 6 as ::core::ffi::c_int
                & !(!(0 as ::core::ffi::c_int as Instruction) << 8 as ::core::ffi::c_int)
                    << 0 as ::core::ffi::c_int) as ::core::ffi::c_int
                == 0) as ::core::ffi::c_int as Instruction)
                << 0 as ::core::ffi::c_int + 6 as ::core::ffi::c_int
                & !(!(0 as ::core::ffi::c_int as Instruction) << 8 as ::core::ffi::c_int)
                    << 0 as ::core::ffi::c_int + 6 as ::core::ffi::c_int;
    }
}
unsafe extern "C" fn jumponcond(
    mut fs: *mut FuncState,
    mut e: *mut expdesc,
    mut cond: ::core::ffi::c_int,
) -> ::core::ffi::c_int {
    unsafe {
        if (*e).k as ::core::ffi::c_uint == VRELOCABLE as ::core::ffi::c_int as ::core::ffi::c_uint {
            let mut ie: Instruction = *(*(*fs).f).code.offset((*e).u.info as isize);
            if (ie >> 0 as ::core::ffi::c_int
                & !(!(0 as ::core::ffi::c_int as Instruction) << 6 as ::core::ffi::c_int)
                    << 0 as ::core::ffi::c_int) as OpCode as ::core::ffi::c_uint
                == OP_NOT as ::core::ffi::c_int as ::core::ffi::c_uint
            {
                (*fs).pc -= 1;
                return condjump(
                    fs,
                    OP_TEST,
                    (ie >> 0 as ::core::ffi::c_int
                        + 6 as ::core::ffi::c_int
                        + 8 as ::core::ffi::c_int
                        + 9 as ::core::ffi::c_int
                        & !(!(0 as ::core::ffi::c_int as Instruction) << 9 as ::core::ffi::c_int)
                            << 0 as ::core::ffi::c_int) as ::core::ffi::c_int,
                    0 as ::core::ffi::c_int,
                    (cond == 0) as ::core::ffi::c_int,
                );
            }
        }
        discharge2anyreg(fs, e);
        freeexp(fs, e);
        return condjump(
            fs,
            OP_TESTSET,
            ((1 as ::core::ffi::c_int) << 8 as ::core::ffi::c_int) - 1 as ::core::ffi::c_int,
            (*e).u.info,
            cond,
        );
    }
}
#[no_mangle]
pub unsafe extern "C" fn luaK_goiftrue(mut fs: *mut FuncState, mut e: *mut expdesc) {
    unsafe {
        let mut pc: ::core::ffi::c_int = 0;
        luaK_dischargevars(fs, e);
        match (*e).k as ::core::ffi::c_uint {
            10 => {
                invertjump(fs, e);
                pc = (*e).u.info;
            }
            4 | 5 | 2 => {
                pc = -(1 as ::core::ffi::c_int);
            }
            _ => {
                pc = jumponcond(fs, e, 0 as ::core::ffi::c_int);
            }
        }
        luaK_concat(fs, &raw mut (*e).f, pc);
        luaK_patchtohere(fs, (*e).t);
        (*e).t = -(1 as ::core::ffi::c_int);
    }
}
#[no_mangle]
pub unsafe extern "C" fn luaK_goiffalse(mut fs: *mut FuncState, mut e: *mut expdesc) {
    unsafe {
        let mut pc: ::core::ffi::c_int = 0;
        luaK_dischargevars(fs, e);
        match (*e).k as ::core::ffi::c_uint {
            10 => {
                pc = (*e).u.info;
            }
            1 | 3 => {
                pc = -(1 as ::core::ffi::c_int);
            }
            _ => {
                pc = jumponcond(fs, e, 1 as ::core::ffi::c_int);
            }
        }
        luaK_concat(fs, &raw mut (*e).t, pc);
        luaK_patchtohere(fs, (*e).f);
        (*e).f = -(1 as ::core::ffi::c_int);
    }
}
unsafe extern "C" fn codenot(mut fs: *mut FuncState, mut e: *mut expdesc) {
    unsafe {
        luaK_dischargevars(fs, e);
        match (*e).k as ::core::ffi::c_uint {
            1 | 3 => {
                (*e).k = VTRUE;
            }
            4 | 5 | 2 => {
                (*e).k = VFALSE;
            }
            10 => {
                invertjump(fs, e);
            }
            11 | 6 => {
                discharge2anyreg(fs, e);
                freeexp(fs, e);
                (*e).u.info = luaK_codeABC(
                    fs,
                    OP_NOT,
                    0 as ::core::ffi::c_int,
                    (*e).u.info,
                    0 as ::core::ffi::c_int,
                );
                (*e).k = VRELOCABLE;
            }
            _ => {
                debug_assert!(0 as ::core::ffi::c_int != 0);
            }
        }
        let mut temp: ::core::ffi::c_int = (*e).f;
        (*e).f = (*e).t;
        (*e).t = temp;
        removevalues(fs, (*e).f);
        removevalues(fs, (*e).t);
    }
}
#[no_mangle]
pub unsafe extern "C" fn luaK_indexed(mut fs: *mut FuncState, mut t: *mut expdesc, mut k: *mut expdesc) {
    unsafe {
        debug_assert!(!((*t).t != (*t).f));
        (*t).u.ind.t = (*t).u.info as lu_byte;
        (*t).u.ind.idx = luaK_exp2RK(fs, k) as ::core::ffi::c_short;
        (*t).u.ind.vt = (if (*t).k as ::core::ffi::c_uint
            == VUPVAL as ::core::ffi::c_int as ::core::ffi::c_uint
        {
            VUPVAL as ::core::ffi::c_int
        } else {
            debug_assert!(
                (*t).k as ::core::ffi::c_uint == VNONRELOC as ::core::ffi::c_int as ::core::ffi::c_uint
                    || (*t).k as ::core::ffi::c_uint == VLOCAL as ::core::ffi::c_int as ::core::ffi::c_uint
            );
            VLOCAL as ::core::ffi::c_int
        }) as lu_byte;
        (*t).k = VINDEXED;
    }
}
unsafe extern "C" fn constfolding(
    mut op: OpCode,
    mut e1: *mut expdesc,
    mut e2: *mut expdesc,
) -> ::core::ffi::c_int {
    unsafe {
        let mut r: lua_Number = 0.;
        if isnumeral(e1) == 0 || isnumeral(e2) == 0 {
            return 0 as ::core::ffi::c_int;
        }
        if (op as ::core::ffi::c_uint == OP_DIV as ::core::ffi::c_int as ::core::ffi::c_uint
            || op as ::core::ffi::c_uint == OP_MOD as ::core::ffi::c_int as ::core::ffi::c_uint)
            && (*e2).u.nval == 0 as ::core::ffi::c_int as lua_Number
        {
            return 0 as ::core::ffi::c_int;
        }
        r = luaO_arith(
            (op as ::core::ffi::c_uint)
                .wrapping_sub(OP_ADD as ::core::ffi::c_int as ::core::ffi::c_uint)
                .wrapping_add(0 as ::core::ffi::c_uint) as ::core::ffi::c_int,
            (*e1).u.nval,
            (*e2).u.nval,
        );
        (*e1).u.nval = r;
        return 1 as ::core::ffi::c_int;
    }
}
unsafe extern "C" fn codearith(
    mut fs: *mut FuncState,
    mut op: OpCode,
    mut e1: *mut expdesc,
    mut e2: *mut expdesc,
    mut line: ::core::ffi::c_int,
) {
    unsafe {
        if constfolding(op, e1, e2) != 0 {
            return;
        } else {
            let mut o2: ::core::ffi::c_int = if op as ::core::ffi::c_uint
                != OP_UNM as ::core::ffi::c_int as ::core::ffi::c_uint
                && op as ::core::ffi::c_uint != OP_LEN as ::core::ffi::c_int as ::core::ffi::c_uint
            {
                luaK_exp2RK(fs, e2)
            } else {
                0 as ::core::ffi::c_int
            };
            let mut o1: ::core::ffi::c_int = luaK_exp2RK(fs, e1);
            if o1 > o2 {
                freeexp(fs, e1);
                freeexp(fs, e2);
            } else {
                freeexp(fs, e2);
                freeexp(fs, e1);
            }
            (*e1).u.info = luaK_codeABC(fs, op, 0 as ::core::ffi::c_int, o1, o2);
            (*e1).k = VRELOCABLE;
            luaK_fixline(fs, line);
        };
    }
}
unsafe extern "C" fn codecomp(
    mut fs: *mut FuncState,
    mut op: OpCode,
    mut cond: ::core::ffi::c_int,
    mut e1: *mut expdesc,
    mut e2: *mut expdesc,
) {
    unsafe {
        let mut o1: ::core::ffi::c_int = luaK_exp2RK(fs, e1);
        let mut o2: ::core::ffi::c_int = luaK_exp2RK(fs, e2);
        freeexp(fs, e2);
        freeexp(fs, e1);
        if cond == 0 as ::core::ffi::c_int
            && op as ::core::ffi::c_uint != OP_EQ as ::core::ffi::c_int as ::core::ffi::c_uint
        {
            let mut temp: ::core::ffi::c_int = 0;
            temp = o1;
            o1 = o2;
            o2 = temp;
            cond = 1 as ::core::ffi::c_int;
        }
        (*e1).u.info = condjump(fs, op, cond, o1, o2);
        (*e1).k = VJMP;
    }
}
#[no_mangle]
pub unsafe extern "C" fn luaK_prefix(
    mut fs: *mut FuncState,
    mut op: UnOpr,
    mut e: *mut expdesc,
    mut line: ::core::ffi::c_int,
) {
    unsafe {
        let mut e2: expdesc = expdesc {
            k: VVOID,
            u: ExpdescUnion {
                ind: ExpdescIndex { idx: 0, t: 0, vt: 0 },
            },
            t: 0,
            f: 0,
        };
        e2.f = -(1 as ::core::ffi::c_int);
        e2.t = e2.f;
        e2.k = VKNUM;
        e2.u.nval = 0 as ::core::ffi::c_int as lua_Number;
        match op as ::core::ffi::c_uint {
            0 => {
                if isnumeral(e) != 0 {
                    (*e).u.nval = -(*e).u.nval;
                } else {
                    luaK_exp2anyreg(fs, e);
                    codearith(fs, OP_UNM, e, &raw mut e2, line);
                }
            }
            1 => {
                codenot(fs, e);
            }
            2 => {
                luaK_exp2anyreg(fs, e);
                codearith(fs, OP_LEN, e, &raw mut e2, line);
            }
            _ => {
                debug_assert!(0 as ::core::ffi::c_int != 0);
            }
        };
    }
}
#[no_mangle]
pub unsafe extern "C" fn luaK_infix(mut fs: *mut FuncState, mut op: BinOpr, mut v: *mut expdesc) {
    unsafe {
        match op as ::core::ffi::c_uint {
            13 => {
                luaK_goiftrue(fs, v);
            }
            14 => {
                luaK_goiffalse(fs, v);
            }
            6 => {
                luaK_exp2nextreg(fs, v);
            }
            0 | 1 | 2 | 3 | 4 | 5 => {
                if isnumeral(v) == 0 {
                    luaK_exp2RK(fs, v);
                }
            }
            _ => {
                luaK_exp2RK(fs, v);
            }
        };
    }
}
#[no_mangle]
pub unsafe extern "C" fn luaK_posfix(
    mut fs: *mut FuncState,
    mut op: BinOpr,
    mut e1: *mut expdesc,
    mut e2: *mut expdesc,
    mut line: ::core::ffi::c_int,
) {
    unsafe {
        match op as ::core::ffi::c_uint {
            13 => {
                debug_assert!((*e1).t == -(1 as ::core::ffi::c_int));
                luaK_dischargevars(fs, e2);
                luaK_concat(fs, &raw mut (*e2).f, (*e1).f);
                *e1 = *e2;
            }
            14 => {
                debug_assert!((*e1).f == -(1 as ::core::ffi::c_int));
                luaK_dischargevars(fs, e2);
                luaK_concat(fs, &raw mut (*e2).t, (*e1).t);
                *e1 = *e2;
            }
            6 => {
                luaK_exp2val(fs, e2);
                if (*e2).k as ::core::ffi::c_uint == VRELOCABLE as ::core::ffi::c_int as ::core::ffi::c_uint
                    && (*(*(*fs).f).code.offset((*e2).u.info as isize) >> 0 as ::core::ffi::c_int
                        & !(!(0 as ::core::ffi::c_int as Instruction) << 6 as ::core::ffi::c_int)
                            << 0 as ::core::ffi::c_int) as OpCode
                        as ::core::ffi::c_uint
                        == OP_CONCAT as ::core::ffi::c_int as ::core::ffi::c_uint
                {
                    debug_assert!(
                        (*e1).u.info
                            == (*(*(*fs).f).code.offset((*e2).u.info as isize)
                                >> 0 as ::core::ffi::c_int
                                    + 6 as ::core::ffi::c_int
                                    + 8 as ::core::ffi::c_int
                                    + 9 as ::core::ffi::c_int
                                & !(!(0 as ::core::ffi::c_int as Instruction) << 9 as ::core::ffi::c_int)
                                    << 0 as ::core::ffi::c_int)
                                as ::core::ffi::c_int
                                - 1 as ::core::ffi::c_int
                    );
                    freeexp(fs, e1);
                    *(*(*fs).f).code.offset((*e2).u.info as isize) =
                        *(*(*fs).f).code.offset((*e2).u.info as isize)
                            & !(!(!(0 as ::core::ffi::c_int as Instruction) << 9 as ::core::ffi::c_int)
                                << 0 as ::core::ffi::c_int
                                    + 6 as ::core::ffi::c_int
                                    + 8 as ::core::ffi::c_int
                                    + 9 as ::core::ffi::c_int)
                            | ((*e1).u.info as Instruction)
                                << 0 as ::core::ffi::c_int
                                    + 6 as ::core::ffi::c_int
                                    + 8 as ::core::ffi::c_int
                                    + 9 as ::core::ffi::c_int
                                & !(!(0 as ::core::ffi::c_int as Instruction) << 9 as ::core::ffi::c_int)
                                    << 0 as ::core::ffi::c_int
                                        + 6 as ::core::ffi::c_int
                                        + 8 as ::core::ffi::c_int
                                        + 9 as ::core::ffi::c_int;
                    (*e1).k = VRELOCABLE;
                    (*e1).u.info = (*e2).u.info;
                } else {
                    luaK_exp2nextreg(fs, e2);
                    codearith(fs, OP_CONCAT, e1, e2, line);
                }
            }
            0 | 1 | 2 | 3 | 4 | 5 => {
                codearith(
                    fs,
                    (op as ::core::ffi::c_uint)
                        .wrapping_sub(OPR_ADD as ::core::ffi::c_int as ::core::ffi::c_uint)
                        .wrapping_add(OP_ADD as ::core::ffi::c_int as ::core::ffi::c_uint)
                        as OpCode,
                    e1,
                    e2,
                    line,
                );
            }
            7 | 8 | 9 => {
                codecomp(
                    fs,
                    (op as ::core::ffi::c_uint)
                        .wrapping_sub(OPR_EQ as ::core::ffi::c_int as ::core::ffi::c_uint)
                        .wrapping_add(OP_EQ as ::core::ffi::c_int as ::core::ffi::c_uint)
                        as OpCode,
                    1 as ::core::ffi::c_int,
                    e1,
                    e2,
                );
            }
            10 | 11 | 12 => {
                codecomp(
                    fs,
                    (op as ::core::ffi::c_uint)
                        .wrapping_sub(OPR_NE as ::core::ffi::c_int as ::core::ffi::c_uint)
                        .wrapping_add(OP_EQ as ::core::ffi::c_int as ::core::ffi::c_uint)
                        as OpCode,
                    0 as ::core::ffi::c_int,
                    e1,
                    e2,
                );
            }
            _ => {
                debug_assert!(0 as ::core::ffi::c_int != 0);
            }
        };
    }
}
#[no_mangle]
pub unsafe extern "C" fn luaK_fixline(mut fs: *mut FuncState, mut line: ::core::ffi::c_int) {
    unsafe {
        *(*(*fs).f)
            .lineinfo
            .offset(((*fs).pc - 1 as ::core::ffi::c_int) as isize) = line;
    }
}
#[no_mangle]
pub unsafe extern "C" fn luaK_setlist(
    mut fs: *mut FuncState,
    mut base: ::core::ffi::c_int,
    mut nelems: ::core::ffi::c_int,
    mut tostore: ::core::ffi::c_int,
) {
    unsafe {
        let mut c: ::core::ffi::c_int =
            (nelems - 1 as ::core::ffi::c_int) / 50 as ::core::ffi::c_int + 1 as ::core::ffi::c_int;
        let mut b: ::core::ffi::c_int = if tostore == -(1 as ::core::ffi::c_int) {
            0 as ::core::ffi::c_int
        } else {
            tostore
        };
        debug_assert!(tostore != 0 as ::core::ffi::c_int);
        if c <= ((1 as ::core::ffi::c_int) << 9 as ::core::ffi::c_int) - 1 as ::core::ffi::c_int {
            luaK_codeABC(fs, OP_SETLIST, base, b, c);
        } else if c
            <= ((1 as ::core::ffi::c_int)
                << 9 as ::core::ffi::c_int + 9 as ::core::ffi::c_int + 8 as ::core::ffi::c_int)
                - 1 as ::core::ffi::c_int
        {
            luaK_codeABC(fs, OP_SETLIST, base, b, 0 as ::core::ffi::c_int);
            codeextraarg(fs, c);
        } else {
            luaX_syntaxerror(
                (*fs).ls as *mut LexState,
                b"constructor too long\0".as_ptr() as *const ::core::ffi::c_char,
            );
        }
        (*fs).freereg = (base + 1 as ::core::ffi::c_int) as lu_byte;
    }
}
