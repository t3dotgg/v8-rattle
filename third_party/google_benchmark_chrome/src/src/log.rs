// From third_party/google_benchmark_chrome/src/src/log.h

use crate::imports::clog;
use crate::lib::__ostream::basic_ostream::{
    op_shl_char_traits_i8, op_shl_char_traits_i8_i8_ptr, op_shl_i8_char_traits_i8,
    op_shl_i8_char_traits_i8_allocator_i8, ostream,
};
use crate::lib::string::string;
use crate::lib::string_view::string_view;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LogType {
    pub out_: *mut ostream,
}

impl LogType {
    #[inline]
    pub unsafe fn new(out: *mut ostream) -> Self { Self { out_: out } }
}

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

pub unsafe fn internal_op_shl_i8_array_LogType_ref_i8_array_ref_32_95c61(
    log: *mut LogType,
    value: *const [i8; 107],
) -> *mut LogType {
    if !(*log).out_.is_null() {
        op_shl_char_traits_i8_i8_ptr((*log).out_, value as *const i8);
    }
    log
}

pub unsafe fn internal_op_shl_i8_array_LogType_ref_i8_array_ref_32_5d1e3(
    log: *mut LogType,
    value: *const [i8; 10],
) -> *mut LogType {
    if !(*log).out_.is_null() {
        op_shl_char_traits_i8_i8_ptr((*log).out_, value as *const i8);
    }
    log
}

pub unsafe fn internal_op_shl_i8_array_LogType_ref_i8_array_ref_32_791d1(
    log: *mut LogType,
    value: *const [i8; 11],
) -> *mut LogType {
    if !(*log).out_.is_null() {
        op_shl_char_traits_i8_i8_ptr((*log).out_, value as *const i8);
    }
    log
}

pub unsafe fn internal_op_shl_i8_array_LogType_ref_i8_array_ref_32_c89a9(
    log: *mut LogType,
    value: *const [i8; 12],
) -> *mut LogType {
    if !(*log).out_.is_null() {
        op_shl_char_traits_i8_i8_ptr((*log).out_, value as *const i8);
    }
    log
}

pub unsafe fn internal_op_shl_i8_array_LogType_ref_i8_array_ref_32_45719(
    log: *mut LogType,
    value: *const [i8; 13],
) -> *mut LogType {
    if !(*log).out_.is_null() {
        op_shl_char_traits_i8_i8_ptr((*log).out_, value as *const i8);
    }
    log
}

pub unsafe fn internal_op_shl_i8_array_LogType_ref_i8_array_ref_32_84ce5(
    log: *mut LogType,
    value: *const [i8; 15],
) -> *mut LogType {
    if !(*log).out_.is_null() {
        op_shl_char_traits_i8_i8_ptr((*log).out_, value as *const i8);
    }
    log
}

pub unsafe fn internal_op_shl_i8_array_LogType_ref_i8_array_ref_32_46c7d(
    log: *mut LogType,
    value: *const [i8; 16],
) -> *mut LogType {
    if !(*log).out_.is_null() {
        op_shl_char_traits_i8_i8_ptr((*log).out_, value as *const i8);
    }
    log
}

pub unsafe fn internal_op_shl_i8_array_LogType_ref_i8_array_ref_32_49550(
    log: *mut LogType,
    value: *const [i8; 20],
) -> *mut LogType {
    if !(*log).out_.is_null() {
        op_shl_char_traits_i8_i8_ptr((*log).out_, value as *const i8);
    }
    log
}

pub unsafe fn internal_op_shl_i8_array_LogType_ref_i8_array_ref_32_b8afa(
    log: *mut LogType,
    value: *const [i8; 25],
) -> *mut LogType {
    if !(*log).out_.is_null() {
        op_shl_char_traits_i8_i8_ptr((*log).out_, value as *const i8);
    }
    log
}

pub unsafe fn internal_op_shl_i8_array_LogType_ref_i8_array_ref_32_31e6a(
    log: *mut LogType,
    value: *const [i8; 2],
) -> *mut LogType {
    if !(*log).out_.is_null() {
        op_shl_char_traits_i8_i8_ptr((*log).out_, value as *const i8);
    }
    log
}

