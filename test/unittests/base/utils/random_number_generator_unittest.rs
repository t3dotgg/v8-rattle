// Copyright 2014 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/base/utils/random-number-generator-unittest.cc

use std::marker::PhantomData;
use std::ptr;
use crate::include::v8_local_handle::HandleScope;
use crate::lib::algorithm::sort_wrap_iter;
use crate::lib::initializer_list::initializer_list;
use crate::lib::iterator::__wrap_iter;
use crate::lib::memory::{
    UniquePtrRandomNumberGeneratorIsolateTestRandomBitCorrelations0Test,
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
    UniquePtrRandomNumberGeneratorNextSampleSlowInvalidParam2Test, allocator, default_delete, make_unique, unique_ptr,
};
use crate::lib::string::string;
use crate::lib::string_view::string_view;
use crate::lib::unordered_set::UnorderedSetUsize;
use crate::lib::vector::vector;
use crate::src::base::logging::{check_eq, v8_fatal};
use crate::src::base::macros::bit_cast;
use crate::src::base::utils::random_number_generator::RandomNumberGenerator;
use crate::src::flags::flags::V8_FLAGS;
use crate::src::utils::utils::printf;
use crate::test_::common::flag_utils::FlagScope;
use crate::test_::unittests::copies::lib::algorithm::adjacent_find;
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::gtest::{
    cmp_helper_le_f64, cmp_helper_lt_f64, cmp_helper_lt_usize_usize,
};
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::get_type_id_test_with_platform_with_default_platform_mixin;
use crate::test_::unittests::test_utils::{CountersMode, IsolateWrapper, TestWithPlatform};
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    AssertHelper, Test, TestInfo, TestSetupShouldBeSpelledSetUp, TestWithParam, UnitTest, WithParamInterface,
    WithParamInterfaceVtable, expect_eq, expect_le_4, expect_lt_3, expect_true_2,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::{
    AssertionResult, AssertionResultExpectation,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_matchers::MatcherString;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_param_test::values_with_9_args;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_test_part::TestPartResultType;
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_death_test_internal::{
    DeathTest, DeathTestAbortReason, ReturnSentinel, TestRole, make_death_test_matcher,
};
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, SuiteApiResolver, TestFactoryImpl, always_false,
};
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_param_util::{
    ParamGenerator, TestMetaFactory, TestParamInfo, default_param_name_2,
};
use crate::third_party::googletest::src::googletest::src::gtest::{
    always_true, get_bool_assertion_failure_message, get_test_type_id, make_and_register_test_info,
};
use crate::third_party::googletest::src::googletest::src::gtest_death_test::{
    DeathTestImpl, ForkingDeathTest, exited_unsuccessfully,
};
use rt::offset_of;
use rt::{Place as _, Ptr, Text as _};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RandomNumberGeneratorTest {
    pub base: TestWithParam<i32>,
}

rt::derives!(RandomNumberGeneratorTest, base: TestWithParam<i32>);

impl RandomNumberGeneratorTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithParam::<i32>::construct(self);
        self.m().vptr = Ptr::new(rt::table!(RANDOM_NUMBER_GENERATOR_TEST_VTABLE));
        self.m().base_with_param_interface.vptr = Ptr::new(rt::table!(RANDOM_NUMBER_GENERATOR_TEST_VTABLE, 1));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithParam::<i32>::destroy(self); }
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
    rt::VTable<WithParamInterfaceVtable<i32>>,
)> = rt::Const::new((
    rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: RandomNumberGeneratorTestVtable {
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
        },
    },
    rt::VTable {
        offset_to_top: -(offset_of!(RandomNumberGeneratorTest, base.base_with_param_interface) as isize),
        type_info: ptr::null(),
        slots: WithParamInterfaceVtable::<i32> {
            destroy: |p0| unsafe {
                Ptr::new(p0 as *mut u8)
                    .sub(offset_of!(RandomNumberGeneratorTest, base.base_with_param_interface))
                    .cast::<RandomNumberGeneratorTest>()
                    .destroy()
            },
            delete: |p0| unsafe {
                Ptr::new(p0 as *mut u8)
                    .sub(offset_of!(RandomNumberGeneratorTest, base.base_with_param_interface))
                    .cast::<RandomNumberGeneratorTest>()
                    .destroy();
                rt::operator_delete(
                    Ptr::new(p0 as *mut u8)
                        .sub(offset_of!(RandomNumberGeneratorTest, base.base_with_param_interface))
                        .cast::<rt::c_void>(),
                );
            },
            _of: PhantomData,
        },
    },
));

pub const MAX_RUNS: i32 = 12345;

pub unsafe fn check_sample(sample: Ptr<vector<usize, allocator<usize>>>, max: usize, size: usize) {
    expect_eq!(
        Ptr::to(&mut sample.size()),
        size.p(),
        usize,
        usize,
        c"sample.size()",
        c"size",
        c"../../test/unittests/base/utils/random-number-generator-unittest.cc",
        27
    );
    // Check if values are unique.
    sort_wrap_iter(sample.begin_mut(), sample.end_mut());
    expect_eq!(
        Ptr::to(&mut adjacent_find(sample.begin_mut(), sample.end_mut())),
        Ptr::to(&mut sample.end_mut()),
        __wrap_iter<Ptr<usize>>,
        __wrap_iter<Ptr<usize>>,
        c"std::adjacent_find(sample.begin(), sample.end())",
        c"sample.end()",
        c"../../test/unittests/base/utils/random-number-generator-unittest.cc",
        31
    );
    for x in rt::values(sample.begin_mut().__i, sample.end_mut().__i) {
        rt::object!(AssertionResult, mut gtest_ar = cmp_helper_lt_usize_usize(c"x".p(), c"max".p(), x.p(), max.p()));
        if !gtest_ar.to_bool() {
            rt::object!(t = Message::construct());
            rt::object!(
                t_2 = AssertHelper::construct(
                    TestPartResultType::NonFatalFailure,
                    c"../../test/unittests/base/utils/random-number-generator-unittest.cc".p(),
                    34,
                    gtest_ar.failure_message()
                )
            );
            t_2.assign(t);
        }
    }
}

pub unsafe fn check_slow_sample(
    sample: Ptr<vector<usize, allocator<usize>>>,
    max: usize,
    size: usize,
    excluded: Ptr<UnorderedSetUsize>,
) {
    check_sample(Ptr::to(&mut rt::scoped(vector::new_copy(sample)).0), max, size);
    for i in rt::values(sample.begin().__i, sample.end().__i) {
        rt::scoped!(
            AssertionResultExpectation,
            gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::from_usize(excluded.count(i.p())),
                expected_result: false
            }
        );
        if !gtest_are_.to_bool() {
            rt::object!(t = Message::construct());
            let a = string_view::of(c"../../test/unittests/base/utils/random-number-generator-unittest.cc");
            rt::object!(
                string,
                t_2 = get_bool_assertion_failure_message(
                    gtest_are_.assertion_result.p(),
                    c"excluded.count(i)".p(),
                    c"true".p(),
                    c"false".p()
                )
            );
            rt::object!(
                t_3 = AssertHelper::construct_string_view(
                    TestPartResultType::NonFatalFailure,
                    a,
                    44,
                    t_2.to_basic_string_view()
                )
            );
            t_3.assign(t);
        }
    }
}

pub unsafe fn test_next_sample(rng: Ptr<RandomNumberGenerator>, max: usize, size: usize, slow: bool) {
    let mut sample = rt::room!(vector<usize, allocator<usize>>);
    if slow {
        rng.next_sample_slow(sample.p(), max, size, Ptr::to(&mut rt::scoped(UnorderedSetUsize::new()).0));
    } else {
        rng.next_sample(sample.p(), max, size);
    }
    let _sample = rt::guard(sample.p());
    check_sample(Ptr::to(&mut rt::scoped(vector::new_copy(sample.p())).0), max, size);
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RandomNumberGeneratorTestNextIntWithMaxValueTest {
    pub base: RandomNumberGeneratorTest,
}

rt::derives!(RandomNumberGeneratorTestNextIntWithMaxValueTest, base: RandomNumberGeneratorTest);

impl RandomNumberGeneratorTestNextIntWithMaxValueTest {
    pub unsafe fn test_body(&self) {
        rt::local!(rng = RandomNumberGenerator::construct_with_seed(*WithParamInterface::<i32>::get_param() as isize));
        let mut max: i32 = 1;
        while max <= MAX_RUNS {
            {
                let n = rng.next_int_with_max(max);
                expect_le_4!(
                    Ptr::to(&mut 0),
                    n.p(),
                    c"0",
                    c"n",
                    c"../../test/unittests/base/utils/random-number-generator-unittest.cc",
                    60
                );
                expect_lt_3!(
                    n.p(),
                    max.p(),
                    c"n",
                    c"max",
                    c"../../test/unittests/base/utils/random-number-generator-unittest.cc",
                    61
                );
            }
            max = max.wrapping_add(1);
        }
    }
}

pub static GTEST_REGISTERING_DUMMY: rt::Global<i32> = rt::Global::zeroed();

pub unsafe fn start_gtest_registering_dummy() {
    *GTEST_REGISTERING_DUMMY.p().m() = RandomNumberGeneratorTestNextIntWithMaxValueTest::add_to_registry();
}

impl RandomNumberGeneratorTestNextIntWithMaxValueTest {
    #[inline]
    pub unsafe fn destroy(&self) { RandomNumberGeneratorTest::destroy(self); }

    #[inline]
    pub unsafe fn add_to_registry() -> i32 {
        UnitTest::get_instance()
            .parameterized_test_registry()
            .get_test_suite_pattern_holder_random_number_generator_test(
                Ptr::to(
                    &mut rt::scoped(string::with_value(c"RandomNumberGeneratorTest".p(), rt::zeroed!(allocator<i8>))).0,
                ),
                Ptr::to(
                    &mut rt::scoped(CodeLocation::new(
                        Ptr::to(
                            &mut rt::scoped(string::with_value(
                                c"../../test/unittests/base/utils/random-number-generator-unittest.cc".p(),
                                rt::zeroed!(allocator<i8>),
                            ))
                            .0,
                        ),
                        56,
                    ))
                    .0,
                ),
            )
            .add_test_pattern(
                c"RandomNumberGeneratorTest".p(),
                c"NextIntWithMaxValue".p(),
                rt::new_at(
                    rt::operator_new(size_of::<TestMetaFactory<Self, i32>>()).cast::<TestMetaFactory<Self, i32>>(),
                    TestMetaFactory::<Self, i32>::new(),
                )
                .cast(),
                Ptr::to(
                    &mut rt::scoped(CodeLocation::new(
                        Ptr::to(
                            &mut rt::scoped(string::with_value(
                                c"../../test/unittests/base/utils/random-number-generator-unittest.cc".p(),
                                rt::zeroed!(allocator<i8>),
                            ))
                            .0,
                        ),
                        56,
                    ))
                    .0,
                ),
            );
        0
    }

    #[inline]
    pub unsafe fn construct(&self) {
        RandomNumberGeneratorTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(RANDOM_NUMBER_GENERATOR_TEST_NEXT_INT_WITH_MAX_VALUE_TEST_VTABLE));
        self.m().base_with_param_interface.vptr =
            Ptr::new(rt::table!(RANDOM_NUMBER_GENERATOR_TEST_NEXT_INT_WITH_MAX_VALUE_TEST_VTABLE, 1));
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
    rt::VTable<WithParamInterfaceVtable<i32>>,
)> = rt::Const::new((
    rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: RandomNumberGeneratorTestNextIntWithMaxValueTestVtable {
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
        },
    },
    rt::VTable {
        offset_to_top: -(offset_of!(
            RandomNumberGeneratorTestNextIntWithMaxValueTest,
            base.base.base_with_param_interface
        ) as isize),
        type_info: ptr::null(),
        slots: WithParamInterfaceVtable::<i32> {
            destroy: |p0| unsafe {
                Ptr::new(p0 as *mut u8)
                    .sub(offset_of!(
                        RandomNumberGeneratorTestNextIntWithMaxValueTest,
                        base.base.base_with_param_interface
                    ))
                    .cast::<RandomNumberGeneratorTestNextIntWithMaxValueTest>()
                    .destroy()
            },
            delete: |p0| unsafe {
                Ptr::new(p0 as *mut u8)
                    .sub(offset_of!(
                        RandomNumberGeneratorTestNextIntWithMaxValueTest,
                        base.base.base_with_param_interface
                    ))
                    .cast::<RandomNumberGeneratorTestNextIntWithMaxValueTest>()
                    .destroy();
                rt::operator_delete(
                    Ptr::new(p0 as *mut u8)
                        .sub(offset_of!(
                            RandomNumberGeneratorTestNextIntWithMaxValueTest,
                            base.base.base_with_param_interface
                        ))
                        .cast::<rt::c_void>(),
                );
            },
            _of: PhantomData,
        },
    },
));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RandomNumberGeneratorTestNextBooleanReturnsFalseOrTrueTest {
    pub base: RandomNumberGeneratorTest,
}

rt::derives!(RandomNumberGeneratorTestNextBooleanReturnsFalseOrTrueTest, base: RandomNumberGeneratorTest);

impl RandomNumberGeneratorTestNextBooleanReturnsFalseOrTrueTest {
    pub unsafe fn test_body(&self) {
        rt::local!(rng = RandomNumberGenerator::construct_with_seed(*WithParamInterface::<i32>::get_param() as isize));
        for _ in 0..MAX_RUNS {
            let b = rng.next_bool();
            expect_true_2!(
                b == false || b == true,
                c"../../test/unittests/base/utils/random-number-generator-unittest.cc",
                c"b == false || b == true",
                69
            );
        }
    }
}

pub static RANDOM_NUMBER_GENERATOR_TEST_NEXT_BOOLEAN_RETURNS_FALSE_OR_TRUE_TEST_GTEST_REGISTERING_DUMMY: rt::Global<
    i32,
> = rt::Global::zeroed();

pub unsafe fn start_random_number_generator_test_next_boolean_returns_false_or_true_test_gtest_registering_dummy() {
    *RANDOM_NUMBER_GENERATOR_TEST_NEXT_BOOLEAN_RETURNS_FALSE_OR_TRUE_TEST_GTEST_REGISTERING_DUMMY.p().m() =
        RandomNumberGeneratorTestNextBooleanReturnsFalseOrTrueTest::add_to_registry();
}

impl RandomNumberGeneratorTestNextBooleanReturnsFalseOrTrueTest {
    #[inline]
    pub unsafe fn destroy(&self) { RandomNumberGeneratorTest::destroy(self); }

    #[inline]
    pub unsafe fn add_to_registry() -> i32 {
        UnitTest::get_instance()
            .parameterized_test_registry()
            .get_test_suite_pattern_holder_random_number_generator_test(
                Ptr::to(
                    &mut rt::scoped(string::with_value(c"RandomNumberGeneratorTest".p(), rt::zeroed!(allocator<i8>))).0,
                ),
                Ptr::to(
                    &mut rt::scoped(CodeLocation::new(
                        Ptr::to(
                            &mut rt::scoped(string::with_value(
                                c"../../test/unittests/base/utils/random-number-generator-unittest.cc".p(),
                                rt::zeroed!(allocator<i8>),
                            ))
                            .0,
                        ),
                        65,
                    ))
                    .0,
                ),
            )
            .add_test_pattern(
                c"RandomNumberGeneratorTest".p(),
                c"NextBooleanReturnsFalseOrTrue".p(),
                rt::new_at(
                    rt::operator_new(size_of::<TestMetaFactory<Self, i32>>()).cast::<TestMetaFactory<Self, i32>>(),
                    TestMetaFactory::<Self, i32>::new(),
                )
                .cast(),
                Ptr::to(
                    &mut rt::scoped(CodeLocation::new(
                        Ptr::to(
                            &mut rt::scoped(string::with_value(
                                c"../../test/unittests/base/utils/random-number-generator-unittest.cc".p(),
                                rt::zeroed!(allocator<i8>),
                            ))
                            .0,
                        ),
                        65,
                    ))
                    .0,
                ),
            );
        0
    }

    #[inline]
    pub unsafe fn construct(&self) {
        RandomNumberGeneratorTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(RANDOM_NUMBER_GENERATOR_TEST_NEXT_BOOLEAN_RETURNS_FALSE_OR_TRUE_TEST_VTABLE));
        self.m().base_with_param_interface.vptr =
            Ptr::new(rt::table!(RANDOM_NUMBER_GENERATOR_TEST_NEXT_BOOLEAN_RETURNS_FALSE_OR_TRUE_TEST_VTABLE, 1));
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
    rt::VTable<WithParamInterfaceVtable<i32>>,
)> = rt::Const::new((
    rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: RandomNumberGeneratorTestNextBooleanReturnsFalseOrTrueTestVtable {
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
        },
    },
    rt::VTable {
        offset_to_top: -(offset_of!(
            RandomNumberGeneratorTestNextBooleanReturnsFalseOrTrueTest,
            base.base.base_with_param_interface
        ) as isize),
        type_info: ptr::null(),
        slots: WithParamInterfaceVtable::<i32> {
            destroy: |p0| unsafe {
                Ptr::new(p0 as *mut u8)
                    .sub(offset_of!(
                        RandomNumberGeneratorTestNextBooleanReturnsFalseOrTrueTest,
                        base.base.base_with_param_interface
                    ))
                    .cast::<RandomNumberGeneratorTestNextBooleanReturnsFalseOrTrueTest>()
                    .destroy()
            },
            delete: |p0| unsafe {
                Ptr::new(p0 as *mut u8)
                    .sub(offset_of!(
                        RandomNumberGeneratorTestNextBooleanReturnsFalseOrTrueTest,
                        base.base.base_with_param_interface
                    ))
                    .cast::<RandomNumberGeneratorTestNextBooleanReturnsFalseOrTrueTest>()
                    .destroy();
                rt::operator_delete(
                    Ptr::new(p0 as *mut u8)
                        .sub(offset_of!(
                            RandomNumberGeneratorTestNextBooleanReturnsFalseOrTrueTest,
                            base.base.base_with_param_interface
                        ))
                        .cast::<rt::c_void>(),
                );
            },
            _of: PhantomData,
        },
    },
));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RandomNumberGeneratorTestNextDoubleReturnsValueBetween0And1Test {
    pub base: RandomNumberGeneratorTest,
}

rt::derives!(RandomNumberGeneratorTestNextDoubleReturnsValueBetween0And1Test, base: RandomNumberGeneratorTest);

impl RandomNumberGeneratorTestNextDoubleReturnsValueBetween0And1Test {
    pub unsafe fn test_body(&self) {
        rt::local!(rng = RandomNumberGenerator::construct_with_seed(*WithParamInterface::<i32>::get_param() as isize));
        for _ in 0..MAX_RUNS {
            let d = rng.next_double();
            {
                rt::object!(AssertionResult, mut gtest_ar = cmp_helper_le_f64(c"0.0".p(), c"d".p(), Ptr::to(&mut 0.0), d.p()));
                if !gtest_ar.to_bool() {
                    rt::object!(t = Message::construct());
                    rt::object!(
                        t_2 = AssertHelper::construct(
                            TestPartResultType::NonFatalFailure,
                            c"../../test/unittests/base/utils/random-number-generator-unittest.cc".p(),
                            77,
                            gtest_ar.failure_message()
                        )
                    );
                    t_2.assign(t);
                }
            }
            rt::object!(AssertionResult, mut gtest_ar = cmp_helper_lt_f64(c"d".p(), c"1.0".p(), d.p(), Ptr::to(&mut 1.0)));
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/base/utils/random-number-generator-unittest.cc".p(),
                        78,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
    }
}

pub static RANDOM_NUMBER_GENERATOR_TEST_NEXT_DOUBLE_RETURNS_VALUE_BETWEEN0_AND1_TEST_GTEST_REGISTERING_DUMMY:
    rt::Global<i32> = rt::Global::zeroed();

pub unsafe fn start_random_number_generator_test_next_double_returns_value_between0_and1_test_gtest_registering_dummy()
{
    *RANDOM_NUMBER_GENERATOR_TEST_NEXT_DOUBLE_RETURNS_VALUE_BETWEEN0_AND1_TEST_GTEST_REGISTERING_DUMMY.p().m() =
        RandomNumberGeneratorTestNextDoubleReturnsValueBetween0And1Test::add_to_registry();
}

impl RandomNumberGeneratorTestNextDoubleReturnsValueBetween0And1Test {
    #[inline]
    pub unsafe fn destroy(&self) { RandomNumberGeneratorTest::destroy(self); }

    #[inline]
    pub unsafe fn add_to_registry() -> i32 {
        UnitTest::get_instance()
            .parameterized_test_registry()
            .get_test_suite_pattern_holder_random_number_generator_test(
                Ptr::to(
                    &mut rt::scoped(string::with_value(c"RandomNumberGeneratorTest".p(), rt::zeroed!(allocator<i8>))).0,
                ),
                Ptr::to(
                    &mut rt::scoped(CodeLocation::new(
                        Ptr::to(
                            &mut rt::scoped(string::with_value(
                                c"../../test/unittests/base/utils/random-number-generator-unittest.cc".p(),
                                rt::zeroed!(allocator<i8>),
                            ))
                            .0,
                        ),
                        73,
                    ))
                    .0,
                ),
            )
            .add_test_pattern(
                c"RandomNumberGeneratorTest".p(),
                c"NextDoubleReturnsValueBetween0And1".p(),
                rt::new_at(
                    rt::operator_new(size_of::<TestMetaFactory<Self, i32>>()).cast::<TestMetaFactory<Self, i32>>(),
                    TestMetaFactory::<Self, i32>::new(),
                )
                .cast(),
                Ptr::to(
                    &mut rt::scoped(CodeLocation::new(
                        Ptr::to(
                            &mut rt::scoped(string::with_value(
                                c"../../test/unittests/base/utils/random-number-generator-unittest.cc".p(),
                                rt::zeroed!(allocator<i8>),
                            ))
                            .0,
                        ),
                        73,
                    ))
                    .0,
                ),
            );
        0
    }

