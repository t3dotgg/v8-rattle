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

use crate::lib::__memory::allocator::allocator;
use crate::lib::__string::char_traits::char_traits_i8;
use crate::lib::__vector::vector::vector_TestPartResult;
use crate::lib::string::basic_string;
use crate::lib::string_view::basic_string_view;

/// A copyable object representing the result of a test part (i.e. an
/// assertion or an explicit FAIL(), ADD_FAILURE(), or SUCCESS()).
///
/// Don't inherit from TestPartResult as its destructor is not virtual.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct TestPartResult {
    pub type_: TestPartResult_Type,
    /// The name of the source file where the test part took place, or
    /// "" if the source file is unknown.
    pub file_name_: basic_string<i8>,
    /// The line in the source file where the test part took place, or -1
    /// if the line number is unknown.
    pub line_number_: i32,
    /// The test failure summary.
    pub summary_: basic_string<i8>,
    /// The test failure message.
    pub message_: basic_string<i8>,
}

impl rt::Destroy for TestPartResult {
    #[inline(always)]
    unsafe fn destroy(this: *mut TestPartResult) { TestPartResult::dtor(this) }
}

impl TestPartResult {
    #[inline]
    pub unsafe fn testing_ctor_TestPartResult_ref_57178(this: *mut Self, p1: *const Self) {
        (*this).type_ = (*p1).type_;
        <basic_string<i8>>::__Cr_ctor_string_ref_366d5(&raw mut (*this).file_name_, &raw const (*p1).file_name_);
        (*this).line_number_ = (*p1).line_number_;
        <basic_string<i8>>::__Cr_ctor_string_ref_366d5(&raw mut (*this).summary_, &raw const (*p1).summary_);
        <basic_string<i8>>::__Cr_ctor_string_ref_366d5(&raw mut (*this).message_, &raw const (*p1).message_);
    }

    #[inline]
    pub unsafe fn testing_ctor_TestPartResult_ref_2ed4b(this: *mut Self, p1: *mut Self) {
        (*this).type_ = (*p1).type_;
        <basic_string<i8>>::__Cr_ctor_string_ref_c350e(&raw mut (*this).file_name_, &raw mut (*p1).file_name_);
        (*this).line_number_ = (*p1).line_number_;
        <basic_string<i8>>::__Cr_ctor_string_ref_c350e(&raw mut (*this).summary_, &raw mut (*p1).summary_);
        <basic_string<i8>>::__Cr_ctor_string_ref_c350e(&raw mut (*this).message_, &raw mut (*p1).message_);
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        <basic_string<i8>>::__Cr_dtor_8796b(&raw mut (*this).message_);
        <basic_string<i8>>::__Cr_dtor_8796b(&raw mut (*this).summary_);
        <basic_string<i8>>::__Cr_dtor_8796b(&raw mut (*this).file_name_);
    }
}

/// The possible outcomes of a test part (i.e. an assertion or an
/// explicit SUCCEED(), FAIL(), or ADD_FAILURE()).
pub type TestPartResult_Type = u32;
impl TestPartResult {
    /// Succeeded.
    pub const kSuccess: TestPartResult_Type = 0;
    /// Failed but the test can continue.
    pub const kNonFatalFailure: TestPartResult_Type = 1;
    /// Failed and the test should be terminated.
    pub const kFatalFailure: TestPartResult_Type = 2;
    /// Skipped.
    pub const kSkip: TestPartResult_Type = 3;

    /// C'tor.  TestPartResult does NOT have a default constructor.
    /// Always use this constructor (with parameters) to create a
    /// TestPartResult object.
    #[inline]
    pub unsafe fn ctor_Type(
        this: *mut Self,
        a_type: TestPartResult_Type,
        a_file_name: basic_string_view<i8, char_traits_i8>,
        a_line_number: i32,
        a_message: basic_string_view<i8, char_traits_i8>,
    ) {
        (*this).type_ = a_type;
        <basic_string<i8>>::ctor_string_view_0(&raw mut (*this).file_name_, a_file_name, rt::zeroed!(allocator<i8>));
        (*this).line_number_ = a_line_number;
        Self::ExtractSummary(&raw mut (*this).summary_, a_message);
        <basic_string<i8>>::ctor_string_view_0(&raw mut (*this).message_, a_message, rt::zeroed!(allocator<i8>));
    }

