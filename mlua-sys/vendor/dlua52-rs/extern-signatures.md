# Unique centralized extern signatures

Total unique extern symbols: 288

Generated before consolidation from all Rust source `extern "C"` declarations.

## Source signature spelling conflicts (2)

These differed only in Rust parameter names in the observed source; the first listed spelling was used centrally.

### luaM_growaux_

```rust
pub fn luaM_growaux_(
        L: *mut lua_State,
        block: *mut ::core::ffi::c_void,
        size: *mut ::core::ffi::c_int,
        size_elem: size_t,
        limit: ::core::ffi::c_int,
        what: *const ::core::ffi::c_char,
    ) -> *mut ::core::ffi::c_void;
```

```rust
pub fn luaM_growaux_(
        L: *mut lua_State,
        block_0: *mut ::core::ffi::c_void,
        size: *mut ::core::ffi::c_int,
        size_elem: size_t,
        limit: ::core::ffi::c_int,
        what: *const ::core::ffi::c_char,
    ) -> *mut ::core::ffi::c_void;
```

### luaM_realloc_

```rust
pub fn luaM_realloc_(
        L: *mut lua_State,
        block: *mut ::core::ffi::c_void,
        oldsize: size_t,
        size: size_t,
    ) -> *mut ::core::ffi::c_void;
```

```rust
pub fn luaM_realloc_(
        L: *mut lua_State,
        block_0: *mut ::core::ffi::c_void,
        oldsize: size_t,
        size: size_t,
    ) -> *mut ::core::ffi::c_void;
```

## ffi::c (37)

### _setjmp

Seen in: ldo.rs


```rust
pub fn _setjmp(__env: *mut __jmp_buf_tag) -> ::core::ffi::c_int;
```

### abort

Seen in: ldo.rs, lstate.rs


```rust
pub fn abort() -> !;
```

### abs

Seen in: lcode.rs


```rust
pub fn abs(__x: ::core::ffi::c_int) -> ::core::ffi::c_int;
```

### ceil

Seen in: lmathlib.rs


```rust
pub fn ceil(__x: ::core::ffi::c_double) -> ::core::ffi::c_double;
```

### copysign

Seen in: lmathlib.rs


```rust
pub fn copysign(__x: ::core::ffi::c_double, __y: ::core::ffi::c_double) -> ::core::ffi::c_double;
```

### fabs

Seen in: lmathlib.rs


```rust
pub fn fabs(__x: ::core::ffi::c_double) -> ::core::ffi::c_double;
```

### floor

Seen in: lapi.rs, lmathlib.rs, lobject.rs, lvm.rs


```rust
pub fn floor(__x: ::core::ffi::c_double) -> ::core::ffi::c_double;
```

### fmod

Seen in: lmathlib.rs


```rust
pub fn fmod(__x: ::core::ffi::c_double, __y: ::core::ffi::c_double) -> ::core::ffi::c_double;
```

### free

Seen in: lauxlib.rs


```rust
pub fn free(__ptr: *mut ::core::ffi::c_void);
```

### frexp

Seen in: lmathlib.rs, ltable.rs


```rust
pub fn frexp(
        __x: ::core::ffi::c_double,
        __exponent: *mut ::core::ffi::c_int,
    ) -> ::core::ffi::c_double;
```

### ldexp

Seen in: lmathlib.rs


```rust
pub fn ldexp(__x: ::core::ffi::c_double, __exponent: ::core::ffi::c_int) -> ::core::ffi::c_double;
```

### localeconv

Seen in: llex.rs


```rust
pub fn localeconv() -> *mut lconv;
```

### longjmp

Seen in: ldo.rs


```rust
pub fn longjmp(__env: *mut __jmp_buf_tag, __val: ::core::ffi::c_int) -> !;
```

### memchr

Seen in: lstrlib.rs


```rust
pub fn memchr(
        __s: *const ::core::ffi::c_void,
        __c: ::core::ffi::c_int,
        __n: size_t,
    ) -> *mut ::core::ffi::c_void;
```

### memcmp

Seen in: lstring.rs, lstrlib.rs, lundump.rs


```rust
pub fn memcmp(
        __s1: *const ::core::ffi::c_void,
        __s2: *const ::core::ffi::c_void,
        __n: size_t,
    ) -> ::core::ffi::c_int;
```

### memcpy

Seen in: lauxlib.rs, lobject.rs, lstate.rs, lstring.rs, lstrlib.rs, ltablib.rs, lundump.rs, lvm.rs, lzio.rs


```rust
pub fn memcpy(
        __dest: *mut ::core::ffi::c_void,
        __src: *const ::core::ffi::c_void,
        __n: size_t,
    ) -> *mut ::core::ffi::c_void;
```

### modf

Seen in: lmathlib.rs


```rust
pub fn modf(
        __x: ::core::ffi::c_double,
        __iptr: *mut ::core::ffi::c_double,
    ) -> ::core::ffi::c_double;
```

### nextafter

Seen in: ltable.rs


```rust
pub fn nextafter(__x: ::core::ffi::c_double, __y: ::core::ffi::c_double) -> ::core::ffi::c_double;
```

### pow

Seen in: lapi.rs


```rust
pub fn pow(__x: ::core::ffi::c_double, __y: ::core::ffi::c_double) -> ::core::ffi::c_double;
```

### rand

Seen in: lmathlib.rs


```rust
pub fn rand() -> ::core::ffi::c_int;
```

### realloc

Seen in: lauxlib.rs


```rust
pub fn realloc(__ptr: *mut ::core::ffi::c_void, __size: size_t) -> *mut ::core::ffi::c_void;
```

### scalbn

Seen in: lmathlib.rs


```rust
pub fn scalbn(__x: ::core::ffi::c_double, __n: ::core::ffi::c_int) -> ::core::ffi::c_double;
```

### sprintf

Seen in: lobject.rs, lstrlib.rs, lvm.rs


```rust
pub fn sprintf(
        __s: *mut ::core::ffi::c_char,
        __format: *const ::core::ffi::c_char,
        ...
    ) -> ::core::ffi::c_int;
```

### sqrt

Seen in: lmathlib.rs


```rust
pub fn sqrt(__x: ::core::ffi::c_double) -> ::core::ffi::c_double;
```

### srand

Seen in: lmathlib.rs


```rust
pub fn srand(__seed: ::core::ffi::c_uint);
```

### strchr

Seen in: lauxlib.rs, ldblib.rs, ldebug.rs, ldo.rs, lgc.rs, llex.rs, lobject.rs, lstrlib.rs


```rust
pub fn strchr(__s: *const ::core::ffi::c_char, __c: ::core::ffi::c_int)
        -> *mut ::core::ffi::c_char;
```

### strcmp

Seen in: lauxlib.rs, ldblib.rs, ldebug.rs


```rust
pub fn strcmp(
        __s1: *const ::core::ffi::c_char,
        __s2: *const ::core::ffi::c_char,
    ) -> ::core::ffi::c_int;
```

### strcoll

Seen in: lvm.rs


```rust
pub fn strcoll(
        __s1: *const ::core::ffi::c_char,
        __s2: *const ::core::ffi::c_char,
    ) -> ::core::ffi::c_int;
```

### strcpy

Seen in: lstrlib.rs


```rust
pub fn strcpy(
        __dest: *mut ::core::ffi::c_char,
        __src: *const ::core::ffi::c_char,
    ) -> *mut ::core::ffi::c_char;
```

### strlen

Seen in: lapi.rs, lauxlib.rs, ldblib.rs, lobject.rs, lstring.rs, lstrlib.rs, lvm.rs


```rust
pub fn strlen(__s: *const ::core::ffi::c_char) -> size_t;
```

### strpbrk

Seen in: lobject.rs, lstrlib.rs


```rust
pub fn strpbrk(
        __s: *const ::core::ffi::c_char,
        __accept: *const ::core::ffi::c_char,
    ) -> *mut ::core::ffi::c_char;
```

### strspn

Seen in: lbaselib.rs