    #[inline]
    pub unsafe fn construct(&self) {
        RandomNumberGeneratorTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(RANDOM_NUMBER_GENERATOR_TEST_NEXT_DOUBLE_RETURNS_VALUE_BETWEEN0_AND1_TEST_VTABLE));
        self.m().base_with_param_interface.vptr =
            Ptr::new(rt::table!(RANDOM_NUMBER_GENERATOR_TEST_NEXT_DOUBLE_RETURNS_VALUE_BETWEEN0_AND1_TEST_VTABLE, 1));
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
    rt::VTable<WithParamInterfaceVtable<i32>>,
)> = rt::Const::new((
    rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: RandomNumberGeneratorTestNextDoubleReturnsValueBetween0And1TestVtable {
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
        },
    },
    rt::VTable {
        offset_to_top: -(offset_of!(
            RandomNumberGeneratorTestNextDoubleReturnsValueBetween0And1Test,
            base.base.base_with_param_interface
        ) as isize),
        type_info: ptr::null(),
        slots: WithParamInterfaceVtable::<i32> {
            destroy: |p0| unsafe {
                Ptr::new(p0 as *mut u8)
                    .sub(offset_of!(
                        RandomNumberGeneratorTestNextDoubleReturnsValueBetween0And1Test,
                        base.base.base_with_param_interface
                    ))
                    .cast::<RandomNumberGeneratorTestNextDoubleReturnsValueBetween0And1Test>()
                    .destroy()
            },
            delete: |p0| unsafe {
                Ptr::new(p0 as *mut u8)
                    .sub(offset_of!(
                        RandomNumberGeneratorTestNextDoubleReturnsValueBetween0And1Test,
                        base.base.base_with_param_interface
                    ))
                    .cast::<RandomNumberGeneratorTestNextDoubleReturnsValueBetween0And1Test>()
                    .destroy();
                rt::operator_delete(
                    Ptr::new(p0 as *mut u8)
                        .sub(offset_of!(
                            RandomNumberGeneratorTestNextDoubleReturnsValueBetween0And1Test,
                            base.base.base_with_param_interface
                        ))
                        .cast::<rt::c_void>(),
                );
            },
            _of: PhantomData,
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

rt::derives!(RandomNumberGeneratorNextSampleInvalidParamTest, base: Test);

impl RandomNumberGeneratorNextSampleInvalidParamTest {
    pub unsafe fn test_body(&self) {
        let mut jump: i32 = 0;
        rt::local!(rng = RandomNumberGenerator::construct_with_seed(123));
        rt::scoped!(vector<usize, allocator<usize>>, sample = vector::<usize, allocator<usize>>::new());
        loop {
            if jump == 0 && always_true() {
                let mut gtest_dt = Ptr::<DeathTest>::null();
                if {
                    rt::object!(MatcherString, t = make_death_test_matcher(c"Check failed: n <= max".p()));
                    !DeathTest::create(
                        c"sample = rng.NextSample(10, 11)".p(),
                        t,
                        c"../../test/unittests/base/utils/random-number-generator-unittest.cc".p(),
                        94,
                        gtest_dt.p(),
                    )
                } {
                    jump = 1;
                    continue;
                }
                if !gtest_dt.is_null() {
                    let _gtest_dt_ptr =
                        rt::scoped(unique_ptr::<DeathTest, default_delete<DeathTest>>::with_ptr(gtest_dt));
                    match gtest_dt.assume_role() {
                        TestRole::OVERSEE_TEST => {
                            if !gtest_dt
                                .cast::<DeathTestImpl>()
                                .passed(exited_unsuccessfully(gtest_dt.cast::<ForkingDeathTest>().wait()))
                            {
                                jump = 1;
                                continue;
                            }
                        }
                        TestRole::EXECUTE_TEST => {
                            let _gtest_sentinel = rt::scoped(ReturnSentinel::new(gtest_dt));
                            if always_true() {
                                rt::object!(vector<usize, allocator<usize>>, t = rng.next_sample(10, 11));
                                sample.assign_move(t);
                            }
                            gtest_dt.cast::<DeathTestImpl>().abort(DeathTestAbortReason::TEST_DID_NOT_DIE);
                        }
                    }
                }
            } else {
                jump = 0;
                {
                    rt::object!(t = Message::construct());
                    rt::object!(
                        t_2 = AssertHelper::construct(
                            TestPartResultType::FatalFailure,
                            c"../../test/unittests/base/utils/random-number-generator-unittest.cc".p(),
                            94,
                            DeathTest::last_message()
                        )
                    );
                    t_2.assign(t);
                }
                return;
            }
            break;
        }
    }
}

pub static TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_test_info() {
    *TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"RandomNumberGenerator".p(), rt::zeroed!(allocator<i8>))).0), c"NextSampleInvalidParam".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/base/utils/random-number-generator-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 90)).0), get_test_type_id(), SuiteApiResolver::<Test>::get_set_up_case_or_suite(c"../../test/unittests/base/utils/random-number-generator-unittest.cc".p(), 90), SuiteApiResolver::<Test>::get_tear_down_case_or_suite(c"../../test/unittests/base/utils/random-number-generator-unittest.cc".p(), 90), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrRandomNumberGeneratorNextSampleInvalidParamTest>(TestFactoryImpl::<RandomNumberGeneratorNextSampleInvalidParamTest>::new_random_number_generator_next_sample_invalid_param_test())).0).release().cast())
    };
}

impl RandomNumberGeneratorNextSampleInvalidParamTest {
    #[inline]
    pub unsafe fn construct(&self) {
        Test::construct(self);
        self.m().vptr = Ptr::new(rt::table!(RANDOM_NUMBER_GENERATOR_NEXT_SAMPLE_INVALID_PARAM_TEST_VTABLE));
        // Official release builds strip all fatal messages for saving binary size,
        // see src/base/logging.h.
    }

    #[inline]
    pub unsafe fn destroy(&self) { Test::destroy(self); }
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
    type_info: ptr::null(),
    slots: RandomNumberGeneratorNextSampleInvalidParamTestVtable {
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
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RandomNumberGeneratorNextSampleSlowInvalidParam1Test {
    pub base: Test,
}

rt::derives!(RandomNumberGeneratorNextSampleSlowInvalidParam1Test, base: Test);

impl RandomNumberGeneratorNextSampleSlowInvalidParam1Test {
    pub unsafe fn test_body(&self) {
        let mut jump: i32 = 0;
        rt::local!(rng = RandomNumberGenerator::construct_with_seed(123));
        rt::scoped!(vector<usize, allocator<usize>>, sample = vector::<usize, allocator<usize>>::new());
        loop {
            if jump == 0 && always_true() {
                let mut gtest_dt = Ptr::<DeathTest>::null();
                if {
                    rt::object!(MatcherString, t = make_death_test_matcher(c"Check failed: max - excluded.size".p()));
                    !DeathTest::create(
                        c"sample = rng.NextSampleSlow(10, 11)".p(),
                        t,
                        c"../../test/unittests/base/utils/random-number-generator-unittest.cc".p(),
                        101,
                        gtest_dt.p(),
                    )
                } {
                    jump = 1;
                    continue;
                }
                if !gtest_dt.is_null() {
                    let _gtest_dt_ptr =
                        rt::scoped(unique_ptr::<DeathTest, default_delete<DeathTest>>::with_ptr(gtest_dt));
                    match gtest_dt.assume_role() {
                        TestRole::OVERSEE_TEST => {
                            if !gtest_dt
                                .cast::<DeathTestImpl>()
                                .passed(exited_unsuccessfully(gtest_dt.cast::<ForkingDeathTest>().wait()))
                            {
                                jump = 1;
                                continue;
                            }
                        }
                        TestRole::EXECUTE_TEST => {
                            let _gtest_sentinel = rt::scoped(ReturnSentinel::new(gtest_dt));
                            if always_true() {
                                rt::scoped!(UnorderedSetUsize, t = UnorderedSetUsize::new());
                                rt::object!(vector<usize, allocator<usize>>, t_2 = rng.next_sample_slow(10, 11, t.p()));
                                sample.assign_move(t_2);
                            }
                            gtest_dt.cast::<DeathTestImpl>().abort(DeathTestAbortReason::TEST_DID_NOT_DIE);
                        }
                    }
                }
            } else {
                jump = 0;
                {
                    rt::object!(t = Message::construct());
                    rt::object!(
                        t_2 = AssertHelper::construct(
                            TestPartResultType::FatalFailure,
                            c"../../test/unittests/base/utils/random-number-generator-unittest.cc".p(),
                            101,
                            DeathTest::last_message()
                        )
                    );
                    t_2.assign(t);
                }
                return;
            }
            break;
        }
    }
}

pub static RANDOM_NUMBER_GENERATOR_NEXT_SAMPLE_SLOW_INVALID_PARAM1_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_random_number_generator_next_sample_slow_invalid_param1_test_test_info() {
    *RANDOM_NUMBER_GENERATOR_NEXT_SAMPLE_SLOW_INVALID_PARAM1_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"RandomNumberGenerator".p(), rt::zeroed!(allocator<i8>))).0), c"NextSampleSlowInvalidParam1".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/base/utils/random-number-generator-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 97)).0), get_test_type_id(), SuiteApiResolver::<Test>::get_set_up_case_or_suite(c"../../test/unittests/base/utils/random-number-generator-unittest.cc".p(), 97), SuiteApiResolver::<Test>::get_tear_down_case_or_suite(c"../../test/unittests/base/utils/random-number-generator-unittest.cc".p(), 97), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrRandomNumberGeneratorNextSampleSlowInvalidParam1Test>(TestFactoryImpl::<RandomNumberGeneratorNextSampleSlowInvalidParam1Test>::new_random_number_generator_next_sample_slow_invalid_param1_test())).0).release().cast())
    };
}

impl RandomNumberGeneratorNextSampleSlowInvalidParam1Test {
    #[inline]
    pub unsafe fn construct(&self) {
        Test::construct(self);
        self.m().vptr = Ptr::new(rt::table!(RANDOM_NUMBER_GENERATOR_NEXT_SAMPLE_SLOW_INVALID_PARAM1_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { Test::destroy(self); }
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
    type_info: ptr::null(),
    slots: RandomNumberGeneratorNextSampleSlowInvalidParam1TestVtable {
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
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RandomNumberGeneratorNextSampleSlowInvalidParam2Test {
    pub base: Test,
}

rt::derives!(RandomNumberGeneratorNextSampleSlowInvalidParam2Test, base: Test);

impl RandomNumberGeneratorNextSampleSlowInvalidParam2Test {
    pub unsafe fn test_body(&self) {
        let mut jump: i32 = 0;
        rt::local!(rng = RandomNumberGenerator::construct_with_seed(123));
        rt::scoped!(vector<usize, allocator<usize>>, sample = vector::<usize, allocator<usize>>::new());
        loop {
            if jump == 0 && always_true() {
                let mut gtest_dt = Ptr::<DeathTest>::null();
                if {
                    rt::object!(MatcherString, t = make_death_test_matcher(c"Check failed: max - excluded.size".p()));
                    !DeathTest::create(
                        c"sample = rng.NextSampleSlow(5, 3, {0, 2, 3})".p(),
                        t,
                        c"../../test/unittests/base/utils/random-number-generator-unittest.cc".p(),
                        108,
                        gtest_dt.p(),
                    )
                } {
                    jump = 1;
                    continue;
                }
                if !gtest_dt.is_null() {
                    let _gtest_dt_ptr =
                        rt::scoped(unique_ptr::<DeathTest, default_delete<DeathTest>>::with_ptr(gtest_dt));
                    match gtest_dt.assume_role() {
                        TestRole::OVERSEE_TEST => {
                            if !gtest_dt
                                .cast::<DeathTestImpl>()
                                .passed(exited_unsuccessfully(gtest_dt.cast::<ForkingDeathTest>().wait()))
                            {
                                jump = 1;
                                continue;
                            }
                        }
                        TestRole::EXECUTE_TEST => {
                            let _gtest_sentinel = rt::scoped(ReturnSentinel::new(gtest_dt));
                            if always_true() {
                                let mut t = rt::room!([usize; 3]);
                                rt::object!(
                                    t_3 = UnorderedSetUsize::construct(initializer_list::<usize>::of({
                                        t = [0, 2, 3];
                                        t.p().raw()
                                    }))
                                );
                                rt::object!(vector<usize, allocator<usize>>, t_2 = rng.next_sample_slow(5, 3, t_3));
                                sample.assign_move(t_2);
                            }
                            gtest_dt.cast::<DeathTestImpl>().abort(DeathTestAbortReason::TEST_DID_NOT_DIE);
                        }
                    }
                }
            } else {
                jump = 0;
                {
                    rt::object!(t = Message::construct());
                    rt::object!(
                        t_2 = AssertHelper::construct(
                            TestPartResultType::FatalFailure,
                            c"../../test/unittests/base/utils/random-number-generator-unittest.cc".p(),
                            108,
                            DeathTest::last_message()
                        )
                    );
                    t_2.assign(t);
                }
                return;
            }
            break;
        }
    }
}

pub static RANDOM_NUMBER_GENERATOR_NEXT_SAMPLE_SLOW_INVALID_PARAM2_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_random_number_generator_next_sample_slow_invalid_param2_test_test_info() {
    *RANDOM_NUMBER_GENERATOR_NEXT_SAMPLE_SLOW_INVALID_PARAM2_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"RandomNumberGenerator".p(), rt::zeroed!(allocator<i8>))).0), c"NextSampleSlowInvalidParam2".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/base/utils/random-number-generator-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 104)).0), get_test_type_id(), SuiteApiResolver::<Test>::get_set_up_case_or_suite(c"../../test/unittests/base/utils/random-number-generator-unittest.cc".p(), 104), SuiteApiResolver::<Test>::get_tear_down_case_or_suite(c"../../test/unittests/base/utils/random-number-generator-unittest.cc".p(), 104), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrRandomNumberGeneratorNextSampleSlowInvalidParam2Test>(TestFactoryImpl::<RandomNumberGeneratorNextSampleSlowInvalidParam2Test>::new_random_number_generator_next_sample_slow_invalid_param2_test())).0).release().cast())
    };
}

