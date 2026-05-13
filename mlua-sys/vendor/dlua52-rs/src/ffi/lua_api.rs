use crate::lauxlib::{luaL_Buffer, luaL_Reg};
use crate::ldo::*;
use crate::lua_types::{lua_Integer, lua_Unsigned, lua_Writer};

extern "C" {
    pub fn luaL_addlstring(B: *mut luaL_Buffer, s: *const ::core::ffi::c_char, l: size_t);
    pub fn luaL_addstring(B: *mut luaL_Buffer, s: *const ::core::ffi::c_char);
    pub fn luaL_addvalue(B: *mut luaL_Buffer);
    pub fn luaL_argerror(
        L: *mut lua_State,
        numarg: ::core::ffi::c_int,
        extramsg: *const ::core::ffi::c_char,
    ) -> ::core::ffi::c_int;
    pub fn luaL_buffinit(L: *mut lua_State, B: *mut luaL_Buffer);
    pub fn luaL_buffinitsize(L: *mut lua_State, B: *mut luaL_Buffer, sz: size_t) -> *mut ::core::ffi::c_char;
    pub fn luaL_checkany(L: *mut lua_State, narg: ::core::ffi::c_int);
    pub fn luaL_checkinteger(L: *mut lua_State, numArg: ::core::ffi::c_int) -> lua_Integer;
    pub fn luaL_checklstring(
        L: *mut lua_State,
        numArg: ::core::ffi::c_int,
        l: *mut size_t,
    ) -> *const ::core::ffi::c_char;
    pub fn luaL_checknumber(L: *mut lua_State, numArg: ::core::ffi::c_int) -> lua_Number;
    pub fn luaL_checkoption(
        L: *mut lua_State,
        narg: ::core::ffi::c_int,
        def: *const ::core::ffi::c_char,
        lst: *const *const ::core::ffi::c_char,
    ) -> ::core::ffi::c_int;
    pub fn luaL_checkstack(L: *mut lua_State, sz: ::core::ffi::c_int, msg: *const ::core::ffi::c_char);
    pub fn luaL_checktype(L: *mut lua_State, narg: ::core::ffi::c_int, t: ::core::ffi::c_int);
    pub fn luaL_checkunsigned(L: *mut lua_State, numArg: ::core::ffi::c_int) -> lua_Unsigned;
    pub fn luaL_getmetafield(
        L: *mut lua_State,
        obj: ::core::ffi::c_int,
        e: *const ::core::ffi::c_char,
    ) -> ::core::ffi::c_int;
    pub fn luaL_getsubtable(
        L: *mut lua_State,
        idx: ::core::ffi::c_int,
        fname: *const ::core::ffi::c_char,
    ) -> ::core::ffi::c_int;
    pub fn luaL_len(L: *mut lua_State, idx: ::core::ffi::c_int) -> ::core::ffi::c_int;
    pub fn luaL_loadbufferx(
        L: *mut lua_State,
        buff: *const ::core::ffi::c_char,
        sz: size_t,
        name: *const ::core::ffi::c_char,
        mode: *const ::core::ffi::c_char,
    ) -> ::core::ffi::c_int;
    pub fn luaL_optinteger(L: *mut lua_State, nArg: ::core::ffi::c_int, def: lua_Integer) -> lua_Integer;
    pub fn luaL_optlstring(
        L: *mut lua_State,
        numArg: ::core::ffi::c_int,
        def: *const ::core::ffi::c_char,
        l: *mut size_t,
    ) -> *const ::core::ffi::c_char;
    pub fn luaL_prepbuffsize(B: *mut luaL_Buffer, sz: size_t) -> *mut ::core::ffi::c_char;
    pub fn luaL_pushresult(B: *mut luaL_Buffer);
    pub fn luaL_pushresultsize(B: *mut luaL_Buffer, sz: size_t);
    pub fn luaL_requiref(
        L: *mut lua_State,
        modname: *const ::core::ffi::c_char,
        openf: lua_CFunction,
        glb: ::core::ffi::c_int,
    );
    pub fn luaL_setfuncs(L: *mut lua_State, l: *const luaL_Reg, nup: ::core::ffi::c_int);
    pub fn luaL_tolstring(
        L: *mut lua_State,
        idx: ::core::ffi::c_int,
        len: *mut size_t,
    ) -> *const ::core::ffi::c_char;
    pub fn luaL_traceback(
        L: *mut lua_State,
        L1: *mut lua_State,
        msg: *const ::core::ffi::c_char,
        level: ::core::ffi::c_int,
        stopat: *const CallInfo,
    );
    pub fn luaL_where(L: *mut lua_State, lvl: ::core::ffi::c_int);
    pub fn lua_absindex(L: *mut lua_State, idx: ::core::ffi::c_int) -> ::core::ffi::c_int;
    pub fn lua_atpanic(L: *mut lua_State, panicf: lua_CFunction) -> lua_CFunction;
    pub fn lua_callk(
        L: *mut lua_State,
        nargs: ::core::ffi::c_int,
        nresults: ::core::ffi::c_int,
        ctx: ::core::ffi::c_int,
        k: lua_CFunction,
    );
    pub fn lua_checkstack(L: *mut lua_State, sz: ::core::ffi::c_int) -> ::core::ffi::c_int;
    pub fn lua_compare(
        L: *mut lua_State,
        idx1: ::core::ffi::c_int,
        idx2: ::core::ffi::c_int,
        op: ::core::ffi::c_int,
    ) -> ::core::ffi::c_int;
    pub fn lua_concat(L: *mut lua_State, n: ::core::ffi::c_int);
    pub fn lua_copy(L: *mut lua_State, fromidx: ::core::ffi::c_int, toidx: ::core::ffi::c_int);
    pub fn lua_createtable(L: *mut lua_State, narr: ::core::ffi::c_int, nrec: ::core::ffi::c_int);
    pub fn lua_dump(
        L: *mut lua_State,
        writer_0: lua_Writer,
        data: *mut ::core::ffi::c_void,
    ) -> ::core::ffi::c_int;
    pub fn lua_error(L: *mut lua_State) -> ::core::ffi::c_int;
    pub fn lua_gc(
        L: *mut lua_State,
        what: ::core::ffi::c_int,
        data: ::core::ffi::c_int,
    ) -> ::core::ffi::c_int;
    pub fn lua_getctx(L: *mut lua_State, ctx: *mut ::core::ffi::c_int) -> ::core::ffi::c_int;
    pub fn lua_getfield(L: *mut lua_State, idx: ::core::ffi::c_int, k: *const ::core::ffi::c_char);
    pub fn lua_getglobal(L: *mut lua_State, var: *const ::core::ffi::c_char);
    pub fn lua_gethook(L: *mut lua_State) -> lua_Hook;
    pub fn lua_gethookcount(L: *mut lua_State) -> ::core::ffi::c_int;
    pub fn lua_gethookmask(L: *mut lua_State) -> ::core::ffi::c_int;
    pub fn lua_getinfo(
        L: *mut lua_State,
        what: *const ::core::ffi::c_char,
        ar: *mut lua_Debug,
    ) -> ::core::ffi::c_int;
    pub fn lua_getlocal(
        L: *mut lua_State,
        ar: *const lua_Debug,
        n: ::core::ffi::c_int,
    ) -> *const ::core::ffi::c_char;
    pub fn lua_getmetatable(L: *mut lua_State, objindex: ::core::ffi::c_int) -> ::core::ffi::c_int;
    pub fn lua_getstack(
        L: *mut lua_State,
        level: ::core::ffi::c_int,
        ar: *mut lua_Debug,
    ) -> ::core::ffi::c_int;
    pub fn lua_gettable(L: *mut lua_State, idx: ::core::ffi::c_int);
    pub fn lua_gettop(L: *mut lua_State) -> ::core::ffi::c_int;
    pub fn lua_getupvalue(
        L: *mut lua_State,
        funcindex: ::core::ffi::c_int,
        n: ::core::ffi::c_int,
    ) -> *const ::core::ffi::c_char;
    pub fn lua_getuservalue(L: *mut lua_State, idx: ::core::ffi::c_int);
    pub fn lua_insert(L: *mut lua_State, idx: ::core::ffi::c_int);
    pub fn lua_iscfunction(L: *mut lua_State, idx: ::core::ffi::c_int) -> ::core::ffi::c_int;
    pub fn lua_isnumberorstringconvertabletonumber(
        L: *mut lua_State,
        idx: ::core::ffi::c_int,
    ) -> ::core::ffi::c_int;
    pub fn lua_isstringornumberconvertabletostring(
        L: *mut lua_State,
        idx: ::core::ffi::c_int,
    ) -> ::core::ffi::c_int;
    pub fn lua_len(L: *mut lua_State, idx: ::core::ffi::c_int);
    pub fn lua_load(
        L: *mut lua_State,
        reader: lua_Reader,
        dt: *mut ::core::ffi::c_void,
        chunkname: *const ::core::ffi::c_char,
        mode: *const ::core::ffi::c_char,
    ) -> ::core::ffi::c_int;
    pub fn lua_newstate(f: lua_Alloc, ud: *mut ::core::ffi::c_void) -> *mut lua_State;
    pub fn lua_newuserdata(L: *mut lua_State, sz: size_t) -> *mut ::core::ffi::c_void;
    pub fn lua_next(L: *mut lua_State, idx: ::core::ffi::c_int) -> ::core::ffi::c_int;
    pub fn lua_pcallk(
        L: *mut lua_State,
        nargs: ::core::ffi::c_int,
        nresults: ::core::ffi::c_int,
        errfunc: ::core::ffi::c_int,
        ctx: ::core::ffi::c_int,
        k: lua_CFunction,
    ) -> ::core::ffi::c_int;
    pub fn lua_pushboolean(L: *mut lua_State, b: ::core::ffi::c_int);
    pub fn lua_pushcclosure(L: *mut lua_State, fn_0: lua_CFunction, n: ::core::ffi::c_int);
    pub fn lua_pushinteger(L: *mut lua_State, n: lua_Integer);
    pub fn lua_pushlightuserdata(L: *mut lua_State, p: *mut ::core::ffi::c_void);
    pub fn lua_pushlstring(
        L: *mut lua_State,
        s: *const ::core::ffi::c_char,
        l: size_t,
    ) -> *const ::core::ffi::c_char;
    pub fn lua_pushnil(L: *mut lua_State);
    pub fn lua_pushnumber(L: *mut lua_State, n: lua_Number);
    pub fn lua_pushstring(L: *mut lua_State, s: *const ::core::ffi::c_char) -> *const ::core::ffi::c_char;
    pub fn lua_pushthread(L: *mut lua_State) -> ::core::ffi::c_int;
    pub fn lua_pushunsigned(L: *mut lua_State, n: lua_Unsigned);
    pub fn lua_pushvalue(L: *mut lua_State, idx: ::core::ffi::c_int);
    pub fn lua_rawequal(
        L: *mut lua_State,
        idx1: ::core::ffi::c_int,
        idx2: ::core::ffi::c_int,
    ) -> ::core::ffi::c_int;
    pub fn lua_rawget(L: *mut lua_State, idx: ::core::ffi::c_int);
    pub fn lua_rawgeti(L: *mut lua_State, idx: ::core::ffi::c_int, n: ::core::ffi::c_int);
    pub fn lua_rawlen(L: *mut lua_State, idx: ::core::ffi::c_int) -> size_t;
    pub fn lua_rawset(L: *mut lua_State, idx: ::core::ffi::c_int);
    pub fn lua_rawseti(L: *mut lua_State, idx: ::core::ffi::c_int, n: ::core::ffi::c_int);
    pub fn lua_remove(L: *mut lua_State, idx: ::core::ffi::c_int);
    pub fn lua_replace(L: *mut lua_State, idx: ::core::ffi::c_int);
    pub fn lua_setfield(L: *mut lua_State, idx: ::core::ffi::c_int, k: *const ::core::ffi::c_char);
    pub fn lua_setglobal(L: *mut lua_State, var: *const ::core::ffi::c_char);
    pub fn lua_sethook(
        L: *mut lua_State,
        func: lua_Hook,
        mask: ::core::ffi::c_int,
        count: ::core::ffi::c_int,
    ) -> ::core::ffi::c_int;
    pub fn lua_setlocal(
        L: *mut lua_State,
        ar: *const lua_Debug,
        n: ::core::ffi::c_int,
    ) -> *const ::core::ffi::c_char;
    pub fn lua_setmetatable(L: *mut lua_State, objindex: ::core::ffi::c_int) -> ::core::ffi::c_int;
    pub fn lua_settable(L: *mut lua_State, idx: ::core::ffi::c_int);
    pub fn lua_settop(L: *mut lua_State, idx: ::core::ffi::c_int);
    pub fn lua_setupvalue(
        L: *mut lua_State,
        funcindex: ::core::ffi::c_int,
        n: ::core::ffi::c_int,
    ) -> *const ::core::ffi::c_char;
    pub fn lua_setuservalue(L: *mut lua_State, idx: ::core::ffi::c_int);
    pub fn lua_toboolean(L: *mut lua_State, idx: ::core::ffi::c_int) -> ::core::ffi::c_int;
    pub fn lua_tointegerx(
        L: *mut lua_State,
        idx: ::core::ffi::c_int,
        isnum: *mut ::core::ffi::c_int,
    ) -> lua_Integer;
    pub fn lua_tolstring(
        L: *mut lua_State,
        idx: ::core::ffi::c_int,
        len: *mut size_t,
    ) -> *const ::core::ffi::c_char;
    pub fn lua_tonumberx(
        L: *mut lua_State,
        idx: ::core::ffi::c_int,
        isnum: *mut ::core::ffi::c_int,
    ) -> lua_Number;
    pub fn lua_tothread(L: *mut lua_State, idx: ::core::ffi::c_int) -> *mut lua_State;
    pub fn lua_tounsignedx(
        L: *mut lua_State,
        idx: ::core::ffi::c_int,
        isnum: *mut ::core::ffi::c_int,
    ) -> lua_Unsigned;
    pub fn lua_touserdata(L: *mut lua_State, idx: ::core::ffi::c_int) -> *mut ::core::ffi::c_void;
    pub fn lua_type(L: *mut lua_State, idx: ::core::ffi::c_int) -> ::core::ffi::c_int;
    pub fn lua_typename(L: *mut lua_State, tp: ::core::ffi::c_int) -> *const ::core::ffi::c_char;
    pub fn lua_upvalueid(
        L: *mut lua_State,
        fidx: ::core::ffi::c_int,
        n: ::core::ffi::c_int,
    ) -> *mut ::core::ffi::c_void;
    pub fn lua_upvaluejoin(
        L: *mut lua_State,
        fidx1: ::core::ffi::c_int,
        n1: ::core::ffi::c_int,
        fidx2: ::core::ffi::c_int,
        n2: ::core::ffi::c_int,
    );
    pub fn lua_version(L: *mut lua_State) -> *const lua_Number;
    pub fn lua_xmove(from: *mut lua_State, to: *mut lua_State, n: ::core::ffi::c_int);
    pub fn luaopen_base(L: *mut lua_State) -> ::core::ffi::c_int;
    pub fn luaopen_bit32(L: *mut lua_State) -> ::core::ffi::c_int;
    pub fn luaopen_fulldebug(L: *mut lua_State) -> ::core::ffi::c_int;
    pub fn luaopen_math(L: *mut lua_State) -> ::core::ffi::c_int;
    pub fn luaopen_partialdebug(L: *mut lua_State) -> ::core::ffi::c_int;
    pub fn luaopen_string(L: *mut lua_State) -> ::core::ffi::c_int;
    pub fn luaopen_table(L: *mut lua_State) -> ::core::ffi::c_int;
}
