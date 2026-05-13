pub type __jmp_buf = [::core::ffi::c_long; 8];
#[derive(Copy, Clone)]
#[repr(C)]
pub struct __sigset_t {
    pub __val: [::core::ffi::c_ulong; 16],
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct __jmp_buf_tag {
    pub __jmpbuf: __jmp_buf,
    pub __mask_was_saved: ::core::ffi::c_int,
    pub __saved_mask: __sigset_t,
}
pub type jmp_buf = [__jmp_buf_tag; 1];
pub type size_t = ::core::ffi::c_ulong;
pub type ptrdiff_t = ::core::ffi::c_long;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct lua_State {
    pub previous: *mut GCObject,
    pub next: *mut GCObject,
    pub tt: lu_byte,
    pub marked: lu_byte,
    pub status: lu_byte,
    pub top: StkId,
    pub l_G: *mut global_State,
    pub ci: *mut CallInfo,
    pub oldpc: *const Instruction,
    pub stack_last: StkId,
    pub stack: StkId,
    pub stacksize: ::core::ffi::c_int,
    pub nny: ::core::ffi::c_ushort,
    pub nCcalls: ::core::ffi::c_ushort,
    pub hookmask: lu_byte,
    pub allowhook: lu_byte,
    pub basehookcount: ::core::ffi::c_int,
    pub hookcount: ::core::ffi::c_int,
    pub hook: lua_Hook,
    pub openupval: *mut GCObject,
    pub gclist: *mut GCObject,
    pub errorJmp: *mut lua_longjmp,
    pub errfunc: ptrdiff_t,
    pub base_ci: CallInfo,
    pub userData1: *mut ::core::ffi::c_void,
    pub userData2: *mut ::core::ffi::c_void,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct CallInfo {
    pub func: StkId,
    pub top: StkId,
    pub previous: *mut CallInfo,
    pub next: *mut CallInfo,
    pub nresults: ::core::ffi::c_short,
    pub callstatus: lu_byte,
    pub extra: ptrdiff_t,
    pub u: CallInfoUnion,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub union CallInfoUnion {
    pub l: CallInfoLua,
    pub c: CallInfoC,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct CallInfoC {
    pub ctx: ::core::ffi::c_int,
    pub k: lua_CFunction,
    pub old_errfunc: ptrdiff_t,
    pub old_allowhook: lu_byte,
    pub status: lu_byte,
}
pub type lu_byte = ::core::ffi::c_uchar;
pub type lua_CFunction = Option<unsafe extern "C" fn(*mut lua_State) -> ::core::ffi::c_int>;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct CallInfoLua {
    pub base: StkId,
    pub savedpc: *const Instruction,
}
pub type Instruction = lu_int32;
pub type lu_int32 = ::core::ffi::c_uint;
pub type StkId = *mut TValue;
pub type TValue = lua_TValue;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct lua_TValue {
    pub value_: Value,
    pub tt_: ::core::ffi::c_int,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub union Value {
    pub gc: *mut GCObject,
    pub p: *mut ::core::ffi::c_void,
    pub b: ::core::ffi::c_int,
    pub f: lua_CFunction,
    pub n: lua_Number,
}
pub type lua_Number = ::core::ffi::c_double;
pub type lua_Integer = ptrdiff_t;
pub type lua_Unsigned = ::core::ffi::c_uint;
pub type lua_Writer = Option<
    unsafe extern "C" fn(
        *mut lua_State,
        *const ::core::ffi::c_void,
        size_t,
        *mut ::core::ffi::c_void,
    ) -> ::core::ffi::c_int,
>;
#[derive(Copy, Clone)]
#[repr(C)]
pub union GCObject {
    pub gch: GCheader,
    pub ts: TString,
    pub u: Udata,
    pub cl: Closure,
    pub h: Table,
    pub p: Proto,
    pub uv: UpVal,
    pub th: lua_State,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct UpVal {
    pub previous: *mut GCObject,
    pub next: *mut GCObject,
    pub tt: lu_byte,
    pub marked: lu_byte,
    pub v: *mut TValue,
    pub u: UpValUnion,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub union UpValUnion {
    pub value: TValue,
    pub l: UpValOpen,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct UpValOpen {
    pub prev: *mut UpVal,
    pub next: *mut UpVal,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct Proto {
    pub previous: *mut GCObject,
    pub next: *mut GCObject,
    pub tt: lu_byte,
    pub marked: lu_byte,
    pub k: *mut TValue,
    pub code: *mut Instruction,
    pub p: *mut *mut Proto,
    pub lineinfo: *mut ::core::ffi::c_int,
    pub locvars: *mut LocVar,
    pub upvalues: *mut Upvaldesc,
    pub cache: *mut Closure,
    pub source: *mut TString,
    pub sizeupvalues: ::core::ffi::c_int,
    pub sizek: ::core::ffi::c_int,
    pub sizecode: ::core::ffi::c_int,
    pub sizelineinfo: ::core::ffi::c_int,
    pub sizep: ::core::ffi::c_int,
    pub sizelocvars: ::core::ffi::c_int,
    pub linedefined: ::core::ffi::c_int,
    pub lastlinedefined: ::core::ffi::c_int,
    pub gclist: *mut GCObject,
    pub numparams: lu_byte,
    pub is_vararg: lu_byte,
    pub maxstacksize: lu_byte,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub union TString {
    pub dummy: L_Umaxalign,
    pub tsv: TStringHeader,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct TStringHeader {
    pub previous: *mut GCObject,
    pub next: *mut GCObject,
    pub tt: lu_byte,
    pub marked: lu_byte,
    pub extra: lu_byte,
    pub hash: ::core::ffi::c_uint,
    pub len: size_t,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub union L_Umaxalign {
    pub u: ::core::ffi::c_double,
    pub s: *mut ::core::ffi::c_void,
    pub l: ::core::ffi::c_longlong,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub union Closure {
    pub c: CClosure,
    pub l: LClosure,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct LClosure {
    pub previous: *mut GCObject,
    pub next: *mut GCObject,
    pub tt: lu_byte,
    pub marked: lu_byte,
    pub nupvalues: lu_byte,
    pub gclist: *mut GCObject,
    pub p: *mut Proto,
    pub upvals: [*mut UpVal; 1],
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct CClosure {
    pub previous: *mut GCObject,
    pub next: *mut GCObject,
    pub tt: lu_byte,
    pub marked: lu_byte,
    pub nupvalues: lu_byte,
    pub gclist: *mut GCObject,
    pub f: lua_CFunction,
    pub upvalue: [TValue; 1],
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct Upvaldesc {
    pub name: *mut TString,
    pub instack: lu_byte,
    pub idx: lu_byte,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct LocVar {
    pub varname: *mut TString,
    pub startpc: ::core::ffi::c_int,
    pub endpc: ::core::ffi::c_int,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct Table {
    pub previous: *mut GCObject,
    pub next: *mut GCObject,
    pub tt: lu_byte,
    pub marked: lu_byte,
    pub flags: lu_byte,
    pub lsizenode: lu_byte,
    pub customflags: lu_byte,
    pub metatable: *mut Table,
    pub array: *mut TValue,
    pub node: *mut Node,
    pub lastfree: *mut Node,
    pub gclist: *mut GCObject,
    pub sizearray: ::core::ffi::c_int,
    pub firstadded: *mut Node,
    pub lastadded: *mut Node,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct Node {
    pub i_val: TValue,
    pub i_key: TKey,
    pub next: *mut Node,
    pub prev: *mut Node,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub union TKey {
    pub nk: TKeyNodeKey,
    pub tvk: TValue,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct TKeyNodeKey {
    pub value_: Value,
    pub tt_: ::core::ffi::c_int,
    pub next: *mut Node,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub union Udata {
    pub dummy: L_Umaxalign,
    pub uv: UdataHeader,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct UdataHeader {
    pub previous: *mut GCObject,
    pub next: *mut GCObject,
    pub tt: lu_byte,
    pub marked: lu_byte,
    pub metatable: *mut Table,
    pub env: *mut Table,
    pub hostdata: *mut ::core::ffi::c_void,
    pub len: size_t,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct GCheader {
    pub previous: *mut GCObject,
    pub next: *mut GCObject,
    pub tt: lu_byte,
    pub marked: lu_byte,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct lua_longjmp {
    pub previous: *mut lua_longjmp,
    pub b: jmp_buf,
    pub status: ::core::ffi::c_int,
}
pub type lua_Hook = Option<unsafe extern "C" fn(*mut lua_State, *mut lua_Debug) -> ()>;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct lua_Debug {
    pub event: ::core::ffi::c_int,
    pub name: *const ::core::ffi::c_char,
    pub namewhat: *const ::core::ffi::c_char,
    pub what: *const ::core::ffi::c_char,
    pub source: *const ::core::ffi::c_char,
    pub currentline: ::core::ffi::c_int,
    pub currentpc: ::core::ffi::c_int,
    pub linedefined: ::core::ffi::c_int,
    pub lastlinedefined: ::core::ffi::c_int,
    pub nups: ::core::ffi::c_uchar,
    pub nparams: ::core::ffi::c_uchar,
    pub isvararg: ::core::ffi::c_char,
    pub istailcall: ::core::ffi::c_char,
    pub short_src: [::core::ffi::c_char; 60],
    pub i_ci: *mut CallInfo,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct global_State {
    pub frealloc: lua_Alloc,
    pub ud: *mut ::core::ffi::c_void,
    pub totalbytes: lu_mem,
    pub GCdebt: l_mem,
    pub GCmemtrav: lu_mem,
    pub GCestimate: lu_mem,
    pub strt: stringtable,
    pub l_registry: TValue,
    pub seed: ::core::ffi::c_uint,
    pub currentwhite: lu_byte,
    pub gcstate: lu_byte,
    pub gckind: lu_byte,
    pub gcrunning: lu_byte,
    pub gcblocked: lu_byte,
    pub sweepstrgc: ::core::ffi::c_int,
    pub allgc: *mut GCObject,
    pub finobj: *mut GCObject,
    pub sweepgc: *mut *mut GCObject,
    pub sweepfin: *mut *mut GCObject,
    pub gray: *mut GCObject,
    pub grayagain: *mut GCObject,
    pub weak: *mut GCObject,
    pub ephemeron: *mut GCObject,
    pub allweak: *mut GCObject,
    pub tobefnz: *mut GCObject,
    pub uvhead: UpVal,
    pub buff: Mbuffer,
    pub gcpause: ::core::ffi::c_int,
    pub gcmajorinc: ::core::ffi::c_int,
    pub gcstepmul: ::core::ffi::c_int,
    pub panic: lua_CFunction,
    pub mainthread: *mut lua_State,
    pub version: *const lua_Number,
    pub memerrmsg: *mut TString,
    pub tmname: [*mut TString; 17],
    pub mt: [*mut Table; 9],
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct Mbuffer {
    pub buffer: *mut ::core::ffi::c_char,
    pub n: size_t,
    pub buffsize: size_t,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct stringtable {
    pub hash: *mut *mut GCObject,
    pub nuse: lu_int32,
    pub size: ::core::ffi::c_int,
}
pub type lu_mem = size_t;
pub type l_mem = ptrdiff_t;
pub type lua_Alloc = Option<
    unsafe extern "C" fn(
        *mut ::core::ffi::c_void,
        *mut ::core::ffi::c_void,
        size_t,
        size_t,
    ) -> *mut ::core::ffi::c_void,
>;
pub type lua_Reader = Option<
    unsafe extern "C" fn(*mut lua_State, *mut ::core::ffi::c_void, *mut size_t) -> *const ::core::ffi::c_char,
>;
pub type TMS = ::core::ffi::c_uint;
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
#[derive(Copy, Clone)]
#[repr(C)]
pub struct Zio {
    pub n: size_t,
    pub p: *const ::core::ffi::c_char,
    pub reader: lua_Reader,
    pub data: *mut ::core::ffi::c_void,
    pub L: *mut lua_State,
}
pub type ZIO = Zio;
pub type Pfunc = Option<unsafe extern "C" fn(*mut lua_State, *mut ::core::ffi::c_void) -> ()>;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct Labeldesc {
    pub name: *mut TString,
    pub pc: ::core::ffi::c_int,
    pub line: ::core::ffi::c_int,
    pub nactvar: lu_byte,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct Labellist {
    pub arr: *mut Labeldesc,
    pub n: ::core::ffi::c_int,
    pub size: ::core::ffi::c_int,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct Dyndata {
    pub actvar: DyndataActvar,
    pub gt: Labellist,
    pub label: Labellist,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct DyndataActvar {
    pub arr: *mut Vardesc,
    pub n: ::core::ffi::c_int,
    pub size: ::core::ffi::c_int,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct Vardesc {
    pub idx: ::core::ffi::c_short,
}
