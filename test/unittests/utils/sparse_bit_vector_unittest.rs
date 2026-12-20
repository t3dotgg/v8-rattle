// Copyright 2022 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/utils/sparse-bit-vector-unittest.cc

use crate::lib::__memory::allocator::allocator_i8;
use crate::lib::string::string;
use crate::lib::string_view::string_view;
use crate::src::common::globals::kMaxInt;
use crate::src::copies::lib::__vector::vector::vector_i32;
use crate::src::utils::sparse_bit_vector::SparseBitVector;
use crate::src::zone::zone::Zone;
use crate::test_::unittests::copies::lib::__memory::unique_ptr::{
    __Cr_unique_ptr_3e66_83e66, make_unique_1cbd, make_unique_2707, make_unique_6c32, make_unique_c3fb,
    unique_ptr_173c, unique_ptr_2f51, unique_ptr_a36a,
};
use crate::test_::unittests::copies::third_party::googletest::src::googlemock::include::gmock::gmock_matchers::{
    ElementsAre_i32, ElementsAre_i32_i32, ElementsAre_i32_i32_i32, ElementsAre_i32_i32_i32_i32,
    ElementsAre_i32_i32_i32_i32_i32_i32, MakePredicateFormatterFromMatcher_1d67,
    MakePredicateFormatterFromMatcher_236f, MakePredicateFormatterFromMatcher_66a8,
    MakePredicateFormatterFromMatcher_ElementsAreMatcher_tuple_i32,
    MakePredicateFormatterFromMatcher_ElementsAreMatcher_tuple_i32_i32, PredicateFormatterFromMatcher_4e45,
    PredicateFormatterFromMatcher_744d, PredicateFormatterFromMatcher_ElementsAreMatcher_tuple_i32,
    PredicateFormatterFromMatcher_ElementsAreMatcher_tuple_i32_i32, PredicateFormatterFromMatcher_fe48,
};
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::gtest::{
    CmpHelperGT_usize_u32, CmpHelperGT_usize_usize,
};
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    GetTypeId_SparseBitVectorTest, SuiteApiResolver_SparseBitVectorTest,
};
use crate::test_::unittests::test_utils::TestWithZone;
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    AssertHelper, EqHelper, Test, TestInfo, Test_Setup_should_be_spelled_SetUp,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::{
    AssertionResult, AssertionResultExpectation,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_test_part::TestPartResult;
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, TestFactoryBase,
};
use crate::third_party::googletest::src::googletest::src::gtest::{GetBoolAssertionFailureMessage, MakeAndRegisterTestInfo};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SparseBitVectorBuilder {
    pub vector_: SparseBitVector,
}

impl SparseBitVectorBuilder {
    #[inline]
    pub unsafe fn new(zone: *mut Zone) -> Self { Self { vector_: SparseBitVector::new(zone) } }

    #[inline]
    pub unsafe fn Add_i32_i32_i32_i32_i32_i32_i32(
        this: *mut Self,
        values: i32,
        values_2: i32,
        values_3: i32,
        values_4: i32,
        values_5: i32,
        values_6: i32,
        values_7: i32,
    ) -> *mut Self {
        SparseBitVector::Add(&raw mut (*this).vector_, values);
        SparseBitVector::Add(&raw mut (*this).vector_, values_2);
        SparseBitVector::Add(&raw mut (*this).vector_, values_3);
        SparseBitVector::Add(&raw mut (*this).vector_, values_4);
        SparseBitVector::Add(&raw mut (*this).vector_, values_5);
        SparseBitVector::Add(&raw mut (*this).vector_, values_6);
        SparseBitVector::Add(&raw mut (*this).vector_, values_7);
        this
    }

    #[inline]
    pub unsafe fn Add_i32_i32_i32_i32_i32_i32(
        this: *mut Self,
        values: i32,
        values_2: i32,
        values_3: i32,
        values_4: i32,
        values_5: i32,
        values_6: i32,
    ) -> *mut Self {
        SparseBitVector::Add(&raw mut (*this).vector_, values);
        SparseBitVector::Add(&raw mut (*this).vector_, values_2);
        SparseBitVector::Add(&raw mut (*this).vector_, values_3);
        SparseBitVector::Add(&raw mut (*this).vector_, values_4);
        SparseBitVector::Add(&raw mut (*this).vector_, values_5);
        SparseBitVector::Add(&raw mut (*this).vector_, values_6);
        this
    }

    #[inline]
    pub unsafe fn Add_i32_i32_i32_i32(
        this: *mut Self,
        values: i32,
        values_2: i32,
        values_3: i32,
        values_4: i32,
    ) -> *mut Self {
        SparseBitVector::Add(&raw mut (*this).vector_, values);
        SparseBitVector::Add(&raw mut (*this).vector_, values_2);
        SparseBitVector::Add(&raw mut (*this).vector_, values_3);
        SparseBitVector::Add(&raw mut (*this).vector_, values_4);
        this
    }

    #[inline]
    pub unsafe fn Add_i32_i32_i32(this: *mut Self, values: i32, values_2: i32, values_3: i32) -> *mut Self {
        SparseBitVector::Add(&raw mut (*this).vector_, values);
        SparseBitVector::Add(&raw mut (*this).vector_, values_2);
        SparseBitVector::Add(&raw mut (*this).vector_, values_3);
        this
    }

    #[inline]
    pub unsafe fn Remove_i32(this: *mut Self, values: i32) -> *mut Self {
        SparseBitVector::Remove(&raw mut (*this).vector_, values);
        this
    }

    #[inline]
    pub unsafe fn ToStdVector(ret: *mut vector_i32, this: *const Self) {
        vector_i32::ctor_Iterator__0(
            ret,
            SparseBitVector::begin(&raw const (*this).vector_),
            SparseBitVector::end(&raw const (*this).vector_),
        );
    }

