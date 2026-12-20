// Copyright 2016 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/heap/slot-set-unittest.cc

use crate::lib::__memory::allocator::allocator;
use crate::lib::__memory::unique_ptr::{
    __Cr_unique_ptr_0318_c0318, __Cr_unique_ptr_1897_01897, make_unique_T_712, unique_ptr_3906, unique_ptr_3d79,
    unique_ptr_42c9, unique_ptr_6a6f,
};
use crate::lib::__string::char_traits::char_traits_i8;
use crate::lib::__tree::{__tree_iterator_ce59, __tree_node___value_type_u32_u32_void_ptr};
use crate::lib::__utility::pair::pair;
use crate::lib::map::{__Cr_op_ne_T_T_c0603, __map_iterator, map_u32_u32};
use crate::lib::string::basic_string;
use crate::lib::string_view::basic_string_view;
use crate::src::base::logging::{V8_Fatal, base_CmpEQImpl_T_T_424_88ed3};
use crate::src::common::globals::kBitsPerByte;
use crate::src::copies::base::logging::CmpEQImpl_usize_i32;
use crate::src::heap::base::basic_slot_set::{BasicSlotSet, KEEP_SLOT, REMOVE_SLOT, SlotCallbackResult};
use crate::src::heap::normal_page::NormalPage;
use crate::src::heap::slot_set::{PossiblyEmptyBuckets, SlotSet, SlotType, TypedSlotSet, TypedSlots, slot_type};
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    AssertHelper, EqHelper, Test, TestInfo, Test_Setup_should_be_spelled_SetUp,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::{
    AssertionResult, AssertionResultExpectation,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_test_part::TestPartResult;
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, SuiteApiResolver, TestFactoryBase, TestFactoryImpl,
};
use crate::third_party::googletest::src::googletest::src::gtest::{
    GetBoolAssertionFailureMessage, GetTestTypeId, MakeAndRegisterTestInfo,
};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PossiblyEmptyBucketsTest_WordsForBuckets_Test {
    pub base: Test,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PossiblyEmptyBucketsTest_WordsForBuckets_Test_vtable {
    pub destroy: unsafe fn(*mut PossiblyEmptyBucketsTest_WordsForBuckets_Test),
    pub delete: unsafe fn(*mut PossiblyEmptyBucketsTest_WordsForBuckets_Test),
    pub SetUp: unsafe fn(*mut PossiblyEmptyBucketsTest_WordsForBuckets_Test),
    pub TearDown: unsafe fn(*mut PossiblyEmptyBucketsTest_WordsForBuckets_Test),
    pub TestBody: unsafe fn(*mut PossiblyEmptyBucketsTest_WordsForBuckets_Test),
    pub Setup: unsafe fn(*mut PossiblyEmptyBucketsTest_WordsForBuckets_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static PossiblyEmptyBucketsTest_WordsForBuckets_Test_VTABLE: rt::Const<(
    rt::VTable<PossiblyEmptyBucketsTest_WordsForBuckets_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: PossiblyEmptyBucketsTest_WordsForBuckets_Test_vtable {
        destroy: PossiblyEmptyBucketsTest_WordsForBuckets_Test::dtor,
        delete: |p0| unsafe {
            PossiblyEmptyBucketsTest_WordsForBuckets_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: PossiblyEmptyBucketsTest_WordsForBuckets_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl PossiblyEmptyBucketsTest_WordsForBuckets_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Test::ctor(this as *mut Test);
        (*this).base.vptr =
            &raw const PossiblyEmptyBucketsTest_WordsForBuckets_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_usize_u32(
                &raw mut gtest_ar,
                c"PossiblyEmptyBuckets::WordsForBuckets(PossiblyEmptyBuckets::kBitsPerWord)".as_ptr(),
                c"1U".as_ptr(),
                &PossiblyEmptyBuckets::WordsForBuckets(PossiblyEmptyBuckets::kBitsPerWord as usize),
                &1,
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
                        c"../../test/unittests/heap/slot-set-unittest.cc".as_ptr(),
                        21,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_usize_u32(
                &raw mut gtest_ar,
                c"PossiblyEmptyBuckets::WordsForBuckets( PossiblyEmptyBuckets::kBitsPerWord - 1)".as_ptr(),
                c"1U".as_ptr(),
                &PossiblyEmptyBuckets::WordsForBuckets((PossiblyEmptyBuckets::kBitsPerWord - 1) as usize),
                &1,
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
                        c"../../test/unittests/heap/slot-set-unittest.cc".as_ptr(),
                        24,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_6.live(), a_5);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_usize_u32(
                &raw mut gtest_ar,
                c"PossiblyEmptyBuckets::WordsForBuckets( PossiblyEmptyBuckets::kBitsPerWord + 1)".as_ptr(),
                c"2U".as_ptr(),
                &PossiblyEmptyBuckets::WordsForBuckets((PossiblyEmptyBuckets::kBitsPerWord + 1) as usize),
                &2,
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
                        c"../../test/unittests/heap/slot-set-unittest.cc".as_ptr(),
                        27,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_9.live(), a_8);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_usize_u32(
                &raw mut gtest_ar,
                c"PossiblyEmptyBuckets::WordsForBuckets( 5 * PossiblyEmptyBuckets::kBitsPerWord - 1)".as_ptr(),
                c"5U".as_ptr(),
                &PossiblyEmptyBuckets::WordsForBuckets((5 * PossiblyEmptyBuckets::kBitsPerWord - 1) as usize),
                &5,
            );
            let _gtest_ar_4 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_10, Message);
                    rt::temp!(t_12, AssertHelper);
                    Message::ctor(t_10.p());
                    let a_11 = t_10.live() as *const Message;
                    AssertHelper::ctor(
                        t_12.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/heap/slot-set-unittest.cc".as_ptr(),
                        31,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_12.live(), a_11);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_usize_u32(
                &raw mut gtest_ar,
                c"PossiblyEmptyBuckets::WordsForBuckets( 5 * PossiblyEmptyBuckets::kBitsPerWord)".as_ptr(),
                c"5U".as_ptr(),
                &PossiblyEmptyBuckets::WordsForBuckets((5 * PossiblyEmptyBuckets::kBitsPerWord) as usize),
                &5,
            );
            let _gtest_ar_5 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_13, Message);
                    rt::temp!(t_15, AssertHelper);
                    Message::ctor(t_13.p());
                    let a_14 = t_13.live() as *const Message;
                    AssertHelper::ctor(
                        t_15.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/heap/slot-set-unittest.cc".as_ptr(),
                        34,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_15.live(), a_14);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_usize_u32(
                &raw mut gtest_ar,
                c"PossiblyEmptyBuckets::WordsForBuckets( 5 * PossiblyEmptyBuckets::kBitsPerWord + 1)".as_ptr(),
                c"6U".as_ptr(),
                &PossiblyEmptyBuckets::WordsForBuckets((5 * PossiblyEmptyBuckets::kBitsPerWord + 1) as usize),
                &6,
            );
            let _gtest_ar_6 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_16, Message);
                    rt::temp!(t_18, AssertHelper);
                    Message::ctor(t_16.p());
                    let a_17 = t_16.live() as *const Message;
                    AssertHelper::ctor(
                        t_18.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/heap/slot-set-unittest.cc".as_ptr(),
                        37,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_18.live(), a_17);
                }
            }
        }
    }
}

