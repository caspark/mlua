use crate::ldo::*;
use crate::lparser::{expdesc, BinOpr, Dyndata, FuncState, LexState, UnOpr};
use crate::lua_types::lua_Writer;

extern "C" {
    pub fn custom_pow(a: ::core::ffi::c_double, b: ::core::ffi::c_double) -> ::core::ffi::c_double;
    pub fn luaC_barrier_(L: *mut lua_State, o: *mut GCObject, v: *mut GCObject);
    pub fn luaC_barrierback_(L: *mut lua_State, o: *mut GCObject);
    pub fn luaC_barrierproto_(L: *mut lua_State, p: *mut Proto, c: *mut Closure);
    pub fn luaC_changemode(L: *mut lua_State, mode: ::core::ffi::c_int);
    pub fn luaC_checkfinalizer(L: *mut lua_State, o: *mut GCObject, mt: *mut Table);
    pub fn luaC_checkupvalcolor(g: *mut global_State, uv: *mut UpVal);
    pub fn luaC_forcestep(L: *mut lua_State);
    pub fn luaC_freeallobjects(L: *mut lua_State);
    pub fn luaC_fullgc(L: *mut lua_State, isemergency: ::core::ffi::c_int);
    pub fn luaC_newobj(
        L: *mut lua_State,
        tt: ::core::ffi::c_int,
        sz: size_t,
        list: *mut *mut GCObject,
        offset: ::core::ffi::c_int,
    ) -> *mut GCObject;
    pub fn luaC_runtilstate(L: *mut lua_State, statesmask: ::core::ffi::c_int);
    pub fn luaC_step(L: *mut lua_State);
    pub fn luaD_call(
        L: *mut lua_State,
        func: StkId,
        nResults: ::core::ffi::c_int,
        allowyield: ::core::ffi::c_int,
    );
    pub fn luaD_growstack(L: *mut lua_State, n: ::core::ffi::c_int);
    pub fn luaD_hook(L: *mut lua_State, event: ::core::ffi::c_int, line: ::core::ffi::c_int);
    pub fn luaD_pcall(
        L: *mut lua_State,
        func: Pfunc,
        u: *mut ::core::ffi::c_void,
        oldtop: ptrdiff_t,
        ef: ptrdiff_t,
    ) -> ::core::ffi::c_int;
    pub fn luaD_poscall(L: *mut lua_State, firstResult: StkId) -> ::core::ffi::c_int;
    pub fn luaD_precall(L: *mut lua_State, func: StkId, nresults: ::core::ffi::c_int) -> ::core::ffi::c_int;
    pub fn luaD_protectedparser(
        L: *mut lua_State,
        z: *mut ZIO,
        name: *const ::core::ffi::c_char,
        mode: *const ::core::ffi::c_char,
    ) -> ::core::ffi::c_int;
    pub fn luaD_rawrunprotected(
        L: *mut lua_State,
        f: Pfunc,
        ud: *mut ::core::ffi::c_void,
    ) -> ::core::ffi::c_int;
    pub fn luaD_shrinkstack(L: *mut lua_State);
    pub fn luaD_throw(L: *mut lua_State, errcode: ::core::ffi::c_int) -> !;
    pub fn luaE_extendCI(L: *mut lua_State) -> *mut CallInfo;
    pub fn luaE_freeCI(L: *mut lua_State);
    pub fn luaE_freethread(L: *mut lua_State, L1: *mut lua_State);
    pub fn luaE_setdebt(g: *mut global_State, debt: l_mem);
    pub fn luaF_close(L: *mut lua_State, level: StkId);
    pub fn luaF_findupval(L: *mut lua_State, level: StkId) -> *mut UpVal;
    pub fn luaF_freeproto(L: *mut lua_State, f: *mut Proto);
    pub fn luaF_freeupval(L: *mut lua_State, uv: *mut UpVal);
    pub fn luaF_getlocalname(
        func: *const Proto,
        local_number: ::core::ffi::c_int,
        pc: ::core::ffi::c_int,
    ) -> *const ::core::ffi::c_char;
    pub fn luaF_hasopenupval_at_or_above(L: *mut lua_State, level: StkId) -> ::core::ffi::c_int;
    pub fn luaF_newCclosure(L: *mut lua_State, nelems: ::core::ffi::c_int) -> *mut Closure;
    pub fn luaF_newLclosure(L: *mut lua_State, nelems: ::core::ffi::c_int) -> *mut Closure;
    pub fn luaF_newproto(L: *mut lua_State) -> *mut Proto;
    pub fn luaF_newupval(L: *mut lua_State) -> *mut UpVal;
    pub fn luaG_aritherror(L: *mut lua_State, p1: *const TValue, p2: *const TValue) -> !;
    pub fn luaG_concaterror(L: *mut lua_State, p1: StkId, p2: StkId) -> !;
    pub fn luaG_errormsg(L: *mut lua_State) -> !;
    pub fn luaG_ordererror(L: *mut lua_State, p1: *const TValue, p2: *const TValue) -> !;
    pub fn luaG_typeerror(L: *mut lua_State, o: *const TValue, opname: *const ::core::ffi::c_char) -> !;
    pub fn luaH_free(L: *mut lua_State, t: *mut Table);
    pub fn luaH_get(L: *mut lua_State, t: *mut Table, key: *const TValue) -> *const TValue;
    pub fn luaH_getint(L: *mut lua_State, t: *mut Table, key: ::core::ffi::c_int) -> *const TValue;
    pub fn luaH_getn(t: *mut Table) -> ::core::ffi::c_int;
    pub fn luaH_getstr(t: *mut Table, key: *mut TString) -> *const TValue;
    pub fn luaH_new(L: *mut lua_State) -> *mut Table;
    pub fn luaH_newkey(L: *mut lua_State, t: *mut Table, key: *const TValue) -> *mut TValue;
    pub fn luaH_next(L: *mut lua_State, t: *mut Table, key: StkId) -> ::core::ffi::c_int;
    pub fn luaH_resize(
        L: *mut lua_State,
        t: *mut Table,
        nasize: ::core::ffi::c_int,
        nhsize: ::core::ffi::c_int,
    );
    pub fn luaH_set(L: *mut lua_State, t: *mut Table, key: *const TValue) -> *mut TValue;
    pub fn luaH_setint(L: *mut lua_State, t: *mut Table, key: ::core::ffi::c_int, value: *mut TValue);
    pub fn luaH_setlist(
        L: *mut lua_State,
        t: *mut Table,
        firstkey: ::core::ffi::c_uint,
        firstval: StkId,
        count: ::core::ffi::c_uint,
    );
    pub fn luaH_size(t: *mut Table, fuzzy: ::core::ffi::c_int) -> ::core::ffi::c_int;
    pub fn luaK_checkstack(fs: *mut FuncState, n: ::core::ffi::c_int);
    pub fn luaK_codeABC(
        fs: *mut FuncState,
        o: OpCode,
        A: ::core::ffi::c_int,
        B: ::core::ffi::c_int,
        C: ::core::ffi::c_int,
    ) -> ::core::ffi::c_int;
    pub fn luaK_codeABx(
        fs: *mut FuncState,
        o: OpCode,
        A: ::core::ffi::c_int,
        Bx: ::core::ffi::c_uint,
    ) -> ::core::ffi::c_int;
    pub fn luaK_codek(
        fs: *mut FuncState,
        reg: ::core::ffi::c_int,
        k: ::core::ffi::c_int,
    ) -> ::core::ffi::c_int;
    pub fn luaK_concat(fs: *mut FuncState, l1: *mut ::core::ffi::c_int, l2: ::core::ffi::c_int);
    pub fn luaK_dischargevars(fs: *mut FuncState, e: *mut expdesc);
    pub fn luaK_exp2RK(fs: *mut FuncState, e: *mut expdesc) -> ::core::ffi::c_int;
    pub fn luaK_exp2anyreg(fs: *mut FuncState, e: *mut expdesc) -> ::core::ffi::c_int;
    pub fn luaK_exp2anyregup(fs: *mut FuncState, e: *mut expdesc);
    pub fn luaK_exp2nextreg(fs: *mut FuncState, e: *mut expdesc);
    pub fn luaK_exp2val(fs: *mut FuncState, e: *mut expdesc);
    pub fn luaK_fixline(fs: *mut FuncState, line: ::core::ffi::c_int);
    pub fn luaK_getlabel(fs: *mut FuncState) -> ::core::ffi::c_int;
    pub fn luaK_goiffalse(fs: *mut FuncState, e: *mut expdesc);
    pub fn luaK_goiftrue(fs: *mut FuncState, e: *mut expdesc);
    pub fn luaK_indexed(fs: *mut FuncState, t: *mut expdesc, k: *mut expdesc);
    pub fn luaK_infix(fs: *mut FuncState, op: BinOpr, v: *mut expdesc);
    pub fn luaK_jump(fs: *mut FuncState) -> ::core::ffi::c_int;
    pub fn luaK_nil(fs: *mut FuncState, from: ::core::ffi::c_int, n: ::core::ffi::c_int);
    pub fn luaK_numberK(fs: *mut FuncState, r: lua_Number) -> ::core::ffi::c_int;
    pub fn luaK_patchclose(fs: *mut FuncState, list: ::core::ffi::c_int, level: ::core::ffi::c_int);
    pub fn luaK_patchlist(fs: *mut FuncState, list: ::core::ffi::c_int, target: ::core::ffi::c_int);
    pub fn luaK_patchtohere(fs: *mut FuncState, list: ::core::ffi::c_int);
    pub fn luaK_posfix(
        fs: *mut FuncState,
        op: BinOpr,
        v1: *mut expdesc,
        v2: *mut expdesc,
        line: ::core::ffi::c_int,
    );
    pub fn luaK_prefix(fs: *mut FuncState, op: UnOpr, v: *mut expdesc, line: ::core::ffi::c_int);
    pub fn luaK_reserveregs(fs: *mut FuncState, n: ::core::ffi::c_int);
    pub fn luaK_ret(fs: *mut FuncState, first: ::core::ffi::c_int, nret: ::core::ffi::c_int);
    pub fn luaK_self(fs: *mut FuncState, e: *mut expdesc, key: *mut expdesc);
    pub fn luaK_setlist(
        fs: *mut FuncState,
        base: ::core::ffi::c_int,
        nelems: ::core::ffi::c_int,
        tostore: ::core::ffi::c_int,
    );
    pub fn luaK_setoneret(fs: *mut FuncState, e: *mut expdesc);
    pub fn luaK_setreturns(fs: *mut FuncState, e: *mut expdesc, nresults: ::core::ffi::c_int);
    pub fn luaK_storevar(fs: *mut FuncState, var: *mut expdesc, e: *mut expdesc);
    pub fn luaK_stringK(fs: *mut FuncState, s: *mut TString) -> ::core::ffi::c_int;
    pub fn luaM_growaux_(
        L: *mut lua_State,
        block: *mut ::core::ffi::c_void,
        size: *mut ::core::ffi::c_int,
        size_elem: size_t,
        limit: ::core::ffi::c_int,
        what: *const ::core::ffi::c_char,
    ) -> *mut ::core::ffi::c_void;
    pub fn luaM_realloc_(
        L: *mut lua_State,
        block: *mut ::core::ffi::c_void,
        oldsize: size_t,
        size: size_t,
    ) -> *mut ::core::ffi::c_void;
    pub fn luaM_toobig(L: *mut lua_State) -> !;
    pub fn luaO_arith(op: ::core::ffi::c_int, v1: lua_Number, v2: lua_Number) -> lua_Number;
    pub fn luaO_ceillog2(x: ::core::ffi::c_uint) -> ::core::ffi::c_int;
    pub fn luaO_chunkid(out: *mut ::core::ffi::c_char, source: *const ::core::ffi::c_char, len: size_t);
    pub fn luaO_fb2int(x: ::core::ffi::c_int) -> ::core::ffi::c_int;
    pub fn luaO_hexavalue(c: ::core::ffi::c_int) -> ::core::ffi::c_int;
    pub fn luaO_int2fb(x: ::core::ffi::c_uint) -> ::core::ffi::c_int;
    pub fn luaO_str2d(
        s: *const ::core::ffi::c_char,
        len: size_t,
        result: *mut lua_Number,
    ) -> ::core::ffi::c_int;
    pub fn luaS_eqlngstr(a: *mut TString, b: *mut TString) -> ::core::ffi::c_int;
    pub fn luaS_eqstr(a: *mut TString, b: *mut TString) -> ::core::ffi::c_int;
    pub fn luaS_hash(
        str: *const ::core::ffi::c_char,
        l: size_t,
        seed: ::core::ffi::c_uint,
    ) -> ::core::ffi::c_uint;
    pub fn luaS_new(L: *mut lua_State, str: *const ::core::ffi::c_char) -> *mut TString;
    pub fn luaS_newlstr(L: *mut lua_State, str: *const ::core::ffi::c_char, l: size_t) -> *mut TString;
    pub fn luaS_newudata(L: *mut lua_State, s: size_t, e: *mut Table) -> *mut Udata;
    pub fn luaS_resize(L: *mut lua_State, newsize: ::core::ffi::c_int);
    pub fn luaT_gettm(events: *mut Table, event: TMS, ename: *mut TString) -> *const TValue;
    pub fn luaT_gettmbyobj(L: *mut lua_State, o: *const TValue, event: TMS) -> *const TValue;
    pub fn luaT_init(L: *mut lua_State);
    pub fn luaU_dump(
        L: *mut lua_State,
        f: *const Proto,
        w: lua_Writer,
        data: *mut ::core::ffi::c_void,
        strip: ::core::ffi::c_int,
    ) -> ::core::ffi::c_int;
    pub fn luaU_header(h: *mut lu_byte);
    pub fn luaU_undump(
        L: *mut lua_State,
        Z: *mut ZIO,
        buff: *mut Mbuffer,
        name: *const ::core::ffi::c_char,
    ) -> *mut Closure;
    pub fn luaV_arith(L: *mut lua_State, ra: StkId, rb: *const TValue, rc: *const TValue, op: TMS);
    pub fn luaV_concat(L: *mut lua_State, total: ::core::ffi::c_int);
    pub fn luaV_equalobj_(L: *mut lua_State, t1: *const TValue, t2: *const TValue) -> ::core::ffi::c_int;
    pub fn luaV_execute(L: *mut lua_State);
    pub fn luaV_gettable(L: *mut lua_State, t: *const TValue, key: *mut TValue, val: StkId);
    pub fn luaV_lessequal(L: *mut lua_State, l: *const TValue, r: *const TValue) -> ::core::ffi::c_int;
    pub fn luaV_lessthan(L: *mut lua_State, l: *const TValue, r: *const TValue) -> ::core::ffi::c_int;
    pub fn luaV_objlen(L: *mut lua_State, ra: StkId, rb: *const TValue);
    pub fn luaV_settable(L: *mut lua_State, t: *const TValue, key: *mut TValue, val: StkId);
    pub fn luaV_tonumber(obj: *const TValue, n: *mut TValue) -> *const TValue;
    pub fn luaV_tostring(L: *mut lua_State, obj: StkId) -> ::core::ffi::c_int;
    pub fn luaX_init(L: *mut lua_State);
    pub fn luaX_lookahead(ls: *mut LexState) -> ::core::ffi::c_int;
    pub fn luaX_newstring(ls: *mut LexState, str: *const ::core::ffi::c_char, l: size_t) -> *mut TString;
    pub fn luaX_next(ls: *mut LexState);
    pub fn luaX_setinput(
        L: *mut lua_State,
        ls: *mut LexState,
        z: *mut ZIO,
        source: *mut TString,
        firstchar: ::core::ffi::c_int,
    );
    pub fn luaX_syntaxerror(ls: *mut LexState, s: *const ::core::ffi::c_char) -> !;
    pub fn luaX_token2str(ls: *mut LexState, token: ::core::ffi::c_int) -> *const ::core::ffi::c_char;
    pub fn luaY_parser(
        L: *mut lua_State,
        z: *mut ZIO,
        buff: *mut Mbuffer,
        dyd: *mut Dyndata,
        name: *const ::core::ffi::c_char,
        firstchar: ::core::ffi::c_int,
    ) -> *mut Closure;
    pub fn luaZ_fill(z: *mut ZIO) -> ::core::ffi::c_int;
    pub fn luaZ_init(L: *mut lua_State, z: *mut ZIO, reader: lua_Reader, data: *mut ::core::ffi::c_void);
    pub fn luaZ_openspace(L: *mut lua_State, buff: *mut Mbuffer, n: size_t) -> *mut ::core::ffi::c_char;
    pub fn luaZ_read(z: *mut ZIO, b: *mut ::core::ffi::c_void, n: size_t) -> size_t;
    pub fn lua_linkgcobject(list: *mut *mut GCObject, item: *mut GCObject);
    pub fn lua_unlinkgcobject(list: *mut *mut GCObject, item: *mut GCObject);
}
