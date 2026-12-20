// Copyright 2014 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/base/utils/random-number-generator-unittest.cc

use crate::include::v8_local_handle::HandleScope;
use crate::lib::__algorithm::sort::sort___wrap_iter_usize_ptr;
use crate::lib::__memory::allocator::allocator;
use crate::lib::__memory::unique_ptr::{
    __Cr_unique_ptr_67e8_c67e8, __Cr_unique_ptr_794c_2794c, __Cr_unique_ptr_9435_a9435, __Cr_unique_ptr_b1e6_2b1e6,
    __Cr_unique_ptr_d5e6_fd5e6, __Cr_unique_ptr_eb87_0eb87, __Cr_unique_ptr_f014_ff014, make_unique_T_712,
    unique_ptr_0000, unique_ptr_1d4c, unique_ptr_200e, unique_ptr_30e3, unique_ptr_3abf, unique_ptr_4507,
    unique_ptr_4ae2, unique_ptr_4e93, unique_ptr_570b, unique_ptr_7394, unique_ptr_761c, unique_ptr_8687,
    unique_ptr_90d8, unique_ptr_9101, unique_ptr_9a50, unique_ptr_DeathTest, unique_ptr_a8a2, unique_ptr_aada,
    unique_ptr_ab7e, unique_ptr_b0ba, unique_ptr_b365, unique_ptr_c382, unique_ptr_c73b, unique_ptr_c759,
    unique_ptr_d35b, unique_ptr_d52e, unique_ptr_d5ab, unique_ptr_f1ea, unique_ptr_fceb, unique_ptr_fe42,
};
use crate::lib::__string::char_traits::char_traits_i8;
use crate::lib::__vector::vector::vector_ElementOfImplCorpusType;
use crate::lib::initializer_list::initializer_list;
use crate::lib::string::basic_string;
use crate::lib::string_view::basic_string_view;
use crate::lib::unordered_set::unordered_set_usize;
use crate::src::base::logging::V8_Fatal;
use crate::src::base::macros::base_bit_cast_T_144_2b5b3;
use crate::src::base::utils::random_number_generator::RandomNumberGenerator;
use crate::src::copies::base::logging::CmpEQImpl_isize_isize;
use crate::src::execution::isolate::Isolate;
use crate::src::flags::flags::v8_flags;
use crate::src::utils::utils::PrintF;
use crate::test_::common::flag_utils::FlagScope;
use crate::test_::unittests::copies::lib::__algorithm::adjacent_find::adjacent_find___wrap_iter_usize_ptr;
use crate::test_::unittests::copies::src::base::logging::CmpLEImpl_f64_i32;
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::gtest::{
    CmpHelperLE_f64_f64, CmpHelperLE_i32_i32, CmpHelperLT_f64_f64, CmpHelperLT_i32_i32, CmpHelperLT_usize_usize,
    TestWithParam_i32,
};
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::GetTypeId_TestWithPlatform;
use crate::test_::unittests::test_utils::{IsolateWrapper, WithDefaultPlatformMixin, kNoCounters};
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    AssertHelper, EqHelper, Test, TestInfo, Test_Setup_should_be_spelled_SetUp, UnitTest, WithParamInterface,
    WithParamInterface_vtable,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::{
    AssertionResult, AssertionResultExpectation,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_matchers::Matcher_string_ref;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_param_test::Values_i32_i32_i32_i32_aead;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_test_part::TestPartResult;
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_death_test_internal::{
    DeathTest, DeathTest_ReturnSentinel, DeathTest_vtable, MakeDeathTestMatcher,
};
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    AlwaysFalse, CodeLocation, SuiteApiResolver, TestFactoryBase, TestFactoryImpl,
};
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_param_util::{
    ParamGenerator, ParameterizedTestSuiteInfo, ParameterizedTestSuiteRegistry, TestMetaFactory, TestMetaFactoryBase,
    TestParamInfo, ValueArray_i32_i32_i32_i32_ed0c, internal_DefaultParamName_T_384_a79d7,
};
use crate::third_party::googletest::src::googletest::src::gtest::{
    AlwaysTrue, GetBoolAssertionFailureMessage, GetTestTypeId, MakeAndRegisterTestInfo,
};
use crate::third_party::googletest::src::googletest::src::gtest_death_test::{
    DeathTestImpl, ExitedUnsuccessfully, ForkingDeathTest,
};
use rt::offset_of;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RandomNumberGeneratorTest {
    pub base: TestWithParam_i32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RandomNumberGeneratorTest_vtable {
    pub destroy: unsafe fn(*mut RandomNumberGeneratorTest),
    pub delete: unsafe fn(*mut RandomNumberGeneratorTest),
    pub SetUp: unsafe fn(*mut RandomNumberGeneratorTest),
    pub TearDown: unsafe fn(*mut RandomNumberGeneratorTest),
    pub TestBody: unsafe fn(*mut RandomNumberGeneratorTest),
    pub Setup: unsafe fn(*mut RandomNumberGeneratorTest) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RandomNumberGeneratorTest_VTABLE: rt::Const<(
    rt::VTable<RandomNumberGeneratorTest_vtable>,
    rt::VTable<WithParamInterface_vtable<i32>>,
)> = rt::Const::new((
    rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: RandomNumberGeneratorTest_vtable {
            destroy: RandomNumberGeneratorTest::dtor,
            delete: |p0| unsafe {
                RandomNumberGeneratorTest::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
            TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
            TestBody: |p0| rt::pure_virtual(),
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        },
    },
    rt::VTable {
        offset_to_top: -(offset_of!(RandomNumberGeneratorTest, base.base_WithParamInterface_i32) as isize),
        type_info: std::ptr::null(),
        slots: WithParamInterface_vtable::<i32> {
            destroy: |p0| unsafe {
                RandomNumberGeneratorTest::dtor(
                    (p0 as *mut u8).sub(offset_of!(RandomNumberGeneratorTest, base.base_WithParamInterface_i32))
                        as *mut RandomNumberGeneratorTest,
                )
            },
            delete: |p0| unsafe {
                RandomNumberGeneratorTest::dtor(
                    (p0 as *mut u8).sub(offset_of!(RandomNumberGeneratorTest, base.base_WithParamInterface_i32))
                        as *mut RandomNumberGeneratorTest,
                );
                rt::operator_delete(
                    (p0 as *mut u8).sub(offset_of!(RandomNumberGeneratorTest, base.base_WithParamInterface_i32))
                        as *mut rt::c_void,
                );
            },
            _of: std::marker::PhantomData,
        },
    },
));

impl RandomNumberGeneratorTest {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        TestWithParam_i32::ctor(this as *mut TestWithParam_i32);
        (*this).base.base_Test.vptr = &raw const RandomNumberGeneratorTest_VTABLE.0.0.slots as *const rt::Table;
        (*this).base.base_WithParamInterface_i32.vptr =
            &raw const RandomNumberGeneratorTest_VTABLE.0.1.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { TestWithParam_i32::dtor(this as *mut TestWithParam_i32); }
}

pub const kMaxRuns: i32 = 12345;

pub unsafe fn CheckSample(sample: *mut vector_ElementOfImplCorpusType, max: usize, size: usize) {
    {
        let mut gtest_ar = rt::room!(AssertionResult);
        EqHelper::Compare_usize_usize(
            &raw mut gtest_ar,
            c"sample.size()".as_ptr(),
            c"size".as_ptr(),
            &vector_ElementOfImplCorpusType::size(sample),
            &raw const size,
        );
        let _gtest_ar = rt::guard(&raw mut gtest_ar);
        if !AssertionResult::to_bool(&raw const gtest_ar) {
            {
                rt::temp!(t_1, Message);
                rt::temp!(t_3, AssertHelper);
                Message::ctor(t_1.p());
                let a_2 = t_1.live() as *const Message;
                AssertHelper::ctor(
                    t_3.p(),
                    TestPartResult::kNonFatalFailure,
                    c"../../test/unittests/base/utils/random-number-generator-unittest.cc".as_ptr(),
                    27,
                    AssertionResult::failure_message(&raw const gtest_ar),
                );
                AssertHelper::op_assign(t_3.live(), a_2);
            }
        }
    }
    // Check if values are unique.
    sort___wrap_iter_usize_ptr(
        vector_ElementOfImplCorpusType::begin(sample),
        vector_ElementOfImplCorpusType::end(sample),
    );
    {
        let mut gtest_ar = rt::room!(AssertionResult);
        EqHelper::internal_Compare_i8_ptr_i8_ptr_T_T_1415_bea55::<usize>(
            &raw mut gtest_ar,
            c"std::adjacent_find(sample.begin(), sample.end())".as_ptr(),
            c"sample.end()".as_ptr(),
            &adjacent_find___wrap_iter_usize_ptr(
                vector_ElementOfImplCorpusType::begin(sample),
                vector_ElementOfImplCorpusType::end(sample),
            ),
            &vector_ElementOfImplCorpusType::end(sample),
        );
        let _gtest_ar_2 = rt::guard(&raw mut gtest_ar);
        if !AssertionResult::to_bool(&raw const gtest_ar) {
            {
                rt::temp!(t_4, Message);
                rt::temp!(t_6, AssertHelper);
                Message::ctor(t_4.p());
                let a_5 = t_4.live() as *const Message;
                AssertHelper::ctor(
                    t_6.p(),
                    TestPartResult::kNonFatalFailure,
                    c"../../test/unittests/base/utils/random-number-generator-unittest.cc".as_ptr(),
                    31,
                    AssertionResult::failure_message(&raw const gtest_ar),
                );
                AssertHelper::op_assign(t_6.live(), a_5);
            }
        }
    }
    for x in
        rt::values(vector_ElementOfImplCorpusType::begin(sample).__i_, vector_ElementOfImplCorpusType::end(sample).__i_)
    {
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            CmpHelperLT_usize_usize(&raw mut gtest_ar, c"x".as_ptr(), c"max".as_ptr(), &raw const x, &raw const max);
            let _gtest_ar_3 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_7, Message);
                    rt::temp!(t_9, AssertHelper);
                    Message::ctor(t_7.p());
                    let a_8 = t_7.live() as *const Message;
                    AssertHelper::ctor(
                        t_9.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/base/utils/random-number-generator-unittest.cc".as_ptr(),
                        34,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_9.live(), a_8);
                }
            }
        }
    }
}

pub unsafe fn CheckSlowSample(
    sample: *const vector_ElementOfImplCorpusType,
    max: usize,
    size: usize,
    excluded: *const unordered_set_usize,
) {
    {
        rt::temp!(t_1, vector_ElementOfImplCorpusType);
        vector_ElementOfImplCorpusType::__Cr_ctor_T_b7b0f(t_1.p(), sample);
        CheckSample(t_1.live(), max, size);
    }
    for i in rt::values(
        vector_ElementOfImplCorpusType::begin_const(sample).__i_,
        vector_ElementOfImplCorpusType::end_const(sample).__i_,
    ) {
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_usize_0(unordered_set_usize::count_usize_ref(
                    excluded,
                    &raw const i,
                )),
                expected_result: false,
            };
            let _gtest_are_ = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_2, Message);
                    rt::temp!(t_5, basic_string<i8>);
                    rt::temp!(t_4, AssertHelper);
                    Message::ctor(t_2.p());
                    let a_3 = t_2.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_4.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/base/utils/random-number-generator-unittest.cc".as_ptr(),
                            __size_: 67,
                            _of: std::marker::PhantomData,
                        },
                        44,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_5.p(),
                                &raw const gtest_are_.assertion_result,
                                c"excluded.count(i)".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_5.live()
                        }),
                    );
                    AssertHelper::op_assign(t_4.live(), a_3);
                }
            }
        }
    }
}