    #[inline]
    pub unsafe fn get(this: *mut Self) -> SparseBitVector { (*this).vector_ }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SparseBitVectorTest {
    pub base: TestWithZone,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SparseBitVectorTest_vtable {
    pub destroy: unsafe fn(*mut SparseBitVectorTest),
    pub delete: unsafe fn(*mut SparseBitVectorTest),
    pub SetUp: unsafe fn(*mut SparseBitVectorTest),
    pub TearDown: unsafe fn(*mut SparseBitVectorTest),
    pub TestBody: unsafe fn(*mut SparseBitVectorTest),
    pub Setup: unsafe fn(*mut SparseBitVectorTest) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static SparseBitVectorTest_VTABLE: rt::Const<(rt::VTable<SparseBitVectorTest_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: SparseBitVectorTest_vtable {
            destroy: SparseBitVectorTest::dtor,
            delete: |p0| unsafe {
                SparseBitVectorTest::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
            TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
            TestBody: |p0| rt::pure_virtual(),
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        },
    },));

impl SparseBitVectorTest {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        TestWithZone::ctor(this as *mut TestWithZone);
        *(this as *mut *const rt::Table) = &raw const SparseBitVectorTest_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { TestWithZone::dtor(this as *mut TestWithZone); }

    #[inline]
    pub unsafe fn B(this: *mut Self) -> SparseBitVectorBuilder {
        SparseBitVectorBuilder::new(TestWithZone::zone(this as *mut TestWithZone))
    }

    #[inline]
    pub unsafe fn Make_i32_i32_i32_i32(
        this: *mut Self,
        values: i32,
        values_2: i32,
        values_3: i32,
        values_4: i32,
    ) -> SparseBitVector {
        SparseBitVectorBuilder::get(SparseBitVectorBuilder::Add_i32_i32_i32_i32(
            &mut Self::B(this),
            values,
            values_2,
            values_3,
            values_4,
        ))
    }

    #[inline]
    pub unsafe fn Make_i32_i32_i32(this: *mut Self, values: i32, values_2: i32, values_3: i32) -> SparseBitVector {
        SparseBitVectorBuilder::get(SparseBitVectorBuilder::Add_i32_i32_i32(
            &mut Self::B(this),
            values,
            values_2,
            values_3,
        ))
    }

    #[inline]
    pub unsafe fn VectorOf_i32_i32_i32_i32_i32_i32_i32(
        ret: *mut vector_i32,
        this: *mut Self,
        values: i32,
        values_2: i32,
        values_3: i32,
        values_4: i32,
        values_5: i32,
        values_6: i32,
        values_7: i32,
    ) {
        SparseBitVectorBuilder::ToStdVector(
            ret,
            SparseBitVectorBuilder::Add_i32_i32_i32_i32_i32_i32_i32(
                &mut Self::B(this),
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
    pub unsafe fn VectorOf_i32_i32_i32_i32_i32_i32(
        ret: *mut vector_i32,
        this: *mut Self,
        values: i32,
        values_2: i32,
        values_3: i32,
        values_4: i32,
        values_5: i32,
        values_6: i32,
    ) {
        SparseBitVectorBuilder::ToStdVector(
            ret,
            SparseBitVectorBuilder::Add_i32_i32_i32_i32_i32_i32(
                &mut Self::B(this),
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
    pub unsafe fn VectorOf_i32_i32_i32_i32(
        ret: *mut vector_i32,
        this: *mut Self,
        values: i32,
        values_2: i32,
        values_3: i32,
        values_4: i32,
    ) {
        SparseBitVectorBuilder::ToStdVector(
            ret,
            SparseBitVectorBuilder::Add_i32_i32_i32_i32(&mut Self::B(this), values, values_2, values_3, values_4),
        );
    }

    #[inline]
    pub unsafe fn VectorOf_i32_i32_i32(
        ret: *mut vector_i32,
        this: *mut Self,
        values: i32,
        values_2: i32,
        values_3: i32,
    ) {
        SparseBitVectorBuilder::ToStdVector(
            ret,
            SparseBitVectorBuilder::Add_i32_i32_i32(&mut Self::B(this), values, values_2, values_3),
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SparseBitVectorTest_ConstructionAndIteration_Test {
    pub base: SparseBitVectorTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SparseBitVectorTest_ConstructionAndIteration_Test_vtable {
    pub destroy: unsafe fn(*mut SparseBitVectorTest_ConstructionAndIteration_Test),
    pub delete: unsafe fn(*mut SparseBitVectorTest_ConstructionAndIteration_Test),
    pub SetUp: unsafe fn(*mut SparseBitVectorTest_ConstructionAndIteration_Test),
    pub TearDown: unsafe fn(*mut SparseBitVectorTest_ConstructionAndIteration_Test),
    pub TestBody: unsafe fn(*mut SparseBitVectorTest_ConstructionAndIteration_Test),
    pub Setup:
        unsafe fn(*mut SparseBitVectorTest_ConstructionAndIteration_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static SparseBitVectorTest_ConstructionAndIteration_Test_VTABLE: rt::Const<(
    rt::VTable<SparseBitVectorTest_ConstructionAndIteration_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: SparseBitVectorTest_ConstructionAndIteration_Test_vtable {
        destroy: SparseBitVectorTest_ConstructionAndIteration_Test::dtor,
        delete: |p0| unsafe {
            SparseBitVectorTest_ConstructionAndIteration_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: SparseBitVectorTest_ConstructionAndIteration_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl SparseBitVectorTest_ConstructionAndIteration_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        SparseBitVectorTest::ctor(this as *mut SparseBitVectorTest);
        *(this as *mut *const rt::Table) =
            &raw const SparseBitVectorTest_ConstructionAndIteration_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::temp!(t_1, vector_i32);
                PredicateFormatterFromMatcher_fe48::call_vector_i32(
                    &raw mut gtest_ar,
                    &MakePredicateFormatterFromMatcher_1d67(ElementsAre_i32_i32_i32(0, 2, 4)),
                    c"VectorOf(0, 2, 4)".as_ptr(),
                    {
                        SparseBitVectorTest::VectorOf_i32_i32_i32(t_1.p(), this as *mut SparseBitVectorTest, 0, 2, 4);
                        t_1.live()
                    },
                );
            }
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_2, Message);
                    rt::temp!(t_4, AssertHelper);
                    Message::ctor(t_2.p());
                    let a_3 = t_2.live() as *const Message;
                    AssertHelper::ctor(
                        t_4.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/utils/sparse-bit-vector-unittest.cc".as_ptr(),
                        63,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_4.live(), a_3);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::temp!(t_5, vector_i32);
                PredicateFormatterFromMatcher_4e45::call_vector_i32(
                    &raw mut gtest_ar,
                    &MakePredicateFormatterFromMatcher_66a8(ElementsAre_i32_i32_i32_i32(2000, 6000, 8000, 10000)),
                    c"VectorOf(2000, 8000, 6000, 10000)".as_ptr(),
                    {
                        SparseBitVectorTest::VectorOf_i32_i32_i32_i32(
                            t_5.p(),
                            this as *mut SparseBitVectorTest,
                            2000,
                            8000,
                            6000,
                            10000,
                        );
                        t_5.live()
                    },
                );
            }
            let _gtest_ar_2 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_6, Message);
                    rt::temp!(t_8, AssertHelper);
                    Message::ctor(t_6.p());
                    let a_7 = t_6.live() as *const Message;
                    AssertHelper::ctor(
                        t_8.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/utils/sparse-bit-vector-unittest.cc".as_ptr(),
                        65,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_8.live(), a_7);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::temp!(t_9, vector_i32);
                PredicateFormatterFromMatcher_fe48::call_vector_i32(
                    &raw mut gtest_ar,
                    &MakePredicateFormatterFromMatcher_1d67(ElementsAre_i32_i32_i32(0, 2, 4)),
                    c"VectorOf(0, 2, 2, 0, 4, 2, 4)".as_ptr(),
                    {
                        SparseBitVectorTest::VectorOf_i32_i32_i32_i32_i32_i32_i32(
                            t_9.p(),
                            this as *mut SparseBitVectorTest,
                            0,
                            2,
                            2,
                            0,
                            4,
                            2,
                            4,
                        );
                        t_9.live()
                    },
                );
            }
            let _gtest_ar_3 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_10, Message);
                    rt::temp!(t_12, AssertHelper);
                    Message::ctor(t_10.p());
                    let a_11 = t_10.live() as *const Message;
                    AssertHelper::ctor(
                        t_12.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/utils/sparse-bit-vector-unittest.cc".as_ptr(),
                        66,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_12.live(), a_11);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::temp!(t_13, vector_i32);
                PredicateFormatterFromMatcher_744d::call_vector_i32(
                    &raw mut gtest_ar,
                    &MakePredicateFormatterFromMatcher_236f(ElementsAre_i32_i32_i32_i32_i32_i32(
                        7, 15, 31, 63, 127, 255,
                    )),
                    c"VectorOf(7, 15, 31, 63, 127, 255)".as_ptr(),
                    {
                        SparseBitVectorTest::VectorOf_i32_i32_i32_i32_i32_i32(
                            t_13.p(),
                            this as *mut SparseBitVectorTest,
                            7,
                            15,
                            31,
                            63,
                            127,
                            255,
                        );
                        t_13.live()
                    },
                );
            }
            let _gtest_ar_4 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_14, Message);
                    rt::temp!(t_16, AssertHelper);
                    Message::ctor(t_14.p());
                    let a_15 = t_14.live() as *const Message;
                    AssertHelper::ctor(
                        t_16.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/utils/sparse-bit-vector-unittest.cc".as_ptr(),
                        68,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_16.live(), a_15);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::temp!(t_17, vector_i32);
                PredicateFormatterFromMatcher_744d::call_vector_i32(
                    &raw mut gtest_ar,
                    &MakePredicateFormatterFromMatcher_236f(ElementsAre_i32_i32_i32_i32_i32_i32(
                        7, 15, 31, 63, 127, 255,
                    )),
                    c"VectorOf(255, 127, 63, 31, 15, 7)".as_ptr(),
                    {
                        SparseBitVectorTest::VectorOf_i32_i32_i32_i32_i32_i32(
                            t_17.p(),
                            this as *mut SparseBitVectorTest,
                            255,
                            127,
                            63,
                            31,
                            15,
                            7,
                        );
                        t_17.live()
                    },
                );
            }
            let _gtest_ar_5 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_18, Message);
                    rt::temp!(t_20, AssertHelper);
                    Message::ctor(t_18.p());
                    let a_19 = t_18.live() as *const Message;
                    AssertHelper::ctor(
                        t_20.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/utils/sparse-bit-vector-unittest.cc".as_ptr(),
                        70,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_20.live(), a_19);
                }
            }
        }
    }
}

pub static SparseBitVectorTest_ConstructionAndIteration_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_SparseBitVectorTest_ConstructionAndIteration_Test_test_info_() {
    *SparseBitVectorTest_ConstructionAndIteration_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_a36a);
        string::ctor_0(t_1.p(), c"SparseBitVectorTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"ConstructionAndIteration".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/utils/sparse-bit-vector-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    62,
                );
                t_2.live()
            },
            GetTypeId_SparseBitVectorTest(),
            SuiteApiResolver_SparseBitVectorTest::GetSetUpCaseOrSuite(
                c"../../test/unittests/utils/sparse-bit-vector-unittest.cc".as_ptr(),
                62,
            ),
            SuiteApiResolver_SparseBitVectorTest::GetTearDownCaseOrSuite(
                c"../../test/unittests/utils/sparse-bit-vector-unittest.cc".as_ptr(),
                62,
            ),
            unique_ptr_a36a::release({
                *t_4.p() = make_unique_6c32();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl SparseBitVectorTest_ConstructionAndIteration_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { SparseBitVectorTest::dtor(this as *mut SparseBitVectorTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SparseBitVectorTest_Contains_Test {
    pub base: SparseBitVectorTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SparseBitVectorTest_Contains_Test_vtable {
    pub destroy: unsafe fn(*mut SparseBitVectorTest_Contains_Test),
    pub delete: unsafe fn(*mut SparseBitVectorTest_Contains_Test),
    pub SetUp: unsafe fn(*mut SparseBitVectorTest_Contains_Test),
    pub TearDown: unsafe fn(*mut SparseBitVectorTest_Contains_Test),
    pub TestBody: unsafe fn(*mut SparseBitVectorTest_Contains_Test),
    pub Setup: unsafe fn(*mut SparseBitVectorTest_Contains_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static SparseBitVectorTest_Contains_Test_VTABLE: rt::Const<
    (rt::VTable<SparseBitVectorTest_Contains_Test_vtable>,),
> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: SparseBitVectorTest_Contains_Test_vtable {
        destroy: SparseBitVectorTest_Contains_Test::dtor,
        delete: |p0| unsafe {
            SparseBitVectorTest_Contains_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: SparseBitVectorTest_Contains_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl SparseBitVectorTest_Contains_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        SparseBitVectorTest::ctor(this as *mut SparseBitVectorTest);
        *(this as *mut *const rt::Table) =
            &raw const SparseBitVectorTest_Contains_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(SparseBitVector::Contains(
                    &SparseBitVectorTest::Make_i32_i32_i32(this as *mut SparseBitVectorTest, 0, 2, 4),
                    0,
                )),
                expected_result: true,
            };
            let _gtest_are_ = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_1, Message);
                    rt::temp!(t_4, string);
                    rt::temp!(t_3, AssertHelper);
                    Message::ctor(t_1.p());
                    let a_2 = t_1.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_3.p(),
                        TestPartResult::kNonFatalFailure,
                        string_view {
                            __data_: c"../../test/unittests/utils/sparse-bit-vector-unittest.cc".as_ptr(),
                            __size_: 56,
                        },
                        74,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_4.p(),
                                &raw const gtest_are_.assertion_result,
                                c"Make(0, 2, 4).Contains(0)".as_ptr(),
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
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(SparseBitVector::Contains(
                    &SparseBitVectorTest::Make_i32_i32_i32(this as *mut SparseBitVectorTest, 0, 2, 4),
                    1,
                )),
                expected_result: false,
            };
            let _gtest_are__2 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_5, Message);
                    rt::temp!(t_8, string);
                    rt::temp!(t_7, AssertHelper);
                    Message::ctor(t_5.p());
                    let a_6 = t_5.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_7.p(),
                        TestPartResult::kNonFatalFailure,
                        string_view {
                            __data_: c"../../test/unittests/utils/sparse-bit-vector-unittest.cc".as_ptr(),
                            __size_: 56,
                        },
                        75,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_8.p(),
                                &raw const gtest_are_.assertion_result,
                                c"Make(0, 2, 4).Contains(1)".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_8.live()
                        }),
                    );
                    AssertHelper::op_assign(t_7.live(), a_6);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(SparseBitVector::Contains(
                    &SparseBitVectorTest::Make_i32_i32_i32(this as *mut SparseBitVectorTest, 0, 2, 4),
                    2,
                )),
                expected_result: true,
            };
            let _gtest_are__3 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_9, Message);
                    rt::temp!(t_12, string);
                    rt::temp!(t_11, AssertHelper);
                    Message::ctor(t_9.p());
                    let a_10 = t_9.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_11.p(),
                        TestPartResult::kNonFatalFailure,
                        string_view {
                            __data_: c"../../test/unittests/utils/sparse-bit-vector-unittest.cc".as_ptr(),
                            __size_: 56,
                        },
                        76,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_12.p(),
                                &raw const gtest_are_.assertion_result,
                                c"Make(0, 2, 4).Contains(2)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_12.live()
                        }),
                    );
                    AssertHelper::op_assign(t_11.live(), a_10);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(SparseBitVector::Contains(
                    &SparseBitVectorTest::Make_i32_i32_i32(this as *mut SparseBitVectorTest, 0, 2, 4),
                    3,
                )),
                expected_result: false,
            };
            let _gtest_are__4 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_13, Message);
                    rt::temp!(t_16, string);
                    rt::temp!(t_15, AssertHelper);
                    Message::ctor(t_13.p());
                    let a_14 = t_13.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_15.p(),
                        TestPartResult::kNonFatalFailure,
                        string_view {
                            __data_: c"../../test/unittests/utils/sparse-bit-vector-unittest.cc".as_ptr(),
                            __size_: 56,
                        },
                        77,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_16.p(),
                                &raw const gtest_are_.assertion_result,
                                c"Make(0, 2, 4).Contains(3)".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_16.live()
                        }),
                    );
                    AssertHelper::op_assign(t_15.live(), a_14);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(SparseBitVector::Contains(
                    &SparseBitVectorTest::Make_i32_i32_i32(this as *mut SparseBitVectorTest, 0, 2, 4),
                    4,
                )),
                expected_result: true,
            };
            let _gtest_are__5 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_17, Message);
                    rt::temp!(t_20, string);
                    rt::temp!(t_19, AssertHelper);
                    Message::ctor(t_17.p());
                    let a_18 = t_17.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_19.p(),
                        TestPartResult::kNonFatalFailure,
                        string_view {
                            __data_: c"../../test/unittests/utils/sparse-bit-vector-unittest.cc".as_ptr(),
                            __size_: 56,
                        },
                        78,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_20.p(),
                                &raw const gtest_are_.assertion_result,
                                c"Make(0, 2, 4).Contains(4)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_20.live()
                        }),
                    );
                    AssertHelper::op_assign(t_19.live(), a_18);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(SparseBitVector::Contains(
                    &SparseBitVectorTest::Make_i32_i32_i32_i32(
                        this as *mut SparseBitVectorTest,
                        2000,
                        8000,
                        6000,
                        10000,
                    ),
                    6000,
                )),
                expected_result: true,
            };
            let _gtest_are__6 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_21, Message);
                    rt::temp!(t_24, string);
                    rt::temp!(t_23, AssertHelper);
                    Message::ctor(t_21.p());
                    let a_22 = t_21.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_23.p(),
                        TestPartResult::kNonFatalFailure,
                        string_view {
                            __data_: c"../../test/unittests/utils/sparse-bit-vector-unittest.cc".as_ptr(),
                            __size_: 56,
                        },
                        79,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_24.p(),
                                &raw const gtest_are_.assertion_result,
                                c"Make(2000, 8000, 6000, 10000).Contains(6000)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_24.live()
                        }),
                    );
                    AssertHelper::op_assign(t_23.live(), a_22);
                }
            }
        }
    }
}

