// From third_party/google_benchmark_chrome/src/src/log.h

use crate::copies::lib::__ostream::basic_ostream::{
    op_shl_char_traits_i8, op_shl_char_traits_i8_i8_ptr, op_shl_i8_char_traits_i8,
    op_shl_i8_char_traits_i8_allocator_i8, ostream,
};
use crate::imports::clog;
use crate::lib::__string::char_traits::char_traits_i8;
use crate::lib::string::basic_string;
use crate::lib::string_view::basic_string_view;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LogType {
    pub out_: *mut ostream,
}

impl LogType {
    #[inline]
    pub unsafe fn new(out: *mut ostream) -> Self { Self { out_: out } }
}

/// FIXME: Add locking to output.
pub unsafe fn op_shl_i8_ptr(log: *mut LogType, value: *const *mut i8) -> *mut LogType {
    if !(*log).out_.is_null() {
        op_shl_char_traits_i8_i8_ptr((*log).out_, *value);
    }
    log
}

pub unsafe fn op_shl_i8(log: *mut LogType, value: *const i8) -> *mut LogType {
    if !(*log).out_.is_null() {
        op_shl_char_traits_i8((*log).out_, *value);
    }
    log
}

pub unsafe fn op_shl<const N: usize>(log: *mut LogType, value: *const [i8; N]) -> *mut LogType {
    if !(*log).out_.is_null() {
        op_shl_char_traits_i8_i8_ptr((*log).out_, value as *const i8);
    }
    log
}

pub unsafe fn op_shl_f64(log: *mut LogType, value: *const f64) -> *mut LogType {
    if !(*log).out_.is_null() {
        ostream::op_shl_f64((*log).out_, *value);
    }
    log
}

pub unsafe fn op_shl_i32(log: *mut LogType, value: *const i32) -> *mut LogType {
    if !(*log).out_.is_null() {
        ostream::op_shl_i32((*log).out_, *value);
    }
    log
}

pub unsafe fn op_shl_isize(log: *mut LogType, value: *const isize) -> *mut LogType {
    if !(*log).out_.is_null() {
        ostream::op_shl_isize((*log).out_, *value);
    }
    log
}

pub unsafe fn op_shl_string(log: *mut LogType, value: *const basic_string<i8>) -> *mut LogType {
    if !(*log).out_.is_null() {
        op_shl_i8_char_traits_i8_allocator_i8((*log).out_, value);
    }
    log
}

pub unsafe fn op_shl_string_view(
    log: *mut LogType,
    value: *const basic_string_view<i8, char_traits_i8>,
) -> *mut LogType {
    if !(*log).out_.is_null() {
        op_shl_i8_char_traits_i8((*log).out_, *value);
    }
    log
}

pub unsafe fn op_shl_usize(log: *mut LogType, value: *const usize) -> *mut LogType {
    if !(*log).out_.is_null() {
        ostream::op_shl_usize((*log).out_, *value);
    }
    log
}

#[inline]
pub unsafe fn LogLevel() -> *mut i32 { LogLevel_log_level.p() }

pub static LogLevel_log_level: rt::Global<i32> = rt::Global::new(0);

#[inline]
pub unsafe fn GetNullLogInstance() -> *mut LogType {
    if GetNullLogInstance_null_log_guard.begin() {
        *GetNullLogInstance_null_log.p() = LogType::new(std::ptr::null_mut::<ostream>());
        GetNullLogInstance_null_log_guard.end();
    }
    GetNullLogInstance_null_log.p()
}

pub static GetNullLogInstance_null_log: rt::Global<LogType> = rt::Global::zeroed();

pub static GetNullLogInstance_null_log_guard: rt::StaticGuard = rt::StaticGuard::new();

#[inline]
pub unsafe fn GetErrorLogInstance() -> *mut LogType {
    if GetErrorLogInstance_error_log_guard.begin() {
        *GetErrorLogInstance_error_log.p() = LogType::new(clog.p());
        GetErrorLogInstance_error_log_guard.end();
    }
    GetErrorLogInstance_error_log.p()
}

pub static GetErrorLogInstance_error_log: rt::Global<LogType> = rt::Global::zeroed();

pub static GetErrorLogInstance_error_log_guard: rt::StaticGuard = rt::StaticGuard::new();

#[inline]
pub unsafe fn GetLogInstanceForLevel(level_: i32) -> *mut LogType {
    if level_ <= *LogLevel() {
        return GetErrorLogInstance();
    }
    GetNullLogInstance()
}