```rust
pub fn strspn(
        __s: *const ::core::ffi::c_char,
        __accept: *const ::core::ffi::c_char,
    ) -> ::core::ffi::c_ulong;
```

### strstr

Seen in: lauxlib.rs


```rust
pub fn strstr(
        __haystack: *const ::core::ffi::c_char,
        __needle: *const ::core::ffi::c_char,
    ) -> *mut ::core::ffi::c_char;
```

### strtod

Seen in: lobject.rs


```rust
pub fn strtod(
        __nptr: *const ::core::ffi::c_char,
        __endptr: *mut *mut ::core::ffi::c_char,
    ) -> ::core::ffi::c_double;
```

### time

Seen in: lstate.rs


```rust
pub fn time(__timer: *mut time_t) -> time_t;
```

### tolower

Seen in: lstrlib.rs


```rust
pub fn tolower(__c: ::core::ffi::c_int) -> ::core::ffi::c_int;
```

### toupper

Seen in: lbaselib.rs, lstrlib.rs


```rust
pub fn toupper(__c: ::core::ffi::c_int) -> ::core::ffi::c_int;
```

## ffi::lua_api (111)

### luaL_addlstring

Seen in: lstrlib.rs, ltablib.rs


```rust
pub fn luaL_addlstring(B: *mut luaL_Buffer, s: *const ::core::ffi::c_char, l: size_t);
```

### luaL_addstring

Seen in: lstrlib.rs


```rust
pub fn luaL_addstring(B: *mut luaL_Buffer, s: *const ::core::ffi::c_char);
```

### luaL_addvalue

Seen in: lstrlib.rs, ltablib.rs


```rust
pub fn luaL_addvalue(B: *mut luaL_Buffer);
```

### luaL_argerror

Seen in: lbaselib.rs, lbitlib.rs, ldblib.rs, lmathlib.rs, lstrlib.rs


```rust
pub fn luaL_argerror(
        L: *mut lua_State,
        numarg: ::core::ffi::c_int,
        extramsg: *const ::core::ffi::c_char,
    ) -> ::core::ffi::c_int;
```

### luaL_buffinit

Seen in: lstrlib.rs, ltablib.rs


```rust
pub fn luaL_buffinit(L: *mut lua_State, B: *mut luaL_Buffer);
```

### luaL_buffinitsize

Seen in: lstrlib.rs


```rust
pub fn luaL_buffinitsize(
        L: *mut lua_State,
        B: *mut luaL_Buffer,
        sz: size_t,
    ) -> *mut ::core::ffi::c_char;
```

### luaL_checkany

Seen in: lbaselib.rs, ldblib.rs


```rust
pub fn luaL_checkany(L: *mut lua_State, narg: ::core::ffi::c_int);
```

### luaL_checkinteger

Seen in: lbaselib.rs, lbitlib.rs, ldblib.rs, lmathlib.rs, lstrlib.rs, ltablib.rs


```rust
pub fn luaL_checkinteger(L: *mut lua_State, numArg: ::core::ffi::c_int) -> lua_Integer;
```

### luaL_checklstring

Seen in: lbaselib.rs, ldblib.rs, lstrlib.rs


```rust
pub fn luaL_checklstring(
        L: *mut lua_State,
        numArg: ::core::ffi::c_int,
        l: *mut size_t,
    ) -> *const ::core::ffi::c_char;
```

### luaL_checknumber

Seen in: lmathlib.rs, lstrlib.rs


```rust
pub fn luaL_checknumber(L: *mut lua_State, numArg: ::core::ffi::c_int) -> lua_Number;
```

### luaL_checkoption

Seen in: lbaselib.rs


```rust
pub fn luaL_checkoption(
        L: *mut lua_State,
        narg: ::core::ffi::c_int,
        def: *const ::core::ffi::c_char,
        lst: *const *const ::core::ffi::c_char,
    ) -> ::core::ffi::c_int;
```

### luaL_checkstack

Seen in: lbaselib.rs, lstrlib.rs, ltablib.rs


```rust
pub fn luaL_checkstack(L: *mut lua_State, sz: ::core::ffi::c_int, msg: *const ::core::ffi::c_char);
```

### luaL_checktype

Seen in: lbaselib.rs, ldblib.rs, lstrlib.rs, ltablib.rs


```rust
pub fn luaL_checktype(L: *mut lua_State, narg: ::core::ffi::c_int, t: ::core::ffi::c_int);
```

### luaL_checkunsigned

Seen in: lbitlib.rs, lmathlib.rs


```rust
pub fn luaL_checkunsigned(L: *mut lua_State, numArg: ::core::ffi::c_int) -> lua_Unsigned;
```

### luaL_getmetafield

Seen in: lbaselib.rs


```rust
pub fn luaL_getmetafield(
        L: *mut lua_State,
        obj: ::core::ffi::c_int,
        e: *const ::core::ffi::c_char,
    ) -> ::core::ffi::c_int;
```

### luaL_getsubtable

Seen in: ldblib.rs, linit.rs


```rust
pub fn luaL_getsubtable(
        L: *mut lua_State,
        idx: ::core::ffi::c_int,
        fname: *const ::core::ffi::c_char,
    ) -> ::core::ffi::c_int;
```

### luaL_len

Seen in: ltablib.rs


```rust
pub fn luaL_len(L: *mut lua_State, idx: ::core::ffi::c_int) -> ::core::ffi::c_int;
```

### luaL_loadbufferx

Seen in: lbaselib.rs, ldblib.rs


```rust
pub fn luaL_loadbufferx(
        L: *mut lua_State,
        buff: *const ::core::ffi::c_char,
        sz: size_t,
        name: *const ::core::ffi::c_char,
        mode: *const ::core::ffi::c_char,
    ) -> ::core::ffi::c_int;
```

### luaL_optinteger

Seen in: lbaselib.rs, lbitlib.rs, ldblib.rs, lstrlib.rs, ltablib.rs


```rust
pub fn luaL_optinteger(
        L: *mut lua_State,
        nArg: ::core::ffi::c_int,
        def: lua_Integer,
    ) -> lua_Integer;
```

### luaL_optlstring

Seen in: lbaselib.rs, ldblib.rs, lstrlib.rs, ltablib.rs


```rust
pub fn luaL_optlstring(
        L: *mut lua_State,
        numArg: ::core::ffi::c_int,
        def: *const ::core::ffi::c_char,
        l: *mut size_t,
    ) -> *const ::core::ffi::c_char;
```

### luaL_prepbuffsize

Seen in: lstrlib.rs


```rust
pub fn luaL_prepbuffsize(B: *mut luaL_Buffer, sz: size_t) -> *mut ::core::ffi::c_char;
```

### luaL_pushresult

Seen in: lstrlib.rs, ltablib.rs


```rust
pub fn luaL_pushresult(B: *mut luaL_Buffer);
```

### luaL_pushresultsize

Seen in: lstrlib.rs


```rust
pub fn luaL_pushresultsize(B: *mut luaL_Buffer, sz: size_t);
```

### luaL_requiref

Seen in: linit.rs


```rust
pub fn luaL_requiref(
        L: *mut lua_State,
        modname: *const ::core::ffi::c_char,
        openf: lua_CFunction,
        glb: ::core::ffi::c_int,
    );
```

### luaL_setfuncs

Seen in: lbaselib.rs, lbitlib.rs, ldblib.rs, lmathlib.rs, lstrlib.rs, ltablib.rs


```rust
pub fn luaL_setfuncs(L: *mut lua_State, l: *const luaL_Reg, nup: ::core::ffi::c_int);
```

### luaL_tolstring

Seen in: lbaselib.rs, lstrlib.rs


```rust
pub fn luaL_tolstring(
        L: *mut lua_State,
        idx: ::core::ffi::c_int,
        len: *mut size_t,
    ) -> *const ::core::ffi::c_char;
```

### luaL_traceback

Seen in: ldblib.rs


```rust
pub fn luaL_traceback(
        L: *mut lua_State,
        L1: *mut lua_State,
        msg: *const ::core::ffi::c_char,
        level: ::core::ffi::c_int,
        stopat: *const CallInfo,
    );
```

