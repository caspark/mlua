use crate::ffi::lua_api::{
    luaL_getsubtable, luaL_requiref, lua_pushcclosure, lua_setfield, lua_settop, luaopen_base, luaopen_bit32,
    luaopen_fulldebug, luaopen_math, luaopen_partialdebug, luaopen_string, luaopen_table,
};
pub use crate::lauxlib::luaL_Reg;
pub use crate::ldo::{lua_CFunction, lua_State};
static mut loadedlibs: [luaL_Reg; 6] = [
    luaL_Reg {
        name: b"_G\0".as_ptr() as *const ::core::ffi::c_char,
        func: Some(luaopen_base as unsafe extern "C" fn(*mut lua_State) -> ::core::ffi::c_int),
    },
    luaL_Reg {
        name: b"table\0".as_ptr() as *const ::core::ffi::c_char,
        func: Some(luaopen_table as unsafe extern "C" fn(*mut lua_State) -> ::core::ffi::c_int),
    },
    luaL_Reg {
        name: b"string\0".as_ptr() as *const ::core::ffi::c_char,
        func: Some(luaopen_string as unsafe extern "C" fn(*mut lua_State) -> ::core::ffi::c_int),
    },
    luaL_Reg {
        name: b"bit32\0".as_ptr() as *const ::core::ffi::c_char,
        func: Some(luaopen_bit32 as unsafe extern "C" fn(*mut lua_State) -> ::core::ffi::c_int),
    },
    luaL_Reg {
        name: b"math\0".as_ptr() as *const ::core::ffi::c_char,
        func: Some(luaopen_math as unsafe extern "C" fn(*mut lua_State) -> ::core::ffi::c_int),
    },
    luaL_Reg {
        name: ::core::ptr::null::<::core::ffi::c_char>(),
        func: None,
    },
];
static mut preloadedlibs: [luaL_Reg; 1] = [luaL_Reg {
    name: ::core::ptr::null::<::core::ffi::c_char>(),
    func: None,
}];
#[no_mangle]
pub unsafe extern "C" fn luaL_openlibs(mut L: *mut lua_State, mut loadFullDebug: ::core::ffi::c_int) {
    unsafe {
        let mut lib: *const luaL_Reg = ::core::ptr::null::<luaL_Reg>();
        lib = &raw const loadedlibs as *const luaL_Reg;
        while (*lib).func.is_some() {
            luaL_requiref(L, (*lib).name, (*lib).func, 1 as ::core::ffi::c_int);
            lua_settop(L, -(1 as ::core::ffi::c_int) - 1 as ::core::ffi::c_int);
            lib = lib.offset(1);
        }
        if loadFullDebug != 0 {
            luaL_requiref(
                L,
                b"debug\0".as_ptr() as *const ::core::ffi::c_char,
                Some(luaopen_fulldebug as unsafe extern "C" fn(*mut lua_State) -> ::core::ffi::c_int),
                1 as ::core::ffi::c_int,
            );
            lua_settop(L, -(1 as ::core::ffi::c_int) - 1 as ::core::ffi::c_int);
        } else {
            luaL_requiref(
                L,
                b"debug\0".as_ptr() as *const ::core::ffi::c_char,
                Some(luaopen_partialdebug as unsafe extern "C" fn(*mut lua_State) -> ::core::ffi::c_int),
                1 as ::core::ffi::c_int,
            );
            lua_settop(L, -(1 as ::core::ffi::c_int) - 1 as ::core::ffi::c_int);
        }
        luaL_getsubtable(
            L,
            -(1000000 as ::core::ffi::c_int) - 1000 as ::core::ffi::c_int,
            b"_PRELOAD\0".as_ptr() as *const ::core::ffi::c_char,
        );
        lib = &raw const preloadedlibs as *const luaL_Reg;
        while (*lib).func.is_some() {
            lua_pushcclosure(L, (*lib).func, 0 as ::core::ffi::c_int);
            lua_setfield(L, -(2 as ::core::ffi::c_int), (*lib).name);
            lib = lib.offset(1);
        }
        lua_settop(L, -(1 as ::core::ffi::c_int) - 1 as ::core::ffi::c_int);
    }
}
