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

use crate::lib::functional::equal_to;
use crate::lib::string::basic_string;
use crate::src::base::hashing::{
    BitEqualToF32, BitEqualToF64, BitEqualToI16, BitEqualToI32, BitEqualToI64, BitEqualToI8, BitEqualToIsize,
    BitEqualToU16, BitEqualToU32, BitEqualToU64, BitEqualToU8, BitEqualToUsize,
};
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::gtest_printers::{
    print_to_string_i8, print_to_string_u8,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::AssertionResult;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_printers::{
    print_to_string, print_to_string_f32, print_to_string_f64,
};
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
        rt::temp!(t_2, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        assertion_failure(t.p());
        AssertionResult::construct_copy(
            ret,
            AssertionResult::shl::<basic_string<i8>>(
                AssertionResult::shl::<[i8; 15]>(
                    AssertionResult::shl_str(
                        AssertionResult::shl::<[i8; 2]>(
                            AssertionResult::shl::<basic_string<i8>>(
                                AssertionResult::shl::<[i8; 15]>(
                                    AssertionResult::shl_str(
                                        AssertionResult::shl::<[i8; 2]>(
                                            AssertionResult::shl::<[i8; 28]>(
                                                AssertionResult::shl_str(
                                                    AssertionResult::shl::<[i8; 3]>(
                                                        AssertionResult::shl_str(
                                                            AssertionResult::shl::<[i8; 2]>(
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
        rt::temp!(t_2, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        assertion_failure(t.p());
        AssertionResult::construct_copy(
            ret,
            AssertionResult::shl::<basic_string<i8>>(
                AssertionResult::shl::<[i8; 15]>(
                    AssertionResult::shl_str(
                        AssertionResult::shl::<[i8; 2]>(
                            AssertionResult::shl::<basic_string<i8>>(
                                AssertionResult::shl::<[i8; 15]>(
                                    AssertionResult::shl_str(
                                        AssertionResult::shl::<[i8; 2]>(
                                            AssertionResult::shl::<[i8; 28]>(
                                                AssertionResult::shl_str(
                                                    AssertionResult::shl::<[i8; 3]>(
                                                        AssertionResult::shl_str(
                                                            AssertionResult::shl::<[i8; 2]>(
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

pub unsafe fn assert_pred2_helper_i32(
    ret: *mut AssertionResult,
    pred_text: *const i8,
    e1: *const i8,
    e2: *const i8,
    pred: BitEqualToI32,
    v1: *const i32,
    v2: *const i32,
) {
    if (equal_to::<i32> { _empty: 0, _of: std::marker::PhantomData }).call_5(*v1, *v2) {
        assertion_success(ret);
        return;
    }
    {
        rt::temp!(t, AssertionResult);
        rt::temp!(t_2, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        assertion_failure(t.p());
        AssertionResult::construct_copy(
            ret,
            AssertionResult::shl::<basic_string<i8>>(
                AssertionResult::shl::<[i8; 15]>(
                    AssertionResult::shl_str(
                        AssertionResult::shl::<[i8; 2]>(
                            AssertionResult::shl::<basic_string<i8>>(
                                AssertionResult::shl::<[i8; 15]>(
                                    AssertionResult::shl_str(
                                        AssertionResult::shl::<[i8; 2]>(
                                            AssertionResult::shl::<[i8; 28]>(
                                                AssertionResult::shl_str(
                                                    AssertionResult::shl::<[i8; 3]>(
                                                        AssertionResult::shl_str(
                                                            AssertionResult::shl::<[i8; 2]>(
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
                                    print_to_string::<i32>(t_2.p(), v1);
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
                    print_to_string::<i32>(t_3.p(), v2);
                    t_3.live()
                },
            ),
        );
    }
}

pub unsafe fn assert_pred2_helper_i64(
    ret: *mut AssertionResult,
    pred_text: *const i8,
    e1: *const i8,
    e2: *const i8,
    pred: BitEqualToI64,
    v1: *const i64,
    v2: *const i64,
) {
    if (equal_to::<i64> { _empty: 0, _of: std::marker::PhantomData }).call_i64(*v1, *v2) {
        assertion_success(ret);
        return;
    }
    {
        rt::temp!(t, AssertionResult);
        rt::temp!(t_2, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        assertion_failure(t.p());
        AssertionResult::construct_copy(
            ret,
            AssertionResult::shl::<basic_string<i8>>(
                AssertionResult::shl::<[i8; 15]>(
                    AssertionResult::shl_str(
                        AssertionResult::shl::<[i8; 2]>(
                            AssertionResult::shl::<basic_string<i8>>(
                                AssertionResult::shl::<[i8; 15]>(
                                    AssertionResult::shl_str(
                                        AssertionResult::shl::<[i8; 2]>(
                                            AssertionResult::shl::<[i8; 28]>(
                                                AssertionResult::shl_str(
                                                    AssertionResult::shl::<[i8; 3]>(
                                                        AssertionResult::shl_str(
                                                            AssertionResult::shl::<[i8; 2]>(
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
                                    print_to_string::<i64>(t_2.p(), v1);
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
                    print_to_string::<i64>(t_3.p(), v2);
                    t_3.live()
                },
            ),
        );
    }
}

pub unsafe fn assert_pred2_helper_isize(
    ret: *mut AssertionResult,
    pred_text: *const i8,
    e1: *const i8,
    e2: *const i8,
    pred: BitEqualToIsize,
    v1: *const isize,
    v2: *const isize,
) {
    if (equal_to::<isize> { _empty: 0, _of: std::marker::PhantomData }).call_isize(*v1, *v2) {
        assertion_success(ret);
        return;
    }
    {
        rt::temp!(t, AssertionResult);
        rt::temp!(t_2, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        assertion_failure(t.p());
        AssertionResult::construct_copy(
            ret,
            AssertionResult::shl::<basic_string<i8>>(
                AssertionResult::shl::<[i8; 15]>(
                    AssertionResult::shl_str(
                        AssertionResult::shl::<[i8; 2]>(
                            AssertionResult::shl::<basic_string<i8>>(
                                AssertionResult::shl::<[i8; 15]>(
                                    AssertionResult::shl_str(
                                        AssertionResult::shl::<[i8; 2]>(
                                            AssertionResult::shl::<[i8; 28]>(
                                                AssertionResult::shl_str(
                                                    AssertionResult::shl::<[i8; 3]>(
                                                        AssertionResult::shl_str(
                                                            AssertionResult::shl::<[i8; 2]>(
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
                                    print_to_string::<isize>(t_2.p(), v1);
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
                    print_to_string::<isize>(t_3.p(), v2);
                    t_3.live()
                },
            ),
        );
    }
}

pub unsafe fn assert_pred2_helper_i16(
    ret: *mut AssertionResult,
    pred_text: *const i8,
    e1: *const i8,
    e2: *const i8,
    pred: BitEqualToI16,
    v1: *const i16,
    v2: *const i16,
) {
    if (equal_to::<i16> { _empty: 0, _of: std::marker::PhantomData }).call_i16(*v1, *v2) {
        assertion_success(ret);
        return;
    }
    {
        rt::temp!(t, AssertionResult);
        rt::temp!(t_2, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        assertion_failure(t.p());
        AssertionResult::construct_copy(
            ret,
            AssertionResult::shl::<basic_string<i8>>(
                AssertionResult::shl::<[i8; 15]>(
                    AssertionResult::shl_str(
                        AssertionResult::shl::<[i8; 2]>(
                            AssertionResult::shl::<basic_string<i8>>(
                                AssertionResult::shl::<[i8; 15]>(
                                    AssertionResult::shl_str(
                                        AssertionResult::shl::<[i8; 2]>(
                                            AssertionResult::shl::<[i8; 28]>(
                                                AssertionResult::shl_str(
                                                    AssertionResult::shl::<[i8; 3]>(
                                                        AssertionResult::shl_str(
                                                            AssertionResult::shl::<[i8; 2]>(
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
                                    print_to_string::<i16>(t_2.p(), v1);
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
                    print_to_string::<i16>(t_3.p(), v2);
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
    if (equal_to::<i8> { _empty: 0, _of: std::marker::PhantomData }).call_i8(*v1, *v2) {
        assertion_success(ret);
        return;
    }
    {
        rt::temp!(t, AssertionResult);
        rt::temp!(t_2, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        assertion_failure(t.p());
        AssertionResult::construct_copy(
            ret,
            AssertionResult::shl::<basic_string<i8>>(
                AssertionResult::shl::<[i8; 15]>(
                    AssertionResult::shl_str(
                        AssertionResult::shl::<[i8; 2]>(
                            AssertionResult::shl::<basic_string<i8>>(
                                AssertionResult::shl::<[i8; 15]>(
                                    AssertionResult::shl_str(
                                        AssertionResult::shl::<[i8; 2]>(
                                            AssertionResult::shl::<[i8; 28]>(
                                                AssertionResult::shl_str(
                                                    AssertionResult::shl::<[i8; 3]>(
                                                        AssertionResult::shl_str(
                                                            AssertionResult::shl::<[i8; 2]>(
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
    if (equal_to::<u8> { _empty: 0, _of: std::marker::PhantomData }).call_5(*v1, *v2) {
        assertion_success(ret);
        return;
    }
    {
        rt::temp!(t, AssertionResult);
        rt::temp!(t_2, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        assertion_failure(t.p());
        AssertionResult::construct_copy(
            ret,
            AssertionResult::shl::<basic_string<i8>>(
                AssertionResult::shl::<[i8; 15]>(
                    AssertionResult::shl_str(
                        AssertionResult::shl::<[i8; 2]>(
                            AssertionResult::shl::<basic_string<i8>>(
                                AssertionResult::shl::<[i8; 15]>(
                                    AssertionResult::shl_str(
                                        AssertionResult::shl::<[i8; 2]>(
                                            AssertionResult::shl::<[i8; 28]>(
                                                AssertionResult::shl_str(
                                                    AssertionResult::shl::<[i8; 3]>(
                                                        AssertionResult::shl_str(
                                                            AssertionResult::shl::<[i8; 2]>(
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

pub unsafe fn assert_pred2_helper_u32(
    ret: *mut AssertionResult,
    pred_text: *const i8,
    e1: *const i8,
    e2: *const i8,
    pred: BitEqualToU32,
    v1: *const u32,
    v2: *const u32,
) {
    if (equal_to::<u32> { _empty: 0, _of: std::marker::PhantomData }).call_5(*v1, *v2) {
        assertion_success(ret);
        return;
    }
    {
        rt::temp!(t, AssertionResult);
        rt::temp!(t_2, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        assertion_failure(t.p());
        AssertionResult::construct_copy(
            ret,
            AssertionResult::shl::<basic_string<i8>>(
                AssertionResult::shl::<[i8; 15]>(
                    AssertionResult::shl_str(
                        AssertionResult::shl::<[i8; 2]>(
                            AssertionResult::shl::<basic_string<i8>>(
                                AssertionResult::shl::<[i8; 15]>(
                                    AssertionResult::shl_str(
                                        AssertionResult::shl::<[i8; 2]>(
                                            AssertionResult::shl::<[i8; 28]>(
                                                AssertionResult::shl_str(
                                                    AssertionResult::shl::<[i8; 3]>(
                                                        AssertionResult::shl_str(
                                                            AssertionResult::shl::<[i8; 2]>(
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
                                    print_to_string::<u32>(t_2.p(), v1);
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
                    print_to_string::<u32>(t_3.p(), v2);
                    t_3.live()
                },
            ),
        );
    }
}

pub unsafe fn assert_pred2_helper_u64(
    ret: *mut AssertionResult,
    pred_text: *const i8,
    e1: *const i8,
    e2: *const i8,
    pred: BitEqualToU64,
    v1: *const u64,
    v2: *const u64,
) {
    if (equal_to::<u64> { _empty: 0, _of: std::marker::PhantomData }).call_u64(*v1, *v2) {
        assertion_success(ret);
        return;
    }
    {
        rt::temp!(t, AssertionResult);
        rt::temp!(t_2, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        assertion_failure(t.p());
        AssertionResult::construct_copy(
            ret,
            AssertionResult::shl::<basic_string<i8>>(
                AssertionResult::shl::<[i8; 15]>(
                    AssertionResult::shl_str(
                        AssertionResult::shl::<[i8; 2]>(
                            AssertionResult::shl::<basic_string<i8>>(
                                AssertionResult::shl::<[i8; 15]>(
                                    AssertionResult::shl_str(
                                        AssertionResult::shl::<[i8; 2]>(
                                            AssertionResult::shl::<[i8; 28]>(
                                                AssertionResult::shl_str(
                                                    AssertionResult::shl::<[i8; 3]>(
                                                        AssertionResult::shl_str(
                                                            AssertionResult::shl::<[i8; 2]>(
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
                                    print_to_string::<u64>(t_2.p(), v1);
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
                    print_to_string::<u64>(t_3.p(), v2);
                    t_3.live()
                },
            ),
        );
    }
}

pub unsafe fn assert_pred2_helper_usize(
    ret: *mut AssertionResult,
    pred_text: *const i8,
    e1: *const i8,
    e2: *const i8,
    pred: BitEqualToUsize,
    v1: *const usize,
    v2: *const usize,
) {
    if (equal_to::<usize> { _empty: 0, _of: std::marker::PhantomData }).call_usize(*v1, *v2) {
        assertion_success(ret);
        return;
    }
    {
        rt::temp!(t, AssertionResult);
        rt::temp!(t_2, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        assertion_failure(t.p());
        AssertionResult::construct_copy(
            ret,
            AssertionResult::shl::<basic_string<i8>>(
                AssertionResult::shl::<[i8; 15]>(
                    AssertionResult::shl_str(
                        AssertionResult::shl::<[i8; 2]>(
                            AssertionResult::shl::<basic_string<i8>>(
                                AssertionResult::shl::<[i8; 15]>(
                                    AssertionResult::shl_str(
                                        AssertionResult::shl::<[i8; 2]>(
                                            AssertionResult::shl::<[i8; 28]>(
                                                AssertionResult::shl_str(
                                                    AssertionResult::shl::<[i8; 3]>(
                                                        AssertionResult::shl_str(
                                                            AssertionResult::shl::<[i8; 2]>(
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
                                    print_to_string::<usize>(t_2.p(), v1);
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
                    print_to_string::<usize>(t_3.p(), v2);
                    t_3.live()
                },
            ),
        );
    }
}

pub unsafe fn assert_pred2_helper_u16(
    ret: *mut AssertionResult,
    pred_text: *const i8,
    e1: *const i8,
    e2: *const i8,
    pred: BitEqualToU16,
    v1: *const u16,
    v2: *const u16,
) {
    if (equal_to::<u16> { _empty: 0, _of: std::marker::PhantomData }).call_5(*v1, *v2) {
        assertion_success(ret);
        return;
    }
    {
        rt::temp!(t, AssertionResult);
        rt::temp!(t_2, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        assertion_failure(t.p());
        AssertionResult::construct_copy(
            ret,
            AssertionResult::shl::<basic_string<i8>>(
                AssertionResult::shl::<[i8; 15]>(
                    AssertionResult::shl_str(
                        AssertionResult::shl::<[i8; 2]>(
                            AssertionResult::shl::<basic_string<i8>>(
                                AssertionResult::shl::<[i8; 15]>(
                                    AssertionResult::shl_str(
                                        AssertionResult::shl::<[i8; 2]>(
                                            AssertionResult::shl::<[i8; 28]>(
                                                AssertionResult::shl_str(
                                                    AssertionResult::shl::<[i8; 3]>(
                                                        AssertionResult::shl_str(
                                                            AssertionResult::shl::<[i8; 2]>(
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
                                    print_to_string::<u16>(t_2.p(), v1);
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
                    print_to_string::<u16>(t_3.p(), v2);
                    t_3.live()
                },
            ),
        );
    }
}