### luaL_where

Seen in: lbaselib.rs


```rust
pub fn luaL_where(L: *mut lua_State, lvl: ::core::ffi::c_int);
```

### lua_absindex

Seen in: lauxlib.rs


```rust
pub fn lua_absindex(L: *mut lua_State, idx: ::core::ffi::c_int) -> ::core::ffi::c_int;
```

### lua_atpanic

Seen in: lauxlib.rs


```rust
pub fn lua_atpanic(L: *mut lua_State, panicf: lua_CFunction) -> lua_CFunction;
```

### lua_callk

Seen in: lauxlib.rs, lbaselib.rs, ldblib.rs, lstrlib.rs, ltablib.rs


```rust
pub fn lua_callk(
        L: *mut lua_State,
        nargs: ::core::ffi::c_int,
        nresults: ::core::ffi::c_int,
        ctx: ::core::ffi::c_int,
        k: lua_CFunction,
    );
```

### lua_checkstack

Seen in: lauxlib.rs, lbaselib.rs, ltablib.rs


```rust
pub fn lua_checkstack(L: *mut lua_State, sz: ::core::ffi::c_int) -> ::core::ffi::c_int;
```

### lua_compare

Seen in: ltablib.rs


```rust
pub fn lua_compare(
        L: *mut lua_State,
        idx1: ::core::ffi::c_int,
        idx2: ::core::ffi::c_int,
        op: ::core::ffi::c_int,
    ) -> ::core::ffi::c_int;
```

### lua_concat

Seen in: lauxlib.rs, lbaselib.rs


```rust
pub fn lua_concat(L: *mut lua_State, n: ::core::ffi::c_int);
```

### lua_copy

Seen in: lauxlib.rs, lbaselib.rs


```rust
pub fn lua_copy(L: *mut lua_State, fromidx: ::core::ffi::c_int, toidx: ::core::ffi::c_int);
```

### lua_createtable

Seen in: lauxlib.rs, lbitlib.rs, ldblib.rs, lmathlib.rs, lstrlib.rs, ltablib.rs


```rust
pub fn lua_createtable(L: *mut lua_State, narr: ::core::ffi::c_int, nrec: ::core::ffi::c_int);
```

### lua_dump

Seen in: lstrlib.rs


```rust
pub fn lua_dump(
        L: *mut lua_State,
        writer_0: lua_Writer,
        data: *mut ::core::ffi::c_void,
    ) -> ::core::ffi::c_int;
```

### lua_error

Seen in: lauxlib.rs, lbaselib.rs


```rust
pub fn lua_error(L: *mut lua_State) -> ::core::ffi::c_int;
```

### lua_gc

Seen in: lbaselib.rs


```rust
pub fn lua_gc(
        L: *mut lua_State,
        what: ::core::ffi::c_int,
        data: ::core::ffi::c_int,
    ) -> ::core::ffi::c_int;
```

### lua_getctx

Seen in: lbaselib.rs


```rust
pub fn lua_getctx(L: *mut lua_State, ctx: *mut ::core::ffi::c_int) -> ::core::ffi::c_int;
```

### lua_getfield

Seen in: lauxlib.rs, ltablib.rs


```rust
pub fn lua_getfield(L: *mut lua_State, idx: ::core::ffi::c_int, k: *const ::core::ffi::c_char);
```

### lua_getglobal

Seen in: lbaselib.rs


```rust
pub fn lua_getglobal(L: *mut lua_State, var: *const ::core::ffi::c_char);
```

### lua_gethook

Seen in: ldblib.rs


```rust
pub fn lua_gethook(L: *mut lua_State) -> lua_Hook;
```

### lua_gethookcount

Seen in: ldblib.rs


```rust
pub fn lua_gethookcount(L: *mut lua_State) -> ::core::ffi::c_int;
```

### lua_gethookmask

Seen in: ldblib.rs


```rust
pub fn lua_gethookmask(L: *mut lua_State) -> ::core::ffi::c_int;
```

### lua_getinfo

Seen in: lauxlib.rs, ldblib.rs


```rust
pub fn lua_getinfo(
        L: *mut lua_State,
        what: *const ::core::ffi::c_char,
        ar: *mut lua_Debug,
    ) -> ::core::ffi::c_int;
```

### lua_getlocal

Seen in: ldblib.rs


```rust
pub fn lua_getlocal(
        L: *mut lua_State,
        ar: *const lua_Debug,
        n: ::core::ffi::c_int,
    ) -> *const ::core::ffi::c_char;
```

### lua_getmetatable

Seen in: lauxlib.rs, lbaselib.rs, ldblib.rs


```rust
pub fn lua_getmetatable(L: *mut lua_State, objindex: ::core::ffi::c_int) -> ::core::ffi::c_int;
```

### lua_getstack

Seen in: lauxlib.rs, ldblib.rs


```rust
pub fn lua_getstack(
        L: *mut lua_State,
        level: ::core::ffi::c_int,
        ar: *mut lua_Debug,
    ) -> ::core::ffi::c_int;
```

### lua_gettable

Seen in: lstrlib.rs


```rust
pub fn lua_gettable(L: *mut lua_State, idx: ::core::ffi::c_int);
```

### lua_gettop

Seen in: lauxlib.rs, lbaselib.rs, lbitlib.rs, lmathlib.rs, lstrlib.rs, ltablib.rs


```rust
pub fn lua_gettop(L: *mut lua_State) -> ::core::ffi::c_int;
```

### lua_getupvalue

Seen in: ldblib.rs


```rust
pub fn lua_getupvalue(
        L: *mut lua_State,
        funcindex: ::core::ffi::c_int,
        n: ::core::ffi::c_int,
    ) -> *const ::core::ffi::c_char;
```

### lua_getuservalue

Seen in: ldblib.rs


```rust
pub fn lua_getuservalue(L: *mut lua_State, idx: ::core::ffi::c_int);
```

### lua_insert

Seen in: lauxlib.rs, lbaselib.rs, ldblib.rs


```rust
pub fn lua_insert(L: *mut lua_State, idx: ::core::ffi::c_int);
```

### lua_iscfunction

Seen in: ldblib.rs


```rust
pub fn lua_iscfunction(L: *mut lua_State, idx: ::core::ffi::c_int) -> ::core::ffi::c_int;
```

### lua_isnumberorstringconvertabletonumber

Seen in: ldblib.rs


```rust
pub fn lua_isnumberorstringconvertabletonumber(
        L: *mut lua_State,
        idx: ::core::ffi::c_int,
    ) -> ::core::ffi::c_int;
```

### lua_isstringornumberconvertabletostring

Seen in: lbaselib.rs, lstrlib.rs, ltablib.rs


```rust
pub fn lua_isstringornumberconvertabletostring(
        L: *mut lua_State,
        idx: ::core::ffi::c_int,
    ) -> ::core::ffi::c_int;
```

### lua_len

Seen in: lauxlib.rs


```rust
pub fn lua_len(L: *mut lua_State, idx: ::core::ffi::c_int);
```

### lua_load

Seen in: lauxlib.rs, lbaselib.rs


```rust
pub fn lua_load(
        L: *mut lua_State,
        reader: lua_Reader,
        dt: *mut ::core::ffi::c_void,
        chunkname: *const ::core::ffi::c_char,
        mode: *const ::core::ffi::c_char,
    ) -> ::core::ffi::c_int;
```

### lua_newstate

Seen in: lauxlib.rs


```rust
pub fn lua_newstate(f: lua_Alloc, ud: *mut ::core::ffi::c_void) -> *mut lua_State;
```

### lua_newuserdata

Seen in: lauxlib.rs, ltablib.rs


```rust
pub fn lua_newuserdata(L: *mut lua_State, sz: size_t) -> *mut ::core::ffi::c_void;
```

### lua_next

Seen in: lauxlib.rs, lbaselib.rs, ltablib.rs


