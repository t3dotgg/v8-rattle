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
use crate::src::compiler::operator::Call;
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::gtest_printers::{
    print_to_string_i8, print_to_string_u8,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::AssertionResult;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_printers::{
    UniversalPrinter, UniversalTersePrinter, print_to_string, print_to_string_2,
};
use crate::third_party::googletest::src::googletest::src::gtest_assertion_result::{assertion_failure, assertion_success};
use rt::{Place as _, Ptr, Text as _};

/// Helper function for implementing {EXPECT|ASSERT}_PRED2.  Don't use
/// this in your code.
pub unsafe fn assert_pred2_helper_f64(
    ret: Ptr<AssertionResult>,
    pred_text: Ptr<i8>,
    e1: Ptr<i8>,
    e2: Ptr<i8>,
    pred: BitEqualToF64,
    v1: Ptr<f64>,
    v2: Ptr<f64>,
) {
    if pred.call(*v1, *v2) {
        assertion_success(ret);
        return;
    }
    rt::object!(AssertionResult, t = assertion_failure());
    rt::temp!(t_2, string);
    rt::temp!(t_3, string);
    ret.construct_copy(
        t.shl_2(pred_text.p())
            .shl::<[i8; 2]>(Ptr::new(rt::literal(b"(\0")))
            .shl_2(e1.p())
            .shl::<[i8; 3]>(Ptr::new(rt::literal(b", \0")))
            .shl_2(e2.p())
            .shl::<[i8; 28]>(Ptr::new(rt::literal(b") evaluates to false, where\0")))
            .shl::<[i8; 2]>(Ptr::new(rt::literal(b"\n\0")))
            .shl_2(e1.p())
            .shl::<[i8; 15]>(Ptr::new(rt::literal(b" evaluates to \0")))
            .shl::<string>({
                print_to_string::<_, UniversalTersePrinter, UniversalPrinter>(t_2.p(), v1);
                t_2.live()
            })
            .shl::<[i8; 2]>(Ptr::new(rt::literal(b"\n\0")))
            .shl_2(e2.p())
            .shl::<[i8; 15]>(Ptr::new(rt::literal(b" evaluates to \0")))
            .shl::<string>({
                print_to_string::<_, UniversalTersePrinter, UniversalPrinter>(t_3.p(), v2);
                t_3.live()
            }),
    );
}

pub unsafe fn assert_pred2_helper_f32(
    ret: Ptr<AssertionResult>,
    pred_text: Ptr<i8>,
    e1: Ptr<i8>,
    e2: Ptr<i8>,
    pred: BitEqualToF32,
    v1: Ptr<f32>,
    v2: Ptr<f32>,
) {
    if pred.call(*v1, *v2) {
        assertion_success(ret);
        return;
    }
    rt::object!(AssertionResult, t = assertion_failure());
    rt::temp!(t_2, string);
    rt::temp!(t_3, string);
    ret.construct_copy(
        t.shl_2(pred_text.p())
            .shl::<[i8; 2]>(Ptr::new(rt::literal(b"(\0")))
            .shl_2(e1.p())
            .shl::<[i8; 3]>(Ptr::new(rt::literal(b", \0")))
            .shl_2(e2.p())
            .shl::<[i8; 28]>(Ptr::new(rt::literal(b") evaluates to false, where\0")))
            .shl::<[i8; 2]>(Ptr::new(rt::literal(b"\n\0")))
            .shl_2(e1.p())
            .shl::<[i8; 15]>(Ptr::new(rt::literal(b" evaluates to \0")))
            .shl::<string>({
                print_to_string::<_, UniversalTersePrinter, UniversalPrinter>(t_2.p(), v1);
                t_2.live()
            })
            .shl::<[i8; 2]>(Ptr::new(rt::literal(b"\n\0")))
            .shl_2(e2.p())
            .shl::<[i8; 15]>(Ptr::new(rt::literal(b" evaluates to \0")))
            .shl::<string>({
                print_to_string::<_, UniversalTersePrinter, UniversalPrinter>(t_3.p(), v2);
                t_3.live()
            }),
    );
}

pub unsafe fn assert_pred2_helper<Pred: Copy, T1: Copy>(
    ret: Ptr<AssertionResult>,
    pred_text: Ptr<i8>,
    e1: Ptr<i8>,
    e2: Ptr<i8>,
    pred: Pred,
    v1: Ptr<T1>,
    v2: Ptr<T1>,
) where
    equal_to<T1>: Call<T1>,
    ostream: Shl<T1>,
{
    if <equal_to<T1> as Call<T1>>::call(&(equal_to::<T1> { _empty: 0, _of: PhantomData }), *v1, *v2) {
        assertion_success(ret);
        return;
    }
    rt::object!(AssertionResult, t = assertion_failure());
    rt::temp!(t_2, string);
    rt::temp!(t_3, string);
    ret.construct_copy(
        t.shl_2(pred_text.p())
            .shl::<[i8; 2]>(Ptr::new(rt::literal(b"(\0")))
            .shl_2(e1.p())
            .shl::<[i8; 3]>(Ptr::new(rt::literal(b", \0")))
            .shl_2(e2.p())
            .shl::<[i8; 28]>(Ptr::new(rt::literal(b") evaluates to false, where\0")))
            .shl::<[i8; 2]>(Ptr::new(rt::literal(b"\n\0")))
            .shl_2(e1.p())
            .shl::<[i8; 15]>(Ptr::new(rt::literal(b" evaluates to \0")))
            .shl::<string>({
                print_to_string_2(t_2.p(), v1);
                t_2.live()
            })
            .shl::<[i8; 2]>(Ptr::new(rt::literal(b"\n\0")))
            .shl_2(e2.p())
            .shl::<[i8; 15]>(Ptr::new(rt::literal(b" evaluates to \0")))
            .shl::<string>({
                print_to_string_2(t_3.p(), v2);
                t_3.live()
            }),
    );
}

pub unsafe fn assert_pred2_helper_i8(
    ret: Ptr<AssertionResult>,
    pred_text: Ptr<i8>,
    e1: Ptr<i8>,
    e2: Ptr<i8>,
    pred: BitEqualToI8,
    v1: Ptr<i8>,
    v2: Ptr<i8>,
) {
    if (equal_to::<i8> { _empty: 0, _of: PhantomData }).call_i8(*v1, *v2) {
        assertion_success(ret);
        return;
    }
    rt::object!(AssertionResult, t = assertion_failure());
    rt::temp!(t_2, string);
    rt::temp!(t_3, string);
    ret.construct_copy(
        t.shl_2(pred_text.p())
            .shl::<[i8; 2]>(Ptr::new(rt::literal(b"(\0")))
            .shl_2(e1.p())
            .shl::<[i8; 3]>(Ptr::new(rt::literal(b", \0")))
            .shl_2(e2.p())
            .shl::<[i8; 28]>(Ptr::new(rt::literal(b") evaluates to false, where\0")))
            .shl::<[i8; 2]>(Ptr::new(rt::literal(b"\n\0")))
            .shl_2(e1.p())
            .shl::<[i8; 15]>(Ptr::new(rt::literal(b" evaluates to \0")))
            .shl::<string>({
                print_to_string_i8(t_2.p(), v1);
                t_2.live()
            })
            .shl::<[i8; 2]>(Ptr::new(rt::literal(b"\n\0")))
            .shl_2(e2.p())
            .shl::<[i8; 15]>(Ptr::new(rt::literal(b" evaluates to \0")))
            .shl::<string>({
                print_to_string_i8(t_3.p(), v2);
                t_3.live()
            }),
    );
}

pub unsafe fn assert_pred2_helper_u8(
    ret: Ptr<AssertionResult>,
    pred_text: Ptr<i8>,
    e1: Ptr<i8>,
    e2: Ptr<i8>,
    pred: BitEqualToU8,
    v1: Ptr<u8>,
    v2: Ptr<u8>,
) {
    if (equal_to::<u8> { _empty: 0, _of: PhantomData }).call_2(*v1, *v2) {
        assertion_success(ret);
        return;
    }
    rt::object!(AssertionResult, t = assertion_failure());
    rt::temp!(t_2, string);
    rt::temp!(t_3, string);
    ret.construct_copy(
        t.shl_2(pred_text.p())
            .shl::<[i8; 2]>(Ptr::new(rt::literal(b"(\0")))
            .shl_2(e1.p())
            .shl::<[i8; 3]>(Ptr::new(rt::literal(b", \0")))
            .shl_2(e2.p())
            .shl::<[i8; 28]>(Ptr::new(rt::literal(b") evaluates to false, where\0")))
            .shl::<[i8; 2]>(Ptr::new(rt::literal(b"\n\0")))
            .shl_2(e1.p())
            .shl::<[i8; 15]>(Ptr::new(rt::literal(b" evaluates to \0")))
            .shl::<string>({
                print_to_string_u8(t_2.p(), v1);
                t_2.live()
            })
            .shl::<[i8; 2]>(Ptr::new(rt::literal(b"\n\0")))
            .shl_2(e2.p())
            .shl::<[i8; 15]>(Ptr::new(rt::literal(b" evaluates to \0")))
            .shl::<string>({
                print_to_string_u8(t_3.p(), v2);
                t_3.live()
            }),
    );
}

macro_rules! expect_pred2 {
    ($pred:expr, $v1:expr, $v2:expr, $t:ty, $t_2:ty, $text:literal, $n:literal) => {
        {
            rt::object!(crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::AssertionResult, mut gtest_ar = crate::third_party::googletest::src::googletest::include::gtest::gtest_pred_impl::assert_pred2_helper::<$t, $t_2>(c"pred".p(), $text.p(), $text.p(), $pred, $v1, $v2));
            if !gtest_ar.to_bool() {
                rt::object!(crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message, t = crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message::construct());
                rt::object!(crate::third_party::googletest::src::googletest::include::gtest::gtest::AssertHelper, t_2 = crate::third_party::googletest::src::googletest::include::gtest::gtest::AssertHelper::construct(crate::third_party::googletest::src::googletest::include::gtest::gtest_test_part::TestPartResultType::NonFatalFailure, c"../../test/unittests/base/hashing-unittest.cc".p(), $n, gtest_ar.failure_message()));
                t_2.assign(t);
            }
        }
    };
}
pub(crate) use expect_pred2;

macro_rules! expect_pred2_2 {
    ($pred:expr, $v1:expr, $v2:expr, $text:literal, $text_2:literal, $text_3:literal, $text_4:literal, $n:literal) => {
        {
            rt::object!(crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::AssertionResult, mut gtest_ar = crate::third_party::googletest::src::googletest::include::gtest::gtest_pred_impl::assert_pred2_helper_f64($text.p(), $text_2.p(), $text_3.p(), $pred, $v1, $v2));
            if !gtest_ar.to_bool() {
                rt::object!(crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message, t = crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message::construct());
                rt::object!(crate::third_party::googletest::src::googletest::include::gtest::gtest::AssertHelper, t_2 = crate::third_party::googletest::src::googletest::include::gtest::gtest::AssertHelper::construct(crate::third_party::googletest::src::googletest::include::gtest::gtest_test_part::TestPartResultType::NonFatalFailure, $text_4.p(), $n, gtest_ar.failure_message()));
                t_2.assign(t);
            }
        }
    };
}
pub(crate) use expect_pred2_2;

macro_rules! expect_pred2_3 {
    ($pred:expr, $v1:expr, $v2:expr, $text:literal, $text_2:literal, $text_3:literal, $text_4:literal, $n:literal) => {
        {
            rt::object!(crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::AssertionResult, mut gtest_ar = crate::third_party::googletest::src::googletest::include::gtest::gtest_pred_impl::assert_pred2_helper_f32($text.p(), $text_2.p(), $text_3.p(), $pred, $v1, $v2));
            if !gtest_ar.to_bool() {
                rt::object!(crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message, t = crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message::construct());
                rt::object!(crate::third_party::googletest::src::googletest::include::gtest::gtest::AssertHelper, t_2 = crate::third_party::googletest::src::googletest::include::gtest::gtest::AssertHelper::construct(crate::third_party::googletest::src::googletest::include::gtest::gtest_test_part::TestPartResultType::NonFatalFailure, $text_4.p(), $n, gtest_ar.failure_message()));
                t_2.assign(t);
            }
        }
    };
}
pub(crate) use expect_pred2_3;