pub static SparseBitVectorTest_Contains_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_SparseBitVectorTest_Contains_Test_test_info_() {
    *SparseBitVectorTest_Contains_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_173c);
        string::ctor_0(t_1.p(), c"SparseBitVectorTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"Contains".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/utils/sparse-bit-vector-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    73,
                );
                t_2.live()
            },
            GetTypeId_SparseBitVectorTest(),
            SuiteApiResolver_SparseBitVectorTest::GetSetUpCaseOrSuite(
                c"../../test/unittests/utils/sparse-bit-vector-unittest.cc".as_ptr(),
                73,
            ),
            SuiteApiResolver_SparseBitVectorTest::GetTearDownCaseOrSuite(
                c"../../test/unittests/utils/sparse-bit-vector-unittest.cc".as_ptr(),
                73,
            ),
            unique_ptr_173c::release({
                *t_4.p() = make_unique_c3fb();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl SparseBitVectorTest_Contains_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { SparseBitVectorTest::dtor(this as *mut SparseBitVectorTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SparseBitVectorTest_Remove_Test {
    pub base: SparseBitVectorTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SparseBitVectorTest_Remove_Test_vtable {
    pub destroy: unsafe fn(*mut SparseBitVectorTest_Remove_Test),
    pub delete: unsafe fn(*mut SparseBitVectorTest_Remove_Test),
    pub SetUp: unsafe fn(*mut SparseBitVectorTest_Remove_Test),
    pub TearDown: unsafe fn(*mut SparseBitVectorTest_Remove_Test),
    pub TestBody: unsafe fn(*mut SparseBitVectorTest_Remove_Test),
    pub Setup: unsafe fn(*mut SparseBitVectorTest_Remove_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static SparseBitVectorTest_Remove_Test_VTABLE: rt::Const<(rt::VTable<SparseBitVectorTest_Remove_Test_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: SparseBitVectorTest_Remove_Test_vtable {
            destroy: SparseBitVectorTest_Remove_Test::dtor,
            delete: |p0| unsafe {
                SparseBitVectorTest_Remove_Test::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
            TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
            TestBody: SparseBitVectorTest_Remove_Test::TestBody,
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        },
    },));

impl SparseBitVectorTest_Remove_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        SparseBitVectorTest::ctor(this as *mut SparseBitVectorTest);
        *(this as *mut *const rt::Table) =
            &raw const SparseBitVectorTest_Remove_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                let mut t_2 = rt::room!(SparseBitVectorBuilder);
                rt::temp!(t_1, vector_i32);
                PredicateFormatterFromMatcher_ElementsAreMatcher_tuple_i32_i32::call_vector_i32(
                    &raw mut gtest_ar,
                    &MakePredicateFormatterFromMatcher_ElementsAreMatcher_tuple_i32_i32(ElementsAre_i32_i32(2, 4)),
                    c"B().Add(0, 2, 4).Remove(0).ToStdVector()".as_ptr(),
                    {
                        SparseBitVectorBuilder::ToStdVector(
                            t_1.p(),
                            SparseBitVectorBuilder::Remove_i32(
                                SparseBitVectorBuilder::Add_i32_i32_i32(
                                    {
                                        t_2 = SparseBitVectorTest::B(this as *mut SparseBitVectorTest);
                                        &raw mut t_2
                                    },
                                    0,
                                    2,
                                    4,
                                ),
                                0,
                            ),
                        );
                        t_1.live()
                    },
                );
            }
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_3, Message);
                    rt::temp!(t_5, AssertHelper);
                    Message::ctor(t_3.p());
                    let a_4 = t_3.live() as *const Message;
                    AssertHelper::ctor(
                        t_5.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/utils/sparse-bit-vector-unittest.cc".as_ptr(),
                        83,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_5.live(), a_4);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                let mut t_7 = rt::room!(SparseBitVectorBuilder);
                rt::temp!(t_6, vector_i32);
                PredicateFormatterFromMatcher_fe48::call_vector_i32(
                    &raw mut gtest_ar,
                    &MakePredicateFormatterFromMatcher_1d67(ElementsAre_i32_i32_i32(0, 2, 4)),
                    c"B().Add(0, 2, 4).Remove(1).ToStdVector()".as_ptr(),
                    {
                        SparseBitVectorBuilder::ToStdVector(
                            t_6.p(),
                            SparseBitVectorBuilder::Remove_i32(
                                SparseBitVectorBuilder::Add_i32_i32_i32(
                                    {
                                        t_7 = SparseBitVectorTest::B(this as *mut SparseBitVectorTest);
                                        &raw mut t_7
                                    },
                                    0,
                                    2,
                                    4,
                                ),
                                1,
                            ),
                        );
                        t_6.live()
                    },
                );
            }
            let _gtest_ar_2 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_8, Message);
                    rt::temp!(t_10, AssertHelper);
                    Message::ctor(t_8.p());
                    let a_9 = t_8.live() as *const Message;
                    AssertHelper::ctor(
                        t_10.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/utils/sparse-bit-vector-unittest.cc".as_ptr(),
                        84,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_10.live(), a_9);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                let mut t_12 = rt::room!(SparseBitVectorBuilder);
                rt::temp!(t_11, vector_i32);
                PredicateFormatterFromMatcher_ElementsAreMatcher_tuple_i32_i32::call_vector_i32(
                    &raw mut gtest_ar,
                    &MakePredicateFormatterFromMatcher_ElementsAreMatcher_tuple_i32_i32(ElementsAre_i32_i32(0, 4)),
                    c"B().Add(0, 2, 4).Remove(2).ToStdVector()".as_ptr(),
                    {
                        SparseBitVectorBuilder::ToStdVector(
                            t_11.p(),
                            SparseBitVectorBuilder::Remove_i32(
                                SparseBitVectorBuilder::Add_i32_i32_i32(
                                    {
                                        t_12 = SparseBitVectorTest::B(this as *mut SparseBitVectorTest);
                                        &raw mut t_12
                                    },
                                    0,
                                    2,
                                    4,
                                ),
                                2,
                            ),
                        );
                        t_11.live()
                    },
                );
            }
            let _gtest_ar_3 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_13, Message);
                    rt::temp!(t_15, AssertHelper);
                    Message::ctor(t_13.p());
                    let a_14 = t_13.live() as *const Message;
                    AssertHelper::ctor(
                        t_15.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/utils/sparse-bit-vector-unittest.cc".as_ptr(),
                        85,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_15.live(), a_14);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                let mut t_17 = rt::room!(SparseBitVectorBuilder);
                rt::temp!(t_16, vector_i32);
                PredicateFormatterFromMatcher_fe48::call_vector_i32(
                    &raw mut gtest_ar,
                    &MakePredicateFormatterFromMatcher_1d67(ElementsAre_i32_i32_i32(0, 2, 4)),
                    c"B().Add(0, 2, 4).Remove(3).ToStdVector()".as_ptr(),
                    {
                        SparseBitVectorBuilder::ToStdVector(
                            t_16.p(),
                            SparseBitVectorBuilder::Remove_i32(
                                SparseBitVectorBuilder::Add_i32_i32_i32(
                                    {
                                        t_17 = SparseBitVectorTest::B(this as *mut SparseBitVectorTest);
                                        &raw mut t_17
                                    },
                                    0,
                                    2,
                                    4,
                                ),
                                3,
                            ),
                        );
                        t_16.live()
                    },
                );
            }
            let _gtest_ar_4 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_18, Message);
                    rt::temp!(t_20, AssertHelper);
                    Message::ctor(t_18.p());
                    let a_19 = t_18.live() as *const Message;
                    AssertHelper::ctor(
                        t_20.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/utils/sparse-bit-vector-unittest.cc".as_ptr(),
                        86,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_20.live(), a_19);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                let mut t_22 = rt::room!(SparseBitVectorBuilder);
                rt::temp!(t_21, vector_i32);
                PredicateFormatterFromMatcher_ElementsAreMatcher_tuple_i32_i32::call_vector_i32(
                    &raw mut gtest_ar,
                    &MakePredicateFormatterFromMatcher_ElementsAreMatcher_tuple_i32_i32(ElementsAre_i32_i32(0, 2)),
                    c"B().Add(0, 2, 4).Remove(4).ToStdVector()".as_ptr(),
                    {
                        SparseBitVectorBuilder::ToStdVector(
                            t_21.p(),
                            SparseBitVectorBuilder::Remove_i32(
                                SparseBitVectorBuilder::Add_i32_i32_i32(
                                    {
                                        t_22 = SparseBitVectorTest::B(this as *mut SparseBitVectorTest);
                                        &raw mut t_22
                                    },
                                    0,
                                    2,
                                    4,
                                ),
                                4,
                            ),
                        );
                        t_21.live()
                    },
                );
            }
            let _gtest_ar_5 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_23, Message);
                    rt::temp!(t_25, AssertHelper);
                    Message::ctor(t_23.p());
                    let a_24 = t_23.live() as *const Message;
                    AssertHelper::ctor(
                        t_25.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/utils/sparse-bit-vector-unittest.cc".as_ptr(),
                        87,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_25.live(), a_24);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                let mut t_27 = rt::room!(SparseBitVectorBuilder);
                rt::temp!(t_26, vector_i32);
                PredicateFormatterFromMatcher_fe48::call_vector_i32(
                    &raw mut gtest_ar,
                    &MakePredicateFormatterFromMatcher_1d67(ElementsAre_i32_i32_i32(2000, 6000, 8000)),
                    c"B().Add(2000, 8000, 6000).Remove(kMaxInt).ToStdVector()".as_ptr(),
                    {
                        SparseBitVectorBuilder::ToStdVector(
                            t_26.p(),
                            SparseBitVectorBuilder::Remove_i32(
                                SparseBitVectorBuilder::Add_i32_i32_i32(
                                    {
                                        t_27 = SparseBitVectorTest::B(this as *mut SparseBitVectorTest);
                                        &raw mut t_27
                                    },
                                    2000,
                                    8000,
                                    6000,
                                ),
                                kMaxInt,
                            ),
                        );
                        t_26.live()
                    },
                );
            }
            let _gtest_ar_6 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_28, Message);
                    rt::temp!(t_30, AssertHelper);
                    Message::ctor(t_28.p());
                    let a_29 = t_28.live() as *const Message;
                    AssertHelper::ctor(
                        t_30.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/utils/sparse-bit-vector-unittest.cc".as_ptr(),
                        89,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_30.live(), a_29);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                let mut t_32 = rt::room!(SparseBitVectorBuilder);
                rt::temp!(t_31, vector_i32);
                PredicateFormatterFromMatcher_ElementsAreMatcher_tuple_i32_i32::call_vector_i32(
                    &raw mut gtest_ar,
                    &MakePredicateFormatterFromMatcher_ElementsAreMatcher_tuple_i32_i32(ElementsAre_i32_i32(
                        2000, 6000,
                    )),
                    c"B().Add(2000, 8000, 6000).Remove(8000).ToStdVector()".as_ptr(),
                    {
                        SparseBitVectorBuilder::ToStdVector(
                            t_31.p(),
                            SparseBitVectorBuilder::Remove_i32(
                                SparseBitVectorBuilder::Add_i32_i32_i32(
                                    {
                                        t_32 = SparseBitVectorTest::B(this as *mut SparseBitVectorTest);
                                        &raw mut t_32
                                    },
                                    2000,
                                    8000,
                                    6000,
                                ),
                                8000,
                            ),
                        );
                        t_31.live()
                    },
                );
            }
            let _gtest_ar_7 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_33, Message);
                    rt::temp!(t_35, AssertHelper);
                    Message::ctor(t_33.p());
                    let a_34 = t_33.live() as *const Message;
                    AssertHelper::ctor(
                        t_35.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/utils/sparse-bit-vector-unittest.cc".as_ptr(),
                        91,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_35.live(), a_34);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                let mut t_37 = rt::room!(SparseBitVectorBuilder);
                rt::temp!(t_36, vector_i32);
                PredicateFormatterFromMatcher_ElementsAreMatcher_tuple_i32_i32::call_vector_i32(
                    &raw mut gtest_ar,
                    &MakePredicateFormatterFromMatcher_ElementsAreMatcher_tuple_i32_i32(ElementsAre_i32_i32(
                        6000, 8000,
                    )),
                    c"B().Add(2000, 8000, 6000).Remove(2000).ToStdVector()".as_ptr(),
                    {
                        SparseBitVectorBuilder::ToStdVector(
                            t_36.p(),
                            SparseBitVectorBuilder::Remove_i32(
                                SparseBitVectorBuilder::Add_i32_i32_i32(
                                    {
                                        t_37 = SparseBitVectorTest::B(this as *mut SparseBitVectorTest);
                                        &raw mut t_37
                                    },
                                    2000,
                                    8000,
                                    6000,
                                ),
                                2000,
                            ),
                        );
                        t_36.live()
                    },
                );
            }
            let _gtest_ar_8 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_38, Message);
                    rt::temp!(t_40, AssertHelper);
                    Message::ctor(t_38.p());
                    let a_39 = t_38.live() as *const Message;
                    AssertHelper::ctor(
                        t_40.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/utils/sparse-bit-vector-unittest.cc".as_ptr(),
                        93,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_40.live(), a_39);
                }
            }
        }
    }
}

