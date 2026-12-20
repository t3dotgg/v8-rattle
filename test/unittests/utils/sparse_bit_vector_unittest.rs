// Copyright 2022 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/utils/sparse-bit-vector-unittest.cc

use crate::lib::memory::{
    UniquePtrSparseBitVectorTestConstructionAndIterationTest, UniquePtrSparseBitVectorTestContainsTest,
    UniquePtrSparseBitVectorTestRemoveTest, UniquePtrSparseBitVectorTestReuseEmptySegmentsTest, allocator, make_unique,
};
use crate::lib::string::{CharTraitsI8, basic_string};
use crate::lib::string_view::basic_string_view;
use crate::lib::tuple::{TupleI32I32I32_3, TupleI32I32I32_4, TupleI32I32I32_5, tuple};
use crate::lib::vector::VectorI32Allocator;
use crate::src::common::globals::MAX_INT;
use crate::src::utils::sparse_bit_vector::SparseBitVector;
use crate::src::zone::zone::Zone;
use crate::test_::unittests::copies::third_party::googletest::src::googlemock::include::gmock::gmock_matchers::{
    elements_are_i32, elements_are_i32_i32,
};
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::gtest::{
    cmp_helper_gt_usize_u32, cmp_helper_gt_usize_usize,
};
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::get_type_id_sparse_bit_vector_test;
use crate::test_::unittests::test_utils::{WithDefaultPlatformMixinVtable, WithZoneMixin};
use crate::third_party::googletest::src::googlemock::include::gmock::gmock_matchers::{
    ElementsAreMatcher, ElementsAreMatcherI32, PredicateFormatterFromMatcher, PredicateFormatterFromMatcherI32,
    elements_are, elements_are_2, elements_are_3, make_predicate_formatter_from_matcher_2,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    AssertHelper, EqHelper, Test, TestInfo, TestSetupShouldBeSpelledSetUp,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::{
    AssertionResult, AssertionResultExpectation,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_test_part::TestPartResultType;
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, SuiteApiResolver, TestFactoryBase, TestFactoryImplVtable,
};
use crate::third_party::googletest::src::googletest::src::gtest::{
    get_bool_assertion_failure_message, make_and_register_test_info,
};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SparseBitVectorBuilder {
    pub vector: SparseBitVector,
}

impl SparseBitVectorBuilder {
    #[inline]
    pub unsafe fn new(zone: *mut Zone) -> Self { Self { vector: SparseBitVector::new(zone) } }

    #[inline]
    pub unsafe fn add_i32_i32_i32(
        this: *mut Self,
        values: i32,
        values_2: i32,
        values_3: i32,
        values_4: i32,
        values_5: i32,
        values_6: i32,
        values_7: i32,
    ) -> *mut Self {
        SparseBitVector::add(&raw mut (*this).vector, values);
        SparseBitVector::add(&raw mut (*this).vector, values_2);
        SparseBitVector::add(&raw mut (*this).vector, values_3);
        SparseBitVector::add(&raw mut (*this).vector, values_4);
        SparseBitVector::add(&raw mut (*this).vector, values_5);
        SparseBitVector::add(&raw mut (*this).vector, values_6);
        SparseBitVector::add(&raw mut (*this).vector, values_7);
        this
    }

    #[inline]
    pub unsafe fn add_i32_i32(
        this: *mut Self,
        values: i32,
        values_2: i32,
        values_3: i32,
        values_4: i32,
        values_5: i32,
        values_6: i32,
    ) -> *mut Self {
        SparseBitVector::add(&raw mut (*this).vector, values);
        SparseBitVector::add(&raw mut (*this).vector, values_2);
        SparseBitVector::add(&raw mut (*this).vector, values_3);
        SparseBitVector::add(&raw mut (*this).vector, values_4);
        SparseBitVector::add(&raw mut (*this).vector, values_5);
        SparseBitVector::add(&raw mut (*this).vector, values_6);
        this
    }

    #[inline]
    pub unsafe fn add_i32(this: *mut Self, values: i32, values_2: i32, values_3: i32, values_4: i32) -> *mut Self {
        SparseBitVector::add(&raw mut (*this).vector, values);
        SparseBitVector::add(&raw mut (*this).vector, values_2);
        SparseBitVector::add(&raw mut (*this).vector, values_3);
        SparseBitVector::add(&raw mut (*this).vector, values_4);
        this
    }

    #[inline]
    pub unsafe fn add(this: *mut Self, values: i32, values_2: i32, values_3: i32) -> *mut Self {
        SparseBitVector::add(&raw mut (*this).vector, values);
        SparseBitVector::add(&raw mut (*this).vector, values_2);
        SparseBitVector::add(&raw mut (*this).vector, values_3);
        this
    }

    #[inline]
    pub unsafe fn remove(this: *mut Self, values: i32) -> *mut Self {
        SparseBitVector::remove(&raw mut (*this).vector, values);
        this
    }

    #[inline]
    pub unsafe fn to_std_vector(ret: *mut VectorI32Allocator, this: *const Self) {
        VectorI32Allocator::construct_with_first_first_sparse_bit_vector_iterator(
            ret,
            SparseBitVector::begin(&raw const (*this).vector),
            SparseBitVector::end(&raw const (*this).vector),
        );
    }

    #[inline]
    pub unsafe fn get(this: *mut Self) -> SparseBitVector { (*this).vector }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SparseBitVectorTest {
    pub base: WithZoneMixin<WithDefaultPlatformMixinVtable<Test>>,
}

impl SparseBitVectorTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithZoneMixin::<WithDefaultPlatformMixinVtable<Test>>::construct(
            this as *mut WithZoneMixin<WithDefaultPlatformMixinVtable<Test>>,
        );
        *(this as *mut *const rt::Table) = &raw const SPARSE_BIT_VECTOR_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithZoneMixin::<WithDefaultPlatformMixinVtable<Test>>::destroy(
            this as *mut WithZoneMixin<WithDefaultPlatformMixinVtable<Test>>,
        );
    }

    #[inline]
    pub unsafe fn b(this: *mut Self) -> SparseBitVectorBuilder {
        SparseBitVectorBuilder::new(WithZoneMixin::<WithDefaultPlatformMixinVtable<Test>>::zone(
            this as *mut WithZoneMixin<WithDefaultPlatformMixinVtable<Test>>,
        ))
    }

    #[inline]
    pub unsafe fn make_i32(
        this: *mut Self,
        values: i32,
        values_2: i32,
        values_3: i32,
        values_4: i32,
    ) -> SparseBitVector {
        SparseBitVectorBuilder::get(SparseBitVectorBuilder::add_i32(
            &mut Self::b(this),
            values,
            values_2,
            values_3,
            values_4,
        ))
    }

    #[inline]
    pub unsafe fn make(this: *mut Self, values: i32, values_2: i32, values_3: i32) -> SparseBitVector {
        SparseBitVectorBuilder::get(SparseBitVectorBuilder::add(&mut Self::b(this), values, values_2, values_3))
    }

    #[inline]
    pub unsafe fn vector_of_i32_i32_i32(
        ret: *mut VectorI32Allocator,
        this: *mut Self,
        values: i32,
        values_2: i32,
        values_3: i32,
        values_4: i32,
        values_5: i32,
        values_6: i32,
        values_7: i32,
    ) {
        SparseBitVectorBuilder::to_std_vector(
            ret,
            SparseBitVectorBuilder::add_i32_i32_i32(
                &mut Self::b(this),
                values,
                values_2,
                values_3,
                values_4,
                values_5,
                values_6,
                values_7,
            ),
        );
    }

    #[inline]
    pub unsafe fn vector_of_i32_i32(
        ret: *mut VectorI32Allocator,
        this: *mut Self,
        values: i32,
        values_2: i32,
        values_3: i32,
        values_4: i32,
        values_5: i32,
        values_6: i32,
    ) {
        SparseBitVectorBuilder::to_std_vector(
            ret,
            SparseBitVectorBuilder::add_i32_i32(
                &mut Self::b(this),
                values,
                values_2,
                values_3,
                values_4,
                values_5,
                values_6,
            ),
        );
    }

    #[inline]
    pub unsafe fn vector_of_i32(
        ret: *mut VectorI32Allocator,
        this: *mut Self,
        values: i32,
        values_2: i32,
        values_3: i32,
        values_4: i32,
    ) {
        SparseBitVectorBuilder::to_std_vector(
            ret,
            SparseBitVectorBuilder::add_i32(&mut Self::b(this), values, values_2, values_3, values_4),
        );
    }

    #[inline]
    pub unsafe fn vector_of(ret: *mut VectorI32Allocator, this: *mut Self, values: i32, values_2: i32, values_3: i32) {
        SparseBitVectorBuilder::to_std_vector(
            ret,
            SparseBitVectorBuilder::add(&mut Self::b(this), values, values_2, values_3),
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SparseBitVectorTestVtable {
    pub destroy: unsafe fn(*mut SparseBitVectorTest),
    pub delete: unsafe fn(*mut SparseBitVectorTest),
    pub set_up: unsafe fn(*mut SparseBitVectorTest),
    pub tear_down: unsafe fn(*mut SparseBitVectorTest),
    pub test_body: unsafe fn(*mut SparseBitVectorTest),
    pub setup: unsafe fn(*mut SparseBitVectorTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static SPARSE_BIT_VECTOR_TEST_VTABLE: rt::Const<(rt::VTable<SparseBitVectorTestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: SparseBitVectorTestVtable {
            destroy: SparseBitVectorTest::destroy,
            delete: |p0| unsafe {
                SparseBitVectorTest::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
            tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
            test_body: |p0| rt::pure_virtual(),
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SparseBitVectorTestConstructionAndIterationTest {
    pub base: SparseBitVectorTest,
}

impl SparseBitVectorTestConstructionAndIterationTest {
    pub unsafe fn test_body(this: *mut Self) {
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::temp!(t, VectorI32Allocator);
                PredicateFormatterFromMatcher::<ElementsAreMatcher<TupleI32I32I32_5>>::call::<
                    VectorI32Allocator,
                    ElementsAreMatcher<TupleI32I32I32_5>,
                    3,
                    (),
                >(
                    &raw mut gtest_ar,
                    &make_predicate_formatter_from_matcher_2::<ElementsAreMatcher<TupleI32I32I32_5>>(elements_are_i32(
                        0, 2, 4,
                    )),
                    c"VectorOf(0, 2, 4)".as_ptr(),
                    {
                        SparseBitVectorTest::vector_of(t.p(), this as *mut SparseBitVectorTest, 0, 2, 4);
                        t.live()
                    },
                );
            }
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/utils/sparse-bit-vector-unittest.cc".as_ptr(),
                        63,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::temp!(t, VectorI32Allocator);
                PredicateFormatterFromMatcher::<ElementsAreMatcher<TupleI32I32I32_4>>::call::<
                    VectorI32Allocator,
                    ElementsAreMatcher<TupleI32I32I32_4>,
                    4,
                    (),
                >(
                    &raw mut gtest_ar,
                    &make_predicate_formatter_from_matcher_2::<ElementsAreMatcher<TupleI32I32I32_4>>(
                        elements_are_i32_i32(2000, 6000, 8000, 10000),
                    ),
                    c"VectorOf(2000, 8000, 6000, 10000)".as_ptr(),
                    {
                        SparseBitVectorTest::vector_of_i32(
                            t.p(),
                            this as *mut SparseBitVectorTest,
                            2000,
                            8000,
                            6000,
                            10000,
                        );
                        t.live()
                    },
                );
            }
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/utils/sparse-bit-vector-unittest.cc".as_ptr(),
                        65,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::temp!(t, VectorI32Allocator);
                PredicateFormatterFromMatcher::<ElementsAreMatcher<TupleI32I32I32_5>>::call::<
                    VectorI32Allocator,
                    ElementsAreMatcher<TupleI32I32I32_5>,
                    3,
                    (),
                >(
                    &raw mut gtest_ar,
                    &make_predicate_formatter_from_matcher_2::<ElementsAreMatcher<TupleI32I32I32_5>>(elements_are_i32(
                        0, 2, 4,
                    )),
                    c"VectorOf(0, 2, 2, 0, 4, 2, 4)".as_ptr(),
                    {
                        SparseBitVectorTest::vector_of_i32_i32_i32(
                            t.p(),
                            this as *mut SparseBitVectorTest,
                            0,
                            2,
                            2,
                            0,
                            4,
                            2,
                            4,
                        );
                        t.live()
                    },
                );
            }
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/utils/sparse-bit-vector-unittest.cc".as_ptr(),
                        66,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::temp!(t, VectorI32Allocator);
                PredicateFormatterFromMatcher::<ElementsAreMatcher<TupleI32I32I32_3>>::call::<
                    VectorI32Allocator,
                    ElementsAreMatcher<TupleI32I32I32_3>,
                    6,
                    (),
                >(
                    &raw mut gtest_ar,
                    &make_predicate_formatter_from_matcher_2::<ElementsAreMatcher<TupleI32I32I32_3>>(elements_are_2::<
                        i32,
                    >(
                        7, 15, 31, 63, 127, 255,
                    )),
                    c"VectorOf(7, 15, 31, 63, 127, 255)".as_ptr(),
                    {
                        SparseBitVectorTest::vector_of_i32_i32(
                            t.p(),
                            this as *mut SparseBitVectorTest,
                            7,
                            15,
                            31,
                            63,
                            127,
                            255,
                        );
                        t.live()
                    },
                );
            }
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/utils/sparse-bit-vector-unittest.cc".as_ptr(),
                        68,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::temp!(t, VectorI32Allocator);
                PredicateFormatterFromMatcher::<ElementsAreMatcher<TupleI32I32I32_3>>::call::<
                    VectorI32Allocator,
                    ElementsAreMatcher<TupleI32I32I32_3>,
                    6,
                    (),
                >(
                    &raw mut gtest_ar,
                    &make_predicate_formatter_from_matcher_2::<ElementsAreMatcher<TupleI32I32I32_3>>(elements_are_2::<
                        i32,
                    >(
                        7, 15, 31, 63, 127, 255,
                    )),
                    c"VectorOf(255, 127, 63, 31, 15, 7)".as_ptr(),
                    {
                        SparseBitVectorTest::vector_of_i32_i32(
                            t.p(),
                            this as *mut SparseBitVectorTest,
                            255,
                            127,
                            63,
                            31,
                            15,
                            7,
                        );
                        t.live()
                    },
                );
            }
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/utils/sparse-bit-vector-unittest.cc".as_ptr(),
                        70,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }
}

pub static TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_test_info() {
    *TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrSparseBitVectorTestConstructionAndIterationTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"SparseBitVectorTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"ConstructionAndIteration".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/utils/sparse-bit-vector-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    62,
                );
                t_2.live()
            },
            get_type_id_sparse_bit_vector_test(),
            SuiteApiResolver::<SparseBitVectorTest>::get_set_up_case_or_suite(
                c"../../test/unittests/utils/sparse-bit-vector-unittest.cc".as_ptr(),
                62,
            ),
            SuiteApiResolver::<SparseBitVectorTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/utils/sparse-bit-vector-unittest.cc".as_ptr(),
                62,
            ),
            UniquePtrSparseBitVectorTestConstructionAndIterationTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<SparseBitVectorTestConstructionAndIterationTest>>(TestFactoryImplVtable::<SparseBitVectorTestConstructionAndIterationTest>::new_sparse_bit_vector_test_construction_and_iteration_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl SparseBitVectorTestConstructionAndIterationTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        SparseBitVectorTest::construct(this as *mut SparseBitVectorTest);
        *(this as *mut *const rt::Table) =
            &raw const SPARSE_BIT_VECTOR_TEST_CONSTRUCTION_AND_ITERATION_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { SparseBitVectorTest::destroy(this as *mut SparseBitVectorTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SparseBitVectorTestConstructionAndIterationTestVtable {
    pub destroy: unsafe fn(*mut SparseBitVectorTestConstructionAndIterationTest),
    pub delete: unsafe fn(*mut SparseBitVectorTestConstructionAndIterationTest),
    pub set_up: unsafe fn(*mut SparseBitVectorTestConstructionAndIterationTest),
    pub tear_down: unsafe fn(*mut SparseBitVectorTestConstructionAndIterationTest),
    pub test_body: unsafe fn(*mut SparseBitVectorTestConstructionAndIterationTest),
    pub setup: unsafe fn(*mut SparseBitVectorTestConstructionAndIterationTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static SPARSE_BIT_VECTOR_TEST_CONSTRUCTION_AND_ITERATION_TEST_VTABLE: rt::Const<(
    rt::VTable<SparseBitVectorTestConstructionAndIterationTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: SparseBitVectorTestConstructionAndIterationTestVtable {
        destroy: SparseBitVectorTestConstructionAndIterationTest::destroy,
        delete: |p0| unsafe {
            SparseBitVectorTestConstructionAndIterationTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: SparseBitVectorTestConstructionAndIterationTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SparseBitVectorTestContainsTest {
    pub base: SparseBitVectorTest,
}

impl SparseBitVectorTestContainsTest {
    pub unsafe fn test_body(this: *mut Self) {
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(SparseBitVector::contains(
                        &SparseBitVectorTest::make(this as *mut SparseBitVectorTest, 0, 2, 4),
                        0
                    )),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/utils/sparse-bit-vector-unittest.cc".as_ptr(),
                            __size: 56,
                            _of: std::marker::PhantomData,
                        },
                        74,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"Make(0, 2, 4).Contains(0)".as_ptr(),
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
                    assertion_result: AssertionResult::from_bool(SparseBitVector::contains(
                        &SparseBitVectorTest::make(this as *mut SparseBitVectorTest, 0, 2, 4),
                        1
                    )),
                    expected_result: false
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/utils/sparse-bit-vector-unittest.cc".as_ptr(),
                            __size: 56,
                            _of: std::marker::PhantomData,
                        },
                        75,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"Make(0, 2, 4).Contains(1)".as_ptr(),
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
                    assertion_result: AssertionResult::from_bool(SparseBitVector::contains(
                        &SparseBitVectorTest::make(this as *mut SparseBitVectorTest, 0, 2, 4),
                        2
                    )),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/utils/sparse-bit-vector-unittest.cc".as_ptr(),
                            __size: 56,
                            _of: std::marker::PhantomData,
                        },
                        76,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"Make(0, 2, 4).Contains(2)".as_ptr(),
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
                    assertion_result: AssertionResult::from_bool(SparseBitVector::contains(
                        &SparseBitVectorTest::make(this as *mut SparseBitVectorTest, 0, 2, 4),
                        3
                    )),
                    expected_result: false
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/utils/sparse-bit-vector-unittest.cc".as_ptr(),
                            __size: 56,
                            _of: std::marker::PhantomData,
                        },
                        77,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"Make(0, 2, 4).Contains(3)".as_ptr(),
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
                    assertion_result: AssertionResult::from_bool(SparseBitVector::contains(
                        &SparseBitVectorTest::make(this as *mut SparseBitVectorTest, 0, 2, 4),
                        4
                    )),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/utils/sparse-bit-vector-unittest.cc".as_ptr(),
                            __size: 56,
                            _of: std::marker::PhantomData,
                        },
                        78,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"Make(0, 2, 4).Contains(4)".as_ptr(),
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
                    assertion_result: AssertionResult::from_bool(SparseBitVector::contains(
                        &SparseBitVectorTest::make_i32(this as *mut SparseBitVectorTest, 2000, 8000, 6000, 10000),
                        6000
                    )),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/utils/sparse-bit-vector-unittest.cc".as_ptr(),
                            __size: 56,
                            _of: std::marker::PhantomData,
                        },
                        79,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"Make(2000, 8000, 6000, 10000).Contains(6000)".as_ptr(),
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

pub static SPARSE_BIT_VECTOR_TEST_CONTAINS_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_sparse_bit_vector_test_contains_test_test_info() {
    *SPARSE_BIT_VECTOR_TEST_CONTAINS_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrSparseBitVectorTestContainsTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"SparseBitVectorTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"Contains".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/utils/sparse-bit-vector-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    73,
                );
                t_2.live()
            },
            get_type_id_sparse_bit_vector_test(),
            SuiteApiResolver::<SparseBitVectorTest>::get_set_up_case_or_suite(
                c"../../test/unittests/utils/sparse-bit-vector-unittest.cc".as_ptr(),
                73,
            ),
            SuiteApiResolver::<SparseBitVectorTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/utils/sparse-bit-vector-unittest.cc".as_ptr(),
                73,
            ),
            UniquePtrSparseBitVectorTestContainsTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<SparseBitVectorTestContainsTest>>(
                    TestFactoryImplVtable::<SparseBitVectorTestContainsTest>::new_sparse_bit_vector_test_contains_test(
                    ),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl SparseBitVectorTestContainsTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        SparseBitVectorTest::construct(this as *mut SparseBitVectorTest);
        *(this as *mut *const rt::Table) =
            &raw const SPARSE_BIT_VECTOR_TEST_CONTAINS_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { SparseBitVectorTest::destroy(this as *mut SparseBitVectorTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SparseBitVectorTestContainsTestVtable {
    pub destroy: unsafe fn(*mut SparseBitVectorTestContainsTest),
    pub delete: unsafe fn(*mut SparseBitVectorTestContainsTest),
    pub set_up: unsafe fn(*mut SparseBitVectorTestContainsTest),
    pub tear_down: unsafe fn(*mut SparseBitVectorTestContainsTest),
    pub test_body: unsafe fn(*mut SparseBitVectorTestContainsTest),
    pub setup: unsafe fn(*mut SparseBitVectorTestContainsTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static SPARSE_BIT_VECTOR_TEST_CONTAINS_TEST_VTABLE: rt::Const<
    (rt::VTable<SparseBitVectorTestContainsTestVtable>,),
> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: SparseBitVectorTestContainsTestVtable {
        destroy: SparseBitVectorTestContainsTest::destroy,
        delete: |p0| unsafe {
            SparseBitVectorTestContainsTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: SparseBitVectorTestContainsTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SparseBitVectorTestRemoveTest {
    pub base: SparseBitVectorTest,
}

impl SparseBitVectorTestRemoveTest {
    pub unsafe fn test_body(this: *mut Self) {
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                let mut t = rt::room!(SparseBitVectorBuilder);
                rt::temp!(t_2, VectorI32Allocator);
                PredicateFormatterFromMatcher::<ElementsAreMatcherI32>::call::<
                    VectorI32Allocator,
                    ElementsAreMatcherI32,
                    2,
                    (),
                >(
                    &raw mut gtest_ar,
                    &make_predicate_formatter_from_matcher_2::<ElementsAreMatcherI32>(elements_are::<i32>(2, 4)),
                    c"B().Add(0, 2, 4).Remove(0).ToStdVector()".as_ptr(),
                    {
                        SparseBitVectorBuilder::to_std_vector(
                            t_2.p(),
                            SparseBitVectorBuilder::remove(
                                SparseBitVectorBuilder::add(
                                    {
                                        t = SparseBitVectorTest::b(this as *mut SparseBitVectorTest);
                                        &raw mut t
                                    },
                                    0,
                                    2,
                                    4,
                                ),
                                0,
                            ),
                        );
                        t_2.live()
                    },
                );
            }
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/utils/sparse-bit-vector-unittest.cc".as_ptr(),
                        83,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                let mut t = rt::room!(SparseBitVectorBuilder);
                rt::temp!(t_2, VectorI32Allocator);
                PredicateFormatterFromMatcher::<ElementsAreMatcher<TupleI32I32I32_5>>::call::<
                    VectorI32Allocator,
                    ElementsAreMatcher<TupleI32I32I32_5>,
                    3,
                    (),
                >(
                    &raw mut gtest_ar,
                    &make_predicate_formatter_from_matcher_2::<ElementsAreMatcher<TupleI32I32I32_5>>(elements_are_i32(
                        0, 2, 4,
                    )),
                    c"B().Add(0, 2, 4).Remove(1).ToStdVector()".as_ptr(),
                    {
                        SparseBitVectorBuilder::to_std_vector(
                            t_2.p(),
                            SparseBitVectorBuilder::remove(
                                SparseBitVectorBuilder::add(
                                    {
                                        t = SparseBitVectorTest::b(this as *mut SparseBitVectorTest);
                                        &raw mut t
                                    },
                                    0,
                                    2,
                                    4,
                                ),
                                1,
                            ),
                        );
                        t_2.live()
                    },
                );
            }
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/utils/sparse-bit-vector-unittest.cc".as_ptr(),
                        84,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                let mut t = rt::room!(SparseBitVectorBuilder);
                rt::temp!(t_2, VectorI32Allocator);
                PredicateFormatterFromMatcher::<ElementsAreMatcherI32>::call::<
                    VectorI32Allocator,
                    ElementsAreMatcherI32,
                    2,
                    (),
                >(
                    &raw mut gtest_ar,
                    &make_predicate_formatter_from_matcher_2::<ElementsAreMatcherI32>(elements_are::<i32>(0, 4)),
                    c"B().Add(0, 2, 4).Remove(2).ToStdVector()".as_ptr(),
                    {
                        SparseBitVectorBuilder::to_std_vector(
                            t_2.p(),
                            SparseBitVectorBuilder::remove(
                                SparseBitVectorBuilder::add(
                                    {
                                        t = SparseBitVectorTest::b(this as *mut SparseBitVectorTest);
                                        &raw mut t
                                    },
                                    0,
                                    2,
                                    4,
                                ),
                                2,
                            ),
                        );
                        t_2.live()
                    },
                );
            }
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/utils/sparse-bit-vector-unittest.cc".as_ptr(),
                        85,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                let mut t = rt::room!(SparseBitVectorBuilder);
                rt::temp!(t_2, VectorI32Allocator);
                PredicateFormatterFromMatcher::<ElementsAreMatcher<TupleI32I32I32_5>>::call::<
                    VectorI32Allocator,
                    ElementsAreMatcher<TupleI32I32I32_5>,
                    3,
                    (),
                >(
                    &raw mut gtest_ar,
                    &make_predicate_formatter_from_matcher_2::<ElementsAreMatcher<TupleI32I32I32_5>>(elements_are_i32(
                        0, 2, 4,
                    )),
                    c"B().Add(0, 2, 4).Remove(3).ToStdVector()".as_ptr(),
                    {
                        SparseBitVectorBuilder::to_std_vector(
                            t_2.p(),
                            SparseBitVectorBuilder::remove(
                                SparseBitVectorBuilder::add(
                                    {
                                        t = SparseBitVectorTest::b(this as *mut SparseBitVectorTest);
                                        &raw mut t
                                    },
                                    0,
                                    2,
                                    4,
                                ),
                                3,
                            ),
                        );
                        t_2.live()
                    },
                );
            }
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/utils/sparse-bit-vector-unittest.cc".as_ptr(),
                        86,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                let mut t = rt::room!(SparseBitVectorBuilder);
                rt::temp!(t_2, VectorI32Allocator);
                PredicateFormatterFromMatcher::<ElementsAreMatcherI32>::call::<
                    VectorI32Allocator,
                    ElementsAreMatcherI32,
                    2,
                    (),
                >(
                    &raw mut gtest_ar,
                    &make_predicate_formatter_from_matcher_2::<ElementsAreMatcherI32>(elements_are::<i32>(0, 2)),
                    c"B().Add(0, 2, 4).Remove(4).ToStdVector()".as_ptr(),
                    {
                        SparseBitVectorBuilder::to_std_vector(
                            t_2.p(),
                            SparseBitVectorBuilder::remove(
                                SparseBitVectorBuilder::add(
                                    {
                                        t = SparseBitVectorTest::b(this as *mut SparseBitVectorTest);
                                        &raw mut t
                                    },
                                    0,
                                    2,
                                    4,
                                ),
                                4,
                            ),
                        );
                        t_2.live()
                    },
                );
            }
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/utils/sparse-bit-vector-unittest.cc".as_ptr(),
                        87,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                let mut t = rt::room!(SparseBitVectorBuilder);
                rt::temp!(t_2, VectorI32Allocator);
                PredicateFormatterFromMatcher::<ElementsAreMatcher<TupleI32I32I32_5>>::call::<
                    VectorI32Allocator,
                    ElementsAreMatcher<TupleI32I32I32_5>,
                    3,
                    (),
                >(
                    &raw mut gtest_ar,
                    &make_predicate_formatter_from_matcher_2::<ElementsAreMatcher<TupleI32I32I32_5>>(elements_are_i32(
                        2000, 6000, 8000,
                    )),
                    c"B().Add(2000, 8000, 6000).Remove(kMaxInt).ToStdVector()".as_ptr(),
                    {
                        SparseBitVectorBuilder::to_std_vector(
                            t_2.p(),
                            SparseBitVectorBuilder::remove(
                                SparseBitVectorBuilder::add(
                                    {
                                        t = SparseBitVectorTest::b(this as *mut SparseBitVectorTest);
                                        &raw mut t
                                    },
                                    2000,
                                    8000,
                                    6000,
                                ),
                                MAX_INT,
                            ),
                        );
                        t_2.live()
                    },
                );
            }
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/utils/sparse-bit-vector-unittest.cc".as_ptr(),
                        89,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                let mut t = rt::room!(SparseBitVectorBuilder);
                rt::temp!(t_2, VectorI32Allocator);
                PredicateFormatterFromMatcher::<ElementsAreMatcherI32>::call::<
                    VectorI32Allocator,
                    ElementsAreMatcherI32,
                    2,
                    (),
                >(
                    &raw mut gtest_ar,
                    &make_predicate_formatter_from_matcher_2::<ElementsAreMatcherI32>(elements_are::<i32>(2000, 6000)),
                    c"B().Add(2000, 8000, 6000).Remove(8000).ToStdVector()".as_ptr(),
                    {
                        SparseBitVectorBuilder::to_std_vector(
                            t_2.p(),
                            SparseBitVectorBuilder::remove(
                                SparseBitVectorBuilder::add(
                                    {
                                        t = SparseBitVectorTest::b(this as *mut SparseBitVectorTest);
                                        &raw mut t
                                    },
                                    2000,
                                    8000,
                                    6000,
                                ),
                                8000,
                            ),
                        );
                        t_2.live()
                    },
                );
            }
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/utils/sparse-bit-vector-unittest.cc".as_ptr(),
                        91,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                let mut t = rt::room!(SparseBitVectorBuilder);
                rt::temp!(t_2, VectorI32Allocator);
                PredicateFormatterFromMatcher::<ElementsAreMatcherI32>::call::<
                    VectorI32Allocator,
                    ElementsAreMatcherI32,
                    2,
                    (),
                >(
                    &raw mut gtest_ar,
                    &make_predicate_formatter_from_matcher_2::<ElementsAreMatcherI32>(elements_are::<i32>(6000, 8000)),
                    c"B().Add(2000, 8000, 6000).Remove(2000).ToStdVector()".as_ptr(),
                    {
                        SparseBitVectorBuilder::to_std_vector(
                            t_2.p(),
                            SparseBitVectorBuilder::remove(
                                SparseBitVectorBuilder::add(
                                    {
                                        t = SparseBitVectorTest::b(this as *mut SparseBitVectorTest);
                                        &raw mut t
                                    },
                                    2000,
                                    8000,
                                    6000,
                                ),
                                2000,
                            ),
                        );
                        t_2.live()
                    },
                );
            }
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/utils/sparse-bit-vector-unittest.cc".as_ptr(),
                        93,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }
}

pub static SPARSE_BIT_VECTOR_TEST_REMOVE_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_sparse_bit_vector_test_remove_test_test_info() {
    *SPARSE_BIT_VECTOR_TEST_REMOVE_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrSparseBitVectorTestRemoveTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"SparseBitVectorTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"Remove".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/utils/sparse-bit-vector-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    82,
                );
                t_2.live()
            },
            get_type_id_sparse_bit_vector_test(),
            SuiteApiResolver::<SparseBitVectorTest>::get_set_up_case_or_suite(
                c"../../test/unittests/utils/sparse-bit-vector-unittest.cc".as_ptr(),
                82,
            ),
            SuiteApiResolver::<SparseBitVectorTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/utils/sparse-bit-vector-unittest.cc".as_ptr(),
                82,
            ),
            UniquePtrSparseBitVectorTestRemoveTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<SparseBitVectorTestRemoveTest>>(
                    TestFactoryImplVtable::<SparseBitVectorTestRemoveTest>::new_sparse_bit_vector_test_remove_test(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl SparseBitVectorTestRemoveTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        SparseBitVectorTest::construct(this as *mut SparseBitVectorTest);
        *(this as *mut *const rt::Table) =
            &raw const SPARSE_BIT_VECTOR_TEST_REMOVE_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { SparseBitVectorTest::destroy(this as *mut SparseBitVectorTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SparseBitVectorTestRemoveTestVtable {
    pub destroy: unsafe fn(*mut SparseBitVectorTestRemoveTest),
    pub delete: unsafe fn(*mut SparseBitVectorTestRemoveTest),
    pub set_up: unsafe fn(*mut SparseBitVectorTestRemoveTest),
    pub tear_down: unsafe fn(*mut SparseBitVectorTestRemoveTest),
    pub test_body: unsafe fn(*mut SparseBitVectorTestRemoveTest),
    pub setup: unsafe fn(*mut SparseBitVectorTestRemoveTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static SPARSE_BIT_VECTOR_TEST_REMOVE_TEST_VTABLE: rt::Const<(rt::VTable<SparseBitVectorTestRemoveTestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: SparseBitVectorTestRemoveTestVtable {
            destroy: SparseBitVectorTestRemoveTest::destroy,
            delete: |p0| unsafe {
                SparseBitVectorTestRemoveTest::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
            tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
            test_body: SparseBitVectorTestRemoveTest::test_body,
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SparseBitVectorTestReuseEmptySegmentsTest {
    pub base: SparseBitVectorTest,
}

impl SparseBitVectorTestReuseEmptySegmentsTest {
    pub unsafe fn test_body(this: *mut Self) {
        let mut vec = SparseBitVector::new(WithZoneMixin::<WithDefaultPlatformMixinVtable<Test>>::zone(
            this as *mut WithZoneMixin<WithDefaultPlatformMixinVtable<Test>>,
        ));
        SparseBitVector::add(&raw mut vec, 1000);
        let allocated_with_one_segment =
            Zone::allocation_size(WithZoneMixin::<WithDefaultPlatformMixinVtable<Test>>::zone(
                this as *mut WithZoneMixin<WithDefaultPlatformMixinVtable<Test>>,
            ));
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_gt_usize_u32(
                &raw mut gtest_ar,
                c"allocated_with_one_segment".as_ptr(),
                c"0u".as_ptr(),
                &raw const allocated_with_one_segment,
                &0,
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/utils/sparse-bit-vector-unittest.cc".as_ptr(),
                        100,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        // Removing bit 1000 leaves an empty segment that should be reused for the
        // next out-of-range bits (both higher and lower).
        SparseBitVector::remove(&raw mut vec, 1000);
        SparseBitVector::add(&raw mut vec, 2000);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<usize, usize>(
                &raw mut gtest_ar,
                c"allocated_with_one_segment".as_ptr(),
                c"zone()->allocation_size()".as_ptr(),
                &raw const allocated_with_one_segment,
                &Zone::allocation_size(WithZoneMixin::<WithDefaultPlatformMixinVtable<Test>>::zone(
                    this as *mut WithZoneMixin<WithDefaultPlatformMixinVtable<Test>>,
                )),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/utils/sparse-bit-vector-unittest.cc".as_ptr(),
                        106,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        SparseBitVector::remove(&raw mut vec, 2000);
        SparseBitVector::add(&raw mut vec, 500);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<usize, usize>(
                &raw mut gtest_ar,
                c"allocated_with_one_segment".as_ptr(),
                c"zone()->allocation_size()".as_ptr(),
                &raw const allocated_with_one_segment,
                &Zone::allocation_size(WithZoneMixin::<WithDefaultPlatformMixinVtable<Test>>::zone(
                    this as *mut WithZoneMixin<WithDefaultPlatformMixinVtable<Test>>,
                )),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/utils/sparse-bit-vector-unittest.cc".as_ptr(),
                        109,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::temp!(t, VectorI32Allocator);
                PredicateFormatterFromMatcherI32::call::<VectorI32Allocator, ElementsAreMatcher<tuple<i32>>, 1, ()>(
                    &raw mut gtest_ar,
                    &make_predicate_formatter_from_matcher_2::<ElementsAreMatcher<tuple<i32>>>(elements_are_3::<i32>(
                        500,
                    )),
                    c"std::vector<int>(vec.begin(), vec.end())".as_ptr(),
                    {
                        VectorI32Allocator::construct_with_first_first_sparse_bit_vector_iterator(
                            t.p(),
                            SparseBitVector::begin(&raw const vec),
                            SparseBitVector::end(&raw const vec),
                        );
                        t.live()
                    },
                );
            }
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/utils/sparse-bit-vector-unittest.cc".as_ptr(),
                        110,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        // Allocate a second segment while 500 is still set, then remove 500 and add
        // 3000; the empty segment for 500 should be reused for 3000.
        SparseBitVector::add(&raw mut vec, 2000);
        let allocated_with_two_segments =
            Zone::allocation_size(WithZoneMixin::<WithDefaultPlatformMixinVtable<Test>>::zone(
                this as *mut WithZoneMixin<WithDefaultPlatformMixinVtable<Test>>,
            ));
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_gt_usize_usize(
                &raw mut gtest_ar,
                c"allocated_with_two_segments".as_ptr(),
                c"allocated_with_one_segment".as_ptr(),
                &raw const allocated_with_two_segments,
                &raw const allocated_with_one_segment,
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/utils/sparse-bit-vector-unittest.cc".as_ptr(),
                        116,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        SparseBitVector::remove(&raw mut vec, 500);
        SparseBitVector::add(&raw mut vec, 3000);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<usize, usize>(
                &raw mut gtest_ar,
                c"allocated_with_two_segments".as_ptr(),
                c"zone()->allocation_size()".as_ptr(),
                &raw const allocated_with_two_segments,
                &Zone::allocation_size(WithZoneMixin::<WithDefaultPlatformMixinVtable<Test>>::zone(
                    this as *mut WithZoneMixin<WithDefaultPlatformMixinVtable<Test>>,
                )),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/utils/sparse-bit-vector-unittest.cc".as_ptr(),
                        119,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::temp!(t, VectorI32Allocator);
                PredicateFormatterFromMatcher::<ElementsAreMatcherI32>::call::<
                    VectorI32Allocator,
                    ElementsAreMatcherI32,
                    2,
                    (),
                >(
                    &raw mut gtest_ar,
                    &make_predicate_formatter_from_matcher_2::<ElementsAreMatcherI32>(elements_are::<i32>(2000, 3000)),
                    c"std::vector<int>(vec.begin(), vec.end())".as_ptr(),
                    {
                        VectorI32Allocator::construct_with_first_first_sparse_bit_vector_iterator(
                            t.p(),
                            SparseBitVector::begin(&raw const vec),
                            SparseBitVector::end(&raw const vec),
                        );
                        t.live()
                    },
                );
            }
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/utils/sparse-bit-vector-unittest.cc".as_ptr(),
                        121,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        // If both segments become empty, both are preserved and reused.
        SparseBitVector::remove(&raw mut vec, 2000);
        SparseBitVector::remove(&raw mut vec, 3000);
        SparseBitVector::add(&raw mut vec, 4000);
        SparseBitVector::add(&raw mut vec, 5000);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<usize, usize>(
                &raw mut gtest_ar,
                c"allocated_with_two_segments".as_ptr(),
                c"zone()->allocation_size()".as_ptr(),
                &raw const allocated_with_two_segments,
                &Zone::allocation_size(WithZoneMixin::<WithDefaultPlatformMixinVtable<Test>>::zone(
                    this as *mut WithZoneMixin<WithDefaultPlatformMixinVtable<Test>>,
                )),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/utils/sparse-bit-vector-unittest.cc".as_ptr(),
                        128,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::temp!(t, VectorI32Allocator);
                PredicateFormatterFromMatcher::<ElementsAreMatcherI32>::call::<
                    VectorI32Allocator,
                    ElementsAreMatcherI32,
                    2,
                    (),
                >(
                    &raw mut gtest_ar,
                    &make_predicate_formatter_from_matcher_2::<ElementsAreMatcherI32>(elements_are::<i32>(4000, 5000)),
                    c"std::vector<int>(vec.begin(), vec.end())".as_ptr(),
                    {
                        VectorI32Allocator::construct_with_first_first_sparse_bit_vector_iterator(
                            t.p(),
                            SparseBitVector::begin(&raw const vec),
                            SparseBitVector::end(&raw const vec),
                        );
                        t.live()
                    },
                );
            }
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/utils/sparse-bit-vector-unittest.cc".as_ptr(),
                        130,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }
}

pub static SPARSE_BIT_VECTOR_TEST_REUSE_EMPTY_SEGMENTS_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_sparse_bit_vector_test_reuse_empty_segments_test_test_info() {
    *SPARSE_BIT_VECTOR_TEST_REUSE_EMPTY_SEGMENTS_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrSparseBitVectorTestReuseEmptySegmentsTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"SparseBitVectorTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"ReuseEmptySegments".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/utils/sparse-bit-vector-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    96,
                );
                t_2.live()
            },
            get_type_id_sparse_bit_vector_test(),
            SuiteApiResolver::<SparseBitVectorTest>::get_set_up_case_or_suite(
                c"../../test/unittests/utils/sparse-bit-vector-unittest.cc".as_ptr(),
                96,
            ),
            SuiteApiResolver::<SparseBitVectorTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/utils/sparse-bit-vector-unittest.cc".as_ptr(),
                96,
            ),
            UniquePtrSparseBitVectorTestReuseEmptySegmentsTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<SparseBitVectorTestReuseEmptySegmentsTest>>(TestFactoryImplVtable::<SparseBitVectorTestReuseEmptySegmentsTest>::new_sparse_bit_vector_test_reuse_empty_segments_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl SparseBitVectorTestReuseEmptySegmentsTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        SparseBitVectorTest::construct(this as *mut SparseBitVectorTest);
        *(this as *mut *const rt::Table) =
            &raw const SPARSE_BIT_VECTOR_TEST_REUSE_EMPTY_SEGMENTS_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { SparseBitVectorTest::destroy(this as *mut SparseBitVectorTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SparseBitVectorTestReuseEmptySegmentsTestVtable {
    pub destroy: unsafe fn(*mut SparseBitVectorTestReuseEmptySegmentsTest),
    pub delete: unsafe fn(*mut SparseBitVectorTestReuseEmptySegmentsTest),
    pub set_up: unsafe fn(*mut SparseBitVectorTestReuseEmptySegmentsTest),
    pub tear_down: unsafe fn(*mut SparseBitVectorTestReuseEmptySegmentsTest),
    pub test_body: unsafe fn(*mut SparseBitVectorTestReuseEmptySegmentsTest),
    pub setup: unsafe fn(*mut SparseBitVectorTestReuseEmptySegmentsTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static SPARSE_BIT_VECTOR_TEST_REUSE_EMPTY_SEGMENTS_TEST_VTABLE: rt::Const<(
    rt::VTable<SparseBitVectorTestReuseEmptySegmentsTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: SparseBitVectorTestReuseEmptySegmentsTestVtable {
        destroy: SparseBitVectorTestReuseEmptySegmentsTest::destroy,
        delete: |p0| unsafe {
            SparseBitVectorTestReuseEmptySegmentsTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: SparseBitVectorTestReuseEmptySegmentsTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));
