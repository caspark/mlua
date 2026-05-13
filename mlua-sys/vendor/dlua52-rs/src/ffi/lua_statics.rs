use crate::ldo::*;

extern "C" {
    pub static luaO_nilobject_: TValue;
    pub static luaP_opmodes: [lu_byte; 40];
    pub static luaT_typenames_: [*const ::core::ffi::c_char; 12];
    pub static luai_ctype_: [lu_byte; 257];
}