pub unsafe fn TestNextSample(rng: *mut RandomNumberGenerator, max: usize, size: usize, slow: bool) {
    let mut sample = rt::room!(vector_ElementOfImplCorpusType);
    if slow {
        RandomNumberGenerator::NextSampleSlow(
            &raw mut sample,
            rng,
            max,
            size,
            &rt::scoped(unordered_set_usize::new()).0,
        );
    } else {
        RandomNumberGenerator::NextSample(&raw mut sample, rng, max, size);
    }
    let _sample = rt::guard(&raw mut sample);
    {
        rt::temp!(t_1, vector_ElementOfImplCorpusType);
        vector_ElementOfImplCorpusType::__Cr_ctor_T_b7b0f(t_1.p(), &raw const sample);
        CheckSample(t_1.live(), max, size);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RandomNumberGeneratorTest_NextIntWithMaxValue_Test {
    pub base: RandomNumberGeneratorTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RandomNumberGeneratorTest_NextIntWithMaxValue_Test_vtable {
    pub destroy: unsafe fn(*mut RandomNumberGeneratorTest_NextIntWithMaxValue_Test),
    pub delete: unsafe fn(*mut RandomNumberGeneratorTest_NextIntWithMaxValue_Test),
    pub SetUp: unsafe fn(*mut RandomNumberGeneratorTest_NextIntWithMaxValue_Test),
    pub TearDown: unsafe fn(*mut RandomNumberGeneratorTest_NextIntWithMaxValue_Test),
    pub TestBody: unsafe fn(*mut RandomNumberGeneratorTest_NextIntWithMaxValue_Test),
    pub Setup:
        unsafe fn(*mut RandomNumberGeneratorTest_NextIntWithMaxValue_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RandomNumberGeneratorTest_NextIntWithMaxValue_Test_VTABLE: rt::Const<(
    rt::VTable<RandomNumberGeneratorTest_NextIntWithMaxValue_Test_vtable>,
    rt::VTable<WithParamInterface_vtable<i32>>,
)> = rt::Const::new((
    rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: RandomNumberGeneratorTest_NextIntWithMaxValue_Test_vtable {
            destroy: RandomNumberGeneratorTest_NextIntWithMaxValue_Test::dtor,
            delete: |p0| unsafe {
                RandomNumberGeneratorTest_NextIntWithMaxValue_Test::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
            TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
            TestBody: RandomNumberGeneratorTest_NextIntWithMaxValue_Test::TestBody,
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        },
    },
    rt::VTable {
        offset_to_top: -(offset_of!(
            RandomNumberGeneratorTest_NextIntWithMaxValue_Test,
            base.base.base_WithParamInterface_i32
        ) as isize),
        type_info: std::ptr::null(),
        slots: WithParamInterface_vtable::<i32> {
            destroy: |p0| unsafe {
                RandomNumberGeneratorTest_NextIntWithMaxValue_Test::dtor((p0 as *mut u8).sub(offset_of!(
                    RandomNumberGeneratorTest_NextIntWithMaxValue_Test,
                    base.base.base_WithParamInterface_i32
                ))
                    as *mut RandomNumberGeneratorTest_NextIntWithMaxValue_Test)
            },
            delete: |p0| unsafe {
                RandomNumberGeneratorTest_NextIntWithMaxValue_Test::dtor((p0 as *mut u8).sub(offset_of!(
                    RandomNumberGeneratorTest_NextIntWithMaxValue_Test,
                    base.base.base_WithParamInterface_i32
                ))
                    as *mut RandomNumberGeneratorTest_NextIntWithMaxValue_Test);
                rt::operator_delete((p0 as *mut u8).sub(offset_of!(
                    RandomNumberGeneratorTest_NextIntWithMaxValue_Test,
                    base.base.base_WithParamInterface_i32
                )) as *mut rt::c_void);
            },
            _of: std::marker::PhantomData,
        },
    },
));

impl RandomNumberGeneratorTest_NextIntWithMaxValue_Test {
    #[inline]
    pub unsafe fn AddToRegistry() -> i32 {
        {
            rt::temp!(t_1, basic_string<i8>);
            rt::temp!(t_3, basic_string<i8>);
            rt::temp!(t_2, CodeLocation);
            rt::temp!(t_6, basic_string<i8>);
            rt::temp!(t_5, CodeLocation);
            ParameterizedTestSuiteInfo::<RandomNumberGeneratorTest, i32>::AddTestPattern(
                ParameterizedTestSuiteRegistry::GetTestSuitePatternHolder_RandomNumberGeneratorTest(
                    UnitTest::parameterized_test_registry(UnitTest::GetInstance()),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_1.p(),
                            c"RandomNumberGeneratorTest".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_1.live()
                    },
                    {
                        CodeLocation::ctor_string(
                            t_2.p(),
                            {
                                <basic_string<i8>>::ctor_0(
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
                    rt::operator_new(size_of::<TestMetaFactory<Self, i32>>()) as *mut TestMetaFactory<Self, i32>,
                    TestMetaFactory::<Self, i32>::internal_new_6c0f2(),
                ) as *mut TestMetaFactoryBase<i32>,
                {
                    CodeLocation::ctor_string(
                        t_5.p(),
                        {
                            <basic_string<i8>>::ctor_0(
                                t_6.p(),
                                c"../../test/unittests/base/utils/random-number-generator-unittest.cc".as_ptr(),
                                rt::zeroed!(allocator<i8>),
                            );
                            t_6.live()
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
    pub unsafe fn ctor(this: *mut Self) {
        RandomNumberGeneratorTest::ctor(this as *mut RandomNumberGeneratorTest);
        *(this as *mut *const rt::Table) =
            &raw const RandomNumberGeneratorTest_NextIntWithMaxValue_Test_VTABLE.0.0.slots as *const rt::Table;
        (*this).base.base.base_WithParamInterface_i32.vptr =
            &raw const RandomNumberGeneratorTest_NextIntWithMaxValue_Test_VTABLE.0.1.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        rt::local!(rng, RandomNumberGenerator);
        RandomNumberGenerator::ctor_isize(rng, *WithParamInterface::<i32>::testing_GetParam_f0e00() as isize);
        let mut max: i32 = 1;
        while max <= kMaxRuns {
            let n = RandomNumberGenerator::NextInt_i32(rng, max);
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                CmpHelperLE_i32_i32(&raw mut gtest_ar, c"0".as_ptr(), c"n".as_ptr(), &0, &raw const n);
                let _gtest_ar = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t_1, Message);
                        rt::temp!(t_3, AssertHelper);
                        Message::ctor(t_1.p());
                        let a_2 = t_1.live() as *const Message;
                        AssertHelper::ctor(
                            t_3.p(),
                            TestPartResult::kNonFatalFailure,
                            c"../../test/unittests/base/utils/random-number-generator-unittest.cc".as_ptr(),
                            60,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_3.live(), a_2);
                    }
                }
            }
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                CmpHelperLT_i32_i32(&raw mut gtest_ar, c"n".as_ptr(), c"max".as_ptr(), &raw const n, &raw const max);
                let _gtest_ar_2 = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t_4, Message);
                        rt::temp!(t_6, AssertHelper);
                        Message::ctor(t_4.p());
                        let a_5 = t_4.live() as *const Message;
                        AssertHelper::ctor(
                            t_6.p(),
                            TestPartResult::kNonFatalFailure,
                            c"../../test/unittests/base/utils/random-number-generator-unittest.cc".as_ptr(),
                            61,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_6.live(), a_5);
                    }
                }
            }
            max = max.wrapping_add(1);
        }
    }
}

pub static RandomNumberGeneratorTest_NextIntWithMaxValue_Test_gtest_registering_dummy_: rt::Global<i32> =
    rt::Global::zeroed();

pub unsafe fn start_RandomNumberGeneratorTest_NextIntWithMaxValue_Test_gtest_registering_dummy_() {
    *RandomNumberGeneratorTest_NextIntWithMaxValue_Test_gtest_registering_dummy_.p() =
        RandomNumberGeneratorTest_NextIntWithMaxValue_Test::AddToRegistry();
}

impl RandomNumberGeneratorTest_NextIntWithMaxValue_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { RandomNumberGeneratorTest::dtor(this as *mut RandomNumberGeneratorTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RandomNumberGeneratorTest_NextBooleanReturnsFalseOrTrue_Test {
    pub base: RandomNumberGeneratorTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RandomNumberGeneratorTest_NextBooleanReturnsFalseOrTrue_Test_vtable {
    pub destroy: unsafe fn(*mut RandomNumberGeneratorTest_NextBooleanReturnsFalseOrTrue_Test),
    pub delete: unsafe fn(*mut RandomNumberGeneratorTest_NextBooleanReturnsFalseOrTrue_Test),
    pub SetUp: unsafe fn(*mut RandomNumberGeneratorTest_NextBooleanReturnsFalseOrTrue_Test),
    pub TearDown: unsafe fn(*mut RandomNumberGeneratorTest_NextBooleanReturnsFalseOrTrue_Test),
    pub TestBody: unsafe fn(*mut RandomNumberGeneratorTest_NextBooleanReturnsFalseOrTrue_Test),
    pub Setup: unsafe fn(
        *mut RandomNumberGeneratorTest_NextBooleanReturnsFalseOrTrue_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RandomNumberGeneratorTest_NextBooleanReturnsFalseOrTrue_Test_VTABLE: rt::Const<(
    rt::VTable<RandomNumberGeneratorTest_NextBooleanReturnsFalseOrTrue_Test_vtable>,
    rt::VTable<WithParamInterface_vtable<i32>>,
)> = rt::Const::new((
    rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: RandomNumberGeneratorTest_NextBooleanReturnsFalseOrTrue_Test_vtable {
            destroy: RandomNumberGeneratorTest_NextBooleanReturnsFalseOrTrue_Test::dtor,
            delete: |p0| unsafe {
                RandomNumberGeneratorTest_NextBooleanReturnsFalseOrTrue_Test::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
            TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
            TestBody: RandomNumberGeneratorTest_NextBooleanReturnsFalseOrTrue_Test::TestBody,
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        },
    },
    rt::VTable {
        offset_to_top: -(offset_of!(
            RandomNumberGeneratorTest_NextBooleanReturnsFalseOrTrue_Test,
            base.base.base_WithParamInterface_i32
        ) as isize),
        type_info: std::ptr::null(),
        slots: WithParamInterface_vtable::<i32> {
            destroy: |p0| unsafe {
                RandomNumberGeneratorTest_NextBooleanReturnsFalseOrTrue_Test::dtor((p0 as *mut u8).sub(offset_of!(
                    RandomNumberGeneratorTest_NextBooleanReturnsFalseOrTrue_Test,
                    base.base.base_WithParamInterface_i32
                ))
                    as *mut RandomNumberGeneratorTest_NextBooleanReturnsFalseOrTrue_Test)
            },
            delete: |p0| unsafe {
                RandomNumberGeneratorTest_NextBooleanReturnsFalseOrTrue_Test::dtor((p0 as *mut u8).sub(offset_of!(
                    RandomNumberGeneratorTest_NextBooleanReturnsFalseOrTrue_Test,
                    base.base.base_WithParamInterface_i32
                ))
                    as *mut RandomNumberGeneratorTest_NextBooleanReturnsFalseOrTrue_Test);
                rt::operator_delete((p0 as *mut u8).sub(offset_of!(
                    RandomNumberGeneratorTest_NextBooleanReturnsFalseOrTrue_Test,
                    base.base.base_WithParamInterface_i32
                )) as *mut rt::c_void);
            },
            _of: std::marker::PhantomData,
        },
    },
));

impl RandomNumberGeneratorTest_NextBooleanReturnsFalseOrTrue_Test {
    #[inline]
    pub unsafe fn AddToRegistry() -> i32 {
        {
            rt::temp!(t_1, basic_string<i8>);
            rt::temp!(t_3, basic_string<i8>);
            rt::temp!(t_2, CodeLocation);
            rt::temp!(t_6, basic_string<i8>);
            rt::temp!(t_5, CodeLocation);
            ParameterizedTestSuiteInfo::<RandomNumberGeneratorTest, i32>::AddTestPattern(
                ParameterizedTestSuiteRegistry::GetTestSuitePatternHolder_RandomNumberGeneratorTest(
                    UnitTest::parameterized_test_registry(UnitTest::GetInstance()),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_1.p(),
                            c"RandomNumberGeneratorTest".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_1.live()
                    },
                    {
                        CodeLocation::ctor_string(
                            t_2.p(),
                            {
                                <basic_string<i8>>::ctor_0(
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
                    rt::operator_new(size_of::<TestMetaFactory<Self, i32>>()) as *mut TestMetaFactory<Self, i32>,
                    TestMetaFactory::<Self, i32>::internal_new_cb1fd(),
                ) as *mut TestMetaFactoryBase<i32>,
                {
                    CodeLocation::ctor_string(
                        t_5.p(),
                        {
                            <basic_string<i8>>::ctor_0(
                                t_6.p(),
                                c"../../test/unittests/base/utils/random-number-generator-unittest.cc".as_ptr(),
                                rt::zeroed!(allocator<i8>),
                            );
                            t_6.live()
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
    pub unsafe fn ctor(this: *mut Self) {
        RandomNumberGeneratorTest::ctor(this as *mut RandomNumberGeneratorTest);
        *(this as *mut *const rt::Table) =
            &raw const RandomNumberGeneratorTest_NextBooleanReturnsFalseOrTrue_Test_VTABLE.0.0.slots
                as *const rt::Table;
        (*this).base.base.base_WithParamInterface_i32.vptr =
            &raw const RandomNumberGeneratorTest_NextBooleanReturnsFalseOrTrue_Test_VTABLE.0.1.slots
                as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        rt::local!(rng, RandomNumberGenerator);
        RandomNumberGenerator::ctor_isize(rng, *WithParamInterface::<i32>::testing_GetParam_f0e00() as isize);
        for _ in 0..kMaxRuns {
            let b = RandomNumberGenerator::NextBool(rng);
            {
                let mut gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::new_bool_0(b == false || b == true),
                    expected_result: true,
                };
                let _gtest_are_ = rt::guard(&raw mut gtest_are_);
                if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                    {
                        rt::temp!(t_1, Message);
                        rt::temp!(t_4, basic_string<i8>);
                        rt::temp!(t_3, AssertHelper);
                        Message::ctor(t_1.p());
                        let a_2 = t_1.live() as *const Message;
                        AssertHelper::ctor_string_view(
                            t_3.p(),
                            TestPartResult::kNonFatalFailure,
                            basic_string_view::<i8, char_traits_i8> {
                                __data_: c"../../test/unittests/base/utils/random-number-generator-unittest.cc"
                                    .as_ptr(),
                                __size_: 67,
                                _of: std::marker::PhantomData,
                            },
                            69,
                            <basic_string<i8>>::to_string_view({
                                GetBoolAssertionFailureMessage(
                                    t_4.p(),
                                    &raw const gtest_are_.assertion_result,
                                    c"b == false || b == true".as_ptr(),
                                    c"false".as_ptr(),
                                    c"true".as_ptr(),
                                );
                                t_4.live()
                            }),
                        );
                        AssertHelper::op_assign(t_3.live(), a_2);
                    }
                }
            }
        }
    }
}

pub static RandomNumberGeneratorTest_NextBooleanReturnsFalseOrTrue_Test_gtest_registering_dummy_: rt::Global<i32> =
    rt::Global::zeroed();

pub unsafe fn start_RandomNumberGeneratorTest_NextBooleanReturnsFalseOrTrue_Test_gtest_registering_dummy_() {
    *RandomNumberGeneratorTest_NextBooleanReturnsFalseOrTrue_Test_gtest_registering_dummy_.p() =
        RandomNumberGeneratorTest_NextBooleanReturnsFalseOrTrue_Test::AddToRegistry();
}

impl RandomNumberGeneratorTest_NextBooleanReturnsFalseOrTrue_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { RandomNumberGeneratorTest::dtor(this as *mut RandomNumberGeneratorTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RandomNumberGeneratorTest_NextDoubleReturnsValueBetween0And1_Test {
    pub base: RandomNumberGeneratorTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RandomNumberGeneratorTest_NextDoubleReturnsValueBetween0And1_Test_vtable {
    pub destroy: unsafe fn(*mut RandomNumberGeneratorTest_NextDoubleReturnsValueBetween0And1_Test),
    pub delete: unsafe fn(*mut RandomNumberGeneratorTest_NextDoubleReturnsValueBetween0And1_Test),
    pub SetUp: unsafe fn(*mut RandomNumberGeneratorTest_NextDoubleReturnsValueBetween0And1_Test),
    pub TearDown: unsafe fn(*mut RandomNumberGeneratorTest_NextDoubleReturnsValueBetween0And1_Test),
    pub TestBody: unsafe fn(*mut RandomNumberGeneratorTest_NextDoubleReturnsValueBetween0And1_Test),
    pub Setup: unsafe fn(
        *mut RandomNumberGeneratorTest_NextDoubleReturnsValueBetween0And1_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RandomNumberGeneratorTest_NextDoubleReturnsValueBetween0And1_Test_VTABLE: rt::Const<(
    rt::VTable<RandomNumberGeneratorTest_NextDoubleReturnsValueBetween0And1_Test_vtable>,
    rt::VTable<WithParamInterface_vtable<i32>>,
)> = rt::Const::new((
    rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: RandomNumberGeneratorTest_NextDoubleReturnsValueBetween0And1_Test_vtable {
            destroy: RandomNumberGeneratorTest_NextDoubleReturnsValueBetween0And1_Test::dtor,
            delete: |p0| unsafe {
                RandomNumberGeneratorTest_NextDoubleReturnsValueBetween0And1_Test::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
            TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
            TestBody: RandomNumberGeneratorTest_NextDoubleReturnsValueBetween0And1_Test::TestBody,
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        },
    },
    rt::VTable {
        offset_to_top: -(offset_of!(
            RandomNumberGeneratorTest_NextDoubleReturnsValueBetween0And1_Test,
            base.base.base_WithParamInterface_i32
        ) as isize),
        type_info: std::ptr::null(),
        slots: WithParamInterface_vtable::<i32> {
            destroy: |p0| unsafe {
                RandomNumberGeneratorTest_NextDoubleReturnsValueBetween0And1_Test::dtor((p0 as *mut u8).sub(offset_of!(
                    RandomNumberGeneratorTest_NextDoubleReturnsValueBetween0And1_Test,
                    base.base.base_WithParamInterface_i32
                ))
                    as *mut RandomNumberGeneratorTest_NextDoubleReturnsValueBetween0And1_Test)
            },
            delete: |p0| unsafe {
                RandomNumberGeneratorTest_NextDoubleReturnsValueBetween0And1_Test::dtor(
                    (p0 as *mut u8).sub(offset_of!(
                        RandomNumberGeneratorTest_NextDoubleReturnsValueBetween0And1_Test,
                        base.base.base_WithParamInterface_i32
                    )) as *mut RandomNumberGeneratorTest_NextDoubleReturnsValueBetween0And1_Test,
                );
                rt::operator_delete((p0 as *mut u8).sub(offset_of!(
                    RandomNumberGeneratorTest_NextDoubleReturnsValueBetween0And1_Test,
                    base.base.base_WithParamInterface_i32
                )) as *mut rt::c_void);
            },
            _of: std::marker::PhantomData,
        },
    },
));

impl RandomNumberGeneratorTest_NextDoubleReturnsValueBetween0And1_Test {
    #[inline]
    pub unsafe fn AddToRegistry() -> i32 {
        {
            rt::temp!(t_1, basic_string<i8>);
            rt::temp!(t_3, basic_string<i8>);
            rt::temp!(t_2, CodeLocation);
            rt::temp!(t_6, basic_string<i8>);
            rt::temp!(t_5, CodeLocation);
            ParameterizedTestSuiteInfo::<RandomNumberGeneratorTest, i32>::AddTestPattern(
                ParameterizedTestSuiteRegistry::GetTestSuitePatternHolder_RandomNumberGeneratorTest(
                    UnitTest::parameterized_test_registry(UnitTest::GetInstance()),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_1.p(),
                            c"RandomNumberGeneratorTest".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_1.live()
                    },
                    {
                        CodeLocation::ctor_string(
                            t_2.p(),
                            {
                                <basic_string<i8>>::ctor_0(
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
                    rt::operator_new(size_of::<TestMetaFactory<Self, i32>>()) as *mut TestMetaFactory<Self, i32>,
                    TestMetaFactory::<Self, i32>::internal_new_a3f59(),
                ) as *mut TestMetaFactoryBase<i32>,
                {
                    CodeLocation::ctor_string(
                        t_5.p(),
                        {
                            <basic_string<i8>>::ctor_0(
                                t_6.p(),
                                c"../../test/unittests/base/utils/random-number-generator-unittest.cc".as_ptr(),
                                rt::zeroed!(allocator<i8>),
                            );
                            t_6.live()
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
    pub unsafe fn ctor(this: *mut Self) {
        RandomNumberGeneratorTest::ctor(this as *mut RandomNumberGeneratorTest);
        *(this as *mut *const rt::Table) =
            &raw const RandomNumberGeneratorTest_NextDoubleReturnsValueBetween0And1_Test_VTABLE.0.0.slots
                as *const rt::Table;
        (*this).base.base.base_WithParamInterface_i32.vptr =
            &raw const RandomNumberGeneratorTest_NextDoubleReturnsValueBetween0And1_Test_VTABLE.0.1.slots
                as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        rt::local!(rng, RandomNumberGenerator);
        RandomNumberGenerator::ctor_isize(rng, *WithParamInterface::<i32>::testing_GetParam_f0e00() as isize);
        for _ in 0..kMaxRuns {
            let d = RandomNumberGenerator::NextDouble(rng);
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                CmpHelperLE_f64_f64(&raw mut gtest_ar, c"0.0".as_ptr(), c"d".as_ptr(), &0.0, &raw const d);
                let _gtest_ar = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t_1, Message);
                        rt::temp!(t_3, AssertHelper);
                        Message::ctor(t_1.p());
                        let a_2 = t_1.live() as *const Message;
                        AssertHelper::ctor(
                            t_3.p(),
                            TestPartResult::kNonFatalFailure,
                            c"../../test/unittests/base/utils/random-number-generator-unittest.cc".as_ptr(),
                            77,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_3.live(), a_2);
                    }
                }
            }
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                CmpHelperLT_f64_f64(&raw mut gtest_ar, c"d".as_ptr(), c"1.0".as_ptr(), &raw const d, &1.0);
                let _gtest_ar_2 = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t_4, Message);
                        rt::temp!(t_6, AssertHelper);
                        Message::ctor(t_4.p());
                        let a_5 = t_4.live() as *const Message;
                        AssertHelper::ctor(
                            t_6.p(),
                            TestPartResult::kNonFatalFailure,
                            c"../../test/unittests/base/utils/random-number-generator-unittest.cc".as_ptr(),
                            78,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_6.live(), a_5);
                    }
                }
            }
        }
    }
}

pub static RandomNumberGeneratorTest_NextDoubleReturnsValueBetween0And1_Test_gtest_registering_dummy_: rt::Global<i32> =
    rt::Global::zeroed();

pub unsafe fn start_RandomNumberGeneratorTest_NextDoubleReturnsValueBetween0And1_Test_gtest_registering_dummy_() {
    *RandomNumberGeneratorTest_NextDoubleReturnsValueBetween0And1_Test_gtest_registering_dummy_.p() =
        RandomNumberGeneratorTest_NextDoubleReturnsValueBetween0And1_Test::AddToRegistry();
}

impl RandomNumberGeneratorTest_NextDoubleReturnsValueBetween0And1_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { RandomNumberGeneratorTest::dtor(this as *mut RandomNumberGeneratorTest); }
}

// Official release builds strip all fatal messages for saving binary size,
// see src/base/logging.h.

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RandomNumberGenerator_NextSampleInvalidParam_Test {
    pub base: Test,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RandomNumberGenerator_NextSampleInvalidParam_Test_vtable {
    pub destroy: unsafe fn(*mut RandomNumberGenerator_NextSampleInvalidParam_Test),
    pub delete: unsafe fn(*mut RandomNumberGenerator_NextSampleInvalidParam_Test),
    pub SetUp: unsafe fn(*mut RandomNumberGenerator_NextSampleInvalidParam_Test),
    pub TearDown: unsafe fn(*mut RandomNumberGenerator_NextSampleInvalidParam_Test),
    pub TestBody: unsafe fn(*mut RandomNumberGenerator_NextSampleInvalidParam_Test),
    pub Setup:
        unsafe fn(*mut RandomNumberGenerator_NextSampleInvalidParam_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RandomNumberGenerator_NextSampleInvalidParam_Test_VTABLE: rt::Const<(
    rt::VTable<RandomNumberGenerator_NextSampleInvalidParam_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RandomNumberGenerator_NextSampleInvalidParam_Test_vtable {
        destroy: RandomNumberGenerator_NextSampleInvalidParam_Test::dtor,
        delete: |p0| unsafe {
            RandomNumberGenerator_NextSampleInvalidParam_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RandomNumberGenerator_NextSampleInvalidParam_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RandomNumberGenerator_NextSampleInvalidParam_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Test::ctor(this as *mut Test);
        (*this).base.vptr =
            &raw const RandomNumberGenerator_NextSampleInvalidParam_Test_VTABLE.0.0.slots as *const rt::Table;
        // Official release builds strip all fatal messages for saving binary size,
        // see src/base/logging.h.
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let mut jump: i32 = 0;
        rt::local!(rng, RandomNumberGenerator);
        RandomNumberGenerator::ctor_isize(rng, 123);
        let mut sample = vector_ElementOfImplCorpusType::new();
        let _sample = rt::guard(&raw mut sample);
        loop {
            if jump == 0 && AlwaysTrue() {
                let mut gtest_dt = std::ptr::null_mut::<DeathTest>();
                if {
                    rt::temp!(t_1, Matcher_string_ref);
                    !DeathTest::Create(
                        c"sample = rng.NextSample(10, 11)".as_ptr(),
                        {
                            MakeDeathTestMatcher(t_1.p(), c"Check failed: n <= max".as_ptr());
                            t_1.live()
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
                    let _gtest_dt_ptr = rt::scoped(unique_ptr_DeathTest::new_165(gtest_dt));
                    match ((**(gtest_dt as *const *const DeathTest_vtable)).AssumeRole)(gtest_dt) {
                        DeathTest::OVERSEE_TEST => {
                            if !DeathTestImpl::Passed(
                                gtest_dt as *mut DeathTestImpl,
                                ExitedUnsuccessfully(ForkingDeathTest::Wait(gtest_dt as *mut ForkingDeathTest)),
                            ) {
                                jump = 1;
                                continue;
                            }
                        }
                        DeathTest::EXECUTE_TEST => {
                            let _gtest_sentinel = rt::scoped(DeathTest_ReturnSentinel::new(gtest_dt));
                            if AlwaysTrue() {
                                {
                                    rt::temp!(t_2, vector_ElementOfImplCorpusType);
                                    RandomNumberGenerator::NextSample(t_2.p(), rng, 10, 11);
                                    vector_ElementOfImplCorpusType::__Cr_op_assign_T_3184f(&raw mut sample, t_2.live());
                                }
                            }
                            DeathTestImpl::Abort(gtest_dt as *mut DeathTestImpl, DeathTest::TEST_DID_NOT_DIE);
                        }
                        _ => {}
                    }
                }
            } else {
                jump = 0;
                {
                    rt::temp!(t_3, Message);
                    rt::temp!(t_5, AssertHelper);
                    Message::ctor(t_3.p());
                    let a_4 = t_3.live() as *const Message;
                    AssertHelper::ctor(
                        t_5.p(),
                        TestPartResult::kFatalFailure,
                        c"../../test/unittests/base/utils/random-number-generator-unittest.cc".as_ptr(),
                        94,
                        DeathTest::LastMessage(),
                    );
                    AssertHelper::op_assign(t_5.live(), a_4);
                }
                return;
            }
            break;
        }
    }
}

pub static RandomNumberGenerator_NextSampleInvalidParam_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_RandomNumberGenerator_NextSampleInvalidParam_Test_test_info_() {
    *RandomNumberGenerator_NextSampleInvalidParam_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_c759);
        <basic_string<i8>>::ctor_0(t_1.p(), c"RandomNumberGenerator".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"NextSampleInvalidParam".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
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
            GetTestTypeId(),
            SuiteApiResolver::<Test>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/base/utils/random-number-generator-unittest.cc".as_ptr(),
                90,
            ),
            SuiteApiResolver::<Test>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/base/utils/random-number-generator-unittest.cc".as_ptr(),
                90,
            ),
            unique_ptr_c759::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<RandomNumberGenerator_NextSampleInvalidParam_Test>>(
                    TestFactoryImpl::<RandomNumberGenerator_NextSampleInvalidParam_Test>::internal_new_a4ad7(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RandomNumberGenerator_NextSampleInvalidParam_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Test::dtor(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RandomNumberGenerator_NextSampleSlowInvalidParam1_Test {
    pub base: Test,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RandomNumberGenerator_NextSampleSlowInvalidParam1_Test_vtable {
    pub destroy: unsafe fn(*mut RandomNumberGenerator_NextSampleSlowInvalidParam1_Test),
    pub delete: unsafe fn(*mut RandomNumberGenerator_NextSampleSlowInvalidParam1_Test),
    pub SetUp: unsafe fn(*mut RandomNumberGenerator_NextSampleSlowInvalidParam1_Test),
    pub TearDown: unsafe fn(*mut RandomNumberGenerator_NextSampleSlowInvalidParam1_Test),
    pub TestBody: unsafe fn(*mut RandomNumberGenerator_NextSampleSlowInvalidParam1_Test),
    pub Setup: unsafe fn(
        *mut RandomNumberGenerator_NextSampleSlowInvalidParam1_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RandomNumberGenerator_NextSampleSlowInvalidParam1_Test_VTABLE: rt::Const<(
    rt::VTable<RandomNumberGenerator_NextSampleSlowInvalidParam1_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RandomNumberGenerator_NextSampleSlowInvalidParam1_Test_vtable {
        destroy: RandomNumberGenerator_NextSampleSlowInvalidParam1_Test::dtor,
        delete: |p0| unsafe {
            RandomNumberGenerator_NextSampleSlowInvalidParam1_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RandomNumberGenerator_NextSampleSlowInvalidParam1_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RandomNumberGenerator_NextSampleSlowInvalidParam1_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Test::ctor(this as *mut Test);
        (*this).base.vptr =
            &raw const RandomNumberGenerator_NextSampleSlowInvalidParam1_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let mut jump: i32 = 0;
        rt::local!(rng, RandomNumberGenerator);
        RandomNumberGenerator::ctor_isize(rng, 123);
        let mut sample = vector_ElementOfImplCorpusType::new();
        let _sample = rt::guard(&raw mut sample);
        loop {
            if jump == 0 && AlwaysTrue() {
                let mut gtest_dt = std::ptr::null_mut::<DeathTest>();
                if {
                    rt::temp!(t_1, Matcher_string_ref);
                    !DeathTest::Create(
                        c"sample = rng.NextSampleSlow(10, 11)".as_ptr(),
                        {
                            MakeDeathTestMatcher(t_1.p(), c"Check failed: max - excluded.size".as_ptr());
                            t_1.live()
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
                    let _gtest_dt_ptr = rt::scoped(unique_ptr_DeathTest::new_165(gtest_dt));
                    match ((**(gtest_dt as *const *const DeathTest_vtable)).AssumeRole)(gtest_dt) {
                        DeathTest::OVERSEE_TEST => {
                            if !DeathTestImpl::Passed(
                                gtest_dt as *mut DeathTestImpl,
                                ExitedUnsuccessfully(ForkingDeathTest::Wait(gtest_dt as *mut ForkingDeathTest)),
                            ) {
                                jump = 1;
                                continue;
                            }
                        }
                        DeathTest::EXECUTE_TEST => {
                            let _gtest_sentinel = rt::scoped(DeathTest_ReturnSentinel::new(gtest_dt));
                            if AlwaysTrue() {
                                {
                                    rt::temp!(t_3, unordered_set_usize);
                                    rt::temp!(t_2, vector_ElementOfImplCorpusType);
                                    RandomNumberGenerator::NextSampleSlow(t_2.p(), rng, 10, 11, {
                                        *t_3.p() = unordered_set_usize::new();
                                        t_3.live()
                                    });
                                    vector_ElementOfImplCorpusType::__Cr_op_assign_T_3184f(&raw mut sample, t_2.live());
                                }
                            }
                            DeathTestImpl::Abort(gtest_dt as *mut DeathTestImpl, DeathTest::TEST_DID_NOT_DIE);
                        }
                        _ => {}
                    }
                }
            } else {
                jump = 0;
                {
                    rt::temp!(t_4, Message);
                    rt::temp!(t_6, AssertHelper);
                    Message::ctor(t_4.p());
                    let a_5 = t_4.live() as *const Message;
                    AssertHelper::ctor(
                        t_6.p(),
                        TestPartResult::kFatalFailure,
                        c"../../test/unittests/base/utils/random-number-generator-unittest.cc".as_ptr(),
                        101,
                        DeathTest::LastMessage(),
                    );
                    AssertHelper::op_assign(t_6.live(), a_5);
                }
                return;
            }
            break;
        }
    }
}

pub static RandomNumberGenerator_NextSampleSlowInvalidParam1_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_RandomNumberGenerator_NextSampleSlowInvalidParam1_Test_test_info_() {
    *RandomNumberGenerator_NextSampleSlowInvalidParam1_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_200e);
        <basic_string<i8>>::ctor_0(t_1.p(), c"RandomNumberGenerator".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"NextSampleSlowInvalidParam1".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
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
            GetTestTypeId(),
            SuiteApiResolver::<Test>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/base/utils/random-number-generator-unittest.cc".as_ptr(),
                97,
            ),
            SuiteApiResolver::<Test>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/base/utils/random-number-generator-unittest.cc".as_ptr(),
                97,
            ),
            unique_ptr_200e::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<RandomNumberGenerator_NextSampleSlowInvalidParam1_Test>>(
                    TestFactoryImpl::<RandomNumberGenerator_NextSampleSlowInvalidParam1_Test>::internal_new_0bd26(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RandomNumberGenerator_NextSampleSlowInvalidParam1_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Test::dtor(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RandomNumberGenerator_NextSampleSlowInvalidParam2_Test {
    pub base: Test,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RandomNumberGenerator_NextSampleSlowInvalidParam2_Test_vtable {
    pub destroy: unsafe fn(*mut RandomNumberGenerator_NextSampleSlowInvalidParam2_Test),
    pub delete: unsafe fn(*mut RandomNumberGenerator_NextSampleSlowInvalidParam2_Test),
    pub SetUp: unsafe fn(*mut RandomNumberGenerator_NextSampleSlowInvalidParam2_Test),
    pub TearDown: unsafe fn(*mut RandomNumberGenerator_NextSampleSlowInvalidParam2_Test),
    pub TestBody: unsafe fn(*mut RandomNumberGenerator_NextSampleSlowInvalidParam2_Test),
    pub Setup: unsafe fn(
        *mut RandomNumberGenerator_NextSampleSlowInvalidParam2_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RandomNumberGenerator_NextSampleSlowInvalidParam2_Test_VTABLE: rt::Const<(
    rt::VTable<RandomNumberGenerator_NextSampleSlowInvalidParam2_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RandomNumberGenerator_NextSampleSlowInvalidParam2_Test_vtable {
        destroy: RandomNumberGenerator_NextSampleSlowInvalidParam2_Test::dtor,
        delete: |p0| unsafe {
            RandomNumberGenerator_NextSampleSlowInvalidParam2_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RandomNumberGenerator_NextSampleSlowInvalidParam2_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RandomNumberGenerator_NextSampleSlowInvalidParam2_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Test::ctor(this as *mut Test);
        (*this).base.vptr =
            &raw const RandomNumberGenerator_NextSampleSlowInvalidParam2_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let mut jump: i32 = 0;
        rt::local!(rng, RandomNumberGenerator);
        RandomNumberGenerator::ctor_isize(rng, 123);
        let mut sample = vector_ElementOfImplCorpusType::new();
        let _sample = rt::guard(&raw mut sample);
        loop {
            if jump == 0 && AlwaysTrue() {
                let mut gtest_dt = std::ptr::null_mut::<DeathTest>();
                if {
                    rt::temp!(t_1, Matcher_string_ref);
                    !DeathTest::Create(
                        c"sample = rng.NextSampleSlow(5, 3, {0, 2, 3})".as_ptr(),
                        {
                            MakeDeathTestMatcher(t_1.p(), c"Check failed: max - excluded.size".as_ptr());
                            t_1.live()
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
                    let _gtest_dt_ptr = rt::scoped(unique_ptr_DeathTest::new_165(gtest_dt));
                    match ((**(gtest_dt as *const *const DeathTest_vtable)).AssumeRole)(gtest_dt) {
                        DeathTest::OVERSEE_TEST => {
                            if !DeathTestImpl::Passed(
                                gtest_dt as *mut DeathTestImpl,
                                ExitedUnsuccessfully(ForkingDeathTest::Wait(gtest_dt as *mut ForkingDeathTest)),
                            ) {
                                jump = 1;
                                continue;
                            }
                        }
                        DeathTest::EXECUTE_TEST => {
                            let _gtest_sentinel = rt::scoped(DeathTest_ReturnSentinel::new(gtest_dt));
                            if AlwaysTrue() {
                                {
                                    let mut t_4 = rt::room!([usize; 3]);
                                    rt::temp!(t_3, unordered_set_usize);
                                    rt::temp!(t_2, vector_ElementOfImplCorpusType);
                                    RandomNumberGenerator::NextSampleSlow(t_2.p(), rng, 5, 3, {
                                        unordered_set_usize::ctor_initializer_list_usize(
                                            t_3.p(),
                                            initializer_list::<usize> {
                                                __begin_: {
                                                    t_4 = [0, 2, 3];
                                                    &raw const t_4
                                                }
                                                    as *const usize,
                                                __size_: 3,
                                            },
                                        );
                                        t_3.live()
                                    });
                                    vector_ElementOfImplCorpusType::__Cr_op_assign_T_3184f(&raw mut sample, t_2.live());
                                }
                            }
                            DeathTestImpl::Abort(gtest_dt as *mut DeathTestImpl, DeathTest::TEST_DID_NOT_DIE);
                        }
                        _ => {}
                    }
                }
            } else {
                jump = 0;
                {
                    rt::temp!(t_5, Message);
                    rt::temp!(t_7, AssertHelper);
                    Message::ctor(t_5.p());
                    let a_6 = t_5.live() as *const Message;
                    AssertHelper::ctor(
                        t_7.p(),
                        TestPartResult::kFatalFailure,
                        c"../../test/unittests/base/utils/random-number-generator-unittest.cc".as_ptr(),
                        108,
                        DeathTest::LastMessage(),
                    );
                    AssertHelper::op_assign(t_7.live(), a_6);
                }
                return;
            }
            break;
        }
    }
}

pub static RandomNumberGenerator_NextSampleSlowInvalidParam2_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_RandomNumberGenerator_NextSampleSlowInvalidParam2_Test_test_info_() {
    *RandomNumberGenerator_NextSampleSlowInvalidParam2_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, __Cr_unique_ptr_67e8_c67e8);
        <basic_string<i8>>::ctor_0(t_1.p(), c"RandomNumberGenerator".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"NextSampleSlowInvalidParam2".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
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
            GetTestTypeId(),
            SuiteApiResolver::<Test>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/base/utils/random-number-generator-unittest.cc".as_ptr(),
                104,
            ),
            SuiteApiResolver::<Test>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/base/utils/random-number-generator-unittest.cc".as_ptr(),
                104,
            ),
            __Cr_unique_ptr_67e8_c67e8::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<RandomNumberGenerator_NextSampleSlowInvalidParam2_Test>>(
                    TestFactoryImpl::<RandomNumberGenerator_NextSampleSlowInvalidParam2_Test>::internal_new_38925(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RandomNumberGenerator_NextSampleSlowInvalidParam2_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Test::dtor(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RandomNumberGeneratorTest_NextSample0_Test {
    pub base: RandomNumberGeneratorTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RandomNumberGeneratorTest_NextSample0_Test_vtable {
    pub destroy: unsafe fn(*mut RandomNumberGeneratorTest_NextSample0_Test),
    pub delete: unsafe fn(*mut RandomNumberGeneratorTest_NextSample0_Test),
    pub SetUp: unsafe fn(*mut RandomNumberGeneratorTest_NextSample0_Test),
    pub TearDown: unsafe fn(*mut RandomNumberGeneratorTest_NextSample0_Test),
    pub TestBody: unsafe fn(*mut RandomNumberGeneratorTest_NextSample0_Test),
    pub Setup: unsafe fn(*mut RandomNumberGeneratorTest_NextSample0_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RandomNumberGeneratorTest_NextSample0_Test_VTABLE: rt::Const<(
    rt::VTable<RandomNumberGeneratorTest_NextSample0_Test_vtable>,
    rt::VTable<WithParamInterface_vtable<i32>>,
)> =
    rt::Const::new((
        rt::VTable {
            offset_to_top: 0,
            type_info: std::ptr::null(),
            slots: RandomNumberGeneratorTest_NextSample0_Test_vtable {
                destroy: RandomNumberGeneratorTest_NextSample0_Test::dtor,
                delete: |p0| unsafe {
                    RandomNumberGeneratorTest_NextSample0_Test::dtor(p0);
                    rt::operator_delete(p0 as *mut rt::c_void);
                },
                SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
                TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
                TestBody: RandomNumberGeneratorTest_NextSample0_Test::TestBody,
                Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
            },
        },
        rt::VTable {
            offset_to_top: -(offset_of!(
                RandomNumberGeneratorTest_NextSample0_Test,
                base.base.base_WithParamInterface_i32
            ) as isize),
            type_info: std::ptr::null(),
            slots: WithParamInterface_vtable::<i32> {
                destroy: |p0| unsafe {
                    RandomNumberGeneratorTest_NextSample0_Test::dtor((p0 as *mut u8).sub(offset_of!(
                        RandomNumberGeneratorTest_NextSample0_Test,
                        base.base.base_WithParamInterface_i32
                    ))
                        as *mut RandomNumberGeneratorTest_NextSample0_Test)
                },
                delete: |p0| unsafe {
                    RandomNumberGeneratorTest_NextSample0_Test::dtor((p0 as *mut u8).sub(offset_of!(
                        RandomNumberGeneratorTest_NextSample0_Test,
                        base.base.base_WithParamInterface_i32
                    ))
                        as *mut RandomNumberGeneratorTest_NextSample0_Test);
                    rt::operator_delete((p0 as *mut u8).sub(offset_of!(
                        RandomNumberGeneratorTest_NextSample0_Test,
                        base.base.base_WithParamInterface_i32
                    )) as *mut rt::c_void);
                },
                _of: std::marker::PhantomData,
            },
        },
    ));

impl RandomNumberGeneratorTest_NextSample0_Test {
    #[inline]
    pub unsafe fn AddToRegistry() -> i32 {
        {
            rt::temp!(t_1, basic_string<i8>);
            rt::temp!(t_3, basic_string<i8>);
            rt::temp!(t_2, CodeLocation);
            rt::temp!(t_6, basic_string<i8>);
            rt::temp!(t_5, CodeLocation);
            ParameterizedTestSuiteInfo::<RandomNumberGeneratorTest, i32>::AddTestPattern(
                ParameterizedTestSuiteRegistry::GetTestSuitePatternHolder_RandomNumberGeneratorTest(
                    UnitTest::parameterized_test_registry(UnitTest::GetInstance()),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_1.p(),
                            c"RandomNumberGeneratorTest".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_1.live()
                    },
                    {
                        CodeLocation::ctor_string(
                            t_2.p(),
                            {
                                <basic_string<i8>>::ctor_0(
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
                    rt::operator_new(size_of::<TestMetaFactory<Self, i32>>()) as *mut TestMetaFactory<Self, i32>,
                    TestMetaFactory::<Self, i32>::internal_new_9dbab(),
                ) as *mut TestMetaFactoryBase<i32>,
                {
                    CodeLocation::ctor_string(
                        t_5.p(),
                        {
                            <basic_string<i8>>::ctor_0(
                                t_6.p(),
                                c"../../test/unittests/base/utils/random-number-generator-unittest.cc".as_ptr(),
                                rt::zeroed!(allocator<i8>),
                            );
                            t_6.live()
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
    pub unsafe fn ctor(this: *mut Self) {
        RandomNumberGeneratorTest::ctor(this as *mut RandomNumberGeneratorTest);
        *(this as *mut *const rt::Table) =
            &raw const RandomNumberGeneratorTest_NextSample0_Test_VTABLE.0.0.slots as *const rt::Table;
        (*this).base.base.base_WithParamInterface_i32.vptr =
            &raw const RandomNumberGeneratorTest_NextSample0_Test_VTABLE.0.1.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let m: usize = 1;
        rt::local!(rng, RandomNumberGenerator);
        RandomNumberGenerator::ctor_isize(rng, *WithParamInterface::<i32>::testing_GetParam_f0e00() as isize);
        TestNextSample(rng, m, 0, false);
    }
}

pub static RandomNumberGeneratorTest_NextSample0_Test_gtest_registering_dummy_: rt::Global<i32> = rt::Global::zeroed();

pub unsafe fn start_RandomNumberGeneratorTest_NextSample0_Test_gtest_registering_dummy_() {
    *RandomNumberGeneratorTest_NextSample0_Test_gtest_registering_dummy_.p() =
        RandomNumberGeneratorTest_NextSample0_Test::AddToRegistry();
}

impl RandomNumberGeneratorTest_NextSample0_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { RandomNumberGeneratorTest::dtor(this as *mut RandomNumberGeneratorTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RandomNumberGeneratorTest_NextSampleSlow0_Test {
    pub base: RandomNumberGeneratorTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RandomNumberGeneratorTest_NextSampleSlow0_Test_vtable {
    pub destroy: unsafe fn(*mut RandomNumberGeneratorTest_NextSampleSlow0_Test),
    pub delete: unsafe fn(*mut RandomNumberGeneratorTest_NextSampleSlow0_Test),
    pub SetUp: unsafe fn(*mut RandomNumberGeneratorTest_NextSampleSlow0_Test),
    pub TearDown: unsafe fn(*mut RandomNumberGeneratorTest_NextSampleSlow0_Test),
    pub TestBody: unsafe fn(*mut RandomNumberGeneratorTest_NextSampleSlow0_Test),
    pub Setup:
        unsafe fn(*mut RandomNumberGeneratorTest_NextSampleSlow0_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RandomNumberGeneratorTest_NextSampleSlow0_Test_VTABLE: rt::Const<(
    rt::VTable<RandomNumberGeneratorTest_NextSampleSlow0_Test_vtable>,
    rt::VTable<WithParamInterface_vtable<i32>>,
)> = rt::Const::new((
    rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: RandomNumberGeneratorTest_NextSampleSlow0_Test_vtable {
            destroy: RandomNumberGeneratorTest_NextSampleSlow0_Test::dtor,
            delete: |p0| unsafe {
                RandomNumberGeneratorTest_NextSampleSlow0_Test::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
            TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
            TestBody: RandomNumberGeneratorTest_NextSampleSlow0_Test::TestBody,
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        },
    },
    rt::VTable {
        offset_to_top: -(offset_of!(
            RandomNumberGeneratorTest_NextSampleSlow0_Test,
            base.base.base_WithParamInterface_i32
        ) as isize),
        type_info: std::ptr::null(),
        slots: WithParamInterface_vtable::<i32> {
            destroy: |p0| unsafe {
                RandomNumberGeneratorTest_NextSampleSlow0_Test::dtor((p0 as *mut u8).sub(offset_of!(
                    RandomNumberGeneratorTest_NextSampleSlow0_Test,
                    base.base.base_WithParamInterface_i32
                ))
                    as *mut RandomNumberGeneratorTest_NextSampleSlow0_Test)
            },
            delete: |p0| unsafe {
                RandomNumberGeneratorTest_NextSampleSlow0_Test::dtor((p0 as *mut u8).sub(offset_of!(
                    RandomNumberGeneratorTest_NextSampleSlow0_Test,
                    base.base.base_WithParamInterface_i32
                ))
                    as *mut RandomNumberGeneratorTest_NextSampleSlow0_Test);
                rt::operator_delete((p0 as *mut u8).sub(offset_of!(
                    RandomNumberGeneratorTest_NextSampleSlow0_Test,
                    base.base.base_WithParamInterface_i32
                )) as *mut rt::c_void);
            },
            _of: std::marker::PhantomData,
        },
    },
));

impl RandomNumberGeneratorTest_NextSampleSlow0_Test {
    #[inline]
    pub unsafe fn AddToRegistry() -> i32 {
        {
            rt::temp!(t_1, basic_string<i8>);
            rt::temp!(t_3, basic_string<i8>);
            rt::temp!(t_2, CodeLocation);
            rt::temp!(t_6, basic_string<i8>);
            rt::temp!(t_5, CodeLocation);
            ParameterizedTestSuiteInfo::<RandomNumberGeneratorTest, i32>::AddTestPattern(
                ParameterizedTestSuiteRegistry::GetTestSuitePatternHolder_RandomNumberGeneratorTest(
                    UnitTest::parameterized_test_registry(UnitTest::GetInstance()),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_1.p(),
                            c"RandomNumberGeneratorTest".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_1.live()
                    },
                    {
                        CodeLocation::ctor_string(
                            t_2.p(),
                            {
                                <basic_string<i8>>::ctor_0(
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
                    rt::operator_new(size_of::<TestMetaFactory<Self, i32>>()) as *mut TestMetaFactory<Self, i32>,
                    TestMetaFactory::<Self, i32>::internal_new_90b1b(),
                ) as *mut TestMetaFactoryBase<i32>,
                {
                    CodeLocation::ctor_string(
                        t_5.p(),
                        {
                            <basic_string<i8>>::ctor_0(
                                t_6.p(),
                                c"../../test/unittests/base/utils/random-number-generator-unittest.cc".as_ptr(),
                                rt::zeroed!(allocator<i8>),
                            );
                            t_6.live()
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
    pub unsafe fn ctor(this: *mut Self) {
        RandomNumberGeneratorTest::ctor(this as *mut RandomNumberGeneratorTest);
        *(this as *mut *const rt::Table) =
            &raw const RandomNumberGeneratorTest_NextSampleSlow0_Test_VTABLE.0.0.slots as *const rt::Table;
        (*this).base.base.base_WithParamInterface_i32.vptr =
            &raw const RandomNumberGeneratorTest_NextSampleSlow0_Test_VTABLE.0.1.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let m: usize = 1;
        rt::local!(rng, RandomNumberGenerator);
        RandomNumberGenerator::ctor_isize(rng, *WithParamInterface::<i32>::testing_GetParam_f0e00() as isize);
        TestNextSample(rng, m, 0, true);
    }
}

pub static RandomNumberGeneratorTest_NextSampleSlow0_Test_gtest_registering_dummy_: rt::Global<i32> =
    rt::Global::zeroed();

pub unsafe fn start_RandomNumberGeneratorTest_NextSampleSlow0_Test_gtest_registering_dummy_() {
    *RandomNumberGeneratorTest_NextSampleSlow0_Test_gtest_registering_dummy_.p() =
        RandomNumberGeneratorTest_NextSampleSlow0_Test::AddToRegistry();
}

impl RandomNumberGeneratorTest_NextSampleSlow0_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { RandomNumberGeneratorTest::dtor(this as *mut RandomNumberGeneratorTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RandomNumberGeneratorTest_NextSample1_Test {
    pub base: RandomNumberGeneratorTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RandomNumberGeneratorTest_NextSample1_Test_vtable {
    pub destroy: unsafe fn(*mut RandomNumberGeneratorTest_NextSample1_Test),
    pub delete: unsafe fn(*mut RandomNumberGeneratorTest_NextSample1_Test),
    pub SetUp: unsafe fn(*mut RandomNumberGeneratorTest_NextSample1_Test),
    pub TearDown: unsafe fn(*mut RandomNumberGeneratorTest_NextSample1_Test),
    pub TestBody: unsafe fn(*mut RandomNumberGeneratorTest_NextSample1_Test),
    pub Setup: unsafe fn(*mut RandomNumberGeneratorTest_NextSample1_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RandomNumberGeneratorTest_NextSample1_Test_VTABLE: rt::Const<(
    rt::VTable<RandomNumberGeneratorTest_NextSample1_Test_vtable>,
    rt::VTable<WithParamInterface_vtable<i32>>,
)> =
    rt::Const::new((
        rt::VTable {
            offset_to_top: 0,
            type_info: std::ptr::null(),
            slots: RandomNumberGeneratorTest_NextSample1_Test_vtable {
                destroy: RandomNumberGeneratorTest_NextSample1_Test::dtor,
                delete: |p0| unsafe {
                    RandomNumberGeneratorTest_NextSample1_Test::dtor(p0);
                    rt::operator_delete(p0 as *mut rt::c_void);
                },
                SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
                TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
                TestBody: RandomNumberGeneratorTest_NextSample1_Test::TestBody,
                Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
            },
        },
        rt::VTable {
            offset_to_top: -(offset_of!(
                RandomNumberGeneratorTest_NextSample1_Test,
                base.base.base_WithParamInterface_i32
            ) as isize),
            type_info: std::ptr::null(),
            slots: WithParamInterface_vtable::<i32> {
                destroy: |p0| unsafe {
                    RandomNumberGeneratorTest_NextSample1_Test::dtor((p0 as *mut u8).sub(offset_of!(
                        RandomNumberGeneratorTest_NextSample1_Test,
                        base.base.base_WithParamInterface_i32
                    ))
                        as *mut RandomNumberGeneratorTest_NextSample1_Test)
                },
                delete: |p0| unsafe {
                    RandomNumberGeneratorTest_NextSample1_Test::dtor((p0 as *mut u8).sub(offset_of!(
                        RandomNumberGeneratorTest_NextSample1_Test,
                        base.base.base_WithParamInterface_i32
                    ))
                        as *mut RandomNumberGeneratorTest_NextSample1_Test);
                    rt::operator_delete((p0 as *mut u8).sub(offset_of!(
                        RandomNumberGeneratorTest_NextSample1_Test,
                        base.base.base_WithParamInterface_i32
                    )) as *mut rt::c_void);
                },
                _of: std::marker::PhantomData,
            },
        },
    ));

impl RandomNumberGeneratorTest_NextSample1_Test {
    #[inline]
    pub unsafe fn AddToRegistry() -> i32 {
        {
            rt::temp!(t_1, basic_string<i8>);
            rt::temp!(t_3, basic_string<i8>);
            rt::temp!(t_2, CodeLocation);
            rt::temp!(t_6, basic_string<i8>);
            rt::temp!(t_5, CodeLocation);
            ParameterizedTestSuiteInfo::<RandomNumberGeneratorTest, i32>::AddTestPattern(
                ParameterizedTestSuiteRegistry::GetTestSuitePatternHolder_RandomNumberGeneratorTest(
                    UnitTest::parameterized_test_registry(UnitTest::GetInstance()),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_1.p(),
                            c"RandomNumberGeneratorTest".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_1.live()
                    },
                    {
                        CodeLocation::ctor_string(
                            t_2.p(),
                            {
                                <basic_string<i8>>::ctor_0(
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
                    rt::operator_new(size_of::<TestMetaFactory<Self, i32>>()) as *mut TestMetaFactory<Self, i32>,
                    TestMetaFactory::<Self, i32>::internal_new_b47f7(),
                ) as *mut TestMetaFactoryBase<i32>,
                {
                    CodeLocation::ctor_string(
                        t_5.p(),
                        {
                            <basic_string<i8>>::ctor_0(
                                t_6.p(),
                                c"../../test/unittests/base/utils/random-number-generator-unittest.cc".as_ptr(),
                                rt::zeroed!(allocator<i8>),
                            );
                            t_6.live()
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
    pub unsafe fn ctor(this: *mut Self) {
        RandomNumberGeneratorTest::ctor(this as *mut RandomNumberGeneratorTest);
        *(this as *mut *const rt::Table) =
            &raw const RandomNumberGeneratorTest_NextSample1_Test_VTABLE.0.0.slots as *const rt::Table;
        (*this).base.base.base_WithParamInterface_i32.vptr =
            &raw const RandomNumberGeneratorTest_NextSample1_Test_VTABLE.0.1.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let m: usize = 10;
        rt::local!(rng, RandomNumberGenerator);
        RandomNumberGenerator::ctor_isize(rng, *WithParamInterface::<i32>::testing_GetParam_f0e00() as isize);
        for _ in 0..kMaxRuns {
            TestNextSample(rng, m, 1, false);
        }
    }
}

pub static RandomNumberGeneratorTest_NextSample1_Test_gtest_registering_dummy_: rt::Global<i32> = rt::Global::zeroed();

pub unsafe fn start_RandomNumberGeneratorTest_NextSample1_Test_gtest_registering_dummy_() {
    *RandomNumberGeneratorTest_NextSample1_Test_gtest_registering_dummy_.p() =
        RandomNumberGeneratorTest_NextSample1_Test::AddToRegistry();
}

impl RandomNumberGeneratorTest_NextSample1_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { RandomNumberGeneratorTest::dtor(this as *mut RandomNumberGeneratorTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RandomNumberGeneratorTest_NextSampleSlow1_Test {
    pub base: RandomNumberGeneratorTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RandomNumberGeneratorTest_NextSampleSlow1_Test_vtable {
    pub destroy: unsafe fn(*mut RandomNumberGeneratorTest_NextSampleSlow1_Test),
    pub delete: unsafe fn(*mut RandomNumberGeneratorTest_NextSampleSlow1_Test),
    pub SetUp: unsafe fn(*mut RandomNumberGeneratorTest_NextSampleSlow1_Test),
    pub TearDown: unsafe fn(*mut RandomNumberGeneratorTest_NextSampleSlow1_Test),
    pub TestBody: unsafe fn(*mut RandomNumberGeneratorTest_NextSampleSlow1_Test),
    pub Setup:
        unsafe fn(*mut RandomNumberGeneratorTest_NextSampleSlow1_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RandomNumberGeneratorTest_NextSampleSlow1_Test_VTABLE: rt::Const<(
    rt::VTable<RandomNumberGeneratorTest_NextSampleSlow1_Test_vtable>,
    rt::VTable<WithParamInterface_vtable<i32>>,
)> = rt::Const::new((
    rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: RandomNumberGeneratorTest_NextSampleSlow1_Test_vtable {
            destroy: RandomNumberGeneratorTest_NextSampleSlow1_Test::dtor,
            delete: |p0| unsafe {
                RandomNumberGeneratorTest_NextSampleSlow1_Test::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
            TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
            TestBody: RandomNumberGeneratorTest_NextSampleSlow1_Test::TestBody,
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        },
    },
    rt::VTable {
        offset_to_top: -(offset_of!(
            RandomNumberGeneratorTest_NextSampleSlow1_Test,
            base.base.base_WithParamInterface_i32
        ) as isize),
        type_info: std::ptr::null(),
        slots: WithParamInterface_vtable::<i32> {
            destroy: |p0| unsafe {
                RandomNumberGeneratorTest_NextSampleSlow1_Test::dtor((p0 as *mut u8).sub(offset_of!(
                    RandomNumberGeneratorTest_NextSampleSlow1_Test,
                    base.base.base_WithParamInterface_i32
                ))
                    as *mut RandomNumberGeneratorTest_NextSampleSlow1_Test)
            },
            delete: |p0| unsafe {
                RandomNumberGeneratorTest_NextSampleSlow1_Test::dtor((p0 as *mut u8).sub(offset_of!(
                    RandomNumberGeneratorTest_NextSampleSlow1_Test,
                    base.base.base_WithParamInterface_i32
                ))
                    as *mut RandomNumberGeneratorTest_NextSampleSlow1_Test);
                rt::operator_delete((p0 as *mut u8).sub(offset_of!(
                    RandomNumberGeneratorTest_NextSampleSlow1_Test,
                    base.base.base_WithParamInterface_i32
                )) as *mut rt::c_void);
            },
            _of: std::marker::PhantomData,
        },
    },
));

impl RandomNumberGeneratorTest_NextSampleSlow1_Test {
    #[inline]
    pub unsafe fn AddToRegistry() -> i32 {
        {
            rt::temp!(t_1, basic_string<i8>);
            rt::temp!(t_3, basic_string<i8>);
            rt::temp!(t_2, CodeLocation);
            rt::temp!(t_6, basic_string<i8>);
            rt::temp!(t_5, CodeLocation);
            ParameterizedTestSuiteInfo::<RandomNumberGeneratorTest, i32>::AddTestPattern(
                ParameterizedTestSuiteRegistry::GetTestSuitePatternHolder_RandomNumberGeneratorTest(
                    UnitTest::parameterized_test_registry(UnitTest::GetInstance()),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_1.p(),
                            c"RandomNumberGeneratorTest".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_1.live()
                    },
                    {
                        CodeLocation::ctor_string(
                            t_2.p(),
                            {
                                <basic_string<i8>>::ctor_0(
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
                    rt::operator_new(size_of::<TestMetaFactory<Self, i32>>()) as *mut TestMetaFactory<Self, i32>,
                    TestMetaFactory::<Self, i32>::internal_new_37b1d(),
                ) as *mut TestMetaFactoryBase<i32>,
                {
                    CodeLocation::ctor_string(
                        t_5.p(),
                        {
                            <basic_string<i8>>::ctor_0(
                                t_6.p(),
                                c"../../test/unittests/base/utils/random-number-generator-unittest.cc".as_ptr(),
                                rt::zeroed!(allocator<i8>),
                            );
                            t_6.live()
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
    pub unsafe fn ctor(this: *mut Self) {
        RandomNumberGeneratorTest::ctor(this as *mut RandomNumberGeneratorTest);
        *(this as *mut *const rt::Table) =
            &raw const RandomNumberGeneratorTest_NextSampleSlow1_Test_VTABLE.0.0.slots as *const rt::Table;
        (*this).base.base.base_WithParamInterface_i32.vptr =
            &raw const RandomNumberGeneratorTest_NextSampleSlow1_Test_VTABLE.0.1.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let m: usize = 10;
        rt::local!(rng, RandomNumberGenerator);
        RandomNumberGenerator::ctor_isize(rng, *WithParamInterface::<i32>::testing_GetParam_f0e00() as isize);
        for _ in 0..kMaxRuns {
            TestNextSample(rng, m, 1, true);
        }
    }
}

pub static RandomNumberGeneratorTest_NextSampleSlow1_Test_gtest_registering_dummy_: rt::Global<i32> =
    rt::Global::zeroed();

pub unsafe fn start_RandomNumberGeneratorTest_NextSampleSlow1_Test_gtest_registering_dummy_() {
    *RandomNumberGeneratorTest_NextSampleSlow1_Test_gtest_registering_dummy_.p() =
        RandomNumberGeneratorTest_NextSampleSlow1_Test::AddToRegistry();
}

impl RandomNumberGeneratorTest_NextSampleSlow1_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { RandomNumberGeneratorTest::dtor(this as *mut RandomNumberGeneratorTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RandomNumberGeneratorTest_NextSampleMax_Test {
    pub base: RandomNumberGeneratorTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RandomNumberGeneratorTest_NextSampleMax_Test_vtable {
    pub destroy: unsafe fn(*mut RandomNumberGeneratorTest_NextSampleMax_Test),
    pub delete: unsafe fn(*mut RandomNumberGeneratorTest_NextSampleMax_Test),
    pub SetUp: unsafe fn(*mut RandomNumberGeneratorTest_NextSampleMax_Test),
    pub TearDown: unsafe fn(*mut RandomNumberGeneratorTest_NextSampleMax_Test),
    pub TestBody: unsafe fn(*mut RandomNumberGeneratorTest_NextSampleMax_Test),
    pub Setup: unsafe fn(*mut RandomNumberGeneratorTest_NextSampleMax_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RandomNumberGeneratorTest_NextSampleMax_Test_VTABLE: rt::Const<(
    rt::VTable<RandomNumberGeneratorTest_NextSampleMax_Test_vtable>,
    rt::VTable<WithParamInterface_vtable<i32>>,
)> = rt::Const::new((
    rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: RandomNumberGeneratorTest_NextSampleMax_Test_vtable {
            destroy: RandomNumberGeneratorTest_NextSampleMax_Test::dtor,
            delete: |p0| unsafe {
                RandomNumberGeneratorTest_NextSampleMax_Test::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
            TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
            TestBody: RandomNumberGeneratorTest_NextSampleMax_Test::TestBody,
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        },
    },
    rt::VTable {
        offset_to_top: -(offset_of!(RandomNumberGeneratorTest_NextSampleMax_Test, base.base.base_WithParamInterface_i32)
            as isize),
        type_info: std::ptr::null(),
        slots: WithParamInterface_vtable::<i32> {
            destroy: |p0| unsafe {
                RandomNumberGeneratorTest_NextSampleMax_Test::dtor((p0 as *mut u8).sub(offset_of!(
                    RandomNumberGeneratorTest_NextSampleMax_Test,
                    base.base.base_WithParamInterface_i32
                ))
                    as *mut RandomNumberGeneratorTest_NextSampleMax_Test)
            },
            delete: |p0| unsafe {
                RandomNumberGeneratorTest_NextSampleMax_Test::dtor((p0 as *mut u8).sub(offset_of!(
                    RandomNumberGeneratorTest_NextSampleMax_Test,
                    base.base.base_WithParamInterface_i32
                ))
                    as *mut RandomNumberGeneratorTest_NextSampleMax_Test);
                rt::operator_delete((p0 as *mut u8).sub(offset_of!(
                    RandomNumberGeneratorTest_NextSampleMax_Test,
                    base.base.base_WithParamInterface_i32
                )) as *mut rt::c_void);
            },
            _of: std::marker::PhantomData,
        },
    },
));

impl RandomNumberGeneratorTest_NextSampleMax_Test {
    #[inline]
    pub unsafe fn AddToRegistry() -> i32 {
        {
            rt::temp!(t_1, basic_string<i8>);
            rt::temp!(t_3, basic_string<i8>);
            rt::temp!(t_2, CodeLocation);
            rt::temp!(t_6, basic_string<i8>);
            rt::temp!(t_5, CodeLocation);
            ParameterizedTestSuiteInfo::<RandomNumberGeneratorTest, i32>::AddTestPattern(
                ParameterizedTestSuiteRegistry::GetTestSuitePatternHolder_RandomNumberGeneratorTest(
                    UnitTest::parameterized_test_registry(UnitTest::GetInstance()),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_1.p(),
                            c"RandomNumberGeneratorTest".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_1.live()
                    },
                    {
                        CodeLocation::ctor_string(
                            t_2.p(),
                            {
                                <basic_string<i8>>::ctor_0(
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
                    rt::operator_new(size_of::<TestMetaFactory<Self, i32>>()) as *mut TestMetaFactory<Self, i32>,
                    TestMetaFactory::<Self, i32>::internal_new_8c261(),
                ) as *mut TestMetaFactoryBase<i32>,
                {
                    CodeLocation::ctor_string(
                        t_5.p(),
                        {
                            <basic_string<i8>>::ctor_0(
                                t_6.p(),
                                c"../../test/unittests/base/utils/random-number-generator-unittest.cc".as_ptr(),
                                rt::zeroed!(allocator<i8>),
                            );
                            t_6.live()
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
    pub unsafe fn ctor(this: *mut Self) {
        RandomNumberGeneratorTest::ctor(this as *mut RandomNumberGeneratorTest);
        *(this as *mut *const rt::Table) =
            &raw const RandomNumberGeneratorTest_NextSampleMax_Test_VTABLE.0.0.slots as *const rt::Table;
        (*this).base.base.base_WithParamInterface_i32.vptr =
            &raw const RandomNumberGeneratorTest_NextSampleMax_Test_VTABLE.0.1.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let m: usize = 10;
        rt::local!(rng, RandomNumberGenerator);
        RandomNumberGenerator::ctor_isize(rng, *WithParamInterface::<i32>::testing_GetParam_f0e00() as isize);
        for _ in 0..kMaxRuns {
            TestNextSample(rng, m, m, false);
        }
    }
}

pub static RandomNumberGeneratorTest_NextSampleMax_Test_gtest_registering_dummy_: rt::Global<i32> =
    rt::Global::zeroed();

pub unsafe fn start_RandomNumberGeneratorTest_NextSampleMax_Test_gtest_registering_dummy_() {
    *RandomNumberGeneratorTest_NextSampleMax_Test_gtest_registering_dummy_.p() =
        RandomNumberGeneratorTest_NextSampleMax_Test::AddToRegistry();
}

impl RandomNumberGeneratorTest_NextSampleMax_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { RandomNumberGeneratorTest::dtor(this as *mut RandomNumberGeneratorTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RandomNumberGeneratorTest_NextSampleSlowMax_Test {
    pub base: RandomNumberGeneratorTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RandomNumberGeneratorTest_NextSampleSlowMax_Test_vtable {
    pub destroy: unsafe fn(*mut RandomNumberGeneratorTest_NextSampleSlowMax_Test),
    pub delete: unsafe fn(*mut RandomNumberGeneratorTest_NextSampleSlowMax_Test),
    pub SetUp: unsafe fn(*mut RandomNumberGeneratorTest_NextSampleSlowMax_Test),
    pub TearDown: unsafe fn(*mut RandomNumberGeneratorTest_NextSampleSlowMax_Test),
    pub TestBody: unsafe fn(*mut RandomNumberGeneratorTest_NextSampleSlowMax_Test),
    pub Setup:
        unsafe fn(*mut RandomNumberGeneratorTest_NextSampleSlowMax_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RandomNumberGeneratorTest_NextSampleSlowMax_Test_VTABLE: rt::Const<(
    rt::VTable<RandomNumberGeneratorTest_NextSampleSlowMax_Test_vtable>,
    rt::VTable<WithParamInterface_vtable<i32>>,
)> = rt::Const::new((
    rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: RandomNumberGeneratorTest_NextSampleSlowMax_Test_vtable {
            destroy: RandomNumberGeneratorTest_NextSampleSlowMax_Test::dtor,
            delete: |p0| unsafe {
                RandomNumberGeneratorTest_NextSampleSlowMax_Test::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
            TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
            TestBody: RandomNumberGeneratorTest_NextSampleSlowMax_Test::TestBody,
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        },
    },
    rt::VTable {
        offset_to_top: -(offset_of!(
            RandomNumberGeneratorTest_NextSampleSlowMax_Test,
            base.base.base_WithParamInterface_i32
        ) as isize),
        type_info: std::ptr::null(),
        slots: WithParamInterface_vtable::<i32> {
            destroy: |p0| unsafe {
                RandomNumberGeneratorTest_NextSampleSlowMax_Test::dtor((p0 as *mut u8).sub(offset_of!(
                    RandomNumberGeneratorTest_NextSampleSlowMax_Test,
                    base.base.base_WithParamInterface_i32
                ))
                    as *mut RandomNumberGeneratorTest_NextSampleSlowMax_Test)
            },
            delete: |p0| unsafe {
                RandomNumberGeneratorTest_NextSampleSlowMax_Test::dtor((p0 as *mut u8).sub(offset_of!(
                    RandomNumberGeneratorTest_NextSampleSlowMax_Test,
                    base.base.base_WithParamInterface_i32
                ))
                    as *mut RandomNumberGeneratorTest_NextSampleSlowMax_Test);
                rt::operator_delete((p0 as *mut u8).sub(offset_of!(
                    RandomNumberGeneratorTest_NextSampleSlowMax_Test,
                    base.base.base_WithParamInterface_i32
                )) as *mut rt::c_void);
            },
            _of: std::marker::PhantomData,
        },
    },
));

impl RandomNumberGeneratorTest_NextSampleSlowMax_Test {
    #[inline]
    pub unsafe fn AddToRegistry() -> i32 {
        {
            rt::temp!(t_1, basic_string<i8>);
            rt::temp!(t_3, basic_string<i8>);
            rt::temp!(t_2, CodeLocation);
            rt::temp!(t_6, basic_string<i8>);
            rt::temp!(t_5, CodeLocation);
            ParameterizedTestSuiteInfo::<RandomNumberGeneratorTest, i32>::AddTestPattern(
                ParameterizedTestSuiteRegistry::GetTestSuitePatternHolder_RandomNumberGeneratorTest(
                    UnitTest::parameterized_test_registry(UnitTest::GetInstance()),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_1.p(),
                            c"RandomNumberGeneratorTest".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_1.live()
                    },
                    {
                        CodeLocation::ctor_string(
                            t_2.p(),
                            {
                                <basic_string<i8>>::ctor_0(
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
                    rt::operator_new(size_of::<TestMetaFactory<Self, i32>>()) as *mut TestMetaFactory<Self, i32>,
                    TestMetaFactory::<Self, i32>::internal_new_51b85(),
                ) as *mut TestMetaFactoryBase<i32>,
                {
                    CodeLocation::ctor_string(
                        t_5.p(),
                        {
                            <basic_string<i8>>::ctor_0(
                                t_6.p(),
                                c"../../test/unittests/base/utils/random-number-generator-unittest.cc".as_ptr(),
                                rt::zeroed!(allocator<i8>),
                            );
                            t_6.live()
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
    pub unsafe fn ctor(this: *mut Self) {
        RandomNumberGeneratorTest::ctor(this as *mut RandomNumberGeneratorTest);
        *(this as *mut *const rt::Table) =
            &raw const RandomNumberGeneratorTest_NextSampleSlowMax_Test_VTABLE.0.0.slots as *const rt::Table;
        (*this).base.base.base_WithParamInterface_i32.vptr =
            &raw const RandomNumberGeneratorTest_NextSampleSlowMax_Test_VTABLE.0.1.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let m: usize = 10;
        rt::local!(rng, RandomNumberGenerator);
        RandomNumberGenerator::ctor_isize(rng, *WithParamInterface::<i32>::testing_GetParam_f0e00() as isize);
        for _ in 0..kMaxRuns {
            TestNextSample(rng, m, m, true);
        }
    }
}

pub static RandomNumberGeneratorTest_NextSampleSlowMax_Test_gtest_registering_dummy_: rt::Global<i32> =
    rt::Global::zeroed();

pub unsafe fn start_RandomNumberGeneratorTest_NextSampleSlowMax_Test_gtest_registering_dummy_() {
    *RandomNumberGeneratorTest_NextSampleSlowMax_Test_gtest_registering_dummy_.p() =
        RandomNumberGeneratorTest_NextSampleSlowMax_Test::AddToRegistry();
}

impl RandomNumberGeneratorTest_NextSampleSlowMax_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { RandomNumberGeneratorTest::dtor(this as *mut RandomNumberGeneratorTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RandomNumberGeneratorTest_NextSampleHalf_Test {
    pub base: RandomNumberGeneratorTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RandomNumberGeneratorTest_NextSampleHalf_Test_vtable {
    pub destroy: unsafe fn(*mut RandomNumberGeneratorTest_NextSampleHalf_Test),
    pub delete: unsafe fn(*mut RandomNumberGeneratorTest_NextSampleHalf_Test),
    pub SetUp: unsafe fn(*mut RandomNumberGeneratorTest_NextSampleHalf_Test),
    pub TearDown: unsafe fn(*mut RandomNumberGeneratorTest_NextSampleHalf_Test),
    pub TestBody: unsafe fn(*mut RandomNumberGeneratorTest_NextSampleHalf_Test),
    pub Setup: unsafe fn(*mut RandomNumberGeneratorTest_NextSampleHalf_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RandomNumberGeneratorTest_NextSampleHalf_Test_VTABLE: rt::Const<(
    rt::VTable<RandomNumberGeneratorTest_NextSampleHalf_Test_vtable>,
    rt::VTable<WithParamInterface_vtable<i32>>,
)> = rt::Const::new((
    rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: RandomNumberGeneratorTest_NextSampleHalf_Test_vtable {
            destroy: RandomNumberGeneratorTest_NextSampleHalf_Test::dtor,
            delete: |p0| unsafe {
                RandomNumberGeneratorTest_NextSampleHalf_Test::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
            TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
            TestBody: RandomNumberGeneratorTest_NextSampleHalf_Test::TestBody,
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        },
    },
    rt::VTable {
        offset_to_top: -(offset_of!(
            RandomNumberGeneratorTest_NextSampleHalf_Test,
            base.base.base_WithParamInterface_i32
        ) as isize),
        type_info: std::ptr::null(),
        slots: WithParamInterface_vtable::<i32> {
            destroy: |p0| unsafe {
                RandomNumberGeneratorTest_NextSampleHalf_Test::dtor((p0 as *mut u8).sub(offset_of!(
                    RandomNumberGeneratorTest_NextSampleHalf_Test,
                    base.base.base_WithParamInterface_i32
                ))
                    as *mut RandomNumberGeneratorTest_NextSampleHalf_Test)
            },
            delete: |p0| unsafe {
                RandomNumberGeneratorTest_NextSampleHalf_Test::dtor((p0 as *mut u8).sub(offset_of!(
                    RandomNumberGeneratorTest_NextSampleHalf_Test,
                    base.base.base_WithParamInterface_i32
                ))
                    as *mut RandomNumberGeneratorTest_NextSampleHalf_Test);
                rt::operator_delete((p0 as *mut u8).sub(offset_of!(
                    RandomNumberGeneratorTest_NextSampleHalf_Test,
                    base.base.base_WithParamInterface_i32
                )) as *mut rt::c_void);
            },
            _of: std::marker::PhantomData,
        },
    },
));

impl RandomNumberGeneratorTest_NextSampleHalf_Test {
    #[inline]
    pub unsafe fn AddToRegistry() -> i32 {
        {
            rt::temp!(t_1, basic_string<i8>);
            rt::temp!(t_3, basic_string<i8>);
            rt::temp!(t_2, CodeLocation);
            rt::temp!(t_6, basic_string<i8>);
            rt::temp!(t_5, CodeLocation);
            ParameterizedTestSuiteInfo::<RandomNumberGeneratorTest, i32>::AddTestPattern(
                ParameterizedTestSuiteRegistry::GetTestSuitePatternHolder_RandomNumberGeneratorTest(
                    UnitTest::parameterized_test_registry(UnitTest::GetInstance()),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_1.p(),
                            c"RandomNumberGeneratorTest".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_1.live()
                    },
                    {
                        CodeLocation::ctor_string(
                            t_2.p(),
                            {
                                <basic_string<i8>>::ctor_0(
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
                    rt::operator_new(size_of::<TestMetaFactory<Self, i32>>()) as *mut TestMetaFactory<Self, i32>,
                    TestMetaFactory::<Self, i32>::internal_new_facd7(),
                ) as *mut TestMetaFactoryBase<i32>,
                {
                    CodeLocation::ctor_string(
                        t_5.p(),
                        {
                            <basic_string<i8>>::ctor_0(
                                t_6.p(),
                                c"../../test/unittests/base/utils/random-number-generator-unittest.cc".as_ptr(),
                                rt::zeroed!(allocator<i8>),
                            );
                            t_6.live()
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
    pub unsafe fn ctor(this: *mut Self) {
        RandomNumberGeneratorTest::ctor(this as *mut RandomNumberGeneratorTest);
        *(this as *mut *const rt::Table) =
            &raw const RandomNumberGeneratorTest_NextSampleHalf_Test_VTABLE.0.0.slots as *const rt::Table;
        (*this).base.base.base_WithParamInterface_i32.vptr =
            &raw const RandomNumberGeneratorTest_NextSampleHalf_Test_VTABLE.0.1.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let n: usize = 5;
        let m: usize = 10;
        rt::local!(rng, RandomNumberGenerator);
        RandomNumberGenerator::ctor_isize(rng, *WithParamInterface::<i32>::testing_GetParam_f0e00() as isize);
        for _ in 0..kMaxRuns {
            TestNextSample(rng, m, n, false);
        }
    }
}

pub static RandomNumberGeneratorTest_NextSampleHalf_Test_gtest_registering_dummy_: rt::Global<i32> =
    rt::Global::zeroed();

pub unsafe fn start_RandomNumberGeneratorTest_NextSampleHalf_Test_gtest_registering_dummy_() {
    *RandomNumberGeneratorTest_NextSampleHalf_Test_gtest_registering_dummy_.p() =
        RandomNumberGeneratorTest_NextSampleHalf_Test::AddToRegistry();
}

impl RandomNumberGeneratorTest_NextSampleHalf_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { RandomNumberGeneratorTest::dtor(this as *mut RandomNumberGeneratorTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RandomNumberGeneratorTest_NextSampleSlowHalf_Test {
    pub base: RandomNumberGeneratorTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RandomNumberGeneratorTest_NextSampleSlowHalf_Test_vtable {
    pub destroy: unsafe fn(*mut RandomNumberGeneratorTest_NextSampleSlowHalf_Test),
    pub delete: unsafe fn(*mut RandomNumberGeneratorTest_NextSampleSlowHalf_Test),
    pub SetUp: unsafe fn(*mut RandomNumberGeneratorTest_NextSampleSlowHalf_Test),
    pub TearDown: unsafe fn(*mut RandomNumberGeneratorTest_NextSampleSlowHalf_Test),
    pub TestBody: unsafe fn(*mut RandomNumberGeneratorTest_NextSampleSlowHalf_Test),
    pub Setup:
        unsafe fn(*mut RandomNumberGeneratorTest_NextSampleSlowHalf_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RandomNumberGeneratorTest_NextSampleSlowHalf_Test_VTABLE: rt::Const<(
    rt::VTable<RandomNumberGeneratorTest_NextSampleSlowHalf_Test_vtable>,
    rt::VTable<WithParamInterface_vtable<i32>>,
)> = rt::Const::new((
    rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: RandomNumberGeneratorTest_NextSampleSlowHalf_Test_vtable {
            destroy: RandomNumberGeneratorTest_NextSampleSlowHalf_Test::dtor,
            delete: |p0| unsafe {
                RandomNumberGeneratorTest_NextSampleSlowHalf_Test::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
            TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
            TestBody: RandomNumberGeneratorTest_NextSampleSlowHalf_Test::TestBody,
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        },
    },
    rt::VTable {
        offset_to_top: -(offset_of!(
            RandomNumberGeneratorTest_NextSampleSlowHalf_Test,
            base.base.base_WithParamInterface_i32
        ) as isize),
        type_info: std::ptr::null(),
        slots: WithParamInterface_vtable::<i32> {
            destroy: |p0| unsafe {
                RandomNumberGeneratorTest_NextSampleSlowHalf_Test::dtor((p0 as *mut u8).sub(offset_of!(
                    RandomNumberGeneratorTest_NextSampleSlowHalf_Test,
                    base.base.base_WithParamInterface_i32
                ))
                    as *mut RandomNumberGeneratorTest_NextSampleSlowHalf_Test)
            },
            delete: |p0| unsafe {
                RandomNumberGeneratorTest_NextSampleSlowHalf_Test::dtor((p0 as *mut u8).sub(offset_of!(
                    RandomNumberGeneratorTest_NextSampleSlowHalf_Test,
                    base.base.base_WithParamInterface_i32
                ))
                    as *mut RandomNumberGeneratorTest_NextSampleSlowHalf_Test);
                rt::operator_delete((p0 as *mut u8).sub(offset_of!(
                    RandomNumberGeneratorTest_NextSampleSlowHalf_Test,
                    base.base.base_WithParamInterface_i32
                )) as *mut rt::c_void);
            },
            _of: std::marker::PhantomData,
        },
    },
));

impl RandomNumberGeneratorTest_NextSampleSlowHalf_Test {
    #[inline]
    pub unsafe fn AddToRegistry() -> i32 {
        {
            rt::temp!(t_1, basic_string<i8>);
            rt::temp!(t_3, basic_string<i8>);
            rt::temp!(t_2, CodeLocation);
            rt::temp!(t_6, basic_string<i8>);
            rt::temp!(t_5, CodeLocation);
            ParameterizedTestSuiteInfo::<RandomNumberGeneratorTest, i32>::AddTestPattern(
                ParameterizedTestSuiteRegistry::GetTestSuitePatternHolder_RandomNumberGeneratorTest(
                    UnitTest::parameterized_test_registry(UnitTest::GetInstance()),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_1.p(),
                            c"RandomNumberGeneratorTest".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_1.live()
                    },
                    {
                        CodeLocation::ctor_string(
                            t_2.p(),
                            {
                                <basic_string<i8>>::ctor_0(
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
                    rt::operator_new(size_of::<TestMetaFactory<Self, i32>>()) as *mut TestMetaFactory<Self, i32>,
                    TestMetaFactory::<Self, i32>::internal_new_97493(),
                ) as *mut TestMetaFactoryBase<i32>,
                {
                    CodeLocation::ctor_string(
                        t_5.p(),
                        {
                            <basic_string<i8>>::ctor_0(
                                t_6.p(),
                                c"../../test/unittests/base/utils/random-number-generator-unittest.cc".as_ptr(),
                                rt::zeroed!(allocator<i8>),
                            );
                            t_6.live()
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
    pub unsafe fn ctor(this: *mut Self) {
        RandomNumberGeneratorTest::ctor(this as *mut RandomNumberGeneratorTest);
        *(this as *mut *const rt::Table) =
            &raw const RandomNumberGeneratorTest_NextSampleSlowHalf_Test_VTABLE.0.0.slots as *const rt::Table;
        (*this).base.base.base_WithParamInterface_i32.vptr =
            &raw const RandomNumberGeneratorTest_NextSampleSlowHalf_Test_VTABLE.0.1.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let n: usize = 5;
        let m: usize = 10;
        rt::local!(rng, RandomNumberGenerator);
        RandomNumberGenerator::ctor_isize(rng, *WithParamInterface::<i32>::testing_GetParam_f0e00() as isize);
        for _ in 0..kMaxRuns {
            TestNextSample(rng, m, n, true);
        }
    }
}

pub static RandomNumberGeneratorTest_NextSampleSlowHalf_Test_gtest_registering_dummy_: rt::Global<i32> =
    rt::Global::zeroed();

pub unsafe fn start_RandomNumberGeneratorTest_NextSampleSlowHalf_Test_gtest_registering_dummy_() {
    *RandomNumberGeneratorTest_NextSampleSlowHalf_Test_gtest_registering_dummy_.p() =
        RandomNumberGeneratorTest_NextSampleSlowHalf_Test::AddToRegistry();
}

impl RandomNumberGeneratorTest_NextSampleSlowHalf_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { RandomNumberGeneratorTest::dtor(this as *mut RandomNumberGeneratorTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RandomNumberGeneratorTest_NextSampleMoreThanHalf_Test {
    pub base: RandomNumberGeneratorTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RandomNumberGeneratorTest_NextSampleMoreThanHalf_Test_vtable {
    pub destroy: unsafe fn(*mut RandomNumberGeneratorTest_NextSampleMoreThanHalf_Test),
    pub delete: unsafe fn(*mut RandomNumberGeneratorTest_NextSampleMoreThanHalf_Test),
    pub SetUp: unsafe fn(*mut RandomNumberGeneratorTest_NextSampleMoreThanHalf_Test),
    pub TearDown: unsafe fn(*mut RandomNumberGeneratorTest_NextSampleMoreThanHalf_Test),
    pub TestBody: unsafe fn(*mut RandomNumberGeneratorTest_NextSampleMoreThanHalf_Test),
    pub Setup: unsafe fn(
        *mut RandomNumberGeneratorTest_NextSampleMoreThanHalf_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RandomNumberGeneratorTest_NextSampleMoreThanHalf_Test_VTABLE: rt::Const<(
    rt::VTable<RandomNumberGeneratorTest_NextSampleMoreThanHalf_Test_vtable>,
    rt::VTable<WithParamInterface_vtable<i32>>,
)> = rt::Const::new((
    rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: RandomNumberGeneratorTest_NextSampleMoreThanHalf_Test_vtable {
            destroy: RandomNumberGeneratorTest_NextSampleMoreThanHalf_Test::dtor,
            delete: |p0| unsafe {
                RandomNumberGeneratorTest_NextSampleMoreThanHalf_Test::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
            TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
            TestBody: RandomNumberGeneratorTest_NextSampleMoreThanHalf_Test::TestBody,
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        },
    },
    rt::VTable {
        offset_to_top: -(offset_of!(
            RandomNumberGeneratorTest_NextSampleMoreThanHalf_Test,
            base.base.base_WithParamInterface_i32
        ) as isize),
        type_info: std::ptr::null(),
        slots: WithParamInterface_vtable::<i32> {
            destroy: |p0| unsafe {
                RandomNumberGeneratorTest_NextSampleMoreThanHalf_Test::dtor((p0 as *mut u8).sub(offset_of!(
                    RandomNumberGeneratorTest_NextSampleMoreThanHalf_Test,
                    base.base.base_WithParamInterface_i32
                ))
                    as *mut RandomNumberGeneratorTest_NextSampleMoreThanHalf_Test)
            },
            delete: |p0| unsafe {
                RandomNumberGeneratorTest_NextSampleMoreThanHalf_Test::dtor((p0 as *mut u8).sub(offset_of!(
                    RandomNumberGeneratorTest_NextSampleMoreThanHalf_Test,
                    base.base.base_WithParamInterface_i32
                ))
                    as *mut RandomNumberGeneratorTest_NextSampleMoreThanHalf_Test);
                rt::operator_delete((p0 as *mut u8).sub(offset_of!(
                    RandomNumberGeneratorTest_NextSampleMoreThanHalf_Test,
                    base.base.base_WithParamInterface_i32
                )) as *mut rt::c_void);
            },
            _of: std::marker::PhantomData,
        },
    },
));

impl RandomNumberGeneratorTest_NextSampleMoreThanHalf_Test {
    #[inline]
    pub unsafe fn AddToRegistry() -> i32 {
        {
            rt::temp!(t_1, basic_string<i8>);
            rt::temp!(t_3, basic_string<i8>);
            rt::temp!(t_2, CodeLocation);
            rt::temp!(t_6, basic_string<i8>);
            rt::temp!(t_5, CodeLocation);
            ParameterizedTestSuiteInfo::<RandomNumberGeneratorTest, i32>::AddTestPattern(
                ParameterizedTestSuiteRegistry::GetTestSuitePatternHolder_RandomNumberGeneratorTest(
                    UnitTest::parameterized_test_registry(UnitTest::GetInstance()),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_1.p(),
                            c"RandomNumberGeneratorTest".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_1.live()
                    },
                    {
                        CodeLocation::ctor_string(
                            t_2.p(),
                            {
                                <basic_string<i8>>::ctor_0(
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
                    rt::operator_new(size_of::<TestMetaFactory<Self, i32>>()) as *mut TestMetaFactory<Self, i32>,
                    TestMetaFactory::<Self, i32>::internal_new_04cd8(),
                ) as *mut TestMetaFactoryBase<i32>,
                {
                    CodeLocation::ctor_string(
                        t_5.p(),
                        {
                            <basic_string<i8>>::ctor_0(
                                t_6.p(),
                                c"../../test/unittests/base/utils/random-number-generator-unittest.cc".as_ptr(),
                                rt::zeroed!(allocator<i8>),
                            );
                            t_6.live()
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
    pub unsafe fn ctor(this: *mut Self) {
        RandomNumberGeneratorTest::ctor(this as *mut RandomNumberGeneratorTest);
        *(this as *mut *const rt::Table) =
            &raw const RandomNumberGeneratorTest_NextSampleMoreThanHalf_Test_VTABLE.0.0.slots as *const rt::Table;
        (*this).base.base.base_WithParamInterface_i32.vptr =
            &raw const RandomNumberGeneratorTest_NextSampleMoreThanHalf_Test_VTABLE.0.1.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let n: usize = 90;
        let m: usize = 100;
        rt::local!(rng, RandomNumberGenerator);
        RandomNumberGenerator::ctor_isize(rng, *WithParamInterface::<i32>::testing_GetParam_f0e00() as isize);
        for _ in 0..kMaxRuns {
            TestNextSample(rng, m, n, false);
        }
    }
}

pub static RandomNumberGeneratorTest_NextSampleMoreThanHalf_Test_gtest_registering_dummy_: rt::Global<i32> =
    rt::Global::zeroed();

pub unsafe fn start_RandomNumberGeneratorTest_NextSampleMoreThanHalf_Test_gtest_registering_dummy_() {
    *RandomNumberGeneratorTest_NextSampleMoreThanHalf_Test_gtest_registering_dummy_.p() =
        RandomNumberGeneratorTest_NextSampleMoreThanHalf_Test::AddToRegistry();
}

impl RandomNumberGeneratorTest_NextSampleMoreThanHalf_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { RandomNumberGeneratorTest::dtor(this as *mut RandomNumberGeneratorTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RandomNumberGeneratorTest_NextSampleSlowMoreThanHalf_Test {
    pub base: RandomNumberGeneratorTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RandomNumberGeneratorTest_NextSampleSlowMoreThanHalf_Test_vtable {
    pub destroy: unsafe fn(*mut RandomNumberGeneratorTest_NextSampleSlowMoreThanHalf_Test),
    pub delete: unsafe fn(*mut RandomNumberGeneratorTest_NextSampleSlowMoreThanHalf_Test),
    pub SetUp: unsafe fn(*mut RandomNumberGeneratorTest_NextSampleSlowMoreThanHalf_Test),
    pub TearDown: unsafe fn(*mut RandomNumberGeneratorTest_NextSampleSlowMoreThanHalf_Test),
    pub TestBody: unsafe fn(*mut RandomNumberGeneratorTest_NextSampleSlowMoreThanHalf_Test),
    pub Setup: unsafe fn(
        *mut RandomNumberGeneratorTest_NextSampleSlowMoreThanHalf_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RandomNumberGeneratorTest_NextSampleSlowMoreThanHalf_Test_VTABLE: rt::Const<(
    rt::VTable<RandomNumberGeneratorTest_NextSampleSlowMoreThanHalf_Test_vtable>,
    rt::VTable<WithParamInterface_vtable<i32>>,
)> = rt::Const::new((
    rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: RandomNumberGeneratorTest_NextSampleSlowMoreThanHalf_Test_vtable {
            destroy: RandomNumberGeneratorTest_NextSampleSlowMoreThanHalf_Test::dtor,
            delete: |p0| unsafe {
                RandomNumberGeneratorTest_NextSampleSlowMoreThanHalf_Test::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
            TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
            TestBody: RandomNumberGeneratorTest_NextSampleSlowMoreThanHalf_Test::TestBody,
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        },
    },
    rt::VTable {
        offset_to_top: -(offset_of!(
            RandomNumberGeneratorTest_NextSampleSlowMoreThanHalf_Test,
            base.base.base_WithParamInterface_i32
        ) as isize),
        type_info: std::ptr::null(),
        slots: WithParamInterface_vtable::<i32> {
            destroy: |p0| unsafe {
                RandomNumberGeneratorTest_NextSampleSlowMoreThanHalf_Test::dtor((p0 as *mut u8).sub(offset_of!(
                    RandomNumberGeneratorTest_NextSampleSlowMoreThanHalf_Test,
                    base.base.base_WithParamInterface_i32
                ))
                    as *mut RandomNumberGeneratorTest_NextSampleSlowMoreThanHalf_Test)
            },
            delete: |p0| unsafe {
                RandomNumberGeneratorTest_NextSampleSlowMoreThanHalf_Test::dtor((p0 as *mut u8).sub(offset_of!(
                    RandomNumberGeneratorTest_NextSampleSlowMoreThanHalf_Test,
                    base.base.base_WithParamInterface_i32
                ))
                    as *mut RandomNumberGeneratorTest_NextSampleSlowMoreThanHalf_Test);
                rt::operator_delete((p0 as *mut u8).sub(offset_of!(
                    RandomNumberGeneratorTest_NextSampleSlowMoreThanHalf_Test,
                    base.base.base_WithParamInterface_i32
                )) as *mut rt::c_void);
            },
            _of: std::marker::PhantomData,
        },
    },
));

impl RandomNumberGeneratorTest_NextSampleSlowMoreThanHalf_Test {
    #[inline]
    pub unsafe fn AddToRegistry() -> i32 {
        {
            rt::temp!(t_1, basic_string<i8>);
            rt::temp!(t_3, basic_string<i8>);
            rt::temp!(t_2, CodeLocation);
            rt::temp!(t_6, basic_string<i8>);
            rt::temp!(t_5, CodeLocation);
            ParameterizedTestSuiteInfo::<RandomNumberGeneratorTest, i32>::AddTestPattern(
                ParameterizedTestSuiteRegistry::GetTestSuitePatternHolder_RandomNumberGeneratorTest(
                    UnitTest::parameterized_test_registry(UnitTest::GetInstance()),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_1.p(),
                            c"RandomNumberGeneratorTest".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_1.live()
                    },
                    {
                        CodeLocation::ctor_string(
                            t_2.p(),
                            {
                                <basic_string<i8>>::ctor_0(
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
                    rt::operator_new(size_of::<TestMetaFactory<Self, i32>>()) as *mut TestMetaFactory<Self, i32>,
                    TestMetaFactory::<Self, i32>::internal_new_1624b(),
                ) as *mut TestMetaFactoryBase<i32>,
                {
                    CodeLocation::ctor_string(
                        t_5.p(),
                        {
                            <basic_string<i8>>::ctor_0(
                                t_6.p(),
                                c"../../test/unittests/base/utils/random-number-generator-unittest.cc".as_ptr(),
                                rt::zeroed!(allocator<i8>),
                            );
                            t_6.live()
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
    pub unsafe fn ctor(this: *mut Self) {
        RandomNumberGeneratorTest::ctor(this as *mut RandomNumberGeneratorTest);
        *(this as *mut *const rt::Table) =
            &raw const RandomNumberGeneratorTest_NextSampleSlowMoreThanHalf_Test_VTABLE.0.0.slots as *const rt::Table;
        (*this).base.base.base_WithParamInterface_i32.vptr =
            &raw const RandomNumberGeneratorTest_NextSampleSlowMoreThanHalf_Test_VTABLE.0.1.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let n: usize = 90;
        let m: usize = 100;
        rt::local!(rng, RandomNumberGenerator);
        RandomNumberGenerator::ctor_isize(rng, *WithParamInterface::<i32>::testing_GetParam_f0e00() as isize);
        for _ in 0..kMaxRuns {
            TestNextSample(rng, m, n, true);
        }
    }
}

pub static RandomNumberGeneratorTest_NextSampleSlowMoreThanHalf_Test_gtest_registering_dummy_: rt::Global<i32> =
    rt::Global::zeroed();

pub unsafe fn start_RandomNumberGeneratorTest_NextSampleSlowMoreThanHalf_Test_gtest_registering_dummy_() {
    *RandomNumberGeneratorTest_NextSampleSlowMoreThanHalf_Test_gtest_registering_dummy_.p() =
        RandomNumberGeneratorTest_NextSampleSlowMoreThanHalf_Test::AddToRegistry();
}

impl RandomNumberGeneratorTest_NextSampleSlowMoreThanHalf_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { RandomNumberGeneratorTest::dtor(this as *mut RandomNumberGeneratorTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RandomNumberGeneratorTest_NextSampleLessThanHalf_Test {
    pub base: RandomNumberGeneratorTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RandomNumberGeneratorTest_NextSampleLessThanHalf_Test_vtable {
    pub destroy: unsafe fn(*mut RandomNumberGeneratorTest_NextSampleLessThanHalf_Test),
    pub delete: unsafe fn(*mut RandomNumberGeneratorTest_NextSampleLessThanHalf_Test),
    pub SetUp: unsafe fn(*mut RandomNumberGeneratorTest_NextSampleLessThanHalf_Test),
    pub TearDown: unsafe fn(*mut RandomNumberGeneratorTest_NextSampleLessThanHalf_Test),
    pub TestBody: unsafe fn(*mut RandomNumberGeneratorTest_NextSampleLessThanHalf_Test),
    pub Setup: unsafe fn(
        *mut RandomNumberGeneratorTest_NextSampleLessThanHalf_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RandomNumberGeneratorTest_NextSampleLessThanHalf_Test_VTABLE: rt::Const<(
    rt::VTable<RandomNumberGeneratorTest_NextSampleLessThanHalf_Test_vtable>,
    rt::VTable<WithParamInterface_vtable<i32>>,
)> = rt::Const::new((
    rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: RandomNumberGeneratorTest_NextSampleLessThanHalf_Test_vtable {
            destroy: RandomNumberGeneratorTest_NextSampleLessThanHalf_Test::dtor,
            delete: |p0| unsafe {
                RandomNumberGeneratorTest_NextSampleLessThanHalf_Test::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
            TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
            TestBody: RandomNumberGeneratorTest_NextSampleLessThanHalf_Test::TestBody,
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        },
    },
    rt::VTable {
        offset_to_top: -(offset_of!(
            RandomNumberGeneratorTest_NextSampleLessThanHalf_Test,
            base.base.base_WithParamInterface_i32
        ) as isize),
        type_info: std::ptr::null(),
        slots: WithParamInterface_vtable::<i32> {
            destroy: |p0| unsafe {
                RandomNumberGeneratorTest_NextSampleLessThanHalf_Test::dtor((p0 as *mut u8).sub(offset_of!(
                    RandomNumberGeneratorTest_NextSampleLessThanHalf_Test,
                    base.base.base_WithParamInterface_i32
                ))
                    as *mut RandomNumberGeneratorTest_NextSampleLessThanHalf_Test)
            },
            delete: |p0| unsafe {
                RandomNumberGeneratorTest_NextSampleLessThanHalf_Test::dtor((p0 as *mut u8).sub(offset_of!(
                    RandomNumberGeneratorTest_NextSampleLessThanHalf_Test,
                    base.base.base_WithParamInterface_i32
                ))
                    as *mut RandomNumberGeneratorTest_NextSampleLessThanHalf_Test);
                rt::operator_delete((p0 as *mut u8).sub(offset_of!(
                    RandomNumberGeneratorTest_NextSampleLessThanHalf_Test,
                    base.base.base_WithParamInterface_i32
                )) as *mut rt::c_void);
            },
            _of: std::marker::PhantomData,
        },
    },
));

impl RandomNumberGeneratorTest_NextSampleLessThanHalf_Test {
    #[inline]
    pub unsafe fn AddToRegistry() -> i32 {
        {
            rt::temp!(t_1, basic_string<i8>);
            rt::temp!(t_3, basic_string<i8>);
            rt::temp!(t_2, CodeLocation);
            rt::temp!(t_6, basic_string<i8>);
            rt::temp!(t_5, CodeLocation);
            ParameterizedTestSuiteInfo::<RandomNumberGeneratorTest, i32>::AddTestPattern(
                ParameterizedTestSuiteRegistry::GetTestSuitePatternHolder_RandomNumberGeneratorTest(
                    UnitTest::parameterized_test_registry(UnitTest::GetInstance()),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_1.p(),
                            c"RandomNumberGeneratorTest".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_1.live()
                    },
                    {
                        CodeLocation::ctor_string(
                            t_2.p(),
                            {
                                <basic_string<i8>>::ctor_0(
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
                    rt::operator_new(size_of::<TestMetaFactory<Self, i32>>()) as *mut TestMetaFactory<Self, i32>,
                    TestMetaFactory::<Self, i32>::internal_new_da015(),
                ) as *mut TestMetaFactoryBase<i32>,
                {
                    CodeLocation::ctor_string(
                        t_5.p(),
                        {
                            <basic_string<i8>>::ctor_0(
                                t_6.p(),
                                c"../../test/unittests/base/utils/random-number-generator-unittest.cc".as_ptr(),
                                rt::zeroed!(allocator<i8>),
                            );
                            t_6.live()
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
    pub unsafe fn ctor(this: *mut Self) {
        RandomNumberGeneratorTest::ctor(this as *mut RandomNumberGeneratorTest);
        *(this as *mut *const rt::Table) =
            &raw const RandomNumberGeneratorTest_NextSampleLessThanHalf_Test_VTABLE.0.0.slots as *const rt::Table;
        (*this).base.base.base_WithParamInterface_i32.vptr =
            &raw const RandomNumberGeneratorTest_NextSampleLessThanHalf_Test_VTABLE.0.1.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let n: usize = 10;
        let m: usize = 100;
        rt::local!(rng, RandomNumberGenerator);
        RandomNumberGenerator::ctor_isize(rng, *WithParamInterface::<i32>::testing_GetParam_f0e00() as isize);
        for _ in 0..kMaxRuns {
            TestNextSample(rng, m, n, false);
        }
    }
}

pub static RandomNumberGeneratorTest_NextSampleLessThanHalf_Test_gtest_registering_dummy_: rt::Global<i32> =
    rt::Global::zeroed();

pub unsafe fn start_RandomNumberGeneratorTest_NextSampleLessThanHalf_Test_gtest_registering_dummy_() {
    *RandomNumberGeneratorTest_NextSampleLessThanHalf_Test_gtest_registering_dummy_.p() =
        RandomNumberGeneratorTest_NextSampleLessThanHalf_Test::AddToRegistry();
}

impl RandomNumberGeneratorTest_NextSampleLessThanHalf_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { RandomNumberGeneratorTest::dtor(this as *mut RandomNumberGeneratorTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RandomNumberGeneratorTest_NextSampleSlowLessThanHalf_Test {
    pub base: RandomNumberGeneratorTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RandomNumberGeneratorTest_NextSampleSlowLessThanHalf_Test_vtable {
    pub destroy: unsafe fn(*mut RandomNumberGeneratorTest_NextSampleSlowLessThanHalf_Test),
    pub delete: unsafe fn(*mut RandomNumberGeneratorTest_NextSampleSlowLessThanHalf_Test),
    pub SetUp: unsafe fn(*mut RandomNumberGeneratorTest_NextSampleSlowLessThanHalf_Test),
    pub TearDown: unsafe fn(*mut RandomNumberGeneratorTest_NextSampleSlowLessThanHalf_Test),
    pub TestBody: unsafe fn(*mut RandomNumberGeneratorTest_NextSampleSlowLessThanHalf_Test),
    pub Setup: unsafe fn(
        *mut RandomNumberGeneratorTest_NextSampleSlowLessThanHalf_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RandomNumberGeneratorTest_NextSampleSlowLessThanHalf_Test_VTABLE: rt::Const<(
    rt::VTable<RandomNumberGeneratorTest_NextSampleSlowLessThanHalf_Test_vtable>,
    rt::VTable<WithParamInterface_vtable<i32>>,
)> = rt::Const::new((
    rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: RandomNumberGeneratorTest_NextSampleSlowLessThanHalf_Test_vtable {
            destroy: RandomNumberGeneratorTest_NextSampleSlowLessThanHalf_Test::dtor,
            delete: |p0| unsafe {
                RandomNumberGeneratorTest_NextSampleSlowLessThanHalf_Test::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
            TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
            TestBody: RandomNumberGeneratorTest_NextSampleSlowLessThanHalf_Test::TestBody,
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        },
    },
    rt::VTable {
        offset_to_top: -(offset_of!(
            RandomNumberGeneratorTest_NextSampleSlowLessThanHalf_Test,
            base.base.base_WithParamInterface_i32
        ) as isize),
        type_info: std::ptr::null(),
        slots: WithParamInterface_vtable::<i32> {
            destroy: |p0| unsafe {
                RandomNumberGeneratorTest_NextSampleSlowLessThanHalf_Test::dtor((p0 as *mut u8).sub(offset_of!(
                    RandomNumberGeneratorTest_NextSampleSlowLessThanHalf_Test,
                    base.base.base_WithParamInterface_i32
                ))
                    as *mut RandomNumberGeneratorTest_NextSampleSlowLessThanHalf_Test)
            },
            delete: |p0| unsafe {
                RandomNumberGeneratorTest_NextSampleSlowLessThanHalf_Test::dtor((p0 as *mut u8).sub(offset_of!(
                    RandomNumberGeneratorTest_NextSampleSlowLessThanHalf_Test,
                    base.base.base_WithParamInterface_i32
                ))
                    as *mut RandomNumberGeneratorTest_NextSampleSlowLessThanHalf_Test);
                rt::operator_delete((p0 as *mut u8).sub(offset_of!(
                    RandomNumberGeneratorTest_NextSampleSlowLessThanHalf_Test,
                    base.base.base_WithParamInterface_i32
                )) as *mut rt::c_void);
            },
            _of: std::marker::PhantomData,
        },
    },
));

impl RandomNumberGeneratorTest_NextSampleSlowLessThanHalf_Test {
    #[inline]
    pub unsafe fn AddToRegistry() -> i32 {
        {
            rt::temp!(t_1, basic_string<i8>);
            rt::temp!(t_3, basic_string<i8>);
            rt::temp!(t_2, CodeLocation);
            rt::temp!(t_6, basic_string<i8>);
            rt::temp!(t_5, CodeLocation);
            ParameterizedTestSuiteInfo::<RandomNumberGeneratorTest, i32>::AddTestPattern(
                ParameterizedTestSuiteRegistry::GetTestSuitePatternHolder_RandomNumberGeneratorTest(
                    UnitTest::parameterized_test_registry(UnitTest::GetInstance()),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_1.p(),
                            c"RandomNumberGeneratorTest".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_1.live()
                    },
                    {
                        CodeLocation::ctor_string(
                            t_2.p(),
                            {
                                <basic_string<i8>>::ctor_0(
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
                    rt::operator_new(size_of::<TestMetaFactory<Self, i32>>()) as *mut TestMetaFactory<Self, i32>,
                    TestMetaFactory::<Self, i32>::internal_new_a30f3(),
                ) as *mut TestMetaFactoryBase<i32>,
                {
                    CodeLocation::ctor_string(
                        t_5.p(),
                        {
                            <basic_string<i8>>::ctor_0(
                                t_6.p(),
                                c"../../test/unittests/base/utils/random-number-generator-unittest.cc".as_ptr(),
                                rt::zeroed!(allocator<i8>),
                            );
                            t_6.live()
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
    pub unsafe fn ctor(this: *mut Self) {
        RandomNumberGeneratorTest::ctor(this as *mut RandomNumberGeneratorTest);
        *(this as *mut *const rt::Table) =
            &raw const RandomNumberGeneratorTest_NextSampleSlowLessThanHalf_Test_VTABLE.0.0.slots as *const rt::Table;
        (*this).base.base.base_WithParamInterface_i32.vptr =
            &raw const RandomNumberGeneratorTest_NextSampleSlowLessThanHalf_Test_VTABLE.0.1.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let n: usize = 10;
        let m: usize = 100;
        rt::local!(rng, RandomNumberGenerator);
        RandomNumberGenerator::ctor_isize(rng, *WithParamInterface::<i32>::testing_GetParam_f0e00() as isize);
        for _ in 0..kMaxRuns {
            TestNextSample(rng, m, n, true);
        }
    }
}

pub static RandomNumberGeneratorTest_NextSampleSlowLessThanHalf_Test_gtest_registering_dummy_: rt::Global<i32> =
    rt::Global::zeroed();

pub unsafe fn start_RandomNumberGeneratorTest_NextSampleSlowLessThanHalf_Test_gtest_registering_dummy_() {
    *RandomNumberGeneratorTest_NextSampleSlowLessThanHalf_Test_gtest_registering_dummy_.p() =
        RandomNumberGeneratorTest_NextSampleSlowLessThanHalf_Test::AddToRegistry();
}

impl RandomNumberGeneratorTest_NextSampleSlowLessThanHalf_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { RandomNumberGeneratorTest::dtor(this as *mut RandomNumberGeneratorTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RandomNumberGeneratorTest_NextSampleSlowExcluded_Test {
    pub base: RandomNumberGeneratorTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RandomNumberGeneratorTest_NextSampleSlowExcluded_Test_vtable {
    pub destroy: unsafe fn(*mut RandomNumberGeneratorTest_NextSampleSlowExcluded_Test),
    pub delete: unsafe fn(*mut RandomNumberGeneratorTest_NextSampleSlowExcluded_Test),
    pub SetUp: unsafe fn(*mut RandomNumberGeneratorTest_NextSampleSlowExcluded_Test),
    pub TearDown: unsafe fn(*mut RandomNumberGeneratorTest_NextSampleSlowExcluded_Test),
    pub TestBody: unsafe fn(*mut RandomNumberGeneratorTest_NextSampleSlowExcluded_Test),
    pub Setup: unsafe fn(
        *mut RandomNumberGeneratorTest_NextSampleSlowExcluded_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RandomNumberGeneratorTest_NextSampleSlowExcluded_Test_VTABLE: rt::Const<(
    rt::VTable<RandomNumberGeneratorTest_NextSampleSlowExcluded_Test_vtable>,
    rt::VTable<WithParamInterface_vtable<i32>>,
)> = rt::Const::new((
    rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: RandomNumberGeneratorTest_NextSampleSlowExcluded_Test_vtable {
            destroy: RandomNumberGeneratorTest_NextSampleSlowExcluded_Test::dtor,
            delete: |p0| unsafe {
                RandomNumberGeneratorTest_NextSampleSlowExcluded_Test::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
            TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
            TestBody: RandomNumberGeneratorTest_NextSampleSlowExcluded_Test::TestBody,
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        },
    },
    rt::VTable {
        offset_to_top: -(offset_of!(
            RandomNumberGeneratorTest_NextSampleSlowExcluded_Test,
            base.base.base_WithParamInterface_i32
        ) as isize),
        type_info: std::ptr::null(),
        slots: WithParamInterface_vtable::<i32> {
            destroy: |p0| unsafe {
                RandomNumberGeneratorTest_NextSampleSlowExcluded_Test::dtor((p0 as *mut u8).sub(offset_of!(
                    RandomNumberGeneratorTest_NextSampleSlowExcluded_Test,
                    base.base.base_WithParamInterface_i32
                ))
                    as *mut RandomNumberGeneratorTest_NextSampleSlowExcluded_Test)
            },
            delete: |p0| unsafe {
                RandomNumberGeneratorTest_NextSampleSlowExcluded_Test::dtor((p0 as *mut u8).sub(offset_of!(
                    RandomNumberGeneratorTest_NextSampleSlowExcluded_Test,
                    base.base.base_WithParamInterface_i32
                ))
                    as *mut RandomNumberGeneratorTest_NextSampleSlowExcluded_Test);
                rt::operator_delete((p0 as *mut u8).sub(offset_of!(
                    RandomNumberGeneratorTest_NextSampleSlowExcluded_Test,
                    base.base.base_WithParamInterface_i32
                )) as *mut rt::c_void);
            },
            _of: std::marker::PhantomData,
        },
    },
));

impl RandomNumberGeneratorTest_NextSampleSlowExcluded_Test {
    #[inline]
    pub unsafe fn AddToRegistry() -> i32 {
        {
            rt::temp!(t_1, basic_string<i8>);
            rt::temp!(t_3, basic_string<i8>);
            rt::temp!(t_2, CodeLocation);
            rt::temp!(t_6, basic_string<i8>);
            rt::temp!(t_5, CodeLocation);
            ParameterizedTestSuiteInfo::<RandomNumberGeneratorTest, i32>::AddTestPattern(
                ParameterizedTestSuiteRegistry::GetTestSuitePatternHolder_RandomNumberGeneratorTest(
                    UnitTest::parameterized_test_registry(UnitTest::GetInstance()),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_1.p(),
                            c"RandomNumberGeneratorTest".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_1.live()
                    },
                    {
                        CodeLocation::ctor_string(
                            t_2.p(),
                            {
                                <basic_string<i8>>::ctor_0(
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
                    rt::operator_new(size_of::<TestMetaFactory<Self, i32>>()) as *mut TestMetaFactory<Self, i32>,
                    TestMetaFactory::<Self, i32>::internal_new_d07f13dcb15db62b(),
                ) as *mut TestMetaFactoryBase<i32>,
                {
                    CodeLocation::ctor_string(
                        t_5.p(),
                        {
                            <basic_string<i8>>::ctor_0(
                                t_6.p(),
                                c"../../test/unittests/base/utils/random-number-generator-unittest.cc".as_ptr(),
                                rt::zeroed!(allocator<i8>),
                            );
                            t_6.live()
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
    pub unsafe fn ctor(this: *mut Self) {
        RandomNumberGeneratorTest::ctor(this as *mut RandomNumberGeneratorTest);
        *(this as *mut *const rt::Table) =
            &raw const RandomNumberGeneratorTest_NextSampleSlowExcluded_Test_VTABLE.0.0.slots as *const rt::Table;
        (*this).base.base.base_WithParamInterface_i32.vptr =
            &raw const RandomNumberGeneratorTest_NextSampleSlowExcluded_Test_VTABLE.0.1.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let n: usize = 2;
        let m: usize = 10;
        rt::local!(excluded, unordered_set_usize);
        unordered_set_usize::ctor_initializer_list_usize(
            excluded,
            initializer_list::<usize> { __begin_: &[2usize, 4, 5, 9] as *const [usize; 4] as *const usize, __size_: 4 },
        );
        let _excluded = rt::guard(excluded);
        rt::local!(rng, RandomNumberGenerator);
        RandomNumberGenerator::ctor_isize(rng, *WithParamInterface::<i32>::testing_GetParam_f0e00() as isize);
        for _ in 0..kMaxRuns {
            rt::local!(sample, vector_ElementOfImplCorpusType);
            RandomNumberGenerator::NextSampleSlow(sample, rng, m, n, excluded);
            let _sample = rt::guard(sample);
            CheckSlowSample(sample, m, n, excluded);
        }
    }
}

pub static RandomNumberGeneratorTest_NextSampleSlowExcluded_Test_gtest_registering_dummy_: rt::Global<i32> =
    rt::Global::zeroed();

pub unsafe fn start_RandomNumberGeneratorTest_NextSampleSlowExcluded_Test_gtest_registering_dummy_() {
    *RandomNumberGeneratorTest_NextSampleSlowExcluded_Test_gtest_registering_dummy_.p() =
        RandomNumberGeneratorTest_NextSampleSlowExcluded_Test::AddToRegistry();
}

impl RandomNumberGeneratorTest_NextSampleSlowExcluded_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { RandomNumberGeneratorTest::dtor(this as *mut RandomNumberGeneratorTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RandomNumberGeneratorTest_NextSampleSlowExcludedMax1_Test {
    pub base: RandomNumberGeneratorTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RandomNumberGeneratorTest_NextSampleSlowExcludedMax1_Test_vtable {
    pub destroy: unsafe fn(*mut RandomNumberGeneratorTest_NextSampleSlowExcludedMax1_Test),
    pub delete: unsafe fn(*mut RandomNumberGeneratorTest_NextSampleSlowExcludedMax1_Test),
    pub SetUp: unsafe fn(*mut RandomNumberGeneratorTest_NextSampleSlowExcludedMax1_Test),
    pub TearDown: unsafe fn(*mut RandomNumberGeneratorTest_NextSampleSlowExcludedMax1_Test),
    pub TestBody: unsafe fn(*mut RandomNumberGeneratorTest_NextSampleSlowExcludedMax1_Test),
    pub Setup: unsafe fn(
        *mut RandomNumberGeneratorTest_NextSampleSlowExcludedMax1_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RandomNumberGeneratorTest_NextSampleSlowExcludedMax1_Test_VTABLE: rt::Const<(
    rt::VTable<RandomNumberGeneratorTest_NextSampleSlowExcludedMax1_Test_vtable>,
    rt::VTable<WithParamInterface_vtable<i32>>,
)> = rt::Const::new((
    rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: RandomNumberGeneratorTest_NextSampleSlowExcludedMax1_Test_vtable {
            destroy: RandomNumberGeneratorTest_NextSampleSlowExcludedMax1_Test::dtor,
            delete: |p0| unsafe {
                RandomNumberGeneratorTest_NextSampleSlowExcludedMax1_Test::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
            TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
            TestBody: RandomNumberGeneratorTest_NextSampleSlowExcludedMax1_Test::TestBody,
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        },
    },
    rt::VTable {
        offset_to_top: -(offset_of!(
            RandomNumberGeneratorTest_NextSampleSlowExcludedMax1_Test,
            base.base.base_WithParamInterface_i32
        ) as isize),
        type_info: std::ptr::null(),
        slots: WithParamInterface_vtable::<i32> {
            destroy: |p0| unsafe {
                RandomNumberGeneratorTest_NextSampleSlowExcludedMax1_Test::dtor((p0 as *mut u8).sub(offset_of!(
                    RandomNumberGeneratorTest_NextSampleSlowExcludedMax1_Test,
                    base.base.base_WithParamInterface_i32
                ))
                    as *mut RandomNumberGeneratorTest_NextSampleSlowExcludedMax1_Test)
            },
            delete: |p0| unsafe {
                RandomNumberGeneratorTest_NextSampleSlowExcludedMax1_Test::dtor((p0 as *mut u8).sub(offset_of!(
                    RandomNumberGeneratorTest_NextSampleSlowExcludedMax1_Test,
                    base.base.base_WithParamInterface_i32
                ))
                    as *mut RandomNumberGeneratorTest_NextSampleSlowExcludedMax1_Test);
                rt::operator_delete((p0 as *mut u8).sub(offset_of!(
                    RandomNumberGeneratorTest_NextSampleSlowExcludedMax1_Test,
                    base.base.base_WithParamInterface_i32
                )) as *mut rt::c_void);
            },
            _of: std::marker::PhantomData,
        },
    },
));

impl RandomNumberGeneratorTest_NextSampleSlowExcludedMax1_Test {
    #[inline]
    pub unsafe fn AddToRegistry() -> i32 {
        {
            rt::temp!(t_1, basic_string<i8>);
            rt::temp!(t_3, basic_string<i8>);
            rt::temp!(t_2, CodeLocation);
            rt::temp!(t_6, basic_string<i8>);
            rt::temp!(t_5, CodeLocation);
            ParameterizedTestSuiteInfo::<RandomNumberGeneratorTest, i32>::AddTestPattern(
                ParameterizedTestSuiteRegistry::GetTestSuitePatternHolder_RandomNumberGeneratorTest(
                    UnitTest::parameterized_test_registry(UnitTest::GetInstance()),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_1.p(),
                            c"RandomNumberGeneratorTest".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_1.live()
                    },
                    {
                        CodeLocation::ctor_string(
                            t_2.p(),
                            {
                                <basic_string<i8>>::ctor_0(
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
                    rt::operator_new(size_of::<TestMetaFactory<Self, i32>>()) as *mut TestMetaFactory<Self, i32>,
                    TestMetaFactory::<Self, i32>::internal_new_1a471(),
                ) as *mut TestMetaFactoryBase<i32>,
                {
                    CodeLocation::ctor_string(
                        t_5.p(),
                        {
                            <basic_string<i8>>::ctor_0(
                                t_6.p(),
                                c"../../test/unittests/base/utils/random-number-generator-unittest.cc".as_ptr(),
                                rt::zeroed!(allocator<i8>),
                            );
                            t_6.live()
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
    pub unsafe fn ctor(this: *mut Self) {
        RandomNumberGeneratorTest::ctor(this as *mut RandomNumberGeneratorTest);
        *(this as *mut *const rt::Table) =
            &raw const RandomNumberGeneratorTest_NextSampleSlowExcludedMax1_Test_VTABLE.0.0.slots as *const rt::Table;
        (*this).base.base.base_WithParamInterface_i32.vptr =
            &raw const RandomNumberGeneratorTest_NextSampleSlowExcludedMax1_Test_VTABLE.0.1.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let n: usize = 1;
        let m: usize = 5;
        rt::local!(excluded, unordered_set_usize);
        unordered_set_usize::ctor_initializer_list_usize(
            excluded,
            initializer_list::<usize> { __begin_: &[0usize, 2, 3, 4] as *const [usize; 4] as *const usize, __size_: 4 },
        );
        let _excluded = rt::guard(excluded);
        rt::local!(rng, RandomNumberGenerator);
        RandomNumberGenerator::ctor_isize(rng, *WithParamInterface::<i32>::testing_GetParam_f0e00() as isize);
        for _ in 0..kMaxRuns {
            rt::local!(sample, vector_ElementOfImplCorpusType);
            RandomNumberGenerator::NextSampleSlow(sample, rng, m, n, excluded);
            let _sample = rt::guard(sample);
            CheckSlowSample(sample, m, n, excluded);
        }
    }
}

pub static RandomNumberGeneratorTest_NextSampleSlowExcludedMax1_Test_gtest_registering_dummy_: rt::Global<i32> =
    rt::Global::zeroed();

pub unsafe fn start_RandomNumberGeneratorTest_NextSampleSlowExcludedMax1_Test_gtest_registering_dummy_() {
    *RandomNumberGeneratorTest_NextSampleSlowExcludedMax1_Test_gtest_registering_dummy_.p() =
        RandomNumberGeneratorTest_NextSampleSlowExcludedMax1_Test::AddToRegistry();
}

impl RandomNumberGeneratorTest_NextSampleSlowExcludedMax1_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { RandomNumberGeneratorTest::dtor(this as *mut RandomNumberGeneratorTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RandomNumberGeneratorTest_NextSampleSlowExcludedMax2_Test {
    pub base: RandomNumberGeneratorTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RandomNumberGeneratorTest_NextSampleSlowExcludedMax2_Test_vtable {
    pub destroy: unsafe fn(*mut RandomNumberGeneratorTest_NextSampleSlowExcludedMax2_Test),
    pub delete: unsafe fn(*mut RandomNumberGeneratorTest_NextSampleSlowExcludedMax2_Test),
    pub SetUp: unsafe fn(*mut RandomNumberGeneratorTest_NextSampleSlowExcludedMax2_Test),
    pub TearDown: unsafe fn(*mut RandomNumberGeneratorTest_NextSampleSlowExcludedMax2_Test),
    pub TestBody: unsafe fn(*mut RandomNumberGeneratorTest_NextSampleSlowExcludedMax2_Test),
    pub Setup: unsafe fn(
        *mut RandomNumberGeneratorTest_NextSampleSlowExcludedMax2_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RandomNumberGeneratorTest_NextSampleSlowExcludedMax2_Test_VTABLE: rt::Const<(
    rt::VTable<RandomNumberGeneratorTest_NextSampleSlowExcludedMax2_Test_vtable>,
    rt::VTable<WithParamInterface_vtable<i32>>,
)> = rt::Const::new((
    rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: RandomNumberGeneratorTest_NextSampleSlowExcludedMax2_Test_vtable {
            destroy: RandomNumberGeneratorTest_NextSampleSlowExcludedMax2_Test::dtor,
            delete: |p0| unsafe {
                RandomNumberGeneratorTest_NextSampleSlowExcludedMax2_Test::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
            TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
            TestBody: RandomNumberGeneratorTest_NextSampleSlowExcludedMax2_Test::TestBody,
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        },
    },
    rt::VTable {
        offset_to_top: -(offset_of!(
            RandomNumberGeneratorTest_NextSampleSlowExcludedMax2_Test,
            base.base.base_WithParamInterface_i32
        ) as isize),
        type_info: std::ptr::null(),
        slots: WithParamInterface_vtable::<i32> {
            destroy: |p0| unsafe {
                RandomNumberGeneratorTest_NextSampleSlowExcludedMax2_Test::dtor((p0 as *mut u8).sub(offset_of!(
                    RandomNumberGeneratorTest_NextSampleSlowExcludedMax2_Test,
                    base.base.base_WithParamInterface_i32
                ))
                    as *mut RandomNumberGeneratorTest_NextSampleSlowExcludedMax2_Test)
            },
            delete: |p0| unsafe {
                RandomNumberGeneratorTest_NextSampleSlowExcludedMax2_Test::dtor((p0 as *mut u8).sub(offset_of!(
                    RandomNumberGeneratorTest_NextSampleSlowExcludedMax2_Test,
                    base.base.base_WithParamInterface_i32
                ))
                    as *mut RandomNumberGeneratorTest_NextSampleSlowExcludedMax2_Test);
                rt::operator_delete((p0 as *mut u8).sub(offset_of!(
                    RandomNumberGeneratorTest_NextSampleSlowExcludedMax2_Test,
                    base.base.base_WithParamInterface_i32
                )) as *mut rt::c_void);
            },
            _of: std::marker::PhantomData,
        },
    },
));

impl RandomNumberGeneratorTest_NextSampleSlowExcludedMax2_Test {
    #[inline]
    pub unsafe fn AddToRegistry() -> i32 {
        {
            rt::temp!(t_1, basic_string<i8>);
            rt::temp!(t_3, basic_string<i8>);
            rt::temp!(t_2, CodeLocation);
            rt::temp!(t_6, basic_string<i8>);
            rt::temp!(t_5, CodeLocation);
            ParameterizedTestSuiteInfo::<RandomNumberGeneratorTest, i32>::AddTestPattern(
                ParameterizedTestSuiteRegistry::GetTestSuitePatternHolder_RandomNumberGeneratorTest(
                    UnitTest::parameterized_test_registry(UnitTest::GetInstance()),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_1.p(),
                            c"RandomNumberGeneratorTest".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_1.live()
                    },
                    {
                        CodeLocation::ctor_string(
                            t_2.p(),
                            {
                                <basic_string<i8>>::ctor_0(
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
                    rt::operator_new(size_of::<TestMetaFactory<Self, i32>>()) as *mut TestMetaFactory<Self, i32>,
                    TestMetaFactory::<Self, i32>::internal_new_a11ee(),
                ) as *mut TestMetaFactoryBase<i32>,
                {
                    CodeLocation::ctor_string(
                        t_5.p(),
                        {
                            <basic_string<i8>>::ctor_0(
                                t_6.p(),
                                c"../../test/unittests/base/utils/random-number-generator-unittest.cc".as_ptr(),
                                rt::zeroed!(allocator<i8>),
                            );
                            t_6.live()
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
    pub unsafe fn ctor(this: *mut Self) {
        RandomNumberGeneratorTest::ctor(this as *mut RandomNumberGeneratorTest);
        *(this as *mut *const rt::Table) =
            &raw const RandomNumberGeneratorTest_NextSampleSlowExcludedMax2_Test_VTABLE.0.0.slots as *const rt::Table;
        (*this).base.base.base_WithParamInterface_i32.vptr =
            &raw const RandomNumberGeneratorTest_NextSampleSlowExcludedMax2_Test_VTABLE.0.1.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let n: usize = 7;
        let m: usize = 10;
        rt::local!(excluded, unordered_set_usize);
        unordered_set_usize::ctor_initializer_list_usize(
            excluded,
            initializer_list::<usize> { __begin_: &[0usize, 4, 8] as *const [usize; 3] as *const usize, __size_: 3 },
        );
        let _excluded = rt::guard(excluded);
        rt::local!(rng, RandomNumberGenerator);
        RandomNumberGenerator::ctor_isize(rng, *WithParamInterface::<i32>::testing_GetParam_f0e00() as isize);
        for _ in 0..kMaxRuns {
            rt::local!(sample, vector_ElementOfImplCorpusType);
            RandomNumberGenerator::NextSampleSlow(sample, rng, m, n, excluded);
            let _sample = rt::guard(sample);
            CheckSlowSample(sample, m, n, excluded);
        }
    }
}

pub static RandomNumberGeneratorTest_NextSampleSlowExcludedMax2_Test_gtest_registering_dummy_: rt::Global<i32> =
    rt::Global::zeroed();

pub unsafe fn start_RandomNumberGeneratorTest_NextSampleSlowExcludedMax2_Test_gtest_registering_dummy_() {
    *RandomNumberGeneratorTest_NextSampleSlowExcludedMax2_Test_gtest_registering_dummy_.p() =
        RandomNumberGeneratorTest_NextSampleSlowExcludedMax2_Test::AddToRegistry();
}

impl RandomNumberGeneratorTest_NextSampleSlowExcludedMax2_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { RandomNumberGeneratorTest::dtor(this as *mut RandomNumberGeneratorTest); }
}

pub unsafe fn gtest_RandomSeedsRandomNumberGeneratorTest_EvalGenerateName_(
    ret: *mut basic_string<i8>,
    info: *const TestParamInfo<i32>,
) {
    AlwaysFalse();
    internal_DefaultParamName_T_384_a79d7::<i32>(ret, *info);
}

pub unsafe fn gtest_RandomSeedsRandomNumberGeneratorTest_EvalGenerator_(ret: *mut ParamGenerator<i32>) {
    ValueArray_i32_i32_i32_i32_ed0c::to_ParamGenerator_i32_i32(
        ret,
        &Values_i32_i32_i32_i32_aead(-2147483647 - 1, -1, 0, 1, 42, 100, 1234567890, 987654321, i32::MAX),
    );
}

pub static gtest_RandomSeedsRandomNumberGeneratorTest_dummy_: rt::Global<i32> = rt::Global::zeroed();

pub unsafe fn start_gtest_RandomSeedsRandomNumberGeneratorTest_dummy_() {
    *gtest_RandomSeedsRandomNumberGeneratorTest_dummy_.p() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, basic_string<i8>);
        ParameterizedTestSuiteInfo::<RandomNumberGeneratorTest, i32>::AddTestSuiteInstantiation(
            ParameterizedTestSuiteRegistry::GetTestSuitePatternHolder_RandomNumberGeneratorTest(
                UnitTest::parameterized_test_registry(UnitTest::GetInstance()),
                {
                    <basic_string<i8>>::ctor_0(
                        t_1.p(),
                        c"RandomNumberGeneratorTest".as_ptr(),
                        rt::zeroed!(allocator<i8>),
                    );
                    t_1.live()
                },
                {
                    CodeLocation::ctor_string(
                        t_2.p(),
                        {
                            <basic_string<i8>>::ctor_0(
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
                <basic_string<i8>>::ctor_0(t_4.p(), c"RandomSeeds".as_ptr(), rt::zeroed!(allocator<i8>));
                t_4.live()
            },
            Some(gtest_RandomSeedsRandomNumberGeneratorTest_EvalGenerator_),
            Some(gtest_RandomSeedsRandomNumberGeneratorTest_EvalGenerateName_),
            c"../../test/unittests/base/utils/random-number-generator-unittest.cc".as_ptr(),
            264,
        )
    };
}

pub static kRandomSeeds: rt::Const<[isize; 6]> = rt::Const::new([-1, 1, 42, 100, 1234567890, 987654321]);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RandomNumberGeneratorIsolateTest_RandomSeedFlagIsUsed_Test {
    pub base: WithDefaultPlatformMixin<Test>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RandomNumberGeneratorIsolateTest_RandomSeedFlagIsUsed_Test_vtable {
    pub destroy: unsafe fn(*mut RandomNumberGeneratorIsolateTest_RandomSeedFlagIsUsed_Test),
    pub delete: unsafe fn(*mut RandomNumberGeneratorIsolateTest_RandomSeedFlagIsUsed_Test),
    pub SetUp: unsafe fn(*mut RandomNumberGeneratorIsolateTest_RandomSeedFlagIsUsed_Test),
    pub TearDown: unsafe fn(*mut RandomNumberGeneratorIsolateTest_RandomSeedFlagIsUsed_Test),
    pub TestBody: unsafe fn(*mut RandomNumberGeneratorIsolateTest_RandomSeedFlagIsUsed_Test),
    pub Setup: unsafe fn(
        *mut RandomNumberGeneratorIsolateTest_RandomSeedFlagIsUsed_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RandomNumberGeneratorIsolateTest_RandomSeedFlagIsUsed_Test_VTABLE: rt::Const<(
    rt::VTable<RandomNumberGeneratorIsolateTest_RandomSeedFlagIsUsed_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RandomNumberGeneratorIsolateTest_RandomSeedFlagIsUsed_Test_vtable {
        destroy: RandomNumberGeneratorIsolateTest_RandomSeedFlagIsUsed_Test::dtor,
        delete: |p0| unsafe {
            RandomNumberGeneratorIsolateTest_RandomSeedFlagIsUsed_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RandomNumberGeneratorIsolateTest_RandomSeedFlagIsUsed_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RandomNumberGeneratorIsolateTest_RandomSeedFlagIsUsed_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithDefaultPlatformMixin::<Test>::v8_ctor_5a2f3(this as *mut WithDefaultPlatformMixin<Test>);
        (*this).base.base.vptr =
            &raw const RandomNumberGeneratorIsolateTest_RandomSeedFlagIsUsed_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let mut n: u32 = 0;
        while (n as usize) < rt::len(kRandomSeeds.p()) {
            {
                rt::local!(flag_scope, FlagScope<i32>);
                FlagScope::<i32>::ctor(
                    flag_scope,
                    &raw mut (*v8_flags.p()).random_seed,
                    *(kRandomSeeds.p() as *const isize).offset(n as isize) as i32,
                );
                let _flag_scope = rt::guard(flag_scope);
                rt::local!(isolate_wrapper, IsolateWrapper);
                IsolateWrapper::ctor(isolate_wrapper, kNoCounters, true);
                let _isolate_wrapper = rt::guard(isolate_wrapper);
                let rng = Isolate::random_number_generator(IsolateWrapper::i_isolate(isolate_wrapper));
                let _cmp = CmpEQImpl_isize_isize(
                    *(kRandomSeeds.p() as *const isize).offset(n as isize),
                    RandomNumberGenerator::initial_seed(rng),
                );
                rt::check!(_cmp, V8_Fatal, c"kRandomSeeds[n] == rng.initial_seed()");
            }
            n += 1;
        }
    }
}

pub static RandomNumberGeneratorIsolateTest_RandomSeedFlagIsUsed_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_RandomNumberGeneratorIsolateTest_RandomSeedFlagIsUsed_Test_test_info_() {
    *RandomNumberGeneratorIsolateTest_RandomSeedFlagIsUsed_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_9101);
        <basic_string<i8>>::ctor_0(t_1.p(), c"RandomNumberGeneratorIsolateTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RandomSeedFlagIsUsed".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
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
            GetTypeId_TestWithPlatform(),
            SuiteApiResolver::<WithDefaultPlatformMixin<Test>>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/base/utils/random-number-generator-unittest.cc".as_ptr(),
                276,
            ),
            SuiteApiResolver::<WithDefaultPlatformMixin<Test>>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/base/utils/random-number-generator-unittest.cc".as_ptr(),
                276,
            ),
            unique_ptr_9101::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<RandomNumberGeneratorIsolateTest_RandomSeedFlagIsUsed_Test>,
                >(TestFactoryImpl::<
                    RandomNumberGeneratorIsolateTest_RandomSeedFlagIsUsed_Test,
                >::internal_new_9edf3());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RandomNumberGeneratorIsolateTest_RandomSeedFlagIsUsed_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithDefaultPlatformMixin::<Test>::v8_dtor_f9578(this as *mut WithDefaultPlatformMixin<Test>);
    }
}

/// Chi squared for getting m 0s out of n bits.
pub unsafe fn ChiSquared(m: i32, n: i32) -> f64 {
    let ys_minus_np1 = m as f64 - n as f64 / 2.0;
    let chi_squared_1 = ys_minus_np1 * ys_minus_np1 * 2.0 / n as f64;
    let ys_minus_np2 = n.wrapping_sub(m) as f64 - n as f64 / 2.0;
    let chi_squared_2 = ys_minus_np2 * ys_minus_np2 * 2.0 / n as f64;
    chi_squared_1 + chi_squared_2
}

/// Test for correlations between recent bits from the PRNG, or bits that are
/// biased.
pub unsafe fn RandomBitCorrelation(random_bit: i32) {
    rt::local!(flag_scope, FlagScope<i32>);
    FlagScope::<i32>::ctor(flag_scope, &raw mut (*v8_flags.p()).random_seed, 31415926);
    let _flag_scope = rt::guard(flag_scope);
    rt::local!(isolate_wrapper, IsolateWrapper);
    IsolateWrapper::ctor(isolate_wrapper, kNoCounters, true);
    let _isolate_wrapper = rt::guard(isolate_wrapper);
    let isolate = IsolateWrapper::isolate(isolate_wrapper);
    let i_isolate = IsolateWrapper::i_isolate(isolate_wrapper);
    let rng = Isolate::random_number_generator(i_isolate);
    let kHistory: i32 = 8;
    let kRepeats: i32 = 10000;
    rt::local!(history, [u32; 8]);
    // The predictor bit is either constant 0 or 1, or one of the bits from the
    // history.
    for predictor_bit in -2..32i32 {
        // The predicted bit is one of the bits from the PRNG.
        for ago in 0..kHistory {
            // We don't want to check whether each bit predicts itself.
            if ago == 0 && predictor_bit == random_bit {
                continue;
            }
            // Enter the new random value into the history
            let mut i = ago;
            while i >= 0 {
                *(history as *mut u32).offset(i as isize) =
                    base_bit_cast_T_144_2b5b3::<i32, u32>(&RandomNumberGenerator::NextInt(rng));
                i -= 1;
            }
            // Find out how many of the bits are the same as the prediction bit.
            let mut m: i32 = 0;
            for _ in 0..kRepeats {
                let _scope = rt::scoped(HandleScope::new(isolate));
                let random = base_bit_cast_T_144_2b5b3::<i32, u32>(&RandomNumberGenerator::NextInt(rng));
                let mut j = ago - 1;
                while j >= 0 {
                    *(history as *mut u32).offset(j.wrapping_add(1) as isize) =
                        *(history as *mut u32).offset(j as isize);
                    j -= 1;
                }
                (*history)[0] = random;
                let predicted: i32 = if predictor_bit >= 0 {
                    ((*(history as *mut u32).offset(ago as isize) >> predictor_bit) & 1) as i32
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
            let chi_squared = ChiSquared(m, kRepeats);
            if chi_squared > 24.0 {
                let percent: i32 = rt::f64_to_i32(m as f64 * 100.0 / kRepeats as f64);
                if predictor_bit < 0 {
                    PrintF(
                        c"Bit %d is %d %d%% of the time\n".as_ptr(),
                        rt::va!(random_bit, if predictor_bit == -2 { 0i32 } else { 1i32 }, percent),
                    );
                } else {
                    PrintF(
                        c"Bit %d is the same as bit %d %d ago %d%% of the time\n".as_ptr(),
                        rt::va!(random_bit, predictor_bit, ago, percent),
                    );
                }
            }
            // For 1 degree of freedom this corresponds to 1 in a million.  We are
            // running ~8000 tests, so that would be surprising.
            let _cmp = CmpLEImpl_f64_i32(chi_squared, 24);
            rt::check!(_cmp, V8_Fatal, c"chi_squared <= 24");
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
pub struct RandomNumberGeneratorIsolateTest_RandomBitCorrelations0_Test {
    pub base: WithDefaultPlatformMixin<Test>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RandomNumberGeneratorIsolateTest_RandomBitCorrelations0_Test_vtable {
    pub destroy: unsafe fn(*mut RandomNumberGeneratorIsolateTest_RandomBitCorrelations0_Test),
    pub delete: unsafe fn(*mut RandomNumberGeneratorIsolateTest_RandomBitCorrelations0_Test),
    pub SetUp: unsafe fn(*mut RandomNumberGeneratorIsolateTest_RandomBitCorrelations0_Test),
    pub TearDown: unsafe fn(*mut RandomNumberGeneratorIsolateTest_RandomBitCorrelations0_Test),
    pub TestBody: unsafe fn(*mut RandomNumberGeneratorIsolateTest_RandomBitCorrelations0_Test),
    pub Setup: unsafe fn(
        *mut RandomNumberGeneratorIsolateTest_RandomBitCorrelations0_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RandomNumberGeneratorIsolateTest_RandomBitCorrelations0_Test_VTABLE: rt::Const<(
    rt::VTable<RandomNumberGeneratorIsolateTest_RandomBitCorrelations0_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RandomNumberGeneratorIsolateTest_RandomBitCorrelations0_Test_vtable {
        destroy: RandomNumberGeneratorIsolateTest_RandomBitCorrelations0_Test::dtor,
        delete: |p0| unsafe {
            RandomNumberGeneratorIsolateTest_RandomBitCorrelations0_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RandomNumberGeneratorIsolateTest_RandomBitCorrelations0_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RandomNumberGeneratorIsolateTest_RandomBitCorrelations0_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithDefaultPlatformMixin::<Test>::v8_ctor_5a2f3(this as *mut WithDefaultPlatformMixin<Test>);
        (*this).base.base.vptr =
            &raw const RandomNumberGeneratorIsolateTest_RandomBitCorrelations0_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) { RandomBitCorrelation(0); }
}

pub static RandomNumberGeneratorIsolateTest_RandomBitCorrelations0_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_RandomNumberGeneratorIsolateTest_RandomBitCorrelations0_Test_test_info_() {
    *RandomNumberGeneratorIsolateTest_RandomBitCorrelations0_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_b0ba);
        <basic_string<i8>>::ctor_0(t_1.p(), c"RandomNumberGeneratorIsolateTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RandomBitCorrelations0".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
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
            GetTypeId_TestWithPlatform(),
            SuiteApiResolver::<WithDefaultPlatformMixin<Test>>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/base/utils/random-number-generator-unittest.cc".as_ptr(),
                373,
            ),
            SuiteApiResolver::<WithDefaultPlatformMixin<Test>>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/base/utils/random-number-generator-unittest.cc".as_ptr(),
                373,
            ),
            unique_ptr_b0ba::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<RandomNumberGeneratorIsolateTest_RandomBitCorrelations0_Test>,
                >(TestFactoryImpl::<
                    RandomNumberGeneratorIsolateTest_RandomBitCorrelations0_Test,
                >::internal_new_c10b2());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RandomNumberGeneratorIsolateTest_RandomBitCorrelations0_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithDefaultPlatformMixin::<Test>::v8_dtor_f9578(this as *mut WithDefaultPlatformMixin<Test>);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RandomNumberGeneratorIsolateTest_RandomBitCorrelations1_Test {
    pub base: WithDefaultPlatformMixin<Test>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RandomNumberGeneratorIsolateTest_RandomBitCorrelations1_Test_vtable {
    pub destroy: unsafe fn(*mut RandomNumberGeneratorIsolateTest_RandomBitCorrelations1_Test),
    pub delete: unsafe fn(*mut RandomNumberGeneratorIsolateTest_RandomBitCorrelations1_Test),
    pub SetUp: unsafe fn(*mut RandomNumberGeneratorIsolateTest_RandomBitCorrelations1_Test),
    pub TearDown: unsafe fn(*mut RandomNumberGeneratorIsolateTest_RandomBitCorrelations1_Test),
    pub TestBody: unsafe fn(*mut RandomNumberGeneratorIsolateTest_RandomBitCorrelations1_Test),
    pub Setup: unsafe fn(
        *mut RandomNumberGeneratorIsolateTest_RandomBitCorrelations1_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RandomNumberGeneratorIsolateTest_RandomBitCorrelations1_Test_VTABLE: rt::Const<(
    rt::VTable<RandomNumberGeneratorIsolateTest_RandomBitCorrelations1_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RandomNumberGeneratorIsolateTest_RandomBitCorrelations1_Test_vtable {
        destroy: RandomNumberGeneratorIsolateTest_RandomBitCorrelations1_Test::dtor,
        delete: |p0| unsafe {
            RandomNumberGeneratorIsolateTest_RandomBitCorrelations1_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RandomNumberGeneratorIsolateTest_RandomBitCorrelations1_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RandomNumberGeneratorIsolateTest_RandomBitCorrelations1_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithDefaultPlatformMixin::<Test>::v8_ctor_5a2f3(this as *mut WithDefaultPlatformMixin<Test>);
        (*this).base.base.vptr =
            &raw const RandomNumberGeneratorIsolateTest_RandomBitCorrelations1_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) { RandomBitCorrelation(1); }
}

pub static RandomNumberGeneratorIsolateTest_RandomBitCorrelations1_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_RandomNumberGeneratorIsolateTest_RandomBitCorrelations1_Test_test_info_() {
    *RandomNumberGeneratorIsolateTest_RandomBitCorrelations1_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_7394);
        <basic_string<i8>>::ctor_0(t_1.p(), c"RandomNumberGeneratorIsolateTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RandomBitCorrelations1".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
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
            GetTypeId_TestWithPlatform(),
            SuiteApiResolver::<WithDefaultPlatformMixin<Test>>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/base/utils/random-number-generator-unittest.cc".as_ptr(),
                374,
            ),
            SuiteApiResolver::<WithDefaultPlatformMixin<Test>>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/base/utils/random-number-generator-unittest.cc".as_ptr(),
                374,
            ),
            unique_ptr_7394::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<RandomNumberGeneratorIsolateTest_RandomBitCorrelations1_Test>,
                >(TestFactoryImpl::<
                    RandomNumberGeneratorIsolateTest_RandomBitCorrelations1_Test,
                >::internal_new_beacd());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RandomNumberGeneratorIsolateTest_RandomBitCorrelations1_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithDefaultPlatformMixin::<Test>::v8_dtor_f9578(this as *mut WithDefaultPlatformMixin<Test>);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RandomNumberGeneratorIsolateTest_RandomBitCorrelations2_Test {
    pub base: WithDefaultPlatformMixin<Test>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RandomNumberGeneratorIsolateTest_RandomBitCorrelations2_Test_vtable {
    pub destroy: unsafe fn(*mut RandomNumberGeneratorIsolateTest_RandomBitCorrelations2_Test),
    pub delete: unsafe fn(*mut RandomNumberGeneratorIsolateTest_RandomBitCorrelations2_Test),
    pub SetUp: unsafe fn(*mut RandomNumberGeneratorIsolateTest_RandomBitCorrelations2_Test),
    pub TearDown: unsafe fn(*mut RandomNumberGeneratorIsolateTest_RandomBitCorrelations2_Test),
    pub TestBody: unsafe fn(*mut RandomNumberGeneratorIsolateTest_RandomBitCorrelations2_Test),
    pub Setup: unsafe fn(
        *mut RandomNumberGeneratorIsolateTest_RandomBitCorrelations2_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RandomNumberGeneratorIsolateTest_RandomBitCorrelations2_Test_VTABLE: rt::Const<(
    rt::VTable<RandomNumberGeneratorIsolateTest_RandomBitCorrelations2_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RandomNumberGeneratorIsolateTest_RandomBitCorrelations2_Test_vtable {
        destroy: RandomNumberGeneratorIsolateTest_RandomBitCorrelations2_Test::dtor,
        delete: |p0| unsafe {
            RandomNumberGeneratorIsolateTest_RandomBitCorrelations2_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RandomNumberGeneratorIsolateTest_RandomBitCorrelations2_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RandomNumberGeneratorIsolateTest_RandomBitCorrelations2_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithDefaultPlatformMixin::<Test>::v8_ctor_5a2f3(this as *mut WithDefaultPlatformMixin<Test>);
        (*this).base.base.vptr =
            &raw const RandomNumberGeneratorIsolateTest_RandomBitCorrelations2_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) { RandomBitCorrelation(2); }
}

pub static RandomNumberGeneratorIsolateTest_RandomBitCorrelations2_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_RandomNumberGeneratorIsolateTest_RandomBitCorrelations2_Test_test_info_() {
    *RandomNumberGeneratorIsolateTest_RandomBitCorrelations2_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_0000);
        <basic_string<i8>>::ctor_0(t_1.p(), c"RandomNumberGeneratorIsolateTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RandomBitCorrelations2".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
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
            GetTypeId_TestWithPlatform(),
            SuiteApiResolver::<WithDefaultPlatformMixin<Test>>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/base/utils/random-number-generator-unittest.cc".as_ptr(),
                375,
            ),
            SuiteApiResolver::<WithDefaultPlatformMixin<Test>>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/base/utils/random-number-generator-unittest.cc".as_ptr(),
                375,
            ),
            unique_ptr_0000::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<RandomNumberGeneratorIsolateTest_RandomBitCorrelations2_Test>,
                >(TestFactoryImpl::<
                    RandomNumberGeneratorIsolateTest_RandomBitCorrelations2_Test,
                >::internal_new_3a5eb());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RandomNumberGeneratorIsolateTest_RandomBitCorrelations2_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithDefaultPlatformMixin::<Test>::v8_dtor_f9578(this as *mut WithDefaultPlatformMixin<Test>);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RandomNumberGeneratorIsolateTest_RandomBitCorrelations3_Test {
    pub base: WithDefaultPlatformMixin<Test>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RandomNumberGeneratorIsolateTest_RandomBitCorrelations3_Test_vtable {
    pub destroy: unsafe fn(*mut RandomNumberGeneratorIsolateTest_RandomBitCorrelations3_Test),
    pub delete: unsafe fn(*mut RandomNumberGeneratorIsolateTest_RandomBitCorrelations3_Test),
    pub SetUp: unsafe fn(*mut RandomNumberGeneratorIsolateTest_RandomBitCorrelations3_Test),
    pub TearDown: unsafe fn(*mut RandomNumberGeneratorIsolateTest_RandomBitCorrelations3_Test),
    pub TestBody: unsafe fn(*mut RandomNumberGeneratorIsolateTest_RandomBitCorrelations3_Test),
    pub Setup: unsafe fn(
        *mut RandomNumberGeneratorIsolateTest_RandomBitCorrelations3_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RandomNumberGeneratorIsolateTest_RandomBitCorrelations3_Test_VTABLE: rt::Const<(
    rt::VTable<RandomNumberGeneratorIsolateTest_RandomBitCorrelations3_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RandomNumberGeneratorIsolateTest_RandomBitCorrelations3_Test_vtable {
        destroy: RandomNumberGeneratorIsolateTest_RandomBitCorrelations3_Test::dtor,
        delete: |p0| unsafe {
            RandomNumberGeneratorIsolateTest_RandomBitCorrelations3_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RandomNumberGeneratorIsolateTest_RandomBitCorrelations3_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RandomNumberGeneratorIsolateTest_RandomBitCorrelations3_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithDefaultPlatformMixin::<Test>::v8_ctor_5a2f3(this as *mut WithDefaultPlatformMixin<Test>);
        (*this).base.base.vptr =
            &raw const RandomNumberGeneratorIsolateTest_RandomBitCorrelations3_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) { RandomBitCorrelation(3); }
}

pub static RandomNumberGeneratorIsolateTest_RandomBitCorrelations3_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_RandomNumberGeneratorIsolateTest_RandomBitCorrelations3_Test_test_info_() {
    *RandomNumberGeneratorIsolateTest_RandomBitCorrelations3_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_b365);
        <basic_string<i8>>::ctor_0(t_1.p(), c"RandomNumberGeneratorIsolateTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RandomBitCorrelations3".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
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
            GetTypeId_TestWithPlatform(),
            SuiteApiResolver::<WithDefaultPlatformMixin<Test>>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/base/utils/random-number-generator-unittest.cc".as_ptr(),
                376,
            ),
            SuiteApiResolver::<WithDefaultPlatformMixin<Test>>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/base/utils/random-number-generator-unittest.cc".as_ptr(),
                376,
            ),
            unique_ptr_b365::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<RandomNumberGeneratorIsolateTest_RandomBitCorrelations3_Test>,
                >(TestFactoryImpl::<
                    RandomNumberGeneratorIsolateTest_RandomBitCorrelations3_Test,
                >::internal_new_02557());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RandomNumberGeneratorIsolateTest_RandomBitCorrelations3_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithDefaultPlatformMixin::<Test>::v8_dtor_f9578(this as *mut WithDefaultPlatformMixin<Test>);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RandomNumberGeneratorIsolateTest_RandomBitCorrelations4_Test {
    pub base: WithDefaultPlatformMixin<Test>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RandomNumberGeneratorIsolateTest_RandomBitCorrelations4_Test_vtable {
    pub destroy: unsafe fn(*mut RandomNumberGeneratorIsolateTest_RandomBitCorrelations4_Test),
    pub delete: unsafe fn(*mut RandomNumberGeneratorIsolateTest_RandomBitCorrelations4_Test),
    pub SetUp: unsafe fn(*mut RandomNumberGeneratorIsolateTest_RandomBitCorrelations4_Test),
    pub TearDown: unsafe fn(*mut RandomNumberGeneratorIsolateTest_RandomBitCorrelations4_Test),
    pub TestBody: unsafe fn(*mut RandomNumberGeneratorIsolateTest_RandomBitCorrelations4_Test),
    pub Setup: unsafe fn(
        *mut RandomNumberGeneratorIsolateTest_RandomBitCorrelations4_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RandomNumberGeneratorIsolateTest_RandomBitCorrelations4_Test_VTABLE: rt::Const<(
    rt::VTable<RandomNumberGeneratorIsolateTest_RandomBitCorrelations4_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RandomNumberGeneratorIsolateTest_RandomBitCorrelations4_Test_vtable {
        destroy: RandomNumberGeneratorIsolateTest_RandomBitCorrelations4_Test::dtor,
        delete: |p0| unsafe {
            RandomNumberGeneratorIsolateTest_RandomBitCorrelations4_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RandomNumberGeneratorIsolateTest_RandomBitCorrelations4_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RandomNumberGeneratorIsolateTest_RandomBitCorrelations4_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithDefaultPlatformMixin::<Test>::v8_ctor_5a2f3(this as *mut WithDefaultPlatformMixin<Test>);
        (*this).base.base.vptr =
            &raw const RandomNumberGeneratorIsolateTest_RandomBitCorrelations4_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) { RandomBitCorrelation(4); }
}

pub static RandomNumberGeneratorIsolateTest_RandomBitCorrelations4_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_RandomNumberGeneratorIsolateTest_RandomBitCorrelations4_Test_test_info_() {
    *RandomNumberGeneratorIsolateTest_RandomBitCorrelations4_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, __Cr_unique_ptr_9435_a9435);
        <basic_string<i8>>::ctor_0(t_1.p(), c"RandomNumberGeneratorIsolateTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RandomBitCorrelations4".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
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
            GetTypeId_TestWithPlatform(),
            SuiteApiResolver::<WithDefaultPlatformMixin<Test>>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/base/utils/random-number-generator-unittest.cc".as_ptr(),
                377,
            ),
            SuiteApiResolver::<WithDefaultPlatformMixin<Test>>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/base/utils/random-number-generator-unittest.cc".as_ptr(),
                377,
            ),
            __Cr_unique_ptr_9435_a9435::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<RandomNumberGeneratorIsolateTest_RandomBitCorrelations4_Test>,
                >(TestFactoryImpl::<
                    RandomNumberGeneratorIsolateTest_RandomBitCorrelations4_Test,
                >::internal_new_5da4c());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RandomNumberGeneratorIsolateTest_RandomBitCorrelations4_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithDefaultPlatformMixin::<Test>::v8_dtor_f9578(this as *mut WithDefaultPlatformMixin<Test>);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RandomNumberGeneratorIsolateTest_RandomBitCorrelations5_Test {
    pub base: WithDefaultPlatformMixin<Test>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RandomNumberGeneratorIsolateTest_RandomBitCorrelations5_Test_vtable {
    pub destroy: unsafe fn(*mut RandomNumberGeneratorIsolateTest_RandomBitCorrelations5_Test),
    pub delete: unsafe fn(*mut RandomNumberGeneratorIsolateTest_RandomBitCorrelations5_Test),
    pub SetUp: unsafe fn(*mut RandomNumberGeneratorIsolateTest_RandomBitCorrelations5_Test),
    pub TearDown: unsafe fn(*mut RandomNumberGeneratorIsolateTest_RandomBitCorrelations5_Test),
    pub TestBody: unsafe fn(*mut RandomNumberGeneratorIsolateTest_RandomBitCorrelations5_Test),
    pub Setup: unsafe fn(
        *mut RandomNumberGeneratorIsolateTest_RandomBitCorrelations5_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RandomNumberGeneratorIsolateTest_RandomBitCorrelations5_Test_VTABLE: rt::Const<(
    rt::VTable<RandomNumberGeneratorIsolateTest_RandomBitCorrelations5_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RandomNumberGeneratorIsolateTest_RandomBitCorrelations5_Test_vtable {
        destroy: RandomNumberGeneratorIsolateTest_RandomBitCorrelations5_Test::dtor,
        delete: |p0| unsafe {
            RandomNumberGeneratorIsolateTest_RandomBitCorrelations5_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RandomNumberGeneratorIsolateTest_RandomBitCorrelations5_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RandomNumberGeneratorIsolateTest_RandomBitCorrelations5_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithDefaultPlatformMixin::<Test>::v8_ctor_5a2f3(this as *mut WithDefaultPlatformMixin<Test>);
        (*this).base.base.vptr =
            &raw const RandomNumberGeneratorIsolateTest_RandomBitCorrelations5_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) { RandomBitCorrelation(5); }
}

pub static RandomNumberGeneratorIsolateTest_RandomBitCorrelations5_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_RandomNumberGeneratorIsolateTest_RandomBitCorrelations5_Test_test_info_() {
    *RandomNumberGeneratorIsolateTest_RandomBitCorrelations5_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_570b);
        <basic_string<i8>>::ctor_0(t_1.p(), c"RandomNumberGeneratorIsolateTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RandomBitCorrelations5".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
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
            GetTypeId_TestWithPlatform(),
            SuiteApiResolver::<WithDefaultPlatformMixin<Test>>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/base/utils/random-number-generator-unittest.cc".as_ptr(),
                378,
            ),
            SuiteApiResolver::<WithDefaultPlatformMixin<Test>>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/base/utils/random-number-generator-unittest.cc".as_ptr(),
                378,
            ),
            unique_ptr_570b::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<RandomNumberGeneratorIsolateTest_RandomBitCorrelations5_Test>,
                >(TestFactoryImpl::<
                    RandomNumberGeneratorIsolateTest_RandomBitCorrelations5_Test,
                >::internal_new_9457a());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RandomNumberGeneratorIsolateTest_RandomBitCorrelations5_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithDefaultPlatformMixin::<Test>::v8_dtor_f9578(this as *mut WithDefaultPlatformMixin<Test>);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RandomNumberGeneratorIsolateTest_RandomBitCorrelations6_Test {
    pub base: WithDefaultPlatformMixin<Test>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RandomNumberGeneratorIsolateTest_RandomBitCorrelations6_Test_vtable {
    pub destroy: unsafe fn(*mut RandomNumberGeneratorIsolateTest_RandomBitCorrelations6_Test),
    pub delete: unsafe fn(*mut RandomNumberGeneratorIsolateTest_RandomBitCorrelations6_Test),
    pub SetUp: unsafe fn(*mut RandomNumberGeneratorIsolateTest_RandomBitCorrelations6_Test),
    pub TearDown: unsafe fn(*mut RandomNumberGeneratorIsolateTest_RandomBitCorrelations6_Test),
    pub TestBody: unsafe fn(*mut RandomNumberGeneratorIsolateTest_RandomBitCorrelations6_Test),
    pub Setup: unsafe fn(
        *mut RandomNumberGeneratorIsolateTest_RandomBitCorrelations6_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RandomNumberGeneratorIsolateTest_RandomBitCorrelations6_Test_VTABLE: rt::Const<(
    rt::VTable<RandomNumberGeneratorIsolateTest_RandomBitCorrelations6_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RandomNumberGeneratorIsolateTest_RandomBitCorrelations6_Test_vtable {
        destroy: RandomNumberGeneratorIsolateTest_RandomBitCorrelations6_Test::dtor,
        delete: |p0| unsafe {
            RandomNumberGeneratorIsolateTest_RandomBitCorrelations6_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RandomNumberGeneratorIsolateTest_RandomBitCorrelations6_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RandomNumberGeneratorIsolateTest_RandomBitCorrelations6_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithDefaultPlatformMixin::<Test>::v8_ctor_5a2f3(this as *mut WithDefaultPlatformMixin<Test>);
        (*this).base.base.vptr =
            &raw const RandomNumberGeneratorIsolateTest_RandomBitCorrelations6_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) { RandomBitCorrelation(6); }
}

pub static RandomNumberGeneratorIsolateTest_RandomBitCorrelations6_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_RandomNumberGeneratorIsolateTest_RandomBitCorrelations6_Test_test_info_() {
    *RandomNumberGeneratorIsolateTest_RandomBitCorrelations6_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_1d4c);
        <basic_string<i8>>::ctor_0(t_1.p(), c"RandomNumberGeneratorIsolateTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RandomBitCorrelations6".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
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
            GetTypeId_TestWithPlatform(),
            SuiteApiResolver::<WithDefaultPlatformMixin<Test>>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/base/utils/random-number-generator-unittest.cc".as_ptr(),
                379,
            ),
            SuiteApiResolver::<WithDefaultPlatformMixin<Test>>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/base/utils/random-number-generator-unittest.cc".as_ptr(),
                379,
            ),
            unique_ptr_1d4c::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<RandomNumberGeneratorIsolateTest_RandomBitCorrelations6_Test>,
                >(TestFactoryImpl::<
                    RandomNumberGeneratorIsolateTest_RandomBitCorrelations6_Test,
                >::internal_new_84674());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RandomNumberGeneratorIsolateTest_RandomBitCorrelations6_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithDefaultPlatformMixin::<Test>::v8_dtor_f9578(this as *mut WithDefaultPlatformMixin<Test>);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RandomNumberGeneratorIsolateTest_RandomBitCorrelations7_Test {
    pub base: WithDefaultPlatformMixin<Test>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RandomNumberGeneratorIsolateTest_RandomBitCorrelations7_Test_vtable {
    pub destroy: unsafe fn(*mut RandomNumberGeneratorIsolateTest_RandomBitCorrelations7_Test),
    pub delete: unsafe fn(*mut RandomNumberGeneratorIsolateTest_RandomBitCorrelations7_Test),
    pub SetUp: unsafe fn(*mut RandomNumberGeneratorIsolateTest_RandomBitCorrelations7_Test),
    pub TearDown: unsafe fn(*mut RandomNumberGeneratorIsolateTest_RandomBitCorrelations7_Test),
    pub TestBody: unsafe fn(*mut RandomNumberGeneratorIsolateTest_RandomBitCorrelations7_Test),
    pub Setup: unsafe fn(
        *mut RandomNumberGeneratorIsolateTest_RandomBitCorrelations7_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RandomNumberGeneratorIsolateTest_RandomBitCorrelations7_Test_VTABLE: rt::Const<(
    rt::VTable<RandomNumberGeneratorIsolateTest_RandomBitCorrelations7_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RandomNumberGeneratorIsolateTest_RandomBitCorrelations7_Test_vtable {
        destroy: RandomNumberGeneratorIsolateTest_RandomBitCorrelations7_Test::dtor,
        delete: |p0| unsafe {
            RandomNumberGeneratorIsolateTest_RandomBitCorrelations7_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RandomNumberGeneratorIsolateTest_RandomBitCorrelations7_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RandomNumberGeneratorIsolateTest_RandomBitCorrelations7_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithDefaultPlatformMixin::<Test>::v8_ctor_5a2f3(this as *mut WithDefaultPlatformMixin<Test>);
        (*this).base.base.vptr =
            &raw const RandomNumberGeneratorIsolateTest_RandomBitCorrelations7_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) { RandomBitCorrelation(7); }
}

pub static RandomNumberGeneratorIsolateTest_RandomBitCorrelations7_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_RandomNumberGeneratorIsolateTest_RandomBitCorrelations7_Test_test_info_() {
    *RandomNumberGeneratorIsolateTest_RandomBitCorrelations7_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, __Cr_unique_ptr_d5e6_fd5e6);
        <basic_string<i8>>::ctor_0(t_1.p(), c"RandomNumberGeneratorIsolateTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RandomBitCorrelations7".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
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
            GetTypeId_TestWithPlatform(),
            SuiteApiResolver::<WithDefaultPlatformMixin<Test>>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/base/utils/random-number-generator-unittest.cc".as_ptr(),
                380,
            ),
            SuiteApiResolver::<WithDefaultPlatformMixin<Test>>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/base/utils/random-number-generator-unittest.cc".as_ptr(),
                380,
            ),
            __Cr_unique_ptr_d5e6_fd5e6::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<RandomNumberGeneratorIsolateTest_RandomBitCorrelations7_Test>,
                >(TestFactoryImpl::<
                    RandomNumberGeneratorIsolateTest_RandomBitCorrelations7_Test,
                >::internal_new_17de1());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RandomNumberGeneratorIsolateTest_RandomBitCorrelations7_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithDefaultPlatformMixin::<Test>::v8_dtor_f9578(this as *mut WithDefaultPlatformMixin<Test>);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RandomNumberGeneratorIsolateTest_RandomBitCorrelations8_Test {
    pub base: WithDefaultPlatformMixin<Test>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RandomNumberGeneratorIsolateTest_RandomBitCorrelations8_Test_vtable {
    pub destroy: unsafe fn(*mut RandomNumberGeneratorIsolateTest_RandomBitCorrelations8_Test),
    pub delete: unsafe fn(*mut RandomNumberGeneratorIsolateTest_RandomBitCorrelations8_Test),
    pub SetUp: unsafe fn(*mut RandomNumberGeneratorIsolateTest_RandomBitCorrelations8_Test),
    pub TearDown: unsafe fn(*mut RandomNumberGeneratorIsolateTest_RandomBitCorrelations8_Test),
    pub TestBody: unsafe fn(*mut RandomNumberGeneratorIsolateTest_RandomBitCorrelations8_Test),
    pub Setup: unsafe fn(
        *mut RandomNumberGeneratorIsolateTest_RandomBitCorrelations8_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RandomNumberGeneratorIsolateTest_RandomBitCorrelations8_Test_VTABLE: rt::Const<(
    rt::VTable<RandomNumberGeneratorIsolateTest_RandomBitCorrelations8_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RandomNumberGeneratorIsolateTest_RandomBitCorrelations8_Test_vtable {
        destroy: RandomNumberGeneratorIsolateTest_RandomBitCorrelations8_Test::dtor,
        delete: |p0| unsafe {
            RandomNumberGeneratorIsolateTest_RandomBitCorrelations8_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RandomNumberGeneratorIsolateTest_RandomBitCorrelations8_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RandomNumberGeneratorIsolateTest_RandomBitCorrelations8_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithDefaultPlatformMixin::<Test>::v8_ctor_5a2f3(this as *mut WithDefaultPlatformMixin<Test>);
        (*this).base.base.vptr =
            &raw const RandomNumberGeneratorIsolateTest_RandomBitCorrelations8_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) { RandomBitCorrelation(8); }
}

pub static RandomNumberGeneratorIsolateTest_RandomBitCorrelations8_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_RandomNumberGeneratorIsolateTest_RandomBitCorrelations8_Test_test_info_() {
    *RandomNumberGeneratorIsolateTest_RandomBitCorrelations8_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_c73b);
        <basic_string<i8>>::ctor_0(t_1.p(), c"RandomNumberGeneratorIsolateTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RandomBitCorrelations8".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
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
            GetTypeId_TestWithPlatform(),
            SuiteApiResolver::<WithDefaultPlatformMixin<Test>>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/base/utils/random-number-generator-unittest.cc".as_ptr(),
                381,
            ),
            SuiteApiResolver::<WithDefaultPlatformMixin<Test>>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/base/utils/random-number-generator-unittest.cc".as_ptr(),
                381,
            ),
            unique_ptr_c73b::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<RandomNumberGeneratorIsolateTest_RandomBitCorrelations8_Test>,
                >(TestFactoryImpl::<
                    RandomNumberGeneratorIsolateTest_RandomBitCorrelations8_Test,
                >::internal_new_076b1());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RandomNumberGeneratorIsolateTest_RandomBitCorrelations8_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithDefaultPlatformMixin::<Test>::v8_dtor_f9578(this as *mut WithDefaultPlatformMixin<Test>);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RandomNumberGeneratorIsolateTest_RandomBitCorrelations9_Test {
    pub base: WithDefaultPlatformMixin<Test>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RandomNumberGeneratorIsolateTest_RandomBitCorrelations9_Test_vtable {
    pub destroy: unsafe fn(*mut RandomNumberGeneratorIsolateTest_RandomBitCorrelations9_Test),
    pub delete: unsafe fn(*mut RandomNumberGeneratorIsolateTest_RandomBitCorrelations9_Test),
    pub SetUp: unsafe fn(*mut RandomNumberGeneratorIsolateTest_RandomBitCorrelations9_Test),
    pub TearDown: unsafe fn(*mut RandomNumberGeneratorIsolateTest_RandomBitCorrelations9_Test),
    pub TestBody: unsafe fn(*mut RandomNumberGeneratorIsolateTest_RandomBitCorrelations9_Test),
    pub Setup: unsafe fn(
        *mut RandomNumberGeneratorIsolateTest_RandomBitCorrelations9_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RandomNumberGeneratorIsolateTest_RandomBitCorrelations9_Test_VTABLE: rt::Const<(
    rt::VTable<RandomNumberGeneratorIsolateTest_RandomBitCorrelations9_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RandomNumberGeneratorIsolateTest_RandomBitCorrelations9_Test_vtable {
        destroy: RandomNumberGeneratorIsolateTest_RandomBitCorrelations9_Test::dtor,
        delete: |p0| unsafe {
            RandomNumberGeneratorIsolateTest_RandomBitCorrelations9_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RandomNumberGeneratorIsolateTest_RandomBitCorrelations9_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RandomNumberGeneratorIsolateTest_RandomBitCorrelations9_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithDefaultPlatformMixin::<Test>::v8_ctor_5a2f3(this as *mut WithDefaultPlatformMixin<Test>);
        (*this).base.base.vptr =
            &raw const RandomNumberGeneratorIsolateTest_RandomBitCorrelations9_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) { RandomBitCorrelation(9); }
}

pub static RandomNumberGeneratorIsolateTest_RandomBitCorrelations9_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_RandomNumberGeneratorIsolateTest_RandomBitCorrelations9_Test_test_info_() {
    *RandomNumberGeneratorIsolateTest_RandomBitCorrelations9_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_ab7e);
        <basic_string<i8>>::ctor_0(t_1.p(), c"RandomNumberGeneratorIsolateTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RandomBitCorrelations9".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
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
            GetTypeId_TestWithPlatform(),
            SuiteApiResolver::<WithDefaultPlatformMixin<Test>>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/base/utils/random-number-generator-unittest.cc".as_ptr(),
                382,
            ),
            SuiteApiResolver::<WithDefaultPlatformMixin<Test>>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/base/utils/random-number-generator-unittest.cc".as_ptr(),
                382,
            ),
            unique_ptr_ab7e::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<RandomNumberGeneratorIsolateTest_RandomBitCorrelations9_Test>,
                >(TestFactoryImpl::<
                    RandomNumberGeneratorIsolateTest_RandomBitCorrelations9_Test,
                >::internal_new_537ce());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RandomNumberGeneratorIsolateTest_RandomBitCorrelations9_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithDefaultPlatformMixin::<Test>::v8_dtor_f9578(this as *mut WithDefaultPlatformMixin<Test>);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RandomNumberGeneratorIsolateTest_RandomBitCorrelations10_Test {
    pub base: WithDefaultPlatformMixin<Test>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RandomNumberGeneratorIsolateTest_RandomBitCorrelations10_Test_vtable {
    pub destroy: unsafe fn(*mut RandomNumberGeneratorIsolateTest_RandomBitCorrelations10_Test),
    pub delete: unsafe fn(*mut RandomNumberGeneratorIsolateTest_RandomBitCorrelations10_Test),
    pub SetUp: unsafe fn(*mut RandomNumberGeneratorIsolateTest_RandomBitCorrelations10_Test),
    pub TearDown: unsafe fn(*mut RandomNumberGeneratorIsolateTest_RandomBitCorrelations10_Test),
    pub TestBody: unsafe fn(*mut RandomNumberGeneratorIsolateTest_RandomBitCorrelations10_Test),
    pub Setup: unsafe fn(
        *mut RandomNumberGeneratorIsolateTest_RandomBitCorrelations10_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RandomNumberGeneratorIsolateTest_RandomBitCorrelations10_Test_VTABLE: rt::Const<(
    rt::VTable<RandomNumberGeneratorIsolateTest_RandomBitCorrelations10_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RandomNumberGeneratorIsolateTest_RandomBitCorrelations10_Test_vtable {
        destroy: RandomNumberGeneratorIsolateTest_RandomBitCorrelations10_Test::dtor,
        delete: |p0| unsafe {
            RandomNumberGeneratorIsolateTest_RandomBitCorrelations10_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RandomNumberGeneratorIsolateTest_RandomBitCorrelations10_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RandomNumberGeneratorIsolateTest_RandomBitCorrelations10_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithDefaultPlatformMixin::<Test>::v8_ctor_5a2f3(this as *mut WithDefaultPlatformMixin<Test>);
        (*this).base.base.vptr =
            &raw const RandomNumberGeneratorIsolateTest_RandomBitCorrelations10_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) { RandomBitCorrelation(10); }
}

pub static RandomNumberGeneratorIsolateTest_RandomBitCorrelations10_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_RandomNumberGeneratorIsolateTest_RandomBitCorrelations10_Test_test_info_() {
    *RandomNumberGeneratorIsolateTest_RandomBitCorrelations10_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_c382);
        <basic_string<i8>>::ctor_0(t_1.p(), c"RandomNumberGeneratorIsolateTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RandomBitCorrelations10".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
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
            GetTypeId_TestWithPlatform(),
            SuiteApiResolver::<WithDefaultPlatformMixin<Test>>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/base/utils/random-number-generator-unittest.cc".as_ptr(),
                383,
            ),
            SuiteApiResolver::<WithDefaultPlatformMixin<Test>>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/base/utils/random-number-generator-unittest.cc".as_ptr(),
                383,
            ),
            unique_ptr_c382::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<RandomNumberGeneratorIsolateTest_RandomBitCorrelations10_Test>,
                >(TestFactoryImpl::<
                    RandomNumberGeneratorIsolateTest_RandomBitCorrelations10_Test,
                >::internal_new_c4677());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RandomNumberGeneratorIsolateTest_RandomBitCorrelations10_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithDefaultPlatformMixin::<Test>::v8_dtor_f9578(this as *mut WithDefaultPlatformMixin<Test>);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RandomNumberGeneratorIsolateTest_RandomBitCorrelations11_Test {
    pub base: WithDefaultPlatformMixin<Test>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RandomNumberGeneratorIsolateTest_RandomBitCorrelations11_Test_vtable {
    pub destroy: unsafe fn(*mut RandomNumberGeneratorIsolateTest_RandomBitCorrelations11_Test),
    pub delete: unsafe fn(*mut RandomNumberGeneratorIsolateTest_RandomBitCorrelations11_Test),
    pub SetUp: unsafe fn(*mut RandomNumberGeneratorIsolateTest_RandomBitCorrelations11_Test),
    pub TearDown: unsafe fn(*mut RandomNumberGeneratorIsolateTest_RandomBitCorrelations11_Test),
    pub TestBody: unsafe fn(*mut RandomNumberGeneratorIsolateTest_RandomBitCorrelations11_Test),
    pub Setup: unsafe fn(
        *mut RandomNumberGeneratorIsolateTest_RandomBitCorrelations11_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RandomNumberGeneratorIsolateTest_RandomBitCorrelations11_Test_VTABLE: rt::Const<(
    rt::VTable<RandomNumberGeneratorIsolateTest_RandomBitCorrelations11_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RandomNumberGeneratorIsolateTest_RandomBitCorrelations11_Test_vtable {
        destroy: RandomNumberGeneratorIsolateTest_RandomBitCorrelations11_Test::dtor,
        delete: |p0| unsafe {
            RandomNumberGeneratorIsolateTest_RandomBitCorrelations11_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RandomNumberGeneratorIsolateTest_RandomBitCorrelations11_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RandomNumberGeneratorIsolateTest_RandomBitCorrelations11_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithDefaultPlatformMixin::<Test>::v8_ctor_5a2f3(this as *mut WithDefaultPlatformMixin<Test>);
        (*this).base.base.vptr =
            &raw const RandomNumberGeneratorIsolateTest_RandomBitCorrelations11_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) { RandomBitCorrelation(11); }
}

pub static RandomNumberGeneratorIsolateTest_RandomBitCorrelations11_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_RandomNumberGeneratorIsolateTest_RandomBitCorrelations11_Test_test_info_() {
    *RandomNumberGeneratorIsolateTest_RandomBitCorrelations11_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, __Cr_unique_ptr_eb87_0eb87);
        <basic_string<i8>>::ctor_0(t_1.p(), c"RandomNumberGeneratorIsolateTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RandomBitCorrelations11".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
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
            GetTypeId_TestWithPlatform(),
            SuiteApiResolver::<WithDefaultPlatformMixin<Test>>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/base/utils/random-number-generator-unittest.cc".as_ptr(),
                384,
            ),
            SuiteApiResolver::<WithDefaultPlatformMixin<Test>>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/base/utils/random-number-generator-unittest.cc".as_ptr(),
                384,
            ),
            __Cr_unique_ptr_eb87_0eb87::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<RandomNumberGeneratorIsolateTest_RandomBitCorrelations11_Test>,
                >(TestFactoryImpl::<
                    RandomNumberGeneratorIsolateTest_RandomBitCorrelations11_Test,
                >::internal_new_b4195());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RandomNumberGeneratorIsolateTest_RandomBitCorrelations11_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithDefaultPlatformMixin::<Test>::v8_dtor_f9578(this as *mut WithDefaultPlatformMixin<Test>);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RandomNumberGeneratorIsolateTest_RandomBitCorrelations12_Test {
    pub base: WithDefaultPlatformMixin<Test>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RandomNumberGeneratorIsolateTest_RandomBitCorrelations12_Test_vtable {
    pub destroy: unsafe fn(*mut RandomNumberGeneratorIsolateTest_RandomBitCorrelations12_Test),
    pub delete: unsafe fn(*mut RandomNumberGeneratorIsolateTest_RandomBitCorrelations12_Test),
    pub SetUp: unsafe fn(*mut RandomNumberGeneratorIsolateTest_RandomBitCorrelations12_Test),
    pub TearDown: unsafe fn(*mut RandomNumberGeneratorIsolateTest_RandomBitCorrelations12_Test),
    pub TestBody: unsafe fn(*mut RandomNumberGeneratorIsolateTest_RandomBitCorrelations12_Test),
    pub Setup: unsafe fn(
        *mut RandomNumberGeneratorIsolateTest_RandomBitCorrelations12_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RandomNumberGeneratorIsolateTest_RandomBitCorrelations12_Test_VTABLE: rt::Const<(
    rt::VTable<RandomNumberGeneratorIsolateTest_RandomBitCorrelations12_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RandomNumberGeneratorIsolateTest_RandomBitCorrelations12_Test_vtable {
        destroy: RandomNumberGeneratorIsolateTest_RandomBitCorrelations12_Test::dtor,
        delete: |p0| unsafe {
            RandomNumberGeneratorIsolateTest_RandomBitCorrelations12_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RandomNumberGeneratorIsolateTest_RandomBitCorrelations12_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RandomNumberGeneratorIsolateTest_RandomBitCorrelations12_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithDefaultPlatformMixin::<Test>::v8_ctor_5a2f3(this as *mut WithDefaultPlatformMixin<Test>);
        (*this).base.base.vptr =
            &raw const RandomNumberGeneratorIsolateTest_RandomBitCorrelations12_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) { RandomBitCorrelation(12); }
}

pub static RandomNumberGeneratorIsolateTest_RandomBitCorrelations12_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_RandomNumberGeneratorIsolateTest_RandomBitCorrelations12_Test_test_info_() {
    *RandomNumberGeneratorIsolateTest_RandomBitCorrelations12_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_d35b);
        <basic_string<i8>>::ctor_0(t_1.p(), c"RandomNumberGeneratorIsolateTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RandomBitCorrelations12".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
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
            GetTypeId_TestWithPlatform(),
            SuiteApiResolver::<WithDefaultPlatformMixin<Test>>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/base/utils/random-number-generator-unittest.cc".as_ptr(),
                385,
            ),
            SuiteApiResolver::<WithDefaultPlatformMixin<Test>>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/base/utils/random-number-generator-unittest.cc".as_ptr(),
                385,
            ),
            unique_ptr_d35b::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<RandomNumberGeneratorIsolateTest_RandomBitCorrelations12_Test>,
                >(TestFactoryImpl::<
                    RandomNumberGeneratorIsolateTest_RandomBitCorrelations12_Test,
                >::internal_new_20df5());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RandomNumberGeneratorIsolateTest_RandomBitCorrelations12_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithDefaultPlatformMixin::<Test>::v8_dtor_f9578(this as *mut WithDefaultPlatformMixin<Test>);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RandomNumberGeneratorIsolateTest_RandomBitCorrelations13_Test {
    pub base: WithDefaultPlatformMixin<Test>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RandomNumberGeneratorIsolateTest_RandomBitCorrelations13_Test_vtable {
    pub destroy: unsafe fn(*mut RandomNumberGeneratorIsolateTest_RandomBitCorrelations13_Test),
    pub delete: unsafe fn(*mut RandomNumberGeneratorIsolateTest_RandomBitCorrelations13_Test),
    pub SetUp: unsafe fn(*mut RandomNumberGeneratorIsolateTest_RandomBitCorrelations13_Test),
    pub TearDown: unsafe fn(*mut RandomNumberGeneratorIsolateTest_RandomBitCorrelations13_Test),
    pub TestBody: unsafe fn(*mut RandomNumberGeneratorIsolateTest_RandomBitCorrelations13_Test),
    pub Setup: unsafe fn(
        *mut RandomNumberGeneratorIsolateTest_RandomBitCorrelations13_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RandomNumberGeneratorIsolateTest_RandomBitCorrelations13_Test_VTABLE: rt::Const<(
    rt::VTable<RandomNumberGeneratorIsolateTest_RandomBitCorrelations13_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RandomNumberGeneratorIsolateTest_RandomBitCorrelations13_Test_vtable {
        destroy: RandomNumberGeneratorIsolateTest_RandomBitCorrelations13_Test::dtor,
        delete: |p0| unsafe {
            RandomNumberGeneratorIsolateTest_RandomBitCorrelations13_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RandomNumberGeneratorIsolateTest_RandomBitCorrelations13_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RandomNumberGeneratorIsolateTest_RandomBitCorrelations13_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithDefaultPlatformMixin::<Test>::v8_ctor_5a2f3(this as *mut WithDefaultPlatformMixin<Test>);
        (*this).base.base.vptr =
            &raw const RandomNumberGeneratorIsolateTest_RandomBitCorrelations13_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) { RandomBitCorrelation(13); }
}

pub static RandomNumberGeneratorIsolateTest_RandomBitCorrelations13_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_RandomNumberGeneratorIsolateTest_RandomBitCorrelations13_Test_test_info_() {
    *RandomNumberGeneratorIsolateTest_RandomBitCorrelations13_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_8687);
        <basic_string<i8>>::ctor_0(t_1.p(), c"RandomNumberGeneratorIsolateTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RandomBitCorrelations13".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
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
            GetTypeId_TestWithPlatform(),
            SuiteApiResolver::<WithDefaultPlatformMixin<Test>>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/base/utils/random-number-generator-unittest.cc".as_ptr(),
                386,
            ),
            SuiteApiResolver::<WithDefaultPlatformMixin<Test>>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/base/utils/random-number-generator-unittest.cc".as_ptr(),
                386,
            ),
            unique_ptr_8687::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<RandomNumberGeneratorIsolateTest_RandomBitCorrelations13_Test>,
                >(TestFactoryImpl::<
                    RandomNumberGeneratorIsolateTest_RandomBitCorrelations13_Test,
                >::internal_new_ed8f0());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RandomNumberGeneratorIsolateTest_RandomBitCorrelations13_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithDefaultPlatformMixin::<Test>::v8_dtor_f9578(this as *mut WithDefaultPlatformMixin<Test>);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RandomNumberGeneratorIsolateTest_RandomBitCorrelations14_Test {
    pub base: WithDefaultPlatformMixin<Test>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RandomNumberGeneratorIsolateTest_RandomBitCorrelations14_Test_vtable {
    pub destroy: unsafe fn(*mut RandomNumberGeneratorIsolateTest_RandomBitCorrelations14_Test),
    pub delete: unsafe fn(*mut RandomNumberGeneratorIsolateTest_RandomBitCorrelations14_Test),
    pub SetUp: unsafe fn(*mut RandomNumberGeneratorIsolateTest_RandomBitCorrelations14_Test),
    pub TearDown: unsafe fn(*mut RandomNumberGeneratorIsolateTest_RandomBitCorrelations14_Test),
    pub TestBody: unsafe fn(*mut RandomNumberGeneratorIsolateTest_RandomBitCorrelations14_Test),
    pub Setup: unsafe fn(
        *mut RandomNumberGeneratorIsolateTest_RandomBitCorrelations14_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RandomNumberGeneratorIsolateTest_RandomBitCorrelations14_Test_VTABLE: rt::Const<(
    rt::VTable<RandomNumberGeneratorIsolateTest_RandomBitCorrelations14_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RandomNumberGeneratorIsolateTest_RandomBitCorrelations14_Test_vtable {
        destroy: RandomNumberGeneratorIsolateTest_RandomBitCorrelations14_Test::dtor,
        delete: |p0| unsafe {
            RandomNumberGeneratorIsolateTest_RandomBitCorrelations14_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RandomNumberGeneratorIsolateTest_RandomBitCorrelations14_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RandomNumberGeneratorIsolateTest_RandomBitCorrelations14_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithDefaultPlatformMixin::<Test>::v8_ctor_5a2f3(this as *mut WithDefaultPlatformMixin<Test>);
        (*this).base.base.vptr =
            &raw const RandomNumberGeneratorIsolateTest_RandomBitCorrelations14_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) { RandomBitCorrelation(14); }
}

pub static RandomNumberGeneratorIsolateTest_RandomBitCorrelations14_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_RandomNumberGeneratorIsolateTest_RandomBitCorrelations14_Test_test_info_() {
    *RandomNumberGeneratorIsolateTest_RandomBitCorrelations14_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_4507);
        <basic_string<i8>>::ctor_0(t_1.p(), c"RandomNumberGeneratorIsolateTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RandomBitCorrelations14".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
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
            GetTypeId_TestWithPlatform(),
            SuiteApiResolver::<WithDefaultPlatformMixin<Test>>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/base/utils/random-number-generator-unittest.cc".as_ptr(),
                387,
            ),
            SuiteApiResolver::<WithDefaultPlatformMixin<Test>>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/base/utils/random-number-generator-unittest.cc".as_ptr(),
                387,
            ),
            unique_ptr_4507::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<RandomNumberGeneratorIsolateTest_RandomBitCorrelations14_Test>,
                >(TestFactoryImpl::<
                    RandomNumberGeneratorIsolateTest_RandomBitCorrelations14_Test,
                >::internal_new_602c5());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RandomNumberGeneratorIsolateTest_RandomBitCorrelations14_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithDefaultPlatformMixin::<Test>::v8_dtor_f9578(this as *mut WithDefaultPlatformMixin<Test>);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RandomNumberGeneratorIsolateTest_RandomBitCorrelations15_Test {
    pub base: WithDefaultPlatformMixin<Test>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RandomNumberGeneratorIsolateTest_RandomBitCorrelations15_Test_vtable {
    pub destroy: unsafe fn(*mut RandomNumberGeneratorIsolateTest_RandomBitCorrelations15_Test),
    pub delete: unsafe fn(*mut RandomNumberGeneratorIsolateTest_RandomBitCorrelations15_Test),
    pub SetUp: unsafe fn(*mut RandomNumberGeneratorIsolateTest_RandomBitCorrelations15_Test),
    pub TearDown: unsafe fn(*mut RandomNumberGeneratorIsolateTest_RandomBitCorrelations15_Test),
    pub TestBody: unsafe fn(*mut RandomNumberGeneratorIsolateTest_RandomBitCorrelations15_Test),
    pub Setup: unsafe fn(
        *mut RandomNumberGeneratorIsolateTest_RandomBitCorrelations15_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RandomNumberGeneratorIsolateTest_RandomBitCorrelations15_Test_VTABLE: rt::Const<(
    rt::VTable<RandomNumberGeneratorIsolateTest_RandomBitCorrelations15_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RandomNumberGeneratorIsolateTest_RandomBitCorrelations15_Test_vtable {
        destroy: RandomNumberGeneratorIsolateTest_RandomBitCorrelations15_Test::dtor,
        delete: |p0| unsafe {
            RandomNumberGeneratorIsolateTest_RandomBitCorrelations15_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RandomNumberGeneratorIsolateTest_RandomBitCorrelations15_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RandomNumberGeneratorIsolateTest_RandomBitCorrelations15_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithDefaultPlatformMixin::<Test>::v8_ctor_5a2f3(this as *mut WithDefaultPlatformMixin<Test>);
        (*this).base.base.vptr =
            &raw const RandomNumberGeneratorIsolateTest_RandomBitCorrelations15_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) { RandomBitCorrelation(15); }
}

pub static RandomNumberGeneratorIsolateTest_RandomBitCorrelations15_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_RandomNumberGeneratorIsolateTest_RandomBitCorrelations15_Test_test_info_() {
    *RandomNumberGeneratorIsolateTest_RandomBitCorrelations15_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_30e3);
        <basic_string<i8>>::ctor_0(t_1.p(), c"RandomNumberGeneratorIsolateTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RandomBitCorrelations15".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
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
            GetTypeId_TestWithPlatform(),
            SuiteApiResolver::<WithDefaultPlatformMixin<Test>>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/base/utils/random-number-generator-unittest.cc".as_ptr(),
                388,
            ),
            SuiteApiResolver::<WithDefaultPlatformMixin<Test>>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/base/utils/random-number-generator-unittest.cc".as_ptr(),
                388,
            ),
            unique_ptr_30e3::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<RandomNumberGeneratorIsolateTest_RandomBitCorrelations15_Test>,
                >(TestFactoryImpl::<
                    RandomNumberGeneratorIsolateTest_RandomBitCorrelations15_Test,
                >::internal_new_96adb());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RandomNumberGeneratorIsolateTest_RandomBitCorrelations15_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithDefaultPlatformMixin::<Test>::v8_dtor_f9578(this as *mut WithDefaultPlatformMixin<Test>);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RandomNumberGeneratorIsolateTest_RandomBitCorrelations16_Test {
    pub base: WithDefaultPlatformMixin<Test>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RandomNumberGeneratorIsolateTest_RandomBitCorrelations16_Test_vtable {
    pub destroy: unsafe fn(*mut RandomNumberGeneratorIsolateTest_RandomBitCorrelations16_Test),
    pub delete: unsafe fn(*mut RandomNumberGeneratorIsolateTest_RandomBitCorrelations16_Test),
    pub SetUp: unsafe fn(*mut RandomNumberGeneratorIsolateTest_RandomBitCorrelations16_Test),
    pub TearDown: unsafe fn(*mut RandomNumberGeneratorIsolateTest_RandomBitCorrelations16_Test),
    pub TestBody: unsafe fn(*mut RandomNumberGeneratorIsolateTest_RandomBitCorrelations16_Test),
    pub Setup: unsafe fn(
        *mut RandomNumberGeneratorIsolateTest_RandomBitCorrelations16_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RandomNumberGeneratorIsolateTest_RandomBitCorrelations16_Test_VTABLE: rt::Const<(
    rt::VTable<RandomNumberGeneratorIsolateTest_RandomBitCorrelations16_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RandomNumberGeneratorIsolateTest_RandomBitCorrelations16_Test_vtable {
        destroy: RandomNumberGeneratorIsolateTest_RandomBitCorrelations16_Test::dtor,
        delete: |p0| unsafe {
            RandomNumberGeneratorIsolateTest_RandomBitCorrelations16_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RandomNumberGeneratorIsolateTest_RandomBitCorrelations16_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RandomNumberGeneratorIsolateTest_RandomBitCorrelations16_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithDefaultPlatformMixin::<Test>::v8_ctor_5a2f3(this as *mut WithDefaultPlatformMixin<Test>);
        (*this).base.base.vptr =
            &raw const RandomNumberGeneratorIsolateTest_RandomBitCorrelations16_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) { RandomBitCorrelation(16); }
}

pub static RandomNumberGeneratorIsolateTest_RandomBitCorrelations16_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_RandomNumberGeneratorIsolateTest_RandomBitCorrelations16_Test_test_info_() {
    *RandomNumberGeneratorIsolateTest_RandomBitCorrelations16_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_4e93);
        <basic_string<i8>>::ctor_0(t_1.p(), c"RandomNumberGeneratorIsolateTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RandomBitCorrelations16".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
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
            GetTypeId_TestWithPlatform(),
            SuiteApiResolver::<WithDefaultPlatformMixin<Test>>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/base/utils/random-number-generator-unittest.cc".as_ptr(),
                389,
            ),
            SuiteApiResolver::<WithDefaultPlatformMixin<Test>>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/base/utils/random-number-generator-unittest.cc".as_ptr(),
                389,
            ),
            unique_ptr_4e93::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<RandomNumberGeneratorIsolateTest_RandomBitCorrelations16_Test>,
                >(TestFactoryImpl::<
                    RandomNumberGeneratorIsolateTest_RandomBitCorrelations16_Test,
                >::internal_new_ccdb1());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RandomNumberGeneratorIsolateTest_RandomBitCorrelations16_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithDefaultPlatformMixin::<Test>::v8_dtor_f9578(this as *mut WithDefaultPlatformMixin<Test>);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RandomNumberGeneratorIsolateTest_RandomBitCorrelations17_Test {
    pub base: WithDefaultPlatformMixin<Test>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RandomNumberGeneratorIsolateTest_RandomBitCorrelations17_Test_vtable {
    pub destroy: unsafe fn(*mut RandomNumberGeneratorIsolateTest_RandomBitCorrelations17_Test),
    pub delete: unsafe fn(*mut RandomNumberGeneratorIsolateTest_RandomBitCorrelations17_Test),
    pub SetUp: unsafe fn(*mut RandomNumberGeneratorIsolateTest_RandomBitCorrelations17_Test),
    pub TearDown: unsafe fn(*mut RandomNumberGeneratorIsolateTest_RandomBitCorrelations17_Test),
    pub TestBody: unsafe fn(*mut RandomNumberGeneratorIsolateTest_RandomBitCorrelations17_Test),
    pub Setup: unsafe fn(
        *mut RandomNumberGeneratorIsolateTest_RandomBitCorrelations17_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RandomNumberGeneratorIsolateTest_RandomBitCorrelations17_Test_VTABLE: rt::Const<(
    rt::VTable<RandomNumberGeneratorIsolateTest_RandomBitCorrelations17_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RandomNumberGeneratorIsolateTest_RandomBitCorrelations17_Test_vtable {
        destroy: RandomNumberGeneratorIsolateTest_RandomBitCorrelations17_Test::dtor,
        delete: |p0| unsafe {
            RandomNumberGeneratorIsolateTest_RandomBitCorrelations17_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RandomNumberGeneratorIsolateTest_RandomBitCorrelations17_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RandomNumberGeneratorIsolateTest_RandomBitCorrelations17_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithDefaultPlatformMixin::<Test>::v8_ctor_5a2f3(this as *mut WithDefaultPlatformMixin<Test>);
        (*this).base.base.vptr =
            &raw const RandomNumberGeneratorIsolateTest_RandomBitCorrelations17_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) { RandomBitCorrelation(17); }
}

pub static RandomNumberGeneratorIsolateTest_RandomBitCorrelations17_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_RandomNumberGeneratorIsolateTest_RandomBitCorrelations17_Test_test_info_() {
    *RandomNumberGeneratorIsolateTest_RandomBitCorrelations17_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_fe42);
        <basic_string<i8>>::ctor_0(t_1.p(), c"RandomNumberGeneratorIsolateTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RandomBitCorrelations17".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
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
            GetTypeId_TestWithPlatform(),
            SuiteApiResolver::<WithDefaultPlatformMixin<Test>>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/base/utils/random-number-generator-unittest.cc".as_ptr(),
                390,
            ),
            SuiteApiResolver::<WithDefaultPlatformMixin<Test>>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/base/utils/random-number-generator-unittest.cc".as_ptr(),
                390,
            ),
            unique_ptr_fe42::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<RandomNumberGeneratorIsolateTest_RandomBitCorrelations17_Test>,
                >(TestFactoryImpl::<
                    RandomNumberGeneratorIsolateTest_RandomBitCorrelations17_Test,
                >::internal_new_e3dc7());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RandomNumberGeneratorIsolateTest_RandomBitCorrelations17_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithDefaultPlatformMixin::<Test>::v8_dtor_f9578(this as *mut WithDefaultPlatformMixin<Test>);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RandomNumberGeneratorIsolateTest_RandomBitCorrelations18_Test {
    pub base: WithDefaultPlatformMixin<Test>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RandomNumberGeneratorIsolateTest_RandomBitCorrelations18_Test_vtable {
    pub destroy: unsafe fn(*mut RandomNumberGeneratorIsolateTest_RandomBitCorrelations18_Test),
    pub delete: unsafe fn(*mut RandomNumberGeneratorIsolateTest_RandomBitCorrelations18_Test),
    pub SetUp: unsafe fn(*mut RandomNumberGeneratorIsolateTest_RandomBitCorrelations18_Test),
    pub TearDown: unsafe fn(*mut RandomNumberGeneratorIsolateTest_RandomBitCorrelations18_Test),
    pub TestBody: unsafe fn(*mut RandomNumberGeneratorIsolateTest_RandomBitCorrelations18_Test),
    pub Setup: unsafe fn(
        *mut RandomNumberGeneratorIsolateTest_RandomBitCorrelations18_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RandomNumberGeneratorIsolateTest_RandomBitCorrelations18_Test_VTABLE: rt::Const<(
    rt::VTable<RandomNumberGeneratorIsolateTest_RandomBitCorrelations18_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RandomNumberGeneratorIsolateTest_RandomBitCorrelations18_Test_vtable {
        destroy: RandomNumberGeneratorIsolateTest_RandomBitCorrelations18_Test::dtor,
        delete: |p0| unsafe {
            RandomNumberGeneratorIsolateTest_RandomBitCorrelations18_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RandomNumberGeneratorIsolateTest_RandomBitCorrelations18_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RandomNumberGeneratorIsolateTest_RandomBitCorrelations18_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithDefaultPlatformMixin::<Test>::v8_ctor_5a2f3(this as *mut WithDefaultPlatformMixin<Test>);
        (*this).base.base.vptr =
            &raw const RandomNumberGeneratorIsolateTest_RandomBitCorrelations18_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) { RandomBitCorrelation(18); }
}

pub static RandomNumberGeneratorIsolateTest_RandomBitCorrelations18_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_RandomNumberGeneratorIsolateTest_RandomBitCorrelations18_Test_test_info_() {
    *RandomNumberGeneratorIsolateTest_RandomBitCorrelations18_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, __Cr_unique_ptr_794c_2794c);
        <basic_string<i8>>::ctor_0(t_1.p(), c"RandomNumberGeneratorIsolateTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RandomBitCorrelations18".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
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
            GetTypeId_TestWithPlatform(),
            SuiteApiResolver::<WithDefaultPlatformMixin<Test>>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/base/utils/random-number-generator-unittest.cc".as_ptr(),
                391,
            ),
            SuiteApiResolver::<WithDefaultPlatformMixin<Test>>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/base/utils/random-number-generator-unittest.cc".as_ptr(),
                391,
            ),
            __Cr_unique_ptr_794c_2794c::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<RandomNumberGeneratorIsolateTest_RandomBitCorrelations18_Test>,
                >(TestFactoryImpl::<
                    RandomNumberGeneratorIsolateTest_RandomBitCorrelations18_Test,
                >::internal_new_b7dac());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RandomNumberGeneratorIsolateTest_RandomBitCorrelations18_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithDefaultPlatformMixin::<Test>::v8_dtor_f9578(this as *mut WithDefaultPlatformMixin<Test>);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RandomNumberGeneratorIsolateTest_RandomBitCorrelations19_Test {
    pub base: WithDefaultPlatformMixin<Test>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RandomNumberGeneratorIsolateTest_RandomBitCorrelations19_Test_vtable {
    pub destroy: unsafe fn(*mut RandomNumberGeneratorIsolateTest_RandomBitCorrelations19_Test),
    pub delete: unsafe fn(*mut RandomNumberGeneratorIsolateTest_RandomBitCorrelations19_Test),
    pub SetUp: unsafe fn(*mut RandomNumberGeneratorIsolateTest_RandomBitCorrelations19_Test),
    pub TearDown: unsafe fn(*mut RandomNumberGeneratorIsolateTest_RandomBitCorrelations19_Test),
    pub TestBody: unsafe fn(*mut RandomNumberGeneratorIsolateTest_RandomBitCorrelations19_Test),
    pub Setup: unsafe fn(
        *mut RandomNumberGeneratorIsolateTest_RandomBitCorrelations19_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RandomNumberGeneratorIsolateTest_RandomBitCorrelations19_Test_VTABLE: rt::Const<(
    rt::VTable<RandomNumberGeneratorIsolateTest_RandomBitCorrelations19_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RandomNumberGeneratorIsolateTest_RandomBitCorrelations19_Test_vtable {
        destroy: RandomNumberGeneratorIsolateTest_RandomBitCorrelations19_Test::dtor,
        delete: |p0| unsafe {
            RandomNumberGeneratorIsolateTest_RandomBitCorrelations19_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RandomNumberGeneratorIsolateTest_RandomBitCorrelations19_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RandomNumberGeneratorIsolateTest_RandomBitCorrelations19_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithDefaultPlatformMixin::<Test>::v8_ctor_5a2f3(this as *mut WithDefaultPlatformMixin<Test>);
        (*this).base.base.vptr =
            &raw const RandomNumberGeneratorIsolateTest_RandomBitCorrelations19_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) { RandomBitCorrelation(19); }
}

pub static RandomNumberGeneratorIsolateTest_RandomBitCorrelations19_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_RandomNumberGeneratorIsolateTest_RandomBitCorrelations19_Test_test_info_() {
    *RandomNumberGeneratorIsolateTest_RandomBitCorrelations19_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_a8a2);
        <basic_string<i8>>::ctor_0(t_1.p(), c"RandomNumberGeneratorIsolateTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RandomBitCorrelations19".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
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
            GetTypeId_TestWithPlatform(),
            SuiteApiResolver::<WithDefaultPlatformMixin<Test>>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/base/utils/random-number-generator-unittest.cc".as_ptr(),
                392,
            ),
            SuiteApiResolver::<WithDefaultPlatformMixin<Test>>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/base/utils/random-number-generator-unittest.cc".as_ptr(),
                392,
            ),
            unique_ptr_a8a2::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<RandomNumberGeneratorIsolateTest_RandomBitCorrelations19_Test>,
                >(TestFactoryImpl::<
                    RandomNumberGeneratorIsolateTest_RandomBitCorrelations19_Test,
                >::internal_new_d2827());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RandomNumberGeneratorIsolateTest_RandomBitCorrelations19_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithDefaultPlatformMixin::<Test>::v8_dtor_f9578(this as *mut WithDefaultPlatformMixin<Test>);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RandomNumberGeneratorIsolateTest_RandomBitCorrelations20_Test {
    pub base: WithDefaultPlatformMixin<Test>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RandomNumberGeneratorIsolateTest_RandomBitCorrelations20_Test_vtable {
    pub destroy: unsafe fn(*mut RandomNumberGeneratorIsolateTest_RandomBitCorrelations20_Test),
    pub delete: unsafe fn(*mut RandomNumberGeneratorIsolateTest_RandomBitCorrelations20_Test),
    pub SetUp: unsafe fn(*mut RandomNumberGeneratorIsolateTest_RandomBitCorrelations20_Test),
    pub TearDown: unsafe fn(*mut RandomNumberGeneratorIsolateTest_RandomBitCorrelations20_Test),
    pub TestBody: unsafe fn(*mut RandomNumberGeneratorIsolateTest_RandomBitCorrelations20_Test),
    pub Setup: unsafe fn(
        *mut RandomNumberGeneratorIsolateTest_RandomBitCorrelations20_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RandomNumberGeneratorIsolateTest_RandomBitCorrelations20_Test_VTABLE: rt::Const<(
    rt::VTable<RandomNumberGeneratorIsolateTest_RandomBitCorrelations20_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RandomNumberGeneratorIsolateTest_RandomBitCorrelations20_Test_vtable {
        destroy: RandomNumberGeneratorIsolateTest_RandomBitCorrelations20_Test::dtor,
        delete: |p0| unsafe {
            RandomNumberGeneratorIsolateTest_RandomBitCorrelations20_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RandomNumberGeneratorIsolateTest_RandomBitCorrelations20_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RandomNumberGeneratorIsolateTest_RandomBitCorrelations20_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithDefaultPlatformMixin::<Test>::v8_ctor_5a2f3(this as *mut WithDefaultPlatformMixin<Test>);
        (*this).base.base.vptr =
            &raw const RandomNumberGeneratorIsolateTest_RandomBitCorrelations20_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) { RandomBitCorrelation(20); }
}

pub static RandomNumberGeneratorIsolateTest_RandomBitCorrelations20_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_RandomNumberGeneratorIsolateTest_RandomBitCorrelations20_Test_test_info_() {
    *RandomNumberGeneratorIsolateTest_RandomBitCorrelations20_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, __Cr_unique_ptr_f014_ff014);
        <basic_string<i8>>::ctor_0(t_1.p(), c"RandomNumberGeneratorIsolateTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RandomBitCorrelations20".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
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
            GetTypeId_TestWithPlatform(),
            SuiteApiResolver::<WithDefaultPlatformMixin<Test>>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/base/utils/random-number-generator-unittest.cc".as_ptr(),
                393,
            ),
            SuiteApiResolver::<WithDefaultPlatformMixin<Test>>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/base/utils/random-number-generator-unittest.cc".as_ptr(),
                393,
            ),
            __Cr_unique_ptr_f014_ff014::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<RandomNumberGeneratorIsolateTest_RandomBitCorrelations20_Test>,
                >(TestFactoryImpl::<
                    RandomNumberGeneratorIsolateTest_RandomBitCorrelations20_Test,
                >::internal_new_eb12a());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RandomNumberGeneratorIsolateTest_RandomBitCorrelations20_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithDefaultPlatformMixin::<Test>::v8_dtor_f9578(this as *mut WithDefaultPlatformMixin<Test>);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RandomNumberGeneratorIsolateTest_RandomBitCorrelations21_Test {
    pub base: WithDefaultPlatformMixin<Test>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RandomNumberGeneratorIsolateTest_RandomBitCorrelations21_Test_vtable {
    pub destroy: unsafe fn(*mut RandomNumberGeneratorIsolateTest_RandomBitCorrelations21_Test),
    pub delete: unsafe fn(*mut RandomNumberGeneratorIsolateTest_RandomBitCorrelations21_Test),
    pub SetUp: unsafe fn(*mut RandomNumberGeneratorIsolateTest_RandomBitCorrelations21_Test),
    pub TearDown: unsafe fn(*mut RandomNumberGeneratorIsolateTest_RandomBitCorrelations21_Test),
    pub TestBody: unsafe fn(*mut RandomNumberGeneratorIsolateTest_RandomBitCorrelations21_Test),
    pub Setup: unsafe fn(
        *mut RandomNumberGeneratorIsolateTest_RandomBitCorrelations21_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RandomNumberGeneratorIsolateTest_RandomBitCorrelations21_Test_VTABLE: rt::Const<(
    rt::VTable<RandomNumberGeneratorIsolateTest_RandomBitCorrelations21_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RandomNumberGeneratorIsolateTest_RandomBitCorrelations21_Test_vtable {
        destroy: RandomNumberGeneratorIsolateTest_RandomBitCorrelations21_Test::dtor,
        delete: |p0| unsafe {
            RandomNumberGeneratorIsolateTest_RandomBitCorrelations21_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RandomNumberGeneratorIsolateTest_RandomBitCorrelations21_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RandomNumberGeneratorIsolateTest_RandomBitCorrelations21_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithDefaultPlatformMixin::<Test>::v8_ctor_5a2f3(this as *mut WithDefaultPlatformMixin<Test>);
        (*this).base.base.vptr =
            &raw const RandomNumberGeneratorIsolateTest_RandomBitCorrelations21_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) { RandomBitCorrelation(21); }
}

pub static RandomNumberGeneratorIsolateTest_RandomBitCorrelations21_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_RandomNumberGeneratorIsolateTest_RandomBitCorrelations21_Test_test_info_() {
    *RandomNumberGeneratorIsolateTest_RandomBitCorrelations21_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_aada);
        <basic_string<i8>>::ctor_0(t_1.p(), c"RandomNumberGeneratorIsolateTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RandomBitCorrelations21".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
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
            GetTypeId_TestWithPlatform(),
            SuiteApiResolver::<WithDefaultPlatformMixin<Test>>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/base/utils/random-number-generator-unittest.cc".as_ptr(),
                394,
            ),
            SuiteApiResolver::<WithDefaultPlatformMixin<Test>>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/base/utils/random-number-generator-unittest.cc".as_ptr(),
                394,
            ),
            unique_ptr_aada::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<RandomNumberGeneratorIsolateTest_RandomBitCorrelations21_Test>,
                >(TestFactoryImpl::<
                    RandomNumberGeneratorIsolateTest_RandomBitCorrelations21_Test,
                >::internal_new_36f52());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RandomNumberGeneratorIsolateTest_RandomBitCorrelations21_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithDefaultPlatformMixin::<Test>::v8_dtor_f9578(this as *mut WithDefaultPlatformMixin<Test>);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RandomNumberGeneratorIsolateTest_RandomBitCorrelations22_Test {
    pub base: WithDefaultPlatformMixin<Test>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RandomNumberGeneratorIsolateTest_RandomBitCorrelations22_Test_vtable {
    pub destroy: unsafe fn(*mut RandomNumberGeneratorIsolateTest_RandomBitCorrelations22_Test),
    pub delete: unsafe fn(*mut RandomNumberGeneratorIsolateTest_RandomBitCorrelations22_Test),
    pub SetUp: unsafe fn(*mut RandomNumberGeneratorIsolateTest_RandomBitCorrelations22_Test),
    pub TearDown: unsafe fn(*mut RandomNumberGeneratorIsolateTest_RandomBitCorrelations22_Test),
    pub TestBody: unsafe fn(*mut RandomNumberGeneratorIsolateTest_RandomBitCorrelations22_Test),
    pub Setup: unsafe fn(
        *mut RandomNumberGeneratorIsolateTest_RandomBitCorrelations22_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RandomNumberGeneratorIsolateTest_RandomBitCorrelations22_Test_VTABLE: rt::Const<(
    rt::VTable<RandomNumberGeneratorIsolateTest_RandomBitCorrelations22_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RandomNumberGeneratorIsolateTest_RandomBitCorrelations22_Test_vtable {
        destroy: RandomNumberGeneratorIsolateTest_RandomBitCorrelations22_Test::dtor,
        delete: |p0| unsafe {
            RandomNumberGeneratorIsolateTest_RandomBitCorrelations22_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RandomNumberGeneratorIsolateTest_RandomBitCorrelations22_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RandomNumberGeneratorIsolateTest_RandomBitCorrelations22_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithDefaultPlatformMixin::<Test>::v8_ctor_5a2f3(this as *mut WithDefaultPlatformMixin<Test>);
        (*this).base.base.vptr =
            &raw const RandomNumberGeneratorIsolateTest_RandomBitCorrelations22_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) { RandomBitCorrelation(22); }
}

pub static RandomNumberGeneratorIsolateTest_RandomBitCorrelations22_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_RandomNumberGeneratorIsolateTest_RandomBitCorrelations22_Test_test_info_() {
    *RandomNumberGeneratorIsolateTest_RandomBitCorrelations22_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_3abf);
        <basic_string<i8>>::ctor_0(t_1.p(), c"RandomNumberGeneratorIsolateTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RandomBitCorrelations22".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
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
            GetTypeId_TestWithPlatform(),
            SuiteApiResolver::<WithDefaultPlatformMixin<Test>>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/base/utils/random-number-generator-unittest.cc".as_ptr(),
                395,
            ),
            SuiteApiResolver::<WithDefaultPlatformMixin<Test>>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/base/utils/random-number-generator-unittest.cc".as_ptr(),
                395,
            ),
            unique_ptr_3abf::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<RandomNumberGeneratorIsolateTest_RandomBitCorrelations22_Test>,
                >(TestFactoryImpl::<
                    RandomNumberGeneratorIsolateTest_RandomBitCorrelations22_Test,
                >::internal_new_4f771());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RandomNumberGeneratorIsolateTest_RandomBitCorrelations22_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithDefaultPlatformMixin::<Test>::v8_dtor_f9578(this as *mut WithDefaultPlatformMixin<Test>);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RandomNumberGeneratorIsolateTest_RandomBitCorrelations23_Test {
    pub base: WithDefaultPlatformMixin<Test>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RandomNumberGeneratorIsolateTest_RandomBitCorrelations23_Test_vtable {
    pub destroy: unsafe fn(*mut RandomNumberGeneratorIsolateTest_RandomBitCorrelations23_Test),
    pub delete: unsafe fn(*mut RandomNumberGeneratorIsolateTest_RandomBitCorrelations23_Test),
    pub SetUp: unsafe fn(*mut RandomNumberGeneratorIsolateTest_RandomBitCorrelations23_Test),
    pub TearDown: unsafe fn(*mut RandomNumberGeneratorIsolateTest_RandomBitCorrelations23_Test),
    pub TestBody: unsafe fn(*mut RandomNumberGeneratorIsolateTest_RandomBitCorrelations23_Test),
    pub Setup: unsafe fn(
        *mut RandomNumberGeneratorIsolateTest_RandomBitCorrelations23_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RandomNumberGeneratorIsolateTest_RandomBitCorrelations23_Test_VTABLE: rt::Const<(
    rt::VTable<RandomNumberGeneratorIsolateTest_RandomBitCorrelations23_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RandomNumberGeneratorIsolateTest_RandomBitCorrelations23_Test_vtable {
        destroy: RandomNumberGeneratorIsolateTest_RandomBitCorrelations23_Test::dtor,
        delete: |p0| unsafe {
            RandomNumberGeneratorIsolateTest_RandomBitCorrelations23_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RandomNumberGeneratorIsolateTest_RandomBitCorrelations23_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RandomNumberGeneratorIsolateTest_RandomBitCorrelations23_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithDefaultPlatformMixin::<Test>::v8_ctor_5a2f3(this as *mut WithDefaultPlatformMixin<Test>);
        (*this).base.base.vptr =
            &raw const RandomNumberGeneratorIsolateTest_RandomBitCorrelations23_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) { RandomBitCorrelation(23); }
}

pub static RandomNumberGeneratorIsolateTest_RandomBitCorrelations23_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_RandomNumberGeneratorIsolateTest_RandomBitCorrelations23_Test_test_info_() {
    *RandomNumberGeneratorIsolateTest_RandomBitCorrelations23_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_fceb);
        <basic_string<i8>>::ctor_0(t_1.p(), c"RandomNumberGeneratorIsolateTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RandomBitCorrelations23".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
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
            GetTypeId_TestWithPlatform(),
            SuiteApiResolver::<WithDefaultPlatformMixin<Test>>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/base/utils/random-number-generator-unittest.cc".as_ptr(),
                396,
            ),
            SuiteApiResolver::<WithDefaultPlatformMixin<Test>>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/base/utils/random-number-generator-unittest.cc".as_ptr(),
                396,
            ),
            unique_ptr_fceb::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<RandomNumberGeneratorIsolateTest_RandomBitCorrelations23_Test>,
                >(TestFactoryImpl::<
                    RandomNumberGeneratorIsolateTest_RandomBitCorrelations23_Test,
                >::internal_new_2d24f());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RandomNumberGeneratorIsolateTest_RandomBitCorrelations23_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithDefaultPlatformMixin::<Test>::v8_dtor_f9578(this as *mut WithDefaultPlatformMixin<Test>);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RandomNumberGeneratorIsolateTest_RandomBitCorrelations24_Test {
    pub base: WithDefaultPlatformMixin<Test>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RandomNumberGeneratorIsolateTest_RandomBitCorrelations24_Test_vtable {
    pub destroy: unsafe fn(*mut RandomNumberGeneratorIsolateTest_RandomBitCorrelations24_Test),
    pub delete: unsafe fn(*mut RandomNumberGeneratorIsolateTest_RandomBitCorrelations24_Test),
    pub SetUp: unsafe fn(*mut RandomNumberGeneratorIsolateTest_RandomBitCorrelations24_Test),
    pub TearDown: unsafe fn(*mut RandomNumberGeneratorIsolateTest_RandomBitCorrelations24_Test),
    pub TestBody: unsafe fn(*mut RandomNumberGeneratorIsolateTest_RandomBitCorrelations24_Test),
    pub Setup: unsafe fn(
        *mut RandomNumberGeneratorIsolateTest_RandomBitCorrelations24_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RandomNumberGeneratorIsolateTest_RandomBitCorrelations24_Test_VTABLE: rt::Const<(
    rt::VTable<RandomNumberGeneratorIsolateTest_RandomBitCorrelations24_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RandomNumberGeneratorIsolateTest_RandomBitCorrelations24_Test_vtable {
        destroy: RandomNumberGeneratorIsolateTest_RandomBitCorrelations24_Test::dtor,
        delete: |p0| unsafe {
            RandomNumberGeneratorIsolateTest_RandomBitCorrelations24_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RandomNumberGeneratorIsolateTest_RandomBitCorrelations24_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RandomNumberGeneratorIsolateTest_RandomBitCorrelations24_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithDefaultPlatformMixin::<Test>::v8_ctor_5a2f3(this as *mut WithDefaultPlatformMixin<Test>);
        (*this).base.base.vptr =
            &raw const RandomNumberGeneratorIsolateTest_RandomBitCorrelations24_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) { RandomBitCorrelation(24); }
}

pub static RandomNumberGeneratorIsolateTest_RandomBitCorrelations24_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_RandomNumberGeneratorIsolateTest_RandomBitCorrelations24_Test_test_info_() {
    *RandomNumberGeneratorIsolateTest_RandomBitCorrelations24_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_d5ab);
        <basic_string<i8>>::ctor_0(t_1.p(), c"RandomNumberGeneratorIsolateTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RandomBitCorrelations24".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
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
            GetTypeId_TestWithPlatform(),
            SuiteApiResolver::<WithDefaultPlatformMixin<Test>>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/base/utils/random-number-generator-unittest.cc".as_ptr(),
                397,
            ),
            SuiteApiResolver::<WithDefaultPlatformMixin<Test>>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/base/utils/random-number-generator-unittest.cc".as_ptr(),
                397,
            ),
            unique_ptr_d5ab::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<RandomNumberGeneratorIsolateTest_RandomBitCorrelations24_Test>,
                >(TestFactoryImpl::<
                    RandomNumberGeneratorIsolateTest_RandomBitCorrelations24_Test,
                >::internal_new_8fd0f());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RandomNumberGeneratorIsolateTest_RandomBitCorrelations24_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithDefaultPlatformMixin::<Test>::v8_dtor_f9578(this as *mut WithDefaultPlatformMixin<Test>);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RandomNumberGeneratorIsolateTest_RandomBitCorrelations25_Test {
    pub base: WithDefaultPlatformMixin<Test>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RandomNumberGeneratorIsolateTest_RandomBitCorrelations25_Test_vtable {
    pub destroy: unsafe fn(*mut RandomNumberGeneratorIsolateTest_RandomBitCorrelations25_Test),
    pub delete: unsafe fn(*mut RandomNumberGeneratorIsolateTest_RandomBitCorrelations25_Test),
    pub SetUp: unsafe fn(*mut RandomNumberGeneratorIsolateTest_RandomBitCorrelations25_Test),
    pub TearDown: unsafe fn(*mut RandomNumberGeneratorIsolateTest_RandomBitCorrelations25_Test),
    pub TestBody: unsafe fn(*mut RandomNumberGeneratorIsolateTest_RandomBitCorrelations25_Test),
    pub Setup: unsafe fn(
        *mut RandomNumberGeneratorIsolateTest_RandomBitCorrelations25_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RandomNumberGeneratorIsolateTest_RandomBitCorrelations25_Test_VTABLE: rt::Const<(
    rt::VTable<RandomNumberGeneratorIsolateTest_RandomBitCorrelations25_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RandomNumberGeneratorIsolateTest_RandomBitCorrelations25_Test_vtable {
        destroy: RandomNumberGeneratorIsolateTest_RandomBitCorrelations25_Test::dtor,
        delete: |p0| unsafe {
            RandomNumberGeneratorIsolateTest_RandomBitCorrelations25_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RandomNumberGeneratorIsolateTest_RandomBitCorrelations25_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RandomNumberGeneratorIsolateTest_RandomBitCorrelations25_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithDefaultPlatformMixin::<Test>::v8_ctor_5a2f3(this as *mut WithDefaultPlatformMixin<Test>);
        (*this).base.base.vptr =
            &raw const RandomNumberGeneratorIsolateTest_RandomBitCorrelations25_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) { RandomBitCorrelation(25); }
}

pub static RandomNumberGeneratorIsolateTest_RandomBitCorrelations25_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_RandomNumberGeneratorIsolateTest_RandomBitCorrelations25_Test_test_info_() {
    *RandomNumberGeneratorIsolateTest_RandomBitCorrelations25_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, __Cr_unique_ptr_b1e6_2b1e6);
        <basic_string<i8>>::ctor_0(t_1.p(), c"RandomNumberGeneratorIsolateTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RandomBitCorrelations25".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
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
            GetTypeId_TestWithPlatform(),
            SuiteApiResolver::<WithDefaultPlatformMixin<Test>>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/base/utils/random-number-generator-unittest.cc".as_ptr(),
                398,
            ),
            SuiteApiResolver::<WithDefaultPlatformMixin<Test>>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/base/utils/random-number-generator-unittest.cc".as_ptr(),
                398,
            ),
            __Cr_unique_ptr_b1e6_2b1e6::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<RandomNumberGeneratorIsolateTest_RandomBitCorrelations25_Test>,
                >(TestFactoryImpl::<
                    RandomNumberGeneratorIsolateTest_RandomBitCorrelations25_Test,
                >::internal_new_5328f());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RandomNumberGeneratorIsolateTest_RandomBitCorrelations25_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithDefaultPlatformMixin::<Test>::v8_dtor_f9578(this as *mut WithDefaultPlatformMixin<Test>);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RandomNumberGeneratorIsolateTest_RandomBitCorrelations26_Test {
    pub base: WithDefaultPlatformMixin<Test>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RandomNumberGeneratorIsolateTest_RandomBitCorrelations26_Test_vtable {
    pub destroy: unsafe fn(*mut RandomNumberGeneratorIsolateTest_RandomBitCorrelations26_Test),
    pub delete: unsafe fn(*mut RandomNumberGeneratorIsolateTest_RandomBitCorrelations26_Test),
    pub SetUp: unsafe fn(*mut RandomNumberGeneratorIsolateTest_RandomBitCorrelations26_Test),
    pub TearDown: unsafe fn(*mut RandomNumberGeneratorIsolateTest_RandomBitCorrelations26_Test),
    pub TestBody: unsafe fn(*mut RandomNumberGeneratorIsolateTest_RandomBitCorrelations26_Test),
    pub Setup: unsafe fn(
        *mut RandomNumberGeneratorIsolateTest_RandomBitCorrelations26_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RandomNumberGeneratorIsolateTest_RandomBitCorrelations26_Test_VTABLE: rt::Const<(
    rt::VTable<RandomNumberGeneratorIsolateTest_RandomBitCorrelations26_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RandomNumberGeneratorIsolateTest_RandomBitCorrelations26_Test_vtable {
        destroy: RandomNumberGeneratorIsolateTest_RandomBitCorrelations26_Test::dtor,
        delete: |p0| unsafe {
            RandomNumberGeneratorIsolateTest_RandomBitCorrelations26_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RandomNumberGeneratorIsolateTest_RandomBitCorrelations26_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RandomNumberGeneratorIsolateTest_RandomBitCorrelations26_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithDefaultPlatformMixin::<Test>::v8_ctor_5a2f3(this as *mut WithDefaultPlatformMixin<Test>);
        (*this).base.base.vptr =
            &raw const RandomNumberGeneratorIsolateTest_RandomBitCorrelations26_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) { RandomBitCorrelation(26); }
}

pub static RandomNumberGeneratorIsolateTest_RandomBitCorrelations26_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_RandomNumberGeneratorIsolateTest_RandomBitCorrelations26_Test_test_info_() {
    *RandomNumberGeneratorIsolateTest_RandomBitCorrelations26_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_90d8);
        <basic_string<i8>>::ctor_0(t_1.p(), c"RandomNumberGeneratorIsolateTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RandomBitCorrelations26".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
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
            GetTypeId_TestWithPlatform(),
            SuiteApiResolver::<WithDefaultPlatformMixin<Test>>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/base/utils/random-number-generator-unittest.cc".as_ptr(),
                399,
            ),
            SuiteApiResolver::<WithDefaultPlatformMixin<Test>>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/base/utils/random-number-generator-unittest.cc".as_ptr(),
                399,
            ),
            unique_ptr_90d8::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<RandomNumberGeneratorIsolateTest_RandomBitCorrelations26_Test>,
                >(TestFactoryImpl::<
                    RandomNumberGeneratorIsolateTest_RandomBitCorrelations26_Test,
                >::internal_new_2aa15());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RandomNumberGeneratorIsolateTest_RandomBitCorrelations26_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithDefaultPlatformMixin::<Test>::v8_dtor_f9578(this as *mut WithDefaultPlatformMixin<Test>);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RandomNumberGeneratorIsolateTest_RandomBitCorrelations27_Test {
    pub base: WithDefaultPlatformMixin<Test>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RandomNumberGeneratorIsolateTest_RandomBitCorrelations27_Test_vtable {
    pub destroy: unsafe fn(*mut RandomNumberGeneratorIsolateTest_RandomBitCorrelations27_Test),
    pub delete: unsafe fn(*mut RandomNumberGeneratorIsolateTest_RandomBitCorrelations27_Test),
    pub SetUp: unsafe fn(*mut RandomNumberGeneratorIsolateTest_RandomBitCorrelations27_Test),
    pub TearDown: unsafe fn(*mut RandomNumberGeneratorIsolateTest_RandomBitCorrelations27_Test),
    pub TestBody: unsafe fn(*mut RandomNumberGeneratorIsolateTest_RandomBitCorrelations27_Test),
    pub Setup: unsafe fn(
        *mut RandomNumberGeneratorIsolateTest_RandomBitCorrelations27_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RandomNumberGeneratorIsolateTest_RandomBitCorrelations27_Test_VTABLE: rt::Const<(
    rt::VTable<RandomNumberGeneratorIsolateTest_RandomBitCorrelations27_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RandomNumberGeneratorIsolateTest_RandomBitCorrelations27_Test_vtable {
        destroy: RandomNumberGeneratorIsolateTest_RandomBitCorrelations27_Test::dtor,
        delete: |p0| unsafe {
            RandomNumberGeneratorIsolateTest_RandomBitCorrelations27_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RandomNumberGeneratorIsolateTest_RandomBitCorrelations27_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RandomNumberGeneratorIsolateTest_RandomBitCorrelations27_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithDefaultPlatformMixin::<Test>::v8_ctor_5a2f3(this as *mut WithDefaultPlatformMixin<Test>);
        (*this).base.base.vptr =
            &raw const RandomNumberGeneratorIsolateTest_RandomBitCorrelations27_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) { RandomBitCorrelation(27); }
}

pub static RandomNumberGeneratorIsolateTest_RandomBitCorrelations27_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_RandomNumberGeneratorIsolateTest_RandomBitCorrelations27_Test_test_info_() {
    *RandomNumberGeneratorIsolateTest_RandomBitCorrelations27_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_9a50);
        <basic_string<i8>>::ctor_0(t_1.p(), c"RandomNumberGeneratorIsolateTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RandomBitCorrelations27".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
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
            GetTypeId_TestWithPlatform(),
            SuiteApiResolver::<WithDefaultPlatformMixin<Test>>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/base/utils/random-number-generator-unittest.cc".as_ptr(),
                400,
            ),
            SuiteApiResolver::<WithDefaultPlatformMixin<Test>>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/base/utils/random-number-generator-unittest.cc".as_ptr(),
                400,
            ),
            unique_ptr_9a50::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<RandomNumberGeneratorIsolateTest_RandomBitCorrelations27_Test>,
                >(TestFactoryImpl::<
                    RandomNumberGeneratorIsolateTest_RandomBitCorrelations27_Test,
                >::internal_new_7b1cc());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RandomNumberGeneratorIsolateTest_RandomBitCorrelations27_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithDefaultPlatformMixin::<Test>::v8_dtor_f9578(this as *mut WithDefaultPlatformMixin<Test>);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RandomNumberGeneratorIsolateTest_RandomBitCorrelations28_Test {
    pub base: WithDefaultPlatformMixin<Test>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RandomNumberGeneratorIsolateTest_RandomBitCorrelations28_Test_vtable {
    pub destroy: unsafe fn(*mut RandomNumberGeneratorIsolateTest_RandomBitCorrelations28_Test),
    pub delete: unsafe fn(*mut RandomNumberGeneratorIsolateTest_RandomBitCorrelations28_Test),
    pub SetUp: unsafe fn(*mut RandomNumberGeneratorIsolateTest_RandomBitCorrelations28_Test),
    pub TearDown: unsafe fn(*mut RandomNumberGeneratorIsolateTest_RandomBitCorrelations28_Test),
    pub TestBody: unsafe fn(*mut RandomNumberGeneratorIsolateTest_RandomBitCorrelations28_Test),
    pub Setup: unsafe fn(
        *mut RandomNumberGeneratorIsolateTest_RandomBitCorrelations28_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RandomNumberGeneratorIsolateTest_RandomBitCorrelations28_Test_VTABLE: rt::Const<(
    rt::VTable<RandomNumberGeneratorIsolateTest_RandomBitCorrelations28_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RandomNumberGeneratorIsolateTest_RandomBitCorrelations28_Test_vtable {
        destroy: RandomNumberGeneratorIsolateTest_RandomBitCorrelations28_Test::dtor,
        delete: |p0| unsafe {
            RandomNumberGeneratorIsolateTest_RandomBitCorrelations28_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RandomNumberGeneratorIsolateTest_RandomBitCorrelations28_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RandomNumberGeneratorIsolateTest_RandomBitCorrelations28_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithDefaultPlatformMixin::<Test>::v8_ctor_5a2f3(this as *mut WithDefaultPlatformMixin<Test>);
        (*this).base.base.vptr =
            &raw const RandomNumberGeneratorIsolateTest_RandomBitCorrelations28_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) { RandomBitCorrelation(28); }
}

pub static RandomNumberGeneratorIsolateTest_RandomBitCorrelations28_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_RandomNumberGeneratorIsolateTest_RandomBitCorrelations28_Test_test_info_() {
    *RandomNumberGeneratorIsolateTest_RandomBitCorrelations28_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_d52e);
        <basic_string<i8>>::ctor_0(t_1.p(), c"RandomNumberGeneratorIsolateTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RandomBitCorrelations28".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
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
            GetTypeId_TestWithPlatform(),
            SuiteApiResolver::<WithDefaultPlatformMixin<Test>>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/base/utils/random-number-generator-unittest.cc".as_ptr(),
                401,
            ),
            SuiteApiResolver::<WithDefaultPlatformMixin<Test>>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/base/utils/random-number-generator-unittest.cc".as_ptr(),
                401,
            ),
            unique_ptr_d52e::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<RandomNumberGeneratorIsolateTest_RandomBitCorrelations28_Test>,
                >(TestFactoryImpl::<
                    RandomNumberGeneratorIsolateTest_RandomBitCorrelations28_Test,
                >::internal_new_06606());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RandomNumberGeneratorIsolateTest_RandomBitCorrelations28_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithDefaultPlatformMixin::<Test>::v8_dtor_f9578(this as *mut WithDefaultPlatformMixin<Test>);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RandomNumberGeneratorIsolateTest_RandomBitCorrelations29_Test {
    pub base: WithDefaultPlatformMixin<Test>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RandomNumberGeneratorIsolateTest_RandomBitCorrelations29_Test_vtable {
    pub destroy: unsafe fn(*mut RandomNumberGeneratorIsolateTest_RandomBitCorrelations29_Test),
    pub delete: unsafe fn(*mut RandomNumberGeneratorIsolateTest_RandomBitCorrelations29_Test),
    pub SetUp: unsafe fn(*mut RandomNumberGeneratorIsolateTest_RandomBitCorrelations29_Test),
    pub TearDown: unsafe fn(*mut RandomNumberGeneratorIsolateTest_RandomBitCorrelations29_Test),
    pub TestBody: unsafe fn(*mut RandomNumberGeneratorIsolateTest_RandomBitCorrelations29_Test),
    pub Setup: unsafe fn(
        *mut RandomNumberGeneratorIsolateTest_RandomBitCorrelations29_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RandomNumberGeneratorIsolateTest_RandomBitCorrelations29_Test_VTABLE: rt::Const<(
    rt::VTable<RandomNumberGeneratorIsolateTest_RandomBitCorrelations29_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RandomNumberGeneratorIsolateTest_RandomBitCorrelations29_Test_vtable {
        destroy: RandomNumberGeneratorIsolateTest_RandomBitCorrelations29_Test::dtor,
        delete: |p0| unsafe {
            RandomNumberGeneratorIsolateTest_RandomBitCorrelations29_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RandomNumberGeneratorIsolateTest_RandomBitCorrelations29_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RandomNumberGeneratorIsolateTest_RandomBitCorrelations29_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithDefaultPlatformMixin::<Test>::v8_ctor_5a2f3(this as *mut WithDefaultPlatformMixin<Test>);
        (*this).base.base.vptr =
            &raw const RandomNumberGeneratorIsolateTest_RandomBitCorrelations29_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) { RandomBitCorrelation(29); }
}

pub static RandomNumberGeneratorIsolateTest_RandomBitCorrelations29_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_RandomNumberGeneratorIsolateTest_RandomBitCorrelations29_Test_test_info_() {
    *RandomNumberGeneratorIsolateTest_RandomBitCorrelations29_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_761c);
        <basic_string<i8>>::ctor_0(t_1.p(), c"RandomNumberGeneratorIsolateTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RandomBitCorrelations29".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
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
            GetTypeId_TestWithPlatform(),
            SuiteApiResolver::<WithDefaultPlatformMixin<Test>>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/base/utils/random-number-generator-unittest.cc".as_ptr(),
                402,
            ),
            SuiteApiResolver::<WithDefaultPlatformMixin<Test>>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/base/utils/random-number-generator-unittest.cc".as_ptr(),
                402,
            ),
            unique_ptr_761c::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<RandomNumberGeneratorIsolateTest_RandomBitCorrelations29_Test>,
                >(TestFactoryImpl::<
                    RandomNumberGeneratorIsolateTest_RandomBitCorrelations29_Test,
                >::internal_new_64923());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RandomNumberGeneratorIsolateTest_RandomBitCorrelations29_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithDefaultPlatformMixin::<Test>::v8_dtor_f9578(this as *mut WithDefaultPlatformMixin<Test>);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RandomNumberGeneratorIsolateTest_RandomBitCorrelations30_Test {
    pub base: WithDefaultPlatformMixin<Test>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RandomNumberGeneratorIsolateTest_RandomBitCorrelations30_Test_vtable {
    pub destroy: unsafe fn(*mut RandomNumberGeneratorIsolateTest_RandomBitCorrelations30_Test),
    pub delete: unsafe fn(*mut RandomNumberGeneratorIsolateTest_RandomBitCorrelations30_Test),
    pub SetUp: unsafe fn(*mut RandomNumberGeneratorIsolateTest_RandomBitCorrelations30_Test),
    pub TearDown: unsafe fn(*mut RandomNumberGeneratorIsolateTest_RandomBitCorrelations30_Test),
    pub TestBody: unsafe fn(*mut RandomNumberGeneratorIsolateTest_RandomBitCorrelations30_Test),
    pub Setup: unsafe fn(
        *mut RandomNumberGeneratorIsolateTest_RandomBitCorrelations30_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RandomNumberGeneratorIsolateTest_RandomBitCorrelations30_Test_VTABLE: rt::Const<(
    rt::VTable<RandomNumberGeneratorIsolateTest_RandomBitCorrelations30_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RandomNumberGeneratorIsolateTest_RandomBitCorrelations30_Test_vtable {
        destroy: RandomNumberGeneratorIsolateTest_RandomBitCorrelations30_Test::dtor,
        delete: |p0| unsafe {
            RandomNumberGeneratorIsolateTest_RandomBitCorrelations30_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RandomNumberGeneratorIsolateTest_RandomBitCorrelations30_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RandomNumberGeneratorIsolateTest_RandomBitCorrelations30_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithDefaultPlatformMixin::<Test>::v8_ctor_5a2f3(this as *mut WithDefaultPlatformMixin<Test>);
        (*this).base.base.vptr =
            &raw const RandomNumberGeneratorIsolateTest_RandomBitCorrelations30_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) { RandomBitCorrelation(30); }
}

pub static RandomNumberGeneratorIsolateTest_RandomBitCorrelations30_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_RandomNumberGeneratorIsolateTest_RandomBitCorrelations30_Test_test_info_() {
    *RandomNumberGeneratorIsolateTest_RandomBitCorrelations30_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_f1ea);
        <basic_string<i8>>::ctor_0(t_1.p(), c"RandomNumberGeneratorIsolateTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RandomBitCorrelations30".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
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
            GetTypeId_TestWithPlatform(),
            SuiteApiResolver::<WithDefaultPlatformMixin<Test>>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/base/utils/random-number-generator-unittest.cc".as_ptr(),
                403,
            ),
            SuiteApiResolver::<WithDefaultPlatformMixin<Test>>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/base/utils/random-number-generator-unittest.cc".as_ptr(),
                403,
            ),
            unique_ptr_f1ea::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<RandomNumberGeneratorIsolateTest_RandomBitCorrelations30_Test>,
                >(TestFactoryImpl::<
                    RandomNumberGeneratorIsolateTest_RandomBitCorrelations30_Test,
                >::internal_new_a752c());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RandomNumberGeneratorIsolateTest_RandomBitCorrelations30_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithDefaultPlatformMixin::<Test>::v8_dtor_f9578(this as *mut WithDefaultPlatformMixin<Test>);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RandomNumberGeneratorIsolateTest_RandomBitCorrelations31_Test {
    pub base: WithDefaultPlatformMixin<Test>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RandomNumberGeneratorIsolateTest_RandomBitCorrelations31_Test_vtable {
    pub destroy: unsafe fn(*mut RandomNumberGeneratorIsolateTest_RandomBitCorrelations31_Test),
    pub delete: unsafe fn(*mut RandomNumberGeneratorIsolateTest_RandomBitCorrelations31_Test),
    pub SetUp: unsafe fn(*mut RandomNumberGeneratorIsolateTest_RandomBitCorrelations31_Test),
    pub TearDown: unsafe fn(*mut RandomNumberGeneratorIsolateTest_RandomBitCorrelations31_Test),
    pub TestBody: unsafe fn(*mut RandomNumberGeneratorIsolateTest_RandomBitCorrelations31_Test),
    pub Setup: unsafe fn(
        *mut RandomNumberGeneratorIsolateTest_RandomBitCorrelations31_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RandomNumberGeneratorIsolateTest_RandomBitCorrelations31_Test_VTABLE: rt::Const<(
    rt::VTable<RandomNumberGeneratorIsolateTest_RandomBitCorrelations31_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RandomNumberGeneratorIsolateTest_RandomBitCorrelations31_Test_vtable {
        destroy: RandomNumberGeneratorIsolateTest_RandomBitCorrelations31_Test::dtor,
        delete: |p0| unsafe {
            RandomNumberGeneratorIsolateTest_RandomBitCorrelations31_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RandomNumberGeneratorIsolateTest_RandomBitCorrelations31_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RandomNumberGeneratorIsolateTest_RandomBitCorrelations31_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithDefaultPlatformMixin::<Test>::v8_ctor_5a2f3(this as *mut WithDefaultPlatformMixin<Test>);
        (*this).base.base.vptr =
            &raw const RandomNumberGeneratorIsolateTest_RandomBitCorrelations31_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) { RandomBitCorrelation(31); }
}

pub static RandomNumberGeneratorIsolateTest_RandomBitCorrelations31_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_RandomNumberGeneratorIsolateTest_RandomBitCorrelations31_Test_test_info_() {
    *RandomNumberGeneratorIsolateTest_RandomBitCorrelations31_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_4ae2);
        <basic_string<i8>>::ctor_0(t_1.p(), c"RandomNumberGeneratorIsolateTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RandomBitCorrelations31".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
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
            GetTypeId_TestWithPlatform(),
            SuiteApiResolver::<WithDefaultPlatformMixin<Test>>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/base/utils/random-number-generator-unittest.cc".as_ptr(),
                404,
            ),
            SuiteApiResolver::<WithDefaultPlatformMixin<Test>>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/base/utils/random-number-generator-unittest.cc".as_ptr(),
                404,
            ),
            unique_ptr_4ae2::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<RandomNumberGeneratorIsolateTest_RandomBitCorrelations31_Test>,
                >(TestFactoryImpl::<
                    RandomNumberGeneratorIsolateTest_RandomBitCorrelations31_Test,
                >::internal_new_df051());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RandomNumberGeneratorIsolateTest_RandomBitCorrelations31_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithDefaultPlatformMixin::<Test>::v8_dtor_f9578(this as *mut WithDefaultPlatformMixin<Test>);
    }
}
