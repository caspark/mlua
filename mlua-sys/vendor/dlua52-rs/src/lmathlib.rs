use crate::ffi::c::{ceil, copysign, fabs, floor, fmod, frexp, ldexp, modf, scalbn, sqrt};
use crate::ffi::lua_api::{
    luaL_checkinteger, luaL_checknumber, luaL_setfuncs, lua_createtable, lua_gettop, lua_pushinteger,
    lua_pushnumber, lua_setfield, lua_type,
};
pub use crate::ldo::{lua_CFunction, lua_Number, lua_State, ptrdiff_t};
pub type __int32_t = ::core::ffi::c_int;
pub type __uint32_t = ::core::ffi::c_uint;
pub type __int64_t = ::core::ffi::c_longlong;
pub type __uint64_t = ::core::ffi::c_ulonglong;
pub type int32_t = __int32_t;
pub type int64_t = __int64_t;
pub type uint32_t = __uint32_t;
pub type uint64_t = __uint64_t;
#[derive(Copy, Clone)]
#[repr(C)]
pub union ieee_double_shape_type {
    pub value: ::core::ffi::c_double,
    pub parts: IeeeDoubleWords32,
    pub xparts: IeeeDoubleWords64,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct IeeeDoubleWords64 {
    pub w: uint64_t,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct IeeeDoubleWords32 {
    pub lsw: uint32_t,
    pub msw: uint32_t,
}
pub use crate::lauxlib::luaL_Reg;

pub use crate::lua_types::{lua_Integer, lua_Unsigned};
#[derive(Copy, Clone)]
#[repr(C)]
pub union DoubleBits {
    pub d: ::core::ffi::c_double,
    pub i: uint64_t,
}
unsafe extern "C" fn custom_fabs(mut v: ::core::ffi::c_double) -> ::core::ffi::c_double {
    unsafe {
        let mut t: DoubleBits = DoubleBits { d: 0. };
        t.d = v;
        t.i &= 0x7fffffffffffffff as uint64_t;
        return t.d;
    }
}
unsafe extern "C" fn custom_xatan(mut x: ::core::ffi::c_double) -> ::core::ffi::c_double {
    {
        let mut P0: ::core::ffi::c_double = -8.750608600031904122785e-01f64;
        let mut P1: ::core::ffi::c_double = -1.615753718733365076637e+01f64;
        let mut P2: ::core::ffi::c_double = -7.500855792314704667340e+01f64;
        let mut P3: ::core::ffi::c_double = -1.228866684490136173410e+02f64;
        let mut P4: ::core::ffi::c_double = -6.485021904942025371773e+01f64;
        let mut Q0: ::core::ffi::c_double = 2.485846490142306297962e+01f64;
        let mut Q1: ::core::ffi::c_double = 1.650270098316988542046e+02f64;
        let mut Q2: ::core::ffi::c_double = 4.328810604912902668951e+02f64;
        let mut Q3: ::core::ffi::c_double = 4.853903996359136964868e+02f64;
        let mut Q4: ::core::ffi::c_double = 1.945506571482613964425e+02f64;
        let mut z: ::core::ffi::c_double = x * x;
        z = z * ((((P0 * z + P1) * z + P2) * z + P3) * z + P4)
            / (((((z + Q0) * z + Q1) * z + Q2) * z + Q3) * z + Q4);
        z = x * z + x;
        return z;
    }
}
unsafe extern "C" fn custom_satan(mut x: ::core::ffi::c_double) -> ::core::ffi::c_double {
    unsafe {
        let mut Morebits: ::core::ffi::c_double = 6.123233995736765886130e-17f64;
        let mut Tan3pio8: ::core::ffi::c_double = 2.41421356237309504880f64;
        if x <= 0.66f64 {
            return custom_xatan(x);
        }
        if x > Tan3pio8 {
            return 3.1415926535897932384626433832795f64 / 2.0f64
                - custom_xatan(1 as ::core::ffi::c_int as ::core::ffi::c_double / x)
                + Morebits;
        }
        return 3.1415926535897932384626433832795f64 / 4.0f64
            + custom_xatan(
                (x - 1 as ::core::ffi::c_int as ::core::ffi::c_double)
                    / (x + 1 as ::core::ffi::c_int as ::core::ffi::c_double),
            )
            + 0.5f64 * Morebits;
    }
}
unsafe extern "C" fn custom_atan(mut x: ::core::ffi::c_double) -> ::core::ffi::c_double {
    unsafe {
        if x > 0 as ::core::ffi::c_int as ::core::ffi::c_double {
            return custom_satan(x);
        }
        if x < 0 as ::core::ffi::c_int as ::core::ffi::c_double {
            return -custom_satan(-x);
        }
        return x;
    }
}
unsafe extern "C" fn custom_atan2(
    mut y: ::core::ffi::c_double,
    mut x: ::core::ffi::c_double,
) -> ::core::ffi::c_double {
    unsafe {
        if y.is_nan() as i32 != 0 || x.is_nan() as i32 != 0 {
            return ::core::f32::NAN as ::core::ffi::c_double;
        }
        if x > 0 as ::core::ffi::c_int as ::core::ffi::c_double {
            return custom_atan(y / x);
        } else if x < 0 as ::core::ffi::c_int as ::core::ffi::c_double {
            return custom_atan(y / x) + copysign(3.1415926535897932384626433832795f64, y);
        } else {
            return copysign(3.1415926535897932384626433832795f64 / 2.0f64, y);
        };
    }
}
unsafe extern "C" fn custom_asin(mut x: ::core::ffi::c_double) -> ::core::ffi::c_double {
    unsafe {
        if x == 0 as ::core::ffi::c_int as ::core::ffi::c_double {
            return x;
        }
        let mut sign: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
        if x < 0 as ::core::ffi::c_int as ::core::ffi::c_double {
            x = -x;
            sign = 1 as ::core::ffi::c_int;
        }
        let mut temp: ::core::ffi::c_double = sqrt(1 as ::core::ffi::c_int as ::core::ffi::c_double - x * x);
        if x > 0.7f64 {
            temp = 3.1415926535897932384626433832795f64 / 2.0f64 - custom_satan(temp / x);
        } else {
            temp = custom_satan(x / temp);
        }
        if sign != 0 {
            temp = -temp;
        }
        return temp;
    }
}
unsafe extern "C" fn custom_acos(mut x: ::core::ffi::c_double) -> ::core::ffi::c_double {
    unsafe {
        return 3.1415926535897932384626433832795f64 / 2.0f64 - custom_asin(x);
    }
}
unsafe extern "C" fn custom_xcos(mut x: ::core::ffi::c_double) -> ::core::ffi::c_double {
    unsafe {
        let mut y: ::core::ffi::c_double = x;
        y -= (if y > 0 as ::core::ffi::c_int as ::core::ffi::c_double {
            (y + 0.5f64) as int64_t
        } else {
            (y - 0.5f64) as int64_t
        }) as ::core::ffi::c_double;
        x = 0.25f64 - custom_fabs(y);
        let mut a: ::core::ffi::c_double = 6.2831852696304121f64;
        let mut b: ::core::ffi::c_double = 4.1341675066657376e+1f64;
        let mut c: ::core::ffi::c_double = 8.1602015295955709e+1f64;
        let mut d: ::core::ffi::c_double = 7.6568876780232551e+1f64;
        let mut e: ::core::ffi::c_double = 3.965735524898863e+1f64;
        let mut x2: ::core::ffi::c_double = x * x;
        let mut x4: ::core::ffi::c_double = x2 * x2;
        let mut x8: ::core::ffi::c_double = x4 * x4;
        return x * (a - b * x2 + x4 * (c - d * x2) + e * x8);
    }
}
unsafe extern "C" fn custom_cos(mut x: ::core::ffi::c_double) -> ::core::ffi::c_double {
    unsafe {
        return custom_xcos(x * 0.159154943091895335769f64);
    }
}
unsafe extern "C" fn custom_sin(mut x: ::core::ffi::c_double) -> ::core::ffi::c_double {
    unsafe {
        return custom_xcos(x * 0.159154943091895335769f64 - 0.25f64);
    }
}
unsafe extern "C" fn custom_tan(mut x: ::core::ffi::c_double) -> ::core::ffi::c_double {
    unsafe {
        return custom_sin(x) / custom_cos(x);
    }
}
unsafe extern "C" fn custom_log(mut x: ::core::ffi::c_double) -> ::core::ffi::c_double {
    unsafe {
        let ln2_hi: ::core::ffi::c_double = 6.93147180369123816490e-01f64;
        let ln2_lo: ::core::ffi::c_double = 1.90821492927058770002e-10f64;
        let two54: ::core::ffi::c_double = 1.80143985094819840000e+16f64;
        let Lg1: ::core::ffi::c_double = 6.666666666666735130e-01f64;
        let Lg2: ::core::ffi::c_double = 3.999999999940941908e-01f64;
        let Lg3: ::core::ffi::c_double = 2.857142874366239149e-01f64;
        let Lg4: ::core::ffi::c_double = 2.222219843214978396e-01f64;
        let Lg5: ::core::ffi::c_double = 1.818357216161805012e-01f64;
        let Lg6: ::core::ffi::c_double = 1.531383769920937332e-01f64;
        let Lg7: ::core::ffi::c_double = 1.479819860511658591e-01f64;
        let zero: ::core::ffi::c_double = 0.0f64;
        let mut hfsq: ::core::ffi::c_double = 0.;
        let mut f: ::core::ffi::c_double = 0.;
        let mut s: ::core::ffi::c_double = 0.;
        let mut z: ::core::ffi::c_double = 0.;
        let mut R: ::core::ffi::c_double = 0.;
        let mut w: ::core::ffi::c_double = 0.;
        let mut t1: ::core::ffi::c_double = 0.;
        let mut t2: ::core::ffi::c_double = 0.;
        let mut dk: ::core::ffi::c_double = 0.;
        let mut k: int32_t = 0;
        let mut hx: int32_t = 0;
        let mut i: int32_t = 0;
        let mut j: int32_t = 0;
        let mut lx: uint32_t = 0;
        let mut ew_u: ieee_double_shape_type = ieee_double_shape_type { value: 0. };
        ew_u.value = x;
        hx = ew_u.parts.msw as int32_t;
        lx = ew_u.parts.lsw;
        k = 0 as ::core::ffi::c_int as int32_t;
        if hx < 0x100000 as ::core::ffi::c_int {
            if (hx as ::core::ffi::c_int & 0x7fffffff as ::core::ffi::c_int) as uint32_t | lx == 0 as uint32_t
            {
                return -::core::f32::INFINITY as ::core::ffi::c_double;
            }
            if hx < 0 as ::core::ffi::c_int {
                return ::core::f32::NAN as ::core::ffi::c_double;
            }
            k -= 54 as ::core::ffi::c_int;
            x *= two54;
            let mut gh_u: ieee_double_shape_type = ieee_double_shape_type { value: 0. };
            gh_u.value = x;
            hx = gh_u.parts.msw as int32_t;
        }
        if hx >= 0x7ff00000 as ::core::ffi::c_int {
            return x + x;
        }
        k += (hx as ::core::ffi::c_int >> 20 as ::core::ffi::c_int) - 1023 as ::core::ffi::c_int;
        hx &= 0xfffff as ::core::ffi::c_int;
        i = (hx as ::core::ffi::c_int + 0x95f64 as ::core::ffi::c_int & 0x100000 as ::core::ffi::c_int)
            as int32_t;
        let mut sh_u: ieee_double_shape_type = ieee_double_shape_type { value: 0. };
        sh_u.value = x;
        sh_u.parts.msw = (hx as ::core::ffi::c_int
            | i as ::core::ffi::c_int ^ 0x3ff00000 as ::core::ffi::c_int)
            as uint32_t;
        x = sh_u.value;
        k += i >> 20 as ::core::ffi::c_int;
        f = x - 1.0f64;
        if 0xfffff as int32_t & 2 as int32_t + hx < 3 as ::core::ffi::c_int {
            if f == zero {
                if k == 0 as ::core::ffi::c_int {
                    return zero;
                } else {
                    dk = k as ::core::ffi::c_double;
                    return dk * ln2_hi + dk * ln2_lo;
                }
            }
            R = f * f * (0.5f64 - 0.33333333333333333f64 * f);
            if k == 0 as ::core::ffi::c_int {
                return f - R;
            } else {
                dk = k as ::core::ffi::c_double;
                return dk * ln2_hi - (R - dk * ln2_lo - f);
            }
        }
        s = f / (2.0f64 + f);
        dk = k as ::core::ffi::c_double;
        z = s * s;
        i = (hx as ::core::ffi::c_int - 0x6147a as ::core::ffi::c_int) as int32_t;
        w = z * z;
        j = 0x6b851 as int32_t - hx;
        t1 = w * (Lg2 + w * (Lg4 + w * Lg6));
        t2 = z * (Lg1 + w * (Lg3 + w * (Lg5 + w * Lg7)));
        i |= j;
        R = t2 + t1;
        if i > 0 as ::core::ffi::c_int {
            hfsq = 0.5f64 * f * f;
            if k == 0 as ::core::ffi::c_int {
                return f - (hfsq - s * (hfsq + R));
            } else {
                return dk * ln2_hi - (hfsq - (s * (hfsq + R) + dk * ln2_lo) - f);
            }
        } else if k == 0 as ::core::ffi::c_int {
            return f - s * (f - R);
        } else {
            return dk * ln2_hi - (s * (f - R) - dk * ln2_lo - f);
        };
    }
}
unsafe extern "C" fn custom_log10(mut x: ::core::ffi::c_double) -> ::core::ffi::c_double {
    unsafe {
        let two54: ::core::ffi::c_double = 1.80143985094819840000e+16f64;
        let ivln10: ::core::ffi::c_double = 4.34294481903251816668e-01f64;
        let log10_2hi: ::core::ffi::c_double = 3.01029995663611771306e-01f64;
        let log10_2lo: ::core::ffi::c_double = 3.69423907715893078616e-13f64;
        let mut y: ::core::ffi::c_double = 0.;
        let mut z: ::core::ffi::c_double = 0.;
        let mut i: int32_t = 0;
        let mut k: int32_t = 0;
        let mut hx: int32_t = 0;
        let mut lx: uint32_t = 0;
        let mut ew_u: ieee_double_shape_type = ieee_double_shape_type { value: 0. };
        ew_u.value = x;
        hx = ew_u.parts.msw as int32_t;
        lx = ew_u.parts.lsw;
        k = 0 as ::core::ffi::c_int as int32_t;
        if hx < 0x100000 as ::core::ffi::c_int {
            if (hx as ::core::ffi::c_int & 0x7fffffff as ::core::ffi::c_int) as uint32_t | lx == 0 as uint32_t
            {
                return -::core::f32::INFINITY as ::core::ffi::c_double;
            }
            if hx < 0 as ::core::ffi::c_int {
                return ::core::f32::NAN as ::core::ffi::c_double;
            }
            k -= 54 as ::core::ffi::c_int;
            x *= two54;
            let mut gh_u: ieee_double_shape_type = ieee_double_shape_type { value: 0. };
            gh_u.value = x;
            hx = gh_u.parts.msw as int32_t;
        }
        if hx >= 0x7ff00000 as ::core::ffi::c_int {
            return x + x;
        }
        k += (hx as ::core::ffi::c_int >> 20 as ::core::ffi::c_int) - 1023 as ::core::ffi::c_int;
        i = ((k as ::core::ffi::c_uint & 0x80000000 as ::core::ffi::c_uint) >> 31 as ::core::ffi::c_int)
            as int32_t;
        hx = hx & 0xfffff as int32_t | 0x3ff as int32_t - i << 20 as ::core::ffi::c_int;
        y = (k + i) as ::core::ffi::c_double;
        let mut sh_u: ieee_double_shape_type = ieee_double_shape_type { value: 0. };
        sh_u.value = x;
        sh_u.parts.msw = hx as uint32_t;
        x = sh_u.value;
        z = y * log10_2lo + ivln10 * custom_log(x);
        return z + y * log10_2hi;
    }
}
#[no_mangle]
pub unsafe extern "C" fn custom_pow(
    mut x: ::core::ffi::c_double,
    mut y: ::core::ffi::c_double,
) -> ::core::ffi::c_double {
    unsafe {
        let bp: [::core::ffi::c_double; 2] = [1.0f64, 1.5f64];
        let dp_h: [::core::ffi::c_double; 2] = [0.0f64, 5.84962487220764160156e-01f64];
        let dp_l: [::core::ffi::c_double; 2] = [0.0f64, 1.35003920212974897128e-08f64];
        let zero: ::core::ffi::c_double = 0.0f64;
        let one: ::core::ffi::c_double = 1.0f64;
        let two: ::core::ffi::c_double = 2.0f64;
        let two53: ::core::ffi::c_double = 9007199254740992.0f64;
        let huge: ::core::ffi::c_double = 1.0e300f64;
        let tiny: ::core::ffi::c_double = 1.0e-300f64;
        let L1: ::core::ffi::c_double = 5.99999999999994648725e-01f64;
        let L2: ::core::ffi::c_double = 4.28571428578550184252e-01f64;
        let L3: ::core::ffi::c_double = 3.33333329818377432918e-01f64;
        let L4: ::core::ffi::c_double = 2.72728123808534006489e-01f64;
        let L5: ::core::ffi::c_double = 2.30660745775561754067e-01f64;
        let L6: ::core::ffi::c_double = 2.06975017800338417784e-01f64;
        let P1: ::core::ffi::c_double = 1.66666666666666019037e-01f64;
        let P2: ::core::ffi::c_double = -2.77777777770155933842e-03f64;
        let P3: ::core::ffi::c_double = 6.61375632143793436117e-05f64;
        let P4: ::core::ffi::c_double = -1.65339022054652515390e-06f64;
        let P5: ::core::ffi::c_double = 4.13813679705723846039e-08f64;
        let lg2: ::core::ffi::c_double = 6.93147180559945286227e-01f64;
        let lg2_h: ::core::ffi::c_double = 6.93147182464599609375e-01f64;
        let lg2_l: ::core::ffi::c_double = -1.90465429995776804525e-09f64;
        let ovt: ::core::ffi::c_double = 8.0085662595372944372e-0017f64;
        let cp: ::core::ffi::c_double = 9.61796693925975554329e-01f64;
        let cp_h: ::core::ffi::c_double = 9.61796700954437255859e-01f64;
        let cp_l: ::core::ffi::c_double = -7.02846165095275826516e-09f64;
        let ivln2: ::core::ffi::c_double = 1.44269504088896338700e+00f64;
        let ivln2_h: ::core::ffi::c_double = 1.44269502162933349609e+00f64;
        let ivln2_l: ::core::ffi::c_double = 1.92596299112661746887e-08f64;
        let mut z: ::core::ffi::c_double = 0.;
        let mut ax: ::core::ffi::c_double = 0.;
        let mut z_h: ::core::ffi::c_double = 0.;
        let mut z_l: ::core::ffi::c_double = 0.;
        let mut p_h: ::core::ffi::c_double = 0.;
        let mut p_l: ::core::ffi::c_double = 0.;
        let mut y1: ::core::ffi::c_double = 0.;
        let mut t1: ::core::ffi::c_double = 0.;
        let mut t2: ::core::ffi::c_double = 0.;
        let mut r: ::core::ffi::c_double = 0.;
        let mut s: ::core::ffi::c_double = 0.;
        let mut t: ::core::ffi::c_double = 0.;
        let mut u: ::core::ffi::c_double = 0.;
        let mut v: ::core::ffi::c_double = 0.;
        let mut w: ::core::ffi::c_double = 0.;
        let mut i: ::core::ffi::c_int = 0;
        let mut j: ::core::ffi::c_int = 0;
        let mut k: ::core::ffi::c_int = 0;
        let mut yisint: ::core::ffi::c_int = 0;
        let mut n: ::core::ffi::c_int = 0;
        let mut hx: ::core::ffi::c_int = 0;
        let mut hy: ::core::ffi::c_int = 0;
        let mut ix: ::core::ffi::c_int = 0;
        let mut iy: ::core::ffi::c_int = 0;
        let mut lx: ::core::ffi::c_uint = 0;
        let mut ly: ::core::ffi::c_uint = 0;
        let mut ew_u: ieee_double_shape_type = ieee_double_shape_type { value: 0. };
        ew_u.value = x;
        hx = ew_u.parts.msw as ::core::ffi::c_int;
        lx = ew_u.parts.lsw as ::core::ffi::c_uint;
        let mut ew_u_0: ieee_double_shape_type = ieee_double_shape_type { value: 0. };
        ew_u_0.value = y;
        hy = ew_u_0.parts.msw as ::core::ffi::c_int;
        ly = ew_u_0.parts.lsw as ::core::ffi::c_uint;
        ix = hx & 0x7fffffff as ::core::ffi::c_int;
        iy = hy & 0x7fffffff as ::core::ffi::c_int;
        if iy as ::core::ffi::c_uint | ly == 0 as ::core::ffi::c_uint {
            return one;
        }
        if ix > 0x7ff00000 as ::core::ffi::c_int
            || ix == 0x7ff00000 as ::core::ffi::c_int && lx != 0 as ::core::ffi::c_uint
            || iy > 0x7ff00000 as ::core::ffi::c_int
            || iy == 0x7ff00000 as ::core::ffi::c_int && ly != 0 as ::core::ffi::c_uint
        {
            return x + y;
        }
        yisint = 0 as ::core::ffi::c_int;
        if hx < 0 as ::core::ffi::c_int {
            if iy >= 0x43400000 as ::core::ffi::c_int {
                yisint = 2 as ::core::ffi::c_int;
            } else if iy >= 0x3ff00000 as ::core::ffi::c_int {
                k = (iy >> 20 as ::core::ffi::c_int) - 0x3ff as ::core::ffi::c_int;
                if k > 20 as ::core::ffi::c_int {
                    j = (ly >> 52 as ::core::ffi::c_int - k) as ::core::ffi::c_int;
                    if (j << 52 as ::core::ffi::c_int - k) as uint32_t == ly {
                        yisint = 2 as ::core::ffi::c_int - (j & 1 as ::core::ffi::c_int);
                    }
                } else if ly == 0 as ::core::ffi::c_uint {
                    j = iy >> 20 as ::core::ffi::c_int - k;
                    if j << 20 as ::core::ffi::c_int - k == iy {
                        yisint = 2 as ::core::ffi::c_int - (j & 1 as ::core::ffi::c_int);
                    }
                }
            }
        }
        if ly == 0 as ::core::ffi::c_uint {
            if iy == 0x7ff00000 as ::core::ffi::c_int {
                if (ix - 0x3ff00000 as ::core::ffi::c_int) as ::core::ffi::c_uint | lx
                    == 0 as ::core::ffi::c_uint
                {
                    return y - y;
                } else if ix >= 0x3ff00000 as ::core::ffi::c_int {
                    return if hy >= 0 as ::core::ffi::c_int { y } else { zero };
                } else {
                    return if hy < 0 as ::core::ffi::c_int { -y } else { zero };
                }
            }
            if iy == 0x3ff00000 as ::core::ffi::c_int {
                if hy < 0 as ::core::ffi::c_int {
                    return one / x;
                } else {
                    return x;
                }
            }
            if hy == 0x40000000 as ::core::ffi::c_int {
                return x * x;
            }
            if hy == 0x3fe00000 as ::core::ffi::c_int {
                if hx >= 0 as ::core::ffi::c_int {
                    return sqrt(x);
                }
            }
        }
        ax = fabs(x);
        if lx == 0 as ::core::ffi::c_uint {
            if ix == 0x7ff00000 as ::core::ffi::c_int
                || ix == 0 as ::core::ffi::c_int
                || ix == 0x3ff00000 as ::core::ffi::c_int
            {
                z = ax;
                if hy < 0 as ::core::ffi::c_int {
                    z = one / z;
                }
                if hx < 0 as ::core::ffi::c_int {
                    if ix - 0x3ff00000 as ::core::ffi::c_int | yisint == 0 as ::core::ffi::c_int {
                        z = (z - z) / (z - z);
                    } else if yisint == 1 as ::core::ffi::c_int {
                        z = -z;
                    }
                }
                return z;
            }
        }
        n = (hx >> 31 as ::core::ffi::c_int) + 1 as ::core::ffi::c_int;
        if n | yisint == 0 as ::core::ffi::c_int {
            return (x - x) / (x - x);
        }
        s = one;
        if n | yisint - 1 as ::core::ffi::c_int == 0 as ::core::ffi::c_int {
            s = -one;
        }
        if iy > 0x41e00000 as ::core::ffi::c_int {
            if iy > 0x43f00000 as ::core::ffi::c_int {
                if ix <= 0x3fefffff as ::core::ffi::c_int {
                    return if hy < 0 as ::core::ffi::c_int {
                        huge * huge
                    } else {
                        tiny * tiny
                    };
                }
                if ix >= 0x3ff00000 as ::core::ffi::c_int {
                    return if hy > 0 as ::core::ffi::c_int {
                        huge * huge
                    } else {
                        tiny * tiny
                    };
                }
            }
            if ix < 0x3fefffff as ::core::ffi::c_int {
                return if hy < 0 as ::core::ffi::c_int {
                    s * huge * huge
                } else {
                    s * tiny * tiny
                };
            }
            if ix > 0x3ff00000 as ::core::ffi::c_int {
                return if hy > 0 as ::core::ffi::c_int {
                    s * huge * huge
                } else {
                    s * tiny * tiny
                };
            }
            t = ax - one;
            w = t * t * (0.5f64 - t * (0.3333333333333333333333f64 - t * 0.25f64));
            u = ivln2_h * t;
            v = t * ivln2_l - w * ivln2;
            t1 = u + v;
            let mut sl_u: ieee_double_shape_type = ieee_double_shape_type { value: 0. };
            sl_u.value = t1;
            sl_u.parts.lsw = 0 as uint32_t;
            t1 = sl_u.value;
            t2 = v - (t1 - u);
        } else {
            let mut ss: ::core::ffi::c_double = 0.;
            let mut s2: ::core::ffi::c_double = 0.;
            let mut s_h: ::core::ffi::c_double = 0.;
            let mut s_l: ::core::ffi::c_double = 0.;
            let mut t_h: ::core::ffi::c_double = 0.;
            let mut t_l: ::core::ffi::c_double = 0.;
            n = 0 as ::core::ffi::c_int;
            if ix < 0x100000 as ::core::ffi::c_int {
                ax *= two53;
                n -= 53 as ::core::ffi::c_int;
                let mut gh_u: ieee_double_shape_type = ieee_double_shape_type { value: 0. };
                gh_u.value = ax;
                ix = gh_u.parts.msw as ::core::ffi::c_int;
            }
            n += (ix >> 20 as ::core::ffi::c_int) - 0x3ff as ::core::ffi::c_int;
            j = ix & 0xfffff as ::core::ffi::c_int;
            ix = j | 0x3ff00000 as ::core::ffi::c_int;
            if j <= 0x3988e as ::core::ffi::c_int {
                k = 0 as ::core::ffi::c_int;
            } else if j < 0xbb67a as ::core::ffi::c_int {
                k = 1 as ::core::ffi::c_int;
            } else {
                k = 0 as ::core::ffi::c_int;
                n += 1 as ::core::ffi::c_int;
                ix -= 0x100000 as ::core::ffi::c_int;
            }
            let mut sh_u: ieee_double_shape_type = ieee_double_shape_type { value: 0. };
            sh_u.value = ax;
            sh_u.parts.msw = ix as uint32_t;
            ax = sh_u.value;
            u = ax - bp[k as usize];
            v = one / (ax + bp[k as usize]);
            ss = u * v;
            s_h = ss;
            let mut sl_u_0: ieee_double_shape_type = ieee_double_shape_type { value: 0. };
            sl_u_0.value = s_h;
            sl_u_0.parts.lsw = 0 as uint32_t;
            s_h = sl_u_0.value;
            t_h = zero;
            let mut sh_u_0: ieee_double_shape_type = ieee_double_shape_type { value: 0. };
            sh_u_0.value = t_h;
            sh_u_0.parts.msw = ((ix >> 1 as ::core::ffi::c_int | 0x20000000 as ::core::ffi::c_int)
                + 0x80000 as ::core::ffi::c_int
                + (k << 18 as ::core::ffi::c_int)) as uint32_t;
            t_h = sh_u_0.value;
            t_l = ax - (t_h - bp[k as usize]);
            s_l = v * (u - s_h * t_h - s_h * t_l);
            s2 = ss * ss;
            r = s2 * s2 * (L1 + s2 * (L2 + s2 * (L3 + s2 * (L4 + s2 * (L5 + s2 * L6)))));
            r += s_l * (s_h + ss);
            s2 = s_h * s_h;
            t_h = 3.0f64 + s2 + r;
            let mut sl_u_1: ieee_double_shape_type = ieee_double_shape_type { value: 0. };
            sl_u_1.value = t_h;
            sl_u_1.parts.lsw = 0 as uint32_t;
            t_h = sl_u_1.value;
            t_l = r - (t_h - 3.0f64 - s2);
            u = s_h * t_h;
            v = s_l * t_h + t_l * ss;
            p_h = u + v;
            let mut sl_u_2: ieee_double_shape_type = ieee_double_shape_type { value: 0. };
            sl_u_2.value = p_h;
            sl_u_2.parts.lsw = 0 as uint32_t;
            p_h = sl_u_2.value;
            p_l = v - (p_h - u);
            z_h = cp_h * p_h;
            z_l = cp_l * p_h + p_l * cp + dp_l[k as usize];
            t = n as ::core::ffi::c_double;
            t1 = z_h + z_l + dp_h[k as usize] + t;
            let mut sl_u_3: ieee_double_shape_type = ieee_double_shape_type { value: 0. };
            sl_u_3.value = t1;
            sl_u_3.parts.lsw = 0 as uint32_t;
            t1 = sl_u_3.value;
            t2 = z_l - (t1 - t - dp_h[k as usize] - z_h);
        }
        y1 = y;
        let mut sl_u_4: ieee_double_shape_type = ieee_double_shape_type { value: 0. };
        sl_u_4.value = y1;
        sl_u_4.parts.lsw = 0 as uint32_t;
        y1 = sl_u_4.value;
        p_l = (y - y1) * t1 + y * t2;
        p_h = y1 * t1;
        z = p_l + p_h;
        let mut ew_u_1: ieee_double_shape_type = ieee_double_shape_type { value: 0. };
        ew_u_1.value = z;
        j = ew_u_1.parts.msw as ::core::ffi::c_int;
        i = ew_u_1.parts.lsw as ::core::ffi::c_int;
        if j >= 0x40900000 as ::core::ffi::c_int {
            if j - 0x40900000 as ::core::ffi::c_int | i != 0 as ::core::ffi::c_int {
                return s * huge * huge;
            } else if p_l + ovt > z - p_h {
                return s * huge * huge;
            }
        } else if j & 0x7fffffff as ::core::ffi::c_int >= 0x4090cc00 as ::core::ffi::c_int {
            if (j as ::core::ffi::c_uint).wrapping_sub(0xc090cc00 as ::core::ffi::c_uint)
                | i as ::core::ffi::c_uint
                != 0 as ::core::ffi::c_uint
            {
                return s * tiny * tiny;
            } else if p_l <= z - p_h {
                return s * tiny * tiny;
            }
        }
        i = j & 0x7fffffff as ::core::ffi::c_int;
        k = (i >> 20 as ::core::ffi::c_int) - 0x3ff as ::core::ffi::c_int;
        n = 0 as ::core::ffi::c_int;
        if i > 0x3fe00000 as ::core::ffi::c_int {
            n = j + (0x100000 as ::core::ffi::c_int >> k + 1 as ::core::ffi::c_int);
            k = ((n & 0x7fffffff as ::core::ffi::c_int) >> 20 as ::core::ffi::c_int)
                - 0x3ff as ::core::ffi::c_int;
            t = zero;
            let mut sh_u_1: ieee_double_shape_type = ieee_double_shape_type { value: 0. };
            sh_u_1.value = t;
            sh_u_1.parts.msw = (n & !(0xfffff as ::core::ffi::c_int >> k)) as uint32_t;
            t = sh_u_1.value;
            n = (n & 0xfffff as ::core::ffi::c_int | 0x100000 as ::core::ffi::c_int)
                >> 20 as ::core::ffi::c_int - k;
            if j < 0 as ::core::ffi::c_int {
                n = -n;
            }
            p_h -= t;
        }
        t = p_l + p_h;
        let mut sl_u_5: ieee_double_shape_type = ieee_double_shape_type { value: 0. };
        sl_u_5.value = t;
        sl_u_5.parts.lsw = 0 as uint32_t;
        t = sl_u_5.value;
        u = t * lg2_h;
        v = (p_l - (t - p_h)) * lg2 + t * lg2_l;
        z = u + v;
        w = v - (z - u);
        t = z * z;
        t1 = z - t * (P1 + t * (P2 + t * (P3 + t * (P4 + t * P5))));
        r = z * t1 / (t1 - two) - (w + z * w);
        z = one - (r - z);
        let mut gh_u_0: ieee_double_shape_type = ieee_double_shape_type { value: 0. };
        gh_u_0.value = z;
        j = gh_u_0.parts.msw as ::core::ffi::c_int;
        j += n << 20 as ::core::ffi::c_int;
        if j >> 20 as ::core::ffi::c_int <= 0 as ::core::ffi::c_int {
            z = scalbn(z, n);
        } else {
            let mut sh_u_2: ieee_double_shape_type = ieee_double_shape_type { value: 0. };
            sh_u_2.value = z;
            sh_u_2.parts.msw = j as uint32_t;
            z = sh_u_2.value;
        }
        return s * z;
    }
}
unsafe extern "C" fn custom_exp(mut x: ::core::ffi::c_double) -> ::core::ffi::c_double {
    unsafe {
        let one: ::core::ffi::c_double = 1.0f64;
        let halF: [::core::ffi::c_double; 2] = [0.5f64, -0.5f64];
        let huge: ::core::ffi::c_double = 1.0e+300f64;
        let twom1000: ::core::ffi::c_double = 9.33263618503218878990e-302f64;
        let o_threshold: ::core::ffi::c_double = 7.09782712893383973096e+02f64;
        let u_threshold: ::core::ffi::c_double = -7.45133219101941108420e+02f64;
        let ln2HI: [::core::ffi::c_double; 2] =
            [6.93147180369123816490e-01f64, -6.93147180369123816490e-01f64];
        let ln2LO: [::core::ffi::c_double; 2] =
            [1.90821492927058770002e-10f64, -1.90821492927058770002e-10f64];
        let invln2: ::core::ffi::c_double = 1.44269504088896338700e+00f64;
        let P1: ::core::ffi::c_double = 1.66666666666666019037e-01f64;
        let P2: ::core::ffi::c_double = -2.77777777770155933842e-03f64;
        let P3: ::core::ffi::c_double = 6.61375632143793436117e-05f64;
        let P4: ::core::ffi::c_double = -1.65339022054652515390e-06f64;
        let P5: ::core::ffi::c_double = 4.13813679705723846039e-08f64;
        let mut y: ::core::ffi::c_double = 0.;
        let mut hi: ::core::ffi::c_double = 0.0f64;
        let mut lo: ::core::ffi::c_double = 0.0f64;
        let mut c: ::core::ffi::c_double = 0.;
        let mut t: ::core::ffi::c_double = 0.;
        let mut k: int32_t = 0 as int32_t;
        let mut xsb: int32_t = 0;
        let mut hx: uint32_t = 0;
        let mut gh_u: ieee_double_shape_type = ieee_double_shape_type { value: 0. };
        gh_u.value = x;
        hx = gh_u.parts.msw;
        xsb = (hx >> 31 as ::core::ffi::c_int & 1 as uint32_t) as int32_t;
        hx &= 0x7fffffff as ::core::ffi::c_int as uint32_t;
        if hx >= 0x40862e42 as ::core::ffi::c_int as uint32_t {
            if hx >= 0x7ff00000 as ::core::ffi::c_int as uint32_t {
                let mut lx: uint32_t = 0;
                let mut gl_u: ieee_double_shape_type = ieee_double_shape_type { value: 0. };
                gl_u.value = x;
                lx = gl_u.parts.lsw;
                if hx & 0xfffff as ::core::ffi::c_int as uint32_t | lx != 0 as uint32_t {
                    return x + x;
                } else {
                    return if xsb == 0 as ::core::ffi::c_int { x } else { 0.0f64 };
                }
            }
            if x > o_threshold {
                return huge * huge;
            }
            if x < u_threshold {
                return twom1000 * twom1000;
            }
        }
        if hx > 0x3fd62e42 as ::core::ffi::c_int as uint32_t {
            if hx < 0x3ff0a2b2 as ::core::ffi::c_int as uint32_t {
                hi = x - ln2HI[xsb as usize];
                lo = ln2LO[xsb as usize];
                k = 1 as int32_t - xsb - xsb;
            } else {
                k = (invln2 * x + halF[xsb as usize]) as int32_t;
                t = k as ::core::ffi::c_double;
                hi = x - t * ln2HI[0 as ::core::ffi::c_int as usize];
                lo = t * ln2LO[0 as ::core::ffi::c_int as usize];
            }
            x = hi - lo;
        } else if hx < 0x3e300000 as ::core::ffi::c_int as uint32_t {
            if huge + x > one {
                return one + x;
            }
        } else {
            k = 0 as ::core::ffi::c_int as int32_t;
        }
        t = x * x;
        c = x - t * (P1 + t * (P2 + t * (P3 + t * (P4 + t * P5))));
        if k == 0 as ::core::ffi::c_int {
            return one - (x * c / (c - 2.0f64) - x);
        } else {
            y = one - (lo - x * c / (2.0f64 - c) - hi);
        }
        if k >= -(1021 as ::core::ffi::c_int) {
            let mut hy: uint32_t = 0;
            let mut gh_u_0: ieee_double_shape_type = ieee_double_shape_type { value: 0. };
            gh_u_0.value = y;
            hy = gh_u_0.parts.msw;
            let mut sh_u: ieee_double_shape_type = ieee_double_shape_type { value: 0. };
            sh_u.value = y;
            sh_u.parts.msw = hy.wrapping_add((k << 20 as ::core::ffi::c_int) as uint32_t);
            y = sh_u.value;
            return y;
        } else {
            let mut hy_0: uint32_t = 0;
            let mut gh_u_1: ieee_double_shape_type = ieee_double_shape_type { value: 0. };
            gh_u_1.value = y;
            hy_0 = gh_u_1.parts.msw;
            let mut sh_u_0: ieee_double_shape_type = ieee_double_shape_type { value: 0. };
            sh_u_0.value = y;
            sh_u_0.parts.msw = hy_0.wrapping_add(
                ((k as ::core::ffi::c_int + 1000 as ::core::ffi::c_int) << 20 as ::core::ffi::c_int)
                    as uint32_t,
            );
            y = sh_u_0.value;
            return y * twom1000;
        };
    }
}
unsafe extern "C" fn custom_sinh(mut x: ::core::ffi::c_double) -> ::core::ffi::c_double {
    unsafe {
        let mut ex: ::core::ffi::c_double = custom_exp(x);
        return (ex * ex - 1 as ::core::ffi::c_int as ::core::ffi::c_double)
            / (2 as ::core::ffi::c_int as ::core::ffi::c_double * ex);
    }
}
unsafe extern "C" fn custom_cosh(mut x: ::core::ffi::c_double) -> ::core::ffi::c_double {
    unsafe {
        let mut ex: ::core::ffi::c_double = custom_exp(x);
        return (ex * ex + 1 as ::core::ffi::c_int as ::core::ffi::c_double)
            / (2 as ::core::ffi::c_int as ::core::ffi::c_double * ex);
    }
}
unsafe extern "C" fn custom_tanh(mut x: ::core::ffi::c_double) -> ::core::ffi::c_double {
    unsafe {
        let mut e2x: ::core::ffi::c_double = custom_exp(2 as ::core::ffi::c_int as ::core::ffi::c_double * x);
        return (e2x - 1 as ::core::ffi::c_int as ::core::ffi::c_double)
            / (e2x + 1 as ::core::ffi::c_int as ::core::ffi::c_double);
    }
}
unsafe extern "C" fn math_abs(mut L: *mut lua_State) -> ::core::ffi::c_int {
    unsafe {
        lua_pushnumber(
            L,
            custom_fabs(luaL_checknumber(L, 1 as ::core::ffi::c_int) as ::core::ffi::c_double) as lua_Number,
        );
        return 1 as ::core::ffi::c_int;
    }
}
unsafe extern "C" fn math_sin(mut L: *mut lua_State) -> ::core::ffi::c_int {
    unsafe {
        lua_pushnumber(
            L,
            custom_sin(luaL_checknumber(L, 1 as ::core::ffi::c_int) as ::core::ffi::c_double) as lua_Number,
        );
        return 1 as ::core::ffi::c_int;
    }
}
unsafe extern "C" fn math_sinh(mut L: *mut lua_State) -> ::core::ffi::c_int {
    unsafe {
        lua_pushnumber(
            L,
            custom_sinh(luaL_checknumber(L, 1 as ::core::ffi::c_int) as ::core::ffi::c_double) as lua_Number,
        );
        return 1 as ::core::ffi::c_int;
    }
}
unsafe extern "C" fn math_cos(mut L: *mut lua_State) -> ::core::ffi::c_int {
    unsafe {
        lua_pushnumber(
            L,
            custom_cos(luaL_checknumber(L, 1 as ::core::ffi::c_int) as ::core::ffi::c_double) as lua_Number,
        );
        return 1 as ::core::ffi::c_int;
    }
}
unsafe extern "C" fn math_cosh(mut L: *mut lua_State) -> ::core::ffi::c_int {
    unsafe {
        lua_pushnumber(
            L,
            custom_cosh(luaL_checknumber(L, 1 as ::core::ffi::c_int) as ::core::ffi::c_double) as lua_Number,
        );
        return 1 as ::core::ffi::c_int;
    }
}
unsafe extern "C" fn math_tan(mut L: *mut lua_State) -> ::core::ffi::c_int {
    unsafe {
        lua_pushnumber(
            L,
            custom_tan(luaL_checknumber(L, 1 as ::core::ffi::c_int) as ::core::ffi::c_double) as lua_Number,
        );
        return 1 as ::core::ffi::c_int;
    }
}
unsafe extern "C" fn math_tanh(mut L: *mut lua_State) -> ::core::ffi::c_int {
    unsafe {
        lua_pushnumber(
            L,
            custom_tanh(luaL_checknumber(L, 1 as ::core::ffi::c_int) as ::core::ffi::c_double) as lua_Number,
        );
        return 1 as ::core::ffi::c_int;
    }
}
unsafe extern "C" fn math_asin(mut L: *mut lua_State) -> ::core::ffi::c_int {
    unsafe {
        lua_pushnumber(
            L,
            custom_asin(luaL_checknumber(L, 1 as ::core::ffi::c_int) as ::core::ffi::c_double) as lua_Number,
        );
        return 1 as ::core::ffi::c_int;
    }
}
unsafe extern "C" fn math_acos(mut L: *mut lua_State) -> ::core::ffi::c_int {
    unsafe {
        lua_pushnumber(
            L,
            custom_acos(luaL_checknumber(L, 1 as ::core::ffi::c_int) as ::core::ffi::c_double) as lua_Number,
        );
        return 1 as ::core::ffi::c_int;
    }
}
unsafe extern "C" fn math_atan(mut L: *mut lua_State) -> ::core::ffi::c_int {
    unsafe {
        lua_pushnumber(
            L,
            custom_atan(luaL_checknumber(L, 1 as ::core::ffi::c_int) as ::core::ffi::c_double) as lua_Number,
        );
        return 1 as ::core::ffi::c_int;
    }
}
unsafe extern "C" fn math_atan2(mut L: *mut lua_State) -> ::core::ffi::c_int {
    unsafe {
        lua_pushnumber(
            L,
            custom_atan2(
                luaL_checknumber(L, 1 as ::core::ffi::c_int) as ::core::ffi::c_double,
                luaL_checknumber(L, 2 as ::core::ffi::c_int) as ::core::ffi::c_double,
            ) as lua_Number,
        );
        return 1 as ::core::ffi::c_int;
    }
}
unsafe extern "C" fn math_ceil(mut L: *mut lua_State) -> ::core::ffi::c_int {
    unsafe {
        lua_pushnumber(
            L,
            ceil(luaL_checknumber(L, 1 as ::core::ffi::c_int) as ::core::ffi::c_double) as lua_Number,
        );
        return 1 as ::core::ffi::c_int;
    }
}
unsafe extern "C" fn math_floor(mut L: *mut lua_State) -> ::core::ffi::c_int {
    unsafe {
        lua_pushnumber(
            L,
            floor(luaL_checknumber(L, 1 as ::core::ffi::c_int) as ::core::ffi::c_double) as lua_Number,
        );
        return 1 as ::core::ffi::c_int;
    }
}
unsafe extern "C" fn math_fmod(mut L: *mut lua_State) -> ::core::ffi::c_int {
    unsafe {
        lua_pushnumber(
            L,
            fmod(
                luaL_checknumber(L, 1 as ::core::ffi::c_int) as ::core::ffi::c_double,
                luaL_checknumber(L, 2 as ::core::ffi::c_int) as ::core::ffi::c_double,
            ) as lua_Number,
        );
        return 1 as ::core::ffi::c_int;
    }
}
unsafe extern "C" fn math_modf(mut L: *mut lua_State) -> ::core::ffi::c_int {
    unsafe {
        let mut ip: lua_Number = 0.;
        let mut fp: lua_Number = modf(
            luaL_checknumber(L, 1 as ::core::ffi::c_int) as ::core::ffi::c_double,
            &raw mut ip,
        ) as lua_Number;
        lua_pushnumber(L, ip);
        lua_pushnumber(L, fp);
        return 2 as ::core::ffi::c_int;
    }
}
unsafe extern "C" fn math_sqrt(mut L: *mut lua_State) -> ::core::ffi::c_int {
    unsafe {
        lua_pushnumber(
            L,
            sqrt(luaL_checknumber(L, 1 as ::core::ffi::c_int) as ::core::ffi::c_double) as lua_Number,
        );
        return 1 as ::core::ffi::c_int;
    }
}
unsafe extern "C" fn math_pow(mut L: *mut lua_State) -> ::core::ffi::c_int {
    unsafe {
        lua_pushnumber(
            L,
            custom_pow(
                luaL_checknumber(L, 1 as ::core::ffi::c_int) as ::core::ffi::c_double,
                luaL_checknumber(L, 2 as ::core::ffi::c_int) as ::core::ffi::c_double,
            ) as lua_Number,
        );
        return 1 as ::core::ffi::c_int;
    }
}
unsafe extern "C" fn math_log(mut L: *mut lua_State) -> ::core::ffi::c_int {
    unsafe {
        let mut x: lua_Number = luaL_checknumber(L, 1 as ::core::ffi::c_int);
        let mut res: lua_Number = 0.;
        if lua_type(L, 2 as ::core::ffi::c_int) <= 0 as ::core::ffi::c_int {
            res = custom_log(x as ::core::ffi::c_double) as lua_Number;
        } else {
            let mut base: lua_Number = luaL_checknumber(L, 2 as ::core::ffi::c_int);
            if base == 10.0f64 {
                res = custom_log10(x as ::core::ffi::c_double) as lua_Number;
            } else {
                res = (custom_log(x as ::core::ffi::c_double) / custom_log(base as ::core::ffi::c_double))
                    as lua_Number;
            }
        }
        lua_pushnumber(L, res);
        return 1 as ::core::ffi::c_int;
    }
}
unsafe extern "C" fn math_log10(mut L: *mut lua_State) -> ::core::ffi::c_int {
    unsafe {
        lua_pushnumber(
            L,
            custom_log10(luaL_checknumber(L, 1 as ::core::ffi::c_int) as ::core::ffi::c_double) as lua_Number,
        );
        return 1 as ::core::ffi::c_int;
    }
}
unsafe extern "C" fn math_exp(mut L: *mut lua_State) -> ::core::ffi::c_int {
    unsafe {
        lua_pushnumber(
            L,
            custom_exp(luaL_checknumber(L, 1 as ::core::ffi::c_int) as ::core::ffi::c_double) as lua_Number,
        );
        return 1 as ::core::ffi::c_int;
    }
}
unsafe extern "C" fn math_deg(mut L: *mut lua_State) -> ::core::ffi::c_int {
    unsafe {
        lua_pushnumber(
            L,
            luaL_checknumber(L, 1 as ::core::ffi::c_int) / (3.1415926535897932384626433832795f64 / 180.0f64),
        );
        return 1 as ::core::ffi::c_int;
    }
}
unsafe extern "C" fn math_rad(mut L: *mut lua_State) -> ::core::ffi::c_int {
    unsafe {
        lua_pushnumber(
            L,
            luaL_checknumber(L, 1 as ::core::ffi::c_int) * (3.1415926535897932384626433832795f64 / 180.0f64),
        );
        return 1 as ::core::ffi::c_int;
    }
}
unsafe extern "C" fn math_frexp(mut L: *mut lua_State) -> ::core::ffi::c_int {
    unsafe {
        let mut e: ::core::ffi::c_int = 0;
        lua_pushnumber(
            L,
            frexp(
                luaL_checknumber(L, 1 as ::core::ffi::c_int) as ::core::ffi::c_double,
                &raw mut e,
            ) as lua_Number,
        );
        lua_pushinteger(L, e as lua_Integer);
        return 2 as ::core::ffi::c_int;
    }
}
unsafe extern "C" fn math_ldexp(mut L: *mut lua_State) -> ::core::ffi::c_int {
    unsafe {
        lua_pushnumber(
            L,
            ldexp(
                luaL_checknumber(L, 1 as ::core::ffi::c_int) as ::core::ffi::c_double,
                luaL_checkinteger(L, 2 as ::core::ffi::c_int) as ::core::ffi::c_int,
            ) as lua_Number,
        );
        return 1 as ::core::ffi::c_int;
    }
}
unsafe extern "C" fn math_min(mut L: *mut lua_State) -> ::core::ffi::c_int {
    unsafe {
        let mut n: ::core::ffi::c_int = lua_gettop(L);
        let mut dmin: lua_Number = luaL_checknumber(L, 1 as ::core::ffi::c_int);
        let mut i: ::core::ffi::c_int = 0;
        i = 2 as ::core::ffi::c_int;
        while i <= n {
            let mut d: lua_Number = luaL_checknumber(L, i);
            if d < dmin {
                dmin = d;
            }
            i += 1;
        }
        lua_pushnumber(L, dmin);
        return 1 as ::core::ffi::c_int;
    }
}
unsafe extern "C" fn math_max(mut L: *mut lua_State) -> ::core::ffi::c_int {
    unsafe {
        let mut n: ::core::ffi::c_int = lua_gettop(L);
        let mut dmax: lua_Number = luaL_checknumber(L, 1 as ::core::ffi::c_int);
        let mut i: ::core::ffi::c_int = 0;
        i = 2 as ::core::ffi::c_int;
        while i <= n {
            let mut d: lua_Number = luaL_checknumber(L, i);
            if d > dmax {
                dmax = d;
            }
            i += 1;
        }
        lua_pushnumber(L, dmax);
        return 1 as ::core::ffi::c_int;
    }
}
static mut mathlib: [luaL_Reg; 27] = [
    luaL_Reg {
        name: b"abs\0".as_ptr() as *const ::core::ffi::c_char,
        func: Some(math_abs as unsafe extern "C" fn(*mut lua_State) -> ::core::ffi::c_int),
    },
    luaL_Reg {
        name: b"acos\0".as_ptr() as *const ::core::ffi::c_char,
        func: Some(math_acos as unsafe extern "C" fn(*mut lua_State) -> ::core::ffi::c_int),
    },
    luaL_Reg {
        name: b"asin\0".as_ptr() as *const ::core::ffi::c_char,
        func: Some(math_asin as unsafe extern "C" fn(*mut lua_State) -> ::core::ffi::c_int),
    },
    luaL_Reg {
        name: b"atan2\0".as_ptr() as *const ::core::ffi::c_char,
        func: Some(math_atan2 as unsafe extern "C" fn(*mut lua_State) -> ::core::ffi::c_int),
    },
    luaL_Reg {
        name: b"atan\0".as_ptr() as *const ::core::ffi::c_char,
        func: Some(math_atan as unsafe extern "C" fn(*mut lua_State) -> ::core::ffi::c_int),
    },
    luaL_Reg {
        name: b"ceil\0".as_ptr() as *const ::core::ffi::c_char,
        func: Some(math_ceil as unsafe extern "C" fn(*mut lua_State) -> ::core::ffi::c_int),
    },
    luaL_Reg {
        name: b"cosh\0".as_ptr() as *const ::core::ffi::c_char,
        func: Some(math_cosh as unsafe extern "C" fn(*mut lua_State) -> ::core::ffi::c_int),
    },
    luaL_Reg {
        name: b"cos\0".as_ptr() as *const ::core::ffi::c_char,
        func: Some(math_cos as unsafe extern "C" fn(*mut lua_State) -> ::core::ffi::c_int),
    },
    luaL_Reg {
        name: b"deg\0".as_ptr() as *const ::core::ffi::c_char,
        func: Some(math_deg as unsafe extern "C" fn(*mut lua_State) -> ::core::ffi::c_int),
    },
    luaL_Reg {
        name: b"exp\0".as_ptr() as *const ::core::ffi::c_char,
        func: Some(math_exp as unsafe extern "C" fn(*mut lua_State) -> ::core::ffi::c_int),
    },
    luaL_Reg {
        name: b"floor\0".as_ptr() as *const ::core::ffi::c_char,
        func: Some(math_floor as unsafe extern "C" fn(*mut lua_State) -> ::core::ffi::c_int),
    },
    luaL_Reg {
        name: b"fmod\0".as_ptr() as *const ::core::ffi::c_char,
        func: Some(math_fmod as unsafe extern "C" fn(*mut lua_State) -> ::core::ffi::c_int),
    },
    luaL_Reg {
        name: b"frexp\0".as_ptr() as *const ::core::ffi::c_char,
        func: Some(math_frexp as unsafe extern "C" fn(*mut lua_State) -> ::core::ffi::c_int),
    },
    luaL_Reg {
        name: b"ldexp\0".as_ptr() as *const ::core::ffi::c_char,
        func: Some(math_ldexp as unsafe extern "C" fn(*mut lua_State) -> ::core::ffi::c_int),
    },
    luaL_Reg {
        name: b"log10\0".as_ptr() as *const ::core::ffi::c_char,
        func: Some(math_log10 as unsafe extern "C" fn(*mut lua_State) -> ::core::ffi::c_int),
    },
    luaL_Reg {
        name: b"log\0".as_ptr() as *const ::core::ffi::c_char,
        func: Some(math_log as unsafe extern "C" fn(*mut lua_State) -> ::core::ffi::c_int),
    },
    luaL_Reg {
        name: b"max\0".as_ptr() as *const ::core::ffi::c_char,
        func: Some(math_max as unsafe extern "C" fn(*mut lua_State) -> ::core::ffi::c_int),
    },
    luaL_Reg {
        name: b"min\0".as_ptr() as *const ::core::ffi::c_char,
        func: Some(math_min as unsafe extern "C" fn(*mut lua_State) -> ::core::ffi::c_int),
    },
    luaL_Reg {
        name: b"modf\0".as_ptr() as *const ::core::ffi::c_char,
        func: Some(math_modf as unsafe extern "C" fn(*mut lua_State) -> ::core::ffi::c_int),
    },
    luaL_Reg {
        name: b"pow\0".as_ptr() as *const ::core::ffi::c_char,
        func: Some(math_pow as unsafe extern "C" fn(*mut lua_State) -> ::core::ffi::c_int),
    },
    luaL_Reg {
        name: b"rad\0".as_ptr() as *const ::core::ffi::c_char,
        func: Some(math_rad as unsafe extern "C" fn(*mut lua_State) -> ::core::ffi::c_int),
    },
    luaL_Reg {
        name: b"sinh\0".as_ptr() as *const ::core::ffi::c_char,
        func: Some(math_sinh as unsafe extern "C" fn(*mut lua_State) -> ::core::ffi::c_int),
    },
    luaL_Reg {
        name: b"sin\0".as_ptr() as *const ::core::ffi::c_char,
        func: Some(math_sin as unsafe extern "C" fn(*mut lua_State) -> ::core::ffi::c_int),
    },
    luaL_Reg {
        name: b"sqrt\0".as_ptr() as *const ::core::ffi::c_char,
        func: Some(math_sqrt as unsafe extern "C" fn(*mut lua_State) -> ::core::ffi::c_int),
    },
    luaL_Reg {
        name: b"tanh\0".as_ptr() as *const ::core::ffi::c_char,
        func: Some(math_tanh as unsafe extern "C" fn(*mut lua_State) -> ::core::ffi::c_int),
    },
    luaL_Reg {
        name: b"tan\0".as_ptr() as *const ::core::ffi::c_char,
        func: Some(math_tan as unsafe extern "C" fn(*mut lua_State) -> ::core::ffi::c_int),
    },
    luaL_Reg {
        name: ::core::ptr::null::<::core::ffi::c_char>(),
        func: None,
    },
];
#[no_mangle]
pub unsafe extern "C" fn luaopen_math(mut L: *mut lua_State) -> ::core::ffi::c_int {
    unsafe {
        lua_createtable(
            L,
            0 as ::core::ffi::c_int,
            (::core::mem::size_of::<[luaL_Reg; 27]>() as usize)
                .wrapping_div(::core::mem::size_of::<luaL_Reg>() as usize)
                .wrapping_sub(1 as usize) as ::core::ffi::c_int,
        );
        luaL_setfuncs(L, &raw const mathlib as *const luaL_Reg, 0 as ::core::ffi::c_int);
        lua_pushnumber(L, 3.1415926535897932384626433832795f64);
        lua_setfield(
            L,
            -(2 as ::core::ffi::c_int),
            b"pi\0".as_ptr() as *const ::core::ffi::c_char,
        );
        lua_pushnumber(L, ::core::f64::INFINITY);
        lua_setfield(
            L,
            -(2 as ::core::ffi::c_int),
            b"huge\0".as_ptr() as *const ::core::ffi::c_char,
        );
        return 1 as ::core::ffi::c_int;
    }
}
