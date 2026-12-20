// Copyright 2026 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From experimental/redline/base/log.cc, experimental/redline/base/log.h

use crate::builtin::__va_list_tag;
use crate::imports::{abort, fflush, gettimeofday, localtime_r, stderr, strftime};
use crate::lib::__atomic::atomic::{__atomic_base_i32_0, __atomic_base_i32_1, atomic_i32};
use crate::lib::__atomic::memory_order::memory_order_relaxed;
use crate::lib::__atomic::support::__cxx_atomic_impl_i32;
use crate::lib::__atomic::support::c11::__cxx_atomic_base_impl_i32;
use crate::lib::__memory::allocator::allocator_i8;
use crate::lib::__mutex::mutex::mutex;
use crate::lib::mutex::scoped_lock_mutex;
use crate::lib::string::string;
use crate::lib::x86_64_linux_gnu::bits::stdio2::vsnprintf;
use crate::lib::x86_64_linux_gnu::bits::types::struct_timeval::timeval;
use crate::lib::x86_64_linux_gnu::bits::types::struct_tm::tm;

pub static g_log_level: rt::Global<atomic_i32> = rt::Global::new(atomic_i32 {
    base: __atomic_base_i32_1 {
        base: __atomic_base_i32_0 { __a_: __cxx_atomic_impl_i32 { base: __cxx_atomic_base_impl_i32 { __a_value: 1 } } },
    },
});

pub unsafe fn LogMutex() -> *mut mutex {
    if LogMutex_mutex_guard.begin() {
        *LogMutex_mutex.p() = rt::new_at(rt::operator_new(size_of::<mutex>()) as *mut mutex, mutex::new());
        LogMutex_mutex_guard.end();
    }
    *LogMutex_mutex.p()
}

pub static LogMutex_mutex: rt::Global<*mut mutex> = rt::Global::zeroed();

pub static LogMutex_mutex_guard: rt::StaticGuard = rt::StaticGuard::new();

pub unsafe fn LevelTag(level_: LogLevel) -> *const i8 {
    match level_ {
        log_level::kVerbose => return c"V".as_ptr(),
        log_level::kInfo => return c"I".as_ptr(),
        log_level::kWarning => return c"W".as_ptr(),
        log_level::kError => return c"E".as_ptr(),
        _ => {}
    }
    c"?".as_ptr()
}

pub unsafe fn FormatTimestamp(buffer: *mut i8, size: usize) {
    let mut tv = rt::room!(timeval);
    gettimeofday(&raw mut tv, std::ptr::null_mut::<rt::c_void>());
    let mut tm_buf = rt::room!(tm);
    localtime_r(&raw const tv.tv_sec, &raw mut tm_buf);
    let n = strftime(buffer, size, c"%H:%M:%S".as_ptr(), &raw const tm_buf);
    rt::snprintf(buffer.add(n), size.wrapping_sub(n), c".%03d".as_ptr(), rt::va!((tv.tv_usec / 1000) as i32));
}

pub unsafe fn SetLogLevel(level_: LogLevel) {
    __atomic_base_i32_0::store(&raw mut (*g_log_level.p()).base.base, level_, memory_order_relaxed);
}

pub unsafe fn GetLogLevel() -> LogLevel {
    __atomic_base_i32_0::load(&raw const (*g_log_level.p()).base.base, memory_order_relaxed)
}

pub unsafe fn LogV(level_: LogLevel, component: *const i8, format: *const i8, args: *mut __va_list_tag) {
    if level_ < __atomic_base_i32_0::load(&raw const (*g_log_level.p()).base.base, memory_order_relaxed) {
        return;
    }
    let mut message = rt::room!(string);
    StringPrintfV(&raw mut message, format, args);
    let _message = rt::guard(&raw mut message);
    rt::large!(timestamp, [i8; 32]);
    FormatTimestamp(timestamp as *mut i8, size_of::<[i8; 32]>());
    let mut guard = rt::room!(scoped_lock_mutex);
    scoped_lock_mutex::ctor(&raw mut guard, LogMutex());
    let _guard = rt::guard(&raw mut guard);
    rt::fprintf(
        *stderr.p(),
        c"[%s %s] [%s] %s\n".as_ptr(),
        rt::va!(timestamp as *mut i8, LevelTag(level_), component, string::c_str(&raw const message)),
    );
    fflush(*stderr.p());
}

pub unsafe fn Log(level_: LogLevel, component: *const i8, format: *const i8, va_: rt::Varargs) {
    let mut args = rt::room!([__va_list_tag; 1]);
    rt::va_start(&raw mut args as *mut rt::VaList, va_);
    LogV(level_, component, format, &raw mut args as *mut __va_list_tag);
}

pub unsafe fn Fatal(format: *const i8, va_: rt::Varargs) -> ! {
    let mut args = rt::room!([__va_list_tag; 1]);
    rt::va_start(&raw mut args as *mut rt::VaList, va_);
    let mut message = rt::room!(string);
    StringPrintfV(&raw mut message, format, &raw mut args as *mut __va_list_tag);
    let _message = rt::guard(&raw mut message);
    {
        let mut guard = rt::room!(scoped_lock_mutex);
        scoped_lock_mutex::ctor(&raw mut guard, LogMutex());
        let _guard = rt::guard(&raw mut guard);
        rt::fprintf(*stderr.p(), c"[FATAL] %s\n".as_ptr(), rt::va!(string::c_str(&raw const message)));
        fflush(*stderr.p());
    }
    abort()
}

pub unsafe fn StringPrintfV(ret: *mut string, format: *const i8, args: *mut __va_list_tag) {
    let mut copy = rt::room!([__va_list_tag; 1]);
    rt::va_copy(&raw mut copy as *mut rt::VaList, args as *mut rt::VaList);
    rt::large!(stack_buffer, [i8; 512]);
    let needed =
        vsnprintf(stack_buffer as *mut i8, size_of::<[i8; 512]>(), format, &raw mut copy as *mut __va_list_tag);
    if needed < 0 {
        string::ctor(ret);
        return;
    }
    if (needed as usize) < size_of::<[i8; 512]>() {
        string::ctor_i8_ptr(ret, stack_buffer as *const i8, needed as usize, rt::zeroed!(allocator_i8));
        return;
    }
    string::ctor_0_usize(ret, (needed as usize).wrapping_add(1), 0, rt::zeroed!(allocator_i8));
    let _result = rt::guard(ret);
    vsnprintf(string::data(ret), string::size(ret), format, args);
    string::resize(ret, needed as usize);
    _result.forget();
}

pub unsafe fn StringPrintf(ret: *mut string, format: *const i8, va_: rt::Varargs) {
    let mut args = rt::room!([__va_list_tag; 1]);
    rt::va_start(&raw mut args as *mut rt::VaList, va_);
    StringPrintfV(ret, format, &raw mut args as *mut __va_list_tag);
    let _result = rt::guard(ret);
    _result.forget();
}

pub type LogLevel = i32;
pub mod log_level {
    pub const kVerbose: i32 = 0;
    pub const kInfo: i32 = 1;
    pub const kWarning: i32 = 2;
    pub const kError: i32 = 3;
}
