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
// From third_party/googletest/src/googletest/include/gtest/gtest-spi.h

use crate::lib::string::basic_string;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_test_part::{
    TestPartResult, TestPartResultArray, TestPartResultReporterInterface, TestPartResult_Type,
};

/// This helper class can be used to mock out Google Test failure reporting
/// so that we can test Google Test or code that builds on Google Test.
///
/// An object of this class appends a TestPartResult object to the
/// TestPartResultArray object given in the constructor whenever a Google Test
/// failure is reported. It can either intercept only failures that are
/// generated in the same thread that created this object or it can intercept
/// all generated failures. The scope of this mock object can be controlled with
/// the second argument to the two arguments constructor.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ScopedFakeTestPartResultReporter {
    pub base: TestPartResultReporterInterface,
    pub intercept_mode_: ScopedFakeTestPartResultReporter_InterceptMode,
    pub old_reporter_: *mut TestPartResultReporterInterface,
    pub result_: *mut TestPartResultArray,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ScopedFakeTestPartResultReporter_vtable {
    pub destroy: unsafe fn(*mut ScopedFakeTestPartResultReporter),
    pub delete: unsafe fn(*mut ScopedFakeTestPartResultReporter),
    pub ReportTestPartResult: unsafe fn(*mut ScopedFakeTestPartResultReporter, *const TestPartResult),
}

pub static ScopedFakeTestPartResultReporter_VTABLE: rt::Const<(rt::VTable<ScopedFakeTestPartResultReporter_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: ScopedFakeTestPartResultReporter_vtable {
            destroy: ScopedFakeTestPartResultReporter::dtor,
            delete: |p0| unsafe {
                ScopedFakeTestPartResultReporter::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            ReportTestPartResult: ScopedFakeTestPartResultReporter::ReportTestPartResult,
        },
    },));

/// The two possible mocking modes of this object.
pub type ScopedFakeTestPartResultReporter_InterceptMode = u32;
impl ScopedFakeTestPartResultReporter {
    /// Intercepts only thread local failures.
    pub const INTERCEPT_ONLY_CURRENT_THREAD: ScopedFakeTestPartResultReporter_InterceptMode = 0;
    /// Intercepts all failures.
    pub const INTERCEPT_ALL_THREADS: ScopedFakeTestPartResultReporter_InterceptMode = 1;
}

/// A helper class for implementing EXPECT_FATAL_FAILURE() and
/// EXPECT_NONFATAL_FAILURE().  Its destructor verifies that the given
/// TestPartResultArray contains exactly one failure that has the given
/// type and contains the given substring.  If that's not the case, a
/// non-fatal failure will be generated.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct SingleFailureChecker {
    pub results_: *const TestPartResultArray,
    pub type_: TestPartResult_Type,
    pub substr_: basic_string<i8>,
}
