// Copyright 2023 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/compiler/turboshaft/turboshaft-typer-unittest.cc

use std::marker::PhantomData;
use std::ptr;
use crate::lib::initializer_list::initializer_list;
use crate::lib::memory::allocator;
use crate::lib::ostream::{ostream, print_str};
use crate::lib::string::string;
use crate::lib::string_view::string_view;
use crate::lib::vector::vector;
use crate::src::base::macros::Use;
use crate::src::compiler::turboshaft::typer::{FloatOperationTyper, WordOperationTyper};
use crate::src::compiler::turboshaft::types::{
    FLOAT_TYPE_MAX_SET_SIZE, Float32Type, Float64Type, FloatTypeSpecial, NAN_V_32, NAN_V_64, Word32Type, Word64Type,
    print_type,
};
use crate::test_::unittests::compiler::turboshaft::turboshaft_typer_unittest::{
    FloatTyperTest, FloatTyperTestDivideTest, FloatTyperTestDivideTestTestBodyClosure,
    FloatTyperTestDivideTestTestBodyClosure_2, FloatTyperTestDivideTestTestBodyClosure_3,
    FloatTyperTestDivideTestVtable, FloatTyperTestSetWithSpecialsAndOverflowTest,
    FloatTyperTestSetWithSpecialsAndOverflowTestTestBodyClosure,
    FloatTyperTestSetWithSpecialsAndOverflowTestTestBodyClosure_2,
    FloatTyperTestSetWithSpecialsAndOverflowTestTestBodyClosure_3, FloatTyperTestSetWithSpecialsAndOverflowTestVtable,
    FloatTyperTestVtable, Slices, WordTyperTest, WordTyperTestAddTest, WordTyperTestAddTestTestBodyClosure,
    WordTyperTestAddTestTestBodyClosure_2, WordTyperTestAddTestTestBodyClosure_3, WordTyperTestAddTestVtable,
    WordTyperTestVtable, WordTyperTestWidenExponentialTest, WordTyperTestWidenExponentialTestTestBodyClosure,
    WordTyperTestWidenExponentialTestTestBodyClosure_2, WordTyperTestWidenExponentialTestTestBodyClosure_3,
    WordTyperTestWidenExponentialTestVtable, expect_div, expect_div_2, expect_wexp, expect_wexp_2,
};
use crate::test_::unittests::test_utils::TestWithNativeContextAndZone;
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    AssertHelper, Test, cmp_helper_le, cmp_helper_le_float_type, cmp_helper_le_slices, expect_eq, expect_false,
    expect_false_2, expect_true, expect_true_2,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::{
    AssertionResult, AssertionResultExpectation,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_test_part::TestPartResultType;
use crate::third_party::googletest::src::googletest::src::gtest::get_bool_assertion_failure_message;
use rt::{Place as _, Ptr, Text as _};

impl WordTyperTest<Word32Type> {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithNativeContextAndZone::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(WORD_TYPER_TEST_WORD32_TYPE_VTABLE));
    }
}

impl WordTyperTest<Word64Type> {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithNativeContextAndZone::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(WORD_TYPER_TEST_WORD64_TYPE_VTABLE));
    }
}

pub static WORD_TYPER_TEST_WORD32_TYPE_VTABLE: rt::Const<(rt::VTable<WordTyperTestVtable<Word32Type>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: WordTyperTestVtable::<Word32Type> {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
            tear_down: |p0| unsafe { Ptr::new(p0 as *mut Test).tear_down() },
            test_body: |p0| rt::pure_virtual(),
            setup: |p0| unsafe {
                let p_ = Ptr::new(p0 as *mut Test).setup();
                p_.raw()
            },
            _of: PhantomData,
        },
    },));

pub static WORD_TYPER_TEST_WORD64_TYPE_VTABLE: rt::Const<(rt::VTable<WordTyperTestVtable<Word64Type>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: WordTyperTestVtable::<Word64Type> {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
            tear_down: |p0| unsafe { Ptr::new(p0 as *mut Test).tear_down() },
            test_body: |p0| rt::pure_virtual(),
            setup: |p0| unsafe {
                let p_ = Ptr::new(p0 as *mut Test).setup();
                p_.raw()
            },
            _of: PhantomData,
        },
    },));

impl FloatTyperTest<Float32Type> {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithNativeContextAndZone::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(FLOAT_TYPER_TEST_FLOAT32_TYPE_VTABLE));
    }
}

impl FloatTyperTest<Float64Type> {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithNativeContextAndZone::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(FLOAT_TYPER_TEST_FLOAT64_TYPE_VTABLE));
    }
}

pub static FLOAT_TYPER_TEST_FLOAT32_TYPE_VTABLE: rt::Const<(rt::VTable<FloatTyperTestVtable<Float32Type>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: FloatTyperTestVtable::<Float32Type> {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
            tear_down: |p0| unsafe { Ptr::new(p0 as *mut Test).tear_down() },
            test_body: |p0| rt::pure_virtual(),
            setup: |p0| unsafe {
                let p_ = Ptr::new(p0 as *mut Test).setup();
                p_.raw()
            },
            _of: PhantomData,
        },
    },));

pub static FLOAT_TYPER_TEST_FLOAT64_TYPE_VTABLE: rt::Const<(rt::VTable<FloatTyperTestVtable<Float64Type>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: FloatTyperTestVtable::<Float64Type> {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
            tear_down: |p0| unsafe { Ptr::new(p0 as *mut Test).tear_down() },
            test_body: |p0| rt::pure_virtual(),
            setup: |p0| unsafe {
                let p_ = Ptr::new(p0 as *mut Test).setup();
                p_.raw()
            },
            _of: PhantomData,
        },
    },));

#[inline]
pub unsafe fn print_word32_type(os: Ptr<ostream>, slices: Ptr<Slices<Word32Type>>) -> Ptr<ostream> {
    print_str(os, c"Slices{".p());
    for s in rt::each(slices.slices.begin().__i, slices.slices.end().__i) {
        print_str(print_type(os, s.cast()), c", ".p());
    }
    print_str(os, c"}".p())
}

#[inline]
pub unsafe fn print_word64_type(os: Ptr<ostream>, slices: Ptr<Slices<Word64Type>>) -> Ptr<ostream> {
    print_str(os, c"Slices{".p());
    for s in rt::each(slices.slices.begin().__i, slices.slices.end().__i) {
        print_str(print_type(os, s.cast()), c", ".p());
    }
    print_str(os, c"}".p())
}

