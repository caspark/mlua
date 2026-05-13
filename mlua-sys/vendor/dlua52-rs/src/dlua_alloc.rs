use std::alloc::{alloc, dealloc, Layout};
use std::cell::UnsafeCell;
use std::ptr::NonNull;

use crate::lua_types::size_t;

const ALLOCATION_ALIGNMENT: usize = 16;

#[repr(C)]
#[derive(Copy, Clone, Debug)]
pub struct dlua_AllocConfig {
    pub max_bytes: size_t,
    pub initial_chunk_bytes: size_t,
    pub max_retained_bytes_after_close: size_t,
}

struct Chunk {
    ptr: NonNull<u8>,
    layout: Layout,
    pos: usize,
}

impl Chunk {
    fn capacity(&self) -> usize {
        self.layout.size()
    }
}

struct ThreadAllocator {
    config: Option<Config>,
    live: bool,
    chunks: Vec<Chunk>,
    allocated_bytes: usize,
}

#[derive(Copy, Clone, Debug, PartialEq, Eq)]
struct Config {
    max_bytes: usize,
    initial_chunk_bytes: usize,
    max_retained_bytes_after_close: usize,
}

impl Config {
    fn from_raw(config: *const dlua_AllocConfig) -> Self {
        if config.is_null() {
            fatal("dluaL_newstate_with_alloc_config requires a non-null dlua_AllocConfig");
        }
        let raw = unsafe { *config };
        let max_bytes = raw.max_bytes as usize;
        let initial_chunk_bytes = raw.initial_chunk_bytes as usize;
        let max_retained_bytes_after_close = raw.max_retained_bytes_after_close as usize;
        if max_bytes == 0 {
            fatal("dlua allocator max_bytes must be non-zero");
        }
        if initial_chunk_bytes == 0 {
            fatal("dlua allocator initial_chunk_bytes must be non-zero");
        }
        if initial_chunk_bytes > max_bytes {
            fatal("dlua allocator initial_chunk_bytes must not exceed max_bytes");
        }
        Self {
            max_bytes,
            initial_chunk_bytes,
            max_retained_bytes_after_close,
        }
    }
}

impl ThreadAllocator {
    const fn new() -> Self {
        Self {
            config: None,
            live: false,
            chunks: Vec::new(),
            allocated_bytes: 0,
        }
    }

    fn begin_state(&mut self, config: Config) {
        if self.live {
            fatal("dlua allows at most one live TLS Lua state per thread");
        }
        if self.config != Some(config) {
            self.release_all_chunks();
            self.config = Some(config);
        } else {
            self.reset_chunks_for_reuse(config.max_retained_bytes_after_close);
        }
        self.live = true;
    }

    fn finish_state(&mut self) {
        if !self.live {
            fatal("dlua TLS allocator close without a live Lua state");
        }
        self.live = false;
        let retained = self
            .config
            .map(|config| config.max_retained_bytes_after_close)
            .unwrap_or(0);
        self.reset_chunks_for_reuse(retained);
    }

    fn abandon_failed_state(&mut self) {
        if self.live {
            self.live = false;
        }
        let retained = self
            .config
            .map(|config| config.max_retained_bytes_after_close)
            .unwrap_or(0);
        self.reset_chunks_for_reuse(retained);
    }

    fn reset_chunks_for_reuse(&mut self, max_retained: usize) {
        let mut retained = 0usize;
        let mut keep = 0usize;
        for chunk in &self.chunks {
            let cap = chunk.capacity();
            if retained.saturating_add(cap) > max_retained {
                break;
            }
            retained += cap;
            keep += 1;
        }

        while self.chunks.len() > keep {
            let chunk = self.chunks.pop().expect("chunk exists");
            unsafe { dealloc(chunk.ptr.as_ptr(), chunk.layout) };
        }
        for chunk in &mut self.chunks {
            chunk.pos = 0;
        }
        self.allocated_bytes = retained;
    }

    fn release_all_chunks(&mut self) {
        for chunk in self.chunks.drain(..) {
            unsafe { dealloc(chunk.ptr.as_ptr(), chunk.layout) };
        }
        self.allocated_bytes = 0;
    }

    fn allocate(&mut self, size: usize) -> *mut ::core::ffi::c_void {
        let Some(config) = self.config else {
            fatal("dlua TLS allocator used before dluaL_newstate_with_alloc_config");
        };
        if size == 0 {
            return ::core::ptr::null_mut();
        }
        let Some(size) = align_up(size, ALLOCATION_ALIGNMENT) else {
            return ::core::ptr::null_mut();
        };
        if size > config.max_bytes {
            return ::core::ptr::null_mut();
        }

        if let Some(chunk) = self.chunks.last_mut() {
            if chunk.capacity().saturating_sub(chunk.pos) >= size {
                let ptr = unsafe { chunk.ptr.as_ptr().add(chunk.pos) };
                chunk.pos += size;
                return ptr.cast();
            }
        }

        let chunk_size = config.initial_chunk_bytes.max(size);
        if self.allocated_bytes.saturating_add(chunk_size) > config.max_bytes {
            return ::core::ptr::null_mut();
        }
        let layout = Layout::from_size_align(chunk_size, ALLOCATION_ALIGNMENT)
            .expect("validated dlua allocator layout");
        let ptr = unsafe { alloc(layout) };
        let Some(ptr) = NonNull::new(ptr) else {
            return ::core::ptr::null_mut();
        };
        self.allocated_bytes += chunk_size;
        self.chunks.push(Chunk {
            ptr,
            layout,
            pos: size,
        });
        ptr.as_ptr().cast()
    }
}

