// Copyright 2016 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/heap/slot-set-unittest.cc

use crate::lib::map::{MapU32U32, __map_iterator, ne};
use crate::lib::memory::{
    UniquePtrPossiblyEmptyBucketsContainsAndInsertTest, UniquePtrPossiblyEmptyBucketsTestWordsForBucketsTest,
    UniquePtrSlotSetBucketsForSizeTest, UniquePtrTypedSlotSetClearInvalidSlotsTest, UniquePtrTypedSlotSetIterateTest,
    UniquePtrTypedSlotSetMergeTest, allocator, make_unique,
};
use crate::lib::string::{CharTraitsI8, basic_string};
use crate::lib::string_view::basic_string_view;
use crate::lib::tree::{TreeIteratorU32U32, TreeNodeU32U32};
use crate::lib::utility::pair;
use crate::src::base::logging::{check, check_eq_2, cmp_eq_impl_13, v8_fatal};
use crate::src::common::globals::BITS_PER_BYTE;
use crate::src::heap::base::basic_slot_set::{BasicSlotSet, SlotCallbackResult};
use crate::src::heap::mark_compact::Call_2;
use crate::src::heap::normal_page::NormalPage;
use crate::src::heap::slot_set::{IterationMode, PossiblyEmptyBuckets, SlotSet, SlotType, TypedSlotSet, TypedSlots};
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
    get_bool_assertion_failure_message, get_test_type_id, make_and_register_test_info,
};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PossiblyEmptyBucketsTestWordsForBucketsTest {
    pub base: Test,
}