```rust
pub fn lua_next(L: *mut lua_State, idx: ::core::ffi::c_int) -> ::core::ffi::c_int;
```

### lua_pcallk

Seen in: lbaselib.rs, ldblib.rs


```rust
pub fn lua_pcallk(
        L: *mut lua_State,
        nargs: ::core::ffi::c_int,
        nresults: ::core::ffi::c_int,
        errfunc: ::core::ffi::c_int,
        ctx: ::core::ffi::c_int,
        k: lua_CFunction,
    ) -> ::core::ffi::c_int;
```

### lua_pushboolean

Seen in: lauxlib.rs, lbaselib.rs, lbitlib.rs, ldblib.rs


```rust
pub fn lua_pushboolean(L: *mut lua_State, b: ::core::ffi::c_int);
```

### lua_pushcclosure

Seen in: lauxlib.rs, lbaselib.rs, linit.rs, lstrlib.rs


```rust
pub fn lua_pushcclosure(L: *mut lua_State, fn_0: lua_CFunction, n: ::core::ffi::c_int);
```

### lua_pushinteger

Seen in: lauxlib.rs, lbaselib.rs, ldblib.rs, lmathlib.rs, lstrlib.rs, ltablib.rs


```rust
pub fn lua_pushinteger(L: *mut lua_State, n: lua_Integer);
```

### lua_pushlightuserdata

Seen in: ldblib.rs


```rust
pub fn lua_pushlightuserdata(L: *mut lua_State, p: *mut ::core::ffi::c_void);
```

### lua_pushlstring

Seen in: lauxlib.rs, lbaselib.rs, ldblib.rs, lstrlib.rs, ltablib.rs


```rust
pub fn lua_pushlstring(
        L: *mut lua_State,
        s: *const ::core::ffi::c_char,
        l: size_t,
    ) -> *const ::core::ffi::c_char;
```

### lua_pushnil

Seen in: lauxlib.rs, lbaselib.rs, ldblib.rs, lstrlib.rs, ltablib.rs


```rust
pub fn lua_pushnil(L: *mut lua_State);
```

### lua_pushnumber

Seen in: lauxlib.rs, lbaselib.rs, lmathlib.rs, lstrlib.rs, ltablib.rs


```rust
pub fn lua_pushnumber(L: *mut lua_State, n: lua_Number);
```

### lua_pushstring

Seen in: lauxlib.rs, lbaselib.rs, ldblib.rs


```rust
pub fn lua_pushstring(
        L: *mut lua_State,
        s: *const ::core::ffi::c_char,
    ) -> *const ::core::ffi::c_char;
```

### lua_pushthread

Seen in: ldblib.rs


```rust
pub fn lua_pushthread(L: *mut lua_State) -> ::core::ffi::c_int;
```

### lua_pushunsigned

Seen in: lbitlib.rs


```rust
pub fn lua_pushunsigned(L: *mut lua_State, n: lua_Unsigned);
```

### lua_pushvalue

Seen in: lauxlib.rs, lbaselib.rs, ldblib.rs, lstrlib.rs, ltablib.rs


```rust
pub fn lua_pushvalue(L: *mut lua_State, idx: ::core::ffi::c_int);
```

### lua_rawequal

Seen in: lauxlib.rs, lbaselib.rs


```rust
pub fn lua_rawequal(
        L: *mut lua_State,
        idx1: ::core::ffi::c_int,
        idx2: ::core::ffi::c_int,
    ) -> ::core::ffi::c_int;
```

### lua_rawget

Seen in: lauxlib.rs, lbaselib.rs, ldblib.rs


```rust
pub fn lua_rawget(L: *mut lua_State, idx: ::core::ffi::c_int);
```

### lua_rawgeti

Seen in: lauxlib.rs, lbaselib.rs, ltablib.rs


```rust
pub fn lua_rawgeti(L: *mut lua_State, idx: ::core::ffi::c_int, n: ::core::ffi::c_int);
```

### lua_rawlen

Seen in: lauxlib.rs, lbaselib.rs


```rust
pub fn lua_rawlen(L: *mut lua_State, idx: ::core::ffi::c_int) -> size_t;
```

### lua_rawset

Seen in: lbaselib.rs, ldblib.rs


```rust
pub fn lua_rawset(L: *mut lua_State, idx: ::core::ffi::c_int);
```

### lua_rawseti

Seen in: lauxlib.rs, ltablib.rs


```rust
pub fn lua_rawseti(L: *mut lua_State, idx: ::core::ffi::c_int, n: ::core::ffi::c_int);
```

### lua_remove

Seen in: lauxlib.rs, ldblib.rs, ltablib.rs


```rust
pub fn lua_remove(L: *mut lua_State, idx: ::core::ffi::c_int);
```

### lua_replace

Seen in: lbaselib.rs, lstrlib.rs, ltablib.rs


```rust
pub fn lua_replace(L: *mut lua_State, idx: ::core::ffi::c_int);
```

### lua_setfield

Seen in: lauxlib.rs, lbaselib.rs, ldblib.rs, linit.rs, lmathlib.rs, lstrlib.rs, ltablib.rs


```rust
pub fn lua_setfield(L: *mut lua_State, idx: ::core::ffi::c_int, k: *const ::core::ffi::c_char);
```

### lua_setglobal

Seen in: lauxlib.rs, ltablib.rs


```rust
pub fn lua_setglobal(L: *mut lua_State, var: *const ::core::ffi::c_char);
```

### lua_sethook

Seen in: ldblib.rs


```rust
pub fn lua_sethook(
        L: *mut lua_State,
        func: lua_Hook,
        mask: ::core::ffi::c_int,
        count: ::core::ffi::c_int,
    ) -> ::core::ffi::c_int;
```

### lua_setlocal

Seen in: ldblib.rs


```rust
pub fn lua_setlocal(
        L: *mut lua_State,
        ar: *const lua_Debug,
        n: ::core::ffi::c_int,
    ) -> *const ::core::ffi::c_char;
```

### lua_setmetatable

Seen in: lauxlib.rs, lbaselib.rs, ldblib.rs, lstrlib.rs


```rust
pub fn lua_setmetatable(L: *mut lua_State, objindex: ::core::ffi::c_int) -> ::core::ffi::c_int;
```

### lua_settable

Seen in: lauxlib.rs


```rust
pub fn lua_settable(L: *mut lua_State, idx: ::core::ffi::c_int);
```

### lua_settop

Seen in: lauxlib.rs, lbaselib.rs, ldblib.rs, linit.rs, lstrlib.rs, ltablib.rs


```rust
pub fn lua_settop(L: *mut lua_State, idx: ::core::ffi::c_int);
```

### lua_setupvalue

Seen in: lbaselib.rs, ldblib.rs


```rust
pub fn lua_setupvalue(
        L: *mut lua_State,
        funcindex: ::core::ffi::c_int,
        n: ::core::ffi::c_int,
    ) -> *const ::core::ffi::c_char;
```

### lua_setuservalue

Seen in: ldblib.rs


```rust
pub fn lua_setuservalue(L: *mut lua_State, idx: ::core::ffi::c_int);
```

### lua_toboolean

Seen in: lauxlib.rs, lbaselib.rs, lstrlib.rs, ltablib.rs


```rust
pub fn lua_toboolean(L: *mut lua_State, idx: ::core::ffi::c_int) -> ::core::ffi::c_int;
```

### lua_tointegerx

Seen in: lauxlib.rs, ldblib.rs, lstrlib.rs


```rust
pub fn lua_tointegerx(
        L: *mut lua_State,
        idx: ::core::ffi::c_int,
        isnum: *mut ::core::ffi::c_int,
    ) -> lua_Integer;
```

### lua_tolstring

Seen in: lauxlib.rs, lbaselib.rs, ldblib.rs, lstrlib.rs, ltablib.rs


```rust
pub fn lua_tolstring(
        L: *mut lua_State,
        idx: ::core::ffi::c_int,
        len: *mut size_t,
    ) -> *const ::core::ffi::c_char;
```

### lua_tonumberx