impl RandomNumberGeneratorNextSampleSlowInvalidParam2Test {
    #[inline]
    pub unsafe fn construct(&self) {
        Test::construct(self);
        self.m().vptr = Ptr::new(rt::table!(RANDOM_NUMBER_GENERATOR_NEXT_SAMPLE_SLOW_INVALID_PARAM2_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { Test::destroy(self); }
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
    type_info: ptr::null(),
    slots: RandomNumberGeneratorNextSampleSlowInvalidParam2TestVtable {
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
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RandomNumberGeneratorTestNextSample0Test {
    pub base: RandomNumberGeneratorTest,
}

rt::derives!(RandomNumberGeneratorTestNextSample0Test, base: RandomNumberGeneratorTest);

impl RandomNumberGeneratorTestNextSample0Test {
    pub unsafe fn test_body(&self) {
        let m: usize = 1;
        rt::local!(rng = RandomNumberGenerator::construct_with_seed(*WithParamInterface::<i32>::get_param() as isize));
        test_next_sample(rng, m, 0, false);
    }
}

pub static RANDOM_NUMBER_GENERATOR_TEST_NEXT_SAMPLE0_TEST_GTEST_REGISTERING_DUMMY: rt::Global<i32> =
    rt::Global::zeroed();

pub unsafe fn start_random_number_generator_test_next_sample0_test_gtest_registering_dummy() {
    *RANDOM_NUMBER_GENERATOR_TEST_NEXT_SAMPLE0_TEST_GTEST_REGISTERING_DUMMY.p().m() =
        RandomNumberGeneratorTestNextSample0Test::add_to_registry();
}

impl RandomNumberGeneratorTestNextSample0Test {
    #[inline]
    pub unsafe fn destroy(&self) { RandomNumberGeneratorTest::destroy(self); }

    #[inline]
    pub unsafe fn add_to_registry() -> i32 {
        UnitTest::get_instance()
            .parameterized_test_registry()
            .get_test_suite_pattern_holder_random_number_generator_test(
                Ptr::to(
                    &mut rt::scoped(string::with_value(c"RandomNumberGeneratorTest".p(), rt::zeroed!(allocator<i8>))).0,
                ),
                Ptr::to(
                    &mut rt::scoped(CodeLocation::new(
                        Ptr::to(
                            &mut rt::scoped(string::with_value(
                                c"../../test/unittests/base/utils/random-number-generator-unittest.cc".p(),
                                rt::zeroed!(allocator<i8>),
                            ))
                            .0,
                        ),
                        113,
                    ))
                    .0,
                ),
            )
            .add_test_pattern(
                c"RandomNumberGeneratorTest".p(),
                c"NextSample0".p(),
                rt::new_at(
                    rt::operator_new(size_of::<TestMetaFactory<Self, i32>>()).cast::<TestMetaFactory<Self, i32>>(),
                    TestMetaFactory::<Self, i32>::new(),
                )
                .cast(),
                Ptr::to(
                    &mut rt::scoped(CodeLocation::new(
                        Ptr::to(
                            &mut rt::scoped(string::with_value(
                                c"../../test/unittests/base/utils/random-number-generator-unittest.cc".p(),
                                rt::zeroed!(allocator<i8>),
                            ))
                            .0,
                        ),
                        113,
                    ))
                    .0,
                ),
            );
        0
    }

    #[inline]
    pub unsafe fn construct(&self) {
        RandomNumberGeneratorTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(RANDOM_NUMBER_GENERATOR_TEST_NEXT_SAMPLE0_TEST_VTABLE));
        self.m().base_with_param_interface.vptr =
            Ptr::new(rt::table!(RANDOM_NUMBER_GENERATOR_TEST_NEXT_SAMPLE0_TEST_VTABLE, 1));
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
    rt::VTable<WithParamInterfaceVtable<i32>>,
)> = rt::Const::new((
    rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: RandomNumberGeneratorTestNextSample0TestVtable {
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
        },
    },
    rt::VTable {
        offset_to_top: -(offset_of!(RandomNumberGeneratorTestNextSample0Test, base.base.base_with_param_interface)
            as isize),
        type_info: ptr::null(),
        slots: WithParamInterfaceVtable::<i32> {
            destroy: |p0| unsafe {
                Ptr::new(p0 as *mut u8)
                    .sub(offset_of!(RandomNumberGeneratorTestNextSample0Test, base.base.base_with_param_interface))
                    .cast::<RandomNumberGeneratorTestNextSample0Test>()
                    .destroy()
            },
            delete: |p0| unsafe {
                Ptr::new(p0 as *mut u8)
                    .sub(offset_of!(RandomNumberGeneratorTestNextSample0Test, base.base.base_with_param_interface))
                    .cast::<RandomNumberGeneratorTestNextSample0Test>()
                    .destroy();
                rt::operator_delete(
                    Ptr::new(p0 as *mut u8)
                        .sub(offset_of!(RandomNumberGeneratorTestNextSample0Test, base.base.base_with_param_interface))
                        .cast::<rt::c_void>(),
                );
            },
            _of: PhantomData,
        },
    },
));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RandomNumberGeneratorTestNextSampleSlow0Test {
    pub base: RandomNumberGeneratorTest,
}

rt::derives!(RandomNumberGeneratorTestNextSampleSlow0Test, base: RandomNumberGeneratorTest);

impl RandomNumberGeneratorTestNextSampleSlow0Test {
    pub unsafe fn test_body(&self) {
        let m: usize = 1;
        rt::local!(rng = RandomNumberGenerator::construct_with_seed(*WithParamInterface::<i32>::get_param() as isize));
        test_next_sample(rng, m, 0, true);
    }
}

pub static RANDOM_NUMBER_GENERATOR_TEST_NEXT_SAMPLE_SLOW0_TEST_GTEST_REGISTERING_DUMMY: rt::Global<i32> =
    rt::Global::zeroed();

pub unsafe fn start_random_number_generator_test_next_sample_slow0_test_gtest_registering_dummy() {
    *RANDOM_NUMBER_GENERATOR_TEST_NEXT_SAMPLE_SLOW0_TEST_GTEST_REGISTERING_DUMMY.p().m() =
        RandomNumberGeneratorTestNextSampleSlow0Test::add_to_registry();
}

impl RandomNumberGeneratorTestNextSampleSlow0Test {
    #[inline]
    pub unsafe fn destroy(&self) { RandomNumberGeneratorTest::destroy(self); }

    #[inline]
    pub unsafe fn add_to_registry() -> i32 {
        UnitTest::get_instance()
            .parameterized_test_registry()
            .get_test_suite_pattern_holder_random_number_generator_test(
                Ptr::to(
                    &mut rt::scoped(string::with_value(c"RandomNumberGeneratorTest".p(), rt::zeroed!(allocator<i8>))).0,
                ),
                Ptr::to(
                    &mut rt::scoped(CodeLocation::new(
                        Ptr::to(
                            &mut rt::scoped(string::with_value(
                                c"../../test/unittests/base/utils/random-number-generator-unittest.cc".p(),
                                rt::zeroed!(allocator<i8>),
                            ))
                            .0,
                        ),
                        120,
                    ))
                    .0,
                ),
            )
            .add_test_pattern(
                c"RandomNumberGeneratorTest".p(),
                c"NextSampleSlow0".p(),
                rt::new_at(
                    rt::operator_new(size_of::<TestMetaFactory<Self, i32>>()).cast::<TestMetaFactory<Self, i32>>(),
                    TestMetaFactory::<Self, i32>::new(),
                )
                .cast(),
                Ptr::to(
                    &mut rt::scoped(CodeLocation::new(
                        Ptr::to(
                            &mut rt::scoped(string::with_value(
                                c"../../test/unittests/base/utils/random-number-generator-unittest.cc".p(),
                                rt::zeroed!(allocator<i8>),
                            ))
                            .0,
                        ),
                        120,
                    ))
                    .0,
                ),
            );
        0
    }

    #[inline]
    pub unsafe fn construct(&self) {
        RandomNumberGeneratorTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(RANDOM_NUMBER_GENERATOR_TEST_NEXT_SAMPLE_SLOW0_TEST_VTABLE));
        self.m().base_with_param_interface.vptr =
            Ptr::new(rt::table!(RANDOM_NUMBER_GENERATOR_TEST_NEXT_SAMPLE_SLOW0_TEST_VTABLE, 1));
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
    rt::VTable<WithParamInterfaceVtable<i32>>,
)> = rt::Const::new((
    rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: RandomNumberGeneratorTestNextSampleSlow0TestVtable {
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
        },
    },
    rt::VTable {
        offset_to_top: -(offset_of!(RandomNumberGeneratorTestNextSampleSlow0Test, base.base.base_with_param_interface)
            as isize),
        type_info: ptr::null(),
        slots: WithParamInterfaceVtable::<i32> {
            destroy: |p0| unsafe {
                Ptr::new(p0 as *mut u8)
                    .sub(offset_of!(RandomNumberGeneratorTestNextSampleSlow0Test, base.base.base_with_param_interface))
                    .cast::<RandomNumberGeneratorTestNextSampleSlow0Test>()
                    .destroy()
            },
            delete: |p0| unsafe {
                Ptr::new(p0 as *mut u8)
                    .sub(offset_of!(RandomNumberGeneratorTestNextSampleSlow0Test, base.base.base_with_param_interface))
                    .cast::<RandomNumberGeneratorTestNextSampleSlow0Test>()
                    .destroy();
                rt::operator_delete(
                    Ptr::new(p0 as *mut u8)
                        .sub(offset_of!(
                            RandomNumberGeneratorTestNextSampleSlow0Test,
                            base.base.base_with_param_interface
                        ))
                        .cast::<rt::c_void>(),
                );
            },
            _of: PhantomData,
        },
    },
));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RandomNumberGeneratorTestNextSample1Test {
    pub base: RandomNumberGeneratorTest,
}

rt::derives!(RandomNumberGeneratorTestNextSample1Test, base: RandomNumberGeneratorTest);

impl RandomNumberGeneratorTestNextSample1Test {
    pub unsafe fn test_body(&self) {
        let m: usize = 10;
        rt::local!(rng = RandomNumberGenerator::construct_with_seed(*WithParamInterface::<i32>::get_param() as isize));
        for _ in 0..MAX_RUNS {
            test_next_sample(rng, m, 1, false);
        }
    }
}

pub static RANDOM_NUMBER_GENERATOR_TEST_NEXT_SAMPLE1_TEST_GTEST_REGISTERING_DUMMY: rt::Global<i32> =
    rt::Global::zeroed();

pub unsafe fn start_random_number_generator_test_next_sample1_test_gtest_registering_dummy() {
    *RANDOM_NUMBER_GENERATOR_TEST_NEXT_SAMPLE1_TEST_GTEST_REGISTERING_DUMMY.p().m() =
        RandomNumberGeneratorTestNextSample1Test::add_to_registry();
}

impl RandomNumberGeneratorTestNextSample1Test {
    #[inline]
    pub unsafe fn destroy(&self) { RandomNumberGeneratorTest::destroy(self); }

    #[inline]
    pub unsafe fn add_to_registry() -> i32 {
        UnitTest::get_instance()
            .parameterized_test_registry()
            .get_test_suite_pattern_holder_random_number_generator_test(
                Ptr::to(
                    &mut rt::scoped(string::with_value(c"RandomNumberGeneratorTest".p(), rt::zeroed!(allocator<i8>))).0,
                ),
                Ptr::to(
                    &mut rt::scoped(CodeLocation::new(
                        Ptr::to(
                            &mut rt::scoped(string::with_value(
                                c"../../test/unittests/base/utils/random-number-generator-unittest.cc".p(),
                                rt::zeroed!(allocator<i8>),
                            ))
                            .0,
                        ),
                        127,
                    ))
                    .0,
                ),
            )
            .add_test_pattern(
                c"RandomNumberGeneratorTest".p(),
                c"NextSample1".p(),
                rt::new_at(
                    rt::operator_new(size_of::<TestMetaFactory<Self, i32>>()).cast::<TestMetaFactory<Self, i32>>(),
                    TestMetaFactory::<Self, i32>::new(),
                )
                .cast(),
                Ptr::to(
                    &mut rt::scoped(CodeLocation::new(
                        Ptr::to(
                            &mut rt::scoped(string::with_value(
                                c"../../test/unittests/base/utils/random-number-generator-unittest.cc".p(),
                                rt::zeroed!(allocator<i8>),
                            ))
                            .0,
                        ),
                        127,
                    ))
                    .0,
                ),
            );
        0
    }

    #[inline]
    pub unsafe fn construct(&self) {
        RandomNumberGeneratorTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(RANDOM_NUMBER_GENERATOR_TEST_NEXT_SAMPLE1_TEST_VTABLE));
        self.m().base_with_param_interface.vptr =
            Ptr::new(rt::table!(RANDOM_NUMBER_GENERATOR_TEST_NEXT_SAMPLE1_TEST_VTABLE, 1));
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
    rt::VTable<WithParamInterfaceVtable<i32>>,
)> = rt::Const::new((
    rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: RandomNumberGeneratorTestNextSample1TestVtable {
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
        },
    },
    rt::VTable {
        offset_to_top: -(offset_of!(RandomNumberGeneratorTestNextSample1Test, base.base.base_with_param_interface)
            as isize),
        type_info: ptr::null(),
        slots: WithParamInterfaceVtable::<i32> {
            destroy: |p0| unsafe {
                Ptr::new(p0 as *mut u8)
                    .sub(offset_of!(RandomNumberGeneratorTestNextSample1Test, base.base.base_with_param_interface))
                    .cast::<RandomNumberGeneratorTestNextSample1Test>()
                    .destroy()
            },
            delete: |p0| unsafe {
                Ptr::new(p0 as *mut u8)
                    .sub(offset_of!(RandomNumberGeneratorTestNextSample1Test, base.base.base_with_param_interface))
                    .cast::<RandomNumberGeneratorTestNextSample1Test>()
                    .destroy();
                rt::operator_delete(
                    Ptr::new(p0 as *mut u8)
                        .sub(offset_of!(RandomNumberGeneratorTestNextSample1Test, base.base.base_with_param_interface))
                        .cast::<rt::c_void>(),
                );
            },
            _of: PhantomData,
        },
    },
));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RandomNumberGeneratorTestNextSampleSlow1Test {
    pub base: RandomNumberGeneratorTest,
}

rt::derives!(RandomNumberGeneratorTestNextSampleSlow1Test, base: RandomNumberGeneratorTest);

impl RandomNumberGeneratorTestNextSampleSlow1Test {
    pub unsafe fn test_body(&self) {
        let m: usize = 10;
        rt::local!(rng = RandomNumberGenerator::construct_with_seed(*WithParamInterface::<i32>::get_param() as isize));
        for _ in 0..MAX_RUNS {
            test_next_sample(rng, m, 1, true);
        }
    }
}

pub static RANDOM_NUMBER_GENERATOR_TEST_NEXT_SAMPLE_SLOW1_TEST_GTEST_REGISTERING_DUMMY: rt::Global<i32> =
    rt::Global::zeroed();

pub unsafe fn start_random_number_generator_test_next_sample_slow1_test_gtest_registering_dummy() {
    *RANDOM_NUMBER_GENERATOR_TEST_NEXT_SAMPLE_SLOW1_TEST_GTEST_REGISTERING_DUMMY.p().m() =
        RandomNumberGeneratorTestNextSampleSlow1Test::add_to_registry();
}

impl RandomNumberGeneratorTestNextSampleSlow1Test {
    #[inline]
    pub unsafe fn destroy(&self) { RandomNumberGeneratorTest::destroy(self); }

    #[inline]
    pub unsafe fn add_to_registry() -> i32 {
        UnitTest::get_instance()
            .parameterized_test_registry()
            .get_test_suite_pattern_holder_random_number_generator_test(
                Ptr::to(
                    &mut rt::scoped(string::with_value(c"RandomNumberGeneratorTest".p(), rt::zeroed!(allocator<i8>))).0,
                ),
                Ptr::to(
                    &mut rt::scoped(CodeLocation::new(
                        Ptr::to(
                            &mut rt::scoped(string::with_value(
                                c"../../test/unittests/base/utils/random-number-generator-unittest.cc".p(),
                                rt::zeroed!(allocator<i8>),
                            ))
                            .0,
                        ),
                        136,
                    ))
                    .0,
                ),
            )
            .add_test_pattern(
                c"RandomNumberGeneratorTest".p(),
                c"NextSampleSlow1".p(),
                rt::new_at(
                    rt::operator_new(size_of::<TestMetaFactory<Self, i32>>()).cast::<TestMetaFactory<Self, i32>>(),
                    TestMetaFactory::<Self, i32>::new(),
                )
                .cast(),
                Ptr::to(
                    &mut rt::scoped(CodeLocation::new(
                        Ptr::to(
                            &mut rt::scoped(string::with_value(
                                c"../../test/unittests/base/utils/random-number-generator-unittest.cc".p(),
                                rt::zeroed!(allocator<i8>),
                            ))
                            .0,
                        ),
                        136,
                    ))
                    .0,
                ),
            );
        0
    }

    #[inline]
    pub unsafe fn construct(&self) {
        RandomNumberGeneratorTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(RANDOM_NUMBER_GENERATOR_TEST_NEXT_SAMPLE_SLOW1_TEST_VTABLE));
        self.m().base_with_param_interface.vptr =
            Ptr::new(rt::table!(RANDOM_NUMBER_GENERATOR_TEST_NEXT_SAMPLE_SLOW1_TEST_VTABLE, 1));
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
    rt::VTable<WithParamInterfaceVtable<i32>>,
)> = rt::Const::new((
    rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: RandomNumberGeneratorTestNextSampleSlow1TestVtable {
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
        },
    },
    rt::VTable {
        offset_to_top: -(offset_of!(RandomNumberGeneratorTestNextSampleSlow1Test, base.base.base_with_param_interface)
            as isize),
        type_info: ptr::null(),
        slots: WithParamInterfaceVtable::<i32> {
            destroy: |p0| unsafe {
                Ptr::new(p0 as *mut u8)
                    .sub(offset_of!(RandomNumberGeneratorTestNextSampleSlow1Test, base.base.base_with_param_interface))
                    .cast::<RandomNumberGeneratorTestNextSampleSlow1Test>()
                    .destroy()
            },
            delete: |p0| unsafe {
                Ptr::new(p0 as *mut u8)
                    .sub(offset_of!(RandomNumberGeneratorTestNextSampleSlow1Test, base.base.base_with_param_interface))
                    .cast::<RandomNumberGeneratorTestNextSampleSlow1Test>()
                    .destroy();
                rt::operator_delete(
                    Ptr::new(p0 as *mut u8)
                        .sub(offset_of!(
                            RandomNumberGeneratorTestNextSampleSlow1Test,
                            base.base.base_with_param_interface
                        ))
                        .cast::<rt::c_void>(),
                );
            },
            _of: PhantomData,
        },
    },
));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RandomNumberGeneratorTestNextSampleMaxTest {
    pub base: RandomNumberGeneratorTest,
}

rt::derives!(RandomNumberGeneratorTestNextSampleMaxTest, base: RandomNumberGeneratorTest);

impl RandomNumberGeneratorTestNextSampleMaxTest {
    pub unsafe fn test_body(&self) {
        let m: usize = 10;
        rt::local!(rng = RandomNumberGenerator::construct_with_seed(*WithParamInterface::<i32>::get_param() as isize));
        for _ in 0..MAX_RUNS {
            test_next_sample(rng, m, m, false);
        }
    }
}

pub static RANDOM_NUMBER_GENERATOR_TEST_NEXT_SAMPLE_MAX_TEST_GTEST_REGISTERING_DUMMY: rt::Global<i32> =
    rt::Global::zeroed();

pub unsafe fn start_random_number_generator_test_next_sample_max_test_gtest_registering_dummy() {
    *RANDOM_NUMBER_GENERATOR_TEST_NEXT_SAMPLE_MAX_TEST_GTEST_REGISTERING_DUMMY.p().m() =
        RandomNumberGeneratorTestNextSampleMaxTest::add_to_registry();
}

impl RandomNumberGeneratorTestNextSampleMaxTest {
    #[inline]
    pub unsafe fn destroy(&self) { RandomNumberGeneratorTest::destroy(self); }

    #[inline]
    pub unsafe fn add_to_registry() -> i32 {
        UnitTest::get_instance()
            .parameterized_test_registry()
            .get_test_suite_pattern_holder_random_number_generator_test(
                Ptr::to(
                    &mut rt::scoped(string::with_value(c"RandomNumberGeneratorTest".p(), rt::zeroed!(allocator<i8>))).0,
                ),
                Ptr::to(
                    &mut rt::scoped(CodeLocation::new(
                        Ptr::to(
                            &mut rt::scoped(string::with_value(
                                c"../../test/unittests/base/utils/random-number-generator-unittest.cc".p(),
                                rt::zeroed!(allocator<i8>),
                            ))
                            .0,
                        ),
                        145,
                    ))
                    .0,
                ),
            )
            .add_test_pattern(
                c"RandomNumberGeneratorTest".p(),
                c"NextSampleMax".p(),
                rt::new_at(
                    rt::operator_new(size_of::<TestMetaFactory<Self, i32>>()).cast::<TestMetaFactory<Self, i32>>(),
                    TestMetaFactory::<Self, i32>::new(),
                )
                .cast(),
                Ptr::to(
                    &mut rt::scoped(CodeLocation::new(
                        Ptr::to(
                            &mut rt::scoped(string::with_value(
                                c"../../test/unittests/base/utils/random-number-generator-unittest.cc".p(),
                                rt::zeroed!(allocator<i8>),
                            ))
                            .0,
                        ),
                        145,
                    ))
                    .0,
                ),
            );
        0
    }

    #[inline]
    pub unsafe fn construct(&self) {
        RandomNumberGeneratorTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(RANDOM_NUMBER_GENERATOR_TEST_NEXT_SAMPLE_MAX_TEST_VTABLE));
        self.m().base_with_param_interface.vptr =
            Ptr::new(rt::table!(RANDOM_NUMBER_GENERATOR_TEST_NEXT_SAMPLE_MAX_TEST_VTABLE, 1));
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
    rt::VTable<WithParamInterfaceVtable<i32>>,
)> = rt::Const::new((
    rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: RandomNumberGeneratorTestNextSampleMaxTestVtable {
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
        },
    },
    rt::VTable {
        offset_to_top: -(offset_of!(RandomNumberGeneratorTestNextSampleMaxTest, base.base.base_with_param_interface)
            as isize),
        type_info: ptr::null(),
        slots: WithParamInterfaceVtable::<i32> {
            destroy: |p0| unsafe {
                Ptr::new(p0 as *mut u8)
                    .sub(offset_of!(RandomNumberGeneratorTestNextSampleMaxTest, base.base.base_with_param_interface))
                    .cast::<RandomNumberGeneratorTestNextSampleMaxTest>()
                    .destroy()
            },
            delete: |p0| unsafe {
                Ptr::new(p0 as *mut u8)
                    .sub(offset_of!(RandomNumberGeneratorTestNextSampleMaxTest, base.base.base_with_param_interface))
                    .cast::<RandomNumberGeneratorTestNextSampleMaxTest>()
                    .destroy();
                rt::operator_delete(
                    Ptr::new(p0 as *mut u8)
                        .sub(offset_of!(
                            RandomNumberGeneratorTestNextSampleMaxTest,
                            base.base.base_with_param_interface
                        ))
                        .cast::<rt::c_void>(),
                );
            },
            _of: PhantomData,
        },
    },
));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RandomNumberGeneratorTestNextSampleSlowMaxTest {
    pub base: RandomNumberGeneratorTest,
}

rt::derives!(RandomNumberGeneratorTestNextSampleSlowMaxTest, base: RandomNumberGeneratorTest);

impl RandomNumberGeneratorTestNextSampleSlowMaxTest {
    pub unsafe fn test_body(&self) {
        let m: usize = 10;
        rt::local!(rng = RandomNumberGenerator::construct_with_seed(*WithParamInterface::<i32>::get_param() as isize));
        for _ in 0..MAX_RUNS {
            test_next_sample(rng, m, m, true);
        }
    }
}

pub static RANDOM_NUMBER_GENERATOR_TEST_NEXT_SAMPLE_SLOW_MAX_TEST_GTEST_REGISTERING_DUMMY: rt::Global<i32> =
    rt::Global::zeroed();

pub unsafe fn start_random_number_generator_test_next_sample_slow_max_test_gtest_registering_dummy() {
    *RANDOM_NUMBER_GENERATOR_TEST_NEXT_SAMPLE_SLOW_MAX_TEST_GTEST_REGISTERING_DUMMY.p().m() =
        RandomNumberGeneratorTestNextSampleSlowMaxTest::add_to_registry();
}

impl RandomNumberGeneratorTestNextSampleSlowMaxTest {
    #[inline]
    pub unsafe fn destroy(&self) { RandomNumberGeneratorTest::destroy(self); }

    #[inline]
    pub unsafe fn add_to_registry() -> i32 {
        UnitTest::get_instance()
            .parameterized_test_registry()
            .get_test_suite_pattern_holder_random_number_generator_test(
                Ptr::to(
                    &mut rt::scoped(string::with_value(c"RandomNumberGeneratorTest".p(), rt::zeroed!(allocator<i8>))).0,
                ),
                Ptr::to(
                    &mut rt::scoped(CodeLocation::new(
                        Ptr::to(
                            &mut rt::scoped(string::with_value(
                                c"../../test/unittests/base/utils/random-number-generator-unittest.cc".p(),
                                rt::zeroed!(allocator<i8>),
                            ))
                            .0,
                        ),
                        154,
                    ))
                    .0,
                ),
            )
            .add_test_pattern(
                c"RandomNumberGeneratorTest".p(),
                c"NextSampleSlowMax".p(),
                rt::new_at(
                    rt::operator_new(size_of::<TestMetaFactory<Self, i32>>()).cast::<TestMetaFactory<Self, i32>>(),
                    TestMetaFactory::<Self, i32>::new(),
                )
                .cast(),
                Ptr::to(
                    &mut rt::scoped(CodeLocation::new(
                        Ptr::to(
                            &mut rt::scoped(string::with_value(
                                c"../../test/unittests/base/utils/random-number-generator-unittest.cc".p(),
                                rt::zeroed!(allocator<i8>),
                            ))
                            .0,
                        ),
                        154,
                    ))
                    .0,
                ),
            );
        0
    }

    #[inline]
    pub unsafe fn construct(&self) {
        RandomNumberGeneratorTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(RANDOM_NUMBER_GENERATOR_TEST_NEXT_SAMPLE_SLOW_MAX_TEST_VTABLE));
        self.m().base_with_param_interface.vptr =
            Ptr::new(rt::table!(RANDOM_NUMBER_GENERATOR_TEST_NEXT_SAMPLE_SLOW_MAX_TEST_VTABLE, 1));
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
    rt::VTable<WithParamInterfaceVtable<i32>>,
)> = rt::Const::new((
    rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: RandomNumberGeneratorTestNextSampleSlowMaxTestVtable {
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
        },
    },
    rt::VTable {
        offset_to_top: -(offset_of!(RandomNumberGeneratorTestNextSampleSlowMaxTest, base.base.base_with_param_interface)
            as isize),
        type_info: ptr::null(),
        slots: WithParamInterfaceVtable::<i32> {
            destroy: |p0| unsafe {
                Ptr::new(p0 as *mut u8)
                    .sub(offset_of!(
                        RandomNumberGeneratorTestNextSampleSlowMaxTest,
                        base.base.base_with_param_interface
                    ))
                    .cast::<RandomNumberGeneratorTestNextSampleSlowMaxTest>()
                    .destroy()
            },
            delete: |p0| unsafe {
                Ptr::new(p0 as *mut u8)
                    .sub(offset_of!(
                        RandomNumberGeneratorTestNextSampleSlowMaxTest,
                        base.base.base_with_param_interface
                    ))
                    .cast::<RandomNumberGeneratorTestNextSampleSlowMaxTest>()
                    .destroy();
                rt::operator_delete(
                    Ptr::new(p0 as *mut u8)
                        .sub(offset_of!(
                            RandomNumberGeneratorTestNextSampleSlowMaxTest,
                            base.base.base_with_param_interface
                        ))
                        .cast::<rt::c_void>(),
                );
            },
            _of: PhantomData,
        },
    },
));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RandomNumberGeneratorTestNextSampleHalfTest {
    pub base: RandomNumberGeneratorTest,
}

rt::derives!(RandomNumberGeneratorTestNextSampleHalfTest, base: RandomNumberGeneratorTest);

impl RandomNumberGeneratorTestNextSampleHalfTest {
    pub unsafe fn test_body(&self) {
        let n: usize = 5;
        let m: usize = 10;
        rt::local!(rng = RandomNumberGenerator::construct_with_seed(*WithParamInterface::<i32>::get_param() as isize));
        for _ in 0..MAX_RUNS {
            test_next_sample(rng, m, n, false);
        }
    }
}

pub static RANDOM_NUMBER_GENERATOR_TEST_NEXT_SAMPLE_HALF_TEST_GTEST_REGISTERING_DUMMY: rt::Global<i32> =
    rt::Global::zeroed();

pub unsafe fn start_random_number_generator_test_next_sample_half_test_gtest_registering_dummy() {
    *RANDOM_NUMBER_GENERATOR_TEST_NEXT_SAMPLE_HALF_TEST_GTEST_REGISTERING_DUMMY.p().m() =
        RandomNumberGeneratorTestNextSampleHalfTest::add_to_registry();
}

impl RandomNumberGeneratorTestNextSampleHalfTest {
    #[inline]
    pub unsafe fn destroy(&self) { RandomNumberGeneratorTest::destroy(self); }

    #[inline]
    pub unsafe fn add_to_registry() -> i32 {
        UnitTest::get_instance()
            .parameterized_test_registry()
            .get_test_suite_pattern_holder_random_number_generator_test(
                Ptr::to(
                    &mut rt::scoped(string::with_value(c"RandomNumberGeneratorTest".p(), rt::zeroed!(allocator<i8>))).0,
                ),
                Ptr::to(
                    &mut rt::scoped(CodeLocation::new(
                        Ptr::to(
                            &mut rt::scoped(string::with_value(
                                c"../../test/unittests/base/utils/random-number-generator-unittest.cc".p(),
                                rt::zeroed!(allocator<i8>),
                            ))
                            .0,
                        ),
                        163,
                    ))
                    .0,
                ),
            )
            .add_test_pattern(
                c"RandomNumberGeneratorTest".p(),
                c"NextSampleHalf".p(),
                rt::new_at(
                    rt::operator_new(size_of::<TestMetaFactory<Self, i32>>()).cast::<TestMetaFactory<Self, i32>>(),
                    TestMetaFactory::<Self, i32>::new(),
                )
                .cast(),
                Ptr::to(
                    &mut rt::scoped(CodeLocation::new(
                        Ptr::to(
                            &mut rt::scoped(string::with_value(
                                c"../../test/unittests/base/utils/random-number-generator-unittest.cc".p(),
                                rt::zeroed!(allocator<i8>),
                            ))
                            .0,
                        ),
                        163,
                    ))
                    .0,
                ),
            );
        0
    }

    #[inline]
    pub unsafe fn construct(&self) {
        RandomNumberGeneratorTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(RANDOM_NUMBER_GENERATOR_TEST_NEXT_SAMPLE_HALF_TEST_VTABLE));
        self.m().base_with_param_interface.vptr =
            Ptr::new(rt::table!(RANDOM_NUMBER_GENERATOR_TEST_NEXT_SAMPLE_HALF_TEST_VTABLE, 1));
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
    rt::VTable<WithParamInterfaceVtable<i32>>,
)> = rt::Const::new((
    rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: RandomNumberGeneratorTestNextSampleHalfTestVtable {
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
        },
    },
    rt::VTable {
        offset_to_top: -(offset_of!(RandomNumberGeneratorTestNextSampleHalfTest, base.base.base_with_param_interface)
            as isize),
        type_info: ptr::null(),
        slots: WithParamInterfaceVtable::<i32> {
            destroy: |p0| unsafe {
                Ptr::new(p0 as *mut u8)
                    .sub(offset_of!(RandomNumberGeneratorTestNextSampleHalfTest, base.base.base_with_param_interface))
                    .cast::<RandomNumberGeneratorTestNextSampleHalfTest>()
                    .destroy()
            },
            delete: |p0| unsafe {
                Ptr::new(p0 as *mut u8)
                    .sub(offset_of!(RandomNumberGeneratorTestNextSampleHalfTest, base.base.base_with_param_interface))
                    .cast::<RandomNumberGeneratorTestNextSampleHalfTest>()
                    .destroy();
                rt::operator_delete(
                    Ptr::new(p0 as *mut u8)
                        .sub(offset_of!(
                            RandomNumberGeneratorTestNextSampleHalfTest,
                            base.base.base_with_param_interface
                        ))
                        .cast::<rt::c_void>(),
                );
            },
            _of: PhantomData,
        },
    },
));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RandomNumberGeneratorTestNextSampleSlowHalfTest {
    pub base: RandomNumberGeneratorTest,
}