impl PossiblyEmptyBucketsTestWordsForBucketsTest {
    pub unsafe fn test_body(this: *mut Self) {
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<usize, u32>(
                &raw mut gtest_ar,
                c"PossiblyEmptyBuckets::WordsForBuckets(PossiblyEmptyBuckets::kBitsPerWord)".as_ptr(),
                c"1U".as_ptr(),
                &PossiblyEmptyBuckets::words_for_buckets(PossiblyEmptyBuckets::BITS_PER_WORD as usize),
                &1,
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/heap/slot-set-unittest.cc".as_ptr(),
                        21,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<usize, u32>(
                &raw mut gtest_ar,
                c"PossiblyEmptyBuckets::WordsForBuckets( PossiblyEmptyBuckets::kBitsPerWord - 1)".as_ptr(),
                c"1U".as_ptr(),
                &PossiblyEmptyBuckets::words_for_buckets((PossiblyEmptyBuckets::BITS_PER_WORD - 1) as usize),
                &1,
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/heap/slot-set-unittest.cc".as_ptr(),
                        24,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<usize, u32>(
                &raw mut gtest_ar,
                c"PossiblyEmptyBuckets::WordsForBuckets( PossiblyEmptyBuckets::kBitsPerWord + 1)".as_ptr(),
                c"2U".as_ptr(),
                &PossiblyEmptyBuckets::words_for_buckets((PossiblyEmptyBuckets::BITS_PER_WORD + 1) as usize),
                &2,
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/heap/slot-set-unittest.cc".as_ptr(),
                        27,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<usize, u32>(
                &raw mut gtest_ar,
                c"PossiblyEmptyBuckets::WordsForBuckets( 5 * PossiblyEmptyBuckets::kBitsPerWord - 1)".as_ptr(),
                c"5U".as_ptr(),
                &PossiblyEmptyBuckets::words_for_buckets((5 * PossiblyEmptyBuckets::BITS_PER_WORD - 1) as usize),
                &5,
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/heap/slot-set-unittest.cc".as_ptr(),
                        31,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<usize, u32>(
                &raw mut gtest_ar,
                c"PossiblyEmptyBuckets::WordsForBuckets( 5 * PossiblyEmptyBuckets::kBitsPerWord)".as_ptr(),
                c"5U".as_ptr(),
                &PossiblyEmptyBuckets::words_for_buckets((5 * PossiblyEmptyBuckets::BITS_PER_WORD) as usize),
                &5,
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/heap/slot-set-unittest.cc".as_ptr(),
                        34,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<usize, u32>(
                &raw mut gtest_ar,
                c"PossiblyEmptyBuckets::WordsForBuckets( 5 * PossiblyEmptyBuckets::kBitsPerWord + 1)".as_ptr(),
                c"6U".as_ptr(),
                &PossiblyEmptyBuckets::words_for_buckets((5 * PossiblyEmptyBuckets::BITS_PER_WORD + 1) as usize),
                &6,
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/heap/slot-set-unittest.cc".as_ptr(),
                        37,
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
        rt::temp!(t_4, UniquePtrPossiblyEmptyBucketsTestWordsForBucketsTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"PossiblyEmptyBucketsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"WordsForBuckets".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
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
            get_test_type_id(),
            SuiteApiResolver::<Test>::get_set_up_case_or_suite(
                c"../../test/unittests/heap/slot-set-unittest.cc".as_ptr(),
                18,
            ),
            SuiteApiResolver::<Test>::get_tear_down_case_or_suite(
                c"../../test/unittests/heap/slot-set-unittest.cc".as_ptr(),
                18,
            ),
            UniquePtrPossiblyEmptyBucketsTestWordsForBucketsTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<PossiblyEmptyBucketsTestWordsForBucketsTest>>(TestFactoryImplVtable::<PossiblyEmptyBucketsTestWordsForBucketsTest>::new_possibly_empty_buckets_test_words_for_buckets_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl PossiblyEmptyBucketsTestWordsForBucketsTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Test::construct(this as *mut Test);
        (*this).base.vptr =
            &raw const POSSIBLY_EMPTY_BUCKETS_TEST_WORDS_FOR_BUCKETS_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Test::destroy(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PossiblyEmptyBucketsTestWordsForBucketsTestVtable {
    pub destroy: unsafe fn(*mut PossiblyEmptyBucketsTestWordsForBucketsTest),
    pub delete: unsafe fn(*mut PossiblyEmptyBucketsTestWordsForBucketsTest),
    pub set_up: unsafe fn(*mut PossiblyEmptyBucketsTestWordsForBucketsTest),
    pub tear_down: unsafe fn(*mut PossiblyEmptyBucketsTestWordsForBucketsTest),
    pub test_body: unsafe fn(*mut PossiblyEmptyBucketsTestWordsForBucketsTest),
    pub setup: unsafe fn(*mut PossiblyEmptyBucketsTestWordsForBucketsTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static POSSIBLY_EMPTY_BUCKETS_TEST_WORDS_FOR_BUCKETS_TEST_VTABLE: rt::Const<(
    rt::VTable<PossiblyEmptyBucketsTestWordsForBucketsTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: PossiblyEmptyBucketsTestWordsForBucketsTestVtable {
        destroy: PossiblyEmptyBucketsTestWordsForBucketsTest::destroy,
        delete: |p0| unsafe {
            PossiblyEmptyBucketsTestWordsForBucketsTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: PossiblyEmptyBucketsTestWordsForBucketsTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SlotSetBucketsForSizeTest {
    pub base: Test,
}

impl SlotSetBucketsForSizeTest {
    pub unsafe fn test_body(this: *mut Self) {
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<usize, usize>(
                &raw mut gtest_ar,
                c"static_cast<size_t>(SlotSet::kBucketsRegularPage)".as_ptr(),
                c"SlotSet::BucketsForSize(NormalPage::kPageSize)".as_ptr(),
                &(SlotSet::BUCKETS_REGULAR_PAGE as usize),
                &BasicSlotSet::<4>::buckets_for_size(NormalPage::PAGE_SIZE as usize),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/heap/slot-set-unittest.cc".as_ptr(),
                        42,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<usize, usize>(
                &raw mut gtest_ar,
                c"static_cast<size_t>(SlotSet::kBucketsRegularPage) * 2".as_ptr(),
                c"SlotSet::BucketsForSize(NormalPage::kPageSize * 2)".as_ptr(),
                &(SlotSet::BUCKETS_REGULAR_PAGE as usize * 2),
                &BasicSlotSet::<4>::buckets_for_size((NormalPage::PAGE_SIZE * 2) as usize),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/heap/slot-set-unittest.cc".as_ptr(),
                        45,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }
}

pub static SLOT_SET_BUCKETS_FOR_SIZE_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_slot_set_buckets_for_size_test_test_info() {
    *SLOT_SET_BUCKETS_FOR_SIZE_TEST_TEST_INFO.start() =
        {
            rt::temp!(t, basic_string<i8>);
            rt::temp!(t_3, basic_string<i8>);
            rt::temp!(t_2, CodeLocation);
            rt::temp!(t_4, UniquePtrSlotSetBucketsForSizeTest);
            <basic_string<i8>>::construct_with_s(t.p(), c"SlotSet".as_ptr(), rt::zeroed!(allocator<i8>));
            make_and_register_test_info(
                t.live(),
                c"BucketsForSize".as_ptr(),
                std::ptr::null::<i8>(),
                std::ptr::null::<i8>(),
                {
                    CodeLocation::construct(
                        t_2.p(),
                        {
                            <basic_string<i8>>::construct_with_s(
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
                get_test_type_id(),
                SuiteApiResolver::<Test>::get_set_up_case_or_suite(
                    c"../../test/unittests/heap/slot-set-unittest.cc".as_ptr(),
                    40,
                ),
                SuiteApiResolver::<Test>::get_tear_down_case_or_suite(
                    c"../../test/unittests/heap/slot-set-unittest.cc".as_ptr(),
                    40,
                ),
                UniquePtrSlotSetBucketsForSizeTest::release({
                    *t_4.p() = make_unique::<TestFactoryImplVtable<SlotSetBucketsForSizeTest>>(
                        TestFactoryImplVtable::<SlotSetBucketsForSizeTest>::new_slot_set_buckets_for_size_test(),
                    );
                    t_4.live()
                }) as *mut TestFactoryBase,
            )
        };
}

impl SlotSetBucketsForSizeTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Test::construct(this as *mut Test);
        (*this).base.vptr = &raw const SLOT_SET_BUCKETS_FOR_SIZE_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Test::destroy(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SlotSetBucketsForSizeTestVtable {
    pub destroy: unsafe fn(*mut SlotSetBucketsForSizeTest),
    pub delete: unsafe fn(*mut SlotSetBucketsForSizeTest),
    pub set_up: unsafe fn(*mut SlotSetBucketsForSizeTest),
    pub tear_down: unsafe fn(*mut SlotSetBucketsForSizeTest),
    pub test_body: unsafe fn(*mut SlotSetBucketsForSizeTest),
    pub setup: unsafe fn(*mut SlotSetBucketsForSizeTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static SLOT_SET_BUCKETS_FOR_SIZE_TEST_VTABLE: rt::Const<(rt::VTable<SlotSetBucketsForSizeTestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: SlotSetBucketsForSizeTestVtable {
            destroy: SlotSetBucketsForSizeTest::destroy,
            delete: |p0| unsafe {
                SlotSetBucketsForSizeTest::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
            tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
            test_body: SlotSetBucketsForSizeTest::test_body,
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PossiblyEmptyBucketsContainsAndInsertTest {
    pub base: Test,
}

impl PossiblyEmptyBucketsContainsAndInsertTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::scoped!(PossiblyEmptyBuckets, possibly_empty_buckets = PossiblyEmptyBuckets::new());
        PossiblyEmptyBuckets::insert(&raw mut possibly_empty_buckets, 0, TEST_BODY_BUCKETS as usize);
        let last = (size_of::<usize>() as i32).wrapping_mul(BITS_PER_BYTE).wrapping_sub(2);
        PossiblyEmptyBuckets::insert(&raw mut possibly_empty_buckets, last as usize, TEST_BODY_BUCKETS as usize);
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(PossiblyEmptyBuckets::contains(
                        &raw mut possibly_empty_buckets,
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
                            __data: c"../../test/unittests/heap/slot-set-unittest.cc".as_ptr(),
                            __size: 46,
                            _of: std::marker::PhantomData,
                        },
                        54,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"possibly_empty_buckets.Contains(0)".as_ptr(),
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
                    assertion_result: AssertionResult::from_bool(PossiblyEmptyBuckets::contains(
                        &raw mut possibly_empty_buckets,
                        last as usize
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
                            __data: c"../../test/unittests/heap/slot-set-unittest.cc".as_ptr(),
                            __size: 46,
                            _of: std::marker::PhantomData,
                        },
                        55,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"possibly_empty_buckets.Contains(last)".as_ptr(),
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
        PossiblyEmptyBuckets::insert(&raw mut possibly_empty_buckets, (last + 1) as usize, TEST_BODY_BUCKETS as usize);
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(PossiblyEmptyBuckets::contains(
                        &raw mut possibly_empty_buckets,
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
                            __data: c"../../test/unittests/heap/slot-set-unittest.cc".as_ptr(),
                            __size: 46,
                            _of: std::marker::PhantomData,
                        },
                        57,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"possibly_empty_buckets.Contains(0)".as_ptr(),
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
                    assertion_result: AssertionResult::from_bool(PossiblyEmptyBuckets::contains(
                        &raw mut possibly_empty_buckets,
                        last as usize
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
                            __data: c"../../test/unittests/heap/slot-set-unittest.cc".as_ptr(),
                            __size: 46,
                            _of: std::marker::PhantomData,
                        },
                        58,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"possibly_empty_buckets.Contains(last)".as_ptr(),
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
                    assertion_result: AssertionResult::from_bool(PossiblyEmptyBuckets::contains(
                        &raw mut possibly_empty_buckets,
                        (last + 1) as usize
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
                            __data: c"../../test/unittests/heap/slot-set-unittest.cc".as_ptr(),
                            __size: 46,
                            _of: std::marker::PhantomData,
                        },
                        59,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"possibly_empty_buckets.Contains(last + 1)".as_ptr(),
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

pub static POSSIBLY_EMPTY_BUCKETS_CONTAINS_AND_INSERT_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_possibly_empty_buckets_contains_and_insert_test_test_info() {
    *POSSIBLY_EMPTY_BUCKETS_CONTAINS_AND_INSERT_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrPossiblyEmptyBucketsContainsAndInsertTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"PossiblyEmptyBuckets".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"ContainsAndInsert".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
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
            get_test_type_id(),
            SuiteApiResolver::<Test>::get_set_up_case_or_suite(
                c"../../test/unittests/heap/slot-set-unittest.cc".as_ptr(),
                48,
            ),
            SuiteApiResolver::<Test>::get_tear_down_case_or_suite(
                c"../../test/unittests/heap/slot-set-unittest.cc".as_ptr(),
                48,
            ),
            UniquePtrPossiblyEmptyBucketsContainsAndInsertTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<PossiblyEmptyBucketsContainsAndInsertTest>>(TestFactoryImplVtable::<PossiblyEmptyBucketsContainsAndInsertTest>::new_possibly_empty_buckets_contains_and_insert_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

pub const TEST_BODY_BUCKETS: i32 = 100;

impl PossiblyEmptyBucketsContainsAndInsertTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Test::construct(this as *mut Test);
        (*this).base.vptr =
            &raw const POSSIBLY_EMPTY_BUCKETS_CONTAINS_AND_INSERT_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Test::destroy(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PossiblyEmptyBucketsContainsAndInsertTestVtable {
    pub destroy: unsafe fn(*mut PossiblyEmptyBucketsContainsAndInsertTest),
    pub delete: unsafe fn(*mut PossiblyEmptyBucketsContainsAndInsertTest),
    pub set_up: unsafe fn(*mut PossiblyEmptyBucketsContainsAndInsertTest),
    pub tear_down: unsafe fn(*mut PossiblyEmptyBucketsContainsAndInsertTest),
    pub test_body: unsafe fn(*mut PossiblyEmptyBucketsContainsAndInsertTest),
    pub setup: unsafe fn(*mut PossiblyEmptyBucketsContainsAndInsertTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static POSSIBLY_EMPTY_BUCKETS_CONTAINS_AND_INSERT_TEST_VTABLE: rt::Const<(
    rt::VTable<PossiblyEmptyBucketsContainsAndInsertTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: PossiblyEmptyBucketsContainsAndInsertTestVtable {
        destroy: PossiblyEmptyBucketsContainsAndInsertTest::destroy,
        delete: |p0| unsafe {
            PossiblyEmptyBucketsContainsAndInsertTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: PossiblyEmptyBucketsContainsAndInsertTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TypedSlotSetIterateTest {
    pub base: Test,
}

impl TypedSlotSetIterateTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::scoped!(TypedSlotSet, set = TypedSlotSet::new(0));
        // These two constants must be static as a workaround
        // for a MSVC++ bug about lambda captures, see the discussion at
        // https://social.msdn.microsoft.com/Forums/SqlServer/4abf18bd-4ae4-4c72-ba3e-3b13e7909d5f
        let mut added: i32 = 0;
        let mut i: u32 = 0;
        while i < TypedSlots::MAX_OFFSET as u32 {
            let type_ = SlotType::slot_type((i % SlotType::Cleared as u32) as u8);
            TypedSlots::insert(&raw mut set.base, type_, i);
            added = added.wrapping_add(1);
            i += TEST_BODY_DELTA as u32;
        }
        let mut iterated: i32 = 0;
        TypedSlotSet::iterate::<TypedSlotSetIterateTestTestBodyClosure>(
            &raw mut set,
            TypedSlotSetIterateTestTestBodyClosure { iterated: &raw mut iterated },
            IterationMode::KEEP_EMPTY_CHUNKS,
        );
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<i32, i32>(
                &raw mut gtest_ar,
                c"added".as_ptr(),
                c"iterated".as_ptr(),
                &raw const added,
                &raw const iterated,
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/heap/slot-set-unittest.cc".as_ptr(),
                        86,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        iterated = 0;
        TypedSlotSet::iterate::<TypedSlotSetIterateTestTestBodyClosure_2>(
            &raw mut set,
            TypedSlotSetIterateTestTestBodyClosure_2 { iterated: &raw mut iterated },
            IterationMode::KEEP_EMPTY_CHUNKS,
        );
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<i32, i32>(
                &raw mut gtest_ar,
                c"added / 2".as_ptr(),
                c"iterated".as_ptr(),
                &(added / 2),
                &raw const iterated,
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/heap/slot-set-unittest.cc".as_ptr(),
                        96,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }
}

pub static TYPED_SLOT_SET_ITERATE_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_typed_slot_set_iterate_test_test_info() {
    *TYPED_SLOT_SET_ITERATE_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrTypedSlotSetIterateTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"TypedSlotSet".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"Iterate".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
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
            get_test_type_id(),
            SuiteApiResolver::<Test>::get_set_up_case_or_suite(
                c"../../test/unittests/heap/slot-set-unittest.cc".as_ptr(),
                62,
            ),
            SuiteApiResolver::<Test>::get_tear_down_case_or_suite(
                c"../../test/unittests/heap/slot-set-unittest.cc".as_ptr(),
                62,
            ),
            UniquePtrTypedSlotSetIterateTest::release({
                *t_4.p() =
                    make_unique::<TestFactoryImplVtable<TypedSlotSetIterateTest>>(TestFactoryImplVtable::<
                        TypedSlotSetIterateTest,
                    >::new_typed_slot_set_iterate_test(
                    ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

/// These two constants must be static as a workaround
/// for a MSVC++ bug about lambda captures, see the discussion at
/// https://social.msdn.microsoft.com/Forums/SqlServer/4abf18bd-4ae4-4c72-ba3e-3b13e7909d5f
pub const TEST_BODY_DELTA: i32 = 10000001;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TypedSlotSetIterateTestTestBodyClosure {
    pub iterated: *mut i32,
}

impl TypedSlotSetIterateTestTestBodyClosure {
    #[inline]
    pub unsafe fn call(this: *const Self, type_: SlotType, addr: usize) -> SlotCallbackResult {
        let i = addr as u32;
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare_u32(
                &raw mut gtest_ar,
                c"i % static_cast<uint8_t>(SlotType::kCleared)".as_ptr(),
                c"static_cast<uint32_t>(type)".as_ptr(),
                &(i % SlotType::Cleared as u32),
                &(type_ as u32),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/heap/slot-set-unittest.cc".as_ptr(),
                        80,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare_u32(
                &raw mut gtest_ar,
                c"0u".as_ptr(),
                c"i % kDelta".as_ptr(),
                &0,
                &(i % TEST_BODY_DELTA as u32),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/heap/slot-set-unittest.cc".as_ptr(),
                        81,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        *(*this).iterated = (*(*this).iterated).wrapping_add(1);
        if i % 2 == 0 { SlotCallbackResult::KEEP_SLOT } else { SlotCallbackResult::REMOVE_SLOT }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TypedSlotSetIterateTestTestBodyClosure_2 {
    pub iterated: *mut i32,
}

impl TypedSlotSetIterateTestTestBodyClosure_2 {
    #[inline]
    pub unsafe fn call(this: *const Self, type_: SlotType, addr: usize) -> SlotCallbackResult {
        let i = addr as u32;
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare_u32(&raw mut gtest_ar, c"0u".as_ptr(), c"i % 2".as_ptr(), &0, &(i % 2));
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/heap/slot-set-unittest.cc".as_ptr(),
                        91,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        *(*this).iterated = (*(*this).iterated).wrapping_add(1);
        SlotCallbackResult::KEEP_SLOT
    }
}

impl TypedSlotSetIterateTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Test::construct(this as *mut Test);
        (*this).base.vptr = &raw const TYPED_SLOT_SET_ITERATE_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Test::destroy(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TypedSlotSetIterateTestVtable {
    pub destroy: unsafe fn(*mut TypedSlotSetIterateTest),
    pub delete: unsafe fn(*mut TypedSlotSetIterateTest),
    pub set_up: unsafe fn(*mut TypedSlotSetIterateTest),
    pub tear_down: unsafe fn(*mut TypedSlotSetIterateTest),
    pub test_body: unsafe fn(*mut TypedSlotSetIterateTest),
    pub setup: unsafe fn(*mut TypedSlotSetIterateTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static TYPED_SLOT_SET_ITERATE_TEST_VTABLE: rt::Const<(rt::VTable<TypedSlotSetIterateTestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: TypedSlotSetIterateTestVtable {
            destroy: TypedSlotSetIterateTest::destroy,
            delete: |p0| unsafe {
                TypedSlotSetIterateTest::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
            tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
            test_body: TypedSlotSetIterateTest::test_body,
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        },
    },));

impl Call_2 for TypedSlotSetIterateTestTestBodyClosure {
    #[inline(always)]
    unsafe fn call(this: *const Self, type_: SlotType, addr: usize) -> SlotCallbackResult {
        TypedSlotSetIterateTestTestBodyClosure::call(this, type_, addr)
    }
}

impl Call_2 for TypedSlotSetIterateTestTestBodyClosure_2 {
    #[inline(always)]
    unsafe fn call(this: *const Self, type_: SlotType, addr: usize) -> SlotCallbackResult {
        TypedSlotSetIterateTestTestBodyClosure_2::call(this, type_, addr)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TypedSlotSetClearInvalidSlotsTest {
    pub base: Test,
}

impl TypedSlotSetClearInvalidSlotsTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::scoped!(TypedSlotSet, set = TypedSlotSet::new(0));
        let host_delta: i32 = 100;
        let entries: u32 = 10;
        for i in 0..entries {
            let type_ = SlotType::slot_type((i % SlotType::Cleared as u32) as u8);
            TypedSlots::insert(&raw mut set.base, type_, i * host_delta as u32);
        }
        rt::object!(invalid_ranges = MapU32U32::construct());
        let mut i: u32 = 1;
        while i < entries {
            MapU32U32::insert_pair::<TreeNodeU32U32, ()>(
                invalid_ranges,
                &mut pair::<u32, u32>::with_u1(i * host_delta as u32, i * host_delta as u32 + 1),
            );
            i += 2;
        }
        TypedSlotSet::clear_invalid_slots(&raw mut set, invalid_ranges);
        let mut it = MapU32U32::begin_2(invalid_ranges);
        while ne::<u32, u32, TreeNodeU32U32>(it, MapU32U32::end_2(invalid_ranges)) {
            let start = (*__map_iterator::<TreeIteratorU32U32>::arrow(&raw const it)).first;
            let end = (*__map_iterator::<TreeIteratorU32U32>::arrow(&raw const it)).second;
            TypedSlotSet::iterate::<TypedSlotSetClearInvalidSlotsTestTestBodyClosure>(
                &raw mut set,
                TypedSlotSetClearInvalidSlotsTestTestBodyClosure { start, end },
                IterationMode::KEEP_EMPTY_CHUNKS,
            );
            __map_iterator::<TreeIteratorU32U32>::inc(&raw mut it);
        }
    }
}

pub static TYPED_SLOT_SET_CLEAR_INVALID_SLOTS_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_typed_slot_set_clear_invalid_slots_test_test_info() {
    *TYPED_SLOT_SET_CLEAR_INVALID_SLOTS_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrTypedSlotSetClearInvalidSlotsTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"TypedSlotSet".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"ClearInvalidSlots".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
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
            get_test_type_id(),
            SuiteApiResolver::<Test>::get_set_up_case_or_suite(
                c"../../test/unittests/heap/slot-set-unittest.cc".as_ptr(),
                99,
            ),
            SuiteApiResolver::<Test>::get_tear_down_case_or_suite(
                c"../../test/unittests/heap/slot-set-unittest.cc".as_ptr(),
                99,
            ),
            UniquePtrTypedSlotSetClearInvalidSlotsTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<TypedSlotSetClearInvalidSlotsTest>>(TestFactoryImplVtable::<TypedSlotSetClearInvalidSlotsTest>::new_typed_slot_set_clear_invalid_slots_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TypedSlotSetClearInvalidSlotsTestTestBodyClosure {
    pub start: u32,
    pub end: u32,
}

impl TypedSlotSetClearInvalidSlotsTestTestBodyClosure {
    #[inline]
    pub unsafe fn call(this: *const Self, slot_type: SlotType, slot_addr: usize) -> SlotCallbackResult {
        check!(
            slot_addr < (*this).start as usize || slot_addr >= (*this).end as usize,
            c"slot_addr < start || slot_addr >= end"
        );
        SlotCallbackResult::KEEP_SLOT
    }
}

impl TypedSlotSetClearInvalidSlotsTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Test::construct(this as *mut Test);
        (*this).base.vptr = &raw const TYPED_SLOT_SET_CLEAR_INVALID_SLOTS_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Test::destroy(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TypedSlotSetClearInvalidSlotsTestVtable {
    pub destroy: unsafe fn(*mut TypedSlotSetClearInvalidSlotsTest),
    pub delete: unsafe fn(*mut TypedSlotSetClearInvalidSlotsTest),
    pub set_up: unsafe fn(*mut TypedSlotSetClearInvalidSlotsTest),
    pub tear_down: unsafe fn(*mut TypedSlotSetClearInvalidSlotsTest),
    pub test_body: unsafe fn(*mut TypedSlotSetClearInvalidSlotsTest),
    pub setup: unsafe fn(*mut TypedSlotSetClearInvalidSlotsTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static TYPED_SLOT_SET_CLEAR_INVALID_SLOTS_TEST_VTABLE: rt::Const<(
    rt::VTable<TypedSlotSetClearInvalidSlotsTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TypedSlotSetClearInvalidSlotsTestVtable {
        destroy: TypedSlotSetClearInvalidSlotsTest::destroy,
        delete: |p0| unsafe {
            TypedSlotSetClearInvalidSlotsTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: TypedSlotSetClearInvalidSlotsTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

impl Call_2 for TypedSlotSetClearInvalidSlotsTestTestBodyClosure {
    #[inline(always)]
    unsafe fn call(this: *const Self, slot_type: SlotType, slot_addr: usize) -> SlotCallbackResult {
        TypedSlotSetClearInvalidSlotsTestTestBodyClosure::call(this, slot_type, slot_addr)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TypedSlotSetMergeTest {
    pub base: Test,
}

impl TypedSlotSetMergeTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::scoped!(TypedSlotSet, set0 = TypedSlotSet::new(0));
        rt::scoped!(TypedSlotSet, set1 = TypedSlotSet::new(0));
        for i in 0..TEST_BODY_ENTRIES {
            TypedSlots::insert(&raw mut set0.base, SlotType::EmbeddedObjectFull, 2 * i);
            TypedSlots::insert(&raw mut set1.base, SlotType::EmbeddedObjectFull, 2 * i + 1);
        }
        let mut count: u32 = 0;
        TypedSlots::merge(&raw mut set0.base, &raw mut set1 as *mut TypedSlots);
        TypedSlotSet::iterate::<TypedSlotSetMergeTestTestBodyClosure_2>(
            &raw mut set0,
            TypedSlotSetMergeTestTestBodyClosure_2 { count: &raw mut count },
            IterationMode::KEEP_EMPTY_CHUNKS,
        );
        check_eq_2!(2 * TEST_BODY_ENTRIES, count, c"2 * kEntries == count");
        TypedSlotSet::iterate::<TypedSlotSetMergeTestTestBodyClosure>(
            &raw mut set1,
            TypedSlotSetMergeTestTestBodyClosure { _empty: 0 },
            IterationMode::KEEP_EMPTY_CHUNKS,
        );
    }
}

pub static TYPED_SLOT_SET_MERGE_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_typed_slot_set_merge_test_test_info() {
    *TYPED_SLOT_SET_MERGE_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrTypedSlotSetMergeTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"TypedSlotSet".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"Merge".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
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
            get_test_type_id(),
            SuiteApiResolver::<Test>::get_set_up_case_or_suite(
                c"../../test/unittests/heap/slot-set-unittest.cc".as_ptr(),
                129,
            ),
            SuiteApiResolver::<Test>::get_tear_down_case_or_suite(
                c"../../test/unittests/heap/slot-set-unittest.cc".as_ptr(),
                129,
            ),
            UniquePtrTypedSlotSetMergeTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<TypedSlotSetMergeTest>>(TestFactoryImplVtable::<
                    TypedSlotSetMergeTest,
                >::new_typed_slot_set_merge_test(
                ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

pub const TEST_BODY_ENTRIES: u32 = 10000;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TypedSlotSetMergeTestTestBodyClosure_2 {
    pub count: *mut u32,
}

impl TypedSlotSetMergeTestTestBodyClosure_2 {
    #[inline]
    pub unsafe fn call(this: *const Self, slot_type: SlotType, slot_addr: usize) -> SlotCallbackResult {
        if *(*this).count < TEST_BODY_ENTRIES {
            let _cmp = cmp_eq_impl_13::<usize, i32>(slot_addr % 2, 0);
            rt::check!(_cmp, v8_fatal, c"slot_addr % 2 == 0");
        } else {
            let _cmp = cmp_eq_impl_13::<usize, i32>(slot_addr % 2, 1);
            rt::check!(_cmp, v8_fatal, c"slot_addr % 2 == 1");
        }
        *(*this).count = (*(*this).count).wrapping_add(1);
        SlotCallbackResult::KEEP_SLOT
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TypedSlotSetMergeTestTestBodyClosure {
    pub _empty: u8,
}

impl TypedSlotSetMergeTestTestBodyClosure {
    #[inline]
    pub unsafe fn call(this: *const Self, slot_type: SlotType, slot_addr: usize) -> SlotCallbackResult {
        // Unreachable.
        rt::check!(false, v8_fatal, c"false");
        SlotCallbackResult::KEEP_SLOT
    }
}

impl TypedSlotSetMergeTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Test::construct(this as *mut Test);
        (*this).base.vptr = &raw const TYPED_SLOT_SET_MERGE_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Test::destroy(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TypedSlotSetMergeTestVtable {
    pub destroy: unsafe fn(*mut TypedSlotSetMergeTest),
    pub delete: unsafe fn(*mut TypedSlotSetMergeTest),
    pub set_up: unsafe fn(*mut TypedSlotSetMergeTest),
    pub tear_down: unsafe fn(*mut TypedSlotSetMergeTest),
    pub test_body: unsafe fn(*mut TypedSlotSetMergeTest),
    pub setup: unsafe fn(*mut TypedSlotSetMergeTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static TYPED_SLOT_SET_MERGE_TEST_VTABLE: rt::Const<(rt::VTable<TypedSlotSetMergeTestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: TypedSlotSetMergeTestVtable {
            destroy: TypedSlotSetMergeTest::destroy,
            delete: |p0| unsafe {
                TypedSlotSetMergeTest::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
            tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
            test_body: TypedSlotSetMergeTest::test_body,
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        },
    },));

impl Call_2 for TypedSlotSetMergeTestTestBodyClosure_2 {
    #[inline(always)]
    unsafe fn call(this: *const Self, slot_type: SlotType, slot_addr: usize) -> SlotCallbackResult {
        TypedSlotSetMergeTestTestBodyClosure_2::call(this, slot_type, slot_addr)
    }
}

impl Call_2 for TypedSlotSetMergeTestTestBodyClosure {
    #[inline(always)]
    unsafe fn call(this: *const Self, slot_type: SlotType, slot_addr: usize) -> SlotCallbackResult {
        TypedSlotSetMergeTestTestBodyClosure::call(this, slot_type, slot_addr)
    }
}
