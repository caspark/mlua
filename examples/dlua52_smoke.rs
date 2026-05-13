#[cfg(any(feature = "dlua52-rs", feature = "dlua52-c"))]
use mlua::{DluaDebugMode, Lua, LuaOptions, Result, StdLib};

#[cfg(not(any(feature = "dlua52-rs", feature = "dlua52-c")))]
compile_error!("dlua52_smoke requires feature dlua52-rs or dlua52-c");

#[cfg(all(any(feature = "dlua52-rs", feature = "dlua52-c"), target_arch = "wasm32"))]
#[no_mangle]
pub extern "C" fn dlua52_smoke_run() -> i32 {
    match run_smoke() {
        Ok(_) => 0,
        Err(_) => 1,
    }
}

#[cfg(any(feature = "dlua52-rs", feature = "dlua52-c"))]
fn main() -> Result<()> {
    let (order, keys) = run_smoke()?;
    println!("dlua52 smoke ok: order={order} keys={keys} full_debug=sethook");
    Ok(())
}

#[cfg(any(feature = "dlua52-rs", feature = "dlua52-c"))]
fn run_smoke() -> Result<(String, String)> {
    let lua = Lua::new();
    let (order, keys): (String, String) = lua
        .load(
            r#"
            assert(package == nil)
            assert(io == nil)
            assert(os == nil)
            assert(coroutine == nil)
            assert(dofile == nil and loadfile == nil)
            assert(math.random == nil and math.randomseed == nil)
            assert(type(debug) == 'table')
            assert(type(debug.getinfo) == 'function')
            assert(type(debug.traceback) == 'function')
            assert(debug.sethook == nil)

            local t = {}
            t.k3 = 3; t.k1 = 1; t.k2 = 2
            local order = ''
            for k, _ in pairs(t) do order = order .. k .. ',' end
            assert(order == 'k3,k1,k2,')

            local n = {}
            n[3] = 30; n[1] = 10; n[2] = 20
            local keys = ''
            for k, _ in pairs(n) do keys = keys .. k .. ',' end
            assert(keys == '1,2,3,')

            return order, keys
            "#,
        )
        .call(())?;

    // This deliberately exercises the dlua text-only loader: bytecode produced by
    // string.dump must be rejected by load(..., mode = 'b'). On wasm32-unknown-unknown
    // dlua52-rs currently traps instead of returning a protected Lua error for this path,
    // so keep the assertion to native targets where protected errors are available.
    #[cfg(not(target_arch = "wasm32"))]
    lua.load("local dumped = string.dump(function(a, b) return a + b end); assert(load(dumped, 'dumped', 'b') == nil)")
        .exec()?;

    let full_debug = Lua::new_with(
        StdLib::ALL_SAFE,
        LuaOptions::default().dlua_debug_mode(DluaDebugMode::Full),
    )?;
    full_debug
        .load("assert(type(debug) == 'table'); assert(type(debug.sethook) == 'function')")
        .exec()?;

    Ok((order, keys))
}