rt::derives!(RandomNumberGeneratorTestNextSampleSlowHalfTest, base: RandomNumberGeneratorTest);

impl RandomNumberGeneratorTestNextSampleSlowHalfTest {
    pub unsafe fn test_body(&self) {
        let n: usize = 5;
        let m: usize = 10;
        rt::local!(rng = RandomNumberGenerator::construct_with_seed(*WithParamInterface::<i32>::get_param() as isize));
        for _ in 0..MAX_RUNS {
            test_next_sample(rng, m, n, true);
        }
    }
}

pub static RANDOM_NUMBER_GENERATOR_TEST_NEXT_SAMPLE_SLOW_HALF_TEST_GTEST_REGISTERING_DUMMY: rt::Global<i32> =
    rt::Global::zeroed();

pub unsafe fn start_random_number_generator_test_next_sample_slow_half_test_gtest_registering_dummy() {
    *RANDOM_NUMBER_GENERATOR_TEST_NEXT_SAMPLE_SLOW_HALF_TEST_GTEST_REGISTERING_DUMMY.p().m() =
        RandomNumberGeneratorTestNextSampleSlowHalfTest::add_to_registry();
}

impl RandomNumberGeneratorTestNextSampleSlowHalfTest {
    #[inline]
    pub unsafe fn destroy(&self) { RandomNumberGeneratorTest::destroy(self); }

    #[inline]
    pub unsafe fn add_to_registry() -> i32 {
        UnitTest::get_instance()
            .parameterized_test_registry()
            .get_test_suite_pattern_holder_random_number_generator_test(
                Ptr::to(
                    &mut rt::scoped(string::with_value(c"RandomNumberGeneratorTest".p(), rt::zeroed!(allocator<i8>))).0,
                ),
                Ptr::to(
                    &mut rt::scoped(CodeLocation::new(
                        Ptr::to(
                            &mut rt::scoped(string::with_value(
                                c"../../test/unittests/base/utils/random-number-generator-unittest.cc".p(),
                                rt::zeroed!(allocator<i8>),
                            ))
                            .0,
                        ),
                        173,
                    ))
                    .0,
                ),
            )
            .add_test_pattern(
                c"RandomNumberGeneratorTest".p(),
                c"NextSampleSlowHalf".p(),
                rt::new_at(
                    rt::operator_new(size_of::<TestMetaFactory<Self, i32>>()).cast::<TestMetaFactory<Self, i32>>(),
                    TestMetaFactory::<Self, i32>::new(),
                )
                .cast(),
                Ptr::to(
                    &mut rt::scoped(CodeLocation::new(
                        Ptr::to(
                            &mut rt::scoped(string::with_value(
                                c"../../test/unittests/base/utils/random-number-generator-unittest.cc".p(),
                                rt::zeroed!(allocator<i8>),
                            ))
                            .0,
                        ),
                        173,
                    ))
                    .0,
                ),
            );
        0
    }

    #[inline]
    pub unsafe fn construct(&self) {
        RandomNumberGeneratorTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(RANDOM_NUMBER_GENERATOR_TEST_NEXT_SAMPLE_SLOW_HALF_TEST_VTABLE));
        self.m().base_with_param_interface.vptr =
            Ptr::new(rt::table!(RANDOM_NUMBER_GENERATOR_TEST_NEXT_SAMPLE_SLOW_HALF_TEST_VTABLE, 1));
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
    rt::VTable<WithParamInterfaceVtable<i32>>,
)> = rt::Const::new((
    rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: RandomNumberGeneratorTestNextSampleSlowHalfTestVtable {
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
        },
    },
    rt::VTable {
        offset_to_top: -(offset_of!(
            RandomNumberGeneratorTestNextSampleSlowHalfTest,
            base.base.base_with_param_interface
        ) as isize),
        type_info: ptr::null(),
        slots: WithParamInterfaceVtable::<i32> {
            destroy: |p0| unsafe {
                Ptr::new(p0 as *mut u8)
                    .sub(offset_of!(
                        RandomNumberGeneratorTestNextSampleSlowHalfTest,
                        base.base.base_with_param_interface
                    ))
                    .cast::<RandomNumberGeneratorTestNextSampleSlowHalfTest>()
                    .destroy()
            },
            delete: |p0| unsafe {
                Ptr::new(p0 as *mut u8)
                    .sub(offset_of!(
                        RandomNumberGeneratorTestNextSampleSlowHalfTest,
                        base.base.base_with_param_interface
                    ))
                    .cast::<RandomNumberGeneratorTestNextSampleSlowHalfTest>()
                    .destroy();
                rt::operator_delete(
                    Ptr::new(p0 as *mut u8)
                        .sub(offset_of!(
                            RandomNumberGeneratorTestNextSampleSlowHalfTest,
                            base.base.base_with_param_interface
                        ))
                        .cast::<rt::c_void>(),
                );
            },
            _of: PhantomData,
        },
    },
));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RandomNumberGeneratorTestNextSampleMoreThanHalfTest {
    pub base: RandomNumberGeneratorTest,
}

rt::derives!(RandomNumberGeneratorTestNextSampleMoreThanHalfTest, base: RandomNumberGeneratorTest);

impl RandomNumberGeneratorTestNextSampleMoreThanHalfTest {
    pub unsafe fn test_body(&self) {
        let n: usize = 90;
        let m: usize = 100;
        rt::local!(rng = RandomNumberGenerator::construct_with_seed(*WithParamInterface::<i32>::get_param() as isize));
        for _ in 0..MAX_RUNS {
            test_next_sample(rng, m, n, false);
        }
    }
}

pub static RANDOM_NUMBER_GENERATOR_TEST_NEXT_SAMPLE_MORE_THAN_HALF_TEST_GTEST_REGISTERING_DUMMY: rt::Global<i32> =
    rt::Global::zeroed();

pub unsafe fn start_random_number_generator_test_next_sample_more_than_half_test_gtest_registering_dummy() {
    *RANDOM_NUMBER_GENERATOR_TEST_NEXT_SAMPLE_MORE_THAN_HALF_TEST_GTEST_REGISTERING_DUMMY.p().m() =
        RandomNumberGeneratorTestNextSampleMoreThanHalfTest::add_to_registry();
}

impl RandomNumberGeneratorTestNextSampleMoreThanHalfTest {
    #[inline]
    pub unsafe fn destroy(&self) { RandomNumberGeneratorTest::destroy(self); }

    #[inline]
    pub unsafe fn add_to_registry() -> i32 {
        UnitTest::get_instance()
            .parameterized_test_registry()
            .get_test_suite_pattern_holder_random_number_generator_test(
                Ptr::to(
                    &mut rt::scoped(string::with_value(c"RandomNumberGeneratorTest".p(), rt::zeroed!(allocator<i8>))).0,
                ),
                Ptr::to(
                    &mut rt::scoped(CodeLocation::new(
                        Ptr::to(
                            &mut rt::scoped(string::with_value(
                                c"../../test/unittests/base/utils/random-number-generator-unittest.cc".p(),
                                rt::zeroed!(allocator<i8>),
                            ))
                            .0,
                        ),
                        183,
                    ))
                    .0,
                ),
            )
            .add_test_pattern(
                c"RandomNumberGeneratorTest".p(),
                c"NextSampleMoreThanHalf".p(),
                rt::new_at(
                    rt::operator_new(size_of::<TestMetaFactory<Self, i32>>()).cast::<TestMetaFactory<Self, i32>>(),
                    TestMetaFactory::<Self, i32>::new(),
                )
                .cast(),
                Ptr::to(
                    &mut rt::scoped(CodeLocation::new(
                        Ptr::to(
                            &mut rt::scoped(string::with_value(
                                c"../../test/unittests/base/utils/random-number-generator-unittest.cc".p(),
                                rt::zeroed!(allocator<i8>),
                            ))
                            .0,
                        ),
                        183,
                    ))
                    .0,
                ),
            );
        0
    }

    #[inline]
    pub unsafe fn construct(&self) {
        RandomNumberGeneratorTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(RANDOM_NUMBER_GENERATOR_TEST_NEXT_SAMPLE_MORE_THAN_HALF_TEST_VTABLE));
        self.m().base_with_param_interface.vptr =
            Ptr::new(rt::table!(RANDOM_NUMBER_GENERATOR_TEST_NEXT_SAMPLE_MORE_THAN_HALF_TEST_VTABLE, 1));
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
    rt::VTable<WithParamInterfaceVtable<i32>>,
)> = rt::Const::new((
    rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: RandomNumberGeneratorTestNextSampleMoreThanHalfTestVtable {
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
        },
    },
    rt::VTable {
        offset_to_top: -(offset_of!(
            RandomNumberGeneratorTestNextSampleMoreThanHalfTest,
            base.base.base_with_param_interface
        ) as isize),
        type_info: ptr::null(),
        slots: WithParamInterfaceVtable::<i32> {
            destroy: |p0| unsafe {
                Ptr::new(p0 as *mut u8)
                    .sub(offset_of!(
                        RandomNumberGeneratorTestNextSampleMoreThanHalfTest,
                        base.base.base_with_param_interface
                    ))
                    .cast::<RandomNumberGeneratorTestNextSampleMoreThanHalfTest>()
                    .destroy()
            },
            delete: |p0| unsafe {
                Ptr::new(p0 as *mut u8)
                    .sub(offset_of!(
                        RandomNumberGeneratorTestNextSampleMoreThanHalfTest,
                        base.base.base_with_param_interface
                    ))
                    .cast::<RandomNumberGeneratorTestNextSampleMoreThanHalfTest>()
                    .destroy();
                rt::operator_delete(
                    Ptr::new(p0 as *mut u8)
                        .sub(offset_of!(
                            RandomNumberGeneratorTestNextSampleMoreThanHalfTest,
                            base.base.base_with_param_interface
                        ))
                        .cast::<rt::c_void>(),
                );
            },
            _of: PhantomData,
        },
    },
));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RandomNumberGeneratorTestNextSampleSlowMoreThanHalfTest {
    pub base: RandomNumberGeneratorTest,
}

rt::derives!(RandomNumberGeneratorTestNextSampleSlowMoreThanHalfTest, base: RandomNumberGeneratorTest);

impl RandomNumberGeneratorTestNextSampleSlowMoreThanHalfTest {
    pub unsafe fn test_body(&self) {
        let n: usize = 90;
        let m: usize = 100;
        rt::local!(rng = RandomNumberGenerator::construct_with_seed(*WithParamInterface::<i32>::get_param() as isize));
        for _ in 0..MAX_RUNS {
            test_next_sample(rng, m, n, true);
        }
    }
}

pub static RANDOM_NUMBER_GENERATOR_TEST_NEXT_SAMPLE_SLOW_MORE_THAN_HALF_TEST_GTEST_REGISTERING_DUMMY: rt::Global<i32> =
    rt::Global::zeroed();

pub unsafe fn start_random_number_generator_test_next_sample_slow_more_than_half_test_gtest_registering_dummy() {
    *RANDOM_NUMBER_GENERATOR_TEST_NEXT_SAMPLE_SLOW_MORE_THAN_HALF_TEST_GTEST_REGISTERING_DUMMY.p().m() =
        RandomNumberGeneratorTestNextSampleSlowMoreThanHalfTest::add_to_registry();
}

impl RandomNumberGeneratorTestNextSampleSlowMoreThanHalfTest {
    #[inline]
    pub unsafe fn destroy(&self) { RandomNumberGeneratorTest::destroy(self); }

    #[inline]
    pub unsafe fn add_to_registry() -> i32 {
        UnitTest::get_instance()
            .parameterized_test_registry()
            .get_test_suite_pattern_holder_random_number_generator_test(
                Ptr::to(
                    &mut rt::scoped(string::with_value(c"RandomNumberGeneratorTest".p(), rt::zeroed!(allocator<i8>))).0,
                ),
                Ptr::to(
                    &mut rt::scoped(CodeLocation::new(
                        Ptr::to(
                            &mut rt::scoped(string::with_value(
                                c"../../test/unittests/base/utils/random-number-generator-unittest.cc".p(),
                                rt::zeroed!(allocator<i8>),
                            ))
                            .0,
                        ),
                        193,
                    ))
                    .0,
                ),
            )
            .add_test_pattern(
                c"RandomNumberGeneratorTest".p(),
                c"NextSampleSlowMoreThanHalf".p(),
                rt::new_at(
                    rt::operator_new(size_of::<TestMetaFactory<Self, i32>>()).cast::<TestMetaFactory<Self, i32>>(),
                    TestMetaFactory::<Self, i32>::new(),
                )
                .cast(),
                Ptr::to(
                    &mut rt::scoped(CodeLocation::new(
                        Ptr::to(
                            &mut rt::scoped(string::with_value(
                                c"../../test/unittests/base/utils/random-number-generator-unittest.cc".p(),
                                rt::zeroed!(allocator<i8>),
                            ))
                            .0,
                        ),
                        193,
                    ))
                    .0,
                ),
            );
        0
    }

    #[inline]
    pub unsafe fn construct(&self) {
        RandomNumberGeneratorTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(RANDOM_NUMBER_GENERATOR_TEST_NEXT_SAMPLE_SLOW_MORE_THAN_HALF_TEST_VTABLE));
        self.m().base_with_param_interface.vptr =
            Ptr::new(rt::table!(RANDOM_NUMBER_GENERATOR_TEST_NEXT_SAMPLE_SLOW_MORE_THAN_HALF_TEST_VTABLE, 1));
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
    rt::VTable<WithParamInterfaceVtable<i32>>,
)> = rt::Const::new((
    rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: RandomNumberGeneratorTestNextSampleSlowMoreThanHalfTestVtable {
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
        },
    },
    rt::VTable {
        offset_to_top: -(offset_of!(
            RandomNumberGeneratorTestNextSampleSlowMoreThanHalfTest,
            base.base.base_with_param_interface
        ) as isize),
        type_info: ptr::null(),
        slots: WithParamInterfaceVtable::<i32> {
            destroy: |p0| unsafe {
                Ptr::new(p0 as *mut u8)
                    .sub(offset_of!(
                        RandomNumberGeneratorTestNextSampleSlowMoreThanHalfTest,
                        base.base.base_with_param_interface
                    ))
                    .cast::<RandomNumberGeneratorTestNextSampleSlowMoreThanHalfTest>()
                    .destroy()
            },
            delete: |p0| unsafe {
                Ptr::new(p0 as *mut u8)
                    .sub(offset_of!(
                        RandomNumberGeneratorTestNextSampleSlowMoreThanHalfTest,
                        base.base.base_with_param_interface
                    ))
                    .cast::<RandomNumberGeneratorTestNextSampleSlowMoreThanHalfTest>()
                    .destroy();
                rt::operator_delete(
                    Ptr::new(p0 as *mut u8)
                        .sub(offset_of!(
                            RandomNumberGeneratorTestNextSampleSlowMoreThanHalfTest,
                            base.base.base_with_param_interface
                        ))
                        .cast::<rt::c_void>(),
                );
            },
            _of: PhantomData,
        },
    },
));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RandomNumberGeneratorTestNextSampleLessThanHalfTest {
    pub base: RandomNumberGeneratorTest,
}

rt::derives!(RandomNumberGeneratorTestNextSampleLessThanHalfTest, base: RandomNumberGeneratorTest);

impl RandomNumberGeneratorTestNextSampleLessThanHalfTest {
    pub unsafe fn test_body(&self) {
        let n: usize = 10;
        let m: usize = 100;
        rt::local!(rng = RandomNumberGenerator::construct_with_seed(*WithParamInterface::<i32>::get_param() as isize));
        for _ in 0..MAX_RUNS {
            test_next_sample(rng, m, n, false);
        }
    }
}

pub static RANDOM_NUMBER_GENERATOR_TEST_NEXT_SAMPLE_LESS_THAN_HALF_TEST_GTEST_REGISTERING_DUMMY: rt::Global<i32> =
    rt::Global::zeroed();

pub unsafe fn start_random_number_generator_test_next_sample_less_than_half_test_gtest_registering_dummy() {
    *RANDOM_NUMBER_GENERATOR_TEST_NEXT_SAMPLE_LESS_THAN_HALF_TEST_GTEST_REGISTERING_DUMMY.p().m() =
        RandomNumberGeneratorTestNextSampleLessThanHalfTest::add_to_registry();
}

impl RandomNumberGeneratorTestNextSampleLessThanHalfTest {
    #[inline]
    pub unsafe fn destroy(&self) { RandomNumberGeneratorTest::destroy(self); }

    #[inline]
    pub unsafe fn add_to_registry() -> i32 {
        UnitTest::get_instance()
            .parameterized_test_registry()
            .get_test_suite_pattern_holder_random_number_generator_test(
                Ptr::to(
                    &mut rt::scoped(string::with_value(c"RandomNumberGeneratorTest".p(), rt::zeroed!(allocator<i8>))).0,
                ),
                Ptr::to(
                    &mut rt::scoped(CodeLocation::new(
                        Ptr::to(
                            &mut rt::scoped(string::with_value(
                                c"../../test/unittests/base/utils/random-number-generator-unittest.cc".p(),
                                rt::zeroed!(allocator<i8>),
                            ))
                            .0,
                        ),
                        203,
                    ))
                    .0,
                ),
            )
            .add_test_pattern(
                c"RandomNumberGeneratorTest".p(),
                c"NextSampleLessThanHalf".p(),
                rt::new_at(
                    rt::operator_new(size_of::<TestMetaFactory<Self, i32>>()).cast::<TestMetaFactory<Self, i32>>(),
                    TestMetaFactory::<Self, i32>::new(),
                )
                .cast(),
                Ptr::to(
                    &mut rt::scoped(CodeLocation::new(
                        Ptr::to(
                            &mut rt::scoped(string::with_value(
                                c"../../test/unittests/base/utils/random-number-generator-unittest.cc".p(),
                                rt::zeroed!(allocator<i8>),
                            ))
                            .0,
                        ),
                        203,
                    ))
                    .0,
                ),
            );
        0
    }

    #[inline]
    pub unsafe fn construct(&self) {
        RandomNumberGeneratorTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(RANDOM_NUMBER_GENERATOR_TEST_NEXT_SAMPLE_LESS_THAN_HALF_TEST_VTABLE));
        self.m().base_with_param_interface.vptr =
            Ptr::new(rt::table!(RANDOM_NUMBER_GENERATOR_TEST_NEXT_SAMPLE_LESS_THAN_HALF_TEST_VTABLE, 1));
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
    rt::VTable<WithParamInterfaceVtable<i32>>,
)> = rt::Const::new((
    rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: RandomNumberGeneratorTestNextSampleLessThanHalfTestVtable {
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
        },
    },
    rt::VTable {
        offset_to_top: -(offset_of!(
            RandomNumberGeneratorTestNextSampleLessThanHalfTest,
            base.base.base_with_param_interface
        ) as isize),
        type_info: ptr::null(),
        slots: WithParamInterfaceVtable::<i32> {
            destroy: |p0| unsafe {
                Ptr::new(p0 as *mut u8)
                    .sub(offset_of!(
                        RandomNumberGeneratorTestNextSampleLessThanHalfTest,
                        base.base.base_with_param_interface
                    ))
                    .cast::<RandomNumberGeneratorTestNextSampleLessThanHalfTest>()
                    .destroy()
            },
            delete: |p0| unsafe {
                Ptr::new(p0 as *mut u8)
                    .sub(offset_of!(
                        RandomNumberGeneratorTestNextSampleLessThanHalfTest,
                        base.base.base_with_param_interface
                    ))
                    .cast::<RandomNumberGeneratorTestNextSampleLessThanHalfTest>()
                    .destroy();
                rt::operator_delete(
                    Ptr::new(p0 as *mut u8)
                        .sub(offset_of!(
                            RandomNumberGeneratorTestNextSampleLessThanHalfTest,
                            base.base.base_with_param_interface
                        ))
                        .cast::<rt::c_void>(),
                );
            },
            _of: PhantomData,
        },
    },
));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RandomNumberGeneratorTestNextSampleSlowLessThanHalfTest {
    pub base: RandomNumberGeneratorTest,
}

rt::derives!(RandomNumberGeneratorTestNextSampleSlowLessThanHalfTest, base: RandomNumberGeneratorTest);

impl RandomNumberGeneratorTestNextSampleSlowLessThanHalfTest {
    pub unsafe fn test_body(&self) {
        let n: usize = 10;
        let m: usize = 100;
        rt::local!(rng = RandomNumberGenerator::construct_with_seed(*WithParamInterface::<i32>::get_param() as isize));
        for _ in 0..MAX_RUNS {
            test_next_sample(rng, m, n, true);
        }
    }
}

pub static RANDOM_NUMBER_GENERATOR_TEST_NEXT_SAMPLE_SLOW_LESS_THAN_HALF_TEST_GTEST_REGISTERING_DUMMY: rt::Global<i32> =
    rt::Global::zeroed();

pub unsafe fn start_random_number_generator_test_next_sample_slow_less_than_half_test_gtest_registering_dummy() {
    *RANDOM_NUMBER_GENERATOR_TEST_NEXT_SAMPLE_SLOW_LESS_THAN_HALF_TEST_GTEST_REGISTERING_DUMMY.p().m() =
        RandomNumberGeneratorTestNextSampleSlowLessThanHalfTest::add_to_registry();
}

impl RandomNumberGeneratorTestNextSampleSlowLessThanHalfTest {
    #[inline]
    pub unsafe fn destroy(&self) { RandomNumberGeneratorTest::destroy(self); }

    #[inline]
    pub unsafe fn add_to_registry() -> i32 {
        UnitTest::get_instance()
            .parameterized_test_registry()
            .get_test_suite_pattern_holder_random_number_generator_test(
                Ptr::to(
                    &mut rt::scoped(string::with_value(c"RandomNumberGeneratorTest".p(), rt::zeroed!(allocator<i8>))).0,
                ),
                Ptr::to(
                    &mut rt::scoped(CodeLocation::new(
                        Ptr::to(
                            &mut rt::scoped(string::with_value(
                                c"../../test/unittests/base/utils/random-number-generator-unittest.cc".p(),
                                rt::zeroed!(allocator<i8>),
                            ))
                            .0,
                        ),
                        213,
                    ))
                    .0,
                ),
            )
            .add_test_pattern(
                c"RandomNumberGeneratorTest".p(),
                c"NextSampleSlowLessThanHalf".p(),
                rt::new_at(
                    rt::operator_new(size_of::<TestMetaFactory<Self, i32>>()).cast::<TestMetaFactory<Self, i32>>(),
                    TestMetaFactory::<Self, i32>::new(),
                )
                .cast(),
                Ptr::to(
                    &mut rt::scoped(CodeLocation::new(
                        Ptr::to(
                            &mut rt::scoped(string::with_value(
                                c"../../test/unittests/base/utils/random-number-generator-unittest.cc".p(),
                                rt::zeroed!(allocator<i8>),
                            ))
                            .0,
                        ),
                        213,
                    ))
                    .0,
                ),
            );
        0
    }

