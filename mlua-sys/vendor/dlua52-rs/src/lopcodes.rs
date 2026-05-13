pub use crate::ldo::lu_byte;
pub type OpMode = ::core::ffi::c_uint;
pub const iAx: OpMode = 3;
pub const iAsBx: OpMode = 2;
pub const iABx: OpMode = 1;
pub const iABC: OpMode = 0;
pub type OpArgMask = ::core::ffi::c_uint;
pub const OpArgK: OpArgMask = 3;
pub const OpArgR: OpArgMask = 2;
pub const OpArgU: OpArgMask = 1;
pub const OpArgN: OpArgMask = 0;
#[no_mangle]
pub static mut luaP_opnames: [*const ::core::ffi::c_char; 41] = [
    b"MOVE\0".as_ptr() as *const ::core::ffi::c_char,
    b"LOADK\0".as_ptr() as *const ::core::ffi::c_char,
    b"LOADKX\0".as_ptr() as *const ::core::ffi::c_char,
    b"LOADBOOL\0".as_ptr() as *const ::core::ffi::c_char,
    b"LOADNIL\0".as_ptr() as *const ::core::ffi::c_char,
    b"GETUPVAL\0".as_ptr() as *const ::core::ffi::c_char,
    b"GETTABUP\0".as_ptr() as *const ::core::ffi::c_char,
    b"GETTABLE\0".as_ptr() as *const ::core::ffi::c_char,
    b"SETTABUP\0".as_ptr() as *const ::core::ffi::c_char,
    b"SETUPVAL\0".as_ptr() as *const ::core::ffi::c_char,
    b"SETTABLE\0".as_ptr() as *const ::core::ffi::c_char,
    b"NEWTABLE\0".as_ptr() as *const ::core::ffi::c_char,
    b"SELF\0".as_ptr() as *const ::core::ffi::c_char,
    b"ADD\0".as_ptr() as *const ::core::ffi::c_char,
    b"SUB\0".as_ptr() as *const ::core::ffi::c_char,
    b"MUL\0".as_ptr() as *const ::core::ffi::c_char,
    b"DIV\0".as_ptr() as *const ::core::ffi::c_char,
    b"MOD\0".as_ptr() as *const ::core::ffi::c_char,
    b"POW\0".as_ptr() as *const ::core::ffi::c_char,
    b"UNM\0".as_ptr() as *const ::core::ffi::c_char,
    b"NOT\0".as_ptr() as *const ::core::ffi::c_char,
    b"LEN\0".as_ptr() as *const ::core::ffi::c_char,
    b"CONCAT\0".as_ptr() as *const ::core::ffi::c_char,
    b"JMP\0".as_ptr() as *const ::core::ffi::c_char,
    b"EQ\0".as_ptr() as *const ::core::ffi::c_char,
    b"LT\0".as_ptr() as *const ::core::ffi::c_char,
    b"LE\0".as_ptr() as *const ::core::ffi::c_char,
    b"TEST\0".as_ptr() as *const ::core::ffi::c_char,
    b"TESTSET\0".as_ptr() as *const ::core::ffi::c_char,
    b"CALL\0".as_ptr() as *const ::core::ffi::c_char,
    b"TAILCALL\0".as_ptr() as *const ::core::ffi::c_char,
    b"RETURN\0".as_ptr() as *const ::core::ffi::c_char,
    b"FORLOOP\0".as_ptr() as *const ::core::ffi::c_char,
    b"FORPREP\0".as_ptr() as *const ::core::ffi::c_char,
    b"TFORCALL\0".as_ptr() as *const ::core::ffi::c_char,
    b"TFORLOOP\0".as_ptr() as *const ::core::ffi::c_char,
    b"SETLIST\0".as_ptr() as *const ::core::ffi::c_char,
    b"CLOSURE\0".as_ptr() as *const ::core::ffi::c_char,
    b"VARARG\0".as_ptr() as *const ::core::ffi::c_char,
    b"EXTRAARG\0".as_ptr() as *const ::core::ffi::c_char,
    ::core::ptr::null::<::core::ffi::c_char>(),
];
#[no_mangle]
pub static mut luaP_opmodes: [lu_byte; 40] = [
    ((0 as ::core::ffi::c_int) << 7 as ::core::ffi::c_int
        | (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int
        | (OpArgR as ::core::ffi::c_int) << 4 as ::core::ffi::c_int
        | (OpArgN as ::core::ffi::c_int) << 2 as ::core::ffi::c_int
        | iABC as ::core::ffi::c_int) as lu_byte,
    ((0 as ::core::ffi::c_int) << 7 as ::core::ffi::c_int
        | (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int
        | (OpArgK as ::core::ffi::c_int) << 4 as ::core::ffi::c_int
        | (OpArgN as ::core::ffi::c_int) << 2 as ::core::ffi::c_int
        | iABx as ::core::ffi::c_int) as lu_byte,
    ((0 as ::core::ffi::c_int) << 7 as ::core::ffi::c_int
        | (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int
        | (OpArgN as ::core::ffi::c_int) << 4 as ::core::ffi::c_int
        | (OpArgN as ::core::ffi::c_int) << 2 as ::core::ffi::c_int
        | iABx as ::core::ffi::c_int) as lu_byte,
    ((0 as ::core::ffi::c_int) << 7 as ::core::ffi::c_int
        | (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int
        | (OpArgU as ::core::ffi::c_int) << 4 as ::core::ffi::c_int
        | (OpArgU as ::core::ffi::c_int) << 2 as ::core::ffi::c_int
        | iABC as ::core::ffi::c_int) as lu_byte,
    ((0 as ::core::ffi::c_int) << 7 as ::core::ffi::c_int
        | (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int
        | (OpArgU as ::core::ffi::c_int) << 4 as ::core::ffi::c_int
        | (OpArgN as ::core::ffi::c_int) << 2 as ::core::ffi::c_int
        | iABC as ::core::ffi::c_int) as lu_byte,
    ((0 as ::core::ffi::c_int) << 7 as ::core::ffi::c_int
        | (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int
        | (OpArgU as ::core::ffi::c_int) << 4 as ::core::ffi::c_int
        | (OpArgN as ::core::ffi::c_int) << 2 as ::core::ffi::c_int
        | iABC as ::core::ffi::c_int) as lu_byte,
    ((0 as ::core::ffi::c_int) << 7 as ::core::ffi::c_int
        | (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int
        | (OpArgU as ::core::ffi::c_int) << 4 as ::core::ffi::c_int
        | (OpArgK as ::core::ffi::c_int) << 2 as ::core::ffi::c_int
        | iABC as ::core::ffi::c_int) as lu_byte,
    ((0 as ::core::ffi::c_int) << 7 as ::core::ffi::c_int
        | (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int
        | (OpArgR as ::core::ffi::c_int) << 4 as ::core::ffi::c_int
        | (OpArgK as ::core::ffi::c_int) << 2 as ::core::ffi::c_int
        | iABC as ::core::ffi::c_int) as lu_byte,
    ((0 as ::core::ffi::c_int) << 7 as ::core::ffi::c_int
        | (0 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int
        | (OpArgK as ::core::ffi::c_int) << 4 as ::core::ffi::c_int
        | (OpArgK as ::core::ffi::c_int) << 2 as ::core::ffi::c_int
        | iABC as ::core::ffi::c_int) as lu_byte,
    ((0 as ::core::ffi::c_int) << 7 as ::core::ffi::c_int
        | (0 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int
        | (OpArgU as ::core::ffi::c_int) << 4 as ::core::ffi::c_int
        | (OpArgN as ::core::ffi::c_int) << 2 as ::core::ffi::c_int
        | iABC as ::core::ffi::c_int) as lu_byte,
    ((0 as ::core::ffi::c_int) << 7 as ::core::ffi::c_int
        | (0 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int
        | (OpArgK as ::core::ffi::c_int) << 4 as ::core::ffi::c_int
        | (OpArgK as ::core::ffi::c_int) << 2 as ::core::ffi::c_int
        | iABC as ::core::ffi::c_int) as lu_byte,
    ((0 as ::core::ffi::c_int) << 7 as ::core::ffi::c_int
        | (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int
        | (OpArgU as ::core::ffi::c_int) << 4 as ::core::ffi::c_int
        | (OpArgU as ::core::ffi::c_int) << 2 as ::core::ffi::c_int
        | iABC as ::core::ffi::c_int) as lu_byte,
    ((0 as ::core::ffi::c_int) << 7 as ::core::ffi::c_int
        | (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int
        | (OpArgR as ::core::ffi::c_int) << 4 as ::core::ffi::c_int
        | (OpArgK as ::core::ffi::c_int) << 2 as ::core::ffi::c_int
        | iABC as ::core::ffi::c_int) as lu_byte,
    ((0 as ::core::ffi::c_int) << 7 as ::core::ffi::c_int
        | (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int
        | (OpArgK as ::core::ffi::c_int) << 4 as ::core::ffi::c_int
        | (OpArgK as ::core::ffi::c_int) << 2 as ::core::ffi::c_int
        | iABC as ::core::ffi::c_int) as lu_byte,
    ((0 as ::core::ffi::c_int) << 7 as ::core::ffi::c_int
        | (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int
        | (OpArgK as ::core::ffi::c_int) << 4 as ::core::ffi::c_int
        | (OpArgK as ::core::ffi::c_int) << 2 as ::core::ffi::c_int
        | iABC as ::core::ffi::c_int) as lu_byte,
    ((0 as ::core::ffi::c_int) << 7 as ::core::ffi::c_int
        | (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int
        | (OpArgK as ::core::ffi::c_int) << 4 as ::core::ffi::c_int
        | (OpArgK as ::core::ffi::c_int) << 2 as ::core::ffi::c_int
        | iABC as ::core::ffi::c_int) as lu_byte,
    ((0 as ::core::ffi::c_int) << 7 as ::core::ffi::c_int
        | (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int
        | (OpArgK as ::core::ffi::c_int) << 4 as ::core::ffi::c_int
        | (OpArgK as ::core::ffi::c_int) << 2 as ::core::ffi::c_int
        | iABC as ::core::ffi::c_int) as lu_byte,
    ((0 as ::core::ffi::c_int) << 7 as ::core::ffi::c_int
        | (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int
        | (OpArgK as ::core::ffi::c_int) << 4 as ::core::ffi::c_int
        | (OpArgK as ::core::ffi::c_int) << 2 as ::core::ffi::c_int
        | iABC as ::core::ffi::c_int) as lu_byte,
    ((0 as ::core::ffi::c_int) << 7 as ::core::ffi::c_int
        | (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int
        | (OpArgK as ::core::ffi::c_int) << 4 as ::core::ffi::c_int
        | (OpArgK as ::core::ffi::c_int) << 2 as ::core::ffi::c_int
        | iABC as ::core::ffi::c_int) as lu_byte,
    ((0 as ::core::ffi::c_int) << 7 as ::core::ffi::c_int
        | (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int
        | (OpArgR as ::core::ffi::c_int) << 4 as ::core::ffi::c_int
        | (OpArgN as ::core::ffi::c_int) << 2 as ::core::ffi::c_int
        | iABC as ::core::ffi::c_int) as lu_byte,
    ((0 as ::core::ffi::c_int) << 7 as ::core::ffi::c_int
        | (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int
        | (OpArgR as ::core::ffi::c_int) << 4 as ::core::ffi::c_int
        | (OpArgN as ::core::ffi::c_int) << 2 as ::core::ffi::c_int
        | iABC as ::core::ffi::c_int) as lu_byte,
    ((0 as ::core::ffi::c_int) << 7 as ::core::ffi::c_int
        | (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int
        | (OpArgR as ::core::ffi::c_int) << 4 as ::core::ffi::c_int
        | (OpArgN as ::core::ffi::c_int) << 2 as ::core::ffi::c_int
        | iABC as ::core::ffi::c_int) as lu_byte,
    ((0 as ::core::ffi::c_int) << 7 as ::core::ffi::c_int
        | (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int
        | (OpArgR as ::core::ffi::c_int) << 4 as ::core::ffi::c_int
        | (OpArgR as ::core::ffi::c_int) << 2 as ::core::ffi::c_int
        | iABC as ::core::ffi::c_int) as lu_byte,
    ((0 as ::core::ffi::c_int) << 7 as ::core::ffi::c_int
        | (0 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int
        | (OpArgR as ::core::ffi::c_int) << 4 as ::core::ffi::c_int
        | (OpArgN as ::core::ffi::c_int) << 2 as ::core::ffi::c_int
        | iAsBx as ::core::ffi::c_int) as lu_byte,
    ((1 as ::core::ffi::c_int) << 7 as ::core::ffi::c_int
        | (0 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int
        | (OpArgK as ::core::ffi::c_int) << 4 as ::core::ffi::c_int
        | (OpArgK as ::core::ffi::c_int) << 2 as ::core::ffi::c_int
        | iABC as ::core::ffi::c_int) as lu_byte,
    ((1 as ::core::ffi::c_int) << 7 as ::core::ffi::c_int
        | (0 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int
        | (OpArgK as ::core::ffi::c_int) << 4 as ::core::ffi::c_int
        | (OpArgK as ::core::ffi::c_int) << 2 as ::core::ffi::c_int
        | iABC as ::core::ffi::c_int) as lu_byte,
    ((1 as ::core::ffi::c_int) << 7 as ::core::ffi::c_int
        | (0 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int
        | (OpArgK as ::core::ffi::c_int) << 4 as ::core::ffi::c_int
        | (OpArgK as ::core::ffi::c_int) << 2 as ::core::ffi::c_int
        | iABC as ::core::ffi::c_int) as lu_byte,
    ((1 as ::core::ffi::c_int) << 7 as ::core::ffi::c_int
        | (0 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int
        | (OpArgN as ::core::ffi::c_int) << 4 as ::core::ffi::c_int
        | (OpArgU as ::core::ffi::c_int) << 2 as ::core::ffi::c_int
        | iABC as ::core::ffi::c_int) as lu_byte,
    ((1 as ::core::ffi::c_int) << 7 as ::core::ffi::c_int
        | (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int
        | (OpArgR as ::core::ffi::c_int) << 4 as ::core::ffi::c_int
        | (OpArgU as ::core::ffi::c_int) << 2 as ::core::ffi::c_int
        | iABC as ::core::ffi::c_int) as lu_byte,
    ((0 as ::core::ffi::c_int) << 7 as ::core::ffi::c_int
        | (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int
        | (OpArgU as ::core::ffi::c_int) << 4 as ::core::ffi::c_int
        | (OpArgU as ::core::ffi::c_int) << 2 as ::core::ffi::c_int
        | iABC as ::core::ffi::c_int) as lu_byte,
    ((0 as ::core::ffi::c_int) << 7 as ::core::ffi::c_int
        | (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int
        | (OpArgU as ::core::ffi::c_int) << 4 as ::core::ffi::c_int
        | (OpArgU as ::core::ffi::c_int) << 2 as ::core::ffi::c_int
        | iABC as ::core::ffi::c_int) as lu_byte,
    ((0 as ::core::ffi::c_int) << 7 as ::core::ffi::c_int
        | (0 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int
        | (OpArgU as ::core::ffi::c_int) << 4 as ::core::ffi::c_int
        | (OpArgN as ::core::ffi::c_int) << 2 as ::core::ffi::c_int
        | iABC as ::core::ffi::c_int) as lu_byte,
    ((0 as ::core::ffi::c_int) << 7 as ::core::ffi::c_int
        | (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int
        | (OpArgR as ::core::ffi::c_int) << 4 as ::core::ffi::c_int
        | (OpArgN as ::core::ffi::c_int) << 2 as ::core::ffi::c_int
        | iAsBx as ::core::ffi::c_int) as lu_byte,
    ((0 as ::core::ffi::c_int) << 7 as ::core::ffi::c_int
        | (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int
        | (OpArgR as ::core::ffi::c_int) << 4 as ::core::ffi::c_int
        | (OpArgN as ::core::ffi::c_int) << 2 as ::core::ffi::c_int
        | iAsBx as ::core::ffi::c_int) as lu_byte,
    ((0 as ::core::ffi::c_int) << 7 as ::core::ffi::c_int
        | (0 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int
        | (OpArgN as ::core::ffi::c_int) << 4 as ::core::ffi::c_int
        | (OpArgU as ::core::ffi::c_int) << 2 as ::core::ffi::c_int
        | iABC as ::core::ffi::c_int) as lu_byte,
    ((0 as ::core::ffi::c_int) << 7 as ::core::ffi::c_int
        | (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int
        | (OpArgR as ::core::ffi::c_int) << 4 as ::core::ffi::c_int
        | (OpArgN as ::core::ffi::c_int) << 2 as ::core::ffi::c_int
        | iAsBx as ::core::ffi::c_int) as lu_byte,
    ((0 as ::core::ffi::c_int) << 7 as ::core::ffi::c_int
        | (0 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int
        | (OpArgU as ::core::ffi::c_int) << 4 as ::core::ffi::c_int
        | (OpArgU as ::core::ffi::c_int) << 2 as ::core::ffi::c_int
        | iABC as ::core::ffi::c_int) as lu_byte,
    ((0 as ::core::ffi::c_int) << 7 as ::core::ffi::c_int
        | (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int
        | (OpArgU as ::core::ffi::c_int) << 4 as ::core::ffi::c_int
        | (OpArgN as ::core::ffi::c_int) << 2 as ::core::ffi::c_int
        | iABx as ::core::ffi::c_int) as lu_byte,
    ((0 as ::core::ffi::c_int) << 7 as ::core::ffi::c_int
        | (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int
        | (OpArgU as ::core::ffi::c_int) << 4 as ::core::ffi::c_int
        | (OpArgN as ::core::ffi::c_int) << 2 as ::core::ffi::c_int
        | iABC as ::core::ffi::c_int) as lu_byte,
    ((0 as ::core::ffi::c_int) << 7 as ::core::ffi::c_int
        | (0 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int
        | (OpArgU as ::core::ffi::c_int) << 4 as ::core::ffi::c_int
        | (OpArgU as ::core::ffi::c_int) << 2 as ::core::ffi::c_int
        | iAx as ::core::ffi::c_int) as lu_byte,
];