pub static PossiblyEmptyBucketsTest_WordsForBuckets_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_PossiblyEmptyBucketsTest_WordsForBuckets_Test_test_info_() {
    *PossiblyEmptyBucketsTest_WordsForBuckets_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_42c9);
        <basic_string<i8>>::ctor_0(t_1.p(), c"PossiblyEmptyBucketsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"WordsForBuckets".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/heap/slot-set-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    18,
                );
                t_2.live()
            },
            GetTestTypeId(),
            SuiteApiResolver::<Test>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/heap/slot-set-unittest.cc".as_ptr(),
                18,
            ),
            SuiteApiResolver::<Test>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/heap/slot-set-unittest.cc".as_ptr(),
                18,
            ),
            unique_ptr_42c9::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<PossiblyEmptyBucketsTest_WordsForBuckets_Test>>(
                    TestFactoryImpl::<PossiblyEmptyBucketsTest_WordsForBuckets_Test>::internal_new_b75a6(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl PossiblyEmptyBucketsTest_WordsForBuckets_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Test::dtor(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SlotSet_BucketsForSize_Test {
    pub base: Test,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SlotSet_BucketsForSize_Test_vtable {
    pub destroy: unsafe fn(*mut SlotSet_BucketsForSize_Test),
    pub delete: unsafe fn(*mut SlotSet_BucketsForSize_Test),
    pub SetUp: unsafe fn(*mut SlotSet_BucketsForSize_Test),
    pub TearDown: unsafe fn(*mut SlotSet_BucketsForSize_Test),
    pub TestBody: unsafe fn(*mut SlotSet_BucketsForSize_Test),
    pub Setup: unsafe fn(*mut SlotSet_BucketsForSize_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static SlotSet_BucketsForSize_Test_VTABLE: rt::Const<(rt::VTable<SlotSet_BucketsForSize_Test_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: SlotSet_BucketsForSize_Test_vtable {
            destroy: SlotSet_BucketsForSize_Test::dtor,
            delete: |p0| unsafe {
                SlotSet_BucketsForSize_Test::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
            TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
            TestBody: SlotSet_BucketsForSize_Test::TestBody,
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        },
    },));

impl SlotSet_BucketsForSize_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Test::ctor(this as *mut Test);
        (*this).base.vptr = &raw const SlotSet_BucketsForSize_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_usize_usize(
                &raw mut gtest_ar,
                c"static_cast<size_t>(SlotSet::kBucketsRegularPage)".as_ptr(),
                c"SlotSet::BucketsForSize(NormalPage::kPageSize)".as_ptr(),
                &(SlotSet::kBucketsRegularPage as usize),
                &BasicSlotSet::<4>::BucketsForSize(NormalPage::kPageSize as usize),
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
                        c"../../test/unittests/heap/slot-set-unittest.cc".as_ptr(),
                        42,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_usize_usize(
                &raw mut gtest_ar,
                c"static_cast<size_t>(SlotSet::kBucketsRegularPage) * 2".as_ptr(),
                c"SlotSet::BucketsForSize(NormalPage::kPageSize * 2)".as_ptr(),
                &(SlotSet::kBucketsRegularPage as usize * 2),
                &BasicSlotSet::<4>::BucketsForSize((NormalPage::kPageSize * 2) as usize),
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
                        c"../../test/unittests/heap/slot-set-unittest.cc".as_ptr(),
                        45,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_6.live(), a_5);
                }
            }
        }
    }
}

pub static SlotSet_BucketsForSize_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_SlotSet_BucketsForSize_Test_test_info_() {
    *SlotSet_BucketsForSize_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_3906);
        <basic_string<i8>>::ctor_0(t_1.p(), c"SlotSet".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"BucketsForSize".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/heap/slot-set-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    40,
                );
                t_2.live()
            },
            GetTestTypeId(),
            SuiteApiResolver::<Test>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/heap/slot-set-unittest.cc".as_ptr(),
                40,
            ),
            SuiteApiResolver::<Test>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/heap/slot-set-unittest.cc".as_ptr(),
                40,
            ),
            unique_ptr_3906::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<SlotSet_BucketsForSize_Test>>(TestFactoryImpl::<
                    SlotSet_BucketsForSize_Test,
                >::internal_new_d34eb(
                ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl SlotSet_BucketsForSize_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Test::dtor(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PossiblyEmptyBuckets_ContainsAndInsert_Test {
    pub base: Test,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PossiblyEmptyBuckets_ContainsAndInsert_Test_vtable {
    pub destroy: unsafe fn(*mut PossiblyEmptyBuckets_ContainsAndInsert_Test),
    pub delete: unsafe fn(*mut PossiblyEmptyBuckets_ContainsAndInsert_Test),
    pub SetUp: unsafe fn(*mut PossiblyEmptyBuckets_ContainsAndInsert_Test),
    pub TearDown: unsafe fn(*mut PossiblyEmptyBuckets_ContainsAndInsert_Test),
    pub TestBody: unsafe fn(*mut PossiblyEmptyBuckets_ContainsAndInsert_Test),
    pub Setup: unsafe fn(*mut PossiblyEmptyBuckets_ContainsAndInsert_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static PossiblyEmptyBuckets_ContainsAndInsert_Test_VTABLE: rt::Const<(
    rt::VTable<PossiblyEmptyBuckets_ContainsAndInsert_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: PossiblyEmptyBuckets_ContainsAndInsert_Test_vtable {
        destroy: PossiblyEmptyBuckets_ContainsAndInsert_Test::dtor,
        delete: |p0| unsafe {
            PossiblyEmptyBuckets_ContainsAndInsert_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: PossiblyEmptyBuckets_ContainsAndInsert_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl PossiblyEmptyBuckets_ContainsAndInsert_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Test::ctor(this as *mut Test);
        (*this).base.vptr = &raw const PossiblyEmptyBuckets_ContainsAndInsert_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let mut possibly_empty_buckets = PossiblyEmptyBuckets::new();
        let _possibly_empty_buckets = rt::guard(&raw mut possibly_empty_buckets);
        PossiblyEmptyBuckets::Insert(
            &raw mut possibly_empty_buckets,
            0,
            PossiblyEmptyBuckets_ContainsAndInsert_Test_TestBody_kBuckets as usize,
        );
        let last = (size_of::<usize>() * kBitsPerByte as usize - 2) as i32;
        PossiblyEmptyBuckets::Insert(
            &raw mut possibly_empty_buckets,
            last as usize,
            PossiblyEmptyBuckets_ContainsAndInsert_Test_TestBody_kBuckets as usize,
        );
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(PossiblyEmptyBuckets::Contains(
                    &raw mut possibly_empty_buckets,
                    0,
                )),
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
                            __data_: c"../../test/unittests/heap/slot-set-unittest.cc".as_ptr(),
                            __size_: 46,
                            _of: std::marker::PhantomData,
                        },
                        54,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_4.p(),
                                &raw const gtest_are_.assertion_result,
                                c"possibly_empty_buckets.Contains(0)".as_ptr(),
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
                assertion_result: AssertionResult::new_bool_0(PossiblyEmptyBuckets::Contains(
                    &raw mut possibly_empty_buckets,
                    last as usize,
                )),
                expected_result: true,
            };
            let _gtest_are__2 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_5, Message);
                    rt::temp!(t_8, basic_string<i8>);
                    rt::temp!(t_7, AssertHelper);
                    Message::ctor(t_5.p());
                    let a_6 = t_5.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_7.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/heap/slot-set-unittest.cc".as_ptr(),
                            __size_: 46,
                            _of: std::marker::PhantomData,
                        },
                        55,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_8.p(),
                                &raw const gtest_are_.assertion_result,
                                c"possibly_empty_buckets.Contains(last)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_8.live()
                        }),
                    );
                    AssertHelper::op_assign(t_7.live(), a_6);
                }
            }
        }
        PossiblyEmptyBuckets::Insert(
            &raw mut possibly_empty_buckets,
            last.wrapping_add(1) as usize,
            PossiblyEmptyBuckets_ContainsAndInsert_Test_TestBody_kBuckets as usize,
        );
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(PossiblyEmptyBuckets::Contains(
                    &raw mut possibly_empty_buckets,
                    0,
                )),
                expected_result: true,
            };
            let _gtest_are__3 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_9, Message);
                    rt::temp!(t_12, basic_string<i8>);
                    rt::temp!(t_11, AssertHelper);
                    Message::ctor(t_9.p());
                    let a_10 = t_9.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_11.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/heap/slot-set-unittest.cc".as_ptr(),
                            __size_: 46,
                            _of: std::marker::PhantomData,
                        },
                        57,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_12.p(),
                                &raw const gtest_are_.assertion_result,
                                c"possibly_empty_buckets.Contains(0)".as_ptr(),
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
                assertion_result: AssertionResult::new_bool_0(PossiblyEmptyBuckets::Contains(
                    &raw mut possibly_empty_buckets,
                    last as usize,
                )),
                expected_result: true,
            };
            let _gtest_are__4 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_13, Message);
                    rt::temp!(t_16, basic_string<i8>);
                    rt::temp!(t_15, AssertHelper);
                    Message::ctor(t_13.p());
                    let a_14 = t_13.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_15.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/heap/slot-set-unittest.cc".as_ptr(),
                            __size_: 46,
                            _of: std::marker::PhantomData,
                        },
                        58,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_16.p(),
                                &raw const gtest_are_.assertion_result,
                                c"possibly_empty_buckets.Contains(last)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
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
                assertion_result: AssertionResult::new_bool_0(PossiblyEmptyBuckets::Contains(
                    &raw mut possibly_empty_buckets,
                    last.wrapping_add(1) as usize,
                )),
                expected_result: true,
            };
            let _gtest_are__5 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_17, Message);
                    rt::temp!(t_20, basic_string<i8>);
                    rt::temp!(t_19, AssertHelper);
                    Message::ctor(t_17.p());
                    let a_18 = t_17.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_19.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/heap/slot-set-unittest.cc".as_ptr(),
                            __size_: 46,
                            _of: std::marker::PhantomData,
                        },
                        59,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_20.p(),
                                &raw const gtest_are_.assertion_result,
                                c"possibly_empty_buckets.Contains(last + 1)".as_ptr(),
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
    }
}

