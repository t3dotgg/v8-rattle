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

use crate::lib::memory::allocator;
use crate::lib::ostream::{basic_ostream, print_str, print_string};
use crate::lib::string::{CharTraitsI8, basic_string};
use crate::lib::string_view::basic_string_view;
use crate::lib::vector::VectorTestPartResult;
use crate::src::base::address_region::PrintOpcode;
use crate::src::copies::lib::ostream::endl;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_test_part::{
    HAS_NEW_FATAL_FAILURE_HELPER_VTABLE, HasNewFatalFailureHelper, TestPartResult, TestPartResultArray,
    TestPartResultReporterInterface, TestPartResultReporterInterfaceVtable, TestPartResultType,
};
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_port::abort;
use crate::third_party::googletest::src::googletest::src::gtest::STACK_TRACE_MARKER;
use crate::third_party::googletest::src::googletest::src::gtest_internal::{UnitTestImpl, get_unit_test_impl};
use crate::third_party::googletest::src::googletest::src::gtest_port::format_file_location;

impl TestPartResult {
    //
    // The Google C++ Testing and Mocking Framework (Google Test)

    /// Gets the summary of the failure message by omitting the stack
    /// trace in it.
    /// Gets the summary of the failure message by omitting the stack trace
    /// in it.
    pub unsafe fn extract_summary(ret: *mut basic_string<i8>, message: basic_string_view<i8, CharTraitsI8>) {
        let stack_trace = message.find_str_2(STACK_TRACE_MARKER.p() as *const i8, 0);
        <basic_string<i8>>::construct_with_t(ret, message.substr_i8(0, stack_trace), rt::zeroed!(allocator<i8>));
    }
}

/// Prints a TestPartResult object.
pub unsafe fn print_test_part_result(os: *mut basic_ostream, result: *const TestPartResult) -> *mut basic_ostream {
    rt::temp!(t, basic_string<i8>);
    format_file_location(t.p(), TestPartResult::file_name(result), TestPartResult::line_number(result));
    basic_ostream::shl(
        print_str(
            print_str(
                print_str(
                    print_str(print_string(os, t.live()), c" ".as_ptr()),
                    if matches!(TestPartResult::type_(result), TestPartResultType::Success) {
                        c"Success".as_ptr()
                    } else if matches!(TestPartResult::type_(result), TestPartResultType::Skip) {
                        c"Skipped".as_ptr()
                    } else if matches!(TestPartResult::type_(result), TestPartResultType::FatalFailure) {
                        c"Fatal failure".as_ptr()
                    } else {
                        c"Non-fatal failure".as_ptr()
                    },
                ),
                c":\n".as_ptr(),
            ),
            TestPartResult::message(result),
        ),
        Some(endl),
    )
}

impl PrintOpcode<*const TestPartResult> for *mut basic_ostream {
    #[inline(always)]
    unsafe fn print_opcode(os: Self, result: *const TestPartResult) -> Self { print_test_part_result(os, result) }
}

impl TestPartResultArray {
    /// Appends the given TestPartResult to the array.
    /// Appends a TestPartResult to the array.
    pub unsafe fn append(this: *mut Self, result: *const TestPartResult) {
        VectorTestPartResult::push_back_2(&raw mut (*this).array, result);
    }

    /// Returns the TestPartResult at the given index (0-based).
    pub unsafe fn get_test_part_result(this: *const Self, index: i32) -> *const TestPartResult {
        if index < 0 || index >= Self::size(this) {
            rt::printf(c"\nInvalid index (%d) into TestPartResultArray.\n".as_ptr(), rt::va!(index));
            abort();
        }
        VectorTestPartResult::index_const(&raw const (*this).array, index as usize)
    }

    /// Returns the number of TestPartResult objects in the array.
    pub unsafe fn size(this: *const Self) -> i32 { VectorTestPartResult::size(&raw const (*this).array) as i32 }
}

impl HasNewFatalFailureHelper {
    pub unsafe fn construct(this: *mut Self) {
        *(this as *mut TestPartResultReporterInterface) = TestPartResultReporterInterface::new();
        (*this).base.vptr = &raw const HAS_NEW_FATAL_FAILURE_HELPER_VTABLE.0.0.slots as *const rt::Table;
        (*this).has_new_fatal_failure = false;
        (*this).original_reporter =
            UnitTestImpl::get_test_part_result_reporter_for_current_thread(get_unit_test_impl());
        UnitTestImpl::set_test_part_result_reporter_for_current_thread(
            get_unit_test_impl(),
            this as *mut TestPartResultReporterInterface,
        );
    }

    pub unsafe fn destroy(this: *mut Self) {
        (*this).base.vptr = &raw const HAS_NEW_FATAL_FAILURE_HELPER_VTABLE.0.0.slots as *const rt::Table;
        UnitTestImpl::set_test_part_result_reporter_for_current_thread(get_unit_test_impl(), (*this).original_reporter);
        TestPartResultReporterInterface::destroy(this as *mut TestPartResultReporterInterface);
    }

    pub unsafe fn report_test_part_result(this: *mut Self, result: *const TestPartResult) {
        if TestPartResult::fatally_failed(result) {
            (*this).has_new_fatal_failure = true;
        }
        ((**((*this).original_reporter as *const *const TestPartResultReporterInterfaceVtable))
            .report_test_part_result)((*this).original_reporter, result);
    }
}
