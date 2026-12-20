// Copyright 2026 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From experimental/redline/base/log.cc, experimental/redline/base/log.h

use crate::builtin::__va_list_tag;
use crate::experimental::redline::copies::lib::mutex::scoped_lock;
use crate::imports::{abort, fflush, gettimeofday, localtime_r, stderr, strftime};
use crate::lib::atomic::{
    AtomicBaseTrue, MEMORY_ORDER_RELAXED, __atomic_base, __cxx_atomic_base_impl, __cxx_atomic_impl, atomic,
};
use crate::lib::memory::allocator;
use crate::lib::mutex::mutex;
use crate::lib::string::string;
use crate::lib::x86_64_linux_gnu::bits::stdio2::vsnprintf;
use crate::lib::x86_64_linux_gnu::bits::types::struct_timeval::timeval;
use crate::lib::x86_64_linux_gnu::bits::types::struct_tm::tm;

impl LogLevel {
    // The one with this number. There has to be one.
    #[inline(always)]
    pub const fn from_raw(number: i32) -> Self {
        if number < Self::Verbose as i32 || number > Self::Error as i32 {
            rt::no_enumerator();
        }
        unsafe { std::mem::transmute(number) }
    }
}

#[repr(i32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum LogLevel {
    Verbose = 0,
    Info = 1,
    Warning = 2,
    Error = 3,
}

macro_rules! redline_warn {
    ($component:expr, $a:expr, $a_2:expr) => {
        crate::experimental::redline::base::log::log(
            crate::experimental::redline::base::log::LogLevel::Warning,
            $component,
            $a,
            rt::va!($a_2),
        )
    };
}
pub(crate) use redline_warn;

macro_rules! redline_error {
    ($component:expr, $a:expr, $a_2:expr) => {
        crate::experimental::redline::base::log::log(
            crate::experimental::redline::base::log::LogLevel::Error,
            $component,
            $a,
            rt::va!($a_2),
        )
    };
}
pub(crate) use redline_error;

pub static G_LOG_LEVEL: rt::Global<atomic<i32, AtomicBaseTrue<i32>>> =
    rt::Global::new(atomic::<i32, AtomicBaseTrue<i32>> {
        base: AtomicBaseTrue::<i32> {
            base: __atomic_base::<i32, __cxx_atomic_base_impl<i32>> {
                __a: __cxx_atomic_impl::<i32, __cxx_atomic_base_impl<i32>> {
                    base: __cxx_atomic_base_impl::<i32> { __a_value: 1 },
                    _of: std::marker::PhantomData,
                },
                _of: std::marker::PhantomData,
            },
        },
        _of: std::marker::PhantomData,
    });

pub unsafe fn log_mutex() -> *mut mutex {
    if LOG_MUTEX_MUTEX_GUARD.begin() {
        *LOG_MUTEX_MUTEX.p() = rt::new_at(rt::operator_new(size_of::<mutex>()) as *mut mutex, mutex::new());
        LOG_MUTEX_MUTEX_GUARD.end();
    }
    *LOG_MUTEX_MUTEX.p()
}

pub static LOG_MUTEX_MUTEX: rt::Global<*mut mutex> = rt::Global::zeroed();

pub static LOG_MUTEX_MUTEX_GUARD: rt::StaticGuard = rt::StaticGuard::new();

pub unsafe fn level_tag(level_: LogLevel) -> *const i8 {
    match level_ {
        LogLevel::Verbose => c"V".as_ptr(),
        LogLevel::Info => c"I".as_ptr(),
        LogLevel::Warning => c"W".as_ptr(),
        LogLevel::Error => c"E".as_ptr(),
    }
}

pub unsafe fn format_timestamp(buffer: *mut i8, size: usize) {
    let mut tv = rt::room!(timeval);
    gettimeofday(&raw mut tv, std::ptr::null_mut::<rt::c_void>());
    let mut tm_buf = rt::room!(tm);
    localtime_r(&raw const tv.tv_sec, &raw mut tm_buf);
    let n = strftime(buffer, size, c"%H:%M:%S".as_ptr(), &raw const tm_buf);
    rt::snprintf(buffer.add(n), size.wrapping_sub(n), c".%03d".as_ptr(), rt::va!((tv.tv_usec / 1000) as i32));
}

