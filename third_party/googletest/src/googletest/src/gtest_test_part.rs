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
// From third_party/googletest/src/googletest/src/gtest-test-part.cc

use crate::copies::lib::__ostream::basic_ostream::{
    op_shl_char_traits_i8_i8_ptr, op_shl_i8_char_traits_i8_allocator_i8, ostream,
};
use crate::lib::__memory::allocator::allocator;
use crate::lib::__ostream::basic_ostream::endl_i8_char_traits_i8;
use crate::lib::__string::char_traits::char_traits_i8;
use crate::lib::__vector::vector::vector_TestPartResult;
use crate::lib::string::basic_string;
use crate::lib::string_view::basic_string_view;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_test_part::{
    HasNewFatalFailureHelper, HasNewFatalFailureHelper_VTABLE, TestPartResult, TestPartResultArray,
    TestPartResultReporterInterface, TestPartResultReporterInterface_vtable,
};
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_port::Abort;
use crate::third_party::googletest::src::googletest::src::gtest::kStackTraceMarker;
use crate::third_party::googletest::src::googletest::src::gtest_internal::{GetUnitTestImpl, UnitTestImpl};
use crate::third_party::googletest::src::googletest::src::gtest_port::FormatFileLocation;

impl TestPartResult {
    //
    // The Google C++ Testing and Mocking Framework (Google Test)

    /// Gets the summary of the failure message by omitting the stack
    /// trace in it.
    /// Gets the summary of the failure message by omitting the stack trace
    /// in it.
    pub unsafe fn ExtractSummary(ret: *mut basic_string<i8>, message: basic_string_view<i8, char_traits_i8>) {
        let stack_trace = message.__Cr_find_i8_ptr_usize_const_47807(kStackTraceMarker.p() as *const i8, 0);
        <basic_string<i8>>::ctor_string_view_0(
            ret,
            message.__Cr_substr_usize_usize_const_620df(0, stack_trace),
            rt::zeroed!(allocator<i8>),
        );
    }
}

/// Prints a TestPartResult object.
pub unsafe fn op_shl(os: *mut ostream, result: *const TestPartResult) -> *mut ostream {
    rt::temp!(t_1, basic_string<i8>);
    FormatFileLocation(t_1.p(), TestPartResult::file_name(result), TestPartResult::line_number(result));
    ostream::__Cr_op_shl_fn_54236(
        op_shl_char_traits_i8_i8_ptr(
            op_shl_char_traits_i8_i8_ptr(
                op_shl_char_traits_i8_i8_ptr(
                    op_shl_char_traits_i8_i8_ptr(op_shl_i8_char_traits_i8_allocator_i8(os, t_1.live()), c" ".as_ptr()),
                    if TestPartResult::type_(result) == TestPartResult::kSuccess {
                        c"Success".as_ptr()
                    } else if TestPartResult::type_(result) == TestPartResult::kSkip {
                        c"Skipped".as_ptr()
                    } else if TestPartResult::type_(result) == TestPartResult::kFatalFailure {
                        c"Fatal failure".as_ptr()
                    } else {
                        c"Non-fatal failure".as_ptr()
                    },
                ),
                c":\n".as_ptr(),
            ),
            TestPartResult::message(result),
        ),
        Some(endl_i8_char_traits_i8),
    )
}

impl TestPartResultArray {
    /// Appends the given TestPartResult to the array.
    /// Appends a TestPartResult to the array.
    pub unsafe fn Append(this: *mut Self, result: *const TestPartResult) {
        vector_TestPartResult::push_back_TestPartResult_ref(&raw mut (*this).array_, result);
    }

    /// Returns the TestPartResult at the given index (0-based).
    pub unsafe fn GetTestPartResult(this: *const Self, index: i32) -> *const TestPartResult {
        if index < 0 || index >= Self::size(this) {
            rt::printf(c"\nInvalid index (%d) into TestPartResultArray.\n".as_ptr(), rt::va!(index));
            Abort();
        }
        vector_TestPartResult::op_index_const(&raw const (*this).array_, index as usize)
    }

    /// Returns the number of TestPartResult objects in the array.
    pub unsafe fn size(this: *const Self) -> i32 { vector_TestPartResult::size(&raw const (*this).array_) as i32 }
}

impl HasNewFatalFailureHelper {
    pub unsafe fn ctor(this: *mut Self) {
        *(this as *mut TestPartResultReporterInterface) = TestPartResultReporterInterface::new();
        (*this).base.vptr = &raw const HasNewFatalFailureHelper_VTABLE.0.0.slots as *const rt::Table;
        (*this).has_new_fatal_failure_ = false;
        (*this).original_reporter_ = UnitTestImpl::GetTestPartResultReporterForCurrentThread(GetUnitTestImpl());
        UnitTestImpl::SetTestPartResultReporterForCurrentThread(
            GetUnitTestImpl(),
            this as *mut TestPartResultReporterInterface,
        );
    }

    pub unsafe fn dtor(this: *mut Self) {
        (*this).base.vptr = &raw const HasNewFatalFailureHelper_VTABLE.0.0.slots as *const rt::Table;
        UnitTestImpl::SetTestPartResultReporterForCurrentThread(GetUnitTestImpl(), (*this).original_reporter_);
        TestPartResultReporterInterface::dtor(this as *mut TestPartResultReporterInterface);
    }

    pub unsafe fn ReportTestPartResult(this: *mut Self, result: *const TestPartResult) {
        if TestPartResult::fatally_failed(result) {
            (*this).has_new_fatal_failure_ = true;
        }
        ((**((*this).original_reporter_ as *const *const TestPartResultReporterInterface_vtable)).ReportTestPartResult)(
            (*this).original_reporter_,
            result,
        );
    }
}
