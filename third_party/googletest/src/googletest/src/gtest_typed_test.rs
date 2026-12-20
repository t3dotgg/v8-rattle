// Copyright 2008 Google Inc.
// All Rights Reserved.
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
// From third_party/googletest/src/googletest/src/gtest-typed-test.cc

use crate::imports::{fflush, stderr};
use crate::lib::iterator::{__wrap_iter, eq_wrap_iter_ptr};
use crate::lib::memory::{UniquePtrStringTreeNode, allocator};
use crate::lib::set::SetStringString;
use crate::lib::string::basic_string;
use crate::lib::tree::TreeNodeI8CharTraitsString;
use crate::lib::vector::VectorStringAllocator;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message;
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, RegisteredTest, TypedTestSuitePState, get_prefix_until_comma, skip_comma,
};
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_port::{
    abort, is_space, strip_trailing_spaces,
};
use crate::third_party::googletest::src::googletest::src::gtest::register_type_parameterized_test_suite;
use crate::third_party::googletest::src::googletest::src::gtest_port::format_file_location;

/// Skips to the first non-space char in str. Returns an empty string if str
/// contains only whitespace characters.
pub unsafe fn skip_spaces(mut str_: *const i8) -> *const i8 {
    while is_space(*str_) {
        str_ = str_.add(1);
    }
    str_
}

pub unsafe fn split_into_test_names(ret: *mut VectorStringAllocator, mut src: *const i8) {
    *ret = VectorStringAllocator::new();
    let _name_vec = rt::guard(ret);
    src = skip_spaces(src);
    while !src.is_null() {
        {
            rt::temp!(t, basic_string<i8>);
            rt::temp!(t_2, basic_string<i8>);
            strip_trailing_spaces(t_2.p(), {
                get_prefix_until_comma(t.p(), src);
                t.live()
            });
            VectorStringAllocator::push_back_move_string_basic_string(ret, t_2.live());
        }
        src = skip_comma(src);
    }
    core::mem::forget(_name_vec);
}

impl TypedTestSuitePState {
    /// Verifies that registered_tests match the test names in
    /// registered_tests; returns registered_tests if successful, or
    /// aborts the program otherwise.
    pub unsafe fn verify_registered_test_names(
        this: *mut Self,
        test_suite_name: *const i8,
        file: *const i8,
        line: i32,
        registered_tests: *const i8,
    ) -> *const i8 {
        {
            rt::temp!(t, basic_string<i8>);
            rt::temp!(t_2, CodeLocation);
            CodeLocation::construct(
                t_2.p(),
                {
                    <basic_string<i8>>::construct_with_s(t.p(), file, rt::zeroed!(allocator<i8>));
                    t.live()
                },
                line,
            );
            register_type_parameterized_test_suite(test_suite_name, t_2.live());
        }
        (*this).registered = true;
        rt::object!(VectorStringAllocator, name_vec = split_into_test_names(registered_tests));
        rt::object!(errors = Message::construct());
        rt::object!(tests = SetStringString::construct());
        let mut name_it = __wrap_iter::<*const basic_string<i8>>::from_ptr(VectorStringAllocator::begin(name_vec));
        while !eq_wrap_iter_ptr::<basic_string<i8>>(name_it, VectorStringAllocator::end(name_vec)) {
            'next: {
                let name = name_it.deref();
                if SetStringString::count_string(tests, name) != 0 {
                    Message::shl_i8_array::<28>(
                        Message::shl_string(Message::shl_i8_array::<6>(errors, rt::literal(b"Test \0")), name),
                        rt::literal(b" is listed more than once.\n\0"),
                    );
                    break 'next;
                }
                if (*this).test_exists(name) {
                    SetStringString::insert::<TreeNodeI8CharTraitsString, basic_string<i8>, (), UniquePtrStringTreeNode>(
                        tests, name,
                    );
                } else {
                    Message::shl_i8_array::<35>(
                        Message::shl_string(
                            Message::shl_i8_array::<15>(errors, rt::literal(b"No test named \0")),
                            name,
                        ),
                        rt::literal(b" can be found in this test suite.\n\0"),
                    );
                }
            }
            __wrap_iter::<*const basic_string<i8>>::inc(&raw mut name_it);
        }
        let mut it = (*this).registered_tests as *const RegisteredTest;
        while !it.is_null() {
            if {
                rt::temp!(t, basic_string<i8>);
                <basic_string<i8>>::construct_with_s(t.p(), (*it).name, rt::zeroed!(allocator<i8>));
                SetStringString::count_string(tests, t.live()) == 0
            } {
                Message::shl_i8_array::<3>(
                    Message::shl_i8_const(
                        Message::shl_i8_array::<25>(errors, rt::literal(b"You forgot to list test \0")),
                        (*it).name,
                    ),
                    rt::literal(b".\n\0"),
                );
            }
            it = (*it).next;
        }
        rt::object!(basic_string<i8>, errors_str = Message::get_string(errors));
        if !<basic_string<i8>>::empty(errors_str) {
            {
                rt::temp!(t, basic_string<i8>);
                rt::fprintf(
                    *stderr.p(),
                    c"%s %s".as_ptr(),
                    rt::va!(
                        <basic_string<i8>>::c_str({
                            format_file_location(t.p(), file, line);
                            t.live()
                        }),
                        <basic_string<i8>>::c_str(errors_str)
                    ),
                );
            }
            fflush(*stderr.p());
            abort();
        }
        registered_tests
    }
}
