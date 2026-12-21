// Copyright 2008, Google Inc.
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
// From third_party/googletest/src/googletest/include/gtest/gtest-test-part.h

use std::ptr;
use crate::include::v8_maybe::NewWithZone;
use crate::lib::memory::allocator;
use crate::lib::string::string;
use crate::lib::string_view::string_view;
use crate::lib::vector::vector;
use rt::{Place as _, Ptr, Text as _};

/// A copyable object representing the result of a test part (i.e. an
/// assertion or an explicit FAIL(), ADD_FAILURE(), or SUCCESS()).
///
/// Don't inherit from TestPartResult as its destructor is not virtual.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct TestPartResult {
    pub type_: TestPartResultType,
    /// The name of the source file where the test part took place, or
    /// "" if the source file is unknown.
    pub file_name: string,
    /// The line in the source file where the test part took place, or -1
    /// if the line number is unknown.
    pub line_number: i32,
    /// The test failure summary.
    pub summary: string,
    /// The test failure message.
    pub message: string,
}

impl TestPartResult {
    #[inline]
    pub unsafe fn new_copy(other: Ptr<Self>) -> Self {
        Self {
            type_: other.type_,
            file_name: string::new_copy(other.file_name.p()),
            line_number: other.line_number,
            summary: string::new_copy(other.summary.p()),
            message: string::new_copy(other.message.p()),
        }
    }

    #[inline]
    pub unsafe fn new_move(other: Ptr<Self>) -> Self {
        Self {
            type_: other.type_,
            file_name: string::new_move(other.file_name.p()),
            line_number: other.line_number,
            summary: string::new_move(other.summary.p()),
            message: string::new_move(other.message.p()),
        }
    }

    #[inline]
    pub unsafe fn destroy(&self) {
        self.message.destroy();
        self.summary.destroy();
        self.file_name.destroy();
    }
}

rt::forward!(TestPartResult as NewWithZone<Ptr<TestPartResult>, false, (), (), (), false>: new(other: Ptr<TestPartResult>) -> Self = Self::new_copy);

/// The possible outcomes of a test part (i.e. an assertion or an
/// explicit SUCCEED(), FAIL(), or ADD_FAILURE()).
#[repr(u32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum TestPartResultType {
    /// Succeeded.
    Success,
    /// Failed but the test can continue.
    NonFatalFailure,
    /// Failed and the test should be terminated.
    FatalFailure,
    /// Skipped.
    Skip,
}

impl TestPartResult {
    /// C'tor.  TestPartResult does NOT have a default constructor.
    /// Always use this constructor (with parameters) to create a
    /// TestPartResult object.
    #[inline]
    pub unsafe fn new(
        a_type: TestPartResultType,
        a_file_name: string_view,
        a_line_number: i32,
        a_message: string_view,
    ) -> Self {
        let mut this = Self {
            type_: a_type,
            file_name: string::with_string_view(a_file_name, rt::zeroed!(allocator<i8>)),
            line_number: a_line_number,
            summary: rt::room!(string),
            message: rt::room!(string),
        };
        Self::extract_summary(this.summary.p(), a_message);
        this.message = string::with_string_view(a_message, rt::zeroed!(allocator<i8>));
        this
    }

    /// Gets the outcome of the test part.
    #[inline]
    pub unsafe fn type_(&self) -> TestPartResultType { self.type_ }

    /// Gets the name of the source file where the test part took place, or
    /// NULL if it's unknown.
    #[inline]
    pub unsafe fn file_name(&self) -> Ptr<i8> {
        if self.file_name.empty() { Ptr::null() } else { self.file_name.c_str() }
    }

    /// Gets the line in the source file where the test part took place,
    /// or -1 if it's unknown.
    #[inline]
    pub unsafe fn line_number(&self) -> i32 { self.line_number }

    /// Gets the summary of the failure message.
    #[inline]
    pub unsafe fn summary(&self) -> Ptr<i8> { self.summary.c_str() }

