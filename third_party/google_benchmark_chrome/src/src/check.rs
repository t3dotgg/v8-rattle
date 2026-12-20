// From third_party/google_benchmark_chrome/src/src/check.cc, third_party/google_benchmark_chrome/src/src/check.h

use crate::copies::lib::__ostream::basic_ostream::flush_i8_char_traits_i8;
use crate::imports::{abort, cerr, cout};
use crate::lib::__string::char_traits::char_traits_i8;
use crate::lib::stdlib::abort_plain;
use crate::lib::string_view::basic_string_view;
use crate::third_party::google_benchmark_chrome::src::src::log::{
    GetErrorLogInstance, LogType, op_shl, op_shl_i32, op_shl_i8, op_shl_string_view,
};

/// NOLINTNEXTLINE(cppcoreguidelines-avoid-non-const-global-variables)
pub static handler: rt::Global<Option<unsafe fn()>> = rt::Global::new(Some(abort_plain));

pub unsafe fn GetAbortHandler() -> *mut Option<unsafe fn()> { handler.p() }

#[inline]
pub unsafe fn CallAbortHandler() -> ! {
    rt::known(*GetAbortHandler())();
    flush_i8_char_traits_i8(cout.p());
    flush_i8_char_traits_i8(cerr.p());
    // fallback to enforce noreturn
    abort()
}

/// CheckHandler is the class constructed by failing BM_CHECK macros.
/// CheckHandler will log information about the failures and abort when it is
/// destructed.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct CheckHandler {
    pub log_: *mut LogType,
}

impl rt::Destroy for CheckHandler {
    #[inline(always)]
    unsafe fn destroy(this: *mut CheckHandler) { CheckHandler::dtor(this) }
}

impl CheckHandler {
    #[inline]
    pub unsafe fn ctor(
        this: *mut Self,
        check: basic_string_view<i8, char_traits_i8>,
        file: basic_string_view<i8, char_traits_i8>,
        func: basic_string_view<i8, char_traits_i8>,
        line: i32,
    ) {
        (*this).log_ = GetErrorLogInstance();
        op_shl::<11>(
            op_shl_string_view(
                op_shl::<10>(
                    op_shl_string_view(
                        op_shl::<3>(
                            op_shl_i32(
                                op_shl::<2>(
                                    op_shl_string_view((*this).log_, &raw const file),
                                    c":".as_ptr() as *const [i8; 2],
                                ),
                                &raw const line,
                            ),
                            c": ".as_ptr() as *const [i8; 3],
                        ),
                        &raw const func,
                    ),
                    c": Check `".as_ptr() as *const [i8; 10],
                ),
                &raw const check,
            ),
            c"' failed. ".as_ptr() as *const [i8; 11],
        );
    }

    #[inline]
    pub unsafe fn GetLog(this: *mut Self) -> *mut LogType { (*this).log_ }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) -> ! {
        op_shl_i8((*this).log_, &(b'\n' as i8));
        CallAbortHandler()
    }
}
