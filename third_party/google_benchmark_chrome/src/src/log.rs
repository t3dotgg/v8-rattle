// From third_party/google_benchmark_chrome/src/src/log.h

use crate::imports::clog;
use crate::lib::ostream::{Shl, basic_ostream, print_i8, print_str, print_string, print_string_view};
use crate::lib::string::{CharTraitsI8, basic_string};
use crate::lib::string_view::basic_string_view;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LogType {
    pub out: *mut basic_ostream,
}

impl LogType {
    #[inline]
    pub unsafe fn new(out: *mut basic_ostream) -> Self { Self { out } }
}

/// FIXME: Add locking to output.
pub unsafe fn shl_i8_ptr(log: *mut LogType, value: *const *mut i8) -> *mut LogType {
    if !(*log).out.is_null() {
        print_str((*log).out, *value);
    }
    log
}

pub unsafe fn shl_i8(log: *mut LogType, value: *const i8) -> *mut LogType {
    if !(*log).out.is_null() {
        print_i8((*log).out, *value);
    }
    log
}

pub unsafe fn shl_i8_array<const N: usize>(log: *mut LogType, value: *const [i8; N]) -> *mut LogType {
    if !(*log).out.is_null() {
        print_str((*log).out, value as *const i8);
    }
    log
}

pub unsafe fn shl<Tp: Copy>(log: *mut LogType, value: *const Tp) -> *mut LogType
where
    basic_ostream: Shl<Tp>,
{
    if !(*log).out.is_null() {
        <basic_ostream as Shl<Tp>>::shl((*log).out, *value);
    }
    log
}

pub unsafe fn shl_string(log: *mut LogType, value: *const basic_string<i8>) -> *mut LogType {
    if !(*log).out.is_null() {
        print_string((*log).out, value);
    }
    log
}

pub unsafe fn shl_string_view(log: *mut LogType, value: *const basic_string_view<i8, CharTraitsI8>) -> *mut LogType {
    if !(*log).out.is_null() {
        print_string_view((*log).out, *value);
    }
    log
}

#[inline]
pub unsafe fn log_level() -> *mut i32 { LOG_LEVEL.p() }

pub static LOG_LEVEL: rt::Global<i32> = rt::Global::new(0);

#[inline]
pub unsafe fn get_null_log_instance() -> *mut LogType {
    if NULL_LOG_GUARD.begin() {
        *NULL_LOG.p() = LogType::new(std::ptr::null_mut::<basic_ostream>());
        NULL_LOG_GUARD.end();
    }
    NULL_LOG.p()
}

pub static NULL_LOG: rt::Global<LogType> = rt::Global::zeroed();

pub static NULL_LOG_GUARD: rt::StaticGuard = rt::StaticGuard::new();

#[inline]
pub unsafe fn get_error_log_instance() -> *mut LogType {
    if ERROR_LOG_GUARD.begin() {
        *ERROR_LOG.p() = LogType::new(clog.p());
        ERROR_LOG_GUARD.end();
    }
    ERROR_LOG.p()
}

pub static ERROR_LOG: rt::Global<LogType> = rt::Global::zeroed();

pub static ERROR_LOG_GUARD: rt::StaticGuard = rt::StaticGuard::new();

#[inline]
pub unsafe fn get_log_instance_for_level(level_: i32) -> *mut LogType {
    if level_ <= *log_level() {
        return get_error_log_instance();
    }
    get_null_log_instance()
}

// clang-format off
macro_rules! bm_vlog {
    ($x:expr, $x_2:expr) => {
        crate::third_party::google_benchmark_chrome::src::src::log::shl_i8_array::<4>(
            crate::third_party::google_benchmark_chrome::src::src::log::shl::<i32>(
                crate::third_party::google_benchmark_chrome::src::src::log::shl_i8_array::<8>(
                    crate::third_party::google_benchmark_chrome::src::src::log::get_log_instance_for_level($x),
                    rt::literal(b"-- LOG(\0"),
                ),
                $x_2,
            ),
            rt::literal(b"): \0"),
        )
    };
}
pub(crate) use bm_vlog;
