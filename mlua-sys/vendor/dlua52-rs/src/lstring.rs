use crate::ffi::c::{memcmp, memcpy, strlen};
use crate::ffi::lua_core::{luaC_newobj, luaC_runtilstate, luaM_realloc_, luaM_toobig, lua_linkgcobject};
pub use crate::ldo::{
    global_State, l_mem, lu_byte, lu_int32, lu_mem, lua_Alloc, lua_CFunction, lua_Debug, lua_Hook,
    lua_Number, lua_State, lua_TValue, lua_longjmp, ptrdiff_t, size_t, stringtable, CClosure, CallInfo,
    CallInfoC, CallInfoLua, CallInfoUnion, Closure, GCObject, GCheader, Instruction, LClosure, L_Umaxalign,
    LocVar, Mbuffer, Node, Proto, StkId, TKey, TKeyNodeKey, TString, TStringHeader, TValue, Table, Udata,
    UdataHeader, UpVal, UpValOpen, UpValUnion, Upvaldesc, Value,
};
#[no_mangle]
pub unsafe extern "C" fn luaS_eqlngstr(mut a: *mut TString, mut b: *mut TString) -> ::core::ffi::c_int {
    unsafe {
        let mut len: size_t = (*a).tsv.len;
        debug_assert!(
            (*a).tsv.tt as ::core::ffi::c_int
                == 4 as ::core::ffi::c_int | (1 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int
                && (*b).tsv.tt as ::core::ffi::c_int
                    == 4 as ::core::ffi::c_int | (1 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int
        );
        return (a == b
            || len == (*b).tsv.len
                && memcmp(
                    a.offset(1 as ::core::ffi::c_int as isize) as *const ::core::ffi::c_char
                        as *const ::core::ffi::c_void,
                    b.offset(1 as ::core::ffi::c_int as isize) as *const ::core::ffi::c_char
                        as *const ::core::ffi::c_void,
                    len,
                ) == 0 as ::core::ffi::c_int) as ::core::ffi::c_int;
    }
}
#[no_mangle]
pub unsafe extern "C" fn luaS_eqstr(mut a: *mut TString, mut b: *mut TString) -> ::core::ffi::c_int {
    unsafe {
        return ((*a).tsv.tt as ::core::ffi::c_int == (*b).tsv.tt as ::core::ffi::c_int
            && (if (*a).tsv.tt as ::core::ffi::c_int
                == 4 as ::core::ffi::c_int | (0 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int
            {
                debug_assert!(
                    (*a).tsv.tt as ::core::ffi::c_int
                        == 4 as ::core::ffi::c_int | (0 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int
                );
                (a == b) as ::core::ffi::c_int
            } else {
                luaS_eqlngstr(a, b)
            }) != 0) as ::core::ffi::c_int;
    }
}
#[no_mangle]
pub unsafe extern "C" fn luaS_hash(
    mut str: *const ::core::ffi::c_char,
    mut l: size_t,
    mut seed: ::core::ffi::c_uint,
) -> ::core::ffi::c_uint {
    unsafe {
        let mut h: ::core::ffi::c_uint = (seed as size_t ^ l) as ::core::ffi::c_uint;
        let mut l1: size_t = 0;
        let mut step: size_t = (l >> 5 as ::core::ffi::c_int).wrapping_add(1 as size_t);
        l1 = l;
        while l1 >= step {
            h = h
                ^ (h << 5 as ::core::ffi::c_int)
                    .wrapping_add(h >> 2 as ::core::ffi::c_int)
                    .wrapping_add(
                        *str.offset(l1.wrapping_sub(1 as size_t) as isize) as lu_byte as ::core::ffi::c_uint
                    );
            l1 = l1.wrapping_sub(step);
        }
        return h;
    }
}
#[no_mangle]
pub unsafe extern "C" fn luaS_resize(mut L: *mut lua_State, mut newsize: ::core::ffi::c_int) {
    unsafe {
        let mut i: ::core::ffi::c_int = 0;
        let mut tb: *mut stringtable = &raw mut (*(*L).l_G).strt;
        luaC_runtilstate(L, !((1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int));
        if newsize > (*tb).size {
            (*tb).hash = (if (newsize + 1 as ::core::ffi::c_int) as usize
                > (!(0 as ::core::ffi::c_int as size_t) as usize)
                    .wrapping_sub(2 as usize)
                    .wrapping_div(::core::mem::size_of::<*mut GCObject>() as usize)
            {
                luaM_toobig(L)
            } else {
                luaM_realloc_(
                    L,
                    (*tb).hash as *mut ::core::ffi::c_void,
                    ((*tb).size as size_t).wrapping_mul(::core::mem::size_of::<*mut GCObject>() as size_t),
                    (newsize as size_t).wrapping_mul(::core::mem::size_of::<*mut GCObject>() as size_t),
                )
            }) as *mut *mut GCObject;
            i = (*tb).size;
            while i < newsize {
                let ref mut c2rust_fresh0 = *(*tb).hash.offset(i as isize);
                *c2rust_fresh0 = ::core::ptr::null_mut::<GCObject>();
                i += 1;
            }
        }
        i = 0 as ::core::ffi::c_int;
        while i < (*tb).size {
            let mut p: *mut GCObject = *(*tb).hash.offset(i as isize);
            let ref mut c2rust_fresh1 = *(*tb).hash.offset(i as isize);
            *c2rust_fresh1 = ::core::ptr::null_mut::<GCObject>();
            while !p.is_null() {
                let mut next: *mut GCObject = (*p).gch.next;
                debug_assert!(newsize & newsize - 1 as ::core::ffi::c_int == 0 as ::core::ffi::c_int);
                debug_assert!(
                    (*p).gch.tt as ::core::ffi::c_int & 0xf as ::core::ffi::c_int == 4 as ::core::ffi::c_int
                );
                let mut h: ::core::ffi::c_uint = ((*&raw mut (*p).ts).tsv.hash
                    & (newsize - 1 as ::core::ffi::c_int) as ::core::ffi::c_uint)
                    as ::core::ffi::c_int
                    as ::core::ffi::c_uint;
                (*p).gch.previous = ::core::ptr::null_mut::<GCObject>();
                (*p).gch.next = ::core::ptr::null_mut::<GCObject>();
                lua_linkgcobject((*tb).hash.offset(h as isize) as *mut *mut GCObject, p);
                (*p).gch.marked = ((*p).gch.marked as ::core::ffi::c_int
                    & !((1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int) as lu_byte
                        as ::core::ffi::c_int) as lu_byte;
                p = next;
            }
            i += 1;
        }
        if newsize < (*tb).size {
            debug_assert!(
                (*(*tb).hash.offset(newsize as isize)).is_null()
                    && (*(*tb).hash.offset(((*tb).size - 1 as ::core::ffi::c_int) as isize)).is_null()
            );
            (*tb).hash = (if (newsize + 1 as ::core::ffi::c_int) as usize
                > (!(0 as ::core::ffi::c_int as size_t) as usize)
                    .wrapping_sub(2 as usize)
                    .wrapping_div(::core::mem::size_of::<*mut GCObject>() as usize)
            {
                luaM_toobig(L)
            } else {
                luaM_realloc_(
                    L,
                    (*tb).hash as *mut ::core::ffi::c_void,
                    ((*tb).size as size_t).wrapping_mul(::core::mem::size_of::<*mut GCObject>() as size_t),
                    (newsize as size_t).wrapping_mul(::core::mem::size_of::<*mut GCObject>() as size_t),
                )
            }) as *mut *mut GCObject;
        }
        (*tb).size = newsize;
    }
}
unsafe extern "C" fn createstrobj(
    mut L: *mut lua_State,
    mut str: *const ::core::ffi::c_char,
    mut l: size_t,
    mut tag: ::core::ffi::c_int,
    mut h: ::core::ffi::c_uint,
    mut list: *mut *mut GCObject,
) -> *mut TString {
    unsafe {
        let mut ts: *mut TString = ::core::ptr::null_mut::<TString>();
        let mut totalsize: size_t = 0;
        totalsize = (::core::mem::size_of::<TString>() as usize).wrapping_add(
            (l as usize)
                .wrapping_add(1 as usize)
                .wrapping_mul(::core::mem::size_of::<::core::ffi::c_char>() as usize),
        ) as size_t;
        ts = &raw mut (*(luaC_newobj
            as unsafe extern "C" fn(
                *mut lua_State,
                ::core::ffi::c_int,
                size_t,
                *mut *mut GCObject,
                ::core::ffi::c_int,
            ) -> *mut GCObject)(L, tag, totalsize, list, 0 as ::core::ffi::c_int))
        .ts as *mut TString;
        (*ts).tsv.len = l;
        (*ts).tsv.hash = h;
        (*ts).tsv.extra = 0 as lu_byte;
        memcpy(
            ts.offset(1 as ::core::ffi::c_int as isize) as *mut ::core::ffi::c_void,
            str as *const ::core::ffi::c_void,
            l.wrapping_mul(::core::mem::size_of::<::core::ffi::c_char>() as size_t),
        );
        *(ts.offset(1 as ::core::ffi::c_int as isize) as *mut ::core::ffi::c_char).offset(l as isize) =
            '\0' as i32 as ::core::ffi::c_char;
        return ts;
    }
}
unsafe extern "C" fn newshrstr(
    mut L: *mut lua_State,
    mut str: *const ::core::ffi::c_char,
    mut l: size_t,
    mut h: ::core::ffi::c_uint,
) -> *mut TString {
    unsafe {
        let mut list: *mut *mut GCObject = ::core::ptr::null_mut::<*mut GCObject>();
        let mut tb: *mut stringtable = &raw mut (*(*L).l_G).strt;
        let mut s: *mut TString = ::core::ptr::null_mut::<TString>();
        if (*tb).nuse >= (*tb).size as lu_int32
            && (*tb).size
                <= (2147483647 as ::core::ffi::c_int - 2 as ::core::ffi::c_int) / 2 as ::core::ffi::c_int
        {
            luaS_resize(L, (*tb).size * 2 as ::core::ffi::c_int);
        }
        debug_assert!((*tb).size & (*tb).size - 1 as ::core::ffi::c_int == 0 as ::core::ffi::c_int);
        list = (*tb).hash.offset(
            (h & ((*tb).size - 1 as ::core::ffi::c_int) as ::core::ffi::c_uint) as ::core::ffi::c_int
                as isize,
        ) as *mut *mut GCObject;
        s = createstrobj(
            L,
            str,
            l,
            4 as ::core::ffi::c_int | (0 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int,
            h,
            list,
        );
        (*tb).nuse = (*tb).nuse.wrapping_add(1);
        return s;
    }
}
unsafe extern "C" fn internshrstr(
    mut L: *mut lua_State,
    mut str: *const ::core::ffi::c_char,
    mut l: size_t,
) -> *mut TString {
    unsafe {
        let mut o: *mut GCObject = ::core::ptr::null_mut::<GCObject>();
        let mut g: *mut global_State = (*L).l_G;
        let mut h: ::core::ffi::c_uint = luaS_hash(str, l, (*g).seed);
        debug_assert!((*g).strt.size & (*g).strt.size - 1 as ::core::ffi::c_int == 0 as ::core::ffi::c_int);
        o = *(*g).strt.hash.offset(
            (h & ((*g).strt.size - 1 as ::core::ffi::c_int) as ::core::ffi::c_uint) as ::core::ffi::c_int
                as isize,
        );
        while !o.is_null() {
            debug_assert!(
                (*o).gch.tt as ::core::ffi::c_int & 0xf as ::core::ffi::c_int == 4 as ::core::ffi::c_int
            );
            let mut ts: *mut TString = &raw mut (*o).ts;
            if h == (*ts).tsv.hash
                && (*ts).tsv.len == l
                && memcmp(
                    str as *const ::core::ffi::c_void,
                    ts.offset(1 as ::core::ffi::c_int as isize) as *const ::core::ffi::c_char
                        as *const ::core::ffi::c_void,
                    l.wrapping_mul(::core::mem::size_of::<::core::ffi::c_char>() as size_t),
                ) == 0 as ::core::ffi::c_int
            {
                if ((*o).gch.marked as ::core::ffi::c_int
                    ^ ((1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int
                        | (1 as ::core::ffi::c_int) << 1 as ::core::ffi::c_int))
                    & ((*(*L).l_G).currentwhite as ::core::ffi::c_int
                        ^ ((1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int
                            | (1 as ::core::ffi::c_int) << 1 as ::core::ffi::c_int))
                    == 0
                {
                    (*o).gch.marked = ((*o).gch.marked as ::core::ffi::c_int
                        ^ ((1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int
                            | (1 as ::core::ffi::c_int) << 1 as ::core::ffi::c_int))
                        as lu_byte;
                }
                return ts;
            }
            o = (*o).gch.next;
        }
        return newshrstr(L, str, l, h);
    }
}
#[no_mangle]
pub unsafe extern "C" fn luaS_newlstr(
    mut L: *mut lua_State,
    mut str: *const ::core::ffi::c_char,
    mut l: size_t,
) -> *mut TString {
    unsafe {
        if l <= 40 as size_t {
            return internshrstr(L, str, l);
        } else {
            if (l as usize).wrapping_add(1 as usize)
                > (!(0 as ::core::ffi::c_int as size_t) as usize)
                    .wrapping_sub(2 as usize)
                    .wrapping_sub(::core::mem::size_of::<TString>() as usize)
                    .wrapping_div(::core::mem::size_of::<::core::ffi::c_char>() as usize)
            {
                luaM_toobig(L);
            }
            return createstrobj(
                L,
                str,
                l,
                4 as ::core::ffi::c_int | (1 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int,
                (*(*L).l_G).seed,
                ::core::ptr::null_mut::<*mut GCObject>(),
            );
        };
    }
}
#[no_mangle]
pub unsafe extern "C" fn luaS_new(
    mut L: *mut lua_State,
    mut str: *const ::core::ffi::c_char,
) -> *mut TString {
    unsafe {
        return luaS_newlstr(L, str, strlen(str));
    }
}
#[no_mangle]
pub unsafe extern "C" fn luaS_newudata(
    mut L: *mut lua_State,
    mut s: size_t,
    mut e: *mut Table,
) -> *mut Udata {
    unsafe {
        let mut u: *mut Udata = ::core::ptr::null_mut::<Udata>();
        if s as usize
            > (!(0 as ::core::ffi::c_int as size_t) as usize)
                .wrapping_sub(2 as usize)
                .wrapping_sub(::core::mem::size_of::<Udata>() as usize)
        {
            luaM_toobig(L);
        }
        u = &raw mut (*(luaC_newobj
            as unsafe extern "C" fn(
                *mut lua_State,
                ::core::ffi::c_int,
                size_t,
                *mut *mut GCObject,
                ::core::ffi::c_int,
            ) -> *mut GCObject)(
            L,
            7 as ::core::ffi::c_int,
            (::core::mem::size_of::<Udata>() as size_t).wrapping_add(s),
            ::core::ptr::null_mut::<*mut GCObject>(),
            0 as ::core::ffi::c_int,
        ))
        .u as *mut Udata;
        (*u).uv.len = s;
        (*u).uv.metatable = ::core::ptr::null_mut::<Table>();
        (*u).uv.env = e as *mut Table;
        (*u).uv.hostdata = ::core::ptr::null_mut::<::core::ffi::c_void>();
        return u;
    }
}
