use std::env;
use std::path::{Path, PathBuf};

const LUA_SOURCES: &[&str] = &[
    "lapi.c",
    "lauxlib.c",
    "lbaselib.c",
    "lbitlib.c",
    "lcode.c",
    "lctype.c",
    "ldblib.c",
    "ldebug.c",
    "ldo.c",
    "ldump.c",
    "lfunc.c",
    "lgc.c",
    "linit.c",
    "llex.c",
    "lmathlib.c",
    "lmem.c",
    "lobject.c",
    "lopcodes.c",
    "lparser.c",
    "lstate.c",
    "lstring.c",
    "lstrlib.c",
    "ltable.c",
    "ltablib.c",
    "ltm.c",
    "lundump.c",
    "lvm.c",
    "lzio.c",
];

const TRIO_SOURCES: &[&str] = &["trio.c", "triostr.c", "trionan.c"];

pub fn probe_lua() {
    let manifest = PathBuf::from(env::var("CARGO_MANIFEST_DIR").unwrap());
    // Use the vendored dlua52-c sources by default. Embedders can point at
    // another copy with DLUA52_C_SOURCE_DIR without changing Cargo.toml.
    let default_src = manifest.join("vendor/dlua52-c");
    let lua_src = env::var_os("DLUA52_C_SOURCE_DIR")
        .map(PathBuf::from)
        .unwrap_or(default_src);
    let lua_src = lua_src.canonicalize().unwrap_or_else(|err| {
        panic!(
            "cannot find dlua52 C source directory {}: {err}",
            lua_src.display()
        )
    });
    let trio_src = lua_src.join("vendor/trio");

    println!("cargo:rerun-if-env-changed=DLUA52_C_SOURCE_DIR");
    println!("cargo:rerun-if-changed={}", lua_src.display());

    compile_trio(&trio_src);

    let mut build = cc::Build::new();
    build
        .warnings(false)
        .std("c99")
        .include(&lua_src)
        .include(&trio_src)
        // Match dlua52-c's deterministic embedded profile: no POSIX helpers and no
        // optional package/coroutine/io/os/loadfile/dofile feature gates.
        .define("LUA_COMPAT_ALL", None)
        .define("LUA_USE_STRTODHEX", None)
        .define("LUA_USE_AFORMAT", None)
        .define("LUA_USE_LONGLONG", None)
        .define("LUA_USE_LONGJMP", None)
        .flag_if_supported("-ffunction-sections")
        .flag_if_supported("-fdata-sections")
        .flag_if_supported("-fno-common")
        .flag_if_supported("-fno-strict-aliasing");

    // Route printf/scanf-family operations through dlua52-c's vendored Trio overrides.
    force_include(&mut build, &lua_src.join("override_printf.h"));

    for src in LUA_SOURCES {
        build.file(lua_src.join(src));
    }

    build.compile("dlua52_c");
}

fn compile_trio(trio_src: &Path) {
    let mut build = cc::Build::new();
    build
        .warnings(false)
        .std("c99")
        .include(trio_src)
        // Build Trio as an internal static dependency of the dlua C objects.
        .define("TRIO_PRIVATE", Some("static"))
        .define("TRIO_PRIVATE_NAN", Some("static"))
        .define("TRIO_INLINE", Some(""))
        .define("TRIO_INLINE_NAN", Some(""))
        .flag_if_supported("-ffunction-sections")
        .flag_if_supported("-fdata-sections")
        .flag_if_supported("-fno-common")
        .flag_if_supported("-fno-strict-aliasing");

    for src in TRIO_SOURCES {
        build.file(trio_src.join(src));
    }

    build.compile("dlua52_trio_c");
}

fn force_include(build: &mut cc::Build, header: &Path) {
    let target_env = env::var("CARGO_CFG_TARGET_ENV").unwrap_or_default();
    if target_env == "msvc" {
        build.flag(&format!("/FI{}", header.display()));
    } else {
        build.flag("-include").flag(header.to_str().unwrap());
    }
}
