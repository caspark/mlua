use std::ffi::CStr;

#[derive(Default, Debug, Clone)]
struct Spec {
    left: bool,
    plus: bool,
    space: bool,
    alt: bool,
    zero: bool,
    width: Option<usize>,
    precision: Option<usize>,
    conv: char,
}

fn parse_format(format: *const ::core::ffi::c_char) -> Spec {
    let bytes = unsafe { CStr::from_ptr(format).to_bytes() };
    let mut i = 0;
    assert_eq!(bytes.get(i), Some(&b'%'));
    i += 1;
    let mut spec = Spec::default();
    loop {
        match bytes.get(i).copied() {
            Some(b'-') => spec.left = true,
            Some(b'+') => spec.plus = true,
            Some(b' ') => spec.space = true,
            Some(b'#') => spec.alt = true,
            Some(b'0') => spec.zero = true,
            _ => break,
        }
        i += 1;
    }
    let start = i;
    while matches!(bytes.get(i), Some(b'0'..=b'9')) {
        i += 1;
    }
    if i > start {
        spec.width = core::str::from_utf8(&bytes[start..i])
            .ok()
            .and_then(|s| s.parse().ok());
    }
    if bytes.get(i) == Some(&b'.') {
        i += 1;
        let start = i;
        while matches!(bytes.get(i), Some(b'0'..=b'9')) {
            i += 1;
        }
        spec.precision = Some(if i > start {
            core::str::from_utf8(&bytes[start..i])
                .ok()
                .and_then(|s| s.parse().ok())
                .unwrap_or(0)
        } else {
            0
        });
    }
    while matches!(bytes.get(i), Some(b'h' | b'l' | b'L' | b'j' | b'z' | b't')) {
        i += 1;
    }
    spec.conv = bytes.get(i).copied().unwrap_or(b'?') as char;
    spec
}

unsafe fn write_bytes(out: *mut ::core::ffi::c_char, bytes: &[u8]) -> ::core::ffi::c_int {
    unsafe {
        core::ptr::copy_nonoverlapping(bytes.as_ptr(), out.cast::<u8>(), bytes.len());
        *out.add(bytes.len()) = 0;
    }
    bytes.len() as ::core::ffi::c_int
}

fn apply_width_bytes(mut s: Vec<u8>, spec: &Spec, numeric_prefix_len: usize) -> Vec<u8> {
    let Some(width) = spec.width else {
        return s;
    };
    if s.len() >= width {
        return s;
    }
    let pad = width - s.len();
    if spec.left {
        s.extend(std::iter::repeat_n(b' ', pad));
        return s;
    }
    if spec.zero && spec.precision.is_none() && numeric_prefix_len > 0 {
        let mut out = Vec::with_capacity(width);
        out.extend_from_slice(&s[..numeric_prefix_len]);
        out.extend(std::iter::repeat_n(b'0', pad));
        out.extend_from_slice(&s[numeric_prefix_len..]);
        out
    } else {
        let mut out = Vec::with_capacity(width);
        out.extend(std::iter::repeat_n(if spec.zero { b'0' } else { b' ' }, pad));
        out.extend_from_slice(&s);
        out
    }
}

fn apply_width(s: String, spec: &Spec, numeric_prefix_len: usize) -> String {
    String::from_utf8(apply_width_bytes(s.into_bytes(), spec, numeric_prefix_len))
        .expect("numeric format output is ascii")
}

fn apply_width_float(s: String, spec: &Spec) -> String {
    if !(spec.zero && !spec.left) {
        return apply_width(s, spec, 1);
    }
    let Some(width) = spec.width else {
        return s;
    };
    if s.len() >= width {
        return s;
    }
    let prefix_len = if s.starts_with(['+', '-', ' ']) { 1 } else { 0 };
    let mut out = String::with_capacity(width);
    out.push_str(&s[..prefix_len]);
    out.extend(std::iter::repeat_n('0', width - s.len()));
    out.push_str(&s[prefix_len..]);
    out
}

fn signed_prefix(n: i64, spec: &Spec) -> (&'static str, u64) {
    if n < 0 {
        ("-", n.wrapping_neg() as u64)
    } else if spec.plus {
        ("+", n as u64)
    } else if spec.space {
        (" ", n as u64)
    } else {
        ("", n as u64)
    }
}

fn format_int_signed(n: i64, format: *const ::core::ffi::c_char) -> String {
    let spec = parse_format(format);
    let (prefix, abs) = signed_prefix(n, &spec);
    let digits = match spec.conv {
        'o' => format!("{abs:o}"),
        'x' => format!("{abs:x}"),
        'X' => format!("{abs:X}"),
        _ => abs.to_string(),
    };
    finish_int(prefix, digits, &spec)
}

