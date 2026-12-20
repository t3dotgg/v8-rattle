// Copyright 2014 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/base/utils/random-number-generator-unittest.cc

use crate::include::v8_local_handle::HandleScope;
use crate::lib::algorithm::sort_ptr___wrap_iter;
use crate::lib::initializer_list::initializer_list;
use crate::lib::iterator::__wrap_iter;
use crate::lib::memory::{
    UniquePtrDeathTest, UniquePtrRandomNumberGeneratorIsolateTestRandomBitCorrelations0Test,
    UniquePtrRandomNumberGeneratorIsolateTestRandomBitCorrelations10Test,
    UniquePtrRandomNumberGeneratorIsolateTestRandomBitCorrelations11Test,
    UniquePtrRandomNumberGeneratorIsolateTestRandomBitCorrelations12Test,
    UniquePtrRandomNumberGeneratorIsolateTestRandomBitCorrelations13Test,
    UniquePtrRandomNumberGeneratorIsolateTestRandomBitCorrelations14Test,
    UniquePtrRandomNumberGeneratorIsolateTestRandomBitCorrelations15Test,
    UniquePtrRandomNumberGeneratorIsolateTestRandomBitCorrelations16Test,
    UniquePtrRandomNumberGeneratorIsolateTestRandomBitCorrelations17Test,
    UniquePtrRandomNumberGeneratorIsolateTestRandomBitCorrelations18Test,
    UniquePtrRandomNumberGeneratorIsolateTestRandomBitCorrelations19Test,
    UniquePtrRandomNumberGeneratorIsolateTestRandomBitCorrelations1Test,
    UniquePtrRandomNumberGeneratorIsolateTestRandomBitCorrelations20Test,
    UniquePtrRandomNumberGeneratorIsolateTestRandomBitCorrelations21Test,
    UniquePtrRandomNumberGeneratorIsolateTestRandomBitCorrelations22Test,
    UniquePtrRandomNumberGeneratorIsolateTestRandomBitCorrelations23Test,
    UniquePtrRandomNumberGeneratorIsolateTestRandomBitCorrelations24Test,
    UniquePtrRandomNumberGeneratorIsolateTestRandomBitCorrelations25Test,
    UniquePtrRandomNumberGeneratorIsolateTestRandomBitCorrelations26Test,
    UniquePtrRandomNumberGeneratorIsolateTestRandomBitCorrelations27Test,
    UniquePtrRandomNumberGeneratorIsolateTestRandomBitCorrelations28Test,
    UniquePtrRandomNumberGeneratorIsolateTestRandomBitCorrelations29Test,
    UniquePtrRandomNumberGeneratorIsolateTestRandomBitCorrelations2Test,
    UniquePtrRandomNumberGeneratorIsolateTestRandomBitCorrelations30Test,
    UniquePtrRandomNumberGeneratorIsolateTestRandomBitCorrelations31Test,
    UniquePtrRandomNumberGeneratorIsolateTestRandomBitCorrelations3Test,
    UniquePtrRandomNumberGeneratorIsolateTestRandomBitCorrelations4Test,
    UniquePtrRandomNumberGeneratorIsolateTestRandomBitCorrelations5Test,
    UniquePtrRandomNumberGeneratorIsolateTestRandomBitCorrelations6Test,
    UniquePtrRandomNumberGeneratorIsolateTestRandomBitCorrelations7Test,
    UniquePtrRandomNumberGeneratorIsolateTestRandomBitCorrelations8Test,
    UniquePtrRandomNumberGeneratorIsolateTestRandomBitCorrelations9Test,
    UniquePtrRandomNumberGeneratorIsolateTestRandomSeedFlagIsUsedTest,
    UniquePtrRandomNumberGeneratorNextSampleInvalidParamTest,
    UniquePtrRandomNumberGeneratorNextSampleSlowInvalidParam1Test,
    UniquePtrRandomNumberGeneratorNextSampleSlowInvalidParam2Test, allocator, make_unique,
};
use crate::lib::string::{CharTraitsI8, basic_string};
use crate::lib::string_view::basic_string_view;
use crate::lib::unordered_set::UnorderedSetUsize;
use crate::lib::vector::VectorElementOfImplCorpusTypeAllocator;
use crate::src::base::logging::v8_fatal;
use crate::src::base::macros::bit_cast;
use crate::src::base::utils::random_number_generator::RandomNumberGenerator;
use crate::src::copies::base::logging::cmp_eq_impl_isize_isize;
use crate::src::execution::isolate::Isolate;
use crate::src::flags::flags::V8_FLAGS;
use crate::src::utils::utils::print_f;
use crate::test_::common::flag_utils::FlagScope;
use crate::test_::unittests::copies::lib::algorithm::adjacent_find;
use crate::test_::unittests::copies::src::base::logging::cmp_le_impl;
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::gtest::{
    cmp_helper_le_f64, cmp_helper_le_i32_i32, cmp_helper_lt_f64, cmp_helper_lt_i32, cmp_helper_lt_usize_usize,
};
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::get_type_id_test_with_platform_with_default_platform_mixin;
use crate::test_::unittests::test_utils::{CountersMode, IsolateWrapper, WithDefaultPlatformMixinVtable};
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    AssertHelper, EqHelper, Test, TestInfo, TestSetupShouldBeSpelledSetUp, TestWithParam, UnitTest, WithParamInterface,
    WithParamInterface_2,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::{
    AssertionResult, AssertionResultExpectation,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_matchers::MatcherString;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_param_test::values_3;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_test_part::TestPartResultType;
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_death_test_internal::{
    DeathTest, DeathTestAbortReason, DeathTestVtable, ReturnSentinel, TestRole, make_death_test_matcher,
};
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, SuiteApiResolver, TestFactoryBase, TestFactoryImplVtable, always_false,
};
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_param_util::{
    ParamGenerator, ParameterizedTestSuiteInfoVtable, ParameterizedTestSuiteRegistry, TestMetaFactoryBase,
    TestMetaFactoryVtable, TestParamInfo, ValueArray_5, default_param_name_2,
};
use crate::third_party::googletest::src::googletest::src::gtest::{
    always_true, get_bool_assertion_failure_message, get_test_type_id, make_and_register_test_info,
};
use crate::third_party::googletest::src::googletest::src::gtest_death_test::{
    DeathTestImpl, ForkingDeathTest, exited_unsuccessfully,
};
use rt::offset_of;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RandomNumberGeneratorTest {
    pub base: TestWithParam<i32>,
}