Seen in: lauxlib.rs, lbaselib.rs, ltablib.rs


```rust
pub fn lua_tonumberx(
        L: *mut lua_State,
        idx: ::core::ffi::c_int,
        isnum: *mut ::core::ffi::c_int,
    ) -> lua_Number;
```

### lua_tothread

Seen in: ldblib.rs


```rust
pub fn lua_tothread(L: *mut lua_State, idx: ::core::ffi::c_int) -> *mut lua_State;
```

### lua_tounsignedx

Seen in: lauxlib.rs


```rust
pub fn lua_tounsignedx(
        L: *mut lua_State,
        idx: ::core::ffi::c_int,
        isnum: *mut ::core::ffi::c_int,
    ) -> lua_Unsigned;
```

### lua_touserdata

Seen in: lauxlib.rs


```rust
pub fn lua_touserdata(L: *mut lua_State, idx: ::core::ffi::c_int) -> *mut ::core::ffi::c_void;
```

### lua_type

Seen in: lauxlib.rs, lbaselib.rs, ldblib.rs, lmathlib.rs, lstrlib.rs, ltablib.rs


```rust
pub fn lua_type(L: *mut lua_State, idx: ::core::ffi::c_int) -> ::core::ffi::c_int;
```

### lua_typename

Seen in: lauxlib.rs, lbaselib.rs, ldblib.rs, lstrlib.rs, ltablib.rs


```rust
pub fn lua_typename(L: *mut lua_State, tp: ::core::ffi::c_int) -> *const ::core::ffi::c_char;
```

### lua_upvalueid

Seen in: ldblib.rs


```rust
pub fn lua_upvalueid(
        L: *mut lua_State,
        fidx: ::core::ffi::c_int,
        n: ::core::ffi::c_int,
    ) -> *mut ::core::ffi::c_void;
```

### lua_upvaluejoin

Seen in: ldblib.rs


```rust
pub fn lua_upvaluejoin(
        L: *mut lua_State,
        fidx1: ::core::ffi::c_int,
        n1: ::core::ffi::c_int,
        fidx2: ::core::ffi::c_int,
        n2: ::core::ffi::c_int,
    );
```

### lua_version

Seen in: lauxlib.rs, lstate.rs


```rust
pub fn lua_version(L: *mut lua_State) -> *const lua_Number;
```

### lua_xmove

Seen in: ldblib.rs


```rust
pub fn lua_xmove(from: *mut lua_State, to: *mut lua_State, n: ::core::ffi::c_int);
```

### luaopen_base

Seen in: linit.rs


```rust
pub fn luaopen_base(L: *mut lua_State) -> ::core::ffi::c_int;
```

### luaopen_bit32

Seen in: linit.rs


```rust
pub fn luaopen_bit32(L: *mut lua_State) -> ::core::ffi::c_int;
```

### luaopen_fulldebug

Seen in: linit.rs


```rust
pub fn luaopen_fulldebug(L: *mut lua_State) -> ::core::ffi::c_int;
```

### luaopen_math

Seen in: linit.rs


```rust
pub fn luaopen_math(L: *mut lua_State) -> ::core::ffi::c_int;
```

### luaopen_partialdebug

Seen in: linit.rs


```rust
pub fn luaopen_partialdebug(L: *mut lua_State) -> ::core::ffi::c_int;
```

### luaopen_string

Seen in: linit.rs


```rust
pub fn luaopen_string(L: *mut lua_State) -> ::core::ffi::c_int;
```

### luaopen_table

Seen in: linit.rs


```rust
pub fn luaopen_table(L: *mut lua_State) -> ::core::ffi::c_int;
```

## ffi::lua_core (136)

### custom_pow

Seen in: lobject.rs, lvm.rs


```rust
pub fn custom_pow(a: ::core::ffi::c_double, b: ::core::ffi::c_double) -> ::core::ffi::c_double;
```

### luaC_barrier_

Seen in: lapi.rs, lcode.rs, ldo.rs, lparser.rs, lvm.rs


```rust
pub fn luaC_barrier_(L: *mut lua_State, o: *mut GCObject, v: *mut GCObject);
```

### luaC_barrierback_

Seen in: lapi.rs, ltable.rs, lvm.rs


```rust
pub fn luaC_barrierback_(L: *mut lua_State, o: *mut GCObject);
```

### luaC_barrierproto_

Seen in: lvm.rs


```rust
pub fn luaC_barrierproto_(L: *mut lua_State, p: *mut Proto, c: *mut Closure);
```

### luaC_changemode

Seen in: lapi.rs


```rust
pub fn luaC_changemode(L: *mut lua_State, mode: ::core::ffi::c_int);
```

### luaC_checkfinalizer

Seen in: lapi.rs


```rust
pub fn luaC_checkfinalizer(L: *mut lua_State, o: *mut GCObject, mt: *mut Table);
```

### luaC_checkupvalcolor

Seen in: lfunc.rs


```rust
pub fn luaC_checkupvalcolor(g: *mut global_State, uv: *mut UpVal);
```

### luaC_forcestep

Seen in: lapi.rs


```rust
pub fn luaC_forcestep(L: *mut lua_State);
```

### luaC_freeallobjects

Seen in: lstate.rs


```rust
pub fn luaC_freeallobjects(L: *mut lua_State);
```

### luaC_fullgc

Seen in: lapi.rs, lmem.rs


```rust
pub fn luaC_fullgc(L: *mut lua_State, isemergency: ::core::ffi::c_int);
```

### luaC_newobj

Seen in: lfunc.rs, lstate.rs, lstring.rs, ltable.rs


```rust
pub fn luaC_newobj(
        L: *mut lua_State,
        tt: ::core::ffi::c_int,
        sz: size_t,
        list: *mut *mut GCObject,
        offset: ::core::ffi::c_int,
    ) -> *mut GCObject;
```

### luaC_runtilstate

Seen in: lstring.rs


```rust
pub fn luaC_runtilstate(L: *mut lua_State, statesmask: ::core::ffi::c_int);
```

### luaC_step

Seen in: lapi.rs, ldo.rs, llex.rs, lparser.rs, lstate.rs, lvm.rs


```rust
pub fn luaC_step(L: *mut lua_State);
```

### luaD_call

Seen in: lapi.rs, ldebug.rs, lgc.rs, lvm.rs


```rust
pub fn luaD_call(
        L: *mut lua_State,
        func: StkId,
        nResults: ::core::ffi::c_int,
        allowyield: ::core::ffi::c_int,
    );
```

### luaD_growstack

Seen in: lapi.rs, lcode.rs, ldebug.rs, lobject.rs, lparser.rs, lundump.rs, lvm.rs


```rust
pub fn luaD_growstack(L: *mut lua_State, n: ::core::ffi::c_int);
```

### luaD_hook

Seen in: lvm.rs


```rust
pub fn luaD_hook(L: *mut lua_State, event: ::core::ffi::c_int, line: ::core::ffi::c_int);
```

### luaD_pcall

Seen in: lapi.rs, lgc.rs


```rust
pub fn luaD_pcall(
        L: *mut lua_State,
        func: Pfunc,
        u: *mut ::core::ffi::c_void,
        oldtop: ptrdiff_t,
        ef: ptrdiff_t,
    ) -> ::core::ffi::c_int;
```

### luaD_poscall

Seen in: lvm.rs


```rust
pub fn luaD_poscall(L: *mut lua_State, firstResult: StkId) -> ::core::ffi::c_int;
```

### luaD_precall

Seen in: lvm.rs


```rust
pub fn luaD_precall(
        L: *mut lua_State,
        func: StkId,
        nresults: ::core::ffi::c_int,
    ) -> ::core::ffi::c_int;
```

### luaD_protectedparser

Seen in: lapi.rs


```rust
pub fn luaD_protectedparser(
        L: *mut lua_State,
        z: *mut ZIO,
        name: *const ::core::ffi::c_char,
        mode: *const ::core::ffi::c_char,
    ) -> ::core::ffi::c_int;
```

### luaD_rawrunprotected

