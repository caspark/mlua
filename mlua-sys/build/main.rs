cfg_if::cfg_if! {
    if #[cfg(all(feature = "dlua52-rs", not(feature = "dlua52-c"), not(any(feature = "lua55", feature = "lua54", feature = "lua53", feature = "lua51", feature = "luajit", feature = "luau"))))] {
        include!("main_inner.rs");
    } else if #[cfg(all(feature = "dlua52-c", not(feature = "dlua52-rs"), not(any(feature = "lua55", feature = "lua54", feature = "lua53", feature = "lua51", feature = "luajit", feature = "luau"))))] {
        include!("main_inner.rs");
    } else if #[cfg(all(feature = "lua55", not(any(feature = "lua54", feature = "lua53", feature = "lua52", feature = "lua51", feature = "luajit", feature = "luau", feature = "dlua52-rs", feature = "dlua52-c"))))] {
        include!("main_inner.rs");
    } else if #[cfg(all(feature = "lua54", not(any(feature = "lua55", feature = "lua53", feature = "lua52", feature = "lua51", feature = "luajit", feature = "luau", feature = "dlua52-rs", feature = "dlua52-c"))))] {
        include!("main_inner.rs");
    } else if #[cfg(all(feature = "lua53", not(any(feature = "lua55", feature = "lua54", feature = "lua52", feature = "lua51", feature = "luajit", feature = "luau", feature = "dlua52-rs", feature = "dlua52-c"))))] {
        include!("main_inner.rs");
    } else if #[cfg(all(feature = "lua52", not(any(feature = "lua55", feature = "lua54", feature = "lua53", feature = "lua51", feature = "luajit", feature = "luau", feature = "dlua52-rs", feature = "dlua52-c"))))] {
        include!("main_inner.rs");
    } else if #[cfg(all(feature = "lua51", not(any(feature = "lua55", feature = "lua54", feature = "lua53", feature = "lua52", feature = "luajit", feature = "luau", feature = "dlua52-rs", feature = "dlua52-c"))))] {
        include!("main_inner.rs");
    } else if #[cfg(all(feature = "luajit", not(any(feature = "lua55", feature = "lua54", feature = "lua53", feature = "lua52", feature = "lua51", feature = "luau", feature = "dlua52-rs", feature = "dlua52-c"))))] {
        include!("main_inner.rs");
    } else if #[cfg(all(feature = "luau", not(any(feature = "lua55", feature = "lua54", feature = "lua53", feature = "lua52", feature = "lua51", feature = "luajit", feature = "dlua52-rs", feature = "dlua52-c"))))] {
        include!("main_inner.rs");
    } else {
        fn main() {
            compile_error!("You can enable only one Lua backend feature: dlua52-rs, dlua52-c, lua55, lua54, lua53, lua52, lua51, luajit, luajit52, luau");
        }
    }
}
