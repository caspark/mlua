#[derive(Copy, Clone)]
pub enum LuaFmtArg {
    Str(*const ::core::ffi::c_char),
    Char(::core::ffi::c_int),
    Int(::core::ffi::c_int),
    Num(::core::ffi::c_double),
    Ptr(*mut ::core::ffi::c_void),
}
