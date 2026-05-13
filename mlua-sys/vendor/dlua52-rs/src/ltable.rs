use crate::ffi::c::{frexp, nextafter};
use crate::ffi::lua_core::{
    luaC_barrierback_, luaC_newobj, luaM_realloc_, luaM_toobig, luaO_ceillog2, luaS_hash, luaV_equalobj_,
};
use crate::ffi::lua_statics::luaO_nilobject_;
pub use crate::ldo::{
    global_State, l_mem, lu_byte, lu_int32, lu_mem, lua_Alloc, lua_CFunction, lua_Debug, lua_Hook,
    lua_Number, lua_State, lua_TValue, lua_longjmp, ptrdiff_t, size_t, stringtable, CClosure, CallInfo,
    CallInfoC, CallInfoLua, CallInfoUnion, Closure, GCObject, GCheader, Instruction, LClosure, L_Umaxalign,
    LocVar, Mbuffer, Node, Proto, StkId, TKey, TKeyNodeKey, TString, TStringHeader, TValue, Table, Udata,
    UdataHeader, UpVal, UpValOpen, UpValUnion, Upvaldesc, Value,
};
static mut dummynode_: Node = Node {
    i_val: lua_TValue {
        value_: Value {
            gc: ::core::ptr::null::<GCObject>() as *mut GCObject,
        },
        tt_: 0 as ::core::ffi::c_int,
    },
    i_key: TKey {
        nk: TKeyNodeKey {
            value_: Value {
                gc: ::core::ptr::null::<GCObject>() as *mut GCObject,
            },
            tt_: 0 as ::core::ffi::c_int,
            next: ::core::ptr::null::<Node>() as *mut Node,
        },
    },
    next: ::core::ptr::null::<Node>() as *mut Node,
    prev: ::core::ptr::null::<Node>() as *mut Node,
};
unsafe extern "C" fn hashnum(mut t: *const Table, mut n: lua_Number) -> *mut Node {
    unsafe {
        let mut i: ::core::ffi::c_int = 0;
        let mut e: ::core::ffi::c_int = 0;
        n = frexp(n as ::core::ffi::c_double, &raw mut e) as lua_Number
            * (2147483647 as ::core::ffi::c_int - 1024 as ::core::ffi::c_int) as lua_Number;
        if if n.is_infinite() {
            if n.is_sign_positive() {
                1
            } else {
                -1
            }
        } else {
            0
        } != 0
        {
            i = 2147483647 as ::core::ffi::c_int;
        } else {
            i = n as ::core::ffi::c_int;
        }
        i += e;
        if i < 0 as ::core::ffi::c_int {
            if i as ::core::ffi::c_uint == (0 as ::core::ffi::c_uint).wrapping_sub(i as ::core::ffi::c_uint) {
                i = 0 as ::core::ffi::c_int;
            }
            i = -i;
        }
        return (*t).node.offset(
            (i % (((1 as ::core::ffi::c_int) << (*t).lsizenode as ::core::ffi::c_int)
                - 1 as ::core::ffi::c_int
                | 1 as ::core::ffi::c_int)) as isize,
        ) as *mut Node;
    }
}
unsafe extern "C" fn mainposition(mut t: *const Table, mut key: *const TValue) -> *mut Node {
    unsafe {
        match (*key).tt_ & 0x3f as ::core::ffi::c_int {
            3 => {
                debug_assert!((*key).tt_ == 3 as ::core::ffi::c_int);
                return hashnum(t, (*key).value_.n);
            }
            20 => {
                debug_assert!((*key).tt_ & 0xf as ::core::ffi::c_int == 4 as ::core::ffi::c_int);
                let mut s: *mut TString = &raw mut (*(*key).value_.gc).ts;
                if (*s).tsv.extra as ::core::ffi::c_int == 0 as ::core::ffi::c_int {
                    (*s).tsv.hash = luaS_hash(
                        s.offset(1 as ::core::ffi::c_int as isize) as *const ::core::ffi::c_char,
                        (*s).tsv.len,
                        (*s).tsv.hash,
                    );
                    (*s).tsv.extra = 1 as lu_byte;
                }
                debug_assert!(
                    (1 as ::core::ffi::c_int) << (*t).lsizenode as ::core::ffi::c_int
                        & ((1 as ::core::ffi::c_int) << (*t).lsizenode as ::core::ffi::c_int)
                            - 1 as ::core::ffi::c_int
                        == 0 as ::core::ffi::c_int
                );
                debug_assert!((*key).tt_ & 0xf as ::core::ffi::c_int == 4 as ::core::ffi::c_int);
                return (*t).node.offset(
                    ((*&raw mut (*(*key).value_.gc).ts).tsv.hash
                        & (((1 as ::core::ffi::c_int) << (*t).lsizenode as ::core::ffi::c_int)
                            - 1 as ::core::ffi::c_int) as ::core::ffi::c_uint)
                        as ::core::ffi::c_int as isize,
                ) as *mut Node;
            }
            4 => {
                debug_assert!(
                    (1 as ::core::ffi::c_int) << (*t).lsizenode as ::core::ffi::c_int
                        & ((1 as ::core::ffi::c_int) << (*t).lsizenode as ::core::ffi::c_int)
                            - 1 as ::core::ffi::c_int
                        == 0 as ::core::ffi::c_int
                );
                debug_assert!((*key).tt_ & 0xf as ::core::ffi::c_int == 4 as ::core::ffi::c_int);
                return (*t).node.offset(
                    ((*&raw mut (*(*key).value_.gc).ts).tsv.hash
                        & (((1 as ::core::ffi::c_int) << (*t).lsizenode as ::core::ffi::c_int)
                            - 1 as ::core::ffi::c_int) as ::core::ffi::c_uint)
                        as ::core::ffi::c_int as isize,
                ) as *mut Node;
            }
            1 => {
                debug_assert!(
                    (1 as ::core::ffi::c_int) << (*t).lsizenode as ::core::ffi::c_int
                        & ((1 as ::core::ffi::c_int) << (*t).lsizenode as ::core::ffi::c_int)
                            - 1 as ::core::ffi::c_int
                        == 0 as ::core::ffi::c_int
                );
                debug_assert!((*key).tt_ == 1 as ::core::ffi::c_int);
                return (*t).node.offset(
                    ((*key).value_.b
                        & ((1 as ::core::ffi::c_int) << (*t).lsizenode as ::core::ffi::c_int)
                            - 1 as ::core::ffi::c_int) as isize,
                ) as *mut Node;
            }
            2 => {
                debug_assert!((*key).tt_ == 2 as ::core::ffi::c_int);
                return (*t)
                    .node
                    .offset(((*key).value_.p as lu_mem as ::core::ffi::c_uint).wrapping_rem(
                        (((1 as ::core::ffi::c_int) << (*t).lsizenode as ::core::ffi::c_int)
                            - 1 as ::core::ffi::c_int
                            | 1 as ::core::ffi::c_int) as ::core::ffi::c_uint,
                    ) as isize) as *mut Node;
            }
            22 => {
                debug_assert!(
                    (*key).tt_
                        == 6 as ::core::ffi::c_int | (1 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int
                );
                return (*t).node.offset(
                    (::core::mem::transmute::<lua_CFunction, lu_mem>((*key).value_.f) as ::core::ffi::c_uint)
                        .wrapping_rem(
                            (((1 as ::core::ffi::c_int) << (*t).lsizenode as ::core::ffi::c_int)
                                - 1 as ::core::ffi::c_int
                                | 1 as ::core::ffi::c_int) as ::core::ffi::c_uint,
                        ) as isize,
                ) as *mut Node;
            }
            _ => {
                debug_assert!((*key).tt_ & (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int != 0);
                return (*t)
                    .node
                    .offset(((*key).value_.gc as lu_mem as ::core::ffi::c_uint).wrapping_rem(
                        (((1 as ::core::ffi::c_int) << (*t).lsizenode as ::core::ffi::c_int)
                            - 1 as ::core::ffi::c_int
                            | 1 as ::core::ffi::c_int) as ::core::ffi::c_uint,
                    ) as isize) as *mut Node;
            }
        };
    }
}
unsafe extern "C" fn arrayindex(mut key: *const TValue) -> ::core::ffi::c_int {
    unsafe {
        if (*key).tt_ == 3 as ::core::ffi::c_int {
            debug_assert!((*key).tt_ == 3 as ::core::ffi::c_int);
            let mut n: lua_Number = (*key).value_.n;
            let mut k: ::core::ffi::c_int = 0;
            k = n as ::core::ffi::c_int;
            if k as lua_Number == n {
                return k;
            }
        }
        return -(1 as ::core::ffi::c_int);
    }
}
unsafe extern "C" fn findindex(
    mut L: *mut lua_State,
    mut t: *mut Table,
    mut key: StkId,
) -> ::core::ffi::c_int {
    unsafe {
        let mut i: ::core::ffi::c_int = 0;
        if (*key).tt_ == 0 as ::core::ffi::c_int {
            return -(1 as ::core::ffi::c_int);
        }
        i = arrayindex(key as *const TValue);
        if (0 as ::core::ffi::c_int) < i && i <= (*t).sizearray {
            return i - 1 as ::core::ffi::c_int;
        } else {
            let mut n: *mut Node = mainposition(t, key as *const TValue);
            loop {
                if (*n).i_key.tvk.tt_ == (*key).tt_
                    && luaV_equalobj_(
                        ::core::ptr::null_mut::<lua_State>(),
                        &raw mut (*n).i_key.tvk,
                        key as *const TValue,
                    ) != 0
                    || (*n).i_key.tvk.tt_ == 9 as ::core::ffi::c_int + 2 as ::core::ffi::c_int
                        && (*key).tt_ & (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int != 0
                        && {
                            debug_assert!(
                                (*n).i_key.tvk.tt_ == 9 as ::core::ffi::c_int + 2 as ::core::ffi::c_int
                            );
                            debug_assert!(
                                (*key).tt_ & (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int != 0
                            );
                            (*n).i_key.tvk.value_.gc as *mut ::core::ffi::c_void
                                == (*key).value_.gc as *mut ::core::ffi::c_void
                        }
                {
                    i = n.offset_from((*t).node.offset(0 as ::core::ffi::c_int as isize) as *mut Node)
                        as ::core::ffi::c_long as ::core::ffi::c_int;
                    return i + (*t).sizearray;
                } else {
                    n = (*n).i_key.nk.next as *mut Node;
                }
                if n.is_null() {
                    crate::ldebug::luaG_runerror(
                        L,
                        b"invalid key to 'next'\0".as_ptr() as *const ::core::ffi::c_char,
                        &[],
                    );
                }
            }
        };
    }
}
#[no_mangle]
pub unsafe extern "C" fn luaH_next(
    mut L: *mut lua_State,
    mut t: *mut Table,
    mut key: StkId,
) -> ::core::ffi::c_int {
    unsafe {
        let mut found: ::core::ffi::c_int = findindex(L, t, key);
        let mut i: ::core::ffi::c_int = 0;
        let mut n: *mut Node = ::core::ptr::null_mut::<Node>();
        i = found + 1 as ::core::ffi::c_int;
        while i < (*t).sizearray {
            if !((*(*t).array.offset(i as isize)).tt_ == 0 as ::core::ffi::c_int) {
                let mut io: *mut TValue = key as *mut TValue;
                (*io).value_.n = (i + 1 as ::core::ffi::c_int) as lua_Number;
                (*io).tt_ = 3 as ::core::ffi::c_int;
                let mut io2: *const TValue = (*t).array.offset(i as isize) as *mut TValue;
                let mut io1: *mut TValue = key.offset(1 as ::core::ffi::c_int as isize);
                (*io1).value_ = (*io2).value_;
                (*io1).tt_ = (*io2).tt_;
                if !((*io1).tt_ & (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int == 0 || {
                    debug_assert!((*io1).tt_ & (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int != 0);
                    (*io1).tt_ & 0x3f as ::core::ffi::c_int
                        == (*(*io1).value_.gc).gch.tt as ::core::ffi::c_int
                        && {
                            debug_assert!(
                                (*io1).tt_ & (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int != 0
                            );
                            ((*(*io1).value_.gc).gch.marked as ::core::ffi::c_int
                                ^ ((1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int
                                    | (1 as ::core::ffi::c_int) << 1 as ::core::ffi::c_int))
                                & ((*(*L).l_G).currentwhite as ::core::ffi::c_int
                                    ^ ((1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int
                                        | (1 as ::core::ffi::c_int) << 1 as ::core::ffi::c_int))
                                != 0
                        }
                }) {
                    debug_assert!(0 as ::core::ffi::c_int != 0);
                }
                return 1 as ::core::ffi::c_int;
            }
            i += 1;
        }
        if found >= (*t).sizearray {
            n = (*(*t).node.offset((found - (*t).sizearray) as isize)).next as *mut Node;
        } else {
            n = (*t).firstadded;
        }
        while !n.is_null() {
            if !((*n).i_val.tt_ == 0 as ::core::ffi::c_int) {
                let mut io2_0: *const TValue = &raw mut (*n).i_key.tvk;
                let mut io1_0: *mut TValue = key as *mut TValue;
                (*io1_0).value_ = (*io2_0).value_;
                (*io1_0).tt_ = (*io2_0).tt_;
                if !((*io1_0).tt_ & (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int == 0 || {
                    debug_assert!((*io1_0).tt_ & (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int != 0);
                    (*io1_0).tt_ & 0x3f as ::core::ffi::c_int
                        == (*(*io1_0).value_.gc).gch.tt as ::core::ffi::c_int
                        && {
                            debug_assert!(
                                (*io1_0).tt_ & (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int != 0
                            );
                            ((*(*io1_0).value_.gc).gch.marked as ::core::ffi::c_int
                                ^ ((1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int
                                    | (1 as ::core::ffi::c_int) << 1 as ::core::ffi::c_int))
                                & ((*(*L).l_G).currentwhite as ::core::ffi::c_int
                                    ^ ((1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int
                                        | (1 as ::core::ffi::c_int) << 1 as ::core::ffi::c_int))
                                != 0
                        }
                }) {
                    debug_assert!(0 as ::core::ffi::c_int != 0);
                }
                let mut io2_1: *const TValue = &raw mut (*n).i_val;
                let mut io1_1: *mut TValue = key.offset(1 as ::core::ffi::c_int as isize);
                (*io1_1).value_ = (*io2_1).value_;
                (*io1_1).tt_ = (*io2_1).tt_;
                if !((*io1_1).tt_ & (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int == 0 || {
                    debug_assert!((*io1_1).tt_ & (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int != 0);
                    (*io1_1).tt_ & 0x3f as ::core::ffi::c_int
                        == (*(*io1_1).value_.gc).gch.tt as ::core::ffi::c_int
                        && {
                            debug_assert!(
                                (*io1_1).tt_ & (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int != 0
                            );
                            ((*(*io1_1).value_.gc).gch.marked as ::core::ffi::c_int
                                ^ ((1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int
                                    | (1 as ::core::ffi::c_int) << 1 as ::core::ffi::c_int))
                                & ((*(*L).l_G).currentwhite as ::core::ffi::c_int
                                    ^ ((1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int
                                        | (1 as ::core::ffi::c_int) << 1 as ::core::ffi::c_int))
                                != 0
                        }
                }) {
                    debug_assert!(0 as ::core::ffi::c_int != 0);
                }
                return 1 as ::core::ffi::c_int;
            }
            n = (*n).next as *mut Node;
        }
        return 0 as ::core::ffi::c_int;
    }
}
#[no_mangle]
pub unsafe extern "C" fn luaH_size(mut t: *mut Table, mut fuzzy: ::core::ffi::c_int) -> ::core::ffi::c_int {
    unsafe {
        let mut result: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
        let mut found: ::core::ffi::c_int = -(1 as ::core::ffi::c_int);
        if fuzzy == 0 {
            let mut i: ::core::ffi::c_int = found + 1 as ::core::ffi::c_int;
            while i < (*t).sizearray {
                if !((*(*t).array.offset(i as isize)).tt_ == 0 as ::core::ffi::c_int) {
                    result += 1;
                }
                i += 1;
            }
        } else {
            result += (*t).sizearray;
        }
        let mut n: *mut Node = ::core::ptr::null_mut::<Node>();
        if found >= (*t).sizearray {
            n = (*(*t).node.offset((found - (*t).sizearray) as isize)).next as *mut Node;
        } else {
            n = (*t).firstadded;
        }
        while !n.is_null() {
            if !((*n).i_val.tt_ == 0 as ::core::ffi::c_int) {
                result += 1;
            }
            n = (*n).next as *mut Node;
        }
        return result;
    }
}
unsafe extern "C" fn setarrayvector(mut L: *mut lua_State, mut t: *mut Table, mut size: ::core::ffi::c_int) {
    unsafe {
        let mut i: ::core::ffi::c_int = 0;
        (*t).array = (if (size + 1 as ::core::ffi::c_int) as usize
            > (!(0 as ::core::ffi::c_int as size_t) as usize)
                .wrapping_sub(2 as usize)
                .wrapping_div(::core::mem::size_of::<TValue>() as usize)
        {
            luaM_toobig(L)
        } else {
            luaM_realloc_(
                L,
                (*t).array as *mut ::core::ffi::c_void,
                ((*t).sizearray as size_t).wrapping_mul(::core::mem::size_of::<TValue>() as size_t),
                (size as size_t).wrapping_mul(::core::mem::size_of::<TValue>() as size_t),
            )
        }) as *mut TValue;
        i = (*t).sizearray;
        while i < size {
            (*(*t).array.offset(i as isize)).tt_ = 0 as ::core::ffi::c_int;
            i += 1;
        }
        (*t).sizearray = size;
    }
}
unsafe extern "C" fn setnodevector(mut L: *mut lua_State, mut t: *mut Table, mut size: ::core::ffi::c_int) {
    unsafe {
        let mut lsize: ::core::ffi::c_int = 0;
        if size == 0 as ::core::ffi::c_int {
            (*t).node = &raw const dummynode_ as *mut Node;
            lsize = 0 as ::core::ffi::c_int;
        } else {
            let mut i: ::core::ffi::c_int = 0;
            lsize = luaO_ceillog2(size as ::core::ffi::c_uint);
            if lsize > 30 as ::core::ffi::c_int {
                crate::ldebug::luaG_runerror(
                    L,
                    b"table overflow\0".as_ptr() as *const ::core::ffi::c_char,
                    &[],
                );
            }
            size = (1 as ::core::ffi::c_int) << lsize;
            (*t).node = (if (size + 1 as ::core::ffi::c_int) as usize
                > (!(0 as ::core::ffi::c_int as size_t) as usize)
                    .wrapping_sub(2 as usize)
                    .wrapping_div(::core::mem::size_of::<Node>() as usize)
            {
                luaM_toobig(L)
            } else {
                luaM_realloc_(
                    L,
                    ::core::ptr::null_mut::<::core::ffi::c_void>(),
                    (0 as size_t).wrapping_mul(::core::mem::size_of::<Node>() as size_t),
                    (size as size_t).wrapping_mul(::core::mem::size_of::<Node>() as size_t),
                )
            }) as *mut Node;
            i = 0 as ::core::ffi::c_int;
            while i < size {
                let mut n: *mut Node = (*t).node.offset(i as isize) as *mut Node;
                (*n).i_key.nk.next = ::core::ptr::null_mut::<Node>();
                (*n).i_key.tvk.tt_ = 0 as ::core::ffi::c_int;
                (*n).i_val.tt_ = 0 as ::core::ffi::c_int;
                (*n).next = ::core::ptr::null_mut::<Node>();
                (*n).prev = ::core::ptr::null_mut::<Node>();
                i += 1;
            }
        }
        (*t).lsizenode = lsize as lu_byte;
        (*t).lastfree = (*t).node.offset(size as isize) as *mut Node;
    }
}
#[no_mangle]
pub unsafe extern "C" fn luaH_resize(
    mut L: *mut lua_State,
    mut t: *mut Table,
    mut nasize: ::core::ffi::c_int,
    mut nhsize: ::core::ffi::c_int,
) {
    unsafe {
        let mut i: ::core::ffi::c_int = 0;
        let mut oldasize: ::core::ffi::c_int = (*t).sizearray;
        let mut oldhsize: ::core::ffi::c_int = (*t).lsizenode as ::core::ffi::c_int;
        if nasize > (1 as ::core::ffi::c_int) << 10 as ::core::ffi::c_int {
            nasize = (1 as ::core::ffi::c_int) << 10 as ::core::ffi::c_int;
        }
        let mut n: *mut Node = (*t).firstadded;
        let mut nold: *mut Node = (*t).node;
        if nasize > oldasize {
            setarrayvector(L, t, nasize);
        }
        setnodevector(L, t, nhsize);
        if nasize < oldasize {
            (*t).sizearray = nasize;
            i = nasize;
            while i < oldasize {
                if !((*(*t).array.offset(i as isize)).tt_ == 0 as ::core::ffi::c_int) {
                    luaH_setint(
                        L,
                        t,
                        i + 1 as ::core::ffi::c_int,
                        (*t).array.offset(i as isize) as *mut TValue,
                    );
                }
                i += 1;
            }
            (*t).array = (if (nasize + 1 as ::core::ffi::c_int) as usize
                > (!(0 as ::core::ffi::c_int as size_t) as usize)
                    .wrapping_sub(2 as usize)
                    .wrapping_div(::core::mem::size_of::<TValue>() as usize)
            {
                luaM_toobig(L)
            } else {
                luaM_realloc_(
                    L,
                    (*t).array as *mut ::core::ffi::c_void,
                    (oldasize as size_t).wrapping_mul(::core::mem::size_of::<TValue>() as size_t),
                    (nasize as size_t).wrapping_mul(::core::mem::size_of::<TValue>() as size_t),
                )
            }) as *mut TValue;
        }
        (*t).firstadded = ::core::ptr::null_mut::<Node>();
        (*t).lastadded = ::core::ptr::null_mut::<Node>();
        while !n.is_null() {
            if !((*n).i_val.tt_ == 0 as ::core::ffi::c_int) {
                let mut io2: *const TValue = &raw mut (*n).i_val;
                let mut io1: *mut TValue = luaH_set(L, t, &raw mut (*n).i_key.tvk);
                (*io1).value_ = (*io2).value_;
                (*io1).tt_ = (*io2).tt_;
                if !((*io1).tt_ & (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int == 0 || {
                    debug_assert!((*io1).tt_ & (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int != 0);
                    (*io1).tt_ & 0x3f as ::core::ffi::c_int
                        == (*(*io1).value_.gc).gch.tt as ::core::ffi::c_int
                        && {
                            debug_assert!(
                                (*io1).tt_ & (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int != 0
                            );
                            ((*(*io1).value_.gc).gch.marked as ::core::ffi::c_int
                                ^ ((1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int
                                    | (1 as ::core::ffi::c_int) << 1 as ::core::ffi::c_int))
                                & ((*(*L).l_G).currentwhite as ::core::ffi::c_int
                                    ^ ((1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int
                                        | (1 as ::core::ffi::c_int) << 1 as ::core::ffi::c_int))
                                != 0
                        }
                }) {
                    debug_assert!(0 as ::core::ffi::c_int != 0);
                }
            }
            n = (*n).next as *mut Node;
        }
        if !(nold == &raw const dummynode_ as *mut Node) {
            if (0 as ::core::ffi::c_int + 1 as ::core::ffi::c_int) as usize
                > (!(0 as ::core::ffi::c_int as size_t) as usize)
                    .wrapping_sub(2 as usize)
                    .wrapping_div(::core::mem::size_of::<Node>() as usize)
            {
                luaM_toobig(L);
            } else {
                luaM_realloc_(
                    L,
                    nold as *mut ::core::ffi::c_void,
                    (((1 as ::core::ffi::c_int) << oldhsize) as size_t)
                        .wrapping_mul(::core::mem::size_of::<Node>() as size_t),
                    (0 as size_t).wrapping_mul(::core::mem::size_of::<Node>() as size_t),
                );
            };
        }
    }
}
#[no_mangle]
pub unsafe extern "C" fn luaH_resizearray(
    mut L: *mut lua_State,
    mut t: *mut Table,
    mut nasize: ::core::ffi::c_int,
) {
    unsafe {
        let mut nsize: ::core::ffi::c_int = if (*t).node == &raw const dummynode_ as *mut Node {
            0 as ::core::ffi::c_int
        } else {
            (1 as ::core::ffi::c_int) << (*t).lsizenode as ::core::ffi::c_int
        };
        luaH_resize(L, t, nasize, nsize);
    }
}
unsafe extern "C" fn rehash(mut L: *mut lua_State, mut t: *mut Table, mut numkey: ::core::ffi::c_int) {
    unsafe {
        let mut nasize: ::core::ffi::c_int = 0;
        let mut nhsize: ::core::ffi::c_int = 0;
        let mut n: *mut Node = ::core::ptr::null_mut::<Node>();
        nasize = if numkey == 0 as ::core::ffi::c_int {
            (*t).sizearray
        } else {
            (1 as ::core::ffi::c_int)
                << luaO_ceillog2(
                    (if numkey > (*t).sizearray {
                        numkey
                    } else {
                        (*t).sizearray
                    }) as ::core::ffi::c_uint,
                )
        };
        nhsize = 0 as ::core::ffi::c_int;
        n = (*t).firstadded;
        while !n.is_null() {
            if !((*n).i_val.tt_ == 0 as ::core::ffi::c_int) {
                nhsize += 1;
            }
            n = (*n).next as *mut Node;
        }
        luaH_resize(L, t, nasize, nhsize + 1 as ::core::ffi::c_int);
    }
}
#[no_mangle]
pub unsafe extern "C" fn disconnectnode(mut t: *mut Table, mut n: *mut Node) {
    unsafe {
        if !(*n).prev.is_null() {
            (*(*n).prev).next = (*n).next;
        } else if (*t).firstadded == n {
            (*t).firstadded = (*n).next as *mut Node;
        }
        if !(*n).next.is_null() {
            (*(*n).next).prev = (*n).prev;
        } else if (*t).lastadded == n {
            (*t).lastadded = (*n).prev as *mut Node;
        }
        (*n).next = ::core::ptr::null_mut::<Node>();
        (*n).prev = ::core::ptr::null_mut::<Node>();
    }
}
#[no_mangle]
pub unsafe extern "C" fn appendnode(mut t: *mut Table, mut n: *mut Node) {
    unsafe {
        (*n).prev = (*t).lastadded as *mut Node;
        (*n).next = ::core::ptr::null_mut::<Node>();
        debug_assert!((*t).lastadded != n);
        if !(*t).lastadded.is_null() {
            (*(*t).lastadded).next = n as *mut Node;
        }
        if (*t).firstadded.is_null() {
            (*t).firstadded = n;
        }
        (*t).lastadded = n;
    }
}
#[no_mangle]
pub unsafe extern "C" fn checknilnode(mut t: *mut Table, mut n: *mut Node) {
    unsafe {
        if !((*n).i_val.tt_ == 0 as ::core::ffi::c_int) {
            return;
        }
        disconnectnode(t, n);
        appendnode(t, n);
    }
}
#[no_mangle]
pub unsafe extern "C" fn luaH_new(mut L: *mut lua_State) -> *mut Table {
    unsafe {
        let mut t: *mut Table = &raw mut (*(luaC_newobj
            as unsafe extern "C" fn(
                *mut lua_State,
                ::core::ffi::c_int,
                size_t,
                *mut *mut GCObject,
                ::core::ffi::c_int,
            ) -> *mut GCObject)(
            L,
            5 as ::core::ffi::c_int,
            ::core::mem::size_of::<Table>() as size_t,
            ::core::ptr::null_mut::<*mut GCObject>(),
            0 as ::core::ffi::c_int,
        ))
        .h;
        (*t).metatable = ::core::ptr::null_mut::<Table>();
        (*t).flags = !(0 as ::core::ffi::c_int) as lu_byte;
        (*t).customflags = 0 as lu_byte;
        (*t).array = ::core::ptr::null_mut::<TValue>();
        (*t).sizearray = 0 as ::core::ffi::c_int;
        (*t).firstadded = ::core::ptr::null_mut::<Node>();
        (*t).lastadded = ::core::ptr::null_mut::<Node>();
        setnodevector(L, t, 0 as ::core::ffi::c_int);
        return t;
    }
}
#[no_mangle]
pub unsafe extern "C" fn luaH_free(mut L: *mut lua_State, mut t: *mut Table) {
    unsafe {
        if !((*t).node == &raw const dummynode_ as *mut Node) {
            if (0 as ::core::ffi::c_int + 1 as ::core::ffi::c_int) as usize
                > (!(0 as ::core::ffi::c_int as size_t) as usize)
                    .wrapping_sub(2 as usize)
                    .wrapping_div(::core::mem::size_of::<Node>() as usize)
            {
                luaM_toobig(L);
            } else {
                luaM_realloc_(
                    L,
                    (*t).node as *mut ::core::ffi::c_void,
                    (((1 as ::core::ffi::c_int) << (*t).lsizenode as ::core::ffi::c_int) as size_t)
                        .wrapping_mul(::core::mem::size_of::<Node>() as size_t),
                    (0 as size_t).wrapping_mul(::core::mem::size_of::<Node>() as size_t),
                );
            };
        }
        if (0 as ::core::ffi::c_int + 1 as ::core::ffi::c_int) as usize
            > (!(0 as ::core::ffi::c_int as size_t) as usize)
                .wrapping_sub(2 as usize)
                .wrapping_div(::core::mem::size_of::<TValue>() as usize)
        {
            luaM_toobig(L);
        } else {
            luaM_realloc_(
                L,
                (*t).array as *mut ::core::ffi::c_void,
                ((*t).sizearray as size_t).wrapping_mul(::core::mem::size_of::<TValue>() as size_t),
                (0 as size_t).wrapping_mul(::core::mem::size_of::<TValue>() as size_t),
            );
        };
        luaM_realloc_(
            L,
            t as *mut ::core::ffi::c_void,
            ::core::mem::size_of::<Table>() as size_t,
            0 as size_t,
        );
    }
}
unsafe extern "C" fn getfreepos(mut t: *mut Table) -> *mut Node {
    unsafe {
        while (*t).lastfree > (*t).node {
            (*t).lastfree = (*t).lastfree.offset(-1);
            if (*(*t).lastfree).i_key.tvk.tt_ == 0 as ::core::ffi::c_int {
                return (*t).lastfree;
            }
        }
        return ::core::ptr::null_mut::<Node>();
    }
}
#[no_mangle]
pub unsafe extern "C" fn luaH_newkey(
    mut L: *mut lua_State,
    mut t: *mut Table,
    mut key: *const TValue,
) -> *mut TValue {
    unsafe {
        let mut mp: *mut Node = ::core::ptr::null_mut::<Node>();
        if (*key).tt_ == 0 as ::core::ffi::c_int {
            crate::ldebug::luaG_runerror(
                L,
                b"table index is nil\0".as_ptr() as *const ::core::ffi::c_char,
                &[],
            );
        } else if (*key).tt_ == 3 as ::core::ffi::c_int && {
            debug_assert!((*key).tt_ == 3 as ::core::ffi::c_int);
            debug_assert!((*key).tt_ == 3 as ::core::ffi::c_int);
            !((*key).value_.n == (*key).value_.n)
        } {
            crate::ldebug::luaG_runerror(
                L,
                b"table index is NaN\0".as_ptr() as *const ::core::ffi::c_char,
                &[],
            );
        }
        mp = mainposition(t, key);
        if !((*mp).i_val.tt_ == 0 as ::core::ffi::c_int) || mp == &raw const dummynode_ as *mut Node {
            let mut othern: *mut Node = ::core::ptr::null_mut::<Node>();
            let mut n: *mut Node = getfreepos(t);
            if n.is_null() {
                rehash(L, t, 0 as ::core::ffi::c_int);
                return luaH_set(L, t, key);
            }
            debug_assert!((*n).next.is_null() && (*n).prev.is_null());
            debug_assert!(!(n == &raw const dummynode_ as *mut Node));
            othern = mainposition(t, &raw mut (*mp).i_key.tvk);
            if othern != mp {
                while (*othern).i_key.nk.next != mp {
                    othern = (*othern).i_key.nk.next as *mut Node;
                }
                (*othern).i_key.nk.next = n as *mut Node;
                *n = *mp;
                if !(*mp).prev.is_null() {
                    (*(*mp).prev).next = n as *mut Node;
                } else if mp == (*t).firstadded {
                    (*t).firstadded = n;
                }
                if !(*mp).next.is_null() {
                    (*(*mp).next).prev = n as *mut Node;
                } else if mp == (*t).lastadded {
                    (*t).lastadded = n;
                }
                (*mp).next = ::core::ptr::null_mut::<Node>();
                (*mp).prev = (*mp).next;
                (*mp).i_key.nk.next = ::core::ptr::null_mut::<Node>();
                (*mp).i_val.tt_ = 0 as ::core::ffi::c_int;
            } else {
                (*n).i_key.nk.next = (*mp).i_key.nk.next;
                (*mp).i_key.nk.next = n as *mut Node;
                mp = n;
            }
        }
        if !(*mp).prev.is_null() || !(*mp).next.is_null() {
            disconnectnode(t, mp);
        } else if (*t).firstadded == mp {
            debug_assert!((*t).lastadded == mp);
            (*t).lastadded = ::core::ptr::null_mut::<Node>();
            (*t).firstadded = (*t).lastadded;
        }
        appendnode(t, mp);
        let mut io2: *const TValue = key;
        let mut io1: *mut TValue = &raw mut (*mp).i_key.tvk;
        (*io1).value_ = (*io2).value_;
        (*io1).tt_ = (*io2).tt_;
        if !((*io1).tt_ & (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int == 0 || {
            debug_assert!((*io1).tt_ & (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int != 0);
            (*io1).tt_ & 0x3f as ::core::ffi::c_int == (*(*io1).value_.gc).gch.tt as ::core::ffi::c_int && {
                debug_assert!((*io1).tt_ & (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int != 0);
                ((*(*io1).value_.gc).gch.marked as ::core::ffi::c_int
                    ^ ((1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int
                        | (1 as ::core::ffi::c_int) << 1 as ::core::ffi::c_int))
                    & ((*(*L).l_G).currentwhite as ::core::ffi::c_int
                        ^ ((1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int
                            | (1 as ::core::ffi::c_int) << 1 as ::core::ffi::c_int))
                    != 0
            }
        }) {
            debug_assert!(0 as ::core::ffi::c_int != 0);
        }
        if (*key).tt_ & (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int != 0
            && {
                debug_assert!((*key).tt_ & (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int != 0);
                (*(*key).value_.gc).gch.marked as ::core::ffi::c_int
                    & ((1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int
                        | (1 as ::core::ffi::c_int) << 1 as ::core::ffi::c_int)
                    != 0
            }
            && (*(t as *mut GCObject)).gch.marked as ::core::ffi::c_int
                & (1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int
                != 0
        {
            luaC_barrierback_(L, t as *mut GCObject);
        }
        debug_assert!((*mp).i_val.tt_ == 0 as ::core::ffi::c_int);
        return &raw mut (*mp).i_val;
    }
}
#[no_mangle]
pub unsafe extern "C" fn luaH_getinthash(mut t: *mut Table, mut key: ::core::ffi::c_int) -> *const TValue {
    unsafe {
        let mut nk: lua_Number = key as lua_Number;
        let mut n: *mut Node = hashnum(t, nk);
        loop {
            if (*n).i_key.tvk.tt_ == 3 as ::core::ffi::c_int && {
                debug_assert!((*n).i_key.tvk.tt_ == 3 as ::core::ffi::c_int);
                (*n).i_key.tvk.value_.n == nk
            } {
                checknilnode(t, n);
                return &raw mut (*n).i_val;
            } else {
                n = (*n).i_key.nk.next as *mut Node;
            }
            if n.is_null() {
                break;
            }
        }
        return &raw const luaO_nilobject_;
    }
}
#[no_mangle]
pub unsafe extern "C" fn luaH_getint(
    mut L: *mut lua_State,
    mut t: *mut Table,
    mut key: ::core::ffi::c_int,
) -> *const TValue {
    unsafe {
        if key >= 1 as ::core::ffi::c_int && key <= (1 as ::core::ffi::c_int) << 10 as ::core::ffi::c_int {
            if key > (*t).sizearray {
                if !L.is_null() {
                    rehash(L, t, key);
                } else {
                    return luaH_getinthash(t, key);
                }
            }
            debug_assert!(key >= 1 as ::core::ffi::c_int && key <= (*t).sizearray);
            return (*t).array.offset((key - 1 as ::core::ffi::c_int) as isize) as *mut TValue;
        } else {
            debug_assert!(
                key < 1 as ::core::ffi::c_int || key > (1 as ::core::ffi::c_int) << 10 as ::core::ffi::c_int
            );
            return luaH_getinthash(t, key);
        };
    }
}
#[no_mangle]
pub unsafe extern "C" fn luaH_getstr(mut t: *mut Table, mut key: *mut TString) -> *const TValue {
    unsafe {
        debug_assert!(
            (1 as ::core::ffi::c_int) << (*t).lsizenode as ::core::ffi::c_int
                & ((1 as ::core::ffi::c_int) << (*t).lsizenode as ::core::ffi::c_int)
                    - 1 as ::core::ffi::c_int
                == 0 as ::core::ffi::c_int
        );
        let mut n: *mut Node = (*t).node.offset(
            ((*key).tsv.hash
                & (((1 as ::core::ffi::c_int) << (*t).lsizenode as ::core::ffi::c_int)
                    - 1 as ::core::ffi::c_int) as ::core::ffi::c_uint) as ::core::ffi::c_int
                as isize,
        ) as *mut Node;
        debug_assert!(
            (*key).tsv.tt as ::core::ffi::c_int
                == 4 as ::core::ffi::c_int | (0 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int
        );
        loop {
            if (*n).i_key.tvk.tt_
                == 4 as ::core::ffi::c_int
                    | (0 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int
                    | (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int
                && {
                    debug_assert!((*n).i_key.tvk.tt_ & 0xf as ::core::ffi::c_int == 4 as ::core::ffi::c_int);
                    debug_assert!(
                        (*&raw mut (*(*n).i_key.tvk.value_.gc).ts).tsv.tt as ::core::ffi::c_int
                            == 4 as ::core::ffi::c_int | (0 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int
                    );
                    debug_assert!((*n).i_key.tvk.tt_ & 0xf as ::core::ffi::c_int == 4 as ::core::ffi::c_int);
                    &raw mut (*(*n).i_key.tvk.value_.gc).ts == key
                }
            {
                checknilnode(t, n);
                return &raw mut (*n).i_val;
            } else {
                n = (*n).i_key.nk.next as *mut Node;
            }
            if n.is_null() {
                break;
            }
        }
        return &raw const luaO_nilobject_;
    }
}
#[no_mangle]
pub unsafe extern "C" fn luaH_get(
    mut L: *mut lua_State,
    mut t: *mut Table,
    mut key: *const TValue,
) -> *const TValue {
    unsafe {
        match (*key).tt_ & 0x3f as ::core::ffi::c_int {
            0 => return &raw const luaO_nilobject_,
            4 => {
                debug_assert!((*key).tt_ & 0xf as ::core::ffi::c_int == 4 as ::core::ffi::c_int);
                return luaH_getstr(t, &raw mut (*(*key).value_.gc).ts);
            }
            3 => {
                let mut k: ::core::ffi::c_int = 0;
                debug_assert!((*key).tt_ == 3 as ::core::ffi::c_int);
                let mut n: lua_Number = (*key).value_.n;
                if n > nextafter(2147483647 as ::core::ffi::c_int as ::core::ffi::c_double, 0.0f64) {
                    k = 2147483647 as ::core::ffi::c_int;
                } else if n < nextafter(
                    (-(2147483647 as ::core::ffi::c_int) - 1 as ::core::ffi::c_int) as ::core::ffi::c_double,
                    -0.0f64,
                ) {
                    k = -(2147483647 as ::core::ffi::c_int) - 1 as ::core::ffi::c_int;
                } else {
                    k = n as ::core::ffi::c_int;
                }
                debug_assert!((*key).tt_ == 3 as ::core::ffi::c_int);
                if k as lua_Number == (*key).value_.n {
                    return luaH_getint(L, t, k);
                }
            }
            _ => {}
        }
        let mut n_0: *mut Node = mainposition(t, key);
        loop {
            if (*n_0).i_key.tvk.tt_ == (*key).tt_
                && luaV_equalobj_(
                    ::core::ptr::null_mut::<lua_State>(),
                    &raw mut (*n_0).i_key.tvk,
                    key,
                ) != 0
            {
                checknilnode(t, n_0);
                return &raw mut (*n_0).i_val;
            } else {
                n_0 = (*n_0).i_key.nk.next as *mut Node;
            }
            if n_0.is_null() {
                break;
            }
        }
        return &raw const luaO_nilobject_;
    }
}
#[no_mangle]
pub unsafe extern "C" fn luaH_set(
    mut L: *mut lua_State,
    mut t: *mut Table,
    mut key: *const TValue,
) -> *mut TValue {
    unsafe {
        let mut p: *const TValue = luaH_get(L, t, key);
        if p != &raw const luaO_nilobject_ {
            return p as *mut TValue;
        } else {
            return luaH_newkey(L, t, key);
        };
    }
}
#[no_mangle]
pub unsafe extern "C" fn luaH_setint(
    mut L: *mut lua_State,
    mut t: *mut Table,
    mut key: ::core::ffi::c_int,
    mut value: *mut TValue,
) {
    unsafe {
        let mut p: *const TValue = luaH_getint(L, t, key);
        let mut cell: *mut TValue = ::core::ptr::null_mut::<TValue>();
        if p != &raw const luaO_nilobject_ {
            cell = p as *mut TValue;
        } else {
            let mut k: TValue = lua_TValue {
                value_: Value {
                    gc: ::core::ptr::null::<GCObject>() as *mut GCObject,
                },
                tt_: 0,
            };
            let mut io: *mut TValue = &raw mut k;
            (*io).value_.n = key as lua_Number;
            (*io).tt_ = 3 as ::core::ffi::c_int;
            cell = luaH_newkey(L, t, &raw mut k);
        }
        let mut io2: *const TValue = value;
        let mut io1: *mut TValue = cell;
        (*io1).value_ = (*io2).value_;
        (*io1).tt_ = (*io2).tt_;
        if !((*io1).tt_ & (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int == 0 || {
            debug_assert!((*io1).tt_ & (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int != 0);
            (*io1).tt_ & 0x3f as ::core::ffi::c_int == (*(*io1).value_.gc).gch.tt as ::core::ffi::c_int && {
                debug_assert!((*io1).tt_ & (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int != 0);
                ((*(*io1).value_.gc).gch.marked as ::core::ffi::c_int
                    ^ ((1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int
                        | (1 as ::core::ffi::c_int) << 1 as ::core::ffi::c_int))
                    & ((*(*L).l_G).currentwhite as ::core::ffi::c_int
                        ^ ((1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int
                            | (1 as ::core::ffi::c_int) << 1 as ::core::ffi::c_int))
                    != 0
            }
        }) {
            debug_assert!(0 as ::core::ffi::c_int != 0);
        }
    }
}
#[no_mangle]
pub unsafe extern "C" fn luaH_setlist(
    mut L: *mut lua_State,
    mut t: *mut Table,
    mut firstkey: ::core::ffi::c_uint,
    mut firstval: StkId,
    mut count: ::core::ffi::c_uint,
) {
    unsafe {
        if firstkey < 1 as ::core::ffi::c_uint {
            crate::ldebug::luaG_runerror(
                L,
                b"invalid firstkey to 'setlist'\0".as_ptr() as *const ::core::ffi::c_char,
                &[],
            );
        }
        if count == 0 as ::core::ffi::c_uint {
            return;
        }
        if count < 1 as ::core::ffi::c_uint {
            crate::ldebug::luaG_runerror(
                L,
                b"invalid count to 'setlist'\0".as_ptr() as *const ::core::ffi::c_char,
                &[],
            );
        }
        let mut i: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
        let mut last: ::core::ffi::c_int = firstkey
            .wrapping_add(count)
            .wrapping_sub(1 as ::core::ffi::c_uint)
            as ::core::ffi::c_int;
        let mut newasize: ::core::ffi::c_int = (*t).sizearray;
        if firstkey <= ((1 as ::core::ffi::c_int) << 10 as ::core::ffi::c_int) as ::core::ffi::c_uint
            && last > (*t).sizearray
        {
            newasize = if last <= (1 as ::core::ffi::c_int) << 10 as ::core::ffi::c_int {
                last
            } else {
                (1 as ::core::ffi::c_int) << 10 as ::core::ffi::c_int
            };
        }
        let mut hgrow: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
        if firstkey > newasize as ::core::ffi::c_uint {
            hgrow = count as ::core::ffi::c_int;
        } else if firstkey < newasize as ::core::ffi::c_uint && last > newasize {
            hgrow = last - newasize;
        }
        let mut newhsize: ::core::ffi::c_int =
            (1 as ::core::ffi::c_int) << (*t).lsizenode as ::core::ffi::c_int;
        if hgrow > 0 as ::core::ffi::c_int {
            if ((*t).lastfree.offset_from((*t).node) as ::core::ffi::c_long)
                < (hgrow * 2 as ::core::ffi::c_int) as ::core::ffi::c_long
            {
                newhsize += hgrow;
            } else {
                let mut neededspace: ::core::ffi::c_int = hgrow;
                let mut lastfree: *mut Node = (*t).lastfree;
                while lastfree > (*t).node {
                    lastfree = lastfree.offset(-1);
                    if !((*lastfree).i_key.tvk.tt_ == 0 as ::core::ffi::c_int) {
                        continue;
                    }
                    neededspace -= 1;
                    if neededspace == 0 as ::core::ffi::c_int {
                        break;
                    }
                }
                if neededspace > 0 as ::core::ffi::c_int {
                    newhsize += neededspace;
                }
            }
        }
        if newasize > (*t).sizearray
            || newhsize > (1 as ::core::ffi::c_int) << (*t).lsizenode as ::core::ffi::c_int
        {
            luaH_resize(L, t, newasize, newhsize);
        }
        while (i as ::core::ffi::c_uint) < count
            && firstkey.wrapping_add(i as ::core::ffi::c_uint) <= (*t).sizearray as ::core::ffi::c_uint
        {
            let mut io2: *const TValue = firstval.offset(i as isize) as *const TValue;
            let mut io1: *mut TValue = (*t).array.offset(
                firstkey
                    .wrapping_add(i as ::core::ffi::c_uint)
                    .wrapping_sub(1 as ::core::ffi::c_uint) as isize,
            ) as *mut TValue;
            (*io1).value_ = (*io2).value_;
            (*io1).tt_ = (*io2).tt_;
            if !((*io1).tt_ & (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int == 0 || {
                debug_assert!((*io1).tt_ & (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int != 0);
                (*io1).tt_ & 0x3f as ::core::ffi::c_int == (*(*io1).value_.gc).gch.tt as ::core::ffi::c_int
                    && {
                        debug_assert!((*io1).tt_ & (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int != 0);
                        ((*(*io1).value_.gc).gch.marked as ::core::ffi::c_int
                            ^ ((1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 1 as ::core::ffi::c_int))
                            & ((*(*L).l_G).currentwhite as ::core::ffi::c_int
                                ^ ((1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int
                                    | (1 as ::core::ffi::c_int) << 1 as ::core::ffi::c_int))
                            != 0
                    }
            }) {
                debug_assert!(0 as ::core::ffi::c_int != 0);
            }
            if (*firstval.offset(i as isize)).tt_ & (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int != 0
                && {
                    debug_assert!(
                        (*firstval.offset(i as isize)).tt_
                            & (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int
                            != 0
                    );
                    (*(*firstval.offset(i as isize)).value_.gc).gch.marked as ::core::ffi::c_int
                        & ((1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int
                            | (1 as ::core::ffi::c_int) << 1 as ::core::ffi::c_int)
                        != 0
                }
                && (*(t as *mut GCObject)).gch.marked as ::core::ffi::c_int
                    & (1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int
                    != 0
            {
                luaC_barrierback_(L, t as *mut GCObject);
            }
            i += 1;
        }
        while (i as ::core::ffi::c_uint) < count {
            let mut nk: lua_Number = firstkey.wrapping_add(i as ::core::ffi::c_uint) as lua_Number;
            let mut n: *mut Node = hashnum(t, nk);
            let mut p: *mut TValue = ::core::ptr::null_mut::<TValue>();
            loop {
                if (*n).i_key.tvk.tt_ == 3 as ::core::ffi::c_int && {
                    debug_assert!((*n).i_key.tvk.tt_ == 3 as ::core::ffi::c_int);
                    (*n).i_key.tvk.value_.n == nk
                } {
                    checknilnode(t, n);
                    p = &raw mut (*n).i_val;
                    break;
                } else {
                    n = (*n).i_key.nk.next as *mut Node;
                    if n.is_null() {
                        break;
                    }
                }
            }
            if p.is_null() {
                let mut k: TValue = lua_TValue {
                    value_: Value {
                        gc: ::core::ptr::null::<GCObject>() as *mut GCObject,
                    },
                    tt_: 0,
                };
                let mut io: *mut TValue = &raw mut k;
                (*io).value_.n = nk;
                (*io).tt_ = 3 as ::core::ffi::c_int;
                p = luaH_newkey(L, t, &raw mut k);
            }
            let mut io2_0: *const TValue = firstval.offset(i as isize) as *const TValue;
            let mut io1_0: *mut TValue = p;
            (*io1_0).value_ = (*io2_0).value_;
            (*io1_0).tt_ = (*io2_0).tt_;
            if !((*io1_0).tt_ & (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int == 0 || {
                debug_assert!((*io1_0).tt_ & (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int != 0);
                (*io1_0).tt_ & 0x3f as ::core::ffi::c_int
                    == (*(*io1_0).value_.gc).gch.tt as ::core::ffi::c_int
                    && {
                        debug_assert!(
                            (*io1_0).tt_ & (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int != 0
                        );
                        ((*(*io1_0).value_.gc).gch.marked as ::core::ffi::c_int
                            ^ ((1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 1 as ::core::ffi::c_int))
                            & ((*(*L).l_G).currentwhite as ::core::ffi::c_int
                                ^ ((1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int
                                    | (1 as ::core::ffi::c_int) << 1 as ::core::ffi::c_int))
                            != 0
                    }
            }) {
                debug_assert!(0 as ::core::ffi::c_int != 0);
            }
            if (*firstval.offset(i as isize)).tt_ & (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int != 0
                && {
                    debug_assert!(
                        (*firstval.offset(i as isize)).tt_
                            & (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int
                            != 0
                    );
                    (*(*firstval.offset(i as isize)).value_.gc).gch.marked as ::core::ffi::c_int
                        & ((1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int
                            | (1 as ::core::ffi::c_int) << 1 as ::core::ffi::c_int)
                        != 0
                }
                && (*(t as *mut GCObject)).gch.marked as ::core::ffi::c_int
                    & (1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int
                    != 0
            {
                luaC_barrierback_(L, t as *mut GCObject);
            }
            i += 1;
        }
    }
}
unsafe extern "C" fn unbound_search(mut t: *mut Table, mut j: ::core::ffi::c_uint) -> ::core::ffi::c_int {
    unsafe {
        let mut i: ::core::ffi::c_uint = j;
        j = j.wrapping_add(1);
        while !((*luaH_getint(::core::ptr::null_mut::<lua_State>(), t, j as ::core::ffi::c_int)).tt_
            == 0 as ::core::ffi::c_int)
        {
            i = j;
            j = j.wrapping_mul(2 as ::core::ffi::c_uint);
            if j > (2147483647 as ::core::ffi::c_int - 2 as ::core::ffi::c_int) as ::core::ffi::c_uint {
                i = 1 as ::core::ffi::c_uint;
                while !((*luaH_getint(::core::ptr::null_mut::<lua_State>(), t, i as ::core::ffi::c_int)).tt_
                    == 0 as ::core::ffi::c_int)
                {
                    i = i.wrapping_add(1);
                }
                return i.wrapping_sub(1 as ::core::ffi::c_uint) as ::core::ffi::c_int;
            }
        }
        while j.wrapping_sub(i) > 1 as ::core::ffi::c_uint {
            let mut m: ::core::ffi::c_uint = i.wrapping_add(j).wrapping_div(2 as ::core::ffi::c_uint);
            if (*luaH_getint(::core::ptr::null_mut::<lua_State>(), t, m as ::core::ffi::c_int)).tt_
                == 0 as ::core::ffi::c_int
            {
                j = m;
            } else {
                i = m;
            }
        }
        return i as ::core::ffi::c_int;
    }
}
#[no_mangle]
pub unsafe extern "C" fn luaH_getn(mut t: *mut Table) -> ::core::ffi::c_int {
    unsafe {
        let mut j: ::core::ffi::c_uint = (*t).sizearray as ::core::ffi::c_uint;
        if j > 0 as ::core::ffi::c_uint
            && (*(*t)
                .array
                .offset(j.wrapping_sub(1 as ::core::ffi::c_uint) as isize))
            .tt_ == 0 as ::core::ffi::c_int
        {
            let mut i: ::core::ffi::c_uint = 0 as ::core::ffi::c_uint;
            while j.wrapping_sub(i) > 1 as ::core::ffi::c_uint {
                let mut m: ::core::ffi::c_uint = i.wrapping_add(j).wrapping_div(2 as ::core::ffi::c_uint);
                if (*(*t)
                    .array
                    .offset(m.wrapping_sub(1 as ::core::ffi::c_uint) as isize))
                .tt_ == 0 as ::core::ffi::c_int
                {
                    j = m;
                } else {
                    i = m;
                }
            }
            return i as ::core::ffi::c_int;
        } else if (*t).node == &raw const dummynode_ as *mut Node {
            return j as ::core::ffi::c_int;
        } else {
            return unbound_search(t, j);
        };
    }
}