/// Minimum level that is printed. Defaults to kInfo.
pub unsafe fn set_log_level(level_: LogLevel) {
    __atomic_base::<i32, __cxx_atomic_base_impl<i32>>::store(
        &raw mut (*G_LOG_LEVEL.p()).base.base,
        level_ as i32,
        MEMORY_ORDER_RELAXED,
    );
}

pub unsafe fn get_log_level() -> LogLevel {
    LogLevel::from_raw(__atomic_base::<i32, __cxx_atomic_base_impl<i32>>::load(
        &raw const (*G_LOG_LEVEL.p()).base.base,
        MEMORY_ORDER_RELAXED,
    ))
}

pub unsafe fn log_v(level_: LogLevel, component: *const i8, format: *const i8, args: *mut __va_list_tag) {
    if (level_ as i32)
        < __atomic_base::<i32, __cxx_atomic_base_impl<i32>>::load(
            &raw const (*G_LOG_LEVEL.p()).base.base,
            MEMORY_ORDER_RELAXED,
        )
    {
        return;
    }
    rt::object!(string, message = string_printf_v(format, args));
    rt::local!(timestamp, [i8; 32]);
    format_timestamp(timestamp as *mut i8, rt::len(timestamp));
    rt::object!(guard = scoped_lock::construct(log_mutex()));
    rt::fprintf(
        *stderr.p(),
        c"[%s %s] [%s] %s\n".as_ptr(),
        rt::va!(timestamp as *mut i8, level_tag(level_), component, string::c_str(message)),
    );
    fflush(*stderr.p());
}

/// Thread-safe, printf-style logging to stderr with a timestamp and a
/// component label, e.g. "[12:34:56.789] [REPRL] message".
pub unsafe fn log(level_: LogLevel, component: *const i8, format: *const i8, va_: rt::Varargs) {
    let mut args = rt::room!([__va_list_tag; 1]);
    rt::va_start(&raw mut args as *mut rt::VaList, va_);
    log_v(level_, component, format, &raw mut args as *mut __va_list_tag);
}

pub unsafe fn fatal(format: *const i8, va_: rt::Varargs) -> ! {
    let mut args = rt::room!([__va_list_tag; 1]);
    rt::va_start(&raw mut args as *mut rt::VaList, va_);
    rt::object!(string, message = string_printf_v(format, &raw mut args as *mut __va_list_tag));
    {
        rt::object!(guard = scoped_lock::construct(log_mutex()));
        rt::fprintf(*stderr.p(), c"[FATAL] %s\n".as_ptr(), rt::va!(string::c_str(message)));
        fflush(*stderr.p());
    }
    abort()
}

pub unsafe fn string_printf_v(ret: *mut string, format: *const i8, args: *mut __va_list_tag) {
    let mut copy = rt::room!([__va_list_tag; 1]);
    rt::va_copy(&raw mut copy as *mut rt::VaList, args as *mut rt::VaList);
    rt::local!(stack_buffer, [i8; 512]);
    let needed = vsnprintf(stack_buffer as *mut i8, rt::len(stack_buffer), format, &raw mut copy as *mut __va_list_tag);
    if needed < 0 {
        *ret = string::new();
        return;
    }
    if (needed as usize) < rt::len(stack_buffer) {
        *ret = string::with_s_and_n(stack_buffer as *const i8, needed as usize, rt::zeroed!(allocator<i8>));
        return;
    }
    *ret = string::with_n(needed as usize + 1, 0, rt::zeroed!(allocator<i8>));
    let _result = rt::guard(ret);
    vsnprintf(string::data_mut(ret), string::size(ret), format, args);
    string::resize(ret, needed as usize);
    core::mem::forget(_result);
}

/// printf into a std::string.
pub unsafe fn string_printf(ret: *mut string, format: *const i8, va_: rt::Varargs) {
    let mut args = rt::room!([__va_list_tag; 1]);
    rt::va_start(&raw mut args as *mut rt::VaList, va_);
    string_printf_v(ret, format, &raw mut args as *mut __va_list_tag);
    let _result = rt::guard(ret);
    core::mem::forget(_result);
}