Seen in: lapi.rs, lstate.rs


```rust
pub fn luaD_rawrunprotected(
        L: *mut lua_State,
        f: Pfunc,
        ud: *mut ::core::ffi::c_void,
    ) -> ::core::ffi::c_int;
```

### luaD_shrinkstack

Seen in: lgc.rs


```rust
pub fn luaD_shrinkstack(L: *mut lua_State);
```

### luaD_throw

Seen in: ldebug.rs, lgc.rs, llex.rs, lmem.rs, lundump.rs, lvm.rs


```rust
pub fn luaD_throw(L: *mut lua_State, errcode: ::core::ffi::c_int) -> !;
```

### luaE_extendCI

Seen in: ldo.rs


```rust
pub fn luaE_extendCI(L: *mut lua_State) -> *mut CallInfo;
```

### luaE_freeCI

Seen in: lgc.rs


```rust
pub fn luaE_freeCI(L: *mut lua_State);
```

### luaE_freethread

Seen in: lgc.rs


```rust
pub fn luaE_freethread(L: *mut lua_State, L1: *mut lua_State);
```

### luaE_setdebt

Seen in: lapi.rs, lgc.rs


```rust
pub fn luaE_setdebt(g: *mut global_State, debt: l_mem);
```

### luaF_close

Seen in: ldo.rs, lstate.rs, lvm.rs


```rust
pub fn luaF_close(L: *mut lua_State, level: StkId);
```

### luaF_findupval

Seen in: lvm.rs


```rust
pub fn luaF_findupval(L: *mut lua_State, level: StkId) -> *mut UpVal;
```

### luaF_freeproto

Seen in: lgc.rs


```rust
pub fn luaF_freeproto(L: *mut lua_State, f: *mut Proto);
```

### luaF_freeupval

Seen in: lgc.rs


```rust
pub fn luaF_freeupval(L: *mut lua_State, uv: *mut UpVal);
```

### luaF_getlocalname

Seen in: ldebug.rs


```rust
pub fn luaF_getlocalname(
        func: *const Proto,
        local_number: ::core::ffi::c_int,
        pc: ::core::ffi::c_int,
    ) -> *const ::core::ffi::c_char;
```

### luaF_hasopenupval_at_or_above

Seen in: ldo.rs


```rust
pub fn luaF_hasopenupval_at_or_above(L: *mut lua_State, level: StkId) -> ::core::ffi::c_int;
```

### luaF_newCclosure

Seen in: lapi.rs


```rust
pub fn luaF_newCclosure(L: *mut lua_State, nelems: ::core::ffi::c_int) -> *mut Closure;
```

### luaF_newLclosure

Seen in: lparser.rs, lundump.rs, lvm.rs


```rust
pub fn luaF_newLclosure(L: *mut lua_State, nelems: ::core::ffi::c_int) -> *mut Closure;
```

### luaF_newproto

Seen in: lparser.rs, lundump.rs


```rust
pub fn luaF_newproto(L: *mut lua_State) -> *mut Proto;
```

### luaF_newupval

Seen in: ldo.rs


```rust
pub fn luaF_newupval(L: *mut lua_State) -> *mut UpVal;
```

### luaG_aritherror

Seen in: lvm.rs


```rust
pub fn luaG_aritherror(L: *mut lua_State, p1: *const TValue, p2: *const TValue) -> !;
```

### luaG_concaterror

Seen in: lvm.rs


```rust
pub fn luaG_concaterror(L: *mut lua_State, p1: StkId, p2: StkId) -> !;
```

### luaG_errormsg

Seen in: lapi.rs


```rust
pub fn luaG_errormsg(L: *mut lua_State) -> !;
```

### luaG_ordererror

Seen in: lvm.rs


```rust
pub fn luaG_ordererror(L: *mut lua_State, p1: *const TValue, p2: *const TValue) -> !;
```

### luaG_typeerror

Seen in: ldo.rs, lvm.rs


```rust
pub fn luaG_typeerror(L: *mut lua_State, o: *const TValue, opname: *const ::core::ffi::c_char)
        -> !;
```

### luaH_free

Seen in: lgc.rs


```rust
pub fn luaH_free(L: *mut lua_State, t: *mut Table);
```

### luaH_get

Seen in: lapi.rs, lvm.rs


```rust
pub fn luaH_get(L: *mut lua_State, t: *mut Table, key: *const TValue) -> *const TValue;
```

### luaH_getint

Seen in: lapi.rs


```rust
pub fn luaH_getint(L: *mut lua_State, t: *mut Table, key: ::core::ffi::c_int) -> *const TValue;
```

### luaH_getn

Seen in: lapi.rs, lvm.rs


```rust
pub fn luaH_getn(t: *mut Table) -> ::core::ffi::c_int;
```

### luaH_getstr

Seen in: ltm.rs


```rust
pub fn luaH_getstr(t: *mut Table, key: *mut TString) -> *const TValue;
```

### luaH_new

Seen in: lapi.rs, ldebug.rs, lparser.rs, lstate.rs, lvm.rs


```rust
pub fn luaH_new(L: *mut lua_State) -> *mut Table;
```

### luaH_newkey

Seen in: lvm.rs


```rust
pub fn luaH_newkey(L: *mut lua_State, t: *mut Table, key: *const TValue) -> *mut TValue;
```

### luaH_next

Seen in: lapi.rs


```rust
pub fn luaH_next(L: *mut lua_State, t: *mut Table, key: StkId) -> ::core::ffi::c_int;
```

### luaH_resize

Seen in: lapi.rs, lstate.rs, lvm.rs


```rust
pub fn luaH_resize(
        L: *mut lua_State,
        t: *mut Table,
        nasize: ::core::ffi::c_int,
        nhsize: ::core::ffi::c_int,
    );
```

### luaH_set

Seen in: lapi.rs, lcode.rs, llex.rs


```rust
pub fn luaH_set(L: *mut lua_State, t: *mut Table, key: *const TValue) -> *mut TValue;
```

### luaH_setint

Seen in: lapi.rs, ldebug.rs, lstate.rs


```rust
pub fn luaH_setint(L: *mut lua_State, t: *mut Table, key: ::core::ffi::c_int, value: *mut TValue);
```

### luaH_setlist

Seen in: lvm.rs


```rust
pub fn luaH_setlist(
        L: *mut lua_State,
        t: *mut Table,
        firstkey: ::core::ffi::c_uint,
        firstval: StkId,
        count: ::core::ffi::c_uint,
    );
```

### luaH_size

Seen in: lapi.rs


```rust
pub fn luaH_size(t: *mut Table, fuzzy: ::core::ffi::c_int) -> ::core::ffi::c_int;
```

### luaK_checkstack

Seen in: lparser.rs


```rust
pub fn luaK_checkstack(fs: *mut FuncState, n: ::core::ffi::c_int);
```

### luaK_codeABC

Seen in: lparser.rs


```rust
pub fn luaK_codeABC(
        fs: *mut FuncState,
        o: OpCode,
        A: ::core::ffi::c_int,
        B: ::core::ffi::c_int,
        C: ::core::ffi::c_int,
    ) -> ::core::ffi::c_int;
```

### luaK_codeABx

Seen in: lparser.rs


```rust
pub fn luaK_codeABx(
        fs: *mut FuncState,
        o: OpCode,
        A: ::core::ffi::c_int,
        Bx: ::core::ffi::c_uint,
    ) -> ::core::ffi::c_int;
```

### luaK_codek

Seen in: lparser.rs


```rust
pub fn luaK_codek(
        fs: *mut FuncState,
        reg: ::core::ffi::c_int,
        k: ::core::ffi::c_int,
    ) -> ::core::ffi::c_int;
```

### luaK_concat

Seen in: lparser.rs


```rust
pub fn luaK_concat(fs: *mut FuncState, l1: *mut ::core::ffi::c_int, l2: ::core::ffi::c_int);
```

### luaK_dischargevars

Seen in: lparser.rs


```rust
pub fn luaK_dischargevars(fs: *mut FuncState, e: *mut expdesc);
```