    #[inline]
    pub unsafe fn construct(&self) {
        RandomNumberGeneratorTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(RANDOM_NUMBER_GENERATOR_TEST_NEXT_SAMPLE_SLOW_LESS_THAN_HALF_TEST_VTABLE));
        self.m().base_with_param_interface.vptr =
            Ptr::new(rt::table!(RANDOM_NUMBER_GENERATOR_TEST_NEXT_SAMPLE_SLOW_LESS_THAN_HALF_TEST_VTABLE, 1));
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
    rt::VTable<WithParamInterfaceVtable<i32>>,
)> = rt::Const::new((
    rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: RandomNumberGeneratorTestNextSampleSlowLessThanHalfTestVtable {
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
        },
    },
    rt::VTable {
        offset_to_top: -(offset_of!(
            RandomNumberGeneratorTestNextSampleSlowLessThanHalfTest,
            base.base.base_with_param_interface
        ) as isize),
        type_info: ptr::null(),
        slots: WithParamInterfaceVtable::<i32> {
            destroy: |p0| unsafe {
                Ptr::new(p0 as *mut u8)
                    .sub(offset_of!(
                        RandomNumberGeneratorTestNextSampleSlowLessThanHalfTest,
                        base.base.base_with_param_interface
                    ))
                    .cast::<RandomNumberGeneratorTestNextSampleSlowLessThanHalfTest>()
                    .destroy()
            },
            delete: |p0| unsafe {
                Ptr::new(p0 as *mut u8)
                    .sub(offset_of!(
                        RandomNumberGeneratorTestNextSampleSlowLessThanHalfTest,
                        base.base.base_with_param_interface
                    ))
                    .cast::<RandomNumberGeneratorTestNextSampleSlowLessThanHalfTest>()
                    .destroy();
                rt::operator_delete(
                    Ptr::new(p0 as *mut u8)
                        .sub(offset_of!(
                            RandomNumberGeneratorTestNextSampleSlowLessThanHalfTest,
                            base.base.base_with_param_interface
                        ))
                        .cast::<rt::c_void>(),
                );
            },
            _of: PhantomData,
        },
    },
));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RandomNumberGeneratorTestNextSampleSlowExcludedTest {
    pub base: RandomNumberGeneratorTest,
}

rt::derives!(RandomNumberGeneratorTestNextSampleSlowExcludedTest, base: RandomNumberGeneratorTest);

impl RandomNumberGeneratorTestNextSampleSlowExcludedTest {
    pub unsafe fn test_body(&self) {
        let n: usize = 2;
        let m: usize = 10;
        rt::object!(excluded = UnorderedSetUsize::construct(initializer_list::<usize>::of(&[2, 4, 5, 9])));
        rt::local!(rng = RandomNumberGenerator::construct_with_seed(*WithParamInterface::<i32>::get_param() as isize));
        for _ in 0..MAX_RUNS {
            rt::object!(vector<usize, allocator<usize>>, sample = rng.next_sample_slow(m, n, excluded));
            check_slow_sample(sample, m, n, excluded);
        }
    }
}

pub static RANDOM_NUMBER_GENERATOR_TEST_NEXT_SAMPLE_SLOW_EXCLUDED_TEST_GTEST_REGISTERING_DUMMY: rt::Global<i32> =
    rt::Global::zeroed();

pub unsafe fn start_random_number_generator_test_next_sample_slow_excluded_test_gtest_registering_dummy() {
    *RANDOM_NUMBER_GENERATOR_TEST_NEXT_SAMPLE_SLOW_EXCLUDED_TEST_GTEST_REGISTERING_DUMMY.p().m() =
        RandomNumberGeneratorTestNextSampleSlowExcludedTest::add_to_registry();
}

impl RandomNumberGeneratorTestNextSampleSlowExcludedTest {
    #[inline]
    pub unsafe fn destroy(&self) { RandomNumberGeneratorTest::destroy(self); }

    #[inline]
    pub unsafe fn add_to_registry() -> i32 {
        UnitTest::get_instance()
            .parameterized_test_registry()
            .get_test_suite_pattern_holder_random_number_generator_test(
                Ptr::to(
                    &mut rt::scoped(string::with_value(c"RandomNumberGeneratorTest".p(), rt::zeroed!(allocator<i8>))).0,
                ),
                Ptr::to(
                    &mut rt::scoped(CodeLocation::new(
                        Ptr::to(
                            &mut rt::scoped(string::with_value(
                                c"../../test/unittests/base/utils/random-number-generator-unittest.cc".p(),
                                rt::zeroed!(allocator<i8>),
                            ))
                            .0,
                        ),
                        223,
                    ))
                    .0,
                ),
            )
            .add_test_pattern(
                c"RandomNumberGeneratorTest".p(),
                c"NextSampleSlowExcluded".p(),
                rt::new_at(
                    rt::operator_new(size_of::<TestMetaFactory<Self, i32>>()).cast::<TestMetaFactory<Self, i32>>(),
                    TestMetaFactory::<Self, i32>::new(),
                )
                .cast(),
                Ptr::to(
                    &mut rt::scoped(CodeLocation::new(
                        Ptr::to(
                            &mut rt::scoped(string::with_value(
                                c"../../test/unittests/base/utils/random-number-generator-unittest.cc".p(),
                                rt::zeroed!(allocator<i8>),
                            ))
                            .0,
                        ),
                        223,
                    ))
                    .0,
                ),
            );
        0
    }

    #[inline]
    pub unsafe fn construct(&self) {
        RandomNumberGeneratorTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(RANDOM_NUMBER_GENERATOR_TEST_NEXT_SAMPLE_SLOW_EXCLUDED_TEST_VTABLE));
        self.m().base_with_param_interface.vptr =
            Ptr::new(rt::table!(RANDOM_NUMBER_GENERATOR_TEST_NEXT_SAMPLE_SLOW_EXCLUDED_TEST_VTABLE, 1));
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
    rt::VTable<WithParamInterfaceVtable<i32>>,
)> = rt::Const::new((
    rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: RandomNumberGeneratorTestNextSampleSlowExcludedTestVtable {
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
        },
    },
    rt::VTable {
        offset_to_top: -(offset_of!(
            RandomNumberGeneratorTestNextSampleSlowExcludedTest,
            base.base.base_with_param_interface
        ) as isize),
        type_info: ptr::null(),
        slots: WithParamInterfaceVtable::<i32> {
            destroy: |p0| unsafe {
                Ptr::new(p0 as *mut u8)
                    .sub(offset_of!(
                        RandomNumberGeneratorTestNextSampleSlowExcludedTest,
                        base.base.base_with_param_interface
                    ))
                    .cast::<RandomNumberGeneratorTestNextSampleSlowExcludedTest>()
                    .destroy()
            },
            delete: |p0| unsafe {
                Ptr::new(p0 as *mut u8)
                    .sub(offset_of!(
                        RandomNumberGeneratorTestNextSampleSlowExcludedTest,
                        base.base.base_with_param_interface
                    ))
                    .cast::<RandomNumberGeneratorTestNextSampleSlowExcludedTest>()
                    .destroy();
                rt::operator_delete(
                    Ptr::new(p0 as *mut u8)
                        .sub(offset_of!(
                            RandomNumberGeneratorTestNextSampleSlowExcludedTest,
                            base.base.base_with_param_interface
                        ))
                        .cast::<rt::c_void>(),
                );
            },
            _of: PhantomData,
        },
    },
));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RandomNumberGeneratorTestNextSampleSlowExcludedMax1Test {
    pub base: RandomNumberGeneratorTest,
}

rt::derives!(RandomNumberGeneratorTestNextSampleSlowExcludedMax1Test, base: RandomNumberGeneratorTest);

impl RandomNumberGeneratorTestNextSampleSlowExcludedMax1Test {
    pub unsafe fn test_body(&self) {
        let n: usize = 1;
        let m: usize = 5;
        rt::object!(excluded = UnorderedSetUsize::construct(initializer_list::<usize>::of(&[0, 2, 3, 4])));
        rt::local!(rng = RandomNumberGenerator::construct_with_seed(*WithParamInterface::<i32>::get_param() as isize));
        for _ in 0..MAX_RUNS {
            rt::object!(vector<usize, allocator<usize>>, sample = rng.next_sample_slow(m, n, excluded));
            check_slow_sample(sample, m, n, excluded);
        }
    }
}

pub static RANDOM_NUMBER_GENERATOR_TEST_NEXT_SAMPLE_SLOW_EXCLUDED_MAX1_TEST_GTEST_REGISTERING_DUMMY: rt::Global<i32> =
    rt::Global::zeroed();

pub unsafe fn start_random_number_generator_test_next_sample_slow_excluded_max1_test_gtest_registering_dummy() {
    *RANDOM_NUMBER_GENERATOR_TEST_NEXT_SAMPLE_SLOW_EXCLUDED_MAX1_TEST_GTEST_REGISTERING_DUMMY.p().m() =
        RandomNumberGeneratorTestNextSampleSlowExcludedMax1Test::add_to_registry();
}

impl RandomNumberGeneratorTestNextSampleSlowExcludedMax1Test {
    #[inline]
    pub unsafe fn destroy(&self) { RandomNumberGeneratorTest::destroy(self); }

    #[inline]
    pub unsafe fn add_to_registry() -> i32 {
        UnitTest::get_instance()
            .parameterized_test_registry()
            .get_test_suite_pattern_holder_random_number_generator_test(
                Ptr::to(
                    &mut rt::scoped(string::with_value(c"RandomNumberGeneratorTest".p(), rt::zeroed!(allocator<i8>))).0,
                ),
                Ptr::to(
                    &mut rt::scoped(CodeLocation::new(
                        Ptr::to(
                            &mut rt::scoped(string::with_value(
                                c"../../test/unittests/base/utils/random-number-generator-unittest.cc".p(),
                                rt::zeroed!(allocator<i8>),
                            ))
                            .0,
                        ),
                        236,
                    ))
                    .0,
                ),
            )
            .add_test_pattern(
                c"RandomNumberGeneratorTest".p(),
                c"NextSampleSlowExcludedMax1".p(),
                rt::new_at(
                    rt::operator_new(size_of::<TestMetaFactory<Self, i32>>()).cast::<TestMetaFactory<Self, i32>>(),
                    TestMetaFactory::<Self, i32>::new(),
                )
                .cast(),
                Ptr::to(
                    &mut rt::scoped(CodeLocation::new(
                        Ptr::to(
                            &mut rt::scoped(string::with_value(
                                c"../../test/unittests/base/utils/random-number-generator-unittest.cc".p(),
                                rt::zeroed!(allocator<i8>),
                            ))
                            .0,
                        ),
                        236,
                    ))
                    .0,
                ),
            );
        0
    }

    #[inline]
    pub unsafe fn construct(&self) {
        RandomNumberGeneratorTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(RANDOM_NUMBER_GENERATOR_TEST_NEXT_SAMPLE_SLOW_EXCLUDED_MAX1_TEST_VTABLE));
        self.m().base_with_param_interface.vptr =
            Ptr::new(rt::table!(RANDOM_NUMBER_GENERATOR_TEST_NEXT_SAMPLE_SLOW_EXCLUDED_MAX1_TEST_VTABLE, 1));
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
    rt::VTable<WithParamInterfaceVtable<i32>>,
)> = rt::Const::new((
    rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: RandomNumberGeneratorTestNextSampleSlowExcludedMax1TestVtable {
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
        },
    },
    rt::VTable {
        offset_to_top: -(offset_of!(
            RandomNumberGeneratorTestNextSampleSlowExcludedMax1Test,
            base.base.base_with_param_interface
        ) as isize),
        type_info: ptr::null(),
        slots: WithParamInterfaceVtable::<i32> {
            destroy: |p0| unsafe {
                Ptr::new(p0 as *mut u8)
                    .sub(offset_of!(
                        RandomNumberGeneratorTestNextSampleSlowExcludedMax1Test,
                        base.base.base_with_param_interface
                    ))
                    .cast::<RandomNumberGeneratorTestNextSampleSlowExcludedMax1Test>()
                    .destroy()
            },
            delete: |p0| unsafe {
                Ptr::new(p0 as *mut u8)
                    .sub(offset_of!(
                        RandomNumberGeneratorTestNextSampleSlowExcludedMax1Test,
                        base.base.base_with_param_interface
                    ))
                    .cast::<RandomNumberGeneratorTestNextSampleSlowExcludedMax1Test>()
                    .destroy();
                rt::operator_delete(
                    Ptr::new(p0 as *mut u8)
                        .sub(offset_of!(
                            RandomNumberGeneratorTestNextSampleSlowExcludedMax1Test,
                            base.base.base_with_param_interface
                        ))
                        .cast::<rt::c_void>(),
                );
            },
            _of: PhantomData,
        },
    },
));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RandomNumberGeneratorTestNextSampleSlowExcludedMax2Test {
    pub base: RandomNumberGeneratorTest,
}

rt::derives!(RandomNumberGeneratorTestNextSampleSlowExcludedMax2Test, base: RandomNumberGeneratorTest);

impl RandomNumberGeneratorTestNextSampleSlowExcludedMax2Test {
    pub unsafe fn test_body(&self) {
        let n: usize = 7;
        let m: usize = 10;
        rt::object!(excluded = UnorderedSetUsize::construct(initializer_list::<usize>::of(&[0, 4, 8])));
        rt::local!(rng = RandomNumberGenerator::construct_with_seed(*WithParamInterface::<i32>::get_param() as isize));
        for _ in 0..MAX_RUNS {
            rt::object!(vector<usize, allocator<usize>>, sample = rng.next_sample_slow(m, n, excluded));
            check_slow_sample(sample, m, n, excluded);
        }
    }
}

pub static RANDOM_NUMBER_GENERATOR_TEST_NEXT_SAMPLE_SLOW_EXCLUDED_MAX2_TEST_GTEST_REGISTERING_DUMMY: rt::Global<i32> =
    rt::Global::zeroed();

pub unsafe fn start_random_number_generator_test_next_sample_slow_excluded_max2_test_gtest_registering_dummy() {
    *RANDOM_NUMBER_GENERATOR_TEST_NEXT_SAMPLE_SLOW_EXCLUDED_MAX2_TEST_GTEST_REGISTERING_DUMMY.p().m() =
        RandomNumberGeneratorTestNextSampleSlowExcludedMax2Test::add_to_registry();
}

impl RandomNumberGeneratorTestNextSampleSlowExcludedMax2Test {
    #[inline]
    pub unsafe fn destroy(&self) { RandomNumberGeneratorTest::destroy(self); }

    #[inline]
    pub unsafe fn add_to_registry() -> i32 {
        UnitTest::get_instance()
            .parameterized_test_registry()
            .get_test_suite_pattern_holder_random_number_generator_test(
                Ptr::to(
                    &mut rt::scoped(string::with_value(c"RandomNumberGeneratorTest".p(), rt::zeroed!(allocator<i8>))).0,
                ),
                Ptr::to(
                    &mut rt::scoped(CodeLocation::new(
                        Ptr::to(
                            &mut rt::scoped(string::with_value(
                                c"../../test/unittests/base/utils/random-number-generator-unittest.cc".p(),
                                rt::zeroed!(allocator<i8>),
                            ))
                            .0,
                        ),
                        249,
                    ))
                    .0,
                ),
            )
            .add_test_pattern(
                c"RandomNumberGeneratorTest".p(),
                c"NextSampleSlowExcludedMax2".p(),
                rt::new_at(
                    rt::operator_new(size_of::<TestMetaFactory<Self, i32>>()).cast::<TestMetaFactory<Self, i32>>(),
                    TestMetaFactory::<Self, i32>::new(),
                )
                .cast(),
                Ptr::to(
                    &mut rt::scoped(CodeLocation::new(
                        Ptr::to(
                            &mut rt::scoped(string::with_value(
                                c"../../test/unittests/base/utils/random-number-generator-unittest.cc".p(),
                                rt::zeroed!(allocator<i8>),
                            ))
                            .0,
                        ),
                        249,
                    ))
                    .0,
                ),
            );
        0
    }

    #[inline]
    pub unsafe fn construct(&self) {
        RandomNumberGeneratorTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(RANDOM_NUMBER_GENERATOR_TEST_NEXT_SAMPLE_SLOW_EXCLUDED_MAX2_TEST_VTABLE));
        self.m().base_with_param_interface.vptr =
            Ptr::new(rt::table!(RANDOM_NUMBER_GENERATOR_TEST_NEXT_SAMPLE_SLOW_EXCLUDED_MAX2_TEST_VTABLE, 1));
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
    rt::VTable<WithParamInterfaceVtable<i32>>,
)> = rt::Const::new((
    rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: RandomNumberGeneratorTestNextSampleSlowExcludedMax2TestVtable {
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
        },
    },
    rt::VTable {
        offset_to_top: -(offset_of!(
            RandomNumberGeneratorTestNextSampleSlowExcludedMax2Test,
            base.base.base_with_param_interface
        ) as isize),
        type_info: ptr::null(),
        slots: WithParamInterfaceVtable::<i32> {
            destroy: |p0| unsafe {
                Ptr::new(p0 as *mut u8)
                    .sub(offset_of!(
                        RandomNumberGeneratorTestNextSampleSlowExcludedMax2Test,
                        base.base.base_with_param_interface
                    ))
                    .cast::<RandomNumberGeneratorTestNextSampleSlowExcludedMax2Test>()
                    .destroy()
            },
            delete: |p0| unsafe {
                Ptr::new(p0 as *mut u8)
                    .sub(offset_of!(
                        RandomNumberGeneratorTestNextSampleSlowExcludedMax2Test,
                        base.base.base_with_param_interface
                    ))
                    .cast::<RandomNumberGeneratorTestNextSampleSlowExcludedMax2Test>()
                    .destroy();
                rt::operator_delete(
                    Ptr::new(p0 as *mut u8)
                        .sub(offset_of!(
                            RandomNumberGeneratorTestNextSampleSlowExcludedMax2Test,
                            base.base.base_with_param_interface
                        ))
                        .cast::<rt::c_void>(),
                );
            },
            _of: PhantomData,
        },
    },
));

pub unsafe fn gtest_random_seeds_random_number_generator_test_eval_generate_name_plain(
    p0: *mut string,
    p1: *const TestParamInfo<i32>,
) {
    gtest_random_seeds_random_number_generator_test_eval_generate_name_(Ptr::new(p0), Ptr::new(p1))
}

pub unsafe fn gtest_random_seeds_random_number_generator_test_eval_generate_name_(
    ret: Ptr<string>,
    info: Ptr<TestParamInfo<i32>>,
) {
    always_false();
    default_param_name_2(ret, *info);
}

pub unsafe fn gtest_random_seeds_random_number_generator_test_eval_generator_plain(p0: *mut ParamGenerator<i32>) {
    gtest_random_seeds_random_number_generator_test_eval_generator_(Ptr::new(p0))
}

pub unsafe fn gtest_random_seeds_random_number_generator_test_eval_generator_(ret: Ptr<ParamGenerator<i32>>) {
    values_with_9_args::<i32, i32>(-2147483647 - 1, -1, 0, 1, 42, 100, 1234567890, 987654321, i32::MAX)
        .to_param_generator(ret);
}

pub static GTEST_RANDOM_SEEDS_RANDOM_NUMBER_GENERATOR_TEST_DUMMY: rt::Global<i32> = rt::Global::zeroed();

pub unsafe fn start_gtest_random_seeds_random_number_generator_test_dummy() {
    *GTEST_RANDOM_SEEDS_RANDOM_NUMBER_GENERATOR_TEST_DUMMY.p().m() = {
        UnitTest::get_instance()
            .parameterized_test_registry()
            .get_test_suite_pattern_holder_random_number_generator_test(
                Ptr::to(
                    &mut rt::scoped(string::with_value(c"RandomNumberGeneratorTest".p(), rt::zeroed!(allocator<i8>))).0,
                ),
                Ptr::to(
                    &mut rt::scoped(CodeLocation::new(
                        Ptr::to(
                            &mut rt::scoped(string::with_value(
                                c"../../test/unittests/base/utils/random-number-generator-unittest.cc".p(),
                                rt::zeroed!(allocator<i8>),
                            ))
                            .0,
                        ),
                        264,
                    ))
                    .0,
                ),
            )
            .add_test_suite_instantiation(
                Ptr::to(&mut rt::scoped(string::with_value(c"RandomSeeds".p(), rt::zeroed!(allocator<i8>))).0),
                Some(gtest_random_seeds_random_number_generator_test_eval_generator_plain),
                Some(gtest_random_seeds_random_number_generator_test_eval_generate_name_plain),
                c"../../test/unittests/base/utils/random-number-generator-unittest.cc".p(),
                264,
            )
    };
}

pub static RANDOM_SEEDS: rt::Const<[isize; 6]> = rt::Const::new([-1, 1, 42, 100, 1234567890, 987654321]);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RandomNumberGeneratorIsolateTestRandomSeedFlagIsUsedTest {
    pub base: TestWithPlatform,
}

rt::derives!(RandomNumberGeneratorIsolateTestRandomSeedFlagIsUsedTest, base: TestWithPlatform);

impl RandomNumberGeneratorIsolateTestRandomSeedFlagIsUsedTest {
    pub unsafe fn test_body(&self) {
        let mut n: u32 = 0;
        while (n as usize) < rt::len(RANDOM_SEEDS.p()) {
            {
                rt::object!(
                    flag_scope = FlagScope::<i32>::construct(
                        V8_FLAGS.p().random_seed.p(),
                        *RANDOM_SEEDS.p().cast::<isize>().offset(n as isize) as i32
                    )
                );
                rt::object!(isolate_wrapper = IsolateWrapper::construct(CountersMode::NoCounters, true));
                let rng = isolate_wrapper.i_isolate().random_number_generator();
                check_eq!(
                    *RANDOM_SEEDS.p().cast::<isize>().offset(n as isize),
                    rng.initial_seed(),
                    c"kRandomSeeds[n] == rng.initial_seed()"
                );
            }
            n += 1;
        }
    }
}

pub static RANDOM_NUMBER_GENERATOR_ISOLATE_TEST_RANDOM_SEED_FLAG_IS_USED_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_random_number_generator_isolate_test_random_seed_flag_is_used_test_test_info() {
    *RANDOM_NUMBER_GENERATOR_ISOLATE_TEST_RANDOM_SEED_FLAG_IS_USED_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"RandomNumberGeneratorIsolateTest".p(), rt::zeroed!(allocator<i8>))).0), c"RandomSeedFlagIsUsed".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/base/utils/random-number-generator-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 276)).0), get_type_id_test_with_platform_with_default_platform_mixin(), SuiteApiResolver::<TestWithPlatform>::get_set_up_case_or_suite(c"../../test/unittests/base/utils/random-number-generator-unittest.cc".p(), 276), SuiteApiResolver::<TestWithPlatform>::get_tear_down_case_or_suite(c"../../test/unittests/base/utils/random-number-generator-unittest.cc".p(), 276), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrRandomNumberGeneratorIsolateTestRandomSeedFlagIsUsedTest>(TestFactoryImpl::<RandomNumberGeneratorIsolateTestRandomSeedFlagIsUsedTest>::new_random_number_generator_isolate_test_random_seed_flag_is_used_test())).0).release().cast())
    };
}

