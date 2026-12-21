// Copyright 2026 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From experimental/redline/base/log.cc, experimental/redline/base/log.h

use std::marker::PhantomData;
use std::ptr;
use crate::builtin::__va_list_tag;
use crate::experimental::redline::copies::lib::mutex::scoped_lock;
use crate::imports::{abort, fflush, gettimeofday, localtime_r, stderr, strftime};
use crate::lib::atomic::{
    AtomicBaseFalse, MEMORY_ORDER_RELAXED, __atomic_base, __cxx_atomic_base_impl, __cxx_atomic_impl, atomic,
};
use crate::lib::memory::allocator;
use crate::lib::mutex::mutex;
use crate::lib::string::string;
use crate::lib::x86_64_linux_gnu::bits::stdio2::vsnprintf;
use crate::lib::x86_64_linux_gnu::bits::types::struct_timeval::timeval;
use crate::lib::x86_64_linux_gnu::bits::types::struct_tm::tm;
use rt::{Place as _, Ptr, Text as _};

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

pub static G_LOG_LEVEL: rt::Global<atomic<i32, __atomic_base<i32>>> =
    rt::Global::new(atomic::<i32, __atomic_base<i32>> {
        base: __atomic_base::<i32> {
            base: AtomicBaseFalse::<i32, __cxx_atomic_base_impl<i32>> {
                __a: __cxx_atomic_impl::<i32, __cxx_atomic_base_impl<i32>> {
                    base: __cxx_atomic_base_impl::<i32> { __a_value: 1 },
                    _of: PhantomData,
                },
                _of: PhantomData,
            },
        },
        _of: PhantomData,
    });

pub unsafe fn log_mutex() -> Ptr<mutex> {
    if LOG_MUTEX_MUTEX_GUARD.begin() {
        *LOG_MUTEX_MUTEX.p().m() = rt::new_at(rt::operator_new(size_of::<mutex>()).cast::<mutex>(), mutex::new());
        LOG_MUTEX_MUTEX_GUARD.end();
    }
    *LOG_MUTEX_MUTEX.p()
}

pub static LOG_MUTEX_MUTEX: rt::Global<Ptr<mutex>> = rt::Global::zeroed();

pub static LOG_MUTEX_MUTEX_GUARD: rt::StaticGuard = rt::StaticGuard::new();

pub unsafe fn level_tag(level_: LogLevel) -> Ptr<i8> {
    match level_ {
        LogLevel::Verbose => c"V".p(),
        LogLevel::Info => c"I".p(),
        LogLevel::Warning => c"W".p(),
        LogLevel::Error => c"E".p(),
    }
}

pub unsafe fn format_timestamp(buffer: Ptr<i8>, size: usize) {
    let mut tv = rt::room!(timeval);
    gettimeofday(tv.p().raw(), ptr::null_mut());
    let mut tm_buf = rt::room!(tm);
    localtime_r(tv.tv_sec.p().raw(), tm_buf.p().raw());
    let n = strftime(buffer.raw(), size, c"%H:%M:%S".as_ptr(), tm_buf.p().raw());
    rt::snprintf(buffer.add(n), size.wrapping_sub(n), c".%03d".p(), rt::va!((tv.tv_usec / 1000) as i32));
}

/// Minimum level that is printed. Defaults to kInfo.
pub unsafe fn set_log_level(level_: LogLevel) { G_LOG_LEVEL.p().store(level_ as i32, MEMORY_ORDER_RELAXED); }

pub unsafe fn get_log_level() -> LogLevel { LogLevel::from_raw(G_LOG_LEVEL.p().load(MEMORY_ORDER_RELAXED)) }

pub unsafe fn log_v(level_: LogLevel, component: Ptr<i8>, format: Ptr<i8>, args: Ptr<__va_list_tag>) {
    if (level_ as i32) < G_LOG_LEVEL.p().load(MEMORY_ORDER_RELAXED) {
        return;
    }
    rt::object!(string, message = string_printf_v(format, args));
    rt::local!(timestamp, [i8; 32]);
    format_timestamp(timestamp.cast(), rt::len(timestamp));
    rt::object!(guard = scoped_lock::construct(log_mutex()));
    rt::fprintf(
        *stderr.p(),
        c"[%s %s] [%s] %s\n".p(),
        rt::va!(timestamp.cast::<i8>(), level_tag(level_), component, message.c_str()),
    );
    fflush((*stderr.p()).raw());
}

/// Thread-safe, printf-style logging to stderr with a timestamp and a
/// component label, e.g. "[12:34:56.789] [REPRL] message".
pub unsafe fn log(level_: LogLevel, component: Ptr<i8>, format: Ptr<i8>, va_: rt::Varargs) {
    let mut args = rt::room!([__va_list_tag; 1]);
    rt::va_start(args.p().cast::<rt::VaList>(), va_);
    log_v(level_, component, format, args.p().cast());
}

pub unsafe fn fatal(format: Ptr<i8>, va_: rt::Varargs) -> ! {
    let mut args = rt::room!([__va_list_tag; 1]);
    rt::va_start(args.p().cast::<rt::VaList>(), va_);
    rt::object!(string, message = string_printf_v(format, args.p().cast()));
    {
        rt::object!(guard = scoped_lock::construct(log_mutex()));
        rt::fprintf(*stderr.p(), c"[FATAL] %s\n".p(), rt::va!(message.c_str()));
        fflush((*stderr.p()).raw());
    }
    abort()
}

pub unsafe fn string_printf_v(ret: Ptr<string>, format: Ptr<i8>, args: Ptr<__va_list_tag>) {
    let mut copy = rt::room!([__va_list_tag; 1]);
    rt::va_copy(copy.p().cast::<rt::VaList>(), args.cast::<rt::VaList>());
    rt::local!(stack_buffer, [i8; 512]);
    let needed = vsnprintf(
        stack_buffer.raw() as *mut i8,
        rt::len(stack_buffer),
        format.raw(),
        copy.p().raw() as *mut __va_list_tag,
    );
    if needed < 0 {
        *ret.m() = string::new();
        return;
    }
    if (needed as usize) < rt::len(stack_buffer) {
        *ret.m() = string::with_value_and_n(stack_buffer.cast(), needed as usize, rt::zeroed!(allocator<i8>));
        return;
    }
    *ret.m() = string::with_n(needed as usize + 1, 0, rt::zeroed!(allocator<i8>));
    let _result = rt::guard(ret);
    vsnprintf(ret.data_mut().raw(), ret.size(), format.raw(), args.raw());
    ret.resize(needed as usize);
    core::mem::forget(_result);
}

/// printf into a std::string.
pub unsafe fn string_printf(ret: Ptr<string>, format: Ptr<i8>, va_: rt::Varargs) {
    let mut args = rt::room!([__va_list_tag; 1]);
    rt::va_start(args.p().cast::<rt::VaList>(), va_);
    string_printf_v(ret, format, args.p().cast());
    let _result = rt::guard(ret);
    core::mem::forget(_result);
}
