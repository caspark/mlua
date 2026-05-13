use crate::ffi::c::{memcmp, memcpy};
use crate::ffi::lua_core::{
    luaD_growstack, luaD_throw, luaF_newLclosure, luaF_newproto, luaM_realloc_, luaM_toobig, luaS_newlstr,
    luaZ_openspace, luaZ_read,
};
pub use crate::ldo::{
    global_State, l_mem, lu_byte, lu_int32, lu_mem, lua_Alloc, lua_CFunction, lua_Debug, lua_Hook,
    lua_Number, lua_Reader, lua_State, lua_TValue, lua_longjmp, ptrdiff_t, size_t, stringtable, CClosure,
    CallInfo, CallInfoC, CallInfoLua, CallInfoUnion, Closure, GCObject, GCheader, Instruction, LClosure,
    L_Umaxalign, LocVar, Mbuffer, Node, OpCode, Proto, StkId, TKey, TKeyNodeKey, TString, TStringHeader,
    TValue, Table, Udata, UdataHeader, UpVal, UpValOpen, UpValUnion, Upvaldesc, Value, Zio, ZIO,
};
#[derive(Copy, Clone)]
#[repr(C)]
pub struct LoadState {
    pub L: *mut lua_State,
    pub Z: *mut ZIO,
    pub b: *mut Mbuffer,
    pub name: *const ::core::ffi::c_char,
}
pub const OP_EXTRAARG: OpCode = 39;
pub const OP_TFORLOOP: OpCode = 35;
pub const OP_VARARG: OpCode = 38;
pub const OP_CLOSURE: OpCode = 37;
pub const OP_SETLIST: OpCode = 36;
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
unsafe extern "C" fn error(mut S: *mut LoadState, mut why: *const ::core::ffi::c_char) -> ! {
    unsafe {
        crate::lobject::luaO_pushfstring(
            (*S).L,
            b"%s: %s precompiled chunk\0".as_ptr() as *const ::core::ffi::c_char,
            &[
                crate::fmtargs::LuaFmtArg::Str((*S).name as *const ::core::ffi::c_char),
                crate::fmtargs::LuaFmtArg::Str(why as *const ::core::ffi::c_char),
            ],
        );
        luaD_throw((*S).L, 3 as ::core::ffi::c_int);
    }
}
unsafe extern "C" fn verify_jump(
    mut S: *mut LoadState,
    mut pc: ::core::ffi::c_int,
    mut inst: Instruction,
    mut f: *mut Proto,
) {
    unsafe {
        if !((inst >> 0 as ::core::ffi::c_int + 6 as ::core::ffi::c_int
            & !(!(0 as ::core::ffi::c_int as Instruction) << 8 as ::core::ffi::c_int)
                << 0 as ::core::ffi::c_int) as ::core::ffi::c_int
            <= (*f).maxstacksize as ::core::ffi::c_int)
        {
            error(S, b"invalid bytecode in\0".as_ptr() as *const ::core::ffi::c_char);
        }
        if !(pc
            + 1 as ::core::ffi::c_int
            + ((inst >> 0 as ::core::ffi::c_int + 6 as ::core::ffi::c_int + 8 as ::core::ffi::c_int
                & !(!(0 as ::core::ffi::c_int as Instruction)
                    << 9 as ::core::ffi::c_int + 9 as ::core::ffi::c_int)
                    << 0 as ::core::ffi::c_int) as ::core::ffi::c_int
                - (((1 as ::core::ffi::c_int) << 9 as ::core::ffi::c_int + 9 as ::core::ffi::c_int)
                    - 1 as ::core::ffi::c_int
                    >> 1 as ::core::ffi::c_int))
            < (*f).sizecode)
        {
            error(S, b"invalid bytecode in\0".as_ptr() as *const ::core::ffi::c_char);
        }
        if !(pc
            + 1 as ::core::ffi::c_int
            + ((inst >> 0 as ::core::ffi::c_int + 6 as ::core::ffi::c_int + 8 as ::core::ffi::c_int
                & !(!(0 as ::core::ffi::c_int as Instruction)
                    << 9 as ::core::ffi::c_int + 9 as ::core::ffi::c_int)
                    << 0 as ::core::ffi::c_int) as ::core::ffi::c_int
                - (((1 as ::core::ffi::c_int) << 9 as ::core::ffi::c_int + 9 as ::core::ffi::c_int)
                    - 1 as ::core::ffi::c_int
                    >> 1 as ::core::ffi::c_int))
            >= 0 as ::core::ffi::c_int)
        {
            error(S, b"invalid bytecode in\0".as_ptr() as *const ::core::ffi::c_char);
        }
    }
}
unsafe extern "C" fn verify_pc_increment(
    mut S: *mut LoadState,
    mut pc: ::core::ffi::c_int,
    mut f: *mut Proto,
) {
    unsafe {
        if !((pc + 2 as ::core::ffi::c_int) < (*f).sizecode) {
            error(S, b"invalid bytecode in\0".as_ptr() as *const ::core::ffi::c_char);
        }
    }
}
unsafe extern "C" fn luai_verify_last_inst(mut S: *mut LoadState, mut f: *mut Proto) {
    unsafe {
        let mut inst: Instruction = *(*f)
            .code
            .offset(((*f).sizecode - 1 as ::core::ffi::c_int) as isize);
        let mut op: OpCode = (inst >> 0 as ::core::ffi::c_int
            & !(!(0 as ::core::ffi::c_int as Instruction) << 6 as ::core::ffi::c_int)
                << 0 as ::core::ffi::c_int) as OpCode;
        if op as ::core::ffi::c_uint == OP_JMP as ::core::ffi::c_int as ::core::ffi::c_uint
            || op as ::core::ffi::c_uint == OP_FORPREP as ::core::ffi::c_int as ::core::ffi::c_uint
        {
            if !((inst >> 0 as ::core::ffi::c_int + 6 as ::core::ffi::c_int + 8 as ::core::ffi::c_int
                & !(!(0 as ::core::ffi::c_int as Instruction)
                    << 9 as ::core::ffi::c_int + 9 as ::core::ffi::c_int)
                    << 0 as ::core::ffi::c_int) as ::core::ffi::c_int
                - (((1 as ::core::ffi::c_int) << 9 as ::core::ffi::c_int + 9 as ::core::ffi::c_int)
                    - 1 as ::core::ffi::c_int
                    >> 1 as ::core::ffi::c_int)
                < 0 as ::core::ffi::c_int)
            {
                error(S, b"invalid bytecode in\0".as_ptr() as *const ::core::ffi::c_char);
            }
            return;
        }
        if op as ::core::ffi::c_uint == OP_RETURN as ::core::ffi::c_int as ::core::ffi::c_uint {
            return;
        }
        if 0 as ::core::ffi::c_int == 0 {
            error(S, b"invalid bytecode in\0".as_ptr() as *const ::core::ffi::c_char);
        }
    }
}
unsafe extern "C" fn luai_verifycode(mut S: *mut LoadState, mut f: *mut Proto) {
    unsafe {
        luai_verify_last_inst(S, f);
        let mut i: size_t = 0 as size_t;
        while i < (*f).sizecode as size_t {
            let mut inst: Instruction = *(*f).code.offset(i as isize);
            let mut op: OpCode = (inst >> 0 as ::core::ffi::c_int
                & !(!(0 as ::core::ffi::c_int as Instruction) << 6 as ::core::ffi::c_int)
                    << 0 as ::core::ffi::c_int) as OpCode;
            let mut c2rust_current_block_237: u64;
            match op as ::core::ffi::c_uint {
                1 => {
                    if !(((inst >> 0 as ::core::ffi::c_int + 6 as ::core::ffi::c_int
                        & !(!(0 as ::core::ffi::c_int as Instruction) << 8 as ::core::ffi::c_int)
                            << 0 as ::core::ffi::c_int) as ::core::ffi::c_int)
                        < (*f).maxstacksize as ::core::ffi::c_int)
                    {
                        error(S, b"invalid bytecode in\0".as_ptr() as *const ::core::ffi::c_char);
                    }
                    if !(((inst
                        >> 0 as ::core::ffi::c_int + 6 as ::core::ffi::c_int + 8 as ::core::ffi::c_int
                        & !(!(0 as ::core::ffi::c_int as Instruction)
                            << 9 as ::core::ffi::c_int + 9 as ::core::ffi::c_int)
                            << 0 as ::core::ffi::c_int) as ::core::ffi::c_int)
                        < (*f).sizek)
                    {
                        error(S, b"invalid bytecode in\0".as_ptr() as *const ::core::ffi::c_char);
                    }
                    c2rust_current_block_237 = 3620302738604709257;
                }
                2 => {
                    if !(((inst >> 0 as ::core::ffi::c_int + 6 as ::core::ffi::c_int
                        & !(!(0 as ::core::ffi::c_int as Instruction) << 8 as ::core::ffi::c_int)
                            << 0 as ::core::ffi::c_int) as ::core::ffi::c_int)
                        < (*f).maxstacksize as ::core::ffi::c_int)
                    {
                        error(S, b"invalid bytecode in\0".as_ptr() as *const ::core::ffi::c_char);
                    }
                    i = i.wrapping_add(1);
                    inst = *(*f).code.offset(i as isize);
                    if !((inst >> 0 as ::core::ffi::c_int
                        & !(!(0 as ::core::ffi::c_int as Instruction) << 6 as ::core::ffi::c_int)
                            << 0 as ::core::ffi::c_int) as OpCode
                        as ::core::ffi::c_uint
                        == OP_EXTRAARG as ::core::ffi::c_int as ::core::ffi::c_uint)
                    {
                        error(S, b"invalid bytecode in\0".as_ptr() as *const ::core::ffi::c_char);
                    }
                    if !(((inst >> 0 as ::core::ffi::c_int + 6 as ::core::ffi::c_int
                        & !(!(0 as ::core::ffi::c_int as Instruction)
                            << 9 as ::core::ffi::c_int + 9 as ::core::ffi::c_int + 8 as ::core::ffi::c_int)
                            << 0 as ::core::ffi::c_int) as ::core::ffi::c_int)
                        < (*f).sizek)
                    {
                        error(S, b"invalid bytecode in\0".as_ptr() as *const ::core::ffi::c_char);
                    }
                    c2rust_current_block_237 = 3620302738604709257;
                }
                3 => {
                    if !(((inst >> 0 as ::core::ffi::c_int + 6 as ::core::ffi::c_int
                        & !(!(0 as ::core::ffi::c_int as Instruction) << 8 as ::core::ffi::c_int)
                            << 0 as ::core::ffi::c_int) as ::core::ffi::c_int)
                        < (*f).maxstacksize as ::core::ffi::c_int)
                    {
                        error(S, b"invalid bytecode in\0".as_ptr() as *const ::core::ffi::c_char);
                    }
                    if !((inst
                        >> 0 as ::core::ffi::c_int
                            + 6 as ::core::ffi::c_int
                            + 8 as ::core::ffi::c_int
                            + 9 as ::core::ffi::c_int
                        & !(!(0 as ::core::ffi::c_int as Instruction) << 9 as ::core::ffi::c_int)
                            << 0 as ::core::ffi::c_int) as ::core::ffi::c_int
                        == 0 as ::core::ffi::c_int
                        || (inst
                            >> 0 as ::core::ffi::c_int
                                + 6 as ::core::ffi::c_int
                                + 8 as ::core::ffi::c_int
                                + 9 as ::core::ffi::c_int
                            & !(!(0 as ::core::ffi::c_int as Instruction) << 9 as ::core::ffi::c_int)
                                << 0 as ::core::ffi::c_int) as ::core::ffi::c_int
                            == 1 as ::core::ffi::c_int)
                    {
                        error(S, b"invalid bytecode in\0".as_ptr() as *const ::core::ffi::c_char);
                    }
                    if !((inst >> 0 as ::core::ffi::c_int + 6 as ::core::ffi::c_int + 8 as ::core::ffi::c_int
                        & !(!(0 as ::core::ffi::c_int as Instruction) << 9 as ::core::ffi::c_int)
                            << 0 as ::core::ffi::c_int) as ::core::ffi::c_int
                        == 0 as ::core::ffi::c_int
                        || (inst
                            >> 0 as ::core::ffi::c_int + 6 as ::core::ffi::c_int + 8 as ::core::ffi::c_int
                            & !(!(0 as ::core::ffi::c_int as Instruction) << 9 as ::core::ffi::c_int)
                                << 0 as ::core::ffi::c_int) as ::core::ffi::c_int
                            == 1 as ::core::ffi::c_int)
                    {
                        error(S, b"invalid bytecode in\0".as_ptr() as *const ::core::ffi::c_char);
                    }
                    if (inst >> 0 as ::core::ffi::c_int + 6 as ::core::ffi::c_int + 8 as ::core::ffi::c_int
                        & !(!(0 as ::core::ffi::c_int as Instruction) << 9 as ::core::ffi::c_int)
                            << 0 as ::core::ffi::c_int) as ::core::ffi::c_int
                        == 1 as ::core::ffi::c_int
                    {
                        verify_pc_increment(S, i as ::core::ffi::c_int, f);
                    }
                    c2rust_current_block_237 = 3620302738604709257;
                }
                4 => {
                    if !(((inst >> 0 as ::core::ffi::c_int + 6 as ::core::ffi::c_int
                        & !(!(0 as ::core::ffi::c_int as Instruction) << 8 as ::core::ffi::c_int)
                            << 0 as ::core::ffi::c_int) as ::core::ffi::c_int)
                        < (*f).maxstacksize as ::core::ffi::c_int)
                    {
                        error(S, b"invalid bytecode in\0".as_ptr() as *const ::core::ffi::c_char);
                    }
                    if !(((inst >> 0 as ::core::ffi::c_int + 6 as ::core::ffi::c_int
                        & !(!(0 as ::core::ffi::c_int as Instruction) << 8 as ::core::ffi::c_int)
                            << 0 as ::core::ffi::c_int) as ::core::ffi::c_int
                        + (inst
                            >> 0 as ::core::ffi::c_int
                                + 6 as ::core::ffi::c_int
                                + 8 as ::core::ffi::c_int
                                + 9 as ::core::ffi::c_int
                            & !(!(0 as ::core::ffi::c_int as Instruction) << 9 as ::core::ffi::c_int)
                                << 0 as ::core::ffi::c_int) as ::core::ffi::c_int)
                        < (*f).maxstacksize as ::core::ffi::c_int)
                    {
                        error(S, b"invalid bytecode in\0".as_ptr() as *const ::core::ffi::c_char);
                    }
                    c2rust_current_block_237 = 3620302738604709257;
                }
                5 => {
                    if !(((inst >> 0 as ::core::ffi::c_int + 6 as ::core::ffi::c_int
                        & !(!(0 as ::core::ffi::c_int as Instruction) << 8 as ::core::ffi::c_int)
                            << 0 as ::core::ffi::c_int) as ::core::ffi::c_int)
                        < (*f).maxstacksize as ::core::ffi::c_int)
                    {
                        error(S, b"invalid bytecode in\0".as_ptr() as *const ::core::ffi::c_char);
                    }
                    if !(((inst
                        >> 0 as ::core::ffi::c_int
                            + 6 as ::core::ffi::c_int
                            + 8 as ::core::ffi::c_int
                            + 9 as ::core::ffi::c_int
                        & !(!(0 as ::core::ffi::c_int as Instruction) << 9 as ::core::ffi::c_int)
                            << 0 as ::core::ffi::c_int) as ::core::ffi::c_int)
                        < (*f).sizeupvalues)
                    {
                        error(S, b"invalid bytecode in\0".as_ptr() as *const ::core::ffi::c_char);
                    }
                    c2rust_current_block_237 = 3620302738604709257;
                }
                6 => {
                    if !(((inst >> 0 as ::core::ffi::c_int + 6 as ::core::ffi::c_int
                        & !(!(0 as ::core::ffi::c_int as Instruction) << 8 as ::core::ffi::c_int)
                            << 0 as ::core::ffi::c_int) as ::core::ffi::c_int)
                        < (*f).maxstacksize as ::core::ffi::c_int)
                    {
                        error(S, b"invalid bytecode in\0".as_ptr() as *const ::core::ffi::c_char);
                    }
                    if !(((inst
                        >> 0 as ::core::ffi::c_int
                            + 6 as ::core::ffi::c_int
                            + 8 as ::core::ffi::c_int
                            + 9 as ::core::ffi::c_int
                        & !(!(0 as ::core::ffi::c_int as Instruction) << 9 as ::core::ffi::c_int)
                            << 0 as ::core::ffi::c_int) as ::core::ffi::c_int)
                        < (*f).sizeupvalues)
                    {
                        error(S, b"invalid bytecode in\0".as_ptr() as *const ::core::ffi::c_char);
                    }
                    if if (inst
                        >> 0 as ::core::ffi::c_int + 6 as ::core::ffi::c_int + 8 as ::core::ffi::c_int
                        & !(!(0 as ::core::ffi::c_int as Instruction) << 9 as ::core::ffi::c_int)
                            << 0 as ::core::ffi::c_int) as ::core::ffi::c_int
                        & (1 as ::core::ffi::c_int) << 9 as ::core::ffi::c_int - 1 as ::core::ffi::c_int
                        != 0
                    {
                        ((inst >> 0 as ::core::ffi::c_int + 6 as ::core::ffi::c_int + 8 as ::core::ffi::c_int
                            & !(!(0 as ::core::ffi::c_int as Instruction) << 9 as ::core::ffi::c_int)
                                << 0 as ::core::ffi::c_int) as ::core::ffi::c_int
                            & !((1 as ::core::ffi::c_int)
                                << 9 as ::core::ffi::c_int - 1 as ::core::ffi::c_int)
                            < (*f).sizek) as ::core::ffi::c_int
                    } else {
                        (((inst
                            >> 0 as ::core::ffi::c_int + 6 as ::core::ffi::c_int + 8 as ::core::ffi::c_int
                            & !(!(0 as ::core::ffi::c_int as Instruction) << 9 as ::core::ffi::c_int)
                                << 0 as ::core::ffi::c_int) as ::core::ffi::c_int)
                            < (*f).maxstacksize as ::core::ffi::c_int)
                            as ::core::ffi::c_int
                    } == 0
                    {
                        error(S, b"invalid bytecode in\0".as_ptr() as *const ::core::ffi::c_char);
                    }
                    c2rust_current_block_237 = 3620302738604709257;
                }
                12 => {
                    if !(((inst >> 0 as ::core::ffi::c_int + 6 as ::core::ffi::c_int
                        & !(!(0 as ::core::ffi::c_int as Instruction) << 8 as ::core::ffi::c_int)
                            << 0 as ::core::ffi::c_int) as ::core::ffi::c_int
                        + 1 as ::core::ffi::c_int)
                        < (*f).maxstacksize as ::core::ffi::c_int)
                    {
                        error(S, b"invalid bytecode in\0".as_ptr() as *const ::core::ffi::c_char);
                    }
                    c2rust_current_block_237 = 4075303062396226477;
                }
                7 => {
                    c2rust_current_block_237 = 4075303062396226477;
                }
                8 => {
                    if !(((inst >> 0 as ::core::ffi::c_int + 6 as ::core::ffi::c_int
                        & !(!(0 as ::core::ffi::c_int as Instruction) << 8 as ::core::ffi::c_int)
                            << 0 as ::core::ffi::c_int) as ::core::ffi::c_int)
                        < (*f).sizeupvalues)
                    {
                        error(S, b"invalid bytecode in\0".as_ptr() as *const ::core::ffi::c_char);
                    }
                    if if (inst
                        >> 0 as ::core::ffi::c_int
                            + 6 as ::core::ffi::c_int
                            + 8 as ::core::ffi::c_int
                            + 9 as ::core::ffi::c_int
                        & !(!(0 as ::core::ffi::c_int as Instruction) << 9 as ::core::ffi::c_int)
                            << 0 as ::core::ffi::c_int) as ::core::ffi::c_int
                        & (1 as ::core::ffi::c_int) << 9 as ::core::ffi::c_int - 1 as ::core::ffi::c_int
                        != 0
                    {
                        ((inst
                            >> 0 as ::core::ffi::c_int
                                + 6 as ::core::ffi::c_int
                                + 8 as ::core::ffi::c_int
                                + 9 as ::core::ffi::c_int
                            & !(!(0 as ::core::ffi::c_int as Instruction) << 9 as ::core::ffi::c_int)
                                << 0 as ::core::ffi::c_int) as ::core::ffi::c_int
                            & !((1 as ::core::ffi::c_int)
                                << 9 as ::core::ffi::c_int - 1 as ::core::ffi::c_int)
                            < (*f).sizek) as ::core::ffi::c_int
                    } else {
                        (((inst
                            >> 0 as ::core::ffi::c_int
                                + 6 as ::core::ffi::c_int
                                + 8 as ::core::ffi::c_int
                                + 9 as ::core::ffi::c_int
                            & !(!(0 as ::core::ffi::c_int as Instruction) << 9 as ::core::ffi::c_int)
                                << 0 as ::core::ffi::c_int) as ::core::ffi::c_int)
                            < (*f).maxstacksize as ::core::ffi::c_int)
                            as ::core::ffi::c_int
                    } == 0
                    {
                        error(S, b"invalid bytecode in\0".as_ptr() as *const ::core::ffi::c_char);
                    }
                    if if (inst
                        >> 0 as ::core::ffi::c_int + 6 as ::core::ffi::c_int + 8 as ::core::ffi::c_int
                        & !(!(0 as ::core::ffi::c_int as Instruction) << 9 as ::core::ffi::c_int)
                            << 0 as ::core::ffi::c_int) as ::core::ffi::c_int
                        & (1 as ::core::ffi::c_int) << 9 as ::core::ffi::c_int - 1 as ::core::ffi::c_int
                        != 0
                    {
                        ((inst >> 0 as ::core::ffi::c_int + 6 as ::core::ffi::c_int + 8 as ::core::ffi::c_int
                            & !(!(0 as ::core::ffi::c_int as Instruction) << 9 as ::core::ffi::c_int)
                                << 0 as ::core::ffi::c_int) as ::core::ffi::c_int
                            & !((1 as ::core::ffi::c_int)
                                << 9 as ::core::ffi::c_int - 1 as ::core::ffi::c_int)
                            < (*f).sizek) as ::core::ffi::c_int
                    } else {
                        (((inst
                            >> 0 as ::core::ffi::c_int + 6 as ::core::ffi::c_int + 8 as ::core::ffi::c_int
                            & !(!(0 as ::core::ffi::c_int as Instruction) << 9 as ::core::ffi::c_int)
                                << 0 as ::core::ffi::c_int) as ::core::ffi::c_int)
                            < (*f).maxstacksize as ::core::ffi::c_int)
                            as ::core::ffi::c_int
                    } == 0
                    {
                        error(S, b"invalid bytecode in\0".as_ptr() as *const ::core::ffi::c_char);
                    }
                    c2rust_current_block_237 = 3620302738604709257;
                }
                9 => {
                    if !(((inst >> 0 as ::core::ffi::c_int + 6 as ::core::ffi::c_int
                        & !(!(0 as ::core::ffi::c_int as Instruction) << 8 as ::core::ffi::c_int)
                            << 0 as ::core::ffi::c_int) as ::core::ffi::c_int)
                        < (*f).maxstacksize as ::core::ffi::c_int)
                    {
                        error(S, b"invalid bytecode in\0".as_ptr() as *const ::core::ffi::c_char);
                    }
                    if !(((inst
                        >> 0 as ::core::ffi::c_int
                            + 6 as ::core::ffi::c_int
                            + 8 as ::core::ffi::c_int
                            + 9 as ::core::ffi::c_int
                        & !(!(0 as ::core::ffi::c_int as Instruction) << 9 as ::core::ffi::c_int)
                            << 0 as ::core::ffi::c_int) as ::core::ffi::c_int)
                        < (*f).sizeupvalues)
                    {
                        error(S, b"invalid bytecode in\0".as_ptr() as *const ::core::ffi::c_char);
                    }
                    c2rust_current_block_237 = 3620302738604709257;
                }
                11 => {
                    if !(((inst >> 0 as ::core::ffi::c_int + 6 as ::core::ffi::c_int
                        & !(!(0 as ::core::ffi::c_int as Instruction) << 8 as ::core::ffi::c_int)
                            << 0 as ::core::ffi::c_int) as ::core::ffi::c_int)
                        < (*f).maxstacksize as ::core::ffi::c_int)
                    {
                        error(S, b"invalid bytecode in\0".as_ptr() as *const ::core::ffi::c_char);
                    }
                    c2rust_current_block_237 = 3620302738604709257;
                }
                10 | 13 | 14 | 15 | 16 | 17 | 18 => {
                    if !(((inst >> 0 as ::core::ffi::c_int + 6 as ::core::ffi::c_int
                        & !(!(0 as ::core::ffi::c_int as Instruction) << 8 as ::core::ffi::c_int)
                            << 0 as ::core::ffi::c_int) as ::core::ffi::c_int)
                        < (*f).maxstacksize as ::core::ffi::c_int)
                    {
                        error(S, b"invalid bytecode in\0".as_ptr() as *const ::core::ffi::c_char);
                    }
                    if if (inst
                        >> 0 as ::core::ffi::c_int
                            + 6 as ::core::ffi::c_int
                            + 8 as ::core::ffi::c_int
                            + 9 as ::core::ffi::c_int
                        & !(!(0 as ::core::ffi::c_int as Instruction) << 9 as ::core::ffi::c_int)
                            << 0 as ::core::ffi::c_int) as ::core::ffi::c_int
                        & (1 as ::core::ffi::c_int) << 9 as ::core::ffi::c_int - 1 as ::core::ffi::c_int
                        != 0
                    {
                        ((inst
                            >> 0 as ::core::ffi::c_int
                                + 6 as ::core::ffi::c_int
                                + 8 as ::core::ffi::c_int
                                + 9 as ::core::ffi::c_int
                            & !(!(0 as ::core::ffi::c_int as Instruction) << 9 as ::core::ffi::c_int)
                                << 0 as ::core::ffi::c_int) as ::core::ffi::c_int
                            & !((1 as ::core::ffi::c_int)
                                << 9 as ::core::ffi::c_int - 1 as ::core::ffi::c_int)
                            < (*f).sizek) as ::core::ffi::c_int
                    } else {
                        (((inst
                            >> 0 as ::core::ffi::c_int
                                + 6 as ::core::ffi::c_int
                                + 8 as ::core::ffi::c_int
                                + 9 as ::core::ffi::c_int
                            & !(!(0 as ::core::ffi::c_int as Instruction) << 9 as ::core::ffi::c_int)
                                << 0 as ::core::ffi::c_int) as ::core::ffi::c_int)
                            < (*f).maxstacksize as ::core::ffi::c_int)
                            as ::core::ffi::c_int
                    } == 0
                    {
                        error(S, b"invalid bytecode in\0".as_ptr() as *const ::core::ffi::c_char);
                    }
                    if if (inst
                        >> 0 as ::core::ffi::c_int + 6 as ::core::ffi::c_int + 8 as ::core::ffi::c_int
                        & !(!(0 as ::core::ffi::c_int as Instruction) << 9 as ::core::ffi::c_int)
                            << 0 as ::core::ffi::c_int) as ::core::ffi::c_int
                        & (1 as ::core::ffi::c_int) << 9 as ::core::ffi::c_int - 1 as ::core::ffi::c_int
                        != 0
                    {
                        ((inst >> 0 as ::core::ffi::c_int + 6 as ::core::ffi::c_int + 8 as ::core::ffi::c_int
                            & !(!(0 as ::core::ffi::c_int as Instruction) << 9 as ::core::ffi::c_int)
                                << 0 as ::core::ffi::c_int) as ::core::ffi::c_int
                            & !((1 as ::core::ffi::c_int)
                                << 9 as ::core::ffi::c_int - 1 as ::core::ffi::c_int)
                            < (*f).sizek) as ::core::ffi::c_int
                    } else {
                        (((inst
                            >> 0 as ::core::ffi::c_int + 6 as ::core::ffi::c_int + 8 as ::core::ffi::c_int
                            & !(!(0 as ::core::ffi::c_int as Instruction) << 9 as ::core::ffi::c_int)
                                << 0 as ::core::ffi::c_int) as ::core::ffi::c_int)
                            < (*f).maxstacksize as ::core::ffi::c_int)
                            as ::core::ffi::c_int
                    } == 0
                    {
                        error(S, b"invalid bytecode in\0".as_ptr() as *const ::core::ffi::c_char);
                    }
                    c2rust_current_block_237 = 3620302738604709257;
                }
                0 | 19 | 20 | 21 => {
                    if !(((inst >> 0 as ::core::ffi::c_int + 6 as ::core::ffi::c_int
                        & !(!(0 as ::core::ffi::c_int as Instruction) << 8 as ::core::ffi::c_int)
                            << 0 as ::core::ffi::c_int) as ::core::ffi::c_int)
                        < (*f).maxstacksize as ::core::ffi::c_int)
                    {
                        error(S, b"invalid bytecode in\0".as_ptr() as *const ::core::ffi::c_char);
                    }
                    if !(((inst
                        >> 0 as ::core::ffi::c_int
                            + 6 as ::core::ffi::c_int
                            + 8 as ::core::ffi::c_int
                            + 9 as ::core::ffi::c_int
                        & !(!(0 as ::core::ffi::c_int as Instruction) << 9 as ::core::ffi::c_int)
                            << 0 as ::core::ffi::c_int) as ::core::ffi::c_int)
                        < (*f).maxstacksize as ::core::ffi::c_int)
                    {
                        error(S, b"invalid bytecode in\0".as_ptr() as *const ::core::ffi::c_char);
                    }
                    c2rust_current_block_237 = 3620302738604709257;
                }
                22 => {
                    if !(((inst >> 0 as ::core::ffi::c_int + 6 as ::core::ffi::c_int
                        & !(!(0 as ::core::ffi::c_int as Instruction) << 8 as ::core::ffi::c_int)
                            << 0 as ::core::ffi::c_int) as ::core::ffi::c_int)
                        < (*f).maxstacksize as ::core::ffi::c_int)
                    {
                        error(S, b"invalid bytecode in\0".as_ptr() as *const ::core::ffi::c_char);
                    }
                    if !(((inst
                        >> 0 as ::core::ffi::c_int
                            + 6 as ::core::ffi::c_int
                            + 8 as ::core::ffi::c_int
                            + 9 as ::core::ffi::c_int
                        & !(!(0 as ::core::ffi::c_int as Instruction) << 9 as ::core::ffi::c_int)
                            << 0 as ::core::ffi::c_int) as ::core::ffi::c_int)
                        < (*f).maxstacksize as ::core::ffi::c_int)
                    {
                        error(S, b"invalid bytecode in\0".as_ptr() as *const ::core::ffi::c_char);
                    }
                    if !(((inst
                        >> 0 as ::core::ffi::c_int + 6 as ::core::ffi::c_int + 8 as ::core::ffi::c_int
                        & !(!(0 as ::core::ffi::c_int as Instruction) << 9 as ::core::ffi::c_int)
                            << 0 as ::core::ffi::c_int) as ::core::ffi::c_int)
                        < (*f).maxstacksize as ::core::ffi::c_int)
                    {
                        error(S, b"invalid bytecode in\0".as_ptr() as *const ::core::ffi::c_char);
                    }
                    if !(((inst
                        >> 0 as ::core::ffi::c_int
                            + 6 as ::core::ffi::c_int
                            + 8 as ::core::ffi::c_int
                            + 9 as ::core::ffi::c_int
                        & !(!(0 as ::core::ffi::c_int as Instruction) << 9 as ::core::ffi::c_int)
                            << 0 as ::core::ffi::c_int) as ::core::ffi::c_int)
                        < (inst
                            >> 0 as ::core::ffi::c_int + 6 as ::core::ffi::c_int + 8 as ::core::ffi::c_int
                            & !(!(0 as ::core::ffi::c_int as Instruction) << 9 as ::core::ffi::c_int)
                                << 0 as ::core::ffi::c_int) as ::core::ffi::c_int)
                    {
                        error(S, b"invalid bytecode in\0".as_ptr() as *const ::core::ffi::c_char);
                    }
                    c2rust_current_block_237 = 3620302738604709257;
                }
                23 => {
                    verify_jump(S, i as ::core::ffi::c_int, inst, f);
                    c2rust_current_block_237 = 3620302738604709257;
                }
                24 | 25 | 26 => {
                    if !((inst >> 0 as ::core::ffi::c_int + 6 as ::core::ffi::c_int
                        & !(!(0 as ::core::ffi::c_int as Instruction) << 8 as ::core::ffi::c_int)
                            << 0 as ::core::ffi::c_int) as ::core::ffi::c_int
                        == 0 as ::core::ffi::c_int
                        || (inst >> 0 as ::core::ffi::c_int + 6 as ::core::ffi::c_int
                            & !(!(0 as ::core::ffi::c_int as Instruction) << 8 as ::core::ffi::c_int)
                                << 0 as ::core::ffi::c_int) as ::core::ffi::c_int
                            == 1 as ::core::ffi::c_int)
                    {
                        error(S, b"invalid bytecode in\0".as_ptr() as *const ::core::ffi::c_char);
                    }
                    if if (inst
                        >> 0 as ::core::ffi::c_int
                            + 6 as ::core::ffi::c_int
                            + 8 as ::core::ffi::c_int
                            + 9 as ::core::ffi::c_int
                        & !(!(0 as ::core::ffi::c_int as Instruction) << 9 as ::core::ffi::c_int)
                            << 0 as ::core::ffi::c_int) as ::core::ffi::c_int
                        & (1 as ::core::ffi::c_int) << 9 as ::core::ffi::c_int - 1 as ::core::ffi::c_int
                        != 0
                    {
                        ((inst
                            >> 0 as ::core::ffi::c_int
                                + 6 as ::core::ffi::c_int
                                + 8 as ::core::ffi::c_int
                                + 9 as ::core::ffi::c_int
                            & !(!(0 as ::core::ffi::c_int as Instruction) << 9 as ::core::ffi::c_int)
                                << 0 as ::core::ffi::c_int) as ::core::ffi::c_int
                            & !((1 as ::core::ffi::c_int)
                                << 9 as ::core::ffi::c_int - 1 as ::core::ffi::c_int)
                            < (*f).sizek) as ::core::ffi::c_int
                    } else {
                        (((inst
                            >> 0 as ::core::ffi::c_int
                                + 6 as ::core::ffi::c_int
                                + 8 as ::core::ffi::c_int
                                + 9 as ::core::ffi::c_int
                            & !(!(0 as ::core::ffi::c_int as Instruction) << 9 as ::core::ffi::c_int)
                                << 0 as ::core::ffi::c_int) as ::core::ffi::c_int)
                            < (*f).maxstacksize as ::core::ffi::c_int)
                            as ::core::ffi::c_int
                    } == 0
                    {
                        error(S, b"invalid bytecode in\0".as_ptr() as *const ::core::ffi::c_char);
                    }
                    if if (inst
                        >> 0 as ::core::ffi::c_int + 6 as ::core::ffi::c_int + 8 as ::core::ffi::c_int
                        & !(!(0 as ::core::ffi::c_int as Instruction) << 9 as ::core::ffi::c_int)
                            << 0 as ::core::ffi::c_int) as ::core::ffi::c_int
                        & (1 as ::core::ffi::c_int) << 9 as ::core::ffi::c_int - 1 as ::core::ffi::c_int
                        != 0
                    {
                        ((inst >> 0 as ::core::ffi::c_int + 6 as ::core::ffi::c_int + 8 as ::core::ffi::c_int
                            & !(!(0 as ::core::ffi::c_int as Instruction) << 9 as ::core::ffi::c_int)
                                << 0 as ::core::ffi::c_int) as ::core::ffi::c_int
                            & !((1 as ::core::ffi::c_int)
                                << 9 as ::core::ffi::c_int - 1 as ::core::ffi::c_int)
                            < (*f).sizek) as ::core::ffi::c_int
                    } else {
                        (((inst
                            >> 0 as ::core::ffi::c_int + 6 as ::core::ffi::c_int + 8 as ::core::ffi::c_int
                            & !(!(0 as ::core::ffi::c_int as Instruction) << 9 as ::core::ffi::c_int)
                                << 0 as ::core::ffi::c_int) as ::core::ffi::c_int)
                            < (*f).maxstacksize as ::core::ffi::c_int)
                            as ::core::ffi::c_int
                    } == 0
                    {
                        error(S, b"invalid bytecode in\0".as_ptr() as *const ::core::ffi::c_char);
                    }
                    i = i.wrapping_add(1);
                    inst = *(*f).code.offset(i as isize);
                    if !((inst >> 0 as ::core::ffi::c_int
                        & !(!(0 as ::core::ffi::c_int as Instruction) << 6 as ::core::ffi::c_int)
                            << 0 as ::core::ffi::c_int) as OpCode
                        as ::core::ffi::c_uint
                        == OP_JMP as ::core::ffi::c_int as ::core::ffi::c_uint)
                    {
                        error(S, b"invalid bytecode in\0".as_ptr() as *const ::core::ffi::c_char);
                    }
                    verify_jump(S, i as ::core::ffi::c_int, inst, f);
                    verify_pc_increment(S, i as ::core::ffi::c_int, f);
                    c2rust_current_block_237 = 3620302738604709257;
                }
                27 => {
                    if !(((inst >> 0 as ::core::ffi::c_int + 6 as ::core::ffi::c_int
                        & !(!(0 as ::core::ffi::c_int as Instruction) << 8 as ::core::ffi::c_int)
                            << 0 as ::core::ffi::c_int) as ::core::ffi::c_int)
                        < (*f).maxstacksize as ::core::ffi::c_int)
                    {
                        error(S, b"invalid bytecode in\0".as_ptr() as *const ::core::ffi::c_char);
                    }
                    if !((inst >> 0 as ::core::ffi::c_int + 6 as ::core::ffi::c_int + 8 as ::core::ffi::c_int
                        & !(!(0 as ::core::ffi::c_int as Instruction) << 9 as ::core::ffi::c_int)
                            << 0 as ::core::ffi::c_int) as ::core::ffi::c_int
                        == 0 as ::core::ffi::c_int
                        || (inst
                            >> 0 as ::core::ffi::c_int + 6 as ::core::ffi::c_int + 8 as ::core::ffi::c_int
                            & !(!(0 as ::core::ffi::c_int as Instruction) << 9 as ::core::ffi::c_int)
                                << 0 as ::core::ffi::c_int) as ::core::ffi::c_int
                            == 1 as ::core::ffi::c_int)
                    {
                        error(S, b"invalid bytecode in\0".as_ptr() as *const ::core::ffi::c_char);
                    }
                    i = i.wrapping_add(1);
                    inst = *(*f).code.offset(i as isize);
                    if !((inst >> 0 as ::core::ffi::c_int
                        & !(!(0 as ::core::ffi::c_int as Instruction) << 6 as ::core::ffi::c_int)
                            << 0 as ::core::ffi::c_int) as OpCode
                        as ::core::ffi::c_uint
                        == OP_JMP as ::core::ffi::c_int as ::core::ffi::c_uint)
                    {
                        error(S, b"invalid bytecode in\0".as_ptr() as *const ::core::ffi::c_char);
                    }
                    verify_jump(S, i as ::core::ffi::c_int, inst, f);
                    verify_pc_increment(S, i as ::core::ffi::c_int, f);
                    c2rust_current_block_237 = 3620302738604709257;
                }
                28 => {
                    if !(((inst >> 0 as ::core::ffi::c_int + 6 as ::core::ffi::c_int
                        & !(!(0 as ::core::ffi::c_int as Instruction) << 8 as ::core::ffi::c_int)
                            << 0 as ::core::ffi::c_int) as ::core::ffi::c_int)
                        < (*f).maxstacksize as ::core::ffi::c_int)
                    {
                        error(S, b"invalid bytecode in\0".as_ptr() as *const ::core::ffi::c_char);
                    }
                    if !(((inst
                        >> 0 as ::core::ffi::c_int
                            + 6 as ::core::ffi::c_int
                            + 8 as ::core::ffi::c_int
                            + 9 as ::core::ffi::c_int
                        & !(!(0 as ::core::ffi::c_int as Instruction) << 9 as ::core::ffi::c_int)
                            << 0 as ::core::ffi::c_int) as ::core::ffi::c_int)
                        < (*f).maxstacksize as ::core::ffi::c_int)
                    {
                        error(S, b"invalid bytecode in\0".as_ptr() as *const ::core::ffi::c_char);
                    }
                    if !((inst >> 0 as ::core::ffi::c_int + 6 as ::core::ffi::c_int + 8 as ::core::ffi::c_int
                        & !(!(0 as ::core::ffi::c_int as Instruction) << 9 as ::core::ffi::c_int)
                            << 0 as ::core::ffi::c_int) as ::core::ffi::c_int
                        == 0 as ::core::ffi::c_int
                        || (inst
                            >> 0 as ::core::ffi::c_int + 6 as ::core::ffi::c_int + 8 as ::core::ffi::c_int
                            & !(!(0 as ::core::ffi::c_int as Instruction) << 9 as ::core::ffi::c_int)
                                << 0 as ::core::ffi::c_int) as ::core::ffi::c_int
                            == 1 as ::core::ffi::c_int)
                    {
                        error(S, b"invalid bytecode in\0".as_ptr() as *const ::core::ffi::c_char);
                    }
                    i = i.wrapping_add(1);
                    inst = *(*f).code.offset(i as isize);
                    if !((inst >> 0 as ::core::ffi::c_int
                        & !(!(0 as ::core::ffi::c_int as Instruction) << 6 as ::core::ffi::c_int)
                            << 0 as ::core::ffi::c_int) as OpCode
                        as ::core::ffi::c_uint
                        == OP_JMP as ::core::ffi::c_int as ::core::ffi::c_uint)
                    {
                        error(S, b"invalid bytecode in\0".as_ptr() as *const ::core::ffi::c_char);
                    }
                    verify_jump(S, i as ::core::ffi::c_int, inst, f);
                    verify_pc_increment(S, i as ::core::ffi::c_int, f);
                    c2rust_current_block_237 = 3620302738604709257;
                }
                29 => {
                    if (inst >> 0 as ::core::ffi::c_int + 6 as ::core::ffi::c_int + 8 as ::core::ffi::c_int
                        & !(!(0 as ::core::ffi::c_int as Instruction) << 9 as ::core::ffi::c_int)
                            << 0 as ::core::ffi::c_int) as ::core::ffi::c_int
                        == 0 as ::core::ffi::c_int
                        || (inst
                            >> 0 as ::core::ffi::c_int + 6 as ::core::ffi::c_int + 8 as ::core::ffi::c_int
                            & !(!(0 as ::core::ffi::c_int as Instruction) << 9 as ::core::ffi::c_int)
                                << 0 as ::core::ffi::c_int) as ::core::ffi::c_int
                            == 1 as ::core::ffi::c_int
                    {
                        if !(((inst >> 0 as ::core::ffi::c_int + 6 as ::core::ffi::c_int
                            & !(!(0 as ::core::ffi::c_int as Instruction) << 8 as ::core::ffi::c_int)
                                << 0 as ::core::ffi::c_int)
                            as ::core::ffi::c_int)
                            < (*f).maxstacksize as ::core::ffi::c_int)
                        {
                            error(S, b"invalid bytecode in\0".as_ptr() as *const ::core::ffi::c_char);
                        }
                    } else if !(((inst >> 0 as ::core::ffi::c_int + 6 as ::core::ffi::c_int
                        & !(!(0 as ::core::ffi::c_int as Instruction) << 8 as ::core::ffi::c_int)
                            << 0 as ::core::ffi::c_int)
                        as ::core::ffi::c_int
                        + (inst
                            >> 0 as ::core::ffi::c_int + 6 as ::core::ffi::c_int + 8 as ::core::ffi::c_int
                            & !(!(0 as ::core::ffi::c_int as Instruction) << 9 as ::core::ffi::c_int)
                                << 0 as ::core::ffi::c_int) as ::core::ffi::c_int
                        - 2 as ::core::ffi::c_int)
                        < (*f).maxstacksize as ::core::ffi::c_int)
                    {
                        error(S, b"invalid bytecode in\0".as_ptr() as *const ::core::ffi::c_char);
                    }
                    c2rust_current_block_237 = 4324635166410071367;
                }
                30 => {
                    c2rust_current_block_237 = 4324635166410071367;
                }
                31 => {
                    if (inst
                        >> 0 as ::core::ffi::c_int
                            + 6 as ::core::ffi::c_int
                            + 8 as ::core::ffi::c_int
                            + 9 as ::core::ffi::c_int
                        & !(!(0 as ::core::ffi::c_int as Instruction) << 9 as ::core::ffi::c_int)
                            << 0 as ::core::ffi::c_int) as ::core::ffi::c_int
                        == 0 as ::core::ffi::c_int
                    {
                        if !(((inst >> 0 as ::core::ffi::c_int + 6 as ::core::ffi::c_int
                            & !(!(0 as ::core::ffi::c_int as Instruction) << 8 as ::core::ffi::c_int)
                                << 0 as ::core::ffi::c_int)
                            as ::core::ffi::c_int)
                            < (*f).maxstacksize as ::core::ffi::c_int)
                        {
                            error(S, b"invalid bytecode in\0".as_ptr() as *const ::core::ffi::c_char);
                        }
                    } else if (inst
                        >> 0 as ::core::ffi::c_int
                            + 6 as ::core::ffi::c_int
                            + 8 as ::core::ffi::c_int
                            + 9 as ::core::ffi::c_int
                        & !(!(0 as ::core::ffi::c_int as Instruction) << 9 as ::core::ffi::c_int)
                            << 0 as ::core::ffi::c_int) as ::core::ffi::c_int
                        != 1 as ::core::ffi::c_int
                    {
                        if !(((inst >> 0 as ::core::ffi::c_int + 6 as ::core::ffi::c_int
                            & !(!(0 as ::core::ffi::c_int as Instruction) << 8 as ::core::ffi::c_int)
                                << 0 as ::core::ffi::c_int)
                            as ::core::ffi::c_int
                            + (inst
                                >> 0 as ::core::ffi::c_int
                                    + 6 as ::core::ffi::c_int
                                    + 8 as ::core::ffi::c_int
                                    + 9 as ::core::ffi::c_int
                                & !(!(0 as ::core::ffi::c_int as Instruction) << 9 as ::core::ffi::c_int)
                                    << 0 as ::core::ffi::c_int)
                                as ::core::ffi::c_int
                            - 2 as ::core::ffi::c_int)
                            < (*f).maxstacksize as ::core::ffi::c_int)
                        {
                            error(S, b"invalid bytecode in\0".as_ptr() as *const ::core::ffi::c_char);
                        }
                    }
                    c2rust_current_block_237 = 3620302738604709257;
                }
                32 => {
                    if !(((inst >> 0 as ::core::ffi::c_int + 6 as ::core::ffi::c_int
                        & !(!(0 as ::core::ffi::c_int as Instruction) << 8 as ::core::ffi::c_int)
                            << 0 as ::core::ffi::c_int) as ::core::ffi::c_int
                        + 3 as ::core::ffi::c_int)
                        < (*f).maxstacksize as ::core::ffi::c_int)
                    {
                        error(S, b"invalid bytecode in\0".as_ptr() as *const ::core::ffi::c_char);
                    }
                    verify_jump(S, i as ::core::ffi::c_int, inst, f);
                    c2rust_current_block_237 = 3620302738604709257;
                }
                33 => {
                    if !(((inst >> 0 as ::core::ffi::c_int + 6 as ::core::ffi::c_int
                        & !(!(0 as ::core::ffi::c_int as Instruction) << 8 as ::core::ffi::c_int)
                            << 0 as ::core::ffi::c_int) as ::core::ffi::c_int
                        + 2 as ::core::ffi::c_int)
                        < (*f).maxstacksize as ::core::ffi::c_int)
                    {
                        error(S, b"invalid bytecode in\0".as_ptr() as *const ::core::ffi::c_char);
                    }
                    verify_jump(S, i as ::core::ffi::c_int, inst, f);
                    c2rust_current_block_237 = 3620302738604709257;
                }
                34 => {
                    if !(((inst >> 0 as ::core::ffi::c_int + 6 as ::core::ffi::c_int
                        & !(!(0 as ::core::ffi::c_int as Instruction) << 8 as ::core::ffi::c_int)
                            << 0 as ::core::ffi::c_int) as ::core::ffi::c_int)
                        < (*f).maxstacksize as ::core::ffi::c_int)
                    {
                        error(S, b"invalid bytecode in\0".as_ptr() as *const ::core::ffi::c_char);
                    }
                    if !(((inst >> 0 as ::core::ffi::c_int + 6 as ::core::ffi::c_int
                        & !(!(0 as ::core::ffi::c_int as Instruction) << 8 as ::core::ffi::c_int)
                            << 0 as ::core::ffi::c_int) as ::core::ffi::c_int
                        + 3 as ::core::ffi::c_int)
                        < (*f).maxstacksize as ::core::ffi::c_int)
                    {
                        error(S, b"invalid bytecode in\0".as_ptr() as *const ::core::ffi::c_char);
                    }
                    if !((inst >> 0 as ::core::ffi::c_int + 6 as ::core::ffi::c_int + 8 as ::core::ffi::c_int
                        & !(!(0 as ::core::ffi::c_int as Instruction) << 9 as ::core::ffi::c_int)
                            << 0 as ::core::ffi::c_int) as ::core::ffi::c_int
                        > 0 as ::core::ffi::c_int)
                    {
                        error(S, b"invalid bytecode in\0".as_ptr() as *const ::core::ffi::c_char);
                    }
                    if !(((inst >> 0 as ::core::ffi::c_int + 6 as ::core::ffi::c_int
                        & !(!(0 as ::core::ffi::c_int as Instruction) << 8 as ::core::ffi::c_int)
                            << 0 as ::core::ffi::c_int) as ::core::ffi::c_int
                        + (inst
                            >> 0 as ::core::ffi::c_int + 6 as ::core::ffi::c_int + 8 as ::core::ffi::c_int
                            & !(!(0 as ::core::ffi::c_int as Instruction) << 9 as ::core::ffi::c_int)
                                << 0 as ::core::ffi::c_int) as ::core::ffi::c_int
                        + 2 as ::core::ffi::c_int)
                        < (*f).maxstacksize as ::core::ffi::c_int)
                    {
                        error(S, b"invalid bytecode in\0".as_ptr() as *const ::core::ffi::c_char);
                    }
                    i = i.wrapping_add(1);
                    inst = *(*f).code.offset(i as isize);
                    if !((inst >> 0 as ::core::ffi::c_int
                        & !(!(0 as ::core::ffi::c_int as Instruction) << 6 as ::core::ffi::c_int)
                            << 0 as ::core::ffi::c_int) as OpCode
                        as ::core::ffi::c_uint
                        == OP_TFORLOOP as ::core::ffi::c_int as ::core::ffi::c_uint)
                    {
                        error(S, b"invalid bytecode in\0".as_ptr() as *const ::core::ffi::c_char);
                    }
                    if !(((inst >> 0 as ::core::ffi::c_int + 6 as ::core::ffi::c_int
                        & !(!(0 as ::core::ffi::c_int as Instruction) << 8 as ::core::ffi::c_int)
                            << 0 as ::core::ffi::c_int) as ::core::ffi::c_int
                        + 1 as ::core::ffi::c_int)
                        < (*f).maxstacksize as ::core::ffi::c_int)
                    {
                        error(S, b"invalid bytecode in\0".as_ptr() as *const ::core::ffi::c_char);
                    }
                    verify_jump(S, i as ::core::ffi::c_int, inst, f);
                    c2rust_current_block_237 = 3620302738604709257;
                }
                36 => {
                    if !(((inst >> 0 as ::core::ffi::c_int + 6 as ::core::ffi::c_int
                        & !(!(0 as ::core::ffi::c_int as Instruction) << 8 as ::core::ffi::c_int)
                            << 0 as ::core::ffi::c_int) as ::core::ffi::c_int)
                        < (*f).maxstacksize as ::core::ffi::c_int)
                    {
                        error(S, b"invalid bytecode in\0".as_ptr() as *const ::core::ffi::c_char);
                    }
                    if (inst
                        >> 0 as ::core::ffi::c_int
                            + 6 as ::core::ffi::c_int
                            + 8 as ::core::ffi::c_int
                            + 9 as ::core::ffi::c_int
                        & !(!(0 as ::core::ffi::c_int as Instruction) << 9 as ::core::ffi::c_int)
                            << 0 as ::core::ffi::c_int) as ::core::ffi::c_int
                        != 0 as ::core::ffi::c_int
                    {
                        if !(((inst >> 0 as ::core::ffi::c_int + 6 as ::core::ffi::c_int
                            & !(!(0 as ::core::ffi::c_int as Instruction) << 8 as ::core::ffi::c_int)
                                << 0 as ::core::ffi::c_int)
                            as ::core::ffi::c_int
                            + (inst
                                >> 0 as ::core::ffi::c_int
                                    + 6 as ::core::ffi::c_int
                                    + 8 as ::core::ffi::c_int
                                    + 9 as ::core::ffi::c_int
                                & !(!(0 as ::core::ffi::c_int as Instruction) << 9 as ::core::ffi::c_int)
                                    << 0 as ::core::ffi::c_int)
                                as ::core::ffi::c_int)
                            < (*f).maxstacksize as ::core::ffi::c_int)
                        {
                            error(S, b"invalid bytecode in\0".as_ptr() as *const ::core::ffi::c_char);
                        }
                    }
                    if (inst >> 0 as ::core::ffi::c_int + 6 as ::core::ffi::c_int + 8 as ::core::ffi::c_int
                        & !(!(0 as ::core::ffi::c_int as Instruction) << 9 as ::core::ffi::c_int)
                            << 0 as ::core::ffi::c_int) as ::core::ffi::c_int
                        == 0 as ::core::ffi::c_int
                    {
                        i = i.wrapping_add(1);
                        inst = *(*f).code.offset(i as isize);
                        if !((inst >> 0 as ::core::ffi::c_int
                            & !(!(0 as ::core::ffi::c_int as Instruction) << 6 as ::core::ffi::c_int)
                                << 0 as ::core::ffi::c_int) as OpCode
                            as ::core::ffi::c_uint
                            == OP_EXTRAARG as ::core::ffi::c_int as ::core::ffi::c_uint)
                        {
                            error(S, b"invalid bytecode in\0".as_ptr() as *const ::core::ffi::c_char);
                        }
                    }
                    c2rust_current_block_237 = 3620302738604709257;
                }
                37 => {
                    if !(((inst >> 0 as ::core::ffi::c_int + 6 as ::core::ffi::c_int
                        & !(!(0 as ::core::ffi::c_int as Instruction) << 8 as ::core::ffi::c_int)
                            << 0 as ::core::ffi::c_int) as ::core::ffi::c_int)
                        < (*f).maxstacksize as ::core::ffi::c_int)
                    {
                        error(S, b"invalid bytecode in\0".as_ptr() as *const ::core::ffi::c_char);
                    }
                    if !(((inst
                        >> 0 as ::core::ffi::c_int + 6 as ::core::ffi::c_int + 8 as ::core::ffi::c_int
                        & !(!(0 as ::core::ffi::c_int as Instruction)
                            << 9 as ::core::ffi::c_int + 9 as ::core::ffi::c_int)
                            << 0 as ::core::ffi::c_int) as ::core::ffi::c_int)
                        < (*f).sizep)
                    {
                        error(S, b"invalid bytecode in\0".as_ptr() as *const ::core::ffi::c_char);
                    }
                    c2rust_current_block_237 = 3620302738604709257;
                }
                38 => {
                    if !(((inst >> 0 as ::core::ffi::c_int + 6 as ::core::ffi::c_int
                        & !(!(0 as ::core::ffi::c_int as Instruction) << 8 as ::core::ffi::c_int)
                            << 0 as ::core::ffi::c_int) as ::core::ffi::c_int)
                        < (*f).maxstacksize as ::core::ffi::c_int)
                    {
                        error(S, b"invalid bytecode in\0".as_ptr() as *const ::core::ffi::c_char);
                    }
                    if (inst
                        >> 0 as ::core::ffi::c_int
                            + 6 as ::core::ffi::c_int
                            + 8 as ::core::ffi::c_int
                            + 9 as ::core::ffi::c_int
                        & !(!(0 as ::core::ffi::c_int as Instruction) << 9 as ::core::ffi::c_int)
                            << 0 as ::core::ffi::c_int) as ::core::ffi::c_int
                        != 0 as ::core::ffi::c_int
                    {
                        if !((inst
                            >> 0 as ::core::ffi::c_int
                                + 6 as ::core::ffi::c_int
                                + 8 as ::core::ffi::c_int
                                + 9 as ::core::ffi::c_int
                            & !(!(0 as ::core::ffi::c_int as Instruction) << 9 as ::core::ffi::c_int)
                                << 0 as ::core::ffi::c_int)
                            as ::core::ffi::c_int
                            != 1 as ::core::ffi::c_int)
                        {
                            error(S, b"invalid bytecode in\0".as_ptr() as *const ::core::ffi::c_char);
                        }
                        if !(((inst >> 0 as ::core::ffi::c_int + 6 as ::core::ffi::c_int
                            & !(!(0 as ::core::ffi::c_int as Instruction) << 8 as ::core::ffi::c_int)
                                << 0 as ::core::ffi::c_int)
                            as ::core::ffi::c_int
                            + (inst
                                >> 0 as ::core::ffi::c_int
                                    + 6 as ::core::ffi::c_int
                                    + 8 as ::core::ffi::c_int
                                    + 9 as ::core::ffi::c_int
                                & !(!(0 as ::core::ffi::c_int as Instruction) << 9 as ::core::ffi::c_int)
                                    << 0 as ::core::ffi::c_int)
                                as ::core::ffi::c_int
                            - 2 as ::core::ffi::c_int)
                            < (*f).maxstacksize as ::core::ffi::c_int)
                        {
                            error(S, b"invalid bytecode in\0".as_ptr() as *const ::core::ffi::c_char);
                        }
                    }
                    c2rust_current_block_237 = 3620302738604709257;
                }
                35 | 39 | _ => {
                    if 0 as ::core::ffi::c_int == 0 {
                        error(S, b"invalid bytecode in\0".as_ptr() as *const ::core::ffi::c_char);
                    }
                    c2rust_current_block_237 = 3620302738604709257;
                }
            }
            match c2rust_current_block_237 {
                4075303062396226477 => {
                    if !(((inst >> 0 as ::core::ffi::c_int + 6 as ::core::ffi::c_int
                        & !(!(0 as ::core::ffi::c_int as Instruction) << 8 as ::core::ffi::c_int)
                            << 0 as ::core::ffi::c_int) as ::core::ffi::c_int)
                        < (*f).maxstacksize as ::core::ffi::c_int)
                    {
                        error(S, b"invalid bytecode in\0".as_ptr() as *const ::core::ffi::c_char);
                    }
                    if !(((inst
                        >> 0 as ::core::ffi::c_int
                            + 6 as ::core::ffi::c_int
                            + 8 as ::core::ffi::c_int
                            + 9 as ::core::ffi::c_int
                        & !(!(0 as ::core::ffi::c_int as Instruction) << 9 as ::core::ffi::c_int)
                            << 0 as ::core::ffi::c_int) as ::core::ffi::c_int)
                        < (*f).maxstacksize as ::core::ffi::c_int)
                    {
                        error(S, b"invalid bytecode in\0".as_ptr() as *const ::core::ffi::c_char);
                    }
                    if if (inst
                        >> 0 as ::core::ffi::c_int + 6 as ::core::ffi::c_int + 8 as ::core::ffi::c_int
                        & !(!(0 as ::core::ffi::c_int as Instruction) << 9 as ::core::ffi::c_int)
                            << 0 as ::core::ffi::c_int) as ::core::ffi::c_int
                        & (1 as ::core::ffi::c_int) << 9 as ::core::ffi::c_int - 1 as ::core::ffi::c_int
                        != 0
                    {
                        ((inst >> 0 as ::core::ffi::c_int + 6 as ::core::ffi::c_int + 8 as ::core::ffi::c_int
                            & !(!(0 as ::core::ffi::c_int as Instruction) << 9 as ::core::ffi::c_int)
                                << 0 as ::core::ffi::c_int) as ::core::ffi::c_int
                            & !((1 as ::core::ffi::c_int)
                                << 9 as ::core::ffi::c_int - 1 as ::core::ffi::c_int)
                            < (*f).sizek) as ::core::ffi::c_int
                    } else {
                        (((inst
                            >> 0 as ::core::ffi::c_int + 6 as ::core::ffi::c_int + 8 as ::core::ffi::c_int
                            & !(!(0 as ::core::ffi::c_int as Instruction) << 9 as ::core::ffi::c_int)
                                << 0 as ::core::ffi::c_int) as ::core::ffi::c_int)
                            < (*f).maxstacksize as ::core::ffi::c_int)
                            as ::core::ffi::c_int
                    } == 0
                    {
                        error(S, b"invalid bytecode in\0".as_ptr() as *const ::core::ffi::c_char);
                    }
                }
                4324635166410071367 => {
                    if (inst
                        >> 0 as ::core::ffi::c_int
                            + 6 as ::core::ffi::c_int
                            + 8 as ::core::ffi::c_int
                            + 9 as ::core::ffi::c_int
                        & !(!(0 as ::core::ffi::c_int as Instruction) << 9 as ::core::ffi::c_int)
                            << 0 as ::core::ffi::c_int) as ::core::ffi::c_int
                        == 0 as ::core::ffi::c_int
                        || (inst
                            >> 0 as ::core::ffi::c_int
                                + 6 as ::core::ffi::c_int
                                + 8 as ::core::ffi::c_int
                                + 9 as ::core::ffi::c_int
                            & !(!(0 as ::core::ffi::c_int as Instruction) << 9 as ::core::ffi::c_int)
                                << 0 as ::core::ffi::c_int) as ::core::ffi::c_int
                            == 1 as ::core::ffi::c_int
                    {
                        if !(((inst >> 0 as ::core::ffi::c_int + 6 as ::core::ffi::c_int
                            & !(!(0 as ::core::ffi::c_int as Instruction) << 8 as ::core::ffi::c_int)
                                << 0 as ::core::ffi::c_int)
                            as ::core::ffi::c_int)
                            < (*f).maxstacksize as ::core::ffi::c_int)
                        {
                            error(S, b"invalid bytecode in\0".as_ptr() as *const ::core::ffi::c_char);
                        }
                    } else if !(((inst >> 0 as ::core::ffi::c_int + 6 as ::core::ffi::c_int
                        & !(!(0 as ::core::ffi::c_int as Instruction) << 8 as ::core::ffi::c_int)
                            << 0 as ::core::ffi::c_int)
                        as ::core::ffi::c_int
                        + (inst
                            >> 0 as ::core::ffi::c_int
                                + 6 as ::core::ffi::c_int
                                + 8 as ::core::ffi::c_int
                                + 9 as ::core::ffi::c_int
                            & !(!(0 as ::core::ffi::c_int as Instruction) << 9 as ::core::ffi::c_int)
                                << 0 as ::core::ffi::c_int) as ::core::ffi::c_int
                        - 1 as ::core::ffi::c_int)
                        < (*f).maxstacksize as ::core::ffi::c_int)
                    {
                        error(S, b"invalid bytecode in\0".as_ptr() as *const ::core::ffi::c_char);
                    }
                }
                _ => {}
            }
            i = i.wrapping_add(1);
        }
    }
}
unsafe extern "C" fn LoadBlock(mut S: *mut LoadState, mut b: *mut ::core::ffi::c_void, mut size: size_t) {
    unsafe {
        if luaZ_read((*S).Z, b, size) != 0 as size_t {
            error(S, b"truncated\0".as_ptr() as *const ::core::ffi::c_char);
        }
    }
}
unsafe extern "C" fn LoadChar(mut S: *mut LoadState) -> ::core::ffi::c_int {
    unsafe {
        let mut x: ::core::ffi::c_char = 0;
        LoadBlock(
            S,
            &raw mut x as *mut ::core::ffi::c_void,
            (1 as size_t).wrapping_mul(::core::mem::size_of::<::core::ffi::c_char>() as size_t),
        );
        return x as ::core::ffi::c_int;
    }
}
unsafe extern "C" fn LoadInt(mut S: *mut LoadState) -> ::core::ffi::c_int {
    unsafe {
        let mut x: ::core::ffi::c_int = 0;
        LoadBlock(
            S,
            &raw mut x as *mut ::core::ffi::c_void,
            (1 as size_t).wrapping_mul(::core::mem::size_of::<::core::ffi::c_int>() as size_t),
        );
        if x < 0 as ::core::ffi::c_int {
            error(S, b"corrupted\0".as_ptr() as *const ::core::ffi::c_char);
        }
        return x;
    }
}
unsafe extern "C" fn LoadNumber(mut S: *mut LoadState) -> lua_Number {
    unsafe {
        let mut x: lua_Number = 0.;
        LoadBlock(
            S,
            &raw mut x as *mut ::core::ffi::c_void,
            (1 as size_t).wrapping_mul(::core::mem::size_of::<lua_Number>() as size_t),
        );
        return x;
    }
}
unsafe extern "C" fn LoadString(mut S: *mut LoadState) -> *mut TString {
    unsafe {
        let mut size: size_t = 0;
        LoadBlock(
            S,
            &raw mut size as *mut ::core::ffi::c_void,
            (1 as size_t).wrapping_mul(::core::mem::size_of::<size_t>() as size_t),
        );
        if size == 0 as size_t {
            return luaS_newlstr((*S).L, b"\0".as_ptr() as *const ::core::ffi::c_char, 0 as size_t);
        } else {
            let mut s: *mut ::core::ffi::c_char = luaZ_openspace((*S).L, (*S).b, size);
            LoadBlock(
                S,
                s as *mut ::core::ffi::c_void,
                size.wrapping_mul(::core::mem::size_of::<::core::ffi::c_char>() as size_t),
            );
            return luaS_newlstr((*S).L, s, size.wrapping_sub(1 as size_t));
        };
    }
}
unsafe extern "C" fn LoadCode(mut S: *mut LoadState, mut f: *mut Proto) {
    unsafe {
        let mut n: ::core::ffi::c_int = LoadInt(S);
        if !(n > 0 as ::core::ffi::c_int) {
            error(S, b"invalid bytecode in\0".as_ptr() as *const ::core::ffi::c_char);
        }
        (*f).code = (if (n + 1 as ::core::ffi::c_int) as usize
            > (!(0 as ::core::ffi::c_int as size_t) as usize)
                .wrapping_sub(2 as usize)
                .wrapping_div(::core::mem::size_of::<Instruction>() as usize)
        {
            luaM_toobig((*S).L)
        } else {
            luaM_realloc_(
                (*S).L,
                ::core::ptr::null_mut::<::core::ffi::c_void>(),
                (0 as size_t).wrapping_mul(::core::mem::size_of::<Instruction>() as size_t),
                (n as size_t).wrapping_mul(::core::mem::size_of::<Instruction>() as size_t),
            )
        }) as *mut Instruction;
        (*f).sizecode = n;
        LoadBlock(
            S,
            (*f).code as *mut ::core::ffi::c_void,
            (n as size_t).wrapping_mul(::core::mem::size_of::<Instruction>() as size_t),
        );
    }
}
unsafe extern "C" fn LoadConstants(mut S: *mut LoadState, mut f: *mut Proto) {
    unsafe {
        let mut i: ::core::ffi::c_int = 0;
        let mut n: ::core::ffi::c_int = 0;
        n = LoadInt(S);
        (*f).k = (if (n + 1 as ::core::ffi::c_int) as usize
            > (!(0 as ::core::ffi::c_int as size_t) as usize)
                .wrapping_sub(2 as usize)
                .wrapping_div(::core::mem::size_of::<TValue>() as usize)
        {
            luaM_toobig((*S).L)
        } else {
            luaM_realloc_(
                (*S).L,
                ::core::ptr::null_mut::<::core::ffi::c_void>(),
                (0 as size_t).wrapping_mul(::core::mem::size_of::<TValue>() as size_t),
                (n as size_t).wrapping_mul(::core::mem::size_of::<TValue>() as size_t),
            )
        }) as *mut TValue;
        (*f).sizek = n;
        i = 0 as ::core::ffi::c_int;
        while i < n {
            (*(*f).k.offset(i as isize)).tt_ = 0 as ::core::ffi::c_int;
            i += 1;
        }
        i = 0 as ::core::ffi::c_int;
        while i < n {
            let mut o: *mut TValue = (*f).k.offset(i as isize) as *mut TValue;
            let mut t: ::core::ffi::c_int = LoadChar(S);
            match t {
                0 => {
                    (*o).tt_ = 0 as ::core::ffi::c_int;
                }
                1 => {
                    let mut io: *mut TValue = o;
                    (*io).value_.b = LoadChar(S);
                    (*io).tt_ = 1 as ::core::ffi::c_int;
                }
                3 => {
                    let mut io_0: *mut TValue = o;
                    (*io_0).value_.n = LoadNumber(S);
                    (*io_0).tt_ = 3 as ::core::ffi::c_int;
                }
                4 => {
                    let mut io_1: *mut TValue = o;
                    let mut x_: *mut TString = LoadString(S);
                    (*io_1).value_.gc = x_ as *mut GCObject;
                    (*io_1).tt_ = (*x_).tsv.tt as ::core::ffi::c_int
                        | (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int;
                    if !((*io_1).tt_ & (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int == 0 || {
                        debug_assert!(
                            (*io_1).tt_ & (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int != 0
                        );
                        (*io_1).tt_ & 0x3f as ::core::ffi::c_int
                            == (*(*io_1).value_.gc).gch.tt as ::core::ffi::c_int
                            && {
                                debug_assert!(
                                    (*io_1).tt_ & (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int != 0
                                );
                                ((*(*io_1).value_.gc).gch.marked as ::core::ffi::c_int
                                    ^ ((1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int
                                        | (1 as ::core::ffi::c_int) << 1 as ::core::ffi::c_int))
                                    & ((*(*(*S).L).l_G).currentwhite as ::core::ffi::c_int
                                        ^ ((1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int
                                            | (1 as ::core::ffi::c_int) << 1 as ::core::ffi::c_int))
                                    != 0
                            }
                    }) {
                        debug_assert!(0 as ::core::ffi::c_int != 0);
                    }
                }
                _ => {
                    if 0 as ::core::ffi::c_int == 0 {
                        error(S, b"invalid bytecode in\0".as_ptr() as *const ::core::ffi::c_char);
                    }
                }
            }
            i += 1;
        }
        n = LoadInt(S);
        (*f).p = (if (n + 1 as ::core::ffi::c_int) as usize
            > (!(0 as ::core::ffi::c_int as size_t) as usize)
                .wrapping_sub(2 as usize)
                .wrapping_div(::core::mem::size_of::<*mut Proto>() as usize)
        {
            luaM_toobig((*S).L)
        } else {
            luaM_realloc_(
                (*S).L,
                ::core::ptr::null_mut::<::core::ffi::c_void>(),
                (0 as size_t).wrapping_mul(::core::mem::size_of::<*mut Proto>() as size_t),
                (n as size_t).wrapping_mul(::core::mem::size_of::<*mut Proto>() as size_t),
            )
        }) as *mut *mut Proto as *mut *mut Proto;
        (*f).sizep = n;
        i = 0 as ::core::ffi::c_int;
        while i < n {
            let ref mut c2rust_fresh3 = *(*f).p.offset(i as isize);
            *c2rust_fresh3 = ::core::ptr::null_mut::<Proto>();
            i += 1;
        }
        i = 0 as ::core::ffi::c_int;
        while i < n {
            let ref mut c2rust_fresh4 = *(*f).p.offset(i as isize);
            *c2rust_fresh4 = luaF_newproto((*S).L) as *mut Proto;
            LoadFunction(S, *(*f).p.offset(i as isize) as *mut Proto);
            i += 1;
        }
    }
}
unsafe extern "C" fn LoadUpvalues(mut S: *mut LoadState, mut f: *mut Proto) {
    unsafe {
        let mut i: ::core::ffi::c_int = 0;
        let mut n: ::core::ffi::c_int = 0;
        n = LoadInt(S);
        (*f).upvalues = (if (n + 1 as ::core::ffi::c_int) as usize
            > (!(0 as ::core::ffi::c_int as size_t) as usize)
                .wrapping_sub(2 as usize)
                .wrapping_div(::core::mem::size_of::<Upvaldesc>() as usize)
        {
            luaM_toobig((*S).L)
        } else {
            luaM_realloc_(
                (*S).L,
                ::core::ptr::null_mut::<::core::ffi::c_void>(),
                (0 as size_t).wrapping_mul(::core::mem::size_of::<Upvaldesc>() as size_t),
                (n as size_t).wrapping_mul(::core::mem::size_of::<Upvaldesc>() as size_t),
            )
        }) as *mut Upvaldesc;
        (*f).sizeupvalues = n;
        i = 0 as ::core::ffi::c_int;
        while i < n {
            let ref mut c2rust_fresh2 = (*(*f).upvalues.offset(i as isize)).name;
            *c2rust_fresh2 = ::core::ptr::null_mut::<TString>();
            i += 1;
        }
        i = 0 as ::core::ffi::c_int;
        while i < n {
            (*(*f).upvalues.offset(i as isize)).instack = LoadChar(S) as lu_byte;
            (*(*f).upvalues.offset(i as isize)).idx = LoadChar(S) as lu_byte;
            i += 1;
        }
    }
}
unsafe extern "C" fn LoadDebug(mut S: *mut LoadState, mut f: *mut Proto) {
    unsafe {
        let mut i: ::core::ffi::c_int = 0;
        let mut n: ::core::ffi::c_int = 0;
        (*f).source = LoadString(S);
        n = LoadInt(S);
        (*f).lineinfo = (if (n + 1 as ::core::ffi::c_int) as usize
            > (!(0 as ::core::ffi::c_int as size_t) as usize)
                .wrapping_sub(2 as usize)
                .wrapping_div(::core::mem::size_of::<::core::ffi::c_int>() as usize)
        {
            luaM_toobig((*S).L)
        } else {
            luaM_realloc_(
                (*S).L,
                ::core::ptr::null_mut::<::core::ffi::c_void>(),
                (0 as size_t).wrapping_mul(::core::mem::size_of::<::core::ffi::c_int>() as size_t),
                (n as size_t).wrapping_mul(::core::mem::size_of::<::core::ffi::c_int>() as size_t),
            )
        }) as *mut ::core::ffi::c_int;
        (*f).sizelineinfo = n;
        LoadBlock(
            S,
            (*f).lineinfo as *mut ::core::ffi::c_void,
            (n as size_t).wrapping_mul(::core::mem::size_of::<::core::ffi::c_int>() as size_t),
        );
        n = LoadInt(S);
        (*f).locvars = (if (n + 1 as ::core::ffi::c_int) as usize
            > (!(0 as ::core::ffi::c_int as size_t) as usize)
                .wrapping_sub(2 as usize)
                .wrapping_div(::core::mem::size_of::<LocVar>() as usize)
        {
            luaM_toobig((*S).L)
        } else {
            luaM_realloc_(
                (*S).L,
                ::core::ptr::null_mut::<::core::ffi::c_void>(),
                (0 as size_t).wrapping_mul(::core::mem::size_of::<LocVar>() as size_t),
                (n as size_t).wrapping_mul(::core::mem::size_of::<LocVar>() as size_t),
            )
        }) as *mut LocVar;
        (*f).sizelocvars = n;
        i = 0 as ::core::ffi::c_int;
        while i < n {
            let ref mut c2rust_fresh0 = (*(*f).locvars.offset(i as isize)).varname;
            *c2rust_fresh0 = LoadString(S);
            (*(*f).locvars.offset(i as isize)).startpc = LoadInt(S);
            (*(*f).locvars.offset(i as isize)).endpc = LoadInt(S);
            i += 1;
        }
        n = LoadInt(S);
        i = 0 as ::core::ffi::c_int;
        while i < n {
            let ref mut c2rust_fresh1 = (*(*f).upvalues.offset(i as isize)).name;
            *c2rust_fresh1 = LoadString(S);
            i += 1;
        }
    }
}
unsafe extern "C" fn LoadFunction(mut S: *mut LoadState, mut f: *mut Proto) {
    unsafe {
        (*f).linedefined = LoadInt(S);
        (*f).lastlinedefined = LoadInt(S);
        (*f).numparams = LoadChar(S) as lu_byte;
        (*f).is_vararg = LoadChar(S) as lu_byte;
        (*f).maxstacksize = LoadChar(S) as lu_byte;
        LoadCode(S, f);
        LoadConstants(S, f);
        LoadUpvalues(S, f);
        LoadDebug(S, f);
        luai_verifycode(S, f);
    }
}
unsafe extern "C" fn LoadHeader(mut S: *mut LoadState) {
    unsafe {
        let mut h: [lu_byte; 18] = [0; 18];
        let mut s: [lu_byte; 18] = [0; 18];
        luaU_header(&raw mut h as *mut lu_byte);
        memcpy(
            &raw mut s as *mut lu_byte as *mut ::core::ffi::c_void,
            &raw mut h as *mut lu_byte as *const ::core::ffi::c_void,
            ::core::mem::size_of::<::core::ffi::c_char>() as size_t,
        );
        LoadBlock(
            S,
            (&raw mut s as *mut lu_byte)
                .offset(::core::mem::size_of::<::core::ffi::c_char>() as usize as isize)
                as *mut ::core::ffi::c_void,
            (::core::mem::size_of::<[::core::ffi::c_char; 5]>() as size_t)
                .wrapping_sub(::core::mem::size_of::<::core::ffi::c_char>() as size_t)
                .wrapping_add(2 as size_t)
                .wrapping_add(6 as size_t)
                .wrapping_add(::core::mem::size_of::<[::core::ffi::c_char; 7]>() as size_t)
                .wrapping_sub(::core::mem::size_of::<::core::ffi::c_char>() as size_t)
                .wrapping_sub(::core::mem::size_of::<::core::ffi::c_char>() as size_t),
        );
        if memcmp(
            &raw mut h as *mut lu_byte as *const ::core::ffi::c_void,
            &raw mut s as *mut lu_byte as *const ::core::ffi::c_void,
            (::core::mem::size_of::<[::core::ffi::c_char; 5]>() as size_t)
                .wrapping_sub(::core::mem::size_of::<::core::ffi::c_char>() as size_t)
                .wrapping_add(2 as size_t)
                .wrapping_add(6 as size_t)
                .wrapping_add(::core::mem::size_of::<[::core::ffi::c_char; 7]>() as size_t)
                .wrapping_sub(::core::mem::size_of::<::core::ffi::c_char>() as size_t),
        ) == 0 as ::core::ffi::c_int
        {
            return;
        }
        if memcmp(
            &raw mut h as *mut lu_byte as *const ::core::ffi::c_void,
            &raw mut s as *mut lu_byte as *const ::core::ffi::c_void,
            (::core::mem::size_of::<[::core::ffi::c_char; 5]>() as size_t)
                .wrapping_sub(::core::mem::size_of::<::core::ffi::c_char>() as size_t),
        ) != 0 as ::core::ffi::c_int
        {
            error(S, b"not a\0".as_ptr() as *const ::core::ffi::c_char);
        }
        if memcmp(
            &raw mut h as *mut lu_byte as *const ::core::ffi::c_void,
            &raw mut s as *mut lu_byte as *const ::core::ffi::c_void,
            (::core::mem::size_of::<[::core::ffi::c_char; 5]>() as size_t)
                .wrapping_sub(::core::mem::size_of::<::core::ffi::c_char>() as size_t)
                .wrapping_add(2 as size_t),
        ) != 0 as ::core::ffi::c_int
        {
            error(S, b"version mismatch in\0".as_ptr() as *const ::core::ffi::c_char);
        }
        if memcmp(
            &raw mut h as *mut lu_byte as *const ::core::ffi::c_void,
            &raw mut s as *mut lu_byte as *const ::core::ffi::c_void,
            (::core::mem::size_of::<[::core::ffi::c_char; 5]>() as size_t)
                .wrapping_sub(::core::mem::size_of::<::core::ffi::c_char>() as size_t)
                .wrapping_add(2 as size_t)
                .wrapping_add(6 as size_t),
        ) != 0 as ::core::ffi::c_int
        {
            error(S, b"incompatible\0".as_ptr() as *const ::core::ffi::c_char);
        } else {
            error(S, b"corrupted\0".as_ptr() as *const ::core::ffi::c_char);
        };
    }
}
#[no_mangle]
pub unsafe extern "C" fn luaU_undump(
    mut L: *mut lua_State,
    mut Z: *mut ZIO,
    mut buff: *mut Mbuffer,
    mut name: *const ::core::ffi::c_char,
) -> *mut Closure {
    unsafe {
        let mut S: LoadState = LoadState {
            L: ::core::ptr::null_mut::<lua_State>(),
            Z: ::core::ptr::null_mut::<ZIO>(),
            b: ::core::ptr::null_mut::<Mbuffer>(),
            name: ::core::ptr::null::<::core::ffi::c_char>(),
        };
        let mut cl: *mut Closure = ::core::ptr::null_mut::<Closure>();
        if *name as ::core::ffi::c_int == '@' as i32 || *name as ::core::ffi::c_int == '=' as i32 {
            S.name = name.offset(1 as ::core::ffi::c_int as isize);
        } else if *name as ::core::ffi::c_int
            == ::core::mem::transmute::<[u8; 5], [::core::ffi::c_char; 5]>(*b"\x1BLua\0")
                [0 as ::core::ffi::c_int as usize] as ::core::ffi::c_int
        {
            S.name = b"binary string\0".as_ptr() as *const ::core::ffi::c_char;
        } else {
            S.name = name;
        }
        S.L = L;
        S.Z = Z;
        S.b = buff;
        LoadHeader(&raw mut S);
        cl = luaF_newLclosure(L, 1 as ::core::ffi::c_int);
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
        LoadFunction(&raw mut S, (*cl).l.p as *mut Proto);
        if (*(*cl).l.p).sizeupvalues != 1 as ::core::ffi::c_int {
            let mut p: *mut Proto = (*cl).l.p as *mut Proto;
            cl = luaF_newLclosure(L, (*(*cl).l.p).sizeupvalues);
            (*cl).l.p = p as *mut Proto;
            let mut io_0: *mut TValue = (*L).top.offset(-(1 as ::core::ffi::c_int as isize));
            (*io_0).value_.gc = cl as *mut GCObject;
            (*io_0).tt_ = 6 as ::core::ffi::c_int
                | (0 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int
                | (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int;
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
        }
        return cl;
    }
}
#[no_mangle]
pub unsafe extern "C" fn luaU_header(mut h: *mut lu_byte) {
    unsafe {
        let mut x: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
        memcpy(
            h as *mut ::core::ffi::c_void,
            b"\x1BLua\0".as_ptr() as *const ::core::ffi::c_char as *const ::core::ffi::c_void,
            (::core::mem::size_of::<[::core::ffi::c_char; 5]>() as size_t)
                .wrapping_sub(::core::mem::size_of::<::core::ffi::c_char>() as size_t),
        );
        h = h.offset(
            (::core::mem::size_of::<[::core::ffi::c_char; 5]>() as usize)
                .wrapping_sub(::core::mem::size_of::<::core::ffi::c_char>() as usize) as isize,
        );
        let c2rust_fresh5 = h;
        h = h.offset(1);
        *c2rust_fresh5 = ((::core::mem::transmute::<[u8; 2], [::core::ffi::c_char; 2]>(*b"5\0")
            [0 as ::core::ffi::c_int as usize] as ::core::ffi::c_int
            - '0' as i32)
            * 16 as ::core::ffi::c_int
            + (::core::mem::transmute::<[u8; 2], [::core::ffi::c_char; 2]>(*b"2\0")
                [0 as ::core::ffi::c_int as usize] as ::core::ffi::c_int
                - '0' as i32)) as lu_byte;
        let c2rust_fresh6 = h;
        h = h.offset(1);
        *c2rust_fresh6 = 0 as ::core::ffi::c_int as lu_byte;
        let c2rust_fresh7 = h;
        h = h.offset(1);
        *c2rust_fresh7 = *(&raw mut x as *mut ::core::ffi::c_char) as lu_byte;
        let c2rust_fresh8 = h;
        h = h.offset(1);
        *c2rust_fresh8 = ::core::mem::size_of::<::core::ffi::c_int>() as lu_byte;
        let c2rust_fresh9 = h;
        h = h.offset(1);
        *c2rust_fresh9 = ::core::mem::size_of::<size_t>() as lu_byte;
        let c2rust_fresh10 = h;
        h = h.offset(1);
        *c2rust_fresh10 = ::core::mem::size_of::<Instruction>() as lu_byte;
        let c2rust_fresh11 = h;
        h = h.offset(1);
        *c2rust_fresh11 = ::core::mem::size_of::<lua_Number>() as lu_byte;
        let c2rust_fresh12 = h;
        h = h.offset(1);
        *c2rust_fresh12 = (0.5f64 == 0 as ::core::ffi::c_int as lua_Number) as ::core::ffi::c_int as lu_byte;
        memcpy(
            h as *mut ::core::ffi::c_void,
            b"\x19\x93\r\n\x1A\n\0".as_ptr() as *const ::core::ffi::c_char as *const ::core::ffi::c_void,
            (::core::mem::size_of::<[::core::ffi::c_char; 7]>() as size_t)
                .wrapping_sub(::core::mem::size_of::<::core::ffi::c_char>() as size_t),
        );
    }
}