pub unsafe fn internal_op_shl_i8_array_LogType_ref_i8_array_ref_32_735df(
    log: *mut LogType,
    value: *const [i8; 30],
) -> *mut LogType {
    if !(*log).out_.is_null() {
        op_shl_char_traits_i8_i8_ptr((*log).out_, value as *const i8);
    }
    log
}

pub unsafe fn internal_op_shl_i8_array_LogType_ref_i8_array_ref_32_343fc(
    log: *mut LogType,
    value: *const [i8; 35],
) -> *mut LogType {
    if !(*log).out_.is_null() {
        op_shl_char_traits_i8_i8_ptr((*log).out_, value as *const i8);
    }
    log
}

pub unsafe fn internal_op_shl_i8_array_LogType_ref_i8_array_ref_32_6ba68(
    log: *mut LogType,
    value: *const [i8; 37],
) -> *mut LogType {
    if !(*log).out_.is_null() {
        op_shl_char_traits_i8_i8_ptr((*log).out_, value as *const i8);
    }
    log
}

pub unsafe fn internal_op_shl_i8_array_LogType_ref_i8_array_ref_32_2ad86(
    log: *mut LogType,
    value: *const [i8; 39],
) -> *mut LogType {
    if !(*log).out_.is_null() {
        op_shl_char_traits_i8_i8_ptr((*log).out_, value as *const i8);
    }
    log
}

pub unsafe fn internal_op_shl_i8_array_LogType_ref_i8_array_ref_32_7df6b(
    log: *mut LogType,
    value: *const [i8; 3],
) -> *mut LogType {
    if !(*log).out_.is_null() {
        op_shl_char_traits_i8_i8_ptr((*log).out_, value as *const i8);
    }
    log
}

pub unsafe fn internal_op_shl_i8_array_LogType_ref_i8_array_ref_32_d52f5(
    log: *mut LogType,
    value: *const [i8; 42],
) -> *mut LogType {
    if !(*log).out_.is_null() {
        op_shl_char_traits_i8_i8_ptr((*log).out_, value as *const i8);
    }
    log
}

pub unsafe fn internal_op_shl_i8_array_LogType_ref_i8_array_ref_32_2288c(
    log: *mut LogType,
    value: *const [i8; 43],
) -> *mut LogType {
    if !(*log).out_.is_null() {
        op_shl_char_traits_i8_i8_ptr((*log).out_, value as *const i8);
    }
    log
}

pub unsafe fn internal_op_shl_i8_array_LogType_ref_i8_array_ref_32_80695(
    log: *mut LogType,
    value: *const [i8; 45],
) -> *mut LogType {
    if !(*log).out_.is_null() {
        op_shl_char_traits_i8_i8_ptr((*log).out_, value as *const i8);
    }
    log
}

pub unsafe fn internal_op_shl_i8_array_LogType_ref_i8_array_ref_32_8cf33(
    log: *mut LogType,
    value: *const [i8; 49],
) -> *mut LogType {
    if !(*log).out_.is_null() {
        op_shl_char_traits_i8_i8_ptr((*log).out_, value as *const i8);
    }
    log
}

pub unsafe fn internal_op_shl_i8_array_LogType_ref_i8_array_ref_32_ef8e4(
    log: *mut LogType,
    value: *const [i8; 4],
) -> *mut LogType {
    if !(*log).out_.is_null() {
        op_shl_char_traits_i8_i8_ptr((*log).out_, value as *const i8);
    }
    log
}

pub unsafe fn internal_op_shl_i8_array_LogType_ref_i8_array_ref_32_99c8f(
    log: *mut LogType,
    value: *const [i8; 51],
) -> *mut LogType {
    if !(*log).out_.is_null() {
        op_shl_char_traits_i8_i8_ptr((*log).out_, value as *const i8);
    }
    log
}

pub unsafe fn internal_op_shl_i8_array_LogType_ref_i8_array_ref_32_47801(
    log: *mut LogType,
    value: *const [i8; 54],
) -> *mut LogType {
    if !(*log).out_.is_null() {
        op_shl_char_traits_i8_i8_ptr((*log).out_, value as *const i8);
    }
    log
}