### luaK_exp2RK

Seen in: lparser.rs


```rust
pub fn luaK_exp2RK(fs: *mut FuncState, e: *mut expdesc) -> ::core::ffi::c_int;
```

### luaK_exp2anyreg

Seen in: lparser.rs


```rust
pub fn luaK_exp2anyreg(fs: *mut FuncState, e: *mut expdesc) -> ::core::ffi::c_int;
```

### luaK_exp2anyregup

Seen in: lparser.rs


```rust
pub fn luaK_exp2anyregup(fs: *mut FuncState, e: *mut expdesc);
```

### luaK_exp2nextreg

Seen in: lparser.rs


```rust
pub fn luaK_exp2nextreg(fs: *mut FuncState, e: *mut expdesc);
```

### luaK_exp2val

Seen in: lparser.rs


```rust
pub fn luaK_exp2val(fs: *mut FuncState, e: *mut expdesc);
```

### luaK_fixline

Seen in: lparser.rs


```rust
pub fn luaK_fixline(fs: *mut FuncState, line: ::core::ffi::c_int);
```

### luaK_getlabel

Seen in: lparser.rs


```rust
pub fn luaK_getlabel(fs: *mut FuncState) -> ::core::ffi::c_int;
```

### luaK_goiffalse

Seen in: lparser.rs


```rust
pub fn luaK_goiffalse(fs: *mut FuncState, e: *mut expdesc);
```

### luaK_goiftrue

Seen in: lparser.rs


```rust
pub fn luaK_goiftrue(fs: *mut FuncState, e: *mut expdesc);
```

### luaK_indexed

Seen in: lparser.rs


```rust
pub fn luaK_indexed(fs: *mut FuncState, t: *mut expdesc, k: *mut expdesc);
```

### luaK_infix

Seen in: lparser.rs


```rust
pub fn luaK_infix(fs: *mut FuncState, op: BinOpr, v: *mut expdesc);
```

### luaK_jump

Seen in: lparser.rs


```rust
pub fn luaK_jump(fs: *mut FuncState) -> ::core::ffi::c_int;
```

### luaK_nil

Seen in: lparser.rs


```rust
pub fn luaK_nil(fs: *mut FuncState, from: ::core::ffi::c_int, n: ::core::ffi::c_int);
```

### luaK_numberK

Seen in: lparser.rs


```rust
pub fn luaK_numberK(fs: *mut FuncState, r: lua_Number) -> ::core::ffi::c_int;
```

### luaK_patchclose

Seen in: lparser.rs


```rust
pub fn luaK_patchclose(fs: *mut FuncState, list: ::core::ffi::c_int, level: ::core::ffi::c_int);
```

### luaK_patchlist

Seen in: lparser.rs


```rust
pub fn luaK_patchlist(fs: *mut FuncState, list: ::core::ffi::c_int, target: ::core::ffi::c_int);
```

### luaK_patchtohere

Seen in: lparser.rs


```rust
pub fn luaK_patchtohere(fs: *mut FuncState, list: ::core::ffi::c_int);
```

### luaK_posfix

Seen in: lparser.rs


```rust
pub fn luaK_posfix(
        fs: *mut FuncState,
        op: BinOpr,
        v1: *mut expdesc,
        v2: *mut expdesc,
        line: ::core::ffi::c_int,
    );
```

### luaK_prefix

Seen in: lparser.rs


```rust
pub fn luaK_prefix(fs: *mut FuncState, op: UnOpr, v: *mut expdesc, line: ::core::ffi::c_int);
```

### luaK_reserveregs

Seen in: lparser.rs


```rust
pub fn luaK_reserveregs(fs: *mut FuncState, n: ::core::ffi::c_int);
```

### luaK_ret

Seen in: lparser.rs


```rust
pub fn luaK_ret(fs: *mut FuncState, first: ::core::ffi::c_int, nret: ::core::ffi::c_int);
```

### luaK_self

Seen in: lparser.rs


```rust
pub fn luaK_self(fs: *mut FuncState, e: *mut expdesc, key: *mut expdesc);
```

### luaK_setlist

Seen in: lparser.rs


```rust
pub fn luaK_setlist(
        fs: *mut FuncState,
        base: ::core::ffi::c_int,
        nelems: ::core::ffi::c_int,
        tostore: ::core::ffi::c_int,
    );
```

### luaK_setoneret

Seen in: lparser.rs


```rust
pub fn luaK_setoneret(fs: *mut FuncState, e: *mut expdesc);
```

### luaK_setreturns

Seen in: lparser.rs


```rust
pub fn luaK_setreturns(fs: *mut FuncState, e: *mut expdesc, nresults: ::core::ffi::c_int);
```

### luaK_storevar

Seen in: lparser.rs


```rust
pub fn luaK_storevar(fs: *mut FuncState, var: *mut expdesc, e: *mut expdesc);
```

### luaK_stringK

Seen in: lparser.rs


```rust
pub fn luaK_stringK(fs: *mut FuncState, s: *mut TString) -> ::core::ffi::c_int;
```

### luaM_growaux_

Seen in: lcode.rs, lparser.rs


```rust
pub fn luaM_growaux_(
        L: *mut lua_State,
        block: *mut ::core::ffi::c_void,
        size: *mut ::core::ffi::c_int,
        size_elem: size_t,
        limit: ::core::ffi::c_int,
        what: *const ::core::ffi::c_char,
    ) -> *mut ::core::ffi::c_void;
```

### luaM_realloc_

Seen in: ldo.rs, lfunc.rs, lgc.rs, llex.rs, lparser.rs, lstate.rs, lstring.rs, ltable.rs, lundump.rs, lzio.rs


```rust
pub fn luaM_realloc_(
        L: *mut lua_State,
        block: *mut ::core::ffi::c_void,
        oldsize: size_t,
        size: size_t,
    ) -> *mut ::core::ffi::c_void;
```

### luaM_toobig

Seen in: ldo.rs, lfunc.rs, lgc.rs, llex.rs, lparser.rs, lstate.rs, lstring.rs, ltable.rs, lundump.rs, lzio.rs


```rust
pub fn luaM_toobig(L: *mut lua_State) -> !;
```

### luaO_arith

Seen in: lapi.rs, lcode.rs, lvm.rs


```rust
pub fn luaO_arith(op: ::core::ffi::c_int, v1: lua_Number, v2: lua_Number) -> lua_Number;
```

### luaO_ceillog2

Seen in: ltable.rs


```rust
pub fn luaO_ceillog2(x: ::core::ffi::c_uint) -> ::core::ffi::c_int;
```

### luaO_chunkid

Seen in: ldebug.rs, llex.rs


```rust
pub fn luaO_chunkid(out: *mut ::core::ffi::c_char, source: *const ::core::ffi::c_char, len: size_t);
```

### luaO_fb2int

Seen in: lvm.rs


```rust
pub fn luaO_fb2int(x: ::core::ffi::c_int) -> ::core::ffi::c_int;
```

### luaO_hexavalue

Seen in: llex.rs


```rust
pub fn luaO_hexavalue(c: ::core::ffi::c_int) -> ::core::ffi::c_int;
```

### luaO_int2fb

Seen in: lparser.rs


```rust
pub fn luaO_int2fb(x: ::core::ffi::c_uint) -> ::core::ffi::c_int;
```

### luaO_str2d

Seen in: llex.rs, lvm.rs


```rust
pub fn luaO_str2d(
        s: *const ::core::ffi::c_char,
        len: size_t,
        result: *mut lua_Number,
    ) -> ::core::ffi::c_int;
```

### luaS_eqlngstr

Seen in: lvm.rs


```rust
pub fn luaS_eqlngstr(a: *mut TString, b: *mut TString) -> ::core::ffi::c_int;
```

### luaS_eqstr

Seen in: lparser.rs


```rust
pub fn luaS_eqstr(a: *mut TString, b: *mut TString) -> ::core::ffi::c_int;
```

### luaS_hash

Seen in: lstate.rs, ltable.rs