fn finish_int(prefix: &str, mut digits: String, spec: &Spec) -> String {
    if spec.precision == Some(0) && digits == "0" {
        digits.clear();
    }
    if let Some(prec) = spec.precision {
        if digits.len() < prec {
            let mut padded = String::new();
            padded.extend(std::iter::repeat_n('0', prec - digits.len()));
            padded.push_str(&digits);
            digits = padded;
        }
    }
    let mut full_prefix = prefix.to_string();
    if spec.alt {
        match spec.conv {
            'o' if !digits.starts_with('0') => full_prefix.push('0'),
            'x' if !digits.is_empty() => full_prefix.push_str("0x"),
            'X' if !digits.is_empty() => full_prefix.push_str("0X"),
            _ => {}
        }
    }
    let mut s = full_prefix.clone();
    s.push_str(&digits);
    apply_width(s, spec, full_prefix.len())
}

fn format_float(n: f64, format: *const ::core::ffi::c_char) -> String {
    let spec = parse_format(format);
    let p = spec.precision.unwrap_or(6);
    let mut s = match spec.conv {
        'e' => normalize_exponent(format!("{n:.p$e}")),
        'E' => normalize_exponent(format!("{n:.p$E}")),
        'f' | 'F' => format!("{n:.p$}"),
        'a' => format_hex_float(n, p, false),
        'A' => format_hex_float(n, p, true),
        'g' | 'G' => format_general(n, p, spec.conv == 'G'),
        _ => n.to_string(),
    };
    if n.is_sign_positive() && !s.starts_with(['+', '-']) {
        if spec.plus {
            s.insert(0, '+');
        } else if spec.space {
            s.insert(0, ' ');
        }
    }
    apply_width_float(s, &spec)
}

fn normalize_exponent(mut s: String) -> String {
    let Some(epos) = s.find(['e', 'E']) else {
        return s;
    };
    let marker = s.as_bytes()[epos] as char;
    let mant = s[..epos].to_string();
    let exp: i32 = s[epos + 1..].parse().unwrap_or(0);
    s.clear();
    s.push_str(&mant);
    s.push(marker);
    if exp < 0 {
        s.push('-');
    } else {
        s.push('+');
    }
    s.push_str(&format!("{:02}", exp.abs()));
    s
}

fn format_general(n: f64, p: usize, upper: bool) -> String {
    if n.is_nan() {
        return if upper { "NAN" } else { "nan" }.to_string();
    }
    if n.is_infinite() {
        return if n.is_sign_negative() {
            if upper { "-INF" } else { "-inf" }.to_string()
        } else if upper {
            "INF".to_string()
        } else {
            "inf".to_string()
        };
    }
    let p = p.max(1);
    let abs = n.abs();
    let exp10 = if abs == 0.0 { 0 } else { abs.log10().floor() as i32 };
    if exp10 < -4 || exp10 >= p as i32 {
        let frac = p.saturating_sub(1);
        let mut s = if upper {
            format!("{n:.frac$E}")
        } else {
            format!("{n:.frac$e}")
        };
        if let Some(epos) = s.find(['e', 'E']) {
            let exp = s[epos..].to_string();
            let mut mant = s[..epos].to_string();
            while mant.contains('.') && mant.ends_with('0') {
                mant.pop();
            }
            if mant.ends_with('.') {
                mant.pop();
            }
            s = mant + &exp;
        }
        normalize_exponent(s)
    } else {
        let decimals = (p as i32 - (exp10 + 1)).max(0) as usize;
        let mut s = format!("{n:.decimals$}");
        while s.contains('.') && s.ends_with('0') {
            s.pop();
        }
        if s.ends_with('.') {
            s.pop();
        }
        s
    }
}