impl RandomNumberGeneratorIsolateTestRandomSeedFlagIsUsedTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithPlatform::construct(self);
        self.m().vptr = Ptr::new(rt::table!(RANDOM_NUMBER_GENERATOR_ISOLATE_TEST_RANDOM_SEED_FLAG_IS_USED_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithPlatform::destroy(self); }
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
    type_info: ptr::null(),
    slots: RandomNumberGeneratorIsolateTestRandomSeedFlagIsUsedTestVtable {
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
    rt::object!(flag_scope = FlagScope::<i32>::construct(V8_FLAGS.p().random_seed.p(), 31415926));
    rt::object!(isolate_wrapper = IsolateWrapper::construct(CountersMode::NoCounters, true));
    let isolate = isolate_wrapper.isolate();
    let i_isolate = isolate_wrapper.i_isolate();
    let rng = i_isolate.random_number_generator();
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
                *history_2.cast::<u32>().offset(i as isize).m() = bit_cast(Ptr::to(&mut rng.next_int()));
                i -= 1;
            }
            // Find out how many of the bits are the same as the prediction bit.
            let mut m: i32 = 0;
            for _ in 0..repeats {
                let _scope = rt::scoped(HandleScope::new(isolate));
                let random = bit_cast::<u32, _>(Ptr::to(&mut rng.next_int()));
                let mut j = ago - 1;
                while j >= 0 {
                    *history_2.cast::<u32>().offset(j.wrapping_add(1) as isize).m() =
                        *history_2.cast::<u32>().offset(j as isize);
                    j -= 1;
                }
                history_2.m()[0] = random;
                let predicted: i32 = if predictor_bit >= 0 {
                    ((*history_2.cast::<u32>().offset(ago as isize) >> predictor_bit) & 1) as i32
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
                    printf(
                        c"Bit %d is %d %d%% of the time\n".p(),
                        rt::va!(random_bit, if predictor_bit == -2 { 0i32 } else { 1i32 }, percent),
                    );
                } else {
                    printf(
                        c"Bit %d is the same as bit %d %d ago %d%% of the time\n".p(),
                        rt::va!(random_bit, predictor_bit, ago, percent),
                    );
                }
            }
            // For 1 degree of freedom this corresponds to 1 in a million.  We are
            // running ~8000 tests, so that would be surprising.
            let _cmp = chi_squared <= 24.0;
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
    pub base: TestWithPlatform,
}

rt::derives!(RandomNumberGeneratorIsolateTestRandomBitCorrelations0Test, base: TestWithPlatform);

impl RandomNumberGeneratorIsolateTestRandomBitCorrelations0Test {
    pub unsafe fn test_body(&self) { random_bit_correlation(0); }
}

pub static RANDOM_NUMBER_GENERATOR_ISOLATE_TEST_RANDOM_BIT_CORRELATIONS0_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_random_number_generator_isolate_test_random_bit_correlations0_test_test_info() {
    *RANDOM_NUMBER_GENERATOR_ISOLATE_TEST_RANDOM_BIT_CORRELATIONS0_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"RandomNumberGeneratorIsolateTest".p(), rt::zeroed!(allocator<i8>))).0), c"RandomBitCorrelations0".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/base/utils/random-number-generator-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 373)).0), get_type_id_test_with_platform_with_default_platform_mixin(), SuiteApiResolver::<TestWithPlatform>::get_set_up_case_or_suite(c"../../test/unittests/base/utils/random-number-generator-unittest.cc".p(), 373), SuiteApiResolver::<TestWithPlatform>::get_tear_down_case_or_suite(c"../../test/unittests/base/utils/random-number-generator-unittest.cc".p(), 373), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrRandomNumberGeneratorIsolateTestRandomBitCorrelations0Test>(TestFactoryImpl::<RandomNumberGeneratorIsolateTestRandomBitCorrelations0Test>::new_random_number_generator_isolate_test_random_bit_correlations0_test())).0).release().cast())
    };
}

impl RandomNumberGeneratorIsolateTestRandomBitCorrelations0Test {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithPlatform::construct(self);
        self.m().vptr = Ptr::new(rt::table!(RANDOM_NUMBER_GENERATOR_ISOLATE_TEST_RANDOM_BIT_CORRELATIONS0_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithPlatform::destroy(self); }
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
    type_info: ptr::null(),
    slots: RandomNumberGeneratorIsolateTestRandomBitCorrelations0TestVtable {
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
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RandomNumberGeneratorIsolateTestRandomBitCorrelations1Test {
    pub base: TestWithPlatform,
}

rt::derives!(RandomNumberGeneratorIsolateTestRandomBitCorrelations1Test, base: TestWithPlatform);

impl RandomNumberGeneratorIsolateTestRandomBitCorrelations1Test {
    pub unsafe fn test_body(&self) { random_bit_correlation(1); }
}

pub static RANDOM_NUMBER_GENERATOR_ISOLATE_TEST_RANDOM_BIT_CORRELATIONS1_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_random_number_generator_isolate_test_random_bit_correlations1_test_test_info() {
    *RANDOM_NUMBER_GENERATOR_ISOLATE_TEST_RANDOM_BIT_CORRELATIONS1_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"RandomNumberGeneratorIsolateTest".p(), rt::zeroed!(allocator<i8>))).0), c"RandomBitCorrelations1".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/base/utils/random-number-generator-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 374)).0), get_type_id_test_with_platform_with_default_platform_mixin(), SuiteApiResolver::<TestWithPlatform>::get_set_up_case_or_suite(c"../../test/unittests/base/utils/random-number-generator-unittest.cc".p(), 374), SuiteApiResolver::<TestWithPlatform>::get_tear_down_case_or_suite(c"../../test/unittests/base/utils/random-number-generator-unittest.cc".p(), 374), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrRandomNumberGeneratorIsolateTestRandomBitCorrelations1Test>(TestFactoryImpl::<RandomNumberGeneratorIsolateTestRandomBitCorrelations1Test>::new_random_number_generator_isolate_test_random_bit_correlations1_test())).0).release().cast())
    };
}

impl RandomNumberGeneratorIsolateTestRandomBitCorrelations1Test {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithPlatform::construct(self);
        self.m().vptr = Ptr::new(rt::table!(RANDOM_NUMBER_GENERATOR_ISOLATE_TEST_RANDOM_BIT_CORRELATIONS1_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithPlatform::destroy(self); }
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
    type_info: ptr::null(),
    slots: RandomNumberGeneratorIsolateTestRandomBitCorrelations1TestVtable {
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
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RandomNumberGeneratorIsolateTestRandomBitCorrelations2Test {
    pub base: TestWithPlatform,
}

rt::derives!(RandomNumberGeneratorIsolateTestRandomBitCorrelations2Test, base: TestWithPlatform);

impl RandomNumberGeneratorIsolateTestRandomBitCorrelations2Test {
    pub unsafe fn test_body(&self) { random_bit_correlation(2); }
}

pub static RANDOM_NUMBER_GENERATOR_ISOLATE_TEST_RANDOM_BIT_CORRELATIONS2_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_random_number_generator_isolate_test_random_bit_correlations2_test_test_info() {
    *RANDOM_NUMBER_GENERATOR_ISOLATE_TEST_RANDOM_BIT_CORRELATIONS2_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"RandomNumberGeneratorIsolateTest".p(), rt::zeroed!(allocator<i8>))).0), c"RandomBitCorrelations2".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/base/utils/random-number-generator-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 375)).0), get_type_id_test_with_platform_with_default_platform_mixin(), SuiteApiResolver::<TestWithPlatform>::get_set_up_case_or_suite(c"../../test/unittests/base/utils/random-number-generator-unittest.cc".p(), 375), SuiteApiResolver::<TestWithPlatform>::get_tear_down_case_or_suite(c"../../test/unittests/base/utils/random-number-generator-unittest.cc".p(), 375), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrRandomNumberGeneratorIsolateTestRandomBitCorrelations2Test>(TestFactoryImpl::<RandomNumberGeneratorIsolateTestRandomBitCorrelations2Test>::new_random_number_generator_isolate_test_random_bit_correlations2_test())).0).release().cast())
    };
}

impl RandomNumberGeneratorIsolateTestRandomBitCorrelations2Test {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithPlatform::construct(self);
        self.m().vptr = Ptr::new(rt::table!(RANDOM_NUMBER_GENERATOR_ISOLATE_TEST_RANDOM_BIT_CORRELATIONS2_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithPlatform::destroy(self); }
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
    type_info: ptr::null(),
    slots: RandomNumberGeneratorIsolateTestRandomBitCorrelations2TestVtable {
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
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RandomNumberGeneratorIsolateTestRandomBitCorrelations3Test {
    pub base: TestWithPlatform,
}

rt::derives!(RandomNumberGeneratorIsolateTestRandomBitCorrelations3Test, base: TestWithPlatform);

impl RandomNumberGeneratorIsolateTestRandomBitCorrelations3Test {
    pub unsafe fn test_body(&self) { random_bit_correlation(3); }
}

pub static RANDOM_NUMBER_GENERATOR_ISOLATE_TEST_RANDOM_BIT_CORRELATIONS3_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_random_number_generator_isolate_test_random_bit_correlations3_test_test_info() {
    *RANDOM_NUMBER_GENERATOR_ISOLATE_TEST_RANDOM_BIT_CORRELATIONS3_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"RandomNumberGeneratorIsolateTest".p(), rt::zeroed!(allocator<i8>))).0), c"RandomBitCorrelations3".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/base/utils/random-number-generator-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 376)).0), get_type_id_test_with_platform_with_default_platform_mixin(), SuiteApiResolver::<TestWithPlatform>::get_set_up_case_or_suite(c"../../test/unittests/base/utils/random-number-generator-unittest.cc".p(), 376), SuiteApiResolver::<TestWithPlatform>::get_tear_down_case_or_suite(c"../../test/unittests/base/utils/random-number-generator-unittest.cc".p(), 376), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrRandomNumberGeneratorIsolateTestRandomBitCorrelations3Test>(TestFactoryImpl::<RandomNumberGeneratorIsolateTestRandomBitCorrelations3Test>::new_random_number_generator_isolate_test_random_bit_correlations3_test())).0).release().cast())
    };
}

impl RandomNumberGeneratorIsolateTestRandomBitCorrelations3Test {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithPlatform::construct(self);
        self.m().vptr = Ptr::new(rt::table!(RANDOM_NUMBER_GENERATOR_ISOLATE_TEST_RANDOM_BIT_CORRELATIONS3_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithPlatform::destroy(self); }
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
    type_info: ptr::null(),
    slots: RandomNumberGeneratorIsolateTestRandomBitCorrelations3TestVtable {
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
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RandomNumberGeneratorIsolateTestRandomBitCorrelations4Test {
    pub base: TestWithPlatform,
}

rt::derives!(RandomNumberGeneratorIsolateTestRandomBitCorrelations4Test, base: TestWithPlatform);

impl RandomNumberGeneratorIsolateTestRandomBitCorrelations4Test {
    pub unsafe fn test_body(&self) { random_bit_correlation(4); }
}

pub static RANDOM_NUMBER_GENERATOR_ISOLATE_TEST_RANDOM_BIT_CORRELATIONS4_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_random_number_generator_isolate_test_random_bit_correlations4_test_test_info() {
    *RANDOM_NUMBER_GENERATOR_ISOLATE_TEST_RANDOM_BIT_CORRELATIONS4_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"RandomNumberGeneratorIsolateTest".p(), rt::zeroed!(allocator<i8>))).0), c"RandomBitCorrelations4".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/base/utils/random-number-generator-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 377)).0), get_type_id_test_with_platform_with_default_platform_mixin(), SuiteApiResolver::<TestWithPlatform>::get_set_up_case_or_suite(c"../../test/unittests/base/utils/random-number-generator-unittest.cc".p(), 377), SuiteApiResolver::<TestWithPlatform>::get_tear_down_case_or_suite(c"../../test/unittests/base/utils/random-number-generator-unittest.cc".p(), 377), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrRandomNumberGeneratorIsolateTestRandomBitCorrelations4Test>(TestFactoryImpl::<RandomNumberGeneratorIsolateTestRandomBitCorrelations4Test>::new_random_number_generator_isolate_test_random_bit_correlations4_test())).0).release().cast())
    };
}

impl RandomNumberGeneratorIsolateTestRandomBitCorrelations4Test {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithPlatform::construct(self);
        self.m().vptr = Ptr::new(rt::table!(RANDOM_NUMBER_GENERATOR_ISOLATE_TEST_RANDOM_BIT_CORRELATIONS4_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithPlatform::destroy(self); }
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
    type_info: ptr::null(),
    slots: RandomNumberGeneratorIsolateTestRandomBitCorrelations4TestVtable {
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
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RandomNumberGeneratorIsolateTestRandomBitCorrelations5Test {
    pub base: TestWithPlatform,
}

rt::derives!(RandomNumberGeneratorIsolateTestRandomBitCorrelations5Test, base: TestWithPlatform);

impl RandomNumberGeneratorIsolateTestRandomBitCorrelations5Test {
    pub unsafe fn test_body(&self) { random_bit_correlation(5); }
}

pub static RANDOM_NUMBER_GENERATOR_ISOLATE_TEST_RANDOM_BIT_CORRELATIONS5_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_random_number_generator_isolate_test_random_bit_correlations5_test_test_info() {
    *RANDOM_NUMBER_GENERATOR_ISOLATE_TEST_RANDOM_BIT_CORRELATIONS5_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"RandomNumberGeneratorIsolateTest".p(), rt::zeroed!(allocator<i8>))).0), c"RandomBitCorrelations5".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/base/utils/random-number-generator-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 378)).0), get_type_id_test_with_platform_with_default_platform_mixin(), SuiteApiResolver::<TestWithPlatform>::get_set_up_case_or_suite(c"../../test/unittests/base/utils/random-number-generator-unittest.cc".p(), 378), SuiteApiResolver::<TestWithPlatform>::get_tear_down_case_or_suite(c"../../test/unittests/base/utils/random-number-generator-unittest.cc".p(), 378), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrRandomNumberGeneratorIsolateTestRandomBitCorrelations5Test>(TestFactoryImpl::<RandomNumberGeneratorIsolateTestRandomBitCorrelations5Test>::new_random_number_generator_isolate_test_random_bit_correlations5_test())).0).release().cast())
    };
}

impl RandomNumberGeneratorIsolateTestRandomBitCorrelations5Test {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithPlatform::construct(self);
        self.m().vptr = Ptr::new(rt::table!(RANDOM_NUMBER_GENERATOR_ISOLATE_TEST_RANDOM_BIT_CORRELATIONS5_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithPlatform::destroy(self); }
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
    type_info: ptr::null(),
    slots: RandomNumberGeneratorIsolateTestRandomBitCorrelations5TestVtable {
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
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RandomNumberGeneratorIsolateTestRandomBitCorrelations6Test {
    pub base: TestWithPlatform,
}

rt::derives!(RandomNumberGeneratorIsolateTestRandomBitCorrelations6Test, base: TestWithPlatform);

impl RandomNumberGeneratorIsolateTestRandomBitCorrelations6Test {
    pub unsafe fn test_body(&self) { random_bit_correlation(6); }
}

pub static RANDOM_NUMBER_GENERATOR_ISOLATE_TEST_RANDOM_BIT_CORRELATIONS6_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_random_number_generator_isolate_test_random_bit_correlations6_test_test_info() {
    *RANDOM_NUMBER_GENERATOR_ISOLATE_TEST_RANDOM_BIT_CORRELATIONS6_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"RandomNumberGeneratorIsolateTest".p(), rt::zeroed!(allocator<i8>))).0), c"RandomBitCorrelations6".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/base/utils/random-number-generator-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 379)).0), get_type_id_test_with_platform_with_default_platform_mixin(), SuiteApiResolver::<TestWithPlatform>::get_set_up_case_or_suite(c"../../test/unittests/base/utils/random-number-generator-unittest.cc".p(), 379), SuiteApiResolver::<TestWithPlatform>::get_tear_down_case_or_suite(c"../../test/unittests/base/utils/random-number-generator-unittest.cc".p(), 379), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrRandomNumberGeneratorIsolateTestRandomBitCorrelations6Test>(TestFactoryImpl::<RandomNumberGeneratorIsolateTestRandomBitCorrelations6Test>::new_random_number_generator_isolate_test_random_bit_correlations6_test())).0).release().cast())
    };
}

impl RandomNumberGeneratorIsolateTestRandomBitCorrelations6Test {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithPlatform::construct(self);
        self.m().vptr = Ptr::new(rt::table!(RANDOM_NUMBER_GENERATOR_ISOLATE_TEST_RANDOM_BIT_CORRELATIONS6_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithPlatform::destroy(self); }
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
    type_info: ptr::null(),
    slots: RandomNumberGeneratorIsolateTestRandomBitCorrelations6TestVtable {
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
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RandomNumberGeneratorIsolateTestRandomBitCorrelations7Test {
    pub base: TestWithPlatform,
}

rt::derives!(RandomNumberGeneratorIsolateTestRandomBitCorrelations7Test, base: TestWithPlatform);

impl RandomNumberGeneratorIsolateTestRandomBitCorrelations7Test {
    pub unsafe fn test_body(&self) { random_bit_correlation(7); }
}

pub static RANDOM_NUMBER_GENERATOR_ISOLATE_TEST_RANDOM_BIT_CORRELATIONS7_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_random_number_generator_isolate_test_random_bit_correlations7_test_test_info() {
    *RANDOM_NUMBER_GENERATOR_ISOLATE_TEST_RANDOM_BIT_CORRELATIONS7_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"RandomNumberGeneratorIsolateTest".p(), rt::zeroed!(allocator<i8>))).0), c"RandomBitCorrelations7".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/base/utils/random-number-generator-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 380)).0), get_type_id_test_with_platform_with_default_platform_mixin(), SuiteApiResolver::<TestWithPlatform>::get_set_up_case_or_suite(c"../../test/unittests/base/utils/random-number-generator-unittest.cc".p(), 380), SuiteApiResolver::<TestWithPlatform>::get_tear_down_case_or_suite(c"../../test/unittests/base/utils/random-number-generator-unittest.cc".p(), 380), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrRandomNumberGeneratorIsolateTestRandomBitCorrelations7Test>(TestFactoryImpl::<RandomNumberGeneratorIsolateTestRandomBitCorrelations7Test>::new_random_number_generator_isolate_test_random_bit_correlations7_test())).0).release().cast())
    };
}

impl RandomNumberGeneratorIsolateTestRandomBitCorrelations7Test {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithPlatform::construct(self);
        self.m().vptr = Ptr::new(rt::table!(RANDOM_NUMBER_GENERATOR_ISOLATE_TEST_RANDOM_BIT_CORRELATIONS7_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithPlatform::destroy(self); }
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
    type_info: ptr::null(),
    slots: RandomNumberGeneratorIsolateTestRandomBitCorrelations7TestVtable {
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
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RandomNumberGeneratorIsolateTestRandomBitCorrelations8Test {
    pub base: TestWithPlatform,
}

rt::derives!(RandomNumberGeneratorIsolateTestRandomBitCorrelations8Test, base: TestWithPlatform);

impl RandomNumberGeneratorIsolateTestRandomBitCorrelations8Test {
    pub unsafe fn test_body(&self) { random_bit_correlation(8); }
}

pub static RANDOM_NUMBER_GENERATOR_ISOLATE_TEST_RANDOM_BIT_CORRELATIONS8_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_random_number_generator_isolate_test_random_bit_correlations8_test_test_info() {
    *RANDOM_NUMBER_GENERATOR_ISOLATE_TEST_RANDOM_BIT_CORRELATIONS8_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"RandomNumberGeneratorIsolateTest".p(), rt::zeroed!(allocator<i8>))).0), c"RandomBitCorrelations8".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/base/utils/random-number-generator-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 381)).0), get_type_id_test_with_platform_with_default_platform_mixin(), SuiteApiResolver::<TestWithPlatform>::get_set_up_case_or_suite(c"../../test/unittests/base/utils/random-number-generator-unittest.cc".p(), 381), SuiteApiResolver::<TestWithPlatform>::get_tear_down_case_or_suite(c"../../test/unittests/base/utils/random-number-generator-unittest.cc".p(), 381), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrRandomNumberGeneratorIsolateTestRandomBitCorrelations8Test>(TestFactoryImpl::<RandomNumberGeneratorIsolateTestRandomBitCorrelations8Test>::new_random_number_generator_isolate_test_random_bit_correlations8_test())).0).release().cast())
    };
}

impl RandomNumberGeneratorIsolateTestRandomBitCorrelations8Test {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithPlatform::construct(self);
        self.m().vptr = Ptr::new(rt::table!(RANDOM_NUMBER_GENERATOR_ISOLATE_TEST_RANDOM_BIT_CORRELATIONS8_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithPlatform::destroy(self); }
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
    type_info: ptr::null(),
    slots: RandomNumberGeneratorIsolateTestRandomBitCorrelations8TestVtable {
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
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RandomNumberGeneratorIsolateTestRandomBitCorrelations9Test {
    pub base: TestWithPlatform,
}

rt::derives!(RandomNumberGeneratorIsolateTestRandomBitCorrelations9Test, base: TestWithPlatform);

impl RandomNumberGeneratorIsolateTestRandomBitCorrelations9Test {
    pub unsafe fn test_body(&self) { random_bit_correlation(9); }
}

pub static RANDOM_NUMBER_GENERATOR_ISOLATE_TEST_RANDOM_BIT_CORRELATIONS9_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_random_number_generator_isolate_test_random_bit_correlations9_test_test_info() {
    *RANDOM_NUMBER_GENERATOR_ISOLATE_TEST_RANDOM_BIT_CORRELATIONS9_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"RandomNumberGeneratorIsolateTest".p(), rt::zeroed!(allocator<i8>))).0), c"RandomBitCorrelations9".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/base/utils/random-number-generator-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 382)).0), get_type_id_test_with_platform_with_default_platform_mixin(), SuiteApiResolver::<TestWithPlatform>::get_set_up_case_or_suite(c"../../test/unittests/base/utils/random-number-generator-unittest.cc".p(), 382), SuiteApiResolver::<TestWithPlatform>::get_tear_down_case_or_suite(c"../../test/unittests/base/utils/random-number-generator-unittest.cc".p(), 382), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrRandomNumberGeneratorIsolateTestRandomBitCorrelations9Test>(TestFactoryImpl::<RandomNumberGeneratorIsolateTestRandomBitCorrelations9Test>::new_random_number_generator_isolate_test_random_bit_correlations9_test())).0).release().cast())
    };
}