pub static SparseBitVectorTest_Remove_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_SparseBitVectorTest_Remove_Test_test_info_() {
    *SparseBitVectorTest_Remove_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, __Cr_unique_ptr_3e66_83e66);
        string::ctor_0(t_1.p(), c"SparseBitVectorTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"Remove".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/utils/sparse-bit-vector-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    82,
                );
                t_2.live()
            },
            GetTypeId_SparseBitVectorTest(),
            SuiteApiResolver_SparseBitVectorTest::GetSetUpCaseOrSuite(
                c"../../test/unittests/utils/sparse-bit-vector-unittest.cc".as_ptr(),
                82,
            ),
            SuiteApiResolver_SparseBitVectorTest::GetTearDownCaseOrSuite(
                c"../../test/unittests/utils/sparse-bit-vector-unittest.cc".as_ptr(),
                82,
            ),
            __Cr_unique_ptr_3e66_83e66::release({
                *t_4.p() = make_unique_1cbd();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl SparseBitVectorTest_Remove_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { SparseBitVectorTest::dtor(this as *mut SparseBitVectorTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SparseBitVectorTest_ReuseEmptySegments_Test {
    pub base: SparseBitVectorTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SparseBitVectorTest_ReuseEmptySegments_Test_vtable {
    pub destroy: unsafe fn(*mut SparseBitVectorTest_ReuseEmptySegments_Test),
    pub delete: unsafe fn(*mut SparseBitVectorTest_ReuseEmptySegments_Test),
    pub SetUp: unsafe fn(*mut SparseBitVectorTest_ReuseEmptySegments_Test),
    pub TearDown: unsafe fn(*mut SparseBitVectorTest_ReuseEmptySegments_Test),
    pub TestBody: unsafe fn(*mut SparseBitVectorTest_ReuseEmptySegments_Test),
    pub Setup: unsafe fn(*mut SparseBitVectorTest_ReuseEmptySegments_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static SparseBitVectorTest_ReuseEmptySegments_Test_VTABLE: rt::Const<(
    rt::VTable<SparseBitVectorTest_ReuseEmptySegments_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: SparseBitVectorTest_ReuseEmptySegments_Test_vtable {
        destroy: SparseBitVectorTest_ReuseEmptySegments_Test::dtor,
        delete: |p0| unsafe {
            SparseBitVectorTest_ReuseEmptySegments_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: SparseBitVectorTest_ReuseEmptySegments_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl SparseBitVectorTest_ReuseEmptySegments_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        SparseBitVectorTest::ctor(this as *mut SparseBitVectorTest);
        *(this as *mut *const rt::Table) =
            &raw const SparseBitVectorTest_ReuseEmptySegments_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let mut vec = SparseBitVector::new(TestWithZone::zone(this as *mut TestWithZone));
        SparseBitVector::Add(&raw mut vec, 1000);
        let allocated_with_one_segment = Zone::allocation_size(TestWithZone::zone(this as *mut TestWithZone));
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            CmpHelperGT_usize_u32(
                &raw mut gtest_ar,
                c"allocated_with_one_segment".as_ptr(),
                c"0u".as_ptr(),
                &raw const allocated_with_one_segment,
                &0,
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
                        c"../../test/unittests/utils/sparse-bit-vector-unittest.cc".as_ptr(),
                        100,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
            }
        }
        // Removing bit 1000 leaves an empty segment that should be reused for the
        // next out-of-range bits (both higher and lower).
        SparseBitVector::Remove(&raw mut vec, 1000);
        SparseBitVector::Add(&raw mut vec, 2000);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_usize_usize(
                &raw mut gtest_ar,
                c"allocated_with_one_segment".as_ptr(),
                c"zone()->allocation_size()".as_ptr(),
                &raw const allocated_with_one_segment,
                &Zone::allocation_size(TestWithZone::zone(this as *mut TestWithZone)),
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
                        c"../../test/unittests/utils/sparse-bit-vector-unittest.cc".as_ptr(),
                        106,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_6.live(), a_5);
                }
            }
        }
        SparseBitVector::Remove(&raw mut vec, 2000);
        SparseBitVector::Add(&raw mut vec, 500);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_usize_usize(
                &raw mut gtest_ar,
                c"allocated_with_one_segment".as_ptr(),
                c"zone()->allocation_size()".as_ptr(),
                &raw const allocated_with_one_segment,
                &Zone::allocation_size(TestWithZone::zone(this as *mut TestWithZone)),
            );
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
                        c"../../test/unittests/utils/sparse-bit-vector-unittest.cc".as_ptr(),
                        109,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_9.live(), a_8);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::temp!(t_10, vector_i32);
                PredicateFormatterFromMatcher_ElementsAreMatcher_tuple_i32::call_vector_i32(
                    &raw mut gtest_ar,
                    &MakePredicateFormatterFromMatcher_ElementsAreMatcher_tuple_i32(ElementsAre_i32(500)),
                    c"std::vector<int>(vec.begin(), vec.end())".as_ptr(),
                    {
                        vector_i32::ctor_Iterator__0(
                            t_10.p(),
                            SparseBitVector::begin(&raw const vec),
                            SparseBitVector::end(&raw const vec),
                        );
                        t_10.live()
                    },
                );
            }
            let _gtest_ar_4 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_11, Message);
                    rt::temp!(t_13, AssertHelper);
                    Message::ctor(t_11.p());
                    let a_12 = t_11.live() as *const Message;
                    AssertHelper::ctor(
                        t_13.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/utils/sparse-bit-vector-unittest.cc".as_ptr(),
                        110,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_13.live(), a_12);
                }
            }
        }
        // Allocate a second segment while 500 is still set, then remove 500 and add
        // 3000; the empty segment for 500 should be reused for 3000.
        SparseBitVector::Add(&raw mut vec, 2000);
        let allocated_with_two_segments = Zone::allocation_size(TestWithZone::zone(this as *mut TestWithZone));
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            CmpHelperGT_usize_usize(
                &raw mut gtest_ar,
                c"allocated_with_two_segments".as_ptr(),
                c"allocated_with_one_segment".as_ptr(),
                &raw const allocated_with_two_segments,
                &raw const allocated_with_one_segment,
            );
            let _gtest_ar_5 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_14, Message);
                    rt::temp!(t_16, AssertHelper);
                    Message::ctor(t_14.p());
                    let a_15 = t_14.live() as *const Message;
                    AssertHelper::ctor(
                        t_16.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/utils/sparse-bit-vector-unittest.cc".as_ptr(),
                        116,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_16.live(), a_15);
                }
            }
        }
        SparseBitVector::Remove(&raw mut vec, 500);
        SparseBitVector::Add(&raw mut vec, 3000);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_usize_usize(
                &raw mut gtest_ar,
                c"allocated_with_two_segments".as_ptr(),
                c"zone()->allocation_size()".as_ptr(),
                &raw const allocated_with_two_segments,
                &Zone::allocation_size(TestWithZone::zone(this as *mut TestWithZone)),
            );
            let _gtest_ar_6 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_17, Message);
                    rt::temp!(t_19, AssertHelper);
                    Message::ctor(t_17.p());
                    let a_18 = t_17.live() as *const Message;
                    AssertHelper::ctor(
                        t_19.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/utils/sparse-bit-vector-unittest.cc".as_ptr(),
                        119,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_19.live(), a_18);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::temp!(t_20, vector_i32);
                PredicateFormatterFromMatcher_ElementsAreMatcher_tuple_i32_i32::call_vector_i32(
                    &raw mut gtest_ar,
                    &MakePredicateFormatterFromMatcher_ElementsAreMatcher_tuple_i32_i32(ElementsAre_i32_i32(
                        2000, 3000,
                    )),
                    c"std::vector<int>(vec.begin(), vec.end())".as_ptr(),
                    {
                        vector_i32::ctor_Iterator__0(
                            t_20.p(),
                            SparseBitVector::begin(&raw const vec),
                            SparseBitVector::end(&raw const vec),
                        );
                        t_20.live()
                    },
                );
            }
            let _gtest_ar_7 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_21, Message);
                    rt::temp!(t_23, AssertHelper);
                    Message::ctor(t_21.p());
                    let a_22 = t_21.live() as *const Message;
                    AssertHelper::ctor(
                        t_23.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/utils/sparse-bit-vector-unittest.cc".as_ptr(),
                        121,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_23.live(), a_22);
                }
            }
        }
        // If both segments become empty, both are preserved and reused.
        SparseBitVector::Remove(&raw mut vec, 2000);
        SparseBitVector::Remove(&raw mut vec, 3000);
        SparseBitVector::Add(&raw mut vec, 4000);
        SparseBitVector::Add(&raw mut vec, 5000);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_usize_usize(
                &raw mut gtest_ar,
                c"allocated_with_two_segments".as_ptr(),
                c"zone()->allocation_size()".as_ptr(),
                &raw const allocated_with_two_segments,
                &Zone::allocation_size(TestWithZone::zone(this as *mut TestWithZone)),
            );
            let _gtest_ar_8 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_24, Message);
                    rt::temp!(t_26, AssertHelper);
                    Message::ctor(t_24.p());
                    let a_25 = t_24.live() as *const Message;
                    AssertHelper::ctor(
                        t_26.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/utils/sparse-bit-vector-unittest.cc".as_ptr(),
                        128,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_26.live(), a_25);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::temp!(t_27, vector_i32);
                PredicateFormatterFromMatcher_ElementsAreMatcher_tuple_i32_i32::call_vector_i32(
                    &raw mut gtest_ar,
                    &MakePredicateFormatterFromMatcher_ElementsAreMatcher_tuple_i32_i32(ElementsAre_i32_i32(
                        4000, 5000,
                    )),
                    c"std::vector<int>(vec.begin(), vec.end())".as_ptr(),
                    {
                        vector_i32::ctor_Iterator__0(
                            t_27.p(),
                            SparseBitVector::begin(&raw const vec),
                            SparseBitVector::end(&raw const vec),
                        );
                        t_27.live()
                    },
                );
            }
            let _gtest_ar_9 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_28, Message);
                    rt::temp!(t_30, AssertHelper);
                    Message::ctor(t_28.p());
                    let a_29 = t_28.live() as *const Message;
                    AssertHelper::ctor(
                        t_30.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/utils/sparse-bit-vector-unittest.cc".as_ptr(),
                        130,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_30.live(), a_29);
                }
            }
        }
    }
}

pub static SparseBitVectorTest_ReuseEmptySegments_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_SparseBitVectorTest_ReuseEmptySegments_Test_test_info_() {
    *SparseBitVectorTest_ReuseEmptySegments_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_2f51);
        string::ctor_0(t_1.p(), c"SparseBitVectorTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"ReuseEmptySegments".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/utils/sparse-bit-vector-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    96,
                );
                t_2.live()
            },
            GetTypeId_SparseBitVectorTest(),
            SuiteApiResolver_SparseBitVectorTest::GetSetUpCaseOrSuite(
                c"../../test/unittests/utils/sparse-bit-vector-unittest.cc".as_ptr(),
                96,
            ),
            SuiteApiResolver_SparseBitVectorTest::GetTearDownCaseOrSuite(
                c"../../test/unittests/utils/sparse-bit-vector-unittest.cc".as_ptr(),
                96,
            ),
            unique_ptr_2f51::release({
                *t_4.p() = make_unique_2707();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl SparseBitVectorTest_ReuseEmptySegments_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { SparseBitVectorTest::dtor(this as *mut SparseBitVectorTest); }
}
