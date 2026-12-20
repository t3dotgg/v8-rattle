// Copyright 2026 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From experimental/redline/base/log.cc, experimental/redline/base/log.h

use crate::builtin::__va_list_tag;
use crate::imports::{abort, fflush, gettimeofday, localtime_r, stderr, strftime};
use crate::lib::__atomic::atomic::{__Cr___atomic_base_65f19, __Cr___atomic_base_b8bb1, atomic_i32};
use crate::lib::__atomic::memory_order::memory_order_relaxed;
use crate::lib::__atomic::support::__cxx_atomic_impl;
use crate::lib::__atomic::support::c11::__Cr___cxx_atomic_base_impl_4cd1b;
use crate::lib::__memory::allocator::allocator;
use crate::lib::__mutex::mutex::mutex;
use crate::lib::mutex::scoped_lock_mutex;
use crate::lib::string::basic_string;
use crate::lib::x86_64_linux_gnu::bits::stdio2::vsnprintf;
use crate::lib::x86_64_linux_gnu::bits::types::struct_timeval::timeval;
use crate::lib::x86_64_linux_gnu::bits::types::struct_tm::tm;

pub static g_log_level: rt::Global<atomic_i32> = rt::Global::new(atomic_i32 {
    base: __Cr___atomic_base_b8bb1::<i32> {
        base: __Cr___atomic_base_65f19::<i32, __Cr___cxx_atomic_base_impl_4cd1b<i32>> {
            __a_: __cxx_atomic_impl::<i32, __Cr___cxx_atomic_base_impl_4cd1b<i32>> {
                base: __Cr___cxx_atomic_base_impl_4cd1b::<i32> { __a_value: 1 },
                _of: std::marker::PhantomData,
            },
            _of: std::marker::PhantomData,
        },
    },
    _of: std::marker::PhantomData,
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

/// Minimum level that is printed. Defaults to kInfo.
pub unsafe fn SetLogLevel(level_: LogLevel) {
    <__Cr___atomic_base_65f19<i32>>::store(&raw mut (*g_log_level.p()).base.base, level_, memory_order_relaxed);
}

pub unsafe fn GetLogLevel() -> LogLevel {
    <__Cr___atomic_base_65f19<i32>>::__Cr_load_memory_order_const_a0a8f(
        &raw const (*g_log_level.p()).base.base,
        memory_order_relaxed,
    )
}

pub unsafe fn LogV(level_: LogLevel, component: *const i8, format: *const i8, args: *mut __va_list_tag) {
    if level_
        < <__Cr___atomic_base_65f19<i32>>::__Cr_load_memory_order_const_a0a8f(
            &raw const (*g_log_level.p()).base.base,
            memory_order_relaxed,
        )
    {
        return;
    }
    rt::local!(message, basic_string<i8>);
    StringPrintfV(message, format, args);
    let _message = rt::guard(message);
    rt::local!(timestamp, [i8; 32]);
    FormatTimestamp(timestamp as *mut i8, size_of::<[i8; 32]>());
    rt::local!(guard, scoped_lock_mutex);
    scoped_lock_mutex::ctor(guard, LogMutex());
    let _guard = rt::guard(guard);
    rt::fprintf(
        *stderr.p(),
        c"[%s %s] [%s] %s\n".as_ptr(),
        rt::va!(timestamp as *mut i8, LevelTag(level_), component, <basic_string<i8>>::__Cr_c_str_const_e0295(message)),
    );
    fflush(*stderr.p());
}

/// Thread-safe, printf-style logging to stderr with a timestamp and a
/// component label, e.g. "[12:34:56.789] [REPRL] message".
pub unsafe fn Log(level_: LogLevel, component: *const i8, format: *const i8, va_: rt::Varargs) {
    let mut args = rt::room!([__va_list_tag; 1]);
    rt::va_start(&raw mut args as *mut rt::VaList, va_);
    LogV(level_, component, format, &raw mut args as *mut __va_list_tag);
}

pub unsafe fn Fatal(format: *const i8, va_: rt::Varargs) -> ! {
    let mut args = rt::room!([__va_list_tag; 1]);
    rt::va_start(&raw mut args as *mut rt::VaList, va_);
    rt::local!(message, basic_string<i8>);
    StringPrintfV(message, format, &raw mut args as *mut __va_list_tag);
    let _message = rt::guard(message);
    {
        rt::local!(guard, scoped_lock_mutex);
        scoped_lock_mutex::ctor(guard, LogMutex());
        let _guard = rt::guard(guard);
        rt::fprintf(
            *stderr.p(),
            c"[FATAL] %s\n".as_ptr(),
            rt::va!(<basic_string<i8>>::__Cr_c_str_const_e0295(message)),
        );
        fflush(*stderr.p());
    }
    abort()
}

pub unsafe fn StringPrintfV(ret: *mut basic_string<i8>, format: *const i8, args: *mut __va_list_tag) {
    let mut copy = rt::room!([__va_list_tag; 1]);
    rt::va_copy(&raw mut copy as *mut rt::VaList, args as *mut rt::VaList);
    rt::local!(stack_buffer, [i8; 512]);
    let needed =
        vsnprintf(stack_buffer as *mut i8, size_of::<[i8; 512]>(), format, &raw mut copy as *mut __va_list_tag);
    if needed < 0 {
        <basic_string<i8>>::ctor(ret);
        return;
    }
    if (needed as usize) < size_of::<[i8; 512]>() {
        <basic_string<i8>>::ctor_i8_ptr(ret, stack_buffer as *const i8, needed as usize, rt::zeroed!(allocator<i8>));
        return;
    }
    <basic_string<i8>>::ctor_0_usize_i8_allocator_i8_ref_1051(
        ret,
        (needed as usize).wrapping_add(1),
        0,
        rt::zeroed!(allocator<i8>),
    );
    let _result = rt::guard(ret);
    vsnprintf(<basic_string<i8>>::__Cr_data_2ff9e(ret), <basic_string<i8>>::__Cr_size_const_a6eef(ret), format, args);
    <basic_string<i8>>::__Cr_resize_usize_e5ae4(ret, needed as usize);
    core::mem::forget(_result);
}

/// printf into a std::string.
pub unsafe fn StringPrintf(ret: *mut basic_string<i8>, format: *const i8, va_: rt::Varargs) {
    let mut args = rt::room!([__va_list_tag; 1]);
    rt::va_start(&raw mut args as *mut rt::VaList, va_);
    StringPrintfV(ret, format, &raw mut args as *mut __va_list_tag);
    let _result = rt::guard(ret);
    core::mem::forget(_result);
}

pub type LogLevel = i32;
pub mod log_level {
    pub const kVerbose: i32 = 0;
    pub const kInfo: i32 = 1;
    pub const kWarning: i32 = 2;
    pub const kError: i32 = 3;
}
