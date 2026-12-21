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

use std::ptr;
use crate::lib::string::string;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_test_part::{
    TestPartResult, TestPartResultArray, TestPartResultReporterInterface, TestPartResultType,
};
use rt::{Place as _, Ptr, Text as _};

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
    pub intercept_mode: InterceptMode,
    pub old_reporter: Ptr<TestPartResultReporterInterface>,
    pub result: Ptr<TestPartResultArray>,
}

rt::derives!(ScopedFakeTestPartResultReporter, base: TestPartResultReporterInterface);

/// The two possible mocking modes of this object.
#[repr(u32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum InterceptMode {
    /// Intercepts only thread local failures.
    INTERCEPT_ONLY_CURRENT_THREAD,
    /// Intercepts all failures.
    INTERCEPT_ALL_THREADS,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ScopedFakeTestPartResultReporterVtable {
    pub destroy: unsafe fn(*mut ScopedFakeTestPartResultReporter),
    pub delete: unsafe fn(*mut ScopedFakeTestPartResultReporter),
    pub report_test_part_result: unsafe fn(*mut ScopedFakeTestPartResultReporter, *const TestPartResult),
}

pub static SCOPED_FAKE_TEST_PART_RESULT_REPORTER_VTABLE: rt::Const<(
    rt::VTable<ScopedFakeTestPartResultReporterVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: ScopedFakeTestPartResultReporterVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        report_test_part_result: |p0, p1| unsafe { (*p0).report_test_part_result(Ptr::new(p1)) },
    },
},));

/// A helper class for implementing EXPECT_FATAL_FAILURE() and
/// EXPECT_NONFATAL_FAILURE().  Its destructor verifies that the given
/// TestPartResultArray contains exactly one failure that has the given
/// type and contains the given substring.  If that's not the case, a
/// non-fatal failure will be generated.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct SingleFailureChecker {
    pub results: Ptr<TestPartResultArray>,
    pub type_: TestPartResultType,
    pub substr: string,
}