```rust
pub fn luaS_hash(
        str: *const ::core::ffi::c_char,
        l: size_t,
        seed: ::core::ffi::c_uint,
    ) -> ::core::ffi::c_uint;
```

### luaS_new

Seen in: lapi.rs, llex.rs, lparser.rs, ltm.rs


```rust
pub fn luaS_new(L: *mut lua_State, str: *const ::core::ffi::c_char) -> *mut TString;
```

### luaS_newlstr

Seen in: lapi.rs, lcode.rs, ldo.rs, llex.rs, lobject.rs, lstate.rs, lundump.rs, lvm.rs


```rust
pub fn luaS_newlstr(L: *mut lua_State, str: *const ::core::ffi::c_char, l: size_t) -> *mut TString;
```

### luaS_newudata

Seen in: lapi.rs


```rust
pub fn luaS_newudata(L: *mut lua_State, s: size_t, e: *mut Table) -> *mut Udata;
```

### luaS_resize

Seen in: lgc.rs, lstate.rs


```rust
pub fn luaS_resize(L: *mut lua_State, newsize: ::core::ffi::c_int);
```

### luaT_gettm

Seen in: lgc.rs, lvm.rs


```rust
pub fn luaT_gettm(events: *mut Table, event: TMS, ename: *mut TString) -> *const TValue;
```

### luaT_gettmbyobj

Seen in: ldo.rs, lgc.rs, lvm.rs


```rust
pub fn luaT_gettmbyobj(L: *mut lua_State, o: *const TValue, event: TMS) -> *const TValue;
```

### luaT_init

Seen in: lstate.rs


```rust
pub fn luaT_init(L: *mut lua_State);
```

### luaU_dump

Seen in: lapi.rs


```rust
pub fn luaU_dump(
        L: *mut lua_State,
        f: *const Proto,
        w: lua_Writer,
        data: *mut ::core::ffi::c_void,
        strip: ::core::ffi::c_int,
    ) -> ::core::ffi::c_int;
```

### luaU_header

Seen in: ldump.rs


```rust
pub fn luaU_header(h: *mut lu_byte);
```

### luaU_undump

Seen in: ldo.rs


```rust
pub fn luaU_undump(
        L: *mut lua_State,
        Z: *mut ZIO,
        buff: *mut Mbuffer,
        name: *const ::core::ffi::c_char,
    ) -> *mut Closure;
```

### luaV_arith

Seen in: lapi.rs


```rust
pub fn luaV_arith(L: *mut lua_State, ra: StkId, rb: *const TValue, rc: *const TValue, op: TMS);
```

### luaV_concat

Seen in: lapi.rs, lobject.rs


```rust
pub fn luaV_concat(L: *mut lua_State, total: ::core::ffi::c_int);
```

### luaV_equalobj_

Seen in: lapi.rs, lcode.rs, ltable.rs


```rust
pub fn luaV_equalobj_(
        L: *mut lua_State,
        t1: *const TValue,
        t2: *const TValue,
    ) -> ::core::ffi::c_int;
```

### luaV_execute

Seen in: ldo.rs


```rust
pub fn luaV_execute(L: *mut lua_State);
```

### luaV_gettable

Seen in: lapi.rs


```rust
pub fn luaV_gettable(L: *mut lua_State, t: *const TValue, key: *mut TValue, val: StkId);
```

### luaV_lessequal

Seen in: lapi.rs


```rust
pub fn luaV_lessequal(L: *mut lua_State, l: *const TValue, r: *const TValue) -> ::core::ffi::c_int;
```

### luaV_lessthan

Seen in: lapi.rs


```rust
pub fn luaV_lessthan(L: *mut lua_State, l: *const TValue, r: *const TValue) -> ::core::ffi::c_int;
```

### luaV_objlen

Seen in: lapi.rs


```rust
pub fn luaV_objlen(L: *mut lua_State, ra: StkId, rb: *const TValue);
```

### luaV_settable

Seen in: lapi.rs


```rust
pub fn luaV_settable(L: *mut lua_State, t: *const TValue, key: *mut TValue, val: StkId);
```

### luaV_tonumber

Seen in: lapi.rs, ldebug.rs


```rust
pub fn luaV_tonumber(obj: *const TValue, n: *mut TValue) -> *const TValue;
```

### luaV_tostring

Seen in: lapi.rs


```rust
pub fn luaV_tostring(L: *mut lua_State, obj: StkId) -> ::core::ffi::c_int;
```

### luaX_init

Seen in: lstate.rs


```rust
pub fn luaX_init(L: *mut lua_State);
```

### luaX_lookahead

Seen in: lparser.rs


```rust
pub fn luaX_lookahead(ls: *mut LexState) -> ::core::ffi::c_int;
```

### luaX_newstring

Seen in: lparser.rs


```rust
pub fn luaX_newstring(
        ls: *mut LexState,
        str: *const ::core::ffi::c_char,
        l: size_t,
    ) -> *mut TString;
```

### luaX_next

Seen in: lparser.rs


```rust
pub fn luaX_next(ls: *mut LexState);
```

### luaX_setinput

Seen in: lparser.rs


```rust
pub fn luaX_setinput(
        L: *mut lua_State,
        ls: *mut LexState,
        z: *mut ZIO,
        source: *mut TString,
        firstchar: ::core::ffi::c_int,
    );
```

### luaX_syntaxerror

Seen in: lcode.rs, lparser.rs


```rust
pub fn luaX_syntaxerror(ls: *mut LexState, s: *const ::core::ffi::c_char) -> !;
```

### luaX_token2str

Seen in: lparser.rs


```rust
pub fn luaX_token2str(ls: *mut LexState, token: ::core::ffi::c_int) -> *const ::core::ffi::c_char;
```

### luaY_parser

Seen in: ldo.rs


```rust
pub fn luaY_parser(
        L: *mut lua_State,
        z: *mut ZIO,
        buff: *mut Mbuffer,
        dyd: *mut Dyndata,
        name: *const ::core::ffi::c_char,
        firstchar: ::core::ffi::c_int,
    ) -> *mut Closure;
```

### luaZ_fill

Seen in: ldo.rs, llex.rs


```rust
pub fn luaZ_fill(z: *mut ZIO) -> ::core::ffi::c_int;
```

### luaZ_init

Seen in: lapi.rs


```rust
pub fn luaZ_init(
        L: *mut lua_State,
        z: *mut ZIO,
        reader: lua_Reader,
        data: *mut ::core::ffi::c_void,
    );
```

### luaZ_openspace

Seen in: lundump.rs, lvm.rs


```rust
pub fn luaZ_openspace(L: *mut lua_State, buff: *mut Mbuffer, n: size_t)
        -> *mut ::core::ffi::c_char;
```

### luaZ_read

Seen in: lundump.rs


```rust
pub fn luaZ_read(z: *mut ZIO, b: *mut ::core::ffi::c_void, n: size_t) -> size_t;
```

### lua_linkgcobject

Seen in: lfunc.rs, lgc.rs, lstring.rs


```rust
pub fn lua_linkgcobject(list: *mut *mut GCObject, item: *mut GCObject);
```

### lua_unlinkgcobject

Seen in: lfunc.rs, lgc.rs


```rust
pub fn lua_unlinkgcobject(list: *mut *mut GCObject, item: *mut GCObject);
```

## ffi::lua_statics (4)

### luaO_nilobject_

Seen in: lapi.rs, lstate.rs, ltable.rs, ltm.rs, lvm.rs


```rust
pub static luaO_nilobject_: TValue;
```

### luaP_opmodes

Seen in: lcode.rs, ldebug.rs, lvm.rs


```rust
pub static luaP_opmodes: [lu_byte; 40];
```

### luaT_typenames_

Seen in: lapi.rs, ldebug.rs


```rust
pub static luaT_typenames_: [*const ::core::ffi::c_char; 12];
```

### luai_ctype_

Seen in: llex.rs, lobject.rs


```rust
pub static luai_ctype_: [lu_byte; 257];
```
