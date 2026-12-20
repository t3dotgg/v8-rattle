// Copyright 2006, Google Inc.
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
// Implements a family of generic predicate assertion macros.
//
// From third_party/googletest/src/googletest/include/gtest/gtest_pred_impl.h

use std::marker::PhantomData;
use crate::lib::functional::equal_to;
use crate::lib::ostream::ostream;
use crate::lib::string::string;
use crate::src::base::hashing::{BitEqualToF32, BitEqualToF64, BitEqualToI8, BitEqualToU8};
use crate::src::base::logging::Shl;
use crate::src::base::small_map::Call;
use crate::test_::common::copies::third_party::googletest::src::googletest::include::gtest::gtest_printers::{
    print_to_string_f32, print_to_string_f64,
};
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::gtest_printers::{
    print_to_string_i8, print_to_string_u8,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::AssertionResult;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_printers::print_to_string_3;
use crate::third_party::googletest::src::googletest::src::gtest_assertion_result::{assertion_failure, assertion_success};

/// Helper function for implementing {EXPECT|ASSERT}_PRED2.  Don't use
/// this in your code.
pub unsafe fn assert_pred2_helper_f64(
    ret: *mut AssertionResult,
    pred_text: *const i8,
    e1: *const i8,
    e2: *const i8,
    pred: BitEqualToF64,
    v1: *const f64,
    v2: *const f64,
) {
    if pred.call(*v1, *v2) {
        assertion_success(ret);
        return;
    }
    {
        rt::temp!(t, AssertionResult);
        rt::temp!(t_2, string);
        rt::temp!(t_3, string);
        assertion_failure(t.p());
        AssertionResult::construct_copy(
            ret,
            AssertionResult::shl::<string>(
                AssertionResult::shl(
                    AssertionResult::shl_str(
                        AssertionResult::shl(
                            AssertionResult::shl::<string>(
                                AssertionResult::shl(
                                    AssertionResult::shl_str(
                                        AssertionResult::shl(
                                            AssertionResult::shl(
                                                AssertionResult::shl_str(
                                                    AssertionResult::shl(
                                                        AssertionResult::shl_str(
                                                            AssertionResult::shl(
                                                                AssertionResult::shl_str(
                                                                    t.live(),
                                                                    &raw const pred_text,
                                                                ),
                                                                rt::literal(b"(\0"),
                                                            ),
                                                            &raw const e1,
                                                        ),
                                                        rt::literal(b", \0"),
                                                    ),
                                                    &raw const e2,
                                                ),
                                                rt::literal(b") evaluates to false, where\0"),
                                            ),
                                            rt::literal(b"\n\0"),
                                        ),
                                        &raw const e1,
                                    ),
                                    rt::literal(b" evaluates to \0"),
                                ),
                                {
                                    print_to_string_f64(t_2.p(), v1);
                                    t_2.live()
                                },
                            ),
                            rt::literal(b"\n\0"),
                        ),
                        &raw const e2,
                    ),
                    rt::literal(b" evaluates to \0"),
                ),
                {
                    print_to_string_f64(t_3.p(), v2);
                    t_3.live()
                },
            ),
        );
    }
}

pub unsafe fn assert_pred2_helper_f32(
    ret: *mut AssertionResult,
    pred_text: *const i8,
    e1: *const i8,
    e2: *const i8,
    pred: BitEqualToF32,
    v1: *const f32,
    v2: *const f32,
) {
    if pred.call(*v1, *v2) {
        assertion_success(ret);
        return;
    }
    {
        rt::temp!(t, AssertionResult);
        rt::temp!(t_2, string);
        rt::temp!(t_3, string);
        assertion_failure(t.p());
        AssertionResult::construct_copy(
            ret,
            AssertionResult::shl::<string>(
                AssertionResult::shl(
                    AssertionResult::shl_str(
                        AssertionResult::shl(
                            AssertionResult::shl::<string>(
                                AssertionResult::shl(
                                    AssertionResult::shl_str(
                                        AssertionResult::shl(
                                            AssertionResult::shl(
                                                AssertionResult::shl_str(
                                                    AssertionResult::shl(
                                                        AssertionResult::shl_str(
                                                            AssertionResult::shl(
                                                                AssertionResult::shl_str(
                                                                    t.live(),
                                                                    &raw const pred_text,
                                                                ),
                                                                rt::literal(b"(\0"),
                                                            ),
                                                            &raw const e1,
                                                        ),
                                                        rt::literal(b", \0"),
                                                    ),
                                                    &raw const e2,
                                                ),
                                                rt::literal(b") evaluates to false, where\0"),
                                            ),
                                            rt::literal(b"\n\0"),
                                        ),
                                        &raw const e1,
                                    ),
                                    rt::literal(b" evaluates to \0"),
                                ),
                                {
                                    print_to_string_f32(t_2.p(), v1);
                                    t_2.live()
                                },
                            ),
                            rt::literal(b"\n\0"),
                        ),
                        &raw const e2,
                    ),
                    rt::literal(b" evaluates to \0"),
                ),
                {
                    print_to_string_f32(t_3.p(), v2);
                    t_3.live()
                },
            ),
        );
    }
}

pub unsafe fn assert_pred2_helper<Pred: Copy, T1: Copy>(
    ret: *mut AssertionResult,
    pred_text: *const i8,
    e1: *const i8,
    e2: *const i8,
    pred: Pred,
    v1: *const T1,
    v2: *const T1,
) where
    equal_to<T1>: Call<T1, T1>,
    ostream: Shl<T1>,
{
    if <equal_to<T1> as Call<T1, T1>>::call(equal_to::<T1> { _empty: 0, _of: PhantomData }, *v1, *v2) {
        assertion_success(ret);
        return;
    }
    {
        rt::temp!(t, AssertionResult);
        rt::temp!(t_2, string);
        rt::temp!(t_3, string);
        assertion_failure(t.p());
        AssertionResult::construct_copy(
            ret,
            AssertionResult::shl::<string>(
                AssertionResult::shl(
                    AssertionResult::shl_str(
                        AssertionResult::shl(
                            AssertionResult::shl::<string>(
                                AssertionResult::shl(
                                    AssertionResult::shl_str(
                                        AssertionResult::shl(
                                            AssertionResult::shl(
                                                AssertionResult::shl_str(
                                                    AssertionResult::shl(
                                                        AssertionResult::shl_str(
                                                            AssertionResult::shl(
                                                                AssertionResult::shl_str(
                                                                    t.live(),
                                                                    &raw const pred_text,
                                                                ),
                                                                rt::literal(b"(\0"),
                                                            ),
                                                            &raw const e1,
                                                        ),
                                                        rt::literal(b", \0"),
                                                    ),
                                                    &raw const e2,
                                                ),
                                                rt::literal(b") evaluates to false, where\0"),
                                            ),
                                            rt::literal(b"\n\0"),
                                        ),
                                        &raw const e1,
                                    ),
                                    rt::literal(b" evaluates to \0"),
                                ),
                                {
                                    print_to_string_3(t_2.p(), v1);
                                    t_2.live()
                                },
                            ),
                            rt::literal(b"\n\0"),
                        ),
                        &raw const e2,
                    ),
                    rt::literal(b" evaluates to \0"),
                ),
                {
                    print_to_string_3(t_3.p(), v2);
                    t_3.live()
                },
            ),
        );
    }
}

pub unsafe fn assert_pred2_helper_i8(
    ret: *mut AssertionResult,
    pred_text: *const i8,
    e1: *const i8,
    e2: *const i8,
    pred: BitEqualToI8,
    v1: *const i8,
    v2: *const i8,
) {
    if (equal_to::<i8> { _empty: 0, _of: PhantomData }).call_i8(*v1, *v2) {
        assertion_success(ret);
        return;
    }
    {
        rt::temp!(t, AssertionResult);
        rt::temp!(t_2, string);
        rt::temp!(t_3, string);
        assertion_failure(t.p());
        AssertionResult::construct_copy(
            ret,
            AssertionResult::shl::<string>(
                AssertionResult::shl(
                    AssertionResult::shl_str(
                        AssertionResult::shl(
                            AssertionResult::shl::<string>(
                                AssertionResult::shl(
                                    AssertionResult::shl_str(
                                        AssertionResult::shl(
                                            AssertionResult::shl(
                                                AssertionResult::shl_str(
                                                    AssertionResult::shl(
                                                        AssertionResult::shl_str(
                                                            AssertionResult::shl(
                                                                AssertionResult::shl_str(
                                                                    t.live(),
                                                                    &raw const pred_text,
                                                                ),
                                                                rt::literal(b"(\0"),
                                                            ),
                                                            &raw const e1,
                                                        ),
                                                        rt::literal(b", \0"),
                                                    ),
                                                    &raw const e2,
                                                ),
                                                rt::literal(b") evaluates to false, where\0"),
                                            ),
                                            rt::literal(b"\n\0"),
                                        ),
                                        &raw const e1,
                                    ),
                                    rt::literal(b" evaluates to \0"),
                                ),
                                {
                                    print_to_string_i8(t_2.p(), v1);
                                    t_2.live()
                                },
                            ),
                            rt::literal(b"\n\0"),
                        ),
                        &raw const e2,
                    ),
                    rt::literal(b" evaluates to \0"),
                ),
                {
                    print_to_string_i8(t_3.p(), v2);
                    t_3.live()
                },
            ),
        );
    }
}

pub unsafe fn assert_pred2_helper_u8(
    ret: *mut AssertionResult,
    pred_text: *const i8,
    e1: *const i8,
    e2: *const i8,
    pred: BitEqualToU8,
    v1: *const u8,
    v2: *const u8,
) {
    if (equal_to::<u8> { _empty: 0, _of: PhantomData }).call_2(*v1, *v2) {
        assertion_success(ret);
        return;
    }
    {
        rt::temp!(t, AssertionResult);
        rt::temp!(t_2, string);
        rt::temp!(t_3, string);
        assertion_failure(t.p());
        AssertionResult::construct_copy(
            ret,
            AssertionResult::shl::<string>(
                AssertionResult::shl(
                    AssertionResult::shl_str(
                        AssertionResult::shl(
                            AssertionResult::shl::<string>(
                                AssertionResult::shl(
                                    AssertionResult::shl_str(
                                        AssertionResult::shl(
                                            AssertionResult::shl(
                                                AssertionResult::shl_str(
                                                    AssertionResult::shl(
                                                        AssertionResult::shl_str(
                                                            AssertionResult::shl(
                                                                AssertionResult::shl_str(
                                                                    t.live(),
                                                                    &raw const pred_text,
                                                                ),
                                                                rt::literal(b"(\0"),
                                                            ),
                                                            &raw const e1,
                                                        ),
                                                        rt::literal(b", \0"),
                                                    ),
                                                    &raw const e2,
                                                ),
                                                rt::literal(b") evaluates to false, where\0"),
                                            ),
                                            rt::literal(b"\n\0"),
                                        ),
                                        &raw const e1,
                                    ),
                                    rt::literal(b" evaluates to \0"),
                                ),
                                {
                                    print_to_string_u8(t_2.p(), v1);
                                    t_2.live()
                                },
                            ),
                            rt::literal(b"\n\0"),
                        ),
                        &raw const e2,
                    ),
                    rt::literal(b" evaluates to \0"),
                ),
                {
                    print_to_string_u8(t_3.p(), v2);
                    t_3.live()
                },
            ),
        );
    }
}

macro_rules! expect_pred2 {
    ($pred:expr, $v1:expr, $v2:expr, $t:ty, $t_2:ty) => {
        {
            let mut gtest_ar = rt::room!(crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::AssertionResult);
            crate::third_party::googletest::src::googletest::include::gtest::gtest_pred_impl::assert_pred2_helper::<$t, $t_2>(&raw mut gtest_ar, c"pred".as_ptr(), c"v1".as_ptr(), c"v1".as_ptr(), $pred, $v1, $v2);
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message);
                    rt::temp!(t_2, crate::third_party::googletest::src::googletest::include::gtest::gtest::AssertHelper);
                    crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message::construct(t.p());
                    let a = t.live() as *const crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message;
                    crate::third_party::googletest::src::googletest::include::gtest::gtest::AssertHelper::construct(t_2.p(), crate::third_party::googletest::src::googletest::include::gtest::gtest_test_part::TestPartResultType::NonFatalFailure, c"../../test/unittests/base/hashing-unittest.cc".as_ptr(), 177, crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::AssertionResult::failure_message(&raw const gtest_ar));
                    crate::third_party::googletest::src::googletest::include::gtest::gtest::AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    };
}
pub(crate) use expect_pred2;

macro_rules! expect_pred2_2 {
    ($pred:expr, $v1:expr, $v2:expr, $t:ty, $t_2:ty) => {
        {
            let mut gtest_ar = rt::room!(crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::AssertionResult);
            crate::third_party::googletest::src::googletest::include::gtest::gtest_pred_impl::assert_pred2_helper::<$t, $t_2>(&raw mut gtest_ar, c"pred".as_ptr(), c"v2".as_ptr(), c"v2".as_ptr(), $pred, $v1, $v2);
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message);
                    rt::temp!(t_2, crate::third_party::googletest::src::googletest::include::gtest::gtest::AssertHelper);
                    crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message::construct(t.p());
                    let a = t.live() as *const crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message;
                    crate::third_party::googletest::src::googletest::include::gtest::gtest::AssertHelper::construct(t_2.p(), crate::third_party::googletest::src::googletest::include::gtest::gtest_test_part::TestPartResultType::NonFatalFailure, c"../../test/unittests/base/hashing-unittest.cc".as_ptr(), 178, crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::AssertionResult::failure_message(&raw const gtest_ar));
                    crate::third_party::googletest::src::googletest::include::gtest::gtest::AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    };
}
pub(crate) use expect_pred2_2;
