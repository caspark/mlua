use std::ffi::CStr;
use std::io::{self, BufRead, Read, Write};

unsafe fn cstr_bytes_or_null(ptr: *const ::core::ffi::c_char) -> &'static [u8] {
    if ptr.is_null() {
        b"(null)"
    } else {
        unsafe { CStr::from_ptr(ptr) }.to_bytes()
    }
}

unsafe fn write_stdout(ptr: *const ::core::ffi::c_char, len: usize) -> io::Result<()> {
    if len == 0 {
        return Ok(());
    }
    let bytes = unsafe { std::slice::from_raw_parts(ptr.cast::<u8>(), len) };
    io::stdout().lock().write_all(bytes)
}

fn flush_stdout() -> io::Result<()> {
    io::stdout().lock().flush()
}

unsafe fn write_stderr_cstr(ptr: *const ::core::ffi::c_char) -> io::Result<()> {
    io::stderr().lock().write_all(unsafe { cstr_bytes_or_null(ptr) })
}

unsafe fn write_stderr_fmt1(
    prefix: &'static [u8],
    arg: *const ::core::ffi::c_char,
    suffix: &'static [u8],
) -> io::Result<()> {
    let mut stderr = io::stderr().lock();
    stderr.write_all(prefix)?;
    stderr.write_all(unsafe { cstr_bytes_or_null(arg) })?;
    stderr.write_all(suffix)?;
    stderr.flush()
}

/// Mirrors Lua's `luai_writestring` default macro: write to stdout and ignore I/O errors.
#[inline]
pub unsafe fn lua_writestring(ptr: *const ::core::ffi::c_char, len: usize) {
    let _ignored_like_lua_c = unsafe { write_stdout(ptr, len) };
}

/// Mirrors Lua's `luai_writeline` default macro: write newline, flush stdout, ignore I/O errors.
#[inline]
pub unsafe fn lua_writeline() {
    let _ignored_like_lua_c = unsafe { write_stdout(b"\n".as_ptr().cast(), 1) };
    let _ignored_like_lua_c = flush_stdout();
}

/// Mirrors Lua's `luai_writestringerror` default macro: write to stderr and ignore I/O errors.
#[inline]
pub unsafe fn lua_writestringerror(ptr: *const ::core::ffi::c_char) {
    let _ignored_like_lua_c = unsafe { write_stderr_cstr(ptr) };
}

/// Mirrors Lua's `luai_writestringerror` default macro for one `%s`-style argument.
#[inline]
pub unsafe fn lua_writestringerror_fmt1(
    prefix: &'static [u8],
    arg: *const ::core::ffi::c_char,
    suffix: &'static [u8],
) {
    let _ignored_like_lua_c = unsafe { write_stderr_fmt1(prefix, arg, suffix) };
}

pub fn read_stdin_to_end() -> io::Result<Vec<u8>> {
    let mut data = Vec::new();
    io::stdin().lock().read_to_end(&mut data)?;
    Ok(data)
}

pub fn read_stdin_line(buffer: &mut [::core::ffi::c_char]) -> io::Result<bool> {
    if buffer.is_empty() {
        return Ok(true);
    }

    let mut line = Vec::new();
    let n = io::stdin().lock().read_until(b'\n', &mut line)?;
    if n == 0 {
        return Ok(false);
    }

    let max = buffer.len().saturating_sub(1);
    let len = line.len().min(max);
    for (dst, src) in buffer.iter_mut().take(len).zip(line.into_iter()) {
        *dst = src as ::core::ffi::c_char;
    }
    buffer[len] = 0;
    Ok(true)
}
