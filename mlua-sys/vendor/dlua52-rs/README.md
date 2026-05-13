# Rust Lua core

This directory contains the Rust translation of the forked Lua core.

Notable intentional divergences from stock Lua include the deterministic/sandbox behavior documented in `../AGENTS.md`. In particular, the standard `math.random` and `math.randomseed` functions are not registered and therefore are `nil`; applications that need randomness should expose their own deterministic, application-owned RNG API to Lua.

## Allocator and rollback lifecycle

`dlua-rs` is intended for deterministic rollback-style embeddings where Lua heap state is ephemeral. Persistent simulation state should be copied out to host-owned state before closing Lua, then rehydrated into a fresh Lua state later.

Use `dluaL_newstate_with_alloc_config(&config)` to create a Lua state backed by the thread-local deterministic bump allocator. The legacy `luaL_newstate()` entry point intentionally aborts because it has no allocator configuration. `lua_newstate(f, ud)` remains available for Lua C API compatibility, but custom allocators are outside the deterministic rollback profile and are the caller's responsibility.

Safety requirements for `dluaL_newstate_with_alloc_config`:

- exactly one live TLS-backed `lua_State*` is allowed per thread; attempting to create a second one aborts;
- the state must be closed on the same thread that created it;
- all Lua pointers, stack references, strings, tables, userdata, and registry references become invalid after `lua_close`;
- host applications must copy out all persistent state before `lua_close`;
- `lua_close` resets/reclaims the thread-local bump allocator automatically;
- thread-pool users must not migrate a live Lua state between worker threads;
- allocation failure is deterministic relative to `dlua_AllocConfig::max_bytes`;
- `lua_setallocf` is not supported for TLS allocator-backed states and aborts if called.

The bump allocator does not reuse individual frees while a Lua state is live. `realloc` allocates a new block and copies `min(old_size, new_size)` bytes when growing, while `free` is a no-op. All memory is reclaimed when `lua_close` finishes.
