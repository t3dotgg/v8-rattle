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
use crate::lib::ostream::{ostream, print_str, print_string};
use crate::lib::string::string;
use crate::lib::string_view::string_view;
use crate::src::compiler::operator::OpShl;
use crate::src::copies::lib::ostream::endl_plain;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_test_part::{
    HAS_NEW_FATAL_FAILURE_HELPER_VTABLE, HasNewFatalFailureHelper, TestPartResult, TestPartResultArray,
    TestPartResultReporterInterface, TestPartResultType,
};
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_port::abort;
use crate::third_party::googletest::src::googletest::src::gtest::STACK_TRACE_MARKER;
use crate::third_party::googletest::src::googletest::src::gtest_internal::get_unit_test_impl;
use crate::third_party::googletest::src::googletest::src::gtest_port::format_file_location;
use rt::{Place as _, Ptr, Text as _};

impl TestPartResult {
    //
    // The Google C++ Testing and Mocking Framework (Google Test)

    /// Gets the summary of the failure message by omitting the stack
    /// trace in it.
    /// Gets the summary of the failure message by omitting the stack trace
    /// in it.
    pub unsafe fn extract_summary(ret: Ptr<string>, message: string_view) {
        let stack_trace = message.find_str_2(STACK_TRACE_MARKER.p().cast(), 0);
        *ret.m() = string::with_string_view(message.substr_i8(0, stack_trace), rt::zeroed!(allocator<i8>));
    }
}

/// Prints a TestPartResult object.
pub unsafe fn print_test_part_result(os: Ptr<ostream>, result: Ptr<TestPartResult>) -> Ptr<ostream> {
    rt::object!(string, t = format_file_location(result.file_name(), result.line_number()));
    print_str(
        print_str(
            print_str(
                print_str(print_string(os, t), c" ".p()),
                if matches!(result.type_(), TestPartResultType::Success) {
                    c"Success".p()
                } else if matches!(result.type_(), TestPartResultType::Skip) {
                    c"Skipped".p()
                } else if matches!(result.type_(), TestPartResultType::FatalFailure) {
                    c"Fatal failure".p()
                } else {
                    c"Non-fatal failure".p()
                },
            ),
            c":\n".p(),
        ),
        result.message(),
    )
    .shl(Some(endl_plain))
}

rt::forward!(Ptr<ostream> as OpShl<Ptr<TestPartResult>>: op_shl(os: Self, result: Ptr<TestPartResult>) -> Self = print_test_part_result);

impl TestPartResultArray {
    /// Appends the given TestPartResult to the array.
    /// Appends a TestPartResult to the array.
    pub unsafe fn append(&self, result: Ptr<TestPartResult>) { self.array.push_back_copy_2(result); }

    /// Returns the TestPartResult at the given index (0-based).
    pub unsafe fn get_test_part_result(&self, index: i32) -> Ptr<TestPartResult> {
        if index < 0 || index >= self.size() {
            rt::printf(c"\nInvalid index (%d) into TestPartResultArray.\n".p(), rt::va!(index));
            abort();
        }
        self.array.index(index as usize)
    }

    /// Returns the number of TestPartResult objects in the array.
    pub unsafe fn size(&self) -> i32 { self.array.size() as i32 }
}

impl HasNewFatalFailureHelper {
    pub unsafe fn construct(&self) {
        *self.p().cast::<TestPartResultReporterInterface>().m() = TestPartResultReporterInterface::new();
        self.m().vptr = Ptr::new(rt::table!(HAS_NEW_FATAL_FAILURE_HELPER_VTABLE));
        self.m().has_new_fatal_failure = false;
        self.m().original_reporter = get_unit_test_impl().get_test_part_result_reporter_for_current_thread();
        get_unit_test_impl().set_test_part_result_reporter_for_current_thread(self.p().cast());
    }

    pub unsafe fn destroy(&self) {
        self.m().vptr = Ptr::new(rt::table!(HAS_NEW_FATAL_FAILURE_HELPER_VTABLE));
        get_unit_test_impl().set_test_part_result_reporter_for_current_thread(self.original_reporter);
        TestPartResultReporterInterface::destroy(self);
    }

    pub unsafe fn report_test_part_result(&self, result: Ptr<TestPartResult>) {
        if result.fatally_failed() {
            self.m().has_new_fatal_failure = true;
        }
        self.original_reporter.report_test_part_result(result);
    }
}