pub static PossiblyEmptyBuckets_ContainsAndInsert_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_PossiblyEmptyBuckets_ContainsAndInsert_Test_test_info_() {
    *PossiblyEmptyBuckets_ContainsAndInsert_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, __Cr_unique_ptr_0318_c0318);
        <basic_string<i8>>::ctor_0(t_1.p(), c"PossiblyEmptyBuckets".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"ContainsAndInsert".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/heap/slot-set-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    48,
                );
                t_2.live()
            },
            GetTestTypeId(),
            SuiteApiResolver::<Test>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/heap/slot-set-unittest.cc".as_ptr(),
                48,
            ),
            SuiteApiResolver::<Test>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/heap/slot-set-unittest.cc".as_ptr(),
                48,
            ),
            __Cr_unique_ptr_0318_c0318::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<PossiblyEmptyBuckets_ContainsAndInsert_Test>>(
                    TestFactoryImpl::<PossiblyEmptyBuckets_ContainsAndInsert_Test>::internal_new_e763d(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl PossiblyEmptyBuckets_ContainsAndInsert_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Test::dtor(this as *mut Test); }
}

pub const PossiblyEmptyBuckets_ContainsAndInsert_Test_TestBody_kBuckets: i32 = 100;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TypedSlotSet_Iterate_Test {
    pub base: Test,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TypedSlotSet_Iterate_Test_vtable {
    pub destroy: unsafe fn(*mut TypedSlotSet_Iterate_Test),
    pub delete: unsafe fn(*mut TypedSlotSet_Iterate_Test),
    pub SetUp: unsafe fn(*mut TypedSlotSet_Iterate_Test),
    pub TearDown: unsafe fn(*mut TypedSlotSet_Iterate_Test),
    pub TestBody: unsafe fn(*mut TypedSlotSet_Iterate_Test),
    pub Setup: unsafe fn(*mut TypedSlotSet_Iterate_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static TypedSlotSet_Iterate_Test_VTABLE: rt::Const<(rt::VTable<TypedSlotSet_Iterate_Test_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: TypedSlotSet_Iterate_Test_vtable {
            destroy: TypedSlotSet_Iterate_Test::dtor,
            delete: |p0| unsafe {
                TypedSlotSet_Iterate_Test::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
            TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
            TestBody: TypedSlotSet_Iterate_Test::TestBody,
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        },
    },));

impl TypedSlotSet_Iterate_Test {
    pub unsafe fn TestBody(this: *mut Self) {
        let mut set = TypedSlotSet::new(0);
        let _set = rt::guard(&raw mut set);
        // These two constants must be static as a workaround
        // for a MSVC++ bug about lambda captures, see the discussion at
        // https://social.msdn.microsoft.com/Forums/SqlServer/4abf18bd-4ae4-4c72-ba3e-3b13e7909d5f
        let mut added: i32 = 0;
        let mut i: u32 = 0;
        while i < TypedSlots::kMaxOffset as u32 {
            let type_ = (i % slot_type::kCleared as u32) as SlotType;
            TypedSlots::Insert(&raw mut set.base, type_, i);
            added = added.wrapping_add(1);
            i = i.wrapping_add(TypedSlotSet_Iterate_Test_TestBody_kDelta as u32);
        }
        let mut iterated: i32 = 0;
        TypedSlotSet::internal_Iterate_Lambda_Lambda_IterationMode_325_047e3(
            &raw mut set,
            TypedSlotSet_Iterate_Test_TestBody_Lambda_77 { iterated: &raw mut iterated },
            TypedSlotSet::KEEP_EMPTY_CHUNKS,
        );
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(
                &raw mut gtest_ar,
                c"added".as_ptr(),
                c"iterated".as_ptr(),
                &raw const added,
                &raw const iterated,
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
                        c"../../test/unittests/heap/slot-set-unittest.cc".as_ptr(),
                        86,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
            }
        }
        iterated = 0;
        TypedSlotSet::internal_Iterate_Lambda_Lambda_IterationMode_325_613ef(
            &raw mut set,
            TypedSlotSet_Iterate_Test_TestBody_Lambda_89 { iterated: &raw mut iterated },
            TypedSlotSet::KEEP_EMPTY_CHUNKS,
        );
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(
                &raw mut gtest_ar,
                c"added / 2".as_ptr(),
                c"iterated".as_ptr(),
                &(added / 2),
                &raw const iterated,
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
                        c"../../test/unittests/heap/slot-set-unittest.cc".as_ptr(),
                        96,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_6.live(), a_5);
                }
            }
        }
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Test::ctor(this as *mut Test);
        (*this).base.vptr = &raw const TypedSlotSet_Iterate_Test_VTABLE.0.0.slots as *const rt::Table;
    }
}

