use crate::ffi::lua_core::{luaH_getstr, luaS_new};
use crate::ffi::lua_statics::luaO_nilobject_;
pub use crate::ldo::{
    global_State, l_mem, lu_byte, lu_int32, lu_mem, lua_Alloc, lua_CFunction, lua_Debug, lua_Hook,
    lua_Number, lua_State, lua_TValue, lua_longjmp, ptrdiff_t, size_t, stringtable, CClosure, CallInfo,
    CallInfoC, CallInfoLua, CallInfoUnion, Closure, GCObject, GCheader, Instruction, LClosure, L_Umaxalign,
    LocVar, Mbuffer, Node, Proto, StkId, TKey, TKeyNodeKey, TString, TStringHeader, TValue, Table, Udata,
    UdataHeader, UpVal, UpValOpen, UpValUnion, Upvaldesc, Value, TMS,
};
pub const TM_N: TMS = 17;
pub const TM_CALL: TMS = 16;
pub const TM_CONCAT: TMS = 15;
pub const TM_LE: TMS = 14;
pub const TM_LT: TMS = 13;
pub const TM_UNM: TMS = 12;
pub const TM_POW: TMS = 11;
pub const TM_MOD: TMS = 10;
pub const TM_DIV: TMS = 9;
pub const TM_MUL: TMS = 8;
pub const TM_SUB: TMS = 7;
pub const TM_ADD: TMS = 6;
pub const TM_EQ: TMS = 5;
pub const TM_LEN: TMS = 4;
pub const TM_MODE: TMS = 3;
pub const TM_GC: TMS = 2;
pub const TM_NEWINDEX: TMS = 1;
pub const TM_INDEX: TMS = 0;
static mut udatatypename: [::core::ffi::c_char; 9] =
    unsafe { ::core::mem::transmute::<[u8; 9], [::core::ffi::c_char; 9]>(*b"userdata\0") };
#[no_mangle]
pub static mut luaT_typenames_: [*const ::core::ffi::c_char; 12] = [
    b"no value\0".as_ptr() as *const ::core::ffi::c_char,
    b"nil\0".as_ptr() as *const ::core::ffi::c_char,
    b"boolean\0".as_ptr() as *const ::core::ffi::c_char,
    &raw const udatatypename as *const ::core::ffi::c_char,
    b"number\0".as_ptr() as *const ::core::ffi::c_char,
    b"string\0".as_ptr() as *const ::core::ffi::c_char,
    b"table\0".as_ptr() as *const ::core::ffi::c_char,
    b"function\0".as_ptr() as *const ::core::ffi::c_char,
    &raw const udatatypename as *const ::core::ffi::c_char,
    b"thread\0".as_ptr() as *const ::core::ffi::c_char,
    b"proto\0".as_ptr() as *const ::core::ffi::c_char,
    b"upval\0".as_ptr() as *const ::core::ffi::c_char,
];
#[no_mangle]
pub unsafe extern "C" fn luaT_init(mut L: *mut lua_State) {
    unsafe {
        static mut luaT_eventname: [*const ::core::ffi::c_char; 17] = [
            b"__index\0".as_ptr() as *const ::core::ffi::c_char,
            b"__newindex\0".as_ptr() as *const ::core::ffi::c_char,
            b"__gc\0".as_ptr() as *const ::core::ffi::c_char,
            b"__mode\0".as_ptr() as *const ::core::ffi::c_char,
            b"__len\0".as_ptr() as *const ::core::ffi::c_char,
            b"__eq\0".as_ptr() as *const ::core::ffi::c_char,
            b"__add\0".as_ptr() as *const ::core::ffi::c_char,
            b"__sub\0".as_ptr() as *const ::core::ffi::c_char,
            b"__mul\0".as_ptr() as *const ::core::ffi::c_char,
            b"__div\0".as_ptr() as *const ::core::ffi::c_char,
            b"__mod\0".as_ptr() as *const ::core::ffi::c_char,
            b"__pow\0".as_ptr() as *const ::core::ffi::c_char,
            b"__unm\0".as_ptr() as *const ::core::ffi::c_char,
            b"__lt\0".as_ptr() as *const ::core::ffi::c_char,
            b"__le\0".as_ptr() as *const ::core::ffi::c_char,
            b"__concat\0".as_ptr() as *const ::core::ffi::c_char,
            b"__call\0".as_ptr() as *const ::core::ffi::c_char,
        ];
        let mut i: ::core::ffi::c_int = 0;
        i = 0 as ::core::ffi::c_int;
        while i < TM_N as ::core::ffi::c_int {
            (*(*L).l_G).tmname[i as usize] = luaS_new(L, luaT_eventname[i as usize]);
            (*(*(*L).l_G).tmname[i as usize]).tsv.marked =
                ((*(*(*L).l_G).tmname[i as usize]).tsv.marked as ::core::ffi::c_int
                    | (1 as ::core::ffi::c_int) << 5 as ::core::ffi::c_int) as lu_byte;
            i += 1;
        }
    }
}
#[no_mangle]
pub unsafe extern "C" fn luaT_gettm(
    mut events: *mut Table,
    mut event: TMS,
    mut ename: *mut TString,
) -> *const TValue {
    unsafe {
        let mut tm: *const TValue = luaH_getstr(events, ename);
        debug_assert!(event as ::core::ffi::c_uint <= TM_EQ as ::core::ffi::c_int as ::core::ffi::c_uint);
        if (*tm).tt_ == 0 as ::core::ffi::c_int {
            (*events).flags = ((*events).flags as ::core::ffi::c_int
                | ((1 as ::core::ffi::c_uint) << event as ::core::ffi::c_uint) as lu_byte
                    as ::core::ffi::c_int) as lu_byte;
            return ::core::ptr::null::<TValue>();
        } else {
            return tm;
        };
    }
}
#[no_mangle]
pub unsafe extern "C" fn luaT_gettmbyobj(
    mut L: *mut lua_State,
    mut o: *const TValue,
    mut event: TMS,
) -> *const TValue {
    unsafe {
        let mut mt: *mut Table = ::core::ptr::null_mut::<Table>();
        match (*o).tt_ & 0xf as ::core::ffi::c_int {
            5 => {
                debug_assert!(
                    (*o).tt_
                        == 5 as ::core::ffi::c_int | (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int
                );
                mt = (*&raw mut (*(*o).value_.gc).h).metatable as *mut Table;
            }
            7 => {
                debug_assert!(
                    (*o).tt_
                        == 7 as ::core::ffi::c_int | (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int
                );
                mt = (*&raw mut (*(*o).value_.gc).u).uv.metatable as *mut Table;
            }
            _ => {
                mt = (*(*L).l_G).mt[((*o).tt_ & 0xf as ::core::ffi::c_int) as usize] as *mut Table;
            }
        }
        return if !mt.is_null() {
            luaH_getstr(mt, (*(*L).l_G).tmname[event as usize])
        } else {
            &raw const luaO_nilobject_
        };
    }
}