fn format_hex_float(n: f64, p: usize, upper: bool) -> String {
    if n.is_nan() {
        return (if upper { "NAN" } else { "nan" }).to_string();
    }
    if n.is_infinite() {
        return (if n.is_sign_negative() {
            if upper {
                "-INF"
            } else {
                "-inf"
            }
        } else if upper {
            "INF"
        } else {
            "inf"
        })
        .to_string();
    }
    if n == 0.0 {
        return (if n.is_sign_negative() {
            if upper {
                "-0X0P+0"
            } else {
                "-0x0p+0"
            }
        } else if upper {
            "0X0P+0"
        } else {
            "0x0p+0"
        })
        .to_string();
    }
    let sign = if n.is_sign_negative() { "-" } else { "" };
    let mut x = n.abs();
    let mut exp = x.log2().floor() as i32;
    x /= 2f64.powi(exp);
    if x < 1.0 {
        x *= 2.0;
        exp -= 1;
    }
    let mut frac = x - 1.0;
    let mut digits = String::new();
    for _ in 0..p {
        frac *= 16.0;
        let d = frac.floor() as u8;
        digits.push(core::char::from_digit(d as u32, 16).unwrap());
        frac -= d as f64;
    }
    if upper {
        digits = digits.to_ascii_uppercase();
    }
    let xprefix = if upper { "0X1" } else { "0x1" };
    let pchar = if upper { 'P' } else { 'p' };
    if p == 0 {
        format!("{sign}{xprefix}{pchar}{exp:+}")
    } else {
        format!("{sign}{xprefix}.{digits}{pchar}{exp:+}")
    }
}

pub unsafe fn write_decimal_escape(
    out: *mut ::core::ffi::c_char,
    value: u8,
    width3: bool,
) -> ::core::ffi::c_int {
    let s = if width3 {
        format!("\\{value:03}")
    } else {
        format!("\\{value}")
    };
    unsafe { write_bytes(out, s.as_bytes()) }
}

pub unsafe fn write_lua_pointer(
    out: *mut ::core::ffi::c_char,
    ptr: *mut ::core::ffi::c_void,
) -> ::core::ffi::c_int {
    let s = if ptr.is_null() {
        "(null)".to_string()
    } else {
        "pointer".to_string()
    };
    unsafe { write_bytes(out, s.as_bytes()) }
}

pub unsafe fn write_lua_number_g14(out: *mut ::core::ffi::c_char, n: f64) -> ::core::ffi::c_int {
    let s = format_general(n, 14, false);
    unsafe { write_bytes(out, s.as_bytes()) }
}

pub unsafe fn write_format_char(
    out: *mut ::core::ffi::c_char,
    format: *const ::core::ffi::c_char,
    c: ::core::ffi::c_int,
) -> ::core::ffi::c_int {
    let spec = parse_format(format);
    let s = apply_width_bytes(vec![c as u8], &spec, 0);
    unsafe { write_bytes(out, &s) }
}

pub unsafe fn write_format_integer(
    out: *mut ::core::ffi::c_char,
    format: *const ::core::ffi::c_char,
    n: i64,
) -> ::core::ffi::c_int {
    let s = format_int_signed(n, format);
    unsafe { write_bytes(out, s.as_bytes()) }
}

pub unsafe fn write_format_number(
    out: *mut ::core::ffi::c_char,
    format: *const ::core::ffi::c_char,
    n: f64,
) -> ::core::ffi::c_int {
    let s = format_float(n, format);
    unsafe { write_bytes(out, s.as_bytes()) }
}

pub unsafe fn write_format_string(
    out: *mut ::core::ffi::c_char,
    format: *const ::core::ffi::c_char,
    s: *const ::core::ffi::c_char,
) -> ::core::ffi::c_int {
    let spec = parse_format(format);
    let bytes = unsafe { CStr::from_ptr(s).to_bytes() };
    let bytes = if let Some(p) = spec.precision {
        &bytes[..bytes.len().min(p)]
    } else {
        bytes
    };
    let text = apply_width_bytes(bytes.to_vec(), &spec, 0);
    unsafe { write_bytes(out, &text) }
}

#[cfg(test)]
mod tests {
    #[test]
    fn integer_permutations() {
        let mut out = [0i8; 128];
        unsafe {
            super::write_format_integer(out.as_mut_ptr(), c"%+06d".as_ptr(), 23);
            assert_eq!(std::ffi::CStr::from_ptr(out.as_ptr()).to_str().unwrap(), "+00023");
            super::write_format_integer(out.as_mut_ptr(), c"%#x".as_ptr(), 48879);
            assert_eq!(std::ffi::CStr::from_ptr(out.as_ptr()).to_str().unwrap(), "0xbeef");
            super::write_decimal_escape(out.as_mut_ptr(), 7, true);
            assert_eq!(std::ffi::CStr::from_ptr(out.as_ptr()).to_str().unwrap(), "\\007");
            super::write_format_string(out.as_mut_ptr(), c"%4s".as_ptr(), b"\xffa\0".as_ptr().cast());
            let got: Vec<u8> = out[..4].iter().map(|c| *c as u8).collect();
            assert_eq!(&got, b"  \xffa");
        }
    }
}
