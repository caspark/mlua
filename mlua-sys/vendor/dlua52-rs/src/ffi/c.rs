use crate::ldo::{__jmp_buf_tag, size_t};

#[derive(Copy, Clone)]
#[repr(C)]
pub struct __va_list_tag {
    pub gp_offset: ::core::ffi::c_uint,
    pub fp_offset: ::core::ffi::c_uint,
    pub overflow_arg_area: *mut ::core::ffi::c_void,
    pub reg_save_area: *mut ::core::ffi::c_void,
}
pub type __builtin_va_list = [__va_list_tag; 1];
pub type va_list = __builtin_va_list;

#[cfg(not(all(target_arch = "wasm32", target_os = "unknown")))]
extern "C" {
    pub fn _setjmp(__env: *mut __jmp_buf_tag) -> ::core::ffi::c_int;
    pub fn longjmp(__env: *mut __jmp_buf_tag, __val: ::core::ffi::c_int) -> !;
}

#[cfg(all(target_arch = "wasm32", target_os = "unknown"))]
pub unsafe extern "C" fn _setjmp(_env: *mut __jmp_buf_tag) -> ::core::ffi::c_int {
    0
}

#[cfg(all(target_arch = "wasm32", target_os = "unknown"))]
pub unsafe extern "C" fn longjmp(_env: *mut __jmp_buf_tag, _val: ::core::ffi::c_int) -> ! {
    crate::dlua_alloc::fatal(
        "dlua-rs wasm32-unknown-unknown does not support protected Lua errors; pcall/error traps",
    )
}

pub unsafe extern "C" fn abort() -> ! {
    std::process::abort()
}

pub unsafe extern "C" fn abs(x: ::core::ffi::c_int) -> ::core::ffi::c_int {
    x.abs()
}

pub unsafe extern "C" fn ceil(x: ::core::ffi::c_double) -> ::core::ffi::c_double {
    x.ceil()
}

pub unsafe extern "C" fn copysign(
    x: ::core::ffi::c_double,
    y: ::core::ffi::c_double,
) -> ::core::ffi::c_double {
    f64::from_bits((x.to_bits() & 0x7fff_ffff_ffff_ffff) | (y.to_bits() & 0x8000_0000_0000_0000))
}

pub unsafe extern "C" fn fabs(x: ::core::ffi::c_double) -> ::core::ffi::c_double {
    f64::from_bits(x.to_bits() & 0x7fff_ffff_ffff_ffff)
}

pub unsafe extern "C" fn floor(x: ::core::ffi::c_double) -> ::core::ffi::c_double {
    x.floor()
}

pub unsafe extern "C" fn fmod(x: ::core::ffi::c_double, y: ::core::ffi::c_double) -> ::core::ffi::c_double {
    x % y
}

pub unsafe extern "C" fn frexp(
    x: ::core::ffi::c_double,
    exponent: *mut ::core::ffi::c_int,
) -> ::core::ffi::c_double {
    if x == 0.0 || !x.is_finite() {
        unsafe { *exponent = 0 };
        return x;
    }

    let bits = x.to_bits();
    let raw_exp = ((bits >> 52) & 0x7ff) as i32;
    if raw_exp == 0 {
        let scaled = x * 18_446_744_073_709_551_616.0; // 2^64
        let mantissa = unsafe { frexp(scaled, exponent) };
        unsafe { *exponent -= 64 };
        return mantissa;
    }

    unsafe { *exponent = raw_exp - 1022 };
    let mantissa_bits = (bits & 0x800f_ffff_ffff_ffff) | (1022u64 << 52);
    f64::from_bits(mantissa_bits)
}

pub unsafe extern "C" fn ldexp(
    x: ::core::ffi::c_double,
    exponent: ::core::ffi::c_int,
) -> ::core::ffi::c_double {
    unsafe { scalbn(x, exponent) }
}

pub unsafe extern "C" fn memchr(
    s: *const ::core::ffi::c_void,
    c: ::core::ffi::c_int,
    n: size_t,
) -> *mut ::core::ffi::c_void {
    let bytes = unsafe { core::slice::from_raw_parts(s.cast::<u8>(), n as usize) };
    let needle = c as u8;
    for (i, byte) in bytes.iter().enumerate() {
        if *byte == needle {
            return unsafe { s.cast::<u8>().add(i) as *mut ::core::ffi::c_void };
        }
    }
    core::ptr::null_mut()
}

pub unsafe extern "C" fn memcmp(
    s1: *const ::core::ffi::c_void,
    s2: *const ::core::ffi::c_void,
    n: size_t,
) -> ::core::ffi::c_int {
    let a = unsafe { core::slice::from_raw_parts(s1.cast::<u8>(), n as usize) };
    let b = unsafe { core::slice::from_raw_parts(s2.cast::<u8>(), n as usize) };
    for (&x, &y) in a.iter().zip(b.iter()) {
        if x != y {
            return x as ::core::ffi::c_int - y as ::core::ffi::c_int;
        }
    }
    0
}

pub unsafe extern "C" fn memcpy(
    dest: *mut ::core::ffi::c_void,
    src: *const ::core::ffi::c_void,
    n: size_t,
) -> *mut ::core::ffi::c_void {
    unsafe { core::ptr::copy_nonoverlapping(src.cast::<u8>(), dest.cast::<u8>(), n as usize) };
    dest
}

pub unsafe extern "C" fn modf(
    x: ::core::ffi::c_double,
    iptr: *mut ::core::ffi::c_double,
) -> ::core::ffi::c_double {
    let integer = x.trunc();
    unsafe { *iptr = integer };
    x - integer
}