    /// Gets the outcome of the test part.
    #[inline]
    pub unsafe fn type_(this: *const Self) -> TestPartResult_Type { (*this).type_ }

    /// Gets the name of the source file where the test part took place, or
    /// NULL if it's unknown.
    #[inline]
    pub unsafe fn file_name(this: *const Self) -> *const i8 {
        if <basic_string<i8>>::__Cr_empty_const_672c8(&raw const (*this).file_name_) {
            std::ptr::null::<i8>()
        } else {
            <basic_string<i8>>::__Cr_c_str_const_e0295(&raw const (*this).file_name_)
        }
    }

    /// Gets the line in the source file where the test part took place,
    /// or -1 if it's unknown.
    #[inline]
    pub unsafe fn line_number(this: *const Self) -> i32 { (*this).line_number_ }

    /// Gets the summary of the failure message.
    #[inline]
    pub unsafe fn summary(this: *const Self) -> *const i8 {
        <basic_string<i8>>::__Cr_c_str_const_e0295(&raw const (*this).summary_)
    }

    /// Gets the message associated with the test part.
    #[inline]
    pub unsafe fn message(this: *const Self) -> *const i8 {
        <basic_string<i8>>::__Cr_c_str_const_e0295(&raw const (*this).message_)
    }

    /// Returns true if and only if the test part was skipped.
    #[inline]
    pub unsafe fn skipped(this: *const Self) -> bool { (*this).type_ == Self::kSkip }

    /// Returns true if and only if the test part non-fatally failed.
    #[inline]
    pub unsafe fn nonfatally_failed(this: *const Self) -> bool { (*this).type_ == Self::kNonFatalFailure }

    /// Returns true if and only if the test part fatally failed.
    #[inline]
    pub unsafe fn fatally_failed(this: *const Self) -> bool { (*this).type_ == Self::kFatalFailure }

    /// Returns true if and only if the test part failed.
    #[inline]
    pub unsafe fn failed(this: *const Self) -> bool { Self::fatally_failed(this) || Self::nonfatally_failed(this) }
}

/// An array of TestPartResult objects.
///
/// Don't inherit from TestPartResultArray as its destructor is not
/// virtual.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct TestPartResultArray {
    pub array_: vector_TestPartResult,
}

/// This interface knows how to report a test part result.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct TestPartResultReporterInterface_vtable {
    pub destroy: unsafe fn(*mut TestPartResultReporterInterface),
    pub delete: unsafe fn(*mut TestPartResultReporterInterface),
    pub ReportTestPartResult: unsafe fn(*mut TestPartResultReporterInterface, *const TestPartResult),
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TestPartResultReporterInterface {
    pub vptr: *const rt::Table,
}

pub static TestPartResultReporterInterface_VTABLE: rt::Const<(rt::VTable<TestPartResultReporterInterface_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: TestPartResultReporterInterface_vtable {
            destroy: TestPartResultReporterInterface::dtor,
            delete: |p0| unsafe {
                TestPartResultReporterInterface::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            ReportTestPartResult: |p0, p1| rt::pure_virtual(),
        },
    },));

impl TestPartResultReporterInterface {
    #[inline]
    pub unsafe fn new() -> Self {
        Self { vptr: &raw const TestPartResultReporterInterface_VTABLE.0.0.slots as *const rt::Table }
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {}
}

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
    pub has_new_fatal_failure_: bool,
    pub original_reporter_: *mut TestPartResultReporterInterface,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HasNewFatalFailureHelper_vtable {
    pub destroy: unsafe fn(*mut HasNewFatalFailureHelper),
    pub delete: unsafe fn(*mut HasNewFatalFailureHelper),
    pub ReportTestPartResult: unsafe fn(*mut HasNewFatalFailureHelper, *const TestPartResult),
}

pub static HasNewFatalFailureHelper_VTABLE: rt::Const<(rt::VTable<HasNewFatalFailureHelper_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: HasNewFatalFailureHelper_vtable {
            destroy: HasNewFatalFailureHelper::dtor,
            delete: |p0| unsafe {
                HasNewFatalFailureHelper::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            ReportTestPartResult: HasNewFatalFailureHelper::ReportTestPartResult,
        },
    },));