pub unsafe fn internal_op_shl_i8_array_LogType_ref_i8_array_ref_32_b3a96(
    log: *mut LogType,
    value: *const [i8; 56],
) -> *mut LogType {
    if !(*log).out_.is_null() {
        op_shl_char_traits_i8_i8_ptr((*log).out_, value as *const i8);
    }
    log
}

pub unsafe fn internal_op_shl_i8_array_LogType_ref_i8_array_ref_32_7c621(
    log: *mut LogType,
    value: *const [i8; 57],
) -> *mut LogType {
    if !(*log).out_.is_null() {
        op_shl_char_traits_i8_i8_ptr((*log).out_, value as *const i8);
    }
    log
}

pub unsafe fn internal_op_shl_i8_array_LogType_ref_i8_array_ref_32_3fb90(
    log: *mut LogType,
    value: *const [i8; 58],
) -> *mut LogType {
    if !(*log).out_.is_null() {
        op_shl_char_traits_i8_i8_ptr((*log).out_, value as *const i8);
    }
    log
}

pub unsafe fn internal_op_shl_i8_array_LogType_ref_i8_array_ref_32_e1fd0(
    log: *mut LogType,
    value: *const [i8; 61],
) -> *mut LogType {
    if !(*log).out_.is_null() {
        op_shl_char_traits_i8_i8_ptr((*log).out_, value as *const i8);
    }
    log
}

pub unsafe fn internal_op_shl_i8_array_LogType_ref_i8_array_ref_32_4819d(
    log: *mut LogType,
    value: *const [i8; 68],
) -> *mut LogType {
    if !(*log).out_.is_null() {
        op_shl_char_traits_i8_i8_ptr((*log).out_, value as *const i8);
    }
    log
}

pub unsafe fn internal_op_shl_i8_array_LogType_ref_i8_array_ref_32_847c1(
    log: *mut LogType,
    value: *const [i8; 6],
) -> *mut LogType {
    if !(*log).out_.is_null() {
        op_shl_char_traits_i8_i8_ptr((*log).out_, value as *const i8);
    }
    log
}

pub unsafe fn internal_op_shl_i8_array_LogType_ref_i8_array_ref_32_67021(
    log: *mut LogType,
    value: *const [i8; 70],
) -> *mut LogType {
    if !(*log).out_.is_null() {
        op_shl_char_traits_i8_i8_ptr((*log).out_, value as *const i8);
    }
    log
}

pub unsafe fn internal_op_shl_i8_array_LogType_ref_i8_array_ref_32_8f024(
    log: *mut LogType,
    value: *const [i8; 72],
) -> *mut LogType {
    if !(*log).out_.is_null() {
        op_shl_char_traits_i8_i8_ptr((*log).out_, value as *const i8);
    }
    log
}

pub unsafe fn internal_op_shl_i8_array_LogType_ref_i8_array_ref_32_b9289(
    log: *mut LogType,
    value: *const [i8; 86],
) -> *mut LogType {
    if !(*log).out_.is_null() {
        op_shl_char_traits_i8_i8_ptr((*log).out_, value as *const i8);
    }
    log
}

pub unsafe fn internal_op_shl_i8_array_LogType_ref_i8_array_ref_32_4ebe2(
    log: *mut LogType,
    value: *const [i8; 8],
) -> *mut LogType {
    if !(*log).out_.is_null() {
        op_shl_char_traits_i8_i8_ptr((*log).out_, value as *const i8);
    }
    log
}

pub unsafe fn internal_op_shl_i8_array_LogType_ref_i8_array_ref_32_dd041(
    log: *mut LogType,
    value: *const [i8; 9],
) -> *mut LogType {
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

pub unsafe fn op_shl_string(log: *mut LogType, value: *const string) -> *mut LogType {
    if !(*log).out_.is_null() {
        op_shl_i8_char_traits_i8_allocator_i8((*log).out_, value);
    }
    log
}

pub unsafe fn op_shl_string_view(log: *mut LogType, value: *const string_view) -> *mut LogType {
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
