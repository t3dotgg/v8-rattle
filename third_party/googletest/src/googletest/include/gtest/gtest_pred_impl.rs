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

use crate::lib::__functional::operations::__Cr_equal_to_7c429;
use crate::lib::string::basic_string;
use crate::src::base::hashing::{
    bit_equal_to_f32, bit_equal_to_f64, bit_equal_to_i16, bit_equal_to_i32, bit_equal_to_i64, bit_equal_to_i8,
    bit_equal_to_isize, bit_equal_to_u16, bit_equal_to_u32, bit_equal_to_u64, bit_equal_to_u8, bit_equal_to_usize,
};
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::gtest_printers::{
    PrintToString_i16, PrintToString_i64, PrintToString_i8, PrintToString_u16, PrintToString_u64, PrintToString_u8,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::AssertionResult;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_printers::{
    PrintToString_f32, PrintToString_f64, PrintToString_u32, PrintToString_usize, testing_PrintToString_T_1230_49503,
    testing_PrintToString_T_1230_d274f,
};
use crate::third_party::googletest::src::googletest::src::gtest_assertion_result::{AssertionFailure, AssertionSuccess};

/// Helper function for implementing {EXPECT|ASSERT}_PRED2.  Don't use
/// this in your code.
pub unsafe fn AssertPred2Helper_bit_equal_to_f64_f64_f64(
    ret: *mut AssertionResult,
    pred_text: *const i8,
    e1: *const i8,
    e2: *const i8,
    pred: bit_equal_to_f64,
    v1: *const f64,
    v2: *const f64,
) {
    if pred.call(*v1, *v2) {
        AssertionSuccess(ret);
        return;
    }
    {
        rt::temp!(t_1, AssertionResult);
        rt::temp!(t_2, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        AssertionFailure(t_1.p());
        AssertionResult::ctor(
            ret,
            AssertionResult::op_shl_string(
                AssertionResult::op_shl::<15>(
                    AssertionResult::op_shl_const_i8_ptr(
                        AssertionResult::op_shl::<2>(
                            AssertionResult::op_shl_string(
                                AssertionResult::op_shl::<15>(
                                    AssertionResult::op_shl_const_i8_ptr(
                                        AssertionResult::op_shl::<2>(
                                            AssertionResult::op_shl::<28>(
                                                AssertionResult::op_shl_const_i8_ptr(
                                                    AssertionResult::op_shl::<3>(
                                                        AssertionResult::op_shl_const_i8_ptr(
                                                            AssertionResult::op_shl::<2>(
                                                                AssertionResult::op_shl_const_i8_ptr(
                                                                    t_1.live(),
                                                                    &raw const pred_text,
                                                                ),
                                                                c"(".as_ptr() as *const [i8; 2],
                                                            ),
                                                            &raw const e1,
                                                        ),
                                                        c", ".as_ptr() as *const [i8; 3],
                                                    ),
                                                    &raw const e2,
                                                ),
                                                c") evaluates to false, where".as_ptr() as *const [i8; 28],
                                            ),
                                            c"\n".as_ptr() as *const [i8; 2],
                                        ),
                                        &raw const e1,
                                    ),
                                    c" evaluates to ".as_ptr() as *const [i8; 15],
                                ),
                                {
                                    PrintToString_f64(t_2.p(), v1);
                                    t_2.live()
                                },
                            ),
                            c"\n".as_ptr() as *const [i8; 2],
                        ),
                        &raw const e2,
                    ),
                    c" evaluates to ".as_ptr() as *const [i8; 15],
                ),
                {
                    PrintToString_f64(t_3.p(), v2);
                    t_3.live()
                },
            ),
        );
    }
}

pub unsafe fn AssertPred2Helper_bit_equal_to_f32_f32_f32(
    ret: *mut AssertionResult,
    pred_text: *const i8,
    e1: *const i8,
    e2: *const i8,
    pred: bit_equal_to_f32,
    v1: *const f32,
    v2: *const f32,
) {
    if pred.call(*v1, *v2) {
        AssertionSuccess(ret);
        return;
    }
    {
        rt::temp!(t_1, AssertionResult);
        rt::temp!(t_2, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        AssertionFailure(t_1.p());
        AssertionResult::ctor(
            ret,
            AssertionResult::op_shl_string(
                AssertionResult::op_shl::<15>(
                    AssertionResult::op_shl_const_i8_ptr(
                        AssertionResult::op_shl::<2>(
                            AssertionResult::op_shl_string(
                                AssertionResult::op_shl::<15>(
                                    AssertionResult::op_shl_const_i8_ptr(
                                        AssertionResult::op_shl::<2>(
                                            AssertionResult::op_shl::<28>(
                                                AssertionResult::op_shl_const_i8_ptr(
                                                    AssertionResult::op_shl::<3>(
                                                        AssertionResult::op_shl_const_i8_ptr(
                                                            AssertionResult::op_shl::<2>(
                                                                AssertionResult::op_shl_const_i8_ptr(
                                                                    t_1.live(),
                                                                    &raw const pred_text,
                                                                ),
                                                                c"(".as_ptr() as *const [i8; 2],
                                                            ),
                                                            &raw const e1,
                                                        ),
                                                        c", ".as_ptr() as *const [i8; 3],
                                                    ),
                                                    &raw const e2,
                                                ),
                                                c") evaluates to false, where".as_ptr() as *const [i8; 28],
                                            ),
                                            c"\n".as_ptr() as *const [i8; 2],
                                        ),
                                        &raw const e1,
                                    ),
                                    c" evaluates to ".as_ptr() as *const [i8; 15],
                                ),
                                {
                                    PrintToString_f32(t_2.p(), v1);
                                    t_2.live()
                                },
                            ),
                            c"\n".as_ptr() as *const [i8; 2],
                        ),
                        &raw const e2,
                    ),
                    c" evaluates to ".as_ptr() as *const [i8; 15],
                ),
                {
                    PrintToString_f32(t_3.p(), v2);
                    t_3.live()
                },
            ),
        );
    }
}

pub unsafe fn AssertPred2Helper_bit_equal_to_i32_i32_i32(
    ret: *mut AssertionResult,
    pred_text: *const i8,
    e1: *const i8,
    e2: *const i8,
    pred: bit_equal_to_i32,
    v1: *const i32,
    v2: *const i32,
) {
    if (__Cr_equal_to_7c429::<i32> { _empty: 0, _of: std::marker::PhantomData }).__Cr_call_T_T_const_d51b9(*v1, *v2) {
        AssertionSuccess(ret);
        return;
    }
    {
        rt::temp!(t_1, AssertionResult);
        rt::temp!(t_2, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        AssertionFailure(t_1.p());
        AssertionResult::ctor(
            ret,
            AssertionResult::op_shl_string(
                AssertionResult::op_shl::<15>(
                    AssertionResult::op_shl_const_i8_ptr(
                        AssertionResult::op_shl::<2>(
                            AssertionResult::op_shl_string(
                                AssertionResult::op_shl::<15>(
                                    AssertionResult::op_shl_const_i8_ptr(
                                        AssertionResult::op_shl::<2>(
                                            AssertionResult::op_shl::<28>(
                                                AssertionResult::op_shl_const_i8_ptr(
                                                    AssertionResult::op_shl::<3>(
                                                        AssertionResult::op_shl_const_i8_ptr(
                                                            AssertionResult::op_shl::<2>(
                                                                AssertionResult::op_shl_const_i8_ptr(
                                                                    t_1.live(),
                                                                    &raw const pred_text,
                                                                ),
                                                                c"(".as_ptr() as *const [i8; 2],
                                                            ),
                                                            &raw const e1,
                                                        ),
                                                        c", ".as_ptr() as *const [i8; 3],
                                                    ),
                                                    &raw const e2,
                                                ),
                                                c") evaluates to false, where".as_ptr() as *const [i8; 28],
                                            ),
                                            c"\n".as_ptr() as *const [i8; 2],
                                        ),
                                        &raw const e1,
                                    ),
                                    c" evaluates to ".as_ptr() as *const [i8; 15],
                                ),
                                {
                                    testing_PrintToString_T_1230_49503(t_2.p(), v1);
                                    t_2.live()
                                },
                            ),
                            c"\n".as_ptr() as *const [i8; 2],
                        ),
                        &raw const e2,
                    ),
                    c" evaluates to ".as_ptr() as *const [i8; 15],
                ),
                {
                    testing_PrintToString_T_1230_49503(t_3.p(), v2);
                    t_3.live()
                },
            ),
        );
    }
}

pub unsafe fn AssertPred2Helper_bit_equal_to_i64_i64_i64(
    ret: *mut AssertionResult,
    pred_text: *const i8,
    e1: *const i8,
    e2: *const i8,
    pred: bit_equal_to_i64,
    v1: *const i64,
    v2: *const i64,
) {
    if (__Cr_equal_to_7c429::<i64> { _empty: 0, _of: std::marker::PhantomData }).call_i64_ref(*v1, *v2) {
        AssertionSuccess(ret);
        return;
    }
    {
        rt::temp!(t_1, AssertionResult);
        rt::temp!(t_2, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        AssertionFailure(t_1.p());
        AssertionResult::ctor(
            ret,
            AssertionResult::op_shl_string(
                AssertionResult::op_shl::<15>(
                    AssertionResult::op_shl_const_i8_ptr(
                        AssertionResult::op_shl::<2>(
                            AssertionResult::op_shl_string(
                                AssertionResult::op_shl::<15>(
                                    AssertionResult::op_shl_const_i8_ptr(
                                        AssertionResult::op_shl::<2>(
                                            AssertionResult::op_shl::<28>(
                                                AssertionResult::op_shl_const_i8_ptr(
                                                    AssertionResult::op_shl::<3>(
                                                        AssertionResult::op_shl_const_i8_ptr(
                                                            AssertionResult::op_shl::<2>(
                                                                AssertionResult::op_shl_const_i8_ptr(
                                                                    t_1.live(),
                                                                    &raw const pred_text,
                                                                ),
                                                                c"(".as_ptr() as *const [i8; 2],
                                                            ),
                                                            &raw const e1,
                                                        ),
                                                        c", ".as_ptr() as *const [i8; 3],
                                                    ),
                                                    &raw const e2,
                                                ),
                                                c") evaluates to false, where".as_ptr() as *const [i8; 28],
                                            ),
                                            c"\n".as_ptr() as *const [i8; 2],
                                        ),
                                        &raw const e1,
                                    ),
                                    c" evaluates to ".as_ptr() as *const [i8; 15],
                                ),
                                {
                                    PrintToString_i64(t_2.p(), v1);
                                    t_2.live()
                                },
                            ),
                            c"\n".as_ptr() as *const [i8; 2],
                        ),
                        &raw const e2,
                    ),
                    c" evaluates to ".as_ptr() as *const [i8; 15],
                ),
                {
                    PrintToString_i64(t_3.p(), v2);
                    t_3.live()
                },
            ),
        );
    }
}

pub unsafe fn AssertPred2Helper_bit_equal_to_isize_isize_isize(
    ret: *mut AssertionResult,
    pred_text: *const i8,
    e1: *const i8,
    e2: *const i8,
    pred: bit_equal_to_isize,
    v1: *const isize,
    v2: *const isize,
) {
    if (__Cr_equal_to_7c429::<isize> { _empty: 0, _of: std::marker::PhantomData }).call_isize_ref(*v1, *v2) {
        AssertionSuccess(ret);
        return;
    }
    {
        rt::temp!(t_1, AssertionResult);
        rt::temp!(t_2, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        AssertionFailure(t_1.p());
        AssertionResult::ctor(
            ret,
            AssertionResult::op_shl_string(
                AssertionResult::op_shl::<15>(
                    AssertionResult::op_shl_const_i8_ptr(
                        AssertionResult::op_shl::<2>(
                            AssertionResult::op_shl_string(
                                AssertionResult::op_shl::<15>(
                                    AssertionResult::op_shl_const_i8_ptr(
                                        AssertionResult::op_shl::<2>(
                                            AssertionResult::op_shl::<28>(
                                                AssertionResult::op_shl_const_i8_ptr(
                                                    AssertionResult::op_shl::<3>(
                                                        AssertionResult::op_shl_const_i8_ptr(
                                                            AssertionResult::op_shl::<2>(
                                                                AssertionResult::op_shl_const_i8_ptr(
                                                                    t_1.live(),
                                                                    &raw const pred_text,
                                                                ),
                                                                c"(".as_ptr() as *const [i8; 2],
                                                            ),
                                                            &raw const e1,
                                                        ),
                                                        c", ".as_ptr() as *const [i8; 3],
                                                    ),
                                                    &raw const e2,
                                                ),
                                                c") evaluates to false, where".as_ptr() as *const [i8; 28],
                                            ),
                                            c"\n".as_ptr() as *const [i8; 2],
                                        ),
                                        &raw const e1,
                                    ),
                                    c" evaluates to ".as_ptr() as *const [i8; 15],
                                ),
                                {
                                    testing_PrintToString_T_1230_d274f(t_2.p(), v1);
                                    t_2.live()
                                },
                            ),
                            c"\n".as_ptr() as *const [i8; 2],
                        ),
                        &raw const e2,
                    ),
                    c" evaluates to ".as_ptr() as *const [i8; 15],
                ),
                {
                    testing_PrintToString_T_1230_d274f(t_3.p(), v2);
                    t_3.live()
                },
            ),
        );
    }
}

pub unsafe fn AssertPred2Helper_bit_equal_to_i16_i16_i16(
    ret: *mut AssertionResult,
    pred_text: *const i8,
    e1: *const i8,
    e2: *const i8,
    pred: bit_equal_to_i16,
    v1: *const i16,
    v2: *const i16,
) {
    if (__Cr_equal_to_7c429::<i16> { _empty: 0, _of: std::marker::PhantomData }).call_i16_ref(*v1, *v2) {
        AssertionSuccess(ret);
        return;
    }
    {
        rt::temp!(t_1, AssertionResult);
        rt::temp!(t_2, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        AssertionFailure(t_1.p());
        AssertionResult::ctor(
            ret,
            AssertionResult::op_shl_string(
                AssertionResult::op_shl::<15>(
                    AssertionResult::op_shl_const_i8_ptr(
                        AssertionResult::op_shl::<2>(
                            AssertionResult::op_shl_string(
                                AssertionResult::op_shl::<15>(
                                    AssertionResult::op_shl_const_i8_ptr(
                                        AssertionResult::op_shl::<2>(
                                            AssertionResult::op_shl::<28>(
                                                AssertionResult::op_shl_const_i8_ptr(
                                                    AssertionResult::op_shl::<3>(
                                                        AssertionResult::op_shl_const_i8_ptr(
                                                            AssertionResult::op_shl::<2>(
                                                                AssertionResult::op_shl_const_i8_ptr(
                                                                    t_1.live(),
                                                                    &raw const pred_text,
                                                                ),
                                                                c"(".as_ptr() as *const [i8; 2],
                                                            ),
                                                            &raw const e1,
                                                        ),
                                                        c", ".as_ptr() as *const [i8; 3],
                                                    ),
                                                    &raw const e2,
                                                ),
                                                c") evaluates to false, where".as_ptr() as *const [i8; 28],
                                            ),
                                            c"\n".as_ptr() as *const [i8; 2],
                                        ),
                                        &raw const e1,
                                    ),
                                    c" evaluates to ".as_ptr() as *const [i8; 15],
                                ),
                                {
                                    PrintToString_i16(t_2.p(), v1);
                                    t_2.live()
                                },
                            ),
                            c"\n".as_ptr() as *const [i8; 2],
                        ),
                        &raw const e2,
                    ),
                    c" evaluates to ".as_ptr() as *const [i8; 15],
                ),
                {
                    PrintToString_i16(t_3.p(), v2);
                    t_3.live()
                },
            ),
        );
    }
}

pub unsafe fn AssertPred2Helper_bit_equal_to_i8_i8_i8(
    ret: *mut AssertionResult,
    pred_text: *const i8,
    e1: *const i8,
    e2: *const i8,
    pred: bit_equal_to_i8,
    v1: *const i8,
    v2: *const i8,
) {
    if (__Cr_equal_to_7c429::<i8> { _empty: 0, _of: std::marker::PhantomData }).call_i8_ref(*v1, *v2) {
        AssertionSuccess(ret);
        return;
    }
    {
        rt::temp!(t_1, AssertionResult);
        rt::temp!(t_2, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        AssertionFailure(t_1.p());
        AssertionResult::ctor(
            ret,
            AssertionResult::op_shl_string(
                AssertionResult::op_shl::<15>(
                    AssertionResult::op_shl_const_i8_ptr(
                        AssertionResult::op_shl::<2>(
                            AssertionResult::op_shl_string(
                                AssertionResult::op_shl::<15>(
                                    AssertionResult::op_shl_const_i8_ptr(
                                        AssertionResult::op_shl::<2>(
                                            AssertionResult::op_shl::<28>(
                                                AssertionResult::op_shl_const_i8_ptr(
                                                    AssertionResult::op_shl::<3>(
                                                        AssertionResult::op_shl_const_i8_ptr(
                                                            AssertionResult::op_shl::<2>(
                                                                AssertionResult::op_shl_const_i8_ptr(
                                                                    t_1.live(),
                                                                    &raw const pred_text,
                                                                ),
                                                                c"(".as_ptr() as *const [i8; 2],
                                                            ),
                                                            &raw const e1,
                                                        ),
                                                        c", ".as_ptr() as *const [i8; 3],
                                                    ),
                                                    &raw const e2,
                                                ),
                                                c") evaluates to false, where".as_ptr() as *const [i8; 28],
                                            ),
                                            c"\n".as_ptr() as *const [i8; 2],
                                        ),
                                        &raw const e1,
                                    ),
                                    c" evaluates to ".as_ptr() as *const [i8; 15],
                                ),
                                {
                                    PrintToString_i8(t_2.p(), v1);
                                    t_2.live()
                                },
                            ),
                            c"\n".as_ptr() as *const [i8; 2],
                        ),
                        &raw const e2,
                    ),
                    c" evaluates to ".as_ptr() as *const [i8; 15],
                ),
                {
                    PrintToString_i8(t_3.p(), v2);
                    t_3.live()
                },
            ),
        );
    }
}

pub unsafe fn AssertPred2Helper_bit_equal_to_u8_u8_u8(
    ret: *mut AssertionResult,
    pred_text: *const i8,
    e1: *const i8,
    e2: *const i8,
    pred: bit_equal_to_u8,
    v1: *const u8,
    v2: *const u8,
) {
    if (__Cr_equal_to_7c429::<u8> { _empty: 0, _of: std::marker::PhantomData }).__Cr_call_T_T_const_d76db(*v1, *v2) {
        AssertionSuccess(ret);
        return;
    }
    {
        rt::temp!(t_1, AssertionResult);
        rt::temp!(t_2, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        AssertionFailure(t_1.p());
        AssertionResult::ctor(
            ret,
            AssertionResult::op_shl_string(
                AssertionResult::op_shl::<15>(
                    AssertionResult::op_shl_const_i8_ptr(
                        AssertionResult::op_shl::<2>(
                            AssertionResult::op_shl_string(
                                AssertionResult::op_shl::<15>(
                                    AssertionResult::op_shl_const_i8_ptr(
                                        AssertionResult::op_shl::<2>(
                                            AssertionResult::op_shl::<28>(
                                                AssertionResult::op_shl_const_i8_ptr(
                                                    AssertionResult::op_shl::<3>(
                                                        AssertionResult::op_shl_const_i8_ptr(
                                                            AssertionResult::op_shl::<2>(
                                                                AssertionResult::op_shl_const_i8_ptr(
                                                                    t_1.live(),
                                                                    &raw const pred_text,
                                                                ),
                                                                c"(".as_ptr() as *const [i8; 2],
                                                            ),
                                                            &raw const e1,
                                                        ),
                                                        c", ".as_ptr() as *const [i8; 3],
                                                    ),
                                                    &raw const e2,
                                                ),
                                                c") evaluates to false, where".as_ptr() as *const [i8; 28],
                                            ),
                                            c"\n".as_ptr() as *const [i8; 2],
                                        ),
                                        &raw const e1,
                                    ),
                                    c" evaluates to ".as_ptr() as *const [i8; 15],
                                ),
                                {
                                    PrintToString_u8(t_2.p(), v1);
                                    t_2.live()
                                },
                            ),
                            c"\n".as_ptr() as *const [i8; 2],
                        ),
                        &raw const e2,
                    ),
                    c" evaluates to ".as_ptr() as *const [i8; 15],
                ),
                {
                    PrintToString_u8(t_3.p(), v2);
                    t_3.live()
                },
            ),
        );
    }
}

pub unsafe fn AssertPred2Helper_bit_equal_to_u32_u32_u32(
    ret: *mut AssertionResult,
    pred_text: *const i8,
    e1: *const i8,
    e2: *const i8,
    pred: bit_equal_to_u32,
    v1: *const u32,
    v2: *const u32,
) {
    if (__Cr_equal_to_7c429::<u32> { _empty: 0, _of: std::marker::PhantomData }).__Cr_call_T_T_const_93df7(*v1, *v2) {
        AssertionSuccess(ret);
        return;
    }
    {
        rt::temp!(t_1, AssertionResult);
        rt::temp!(t_2, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        AssertionFailure(t_1.p());
        AssertionResult::ctor(
            ret,
            AssertionResult::op_shl_string(
                AssertionResult::op_shl::<15>(
                    AssertionResult::op_shl_const_i8_ptr(
                        AssertionResult::op_shl::<2>(
                            AssertionResult::op_shl_string(
                                AssertionResult::op_shl::<15>(
                                    AssertionResult::op_shl_const_i8_ptr(
                                        AssertionResult::op_shl::<2>(
                                            AssertionResult::op_shl::<28>(
                                                AssertionResult::op_shl_const_i8_ptr(
                                                    AssertionResult::op_shl::<3>(
                                                        AssertionResult::op_shl_const_i8_ptr(
                                                            AssertionResult::op_shl::<2>(
                                                                AssertionResult::op_shl_const_i8_ptr(
                                                                    t_1.live(),
                                                                    &raw const pred_text,
                                                                ),
                                                                c"(".as_ptr() as *const [i8; 2],
                                                            ),
                                                            &raw const e1,
                                                        ),
                                                        c", ".as_ptr() as *const [i8; 3],
                                                    ),
                                                    &raw const e2,
                                                ),
                                                c") evaluates to false, where".as_ptr() as *const [i8; 28],
                                            ),
                                            c"\n".as_ptr() as *const [i8; 2],
                                        ),
                                        &raw const e1,
                                    ),
                                    c" evaluates to ".as_ptr() as *const [i8; 15],
                                ),
                                {
                                    PrintToString_u32(t_2.p(), v1);
                                    t_2.live()
                                },
                            ),
                            c"\n".as_ptr() as *const [i8; 2],
                        ),
                        &raw const e2,
                    ),
                    c" evaluates to ".as_ptr() as *const [i8; 15],
                ),
                {
                    PrintToString_u32(t_3.p(), v2);
                    t_3.live()
                },
            ),
        );
    }
}

pub unsafe fn AssertPred2Helper_bit_equal_to_u64_u64_u64(
    ret: *mut AssertionResult,
    pred_text: *const i8,
    e1: *const i8,
    e2: *const i8,
    pred: bit_equal_to_u64,
    v1: *const u64,
    v2: *const u64,
) {
    if (__Cr_equal_to_7c429::<u64> { _empty: 0, _of: std::marker::PhantomData }).call_u64_ref(*v1, *v2) {
        AssertionSuccess(ret);
        return;
    }
    {
        rt::temp!(t_1, AssertionResult);
        rt::temp!(t_2, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        AssertionFailure(t_1.p());
        AssertionResult::ctor(
            ret,
            AssertionResult::op_shl_string(
                AssertionResult::op_shl::<15>(
                    AssertionResult::op_shl_const_i8_ptr(
                        AssertionResult::op_shl::<2>(
                            AssertionResult::op_shl_string(
                                AssertionResult::op_shl::<15>(
                                    AssertionResult::op_shl_const_i8_ptr(
                                        AssertionResult::op_shl::<2>(
                                            AssertionResult::op_shl::<28>(
                                                AssertionResult::op_shl_const_i8_ptr(
                                                    AssertionResult::op_shl::<3>(
                                                        AssertionResult::op_shl_const_i8_ptr(
                                                            AssertionResult::op_shl::<2>(
                                                                AssertionResult::op_shl_const_i8_ptr(
                                                                    t_1.live(),
                                                                    &raw const pred_text,
                                                                ),
                                                                c"(".as_ptr() as *const [i8; 2],
                                                            ),
                                                            &raw const e1,
                                                        ),
                                                        c", ".as_ptr() as *const [i8; 3],
                                                    ),
                                                    &raw const e2,
                                                ),
                                                c") evaluates to false, where".as_ptr() as *const [i8; 28],
                                            ),
                                            c"\n".as_ptr() as *const [i8; 2],
                                        ),
                                        &raw const e1,
                                    ),
                                    c" evaluates to ".as_ptr() as *const [i8; 15],
                                ),
                                {
                                    PrintToString_u64(t_2.p(), v1);
                                    t_2.live()
                                },
                            ),
                            c"\n".as_ptr() as *const [i8; 2],
                        ),
                        &raw const e2,
                    ),
                    c" evaluates to ".as_ptr() as *const [i8; 15],
                ),
                {
                    PrintToString_u64(t_3.p(), v2);
                    t_3.live()
                },
            ),
        );
    }
}

pub unsafe fn AssertPred2Helper_bit_equal_to_usize_usize_usize(
    ret: *mut AssertionResult,
    pred_text: *const i8,
    e1: *const i8,
    e2: *const i8,
    pred: bit_equal_to_usize,
    v1: *const usize,
    v2: *const usize,
) {
    if (__Cr_equal_to_7c429::<usize> { _empty: 0, _of: std::marker::PhantomData }).call_usize_ref(*v1, *v2) {
        AssertionSuccess(ret);
        return;
    }
    {
        rt::temp!(t_1, AssertionResult);
        rt::temp!(t_2, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        AssertionFailure(t_1.p());
        AssertionResult::ctor(
            ret,
            AssertionResult::op_shl_string(
                AssertionResult::op_shl::<15>(
                    AssertionResult::op_shl_const_i8_ptr(
                        AssertionResult::op_shl::<2>(
                            AssertionResult::op_shl_string(
                                AssertionResult::op_shl::<15>(
                                    AssertionResult::op_shl_const_i8_ptr(
                                        AssertionResult::op_shl::<2>(
                                            AssertionResult::op_shl::<28>(
                                                AssertionResult::op_shl_const_i8_ptr(
                                                    AssertionResult::op_shl::<3>(
                                                        AssertionResult::op_shl_const_i8_ptr(
                                                            AssertionResult::op_shl::<2>(
                                                                AssertionResult::op_shl_const_i8_ptr(
                                                                    t_1.live(),
                                                                    &raw const pred_text,
                                                                ),
                                                                c"(".as_ptr() as *const [i8; 2],
                                                            ),
                                                            &raw const e1,
                                                        ),
                                                        c", ".as_ptr() as *const [i8; 3],
                                                    ),
                                                    &raw const e2,
                                                ),
                                                c") evaluates to false, where".as_ptr() as *const [i8; 28],
                                            ),
                                            c"\n".as_ptr() as *const [i8; 2],
                                        ),
                                        &raw const e1,
                                    ),
                                    c" evaluates to ".as_ptr() as *const [i8; 15],
                                ),
                                {
                                    PrintToString_usize(t_2.p(), v1);
                                    t_2.live()
                                },
                            ),
                            c"\n".as_ptr() as *const [i8; 2],
                        ),
                        &raw const e2,
                    ),
                    c" evaluates to ".as_ptr() as *const [i8; 15],
                ),
                {
                    PrintToString_usize(t_3.p(), v2);
                    t_3.live()
                },
            ),
        );
    }
}

pub unsafe fn AssertPred2Helper_bit_equal_to_u16_u16_u16(
    ret: *mut AssertionResult,
    pred_text: *const i8,
    e1: *const i8,
    e2: *const i8,
    pred: bit_equal_to_u16,
    v1: *const u16,
    v2: *const u16,
) {
    if (__Cr_equal_to_7c429::<u16> { _empty: 0, _of: std::marker::PhantomData }).__Cr_call_T_T_const_638f9(*v1, *v2) {
        AssertionSuccess(ret);
        return;
    }
    {
        rt::temp!(t_1, AssertionResult);
        rt::temp!(t_2, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        AssertionFailure(t_1.p());
        AssertionResult::ctor(
            ret,
            AssertionResult::op_shl_string(
                AssertionResult::op_shl::<15>(
                    AssertionResult::op_shl_const_i8_ptr(
                        AssertionResult::op_shl::<2>(
                            AssertionResult::op_shl_string(
                                AssertionResult::op_shl::<15>(
                                    AssertionResult::op_shl_const_i8_ptr(
                                        AssertionResult::op_shl::<2>(
                                            AssertionResult::op_shl::<28>(
                                                AssertionResult::op_shl_const_i8_ptr(
                                                    AssertionResult::op_shl::<3>(
                                                        AssertionResult::op_shl_const_i8_ptr(
                                                            AssertionResult::op_shl::<2>(
                                                                AssertionResult::op_shl_const_i8_ptr(
                                                                    t_1.live(),
                                                                    &raw const pred_text,
                                                                ),
                                                                c"(".as_ptr() as *const [i8; 2],
                                                            ),
                                                            &raw const e1,
                                                        ),
                                                        c", ".as_ptr() as *const [i8; 3],
                                                    ),
                                                    &raw const e2,
                                                ),
                                                c") evaluates to false, where".as_ptr() as *const [i8; 28],
                                            ),
                                            c"\n".as_ptr() as *const [i8; 2],
                                        ),
                                        &raw const e1,
                                    ),
                                    c" evaluates to ".as_ptr() as *const [i8; 15],
                                ),
                                {
                                    PrintToString_u16(t_2.p(), v1);
                                    t_2.live()
                                },
                            ),
                            c"\n".as_ptr() as *const [i8; 2],
                        ),
                        &raw const e2,
                    ),
                    c" evaluates to ".as_ptr() as *const [i8; 15],
                ),
                {
                    PrintToString_u16(t_3.p(), v2);
                    t_3.live()
                },
            ),
        );
    }
}
