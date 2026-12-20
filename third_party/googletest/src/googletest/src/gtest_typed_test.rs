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
use crate::lib::__iterator::wrap_iter::__wrap_iter_const_string_ptr;
use crate::lib::__memory::allocator::allocator_i8;
use crate::lib::__vector::vector::vector_string;
use crate::lib::set::set_string;
use crate::lib::string::string;
use crate::src::copies::lib::__iterator::wrap_iter::op_eq_string_ptr;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message;
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, GetPrefixUntilComma, SkipComma, TypedTestSuitePState, TypedTestSuitePState_RegisteredTest,
};
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_port::{
    Abort, IsSpace, StripTrailingSpaces,
};
use crate::third_party::googletest::src::googletest::src::gtest::RegisterTypeParameterizedTestSuite;
use crate::third_party::googletest::src::googletest::src::gtest_port::FormatFileLocation;

// Skips to the first non-space char in str. Returns an empty string if str
// contains only whitespace characters.
pub unsafe fn SkipSpaces(mut str_: *const i8) -> *const i8 {
    while IsSpace(*str_) {
        str_ = str_.add(1);
    }
    str_
}

pub unsafe fn SplitIntoTestNames(ret: *mut vector_string, mut src: *const i8) {
    *ret = vector_string::__Cr_new_5aa64();
    let _name_vec = rt::guard(ret);
    src = SkipSpaces(src);
    while !src.is_null() {
        {
            rt::temp!(t_2, string);
            rt::temp!(t_1, string);
            StripTrailingSpaces(t_1.p(), {
                GetPrefixUntilComma(t_2.p(), src);
                t_2.live()
            });
            vector_string::__Cr_push_back_string_ref_206d1(ret, t_1.live());
        }
        src = SkipComma(src);
    }
    _name_vec.forget();
}

impl TypedTestSuitePState {
    // Verifies that registered_tests match the test names in
    // registered_tests_; returns registered_tests if successful, or
    // aborts the program otherwise.
    pub unsafe fn VerifyRegisteredTestNames(
        this: *mut Self,
        test_suite_name: *const i8,
        file: *const i8,
        line: i32,
        registered_tests: *const i8,
    ) -> *const i8 {
        {
            rt::temp!(t_2, string);
            rt::temp!(t_1, CodeLocation);
            CodeLocation::ctor_string(
                t_1.p(),
                {
                    string::ctor_0(t_2.p(), file, rt::zeroed!(allocator_i8));
                    t_2.live()
                },
                line,
            );
            RegisterTypeParameterizedTestSuite(test_suite_name, t_1.live());
        }
        (*this).registered_ = true;
        let mut name_vec = rt::room!(vector_string);
        SplitIntoTestNames(&raw mut name_vec, registered_tests);
        let _name_vec = rt::guard(&raw mut name_vec);
        let mut errors = rt::room!(Message);
        Message::ctor(&raw mut errors);
        let _errors = rt::guard(&raw mut errors);
        let mut tests = rt::room!(set_string);
        set_string::__Cr_ctor_82420(&raw mut tests);
        let _tests = rt::guard(&raw mut tests);
        let mut name_it = __wrap_iter_const_string_ptr::__Cr_new_string_ptr_0___wrap_iter_string_ptr_ref_56_54648(
            vector_string::__Cr_begin_03773(&raw mut name_vec),
        );
        while !{
            let a_4 = vector_string::__Cr_end_a9b74(&raw mut name_vec);
            op_eq_string_ptr(name_it, a_4)
        } {
            'next: {
                let name: *const string = name_it.__Cr_op_deref_const_9c544();
                if set_string::count(&raw const tests, name) != 0 {
                    Message::testing_op_shl_i8_array_i8_array_ref_132_a256a(
                        Message::op_shl_string(
                            Message::testing_op_shl_i8_array_i8_array_ref_132_75f1a(
                                &raw mut errors,
                                c"Test ".as_ptr() as *const [i8; 6],
                            ),
                            name,
                        ),
                        c" is listed more than once.\n".as_ptr() as *const [i8; 28],
                    );
                    break 'next;
                }
                if (*this).TestExists(name) {
                    set_string::__Cr_insert_string_ref_b454c(&raw mut tests, name);
                } else {
                    Message::testing_op_shl_i8_array_i8_array_ref_132_774c9(
                        Message::op_shl_string(
                            Message::testing_op_shl_i8_array_i8_array_ref_132_0e737(
                                &raw mut errors,
                                c"No test named ".as_ptr() as *const [i8; 15],
                            ),
                            name,
                        ),
                        c" can be found in this test suite.\n".as_ptr() as *const [i8; 35],
                    );
                }
            }
            __wrap_iter_const_string_ptr::op_inc(&raw mut name_it);
        }
        let mut it = (*this).registered_tests_ as *const TypedTestSuitePState_RegisteredTest;
        while !it.is_null() {
            if {
                rt::temp!(t_5, string);
                string::ctor_0(t_5.p(), (*it).name, rt::zeroed!(allocator_i8));
                set_string::count(&raw const tests, t_5.live()) == 0
            } {
                Message::testing_op_shl_i8_array_i8_array_ref_132_a3dc7(
                    Message::op_shl_const_i8(
                        Message::testing_op_shl_i8_array_i8_array_ref_132_a3283(
                            &raw mut errors,
                            c"You forgot to list test ".as_ptr() as *const [i8; 25],
                        ),
                        (*it).name,
                    ),
                    c".\n".as_ptr() as *const [i8; 3],
                );
            }
            it = (*it).next;
        }
        let mut errors_str = rt::room!(string);
        Message::GetString(&raw mut errors_str, &raw const errors);
        let _errors_str = rt::guard(&raw mut errors_str);
        if !string::empty(&raw const errors_str) {
            {
                rt::temp!(t_6, string);
                rt::fprintf(
                    *stderr.p(),
                    c"%s %s".as_ptr(),
                    rt::va!(
                        string::c_str({
                            FormatFileLocation(t_6.p(), file, line);
                            t_6.live()
                        }),
                        string::c_str(&raw const errors_str)
                    ),
                )
            };
            fflush(*stderr.p());
            Abort();
        }
        registered_tests
    }
}