    /// Gets the message associated with the test part.
    #[inline]
    pub unsafe fn message(&self) -> Ptr<i8> { self.message.c_str() }

    /// Returns true if and only if the test part was skipped.
    #[inline]
    pub unsafe fn skipped(&self) -> bool { matches!(self.type_, TestPartResultType::Skip) }

    /// Returns true if and only if the test part non-fatally failed.
    #[inline]
    pub unsafe fn nonfatally_failed(&self) -> bool { matches!(self.type_, TestPartResultType::NonFatalFailure) }

    /// Returns true if and only if the test part fatally failed.
    #[inline]
    pub unsafe fn fatally_failed(&self) -> bool { matches!(self.type_, TestPartResultType::FatalFailure) }

    /// Returns true if and only if the test part failed.
    #[inline]
    pub unsafe fn failed(&self) -> bool { self.fatally_failed() || self.nonfatally_failed() }
}

impl rt::Destroy for TestPartResult {
    #[inline(always)]
    unsafe fn destroy(this: *mut TestPartResult) { TestPartResult::destroy(&*this) }
}

/// An array of TestPartResult objects.
///
/// Don't inherit from TestPartResultArray as its destructor is not
/// virtual.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct TestPartResultArray {
    pub array: vector<TestPartResult, allocator<TestPartResult>>,
}

/// This interface knows how to report a test part result.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct TestPartResultReporterInterface {
    pub vptr: Ptr<rt::Table>,
}

impl TestPartResultReporterInterface {
    #[inline]
    pub unsafe fn new() -> Self { Self { vptr: Ptr::new(rt::table!(TEST_PART_RESULT_REPORTER_INTERFACE_VTABLE)) } }

    #[inline]
    pub unsafe fn destroy(&self) {}

    #[inline(always)]
    pub unsafe fn report_test_part_result(&self, result: Ptr<TestPartResult>) {
        ((*self.p().cast::<Ptr<TestPartResultReporterInterfaceVtable>>()).report_test_part_result)(
            self.p().raw(),
            result.raw(),
        )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TestPartResultReporterInterfaceVtable {
    pub destroy: unsafe fn(*mut TestPartResultReporterInterface),
    pub delete: unsafe fn(*mut TestPartResultReporterInterface),
    pub report_test_part_result: unsafe fn(*mut TestPartResultReporterInterface, *const TestPartResult),
}

pub static TEST_PART_RESULT_REPORTER_INTERFACE_VTABLE: rt::Const<(rt::VTable<TestPartResultReporterInterfaceVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: TestPartResultReporterInterfaceVtable {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            report_test_part_result: |p0, p1| rt::pure_virtual(),
        },
    },));

/// This helper class is used by {ASSERT|EXPECT}_NO_FATAL_FAILURE to check if a
/// statement generates new fatal failures. To do so it registers itself as the
/// current test part result reporter. Besides checking if fatal failures were
/// reported, it only delegates the reporting to the former result reporter.
/// The original result reporter is restored in the destructor.
/// INTERNAL IMPLEMENTATION - DO NOT USE IN A USER PROGRAM.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct HasNewFatalFailureHelper {
    pub base: TestPartResultReporterInterface,
    pub has_new_fatal_failure: bool,
    pub original_reporter: Ptr<TestPartResultReporterInterface>,
}

rt::derives!(HasNewFatalFailureHelper, base: TestPartResultReporterInterface);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HasNewFatalFailureHelperVtable {
    pub destroy: unsafe fn(*mut HasNewFatalFailureHelper),
    pub delete: unsafe fn(*mut HasNewFatalFailureHelper),
    pub report_test_part_result: unsafe fn(*mut HasNewFatalFailureHelper, *const TestPartResult),
}

pub static HAS_NEW_FATAL_FAILURE_HELPER_VTABLE: rt::Const<(rt::VTable<HasNewFatalFailureHelperVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: HasNewFatalFailureHelperVtable {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            report_test_part_result: |p0, p1| unsafe { (*p0).report_test_part_result(Ptr::new(p1)) },
        },
    },));