impl RandomNumberGeneratorTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        TestWithParam::<i32>::construct(this as *mut TestWithParam<i32>);
        (*this).base.base_test.vptr = &raw const RANDOM_NUMBER_GENERATOR_TEST_VTABLE.0.0.slots as *const rt::Table;
        (*this).base.base_with_param_interface.vptr =
            &raw const RANDOM_NUMBER_GENERATOR_TEST_VTABLE.0.1.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { TestWithParam::<i32>::destroy(this as *mut TestWithParam<i32>); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RandomNumberGeneratorTestVtable {
    pub destroy: unsafe fn(*mut RandomNumberGeneratorTest),
    pub delete: unsafe fn(*mut RandomNumberGeneratorTest),
    pub set_up: unsafe fn(*mut RandomNumberGeneratorTest),
    pub tear_down: unsafe fn(*mut RandomNumberGeneratorTest),
    pub test_body: unsafe fn(*mut RandomNumberGeneratorTest),
    pub setup: unsafe fn(*mut RandomNumberGeneratorTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RANDOM_NUMBER_GENERATOR_TEST_VTABLE: rt::Const<(
    rt::VTable<RandomNumberGeneratorTestVtable>,
    rt::VTable<WithParamInterface<i32>>,
)> = rt::Const::new((
    rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: RandomNumberGeneratorTestVtable {
            destroy: RandomNumberGeneratorTest::destroy,
            delete: |p0| unsafe {
                RandomNumberGeneratorTest::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
            tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
            test_body: |p0| rt::pure_virtual(),
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        },
    },
    rt::VTable {
        offset_to_top: -(offset_of!(RandomNumberGeneratorTest, base.base_with_param_interface) as isize),
        type_info: std::ptr::null(),
        slots: WithParamInterface::<i32> {
            destroy: |p0| unsafe {
                RandomNumberGeneratorTest::destroy(
                    (p0 as *mut u8).sub(offset_of!(RandomNumberGeneratorTest, base.base_with_param_interface))
                        as *mut RandomNumberGeneratorTest,
                )
            },
            delete: |p0| unsafe {
                RandomNumberGeneratorTest::destroy(
                    (p0 as *mut u8).sub(offset_of!(RandomNumberGeneratorTest, base.base_with_param_interface))
                        as *mut RandomNumberGeneratorTest,
                );
                rt::operator_delete(
                    (p0 as *mut u8).sub(offset_of!(RandomNumberGeneratorTest, base.base_with_param_interface))
                        as *mut rt::c_void,
                );
            },
            _of: std::marker::PhantomData,
        },
    },
));

pub const MAX_RUNS: i32 = 12345;

pub unsafe fn check_sample(sample: *mut VectorElementOfImplCorpusTypeAllocator, max: usize, size: usize) {
    {
        let mut gtest_ar = rt::room!(AssertionResult);
        EqHelper::compare::<usize, usize>(
            &raw mut gtest_ar,
            c"sample.size()".as_ptr(),
            c"size".as_ptr(),
            &VectorElementOfImplCorpusTypeAllocator::size(sample),
            &raw const size,
        );
        let _gtest_ar = rt::guard(&raw mut gtest_ar);
        if !AssertionResult::to_bool(&raw const gtest_ar) {
            {
                rt::temp!(t, Message);
                rt::temp!(t_2, AssertHelper);
                Message::construct(t.p());
                let a = t.live() as *const Message;
                AssertHelper::construct(
                    t_2.p(),
                    TestPartResultType::NonFatalFailure,
                    c"../../test/unittests/base/utils/random-number-generator-unittest.cc".as_ptr(),
                    27,
                    AssertionResult::failure_message(&raw const gtest_ar),
                );
                AssertHelper::assign(t_2.live(), a);
            }
        }
    }
    // Check if values are unique.
    sort_ptr___wrap_iter::<usize>(
        VectorElementOfImplCorpusTypeAllocator::begin(sample),
        VectorElementOfImplCorpusTypeAllocator::end(sample),
    );
    {
        let mut gtest_ar = rt::room!(AssertionResult);
        EqHelper::compare::<__wrap_iter<*mut usize>, __wrap_iter<*mut usize>>(
            &raw mut gtest_ar,
            c"std::adjacent_find(sample.begin(), sample.end())".as_ptr(),
            c"sample.end()".as_ptr(),
            &adjacent_find(
                VectorElementOfImplCorpusTypeAllocator::begin(sample),
                VectorElementOfImplCorpusTypeAllocator::end(sample),
            ),
            &VectorElementOfImplCorpusTypeAllocator::end(sample),
        );
        let _gtest_ar = rt::guard(&raw mut gtest_ar);
        if !AssertionResult::to_bool(&raw const gtest_ar) {
            {
                rt::temp!(t, Message);
                rt::temp!(t_2, AssertHelper);
                Message::construct(t.p());
                let a = t.live() as *const Message;
                AssertHelper::construct(
                    t_2.p(),
                    TestPartResultType::NonFatalFailure,
                    c"../../test/unittests/base/utils/random-number-generator-unittest.cc".as_ptr(),
                    31,
                    AssertionResult::failure_message(&raw const gtest_ar),
                );
                AssertHelper::assign(t_2.live(), a);
            }
        }
    }
    for x in rt::values(
        VectorElementOfImplCorpusTypeAllocator::begin(sample).__i,
        VectorElementOfImplCorpusTypeAllocator::end(sample).__i,
    ) {
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_lt_usize_usize(&raw mut gtest_ar, c"x".as_ptr(), c"max".as_ptr(), &raw const x, &raw const max);
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/base/utils/random-number-generator-unittest.cc".as_ptr(),
                        34,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }
}

pub unsafe fn check_slow_sample(
    sample: *const VectorElementOfImplCorpusTypeAllocator,
    max: usize,
    size: usize,
    excluded: *const UnorderedSetUsize,
) {
    {
        rt::temp!(t, VectorElementOfImplCorpusTypeAllocator);
        VectorElementOfImplCorpusTypeAllocator::construct_copy(t.p(), sample);
        check_sample(t.live(), max, size);
    }
    for i in rt::values(
        VectorElementOfImplCorpusTypeAllocator::begin_const(sample).__i,
        VectorElementOfImplCorpusTypeAllocator::end_const(sample).__i,
    ) {
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_usize_2(UnorderedSetUsize::count(excluded, &raw const i)),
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
                            __data: c"../../test/unittests/base/utils/random-number-generator-unittest.cc".as_ptr(),
                            __size: 67,
                            _of: std::marker::PhantomData,
                        },
                        44,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"excluded.count(i)".as_ptr(),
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
}

pub unsafe fn test_next_sample(rng: *mut RandomNumberGenerator, max: usize, size: usize, slow: bool) {
    let mut sample = rt::room!(VectorElementOfImplCorpusTypeAllocator);
    if slow {
        RandomNumberGenerator::next_sample_slow(
            &raw mut sample,
            rng,
            max,
            size,
            &rt::scoped(UnorderedSetUsize::new()).0,
        );
    } else {
        RandomNumberGenerator::next_sample(&raw mut sample, rng, max, size);
    }
    let _sample = rt::guard(&raw mut sample);
    {
        rt::temp!(t, VectorElementOfImplCorpusTypeAllocator);
        VectorElementOfImplCorpusTypeAllocator::construct_copy(t.p(), &raw const sample);
        check_sample(t.live(), max, size);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RandomNumberGeneratorTestNextIntWithMaxValueTest {
    pub base: RandomNumberGeneratorTest,
}

impl RandomNumberGeneratorTestNextIntWithMaxValueTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::local!(
            rng = RandomNumberGenerator::construct_with_seed(*WithParamInterface_2::<i32>::get_param() as isize)
        );
        let mut max: i32 = 1;
        while max <= MAX_RUNS {
            let n = RandomNumberGenerator::next_int_with_max(rng, max);
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                cmp_helper_le_i32_i32(&raw mut gtest_ar, c"0".as_ptr(), c"n".as_ptr(), &0, &raw const n);
                let _gtest_ar = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t, Message);
                        rt::temp!(t_2, AssertHelper);
                        Message::construct(t.p());
                        let a = t.live() as *const Message;
                        AssertHelper::construct(
                            t_2.p(),
                            TestPartResultType::NonFatalFailure,
                            c"../../test/unittests/base/utils/random-number-generator-unittest.cc".as_ptr(),
                            60,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                cmp_helper_lt_i32(&raw mut gtest_ar, c"n".as_ptr(), c"max".as_ptr(), &raw const n, &raw const max);
                let _gtest_ar = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t, Message);
                        rt::temp!(t_2, AssertHelper);
                        Message::construct(t.p());
                        let a = t.live() as *const Message;
                        AssertHelper::construct(
                            t_2.p(),
                            TestPartResultType::NonFatalFailure,
                            c"../../test/unittests/base/utils/random-number-generator-unittest.cc".as_ptr(),
                            61,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
            max = max.wrapping_add(1);
        }
    }
}

pub static GTEST_REGISTERING_DUMMY: rt::Global<i32> = rt::Global::zeroed();

pub unsafe fn start_gtest_registering_dummy() {
    *GTEST_REGISTERING_DUMMY.p() = RandomNumberGeneratorTestNextIntWithMaxValueTest::add_to_registry();
}

impl RandomNumberGeneratorTestNextIntWithMaxValueTest {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        RandomNumberGeneratorTest::destroy(this as *mut RandomNumberGeneratorTest);
    }

    #[inline]
    pub unsafe fn add_to_registry() -> i32 {
        {
            rt::temp!(t, basic_string<i8>);
            rt::temp!(t_3, basic_string<i8>);
            rt::temp!(t_2, CodeLocation);
            rt::temp!(t_4, basic_string<i8>);
            rt::temp!(t_5, CodeLocation);
            ParameterizedTestSuiteInfoVtable::<RandomNumberGeneratorTest, i32>::add_test_pattern(
                ParameterizedTestSuiteRegistry::get_test_suite_pattern_holder_random_number_generator_test(
                    UnitTest::parameterized_test_registry(UnitTest::get_instance()),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t.p(),
                            c"RandomNumberGeneratorTest".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t.live()
                    },
                    {
                        CodeLocation::construct(
                            t_2.p(),
                            {
                                <basic_string<i8>>::construct_with_s(
                                    t_3.p(),
                                    c"../../test/unittests/base/utils/random-number-generator-unittest.cc".as_ptr(),
                                    rt::zeroed!(allocator<i8>),
                                );
                                t_3.live()
                            },
                            56,
                        );
                        t_2.live()
                    },
                ),
                c"RandomNumberGeneratorTest".as_ptr(),
                c"NextIntWithMaxValue".as_ptr(),
                rt::new_at(
                    rt::operator_new(size_of::<TestMetaFactoryVtable<Self, i32>>())
                        as *mut TestMetaFactoryVtable<Self, i32>,
                    TestMetaFactoryVtable::<Self, i32>::new(),
                ) as *mut TestMetaFactoryBase<i32>,
                {
                    CodeLocation::construct(
                        t_5.p(),
                        {
                            <basic_string<i8>>::construct_with_s(
                                t_4.p(),
                                c"../../test/unittests/base/utils/random-number-generator-unittest.cc".as_ptr(),
                                rt::zeroed!(allocator<i8>),
                            );
                            t_4.live()
                        },
                        56,
                    );
                    t_5.live()
                },
            );
        }
        0
    }

    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        RandomNumberGeneratorTest::construct(this as *mut RandomNumberGeneratorTest);
        *(this as *mut *const rt::Table) =
            &raw const RANDOM_NUMBER_GENERATOR_TEST_NEXT_INT_WITH_MAX_VALUE_TEST_VTABLE.0.0.slots as *const rt::Table;
        (*this).base.base.base_with_param_interface.vptr =
            &raw const RANDOM_NUMBER_GENERATOR_TEST_NEXT_INT_WITH_MAX_VALUE_TEST_VTABLE.0.1.slots as *const rt::Table;
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RandomNumberGeneratorTestNextIntWithMaxValueTestVtable {
    pub destroy: unsafe fn(*mut RandomNumberGeneratorTestNextIntWithMaxValueTest),
    pub delete: unsafe fn(*mut RandomNumberGeneratorTestNextIntWithMaxValueTest),
    pub set_up: unsafe fn(*mut RandomNumberGeneratorTestNextIntWithMaxValueTest),
    pub tear_down: unsafe fn(*mut RandomNumberGeneratorTestNextIntWithMaxValueTest),
    pub test_body: unsafe fn(*mut RandomNumberGeneratorTestNextIntWithMaxValueTest),
    pub setup: unsafe fn(*mut RandomNumberGeneratorTestNextIntWithMaxValueTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RANDOM_NUMBER_GENERATOR_TEST_NEXT_INT_WITH_MAX_VALUE_TEST_VTABLE: rt::Const<(
    rt::VTable<RandomNumberGeneratorTestNextIntWithMaxValueTestVtable>,
    rt::VTable<WithParamInterface<i32>>,
)> = rt::Const::new((
    rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: RandomNumberGeneratorTestNextIntWithMaxValueTestVtable {
            destroy: RandomNumberGeneratorTestNextIntWithMaxValueTest::destroy,
            delete: |p0| unsafe {
                RandomNumberGeneratorTestNextIntWithMaxValueTest::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
            tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
            test_body: RandomNumberGeneratorTestNextIntWithMaxValueTest::test_body,
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        },
    },
    rt::VTable {
        offset_to_top: -(offset_of!(
            RandomNumberGeneratorTestNextIntWithMaxValueTest,
            base.base.base_with_param_interface
        ) as isize),
        type_info: std::ptr::null(),
        slots: WithParamInterface::<i32> {
            destroy: |p0| unsafe {
                RandomNumberGeneratorTestNextIntWithMaxValueTest::destroy((p0 as *mut u8).sub(offset_of!(
                    RandomNumberGeneratorTestNextIntWithMaxValueTest,
                    base.base.base_with_param_interface
                ))
                    as *mut RandomNumberGeneratorTestNextIntWithMaxValueTest)
            },
            delete: |p0| unsafe {
                RandomNumberGeneratorTestNextIntWithMaxValueTest::destroy((p0 as *mut u8).sub(offset_of!(
                    RandomNumberGeneratorTestNextIntWithMaxValueTest,
                    base.base.base_with_param_interface
                ))
                    as *mut RandomNumberGeneratorTestNextIntWithMaxValueTest);
                rt::operator_delete((p0 as *mut u8).sub(offset_of!(
                    RandomNumberGeneratorTestNextIntWithMaxValueTest,
                    base.base.base_with_param_interface
                )) as *mut rt::c_void);
            },
            _of: std::marker::PhantomData,
        },
    },
));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RandomNumberGeneratorTestNextBooleanReturnsFalseOrTrueTest {
    pub base: RandomNumberGeneratorTest,
}

impl RandomNumberGeneratorTestNextBooleanReturnsFalseOrTrueTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::local!(
            rng = RandomNumberGenerator::construct_with_seed(*WithParamInterface_2::<i32>::get_param() as isize)
        );
        for _ in 0..MAX_RUNS {
            let b = RandomNumberGenerator::next_bool(rng);
            {
                rt::scoped!(
                    AssertionResultExpectation,
                    gtest_are_ = AssertionResultExpectation {
                        assertion_result: AssertionResult::from_bool(b == false || b == true),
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
                                __data: c"../../test/unittests/base/utils/random-number-generator-unittest.cc".as_ptr(),
                                __size: 67,
                                _of: std::marker::PhantomData,
                            },
                            69,
                            <basic_string<i8>>::to_string_view({
                                get_bool_assertion_failure_message(
                                    t_2.p(),
                                    &raw const gtest_are_.assertion_result,
                                    c"b == false || b == true".as_ptr(),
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
}

pub static RANDOM_NUMBER_GENERATOR_TEST_NEXT_BOOLEAN_RETURNS_FALSE_OR_TRUE_TEST_GTEST_REGISTERING_DUMMY: rt::Global<
    i32,
> = rt::Global::zeroed();

pub unsafe fn start_random_number_generator_test_next_boolean_returns_false_or_true_test_gtest_registering_dummy() {
    *RANDOM_NUMBER_GENERATOR_TEST_NEXT_BOOLEAN_RETURNS_FALSE_OR_TRUE_TEST_GTEST_REGISTERING_DUMMY.p() =
        RandomNumberGeneratorTestNextBooleanReturnsFalseOrTrueTest::add_to_registry();
}

impl RandomNumberGeneratorTestNextBooleanReturnsFalseOrTrueTest {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        RandomNumberGeneratorTest::destroy(this as *mut RandomNumberGeneratorTest);
    }

    #[inline]
    pub unsafe fn add_to_registry() -> i32 {
        {
            rt::temp!(t, basic_string<i8>);
            rt::temp!(t_3, basic_string<i8>);
            rt::temp!(t_2, CodeLocation);
            rt::temp!(t_4, basic_string<i8>);
            rt::temp!(t_5, CodeLocation);
            ParameterizedTestSuiteInfoVtable::<RandomNumberGeneratorTest, i32>::add_test_pattern(
                ParameterizedTestSuiteRegistry::get_test_suite_pattern_holder_random_number_generator_test(
                    UnitTest::parameterized_test_registry(UnitTest::get_instance()),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t.p(),
                            c"RandomNumberGeneratorTest".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t.live()
                    },
                    {
                        CodeLocation::construct(
                            t_2.p(),
                            {
                                <basic_string<i8>>::construct_with_s(
                                    t_3.p(),
                                    c"../../test/unittests/base/utils/random-number-generator-unittest.cc".as_ptr(),
                                    rt::zeroed!(allocator<i8>),
                                );
                                t_3.live()
                            },
                            65,
                        );
                        t_2.live()
                    },
                ),
                c"RandomNumberGeneratorTest".as_ptr(),
                c"NextBooleanReturnsFalseOrTrue".as_ptr(),
                rt::new_at(
                    rt::operator_new(size_of::<TestMetaFactoryVtable<Self, i32>>())
                        as *mut TestMetaFactoryVtable<Self, i32>,
                    TestMetaFactoryVtable::<Self, i32>::new(),
                ) as *mut TestMetaFactoryBase<i32>,
                {
                    CodeLocation::construct(
                        t_5.p(),
                        {
                            <basic_string<i8>>::construct_with_s(
                                t_4.p(),
                                c"../../test/unittests/base/utils/random-number-generator-unittest.cc".as_ptr(),
                                rt::zeroed!(allocator<i8>),
                            );
                            t_4.live()
                        },
                        65,
                    );
                    t_5.live()
                },
            );
        }
        0
    }

    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        RandomNumberGeneratorTest::construct(this as *mut RandomNumberGeneratorTest);
        *(this as *mut *const rt::Table) =
            &raw const RANDOM_NUMBER_GENERATOR_TEST_NEXT_BOOLEAN_RETURNS_FALSE_OR_TRUE_TEST_VTABLE.0.0.slots
                as *const rt::Table;
        (*this).base.base.base_with_param_interface.vptr =
            &raw const RANDOM_NUMBER_GENERATOR_TEST_NEXT_BOOLEAN_RETURNS_FALSE_OR_TRUE_TEST_VTABLE.0.1.slots
                as *const rt::Table;
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RandomNumberGeneratorTestNextBooleanReturnsFalseOrTrueTestVtable {
    pub destroy: unsafe fn(*mut RandomNumberGeneratorTestNextBooleanReturnsFalseOrTrueTest),
    pub delete: unsafe fn(*mut RandomNumberGeneratorTestNextBooleanReturnsFalseOrTrueTest),
    pub set_up: unsafe fn(*mut RandomNumberGeneratorTestNextBooleanReturnsFalseOrTrueTest),
    pub tear_down: unsafe fn(*mut RandomNumberGeneratorTestNextBooleanReturnsFalseOrTrueTest),
    pub test_body: unsafe fn(*mut RandomNumberGeneratorTestNextBooleanReturnsFalseOrTrueTest),
    pub setup: unsafe fn(
        *mut RandomNumberGeneratorTestNextBooleanReturnsFalseOrTrueTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RANDOM_NUMBER_GENERATOR_TEST_NEXT_BOOLEAN_RETURNS_FALSE_OR_TRUE_TEST_VTABLE: rt::Const<(
    rt::VTable<RandomNumberGeneratorTestNextBooleanReturnsFalseOrTrueTestVtable>,
    rt::VTable<WithParamInterface<i32>>,
)> = rt::Const::new((
    rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: RandomNumberGeneratorTestNextBooleanReturnsFalseOrTrueTestVtable {
            destroy: RandomNumberGeneratorTestNextBooleanReturnsFalseOrTrueTest::destroy,
            delete: |p0| unsafe {
                RandomNumberGeneratorTestNextBooleanReturnsFalseOrTrueTest::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
            tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
            test_body: RandomNumberGeneratorTestNextBooleanReturnsFalseOrTrueTest::test_body,
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        },
    },
    rt::VTable {
        offset_to_top: -(offset_of!(
            RandomNumberGeneratorTestNextBooleanReturnsFalseOrTrueTest,
            base.base.base_with_param_interface
        ) as isize),
        type_info: std::ptr::null(),
        slots: WithParamInterface::<i32> {
            destroy: |p0| unsafe {
                RandomNumberGeneratorTestNextBooleanReturnsFalseOrTrueTest::destroy((p0 as *mut u8).sub(offset_of!(
                    RandomNumberGeneratorTestNextBooleanReturnsFalseOrTrueTest,
                    base.base.base_with_param_interface
                ))
                    as *mut RandomNumberGeneratorTestNextBooleanReturnsFalseOrTrueTest)
            },
            delete: |p0| unsafe {
                RandomNumberGeneratorTestNextBooleanReturnsFalseOrTrueTest::destroy((p0 as *mut u8).sub(offset_of!(
                    RandomNumberGeneratorTestNextBooleanReturnsFalseOrTrueTest,
                    base.base.base_with_param_interface
                ))
                    as *mut RandomNumberGeneratorTestNextBooleanReturnsFalseOrTrueTest);
                rt::operator_delete((p0 as *mut u8).sub(offset_of!(
                    RandomNumberGeneratorTestNextBooleanReturnsFalseOrTrueTest,
                    base.base.base_with_param_interface
                )) as *mut rt::c_void);
            },
            _of: std::marker::PhantomData,
        },
    },
));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RandomNumberGeneratorTestNextDoubleReturnsValueBetween0And1Test {
    pub base: RandomNumberGeneratorTest,
}

impl RandomNumberGeneratorTestNextDoubleReturnsValueBetween0And1Test {
    pub unsafe fn test_body(this: *mut Self) {
        rt::local!(
            rng = RandomNumberGenerator::construct_with_seed(*WithParamInterface_2::<i32>::get_param() as isize)
        );
        for _ in 0..MAX_RUNS {
            let d = RandomNumberGenerator::next_double(rng);
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                cmp_helper_le_f64(&raw mut gtest_ar, c"0.0".as_ptr(), c"d".as_ptr(), &0.0, &raw const d);
                let _gtest_ar = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t, Message);
                        rt::temp!(t_2, AssertHelper);
                        Message::construct(t.p());
                        let a = t.live() as *const Message;
                        AssertHelper::construct(
                            t_2.p(),
                            TestPartResultType::NonFatalFailure,
                            c"../../test/unittests/base/utils/random-number-generator-unittest.cc".as_ptr(),
                            77,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                cmp_helper_lt_f64(&raw mut gtest_ar, c"d".as_ptr(), c"1.0".as_ptr(), &raw const d, &1.0);
                let _gtest_ar = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t, Message);
                        rt::temp!(t_2, AssertHelper);
                        Message::construct(t.p());
                        let a = t.live() as *const Message;
                        AssertHelper::construct(
                            t_2.p(),
                            TestPartResultType::NonFatalFailure,
                            c"../../test/unittests/base/utils/random-number-generator-unittest.cc".as_ptr(),
                            78,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
        }
    }
}

pub static RANDOM_NUMBER_GENERATOR_TEST_NEXT_DOUBLE_RETURNS_VALUE_BETWEEN0_AND1_TEST_GTEST_REGISTERING_DUMMY:
    rt::Global<i32> = rt::Global::zeroed();

pub unsafe fn start_random_number_generator_test_next_double_returns_value_between0_and1_test_gtest_registering_dummy()
{
    *RANDOM_NUMBER_GENERATOR_TEST_NEXT_DOUBLE_RETURNS_VALUE_BETWEEN0_AND1_TEST_GTEST_REGISTERING_DUMMY.p() =
        RandomNumberGeneratorTestNextDoubleReturnsValueBetween0And1Test::add_to_registry();
}

impl RandomNumberGeneratorTestNextDoubleReturnsValueBetween0And1Test {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        RandomNumberGeneratorTest::destroy(this as *mut RandomNumberGeneratorTest);
    }

    #[inline]
    pub unsafe fn add_to_registry() -> i32 {
        {
            rt::temp!(t, basic_string<i8>);
            rt::temp!(t_3, basic_string<i8>);
            rt::temp!(t_2, CodeLocation);
            rt::temp!(t_4, basic_string<i8>);
            rt::temp!(t_5, CodeLocation);
            ParameterizedTestSuiteInfoVtable::<RandomNumberGeneratorTest, i32>::add_test_pattern(
                ParameterizedTestSuiteRegistry::get_test_suite_pattern_holder_random_number_generator_test(
                    UnitTest::parameterized_test_registry(UnitTest::get_instance()),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t.p(),
                            c"RandomNumberGeneratorTest".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t.live()
                    },
                    {
                        CodeLocation::construct(
                            t_2.p(),
                            {
                                <basic_string<i8>>::construct_with_s(
                                    t_3.p(),
                                    c"../../test/unittests/base/utils/random-number-generator-unittest.cc".as_ptr(),
                                    rt::zeroed!(allocator<i8>),
                                );
                                t_3.live()
                            },
                            73,
                        );
                        t_2.live()
                    },
                ),
                c"RandomNumberGeneratorTest".as_ptr(),
                c"NextDoubleReturnsValueBetween0And1".as_ptr(),
                rt::new_at(
                    rt::operator_new(size_of::<TestMetaFactoryVtable<Self, i32>>())
                        as *mut TestMetaFactoryVtable<Self, i32>,
                    TestMetaFactoryVtable::<Self, i32>::new(),
                ) as *mut TestMetaFactoryBase<i32>,
                {
                    CodeLocation::construct(
                        t_5.p(),
                        {
                            <basic_string<i8>>::construct_with_s(
                                t_4.p(),
                                c"../../test/unittests/base/utils/random-number-generator-unittest.cc".as_ptr(),
                                rt::zeroed!(allocator<i8>),
                            );
                            t_4.live()
                        },
                        73,
                    );
                    t_5.live()
                },
            );
        }
        0
    }

    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        RandomNumberGeneratorTest::construct(this as *mut RandomNumberGeneratorTest);
        *(this as *mut *const rt::Table) =
            &raw const RANDOM_NUMBER_GENERATOR_TEST_NEXT_DOUBLE_RETURNS_VALUE_BETWEEN0_AND1_TEST_VTABLE.0.0.slots
                as *const rt::Table;
        (*this).base.base.base_with_param_interface.vptr =
            &raw const RANDOM_NUMBER_GENERATOR_TEST_NEXT_DOUBLE_RETURNS_VALUE_BETWEEN0_AND1_TEST_VTABLE.0.1.slots
                as *const rt::Table;
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RandomNumberGeneratorTestNextDoubleReturnsValueBetween0And1TestVtable {
    pub destroy: unsafe fn(*mut RandomNumberGeneratorTestNextDoubleReturnsValueBetween0And1Test),
    pub delete: unsafe fn(*mut RandomNumberGeneratorTestNextDoubleReturnsValueBetween0And1Test),
    pub set_up: unsafe fn(*mut RandomNumberGeneratorTestNextDoubleReturnsValueBetween0And1Test),
    pub tear_down: unsafe fn(*mut RandomNumberGeneratorTestNextDoubleReturnsValueBetween0And1Test),
    pub test_body: unsafe fn(*mut RandomNumberGeneratorTestNextDoubleReturnsValueBetween0And1Test),
    pub setup: unsafe fn(
        *mut RandomNumberGeneratorTestNextDoubleReturnsValueBetween0And1Test,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RANDOM_NUMBER_GENERATOR_TEST_NEXT_DOUBLE_RETURNS_VALUE_BETWEEN0_AND1_TEST_VTABLE: rt::Const<(
    rt::VTable<RandomNumberGeneratorTestNextDoubleReturnsValueBetween0And1TestVtable>,
    rt::VTable<WithParamInterface<i32>>,
)> = rt::Const::new((
    rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: RandomNumberGeneratorTestNextDoubleReturnsValueBetween0And1TestVtable {
            destroy: RandomNumberGeneratorTestNextDoubleReturnsValueBetween0And1Test::destroy,
            delete: |p0| unsafe {
                RandomNumberGeneratorTestNextDoubleReturnsValueBetween0And1Test::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
            tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
            test_body: RandomNumberGeneratorTestNextDoubleReturnsValueBetween0And1Test::test_body,
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        },
    },
    rt::VTable {
        offset_to_top: -(offset_of!(
            RandomNumberGeneratorTestNextDoubleReturnsValueBetween0And1Test,
            base.base.base_with_param_interface
        ) as isize),
        type_info: std::ptr::null(),
        slots: WithParamInterface::<i32> {
            destroy: |p0| unsafe {
                RandomNumberGeneratorTestNextDoubleReturnsValueBetween0And1Test::destroy((p0 as *mut u8).sub(
                    offset_of!(
                        RandomNumberGeneratorTestNextDoubleReturnsValueBetween0And1Test,
                        base.base.base_with_param_interface
                    ),
                )
                    as *mut RandomNumberGeneratorTestNextDoubleReturnsValueBetween0And1Test)
            },
            delete: |p0| unsafe {
                RandomNumberGeneratorTestNextDoubleReturnsValueBetween0And1Test::destroy((p0 as *mut u8).sub(
                    offset_of!(
                        RandomNumberGeneratorTestNextDoubleReturnsValueBetween0And1Test,
                        base.base.base_with_param_interface
                    ),
                )
                    as *mut RandomNumberGeneratorTestNextDoubleReturnsValueBetween0And1Test);
                rt::operator_delete((p0 as *mut u8).sub(offset_of!(
                    RandomNumberGeneratorTestNextDoubleReturnsValueBetween0And1Test,
                    base.base.base_with_param_interface
                )) as *mut rt::c_void);
            },
            _of: std::marker::PhantomData,
        },
    },
));

// Official release builds strip all fatal messages for saving binary size,
// see src/base/logging.h.

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RandomNumberGeneratorNextSampleInvalidParamTest {
    pub base: Test,
}

impl RandomNumberGeneratorNextSampleInvalidParamTest {
    pub unsafe fn test_body(this: *mut Self) {
        let mut jump: i32 = 0;
        rt::local!(rng = RandomNumberGenerator::construct_with_seed(123));
        rt::scoped!(VectorElementOfImplCorpusTypeAllocator, sample = VectorElementOfImplCorpusTypeAllocator::new());
        loop {
            if jump == 0 && always_true() {
                let mut gtest_dt = std::ptr::null_mut::<DeathTest>();
                if {
                    rt::temp!(t, MatcherString);
                    !DeathTest::create(
                        c"sample = rng.NextSample(10, 11)".as_ptr(),
                        {
                            make_death_test_matcher(t.p(), c"Check failed: n <= max".as_ptr());
                            t.live()
                        },
                        c"../../test/unittests/base/utils/random-number-generator-unittest.cc".as_ptr(),
                        94,
                        &raw mut gtest_dt,
                    )
                } {
                    jump = 1;
                    continue;
                }
                if !gtest_dt.is_null() {
                    let _gtest_dt_ptr = rt::scoped(UniquePtrDeathTest::with_p(gtest_dt));
                    match TestRole::test_role(((**(gtest_dt as *const *const DeathTestVtable)).assume_role)(gtest_dt)) {
                        TestRole::OVERSEE_TEST => {
                            if !DeathTestImpl::passed(
                                gtest_dt as *mut DeathTestImpl,
                                exited_unsuccessfully(ForkingDeathTest::wait(gtest_dt as *mut ForkingDeathTest)),
                            ) {
                                jump = 1;
                                continue;
                            }
                        }
                        TestRole::EXECUTE_TEST => {
                            let _gtest_sentinel = rt::scoped(ReturnSentinel::new(gtest_dt));
                            if always_true() {
                                {
                                    rt::temp!(t, VectorElementOfImplCorpusTypeAllocator);
                                    RandomNumberGenerator::next_sample(t.p(), rng, 10, 11);
                                    VectorElementOfImplCorpusTypeAllocator::assign_move(&raw mut sample, t.live());
                                }
                            }
                            DeathTestImpl::abort(
                                gtest_dt as *mut DeathTestImpl,
                                DeathTestAbortReason::TEST_DID_NOT_DIE,
                            );
                        }
                    }
                }
            } else {
                jump = 0;
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::FatalFailure,
                        c"../../test/unittests/base/utils/random-number-generator-unittest.cc".as_ptr(),
                        94,
                        DeathTest::last_message(),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
                return;
            }
            break;
        }
    }
}

pub static TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_test_info() {
    *TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrRandomNumberGeneratorNextSampleInvalidParamTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"RandomNumberGenerator".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"NextSampleInvalidParam".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/base/utils/random-number-generator-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    90,
                );
                t_2.live()
            },
            get_test_type_id(),
            SuiteApiResolver::<Test>::get_set_up_case_or_suite(
                c"../../test/unittests/base/utils/random-number-generator-unittest.cc".as_ptr(),
                90,
            ),
            SuiteApiResolver::<Test>::get_tear_down_case_or_suite(
                c"../../test/unittests/base/utils/random-number-generator-unittest.cc".as_ptr(),
                90,
            ),
            UniquePtrRandomNumberGeneratorNextSampleInvalidParamTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<RandomNumberGeneratorNextSampleInvalidParamTest>>(TestFactoryImplVtable::<RandomNumberGeneratorNextSampleInvalidParamTest>::new_random_number_generator_next_sample_invalid_param_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RandomNumberGeneratorNextSampleInvalidParamTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Test::construct(this as *mut Test);
        (*this).base.vptr =
            &raw const RANDOM_NUMBER_GENERATOR_NEXT_SAMPLE_INVALID_PARAM_TEST_VTABLE.0.0.slots as *const rt::Table;
        // Official release builds strip all fatal messages for saving binary size,
        // see src/base/logging.h.
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Test::destroy(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RandomNumberGeneratorNextSampleInvalidParamTestVtable {
    pub destroy: unsafe fn(*mut RandomNumberGeneratorNextSampleInvalidParamTest),
    pub delete: unsafe fn(*mut RandomNumberGeneratorNextSampleInvalidParamTest),
    pub set_up: unsafe fn(*mut RandomNumberGeneratorNextSampleInvalidParamTest),
    pub tear_down: unsafe fn(*mut RandomNumberGeneratorNextSampleInvalidParamTest),
    pub test_body: unsafe fn(*mut RandomNumberGeneratorNextSampleInvalidParamTest),
    pub setup: unsafe fn(*mut RandomNumberGeneratorNextSampleInvalidParamTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RANDOM_NUMBER_GENERATOR_NEXT_SAMPLE_INVALID_PARAM_TEST_VTABLE: rt::Const<(
    rt::VTable<RandomNumberGeneratorNextSampleInvalidParamTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RandomNumberGeneratorNextSampleInvalidParamTestVtable {
        destroy: RandomNumberGeneratorNextSampleInvalidParamTest::destroy,
        delete: |p0| unsafe {
            RandomNumberGeneratorNextSampleInvalidParamTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RandomNumberGeneratorNextSampleInvalidParamTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RandomNumberGeneratorNextSampleSlowInvalidParam1Test {
    pub base: Test,
}

impl RandomNumberGeneratorNextSampleSlowInvalidParam1Test {
    pub unsafe fn test_body(this: *mut Self) {
        let mut jump: i32 = 0;
        rt::local!(rng = RandomNumberGenerator::construct_with_seed(123));
        rt::scoped!(VectorElementOfImplCorpusTypeAllocator, sample = VectorElementOfImplCorpusTypeAllocator::new());
        loop {
            if jump == 0 && always_true() {
                let mut gtest_dt = std::ptr::null_mut::<DeathTest>();
                if {
                    rt::temp!(t, MatcherString);
                    !DeathTest::create(
                        c"sample = rng.NextSampleSlow(10, 11)".as_ptr(),
                        {
                            make_death_test_matcher(t.p(), c"Check failed: max - excluded.size".as_ptr());
                            t.live()
                        },
                        c"../../test/unittests/base/utils/random-number-generator-unittest.cc".as_ptr(),
                        101,
                        &raw mut gtest_dt,
                    )
                } {
                    jump = 1;
                    continue;
                }
                if !gtest_dt.is_null() {
                    let _gtest_dt_ptr = rt::scoped(UniquePtrDeathTest::with_p(gtest_dt));
                    match TestRole::test_role(((**(gtest_dt as *const *const DeathTestVtable)).assume_role)(gtest_dt)) {
                        TestRole::OVERSEE_TEST => {
                            if !DeathTestImpl::passed(
                                gtest_dt as *mut DeathTestImpl,
                                exited_unsuccessfully(ForkingDeathTest::wait(gtest_dt as *mut ForkingDeathTest)),
                            ) {
                                jump = 1;
                                continue;
                            }
                        }
                        TestRole::EXECUTE_TEST => {
                            let _gtest_sentinel = rt::scoped(ReturnSentinel::new(gtest_dt));
                            if always_true() {
                                {
                                    rt::temp!(t, UnorderedSetUsize);
                                    rt::temp!(t_2, VectorElementOfImplCorpusTypeAllocator);
                                    RandomNumberGenerator::next_sample_slow(t_2.p(), rng, 10, 11, {
                                        *t.p() = UnorderedSetUsize::new();
                                        t.live()
                                    });
                                    VectorElementOfImplCorpusTypeAllocator::assign_move(&raw mut sample, t_2.live());
                                }
                            }
                            DeathTestImpl::abort(
                                gtest_dt as *mut DeathTestImpl,
                                DeathTestAbortReason::TEST_DID_NOT_DIE,
                            );
                        }
                    }
                }
            } else {
                jump = 0;
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::FatalFailure,
                        c"../../test/unittests/base/utils/random-number-generator-unittest.cc".as_ptr(),
                        101,
                        DeathTest::last_message(),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
                return;
            }
            break;
        }
    }
}

pub static RANDOM_NUMBER_GENERATOR_NEXT_SAMPLE_SLOW_INVALID_PARAM1_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_random_number_generator_next_sample_slow_invalid_param1_test_test_info() {
    *RANDOM_NUMBER_GENERATOR_NEXT_SAMPLE_SLOW_INVALID_PARAM1_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrRandomNumberGeneratorNextSampleSlowInvalidParam1Test);
        <basic_string<i8>>::construct_with_s(t.p(), c"RandomNumberGenerator".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"NextSampleSlowInvalidParam1".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/base/utils/random-number-generator-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    97,
                );
                t_2.live()
            },
            get_test_type_id(),
            SuiteApiResolver::<Test>::get_set_up_case_or_suite(
                c"../../test/unittests/base/utils/random-number-generator-unittest.cc".as_ptr(),
                97,
            ),
            SuiteApiResolver::<Test>::get_tear_down_case_or_suite(
                c"../../test/unittests/base/utils/random-number-generator-unittest.cc".as_ptr(),
                97,
            ),
            UniquePtrRandomNumberGeneratorNextSampleSlowInvalidParam1Test::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<RandomNumberGeneratorNextSampleSlowInvalidParam1Test>>(TestFactoryImplVtable::<RandomNumberGeneratorNextSampleSlowInvalidParam1Test>::new_random_number_generator_next_sample_slow_invalid_param1_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RandomNumberGeneratorNextSampleSlowInvalidParam1Test {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Test::construct(this as *mut Test);
        (*this).base.vptr = &raw const RANDOM_NUMBER_GENERATOR_NEXT_SAMPLE_SLOW_INVALID_PARAM1_TEST_VTABLE.0.0.slots
            as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Test::destroy(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RandomNumberGeneratorNextSampleSlowInvalidParam1TestVtable {
    pub destroy: unsafe fn(*mut RandomNumberGeneratorNextSampleSlowInvalidParam1Test),
    pub delete: unsafe fn(*mut RandomNumberGeneratorNextSampleSlowInvalidParam1Test),
    pub set_up: unsafe fn(*mut RandomNumberGeneratorNextSampleSlowInvalidParam1Test),
    pub tear_down: unsafe fn(*mut RandomNumberGeneratorNextSampleSlowInvalidParam1Test),
    pub test_body: unsafe fn(*mut RandomNumberGeneratorNextSampleSlowInvalidParam1Test),
    pub setup:
        unsafe fn(*mut RandomNumberGeneratorNextSampleSlowInvalidParam1Test) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RANDOM_NUMBER_GENERATOR_NEXT_SAMPLE_SLOW_INVALID_PARAM1_TEST_VTABLE: rt::Const<(
    rt::VTable<RandomNumberGeneratorNextSampleSlowInvalidParam1TestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RandomNumberGeneratorNextSampleSlowInvalidParam1TestVtable {
        destroy: RandomNumberGeneratorNextSampleSlowInvalidParam1Test::destroy,
        delete: |p0| unsafe {
            RandomNumberGeneratorNextSampleSlowInvalidParam1Test::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RandomNumberGeneratorNextSampleSlowInvalidParam1Test::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RandomNumberGeneratorNextSampleSlowInvalidParam2Test {
    pub base: Test,
}

impl RandomNumberGeneratorNextSampleSlowInvalidParam2Test {
    pub unsafe fn test_body(this: *mut Self) {
        let mut jump: i32 = 0;
        rt::local!(rng = RandomNumberGenerator::construct_with_seed(123));
        rt::scoped!(VectorElementOfImplCorpusTypeAllocator, sample = VectorElementOfImplCorpusTypeAllocator::new());
        loop {
            if jump == 0 && always_true() {
                let mut gtest_dt = std::ptr::null_mut::<DeathTest>();
                if {
                    rt::temp!(t, MatcherString);
                    !DeathTest::create(
                        c"sample = rng.NextSampleSlow(5, 3, {0, 2, 3})".as_ptr(),
                        {
                            make_death_test_matcher(t.p(), c"Check failed: max - excluded.size".as_ptr());
                            t.live()
                        },
                        c"../../test/unittests/base/utils/random-number-generator-unittest.cc".as_ptr(),
                        108,
                        &raw mut gtest_dt,
                    )
                } {
                    jump = 1;
                    continue;
                }
                if !gtest_dt.is_null() {
                    let _gtest_dt_ptr = rt::scoped(UniquePtrDeathTest::with_p(gtest_dt));
                    match TestRole::test_role(((**(gtest_dt as *const *const DeathTestVtable)).assume_role)(gtest_dt)) {
                        TestRole::OVERSEE_TEST => {
                            if !DeathTestImpl::passed(
                                gtest_dt as *mut DeathTestImpl,
                                exited_unsuccessfully(ForkingDeathTest::wait(gtest_dt as *mut ForkingDeathTest)),
                            ) {
                                jump = 1;
                                continue;
                            }
                        }
                        TestRole::EXECUTE_TEST => {
                            let _gtest_sentinel = rt::scoped(ReturnSentinel::new(gtest_dt));
                            if always_true() {
                                {
                                    let mut t = rt::room!([usize; 3]);
                                    rt::temp!(t_3, UnorderedSetUsize);
                                    rt::temp!(t_2, VectorElementOfImplCorpusTypeAllocator);
                                    RandomNumberGenerator::next_sample_slow(t_2.p(), rng, 5, 3, {
                                        UnorderedSetUsize::construct(
                                            t_3.p(),
                                            initializer_list::<usize> {
                                                __begin: {
                                                    t = [0, 2, 3];
                                                    &raw const t
                                                }
                                                    as *const usize,
                                                __size: 3,
                                            },
                                        );
                                        t_3.live()
                                    });
                                    VectorElementOfImplCorpusTypeAllocator::assign_move(&raw mut sample, t_2.live());
                                }
                            }
                            DeathTestImpl::abort(
                                gtest_dt as *mut DeathTestImpl,
                                DeathTestAbortReason::TEST_DID_NOT_DIE,
                            );
                        }
                    }
                }
            } else {
                jump = 0;
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::FatalFailure,
                        c"../../test/unittests/base/utils/random-number-generator-unittest.cc".as_ptr(),
                        108,
                        DeathTest::last_message(),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
                return;
            }
            break;
        }
    }
}

pub static RANDOM_NUMBER_GENERATOR_NEXT_SAMPLE_SLOW_INVALID_PARAM2_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_random_number_generator_next_sample_slow_invalid_param2_test_test_info() {
    *RANDOM_NUMBER_GENERATOR_NEXT_SAMPLE_SLOW_INVALID_PARAM2_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrRandomNumberGeneratorNextSampleSlowInvalidParam2Test);
        <basic_string<i8>>::construct_with_s(t.p(), c"RandomNumberGenerator".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"NextSampleSlowInvalidParam2".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/base/utils/random-number-generator-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    104,
                );
                t_2.live()
            },
            get_test_type_id(),
            SuiteApiResolver::<Test>::get_set_up_case_or_suite(
                c"../../test/unittests/base/utils/random-number-generator-unittest.cc".as_ptr(),
                104,
            ),
            SuiteApiResolver::<Test>::get_tear_down_case_or_suite(
                c"../../test/unittests/base/utils/random-number-generator-unittest.cc".as_ptr(),
                104,
            ),
            UniquePtrRandomNumberGeneratorNextSampleSlowInvalidParam2Test::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<RandomNumberGeneratorNextSampleSlowInvalidParam2Test>>(TestFactoryImplVtable::<RandomNumberGeneratorNextSampleSlowInvalidParam2Test>::new_random_number_generator_next_sample_slow_invalid_param2_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RandomNumberGeneratorNextSampleSlowInvalidParam2Test {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Test::construct(this as *mut Test);
        (*this).base.vptr = &raw const RANDOM_NUMBER_GENERATOR_NEXT_SAMPLE_SLOW_INVALID_PARAM2_TEST_VTABLE.0.0.slots
            as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Test::destroy(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RandomNumberGeneratorNextSampleSlowInvalidParam2TestVtable {
    pub destroy: unsafe fn(*mut RandomNumberGeneratorNextSampleSlowInvalidParam2Test),
    pub delete: unsafe fn(*mut RandomNumberGeneratorNextSampleSlowInvalidParam2Test),
    pub set_up: unsafe fn(*mut RandomNumberGeneratorNextSampleSlowInvalidParam2Test),
    pub tear_down: unsafe fn(*mut RandomNumberGeneratorNextSampleSlowInvalidParam2Test),
    pub test_body: unsafe fn(*mut RandomNumberGeneratorNextSampleSlowInvalidParam2Test),
    pub setup:
        unsafe fn(*mut RandomNumberGeneratorNextSampleSlowInvalidParam2Test) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RANDOM_NUMBER_GENERATOR_NEXT_SAMPLE_SLOW_INVALID_PARAM2_TEST_VTABLE: rt::Const<(
    rt::VTable<RandomNumberGeneratorNextSampleSlowInvalidParam2TestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RandomNumberGeneratorNextSampleSlowInvalidParam2TestVtable {
        destroy: RandomNumberGeneratorNextSampleSlowInvalidParam2Test::destroy,
        delete: |p0| unsafe {
            RandomNumberGeneratorNextSampleSlowInvalidParam2Test::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RandomNumberGeneratorNextSampleSlowInvalidParam2Test::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RandomNumberGeneratorTestNextSample0Test {
    pub base: RandomNumberGeneratorTest,
}

impl RandomNumberGeneratorTestNextSample0Test {
    pub unsafe fn test_body(this: *mut Self) {
        let m: usize = 1;
        rt::local!(
            rng = RandomNumberGenerator::construct_with_seed(*WithParamInterface_2::<i32>::get_param() as isize)
        );
        test_next_sample(rng, m, 0, false);
    }
}

pub static RANDOM_NUMBER_GENERATOR_TEST_NEXT_SAMPLE0_TEST_GTEST_REGISTERING_DUMMY: rt::Global<i32> =
    rt::Global::zeroed();

pub unsafe fn start_random_number_generator_test_next_sample0_test_gtest_registering_dummy() {
    *RANDOM_NUMBER_GENERATOR_TEST_NEXT_SAMPLE0_TEST_GTEST_REGISTERING_DUMMY.p() =
        RandomNumberGeneratorTestNextSample0Test::add_to_registry();
}

impl RandomNumberGeneratorTestNextSample0Test {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        RandomNumberGeneratorTest::destroy(this as *mut RandomNumberGeneratorTest);
    }

    #[inline]
    pub unsafe fn add_to_registry() -> i32 {
        {
            rt::temp!(t, basic_string<i8>);
            rt::temp!(t_3, basic_string<i8>);
            rt::temp!(t_2, CodeLocation);
            rt::temp!(t_4, basic_string<i8>);
            rt::temp!(t_5, CodeLocation);
            ParameterizedTestSuiteInfoVtable::<RandomNumberGeneratorTest, i32>::add_test_pattern(
                ParameterizedTestSuiteRegistry::get_test_suite_pattern_holder_random_number_generator_test(
                    UnitTest::parameterized_test_registry(UnitTest::get_instance()),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t.p(),
                            c"RandomNumberGeneratorTest".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t.live()
                    },
                    {
                        CodeLocation::construct(
                            t_2.p(),
                            {
                                <basic_string<i8>>::construct_with_s(
                                    t_3.p(),
                                    c"../../test/unittests/base/utils/random-number-generator-unittest.cc".as_ptr(),
                                    rt::zeroed!(allocator<i8>),
                                );
                                t_3.live()
                            },
                            113,
                        );
                        t_2.live()
                    },
                ),
                c"RandomNumberGeneratorTest".as_ptr(),
                c"NextSample0".as_ptr(),
                rt::new_at(
                    rt::operator_new(size_of::<TestMetaFactoryVtable<Self, i32>>())
                        as *mut TestMetaFactoryVtable<Self, i32>,
                    TestMetaFactoryVtable::<Self, i32>::new(),
                ) as *mut TestMetaFactoryBase<i32>,
                {
                    CodeLocation::construct(
                        t_5.p(),
                        {
                            <basic_string<i8>>::construct_with_s(
                                t_4.p(),
                                c"../../test/unittests/base/utils/random-number-generator-unittest.cc".as_ptr(),
                                rt::zeroed!(allocator<i8>),
                            );
                            t_4.live()
                        },
                        113,
                    );
                    t_5.live()
                },
            );
        }
        0
    }

    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        RandomNumberGeneratorTest::construct(this as *mut RandomNumberGeneratorTest);
        *(this as *mut *const rt::Table) =
            &raw const RANDOM_NUMBER_GENERATOR_TEST_NEXT_SAMPLE0_TEST_VTABLE.0.0.slots as *const rt::Table;
        (*this).base.base.base_with_param_interface.vptr =
            &raw const RANDOM_NUMBER_GENERATOR_TEST_NEXT_SAMPLE0_TEST_VTABLE.0.1.slots as *const rt::Table;
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RandomNumberGeneratorTestNextSample0TestVtable {
    pub destroy: unsafe fn(*mut RandomNumberGeneratorTestNextSample0Test),
    pub delete: unsafe fn(*mut RandomNumberGeneratorTestNextSample0Test),
    pub set_up: unsafe fn(*mut RandomNumberGeneratorTestNextSample0Test),
    pub tear_down: unsafe fn(*mut RandomNumberGeneratorTestNextSample0Test),
    pub test_body: unsafe fn(*mut RandomNumberGeneratorTestNextSample0Test),
    pub setup: unsafe fn(*mut RandomNumberGeneratorTestNextSample0Test) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RANDOM_NUMBER_GENERATOR_TEST_NEXT_SAMPLE0_TEST_VTABLE: rt::Const<(
    rt::VTable<RandomNumberGeneratorTestNextSample0TestVtable>,
    rt::VTable<WithParamInterface<i32>>,
)> = rt::Const::new((
    rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: RandomNumberGeneratorTestNextSample0TestVtable {
            destroy: RandomNumberGeneratorTestNextSample0Test::destroy,
            delete: |p0| unsafe {
                RandomNumberGeneratorTestNextSample0Test::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
            tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
            test_body: RandomNumberGeneratorTestNextSample0Test::test_body,
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        },
    },
    rt::VTable {
        offset_to_top: -(offset_of!(RandomNumberGeneratorTestNextSample0Test, base.base.base_with_param_interface)
            as isize),
        type_info: std::ptr::null(),
        slots: WithParamInterface::<i32> {
            destroy: |p0| unsafe {
                RandomNumberGeneratorTestNextSample0Test::destroy(
                    (p0 as *mut u8)
                        .sub(offset_of!(RandomNumberGeneratorTestNextSample0Test, base.base.base_with_param_interface))
                        as *mut RandomNumberGeneratorTestNextSample0Test,
                )
            },
            delete: |p0| unsafe {
                RandomNumberGeneratorTestNextSample0Test::destroy(
                    (p0 as *mut u8)
                        .sub(offset_of!(RandomNumberGeneratorTestNextSample0Test, base.base.base_with_param_interface))
                        as *mut RandomNumberGeneratorTestNextSample0Test,
                );
                rt::operator_delete(
                    (p0 as *mut u8)
                        .sub(offset_of!(RandomNumberGeneratorTestNextSample0Test, base.base.base_with_param_interface))
                        as *mut rt::c_void,
                );
            },
            _of: std::marker::PhantomData,
        },
    },
));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RandomNumberGeneratorTestNextSampleSlow0Test {
    pub base: RandomNumberGeneratorTest,
}

impl RandomNumberGeneratorTestNextSampleSlow0Test {
    pub unsafe fn test_body(this: *mut Self) {
        let m: usize = 1;
        rt::local!(
            rng = RandomNumberGenerator::construct_with_seed(*WithParamInterface_2::<i32>::get_param() as isize)
        );
        test_next_sample(rng, m, 0, true);
    }
}

pub static RANDOM_NUMBER_GENERATOR_TEST_NEXT_SAMPLE_SLOW0_TEST_GTEST_REGISTERING_DUMMY: rt::Global<i32> =
    rt::Global::zeroed();

pub unsafe fn start_random_number_generator_test_next_sample_slow0_test_gtest_registering_dummy() {
    *RANDOM_NUMBER_GENERATOR_TEST_NEXT_SAMPLE_SLOW0_TEST_GTEST_REGISTERING_DUMMY.p() =
        RandomNumberGeneratorTestNextSampleSlow0Test::add_to_registry();
}

impl RandomNumberGeneratorTestNextSampleSlow0Test {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        RandomNumberGeneratorTest::destroy(this as *mut RandomNumberGeneratorTest);
    }

    #[inline]
    pub unsafe fn add_to_registry() -> i32 {
        {
            rt::temp!(t, basic_string<i8>);
            rt::temp!(t_3, basic_string<i8>);
            rt::temp!(t_2, CodeLocation);
            rt::temp!(t_4, basic_string<i8>);
            rt::temp!(t_5, CodeLocation);
            ParameterizedTestSuiteInfoVtable::<RandomNumberGeneratorTest, i32>::add_test_pattern(
                ParameterizedTestSuiteRegistry::get_test_suite_pattern_holder_random_number_generator_test(
                    UnitTest::parameterized_test_registry(UnitTest::get_instance()),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t.p(),
                            c"RandomNumberGeneratorTest".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t.live()
                    },
                    {
                        CodeLocation::construct(
                            t_2.p(),
                            {
                                <basic_string<i8>>::construct_with_s(
                                    t_3.p(),
                                    c"../../test/unittests/base/utils/random-number-generator-unittest.cc".as_ptr(),
                                    rt::zeroed!(allocator<i8>),
                                );
                                t_3.live()
                            },
                            120,
                        );
                        t_2.live()
                    },
                ),
                c"RandomNumberGeneratorTest".as_ptr(),
                c"NextSampleSlow0".as_ptr(),
                rt::new_at(
                    rt::operator_new(size_of::<TestMetaFactoryVtable<Self, i32>>())
                        as *mut TestMetaFactoryVtable<Self, i32>,
                    TestMetaFactoryVtable::<Self, i32>::new(),
                ) as *mut TestMetaFactoryBase<i32>,
                {
                    CodeLocation::construct(
                        t_5.p(),
                        {
                            <basic_string<i8>>::construct_with_s(
                                t_4.p(),
                                c"../../test/unittests/base/utils/random-number-generator-unittest.cc".as_ptr(),
                                rt::zeroed!(allocator<i8>),
                            );
                            t_4.live()
                        },
                        120,
                    );
                    t_5.live()
                },
            );
        }
        0
    }

    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        RandomNumberGeneratorTest::construct(this as *mut RandomNumberGeneratorTest);
        *(this as *mut *const rt::Table) =
            &raw const RANDOM_NUMBER_GENERATOR_TEST_NEXT_SAMPLE_SLOW0_TEST_VTABLE.0.0.slots as *const rt::Table;
        (*this).base.base.base_with_param_interface.vptr =
            &raw const RANDOM_NUMBER_GENERATOR_TEST_NEXT_SAMPLE_SLOW0_TEST_VTABLE.0.1.slots as *const rt::Table;
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RandomNumberGeneratorTestNextSampleSlow0TestVtable {
    pub destroy: unsafe fn(*mut RandomNumberGeneratorTestNextSampleSlow0Test),
    pub delete: unsafe fn(*mut RandomNumberGeneratorTestNextSampleSlow0Test),
    pub set_up: unsafe fn(*mut RandomNumberGeneratorTestNextSampleSlow0Test),
    pub tear_down: unsafe fn(*mut RandomNumberGeneratorTestNextSampleSlow0Test),
    pub test_body: unsafe fn(*mut RandomNumberGeneratorTestNextSampleSlow0Test),
    pub setup: unsafe fn(*mut RandomNumberGeneratorTestNextSampleSlow0Test) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RANDOM_NUMBER_GENERATOR_TEST_NEXT_SAMPLE_SLOW0_TEST_VTABLE: rt::Const<(
    rt::VTable<RandomNumberGeneratorTestNextSampleSlow0TestVtable>,
    rt::VTable<WithParamInterface<i32>>,
)> =
    rt::Const::new((
        rt::VTable {
            offset_to_top: 0,
            type_info: std::ptr::null(),
            slots: RandomNumberGeneratorTestNextSampleSlow0TestVtable {
                destroy: RandomNumberGeneratorTestNextSampleSlow0Test::destroy,
                delete: |p0| unsafe {
                    RandomNumberGeneratorTestNextSampleSlow0Test::destroy(p0);
                    rt::operator_delete(p0 as *mut rt::c_void);
                },
                set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
                tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
                test_body: RandomNumberGeneratorTestNextSampleSlow0Test::test_body,
                setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
            },
        },
        rt::VTable {
            offset_to_top: -(offset_of!(
                RandomNumberGeneratorTestNextSampleSlow0Test,
                base.base.base_with_param_interface
            ) as isize),
            type_info: std::ptr::null(),
            slots: WithParamInterface::<i32> {
                destroy: |p0| unsafe {
                    RandomNumberGeneratorTestNextSampleSlow0Test::destroy((p0 as *mut u8).sub(offset_of!(
                        RandomNumberGeneratorTestNextSampleSlow0Test,
                        base.base.base_with_param_interface
                    ))
                        as *mut RandomNumberGeneratorTestNextSampleSlow0Test)
                },
                delete: |p0| unsafe {
                    RandomNumberGeneratorTestNextSampleSlow0Test::destroy((p0 as *mut u8).sub(offset_of!(
                        RandomNumberGeneratorTestNextSampleSlow0Test,
                        base.base.base_with_param_interface
                    ))
                        as *mut RandomNumberGeneratorTestNextSampleSlow0Test);
                    rt::operator_delete((p0 as *mut u8).sub(offset_of!(
                        RandomNumberGeneratorTestNextSampleSlow0Test,
                        base.base.base_with_param_interface
                    )) as *mut rt::c_void);
                },
                _of: std::marker::PhantomData,
            },
        },
    ));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RandomNumberGeneratorTestNextSample1Test {
    pub base: RandomNumberGeneratorTest,
}

impl RandomNumberGeneratorTestNextSample1Test {
    pub unsafe fn test_body(this: *mut Self) {
        let m: usize = 10;
        rt::local!(
            rng = RandomNumberGenerator::construct_with_seed(*WithParamInterface_2::<i32>::get_param() as isize)
        );
        for _ in 0..MAX_RUNS {
            test_next_sample(rng, m, 1, false);
        }
    }
}

pub static RANDOM_NUMBER_GENERATOR_TEST_NEXT_SAMPLE1_TEST_GTEST_REGISTERING_DUMMY: rt::Global<i32> =
    rt::Global::zeroed();

pub unsafe fn start_random_number_generator_test_next_sample1_test_gtest_registering_dummy() {
    *RANDOM_NUMBER_GENERATOR_TEST_NEXT_SAMPLE1_TEST_GTEST_REGISTERING_DUMMY.p() =
        RandomNumberGeneratorTestNextSample1Test::add_to_registry();
}

impl RandomNumberGeneratorTestNextSample1Test {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        RandomNumberGeneratorTest::destroy(this as *mut RandomNumberGeneratorTest);
    }

    #[inline]
    pub unsafe fn add_to_registry() -> i32 {
        {
            rt::temp!(t, basic_string<i8>);
            rt::temp!(t_3, basic_string<i8>);
            rt::temp!(t_2, CodeLocation);
            rt::temp!(t_4, basic_string<i8>);
            rt::temp!(t_5, CodeLocation);
            ParameterizedTestSuiteInfoVtable::<RandomNumberGeneratorTest, i32>::add_test_pattern(
                ParameterizedTestSuiteRegistry::get_test_suite_pattern_holder_random_number_generator_test(
                    UnitTest::parameterized_test_registry(UnitTest::get_instance()),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t.p(),
                            c"RandomNumberGeneratorTest".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t.live()
                    },
                    {
                        CodeLocation::construct(
                            t_2.p(),
                            {
                                <basic_string<i8>>::construct_with_s(
                                    t_3.p(),
                                    c"../../test/unittests/base/utils/random-number-generator-unittest.cc".as_ptr(),
                                    rt::zeroed!(allocator<i8>),
                                );
                                t_3.live()
                            },
                            127,
                        );
                        t_2.live()
                    },
                ),
                c"RandomNumberGeneratorTest".as_ptr(),
                c"NextSample1".as_ptr(),
                rt::new_at(
                    rt::operator_new(size_of::<TestMetaFactoryVtable<Self, i32>>())
                        as *mut TestMetaFactoryVtable<Self, i32>,
                    TestMetaFactoryVtable::<Self, i32>::new(),
                ) as *mut TestMetaFactoryBase<i32>,
                {
                    CodeLocation::construct(
                        t_5.p(),
                        {
                            <basic_string<i8>>::construct_with_s(
                                t_4.p(),
                                c"../../test/unittests/base/utils/random-number-generator-unittest.cc".as_ptr(),
                                rt::zeroed!(allocator<i8>),
                            );
                            t_4.live()
                        },
                        127,
                    );
                    t_5.live()
                },
            );
        }
        0
    }

    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        RandomNumberGeneratorTest::construct(this as *mut RandomNumberGeneratorTest);
        *(this as *mut *const rt::Table) =
            &raw const RANDOM_NUMBER_GENERATOR_TEST_NEXT_SAMPLE1_TEST_VTABLE.0.0.slots as *const rt::Table;
        (*this).base.base.base_with_param_interface.vptr =
            &raw const RANDOM_NUMBER_GENERATOR_TEST_NEXT_SAMPLE1_TEST_VTABLE.0.1.slots as *const rt::Table;
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RandomNumberGeneratorTestNextSample1TestVtable {
    pub destroy: unsafe fn(*mut RandomNumberGeneratorTestNextSample1Test),
    pub delete: unsafe fn(*mut RandomNumberGeneratorTestNextSample1Test),
    pub set_up: unsafe fn(*mut RandomNumberGeneratorTestNextSample1Test),
    pub tear_down: unsafe fn(*mut RandomNumberGeneratorTestNextSample1Test),
    pub test_body: unsafe fn(*mut RandomNumberGeneratorTestNextSample1Test),
    pub setup: unsafe fn(*mut RandomNumberGeneratorTestNextSample1Test) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RANDOM_NUMBER_GENERATOR_TEST_NEXT_SAMPLE1_TEST_VTABLE: rt::Const<(
    rt::VTable<RandomNumberGeneratorTestNextSample1TestVtable>,
    rt::VTable<WithParamInterface<i32>>,
)> = rt::Const::new((
    rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: RandomNumberGeneratorTestNextSample1TestVtable {
            destroy: RandomNumberGeneratorTestNextSample1Test::destroy,
            delete: |p0| unsafe {
                RandomNumberGeneratorTestNextSample1Test::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
            tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
            test_body: RandomNumberGeneratorTestNextSample1Test::test_body,
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        },
    },
    rt::VTable {
        offset_to_top: -(offset_of!(RandomNumberGeneratorTestNextSample1Test, base.base.base_with_param_interface)
            as isize),
        type_info: std::ptr::null(),
        slots: WithParamInterface::<i32> {
            destroy: |p0| unsafe {
                RandomNumberGeneratorTestNextSample1Test::destroy(
                    (p0 as *mut u8)
                        .sub(offset_of!(RandomNumberGeneratorTestNextSample1Test, base.base.base_with_param_interface))
                        as *mut RandomNumberGeneratorTestNextSample1Test,
                )
            },
            delete: |p0| unsafe {
                RandomNumberGeneratorTestNextSample1Test::destroy(
                    (p0 as *mut u8)
                        .sub(offset_of!(RandomNumberGeneratorTestNextSample1Test, base.base.base_with_param_interface))
                        as *mut RandomNumberGeneratorTestNextSample1Test,
                );
                rt::operator_delete(
                    (p0 as *mut u8)
                        .sub(offset_of!(RandomNumberGeneratorTestNextSample1Test, base.base.base_with_param_interface))
                        as *mut rt::c_void,
                );
            },
            _of: std::marker::PhantomData,
        },
    },
));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RandomNumberGeneratorTestNextSampleSlow1Test {
    pub base: RandomNumberGeneratorTest,
}

impl RandomNumberGeneratorTestNextSampleSlow1Test {
    pub unsafe fn test_body(this: *mut Self) {
        let m: usize = 10;
        rt::local!(
            rng = RandomNumberGenerator::construct_with_seed(*WithParamInterface_2::<i32>::get_param() as isize)
        );
        for _ in 0..MAX_RUNS {
            test_next_sample(rng, m, 1, true);
        }
    }
}

pub static RANDOM_NUMBER_GENERATOR_TEST_NEXT_SAMPLE_SLOW1_TEST_GTEST_REGISTERING_DUMMY: rt::Global<i32> =
    rt::Global::zeroed();

pub unsafe fn start_random_number_generator_test_next_sample_slow1_test_gtest_registering_dummy() {
    *RANDOM_NUMBER_GENERATOR_TEST_NEXT_SAMPLE_SLOW1_TEST_GTEST_REGISTERING_DUMMY.p() =
        RandomNumberGeneratorTestNextSampleSlow1Test::add_to_registry();
}

impl RandomNumberGeneratorTestNextSampleSlow1Test {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        RandomNumberGeneratorTest::destroy(this as *mut RandomNumberGeneratorTest);
    }

    #[inline]
    pub unsafe fn add_to_registry() -> i32 {
        {
            rt::temp!(t, basic_string<i8>);
            rt::temp!(t_3, basic_string<i8>);
            rt::temp!(t_2, CodeLocation);
            rt::temp!(t_4, basic_string<i8>);
            rt::temp!(t_5, CodeLocation);
            ParameterizedTestSuiteInfoVtable::<RandomNumberGeneratorTest, i32>::add_test_pattern(
                ParameterizedTestSuiteRegistry::get_test_suite_pattern_holder_random_number_generator_test(
                    UnitTest::parameterized_test_registry(UnitTest::get_instance()),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t.p(),
                            c"RandomNumberGeneratorTest".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t.live()
                    },
                    {
                        CodeLocation::construct(
                            t_2.p(),
                            {
                                <basic_string<i8>>::construct_with_s(
                                    t_3.p(),
                                    c"../../test/unittests/base/utils/random-number-generator-unittest.cc".as_ptr(),
                                    rt::zeroed!(allocator<i8>),
                                );
                                t_3.live()
                            },
                            136,
                        );
                        t_2.live()
                    },
                ),
                c"RandomNumberGeneratorTest".as_ptr(),
                c"NextSampleSlow1".as_ptr(),
                rt::new_at(
                    rt::operator_new(size_of::<TestMetaFactoryVtable<Self, i32>>())
                        as *mut TestMetaFactoryVtable<Self, i32>,
                    TestMetaFactoryVtable::<Self, i32>::new(),
                ) as *mut TestMetaFactoryBase<i32>,
                {
                    CodeLocation::construct(
                        t_5.p(),
                        {
                            <basic_string<i8>>::construct_with_s(
                                t_4.p(),
                                c"../../test/unittests/base/utils/random-number-generator-unittest.cc".as_ptr(),
                                rt::zeroed!(allocator<i8>),
                            );
                            t_4.live()
                        },
                        136,
                    );
                    t_5.live()
                },
            );
        }
        0
    }

    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        RandomNumberGeneratorTest::construct(this as *mut RandomNumberGeneratorTest);
        *(this as *mut *const rt::Table) =
            &raw const RANDOM_NUMBER_GENERATOR_TEST_NEXT_SAMPLE_SLOW1_TEST_VTABLE.0.0.slots as *const rt::Table;
        (*this).base.base.base_with_param_interface.vptr =
            &raw const RANDOM_NUMBER_GENERATOR_TEST_NEXT_SAMPLE_SLOW1_TEST_VTABLE.0.1.slots as *const rt::Table;
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RandomNumberGeneratorTestNextSampleSlow1TestVtable {
    pub destroy: unsafe fn(*mut RandomNumberGeneratorTestNextSampleSlow1Test),
    pub delete: unsafe fn(*mut RandomNumberGeneratorTestNextSampleSlow1Test),
    pub set_up: unsafe fn(*mut RandomNumberGeneratorTestNextSampleSlow1Test),
    pub tear_down: unsafe fn(*mut RandomNumberGeneratorTestNextSampleSlow1Test),
    pub test_body: unsafe fn(*mut RandomNumberGeneratorTestNextSampleSlow1Test),
    pub setup: unsafe fn(*mut RandomNumberGeneratorTestNextSampleSlow1Test) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RANDOM_NUMBER_GENERATOR_TEST_NEXT_SAMPLE_SLOW1_TEST_VTABLE: rt::Const<(
    rt::VTable<RandomNumberGeneratorTestNextSampleSlow1TestVtable>,
    rt::VTable<WithParamInterface<i32>>,
)> =
    rt::Const::new((
        rt::VTable {
            offset_to_top: 0,
            type_info: std::ptr::null(),
            slots: RandomNumberGeneratorTestNextSampleSlow1TestVtable {
                destroy: RandomNumberGeneratorTestNextSampleSlow1Test::destroy,
                delete: |p0| unsafe {
                    RandomNumberGeneratorTestNextSampleSlow1Test::destroy(p0);
                    rt::operator_delete(p0 as *mut rt::c_void);
                },
                set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
                tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
                test_body: RandomNumberGeneratorTestNextSampleSlow1Test::test_body,
                setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
            },
        },
        rt::VTable {
            offset_to_top: -(offset_of!(
                RandomNumberGeneratorTestNextSampleSlow1Test,
                base.base.base_with_param_interface
            ) as isize),
            type_info: std::ptr::null(),
            slots: WithParamInterface::<i32> {
                destroy: |p0| unsafe {
                    RandomNumberGeneratorTestNextSampleSlow1Test::destroy((p0 as *mut u8).sub(offset_of!(
                        RandomNumberGeneratorTestNextSampleSlow1Test,
                        base.base.base_with_param_interface
                    ))
                        as *mut RandomNumberGeneratorTestNextSampleSlow1Test)
                },
                delete: |p0| unsafe {
                    RandomNumberGeneratorTestNextSampleSlow1Test::destroy((p0 as *mut u8).sub(offset_of!(
                        RandomNumberGeneratorTestNextSampleSlow1Test,
                        base.base.base_with_param_interface
                    ))
                        as *mut RandomNumberGeneratorTestNextSampleSlow1Test);
                    rt::operator_delete((p0 as *mut u8).sub(offset_of!(
                        RandomNumberGeneratorTestNextSampleSlow1Test,
                        base.base.base_with_param_interface
                    )) as *mut rt::c_void);
                },
                _of: std::marker::PhantomData,
            },
        },
    ));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RandomNumberGeneratorTestNextSampleMaxTest {
    pub base: RandomNumberGeneratorTest,
}

impl RandomNumberGeneratorTestNextSampleMaxTest {
    pub unsafe fn test_body(this: *mut Self) {
        let m: usize = 10;
        rt::local!(
            rng = RandomNumberGenerator::construct_with_seed(*WithParamInterface_2::<i32>::get_param() as isize)
        );
        for _ in 0..MAX_RUNS {
            test_next_sample(rng, m, m, false);
        }
    }
}

pub static RANDOM_NUMBER_GENERATOR_TEST_NEXT_SAMPLE_MAX_TEST_GTEST_REGISTERING_DUMMY: rt::Global<i32> =
    rt::Global::zeroed();

pub unsafe fn start_random_number_generator_test_next_sample_max_test_gtest_registering_dummy() {
    *RANDOM_NUMBER_GENERATOR_TEST_NEXT_SAMPLE_MAX_TEST_GTEST_REGISTERING_DUMMY.p() =
        RandomNumberGeneratorTestNextSampleMaxTest::add_to_registry();
}

impl RandomNumberGeneratorTestNextSampleMaxTest {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        RandomNumberGeneratorTest::destroy(this as *mut RandomNumberGeneratorTest);
    }

    #[inline]
    pub unsafe fn add_to_registry() -> i32 {
        {
            rt::temp!(t, basic_string<i8>);
            rt::temp!(t_3, basic_string<i8>);
            rt::temp!(t_2, CodeLocation);
            rt::temp!(t_4, basic_string<i8>);
            rt::temp!(t_5, CodeLocation);
            ParameterizedTestSuiteInfoVtable::<RandomNumberGeneratorTest, i32>::add_test_pattern(
                ParameterizedTestSuiteRegistry::get_test_suite_pattern_holder_random_number_generator_test(
                    UnitTest::parameterized_test_registry(UnitTest::get_instance()),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t.p(),
                            c"RandomNumberGeneratorTest".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t.live()
                    },
                    {
                        CodeLocation::construct(
                            t_2.p(),
                            {
                                <basic_string<i8>>::construct_with_s(
                                    t_3.p(),
                                    c"../../test/unittests/base/utils/random-number-generator-unittest.cc".as_ptr(),
                                    rt::zeroed!(allocator<i8>),
                                );
                                t_3.live()
                            },
                            145,
                        );
                        t_2.live()
                    },
                ),
                c"RandomNumberGeneratorTest".as_ptr(),
                c"NextSampleMax".as_ptr(),
                rt::new_at(
                    rt::operator_new(size_of::<TestMetaFactoryVtable<Self, i32>>())
                        as *mut TestMetaFactoryVtable<Self, i32>,
                    TestMetaFactoryVtable::<Self, i32>::new(),
                ) as *mut TestMetaFactoryBase<i32>,
                {
                    CodeLocation::construct(
                        t_5.p(),
                        {
                            <basic_string<i8>>::construct_with_s(
                                t_4.p(),
                                c"../../test/unittests/base/utils/random-number-generator-unittest.cc".as_ptr(),
                                rt::zeroed!(allocator<i8>),
                            );
                            t_4.live()
                        },
                        145,
                    );
                    t_5.live()
                },
            );
        }
        0
    }

    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        RandomNumberGeneratorTest::construct(this as *mut RandomNumberGeneratorTest);
        *(this as *mut *const rt::Table) =
            &raw const RANDOM_NUMBER_GENERATOR_TEST_NEXT_SAMPLE_MAX_TEST_VTABLE.0.0.slots as *const rt::Table;
        (*this).base.base.base_with_param_interface.vptr =
            &raw const RANDOM_NUMBER_GENERATOR_TEST_NEXT_SAMPLE_MAX_TEST_VTABLE.0.1.slots as *const rt::Table;
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RandomNumberGeneratorTestNextSampleMaxTestVtable {
    pub destroy: unsafe fn(*mut RandomNumberGeneratorTestNextSampleMaxTest),
    pub delete: unsafe fn(*mut RandomNumberGeneratorTestNextSampleMaxTest),
    pub set_up: unsafe fn(*mut RandomNumberGeneratorTestNextSampleMaxTest),
    pub tear_down: unsafe fn(*mut RandomNumberGeneratorTestNextSampleMaxTest),
    pub test_body: unsafe fn(*mut RandomNumberGeneratorTestNextSampleMaxTest),
    pub setup: unsafe fn(*mut RandomNumberGeneratorTestNextSampleMaxTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RANDOM_NUMBER_GENERATOR_TEST_NEXT_SAMPLE_MAX_TEST_VTABLE: rt::Const<(
    rt::VTable<RandomNumberGeneratorTestNextSampleMaxTestVtable>,
    rt::VTable<WithParamInterface<i32>>,
)> =
    rt::Const::new((
        rt::VTable {
            offset_to_top: 0,
            type_info: std::ptr::null(),
            slots: RandomNumberGeneratorTestNextSampleMaxTestVtable {
                destroy: RandomNumberGeneratorTestNextSampleMaxTest::destroy,
                delete: |p0| unsafe {
                    RandomNumberGeneratorTestNextSampleMaxTest::destroy(p0);
                    rt::operator_delete(p0 as *mut rt::c_void);
                },
                set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
                tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
                test_body: RandomNumberGeneratorTestNextSampleMaxTest::test_body,
                setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
            },
        },
        rt::VTable {
            offset_to_top: -(offset_of!(RandomNumberGeneratorTestNextSampleMaxTest, base.base.base_with_param_interface)
                as isize),
            type_info: std::ptr::null(),
            slots: WithParamInterface::<i32> {
                destroy: |p0| unsafe {
                    RandomNumberGeneratorTestNextSampleMaxTest::destroy((p0 as *mut u8).sub(offset_of!(
                        RandomNumberGeneratorTestNextSampleMaxTest,
                        base.base.base_with_param_interface
                    ))
                        as *mut RandomNumberGeneratorTestNextSampleMaxTest)
                },
                delete: |p0| unsafe {
                    RandomNumberGeneratorTestNextSampleMaxTest::destroy((p0 as *mut u8).sub(offset_of!(
                        RandomNumberGeneratorTestNextSampleMaxTest,
                        base.base.base_with_param_interface
                    ))
                        as *mut RandomNumberGeneratorTestNextSampleMaxTest);
                    rt::operator_delete((p0 as *mut u8).sub(offset_of!(
                        RandomNumberGeneratorTestNextSampleMaxTest,
                        base.base.base_with_param_interface
                    )) as *mut rt::c_void);
                },
                _of: std::marker::PhantomData,
            },
        },
    ));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RandomNumberGeneratorTestNextSampleSlowMaxTest {
    pub base: RandomNumberGeneratorTest,
}

impl RandomNumberGeneratorTestNextSampleSlowMaxTest {
    pub unsafe fn test_body(this: *mut Self) {
        let m: usize = 10;
        rt::local!(
            rng = RandomNumberGenerator::construct_with_seed(*WithParamInterface_2::<i32>::get_param() as isize)
        );
        for _ in 0..MAX_RUNS {
            test_next_sample(rng, m, m, true);
        }
    }
}

pub static RANDOM_NUMBER_GENERATOR_TEST_NEXT_SAMPLE_SLOW_MAX_TEST_GTEST_REGISTERING_DUMMY: rt::Global<i32> =
    rt::Global::zeroed();

pub unsafe fn start_random_number_generator_test_next_sample_slow_max_test_gtest_registering_dummy() {
    *RANDOM_NUMBER_GENERATOR_TEST_NEXT_SAMPLE_SLOW_MAX_TEST_GTEST_REGISTERING_DUMMY.p() =
        RandomNumberGeneratorTestNextSampleSlowMaxTest::add_to_registry();
}

impl RandomNumberGeneratorTestNextSampleSlowMaxTest {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        RandomNumberGeneratorTest::destroy(this as *mut RandomNumberGeneratorTest);
    }

    #[inline]
    pub unsafe fn add_to_registry() -> i32 {
        {
            rt::temp!(t, basic_string<i8>);
            rt::temp!(t_3, basic_string<i8>);
            rt::temp!(t_2, CodeLocation);
            rt::temp!(t_4, basic_string<i8>);
            rt::temp!(t_5, CodeLocation);
            ParameterizedTestSuiteInfoVtable::<RandomNumberGeneratorTest, i32>::add_test_pattern(
                ParameterizedTestSuiteRegistry::get_test_suite_pattern_holder_random_number_generator_test(
                    UnitTest::parameterized_test_registry(UnitTest::get_instance()),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t.p(),
                            c"RandomNumberGeneratorTest".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t.live()
                    },
                    {
                        CodeLocation::construct(
                            t_2.p(),
                            {
                                <basic_string<i8>>::construct_with_s(
                                    t_3.p(),
                                    c"../../test/unittests/base/utils/random-number-generator-unittest.cc".as_ptr(),
                                    rt::zeroed!(allocator<i8>),
                                );
                                t_3.live()
                            },
                            154,
                        );
                        t_2.live()
                    },
                ),
                c"RandomNumberGeneratorTest".as_ptr(),
                c"NextSampleSlowMax".as_ptr(),
                rt::new_at(
                    rt::operator_new(size_of::<TestMetaFactoryVtable<Self, i32>>())
                        as *mut TestMetaFactoryVtable<Self, i32>,
                    TestMetaFactoryVtable::<Self, i32>::new(),
                ) as *mut TestMetaFactoryBase<i32>,
                {
                    CodeLocation::construct(
                        t_5.p(),
                        {
                            <basic_string<i8>>::construct_with_s(
                                t_4.p(),
                                c"../../test/unittests/base/utils/random-number-generator-unittest.cc".as_ptr(),
                                rt::zeroed!(allocator<i8>),
                            );
                            t_4.live()
                        },
                        154,
                    );
                    t_5.live()
                },
            );
        }
        0
    }

    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        RandomNumberGeneratorTest::construct(this as *mut RandomNumberGeneratorTest);
        *(this as *mut *const rt::Table) =
            &raw const RANDOM_NUMBER_GENERATOR_TEST_NEXT_SAMPLE_SLOW_MAX_TEST_VTABLE.0.0.slots as *const rt::Table;
        (*this).base.base.base_with_param_interface.vptr =
            &raw const RANDOM_NUMBER_GENERATOR_TEST_NEXT_SAMPLE_SLOW_MAX_TEST_VTABLE.0.1.slots as *const rt::Table;
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RandomNumberGeneratorTestNextSampleSlowMaxTestVtable {
    pub destroy: unsafe fn(*mut RandomNumberGeneratorTestNextSampleSlowMaxTest),
    pub delete: unsafe fn(*mut RandomNumberGeneratorTestNextSampleSlowMaxTest),
    pub set_up: unsafe fn(*mut RandomNumberGeneratorTestNextSampleSlowMaxTest),
    pub tear_down: unsafe fn(*mut RandomNumberGeneratorTestNextSampleSlowMaxTest),
    pub test_body: unsafe fn(*mut RandomNumberGeneratorTestNextSampleSlowMaxTest),
    pub setup: unsafe fn(*mut RandomNumberGeneratorTestNextSampleSlowMaxTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RANDOM_NUMBER_GENERATOR_TEST_NEXT_SAMPLE_SLOW_MAX_TEST_VTABLE: rt::Const<(
    rt::VTable<RandomNumberGeneratorTestNextSampleSlowMaxTestVtable>,
    rt::VTable<WithParamInterface<i32>>,
)> = rt::Const::new((
    rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: RandomNumberGeneratorTestNextSampleSlowMaxTestVtable {
            destroy: RandomNumberGeneratorTestNextSampleSlowMaxTest::destroy,
            delete: |p0| unsafe {
                RandomNumberGeneratorTestNextSampleSlowMaxTest::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
            tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
            test_body: RandomNumberGeneratorTestNextSampleSlowMaxTest::test_body,
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        },
    },
    rt::VTable {
        offset_to_top: -(offset_of!(RandomNumberGeneratorTestNextSampleSlowMaxTest, base.base.base_with_param_interface)
            as isize),
        type_info: std::ptr::null(),
        slots: WithParamInterface::<i32> {
            destroy: |p0| unsafe {
                RandomNumberGeneratorTestNextSampleSlowMaxTest::destroy((p0 as *mut u8).sub(offset_of!(
                    RandomNumberGeneratorTestNextSampleSlowMaxTest,
                    base.base.base_with_param_interface
                ))
                    as *mut RandomNumberGeneratorTestNextSampleSlowMaxTest)
            },
            delete: |p0| unsafe {
                RandomNumberGeneratorTestNextSampleSlowMaxTest::destroy((p0 as *mut u8).sub(offset_of!(
                    RandomNumberGeneratorTestNextSampleSlowMaxTest,
                    base.base.base_with_param_interface
                ))
                    as *mut RandomNumberGeneratorTestNextSampleSlowMaxTest);
                rt::operator_delete((p0 as *mut u8).sub(offset_of!(
                    RandomNumberGeneratorTestNextSampleSlowMaxTest,
                    base.base.base_with_param_interface
                )) as *mut rt::c_void);
            },
            _of: std::marker::PhantomData,
        },
    },
));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RandomNumberGeneratorTestNextSampleHalfTest {
    pub base: RandomNumberGeneratorTest,
}

impl RandomNumberGeneratorTestNextSampleHalfTest {
    pub unsafe fn test_body(this: *mut Self) {
        let n: usize = 5;
        let m: usize = 10;
        rt::local!(
            rng = RandomNumberGenerator::construct_with_seed(*WithParamInterface_2::<i32>::get_param() as isize)
        );
        for _ in 0..MAX_RUNS {
            test_next_sample(rng, m, n, false);
        }
    }
}

pub static RANDOM_NUMBER_GENERATOR_TEST_NEXT_SAMPLE_HALF_TEST_GTEST_REGISTERING_DUMMY: rt::Global<i32> =
    rt::Global::zeroed();

pub unsafe fn start_random_number_generator_test_next_sample_half_test_gtest_registering_dummy() {
    *RANDOM_NUMBER_GENERATOR_TEST_NEXT_SAMPLE_HALF_TEST_GTEST_REGISTERING_DUMMY.p() =
        RandomNumberGeneratorTestNextSampleHalfTest::add_to_registry();
}

impl RandomNumberGeneratorTestNextSampleHalfTest {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        RandomNumberGeneratorTest::destroy(this as *mut RandomNumberGeneratorTest);
    }

    #[inline]
    pub unsafe fn add_to_registry() -> i32 {
        {
            rt::temp!(t, basic_string<i8>);
            rt::temp!(t_3, basic_string<i8>);
            rt::temp!(t_2, CodeLocation);
            rt::temp!(t_4, basic_string<i8>);
            rt::temp!(t_5, CodeLocation);
            ParameterizedTestSuiteInfoVtable::<RandomNumberGeneratorTest, i32>::add_test_pattern(
                ParameterizedTestSuiteRegistry::get_test_suite_pattern_holder_random_number_generator_test(
                    UnitTest::parameterized_test_registry(UnitTest::get_instance()),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t.p(),
                            c"RandomNumberGeneratorTest".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t.live()
                    },
                    {
                        CodeLocation::construct(
                            t_2.p(),
                            {
                                <basic_string<i8>>::construct_with_s(
                                    t_3.p(),
                                    c"../../test/unittests/base/utils/random-number-generator-unittest.cc".as_ptr(),
                                    rt::zeroed!(allocator<i8>),
                                );
                                t_3.live()
                            },
                            163,
                        );
                        t_2.live()
                    },
                ),
                c"RandomNumberGeneratorTest".as_ptr(),
                c"NextSampleHalf".as_ptr(),
                rt::new_at(
                    rt::operator_new(size_of::<TestMetaFactoryVtable<Self, i32>>())
                        as *mut TestMetaFactoryVtable<Self, i32>,
                    TestMetaFactoryVtable::<Self, i32>::new(),
                ) as *mut TestMetaFactoryBase<i32>,
                {
                    CodeLocation::construct(
                        t_5.p(),
                        {
                            <basic_string<i8>>::construct_with_s(
                                t_4.p(),
                                c"../../test/unittests/base/utils/random-number-generator-unittest.cc".as_ptr(),
                                rt::zeroed!(allocator<i8>),
                            );
                            t_4.live()
                        },
                        163,
                    );
                    t_5.live()
                },
            );
        }
        0
    }

    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        RandomNumberGeneratorTest::construct(this as *mut RandomNumberGeneratorTest);
        *(this as *mut *const rt::Table) =
            &raw const RANDOM_NUMBER_GENERATOR_TEST_NEXT_SAMPLE_HALF_TEST_VTABLE.0.0.slots as *const rt::Table;
        (*this).base.base.base_with_param_interface.vptr =
            &raw const RANDOM_NUMBER_GENERATOR_TEST_NEXT_SAMPLE_HALF_TEST_VTABLE.0.1.slots as *const rt::Table;
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RandomNumberGeneratorTestNextSampleHalfTestVtable {
    pub destroy: unsafe fn(*mut RandomNumberGeneratorTestNextSampleHalfTest),
    pub delete: unsafe fn(*mut RandomNumberGeneratorTestNextSampleHalfTest),
    pub set_up: unsafe fn(*mut RandomNumberGeneratorTestNextSampleHalfTest),
    pub tear_down: unsafe fn(*mut RandomNumberGeneratorTestNextSampleHalfTest),
    pub test_body: unsafe fn(*mut RandomNumberGeneratorTestNextSampleHalfTest),
    pub setup: unsafe fn(*mut RandomNumberGeneratorTestNextSampleHalfTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RANDOM_NUMBER_GENERATOR_TEST_NEXT_SAMPLE_HALF_TEST_VTABLE: rt::Const<(
    rt::VTable<RandomNumberGeneratorTestNextSampleHalfTestVtable>,
    rt::VTable<WithParamInterface<i32>>,
)> =
    rt::Const::new((
        rt::VTable {
            offset_to_top: 0,
            type_info: std::ptr::null(),
            slots: RandomNumberGeneratorTestNextSampleHalfTestVtable {
                destroy: RandomNumberGeneratorTestNextSampleHalfTest::destroy,
                delete: |p0| unsafe {
                    RandomNumberGeneratorTestNextSampleHalfTest::destroy(p0);
                    rt::operator_delete(p0 as *mut rt::c_void);
                },
                set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
                tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
                test_body: RandomNumberGeneratorTestNextSampleHalfTest::test_body,
                setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
            },
        },
        rt::VTable {
            offset_to_top: -(offset_of!(
                RandomNumberGeneratorTestNextSampleHalfTest,
                base.base.base_with_param_interface
            ) as isize),
            type_info: std::ptr::null(),
            slots: WithParamInterface::<i32> {
                destroy: |p0| unsafe {
                    RandomNumberGeneratorTestNextSampleHalfTest::destroy((p0 as *mut u8).sub(offset_of!(
                        RandomNumberGeneratorTestNextSampleHalfTest,
                        base.base.base_with_param_interface
                    ))
                        as *mut RandomNumberGeneratorTestNextSampleHalfTest)
                },
                delete: |p0| unsafe {
                    RandomNumberGeneratorTestNextSampleHalfTest::destroy((p0 as *mut u8).sub(offset_of!(
                        RandomNumberGeneratorTestNextSampleHalfTest,
                        base.base.base_with_param_interface
                    ))
                        as *mut RandomNumberGeneratorTestNextSampleHalfTest);
                    rt::operator_delete((p0 as *mut u8).sub(offset_of!(
                        RandomNumberGeneratorTestNextSampleHalfTest,
                        base.base.base_with_param_interface
                    )) as *mut rt::c_void);
                },
                _of: std::marker::PhantomData,
            },
        },
    ));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RandomNumberGeneratorTestNextSampleSlowHalfTest {
    pub base: RandomNumberGeneratorTest,
}

impl RandomNumberGeneratorTestNextSampleSlowHalfTest {
    pub unsafe fn test_body(this: *mut Self) {
        let n: usize = 5;
        let m: usize = 10;
        rt::local!(
            rng = RandomNumberGenerator::construct_with_seed(*WithParamInterface_2::<i32>::get_param() as isize)
        );
        for _ in 0..MAX_RUNS {
            test_next_sample(rng, m, n, true);
        }
    }
}

pub static RANDOM_NUMBER_GENERATOR_TEST_NEXT_SAMPLE_SLOW_HALF_TEST_GTEST_REGISTERING_DUMMY: rt::Global<i32> =
    rt::Global::zeroed();

pub unsafe fn start_random_number_generator_test_next_sample_slow_half_test_gtest_registering_dummy() {
    *RANDOM_NUMBER_GENERATOR_TEST_NEXT_SAMPLE_SLOW_HALF_TEST_GTEST_REGISTERING_DUMMY.p() =
        RandomNumberGeneratorTestNextSampleSlowHalfTest::add_to_registry();
}

impl RandomNumberGeneratorTestNextSampleSlowHalfTest {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        RandomNumberGeneratorTest::destroy(this as *mut RandomNumberGeneratorTest);
    }

    #[inline]
    pub unsafe fn add_to_registry() -> i32 {
        {
            rt::temp!(t, basic_string<i8>);
            rt::temp!(t_3, basic_string<i8>);
            rt::temp!(t_2, CodeLocation);
            rt::temp!(t_4, basic_string<i8>);
            rt::temp!(t_5, CodeLocation);
            ParameterizedTestSuiteInfoVtable::<RandomNumberGeneratorTest, i32>::add_test_pattern(
                ParameterizedTestSuiteRegistry::get_test_suite_pattern_holder_random_number_generator_test(
                    UnitTest::parameterized_test_registry(UnitTest::get_instance()),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t.p(),
                            c"RandomNumberGeneratorTest".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t.live()
                    },
                    {
                        CodeLocation::construct(
                            t_2.p(),
                            {
                                <basic_string<i8>>::construct_with_s(
                                    t_3.p(),
                                    c"../../test/unittests/base/utils/random-number-generator-unittest.cc".as_ptr(),
                                    rt::zeroed!(allocator<i8>),
                                );
                                t_3.live()
                            },
                            173,
                        );
                        t_2.live()
                    },
                ),
                c"RandomNumberGeneratorTest".as_ptr(),
                c"NextSampleSlowHalf".as_ptr(),
                rt::new_at(
                    rt::operator_new(size_of::<TestMetaFactoryVtable<Self, i32>>())
                        as *mut TestMetaFactoryVtable<Self, i32>,
                    TestMetaFactoryVtable::<Self, i32>::new(),
                ) as *mut TestMetaFactoryBase<i32>,
                {
                    CodeLocation::construct(
                        t_5.p(),
                        {
                            <basic_string<i8>>::construct_with_s(
                                t_4.p(),
                                c"../../test/unittests/base/utils/random-number-generator-unittest.cc".as_ptr(),
                                rt::zeroed!(allocator<i8>),
                            );
                            t_4.live()
                        },
                        173,
                    );
                    t_5.live()
                },
            );
        }
        0
    }

    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        RandomNumberGeneratorTest::construct(this as *mut RandomNumberGeneratorTest);
        *(this as *mut *const rt::Table) =
            &raw const RANDOM_NUMBER_GENERATOR_TEST_NEXT_SAMPLE_SLOW_HALF_TEST_VTABLE.0.0.slots as *const rt::Table;
        (*this).base.base.base_with_param_interface.vptr =
            &raw const RANDOM_NUMBER_GENERATOR_TEST_NEXT_SAMPLE_SLOW_HALF_TEST_VTABLE.0.1.slots as *const rt::Table;
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RandomNumberGeneratorTestNextSampleSlowHalfTestVtable {
    pub destroy: unsafe fn(*mut RandomNumberGeneratorTestNextSampleSlowHalfTest),
    pub delete: unsafe fn(*mut RandomNumberGeneratorTestNextSampleSlowHalfTest),
    pub set_up: unsafe fn(*mut RandomNumberGeneratorTestNextSampleSlowHalfTest),
    pub tear_down: unsafe fn(*mut RandomNumberGeneratorTestNextSampleSlowHalfTest),
    pub test_body: unsafe fn(*mut RandomNumberGeneratorTestNextSampleSlowHalfTest),
    pub setup: unsafe fn(*mut RandomNumberGeneratorTestNextSampleSlowHalfTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RANDOM_NUMBER_GENERATOR_TEST_NEXT_SAMPLE_SLOW_HALF_TEST_VTABLE: rt::Const<(
    rt::VTable<RandomNumberGeneratorTestNextSampleSlowHalfTestVtable>,
    rt::VTable<WithParamInterface<i32>>,
)> = rt::Const::new((
    rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: RandomNumberGeneratorTestNextSampleSlowHalfTestVtable {
            destroy: RandomNumberGeneratorTestNextSampleSlowHalfTest::destroy,
            delete: |p0| unsafe {
                RandomNumberGeneratorTestNextSampleSlowHalfTest::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
            tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
            test_body: RandomNumberGeneratorTestNextSampleSlowHalfTest::test_body,
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        },
    },
    rt::VTable {
        offset_to_top: -(offset_of!(
            RandomNumberGeneratorTestNextSampleSlowHalfTest,
            base.base.base_with_param_interface
        ) as isize),
        type_info: std::ptr::null(),
        slots: WithParamInterface::<i32> {
            destroy: |p0| unsafe {
                RandomNumberGeneratorTestNextSampleSlowHalfTest::destroy((p0 as *mut u8).sub(offset_of!(
                    RandomNumberGeneratorTestNextSampleSlowHalfTest,
                    base.base.base_with_param_interface
                ))
                    as *mut RandomNumberGeneratorTestNextSampleSlowHalfTest)
            },
            delete: |p0| unsafe {
                RandomNumberGeneratorTestNextSampleSlowHalfTest::destroy((p0 as *mut u8).sub(offset_of!(
                    RandomNumberGeneratorTestNextSampleSlowHalfTest,
                    base.base.base_with_param_interface
                ))
                    as *mut RandomNumberGeneratorTestNextSampleSlowHalfTest);
                rt::operator_delete((p0 as *mut u8).sub(offset_of!(
                    RandomNumberGeneratorTestNextSampleSlowHalfTest,
                    base.base.base_with_param_interface
                )) as *mut rt::c_void);
            },
            _of: std::marker::PhantomData,
        },
    },
));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RandomNumberGeneratorTestNextSampleMoreThanHalfTest {
    pub base: RandomNumberGeneratorTest,
}

impl RandomNumberGeneratorTestNextSampleMoreThanHalfTest {
    pub unsafe fn test_body(this: *mut Self) {
        let n: usize = 90;
        let m: usize = 100;
        rt::local!(
            rng = RandomNumberGenerator::construct_with_seed(*WithParamInterface_2::<i32>::get_param() as isize)
        );
        for _ in 0..MAX_RUNS {
            test_next_sample(rng, m, n, false);
        }
    }
}

pub static RANDOM_NUMBER_GENERATOR_TEST_NEXT_SAMPLE_MORE_THAN_HALF_TEST_GTEST_REGISTERING_DUMMY: rt::Global<i32> =
    rt::Global::zeroed();

pub unsafe fn start_random_number_generator_test_next_sample_more_than_half_test_gtest_registering_dummy() {
    *RANDOM_NUMBER_GENERATOR_TEST_NEXT_SAMPLE_MORE_THAN_HALF_TEST_GTEST_REGISTERING_DUMMY.p() =
        RandomNumberGeneratorTestNextSampleMoreThanHalfTest::add_to_registry();
}

impl RandomNumberGeneratorTestNextSampleMoreThanHalfTest {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        RandomNumberGeneratorTest::destroy(this as *mut RandomNumberGeneratorTest);
    }

    #[inline]
    pub unsafe fn add_to_registry() -> i32 {
        {
            rt::temp!(t, basic_string<i8>);
            rt::temp!(t_3, basic_string<i8>);
            rt::temp!(t_2, CodeLocation);
            rt::temp!(t_4, basic_string<i8>);
            rt::temp!(t_5, CodeLocation);
            ParameterizedTestSuiteInfoVtable::<RandomNumberGeneratorTest, i32>::add_test_pattern(
                ParameterizedTestSuiteRegistry::get_test_suite_pattern_holder_random_number_generator_test(
                    UnitTest::parameterized_test_registry(UnitTest::get_instance()),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t.p(),
                            c"RandomNumberGeneratorTest".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t.live()
                    },
                    {
                        CodeLocation::construct(
                            t_2.p(),
                            {
                                <basic_string<i8>>::construct_with_s(
                                    t_3.p(),
                                    c"../../test/unittests/base/utils/random-number-generator-unittest.cc".as_ptr(),
                                    rt::zeroed!(allocator<i8>),
                                );
                                t_3.live()
                            },
                            183,
                        );
                        t_2.live()
                    },
                ),
                c"RandomNumberGeneratorTest".as_ptr(),
                c"NextSampleMoreThanHalf".as_ptr(),
                rt::new_at(
                    rt::operator_new(size_of::<TestMetaFactoryVtable<Self, i32>>())
                        as *mut TestMetaFactoryVtable<Self, i32>,
                    TestMetaFactoryVtable::<Self, i32>::new(),
                ) as *mut TestMetaFactoryBase<i32>,
                {
                    CodeLocation::construct(
                        t_5.p(),
                        {
                            <basic_string<i8>>::construct_with_s(
                                t_4.p(),
                                c"../../test/unittests/base/utils/random-number-generator-unittest.cc".as_ptr(),
                                rt::zeroed!(allocator<i8>),
                            );
                            t_4.live()
                        },
                        183,
                    );
                    t_5.live()
                },
            );
        }
        0
    }

    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        RandomNumberGeneratorTest::construct(this as *mut RandomNumberGeneratorTest);
        *(this as *mut *const rt::Table) =
            &raw const RANDOM_NUMBER_GENERATOR_TEST_NEXT_SAMPLE_MORE_THAN_HALF_TEST_VTABLE.0.0.slots
                as *const rt::Table;
        (*this).base.base.base_with_param_interface.vptr =
            &raw const RANDOM_NUMBER_GENERATOR_TEST_NEXT_SAMPLE_MORE_THAN_HALF_TEST_VTABLE.0.1.slots
                as *const rt::Table;
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RandomNumberGeneratorTestNextSampleMoreThanHalfTestVtable {
    pub destroy: unsafe fn(*mut RandomNumberGeneratorTestNextSampleMoreThanHalfTest),
    pub delete: unsafe fn(*mut RandomNumberGeneratorTestNextSampleMoreThanHalfTest),
    pub set_up: unsafe fn(*mut RandomNumberGeneratorTestNextSampleMoreThanHalfTest),
    pub tear_down: unsafe fn(*mut RandomNumberGeneratorTestNextSampleMoreThanHalfTest),
    pub test_body: unsafe fn(*mut RandomNumberGeneratorTestNextSampleMoreThanHalfTest),
    pub setup:
        unsafe fn(*mut RandomNumberGeneratorTestNextSampleMoreThanHalfTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RANDOM_NUMBER_GENERATOR_TEST_NEXT_SAMPLE_MORE_THAN_HALF_TEST_VTABLE: rt::Const<(
    rt::VTable<RandomNumberGeneratorTestNextSampleMoreThanHalfTestVtable>,
    rt::VTable<WithParamInterface<i32>>,
)> = rt::Const::new((
    rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: RandomNumberGeneratorTestNextSampleMoreThanHalfTestVtable {
            destroy: RandomNumberGeneratorTestNextSampleMoreThanHalfTest::destroy,
            delete: |p0| unsafe {
                RandomNumberGeneratorTestNextSampleMoreThanHalfTest::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
            tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
            test_body: RandomNumberGeneratorTestNextSampleMoreThanHalfTest::test_body,
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        },
    },
    rt::VTable {
        offset_to_top: -(offset_of!(
            RandomNumberGeneratorTestNextSampleMoreThanHalfTest,
            base.base.base_with_param_interface
        ) as isize),
        type_info: std::ptr::null(),
        slots: WithParamInterface::<i32> {
            destroy: |p0| unsafe {
                RandomNumberGeneratorTestNextSampleMoreThanHalfTest::destroy((p0 as *mut u8).sub(offset_of!(
                    RandomNumberGeneratorTestNextSampleMoreThanHalfTest,
                    base.base.base_with_param_interface
                ))
                    as *mut RandomNumberGeneratorTestNextSampleMoreThanHalfTest)
            },
            delete: |p0| unsafe {
                RandomNumberGeneratorTestNextSampleMoreThanHalfTest::destroy((p0 as *mut u8).sub(offset_of!(
                    RandomNumberGeneratorTestNextSampleMoreThanHalfTest,
                    base.base.base_with_param_interface
                ))
                    as *mut RandomNumberGeneratorTestNextSampleMoreThanHalfTest);
                rt::operator_delete((p0 as *mut u8).sub(offset_of!(
                    RandomNumberGeneratorTestNextSampleMoreThanHalfTest,
                    base.base.base_with_param_interface
                )) as *mut rt::c_void);
            },
            _of: std::marker::PhantomData,
        },
    },
));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RandomNumberGeneratorTestNextSampleSlowMoreThanHalfTest {
    pub base: RandomNumberGeneratorTest,
}

impl RandomNumberGeneratorTestNextSampleSlowMoreThanHalfTest {
    pub unsafe fn test_body(this: *mut Self) {
        let n: usize = 90;
        let m: usize = 100;
        rt::local!(
            rng = RandomNumberGenerator::construct_with_seed(*WithParamInterface_2::<i32>::get_param() as isize)
        );
        for _ in 0..MAX_RUNS {
            test_next_sample(rng, m, n, true);
        }
    }
}

pub static RANDOM_NUMBER_GENERATOR_TEST_NEXT_SAMPLE_SLOW_MORE_THAN_HALF_TEST_GTEST_REGISTERING_DUMMY: rt::Global<i32> =
    rt::Global::zeroed();

pub unsafe fn start_random_number_generator_test_next_sample_slow_more_than_half_test_gtest_registering_dummy() {
    *RANDOM_NUMBER_GENERATOR_TEST_NEXT_SAMPLE_SLOW_MORE_THAN_HALF_TEST_GTEST_REGISTERING_DUMMY.p() =
        RandomNumberGeneratorTestNextSampleSlowMoreThanHalfTest::add_to_registry();
}

impl RandomNumberGeneratorTestNextSampleSlowMoreThanHalfTest {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        RandomNumberGeneratorTest::destroy(this as *mut RandomNumberGeneratorTest);
    }

    #[inline]
    pub unsafe fn add_to_registry() -> i32 {
        {
            rt::temp!(t, basic_string<i8>);
            rt::temp!(t_3, basic_string<i8>);
            rt::temp!(t_2, CodeLocation);
            rt::temp!(t_4, basic_string<i8>);
            rt::temp!(t_5, CodeLocation);
            ParameterizedTestSuiteInfoVtable::<RandomNumberGeneratorTest, i32>::add_test_pattern(
                ParameterizedTestSuiteRegistry::get_test_suite_pattern_holder_random_number_generator_test(
                    UnitTest::parameterized_test_registry(UnitTest::get_instance()),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t.p(),
                            c"RandomNumberGeneratorTest".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t.live()
                    },
                    {
                        CodeLocation::construct(
                            t_2.p(),
                            {
                                <basic_string<i8>>::construct_with_s(
                                    t_3.p(),
                                    c"../../test/unittests/base/utils/random-number-generator-unittest.cc".as_ptr(),
                                    rt::zeroed!(allocator<i8>),
                                );
                                t_3.live()
                            },
                            193,
                        );
                        t_2.live()
                    },
                ),
                c"RandomNumberGeneratorTest".as_ptr(),
                c"NextSampleSlowMoreThanHalf".as_ptr(),
                rt::new_at(
                    rt::operator_new(size_of::<TestMetaFactoryVtable<Self, i32>>())
                        as *mut TestMetaFactoryVtable<Self, i32>,
                    TestMetaFactoryVtable::<Self, i32>::new(),
                ) as *mut TestMetaFactoryBase<i32>,
                {
                    CodeLocation::construct(
                        t_5.p(),
                        {
                            <basic_string<i8>>::construct_with_s(
                                t_4.p(),
                                c"../../test/unittests/base/utils/random-number-generator-unittest.cc".as_ptr(),
                                rt::zeroed!(allocator<i8>),
                            );
                            t_4.live()
                        },
                        193,
                    );
                    t_5.live()
                },
            );
        }
        0
    }

    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        RandomNumberGeneratorTest::construct(this as *mut RandomNumberGeneratorTest);
        *(this as *mut *const rt::Table) =
            &raw const RANDOM_NUMBER_GENERATOR_TEST_NEXT_SAMPLE_SLOW_MORE_THAN_HALF_TEST_VTABLE.0.0.slots
                as *const rt::Table;
        (*this).base.base.base_with_param_interface.vptr =
            &raw const RANDOM_NUMBER_GENERATOR_TEST_NEXT_SAMPLE_SLOW_MORE_THAN_HALF_TEST_VTABLE.0.1.slots
                as *const rt::Table;
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RandomNumberGeneratorTestNextSampleSlowMoreThanHalfTestVtable {
    pub destroy: unsafe fn(*mut RandomNumberGeneratorTestNextSampleSlowMoreThanHalfTest),
    pub delete: unsafe fn(*mut RandomNumberGeneratorTestNextSampleSlowMoreThanHalfTest),
    pub set_up: unsafe fn(*mut RandomNumberGeneratorTestNextSampleSlowMoreThanHalfTest),
    pub tear_down: unsafe fn(*mut RandomNumberGeneratorTestNextSampleSlowMoreThanHalfTest),
    pub test_body: unsafe fn(*mut RandomNumberGeneratorTestNextSampleSlowMoreThanHalfTest),
    pub setup:
        unsafe fn(*mut RandomNumberGeneratorTestNextSampleSlowMoreThanHalfTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RANDOM_NUMBER_GENERATOR_TEST_NEXT_SAMPLE_SLOW_MORE_THAN_HALF_TEST_VTABLE: rt::Const<(
    rt::VTable<RandomNumberGeneratorTestNextSampleSlowMoreThanHalfTestVtable>,
    rt::VTable<WithParamInterface<i32>>,
)> = rt::Const::new((
    rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: RandomNumberGeneratorTestNextSampleSlowMoreThanHalfTestVtable {
            destroy: RandomNumberGeneratorTestNextSampleSlowMoreThanHalfTest::destroy,
            delete: |p0| unsafe {
                RandomNumberGeneratorTestNextSampleSlowMoreThanHalfTest::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
            tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
            test_body: RandomNumberGeneratorTestNextSampleSlowMoreThanHalfTest::test_body,
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        },
    },
    rt::VTable {
        offset_to_top: -(offset_of!(
            RandomNumberGeneratorTestNextSampleSlowMoreThanHalfTest,
            base.base.base_with_param_interface
        ) as isize),
        type_info: std::ptr::null(),
        slots: WithParamInterface::<i32> {
            destroy: |p0| unsafe {
                RandomNumberGeneratorTestNextSampleSlowMoreThanHalfTest::destroy((p0 as *mut u8).sub(offset_of!(
                    RandomNumberGeneratorTestNextSampleSlowMoreThanHalfTest,
                    base.base.base_with_param_interface
                ))
                    as *mut RandomNumberGeneratorTestNextSampleSlowMoreThanHalfTest)
            },
            delete: |p0| unsafe {
                RandomNumberGeneratorTestNextSampleSlowMoreThanHalfTest::destroy((p0 as *mut u8).sub(offset_of!(
                    RandomNumberGeneratorTestNextSampleSlowMoreThanHalfTest,
                    base.base.base_with_param_interface
                ))
                    as *mut RandomNumberGeneratorTestNextSampleSlowMoreThanHalfTest);
                rt::operator_delete((p0 as *mut u8).sub(offset_of!(
                    RandomNumberGeneratorTestNextSampleSlowMoreThanHalfTest,
                    base.base.base_with_param_interface
                )) as *mut rt::c_void);
            },
            _of: std::marker::PhantomData,
        },
    },
));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RandomNumberGeneratorTestNextSampleLessThanHalfTest {
    pub base: RandomNumberGeneratorTest,
}

impl RandomNumberGeneratorTestNextSampleLessThanHalfTest {
    pub unsafe fn test_body(this: *mut Self) {
        let n: usize = 10;
        let m: usize = 100;
        rt::local!(
            rng = RandomNumberGenerator::construct_with_seed(*WithParamInterface_2::<i32>::get_param() as isize)
        );
        for _ in 0..MAX_RUNS {
            test_next_sample(rng, m, n, false);
        }
    }
}

pub static RANDOM_NUMBER_GENERATOR_TEST_NEXT_SAMPLE_LESS_THAN_HALF_TEST_GTEST_REGISTERING_DUMMY: rt::Global<i32> =
    rt::Global::zeroed();

pub unsafe fn start_random_number_generator_test_next_sample_less_than_half_test_gtest_registering_dummy() {
    *RANDOM_NUMBER_GENERATOR_TEST_NEXT_SAMPLE_LESS_THAN_HALF_TEST_GTEST_REGISTERING_DUMMY.p() =
        RandomNumberGeneratorTestNextSampleLessThanHalfTest::add_to_registry();
}

impl RandomNumberGeneratorTestNextSampleLessThanHalfTest {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        RandomNumberGeneratorTest::destroy(this as *mut RandomNumberGeneratorTest);
    }

    #[inline]
    pub unsafe fn add_to_registry() -> i32 {
        {
            rt::temp!(t, basic_string<i8>);
            rt::temp!(t_3, basic_string<i8>);
            rt::temp!(t_2, CodeLocation);
            rt::temp!(t_4, basic_string<i8>);
            rt::temp!(t_5, CodeLocation);
            ParameterizedTestSuiteInfoVtable::<RandomNumberGeneratorTest, i32>::add_test_pattern(
                ParameterizedTestSuiteRegistry::get_test_suite_pattern_holder_random_number_generator_test(
                    UnitTest::parameterized_test_registry(UnitTest::get_instance()),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t.p(),
                            c"RandomNumberGeneratorTest".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t.live()
                    },
                    {
                        CodeLocation::construct(
                            t_2.p(),
                            {
                                <basic_string<i8>>::construct_with_s(
                                    t_3.p(),
                                    c"../../test/unittests/base/utils/random-number-generator-unittest.cc".as_ptr(),
                                    rt::zeroed!(allocator<i8>),
                                );
                                t_3.live()
                            },
                            203,
                        );
                        t_2.live()
                    },
                ),
                c"RandomNumberGeneratorTest".as_ptr(),
                c"NextSampleLessThanHalf".as_ptr(),
                rt::new_at(
                    rt::operator_new(size_of::<TestMetaFactoryVtable<Self, i32>>())
                        as *mut TestMetaFactoryVtable<Self, i32>,
                    TestMetaFactoryVtable::<Self, i32>::new(),
                ) as *mut TestMetaFactoryBase<i32>,
                {
                    CodeLocation::construct(
                        t_5.p(),
                        {
                            <basic_string<i8>>::construct_with_s(
                                t_4.p(),
                                c"../../test/unittests/base/utils/random-number-generator-unittest.cc".as_ptr(),
                                rt::zeroed!(allocator<i8>),
                            );
                            t_4.live()
                        },
                        203,
                    );
                    t_5.live()
                },
            );
        }
        0
    }

    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        RandomNumberGeneratorTest::construct(this as *mut RandomNumberGeneratorTest);
        *(this as *mut *const rt::Table) =
            &raw const RANDOM_NUMBER_GENERATOR_TEST_NEXT_SAMPLE_LESS_THAN_HALF_TEST_VTABLE.0.0.slots
                as *const rt::Table;
        (*this).base.base.base_with_param_interface.vptr =
            &raw const RANDOM_NUMBER_GENERATOR_TEST_NEXT_SAMPLE_LESS_THAN_HALF_TEST_VTABLE.0.1.slots
                as *const rt::Table;
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RandomNumberGeneratorTestNextSampleLessThanHalfTestVtable {
    pub destroy: unsafe fn(*mut RandomNumberGeneratorTestNextSampleLessThanHalfTest),
    pub delete: unsafe fn(*mut RandomNumberGeneratorTestNextSampleLessThanHalfTest),
    pub set_up: unsafe fn(*mut RandomNumberGeneratorTestNextSampleLessThanHalfTest),
    pub tear_down: unsafe fn(*mut RandomNumberGeneratorTestNextSampleLessThanHalfTest),
    pub test_body: unsafe fn(*mut RandomNumberGeneratorTestNextSampleLessThanHalfTest),
    pub setup:
        unsafe fn(*mut RandomNumberGeneratorTestNextSampleLessThanHalfTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RANDOM_NUMBER_GENERATOR_TEST_NEXT_SAMPLE_LESS_THAN_HALF_TEST_VTABLE: rt::Const<(
    rt::VTable<RandomNumberGeneratorTestNextSampleLessThanHalfTestVtable>,
    rt::VTable<WithParamInterface<i32>>,
)> = rt::Const::new((
    rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: RandomNumberGeneratorTestNextSampleLessThanHalfTestVtable {
            destroy: RandomNumberGeneratorTestNextSampleLessThanHalfTest::destroy,
            delete: |p0| unsafe {
                RandomNumberGeneratorTestNextSampleLessThanHalfTest::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
            tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
            test_body: RandomNumberGeneratorTestNextSampleLessThanHalfTest::test_body,
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        },
    },
    rt::VTable {
        offset_to_top: -(offset_of!(
            RandomNumberGeneratorTestNextSampleLessThanHalfTest,
            base.base.base_with_param_interface
        ) as isize),
        type_info: std::ptr::null(),
        slots: WithParamInterface::<i32> {
            destroy: |p0| unsafe {
                RandomNumberGeneratorTestNextSampleLessThanHalfTest::destroy((p0 as *mut u8).sub(offset_of!(
                    RandomNumberGeneratorTestNextSampleLessThanHalfTest,
                    base.base.base_with_param_interface
                ))
                    as *mut RandomNumberGeneratorTestNextSampleLessThanHalfTest)
            },
            delete: |p0| unsafe {
                RandomNumberGeneratorTestNextSampleLessThanHalfTest::destroy((p0 as *mut u8).sub(offset_of!(
                    RandomNumberGeneratorTestNextSampleLessThanHalfTest,
                    base.base.base_with_param_interface
                ))
                    as *mut RandomNumberGeneratorTestNextSampleLessThanHalfTest);
                rt::operator_delete((p0 as *mut u8).sub(offset_of!(
                    RandomNumberGeneratorTestNextSampleLessThanHalfTest,
                    base.base.base_with_param_interface
                )) as *mut rt::c_void);
            },
            _of: std::marker::PhantomData,
        },
    },
));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RandomNumberGeneratorTestNextSampleSlowLessThanHalfTest {
    pub base: RandomNumberGeneratorTest,
}

impl RandomNumberGeneratorTestNextSampleSlowLessThanHalfTest {
    pub unsafe fn test_body(this: *mut Self) {
        let n: usize = 10;
        let m: usize = 100;
        rt::local!(
            rng = RandomNumberGenerator::construct_with_seed(*WithParamInterface_2::<i32>::get_param() as isize)
        );
        for _ in 0..MAX_RUNS {
            test_next_sample(rng, m, n, true);
        }
    }
}

pub static RANDOM_NUMBER_GENERATOR_TEST_NEXT_SAMPLE_SLOW_LESS_THAN_HALF_TEST_GTEST_REGISTERING_DUMMY: rt::Global<i32> =
    rt::Global::zeroed();

pub unsafe fn start_random_number_generator_test_next_sample_slow_less_than_half_test_gtest_registering_dummy() {
    *RANDOM_NUMBER_GENERATOR_TEST_NEXT_SAMPLE_SLOW_LESS_THAN_HALF_TEST_GTEST_REGISTERING_DUMMY.p() =
        RandomNumberGeneratorTestNextSampleSlowLessThanHalfTest::add_to_registry();
}

impl RandomNumberGeneratorTestNextSampleSlowLessThanHalfTest {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        RandomNumberGeneratorTest::destroy(this as *mut RandomNumberGeneratorTest);
    }

    #[inline]
    pub unsafe fn add_to_registry() -> i32 {
        {
            rt::temp!(t, basic_string<i8>);
            rt::temp!(t_3, basic_string<i8>);
            rt::temp!(t_2, CodeLocation);
            rt::temp!(t_4, basic_string<i8>);
            rt::temp!(t_5, CodeLocation);
            ParameterizedTestSuiteInfoVtable::<RandomNumberGeneratorTest, i32>::add_test_pattern(
                ParameterizedTestSuiteRegistry::get_test_suite_pattern_holder_random_number_generator_test(
                    UnitTest::parameterized_test_registry(UnitTest::get_instance()),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t.p(),
                            c"RandomNumberGeneratorTest".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t.live()
                    },
                    {
                        CodeLocation::construct(
                            t_2.p(),
                            {
                                <basic_string<i8>>::construct_with_s(
                                    t_3.p(),
                                    c"../../test/unittests/base/utils/random-number-generator-unittest.cc".as_ptr(),
                                    rt::zeroed!(allocator<i8>),
                                );
                                t_3.live()
                            },
                            213,
                        );
                        t_2.live()
                    },
                ),
                c"RandomNumberGeneratorTest".as_ptr(),
                c"NextSampleSlowLessThanHalf".as_ptr(),
                rt::new_at(
                    rt::operator_new(size_of::<TestMetaFactoryVtable<Self, i32>>())
                        as *mut TestMetaFactoryVtable<Self, i32>,
                    TestMetaFactoryVtable::<Self, i32>::new(),
                ) as *mut TestMetaFactoryBase<i32>,
                {
                    CodeLocation::construct(
                        t_5.p(),
                        {
                            <basic_string<i8>>::construct_with_s(
                                t_4.p(),
                                c"../../test/unittests/base/utils/random-number-generator-unittest.cc".as_ptr(),
                                rt::zeroed!(allocator<i8>),
                            );
                            t_4.live()
                        },
                        213,
                    );
                    t_5.live()
                },
            );
        }
        0
    }

    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        RandomNumberGeneratorTest::construct(this as *mut RandomNumberGeneratorTest);
        *(this as *mut *const rt::Table) =
            &raw const RANDOM_NUMBER_GENERATOR_TEST_NEXT_SAMPLE_SLOW_LESS_THAN_HALF_TEST_VTABLE.0.0.slots
                as *const rt::Table;
        (*this).base.base.base_with_param_interface.vptr =
            &raw const RANDOM_NUMBER_GENERATOR_TEST_NEXT_SAMPLE_SLOW_LESS_THAN_HALF_TEST_VTABLE.0.1.slots
                as *const rt::Table;
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RandomNumberGeneratorTestNextSampleSlowLessThanHalfTestVtable {
    pub destroy: unsafe fn(*mut RandomNumberGeneratorTestNextSampleSlowLessThanHalfTest),
    pub delete: unsafe fn(*mut RandomNumberGeneratorTestNextSampleSlowLessThanHalfTest),
    pub set_up: unsafe fn(*mut RandomNumberGeneratorTestNextSampleSlowLessThanHalfTest),
    pub tear_down: unsafe fn(*mut RandomNumberGeneratorTestNextSampleSlowLessThanHalfTest),
    pub test_body: unsafe fn(*mut RandomNumberGeneratorTestNextSampleSlowLessThanHalfTest),
    pub setup:
        unsafe fn(*mut RandomNumberGeneratorTestNextSampleSlowLessThanHalfTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RANDOM_NUMBER_GENERATOR_TEST_NEXT_SAMPLE_SLOW_LESS_THAN_HALF_TEST_VTABLE: rt::Const<(
    rt::VTable<RandomNumberGeneratorTestNextSampleSlowLessThanHalfTestVtable>,
    rt::VTable<WithParamInterface<i32>>,
)> = rt::Const::new((
    rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: RandomNumberGeneratorTestNextSampleSlowLessThanHalfTestVtable {
            destroy: RandomNumberGeneratorTestNextSampleSlowLessThanHalfTest::destroy,
            delete: |p0| unsafe {
                RandomNumberGeneratorTestNextSampleSlowLessThanHalfTest::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
            tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
            test_body: RandomNumberGeneratorTestNextSampleSlowLessThanHalfTest::test_body,
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        },
    },
    rt::VTable {
        offset_to_top: -(offset_of!(
            RandomNumberGeneratorTestNextSampleSlowLessThanHalfTest,
            base.base.base_with_param_interface
        ) as isize),
        type_info: std::ptr::null(),
        slots: WithParamInterface::<i32> {
            destroy: |p0| unsafe {
                RandomNumberGeneratorTestNextSampleSlowLessThanHalfTest::destroy((p0 as *mut u8).sub(offset_of!(
                    RandomNumberGeneratorTestNextSampleSlowLessThanHalfTest,
                    base.base.base_with_param_interface
                ))
                    as *mut RandomNumberGeneratorTestNextSampleSlowLessThanHalfTest)
            },
            delete: |p0| unsafe {
                RandomNumberGeneratorTestNextSampleSlowLessThanHalfTest::destroy((p0 as *mut u8).sub(offset_of!(
                    RandomNumberGeneratorTestNextSampleSlowLessThanHalfTest,
                    base.base.base_with_param_interface
                ))
                    as *mut RandomNumberGeneratorTestNextSampleSlowLessThanHalfTest);
                rt::operator_delete((p0 as *mut u8).sub(offset_of!(
                    RandomNumberGeneratorTestNextSampleSlowLessThanHalfTest,
                    base.base.base_with_param_interface
                )) as *mut rt::c_void);
            },
            _of: std::marker::PhantomData,
        },
    },
));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RandomNumberGeneratorTestNextSampleSlowExcludedTest {
    pub base: RandomNumberGeneratorTest,
}

impl RandomNumberGeneratorTestNextSampleSlowExcludedTest {
    pub unsafe fn test_body(this: *mut Self) {
        let n: usize = 2;
        let m: usize = 10;
        rt::object!(
            excluded = UnorderedSetUsize::construct(initializer_list::<usize> {
                __begin: &[2usize, 4, 5, 9] as *const [usize; 4] as *const usize,
                __size: 4
            })
        );
        rt::local!(
            rng = RandomNumberGenerator::construct_with_seed(*WithParamInterface_2::<i32>::get_param() as isize)
        );
        for _ in 0..MAX_RUNS {
            rt::object!(
                VectorElementOfImplCorpusTypeAllocator,
                sample = RandomNumberGenerator::next_sample_slow(rng, m, n, excluded)
            );
            check_slow_sample(sample, m, n, excluded);
        }
    }
}

pub static RANDOM_NUMBER_GENERATOR_TEST_NEXT_SAMPLE_SLOW_EXCLUDED_TEST_GTEST_REGISTERING_DUMMY: rt::Global<i32> =
    rt::Global::zeroed();

pub unsafe fn start_random_number_generator_test_next_sample_slow_excluded_test_gtest_registering_dummy() {
    *RANDOM_NUMBER_GENERATOR_TEST_NEXT_SAMPLE_SLOW_EXCLUDED_TEST_GTEST_REGISTERING_DUMMY.p() =
        RandomNumberGeneratorTestNextSampleSlowExcludedTest::add_to_registry();
}

impl RandomNumberGeneratorTestNextSampleSlowExcludedTest {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        RandomNumberGeneratorTest::destroy(this as *mut RandomNumberGeneratorTest);
    }

    #[inline]
    pub unsafe fn add_to_registry() -> i32 {
        {
            rt::temp!(t, basic_string<i8>);
            rt::temp!(t_3, basic_string<i8>);
            rt::temp!(t_2, CodeLocation);
            rt::temp!(t_4, basic_string<i8>);
            rt::temp!(t_5, CodeLocation);
            ParameterizedTestSuiteInfoVtable::<RandomNumberGeneratorTest, i32>::add_test_pattern(
                ParameterizedTestSuiteRegistry::get_test_suite_pattern_holder_random_number_generator_test(
                    UnitTest::parameterized_test_registry(UnitTest::get_instance()),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t.p(),
                            c"RandomNumberGeneratorTest".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t.live()
                    },
                    {
                        CodeLocation::construct(
                            t_2.p(),
                            {
                                <basic_string<i8>>::construct_with_s(
                                    t_3.p(),
                                    c"../../test/unittests/base/utils/random-number-generator-unittest.cc".as_ptr(),
                                    rt::zeroed!(allocator<i8>),
                                );
                                t_3.live()
                            },
                            223,
                        );
                        t_2.live()
                    },
                ),
                c"RandomNumberGeneratorTest".as_ptr(),
                c"NextSampleSlowExcluded".as_ptr(),
                rt::new_at(
                    rt::operator_new(size_of::<TestMetaFactoryVtable<Self, i32>>())
                        as *mut TestMetaFactoryVtable<Self, i32>,
                    TestMetaFactoryVtable::<Self, i32>::new(),
                ) as *mut TestMetaFactoryBase<i32>,
                {
                    CodeLocation::construct(
                        t_5.p(),
                        {
                            <basic_string<i8>>::construct_with_s(
                                t_4.p(),
                                c"../../test/unittests/base/utils/random-number-generator-unittest.cc".as_ptr(),
                                rt::zeroed!(allocator<i8>),
                            );
                            t_4.live()
                        },
                        223,
                    );
                    t_5.live()
                },
            );
        }
        0
    }

    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        RandomNumberGeneratorTest::construct(this as *mut RandomNumberGeneratorTest);
        *(this as *mut *const rt::Table) =
            &raw const RANDOM_NUMBER_GENERATOR_TEST_NEXT_SAMPLE_SLOW_EXCLUDED_TEST_VTABLE.0.0.slots as *const rt::Table;
        (*this).base.base.base_with_param_interface.vptr =
            &raw const RANDOM_NUMBER_GENERATOR_TEST_NEXT_SAMPLE_SLOW_EXCLUDED_TEST_VTABLE.0.1.slots as *const rt::Table;
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RandomNumberGeneratorTestNextSampleSlowExcludedTestVtable {
    pub destroy: unsafe fn(*mut RandomNumberGeneratorTestNextSampleSlowExcludedTest),
    pub delete: unsafe fn(*mut RandomNumberGeneratorTestNextSampleSlowExcludedTest),
    pub set_up: unsafe fn(*mut RandomNumberGeneratorTestNextSampleSlowExcludedTest),
    pub tear_down: unsafe fn(*mut RandomNumberGeneratorTestNextSampleSlowExcludedTest),
    pub test_body: unsafe fn(*mut RandomNumberGeneratorTestNextSampleSlowExcludedTest),
    pub setup:
        unsafe fn(*mut RandomNumberGeneratorTestNextSampleSlowExcludedTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RANDOM_NUMBER_GENERATOR_TEST_NEXT_SAMPLE_SLOW_EXCLUDED_TEST_VTABLE: rt::Const<(
    rt::VTable<RandomNumberGeneratorTestNextSampleSlowExcludedTestVtable>,
    rt::VTable<WithParamInterface<i32>>,
)> = rt::Const::new((
    rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: RandomNumberGeneratorTestNextSampleSlowExcludedTestVtable {
            destroy: RandomNumberGeneratorTestNextSampleSlowExcludedTest::destroy,
            delete: |p0| unsafe {
                RandomNumberGeneratorTestNextSampleSlowExcludedTest::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
            tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
            test_body: RandomNumberGeneratorTestNextSampleSlowExcludedTest::test_body,
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        },
    },
    rt::VTable {
        offset_to_top: -(offset_of!(
            RandomNumberGeneratorTestNextSampleSlowExcludedTest,
            base.base.base_with_param_interface
        ) as isize),
        type_info: std::ptr::null(),
        slots: WithParamInterface::<i32> {
            destroy: |p0| unsafe {
                RandomNumberGeneratorTestNextSampleSlowExcludedTest::destroy((p0 as *mut u8).sub(offset_of!(
                    RandomNumberGeneratorTestNextSampleSlowExcludedTest,
                    base.base.base_with_param_interface
                ))
                    as *mut RandomNumberGeneratorTestNextSampleSlowExcludedTest)
            },
            delete: |p0| unsafe {
                RandomNumberGeneratorTestNextSampleSlowExcludedTest::destroy((p0 as *mut u8).sub(offset_of!(
                    RandomNumberGeneratorTestNextSampleSlowExcludedTest,
                    base.base.base_with_param_interface
                ))
                    as *mut RandomNumberGeneratorTestNextSampleSlowExcludedTest);
                rt::operator_delete((p0 as *mut u8).sub(offset_of!(
                    RandomNumberGeneratorTestNextSampleSlowExcludedTest,
                    base.base.base_with_param_interface
                )) as *mut rt::c_void);
            },
            _of: std::marker::PhantomData,
        },
    },
));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RandomNumberGeneratorTestNextSampleSlowExcludedMax1Test {
    pub base: RandomNumberGeneratorTest,
}

impl RandomNumberGeneratorTestNextSampleSlowExcludedMax1Test {
    pub unsafe fn test_body(this: *mut Self) {
        let n: usize = 1;
        let m: usize = 5;
        rt::object!(
            excluded = UnorderedSetUsize::construct(initializer_list::<usize> {
                __begin: &[0usize, 2, 3, 4] as *const [usize; 4] as *const usize,
                __size: 4
            })
        );
        rt::local!(
            rng = RandomNumberGenerator::construct_with_seed(*WithParamInterface_2::<i32>::get_param() as isize)
        );
        for _ in 0..MAX_RUNS {
            rt::object!(
                VectorElementOfImplCorpusTypeAllocator,
                sample = RandomNumberGenerator::next_sample_slow(rng, m, n, excluded)
            );
            check_slow_sample(sample, m, n, excluded);
        }
    }
}

pub static RANDOM_NUMBER_GENERATOR_TEST_NEXT_SAMPLE_SLOW_EXCLUDED_MAX1_TEST_GTEST_REGISTERING_DUMMY: rt::Global<i32> =
    rt::Global::zeroed();

pub unsafe fn start_random_number_generator_test_next_sample_slow_excluded_max1_test_gtest_registering_dummy() {
    *RANDOM_NUMBER_GENERATOR_TEST_NEXT_SAMPLE_SLOW_EXCLUDED_MAX1_TEST_GTEST_REGISTERING_DUMMY.p() =
        RandomNumberGeneratorTestNextSampleSlowExcludedMax1Test::add_to_registry();
}

impl RandomNumberGeneratorTestNextSampleSlowExcludedMax1Test {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        RandomNumberGeneratorTest::destroy(this as *mut RandomNumberGeneratorTest);
    }

    #[inline]
    pub unsafe fn add_to_registry() -> i32 {
        {
            rt::temp!(t, basic_string<i8>);
            rt::temp!(t_3, basic_string<i8>);
            rt::temp!(t_2, CodeLocation);
            rt::temp!(t_4, basic_string<i8>);
            rt::temp!(t_5, CodeLocation);
            ParameterizedTestSuiteInfoVtable::<RandomNumberGeneratorTest, i32>::add_test_pattern(
                ParameterizedTestSuiteRegistry::get_test_suite_pattern_holder_random_number_generator_test(
                    UnitTest::parameterized_test_registry(UnitTest::get_instance()),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t.p(),
                            c"RandomNumberGeneratorTest".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t.live()
                    },
                    {
                        CodeLocation::construct(
                            t_2.p(),
                            {
                                <basic_string<i8>>::construct_with_s(
                                    t_3.p(),
                                    c"../../test/unittests/base/utils/random-number-generator-unittest.cc".as_ptr(),
                                    rt::zeroed!(allocator<i8>),
                                );
                                t_3.live()
                            },
                            236,
                        );
                        t_2.live()
                    },
                ),
                c"RandomNumberGeneratorTest".as_ptr(),
                c"NextSampleSlowExcludedMax1".as_ptr(),
                rt::new_at(
                    rt::operator_new(size_of::<TestMetaFactoryVtable<Self, i32>>())
                        as *mut TestMetaFactoryVtable<Self, i32>,
                    TestMetaFactoryVtable::<Self, i32>::new(),
                ) as *mut TestMetaFactoryBase<i32>,
                {
                    CodeLocation::construct(
                        t_5.p(),
                        {
                            <basic_string<i8>>::construct_with_s(
                                t_4.p(),
                                c"../../test/unittests/base/utils/random-number-generator-unittest.cc".as_ptr(),
                                rt::zeroed!(allocator<i8>),
                            );
                            t_4.live()
                        },
                        236,
                    );
                    t_5.live()
                },
            );
        }
        0
    }

    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        RandomNumberGeneratorTest::construct(this as *mut RandomNumberGeneratorTest);
        *(this as *mut *const rt::Table) =
            &raw const RANDOM_NUMBER_GENERATOR_TEST_NEXT_SAMPLE_SLOW_EXCLUDED_MAX1_TEST_VTABLE.0.0.slots
                as *const rt::Table;
        (*this).base.base.base_with_param_interface.vptr =
            &raw const RANDOM_NUMBER_GENERATOR_TEST_NEXT_SAMPLE_SLOW_EXCLUDED_MAX1_TEST_VTABLE.0.1.slots
                as *const rt::Table;
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RandomNumberGeneratorTestNextSampleSlowExcludedMax1TestVtable {
    pub destroy: unsafe fn(*mut RandomNumberGeneratorTestNextSampleSlowExcludedMax1Test),
    pub delete: unsafe fn(*mut RandomNumberGeneratorTestNextSampleSlowExcludedMax1Test),
    pub set_up: unsafe fn(*mut RandomNumberGeneratorTestNextSampleSlowExcludedMax1Test),
    pub tear_down: unsafe fn(*mut RandomNumberGeneratorTestNextSampleSlowExcludedMax1Test),
    pub test_body: unsafe fn(*mut RandomNumberGeneratorTestNextSampleSlowExcludedMax1Test),
    pub setup:
        unsafe fn(*mut RandomNumberGeneratorTestNextSampleSlowExcludedMax1Test) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RANDOM_NUMBER_GENERATOR_TEST_NEXT_SAMPLE_SLOW_EXCLUDED_MAX1_TEST_VTABLE: rt::Const<(
    rt::VTable<RandomNumberGeneratorTestNextSampleSlowExcludedMax1TestVtable>,
    rt::VTable<WithParamInterface<i32>>,
)> = rt::Const::new((
    rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: RandomNumberGeneratorTestNextSampleSlowExcludedMax1TestVtable {
            destroy: RandomNumberGeneratorTestNextSampleSlowExcludedMax1Test::destroy,
            delete: |p0| unsafe {
                RandomNumberGeneratorTestNextSampleSlowExcludedMax1Test::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
            tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
            test_body: RandomNumberGeneratorTestNextSampleSlowExcludedMax1Test::test_body,
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        },
    },
    rt::VTable {
        offset_to_top: -(offset_of!(
            RandomNumberGeneratorTestNextSampleSlowExcludedMax1Test,
            base.base.base_with_param_interface
        ) as isize),
        type_info: std::ptr::null(),
        slots: WithParamInterface::<i32> {
            destroy: |p0| unsafe {
                RandomNumberGeneratorTestNextSampleSlowExcludedMax1Test::destroy((p0 as *mut u8).sub(offset_of!(
                    RandomNumberGeneratorTestNextSampleSlowExcludedMax1Test,
                    base.base.base_with_param_interface
                ))
                    as *mut RandomNumberGeneratorTestNextSampleSlowExcludedMax1Test)
            },
            delete: |p0| unsafe {
                RandomNumberGeneratorTestNextSampleSlowExcludedMax1Test::destroy((p0 as *mut u8).sub(offset_of!(
                    RandomNumberGeneratorTestNextSampleSlowExcludedMax1Test,
                    base.base.base_with_param_interface
                ))
                    as *mut RandomNumberGeneratorTestNextSampleSlowExcludedMax1Test);
                rt::operator_delete((p0 as *mut u8).sub(offset_of!(
                    RandomNumberGeneratorTestNextSampleSlowExcludedMax1Test,
                    base.base.base_with_param_interface
                )) as *mut rt::c_void);
            },
            _of: std::marker::PhantomData,
        },
    },
));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RandomNumberGeneratorTestNextSampleSlowExcludedMax2Test {
    pub base: RandomNumberGeneratorTest,
}

impl RandomNumberGeneratorTestNextSampleSlowExcludedMax2Test {
    pub unsafe fn test_body(this: *mut Self) {
        let n: usize = 7;
        let m: usize = 10;
        rt::object!(
            excluded = UnorderedSetUsize::construct(initializer_list::<usize> {
                __begin: &[0usize, 4, 8] as *const [usize; 3] as *const usize,
                __size: 3
            })
        );
        rt::local!(
            rng = RandomNumberGenerator::construct_with_seed(*WithParamInterface_2::<i32>::get_param() as isize)
        );
        for _ in 0..MAX_RUNS {
            rt::object!(
                VectorElementOfImplCorpusTypeAllocator,
                sample = RandomNumberGenerator::next_sample_slow(rng, m, n, excluded)
            );
            check_slow_sample(sample, m, n, excluded);
        }
    }
}

pub static RANDOM_NUMBER_GENERATOR_TEST_NEXT_SAMPLE_SLOW_EXCLUDED_MAX2_TEST_GTEST_REGISTERING_DUMMY: rt::Global<i32> =
    rt::Global::zeroed();

pub unsafe fn start_random_number_generator_test_next_sample_slow_excluded_max2_test_gtest_registering_dummy() {
    *RANDOM_NUMBER_GENERATOR_TEST_NEXT_SAMPLE_SLOW_EXCLUDED_MAX2_TEST_GTEST_REGISTERING_DUMMY.p() =
        RandomNumberGeneratorTestNextSampleSlowExcludedMax2Test::add_to_registry();
}

impl RandomNumberGeneratorTestNextSampleSlowExcludedMax2Test {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        RandomNumberGeneratorTest::destroy(this as *mut RandomNumberGeneratorTest);
    }

    #[inline]
    pub unsafe fn add_to_registry() -> i32 {
        {
            rt::temp!(t, basic_string<i8>);
            rt::temp!(t_3, basic_string<i8>);
            rt::temp!(t_2, CodeLocation);
            rt::temp!(t_4, basic_string<i8>);
            rt::temp!(t_5, CodeLocation);
            ParameterizedTestSuiteInfoVtable::<RandomNumberGeneratorTest, i32>::add_test_pattern(
                ParameterizedTestSuiteRegistry::get_test_suite_pattern_holder_random_number_generator_test(
                    UnitTest::parameterized_test_registry(UnitTest::get_instance()),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t.p(),
                            c"RandomNumberGeneratorTest".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t.live()
                    },
                    {
                        CodeLocation::construct(
                            t_2.p(),
                            {
                                <basic_string<i8>>::construct_with_s(
                                    t_3.p(),
                                    c"../../test/unittests/base/utils/random-number-generator-unittest.cc".as_ptr(),
                                    rt::zeroed!(allocator<i8>),
                                );
                                t_3.live()
                            },
                            249,
                        );
                        t_2.live()
                    },
                ),
                c"RandomNumberGeneratorTest".as_ptr(),
                c"NextSampleSlowExcludedMax2".as_ptr(),
                rt::new_at(
                    rt::operator_new(size_of::<TestMetaFactoryVtable<Self, i32>>())
                        as *mut TestMetaFactoryVtable<Self, i32>,
                    TestMetaFactoryVtable::<Self, i32>::new(),
                ) as *mut TestMetaFactoryBase<i32>,
                {
                    CodeLocation::construct(
                        t_5.p(),
                        {
                            <basic_string<i8>>::construct_with_s(
                                t_4.p(),
                                c"../../test/unittests/base/utils/random-number-generator-unittest.cc".as_ptr(),
                                rt::zeroed!(allocator<i8>),
                            );
                            t_4.live()
                        },
                        249,
                    );
                    t_5.live()
                },
            );
        }
        0
    }

    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        RandomNumberGeneratorTest::construct(this as *mut RandomNumberGeneratorTest);
        *(this as *mut *const rt::Table) =
            &raw const RANDOM_NUMBER_GENERATOR_TEST_NEXT_SAMPLE_SLOW_EXCLUDED_MAX2_TEST_VTABLE.0.0.slots
                as *const rt::Table;
        (*this).base.base.base_with_param_interface.vptr =
            &raw const RANDOM_NUMBER_GENERATOR_TEST_NEXT_SAMPLE_SLOW_EXCLUDED_MAX2_TEST_VTABLE.0.1.slots
                as *const rt::Table;
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RandomNumberGeneratorTestNextSampleSlowExcludedMax2TestVtable {
    pub destroy: unsafe fn(*mut RandomNumberGeneratorTestNextSampleSlowExcludedMax2Test),
    pub delete: unsafe fn(*mut RandomNumberGeneratorTestNextSampleSlowExcludedMax2Test),
    pub set_up: unsafe fn(*mut RandomNumberGeneratorTestNextSampleSlowExcludedMax2Test),
    pub tear_down: unsafe fn(*mut RandomNumberGeneratorTestNextSampleSlowExcludedMax2Test),
    pub test_body: unsafe fn(*mut RandomNumberGeneratorTestNextSampleSlowExcludedMax2Test),
    pub setup:
        unsafe fn(*mut RandomNumberGeneratorTestNextSampleSlowExcludedMax2Test) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RANDOM_NUMBER_GENERATOR_TEST_NEXT_SAMPLE_SLOW_EXCLUDED_MAX2_TEST_VTABLE: rt::Const<(
    rt::VTable<RandomNumberGeneratorTestNextSampleSlowExcludedMax2TestVtable>,
    rt::VTable<WithParamInterface<i32>>,
)> = rt::Const::new((
    rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: RandomNumberGeneratorTestNextSampleSlowExcludedMax2TestVtable {
            destroy: RandomNumberGeneratorTestNextSampleSlowExcludedMax2Test::destroy,
            delete: |p0| unsafe {
                RandomNumberGeneratorTestNextSampleSlowExcludedMax2Test::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
            tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
            test_body: RandomNumberGeneratorTestNextSampleSlowExcludedMax2Test::test_body,
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        },
    },
    rt::VTable {
        offset_to_top: -(offset_of!(
            RandomNumberGeneratorTestNextSampleSlowExcludedMax2Test,
            base.base.base_with_param_interface
        ) as isize),
        type_info: std::ptr::null(),
        slots: WithParamInterface::<i32> {
            destroy: |p0| unsafe {
                RandomNumberGeneratorTestNextSampleSlowExcludedMax2Test::destroy((p0 as *mut u8).sub(offset_of!(
                    RandomNumberGeneratorTestNextSampleSlowExcludedMax2Test,
                    base.base.base_with_param_interface
                ))
                    as *mut RandomNumberGeneratorTestNextSampleSlowExcludedMax2Test)
            },
            delete: |p0| unsafe {
                RandomNumberGeneratorTestNextSampleSlowExcludedMax2Test::destroy((p0 as *mut u8).sub(offset_of!(
                    RandomNumberGeneratorTestNextSampleSlowExcludedMax2Test,
                    base.base.base_with_param_interface
                ))
                    as *mut RandomNumberGeneratorTestNextSampleSlowExcludedMax2Test);
                rt::operator_delete((p0 as *mut u8).sub(offset_of!(
                    RandomNumberGeneratorTestNextSampleSlowExcludedMax2Test,
                    base.base.base_with_param_interface
                )) as *mut rt::c_void);
            },
            _of: std::marker::PhantomData,
        },
    },
));

pub unsafe fn gtest_random_seeds_random_number_generator_test_eval_generate_name_(
    ret: *mut basic_string<i8>,
    info: *const TestParamInfo<i32>,
) {
    always_false();
    default_param_name_2::<i32>(ret, *info);
}

pub unsafe fn gtest_random_seeds_random_number_generator_test_eval_generator_(ret: *mut ParamGenerator<i32>) {
    ValueArray_5::<i32, i32>::to_i32_param_generator(
        ret,
        &values_3::<i32, i32>(-2147483647 - 1, -1, 0, 1, 42, 100, 1234567890, 987654321, i32::MAX),
    );
}

pub static GTEST_RANDOM_SEEDS_RANDOM_NUMBER_GENERATOR_TEST_DUMMY: rt::Global<i32> = rt::Global::zeroed();

pub unsafe fn start_gtest_random_seeds_random_number_generator_test_dummy() {
    *GTEST_RANDOM_SEEDS_RANDOM_NUMBER_GENERATOR_TEST_DUMMY.p() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, basic_string<i8>);
        ParameterizedTestSuiteInfoVtable::<RandomNumberGeneratorTest, i32>::add_test_suite_instantiation(
            ParameterizedTestSuiteRegistry::get_test_suite_pattern_holder_random_number_generator_test(
                UnitTest::parameterized_test_registry(UnitTest::get_instance()),
                {
                    <basic_string<i8>>::construct_with_s(
                        t.p(),
                        c"RandomNumberGeneratorTest".as_ptr(),
                        rt::zeroed!(allocator<i8>),
                    );
                    t.live()
                },
                {
                    CodeLocation::construct(
                        t_2.p(),
                        {
                            <basic_string<i8>>::construct_with_s(
                                t_3.p(),
                                c"../../test/unittests/base/utils/random-number-generator-unittest.cc".as_ptr(),
                                rt::zeroed!(allocator<i8>),
                            );
                            t_3.live()
                        },
                        264,
                    );
                    t_2.live()
                },
            ),
            {
                <basic_string<i8>>::construct_with_s(t_4.p(), c"RandomSeeds".as_ptr(), rt::zeroed!(allocator<i8>));
                t_4.live()
            },
            Some(gtest_random_seeds_random_number_generator_test_eval_generator_),
            Some(gtest_random_seeds_random_number_generator_test_eval_generate_name_),
            c"../../test/unittests/base/utils/random-number-generator-unittest.cc".as_ptr(),
            264,
        )
    };
}

pub static RANDOM_SEEDS: rt::Const<[isize; 6]> = rt::Const::new([-1, 1, 42, 100, 1234567890, 987654321]);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RandomNumberGeneratorIsolateTestRandomSeedFlagIsUsedTest {
    pub base: WithDefaultPlatformMixinVtable<Test>,
}

impl RandomNumberGeneratorIsolateTestRandomSeedFlagIsUsedTest {
    pub unsafe fn test_body(this: *mut Self) {
        let mut n: u32 = 0;
        while (n as usize) < rt::len(RANDOM_SEEDS.p()) {
            {
                rt::object!(
                    flag_scope = FlagScope::<i32>::construct(
                        &raw mut (*V8_FLAGS.p()).random_seed,
                        *(RANDOM_SEEDS.p() as *const isize).offset(n as isize) as i32
                    )
                );
                rt::object!(isolate_wrapper = IsolateWrapper::construct(CountersMode::NoCounters, true));
                let rng = Isolate::random_number_generator(IsolateWrapper::i_isolate(isolate_wrapper));
                let _cmp = cmp_eq_impl_isize_isize(
                    *(RANDOM_SEEDS.p() as *const isize).offset(n as isize),
                    RandomNumberGenerator::initial_seed(rng),
                );
                rt::check!(_cmp, v8_fatal, c"kRandomSeeds[n] == rng.initial_seed()");
            }
            n += 1;
        }
    }
}

pub static RANDOM_NUMBER_GENERATOR_ISOLATE_TEST_RANDOM_SEED_FLAG_IS_USED_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_random_number_generator_isolate_test_random_seed_flag_is_used_test_test_info() {
    *RANDOM_NUMBER_GENERATOR_ISOLATE_TEST_RANDOM_SEED_FLAG_IS_USED_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrRandomNumberGeneratorIsolateTestRandomSeedFlagIsUsedTest);
        <basic_string<i8>>::construct_with_s(
            t.p(),
            c"RandomNumberGeneratorIsolateTest".as_ptr(),
            rt::zeroed!(allocator<i8>),
        );
        make_and_register_test_info(
            t.live(),
            c"RandomSeedFlagIsUsed".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/base/utils/random-number-generator-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    276,
                );
                t_2.live()
            },
            get_type_id_test_with_platform_with_default_platform_mixin(),
            SuiteApiResolver::<WithDefaultPlatformMixinVtable<Test>>::get_set_up_case_or_suite(
                c"../../test/unittests/base/utils/random-number-generator-unittest.cc".as_ptr(),
                276,
            ),
            SuiteApiResolver::<WithDefaultPlatformMixinVtable<Test>>::get_tear_down_case_or_suite(
                c"../../test/unittests/base/utils/random-number-generator-unittest.cc".as_ptr(),
                276,
            ),
            UniquePtrRandomNumberGeneratorIsolateTestRandomSeedFlagIsUsedTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<RandomNumberGeneratorIsolateTestRandomSeedFlagIsUsedTest>>(TestFactoryImplVtable::<RandomNumberGeneratorIsolateTestRandomSeedFlagIsUsedTest>::new_random_number_generator_isolate_test_random_seed_flag_is_used_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RandomNumberGeneratorIsolateTestRandomSeedFlagIsUsedTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithDefaultPlatformMixinVtable::<Test>::construct(this as *mut WithDefaultPlatformMixinVtable<Test>);
        (*this).base.base.vptr =
            &raw const RANDOM_NUMBER_GENERATOR_ISOLATE_TEST_RANDOM_SEED_FLAG_IS_USED_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithDefaultPlatformMixinVtable::<Test>::destroy(this as *mut WithDefaultPlatformMixinVtable<Test>);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RandomNumberGeneratorIsolateTestRandomSeedFlagIsUsedTestVtable {
    pub destroy: unsafe fn(*mut RandomNumberGeneratorIsolateTestRandomSeedFlagIsUsedTest),
    pub delete: unsafe fn(*mut RandomNumberGeneratorIsolateTestRandomSeedFlagIsUsedTest),
    pub set_up: unsafe fn(*mut RandomNumberGeneratorIsolateTestRandomSeedFlagIsUsedTest),
    pub tear_down: unsafe fn(*mut RandomNumberGeneratorIsolateTestRandomSeedFlagIsUsedTest),
    pub test_body: unsafe fn(*mut RandomNumberGeneratorIsolateTestRandomSeedFlagIsUsedTest),
    pub setup:
        unsafe fn(*mut RandomNumberGeneratorIsolateTestRandomSeedFlagIsUsedTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RANDOM_NUMBER_GENERATOR_ISOLATE_TEST_RANDOM_SEED_FLAG_IS_USED_TEST_VTABLE: rt::Const<(
    rt::VTable<RandomNumberGeneratorIsolateTestRandomSeedFlagIsUsedTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RandomNumberGeneratorIsolateTestRandomSeedFlagIsUsedTestVtable {
        destroy: RandomNumberGeneratorIsolateTestRandomSeedFlagIsUsedTest::destroy,
        delete: |p0| unsafe {
            RandomNumberGeneratorIsolateTestRandomSeedFlagIsUsedTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RandomNumberGeneratorIsolateTestRandomSeedFlagIsUsedTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

/// Chi squared for getting m 0s out of n bits.
pub unsafe fn chi_squared(m: i32, n: i32) -> f64 {
    let ys_minus_np1 = m as f64 - n as f64 / 2.0;
    let chi_squared_1 = ys_minus_np1 * ys_minus_np1 * 2.0 / n as f64;
    let ys_minus_np2 = n.wrapping_sub(m) as f64 - n as f64 / 2.0;
    let chi_squared_2 = ys_minus_np2 * ys_minus_np2 * 2.0 / n as f64;
    chi_squared_1 + chi_squared_2
}

/// Test for correlations between recent bits from the PRNG, or bits that are
/// biased.
pub unsafe fn random_bit_correlation(random_bit: i32) {
    rt::object!(flag_scope = FlagScope::<i32>::construct(&raw mut (*V8_FLAGS.p()).random_seed, 31415926));
    rt::object!(isolate_wrapper = IsolateWrapper::construct(CountersMode::NoCounters, true));
    let isolate = IsolateWrapper::isolate(isolate_wrapper);
    let i_isolate = IsolateWrapper::i_isolate(isolate_wrapper);
    let rng = Isolate::random_number_generator(i_isolate);
    let history: i32 = 8;
    let repeats: i32 = 10000;
    rt::local!(history_2, [u32; 8]);
    // The predictor bit is either constant 0 or 1, or one of the bits from the
    // history.
    for predictor_bit in -2..32i32 {
        // The predicted bit is one of the bits from the PRNG.
        for ago in 0..history {
            // We don't want to check whether each bit predicts itself.
            if ago == 0 && predictor_bit == random_bit {
                continue;
            }
            // Enter the new random value into the history
            let mut i = ago;
            while i >= 0 {
                *(history_2 as *mut u32).offset(i as isize) =
                    bit_cast::<i32, u32>(&RandomNumberGenerator::next_int(rng));
                i -= 1;
            }
            // Find out how many of the bits are the same as the prediction bit.
            let mut m: i32 = 0;
            for _ in 0..repeats {
                let _scope = rt::scoped(HandleScope::new(isolate));
                let random = bit_cast::<i32, u32>(&RandomNumberGenerator::next_int(rng));
                let mut j = ago - 1;
                while j >= 0 {
                    *(history_2 as *mut u32).offset(j.wrapping_add(1) as isize) =
                        *(history_2 as *mut u32).offset(j as isize);
                    j -= 1;
                }
                (*history_2)[0] = random;
                let predicted: i32 = if predictor_bit >= 0 {
                    ((*(history_2 as *mut u32).offset(ago as isize) >> predictor_bit) & 1) as i32
                } else if predictor_bit == -2 {
                    0
                } else {
                    1
                };
                let bit = (random.wrapping_shr(random_bit as u32) & 1) as i32;
                if bit == predicted {
                    m = m.wrapping_add(1);
                }
            }
            // Chi squared analysis for k = 2 (2, states: same/not-same) and one
            // degree of freedom (k - 1).
            let chi_squared = self::chi_squared(m, repeats);
            if chi_squared > 24.0 {
                let percent: i32 = rt::f64_to_i32(m as f64 * 100.0 / repeats as f64);
                if predictor_bit < 0 {
                    print_f(
                        c"Bit %d is %d %d%% of the time\n".as_ptr(),
                        rt::va!(random_bit, if predictor_bit == -2 { 0i32 } else { 1i32 }, percent),
                    );
                } else {
                    print_f(
                        c"Bit %d is the same as bit %d %d ago %d%% of the time\n".as_ptr(),
                        rt::va!(random_bit, predictor_bit, ago, percent),
                    );
                }
            }
            // For 1 degree of freedom this corresponds to 1 in a million.  We are
            // running ~8000 tests, so that would be surprising.
            let _cmp = cmp_le_impl(chi_squared, 24);
            rt::check!(_cmp, v8_fatal, c"chi_squared <= 24");
            // If the predictor bit is a fixed 0 or 1 then it makes no sense to
            // repeat the test with a different age.
            if predictor_bit < 0 {
                break;
            }
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RandomNumberGeneratorIsolateTestRandomBitCorrelations0Test {
    pub base: WithDefaultPlatformMixinVtable<Test>,
}

impl RandomNumberGeneratorIsolateTestRandomBitCorrelations0Test {
    pub unsafe fn test_body(this: *mut Self) { random_bit_correlation(0); }
}

pub static RANDOM_NUMBER_GENERATOR_ISOLATE_TEST_RANDOM_BIT_CORRELATIONS0_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_random_number_generator_isolate_test_random_bit_correlations0_test_test_info() {
    *RANDOM_NUMBER_GENERATOR_ISOLATE_TEST_RANDOM_BIT_CORRELATIONS0_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrRandomNumberGeneratorIsolateTestRandomBitCorrelations0Test);
        <basic_string<i8>>::construct_with_s(
            t.p(),
            c"RandomNumberGeneratorIsolateTest".as_ptr(),
            rt::zeroed!(allocator<i8>),
        );
        make_and_register_test_info(
            t.live(),
            c"RandomBitCorrelations0".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/base/utils/random-number-generator-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    373,
                );
                t_2.live()
            },
            get_type_id_test_with_platform_with_default_platform_mixin(),
            SuiteApiResolver::<WithDefaultPlatformMixinVtable<Test>>::get_set_up_case_or_suite(
                c"../../test/unittests/base/utils/random-number-generator-unittest.cc".as_ptr(),
                373,
            ),
            SuiteApiResolver::<WithDefaultPlatformMixinVtable<Test>>::get_tear_down_case_or_suite(
                c"../../test/unittests/base/utils/random-number-generator-unittest.cc".as_ptr(),
                373,
            ),
            UniquePtrRandomNumberGeneratorIsolateTestRandomBitCorrelations0Test::release({
                *t_4.p() = make_unique::<
                    TestFactoryImplVtable<RandomNumberGeneratorIsolateTestRandomBitCorrelations0Test>,
                >(TestFactoryImplVtable::<
                    RandomNumberGeneratorIsolateTestRandomBitCorrelations0Test,
                >::new_random_number_generator_isolate_test_random_bit_correlations0_test(
                ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RandomNumberGeneratorIsolateTestRandomBitCorrelations0Test {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithDefaultPlatformMixinVtable::<Test>::construct(this as *mut WithDefaultPlatformMixinVtable<Test>);
        (*this).base.base.vptr =
            &raw const RANDOM_NUMBER_GENERATOR_ISOLATE_TEST_RANDOM_BIT_CORRELATIONS0_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithDefaultPlatformMixinVtable::<Test>::destroy(this as *mut WithDefaultPlatformMixinVtable<Test>);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RandomNumberGeneratorIsolateTestRandomBitCorrelations0TestVtable {
    pub destroy: unsafe fn(*mut RandomNumberGeneratorIsolateTestRandomBitCorrelations0Test),
    pub delete: unsafe fn(*mut RandomNumberGeneratorIsolateTestRandomBitCorrelations0Test),
    pub set_up: unsafe fn(*mut RandomNumberGeneratorIsolateTestRandomBitCorrelations0Test),
    pub tear_down: unsafe fn(*mut RandomNumberGeneratorIsolateTestRandomBitCorrelations0Test),
    pub test_body: unsafe fn(*mut RandomNumberGeneratorIsolateTestRandomBitCorrelations0Test),
    pub setup: unsafe fn(
        *mut RandomNumberGeneratorIsolateTestRandomBitCorrelations0Test,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RANDOM_NUMBER_GENERATOR_ISOLATE_TEST_RANDOM_BIT_CORRELATIONS0_TEST_VTABLE: rt::Const<(
    rt::VTable<RandomNumberGeneratorIsolateTestRandomBitCorrelations0TestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RandomNumberGeneratorIsolateTestRandomBitCorrelations0TestVtable {
        destroy: RandomNumberGeneratorIsolateTestRandomBitCorrelations0Test::destroy,
        delete: |p0| unsafe {
            RandomNumberGeneratorIsolateTestRandomBitCorrelations0Test::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RandomNumberGeneratorIsolateTestRandomBitCorrelations0Test::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RandomNumberGeneratorIsolateTestRandomBitCorrelations1Test {
    pub base: WithDefaultPlatformMixinVtable<Test>,
}

impl RandomNumberGeneratorIsolateTestRandomBitCorrelations1Test {
    pub unsafe fn test_body(this: *mut Self) { random_bit_correlation(1); }
}

pub static RANDOM_NUMBER_GENERATOR_ISOLATE_TEST_RANDOM_BIT_CORRELATIONS1_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_random_number_generator_isolate_test_random_bit_correlations1_test_test_info() {
    *RANDOM_NUMBER_GENERATOR_ISOLATE_TEST_RANDOM_BIT_CORRELATIONS1_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrRandomNumberGeneratorIsolateTestRandomBitCorrelations1Test);
        <basic_string<i8>>::construct_with_s(
            t.p(),
            c"RandomNumberGeneratorIsolateTest".as_ptr(),
            rt::zeroed!(allocator<i8>),
        );
        make_and_register_test_info(
            t.live(),
            c"RandomBitCorrelations1".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/base/utils/random-number-generator-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    374,
                );
                t_2.live()
            },
            get_type_id_test_with_platform_with_default_platform_mixin(),
            SuiteApiResolver::<WithDefaultPlatformMixinVtable<Test>>::get_set_up_case_or_suite(
                c"../../test/unittests/base/utils/random-number-generator-unittest.cc".as_ptr(),
                374,
            ),
            SuiteApiResolver::<WithDefaultPlatformMixinVtable<Test>>::get_tear_down_case_or_suite(
                c"../../test/unittests/base/utils/random-number-generator-unittest.cc".as_ptr(),
                374,
            ),
            UniquePtrRandomNumberGeneratorIsolateTestRandomBitCorrelations1Test::release({
                *t_4.p() = make_unique::<
                    TestFactoryImplVtable<RandomNumberGeneratorIsolateTestRandomBitCorrelations1Test>,
                >(TestFactoryImplVtable::<
                    RandomNumberGeneratorIsolateTestRandomBitCorrelations1Test,
                >::new_random_number_generator_isolate_test_random_bit_correlations1_test(
                ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RandomNumberGeneratorIsolateTestRandomBitCorrelations1Test {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithDefaultPlatformMixinVtable::<Test>::construct(this as *mut WithDefaultPlatformMixinVtable<Test>);
        (*this).base.base.vptr =
            &raw const RANDOM_NUMBER_GENERATOR_ISOLATE_TEST_RANDOM_BIT_CORRELATIONS1_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithDefaultPlatformMixinVtable::<Test>::destroy(this as *mut WithDefaultPlatformMixinVtable<Test>);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RandomNumberGeneratorIsolateTestRandomBitCorrelations1TestVtable {
    pub destroy: unsafe fn(*mut RandomNumberGeneratorIsolateTestRandomBitCorrelations1Test),
    pub delete: unsafe fn(*mut RandomNumberGeneratorIsolateTestRandomBitCorrelations1Test),
    pub set_up: unsafe fn(*mut RandomNumberGeneratorIsolateTestRandomBitCorrelations1Test),
    pub tear_down: unsafe fn(*mut RandomNumberGeneratorIsolateTestRandomBitCorrelations1Test),
    pub test_body: unsafe fn(*mut RandomNumberGeneratorIsolateTestRandomBitCorrelations1Test),
    pub setup: unsafe fn(
        *mut RandomNumberGeneratorIsolateTestRandomBitCorrelations1Test,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RANDOM_NUMBER_GENERATOR_ISOLATE_TEST_RANDOM_BIT_CORRELATIONS1_TEST_VTABLE: rt::Const<(
    rt::VTable<RandomNumberGeneratorIsolateTestRandomBitCorrelations1TestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RandomNumberGeneratorIsolateTestRandomBitCorrelations1TestVtable {
        destroy: RandomNumberGeneratorIsolateTestRandomBitCorrelations1Test::destroy,
        delete: |p0| unsafe {
            RandomNumberGeneratorIsolateTestRandomBitCorrelations1Test::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RandomNumberGeneratorIsolateTestRandomBitCorrelations1Test::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RandomNumberGeneratorIsolateTestRandomBitCorrelations2Test {
    pub base: WithDefaultPlatformMixinVtable<Test>,
}

impl RandomNumberGeneratorIsolateTestRandomBitCorrelations2Test {
    pub unsafe fn test_body(this: *mut Self) { random_bit_correlation(2); }
}

pub static RANDOM_NUMBER_GENERATOR_ISOLATE_TEST_RANDOM_BIT_CORRELATIONS2_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_random_number_generator_isolate_test_random_bit_correlations2_test_test_info() {
    *RANDOM_NUMBER_GENERATOR_ISOLATE_TEST_RANDOM_BIT_CORRELATIONS2_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrRandomNumberGeneratorIsolateTestRandomBitCorrelations2Test);
        <basic_string<i8>>::construct_with_s(
            t.p(),
            c"RandomNumberGeneratorIsolateTest".as_ptr(),
            rt::zeroed!(allocator<i8>),
        );
        make_and_register_test_info(
            t.live(),
            c"RandomBitCorrelations2".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/base/utils/random-number-generator-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    375,
                );
                t_2.live()
            },
            get_type_id_test_with_platform_with_default_platform_mixin(),
            SuiteApiResolver::<WithDefaultPlatformMixinVtable<Test>>::get_set_up_case_or_suite(
                c"../../test/unittests/base/utils/random-number-generator-unittest.cc".as_ptr(),
                375,
            ),
            SuiteApiResolver::<WithDefaultPlatformMixinVtable<Test>>::get_tear_down_case_or_suite(
                c"../../test/unittests/base/utils/random-number-generator-unittest.cc".as_ptr(),
                375,
            ),
            UniquePtrRandomNumberGeneratorIsolateTestRandomBitCorrelations2Test::release({
                *t_4.p() = make_unique::<
                    TestFactoryImplVtable<RandomNumberGeneratorIsolateTestRandomBitCorrelations2Test>,
                >(TestFactoryImplVtable::<
                    RandomNumberGeneratorIsolateTestRandomBitCorrelations2Test,
                >::new_random_number_generator_isolate_test_random_bit_correlations2_test(
                ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RandomNumberGeneratorIsolateTestRandomBitCorrelations2Test {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithDefaultPlatformMixinVtable::<Test>::construct(this as *mut WithDefaultPlatformMixinVtable<Test>);
        (*this).base.base.vptr =
            &raw const RANDOM_NUMBER_GENERATOR_ISOLATE_TEST_RANDOM_BIT_CORRELATIONS2_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithDefaultPlatformMixinVtable::<Test>::destroy(this as *mut WithDefaultPlatformMixinVtable<Test>);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RandomNumberGeneratorIsolateTestRandomBitCorrelations2TestVtable {
    pub destroy: unsafe fn(*mut RandomNumberGeneratorIsolateTestRandomBitCorrelations2Test),
    pub delete: unsafe fn(*mut RandomNumberGeneratorIsolateTestRandomBitCorrelations2Test),
    pub set_up: unsafe fn(*mut RandomNumberGeneratorIsolateTestRandomBitCorrelations2Test),
    pub tear_down: unsafe fn(*mut RandomNumberGeneratorIsolateTestRandomBitCorrelations2Test),
    pub test_body: unsafe fn(*mut RandomNumberGeneratorIsolateTestRandomBitCorrelations2Test),
    pub setup: unsafe fn(
        *mut RandomNumberGeneratorIsolateTestRandomBitCorrelations2Test,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RANDOM_NUMBER_GENERATOR_ISOLATE_TEST_RANDOM_BIT_CORRELATIONS2_TEST_VTABLE: rt::Const<(
    rt::VTable<RandomNumberGeneratorIsolateTestRandomBitCorrelations2TestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RandomNumberGeneratorIsolateTestRandomBitCorrelations2TestVtable {
        destroy: RandomNumberGeneratorIsolateTestRandomBitCorrelations2Test::destroy,
        delete: |p0| unsafe {
            RandomNumberGeneratorIsolateTestRandomBitCorrelations2Test::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RandomNumberGeneratorIsolateTestRandomBitCorrelations2Test::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RandomNumberGeneratorIsolateTestRandomBitCorrelations3Test {
    pub base: WithDefaultPlatformMixinVtable<Test>,
}

impl RandomNumberGeneratorIsolateTestRandomBitCorrelations3Test {
    pub unsafe fn test_body(this: *mut Self) { random_bit_correlation(3); }
}

pub static RANDOM_NUMBER_GENERATOR_ISOLATE_TEST_RANDOM_BIT_CORRELATIONS3_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_random_number_generator_isolate_test_random_bit_correlations3_test_test_info() {
    *RANDOM_NUMBER_GENERATOR_ISOLATE_TEST_RANDOM_BIT_CORRELATIONS3_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrRandomNumberGeneratorIsolateTestRandomBitCorrelations3Test);
        <basic_string<i8>>::construct_with_s(
            t.p(),
            c"RandomNumberGeneratorIsolateTest".as_ptr(),
            rt::zeroed!(allocator<i8>),
        );
        make_and_register_test_info(
            t.live(),
            c"RandomBitCorrelations3".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/base/utils/random-number-generator-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    376,
                );
                t_2.live()
            },
            get_type_id_test_with_platform_with_default_platform_mixin(),
            SuiteApiResolver::<WithDefaultPlatformMixinVtable<Test>>::get_set_up_case_or_suite(
                c"../../test/unittests/base/utils/random-number-generator-unittest.cc".as_ptr(),
                376,
            ),
            SuiteApiResolver::<WithDefaultPlatformMixinVtable<Test>>::get_tear_down_case_or_suite(
                c"../../test/unittests/base/utils/random-number-generator-unittest.cc".as_ptr(),
                376,
            ),
            UniquePtrRandomNumberGeneratorIsolateTestRandomBitCorrelations3Test::release({
                *t_4.p() = make_unique::<
                    TestFactoryImplVtable<RandomNumberGeneratorIsolateTestRandomBitCorrelations3Test>,
                >(TestFactoryImplVtable::<
                    RandomNumberGeneratorIsolateTestRandomBitCorrelations3Test,
                >::new_random_number_generator_isolate_test_random_bit_correlations3_test(
                ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RandomNumberGeneratorIsolateTestRandomBitCorrelations3Test {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithDefaultPlatformMixinVtable::<Test>::construct(this as *mut WithDefaultPlatformMixinVtable<Test>);
        (*this).base.base.vptr =
            &raw const RANDOM_NUMBER_GENERATOR_ISOLATE_TEST_RANDOM_BIT_CORRELATIONS3_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithDefaultPlatformMixinVtable::<Test>::destroy(this as *mut WithDefaultPlatformMixinVtable<Test>);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RandomNumberGeneratorIsolateTestRandomBitCorrelations3TestVtable {
    pub destroy: unsafe fn(*mut RandomNumberGeneratorIsolateTestRandomBitCorrelations3Test),
    pub delete: unsafe fn(*mut RandomNumberGeneratorIsolateTestRandomBitCorrelations3Test),
    pub set_up: unsafe fn(*mut RandomNumberGeneratorIsolateTestRandomBitCorrelations3Test),
    pub tear_down: unsafe fn(*mut RandomNumberGeneratorIsolateTestRandomBitCorrelations3Test),
    pub test_body: unsafe fn(*mut RandomNumberGeneratorIsolateTestRandomBitCorrelations3Test),
    pub setup: unsafe fn(
        *mut RandomNumberGeneratorIsolateTestRandomBitCorrelations3Test,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RANDOM_NUMBER_GENERATOR_ISOLATE_TEST_RANDOM_BIT_CORRELATIONS3_TEST_VTABLE: rt::Const<(
    rt::VTable<RandomNumberGeneratorIsolateTestRandomBitCorrelations3TestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RandomNumberGeneratorIsolateTestRandomBitCorrelations3TestVtable {
        destroy: RandomNumberGeneratorIsolateTestRandomBitCorrelations3Test::destroy,
        delete: |p0| unsafe {
            RandomNumberGeneratorIsolateTestRandomBitCorrelations3Test::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RandomNumberGeneratorIsolateTestRandomBitCorrelations3Test::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RandomNumberGeneratorIsolateTestRandomBitCorrelations4Test {
    pub base: WithDefaultPlatformMixinVtable<Test>,
}

impl RandomNumberGeneratorIsolateTestRandomBitCorrelations4Test {
    pub unsafe fn test_body(this: *mut Self) { random_bit_correlation(4); }
}

pub static RANDOM_NUMBER_GENERATOR_ISOLATE_TEST_RANDOM_BIT_CORRELATIONS4_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_random_number_generator_isolate_test_random_bit_correlations4_test_test_info() {
    *RANDOM_NUMBER_GENERATOR_ISOLATE_TEST_RANDOM_BIT_CORRELATIONS4_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrRandomNumberGeneratorIsolateTestRandomBitCorrelations4Test);
        <basic_string<i8>>::construct_with_s(
            t.p(),
            c"RandomNumberGeneratorIsolateTest".as_ptr(),
            rt::zeroed!(allocator<i8>),
        );
        make_and_register_test_info(
            t.live(),
            c"RandomBitCorrelations4".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/base/utils/random-number-generator-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    377,
                );
                t_2.live()
            },
            get_type_id_test_with_platform_with_default_platform_mixin(),
            SuiteApiResolver::<WithDefaultPlatformMixinVtable<Test>>::get_set_up_case_or_suite(
                c"../../test/unittests/base/utils/random-number-generator-unittest.cc".as_ptr(),
                377,
            ),
            SuiteApiResolver::<WithDefaultPlatformMixinVtable<Test>>::get_tear_down_case_or_suite(
                c"../../test/unittests/base/utils/random-number-generator-unittest.cc".as_ptr(),
                377,
            ),
            UniquePtrRandomNumberGeneratorIsolateTestRandomBitCorrelations4Test::release({
                *t_4.p() = make_unique::<
                    TestFactoryImplVtable<RandomNumberGeneratorIsolateTestRandomBitCorrelations4Test>,
                >(TestFactoryImplVtable::<
                    RandomNumberGeneratorIsolateTestRandomBitCorrelations4Test,
                >::new_random_number_generator_isolate_test_random_bit_correlations4_test(
                ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RandomNumberGeneratorIsolateTestRandomBitCorrelations4Test {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithDefaultPlatformMixinVtable::<Test>::construct(this as *mut WithDefaultPlatformMixinVtable<Test>);
        (*this).base.base.vptr =
            &raw const RANDOM_NUMBER_GENERATOR_ISOLATE_TEST_RANDOM_BIT_CORRELATIONS4_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithDefaultPlatformMixinVtable::<Test>::destroy(this as *mut WithDefaultPlatformMixinVtable<Test>);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RandomNumberGeneratorIsolateTestRandomBitCorrelations4TestVtable {
    pub destroy: unsafe fn(*mut RandomNumberGeneratorIsolateTestRandomBitCorrelations4Test),
    pub delete: unsafe fn(*mut RandomNumberGeneratorIsolateTestRandomBitCorrelations4Test),
    pub set_up: unsafe fn(*mut RandomNumberGeneratorIsolateTestRandomBitCorrelations4Test),
    pub tear_down: unsafe fn(*mut RandomNumberGeneratorIsolateTestRandomBitCorrelations4Test),
    pub test_body: unsafe fn(*mut RandomNumberGeneratorIsolateTestRandomBitCorrelations4Test),
    pub setup: unsafe fn(
        *mut RandomNumberGeneratorIsolateTestRandomBitCorrelations4Test,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RANDOM_NUMBER_GENERATOR_ISOLATE_TEST_RANDOM_BIT_CORRELATIONS4_TEST_VTABLE: rt::Const<(
    rt::VTable<RandomNumberGeneratorIsolateTestRandomBitCorrelations4TestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RandomNumberGeneratorIsolateTestRandomBitCorrelations4TestVtable {
        destroy: RandomNumberGeneratorIsolateTestRandomBitCorrelations4Test::destroy,
        delete: |p0| unsafe {
            RandomNumberGeneratorIsolateTestRandomBitCorrelations4Test::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RandomNumberGeneratorIsolateTestRandomBitCorrelations4Test::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RandomNumberGeneratorIsolateTestRandomBitCorrelations5Test {
    pub base: WithDefaultPlatformMixinVtable<Test>,
}

impl RandomNumberGeneratorIsolateTestRandomBitCorrelations5Test {
    pub unsafe fn test_body(this: *mut Self) { random_bit_correlation(5); }
}

pub static RANDOM_NUMBER_GENERATOR_ISOLATE_TEST_RANDOM_BIT_CORRELATIONS5_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_random_number_generator_isolate_test_random_bit_correlations5_test_test_info() {
    *RANDOM_NUMBER_GENERATOR_ISOLATE_TEST_RANDOM_BIT_CORRELATIONS5_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrRandomNumberGeneratorIsolateTestRandomBitCorrelations5Test);
        <basic_string<i8>>::construct_with_s(
            t.p(),
            c"RandomNumberGeneratorIsolateTest".as_ptr(),
            rt::zeroed!(allocator<i8>),
        );
        make_and_register_test_info(
            t.live(),
            c"RandomBitCorrelations5".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/base/utils/random-number-generator-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    378,
                );
                t_2.live()
            },
            get_type_id_test_with_platform_with_default_platform_mixin(),
            SuiteApiResolver::<WithDefaultPlatformMixinVtable<Test>>::get_set_up_case_or_suite(
                c"../../test/unittests/base/utils/random-number-generator-unittest.cc".as_ptr(),
                378,
            ),
            SuiteApiResolver::<WithDefaultPlatformMixinVtable<Test>>::get_tear_down_case_or_suite(
                c"../../test/unittests/base/utils/random-number-generator-unittest.cc".as_ptr(),
                378,
            ),
            UniquePtrRandomNumberGeneratorIsolateTestRandomBitCorrelations5Test::release({
                *t_4.p() = make_unique::<
                    TestFactoryImplVtable<RandomNumberGeneratorIsolateTestRandomBitCorrelations5Test>,
                >(TestFactoryImplVtable::<
                    RandomNumberGeneratorIsolateTestRandomBitCorrelations5Test,
                >::new_random_number_generator_isolate_test_random_bit_correlations5_test(
                ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RandomNumberGeneratorIsolateTestRandomBitCorrelations5Test {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithDefaultPlatformMixinVtable::<Test>::construct(this as *mut WithDefaultPlatformMixinVtable<Test>);
        (*this).base.base.vptr =
            &raw const RANDOM_NUMBER_GENERATOR_ISOLATE_TEST_RANDOM_BIT_CORRELATIONS5_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithDefaultPlatformMixinVtable::<Test>::destroy(this as *mut WithDefaultPlatformMixinVtable<Test>);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RandomNumberGeneratorIsolateTestRandomBitCorrelations5TestVtable {
    pub destroy: unsafe fn(*mut RandomNumberGeneratorIsolateTestRandomBitCorrelations5Test),
    pub delete: unsafe fn(*mut RandomNumberGeneratorIsolateTestRandomBitCorrelations5Test),
    pub set_up: unsafe fn(*mut RandomNumberGeneratorIsolateTestRandomBitCorrelations5Test),
    pub tear_down: unsafe fn(*mut RandomNumberGeneratorIsolateTestRandomBitCorrelations5Test),
    pub test_body: unsafe fn(*mut RandomNumberGeneratorIsolateTestRandomBitCorrelations5Test),
    pub setup: unsafe fn(
        *mut RandomNumberGeneratorIsolateTestRandomBitCorrelations5Test,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RANDOM_NUMBER_GENERATOR_ISOLATE_TEST_RANDOM_BIT_CORRELATIONS5_TEST_VTABLE: rt::Const<(
    rt::VTable<RandomNumberGeneratorIsolateTestRandomBitCorrelations5TestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RandomNumberGeneratorIsolateTestRandomBitCorrelations5TestVtable {
        destroy: RandomNumberGeneratorIsolateTestRandomBitCorrelations5Test::destroy,
        delete: |p0| unsafe {
            RandomNumberGeneratorIsolateTestRandomBitCorrelations5Test::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RandomNumberGeneratorIsolateTestRandomBitCorrelations5Test::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RandomNumberGeneratorIsolateTestRandomBitCorrelations6Test {
    pub base: WithDefaultPlatformMixinVtable<Test>,
}

impl RandomNumberGeneratorIsolateTestRandomBitCorrelations6Test {
    pub unsafe fn test_body(this: *mut Self) { random_bit_correlation(6); }
}

pub static RANDOM_NUMBER_GENERATOR_ISOLATE_TEST_RANDOM_BIT_CORRELATIONS6_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_random_number_generator_isolate_test_random_bit_correlations6_test_test_info() {
    *RANDOM_NUMBER_GENERATOR_ISOLATE_TEST_RANDOM_BIT_CORRELATIONS6_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrRandomNumberGeneratorIsolateTestRandomBitCorrelations6Test);
        <basic_string<i8>>::construct_with_s(
            t.p(),
            c"RandomNumberGeneratorIsolateTest".as_ptr(),
            rt::zeroed!(allocator<i8>),
        );
        make_and_register_test_info(
            t.live(),
            c"RandomBitCorrelations6".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/base/utils/random-number-generator-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    379,
                );
                t_2.live()
            },
            get_type_id_test_with_platform_with_default_platform_mixin(),
            SuiteApiResolver::<WithDefaultPlatformMixinVtable<Test>>::get_set_up_case_or_suite(
                c"../../test/unittests/base/utils/random-number-generator-unittest.cc".as_ptr(),
                379,
            ),
            SuiteApiResolver::<WithDefaultPlatformMixinVtable<Test>>::get_tear_down_case_or_suite(
                c"../../test/unittests/base/utils/random-number-generator-unittest.cc".as_ptr(),
                379,
            ),
            UniquePtrRandomNumberGeneratorIsolateTestRandomBitCorrelations6Test::release({
                *t_4.p() = make_unique::<
                    TestFactoryImplVtable<RandomNumberGeneratorIsolateTestRandomBitCorrelations6Test>,
                >(TestFactoryImplVtable::<
                    RandomNumberGeneratorIsolateTestRandomBitCorrelations6Test,
                >::new_random_number_generator_isolate_test_random_bit_correlations6_test(
                ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RandomNumberGeneratorIsolateTestRandomBitCorrelations6Test {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithDefaultPlatformMixinVtable::<Test>::construct(this as *mut WithDefaultPlatformMixinVtable<Test>);
        (*this).base.base.vptr =
            &raw const RANDOM_NUMBER_GENERATOR_ISOLATE_TEST_RANDOM_BIT_CORRELATIONS6_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithDefaultPlatformMixinVtable::<Test>::destroy(this as *mut WithDefaultPlatformMixinVtable<Test>);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RandomNumberGeneratorIsolateTestRandomBitCorrelations6TestVtable {
    pub destroy: unsafe fn(*mut RandomNumberGeneratorIsolateTestRandomBitCorrelations6Test),
    pub delete: unsafe fn(*mut RandomNumberGeneratorIsolateTestRandomBitCorrelations6Test),
    pub set_up: unsafe fn(*mut RandomNumberGeneratorIsolateTestRandomBitCorrelations6Test),
    pub tear_down: unsafe fn(*mut RandomNumberGeneratorIsolateTestRandomBitCorrelations6Test),
    pub test_body: unsafe fn(*mut RandomNumberGeneratorIsolateTestRandomBitCorrelations6Test),
    pub setup: unsafe fn(
        *mut RandomNumberGeneratorIsolateTestRandomBitCorrelations6Test,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RANDOM_NUMBER_GENERATOR_ISOLATE_TEST_RANDOM_BIT_CORRELATIONS6_TEST_VTABLE: rt::Const<(
    rt::VTable<RandomNumberGeneratorIsolateTestRandomBitCorrelations6TestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RandomNumberGeneratorIsolateTestRandomBitCorrelations6TestVtable {
        destroy: RandomNumberGeneratorIsolateTestRandomBitCorrelations6Test::destroy,
        delete: |p0| unsafe {
            RandomNumberGeneratorIsolateTestRandomBitCorrelations6Test::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RandomNumberGeneratorIsolateTestRandomBitCorrelations6Test::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RandomNumberGeneratorIsolateTestRandomBitCorrelations7Test {
    pub base: WithDefaultPlatformMixinVtable<Test>,
}

impl RandomNumberGeneratorIsolateTestRandomBitCorrelations7Test {
    pub unsafe fn test_body(this: *mut Self) { random_bit_correlation(7); }
}

pub static RANDOM_NUMBER_GENERATOR_ISOLATE_TEST_RANDOM_BIT_CORRELATIONS7_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_random_number_generator_isolate_test_random_bit_correlations7_test_test_info() {
    *RANDOM_NUMBER_GENERATOR_ISOLATE_TEST_RANDOM_BIT_CORRELATIONS7_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrRandomNumberGeneratorIsolateTestRandomBitCorrelations7Test);
        <basic_string<i8>>::construct_with_s(
            t.p(),
            c"RandomNumberGeneratorIsolateTest".as_ptr(),
            rt::zeroed!(allocator<i8>),
        );
        make_and_register_test_info(
            t.live(),
            c"RandomBitCorrelations7".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/base/utils/random-number-generator-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    380,
                );
                t_2.live()
            },
            get_type_id_test_with_platform_with_default_platform_mixin(),
            SuiteApiResolver::<WithDefaultPlatformMixinVtable<Test>>::get_set_up_case_or_suite(
                c"../../test/unittests/base/utils/random-number-generator-unittest.cc".as_ptr(),
                380,
            ),
            SuiteApiResolver::<WithDefaultPlatformMixinVtable<Test>>::get_tear_down_case_or_suite(
                c"../../test/unittests/base/utils/random-number-generator-unittest.cc".as_ptr(),
                380,
            ),
            UniquePtrRandomNumberGeneratorIsolateTestRandomBitCorrelations7Test::release({
                *t_4.p() = make_unique::<
                    TestFactoryImplVtable<RandomNumberGeneratorIsolateTestRandomBitCorrelations7Test>,
                >(TestFactoryImplVtable::<
                    RandomNumberGeneratorIsolateTestRandomBitCorrelations7Test,
                >::new_random_number_generator_isolate_test_random_bit_correlations7_test(
                ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RandomNumberGeneratorIsolateTestRandomBitCorrelations7Test {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithDefaultPlatformMixinVtable::<Test>::construct(this as *mut WithDefaultPlatformMixinVtable<Test>);
        (*this).base.base.vptr =
            &raw const RANDOM_NUMBER_GENERATOR_ISOLATE_TEST_RANDOM_BIT_CORRELATIONS7_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithDefaultPlatformMixinVtable::<Test>::destroy(this as *mut WithDefaultPlatformMixinVtable<Test>);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RandomNumberGeneratorIsolateTestRandomBitCorrelations7TestVtable {
    pub destroy: unsafe fn(*mut RandomNumberGeneratorIsolateTestRandomBitCorrelations7Test),
    pub delete: unsafe fn(*mut RandomNumberGeneratorIsolateTestRandomBitCorrelations7Test),
    pub set_up: unsafe fn(*mut RandomNumberGeneratorIsolateTestRandomBitCorrelations7Test),
    pub tear_down: unsafe fn(*mut RandomNumberGeneratorIsolateTestRandomBitCorrelations7Test),
    pub test_body: unsafe fn(*mut RandomNumberGeneratorIsolateTestRandomBitCorrelations7Test),
    pub setup: unsafe fn(
        *mut RandomNumberGeneratorIsolateTestRandomBitCorrelations7Test,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RANDOM_NUMBER_GENERATOR_ISOLATE_TEST_RANDOM_BIT_CORRELATIONS7_TEST_VTABLE: rt::Const<(
    rt::VTable<RandomNumberGeneratorIsolateTestRandomBitCorrelations7TestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RandomNumberGeneratorIsolateTestRandomBitCorrelations7TestVtable {
        destroy: RandomNumberGeneratorIsolateTestRandomBitCorrelations7Test::destroy,
        delete: |p0| unsafe {
            RandomNumberGeneratorIsolateTestRandomBitCorrelations7Test::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RandomNumberGeneratorIsolateTestRandomBitCorrelations7Test::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RandomNumberGeneratorIsolateTestRandomBitCorrelations8Test {
    pub base: WithDefaultPlatformMixinVtable<Test>,
}

impl RandomNumberGeneratorIsolateTestRandomBitCorrelations8Test {
    pub unsafe fn test_body(this: *mut Self) { random_bit_correlation(8); }
}

pub static RANDOM_NUMBER_GENERATOR_ISOLATE_TEST_RANDOM_BIT_CORRELATIONS8_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_random_number_generator_isolate_test_random_bit_correlations8_test_test_info() {
    *RANDOM_NUMBER_GENERATOR_ISOLATE_TEST_RANDOM_BIT_CORRELATIONS8_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrRandomNumberGeneratorIsolateTestRandomBitCorrelations8Test);
        <basic_string<i8>>::construct_with_s(
            t.p(),
            c"RandomNumberGeneratorIsolateTest".as_ptr(),
            rt::zeroed!(allocator<i8>),
        );
        make_and_register_test_info(
            t.live(),
            c"RandomBitCorrelations8".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/base/utils/random-number-generator-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    381,
                );
                t_2.live()
            },
            get_type_id_test_with_platform_with_default_platform_mixin(),
            SuiteApiResolver::<WithDefaultPlatformMixinVtable<Test>>::get_set_up_case_or_suite(
                c"../../test/unittests/base/utils/random-number-generator-unittest.cc".as_ptr(),
                381,
            ),
            SuiteApiResolver::<WithDefaultPlatformMixinVtable<Test>>::get_tear_down_case_or_suite(
                c"../../test/unittests/base/utils/random-number-generator-unittest.cc".as_ptr(),
                381,
            ),
            UniquePtrRandomNumberGeneratorIsolateTestRandomBitCorrelations8Test::release({
                *t_4.p() = make_unique::<
                    TestFactoryImplVtable<RandomNumberGeneratorIsolateTestRandomBitCorrelations8Test>,
                >(TestFactoryImplVtable::<
                    RandomNumberGeneratorIsolateTestRandomBitCorrelations8Test,
                >::new_random_number_generator_isolate_test_random_bit_correlations8_test(
                ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RandomNumberGeneratorIsolateTestRandomBitCorrelations8Test {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithDefaultPlatformMixinVtable::<Test>::construct(this as *mut WithDefaultPlatformMixinVtable<Test>);
        (*this).base.base.vptr =
            &raw const RANDOM_NUMBER_GENERATOR_ISOLATE_TEST_RANDOM_BIT_CORRELATIONS8_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithDefaultPlatformMixinVtable::<Test>::destroy(this as *mut WithDefaultPlatformMixinVtable<Test>);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RandomNumberGeneratorIsolateTestRandomBitCorrelations8TestVtable {
    pub destroy: unsafe fn(*mut RandomNumberGeneratorIsolateTestRandomBitCorrelations8Test),
    pub delete: unsafe fn(*mut RandomNumberGeneratorIsolateTestRandomBitCorrelations8Test),
    pub set_up: unsafe fn(*mut RandomNumberGeneratorIsolateTestRandomBitCorrelations8Test),
    pub tear_down: unsafe fn(*mut RandomNumberGeneratorIsolateTestRandomBitCorrelations8Test),
    pub test_body: unsafe fn(*mut RandomNumberGeneratorIsolateTestRandomBitCorrelations8Test),
    pub setup: unsafe fn(
        *mut RandomNumberGeneratorIsolateTestRandomBitCorrelations8Test,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RANDOM_NUMBER_GENERATOR_ISOLATE_TEST_RANDOM_BIT_CORRELATIONS8_TEST_VTABLE: rt::Const<(
    rt::VTable<RandomNumberGeneratorIsolateTestRandomBitCorrelations8TestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RandomNumberGeneratorIsolateTestRandomBitCorrelations8TestVtable {
        destroy: RandomNumberGeneratorIsolateTestRandomBitCorrelations8Test::destroy,
        delete: |p0| unsafe {
            RandomNumberGeneratorIsolateTestRandomBitCorrelations8Test::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RandomNumberGeneratorIsolateTestRandomBitCorrelations8Test::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RandomNumberGeneratorIsolateTestRandomBitCorrelations9Test {
    pub base: WithDefaultPlatformMixinVtable<Test>,
}

impl RandomNumberGeneratorIsolateTestRandomBitCorrelations9Test {
    pub unsafe fn test_body(this: *mut Self) { random_bit_correlation(9); }
}

pub static RANDOM_NUMBER_GENERATOR_ISOLATE_TEST_RANDOM_BIT_CORRELATIONS9_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_random_number_generator_isolate_test_random_bit_correlations9_test_test_info() {
    *RANDOM_NUMBER_GENERATOR_ISOLATE_TEST_RANDOM_BIT_CORRELATIONS9_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrRandomNumberGeneratorIsolateTestRandomBitCorrelations9Test);
        <basic_string<i8>>::construct_with_s(
            t.p(),
            c"RandomNumberGeneratorIsolateTest".as_ptr(),
            rt::zeroed!(allocator<i8>),
        );
        make_and_register_test_info(
            t.live(),
            c"RandomBitCorrelations9".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/base/utils/random-number-generator-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    382,
                );
                t_2.live()
            },
            get_type_id_test_with_platform_with_default_platform_mixin(),
            SuiteApiResolver::<WithDefaultPlatformMixinVtable<Test>>::get_set_up_case_or_suite(
                c"../../test/unittests/base/utils/random-number-generator-unittest.cc".as_ptr(),
                382,
            ),
            SuiteApiResolver::<WithDefaultPlatformMixinVtable<Test>>::get_tear_down_case_or_suite(
                c"../../test/unittests/base/utils/random-number-generator-unittest.cc".as_ptr(),
                382,
            ),
            UniquePtrRandomNumberGeneratorIsolateTestRandomBitCorrelations9Test::release({
                *t_4.p() = make_unique::<
                    TestFactoryImplVtable<RandomNumberGeneratorIsolateTestRandomBitCorrelations9Test>,
                >(TestFactoryImplVtable::<
                    RandomNumberGeneratorIsolateTestRandomBitCorrelations9Test,
                >::new_random_number_generator_isolate_test_random_bit_correlations9_test(
                ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RandomNumberGeneratorIsolateTestRandomBitCorrelations9Test {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithDefaultPlatformMixinVtable::<Test>::construct(this as *mut WithDefaultPlatformMixinVtable<Test>);
        (*this).base.base.vptr =
            &raw const RANDOM_NUMBER_GENERATOR_ISOLATE_TEST_RANDOM_BIT_CORRELATIONS9_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithDefaultPlatformMixinVtable::<Test>::destroy(this as *mut WithDefaultPlatformMixinVtable<Test>);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RandomNumberGeneratorIsolateTestRandomBitCorrelations9TestVtable {
    pub destroy: unsafe fn(*mut RandomNumberGeneratorIsolateTestRandomBitCorrelations9Test),
    pub delete: unsafe fn(*mut RandomNumberGeneratorIsolateTestRandomBitCorrelations9Test),
    pub set_up: unsafe fn(*mut RandomNumberGeneratorIsolateTestRandomBitCorrelations9Test),
    pub tear_down: unsafe fn(*mut RandomNumberGeneratorIsolateTestRandomBitCorrelations9Test),
    pub test_body: unsafe fn(*mut RandomNumberGeneratorIsolateTestRandomBitCorrelations9Test),
    pub setup: unsafe fn(
        *mut RandomNumberGeneratorIsolateTestRandomBitCorrelations9Test,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RANDOM_NUMBER_GENERATOR_ISOLATE_TEST_RANDOM_BIT_CORRELATIONS9_TEST_VTABLE: rt::Const<(
    rt::VTable<RandomNumberGeneratorIsolateTestRandomBitCorrelations9TestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RandomNumberGeneratorIsolateTestRandomBitCorrelations9TestVtable {
        destroy: RandomNumberGeneratorIsolateTestRandomBitCorrelations9Test::destroy,
        delete: |p0| unsafe {
            RandomNumberGeneratorIsolateTestRandomBitCorrelations9Test::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RandomNumberGeneratorIsolateTestRandomBitCorrelations9Test::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RandomNumberGeneratorIsolateTestRandomBitCorrelations10Test {
    pub base: WithDefaultPlatformMixinVtable<Test>,
}

impl RandomNumberGeneratorIsolateTestRandomBitCorrelations10Test {
    pub unsafe fn test_body(this: *mut Self) { random_bit_correlation(10); }
}

pub static RANDOM_NUMBER_GENERATOR_ISOLATE_TEST_RANDOM_BIT_CORRELATIONS10_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_random_number_generator_isolate_test_random_bit_correlations10_test_test_info() {
    *RANDOM_NUMBER_GENERATOR_ISOLATE_TEST_RANDOM_BIT_CORRELATIONS10_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrRandomNumberGeneratorIsolateTestRandomBitCorrelations10Test);
        <basic_string<i8>>::construct_with_s(
            t.p(),
            c"RandomNumberGeneratorIsolateTest".as_ptr(),
            rt::zeroed!(allocator<i8>),
        );
        make_and_register_test_info(
            t.live(),
            c"RandomBitCorrelations10".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/base/utils/random-number-generator-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    383,
                );
                t_2.live()
            },
            get_type_id_test_with_platform_with_default_platform_mixin(),
            SuiteApiResolver::<WithDefaultPlatformMixinVtable<Test>>::get_set_up_case_or_suite(
                c"../../test/unittests/base/utils/random-number-generator-unittest.cc".as_ptr(),
                383,
            ),
            SuiteApiResolver::<WithDefaultPlatformMixinVtable<Test>>::get_tear_down_case_or_suite(
                c"../../test/unittests/base/utils/random-number-generator-unittest.cc".as_ptr(),
                383,
            ),
            UniquePtrRandomNumberGeneratorIsolateTestRandomBitCorrelations10Test::release({
                *t_4.p() = make_unique::<
                    TestFactoryImplVtable<RandomNumberGeneratorIsolateTestRandomBitCorrelations10Test>,
                >(TestFactoryImplVtable::<
                    RandomNumberGeneratorIsolateTestRandomBitCorrelations10Test,
                >::new_random_number_generator_isolate_test_random_bit_correlations10_test(
                ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RandomNumberGeneratorIsolateTestRandomBitCorrelations10Test {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithDefaultPlatformMixinVtable::<Test>::construct(this as *mut WithDefaultPlatformMixinVtable<Test>);
        (*this).base.base.vptr =
            &raw const RANDOM_NUMBER_GENERATOR_ISOLATE_TEST_RANDOM_BIT_CORRELATIONS10_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithDefaultPlatformMixinVtable::<Test>::destroy(this as *mut WithDefaultPlatformMixinVtable<Test>);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RandomNumberGeneratorIsolateTestRandomBitCorrelations10TestVtable {
    pub destroy: unsafe fn(*mut RandomNumberGeneratorIsolateTestRandomBitCorrelations10Test),
    pub delete: unsafe fn(*mut RandomNumberGeneratorIsolateTestRandomBitCorrelations10Test),
    pub set_up: unsafe fn(*mut RandomNumberGeneratorIsolateTestRandomBitCorrelations10Test),
    pub tear_down: unsafe fn(*mut RandomNumberGeneratorIsolateTestRandomBitCorrelations10Test),
    pub test_body: unsafe fn(*mut RandomNumberGeneratorIsolateTestRandomBitCorrelations10Test),
    pub setup: unsafe fn(
        *mut RandomNumberGeneratorIsolateTestRandomBitCorrelations10Test,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RANDOM_NUMBER_GENERATOR_ISOLATE_TEST_RANDOM_BIT_CORRELATIONS10_TEST_VTABLE: rt::Const<(
    rt::VTable<RandomNumberGeneratorIsolateTestRandomBitCorrelations10TestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RandomNumberGeneratorIsolateTestRandomBitCorrelations10TestVtable {
        destroy: RandomNumberGeneratorIsolateTestRandomBitCorrelations10Test::destroy,
        delete: |p0| unsafe {
            RandomNumberGeneratorIsolateTestRandomBitCorrelations10Test::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RandomNumberGeneratorIsolateTestRandomBitCorrelations10Test::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RandomNumberGeneratorIsolateTestRandomBitCorrelations11Test {
    pub base: WithDefaultPlatformMixinVtable<Test>,
}

impl RandomNumberGeneratorIsolateTestRandomBitCorrelations11Test {
    pub unsafe fn test_body(this: *mut Self) { random_bit_correlation(11); }
}

pub static RANDOM_NUMBER_GENERATOR_ISOLATE_TEST_RANDOM_BIT_CORRELATIONS11_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_random_number_generator_isolate_test_random_bit_correlations11_test_test_info() {
    *RANDOM_NUMBER_GENERATOR_ISOLATE_TEST_RANDOM_BIT_CORRELATIONS11_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrRandomNumberGeneratorIsolateTestRandomBitCorrelations11Test);
        <basic_string<i8>>::construct_with_s(
            t.p(),
            c"RandomNumberGeneratorIsolateTest".as_ptr(),
            rt::zeroed!(allocator<i8>),
        );
        make_and_register_test_info(
            t.live(),
            c"RandomBitCorrelations11".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/base/utils/random-number-generator-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    384,
                );
                t_2.live()
            },
            get_type_id_test_with_platform_with_default_platform_mixin(),
            SuiteApiResolver::<WithDefaultPlatformMixinVtable<Test>>::get_set_up_case_or_suite(
                c"../../test/unittests/base/utils/random-number-generator-unittest.cc".as_ptr(),
                384,
            ),
            SuiteApiResolver::<WithDefaultPlatformMixinVtable<Test>>::get_tear_down_case_or_suite(
                c"../../test/unittests/base/utils/random-number-generator-unittest.cc".as_ptr(),
                384,
            ),
            UniquePtrRandomNumberGeneratorIsolateTestRandomBitCorrelations11Test::release({
                *t_4.p() = make_unique::<
                    TestFactoryImplVtable<RandomNumberGeneratorIsolateTestRandomBitCorrelations11Test>,
                >(TestFactoryImplVtable::<
                    RandomNumberGeneratorIsolateTestRandomBitCorrelations11Test,
                >::new_random_number_generator_isolate_test_random_bit_correlations11_test(
                ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RandomNumberGeneratorIsolateTestRandomBitCorrelations11Test {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithDefaultPlatformMixinVtable::<Test>::construct(this as *mut WithDefaultPlatformMixinVtable<Test>);
        (*this).base.base.vptr =
            &raw const RANDOM_NUMBER_GENERATOR_ISOLATE_TEST_RANDOM_BIT_CORRELATIONS11_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithDefaultPlatformMixinVtable::<Test>::destroy(this as *mut WithDefaultPlatformMixinVtable<Test>);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RandomNumberGeneratorIsolateTestRandomBitCorrelations11TestVtable {
    pub destroy: unsafe fn(*mut RandomNumberGeneratorIsolateTestRandomBitCorrelations11Test),
    pub delete: unsafe fn(*mut RandomNumberGeneratorIsolateTestRandomBitCorrelations11Test),
    pub set_up: unsafe fn(*mut RandomNumberGeneratorIsolateTestRandomBitCorrelations11Test),
    pub tear_down: unsafe fn(*mut RandomNumberGeneratorIsolateTestRandomBitCorrelations11Test),
    pub test_body: unsafe fn(*mut RandomNumberGeneratorIsolateTestRandomBitCorrelations11Test),
    pub setup: unsafe fn(
        *mut RandomNumberGeneratorIsolateTestRandomBitCorrelations11Test,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RANDOM_NUMBER_GENERATOR_ISOLATE_TEST_RANDOM_BIT_CORRELATIONS11_TEST_VTABLE: rt::Const<(
    rt::VTable<RandomNumberGeneratorIsolateTestRandomBitCorrelations11TestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RandomNumberGeneratorIsolateTestRandomBitCorrelations11TestVtable {
        destroy: RandomNumberGeneratorIsolateTestRandomBitCorrelations11Test::destroy,
        delete: |p0| unsafe {
            RandomNumberGeneratorIsolateTestRandomBitCorrelations11Test::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RandomNumberGeneratorIsolateTestRandomBitCorrelations11Test::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RandomNumberGeneratorIsolateTestRandomBitCorrelations12Test {
    pub base: WithDefaultPlatformMixinVtable<Test>,
}

impl RandomNumberGeneratorIsolateTestRandomBitCorrelations12Test {
    pub unsafe fn test_body(this: *mut Self) { random_bit_correlation(12); }
}

pub static RANDOM_NUMBER_GENERATOR_ISOLATE_TEST_RANDOM_BIT_CORRELATIONS12_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_random_number_generator_isolate_test_random_bit_correlations12_test_test_info() {
    *RANDOM_NUMBER_GENERATOR_ISOLATE_TEST_RANDOM_BIT_CORRELATIONS12_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrRandomNumberGeneratorIsolateTestRandomBitCorrelations12Test);
        <basic_string<i8>>::construct_with_s(
            t.p(),
            c"RandomNumberGeneratorIsolateTest".as_ptr(),
            rt::zeroed!(allocator<i8>),
        );
        make_and_register_test_info(
            t.live(),
            c"RandomBitCorrelations12".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/base/utils/random-number-generator-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    385,
                );
                t_2.live()
            },
            get_type_id_test_with_platform_with_default_platform_mixin(),
            SuiteApiResolver::<WithDefaultPlatformMixinVtable<Test>>::get_set_up_case_or_suite(
                c"../../test/unittests/base/utils/random-number-generator-unittest.cc".as_ptr(),
                385,
            ),
            SuiteApiResolver::<WithDefaultPlatformMixinVtable<Test>>::get_tear_down_case_or_suite(
                c"../../test/unittests/base/utils/random-number-generator-unittest.cc".as_ptr(),
                385,
            ),
            UniquePtrRandomNumberGeneratorIsolateTestRandomBitCorrelations12Test::release({
                *t_4.p() = make_unique::<
                    TestFactoryImplVtable<RandomNumberGeneratorIsolateTestRandomBitCorrelations12Test>,
                >(TestFactoryImplVtable::<
                    RandomNumberGeneratorIsolateTestRandomBitCorrelations12Test,
                >::new_random_number_generator_isolate_test_random_bit_correlations12_test(
                ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RandomNumberGeneratorIsolateTestRandomBitCorrelations12Test {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithDefaultPlatformMixinVtable::<Test>::construct(this as *mut WithDefaultPlatformMixinVtable<Test>);
        (*this).base.base.vptr =
            &raw const RANDOM_NUMBER_GENERATOR_ISOLATE_TEST_RANDOM_BIT_CORRELATIONS12_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithDefaultPlatformMixinVtable::<Test>::destroy(this as *mut WithDefaultPlatformMixinVtable<Test>);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RandomNumberGeneratorIsolateTestRandomBitCorrelations12TestVtable {
    pub destroy: unsafe fn(*mut RandomNumberGeneratorIsolateTestRandomBitCorrelations12Test),
    pub delete: unsafe fn(*mut RandomNumberGeneratorIsolateTestRandomBitCorrelations12Test),
    pub set_up: unsafe fn(*mut RandomNumberGeneratorIsolateTestRandomBitCorrelations12Test),
    pub tear_down: unsafe fn(*mut RandomNumberGeneratorIsolateTestRandomBitCorrelations12Test),
    pub test_body: unsafe fn(*mut RandomNumberGeneratorIsolateTestRandomBitCorrelations12Test),
    pub setup: unsafe fn(
        *mut RandomNumberGeneratorIsolateTestRandomBitCorrelations12Test,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RANDOM_NUMBER_GENERATOR_ISOLATE_TEST_RANDOM_BIT_CORRELATIONS12_TEST_VTABLE: rt::Const<(
    rt::VTable<RandomNumberGeneratorIsolateTestRandomBitCorrelations12TestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RandomNumberGeneratorIsolateTestRandomBitCorrelations12TestVtable {
        destroy: RandomNumberGeneratorIsolateTestRandomBitCorrelations12Test::destroy,
        delete: |p0| unsafe {
            RandomNumberGeneratorIsolateTestRandomBitCorrelations12Test::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RandomNumberGeneratorIsolateTestRandomBitCorrelations12Test::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RandomNumberGeneratorIsolateTestRandomBitCorrelations13Test {
    pub base: WithDefaultPlatformMixinVtable<Test>,
}

impl RandomNumberGeneratorIsolateTestRandomBitCorrelations13Test {
    pub unsafe fn test_body(this: *mut Self) { random_bit_correlation(13); }
}

pub static RANDOM_NUMBER_GENERATOR_ISOLATE_TEST_RANDOM_BIT_CORRELATIONS13_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_random_number_generator_isolate_test_random_bit_correlations13_test_test_info() {
    *RANDOM_NUMBER_GENERATOR_ISOLATE_TEST_RANDOM_BIT_CORRELATIONS13_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrRandomNumberGeneratorIsolateTestRandomBitCorrelations13Test);
        <basic_string<i8>>::construct_with_s(
            t.p(),
            c"RandomNumberGeneratorIsolateTest".as_ptr(),
            rt::zeroed!(allocator<i8>),
        );
        make_and_register_test_info(
            t.live(),
            c"RandomBitCorrelations13".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/base/utils/random-number-generator-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    386,
                );
                t_2.live()
            },
            get_type_id_test_with_platform_with_default_platform_mixin(),
            SuiteApiResolver::<WithDefaultPlatformMixinVtable<Test>>::get_set_up_case_or_suite(
                c"../../test/unittests/base/utils/random-number-generator-unittest.cc".as_ptr(),
                386,
            ),
            SuiteApiResolver::<WithDefaultPlatformMixinVtable<Test>>::get_tear_down_case_or_suite(
                c"../../test/unittests/base/utils/random-number-generator-unittest.cc".as_ptr(),
                386,
            ),
            UniquePtrRandomNumberGeneratorIsolateTestRandomBitCorrelations13Test::release({
                *t_4.p() = make_unique::<
                    TestFactoryImplVtable<RandomNumberGeneratorIsolateTestRandomBitCorrelations13Test>,
                >(TestFactoryImplVtable::<
                    RandomNumberGeneratorIsolateTestRandomBitCorrelations13Test,
                >::new_random_number_generator_isolate_test_random_bit_correlations13_test(
                ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RandomNumberGeneratorIsolateTestRandomBitCorrelations13Test {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithDefaultPlatformMixinVtable::<Test>::construct(this as *mut WithDefaultPlatformMixinVtable<Test>);
        (*this).base.base.vptr =
            &raw const RANDOM_NUMBER_GENERATOR_ISOLATE_TEST_RANDOM_BIT_CORRELATIONS13_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithDefaultPlatformMixinVtable::<Test>::destroy(this as *mut WithDefaultPlatformMixinVtable<Test>);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RandomNumberGeneratorIsolateTestRandomBitCorrelations13TestVtable {
    pub destroy: unsafe fn(*mut RandomNumberGeneratorIsolateTestRandomBitCorrelations13Test),
    pub delete: unsafe fn(*mut RandomNumberGeneratorIsolateTestRandomBitCorrelations13Test),
    pub set_up: unsafe fn(*mut RandomNumberGeneratorIsolateTestRandomBitCorrelations13Test),
    pub tear_down: unsafe fn(*mut RandomNumberGeneratorIsolateTestRandomBitCorrelations13Test),
    pub test_body: unsafe fn(*mut RandomNumberGeneratorIsolateTestRandomBitCorrelations13Test),
    pub setup: unsafe fn(
        *mut RandomNumberGeneratorIsolateTestRandomBitCorrelations13Test,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RANDOM_NUMBER_GENERATOR_ISOLATE_TEST_RANDOM_BIT_CORRELATIONS13_TEST_VTABLE: rt::Const<(
    rt::VTable<RandomNumberGeneratorIsolateTestRandomBitCorrelations13TestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RandomNumberGeneratorIsolateTestRandomBitCorrelations13TestVtable {
        destroy: RandomNumberGeneratorIsolateTestRandomBitCorrelations13Test::destroy,
        delete: |p0| unsafe {
            RandomNumberGeneratorIsolateTestRandomBitCorrelations13Test::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RandomNumberGeneratorIsolateTestRandomBitCorrelations13Test::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RandomNumberGeneratorIsolateTestRandomBitCorrelations14Test {
    pub base: WithDefaultPlatformMixinVtable<Test>,
}

impl RandomNumberGeneratorIsolateTestRandomBitCorrelations14Test {
    pub unsafe fn test_body(this: *mut Self) { random_bit_correlation(14); }
}

pub static RANDOM_NUMBER_GENERATOR_ISOLATE_TEST_RANDOM_BIT_CORRELATIONS14_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_random_number_generator_isolate_test_random_bit_correlations14_test_test_info() {
    *RANDOM_NUMBER_GENERATOR_ISOLATE_TEST_RANDOM_BIT_CORRELATIONS14_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrRandomNumberGeneratorIsolateTestRandomBitCorrelations14Test);
        <basic_string<i8>>::construct_with_s(
            t.p(),
            c"RandomNumberGeneratorIsolateTest".as_ptr(),
            rt::zeroed!(allocator<i8>),
        );
        make_and_register_test_info(
            t.live(),
            c"RandomBitCorrelations14".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/base/utils/random-number-generator-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    387,
                );
                t_2.live()
            },
            get_type_id_test_with_platform_with_default_platform_mixin(),
            SuiteApiResolver::<WithDefaultPlatformMixinVtable<Test>>::get_set_up_case_or_suite(
                c"../../test/unittests/base/utils/random-number-generator-unittest.cc".as_ptr(),
                387,
            ),
            SuiteApiResolver::<WithDefaultPlatformMixinVtable<Test>>::get_tear_down_case_or_suite(
                c"../../test/unittests/base/utils/random-number-generator-unittest.cc".as_ptr(),
                387,
            ),
            UniquePtrRandomNumberGeneratorIsolateTestRandomBitCorrelations14Test::release({
                *t_4.p() = make_unique::<
                    TestFactoryImplVtable<RandomNumberGeneratorIsolateTestRandomBitCorrelations14Test>,
                >(TestFactoryImplVtable::<
                    RandomNumberGeneratorIsolateTestRandomBitCorrelations14Test,
                >::new_random_number_generator_isolate_test_random_bit_correlations14_test(
                ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RandomNumberGeneratorIsolateTestRandomBitCorrelations14Test {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithDefaultPlatformMixinVtable::<Test>::construct(this as *mut WithDefaultPlatformMixinVtable<Test>);
        (*this).base.base.vptr =
            &raw const RANDOM_NUMBER_GENERATOR_ISOLATE_TEST_RANDOM_BIT_CORRELATIONS14_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithDefaultPlatformMixinVtable::<Test>::destroy(this as *mut WithDefaultPlatformMixinVtable<Test>);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RandomNumberGeneratorIsolateTestRandomBitCorrelations14TestVtable {
    pub destroy: unsafe fn(*mut RandomNumberGeneratorIsolateTestRandomBitCorrelations14Test),
    pub delete: unsafe fn(*mut RandomNumberGeneratorIsolateTestRandomBitCorrelations14Test),
    pub set_up: unsafe fn(*mut RandomNumberGeneratorIsolateTestRandomBitCorrelations14Test),
    pub tear_down: unsafe fn(*mut RandomNumberGeneratorIsolateTestRandomBitCorrelations14Test),
    pub test_body: unsafe fn(*mut RandomNumberGeneratorIsolateTestRandomBitCorrelations14Test),
    pub setup: unsafe fn(
        *mut RandomNumberGeneratorIsolateTestRandomBitCorrelations14Test,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RANDOM_NUMBER_GENERATOR_ISOLATE_TEST_RANDOM_BIT_CORRELATIONS14_TEST_VTABLE: rt::Const<(
    rt::VTable<RandomNumberGeneratorIsolateTestRandomBitCorrelations14TestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RandomNumberGeneratorIsolateTestRandomBitCorrelations14TestVtable {
        destroy: RandomNumberGeneratorIsolateTestRandomBitCorrelations14Test::destroy,
        delete: |p0| unsafe {
            RandomNumberGeneratorIsolateTestRandomBitCorrelations14Test::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RandomNumberGeneratorIsolateTestRandomBitCorrelations14Test::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RandomNumberGeneratorIsolateTestRandomBitCorrelations15Test {
    pub base: WithDefaultPlatformMixinVtable<Test>,
}

impl RandomNumberGeneratorIsolateTestRandomBitCorrelations15Test {
    pub unsafe fn test_body(this: *mut Self) { random_bit_correlation(15); }
}

pub static RANDOM_NUMBER_GENERATOR_ISOLATE_TEST_RANDOM_BIT_CORRELATIONS15_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_random_number_generator_isolate_test_random_bit_correlations15_test_test_info() {
    *RANDOM_NUMBER_GENERATOR_ISOLATE_TEST_RANDOM_BIT_CORRELATIONS15_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrRandomNumberGeneratorIsolateTestRandomBitCorrelations15Test);
        <basic_string<i8>>::construct_with_s(
            t.p(),
            c"RandomNumberGeneratorIsolateTest".as_ptr(),
            rt::zeroed!(allocator<i8>),
        );
        make_and_register_test_info(
            t.live(),
            c"RandomBitCorrelations15".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/base/utils/random-number-generator-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    388,
                );
                t_2.live()
            },
            get_type_id_test_with_platform_with_default_platform_mixin(),
            SuiteApiResolver::<WithDefaultPlatformMixinVtable<Test>>::get_set_up_case_or_suite(
                c"../../test/unittests/base/utils/random-number-generator-unittest.cc".as_ptr(),
                388,
            ),
            SuiteApiResolver::<WithDefaultPlatformMixinVtable<Test>>::get_tear_down_case_or_suite(
                c"../../test/unittests/base/utils/random-number-generator-unittest.cc".as_ptr(),
                388,
            ),
            UniquePtrRandomNumberGeneratorIsolateTestRandomBitCorrelations15Test::release({
                *t_4.p() = make_unique::<
                    TestFactoryImplVtable<RandomNumberGeneratorIsolateTestRandomBitCorrelations15Test>,
                >(TestFactoryImplVtable::<
                    RandomNumberGeneratorIsolateTestRandomBitCorrelations15Test,
                >::new_random_number_generator_isolate_test_random_bit_correlations15_test(
                ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RandomNumberGeneratorIsolateTestRandomBitCorrelations15Test {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithDefaultPlatformMixinVtable::<Test>::construct(this as *mut WithDefaultPlatformMixinVtable<Test>);
        (*this).base.base.vptr =
            &raw const RANDOM_NUMBER_GENERATOR_ISOLATE_TEST_RANDOM_BIT_CORRELATIONS15_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithDefaultPlatformMixinVtable::<Test>::destroy(this as *mut WithDefaultPlatformMixinVtable<Test>);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RandomNumberGeneratorIsolateTestRandomBitCorrelations15TestVtable {
    pub destroy: unsafe fn(*mut RandomNumberGeneratorIsolateTestRandomBitCorrelations15Test),
    pub delete: unsafe fn(*mut RandomNumberGeneratorIsolateTestRandomBitCorrelations15Test),
    pub set_up: unsafe fn(*mut RandomNumberGeneratorIsolateTestRandomBitCorrelations15Test),
    pub tear_down: unsafe fn(*mut RandomNumberGeneratorIsolateTestRandomBitCorrelations15Test),
    pub test_body: unsafe fn(*mut RandomNumberGeneratorIsolateTestRandomBitCorrelations15Test),
    pub setup: unsafe fn(
        *mut RandomNumberGeneratorIsolateTestRandomBitCorrelations15Test,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RANDOM_NUMBER_GENERATOR_ISOLATE_TEST_RANDOM_BIT_CORRELATIONS15_TEST_VTABLE: rt::Const<(
    rt::VTable<RandomNumberGeneratorIsolateTestRandomBitCorrelations15TestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RandomNumberGeneratorIsolateTestRandomBitCorrelations15TestVtable {
        destroy: RandomNumberGeneratorIsolateTestRandomBitCorrelations15Test::destroy,
        delete: |p0| unsafe {
            RandomNumberGeneratorIsolateTestRandomBitCorrelations15Test::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RandomNumberGeneratorIsolateTestRandomBitCorrelations15Test::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RandomNumberGeneratorIsolateTestRandomBitCorrelations16Test {
    pub base: WithDefaultPlatformMixinVtable<Test>,
}

impl RandomNumberGeneratorIsolateTestRandomBitCorrelations16Test {
    pub unsafe fn test_body(this: *mut Self) { random_bit_correlation(16); }
}

pub static RANDOM_NUMBER_GENERATOR_ISOLATE_TEST_RANDOM_BIT_CORRELATIONS16_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_random_number_generator_isolate_test_random_bit_correlations16_test_test_info() {
    *RANDOM_NUMBER_GENERATOR_ISOLATE_TEST_RANDOM_BIT_CORRELATIONS16_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrRandomNumberGeneratorIsolateTestRandomBitCorrelations16Test);
        <basic_string<i8>>::construct_with_s(
            t.p(),
            c"RandomNumberGeneratorIsolateTest".as_ptr(),
            rt::zeroed!(allocator<i8>),
        );
        make_and_register_test_info(
            t.live(),
            c"RandomBitCorrelations16".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/base/utils/random-number-generator-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    389,
                );
                t_2.live()
            },
            get_type_id_test_with_platform_with_default_platform_mixin(),
            SuiteApiResolver::<WithDefaultPlatformMixinVtable<Test>>::get_set_up_case_or_suite(
                c"../../test/unittests/base/utils/random-number-generator-unittest.cc".as_ptr(),
                389,
            ),
            SuiteApiResolver::<WithDefaultPlatformMixinVtable<Test>>::get_tear_down_case_or_suite(
                c"../../test/unittests/base/utils/random-number-generator-unittest.cc".as_ptr(),
                389,
            ),
            UniquePtrRandomNumberGeneratorIsolateTestRandomBitCorrelations16Test::release({
                *t_4.p() = make_unique::<
                    TestFactoryImplVtable<RandomNumberGeneratorIsolateTestRandomBitCorrelations16Test>,
                >(TestFactoryImplVtable::<
                    RandomNumberGeneratorIsolateTestRandomBitCorrelations16Test,
                >::new_random_number_generator_isolate_test_random_bit_correlations16_test(
                ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RandomNumberGeneratorIsolateTestRandomBitCorrelations16Test {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithDefaultPlatformMixinVtable::<Test>::construct(this as *mut WithDefaultPlatformMixinVtable<Test>);
        (*this).base.base.vptr =
            &raw const RANDOM_NUMBER_GENERATOR_ISOLATE_TEST_RANDOM_BIT_CORRELATIONS16_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithDefaultPlatformMixinVtable::<Test>::destroy(this as *mut WithDefaultPlatformMixinVtable<Test>);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RandomNumberGeneratorIsolateTestRandomBitCorrelations16TestVtable {
    pub destroy: unsafe fn(*mut RandomNumberGeneratorIsolateTestRandomBitCorrelations16Test),
    pub delete: unsafe fn(*mut RandomNumberGeneratorIsolateTestRandomBitCorrelations16Test),
    pub set_up: unsafe fn(*mut RandomNumberGeneratorIsolateTestRandomBitCorrelations16Test),
    pub tear_down: unsafe fn(*mut RandomNumberGeneratorIsolateTestRandomBitCorrelations16Test),
    pub test_body: unsafe fn(*mut RandomNumberGeneratorIsolateTestRandomBitCorrelations16Test),
    pub setup: unsafe fn(
        *mut RandomNumberGeneratorIsolateTestRandomBitCorrelations16Test,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RANDOM_NUMBER_GENERATOR_ISOLATE_TEST_RANDOM_BIT_CORRELATIONS16_TEST_VTABLE: rt::Const<(
    rt::VTable<RandomNumberGeneratorIsolateTestRandomBitCorrelations16TestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RandomNumberGeneratorIsolateTestRandomBitCorrelations16TestVtable {
        destroy: RandomNumberGeneratorIsolateTestRandomBitCorrelations16Test::destroy,
        delete: |p0| unsafe {
            RandomNumberGeneratorIsolateTestRandomBitCorrelations16Test::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RandomNumberGeneratorIsolateTestRandomBitCorrelations16Test::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RandomNumberGeneratorIsolateTestRandomBitCorrelations17Test {
    pub base: WithDefaultPlatformMixinVtable<Test>,
}

impl RandomNumberGeneratorIsolateTestRandomBitCorrelations17Test {
    pub unsafe fn test_body(this: *mut Self) { random_bit_correlation(17); }
}

pub static RANDOM_NUMBER_GENERATOR_ISOLATE_TEST_RANDOM_BIT_CORRELATIONS17_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_random_number_generator_isolate_test_random_bit_correlations17_test_test_info() {
    *RANDOM_NUMBER_GENERATOR_ISOLATE_TEST_RANDOM_BIT_CORRELATIONS17_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrRandomNumberGeneratorIsolateTestRandomBitCorrelations17Test);
        <basic_string<i8>>::construct_with_s(
            t.p(),
            c"RandomNumberGeneratorIsolateTest".as_ptr(),
            rt::zeroed!(allocator<i8>),
        );
        make_and_register_test_info(
            t.live(),
            c"RandomBitCorrelations17".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/base/utils/random-number-generator-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    390,
                );
                t_2.live()
            },
            get_type_id_test_with_platform_with_default_platform_mixin(),
            SuiteApiResolver::<WithDefaultPlatformMixinVtable<Test>>::get_set_up_case_or_suite(
                c"../../test/unittests/base/utils/random-number-generator-unittest.cc".as_ptr(),
                390,
            ),
            SuiteApiResolver::<WithDefaultPlatformMixinVtable<Test>>::get_tear_down_case_or_suite(
                c"../../test/unittests/base/utils/random-number-generator-unittest.cc".as_ptr(),
                390,
            ),
            UniquePtrRandomNumberGeneratorIsolateTestRandomBitCorrelations17Test::release({
                *t_4.p() = make_unique::<
                    TestFactoryImplVtable<RandomNumberGeneratorIsolateTestRandomBitCorrelations17Test>,
                >(TestFactoryImplVtable::<
                    RandomNumberGeneratorIsolateTestRandomBitCorrelations17Test,
                >::new_random_number_generator_isolate_test_random_bit_correlations17_test(
                ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RandomNumberGeneratorIsolateTestRandomBitCorrelations17Test {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithDefaultPlatformMixinVtable::<Test>::construct(this as *mut WithDefaultPlatformMixinVtable<Test>);
        (*this).base.base.vptr =
            &raw const RANDOM_NUMBER_GENERATOR_ISOLATE_TEST_RANDOM_BIT_CORRELATIONS17_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithDefaultPlatformMixinVtable::<Test>::destroy(this as *mut WithDefaultPlatformMixinVtable<Test>);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RandomNumberGeneratorIsolateTestRandomBitCorrelations17TestVtable {
    pub destroy: unsafe fn(*mut RandomNumberGeneratorIsolateTestRandomBitCorrelations17Test),
    pub delete: unsafe fn(*mut RandomNumberGeneratorIsolateTestRandomBitCorrelations17Test),
    pub set_up: unsafe fn(*mut RandomNumberGeneratorIsolateTestRandomBitCorrelations17Test),
    pub tear_down: unsafe fn(*mut RandomNumberGeneratorIsolateTestRandomBitCorrelations17Test),
    pub test_body: unsafe fn(*mut RandomNumberGeneratorIsolateTestRandomBitCorrelations17Test),
    pub setup: unsafe fn(
        *mut RandomNumberGeneratorIsolateTestRandomBitCorrelations17Test,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RANDOM_NUMBER_GENERATOR_ISOLATE_TEST_RANDOM_BIT_CORRELATIONS17_TEST_VTABLE: rt::Const<(
    rt::VTable<RandomNumberGeneratorIsolateTestRandomBitCorrelations17TestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RandomNumberGeneratorIsolateTestRandomBitCorrelations17TestVtable {
        destroy: RandomNumberGeneratorIsolateTestRandomBitCorrelations17Test::destroy,
        delete: |p0| unsafe {
            RandomNumberGeneratorIsolateTestRandomBitCorrelations17Test::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RandomNumberGeneratorIsolateTestRandomBitCorrelations17Test::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RandomNumberGeneratorIsolateTestRandomBitCorrelations18Test {
    pub base: WithDefaultPlatformMixinVtable<Test>,
}

impl RandomNumberGeneratorIsolateTestRandomBitCorrelations18Test {
    pub unsafe fn test_body(this: *mut Self) { random_bit_correlation(18); }
}

pub static RANDOM_NUMBER_GENERATOR_ISOLATE_TEST_RANDOM_BIT_CORRELATIONS18_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_random_number_generator_isolate_test_random_bit_correlations18_test_test_info() {
    *RANDOM_NUMBER_GENERATOR_ISOLATE_TEST_RANDOM_BIT_CORRELATIONS18_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrRandomNumberGeneratorIsolateTestRandomBitCorrelations18Test);
        <basic_string<i8>>::construct_with_s(
            t.p(),
            c"RandomNumberGeneratorIsolateTest".as_ptr(),
            rt::zeroed!(allocator<i8>),
        );
        make_and_register_test_info(
            t.live(),
            c"RandomBitCorrelations18".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/base/utils/random-number-generator-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    391,
                );
                t_2.live()
            },
            get_type_id_test_with_platform_with_default_platform_mixin(),
            SuiteApiResolver::<WithDefaultPlatformMixinVtable<Test>>::get_set_up_case_or_suite(
                c"../../test/unittests/base/utils/random-number-generator-unittest.cc".as_ptr(),
                391,
            ),
            SuiteApiResolver::<WithDefaultPlatformMixinVtable<Test>>::get_tear_down_case_or_suite(
                c"../../test/unittests/base/utils/random-number-generator-unittest.cc".as_ptr(),
                391,
            ),
            UniquePtrRandomNumberGeneratorIsolateTestRandomBitCorrelations18Test::release({
                *t_4.p() = make_unique::<
                    TestFactoryImplVtable<RandomNumberGeneratorIsolateTestRandomBitCorrelations18Test>,
                >(TestFactoryImplVtable::<
                    RandomNumberGeneratorIsolateTestRandomBitCorrelations18Test,
                >::new_random_number_generator_isolate_test_random_bit_correlations18_test(
                ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RandomNumberGeneratorIsolateTestRandomBitCorrelations18Test {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithDefaultPlatformMixinVtable::<Test>::construct(this as *mut WithDefaultPlatformMixinVtable<Test>);
        (*this).base.base.vptr =
            &raw const RANDOM_NUMBER_GENERATOR_ISOLATE_TEST_RANDOM_BIT_CORRELATIONS18_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithDefaultPlatformMixinVtable::<Test>::destroy(this as *mut WithDefaultPlatformMixinVtable<Test>);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RandomNumberGeneratorIsolateTestRandomBitCorrelations18TestVtable {
    pub destroy: unsafe fn(*mut RandomNumberGeneratorIsolateTestRandomBitCorrelations18Test),
    pub delete: unsafe fn(*mut RandomNumberGeneratorIsolateTestRandomBitCorrelations18Test),
    pub set_up: unsafe fn(*mut RandomNumberGeneratorIsolateTestRandomBitCorrelations18Test),
    pub tear_down: unsafe fn(*mut RandomNumberGeneratorIsolateTestRandomBitCorrelations18Test),
    pub test_body: unsafe fn(*mut RandomNumberGeneratorIsolateTestRandomBitCorrelations18Test),
    pub setup: unsafe fn(
        *mut RandomNumberGeneratorIsolateTestRandomBitCorrelations18Test,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RANDOM_NUMBER_GENERATOR_ISOLATE_TEST_RANDOM_BIT_CORRELATIONS18_TEST_VTABLE: rt::Const<(
    rt::VTable<RandomNumberGeneratorIsolateTestRandomBitCorrelations18TestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RandomNumberGeneratorIsolateTestRandomBitCorrelations18TestVtable {
        destroy: RandomNumberGeneratorIsolateTestRandomBitCorrelations18Test::destroy,
        delete: |p0| unsafe {
            RandomNumberGeneratorIsolateTestRandomBitCorrelations18Test::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RandomNumberGeneratorIsolateTestRandomBitCorrelations18Test::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RandomNumberGeneratorIsolateTestRandomBitCorrelations19Test {
    pub base: WithDefaultPlatformMixinVtable<Test>,
}

impl RandomNumberGeneratorIsolateTestRandomBitCorrelations19Test {
    pub unsafe fn test_body(this: *mut Self) { random_bit_correlation(19); }
}

pub static RANDOM_NUMBER_GENERATOR_ISOLATE_TEST_RANDOM_BIT_CORRELATIONS19_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_random_number_generator_isolate_test_random_bit_correlations19_test_test_info() {
    *RANDOM_NUMBER_GENERATOR_ISOLATE_TEST_RANDOM_BIT_CORRELATIONS19_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrRandomNumberGeneratorIsolateTestRandomBitCorrelations19Test);
        <basic_string<i8>>::construct_with_s(
            t.p(),
            c"RandomNumberGeneratorIsolateTest".as_ptr(),
            rt::zeroed!(allocator<i8>),
        );
        make_and_register_test_info(
            t.live(),
            c"RandomBitCorrelations19".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/base/utils/random-number-generator-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    392,
                );
                t_2.live()
            },
            get_type_id_test_with_platform_with_default_platform_mixin(),
            SuiteApiResolver::<WithDefaultPlatformMixinVtable<Test>>::get_set_up_case_or_suite(
                c"../../test/unittests/base/utils/random-number-generator-unittest.cc".as_ptr(),
                392,
            ),
            SuiteApiResolver::<WithDefaultPlatformMixinVtable<Test>>::get_tear_down_case_or_suite(
                c"../../test/unittests/base/utils/random-number-generator-unittest.cc".as_ptr(),
                392,
            ),
            UniquePtrRandomNumberGeneratorIsolateTestRandomBitCorrelations19Test::release({
                *t_4.p() = make_unique::<
                    TestFactoryImplVtable<RandomNumberGeneratorIsolateTestRandomBitCorrelations19Test>,
                >(TestFactoryImplVtable::<
                    RandomNumberGeneratorIsolateTestRandomBitCorrelations19Test,
                >::new_random_number_generator_isolate_test_random_bit_correlations19_test(
                ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RandomNumberGeneratorIsolateTestRandomBitCorrelations19Test {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithDefaultPlatformMixinVtable::<Test>::construct(this as *mut WithDefaultPlatformMixinVtable<Test>);
        (*this).base.base.vptr =
            &raw const RANDOM_NUMBER_GENERATOR_ISOLATE_TEST_RANDOM_BIT_CORRELATIONS19_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithDefaultPlatformMixinVtable::<Test>::destroy(this as *mut WithDefaultPlatformMixinVtable<Test>);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RandomNumberGeneratorIsolateTestRandomBitCorrelations19TestVtable {
    pub destroy: unsafe fn(*mut RandomNumberGeneratorIsolateTestRandomBitCorrelations19Test),
    pub delete: unsafe fn(*mut RandomNumberGeneratorIsolateTestRandomBitCorrelations19Test),
    pub set_up: unsafe fn(*mut RandomNumberGeneratorIsolateTestRandomBitCorrelations19Test),
    pub tear_down: unsafe fn(*mut RandomNumberGeneratorIsolateTestRandomBitCorrelations19Test),
    pub test_body: unsafe fn(*mut RandomNumberGeneratorIsolateTestRandomBitCorrelations19Test),
    pub setup: unsafe fn(
        *mut RandomNumberGeneratorIsolateTestRandomBitCorrelations19Test,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RANDOM_NUMBER_GENERATOR_ISOLATE_TEST_RANDOM_BIT_CORRELATIONS19_TEST_VTABLE: rt::Const<(
    rt::VTable<RandomNumberGeneratorIsolateTestRandomBitCorrelations19TestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RandomNumberGeneratorIsolateTestRandomBitCorrelations19TestVtable {
        destroy: RandomNumberGeneratorIsolateTestRandomBitCorrelations19Test::destroy,
        delete: |p0| unsafe {
            RandomNumberGeneratorIsolateTestRandomBitCorrelations19Test::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RandomNumberGeneratorIsolateTestRandomBitCorrelations19Test::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RandomNumberGeneratorIsolateTestRandomBitCorrelations20Test {
    pub base: WithDefaultPlatformMixinVtable<Test>,
}

impl RandomNumberGeneratorIsolateTestRandomBitCorrelations20Test {
    pub unsafe fn test_body(this: *mut Self) { random_bit_correlation(20); }
}

pub static RANDOM_NUMBER_GENERATOR_ISOLATE_TEST_RANDOM_BIT_CORRELATIONS20_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_random_number_generator_isolate_test_random_bit_correlations20_test_test_info() {
    *RANDOM_NUMBER_GENERATOR_ISOLATE_TEST_RANDOM_BIT_CORRELATIONS20_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrRandomNumberGeneratorIsolateTestRandomBitCorrelations20Test);
        <basic_string<i8>>::construct_with_s(
            t.p(),
            c"RandomNumberGeneratorIsolateTest".as_ptr(),
            rt::zeroed!(allocator<i8>),
        );
        make_and_register_test_info(
            t.live(),
            c"RandomBitCorrelations20".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/base/utils/random-number-generator-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    393,
                );
                t_2.live()
            },
            get_type_id_test_with_platform_with_default_platform_mixin(),
            SuiteApiResolver::<WithDefaultPlatformMixinVtable<Test>>::get_set_up_case_or_suite(
                c"../../test/unittests/base/utils/random-number-generator-unittest.cc".as_ptr(),
                393,
            ),
            SuiteApiResolver::<WithDefaultPlatformMixinVtable<Test>>::get_tear_down_case_or_suite(
                c"../../test/unittests/base/utils/random-number-generator-unittest.cc".as_ptr(),
                393,
            ),
            UniquePtrRandomNumberGeneratorIsolateTestRandomBitCorrelations20Test::release({
                *t_4.p() = make_unique::<
                    TestFactoryImplVtable<RandomNumberGeneratorIsolateTestRandomBitCorrelations20Test>,
                >(TestFactoryImplVtable::<
                    RandomNumberGeneratorIsolateTestRandomBitCorrelations20Test,
                >::new_random_number_generator_isolate_test_random_bit_correlations20_test(
                ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RandomNumberGeneratorIsolateTestRandomBitCorrelations20Test {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithDefaultPlatformMixinVtable::<Test>::construct(this as *mut WithDefaultPlatformMixinVtable<Test>);
        (*this).base.base.vptr =
            &raw const RANDOM_NUMBER_GENERATOR_ISOLATE_TEST_RANDOM_BIT_CORRELATIONS20_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithDefaultPlatformMixinVtable::<Test>::destroy(this as *mut WithDefaultPlatformMixinVtable<Test>);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RandomNumberGeneratorIsolateTestRandomBitCorrelations20TestVtable {
    pub destroy: unsafe fn(*mut RandomNumberGeneratorIsolateTestRandomBitCorrelations20Test),
    pub delete: unsafe fn(*mut RandomNumberGeneratorIsolateTestRandomBitCorrelations20Test),
    pub set_up: unsafe fn(*mut RandomNumberGeneratorIsolateTestRandomBitCorrelations20Test),
    pub tear_down: unsafe fn(*mut RandomNumberGeneratorIsolateTestRandomBitCorrelations20Test),
    pub test_body: unsafe fn(*mut RandomNumberGeneratorIsolateTestRandomBitCorrelations20Test),
    pub setup: unsafe fn(
        *mut RandomNumberGeneratorIsolateTestRandomBitCorrelations20Test,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RANDOM_NUMBER_GENERATOR_ISOLATE_TEST_RANDOM_BIT_CORRELATIONS20_TEST_VTABLE: rt::Const<(
    rt::VTable<RandomNumberGeneratorIsolateTestRandomBitCorrelations20TestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RandomNumberGeneratorIsolateTestRandomBitCorrelations20TestVtable {
        destroy: RandomNumberGeneratorIsolateTestRandomBitCorrelations20Test::destroy,
        delete: |p0| unsafe {
            RandomNumberGeneratorIsolateTestRandomBitCorrelations20Test::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RandomNumberGeneratorIsolateTestRandomBitCorrelations20Test::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RandomNumberGeneratorIsolateTestRandomBitCorrelations21Test {
    pub base: WithDefaultPlatformMixinVtable<Test>,
}

impl RandomNumberGeneratorIsolateTestRandomBitCorrelations21Test {
    pub unsafe fn test_body(this: *mut Self) { random_bit_correlation(21); }
}

pub static RANDOM_NUMBER_GENERATOR_ISOLATE_TEST_RANDOM_BIT_CORRELATIONS21_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_random_number_generator_isolate_test_random_bit_correlations21_test_test_info() {
    *RANDOM_NUMBER_GENERATOR_ISOLATE_TEST_RANDOM_BIT_CORRELATIONS21_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrRandomNumberGeneratorIsolateTestRandomBitCorrelations21Test);
        <basic_string<i8>>::construct_with_s(
            t.p(),
            c"RandomNumberGeneratorIsolateTest".as_ptr(),
            rt::zeroed!(allocator<i8>),
        );
        make_and_register_test_info(
            t.live(),
            c"RandomBitCorrelations21".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/base/utils/random-number-generator-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    394,
                );
                t_2.live()
            },
            get_type_id_test_with_platform_with_default_platform_mixin(),
            SuiteApiResolver::<WithDefaultPlatformMixinVtable<Test>>::get_set_up_case_or_suite(
                c"../../test/unittests/base/utils/random-number-generator-unittest.cc".as_ptr(),
                394,
            ),
            SuiteApiResolver::<WithDefaultPlatformMixinVtable<Test>>::get_tear_down_case_or_suite(
                c"../../test/unittests/base/utils/random-number-generator-unittest.cc".as_ptr(),
                394,
            ),
            UniquePtrRandomNumberGeneratorIsolateTestRandomBitCorrelations21Test::release({
                *t_4.p() = make_unique::<
                    TestFactoryImplVtable<RandomNumberGeneratorIsolateTestRandomBitCorrelations21Test>,
                >(TestFactoryImplVtable::<
                    RandomNumberGeneratorIsolateTestRandomBitCorrelations21Test,
                >::new_random_number_generator_isolate_test_random_bit_correlations21_test(
                ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RandomNumberGeneratorIsolateTestRandomBitCorrelations21Test {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithDefaultPlatformMixinVtable::<Test>::construct(this as *mut WithDefaultPlatformMixinVtable<Test>);
        (*this).base.base.vptr =
            &raw const RANDOM_NUMBER_GENERATOR_ISOLATE_TEST_RANDOM_BIT_CORRELATIONS21_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithDefaultPlatformMixinVtable::<Test>::destroy(this as *mut WithDefaultPlatformMixinVtable<Test>);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RandomNumberGeneratorIsolateTestRandomBitCorrelations21TestVtable {
    pub destroy: unsafe fn(*mut RandomNumberGeneratorIsolateTestRandomBitCorrelations21Test),
    pub delete: unsafe fn(*mut RandomNumberGeneratorIsolateTestRandomBitCorrelations21Test),
    pub set_up: unsafe fn(*mut RandomNumberGeneratorIsolateTestRandomBitCorrelations21Test),
    pub tear_down: unsafe fn(*mut RandomNumberGeneratorIsolateTestRandomBitCorrelations21Test),
    pub test_body: unsafe fn(*mut RandomNumberGeneratorIsolateTestRandomBitCorrelations21Test),
    pub setup: unsafe fn(
        *mut RandomNumberGeneratorIsolateTestRandomBitCorrelations21Test,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RANDOM_NUMBER_GENERATOR_ISOLATE_TEST_RANDOM_BIT_CORRELATIONS21_TEST_VTABLE: rt::Const<(
    rt::VTable<RandomNumberGeneratorIsolateTestRandomBitCorrelations21TestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RandomNumberGeneratorIsolateTestRandomBitCorrelations21TestVtable {
        destroy: RandomNumberGeneratorIsolateTestRandomBitCorrelations21Test::destroy,
        delete: |p0| unsafe {
            RandomNumberGeneratorIsolateTestRandomBitCorrelations21Test::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RandomNumberGeneratorIsolateTestRandomBitCorrelations21Test::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RandomNumberGeneratorIsolateTestRandomBitCorrelations22Test {
    pub base: WithDefaultPlatformMixinVtable<Test>,
}

impl RandomNumberGeneratorIsolateTestRandomBitCorrelations22Test {
    pub unsafe fn test_body(this: *mut Self) { random_bit_correlation(22); }
}

pub static RANDOM_NUMBER_GENERATOR_ISOLATE_TEST_RANDOM_BIT_CORRELATIONS22_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_random_number_generator_isolate_test_random_bit_correlations22_test_test_info() {
    *RANDOM_NUMBER_GENERATOR_ISOLATE_TEST_RANDOM_BIT_CORRELATIONS22_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrRandomNumberGeneratorIsolateTestRandomBitCorrelations22Test);
        <basic_string<i8>>::construct_with_s(
            t.p(),
            c"RandomNumberGeneratorIsolateTest".as_ptr(),
            rt::zeroed!(allocator<i8>),
        );
        make_and_register_test_info(
            t.live(),
            c"RandomBitCorrelations22".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/base/utils/random-number-generator-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    395,
                );
                t_2.live()
            },
            get_type_id_test_with_platform_with_default_platform_mixin(),
            SuiteApiResolver::<WithDefaultPlatformMixinVtable<Test>>::get_set_up_case_or_suite(
                c"../../test/unittests/base/utils/random-number-generator-unittest.cc".as_ptr(),
                395,
            ),
            SuiteApiResolver::<WithDefaultPlatformMixinVtable<Test>>::get_tear_down_case_or_suite(
                c"../../test/unittests/base/utils/random-number-generator-unittest.cc".as_ptr(),
                395,
            ),
            UniquePtrRandomNumberGeneratorIsolateTestRandomBitCorrelations22Test::release({
                *t_4.p() = make_unique::<
                    TestFactoryImplVtable<RandomNumberGeneratorIsolateTestRandomBitCorrelations22Test>,
                >(TestFactoryImplVtable::<
                    RandomNumberGeneratorIsolateTestRandomBitCorrelations22Test,
                >::new_random_number_generator_isolate_test_random_bit_correlations22_test(
                ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RandomNumberGeneratorIsolateTestRandomBitCorrelations22Test {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithDefaultPlatformMixinVtable::<Test>::construct(this as *mut WithDefaultPlatformMixinVtable<Test>);
        (*this).base.base.vptr =
            &raw const RANDOM_NUMBER_GENERATOR_ISOLATE_TEST_RANDOM_BIT_CORRELATIONS22_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithDefaultPlatformMixinVtable::<Test>::destroy(this as *mut WithDefaultPlatformMixinVtable<Test>);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RandomNumberGeneratorIsolateTestRandomBitCorrelations22TestVtable {
    pub destroy: unsafe fn(*mut RandomNumberGeneratorIsolateTestRandomBitCorrelations22Test),
    pub delete: unsafe fn(*mut RandomNumberGeneratorIsolateTestRandomBitCorrelations22Test),
    pub set_up: unsafe fn(*mut RandomNumberGeneratorIsolateTestRandomBitCorrelations22Test),
    pub tear_down: unsafe fn(*mut RandomNumberGeneratorIsolateTestRandomBitCorrelations22Test),
    pub test_body: unsafe fn(*mut RandomNumberGeneratorIsolateTestRandomBitCorrelations22Test),
    pub setup: unsafe fn(
        *mut RandomNumberGeneratorIsolateTestRandomBitCorrelations22Test,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RANDOM_NUMBER_GENERATOR_ISOLATE_TEST_RANDOM_BIT_CORRELATIONS22_TEST_VTABLE: rt::Const<(
    rt::VTable<RandomNumberGeneratorIsolateTestRandomBitCorrelations22TestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RandomNumberGeneratorIsolateTestRandomBitCorrelations22TestVtable {
        destroy: RandomNumberGeneratorIsolateTestRandomBitCorrelations22Test::destroy,
        delete: |p0| unsafe {
            RandomNumberGeneratorIsolateTestRandomBitCorrelations22Test::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RandomNumberGeneratorIsolateTestRandomBitCorrelations22Test::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RandomNumberGeneratorIsolateTestRandomBitCorrelations23Test {
    pub base: WithDefaultPlatformMixinVtable<Test>,
}

impl RandomNumberGeneratorIsolateTestRandomBitCorrelations23Test {
    pub unsafe fn test_body(this: *mut Self) { random_bit_correlation(23); }
}

pub static RANDOM_NUMBER_GENERATOR_ISOLATE_TEST_RANDOM_BIT_CORRELATIONS23_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_random_number_generator_isolate_test_random_bit_correlations23_test_test_info() {
    *RANDOM_NUMBER_GENERATOR_ISOLATE_TEST_RANDOM_BIT_CORRELATIONS23_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrRandomNumberGeneratorIsolateTestRandomBitCorrelations23Test);
        <basic_string<i8>>::construct_with_s(
            t.p(),
            c"RandomNumberGeneratorIsolateTest".as_ptr(),
            rt::zeroed!(allocator<i8>),
        );
        make_and_register_test_info(
            t.live(),
            c"RandomBitCorrelations23".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/base/utils/random-number-generator-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    396,
                );
                t_2.live()
            },
            get_type_id_test_with_platform_with_default_platform_mixin(),
            SuiteApiResolver::<WithDefaultPlatformMixinVtable<Test>>::get_set_up_case_or_suite(
                c"../../test/unittests/base/utils/random-number-generator-unittest.cc".as_ptr(),
                396,
            ),
            SuiteApiResolver::<WithDefaultPlatformMixinVtable<Test>>::get_tear_down_case_or_suite(
                c"../../test/unittests/base/utils/random-number-generator-unittest.cc".as_ptr(),
                396,
            ),
            UniquePtrRandomNumberGeneratorIsolateTestRandomBitCorrelations23Test::release({
                *t_4.p() = make_unique::<
                    TestFactoryImplVtable<RandomNumberGeneratorIsolateTestRandomBitCorrelations23Test>,
                >(TestFactoryImplVtable::<
                    RandomNumberGeneratorIsolateTestRandomBitCorrelations23Test,
                >::new_random_number_generator_isolate_test_random_bit_correlations23_test(
                ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RandomNumberGeneratorIsolateTestRandomBitCorrelations23Test {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithDefaultPlatformMixinVtable::<Test>::construct(this as *mut WithDefaultPlatformMixinVtable<Test>);
        (*this).base.base.vptr =
            &raw const RANDOM_NUMBER_GENERATOR_ISOLATE_TEST_RANDOM_BIT_CORRELATIONS23_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithDefaultPlatformMixinVtable::<Test>::destroy(this as *mut WithDefaultPlatformMixinVtable<Test>);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RandomNumberGeneratorIsolateTestRandomBitCorrelations23TestVtable {
    pub destroy: unsafe fn(*mut RandomNumberGeneratorIsolateTestRandomBitCorrelations23Test),
    pub delete: unsafe fn(*mut RandomNumberGeneratorIsolateTestRandomBitCorrelations23Test),
    pub set_up: unsafe fn(*mut RandomNumberGeneratorIsolateTestRandomBitCorrelations23Test),
    pub tear_down: unsafe fn(*mut RandomNumberGeneratorIsolateTestRandomBitCorrelations23Test),
    pub test_body: unsafe fn(*mut RandomNumberGeneratorIsolateTestRandomBitCorrelations23Test),
    pub setup: unsafe fn(
        *mut RandomNumberGeneratorIsolateTestRandomBitCorrelations23Test,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RANDOM_NUMBER_GENERATOR_ISOLATE_TEST_RANDOM_BIT_CORRELATIONS23_TEST_VTABLE: rt::Const<(
    rt::VTable<RandomNumberGeneratorIsolateTestRandomBitCorrelations23TestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RandomNumberGeneratorIsolateTestRandomBitCorrelations23TestVtable {
        destroy: RandomNumberGeneratorIsolateTestRandomBitCorrelations23Test::destroy,
        delete: |p0| unsafe {
            RandomNumberGeneratorIsolateTestRandomBitCorrelations23Test::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RandomNumberGeneratorIsolateTestRandomBitCorrelations23Test::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RandomNumberGeneratorIsolateTestRandomBitCorrelations24Test {
    pub base: WithDefaultPlatformMixinVtable<Test>,
}

impl RandomNumberGeneratorIsolateTestRandomBitCorrelations24Test {
    pub unsafe fn test_body(this: *mut Self) { random_bit_correlation(24); }
}

pub static RANDOM_NUMBER_GENERATOR_ISOLATE_TEST_RANDOM_BIT_CORRELATIONS24_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_random_number_generator_isolate_test_random_bit_correlations24_test_test_info() {
    *RANDOM_NUMBER_GENERATOR_ISOLATE_TEST_RANDOM_BIT_CORRELATIONS24_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrRandomNumberGeneratorIsolateTestRandomBitCorrelations24Test);
        <basic_string<i8>>::construct_with_s(
            t.p(),
            c"RandomNumberGeneratorIsolateTest".as_ptr(),
            rt::zeroed!(allocator<i8>),
        );
        make_and_register_test_info(
            t.live(),
            c"RandomBitCorrelations24".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/base/utils/random-number-generator-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    397,
                );
                t_2.live()
            },
            get_type_id_test_with_platform_with_default_platform_mixin(),
            SuiteApiResolver::<WithDefaultPlatformMixinVtable<Test>>::get_set_up_case_or_suite(
                c"../../test/unittests/base/utils/random-number-generator-unittest.cc".as_ptr(),
                397,
            ),
            SuiteApiResolver::<WithDefaultPlatformMixinVtable<Test>>::get_tear_down_case_or_suite(
                c"../../test/unittests/base/utils/random-number-generator-unittest.cc".as_ptr(),
                397,
            ),
            UniquePtrRandomNumberGeneratorIsolateTestRandomBitCorrelations24Test::release({
                *t_4.p() = make_unique::<
                    TestFactoryImplVtable<RandomNumberGeneratorIsolateTestRandomBitCorrelations24Test>,
                >(TestFactoryImplVtable::<
                    RandomNumberGeneratorIsolateTestRandomBitCorrelations24Test,
                >::new_random_number_generator_isolate_test_random_bit_correlations24_test(
                ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RandomNumberGeneratorIsolateTestRandomBitCorrelations24Test {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithDefaultPlatformMixinVtable::<Test>::construct(this as *mut WithDefaultPlatformMixinVtable<Test>);
        (*this).base.base.vptr =
            &raw const RANDOM_NUMBER_GENERATOR_ISOLATE_TEST_RANDOM_BIT_CORRELATIONS24_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithDefaultPlatformMixinVtable::<Test>::destroy(this as *mut WithDefaultPlatformMixinVtable<Test>);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RandomNumberGeneratorIsolateTestRandomBitCorrelations24TestVtable {
    pub destroy: unsafe fn(*mut RandomNumberGeneratorIsolateTestRandomBitCorrelations24Test),
    pub delete: unsafe fn(*mut RandomNumberGeneratorIsolateTestRandomBitCorrelations24Test),
    pub set_up: unsafe fn(*mut RandomNumberGeneratorIsolateTestRandomBitCorrelations24Test),
    pub tear_down: unsafe fn(*mut RandomNumberGeneratorIsolateTestRandomBitCorrelations24Test),
    pub test_body: unsafe fn(*mut RandomNumberGeneratorIsolateTestRandomBitCorrelations24Test),
    pub setup: unsafe fn(
        *mut RandomNumberGeneratorIsolateTestRandomBitCorrelations24Test,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RANDOM_NUMBER_GENERATOR_ISOLATE_TEST_RANDOM_BIT_CORRELATIONS24_TEST_VTABLE: rt::Const<(
    rt::VTable<RandomNumberGeneratorIsolateTestRandomBitCorrelations24TestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RandomNumberGeneratorIsolateTestRandomBitCorrelations24TestVtable {
        destroy: RandomNumberGeneratorIsolateTestRandomBitCorrelations24Test::destroy,
        delete: |p0| unsafe {
            RandomNumberGeneratorIsolateTestRandomBitCorrelations24Test::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RandomNumberGeneratorIsolateTestRandomBitCorrelations24Test::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RandomNumberGeneratorIsolateTestRandomBitCorrelations25Test {
    pub base: WithDefaultPlatformMixinVtable<Test>,
}

impl RandomNumberGeneratorIsolateTestRandomBitCorrelations25Test {
    pub unsafe fn test_body(this: *mut Self) { random_bit_correlation(25); }
}

pub static RANDOM_NUMBER_GENERATOR_ISOLATE_TEST_RANDOM_BIT_CORRELATIONS25_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_random_number_generator_isolate_test_random_bit_correlations25_test_test_info() {
    *RANDOM_NUMBER_GENERATOR_ISOLATE_TEST_RANDOM_BIT_CORRELATIONS25_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrRandomNumberGeneratorIsolateTestRandomBitCorrelations25Test);
        <basic_string<i8>>::construct_with_s(
            t.p(),
            c"RandomNumberGeneratorIsolateTest".as_ptr(),
            rt::zeroed!(allocator<i8>),
        );
        make_and_register_test_info(
            t.live(),
            c"RandomBitCorrelations25".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/base/utils/random-number-generator-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    398,
                );
                t_2.live()
            },
            get_type_id_test_with_platform_with_default_platform_mixin(),
            SuiteApiResolver::<WithDefaultPlatformMixinVtable<Test>>::get_set_up_case_or_suite(
                c"../../test/unittests/base/utils/random-number-generator-unittest.cc".as_ptr(),
                398,
            ),
            SuiteApiResolver::<WithDefaultPlatformMixinVtable<Test>>::get_tear_down_case_or_suite(
                c"../../test/unittests/base/utils/random-number-generator-unittest.cc".as_ptr(),
                398,
            ),
            UniquePtrRandomNumberGeneratorIsolateTestRandomBitCorrelations25Test::release({
                *t_4.p() = make_unique::<
                    TestFactoryImplVtable<RandomNumberGeneratorIsolateTestRandomBitCorrelations25Test>,
                >(TestFactoryImplVtable::<
                    RandomNumberGeneratorIsolateTestRandomBitCorrelations25Test,
                >::new_random_number_generator_isolate_test_random_bit_correlations25_test(
                ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RandomNumberGeneratorIsolateTestRandomBitCorrelations25Test {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithDefaultPlatformMixinVtable::<Test>::construct(this as *mut WithDefaultPlatformMixinVtable<Test>);
        (*this).base.base.vptr =
            &raw const RANDOM_NUMBER_GENERATOR_ISOLATE_TEST_RANDOM_BIT_CORRELATIONS25_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithDefaultPlatformMixinVtable::<Test>::destroy(this as *mut WithDefaultPlatformMixinVtable<Test>);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RandomNumberGeneratorIsolateTestRandomBitCorrelations25TestVtable {
    pub destroy: unsafe fn(*mut RandomNumberGeneratorIsolateTestRandomBitCorrelations25Test),
    pub delete: unsafe fn(*mut RandomNumberGeneratorIsolateTestRandomBitCorrelations25Test),
    pub set_up: unsafe fn(*mut RandomNumberGeneratorIsolateTestRandomBitCorrelations25Test),
    pub tear_down: unsafe fn(*mut RandomNumberGeneratorIsolateTestRandomBitCorrelations25Test),
    pub test_body: unsafe fn(*mut RandomNumberGeneratorIsolateTestRandomBitCorrelations25Test),
    pub setup: unsafe fn(
        *mut RandomNumberGeneratorIsolateTestRandomBitCorrelations25Test,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RANDOM_NUMBER_GENERATOR_ISOLATE_TEST_RANDOM_BIT_CORRELATIONS25_TEST_VTABLE: rt::Const<(
    rt::VTable<RandomNumberGeneratorIsolateTestRandomBitCorrelations25TestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RandomNumberGeneratorIsolateTestRandomBitCorrelations25TestVtable {
        destroy: RandomNumberGeneratorIsolateTestRandomBitCorrelations25Test::destroy,
        delete: |p0| unsafe {
            RandomNumberGeneratorIsolateTestRandomBitCorrelations25Test::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RandomNumberGeneratorIsolateTestRandomBitCorrelations25Test::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RandomNumberGeneratorIsolateTestRandomBitCorrelations26Test {
    pub base: WithDefaultPlatformMixinVtable<Test>,
}

impl RandomNumberGeneratorIsolateTestRandomBitCorrelations26Test {
    pub unsafe fn test_body(this: *mut Self) { random_bit_correlation(26); }
}

pub static RANDOM_NUMBER_GENERATOR_ISOLATE_TEST_RANDOM_BIT_CORRELATIONS26_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_random_number_generator_isolate_test_random_bit_correlations26_test_test_info() {
    *RANDOM_NUMBER_GENERATOR_ISOLATE_TEST_RANDOM_BIT_CORRELATIONS26_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrRandomNumberGeneratorIsolateTestRandomBitCorrelations26Test);
        <basic_string<i8>>::construct_with_s(
            t.p(),
            c"RandomNumberGeneratorIsolateTest".as_ptr(),
            rt::zeroed!(allocator<i8>),
        );
        make_and_register_test_info(
            t.live(),
            c"RandomBitCorrelations26".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/base/utils/random-number-generator-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    399,
                );
                t_2.live()
            },
            get_type_id_test_with_platform_with_default_platform_mixin(),
            SuiteApiResolver::<WithDefaultPlatformMixinVtable<Test>>::get_set_up_case_or_suite(
                c"../../test/unittests/base/utils/random-number-generator-unittest.cc".as_ptr(),
                399,
            ),
            SuiteApiResolver::<WithDefaultPlatformMixinVtable<Test>>::get_tear_down_case_or_suite(
                c"../../test/unittests/base/utils/random-number-generator-unittest.cc".as_ptr(),
                399,
            ),
            UniquePtrRandomNumberGeneratorIsolateTestRandomBitCorrelations26Test::release({
                *t_4.p() = make_unique::<
                    TestFactoryImplVtable<RandomNumberGeneratorIsolateTestRandomBitCorrelations26Test>,
                >(TestFactoryImplVtable::<
                    RandomNumberGeneratorIsolateTestRandomBitCorrelations26Test,
                >::new_random_number_generator_isolate_test_random_bit_correlations26_test(
                ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RandomNumberGeneratorIsolateTestRandomBitCorrelations26Test {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithDefaultPlatformMixinVtable::<Test>::construct(this as *mut WithDefaultPlatformMixinVtable<Test>);
        (*this).base.base.vptr =
            &raw const RANDOM_NUMBER_GENERATOR_ISOLATE_TEST_RANDOM_BIT_CORRELATIONS26_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithDefaultPlatformMixinVtable::<Test>::destroy(this as *mut WithDefaultPlatformMixinVtable<Test>);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RandomNumberGeneratorIsolateTestRandomBitCorrelations26TestVtable {
    pub destroy: unsafe fn(*mut RandomNumberGeneratorIsolateTestRandomBitCorrelations26Test),
    pub delete: unsafe fn(*mut RandomNumberGeneratorIsolateTestRandomBitCorrelations26Test),
    pub set_up: unsafe fn(*mut RandomNumberGeneratorIsolateTestRandomBitCorrelations26Test),
    pub tear_down: unsafe fn(*mut RandomNumberGeneratorIsolateTestRandomBitCorrelations26Test),
    pub test_body: unsafe fn(*mut RandomNumberGeneratorIsolateTestRandomBitCorrelations26Test),
    pub setup: unsafe fn(
        *mut RandomNumberGeneratorIsolateTestRandomBitCorrelations26Test,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RANDOM_NUMBER_GENERATOR_ISOLATE_TEST_RANDOM_BIT_CORRELATIONS26_TEST_VTABLE: rt::Const<(
    rt::VTable<RandomNumberGeneratorIsolateTestRandomBitCorrelations26TestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RandomNumberGeneratorIsolateTestRandomBitCorrelations26TestVtable {
        destroy: RandomNumberGeneratorIsolateTestRandomBitCorrelations26Test::destroy,
        delete: |p0| unsafe {
            RandomNumberGeneratorIsolateTestRandomBitCorrelations26Test::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RandomNumberGeneratorIsolateTestRandomBitCorrelations26Test::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RandomNumberGeneratorIsolateTestRandomBitCorrelations27Test {
    pub base: WithDefaultPlatformMixinVtable<Test>,
}

impl RandomNumberGeneratorIsolateTestRandomBitCorrelations27Test {
    pub unsafe fn test_body(this: *mut Self) { random_bit_correlation(27); }
}

pub static RANDOM_NUMBER_GENERATOR_ISOLATE_TEST_RANDOM_BIT_CORRELATIONS27_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_random_number_generator_isolate_test_random_bit_correlations27_test_test_info() {
    *RANDOM_NUMBER_GENERATOR_ISOLATE_TEST_RANDOM_BIT_CORRELATIONS27_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrRandomNumberGeneratorIsolateTestRandomBitCorrelations27Test);
        <basic_string<i8>>::construct_with_s(
            t.p(),
            c"RandomNumberGeneratorIsolateTest".as_ptr(),
            rt::zeroed!(allocator<i8>),
        );
        make_and_register_test_info(
            t.live(),
            c"RandomBitCorrelations27".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/base/utils/random-number-generator-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    400,
                );
                t_2.live()
            },
            get_type_id_test_with_platform_with_default_platform_mixin(),
            SuiteApiResolver::<WithDefaultPlatformMixinVtable<Test>>::get_set_up_case_or_suite(
                c"../../test/unittests/base/utils/random-number-generator-unittest.cc".as_ptr(),
                400,
            ),
            SuiteApiResolver::<WithDefaultPlatformMixinVtable<Test>>::get_tear_down_case_or_suite(
                c"../../test/unittests/base/utils/random-number-generator-unittest.cc".as_ptr(),
                400,
            ),
            UniquePtrRandomNumberGeneratorIsolateTestRandomBitCorrelations27Test::release({
                *t_4.p() = make_unique::<
                    TestFactoryImplVtable<RandomNumberGeneratorIsolateTestRandomBitCorrelations27Test>,
                >(TestFactoryImplVtable::<
                    RandomNumberGeneratorIsolateTestRandomBitCorrelations27Test,
                >::new_random_number_generator_isolate_test_random_bit_correlations27_test(
                ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RandomNumberGeneratorIsolateTestRandomBitCorrelations27Test {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithDefaultPlatformMixinVtable::<Test>::construct(this as *mut WithDefaultPlatformMixinVtable<Test>);
        (*this).base.base.vptr =
            &raw const RANDOM_NUMBER_GENERATOR_ISOLATE_TEST_RANDOM_BIT_CORRELATIONS27_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithDefaultPlatformMixinVtable::<Test>::destroy(this as *mut WithDefaultPlatformMixinVtable<Test>);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RandomNumberGeneratorIsolateTestRandomBitCorrelations27TestVtable {
    pub destroy: unsafe fn(*mut RandomNumberGeneratorIsolateTestRandomBitCorrelations27Test),
    pub delete: unsafe fn(*mut RandomNumberGeneratorIsolateTestRandomBitCorrelations27Test),
    pub set_up: unsafe fn(*mut RandomNumberGeneratorIsolateTestRandomBitCorrelations27Test),
    pub tear_down: unsafe fn(*mut RandomNumberGeneratorIsolateTestRandomBitCorrelations27Test),
    pub test_body: unsafe fn(*mut RandomNumberGeneratorIsolateTestRandomBitCorrelations27Test),
    pub setup: unsafe fn(
        *mut RandomNumberGeneratorIsolateTestRandomBitCorrelations27Test,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RANDOM_NUMBER_GENERATOR_ISOLATE_TEST_RANDOM_BIT_CORRELATIONS27_TEST_VTABLE: rt::Const<(
    rt::VTable<RandomNumberGeneratorIsolateTestRandomBitCorrelations27TestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RandomNumberGeneratorIsolateTestRandomBitCorrelations27TestVtable {
        destroy: RandomNumberGeneratorIsolateTestRandomBitCorrelations27Test::destroy,
        delete: |p0| unsafe {
            RandomNumberGeneratorIsolateTestRandomBitCorrelations27Test::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RandomNumberGeneratorIsolateTestRandomBitCorrelations27Test::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RandomNumberGeneratorIsolateTestRandomBitCorrelations28Test {
    pub base: WithDefaultPlatformMixinVtable<Test>,
}

impl RandomNumberGeneratorIsolateTestRandomBitCorrelations28Test {
    pub unsafe fn test_body(this: *mut Self) { random_bit_correlation(28); }
}

pub static RANDOM_NUMBER_GENERATOR_ISOLATE_TEST_RANDOM_BIT_CORRELATIONS28_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_random_number_generator_isolate_test_random_bit_correlations28_test_test_info() {
    *RANDOM_NUMBER_GENERATOR_ISOLATE_TEST_RANDOM_BIT_CORRELATIONS28_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrRandomNumberGeneratorIsolateTestRandomBitCorrelations28Test);
        <basic_string<i8>>::construct_with_s(
            t.p(),
            c"RandomNumberGeneratorIsolateTest".as_ptr(),
            rt::zeroed!(allocator<i8>),
        );
        make_and_register_test_info(
            t.live(),
            c"RandomBitCorrelations28".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/base/utils/random-number-generator-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    401,
                );
                t_2.live()
            },
            get_type_id_test_with_platform_with_default_platform_mixin(),
            SuiteApiResolver::<WithDefaultPlatformMixinVtable<Test>>::get_set_up_case_or_suite(
                c"../../test/unittests/base/utils/random-number-generator-unittest.cc".as_ptr(),
                401,
            ),
            SuiteApiResolver::<WithDefaultPlatformMixinVtable<Test>>::get_tear_down_case_or_suite(
                c"../../test/unittests/base/utils/random-number-generator-unittest.cc".as_ptr(),
                401,
            ),
            UniquePtrRandomNumberGeneratorIsolateTestRandomBitCorrelations28Test::release({
                *t_4.p() = make_unique::<
                    TestFactoryImplVtable<RandomNumberGeneratorIsolateTestRandomBitCorrelations28Test>,
                >(TestFactoryImplVtable::<
                    RandomNumberGeneratorIsolateTestRandomBitCorrelations28Test,
                >::new_random_number_generator_isolate_test_random_bit_correlations28_test(
                ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RandomNumberGeneratorIsolateTestRandomBitCorrelations28Test {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithDefaultPlatformMixinVtable::<Test>::construct(this as *mut WithDefaultPlatformMixinVtable<Test>);
        (*this).base.base.vptr =
            &raw const RANDOM_NUMBER_GENERATOR_ISOLATE_TEST_RANDOM_BIT_CORRELATIONS28_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithDefaultPlatformMixinVtable::<Test>::destroy(this as *mut WithDefaultPlatformMixinVtable<Test>);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RandomNumberGeneratorIsolateTestRandomBitCorrelations28TestVtable {
    pub destroy: unsafe fn(*mut RandomNumberGeneratorIsolateTestRandomBitCorrelations28Test),
    pub delete: unsafe fn(*mut RandomNumberGeneratorIsolateTestRandomBitCorrelations28Test),
    pub set_up: unsafe fn(*mut RandomNumberGeneratorIsolateTestRandomBitCorrelations28Test),
    pub tear_down: unsafe fn(*mut RandomNumberGeneratorIsolateTestRandomBitCorrelations28Test),
    pub test_body: unsafe fn(*mut RandomNumberGeneratorIsolateTestRandomBitCorrelations28Test),
    pub setup: unsafe fn(
        *mut RandomNumberGeneratorIsolateTestRandomBitCorrelations28Test,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RANDOM_NUMBER_GENERATOR_ISOLATE_TEST_RANDOM_BIT_CORRELATIONS28_TEST_VTABLE: rt::Const<(
    rt::VTable<RandomNumberGeneratorIsolateTestRandomBitCorrelations28TestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RandomNumberGeneratorIsolateTestRandomBitCorrelations28TestVtable {
        destroy: RandomNumberGeneratorIsolateTestRandomBitCorrelations28Test::destroy,
        delete: |p0| unsafe {
            RandomNumberGeneratorIsolateTestRandomBitCorrelations28Test::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RandomNumberGeneratorIsolateTestRandomBitCorrelations28Test::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RandomNumberGeneratorIsolateTestRandomBitCorrelations29Test {
    pub base: WithDefaultPlatformMixinVtable<Test>,
}

impl RandomNumberGeneratorIsolateTestRandomBitCorrelations29Test {
    pub unsafe fn test_body(this: *mut Self) { random_bit_correlation(29); }
}

pub static RANDOM_NUMBER_GENERATOR_ISOLATE_TEST_RANDOM_BIT_CORRELATIONS29_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_random_number_generator_isolate_test_random_bit_correlations29_test_test_info() {
    *RANDOM_NUMBER_GENERATOR_ISOLATE_TEST_RANDOM_BIT_CORRELATIONS29_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrRandomNumberGeneratorIsolateTestRandomBitCorrelations29Test);
        <basic_string<i8>>::construct_with_s(
            t.p(),
            c"RandomNumberGeneratorIsolateTest".as_ptr(),
            rt::zeroed!(allocator<i8>),
        );
        make_and_register_test_info(
            t.live(),
            c"RandomBitCorrelations29".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/base/utils/random-number-generator-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    402,
                );
                t_2.live()
            },
            get_type_id_test_with_platform_with_default_platform_mixin(),
            SuiteApiResolver::<WithDefaultPlatformMixinVtable<Test>>::get_set_up_case_or_suite(
                c"../../test/unittests/base/utils/random-number-generator-unittest.cc".as_ptr(),
                402,
            ),
            SuiteApiResolver::<WithDefaultPlatformMixinVtable<Test>>::get_tear_down_case_or_suite(
                c"../../test/unittests/base/utils/random-number-generator-unittest.cc".as_ptr(),
                402,
            ),
            UniquePtrRandomNumberGeneratorIsolateTestRandomBitCorrelations29Test::release({
                *t_4.p() = make_unique::<
                    TestFactoryImplVtable<RandomNumberGeneratorIsolateTestRandomBitCorrelations29Test>,
                >(TestFactoryImplVtable::<
                    RandomNumberGeneratorIsolateTestRandomBitCorrelations29Test,
                >::new_random_number_generator_isolate_test_random_bit_correlations29_test(
                ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RandomNumberGeneratorIsolateTestRandomBitCorrelations29Test {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithDefaultPlatformMixinVtable::<Test>::construct(this as *mut WithDefaultPlatformMixinVtable<Test>);
        (*this).base.base.vptr =
            &raw const RANDOM_NUMBER_GENERATOR_ISOLATE_TEST_RANDOM_BIT_CORRELATIONS29_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithDefaultPlatformMixinVtable::<Test>::destroy(this as *mut WithDefaultPlatformMixinVtable<Test>);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RandomNumberGeneratorIsolateTestRandomBitCorrelations29TestVtable {
    pub destroy: unsafe fn(*mut RandomNumberGeneratorIsolateTestRandomBitCorrelations29Test),
    pub delete: unsafe fn(*mut RandomNumberGeneratorIsolateTestRandomBitCorrelations29Test),
    pub set_up: unsafe fn(*mut RandomNumberGeneratorIsolateTestRandomBitCorrelations29Test),
    pub tear_down: unsafe fn(*mut RandomNumberGeneratorIsolateTestRandomBitCorrelations29Test),
    pub test_body: unsafe fn(*mut RandomNumberGeneratorIsolateTestRandomBitCorrelations29Test),
    pub setup: unsafe fn(
        *mut RandomNumberGeneratorIsolateTestRandomBitCorrelations29Test,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RANDOM_NUMBER_GENERATOR_ISOLATE_TEST_RANDOM_BIT_CORRELATIONS29_TEST_VTABLE: rt::Const<(
    rt::VTable<RandomNumberGeneratorIsolateTestRandomBitCorrelations29TestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RandomNumberGeneratorIsolateTestRandomBitCorrelations29TestVtable {
        destroy: RandomNumberGeneratorIsolateTestRandomBitCorrelations29Test::destroy,
        delete: |p0| unsafe {
            RandomNumberGeneratorIsolateTestRandomBitCorrelations29Test::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RandomNumberGeneratorIsolateTestRandomBitCorrelations29Test::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RandomNumberGeneratorIsolateTestRandomBitCorrelations30Test {
    pub base: WithDefaultPlatformMixinVtable<Test>,
}

impl RandomNumberGeneratorIsolateTestRandomBitCorrelations30Test {
    pub unsafe fn test_body(this: *mut Self) { random_bit_correlation(30); }
}

pub static RANDOM_NUMBER_GENERATOR_ISOLATE_TEST_RANDOM_BIT_CORRELATIONS30_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_random_number_generator_isolate_test_random_bit_correlations30_test_test_info() {
    *RANDOM_NUMBER_GENERATOR_ISOLATE_TEST_RANDOM_BIT_CORRELATIONS30_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrRandomNumberGeneratorIsolateTestRandomBitCorrelations30Test);
        <basic_string<i8>>::construct_with_s(
            t.p(),
            c"RandomNumberGeneratorIsolateTest".as_ptr(),
            rt::zeroed!(allocator<i8>),
        );
        make_and_register_test_info(
            t.live(),
            c"RandomBitCorrelations30".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/base/utils/random-number-generator-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    403,
                );
                t_2.live()
            },
            get_type_id_test_with_platform_with_default_platform_mixin(),
            SuiteApiResolver::<WithDefaultPlatformMixinVtable<Test>>::get_set_up_case_or_suite(
                c"../../test/unittests/base/utils/random-number-generator-unittest.cc".as_ptr(),
                403,
            ),
            SuiteApiResolver::<WithDefaultPlatformMixinVtable<Test>>::get_tear_down_case_or_suite(
                c"../../test/unittests/base/utils/random-number-generator-unittest.cc".as_ptr(),
                403,
            ),
            UniquePtrRandomNumberGeneratorIsolateTestRandomBitCorrelations30Test::release({
                *t_4.p() = make_unique::<
                    TestFactoryImplVtable<RandomNumberGeneratorIsolateTestRandomBitCorrelations30Test>,
                >(TestFactoryImplVtable::<
                    RandomNumberGeneratorIsolateTestRandomBitCorrelations30Test,
                >::new_random_number_generator_isolate_test_random_bit_correlations30_test(
                ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RandomNumberGeneratorIsolateTestRandomBitCorrelations30Test {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithDefaultPlatformMixinVtable::<Test>::construct(this as *mut WithDefaultPlatformMixinVtable<Test>);
        (*this).base.base.vptr =
            &raw const RANDOM_NUMBER_GENERATOR_ISOLATE_TEST_RANDOM_BIT_CORRELATIONS30_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithDefaultPlatformMixinVtable::<Test>::destroy(this as *mut WithDefaultPlatformMixinVtable<Test>);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RandomNumberGeneratorIsolateTestRandomBitCorrelations30TestVtable {
    pub destroy: unsafe fn(*mut RandomNumberGeneratorIsolateTestRandomBitCorrelations30Test),
    pub delete: unsafe fn(*mut RandomNumberGeneratorIsolateTestRandomBitCorrelations30Test),
    pub set_up: unsafe fn(*mut RandomNumberGeneratorIsolateTestRandomBitCorrelations30Test),
    pub tear_down: unsafe fn(*mut RandomNumberGeneratorIsolateTestRandomBitCorrelations30Test),
    pub test_body: unsafe fn(*mut RandomNumberGeneratorIsolateTestRandomBitCorrelations30Test),
    pub setup: unsafe fn(
        *mut RandomNumberGeneratorIsolateTestRandomBitCorrelations30Test,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RANDOM_NUMBER_GENERATOR_ISOLATE_TEST_RANDOM_BIT_CORRELATIONS30_TEST_VTABLE: rt::Const<(
    rt::VTable<RandomNumberGeneratorIsolateTestRandomBitCorrelations30TestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RandomNumberGeneratorIsolateTestRandomBitCorrelations30TestVtable {
        destroy: RandomNumberGeneratorIsolateTestRandomBitCorrelations30Test::destroy,
        delete: |p0| unsafe {
            RandomNumberGeneratorIsolateTestRandomBitCorrelations30Test::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RandomNumberGeneratorIsolateTestRandomBitCorrelations30Test::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RandomNumberGeneratorIsolateTestRandomBitCorrelations31Test {
    pub base: WithDefaultPlatformMixinVtable<Test>,
}

impl RandomNumberGeneratorIsolateTestRandomBitCorrelations31Test {
    pub unsafe fn test_body(this: *mut Self) { random_bit_correlation(31); }
}

pub static RANDOM_NUMBER_GENERATOR_ISOLATE_TEST_RANDOM_BIT_CORRELATIONS31_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_random_number_generator_isolate_test_random_bit_correlations31_test_test_info() {
    *RANDOM_NUMBER_GENERATOR_ISOLATE_TEST_RANDOM_BIT_CORRELATIONS31_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrRandomNumberGeneratorIsolateTestRandomBitCorrelations31Test);
        <basic_string<i8>>::construct_with_s(
            t.p(),
            c"RandomNumberGeneratorIsolateTest".as_ptr(),
            rt::zeroed!(allocator<i8>),
        );
        make_and_register_test_info(
            t.live(),
            c"RandomBitCorrelations31".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/base/utils/random-number-generator-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    404,
                );
                t_2.live()
            },
            get_type_id_test_with_platform_with_default_platform_mixin(),
            SuiteApiResolver::<WithDefaultPlatformMixinVtable<Test>>::get_set_up_case_or_suite(
                c"../../test/unittests/base/utils/random-number-generator-unittest.cc".as_ptr(),
                404,
            ),
            SuiteApiResolver::<WithDefaultPlatformMixinVtable<Test>>::get_tear_down_case_or_suite(
                c"../../test/unittests/base/utils/random-number-generator-unittest.cc".as_ptr(),
                404,
            ),
            UniquePtrRandomNumberGeneratorIsolateTestRandomBitCorrelations31Test::release({
                *t_4.p() = make_unique::<
                    TestFactoryImplVtable<RandomNumberGeneratorIsolateTestRandomBitCorrelations31Test>,
                >(TestFactoryImplVtable::<
                    RandomNumberGeneratorIsolateTestRandomBitCorrelations31Test,
                >::new_random_number_generator_isolate_test_random_bit_correlations31_test(
                ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RandomNumberGeneratorIsolateTestRandomBitCorrelations31Test {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithDefaultPlatformMixinVtable::<Test>::construct(this as *mut WithDefaultPlatformMixinVtable<Test>);
        (*this).base.base.vptr =
            &raw const RANDOM_NUMBER_GENERATOR_ISOLATE_TEST_RANDOM_BIT_CORRELATIONS31_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithDefaultPlatformMixinVtable::<Test>::destroy(this as *mut WithDefaultPlatformMixinVtable<Test>);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RandomNumberGeneratorIsolateTestRandomBitCorrelations31TestVtable {
    pub destroy: unsafe fn(*mut RandomNumberGeneratorIsolateTestRandomBitCorrelations31Test),
    pub delete: unsafe fn(*mut RandomNumberGeneratorIsolateTestRandomBitCorrelations31Test),
    pub set_up: unsafe fn(*mut RandomNumberGeneratorIsolateTestRandomBitCorrelations31Test),
    pub tear_down: unsafe fn(*mut RandomNumberGeneratorIsolateTestRandomBitCorrelations31Test),
    pub test_body: unsafe fn(*mut RandomNumberGeneratorIsolateTestRandomBitCorrelations31Test),
    pub setup: unsafe fn(
        *mut RandomNumberGeneratorIsolateTestRandomBitCorrelations31Test,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RANDOM_NUMBER_GENERATOR_ISOLATE_TEST_RANDOM_BIT_CORRELATIONS31_TEST_VTABLE: rt::Const<(
    rt::VTable<RandomNumberGeneratorIsolateTestRandomBitCorrelations31TestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RandomNumberGeneratorIsolateTestRandomBitCorrelations31TestVtable {
        destroy: RandomNumberGeneratorIsolateTestRandomBitCorrelations31Test::destroy,
        delete: |p0| unsafe {
            RandomNumberGeneratorIsolateTestRandomBitCorrelations31Test::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RandomNumberGeneratorIsolateTestRandomBitCorrelations31Test::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));