pub static TypedSlotSet_Iterate_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_TypedSlotSet_Iterate_Test_test_info_() {
    *TypedSlotSet_Iterate_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, __Cr_unique_ptr_1897_01897);
        <basic_string<i8>>::ctor_0(t_1.p(), c"TypedSlotSet".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"Iterate".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/heap/slot-set-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    62,
                );
                t_2.live()
            },
            GetTestTypeId(),
            SuiteApiResolver::<Test>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/heap/slot-set-unittest.cc".as_ptr(),
                62,
            ),
            SuiteApiResolver::<Test>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/heap/slot-set-unittest.cc".as_ptr(),
                62,
            ),
            __Cr_unique_ptr_1897_01897::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<TypedSlotSet_Iterate_Test>>(TestFactoryImpl::<
                    TypedSlotSet_Iterate_Test,
                >::internal_new_2d267(
                ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl TypedSlotSet_Iterate_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Test::dtor(this as *mut Test); }
}

/// These two constants must be static as a workaround
/// for a MSVC++ bug about lambda captures, see the discussion at
/// https://social.msdn.microsoft.com/Forums/SqlServer/4abf18bd-4ae4-4c72-ba3e-3b13e7909d5f
pub const TypedSlotSet_Iterate_Test_TestBody_kDelta: i32 = 10000001;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TypedSlotSet_Iterate_Test_TestBody_Lambda_77 {
    pub iterated: *mut i32,
}

