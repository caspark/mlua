#[inline]
pub fn is_alpha(c: ::core::ffi::c_int) -> bool {
    is_upper(c) || is_lower(c)
}

#[inline]
pub fn is_cntrl(c: ::core::ffi::c_int) -> bool {
    (0..=31).contains(&c) || c == 127
}

#[inline]
pub fn is_digit(c: ::core::ffi::c_int) -> bool {
    (b'0' as ::core::ffi::c_int..=b'9' as ::core::ffi::c_int).contains(&c)
}

#[inline]
pub fn is_graph(c: ::core::ffi::c_int) -> bool {
    (33..=126).contains(&c)
}

#[inline]
pub fn is_lower(c: ::core::ffi::c_int) -> bool {
    (b'a' as ::core::ffi::c_int..=b'z' as ::core::ffi::c_int).contains(&c)
}

#[inline]
pub fn is_punct(c: ::core::ffi::c_int) -> bool {
    is_graph(c) && !is_alnum(c)
}

#[inline]
pub fn is_space(c: ::core::ffi::c_int) -> bool {
    matches!(c, 9 | 10 | 11 | 12 | 13 | 32)
}

#[inline]
pub fn is_upper(c: ::core::ffi::c_int) -> bool {
    (b'A' as ::core::ffi::c_int..=b'Z' as ::core::ffi::c_int).contains(&c)
}

#[inline]
pub fn is_alnum(c: ::core::ffi::c_int) -> bool {
    is_alpha(c) || is_digit(c)
}

#[inline]
pub fn is_xdigit(c: ::core::ffi::c_int) -> bool {
    is_digit(c)
        || (b'A' as ::core::ffi::c_int..=b'F' as ::core::ffi::c_int).contains(&c)
        || (b'a' as ::core::ffi::c_int..=b'f' as ::core::ffi::c_int).contains(&c)
}

#[inline]
pub fn to_lua_int(value: bool) -> ::core::ffi::c_int {
    value as ::core::ffi::c_int
}
