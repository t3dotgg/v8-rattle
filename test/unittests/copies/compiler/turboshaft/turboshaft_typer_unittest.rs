// Copyright 2023 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/compiler/turboshaft/turboshaft-typer-unittest.cc

use crate::lib::initializer_list::initializer_list;
use crate::lib::memory::allocator;
use crate::lib::string::string;
use crate::lib::string_view::string_view;
use crate::lib::vector::vector;
use crate::src::base::macros::Use;
use crate::src::compiler::turboshaft::typer::{FloatOperationTyper, WordOperationTyper};
use crate::src::compiler::turboshaft::types::{
    FLOAT_TYPE_MAX_SET_SIZE, Float32Type, Float64Type, FloatTypeSpecial, NAN_V_32, NAN_V_64, Word32Type, Word64Type,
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
    WordTyperTestWidenExponentialTestVtable,
};
use crate::test_::unittests::test_utils::TestWithNativeContextAndZone;
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    AssertHelper, EqHelper, Test, cmp_helper_le, cmp_helper_le_float_type, cmp_helper_le_slices,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::{
    AssertionResult, AssertionResultExpectation,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_test_part::TestPartResultType;
use crate::third_party::googletest::src::googletest::src::gtest::get_bool_assertion_failure_message;

impl WordTyperTest<Word32Type> {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        TestWithNativeContextAndZone::destroy(this as *mut TestWithNativeContextAndZone);
    }

    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        TestWithNativeContextAndZone::construct(this as *mut TestWithNativeContextAndZone);
        *(this as *mut *const rt::Table) = rt::table!(WORD_TYPER_TEST_WORD32_TYPE_VTABLE);
    }
}

impl WordTyperTest<Word64Type> {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        TestWithNativeContextAndZone::destroy(this as *mut TestWithNativeContextAndZone);
    }

    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        TestWithNativeContextAndZone::construct(this as *mut TestWithNativeContextAndZone);
        *(this as *mut *const rt::Table) = rt::table!(WORD_TYPER_TEST_WORD64_TYPE_VTABLE);
    }
}

pub static WORD_TYPER_TEST_WORD32_TYPE_VTABLE: rt::Const<(rt::VTable<WordTyperTestVtable<Word32Type>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: WordTyperTestVtable::<Word32Type> {
            destroy: WordTyperTest::<Word32Type>::destroy,
            delete: |p0| unsafe {
                WordTyperTest::<Word32Type>::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
            tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
            test_body: |p0| rt::pure_virtual(),
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
            _of: std::marker::PhantomData,
        },
    },));

pub static WORD_TYPER_TEST_WORD64_TYPE_VTABLE: rt::Const<(rt::VTable<WordTyperTestVtable<Word64Type>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: WordTyperTestVtable::<Word64Type> {
            destroy: WordTyperTest::<Word64Type>::destroy,
            delete: |p0| unsafe {
                WordTyperTest::<Word64Type>::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
            tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
            test_body: |p0| rt::pure_virtual(),
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
            _of: std::marker::PhantomData,
        },
    },));

impl FloatTyperTest<Float32Type> {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        TestWithNativeContextAndZone::destroy(this as *mut TestWithNativeContextAndZone);
    }

    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        TestWithNativeContextAndZone::construct(this as *mut TestWithNativeContextAndZone);
        *(this as *mut *const rt::Table) = rt::table!(FLOAT_TYPER_TEST_FLOAT32_TYPE_VTABLE);
    }
}

impl FloatTyperTest<Float64Type> {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        TestWithNativeContextAndZone::destroy(this as *mut TestWithNativeContextAndZone);
    }

    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        TestWithNativeContextAndZone::construct(this as *mut TestWithNativeContextAndZone);
        *(this as *mut *const rt::Table) = rt::table!(FLOAT_TYPER_TEST_FLOAT64_TYPE_VTABLE);
    }
}

pub static FLOAT_TYPER_TEST_FLOAT32_TYPE_VTABLE: rt::Const<(rt::VTable<FloatTyperTestVtable<Float32Type>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: FloatTyperTestVtable::<Float32Type> {
            destroy: FloatTyperTest::<Float32Type>::destroy,
            delete: |p0| unsafe {
                FloatTyperTest::<Float32Type>::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
            tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
            test_body: |p0| rt::pure_virtual(),
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
            _of: std::marker::PhantomData,
        },
    },));

pub static FLOAT_TYPER_TEST_FLOAT64_TYPE_VTABLE: rt::Const<(rt::VTable<FloatTyperTestVtable<Float64Type>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: FloatTyperTestVtable::<Float64Type> {
            destroy: FloatTyperTest::<Float64Type>::destroy,
            delete: |p0| unsafe {
                FloatTyperTest::<Float64Type>::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
            tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
            test_body: |p0| rt::pure_virtual(),
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
            _of: std::marker::PhantomData,
        },
    },));

impl WordTyperTestAddTest<Word32Type> {
    pub unsafe fn test_body(this: *mut Self) {
        let max: u32 = u32::MAX;
        let mut constant =
            WordTyperTestAddTestTestBodyClosure_2::<Word32Type> { _empty: 0, _of: std::marker::PhantomData };
        let mut set =
            WordTyperTestAddTestTestBodyClosure_3::<Word32Type> { this_: this, _of: std::marker::PhantomData };
        let mut range =
            WordTyperTestAddTestTestBodyClosure::<Word32Type> { this_: this, _of: std::marker::PhantomData };
        {
            let unused_tmp_array_for_use_macro: [Use; 4] = [
                Use::new::<Slices<Word32Type>>(
                    &mut rt::scoped(Slices::<Word32Type>::new(initializer_list::<Word32Type>::new())).0,
                ),
                Use::new::<WordTyperTestAddTestTestBodyClosure_2<Word32Type>>(&raw mut constant),
                Use::new::<WordTyperTestAddTestTestBodyClosure_3<Word32Type>>(&raw mut set),
                Use::new::<WordTyperTestAddTestTestBodyClosure<Word32Type>>(&raw mut range),
            ];
        }
        // Adding any.
        // Any + Any
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_le::<32>(
                &raw mut gtest_ar,
                c"T::Any()".as_ptr(),
                c"WordOperationTyper<TestFixture::Bits>::Add(T::Any(), T::Any(), this->zone())".as_ptr(),
                &Word32Type::any(),
                &WordOperationTyper::<32>::add(
                    &Word32Type::any(),
                    &Word32Type::any(),
                    TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone),
                ),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/compiler/turboshaft/turboshaft-typer-unittest.cc".as_ptr(),
                        87,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_le::<32>(
                &raw mut gtest_ar,
                c"T::Any()".as_ptr(),
                c"WordOperationTyper<TestFixture::Bits>::Add(T::Any(), T::Any(), this->zone())".as_ptr(),
                &Word32Type::any(),
                &WordOperationTyper::<32>::add(
                    &Word32Type::any(),
                    &Word32Type::any(),
                    TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone),
                ),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/compiler/turboshaft/turboshaft-typer-unittest.cc".as_ptr(),
                        87,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        // c + Any
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_le::<32>(
                &raw mut gtest_ar,
                c"T::Any()".as_ptr(),
                c"WordOperationTyper<TestFixture::Bits>::Add(Constant(42), T::Any(), this->zone())".as_ptr(),
                &Word32Type::any(),
                &WordOperationTyper::<32>::add(
                    &WordTyperTestAddTestTestBodyClosure_2::<Word32Type>::call::<u32>(&raw const constant, 42),
                    &Word32Type::any(),
                    TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone),
                ),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/compiler/turboshaft/turboshaft-typer-unittest.cc".as_ptr(),
                        89,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_le::<32>(
                &raw mut gtest_ar,
                c"T::Any()".as_ptr(),
                c"WordOperationTyper<TestFixture::Bits>::Add(T::Any(), Constant(42), this->zone())".as_ptr(),
                &Word32Type::any(),
                &WordOperationTyper::<32>::add(
                    &Word32Type::any(),
                    &WordTyperTestAddTestTestBodyClosure_2::<Word32Type>::call::<u32>(&raw const constant, 42),
                    TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone),
                ),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/compiler/turboshaft/turboshaft-typer-unittest.cc".as_ptr(),
                        89,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        // {x1, ..., xn} + Any
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_le::<32>(
                &raw mut gtest_ar,
                c"T::Any()".as_ptr(),
                c"WordOperationTyper<TestFixture::Bits>::Add(Set({8, 11, 922}), T::Any(), this->zone())".as_ptr(),
                &Word32Type::any(),
                &WordOperationTyper::<32>::add(
                    &WordTyperTestAddTestTestBodyClosure_3::<Word32Type>::call::<u32>(
                        &raw const set,
                        initializer_list::<u32>::of(&[8, 11, 922]),
                    ),
                    &Word32Type::any(),
                    TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone),
                ),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/compiler/turboshaft/turboshaft-typer-unittest.cc".as_ptr(),
                        91,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_le::<32>(
                &raw mut gtest_ar,
                c"T::Any()".as_ptr(),
                c"WordOperationTyper<TestFixture::Bits>::Add(T::Any(), Set({8, 11, 922}), this->zone())".as_ptr(),
                &Word32Type::any(),
                &WordOperationTyper::<32>::add(
                    &Word32Type::any(),
                    &WordTyperTestAddTestTestBodyClosure_3::<Word32Type>::call::<u32>(
                        &raw const set,
                        initializer_list::<u32>::of(&[8, 11, 922]),
                    ),
                    TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone),
                ),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/compiler/turboshaft/turboshaft-typer-unittest.cc".as_ptr(),
                        91,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        // [a, b] + Any
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_le::<32>(
                &raw mut gtest_ar,
                c"T::Any()".as_ptr(),
                c"WordOperationTyper<TestFixture::Bits>::Add(Range(800, 1020), T::Any(), this->zone())".as_ptr(),
                &Word32Type::any(),
                &WordOperationTyper::<32>::add(
                    &WordTyperTestAddTestTestBodyClosure::<Word32Type>::call::<u32>(&raw const range, 800, 1020),
                    &Word32Type::any(),
                    TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone),
                ),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/compiler/turboshaft/turboshaft-typer-unittest.cc".as_ptr(),
                        93,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_le::<32>(
                &raw mut gtest_ar,
                c"T::Any()".as_ptr(),
                c"WordOperationTyper<TestFixture::Bits>::Add(T::Any(), Range(800, 1020), this->zone())".as_ptr(),
                &Word32Type::any(),
                &WordOperationTyper::<32>::add(
                    &Word32Type::any(),
                    &WordTyperTestAddTestTestBodyClosure::<Word32Type>::call::<u32>(&raw const range, 800, 1020),
                    TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone),
                ),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/compiler/turboshaft/turboshaft-typer-unittest.cc".as_ptr(),
                        93,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        // Adding constants.
        // c' + c
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_le::<32>(
                &raw mut gtest_ar,
                c"Constant(8 + 10003)".as_ptr(),
                c"WordOperationTyper<TestFixture::Bits>::Add(Constant(8), Constant(10003), this->zone())".as_ptr(),
                &WordTyperTestAddTestTestBodyClosure_2::<Word32Type>::call::<u32>(
                    &raw const constant,
                    (8i32 + 10003) as u32,
                ),
                &WordOperationTyper::<32>::add(
                    &WordTyperTestAddTestTestBodyClosure_2::<Word32Type>::call::<u32>(&raw const constant, 8),
                    &WordTyperTestAddTestTestBodyClosure_2::<Word32Type>::call::<u32>(&raw const constant, 10003),
                    TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone),
                ),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/compiler/turboshaft/turboshaft-typer-unittest.cc".as_ptr(),
                        99,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_le::<32>(
                &raw mut gtest_ar,
                c"Constant(8 + 10003)".as_ptr(),
                c"WordOperationTyper<TestFixture::Bits>::Add(Constant(10003), Constant(8), this->zone())".as_ptr(),
                &WordTyperTestAddTestTestBodyClosure_2::<Word32Type>::call::<u32>(
                    &raw const constant,
                    (8i32 + 10003) as u32,
                ),
                &WordOperationTyper::<32>::add(
                    &WordTyperTestAddTestTestBodyClosure_2::<Word32Type>::call::<u32>(&raw const constant, 10003),
                    &WordTyperTestAddTestTestBodyClosure_2::<Word32Type>::call::<u32>(&raw const constant, 8),
                    TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone),
                ),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/compiler/turboshaft/turboshaft-typer-unittest.cc".as_ptr(),
                        99,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_le::<32>(
                &raw mut gtest_ar,
                c"Constant(max)".as_ptr(),
                c"WordOperationTyper<TestFixture::Bits>::Add(Constant(max), Constant(0), this->zone())".as_ptr(),
                &WordTyperTestAddTestTestBodyClosure_2::<Word32Type>::call::<u32>(&raw const constant, max),
                &WordOperationTyper::<32>::add(
                    &WordTyperTestAddTestTestBodyClosure_2::<Word32Type>::call::<u32>(&raw const constant, max),
                    &WordTyperTestAddTestTestBodyClosure_2::<Word32Type>::call::<u32>(&raw const constant, 0),
                    TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone),
                ),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/compiler/turboshaft/turboshaft-typer-unittest.cc".as_ptr(),
                        100,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_le::<32>(
                &raw mut gtest_ar,
                c"Constant(max)".as_ptr(),
                c"WordOperationTyper<TestFixture::Bits>::Add(Constant(0), Constant(max), this->zone())".as_ptr(),
                &WordTyperTestAddTestTestBodyClosure_2::<Word32Type>::call::<u32>(&raw const constant, max),
                &WordOperationTyper::<32>::add(
                    &WordTyperTestAddTestTestBodyClosure_2::<Word32Type>::call::<u32>(&raw const constant, 0),
                    &WordTyperTestAddTestTestBodyClosure_2::<Word32Type>::call::<u32>(&raw const constant, max),
                    TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone),
                ),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/compiler/turboshaft/turboshaft-typer-unittest.cc".as_ptr(),
                        100,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_le::<32>(
                &raw mut gtest_ar,
                c"Constant(3)".as_ptr(),
                c"WordOperationTyper<TestFixture::Bits>::Add(Constant(max - 8), Constant(12), this->zone())".as_ptr(),
                &WordTyperTestAddTestTestBodyClosure_2::<Word32Type>::call::<u32>(&raw const constant, 3),
                &WordOperationTyper::<32>::add(
                    &WordTyperTestAddTestTestBodyClosure_2::<Word32Type>::call::<u32>(
                        &raw const constant,
                        u32::MAX - 8,
                    ),
                    &WordTyperTestAddTestTestBodyClosure_2::<Word32Type>::call::<u32>(&raw const constant, 12),
                    TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone),
                ),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/compiler/turboshaft/turboshaft-typer-unittest.cc".as_ptr(),
                        101,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_le::<32>(
                &raw mut gtest_ar,
                c"Constant(3)".as_ptr(),
                c"WordOperationTyper<TestFixture::Bits>::Add(Constant(12), Constant(max - 8), this->zone())".as_ptr(),
                &WordTyperTestAddTestTestBodyClosure_2::<Word32Type>::call::<u32>(&raw const constant, 3),
                &WordOperationTyper::<32>::add(
                    &WordTyperTestAddTestTestBodyClosure_2::<Word32Type>::call::<u32>(&raw const constant, 12),
                    &WordTyperTestAddTestTestBodyClosure_2::<Word32Type>::call::<u32>(
                        &raw const constant,
                        u32::MAX - 8,
                    ),
                    TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone),
                ),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/compiler/turboshaft/turboshaft-typer-unittest.cc".as_ptr(),
                        101,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_le::<32>(
                &raw mut gtest_ar,
                c"Constant(max - 1)".as_ptr(),
                c"WordOperationTyper<TestFixture::Bits>::Add(Constant(max), Constant(max), this->zone())".as_ptr(),
                &WordTyperTestAddTestTestBodyClosure_2::<Word32Type>::call::<u32>(&raw const constant, u32::MAX - 1),
                &WordOperationTyper::<32>::add(
                    &WordTyperTestAddTestTestBodyClosure_2::<Word32Type>::call::<u32>(&raw const constant, max),
                    &WordTyperTestAddTestTestBodyClosure_2::<Word32Type>::call::<u32>(&raw const constant, max),
                    TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone),
                ),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/compiler/turboshaft/turboshaft-typer-unittest.cc".as_ptr(),
                        102,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_le::<32>(
                &raw mut gtest_ar,
                c"Constant(max - 1)".as_ptr(),
                c"WordOperationTyper<TestFixture::Bits>::Add(Constant(max), Constant(max), this->zone())".as_ptr(),
                &WordTyperTestAddTestTestBodyClosure_2::<Word32Type>::call::<u32>(&raw const constant, u32::MAX - 1),
                &WordOperationTyper::<32>::add(
                    &WordTyperTestAddTestTestBodyClosure_2::<Word32Type>::call::<u32>(&raw const constant, max),
                    &WordTyperTestAddTestTestBodyClosure_2::<Word32Type>::call::<u32>(&raw const constant, max),
                    TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone),
                ),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/compiler/turboshaft/turboshaft-typer-unittest.cc".as_ptr(),
                        102,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        // {x1, ..., xn} + c
        let set1 = WordTyperTestAddTestTestBodyClosure_3::<Word32Type>::call::<u32>(
            &raw const set,
            initializer_list::<u32>::of(&[0, 87]),
        );
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_le::<32>(
                &raw mut gtest_ar,
                c"set1".as_ptr(),
                c"WordOperationTyper<TestFixture::Bits>::Add(set1, Constant(0), this->zone())".as_ptr(),
                &raw const set1,
                &WordOperationTyper::<32>::add(
                    &raw const set1,
                    &WordTyperTestAddTestTestBodyClosure_2::<Word32Type>::call::<u32>(&raw const constant, 0),
                    TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone),
                ),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/compiler/turboshaft/turboshaft-typer-unittest.cc".as_ptr(),
                        105,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_le::<32>(
                &raw mut gtest_ar,
                c"set1".as_ptr(),
                c"WordOperationTyper<TestFixture::Bits>::Add(Constant(0), set1, this->zone())".as_ptr(),
                &raw const set1,
                &WordOperationTyper::<32>::add(
                    &WordTyperTestAddTestTestBodyClosure_2::<Word32Type>::call::<u32>(&raw const constant, 0),
                    &raw const set1,
                    TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone),
                ),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/compiler/turboshaft/turboshaft-typer-unittest.cc".as_ptr(),
                        105,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_le::<32>(
                &raw mut gtest_ar,
                c"Set({2005, 2092})".as_ptr(),
                c"WordOperationTyper<TestFixture::Bits>::Add(set1, Constant(2005), this->zone())".as_ptr(),
                &WordTyperTestAddTestTestBodyClosure_3::<Word32Type>::call::<u32>(
                    &raw const set,
                    initializer_list::<u32>::of(&[2005, 2092]),
                ),
                &WordOperationTyper::<32>::add(
                    &raw const set1,
                    &WordTyperTestAddTestTestBodyClosure_2::<Word32Type>::call::<u32>(&raw const constant, 2005),
                    TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone),
                ),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/compiler/turboshaft/turboshaft-typer-unittest.cc".as_ptr(),
                        106,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_le::<32>(
                &raw mut gtest_ar,
                c"Set({2005, 2092})".as_ptr(),
                c"WordOperationTyper<TestFixture::Bits>::Add(Constant(2005), set1, this->zone())".as_ptr(),
                &WordTyperTestAddTestTestBodyClosure_3::<Word32Type>::call::<u32>(
                    &raw const set,
                    initializer_list::<u32>::of(&[2005, 2092]),
                ),
                &WordOperationTyper::<32>::add(
                    &WordTyperTestAddTestTestBodyClosure_2::<Word32Type>::call::<u32>(&raw const constant, 2005),
                    &raw const set1,
                    TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone),
                ),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/compiler/turboshaft/turboshaft-typer-unittest.cc".as_ptr(),
                        106,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_le::<32>(
                &raw mut gtest_ar,
                c"Set({82, max - 4})".as_ptr(),
                c"WordOperationTyper<TestFixture::Bits>::Add(set1, Constant(max - 4), this->zone())".as_ptr(),
                &WordTyperTestAddTestTestBodyClosure_3::<Word32Type>::call::<u32>(
                    &raw const set,
                    initializer_list::<u32>::of(&[82, u32::MAX - 4]),
                ),
                &WordOperationTyper::<32>::add(
                    &raw const set1,
                    &WordTyperTestAddTestTestBodyClosure_2::<Word32Type>::call::<u32>(
                        &raw const constant,
                        u32::MAX - 4,
                    ),
                    TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone),
                ),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/compiler/turboshaft/turboshaft-typer-unittest.cc".as_ptr(),
                        107,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_le::<32>(
                &raw mut gtest_ar,
                c"Set({82, max - 4})".as_ptr(),
                c"WordOperationTyper<TestFixture::Bits>::Add(Constant(max - 4), set1, this->zone())".as_ptr(),
                &WordTyperTestAddTestTestBodyClosure_3::<Word32Type>::call::<u32>(
                    &raw const set,
                    initializer_list::<u32>::of(&[82, u32::MAX - 4]),
                ),
                &WordOperationTyper::<32>::add(
                    &WordTyperTestAddTestTestBodyClosure_2::<Word32Type>::call::<u32>(
                        &raw const constant,
                        u32::MAX - 4,
                    ),
                    &raw const set1,
                    TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone),
                ),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/compiler/turboshaft/turboshaft-typer-unittest.cc".as_ptr(),
                        107,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_le::<32>(
                &raw mut gtest_ar,
                c"Set({86, max})".as_ptr(),
                c"WordOperationTyper<TestFixture::Bits>::Add(set1, Constant(max), this->zone())".as_ptr(),
                &WordTyperTestAddTestTestBodyClosure_3::<Word32Type>::call::<u32>(
                    &raw const set,
                    initializer_list::of(&[86, max]),
                ),
                &WordOperationTyper::<32>::add(
                    &raw const set1,
                    &WordTyperTestAddTestTestBodyClosure_2::<Word32Type>::call::<u32>(&raw const constant, max),
                    TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone),
                ),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/compiler/turboshaft/turboshaft-typer-unittest.cc".as_ptr(),
                        108,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_le::<32>(
                &raw mut gtest_ar,
                c"Set({86, max})".as_ptr(),
                c"WordOperationTyper<TestFixture::Bits>::Add(Constant(max), set1, this->zone())".as_ptr(),
                &WordTyperTestAddTestTestBodyClosure_3::<Word32Type>::call::<u32>(
                    &raw const set,
                    initializer_list::of(&[86, max]),
                ),
                &WordOperationTyper::<32>::add(
                    &WordTyperTestAddTestTestBodyClosure_2::<Word32Type>::call::<u32>(&raw const constant, max),
                    &raw const set1,
                    TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone),
                ),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/compiler/turboshaft/turboshaft-typer-unittest.cc".as_ptr(),
                        108,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        let set2 = WordTyperTestAddTestTestBodyClosure_3::<Word32Type>::call::<u32>(
            &raw const set,
            initializer_list::<u32>::of(&[15, 25025, u32::MAX - 99]),
        );
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_le::<32>(
                &raw mut gtest_ar,
                c"set2".as_ptr(),
                c"WordOperationTyper<TestFixture::Bits>::Add(set2, Constant(0), this->zone())".as_ptr(),
                &raw const set2,
                &WordOperationTyper::<32>::add(
                    &raw const set2,
                    &WordTyperTestAddTestTestBodyClosure_2::<Word32Type>::call::<u32>(&raw const constant, 0),
                    TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone),
                ),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/compiler/turboshaft/turboshaft-typer-unittest.cc".as_ptr(),
                        110,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_le::<32>(
                &raw mut gtest_ar,
                c"set2".as_ptr(),
                c"WordOperationTyper<TestFixture::Bits>::Add(Constant(0), set2, this->zone())".as_ptr(),
                &raw const set2,
                &WordOperationTyper::<32>::add(
                    &WordTyperTestAddTestTestBodyClosure_2::<Word32Type>::call::<u32>(&raw const constant, 0),
                    &raw const set2,
                    TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone),
                ),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/compiler/turboshaft/turboshaft-typer-unittest.cc".as_ptr(),
                        110,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_le::<32>(
                &raw mut gtest_ar,
                c"Set({19, 25029, max - 95})".as_ptr(),
                c"WordOperationTyper<TestFixture::Bits>::Add(set2, Constant(4), this->zone())".as_ptr(),
                &WordTyperTestAddTestTestBodyClosure_3::<Word32Type>::call::<u32>(
                    &raw const set,
                    initializer_list::<u32>::of(&[19, 25029, u32::MAX - 95]),
                ),
                &WordOperationTyper::<32>::add(
                    &raw const set2,
                    &WordTyperTestAddTestTestBodyClosure_2::<Word32Type>::call::<u32>(&raw const constant, 4),
                    TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone),
                ),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/compiler/turboshaft/turboshaft-typer-unittest.cc".as_ptr(),
                        111,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_le::<32>(
                &raw mut gtest_ar,
                c"Set({19, 25029, max - 95})".as_ptr(),
                c"WordOperationTyper<TestFixture::Bits>::Add(Constant(4), set2, this->zone())".as_ptr(),
                &WordTyperTestAddTestTestBodyClosure_3::<Word32Type>::call::<u32>(
                    &raw const set,
                    initializer_list::<u32>::of(&[19, 25029, u32::MAX - 95]),
                ),
                &WordOperationTyper::<32>::add(
                    &WordTyperTestAddTestTestBodyClosure_2::<Word32Type>::call::<u32>(&raw const constant, 4),
                    &raw const set2,
                    TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone),
                ),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/compiler/turboshaft/turboshaft-typer-unittest.cc".as_ptr(),
                        111,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_le::<32>(
                &raw mut gtest_ar,
                c"Set({24974, max - 150, max - 35})".as_ptr(),
                c"WordOperationTyper<TestFixture::Bits>::Add(set2, Constant(max - 50), this->zone())".as_ptr(),
                &WordTyperTestAddTestTestBodyClosure_3::<Word32Type>::call::<u32>(
                    &raw const set,
                    initializer_list::<u32>::of(&[24974, u32::MAX - 150, u32::MAX - 35]),
                ),
                &WordOperationTyper::<32>::add(
                    &raw const set2,
                    &WordTyperTestAddTestTestBodyClosure_2::<Word32Type>::call::<u32>(
                        &raw const constant,
                        u32::MAX - 50,
                    ),
                    TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone),
                ),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/compiler/turboshaft/turboshaft-typer-unittest.cc".as_ptr(),
                        112,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_le::<32>(
                &raw mut gtest_ar,
                c"Set({24974, max - 150, max - 35})".as_ptr(),
                c"WordOperationTyper<TestFixture::Bits>::Add(Constant(max - 50), set2, this->zone())".as_ptr(),
                &WordTyperTestAddTestTestBodyClosure_3::<Word32Type>::call::<u32>(
                    &raw const set,
                    initializer_list::<u32>::of(&[24974, u32::MAX - 150, u32::MAX - 35]),
                ),
                &WordOperationTyper::<32>::add(
                    &WordTyperTestAddTestTestBodyClosure_2::<Word32Type>::call::<u32>(
                        &raw const constant,
                        u32::MAX - 50,
                    ),
                    &raw const set2,
                    TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone),
                ),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/compiler/turboshaft/turboshaft-typer-unittest.cc".as_ptr(),
                        112,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_le::<32>(
                &raw mut gtest_ar,
                c"Set({14, 25024, max - 100})".as_ptr(),
                c"WordOperationTyper<TestFixture::Bits>::Add(set2, Constant(max), this->zone())".as_ptr(),
                &WordTyperTestAddTestTestBodyClosure_3::<Word32Type>::call::<u32>(
                    &raw const set,
                    initializer_list::<u32>::of(&[14, 25024, u32::MAX - 100]),
                ),
                &WordOperationTyper::<32>::add(
                    &raw const set2,
                    &WordTyperTestAddTestTestBodyClosure_2::<Word32Type>::call::<u32>(&raw const constant, max),
                    TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone),
                ),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/compiler/turboshaft/turboshaft-typer-unittest.cc".as_ptr(),
                        113,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_le::<32>(
                &raw mut gtest_ar,
                c"Set({14, 25024, max - 100})".as_ptr(),
                c"WordOperationTyper<TestFixture::Bits>::Add(Constant(max), set2, this->zone())".as_ptr(),
                &WordTyperTestAddTestTestBodyClosure_3::<Word32Type>::call::<u32>(
                    &raw const set,
                    initializer_list::<u32>::of(&[14, 25024, u32::MAX - 100]),
                ),
                &WordOperationTyper::<32>::add(
                    &WordTyperTestAddTestTestBodyClosure_2::<Word32Type>::call::<u32>(&raw const constant, max),
                    &raw const set2,
                    TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone),
                ),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/compiler/turboshaft/turboshaft-typer-unittest.cc".as_ptr(),
                        113,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        // [a, b](non-wrapping) + c
        let range1 = WordTyperTestAddTestTestBodyClosure::<Word32Type>::call::<u32>(&raw const range, 13, 288);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_le::<32>(
                &raw mut gtest_ar,
                c"range1".as_ptr(),
                c"WordOperationTyper<TestFixture::Bits>::Add(range1, Constant(0), this->zone())".as_ptr(),
                &raw const range1,
                &WordOperationTyper::<32>::add(
                    &raw const range1,
                    &WordTyperTestAddTestTestBodyClosure_2::<Word32Type>::call::<u32>(&raw const constant, 0),
                    TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone),
                ),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/compiler/turboshaft/turboshaft-typer-unittest.cc".as_ptr(),
                        116,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_le::<32>(
                &raw mut gtest_ar,
                c"range1".as_ptr(),
                c"WordOperationTyper<TestFixture::Bits>::Add(Constant(0), range1, this->zone())".as_ptr(),
                &raw const range1,
                &WordOperationTyper::<32>::add(
                    &WordTyperTestAddTestTestBodyClosure_2::<Word32Type>::call::<u32>(&raw const constant, 0),
                    &raw const range1,
                    TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone),
                ),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/compiler/turboshaft/turboshaft-typer-unittest.cc".as_ptr(),
                        116,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_le::<32>(
                &raw mut gtest_ar,
                c"Range(825, 1100)".as_ptr(),
                c"WordOperationTyper<TestFixture::Bits>::Add(range1, Constant(812), this->zone())".as_ptr(),
                &WordTyperTestAddTestTestBodyClosure::<Word32Type>::call::<u32>(&raw const range, 825, 1100),
                &WordOperationTyper::<32>::add(
                    &raw const range1,
                    &WordTyperTestAddTestTestBodyClosure_2::<Word32Type>::call::<u32>(&raw const constant, 812),
                    TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone),
                ),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/compiler/turboshaft/turboshaft-typer-unittest.cc".as_ptr(),
                        117,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_le::<32>(
                &raw mut gtest_ar,
                c"Range(825, 1100)".as_ptr(),
                c"WordOperationTyper<TestFixture::Bits>::Add(Constant(812), range1, this->zone())".as_ptr(),
                &WordTyperTestAddTestTestBodyClosure::<Word32Type>::call::<u32>(&raw const range, 825, 1100),
                &WordOperationTyper::<32>::add(
                    &WordTyperTestAddTestTestBodyClosure_2::<Word32Type>::call::<u32>(&raw const constant, 812),
                    &raw const range1,
                    TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone),
                ),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/compiler/turboshaft/turboshaft-typer-unittest.cc".as_ptr(),
                        117,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_le::<32>(
                &raw mut gtest_ar,
                c"Range(max - 90, 184)".as_ptr(),
                c"WordOperationTyper<TestFixture::Bits>::Add(range1, Constant(max - 103), this->zone())".as_ptr(),
                &WordTyperTestAddTestTestBodyClosure::<Word32Type>::call::<u32>(&raw const range, u32::MAX - 90, 184),
                &WordOperationTyper::<32>::add(
                    &raw const range1,
                    &WordTyperTestAddTestTestBodyClosure_2::<Word32Type>::call::<u32>(
                        &raw const constant,
                        u32::MAX - 103,
                    ),
                    TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone),
                ),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/compiler/turboshaft/turboshaft-typer-unittest.cc".as_ptr(),
                        118,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_le::<32>(
                &raw mut gtest_ar,
                c"Range(max - 90, 184)".as_ptr(),
                c"WordOperationTyper<TestFixture::Bits>::Add(Constant(max - 103), range1, this->zone())".as_ptr(),
                &WordTyperTestAddTestTestBodyClosure::<Word32Type>::call::<u32>(&raw const range, u32::MAX - 90, 184),
                &WordOperationTyper::<32>::add(
                    &WordTyperTestAddTestTestBodyClosure_2::<Word32Type>::call::<u32>(
                        &raw const constant,
                        u32::MAX - 103,
                    ),
                    &raw const range1,
                    TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone),
                ),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/compiler/turboshaft/turboshaft-typer-unittest.cc".as_ptr(),
                        118,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_le::<32>(
                &raw mut gtest_ar,
                c"Range(7, 282)".as_ptr(),
                c"WordOperationTyper<TestFixture::Bits>::Add(range1, Constant(max - 5), this->zone())".as_ptr(),
                &WordTyperTestAddTestTestBodyClosure::<Word32Type>::call::<u32>(&raw const range, 7, 282),
                &WordOperationTyper::<32>::add(
                    &raw const range1,
                    &WordTyperTestAddTestTestBodyClosure_2::<Word32Type>::call::<u32>(
                        &raw const constant,
                        u32::MAX - 5,
                    ),
                    TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone),
                ),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/compiler/turboshaft/turboshaft-typer-unittest.cc".as_ptr(),
                        119,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_le::<32>(
                &raw mut gtest_ar,
                c"Range(7, 282)".as_ptr(),
                c"WordOperationTyper<TestFixture::Bits>::Add(Constant(max - 5), range1, this->zone())".as_ptr(),
                &WordTyperTestAddTestTestBodyClosure::<Word32Type>::call::<u32>(&raw const range, 7, 282),
                &WordOperationTyper::<32>::add(
                    &WordTyperTestAddTestTestBodyClosure_2::<Word32Type>::call::<u32>(
                        &raw const constant,
                        u32::MAX - 5,
                    ),
                    &raw const range1,
                    TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone),
                ),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/compiler/turboshaft/turboshaft-typer-unittest.cc".as_ptr(),
                        119,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_le::<32>(
                &raw mut gtest_ar,
                c"Range(12, 287)".as_ptr(),
                c"WordOperationTyper<TestFixture::Bits>::Add(range1, Constant(max), this->zone())".as_ptr(),
                &WordTyperTestAddTestTestBodyClosure::<Word32Type>::call::<u32>(&raw const range, 12, 287),
                &WordOperationTyper::<32>::add(
                    &raw const range1,
                    &WordTyperTestAddTestTestBodyClosure_2::<Word32Type>::call::<u32>(&raw const constant, max),
                    TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone),
                ),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/compiler/turboshaft/turboshaft-typer-unittest.cc".as_ptr(),
                        120,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_le::<32>(
                &raw mut gtest_ar,
                c"Range(12, 287)".as_ptr(),
                c"WordOperationTyper<TestFixture::Bits>::Add(Constant(max), range1, this->zone())".as_ptr(),
                &WordTyperTestAddTestTestBodyClosure::<Word32Type>::call::<u32>(&raw const range, 12, 287),
                &WordOperationTyper::<32>::add(
                    &WordTyperTestAddTestTestBodyClosure_2::<Word32Type>::call::<u32>(&raw const constant, max),
                    &raw const range1,
                    TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone),
                ),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/compiler/turboshaft/turboshaft-typer-unittest.cc".as_ptr(),
                        120,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        // [a, b](wrapping) + c
        let range2 =
            WordTyperTestAddTestTestBodyClosure::<Word32Type>::call::<u32>(&raw const range, u32::MAX - 100, 70);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_le::<32>(
                &raw mut gtest_ar,
                c"range2".as_ptr(),
                c"WordOperationTyper<TestFixture::Bits>::Add(range2, Constant(0), this->zone())".as_ptr(),
                &raw const range2,
                &WordOperationTyper::<32>::add(
                    &raw const range2,
                    &WordTyperTestAddTestTestBodyClosure_2::<Word32Type>::call::<u32>(&raw const constant, 0),
                    TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone),
                ),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/compiler/turboshaft/turboshaft-typer-unittest.cc".as_ptr(),
                        123,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_le::<32>(
                &raw mut gtest_ar,
                c"range2".as_ptr(),
                c"WordOperationTyper<TestFixture::Bits>::Add(Constant(0), range2, this->zone())".as_ptr(),
                &raw const range2,
                &WordOperationTyper::<32>::add(
                    &WordTyperTestAddTestTestBodyClosure_2::<Word32Type>::call::<u32>(&raw const constant, 0),
                    &raw const range2,
                    TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone),
                ),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/compiler/turboshaft/turboshaft-typer-unittest.cc".as_ptr(),
                        123,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_le::<32>(
                &raw mut gtest_ar,
                c"Range(max - 86, 84)".as_ptr(),
                c"WordOperationTyper<TestFixture::Bits>::Add(range2, Constant(14), this->zone())".as_ptr(),
                &WordTyperTestAddTestTestBodyClosure::<Word32Type>::call::<u32>(&raw const range, u32::MAX - 86, 84),
                &WordOperationTyper::<32>::add(
                    &raw const range2,
                    &WordTyperTestAddTestTestBodyClosure_2::<Word32Type>::call::<u32>(&raw const constant, 14),
                    TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone),
                ),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/compiler/turboshaft/turboshaft-typer-unittest.cc".as_ptr(),
                        124,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_le::<32>(
                &raw mut gtest_ar,
                c"Range(max - 86, 84)".as_ptr(),
                c"WordOperationTyper<TestFixture::Bits>::Add(Constant(14), range2, this->zone())".as_ptr(),
                &WordTyperTestAddTestTestBodyClosure::<Word32Type>::call::<u32>(&raw const range, u32::MAX - 86, 84),
                &WordOperationTyper::<32>::add(
                    &WordTyperTestAddTestTestBodyClosure_2::<Word32Type>::call::<u32>(&raw const constant, 14),
                    &raw const range2,
                    TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone),
                ),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/compiler/turboshaft/turboshaft-typer-unittest.cc".as_ptr(),
                        124,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_le::<32>(
                &raw mut gtest_ar,
                c"Range(0, 171)".as_ptr(),
                c"WordOperationTyper<TestFixture::Bits>::Add(range2, Constant(101), this->zone())".as_ptr(),
                &WordTyperTestAddTestTestBodyClosure::<Word32Type>::call::<u32>(&raw const range, 0, 171),
                &WordOperationTyper::<32>::add(
                    &raw const range2,
                    &WordTyperTestAddTestTestBodyClosure_2::<Word32Type>::call::<u32>(&raw const constant, 101),
                    TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone),
                ),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/compiler/turboshaft/turboshaft-typer-unittest.cc".as_ptr(),
                        125,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_le::<32>(
                &raw mut gtest_ar,
                c"Range(0, 171)".as_ptr(),
                c"WordOperationTyper<TestFixture::Bits>::Add(Constant(101), range2, this->zone())".as_ptr(),
                &WordTyperTestAddTestTestBodyClosure::<Word32Type>::call::<u32>(&raw const range, 0, 171),
                &WordOperationTyper::<32>::add(
                    &WordTyperTestAddTestTestBodyClosure_2::<Word32Type>::call::<u32>(&raw const constant, 101),
                    &raw const range2,
                    TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone),
                ),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/compiler/turboshaft/turboshaft-typer-unittest.cc".as_ptr(),
                        125,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_le::<32>(
                &raw mut gtest_ar,
                c"Range(99, 270)".as_ptr(),
                c"WordOperationTyper<TestFixture::Bits>::Add(range2, Constant(200), this->zone())".as_ptr(),
                &WordTyperTestAddTestTestBodyClosure::<Word32Type>::call::<u32>(&raw const range, 99, 270),
                &WordOperationTyper::<32>::add(
                    &raw const range2,
                    &WordTyperTestAddTestTestBodyClosure_2::<Word32Type>::call::<u32>(&raw const constant, 200),
                    TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone),
                ),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/compiler/turboshaft/turboshaft-typer-unittest.cc".as_ptr(),
                        126,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_le::<32>(
                &raw mut gtest_ar,
                c"Range(99, 270)".as_ptr(),
                c"WordOperationTyper<TestFixture::Bits>::Add(Constant(200), range2, this->zone())".as_ptr(),
                &WordTyperTestAddTestTestBodyClosure::<Word32Type>::call::<u32>(&raw const range, 99, 270),
                &WordOperationTyper::<32>::add(
                    &WordTyperTestAddTestTestBodyClosure_2::<Word32Type>::call::<u32>(&raw const constant, 200),
                    &raw const range2,
                    TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone),
                ),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/compiler/turboshaft/turboshaft-typer-unittest.cc".as_ptr(),
                        126,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_le::<32>(
                &raw mut gtest_ar,
                c"Range(max - 101, 69)".as_ptr(),
                c"WordOperationTyper<TestFixture::Bits>::Add(range2, Constant(max), this->zone())".as_ptr(),
                &WordTyperTestAddTestTestBodyClosure::<Word32Type>::call::<u32>(&raw const range, u32::MAX - 101, 69),
                &WordOperationTyper::<32>::add(
                    &raw const range2,
                    &WordTyperTestAddTestTestBodyClosure_2::<Word32Type>::call::<u32>(&raw const constant, max),
                    TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone),
                ),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/compiler/turboshaft/turboshaft-typer-unittest.cc".as_ptr(),
                        127,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_le::<32>(
                &raw mut gtest_ar,
                c"Range(max - 101, 69)".as_ptr(),
                c"WordOperationTyper<TestFixture::Bits>::Add(Constant(max), range2, this->zone())".as_ptr(),
                &WordTyperTestAddTestTestBodyClosure::<Word32Type>::call::<u32>(&raw const range, u32::MAX - 101, 69),
                &WordOperationTyper::<32>::add(
                    &WordTyperTestAddTestTestBodyClosure_2::<Word32Type>::call::<u32>(&raw const constant, max),
                    &raw const range2,
                    TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone),
                ),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/compiler/turboshaft/turboshaft-typer-unittest.cc".as_ptr(),
                        127,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        // Adding sets.
        // {y1, ..., ym} + {x1, ..., xn}
        let set1 = WordTyperTestAddTestTestBodyClosure_3::<Word32Type>::call::<u32>(
            &raw const set,
            initializer_list::<u32>::of(&[0, 87]),
        );
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_le::<32>(
                &raw mut gtest_ar,
                c"Set({0, 87, (87 + 87)})".as_ptr(),
                c"WordOperationTyper<TestFixture::Bits>::Add(set1, set1, this->zone())".as_ptr(),
                &WordTyperTestAddTestTestBodyClosure_3::<Word32Type>::call::<u32>(
                    &raw const set,
                    initializer_list::of(&[0, 87, (87i32 + 87) as u32]),
                ),
                &WordOperationTyper::<32>::add(
                    &raw const set1,
                    &raw const set1,
                    TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone),
                ),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/compiler/turboshaft/turboshaft-typer-unittest.cc".as_ptr(),
                        134,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_le::<32>(
                &raw mut gtest_ar,
                c"Set({0, 87, (87 + 87)})".as_ptr(),
                c"WordOperationTyper<TestFixture::Bits>::Add(set1, set1, this->zone())".as_ptr(),
                &WordTyperTestAddTestTestBodyClosure_3::<Word32Type>::call::<u32>(
                    &raw const set,
                    initializer_list::of(&[0, 87, (87i32 + 87) as u32]),
                ),
                &WordOperationTyper::<32>::add(
                    &raw const set1,
                    &raw const set1,
                    TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone),
                ),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/compiler/turboshaft/turboshaft-typer-unittest.cc".as_ptr(),
                        134,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_le::<32>(
                &raw mut gtest_ar,
                c"Set({3, 4, 5, 90, 91})".as_ptr(),
                c"WordOperationTyper<TestFixture::Bits>::Add(set1, Set({3, 4, 5}), this->zone())".as_ptr(),
                &WordTyperTestAddTestTestBodyClosure_3::<Word32Type>::call::<u32>(
                    &raw const set,
                    initializer_list::<u32>::of(&[3, 4, 5, 90, 91]),
                ),
                &WordOperationTyper::<32>::add(
                    &raw const set1,
                    &WordTyperTestAddTestTestBodyClosure_3::<Word32Type>::call::<u32>(
                        &raw const set,
                        initializer_list::<u32>::of(&[3, 4, 5]),
                    ),
                    TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone),
                ),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/compiler/turboshaft/turboshaft-typer-unittest.cc".as_ptr(),
                        135,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_le::<32>(
                &raw mut gtest_ar,
                c"Set({3, 4, 5, 90, 91})".as_ptr(),
                c"WordOperationTyper<TestFixture::Bits>::Add(Set({3, 4, 5}), set1, this->zone())".as_ptr(),
                &WordTyperTestAddTestTestBodyClosure_3::<Word32Type>::call::<u32>(
                    &raw const set,
                    initializer_list::<u32>::of(&[3, 4, 5, 90, 91]),
                ),
                &WordOperationTyper::<32>::add(
                    &WordTyperTestAddTestTestBodyClosure_3::<Word32Type>::call::<u32>(
                        &raw const set,
                        initializer_list::<u32>::of(&[3, 4, 5]),
                    ),
                    &raw const set1,
                    TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone),
                ),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/compiler/turboshaft/turboshaft-typer-unittest.cc".as_ptr(),
                        135,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_le::<32>(
                &raw mut gtest_ar,
                c"Set({3, 7, 11, 90, 94, 98, 114, 201})".as_ptr(),
                c"WordOperationTyper<TestFixture::Bits>::Add(set1, Set({3, 7, 11, 114}), this->zone())".as_ptr(),
                &WordTyperTestAddTestTestBodyClosure_3::<Word32Type>::call::<u32>(
                    &raw const set,
                    initializer_list::<u32>::of(&[3, 7, 11, 90, 94, 98, 114, 201]),
                ),
                &WordOperationTyper::<32>::add(
                    &raw const set1,
                    &WordTyperTestAddTestTestBodyClosure_3::<Word32Type>::call::<u32>(
                        &raw const set,
                        initializer_list::<u32>::of(&[3, 7, 11, 114]),
                    ),
                    TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone),
                ),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/compiler/turboshaft/turboshaft-typer-unittest.cc".as_ptr(),
                        137,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_le::<32>(
                &raw mut gtest_ar,
                c"Set({3, 7, 11, 90, 94, 98, 114, 201})".as_ptr(),
                c"WordOperationTyper<TestFixture::Bits>::Add(Set({3, 7, 11, 114}), set1, this->zone())".as_ptr(),
                &WordTyperTestAddTestTestBodyClosure_3::<Word32Type>::call::<u32>(
                    &raw const set,
                    initializer_list::<u32>::of(&[3, 7, 11, 90, 94, 98, 114, 201]),
                ),
                &WordOperationTyper::<32>::add(
                    &WordTyperTestAddTestTestBodyClosure_3::<Word32Type>::call::<u32>(
                        &raw const set,
                        initializer_list::<u32>::of(&[3, 7, 11, 114]),
                    ),
                    &raw const set1,
                    TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone),
                ),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/compiler/turboshaft/turboshaft-typer-unittest.cc".as_ptr(),
                        137,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_le::<32>(
                &raw mut gtest_ar,
                c"Set({0, 1, 86, 87, 88, 174, 200, 287, max})".as_ptr(),
                c"WordOperationTyper<TestFixture::Bits>::Add(set1, Set({0, 1, 87, 200, max}), this->zone())".as_ptr(),
                &WordTyperTestAddTestTestBodyClosure_3::<Word32Type>::call::<u32>(
                    &raw const set,
                    initializer_list::of(&[0, 1, 86, 87, 88, 174, 200, 287, max]),
                ),
                &WordOperationTyper::<32>::add(
                    &raw const set1,
                    &WordTyperTestAddTestTestBodyClosure_3::<Word32Type>::call::<u32>(
                        &raw const set,
                        initializer_list::of(&[0, 1, 87, 200, max]),
                    ),
                    TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone),
                ),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/compiler/turboshaft/turboshaft-typer-unittest.cc".as_ptr(),
                        139,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_le::<32>(
                &raw mut gtest_ar,
                c"Set({0, 1, 86, 87, 88, 174, 200, 287, max})".as_ptr(),
                c"WordOperationTyper<TestFixture::Bits>::Add(Set({0, 1, 87, 200, max}), set1, this->zone())".as_ptr(),
                &WordTyperTestAddTestTestBodyClosure_3::<Word32Type>::call::<u32>(
                    &raw const set,
                    initializer_list::of(&[0, 1, 86, 87, 88, 174, 200, 287, max]),
                ),
                &WordOperationTyper::<32>::add(
                    &WordTyperTestAddTestTestBodyClosure_3::<Word32Type>::call::<u32>(
                        &raw const set,
                        initializer_list::of(&[0, 1, 87, 200, max]),
                    ),
                    &raw const set1,
                    TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone),
                ),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/compiler/turboshaft/turboshaft-typer-unittest.cc".as_ptr(),
                        139,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_le::<32>(
                &raw mut gtest_ar,
                c"Set({0, 77, 86, max - 86, max - 9, max})".as_ptr(),
                c"WordOperationTyper<TestFixture::Bits>::Add(set1, Set({max - 86, max - 9, max}), this->zone())"
                    .as_ptr(),
                &WordTyperTestAddTestTestBodyClosure_3::<Word32Type>::call::<u32>(
                    &raw const set,
                    initializer_list::of(&[0, 77, 86, u32::MAX - 86, u32::MAX - 9, max]),
                ),
                &WordOperationTyper::<32>::add(
                    &raw const set1,
                    &WordTyperTestAddTestTestBodyClosure_3::<Word32Type>::call::<u32>(
                        &raw const set,
                        initializer_list::of(&[u32::MAX - 86, u32::MAX - 9, max]),
                    ),
                    TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone),
                ),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/compiler/turboshaft/turboshaft-typer-unittest.cc".as_ptr(),
                        141,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_le::<32>(
                &raw mut gtest_ar,
                c"Set({0, 77, 86, max - 86, max - 9, max})".as_ptr(),
                c"WordOperationTyper<TestFixture::Bits>::Add(Set({max - 86, max - 9, max}), set1, this->zone())"
                    .as_ptr(),
                &WordTyperTestAddTestTestBodyClosure_3::<Word32Type>::call::<u32>(
                    &raw const set,
                    initializer_list::of(&[0, 77, 86, u32::MAX - 86, u32::MAX - 9, max]),
                ),
                &WordOperationTyper::<32>::add(
                    &WordTyperTestAddTestTestBodyClosure_3::<Word32Type>::call::<u32>(
                        &raw const set,
                        initializer_list::of(&[u32::MAX - 86, u32::MAX - 9, max]),
                    ),
                    &raw const set1,
                    TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone),
                ),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/compiler/turboshaft/turboshaft-typer-unittest.cc".as_ptr(),
                        141,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        // [a, b](non-wrapping) + {x1, ..., xn}
        let range1 = WordTyperTestAddTestTestBodyClosure::<Word32Type>::call::<u32>(&raw const range, 400, 991);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_le::<32>(
                &raw mut gtest_ar,
                c"Range(400, 1046)".as_ptr(),
                c"WordOperationTyper<TestFixture::Bits>::Add(range1, Set({0, 55}), this->zone())".as_ptr(),
                &WordTyperTestAddTestTestBodyClosure::<Word32Type>::call::<u32>(&raw const range, 400, 1046),
                &WordOperationTyper::<32>::add(
                    &raw const range1,
                    &WordTyperTestAddTestTestBodyClosure_3::<Word32Type>::call::<u32>(
                        &raw const set,
                        initializer_list::<u32>::of(&[0, 55]),
                    ),
                    TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone),
                ),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/compiler/turboshaft/turboshaft-typer-unittest.cc".as_ptr(),
                        144,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_le::<32>(
                &raw mut gtest_ar,
                c"Range(400, 1046)".as_ptr(),
                c"WordOperationTyper<TestFixture::Bits>::Add(Set({0, 55}), range1, this->zone())".as_ptr(),
                &WordTyperTestAddTestTestBodyClosure::<Word32Type>::call::<u32>(&raw const range, 400, 1046),
                &WordOperationTyper::<32>::add(
                    &WordTyperTestAddTestTestBodyClosure_3::<Word32Type>::call::<u32>(
                        &raw const set,
                        initializer_list::<u32>::of(&[0, 55]),
                    ),
                    &raw const range1,
                    TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone),
                ),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/compiler/turboshaft/turboshaft-typer-unittest.cc".as_ptr(),
                        144,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_le::<32>(
                &raw mut gtest_ar,
                c"Range(449, 101000)".as_ptr(),
                c"WordOperationTyper<TestFixture::Bits>::Add(range1, Set({49, 110, 100009}), this->zone())".as_ptr(),
                &WordTyperTestAddTestTestBodyClosure::<Word32Type>::call::<u32>(&raw const range, 449, 101000),
                &WordOperationTyper::<32>::add(
                    &raw const range1,
                    &WordTyperTestAddTestTestBodyClosure_3::<Word32Type>::call::<u32>(
                        &raw const set,
                        initializer_list::<u32>::of(&[49, 110, 100009]),
                    ),
                    TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone),
                ),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/compiler/turboshaft/turboshaft-typer-unittest.cc".as_ptr(),
                        145,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_le::<32>(
                &raw mut gtest_ar,
                c"Range(449, 101000)".as_ptr(),
                c"WordOperationTyper<TestFixture::Bits>::Add(Set({49, 110, 100009}), range1, this->zone())".as_ptr(),
                &WordTyperTestAddTestTestBodyClosure::<Word32Type>::call::<u32>(&raw const range, 449, 101000),
                &WordOperationTyper::<32>::add(
                    &WordTyperTestAddTestTestBodyClosure_3::<Word32Type>::call::<u32>(
                        &raw const set,
                        initializer_list::<u32>::of(&[49, 110, 100009]),
                    ),
                    &raw const range1,
                    TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone),
                ),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/compiler/turboshaft/turboshaft-typer-unittest.cc".as_ptr(),
                        145,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_le_slices::<32>(
                &raw mut gtest_ar,
                c"Slices({Range(0, 40), Range(512, 1103), Range(max - 9694, max)})".as_ptr(),
                c"WordOperationTyper<TestFixture::Bits>::Add(range1, Set({112, max - 10094, max - 950}), this->zone())"
                    .as_ptr(),
                &rt::scoped(Slices::<Word32Type>::new(initializer_list::of(&[
                    WordTyperTestAddTestTestBodyClosure::<Word32Type>::call::<u32>(&raw const range, 0, 40),
                    WordTyperTestAddTestTestBodyClosure::<Word32Type>::call::<u32>(&raw const range, 512, 1103),
                    WordTyperTestAddTestTestBodyClosure::<Word32Type>::call::<u32>(
                        &raw const range,
                        u32::MAX - 9694,
                        max,
                    ),
                ])))
                .0,
                &WordOperationTyper::<32>::add(
                    &raw const range1,
                    &WordTyperTestAddTestTestBodyClosure_3::<Word32Type>::call::<u32>(
                        &raw const set,
                        initializer_list::<u32>::of(&[112, u32::MAX - 10094, u32::MAX - 950]),
                    ),
                    TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone),
                ),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/compiler/turboshaft/turboshaft-typer-unittest.cc".as_ptr(),
                        148,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_le_slices::<32>(
                &raw mut gtest_ar,
                c"Slices({Range(0, 40), Range(512, 1103), Range(max - 9694, max)})".as_ptr(),
                c"WordOperationTyper<TestFixture::Bits>::Add(Set({112, max - 10094, max - 950}), range1, this->zone())"
                    .as_ptr(),
                &rt::scoped(Slices::<Word32Type>::new(initializer_list::of(&[
                    WordTyperTestAddTestTestBodyClosure::<Word32Type>::call::<u32>(&raw const range, 0, 40),
                    WordTyperTestAddTestTestBodyClosure::<Word32Type>::call::<u32>(&raw const range, 512, 1103),
                    WordTyperTestAddTestTestBodyClosure::<Word32Type>::call::<u32>(
                        &raw const range,
                        u32::MAX - 9694,
                        max,
                    ),
                ])))
                .0,
                &WordOperationTyper::<32>::add(
                    &WordTyperTestAddTestTestBodyClosure_3::<Word32Type>::call::<u32>(
                        &raw const set,
                        initializer_list::<u32>::of(&[112, u32::MAX - 10094, u32::MAX - 950]),
                    ),
                    &raw const range1,
                    TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone),
                ),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/compiler/turboshaft/turboshaft-typer-unittest.cc".as_ptr(),
                        148,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_le_slices::<32>(
                &raw mut gtest_ar,
                c"Slices({Range(512, 1103), Range(max - 450, 140)})".as_ptr(),
                c"WordOperationTyper<TestFixture::Bits>::Add(range1, Set({112, max - 850}), this->zone())".as_ptr(),
                &rt::scoped(Slices::<Word32Type>::new(initializer_list::of(&[
                    WordTyperTestAddTestTestBodyClosure::<Word32Type>::call::<u32>(&raw const range, 512, 1103),
                    WordTyperTestAddTestTestBodyClosure::<Word32Type>::call::<u32>(
                        &raw const range,
                        u32::MAX - 450,
                        140,
                    ),
                ])))
                .0,
                &WordOperationTyper::<32>::add(
                    &raw const range1,
                    &WordTyperTestAddTestTestBodyClosure_3::<Word32Type>::call::<u32>(
                        &raw const set,
                        initializer_list::<u32>::of(&[112, u32::MAX - 850]),
                    ),
                    TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone),
                ),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/compiler/turboshaft/turboshaft-typer-unittest.cc".as_ptr(),
                        150,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_le_slices::<32>(
                &raw mut gtest_ar,
                c"Slices({Range(512, 1103), Range(max - 450, 140)})".as_ptr(),
                c"WordOperationTyper<TestFixture::Bits>::Add(Set({112, max - 850}), range1, this->zone())".as_ptr(),
                &rt::scoped(Slices::<Word32Type>::new(initializer_list::of(&[
                    WordTyperTestAddTestTestBodyClosure::<Word32Type>::call::<u32>(&raw const range, 512, 1103),
                    WordTyperTestAddTestTestBodyClosure::<Word32Type>::call::<u32>(
                        &raw const range,
                        u32::MAX - 450,
                        140,
                    ),
                ])))
                .0,
                &WordOperationTyper::<32>::add(
                    &WordTyperTestAddTestTestBodyClosure_3::<Word32Type>::call::<u32>(
                        &raw const set,
                        initializer_list::<u32>::of(&[112, u32::MAX - 850]),
                    ),
                    &raw const range1,
                    TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone),
                ),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/compiler/turboshaft/turboshaft-typer-unittest.cc".as_ptr(),
                        150,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_le::<32>(
                &raw mut gtest_ar,
                c"Range(396, 990)".as_ptr(),
                c"WordOperationTyper<TestFixture::Bits>::Add(range1, Set({max - 3, max - 1, max}), this->zone())"
                    .as_ptr(),
                &WordTyperTestAddTestTestBodyClosure::<Word32Type>::call::<u32>(&raw const range, 396, 990),
                &WordOperationTyper::<32>::add(
                    &raw const range1,
                    &WordTyperTestAddTestTestBodyClosure_3::<Word32Type>::call::<u32>(
                        &raw const set,
                        initializer_list::of(&[u32::MAX - 3, u32::MAX - 1, max]),
                    ),
                    TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone),
                ),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/compiler/turboshaft/turboshaft-typer-unittest.cc".as_ptr(),
                        151,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_le::<32>(
                &raw mut gtest_ar,
                c"Range(396, 990)".as_ptr(),
                c"WordOperationTyper<TestFixture::Bits>::Add(Set({max - 3, max - 1, max}), range1, this->zone())"
                    .as_ptr(),
                &WordTyperTestAddTestTestBodyClosure::<Word32Type>::call::<u32>(&raw const range, 396, 990),
                &WordOperationTyper::<32>::add(
                    &WordTyperTestAddTestTestBodyClosure_3::<Word32Type>::call::<u32>(
                        &raw const set,
                        initializer_list::of(&[u32::MAX - 3, u32::MAX - 1, max]),
                    ),
                    &raw const range1,
                    TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone),
                ),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/compiler/turboshaft/turboshaft-typer-unittest.cc".as_ptr(),
                        151,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        // [a,b](wrapping) + {x1, ..., xn}
        let range2 =
            WordTyperTestAddTestTestBodyClosure::<Word32Type>::call::<u32>(&raw const range, u32::MAX - 30, 82);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_le_slices::<32>(
                &raw mut gtest_ar,
                c"Slices({Range(max - 30, 82), Range(max - 10, 102)})".as_ptr(),
                c"WordOperationTyper<TestFixture::Bits>::Add(range2, Set({0, 20}), this->zone())".as_ptr(),
                &rt::scoped(Slices::<Word32Type>::new(initializer_list::of(&[
                    WordTyperTestAddTestTestBodyClosure::<Word32Type>::call::<u32>(&raw const range, u32::MAX - 30, 82),
                    WordTyperTestAddTestTestBodyClosure::<Word32Type>::call::<u32>(
                        &raw const range,
                        u32::MAX - 10,
                        102,
                    ),
                ])))
                .0,
                &WordOperationTyper::<32>::add(
                    &raw const range2,
                    &WordTyperTestAddTestTestBodyClosure_3::<Word32Type>::call::<u32>(
                        &raw const set,
                        initializer_list::<u32>::of(&[0, 20]),
                    ),
                    TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone),
                ),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/compiler/turboshaft/turboshaft-typer-unittest.cc".as_ptr(),
                        155,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_le_slices::<32>(
                &raw mut gtest_ar,
                c"Slices({Range(max - 30, 82), Range(max - 10, 102)})".as_ptr(),
                c"WordOperationTyper<TestFixture::Bits>::Add(Set({0, 20}), range2, this->zone())".as_ptr(),
                &rt::scoped(Slices::<Word32Type>::new(initializer_list::of(&[
                    WordTyperTestAddTestTestBodyClosure::<Word32Type>::call::<u32>(&raw const range, u32::MAX - 30, 82),
                    WordTyperTestAddTestTestBodyClosure::<Word32Type>::call::<u32>(
                        &raw const range,
                        u32::MAX - 10,
                        102,
                    ),
                ])))
                .0,
                &WordOperationTyper::<32>::add(
                    &WordTyperTestAddTestTestBodyClosure_3::<Word32Type>::call::<u32>(
                        &raw const set,
                        initializer_list::<u32>::of(&[0, 20]),
                    ),
                    &raw const range2,
                    TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone),
                ),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/compiler/turboshaft/turboshaft-typer-unittest.cc".as_ptr(),
                        155,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_le_slices::<32>(
                &raw mut gtest_ar,
                c"Slices({Range(max - 10, 101), Range(0, 112), Range(1, 114), Range(max - 31, 81)})".as_ptr(),
                c"WordOperationTyper<TestFixture::Bits>::Add(range2, Set({20, 30, 32, max}), this->zone())".as_ptr(),
                &rt::scoped(Slices::<Word32Type>::new(initializer_list::of(&[
                    WordTyperTestAddTestTestBodyClosure::<Word32Type>::call::<u32>(
                        &raw const range,
                        u32::MAX - 10,
                        101,
                    ),
                    WordTyperTestAddTestTestBodyClosure::<Word32Type>::call::<u32>(&raw const range, 0, 112),
                    WordTyperTestAddTestTestBodyClosure::<Word32Type>::call::<u32>(&raw const range, 1, 114),
                    WordTyperTestAddTestTestBodyClosure::<Word32Type>::call::<u32>(&raw const range, u32::MAX - 31, 81),
                ])))
                .0,
                &WordOperationTyper::<32>::add(
                    &raw const range2,
                    &WordTyperTestAddTestTestBodyClosure_3::<Word32Type>::call::<u32>(
                        &raw const set,
                        initializer_list::of(&[20, 30, 32, max]),
                    ),
                    TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone),
                ),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/compiler/turboshaft/turboshaft-typer-unittest.cc".as_ptr(),
                        158,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_le_slices::<32>(
                &raw mut gtest_ar,
                c"Slices({Range(max - 10, 101), Range(0, 112), Range(1, 114), Range(max - 31, 81)})".as_ptr(),
                c"WordOperationTyper<TestFixture::Bits>::Add(Set({20, 30, 32, max}), range2, this->zone())".as_ptr(),
                &rt::scoped(Slices::<Word32Type>::new(initializer_list::of(&[
                    WordTyperTestAddTestTestBodyClosure::<Word32Type>::call::<u32>(
                        &raw const range,
                        u32::MAX - 10,
                        101,
                    ),
                    WordTyperTestAddTestTestBodyClosure::<Word32Type>::call::<u32>(&raw const range, 0, 112),
                    WordTyperTestAddTestTestBodyClosure::<Word32Type>::call::<u32>(&raw const range, 1, 114),
                    WordTyperTestAddTestTestBodyClosure::<Word32Type>::call::<u32>(&raw const range, u32::MAX - 31, 81),
                ])))
                .0,
                &WordOperationTyper::<32>::add(
                    &WordTyperTestAddTestTestBodyClosure_3::<Word32Type>::call::<u32>(
                        &raw const set,
                        initializer_list::of(&[20, 30, 32, max]),
                    ),
                    &raw const range2,
                    TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone),
                ),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/compiler/turboshaft/turboshaft-typer-unittest.cc".as_ptr(),
                        158,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_le_slices::<32>(
                &raw mut gtest_ar,
                c"Slices({Range(969, 1082), Range(1969, 2082)})".as_ptr(),
                c"WordOperationTyper<TestFixture::Bits>::Add(range2, Set({1000, 2000}), this->zone())".as_ptr(),
                &rt::scoped(Slices::<Word32Type>::new(initializer_list::of(&[
                    WordTyperTestAddTestTestBodyClosure::<Word32Type>::call::<u32>(&raw const range, 969, 1082),
                    WordTyperTestAddTestTestBodyClosure::<Word32Type>::call::<u32>(&raw const range, 1969, 2082),
                ])))
                .0,
                &WordOperationTyper::<32>::add(
                    &raw const range2,
                    &WordTyperTestAddTestTestBodyClosure_3::<Word32Type>::call::<u32>(
                        &raw const set,
                        initializer_list::<u32>::of(&[1000, 2000]),
                    ),
                    TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone),
                ),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/compiler/turboshaft/turboshaft-typer-unittest.cc".as_ptr(),
                        160,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_le_slices::<32>(
                &raw mut gtest_ar,
                c"Slices({Range(969, 1082), Range(1969, 2082)})".as_ptr(),
                c"WordOperationTyper<TestFixture::Bits>::Add(Set({1000, 2000}), range2, this->zone())".as_ptr(),
                &rt::scoped(Slices::<Word32Type>::new(initializer_list::of(&[
                    WordTyperTestAddTestTestBodyClosure::<Word32Type>::call::<u32>(&raw const range, 969, 1082),
                    WordTyperTestAddTestTestBodyClosure::<Word32Type>::call::<u32>(&raw const range, 1969, 2082),
                ])))
                .0,
                &WordOperationTyper::<32>::add(
                    &WordTyperTestAddTestTestBodyClosure_3::<Word32Type>::call::<u32>(
                        &raw const set,
                        initializer_list::<u32>::of(&[1000, 2000]),
                    ),
                    &raw const range2,
                    TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone),
                ),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/compiler/turboshaft/turboshaft-typer-unittest.cc".as_ptr(),
                        160,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_le_slices::<32>(
                &raw mut gtest_ar,
                c"Slices({Range(max - 39, 73), Range(max - 33, 79)})".as_ptr(),
                c"WordOperationTyper<TestFixture::Bits>::Add(range2, Set({max - 8, max - 2}), this->zone())".as_ptr(),
                &rt::scoped(Slices::<Word32Type>::new(initializer_list::of(&[
                    WordTyperTestAddTestTestBodyClosure::<Word32Type>::call::<u32>(&raw const range, u32::MAX - 39, 73),
                    WordTyperTestAddTestTestBodyClosure::<Word32Type>::call::<u32>(&raw const range, u32::MAX - 33, 79),
                ])))
                .0,
                &WordOperationTyper::<32>::add(
                    &raw const range2,
                    &WordTyperTestAddTestTestBodyClosure_3::<Word32Type>::call::<u32>(
                        &raw const set,
                        initializer_list::<u32>::of(&[u32::MAX - 8, u32::MAX - 2]),
                    ),
                    TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone),
                ),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/compiler/turboshaft/turboshaft-typer-unittest.cc".as_ptr(),
                        162,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_le_slices::<32>(
                &raw mut gtest_ar,
                c"Slices({Range(max - 39, 73), Range(max - 33, 79)})".as_ptr(),
                c"WordOperationTyper<TestFixture::Bits>::Add(Set({max - 8, max - 2}), range2, this->zone())".as_ptr(),
                &rt::scoped(Slices::<Word32Type>::new(initializer_list::of(&[
                    WordTyperTestAddTestTestBodyClosure::<Word32Type>::call::<u32>(&raw const range, u32::MAX - 39, 73),
                    WordTyperTestAddTestTestBodyClosure::<Word32Type>::call::<u32>(&raw const range, u32::MAX - 33, 79),
                ])))
                .0,
                &WordOperationTyper::<32>::add(
                    &WordTyperTestAddTestTestBodyClosure_3::<Word32Type>::call::<u32>(
                        &raw const set,
                        initializer_list::<u32>::of(&[u32::MAX - 8, u32::MAX - 2]),
                    ),
                    &raw const range2,
                    TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone),
                ),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/compiler/turboshaft/turboshaft-typer-unittest.cc".as_ptr(),
                        162,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        // Adding ranges.
        // [a, b](non-wrapping) + [c, d](non-wrapping)
        let range1 = WordTyperTestAddTestTestBodyClosure::<Word32Type>::call::<u32>(&raw const range, 30, 990);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_le::<32>(
                &raw mut gtest_ar,
                c"Range(30, 992)".as_ptr(),
                c"WordOperationTyper<TestFixture::Bits>::Add(range1, Range(0, 2), this->zone())".as_ptr(),
                &WordTyperTestAddTestTestBodyClosure::<Word32Type>::call::<u32>(&raw const range, 30, 992),
                &WordOperationTyper::<32>::add(
                    &raw const range1,
                    &WordTyperTestAddTestTestBodyClosure::<Word32Type>::call::<u32>(&raw const range, 0, 2),
                    TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone),
                ),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/compiler/turboshaft/turboshaft-typer-unittest.cc".as_ptr(),
                        169,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_le::<32>(
                &raw mut gtest_ar,
                c"Range(30, 992)".as_ptr(),
                c"WordOperationTyper<TestFixture::Bits>::Add(Range(0, 2), range1, this->zone())".as_ptr(),
                &WordTyperTestAddTestTestBodyClosure::<Word32Type>::call::<u32>(&raw const range, 30, 992),
                &WordOperationTyper::<32>::add(
                    &WordTyperTestAddTestTestBodyClosure::<Word32Type>::call::<u32>(&raw const range, 0, 2),
                    &raw const range1,
                    TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone),
                ),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/compiler/turboshaft/turboshaft-typer-unittest.cc".as_ptr(),
                        169,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_le::<32>(
                &raw mut gtest_ar,
                c"Range(1030, 22990)".as_ptr(),
                c"WordOperationTyper<TestFixture::Bits>::Add(range1, Range(1000, 22000), this->zone())".as_ptr(),
                &WordTyperTestAddTestTestBodyClosure::<Word32Type>::call::<u32>(&raw const range, 1030, 22990),
                &WordOperationTyper::<32>::add(
                    &raw const range1,
                    &WordTyperTestAddTestTestBodyClosure::<Word32Type>::call::<u32>(&raw const range, 1000, 22000),
                    TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone),
                ),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/compiler/turboshaft/turboshaft-typer-unittest.cc".as_ptr(),
                        170,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_le::<32>(
                &raw mut gtest_ar,
                c"Range(1030, 22990)".as_ptr(),
                c"WordOperationTyper<TestFixture::Bits>::Add(Range(1000, 22000), range1, this->zone())".as_ptr(),
                &WordTyperTestAddTestTestBodyClosure::<Word32Type>::call::<u32>(&raw const range, 1030, 22990),
                &WordOperationTyper::<32>::add(
                    &WordTyperTestAddTestTestBodyClosure::<Word32Type>::call::<u32>(&raw const range, 1000, 22000),
                    &raw const range1,
                    TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone),
                ),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/compiler/turboshaft/turboshaft-typer-unittest.cc".as_ptr(),
                        170,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_le::<32>(
                &raw mut gtest_ar,
                c"Range(30, max - 10)".as_ptr(),
                c"WordOperationTyper<TestFixture::Bits>::Add(range1, Range(0, max - 1000), this->zone())".as_ptr(),
                &WordTyperTestAddTestTestBodyClosure::<Word32Type>::call::<u32>(&raw const range, 30, u32::MAX - 10),
                &WordOperationTyper::<32>::add(
                    &raw const range1,
                    &WordTyperTestAddTestTestBodyClosure::<Word32Type>::call::<u32>(
                        &raw const range,
                        0,
                        u32::MAX - 1000,
                    ),
                    TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone),
                ),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/compiler/turboshaft/turboshaft-typer-unittest.cc".as_ptr(),
                        171,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_le::<32>(
                &raw mut gtest_ar,
                c"Range(30, max - 10)".as_ptr(),
                c"WordOperationTyper<TestFixture::Bits>::Add(Range(0, max - 1000), range1, this->zone())".as_ptr(),
                &WordTyperTestAddTestTestBodyClosure::<Word32Type>::call::<u32>(&raw const range, 30, u32::MAX - 10),
                &WordOperationTyper::<32>::add(
                    &WordTyperTestAddTestTestBodyClosure::<Word32Type>::call::<u32>(
                        &raw const range,
                        0,
                        u32::MAX - 1000,
                    ),
                    &raw const range1,
                    TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone),
                ),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/compiler/turboshaft/turboshaft-typer-unittest.cc".as_ptr(),
                        171,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_le::<32>(
                &raw mut gtest_ar,
                c"Range(max - 770, 289)".as_ptr(),
                c"WordOperationTyper<TestFixture::Bits>::Add(range1, Range(max - 800, max - 700), this->zone())"
                    .as_ptr(),
                &WordTyperTestAddTestTestBodyClosure::<Word32Type>::call::<u32>(&raw const range, u32::MAX - 770, 289),
                &WordOperationTyper::<32>::add(
                    &raw const range1,
                    &WordTyperTestAddTestTestBodyClosure::<Word32Type>::call::<u32>(
                        &raw const range,
                        u32::MAX - 800,
                        u32::MAX - 700,
                    ),
                    TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone),
                ),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/compiler/turboshaft/turboshaft-typer-unittest.cc".as_ptr(),
                        172,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_le::<32>(
                &raw mut gtest_ar,
                c"Range(max - 770, 289)".as_ptr(),
                c"WordOperationTyper<TestFixture::Bits>::Add(Range(max - 800, max - 700), range1, this->zone())"
                    .as_ptr(),
                &WordTyperTestAddTestTestBodyClosure::<Word32Type>::call::<u32>(&raw const range, u32::MAX - 770, 289),
                &WordOperationTyper::<32>::add(
                    &WordTyperTestAddTestTestBodyClosure::<Word32Type>::call::<u32>(
                        &raw const range,
                        u32::MAX - 800,
                        u32::MAX - 700,
                    ),
                    &raw const range1,
                    TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone),
                ),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/compiler/turboshaft/turboshaft-typer-unittest.cc".as_ptr(),
                        172,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_le::<32>(
                &raw mut gtest_ar,
                c"Range(24, 989)".as_ptr(),
                c"WordOperationTyper<TestFixture::Bits>::Add(range1, Range(max - 5, max), this->zone())".as_ptr(),
                &WordTyperTestAddTestTestBodyClosure::<Word32Type>::call::<u32>(&raw const range, 24, 989),
                &WordOperationTyper::<32>::add(
                    &raw const range1,
                    &WordTyperTestAddTestTestBodyClosure::<Word32Type>::call::<u32>(
                        &raw const range,
                        u32::MAX - 5,
                        max,
                    ),
                    TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone),
                ),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/compiler/turboshaft/turboshaft-typer-unittest.cc".as_ptr(),
                        173,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_le::<32>(
                &raw mut gtest_ar,
                c"Range(24, 989)".as_ptr(),
                c"WordOperationTyper<TestFixture::Bits>::Add(Range(max - 5, max), range1, this->zone())".as_ptr(),
                &WordTyperTestAddTestTestBodyClosure::<Word32Type>::call::<u32>(&raw const range, 24, 989),
                &WordOperationTyper::<32>::add(
                    &WordTyperTestAddTestTestBodyClosure::<Word32Type>::call::<u32>(
                        &raw const range,
                        u32::MAX - 5,
                        max,
                    ),
                    &raw const range1,
                    TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone),
                ),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/compiler/turboshaft/turboshaft-typer-unittest.cc".as_ptr(),
                        173,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        // [a, b](wrapping) + [c, d](non-wrapping)
        let range2 =
            WordTyperTestAddTestTestBodyClosure::<Word32Type>::call::<u32>(&raw const range, u32::MAX - 40, 40);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_le::<32>(
                &raw mut gtest_ar,
                c"Range(max - 40, 48)".as_ptr(),
                c"WordOperationTyper<TestFixture::Bits>::Add(range2, Range(0, 8), this->zone())".as_ptr(),
                &WordTyperTestAddTestTestBodyClosure::<Word32Type>::call::<u32>(&raw const range, u32::MAX - 40, 48),
                &WordOperationTyper::<32>::add(
                    &raw const range2,
                    &WordTyperTestAddTestTestBodyClosure::<Word32Type>::call::<u32>(&raw const range, 0, 8),
                    TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone),
                ),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/compiler/turboshaft/turboshaft-typer-unittest.cc".as_ptr(),
                        176,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_le::<32>(
                &raw mut gtest_ar,
                c"Range(max - 40, 48)".as_ptr(),
                c"WordOperationTyper<TestFixture::Bits>::Add(Range(0, 8), range2, this->zone())".as_ptr(),
                &WordTyperTestAddTestTestBodyClosure::<Word32Type>::call::<u32>(&raw const range, u32::MAX - 40, 48),
                &WordOperationTyper::<32>::add(
                    &WordTyperTestAddTestTestBodyClosure::<Word32Type>::call::<u32>(&raw const range, 0, 8),
                    &raw const range2,
                    TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone),
                ),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/compiler/turboshaft/turboshaft-typer-unittest.cc".as_ptr(),
                        176,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_le::<32>(
                &raw mut gtest_ar,
                c"Range(1959, 90040)".as_ptr(),
                c"WordOperationTyper<TestFixture::Bits>::Add(range2, Range(2000, 90000), this->zone())".as_ptr(),
                &WordTyperTestAddTestTestBodyClosure::<Word32Type>::call::<u32>(&raw const range, 1959, 90040),
                &WordOperationTyper::<32>::add(
                    &raw const range2,
                    &WordTyperTestAddTestTestBodyClosure::<Word32Type>::call::<u32>(&raw const range, 2000, 90000),
                    TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone),
                ),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/compiler/turboshaft/turboshaft-typer-unittest.cc".as_ptr(),
                        177,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_le::<32>(
                &raw mut gtest_ar,
                c"Range(1959, 90040)".as_ptr(),
                c"WordOperationTyper<TestFixture::Bits>::Add(Range(2000, 90000), range2, this->zone())".as_ptr(),
                &WordTyperTestAddTestTestBodyClosure::<Word32Type>::call::<u32>(&raw const range, 1959, 90040),
                &WordOperationTyper::<32>::add(
                    &WordTyperTestAddTestTestBodyClosure::<Word32Type>::call::<u32>(&raw const range, 2000, 90000),
                    &raw const range2,
                    TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone),
                ),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/compiler/turboshaft/turboshaft-typer-unittest.cc".as_ptr(),
                        177,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_le::<32>(
                &raw mut gtest_ar,
                c"Range(max - 441, max - 160)".as_ptr(),
                c"WordOperationTyper<TestFixture::Bits>::Add(range2, Range(max - 400, max - 200), this->zone())"
                    .as_ptr(),
                &WordTyperTestAddTestTestBodyClosure::<Word32Type>::call::<u32>(
                    &raw const range,
                    u32::MAX - 441,
                    u32::MAX - 160,
                ),
                &WordOperationTyper::<32>::add(
                    &raw const range2,
                    &WordTyperTestAddTestTestBodyClosure::<Word32Type>::call::<u32>(
                        &raw const range,
                        u32::MAX - 400,
                        u32::MAX - 200,
                    ),
                    TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone),
                ),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/compiler/turboshaft/turboshaft-typer-unittest.cc".as_ptr(),
                        179,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_le::<32>(
                &raw mut gtest_ar,
                c"Range(max - 441, max - 160)".as_ptr(),
                c"WordOperationTyper<TestFixture::Bits>::Add(Range(max - 400, max - 200), range2, this->zone())"
                    .as_ptr(),
                &WordTyperTestAddTestTestBodyClosure::<Word32Type>::call::<u32>(
                    &raw const range,
                    u32::MAX - 441,
                    u32::MAX - 160,
                ),
                &WordOperationTyper::<32>::add(
                    &WordTyperTestAddTestTestBodyClosure::<Word32Type>::call::<u32>(
                        &raw const range,
                        u32::MAX - 400,
                        u32::MAX - 200,
                    ),
                    &raw const range2,
                    TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone),
                ),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/compiler/turboshaft/turboshaft-typer-unittest.cc".as_ptr(),
                        179,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_le::<32>(
                &raw mut gtest_ar,
                c"Range(max - 40, max - 42)".as_ptr(),
                c"WordOperationTyper<TestFixture::Bits>::Add(range2, Range(0, max - 82), this->zone())".as_ptr(),
                &WordTyperTestAddTestTestBodyClosure::<Word32Type>::call::<u32>(
                    &raw const range,
                    u32::MAX - 40,
                    u32::MAX - 42,
                ),
                &WordOperationTyper::<32>::add(
                    &raw const range2,
                    &WordTyperTestAddTestTestBodyClosure::<Word32Type>::call::<u32>(&raw const range, 0, u32::MAX - 82),
                    TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone),
                ),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/compiler/turboshaft/turboshaft-typer-unittest.cc".as_ptr(),
                        180,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_le::<32>(
                &raw mut gtest_ar,
                c"Range(max - 40, max - 42)".as_ptr(),
                c"WordOperationTyper<TestFixture::Bits>::Add(Range(0, max - 82), range2, this->zone())".as_ptr(),
                &WordTyperTestAddTestTestBodyClosure::<Word32Type>::call::<u32>(
                    &raw const range,
                    u32::MAX - 40,
                    u32::MAX - 42,
                ),
                &WordOperationTyper::<32>::add(
                    &WordTyperTestAddTestTestBodyClosure::<Word32Type>::call::<u32>(&raw const range, 0, u32::MAX - 82),
                    &raw const range2,
                    TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone),
                ),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/compiler/turboshaft/turboshaft-typer-unittest.cc".as_ptr(),
                        180,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_le::<32>(
                &raw mut gtest_ar,
                c"T::Any()".as_ptr(),
                c"WordOperationTyper<TestFixture::Bits>::Add(range2, Range(0, max - 81), this->zone())".as_ptr(),
                &Word32Type::any(),
                &WordOperationTyper::<32>::add(
                    &raw const range2,
                    &WordTyperTestAddTestTestBodyClosure::<Word32Type>::call::<u32>(&raw const range, 0, u32::MAX - 81),
                    TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone),
                ),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/compiler/turboshaft/turboshaft-typer-unittest.cc".as_ptr(),
                        181,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_le::<32>(
                &raw mut gtest_ar,
                c"T::Any()".as_ptr(),
                c"WordOperationTyper<TestFixture::Bits>::Add(Range(0, max - 81), range2, this->zone())".as_ptr(),
                &Word32Type::any(),
                &WordOperationTyper::<32>::add(
                    &WordTyperTestAddTestTestBodyClosure::<Word32Type>::call::<u32>(&raw const range, 0, u32::MAX - 81),
                    &raw const range2,
                    TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone),
                ),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/compiler/turboshaft/turboshaft-typer-unittest.cc".as_ptr(),
                        181,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_le::<32>(
                &raw mut gtest_ar,
                c"T::Any()".as_ptr(),
                c"WordOperationTyper<TestFixture::Bits>::Add(range2, Range(20, max - 20), this->zone())".as_ptr(),
                &Word32Type::any(),
                &WordOperationTyper::<32>::add(
                    &raw const range2,
                    &WordTyperTestAddTestTestBodyClosure::<Word32Type>::call::<u32>(
                        &raw const range,
                        20,
                        u32::MAX - 20,
                    ),
                    TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone),
                ),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/compiler/turboshaft/turboshaft-typer-unittest.cc".as_ptr(),
                        182,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_le::<32>(
                &raw mut gtest_ar,
                c"T::Any()".as_ptr(),
                c"WordOperationTyper<TestFixture::Bits>::Add(Range(20, max - 20), range2, this->zone())".as_ptr(),
                &Word32Type::any(),
                &WordOperationTyper::<32>::add(
                    &WordTyperTestAddTestTestBodyClosure::<Word32Type>::call::<u32>(
                        &raw const range,
                        20,
                        u32::MAX - 20,
                    ),
                    &raw const range2,
                    TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone),
                ),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/compiler/turboshaft/turboshaft-typer-unittest.cc".as_ptr(),
                        182,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        // [a, b](wrapping) + [c, d](wrapping)
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_le::<32>(
                &raw mut gtest_ar,
                c"Range(max - 81, 80)".as_ptr(),
                c"WordOperationTyper<TestFixture::Bits>::Add(range2, range2, this->zone())".as_ptr(),
                &WordTyperTestAddTestTestBodyClosure::<Word32Type>::call::<u32>(&raw const range, u32::MAX - 81, 80),
                &WordOperationTyper::<32>::add(
                    &raw const range2,
                    &raw const range2,
                    TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone),
                ),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/compiler/turboshaft/turboshaft-typer-unittest.cc".as_ptr(),
                        184,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_le::<32>(
                &raw mut gtest_ar,
                c"Range(max - 81, 80)".as_ptr(),
                c"WordOperationTyper<TestFixture::Bits>::Add(range2, range2, this->zone())".as_ptr(),
                &WordTyperTestAddTestTestBodyClosure::<Word32Type>::call::<u32>(&raw const range, u32::MAX - 81, 80),
                &WordOperationTyper::<32>::add(
                    &raw const range2,
                    &raw const range2,
                    TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone),
                ),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/compiler/turboshaft/turboshaft-typer-unittest.cc".as_ptr(),
                        184,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_le::<32>(
                &raw mut gtest_ar,
                c"Range(max - 43, 42)".as_ptr(),
                c"WordOperationTyper<TestFixture::Bits>::Add(range2, Range(max - 2, 2), this->zone())".as_ptr(),
                &WordTyperTestAddTestTestBodyClosure::<Word32Type>::call::<u32>(&raw const range, u32::MAX - 43, 42),
                &WordOperationTyper::<32>::add(
                    &raw const range2,
                    &WordTyperTestAddTestTestBodyClosure::<Word32Type>::call::<u32>(&raw const range, u32::MAX - 2, 2),
                    TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone),
                ),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/compiler/turboshaft/turboshaft-typer-unittest.cc".as_ptr(),
                        185,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_le::<32>(
                &raw mut gtest_ar,
                c"Range(max - 43, 42)".as_ptr(),
                c"WordOperationTyper<TestFixture::Bits>::Add(Range(max - 2, 2), range2, this->zone())".as_ptr(),
                &WordTyperTestAddTestTestBodyClosure::<Word32Type>::call::<u32>(&raw const range, u32::MAX - 43, 42),
                &WordOperationTyper::<32>::add(
                    &WordTyperTestAddTestTestBodyClosure::<Word32Type>::call::<u32>(&raw const range, u32::MAX - 2, 2),
                    &raw const range2,
                    TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone),
                ),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/compiler/turboshaft/turboshaft-typer-unittest.cc".as_ptr(),
                        185,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_le::<32>(
                &raw mut gtest_ar,
                c"Range(959, 140)".as_ptr(),
                c"WordOperationTyper<TestFixture::Bits>::Add(range2, Range(1000, 100), this->zone())".as_ptr(),
                &WordTyperTestAddTestTestBodyClosure::<Word32Type>::call::<u32>(&raw const range, 959, 140),
                &WordOperationTyper::<32>::add(
                    &raw const range2,
                    &WordTyperTestAddTestTestBodyClosure::<Word32Type>::call::<u32>(&raw const range, 1000, 100),
                    TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone),
                ),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/compiler/turboshaft/turboshaft-typer-unittest.cc".as_ptr(),
                        186,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_le::<32>(
                &raw mut gtest_ar,
                c"Range(959, 140)".as_ptr(),
                c"WordOperationTyper<TestFixture::Bits>::Add(Range(1000, 100), range2, this->zone())".as_ptr(),
                &WordTyperTestAddTestTestBodyClosure::<Word32Type>::call::<u32>(&raw const range, 959, 140),
                &WordOperationTyper::<32>::add(
                    &WordTyperTestAddTestTestBodyClosure::<Word32Type>::call::<u32>(&raw const range, 1000, 100),
                    &raw const range2,
                    TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone),
                ),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/compiler/turboshaft/turboshaft-typer-unittest.cc".as_ptr(),
                        186,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }

    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WordTyperTest::<Word32Type>::construct(this as *mut WordTyperTest<Word32Type>);
        *(this as *mut *const rt::Table) = rt::table!(WORD_TYPER_TEST_ADD_TEST_WORD32_TYPE_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WordTyperTest::<Word32Type>::destroy(this as *mut WordTyperTest<Word32Type>);
    }
}

impl WordTyperTestAddTest<Word64Type> {
    pub unsafe fn test_body(this: *mut Self) {
        let max: usize = usize::MAX;
        let mut constant =
            WordTyperTestAddTestTestBodyClosure_2::<Word64Type> { _empty: 0, _of: std::marker::PhantomData };
        let mut set =
            WordTyperTestAddTestTestBodyClosure_3::<Word64Type> { this_: this, _of: std::marker::PhantomData };
        let mut range =
            WordTyperTestAddTestTestBodyClosure::<Word64Type> { this_: this, _of: std::marker::PhantomData };
        {
            let unused_tmp_array_for_use_macro: [Use; 4] = [
                Use::new::<Slices<Word64Type>>(
                    &mut rt::scoped(Slices::<Word64Type>::new(initializer_list::<Word64Type>::new())).0,
                ),
                Use::new::<WordTyperTestAddTestTestBodyClosure_2<Word64Type>>(&raw mut constant),
                Use::new::<WordTyperTestAddTestTestBodyClosure_3<Word64Type>>(&raw mut set),
                Use::new::<WordTyperTestAddTestTestBodyClosure<Word64Type>>(&raw mut range),
            ];
        }
        // Adding any.
        // Any + Any
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_le::<64>(
                &raw mut gtest_ar,
                c"T::Any()".as_ptr(),
                c"WordOperationTyper<TestFixture::Bits>::Add(T::Any(), T::Any(), this->zone())".as_ptr(),
                &Word64Type::any(),
                &WordOperationTyper::<64>::add(
                    &Word64Type::any(),
                    &Word64Type::any(),
                    TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone),
                ),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/compiler/turboshaft/turboshaft-typer-unittest.cc".as_ptr(),
                        87,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_le::<64>(
                &raw mut gtest_ar,
                c"T::Any()".as_ptr(),
                c"WordOperationTyper<TestFixture::Bits>::Add(T::Any(), T::Any(), this->zone())".as_ptr(),
                &Word64Type::any(),
                &WordOperationTyper::<64>::add(
                    &Word64Type::any(),
                    &Word64Type::any(),
                    TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone),
                ),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/compiler/turboshaft/turboshaft-typer-unittest.cc".as_ptr(),
                        87,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        // c + Any
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_le::<64>(
                &raw mut gtest_ar,
                c"T::Any()".as_ptr(),
                c"WordOperationTyper<TestFixture::Bits>::Add(Constant(42), T::Any(), this->zone())".as_ptr(),
                &Word64Type::any(),
                &WordOperationTyper::<64>::add(
                    &WordTyperTestAddTestTestBodyClosure_2::<Word64Type>::call::<usize>(&raw const constant, 42),
                    &Word64Type::any(),
                    TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone),
                ),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/compiler/turboshaft/turboshaft-typer-unittest.cc".as_ptr(),
                        89,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_le::<64>(
                &raw mut gtest_ar,
                c"T::Any()".as_ptr(),
                c"WordOperationTyper<TestFixture::Bits>::Add(T::Any(), Constant(42), this->zone())".as_ptr(),
                &Word64Type::any(),
                &WordOperationTyper::<64>::add(
                    &Word64Type::any(),
                    &WordTyperTestAddTestTestBodyClosure_2::<Word64Type>::call::<usize>(&raw const constant, 42),
                    TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone),
                ),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/compiler/turboshaft/turboshaft-typer-unittest.cc".as_ptr(),
                        89,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        // {x1, ..., xn} + Any
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_le::<64>(
                &raw mut gtest_ar,
                c"T::Any()".as_ptr(),
                c"WordOperationTyper<TestFixture::Bits>::Add(Set({8, 11, 922}), T::Any(), this->zone())".as_ptr(),
                &Word64Type::any(),
                &WordOperationTyper::<64>::add(
                    &WordTyperTestAddTestTestBodyClosure_3::<Word64Type>::call::<usize>(
                        &raw const set,
                        initializer_list::<usize>::of(&[8, 11, 922]),
                    ),
                    &Word64Type::any(),
                    TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone),
                ),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/compiler/turboshaft/turboshaft-typer-unittest.cc".as_ptr(),
                        91,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_le::<64>(
                &raw mut gtest_ar,
                c"T::Any()".as_ptr(),
                c"WordOperationTyper<TestFixture::Bits>::Add(T::Any(), Set({8, 11, 922}), this->zone())".as_ptr(),
                &Word64Type::any(),
                &WordOperationTyper::<64>::add(
                    &Word64Type::any(),
                    &WordTyperTestAddTestTestBodyClosure_3::<Word64Type>::call::<usize>(
                        &raw const set,
                        initializer_list::<usize>::of(&[8, 11, 922]),
                    ),
                    TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone),
                ),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/compiler/turboshaft/turboshaft-typer-unittest.cc".as_ptr(),
                        91,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        // [a, b] + Any
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_le::<64>(
                &raw mut gtest_ar,
                c"T::Any()".as_ptr(),
                c"WordOperationTyper<TestFixture::Bits>::Add(Range(800, 1020), T::Any(), this->zone())".as_ptr(),
                &Word64Type::any(),
                &WordOperationTyper::<64>::add(
                    &WordTyperTestAddTestTestBodyClosure::<Word64Type>::call::<usize>(&raw const range, 800, 1020),
                    &Word64Type::any(),
                    TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone),
                ),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/compiler/turboshaft/turboshaft-typer-unittest.cc".as_ptr(),
                        93,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_le::<64>(
                &raw mut gtest_ar,
                c"T::Any()".as_ptr(),
                c"WordOperationTyper<TestFixture::Bits>::Add(T::Any(), Range(800, 1020), this->zone())".as_ptr(),
                &Word64Type::any(),
                &WordOperationTyper::<64>::add(
                    &Word64Type::any(),
                    &WordTyperTestAddTestTestBodyClosure::<Word64Type>::call::<usize>(&raw const range, 800, 1020),
                    TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone),
                ),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/compiler/turboshaft/turboshaft-typer-unittest.cc".as_ptr(),
                        93,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        // Adding constants.
        // c' + c
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_le::<64>(
                &raw mut gtest_ar,
                c"Constant(8 + 10003)".as_ptr(),
                c"WordOperationTyper<TestFixture::Bits>::Add(Constant(8), Constant(10003), this->zone())".as_ptr(),
                &WordTyperTestAddTestTestBodyClosure_2::<Word64Type>::call::<usize>(
                    &raw const constant,
                    (8i32 + 10003) as usize,
                ),
                &WordOperationTyper::<64>::add(
                    &WordTyperTestAddTestTestBodyClosure_2::<Word64Type>::call::<usize>(&raw const constant, 8),
                    &WordTyperTestAddTestTestBodyClosure_2::<Word64Type>::call::<usize>(&raw const constant, 10003),
                    TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone),
                ),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/compiler/turboshaft/turboshaft-typer-unittest.cc".as_ptr(),
                        99,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_le::<64>(
                &raw mut gtest_ar,
                c"Constant(8 + 10003)".as_ptr(),
                c"WordOperationTyper<TestFixture::Bits>::Add(Constant(10003), Constant(8), this->zone())".as_ptr(),
                &WordTyperTestAddTestTestBodyClosure_2::<Word64Type>::call::<usize>(
                    &raw const constant,
                    (8i32 + 10003) as usize,
                ),
                &WordOperationTyper::<64>::add(
                    &WordTyperTestAddTestTestBodyClosure_2::<Word64Type>::call::<usize>(&raw const constant, 10003),
                    &WordTyperTestAddTestTestBodyClosure_2::<Word64Type>::call::<usize>(&raw const constant, 8),
                    TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone),
                ),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/compiler/turboshaft/turboshaft-typer-unittest.cc".as_ptr(),
                        99,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_le::<64>(
                &raw mut gtest_ar,
                c"Constant(max)".as_ptr(),
                c"WordOperationTyper<TestFixture::Bits>::Add(Constant(max), Constant(0), this->zone())".as_ptr(),
                &WordTyperTestAddTestTestBodyClosure_2::<Word64Type>::call::<usize>(&raw const constant, max),
                &WordOperationTyper::<64>::add(
                    &WordTyperTestAddTestTestBodyClosure_2::<Word64Type>::call::<usize>(&raw const constant, max),
                    &WordTyperTestAddTestTestBodyClosure_2::<Word64Type>::call::<usize>(&raw const constant, 0),
                    TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone),
                ),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/compiler/turboshaft/turboshaft-typer-unittest.cc".as_ptr(),
                        100,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_le::<64>(
                &raw mut gtest_ar,
                c"Constant(max)".as_ptr(),
                c"WordOperationTyper<TestFixture::Bits>::Add(Constant(0), Constant(max), this->zone())".as_ptr(),
                &WordTyperTestAddTestTestBodyClosure_2::<Word64Type>::call::<usize>(&raw const constant, max),
                &WordOperationTyper::<64>::add(
                    &WordTyperTestAddTestTestBodyClosure_2::<Word64Type>::call::<usize>(&raw const constant, 0),
                    &WordTyperTestAddTestTestBodyClosure_2::<Word64Type>::call::<usize>(&raw const constant, max),
                    TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone),
                ),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/compiler/turboshaft/turboshaft-typer-unittest.cc".as_ptr(),
                        100,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_le::<64>(
                &raw mut gtest_ar,
                c"Constant(3)".as_ptr(),
                c"WordOperationTyper<TestFixture::Bits>::Add(Constant(max - 8), Constant(12), this->zone())".as_ptr(),
                &WordTyperTestAddTestTestBodyClosure_2::<Word64Type>::call::<usize>(&raw const constant, 3),
                &WordOperationTyper::<64>::add(
                    &WordTyperTestAddTestTestBodyClosure_2::<Word64Type>::call::<usize>(
                        &raw const constant,
                        usize::MAX - 8,
                    ),
                    &WordTyperTestAddTestTestBodyClosure_2::<Word64Type>::call::<usize>(&raw const constant, 12),
                    TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone),
                ),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/compiler/turboshaft/turboshaft-typer-unittest.cc".as_ptr(),
                        101,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_le::<64>(
                &raw mut gtest_ar,
                c"Constant(3)".as_ptr(),
                c"WordOperationTyper<TestFixture::Bits>::Add(Constant(12), Constant(max - 8), this->zone())".as_ptr(),
                &WordTyperTestAddTestTestBodyClosure_2::<Word64Type>::call::<usize>(&raw const constant, 3),
                &WordOperationTyper::<64>::add(
                    &WordTyperTestAddTestTestBodyClosure_2::<Word64Type>::call::<usize>(&raw const constant, 12),
                    &WordTyperTestAddTestTestBodyClosure_2::<Word64Type>::call::<usize>(
                        &raw const constant,
                        usize::MAX - 8,
                    ),
                    TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone),
                ),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/compiler/turboshaft/turboshaft-typer-unittest.cc".as_ptr(),
                        101,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_le::<64>(
                &raw mut gtest_ar,
                c"Constant(max - 1)".as_ptr(),
                c"WordOperationTyper<TestFixture::Bits>::Add(Constant(max), Constant(max), this->zone())".as_ptr(),
                &WordTyperTestAddTestTestBodyClosure_2::<Word64Type>::call::<usize>(
                    &raw const constant,
                    usize::MAX - 1,
                ),
                &WordOperationTyper::<64>::add(
                    &WordTyperTestAddTestTestBodyClosure_2::<Word64Type>::call::<usize>(&raw const constant, max),
                    &WordTyperTestAddTestTestBodyClosure_2::<Word64Type>::call::<usize>(&raw const constant, max),
                    TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone),
                ),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/compiler/turboshaft/turboshaft-typer-unittest.cc".as_ptr(),
                        102,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_le::<64>(
                &raw mut gtest_ar,
                c"Constant(max - 1)".as_ptr(),
                c"WordOperationTyper<TestFixture::Bits>::Add(Constant(max), Constant(max), this->zone())".as_ptr(),
                &WordTyperTestAddTestTestBodyClosure_2::<Word64Type>::call::<usize>(
                    &raw const constant,
                    usize::MAX - 1,
                ),
                &WordOperationTyper::<64>::add(
                    &WordTyperTestAddTestTestBodyClosure_2::<Word64Type>::call::<usize>(&raw const constant, max),
                    &WordTyperTestAddTestTestBodyClosure_2::<Word64Type>::call::<usize>(&raw const constant, max),
                    TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone),
                ),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/compiler/turboshaft/turboshaft-typer-unittest.cc".as_ptr(),
                        102,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        // {x1, ..., xn} + c
        let set1 = WordTyperTestAddTestTestBodyClosure_3::<Word64Type>::call::<usize>(
            &raw const set,
            initializer_list::<usize>::of(&[0, 87]),
        );
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_le::<64>(
                &raw mut gtest_ar,
                c"set1".as_ptr(),
                c"WordOperationTyper<TestFixture::Bits>::Add(set1, Constant(0), this->zone())".as_ptr(),
                &raw const set1,
                &WordOperationTyper::<64>::add(
                    &raw const set1,
                    &WordTyperTestAddTestTestBodyClosure_2::<Word64Type>::call::<usize>(&raw const constant, 0),
                    TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone),
                ),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/compiler/turboshaft/turboshaft-typer-unittest.cc".as_ptr(),
                        105,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_le::<64>(
                &raw mut gtest_ar,
                c"set1".as_ptr(),
                c"WordOperationTyper<TestFixture::Bits>::Add(Constant(0), set1, this->zone())".as_ptr(),
                &raw const set1,
                &WordOperationTyper::<64>::add(
                    &WordTyperTestAddTestTestBodyClosure_2::<Word64Type>::call::<usize>(&raw const constant, 0),
                    &raw const set1,
                    TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone),
                ),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/compiler/turboshaft/turboshaft-typer-unittest.cc".as_ptr(),
                        105,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_le::<64>(
                &raw mut gtest_ar,
                c"Set({2005, 2092})".as_ptr(),
                c"WordOperationTyper<TestFixture::Bits>::Add(set1, Constant(2005), this->zone())".as_ptr(),
                &WordTyperTestAddTestTestBodyClosure_3::<Word64Type>::call::<usize>(
                    &raw const set,
                    initializer_list::<usize>::of(&[2005, 2092]),
                ),
                &WordOperationTyper::<64>::add(
                    &raw const set1,
                    &WordTyperTestAddTestTestBodyClosure_2::<Word64Type>::call::<usize>(&raw const constant, 2005),
                    TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone),
                ),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/compiler/turboshaft/turboshaft-typer-unittest.cc".as_ptr(),
                        106,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_le::<64>(
                &raw mut gtest_ar,
                c"Set({2005, 2092})".as_ptr(),
                c"WordOperationTyper<TestFixture::Bits>::Add(Constant(2005), set1, this->zone())".as_ptr(),
                &WordTyperTestAddTestTestBodyClosure_3::<Word64Type>::call::<usize>(
                    &raw const set,
                    initializer_list::<usize>::of(&[2005, 2092]),
                ),
                &WordOperationTyper::<64>::add(
                    &WordTyperTestAddTestTestBodyClosure_2::<Word64Type>::call::<usize>(&raw const constant, 2005),
                    &raw const set1,
                    TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone),
                ),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/compiler/turboshaft/turboshaft-typer-unittest.cc".as_ptr(),
                        106,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_le::<64>(
                &raw mut gtest_ar,
                c"Set({82, max - 4})".as_ptr(),
                c"WordOperationTyper<TestFixture::Bits>::Add(set1, Constant(max - 4), this->zone())".as_ptr(),
                &WordTyperTestAddTestTestBodyClosure_3::<Word64Type>::call::<usize>(
                    &raw const set,
                    initializer_list::<usize>::of(&[82, usize::MAX - 4]),
                ),
                &WordOperationTyper::<64>::add(
                    &raw const set1,
                    &WordTyperTestAddTestTestBodyClosure_2::<Word64Type>::call::<usize>(
                        &raw const constant,
                        usize::MAX - 4,
                    ),
                    TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone),
                ),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/compiler/turboshaft/turboshaft-typer-unittest.cc".as_ptr(),
                        107,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_le::<64>(
                &raw mut gtest_ar,
                c"Set({82, max - 4})".as_ptr(),
                c"WordOperationTyper<TestFixture::Bits>::Add(Constant(max - 4), set1, this->zone())".as_ptr(),
                &WordTyperTestAddTestTestBodyClosure_3::<Word64Type>::call::<usize>(
                    &raw const set,
                    initializer_list::<usize>::of(&[82, usize::MAX - 4]),
                ),
                &WordOperationTyper::<64>::add(
                    &WordTyperTestAddTestTestBodyClosure_2::<Word64Type>::call::<usize>(
                        &raw const constant,
                        usize::MAX - 4,
                    ),
                    &raw const set1,
                    TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone),
                ),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/compiler/turboshaft/turboshaft-typer-unittest.cc".as_ptr(),
                        107,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_le::<64>(
                &raw mut gtest_ar,
                c"Set({86, max})".as_ptr(),
                c"WordOperationTyper<TestFixture::Bits>::Add(set1, Constant(max), this->zone())".as_ptr(),
                &WordTyperTestAddTestTestBodyClosure_3::<Word64Type>::call::<usize>(
                    &raw const set,
                    initializer_list::of(&[86, max]),
                ),
                &WordOperationTyper::<64>::add(
                    &raw const set1,
                    &WordTyperTestAddTestTestBodyClosure_2::<Word64Type>::call::<usize>(&raw const constant, max),
                    TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone),
                ),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/compiler/turboshaft/turboshaft-typer-unittest.cc".as_ptr(),
                        108,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_le::<64>(
                &raw mut gtest_ar,
                c"Set({86, max})".as_ptr(),
                c"WordOperationTyper<TestFixture::Bits>::Add(Constant(max), set1, this->zone())".as_ptr(),
                &WordTyperTestAddTestTestBodyClosure_3::<Word64Type>::call::<usize>(
                    &raw const set,
                    initializer_list::of(&[86, max]),
                ),
                &WordOperationTyper::<64>::add(
                    &WordTyperTestAddTestTestBodyClosure_2::<Word64Type>::call::<usize>(&raw const constant, max),
                    &raw const set1,
                    TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone),
                ),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/compiler/turboshaft/turboshaft-typer-unittest.cc".as_ptr(),
                        108,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        let set2 = WordTyperTestAddTestTestBodyClosure_3::<Word64Type>::call::<usize>(
            &raw const set,
            initializer_list::<usize>::of(&[15, 25025, usize::MAX - 99]),
        );
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_le::<64>(
                &raw mut gtest_ar,
                c"set2".as_ptr(),
                c"WordOperationTyper<TestFixture::Bits>::Add(set2, Constant(0), this->zone())".as_ptr(),
                &raw const set2,
                &WordOperationTyper::<64>::add(
                    &raw const set2,
                    &WordTyperTestAddTestTestBodyClosure_2::<Word64Type>::call::<usize>(&raw const constant, 0),
                    TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone),
                ),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/compiler/turboshaft/turboshaft-typer-unittest.cc".as_ptr(),
                        110,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_le::<64>(
                &raw mut gtest_ar,
                c"set2".as_ptr(),
                c"WordOperationTyper<TestFixture::Bits>::Add(Constant(0), set2, this->zone())".as_ptr(),
                &raw const set2,
                &WordOperationTyper::<64>::add(
                    &WordTyperTestAddTestTestBodyClosure_2::<Word64Type>::call::<usize>(&raw const constant, 0),
                    &raw const set2,
                    TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone),
                ),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/compiler/turboshaft/turboshaft-typer-unittest.cc".as_ptr(),
                        110,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_le::<64>(
                &raw mut gtest_ar,
                c"Set({19, 25029, max - 95})".as_ptr(),
                c"WordOperationTyper<TestFixture::Bits>::Add(set2, Constant(4), this->zone())".as_ptr(),
                &WordTyperTestAddTestTestBodyClosure_3::<Word64Type>::call::<usize>(
                    &raw const set,
                    initializer_list::<usize>::of(&[19, 25029, usize::MAX - 95]),
                ),
                &WordOperationTyper::<64>::add(
                    &raw const set2,
                    &WordTyperTestAddTestTestBodyClosure_2::<Word64Type>::call::<usize>(&raw const constant, 4),
                    TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone),
                ),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/compiler/turboshaft/turboshaft-typer-unittest.cc".as_ptr(),
                        111,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_le::<64>(
                &raw mut gtest_ar,
                c"Set({19, 25029, max - 95})".as_ptr(),
                c"WordOperationTyper<TestFixture::Bits>::Add(Constant(4), set2, this->zone())".as_ptr(),
                &WordTyperTestAddTestTestBodyClosure_3::<Word64Type>::call::<usize>(
                    &raw const set,
                    initializer_list::<usize>::of(&[19, 25029, usize::MAX - 95]),
                ),
                &WordOperationTyper::<64>::add(
                    &WordTyperTestAddTestTestBodyClosure_2::<Word64Type>::call::<usize>(&raw const constant, 4),
                    &raw const set2,
                    TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone),
                ),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/compiler/turboshaft/turboshaft-typer-unittest.cc".as_ptr(),
                        111,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_le::<64>(
                &raw mut gtest_ar,
                c"Set({24974, max - 150, max - 35})".as_ptr(),
                c"WordOperationTyper<TestFixture::Bits>::Add(set2, Constant(max - 50), this->zone())".as_ptr(),
                &WordTyperTestAddTestTestBodyClosure_3::<Word64Type>::call::<usize>(
                    &raw const set,
                    initializer_list::<usize>::of(&[24974, usize::MAX - 150, usize::MAX - 35]),
                ),
                &WordOperationTyper::<64>::add(
                    &raw const set2,
                    &WordTyperTestAddTestTestBodyClosure_2::<Word64Type>::call::<usize>(
                        &raw const constant,
                        usize::MAX - 50,
                    ),
                    TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone),
                ),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/compiler/turboshaft/turboshaft-typer-unittest.cc".as_ptr(),
                        112,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_le::<64>(
                &raw mut gtest_ar,
                c"Set({24974, max - 150, max - 35})".as_ptr(),
                c"WordOperationTyper<TestFixture::Bits>::Add(Constant(max - 50), set2, this->zone())".as_ptr(),
                &WordTyperTestAddTestTestBodyClosure_3::<Word64Type>::call::<usize>(
                    &raw const set,
                    initializer_list::<usize>::of(&[24974, usize::MAX - 150, usize::MAX - 35]),
                ),
                &WordOperationTyper::<64>::add(
                    &WordTyperTestAddTestTestBodyClosure_2::<Word64Type>::call::<usize>(
                        &raw const constant,
                        usize::MAX - 50,
                    ),
                    &raw const set2,
                    TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone),
                ),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/compiler/turboshaft/turboshaft-typer-unittest.cc".as_ptr(),
                        112,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_le::<64>(
                &raw mut gtest_ar,
                c"Set({14, 25024, max - 100})".as_ptr(),
                c"WordOperationTyper<TestFixture::Bits>::Add(set2, Constant(max), this->zone())".as_ptr(),
                &WordTyperTestAddTestTestBodyClosure_3::<Word64Type>::call::<usize>(
                    &raw const set,
                    initializer_list::<usize>::of(&[14, 25024, usize::MAX - 100]),
                ),
                &WordOperationTyper::<64>::add(
                    &raw const set2,
                    &WordTyperTestAddTestTestBodyClosure_2::<Word64Type>::call::<usize>(&raw const constant, max),
                    TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone),
                ),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/compiler/turboshaft/turboshaft-typer-unittest.cc".as_ptr(),
                        113,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_le::<64>(
                &raw mut gtest_ar,
                c"Set({14, 25024, max - 100})".as_ptr(),
                c"WordOperationTyper<TestFixture::Bits>::Add(Constant(max), set2, this->zone())".as_ptr(),
                &WordTyperTestAddTestTestBodyClosure_3::<Word64Type>::call::<usize>(
                    &raw const set,
                    initializer_list::<usize>::of(&[14, 25024, usize::MAX - 100]),
                ),
                &WordOperationTyper::<64>::add(
                    &WordTyperTestAddTestTestBodyClosure_2::<Word64Type>::call::<usize>(&raw const constant, max),
                    &raw const set2,
                    TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone),
                ),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/compiler/turboshaft/turboshaft-typer-unittest.cc".as_ptr(),
                        113,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        // [a, b](non-wrapping) + c
        let range1 = WordTyperTestAddTestTestBodyClosure::<Word64Type>::call::<usize>(&raw const range, 13, 288);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_le::<64>(
                &raw mut gtest_ar,
                c"range1".as_ptr(),
                c"WordOperationTyper<TestFixture::Bits>::Add(range1, Constant(0), this->zone())".as_ptr(),
                &raw const range1,
                &WordOperationTyper::<64>::add(
                    &raw const range1,
                    &WordTyperTestAddTestTestBodyClosure_2::<Word64Type>::call::<usize>(&raw const constant, 0),
                    TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone),
                ),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/compiler/turboshaft/turboshaft-typer-unittest.cc".as_ptr(),
                        116,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_le::<64>(
                &raw mut gtest_ar,
                c"range1".as_ptr(),
                c"WordOperationTyper<TestFixture::Bits>::Add(Constant(0), range1, this->zone())".as_ptr(),
                &raw const range1,
                &WordOperationTyper::<64>::add(
                    &WordTyperTestAddTestTestBodyClosure_2::<Word64Type>::call::<usize>(&raw const constant, 0),
                    &raw const range1,
                    TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone),
                ),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/compiler/turboshaft/turboshaft-typer-unittest.cc".as_ptr(),
                        116,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_le::<64>(
                &raw mut gtest_ar,
                c"Range(825, 1100)".as_ptr(),
                c"WordOperationTyper<TestFixture::Bits>::Add(range1, Constant(812), this->zone())".as_ptr(),
                &WordTyperTestAddTestTestBodyClosure::<Word64Type>::call::<usize>(&raw const range, 825, 1100),
                &WordOperationTyper::<64>::add(
                    &raw const range1,
                    &WordTyperTestAddTestTestBodyClosure_2::<Word64Type>::call::<usize>(&raw const constant, 812),
                    TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone),
                ),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/compiler/turboshaft/turboshaft-typer-unittest.cc".as_ptr(),
                        117,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_le::<64>(
                &raw mut gtest_ar,
                c"Range(825, 1100)".as_ptr(),
                c"WordOperationTyper<TestFixture::Bits>::Add(Constant(812), range1, this->zone())".as_ptr(),
                &WordTyperTestAddTestTestBodyClosure::<Word64Type>::call::<usize>(&raw const range, 825, 1100),
                &WordOperationTyper::<64>::add(
                    &WordTyperTestAddTestTestBodyClosure_2::<Word64Type>::call::<usize>(&raw const constant, 812),
                    &raw const range1,
                    TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone),
                ),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/compiler/turboshaft/turboshaft-typer-unittest.cc".as_ptr(),
                        117,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_le::<64>(
                &raw mut gtest_ar,
                c"Range(max - 90, 184)".as_ptr(),
                c"WordOperationTyper<TestFixture::Bits>::Add(range1, Constant(max - 103), this->zone())".as_ptr(),
                &WordTyperTestAddTestTestBodyClosure::<Word64Type>::call::<usize>(
                    &raw const range,
                    usize::MAX - 90,
                    184,
                ),
                &WordOperationTyper::<64>::add(
                    &raw const range1,
                    &WordTyperTestAddTestTestBodyClosure_2::<Word64Type>::call::<usize>(
                        &raw const constant,
                        usize::MAX - 103,
                    ),
                    TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone),
                ),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/compiler/turboshaft/turboshaft-typer-unittest.cc".as_ptr(),
                        118,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_le::<64>(
                &raw mut gtest_ar,
                c"Range(max - 90, 184)".as_ptr(),
                c"WordOperationTyper<TestFixture::Bits>::Add(Constant(max - 103), range1, this->zone())".as_ptr(),
                &WordTyperTestAddTestTestBodyClosure::<Word64Type>::call::<usize>(
                    &raw const range,
                    usize::MAX - 90,
                    184,
                ),
                &WordOperationTyper::<64>::add(
                    &WordTyperTestAddTestTestBodyClosure_2::<Word64Type>::call::<usize>(
                        &raw const constant,
                        usize::MAX - 103,
                    ),
                    &raw const range1,
                    TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone),
                ),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/compiler/turboshaft/turboshaft-typer-unittest.cc".as_ptr(),
                        118,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_le::<64>(
                &raw mut gtest_ar,
                c"Range(7, 282)".as_ptr(),
                c"WordOperationTyper<TestFixture::Bits>::Add(range1, Constant(max - 5), this->zone())".as_ptr(),
                &WordTyperTestAddTestTestBodyClosure::<Word64Type>::call::<usize>(&raw const range, 7, 282),
                &WordOperationTyper::<64>::add(
                    &raw const range1,
                    &WordTyperTestAddTestTestBodyClosure_2::<Word64Type>::call::<usize>(
                        &raw const constant,
                        usize::MAX - 5,
                    ),
                    TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone),
                ),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/compiler/turboshaft/turboshaft-typer-unittest.cc".as_ptr(),
                        119,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_le::<64>(
                &raw mut gtest_ar,
                c"Range(7, 282)".as_ptr(),
                c"WordOperationTyper<TestFixture::Bits>::Add(Constant(max - 5), range1, this->zone())".as_ptr(),
                &WordTyperTestAddTestTestBodyClosure::<Word64Type>::call::<usize>(&raw const range, 7, 282),
                &WordOperationTyper::<64>::add(
                    &WordTyperTestAddTestTestBodyClosure_2::<Word64Type>::call::<usize>(
                        &raw const constant,
                        usize::MAX - 5,
                    ),
                    &raw const range1,
                    TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone),
                ),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/compiler/turboshaft/turboshaft-typer-unittest.cc".as_ptr(),
                        119,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_le::<64>(
                &raw mut gtest_ar,
                c"Range(12, 287)".as_ptr(),
                c"WordOperationTyper<TestFixture::Bits>::Add(range1, Constant(max), this->zone())".as_ptr(),
                &WordTyperTestAddTestTestBodyClosure::<Word64Type>::call::<usize>(&raw const range, 12, 287),
                &WordOperationTyper::<64>::add(
                    &raw const range1,
                    &WordTyperTestAddTestTestBodyClosure_2::<Word64Type>::call::<usize>(&raw const constant, max),
                    TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone),
                ),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/compiler/turboshaft/turboshaft-typer-unittest.cc".as_ptr(),
                        120,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_le::<64>(
                &raw mut gtest_ar,
                c"Range(12, 287)".as_ptr(),
                c"WordOperationTyper<TestFixture::Bits>::Add(Constant(max), range1, this->zone())".as_ptr(),
                &WordTyperTestAddTestTestBodyClosure::<Word64Type>::call::<usize>(&raw const range, 12, 287),
                &WordOperationTyper::<64>::add(
                    &WordTyperTestAddTestTestBodyClosure_2::<Word64Type>::call::<usize>(&raw const constant, max),
                    &raw const range1,
                    TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone),
                ),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/compiler/turboshaft/turboshaft-typer-unittest.cc".as_ptr(),
                        120,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        // [a, b](wrapping) + c
        let range2 =
            WordTyperTestAddTestTestBodyClosure::<Word64Type>::call::<usize>(&raw const range, usize::MAX - 100, 70);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_le::<64>(
                &raw mut gtest_ar,
                c"range2".as_ptr(),
                c"WordOperationTyper<TestFixture::Bits>::Add(range2, Constant(0), this->zone())".as_ptr(),
                &raw const range2,
                &WordOperationTyper::<64>::add(
                    &raw const range2,
                    &WordTyperTestAddTestTestBodyClosure_2::<Word64Type>::call::<usize>(&raw const constant, 0),
                    TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone),
                ),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/compiler/turboshaft/turboshaft-typer-unittest.cc".as_ptr(),
                        123,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_le::<64>(
                &raw mut gtest_ar,
                c"range2".as_ptr(),
                c"WordOperationTyper<TestFixture::Bits>::Add(Constant(0), range2, this->zone())".as_ptr(),
                &raw const range2,
                &WordOperationTyper::<64>::add(
                    &WordTyperTestAddTestTestBodyClosure_2::<Word64Type>::call::<usize>(&raw const constant, 0),
                    &raw const range2,
                    TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone),
                ),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/compiler/turboshaft/turboshaft-typer-unittest.cc".as_ptr(),
                        123,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_le::<64>(
                &raw mut gtest_ar,
                c"Range(max - 86, 84)".as_ptr(),
                c"WordOperationTyper<TestFixture::Bits>::Add(range2, Constant(14), this->zone())".as_ptr(),
                &WordTyperTestAddTestTestBodyClosure::<Word64Type>::call::<usize>(
                    &raw const range,
                    usize::MAX - 86,
                    84,
                ),
                &WordOperationTyper::<64>::add(
                    &raw const range2,
                    &WordTyperTestAddTestTestBodyClosure_2::<Word64Type>::call::<usize>(&raw const constant, 14),
                    TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone),
                ),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/compiler/turboshaft/turboshaft-typer-unittest.cc".as_ptr(),
                        124,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_le::<64>(
                &raw mut gtest_ar,
                c"Range(max - 86, 84)".as_ptr(),
                c"WordOperationTyper<TestFixture::Bits>::Add(Constant(14), range2, this->zone())".as_ptr(),
                &WordTyperTestAddTestTestBodyClosure::<Word64Type>::call::<usize>(
                    &raw const range,
                    usize::MAX - 86,
                    84,
                ),
                &WordOperationTyper::<64>::add(
                    &WordTyperTestAddTestTestBodyClosure_2::<Word64Type>::call::<usize>(&raw const constant, 14),
                    &raw const range2,
                    TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone),
                ),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/compiler/turboshaft/turboshaft-typer-unittest.cc".as_ptr(),
                        124,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_le::<64>(
                &raw mut gtest_ar,
                c"Range(0, 171)".as_ptr(),
                c"WordOperationTyper<TestFixture::Bits>::Add(range2, Constant(101), this->zone())".as_ptr(),
                &WordTyperTestAddTestTestBodyClosure::<Word64Type>::call::<usize>(&raw const range, 0, 171),
                &WordOperationTyper::<64>::add(
                    &raw const range2,
                    &WordTyperTestAddTestTestBodyClosure_2::<Word64Type>::call::<usize>(&raw const constant, 101),
                    TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone),
                ),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/compiler/turboshaft/turboshaft-typer-unittest.cc".as_ptr(),
                        125,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_le::<64>(
                &raw mut gtest_ar,
                c"Range(0, 171)".as_ptr(),
                c"WordOperationTyper<TestFixture::Bits>::Add(Constant(101), range2, this->zone())".as_ptr(),
                &WordTyperTestAddTestTestBodyClosure::<Word64Type>::call::<usize>(&raw const range, 0, 171),
                &WordOperationTyper::<64>::add(
                    &WordTyperTestAddTestTestBodyClosure_2::<Word64Type>::call::<usize>(&raw const constant, 101),
                    &raw const range2,
                    TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone),
                ),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/compiler/turboshaft/turboshaft-typer-unittest.cc".as_ptr(),
                        125,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_le::<64>(
                &raw mut gtest_ar,
                c"Range(99, 270)".as_ptr(),
                c"WordOperationTyper<TestFixture::Bits>::Add(range2, Constant(200), this->zone())".as_ptr(),
                &WordTyperTestAddTestTestBodyClosure::<Word64Type>::call::<usize>(&raw const range, 99, 270),
                &WordOperationTyper::<64>::add(
                    &raw const range2,
                    &WordTyperTestAddTestTestBodyClosure_2::<Word64Type>::call::<usize>(&raw const constant, 200),
                    TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone),
                ),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/compiler/turboshaft/turboshaft-typer-unittest.cc".as_ptr(),
                        126,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_le::<64>(
                &raw mut gtest_ar,
                c"Range(99, 270)".as_ptr(),
                c"WordOperationTyper<TestFixture::Bits>::Add(Constant(200), range2, this->zone())".as_ptr(),
                &WordTyperTestAddTestTestBodyClosure::<Word64Type>::call::<usize>(&raw const range, 99, 270),
                &WordOperationTyper::<64>::add(
                    &WordTyperTestAddTestTestBodyClosure_2::<Word64Type>::call::<usize>(&raw const constant, 200),
                    &raw const range2,
                    TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone),
                ),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/compiler/turboshaft/turboshaft-typer-unittest.cc".as_ptr(),
                        126,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_le::<64>(
                &raw mut gtest_ar,
                c"Range(max - 101, 69)".as_ptr(),
                c"WordOperationTyper<TestFixture::Bits>::Add(range2, Constant(max), this->zone())".as_ptr(),
                &WordTyperTestAddTestTestBodyClosure::<Word64Type>::call::<usize>(
                    &raw const range,
                    usize::MAX - 101,
                    69,
                ),
                &WordOperationTyper::<64>::add(
                    &raw const range2,
                    &WordTyperTestAddTestTestBodyClosure_2::<Word64Type>::call::<usize>(&raw const constant, max),
                    TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone),
                ),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/compiler/turboshaft/turboshaft-typer-unittest.cc".as_ptr(),
                        127,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_le::<64>(
                &raw mut gtest_ar,
                c"Range(max - 101, 69)".as_ptr(),
                c"WordOperationTyper<TestFixture::Bits>::Add(Constant(max), range2, this->zone())".as_ptr(),
                &WordTyperTestAddTestTestBodyClosure::<Word64Type>::call::<usize>(
                    &raw const range,
                    usize::MAX - 101,
                    69,
                ),
                &WordOperationTyper::<64>::add(
                    &WordTyperTestAddTestTestBodyClosure_2::<Word64Type>::call::<usize>(&raw const constant, max),
                    &raw const range2,
                    TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone),
                ),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/compiler/turboshaft/turboshaft-typer-unittest.cc".as_ptr(),
                        127,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        // Adding sets.
        // {y1, ..., ym} + {x1, ..., xn}
        let set1 = WordTyperTestAddTestTestBodyClosure_3::<Word64Type>::call::<usize>(
            &raw const set,
            initializer_list::<usize>::of(&[0, 87]),
        );
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_le::<64>(
                &raw mut gtest_ar,
                c"Set({0, 87, (87 + 87)})".as_ptr(),
                c"WordOperationTyper<TestFixture::Bits>::Add(set1, set1, this->zone())".as_ptr(),
                &WordTyperTestAddTestTestBodyClosure_3::<Word64Type>::call::<usize>(
                    &raw const set,
                    initializer_list::of(&[0, 87, (87i32 + 87) as usize]),
                ),
                &WordOperationTyper::<64>::add(
                    &raw const set1,
                    &raw const set1,
                    TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone),
                ),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/compiler/turboshaft/turboshaft-typer-unittest.cc".as_ptr(),
                        134,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_le::<64>(
                &raw mut gtest_ar,
                c"Set({0, 87, (87 + 87)})".as_ptr(),
                c"WordOperationTyper<TestFixture::Bits>::Add(set1, set1, this->zone())".as_ptr(),
                &WordTyperTestAddTestTestBodyClosure_3::<Word64Type>::call::<usize>(
                    &raw const set,
                    initializer_list::of(&[0, 87, (87i32 + 87) as usize]),
                ),
                &WordOperationTyper::<64>::add(
                    &raw const set1,
                    &raw const set1,
                    TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone),
                ),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/compiler/turboshaft/turboshaft-typer-unittest.cc".as_ptr(),
                        134,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_le::<64>(
                &raw mut gtest_ar,
                c"Set({3, 4, 5, 90, 91})".as_ptr(),
                c"WordOperationTyper<TestFixture::Bits>::Add(set1, Set({3, 4, 5}), this->zone())".as_ptr(),
                &WordTyperTestAddTestTestBodyClosure_3::<Word64Type>::call::<usize>(
                    &raw const set,
                    initializer_list::<usize>::of(&[3, 4, 5, 90, 91]),
                ),
                &WordOperationTyper::<64>::add(
                    &raw const set1,
                    &WordTyperTestAddTestTestBodyClosure_3::<Word64Type>::call::<usize>(
                        &raw const set,
                        initializer_list::<usize>::of(&[3, 4, 5]),
                    ),
                    TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone),
                ),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/compiler/turboshaft/turboshaft-typer-unittest.cc".as_ptr(),
                        135,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_le::<64>(
                &raw mut gtest_ar,
                c"Set({3, 4, 5, 90, 91})".as_ptr(),
                c"WordOperationTyper<TestFixture::Bits>::Add(Set({3, 4, 5}), set1, this->zone())".as_ptr(),
                &WordTyperTestAddTestTestBodyClosure_3::<Word64Type>::call::<usize>(
                    &raw const set,
                    initializer_list::<usize>::of(&[3, 4, 5, 90, 91]),
                ),
                &WordOperationTyper::<64>::add(
                    &WordTyperTestAddTestTestBodyClosure_3::<Word64Type>::call::<usize>(
                        &raw const set,
                        initializer_list::<usize>::of(&[3, 4, 5]),
                    ),
                    &raw const set1,
                    TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone),
                ),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/compiler/turboshaft/turboshaft-typer-unittest.cc".as_ptr(),
                        135,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_le::<64>(
                &raw mut gtest_ar,
                c"Set({3, 7, 11, 90, 94, 98, 114, 201})".as_ptr(),
                c"WordOperationTyper<TestFixture::Bits>::Add(set1, Set({3, 7, 11, 114}), this->zone())".as_ptr(),
                &WordTyperTestAddTestTestBodyClosure_3::<Word64Type>::call::<usize>(
                    &raw const set,
                    initializer_list::<usize>::of(&[3, 7, 11, 90, 94, 98, 114, 201]),
                ),
                &WordOperationTyper::<64>::add(
                    &raw const set1,
                    &WordTyperTestAddTestTestBodyClosure_3::<Word64Type>::call::<usize>(
                        &raw const set,
                        initializer_list::<usize>::of(&[3, 7, 11, 114]),
                    ),
                    TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone),
                ),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/compiler/turboshaft/turboshaft-typer-unittest.cc".as_ptr(),
                        137,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_le::<64>(
                &raw mut gtest_ar,
                c"Set({3, 7, 11, 90, 94, 98, 114, 201})".as_ptr(),
                c"WordOperationTyper<TestFixture::Bits>::Add(Set({3, 7, 11, 114}), set1, this->zone())".as_ptr(),
                &WordTyperTestAddTestTestBodyClosure_3::<Word64Type>::call::<usize>(
                    &raw const set,
                    initializer_list::<usize>::of(&[3, 7, 11, 90, 94, 98, 114, 201]),
                ),
                &WordOperationTyper::<64>::add(
                    &WordTyperTestAddTestTestBodyClosure_3::<Word64Type>::call::<usize>(
                        &raw const set,
                        initializer_list::<usize>::of(&[3, 7, 11, 114]),
                    ),
                    &raw const set1,
                    TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone),
                ),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/compiler/turboshaft/turboshaft-typer-unittest.cc".as_ptr(),
                        137,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_le::<64>(
                &raw mut gtest_ar,
                c"Set({0, 1, 86, 87, 88, 174, 200, 287, max})".as_ptr(),
                c"WordOperationTyper<TestFixture::Bits>::Add(set1, Set({0, 1, 87, 200, max}), this->zone())".as_ptr(),
                &WordTyperTestAddTestTestBodyClosure_3::<Word64Type>::call::<usize>(
                    &raw const set,
                    initializer_list::of(&[0, 1, 86, 87, 88, 174, 200, 287, max]),
                ),
                &WordOperationTyper::<64>::add(
                    &raw const set1,
                    &WordTyperTestAddTestTestBodyClosure_3::<Word64Type>::call::<usize>(
                        &raw const set,
                        initializer_list::of(&[0, 1, 87, 200, max]),
                    ),
                    TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone),
                ),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/compiler/turboshaft/turboshaft-typer-unittest.cc".as_ptr(),
                        139,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_le::<64>(
                &raw mut gtest_ar,
                c"Set({0, 1, 86, 87, 88, 174, 200, 287, max})".as_ptr(),
                c"WordOperationTyper<TestFixture::Bits>::Add(Set({0, 1, 87, 200, max}), set1, this->zone())".as_ptr(),
                &WordTyperTestAddTestTestBodyClosure_3::<Word64Type>::call::<usize>(
                    &raw const set,
                    initializer_list::of(&[0, 1, 86, 87, 88, 174, 200, 287, max]),
                ),
                &WordOperationTyper::<64>::add(
                    &WordTyperTestAddTestTestBodyClosure_3::<Word64Type>::call::<usize>(
                        &raw const set,
                        initializer_list::of(&[0, 1, 87, 200, max]),
                    ),
                    &raw const set1,
                    TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone),
                ),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/compiler/turboshaft/turboshaft-typer-unittest.cc".as_ptr(),
                        139,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_le::<64>(
                &raw mut gtest_ar,
                c"Set({0, 77, 86, max - 86, max - 9, max})".as_ptr(),
                c"WordOperationTyper<TestFixture::Bits>::Add(set1, Set({max - 86, max - 9, max}), this->zone())"
                    .as_ptr(),
                &WordTyperTestAddTestTestBodyClosure_3::<Word64Type>::call::<usize>(
                    &raw const set,
                    initializer_list::of(&[0, 77, 86, usize::MAX - 86, usize::MAX - 9, max]),
                ),
                &WordOperationTyper::<64>::add(
                    &raw const set1,
                    &WordTyperTestAddTestTestBodyClosure_3::<Word64Type>::call::<usize>(
                        &raw const set,
                        initializer_list::of(&[usize::MAX - 86, usize::MAX - 9, max]),
                    ),
                    TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone),
                ),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/compiler/turboshaft/turboshaft-typer-unittest.cc".as_ptr(),
                        141,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_le::<64>(
                &raw mut gtest_ar,
                c"Set({0, 77, 86, max - 86, max - 9, max})".as_ptr(),
                c"WordOperationTyper<TestFixture::Bits>::Add(Set({max - 86, max - 9, max}), set1, this->zone())"
                    .as_ptr(),
                &WordTyperTestAddTestTestBodyClosure_3::<Word64Type>::call::<usize>(
                    &raw const set,
                    initializer_list::of(&[0, 77, 86, usize::MAX - 86, usize::MAX - 9, max]),
                ),
                &WordOperationTyper::<64>::add(
                    &WordTyperTestAddTestTestBodyClosure_3::<Word64Type>::call::<usize>(
                        &raw const set,
                        initializer_list::of(&[usize::MAX - 86, usize::MAX - 9, max]),
                    ),
                    &raw const set1,
                    TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone),
                ),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/compiler/turboshaft/turboshaft-typer-unittest.cc".as_ptr(),
                        141,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        // [a, b](non-wrapping) + {x1, ..., xn}
        let range1 = WordTyperTestAddTestTestBodyClosure::<Word64Type>::call::<usize>(&raw const range, 400, 991);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_le::<64>(
                &raw mut gtest_ar,
                c"Range(400, 1046)".as_ptr(),
                c"WordOperationTyper<TestFixture::Bits>::Add(range1, Set({0, 55}), this->zone())".as_ptr(),
                &WordTyperTestAddTestTestBodyClosure::<Word64Type>::call::<usize>(&raw const range, 400, 1046),
                &WordOperationTyper::<64>::add(
                    &raw const range1,
                    &WordTyperTestAddTestTestBodyClosure_3::<Word64Type>::call::<usize>(
                        &raw const set,
                        initializer_list::<usize>::of(&[0, 55]),
                    ),
                    TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone),
                ),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/compiler/turboshaft/turboshaft-typer-unittest.cc".as_ptr(),
                        144,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_le::<64>(
                &raw mut gtest_ar,
                c"Range(400, 1046)".as_ptr(),
                c"WordOperationTyper<TestFixture::Bits>::Add(Set({0, 55}), range1, this->zone())".as_ptr(),
                &WordTyperTestAddTestTestBodyClosure::<Word64Type>::call::<usize>(&raw const range, 400, 1046),
                &WordOperationTyper::<64>::add(
                    &WordTyperTestAddTestTestBodyClosure_3::<Word64Type>::call::<usize>(
                        &raw const set,
                        initializer_list::<usize>::of(&[0, 55]),
                    ),
                    &raw const range1,
                    TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone),
                ),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/compiler/turboshaft/turboshaft-typer-unittest.cc".as_ptr(),
                        144,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_le::<64>(
                &raw mut gtest_ar,
                c"Range(449, 101000)".as_ptr(),
                c"WordOperationTyper<TestFixture::Bits>::Add(range1, Set({49, 110, 100009}), this->zone())".as_ptr(),
                &WordTyperTestAddTestTestBodyClosure::<Word64Type>::call::<usize>(&raw const range, 449, 101000),
                &WordOperationTyper::<64>::add(
                    &raw const range1,
                    &WordTyperTestAddTestTestBodyClosure_3::<Word64Type>::call::<usize>(
                        &raw const set,
                        initializer_list::<usize>::of(&[49, 110, 100009]),
                    ),
                    TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone),
                ),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/compiler/turboshaft/turboshaft-typer-unittest.cc".as_ptr(),
                        145,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_le::<64>(
                &raw mut gtest_ar,
                c"Range(449, 101000)".as_ptr(),
                c"WordOperationTyper<TestFixture::Bits>::Add(Set({49, 110, 100009}), range1, this->zone())".as_ptr(),
                &WordTyperTestAddTestTestBodyClosure::<Word64Type>::call::<usize>(&raw const range, 449, 101000),
                &WordOperationTyper::<64>::add(
                    &WordTyperTestAddTestTestBodyClosure_3::<Word64Type>::call::<usize>(
                        &raw const set,
                        initializer_list::<usize>::of(&[49, 110, 100009]),
                    ),
                    &raw const range1,
                    TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone),
                ),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/compiler/turboshaft/turboshaft-typer-unittest.cc".as_ptr(),
                        145,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_le_slices::<64>(
                &raw mut gtest_ar,
                c"Slices({Range(0, 40), Range(512, 1103), Range(max - 9694, max)})".as_ptr(),
                c"WordOperationTyper<TestFixture::Bits>::Add(range1, Set({112, max - 10094, max - 950}), this->zone())"
                    .as_ptr(),
                &rt::scoped(Slices::<Word64Type>::new(initializer_list::of(&[
                    WordTyperTestAddTestTestBodyClosure::<Word64Type>::call::<usize>(&raw const range, 0, 40),
                    WordTyperTestAddTestTestBodyClosure::<Word64Type>::call::<usize>(&raw const range, 512, 1103),
                    WordTyperTestAddTestTestBodyClosure::<Word64Type>::call::<usize>(
                        &raw const range,
                        usize::MAX - 9694,
                        max,
                    ),
                ])))
                .0,
                &WordOperationTyper::<64>::add(
                    &raw const range1,
                    &WordTyperTestAddTestTestBodyClosure_3::<Word64Type>::call::<usize>(
                        &raw const set,
                        initializer_list::<usize>::of(&[112, usize::MAX - 10094, usize::MAX - 950]),
                    ),
                    TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone),
                ),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/compiler/turboshaft/turboshaft-typer-unittest.cc".as_ptr(),
                        148,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_le_slices::<64>(
                &raw mut gtest_ar,
                c"Slices({Range(0, 40), Range(512, 1103), Range(max - 9694, max)})".as_ptr(),
                c"WordOperationTyper<TestFixture::Bits>::Add(Set({112, max - 10094, max - 950}), range1, this->zone())"
                    .as_ptr(),
                &rt::scoped(Slices::<Word64Type>::new(initializer_list::of(&[
                    WordTyperTestAddTestTestBodyClosure::<Word64Type>::call::<usize>(&raw const range, 0, 40),
                    WordTyperTestAddTestTestBodyClosure::<Word64Type>::call::<usize>(&raw const range, 512, 1103),
                    WordTyperTestAddTestTestBodyClosure::<Word64Type>::call::<usize>(
                        &raw const range,
                        usize::MAX - 9694,
                        max,
                    ),
                ])))
                .0,
                &WordOperationTyper::<64>::add(
                    &WordTyperTestAddTestTestBodyClosure_3::<Word64Type>::call::<usize>(
                        &raw const set,
                        initializer_list::<usize>::of(&[112, usize::MAX - 10094, usize::MAX - 950]),
                    ),
                    &raw const range1,
                    TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone),
                ),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/compiler/turboshaft/turboshaft-typer-unittest.cc".as_ptr(),
                        148,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_le_slices::<64>(
                &raw mut gtest_ar,
                c"Slices({Range(512, 1103), Range(max - 450, 140)})".as_ptr(),
                c"WordOperationTyper<TestFixture::Bits>::Add(range1, Set({112, max - 850}), this->zone())".as_ptr(),
                &rt::scoped(Slices::<Word64Type>::new(initializer_list::of(&[
                    WordTyperTestAddTestTestBodyClosure::<Word64Type>::call::<usize>(&raw const range, 512, 1103),
                    WordTyperTestAddTestTestBodyClosure::<Word64Type>::call::<usize>(
                        &raw const range,
                        usize::MAX - 450,
                        140,
                    ),
                ])))
                .0,
                &WordOperationTyper::<64>::add(
                    &raw const range1,
                    &WordTyperTestAddTestTestBodyClosure_3::<Word64Type>::call::<usize>(
                        &raw const set,
                        initializer_list::<usize>::of(&[112, usize::MAX - 850]),
                    ),
                    TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone),
                ),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/compiler/turboshaft/turboshaft-typer-unittest.cc".as_ptr(),
                        150,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_le_slices::<64>(
                &raw mut gtest_ar,
                c"Slices({Range(512, 1103), Range(max - 450, 140)})".as_ptr(),
                c"WordOperationTyper<TestFixture::Bits>::Add(Set({112, max - 850}), range1, this->zone())".as_ptr(),
                &rt::scoped(Slices::<Word64Type>::new(initializer_list::of(&[
                    WordTyperTestAddTestTestBodyClosure::<Word64Type>::call::<usize>(&raw const range, 512, 1103),
                    WordTyperTestAddTestTestBodyClosure::<Word64Type>::call::<usize>(
                        &raw const range,
                        usize::MAX - 450,
                        140,
                    ),
                ])))
                .0,
                &WordOperationTyper::<64>::add(
                    &WordTyperTestAddTestTestBodyClosure_3::<Word64Type>::call::<usize>(
                        &raw const set,
                        initializer_list::<usize>::of(&[112, usize::MAX - 850]),
                    ),
                    &raw const range1,
                    TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone),
                ),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/compiler/turboshaft/turboshaft-typer-unittest.cc".as_ptr(),
                        150,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_le::<64>(
                &raw mut gtest_ar,
                c"Range(396, 990)".as_ptr(),
                c"WordOperationTyper<TestFixture::Bits>::Add(range1, Set({max - 3, max - 1, max}), this->zone())"
                    .as_ptr(),
                &WordTyperTestAddTestTestBodyClosure::<Word64Type>::call::<usize>(&raw const range, 396, 990),
                &WordOperationTyper::<64>::add(
                    &raw const range1,
                    &WordTyperTestAddTestTestBodyClosure_3::<Word64Type>::call::<usize>(
                        &raw const set,
                        initializer_list::of(&[usize::MAX - 3, usize::MAX - 1, max]),
                    ),
                    TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone),
                ),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/compiler/turboshaft/turboshaft-typer-unittest.cc".as_ptr(),
                        151,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_le::<64>(
                &raw mut gtest_ar,
                c"Range(396, 990)".as_ptr(),
                c"WordOperationTyper<TestFixture::Bits>::Add(Set({max - 3, max - 1, max}), range1, this->zone())"
                    .as_ptr(),
                &WordTyperTestAddTestTestBodyClosure::<Word64Type>::call::<usize>(&raw const range, 396, 990),
                &WordOperationTyper::<64>::add(
                    &WordTyperTestAddTestTestBodyClosure_3::<Word64Type>::call::<usize>(
                        &raw const set,
                        initializer_list::of(&[usize::MAX - 3, usize::MAX - 1, max]),
                    ),
                    &raw const range1,
                    TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone),
                ),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/compiler/turboshaft/turboshaft-typer-unittest.cc".as_ptr(),
                        151,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        // [a,b](wrapping) + {x1, ..., xn}
        let range2 =
            WordTyperTestAddTestTestBodyClosure::<Word64Type>::call::<usize>(&raw const range, usize::MAX - 30, 82);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_le_slices::<64>(
                &raw mut gtest_ar,
                c"Slices({Range(max - 30, 82), Range(max - 10, 102)})".as_ptr(),
                c"WordOperationTyper<TestFixture::Bits>::Add(range2, Set({0, 20}), this->zone())".as_ptr(),
                &rt::scoped(Slices::<Word64Type>::new(initializer_list::of(&[
                    WordTyperTestAddTestTestBodyClosure::<Word64Type>::call::<usize>(
                        &raw const range,
                        usize::MAX - 30,
                        82,
                    ),
                    WordTyperTestAddTestTestBodyClosure::<Word64Type>::call::<usize>(
                        &raw const range,
                        usize::MAX - 10,
                        102,
                    ),
                ])))
                .0,
                &WordOperationTyper::<64>::add(
                    &raw const range2,
                    &WordTyperTestAddTestTestBodyClosure_3::<Word64Type>::call::<usize>(
                        &raw const set,
                        initializer_list::<usize>::of(&[0, 20]),
                    ),
                    TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone),
                ),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/compiler/turboshaft/turboshaft-typer-unittest.cc".as_ptr(),
                        155,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_le_slices::<64>(
                &raw mut gtest_ar,
                c"Slices({Range(max - 30, 82), Range(max - 10, 102)})".as_ptr(),
                c"WordOperationTyper<TestFixture::Bits>::Add(Set({0, 20}), range2, this->zone())".as_ptr(),
                &rt::scoped(Slices::<Word64Type>::new(initializer_list::of(&[
                    WordTyperTestAddTestTestBodyClosure::<Word64Type>::call::<usize>(
                        &raw const range,
                        usize::MAX - 30,
                        82,
                    ),
                    WordTyperTestAddTestTestBodyClosure::<Word64Type>::call::<usize>(
                        &raw const range,
                        usize::MAX - 10,
                        102,
                    ),
                ])))
                .0,
                &WordOperationTyper::<64>::add(
                    &WordTyperTestAddTestTestBodyClosure_3::<Word64Type>::call::<usize>(
                        &raw const set,
                        initializer_list::<usize>::of(&[0, 20]),
                    ),
                    &raw const range2,
                    TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone),
                ),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/compiler/turboshaft/turboshaft-typer-unittest.cc".as_ptr(),
                        155,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_le_slices::<64>(
                &raw mut gtest_ar,
                c"Slices({Range(max - 10, 101), Range(0, 112), Range(1, 114), Range(max - 31, 81)})".as_ptr(),
                c"WordOperationTyper<TestFixture::Bits>::Add(range2, Set({20, 30, 32, max}), this->zone())".as_ptr(),
                &rt::scoped(Slices::<Word64Type>::new(initializer_list::of(&[
                    WordTyperTestAddTestTestBodyClosure::<Word64Type>::call::<usize>(
                        &raw const range,
                        usize::MAX - 10,
                        101,
                    ),
                    WordTyperTestAddTestTestBodyClosure::<Word64Type>::call::<usize>(&raw const range, 0, 112),
                    WordTyperTestAddTestTestBodyClosure::<Word64Type>::call::<usize>(&raw const range, 1, 114),
                    WordTyperTestAddTestTestBodyClosure::<Word64Type>::call::<usize>(
                        &raw const range,
                        usize::MAX - 31,
                        81,
                    ),
                ])))
                .0,
                &WordOperationTyper::<64>::add(
                    &raw const range2,
                    &WordTyperTestAddTestTestBodyClosure_3::<Word64Type>::call::<usize>(
                        &raw const set,
                        initializer_list::of(&[20, 30, 32, max]),
                    ),
                    TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone),
                ),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/compiler/turboshaft/turboshaft-typer-unittest.cc".as_ptr(),
                        158,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_le_slices::<64>(
                &raw mut gtest_ar,
                c"Slices({Range(max - 10, 101), Range(0, 112), Range(1, 114), Range(max - 31, 81)})".as_ptr(),
                c"WordOperationTyper<TestFixture::Bits>::Add(Set({20, 30, 32, max}), range2, this->zone())".as_ptr(),
                &rt::scoped(Slices::<Word64Type>::new(initializer_list::of(&[
                    WordTyperTestAddTestTestBodyClosure::<Word64Type>::call::<usize>(
                        &raw const range,
                        usize::MAX - 10,
                        101,
                    ),
                    WordTyperTestAddTestTestBodyClosure::<Word64Type>::call::<usize>(&raw const range, 0, 112),
                    WordTyperTestAddTestTestBodyClosure::<Word64Type>::call::<usize>(&raw const range, 1, 114),
                    WordTyperTestAddTestTestBodyClosure::<Word64Type>::call::<usize>(
                        &raw const range,
                        usize::MAX - 31,
                        81,
                    ),
                ])))
                .0,
                &WordOperationTyper::<64>::add(
                    &WordTyperTestAddTestTestBodyClosure_3::<Word64Type>::call::<usize>(
                        &raw const set,
                        initializer_list::of(&[20, 30, 32, max]),
                    ),
                    &raw const range2,
                    TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone),
                ),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/compiler/turboshaft/turboshaft-typer-unittest.cc".as_ptr(),
                        158,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_le_slices::<64>(
                &raw mut gtest_ar,
                c"Slices({Range(969, 1082), Range(1969, 2082)})".as_ptr(),
                c"WordOperationTyper<TestFixture::Bits>::Add(range2, Set({1000, 2000}), this->zone())".as_ptr(),
                &rt::scoped(Slices::<Word64Type>::new(initializer_list::of(&[
                    WordTyperTestAddTestTestBodyClosure::<Word64Type>::call::<usize>(&raw const range, 969, 1082),
                    WordTyperTestAddTestTestBodyClosure::<Word64Type>::call::<usize>(&raw const range, 1969, 2082),
                ])))
                .0,
                &WordOperationTyper::<64>::add(
                    &raw const range2,
                    &WordTyperTestAddTestTestBodyClosure_3::<Word64Type>::call::<usize>(
                        &raw const set,
                        initializer_list::<usize>::of(&[1000, 2000]),
                    ),
                    TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone),
                ),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/compiler/turboshaft/turboshaft-typer-unittest.cc".as_ptr(),
                        160,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_le_slices::<64>(
                &raw mut gtest_ar,
                c"Slices({Range(969, 1082), Range(1969, 2082)})".as_ptr(),
                c"WordOperationTyper<TestFixture::Bits>::Add(Set({1000, 2000}), range2, this->zone())".as_ptr(),
                &rt::scoped(Slices::<Word64Type>::new(initializer_list::of(&[
                    WordTyperTestAddTestTestBodyClosure::<Word64Type>::call::<usize>(&raw const range, 969, 1082),
                    WordTyperTestAddTestTestBodyClosure::<Word64Type>::call::<usize>(&raw const range, 1969, 2082),
                ])))
                .0,
                &WordOperationTyper::<64>::add(
                    &WordTyperTestAddTestTestBodyClosure_3::<Word64Type>::call::<usize>(
                        &raw const set,
                        initializer_list::<usize>::of(&[1000, 2000]),
                    ),
                    &raw const range2,
                    TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone),
                ),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/compiler/turboshaft/turboshaft-typer-unittest.cc".as_ptr(),
                        160,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_le_slices::<64>(
                &raw mut gtest_ar,
                c"Slices({Range(max - 39, 73), Range(max - 33, 79)})".as_ptr(),
                c"WordOperationTyper<TestFixture::Bits>::Add(range2, Set({max - 8, max - 2}), this->zone())".as_ptr(),
                &rt::scoped(Slices::<Word64Type>::new(initializer_list::of(&[
                    WordTyperTestAddTestTestBodyClosure::<Word64Type>::call::<usize>(
                        &raw const range,
                        usize::MAX - 39,
                        73,
                    ),
                    WordTyperTestAddTestTestBodyClosure::<Word64Type>::call::<usize>(
                        &raw const range,
                        usize::MAX - 33,
                        79,
                    ),
                ])))
                .0,
                &WordOperationTyper::<64>::add(
                    &raw const range2,
                    &WordTyperTestAddTestTestBodyClosure_3::<Word64Type>::call::<usize>(
                        &raw const set,
                        initializer_list::<usize>::of(&[usize::MAX - 8, usize::MAX - 2]),
                    ),
                    TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone),
                ),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/compiler/turboshaft/turboshaft-typer-unittest.cc".as_ptr(),
                        162,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_le_slices::<64>(
                &raw mut gtest_ar,
                c"Slices({Range(max - 39, 73), Range(max - 33, 79)})".as_ptr(),
                c"WordOperationTyper<TestFixture::Bits>::Add(Set({max - 8, max - 2}), range2, this->zone())".as_ptr(),
                &rt::scoped(Slices::<Word64Type>::new(initializer_list::of(&[
                    WordTyperTestAddTestTestBodyClosure::<Word64Type>::call::<usize>(
                        &raw const range,
                        usize::MAX - 39,
                        73,
                    ),
                    WordTyperTestAddTestTestBodyClosure::<Word64Type>::call::<usize>(
                        &raw const range,
                        usize::MAX - 33,
                        79,
                    ),
                ])))
                .0,
                &WordOperationTyper::<64>::add(
                    &WordTyperTestAddTestTestBodyClosure_3::<Word64Type>::call::<usize>(
                        &raw const set,
                        initializer_list::<usize>::of(&[usize::MAX - 8, usize::MAX - 2]),
                    ),
                    &raw const range2,
                    TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone),
                ),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/compiler/turboshaft/turboshaft-typer-unittest.cc".as_ptr(),
                        162,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        // Adding ranges.
        // [a, b](non-wrapping) + [c, d](non-wrapping)
        let range1 = WordTyperTestAddTestTestBodyClosure::<Word64Type>::call::<usize>(&raw const range, 30, 990);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_le::<64>(
                &raw mut gtest_ar,
                c"Range(30, 992)".as_ptr(),
                c"WordOperationTyper<TestFixture::Bits>::Add(range1, Range(0, 2), this->zone())".as_ptr(),
                &WordTyperTestAddTestTestBodyClosure::<Word64Type>::call::<usize>(&raw const range, 30, 992),
                &WordOperationTyper::<64>::add(
                    &raw const range1,
                    &WordTyperTestAddTestTestBodyClosure::<Word64Type>::call::<usize>(&raw const range, 0, 2),
                    TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone),
                ),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/compiler/turboshaft/turboshaft-typer-unittest.cc".as_ptr(),
                        169,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_le::<64>(
                &raw mut gtest_ar,
                c"Range(30, 992)".as_ptr(),
                c"WordOperationTyper<TestFixture::Bits>::Add(Range(0, 2), range1, this->zone())".as_ptr(),
                &WordTyperTestAddTestTestBodyClosure::<Word64Type>::call::<usize>(&raw const range, 30, 992),
                &WordOperationTyper::<64>::add(
                    &WordTyperTestAddTestTestBodyClosure::<Word64Type>::call::<usize>(&raw const range, 0, 2),
                    &raw const range1,
                    TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone),
                ),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/compiler/turboshaft/turboshaft-typer-unittest.cc".as_ptr(),
                        169,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_le::<64>(
                &raw mut gtest_ar,
                c"Range(1030, 22990)".as_ptr(),
                c"WordOperationTyper<TestFixture::Bits>::Add(range1, Range(1000, 22000), this->zone())".as_ptr(),
                &WordTyperTestAddTestTestBodyClosure::<Word64Type>::call::<usize>(&raw const range, 1030, 22990),
                &WordOperationTyper::<64>::add(
                    &raw const range1,
                    &WordTyperTestAddTestTestBodyClosure::<Word64Type>::call::<usize>(&raw const range, 1000, 22000),
                    TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone),
                ),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/compiler/turboshaft/turboshaft-typer-unittest.cc".as_ptr(),
                        170,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_le::<64>(
                &raw mut gtest_ar,
                c"Range(1030, 22990)".as_ptr(),
                c"WordOperationTyper<TestFixture::Bits>::Add(Range(1000, 22000), range1, this->zone())".as_ptr(),
                &WordTyperTestAddTestTestBodyClosure::<Word64Type>::call::<usize>(&raw const range, 1030, 22990),
                &WordOperationTyper::<64>::add(
                    &WordTyperTestAddTestTestBodyClosure::<Word64Type>::call::<usize>(&raw const range, 1000, 22000),
                    &raw const range1,
                    TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone),
                ),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/compiler/turboshaft/turboshaft-typer-unittest.cc".as_ptr(),
                        170,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_le::<64>(
                &raw mut gtest_ar,
                c"Range(30, max - 10)".as_ptr(),
                c"WordOperationTyper<TestFixture::Bits>::Add(range1, Range(0, max - 1000), this->zone())".as_ptr(),
                &WordTyperTestAddTestTestBodyClosure::<Word64Type>::call::<usize>(
                    &raw const range,
                    30,
                    usize::MAX - 10,
                ),
                &WordOperationTyper::<64>::add(
                    &raw const range1,
                    &WordTyperTestAddTestTestBodyClosure::<Word64Type>::call::<usize>(
                        &raw const range,
                        0,
                        usize::MAX - 1000,
                    ),
                    TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone),
                ),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/compiler/turboshaft/turboshaft-typer-unittest.cc".as_ptr(),
                        171,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_le::<64>(
                &raw mut gtest_ar,
                c"Range(30, max - 10)".as_ptr(),
                c"WordOperationTyper<TestFixture::Bits>::Add(Range(0, max - 1000), range1, this->zone())".as_ptr(),
                &WordTyperTestAddTestTestBodyClosure::<Word64Type>::call::<usize>(
                    &raw const range,
                    30,
                    usize::MAX - 10,
                ),
                &WordOperationTyper::<64>::add(
                    &WordTyperTestAddTestTestBodyClosure::<Word64Type>::call::<usize>(
                        &raw const range,
                        0,
                        usize::MAX - 1000,
                    ),
                    &raw const range1,
                    TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone),
                ),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/compiler/turboshaft/turboshaft-typer-unittest.cc".as_ptr(),
                        171,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_le::<64>(
                &raw mut gtest_ar,
                c"Range(max - 770, 289)".as_ptr(),
                c"WordOperationTyper<TestFixture::Bits>::Add(range1, Range(max - 800, max - 700), this->zone())"
                    .as_ptr(),
                &WordTyperTestAddTestTestBodyClosure::<Word64Type>::call::<usize>(
                    &raw const range,
                    usize::MAX - 770,
                    289,
                ),
                &WordOperationTyper::<64>::add(
                    &raw const range1,
                    &WordTyperTestAddTestTestBodyClosure::<Word64Type>::call::<usize>(
                        &raw const range,
                        usize::MAX - 800,
                        usize::MAX - 700,
                    ),
                    TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone),
                ),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/compiler/turboshaft/turboshaft-typer-unittest.cc".as_ptr(),
                        172,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_le::<64>(
                &raw mut gtest_ar,
                c"Range(max - 770, 289)".as_ptr(),
                c"WordOperationTyper<TestFixture::Bits>::Add(Range(max - 800, max - 700), range1, this->zone())"
                    .as_ptr(),
                &WordTyperTestAddTestTestBodyClosure::<Word64Type>::call::<usize>(
                    &raw const range,
                    usize::MAX - 770,
                    289,
                ),
                &WordOperationTyper::<64>::add(
                    &WordTyperTestAddTestTestBodyClosure::<Word64Type>::call::<usize>(
                        &raw const range,
                        usize::MAX - 800,
                        usize::MAX - 700,
                    ),
                    &raw const range1,
                    TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone),
                ),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/compiler/turboshaft/turboshaft-typer-unittest.cc".as_ptr(),
                        172,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_le::<64>(
                &raw mut gtest_ar,
                c"Range(24, 989)".as_ptr(),
                c"WordOperationTyper<TestFixture::Bits>::Add(range1, Range(max - 5, max), this->zone())".as_ptr(),
                &WordTyperTestAddTestTestBodyClosure::<Word64Type>::call::<usize>(&raw const range, 24, 989),
                &WordOperationTyper::<64>::add(
                    &raw const range1,
                    &WordTyperTestAddTestTestBodyClosure::<Word64Type>::call::<usize>(
                        &raw const range,
                        usize::MAX - 5,
                        max,
                    ),
                    TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone),
                ),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/compiler/turboshaft/turboshaft-typer-unittest.cc".as_ptr(),
                        173,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_le::<64>(
                &raw mut gtest_ar,
                c"Range(24, 989)".as_ptr(),
                c"WordOperationTyper<TestFixture::Bits>::Add(Range(max - 5, max), range1, this->zone())".as_ptr(),
                &WordTyperTestAddTestTestBodyClosure::<Word64Type>::call::<usize>(&raw const range, 24, 989),
                &WordOperationTyper::<64>::add(
                    &WordTyperTestAddTestTestBodyClosure::<Word64Type>::call::<usize>(
                        &raw const range,
                        usize::MAX - 5,
                        max,
                    ),
                    &raw const range1,
                    TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone),
                ),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/compiler/turboshaft/turboshaft-typer-unittest.cc".as_ptr(),
                        173,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        // [a, b](wrapping) + [c, d](non-wrapping)
        let range2 =
            WordTyperTestAddTestTestBodyClosure::<Word64Type>::call::<usize>(&raw const range, usize::MAX - 40, 40);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_le::<64>(
                &raw mut gtest_ar,
                c"Range(max - 40, 48)".as_ptr(),
                c"WordOperationTyper<TestFixture::Bits>::Add(range2, Range(0, 8), this->zone())".as_ptr(),
                &WordTyperTestAddTestTestBodyClosure::<Word64Type>::call::<usize>(
                    &raw const range,
                    usize::MAX - 40,
                    48,
                ),
                &WordOperationTyper::<64>::add(
                    &raw const range2,
                    &WordTyperTestAddTestTestBodyClosure::<Word64Type>::call::<usize>(&raw const range, 0, 8),
                    TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone),
                ),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/compiler/turboshaft/turboshaft-typer-unittest.cc".as_ptr(),
                        176,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_le::<64>(
                &raw mut gtest_ar,
                c"Range(max - 40, 48)".as_ptr(),
                c"WordOperationTyper<TestFixture::Bits>::Add(Range(0, 8), range2, this->zone())".as_ptr(),
                &WordTyperTestAddTestTestBodyClosure::<Word64Type>::call::<usize>(
                    &raw const range,
                    usize::MAX - 40,
                    48,
                ),
                &WordOperationTyper::<64>::add(
                    &WordTyperTestAddTestTestBodyClosure::<Word64Type>::call::<usize>(&raw const range, 0, 8),
                    &raw const range2,
                    TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone),
                ),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/compiler/turboshaft/turboshaft-typer-unittest.cc".as_ptr(),
                        176,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_le::<64>(
                &raw mut gtest_ar,
                c"Range(1959, 90040)".as_ptr(),
                c"WordOperationTyper<TestFixture::Bits>::Add(range2, Range(2000, 90000), this->zone())".as_ptr(),
                &WordTyperTestAddTestTestBodyClosure::<Word64Type>::call::<usize>(&raw const range, 1959, 90040),
                &WordOperationTyper::<64>::add(
                    &raw const range2,
                    &WordTyperTestAddTestTestBodyClosure::<Word64Type>::call::<usize>(&raw const range, 2000, 90000),
                    TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone),
                ),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/compiler/turboshaft/turboshaft-typer-unittest.cc".as_ptr(),
                        177,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_le::<64>(
                &raw mut gtest_ar,
                c"Range(1959, 90040)".as_ptr(),
                c"WordOperationTyper<TestFixture::Bits>::Add(Range(2000, 90000), range2, this->zone())".as_ptr(),
                &WordTyperTestAddTestTestBodyClosure::<Word64Type>::call::<usize>(&raw const range, 1959, 90040),
                &WordOperationTyper::<64>::add(
                    &WordTyperTestAddTestTestBodyClosure::<Word64Type>::call::<usize>(&raw const range, 2000, 90000),
                    &raw const range2,
                    TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone),
                ),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/compiler/turboshaft/turboshaft-typer-unittest.cc".as_ptr(),
                        177,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_le::<64>(
                &raw mut gtest_ar,
                c"Range(max - 441, max - 160)".as_ptr(),
                c"WordOperationTyper<TestFixture::Bits>::Add(range2, Range(max - 400, max - 200), this->zone())"
                    .as_ptr(),
                &WordTyperTestAddTestTestBodyClosure::<Word64Type>::call::<usize>(
                    &raw const range,
                    usize::MAX - 441,
                    usize::MAX - 160,
                ),
                &WordOperationTyper::<64>::add(
                    &raw const range2,
                    &WordTyperTestAddTestTestBodyClosure::<Word64Type>::call::<usize>(
                        &raw const range,
                        usize::MAX - 400,
                        usize::MAX - 200,
                    ),
                    TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone),
                ),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/compiler/turboshaft/turboshaft-typer-unittest.cc".as_ptr(),
                        179,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_le::<64>(
                &raw mut gtest_ar,
                c"Range(max - 441, max - 160)".as_ptr(),
                c"WordOperationTyper<TestFixture::Bits>::Add(Range(max - 400, max - 200), range2, this->zone())"
                    .as_ptr(),
                &WordTyperTestAddTestTestBodyClosure::<Word64Type>::call::<usize>(
                    &raw const range,
                    usize::MAX - 441,
                    usize::MAX - 160,
                ),
                &WordOperationTyper::<64>::add(
                    &WordTyperTestAddTestTestBodyClosure::<Word64Type>::call::<usize>(
                        &raw const range,
                        usize::MAX - 400,
                        usize::MAX - 200,
                    ),
                    &raw const range2,
                    TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone),
                ),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/compiler/turboshaft/turboshaft-typer-unittest.cc".as_ptr(),
                        179,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_le::<64>(
                &raw mut gtest_ar,
                c"Range(max - 40, max - 42)".as_ptr(),
                c"WordOperationTyper<TestFixture::Bits>::Add(range2, Range(0, max - 82), this->zone())".as_ptr(),
                &WordTyperTestAddTestTestBodyClosure::<Word64Type>::call::<usize>(
                    &raw const range,
                    usize::MAX - 40,
                    usize::MAX - 42,
                ),
                &WordOperationTyper::<64>::add(
                    &raw const range2,
                    &WordTyperTestAddTestTestBodyClosure::<Word64Type>::call::<usize>(
                        &raw const range,
                        0,
                        usize::MAX - 82,
                    ),
                    TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone),
                ),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/compiler/turboshaft/turboshaft-typer-unittest.cc".as_ptr(),
                        180,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_le::<64>(
                &raw mut gtest_ar,
                c"Range(max - 40, max - 42)".as_ptr(),
                c"WordOperationTyper<TestFixture::Bits>::Add(Range(0, max - 82), range2, this->zone())".as_ptr(),
                &WordTyperTestAddTestTestBodyClosure::<Word64Type>::call::<usize>(
                    &raw const range,
                    usize::MAX - 40,
                    usize::MAX - 42,
                ),
                &WordOperationTyper::<64>::add(
                    &WordTyperTestAddTestTestBodyClosure::<Word64Type>::call::<usize>(
                        &raw const range,
                        0,
                        usize::MAX - 82,
                    ),
                    &raw const range2,
                    TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone),
                ),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/compiler/turboshaft/turboshaft-typer-unittest.cc".as_ptr(),
                        180,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_le::<64>(
                &raw mut gtest_ar,
                c"T::Any()".as_ptr(),
                c"WordOperationTyper<TestFixture::Bits>::Add(range2, Range(0, max - 81), this->zone())".as_ptr(),
                &Word64Type::any(),
                &WordOperationTyper::<64>::add(
                    &raw const range2,
                    &WordTyperTestAddTestTestBodyClosure::<Word64Type>::call::<usize>(
                        &raw const range,
                        0,
                        usize::MAX - 81,
                    ),
                    TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone),
                ),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/compiler/turboshaft/turboshaft-typer-unittest.cc".as_ptr(),
                        181,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_le::<64>(
                &raw mut gtest_ar,
                c"T::Any()".as_ptr(),
                c"WordOperationTyper<TestFixture::Bits>::Add(Range(0, max - 81), range2, this->zone())".as_ptr(),
                &Word64Type::any(),
                &WordOperationTyper::<64>::add(
                    &WordTyperTestAddTestTestBodyClosure::<Word64Type>::call::<usize>(
                        &raw const range,
                        0,
                        usize::MAX - 81,
                    ),
                    &raw const range2,
                    TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone),
                ),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/compiler/turboshaft/turboshaft-typer-unittest.cc".as_ptr(),
                        181,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_le::<64>(
                &raw mut gtest_ar,
                c"T::Any()".as_ptr(),
                c"WordOperationTyper<TestFixture::Bits>::Add(range2, Range(20, max - 20), this->zone())".as_ptr(),
                &Word64Type::any(),
                &WordOperationTyper::<64>::add(
                    &raw const range2,
                    &WordTyperTestAddTestTestBodyClosure::<Word64Type>::call::<usize>(
                        &raw const range,
                        20,
                        usize::MAX - 20,
                    ),
                    TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone),
                ),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/compiler/turboshaft/turboshaft-typer-unittest.cc".as_ptr(),
                        182,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_le::<64>(
                &raw mut gtest_ar,
                c"T::Any()".as_ptr(),
                c"WordOperationTyper<TestFixture::Bits>::Add(Range(20, max - 20), range2, this->zone())".as_ptr(),
                &Word64Type::any(),
                &WordOperationTyper::<64>::add(
                    &WordTyperTestAddTestTestBodyClosure::<Word64Type>::call::<usize>(
                        &raw const range,
                        20,
                        usize::MAX - 20,
                    ),
                    &raw const range2,
                    TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone),
                ),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/compiler/turboshaft/turboshaft-typer-unittest.cc".as_ptr(),
                        182,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        // [a, b](wrapping) + [c, d](wrapping)
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_le::<64>(
                &raw mut gtest_ar,
                c"Range(max - 81, 80)".as_ptr(),
                c"WordOperationTyper<TestFixture::Bits>::Add(range2, range2, this->zone())".as_ptr(),
                &WordTyperTestAddTestTestBodyClosure::<Word64Type>::call::<usize>(
                    &raw const range,
                    usize::MAX - 81,
                    80,
                ),
                &WordOperationTyper::<64>::add(
                    &raw const range2,
                    &raw const range2,
                    TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone),
                ),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/compiler/turboshaft/turboshaft-typer-unittest.cc".as_ptr(),
                        184,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_le::<64>(
                &raw mut gtest_ar,
                c"Range(max - 81, 80)".as_ptr(),
                c"WordOperationTyper<TestFixture::Bits>::Add(range2, range2, this->zone())".as_ptr(),
                &WordTyperTestAddTestTestBodyClosure::<Word64Type>::call::<usize>(
                    &raw const range,
                    usize::MAX - 81,
                    80,
                ),
                &WordOperationTyper::<64>::add(
                    &raw const range2,
                    &raw const range2,
                    TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone),
                ),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/compiler/turboshaft/turboshaft-typer-unittest.cc".as_ptr(),
                        184,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_le::<64>(
                &raw mut gtest_ar,
                c"Range(max - 43, 42)".as_ptr(),
                c"WordOperationTyper<TestFixture::Bits>::Add(range2, Range(max - 2, 2), this->zone())".as_ptr(),
                &WordTyperTestAddTestTestBodyClosure::<Word64Type>::call::<usize>(
                    &raw const range,
                    usize::MAX - 43,
                    42,
                ),
                &WordOperationTyper::<64>::add(
                    &raw const range2,
                    &WordTyperTestAddTestTestBodyClosure::<Word64Type>::call::<usize>(
                        &raw const range,
                        usize::MAX - 2,
                        2,
                    ),
                    TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone),
                ),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/compiler/turboshaft/turboshaft-typer-unittest.cc".as_ptr(),
                        185,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_le::<64>(
                &raw mut gtest_ar,
                c"Range(max - 43, 42)".as_ptr(),
                c"WordOperationTyper<TestFixture::Bits>::Add(Range(max - 2, 2), range2, this->zone())".as_ptr(),
                &WordTyperTestAddTestTestBodyClosure::<Word64Type>::call::<usize>(
                    &raw const range,
                    usize::MAX - 43,
                    42,
                ),
                &WordOperationTyper::<64>::add(
                    &WordTyperTestAddTestTestBodyClosure::<Word64Type>::call::<usize>(
                        &raw const range,
                        usize::MAX - 2,
                        2,
                    ),
                    &raw const range2,
                    TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone),
                ),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/compiler/turboshaft/turboshaft-typer-unittest.cc".as_ptr(),
                        185,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_le::<64>(
                &raw mut gtest_ar,
                c"Range(959, 140)".as_ptr(),
                c"WordOperationTyper<TestFixture::Bits>::Add(range2, Range(1000, 100), this->zone())".as_ptr(),
                &WordTyperTestAddTestTestBodyClosure::<Word64Type>::call::<usize>(&raw const range, 959, 140),
                &WordOperationTyper::<64>::add(
                    &raw const range2,
                    &WordTyperTestAddTestTestBodyClosure::<Word64Type>::call::<usize>(&raw const range, 1000, 100),
                    TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone),
                ),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/compiler/turboshaft/turboshaft-typer-unittest.cc".as_ptr(),
                        186,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_le::<64>(
                &raw mut gtest_ar,
                c"Range(959, 140)".as_ptr(),
                c"WordOperationTyper<TestFixture::Bits>::Add(Range(1000, 100), range2, this->zone())".as_ptr(),
                &WordTyperTestAddTestTestBodyClosure::<Word64Type>::call::<usize>(&raw const range, 959, 140),
                &WordOperationTyper::<64>::add(
                    &WordTyperTestAddTestTestBodyClosure::<Word64Type>::call::<usize>(&raw const range, 1000, 100),
                    &raw const range2,
                    TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone),
                ),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/compiler/turboshaft/turboshaft-typer-unittest.cc".as_ptr(),
                        186,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }

    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WordTyperTest::<Word64Type>::construct(this as *mut WordTyperTest<Word64Type>);
        *(this as *mut *const rt::Table) = rt::table!(WORD_TYPER_TEST_ADD_TEST_WORD64_TYPE_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WordTyperTest::<Word64Type>::destroy(this as *mut WordTyperTest<Word64Type>);
    }
}

pub static WORD_TYPER_TEST_ADD_TEST_WORD32_TYPE_VTABLE: rt::Const<(
    rt::VTable<WordTyperTestAddTestVtable<Word32Type>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: WordTyperTestAddTestVtable::<Word32Type> {
        destroy: WordTyperTestAddTest::<Word32Type>::destroy,
        delete: |p0| unsafe {
            WordTyperTestAddTest::<Word32Type>::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: WordTyperTestAddTest::<Word32Type>::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        _of: std::marker::PhantomData,
    },
},));

pub static WORD_TYPER_TEST_ADD_TEST_WORD64_TYPE_VTABLE: rt::Const<(
    rt::VTable<WordTyperTestAddTestVtable<Word64Type>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: WordTyperTestAddTestVtable::<Word64Type> {
        destroy: WordTyperTestAddTest::<Word64Type>::destroy,
        delete: |p0| unsafe {
            WordTyperTestAddTest::<Word64Type>::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: WordTyperTestAddTest::<Word64Type>::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        _of: std::marker::PhantomData,
    },
},));

impl WordTyperTestWidenExponentialTest<Word32Type> {
    pub unsafe fn test_body(this: *mut Self) {
        let max: u32 = u32::MAX;
        let mut constant = WordTyperTestWidenExponentialTestTestBodyClosure_3::<Word32Type> {
            _empty: 0,
            _of: std::marker::PhantomData,
        };
        let mut set = WordTyperTestWidenExponentialTestTestBodyClosure_2::<Word32Type> {
            this_: this,
            _of: std::marker::PhantomData,
        };
        let mut range = WordTyperTestWidenExponentialTestTestBodyClosure::<Word32Type> {
            this_: this,
            _of: std::marker::PhantomData,
        };
        {
            let unused_tmp_array_for_use_macro: [Use; 4] = [
                Use::new::<Slices<Word32Type>>(
                    &mut rt::scoped(Slices::<Word32Type>::new(initializer_list::<Word32Type>::new())).0,
                ),
                Use::new::<WordTyperTestWidenExponentialTestTestBodyClosure_3<Word32Type>>(&raw mut constant),
                Use::new::<WordTyperTestWidenExponentialTestTestBodyClosure_2<Word32Type>>(&raw mut set),
                Use::new::<WordTyperTestWidenExponentialTestTestBodyClosure<Word32Type>>(&raw mut range),
            ];
        }
        let size_of_ = move |type_: *const Word32Type| -> u32 {
            if Word32Type::is_set(type_) {
                return Word32Type::set_size(type_) as u32;
            }
            if Word32Type::is_wrapping(type_) {
                return Word32Type::range_to(type_).wrapping_add(max - Word32Type::range_from(type_)).wrapping_add(2);
            }
            Word32Type::range_to(type_).wrapping_sub(Word32Type::range_from(type_)).wrapping_add(1)
        };
        let doubled_in_size = move |old_type: *const Word32Type, new_type: *const Word32Type| -> bool {
            // If the `new_type` is any, we accept it.
            if Word32Type::is_any(new_type) {
                return true;
            }
            size_of_(old_type) <= 2u32.wrapping_mul(size_of_(new_type))
        };
        // c W set
        let ot = WordTyperTestWidenExponentialTestTestBodyClosure_3::<Word32Type>::call::<u32>(&raw const constant, 0);
        let nt = WordTyperTestWidenExponentialTestTestBodyClosure_2::<Word32Type>::call::<u32>(
            &raw const set,
            initializer_list::<u32>::of(&[0, 1]),
        );
        let result = WordOperationTyper::<32>::widen_exponential(
            &raw const ot,
            nt,
            TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone),
        );
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_le::<32>(
                &raw mut gtest_ar,
                c"ot".as_ptr(),
                c"result".as_ptr(),
                &raw const ot,
                &raw const result,
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/compiler/turboshaft/turboshaft-typer-unittest.cc".as_ptr(),
                        221,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_le::<32>(
                &raw mut gtest_ar,
                c"nt".as_ptr(),
                c"result".as_ptr(),
                &raw const nt,
                &raw const result,
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/compiler/turboshaft/turboshaft-typer-unittest.cc".as_ptr(),
                        221,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(doubled_in_size(&raw const ot, &raw const result)),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, string);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        string_view::of(c"../../test/unittests/compiler/turboshaft/turboshaft-typer-unittest.cc"),
                        221,
                        string::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"DoubledInSize(ot, result)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
            }
        }
        let ot = WordTyperTestWidenExponentialTestTestBodyClosure_3::<Word32Type>::call::<u32>(&raw const constant, 0);
        let nt = WordTyperTestWidenExponentialTestTestBodyClosure_2::<Word32Type>::call::<u32>(
            &raw const set,
            initializer_list::<u32>::of(&[0, 3]),
        );
        let result = WordOperationTyper::<32>::widen_exponential(
            &raw const ot,
            nt,
            TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone),
        );
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_le::<32>(
                &raw mut gtest_ar,
                c"ot".as_ptr(),
                c"result".as_ptr(),
                &raw const ot,
                &raw const result,
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/compiler/turboshaft/turboshaft-typer-unittest.cc".as_ptr(),
                        222,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_le::<32>(
                &raw mut gtest_ar,
                c"nt".as_ptr(),
                c"result".as_ptr(),
                &raw const nt,
                &raw const result,
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/compiler/turboshaft/turboshaft-typer-unittest.cc".as_ptr(),
                        222,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(doubled_in_size(&raw const ot, &raw const result)),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, string);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        string_view::of(c"../../test/unittests/compiler/turboshaft/turboshaft-typer-unittest.cc"),
                        222,
                        string::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"DoubledInSize(ot, result)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
            }
        }
        let ot = WordTyperTestWidenExponentialTestTestBodyClosure_3::<Word32Type>::call::<u32>(&raw const constant, 0);
        let nt = WordTyperTestWidenExponentialTestTestBodyClosure_2::<Word32Type>::call::<u32>(
            &raw const set,
            initializer_list::of(&[0, 1, max]),
        );
        let result = WordOperationTyper::<32>::widen_exponential(
            &raw const ot,
            nt,
            TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone),
        );
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_le::<32>(
                &raw mut gtest_ar,
                c"ot".as_ptr(),
                c"result".as_ptr(),
                &raw const ot,
                &raw const result,
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/compiler/turboshaft/turboshaft-typer-unittest.cc".as_ptr(),
                        223,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_le::<32>(
                &raw mut gtest_ar,
                c"nt".as_ptr(),
                c"result".as_ptr(),
                &raw const nt,
                &raw const result,
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/compiler/turboshaft/turboshaft-typer-unittest.cc".as_ptr(),
                        223,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(doubled_in_size(&raw const ot, &raw const result)),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, string);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        string_view::of(c"../../test/unittests/compiler/turboshaft/turboshaft-typer-unittest.cc"),
                        223,
                        string::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"DoubledInSize(ot, result)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
            }
        }
        let ot = WordTyperTestWidenExponentialTestTestBodyClosure_3::<Word32Type>::call::<u32>(&raw const constant, 0);
        let nt = WordTyperTestWidenExponentialTestTestBodyClosure_2::<Word32Type>::call::<u32>(
            &raw const set,
            initializer_list::of(&[0, 1, 2, u32::MAX - 2, u32::MAX - 1, max]),
        );
        let result = WordOperationTyper::<32>::widen_exponential(
            &raw const ot,
            nt,
            TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone),
        );
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_le::<32>(
                &raw mut gtest_ar,
                c"ot".as_ptr(),
                c"result".as_ptr(),
                &raw const ot,
                &raw const result,
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/compiler/turboshaft/turboshaft-typer-unittest.cc".as_ptr(),
                        224,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_le::<32>(
                &raw mut gtest_ar,
                c"nt".as_ptr(),
                c"result".as_ptr(),
                &raw const nt,
                &raw const result,
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/compiler/turboshaft/turboshaft-typer-unittest.cc".as_ptr(),
                        224,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(doubled_in_size(&raw const ot, &raw const result)),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, string);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        string_view::of(c"../../test/unittests/compiler/turboshaft/turboshaft-typer-unittest.cc"),
                        224,
                        string::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"DoubledInSize(ot, result)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
            }
        }
        let ot =
            WordTyperTestWidenExponentialTestTestBodyClosure_3::<Word32Type>::call::<u32>(&raw const constant, max);
        let nt = WordTyperTestWidenExponentialTestTestBodyClosure_2::<Word32Type>::call::<u32>(
            &raw const set,
            initializer_list::of(&[0, 1, 2, u32::MAX - 2, max]),
        );
        let result = WordOperationTyper::<32>::widen_exponential(
            &raw const ot,
            nt,
            TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone),
        );
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_le::<32>(
                &raw mut gtest_ar,
                c"ot".as_ptr(),
                c"result".as_ptr(),
                &raw const ot,
                &raw const result,
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/compiler/turboshaft/turboshaft-typer-unittest.cc".as_ptr(),
                        225,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_le::<32>(
                &raw mut gtest_ar,
                c"nt".as_ptr(),
                c"result".as_ptr(),
                &raw const nt,
                &raw const result,
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/compiler/turboshaft/turboshaft-typer-unittest.cc".as_ptr(),
                        225,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(doubled_in_size(&raw const ot, &raw const result)),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, string);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        string_view::of(c"../../test/unittests/compiler/turboshaft/turboshaft-typer-unittest.cc"),
                        225,
                        string::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"DoubledInSize(ot, result)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
            }
        }
        // c W range
        let ot = WordTyperTestWidenExponentialTestTestBodyClosure_3::<Word32Type>::call::<u32>(&raw const constant, 0);
        let nt = WordTyperTestWidenExponentialTestTestBodyClosure::<Word32Type>::call::<u32>(&raw const range, 0, 100);
        let result = WordOperationTyper::<32>::widen_exponential(
            &raw const ot,
            nt,
            TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone),
        );
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_le::<32>(
                &raw mut gtest_ar,
                c"ot".as_ptr(),
                c"result".as_ptr(),
                &raw const ot,
                &raw const result,
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/compiler/turboshaft/turboshaft-typer-unittest.cc".as_ptr(),
                        227,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_le::<32>(
                &raw mut gtest_ar,
                c"nt".as_ptr(),
                c"result".as_ptr(),
                &raw const nt,
                &raw const result,
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/compiler/turboshaft/turboshaft-typer-unittest.cc".as_ptr(),
                        227,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(doubled_in_size(&raw const ot, &raw const result)),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, string);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        string_view::of(c"../../test/unittests/compiler/turboshaft/turboshaft-typer-unittest.cc"),
                        227,
                        string::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"DoubledInSize(ot, result)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
            }
        }
        let ot =
            WordTyperTestWidenExponentialTestTestBodyClosure_3::<Word32Type>::call::<u32>(&raw const constant, 100);
        let nt = WordTyperTestWidenExponentialTestTestBodyClosure::<Word32Type>::call::<u32>(&raw const range, 50, 100);
        let result = WordOperationTyper::<32>::widen_exponential(
            &raw const ot,
            nt,
            TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone),
        );
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_le::<32>(
                &raw mut gtest_ar,
                c"ot".as_ptr(),
                c"result".as_ptr(),
                &raw const ot,
                &raw const result,
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/compiler/turboshaft/turboshaft-typer-unittest.cc".as_ptr(),
                        228,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_le::<32>(
                &raw mut gtest_ar,
                c"nt".as_ptr(),
                c"result".as_ptr(),
                &raw const nt,
                &raw const result,
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/compiler/turboshaft/turboshaft-typer-unittest.cc".as_ptr(),
                        228,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(doubled_in_size(&raw const ot, &raw const result)),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, string);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        string_view::of(c"../../test/unittests/compiler/turboshaft/turboshaft-typer-unittest.cc"),
                        228,
                        string::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"DoubledInSize(ot, result)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
            }
        }
        let ot =
            WordTyperTestWidenExponentialTestTestBodyClosure_3::<Word32Type>::call::<u32>(&raw const constant, 100);
        let nt = WordTyperTestWidenExponentialTestTestBodyClosure::<Word32Type>::call::<u32>(&raw const range, 50, 150);
        let result = WordOperationTyper::<32>::widen_exponential(
            &raw const ot,
            nt,
            TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone),
        );
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_le::<32>(
                &raw mut gtest_ar,
                c"ot".as_ptr(),
                c"result".as_ptr(),
                &raw const ot,
                &raw const result,
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/compiler/turboshaft/turboshaft-typer-unittest.cc".as_ptr(),
                        229,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_le::<32>(
                &raw mut gtest_ar,
                c"nt".as_ptr(),
                c"result".as_ptr(),
                &raw const nt,
                &raw const result,
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/compiler/turboshaft/turboshaft-typer-unittest.cc".as_ptr(),
                        229,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(doubled_in_size(&raw const ot, &raw const result)),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, string);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        string_view::of(c"../../test/unittests/compiler/turboshaft/turboshaft-typer-unittest.cc"),
                        229,
                        string::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"DoubledInSize(ot, result)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
            }
        }
        let ot = WordTyperTestWidenExponentialTestTestBodyClosure_3::<Word32Type>::call::<u32>(&raw const constant, 0);
        let nt = WordTyperTestWidenExponentialTestTestBodyClosure::<Word32Type>::call::<u32>(
            &raw const range,
            u32::MAX - 10,
            0,
        );
        let result = WordOperationTyper::<32>::widen_exponential(
            &raw const ot,
            nt,
            TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone),
        );
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_le::<32>(
                &raw mut gtest_ar,
                c"ot".as_ptr(),
                c"result".as_ptr(),
                &raw const ot,
                &raw const result,
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/compiler/turboshaft/turboshaft-typer-unittest.cc".as_ptr(),
                        230,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_le::<32>(
                &raw mut gtest_ar,
                c"nt".as_ptr(),
                c"result".as_ptr(),
                &raw const nt,
                &raw const result,
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/compiler/turboshaft/turboshaft-typer-unittest.cc".as_ptr(),
                        230,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(doubled_in_size(&raw const ot, &raw const result)),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, string);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        string_view::of(c"../../test/unittests/compiler/turboshaft/turboshaft-typer-unittest.cc"),
                        230,
                        string::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"DoubledInSize(ot, result)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
            }
        }
        let ot = WordTyperTestWidenExponentialTestTestBodyClosure_3::<Word32Type>::call::<u32>(&raw const constant, 0);
        let nt = WordTyperTestWidenExponentialTestTestBodyClosure::<Word32Type>::call::<u32>(
            &raw const range,
            u32::MAX - 10,
            10,
        );
        let result = WordOperationTyper::<32>::widen_exponential(
            &raw const ot,
            nt,
            TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone),
        );
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_le::<32>(
                &raw mut gtest_ar,
                c"ot".as_ptr(),
                c"result".as_ptr(),
                &raw const ot,
                &raw const result,
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/compiler/turboshaft/turboshaft-typer-unittest.cc".as_ptr(),
                        231,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_le::<32>(
                &raw mut gtest_ar,
                c"nt".as_ptr(),
                c"result".as_ptr(),
                &raw const nt,
                &raw const result,
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/compiler/turboshaft/turboshaft-typer-unittest.cc".as_ptr(),
                        231,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(doubled_in_size(&raw const ot, &raw const result)),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, string);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        string_view::of(c"../../test/unittests/compiler/turboshaft/turboshaft-typer-unittest.cc"),
                        231,
                        string::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"DoubledInSize(ot, result)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
            }
        }
        let ot = WordTyperTestWidenExponentialTestTestBodyClosure_3::<Word32Type>::call::<u32>(&raw const constant, 50);
        let nt = WordTyperTestWidenExponentialTestTestBodyClosure::<Word32Type>::call::<u32>(
            &raw const range,
            u32::MAX - 10000,
            100,
        );
        let result = WordOperationTyper::<32>::widen_exponential(
            &raw const ot,
            nt,
            TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone),
        );
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_le::<32>(
                &raw mut gtest_ar,
                c"ot".as_ptr(),
                c"result".as_ptr(),
                &raw const ot,
                &raw const result,
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/compiler/turboshaft/turboshaft-typer-unittest.cc".as_ptr(),
                        232,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_le::<32>(
                &raw mut gtest_ar,
                c"nt".as_ptr(),
                c"result".as_ptr(),
                &raw const nt,
                &raw const result,
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/compiler/turboshaft/turboshaft-typer-unittest.cc".as_ptr(),
                        232,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(doubled_in_size(&raw const ot, &raw const result)),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, string);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        string_view::of(c"../../test/unittests/compiler/turboshaft/turboshaft-typer-unittest.cc"),
                        232,
                        string::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"DoubledInSize(ot, result)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
            }
        }
        let ot =
            WordTyperTestWidenExponentialTestTestBodyClosure_3::<Word32Type>::call::<u32>(&raw const constant, max);
        let nt = Word32Type::any();
        let result = WordOperationTyper::<32>::widen_exponential(
            &raw const ot,
            nt,
            TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone),
        );
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_le::<32>(
                &raw mut gtest_ar,
                c"ot".as_ptr(),
                c"result".as_ptr(),
                &raw const ot,
                &raw const result,
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/compiler/turboshaft/turboshaft-typer-unittest.cc".as_ptr(),
                        233,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_le::<32>(
                &raw mut gtest_ar,
                c"nt".as_ptr(),
                c"result".as_ptr(),
                &raw const nt,
                &raw const result,
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/compiler/turboshaft/turboshaft-typer-unittest.cc".as_ptr(),
                        233,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(doubled_in_size(&raw const ot, &raw const result)),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, string);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        string_view::of(c"../../test/unittests/compiler/turboshaft/turboshaft-typer-unittest.cc"),
                        233,
                        string::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"DoubledInSize(ot, result)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
            }
        }
        // set W set
        let ot = WordTyperTestWidenExponentialTestTestBodyClosure_2::<Word32Type>::call::<u32>(
            &raw const set,
            initializer_list::<u32>::of(&[0, 1]),
        );
        let nt = WordTyperTestWidenExponentialTestTestBodyClosure_2::<Word32Type>::call::<u32>(
            &raw const set,
            initializer_list::<u32>::of(&[0, 1, 2]),
        );
        let result = WordOperationTyper::<32>::widen_exponential(
            &raw const ot,
            nt,
            TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone),
        );
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_le::<32>(
                &raw mut gtest_ar,
                c"ot".as_ptr(),
                c"result".as_ptr(),
                &raw const ot,
                &raw const result,
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/compiler/turboshaft/turboshaft-typer-unittest.cc".as_ptr(),
                        235,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_le::<32>(
                &raw mut gtest_ar,
                c"nt".as_ptr(),
                c"result".as_ptr(),
                &raw const nt,
                &raw const result,
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/compiler/turboshaft/turboshaft-typer-unittest.cc".as_ptr(),
                        235,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(doubled_in_size(&raw const ot, &raw const result)),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, string);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        string_view::of(c"../../test/unittests/compiler/turboshaft/turboshaft-typer-unittest.cc"),
                        235,
                        string::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"DoubledInSize(ot, result)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
            }
        }
        let ot = WordTyperTestWidenExponentialTestTestBodyClosure_2::<Word32Type>::call::<u32>(
            &raw const set,
            initializer_list::<u32>::of(&[0, 1]),
        );
        let nt = WordTyperTestWidenExponentialTestTestBodyClosure_2::<Word32Type>::call::<u32>(
            &raw const set,
            initializer_list::<u32>::of(&[0, 1, 2, 3, 4]),
        );
        let result = WordOperationTyper::<32>::widen_exponential(
            &raw const ot,
            nt,
            TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone),
        );
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_le::<32>(
                &raw mut gtest_ar,
                c"ot".as_ptr(),
                c"result".as_ptr(),
                &raw const ot,
                &raw const result,
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/compiler/turboshaft/turboshaft-typer-unittest.cc".as_ptr(),
                        236,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_le::<32>(
                &raw mut gtest_ar,
                c"nt".as_ptr(),
                c"result".as_ptr(),
                &raw const nt,
                &raw const result,
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/compiler/turboshaft/turboshaft-typer-unittest.cc".as_ptr(),
                        236,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(doubled_in_size(&raw const ot, &raw const result)),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, string);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        string_view::of(c"../../test/unittests/compiler/turboshaft/turboshaft-typer-unittest.cc"),
                        236,
                        string::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"DoubledInSize(ot, result)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
            }
        }
        let ot = WordTyperTestWidenExponentialTestTestBodyClosure_2::<Word32Type>::call::<u32>(
            &raw const set,
            initializer_list::of(&[0, max]),
        );
        let nt = WordTyperTestWidenExponentialTestTestBodyClosure_2::<Word32Type>::call::<u32>(
            &raw const set,
            initializer_list::of(&[0, 1, max]),
        );
        let result = WordOperationTyper::<32>::widen_exponential(
            &raw const ot,
            nt,
            TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone),
        );
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_le::<32>(
                &raw mut gtest_ar,
                c"ot".as_ptr(),
                c"result".as_ptr(),
                &raw const ot,
                &raw const result,
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/compiler/turboshaft/turboshaft-typer-unittest.cc".as_ptr(),
                        237,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_le::<32>(
                &raw mut gtest_ar,
                c"nt".as_ptr(),
                c"result".as_ptr(),
                &raw const nt,
                &raw const result,
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/compiler/turboshaft/turboshaft-typer-unittest.cc".as_ptr(),
                        237,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(doubled_in_size(&raw const ot, &raw const result)),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, string);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        string_view::of(c"../../test/unittests/compiler/turboshaft/turboshaft-typer-unittest.cc"),
                        237,
                        string::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"DoubledInSize(ot, result)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
            }
        }
        let ot = WordTyperTestWidenExponentialTestTestBodyClosure_2::<Word32Type>::call::<u32>(
            &raw const set,
            initializer_list::<u32>::of(&[8, u32::MAX - 8]),
        );
        let nt = WordTyperTestWidenExponentialTestTestBodyClosure_2::<Word32Type>::call::<u32>(
            &raw const set,
            initializer_list::<u32>::of(&[7, 8, u32::MAX - 8, u32::MAX - 7]),
        );
        let result = WordOperationTyper::<32>::widen_exponential(
            &raw const ot,
            nt,
            TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone),
        );
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_le::<32>(
                &raw mut gtest_ar,
                c"ot".as_ptr(),
                c"result".as_ptr(),
                &raw const ot,
                &raw const result,
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/compiler/turboshaft/turboshaft-typer-unittest.cc".as_ptr(),
                        238,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_le::<32>(
                &raw mut gtest_ar,
                c"nt".as_ptr(),
                c"result".as_ptr(),
                &raw const nt,
                &raw const result,
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/compiler/turboshaft/turboshaft-typer-unittest.cc".as_ptr(),
                        238,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(doubled_in_size(&raw const ot, &raw const result)),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, string);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        string_view::of(c"../../test/unittests/compiler/turboshaft/turboshaft-typer-unittest.cc"),
                        238,
                        string::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"DoubledInSize(ot, result)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
            }
        }
        let ot = WordTyperTestWidenExponentialTestTestBodyClosure_2::<Word32Type>::call::<u32>(
            &raw const set,
            initializer_list::<u32>::of(&[3, 5, 7, 11]),
        );
        let nt = WordTyperTestWidenExponentialTestTestBodyClosure_2::<Word32Type>::call::<u32>(
            &raw const set,
            initializer_list::<u32>::of(&[2, 3, 5, 7, 11]),
        );
        let result = WordOperationTyper::<32>::widen_exponential(
            &raw const ot,
            nt,
            TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone),
        );
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_le::<32>(
                &raw mut gtest_ar,
                c"ot".as_ptr(),
                c"result".as_ptr(),
                &raw const ot,
                &raw const result,
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/compiler/turboshaft/turboshaft-typer-unittest.cc".as_ptr(),
                        239,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_le::<32>(
                &raw mut gtest_ar,
                c"nt".as_ptr(),
                c"result".as_ptr(),
                &raw const nt,
                &raw const result,
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/compiler/turboshaft/turboshaft-typer-unittest.cc".as_ptr(),
                        239,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(doubled_in_size(&raw const ot, &raw const result)),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, string);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        string_view::of(c"../../test/unittests/compiler/turboshaft/turboshaft-typer-unittest.cc"),
                        239,
                        string::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"DoubledInSize(ot, result)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
            }
        }
        // set W range
        let ot = WordTyperTestWidenExponentialTestTestBodyClosure_2::<Word32Type>::call::<u32>(
            &raw const set,
            initializer_list::<u32>::of(&[3, 5, 7, 11]),
        );
        let nt = WordTyperTestWidenExponentialTestTestBodyClosure::<Word32Type>::call::<u32>(&raw const range, 3, 11);
        let result = WordOperationTyper::<32>::widen_exponential(
            &raw const ot,
            nt,
            TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone),
        );
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_le::<32>(
                &raw mut gtest_ar,
                c"ot".as_ptr(),
                c"result".as_ptr(),
                &raw const ot,
                &raw const result,
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/compiler/turboshaft/turboshaft-typer-unittest.cc".as_ptr(),
                        241,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_le::<32>(
                &raw mut gtest_ar,
                c"nt".as_ptr(),
                c"result".as_ptr(),
                &raw const nt,
                &raw const result,
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/compiler/turboshaft/turboshaft-typer-unittest.cc".as_ptr(),
                        241,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(doubled_in_size(&raw const ot, &raw const result)),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, string);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        string_view::of(c"../../test/unittests/compiler/turboshaft/turboshaft-typer-unittest.cc"),
                        241,
                        string::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"DoubledInSize(ot, result)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
            }
        }
        let ot = WordTyperTestWidenExponentialTestTestBodyClosure_2::<Word32Type>::call::<u32>(
            &raw const set,
            initializer_list::<u32>::of(&[3, 5, 7, 11]),
        );
        let nt = WordTyperTestWidenExponentialTestTestBodyClosure::<Word32Type>::call::<u32>(&raw const range, 0, 11);
        let result = WordOperationTyper::<32>::widen_exponential(
            &raw const ot,
            nt,
            TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone),
        );
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_le::<32>(
                &raw mut gtest_ar,
                c"ot".as_ptr(),
                c"result".as_ptr(),
                &raw const ot,
                &raw const result,
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/compiler/turboshaft/turboshaft-typer-unittest.cc".as_ptr(),
                        242,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_le::<32>(
                &raw mut gtest_ar,
                c"nt".as_ptr(),
                c"result".as_ptr(),
                &raw const nt,
                &raw const result,
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/compiler/turboshaft/turboshaft-typer-unittest.cc".as_ptr(),
                        242,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(doubled_in_size(&raw const ot, &raw const result)),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, string);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        string_view::of(c"../../test/unittests/compiler/turboshaft/turboshaft-typer-unittest.cc"),
                        242,
                        string::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"DoubledInSize(ot, result)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
            }
        }
        let ot = WordTyperTestWidenExponentialTestTestBodyClosure_2::<Word32Type>::call::<u32>(
            &raw const set,
            initializer_list::<u32>::of(&[3, 5, 7, 11]),
        );
        let nt = WordTyperTestWidenExponentialTestTestBodyClosure::<Word32Type>::call::<u32>(&raw const range, 3, 100);
        let result = WordOperationTyper::<32>::widen_exponential(
            &raw const ot,
            nt,
            TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone),
        );
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_le::<32>(
                &raw mut gtest_ar,
                c"ot".as_ptr(),
                c"result".as_ptr(),
                &raw const ot,
                &raw const result,
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/compiler/turboshaft/turboshaft-typer-unittest.cc".as_ptr(),
                        243,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_le::<32>(
                &raw mut gtest_ar,
                c"nt".as_ptr(),
                c"result".as_ptr(),
                &raw const nt,
                &raw const result,
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/compiler/turboshaft/turboshaft-typer-unittest.cc".as_ptr(),
                        243,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(doubled_in_size(&raw const ot, &raw const result)),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, string);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        string_view::of(c"../../test/unittests/compiler/turboshaft/turboshaft-typer-unittest.cc"),
                        243,
                        string::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"DoubledInSize(ot, result)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
            }
        }
        let ot = WordTyperTestWidenExponentialTestTestBodyClosure_2::<Word32Type>::call::<u32>(
            &raw const set,
            initializer_list::<u32>::of(&[3, 5, 7, 11]),
        );
        let nt = WordTyperTestWidenExponentialTestTestBodyClosure::<Word32Type>::call::<u32>(&raw const range, max, 11);
        let result = WordOperationTyper::<32>::widen_exponential(
            &raw const ot,
            nt,
            TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone),
        );
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_le::<32>(
                &raw mut gtest_ar,
                c"ot".as_ptr(),
                c"result".as_ptr(),
                &raw const ot,
                &raw const result,
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/compiler/turboshaft/turboshaft-typer-unittest.cc".as_ptr(),
                        244,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_le::<32>(
                &raw mut gtest_ar,
                c"nt".as_ptr(),
                c"result".as_ptr(),
                &raw const nt,
                &raw const result,
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/compiler/turboshaft/turboshaft-typer-unittest.cc".as_ptr(),
                        244,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(doubled_in_size(&raw const ot, &raw const result)),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, string);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        string_view::of(c"../../test/unittests/compiler/turboshaft/turboshaft-typer-unittest.cc"),
                        244,
                        string::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"DoubledInSize(ot, result)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
            }
        }
        let ot = WordTyperTestWidenExponentialTestTestBodyClosure_2::<Word32Type>::call::<u32>(
            &raw const set,
            initializer_list::<u32>::of(&[3, 5, 7, 11]),
        );
        let nt = WordTyperTestWidenExponentialTestTestBodyClosure::<Word32Type>::call::<u32>(
            &raw const range,
            u32::MAX - 100,
            100,
        );
        let result = WordOperationTyper::<32>::widen_exponential(
            &raw const ot,
            nt,
            TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone),
        );
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_le::<32>(
                &raw mut gtest_ar,
                c"ot".as_ptr(),
                c"result".as_ptr(),
                &raw const ot,
                &raw const result,
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/compiler/turboshaft/turboshaft-typer-unittest.cc".as_ptr(),
                        245,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_le::<32>(
                &raw mut gtest_ar,
                c"nt".as_ptr(),
                c"result".as_ptr(),
                &raw const nt,
                &raw const result,
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/compiler/turboshaft/turboshaft-typer-unittest.cc".as_ptr(),
                        245,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(doubled_in_size(&raw const ot, &raw const result)),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, string);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        string_view::of(c"../../test/unittests/compiler/turboshaft/turboshaft-typer-unittest.cc"),
                        245,
                        string::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"DoubledInSize(ot, result)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
            }
        }
        let ot = WordTyperTestWidenExponentialTestTestBodyClosure_2::<Word32Type>::call::<u32>(
            &raw const set,
            initializer_list::<u32>::of(&[3, 5, 7, 11]),
        );
        let nt = Word32Type::any();
        let result = WordOperationTyper::<32>::widen_exponential(
            &raw const ot,
            nt,
            TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone),
        );
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_le::<32>(
                &raw mut gtest_ar,
                c"ot".as_ptr(),
                c"result".as_ptr(),
                &raw const ot,
                &raw const result,
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/compiler/turboshaft/turboshaft-typer-unittest.cc".as_ptr(),
                        246,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_le::<32>(
                &raw mut gtest_ar,
                c"nt".as_ptr(),
                c"result".as_ptr(),
                &raw const nt,
                &raw const result,
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/compiler/turboshaft/turboshaft-typer-unittest.cc".as_ptr(),
                        246,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(doubled_in_size(&raw const ot, &raw const result)),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, string);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        string_view::of(c"../../test/unittests/compiler/turboshaft/turboshaft-typer-unittest.cc"),
                        246,
                        string::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"DoubledInSize(ot, result)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
            }
        }
        // range W range
        let ot = WordTyperTestWidenExponentialTestTestBodyClosure::<Word32Type>::call::<u32>(&raw const range, 0, 20);
        let nt = WordTyperTestWidenExponentialTestTestBodyClosure::<Word32Type>::call::<u32>(&raw const range, 0, 21);
        let result = WordOperationTyper::<32>::widen_exponential(
            &raw const ot,
            nt,
            TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone),
        );
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_le::<32>(
                &raw mut gtest_ar,
                c"ot".as_ptr(),
                c"result".as_ptr(),
                &raw const ot,
                &raw const result,
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/compiler/turboshaft/turboshaft-typer-unittest.cc".as_ptr(),
                        248,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_le::<32>(
                &raw mut gtest_ar,
                c"nt".as_ptr(),
                c"result".as_ptr(),
                &raw const nt,
                &raw const result,
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/compiler/turboshaft/turboshaft-typer-unittest.cc".as_ptr(),
                        248,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(doubled_in_size(&raw const ot, &raw const result)),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, string);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        string_view::of(c"../../test/unittests/compiler/turboshaft/turboshaft-typer-unittest.cc"),
                        248,
                        string::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"DoubledInSize(ot, result)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
            }
        }
        let ot = WordTyperTestWidenExponentialTestTestBodyClosure::<Word32Type>::call::<u32>(&raw const range, 0, 20);
        let nt = WordTyperTestWidenExponentialTestTestBodyClosure::<Word32Type>::call::<u32>(&raw const range, 0, 220);
        let result = WordOperationTyper::<32>::widen_exponential(
            &raw const ot,
            nt,
            TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone),
        );
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_le::<32>(
                &raw mut gtest_ar,
                c"ot".as_ptr(),
                c"result".as_ptr(),
                &raw const ot,
                &raw const result,
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/compiler/turboshaft/turboshaft-typer-unittest.cc".as_ptr(),
                        249,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_le::<32>(
                &raw mut gtest_ar,
                c"nt".as_ptr(),
                c"result".as_ptr(),
                &raw const nt,
                &raw const result,
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/compiler/turboshaft/turboshaft-typer-unittest.cc".as_ptr(),
                        249,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(doubled_in_size(&raw const ot, &raw const result)),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, string);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        string_view::of(c"../../test/unittests/compiler/turboshaft/turboshaft-typer-unittest.cc"),
                        249,
                        string::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"DoubledInSize(ot, result)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
            }
        }
        let ot = WordTyperTestWidenExponentialTestTestBodyClosure::<Word32Type>::call::<u32>(&raw const range, 0, 20);
        let nt = WordTyperTestWidenExponentialTestTestBodyClosure::<Word32Type>::call::<u32>(&raw const range, max, 20);
        let result = WordOperationTyper::<32>::widen_exponential(
            &raw const ot,
            nt,
            TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone),
        );
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_le::<32>(
                &raw mut gtest_ar,
                c"ot".as_ptr(),
                c"result".as_ptr(),
                &raw const ot,
                &raw const result,
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/compiler/turboshaft/turboshaft-typer-unittest.cc".as_ptr(),
                        250,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_le::<32>(
                &raw mut gtest_ar,
                c"nt".as_ptr(),
                c"result".as_ptr(),
                &raw const nt,
                &raw const result,
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/compiler/turboshaft/turboshaft-typer-unittest.cc".as_ptr(),
                        250,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(doubled_in_size(&raw const ot, &raw const result)),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, string);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        string_view::of(c"../../test/unittests/compiler/turboshaft/turboshaft-typer-unittest.cc"),
                        250,
                        string::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"DoubledInSize(ot, result)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
            }
        }
        let ot = WordTyperTestWidenExponentialTestTestBodyClosure::<Word32Type>::call::<u32>(&raw const range, 0, 20);
        let nt = WordTyperTestWidenExponentialTestTestBodyClosure::<Word32Type>::call::<u32>(
            &raw const range,
            u32::MAX - 200,
            20,
        );
        let result = WordOperationTyper::<32>::widen_exponential(
            &raw const ot,
            nt,
            TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone),
        );
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_le::<32>(
                &raw mut gtest_ar,
                c"ot".as_ptr(),
                c"result".as_ptr(),
                &raw const ot,
                &raw const result,
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/compiler/turboshaft/turboshaft-typer-unittest.cc".as_ptr(),
                        251,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_le::<32>(
                &raw mut gtest_ar,
                c"nt".as_ptr(),
                c"result".as_ptr(),
                &raw const nt,
                &raw const result,
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/compiler/turboshaft/turboshaft-typer-unittest.cc".as_ptr(),
                        251,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(doubled_in_size(&raw const ot, &raw const result)),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, string);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        string_view::of(c"../../test/unittests/compiler/turboshaft/turboshaft-typer-unittest.cc"),
                        251,
                        string::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"DoubledInSize(ot, result)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
            }
        }
        let ot = WordTyperTestWidenExponentialTestTestBodyClosure::<Word32Type>::call::<u32>(&raw const range, 0, 20);
        let nt = Word32Type::any();
        let result = WordOperationTyper::<32>::widen_exponential(
            &raw const ot,
            nt,
            TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone),
        );
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_le::<32>(
                &raw mut gtest_ar,
                c"ot".as_ptr(),
                c"result".as_ptr(),
                &raw const ot,
                &raw const result,
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/compiler/turboshaft/turboshaft-typer-unittest.cc".as_ptr(),
                        252,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_le::<32>(
                &raw mut gtest_ar,
                c"nt".as_ptr(),
                c"result".as_ptr(),
                &raw const nt,
                &raw const result,
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/compiler/turboshaft/turboshaft-typer-unittest.cc".as_ptr(),
                        252,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(doubled_in_size(&raw const ot, &raw const result)),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, string);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        string_view::of(c"../../test/unittests/compiler/turboshaft/turboshaft-typer-unittest.cc"),
                        252,
                        string::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"DoubledInSize(ot, result)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
            }
        }
        let ot = WordTyperTestWidenExponentialTestTestBodyClosure::<Word32Type>::call::<u32>(
            &raw const range,
            u32::MAX - 100,
            u32::MAX - 80,
        );
        let nt = WordTyperTestWidenExponentialTestTestBodyClosure::<Word32Type>::call::<u32>(
            &raw const range,
            u32::MAX - 101,
            u32::MAX - 80,
        );
        let result = WordOperationTyper::<32>::widen_exponential(
            &raw const ot,
            nt,
            TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone),
        );
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_le::<32>(
                &raw mut gtest_ar,
                c"ot".as_ptr(),
                c"result".as_ptr(),
                &raw const ot,
                &raw const result,
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/compiler/turboshaft/turboshaft-typer-unittest.cc".as_ptr(),
                        253,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_le::<32>(
                &raw mut gtest_ar,
                c"nt".as_ptr(),
                c"result".as_ptr(),
                &raw const nt,
                &raw const result,
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/compiler/turboshaft/turboshaft-typer-unittest.cc".as_ptr(),
                        253,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(doubled_in_size(&raw const ot, &raw const result)),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, string);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        string_view::of(c"../../test/unittests/compiler/turboshaft/turboshaft-typer-unittest.cc"),
                        253,
                        string::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"DoubledInSize(ot, result)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
            }
        }
        let ot = WordTyperTestWidenExponentialTestTestBodyClosure::<Word32Type>::call::<u32>(
            &raw const range,
            u32::MAX - 100,
            u32::MAX - 80,
        );
        let nt = WordTyperTestWidenExponentialTestTestBodyClosure::<Word32Type>::call::<u32>(
            &raw const range,
            u32::MAX - 100,
            u32::MAX - 79,
        );
        let result = WordOperationTyper::<32>::widen_exponential(
            &raw const ot,
            nt,
            TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone),
        );
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_le::<32>(
                &raw mut gtest_ar,
                c"ot".as_ptr(),
                c"result".as_ptr(),
                &raw const ot,
                &raw const result,
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/compiler/turboshaft/turboshaft-typer-unittest.cc".as_ptr(),
                        254,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_le::<32>(
                &raw mut gtest_ar,
                c"nt".as_ptr(),
                c"result".as_ptr(),
                &raw const nt,
                &raw const result,
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/compiler/turboshaft/turboshaft-typer-unittest.cc".as_ptr(),
                        254,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(doubled_in_size(&raw const ot, &raw const result)),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, string);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        string_view::of(c"../../test/unittests/compiler/turboshaft/turboshaft-typer-unittest.cc"),
                        254,
                        string::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"DoubledInSize(ot, result)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
            }
        }
        let ot = WordTyperTestWidenExponentialTestTestBodyClosure::<Word32Type>::call::<u32>(
            &raw const range,
            u32::MAX - 100,
            u32::MAX - 80,
        );
        let nt = WordTyperTestWidenExponentialTestTestBodyClosure::<Word32Type>::call::<u32>(
            &raw const range,
            u32::MAX - 101,
            u32::MAX - 79,
        );
        let result = WordOperationTyper::<32>::widen_exponential(
            &raw const ot,
            nt,
            TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone),
        );
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_le::<32>(
                &raw mut gtest_ar,
                c"ot".as_ptr(),
                c"result".as_ptr(),
                &raw const ot,
                &raw const result,
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/compiler/turboshaft/turboshaft-typer-unittest.cc".as_ptr(),
                        255,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_le::<32>(
                &raw mut gtest_ar,
                c"nt".as_ptr(),
                c"result".as_ptr(),
                &raw const nt,
                &raw const result,
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/compiler/turboshaft/turboshaft-typer-unittest.cc".as_ptr(),
                        255,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(doubled_in_size(&raw const ot, &raw const result)),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, string);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        string_view::of(c"../../test/unittests/compiler/turboshaft/turboshaft-typer-unittest.cc"),
                        255,
                        string::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"DoubledInSize(ot, result)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
            }
        }
        let ot = WordTyperTestWidenExponentialTestTestBodyClosure::<Word32Type>::call::<u32>(
            &raw const range,
            u32::MAX - 100,
            u32::MAX - 80,
        );
        let nt = WordTyperTestWidenExponentialTestTestBodyClosure::<Word32Type>::call::<u32>(
            &raw const range,
            u32::MAX - 200,
            20,
        );
        let result = WordOperationTyper::<32>::widen_exponential(
            &raw const ot,
            nt,
            TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone),
        );
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_le::<32>(
                &raw mut gtest_ar,
                c"ot".as_ptr(),
                c"result".as_ptr(),
                &raw const ot,
                &raw const result,
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/compiler/turboshaft/turboshaft-typer-unittest.cc".as_ptr(),
                        256,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_le::<32>(
                &raw mut gtest_ar,
                c"nt".as_ptr(),
                c"result".as_ptr(),
                &raw const nt,
                &raw const result,
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/compiler/turboshaft/turboshaft-typer-unittest.cc".as_ptr(),
                        256,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(doubled_in_size(&raw const ot, &raw const result)),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, string);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        string_view::of(c"../../test/unittests/compiler/turboshaft/turboshaft-typer-unittest.cc"),
                        256,
                        string::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"DoubledInSize(ot, result)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
            }
        }
        let ot = WordTyperTestWidenExponentialTestTestBodyClosure::<Word32Type>::call::<u32>(
            &raw const range,
            u32::MAX - 100,
            u32::MAX - 80,
        );
        let nt = Word32Type::any();
        let result = WordOperationTyper::<32>::widen_exponential(
            &raw const ot,
            nt,
            TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone),
        );
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_le::<32>(
                &raw mut gtest_ar,
                c"ot".as_ptr(),
                c"result".as_ptr(),
                &raw const ot,
                &raw const result,
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/compiler/turboshaft/turboshaft-typer-unittest.cc".as_ptr(),
                        257,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_le::<32>(
                &raw mut gtest_ar,
                c"nt".as_ptr(),
                c"result".as_ptr(),
                &raw const nt,
                &raw const result,
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/compiler/turboshaft/turboshaft-typer-unittest.cc".as_ptr(),
                        257,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(doubled_in_size(&raw const ot, &raw const result)),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, string);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        string_view::of(c"../../test/unittests/compiler/turboshaft/turboshaft-typer-unittest.cc"),
                        257,
                        string::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"DoubledInSize(ot, result)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
            }
        }
        let ot = WordTyperTestWidenExponentialTestTestBodyClosure::<Word32Type>::call::<u32>(
            &raw const range,
            u32::MAX - 20,
            0,
        );
        let nt = WordTyperTestWidenExponentialTestTestBodyClosure::<Word32Type>::call::<u32>(
            &raw const range,
            u32::MAX - 20,
            1,
        );
        let result = WordOperationTyper::<32>::widen_exponential(
            &raw const ot,
            nt,
            TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone),
        );
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_le::<32>(
                &raw mut gtest_ar,
                c"ot".as_ptr(),
                c"result".as_ptr(),
                &raw const ot,
                &raw const result,
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/compiler/turboshaft/turboshaft-typer-unittest.cc".as_ptr(),
                        258,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_le::<32>(
                &raw mut gtest_ar,
                c"nt".as_ptr(),
                c"result".as_ptr(),
                &raw const nt,
                &raw const result,
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/compiler/turboshaft/turboshaft-typer-unittest.cc".as_ptr(),
                        258,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(doubled_in_size(&raw const ot, &raw const result)),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, string);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        string_view::of(c"../../test/unittests/compiler/turboshaft/turboshaft-typer-unittest.cc"),
                        258,
                        string::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"DoubledInSize(ot, result)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
            }
        }
        let ot = WordTyperTestWidenExponentialTestTestBodyClosure::<Word32Type>::call::<u32>(
            &raw const range,
            u32::MAX - 20,
            20,
        );
        let nt = WordTyperTestWidenExponentialTestTestBodyClosure::<Word32Type>::call::<u32>(
            &raw const range,
            u32::MAX - 20,
            21,
        );
        let result = WordOperationTyper::<32>::widen_exponential(
            &raw const ot,
            nt,
            TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone),
        );
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_le::<32>(
                &raw mut gtest_ar,
                c"ot".as_ptr(),
                c"result".as_ptr(),
                &raw const ot,
                &raw const result,
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/compiler/turboshaft/turboshaft-typer-unittest.cc".as_ptr(),
                        259,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_le::<32>(
                &raw mut gtest_ar,
                c"nt".as_ptr(),
                c"result".as_ptr(),
                &raw const nt,
                &raw const result,
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/compiler/turboshaft/turboshaft-typer-unittest.cc".as_ptr(),
                        259,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(doubled_in_size(&raw const ot, &raw const result)),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, string);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        string_view::of(c"../../test/unittests/compiler/turboshaft/turboshaft-typer-unittest.cc"),
                        259,
                        string::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"DoubledInSize(ot, result)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
            }
        }
        let ot = WordTyperTestWidenExponentialTestTestBodyClosure::<Word32Type>::call::<u32>(
            &raw const range,
            u32::MAX - 20,
            20,
        );
        let nt = WordTyperTestWidenExponentialTestTestBodyClosure::<Word32Type>::call::<u32>(
            &raw const range,
            u32::MAX - 21,
            20,
        );
        let result = WordOperationTyper::<32>::widen_exponential(
            &raw const ot,
            nt,
            TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone),
        );
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_le::<32>(
                &raw mut gtest_ar,
                c"ot".as_ptr(),
                c"result".as_ptr(),
                &raw const ot,
                &raw const result,
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/compiler/turboshaft/turboshaft-typer-unittest.cc".as_ptr(),
                        260,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_le::<32>(
                &raw mut gtest_ar,
                c"nt".as_ptr(),
                c"result".as_ptr(),
                &raw const nt,
                &raw const result,
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/compiler/turboshaft/turboshaft-typer-unittest.cc".as_ptr(),
                        260,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(doubled_in_size(&raw const ot, &raw const result)),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, string);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        string_view::of(c"../../test/unittests/compiler/turboshaft/turboshaft-typer-unittest.cc"),
                        260,
                        string::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"DoubledInSize(ot, result)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
            }
        }
        let ot = WordTyperTestWidenExponentialTestTestBodyClosure::<Word32Type>::call::<u32>(
            &raw const range,
            u32::MAX - 20,
            20,
        );
        let nt = WordTyperTestWidenExponentialTestTestBodyClosure::<Word32Type>::call::<u32>(
            &raw const range,
            u32::MAX - 21,
            21,
        );
        let result = WordOperationTyper::<32>::widen_exponential(
            &raw const ot,
            nt,
            TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone),
        );
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_le::<32>(
                &raw mut gtest_ar,
                c"ot".as_ptr(),
                c"result".as_ptr(),
                &raw const ot,
                &raw const result,
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/compiler/turboshaft/turboshaft-typer-unittest.cc".as_ptr(),
                        261,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_le::<32>(
                &raw mut gtest_ar,
                c"nt".as_ptr(),
                c"result".as_ptr(),
                &raw const nt,
                &raw const result,
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/compiler/turboshaft/turboshaft-typer-unittest.cc".as_ptr(),
                        261,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(doubled_in_size(&raw const ot, &raw const result)),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, string);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        string_view::of(c"../../test/unittests/compiler/turboshaft/turboshaft-typer-unittest.cc"),
                        261,
                        string::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"DoubledInSize(ot, result)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
            }
        }
        let ot = WordTyperTestWidenExponentialTestTestBodyClosure::<Word32Type>::call::<u32>(
            &raw const range,
            u32::MAX - 20,
            20,
        );
        let nt = WordTyperTestWidenExponentialTestTestBodyClosure::<Word32Type>::call::<u32>(
            &raw const range,
            u32::MAX - 2000,
            2000,
        );
        let result = WordOperationTyper::<32>::widen_exponential(
            &raw const ot,
            nt,
            TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone),
        );
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_le::<32>(
                &raw mut gtest_ar,
                c"ot".as_ptr(),
                c"result".as_ptr(),
                &raw const ot,
                &raw const result,
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/compiler/turboshaft/turboshaft-typer-unittest.cc".as_ptr(),
                        262,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_le::<32>(
                &raw mut gtest_ar,
                c"nt".as_ptr(),
                c"result".as_ptr(),
                &raw const nt,
                &raw const result,
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/compiler/turboshaft/turboshaft-typer-unittest.cc".as_ptr(),
                        262,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(doubled_in_size(&raw const ot, &raw const result)),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, string);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        string_view::of(c"../../test/unittests/compiler/turboshaft/turboshaft-typer-unittest.cc"),
                        262,
                        string::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"DoubledInSize(ot, result)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
            }
        }
        let ot = WordTyperTestWidenExponentialTestTestBodyClosure::<Word32Type>::call::<u32>(
            &raw const range,
            u32::MAX - 20,
            20,
        );
        let nt = Word32Type::any();
        let result = WordOperationTyper::<32>::widen_exponential(
            &raw const ot,
            nt,
            TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone),
        );
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_le::<32>(
                &raw mut gtest_ar,
                c"ot".as_ptr(),
                c"result".as_ptr(),
                &raw const ot,
                &raw const result,
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/compiler/turboshaft/turboshaft-typer-unittest.cc".as_ptr(),
                        263,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_le::<32>(
                &raw mut gtest_ar,
                c"nt".as_ptr(),
                c"result".as_ptr(),
                &raw const nt,
                &raw const result,
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/compiler/turboshaft/turboshaft-typer-unittest.cc".as_ptr(),
                        263,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(doubled_in_size(&raw const ot, &raw const result)),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, string);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        string_view::of(c"../../test/unittests/compiler/turboshaft/turboshaft-typer-unittest.cc"),
                        263,
                        string::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"DoubledInSize(ot, result)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
            }
        }
    }

    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WordTyperTest::<Word32Type>::construct(this as *mut WordTyperTest<Word32Type>);
        *(this as *mut *const rt::Table) = rt::table!(WORD_TYPER_TEST_WIDEN_EXPONENTIAL_TEST_WORD32_TYPE_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WordTyperTest::<Word32Type>::destroy(this as *mut WordTyperTest<Word32Type>);
    }
}

impl WordTyperTestWidenExponentialTest<Word64Type> {
    pub unsafe fn test_body(this: *mut Self) {
        let max: usize = usize::MAX;
        let mut constant = WordTyperTestWidenExponentialTestTestBodyClosure_3::<Word64Type> {
            _empty: 0,
            _of: std::marker::PhantomData,
        };
        let mut set = WordTyperTestWidenExponentialTestTestBodyClosure_2::<Word64Type> {
            this_: this,
            _of: std::marker::PhantomData,
        };
        let mut range = WordTyperTestWidenExponentialTestTestBodyClosure::<Word64Type> {
            this_: this,
            _of: std::marker::PhantomData,
        };
        {
            let unused_tmp_array_for_use_macro: [Use; 4] = [
                Use::new::<Slices<Word64Type>>(
                    &mut rt::scoped(Slices::<Word64Type>::new(initializer_list::<Word64Type>::new())).0,
                ),
                Use::new::<WordTyperTestWidenExponentialTestTestBodyClosure_3<Word64Type>>(&raw mut constant),
                Use::new::<WordTyperTestWidenExponentialTestTestBodyClosure_2<Word64Type>>(&raw mut set),
                Use::new::<WordTyperTestWidenExponentialTestTestBodyClosure<Word64Type>>(&raw mut range),
            ];
        }
        let size_of_ = move |type_: *const Word64Type| -> usize {
            if Word64Type::is_set(type_) {
                return Word64Type::set_size(type_) as usize;
            }
            if Word64Type::is_wrapping(type_) {
                return Word64Type::range_to(type_).wrapping_add(max - Word64Type::range_from(type_)).wrapping_add(2);
            }
            Word64Type::range_to(type_).wrapping_sub(Word64Type::range_from(type_)).wrapping_add(1)
        };
        let doubled_in_size = move |old_type: *const Word64Type, new_type: *const Word64Type| -> bool {
            // If the `new_type` is any, we accept it.
            if Word64Type::is_any(new_type) {
                return true;
            }
            size_of_(old_type) <= 2usize.wrapping_mul(size_of_(new_type))
        };
        // c W set
        let ot =
            WordTyperTestWidenExponentialTestTestBodyClosure_3::<Word64Type>::call::<usize>(&raw const constant, 0);
        let nt = WordTyperTestWidenExponentialTestTestBodyClosure_2::<Word64Type>::call::<usize>(
            &raw const set,
            initializer_list::<usize>::of(&[0, 1]),
        );
        let result = WordOperationTyper::<64>::widen_exponential(
            &raw const ot,
            nt,
            TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone),
        );
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_le::<64>(
                &raw mut gtest_ar,
                c"ot".as_ptr(),
                c"result".as_ptr(),
                &raw const ot,
                &raw const result,
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/compiler/turboshaft/turboshaft-typer-unittest.cc".as_ptr(),
                        221,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_le::<64>(
                &raw mut gtest_ar,
                c"nt".as_ptr(),
                c"result".as_ptr(),
                &raw const nt,
                &raw const result,
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/compiler/turboshaft/turboshaft-typer-unittest.cc".as_ptr(),
                        221,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(doubled_in_size(&raw const ot, &raw const result)),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, string);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        string_view::of(c"../../test/unittests/compiler/turboshaft/turboshaft-typer-unittest.cc"),
                        221,
                        string::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"DoubledInSize(ot, result)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
            }
        }
        let ot =
            WordTyperTestWidenExponentialTestTestBodyClosure_3::<Word64Type>::call::<usize>(&raw const constant, 0);
        let nt = WordTyperTestWidenExponentialTestTestBodyClosure_2::<Word64Type>::call::<usize>(
            &raw const set,
            initializer_list::<usize>::of(&[0, 3]),
        );
        let result = WordOperationTyper::<64>::widen_exponential(
            &raw const ot,
            nt,
            TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone),
        );
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_le::<64>(
                &raw mut gtest_ar,
                c"ot".as_ptr(),
                c"result".as_ptr(),
                &raw const ot,
                &raw const result,
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/compiler/turboshaft/turboshaft-typer-unittest.cc".as_ptr(),
                        222,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_le::<64>(
                &raw mut gtest_ar,
                c"nt".as_ptr(),
                c"result".as_ptr(),
                &raw const nt,
                &raw const result,
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/compiler/turboshaft/turboshaft-typer-unittest.cc".as_ptr(),
                        222,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(doubled_in_size(&raw const ot, &raw const result)),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, string);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        string_view::of(c"../../test/unittests/compiler/turboshaft/turboshaft-typer-unittest.cc"),
                        222,
                        string::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"DoubledInSize(ot, result)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
            }
        }
        let ot =
            WordTyperTestWidenExponentialTestTestBodyClosure_3::<Word64Type>::call::<usize>(&raw const constant, 0);
        let nt = WordTyperTestWidenExponentialTestTestBodyClosure_2::<Word64Type>::call::<usize>(
            &raw const set,
            initializer_list::of(&[0, 1, max]),
        );
        let result = WordOperationTyper::<64>::widen_exponential(
            &raw const ot,
            nt,
            TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone),
        );
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_le::<64>(
                &raw mut gtest_ar,
                c"ot".as_ptr(),
                c"result".as_ptr(),
                &raw const ot,
                &raw const result,
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/compiler/turboshaft/turboshaft-typer-unittest.cc".as_ptr(),
                        223,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_le::<64>(
                &raw mut gtest_ar,
                c"nt".as_ptr(),
                c"result".as_ptr(),
                &raw const nt,
                &raw const result,
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/compiler/turboshaft/turboshaft-typer-unittest.cc".as_ptr(),
                        223,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(doubled_in_size(&raw const ot, &raw const result)),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, string);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        string_view::of(c"../../test/unittests/compiler/turboshaft/turboshaft-typer-unittest.cc"),
                        223,
                        string::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"DoubledInSize(ot, result)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
            }
        }
        let ot =
            WordTyperTestWidenExponentialTestTestBodyClosure_3::<Word64Type>::call::<usize>(&raw const constant, 0);
        let nt = WordTyperTestWidenExponentialTestTestBodyClosure_2::<Word64Type>::call::<usize>(
            &raw const set,
            initializer_list::of(&[0, 1, 2, usize::MAX - 2, usize::MAX - 1, max]),
        );
        let result = WordOperationTyper::<64>::widen_exponential(
            &raw const ot,
            nt,
            TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone),
        );
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_le::<64>(
                &raw mut gtest_ar,
                c"ot".as_ptr(),
                c"result".as_ptr(),
                &raw const ot,
                &raw const result,
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/compiler/turboshaft/turboshaft-typer-unittest.cc".as_ptr(),
                        224,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_le::<64>(
                &raw mut gtest_ar,
                c"nt".as_ptr(),
                c"result".as_ptr(),
                &raw const nt,
                &raw const result,
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/compiler/turboshaft/turboshaft-typer-unittest.cc".as_ptr(),
                        224,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(doubled_in_size(&raw const ot, &raw const result)),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, string);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        string_view::of(c"../../test/unittests/compiler/turboshaft/turboshaft-typer-unittest.cc"),
                        224,
                        string::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"DoubledInSize(ot, result)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
            }
        }
        let ot =
            WordTyperTestWidenExponentialTestTestBodyClosure_3::<Word64Type>::call::<usize>(&raw const constant, max);
        let nt = WordTyperTestWidenExponentialTestTestBodyClosure_2::<Word64Type>::call::<usize>(
            &raw const set,
            initializer_list::of(&[0, 1, 2, usize::MAX - 2, max]),
        );
        let result = WordOperationTyper::<64>::widen_exponential(
            &raw const ot,
            nt,
            TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone),
        );
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_le::<64>(
                &raw mut gtest_ar,
                c"ot".as_ptr(),
                c"result".as_ptr(),
                &raw const ot,
                &raw const result,
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/compiler/turboshaft/turboshaft-typer-unittest.cc".as_ptr(),
                        225,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_le::<64>(
                &raw mut gtest_ar,
                c"nt".as_ptr(),
                c"result".as_ptr(),
                &raw const nt,
                &raw const result,
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/compiler/turboshaft/turboshaft-typer-unittest.cc".as_ptr(),
                        225,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(doubled_in_size(&raw const ot, &raw const result)),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, string);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        string_view::of(c"../../test/unittests/compiler/turboshaft/turboshaft-typer-unittest.cc"),
                        225,
                        string::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"DoubledInSize(ot, result)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
            }
        }
        // c W range
        let ot =
            WordTyperTestWidenExponentialTestTestBodyClosure_3::<Word64Type>::call::<usize>(&raw const constant, 0);
        let nt =
            WordTyperTestWidenExponentialTestTestBodyClosure::<Word64Type>::call::<usize>(&raw const range, 0, 100);
        let result = WordOperationTyper::<64>::widen_exponential(
            &raw const ot,
            nt,
            TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone),
        );
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_le::<64>(
                &raw mut gtest_ar,
                c"ot".as_ptr(),
                c"result".as_ptr(),
                &raw const ot,
                &raw const result,
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/compiler/turboshaft/turboshaft-typer-unittest.cc".as_ptr(),
                        227,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_le::<64>(
                &raw mut gtest_ar,
                c"nt".as_ptr(),
                c"result".as_ptr(),
                &raw const nt,
                &raw const result,
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/compiler/turboshaft/turboshaft-typer-unittest.cc".as_ptr(),
                        227,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(doubled_in_size(&raw const ot, &raw const result)),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, string);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        string_view::of(c"../../test/unittests/compiler/turboshaft/turboshaft-typer-unittest.cc"),
                        227,
                        string::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"DoubledInSize(ot, result)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
            }
        }
        let ot =
            WordTyperTestWidenExponentialTestTestBodyClosure_3::<Word64Type>::call::<usize>(&raw const constant, 100);
        let nt =
            WordTyperTestWidenExponentialTestTestBodyClosure::<Word64Type>::call::<usize>(&raw const range, 50, 100);
        let result = WordOperationTyper::<64>::widen_exponential(
            &raw const ot,
            nt,
            TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone),
        );
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_le::<64>(
                &raw mut gtest_ar,
                c"ot".as_ptr(),
                c"result".as_ptr(),
                &raw const ot,
                &raw const result,
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/compiler/turboshaft/turboshaft-typer-unittest.cc".as_ptr(),
                        228,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_le::<64>(
                &raw mut gtest_ar,
                c"nt".as_ptr(),
                c"result".as_ptr(),
                &raw const nt,
                &raw const result,
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/compiler/turboshaft/turboshaft-typer-unittest.cc".as_ptr(),
                        228,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(doubled_in_size(&raw const ot, &raw const result)),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, string);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        string_view::of(c"../../test/unittests/compiler/turboshaft/turboshaft-typer-unittest.cc"),
                        228,
                        string::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"DoubledInSize(ot, result)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
            }
        }
        let ot =
            WordTyperTestWidenExponentialTestTestBodyClosure_3::<Word64Type>::call::<usize>(&raw const constant, 100);
        let nt =
            WordTyperTestWidenExponentialTestTestBodyClosure::<Word64Type>::call::<usize>(&raw const range, 50, 150);
        let result = WordOperationTyper::<64>::widen_exponential(
            &raw const ot,
            nt,
            TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone),
        );
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_le::<64>(
                &raw mut gtest_ar,
                c"ot".as_ptr(),
                c"result".as_ptr(),
                &raw const ot,
                &raw const result,
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/compiler/turboshaft/turboshaft-typer-unittest.cc".as_ptr(),
                        229,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_le::<64>(
                &raw mut gtest_ar,
                c"nt".as_ptr(),
                c"result".as_ptr(),
                &raw const nt,
                &raw const result,
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/compiler/turboshaft/turboshaft-typer-unittest.cc".as_ptr(),
                        229,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(doubled_in_size(&raw const ot, &raw const result)),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, string);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        string_view::of(c"../../test/unittests/compiler/turboshaft/turboshaft-typer-unittest.cc"),
                        229,
                        string::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"DoubledInSize(ot, result)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
            }
        }
        let ot =
            WordTyperTestWidenExponentialTestTestBodyClosure_3::<Word64Type>::call::<usize>(&raw const constant, 0);
        let nt = WordTyperTestWidenExponentialTestTestBodyClosure::<Word64Type>::call::<usize>(
            &raw const range,
            usize::MAX - 10,
            0,
        );
        let result = WordOperationTyper::<64>::widen_exponential(
            &raw const ot,
            nt,
            TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone),
        );
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_le::<64>(
                &raw mut gtest_ar,
                c"ot".as_ptr(),
                c"result".as_ptr(),
                &raw const ot,
                &raw const result,
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/compiler/turboshaft/turboshaft-typer-unittest.cc".as_ptr(),
                        230,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_le::<64>(
                &raw mut gtest_ar,
                c"nt".as_ptr(),
                c"result".as_ptr(),
                &raw const nt,
                &raw const result,
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/compiler/turboshaft/turboshaft-typer-unittest.cc".as_ptr(),
                        230,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(doubled_in_size(&raw const ot, &raw const result)),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, string);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        string_view::of(c"../../test/unittests/compiler/turboshaft/turboshaft-typer-unittest.cc"),
                        230,
                        string::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"DoubledInSize(ot, result)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
            }
        }
        let ot =
            WordTyperTestWidenExponentialTestTestBodyClosure_3::<Word64Type>::call::<usize>(&raw const constant, 0);
        let nt = WordTyperTestWidenExponentialTestTestBodyClosure::<Word64Type>::call::<usize>(
            &raw const range,
            usize::MAX - 10,
            10,
        );
        let result = WordOperationTyper::<64>::widen_exponential(
            &raw const ot,
            nt,
            TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone),
        );
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_le::<64>(
                &raw mut gtest_ar,
                c"ot".as_ptr(),
                c"result".as_ptr(),
                &raw const ot,
                &raw const result,
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/compiler/turboshaft/turboshaft-typer-unittest.cc".as_ptr(),
                        231,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_le::<64>(
                &raw mut gtest_ar,
                c"nt".as_ptr(),
                c"result".as_ptr(),
                &raw const nt,
                &raw const result,
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/compiler/turboshaft/turboshaft-typer-unittest.cc".as_ptr(),
                        231,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(doubled_in_size(&raw const ot, &raw const result)),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, string);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        string_view::of(c"../../test/unittests/compiler/turboshaft/turboshaft-typer-unittest.cc"),
                        231,
                        string::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"DoubledInSize(ot, result)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
            }
        }
        let ot =
            WordTyperTestWidenExponentialTestTestBodyClosure_3::<Word64Type>::call::<usize>(&raw const constant, 50);
        let nt = WordTyperTestWidenExponentialTestTestBodyClosure::<Word64Type>::call::<usize>(
            &raw const range,
            usize::MAX - 10000,
            100,
        );
        let result = WordOperationTyper::<64>::widen_exponential(
            &raw const ot,
            nt,
            TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone),
        );
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_le::<64>(
                &raw mut gtest_ar,
                c"ot".as_ptr(),
                c"result".as_ptr(),
                &raw const ot,
                &raw const result,
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/compiler/turboshaft/turboshaft-typer-unittest.cc".as_ptr(),
                        232,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_le::<64>(
                &raw mut gtest_ar,
                c"nt".as_ptr(),
                c"result".as_ptr(),
                &raw const nt,
                &raw const result,
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/compiler/turboshaft/turboshaft-typer-unittest.cc".as_ptr(),
                        232,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(doubled_in_size(&raw const ot, &raw const result)),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, string);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        string_view::of(c"../../test/unittests/compiler/turboshaft/turboshaft-typer-unittest.cc"),
                        232,
                        string::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"DoubledInSize(ot, result)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
            }
        }
        let ot =
            WordTyperTestWidenExponentialTestTestBodyClosure_3::<Word64Type>::call::<usize>(&raw const constant, max);
        let nt = Word64Type::any();
        let result = WordOperationTyper::<64>::widen_exponential(
            &raw const ot,
            nt,
            TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone),
        );
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_le::<64>(
                &raw mut gtest_ar,
                c"ot".as_ptr(),
                c"result".as_ptr(),
                &raw const ot,
                &raw const result,
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/compiler/turboshaft/turboshaft-typer-unittest.cc".as_ptr(),
                        233,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_le::<64>(
                &raw mut gtest_ar,
                c"nt".as_ptr(),
                c"result".as_ptr(),
                &raw const nt,
                &raw const result,
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/compiler/turboshaft/turboshaft-typer-unittest.cc".as_ptr(),
                        233,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(doubled_in_size(&raw const ot, &raw const result)),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, string);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        string_view::of(c"../../test/unittests/compiler/turboshaft/turboshaft-typer-unittest.cc"),
                        233,
                        string::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"DoubledInSize(ot, result)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
            }
        }
        // set W set
        let ot = WordTyperTestWidenExponentialTestTestBodyClosure_2::<Word64Type>::call::<usize>(
            &raw const set,
            initializer_list::<usize>::of(&[0, 1]),
        );
        let nt = WordTyperTestWidenExponentialTestTestBodyClosure_2::<Word64Type>::call::<usize>(
            &raw const set,
            initializer_list::<usize>::of(&[0, 1, 2]),
        );
        let result = WordOperationTyper::<64>::widen_exponential(
            &raw const ot,
            nt,
            TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone),
        );
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_le::<64>(
                &raw mut gtest_ar,
                c"ot".as_ptr(),
                c"result".as_ptr(),
                &raw const ot,
                &raw const result,
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/compiler/turboshaft/turboshaft-typer-unittest.cc".as_ptr(),
                        235,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_le::<64>(
                &raw mut gtest_ar,
                c"nt".as_ptr(),
                c"result".as_ptr(),
                &raw const nt,
                &raw const result,
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/compiler/turboshaft/turboshaft-typer-unittest.cc".as_ptr(),
                        235,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(doubled_in_size(&raw const ot, &raw const result)),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, string);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        string_view::of(c"../../test/unittests/compiler/turboshaft/turboshaft-typer-unittest.cc"),
                        235,
                        string::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"DoubledInSize(ot, result)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
            }
        }
        let ot = WordTyperTestWidenExponentialTestTestBodyClosure_2::<Word64Type>::call::<usize>(
            &raw const set,
            initializer_list::<usize>::of(&[0, 1]),
        );
        let nt = WordTyperTestWidenExponentialTestTestBodyClosure_2::<Word64Type>::call::<usize>(
            &raw const set,
            initializer_list::<usize>::of(&[0, 1, 2, 3, 4]),
        );
        let result = WordOperationTyper::<64>::widen_exponential(
            &raw const ot,
            nt,
            TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone),
        );
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_le::<64>(
                &raw mut gtest_ar,
                c"ot".as_ptr(),
                c"result".as_ptr(),
                &raw const ot,
                &raw const result,
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/compiler/turboshaft/turboshaft-typer-unittest.cc".as_ptr(),
                        236,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_le::<64>(
                &raw mut gtest_ar,
                c"nt".as_ptr(),
                c"result".as_ptr(),
                &raw const nt,
                &raw const result,
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/compiler/turboshaft/turboshaft-typer-unittest.cc".as_ptr(),
                        236,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(doubled_in_size(&raw const ot, &raw const result)),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, string);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        string_view::of(c"../../test/unittests/compiler/turboshaft/turboshaft-typer-unittest.cc"),
                        236,
                        string::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"DoubledInSize(ot, result)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
            }
        }
        let ot = WordTyperTestWidenExponentialTestTestBodyClosure_2::<Word64Type>::call::<usize>(
            &raw const set,
            initializer_list::of(&[0, max]),
        );
        let nt = WordTyperTestWidenExponentialTestTestBodyClosure_2::<Word64Type>::call::<usize>(
            &raw const set,
            initializer_list::of(&[0, 1, max]),
        );
        let result = WordOperationTyper::<64>::widen_exponential(
            &raw const ot,
            nt,
            TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone),
        );
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_le::<64>(
                &raw mut gtest_ar,
                c"ot".as_ptr(),
                c"result".as_ptr(),
                &raw const ot,
                &raw const result,
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/compiler/turboshaft/turboshaft-typer-unittest.cc".as_ptr(),
                        237,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_le::<64>(
                &raw mut gtest_ar,
                c"nt".as_ptr(),
                c"result".as_ptr(),
                &raw const nt,
                &raw const result,
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/compiler/turboshaft/turboshaft-typer-unittest.cc".as_ptr(),
                        237,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(doubled_in_size(&raw const ot, &raw const result)),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, string);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        string_view::of(c"../../test/unittests/compiler/turboshaft/turboshaft-typer-unittest.cc"),
                        237,
                        string::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"DoubledInSize(ot, result)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
            }
        }
        let ot = WordTyperTestWidenExponentialTestTestBodyClosure_2::<Word64Type>::call::<usize>(
            &raw const set,
            initializer_list::<usize>::of(&[8, usize::MAX - 8]),
        );
        let nt = WordTyperTestWidenExponentialTestTestBodyClosure_2::<Word64Type>::call::<usize>(
            &raw const set,
            initializer_list::<usize>::of(&[7, 8, usize::MAX - 8, usize::MAX - 7]),
        );
        let result = WordOperationTyper::<64>::widen_exponential(
            &raw const ot,
            nt,
            TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone),
        );
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_le::<64>(
                &raw mut gtest_ar,
                c"ot".as_ptr(),
                c"result".as_ptr(),
                &raw const ot,
                &raw const result,
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/compiler/turboshaft/turboshaft-typer-unittest.cc".as_ptr(),
                        238,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_le::<64>(
                &raw mut gtest_ar,
                c"nt".as_ptr(),
                c"result".as_ptr(),
                &raw const nt,
                &raw const result,
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/compiler/turboshaft/turboshaft-typer-unittest.cc".as_ptr(),
                        238,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(doubled_in_size(&raw const ot, &raw const result)),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, string);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        string_view::of(c"../../test/unittests/compiler/turboshaft/turboshaft-typer-unittest.cc"),
                        238,
                        string::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"DoubledInSize(ot, result)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
            }
        }
        let ot = WordTyperTestWidenExponentialTestTestBodyClosure_2::<Word64Type>::call::<usize>(
            &raw const set,
            initializer_list::<usize>::of(&[3, 5, 7, 11]),
        );
        let nt = WordTyperTestWidenExponentialTestTestBodyClosure_2::<Word64Type>::call::<usize>(
            &raw const set,
            initializer_list::<usize>::of(&[2, 3, 5, 7, 11]),
        );
        let result = WordOperationTyper::<64>::widen_exponential(
            &raw const ot,
            nt,
            TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone),
        );
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_le::<64>(
                &raw mut gtest_ar,
                c"ot".as_ptr(),
                c"result".as_ptr(),
                &raw const ot,
                &raw const result,
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/compiler/turboshaft/turboshaft-typer-unittest.cc".as_ptr(),
                        239,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_le::<64>(
                &raw mut gtest_ar,
                c"nt".as_ptr(),
                c"result".as_ptr(),
                &raw const nt,
                &raw const result,
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/compiler/turboshaft/turboshaft-typer-unittest.cc".as_ptr(),
                        239,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(doubled_in_size(&raw const ot, &raw const result)),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, string);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        string_view::of(c"../../test/unittests/compiler/turboshaft/turboshaft-typer-unittest.cc"),
                        239,
                        string::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"DoubledInSize(ot, result)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
            }
        }
        // set W range
        let ot = WordTyperTestWidenExponentialTestTestBodyClosure_2::<Word64Type>::call::<usize>(
            &raw const set,
            initializer_list::<usize>::of(&[3, 5, 7, 11]),
        );
        let nt = WordTyperTestWidenExponentialTestTestBodyClosure::<Word64Type>::call::<usize>(&raw const range, 3, 11);
        let result = WordOperationTyper::<64>::widen_exponential(
            &raw const ot,
            nt,
            TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone),
        );
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_le::<64>(
                &raw mut gtest_ar,
                c"ot".as_ptr(),
                c"result".as_ptr(),
                &raw const ot,
                &raw const result,
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/compiler/turboshaft/turboshaft-typer-unittest.cc".as_ptr(),
                        241,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_le::<64>(
                &raw mut gtest_ar,
                c"nt".as_ptr(),
                c"result".as_ptr(),
                &raw const nt,
                &raw const result,
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/compiler/turboshaft/turboshaft-typer-unittest.cc".as_ptr(),
                        241,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(doubled_in_size(&raw const ot, &raw const result)),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, string);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        string_view::of(c"../../test/unittests/compiler/turboshaft/turboshaft-typer-unittest.cc"),
                        241,
                        string::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"DoubledInSize(ot, result)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
            }
        }
        let ot = WordTyperTestWidenExponentialTestTestBodyClosure_2::<Word64Type>::call::<usize>(
            &raw const set,
            initializer_list::<usize>::of(&[3, 5, 7, 11]),
        );
        let nt = WordTyperTestWidenExponentialTestTestBodyClosure::<Word64Type>::call::<usize>(&raw const range, 0, 11);
        let result = WordOperationTyper::<64>::widen_exponential(
            &raw const ot,
            nt,
            TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone),
        );
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_le::<64>(
                &raw mut gtest_ar,
                c"ot".as_ptr(),
                c"result".as_ptr(),
                &raw const ot,
                &raw const result,
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/compiler/turboshaft/turboshaft-typer-unittest.cc".as_ptr(),
                        242,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_le::<64>(
                &raw mut gtest_ar,
                c"nt".as_ptr(),
                c"result".as_ptr(),
                &raw const nt,
                &raw const result,
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/compiler/turboshaft/turboshaft-typer-unittest.cc".as_ptr(),
                        242,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(doubled_in_size(&raw const ot, &raw const result)),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, string);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        string_view::of(c"../../test/unittests/compiler/turboshaft/turboshaft-typer-unittest.cc"),
                        242,
                        string::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"DoubledInSize(ot, result)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
            }
        }
        let ot = WordTyperTestWidenExponentialTestTestBodyClosure_2::<Word64Type>::call::<usize>(
            &raw const set,
            initializer_list::<usize>::of(&[3, 5, 7, 11]),
        );
        let nt =
            WordTyperTestWidenExponentialTestTestBodyClosure::<Word64Type>::call::<usize>(&raw const range, 3, 100);
        let result = WordOperationTyper::<64>::widen_exponential(
            &raw const ot,
            nt,
            TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone),
        );
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_le::<64>(
                &raw mut gtest_ar,
                c"ot".as_ptr(),
                c"result".as_ptr(),
                &raw const ot,
                &raw const result,
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/compiler/turboshaft/turboshaft-typer-unittest.cc".as_ptr(),
                        243,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_le::<64>(
                &raw mut gtest_ar,
                c"nt".as_ptr(),
                c"result".as_ptr(),
                &raw const nt,
                &raw const result,
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/compiler/turboshaft/turboshaft-typer-unittest.cc".as_ptr(),
                        243,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(doubled_in_size(&raw const ot, &raw const result)),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, string);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        string_view::of(c"../../test/unittests/compiler/turboshaft/turboshaft-typer-unittest.cc"),
                        243,
                        string::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"DoubledInSize(ot, result)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
            }
        }
        let ot = WordTyperTestWidenExponentialTestTestBodyClosure_2::<Word64Type>::call::<usize>(
            &raw const set,
            initializer_list::<usize>::of(&[3, 5, 7, 11]),
        );
        let nt =
            WordTyperTestWidenExponentialTestTestBodyClosure::<Word64Type>::call::<usize>(&raw const range, max, 11);
        let result = WordOperationTyper::<64>::widen_exponential(
            &raw const ot,
            nt,
            TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone),
        );
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_le::<64>(
                &raw mut gtest_ar,
                c"ot".as_ptr(),
                c"result".as_ptr(),
                &raw const ot,
                &raw const result,
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/compiler/turboshaft/turboshaft-typer-unittest.cc".as_ptr(),
                        244,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_le::<64>(
                &raw mut gtest_ar,
                c"nt".as_ptr(),
                c"result".as_ptr(),
                &raw const nt,
                &raw const result,
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/compiler/turboshaft/turboshaft-typer-unittest.cc".as_ptr(),
                        244,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(doubled_in_size(&raw const ot, &raw const result)),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, string);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        string_view::of(c"../../test/unittests/compiler/turboshaft/turboshaft-typer-unittest.cc"),
                        244,
                        string::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"DoubledInSize(ot, result)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
            }
        }
        let ot = WordTyperTestWidenExponentialTestTestBodyClosure_2::<Word64Type>::call::<usize>(
            &raw const set,
            initializer_list::<usize>::of(&[3, 5, 7, 11]),
        );
        let nt = WordTyperTestWidenExponentialTestTestBodyClosure::<Word64Type>::call::<usize>(
            &raw const range,
            usize::MAX - 100,
            100,
        );
        let result = WordOperationTyper::<64>::widen_exponential(
            &raw const ot,
            nt,
            TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone),
        );
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_le::<64>(
                &raw mut gtest_ar,
                c"ot".as_ptr(),
                c"result".as_ptr(),
                &raw const ot,
                &raw const result,
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/compiler/turboshaft/turboshaft-typer-unittest.cc".as_ptr(),
                        245,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_le::<64>(
                &raw mut gtest_ar,
                c"nt".as_ptr(),
                c"result".as_ptr(),
                &raw const nt,
                &raw const result,
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/compiler/turboshaft/turboshaft-typer-unittest.cc".as_ptr(),
                        245,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(doubled_in_size(&raw const ot, &raw const result)),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, string);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        string_view::of(c"../../test/unittests/compiler/turboshaft/turboshaft-typer-unittest.cc"),
                        245,
                        string::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"DoubledInSize(ot, result)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
            }
        }
        let ot = WordTyperTestWidenExponentialTestTestBodyClosure_2::<Word64Type>::call::<usize>(
            &raw const set,
            initializer_list::<usize>::of(&[3, 5, 7, 11]),
        );
        let nt = Word64Type::any();
        let result = WordOperationTyper::<64>::widen_exponential(
            &raw const ot,
            nt,
            TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone),
        );
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_le::<64>(
                &raw mut gtest_ar,
                c"ot".as_ptr(),
                c"result".as_ptr(),
                &raw const ot,
                &raw const result,
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/compiler/turboshaft/turboshaft-typer-unittest.cc".as_ptr(),
                        246,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_le::<64>(
                &raw mut gtest_ar,
                c"nt".as_ptr(),
                c"result".as_ptr(),
                &raw const nt,
                &raw const result,
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/compiler/turboshaft/turboshaft-typer-unittest.cc".as_ptr(),
                        246,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(doubled_in_size(&raw const ot, &raw const result)),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, string);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        string_view::of(c"../../test/unittests/compiler/turboshaft/turboshaft-typer-unittest.cc"),
                        246,
                        string::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"DoubledInSize(ot, result)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
            }
        }
        // range W range
        let ot = WordTyperTestWidenExponentialTestTestBodyClosure::<Word64Type>::call::<usize>(&raw const range, 0, 20);
        let nt = WordTyperTestWidenExponentialTestTestBodyClosure::<Word64Type>::call::<usize>(&raw const range, 0, 21);
        let result = WordOperationTyper::<64>::widen_exponential(
            &raw const ot,
            nt,
            TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone),
        );
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_le::<64>(
                &raw mut gtest_ar,
                c"ot".as_ptr(),
                c"result".as_ptr(),
                &raw const ot,
                &raw const result,
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/compiler/turboshaft/turboshaft-typer-unittest.cc".as_ptr(),
                        248,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_le::<64>(
                &raw mut gtest_ar,
                c"nt".as_ptr(),
                c"result".as_ptr(),
                &raw const nt,
                &raw const result,
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/compiler/turboshaft/turboshaft-typer-unittest.cc".as_ptr(),
                        248,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(doubled_in_size(&raw const ot, &raw const result)),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, string);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        string_view::of(c"../../test/unittests/compiler/turboshaft/turboshaft-typer-unittest.cc"),
                        248,
                        string::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"DoubledInSize(ot, result)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
            }
        }
        let ot = WordTyperTestWidenExponentialTestTestBodyClosure::<Word64Type>::call::<usize>(&raw const range, 0, 20);
        let nt =
            WordTyperTestWidenExponentialTestTestBodyClosure::<Word64Type>::call::<usize>(&raw const range, 0, 220);
        let result = WordOperationTyper::<64>::widen_exponential(
            &raw const ot,
            nt,
            TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone),
        );
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_le::<64>(
                &raw mut gtest_ar,
                c"ot".as_ptr(),
                c"result".as_ptr(),
                &raw const ot,
                &raw const result,
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/compiler/turboshaft/turboshaft-typer-unittest.cc".as_ptr(),
                        249,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_le::<64>(
                &raw mut gtest_ar,
                c"nt".as_ptr(),
                c"result".as_ptr(),
                &raw const nt,
                &raw const result,
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/compiler/turboshaft/turboshaft-typer-unittest.cc".as_ptr(),
                        249,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(doubled_in_size(&raw const ot, &raw const result)),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, string);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        string_view::of(c"../../test/unittests/compiler/turboshaft/turboshaft-typer-unittest.cc"),
                        249,
                        string::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"DoubledInSize(ot, result)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
            }
        }
        let ot = WordTyperTestWidenExponentialTestTestBodyClosure::<Word64Type>::call::<usize>(&raw const range, 0, 20);
        let nt =
            WordTyperTestWidenExponentialTestTestBodyClosure::<Word64Type>::call::<usize>(&raw const range, max, 20);
        let result = WordOperationTyper::<64>::widen_exponential(
            &raw const ot,
            nt,
            TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone),
        );
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_le::<64>(
                &raw mut gtest_ar,
                c"ot".as_ptr(),
                c"result".as_ptr(),
                &raw const ot,
                &raw const result,
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/compiler/turboshaft/turboshaft-typer-unittest.cc".as_ptr(),
                        250,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_le::<64>(
                &raw mut gtest_ar,
                c"nt".as_ptr(),
                c"result".as_ptr(),
                &raw const nt,
                &raw const result,
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/compiler/turboshaft/turboshaft-typer-unittest.cc".as_ptr(),
                        250,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(doubled_in_size(&raw const ot, &raw const result)),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, string);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        string_view::of(c"../../test/unittests/compiler/turboshaft/turboshaft-typer-unittest.cc"),
                        250,
                        string::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"DoubledInSize(ot, result)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
            }
        }
        let ot = WordTyperTestWidenExponentialTestTestBodyClosure::<Word64Type>::call::<usize>(&raw const range, 0, 20);
        let nt = WordTyperTestWidenExponentialTestTestBodyClosure::<Word64Type>::call::<usize>(
            &raw const range,
            usize::MAX - 200,
            20,
        );
        let result = WordOperationTyper::<64>::widen_exponential(
            &raw const ot,
            nt,
            TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone),
        );
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_le::<64>(
                &raw mut gtest_ar,
                c"ot".as_ptr(),
                c"result".as_ptr(),
                &raw const ot,
                &raw const result,
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/compiler/turboshaft/turboshaft-typer-unittest.cc".as_ptr(),
                        251,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_le::<64>(
                &raw mut gtest_ar,
                c"nt".as_ptr(),
                c"result".as_ptr(),
                &raw const nt,
                &raw const result,
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/compiler/turboshaft/turboshaft-typer-unittest.cc".as_ptr(),
                        251,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(doubled_in_size(&raw const ot, &raw const result)),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, string);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        string_view::of(c"../../test/unittests/compiler/turboshaft/turboshaft-typer-unittest.cc"),
                        251,
                        string::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"DoubledInSize(ot, result)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
            }
        }
        let ot = WordTyperTestWidenExponentialTestTestBodyClosure::<Word64Type>::call::<usize>(&raw const range, 0, 20);
        let nt = Word64Type::any();
        let result = WordOperationTyper::<64>::widen_exponential(
            &raw const ot,
            nt,
            TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone),
        );
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_le::<64>(
                &raw mut gtest_ar,
                c"ot".as_ptr(),
                c"result".as_ptr(),
                &raw const ot,
                &raw const result,
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/compiler/turboshaft/turboshaft-typer-unittest.cc".as_ptr(),
                        252,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_le::<64>(
                &raw mut gtest_ar,
                c"nt".as_ptr(),
                c"result".as_ptr(),
                &raw const nt,
                &raw const result,
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/compiler/turboshaft/turboshaft-typer-unittest.cc".as_ptr(),
                        252,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(doubled_in_size(&raw const ot, &raw const result)),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, string);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        string_view::of(c"../../test/unittests/compiler/turboshaft/turboshaft-typer-unittest.cc"),
                        252,
                        string::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"DoubledInSize(ot, result)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
            }
        }
        let ot = WordTyperTestWidenExponentialTestTestBodyClosure::<Word64Type>::call::<usize>(
            &raw const range,
            usize::MAX - 100,
            usize::MAX - 80,
        );
        let nt = WordTyperTestWidenExponentialTestTestBodyClosure::<Word64Type>::call::<usize>(
            &raw const range,
            usize::MAX - 101,
            usize::MAX - 80,
        );
        let result = WordOperationTyper::<64>::widen_exponential(
            &raw const ot,
            nt,
            TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone),
        );
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_le::<64>(
                &raw mut gtest_ar,
                c"ot".as_ptr(),
                c"result".as_ptr(),
                &raw const ot,
                &raw const result,
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/compiler/turboshaft/turboshaft-typer-unittest.cc".as_ptr(),
                        253,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_le::<64>(
                &raw mut gtest_ar,
                c"nt".as_ptr(),
                c"result".as_ptr(),
                &raw const nt,
                &raw const result,
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/compiler/turboshaft/turboshaft-typer-unittest.cc".as_ptr(),
                        253,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(doubled_in_size(&raw const ot, &raw const result)),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, string);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        string_view::of(c"../../test/unittests/compiler/turboshaft/turboshaft-typer-unittest.cc"),
                        253,
                        string::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"DoubledInSize(ot, result)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
            }
        }
        let ot = WordTyperTestWidenExponentialTestTestBodyClosure::<Word64Type>::call::<usize>(
            &raw const range,
            usize::MAX - 100,
            usize::MAX - 80,
        );
        let nt = WordTyperTestWidenExponentialTestTestBodyClosure::<Word64Type>::call::<usize>(
            &raw const range,
            usize::MAX - 100,
            usize::MAX - 79,
        );
        let result = WordOperationTyper::<64>::widen_exponential(
            &raw const ot,
            nt,
            TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone),
        );
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_le::<64>(
                &raw mut gtest_ar,
                c"ot".as_ptr(),
                c"result".as_ptr(),
                &raw const ot,
                &raw const result,
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/compiler/turboshaft/turboshaft-typer-unittest.cc".as_ptr(),
                        254,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_le::<64>(
                &raw mut gtest_ar,
                c"nt".as_ptr(),
                c"result".as_ptr(),
                &raw const nt,
                &raw const result,
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/compiler/turboshaft/turboshaft-typer-unittest.cc".as_ptr(),
                        254,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(doubled_in_size(&raw const ot, &raw const result)),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, string);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        string_view::of(c"../../test/unittests/compiler/turboshaft/turboshaft-typer-unittest.cc"),
                        254,
                        string::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"DoubledInSize(ot, result)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
            }
        }
        let ot = WordTyperTestWidenExponentialTestTestBodyClosure::<Word64Type>::call::<usize>(
            &raw const range,
            usize::MAX - 100,
            usize::MAX - 80,
        );
        let nt = WordTyperTestWidenExponentialTestTestBodyClosure::<Word64Type>::call::<usize>(
            &raw const range,
            usize::MAX - 101,
            usize::MAX - 79,
        );
        let result = WordOperationTyper::<64>::widen_exponential(
            &raw const ot,
            nt,
            TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone),
        );
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_le::<64>(
                &raw mut gtest_ar,
                c"ot".as_ptr(),
                c"result".as_ptr(),
                &raw const ot,
                &raw const result,
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/compiler/turboshaft/turboshaft-typer-unittest.cc".as_ptr(),
                        255,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_le::<64>(
                &raw mut gtest_ar,
                c"nt".as_ptr(),
                c"result".as_ptr(),
                &raw const nt,
                &raw const result,
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/compiler/turboshaft/turboshaft-typer-unittest.cc".as_ptr(),
                        255,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(doubled_in_size(&raw const ot, &raw const result)),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, string);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        string_view::of(c"../../test/unittests/compiler/turboshaft/turboshaft-typer-unittest.cc"),
                        255,
                        string::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"DoubledInSize(ot, result)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
            }
        }
        let ot = WordTyperTestWidenExponentialTestTestBodyClosure::<Word64Type>::call::<usize>(
            &raw const range,
            usize::MAX - 100,
            usize::MAX - 80,
        );
        let nt = WordTyperTestWidenExponentialTestTestBodyClosure::<Word64Type>::call::<usize>(
            &raw const range,
            usize::MAX - 200,
            20,
        );
        let result = WordOperationTyper::<64>::widen_exponential(
            &raw const ot,
            nt,
            TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone),
        );
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_le::<64>(
                &raw mut gtest_ar,
                c"ot".as_ptr(),
                c"result".as_ptr(),
                &raw const ot,
                &raw const result,
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/compiler/turboshaft/turboshaft-typer-unittest.cc".as_ptr(),
                        256,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_le::<64>(
                &raw mut gtest_ar,
                c"nt".as_ptr(),
                c"result".as_ptr(),
                &raw const nt,
                &raw const result,
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/compiler/turboshaft/turboshaft-typer-unittest.cc".as_ptr(),
                        256,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(doubled_in_size(&raw const ot, &raw const result)),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, string);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        string_view::of(c"../../test/unittests/compiler/turboshaft/turboshaft-typer-unittest.cc"),
                        256,
                        string::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"DoubledInSize(ot, result)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
            }
        }
        let ot = WordTyperTestWidenExponentialTestTestBodyClosure::<Word64Type>::call::<usize>(
            &raw const range,
            usize::MAX - 100,
            usize::MAX - 80,
        );
        let nt = Word64Type::any();
        let result = WordOperationTyper::<64>::widen_exponential(
            &raw const ot,
            nt,
            TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone),
        );
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_le::<64>(
                &raw mut gtest_ar,
                c"ot".as_ptr(),
                c"result".as_ptr(),
                &raw const ot,
                &raw const result,
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/compiler/turboshaft/turboshaft-typer-unittest.cc".as_ptr(),
                        257,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_le::<64>(
                &raw mut gtest_ar,
                c"nt".as_ptr(),
                c"result".as_ptr(),
                &raw const nt,
                &raw const result,
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/compiler/turboshaft/turboshaft-typer-unittest.cc".as_ptr(),
                        257,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(doubled_in_size(&raw const ot, &raw const result)),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, string);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        string_view::of(c"../../test/unittests/compiler/turboshaft/turboshaft-typer-unittest.cc"),
                        257,
                        string::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"DoubledInSize(ot, result)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
            }
        }
        let ot = WordTyperTestWidenExponentialTestTestBodyClosure::<Word64Type>::call::<usize>(
            &raw const range,
            usize::MAX - 20,
            0,
        );
        let nt = WordTyperTestWidenExponentialTestTestBodyClosure::<Word64Type>::call::<usize>(
            &raw const range,
            usize::MAX - 20,
            1,
        );
        let result = WordOperationTyper::<64>::widen_exponential(
            &raw const ot,
            nt,
            TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone),
        );
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_le::<64>(
                &raw mut gtest_ar,
                c"ot".as_ptr(),
                c"result".as_ptr(),
                &raw const ot,
                &raw const result,
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/compiler/turboshaft/turboshaft-typer-unittest.cc".as_ptr(),
                        258,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_le::<64>(
                &raw mut gtest_ar,
                c"nt".as_ptr(),
                c"result".as_ptr(),
                &raw const nt,
                &raw const result,
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/compiler/turboshaft/turboshaft-typer-unittest.cc".as_ptr(),
                        258,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(doubled_in_size(&raw const ot, &raw const result)),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, string);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        string_view::of(c"../../test/unittests/compiler/turboshaft/turboshaft-typer-unittest.cc"),
                        258,
                        string::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"DoubledInSize(ot, result)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
            }
        }
        let ot = WordTyperTestWidenExponentialTestTestBodyClosure::<Word64Type>::call::<usize>(
            &raw const range,
            usize::MAX - 20,
            20,
        );
        let nt = WordTyperTestWidenExponentialTestTestBodyClosure::<Word64Type>::call::<usize>(
            &raw const range,
            usize::MAX - 20,
            21,
        );
        let result = WordOperationTyper::<64>::widen_exponential(
            &raw const ot,
            nt,
            TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone),
        );
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_le::<64>(
                &raw mut gtest_ar,
                c"ot".as_ptr(),
                c"result".as_ptr(),
                &raw const ot,
                &raw const result,
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/compiler/turboshaft/turboshaft-typer-unittest.cc".as_ptr(),
                        259,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_le::<64>(
                &raw mut gtest_ar,
                c"nt".as_ptr(),
                c"result".as_ptr(),
                &raw const nt,
                &raw const result,
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/compiler/turboshaft/turboshaft-typer-unittest.cc".as_ptr(),
                        259,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(doubled_in_size(&raw const ot, &raw const result)),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, string);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        string_view::of(c"../../test/unittests/compiler/turboshaft/turboshaft-typer-unittest.cc"),
                        259,
                        string::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"DoubledInSize(ot, result)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
            }
        }
        let ot = WordTyperTestWidenExponentialTestTestBodyClosure::<Word64Type>::call::<usize>(
            &raw const range,
            usize::MAX - 20,
            20,
        );
        let nt = WordTyperTestWidenExponentialTestTestBodyClosure::<Word64Type>::call::<usize>(
            &raw const range,
            usize::MAX - 21,
            20,
        );
        let result = WordOperationTyper::<64>::widen_exponential(
            &raw const ot,
            nt,
            TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone),
        );
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_le::<64>(
                &raw mut gtest_ar,
                c"ot".as_ptr(),
                c"result".as_ptr(),
                &raw const ot,
                &raw const result,
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/compiler/turboshaft/turboshaft-typer-unittest.cc".as_ptr(),
                        260,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_le::<64>(
                &raw mut gtest_ar,
                c"nt".as_ptr(),
                c"result".as_ptr(),
                &raw const nt,
                &raw const result,
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/compiler/turboshaft/turboshaft-typer-unittest.cc".as_ptr(),
                        260,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(doubled_in_size(&raw const ot, &raw const result)),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, string);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        string_view::of(c"../../test/unittests/compiler/turboshaft/turboshaft-typer-unittest.cc"),
                        260,
                        string::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"DoubledInSize(ot, result)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
            }
        }
        let ot = WordTyperTestWidenExponentialTestTestBodyClosure::<Word64Type>::call::<usize>(
            &raw const range,
            usize::MAX - 20,
            20,
        );
        let nt = WordTyperTestWidenExponentialTestTestBodyClosure::<Word64Type>::call::<usize>(
            &raw const range,
            usize::MAX - 21,
            21,
        );
        let result = WordOperationTyper::<64>::widen_exponential(
            &raw const ot,
            nt,
            TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone),
        );
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_le::<64>(
                &raw mut gtest_ar,
                c"ot".as_ptr(),
                c"result".as_ptr(),
                &raw const ot,
                &raw const result,
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/compiler/turboshaft/turboshaft-typer-unittest.cc".as_ptr(),
                        261,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_le::<64>(
                &raw mut gtest_ar,
                c"nt".as_ptr(),
                c"result".as_ptr(),
                &raw const nt,
                &raw const result,
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/compiler/turboshaft/turboshaft-typer-unittest.cc".as_ptr(),
                        261,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(doubled_in_size(&raw const ot, &raw const result)),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, string);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        string_view::of(c"../../test/unittests/compiler/turboshaft/turboshaft-typer-unittest.cc"),
                        261,
                        string::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"DoubledInSize(ot, result)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
            }
        }
        let ot = WordTyperTestWidenExponentialTestTestBodyClosure::<Word64Type>::call::<usize>(
            &raw const range,
            usize::MAX - 20,
            20,
        );
        let nt = WordTyperTestWidenExponentialTestTestBodyClosure::<Word64Type>::call::<usize>(
            &raw const range,
            usize::MAX - 2000,
            2000,
        );
        let result = WordOperationTyper::<64>::widen_exponential(
            &raw const ot,
            nt,
            TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone),
        );
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_le::<64>(
                &raw mut gtest_ar,
                c"ot".as_ptr(),
                c"result".as_ptr(),
                &raw const ot,
                &raw const result,
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/compiler/turboshaft/turboshaft-typer-unittest.cc".as_ptr(),
                        262,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_le::<64>(
                &raw mut gtest_ar,
                c"nt".as_ptr(),
                c"result".as_ptr(),
                &raw const nt,
                &raw const result,
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/compiler/turboshaft/turboshaft-typer-unittest.cc".as_ptr(),
                        262,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(doubled_in_size(&raw const ot, &raw const result)),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, string);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        string_view::of(c"../../test/unittests/compiler/turboshaft/turboshaft-typer-unittest.cc"),
                        262,
                        string::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"DoubledInSize(ot, result)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
            }
        }
        let ot = WordTyperTestWidenExponentialTestTestBodyClosure::<Word64Type>::call::<usize>(
            &raw const range,
            usize::MAX - 20,
            20,
        );
        let nt = Word64Type::any();
        let result = WordOperationTyper::<64>::widen_exponential(
            &raw const ot,
            nt,
            TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone),
        );
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_le::<64>(
                &raw mut gtest_ar,
                c"ot".as_ptr(),
                c"result".as_ptr(),
                &raw const ot,
                &raw const result,
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/compiler/turboshaft/turboshaft-typer-unittest.cc".as_ptr(),
                        263,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_le::<64>(
                &raw mut gtest_ar,
                c"nt".as_ptr(),
                c"result".as_ptr(),
                &raw const nt,
                &raw const result,
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/compiler/turboshaft/turboshaft-typer-unittest.cc".as_ptr(),
                        263,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(doubled_in_size(&raw const ot, &raw const result)),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, string);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        string_view::of(c"../../test/unittests/compiler/turboshaft/turboshaft-typer-unittest.cc"),
                        263,
                        string::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"DoubledInSize(ot, result)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
            }
        }
    }

    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WordTyperTest::<Word64Type>::construct(this as *mut WordTyperTest<Word64Type>);
        *(this as *mut *const rt::Table) = rt::table!(WORD_TYPER_TEST_WIDEN_EXPONENTIAL_TEST_WORD64_TYPE_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WordTyperTest::<Word64Type>::destroy(this as *mut WordTyperTest<Word64Type>);
    }
}

pub static WORD_TYPER_TEST_WIDEN_EXPONENTIAL_TEST_WORD32_TYPE_VTABLE: rt::Const<(
    rt::VTable<WordTyperTestWidenExponentialTestVtable<Word32Type>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: WordTyperTestWidenExponentialTestVtable::<Word32Type> {
        destroy: WordTyperTestWidenExponentialTest::<Word32Type>::destroy,
        delete: |p0| unsafe {
            WordTyperTestWidenExponentialTest::<Word32Type>::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: WordTyperTestWidenExponentialTest::<Word32Type>::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        _of: std::marker::PhantomData,
    },
},));

pub static WORD_TYPER_TEST_WIDEN_EXPONENTIAL_TEST_WORD64_TYPE_VTABLE: rt::Const<(
    rt::VTable<WordTyperTestWidenExponentialTestVtable<Word64Type>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: WordTyperTestWidenExponentialTestVtable::<Word64Type> {
        destroy: WordTyperTestWidenExponentialTest::<Word64Type>::destroy,
        delete: |p0| unsafe {
            WordTyperTestWidenExponentialTest::<Word64Type>::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: WordTyperTestWidenExponentialTest::<Word64Type>::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        _of: std::marker::PhantomData,
    },
},));

impl FloatTyperTestDivideTest<Float32Type> {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        FloatTyperTest::<Float32Type>::construct(this as *mut FloatTyperTest<Float32Type>);
        *(this as *mut *const rt::Table) = rt::table!(FLOAT_TYPER_TEST_DIVIDE_TEST_FLOAT32_TYPE_VTABLE);
    }

    pub unsafe fn test_body(this: *mut Self) {
        let mut constant =
            FloatTyperTestDivideTestTestBodyClosure::<Float32Type> { _empty: 0, _of: std::marker::PhantomData };
        let mut set =
            FloatTyperTestDivideTestTestBodyClosure_2::<Float32Type> { this_: this, _of: std::marker::PhantomData };
        let mut range =
            FloatTyperTestDivideTestTestBodyClosure_3::<Float32Type> { this_: this, _of: std::marker::PhantomData };
        let nan = FloatTypeSpecial::NaN as u32;
        let mz = FloatTypeSpecial::MinusZero as u32;
        let inf: f32 = f32::INFINITY;
        {
            let unused_tmp_array_for_use_macro: [Use; 4] = [
                Use::new::<Slices<Float32Type>>(
                    &mut rt::scoped(Slices::<Float32Type>::new(initializer_list::<Float32Type>::new())).0,
                ),
                Use::new::<FloatTyperTestDivideTestTestBodyClosure<Float32Type>>(&raw mut constant),
                Use::new::<FloatTyperTestDivideTestTestBodyClosure_2<Float32Type>>(&raw mut set),
                Use::new::<FloatTyperTestDivideTestTestBodyClosure_3<Float32Type>>(&raw mut range),
            ];
        }
        // 0 / x
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_le_float_type::<32>(
                &raw mut gtest_ar,
                c"Set({0}, kNaN | kMZ)".as_ptr(),
                c"FloatOperationTyper<TestFixture::Bits>::Divide( Constant(0.0), T::Any(), this->zone())".as_ptr(),
                &FloatTyperTestDivideTestTestBodyClosure_2::<Float32Type>::call::<f32>(
                    &raw const set,
                    initializer_list::<f32>::of(&[0.0]),
                    FloatTypeSpecial::NaN as u32 | FloatTypeSpecial::MinusZero as u32,
                ),
                &FloatOperationTyper::<32>::divide(
                    &FloatTyperTestDivideTestTestBodyClosure::<Float32Type>::call::<f32>(
                        &raw const constant,
                        0.0f64 as f32,
                    ),
                    &Float32Type::any(FloatTypeSpecial::NaN as u32 | FloatTypeSpecial::MinusZero as u32),
                    TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone),
                ),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/compiler/turboshaft/turboshaft-typer-unittest.cc".as_ptr(),
                        299,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_le_float_type::<32>(
                &raw mut gtest_ar,
                c"Set({0}, kNaN | kMZ)".as_ptr(),
                c"FloatOperationTyper<TestFixture::Bits>::Divide( T::MinusZero(), T::Any(), this->zone())".as_ptr(),
                &FloatTyperTestDivideTestTestBodyClosure_2::<Float32Type>::call::<f32>(
                    &raw const set,
                    initializer_list::<f32>::of(&[0.0]),
                    FloatTypeSpecial::NaN as u32 | FloatTypeSpecial::MinusZero as u32,
                ),
                &FloatOperationTyper::<32>::divide(
                    &Float32Type::minus_zero::<{ Float32Type::KIND as u8 }>(),
                    &Float32Type::any(FloatTypeSpecial::NaN as u32 | FloatTypeSpecial::MinusZero as u32),
                    TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone),
                ),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/compiler/turboshaft/turboshaft-typer-unittest.cc".as_ptr(),
                        300,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_le_float_type::<32>(
                &raw mut gtest_ar,
                c"Constant(0)".as_ptr(),
                c"FloatOperationTyper<TestFixture::Bits>::Divide( Constant(0.0), Range(0.001, inf), this->zone())"
                    .as_ptr(),
                &FloatTyperTestDivideTestTestBodyClosure::<Float32Type>::call::<f32>(&raw const constant, 0.0),
                &FloatOperationTyper::<32>::divide(
                    &FloatTyperTestDivideTestTestBodyClosure::<Float32Type>::call::<f32>(
                        &raw const constant,
                        0.0f64 as f32,
                    ),
                    &FloatTyperTestDivideTestTestBodyClosure_3::<Float32Type>::call::<f32>(
                        &raw const range,
                        0.001f64 as f32,
                        inf,
                        0,
                    ),
                    TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone),
                ),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/compiler/turboshaft/turboshaft-typer-unittest.cc".as_ptr(),
                        301,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_le_float_type::<32>(
                &raw mut gtest_ar,
                c"T::MinusZero()".as_ptr(),
                c"FloatOperationTyper<TestFixture::Bits>::Divide( T::MinusZero(), Range(0.001, inf), this->zone())"
                    .as_ptr(),
                &Float32Type::minus_zero::<{ Float32Type::KIND as u8 }>(),
                &FloatOperationTyper::<32>::divide(
                    &Float32Type::minus_zero::<{ Float32Type::KIND as u8 }>(),
                    &FloatTyperTestDivideTestTestBodyClosure_3::<Float32Type>::call::<f32>(
                        &raw const range,
                        0.001f64 as f32,
                        inf,
                        0,
                    ),
                    TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone),
                ),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/compiler/turboshaft/turboshaft-typer-unittest.cc".as_ptr(),
                        302,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_le_float_type::<32>(
                &raw mut gtest_ar,
                c"T::MinusZero()".as_ptr(),
                c"FloatOperationTyper<TestFixture::Bits>::Divide( Constant(0.0), Range(-inf, -0.001), this->zone())"
                    .as_ptr(),
                &Float32Type::minus_zero::<{ Float32Type::KIND as u8 }>(),
                &FloatOperationTyper::<32>::divide(
                    &FloatTyperTestDivideTestTestBodyClosure::<Float32Type>::call::<f32>(
                        &raw const constant,
                        0.0f64 as f32,
                    ),
                    &FloatTyperTestDivideTestTestBodyClosure_3::<Float32Type>::call::<f32>(
                        &raw const range,
                        -inf,
                        -0.001f64 as f32,
                        0,
                    ),
                    TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone),
                ),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/compiler/turboshaft/turboshaft-typer-unittest.cc".as_ptr(),
                        303,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_le_float_type::<32>(
                &raw mut gtest_ar,
                c"Constant(0)".as_ptr(),
                c"FloatOperationTyper<TestFixture::Bits>::Divide( T::MinusZero(), Range(-inf, -0.001), this->zone())"
                    .as_ptr(),
                &FloatTyperTestDivideTestTestBodyClosure::<Float32Type>::call::<f32>(&raw const constant, 0.0),
                &FloatOperationTyper::<32>::divide(
                    &Float32Type::minus_zero::<{ Float32Type::KIND as u8 }>(),
                    &FloatTyperTestDivideTestTestBodyClosure_3::<Float32Type>::call::<f32>(
                        &raw const range,
                        -inf,
                        -0.001f64 as f32,
                        0,
                    ),
                    TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone),
                ),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/compiler/turboshaft/turboshaft-typer-unittest.cc".as_ptr(),
                        304,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_le_float_type::<32>(
                &raw mut gtest_ar,
                c"Set({0}, kMZ)".as_ptr(),
                c"FloatOperationTyper<TestFixture::Bits>::Divide( Set({0.0}, kMZ), Constant(3), this->zone())".as_ptr(),
                &FloatTyperTestDivideTestTestBodyClosure_2::<Float32Type>::call::<f32>(
                    &raw const set,
                    initializer_list::<f32>::of(&[0.0]),
                    mz,
                ),
                &FloatOperationTyper::<32>::divide(
                    &FloatTyperTestDivideTestTestBodyClosure_2::<Float32Type>::call::<f32>(
                        &raw const set,
                        initializer_list::of(&[0.0f64 as f32]),
                        mz,
                    ),
                    &FloatTyperTestDivideTestTestBodyClosure::<Float32Type>::call::<f32>(&raw const constant, 3.0),
                    TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone),
                ),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/compiler/turboshaft/turboshaft-typer-unittest.cc".as_ptr(),
                        305,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_le_float_type::<32>(
                &raw mut gtest_ar,
                c"Set({0.0}, kNaN | kMZ)".as_ptr(),
                c"FloatOperationTyper<TestFixture::Bits>::Divide( Set({0.0}), Set({-2.5, 0.0, 1.5}), this->zone())"
                    .as_ptr(),
                &FloatTyperTestDivideTestTestBodyClosure_2::<Float32Type>::call::<f32>(
                    &raw const set,
                    initializer_list::of(&[0.0f64 as f32]),
                    FloatTypeSpecial::NaN as u32 | FloatTypeSpecial::MinusZero as u32,
                ),
                &FloatOperationTyper::<32>::divide(
                    &FloatTyperTestDivideTestTestBodyClosure_2::<Float32Type>::call::<f32>(
                        &raw const set,
                        initializer_list::of(&[0.0f64 as f32]),
                        0,
                    ),
                    &FloatTyperTestDivideTestTestBodyClosure_2::<Float32Type>::call::<f32>(
                        &raw const set,
                        initializer_list::of(&[-2.5f64 as f32, 0.0f64 as f32, 1.5f64 as f32]),
                        0,
                    ),
                    TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone),
                ),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/compiler/turboshaft/turboshaft-typer-unittest.cc".as_ptr(),
                        306,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_le_float_type::<32>(&raw mut gtest_ar, c"Set({0.0}, kNaN | kMZ)".as_ptr(), c"FloatOperationTyper<TestFixture::Bits>::Divide( Set({0.0}, kMZ), Set({-2.5, 0.0, 1.5}), this->zone())".as_ptr(), &FloatTyperTestDivideTestTestBodyClosure_2::<Float32Type>::call::<f32>(&raw const set, initializer_list::of(&[0.0f64 as f32]), FloatTypeSpecial::NaN as u32 | FloatTypeSpecial::MinusZero as u32), &FloatOperationTyper::<32>::divide(&FloatTyperTestDivideTestTestBodyClosure_2::<Float32Type>::call::<f32>(&raw const set, initializer_list::of(&[0.0f64 as f32]), mz), &FloatTyperTestDivideTestTestBodyClosure_2::<Float32Type>::call::<f32>(&raw const set, initializer_list::of(&[-2.5f64 as f32, 0.0f64 as f32, 1.5f64 as f32]), 0), TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone)));
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/compiler/turboshaft/turboshaft-typer-unittest.cc".as_ptr(),
                        307,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_le_float_type::<32>(
                &raw mut gtest_ar,
                c"Set({0.0}, kNaN)".as_ptr(),
                c"FloatOperationTyper<TestFixture::Bits>::Divide( Set({0.0}), Set({1.5}, kMZ), this->zone())".as_ptr(),
                &FloatTyperTestDivideTestTestBodyClosure_2::<Float32Type>::call::<f32>(
                    &raw const set,
                    initializer_list::of(&[0.0f64 as f32]),
                    nan,
                ),
                &FloatOperationTyper::<32>::divide(
                    &FloatTyperTestDivideTestTestBodyClosure_2::<Float32Type>::call::<f32>(
                        &raw const set,
                        initializer_list::of(&[0.0f64 as f32]),
                        0,
                    ),
                    &FloatTyperTestDivideTestTestBodyClosure_2::<Float32Type>::call::<f32>(
                        &raw const set,
                        initializer_list::of(&[1.5f64 as f32]),
                        mz,
                    ),
                    TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone),
                ),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/compiler/turboshaft/turboshaft-typer-unittest.cc".as_ptr(),
                        308,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_le_float_type::<32>(
                &raw mut gtest_ar,
                c"Set({0.0}, kNaN | kMZ)".as_ptr(),
                c"FloatOperationTyper<TestFixture::Bits>::Divide( Set({0.0}, kMZ), Set({1.5}, kMZ), this->zone())"
                    .as_ptr(),
                &FloatTyperTestDivideTestTestBodyClosure_2::<Float32Type>::call::<f32>(
                    &raw const set,
                    initializer_list::of(&[0.0f64 as f32]),
                    FloatTypeSpecial::NaN as u32 | FloatTypeSpecial::MinusZero as u32,
                ),
                &FloatOperationTyper::<32>::divide(
                    &FloatTyperTestDivideTestTestBodyClosure_2::<Float32Type>::call::<f32>(
                        &raw const set,
                        initializer_list::of(&[0.0f64 as f32]),
                        mz,
                    ),
                    &FloatTyperTestDivideTestTestBodyClosure_2::<Float32Type>::call::<f32>(
                        &raw const set,
                        initializer_list::of(&[1.5f64 as f32]),
                        mz,
                    ),
                    TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone),
                ),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/compiler/turboshaft/turboshaft-typer-unittest.cc".as_ptr(),
                        309,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        // x / 0
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_le_float_type::<32>(
                &raw mut gtest_ar,
                c"Constant(inf)".as_ptr(),
                c"FloatOperationTyper<TestFixture::Bits>::Divide( Constant(1.0), Constant(0), this->zone())".as_ptr(),
                &FloatTyperTestDivideTestTestBodyClosure::<Float32Type>::call::<f32>(&raw const constant, inf),
                &FloatOperationTyper::<32>::divide(
                    &FloatTyperTestDivideTestTestBodyClosure::<Float32Type>::call::<f32>(
                        &raw const constant,
                        1.0f64 as f32,
                    ),
                    &FloatTyperTestDivideTestTestBodyClosure::<Float32Type>::call::<f32>(&raw const constant, 0.0),
                    TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone),
                ),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/compiler/turboshaft/turboshaft-typer-unittest.cc".as_ptr(),
                        312,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_le_float_type::<32>(
                &raw mut gtest_ar,
                c"Constant(-inf)".as_ptr(),
                c"FloatOperationTyper<TestFixture::Bits>::Divide( Constant(1.0), T::MinusZero(), this->zone())"
                    .as_ptr(),
                &FloatTyperTestDivideTestTestBodyClosure::<Float32Type>::call::<f32>(&raw const constant, -inf),
                &FloatOperationTyper::<32>::divide(
                    &FloatTyperTestDivideTestTestBodyClosure::<Float32Type>::call::<f32>(
                        &raw const constant,
                        1.0f64 as f32,
                    ),
                    &Float32Type::minus_zero::<{ Float32Type::KIND as u8 }>(),
                    TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone),
                ),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/compiler/turboshaft/turboshaft-typer-unittest.cc".as_ptr(),
                        313,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_le_float_type::<32>(
                &raw mut gtest_ar,
                c"Constant(inf)".as_ptr(),
                c"FloatOperationTyper<TestFixture::Bits>::Divide( Constant(inf), Constant(0), this->zone())".as_ptr(),
                &FloatTyperTestDivideTestTestBodyClosure::<Float32Type>::call::<f32>(&raw const constant, inf),
                &FloatOperationTyper::<32>::divide(
                    &FloatTyperTestDivideTestTestBodyClosure::<Float32Type>::call::<f32>(&raw const constant, inf),
                    &FloatTyperTestDivideTestTestBodyClosure::<Float32Type>::call::<f32>(&raw const constant, 0.0),
                    TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone),
                ),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/compiler/turboshaft/turboshaft-typer-unittest.cc".as_ptr(),
                        314,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_le_float_type::<32>(
                &raw mut gtest_ar,
                c"Constant(-inf)".as_ptr(),
                c"FloatOperationTyper<TestFixture::Bits>::Divide( Constant(inf), T::MinusZero(), this->zone())"
                    .as_ptr(),
                &FloatTyperTestDivideTestTestBodyClosure::<Float32Type>::call::<f32>(&raw const constant, -inf),
                &FloatOperationTyper::<32>::divide(
                    &FloatTyperTestDivideTestTestBodyClosure::<Float32Type>::call::<f32>(&raw const constant, inf),
                    &Float32Type::minus_zero::<{ Float32Type::KIND as u8 }>(),
                    TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone),
                ),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/compiler/turboshaft/turboshaft-typer-unittest.cc".as_ptr(),
                        315,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_le_float_type::<32>(
                &raw mut gtest_ar,
                c"Constant(-inf)".as_ptr(),
                c"FloatOperationTyper<TestFixture::Bits>::Divide( Constant(-1.0), Constant(0), this->zone())".as_ptr(),
                &FloatTyperTestDivideTestTestBodyClosure::<Float32Type>::call::<f32>(&raw const constant, -inf),
                &FloatOperationTyper::<32>::divide(
                    &FloatTyperTestDivideTestTestBodyClosure::<Float32Type>::call::<f32>(
                        &raw const constant,
                        -1.0f64 as f32,
                    ),
                    &FloatTyperTestDivideTestTestBodyClosure::<Float32Type>::call::<f32>(&raw const constant, 0.0),
                    TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone),
                ),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/compiler/turboshaft/turboshaft-typer-unittest.cc".as_ptr(),
                        316,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_le_float_type::<32>(
                &raw mut gtest_ar,
                c"Constant(inf)".as_ptr(),
                c"FloatOperationTyper<TestFixture::Bits>::Divide( Constant(-1.0), T::MinusZero(), this->zone())"
                    .as_ptr(),
                &FloatTyperTestDivideTestTestBodyClosure::<Float32Type>::call::<f32>(&raw const constant, inf),
                &FloatOperationTyper::<32>::divide(
                    &FloatTyperTestDivideTestTestBodyClosure::<Float32Type>::call::<f32>(
                        &raw const constant,
                        -1.0f64 as f32,
                    ),
                    &Float32Type::minus_zero::<{ Float32Type::KIND as u8 }>(),
                    TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone),
                ),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/compiler/turboshaft/turboshaft-typer-unittest.cc".as_ptr(),
                        317,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_le_float_type::<32>(
                &raw mut gtest_ar,
                c"Constant(-inf)".as_ptr(),
                c"FloatOperationTyper<TestFixture::Bits>::Divide( Constant(-inf), Constant(0), this->zone())".as_ptr(),
                &FloatTyperTestDivideTestTestBodyClosure::<Float32Type>::call::<f32>(&raw const constant, -inf),
                &FloatOperationTyper::<32>::divide(
                    &FloatTyperTestDivideTestTestBodyClosure::<Float32Type>::call::<f32>(&raw const constant, -inf),
                    &FloatTyperTestDivideTestTestBodyClosure::<Float32Type>::call::<f32>(&raw const constant, 0.0),
                    TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone),
                ),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/compiler/turboshaft/turboshaft-typer-unittest.cc".as_ptr(),
                        318,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_le_float_type::<32>(
                &raw mut gtest_ar,
                c"Constant(inf)".as_ptr(),
                c"FloatOperationTyper<TestFixture::Bits>::Divide( Constant(-inf), T::MinusZero(), this->zone())"
                    .as_ptr(),
                &FloatTyperTestDivideTestTestBodyClosure::<Float32Type>::call::<f32>(&raw const constant, inf),
                &FloatOperationTyper::<32>::divide(
                    &FloatTyperTestDivideTestTestBodyClosure::<Float32Type>::call::<f32>(&raw const constant, -inf),
                    &Float32Type::minus_zero::<{ Float32Type::KIND as u8 }>(),
                    TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone),
                ),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/compiler/turboshaft/turboshaft-typer-unittest.cc".as_ptr(),
                        319,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_le_float_type::<32>(
                &raw mut gtest_ar,
                c"Set({-inf, inf})".as_ptr(),
                c"FloatOperationTyper<TestFixture::Bits>::Divide( Constant(1.5), Set({0.0}, kMZ), this->zone())"
                    .as_ptr(),
                &FloatTyperTestDivideTestTestBodyClosure_2::<Float32Type>::call::<f32>(
                    &raw const set,
                    initializer_list::of(&[-inf, inf]),
                    0,
                ),
                &FloatOperationTyper::<32>::divide(
                    &FloatTyperTestDivideTestTestBodyClosure::<Float32Type>::call::<f32>(
                        &raw const constant,
                        1.5f64 as f32,
                    ),
                    &FloatTyperTestDivideTestTestBodyClosure_2::<Float32Type>::call::<f32>(
                        &raw const set,
                        initializer_list::of(&[0.0f64 as f32]),
                        mz,
                    ),
                    TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone),
                ),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/compiler/turboshaft/turboshaft-typer-unittest.cc".as_ptr(),
                        320,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_le_float_type::<32>(
                &raw mut gtest_ar,
                c"Set({-inf, inf})".as_ptr(),
                c"FloatOperationTyper<TestFixture::Bits>::Divide( Constant(-1.5), Set({0.0}, kMZ), this->zone())"
                    .as_ptr(),
                &FloatTyperTestDivideTestTestBodyClosure_2::<Float32Type>::call::<f32>(
                    &raw const set,
                    initializer_list::of(&[-inf, inf]),
                    0,
                ),
                &FloatOperationTyper::<32>::divide(
                    &FloatTyperTestDivideTestTestBodyClosure::<Float32Type>::call::<f32>(
                        &raw const constant,
                        -1.5f64 as f32,
                    ),
                    &FloatTyperTestDivideTestTestBodyClosure_2::<Float32Type>::call::<f32>(
                        &raw const set,
                        initializer_list::of(&[0.0f64 as f32]),
                        mz,
                    ),
                    TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone),
                ),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/compiler/turboshaft/turboshaft-typer-unittest.cc".as_ptr(),
                        321,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_le_float_type::<32>(
                &raw mut gtest_ar,
                c"Set({-inf, inf}, kNaN)".as_ptr(),
                c"FloatOperationTyper<TestFixture::Bits>::Divide( Set({1.5}, kMZ), Set({0.0}, kMZ), this->zone())"
                    .as_ptr(),
                &FloatTyperTestDivideTestTestBodyClosure_2::<Float32Type>::call::<f32>(
                    &raw const set,
                    initializer_list::of(&[-inf, inf]),
                    nan,
                ),
                &FloatOperationTyper::<32>::divide(
                    &FloatTyperTestDivideTestTestBodyClosure_2::<Float32Type>::call::<f32>(
                        &raw const set,
                        initializer_list::of(&[1.5f64 as f32]),
                        mz,
                    ),
                    &FloatTyperTestDivideTestTestBodyClosure_2::<Float32Type>::call::<f32>(
                        &raw const set,
                        initializer_list::of(&[0.0f64 as f32]),
                        mz,
                    ),
                    TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone),
                ),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/compiler/turboshaft/turboshaft-typer-unittest.cc".as_ptr(),
                        322,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_le_float_type::<32>(
                &raw mut gtest_ar,
                c"Set({-inf, inf}, kNaN)".as_ptr(),
                c"FloatOperationTyper<TestFixture::Bits>::Divide( Set({-1.5}, kMZ), Set({0.0}, kMZ), this->zone())"
                    .as_ptr(),
                &FloatTyperTestDivideTestTestBodyClosure_2::<Float32Type>::call::<f32>(
                    &raw const set,
                    initializer_list::of(&[-inf, inf]),
                    nan,
                ),
                &FloatOperationTyper::<32>::divide(
                    &FloatTyperTestDivideTestTestBodyClosure_2::<Float32Type>::call::<f32>(
                        &raw const set,
                        initializer_list::of(&[-1.5f64 as f32]),
                        mz,
                    ),
                    &FloatTyperTestDivideTestTestBodyClosure_2::<Float32Type>::call::<f32>(
                        &raw const set,
                        initializer_list::of(&[0.0f64 as f32]),
                        mz,
                    ),
                    TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone),
                ),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/compiler/turboshaft/turboshaft-typer-unittest.cc".as_ptr(),
                        323,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        // 0 / 0
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_le_float_type::<32>(
                &raw mut gtest_ar,
                c"T::NaN()".as_ptr(),
                c"FloatOperationTyper<TestFixture::Bits>::Divide( Constant(0), Constant(0), this->zone())".as_ptr(),
                &Float32Type::nan::<{ Float32Type::KIND as u8 }>(),
                &FloatOperationTyper::<32>::divide(
                    &FloatTyperTestDivideTestTestBodyClosure::<Float32Type>::call::<f32>(&raw const constant, 0.0),
                    &FloatTyperTestDivideTestTestBodyClosure::<Float32Type>::call::<f32>(&raw const constant, 0.0),
                    TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone),
                ),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/compiler/turboshaft/turboshaft-typer-unittest.cc".as_ptr(),
                        326,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_le_float_type::<32>(
                &raw mut gtest_ar,
                c"T::NaN()".as_ptr(),
                c"FloatOperationTyper<TestFixture::Bits>::Divide( Constant(0), T::MinusZero(), this->zone())".as_ptr(),
                &Float32Type::nan::<{ Float32Type::KIND as u8 }>(),
                &FloatOperationTyper::<32>::divide(
                    &FloatTyperTestDivideTestTestBodyClosure::<Float32Type>::call::<f32>(&raw const constant, 0.0),
                    &Float32Type::minus_zero::<{ Float32Type::KIND as u8 }>(),
                    TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone),
                ),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/compiler/turboshaft/turboshaft-typer-unittest.cc".as_ptr(),
                        327,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_le_float_type::<32>(
                &raw mut gtest_ar,
                c"T::NaN()".as_ptr(),
                c"FloatOperationTyper<TestFixture::Bits>::Divide( T::MinusZero(), Constant(0), this->zone())".as_ptr(),
                &Float32Type::nan::<{ Float32Type::KIND as u8 }>(),
                &FloatOperationTyper::<32>::divide(
                    &Float32Type::minus_zero::<{ Float32Type::KIND as u8 }>(),
                    &FloatTyperTestDivideTestTestBodyClosure::<Float32Type>::call::<f32>(&raw const constant, 0.0),
                    TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone),
                ),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/compiler/turboshaft/turboshaft-typer-unittest.cc".as_ptr(),
                        328,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_le_float_type::<32>(
                &raw mut gtest_ar,
                c"T::NaN()".as_ptr(),
                c"FloatOperationTyper<TestFixture::Bits>::Divide( T::MinusZero(), T::MinusZero(), this->zone())"
                    .as_ptr(),
                &Float32Type::nan::<{ Float32Type::KIND as u8 }>(),
                &FloatOperationTyper::<32>::divide(
                    &Float32Type::minus_zero::<{ Float32Type::KIND as u8 }>(),
                    &Float32Type::minus_zero::<{ Float32Type::KIND as u8 }>(),
                    TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone),
                ),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/compiler/turboshaft/turboshaft-typer-unittest.cc".as_ptr(),
                        329,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_le_float_type::<32>(
                &raw mut gtest_ar,
                c"Set({0}, kNaN | kMZ)".as_ptr(),
                c"FloatOperationTyper<TestFixture::Bits>::Divide( Set({0}, kMZ), Set({1}, kMZ), this->zone())".as_ptr(),
                &FloatTyperTestDivideTestTestBodyClosure_2::<Float32Type>::call::<f32>(
                    &raw const set,
                    initializer_list::<f32>::of(&[0.0]),
                    FloatTypeSpecial::NaN as u32 | FloatTypeSpecial::MinusZero as u32,
                ),
                &FloatOperationTyper::<32>::divide(
                    &FloatTyperTestDivideTestTestBodyClosure_2::<Float32Type>::call::<f32>(
                        &raw const set,
                        initializer_list::<f32>::of(&[0.0]),
                        mz,
                    ),
                    &FloatTyperTestDivideTestTestBodyClosure_2::<Float32Type>::call::<f32>(
                        &raw const set,
                        initializer_list::<f32>::of(&[1.0]),
                        mz,
                    ),
                    TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone),
                ),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/compiler/turboshaft/turboshaft-typer-unittest.cc".as_ptr(),
                        330,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        // inf / inf
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_le_float_type::<32>(
                &raw mut gtest_ar,
                c"T::NaN()".as_ptr(),
                c"FloatOperationTyper<TestFixture::Bits>::Divide( Constant(inf), Constant(inf), this->zone())".as_ptr(),
                &Float32Type::nan::<{ Float32Type::KIND as u8 }>(),
                &FloatOperationTyper::<32>::divide(
                    &FloatTyperTestDivideTestTestBodyClosure::<Float32Type>::call::<f32>(&raw const constant, inf),
                    &FloatTyperTestDivideTestTestBodyClosure::<Float32Type>::call::<f32>(&raw const constant, inf),
                    TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone),
                ),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/compiler/turboshaft/turboshaft-typer-unittest.cc".as_ptr(),
                        333,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_le_float_type::<32>(
                &raw mut gtest_ar,
                c"T::NaN()".as_ptr(),
                c"FloatOperationTyper<TestFixture::Bits>::Divide( Constant(inf), Constant(-inf), this->zone())"
                    .as_ptr(),
                &Float32Type::nan::<{ Float32Type::KIND as u8 }>(),
                &FloatOperationTyper::<32>::divide(
                    &FloatTyperTestDivideTestTestBodyClosure::<Float32Type>::call::<f32>(&raw const constant, inf),
                    &FloatTyperTestDivideTestTestBodyClosure::<Float32Type>::call::<f32>(&raw const constant, -inf),
                    TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone),
                ),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/compiler/turboshaft/turboshaft-typer-unittest.cc".as_ptr(),
                        334,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_le_float_type::<32>(
                &raw mut gtest_ar,
                c"T::NaN()".as_ptr(),
                c"FloatOperationTyper<TestFixture::Bits>::Divide( Constant(-inf), Constant(inf), this->zone())"
                    .as_ptr(),
                &Float32Type::nan::<{ Float32Type::KIND as u8 }>(),
                &FloatOperationTyper::<32>::divide(
                    &FloatTyperTestDivideTestTestBodyClosure::<Float32Type>::call::<f32>(&raw const constant, -inf),
                    &FloatTyperTestDivideTestTestBodyClosure::<Float32Type>::call::<f32>(&raw const constant, inf),
                    TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone),
                ),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/compiler/turboshaft/turboshaft-typer-unittest.cc".as_ptr(),
                        335,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_le_float_type::<32>(
                &raw mut gtest_ar,
                c"T::NaN()".as_ptr(),
                c"FloatOperationTyper<TestFixture::Bits>::Divide( Constant(-inf), Constant(-inf), this->zone())"
                    .as_ptr(),
                &Float32Type::nan::<{ Float32Type::KIND as u8 }>(),
                &FloatOperationTyper::<32>::divide(
                    &FloatTyperTestDivideTestTestBodyClosure::<Float32Type>::call::<f32>(&raw const constant, -inf),
                    &FloatTyperTestDivideTestTestBodyClosure::<Float32Type>::call::<f32>(&raw const constant, -inf),
                    TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone),
                ),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/compiler/turboshaft/turboshaft-typer-unittest.cc".as_ptr(),
                        336,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_le_float_type::<32>(
                &raw mut gtest_ar,
                c"T::NaN()".as_ptr(),
                c"FloatOperationTyper<TestFixture::Bits>::Divide( Set({-inf, inf}), Constant(inf), this->zone())"
                    .as_ptr(),
                &Float32Type::nan::<{ Float32Type::KIND as u8 }>(),
                &FloatOperationTyper::<32>::divide(
                    &FloatTyperTestDivideTestTestBodyClosure_2::<Float32Type>::call::<f32>(
                        &raw const set,
                        initializer_list::of(&[-inf, inf]),
                        0,
                    ),
                    &FloatTyperTestDivideTestTestBodyClosure::<Float32Type>::call::<f32>(&raw const constant, inf),
                    TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone),
                ),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/compiler/turboshaft/turboshaft-typer-unittest.cc".as_ptr(),
                        337,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_le_float_type::<32>(
                &raw mut gtest_ar,
                c"T::NaN()".as_ptr(),
                c"FloatOperationTyper<TestFixture::Bits>::Divide( Set({-inf, inf}), Constant(-inf), this->zone())"
                    .as_ptr(),
                &Float32Type::nan::<{ Float32Type::KIND as u8 }>(),
                &FloatOperationTyper::<32>::divide(
                    &FloatTyperTestDivideTestTestBodyClosure_2::<Float32Type>::call::<f32>(
                        &raw const set,
                        initializer_list::of(&[-inf, inf]),
                        0,
                    ),
                    &FloatTyperTestDivideTestTestBodyClosure::<Float32Type>::call::<f32>(&raw const constant, -inf),
                    TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone),
                ),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/compiler/turboshaft/turboshaft-typer-unittest.cc".as_ptr(),
                        338,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_le_float_type::<32>(
                &raw mut gtest_ar,
                c"T::NaN()".as_ptr(),
                c"FloatOperationTyper<TestFixture::Bits>::Divide( Set({-inf, inf}), Set({-inf, inf}), this->zone())"
                    .as_ptr(),
                &Float32Type::nan::<{ Float32Type::KIND as u8 }>(),
                &FloatOperationTyper::<32>::divide(
                    &FloatTyperTestDivideTestTestBodyClosure_2::<Float32Type>::call::<f32>(
                        &raw const set,
                        initializer_list::of(&[-inf, inf]),
                        0,
                    ),
                    &FloatTyperTestDivideTestTestBodyClosure_2::<Float32Type>::call::<f32>(
                        &raw const set,
                        initializer_list::of(&[-inf, inf]),
                        0,
                    ),
                    TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone),
                ),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/compiler/turboshaft/turboshaft-typer-unittest.cc".as_ptr(),
                        339,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        FloatTyperTest::<Float32Type>::destroy(this as *mut FloatTyperTest<Float32Type>);
    }
}

impl FloatTyperTestDivideTest<Float64Type> {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        FloatTyperTest::<Float64Type>::construct(this as *mut FloatTyperTest<Float64Type>);
        *(this as *mut *const rt::Table) = rt::table!(FLOAT_TYPER_TEST_DIVIDE_TEST_FLOAT64_TYPE_VTABLE);
    }

    pub unsafe fn test_body(this: *mut Self) {
        let mut constant =
            FloatTyperTestDivideTestTestBodyClosure::<Float64Type> { _empty: 0, _of: std::marker::PhantomData };
        let mut set =
            FloatTyperTestDivideTestTestBodyClosure_2::<Float64Type> { this_: this, _of: std::marker::PhantomData };
        let mut range =
            FloatTyperTestDivideTestTestBodyClosure_3::<Float64Type> { this_: this, _of: std::marker::PhantomData };
        let nan = FloatTypeSpecial::NaN as u32;
        let mz = FloatTypeSpecial::MinusZero as u32;
        let inf: f64 = f64::INFINITY;
        {
            let unused_tmp_array_for_use_macro: [Use; 4] = [
                Use::new::<Slices<Float64Type>>(
                    &mut rt::scoped(Slices::<Float64Type>::new(initializer_list::<Float64Type>::new())).0,
                ),
                Use::new::<FloatTyperTestDivideTestTestBodyClosure<Float64Type>>(&raw mut constant),
                Use::new::<FloatTyperTestDivideTestTestBodyClosure_2<Float64Type>>(&raw mut set),
                Use::new::<FloatTyperTestDivideTestTestBodyClosure_3<Float64Type>>(&raw mut range),
            ];
        }
        // 0 / x
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_le_float_type::<64>(
                &raw mut gtest_ar,
                c"Set({0}, kNaN | kMZ)".as_ptr(),
                c"FloatOperationTyper<TestFixture::Bits>::Divide( Constant(0.0), T::Any(), this->zone())".as_ptr(),
                &FloatTyperTestDivideTestTestBodyClosure_2::<Float64Type>::call::<f64>(
                    &raw const set,
                    initializer_list::<f64>::of(&[0.0]),
                    FloatTypeSpecial::NaN as u32 | FloatTypeSpecial::MinusZero as u32,
                ),
                &FloatOperationTyper::<64>::divide(
                    &FloatTyperTestDivideTestTestBodyClosure::<Float64Type>::call::<f64>(&raw const constant, 0.0),
                    &Float64Type::any(FloatTypeSpecial::NaN as u32 | FloatTypeSpecial::MinusZero as u32),
                    TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone),
                ),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/compiler/turboshaft/turboshaft-typer-unittest.cc".as_ptr(),
                        299,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_le_float_type::<64>(
                &raw mut gtest_ar,
                c"Set({0}, kNaN | kMZ)".as_ptr(),
                c"FloatOperationTyper<TestFixture::Bits>::Divide( T::MinusZero(), T::Any(), this->zone())".as_ptr(),
                &FloatTyperTestDivideTestTestBodyClosure_2::<Float64Type>::call::<f64>(
                    &raw const set,
                    initializer_list::<f64>::of(&[0.0]),
                    FloatTypeSpecial::NaN as u32 | FloatTypeSpecial::MinusZero as u32,
                ),
                &FloatOperationTyper::<64>::divide(
                    &Float64Type::minus_zero::<{ Float64Type::KIND as u8 }>(),
                    &Float64Type::any(FloatTypeSpecial::NaN as u32 | FloatTypeSpecial::MinusZero as u32),
                    TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone),
                ),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/compiler/turboshaft/turboshaft-typer-unittest.cc".as_ptr(),
                        300,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_le_float_type::<64>(
                &raw mut gtest_ar,
                c"Constant(0)".as_ptr(),
                c"FloatOperationTyper<TestFixture::Bits>::Divide( Constant(0.0), Range(0.001, inf), this->zone())"
                    .as_ptr(),
                &FloatTyperTestDivideTestTestBodyClosure::<Float64Type>::call::<f64>(&raw const constant, 0.0),
                &FloatOperationTyper::<64>::divide(
                    &FloatTyperTestDivideTestTestBodyClosure::<Float64Type>::call::<f64>(&raw const constant, 0.0),
                    &FloatTyperTestDivideTestTestBodyClosure_3::<Float64Type>::call::<f64>(
                        &raw const range,
                        0.001,
                        inf,
                        0,
                    ),
                    TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone),
                ),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/compiler/turboshaft/turboshaft-typer-unittest.cc".as_ptr(),
                        301,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_le_float_type::<64>(
                &raw mut gtest_ar,
                c"T::MinusZero()".as_ptr(),
                c"FloatOperationTyper<TestFixture::Bits>::Divide( T::MinusZero(), Range(0.001, inf), this->zone())"
                    .as_ptr(),
                &Float64Type::minus_zero::<{ Float64Type::KIND as u8 }>(),
                &FloatOperationTyper::<64>::divide(
                    &Float64Type::minus_zero::<{ Float64Type::KIND as u8 }>(),
                    &FloatTyperTestDivideTestTestBodyClosure_3::<Float64Type>::call::<f64>(
                        &raw const range,
                        0.001,
                        inf,
                        0,
                    ),
                    TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone),
                ),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/compiler/turboshaft/turboshaft-typer-unittest.cc".as_ptr(),
                        302,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_le_float_type::<64>(
                &raw mut gtest_ar,
                c"T::MinusZero()".as_ptr(),
                c"FloatOperationTyper<TestFixture::Bits>::Divide( Constant(0.0), Range(-inf, -0.001), this->zone())"
                    .as_ptr(),
                &Float64Type::minus_zero::<{ Float64Type::KIND as u8 }>(),
                &FloatOperationTyper::<64>::divide(
                    &FloatTyperTestDivideTestTestBodyClosure::<Float64Type>::call::<f64>(&raw const constant, 0.0),
                    &FloatTyperTestDivideTestTestBodyClosure_3::<Float64Type>::call::<f64>(
                        &raw const range,
                        -inf,
                        -0.001,
                        0,
                    ),
                    TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone),
                ),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/compiler/turboshaft/turboshaft-typer-unittest.cc".as_ptr(),
                        303,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_le_float_type::<64>(
                &raw mut gtest_ar,
                c"Constant(0)".as_ptr(),
                c"FloatOperationTyper<TestFixture::Bits>::Divide( T::MinusZero(), Range(-inf, -0.001), this->zone())"
                    .as_ptr(),
                &FloatTyperTestDivideTestTestBodyClosure::<Float64Type>::call::<f64>(&raw const constant, 0.0),
                &FloatOperationTyper::<64>::divide(
                    &Float64Type::minus_zero::<{ Float64Type::KIND as u8 }>(),
                    &FloatTyperTestDivideTestTestBodyClosure_3::<Float64Type>::call::<f64>(
                        &raw const range,
                        -inf,
                        -0.001,
                        0,
                    ),
                    TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone),
                ),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/compiler/turboshaft/turboshaft-typer-unittest.cc".as_ptr(),
                        304,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_le_float_type::<64>(
                &raw mut gtest_ar,
                c"Set({0}, kMZ)".as_ptr(),
                c"FloatOperationTyper<TestFixture::Bits>::Divide( Set({0.0}, kMZ), Constant(3), this->zone())".as_ptr(),
                &FloatTyperTestDivideTestTestBodyClosure_2::<Float64Type>::call::<f64>(
                    &raw const set,
                    initializer_list::<f64>::of(&[0.0]),
                    mz,
                ),
                &FloatOperationTyper::<64>::divide(
                    &FloatTyperTestDivideTestTestBodyClosure_2::<Float64Type>::call::<f64>(
                        &raw const set,
                        initializer_list::<f64>::of(&[0.0]),
                        mz,
                    ),
                    &FloatTyperTestDivideTestTestBodyClosure::<Float64Type>::call::<f64>(&raw const constant, 3.0),
                    TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone),
                ),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/compiler/turboshaft/turboshaft-typer-unittest.cc".as_ptr(),
                        305,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_le_float_type::<64>(
                &raw mut gtest_ar,
                c"Set({0.0}, kNaN | kMZ)".as_ptr(),
                c"FloatOperationTyper<TestFixture::Bits>::Divide( Set({0.0}), Set({-2.5, 0.0, 1.5}), this->zone())"
                    .as_ptr(),
                &FloatTyperTestDivideTestTestBodyClosure_2::<Float64Type>::call::<f64>(
                    &raw const set,
                    initializer_list::<f64>::of(&[0.0]),
                    FloatTypeSpecial::NaN as u32 | FloatTypeSpecial::MinusZero as u32,
                ),
                &FloatOperationTyper::<64>::divide(
                    &FloatTyperTestDivideTestTestBodyClosure_2::<Float64Type>::call::<f64>(
                        &raw const set,
                        initializer_list::<f64>::of(&[0.0]),
                        0,
                    ),
                    &FloatTyperTestDivideTestTestBodyClosure_2::<Float64Type>::call::<f64>(
                        &raw const set,
                        initializer_list::<f64>::of(&[-2.5, 0.0, 1.5]),
                        0,
                    ),
                    TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone),
                ),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/compiler/turboshaft/turboshaft-typer-unittest.cc".as_ptr(),
                        306,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_le_float_type::<64>(&raw mut gtest_ar, c"Set({0.0}, kNaN | kMZ)".as_ptr(), c"FloatOperationTyper<TestFixture::Bits>::Divide( Set({0.0}, kMZ), Set({-2.5, 0.0, 1.5}), this->zone())".as_ptr(), &FloatTyperTestDivideTestTestBodyClosure_2::<Float64Type>::call::<f64>(&raw const set, initializer_list::<f64>::of(&[0.0]), FloatTypeSpecial::NaN as u32 | FloatTypeSpecial::MinusZero as u32), &FloatOperationTyper::<64>::divide(&FloatTyperTestDivideTestTestBodyClosure_2::<Float64Type>::call::<f64>(&raw const set, initializer_list::<f64>::of(&[0.0]), mz), &FloatTyperTestDivideTestTestBodyClosure_2::<Float64Type>::call::<f64>(&raw const set, initializer_list::<f64>::of(&[-2.5, 0.0, 1.5]), 0), TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone)));
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/compiler/turboshaft/turboshaft-typer-unittest.cc".as_ptr(),
                        307,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_le_float_type::<64>(
                &raw mut gtest_ar,
                c"Set({0.0}, kNaN)".as_ptr(),
                c"FloatOperationTyper<TestFixture::Bits>::Divide( Set({0.0}), Set({1.5}, kMZ), this->zone())".as_ptr(),
                &FloatTyperTestDivideTestTestBodyClosure_2::<Float64Type>::call::<f64>(
                    &raw const set,
                    initializer_list::<f64>::of(&[0.0]),
                    nan,
                ),
                &FloatOperationTyper::<64>::divide(
                    &FloatTyperTestDivideTestTestBodyClosure_2::<Float64Type>::call::<f64>(
                        &raw const set,
                        initializer_list::<f64>::of(&[0.0]),
                        0,
                    ),
                    &FloatTyperTestDivideTestTestBodyClosure_2::<Float64Type>::call::<f64>(
                        &raw const set,
                        initializer_list::<f64>::of(&[1.5]),
                        mz,
                    ),
                    TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone),
                ),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/compiler/turboshaft/turboshaft-typer-unittest.cc".as_ptr(),
                        308,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_le_float_type::<64>(
                &raw mut gtest_ar,
                c"Set({0.0}, kNaN | kMZ)".as_ptr(),
                c"FloatOperationTyper<TestFixture::Bits>::Divide( Set({0.0}, kMZ), Set({1.5}, kMZ), this->zone())"
                    .as_ptr(),
                &FloatTyperTestDivideTestTestBodyClosure_2::<Float64Type>::call::<f64>(
                    &raw const set,
                    initializer_list::<f64>::of(&[0.0]),
                    FloatTypeSpecial::NaN as u32 | FloatTypeSpecial::MinusZero as u32,
                ),
                &FloatOperationTyper::<64>::divide(
                    &FloatTyperTestDivideTestTestBodyClosure_2::<Float64Type>::call::<f64>(
                        &raw const set,
                        initializer_list::<f64>::of(&[0.0]),
                        mz,
                    ),
                    &FloatTyperTestDivideTestTestBodyClosure_2::<Float64Type>::call::<f64>(
                        &raw const set,
                        initializer_list::<f64>::of(&[1.5]),
                        mz,
                    ),
                    TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone),
                ),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/compiler/turboshaft/turboshaft-typer-unittest.cc".as_ptr(),
                        309,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        // x / 0
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_le_float_type::<64>(
                &raw mut gtest_ar,
                c"Constant(inf)".as_ptr(),
                c"FloatOperationTyper<TestFixture::Bits>::Divide( Constant(1.0), Constant(0), this->zone())".as_ptr(),
                &FloatTyperTestDivideTestTestBodyClosure::<Float64Type>::call::<f64>(&raw const constant, inf),
                &FloatOperationTyper::<64>::divide(
                    &FloatTyperTestDivideTestTestBodyClosure::<Float64Type>::call::<f64>(&raw const constant, 1.0),
                    &FloatTyperTestDivideTestTestBodyClosure::<Float64Type>::call::<f64>(&raw const constant, 0.0),
                    TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone),
                ),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/compiler/turboshaft/turboshaft-typer-unittest.cc".as_ptr(),
                        312,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_le_float_type::<64>(
                &raw mut gtest_ar,
                c"Constant(-inf)".as_ptr(),
                c"FloatOperationTyper<TestFixture::Bits>::Divide( Constant(1.0), T::MinusZero(), this->zone())"
                    .as_ptr(),
                &FloatTyperTestDivideTestTestBodyClosure::<Float64Type>::call::<f64>(&raw const constant, -inf),
                &FloatOperationTyper::<64>::divide(
                    &FloatTyperTestDivideTestTestBodyClosure::<Float64Type>::call::<f64>(&raw const constant, 1.0),
                    &Float64Type::minus_zero::<{ Float64Type::KIND as u8 }>(),
                    TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone),
                ),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/compiler/turboshaft/turboshaft-typer-unittest.cc".as_ptr(),
                        313,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_le_float_type::<64>(
                &raw mut gtest_ar,
                c"Constant(inf)".as_ptr(),
                c"FloatOperationTyper<TestFixture::Bits>::Divide( Constant(inf), Constant(0), this->zone())".as_ptr(),
                &FloatTyperTestDivideTestTestBodyClosure::<Float64Type>::call::<f64>(&raw const constant, inf),
                &FloatOperationTyper::<64>::divide(
                    &FloatTyperTestDivideTestTestBodyClosure::<Float64Type>::call::<f64>(&raw const constant, inf),
                    &FloatTyperTestDivideTestTestBodyClosure::<Float64Type>::call::<f64>(&raw const constant, 0.0),
                    TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone),
                ),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/compiler/turboshaft/turboshaft-typer-unittest.cc".as_ptr(),
                        314,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_le_float_type::<64>(
                &raw mut gtest_ar,
                c"Constant(-inf)".as_ptr(),
                c"FloatOperationTyper<TestFixture::Bits>::Divide( Constant(inf), T::MinusZero(), this->zone())"
                    .as_ptr(),
                &FloatTyperTestDivideTestTestBodyClosure::<Float64Type>::call::<f64>(&raw const constant, -inf),
                &FloatOperationTyper::<64>::divide(
                    &FloatTyperTestDivideTestTestBodyClosure::<Float64Type>::call::<f64>(&raw const constant, inf),
                    &Float64Type::minus_zero::<{ Float64Type::KIND as u8 }>(),
                    TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone),
                ),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/compiler/turboshaft/turboshaft-typer-unittest.cc".as_ptr(),
                        315,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_le_float_type::<64>(
                &raw mut gtest_ar,
                c"Constant(-inf)".as_ptr(),
                c"FloatOperationTyper<TestFixture::Bits>::Divide( Constant(-1.0), Constant(0), this->zone())".as_ptr(),
                &FloatTyperTestDivideTestTestBodyClosure::<Float64Type>::call::<f64>(&raw const constant, -inf),
                &FloatOperationTyper::<64>::divide(
                    &FloatTyperTestDivideTestTestBodyClosure::<Float64Type>::call::<f64>(&raw const constant, -1.0),
                    &FloatTyperTestDivideTestTestBodyClosure::<Float64Type>::call::<f64>(&raw const constant, 0.0),
                    TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone),
                ),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/compiler/turboshaft/turboshaft-typer-unittest.cc".as_ptr(),
                        316,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_le_float_type::<64>(
                &raw mut gtest_ar,
                c"Constant(inf)".as_ptr(),
                c"FloatOperationTyper<TestFixture::Bits>::Divide( Constant(-1.0), T::MinusZero(), this->zone())"
                    .as_ptr(),
                &FloatTyperTestDivideTestTestBodyClosure::<Float64Type>::call::<f64>(&raw const constant, inf),
                &FloatOperationTyper::<64>::divide(
                    &FloatTyperTestDivideTestTestBodyClosure::<Float64Type>::call::<f64>(&raw const constant, -1.0),
                    &Float64Type::minus_zero::<{ Float64Type::KIND as u8 }>(),
                    TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone),
                ),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/compiler/turboshaft/turboshaft-typer-unittest.cc".as_ptr(),
                        317,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_le_float_type::<64>(
                &raw mut gtest_ar,
                c"Constant(-inf)".as_ptr(),
                c"FloatOperationTyper<TestFixture::Bits>::Divide( Constant(-inf), Constant(0), this->zone())".as_ptr(),
                &FloatTyperTestDivideTestTestBodyClosure::<Float64Type>::call::<f64>(&raw const constant, -inf),
                &FloatOperationTyper::<64>::divide(
                    &FloatTyperTestDivideTestTestBodyClosure::<Float64Type>::call::<f64>(&raw const constant, -inf),
                    &FloatTyperTestDivideTestTestBodyClosure::<Float64Type>::call::<f64>(&raw const constant, 0.0),
                    TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone),
                ),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/compiler/turboshaft/turboshaft-typer-unittest.cc".as_ptr(),
                        318,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_le_float_type::<64>(
                &raw mut gtest_ar,
                c"Constant(inf)".as_ptr(),
                c"FloatOperationTyper<TestFixture::Bits>::Divide( Constant(-inf), T::MinusZero(), this->zone())"
                    .as_ptr(),
                &FloatTyperTestDivideTestTestBodyClosure::<Float64Type>::call::<f64>(&raw const constant, inf),
                &FloatOperationTyper::<64>::divide(
                    &FloatTyperTestDivideTestTestBodyClosure::<Float64Type>::call::<f64>(&raw const constant, -inf),
                    &Float64Type::minus_zero::<{ Float64Type::KIND as u8 }>(),
                    TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone),
                ),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/compiler/turboshaft/turboshaft-typer-unittest.cc".as_ptr(),
                        319,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_le_float_type::<64>(
                &raw mut gtest_ar,
                c"Set({-inf, inf})".as_ptr(),
                c"FloatOperationTyper<TestFixture::Bits>::Divide( Constant(1.5), Set({0.0}, kMZ), this->zone())"
                    .as_ptr(),
                &FloatTyperTestDivideTestTestBodyClosure_2::<Float64Type>::call::<f64>(
                    &raw const set,
                    initializer_list::of(&[-inf, inf]),
                    0,
                ),
                &FloatOperationTyper::<64>::divide(
                    &FloatTyperTestDivideTestTestBodyClosure::<Float64Type>::call::<f64>(&raw const constant, 1.5),
                    &FloatTyperTestDivideTestTestBodyClosure_2::<Float64Type>::call::<f64>(
                        &raw const set,
                        initializer_list::<f64>::of(&[0.0]),
                        mz,
                    ),
                    TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone),
                ),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/compiler/turboshaft/turboshaft-typer-unittest.cc".as_ptr(),
                        320,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_le_float_type::<64>(
                &raw mut gtest_ar,
                c"Set({-inf, inf})".as_ptr(),
                c"FloatOperationTyper<TestFixture::Bits>::Divide( Constant(-1.5), Set({0.0}, kMZ), this->zone())"
                    .as_ptr(),
                &FloatTyperTestDivideTestTestBodyClosure_2::<Float64Type>::call::<f64>(
                    &raw const set,
                    initializer_list::of(&[-inf, inf]),
                    0,
                ),
                &FloatOperationTyper::<64>::divide(
                    &FloatTyperTestDivideTestTestBodyClosure::<Float64Type>::call::<f64>(&raw const constant, -1.5),
                    &FloatTyperTestDivideTestTestBodyClosure_2::<Float64Type>::call::<f64>(
                        &raw const set,
                        initializer_list::<f64>::of(&[0.0]),
                        mz,
                    ),
                    TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone),
                ),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/compiler/turboshaft/turboshaft-typer-unittest.cc".as_ptr(),
                        321,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_le_float_type::<64>(
                &raw mut gtest_ar,
                c"Set({-inf, inf}, kNaN)".as_ptr(),
                c"FloatOperationTyper<TestFixture::Bits>::Divide( Set({1.5}, kMZ), Set({0.0}, kMZ), this->zone())"
                    .as_ptr(),
                &FloatTyperTestDivideTestTestBodyClosure_2::<Float64Type>::call::<f64>(
                    &raw const set,
                    initializer_list::of(&[-inf, inf]),
                    nan,
                ),
                &FloatOperationTyper::<64>::divide(
                    &FloatTyperTestDivideTestTestBodyClosure_2::<Float64Type>::call::<f64>(
                        &raw const set,
                        initializer_list::<f64>::of(&[1.5]),
                        mz,
                    ),
                    &FloatTyperTestDivideTestTestBodyClosure_2::<Float64Type>::call::<f64>(
                        &raw const set,
                        initializer_list::<f64>::of(&[0.0]),
                        mz,
                    ),
                    TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone),
                ),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/compiler/turboshaft/turboshaft-typer-unittest.cc".as_ptr(),
                        322,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_le_float_type::<64>(
                &raw mut gtest_ar,
                c"Set({-inf, inf}, kNaN)".as_ptr(),
                c"FloatOperationTyper<TestFixture::Bits>::Divide( Set({-1.5}, kMZ), Set({0.0}, kMZ), this->zone())"
                    .as_ptr(),
                &FloatTyperTestDivideTestTestBodyClosure_2::<Float64Type>::call::<f64>(
                    &raw const set,
                    initializer_list::of(&[-inf, inf]),
                    nan,
                ),
                &FloatOperationTyper::<64>::divide(
                    &FloatTyperTestDivideTestTestBodyClosure_2::<Float64Type>::call::<f64>(
                        &raw const set,
                        initializer_list::<f64>::of(&[-1.5]),
                        mz,
                    ),
                    &FloatTyperTestDivideTestTestBodyClosure_2::<Float64Type>::call::<f64>(
                        &raw const set,
                        initializer_list::<f64>::of(&[0.0]),
                        mz,
                    ),
                    TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone),
                ),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/compiler/turboshaft/turboshaft-typer-unittest.cc".as_ptr(),
                        323,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        // 0 / 0
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_le_float_type::<64>(
                &raw mut gtest_ar,
                c"T::NaN()".as_ptr(),
                c"FloatOperationTyper<TestFixture::Bits>::Divide( Constant(0), Constant(0), this->zone())".as_ptr(),
                &Float64Type::nan::<{ Float64Type::KIND as u8 }>(),
                &FloatOperationTyper::<64>::divide(
                    &FloatTyperTestDivideTestTestBodyClosure::<Float64Type>::call::<f64>(&raw const constant, 0.0),
                    &FloatTyperTestDivideTestTestBodyClosure::<Float64Type>::call::<f64>(&raw const constant, 0.0),
                    TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone),
                ),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/compiler/turboshaft/turboshaft-typer-unittest.cc".as_ptr(),
                        326,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_le_float_type::<64>(
                &raw mut gtest_ar,
                c"T::NaN()".as_ptr(),
                c"FloatOperationTyper<TestFixture::Bits>::Divide( Constant(0), T::MinusZero(), this->zone())".as_ptr(),
                &Float64Type::nan::<{ Float64Type::KIND as u8 }>(),
                &FloatOperationTyper::<64>::divide(
                    &FloatTyperTestDivideTestTestBodyClosure::<Float64Type>::call::<f64>(&raw const constant, 0.0),
                    &Float64Type::minus_zero::<{ Float64Type::KIND as u8 }>(),
                    TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone),
                ),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/compiler/turboshaft/turboshaft-typer-unittest.cc".as_ptr(),
                        327,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_le_float_type::<64>(
                &raw mut gtest_ar,
                c"T::NaN()".as_ptr(),
                c"FloatOperationTyper<TestFixture::Bits>::Divide( T::MinusZero(), Constant(0), this->zone())".as_ptr(),
                &Float64Type::nan::<{ Float64Type::KIND as u8 }>(),
                &FloatOperationTyper::<64>::divide(
                    &Float64Type::minus_zero::<{ Float64Type::KIND as u8 }>(),
                    &FloatTyperTestDivideTestTestBodyClosure::<Float64Type>::call::<f64>(&raw const constant, 0.0),
                    TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone),
                ),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/compiler/turboshaft/turboshaft-typer-unittest.cc".as_ptr(),
                        328,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_le_float_type::<64>(
                &raw mut gtest_ar,
                c"T::NaN()".as_ptr(),
                c"FloatOperationTyper<TestFixture::Bits>::Divide( T::MinusZero(), T::MinusZero(), this->zone())"
                    .as_ptr(),
                &Float64Type::nan::<{ Float64Type::KIND as u8 }>(),
                &FloatOperationTyper::<64>::divide(
                    &Float64Type::minus_zero::<{ Float64Type::KIND as u8 }>(),
                    &Float64Type::minus_zero::<{ Float64Type::KIND as u8 }>(),
                    TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone),
                ),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/compiler/turboshaft/turboshaft-typer-unittest.cc".as_ptr(),
                        329,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_le_float_type::<64>(
                &raw mut gtest_ar,
                c"Set({0}, kNaN | kMZ)".as_ptr(),
                c"FloatOperationTyper<TestFixture::Bits>::Divide( Set({0}, kMZ), Set({1}, kMZ), this->zone())".as_ptr(),
                &FloatTyperTestDivideTestTestBodyClosure_2::<Float64Type>::call::<f64>(
                    &raw const set,
                    initializer_list::<f64>::of(&[0.0]),
                    FloatTypeSpecial::NaN as u32 | FloatTypeSpecial::MinusZero as u32,
                ),
                &FloatOperationTyper::<64>::divide(
                    &FloatTyperTestDivideTestTestBodyClosure_2::<Float64Type>::call::<f64>(
                        &raw const set,
                        initializer_list::<f64>::of(&[0.0]),
                        mz,
                    ),
                    &FloatTyperTestDivideTestTestBodyClosure_2::<Float64Type>::call::<f64>(
                        &raw const set,
                        initializer_list::<f64>::of(&[1.0]),
                        mz,
                    ),
                    TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone),
                ),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/compiler/turboshaft/turboshaft-typer-unittest.cc".as_ptr(),
                        330,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        // inf / inf
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_le_float_type::<64>(
                &raw mut gtest_ar,
                c"T::NaN()".as_ptr(),
                c"FloatOperationTyper<TestFixture::Bits>::Divide( Constant(inf), Constant(inf), this->zone())".as_ptr(),
                &Float64Type::nan::<{ Float64Type::KIND as u8 }>(),
                &FloatOperationTyper::<64>::divide(
                    &FloatTyperTestDivideTestTestBodyClosure::<Float64Type>::call::<f64>(&raw const constant, inf),
                    &FloatTyperTestDivideTestTestBodyClosure::<Float64Type>::call::<f64>(&raw const constant, inf),
                    TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone),
                ),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/compiler/turboshaft/turboshaft-typer-unittest.cc".as_ptr(),
                        333,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_le_float_type::<64>(
                &raw mut gtest_ar,
                c"T::NaN()".as_ptr(),
                c"FloatOperationTyper<TestFixture::Bits>::Divide( Constant(inf), Constant(-inf), this->zone())"
                    .as_ptr(),
                &Float64Type::nan::<{ Float64Type::KIND as u8 }>(),
                &FloatOperationTyper::<64>::divide(
                    &FloatTyperTestDivideTestTestBodyClosure::<Float64Type>::call::<f64>(&raw const constant, inf),
                    &FloatTyperTestDivideTestTestBodyClosure::<Float64Type>::call::<f64>(&raw const constant, -inf),
                    TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone),
                ),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/compiler/turboshaft/turboshaft-typer-unittest.cc".as_ptr(),
                        334,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_le_float_type::<64>(
                &raw mut gtest_ar,
                c"T::NaN()".as_ptr(),
                c"FloatOperationTyper<TestFixture::Bits>::Divide( Constant(-inf), Constant(inf), this->zone())"
                    .as_ptr(),
                &Float64Type::nan::<{ Float64Type::KIND as u8 }>(),
                &FloatOperationTyper::<64>::divide(
                    &FloatTyperTestDivideTestTestBodyClosure::<Float64Type>::call::<f64>(&raw const constant, -inf),
                    &FloatTyperTestDivideTestTestBodyClosure::<Float64Type>::call::<f64>(&raw const constant, inf),
                    TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone),
                ),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/compiler/turboshaft/turboshaft-typer-unittest.cc".as_ptr(),
                        335,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_le_float_type::<64>(
                &raw mut gtest_ar,
                c"T::NaN()".as_ptr(),
                c"FloatOperationTyper<TestFixture::Bits>::Divide( Constant(-inf), Constant(-inf), this->zone())"
                    .as_ptr(),
                &Float64Type::nan::<{ Float64Type::KIND as u8 }>(),
                &FloatOperationTyper::<64>::divide(
                    &FloatTyperTestDivideTestTestBodyClosure::<Float64Type>::call::<f64>(&raw const constant, -inf),
                    &FloatTyperTestDivideTestTestBodyClosure::<Float64Type>::call::<f64>(&raw const constant, -inf),
                    TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone),
                ),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/compiler/turboshaft/turboshaft-typer-unittest.cc".as_ptr(),
                        336,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_le_float_type::<64>(
                &raw mut gtest_ar,
                c"T::NaN()".as_ptr(),
                c"FloatOperationTyper<TestFixture::Bits>::Divide( Set({-inf, inf}), Constant(inf), this->zone())"
                    .as_ptr(),
                &Float64Type::nan::<{ Float64Type::KIND as u8 }>(),
                &FloatOperationTyper::<64>::divide(
                    &FloatTyperTestDivideTestTestBodyClosure_2::<Float64Type>::call::<f64>(
                        &raw const set,
                        initializer_list::of(&[-inf, inf]),
                        0,
                    ),
                    &FloatTyperTestDivideTestTestBodyClosure::<Float64Type>::call::<f64>(&raw const constant, inf),
                    TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone),
                ),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/compiler/turboshaft/turboshaft-typer-unittest.cc".as_ptr(),
                        337,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_le_float_type::<64>(
                &raw mut gtest_ar,
                c"T::NaN()".as_ptr(),
                c"FloatOperationTyper<TestFixture::Bits>::Divide( Set({-inf, inf}), Constant(-inf), this->zone())"
                    .as_ptr(),
                &Float64Type::nan::<{ Float64Type::KIND as u8 }>(),
                &FloatOperationTyper::<64>::divide(
                    &FloatTyperTestDivideTestTestBodyClosure_2::<Float64Type>::call::<f64>(
                        &raw const set,
                        initializer_list::of(&[-inf, inf]),
                        0,
                    ),
                    &FloatTyperTestDivideTestTestBodyClosure::<Float64Type>::call::<f64>(&raw const constant, -inf),
                    TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone),
                ),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/compiler/turboshaft/turboshaft-typer-unittest.cc".as_ptr(),
                        338,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_le_float_type::<64>(
                &raw mut gtest_ar,
                c"T::NaN()".as_ptr(),
                c"FloatOperationTyper<TestFixture::Bits>::Divide( Set({-inf, inf}), Set({-inf, inf}), this->zone())"
                    .as_ptr(),
                &Float64Type::nan::<{ Float64Type::KIND as u8 }>(),
                &FloatOperationTyper::<64>::divide(
                    &FloatTyperTestDivideTestTestBodyClosure_2::<Float64Type>::call::<f64>(
                        &raw const set,
                        initializer_list::of(&[-inf, inf]),
                        0,
                    ),
                    &FloatTyperTestDivideTestTestBodyClosure_2::<Float64Type>::call::<f64>(
                        &raw const set,
                        initializer_list::of(&[-inf, inf]),
                        0,
                    ),
                    TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone),
                ),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/compiler/turboshaft/turboshaft-typer-unittest.cc".as_ptr(),
                        339,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        FloatTyperTest::<Float64Type>::destroy(this as *mut FloatTyperTest<Float64Type>);
    }
}

pub static FLOAT_TYPER_TEST_DIVIDE_TEST_FLOAT32_TYPE_VTABLE: rt::Const<(
    rt::VTable<FloatTyperTestDivideTestVtable<Float32Type>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: FloatTyperTestDivideTestVtable::<Float32Type> {
        destroy: FloatTyperTestDivideTest::<Float32Type>::destroy,
        delete: |p0| unsafe {
            FloatTyperTestDivideTest::<Float32Type>::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: FloatTyperTestDivideTest::<Float32Type>::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        _of: std::marker::PhantomData,
    },
},));

pub static FLOAT_TYPER_TEST_DIVIDE_TEST_FLOAT64_TYPE_VTABLE: rt::Const<(
    rt::VTable<FloatTyperTestDivideTestVtable<Float64Type>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: FloatTyperTestDivideTestVtable::<Float64Type> {
        destroy: FloatTyperTestDivideTest::<Float64Type>::destroy,
        delete: |p0| unsafe {
            FloatTyperTestDivideTest::<Float64Type>::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: FloatTyperTestDivideTest::<Float64Type>::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        _of: std::marker::PhantomData,
    },
},));

impl FloatTyperTestSetWithSpecialsAndOverflowTest<Float32Type> {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        FloatTyperTest::<Float32Type>::construct(this as *mut FloatTyperTest<Float32Type>);
        *(this as *mut *const rt::Table) =
            rt::table!(FLOAT_TYPER_TEST_SET_WITH_SPECIALS_AND_OVERFLOW_TEST_FLOAT32_TYPE_VTABLE);
    }

    pub unsafe fn test_body(this: *mut Self) {
        let mut constant = FloatTyperTestSetWithSpecialsAndOverflowTestTestBodyClosure_2::<Float32Type> {
            _empty: 0,
            _of: std::marker::PhantomData,
        };
        let mut set = FloatTyperTestSetWithSpecialsAndOverflowTestTestBodyClosure_3::<Float32Type> {
            this_: this,
            _of: std::marker::PhantomData,
        };
        let mut range = FloatTyperTestSetWithSpecialsAndOverflowTestTestBodyClosure::<Float32Type> {
            this_: this,
            _of: std::marker::PhantomData,
        };
        let nan_2 = NAN_V_32;
        {
            let unused_tmp_array_for_use_macro: [Use; 4] = [
                Use::new::<Slices<Float32Type>>(
                    &mut rt::scoped(Slices::<Float32Type>::new(initializer_list::<Float32Type>::new())).0,
                ),
                Use::new::<FloatTyperTestSetWithSpecialsAndOverflowTestTestBodyClosure_2<Float32Type>>(
                    &raw mut constant,
                ),
                Use::new::<FloatTyperTestSetWithSpecialsAndOverflowTestTestBodyClosure_3<Float32Type>>(&raw mut set),
                Use::new::<FloatTyperTestSetWithSpecialsAndOverflowTestTestBodyClosure<Float32Type>>(&raw mut range),
            ];
        }
        // 1. Set with NaN, -0.0, duplicate values, and out-of-order floats.
        {
            rt::scoped!(vector<f32, allocator<f32>>, raw_elements = vector::<f32, allocator<f32>>::from_initializer_list(initializer_list::of(&[nan_2, 42.0f64 as f32, -0.0f64 as f32, -5.0f64 as f32, nan_2, -0.0f64 as f32, 42.0f64 as f32])));
            let result = FloatOperationTyper::<32>::set(
                &mut rt::scoped(vector::<f32, allocator<f32>>::new_copy(&raw const raw_elements)).0,
                0,
                TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone),
            );
            {
                rt::scoped!(
                    AssertionResultExpectation,
                    gtest_are_ = AssertionResultExpectation {
                        assertion_result: AssertionResult::from_bool(Float32Type::has_nan(&raw const result)),
                        expected_result: true
                    }
                );
                if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                    {
                        rt::temp!(t, Message);
                        rt::temp!(t_2, string);
                        rt::temp!(t_3, AssertHelper);
                        Message::construct(t.p());
                        let a = t.live() as *const Message;
                        AssertHelper::construct_string_view(
                            t_3.p(),
                            TestPartResultType::NonFatalFailure,
                            string_view::of(c"../../test/unittests/compiler/turboshaft/turboshaft-typer-unittest.cc"),
                            356,
                            string::to_string_view({
                                get_bool_assertion_failure_message(
                                    t_2.p(),
                                    &raw const gtest_are_.assertion_result,
                                    c"result.has_nan()".as_ptr(),
                                    c"false".as_ptr(),
                                    c"true".as_ptr(),
                                );
                                t_2.live()
                            }),
                        );
                        AssertHelper::assign(t_3.live(), a);
                    }
                }
            }
            {
                rt::scoped!(
                    AssertionResultExpectation,
                    gtest_are_ = AssertionResultExpectation {
                        assertion_result: AssertionResult::from_bool(Float32Type::has_minus_zero(&raw const result)),
                        expected_result: true
                    }
                );
                if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                    {
                        rt::temp!(t, Message);
                        rt::temp!(t_2, string);
                        rt::temp!(t_3, AssertHelper);
                        Message::construct(t.p());
                        let a = t.live() as *const Message;
                        AssertHelper::construct_string_view(
                            t_3.p(),
                            TestPartResultType::NonFatalFailure,
                            string_view::of(c"../../test/unittests/compiler/turboshaft/turboshaft-typer-unittest.cc"),
                            357,
                            string::to_string_view({
                                get_bool_assertion_failure_message(
                                    t_2.p(),
                                    &raw const gtest_are_.assertion_result,
                                    c"result.has_minus_zero()".as_ptr(),
                                    c"false".as_ptr(),
                                    c"true".as_ptr(),
                                );
                                t_2.live()
                            }),
                        );
                        AssertHelper::assign(t_3.live(), a);
                    }
                }
            }
            {
                rt::scoped!(
                    AssertionResultExpectation,
                    gtest_are_ = AssertionResultExpectation {
                        assertion_result: AssertionResult::from_bool(Float32Type::contains(
                            &raw const result,
                            42.0f64 as f32
                        )),
                        expected_result: true
                    }
                );
                if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                    {
                        rt::temp!(t, Message);
                        rt::temp!(t_2, string);
                        rt::temp!(t_3, AssertHelper);
                        Message::construct(t.p());
                        let a = t.live() as *const Message;
                        AssertHelper::construct_string_view(
                            t_3.p(),
                            TestPartResultType::NonFatalFailure,
                            string_view::of(c"../../test/unittests/compiler/turboshaft/turboshaft-typer-unittest.cc"),
                            358,
                            string::to_string_view({
                                get_bool_assertion_failure_message(
                                    t_2.p(),
                                    &raw const gtest_are_.assertion_result,
                                    c"result.Contains(static_cast<float_t>(42.0))".as_ptr(),
                                    c"false".as_ptr(),
                                    c"true".as_ptr(),
                                );
                                t_2.live()
                            }),
                        );
                        AssertHelper::assign(t_3.live(), a);
                    }
                }
            }
            {
                rt::scoped!(
                    AssertionResultExpectation,
                    gtest_are_ = AssertionResultExpectation {
                        assertion_result: AssertionResult::from_bool(Float32Type::contains(
                            &raw const result,
                            -5.0f64 as f32
                        )),
                        expected_result: true
                    }
                );
                if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                    {
                        rt::temp!(t, Message);
                        rt::temp!(t_2, string);
                        rt::temp!(t_3, AssertHelper);
                        Message::construct(t.p());
                        let a = t.live() as *const Message;
                        AssertHelper::construct_string_view(
                            t_3.p(),
                            TestPartResultType::NonFatalFailure,
                            string_view::of(c"../../test/unittests/compiler/turboshaft/turboshaft-typer-unittest.cc"),
                            359,
                            string::to_string_view({
                                get_bool_assertion_failure_message(
                                    t_2.p(),
                                    &raw const gtest_are_.assertion_result,
                                    c"result.Contains(static_cast<float_t>(-5.0))".as_ptr(),
                                    c"false".as_ptr(),
                                    c"true".as_ptr(),
                                );
                                t_2.live()
                            }),
                        );
                        AssertHelper::assign(t_3.live(), a);
                    }
                }
            }
            {
                rt::scoped!(
                    AssertionResultExpectation,
                    gtest_are_ = AssertionResultExpectation {
                        assertion_result: AssertionResult::from_bool(Float32Type::contains(
                            &raw const result,
                            0.0f64 as f32
                        )),
                        expected_result: false
                    }
                );
                if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                    {
                        rt::temp!(t, Message);
                        rt::temp!(t_2, string);
                        rt::temp!(t_3, AssertHelper);
                        Message::construct(t.p());
                        let a = t.live() as *const Message;
                        AssertHelper::construct_string_view(
                            t_3.p(),
                            TestPartResultType::NonFatalFailure,
                            string_view::of(c"../../test/unittests/compiler/turboshaft/turboshaft-typer-unittest.cc"),
                            360,
                            string::to_string_view({
                                get_bool_assertion_failure_message(
                                    t_2.p(),
                                    &raw const gtest_are_.assertion_result,
                                    c"result.Contains(static_cast<float_t>(0.0))".as_ptr(),
                                    c"true".as_ptr(),
                                    c"false".as_ptr(),
                                );
                                t_2.live()
                            }),
                        );
                        AssertHelper::assign(t_3.live(), a);
                    }
                }
            }
            {
                rt::scoped!(
                    AssertionResultExpectation,
                    gtest_are_ = AssertionResultExpectation {
                        assertion_result: AssertionResult::from_bool(Float32Type::contains(
                            &raw const result,
                            1.0f64 as f32
                        )),
                        expected_result: false
                    }
                );
                if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                    {
                        rt::temp!(t, Message);
                        rt::temp!(t_2, string);
                        rt::temp!(t_3, AssertHelper);
                        Message::construct(t.p());
                        let a = t.live() as *const Message;
                        AssertHelper::construct_string_view(
                            t_3.p(),
                            TestPartResultType::NonFatalFailure,
                            string_view::of(c"../../test/unittests/compiler/turboshaft/turboshaft-typer-unittest.cc"),
                            361,
                            string::to_string_view({
                                get_bool_assertion_failure_message(
                                    t_2.p(),
                                    &raw const gtest_are_.assertion_result,
                                    c"result.Contains(static_cast<float_t>(1.0))".as_ptr(),
                                    c"true".as_ptr(),
                                    c"false".as_ptr(),
                                );
                                t_2.live()
                            }),
                        );
                        AssertHelper::assign(t_3.live(), a);
                    }
                }
            }
        }
        // 2. Set with only NaN and -0.0.
        {
            rt::scoped!(vector<f32, allocator<f32>>, raw_elements = vector::<f32, allocator<f32>>::from_initializer_list(initializer_list::of(&[nan_2, -0.0f64 as f32, nan_2])));
            let result = FloatOperationTyper::<32>::set(
                &mut rt::scoped(vector::<f32, allocator<f32>>::new_copy(&raw const raw_elements)).0,
                0,
                TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone),
            );
            {
                rt::scoped!(
                    AssertionResultExpectation,
                    gtest_are_ = AssertionResultExpectation {
                        assertion_result: AssertionResult::from_bool(Float32Type::is_only_special_values(
                            &raw const result
                        )),
                        expected_result: true
                    }
                );
                if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                    {
                        rt::temp!(t, Message);
                        rt::temp!(t_2, string);
                        rt::temp!(t_3, AssertHelper);
                        Message::construct(t.p());
                        let a = t.live() as *const Message;
                        AssertHelper::construct_string_view(
                            t_3.p(),
                            TestPartResultType::NonFatalFailure,
                            string_view::of(c"../../test/unittests/compiler/turboshaft/turboshaft-typer-unittest.cc"),
                            369,
                            string::to_string_view({
                                get_bool_assertion_failure_message(
                                    t_2.p(),
                                    &raw const gtest_are_.assertion_result,
                                    c"result.is_only_special_values()".as_ptr(),
                                    c"false".as_ptr(),
                                    c"true".as_ptr(),
                                );
                                t_2.live()
                            }),
                        );
                        AssertHelper::assign(t_3.live(), a);
                    }
                }
            }
            {
                rt::scoped!(
                    AssertionResultExpectation,
                    gtest_are_ = AssertionResultExpectation {
                        assertion_result: AssertionResult::from_bool(Float32Type::has_nan(&raw const result)),
                        expected_result: true
                    }
                );
                if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                    {
                        rt::temp!(t, Message);
                        rt::temp!(t_2, string);
                        rt::temp!(t_3, AssertHelper);
                        Message::construct(t.p());
                        let a = t.live() as *const Message;
                        AssertHelper::construct_string_view(
                            t_3.p(),
                            TestPartResultType::NonFatalFailure,
                            string_view::of(c"../../test/unittests/compiler/turboshaft/turboshaft-typer-unittest.cc"),
                            370,
                            string::to_string_view({
                                get_bool_assertion_failure_message(
                                    t_2.p(),
                                    &raw const gtest_are_.assertion_result,
                                    c"result.has_nan()".as_ptr(),
                                    c"false".as_ptr(),
                                    c"true".as_ptr(),
                                );
                                t_2.live()
                            }),
                        );
                        AssertHelper::assign(t_3.live(), a);
                    }
                }
            }
            {
                rt::scoped!(
                    AssertionResultExpectation,
                    gtest_are_ = AssertionResultExpectation {
                        assertion_result: AssertionResult::from_bool(Float32Type::has_minus_zero(&raw const result)),
                        expected_result: true
                    }
                );
                if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                    {
                        rt::temp!(t, Message);
                        rt::temp!(t_2, string);
                        rt::temp!(t_3, AssertHelper);
                        Message::construct(t.p());
                        let a = t.live() as *const Message;
                        AssertHelper::construct_string_view(
                            t_3.p(),
                            TestPartResultType::NonFatalFailure,
                            string_view::of(c"../../test/unittests/compiler/turboshaft/turboshaft-typer-unittest.cc"),
                            371,
                            string::to_string_view({
                                get_bool_assertion_failure_message(
                                    t_2.p(),
                                    &raw const gtest_are_.assertion_result,
                                    c"result.has_minus_zero()".as_ptr(),
                                    c"false".as_ptr(),
                                    c"true".as_ptr(),
                                );
                                t_2.live()
                            }),
                        );
                        AssertHelper::assign(t_3.live(), a);
                    }
                }
            }
        }
        // 3. Set with elements exceeding kMaxSetSize -> converts to Range.
        {
            rt::scoped!(vector<f32, allocator<f32>>, raw_elements = vector::<f32, allocator<f32>>::new());
            for i in 0..FLOAT_TYPE_MAX_SET_SIZE + 5 {
                vector::<f32, allocator<f32>>::push_back_move(&raw mut raw_elements, (i * 10) as f32);
            }
            let result = FloatOperationTyper::<32>::set(
                &mut rt::scoped(vector::<f32, allocator<f32>>::new_copy(&raw const raw_elements)).0,
                0,
                TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone),
            );
            {
                rt::scoped!(
                    AssertionResultExpectation,
                    gtest_are_ = AssertionResultExpectation {
                        assertion_result: AssertionResult::from_bool(Float32Type::is_range(&raw const result)),
                        expected_result: true
                    }
                );
                if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                    {
                        rt::temp!(t, Message);
                        rt::temp!(t_2, string);
                        rt::temp!(t_3, AssertHelper);
                        Message::construct(t.p());
                        let a = t.live() as *const Message;
                        AssertHelper::construct_string_view(
                            t_3.p(),
                            TestPartResultType::NonFatalFailure,
                            string_view::of(c"../../test/unittests/compiler/turboshaft/turboshaft-typer-unittest.cc"),
                            382,
                            string::to_string_view({
                                get_bool_assertion_failure_message(
                                    t_2.p(),
                                    &raw const gtest_are_.assertion_result,
                                    c"result.is_range()".as_ptr(),
                                    c"false".as_ptr(),
                                    c"true".as_ptr(),
                                );
                                t_2.live()
                            }),
                        );
                        AssertHelper::assign(t_3.live(), a);
                    }
                }
            }
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::compare::<f32, f32>(
                    &raw mut gtest_ar,
                    c"result.range_min()".as_ptr(),
                    c"static_cast<float_t>(0.0)".as_ptr(),
                    &Float32Type::range_min(&raw const result),
                    &(0.0f64 as f32),
                );
                let _gtest_ar = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t, Message);
                        rt::temp!(t_2, AssertHelper);
                        Message::construct(t.p());
                        let a = t.live() as *const Message;
                        AssertHelper::construct(
                            t_2.p(),
                            TestPartResultType::NonFatalFailure,
                            c"../../test/unittests/compiler/turboshaft/turboshaft-typer-unittest.cc".as_ptr(),
                            383,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::compare::<f32, f32>(
                    &raw mut gtest_ar,
                    c"result.range_max()".as_ptr(),
                    c"static_cast<float_t>((T::kMaxSetSize + 4) * 10)".as_ptr(),
                    &Float32Type::range_max(&raw const result),
                    &(((FLOAT_TYPE_MAX_SET_SIZE + 4) * 10) as f32),
                );
                let _gtest_ar = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t, Message);
                        rt::temp!(t_2, AssertHelper);
                        Message::construct(t.p());
                        let a = t.live() as *const Message;
                        AssertHelper::construct(
                            t_2.p(),
                            TestPartResultType::NonFatalFailure,
                            c"../../test/unittests/compiler/turboshaft/turboshaft-typer-unittest.cc".as_ptr(),
                            385,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
            {
                rt::scoped!(
                    AssertionResultExpectation,
                    gtest_are_ = AssertionResultExpectation {
                        assertion_result: AssertionResult::from_bool(Float32Type::contains(
                            &raw const result,
                            20.0f64 as f32
                        )),
                        expected_result: true
                    }
                );
                if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                    {
                        rt::temp!(t, Message);
                        rt::temp!(t_2, string);
                        rt::temp!(t_3, AssertHelper);
                        Message::construct(t.p());
                        let a = t.live() as *const Message;
                        AssertHelper::construct_string_view(
                            t_3.p(),
                            TestPartResultType::NonFatalFailure,
                            string_view::of(c"../../test/unittests/compiler/turboshaft/turboshaft-typer-unittest.cc"),
                            386,
                            string::to_string_view({
                                get_bool_assertion_failure_message(
                                    t_2.p(),
                                    &raw const gtest_are_.assertion_result,
                                    c"result.Contains(static_cast<float_t>(20.0))".as_ptr(),
                                    c"false".as_ptr(),
                                    c"true".as_ptr(),
                                );
                                t_2.live()
                            }),
                        );
                        AssertHelper::assign(t_3.live(), a);
                    }
                }
            }
            {
                rt::scoped!(
                    AssertionResultExpectation,
                    gtest_are_ = AssertionResultExpectation {
                        assertion_result: AssertionResult::from_bool(Float32Type::contains(
                            &raw const result,
                            15.0f64 as f32
                        )),
                        expected_result: true
                    }
                );
                if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                    {
                        rt::temp!(t, Message);
                        rt::temp!(t_2, string);
                        rt::temp!(t_3, AssertHelper);
                        Message::construct(t.p());
                        let a = t.live() as *const Message;
                        AssertHelper::construct_string_view(
                            t_3.p(),
                            TestPartResultType::NonFatalFailure,
                            string_view::of(c"../../test/unittests/compiler/turboshaft/turboshaft-typer-unittest.cc"),
                            387,
                            string::to_string_view({
                                get_bool_assertion_failure_message(
                                    t_2.p(),
                                    &raw const gtest_are_.assertion_result,
                                    c"result.Contains(static_cast<float_t>(15.0))".as_ptr(),
                                    c"false".as_ptr(),
                                    c"true".as_ptr(),
                                );
                                t_2.live()
                            }),
                        );
                        AssertHelper::assign(t_3.live(), a);
                    }
                }
            }
        }
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        FloatTyperTest::<Float32Type>::destroy(this as *mut FloatTyperTest<Float32Type>);
    }
}

impl FloatTyperTestSetWithSpecialsAndOverflowTest<Float64Type> {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        FloatTyperTest::<Float64Type>::construct(this as *mut FloatTyperTest<Float64Type>);
        *(this as *mut *const rt::Table) =
            rt::table!(FLOAT_TYPER_TEST_SET_WITH_SPECIALS_AND_OVERFLOW_TEST_FLOAT64_TYPE_VTABLE);
    }

    pub unsafe fn test_body(this: *mut Self) {
        let mut constant = FloatTyperTestSetWithSpecialsAndOverflowTestTestBodyClosure_2::<Float64Type> {
            _empty: 0,
            _of: std::marker::PhantomData,
        };
        let mut set = FloatTyperTestSetWithSpecialsAndOverflowTestTestBodyClosure_3::<Float64Type> {
            this_: this,
            _of: std::marker::PhantomData,
        };
        let mut range = FloatTyperTestSetWithSpecialsAndOverflowTestTestBodyClosure::<Float64Type> {
            this_: this,
            _of: std::marker::PhantomData,
        };
        let nan_2 = NAN_V_64;
        {
            let unused_tmp_array_for_use_macro: [Use; 4] = [
                Use::new::<Slices<Float64Type>>(
                    &mut rt::scoped(Slices::<Float64Type>::new(initializer_list::<Float64Type>::new())).0,
                ),
                Use::new::<FloatTyperTestSetWithSpecialsAndOverflowTestTestBodyClosure_2<Float64Type>>(
                    &raw mut constant,
                ),
                Use::new::<FloatTyperTestSetWithSpecialsAndOverflowTestTestBodyClosure_3<Float64Type>>(&raw mut set),
                Use::new::<FloatTyperTestSetWithSpecialsAndOverflowTestTestBodyClosure<Float64Type>>(&raw mut range),
            ];
        }
        // 1. Set with NaN, -0.0, duplicate values, and out-of-order floats.
        {
            rt::scoped!(vector<f64, allocator<f64>>, raw_elements = vector::<f64, allocator<f64>>::from_initializer_list(initializer_list::of(&[nan_2, 42.0, -0.0, -5.0, nan_2, -0.0, 42.0])));
            let result = FloatOperationTyper::<64>::set(
                &mut rt::scoped(vector::<f64, allocator<f64>>::new_copy(&raw const raw_elements)).0,
                0,
                TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone),
            );
            {
                rt::scoped!(
                    AssertionResultExpectation,
                    gtest_are_ = AssertionResultExpectation {
                        assertion_result: AssertionResult::from_bool(Float64Type::has_nan(&raw const result)),
                        expected_result: true
                    }
                );
                if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                    {
                        rt::temp!(t, Message);
                        rt::temp!(t_2, string);
                        rt::temp!(t_3, AssertHelper);
                        Message::construct(t.p());
                        let a = t.live() as *const Message;
                        AssertHelper::construct_string_view(
                            t_3.p(),
                            TestPartResultType::NonFatalFailure,
                            string_view::of(c"../../test/unittests/compiler/turboshaft/turboshaft-typer-unittest.cc"),
                            356,
                            string::to_string_view({
                                get_bool_assertion_failure_message(
                                    t_2.p(),
                                    &raw const gtest_are_.assertion_result,
                                    c"result.has_nan()".as_ptr(),
                                    c"false".as_ptr(),
                                    c"true".as_ptr(),
                                );
                                t_2.live()
                            }),
                        );
                        AssertHelper::assign(t_3.live(), a);
                    }
                }
            }
            {
                rt::scoped!(
                    AssertionResultExpectation,
                    gtest_are_ = AssertionResultExpectation {
                        assertion_result: AssertionResult::from_bool(Float64Type::has_minus_zero(&raw const result)),
                        expected_result: true
                    }
                );
                if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                    {
                        rt::temp!(t, Message);
                        rt::temp!(t_2, string);
                        rt::temp!(t_3, AssertHelper);
                        Message::construct(t.p());
                        let a = t.live() as *const Message;
                        AssertHelper::construct_string_view(
                            t_3.p(),
                            TestPartResultType::NonFatalFailure,
                            string_view::of(c"../../test/unittests/compiler/turboshaft/turboshaft-typer-unittest.cc"),
                            357,
                            string::to_string_view({
                                get_bool_assertion_failure_message(
                                    t_2.p(),
                                    &raw const gtest_are_.assertion_result,
                                    c"result.has_minus_zero()".as_ptr(),
                                    c"false".as_ptr(),
                                    c"true".as_ptr(),
                                );
                                t_2.live()
                            }),
                        );
                        AssertHelper::assign(t_3.live(), a);
                    }
                }
            }
            {
                rt::scoped!(
                    AssertionResultExpectation,
                    gtest_are_ = AssertionResultExpectation {
                        assertion_result: AssertionResult::from_bool(Float64Type::contains(&raw const result, 42.0)),
                        expected_result: true
                    }
                );
                if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                    {
                        rt::temp!(t, Message);
                        rt::temp!(t_2, string);
                        rt::temp!(t_3, AssertHelper);
                        Message::construct(t.p());
                        let a = t.live() as *const Message;
                        AssertHelper::construct_string_view(
                            t_3.p(),
                            TestPartResultType::NonFatalFailure,
                            string_view::of(c"../../test/unittests/compiler/turboshaft/turboshaft-typer-unittest.cc"),
                            358,
                            string::to_string_view({
                                get_bool_assertion_failure_message(
                                    t_2.p(),
                                    &raw const gtest_are_.assertion_result,
                                    c"result.Contains(static_cast<float_t>(42.0))".as_ptr(),
                                    c"false".as_ptr(),
                                    c"true".as_ptr(),
                                );
                                t_2.live()
                            }),
                        );
                        AssertHelper::assign(t_3.live(), a);
                    }
                }
            }
            {
                rt::scoped!(
                    AssertionResultExpectation,
                    gtest_are_ = AssertionResultExpectation {
                        assertion_result: AssertionResult::from_bool(Float64Type::contains(&raw const result, -5.0)),
                        expected_result: true
                    }
                );
                if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                    {
                        rt::temp!(t, Message);
                        rt::temp!(t_2, string);
                        rt::temp!(t_3, AssertHelper);
                        Message::construct(t.p());
                        let a = t.live() as *const Message;
                        AssertHelper::construct_string_view(
                            t_3.p(),
                            TestPartResultType::NonFatalFailure,
                            string_view::of(c"../../test/unittests/compiler/turboshaft/turboshaft-typer-unittest.cc"),
                            359,
                            string::to_string_view({
                                get_bool_assertion_failure_message(
                                    t_2.p(),
                                    &raw const gtest_are_.assertion_result,
                                    c"result.Contains(static_cast<float_t>(-5.0))".as_ptr(),
                                    c"false".as_ptr(),
                                    c"true".as_ptr(),
                                );
                                t_2.live()
                            }),
                        );
                        AssertHelper::assign(t_3.live(), a);
                    }
                }
            }
            {
                rt::scoped!(
                    AssertionResultExpectation,
                    gtest_are_ = AssertionResultExpectation {
                        assertion_result: AssertionResult::from_bool(Float64Type::contains(&raw const result, 0.0)),
                        expected_result: false
                    }
                );
                if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                    {
                        rt::temp!(t, Message);
                        rt::temp!(t_2, string);
                        rt::temp!(t_3, AssertHelper);
                        Message::construct(t.p());
                        let a = t.live() as *const Message;
                        AssertHelper::construct_string_view(
                            t_3.p(),
                            TestPartResultType::NonFatalFailure,
                            string_view::of(c"../../test/unittests/compiler/turboshaft/turboshaft-typer-unittest.cc"),
                            360,
                            string::to_string_view({
                                get_bool_assertion_failure_message(
                                    t_2.p(),
                                    &raw const gtest_are_.assertion_result,
                                    c"result.Contains(static_cast<float_t>(0.0))".as_ptr(),
                                    c"true".as_ptr(),
                                    c"false".as_ptr(),
                                );
                                t_2.live()
                            }),
                        );
                        AssertHelper::assign(t_3.live(), a);
                    }
                }
            }
            {
                rt::scoped!(
                    AssertionResultExpectation,
                    gtest_are_ = AssertionResultExpectation {
                        assertion_result: AssertionResult::from_bool(Float64Type::contains(&raw const result, 1.0)),
                        expected_result: false
                    }
                );
                if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                    {
                        rt::temp!(t, Message);
                        rt::temp!(t_2, string);
                        rt::temp!(t_3, AssertHelper);
                        Message::construct(t.p());
                        let a = t.live() as *const Message;
                        AssertHelper::construct_string_view(
                            t_3.p(),
                            TestPartResultType::NonFatalFailure,
                            string_view::of(c"../../test/unittests/compiler/turboshaft/turboshaft-typer-unittest.cc"),
                            361,
                            string::to_string_view({
                                get_bool_assertion_failure_message(
                                    t_2.p(),
                                    &raw const gtest_are_.assertion_result,
                                    c"result.Contains(static_cast<float_t>(1.0))".as_ptr(),
                                    c"true".as_ptr(),
                                    c"false".as_ptr(),
                                );
                                t_2.live()
                            }),
                        );
                        AssertHelper::assign(t_3.live(), a);
                    }
                }
            }
        }
        // 2. Set with only NaN and -0.0.
        {
            rt::scoped!(vector<f64, allocator<f64>>, raw_elements = vector::<f64, allocator<f64>>::from_initializer_list(initializer_list::of(&[nan_2, -0.0, nan_2])));
            let result = FloatOperationTyper::<64>::set(
                &mut rt::scoped(vector::<f64, allocator<f64>>::new_copy(&raw const raw_elements)).0,
                0,
                TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone),
            );
            {
                rt::scoped!(
                    AssertionResultExpectation,
                    gtest_are_ = AssertionResultExpectation {
                        assertion_result: AssertionResult::from_bool(Float64Type::is_only_special_values(
                            &raw const result
                        )),
                        expected_result: true
                    }
                );
                if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                    {
                        rt::temp!(t, Message);
                        rt::temp!(t_2, string);
                        rt::temp!(t_3, AssertHelper);
                        Message::construct(t.p());
                        let a = t.live() as *const Message;
                        AssertHelper::construct_string_view(
                            t_3.p(),
                            TestPartResultType::NonFatalFailure,
                            string_view::of(c"../../test/unittests/compiler/turboshaft/turboshaft-typer-unittest.cc"),
                            369,
                            string::to_string_view({
                                get_bool_assertion_failure_message(
                                    t_2.p(),
                                    &raw const gtest_are_.assertion_result,
                                    c"result.is_only_special_values()".as_ptr(),
                                    c"false".as_ptr(),
                                    c"true".as_ptr(),
                                );
                                t_2.live()
                            }),
                        );
                        AssertHelper::assign(t_3.live(), a);
                    }
                }
            }
            {
                rt::scoped!(
                    AssertionResultExpectation,
                    gtest_are_ = AssertionResultExpectation {
                        assertion_result: AssertionResult::from_bool(Float64Type::has_nan(&raw const result)),
                        expected_result: true
                    }
                );
                if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                    {
                        rt::temp!(t, Message);
                        rt::temp!(t_2, string);
                        rt::temp!(t_3, AssertHelper);
                        Message::construct(t.p());
                        let a = t.live() as *const Message;
                        AssertHelper::construct_string_view(
                            t_3.p(),
                            TestPartResultType::NonFatalFailure,
                            string_view::of(c"../../test/unittests/compiler/turboshaft/turboshaft-typer-unittest.cc"),
                            370,
                            string::to_string_view({
                                get_bool_assertion_failure_message(
                                    t_2.p(),
                                    &raw const gtest_are_.assertion_result,
                                    c"result.has_nan()".as_ptr(),
                                    c"false".as_ptr(),
                                    c"true".as_ptr(),
                                );
                                t_2.live()
                            }),
                        );
                        AssertHelper::assign(t_3.live(), a);
                    }
                }
            }
            {
                rt::scoped!(
                    AssertionResultExpectation,
                    gtest_are_ = AssertionResultExpectation {
                        assertion_result: AssertionResult::from_bool(Float64Type::has_minus_zero(&raw const result)),
                        expected_result: true
                    }
                );
                if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                    {
                        rt::temp!(t, Message);
                        rt::temp!(t_2, string);
                        rt::temp!(t_3, AssertHelper);
                        Message::construct(t.p());
                        let a = t.live() as *const Message;
                        AssertHelper::construct_string_view(
                            t_3.p(),
                            TestPartResultType::NonFatalFailure,
                            string_view::of(c"../../test/unittests/compiler/turboshaft/turboshaft-typer-unittest.cc"),
                            371,
                            string::to_string_view({
                                get_bool_assertion_failure_message(
                                    t_2.p(),
                                    &raw const gtest_are_.assertion_result,
                                    c"result.has_minus_zero()".as_ptr(),
                                    c"false".as_ptr(),
                                    c"true".as_ptr(),
                                );
                                t_2.live()
                            }),
                        );
                        AssertHelper::assign(t_3.live(), a);
                    }
                }
            }
        }
        // 3. Set with elements exceeding kMaxSetSize -> converts to Range.
        {
            rt::scoped!(vector<f64, allocator<f64>>, raw_elements = vector::<f64, allocator<f64>>::new());
            for i in 0..FLOAT_TYPE_MAX_SET_SIZE + 5 {
                vector::<f64, allocator<f64>>::push_back_move(&raw mut raw_elements, (i * 10) as f64);
            }
            let result = FloatOperationTyper::<64>::set(
                &mut rt::scoped(vector::<f64, allocator<f64>>::new_copy(&raw const raw_elements)).0,
                0,
                TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone),
            );
            {
                rt::scoped!(
                    AssertionResultExpectation,
                    gtest_are_ = AssertionResultExpectation {
                        assertion_result: AssertionResult::from_bool(Float64Type::is_range(&raw const result)),
                        expected_result: true
                    }
                );
                if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                    {
                        rt::temp!(t, Message);
                        rt::temp!(t_2, string);
                        rt::temp!(t_3, AssertHelper);
                        Message::construct(t.p());
                        let a = t.live() as *const Message;
                        AssertHelper::construct_string_view(
                            t_3.p(),
                            TestPartResultType::NonFatalFailure,
                            string_view::of(c"../../test/unittests/compiler/turboshaft/turboshaft-typer-unittest.cc"),
                            382,
                            string::to_string_view({
                                get_bool_assertion_failure_message(
                                    t_2.p(),
                                    &raw const gtest_are_.assertion_result,
                                    c"result.is_range()".as_ptr(),
                                    c"false".as_ptr(),
                                    c"true".as_ptr(),
                                );
                                t_2.live()
                            }),
                        );
                        AssertHelper::assign(t_3.live(), a);
                    }
                }
            }
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::compare::<f64, f64>(
                    &raw mut gtest_ar,
                    c"result.range_min()".as_ptr(),
                    c"static_cast<float_t>(0.0)".as_ptr(),
                    &Float64Type::range_min(&raw const result),
                    &0.0,
                );
                let _gtest_ar = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t, Message);
                        rt::temp!(t_2, AssertHelper);
                        Message::construct(t.p());
                        let a = t.live() as *const Message;
                        AssertHelper::construct(
                            t_2.p(),
                            TestPartResultType::NonFatalFailure,
                            c"../../test/unittests/compiler/turboshaft/turboshaft-typer-unittest.cc".as_ptr(),
                            383,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::compare::<f64, f64>(
                    &raw mut gtest_ar,
                    c"result.range_max()".as_ptr(),
                    c"static_cast<float_t>((T::kMaxSetSize + 4) * 10)".as_ptr(),
                    &Float64Type::range_max(&raw const result),
                    &(((FLOAT_TYPE_MAX_SET_SIZE + 4) * 10) as f64),
                );
                let _gtest_ar = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t, Message);
                        rt::temp!(t_2, AssertHelper);
                        Message::construct(t.p());
                        let a = t.live() as *const Message;
                        AssertHelper::construct(
                            t_2.p(),
                            TestPartResultType::NonFatalFailure,
                            c"../../test/unittests/compiler/turboshaft/turboshaft-typer-unittest.cc".as_ptr(),
                            385,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
            {
                rt::scoped!(
                    AssertionResultExpectation,
                    gtest_are_ = AssertionResultExpectation {
                        assertion_result: AssertionResult::from_bool(Float64Type::contains(&raw const result, 20.0)),
                        expected_result: true
                    }
                );
                if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                    {
                        rt::temp!(t, Message);
                        rt::temp!(t_2, string);
                        rt::temp!(t_3, AssertHelper);
                        Message::construct(t.p());
                        let a = t.live() as *const Message;
                        AssertHelper::construct_string_view(
                            t_3.p(),
                            TestPartResultType::NonFatalFailure,
                            string_view::of(c"../../test/unittests/compiler/turboshaft/turboshaft-typer-unittest.cc"),
                            386,
                            string::to_string_view({
                                get_bool_assertion_failure_message(
                                    t_2.p(),
                                    &raw const gtest_are_.assertion_result,
                                    c"result.Contains(static_cast<float_t>(20.0))".as_ptr(),
                                    c"false".as_ptr(),
                                    c"true".as_ptr(),
                                );
                                t_2.live()
                            }),
                        );
                        AssertHelper::assign(t_3.live(), a);
                    }
                }
            }
            {
                rt::scoped!(
                    AssertionResultExpectation,
                    gtest_are_ = AssertionResultExpectation {
                        assertion_result: AssertionResult::from_bool(Float64Type::contains(&raw const result, 15.0)),
                        expected_result: true
                    }
                );
                if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                    {
                        rt::temp!(t, Message);
                        rt::temp!(t_2, string);
                        rt::temp!(t_3, AssertHelper);
                        Message::construct(t.p());
                        let a = t.live() as *const Message;
                        AssertHelper::construct_string_view(
                            t_3.p(),
                            TestPartResultType::NonFatalFailure,
                            string_view::of(c"../../test/unittests/compiler/turboshaft/turboshaft-typer-unittest.cc"),
                            387,
                            string::to_string_view({
                                get_bool_assertion_failure_message(
                                    t_2.p(),
                                    &raw const gtest_are_.assertion_result,
                                    c"result.Contains(static_cast<float_t>(15.0))".as_ptr(),
                                    c"false".as_ptr(),
                                    c"true".as_ptr(),
                                );
                                t_2.live()
                            }),
                        );
                        AssertHelper::assign(t_3.live(), a);
                    }
                }
            }
        }
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        FloatTyperTest::<Float64Type>::destroy(this as *mut FloatTyperTest<Float64Type>);
    }
}

pub static FLOAT_TYPER_TEST_SET_WITH_SPECIALS_AND_OVERFLOW_TEST_FLOAT32_TYPE_VTABLE: rt::Const<(
    rt::VTable<FloatTyperTestSetWithSpecialsAndOverflowTestVtable<Float32Type>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: FloatTyperTestSetWithSpecialsAndOverflowTestVtable::<Float32Type> {
        destroy: FloatTyperTestSetWithSpecialsAndOverflowTest::<Float32Type>::destroy,
        delete: |p0| unsafe {
            FloatTyperTestSetWithSpecialsAndOverflowTest::<Float32Type>::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: FloatTyperTestSetWithSpecialsAndOverflowTest::<Float32Type>::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        _of: std::marker::PhantomData,
    },
},));

pub static FLOAT_TYPER_TEST_SET_WITH_SPECIALS_AND_OVERFLOW_TEST_FLOAT64_TYPE_VTABLE: rt::Const<(
    rt::VTable<FloatTyperTestSetWithSpecialsAndOverflowTestVtable<Float64Type>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: FloatTyperTestSetWithSpecialsAndOverflowTestVtable::<Float64Type> {
        destroy: FloatTyperTestSetWithSpecialsAndOverflowTest::<Float64Type>::destroy,
        delete: |p0| unsafe {
            FloatTyperTestSetWithSpecialsAndOverflowTest::<Float64Type>::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: FloatTyperTestSetWithSpecialsAndOverflowTest::<Float64Type>::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        _of: std::marker::PhantomData,
    },
},));
