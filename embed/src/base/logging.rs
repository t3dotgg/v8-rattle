// Copyright 2006-2008 the V8 project authors. All rights reserved.
// Copyright 2012 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/base/logging.cc, src/base/logging.h
// What libv8.so has in another form than src/base/logging.rs, or alone.

use super::*;
#[cfg(feature = "v8")]
use crate::src::copies::base::logging::cmp_eq_impl_i32;

impl CmpEqImpl<i32> for i32 {
    #[inline(always)]
    unsafe fn cmp_eq_impl(lhs: Self, rhs: i32) -> bool { cmp_eq_impl_i32(lhs, rhs) }
}

macro_rules! check_eq {
    ($lhs:expr, $rhs:expr, $text:literal) => {
        let _cmp = crate::src::copies::base::logging::cmp_eq_impl_i32($lhs, $rhs);
        rt::check!(_cmp, crate::src::base::logging::v8_fatal, $text);
    };
    ($t:ident, $lhs:expr, $rhs:expr, $text:literal) => {
        let _cmp: bool = {
            rt::local!($t, crate::src::debug::interface_types::Location);
            crate::src::base::logging::cmp_eq_impl_4::<
                crate::include::v8_maybe::Maybe<i32>,
                *const crate::include::v8_maybe::Maybe<i32>,
            >(&$lhs, &$rhs)
        };
        rt::check!(_cmp, crate::src::base::logging::v8_fatal, $text);
    };
    ($lhs:expr, $text:literal) => {
        let _cmp = crate::src::base::logging::cmp_eq_impl_usize(
            $lhs,
            crate::src::base::region_allocator::RegionAllocator::ALLOCATION_FAILURE,
        );
        rt::check!(_cmp, crate::src::base::logging::v8_fatal, $text);
    };
    ($rhs:expr) => {
        let _cmp = crate::src::base::logging::cmp_eq_impl_bool(N, $rhs);
        rt::check!(
            _cmp,
            crate::src::base::logging::v8_fatal,
            c"(std::is_same_v<ArrayBufferType, v8::SharedArrayBuffer>) == ta->GetBuffer()->IsShared()"
        );
    };
}
pub(crate) use check_eq;

macro_rules! check_eq_2 {
    ($lhs:expr, $rhs:expr, $text:literal) => {
        let _cmp = crate::src::base::logging::cmp_eq_impl_8($lhs, $rhs);
        rt::check!(_cmp, crate::src::base::logging::v8_fatal, $text);
    };
    ($rhs:expr, $count:expr) => {
        $count = $count.wrapping_add(1);
        let _cmp = crate::src::copies::base::logging::cmp_eq_impl_i32($count, $rhs);
        rt::check!(_cmp, crate::src::base::logging::v8_fatal, c"++count == event_count");
    };
    ($t:ident, $lhs:expr, $rhs:expr, $text:literal) => {
        let _cmp: bool = {
            rt::temp!($t, crate::include::v8_primitive::Utf8Value);
            crate::src::copies::base::logging::cmp_eq_impl_i32($lhs, $rhs)
        };
        rt::check!(_cmp, crate::src::base::logging::v8_fatal, $text);
    };
}
pub(crate) use check_eq_2;

macro_rules! check_ge_4 {
    ($lhs:expr, $rhs:expr, $text:literal) => {
        let _cmp = crate::src::copies::base::logging::cmp_ge_impl_u32_2::<usize>($lhs, $rhs);
        rt::check!(_cmp, crate::src::base::logging::v8_fatal, $text);
    };
}
pub(crate) use check_ge_4;

pub unsafe extern "C" fn default_dcheck_handler_c(p0: *const i8, p1: i32, p2: *const i8) {
    default_dcheck_handler(p0, p1, p2)
}

pub static G_PRINT_STACK_TRACE: rt::Global<Option<unsafe extern "C" fn()>> = rt::Global::new(None);

pub static G_DCHECK_FUNCTION: rt::Global<Option<unsafe extern "C" fn(*const i8, i32, *const i8)>> =
    rt::Global::new(Some(default_dcheck_handler_c));

pub static G_FATAL_FUNCTION: rt::Global<Option<unsafe extern "C" fn(*const i8, i32, *const i8)>> =
    rt::Global::new(None);

pub unsafe fn set_print_stack_trace(print_stack_trace: Option<unsafe extern "C" fn()>) {
    *G_PRINT_STACK_TRACE.p() = print_stack_trace;
}

pub unsafe fn set_dcheck_function(dcheck_function: Option<unsafe extern "C" fn(*const i8, i32, *const i8)>) {
    *G_DCHECK_FUNCTION.p() = if dcheck_function.is_some() { dcheck_function } else { Some(default_dcheck_handler_c) };
}

pub unsafe fn set_fatal_function(fatal_function: Option<unsafe extern "C" fn(*const i8, i32, *const i8)>) {
    *G_FATAL_FUNCTION.p() = fatal_function;
}

pub unsafe fn fatal_no_security_impact(format: *const i8, va_: rt::Varargs) -> ! {
    OS::print_error(c"\n\n#\n# Fatal error with no security impact:\n# ".as_ptr(), rt::va!());
    let mut arguments = rt::room!([__va_list_tag; 1]);
    rt::va_start_of_any(&raw mut arguments as *mut rt::VaList, va_);
    OS::v_print_error(format, &raw mut arguments as *mut __va_list_tag);
    OS::print_error(c"\n#\n".as_ptr(), rt::va!());
    print_stack_trace_if_available();
    fflush(*stderr.p());
    if fatal_errors_with_no_security_impact_should_exit() { OS::exit_process(-1) } else { OS::abort() }
}

#[inline(never)]
pub unsafe fn v8_fatal(format: *const i8, va_: rt::Varargs) -> ! {
    let file: *const i8 = rt::EMPTY.as_ptr();
    let line: i32 = 0;
    let mut arguments = rt::room!([__va_list_tag; 1]);
    rt::va_start_of_any(&raw mut arguments as *mut rt::VaList, va_);
    // Format the error message into a stack object for later retrieveal by the
    // crash processor.
    rt::local!(message = FailureMessage::construct(format, &raw mut arguments as *mut __va_list_tag));
    if (*G_FATAL_FUNCTION.p()).is_some() {
        rt::known(*G_FATAL_FUNCTION.p())(file, line, &raw mut (*message).message as *const i8);
    }
    fflush(*stdout.p());
    fflush(*stderr.p());
    // Print the formatted message to stdout without cropping the output.
    if controlled_crashes_are_harmless() {
        OS::print_error(c"\n\n#\n# Safely terminating process\n# ".as_ptr(), rt::va!());
        // Also prefix the error message (printed below). This has two purposes:
        // (1) it makes it clear that this error is deemed "safe" (2) it causes
        // fuzzers that pattern-match on stderr output to ignore these failures.
        OS::print_error(c"The following harmless error was encountered: ".as_ptr(), rt::va!());
    } else {
        OS::print_error(c"\n\n#\n# Fatal error\n# ".as_ptr(), rt::va!());
    }
    // Print the error message.
    rt::va_start_of_any(&raw mut arguments as *mut rt::VaList, va_);
    OS::v_print_error(format, &raw mut arguments as *mut __va_list_tag);
    // Print the message object's address to force stack allocation.
    OS::print_error(c"\n#\n#\n#\n#FailureMessage Object: %p".as_ptr(), rt::va!(message));
    print_stack_trace_if_available();
    fflush(*stderr.p());
    OS::abort()
}