impl Drop for ThreadAllocator {
    fn drop(&mut self) {
        self.release_all_chunks();
    }
}

struct ThreadAllocatorCell(UnsafeCell<ThreadAllocator>);

impl ThreadAllocatorCell {
    const fn new() -> Self {
        Self(UnsafeCell::new(ThreadAllocator::new()))
    }

    unsafe fn get(&self) -> *mut ThreadAllocator {
        self.0.get()
    }
}

thread_local! {
    static THREAD_ALLOCATOR: ThreadAllocatorCell = const { ThreadAllocatorCell::new() };
}

pub(crate) fn fatal(message: &str) -> ! {
    eprintln!("{message}");
    std::process::abort();
}

#[inline]
fn align_up(value: usize, align: usize) -> Option<usize> {
    debug_assert!(align.is_power_of_two());
    Some(value.checked_add(align - 1)? & !(align - 1))
}

pub fn begin_thread_state(config: *const dlua_AllocConfig) -> *mut ::core::ffi::c_void {
    let config = Config::from_raw(config);
    THREAD_ALLOCATOR.with(|cell| unsafe {
        let allocator = &mut *cell.get();
        allocator.begin_state(config);
        allocator as *mut ThreadAllocator as *mut ::core::ffi::c_void
    })
}

pub unsafe fn abandon_thread_state(ud: *mut ::core::ffi::c_void) {
    if ud.is_null() {
        return;
    }
    let allocator = unsafe { &mut *(ud as *mut ThreadAllocator) };
    allocator.abandon_failed_state();
}

pub unsafe fn finish_thread_state(ud: *mut ::core::ffi::c_void) {
    if ud.is_null() {
        return;
    }
    let allocator = unsafe { &mut *(ud as *mut ThreadAllocator) };
    allocator.finish_state();
}

pub unsafe extern "C" fn thread_bump_alloc(
    ud: *mut ::core::ffi::c_void,
    ptr: *mut ::core::ffi::c_void,
    osize: size_t,
    nsize: size_t,
) -> *mut ::core::ffi::c_void {
    if ud.is_null() {
        fatal("dlua TLS allocator callback received null userdata");
    }
    let allocator = unsafe { &mut *(ud as *mut ThreadAllocator) };
    let nsize = nsize as usize;
    if nsize == 0 {
        return ::core::ptr::null_mut();
    }
    if !ptr.is_null() && nsize <= osize as usize {
        return ptr;
    }

    let new_ptr = allocator.allocate(nsize);
    if !ptr.is_null() && !new_ptr.is_null() {
        unsafe {
            ::core::ptr::copy_nonoverlapping(
                ptr.cast::<u8>(),
                new_ptr.cast::<u8>(),
                (osize as usize).min(nsize),
            );
        }
    }
    new_ptr
}

pub fn is_thread_bump_alloc(f: crate::lua_types::lua_Alloc) -> bool {
    match f {
        Some(func) => core::ptr::fn_addr_eq(
            func,
            thread_bump_alloc
                as unsafe extern "C" fn(
                    *mut ::core::ffi::c_void,
                    *mut ::core::ffi::c_void,
                    size_t,
                    size_t,
                ) -> *mut ::core::ffi::c_void,
        ),
        None => false,
    }
}

#[no_mangle]
pub unsafe extern "C" fn dlua_thread_allocator_live_state_count() -> ::core::ffi::c_int {
    THREAD_ALLOCATOR.with(|cell| unsafe { (*cell.get()).live as ::core::ffi::c_int })
}

#[cfg(test)]
mod tests {
    use super::dlua_AllocConfig;

    #[test]
    fn configured_tls_state_opens_and_closes() {
        let config = dlua_AllocConfig {
            max_bytes: 1024 * 1024,
            initial_chunk_bytes: 16 * 1024,
            max_retained_bytes_after_close: 64 * 1024,
        };

        unsafe {
            assert_eq!(super::dlua_thread_allocator_live_state_count(), 0);
            let state = crate::lauxlib::dluaL_newstate_with_alloc_config(&config);
            assert!(!state.is_null());
            assert_eq!(super::dlua_thread_allocator_live_state_count(), 1);
            crate::lstate::lua_close(state);
            assert_eq!(super::dlua_thread_allocator_live_state_count(), 0);
        }
    }
}
