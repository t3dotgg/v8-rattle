// From third_party/google_benchmark_chrome/src/src/log.h

use crate::imports::clog;
use crate::lib::ostream::{ostream, print_str, print_string, print_string_view};
use crate::lib::string::{CharTraitsI8, string};
use crate::lib::string_view::string_view;
use crate::src::base::logging::Shl;
use crate::src::base::string_format::OpShl;
use rt::{Place as _, Ptr, Text as _};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LogType {
    pub out: Ptr<ostream>,
}

impl LogType {
    #[inline]
    pub unsafe fn new(out: Ptr<ostream>) -> Self { Self { out } }
}

/// FIXME: Add locking to output.
pub unsafe fn shl_2<Tp: Copy>(log: Ptr<LogType>, value: Ptr<Tp>) -> Ptr<LogType>
where
    Ptr<ostream>: OpShl<Tp, CharTraitsI8>,
{
    if !log.out.is_null() {
        <Ptr<ostream> as OpShl<Tp, CharTraitsI8>>::op_shl(log.out, *value);
    }
    log
}

pub unsafe fn shl_i8<const N: usize>(log: Ptr<LogType>, value: Ptr<[i8; N]>) -> Ptr<LogType> {
    if !log.out.is_null() {
        print_str(log.out, value.cast());
    }
    log
}

pub unsafe fn shl<Tp: Copy>(log: Ptr<LogType>, value: Ptr<Tp>) -> Ptr<LogType>
where
    ostream: Shl<Tp>,
{
    if !log.out.is_null() {
        <ostream as Shl<Tp>>::shl(&log.out, *value);
    }
    log
}

pub unsafe fn shl_string(log: Ptr<LogType>, value: Ptr<string>) -> Ptr<LogType> {
    if !log.out.is_null() {
        print_string(log.out, value);
    }
    log
}

pub unsafe fn shl_string_view(log: Ptr<LogType>, value: Ptr<string_view>) -> Ptr<LogType> {
    if !log.out.is_null() {
        print_string_view(log.out, *value);
    }
    log
}

#[inline]
pub unsafe fn log_level() -> Ptr<i32> { LOG_LEVEL.p() }

pub static LOG_LEVEL: rt::Global<i32> = rt::Global::new(0);

#[inline]
pub unsafe fn get_null_log_instance() -> Ptr<LogType> {
    if NULL_LOG_GUARD.begin() {
        *NULL_LOG.p().m() = LogType::new(Ptr::null());
        NULL_LOG_GUARD.end();
    }
    NULL_LOG.p()
}

pub static NULL_LOG: rt::Global<LogType> = rt::Global::zeroed();

pub static NULL_LOG_GUARD: rt::StaticGuard = rt::StaticGuard::new();

#[inline]
pub unsafe fn get_error_log_instance() -> Ptr<LogType> {
    if ERROR_LOG_GUARD.begin() {
        *ERROR_LOG.p().m() = LogType::new(clog.p());
        ERROR_LOG_GUARD.end();
    }
    ERROR_LOG.p()
}

pub static ERROR_LOG: rt::Global<LogType> = rt::Global::zeroed();

pub static ERROR_LOG_GUARD: rt::StaticGuard = rt::StaticGuard::new();

#[inline]
pub unsafe fn get_log_instance_for_level(level_: i32) -> Ptr<LogType> {
    if level_ <= *log_level() {
        return get_error_log_instance();
    }
    get_null_log_instance()
}

// clang-format off
macro_rules! bm_vlog {
    ($x:expr, $x_2:expr) => {
        crate::third_party::google_benchmark_chrome::src::src::log::shl_i8::<4>(
            crate::third_party::google_benchmark_chrome::src::src::log::shl::<i32>(
                crate::third_party::google_benchmark_chrome::src::src::log::shl_i8::<8>(
                    crate::third_party::google_benchmark_chrome::src::src::log::get_log_instance_for_level($x),
                    Ptr::new(rt::literal(b"-- LOG(\0")),
                ),
                $x_2,
            ),
            Ptr::new(rt::literal(b"): \0")),
        )
    };
}
pub(crate) use bm_vlog;
