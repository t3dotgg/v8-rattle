// From third_party/google_benchmark_chrome/src/src/check.cc, third_party/google_benchmark_chrome/src/src/check.h

use crate::imports::{abort, cerr, cout};
use crate::lib::ostream::flush;
use crate::lib::stdlib::abort_plain;
use crate::lib::string::CharTraitsI8;
use crate::lib::string_view::basic_string_view;
use crate::third_party::google_benchmark_chrome::src::src::log::{
    LogType, get_error_log_instance, shl, shl_i8, shl_i8_array, shl_string_view,
};

#[inline]
pub unsafe fn call_abort_handler() -> ! {
    rt::known(*get_abort_handler())();
    flush(cout.p());
    flush(cerr.p());
    // fallback to enforce noreturn
    abort()
}

/// CheckHandler is the class constructed by failing BM_CHECK macros.
/// CheckHandler will log information about the failures and abort when it is
/// destructed.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct CheckHandler {
    pub log: *mut LogType,
}

impl CheckHandler {
    #[inline]
    pub unsafe fn construct(
        this: *mut Self,
        check: basic_string_view<i8, CharTraitsI8>,
        file: basic_string_view<i8, CharTraitsI8>,
        func: basic_string_view<i8, CharTraitsI8>,
        line: i32,
    ) {
        (*this).log = get_error_log_instance();
        shl_i8_array::<11>(
            shl_string_view(
                shl_i8_array::<10>(
                    shl_string_view(
                        shl_i8_array::<3>(
                            shl::<i32>(
                                shl_i8_array::<2>(shl_string_view((*this).log, &raw const file), rt::literal(b":\0")),
                                &raw const line,
                            ),
                            rt::literal(b": \0"),
                        ),
                        &raw const func,
                    ),
                    rt::literal(b": Check `\0"),
                ),
                &raw const check,
            ),
            rt::literal(b"' failed. \0"),
        );
    }

    #[inline]
    pub unsafe fn get_log(this: *mut Self) -> *mut LogType { (*this).log }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) -> ! {
        shl_i8((*this).log, &(b'\n' as i8));
        call_abort_handler()
    }
}

impl rt::Destroy for CheckHandler {
    #[inline(always)]
    unsafe fn destroy(this: *mut CheckHandler) { CheckHandler::destroy(this) }
}

/// NOLINTNEXTLINE(cppcoreguidelines-avoid-non-const-global-variables)
pub static HANDLER: rt::Global<Option<unsafe fn()>> = rt::Global::new(Some(abort_plain));

pub unsafe fn get_abort_handler() -> *mut Option<unsafe fn()> { HANDLER.p() }
