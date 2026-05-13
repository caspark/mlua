use crate::lua_types::size_t;

pub unsafe fn parse_lua_number(s: *const ::core::ffi::c_char, len: size_t) -> Option<::core::ffi::c_double> {
    let bytes = unsafe { core::slice::from_raw_parts(s.cast::<u8>(), len as usize) };
    if bytes.iter().any(|b| *b == b'n' || *b == b'N') {
        return None;
    }
    let text = core::str::from_utf8(bytes).ok()?.trim_ascii();
    if text.is_empty() {
        return None;
    }
    if text.contains(['x', 'X']) {
        parse_hex_float(text)
    } else {
        text.parse::<f64>().ok()
    }
}

fn parse_hex_float(mut s: &str) -> Option<f64> {
    let mut sign = 1.0;
    if let Some(rest) = s.strip_prefix('-') {
        sign = -1.0;
        s = rest;
    } else if let Some(rest) = s.strip_prefix('+') {
        s = rest;
    }
    let rest = s.strip_prefix("0x").or_else(|| s.strip_prefix("0X"))?;
    let (mant, exp_part) = rest.split_once(['p', 'P']).map_or((rest, "0"), |(m, e)| (m, e));
    let exp: i32 = exp_part.parse().ok()?;
    let mut value = 0.0f64;
    let mut any = false;
    let mut frac_scale = 1.0f64 / 16.0;
    let mut after_dot = false;
    for b in mant.bytes() {
        if b == b'.' && !after_dot {
            after_dot = true;
            continue;
        }
        let d = match b {
            b'0'..=b'9' => b - b'0',
            b'a'..=b'f' => b - b'a' + 10,
            b'A'..=b'F' => b - b'A' + 10,
            _ => return None,
        } as f64;
        any = true;
        if after_dot {
            value += d * frac_scale;
            frac_scale /= 16.0;
        } else {
            value = value * 16.0 + d;
        }
    }
    any.then_some(sign * value * (2.0f64).powi(exp))
}

#[cfg(test)]
mod tests {
    #[test]
    fn parses_decimal_and_hex() {
        unsafe {
            assert_eq!(super::parse_lua_number(c"12.5".as_ptr(), 4), Some(12.5));
            assert_eq!(super::parse_lua_number(c"0x1.8p+2".as_ptr(), 8), Some(6.0));
            assert_eq!(super::parse_lua_number(c"nan".as_ptr(), 3), None);
        }
    }
}