impl WordTyperTestAddTest<Word32Type> {
    pub unsafe fn test_body(&self) {
        let max: u32 = u32::MAX;
        let mut constant = WordTyperTestAddTestTestBodyClosure::<Word32Type> { _empty: 0, _of: PhantomData };
        let mut set = WordTyperTestAddTestTestBodyClosure_2::<Word32Type> { this_: self.p(), _of: PhantomData };
        let mut range = WordTyperTestAddTestTestBodyClosure_3::<Word32Type> { this_: self.p(), _of: PhantomData };
        {
            let unused_tmp_array_for_use_macro: [Use; 4] = [
                Use::new(Ptr::to(&mut rt::scoped(Slices::new(initializer_list::<Word32Type>::new())).0)),
                Use::new(constant.p()),
                Use::new(set.p()),
                Use::new(range.p()),
            ];
        }
        // Adding any.
        {
            // Any + Any
            {
                rt::object!(AssertionResult, mut gtest_ar = cmp_helper_le::<32>(c"T::Any()".p(), c"WordOperationTyper<TestFixture::Bits>::Add(T::Any(), T::Any(), this->zone())".p(), Ptr::to(&mut Word32Type::any()), Ptr::to(&mut WordOperationTyper::<32>::add(Ptr::to(&mut Word32Type::any()), Ptr::to(&mut Word32Type::any()), self.zone()))));
                if !gtest_ar.to_bool() {
                    rt::object!(t = Message::construct());
                    rt::object!(
                        t_2 = AssertHelper::construct(
                            TestPartResultType::NonFatalFailure,
                            c"../../test/unittests/compiler/turboshaft/turboshaft-typer-unittest.cc".p(),
                            87,
                            gtest_ar.failure_message()
                        )
                    );
                    t_2.assign(t);
                }
            }
            {
                rt::object!(AssertionResult, mut gtest_ar = cmp_helper_le::<32>(c"T::Any()".p(), c"WordOperationTyper<TestFixture::Bits>::Add(T::Any(), T::Any(), this->zone())".p(), Ptr::to(&mut Word32Type::any()), Ptr::to(&mut WordOperationTyper::<32>::add(Ptr::to(&mut Word32Type::any()), Ptr::to(&mut Word32Type::any()), self.zone()))));
                if !gtest_ar.to_bool() {
                    rt::object!(t = Message::construct());
                    rt::object!(
                        t_2 = AssertHelper::construct(
                            TestPartResultType::NonFatalFailure,
                            c"../../test/unittests/compiler/turboshaft/turboshaft-typer-unittest.cc".p(),
                            87,
                            gtest_ar.failure_message()
                        )
                    );
                    t_2.assign(t);
                }
            }
            // c + Any
            {
                rt::object!(AssertionResult, mut gtest_ar = cmp_helper_le::<32>(c"T::Any()".p(), c"WordOperationTyper<TestFixture::Bits>::Add(Constant(42), T::Any(), this->zone())".p(), Ptr::to(&mut Word32Type::any()), Ptr::to(&mut WordOperationTyper::<32>::add(Ptr::to(&mut constant.call::<u32>(42)), Ptr::to(&mut Word32Type::any()), self.zone()))));
                if !gtest_ar.to_bool() {
                    rt::object!(t = Message::construct());
                    rt::object!(
                        t_2 = AssertHelper::construct(
                            TestPartResultType::NonFatalFailure,
                            c"../../test/unittests/compiler/turboshaft/turboshaft-typer-unittest.cc".p(),
                            89,
                            gtest_ar.failure_message()
                        )
                    );
                    t_2.assign(t);
                }
            }
            {
                rt::object!(AssertionResult, mut gtest_ar = cmp_helper_le::<32>(c"T::Any()".p(), c"WordOperationTyper<TestFixture::Bits>::Add(T::Any(), Constant(42), this->zone())".p(), Ptr::to(&mut Word32Type::any()), Ptr::to(&mut WordOperationTyper::<32>::add(Ptr::to(&mut Word32Type::any()), Ptr::to(&mut constant.call::<u32>(42)), self.zone()))));
                if !gtest_ar.to_bool() {
                    rt::object!(t = Message::construct());
                    rt::object!(
                        t_2 = AssertHelper::construct(
                            TestPartResultType::NonFatalFailure,
                            c"../../test/unittests/compiler/turboshaft/turboshaft-typer-unittest.cc".p(),
                            89,
                            gtest_ar.failure_message()
                        )
                    );
                    t_2.assign(t);
                }
            }
            // {x1, ..., xn} + Any
            {
                rt::object!(AssertionResult, mut gtest_ar = cmp_helper_le::<32>(c"T::Any()".p(), c"WordOperationTyper<TestFixture::Bits>::Add(Set({8, 11, 922}), T::Any(), this->zone())".p(), Ptr::to(&mut Word32Type::any()), Ptr::to(&mut WordOperationTyper::<32>::add(Ptr::to(&mut set.call(initializer_list::<u32>::of(&[8, 11, 922]))), Ptr::to(&mut Word32Type::any()), self.zone()))));
                if !gtest_ar.to_bool() {
                    rt::object!(t = Message::construct());
                    rt::object!(
                        t_2 = AssertHelper::construct(
                            TestPartResultType::NonFatalFailure,
                            c"../../test/unittests/compiler/turboshaft/turboshaft-typer-unittest.cc".p(),
                            91,
                            gtest_ar.failure_message()
                        )
                    );
                    t_2.assign(t);
                }
            }
            {
                rt::object!(AssertionResult, mut gtest_ar = cmp_helper_le::<32>(c"T::Any()".p(), c"WordOperationTyper<TestFixture::Bits>::Add(T::Any(), Set({8, 11, 922}), this->zone())".p(), Ptr::to(&mut Word32Type::any()), Ptr::to(&mut WordOperationTyper::<32>::add(Ptr::to(&mut Word32Type::any()), Ptr::to(&mut set.call(initializer_list::<u32>::of(&[8, 11, 922]))), self.zone()))));
                if !gtest_ar.to_bool() {
                    rt::object!(t = Message::construct());
                    rt::object!(
                        t_2 = AssertHelper::construct(
                            TestPartResultType::NonFatalFailure,
                            c"../../test/unittests/compiler/turboshaft/turboshaft-typer-unittest.cc".p(),
                            91,
                            gtest_ar.failure_message()
                        )
                    );
                    t_2.assign(t);
                }
            }
            // [a, b] + Any
            {
                rt::object!(AssertionResult, mut gtest_ar = cmp_helper_le::<32>(c"T::Any()".p(), c"WordOperationTyper<TestFixture::Bits>::Add(Range(800, 1020), T::Any(), this->zone())".p(), Ptr::to(&mut Word32Type::any()), Ptr::to(&mut WordOperationTyper::<32>::add(Ptr::to(&mut range.call::<u32>(800, 1020)), Ptr::to(&mut Word32Type::any()), self.zone()))));
                if !gtest_ar.to_bool() {
                    rt::object!(t = Message::construct());
                    rt::object!(
                        t_2 = AssertHelper::construct(
                            TestPartResultType::NonFatalFailure,
                            c"../../test/unittests/compiler/turboshaft/turboshaft-typer-unittest.cc".p(),
                            93,
                            gtest_ar.failure_message()
                        )
                    );
                    t_2.assign(t);
                }
            }
            rt::object!(AssertionResult, mut gtest_ar = cmp_helper_le::<32>(c"T::Any()".p(), c"WordOperationTyper<TestFixture::Bits>::Add(T::Any(), Range(800, 1020), this->zone())".p(), Ptr::to(&mut Word32Type::any()), Ptr::to(&mut WordOperationTyper::<32>::add(Ptr::to(&mut Word32Type::any()), Ptr::to(&mut range.call::<u32>(800, 1020)), self.zone()))));
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/compiler/turboshaft/turboshaft-typer-unittest.cc".p(),
                        93,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        // Adding constants.
        {
            // c' + c
            {
                rt::object!(AssertionResult, mut gtest_ar = cmp_helper_le::<32>(c"Constant(8 + 10003)".p(), c"WordOperationTyper<TestFixture::Bits>::Add(Constant(8), Constant(10003), this->zone())".p(), Ptr::to(&mut constant.call((8i32 + 10003) as u32)), Ptr::to(&mut WordOperationTyper::<32>::add(Ptr::to(&mut constant.call::<u32>(8)), Ptr::to(&mut constant.call::<u32>(10003)), self.zone()))));
                if !gtest_ar.to_bool() {
                    rt::object!(t = Message::construct());
                    rt::object!(
                        t_2 = AssertHelper::construct(
                            TestPartResultType::NonFatalFailure,
                            c"../../test/unittests/compiler/turboshaft/turboshaft-typer-unittest.cc".p(),
                            99,
                            gtest_ar.failure_message()
                        )
                    );
                    t_2.assign(t);
                }
            }
            {
                rt::object!(AssertionResult, mut gtest_ar = cmp_helper_le::<32>(c"Constant(8 + 10003)".p(), c"WordOperationTyper<TestFixture::Bits>::Add(Constant(10003), Constant(8), this->zone())".p(), Ptr::to(&mut constant.call((8i32 + 10003) as u32)), Ptr::to(&mut WordOperationTyper::<32>::add(Ptr::to(&mut constant.call::<u32>(10003)), Ptr::to(&mut constant.call::<u32>(8)), self.zone()))));
                if !gtest_ar.to_bool() {
                    rt::object!(t = Message::construct());
                    rt::object!(
                        t_2 = AssertHelper::construct(
                            TestPartResultType::NonFatalFailure,
                            c"../../test/unittests/compiler/turboshaft/turboshaft-typer-unittest.cc".p(),
                            99,
                            gtest_ar.failure_message()
                        )
                    );
                    t_2.assign(t);
                }
            }
            {
                rt::object!(AssertionResult, mut gtest_ar = cmp_helper_le::<32>(c"Constant(max)".p(), c"WordOperationTyper<TestFixture::Bits>::Add(Constant(max), Constant(0), this->zone())".p(), Ptr::to(&mut constant.call(max)), Ptr::to(&mut WordOperationTyper::<32>::add(Ptr::to(&mut constant.call(max)), Ptr::to(&mut constant.call::<u32>(0)), self.zone()))));
                if !gtest_ar.to_bool() {
                    rt::object!(t = Message::construct());
                    rt::object!(
                        t_2 = AssertHelper::construct(
                            TestPartResultType::NonFatalFailure,
                            c"../../test/unittests/compiler/turboshaft/turboshaft-typer-unittest.cc".p(),
                            100,
                            gtest_ar.failure_message()
                        )
                    );
                    t_2.assign(t);
                }
            }
            {
                rt::object!(AssertionResult, mut gtest_ar = cmp_helper_le::<32>(c"Constant(max)".p(), c"WordOperationTyper<TestFixture::Bits>::Add(Constant(0), Constant(max), this->zone())".p(), Ptr::to(&mut constant.call(max)), Ptr::to(&mut WordOperationTyper::<32>::add(Ptr::to(&mut constant.call::<u32>(0)), Ptr::to(&mut constant.call(max)), self.zone()))));
                if !gtest_ar.to_bool() {
                    rt::object!(t = Message::construct());
                    rt::object!(
                        t_2 = AssertHelper::construct(
                            TestPartResultType::NonFatalFailure,
                            c"../../test/unittests/compiler/turboshaft/turboshaft-typer-unittest.cc".p(),
                            100,
                            gtest_ar.failure_message()
                        )
                    );
                    t_2.assign(t);
                }
            }
            {
                rt::object!(AssertionResult, mut gtest_ar = cmp_helper_le::<32>(c"Constant(3)".p(), c"WordOperationTyper<TestFixture::Bits>::Add(Constant(max - 8), Constant(12), this->zone())".p(), Ptr::to(&mut constant.call::<u32>(3)), Ptr::to(&mut WordOperationTyper::<32>::add(Ptr::to(&mut constant.call::<u32>(u32::MAX - 8)), Ptr::to(&mut constant.call::<u32>(12)), self.zone()))));
                if !gtest_ar.to_bool() {
                    rt::object!(t = Message::construct());
                    rt::object!(
                        t_2 = AssertHelper::construct(
                            TestPartResultType::NonFatalFailure,
                            c"../../test/unittests/compiler/turboshaft/turboshaft-typer-unittest.cc".p(),
                            101,
                            gtest_ar.failure_message()
                        )
                    );
                    t_2.assign(t);
                }
            }
            {
                rt::object!(AssertionResult, mut gtest_ar = cmp_helper_le::<32>(c"Constant(3)".p(), c"WordOperationTyper<TestFixture::Bits>::Add(Constant(12), Constant(max - 8), this->zone())".p(), Ptr::to(&mut constant.call::<u32>(3)), Ptr::to(&mut WordOperationTyper::<32>::add(Ptr::to(&mut constant.call::<u32>(12)), Ptr::to(&mut constant.call::<u32>(u32::MAX - 8)), self.zone()))));
                if !gtest_ar.to_bool() {
                    rt::object!(t = Message::construct());
                    rt::object!(
                        t_2 = AssertHelper::construct(
                            TestPartResultType::NonFatalFailure,
                            c"../../test/unittests/compiler/turboshaft/turboshaft-typer-unittest.cc".p(),
                            101,
                            gtest_ar.failure_message()
                        )
                    );
                    t_2.assign(t);
                }
            }
            {
                rt::object!(AssertionResult, mut gtest_ar = cmp_helper_le::<32>(c"Constant(max - 1)".p(), c"WordOperationTyper<TestFixture::Bits>::Add(Constant(max), Constant(max), this->zone())".p(), Ptr::to(&mut constant.call::<u32>(u32::MAX - 1)), Ptr::to(&mut WordOperationTyper::<32>::add(Ptr::to(&mut constant.call(max)), Ptr::to(&mut constant.call(max)), self.zone()))));
                if !gtest_ar.to_bool() {
                    rt::object!(t = Message::construct());
                    rt::object!(
                        t_2 = AssertHelper::construct(
                            TestPartResultType::NonFatalFailure,
                            c"../../test/unittests/compiler/turboshaft/turboshaft-typer-unittest.cc".p(),
                            102,
                            gtest_ar.failure_message()
                        )
                    );
                    t_2.assign(t);
                }
            }
            {
                rt::object!(AssertionResult, mut gtest_ar = cmp_helper_le::<32>(c"Constant(max - 1)".p(), c"WordOperationTyper<TestFixture::Bits>::Add(Constant(max), Constant(max), this->zone())".p(), Ptr::to(&mut constant.call::<u32>(u32::MAX - 1)), Ptr::to(&mut WordOperationTyper::<32>::add(Ptr::to(&mut constant.call(max)), Ptr::to(&mut constant.call(max)), self.zone()))));
                if !gtest_ar.to_bool() {
                    rt::object!(t = Message::construct());
                    rt::object!(
                        t_2 = AssertHelper::construct(
                            TestPartResultType::NonFatalFailure,
                            c"../../test/unittests/compiler/turboshaft/turboshaft-typer-unittest.cc".p(),
                            102,
                            gtest_ar.failure_message()
                        )
                    );
                    t_2.assign(t);
                }
            }
            // {x1, ..., xn} + c
            let set1 = set.call(initializer_list::<u32>::of(&[0, 87]));
            {
                rt::object!(AssertionResult, mut gtest_ar = cmp_helper_le::<32>(c"set1".p(), c"WordOperationTyper<TestFixture::Bits>::Add(set1, Constant(0), this->zone())".p(), set1.p(), Ptr::to(&mut WordOperationTyper::<32>::add(set1.p(), Ptr::to(&mut constant.call::<u32>(0)), self.zone()))));
                if !gtest_ar.to_bool() {
                    rt::object!(t = Message::construct());
                    rt::object!(
                        t_2 = AssertHelper::construct(
                            TestPartResultType::NonFatalFailure,
                            c"../../test/unittests/compiler/turboshaft/turboshaft-typer-unittest.cc".p(),
                            105,
                            gtest_ar.failure_message()
                        )
                    );
                    t_2.assign(t);
                }
            }
            {
                rt::object!(AssertionResult, mut gtest_ar = cmp_helper_le::<32>(c"set1".p(), c"WordOperationTyper<TestFixture::Bits>::Add(Constant(0), set1, this->zone())".p(), set1.p(), Ptr::to(&mut WordOperationTyper::<32>::add(Ptr::to(&mut constant.call::<u32>(0)), set1.p(), self.zone()))));
                if !gtest_ar.to_bool() {
                    rt::object!(t = Message::construct());
                    rt::object!(
                        t_2 = AssertHelper::construct(
                            TestPartResultType::NonFatalFailure,
                            c"../../test/unittests/compiler/turboshaft/turboshaft-typer-unittest.cc".p(),
                            105,
                            gtest_ar.failure_message()
                        )
                    );
                    t_2.assign(t);
                }
            }
            {
                rt::object!(AssertionResult, mut gtest_ar = cmp_helper_le::<32>(c"Set({2005, 2092})".p(), c"WordOperationTyper<TestFixture::Bits>::Add(set1, Constant(2005), this->zone())".p(), Ptr::to(&mut set.call(initializer_list::<u32>::of(&[2005, 2092]))), Ptr::to(&mut WordOperationTyper::<32>::add(set1.p(), Ptr::to(&mut constant.call::<u32>(2005)), self.zone()))));
                if !gtest_ar.to_bool() {
                    rt::object!(t = Message::construct());
                    rt::object!(
                        t_2 = AssertHelper::construct(
                            TestPartResultType::NonFatalFailure,
                            c"../../test/unittests/compiler/turboshaft/turboshaft-typer-unittest.cc".p(),
                            106,
                            gtest_ar.failure_message()
                        )
                    );
                    t_2.assign(t);
                }
            }
            {
                rt::object!(AssertionResult, mut gtest_ar = cmp_helper_le::<32>(c"Set({2005, 2092})".p(), c"WordOperationTyper<TestFixture::Bits>::Add(Constant(2005), set1, this->zone())".p(), Ptr::to(&mut set.call(initializer_list::<u32>::of(&[2005, 2092]))), Ptr::to(&mut WordOperationTyper::<32>::add(Ptr::to(&mut constant.call::<u32>(2005)), set1.p(), self.zone()))));
                if !gtest_ar.to_bool() {
                    rt::object!(t = Message::construct());
                    rt::object!(
                        t_2 = AssertHelper::construct(
                            TestPartResultType::NonFatalFailure,
                            c"../../test/unittests/compiler/turboshaft/turboshaft-typer-unittest.cc".p(),
                            106,
                            gtest_ar.failure_message()
                        )
                    );
                    t_2.assign(t);
                }
            }
            {
                rt::object!(AssertionResult, mut gtest_ar = cmp_helper_le::<32>(c"Set({82, max - 4})".p(), c"WordOperationTyper<TestFixture::Bits>::Add(set1, Constant(max - 4), this->zone())".p(), Ptr::to(&mut set.call(initializer_list::<u32>::of(&[82, u32::MAX - 4]))), Ptr::to(&mut WordOperationTyper::<32>::add(set1.p(), Ptr::to(&mut constant.call::<u32>(u32::MAX - 4)), self.zone()))));
                if !gtest_ar.to_bool() {
                    rt::object!(t = Message::construct());
                    rt::object!(
                        t_2 = AssertHelper::construct(
                            TestPartResultType::NonFatalFailure,
                            c"../../test/unittests/compiler/turboshaft/turboshaft-typer-unittest.cc".p(),
                            107,
                            gtest_ar.failure_message()
                        )
                    );
                    t_2.assign(t);
                }
            }
            {
                rt::object!(AssertionResult, mut gtest_ar = cmp_helper_le::<32>(c"Set({82, max - 4})".p(), c"WordOperationTyper<TestFixture::Bits>::Add(Constant(max - 4), set1, this->zone())".p(), Ptr::to(&mut set.call(initializer_list::<u32>::of(&[82, u32::MAX - 4]))), Ptr::to(&mut WordOperationTyper::<32>::add(Ptr::to(&mut constant.call::<u32>(u32::MAX - 4)), set1.p(), self.zone()))));
                if !gtest_ar.to_bool() {
                    rt::object!(t = Message::construct());
                    rt::object!(
                        t_2 = AssertHelper::construct(
                            TestPartResultType::NonFatalFailure,
                            c"../../test/unittests/compiler/turboshaft/turboshaft-typer-unittest.cc".p(),
                            107,
                            gtest_ar.failure_message()
                        )
                    );
                    t_2.assign(t);
                }
            }
            {
                rt::object!(AssertionResult, mut gtest_ar = cmp_helper_le::<32>(c"Set({86, max})".p(), c"WordOperationTyper<TestFixture::Bits>::Add(set1, Constant(max), this->zone())".p(), Ptr::to(&mut set.call(initializer_list::of(&[86, max]))), Ptr::to(&mut WordOperationTyper::<32>::add(set1.p(), Ptr::to(&mut constant.call(max)), self.zone()))));
                if !gtest_ar.to_bool() {
                    rt::object!(t = Message::construct());
                    rt::object!(
                        t_2 = AssertHelper::construct(
                            TestPartResultType::NonFatalFailure,
                            c"../../test/unittests/compiler/turboshaft/turboshaft-typer-unittest.cc".p(),
                            108,
                            gtest_ar.failure_message()
                        )
                    );
                    t_2.assign(t);
                }
            }
            {
                rt::object!(AssertionResult, mut gtest_ar = cmp_helper_le::<32>(c"Set({86, max})".p(), c"WordOperationTyper<TestFixture::Bits>::Add(Constant(max), set1, this->zone())".p(), Ptr::to(&mut set.call(initializer_list::of(&[86, max]))), Ptr::to(&mut WordOperationTyper::<32>::add(Ptr::to(&mut constant.call(max)), set1.p(), self.zone()))));
                if !gtest_ar.to_bool() {
                    rt::object!(t = Message::construct());
                    rt::object!(
                        t_2 = AssertHelper::construct(
                            TestPartResultType::NonFatalFailure,
                            c"../../test/unittests/compiler/turboshaft/turboshaft-typer-unittest.cc".p(),
                            108,
                            gtest_ar.failure_message()
                        )
                    );
                    t_2.assign(t);
                }
            }
            let set2 = set.call(initializer_list::<u32>::of(&[15, 25025, u32::MAX - 99]));
            {
                rt::object!(AssertionResult, mut gtest_ar = cmp_helper_le::<32>(c"set2".p(), c"WordOperationTyper<TestFixture::Bits>::Add(set2, Constant(0), this->zone())".p(), set2.p(), Ptr::to(&mut WordOperationTyper::<32>::add(set2.p(), Ptr::to(&mut constant.call::<u32>(0)), self.zone()))));
                if !gtest_ar.to_bool() {
                    rt::object!(t = Message::construct());
                    rt::object!(
                        t_2 = AssertHelper::construct(
                            TestPartResultType::NonFatalFailure,
                            c"../../test/unittests/compiler/turboshaft/turboshaft-typer-unittest.cc".p(),
                            110,
                            gtest_ar.failure_message()
                        )
                    );
                    t_2.assign(t);
                }
            }
            {
                rt::object!(AssertionResult, mut gtest_ar = cmp_helper_le::<32>(c"set2".p(), c"WordOperationTyper<TestFixture::Bits>::Add(Constant(0), set2, this->zone())".p(), set2.p(), Ptr::to(&mut WordOperationTyper::<32>::add(Ptr::to(&mut constant.call::<u32>(0)), set2.p(), self.zone()))));
                if !gtest_ar.to_bool() {
                    rt::object!(t = Message::construct());
                    rt::object!(
                        t_2 = AssertHelper::construct(
                            TestPartResultType::NonFatalFailure,
                            c"../../test/unittests/compiler/turboshaft/turboshaft-typer-unittest.cc".p(),
                            110,
                            gtest_ar.failure_message()
                        )
                    );
                    t_2.assign(t);
                }
            }
            {
                rt::object!(AssertionResult, mut gtest_ar = cmp_helper_le::<32>(c"Set({19, 25029, max - 95})".p(), c"WordOperationTyper<TestFixture::Bits>::Add(set2, Constant(4), this->zone())".p(), Ptr::to(&mut set.call(initializer_list::<u32>::of(&[19, 25029, u32::MAX - 95]))), Ptr::to(&mut WordOperationTyper::<32>::add(set2.p(), Ptr::to(&mut constant.call::<u32>(4)), self.zone()))));
                if !gtest_ar.to_bool() {
                    rt::object!(t = Message::construct());
                    rt::object!(
                        t_2 = AssertHelper::construct(
                            TestPartResultType::NonFatalFailure,
                            c"../../test/unittests/compiler/turboshaft/turboshaft-typer-unittest.cc".p(),
                            111,
                            gtest_ar.failure_message()
                        )
                    );
                    t_2.assign(t);
                }
            }
            {
                rt::object!(AssertionResult, mut gtest_ar = cmp_helper_le::<32>(c"Set({19, 25029, max - 95})".p(), c"WordOperationTyper<TestFixture::Bits>::Add(Constant(4), set2, this->zone())".p(), Ptr::to(&mut set.call(initializer_list::<u32>::of(&[19, 25029, u32::MAX - 95]))), Ptr::to(&mut WordOperationTyper::<32>::add(Ptr::to(&mut constant.call::<u32>(4)), set2.p(), self.zone()))));
                if !gtest_ar.to_bool() {
                    rt::object!(t = Message::construct());
                    rt::object!(
                        t_2 = AssertHelper::construct(
                            TestPartResultType::NonFatalFailure,
                            c"../../test/unittests/compiler/turboshaft/turboshaft-typer-unittest.cc".p(),
                            111,
                            gtest_ar.failure_message()
                        )
                    );
                    t_2.assign(t);
                }
            }
            {
                rt::object!(AssertionResult, mut gtest_ar = cmp_helper_le::<32>(c"Set({24974, max - 150, max - 35})".p(), c"WordOperationTyper<TestFixture::Bits>::Add(set2, Constant(max - 50), this->zone())".p(), Ptr::to(&mut set.call(initializer_list::<u32>::of(&[24974, u32::MAX - 150, u32::MAX - 35]))), Ptr::to(&mut WordOperationTyper::<32>::add(set2.p(), Ptr::to(&mut constant.call::<u32>(u32::MAX - 50)), self.zone()))));
                if !gtest_ar.to_bool() {
                    rt::object!(t = Message::construct());
                    rt::object!(
                        t_2 = AssertHelper::construct(
                            TestPartResultType::NonFatalFailure,
                            c"../../test/unittests/compiler/turboshaft/turboshaft-typer-unittest.cc".p(),
                            112,
                            gtest_ar.failure_message()
                        )
                    );
                    t_2.assign(t);
                }
            }
            {
                rt::object!(AssertionResult, mut gtest_ar = cmp_helper_le::<32>(c"Set({24974, max - 150, max - 35})".p(), c"WordOperationTyper<TestFixture::Bits>::Add(Constant(max - 50), set2, this->zone())".p(), Ptr::to(&mut set.call(initializer_list::<u32>::of(&[24974, u32::MAX - 150, u32::MAX - 35]))), Ptr::to(&mut WordOperationTyper::<32>::add(Ptr::to(&mut constant.call::<u32>(u32::MAX - 50)), set2.p(), self.zone()))));
                if !gtest_ar.to_bool() {
                    rt::object!(t = Message::construct());
                    rt::object!(
                        t_2 = AssertHelper::construct(
                            TestPartResultType::NonFatalFailure,
                            c"../../test/unittests/compiler/turboshaft/turboshaft-typer-unittest.cc".p(),
                            112,
                            gtest_ar.failure_message()
                        )
                    );
                    t_2.assign(t);
                }
            }
            {
                rt::object!(AssertionResult, mut gtest_ar = cmp_helper_le::<32>(c"Set({14, 25024, max - 100})".p(), c"WordOperationTyper<TestFixture::Bits>::Add(set2, Constant(max), this->zone())".p(), Ptr::to(&mut set.call(initializer_list::<u32>::of(&[14, 25024, u32::MAX - 100]))), Ptr::to(&mut WordOperationTyper::<32>::add(set2.p(), Ptr::to(&mut constant.call(max)), self.zone()))));
                if !gtest_ar.to_bool() {
                    rt::object!(t = Message::construct());
                    rt::object!(
                        t_2 = AssertHelper::construct(
                            TestPartResultType::NonFatalFailure,
                            c"../../test/unittests/compiler/turboshaft/turboshaft-typer-unittest.cc".p(),
                            113,
                            gtest_ar.failure_message()
                        )
                    );
                    t_2.assign(t);
                }
            }
            {
                rt::object!(AssertionResult, mut gtest_ar = cmp_helper_le::<32>(c"Set({14, 25024, max - 100})".p(), c"WordOperationTyper<TestFixture::Bits>::Add(Constant(max), set2, this->zone())".p(), Ptr::to(&mut set.call(initializer_list::<u32>::of(&[14, 25024, u32::MAX - 100]))), Ptr::to(&mut WordOperationTyper::<32>::add(Ptr::to(&mut constant.call(max)), set2.p(), self.zone()))));
                if !gtest_ar.to_bool() {
                    rt::object!(t = Message::construct());
                    rt::object!(
                        t_2 = AssertHelper::construct(
                            TestPartResultType::NonFatalFailure,
                            c"../../test/unittests/compiler/turboshaft/turboshaft-typer-unittest.cc".p(),
                            113,
                            gtest_ar.failure_message()
                        )
                    );
                    t_2.assign(t);
                }
            }
            // [a, b](non-wrapping) + c
            let range1 = range.call::<u32>(13, 288);
            {
                rt::object!(AssertionResult, mut gtest_ar = cmp_helper_le::<32>(c"range1".p(), c"WordOperationTyper<TestFixture::Bits>::Add(range1, Constant(0), this->zone())".p(), range1.p(), Ptr::to(&mut WordOperationTyper::<32>::add(range1.p(), Ptr::to(&mut constant.call::<u32>(0)), self.zone()))));
                if !gtest_ar.to_bool() {
                    rt::object!(t = Message::construct());
                    rt::object!(
                        t_2 = AssertHelper::construct(
                            TestPartResultType::NonFatalFailure,
                            c"../../test/unittests/compiler/turboshaft/turboshaft-typer-unittest.cc".p(),
                            116,
                            gtest_ar.failure_message()
                        )
                    );
                    t_2.assign(t);
                }
            }
            {
                rt::object!(AssertionResult, mut gtest_ar = cmp_helper_le::<32>(c"range1".p(), c"WordOperationTyper<TestFixture::Bits>::Add(Constant(0), range1, this->zone())".p(), range1.p(), Ptr::to(&mut WordOperationTyper::<32>::add(Ptr::to(&mut constant.call::<u32>(0)), range1.p(), self.zone()))));
                if !gtest_ar.to_bool() {
                    rt::object!(t = Message::construct());
                    rt::object!(
                        t_2 = AssertHelper::construct(
                            TestPartResultType::NonFatalFailure,
                            c"../../test/unittests/compiler/turboshaft/turboshaft-typer-unittest.cc".p(),
                            116,
                            gtest_ar.failure_message()
                        )
                    );
                    t_2.assign(t);
                }
            }
            {
                rt::object!(AssertionResult, mut gtest_ar = cmp_helper_le::<32>(c"Range(825, 1100)".p(), c"WordOperationTyper<TestFixture::Bits>::Add(range1, Constant(812), this->zone())".p(), Ptr::to(&mut range.call::<u32>(825, 1100)), Ptr::to(&mut WordOperationTyper::<32>::add(range1.p(), Ptr::to(&mut constant.call::<u32>(812)), self.zone()))));
                if !gtest_ar.to_bool() {
                    rt::object!(t = Message::construct());
                    rt::object!(
                        t_2 = AssertHelper::construct(
                            TestPartResultType::NonFatalFailure,
                            c"../../test/unittests/compiler/turboshaft/turboshaft-typer-unittest.cc".p(),
                            117,
                            gtest_ar.failure_message()
                        )
                    );
                    t_2.assign(t);
                }
            }
            {
                rt::object!(AssertionResult, mut gtest_ar = cmp_helper_le::<32>(c"Range(825, 1100)".p(), c"WordOperationTyper<TestFixture::Bits>::Add(Constant(812), range1, this->zone())".p(), Ptr::to(&mut range.call::<u32>(825, 1100)), Ptr::to(&mut WordOperationTyper::<32>::add(Ptr::to(&mut constant.call::<u32>(812)), range1.p(), self.zone()))));
                if !gtest_ar.to_bool() {
                    rt::object!(t = Message::construct());
                    rt::object!(
                        t_2 = AssertHelper::construct(
                            TestPartResultType::NonFatalFailure,
                            c"../../test/unittests/compiler/turboshaft/turboshaft-typer-unittest.cc".p(),
                            117,
                            gtest_ar.failure_message()
                        )
                    );
                    t_2.assign(t);
                }
            }
            {
                rt::object!(AssertionResult, mut gtest_ar = cmp_helper_le::<32>(c"Range(max - 90, 184)".p(), c"WordOperationTyper<TestFixture::Bits>::Add(range1, Constant(max - 103), this->zone())".p(), Ptr::to(&mut range.call::<u32>(u32::MAX - 90, 184)), Ptr::to(&mut WordOperationTyper::<32>::add(range1.p(), Ptr::to(&mut constant.call::<u32>(u32::MAX - 103)), self.zone()))));
                if !gtest_ar.to_bool() {
                    rt::object!(t = Message::construct());
                    rt::object!(
                        t_2 = AssertHelper::construct(
                            TestPartResultType::NonFatalFailure,
                            c"../../test/unittests/compiler/turboshaft/turboshaft-typer-unittest.cc".p(),
                            118,
                            gtest_ar.failure_message()
                        )
                    );
                    t_2.assign(t);
                }
            }
            {
                rt::object!(AssertionResult, mut gtest_ar = cmp_helper_le::<32>(c"Range(max - 90, 184)".p(), c"WordOperationTyper<TestFixture::Bits>::Add(Constant(max - 103), range1, this->zone())".p(), Ptr::to(&mut range.call::<u32>(u32::MAX - 90, 184)), Ptr::to(&mut WordOperationTyper::<32>::add(Ptr::to(&mut constant.call::<u32>(u32::MAX - 103)), range1.p(), self.zone()))));
                if !gtest_ar.to_bool() {
                    rt::object!(t = Message::construct());
                    rt::object!(
                        t_2 = AssertHelper::construct(
                            TestPartResultType::NonFatalFailure,
                            c"../../test/unittests/compiler/turboshaft/turboshaft-typer-unittest.cc".p(),
                            118,
                            gtest_ar.failure_message()
                        )
                    );
                    t_2.assign(t);
                }
            }
            {
                rt::object!(AssertionResult, mut gtest_ar = cmp_helper_le::<32>(c"Range(7, 282)".p(), c"WordOperationTyper<TestFixture::Bits>::Add(range1, Constant(max - 5), this->zone())".p(), Ptr::to(&mut range.call::<u32>(7, 282)), Ptr::to(&mut WordOperationTyper::<32>::add(range1.p(), Ptr::to(&mut constant.call::<u32>(u32::MAX - 5)), self.zone()))));
                if !gtest_ar.to_bool() {
                    rt::object!(t = Message::construct());
                    rt::object!(
                        t_2 = AssertHelper::construct(
                            TestPartResultType::NonFatalFailure,
                            c"../../test/unittests/compiler/turboshaft/turboshaft-typer-unittest.cc".p(),
                            119,
                            gtest_ar.failure_message()
                        )
                    );
                    t_2.assign(t);
                }
            }
            {
                rt::object!(AssertionResult, mut gtest_ar = cmp_helper_le::<32>(c"Range(7, 282)".p(), c"WordOperationTyper<TestFixture::Bits>::Add(Constant(max - 5), range1, this->zone())".p(), Ptr::to(&mut range.call::<u32>(7, 282)), Ptr::to(&mut WordOperationTyper::<32>::add(Ptr::to(&mut constant.call::<u32>(u32::MAX - 5)), range1.p(), self.zone()))));
                if !gtest_ar.to_bool() {
                    rt::object!(t = Message::construct());
                    rt::object!(
                        t_2 = AssertHelper::construct(
                            TestPartResultType::NonFatalFailure,
                            c"../../test/unittests/compiler/turboshaft/turboshaft-typer-unittest.cc".p(),
                            119,
                            gtest_ar.failure_message()
                        )
                    );
                    t_2.assign(t);
                }
            }
            {
                rt::object!(AssertionResult, mut gtest_ar = cmp_helper_le::<32>(c"Range(12, 287)".p(), c"WordOperationTyper<TestFixture::Bits>::Add(range1, Constant(max), this->zone())".p(), Ptr::to(&mut range.call::<u32>(12, 287)), Ptr::to(&mut WordOperationTyper::<32>::add(range1.p(), Ptr::to(&mut constant.call(max)), self.zone()))));
                if !gtest_ar.to_bool() {
                    rt::object!(t = Message::construct());
                    rt::object!(
                        t_2 = AssertHelper::construct(
                            TestPartResultType::NonFatalFailure,
                            c"../../test/unittests/compiler/turboshaft/turboshaft-typer-unittest.cc".p(),
                            120,
                            gtest_ar.failure_message()
                        )
                    );
                    t_2.assign(t);
                }
            }
            {
                rt::object!(AssertionResult, mut gtest_ar = cmp_helper_le::<32>(c"Range(12, 287)".p(), c"WordOperationTyper<TestFixture::Bits>::Add(Constant(max), range1, this->zone())".p(), Ptr::to(&mut range.call::<u32>(12, 287)), Ptr::to(&mut WordOperationTyper::<32>::add(Ptr::to(&mut constant.call(max)), range1.p(), self.zone()))));
                if !gtest_ar.to_bool() {
                    rt::object!(t = Message::construct());
                    rt::object!(
                        t_2 = AssertHelper::construct(
                            TestPartResultType::NonFatalFailure,
                            c"../../test/unittests/compiler/turboshaft/turboshaft-typer-unittest.cc".p(),
                            120,
                            gtest_ar.failure_message()
                        )
                    );
                    t_2.assign(t);
                }
            }
            // [a, b](wrapping) + c
            let range2 = range.call::<u32>(u32::MAX - 100, 70);
            {
                rt::object!(AssertionResult, mut gtest_ar = cmp_helper_le::<32>(c"range2".p(), c"WordOperationTyper<TestFixture::Bits>::Add(range2, Constant(0), this->zone())".p(), range2.p(), Ptr::to(&mut WordOperationTyper::<32>::add(range2.p(), Ptr::to(&mut constant.call::<u32>(0)), self.zone()))));
                if !gtest_ar.to_bool() {
                    rt::object!(t = Message::construct());
                    rt::object!(
                        t_2 = AssertHelper::construct(
                            TestPartResultType::NonFatalFailure,
                            c"../../test/unittests/compiler/turboshaft/turboshaft-typer-unittest.cc".p(),
                            123,
                            gtest_ar.failure_message()
                        )
                    );
                    t_2.assign(t);
                }
            }
            {
                rt::object!(AssertionResult, mut gtest_ar = cmp_helper_le::<32>(c"range2".p(), c"WordOperationTyper<TestFixture::Bits>::Add(Constant(0), range2, this->zone())".p(), range2.p(), Ptr::to(&mut WordOperationTyper::<32>::add(Ptr::to(&mut constant.call::<u32>(0)), range2.p(), self.zone()))));
                if !gtest_ar.to_bool() {
                    rt::object!(t = Message::construct());
                    rt::object!(
                        t_2 = AssertHelper::construct(
                            TestPartResultType::NonFatalFailure,
                            c"../../test/unittests/compiler/turboshaft/turboshaft-typer-unittest.cc".p(),
                            123,
                            gtest_ar.failure_message()
                        )
                    );
                    t_2.assign(t);
                }
            }
            {
                rt::object!(AssertionResult, mut gtest_ar = cmp_helper_le::<32>(c"Range(max - 86, 84)".p(), c"WordOperationTyper<TestFixture::Bits>::Add(range2, Constant(14), this->zone())".p(), Ptr::to(&mut range.call::<u32>(u32::MAX - 86, 84)), Ptr::to(&mut WordOperationTyper::<32>::add(range2.p(), Ptr::to(&mut constant.call::<u32>(14)), self.zone()))));
                if !gtest_ar.to_bool() {
                    rt::object!(t = Message::construct());
                    rt::object!(
                        t_2 = AssertHelper::construct(
                            TestPartResultType::NonFatalFailure,
                            c"../../test/unittests/compiler/turboshaft/turboshaft-typer-unittest.cc".p(),
                            124,
                            gtest_ar.failure_message()
                        )
                    );
                    t_2.assign(t);
                }
            }
            {
                rt::object!(AssertionResult, mut gtest_ar = cmp_helper_le::<32>(c"Range(max - 86, 84)".p(), c"WordOperationTyper<TestFixture::Bits>::Add(Constant(14), range2, this->zone())".p(), Ptr::to(&mut range.call::<u32>(u32::MAX - 86, 84)), Ptr::to(&mut WordOperationTyper::<32>::add(Ptr::to(&mut constant.call::<u32>(14)), range2.p(), self.zone()))));
                if !gtest_ar.to_bool() {
                    rt::object!(t = Message::construct());
                    rt::object!(
                        t_2 = AssertHelper::construct(
                            TestPartResultType::NonFatalFailure,
                            c"../../test/unittests/compiler/turboshaft/turboshaft-typer-unittest.cc".p(),
                            124,
                            gtest_ar.failure_message()
                        )
                    );
                    t_2.assign(t);
                }
            }
            {
                rt::object!(AssertionResult, mut gtest_ar = cmp_helper_le::<32>(c"Range(0, 171)".p(), c"WordOperationTyper<TestFixture::Bits>::Add(range2, Constant(101), this->zone())".p(), Ptr::to(&mut range.call::<u32>(0, 171)), Ptr::to(&mut WordOperationTyper::<32>::add(range2.p(), Ptr::to(&mut constant.call::<u32>(101)), self.zone()))));
                if !gtest_ar.to_bool() {
                    rt::object!(t = Message::construct());
                    rt::object!(
                        t_2 = AssertHelper::construct(
                            TestPartResultType::NonFatalFailure,
                            c"../../test/unittests/compiler/turboshaft/turboshaft-typer-unittest.cc".p(),
                            125,
                            gtest_ar.failure_message()
                        )
                    );
                    t_2.assign(t);
                }
            }
            {
                rt::object!(AssertionResult, mut gtest_ar = cmp_helper_le::<32>(c"Range(0, 171)".p(), c"WordOperationTyper<TestFixture::Bits>::Add(Constant(101), range2, this->zone())".p(), Ptr::to(&mut range.call::<u32>(0, 171)), Ptr::to(&mut WordOperationTyper::<32>::add(Ptr::to(&mut constant.call::<u32>(101)), range2.p(), self.zone()))));
                if !gtest_ar.to_bool() {
                    rt::object!(t = Message::construct());
                    rt::object!(
                        t_2 = AssertHelper::construct(
                            TestPartResultType::NonFatalFailure,
                            c"../../test/unittests/compiler/turboshaft/turboshaft-typer-unittest.cc".p(),
                            125,
                            gtest_ar.failure_message()
                        )
                    );
                    t_2.assign(t);
                }
            }
            {
                rt::object!(AssertionResult, mut gtest_ar = cmp_helper_le::<32>(c"Range(99, 270)".p(), c"WordOperationTyper<TestFixture::Bits>::Add(range2, Constant(200), this->zone())".p(), Ptr::to(&mut range.call::<u32>(99, 270)), Ptr::to(&mut WordOperationTyper::<32>::add(range2.p(), Ptr::to(&mut constant.call::<u32>(200)), self.zone()))));
                if !gtest_ar.to_bool() {
                    rt::object!(t = Message::construct());
                    rt::object!(
                        t_2 = AssertHelper::construct(
                            TestPartResultType::NonFatalFailure,
                            c"../../test/unittests/compiler/turboshaft/turboshaft-typer-unittest.cc".p(),
                            126,
                            gtest_ar.failure_message()
                        )
                    );
                    t_2.assign(t);
                }
            }
            {
                rt::object!(AssertionResult, mut gtest_ar = cmp_helper_le::<32>(c"Range(99, 270)".p(), c"WordOperationTyper<TestFixture::Bits>::Add(Constant(200), range2, this->zone())".p(), Ptr::to(&mut range.call::<u32>(99, 270)), Ptr::to(&mut WordOperationTyper::<32>::add(Ptr::to(&mut constant.call::<u32>(200)), range2.p(), self.zone()))));
                if !gtest_ar.to_bool() {
                    rt::object!(t = Message::construct());
                    rt::object!(
                        t_2 = AssertHelper::construct(
                            TestPartResultType::NonFatalFailure,
                            c"../../test/unittests/compiler/turboshaft/turboshaft-typer-unittest.cc".p(),
                            126,
                            gtest_ar.failure_message()
                        )
                    );
                    t_2.assign(t);
                }
            }
            {
                rt::object!(AssertionResult, mut gtest_ar = cmp_helper_le::<32>(c"Range(max - 101, 69)".p(), c"WordOperationTyper<TestFixture::Bits>::Add(range2, Constant(max), this->zone())".p(), Ptr::to(&mut range.call::<u32>(u32::MAX - 101, 69)), Ptr::to(&mut WordOperationTyper::<32>::add(range2.p(), Ptr::to(&mut constant.call(max)), self.zone()))));
                if !gtest_ar.to_bool() {
                    rt::object!(t = Message::construct());
                    rt::object!(
                        t_2 = AssertHelper::construct(
                            TestPartResultType::NonFatalFailure,
                            c"../../test/unittests/compiler/turboshaft/turboshaft-typer-unittest.cc".p(),
                            127,
                            gtest_ar.failure_message()
                        )
                    );
                    t_2.assign(t);
                }
            }
            rt::object!(AssertionResult, mut gtest_ar = cmp_helper_le::<32>(c"Range(max - 101, 69)".p(), c"WordOperationTyper<TestFixture::Bits>::Add(Constant(max), range2, this->zone())".p(), Ptr::to(&mut range.call::<u32>(u32::MAX - 101, 69)), Ptr::to(&mut WordOperationTyper::<32>::add(Ptr::to(&mut constant.call(max)), range2.p(), self.zone()))));
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/compiler/turboshaft/turboshaft-typer-unittest.cc".p(),
                        127,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        // Adding sets.
        {
            // {y1, ..., ym} + {x1, ..., xn}
            let set1 = set.call(initializer_list::<u32>::of(&[0, 87]));
            {
                rt::object!(AssertionResult, mut gtest_ar = cmp_helper_le::<32>(c"Set({0, 87, (87 + 87)})".p(), c"WordOperationTyper<TestFixture::Bits>::Add(set1, set1, this->zone())".p(), Ptr::to(&mut set.call(initializer_list::of(&[0, 87, (87i32 + 87) as u32]))), Ptr::to(&mut WordOperationTyper::<32>::add(set1.p(), set1.p(), self.zone()))));
                if !gtest_ar.to_bool() {
                    rt::object!(t = Message::construct());
                    rt::object!(
                        t_2 = AssertHelper::construct(
                            TestPartResultType::NonFatalFailure,
                            c"../../test/unittests/compiler/turboshaft/turboshaft-typer-unittest.cc".p(),
                            134,
                            gtest_ar.failure_message()
                        )
                    );
                    t_2.assign(t);
                }
            }
            {
                rt::object!(AssertionResult, mut gtest_ar = cmp_helper_le::<32>(c"Set({0, 87, (87 + 87)})".p(), c"WordOperationTyper<TestFixture::Bits>::Add(set1, set1, this->zone())".p(), Ptr::to(&mut set.call(initializer_list::of(&[0, 87, (87i32 + 87) as u32]))), Ptr::to(&mut WordOperationTyper::<32>::add(set1.p(), set1.p(), self.zone()))));
                if !gtest_ar.to_bool() {
                    rt::object!(t = Message::construct());
                    rt::object!(
                        t_2 = AssertHelper::construct(
                            TestPartResultType::NonFatalFailure,
                            c"../../test/unittests/compiler/turboshaft/turboshaft-typer-unittest.cc".p(),
                            134,
                            gtest_ar.failure_message()
                        )
                    );
                    t_2.assign(t);
                }
            }
            {
                rt::object!(AssertionResult, mut gtest_ar = cmp_helper_le::<32>(c"Set({3, 4, 5, 90, 91})".p(), c"WordOperationTyper<TestFixture::Bits>::Add(set1, Set({3, 4, 5}), this->zone())".p(), Ptr::to(&mut set.call(initializer_list::<u32>::of(&[3, 4, 5, 90, 91]))), Ptr::to(&mut WordOperationTyper::<32>::add(set1.p(), Ptr::to(&mut set.call(initializer_list::<u32>::of(&[3, 4, 5]))), self.zone()))));
                if !gtest_ar.to_bool() {
                    rt::object!(t = Message::construct());
                    rt::object!(
                        t_2 = AssertHelper::construct(
                            TestPartResultType::NonFatalFailure,
                            c"../../test/unittests/compiler/turboshaft/turboshaft-typer-unittest.cc".p(),
                            135,
                            gtest_ar.failure_message()
                        )
                    );
                    t_2.assign(t);
                }
            }
            {
                rt::object!(AssertionResult, mut gtest_ar = cmp_helper_le::<32>(c"Set({3, 4, 5, 90, 91})".p(), c"WordOperationTyper<TestFixture::Bits>::Add(Set({3, 4, 5}), set1, this->zone())".p(), Ptr::to(&mut set.call(initializer_list::<u32>::of(&[3, 4, 5, 90, 91]))), Ptr::to(&mut WordOperationTyper::<32>::add(Ptr::to(&mut set.call(initializer_list::<u32>::of(&[3, 4, 5]))), set1.p(), self.zone()))));
                if !gtest_ar.to_bool() {
                    rt::object!(t = Message::construct());
                    rt::object!(
                        t_2 = AssertHelper::construct(
                            TestPartResultType::NonFatalFailure,
                            c"../../test/unittests/compiler/turboshaft/turboshaft-typer-unittest.cc".p(),
                            135,
                            gtest_ar.failure_message()
                        )
                    );
                    t_2.assign(t);
                }
            }
            {
                rt::object!(AssertionResult, mut gtest_ar = cmp_helper_le::<32>(c"Set({3, 7, 11, 90, 94, 98, 114, 201})".p(), c"WordOperationTyper<TestFixture::Bits>::Add(set1, Set({3, 7, 11, 114}), this->zone())".p(), Ptr::to(&mut set.call(initializer_list::<u32>::of(&[3, 7, 11, 90, 94, 98, 114, 201]))), Ptr::to(&mut WordOperationTyper::<32>::add(set1.p(), Ptr::to(&mut set.call(initializer_list::<u32>::of(&[3, 7, 11, 114]))), self.zone()))));
                if !gtest_ar.to_bool() {
                    rt::object!(t = Message::construct());
                    rt::object!(
                        t_2 = AssertHelper::construct(
                            TestPartResultType::NonFatalFailure,
                            c"../../test/unittests/compiler/turboshaft/turboshaft-typer-unittest.cc".p(),
                            137,
                            gtest_ar.failure_message()
                        )
                    );
                    t_2.assign(t);
                }
            }
            {
                rt::object!(AssertionResult, mut gtest_ar = cmp_helper_le::<32>(c"Set({3, 7, 11, 90, 94, 98, 114, 201})".p(), c"WordOperationTyper<TestFixture::Bits>::Add(Set({3, 7, 11, 114}), set1, this->zone())".p(), Ptr::to(&mut set.call(initializer_list::<u32>::of(&[3, 7, 11, 90, 94, 98, 114, 201]))), Ptr::to(&mut WordOperationTyper::<32>::add(Ptr::to(&mut set.call(initializer_list::<u32>::of(&[3, 7, 11, 114]))), set1.p(), self.zone()))));
                if !gtest_ar.to_bool() {
                    rt::object!(t = Message::construct());
                    rt::object!(
                        t_2 = AssertHelper::construct(
                            TestPartResultType::NonFatalFailure,
                            c"../../test/unittests/compiler/turboshaft/turboshaft-typer-unittest.cc".p(),
                            137,
                            gtest_ar.failure_message()
                        )
                    );
                    t_2.assign(t);
                }
            }
            {
                rt::object!(AssertionResult, mut gtest_ar = cmp_helper_le::<32>(c"Set({0, 1, 86, 87, 88, 174, 200, 287, max})".p(), c"WordOperationTyper<TestFixture::Bits>::Add(set1, Set({0, 1, 87, 200, max}), this->zone())".p(), Ptr::to(&mut set.call(initializer_list::of(&[0, 1, 86, 87, 88, 174, 200, 287, max]))), Ptr::to(&mut WordOperationTyper::<32>::add(set1.p(), Ptr::to(&mut set.call(initializer_list::of(&[0, 1, 87, 200, max]))), self.zone()))));
                if !gtest_ar.to_bool() {
                    rt::object!(t = Message::construct());
                    rt::object!(
                        t_2 = AssertHelper::construct(
                            TestPartResultType::NonFatalFailure,
                            c"../../test/unittests/compiler/turboshaft/turboshaft-typer-unittest.cc".p(),
                            139,
                            gtest_ar.failure_message()
                        )
                    );
                    t_2.assign(t);
                }
            }
            {
                rt::object!(AssertionResult, mut gtest_ar = cmp_helper_le::<32>(c"Set({0, 1, 86, 87, 88, 174, 200, 287, max})".p(), c"WordOperationTyper<TestFixture::Bits>::Add(Set({0, 1, 87, 200, max}), set1, this->zone())".p(), Ptr::to(&mut set.call(initializer_list::of(&[0, 1, 86, 87, 88, 174, 200, 287, max]))), Ptr::to(&mut WordOperationTyper::<32>::add(Ptr::to(&mut set.call(initializer_list::of(&[0, 1, 87, 200, max]))), set1.p(), self.zone()))));
                if !gtest_ar.to_bool() {
                    rt::object!(t = Message::construct());
                    rt::object!(
                        t_2 = AssertHelper::construct(
                            TestPartResultType::NonFatalFailure,
                            c"../../test/unittests/compiler/turboshaft/turboshaft-typer-unittest.cc".p(),
                            139,
                            gtest_ar.failure_message()
                        )
                    );
                    t_2.assign(t);
                }
            }
            {
                rt::object!(AssertionResult, mut gtest_ar = cmp_helper_le::<32>(c"Set({0, 77, 86, max - 86, max - 9, max})".p(), c"WordOperationTyper<TestFixture::Bits>::Add(set1, Set({max - 86, max - 9, max}), this->zone())".p(), Ptr::to(&mut set.call(initializer_list::of(&[0, 77, 86, u32::MAX - 86, u32::MAX - 9, max]))), Ptr::to(&mut WordOperationTyper::<32>::add(set1.p(), Ptr::to(&mut set.call(initializer_list::of(&[u32::MAX - 86, u32::MAX - 9, max]))), self.zone()))));
                if !gtest_ar.to_bool() {
                    rt::object!(t = Message::construct());
                    rt::object!(
                        t_2 = AssertHelper::construct(
                            TestPartResultType::NonFatalFailure,
                            c"../../test/unittests/compiler/turboshaft/turboshaft-typer-unittest.cc".p(),
                            141,
                            gtest_ar.failure_message()
                        )
                    );
                    t_2.assign(t);
                }
            }
            {
                rt::object!(AssertionResult, mut gtest_ar = cmp_helper_le::<32>(c"Set({0, 77, 86, max - 86, max - 9, max})".p(), c"WordOperationTyper<TestFixture::Bits>::Add(Set({max - 86, max - 9, max}), set1, this->zone())".p(), Ptr::to(&mut set.call(initializer_list::of(&[0, 77, 86, u32::MAX - 86, u32::MAX - 9, max]))), Ptr::to(&mut WordOperationTyper::<32>::add(Ptr::to(&mut set.call(initializer_list::of(&[u32::MAX - 86, u32::MAX - 9, max]))), set1.p(), self.zone()))));
                if !gtest_ar.to_bool() {
                    rt::object!(t = Message::construct());
                    rt::object!(
                        t_2 = AssertHelper::construct(
                            TestPartResultType::NonFatalFailure,
                            c"../../test/unittests/compiler/turboshaft/turboshaft-typer-unittest.cc".p(),
                            141,
                            gtest_ar.failure_message()
                        )
                    );
                    t_2.assign(t);
                }
            }
            // [a, b](non-wrapping) + {x1, ..., xn}
            let range1 = range.call::<u32>(400, 991);
            {
                rt::object!(AssertionResult, mut gtest_ar = cmp_helper_le::<32>(c"Range(400, 1046)".p(), c"WordOperationTyper<TestFixture::Bits>::Add(range1, Set({0, 55}), this->zone())".p(), Ptr::to(&mut range.call::<u32>(400, 1046)), Ptr::to(&mut WordOperationTyper::<32>::add(range1.p(), Ptr::to(&mut set.call(initializer_list::<u32>::of(&[0, 55]))), self.zone()))));
                if !gtest_ar.to_bool() {
                    rt::object!(t = Message::construct());
                    rt::object!(
                        t_2 = AssertHelper::construct(
                            TestPartResultType::NonFatalFailure,
                            c"../../test/unittests/compiler/turboshaft/turboshaft-typer-unittest.cc".p(),
                            144,
                            gtest_ar.failure_message()
                        )
                    );
                    t_2.assign(t);
                }
            }
            {
                rt::object!(AssertionResult, mut gtest_ar = cmp_helper_le::<32>(c"Range(400, 1046)".p(), c"WordOperationTyper<TestFixture::Bits>::Add(Set({0, 55}), range1, this->zone())".p(), Ptr::to(&mut range.call::<u32>(400, 1046)), Ptr::to(&mut WordOperationTyper::<32>::add(Ptr::to(&mut set.call(initializer_list::<u32>::of(&[0, 55]))), range1.p(), self.zone()))));
                if !gtest_ar.to_bool() {
                    rt::object!(t = Message::construct());
                    rt::object!(
                        t_2 = AssertHelper::construct(
                            TestPartResultType::NonFatalFailure,
                            c"../../test/unittests/compiler/turboshaft/turboshaft-typer-unittest.cc".p(),
                            144,
                            gtest_ar.failure_message()
                        )
                    );
                    t_2.assign(t);
                }
            }
            {
                rt::object!(AssertionResult, mut gtest_ar = cmp_helper_le::<32>(c"Range(449, 101000)".p(), c"WordOperationTyper<TestFixture::Bits>::Add(range1, Set({49, 110, 100009}), this->zone())".p(), Ptr::to(&mut range.call::<u32>(449, 101000)), Ptr::to(&mut WordOperationTyper::<32>::add(range1.p(), Ptr::to(&mut set.call(initializer_list::<u32>::of(&[49, 110, 100009]))), self.zone()))));
                if !gtest_ar.to_bool() {
                    rt::object!(t = Message::construct());
                    rt::object!(
                        t_2 = AssertHelper::construct(
                            TestPartResultType::NonFatalFailure,
                            c"../../test/unittests/compiler/turboshaft/turboshaft-typer-unittest.cc".p(),
                            145,
                            gtest_ar.failure_message()
                        )
                    );
                    t_2.assign(t);
                }
            }
            {
                rt::object!(AssertionResult, mut gtest_ar = cmp_helper_le::<32>(c"Range(449, 101000)".p(), c"WordOperationTyper<TestFixture::Bits>::Add(Set({49, 110, 100009}), range1, this->zone())".p(), Ptr::to(&mut range.call::<u32>(449, 101000)), Ptr::to(&mut WordOperationTyper::<32>::add(Ptr::to(&mut set.call(initializer_list::<u32>::of(&[49, 110, 100009]))), range1.p(), self.zone()))));
                if !gtest_ar.to_bool() {
                    rt::object!(t = Message::construct());
                    rt::object!(
                        t_2 = AssertHelper::construct(
                            TestPartResultType::NonFatalFailure,
                            c"../../test/unittests/compiler/turboshaft/turboshaft-typer-unittest.cc".p(),
                            145,
                            gtest_ar.failure_message()
                        )
                    );
                    t_2.assign(t);
                }
            }
            {
                rt::object!(AssertionResult, mut gtest_ar = cmp_helper_le_slices::<32>(c"Slices({Range(0, 40), Range(512, 1103), Range(max - 9694, max)})".p(), c"WordOperationTyper<TestFixture::Bits>::Add(range1, Set({112, max - 10094, max - 950}), this->zone())".p(), Ptr::to(&mut rt::scoped(Slices::new(initializer_list::of(&[range.call::<u32>(0, 40), range.call::<u32>(512, 1103), range.call::<u32>(u32::MAX - 9694, max)]))).0), Ptr::to(&mut WordOperationTyper::<32>::add(range1.p(), Ptr::to(&mut set.call(initializer_list::<u32>::of(&[112, u32::MAX - 10094, u32::MAX - 950]))), self.zone()))));
                if !gtest_ar.to_bool() {
                    rt::object!(t = Message::construct());
                    rt::object!(
                        t_2 = AssertHelper::construct(
                            TestPartResultType::NonFatalFailure,
                            c"../../test/unittests/compiler/turboshaft/turboshaft-typer-unittest.cc".p(),
                            148,
                            gtest_ar.failure_message()
                        )
                    );
                    t_2.assign(t);
                }
            }
            {
                rt::object!(AssertionResult, mut gtest_ar = cmp_helper_le_slices::<32>(c"Slices({Range(0, 40), Range(512, 1103), Range(max - 9694, max)})".p(), c"WordOperationTyper<TestFixture::Bits>::Add(Set({112, max - 10094, max - 950}), range1, this->zone())".p(), Ptr::to(&mut rt::scoped(Slices::new(initializer_list::of(&[range.call::<u32>(0, 40), range.call::<u32>(512, 1103), range.call::<u32>(u32::MAX - 9694, max)]))).0), Ptr::to(&mut WordOperationTyper::<32>::add(Ptr::to(&mut set.call(initializer_list::<u32>::of(&[112, u32::MAX - 10094, u32::MAX - 950]))), range1.p(), self.zone()))));
                if !gtest_ar.to_bool() {
                    rt::object!(t = Message::construct());
                    rt::object!(
                        t_2 = AssertHelper::construct(
                            TestPartResultType::NonFatalFailure,
                            c"../../test/unittests/compiler/turboshaft/turboshaft-typer-unittest.cc".p(),
                            148,
                            gtest_ar.failure_message()
                        )
                    );
                    t_2.assign(t);
                }
            }
            {
                rt::object!(AssertionResult, mut gtest_ar = cmp_helper_le_slices::<32>(c"Slices({Range(512, 1103), Range(max - 450, 140)})".p(), c"WordOperationTyper<TestFixture::Bits>::Add(range1, Set({112, max - 850}), this->zone())".p(), Ptr::to(&mut rt::scoped(Slices::new(initializer_list::of(&[range.call::<u32>(512, 1103), range.call::<u32>(u32::MAX - 450, 140)]))).0), Ptr::to(&mut WordOperationTyper::<32>::add(range1.p(), Ptr::to(&mut set.call(initializer_list::<u32>::of(&[112, u32::MAX - 850]))), self.zone()))));
                if !gtest_ar.to_bool() {
                    rt::object!(t = Message::construct());
                    rt::object!(
                        t_2 = AssertHelper::construct(
                            TestPartResultType::NonFatalFailure,
                            c"../../test/unittests/compiler/turboshaft/turboshaft-typer-unittest.cc".p(),
                            150,
                            gtest_ar.failure_message()
                        )
                    );
                    t_2.assign(t);
                }
            }
            {
                rt::object!(AssertionResult, mut gtest_ar = cmp_helper_le_slices::<32>(c"Slices({Range(512, 1103), Range(max - 450, 140)})".p(), c"WordOperationTyper<TestFixture::Bits>::Add(Set({112, max - 850}), range1, this->zone())".p(), Ptr::to(&mut rt::scoped(Slices::new(initializer_list::of(&[range.call::<u32>(512, 1103), range.call::<u32>(u32::MAX - 450, 140)]))).0), Ptr::to(&mut WordOperationTyper::<32>::add(Ptr::to(&mut set.call(initializer_list::<u32>::of(&[112, u32::MAX - 850]))), range1.p(), self.zone()))));
                if !gtest_ar.to_bool() {
                    rt::object!(t = Message::construct());
                    rt::object!(
                        t_2 = AssertHelper::construct(
                            TestPartResultType::NonFatalFailure,
                            c"../../test/unittests/compiler/turboshaft/turboshaft-typer-unittest.cc".p(),
                            150,
                            gtest_ar.failure_message()
                        )
                    );
                    t_2.assign(t);
                }
            }
            {
                rt::object!(AssertionResult, mut gtest_ar = cmp_helper_le::<32>(c"Range(396, 990)".p(), c"WordOperationTyper<TestFixture::Bits>::Add(range1, Set({max - 3, max - 1, max}), this->zone())".p(), Ptr::to(&mut range.call::<u32>(396, 990)), Ptr::to(&mut WordOperationTyper::<32>::add(range1.p(), Ptr::to(&mut set.call(initializer_list::of(&[u32::MAX - 3, u32::MAX - 1, max]))), self.zone()))));
                if !gtest_ar.to_bool() {
                    rt::object!(t = Message::construct());
                    rt::object!(
                        t_2 = AssertHelper::construct(
                            TestPartResultType::NonFatalFailure,
                            c"../../test/unittests/compiler/turboshaft/turboshaft-typer-unittest.cc".p(),
                            151,
                            gtest_ar.failure_message()
                        )
                    );
                    t_2.assign(t);
                }
            }
            {
                rt::object!(AssertionResult, mut gtest_ar = cmp_helper_le::<32>(c"Range(396, 990)".p(), c"WordOperationTyper<TestFixture::Bits>::Add(Set({max - 3, max - 1, max}), range1, this->zone())".p(), Ptr::to(&mut range.call::<u32>(396, 990)), Ptr::to(&mut WordOperationTyper::<32>::add(Ptr::to(&mut set.call(initializer_list::of(&[u32::MAX - 3, u32::MAX - 1, max]))), range1.p(), self.zone()))));
                if !gtest_ar.to_bool() {
                    rt::object!(t = Message::construct());
                    rt::object!(
                        t_2 = AssertHelper::construct(
                            TestPartResultType::NonFatalFailure,
                            c"../../test/unittests/compiler/turboshaft/turboshaft-typer-unittest.cc".p(),
                            151,
                            gtest_ar.failure_message()
                        )
                    );
                    t_2.assign(t);
                }
            }
            // [a,b](wrapping) + {x1, ..., xn}
            let range2 = range.call::<u32>(u32::MAX - 30, 82);
            {
                rt::object!(AssertionResult, mut gtest_ar = cmp_helper_le_slices::<32>(c"Slices({Range(max - 30, 82), Range(max - 10, 102)})".p(), c"WordOperationTyper<TestFixture::Bits>::Add(range2, Set({0, 20}), this->zone())".p(), Ptr::to(&mut rt::scoped(Slices::new(initializer_list::of(&[range.call::<u32>(u32::MAX - 30, 82), range.call::<u32>(u32::MAX - 10, 102)]))).0), Ptr::to(&mut WordOperationTyper::<32>::add(range2.p(), Ptr::to(&mut set.call(initializer_list::<u32>::of(&[0, 20]))), self.zone()))));
                if !gtest_ar.to_bool() {
                    rt::object!(t = Message::construct());
                    rt::object!(
                        t_2 = AssertHelper::construct(
                            TestPartResultType::NonFatalFailure,
                            c"../../test/unittests/compiler/turboshaft/turboshaft-typer-unittest.cc".p(),
                            155,
                            gtest_ar.failure_message()
                        )
                    );
                    t_2.assign(t);
                }
            }
            {
                rt::object!(AssertionResult, mut gtest_ar = cmp_helper_le_slices::<32>(c"Slices({Range(max - 30, 82), Range(max - 10, 102)})".p(), c"WordOperationTyper<TestFixture::Bits>::Add(Set({0, 20}), range2, this->zone())".p(), Ptr::to(&mut rt::scoped(Slices::new(initializer_list::of(&[range.call::<u32>(u32::MAX - 30, 82), range.call::<u32>(u32::MAX - 10, 102)]))).0), Ptr::to(&mut WordOperationTyper::<32>::add(Ptr::to(&mut set.call(initializer_list::<u32>::of(&[0, 20]))), range2.p(), self.zone()))));
                if !gtest_ar.to_bool() {
                    rt::object!(t = Message::construct());
                    rt::object!(
                        t_2 = AssertHelper::construct(
                            TestPartResultType::NonFatalFailure,
                            c"../../test/unittests/compiler/turboshaft/turboshaft-typer-unittest.cc".p(),
                            155,
                            gtest_ar.failure_message()
                        )
                    );
                    t_2.assign(t);
                }
            }
            {
                rt::object!(AssertionResult, mut gtest_ar = cmp_helper_le_slices::<32>(c"Slices({Range(max - 10, 101), Range(0, 112), Range(1, 114), Range(max - 31, 81)})".p(), c"WordOperationTyper<TestFixture::Bits>::Add(range2, Set({20, 30, 32, max}), this->zone())".p(), Ptr::to(&mut rt::scoped(Slices::new(initializer_list::of(&[range.call::<u32>(u32::MAX - 10, 101), range.call::<u32>(0, 112), range.call::<u32>(1, 114), range.call::<u32>(u32::MAX - 31, 81)]))).0), Ptr::to(&mut WordOperationTyper::<32>::add(range2.p(), Ptr::to(&mut set.call(initializer_list::of(&[20, 30, 32, max]))), self.zone()))));
                if !gtest_ar.to_bool() {
                    rt::object!(t = Message::construct());
                    rt::object!(
                        t_2 = AssertHelper::construct(
                            TestPartResultType::NonFatalFailure,
                            c"../../test/unittests/compiler/turboshaft/turboshaft-typer-unittest.cc".p(),
                            158,
                            gtest_ar.failure_message()
                        )
                    );
                    t_2.assign(t);
                }
            }
            {
                rt::object!(AssertionResult, mut gtest_ar = cmp_helper_le_slices::<32>(c"Slices({Range(max - 10, 101), Range(0, 112), Range(1, 114), Range(max - 31, 81)})".p(), c"WordOperationTyper<TestFixture::Bits>::Add(Set({20, 30, 32, max}), range2, this->zone())".p(), Ptr::to(&mut rt::scoped(Slices::new(initializer_list::of(&[range.call::<u32>(u32::MAX - 10, 101), range.call::<u32>(0, 112), range.call::<u32>(1, 114), range.call::<u32>(u32::MAX - 31, 81)]))).0), Ptr::to(&mut WordOperationTyper::<32>::add(Ptr::to(&mut set.call(initializer_list::of(&[20, 30, 32, max]))), range2.p(), self.zone()))));
                if !gtest_ar.to_bool() {
                    rt::object!(t = Message::construct());
                    rt::object!(
                        t_2 = AssertHelper::construct(
                            TestPartResultType::NonFatalFailure,
                            c"../../test/unittests/compiler/turboshaft/turboshaft-typer-unittest.cc".p(),
                            158,
                            gtest_ar.failure_message()
                        )
                    );
                    t_2.assign(t);
                }
            }
            {
                rt::object!(AssertionResult, mut gtest_ar = cmp_helper_le_slices::<32>(c"Slices({Range(969, 1082), Range(1969, 2082)})".p(), c"WordOperationTyper<TestFixture::Bits>::Add(range2, Set({1000, 2000}), this->zone())".p(), Ptr::to(&mut rt::scoped(Slices::new(initializer_list::of(&[range.call::<u32>(969, 1082), range.call::<u32>(1969, 2082)]))).0), Ptr::to(&mut WordOperationTyper::<32>::add(range2.p(), Ptr::to(&mut set.call(initializer_list::<u32>::of(&[1000, 2000]))), self.zone()))));
                if !gtest_ar.to_bool() {
                    rt::object!(t = Message::construct());
                    rt::object!(
                        t_2 = AssertHelper::construct(
                            TestPartResultType::NonFatalFailure,
                            c"../../test/unittests/compiler/turboshaft/turboshaft-typer-unittest.cc".p(),
                            160,
                            gtest_ar.failure_message()
                        )
                    );
                    t_2.assign(t);
                }
            }
            {
                rt::object!(AssertionResult, mut gtest_ar = cmp_helper_le_slices::<32>(c"Slices({Range(969, 1082), Range(1969, 2082)})".p(), c"WordOperationTyper<TestFixture::Bits>::Add(Set({1000, 2000}), range2, this->zone())".p(), Ptr::to(&mut rt::scoped(Slices::new(initializer_list::of(&[range.call::<u32>(969, 1082), range.call::<u32>(1969, 2082)]))).0), Ptr::to(&mut WordOperationTyper::<32>::add(Ptr::to(&mut set.call(initializer_list::<u32>::of(&[1000, 2000]))), range2.p(), self.zone()))));
                if !gtest_ar.to_bool() {
                    rt::object!(t = Message::construct());
                    rt::object!(
                        t_2 = AssertHelper::construct(
                            TestPartResultType::NonFatalFailure,
                            c"../../test/unittests/compiler/turboshaft/turboshaft-typer-unittest.cc".p(),
                            160,
                            gtest_ar.failure_message()
                        )
                    );
                    t_2.assign(t);
                }
            }
            {
                rt::object!(AssertionResult, mut gtest_ar = cmp_helper_le_slices::<32>(c"Slices({Range(max - 39, 73), Range(max - 33, 79)})".p(), c"WordOperationTyper<TestFixture::Bits>::Add(range2, Set({max - 8, max - 2}), this->zone())".p(), Ptr::to(&mut rt::scoped(Slices::new(initializer_list::of(&[range.call::<u32>(u32::MAX - 39, 73), range.call::<u32>(u32::MAX - 33, 79)]))).0), Ptr::to(&mut WordOperationTyper::<32>::add(range2.p(), Ptr::to(&mut set.call(initializer_list::<u32>::of(&[u32::MAX - 8, u32::MAX - 2]))), self.zone()))));
                if !gtest_ar.to_bool() {
                    rt::object!(t = Message::construct());
                    rt::object!(
                        t_2 = AssertHelper::construct(
                            TestPartResultType::NonFatalFailure,
                            c"../../test/unittests/compiler/turboshaft/turboshaft-typer-unittest.cc".p(),
                            162,
                            gtest_ar.failure_message()
                        )
                    );
                    t_2.assign(t);
                }
            }
            rt::object!(AssertionResult, mut gtest_ar = cmp_helper_le_slices::<32>(c"Slices({Range(max - 39, 73), Range(max - 33, 79)})".p(), c"WordOperationTyper<TestFixture::Bits>::Add(Set({max - 8, max - 2}), range2, this->zone())".p(), Ptr::to(&mut rt::scoped(Slices::new(initializer_list::of(&[range.call::<u32>(u32::MAX - 39, 73), range.call::<u32>(u32::MAX - 33, 79)]))).0), Ptr::to(&mut WordOperationTyper::<32>::add(Ptr::to(&mut set.call(initializer_list::<u32>::of(&[u32::MAX - 8, u32::MAX - 2]))), range2.p(), self.zone()))));
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/compiler/turboshaft/turboshaft-typer-unittest.cc".p(),
                        162,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        // Adding ranges.
        // [a, b](non-wrapping) + [c, d](non-wrapping)
        let range1 = range.call::<u32>(30, 990);
        {
            rt::object!(AssertionResult, mut gtest_ar = cmp_helper_le::<32>(c"Range(30, 992)".p(), c"WordOperationTyper<TestFixture::Bits>::Add(range1, Range(0, 2), this->zone())".p(), Ptr::to(&mut range.call::<u32>(30, 992)), Ptr::to(&mut WordOperationTyper::<32>::add(range1.p(), Ptr::to(&mut range.call::<u32>(0, 2)), self.zone()))));
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/compiler/turboshaft/turboshaft-typer-unittest.cc".p(),
                        169,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        {
            rt::object!(AssertionResult, mut gtest_ar = cmp_helper_le::<32>(c"Range(30, 992)".p(), c"WordOperationTyper<TestFixture::Bits>::Add(Range(0, 2), range1, this->zone())".p(), Ptr::to(&mut range.call::<u32>(30, 992)), Ptr::to(&mut WordOperationTyper::<32>::add(Ptr::to(&mut range.call::<u32>(0, 2)), range1.p(), self.zone()))));
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/compiler/turboshaft/turboshaft-typer-unittest.cc".p(),
                        169,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        {
            rt::object!(AssertionResult, mut gtest_ar = cmp_helper_le::<32>(c"Range(1030, 22990)".p(), c"WordOperationTyper<TestFixture::Bits>::Add(range1, Range(1000, 22000), this->zone())".p(), Ptr::to(&mut range.call::<u32>(1030, 22990)), Ptr::to(&mut WordOperationTyper::<32>::add(range1.p(), Ptr::to(&mut range.call::<u32>(1000, 22000)), self.zone()))));
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/compiler/turboshaft/turboshaft-typer-unittest.cc".p(),
                        170,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        {
            rt::object!(AssertionResult, mut gtest_ar = cmp_helper_le::<32>(c"Range(1030, 22990)".p(), c"WordOperationTyper<TestFixture::Bits>::Add(Range(1000, 22000), range1, this->zone())".p(), Ptr::to(&mut range.call::<u32>(1030, 22990)), Ptr::to(&mut WordOperationTyper::<32>::add(Ptr::to(&mut range.call::<u32>(1000, 22000)), range1.p(), self.zone()))));
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/compiler/turboshaft/turboshaft-typer-unittest.cc".p(),
                        170,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        {
            rt::object!(AssertionResult, mut gtest_ar = cmp_helper_le::<32>(c"Range(30, max - 10)".p(), c"WordOperationTyper<TestFixture::Bits>::Add(range1, Range(0, max - 1000), this->zone())".p(), Ptr::to(&mut range.call::<u32>(30, u32::MAX - 10)), Ptr::to(&mut WordOperationTyper::<32>::add(range1.p(), Ptr::to(&mut range.call::<u32>(0, u32::MAX - 1000)), self.zone()))));
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/compiler/turboshaft/turboshaft-typer-unittest.cc".p(),
                        171,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        {
            rt::object!(AssertionResult, mut gtest_ar = cmp_helper_le::<32>(c"Range(30, max - 10)".p(), c"WordOperationTyper<TestFixture::Bits>::Add(Range(0, max - 1000), range1, this->zone())".p(), Ptr::to(&mut range.call::<u32>(30, u32::MAX - 10)), Ptr::to(&mut WordOperationTyper::<32>::add(Ptr::to(&mut range.call::<u32>(0, u32::MAX - 1000)), range1.p(), self.zone()))));
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/compiler/turboshaft/turboshaft-typer-unittest.cc".p(),
                        171,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        {
            rt::object!(AssertionResult, mut gtest_ar = cmp_helper_le::<32>(c"Range(max - 770, 289)".p(), c"WordOperationTyper<TestFixture::Bits>::Add(range1, Range(max - 800, max - 700), this->zone())".p(), Ptr::to(&mut range.call::<u32>(u32::MAX - 770, 289)), Ptr::to(&mut WordOperationTyper::<32>::add(range1.p(), Ptr::to(&mut range.call::<u32>(u32::MAX - 800, u32::MAX - 700)), self.zone()))));
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/compiler/turboshaft/turboshaft-typer-unittest.cc".p(),
                        172,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        {
            rt::object!(AssertionResult, mut gtest_ar = cmp_helper_le::<32>(c"Range(max - 770, 289)".p(), c"WordOperationTyper<TestFixture::Bits>::Add(Range(max - 800, max - 700), range1, this->zone())".p(), Ptr::to(&mut range.call::<u32>(u32::MAX - 770, 289)), Ptr::to(&mut WordOperationTyper::<32>::add(Ptr::to(&mut range.call::<u32>(u32::MAX - 800, u32::MAX - 700)), range1.p(), self.zone()))));
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/compiler/turboshaft/turboshaft-typer-unittest.cc".p(),
                        172,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        {
            rt::object!(AssertionResult, mut gtest_ar = cmp_helper_le::<32>(c"Range(24, 989)".p(), c"WordOperationTyper<TestFixture::Bits>::Add(range1, Range(max - 5, max), this->zone())".p(), Ptr::to(&mut range.call::<u32>(24, 989)), Ptr::to(&mut WordOperationTyper::<32>::add(range1.p(), Ptr::to(&mut range.call::<u32>(u32::MAX - 5, max)), self.zone()))));
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/compiler/turboshaft/turboshaft-typer-unittest.cc".p(),
                        173,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        {
            rt::object!(AssertionResult, mut gtest_ar = cmp_helper_le::<32>(c"Range(24, 989)".p(), c"WordOperationTyper<TestFixture::Bits>::Add(Range(max - 5, max), range1, this->zone())".p(), Ptr::to(&mut range.call::<u32>(24, 989)), Ptr::to(&mut WordOperationTyper::<32>::add(Ptr::to(&mut range.call::<u32>(u32::MAX - 5, max)), range1.p(), self.zone()))));
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/compiler/turboshaft/turboshaft-typer-unittest.cc".p(),
                        173,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        // [a, b](wrapping) + [c, d](non-wrapping)
        let range2 = range.call::<u32>(u32::MAX - 40, 40);
        {
            rt::object!(AssertionResult, mut gtest_ar = cmp_helper_le::<32>(c"Range(max - 40, 48)".p(), c"WordOperationTyper<TestFixture::Bits>::Add(range2, Range(0, 8), this->zone())".p(), Ptr::to(&mut range.call::<u32>(u32::MAX - 40, 48)), Ptr::to(&mut WordOperationTyper::<32>::add(range2.p(), Ptr::to(&mut range.call::<u32>(0, 8)), self.zone()))));
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/compiler/turboshaft/turboshaft-typer-unittest.cc".p(),
                        176,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        {
            rt::object!(AssertionResult, mut gtest_ar = cmp_helper_le::<32>(c"Range(max - 40, 48)".p(), c"WordOperationTyper<TestFixture::Bits>::Add(Range(0, 8), range2, this->zone())".p(), Ptr::to(&mut range.call::<u32>(u32::MAX - 40, 48)), Ptr::to(&mut WordOperationTyper::<32>::add(Ptr::to(&mut range.call::<u32>(0, 8)), range2.p(), self.zone()))));
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/compiler/turboshaft/turboshaft-typer-unittest.cc".p(),
                        176,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        {
            rt::object!(AssertionResult, mut gtest_ar = cmp_helper_le::<32>(c"Range(1959, 90040)".p(), c"WordOperationTyper<TestFixture::Bits>::Add(range2, Range(2000, 90000), this->zone())".p(), Ptr::to(&mut range.call::<u32>(1959, 90040)), Ptr::to(&mut WordOperationTyper::<32>::add(range2.p(), Ptr::to(&mut range.call::<u32>(2000, 90000)), self.zone()))));
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/compiler/turboshaft/turboshaft-typer-unittest.cc".p(),
                        177,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        {
            rt::object!(AssertionResult, mut gtest_ar = cmp_helper_le::<32>(c"Range(1959, 90040)".p(), c"WordOperationTyper<TestFixture::Bits>::Add(Range(2000, 90000), range2, this->zone())".p(), Ptr::to(&mut range.call::<u32>(1959, 90040)), Ptr::to(&mut WordOperationTyper::<32>::add(Ptr::to(&mut range.call::<u32>(2000, 90000)), range2.p(), self.zone()))));
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/compiler/turboshaft/turboshaft-typer-unittest.cc".p(),
                        177,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        {
            rt::object!(AssertionResult, mut gtest_ar = cmp_helper_le::<32>(c"Range(max - 441, max - 160)".p(), c"WordOperationTyper<TestFixture::Bits>::Add(range2, Range(max - 400, max - 200), this->zone())".p(), Ptr::to(&mut range.call::<u32>(u32::MAX - 441, u32::MAX - 160)), Ptr::to(&mut WordOperationTyper::<32>::add(range2.p(), Ptr::to(&mut range.call::<u32>(u32::MAX - 400, u32::MAX - 200)), self.zone()))));
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/compiler/turboshaft/turboshaft-typer-unittest.cc".p(),
                        179,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        {
            rt::object!(AssertionResult, mut gtest_ar = cmp_helper_le::<32>(c"Range(max - 441, max - 160)".p(), c"WordOperationTyper<TestFixture::Bits>::Add(Range(max - 400, max - 200), range2, this->zone())".p(), Ptr::to(&mut range.call::<u32>(u32::MAX - 441, u32::MAX - 160)), Ptr::to(&mut WordOperationTyper::<32>::add(Ptr::to(&mut range.call::<u32>(u32::MAX - 400, u32::MAX - 200)), range2.p(), self.zone()))));
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/compiler/turboshaft/turboshaft-typer-unittest.cc".p(),
                        179,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        {
            rt::object!(AssertionResult, mut gtest_ar = cmp_helper_le::<32>(c"Range(max - 40, max - 42)".p(), c"WordOperationTyper<TestFixture::Bits>::Add(range2, Range(0, max - 82), this->zone())".p(), Ptr::to(&mut range.call::<u32>(u32::MAX - 40, u32::MAX - 42)), Ptr::to(&mut WordOperationTyper::<32>::add(range2.p(), Ptr::to(&mut range.call::<u32>(0, u32::MAX - 82)), self.zone()))));
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/compiler/turboshaft/turboshaft-typer-unittest.cc".p(),
                        180,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        {
            rt::object!(AssertionResult, mut gtest_ar = cmp_helper_le::<32>(c"Range(max - 40, max - 42)".p(), c"WordOperationTyper<TestFixture::Bits>::Add(Range(0, max - 82), range2, this->zone())".p(), Ptr::to(&mut range.call::<u32>(u32::MAX - 40, u32::MAX - 42)), Ptr::to(&mut WordOperationTyper::<32>::add(Ptr::to(&mut range.call::<u32>(0, u32::MAX - 82)), range2.p(), self.zone()))));
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/compiler/turboshaft/turboshaft-typer-unittest.cc".p(),
                        180,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        {
            rt::object!(AssertionResult, mut gtest_ar = cmp_helper_le::<32>(c"T::Any()".p(), c"WordOperationTyper<TestFixture::Bits>::Add(range2, Range(0, max - 81), this->zone())".p(), Ptr::to(&mut Word32Type::any()), Ptr::to(&mut WordOperationTyper::<32>::add(range2.p(), Ptr::to(&mut range.call::<u32>(0, u32::MAX - 81)), self.zone()))));
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/compiler/turboshaft/turboshaft-typer-unittest.cc".p(),
                        181,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        {
            rt::object!(AssertionResult, mut gtest_ar = cmp_helper_le::<32>(c"T::Any()".p(), c"WordOperationTyper<TestFixture::Bits>::Add(Range(0, max - 81), range2, this->zone())".p(), Ptr::to(&mut Word32Type::any()), Ptr::to(&mut WordOperationTyper::<32>::add(Ptr::to(&mut range.call::<u32>(0, u32::MAX - 81)), range2.p(), self.zone()))));
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/compiler/turboshaft/turboshaft-typer-unittest.cc".p(),
                        181,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        {
            rt::object!(AssertionResult, mut gtest_ar = cmp_helper_le::<32>(c"T::Any()".p(), c"WordOperationTyper<TestFixture::Bits>::Add(range2, Range(20, max - 20), this->zone())".p(), Ptr::to(&mut Word32Type::any()), Ptr::to(&mut WordOperationTyper::<32>::add(range2.p(), Ptr::to(&mut range.call::<u32>(20, u32::MAX - 20)), self.zone()))));
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/compiler/turboshaft/turboshaft-typer-unittest.cc".p(),
                        182,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        {
            rt::object!(AssertionResult, mut gtest_ar = cmp_helper_le::<32>(c"T::Any()".p(), c"WordOperationTyper<TestFixture::Bits>::Add(Range(20, max - 20), range2, this->zone())".p(), Ptr::to(&mut Word32Type::any()), Ptr::to(&mut WordOperationTyper::<32>::add(Ptr::to(&mut range.call::<u32>(20, u32::MAX - 20)), range2.p(), self.zone()))));
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/compiler/turboshaft/turboshaft-typer-unittest.cc".p(),
                        182,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        // [a, b](wrapping) + [c, d](wrapping)
        {
            rt::object!(AssertionResult, mut gtest_ar = cmp_helper_le::<32>(c"Range(max - 81, 80)".p(), c"WordOperationTyper<TestFixture::Bits>::Add(range2, range2, this->zone())".p(), Ptr::to(&mut range.call::<u32>(u32::MAX - 81, 80)), Ptr::to(&mut WordOperationTyper::<32>::add(range2.p(), range2.p(), self.zone()))));
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/compiler/turboshaft/turboshaft-typer-unittest.cc".p(),
                        184,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        {
            rt::object!(AssertionResult, mut gtest_ar = cmp_helper_le::<32>(c"Range(max - 81, 80)".p(), c"WordOperationTyper<TestFixture::Bits>::Add(range2, range2, this->zone())".p(), Ptr::to(&mut range.call::<u32>(u32::MAX - 81, 80)), Ptr::to(&mut WordOperationTyper::<32>::add(range2.p(), range2.p(), self.zone()))));
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/compiler/turboshaft/turboshaft-typer-unittest.cc".p(),
                        184,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        {
            rt::object!(AssertionResult, mut gtest_ar = cmp_helper_le::<32>(c"Range(max - 43, 42)".p(), c"WordOperationTyper<TestFixture::Bits>::Add(range2, Range(max - 2, 2), this->zone())".p(), Ptr::to(&mut range.call::<u32>(u32::MAX - 43, 42)), Ptr::to(&mut WordOperationTyper::<32>::add(range2.p(), Ptr::to(&mut range.call::<u32>(u32::MAX - 2, 2)), self.zone()))));
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/compiler/turboshaft/turboshaft-typer-unittest.cc".p(),
                        185,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        {
            rt::object!(AssertionResult, mut gtest_ar = cmp_helper_le::<32>(c"Range(max - 43, 42)".p(), c"WordOperationTyper<TestFixture::Bits>::Add(Range(max - 2, 2), range2, this->zone())".p(), Ptr::to(&mut range.call::<u32>(u32::MAX - 43, 42)), Ptr::to(&mut WordOperationTyper::<32>::add(Ptr::to(&mut range.call::<u32>(u32::MAX - 2, 2)), range2.p(), self.zone()))));
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/compiler/turboshaft/turboshaft-typer-unittest.cc".p(),
                        185,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        {
            rt::object!(AssertionResult, mut gtest_ar = cmp_helper_le::<32>(c"Range(959, 140)".p(), c"WordOperationTyper<TestFixture::Bits>::Add(range2, Range(1000, 100), this->zone())".p(), Ptr::to(&mut range.call::<u32>(959, 140)), Ptr::to(&mut WordOperationTyper::<32>::add(range2.p(), Ptr::to(&mut range.call::<u32>(1000, 100)), self.zone()))));
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/compiler/turboshaft/turboshaft-typer-unittest.cc".p(),
                        186,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        rt::object!(AssertionResult, mut gtest_ar = cmp_helper_le::<32>(c"Range(959, 140)".p(), c"WordOperationTyper<TestFixture::Bits>::Add(Range(1000, 100), range2, this->zone())".p(), Ptr::to(&mut range.call::<u32>(959, 140)), Ptr::to(&mut WordOperationTyper::<32>::add(Ptr::to(&mut range.call::<u32>(1000, 100)), range2.p(), self.zone()))));
        if !gtest_ar.to_bool() {
            rt::object!(t = Message::construct());
            rt::object!(
                t_2 = AssertHelper::construct(
                    TestPartResultType::NonFatalFailure,
                    c"../../test/unittests/compiler/turboshaft/turboshaft-typer-unittest.cc".p(),
                    186,
                    gtest_ar.failure_message()
                )
            );
            t_2.assign(t);
        }
    }

    #[inline]
    pub unsafe fn construct(&self) {
        WordTyperTest::<Word32Type>::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(WORD_TYPER_TEST_ADD_TEST_WORD32_TYPE_VTABLE));
    }
}

impl WordTyperTestAddTest<Word64Type> {
    pub unsafe fn test_body(&self) {
        let max: usize = usize::MAX;
        let mut constant = WordTyperTestAddTestTestBodyClosure::<Word64Type> { _empty: 0, _of: PhantomData };
        let mut set = WordTyperTestAddTestTestBodyClosure_2::<Word64Type> { this_: self.p(), _of: PhantomData };
        let mut range = WordTyperTestAddTestTestBodyClosure_3::<Word64Type> { this_: self.p(), _of: PhantomData };
        {
            let unused_tmp_array_for_use_macro: [Use; 4] = [
                Use::new(Ptr::to(&mut rt::scoped(Slices::new(initializer_list::<Word64Type>::new())).0)),
                Use::new(constant.p()),
                Use::new(set.p()),
                Use::new(range.p()),
            ];
        }
        // Adding any.
        {
            // Any + Any
            {
                rt::object!(AssertionResult, mut gtest_ar = cmp_helper_le::<64>(c"T::Any()".p(), c"WordOperationTyper<TestFixture::Bits>::Add(T::Any(), T::Any(), this->zone())".p(), Ptr::to(&mut Word64Type::any()), Ptr::to(&mut WordOperationTyper::<64>::add(Ptr::to(&mut Word64Type::any()), Ptr::to(&mut Word64Type::any()), self.zone()))));
                if !gtest_ar.to_bool() {
                    rt::object!(t = Message::construct());
                    rt::object!(
                        t_2 = AssertHelper::construct(
                            TestPartResultType::NonFatalFailure,
                            c"../../test/unittests/compiler/turboshaft/turboshaft-typer-unittest.cc".p(),
                            87,
                            gtest_ar.failure_message()
                        )
                    );
                    t_2.assign(t);
                }
            }
            {
                rt::object!(AssertionResult, mut gtest_ar = cmp_helper_le::<64>(c"T::Any()".p(), c"WordOperationTyper<TestFixture::Bits>::Add(T::Any(), T::Any(), this->zone())".p(), Ptr::to(&mut Word64Type::any()), Ptr::to(&mut WordOperationTyper::<64>::add(Ptr::to(&mut Word64Type::any()), Ptr::to(&mut Word64Type::any()), self.zone()))));
                if !gtest_ar.to_bool() {
                    rt::object!(t = Message::construct());
                    rt::object!(
                        t_2 = AssertHelper::construct(
                            TestPartResultType::NonFatalFailure,
                            c"../../test/unittests/compiler/turboshaft/turboshaft-typer-unittest.cc".p(),
                            87,
                            gtest_ar.failure_message()
                        )
                    );
                    t_2.assign(t);
                }
            }
            // c + Any
            {
                rt::object!(AssertionResult, mut gtest_ar = cmp_helper_le::<64>(c"T::Any()".p(), c"WordOperationTyper<TestFixture::Bits>::Add(Constant(42), T::Any(), this->zone())".p(), Ptr::to(&mut Word64Type::any()), Ptr::to(&mut WordOperationTyper::<64>::add(Ptr::to(&mut constant.call::<usize>(42)), Ptr::to(&mut Word64Type::any()), self.zone()))));
                if !gtest_ar.to_bool() {
                    rt::object!(t = Message::construct());
                    rt::object!(
                        t_2 = AssertHelper::construct(
                            TestPartResultType::NonFatalFailure,
                            c"../../test/unittests/compiler/turboshaft/turboshaft-typer-unittest.cc".p(),
                            89,
                            gtest_ar.failure_message()
                        )
                    );
                    t_2.assign(t);
                }
            }
            {
                rt::object!(AssertionResult, mut gtest_ar = cmp_helper_le::<64>(c"T::Any()".p(), c"WordOperationTyper<TestFixture::Bits>::Add(T::Any(), Constant(42), this->zone())".p(), Ptr::to(&mut Word64Type::any()), Ptr::to(&mut WordOperationTyper::<64>::add(Ptr::to(&mut Word64Type::any()), Ptr::to(&mut constant.call::<usize>(42)), self.zone()))));
                if !gtest_ar.to_bool() {
                    rt::object!(t = Message::construct());
                    rt::object!(
                        t_2 = AssertHelper::construct(
                            TestPartResultType::NonFatalFailure,
                            c"../../test/unittests/compiler/turboshaft/turboshaft-typer-unittest.cc".p(),
                            89,
                            gtest_ar.failure_message()
                        )
                    );
                    t_2.assign(t);
                }
            }
            // {x1, ..., xn} + Any
            {
                rt::object!(AssertionResult, mut gtest_ar = cmp_helper_le::<64>(c"T::Any()".p(), c"WordOperationTyper<TestFixture::Bits>::Add(Set({8, 11, 922}), T::Any(), this->zone())".p(), Ptr::to(&mut Word64Type::any()), Ptr::to(&mut WordOperationTyper::<64>::add(Ptr::to(&mut set.call(initializer_list::<usize>::of(&[8, 11, 922]))), Ptr::to(&mut Word64Type::any()), self.zone()))));
                if !gtest_ar.to_bool() {
                    rt::object!(t = Message::construct());
                    rt::object!(
                        t_2 = AssertHelper::construct(
                            TestPartResultType::NonFatalFailure,
                            c"../../test/unittests/compiler/turboshaft/turboshaft-typer-unittest.cc".p(),
                            91,
                            gtest_ar.failure_message()
                        )
                    );
                    t_2.assign(t);
                }
            }
            {
                rt::object!(AssertionResult, mut gtest_ar = cmp_helper_le::<64>(c"T::Any()".p(), c"WordOperationTyper<TestFixture::Bits>::Add(T::Any(), Set({8, 11, 922}), this->zone())".p(), Ptr::to(&mut Word64Type::any()), Ptr::to(&mut WordOperationTyper::<64>::add(Ptr::to(&mut Word64Type::any()), Ptr::to(&mut set.call(initializer_list::<usize>::of(&[8, 11, 922]))), self.zone()))));
                if !gtest_ar.to_bool() {
                    rt::object!(t = Message::construct());
                    rt::object!(
                        t_2 = AssertHelper::construct(
                            TestPartResultType::NonFatalFailure,
                            c"../../test/unittests/compiler/turboshaft/turboshaft-typer-unittest.cc".p(),
                            91,
                            gtest_ar.failure_message()
                        )
                    );
                    t_2.assign(t);
                }
            }
            // [a, b] + Any
            {
                rt::object!(AssertionResult, mut gtest_ar = cmp_helper_le::<64>(c"T::Any()".p(), c"WordOperationTyper<TestFixture::Bits>::Add(Range(800, 1020), T::Any(), this->zone())".p(), Ptr::to(&mut Word64Type::any()), Ptr::to(&mut WordOperationTyper::<64>::add(Ptr::to(&mut range.call::<usize>(800, 1020)), Ptr::to(&mut Word64Type::any()), self.zone()))));
                if !gtest_ar.to_bool() {
                    rt::object!(t = Message::construct());
                    rt::object!(
                        t_2 = AssertHelper::construct(
                            TestPartResultType::NonFatalFailure,
                            c"../../test/unittests/compiler/turboshaft/turboshaft-typer-unittest.cc".p(),
                            93,
                            gtest_ar.failure_message()
                        )
                    );
                    t_2.assign(t);
                }
            }
            rt::object!(AssertionResult, mut gtest_ar = cmp_helper_le::<64>(c"T::Any()".p(), c"WordOperationTyper<TestFixture::Bits>::Add(T::Any(), Range(800, 1020), this->zone())".p(), Ptr::to(&mut Word64Type::any()), Ptr::to(&mut WordOperationTyper::<64>::add(Ptr::to(&mut Word64Type::any()), Ptr::to(&mut range.call::<usize>(800, 1020)), self.zone()))));
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/compiler/turboshaft/turboshaft-typer-unittest.cc".p(),
                        93,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        // Adding constants.
        {
            // c' + c
            {
                rt::object!(AssertionResult, mut gtest_ar = cmp_helper_le::<64>(c"Constant(8 + 10003)".p(), c"WordOperationTyper<TestFixture::Bits>::Add(Constant(8), Constant(10003), this->zone())".p(), Ptr::to(&mut constant.call((8i32 + 10003) as usize)), Ptr::to(&mut WordOperationTyper::<64>::add(Ptr::to(&mut constant.call::<usize>(8)), Ptr::to(&mut constant.call::<usize>(10003)), self.zone()))));
                if !gtest_ar.to_bool() {
                    rt::object!(t = Message::construct());
                    rt::object!(
                        t_2 = AssertHelper::construct(
                            TestPartResultType::NonFatalFailure,
                            c"../../test/unittests/compiler/turboshaft/turboshaft-typer-unittest.cc".p(),
                            99,
                            gtest_ar.failure_message()
                        )
                    );
                    t_2.assign(t);
                }
            }
            {
                rt::object!(AssertionResult, mut gtest_ar = cmp_helper_le::<64>(c"Constant(8 + 10003)".p(), c"WordOperationTyper<TestFixture::Bits>::Add(Constant(10003), Constant(8), this->zone())".p(), Ptr::to(&mut constant.call((8i32 + 10003) as usize)), Ptr::to(&mut WordOperationTyper::<64>::add(Ptr::to(&mut constant.call::<usize>(10003)), Ptr::to(&mut constant.call::<usize>(8)), self.zone()))));
                if !gtest_ar.to_bool() {
                    rt::object!(t = Message::construct());
                    rt::object!(
                        t_2 = AssertHelper::construct(
                            TestPartResultType::NonFatalFailure,
                            c"../../test/unittests/compiler/turboshaft/turboshaft-typer-unittest.cc".p(),
                            99,
                            gtest_ar.failure_message()
                        )
                    );
                    t_2.assign(t);
                }
            }
            {
                rt::object!(AssertionResult, mut gtest_ar = cmp_helper_le::<64>(c"Constant(max)".p(), c"WordOperationTyper<TestFixture::Bits>::Add(Constant(max), Constant(0), this->zone())".p(), Ptr::to(&mut constant.call(max)), Ptr::to(&mut WordOperationTyper::<64>::add(Ptr::to(&mut constant.call(max)), Ptr::to(&mut constant.call::<usize>(0)), self.zone()))));
                if !gtest_ar.to_bool() {
                    rt::object!(t = Message::construct());
                    rt::object!(
                        t_2 = AssertHelper::construct(
                            TestPartResultType::NonFatalFailure,
                            c"../../test/unittests/compiler/turboshaft/turboshaft-typer-unittest.cc".p(),
                            100,
                            gtest_ar.failure_message()
                        )
                    );
                    t_2.assign(t);
                }
            }
            {
                rt::object!(AssertionResult, mut gtest_ar = cmp_helper_le::<64>(c"Constant(max)".p(), c"WordOperationTyper<TestFixture::Bits>::Add(Constant(0), Constant(max), this->zone())".p(), Ptr::to(&mut constant.call(max)), Ptr::to(&mut WordOperationTyper::<64>::add(Ptr::to(&mut constant.call::<usize>(0)), Ptr::to(&mut constant.call(max)), self.zone()))));
                if !gtest_ar.to_bool() {
                    rt::object!(t = Message::construct());
                    rt::object!(
                        t_2 = AssertHelper::construct(
                            TestPartResultType::NonFatalFailure,
                            c"../../test/unittests/compiler/turboshaft/turboshaft-typer-unittest.cc".p(),
                            100,
                            gtest_ar.failure_message()
                        )
                    );
                    t_2.assign(t);
                }
            }
            {
                rt::object!(AssertionResult, mut gtest_ar = cmp_helper_le::<64>(c"Constant(3)".p(), c"WordOperationTyper<TestFixture::Bits>::Add(Constant(max - 8), Constant(12), this->zone())".p(), Ptr::to(&mut constant.call::<usize>(3)), Ptr::to(&mut WordOperationTyper::<64>::add(Ptr::to(&mut constant.call::<usize>(usize::MAX - 8)), Ptr::to(&mut constant.call::<usize>(12)), self.zone()))));
                if !gtest_ar.to_bool() {
                    rt::object!(t = Message::construct());
                    rt::object!(
                        t_2 = AssertHelper::construct(
                            TestPartResultType::NonFatalFailure,
                            c"../../test/unittests/compiler/turboshaft/turboshaft-typer-unittest.cc".p(),
                            101,
                            gtest_ar.failure_message()
                        )
                    );
                    t_2.assign(t);
                }
            }
            {
                rt::object!(AssertionResult, mut gtest_ar = cmp_helper_le::<64>(c"Constant(3)".p(), c"WordOperationTyper<TestFixture::Bits>::Add(Constant(12), Constant(max - 8), this->zone())".p(), Ptr::to(&mut constant.call::<usize>(3)), Ptr::to(&mut WordOperationTyper::<64>::add(Ptr::to(&mut constant.call::<usize>(12)), Ptr::to(&mut constant.call::<usize>(usize::MAX - 8)), self.zone()))));
                if !gtest_ar.to_bool() {
                    rt::object!(t = Message::construct());
                    rt::object!(
                        t_2 = AssertHelper::construct(
                            TestPartResultType::NonFatalFailure,
                            c"../../test/unittests/compiler/turboshaft/turboshaft-typer-unittest.cc".p(),
                            101,
                            gtest_ar.failure_message()
                        )
                    );
                    t_2.assign(t);
                }
            }
            {
                rt::object!(AssertionResult, mut gtest_ar = cmp_helper_le::<64>(c"Constant(max - 1)".p(), c"WordOperationTyper<TestFixture::Bits>::Add(Constant(max), Constant(max), this->zone())".p(), Ptr::to(&mut constant.call::<usize>(usize::MAX - 1)), Ptr::to(&mut WordOperationTyper::<64>::add(Ptr::to(&mut constant.call(max)), Ptr::to(&mut constant.call(max)), self.zone()))));
                if !gtest_ar.to_bool() {
                    rt::object!(t = Message::construct());
                    rt::object!(
                        t_2 = AssertHelper::construct(
                            TestPartResultType::NonFatalFailure,
                            c"../../test/unittests/compiler/turboshaft/turboshaft-typer-unittest.cc".p(),
                            102,
                            gtest_ar.failure_message()
                        )
                    );
                    t_2.assign(t);
                }
            }
            {
                rt::object!(AssertionResult, mut gtest_ar = cmp_helper_le::<64>(c"Constant(max - 1)".p(), c"WordOperationTyper<TestFixture::Bits>::Add(Constant(max), Constant(max), this->zone())".p(), Ptr::to(&mut constant.call::<usize>(usize::MAX - 1)), Ptr::to(&mut WordOperationTyper::<64>::add(Ptr::to(&mut constant.call(max)), Ptr::to(&mut constant.call(max)), self.zone()))));
                if !gtest_ar.to_bool() {
                    rt::object!(t = Message::construct());
                    rt::object!(
                        t_2 = AssertHelper::construct(
                            TestPartResultType::NonFatalFailure,
                            c"../../test/unittests/compiler/turboshaft/turboshaft-typer-unittest.cc".p(),
                            102,
                            gtest_ar.failure_message()
                        )
                    );
                    t_2.assign(t);
                }
            }
            // {x1, ..., xn} + c
            let set1 = set.call(initializer_list::<usize>::of(&[0, 87]));
            {
                rt::object!(AssertionResult, mut gtest_ar = cmp_helper_le::<64>(c"set1".p(), c"WordOperationTyper<TestFixture::Bits>::Add(set1, Constant(0), this->zone())".p(), set1.p(), Ptr::to(&mut WordOperationTyper::<64>::add(set1.p(), Ptr::to(&mut constant.call::<usize>(0)), self.zone()))));
                if !gtest_ar.to_bool() {
                    rt::object!(t = Message::construct());
                    rt::object!(
                        t_2 = AssertHelper::construct(
                            TestPartResultType::NonFatalFailure,
                            c"../../test/unittests/compiler/turboshaft/turboshaft-typer-unittest.cc".p(),
                            105,
                            gtest_ar.failure_message()
                        )
                    );
                    t_2.assign(t);
                }
            }
            {
                rt::object!(AssertionResult, mut gtest_ar = cmp_helper_le::<64>(c"set1".p(), c"WordOperationTyper<TestFixture::Bits>::Add(Constant(0), set1, this->zone())".p(), set1.p(), Ptr::to(&mut WordOperationTyper::<64>::add(Ptr::to(&mut constant.call::<usize>(0)), set1.p(), self.zone()))));
                if !gtest_ar.to_bool() {
                    rt::object!(t = Message::construct());
                    rt::object!(
                        t_2 = AssertHelper::construct(
                            TestPartResultType::NonFatalFailure,
                            c"../../test/unittests/compiler/turboshaft/turboshaft-typer-unittest.cc".p(),
                            105,
                            gtest_ar.failure_message()
                        )
                    );
                    t_2.assign(t);
                }
            }
            {
                rt::object!(AssertionResult, mut gtest_ar = cmp_helper_le::<64>(c"Set({2005, 2092})".p(), c"WordOperationTyper<TestFixture::Bits>::Add(set1, Constant(2005), this->zone())".p(), Ptr::to(&mut set.call(initializer_list::<usize>::of(&[2005, 2092]))), Ptr::to(&mut WordOperationTyper::<64>::add(set1.p(), Ptr::to(&mut constant.call::<usize>(2005)), self.zone()))));
                if !gtest_ar.to_bool() {
                    rt::object!(t = Message::construct());
                    rt::object!(
                        t_2 = AssertHelper::construct(
                            TestPartResultType::NonFatalFailure,
                            c"../../test/unittests/compiler/turboshaft/turboshaft-typer-unittest.cc".p(),
                            106,
                            gtest_ar.failure_message()
                        )
                    );
                    t_2.assign(t);
                }
            }
            {
                rt::object!(AssertionResult, mut gtest_ar = cmp_helper_le::<64>(c"Set({2005, 2092})".p(), c"WordOperationTyper<TestFixture::Bits>::Add(Constant(2005), set1, this->zone())".p(), Ptr::to(&mut set.call(initializer_list::<usize>::of(&[2005, 2092]))), Ptr::to(&mut WordOperationTyper::<64>::add(Ptr::to(&mut constant.call::<usize>(2005)), set1.p(), self.zone()))));
                if !gtest_ar.to_bool() {
                    rt::object!(t = Message::construct());
                    rt::object!(
                        t_2 = AssertHelper::construct(
                            TestPartResultType::NonFatalFailure,
                            c"../../test/unittests/compiler/turboshaft/turboshaft-typer-unittest.cc".p(),
                            106,
                            gtest_ar.failure_message()
                        )
                    );
                    t_2.assign(t);
                }
            }
            {
                rt::object!(AssertionResult, mut gtest_ar = cmp_helper_le::<64>(c"Set({82, max - 4})".p(), c"WordOperationTyper<TestFixture::Bits>::Add(set1, Constant(max - 4), this->zone())".p(), Ptr::to(&mut set.call(initializer_list::<usize>::of(&[82, usize::MAX - 4]))), Ptr::to(&mut WordOperationTyper::<64>::add(set1.p(), Ptr::to(&mut constant.call::<usize>(usize::MAX - 4)), self.zone()))));
                if !gtest_ar.to_bool() {
                    rt::object!(t = Message::construct());
                    rt::object!(
                        t_2 = AssertHelper::construct(
                            TestPartResultType::NonFatalFailure,
                            c"../../test/unittests/compiler/turboshaft/turboshaft-typer-unittest.cc".p(),
                            107,
                            gtest_ar.failure_message()
                        )
                    );
                    t_2.assign(t);
                }
            }
            {
                rt::object!(AssertionResult, mut gtest_ar = cmp_helper_le::<64>(c"Set({82, max - 4})".p(), c"WordOperationTyper<TestFixture::Bits>::Add(Constant(max - 4), set1, this->zone())".p(), Ptr::to(&mut set.call(initializer_list::<usize>::of(&[82, usize::MAX - 4]))), Ptr::to(&mut WordOperationTyper::<64>::add(Ptr::to(&mut constant.call::<usize>(usize::MAX - 4)), set1.p(), self.zone()))));
                if !gtest_ar.to_bool() {
                    rt::object!(t = Message::construct());
                    rt::object!(
                        t_2 = AssertHelper::construct(
                            TestPartResultType::NonFatalFailure,
                            c"../../test/unittests/compiler/turboshaft/turboshaft-typer-unittest.cc".p(),
                            107,
                            gtest_ar.failure_message()
                        )
                    );
                    t_2.assign(t);
                }
            }
            {
                rt::object!(AssertionResult, mut gtest_ar = cmp_helper_le::<64>(c"Set({86, max})".p(), c"WordOperationTyper<TestFixture::Bits>::Add(set1, Constant(max), this->zone())".p(), Ptr::to(&mut set.call(initializer_list::of(&[86, max]))), Ptr::to(&mut WordOperationTyper::<64>::add(set1.p(), Ptr::to(&mut constant.call(max)), self.zone()))));
                if !gtest_ar.to_bool() {
                    rt::object!(t = Message::construct());
                    rt::object!(
                        t_2 = AssertHelper::construct(
                            TestPartResultType::NonFatalFailure,
                            c"../../test/unittests/compiler/turboshaft/turboshaft-typer-unittest.cc".p(),
                            108,
                            gtest_ar.failure_message()
                        )
                    );
                    t_2.assign(t);
                }
            }
            {
                rt::object!(AssertionResult, mut gtest_ar = cmp_helper_le::<64>(c"Set({86, max})".p(), c"WordOperationTyper<TestFixture::Bits>::Add(Constant(max), set1, this->zone())".p(), Ptr::to(&mut set.call(initializer_list::of(&[86, max]))), Ptr::to(&mut WordOperationTyper::<64>::add(Ptr::to(&mut constant.call(max)), set1.p(), self.zone()))));
                if !gtest_ar.to_bool() {
                    rt::object!(t = Message::construct());
                    rt::object!(
                        t_2 = AssertHelper::construct(
                            TestPartResultType::NonFatalFailure,
                            c"../../test/unittests/compiler/turboshaft/turboshaft-typer-unittest.cc".p(),
                            108,
                            gtest_ar.failure_message()
                        )
                    );
                    t_2.assign(t);
                }
            }
            let set2 = set.call(initializer_list::<usize>::of(&[15, 25025, usize::MAX - 99]));
            {
                rt::object!(AssertionResult, mut gtest_ar = cmp_helper_le::<64>(c"set2".p(), c"WordOperationTyper<TestFixture::Bits>::Add(set2, Constant(0), this->zone())".p(), set2.p(), Ptr::to(&mut WordOperationTyper::<64>::add(set2.p(), Ptr::to(&mut constant.call::<usize>(0)), self.zone()))));
                if !gtest_ar.to_bool() {
                    rt::object!(t = Message::construct());
                    rt::object!(
                        t_2 = AssertHelper::construct(
                            TestPartResultType::NonFatalFailure,
                            c"../../test/unittests/compiler/turboshaft/turboshaft-typer-unittest.cc".p(),
                            110,
                            gtest_ar.failure_message()
                        )
                    );
                    t_2.assign(t);
                }
            }
            {
                rt::object!(AssertionResult, mut gtest_ar = cmp_helper_le::<64>(c"set2".p(), c"WordOperationTyper<TestFixture::Bits>::Add(Constant(0), set2, this->zone())".p(), set2.p(), Ptr::to(&mut WordOperationTyper::<64>::add(Ptr::to(&mut constant.call::<usize>(0)), set2.p(), self.zone()))));
                if !gtest_ar.to_bool() {
                    rt::object!(t = Message::construct());
                    rt::object!(
                        t_2 = AssertHelper::construct(
                            TestPartResultType::NonFatalFailure,
                            c"../../test/unittests/compiler/turboshaft/turboshaft-typer-unittest.cc".p(),
                            110,
                            gtest_ar.failure_message()
                        )
                    );
                    t_2.assign(t);
                }
            }
            {
                rt::object!(AssertionResult, mut gtest_ar = cmp_helper_le::<64>(c"Set({19, 25029, max - 95})".p(), c"WordOperationTyper<TestFixture::Bits>::Add(set2, Constant(4), this->zone())".p(), Ptr::to(&mut set.call(initializer_list::<usize>::of(&[19, 25029, usize::MAX - 95]))), Ptr::to(&mut WordOperationTyper::<64>::add(set2.p(), Ptr::to(&mut constant.call::<usize>(4)), self.zone()))));
                if !gtest_ar.to_bool() {
                    rt::object!(t = Message::construct());
                    rt::object!(
                        t_2 = AssertHelper::construct(
                            TestPartResultType::NonFatalFailure,
                            c"../../test/unittests/compiler/turboshaft/turboshaft-typer-unittest.cc".p(),
                            111,
                            gtest_ar.failure_message()
                        )
                    );
                    t_2.assign(t);
                }
            }
            {
                rt::object!(AssertionResult, mut gtest_ar = cmp_helper_le::<64>(c"Set({19, 25029, max - 95})".p(), c"WordOperationTyper<TestFixture::Bits>::Add(Constant(4), set2, this->zone())".p(), Ptr::to(&mut set.call(initializer_list::<usize>::of(&[19, 25029, usize::MAX - 95]))), Ptr::to(&mut WordOperationTyper::<64>::add(Ptr::to(&mut constant.call::<usize>(4)), set2.p(), self.zone()))));
                if !gtest_ar.to_bool() {
                    rt::object!(t = Message::construct());
                    rt::object!(
                        t_2 = AssertHelper::construct(
                            TestPartResultType::NonFatalFailure,
                            c"../../test/unittests/compiler/turboshaft/turboshaft-typer-unittest.cc".p(),
                            111,
                            gtest_ar.failure_message()
                        )
                    );
                    t_2.assign(t);
                }
            }
            {
                rt::object!(AssertionResult, mut gtest_ar = cmp_helper_le::<64>(c"Set({24974, max - 150, max - 35})".p(), c"WordOperationTyper<TestFixture::Bits>::Add(set2, Constant(max - 50), this->zone())".p(), Ptr::to(&mut set.call(initializer_list::<usize>::of(&[24974, usize::MAX - 150, usize::MAX - 35]))), Ptr::to(&mut WordOperationTyper::<64>::add(set2.p(), Ptr::to(&mut constant.call::<usize>(usize::MAX - 50)), self.zone()))));
                if !gtest_ar.to_bool() {
                    rt::object!(t = Message::construct());
                    rt::object!(
                        t_2 = AssertHelper::construct(
                            TestPartResultType::NonFatalFailure,
                            c"../../test/unittests/compiler/turboshaft/turboshaft-typer-unittest.cc".p(),
                            112,
                            gtest_ar.failure_message()
                        )
                    );
                    t_2.assign(t);
                }
            }
            {
                rt::object!(AssertionResult, mut gtest_ar = cmp_helper_le::<64>(c"Set({24974, max - 150, max - 35})".p(), c"WordOperationTyper<TestFixture::Bits>::Add(Constant(max - 50), set2, this->zone())".p(), Ptr::to(&mut set.call(initializer_list::<usize>::of(&[24974, usize::MAX - 150, usize::MAX - 35]))), Ptr::to(&mut WordOperationTyper::<64>::add(Ptr::to(&mut constant.call::<usize>(usize::MAX - 50)), set2.p(), self.zone()))));
                if !gtest_ar.to_bool() {
                    rt::object!(t = Message::construct());
                    rt::object!(
                        t_2 = AssertHelper::construct(
                            TestPartResultType::NonFatalFailure,
                            c"../../test/unittests/compiler/turboshaft/turboshaft-typer-unittest.cc".p(),
                            112,
                            gtest_ar.failure_message()
                        )
                    );
                    t_2.assign(t);
                }
            }
            {
                rt::object!(AssertionResult, mut gtest_ar = cmp_helper_le::<64>(c"Set({14, 25024, max - 100})".p(), c"WordOperationTyper<TestFixture::Bits>::Add(set2, Constant(max), this->zone())".p(), Ptr::to(&mut set.call(initializer_list::<usize>::of(&[14, 25024, usize::MAX - 100]))), Ptr::to(&mut WordOperationTyper::<64>::add(set2.p(), Ptr::to(&mut constant.call(max)), self.zone()))));
                if !gtest_ar.to_bool() {
                    rt::object!(t = Message::construct());
                    rt::object!(
                        t_2 = AssertHelper::construct(
                            TestPartResultType::NonFatalFailure,
                            c"../../test/unittests/compiler/turboshaft/turboshaft-typer-unittest.cc".p(),
                            113,
                            gtest_ar.failure_message()
                        )
                    );
                    t_2.assign(t);
                }
            }
            {
                rt::object!(AssertionResult, mut gtest_ar = cmp_helper_le::<64>(c"Set({14, 25024, max - 100})".p(), c"WordOperationTyper<TestFixture::Bits>::Add(Constant(max), set2, this->zone())".p(), Ptr::to(&mut set.call(initializer_list::<usize>::of(&[14, 25024, usize::MAX - 100]))), Ptr::to(&mut WordOperationTyper::<64>::add(Ptr::to(&mut constant.call(max)), set2.p(), self.zone()))));
                if !gtest_ar.to_bool() {
                    rt::object!(t = Message::construct());
                    rt::object!(
                        t_2 = AssertHelper::construct(
                            TestPartResultType::NonFatalFailure,
                            c"../../test/unittests/compiler/turboshaft/turboshaft-typer-unittest.cc".p(),
                            113,
                            gtest_ar.failure_message()
                        )
                    );
                    t_2.assign(t);
                }
            }
            // [a, b](non-wrapping) + c
            let range1 = range.call::<usize>(13, 288);
            {
                rt::object!(AssertionResult, mut gtest_ar = cmp_helper_le::<64>(c"range1".p(), c"WordOperationTyper<TestFixture::Bits>::Add(range1, Constant(0), this->zone())".p(), range1.p(), Ptr::to(&mut WordOperationTyper::<64>::add(range1.p(), Ptr::to(&mut constant.call::<usize>(0)), self.zone()))));
                if !gtest_ar.to_bool() {
                    rt::object!(t = Message::construct());
                    rt::object!(
                        t_2 = AssertHelper::construct(
                            TestPartResultType::NonFatalFailure,
                            c"../../test/unittests/compiler/turboshaft/turboshaft-typer-unittest.cc".p(),
                            116,
                            gtest_ar.failure_message()
                        )
                    );
                    t_2.assign(t);
                }
            }
            {
                rt::object!(AssertionResult, mut gtest_ar = cmp_helper_le::<64>(c"range1".p(), c"WordOperationTyper<TestFixture::Bits>::Add(Constant(0), range1, this->zone())".p(), range1.p(), Ptr::to(&mut WordOperationTyper::<64>::add(Ptr::to(&mut constant.call::<usize>(0)), range1.p(), self.zone()))));
                if !gtest_ar.to_bool() {
                    rt::object!(t = Message::construct());
                    rt::object!(
                        t_2 = AssertHelper::construct(
                            TestPartResultType::NonFatalFailure,
                            c"../../test/unittests/compiler/turboshaft/turboshaft-typer-unittest.cc".p(),
                            116,
                            gtest_ar.failure_message()
                        )
                    );
                    t_2.assign(t);
                }
            }
            {
                rt::object!(AssertionResult, mut gtest_ar = cmp_helper_le::<64>(c"Range(825, 1100)".p(), c"WordOperationTyper<TestFixture::Bits>::Add(range1, Constant(812), this->zone())".p(), Ptr::to(&mut range.call::<usize>(825, 1100)), Ptr::to(&mut WordOperationTyper::<64>::add(range1.p(), Ptr::to(&mut constant.call::<usize>(812)), self.zone()))));
                if !gtest_ar.to_bool() {
                    rt::object!(t = Message::construct());
                    rt::object!(
                        t_2 = AssertHelper::construct(
                            TestPartResultType::NonFatalFailure,
                            c"../../test/unittests/compiler/turboshaft/turboshaft-typer-unittest.cc".p(),
                            117,
                            gtest_ar.failure_message()
                        )
                    );
                    t_2.assign(t);
                }
            }
            {
                rt::object!(AssertionResult, mut gtest_ar = cmp_helper_le::<64>(c"Range(825, 1100)".p(), c"WordOperationTyper<TestFixture::Bits>::Add(Constant(812), range1, this->zone())".p(), Ptr::to(&mut range.call::<usize>(825, 1100)), Ptr::to(&mut WordOperationTyper::<64>::add(Ptr::to(&mut constant.call::<usize>(812)), range1.p(), self.zone()))));
                if !gtest_ar.to_bool() {
                    rt::object!(t = Message::construct());
                    rt::object!(
                        t_2 = AssertHelper::construct(
                            TestPartResultType::NonFatalFailure,
                            c"../../test/unittests/compiler/turboshaft/turboshaft-typer-unittest.cc".p(),
                            117,
                            gtest_ar.failure_message()
                        )
                    );
                    t_2.assign(t);
                }
            }
            {
                rt::object!(AssertionResult, mut gtest_ar = cmp_helper_le::<64>(c"Range(max - 90, 184)".p(), c"WordOperationTyper<TestFixture::Bits>::Add(range1, Constant(max - 103), this->zone())".p(), Ptr::to(&mut range.call::<usize>(usize::MAX - 90, 184)), Ptr::to(&mut WordOperationTyper::<64>::add(range1.p(), Ptr::to(&mut constant.call::<usize>(usize::MAX - 103)), self.zone()))));
                if !gtest_ar.to_bool() {
                    rt::object!(t = Message::construct());
                    rt::object!(
                        t_2 = AssertHelper::construct(
                            TestPartResultType::NonFatalFailure,
                            c"../../test/unittests/compiler/turboshaft/turboshaft-typer-unittest.cc".p(),
                            118,
                            gtest_ar.failure_message()
                        )
                    );
                    t_2.assign(t);
                }
            }
            {
                rt::object!(AssertionResult, mut gtest_ar = cmp_helper_le::<64>(c"Range(max - 90, 184)".p(), c"WordOperationTyper<TestFixture::Bits>::Add(Constant(max - 103), range1, this->zone())".p(), Ptr::to(&mut range.call::<usize>(usize::MAX - 90, 184)), Ptr::to(&mut WordOperationTyper::<64>::add(Ptr::to(&mut constant.call::<usize>(usize::MAX - 103)), range1.p(), self.zone()))));
                if !gtest_ar.to_bool() {
                    rt::object!(t = Message::construct());
                    rt::object!(
                        t_2 = AssertHelper::construct(
                            TestPartResultType::NonFatalFailure,
                            c"../../test/unittests/compiler/turboshaft/turboshaft-typer-unittest.cc".p(),
                            118,
                            gtest_ar.failure_message()
                        )
                    );
                    t_2.assign(t);
                }
            }
            {
                rt::object!(AssertionResult, mut gtest_ar = cmp_helper_le::<64>(c"Range(7, 282)".p(), c"WordOperationTyper<TestFixture::Bits>::Add(range1, Constant(max - 5), this->zone())".p(), Ptr::to(&mut range.call::<usize>(7, 282)), Ptr::to(&mut WordOperationTyper::<64>::add(range1.p(), Ptr::to(&mut constant.call::<usize>(usize::MAX - 5)), self.zone()))));
                if !gtest_ar.to_bool() {
                    rt::object!(t = Message::construct());
                    rt::object!(
                        t_2 = AssertHelper::construct(
                            TestPartResultType::NonFatalFailure,
                            c"../../test/unittests/compiler/turboshaft/turboshaft-typer-unittest.cc".p(),
                            119,
                            gtest_ar.failure_message()
                        )
                    );
                    t_2.assign(t);
                }
            }
            {
                rt::object!(AssertionResult, mut gtest_ar = cmp_helper_le::<64>(c"Range(7, 282)".p(), c"WordOperationTyper<TestFixture::Bits>::Add(Constant(max - 5), range1, this->zone())".p(), Ptr::to(&mut range.call::<usize>(7, 282)), Ptr::to(&mut WordOperationTyper::<64>::add(Ptr::to(&mut constant.call::<usize>(usize::MAX - 5)), range1.p(), self.zone()))));
                if !gtest_ar.to_bool() {
                    rt::object!(t = Message::construct());
                    rt::object!(
                        t_2 = AssertHelper::construct(
                            TestPartResultType::NonFatalFailure,
                            c"../../test/unittests/compiler/turboshaft/turboshaft-typer-unittest.cc".p(),
                            119,
                            gtest_ar.failure_message()
                        )
                    );
                    t_2.assign(t);
                }
            }
            {
                rt::object!(AssertionResult, mut gtest_ar = cmp_helper_le::<64>(c"Range(12, 287)".p(), c"WordOperationTyper<TestFixture::Bits>::Add(range1, Constant(max), this->zone())".p(), Ptr::to(&mut range.call::<usize>(12, 287)), Ptr::to(&mut WordOperationTyper::<64>::add(range1.p(), Ptr::to(&mut constant.call(max)), self.zone()))));
                if !gtest_ar.to_bool() {
                    rt::object!(t = Message::construct());
                    rt::object!(
                        t_2 = AssertHelper::construct(
                            TestPartResultType::NonFatalFailure,
                            c"../../test/unittests/compiler/turboshaft/turboshaft-typer-unittest.cc".p(),
                            120,
                            gtest_ar.failure_message()
                        )
                    );
                    t_2.assign(t);
                }
            }
            {
                rt::object!(AssertionResult, mut gtest_ar = cmp_helper_le::<64>(c"Range(12, 287)".p(), c"WordOperationTyper<TestFixture::Bits>::Add(Constant(max), range1, this->zone())".p(), Ptr::to(&mut range.call::<usize>(12, 287)), Ptr::to(&mut WordOperationTyper::<64>::add(Ptr::to(&mut constant.call(max)), range1.p(), self.zone()))));
                if !gtest_ar.to_bool() {
                    rt::object!(t = Message::construct());
                    rt::object!(
                        t_2 = AssertHelper::construct(
                            TestPartResultType::NonFatalFailure,
                            c"../../test/unittests/compiler/turboshaft/turboshaft-typer-unittest.cc".p(),
                            120,
                            gtest_ar.failure_message()
                        )
                    );
                    t_2.assign(t);
                }
            }
            // [a, b](wrapping) + c
            let range2 = range.call::<usize>(usize::MAX - 100, 70);
            {
                rt::object!(AssertionResult, mut gtest_ar = cmp_helper_le::<64>(c"range2".p(), c"WordOperationTyper<TestFixture::Bits>::Add(range2, Constant(0), this->zone())".p(), range2.p(), Ptr::to(&mut WordOperationTyper::<64>::add(range2.p(), Ptr::to(&mut constant.call::<usize>(0)), self.zone()))));
                if !gtest_ar.to_bool() {
                    rt::object!(t = Message::construct());
                    rt::object!(
                        t_2 = AssertHelper::construct(
                            TestPartResultType::NonFatalFailure,
                            c"../../test/unittests/compiler/turboshaft/turboshaft-typer-unittest.cc".p(),
                            123,
                            gtest_ar.failure_message()
                        )
                    );
                    t_2.assign(t);
                }
            }
            {
                rt::object!(AssertionResult, mut gtest_ar = cmp_helper_le::<64>(c"range2".p(), c"WordOperationTyper<TestFixture::Bits>::Add(Constant(0), range2, this->zone())".p(), range2.p(), Ptr::to(&mut WordOperationTyper::<64>::add(Ptr::to(&mut constant.call::<usize>(0)), range2.p(), self.zone()))));
                if !gtest_ar.to_bool() {
                    rt::object!(t = Message::construct());
                    rt::object!(
                        t_2 = AssertHelper::construct(
                            TestPartResultType::NonFatalFailure,
                            c"../../test/unittests/compiler/turboshaft/turboshaft-typer-unittest.cc".p(),
                            123,
                            gtest_ar.failure_message()
                        )
                    );
                    t_2.assign(t);
                }
            }
            {
                rt::object!(AssertionResult, mut gtest_ar = cmp_helper_le::<64>(c"Range(max - 86, 84)".p(), c"WordOperationTyper<TestFixture::Bits>::Add(range2, Constant(14), this->zone())".p(), Ptr::to(&mut range.call::<usize>(usize::MAX - 86, 84)), Ptr::to(&mut WordOperationTyper::<64>::add(range2.p(), Ptr::to(&mut constant.call::<usize>(14)), self.zone()))));
                if !gtest_ar.to_bool() {
                    rt::object!(t = Message::construct());
                    rt::object!(
                        t_2 = AssertHelper::construct(
                            TestPartResultType::NonFatalFailure,
                            c"../../test/unittests/compiler/turboshaft/turboshaft-typer-unittest.cc".p(),
                            124,
                            gtest_ar.failure_message()
                        )
                    );
                    t_2.assign(t);
                }
            }
            {
                rt::object!(AssertionResult, mut gtest_ar = cmp_helper_le::<64>(c"Range(max - 86, 84)".p(), c"WordOperationTyper<TestFixture::Bits>::Add(Constant(14), range2, this->zone())".p(), Ptr::to(&mut range.call::<usize>(usize::MAX - 86, 84)), Ptr::to(&mut WordOperationTyper::<64>::add(Ptr::to(&mut constant.call::<usize>(14)), range2.p(), self.zone()))));
                if !gtest_ar.to_bool() {
                    rt::object!(t = Message::construct());
                    rt::object!(
                        t_2 = AssertHelper::construct(
                            TestPartResultType::NonFatalFailure,
                            c"../../test/unittests/compiler/turboshaft/turboshaft-typer-unittest.cc".p(),
                            124,
                            gtest_ar.failure_message()
                        )
                    );
                    t_2.assign(t);
                }
            }
            {
                rt::object!(AssertionResult, mut gtest_ar = cmp_helper_le::<64>(c"Range(0, 171)".p(), c"WordOperationTyper<TestFixture::Bits>::Add(range2, Constant(101), this->zone())".p(), Ptr::to(&mut range.call::<usize>(0, 171)), Ptr::to(&mut WordOperationTyper::<64>::add(range2.p(), Ptr::to(&mut constant.call::<usize>(101)), self.zone()))));
                if !gtest_ar.to_bool() {
                    rt::object!(t = Message::construct());
                    rt::object!(
                        t_2 = AssertHelper::construct(
                            TestPartResultType::NonFatalFailure,
                            c"../../test/unittests/compiler/turboshaft/turboshaft-typer-unittest.cc".p(),
                            125,
                            gtest_ar.failure_message()
                        )
                    );
                    t_2.assign(t);
                }
            }
            {
                rt::object!(AssertionResult, mut gtest_ar = cmp_helper_le::<64>(c"Range(0, 171)".p(), c"WordOperationTyper<TestFixture::Bits>::Add(Constant(101), range2, this->zone())".p(), Ptr::to(&mut range.call::<usize>(0, 171)), Ptr::to(&mut WordOperationTyper::<64>::add(Ptr::to(&mut constant.call::<usize>(101)), range2.p(), self.zone()))));
                if !gtest_ar.to_bool() {
                    rt::object!(t = Message::construct());
                    rt::object!(
                        t_2 = AssertHelper::construct(
                            TestPartResultType::NonFatalFailure,
                            c"../../test/unittests/compiler/turboshaft/turboshaft-typer-unittest.cc".p(),
                            125,
                            gtest_ar.failure_message()
                        )
                    );
                    t_2.assign(t);
                }
            }
            {
                rt::object!(AssertionResult, mut gtest_ar = cmp_helper_le::<64>(c"Range(99, 270)".p(), c"WordOperationTyper<TestFixture::Bits>::Add(range2, Constant(200), this->zone())".p(), Ptr::to(&mut range.call::<usize>(99, 270)), Ptr::to(&mut WordOperationTyper::<64>::add(range2.p(), Ptr::to(&mut constant.call::<usize>(200)), self.zone()))));
                if !gtest_ar.to_bool() {
                    rt::object!(t = Message::construct());
                    rt::object!(
                        t_2 = AssertHelper::construct(
                            TestPartResultType::NonFatalFailure,
                            c"../../test/unittests/compiler/turboshaft/turboshaft-typer-unittest.cc".p(),
                            126,
                            gtest_ar.failure_message()
                        )
                    );
                    t_2.assign(t);
                }
            }
            {
                rt::object!(AssertionResult, mut gtest_ar = cmp_helper_le::<64>(c"Range(99, 270)".p(), c"WordOperationTyper<TestFixture::Bits>::Add(Constant(200), range2, this->zone())".p(), Ptr::to(&mut range.call::<usize>(99, 270)), Ptr::to(&mut WordOperationTyper::<64>::add(Ptr::to(&mut constant.call::<usize>(200)), range2.p(), self.zone()))));
                if !gtest_ar.to_bool() {
                    rt::object!(t = Message::construct());
                    rt::object!(
                        t_2 = AssertHelper::construct(
                            TestPartResultType::NonFatalFailure,
                            c"../../test/unittests/compiler/turboshaft/turboshaft-typer-unittest.cc".p(),
                            126,
                            gtest_ar.failure_message()
                        )
                    );
                    t_2.assign(t);
                }
            }
            {
                rt::object!(AssertionResult, mut gtest_ar = cmp_helper_le::<64>(c"Range(max - 101, 69)".p(), c"WordOperationTyper<TestFixture::Bits>::Add(range2, Constant(max), this->zone())".p(), Ptr::to(&mut range.call::<usize>(usize::MAX - 101, 69)), Ptr::to(&mut WordOperationTyper::<64>::add(range2.p(), Ptr::to(&mut constant.call(max)), self.zone()))));
                if !gtest_ar.to_bool() {
                    rt::object!(t = Message::construct());
                    rt::object!(
                        t_2 = AssertHelper::construct(
                            TestPartResultType::NonFatalFailure,
                            c"../../test/unittests/compiler/turboshaft/turboshaft-typer-unittest.cc".p(),
                            127,
                            gtest_ar.failure_message()
                        )
                    );
                    t_2.assign(t);
                }
            }
            rt::object!(AssertionResult, mut gtest_ar = cmp_helper_le::<64>(c"Range(max - 101, 69)".p(), c"WordOperationTyper<TestFixture::Bits>::Add(Constant(max), range2, this->zone())".p(), Ptr::to(&mut range.call::<usize>(usize::MAX - 101, 69)), Ptr::to(&mut WordOperationTyper::<64>::add(Ptr::to(&mut constant.call(max)), range2.p(), self.zone()))));
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/compiler/turboshaft/turboshaft-typer-unittest.cc".p(),
                        127,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        // Adding sets.
        {
            // {y1, ..., ym} + {x1, ..., xn}
            let set1 = set.call(initializer_list::<usize>::of(&[0, 87]));
            {
                rt::object!(AssertionResult, mut gtest_ar = cmp_helper_le::<64>(c"Set({0, 87, (87 + 87)})".p(), c"WordOperationTyper<TestFixture::Bits>::Add(set1, set1, this->zone())".p(), Ptr::to(&mut set.call(initializer_list::of(&[0, 87, (87i32 + 87) as usize]))), Ptr::to(&mut WordOperationTyper::<64>::add(set1.p(), set1.p(), self.zone()))));
                if !gtest_ar.to_bool() {
                    rt::object!(t = Message::construct());
                    rt::object!(
                        t_2 = AssertHelper::construct(
                            TestPartResultType::NonFatalFailure,
                            c"../../test/unittests/compiler/turboshaft/turboshaft-typer-unittest.cc".p(),
                            134,
                            gtest_ar.failure_message()
                        )
                    );
                    t_2.assign(t);
                }
            }
            {
                rt::object!(AssertionResult, mut gtest_ar = cmp_helper_le::<64>(c"Set({0, 87, (87 + 87)})".p(), c"WordOperationTyper<TestFixture::Bits>::Add(set1, set1, this->zone())".p(), Ptr::to(&mut set.call(initializer_list::of(&[0, 87, (87i32 + 87) as usize]))), Ptr::to(&mut WordOperationTyper::<64>::add(set1.p(), set1.p(), self.zone()))));
                if !gtest_ar.to_bool() {
                    rt::object!(t = Message::construct());
                    rt::object!(
                        t_2 = AssertHelper::construct(
                            TestPartResultType::NonFatalFailure,
                            c"../../test/unittests/compiler/turboshaft/turboshaft-typer-unittest.cc".p(),
                            134,
                            gtest_ar.failure_message()
                        )
                    );
                    t_2.assign(t);
                }
            }
            {
                rt::object!(AssertionResult, mut gtest_ar = cmp_helper_le::<64>(c"Set({3, 4, 5, 90, 91})".p(), c"WordOperationTyper<TestFixture::Bits>::Add(set1, Set({3, 4, 5}), this->zone())".p(), Ptr::to(&mut set.call(initializer_list::<usize>::of(&[3, 4, 5, 90, 91]))), Ptr::to(&mut WordOperationTyper::<64>::add(set1.p(), Ptr::to(&mut set.call(initializer_list::<usize>::of(&[3, 4, 5]))), self.zone()))));
                if !gtest_ar.to_bool() {
                    rt::object!(t = Message::construct());
                    rt::object!(
                        t_2 = AssertHelper::construct(
                            TestPartResultType::NonFatalFailure,
                            c"../../test/unittests/compiler/turboshaft/turboshaft-typer-unittest.cc".p(),
                            135,
                            gtest_ar.failure_message()
                        )
                    );
                    t_2.assign(t);
                }
            }
            {
                rt::object!(AssertionResult, mut gtest_ar = cmp_helper_le::<64>(c"Set({3, 4, 5, 90, 91})".p(), c"WordOperationTyper<TestFixture::Bits>::Add(Set({3, 4, 5}), set1, this->zone())".p(), Ptr::to(&mut set.call(initializer_list::<usize>::of(&[3, 4, 5, 90, 91]))), Ptr::to(&mut WordOperationTyper::<64>::add(Ptr::to(&mut set.call(initializer_list::<usize>::of(&[3, 4, 5]))), set1.p(), self.zone()))));
                if !gtest_ar.to_bool() {
                    rt::object!(t = Message::construct());
                    rt::object!(
                        t_2 = AssertHelper::construct(
                            TestPartResultType::NonFatalFailure,
                            c"../../test/unittests/compiler/turboshaft/turboshaft-typer-unittest.cc".p(),
                            135,
                            gtest_ar.failure_message()
                        )
                    );
                    t_2.assign(t);
                }
            }
            {
                rt::object!(AssertionResult, mut gtest_ar = cmp_helper_le::<64>(c"Set({3, 7, 11, 90, 94, 98, 114, 201})".p(), c"WordOperationTyper<TestFixture::Bits>::Add(set1, Set({3, 7, 11, 114}), this->zone())".p(), Ptr::to(&mut set.call(initializer_list::<usize>::of(&[3, 7, 11, 90, 94, 98, 114, 201]))), Ptr::to(&mut WordOperationTyper::<64>::add(set1.p(), Ptr::to(&mut set.call(initializer_list::<usize>::of(&[3, 7, 11, 114]))), self.zone()))));
                if !gtest_ar.to_bool() {
                    rt::object!(t = Message::construct());
                    rt::object!(
                        t_2 = AssertHelper::construct(
                            TestPartResultType::NonFatalFailure,
                            c"../../test/unittests/compiler/turboshaft/turboshaft-typer-unittest.cc".p(),
                            137,
                            gtest_ar.failure_message()
                        )
                    );
                    t_2.assign(t);
                }
            }
            {
                rt::object!(AssertionResult, mut gtest_ar = cmp_helper_le::<64>(c"Set({3, 7, 11, 90, 94, 98, 114, 201})".p(), c"WordOperationTyper<TestFixture::Bits>::Add(Set({3, 7, 11, 114}), set1, this->zone())".p(), Ptr::to(&mut set.call(initializer_list::<usize>::of(&[3, 7, 11, 90, 94, 98, 114, 201]))), Ptr::to(&mut WordOperationTyper::<64>::add(Ptr::to(&mut set.call(initializer_list::<usize>::of(&[3, 7, 11, 114]))), set1.p(), self.zone()))));
                if !gtest_ar.to_bool() {
                    rt::object!(t = Message::construct());
                    rt::object!(
                        t_2 = AssertHelper::construct(
                            TestPartResultType::NonFatalFailure,
                            c"../../test/unittests/compiler/turboshaft/turboshaft-typer-unittest.cc".p(),
                            137,
                            gtest_ar.failure_message()
                        )
                    );
                    t_2.assign(t);
                }
            }
            {
                rt::object!(AssertionResult, mut gtest_ar = cmp_helper_le::<64>(c"Set({0, 1, 86, 87, 88, 174, 200, 287, max})".p(), c"WordOperationTyper<TestFixture::Bits>::Add(set1, Set({0, 1, 87, 200, max}), this->zone())".p(), Ptr::to(&mut set.call(initializer_list::of(&[0, 1, 86, 87, 88, 174, 200, 287, max]))), Ptr::to(&mut WordOperationTyper::<64>::add(set1.p(), Ptr::to(&mut set.call(initializer_list::of(&[0, 1, 87, 200, max]))), self.zone()))));
                if !gtest_ar.to_bool() {
                    rt::object!(t = Message::construct());
                    rt::object!(
                        t_2 = AssertHelper::construct(
                            TestPartResultType::NonFatalFailure,
                            c"../../test/unittests/compiler/turboshaft/turboshaft-typer-unittest.cc".p(),
                            139,
                            gtest_ar.failure_message()
                        )
                    );
                    t_2.assign(t);
                }
            }
            {
                rt::object!(AssertionResult, mut gtest_ar = cmp_helper_le::<64>(c"Set({0, 1, 86, 87, 88, 174, 200, 287, max})".p(), c"WordOperationTyper<TestFixture::Bits>::Add(Set({0, 1, 87, 200, max}), set1, this->zone())".p(), Ptr::to(&mut set.call(initializer_list::of(&[0, 1, 86, 87, 88, 174, 200, 287, max]))), Ptr::to(&mut WordOperationTyper::<64>::add(Ptr::to(&mut set.call(initializer_list::of(&[0, 1, 87, 200, max]))), set1.p(), self.zone()))));
                if !gtest_ar.to_bool() {
                    rt::object!(t = Message::construct());
                    rt::object!(
                        t_2 = AssertHelper::construct(
                            TestPartResultType::NonFatalFailure,
                            c"../../test/unittests/compiler/turboshaft/turboshaft-typer-unittest.cc".p(),
                            139,
                            gtest_ar.failure_message()
                        )
                    );
                    t_2.assign(t);
                }
            }
            {
                rt::object!(AssertionResult, mut gtest_ar = cmp_helper_le::<64>(c"Set({0, 77, 86, max - 86, max - 9, max})".p(), c"WordOperationTyper<TestFixture::Bits>::Add(set1, Set({max - 86, max - 9, max}), this->zone())".p(), Ptr::to(&mut set.call(initializer_list::of(&[0, 77, 86, usize::MAX - 86, usize::MAX - 9, max]))), Ptr::to(&mut WordOperationTyper::<64>::add(set1.p(), Ptr::to(&mut set.call(initializer_list::of(&[usize::MAX - 86, usize::MAX - 9, max]))), self.zone()))));
                if !gtest_ar.to_bool() {
                    rt::object!(t = Message::construct());
                    rt::object!(
                        t_2 = AssertHelper::construct(
                            TestPartResultType::NonFatalFailure,
                            c"../../test/unittests/compiler/turboshaft/turboshaft-typer-unittest.cc".p(),
                            141,
                            gtest_ar.failure_message()
                        )
                    );
                    t_2.assign(t);
                }
            }
            {
                rt::object!(AssertionResult, mut gtest_ar = cmp_helper_le::<64>(c"Set({0, 77, 86, max - 86, max - 9, max})".p(), c"WordOperationTyper<TestFixture::Bits>::Add(Set({max - 86, max - 9, max}), set1, this->zone())".p(), Ptr::to(&mut set.call(initializer_list::of(&[0, 77, 86, usize::MAX - 86, usize::MAX - 9, max]))), Ptr::to(&mut WordOperationTyper::<64>::add(Ptr::to(&mut set.call(initializer_list::of(&[usize::MAX - 86, usize::MAX - 9, max]))), set1.p(), self.zone()))));
                if !gtest_ar.to_bool() {
                    rt::object!(t = Message::construct());
                    rt::object!(
                        t_2 = AssertHelper::construct(
                            TestPartResultType::NonFatalFailure,
                            c"../../test/unittests/compiler/turboshaft/turboshaft-typer-unittest.cc".p(),
                            141,
                            gtest_ar.failure_message()
                        )
                    );
                    t_2.assign(t);
                }
            }
            // [a, b](non-wrapping) + {x1, ..., xn}
            let range1 = range.call::<usize>(400, 991);
            {
                rt::object!(AssertionResult, mut gtest_ar = cmp_helper_le::<64>(c"Range(400, 1046)".p(), c"WordOperationTyper<TestFixture::Bits>::Add(range1, Set({0, 55}), this->zone())".p(), Ptr::to(&mut range.call::<usize>(400, 1046)), Ptr::to(&mut WordOperationTyper::<64>::add(range1.p(), Ptr::to(&mut set.call(initializer_list::<usize>::of(&[0, 55]))), self.zone()))));
                if !gtest_ar.to_bool() {
                    rt::object!(t = Message::construct());
                    rt::object!(
                        t_2 = AssertHelper::construct(
                            TestPartResultType::NonFatalFailure,
                            c"../../test/unittests/compiler/turboshaft/turboshaft-typer-unittest.cc".p(),
                            144,
                            gtest_ar.failure_message()
                        )
                    );
                    t_2.assign(t);
                }
            }
            {
                rt::object!(AssertionResult, mut gtest_ar = cmp_helper_le::<64>(c"Range(400, 1046)".p(), c"WordOperationTyper<TestFixture::Bits>::Add(Set({0, 55}), range1, this->zone())".p(), Ptr::to(&mut range.call::<usize>(400, 1046)), Ptr::to(&mut WordOperationTyper::<64>::add(Ptr::to(&mut set.call(initializer_list::<usize>::of(&[0, 55]))), range1.p(), self.zone()))));
                if !gtest_ar.to_bool() {
                    rt::object!(t = Message::construct());
                    rt::object!(
                        t_2 = AssertHelper::construct(
                            TestPartResultType::NonFatalFailure,
                            c"../../test/unittests/compiler/turboshaft/turboshaft-typer-unittest.cc".p(),
                            144,
                            gtest_ar.failure_message()
                        )
                    );
                    t_2.assign(t);
                }
            }
            {
                rt::object!(AssertionResult, mut gtest_ar = cmp_helper_le::<64>(c"Range(449, 101000)".p(), c"WordOperationTyper<TestFixture::Bits>::Add(range1, Set({49, 110, 100009}), this->zone())".p(), Ptr::to(&mut range.call::<usize>(449, 101000)), Ptr::to(&mut WordOperationTyper::<64>::add(range1.p(), Ptr::to(&mut set.call(initializer_list::<usize>::of(&[49, 110, 100009]))), self.zone()))));
                if !gtest_ar.to_bool() {
                    rt::object!(t = Message::construct());
                    rt::object!(
                        t_2 = AssertHelper::construct(
                            TestPartResultType::NonFatalFailure,
                            c"../../test/unittests/compiler/turboshaft/turboshaft-typer-unittest.cc".p(),
                            145,
                            gtest_ar.failure_message()
                        )
                    );
                    t_2.assign(t);
                }
            }
            {
                rt::object!(AssertionResult, mut gtest_ar = cmp_helper_le::<64>(c"Range(449, 101000)".p(), c"WordOperationTyper<TestFixture::Bits>::Add(Set({49, 110, 100009}), range1, this->zone())".p(), Ptr::to(&mut range.call::<usize>(449, 101000)), Ptr::to(&mut WordOperationTyper::<64>::add(Ptr::to(&mut set.call(initializer_list::<usize>::of(&[49, 110, 100009]))), range1.p(), self.zone()))));
                if !gtest_ar.to_bool() {
                    rt::object!(t = Message::construct());
                    rt::object!(
                        t_2 = AssertHelper::construct(
                            TestPartResultType::NonFatalFailure,
                            c"../../test/unittests/compiler/turboshaft/turboshaft-typer-unittest.cc".p(),
                            145,
                            gtest_ar.failure_message()
                        )
                    );
                    t_2.assign(t);
                }
            }
            {
                rt::object!(AssertionResult, mut gtest_ar = cmp_helper_le_slices::<64>(c"Slices({Range(0, 40), Range(512, 1103), Range(max - 9694, max)})".p(), c"WordOperationTyper<TestFixture::Bits>::Add(range1, Set({112, max - 10094, max - 950}), this->zone())".p(), Ptr::to(&mut rt::scoped(Slices::new(initializer_list::of(&[range.call::<usize>(0, 40), range.call::<usize>(512, 1103), range.call::<usize>(usize::MAX - 9694, max)]))).0), Ptr::to(&mut WordOperationTyper::<64>::add(range1.p(), Ptr::to(&mut set.call(initializer_list::<usize>::of(&[112, usize::MAX - 10094, usize::MAX - 950]))), self.zone()))));
                if !gtest_ar.to_bool() {
                    rt::object!(t = Message::construct());
                    rt::object!(
                        t_2 = AssertHelper::construct(
                            TestPartResultType::NonFatalFailure,
                            c"../../test/unittests/compiler/turboshaft/turboshaft-typer-unittest.cc".p(),
                            148,
                            gtest_ar.failure_message()
                        )
                    );
                    t_2.assign(t);
                }
            }
            {
                rt::object!(AssertionResult, mut gtest_ar = cmp_helper_le_slices::<64>(c"Slices({Range(0, 40), Range(512, 1103), Range(max - 9694, max)})".p(), c"WordOperationTyper<TestFixture::Bits>::Add(Set({112, max - 10094, max - 950}), range1, this->zone())".p(), Ptr::to(&mut rt::scoped(Slices::new(initializer_list::of(&[range.call::<usize>(0, 40), range.call::<usize>(512, 1103), range.call::<usize>(usize::MAX - 9694, max)]))).0), Ptr::to(&mut WordOperationTyper::<64>::add(Ptr::to(&mut set.call(initializer_list::<usize>::of(&[112, usize::MAX - 10094, usize::MAX - 950]))), range1.p(), self.zone()))));
                if !gtest_ar.to_bool() {
                    rt::object!(t = Message::construct());
                    rt::object!(
                        t_2 = AssertHelper::construct(
                            TestPartResultType::NonFatalFailure,
                            c"../../test/unittests/compiler/turboshaft/turboshaft-typer-unittest.cc".p(),
                            148,
                            gtest_ar.failure_message()
                        )
                    );
                    t_2.assign(t);
                }
            }
            {
                rt::object!(AssertionResult, mut gtest_ar = cmp_helper_le_slices::<64>(c"Slices({Range(512, 1103), Range(max - 450, 140)})".p(), c"WordOperationTyper<TestFixture::Bits>::Add(range1, Set({112, max - 850}), this->zone())".p(), Ptr::to(&mut rt::scoped(Slices::new(initializer_list::of(&[range.call::<usize>(512, 1103), range.call::<usize>(usize::MAX - 450, 140)]))).0), Ptr::to(&mut WordOperationTyper::<64>::add(range1.p(), Ptr::to(&mut set.call(initializer_list::<usize>::of(&[112, usize::MAX - 850]))), self.zone()))));
                if !gtest_ar.to_bool() {
                    rt::object!(t = Message::construct());
                    rt::object!(
                        t_2 = AssertHelper::construct(
                            TestPartResultType::NonFatalFailure,
                            c"../../test/unittests/compiler/turboshaft/turboshaft-typer-unittest.cc".p(),
                            150,
                            gtest_ar.failure_message()
                        )
                    );
                    t_2.assign(t);
                }
            }
            {
                rt::object!(AssertionResult, mut gtest_ar = cmp_helper_le_slices::<64>(c"Slices({Range(512, 1103), Range(max - 450, 140)})".p(), c"WordOperationTyper<TestFixture::Bits>::Add(Set({112, max - 850}), range1, this->zone())".p(), Ptr::to(&mut rt::scoped(Slices::new(initializer_list::of(&[range.call::<usize>(512, 1103), range.call::<usize>(usize::MAX - 450, 140)]))).0), Ptr::to(&mut WordOperationTyper::<64>::add(Ptr::to(&mut set.call(initializer_list::<usize>::of(&[112, usize::MAX - 850]))), range1.p(), self.zone()))));
                if !gtest_ar.to_bool() {
                    rt::object!(t = Message::construct());
                    rt::object!(
                        t_2 = AssertHelper::construct(
                            TestPartResultType::NonFatalFailure,
                            c"../../test/unittests/compiler/turboshaft/turboshaft-typer-unittest.cc".p(),
                            150,
                            gtest_ar.failure_message()
                        )
                    );
                    t_2.assign(t);
                }
            }
            {
                rt::object!(AssertionResult, mut gtest_ar = cmp_helper_le::<64>(c"Range(396, 990)".p(), c"WordOperationTyper<TestFixture::Bits>::Add(range1, Set({max - 3, max - 1, max}), this->zone())".p(), Ptr::to(&mut range.call::<usize>(396, 990)), Ptr::to(&mut WordOperationTyper::<64>::add(range1.p(), Ptr::to(&mut set.call(initializer_list::of(&[usize::MAX - 3, usize::MAX - 1, max]))), self.zone()))));
                if !gtest_ar.to_bool() {
                    rt::object!(t = Message::construct());
                    rt::object!(
                        t_2 = AssertHelper::construct(
                            TestPartResultType::NonFatalFailure,
                            c"../../test/unittests/compiler/turboshaft/turboshaft-typer-unittest.cc".p(),
                            151,
                            gtest_ar.failure_message()
                        )
                    );
                    t_2.assign(t);
                }
            }
            {
                rt::object!(AssertionResult, mut gtest_ar = cmp_helper_le::<64>(c"Range(396, 990)".p(), c"WordOperationTyper<TestFixture::Bits>::Add(Set({max - 3, max - 1, max}), range1, this->zone())".p(), Ptr::to(&mut range.call::<usize>(396, 990)), Ptr::to(&mut WordOperationTyper::<64>::add(Ptr::to(&mut set.call(initializer_list::of(&[usize::MAX - 3, usize::MAX - 1, max]))), range1.p(), self.zone()))));
                if !gtest_ar.to_bool() {
                    rt::object!(t = Message::construct());
                    rt::object!(
                        t_2 = AssertHelper::construct(
                            TestPartResultType::NonFatalFailure,
                            c"../../test/unittests/compiler/turboshaft/turboshaft-typer-unittest.cc".p(),
                            151,
                            gtest_ar.failure_message()
                        )
                    );
                    t_2.assign(t);
                }
            }
            // [a,b](wrapping) + {x1, ..., xn}
            let range2 = range.call::<usize>(usize::MAX - 30, 82);
            {
                rt::object!(AssertionResult, mut gtest_ar = cmp_helper_le_slices::<64>(c"Slices({Range(max - 30, 82), Range(max - 10, 102)})".p(), c"WordOperationTyper<TestFixture::Bits>::Add(range2, Set({0, 20}), this->zone())".p(), Ptr::to(&mut rt::scoped(Slices::new(initializer_list::of(&[range.call::<usize>(usize::MAX - 30, 82), range.call::<usize>(usize::MAX - 10, 102)]))).0), Ptr::to(&mut WordOperationTyper::<64>::add(range2.p(), Ptr::to(&mut set.call(initializer_list::<usize>::of(&[0, 20]))), self.zone()))));
                if !gtest_ar.to_bool() {
                    rt::object!(t = Message::construct());
                    rt::object!(
                        t_2 = AssertHelper::construct(
                            TestPartResultType::NonFatalFailure,
                            c"../../test/unittests/compiler/turboshaft/turboshaft-typer-unittest.cc".p(),
                            155,
                            gtest_ar.failure_message()
                        )
                    );
                    t_2.assign(t);
                }
            }
            {
                rt::object!(AssertionResult, mut gtest_ar = cmp_helper_le_slices::<64>(c"Slices({Range(max - 30, 82), Range(max - 10, 102)})".p(), c"WordOperationTyper<TestFixture::Bits>::Add(Set({0, 20}), range2, this->zone())".p(), Ptr::to(&mut rt::scoped(Slices::new(initializer_list::of(&[range.call::<usize>(usize::MAX - 30, 82), range.call::<usize>(usize::MAX - 10, 102)]))).0), Ptr::to(&mut WordOperationTyper::<64>::add(Ptr::to(&mut set.call(initializer_list::<usize>::of(&[0, 20]))), range2.p(), self.zone()))));
                if !gtest_ar.to_bool() {
                    rt::object!(t = Message::construct());
                    rt::object!(
                        t_2 = AssertHelper::construct(
                            TestPartResultType::NonFatalFailure,
                            c"../../test/unittests/compiler/turboshaft/turboshaft-typer-unittest.cc".p(),
                            155,
                            gtest_ar.failure_message()
                        )
                    );
                    t_2.assign(t);
                }
            }
            {
                rt::object!(AssertionResult, mut gtest_ar = cmp_helper_le_slices::<64>(c"Slices({Range(max - 10, 101), Range(0, 112), Range(1, 114), Range(max - 31, 81)})".p(), c"WordOperationTyper<TestFixture::Bits>::Add(range2, Set({20, 30, 32, max}), this->zone())".p(), Ptr::to(&mut rt::scoped(Slices::new(initializer_list::of(&[range.call::<usize>(usize::MAX - 10, 101), range.call::<usize>(0, 112), range.call::<usize>(1, 114), range.call::<usize>(usize::MAX - 31, 81)]))).0), Ptr::to(&mut WordOperationTyper::<64>::add(range2.p(), Ptr::to(&mut set.call(initializer_list::of(&[20, 30, 32, max]))), self.zone()))));
                if !gtest_ar.to_bool() {
                    rt::object!(t = Message::construct());
                    rt::object!(
                        t_2 = AssertHelper::construct(
                            TestPartResultType::NonFatalFailure,
                            c"../../test/unittests/compiler/turboshaft/turboshaft-typer-unittest.cc".p(),
                            158,
                            gtest_ar.failure_message()
                        )
                    );
                    t_2.assign(t);
                }
            }
            {
                rt::object!(AssertionResult, mut gtest_ar = cmp_helper_le_slices::<64>(c"Slices({Range(max - 10, 101), Range(0, 112), Range(1, 114), Range(max - 31, 81)})".p(), c"WordOperationTyper<TestFixture::Bits>::Add(Set({20, 30, 32, max}), range2, this->zone())".p(), Ptr::to(&mut rt::scoped(Slices::new(initializer_list::of(&[range.call::<usize>(usize::MAX - 10, 101), range.call::<usize>(0, 112), range.call::<usize>(1, 114), range.call::<usize>(usize::MAX - 31, 81)]))).0), Ptr::to(&mut WordOperationTyper::<64>::add(Ptr::to(&mut set.call(initializer_list::of(&[20, 30, 32, max]))), range2.p(), self.zone()))));
                if !gtest_ar.to_bool() {
                    rt::object!(t = Message::construct());
                    rt::object!(
                        t_2 = AssertHelper::construct(
                            TestPartResultType::NonFatalFailure,
                            c"../../test/unittests/compiler/turboshaft/turboshaft-typer-unittest.cc".p(),
                            158,
                            gtest_ar.failure_message()
                        )
                    );
                    t_2.assign(t);
                }
            }
            {
                rt::object!(AssertionResult, mut gtest_ar = cmp_helper_le_slices::<64>(c"Slices({Range(969, 1082), Range(1969, 2082)})".p(), c"WordOperationTyper<TestFixture::Bits>::Add(range2, Set({1000, 2000}), this->zone())".p(), Ptr::to(&mut rt::scoped(Slices::new(initializer_list::of(&[range.call::<usize>(969, 1082), range.call::<usize>(1969, 2082)]))).0), Ptr::to(&mut WordOperationTyper::<64>::add(range2.p(), Ptr::to(&mut set.call(initializer_list::<usize>::of(&[1000, 2000]))), self.zone()))));
                if !gtest_ar.to_bool() {
                    rt::object!(t = Message::construct());
                    rt::object!(
                        t_2 = AssertHelper::construct(
                            TestPartResultType::NonFatalFailure,
                            c"../../test/unittests/compiler/turboshaft/turboshaft-typer-unittest.cc".p(),
                            160,
                            gtest_ar.failure_message()
                        )
                    );
                    t_2.assign(t);
                }
            }
            {
                rt::object!(AssertionResult, mut gtest_ar = cmp_helper_le_slices::<64>(c"Slices({Range(969, 1082), Range(1969, 2082)})".p(), c"WordOperationTyper<TestFixture::Bits>::Add(Set({1000, 2000}), range2, this->zone())".p(), Ptr::to(&mut rt::scoped(Slices::new(initializer_list::of(&[range.call::<usize>(969, 1082), range.call::<usize>(1969, 2082)]))).0), Ptr::to(&mut WordOperationTyper::<64>::add(Ptr::to(&mut set.call(initializer_list::<usize>::of(&[1000, 2000]))), range2.p(), self.zone()))));
                if !gtest_ar.to_bool() {
                    rt::object!(t = Message::construct());
                    rt::object!(
                        t_2 = AssertHelper::construct(
                            TestPartResultType::NonFatalFailure,
                            c"../../test/unittests/compiler/turboshaft/turboshaft-typer-unittest.cc".p(),
                            160,
                            gtest_ar.failure_message()
                        )
                    );
                    t_2.assign(t);
                }
            }
            {
                rt::object!(AssertionResult, mut gtest_ar = cmp_helper_le_slices::<64>(c"Slices({Range(max - 39, 73), Range(max - 33, 79)})".p(), c"WordOperationTyper<TestFixture::Bits>::Add(range2, Set({max - 8, max - 2}), this->zone())".p(), Ptr::to(&mut rt::scoped(Slices::new(initializer_list::of(&[range.call::<usize>(usize::MAX - 39, 73), range.call::<usize>(usize::MAX - 33, 79)]))).0), Ptr::to(&mut WordOperationTyper::<64>::add(range2.p(), Ptr::to(&mut set.call(initializer_list::<usize>::of(&[usize::MAX - 8, usize::MAX - 2]))), self.zone()))));
                if !gtest_ar.to_bool() {
                    rt::object!(t = Message::construct());
                    rt::object!(
                        t_2 = AssertHelper::construct(
                            TestPartResultType::NonFatalFailure,
                            c"../../test/unittests/compiler/turboshaft/turboshaft-typer-unittest.cc".p(),
                            162,
                            gtest_ar.failure_message()
                        )
                    );
                    t_2.assign(t);
                }
            }
            rt::object!(AssertionResult, mut gtest_ar = cmp_helper_le_slices::<64>(c"Slices({Range(max - 39, 73), Range(max - 33, 79)})".p(), c"WordOperationTyper<TestFixture::Bits>::Add(Set({max - 8, max - 2}), range2, this->zone())".p(), Ptr::to(&mut rt::scoped(Slices::new(initializer_list::of(&[range.call::<usize>(usize::MAX - 39, 73), range.call::<usize>(usize::MAX - 33, 79)]))).0), Ptr::to(&mut WordOperationTyper::<64>::add(Ptr::to(&mut set.call(initializer_list::<usize>::of(&[usize::MAX - 8, usize::MAX - 2]))), range2.p(), self.zone()))));
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/compiler/turboshaft/turboshaft-typer-unittest.cc".p(),
                        162,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        // Adding ranges.
        // [a, b](non-wrapping) + [c, d](non-wrapping)
        let range1 = range.call::<usize>(30, 990);
        {
            rt::object!(AssertionResult, mut gtest_ar = cmp_helper_le::<64>(c"Range(30, 992)".p(), c"WordOperationTyper<TestFixture::Bits>::Add(range1, Range(0, 2), this->zone())".p(), Ptr::to(&mut range.call::<usize>(30, 992)), Ptr::to(&mut WordOperationTyper::<64>::add(range1.p(), Ptr::to(&mut range.call::<usize>(0, 2)), self.zone()))));
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/compiler/turboshaft/turboshaft-typer-unittest.cc".p(),
                        169,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        {
            rt::object!(AssertionResult, mut gtest_ar = cmp_helper_le::<64>(c"Range(30, 992)".p(), c"WordOperationTyper<TestFixture::Bits>::Add(Range(0, 2), range1, this->zone())".p(), Ptr::to(&mut range.call::<usize>(30, 992)), Ptr::to(&mut WordOperationTyper::<64>::add(Ptr::to(&mut range.call::<usize>(0, 2)), range1.p(), self.zone()))));
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/compiler/turboshaft/turboshaft-typer-unittest.cc".p(),
                        169,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        {
            rt::object!(AssertionResult, mut gtest_ar = cmp_helper_le::<64>(c"Range(1030, 22990)".p(), c"WordOperationTyper<TestFixture::Bits>::Add(range1, Range(1000, 22000), this->zone())".p(), Ptr::to(&mut range.call::<usize>(1030, 22990)), Ptr::to(&mut WordOperationTyper::<64>::add(range1.p(), Ptr::to(&mut range.call::<usize>(1000, 22000)), self.zone()))));
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/compiler/turboshaft/turboshaft-typer-unittest.cc".p(),
                        170,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        {
            rt::object!(AssertionResult, mut gtest_ar = cmp_helper_le::<64>(c"Range(1030, 22990)".p(), c"WordOperationTyper<TestFixture::Bits>::Add(Range(1000, 22000), range1, this->zone())".p(), Ptr::to(&mut range.call::<usize>(1030, 22990)), Ptr::to(&mut WordOperationTyper::<64>::add(Ptr::to(&mut range.call::<usize>(1000, 22000)), range1.p(), self.zone()))));
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/compiler/turboshaft/turboshaft-typer-unittest.cc".p(),
                        170,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        {
            rt::object!(AssertionResult, mut gtest_ar = cmp_helper_le::<64>(c"Range(30, max - 10)".p(), c"WordOperationTyper<TestFixture::Bits>::Add(range1, Range(0, max - 1000), this->zone())".p(), Ptr::to(&mut range.call::<usize>(30, usize::MAX - 10)), Ptr::to(&mut WordOperationTyper::<64>::add(range1.p(), Ptr::to(&mut range.call::<usize>(0, usize::MAX - 1000)), self.zone()))));
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/compiler/turboshaft/turboshaft-typer-unittest.cc".p(),
                        171,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        {
            rt::object!(AssertionResult, mut gtest_ar = cmp_helper_le::<64>(c"Range(30, max - 10)".p(), c"WordOperationTyper<TestFixture::Bits>::Add(Range(0, max - 1000), range1, this->zone())".p(), Ptr::to(&mut range.call::<usize>(30, usize::MAX - 10)), Ptr::to(&mut WordOperationTyper::<64>::add(Ptr::to(&mut range.call::<usize>(0, usize::MAX - 1000)), range1.p(), self.zone()))));
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/compiler/turboshaft/turboshaft-typer-unittest.cc".p(),
                        171,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        {
            rt::object!(AssertionResult, mut gtest_ar = cmp_helper_le::<64>(c"Range(max - 770, 289)".p(), c"WordOperationTyper<TestFixture::Bits>::Add(range1, Range(max - 800, max - 700), this->zone())".p(), Ptr::to(&mut range.call::<usize>(usize::MAX - 770, 289)), Ptr::to(&mut WordOperationTyper::<64>::add(range1.p(), Ptr::to(&mut range.call::<usize>(usize::MAX - 800, usize::MAX - 700)), self.zone()))));
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/compiler/turboshaft/turboshaft-typer-unittest.cc".p(),
                        172,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        {
            rt::object!(AssertionResult, mut gtest_ar = cmp_helper_le::<64>(c"Range(max - 770, 289)".p(), c"WordOperationTyper<TestFixture::Bits>::Add(Range(max - 800, max - 700), range1, this->zone())".p(), Ptr::to(&mut range.call::<usize>(usize::MAX - 770, 289)), Ptr::to(&mut WordOperationTyper::<64>::add(Ptr::to(&mut range.call::<usize>(usize::MAX - 800, usize::MAX - 700)), range1.p(), self.zone()))));
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/compiler/turboshaft/turboshaft-typer-unittest.cc".p(),
                        172,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        {
            rt::object!(AssertionResult, mut gtest_ar = cmp_helper_le::<64>(c"Range(24, 989)".p(), c"WordOperationTyper<TestFixture::Bits>::Add(range1, Range(max - 5, max), this->zone())".p(), Ptr::to(&mut range.call::<usize>(24, 989)), Ptr::to(&mut WordOperationTyper::<64>::add(range1.p(), Ptr::to(&mut range.call::<usize>(usize::MAX - 5, max)), self.zone()))));
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/compiler/turboshaft/turboshaft-typer-unittest.cc".p(),
                        173,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        {
            rt::object!(AssertionResult, mut gtest_ar = cmp_helper_le::<64>(c"Range(24, 989)".p(), c"WordOperationTyper<TestFixture::Bits>::Add(Range(max - 5, max), range1, this->zone())".p(), Ptr::to(&mut range.call::<usize>(24, 989)), Ptr::to(&mut WordOperationTyper::<64>::add(Ptr::to(&mut range.call::<usize>(usize::MAX - 5, max)), range1.p(), self.zone()))));
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/compiler/turboshaft/turboshaft-typer-unittest.cc".p(),
                        173,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        // [a, b](wrapping) + [c, d](non-wrapping)
        let range2 = range.call::<usize>(usize::MAX - 40, 40);
        {
            rt::object!(AssertionResult, mut gtest_ar = cmp_helper_le::<64>(c"Range(max - 40, 48)".p(), c"WordOperationTyper<TestFixture::Bits>::Add(range2, Range(0, 8), this->zone())".p(), Ptr::to(&mut range.call::<usize>(usize::MAX - 40, 48)), Ptr::to(&mut WordOperationTyper::<64>::add(range2.p(), Ptr::to(&mut range.call::<usize>(0, 8)), self.zone()))));
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/compiler/turboshaft/turboshaft-typer-unittest.cc".p(),
                        176,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        {
            rt::object!(AssertionResult, mut gtest_ar = cmp_helper_le::<64>(c"Range(max - 40, 48)".p(), c"WordOperationTyper<TestFixture::Bits>::Add(Range(0, 8), range2, this->zone())".p(), Ptr::to(&mut range.call::<usize>(usize::MAX - 40, 48)), Ptr::to(&mut WordOperationTyper::<64>::add(Ptr::to(&mut range.call::<usize>(0, 8)), range2.p(), self.zone()))));
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/compiler/turboshaft/turboshaft-typer-unittest.cc".p(),
                        176,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        {
            rt::object!(AssertionResult, mut gtest_ar = cmp_helper_le::<64>(c"Range(1959, 90040)".p(), c"WordOperationTyper<TestFixture::Bits>::Add(range2, Range(2000, 90000), this->zone())".p(), Ptr::to(&mut range.call::<usize>(1959, 90040)), Ptr::to(&mut WordOperationTyper::<64>::add(range2.p(), Ptr::to(&mut range.call::<usize>(2000, 90000)), self.zone()))));
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/compiler/turboshaft/turboshaft-typer-unittest.cc".p(),
                        177,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        {
            rt::object!(AssertionResult, mut gtest_ar = cmp_helper_le::<64>(c"Range(1959, 90040)".p(), c"WordOperationTyper<TestFixture::Bits>::Add(Range(2000, 90000), range2, this->zone())".p(), Ptr::to(&mut range.call::<usize>(1959, 90040)), Ptr::to(&mut WordOperationTyper::<64>::add(Ptr::to(&mut range.call::<usize>(2000, 90000)), range2.p(), self.zone()))));
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/compiler/turboshaft/turboshaft-typer-unittest.cc".p(),
                        177,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        {
            rt::object!(AssertionResult, mut gtest_ar = cmp_helper_le::<64>(c"Range(max - 441, max - 160)".p(), c"WordOperationTyper<TestFixture::Bits>::Add(range2, Range(max - 400, max - 200), this->zone())".p(), Ptr::to(&mut range.call::<usize>(usize::MAX - 441, usize::MAX - 160)), Ptr::to(&mut WordOperationTyper::<64>::add(range2.p(), Ptr::to(&mut range.call::<usize>(usize::MAX - 400, usize::MAX - 200)), self.zone()))));
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/compiler/turboshaft/turboshaft-typer-unittest.cc".p(),
                        179,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        {
            rt::object!(AssertionResult, mut gtest_ar = cmp_helper_le::<64>(c"Range(max - 441, max - 160)".p(), c"WordOperationTyper<TestFixture::Bits>::Add(Range(max - 400, max - 200), range2, this->zone())".p(), Ptr::to(&mut range.call::<usize>(usize::MAX - 441, usize::MAX - 160)), Ptr::to(&mut WordOperationTyper::<64>::add(Ptr::to(&mut range.call::<usize>(usize::MAX - 400, usize::MAX - 200)), range2.p(), self.zone()))));
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/compiler/turboshaft/turboshaft-typer-unittest.cc".p(),
                        179,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        {
            rt::object!(AssertionResult, mut gtest_ar = cmp_helper_le::<64>(c"Range(max - 40, max - 42)".p(), c"WordOperationTyper<TestFixture::Bits>::Add(range2, Range(0, max - 82), this->zone())".p(), Ptr::to(&mut range.call::<usize>(usize::MAX - 40, usize::MAX - 42)), Ptr::to(&mut WordOperationTyper::<64>::add(range2.p(), Ptr::to(&mut range.call::<usize>(0, usize::MAX - 82)), self.zone()))));
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/compiler/turboshaft/turboshaft-typer-unittest.cc".p(),
                        180,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        {
            rt::object!(AssertionResult, mut gtest_ar = cmp_helper_le::<64>(c"Range(max - 40, max - 42)".p(), c"WordOperationTyper<TestFixture::Bits>::Add(Range(0, max - 82), range2, this->zone())".p(), Ptr::to(&mut range.call::<usize>(usize::MAX - 40, usize::MAX - 42)), Ptr::to(&mut WordOperationTyper::<64>::add(Ptr::to(&mut range.call::<usize>(0, usize::MAX - 82)), range2.p(), self.zone()))));
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/compiler/turboshaft/turboshaft-typer-unittest.cc".p(),
                        180,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        {
            rt::object!(AssertionResult, mut gtest_ar = cmp_helper_le::<64>(c"T::Any()".p(), c"WordOperationTyper<TestFixture::Bits>::Add(range2, Range(0, max - 81), this->zone())".p(), Ptr::to(&mut Word64Type::any()), Ptr::to(&mut WordOperationTyper::<64>::add(range2.p(), Ptr::to(&mut range.call::<usize>(0, usize::MAX - 81)), self.zone()))));
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/compiler/turboshaft/turboshaft-typer-unittest.cc".p(),
                        181,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        {
            rt::object!(AssertionResult, mut gtest_ar = cmp_helper_le::<64>(c"T::Any()".p(), c"WordOperationTyper<TestFixture::Bits>::Add(Range(0, max - 81), range2, this->zone())".p(), Ptr::to(&mut Word64Type::any()), Ptr::to(&mut WordOperationTyper::<64>::add(Ptr::to(&mut range.call::<usize>(0, usize::MAX - 81)), range2.p(), self.zone()))));
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/compiler/turboshaft/turboshaft-typer-unittest.cc".p(),
                        181,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        {
            rt::object!(AssertionResult, mut gtest_ar = cmp_helper_le::<64>(c"T::Any()".p(), c"WordOperationTyper<TestFixture::Bits>::Add(range2, Range(20, max - 20), this->zone())".p(), Ptr::to(&mut Word64Type::any()), Ptr::to(&mut WordOperationTyper::<64>::add(range2.p(), Ptr::to(&mut range.call::<usize>(20, usize::MAX - 20)), self.zone()))));
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/compiler/turboshaft/turboshaft-typer-unittest.cc".p(),
                        182,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        {
            rt::object!(AssertionResult, mut gtest_ar = cmp_helper_le::<64>(c"T::Any()".p(), c"WordOperationTyper<TestFixture::Bits>::Add(Range(20, max - 20), range2, this->zone())".p(), Ptr::to(&mut Word64Type::any()), Ptr::to(&mut WordOperationTyper::<64>::add(Ptr::to(&mut range.call::<usize>(20, usize::MAX - 20)), range2.p(), self.zone()))));
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/compiler/turboshaft/turboshaft-typer-unittest.cc".p(),
                        182,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        // [a, b](wrapping) + [c, d](wrapping)
        {
            rt::object!(AssertionResult, mut gtest_ar = cmp_helper_le::<64>(c"Range(max - 81, 80)".p(), c"WordOperationTyper<TestFixture::Bits>::Add(range2, range2, this->zone())".p(), Ptr::to(&mut range.call::<usize>(usize::MAX - 81, 80)), Ptr::to(&mut WordOperationTyper::<64>::add(range2.p(), range2.p(), self.zone()))));
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/compiler/turboshaft/turboshaft-typer-unittest.cc".p(),
                        184,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        {
            rt::object!(AssertionResult, mut gtest_ar = cmp_helper_le::<64>(c"Range(max - 81, 80)".p(), c"WordOperationTyper<TestFixture::Bits>::Add(range2, range2, this->zone())".p(), Ptr::to(&mut range.call::<usize>(usize::MAX - 81, 80)), Ptr::to(&mut WordOperationTyper::<64>::add(range2.p(), range2.p(), self.zone()))));
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/compiler/turboshaft/turboshaft-typer-unittest.cc".p(),
                        184,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        {
            rt::object!(AssertionResult, mut gtest_ar = cmp_helper_le::<64>(c"Range(max - 43, 42)".p(), c"WordOperationTyper<TestFixture::Bits>::Add(range2, Range(max - 2, 2), this->zone())".p(), Ptr::to(&mut range.call::<usize>(usize::MAX - 43, 42)), Ptr::to(&mut WordOperationTyper::<64>::add(range2.p(), Ptr::to(&mut range.call::<usize>(usize::MAX - 2, 2)), self.zone()))));
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/compiler/turboshaft/turboshaft-typer-unittest.cc".p(),
                        185,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        {
            rt::object!(AssertionResult, mut gtest_ar = cmp_helper_le::<64>(c"Range(max - 43, 42)".p(), c"WordOperationTyper<TestFixture::Bits>::Add(Range(max - 2, 2), range2, this->zone())".p(), Ptr::to(&mut range.call::<usize>(usize::MAX - 43, 42)), Ptr::to(&mut WordOperationTyper::<64>::add(Ptr::to(&mut range.call::<usize>(usize::MAX - 2, 2)), range2.p(), self.zone()))));
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/compiler/turboshaft/turboshaft-typer-unittest.cc".p(),
                        185,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        {
            rt::object!(AssertionResult, mut gtest_ar = cmp_helper_le::<64>(c"Range(959, 140)".p(), c"WordOperationTyper<TestFixture::Bits>::Add(range2, Range(1000, 100), this->zone())".p(), Ptr::to(&mut range.call::<usize>(959, 140)), Ptr::to(&mut WordOperationTyper::<64>::add(range2.p(), Ptr::to(&mut range.call::<usize>(1000, 100)), self.zone()))));
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/compiler/turboshaft/turboshaft-typer-unittest.cc".p(),
                        186,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        rt::object!(AssertionResult, mut gtest_ar = cmp_helper_le::<64>(c"Range(959, 140)".p(), c"WordOperationTyper<TestFixture::Bits>::Add(Range(1000, 100), range2, this->zone())".p(), Ptr::to(&mut range.call::<usize>(959, 140)), Ptr::to(&mut WordOperationTyper::<64>::add(Ptr::to(&mut range.call::<usize>(1000, 100)), range2.p(), self.zone()))));
        if !gtest_ar.to_bool() {
            rt::object!(t = Message::construct());
            rt::object!(
                t_2 = AssertHelper::construct(
                    TestPartResultType::NonFatalFailure,
                    c"../../test/unittests/compiler/turboshaft/turboshaft-typer-unittest.cc".p(),
                    186,
                    gtest_ar.failure_message()
                )
            );
            t_2.assign(t);
        }
    }

    #[inline]
    pub unsafe fn construct(&self) {
        WordTyperTest::<Word64Type>::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(WORD_TYPER_TEST_ADD_TEST_WORD64_TYPE_VTABLE));
    }
}

pub static WORD_TYPER_TEST_ADD_TEST_WORD32_TYPE_VTABLE: rt::Const<(
    rt::VTable<WordTyperTestAddTestVtable<Word32Type>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: WordTyperTestAddTestVtable::<Word32Type> {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
        tear_down: |p0| unsafe { Ptr::new(p0 as *mut Test).tear_down() },
        test_body: |p0| unsafe { (*p0).test_body() },
        setup: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Test).setup();
            p_.raw()
        },
        _of: PhantomData,
    },
},));

pub static WORD_TYPER_TEST_ADD_TEST_WORD64_TYPE_VTABLE: rt::Const<(
    rt::VTable<WordTyperTestAddTestVtable<Word64Type>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: WordTyperTestAddTestVtable::<Word64Type> {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
        tear_down: |p0| unsafe { Ptr::new(p0 as *mut Test).tear_down() },
        test_body: |p0| unsafe { (*p0).test_body() },
        setup: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Test).setup();
            p_.raw()
        },
        _of: PhantomData,
    },
},));

impl WordTyperTestWidenExponentialTest<Word32Type> {
    pub unsafe fn test_body(&self) {
        let max: u32 = u32::MAX;
        let mut constant =
            WordTyperTestWidenExponentialTestTestBodyClosure::<Word32Type> { _empty: 0, _of: PhantomData };
        let mut set =
            WordTyperTestWidenExponentialTestTestBodyClosure_3::<Word32Type> { this_: self.p(), _of: PhantomData };
        let mut range =
            WordTyperTestWidenExponentialTestTestBodyClosure_2::<Word32Type> { this_: self.p(), _of: PhantomData };
        {
            let unused_tmp_array_for_use_macro: [Use; 4] = [
                Use::new(Ptr::to(&mut rt::scoped(Slices::new(initializer_list::<Word32Type>::new())).0)),
                Use::new(constant.p()),
                Use::new(set.p()),
                Use::new(range.p()),
            ];
        }
        let size_of_ = move |type_: Ptr<Word32Type>| -> u32 {
            // DCHECK(!type.is_any());
            if type_.is_set() {
                return type_.set_size() as u32;
            }
            if type_.is_wrapping() {
                return type_.range_to().wrapping_add(max.wrapping_sub(type_.range_from())).wrapping_add(2);
            }
            type_.range_to().wrapping_sub(type_.range_from()).wrapping_add(1)
        };
        let doubled_in_size = move |old_type: Ptr<Word32Type>, new_type: Ptr<Word32Type>| -> bool {
            // If the `new_type` is any, we accept it.
            if new_type.is_any() {
                return true;
            }
            size_of_(old_type) <= 2u32.wrapping_mul(size_of_(new_type))
        };
        // c W set
        expect_wexp!(
            self,
            constant.call::<u32>(0),
            set.call(initializer_list::<u32>::of(&[0, 1])),
            doubled_in_size,
            221
        );
        expect_wexp!(
            self,
            constant.call::<u32>(0),
            set.call(initializer_list::<u32>::of(&[0, 3])),
            doubled_in_size,
            222
        );
        expect_wexp!(self, constant.call::<u32>(0), set.call(initializer_list::of(&[0, 1, max])), doubled_in_size, 223);
        expect_wexp!(
            self,
            constant.call::<u32>(0),
            set.call(initializer_list::of(&[0, 1, 2, u32::MAX - 2, u32::MAX - 1, max])),
            doubled_in_size,
            224
        );
        expect_wexp!(
            self,
            constant.call(max),
            set.call(initializer_list::of(&[0, 1, 2, u32::MAX - 2, max])),
            doubled_in_size,
            225
        );
        // c W range
        expect_wexp!(self, constant.call::<u32>(0), range.call::<u32>(0, 100), doubled_in_size, 227);
        expect_wexp!(self, constant.call::<u32>(100), range.call::<u32>(50, 100), doubled_in_size, 228);
        expect_wexp!(self, constant.call::<u32>(100), range.call::<u32>(50, 150), doubled_in_size, 229);
        expect_wexp!(self, constant.call::<u32>(0), range.call::<u32>(u32::MAX - 10, 0), doubled_in_size, 230);
        expect_wexp!(self, constant.call::<u32>(0), range.call::<u32>(u32::MAX - 10, 10), doubled_in_size, 231);
        expect_wexp!(self, constant.call::<u32>(50), range.call::<u32>(u32::MAX - 10000, 100), doubled_in_size, 232);
        expect_wexp!(self, constant.call(max), Word32Type::any(), doubled_in_size, 233);
        // set W set
        expect_wexp!(
            self,
            set.call(initializer_list::<u32>::of(&[0, 1])),
            set.call(initializer_list::<u32>::of(&[0, 1, 2])),
            doubled_in_size,
            235
        );
        expect_wexp!(
            self,
            set.call(initializer_list::<u32>::of(&[0, 1])),
            set.call(initializer_list::<u32>::of(&[0, 1, 2, 3, 4])),
            doubled_in_size,
            236
        );
        expect_wexp!(
            self,
            set.call(initializer_list::of(&[0, max])),
            set.call(initializer_list::of(&[0, 1, max])),
            doubled_in_size,
            237
        );
        expect_wexp!(
            self,
            set.call(initializer_list::<u32>::of(&[8, u32::MAX - 8])),
            set.call(initializer_list::<u32>::of(&[7, 8, u32::MAX - 8, u32::MAX - 7])),
            doubled_in_size,
            238
        );
        expect_wexp!(
            self,
            set.call(initializer_list::<u32>::of(&[3, 5, 7, 11])),
            set.call(initializer_list::<u32>::of(&[2, 3, 5, 7, 11])),
            doubled_in_size,
            239
        );
        // set W range
        expect_wexp!(
            self,
            set.call(initializer_list::<u32>::of(&[3, 5, 7, 11])),
            range.call::<u32>(3, 11),
            doubled_in_size,
            241
        );
        expect_wexp!(
            self,
            set.call(initializer_list::<u32>::of(&[3, 5, 7, 11])),
            range.call::<u32>(0, 11),
            doubled_in_size,
            242
        );
        expect_wexp!(
            self,
            set.call(initializer_list::<u32>::of(&[3, 5, 7, 11])),
            range.call::<u32>(3, 100),
            doubled_in_size,
            243
        );
        expect_wexp!(
            self,
            set.call(initializer_list::<u32>::of(&[3, 5, 7, 11])),
            range.call(max, 11),
            doubled_in_size,
            244
        );
        expect_wexp!(
            self,
            set.call(initializer_list::<u32>::of(&[3, 5, 7, 11])),
            range.call::<u32>(u32::MAX - 100, 100),
            doubled_in_size,
            245
        );
        expect_wexp!(
            self,
            set.call(initializer_list::<u32>::of(&[3, 5, 7, 11])),
            Word32Type::any(),
            doubled_in_size,
            246
        );
        // range W range
        expect_wexp!(self, range.call::<u32>(0, 20), range.call::<u32>(0, 21), doubled_in_size, 248);
        expect_wexp!(self, range.call::<u32>(0, 20), range.call::<u32>(0, 220), doubled_in_size, 249);
        expect_wexp!(self, range.call::<u32>(0, 20), range.call(max, 20), doubled_in_size, 250);
        expect_wexp!(self, range.call::<u32>(0, 20), range.call::<u32>(u32::MAX - 200, 20), doubled_in_size, 251);
        expect_wexp!(self, range.call::<u32>(0, 20), Word32Type::any(), doubled_in_size, 252);
        expect_wexp!(
            self,
            range.call::<u32>(u32::MAX - 100, u32::MAX - 80),
            range.call::<u32>(u32::MAX - 101, u32::MAX - 80),
            doubled_in_size,
            253
        );
        expect_wexp!(
            self,
            range.call::<u32>(u32::MAX - 100, u32::MAX - 80),
            range.call::<u32>(u32::MAX - 100, u32::MAX - 79),
            doubled_in_size,
            254
        );
        expect_wexp!(
            self,
            range.call::<u32>(u32::MAX - 100, u32::MAX - 80),
            range.call::<u32>(u32::MAX - 101, u32::MAX - 79),
            doubled_in_size,
            255
        );
        expect_wexp!(
            self,
            range.call::<u32>(u32::MAX - 100, u32::MAX - 80),
            range.call::<u32>(u32::MAX - 200, 20),
            doubled_in_size,
            256
        );
        expect_wexp!(self, range.call::<u32>(u32::MAX - 100, u32::MAX - 80), Word32Type::any(), doubled_in_size, 257);
        expect_wexp!(
            self,
            range.call::<u32>(u32::MAX - 20, 0),
            range.call::<u32>(u32::MAX - 20, 1),
            doubled_in_size,
            258
        );
        expect_wexp!(
            self,
            range.call::<u32>(u32::MAX - 20, 20),
            range.call::<u32>(u32::MAX - 20, 21),
            doubled_in_size,
            259
        );
        expect_wexp!(
            self,
            range.call::<u32>(u32::MAX - 20, 20),
            range.call::<u32>(u32::MAX - 21, 20),
            doubled_in_size,
            260
        );
        expect_wexp!(
            self,
            range.call::<u32>(u32::MAX - 20, 20),
            range.call::<u32>(u32::MAX - 21, 21),
            doubled_in_size,
            261
        );
        expect_wexp!(
            self,
            range.call::<u32>(u32::MAX - 20, 20),
            range.call::<u32>(u32::MAX - 2000, 2000),
            doubled_in_size,
            262
        );
        let ot = range.call::<u32>(u32::MAX - 20, 20);
        let nt = Word32Type::any();
        let result = WordOperationTyper::<32>::widen_exponential(ot.p(), nt, self.zone());
        {
            rt::object!(AssertionResult, mut gtest_ar = cmp_helper_le::<32>(c"ot".p(), c"result".p(), ot.p(), result.p()));
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/compiler/turboshaft/turboshaft-typer-unittest.cc".p(),
                        263,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        {
            rt::object!(AssertionResult, mut gtest_ar = cmp_helper_le::<32>(c"nt".p(), c"result".p(), nt.p(), result.p()));
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/compiler/turboshaft/turboshaft-typer-unittest.cc".p(),
                        263,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        rt::scoped!(
            AssertionResultExpectation,
            gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::from_bool(doubled_in_size(ot.p(), result.p())),
                expected_result: true
            }
        );
        if !gtest_are_.to_bool() {
            rt::object!(t = Message::construct());
            let a = string_view::of(c"../../test/unittests/compiler/turboshaft/turboshaft-typer-unittest.cc");
            rt::object!(
                string,
                t_2 = get_bool_assertion_failure_message(
                    gtest_are_.assertion_result.p(),
                    c"DoubledInSize(ot, result)".p(),
                    c"false".p(),
                    c"true".p()
                )
            );
            rt::object!(
                t_3 = AssertHelper::construct_string_view(
                    TestPartResultType::NonFatalFailure,
                    a,
                    263,
                    t_2.to_basic_string_view()
                )
            );
            t_3.assign(t);
        }
    }

    #[inline]
    pub unsafe fn construct(&self) {
        WordTyperTest::<Word32Type>::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(WORD_TYPER_TEST_WIDEN_EXPONENTIAL_TEST_WORD32_TYPE_VTABLE));
    }
}

impl WordTyperTestWidenExponentialTest<Word64Type> {
    pub unsafe fn test_body(&self) {
        let max: usize = usize::MAX;
        let mut constant =
            WordTyperTestWidenExponentialTestTestBodyClosure::<Word64Type> { _empty: 0, _of: PhantomData };
        let mut set =
            WordTyperTestWidenExponentialTestTestBodyClosure_3::<Word64Type> { this_: self.p(), _of: PhantomData };
        let mut range =
            WordTyperTestWidenExponentialTestTestBodyClosure_2::<Word64Type> { this_: self.p(), _of: PhantomData };
        {
            let unused_tmp_array_for_use_macro: [Use; 4] = [
                Use::new(Ptr::to(&mut rt::scoped(Slices::new(initializer_list::<Word64Type>::new())).0)),
                Use::new(constant.p()),
                Use::new(set.p()),
                Use::new(range.p()),
            ];
        }
        let size_of_ = move |type_: Ptr<Word64Type>| -> usize {
            // DCHECK(!type.is_any());
            if type_.is_set() {
                return type_.set_size() as usize;
            }
            if type_.is_wrapping() {
                return type_.range_to().wrapping_add(max.wrapping_sub(type_.range_from())).wrapping_add(2);
            }
            type_.range_to().wrapping_sub(type_.range_from()).wrapping_add(1)
        };
        let doubled_in_size = move |old_type: Ptr<Word64Type>, new_type: Ptr<Word64Type>| -> bool {
            // If the `new_type` is any, we accept it.
            if new_type.is_any() {
                return true;
            }
            size_of_(old_type) <= 2usize.wrapping_mul(size_of_(new_type))
        };
        // c W set
        expect_wexp_2!(
            self,
            constant.call::<usize>(0),
            set.call(initializer_list::<usize>::of(&[0, 1])),
            doubled_in_size,
            221
        );
        expect_wexp_2!(
            self,
            constant.call::<usize>(0),
            set.call(initializer_list::<usize>::of(&[0, 3])),
            doubled_in_size,
            222
        );
        expect_wexp_2!(
            self,
            constant.call::<usize>(0),
            set.call(initializer_list::of(&[0, 1, max])),
            doubled_in_size,
            223
        );
        expect_wexp_2!(
            self,
            constant.call::<usize>(0),
            set.call(initializer_list::of(&[0, 1, 2, usize::MAX - 2, usize::MAX - 1, max])),
            doubled_in_size,
            224
        );
        expect_wexp_2!(
            self,
            constant.call(max),
            set.call(initializer_list::of(&[0, 1, 2, usize::MAX - 2, max])),
            doubled_in_size,
            225
        );
        // c W range
        expect_wexp_2!(self, constant.call::<usize>(0), range.call::<usize>(0, 100), doubled_in_size, 227);
        expect_wexp_2!(self, constant.call::<usize>(100), range.call::<usize>(50, 100), doubled_in_size, 228);
        expect_wexp_2!(self, constant.call::<usize>(100), range.call::<usize>(50, 150), doubled_in_size, 229);
        expect_wexp_2!(self, constant.call::<usize>(0), range.call::<usize>(usize::MAX - 10, 0), doubled_in_size, 230);
        expect_wexp_2!(self, constant.call::<usize>(0), range.call::<usize>(usize::MAX - 10, 10), doubled_in_size, 231);
        expect_wexp_2!(
            self,
            constant.call::<usize>(50),
            range.call::<usize>(usize::MAX - 10000, 100),
            doubled_in_size,
            232
        );
        expect_wexp_2!(self, constant.call(max), Word64Type::any(), doubled_in_size, 233);
        // set W set
        expect_wexp_2!(
            self,
            set.call(initializer_list::<usize>::of(&[0, 1])),
            set.call(initializer_list::<usize>::of(&[0, 1, 2])),
            doubled_in_size,
            235
        );
        expect_wexp_2!(
            self,
            set.call(initializer_list::<usize>::of(&[0, 1])),
            set.call(initializer_list::<usize>::of(&[0, 1, 2, 3, 4])),
            doubled_in_size,
            236
        );
        expect_wexp_2!(
            self,
            set.call(initializer_list::of(&[0, max])),
            set.call(initializer_list::of(&[0, 1, max])),
            doubled_in_size,
            237
        );
        expect_wexp_2!(
            self,
            set.call(initializer_list::<usize>::of(&[8, usize::MAX - 8])),
            set.call(initializer_list::<usize>::of(&[7, 8, usize::MAX - 8, usize::MAX - 7])),
            doubled_in_size,
            238
        );
        expect_wexp_2!(
            self,
            set.call(initializer_list::<usize>::of(&[3, 5, 7, 11])),
            set.call(initializer_list::<usize>::of(&[2, 3, 5, 7, 11])),
            doubled_in_size,
            239
        );
        // set W range
        expect_wexp_2!(
            self,
            set.call(initializer_list::<usize>::of(&[3, 5, 7, 11])),
            range.call::<usize>(3, 11),
            doubled_in_size,
            241
        );
        expect_wexp_2!(
            self,
            set.call(initializer_list::<usize>::of(&[3, 5, 7, 11])),
            range.call::<usize>(0, 11),
            doubled_in_size,
            242
        );
        expect_wexp_2!(
            self,
            set.call(initializer_list::<usize>::of(&[3, 5, 7, 11])),
            range.call::<usize>(3, 100),
            doubled_in_size,
            243
        );
        expect_wexp_2!(
            self,
            set.call(initializer_list::<usize>::of(&[3, 5, 7, 11])),
            range.call(max, 11),
            doubled_in_size,
            244
        );
        expect_wexp_2!(
            self,
            set.call(initializer_list::<usize>::of(&[3, 5, 7, 11])),
            range.call::<usize>(usize::MAX - 100, 100),
            doubled_in_size,
            245
        );
        expect_wexp_2!(
            self,
            set.call(initializer_list::<usize>::of(&[3, 5, 7, 11])),
            Word64Type::any(),
            doubled_in_size,
            246
        );
        // range W range
        expect_wexp_2!(self, range.call::<usize>(0, 20), range.call::<usize>(0, 21), doubled_in_size, 248);
        expect_wexp_2!(self, range.call::<usize>(0, 20), range.call::<usize>(0, 220), doubled_in_size, 249);
        expect_wexp_2!(self, range.call::<usize>(0, 20), range.call(max, 20), doubled_in_size, 250);
        expect_wexp_2!(
            self,
            range.call::<usize>(0, 20),
            range.call::<usize>(usize::MAX - 200, 20),
            doubled_in_size,
            251
        );
        expect_wexp_2!(self, range.call::<usize>(0, 20), Word64Type::any(), doubled_in_size, 252);
        expect_wexp_2!(
            self,
            range.call::<usize>(usize::MAX - 100, usize::MAX - 80),
            range.call::<usize>(usize::MAX - 101, usize::MAX - 80),
            doubled_in_size,
            253
        );
        expect_wexp_2!(
            self,
            range.call::<usize>(usize::MAX - 100, usize::MAX - 80),
            range.call::<usize>(usize::MAX - 100, usize::MAX - 79),
            doubled_in_size,
            254
        );
        expect_wexp_2!(
            self,
            range.call::<usize>(usize::MAX - 100, usize::MAX - 80),
            range.call::<usize>(usize::MAX - 101, usize::MAX - 79),
            doubled_in_size,
            255
        );
        expect_wexp_2!(
            self,
            range.call::<usize>(usize::MAX - 100, usize::MAX - 80),
            range.call::<usize>(usize::MAX - 200, 20),
            doubled_in_size,
            256
        );
        expect_wexp_2!(
            self,
            range.call::<usize>(usize::MAX - 100, usize::MAX - 80),
            Word64Type::any(),
            doubled_in_size,
            257
        );
        expect_wexp_2!(
            self,
            range.call::<usize>(usize::MAX - 20, 0),
            range.call::<usize>(usize::MAX - 20, 1),
            doubled_in_size,
            258
        );
        expect_wexp_2!(
            self,
            range.call::<usize>(usize::MAX - 20, 20),
            range.call::<usize>(usize::MAX - 20, 21),
            doubled_in_size,
            259
        );
        expect_wexp_2!(
            self,
            range.call::<usize>(usize::MAX - 20, 20),
            range.call::<usize>(usize::MAX - 21, 20),
            doubled_in_size,
            260
        );
        expect_wexp_2!(
            self,
            range.call::<usize>(usize::MAX - 20, 20),
            range.call::<usize>(usize::MAX - 21, 21),
            doubled_in_size,
            261
        );
        expect_wexp_2!(
            self,
            range.call::<usize>(usize::MAX - 20, 20),
            range.call::<usize>(usize::MAX - 2000, 2000),
            doubled_in_size,
            262
        );
        let ot = range.call::<usize>(usize::MAX - 20, 20);
        let nt = Word64Type::any();
        let result = WordOperationTyper::<64>::widen_exponential(ot.p(), nt, self.zone());
        {
            rt::object!(AssertionResult, mut gtest_ar = cmp_helper_le::<64>(c"ot".p(), c"result".p(), ot.p(), result.p()));
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/compiler/turboshaft/turboshaft-typer-unittest.cc".p(),
                        263,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        {
            rt::object!(AssertionResult, mut gtest_ar = cmp_helper_le::<64>(c"nt".p(), c"result".p(), nt.p(), result.p()));
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/compiler/turboshaft/turboshaft-typer-unittest.cc".p(),
                        263,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        rt::scoped!(
            AssertionResultExpectation,
            gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::from_bool(doubled_in_size(ot.p(), result.p())),
                expected_result: true
            }
        );
        if !gtest_are_.to_bool() {
            rt::object!(t = Message::construct());
            let a = string_view::of(c"../../test/unittests/compiler/turboshaft/turboshaft-typer-unittest.cc");
            rt::object!(
                string,
                t_2 = get_bool_assertion_failure_message(
                    gtest_are_.assertion_result.p(),
                    c"DoubledInSize(ot, result)".p(),
                    c"false".p(),
                    c"true".p()
                )
            );
            rt::object!(
                t_3 = AssertHelper::construct_string_view(
                    TestPartResultType::NonFatalFailure,
                    a,
                    263,
                    t_2.to_basic_string_view()
                )
            );
            t_3.assign(t);
        }
    }

    #[inline]
    pub unsafe fn construct(&self) {
        WordTyperTest::<Word64Type>::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(WORD_TYPER_TEST_WIDEN_EXPONENTIAL_TEST_WORD64_TYPE_VTABLE));
    }
}

pub static WORD_TYPER_TEST_WIDEN_EXPONENTIAL_TEST_WORD32_TYPE_VTABLE: rt::Const<(
    rt::VTable<WordTyperTestWidenExponentialTestVtable<Word32Type>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: WordTyperTestWidenExponentialTestVtable::<Word32Type> {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
        tear_down: |p0| unsafe { Ptr::new(p0 as *mut Test).tear_down() },
        test_body: |p0| unsafe { (*p0).test_body() },
        setup: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Test).setup();
            p_.raw()
        },
        _of: PhantomData,
    },
},));

pub static WORD_TYPER_TEST_WIDEN_EXPONENTIAL_TEST_WORD64_TYPE_VTABLE: rt::Const<(
    rt::VTable<WordTyperTestWidenExponentialTestVtable<Word64Type>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: WordTyperTestWidenExponentialTestVtable::<Word64Type> {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
        tear_down: |p0| unsafe { Ptr::new(p0 as *mut Test).tear_down() },
        test_body: |p0| unsafe { (*p0).test_body() },
        setup: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Test).setup();
            p_.raw()
        },
        _of: PhantomData,
    },
},));

impl FloatTyperTestDivideTest<Float32Type> {
    #[inline]
    pub unsafe fn construct(&self) {
        FloatTyperTest::<Float32Type>::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(FLOAT_TYPER_TEST_DIVIDE_TEST_FLOAT32_TYPE_VTABLE));
    }

    pub unsafe fn test_body(&self) {
        let mut constant = FloatTyperTestDivideTestTestBodyClosure::<Float32Type> { _empty: 0, _of: PhantomData };
        let mut set = FloatTyperTestDivideTestTestBodyClosure_2::<Float32Type> { this_: self.p(), _of: PhantomData };
        let mut range = FloatTyperTestDivideTestTestBodyClosure_3::<Float32Type> { this_: self.p(), _of: PhantomData };
        let nan = FloatTypeSpecial::NaN as u32;
        let mz = FloatTypeSpecial::MinusZero as u32;
        let inf: f32 = f32::INFINITY;
        {
            let unused_tmp_array_for_use_macro: [Use; 4] = [
                Use::new(Ptr::to(&mut rt::scoped(Slices::new(initializer_list::<Float32Type>::new())).0)),
                Use::new(constant.p()),
                Use::new(set.p()),
                Use::new(range.p()),
            ];
        }
        // 0 / x
        expect_div!(
            self,
            Ptr::to(&mut constant.call(0.0f64 as f32)),
            Ptr::to(&mut Float32Type::any(FloatTypeSpecial::NaN as u32 | FloatTypeSpecial::MinusZero as u32)),
            Ptr::to(&mut set.call(
                initializer_list::<f32>::of(&[0.0]),
                FloatTypeSpecial::NaN as u32 | FloatTypeSpecial::MinusZero as u32
            )),
            c"Set({0}, kNaN | kMZ)",
            c"FloatOperationTyper<TestFixture::Bits>::Divide( Constant(0.0), T::Any(), this->zone())",
            299
        );
        expect_div!(
            self,
            Ptr::to(&mut Float32Type::minus_zero::<{ Float32Type::KIND as u8 }>()),
            Ptr::to(&mut Float32Type::any(FloatTypeSpecial::NaN as u32 | FloatTypeSpecial::MinusZero as u32)),
            Ptr::to(&mut set.call(
                initializer_list::<f32>::of(&[0.0]),
                FloatTypeSpecial::NaN as u32 | FloatTypeSpecial::MinusZero as u32
            )),
            c"Set({0}, kNaN | kMZ)",
            c"FloatOperationTyper<TestFixture::Bits>::Divide( T::MinusZero(), T::Any(), this->zone())",
            300
        );
        expect_div!(
            self,
            Ptr::to(&mut constant.call(0.0f64 as f32)),
            Ptr::to(&mut range.call(0.001f64 as f32, inf, 0)),
            Ptr::to(&mut constant.call::<f32>(0.0)),
            c"Constant(0)",
            c"FloatOperationTyper<TestFixture::Bits>::Divide( Constant(0.0), Range(0.001, inf), this->zone())",
            301
        );
        expect_div!(
            self,
            Ptr::to(&mut Float32Type::minus_zero::<{ Float32Type::KIND as u8 }>()),
            Ptr::to(&mut range.call(0.001f64 as f32, inf, 0)),
            Ptr::to(&mut Float32Type::minus_zero::<{ Float32Type::KIND as u8 }>()),
            c"T::MinusZero()",
            c"FloatOperationTyper<TestFixture::Bits>::Divide( T::MinusZero(), Range(0.001, inf), this->zone())",
            302
        );
        expect_div!(
            self,
            Ptr::to(&mut constant.call(0.0f64 as f32)),
            Ptr::to(&mut range.call(-inf, -0.001f64 as f32, 0)),
            Ptr::to(&mut Float32Type::minus_zero::<{ Float32Type::KIND as u8 }>()),
            c"T::MinusZero()",
            c"FloatOperationTyper<TestFixture::Bits>::Divide( Constant(0.0), Range(-inf, -0.001), this->zone())",
            303
        );
        expect_div!(
            self,
            Ptr::to(&mut Float32Type::minus_zero::<{ Float32Type::KIND as u8 }>()),
            Ptr::to(&mut range.call(-inf, -0.001f64 as f32, 0)),
            Ptr::to(&mut constant.call::<f32>(0.0)),
            c"Constant(0)",
            c"FloatOperationTyper<TestFixture::Bits>::Divide( T::MinusZero(), Range(-inf, -0.001), this->zone())",
            304
        );
        expect_div!(
            self,
            Ptr::to(&mut set.call(initializer_list::of(&[0.0f64 as f32]), mz)),
            Ptr::to(&mut constant.call::<f32>(3.0)),
            Ptr::to(&mut set.call(initializer_list::<f32>::of(&[0.0]), mz)),
            c"Set({0}, kMZ)",
            c"FloatOperationTyper<TestFixture::Bits>::Divide( Set({0.0}, kMZ), Constant(3), this->zone())",
            305
        );
        expect_div!(
            self,
            Ptr::to(&mut set.call(initializer_list::of(&[0.0f64 as f32]), 0)),
            Ptr::to(&mut set.call(initializer_list::of(&[-2.5f64 as f32, 0.0f64 as f32, 1.5f64 as f32]), 0)),
            Ptr::to(&mut set.call(
                initializer_list::of(&[0.0f64 as f32]),
                FloatTypeSpecial::NaN as u32 | FloatTypeSpecial::MinusZero as u32
            )),
            c"Set({0.0}, kNaN | kMZ)",
            c"FloatOperationTyper<TestFixture::Bits>::Divide( Set({0.0}), Set({-2.5, 0.0, 1.5}), this->zone())",
            306
        );
        expect_div!(
            self,
            Ptr::to(&mut set.call(initializer_list::of(&[0.0f64 as f32]), mz)),
            Ptr::to(&mut set.call(initializer_list::of(&[-2.5f64 as f32, 0.0f64 as f32, 1.5f64 as f32]), 0)),
            Ptr::to(&mut set.call(
                initializer_list::of(&[0.0f64 as f32]),
                FloatTypeSpecial::NaN as u32 | FloatTypeSpecial::MinusZero as u32
            )),
            c"Set({0.0}, kNaN | kMZ)",
            c"FloatOperationTyper<TestFixture::Bits>::Divide( Set({0.0}, kMZ), Set({-2.5, 0.0, 1.5}), this->zone())",
            307
        );
        expect_div!(
            self,
            Ptr::to(&mut set.call(initializer_list::of(&[0.0f64 as f32]), 0)),
            Ptr::to(&mut set.call(initializer_list::of(&[1.5f64 as f32]), mz)),
            Ptr::to(&mut set.call(initializer_list::of(&[0.0f64 as f32]), nan)),
            c"Set({0.0}, kNaN)",
            c"FloatOperationTyper<TestFixture::Bits>::Divide( Set({0.0}), Set({1.5}, kMZ), this->zone())",
            308
        );
        expect_div!(
            self,
            Ptr::to(&mut set.call(initializer_list::of(&[0.0f64 as f32]), mz)),
            Ptr::to(&mut set.call(initializer_list::of(&[1.5f64 as f32]), mz)),
            Ptr::to(&mut set.call(
                initializer_list::of(&[0.0f64 as f32]),
                FloatTypeSpecial::NaN as u32 | FloatTypeSpecial::MinusZero as u32
            )),
            c"Set({0.0}, kNaN | kMZ)",
            c"FloatOperationTyper<TestFixture::Bits>::Divide( Set({0.0}, kMZ), Set({1.5}, kMZ), this->zone())",
            309
        );
        // x / 0
        expect_div!(
            self,
            Ptr::to(&mut constant.call(1.0f64 as f32)),
            Ptr::to(&mut constant.call::<f32>(0.0)),
            Ptr::to(&mut constant.call(inf)),
            c"Constant(inf)",
            c"FloatOperationTyper<TestFixture::Bits>::Divide( Constant(1.0), Constant(0), this->zone())",
            312
        );
        expect_div!(
            self,
            Ptr::to(&mut constant.call(1.0f64 as f32)),
            Ptr::to(&mut Float32Type::minus_zero::<{ Float32Type::KIND as u8 }>()),
            Ptr::to(&mut constant.call(-inf)),
            c"Constant(-inf)",
            c"FloatOperationTyper<TestFixture::Bits>::Divide( Constant(1.0), T::MinusZero(), this->zone())",
            313
        );
        expect_div!(
            self,
            Ptr::to(&mut constant.call(inf)),
            Ptr::to(&mut constant.call::<f32>(0.0)),
            Ptr::to(&mut constant.call(inf)),
            c"Constant(inf)",
            c"FloatOperationTyper<TestFixture::Bits>::Divide( Constant(inf), Constant(0), this->zone())",
            314
        );
        expect_div!(
            self,
            Ptr::to(&mut constant.call(inf)),
            Ptr::to(&mut Float32Type::minus_zero::<{ Float32Type::KIND as u8 }>()),
            Ptr::to(&mut constant.call(-inf)),
            c"Constant(-inf)",
            c"FloatOperationTyper<TestFixture::Bits>::Divide( Constant(inf), T::MinusZero(), this->zone())",
            315
        );
        expect_div!(
            self,
            Ptr::to(&mut constant.call(-1.0f64 as f32)),
            Ptr::to(&mut constant.call::<f32>(0.0)),
            Ptr::to(&mut constant.call(-inf)),
            c"Constant(-inf)",
            c"FloatOperationTyper<TestFixture::Bits>::Divide( Constant(-1.0), Constant(0), this->zone())",
            316
        );
        expect_div!(
            self,
            Ptr::to(&mut constant.call(-1.0f64 as f32)),
            Ptr::to(&mut Float32Type::minus_zero::<{ Float32Type::KIND as u8 }>()),
            Ptr::to(&mut constant.call(inf)),
            c"Constant(inf)",
            c"FloatOperationTyper<TestFixture::Bits>::Divide( Constant(-1.0), T::MinusZero(), this->zone())",
            317
        );
        expect_div!(
            self,
            Ptr::to(&mut constant.call(-inf)),
            Ptr::to(&mut constant.call::<f32>(0.0)),
            Ptr::to(&mut constant.call(-inf)),
            c"Constant(-inf)",
            c"FloatOperationTyper<TestFixture::Bits>::Divide( Constant(-inf), Constant(0), this->zone())",
            318
        );
        expect_div!(
            self,
            Ptr::to(&mut constant.call(-inf)),
            Ptr::to(&mut Float32Type::minus_zero::<{ Float32Type::KIND as u8 }>()),
            Ptr::to(&mut constant.call(inf)),
            c"Constant(inf)",
            c"FloatOperationTyper<TestFixture::Bits>::Divide( Constant(-inf), T::MinusZero(), this->zone())",
            319
        );
        expect_div!(
            self,
            Ptr::to(&mut constant.call(1.5f64 as f32)),
            Ptr::to(&mut set.call(initializer_list::of(&[0.0f64 as f32]), mz)),
            Ptr::to(&mut set.call(initializer_list::of(&[-inf, inf]), 0)),
            c"Set({-inf, inf})",
            c"FloatOperationTyper<TestFixture::Bits>::Divide( Constant(1.5), Set({0.0}, kMZ), this->zone())",
            320
        );
        expect_div!(
            self,
            Ptr::to(&mut constant.call(-1.5f64 as f32)),
            Ptr::to(&mut set.call(initializer_list::of(&[0.0f64 as f32]), mz)),
            Ptr::to(&mut set.call(initializer_list::of(&[-inf, inf]), 0)),
            c"Set({-inf, inf})",
            c"FloatOperationTyper<TestFixture::Bits>::Divide( Constant(-1.5), Set({0.0}, kMZ), this->zone())",
            321
        );
        expect_div!(
            self,
            Ptr::to(&mut set.call(initializer_list::of(&[1.5f64 as f32]), mz)),
            Ptr::to(&mut set.call(initializer_list::of(&[0.0f64 as f32]), mz)),
            Ptr::to(&mut set.call(initializer_list::of(&[-inf, inf]), nan)),
            c"Set({-inf, inf}, kNaN)",
            c"FloatOperationTyper<TestFixture::Bits>::Divide( Set({1.5}, kMZ), Set({0.0}, kMZ), this->zone())",
            322
        );
        expect_div!(
            self,
            Ptr::to(&mut set.call(initializer_list::of(&[-1.5f64 as f32]), mz)),
            Ptr::to(&mut set.call(initializer_list::of(&[0.0f64 as f32]), mz)),
            Ptr::to(&mut set.call(initializer_list::of(&[-inf, inf]), nan)),
            c"Set({-inf, inf}, kNaN)",
            c"FloatOperationTyper<TestFixture::Bits>::Divide( Set({-1.5}, kMZ), Set({0.0}, kMZ), this->zone())",
            323
        );
        // 0 / 0
        expect_div!(
            self,
            Ptr::to(&mut constant.call::<f32>(0.0)),
            Ptr::to(&mut constant.call::<f32>(0.0)),
            Ptr::to(&mut Float32Type::nan::<{ Float32Type::KIND as u8 }>()),
            c"T::NaN()",
            c"FloatOperationTyper<TestFixture::Bits>::Divide( Constant(0), Constant(0), this->zone())",
            326
        );
        expect_div!(
            self,
            Ptr::to(&mut constant.call::<f32>(0.0)),
            Ptr::to(&mut Float32Type::minus_zero::<{ Float32Type::KIND as u8 }>()),
            Ptr::to(&mut Float32Type::nan::<{ Float32Type::KIND as u8 }>()),
            c"T::NaN()",
            c"FloatOperationTyper<TestFixture::Bits>::Divide( Constant(0), T::MinusZero(), this->zone())",
            327
        );
        expect_div!(
            self,
            Ptr::to(&mut Float32Type::minus_zero::<{ Float32Type::KIND as u8 }>()),
            Ptr::to(&mut constant.call::<f32>(0.0)),
            Ptr::to(&mut Float32Type::nan::<{ Float32Type::KIND as u8 }>()),
            c"T::NaN()",
            c"FloatOperationTyper<TestFixture::Bits>::Divide( T::MinusZero(), Constant(0), this->zone())",
            328
        );
        expect_div!(
            self,
            Ptr::to(&mut Float32Type::minus_zero::<{ Float32Type::KIND as u8 }>()),
            Ptr::to(&mut Float32Type::minus_zero::<{ Float32Type::KIND as u8 }>()),
            Ptr::to(&mut Float32Type::nan::<{ Float32Type::KIND as u8 }>()),
            c"T::NaN()",
            c"FloatOperationTyper<TestFixture::Bits>::Divide( T::MinusZero(), T::MinusZero(), this->zone())",
            329
        );
        expect_div!(
            self,
            Ptr::to(&mut set.call(initializer_list::<f32>::of(&[0.0]), mz)),
            Ptr::to(&mut set.call(initializer_list::<f32>::of(&[1.0]), mz)),
            Ptr::to(&mut set.call(
                initializer_list::<f32>::of(&[0.0]),
                FloatTypeSpecial::NaN as u32 | FloatTypeSpecial::MinusZero as u32
            )),
            c"Set({0}, kNaN | kMZ)",
            c"FloatOperationTyper<TestFixture::Bits>::Divide( Set({0}, kMZ), Set({1}, kMZ), this->zone())",
            330
        );
        // inf / inf
        expect_div!(
            self,
            Ptr::to(&mut constant.call(inf)),
            Ptr::to(&mut constant.call(inf)),
            Ptr::to(&mut Float32Type::nan::<{ Float32Type::KIND as u8 }>()),
            c"T::NaN()",
            c"FloatOperationTyper<TestFixture::Bits>::Divide( Constant(inf), Constant(inf), this->zone())",
            333
        );
        expect_div!(
            self,
            Ptr::to(&mut constant.call(inf)),
            Ptr::to(&mut constant.call(-inf)),
            Ptr::to(&mut Float32Type::nan::<{ Float32Type::KIND as u8 }>()),
            c"T::NaN()",
            c"FloatOperationTyper<TestFixture::Bits>::Divide( Constant(inf), Constant(-inf), this->zone())",
            334
        );
        expect_div!(
            self,
            Ptr::to(&mut constant.call(-inf)),
            Ptr::to(&mut constant.call(inf)),
            Ptr::to(&mut Float32Type::nan::<{ Float32Type::KIND as u8 }>()),
            c"T::NaN()",
            c"FloatOperationTyper<TestFixture::Bits>::Divide( Constant(-inf), Constant(inf), this->zone())",
            335
        );
        expect_div!(
            self,
            Ptr::to(&mut constant.call(-inf)),
            Ptr::to(&mut constant.call(-inf)),
            Ptr::to(&mut Float32Type::nan::<{ Float32Type::KIND as u8 }>()),
            c"T::NaN()",
            c"FloatOperationTyper<TestFixture::Bits>::Divide( Constant(-inf), Constant(-inf), this->zone())",
            336
        );
        expect_div!(
            self,
            Ptr::to(&mut set.call(initializer_list::of(&[-inf, inf]), 0)),
            Ptr::to(&mut constant.call(inf)),
            Ptr::to(&mut Float32Type::nan::<{ Float32Type::KIND as u8 }>()),
            c"T::NaN()",
            c"FloatOperationTyper<TestFixture::Bits>::Divide( Set({-inf, inf}), Constant(inf), this->zone())",
            337
        );
        expect_div!(
            self,
            Ptr::to(&mut set.call(initializer_list::of(&[-inf, inf]), 0)),
            Ptr::to(&mut constant.call(-inf)),
            Ptr::to(&mut Float32Type::nan::<{ Float32Type::KIND as u8 }>()),
            c"T::NaN()",
            c"FloatOperationTyper<TestFixture::Bits>::Divide( Set({-inf, inf}), Constant(-inf), this->zone())",
            338
        );
        rt::object!(AssertionResult, mut gtest_ar = cmp_helper_le_float_type::<32>(c"T::NaN()".p(), c"FloatOperationTyper<TestFixture::Bits>::Divide( Set({-inf, inf}), Set({-inf, inf}), this->zone())".p(), Ptr::to(&mut Float32Type::nan::<{ Float32Type::KIND as u8 }>()), Ptr::to(&mut FloatOperationTyper::<32>::divide(Ptr::to(&mut set.call(initializer_list::of(&[-inf, inf]), 0)), Ptr::to(&mut set.call(initializer_list::of(&[-inf, inf]), 0)), self.zone()))));
        if !gtest_ar.to_bool() {
            rt::object!(t = Message::construct());
            rt::object!(
                t_2 = AssertHelper::construct(
                    TestPartResultType::NonFatalFailure,
                    c"../../test/unittests/compiler/turboshaft/turboshaft-typer-unittest.cc".p(),
                    339,
                    gtest_ar.failure_message()
                )
            );
            t_2.assign(t);
        }
    }
}

impl FloatTyperTestDivideTest<Float64Type> {
    #[inline]
    pub unsafe fn construct(&self) {
        FloatTyperTest::<Float64Type>::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(FLOAT_TYPER_TEST_DIVIDE_TEST_FLOAT64_TYPE_VTABLE));
    }

    pub unsafe fn test_body(&self) {
        let mut constant = FloatTyperTestDivideTestTestBodyClosure::<Float64Type> { _empty: 0, _of: PhantomData };
        let mut set = FloatTyperTestDivideTestTestBodyClosure_2::<Float64Type> { this_: self.p(), _of: PhantomData };
        let mut range = FloatTyperTestDivideTestTestBodyClosure_3::<Float64Type> { this_: self.p(), _of: PhantomData };
        let nan = FloatTypeSpecial::NaN as u32;
        let mz = FloatTypeSpecial::MinusZero as u32;
        let inf: f64 = f64::INFINITY;
        {
            let unused_tmp_array_for_use_macro: [Use; 4] = [
                Use::new(Ptr::to(&mut rt::scoped(Slices::new(initializer_list::<Float64Type>::new())).0)),
                Use::new(constant.p()),
                Use::new(set.p()),
                Use::new(range.p()),
            ];
        }
        // 0 / x
        expect_div_2!(
            self,
            Ptr::to(&mut constant.call(0.0)),
            Ptr::to(&mut Float64Type::any(FloatTypeSpecial::NaN as u32 | FloatTypeSpecial::MinusZero as u32)),
            Ptr::to(&mut set.call(
                initializer_list::<f64>::of(&[0.0]),
                FloatTypeSpecial::NaN as u32 | FloatTypeSpecial::MinusZero as u32
            )),
            c"Set({0}, kNaN | kMZ)",
            c"FloatOperationTyper<TestFixture::Bits>::Divide( Constant(0.0), T::Any(), this->zone())",
            299
        );
        expect_div_2!(
            self,
            Ptr::to(&mut Float64Type::minus_zero::<{ Float64Type::KIND as u8 }>()),
            Ptr::to(&mut Float64Type::any(FloatTypeSpecial::NaN as u32 | FloatTypeSpecial::MinusZero as u32)),
            Ptr::to(&mut set.call(
                initializer_list::<f64>::of(&[0.0]),
                FloatTypeSpecial::NaN as u32 | FloatTypeSpecial::MinusZero as u32
            )),
            c"Set({0}, kNaN | kMZ)",
            c"FloatOperationTyper<TestFixture::Bits>::Divide( T::MinusZero(), T::Any(), this->zone())",
            300
        );
        expect_div_2!(
            self,
            Ptr::to(&mut constant.call(0.0)),
            Ptr::to(&mut range.call(0.001, inf, 0)),
            Ptr::to(&mut constant.call(0.0)),
            c"Constant(0)",
            c"FloatOperationTyper<TestFixture::Bits>::Divide( Constant(0.0), Range(0.001, inf), this->zone())",
            301
        );
        expect_div_2!(
            self,
            Ptr::to(&mut Float64Type::minus_zero::<{ Float64Type::KIND as u8 }>()),
            Ptr::to(&mut range.call(0.001, inf, 0)),
            Ptr::to(&mut Float64Type::minus_zero::<{ Float64Type::KIND as u8 }>()),
            c"T::MinusZero()",
            c"FloatOperationTyper<TestFixture::Bits>::Divide( T::MinusZero(), Range(0.001, inf), this->zone())",
            302
        );
        expect_div_2!(
            self,
            Ptr::to(&mut constant.call(0.0)),
            Ptr::to(&mut range.call(-inf, -0.001, 0)),
            Ptr::to(&mut Float64Type::minus_zero::<{ Float64Type::KIND as u8 }>()),
            c"T::MinusZero()",
            c"FloatOperationTyper<TestFixture::Bits>::Divide( Constant(0.0), Range(-inf, -0.001), this->zone())",
            303
        );
        expect_div_2!(
            self,
            Ptr::to(&mut Float64Type::minus_zero::<{ Float64Type::KIND as u8 }>()),
            Ptr::to(&mut range.call(-inf, -0.001, 0)),
            Ptr::to(&mut constant.call(0.0)),
            c"Constant(0)",
            c"FloatOperationTyper<TestFixture::Bits>::Divide( T::MinusZero(), Range(-inf, -0.001), this->zone())",
            304
        );
        expect_div_2!(
            self,
            Ptr::to(&mut set.call(initializer_list::<f64>::of(&[0.0]), mz)),
            Ptr::to(&mut constant.call(3.0)),
            Ptr::to(&mut set.call(initializer_list::<f64>::of(&[0.0]), mz)),
            c"Set({0}, kMZ)",
            c"FloatOperationTyper<TestFixture::Bits>::Divide( Set({0.0}, kMZ), Constant(3), this->zone())",
            305
        );
        expect_div_2!(
            self,
            Ptr::to(&mut set.call(initializer_list::<f64>::of(&[0.0]), 0)),
            Ptr::to(&mut set.call(initializer_list::<f64>::of(&[-2.5, 0.0, 1.5]), 0)),
            Ptr::to(&mut set.call(
                initializer_list::<f64>::of(&[0.0]),
                FloatTypeSpecial::NaN as u32 | FloatTypeSpecial::MinusZero as u32
            )),
            c"Set({0.0}, kNaN | kMZ)",
            c"FloatOperationTyper<TestFixture::Bits>::Divide( Set({0.0}), Set({-2.5, 0.0, 1.5}), this->zone())",
            306
        );
        expect_div_2!(
            self,
            Ptr::to(&mut set.call(initializer_list::<f64>::of(&[0.0]), mz)),
            Ptr::to(&mut set.call(initializer_list::<f64>::of(&[-2.5, 0.0, 1.5]), 0)),
            Ptr::to(&mut set.call(
                initializer_list::<f64>::of(&[0.0]),
                FloatTypeSpecial::NaN as u32 | FloatTypeSpecial::MinusZero as u32
            )),
            c"Set({0.0}, kNaN | kMZ)",
            c"FloatOperationTyper<TestFixture::Bits>::Divide( Set({0.0}, kMZ), Set({-2.5, 0.0, 1.5}), this->zone())",
            307
        );
        expect_div_2!(
            self,
            Ptr::to(&mut set.call(initializer_list::<f64>::of(&[0.0]), 0)),
            Ptr::to(&mut set.call(initializer_list::<f64>::of(&[1.5]), mz)),
            Ptr::to(&mut set.call(initializer_list::<f64>::of(&[0.0]), nan)),
            c"Set({0.0}, kNaN)",
            c"FloatOperationTyper<TestFixture::Bits>::Divide( Set({0.0}), Set({1.5}, kMZ), this->zone())",
            308
        );
        expect_div_2!(
            self,
            Ptr::to(&mut set.call(initializer_list::<f64>::of(&[0.0]), mz)),
            Ptr::to(&mut set.call(initializer_list::<f64>::of(&[1.5]), mz)),
            Ptr::to(&mut set.call(
                initializer_list::<f64>::of(&[0.0]),
                FloatTypeSpecial::NaN as u32 | FloatTypeSpecial::MinusZero as u32
            )),
            c"Set({0.0}, kNaN | kMZ)",
            c"FloatOperationTyper<TestFixture::Bits>::Divide( Set({0.0}, kMZ), Set({1.5}, kMZ), this->zone())",
            309
        );
        // x / 0
        expect_div_2!(
            self,
            Ptr::to(&mut constant.call(1.0)),
            Ptr::to(&mut constant.call(0.0)),
            Ptr::to(&mut constant.call(inf)),
            c"Constant(inf)",
            c"FloatOperationTyper<TestFixture::Bits>::Divide( Constant(1.0), Constant(0), this->zone())",
            312
        );
        expect_div_2!(
            self,
            Ptr::to(&mut constant.call(1.0)),
            Ptr::to(&mut Float64Type::minus_zero::<{ Float64Type::KIND as u8 }>()),
            Ptr::to(&mut constant.call(-inf)),
            c"Constant(-inf)",
            c"FloatOperationTyper<TestFixture::Bits>::Divide( Constant(1.0), T::MinusZero(), this->zone())",
            313
        );
        expect_div_2!(
            self,
            Ptr::to(&mut constant.call(inf)),
            Ptr::to(&mut constant.call(0.0)),
            Ptr::to(&mut constant.call(inf)),
            c"Constant(inf)",
            c"FloatOperationTyper<TestFixture::Bits>::Divide( Constant(inf), Constant(0), this->zone())",
            314
        );
        expect_div_2!(
            self,
            Ptr::to(&mut constant.call(inf)),
            Ptr::to(&mut Float64Type::minus_zero::<{ Float64Type::KIND as u8 }>()),
            Ptr::to(&mut constant.call(-inf)),
            c"Constant(-inf)",
            c"FloatOperationTyper<TestFixture::Bits>::Divide( Constant(inf), T::MinusZero(), this->zone())",
            315
        );
        expect_div_2!(
            self,
            Ptr::to(&mut constant.call(-1.0)),
            Ptr::to(&mut constant.call(0.0)),
            Ptr::to(&mut constant.call(-inf)),
            c"Constant(-inf)",
            c"FloatOperationTyper<TestFixture::Bits>::Divide( Constant(-1.0), Constant(0), this->zone())",
            316
        );
        expect_div_2!(
            self,
            Ptr::to(&mut constant.call(-1.0)),
            Ptr::to(&mut Float64Type::minus_zero::<{ Float64Type::KIND as u8 }>()),
            Ptr::to(&mut constant.call(inf)),
            c"Constant(inf)",
            c"FloatOperationTyper<TestFixture::Bits>::Divide( Constant(-1.0), T::MinusZero(), this->zone())",
            317
        );
        expect_div_2!(
            self,
            Ptr::to(&mut constant.call(-inf)),
            Ptr::to(&mut constant.call(0.0)),
            Ptr::to(&mut constant.call(-inf)),
            c"Constant(-inf)",
            c"FloatOperationTyper<TestFixture::Bits>::Divide( Constant(-inf), Constant(0), this->zone())",
            318
        );
        expect_div_2!(
            self,
            Ptr::to(&mut constant.call(-inf)),
            Ptr::to(&mut Float64Type::minus_zero::<{ Float64Type::KIND as u8 }>()),
            Ptr::to(&mut constant.call(inf)),
            c"Constant(inf)",
            c"FloatOperationTyper<TestFixture::Bits>::Divide( Constant(-inf), T::MinusZero(), this->zone())",
            319
        );
        expect_div_2!(
            self,
            Ptr::to(&mut constant.call(1.5)),
            Ptr::to(&mut set.call(initializer_list::<f64>::of(&[0.0]), mz)),
            Ptr::to(&mut set.call(initializer_list::of(&[-inf, inf]), 0)),
            c"Set({-inf, inf})",
            c"FloatOperationTyper<TestFixture::Bits>::Divide( Constant(1.5), Set({0.0}, kMZ), this->zone())",
            320
        );
        expect_div_2!(
            self,
            Ptr::to(&mut constant.call(-1.5)),
            Ptr::to(&mut set.call(initializer_list::<f64>::of(&[0.0]), mz)),
            Ptr::to(&mut set.call(initializer_list::of(&[-inf, inf]), 0)),
            c"Set({-inf, inf})",
            c"FloatOperationTyper<TestFixture::Bits>::Divide( Constant(-1.5), Set({0.0}, kMZ), this->zone())",
            321
        );
        expect_div_2!(
            self,
            Ptr::to(&mut set.call(initializer_list::<f64>::of(&[1.5]), mz)),
            Ptr::to(&mut set.call(initializer_list::<f64>::of(&[0.0]), mz)),
            Ptr::to(&mut set.call(initializer_list::of(&[-inf, inf]), nan)),
            c"Set({-inf, inf}, kNaN)",
            c"FloatOperationTyper<TestFixture::Bits>::Divide( Set({1.5}, kMZ), Set({0.0}, kMZ), this->zone())",
            322
        );
        expect_div_2!(
            self,
            Ptr::to(&mut set.call(initializer_list::<f64>::of(&[-1.5]), mz)),
            Ptr::to(&mut set.call(initializer_list::<f64>::of(&[0.0]), mz)),
            Ptr::to(&mut set.call(initializer_list::of(&[-inf, inf]), nan)),
            c"Set({-inf, inf}, kNaN)",
            c"FloatOperationTyper<TestFixture::Bits>::Divide( Set({-1.5}, kMZ), Set({0.0}, kMZ), this->zone())",
            323
        );
        // 0 / 0
        expect_div_2!(
            self,
            Ptr::to(&mut constant.call(0.0)),
            Ptr::to(&mut constant.call(0.0)),
            Ptr::to(&mut Float64Type::nan::<{ Float64Type::KIND as u8 }>()),
            c"T::NaN()",
            c"FloatOperationTyper<TestFixture::Bits>::Divide( Constant(0), Constant(0), this->zone())",
            326
        );
        expect_div_2!(
            self,
            Ptr::to(&mut constant.call(0.0)),
            Ptr::to(&mut Float64Type::minus_zero::<{ Float64Type::KIND as u8 }>()),
            Ptr::to(&mut Float64Type::nan::<{ Float64Type::KIND as u8 }>()),
            c"T::NaN()",
            c"FloatOperationTyper<TestFixture::Bits>::Divide( Constant(0), T::MinusZero(), this->zone())",
            327
        );
        expect_div_2!(
            self,
            Ptr::to(&mut Float64Type::minus_zero::<{ Float64Type::KIND as u8 }>()),
            Ptr::to(&mut constant.call(0.0)),
            Ptr::to(&mut Float64Type::nan::<{ Float64Type::KIND as u8 }>()),
            c"T::NaN()",
            c"FloatOperationTyper<TestFixture::Bits>::Divide( T::MinusZero(), Constant(0), this->zone())",
            328
        );
        expect_div_2!(
            self,
            Ptr::to(&mut Float64Type::minus_zero::<{ Float64Type::KIND as u8 }>()),
            Ptr::to(&mut Float64Type::minus_zero::<{ Float64Type::KIND as u8 }>()),
            Ptr::to(&mut Float64Type::nan::<{ Float64Type::KIND as u8 }>()),
            c"T::NaN()",
            c"FloatOperationTyper<TestFixture::Bits>::Divide( T::MinusZero(), T::MinusZero(), this->zone())",
            329
        );
        expect_div_2!(
            self,
            Ptr::to(&mut set.call(initializer_list::<f64>::of(&[0.0]), mz)),
            Ptr::to(&mut set.call(initializer_list::<f64>::of(&[1.0]), mz)),
            Ptr::to(&mut set.call(
                initializer_list::<f64>::of(&[0.0]),
                FloatTypeSpecial::NaN as u32 | FloatTypeSpecial::MinusZero as u32
            )),
            c"Set({0}, kNaN | kMZ)",
            c"FloatOperationTyper<TestFixture::Bits>::Divide( Set({0}, kMZ), Set({1}, kMZ), this->zone())",
            330
        );
        // inf / inf
        expect_div_2!(
            self,
            Ptr::to(&mut constant.call(inf)),
            Ptr::to(&mut constant.call(inf)),
            Ptr::to(&mut Float64Type::nan::<{ Float64Type::KIND as u8 }>()),
            c"T::NaN()",
            c"FloatOperationTyper<TestFixture::Bits>::Divide( Constant(inf), Constant(inf), this->zone())",
            333
        );
        expect_div_2!(
            self,
            Ptr::to(&mut constant.call(inf)),
            Ptr::to(&mut constant.call(-inf)),
            Ptr::to(&mut Float64Type::nan::<{ Float64Type::KIND as u8 }>()),
            c"T::NaN()",
            c"FloatOperationTyper<TestFixture::Bits>::Divide( Constant(inf), Constant(-inf), this->zone())",
            334
        );
        expect_div_2!(
            self,
            Ptr::to(&mut constant.call(-inf)),
            Ptr::to(&mut constant.call(inf)),
            Ptr::to(&mut Float64Type::nan::<{ Float64Type::KIND as u8 }>()),
            c"T::NaN()",
            c"FloatOperationTyper<TestFixture::Bits>::Divide( Constant(-inf), Constant(inf), this->zone())",
            335
        );
        expect_div_2!(
            self,
            Ptr::to(&mut constant.call(-inf)),
            Ptr::to(&mut constant.call(-inf)),
            Ptr::to(&mut Float64Type::nan::<{ Float64Type::KIND as u8 }>()),
            c"T::NaN()",
            c"FloatOperationTyper<TestFixture::Bits>::Divide( Constant(-inf), Constant(-inf), this->zone())",
            336
        );
        expect_div_2!(
            self,
            Ptr::to(&mut set.call(initializer_list::of(&[-inf, inf]), 0)),
            Ptr::to(&mut constant.call(inf)),
            Ptr::to(&mut Float64Type::nan::<{ Float64Type::KIND as u8 }>()),
            c"T::NaN()",
            c"FloatOperationTyper<TestFixture::Bits>::Divide( Set({-inf, inf}), Constant(inf), this->zone())",
            337
        );
        expect_div_2!(
            self,
            Ptr::to(&mut set.call(initializer_list::of(&[-inf, inf]), 0)),
            Ptr::to(&mut constant.call(-inf)),
            Ptr::to(&mut Float64Type::nan::<{ Float64Type::KIND as u8 }>()),
            c"T::NaN()",
            c"FloatOperationTyper<TestFixture::Bits>::Divide( Set({-inf, inf}), Constant(-inf), this->zone())",
            338
        );
        rt::object!(AssertionResult, mut gtest_ar = cmp_helper_le_float_type::<64>(c"T::NaN()".p(), c"FloatOperationTyper<TestFixture::Bits>::Divide( Set({-inf, inf}), Set({-inf, inf}), this->zone())".p(), Ptr::to(&mut Float64Type::nan::<{ Float64Type::KIND as u8 }>()), Ptr::to(&mut FloatOperationTyper::<64>::divide(Ptr::to(&mut set.call(initializer_list::of(&[-inf, inf]), 0)), Ptr::to(&mut set.call(initializer_list::of(&[-inf, inf]), 0)), self.zone()))));
        if !gtest_ar.to_bool() {
            rt::object!(t = Message::construct());
            rt::object!(
                t_2 = AssertHelper::construct(
                    TestPartResultType::NonFatalFailure,
                    c"../../test/unittests/compiler/turboshaft/turboshaft-typer-unittest.cc".p(),
                    339,
                    gtest_ar.failure_message()
                )
            );
            t_2.assign(t);
        }
    }
}

pub static FLOAT_TYPER_TEST_DIVIDE_TEST_FLOAT32_TYPE_VTABLE: rt::Const<(
    rt::VTable<FloatTyperTestDivideTestVtable<Float32Type>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: FloatTyperTestDivideTestVtable::<Float32Type> {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
        tear_down: |p0| unsafe { Ptr::new(p0 as *mut Test).tear_down() },
        test_body: |p0| unsafe { (*p0).test_body() },
        setup: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Test).setup();
            p_.raw()
        },
        _of: PhantomData,
    },
},));

pub static FLOAT_TYPER_TEST_DIVIDE_TEST_FLOAT64_TYPE_VTABLE: rt::Const<(
    rt::VTable<FloatTyperTestDivideTestVtable<Float64Type>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: FloatTyperTestDivideTestVtable::<Float64Type> {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
        tear_down: |p0| unsafe { Ptr::new(p0 as *mut Test).tear_down() },
        test_body: |p0| unsafe { (*p0).test_body() },
        setup: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Test).setup();
            p_.raw()
        },
        _of: PhantomData,
    },
},));

impl FloatTyperTestSetWithSpecialsAndOverflowTest<Float32Type> {
    #[inline]
    pub unsafe fn construct(&self) {
        FloatTyperTest::<Float32Type>::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(FLOAT_TYPER_TEST_SET_WITH_SPECIALS_AND_OVERFLOW_TEST_FLOAT32_TYPE_VTABLE));
    }

    pub unsafe fn test_body(&self) {
        let mut constant = FloatTyperTestSetWithSpecialsAndOverflowTestTestBodyClosure_2::<Float32Type> {
            _empty: 0,
            _of: PhantomData,
        };
        let mut set = FloatTyperTestSetWithSpecialsAndOverflowTestTestBodyClosure_3::<Float32Type> {
            this_: self.p(),
            _of: PhantomData,
        };
        let mut range = FloatTyperTestSetWithSpecialsAndOverflowTestTestBodyClosure::<Float32Type> {
            this_: self.p(),
            _of: PhantomData,
        };
        let nan_2 = NAN_V_32;
        {
            let unused_tmp_array_for_use_macro: [Use; 4] = [
                Use::new(Ptr::to(&mut rt::scoped(Slices::new(initializer_list::<Float32Type>::new())).0)),
                Use::new(constant.p()),
                Use::new(set.p()),
                Use::new(range.p()),
            ];
        }
        // 1. Set with NaN, -0.0, duplicate values, and out-of-order floats.
        {
            rt::scoped!(vector<f32, allocator<f32>>, raw_elements = vector::from_initializer_list(initializer_list::of(&[nan_2, 42.0f64 as f32, -0.0f64 as f32, -5.0f64 as f32, nan_2, -0.0f64 as f32, 42.0f64 as f32])));
            let result = FloatOperationTyper::<32>::set(
                Ptr::to(&mut rt::scoped(vector::new_copy(raw_elements.p())).0),
                0,
                self.zone(),
            );
            expect_true!(
                result.has_nan(),
                c"../../test/unittests/compiler/turboshaft/turboshaft-typer-unittest.cc",
                c"result.has_nan()",
                356
            );
            expect_true!(
                result.has_minus_zero(),
                c"../../test/unittests/compiler/turboshaft/turboshaft-typer-unittest.cc",
                c"result.has_minus_zero()",
                357
            );
            expect_true!(
                result.contains(42.0f64 as f32),
                c"../../test/unittests/compiler/turboshaft/turboshaft-typer-unittest.cc",
                c"result.Contains(static_cast<float_t>(42.0))",
                358
            );
            expect_true!(
                result.contains(-5.0f64 as f32),
                c"../../test/unittests/compiler/turboshaft/turboshaft-typer-unittest.cc",
                c"result.Contains(static_cast<float_t>(-5.0))",
                359
            );
            expect_false!(
                result.contains(0.0f64 as f32),
                c"../../test/unittests/compiler/turboshaft/turboshaft-typer-unittest.cc",
                c"result.Contains(static_cast<float_t>(0.0))",
                360
            );
            expect_false_2!(
                result.contains(1.0f64 as f32),
                c"../../test/unittests/compiler/turboshaft/turboshaft-typer-unittest.cc",
                c"result.Contains(static_cast<float_t>(1.0))",
                361
            );
        }
        // 2. Set with only NaN and -0.0.
        {
            rt::scoped!(vector<f32, allocator<f32>>, raw_elements = vector::from_initializer_list(initializer_list::of(&[nan_2, -0.0f64 as f32, nan_2])));
            let result = FloatOperationTyper::<32>::set(
                Ptr::to(&mut rt::scoped(vector::new_copy(raw_elements.p())).0),
                0,
                self.zone(),
            );
            expect_true!(
                result.is_only_special_values(),
                c"../../test/unittests/compiler/turboshaft/turboshaft-typer-unittest.cc",
                c"result.is_only_special_values()",
                369
            );
            expect_true!(
                result.has_nan(),
                c"../../test/unittests/compiler/turboshaft/turboshaft-typer-unittest.cc",
                c"result.has_nan()",
                370
            );
            expect_true_2!(
                result.has_minus_zero(),
                c"../../test/unittests/compiler/turboshaft/turboshaft-typer-unittest.cc",
                c"result.has_minus_zero()",
                371
            );
        }
        // 3. Set with elements exceeding kMaxSetSize -> converts to Range.
        rt::scoped!(vector<f32, allocator<f32>>, raw_elements = vector::<f32, allocator<f32>>::new());
        for i in 0..FLOAT_TYPE_MAX_SET_SIZE + 5 {
            raw_elements.push_back_move(i.wrapping_mul(10) as f32);
        }
        let result = FloatOperationTyper::<32>::set(
            Ptr::to(&mut rt::scoped(vector::new_copy(raw_elements.p())).0),
            0,
            self.zone(),
        );
        expect_true!(
            result.is_range(),
            c"../../test/unittests/compiler/turboshaft/turboshaft-typer-unittest.cc",
            c"result.is_range()",
            382
        );
        expect_eq!(
            Ptr::to(&mut result.range_min()),
            Ptr::to(&mut (0.0f64 as f32)),
            f32,
            f32,
            c"result.range_min()",
            c"static_cast<float_t>(0.0)",
            c"../../test/unittests/compiler/turboshaft/turboshaft-typer-unittest.cc",
            383
        );
        expect_eq!(
            Ptr::to(&mut result.range_max()),
            Ptr::to(&mut (((FLOAT_TYPE_MAX_SET_SIZE + 4) * 10) as f32)),
            f32,
            f32,
            c"result.range_max()",
            c"static_cast<float_t>((T::kMaxSetSize + 4) * 10)",
            c"../../test/unittests/compiler/turboshaft/turboshaft-typer-unittest.cc",
            385
        );
        expect_true!(
            result.contains(20.0f64 as f32),
            c"../../test/unittests/compiler/turboshaft/turboshaft-typer-unittest.cc",
            c"result.Contains(static_cast<float_t>(20.0))",
            386
        );
        expect_true_2!(
            result.contains(15.0f64 as f32),
            c"../../test/unittests/compiler/turboshaft/turboshaft-typer-unittest.cc",
            c"result.Contains(static_cast<float_t>(15.0))",
            387
        );
    }
}

impl FloatTyperTestSetWithSpecialsAndOverflowTest<Float64Type> {
    #[inline]
    pub unsafe fn construct(&self) {
        FloatTyperTest::<Float64Type>::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(FLOAT_TYPER_TEST_SET_WITH_SPECIALS_AND_OVERFLOW_TEST_FLOAT64_TYPE_VTABLE));
    }

    pub unsafe fn test_body(&self) {
        let mut constant = FloatTyperTestSetWithSpecialsAndOverflowTestTestBodyClosure_2::<Float64Type> {
            _empty: 0,
            _of: PhantomData,
        };
        let mut set = FloatTyperTestSetWithSpecialsAndOverflowTestTestBodyClosure_3::<Float64Type> {
            this_: self.p(),
            _of: PhantomData,
        };
        let mut range = FloatTyperTestSetWithSpecialsAndOverflowTestTestBodyClosure::<Float64Type> {
            this_: self.p(),
            _of: PhantomData,
        };
        let nan_2 = NAN_V_64;
        {
            let unused_tmp_array_for_use_macro: [Use; 4] = [
                Use::new(Ptr::to(&mut rt::scoped(Slices::new(initializer_list::<Float64Type>::new())).0)),
                Use::new(constant.p()),
                Use::new(set.p()),
                Use::new(range.p()),
            ];
        }
        // 1. Set with NaN, -0.0, duplicate values, and out-of-order floats.
        {
            rt::scoped!(vector<f64, allocator<f64>>, raw_elements = vector::from_initializer_list(initializer_list::of(&[nan_2, 42.0, -0.0, -5.0, nan_2, -0.0, 42.0])));
            let result = FloatOperationTyper::<64>::set(
                Ptr::to(&mut rt::scoped(vector::new_copy(raw_elements.p())).0),
                0,
                self.zone(),
            );
            expect_true!(
                result.has_nan(),
                c"../../test/unittests/compiler/turboshaft/turboshaft-typer-unittest.cc",
                c"result.has_nan()",
                356
            );
            expect_true!(
                result.has_minus_zero(),
                c"../../test/unittests/compiler/turboshaft/turboshaft-typer-unittest.cc",
                c"result.has_minus_zero()",
                357
            );
            expect_true!(
                result.contains(42.0),
                c"../../test/unittests/compiler/turboshaft/turboshaft-typer-unittest.cc",
                c"result.Contains(static_cast<float_t>(42.0))",
                358
            );
            expect_true!(
                result.contains(-5.0),
                c"../../test/unittests/compiler/turboshaft/turboshaft-typer-unittest.cc",
                c"result.Contains(static_cast<float_t>(-5.0))",
                359
            );
            expect_false!(
                result.contains(0.0),
                c"../../test/unittests/compiler/turboshaft/turboshaft-typer-unittest.cc",
                c"result.Contains(static_cast<float_t>(0.0))",
                360
            );
            expect_false_2!(
                result.contains(1.0),
                c"../../test/unittests/compiler/turboshaft/turboshaft-typer-unittest.cc",
                c"result.Contains(static_cast<float_t>(1.0))",
                361
            );
        }
        // 2. Set with only NaN and -0.0.
        {
            rt::scoped!(vector<f64, allocator<f64>>, raw_elements = vector::from_initializer_list(initializer_list::of(&[nan_2, -0.0, nan_2])));
            let result = FloatOperationTyper::<64>::set(
                Ptr::to(&mut rt::scoped(vector::new_copy(raw_elements.p())).0),
                0,
                self.zone(),
            );
            expect_true!(
                result.is_only_special_values(),
                c"../../test/unittests/compiler/turboshaft/turboshaft-typer-unittest.cc",
                c"result.is_only_special_values()",
                369
            );
            expect_true!(
                result.has_nan(),
                c"../../test/unittests/compiler/turboshaft/turboshaft-typer-unittest.cc",
                c"result.has_nan()",
                370
            );
            expect_true_2!(
                result.has_minus_zero(),
                c"../../test/unittests/compiler/turboshaft/turboshaft-typer-unittest.cc",
                c"result.has_minus_zero()",
                371
            );
        }
        // 3. Set with elements exceeding kMaxSetSize -> converts to Range.
        rt::scoped!(vector<f64, allocator<f64>>, raw_elements = vector::<f64, allocator<f64>>::new());
        for i in 0..FLOAT_TYPE_MAX_SET_SIZE + 5 {
            raw_elements.push_back_move(i.wrapping_mul(10) as f64);
        }
        let result = FloatOperationTyper::<64>::set(
            Ptr::to(&mut rt::scoped(vector::new_copy(raw_elements.p())).0),
            0,
            self.zone(),
        );
        expect_true!(
            result.is_range(),
            c"../../test/unittests/compiler/turboshaft/turboshaft-typer-unittest.cc",
            c"result.is_range()",
            382
        );
        expect_eq!(
            Ptr::to(&mut result.range_min()),
            Ptr::to(&mut 0.0),
            f64,
            f64,
            c"result.range_min()",
            c"static_cast<float_t>(0.0)",
            c"../../test/unittests/compiler/turboshaft/turboshaft-typer-unittest.cc",
            383
        );
        expect_eq!(
            Ptr::to(&mut result.range_max()),
            Ptr::to(&mut (((FLOAT_TYPE_MAX_SET_SIZE + 4) * 10) as f64)),
            f64,
            f64,
            c"result.range_max()",
            c"static_cast<float_t>((T::kMaxSetSize + 4) * 10)",
            c"../../test/unittests/compiler/turboshaft/turboshaft-typer-unittest.cc",
            385
        );
        expect_true!(
            result.contains(20.0),
            c"../../test/unittests/compiler/turboshaft/turboshaft-typer-unittest.cc",
            c"result.Contains(static_cast<float_t>(20.0))",
            386
        );
        expect_true_2!(
            result.contains(15.0),
            c"../../test/unittests/compiler/turboshaft/turboshaft-typer-unittest.cc",
            c"result.Contains(static_cast<float_t>(15.0))",
            387
        );
    }
}

pub static FLOAT_TYPER_TEST_SET_WITH_SPECIALS_AND_OVERFLOW_TEST_FLOAT32_TYPE_VTABLE: rt::Const<(
    rt::VTable<FloatTyperTestSetWithSpecialsAndOverflowTestVtable<Float32Type>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: FloatTyperTestSetWithSpecialsAndOverflowTestVtable::<Float32Type> {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
        tear_down: |p0| unsafe { Ptr::new(p0 as *mut Test).tear_down() },
        test_body: |p0| unsafe { (*p0).test_body() },
        setup: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Test).setup();
            p_.raw()
        },
        _of: PhantomData,
    },
},));

pub static FLOAT_TYPER_TEST_SET_WITH_SPECIALS_AND_OVERFLOW_TEST_FLOAT64_TYPE_VTABLE: rt::Const<(
    rt::VTable<FloatTyperTestSetWithSpecialsAndOverflowTestVtable<Float64Type>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: FloatTyperTestSetWithSpecialsAndOverflowTestVtable::<Float64Type> {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
        tear_down: |p0| unsafe { Ptr::new(p0 as *mut Test).tear_down() },
        test_body: |p0| unsafe { (*p0).test_body() },
        setup: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Test).setup();
            p_.raw()
        },
        _of: PhantomData,
    },
},));
