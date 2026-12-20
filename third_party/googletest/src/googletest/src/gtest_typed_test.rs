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
use crate::lib::__iterator::wrap_iter::{__wrap_iter, op_eq_194};
use crate::lib::__memory::allocator::allocator;
use crate::lib::__vector::vector::vector_string;
use crate::lib::set::set_string;
use crate::lib::string::basic_string;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message;
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, GetPrefixUntilComma, SkipComma, TypedTestSuitePState, TypedTestSuitePState_RegisteredTest,
};
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_port::{
    Abort, IsSpace, StripTrailingSpaces,
};
use crate::third_party::googletest::src::googletest::src::gtest::RegisterTypeParameterizedTestSuite;
use crate::third_party::googletest::src::googletest::src::gtest_port::FormatFileLocation;

/// Skips to the first non-space char in str. Returns an empty string if str
/// contains only whitespace characters.
pub unsafe fn SkipSpaces(mut str_: *const i8) -> *const i8 {
    while IsSpace(*str_) {
        str_ = str_.add(1);
    }
    str_
}

pub unsafe fn SplitIntoTestNames(ret: *mut vector_string, mut src: *const i8) {
    *ret = vector_string::new();
    let _name_vec = rt::guard(ret);
    src = SkipSpaces(src);
    while !src.is_null() {
        {
            rt::temp!(t_2, basic_string<i8>);
            rt::temp!(t_1, basic_string<i8>);
            StripTrailingSpaces(t_1.p(), {
                GetPrefixUntilComma(t_2.p(), src);
                t_2.live()
            });
            vector_string::__Cr_push_back_string_ref_206d1(ret, t_1.live());
        }
        src = SkipComma(src);
    }
    core::mem::forget(_name_vec);
}

impl TypedTestSuitePState {
    /// Verifies that registered_tests match the test names in
    /// registered_tests_; returns registered_tests if successful, or
    /// aborts the program otherwise.
    pub unsafe fn VerifyRegisteredTestNames(
        this: *mut Self,
        test_suite_name: *const i8,
        file: *const i8,
        line: i32,
        registered_tests: *const i8,
    ) -> *const i8 {
        {
            rt::temp!(t_2, basic_string<i8>);
            rt::temp!(t_1, CodeLocation);
            CodeLocation::ctor_string(
                t_1.p(),
                {
                    <basic_string<i8>>::ctor_0(t_2.p(), file, rt::zeroed!(allocator<i8>));
                    t_2.live()
                },
                line,
            );
            RegisterTypeParameterizedTestSuite(test_suite_name, t_1.live());
        }
        (*this).registered_ = true;
        rt::local!(name_vec, vector_string);
        SplitIntoTestNames(name_vec, registered_tests);
        let _name_vec = rt::guard(name_vec);
        rt::local!(errors, Message);
        Message::ctor(errors);
        let _errors = rt::guard(errors);
        rt::local!(tests, set_string);
        set_string::ctor(tests);
        let _tests = rt::guard(tests);
        let mut name_it = __wrap_iter::<*const basic_string<i8>>::new_T_56(vector_string::begin(name_vec));
        while !op_eq_194::<basic_string<i8>>(name_it, vector_string::end(name_vec)) {
            'next: {
                let name = name_it.op_deref();
                if set_string::count_string_ref(tests, name) != 0 {
                    Message::op_shl_i8_array_ref::<28>(
                        Message::op_shl_string(
                            Message::op_shl_i8_array_ref::<6>(errors, c"Test ".as_ptr() as *const [i8; 6]),
                            name,
                        ),
                        c" is listed more than once.\n".as_ptr() as *const [i8; 28],
                    );
                    break 'next;
                }
                if (*this).TestExists(name) {
                    set_string::__Cr_insert_string_ref_b454c(tests, name);
                } else {
                    Message::op_shl_i8_array_ref::<35>(
                        Message::op_shl_string(
                            Message::op_shl_i8_array_ref::<15>(errors, c"No test named ".as_ptr() as *const [i8; 15]),
                            name,
                        ),
                        c" can be found in this test suite.\n".as_ptr() as *const [i8; 35],
                    );
                }
            }
            __wrap_iter::<*const basic_string<i8>>::__Cr_op_inc_9f5ff(&raw mut name_it);
        }
        let mut it = (*this).registered_tests_ as *const TypedTestSuitePState_RegisteredTest;
        while !it.is_null() {
            if {
                rt::temp!(t_3, basic_string<i8>);
                <basic_string<i8>>::ctor_0(t_3.p(), (*it).name, rt::zeroed!(allocator<i8>));
                set_string::count_string_ref(tests, t_3.live()) == 0
            } {
                Message::op_shl_i8_array_ref::<3>(
                    Message::op_shl_const_i8(
                        Message::op_shl_i8_array_ref::<25>(
                            errors,
                            c"You forgot to list test ".as_ptr() as *const [i8; 25],
                        ),
                        (*it).name,
                    ),
                    c".\n".as_ptr() as *const [i8; 3],
                );
            }
            it = (*it).next;
        }
        rt::local!(errors_str, basic_string<i8>);
        Message::GetString(errors_str, errors);
        let _errors_str = rt::guard(errors_str);
        if !<basic_string<i8>>::__Cr_empty_const_672c8(errors_str) {
            {
                rt::temp!(t_4, basic_string<i8>);
                rt::fprintf(
                    *stderr.p(),
                    c"%s %s".as_ptr(),
                    rt::va!(
                        <basic_string<i8>>::__Cr_c_str_const_e0295({
                            FormatFileLocation(t_4.p(), file, line);
                            t_4.live()
                        }),
                        <basic_string<i8>>::__Cr_c_str_const_e0295(errors_str)
                    ),
                );
            }
            fflush(*stderr.p());
            Abort();
        }
        registered_tests
    }
}
