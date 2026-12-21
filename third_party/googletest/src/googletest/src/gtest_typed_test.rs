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
use crate::lib::memory::allocator;
use crate::lib::set::SetStringString;
use crate::lib::string::string;
use crate::lib::vector::vector;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message;
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, TypedTestSuitePState, get_prefix_until_comma, skip_comma,
};
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_port::{
    abort, is_space, strip_trailing_spaces,
};
use crate::third_party::googletest::src::googletest::src::gtest::register_type_parameterized_test_suite;
use crate::third_party::googletest::src::googletest::src::gtest_port::format_file_location;
use rt::{Place as _, Ptr, Text as _};

/// Skips to the first non-space char in str. Returns an empty string if str
/// contains only whitespace characters.
pub unsafe fn skip_spaces(mut str_: Ptr<i8>) -> Ptr<i8> {
    while is_space(*str_) {
        str_ = str_.add(1);
    }
    str_
}

pub unsafe fn split_into_test_names(ret: Ptr<vector<string, allocator<string>>>, mut src: Ptr<i8>) {
    *ret.m() = vector::new();
    let _name_vec = rt::guard(ret);
    src = skip_spaces(src);
    while !src.is_null() {
        {
            rt::object!(string, t = get_prefix_until_comma(src));
            rt::object!(string, t_2 = strip_trailing_spaces(t));
            ret.push_back(t_2);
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
        &self,
        test_suite_name: Ptr<i8>,
        file: Ptr<i8>,
        line: i32,
        registered_tests: Ptr<i8>,
    ) -> Ptr<i8> {
        register_type_parameterized_test_suite(
            test_suite_name,
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(&mut rt::scoped(string::with_value(file, rt::zeroed!(allocator<i8>))).0),
                    line,
                ))
                .0,
            ),
        );
        self.m().registered = true;
        rt::object!(vector<string, allocator<string>>, name_vec = split_into_test_names(registered_tests));
        rt::object!(errors = Message::construct());
        rt::object!(tests = SetStringString::construct());
        let name_it = __wrap_iter::from_ptr(name_vec.begin_mut());
        while !eq_wrap_iter_ptr(name_it, name_vec.end_mut()) {
            'next: {
                let name = name_it.deref();
                if tests.count_string(name) != 0 {
                    errors
                        .shl_i8_array::<6>(Ptr::new(rt::literal(b"Test \0")))
                        .shl_string(name)
                        .shl_i8_array::<28>(Ptr::new(rt::literal(b" is listed more than once.\n\0")));
                    break 'next;
                }
                if self.test_exists(name) {
                    tests.insert_copy_3(name);
                } else {
                    errors
                        .shl_i8_array::<15>(Ptr::new(rt::literal(b"No test named \0")))
                        .shl_string(name)
                        .shl_i8_array::<35>(Ptr::new(rt::literal(b" can be found in this test suite.\n\0")));
                }
            }
            name_it.inc();
        }
        let mut it = self.registered_tests;
        while !it.is_null() {
            if tests.count_string(Ptr::to(&mut rt::scoped(string::with_value(it.name, rt::zeroed!(allocator<i8>))).0))
                == 0
            {
                errors
                    .shl_i8_array::<25>(Ptr::new(rt::literal(b"You forgot to list test \0")))
                    .shl_4(it.name)
                    .shl_i8_array::<3>(Ptr::new(rt::literal(b".\n\0")));
            }
            it = it.next;
        }
        rt::object!(string, errors_str = errors.get_string());
        if !errors_str.empty() {
            {
                let a = *stderr.p();
                rt::object!(string, t = format_file_location(file, line));
                rt::fprintf(a, c"%s %s".p(), rt::va!(t.c_str(), errors_str.c_str()));
            }
            fflush((*stderr.p()).raw());
            abort();
        }
        registered_tests
    }
}
