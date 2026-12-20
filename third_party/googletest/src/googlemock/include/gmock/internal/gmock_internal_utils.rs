// Copyright 2007, Google Inc.
// All rights reserved.
//
// Redistribution and use in source and binary forms, with or without
// modification, are permitted provided that the following conditions are
// met:
//
//     * Redistributions of source code must retain the above copyright
// notice, this list of conditions and the following disclaimer.
//     * Redistributions in binary form must reproduce the above
// copyright notice, this list of conditions and the following disclaimer
// in the documentation and/or other materials provided with the
// distribution.
//     * Neither the name of Google Inc. nor the names of its
// contributors may be used to endorse or promote products derived from
// this software without specific prior written permission.
//
// THIS SOFTWARE IS PROVIDED BY THE COPYRIGHT HOLDERS AND CONTRIBUTORS
// "AS IS" AND ANY EXPRESS OR IMPLIED WARRANTIES, INCLUDING, BUT NOT
// LIMITED TO, THE IMPLIED WARRANTIES OF MERCHANTABILITY AND FITNESS FOR
// A PARTICULAR PURPOSE ARE DISCLAIMED. IN NO EVENT SHALL THE COPYRIGHT
// OWNER OR CONTRIBUTORS BE LIABLE FOR ANY DIRECT, INDIRECT, INCIDENTAL,
// SPECIAL, EXEMPLARY, OR CONSEQUENTIAL DAMAGES (INCLUDING, BUT NOT
// LIMITED TO, PROCUREMENT OF SUBSTITUTE GOODS OR SERVICES; LOSS OF USE,
// DATA, OR PROFITS; OR BUSINESS INTERRUPTION) HOWEVER CAUSED AND ON ANY
// THEORY OF LIABILITY, WHETHER IN CONTRACT, STRICT LIABILITY, OR TORT
// (INCLUDING NEGLIGENCE OR OTHERWISE) ARISING IN ANY WAY OUT OF THE USE
// OF THIS SOFTWARE, EVEN IF ADVISED OF THE POSSIBILITY OF SUCH DAMAGE.
//
// From third_party/googletest/src/googlemock/include/gmock/internal/gmock-internal-utils.h

use crate::lib::__functional::function::{__Cr_function_703b7, __Cr_function_7c2b3, __Cr_function_8eaa9, __policy_storage};
use crate::lib::__utility::integer_sequence::{__Cr_integer_sequence_b4991, integer_sequence_usize_0};
use crate::lib::string::basic_string;
use crate::lib::tuple::{__Cr_get_T_1102_891b9, __Cr_tuple_39ed7, __Cr_tuple_ae173};
use crate::third_party::googletest::src::googlemock::src::gmock_internal_utils::{
    GetFailureReporter, GoogleTestFailureReporter,
};

/// This interface knows how to report a Google Mock failure (either
/// non-fatal or fatal).
#[repr(C)]
#[derive(Clone, Copy)]
pub struct FailureReporterInterface_vtable {
    pub destroy: unsafe fn(*mut FailureReporterInterface),
    pub delete: unsafe fn(*mut FailureReporterInterface),
    pub ReportFailure: unsafe fn(
        *mut FailureReporterInterface,
        FailureReporterInterface_FailureType,
        *const i8,
        i32,
        *const basic_string<i8>,
    ),
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FailureReporterInterface {
    pub vptr: *const rt::Table,
}

pub static FailureReporterInterface_VTABLE: rt::Const<(rt::VTable<FailureReporterInterface_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: FailureReporterInterface_vtable {
            destroy: FailureReporterInterface::dtor,
            delete: |p0| unsafe {
                FailureReporterInterface::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            ReportFailure: |p0, p1, p2, p3, p4| rt::pure_virtual(),
        },
    },));

impl FailureReporterInterface {
    #[inline]
    pub unsafe fn new() -> Self {
        Self { vptr: &raw const FailureReporterInterface_VTABLE.0.0.slots as *const rt::Table }
    }
}

/// The type of a failure (either non-fatal or fatal).
pub type FailureReporterInterface_FailureType = u32;
impl FailureReporterInterface {
    pub const kNonfatal: FailureReporterInterface_FailureType = 0;
    pub const kFatal: FailureReporterInterface_FailureType = 1;

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {}
}