pub unsafe extern "C" fn nextafter(
    x: ::core::ffi::c_double,
    y: ::core::ffi::c_double,
) -> ::core::ffi::c_double {
    if x.is_nan() || y.is_nan() {
        return x + y;
    }
    if x == y {
        return y;
    }
    if x == 0.0 {
        return f64::from_bits((y.to_bits() & 0x8000_0000_0000_0000) | 1);
    }

    let mut bits = x.to_bits();
    if (x < y) == (x > 0.0) {
        bits = bits.wrapping_add(1);
    } else {
        bits = bits.wrapping_sub(1);
    }
    f64::from_bits(bits)
}

pub unsafe extern "C" fn pow(x: ::core::ffi::c_double, y: ::core::ffi::c_double) -> ::core::ffi::c_double {
    x.powf(y)
}

fn pow2(n: i32) -> f64 {
    if n > 1023 {
        f64::INFINITY
    } else if n >= -1022 {
        f64::from_bits(((n + 1023) as u64) << 52)
    } else if n >= -1074 {
        f64::from_bits(1u64 << (n + 1074))
    } else {
        0.0
    }
}

pub unsafe extern "C" fn scalbn(x: ::core::ffi::c_double, n: ::core::ffi::c_int) -> ::core::ffi::c_double {
    if x == 0.0 || !x.is_finite() {
        return x;
    }
    x * pow2(n)
}

pub unsafe extern "C" fn sqrt(x: ::core::ffi::c_double) -> ::core::ffi::c_double {
    x.sqrt()
}

pub unsafe extern "C" fn strchr(
    s: *const ::core::ffi::c_char,
    c: ::core::ffi::c_int,
) -> *mut ::core::ffi::c_char {
    let target = c as ::core::ffi::c_char;
    let mut p = s;
    loop {
        let ch = unsafe { *p };
        if ch == target {
            return p as *mut ::core::ffi::c_char;
        }
        if ch == 0 {
            return core::ptr::null_mut();
        }
        p = unsafe { p.add(1) };
    }
}

pub unsafe extern "C" fn strcmp(
    s1: *const ::core::ffi::c_char,
    s2: *const ::core::ffi::c_char,
) -> ::core::ffi::c_int {
    let mut a = s1;
    let mut b = s2;
    loop {
        let ca = unsafe { *a as u8 };
        let cb = unsafe { *b as u8 };
        if ca != cb || ca == 0 {
            return ca as ::core::ffi::c_int - cb as ::core::ffi::c_int;
        }
        a = unsafe { a.add(1) };
        b = unsafe { b.add(1) };
    }
}

pub unsafe extern "C" fn strcpy(
    dest: *mut ::core::ffi::c_char,
    src: *const ::core::ffi::c_char,
) -> *mut ::core::ffi::c_char {
    let mut d = dest;
    let mut s = src;
    loop {
        let ch = unsafe { *s };
        unsafe { *d = ch };
        if ch == 0 {
            return dest;
        }
        d = unsafe { d.add(1) };
        s = unsafe { s.add(1) };
    }
}

pub unsafe extern "C" fn strlen(s: *const ::core::ffi::c_char) -> size_t {
    let mut len: size_t = 0;
    while unsafe { *s.add(len as usize) } != 0 {
        len = len.wrapping_add(1);
    }
    len
}

pub unsafe extern "C" fn strpbrk(
    s: *const ::core::ffi::c_char,
    accept: *const ::core::ffi::c_char,
) -> *mut ::core::ffi::c_char {
    let mut p = s;
    while unsafe { *p } != 0 {
        if unsafe { !strchr(accept, *p as ::core::ffi::c_int).is_null() } {
            return p as *mut ::core::ffi::c_char;
        }
        p = unsafe { p.add(1) };
    }
    core::ptr::null_mut()
}

pub unsafe extern "C" fn strspn(
    s: *const ::core::ffi::c_char,
    accept: *const ::core::ffi::c_char,
) -> ::core::ffi::c_ulong {
    let mut len: ::core::ffi::c_ulong = 0;
    let mut p = s;
    while unsafe { *p } != 0 {
        if unsafe { strchr(accept, *p as ::core::ffi::c_int).is_null() } {
            break;
        }
        len = len.wrapping_add(1);
        p = unsafe { p.add(1) };
    }
    len
}

pub unsafe extern "C" fn strstr(
    haystack: *const ::core::ffi::c_char,
    needle: *const ::core::ffi::c_char,
) -> *mut ::core::ffi::c_char {
    if unsafe { *needle } == 0 {
        return haystack as *mut ::core::ffi::c_char;
    }
    let needle_len = unsafe { strlen(needle) as usize };
    let mut h = haystack;
    while unsafe { *h } != 0 {
        if unsafe { memcmp(h.cast(), needle.cast(), needle_len as size_t) } == 0 {
            return h as *mut ::core::ffi::c_char;
        }
        h = unsafe { h.add(1) };
    }
    core::ptr::null_mut()
}

pub unsafe extern "C" fn tolower(c: ::core::ffi::c_int) -> ::core::ffi::c_int {
    if c >= b'A' as ::core::ffi::c_int && c <= b'Z' as ::core::ffi::c_int {
        c + 32
    } else {
        c
    }
}

pub unsafe extern "C" fn toupper(c: ::core::ffi::c_int) -> ::core::ffi::c_int {
    if c >= b'a' as ::core::ffi::c_int && c <= b'z' as ::core::ffi::c_int {
        c - 32
    } else {
        c
    }
}