impl RandomNumberGeneratorIsolateTestRandomBitCorrelations9Test {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithPlatform::construct(self);
        self.m().vptr = Ptr::new(rt::table!(RANDOM_NUMBER_GENERATOR_ISOLATE_TEST_RANDOM_BIT_CORRELATIONS9_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithPlatform::destroy(self); }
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
    type_info: ptr::null(),
    slots: RandomNumberGeneratorIsolateTestRandomBitCorrelations9TestVtable {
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
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RandomNumberGeneratorIsolateTestRandomBitCorrelations10Test {
    pub base: TestWithPlatform,
}

rt::derives!(RandomNumberGeneratorIsolateTestRandomBitCorrelations10Test, base: TestWithPlatform);

impl RandomNumberGeneratorIsolateTestRandomBitCorrelations10Test {
    pub unsafe fn test_body(&self) { random_bit_correlation(10); }
}

pub static RANDOM_NUMBER_GENERATOR_ISOLATE_TEST_RANDOM_BIT_CORRELATIONS10_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_random_number_generator_isolate_test_random_bit_correlations10_test_test_info() {
    *RANDOM_NUMBER_GENERATOR_ISOLATE_TEST_RANDOM_BIT_CORRELATIONS10_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"RandomNumberGeneratorIsolateTest".p(), rt::zeroed!(allocator<i8>))).0), c"RandomBitCorrelations10".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/base/utils/random-number-generator-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 383)).0), get_type_id_test_with_platform_with_default_platform_mixin(), SuiteApiResolver::<TestWithPlatform>::get_set_up_case_or_suite(c"../../test/unittests/base/utils/random-number-generator-unittest.cc".p(), 383), SuiteApiResolver::<TestWithPlatform>::get_tear_down_case_or_suite(c"../../test/unittests/base/utils/random-number-generator-unittest.cc".p(), 383), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrRandomNumberGeneratorIsolateTestRandomBitCorrelations10Test>(TestFactoryImpl::<RandomNumberGeneratorIsolateTestRandomBitCorrelations10Test>::new_random_number_generator_isolate_test_random_bit_correlations10_test())).0).release().cast())
    };
}

impl RandomNumberGeneratorIsolateTestRandomBitCorrelations10Test {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithPlatform::construct(self);
        self.m().vptr =
            Ptr::new(rt::table!(RANDOM_NUMBER_GENERATOR_ISOLATE_TEST_RANDOM_BIT_CORRELATIONS10_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithPlatform::destroy(self); }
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
    type_info: ptr::null(),
    slots: RandomNumberGeneratorIsolateTestRandomBitCorrelations10TestVtable {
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
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RandomNumberGeneratorIsolateTestRandomBitCorrelations11Test {
    pub base: TestWithPlatform,
}

rt::derives!(RandomNumberGeneratorIsolateTestRandomBitCorrelations11Test, base: TestWithPlatform);

impl RandomNumberGeneratorIsolateTestRandomBitCorrelations11Test {
    pub unsafe fn test_body(&self) { random_bit_correlation(11); }
}

pub static RANDOM_NUMBER_GENERATOR_ISOLATE_TEST_RANDOM_BIT_CORRELATIONS11_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_random_number_generator_isolate_test_random_bit_correlations11_test_test_info() {
    *RANDOM_NUMBER_GENERATOR_ISOLATE_TEST_RANDOM_BIT_CORRELATIONS11_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"RandomNumberGeneratorIsolateTest".p(), rt::zeroed!(allocator<i8>))).0), c"RandomBitCorrelations11".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/base/utils/random-number-generator-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 384)).0), get_type_id_test_with_platform_with_default_platform_mixin(), SuiteApiResolver::<TestWithPlatform>::get_set_up_case_or_suite(c"../../test/unittests/base/utils/random-number-generator-unittest.cc".p(), 384), SuiteApiResolver::<TestWithPlatform>::get_tear_down_case_or_suite(c"../../test/unittests/base/utils/random-number-generator-unittest.cc".p(), 384), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrRandomNumberGeneratorIsolateTestRandomBitCorrelations11Test>(TestFactoryImpl::<RandomNumberGeneratorIsolateTestRandomBitCorrelations11Test>::new_random_number_generator_isolate_test_random_bit_correlations11_test())).0).release().cast())
    };
}

impl RandomNumberGeneratorIsolateTestRandomBitCorrelations11Test {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithPlatform::construct(self);
        self.m().vptr =
            Ptr::new(rt::table!(RANDOM_NUMBER_GENERATOR_ISOLATE_TEST_RANDOM_BIT_CORRELATIONS11_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithPlatform::destroy(self); }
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
    type_info: ptr::null(),
    slots: RandomNumberGeneratorIsolateTestRandomBitCorrelations11TestVtable {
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
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RandomNumberGeneratorIsolateTestRandomBitCorrelations12Test {
    pub base: TestWithPlatform,
}

rt::derives!(RandomNumberGeneratorIsolateTestRandomBitCorrelations12Test, base: TestWithPlatform);

impl RandomNumberGeneratorIsolateTestRandomBitCorrelations12Test {
    pub unsafe fn test_body(&self) { random_bit_correlation(12); }
}

pub static RANDOM_NUMBER_GENERATOR_ISOLATE_TEST_RANDOM_BIT_CORRELATIONS12_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_random_number_generator_isolate_test_random_bit_correlations12_test_test_info() {
    *RANDOM_NUMBER_GENERATOR_ISOLATE_TEST_RANDOM_BIT_CORRELATIONS12_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"RandomNumberGeneratorIsolateTest".p(), rt::zeroed!(allocator<i8>))).0), c"RandomBitCorrelations12".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/base/utils/random-number-generator-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 385)).0), get_type_id_test_with_platform_with_default_platform_mixin(), SuiteApiResolver::<TestWithPlatform>::get_set_up_case_or_suite(c"../../test/unittests/base/utils/random-number-generator-unittest.cc".p(), 385), SuiteApiResolver::<TestWithPlatform>::get_tear_down_case_or_suite(c"../../test/unittests/base/utils/random-number-generator-unittest.cc".p(), 385), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrRandomNumberGeneratorIsolateTestRandomBitCorrelations12Test>(TestFactoryImpl::<RandomNumberGeneratorIsolateTestRandomBitCorrelations12Test>::new_random_number_generator_isolate_test_random_bit_correlations12_test())).0).release().cast())
    };
}

impl RandomNumberGeneratorIsolateTestRandomBitCorrelations12Test {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithPlatform::construct(self);
        self.m().vptr =
            Ptr::new(rt::table!(RANDOM_NUMBER_GENERATOR_ISOLATE_TEST_RANDOM_BIT_CORRELATIONS12_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithPlatform::destroy(self); }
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
    type_info: ptr::null(),
    slots: RandomNumberGeneratorIsolateTestRandomBitCorrelations12TestVtable {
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
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RandomNumberGeneratorIsolateTestRandomBitCorrelations13Test {
    pub base: TestWithPlatform,
}

rt::derives!(RandomNumberGeneratorIsolateTestRandomBitCorrelations13Test, base: TestWithPlatform);

impl RandomNumberGeneratorIsolateTestRandomBitCorrelations13Test {
    pub unsafe fn test_body(&self) { random_bit_correlation(13); }
}

pub static RANDOM_NUMBER_GENERATOR_ISOLATE_TEST_RANDOM_BIT_CORRELATIONS13_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_random_number_generator_isolate_test_random_bit_correlations13_test_test_info() {
    *RANDOM_NUMBER_GENERATOR_ISOLATE_TEST_RANDOM_BIT_CORRELATIONS13_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"RandomNumberGeneratorIsolateTest".p(), rt::zeroed!(allocator<i8>))).0), c"RandomBitCorrelations13".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/base/utils/random-number-generator-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 386)).0), get_type_id_test_with_platform_with_default_platform_mixin(), SuiteApiResolver::<TestWithPlatform>::get_set_up_case_or_suite(c"../../test/unittests/base/utils/random-number-generator-unittest.cc".p(), 386), SuiteApiResolver::<TestWithPlatform>::get_tear_down_case_or_suite(c"../../test/unittests/base/utils/random-number-generator-unittest.cc".p(), 386), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrRandomNumberGeneratorIsolateTestRandomBitCorrelations13Test>(TestFactoryImpl::<RandomNumberGeneratorIsolateTestRandomBitCorrelations13Test>::new_random_number_generator_isolate_test_random_bit_correlations13_test())).0).release().cast())
    };
}

impl RandomNumberGeneratorIsolateTestRandomBitCorrelations13Test {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithPlatform::construct(self);
        self.m().vptr =
            Ptr::new(rt::table!(RANDOM_NUMBER_GENERATOR_ISOLATE_TEST_RANDOM_BIT_CORRELATIONS13_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithPlatform::destroy(self); }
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
    type_info: ptr::null(),
    slots: RandomNumberGeneratorIsolateTestRandomBitCorrelations13TestVtable {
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
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RandomNumberGeneratorIsolateTestRandomBitCorrelations14Test {
    pub base: TestWithPlatform,
}

rt::derives!(RandomNumberGeneratorIsolateTestRandomBitCorrelations14Test, base: TestWithPlatform);

impl RandomNumberGeneratorIsolateTestRandomBitCorrelations14Test {
    pub unsafe fn test_body(&self) { random_bit_correlation(14); }
}

pub static RANDOM_NUMBER_GENERATOR_ISOLATE_TEST_RANDOM_BIT_CORRELATIONS14_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_random_number_generator_isolate_test_random_bit_correlations14_test_test_info() {
    *RANDOM_NUMBER_GENERATOR_ISOLATE_TEST_RANDOM_BIT_CORRELATIONS14_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"RandomNumberGeneratorIsolateTest".p(), rt::zeroed!(allocator<i8>))).0), c"RandomBitCorrelations14".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/base/utils/random-number-generator-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 387)).0), get_type_id_test_with_platform_with_default_platform_mixin(), SuiteApiResolver::<TestWithPlatform>::get_set_up_case_or_suite(c"../../test/unittests/base/utils/random-number-generator-unittest.cc".p(), 387), SuiteApiResolver::<TestWithPlatform>::get_tear_down_case_or_suite(c"../../test/unittests/base/utils/random-number-generator-unittest.cc".p(), 387), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrRandomNumberGeneratorIsolateTestRandomBitCorrelations14Test>(TestFactoryImpl::<RandomNumberGeneratorIsolateTestRandomBitCorrelations14Test>::new_random_number_generator_isolate_test_random_bit_correlations14_test())).0).release().cast())
    };
}

impl RandomNumberGeneratorIsolateTestRandomBitCorrelations14Test {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithPlatform::construct(self);
        self.m().vptr =
            Ptr::new(rt::table!(RANDOM_NUMBER_GENERATOR_ISOLATE_TEST_RANDOM_BIT_CORRELATIONS14_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithPlatform::destroy(self); }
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
    type_info: ptr::null(),
    slots: RandomNumberGeneratorIsolateTestRandomBitCorrelations14TestVtable {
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
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RandomNumberGeneratorIsolateTestRandomBitCorrelations15Test {
    pub base: TestWithPlatform,
}

rt::derives!(RandomNumberGeneratorIsolateTestRandomBitCorrelations15Test, base: TestWithPlatform);

impl RandomNumberGeneratorIsolateTestRandomBitCorrelations15Test {
    pub unsafe fn test_body(&self) { random_bit_correlation(15); }
}

pub static RANDOM_NUMBER_GENERATOR_ISOLATE_TEST_RANDOM_BIT_CORRELATIONS15_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_random_number_generator_isolate_test_random_bit_correlations15_test_test_info() {
    *RANDOM_NUMBER_GENERATOR_ISOLATE_TEST_RANDOM_BIT_CORRELATIONS15_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"RandomNumberGeneratorIsolateTest".p(), rt::zeroed!(allocator<i8>))).0), c"RandomBitCorrelations15".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/base/utils/random-number-generator-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 388)).0), get_type_id_test_with_platform_with_default_platform_mixin(), SuiteApiResolver::<TestWithPlatform>::get_set_up_case_or_suite(c"../../test/unittests/base/utils/random-number-generator-unittest.cc".p(), 388), SuiteApiResolver::<TestWithPlatform>::get_tear_down_case_or_suite(c"../../test/unittests/base/utils/random-number-generator-unittest.cc".p(), 388), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrRandomNumberGeneratorIsolateTestRandomBitCorrelations15Test>(TestFactoryImpl::<RandomNumberGeneratorIsolateTestRandomBitCorrelations15Test>::new_random_number_generator_isolate_test_random_bit_correlations15_test())).0).release().cast())
    };
}

impl RandomNumberGeneratorIsolateTestRandomBitCorrelations15Test {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithPlatform::construct(self);
        self.m().vptr =
            Ptr::new(rt::table!(RANDOM_NUMBER_GENERATOR_ISOLATE_TEST_RANDOM_BIT_CORRELATIONS15_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithPlatform::destroy(self); }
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
    type_info: ptr::null(),
    slots: RandomNumberGeneratorIsolateTestRandomBitCorrelations15TestVtable {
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
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RandomNumberGeneratorIsolateTestRandomBitCorrelations16Test {
    pub base: TestWithPlatform,
}

rt::derives!(RandomNumberGeneratorIsolateTestRandomBitCorrelations16Test, base: TestWithPlatform);

impl RandomNumberGeneratorIsolateTestRandomBitCorrelations16Test {
    pub unsafe fn test_body(&self) { random_bit_correlation(16); }
}

pub static RANDOM_NUMBER_GENERATOR_ISOLATE_TEST_RANDOM_BIT_CORRELATIONS16_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_random_number_generator_isolate_test_random_bit_correlations16_test_test_info() {
    *RANDOM_NUMBER_GENERATOR_ISOLATE_TEST_RANDOM_BIT_CORRELATIONS16_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"RandomNumberGeneratorIsolateTest".p(), rt::zeroed!(allocator<i8>))).0), c"RandomBitCorrelations16".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/base/utils/random-number-generator-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 389)).0), get_type_id_test_with_platform_with_default_platform_mixin(), SuiteApiResolver::<TestWithPlatform>::get_set_up_case_or_suite(c"../../test/unittests/base/utils/random-number-generator-unittest.cc".p(), 389), SuiteApiResolver::<TestWithPlatform>::get_tear_down_case_or_suite(c"../../test/unittests/base/utils/random-number-generator-unittest.cc".p(), 389), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrRandomNumberGeneratorIsolateTestRandomBitCorrelations16Test>(TestFactoryImpl::<RandomNumberGeneratorIsolateTestRandomBitCorrelations16Test>::new_random_number_generator_isolate_test_random_bit_correlations16_test())).0).release().cast())
    };
}

impl RandomNumberGeneratorIsolateTestRandomBitCorrelations16Test {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithPlatform::construct(self);
        self.m().vptr =
            Ptr::new(rt::table!(RANDOM_NUMBER_GENERATOR_ISOLATE_TEST_RANDOM_BIT_CORRELATIONS16_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithPlatform::destroy(self); }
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
    type_info: ptr::null(),
    slots: RandomNumberGeneratorIsolateTestRandomBitCorrelations16TestVtable {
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
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RandomNumberGeneratorIsolateTestRandomBitCorrelations17Test {
    pub base: TestWithPlatform,
}

rt::derives!(RandomNumberGeneratorIsolateTestRandomBitCorrelations17Test, base: TestWithPlatform);

impl RandomNumberGeneratorIsolateTestRandomBitCorrelations17Test {
    pub unsafe fn test_body(&self) { random_bit_correlation(17); }
}

pub static RANDOM_NUMBER_GENERATOR_ISOLATE_TEST_RANDOM_BIT_CORRELATIONS17_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_random_number_generator_isolate_test_random_bit_correlations17_test_test_info() {
    *RANDOM_NUMBER_GENERATOR_ISOLATE_TEST_RANDOM_BIT_CORRELATIONS17_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"RandomNumberGeneratorIsolateTest".p(), rt::zeroed!(allocator<i8>))).0), c"RandomBitCorrelations17".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/base/utils/random-number-generator-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 390)).0), get_type_id_test_with_platform_with_default_platform_mixin(), SuiteApiResolver::<TestWithPlatform>::get_set_up_case_or_suite(c"../../test/unittests/base/utils/random-number-generator-unittest.cc".p(), 390), SuiteApiResolver::<TestWithPlatform>::get_tear_down_case_or_suite(c"../../test/unittests/base/utils/random-number-generator-unittest.cc".p(), 390), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrRandomNumberGeneratorIsolateTestRandomBitCorrelations17Test>(TestFactoryImpl::<RandomNumberGeneratorIsolateTestRandomBitCorrelations17Test>::new_random_number_generator_isolate_test_random_bit_correlations17_test())).0).release().cast())
    };
}

impl RandomNumberGeneratorIsolateTestRandomBitCorrelations17Test {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithPlatform::construct(self);
        self.m().vptr =
            Ptr::new(rt::table!(RANDOM_NUMBER_GENERATOR_ISOLATE_TEST_RANDOM_BIT_CORRELATIONS17_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithPlatform::destroy(self); }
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
    type_info: ptr::null(),
    slots: RandomNumberGeneratorIsolateTestRandomBitCorrelations17TestVtable {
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
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RandomNumberGeneratorIsolateTestRandomBitCorrelations18Test {
    pub base: TestWithPlatform,
}

rt::derives!(RandomNumberGeneratorIsolateTestRandomBitCorrelations18Test, base: TestWithPlatform);

impl RandomNumberGeneratorIsolateTestRandomBitCorrelations18Test {
    pub unsafe fn test_body(&self) { random_bit_correlation(18); }
}

pub static RANDOM_NUMBER_GENERATOR_ISOLATE_TEST_RANDOM_BIT_CORRELATIONS18_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_random_number_generator_isolate_test_random_bit_correlations18_test_test_info() {
    *RANDOM_NUMBER_GENERATOR_ISOLATE_TEST_RANDOM_BIT_CORRELATIONS18_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"RandomNumberGeneratorIsolateTest".p(), rt::zeroed!(allocator<i8>))).0), c"RandomBitCorrelations18".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/base/utils/random-number-generator-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 391)).0), get_type_id_test_with_platform_with_default_platform_mixin(), SuiteApiResolver::<TestWithPlatform>::get_set_up_case_or_suite(c"../../test/unittests/base/utils/random-number-generator-unittest.cc".p(), 391), SuiteApiResolver::<TestWithPlatform>::get_tear_down_case_or_suite(c"../../test/unittests/base/utils/random-number-generator-unittest.cc".p(), 391), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrRandomNumberGeneratorIsolateTestRandomBitCorrelations18Test>(TestFactoryImpl::<RandomNumberGeneratorIsolateTestRandomBitCorrelations18Test>::new_random_number_generator_isolate_test_random_bit_correlations18_test())).0).release().cast())
    };
}

impl RandomNumberGeneratorIsolateTestRandomBitCorrelations18Test {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithPlatform::construct(self);
        self.m().vptr =
            Ptr::new(rt::table!(RANDOM_NUMBER_GENERATOR_ISOLATE_TEST_RANDOM_BIT_CORRELATIONS18_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithPlatform::destroy(self); }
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
    type_info: ptr::null(),
    slots: RandomNumberGeneratorIsolateTestRandomBitCorrelations18TestVtable {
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
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RandomNumberGeneratorIsolateTestRandomBitCorrelations19Test {
    pub base: TestWithPlatform,
}

rt::derives!(RandomNumberGeneratorIsolateTestRandomBitCorrelations19Test, base: TestWithPlatform);

impl RandomNumberGeneratorIsolateTestRandomBitCorrelations19Test {
    pub unsafe fn test_body(&self) { random_bit_correlation(19); }
}

pub static RANDOM_NUMBER_GENERATOR_ISOLATE_TEST_RANDOM_BIT_CORRELATIONS19_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_random_number_generator_isolate_test_random_bit_correlations19_test_test_info() {
    *RANDOM_NUMBER_GENERATOR_ISOLATE_TEST_RANDOM_BIT_CORRELATIONS19_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"RandomNumberGeneratorIsolateTest".p(), rt::zeroed!(allocator<i8>))).0), c"RandomBitCorrelations19".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/base/utils/random-number-generator-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 392)).0), get_type_id_test_with_platform_with_default_platform_mixin(), SuiteApiResolver::<TestWithPlatform>::get_set_up_case_or_suite(c"../../test/unittests/base/utils/random-number-generator-unittest.cc".p(), 392), SuiteApiResolver::<TestWithPlatform>::get_tear_down_case_or_suite(c"../../test/unittests/base/utils/random-number-generator-unittest.cc".p(), 392), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrRandomNumberGeneratorIsolateTestRandomBitCorrelations19Test>(TestFactoryImpl::<RandomNumberGeneratorIsolateTestRandomBitCorrelations19Test>::new_random_number_generator_isolate_test_random_bit_correlations19_test())).0).release().cast())
    };
}

impl RandomNumberGeneratorIsolateTestRandomBitCorrelations19Test {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithPlatform::construct(self);
        self.m().vptr =
            Ptr::new(rt::table!(RANDOM_NUMBER_GENERATOR_ISOLATE_TEST_RANDOM_BIT_CORRELATIONS19_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithPlatform::destroy(self); }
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
    type_info: ptr::null(),
    slots: RandomNumberGeneratorIsolateTestRandomBitCorrelations19TestVtable {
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
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RandomNumberGeneratorIsolateTestRandomBitCorrelations20Test {
    pub base: TestWithPlatform,
}

rt::derives!(RandomNumberGeneratorIsolateTestRandomBitCorrelations20Test, base: TestWithPlatform);

impl RandomNumberGeneratorIsolateTestRandomBitCorrelations20Test {
    pub unsafe fn test_body(&self) { random_bit_correlation(20); }
}

pub static RANDOM_NUMBER_GENERATOR_ISOLATE_TEST_RANDOM_BIT_CORRELATIONS20_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_random_number_generator_isolate_test_random_bit_correlations20_test_test_info() {
    *RANDOM_NUMBER_GENERATOR_ISOLATE_TEST_RANDOM_BIT_CORRELATIONS20_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"RandomNumberGeneratorIsolateTest".p(), rt::zeroed!(allocator<i8>))).0), c"RandomBitCorrelations20".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/base/utils/random-number-generator-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 393)).0), get_type_id_test_with_platform_with_default_platform_mixin(), SuiteApiResolver::<TestWithPlatform>::get_set_up_case_or_suite(c"../../test/unittests/base/utils/random-number-generator-unittest.cc".p(), 393), SuiteApiResolver::<TestWithPlatform>::get_tear_down_case_or_suite(c"../../test/unittests/base/utils/random-number-generator-unittest.cc".p(), 393), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrRandomNumberGeneratorIsolateTestRandomBitCorrelations20Test>(TestFactoryImpl::<RandomNumberGeneratorIsolateTestRandomBitCorrelations20Test>::new_random_number_generator_isolate_test_random_bit_correlations20_test())).0).release().cast())
    };
}