/// Asserts that condition is true; aborts the process with the given
/// message if condition is false.  We cannot use LOG(FATAL) or CHECK()
/// as Google Mock might be used to mock the log sink itself.  We
/// inline this function to prevent it from showing up in the stack
/// trace.
#[inline]
pub unsafe fn Assert(condition: bool, file: *const i8, line: i32, msg: *const basic_string<i8>) {
    if !condition {
        let this_1 = GetFailureReporter();
        GoogleTestFailureReporter::ReportFailure(
            this_1 as *mut GoogleTestFailureReporter,
            FailureReporterInterface::kFatal,
            file,
            line,
            msg,
        );
    }
}

/// Verifies that condition is true; generates a non-fatal failure if
/// condition is false.
#[inline]
pub unsafe fn Expect(condition: bool, file: *const i8, line: i32, msg: *const basic_string<i8>) {
    if !condition {
        let this_1 = GetFailureReporter();
        GoogleTestFailureReporter::ReportFailure(
            this_1 as *mut GoogleTestFailureReporter,
            FailureReporterInterface::kNonfatal,
            file,
            line,
            msg,
        );
    }
}

/// Severity level of a log.
pub type LogSeverity = u32;
pub const kInfo: LogSeverity = 0;
pub const kWarning: LogSeverity = 1;

// Valid values for the --gmock_verbose flag.

/// All logs (informational and warnings) are printed.
pub static kInfoVerbosity: rt::Const<[i8; 5]> = rt::Const::new(rt::chars(b"info"));

/// Only warnings are printed.
pub static kWarningVerbosity: rt::Const<[i8; 8]> = rt::Const::new(rt::chars(b"warning"));

/// No logs are printed.
pub static kErrorVerbosity: rt::Const<[i8; 6]> = rt::Const::new(rt::chars(b"error"));

/// A marker class that is used to resolve parameterless expectations to the
/// correct overload. This must not be instantiable, to prevent client code from
/// accidentally resolving to the overload; for example:
///
///    ON_CALL(mock, Method({}, nullptr))...
///
#[repr(C)]
#[derive(Clone, Copy)]
pub struct WithoutMatchers {
    pub _empty: u8,
}

pub unsafe fn internal_ApplyImpl_function_fn_ref_T_integer_sequence_usize_0_432_54e73<T: Copy, U: Copy>(
    f: *const __Cr_function_8eaa9<*mut T, U>,
    args: *mut __Cr_tuple_39ed7<*mut T>,
    p3: integer_sequence_usize_0,
) -> U {
    __Cr_function_8eaa9::<*mut T, U>::__Cr_call_T_const_a7ced(f, *__Cr_get_T_1102_891b9::<*mut T>(args))
}

pub unsafe fn ApplyImpl_tuple_ref<T: Copy>(
    f: *const __Cr_function_7c2b3<T>,
    args: __Cr_tuple_ae173,
    p3: __Cr_integer_sequence_b4991<usize>,
) -> T {
    __Cr_function_7c2b3::<T>::call(f)
}

pub unsafe fn internal_ApplyImpl_function_fn_ref_T_integer_sequence_usize_0_432_cf413<T: Copy>(
    f: *const __Cr_function_703b7<*const __policy_storage, T>,
    args: *mut __Cr_tuple_39ed7<T>,
    p3: integer_sequence_usize_0,
) {
    __Cr_function_703b7::<*const __policy_storage, T>::__Cr_call_T_const_fdabb(f, *__Cr_get_T_1102_891b9::<T>(args));
}

/// Apply the function to a tuple of arguments.
pub unsafe fn internal_Apply_function_fn_ref_T_440_e3561<T: Copy, U: Copy>(
    f: *const __Cr_function_8eaa9<*mut T, U>,
    args: *mut __Cr_tuple_39ed7<*mut T>,
) -> U {
    internal_ApplyImpl_function_fn_ref_T_integer_sequence_usize_0_432_54e73::<T, U>(
        f,
        args,
        rt::zeroed!(integer_sequence_usize_0),
    )
}

pub unsafe fn Apply_tuple_ref<T: Copy>(f: *const __Cr_function_7c2b3<T>, args: __Cr_tuple_ae173) -> T {
    ApplyImpl_tuple_ref::<T>(f, args, rt::zeroed!(__Cr_integer_sequence_b4991<usize>))
}

pub unsafe fn internal_Apply_function_fn_ref_T_440_589d3<T: Copy>(
    f: *const __Cr_function_703b7<*const __policy_storage, T>,
    args: *mut __Cr_tuple_39ed7<T>,
) {
    internal_ApplyImpl_function_fn_ref_T_integer_sequence_usize_0_432_cf413::<T>(
        f,
        args,
        rt::zeroed!(integer_sequence_usize_0),
    );
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Function {
    pub _empty: u8,
}
