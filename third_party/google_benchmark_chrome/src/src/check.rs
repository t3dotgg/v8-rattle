// From third_party/google_benchmark_chrome/src/src/check.cc, third_party/google_benchmark_chrome/src/src/check.h

use crate::imports::{abort, cerr, cout};
use crate::lib::ostream::flush;
use crate::lib::stdlib::abort_plain;
use crate::lib::string_view::string_view;
use crate::third_party::google_benchmark_chrome::src::src::log::{
    LogType, get_error_log_instance, shl, shl_2, shl_i8, shl_string_view,
};
use rt::{Place as _, Ptr, Text as _};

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
    pub log: Ptr<LogType>,
}

impl CheckHandler {
    #[inline]
    pub unsafe fn construct(&self, check: string_view, file: string_view, func: string_view, line: i32) {
        self.m().log = get_error_log_instance();
        shl_i8::<11>(
            shl_string_view(
                shl_i8::<10>(
                    shl_string_view(
                        shl_i8::<3>(
                            shl(
                                shl_i8::<2>(shl_string_view(self.log, file.p()), Ptr::new(rt::literal(b":\0"))),
                                line.p(),
                            ),
                            Ptr::new(rt::literal(b": \0")),
                        ),
                        func.p(),
                    ),
                    Ptr::new(rt::literal(b": Check `\0")),
                ),
                check.p(),
            ),
            Ptr::new(rt::literal(b"' failed. \0")),
        );
    }

    #[inline]
    pub unsafe fn get_log(&self) -> Ptr<LogType> { self.log }

    #[inline]
    pub unsafe fn destroy(&self) -> ! {
        shl_2(self.log, Ptr::to(&mut (b'\n' as i8)));
        call_abort_handler()
    }
}

impl rt::Destroy for CheckHandler {
    #[inline(always)]
    unsafe fn destroy(this: *mut CheckHandler) { CheckHandler::destroy(&*this) }
}

/// NOLINTNEXTLINE(cppcoreguidelines-avoid-non-const-global-variables)
pub static HANDLER: rt::Global<Option<unsafe fn()>> = rt::Global::new(Some(abort_plain));

pub unsafe fn get_abort_handler() -> Ptr<Option<unsafe fn()>> { HANDLER.p() }