impl TypedSlotSet_Iterate_Test_TestBody_Lambda_77 {
    #[inline]
    pub unsafe fn call(this: *const Self, type_: SlotType, addr: usize) -> SlotCallbackResult {
        let i = addr as u32;
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_u32_u32(
                &raw mut gtest_ar,
                c"i % static_cast<uint8_t>(SlotType::kCleared)".as_ptr(),
                c"static_cast<uint32_t>(type)".as_ptr(),
                &(i % slot_type::kCleared as u32),
                &(type_ as u32),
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
                        c"../../test/unittests/heap/slot-set-unittest.cc".as_ptr(),
                        80,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_u32_u32(
                &raw mut gtest_ar,
                c"0u".as_ptr(),
                c"i % kDelta".as_ptr(),
                &0,
                &(i % TypedSlotSet_Iterate_Test_TestBody_kDelta as u32),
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
                        c"../../test/unittests/heap/slot-set-unittest.cc".as_ptr(),
                        81,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_6.live(), a_5);
                }
            }
        }
        *(*this).iterated = (*(*this).iterated).wrapping_add(1);
        if i % 2 == 0 { KEEP_SLOT } else { REMOVE_SLOT }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TypedSlotSet_Iterate_Test_TestBody_Lambda_89 {
    pub iterated: *mut i32,
}