impl RandomNumberGeneratorIsolateTestRandomBitCorrelations20Test {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithPlatform::construct(self);
        self.m().vptr =
            Ptr::new(rt::table!(RANDOM_NUMBER_GENERATOR_ISOLATE_TEST_RANDOM_BIT_CORRELATIONS20_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithPlatform::destroy(self); }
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
    type_info: ptr::null(),
    slots: RandomNumberGeneratorIsolateTestRandomBitCorrelations20TestVtable {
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
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RandomNumberGeneratorIsolateTestRandomBitCorrelations21Test {
    pub base: TestWithPlatform,
}

rt::derives!(RandomNumberGeneratorIsolateTestRandomBitCorrelations21Test, base: TestWithPlatform);

impl RandomNumberGeneratorIsolateTestRandomBitCorrelations21Test {
    pub unsafe fn test_body(&self) { random_bit_correlation(21); }
}

pub static RANDOM_NUMBER_GENERATOR_ISOLATE_TEST_RANDOM_BIT_CORRELATIONS21_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_random_number_generator_isolate_test_random_bit_correlations21_test_test_info() {
    *RANDOM_NUMBER_GENERATOR_ISOLATE_TEST_RANDOM_BIT_CORRELATIONS21_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"RandomNumberGeneratorIsolateTest".p(), rt::zeroed!(allocator<i8>))).0), c"RandomBitCorrelations21".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/base/utils/random-number-generator-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 394)).0), get_type_id_test_with_platform_with_default_platform_mixin(), SuiteApiResolver::<TestWithPlatform>::get_set_up_case_or_suite(c"../../test/unittests/base/utils/random-number-generator-unittest.cc".p(), 394), SuiteApiResolver::<TestWithPlatform>::get_tear_down_case_or_suite(c"../../test/unittests/base/utils/random-number-generator-unittest.cc".p(), 394), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrRandomNumberGeneratorIsolateTestRandomBitCorrelations21Test>(TestFactoryImpl::<RandomNumberGeneratorIsolateTestRandomBitCorrelations21Test>::new_random_number_generator_isolate_test_random_bit_correlations21_test())).0).release().cast())
    };
}

impl RandomNumberGeneratorIsolateTestRandomBitCorrelations21Test {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithPlatform::construct(self);
        self.m().vptr =
            Ptr::new(rt::table!(RANDOM_NUMBER_GENERATOR_ISOLATE_TEST_RANDOM_BIT_CORRELATIONS21_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithPlatform::destroy(self); }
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
    type_info: ptr::null(),
    slots: RandomNumberGeneratorIsolateTestRandomBitCorrelations21TestVtable {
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
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RandomNumberGeneratorIsolateTestRandomBitCorrelations22Test {
    pub base: TestWithPlatform,
}

rt::derives!(RandomNumberGeneratorIsolateTestRandomBitCorrelations22Test, base: TestWithPlatform);

impl RandomNumberGeneratorIsolateTestRandomBitCorrelations22Test {
    pub unsafe fn test_body(&self) { random_bit_correlation(22); }
}

pub static RANDOM_NUMBER_GENERATOR_ISOLATE_TEST_RANDOM_BIT_CORRELATIONS22_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_random_number_generator_isolate_test_random_bit_correlations22_test_test_info() {
    *RANDOM_NUMBER_GENERATOR_ISOLATE_TEST_RANDOM_BIT_CORRELATIONS22_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"RandomNumberGeneratorIsolateTest".p(), rt::zeroed!(allocator<i8>))).0), c"RandomBitCorrelations22".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/base/utils/random-number-generator-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 395)).0), get_type_id_test_with_platform_with_default_platform_mixin(), SuiteApiResolver::<TestWithPlatform>::get_set_up_case_or_suite(c"../../test/unittests/base/utils/random-number-generator-unittest.cc".p(), 395), SuiteApiResolver::<TestWithPlatform>::get_tear_down_case_or_suite(c"../../test/unittests/base/utils/random-number-generator-unittest.cc".p(), 395), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrRandomNumberGeneratorIsolateTestRandomBitCorrelations22Test>(TestFactoryImpl::<RandomNumberGeneratorIsolateTestRandomBitCorrelations22Test>::new_random_number_generator_isolate_test_random_bit_correlations22_test())).0).release().cast())
    };
}

impl RandomNumberGeneratorIsolateTestRandomBitCorrelations22Test {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithPlatform::construct(self);
        self.m().vptr =
            Ptr::new(rt::table!(RANDOM_NUMBER_GENERATOR_ISOLATE_TEST_RANDOM_BIT_CORRELATIONS22_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithPlatform::destroy(self); }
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
    type_info: ptr::null(),
    slots: RandomNumberGeneratorIsolateTestRandomBitCorrelations22TestVtable {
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
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RandomNumberGeneratorIsolateTestRandomBitCorrelations23Test {
    pub base: TestWithPlatform,
}

rt::derives!(RandomNumberGeneratorIsolateTestRandomBitCorrelations23Test, base: TestWithPlatform);

impl RandomNumberGeneratorIsolateTestRandomBitCorrelations23Test {
    pub unsafe fn test_body(&self) { random_bit_correlation(23); }
}

pub static RANDOM_NUMBER_GENERATOR_ISOLATE_TEST_RANDOM_BIT_CORRELATIONS23_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_random_number_generator_isolate_test_random_bit_correlations23_test_test_info() {
    *RANDOM_NUMBER_GENERATOR_ISOLATE_TEST_RANDOM_BIT_CORRELATIONS23_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"RandomNumberGeneratorIsolateTest".p(), rt::zeroed!(allocator<i8>))).0), c"RandomBitCorrelations23".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/base/utils/random-number-generator-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 396)).0), get_type_id_test_with_platform_with_default_platform_mixin(), SuiteApiResolver::<TestWithPlatform>::get_set_up_case_or_suite(c"../../test/unittests/base/utils/random-number-generator-unittest.cc".p(), 396), SuiteApiResolver::<TestWithPlatform>::get_tear_down_case_or_suite(c"../../test/unittests/base/utils/random-number-generator-unittest.cc".p(), 396), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrRandomNumberGeneratorIsolateTestRandomBitCorrelations23Test>(TestFactoryImpl::<RandomNumberGeneratorIsolateTestRandomBitCorrelations23Test>::new_random_number_generator_isolate_test_random_bit_correlations23_test())).0).release().cast())
    };
}

impl RandomNumberGeneratorIsolateTestRandomBitCorrelations23Test {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithPlatform::construct(self);
        self.m().vptr =
            Ptr::new(rt::table!(RANDOM_NUMBER_GENERATOR_ISOLATE_TEST_RANDOM_BIT_CORRELATIONS23_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithPlatform::destroy(self); }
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
    type_info: ptr::null(),
    slots: RandomNumberGeneratorIsolateTestRandomBitCorrelations23TestVtable {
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
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RandomNumberGeneratorIsolateTestRandomBitCorrelations24Test {
    pub base: TestWithPlatform,
}

rt::derives!(RandomNumberGeneratorIsolateTestRandomBitCorrelations24Test, base: TestWithPlatform);

impl RandomNumberGeneratorIsolateTestRandomBitCorrelations24Test {
    pub unsafe fn test_body(&self) { random_bit_correlation(24); }
}

pub static RANDOM_NUMBER_GENERATOR_ISOLATE_TEST_RANDOM_BIT_CORRELATIONS24_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_random_number_generator_isolate_test_random_bit_correlations24_test_test_info() {
    *RANDOM_NUMBER_GENERATOR_ISOLATE_TEST_RANDOM_BIT_CORRELATIONS24_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"RandomNumberGeneratorIsolateTest".p(), rt::zeroed!(allocator<i8>))).0), c"RandomBitCorrelations24".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/base/utils/random-number-generator-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 397)).0), get_type_id_test_with_platform_with_default_platform_mixin(), SuiteApiResolver::<TestWithPlatform>::get_set_up_case_or_suite(c"../../test/unittests/base/utils/random-number-generator-unittest.cc".p(), 397), SuiteApiResolver::<TestWithPlatform>::get_tear_down_case_or_suite(c"../../test/unittests/base/utils/random-number-generator-unittest.cc".p(), 397), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrRandomNumberGeneratorIsolateTestRandomBitCorrelations24Test>(TestFactoryImpl::<RandomNumberGeneratorIsolateTestRandomBitCorrelations24Test>::new_random_number_generator_isolate_test_random_bit_correlations24_test())).0).release().cast())
    };
}

impl RandomNumberGeneratorIsolateTestRandomBitCorrelations24Test {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithPlatform::construct(self);
        self.m().vptr =
            Ptr::new(rt::table!(RANDOM_NUMBER_GENERATOR_ISOLATE_TEST_RANDOM_BIT_CORRELATIONS24_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithPlatform::destroy(self); }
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
    type_info: ptr::null(),
    slots: RandomNumberGeneratorIsolateTestRandomBitCorrelations24TestVtable {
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
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RandomNumberGeneratorIsolateTestRandomBitCorrelations25Test {
    pub base: TestWithPlatform,
}

rt::derives!(RandomNumberGeneratorIsolateTestRandomBitCorrelations25Test, base: TestWithPlatform);

impl RandomNumberGeneratorIsolateTestRandomBitCorrelations25Test {
    pub unsafe fn test_body(&self) { random_bit_correlation(25); }
}

pub static RANDOM_NUMBER_GENERATOR_ISOLATE_TEST_RANDOM_BIT_CORRELATIONS25_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_random_number_generator_isolate_test_random_bit_correlations25_test_test_info() {
    *RANDOM_NUMBER_GENERATOR_ISOLATE_TEST_RANDOM_BIT_CORRELATIONS25_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"RandomNumberGeneratorIsolateTest".p(), rt::zeroed!(allocator<i8>))).0), c"RandomBitCorrelations25".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/base/utils/random-number-generator-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 398)).0), get_type_id_test_with_platform_with_default_platform_mixin(), SuiteApiResolver::<TestWithPlatform>::get_set_up_case_or_suite(c"../../test/unittests/base/utils/random-number-generator-unittest.cc".p(), 398), SuiteApiResolver::<TestWithPlatform>::get_tear_down_case_or_suite(c"../../test/unittests/base/utils/random-number-generator-unittest.cc".p(), 398), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrRandomNumberGeneratorIsolateTestRandomBitCorrelations25Test>(TestFactoryImpl::<RandomNumberGeneratorIsolateTestRandomBitCorrelations25Test>::new_random_number_generator_isolate_test_random_bit_correlations25_test())).0).release().cast())
    };
}

impl RandomNumberGeneratorIsolateTestRandomBitCorrelations25Test {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithPlatform::construct(self);
        self.m().vptr =
            Ptr::new(rt::table!(RANDOM_NUMBER_GENERATOR_ISOLATE_TEST_RANDOM_BIT_CORRELATIONS25_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithPlatform::destroy(self); }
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
    type_info: ptr::null(),
    slots: RandomNumberGeneratorIsolateTestRandomBitCorrelations25TestVtable {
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
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RandomNumberGeneratorIsolateTestRandomBitCorrelations26Test {
    pub base: TestWithPlatform,
}

rt::derives!(RandomNumberGeneratorIsolateTestRandomBitCorrelations26Test, base: TestWithPlatform);

impl RandomNumberGeneratorIsolateTestRandomBitCorrelations26Test {
    pub unsafe fn test_body(&self) { random_bit_correlation(26); }
}

pub static RANDOM_NUMBER_GENERATOR_ISOLATE_TEST_RANDOM_BIT_CORRELATIONS26_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_random_number_generator_isolate_test_random_bit_correlations26_test_test_info() {
    *RANDOM_NUMBER_GENERATOR_ISOLATE_TEST_RANDOM_BIT_CORRELATIONS26_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"RandomNumberGeneratorIsolateTest".p(), rt::zeroed!(allocator<i8>))).0), c"RandomBitCorrelations26".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/base/utils/random-number-generator-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 399)).0), get_type_id_test_with_platform_with_default_platform_mixin(), SuiteApiResolver::<TestWithPlatform>::get_set_up_case_or_suite(c"../../test/unittests/base/utils/random-number-generator-unittest.cc".p(), 399), SuiteApiResolver::<TestWithPlatform>::get_tear_down_case_or_suite(c"../../test/unittests/base/utils/random-number-generator-unittest.cc".p(), 399), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrRandomNumberGeneratorIsolateTestRandomBitCorrelations26Test>(TestFactoryImpl::<RandomNumberGeneratorIsolateTestRandomBitCorrelations26Test>::new_random_number_generator_isolate_test_random_bit_correlations26_test())).0).release().cast())
    };
}

impl RandomNumberGeneratorIsolateTestRandomBitCorrelations26Test {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithPlatform::construct(self);
        self.m().vptr =
            Ptr::new(rt::table!(RANDOM_NUMBER_GENERATOR_ISOLATE_TEST_RANDOM_BIT_CORRELATIONS26_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithPlatform::destroy(self); }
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
    type_info: ptr::null(),
    slots: RandomNumberGeneratorIsolateTestRandomBitCorrelations26TestVtable {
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
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RandomNumberGeneratorIsolateTestRandomBitCorrelations27Test {
    pub base: TestWithPlatform,
}

rt::derives!(RandomNumberGeneratorIsolateTestRandomBitCorrelations27Test, base: TestWithPlatform);

impl RandomNumberGeneratorIsolateTestRandomBitCorrelations27Test {
    pub unsafe fn test_body(&self) { random_bit_correlation(27); }
}

pub static RANDOM_NUMBER_GENERATOR_ISOLATE_TEST_RANDOM_BIT_CORRELATIONS27_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_random_number_generator_isolate_test_random_bit_correlations27_test_test_info() {
    *RANDOM_NUMBER_GENERATOR_ISOLATE_TEST_RANDOM_BIT_CORRELATIONS27_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"RandomNumberGeneratorIsolateTest".p(), rt::zeroed!(allocator<i8>))).0), c"RandomBitCorrelations27".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/base/utils/random-number-generator-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 400)).0), get_type_id_test_with_platform_with_default_platform_mixin(), SuiteApiResolver::<TestWithPlatform>::get_set_up_case_or_suite(c"../../test/unittests/base/utils/random-number-generator-unittest.cc".p(), 400), SuiteApiResolver::<TestWithPlatform>::get_tear_down_case_or_suite(c"../../test/unittests/base/utils/random-number-generator-unittest.cc".p(), 400), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrRandomNumberGeneratorIsolateTestRandomBitCorrelations27Test>(TestFactoryImpl::<RandomNumberGeneratorIsolateTestRandomBitCorrelations27Test>::new_random_number_generator_isolate_test_random_bit_correlations27_test())).0).release().cast())
    };
}

impl RandomNumberGeneratorIsolateTestRandomBitCorrelations27Test {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithPlatform::construct(self);
        self.m().vptr =
            Ptr::new(rt::table!(RANDOM_NUMBER_GENERATOR_ISOLATE_TEST_RANDOM_BIT_CORRELATIONS27_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithPlatform::destroy(self); }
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
    type_info: ptr::null(),
    slots: RandomNumberGeneratorIsolateTestRandomBitCorrelations27TestVtable {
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
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RandomNumberGeneratorIsolateTestRandomBitCorrelations28Test {
    pub base: TestWithPlatform,
}

rt::derives!(RandomNumberGeneratorIsolateTestRandomBitCorrelations28Test, base: TestWithPlatform);

impl RandomNumberGeneratorIsolateTestRandomBitCorrelations28Test {
    pub unsafe fn test_body(&self) { random_bit_correlation(28); }
}

pub static RANDOM_NUMBER_GENERATOR_ISOLATE_TEST_RANDOM_BIT_CORRELATIONS28_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_random_number_generator_isolate_test_random_bit_correlations28_test_test_info() {
    *RANDOM_NUMBER_GENERATOR_ISOLATE_TEST_RANDOM_BIT_CORRELATIONS28_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"RandomNumberGeneratorIsolateTest".p(), rt::zeroed!(allocator<i8>))).0), c"RandomBitCorrelations28".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/base/utils/random-number-generator-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 401)).0), get_type_id_test_with_platform_with_default_platform_mixin(), SuiteApiResolver::<TestWithPlatform>::get_set_up_case_or_suite(c"../../test/unittests/base/utils/random-number-generator-unittest.cc".p(), 401), SuiteApiResolver::<TestWithPlatform>::get_tear_down_case_or_suite(c"../../test/unittests/base/utils/random-number-generator-unittest.cc".p(), 401), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrRandomNumberGeneratorIsolateTestRandomBitCorrelations28Test>(TestFactoryImpl::<RandomNumberGeneratorIsolateTestRandomBitCorrelations28Test>::new_random_number_generator_isolate_test_random_bit_correlations28_test())).0).release().cast())
    };
}

impl RandomNumberGeneratorIsolateTestRandomBitCorrelations28Test {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithPlatform::construct(self);
        self.m().vptr =
            Ptr::new(rt::table!(RANDOM_NUMBER_GENERATOR_ISOLATE_TEST_RANDOM_BIT_CORRELATIONS28_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithPlatform::destroy(self); }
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
    type_info: ptr::null(),
    slots: RandomNumberGeneratorIsolateTestRandomBitCorrelations28TestVtable {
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
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RandomNumberGeneratorIsolateTestRandomBitCorrelations29Test {
    pub base: TestWithPlatform,
}

rt::derives!(RandomNumberGeneratorIsolateTestRandomBitCorrelations29Test, base: TestWithPlatform);

impl RandomNumberGeneratorIsolateTestRandomBitCorrelations29Test {
    pub unsafe fn test_body(&self) { random_bit_correlation(29); }
}

pub static RANDOM_NUMBER_GENERATOR_ISOLATE_TEST_RANDOM_BIT_CORRELATIONS29_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_random_number_generator_isolate_test_random_bit_correlations29_test_test_info() {
    *RANDOM_NUMBER_GENERATOR_ISOLATE_TEST_RANDOM_BIT_CORRELATIONS29_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"RandomNumberGeneratorIsolateTest".p(), rt::zeroed!(allocator<i8>))).0), c"RandomBitCorrelations29".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/base/utils/random-number-generator-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 402)).0), get_type_id_test_with_platform_with_default_platform_mixin(), SuiteApiResolver::<TestWithPlatform>::get_set_up_case_or_suite(c"../../test/unittests/base/utils/random-number-generator-unittest.cc".p(), 402), SuiteApiResolver::<TestWithPlatform>::get_tear_down_case_or_suite(c"../../test/unittests/base/utils/random-number-generator-unittest.cc".p(), 402), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrRandomNumberGeneratorIsolateTestRandomBitCorrelations29Test>(TestFactoryImpl::<RandomNumberGeneratorIsolateTestRandomBitCorrelations29Test>::new_random_number_generator_isolate_test_random_bit_correlations29_test())).0).release().cast())
    };
}

impl RandomNumberGeneratorIsolateTestRandomBitCorrelations29Test {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithPlatform::construct(self);
        self.m().vptr =
            Ptr::new(rt::table!(RANDOM_NUMBER_GENERATOR_ISOLATE_TEST_RANDOM_BIT_CORRELATIONS29_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithPlatform::destroy(self); }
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
    type_info: ptr::null(),
    slots: RandomNumberGeneratorIsolateTestRandomBitCorrelations29TestVtable {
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
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RandomNumberGeneratorIsolateTestRandomBitCorrelations30Test {
    pub base: TestWithPlatform,
}

rt::derives!(RandomNumberGeneratorIsolateTestRandomBitCorrelations30Test, base: TestWithPlatform);

impl RandomNumberGeneratorIsolateTestRandomBitCorrelations30Test {
    pub unsafe fn test_body(&self) { random_bit_correlation(30); }
}

pub static RANDOM_NUMBER_GENERATOR_ISOLATE_TEST_RANDOM_BIT_CORRELATIONS30_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_random_number_generator_isolate_test_random_bit_correlations30_test_test_info() {
    *RANDOM_NUMBER_GENERATOR_ISOLATE_TEST_RANDOM_BIT_CORRELATIONS30_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"RandomNumberGeneratorIsolateTest".p(), rt::zeroed!(allocator<i8>))).0), c"RandomBitCorrelations30".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/base/utils/random-number-generator-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 403)).0), get_type_id_test_with_platform_with_default_platform_mixin(), SuiteApiResolver::<TestWithPlatform>::get_set_up_case_or_suite(c"../../test/unittests/base/utils/random-number-generator-unittest.cc".p(), 403), SuiteApiResolver::<TestWithPlatform>::get_tear_down_case_or_suite(c"../../test/unittests/base/utils/random-number-generator-unittest.cc".p(), 403), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrRandomNumberGeneratorIsolateTestRandomBitCorrelations30Test>(TestFactoryImpl::<RandomNumberGeneratorIsolateTestRandomBitCorrelations30Test>::new_random_number_generator_isolate_test_random_bit_correlations30_test())).0).release().cast())
    };
}

impl RandomNumberGeneratorIsolateTestRandomBitCorrelations30Test {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithPlatform::construct(self);
        self.m().vptr =
            Ptr::new(rt::table!(RANDOM_NUMBER_GENERATOR_ISOLATE_TEST_RANDOM_BIT_CORRELATIONS30_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithPlatform::destroy(self); }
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
    type_info: ptr::null(),
    slots: RandomNumberGeneratorIsolateTestRandomBitCorrelations30TestVtable {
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
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RandomNumberGeneratorIsolateTestRandomBitCorrelations31Test {
    pub base: TestWithPlatform,
}

rt::derives!(RandomNumberGeneratorIsolateTestRandomBitCorrelations31Test, base: TestWithPlatform);

impl RandomNumberGeneratorIsolateTestRandomBitCorrelations31Test {
    pub unsafe fn test_body(&self) { random_bit_correlation(31); }
}

pub static RANDOM_NUMBER_GENERATOR_ISOLATE_TEST_RANDOM_BIT_CORRELATIONS31_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_random_number_generator_isolate_test_random_bit_correlations31_test_test_info() {
    *RANDOM_NUMBER_GENERATOR_ISOLATE_TEST_RANDOM_BIT_CORRELATIONS31_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"RandomNumberGeneratorIsolateTest".p(), rt::zeroed!(allocator<i8>))).0), c"RandomBitCorrelations31".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/base/utils/random-number-generator-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 404)).0), get_type_id_test_with_platform_with_default_platform_mixin(), SuiteApiResolver::<TestWithPlatform>::get_set_up_case_or_suite(c"../../test/unittests/base/utils/random-number-generator-unittest.cc".p(), 404), SuiteApiResolver::<TestWithPlatform>::get_tear_down_case_or_suite(c"../../test/unittests/base/utils/random-number-generator-unittest.cc".p(), 404), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrRandomNumberGeneratorIsolateTestRandomBitCorrelations31Test>(TestFactoryImpl::<RandomNumberGeneratorIsolateTestRandomBitCorrelations31Test>::new_random_number_generator_isolate_test_random_bit_correlations31_test())).0).release().cast())
    };
}

impl RandomNumberGeneratorIsolateTestRandomBitCorrelations31Test {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithPlatform::construct(self);
        self.m().vptr =
            Ptr::new(rt::table!(RANDOM_NUMBER_GENERATOR_ISOLATE_TEST_RANDOM_BIT_CORRELATIONS31_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithPlatform::destroy(self); }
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
    type_info: ptr::null(),
    slots: RandomNumberGeneratorIsolateTestRandomBitCorrelations31TestVtable {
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
    },
},));