impl TypedSlotSet_Iterate_Test_TestBody_Lambda_89 {
    #[inline]
    pub unsafe fn call(this: *const Self, type_: SlotType, addr: usize) -> SlotCallbackResult {
        let i = addr as u32;
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_u32_u32(&raw mut gtest_ar, c"0u".as_ptr(), c"i % 2".as_ptr(), &0, &(i % 2));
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
                        c"../../test/unittests/heap/slot-set-unittest.cc".as_ptr(),
                        91,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
            }
        }
        *(*this).iterated = (*(*this).iterated).wrapping_add(1);
        KEEP_SLOT
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TypedSlotSet_ClearInvalidSlots_Test {
    pub base: Test,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TypedSlotSet_ClearInvalidSlots_Test_vtable {
    pub destroy: unsafe fn(*mut TypedSlotSet_ClearInvalidSlots_Test),
    pub delete: unsafe fn(*mut TypedSlotSet_ClearInvalidSlots_Test),
    pub SetUp: unsafe fn(*mut TypedSlotSet_ClearInvalidSlots_Test),
    pub TearDown: unsafe fn(*mut TypedSlotSet_ClearInvalidSlots_Test),
    pub TestBody: unsafe fn(*mut TypedSlotSet_ClearInvalidSlots_Test),
    pub Setup: unsafe fn(*mut TypedSlotSet_ClearInvalidSlots_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static TypedSlotSet_ClearInvalidSlots_Test_VTABLE: rt::Const<(
    rt::VTable<TypedSlotSet_ClearInvalidSlots_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TypedSlotSet_ClearInvalidSlots_Test_vtable {
        destroy: TypedSlotSet_ClearInvalidSlots_Test::dtor,
        delete: |p0| unsafe {
            TypedSlotSet_ClearInvalidSlots_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: TypedSlotSet_ClearInvalidSlots_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl TypedSlotSet_ClearInvalidSlots_Test {
    pub unsafe fn TestBody(this: *mut Self) {
        let mut set = TypedSlotSet::new(0);
        let _set = rt::guard(&raw mut set);
        let kHostDelta: i32 = 100;
        let entries: u32 = 10;
        for i in 0..entries {
            let type_ = (i % slot_type::kCleared as u32) as SlotType;
            TypedSlots::Insert(&raw mut set.base, type_, i.wrapping_mul(kHostDelta as u32));
        }
        rt::local!(invalid_ranges, map_u32_u32);
        map_u32_u32::ctor(invalid_ranges);
        let _invalid_ranges = rt::guard(invalid_ranges);
        let mut i: u32 = 1;
        while i < entries {
            map_u32_u32::__Cr_insert_T_1195_73e39(
                invalid_ranges,
                &mut pair::<u32, u32>::__Cr_new_T_T_155_a811d(
                    i.wrapping_mul(kHostDelta as u32),
                    i.wrapping_mul(kHostDelta as u32).wrapping_add(1),
                ),
            );
            i = i.wrapping_add(2);
        }
        TypedSlotSet::ClearInvalidSlots(&raw mut set, invalid_ranges);
        let mut it = map_u32_u32::begin::<__tree_node___value_type_u32_u32_void_ptr>(invalid_ranges);
        while __Cr_op_ne_T_T_c0603::<u32, u32, __tree_node___value_type_u32_u32_void_ptr>(
            it,
            map_u32_u32::end::<__tree_node___value_type_u32_u32_void_ptr>(invalid_ranges),
        ) {
            let start = (*__map_iterator::<__tree_iterator_ce59>::__Cr_op_arrow_const_d543d(&raw const it)).first;
            let end = (*__map_iterator::<__tree_iterator_ce59>::__Cr_op_arrow_const_d543d(&raw const it)).second;
            TypedSlotSet::internal_Iterate_Lambda_Lambda_IterationMode_325_50d97(
                &raw mut set,
                TypedSlotSet_ClearInvalidSlots_Test_TestBody_Lambda { start, end },
                TypedSlotSet::KEEP_EMPTY_CHUNKS,
            );
            __map_iterator::<__tree_iterator_ce59>::op_inc(&raw mut it);
        }
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Test::ctor(this as *mut Test);
        (*this).base.vptr = &raw const TypedSlotSet_ClearInvalidSlots_Test_VTABLE.0.0.slots as *const rt::Table;
    }
}

pub static TypedSlotSet_ClearInvalidSlots_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_TypedSlotSet_ClearInvalidSlots_Test_test_info_() {
    *TypedSlotSet_ClearInvalidSlots_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_6a6f);
        <basic_string<i8>>::ctor_0(t_1.p(), c"TypedSlotSet".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"ClearInvalidSlots".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/heap/slot-set-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    99,
                );
                t_2.live()
            },
            GetTestTypeId(),
            SuiteApiResolver::<Test>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/heap/slot-set-unittest.cc".as_ptr(),
                99,
            ),
            SuiteApiResolver::<Test>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/heap/slot-set-unittest.cc".as_ptr(),
                99,
            ),
            unique_ptr_6a6f::release({
                *t_4.p() =
                    make_unique_T_712::<TestFactoryImpl<TypedSlotSet_ClearInvalidSlots_Test>>(TestFactoryImpl::<
                        TypedSlotSet_ClearInvalidSlots_Test,
                    >::internal_new_aeb1c(
                    ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl TypedSlotSet_ClearInvalidSlots_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Test::dtor(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TypedSlotSet_ClearInvalidSlots_Test_TestBody_Lambda {
    pub start: u32,
    pub end: u32,
}

impl TypedSlotSet_ClearInvalidSlots_Test_TestBody_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, slot_type: SlotType, slot_addr: usize) -> SlotCallbackResult {
        rt::check!(
            slot_addr < (*this).start as usize || slot_addr >= (*this).end as usize,
            V8_Fatal,
            c"slot_addr < start || slot_addr >= end"
        );
        KEEP_SLOT
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TypedSlotSet_Merge_Test {
    pub base: Test,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TypedSlotSet_Merge_Test_vtable {
    pub destroy: unsafe fn(*mut TypedSlotSet_Merge_Test),
    pub delete: unsafe fn(*mut TypedSlotSet_Merge_Test),
    pub SetUp: unsafe fn(*mut TypedSlotSet_Merge_Test),
    pub TearDown: unsafe fn(*mut TypedSlotSet_Merge_Test),
    pub TestBody: unsafe fn(*mut TypedSlotSet_Merge_Test),
    pub Setup: unsafe fn(*mut TypedSlotSet_Merge_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static TypedSlotSet_Merge_Test_VTABLE: rt::Const<(rt::VTable<TypedSlotSet_Merge_Test_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: TypedSlotSet_Merge_Test_vtable {
            destroy: TypedSlotSet_Merge_Test::dtor,
            delete: |p0| unsafe {
                TypedSlotSet_Merge_Test::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
            TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
            TestBody: TypedSlotSet_Merge_Test::TestBody,
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        },
    },));

impl TypedSlotSet_Merge_Test {
    pub unsafe fn TestBody(this: *mut Self) {
        let mut set0 = TypedSlotSet::new(0);
        let _set0 = rt::guard(&raw mut set0);
        let mut set1 = TypedSlotSet::new(0);
        let _set1 = rt::guard(&raw mut set1);
        for i in 0..TypedSlotSet_Merge_Test_TestBody_kEntries {
            TypedSlots::Insert(&raw mut set0.base, slot_type::kEmbeddedObjectFull, 2u32.wrapping_mul(i));
            TypedSlots::Insert(
                &raw mut set1.base,
                slot_type::kEmbeddedObjectFull,
                2u32.wrapping_mul(i).wrapping_add(1),
            );
        }
        let mut count: u32 = 0;
        TypedSlots::Merge(&raw mut set0.base, &raw mut set1 as *mut TypedSlots);
        TypedSlotSet::internal_Iterate_Lambda_Lambda_IterationMode_325_d83db(
            &raw mut set0,
            TypedSlotSet_Merge_Test_TestBody_Lambda_139 { count: &raw mut count },
            TypedSlotSet::KEEP_EMPTY_CHUNKS,
        );
        let _cmp = base_CmpEQImpl_T_T_424_88ed3(2 * TypedSlotSet_Merge_Test_TestBody_kEntries, count);
        rt::check!(_cmp, V8_Fatal, c"2 * kEntries == count");
        TypedSlotSet::internal_Iterate_Lambda_Lambda_IterationMode_325_22843(
            &raw mut set1,
            TypedSlotSet_Merge_Test_TestBody_Lambda_151 { _empty: 0 },
            TypedSlotSet::KEEP_EMPTY_CHUNKS,
        );
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Test::ctor(this as *mut Test);
        (*this).base.vptr = &raw const TypedSlotSet_Merge_Test_VTABLE.0.0.slots as *const rt::Table;
    }
}

pub static TypedSlotSet_Merge_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_TypedSlotSet_Merge_Test_test_info_() {
    *TypedSlotSet_Merge_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_3d79);
        <basic_string<i8>>::ctor_0(t_1.p(), c"TypedSlotSet".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"Merge".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/heap/slot-set-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    129,
                );
                t_2.live()
            },
            GetTestTypeId(),
            SuiteApiResolver::<Test>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/heap/slot-set-unittest.cc".as_ptr(),
                129,
            ),
            SuiteApiResolver::<Test>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/heap/slot-set-unittest.cc".as_ptr(),
                129,
            ),
            unique_ptr_3d79::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<TypedSlotSet_Merge_Test>>(TestFactoryImpl::<
                    TypedSlotSet_Merge_Test,
                >::internal_new_e1c5c(
                ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl TypedSlotSet_Merge_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Test::dtor(this as *mut Test); }
}

pub const TypedSlotSet_Merge_Test_TestBody_kEntries: u32 = 10000;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TypedSlotSet_Merge_Test_TestBody_Lambda_139 {
    pub count: *mut u32,
}

impl TypedSlotSet_Merge_Test_TestBody_Lambda_139 {
    #[inline]
    pub unsafe fn call(this: *const Self, slot_type: SlotType, slot_addr: usize) -> SlotCallbackResult {
        if *(*this).count < TypedSlotSet_Merge_Test_TestBody_kEntries {
            let _cmp = CmpEQImpl_usize_i32(slot_addr % 2, 0);
            rt::check!(_cmp, V8_Fatal, c"slot_addr % 2 == 0");
        } else {
            let _cmp = CmpEQImpl_usize_i32(slot_addr % 2, 1);
            rt::check!(_cmp, V8_Fatal, c"slot_addr % 2 == 1");
        }
        *(*this).count = (*(*this).count).wrapping_add(1);
        KEEP_SLOT
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TypedSlotSet_Merge_Test_TestBody_Lambda_151 {
    pub _empty: u8,
}

impl TypedSlotSet_Merge_Test_TestBody_Lambda_151 {
    #[inline]
    pub unsafe fn call(this: *const Self, slot_type: SlotType, slot_addr: usize) -> SlotCallbackResult {
        // Unreachable.
        V8_Fatal(c"Check failed: %s.".as_ptr(), rt::va!(c"false".as_ptr()))
    }
}
