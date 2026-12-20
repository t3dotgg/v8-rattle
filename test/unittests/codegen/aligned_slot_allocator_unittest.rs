// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/codegen/aligned-slot-allocator-unittest.cc

use crate::lib::bit::bit_ceil;
use crate::lib::memory::{
    UniquePtrAlignedSlotAllocatorUnitTestAlignTest, UniquePtrAlignedSlotAllocatorUnitTestAllocate1Test,
    UniquePtrAlignedSlotAllocatorUnitTestAllocate2Test, UniquePtrAlignedSlotAllocatorUnitTestAllocate4Test,
    UniquePtrAlignedSlotAllocatorUnitTestAllocateUnalignedTest,
    UniquePtrAlignedSlotAllocatorUnitTestLargeAllocateUnalignedTest,
    UniquePtrAlignedSlotAllocatorUnitTestNumSlotsForWidthTest, UniquePtrAlignedSlotAllocatorUnitTestSizeTest,
    allocator, make_unique,
};
use crate::lib::string::basic_string;
use crate::src::codegen::aligned_slot_allocator::AlignedSlotAllocator;
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::gtest::cmp_helper_le_i32_i32;
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::get_type_id_aligned_slot_allocator_unit_test;
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    AssertHelper, EqHelper, Test, TestInfo, TestSetupShouldBeSpelledSetUp, expect_eq_3,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::AssertionResult;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_test_part::TestPartResultType;
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, SuiteApiResolver, TestFactoryBase, TestFactoryImplVtable,
};
use crate::third_party::googletest::src::googletest::src::gtest::make_and_register_test_info;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AlignedSlotAllocatorUnitTest {
    pub base: Test,
    pub allocator: AlignedSlotAllocator,
}

impl AlignedSlotAllocatorUnitTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Test::construct(this as *mut Test);
        (*this).base.vptr = &raw const ALIGNED_SLOT_ALLOCATOR_UNIT_TEST_VTABLE.0.0.slots as *const rt::Table;
        (*this).allocator = AlignedSlotAllocator::new();
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Test::destroy(this as *mut Test); }

    /// Helper method to test AlignedSlotAllocator::Allocate.
    #[inline]
    pub unsafe fn allocate(this: *mut Self, size: i32, expected: i32) {
        let next = AlignedSlotAllocator::next_slot(&raw const (*this).allocator, size);
        let result = AlignedSlotAllocator::allocate(&raw mut (*this).allocator, size);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<i32, i32>(
                &raw mut gtest_ar,
                c"next".as_ptr(),
                c"result".as_ptr(),
                &raw const next,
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
                        c"../../test/unittests/codegen/aligned-slot-allocator-unittest.cc".as_ptr(),
                        23,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<i32, i32>(
                &raw mut gtest_ar,
                c"expected".as_ptr(),
                c"result".as_ptr(),
                &raw const expected,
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
                        c"../../test/unittests/codegen/aligned-slot-allocator-unittest.cc".as_ptr(),
                        24,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<i32, i32>(
                &raw mut gtest_ar,
                c"0".as_ptr(),
                c"result & (size - 1)".as_ptr(),
                &0,
                &(result & size.wrapping_sub(1)),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/codegen/aligned-slot-allocator-unittest.cc".as_ptr(),
                        25,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        let slot_end = result.wrapping_add(bit_ceil::<u32>(size as u32) as i32);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_le_i32_i32(
                &raw mut gtest_ar,
                c"slot_end".as_ptr(),
                c"allocator_.Size()".as_ptr(),
                &raw const slot_end,
                &(*this).allocator.size(),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/codegen/aligned-slot-allocator-unittest.cc".as_ptr(),
                        27,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }

    /// Helper method to test AlignedSlotAllocator::allocate_unaligned.
    #[inline]
    pub unsafe fn allocate_unaligned(
        this: *mut Self,
        size: i32,
        expected: i32,
        expected1: i32,
        expected2: i32,
        expected4: i32,
    ) {
        let size_before = (*this).allocator.size();
        let result = AlignedSlotAllocator::allocate_unaligned(&raw mut (*this).allocator, size);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<i32, i32>(
                &raw mut gtest_ar,
                c"size_before".as_ptr(),
                c"result".as_ptr(),
                &raw const size_before,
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
                        c"../../test/unittests/codegen/aligned-slot-allocator-unittest.cc".as_ptr(),
                        35,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<i32, i32>(
                &raw mut gtest_ar,
                c"expected".as_ptr(),
                c"result".as_ptr(),
                &raw const expected,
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
                        c"../../test/unittests/codegen/aligned-slot-allocator-unittest.cc".as_ptr(),
                        36,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<i32, i32>(
                &raw mut gtest_ar,
                c"result + size".as_ptr(),
                c"allocator_.Size()".as_ptr(),
                &result.wrapping_add(size),
                &(*this).allocator.size(),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/codegen/aligned-slot-allocator-unittest.cc".as_ptr(),
                        37,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<i32, i32>(
                &raw mut gtest_ar,
                c"expected1".as_ptr(),
                c"allocator_.NextSlot(1)".as_ptr(),
                &raw const expected1,
                &AlignedSlotAllocator::next_slot(&raw const (*this).allocator, 1),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/codegen/aligned-slot-allocator-unittest.cc".as_ptr(),
                        38,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<i32, i32>(
                &raw mut gtest_ar,
                c"expected2".as_ptr(),
                c"allocator_.NextSlot(2)".as_ptr(),
                &raw const expected2,
                &AlignedSlotAllocator::next_slot(&raw const (*this).allocator, 2),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/codegen/aligned-slot-allocator-unittest.cc".as_ptr(),
                        39,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<i32, i32>(
                &raw mut gtest_ar,
                c"expected4".as_ptr(),
                c"allocator_.NextSlot(4)".as_ptr(),
                &raw const expected4,
                &AlignedSlotAllocator::next_slot(&raw const (*this).allocator, 4),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/codegen/aligned-slot-allocator-unittest.cc".as_ptr(),
                        40,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AlignedSlotAllocatorUnitTestVtable {
    pub destroy: unsafe fn(*mut AlignedSlotAllocatorUnitTest),
    pub delete: unsafe fn(*mut AlignedSlotAllocatorUnitTest),
    pub set_up: unsafe fn(*mut AlignedSlotAllocatorUnitTest),
    pub tear_down: unsafe fn(*mut AlignedSlotAllocatorUnitTest),
    pub test_body: unsafe fn(*mut AlignedSlotAllocatorUnitTest),
    pub setup: unsafe fn(*mut AlignedSlotAllocatorUnitTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static ALIGNED_SLOT_ALLOCATOR_UNIT_TEST_VTABLE: rt::Const<(rt::VTable<AlignedSlotAllocatorUnitTestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: AlignedSlotAllocatorUnitTestVtable {
            destroy: AlignedSlotAllocatorUnitTest::destroy,
            delete: |p0| unsafe {
                AlignedSlotAllocatorUnitTest::destroy(p0);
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
pub struct AlignedSlotAllocatorUnitTestNumSlotsForWidthTest {
    pub base: AlignedSlotAllocatorUnitTest,
}

impl AlignedSlotAllocatorUnitTestNumSlotsForWidthTest {
    pub unsafe fn test_body(this: *mut Self) {
        let slot_bytes = AlignedSlotAllocator::SLOT_SIZE;
        let mut slot_size: i32 = 1;
        while slot_size <= 4 * AlignedSlotAllocator::SLOT_SIZE {
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::compare::<i32, i32>(
                    &raw mut gtest_ar,
                    c"AlignedSlotAllocator::NumSlotsForWidth(slot_size)".as_ptr(),
                    c"(slot_size + kSlotBytes - 1) / kSlotBytes".as_ptr(),
                    &AlignedSlotAllocator::num_slots_for_width(slot_size),
                    &((slot_size + slot_bytes - 1) / slot_bytes),
                );
                let _gtest_ar = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t, Message);
                        rt::temp!(t_2, AssertHelper);
                        Message::construct(t.p());
                        let a = t.live() as *const Message;
                        AssertHelper::construct(
                            t_2.p(),
                            TestPartResultType::NonFatalFailure,
                            c"../../test/unittests/codegen/aligned-slot-allocator-unittest.cc".as_ptr(),
                            50,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
            slot_size += 1;
        }
    }
}

pub static TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_test_info() {
    *TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrAlignedSlotAllocatorUnitTestNumSlotsForWidthTest);
        <basic_string<i8>>::construct_with_s(
            t.p(),
            c"AlignedSlotAllocatorUnitTest".as_ptr(),
            rt::zeroed!(allocator<i8>),
        );
        make_and_register_test_info(
            t.live(),
            c"NumSlotsForWidth".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/codegen/aligned-slot-allocator-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    46,
                );
                t_2.live()
            },
            get_type_id_aligned_slot_allocator_unit_test(),
            SuiteApiResolver::<AlignedSlotAllocatorUnitTest>::get_set_up_case_or_suite(
                c"../../test/unittests/codegen/aligned-slot-allocator-unittest.cc".as_ptr(),
                46,
            ),
            SuiteApiResolver::<AlignedSlotAllocatorUnitTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/codegen/aligned-slot-allocator-unittest.cc".as_ptr(),
                46,
            ),
            UniquePtrAlignedSlotAllocatorUnitTestNumSlotsForWidthTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<AlignedSlotAllocatorUnitTestNumSlotsForWidthTest>>(TestFactoryImplVtable::<AlignedSlotAllocatorUnitTestNumSlotsForWidthTest>::new_aligned_slot_allocator_unit_test_num_slots_for_width_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl AlignedSlotAllocatorUnitTestNumSlotsForWidthTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        AlignedSlotAllocatorUnitTest::construct(this as *mut AlignedSlotAllocatorUnitTest);
        (*this).base.base.vptr =
            &raw const ALIGNED_SLOT_ALLOCATOR_UNIT_TEST_NUM_SLOTS_FOR_WIDTH_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        AlignedSlotAllocatorUnitTest::destroy(this as *mut AlignedSlotAllocatorUnitTest);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AlignedSlotAllocatorUnitTestNumSlotsForWidthTestVtable {
    pub destroy: unsafe fn(*mut AlignedSlotAllocatorUnitTestNumSlotsForWidthTest),
    pub delete: unsafe fn(*mut AlignedSlotAllocatorUnitTestNumSlotsForWidthTest),
    pub set_up: unsafe fn(*mut AlignedSlotAllocatorUnitTestNumSlotsForWidthTest),
    pub tear_down: unsafe fn(*mut AlignedSlotAllocatorUnitTestNumSlotsForWidthTest),
    pub test_body: unsafe fn(*mut AlignedSlotAllocatorUnitTestNumSlotsForWidthTest),
    pub setup: unsafe fn(*mut AlignedSlotAllocatorUnitTestNumSlotsForWidthTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static ALIGNED_SLOT_ALLOCATOR_UNIT_TEST_NUM_SLOTS_FOR_WIDTH_TEST_VTABLE: rt::Const<(
    rt::VTable<AlignedSlotAllocatorUnitTestNumSlotsForWidthTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: AlignedSlotAllocatorUnitTestNumSlotsForWidthTestVtable {
        destroy: AlignedSlotAllocatorUnitTestNumSlotsForWidthTest::destroy,
        delete: |p0| unsafe {
            AlignedSlotAllocatorUnitTestNumSlotsForWidthTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: AlignedSlotAllocatorUnitTestNumSlotsForWidthTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AlignedSlotAllocatorUnitTestAllocate1Test {
    pub base: AlignedSlotAllocatorUnitTest,
}

impl AlignedSlotAllocatorUnitTestAllocate1Test {
    pub unsafe fn test_body(this: *mut Self) {
        AlignedSlotAllocatorUnitTest::allocate(this as *mut AlignedSlotAllocatorUnitTest, 1, 0);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<i32, i32>(
                &raw mut gtest_ar,
                c"2".as_ptr(),
                c"allocator_.NextSlot(2)".as_ptr(),
                &2,
                &AlignedSlotAllocator::next_slot(&raw const (*this).base.allocator, 2),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/codegen/aligned-slot-allocator-unittest.cc".as_ptr(),
                        56,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<i32, i32>(
                &raw mut gtest_ar,
                c"4".as_ptr(),
                c"allocator_.NextSlot(4)".as_ptr(),
                &4,
                &AlignedSlotAllocator::next_slot(&raw const (*this).base.allocator, 4),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/codegen/aligned-slot-allocator-unittest.cc".as_ptr(),
                        57,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        AlignedSlotAllocatorUnitTest::allocate(this as *mut AlignedSlotAllocatorUnitTest, 1, 1);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<i32, i32>(
                &raw mut gtest_ar,
                c"2".as_ptr(),
                c"allocator_.NextSlot(2)".as_ptr(),
                &2,
                &AlignedSlotAllocator::next_slot(&raw const (*this).base.allocator, 2),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/codegen/aligned-slot-allocator-unittest.cc".as_ptr(),
                        60,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<i32, i32>(
                &raw mut gtest_ar,
                c"4".as_ptr(),
                c"allocator_.NextSlot(4)".as_ptr(),
                &4,
                &AlignedSlotAllocator::next_slot(&raw const (*this).base.allocator, 4),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/codegen/aligned-slot-allocator-unittest.cc".as_ptr(),
                        61,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        AlignedSlotAllocatorUnitTest::allocate(this as *mut AlignedSlotAllocatorUnitTest, 1, 2);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<i32, i32>(
                &raw mut gtest_ar,
                c"4".as_ptr(),
                c"allocator_.NextSlot(2)".as_ptr(),
                &4,
                &AlignedSlotAllocator::next_slot(&raw const (*this).base.allocator, 2),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/codegen/aligned-slot-allocator-unittest.cc".as_ptr(),
                        64,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<i32, i32>(
                &raw mut gtest_ar,
                c"4".as_ptr(),
                c"allocator_.NextSlot(4)".as_ptr(),
                &4,
                &AlignedSlotAllocator::next_slot(&raw const (*this).base.allocator, 4),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/codegen/aligned-slot-allocator-unittest.cc".as_ptr(),
                        65,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        AlignedSlotAllocatorUnitTest::allocate(this as *mut AlignedSlotAllocatorUnitTest, 1, 3);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<i32, i32>(
                &raw mut gtest_ar,
                c"4".as_ptr(),
                c"allocator_.NextSlot(2)".as_ptr(),
                &4,
                &AlignedSlotAllocator::next_slot(&raw const (*this).base.allocator, 2),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/codegen/aligned-slot-allocator-unittest.cc".as_ptr(),
                        68,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<i32, i32>(
                &raw mut gtest_ar,
                c"4".as_ptr(),
                c"allocator_.NextSlot(4)".as_ptr(),
                &4,
                &AlignedSlotAllocator::next_slot(&raw const (*this).base.allocator, 4),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/codegen/aligned-slot-allocator-unittest.cc".as_ptr(),
                        69,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        // Make sure we use 1-fragments.
        AlignedSlotAllocatorUnitTest::allocate(this as *mut AlignedSlotAllocatorUnitTest, 1, 4);
        AlignedSlotAllocatorUnitTest::allocate(this as *mut AlignedSlotAllocatorUnitTest, 2, 6);
        AlignedSlotAllocatorUnitTest::allocate(this as *mut AlignedSlotAllocatorUnitTest, 1, 5);
        // Make sure we use 2-fragments.
        AlignedSlotAllocatorUnitTest::allocate(this as *mut AlignedSlotAllocatorUnitTest, 2, 8);
        AlignedSlotAllocatorUnitTest::allocate(this as *mut AlignedSlotAllocatorUnitTest, 1, 10);
        AlignedSlotAllocatorUnitTest::allocate(this as *mut AlignedSlotAllocatorUnitTest, 1, 11);
    }
}

pub static ALIGNED_SLOT_ALLOCATOR_UNIT_TEST_ALLOCATE1_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_aligned_slot_allocator_unit_test_allocate1_test_test_info() {
    *ALIGNED_SLOT_ALLOCATOR_UNIT_TEST_ALLOCATE1_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrAlignedSlotAllocatorUnitTestAllocate1Test);
        <basic_string<i8>>::construct_with_s(
            t.p(),
            c"AlignedSlotAllocatorUnitTest".as_ptr(),
            rt::zeroed!(allocator<i8>),
        );
        make_and_register_test_info(
            t.live(),
            c"Allocate1".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/codegen/aligned-slot-allocator-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    54,
                );
                t_2.live()
            },
            get_type_id_aligned_slot_allocator_unit_test(),
            SuiteApiResolver::<AlignedSlotAllocatorUnitTest>::get_set_up_case_or_suite(
                c"../../test/unittests/codegen/aligned-slot-allocator-unittest.cc".as_ptr(),
                54,
            ),
            SuiteApiResolver::<AlignedSlotAllocatorUnitTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/codegen/aligned-slot-allocator-unittest.cc".as_ptr(),
                54,
            ),
            UniquePtrAlignedSlotAllocatorUnitTestAllocate1Test::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<AlignedSlotAllocatorUnitTestAllocate1Test>>(TestFactoryImplVtable::<AlignedSlotAllocatorUnitTestAllocate1Test>::new_aligned_slot_allocator_unit_test_allocate1_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl AlignedSlotAllocatorUnitTestAllocate1Test {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        AlignedSlotAllocatorUnitTest::construct(this as *mut AlignedSlotAllocatorUnitTest);
        (*this).base.base.vptr =
            &raw const ALIGNED_SLOT_ALLOCATOR_UNIT_TEST_ALLOCATE1_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        AlignedSlotAllocatorUnitTest::destroy(this as *mut AlignedSlotAllocatorUnitTest);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AlignedSlotAllocatorUnitTestAllocate1TestVtable {
    pub destroy: unsafe fn(*mut AlignedSlotAllocatorUnitTestAllocate1Test),
    pub delete: unsafe fn(*mut AlignedSlotAllocatorUnitTestAllocate1Test),
    pub set_up: unsafe fn(*mut AlignedSlotAllocatorUnitTestAllocate1Test),
    pub tear_down: unsafe fn(*mut AlignedSlotAllocatorUnitTestAllocate1Test),
    pub test_body: unsafe fn(*mut AlignedSlotAllocatorUnitTestAllocate1Test),
    pub setup: unsafe fn(*mut AlignedSlotAllocatorUnitTestAllocate1Test) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static ALIGNED_SLOT_ALLOCATOR_UNIT_TEST_ALLOCATE1_TEST_VTABLE: rt::Const<(
    rt::VTable<AlignedSlotAllocatorUnitTestAllocate1TestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: AlignedSlotAllocatorUnitTestAllocate1TestVtable {
        destroy: AlignedSlotAllocatorUnitTestAllocate1Test::destroy,
        delete: |p0| unsafe {
            AlignedSlotAllocatorUnitTestAllocate1Test::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: AlignedSlotAllocatorUnitTestAllocate1Test::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AlignedSlotAllocatorUnitTestAllocate2Test {
    pub base: AlignedSlotAllocatorUnitTest,
}

impl AlignedSlotAllocatorUnitTestAllocate2Test {
    pub unsafe fn test_body(this: *mut Self) {
        AlignedSlotAllocatorUnitTest::allocate(this as *mut AlignedSlotAllocatorUnitTest, 2, 0);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<i32, i32>(
                &raw mut gtest_ar,
                c"2".as_ptr(),
                c"allocator_.NextSlot(1)".as_ptr(),
                &2,
                &AlignedSlotAllocator::next_slot(&raw const (*this).base.allocator, 1),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/codegen/aligned-slot-allocator-unittest.cc".as_ptr(),
                        84,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<i32, i32>(
                &raw mut gtest_ar,
                c"4".as_ptr(),
                c"allocator_.NextSlot(4)".as_ptr(),
                &4,
                &AlignedSlotAllocator::next_slot(&raw const (*this).base.allocator, 4),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/codegen/aligned-slot-allocator-unittest.cc".as_ptr(),
                        85,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        AlignedSlotAllocatorUnitTest::allocate(this as *mut AlignedSlotAllocatorUnitTest, 2, 2);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<i32, i32>(
                &raw mut gtest_ar,
                c"4".as_ptr(),
                c"allocator_.NextSlot(1)".as_ptr(),
                &4,
                &AlignedSlotAllocator::next_slot(&raw const (*this).base.allocator, 1),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/codegen/aligned-slot-allocator-unittest.cc".as_ptr(),
                        88,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<i32, i32>(
                &raw mut gtest_ar,
                c"4".as_ptr(),
                c"allocator_.NextSlot(4)".as_ptr(),
                &4,
                &AlignedSlotAllocator::next_slot(&raw const (*this).base.allocator, 4),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/codegen/aligned-slot-allocator-unittest.cc".as_ptr(),
                        89,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        // Make sure we use 2-fragments.
        AlignedSlotAllocatorUnitTest::allocate(this as *mut AlignedSlotAllocatorUnitTest, 1, 4);
        AlignedSlotAllocatorUnitTest::allocate(this as *mut AlignedSlotAllocatorUnitTest, 2, 6);
        AlignedSlotAllocatorUnitTest::allocate(this as *mut AlignedSlotAllocatorUnitTest, 2, 8);
    }
}

pub static ALIGNED_SLOT_ALLOCATOR_UNIT_TEST_ALLOCATE2_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_aligned_slot_allocator_unit_test_allocate2_test_test_info() {
    *ALIGNED_SLOT_ALLOCATOR_UNIT_TEST_ALLOCATE2_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrAlignedSlotAllocatorUnitTestAllocate2Test);
        <basic_string<i8>>::construct_with_s(
            t.p(),
            c"AlignedSlotAllocatorUnitTest".as_ptr(),
            rt::zeroed!(allocator<i8>),
        );
        make_and_register_test_info(
            t.live(),
            c"Allocate2".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/codegen/aligned-slot-allocator-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    82,
                );
                t_2.live()
            },
            get_type_id_aligned_slot_allocator_unit_test(),
            SuiteApiResolver::<AlignedSlotAllocatorUnitTest>::get_set_up_case_or_suite(
                c"../../test/unittests/codegen/aligned-slot-allocator-unittest.cc".as_ptr(),
                82,
            ),
            SuiteApiResolver::<AlignedSlotAllocatorUnitTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/codegen/aligned-slot-allocator-unittest.cc".as_ptr(),
                82,
            ),
            UniquePtrAlignedSlotAllocatorUnitTestAllocate2Test::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<AlignedSlotAllocatorUnitTestAllocate2Test>>(TestFactoryImplVtable::<AlignedSlotAllocatorUnitTestAllocate2Test>::new_aligned_slot_allocator_unit_test_allocate2_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl AlignedSlotAllocatorUnitTestAllocate2Test {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        AlignedSlotAllocatorUnitTest::construct(this as *mut AlignedSlotAllocatorUnitTest);
        (*this).base.base.vptr =
            &raw const ALIGNED_SLOT_ALLOCATOR_UNIT_TEST_ALLOCATE2_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        AlignedSlotAllocatorUnitTest::destroy(this as *mut AlignedSlotAllocatorUnitTest);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AlignedSlotAllocatorUnitTestAllocate2TestVtable {
    pub destroy: unsafe fn(*mut AlignedSlotAllocatorUnitTestAllocate2Test),
    pub delete: unsafe fn(*mut AlignedSlotAllocatorUnitTestAllocate2Test),
    pub set_up: unsafe fn(*mut AlignedSlotAllocatorUnitTestAllocate2Test),
    pub tear_down: unsafe fn(*mut AlignedSlotAllocatorUnitTestAllocate2Test),
    pub test_body: unsafe fn(*mut AlignedSlotAllocatorUnitTestAllocate2Test),
    pub setup: unsafe fn(*mut AlignedSlotAllocatorUnitTestAllocate2Test) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static ALIGNED_SLOT_ALLOCATOR_UNIT_TEST_ALLOCATE2_TEST_VTABLE: rt::Const<(
    rt::VTable<AlignedSlotAllocatorUnitTestAllocate2TestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: AlignedSlotAllocatorUnitTestAllocate2TestVtable {
        destroy: AlignedSlotAllocatorUnitTestAllocate2Test::destroy,
        delete: |p0| unsafe {
            AlignedSlotAllocatorUnitTestAllocate2Test::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: AlignedSlotAllocatorUnitTestAllocate2Test::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AlignedSlotAllocatorUnitTestAllocate4Test {
    pub base: AlignedSlotAllocatorUnitTest,
}

impl AlignedSlotAllocatorUnitTestAllocate4Test {
    pub unsafe fn test_body(this: *mut Self) {
        AlignedSlotAllocatorUnitTest::allocate(this as *mut AlignedSlotAllocatorUnitTest, 4, 0);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<i32, i32>(
                &raw mut gtest_ar,
                c"4".as_ptr(),
                c"allocator_.NextSlot(1)".as_ptr(),
                &4,
                &AlignedSlotAllocator::next_slot(&raw const (*this).base.allocator, 1),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/codegen/aligned-slot-allocator-unittest.cc".as_ptr(),
                        99,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<i32, i32>(
                &raw mut gtest_ar,
                c"4".as_ptr(),
                c"allocator_.NextSlot(2)".as_ptr(),
                &4,
                &AlignedSlotAllocator::next_slot(&raw const (*this).base.allocator, 2),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/codegen/aligned-slot-allocator-unittest.cc".as_ptr(),
                        100,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        AlignedSlotAllocatorUnitTest::allocate(this as *mut AlignedSlotAllocatorUnitTest, 1, 4);
        AlignedSlotAllocatorUnitTest::allocate(this as *mut AlignedSlotAllocatorUnitTest, 4, 8);
        AlignedSlotAllocatorUnitTest::allocate(this as *mut AlignedSlotAllocatorUnitTest, 2, 6);
        AlignedSlotAllocatorUnitTest::allocate(this as *mut AlignedSlotAllocatorUnitTest, 4, 12);
    }
}

pub static ALIGNED_SLOT_ALLOCATOR_UNIT_TEST_ALLOCATE4_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_aligned_slot_allocator_unit_test_allocate4_test_test_info() {
    *ALIGNED_SLOT_ALLOCATOR_UNIT_TEST_ALLOCATE4_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrAlignedSlotAllocatorUnitTestAllocate4Test);
        <basic_string<i8>>::construct_with_s(
            t.p(),
            c"AlignedSlotAllocatorUnitTest".as_ptr(),
            rt::zeroed!(allocator<i8>),
        );
        make_and_register_test_info(
            t.live(),
            c"Allocate4".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/codegen/aligned-slot-allocator-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    97,
                );
                t_2.live()
            },
            get_type_id_aligned_slot_allocator_unit_test(),
            SuiteApiResolver::<AlignedSlotAllocatorUnitTest>::get_set_up_case_or_suite(
                c"../../test/unittests/codegen/aligned-slot-allocator-unittest.cc".as_ptr(),
                97,
            ),
            SuiteApiResolver::<AlignedSlotAllocatorUnitTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/codegen/aligned-slot-allocator-unittest.cc".as_ptr(),
                97,
            ),
            UniquePtrAlignedSlotAllocatorUnitTestAllocate4Test::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<AlignedSlotAllocatorUnitTestAllocate4Test>>(TestFactoryImplVtable::<AlignedSlotAllocatorUnitTestAllocate4Test>::new_aligned_slot_allocator_unit_test_allocate4_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl AlignedSlotAllocatorUnitTestAllocate4Test {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        AlignedSlotAllocatorUnitTest::construct(this as *mut AlignedSlotAllocatorUnitTest);
        (*this).base.base.vptr =
            &raw const ALIGNED_SLOT_ALLOCATOR_UNIT_TEST_ALLOCATE4_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        AlignedSlotAllocatorUnitTest::destroy(this as *mut AlignedSlotAllocatorUnitTest);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AlignedSlotAllocatorUnitTestAllocate4TestVtable {
    pub destroy: unsafe fn(*mut AlignedSlotAllocatorUnitTestAllocate4Test),
    pub delete: unsafe fn(*mut AlignedSlotAllocatorUnitTestAllocate4Test),
    pub set_up: unsafe fn(*mut AlignedSlotAllocatorUnitTestAllocate4Test),
    pub tear_down: unsafe fn(*mut AlignedSlotAllocatorUnitTestAllocate4Test),
    pub test_body: unsafe fn(*mut AlignedSlotAllocatorUnitTestAllocate4Test),
    pub setup: unsafe fn(*mut AlignedSlotAllocatorUnitTestAllocate4Test) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static ALIGNED_SLOT_ALLOCATOR_UNIT_TEST_ALLOCATE4_TEST_VTABLE: rt::Const<(
    rt::VTable<AlignedSlotAllocatorUnitTestAllocate4TestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: AlignedSlotAllocatorUnitTestAllocate4TestVtable {
        destroy: AlignedSlotAllocatorUnitTestAllocate4Test::destroy,
        delete: |p0| unsafe {
            AlignedSlotAllocatorUnitTestAllocate4Test::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: AlignedSlotAllocatorUnitTestAllocate4Test::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AlignedSlotAllocatorUnitTestAllocateUnalignedTest {
    pub base: AlignedSlotAllocatorUnitTest,
}

impl AlignedSlotAllocatorUnitTestAllocateUnalignedTest {
    pub unsafe fn test_body(this: *mut Self) {
        AlignedSlotAllocatorUnitTest::allocate_unaligned(this as *mut AlignedSlotAllocatorUnitTest, 1, 0, 1, 2, 4);
        AlignedSlotAllocatorUnitTest::allocate_unaligned(this as *mut AlignedSlotAllocatorUnitTest, 1, 1, 2, 2, 4);
        AlignedSlotAllocatorUnitTest::allocate(this as *mut AlignedSlotAllocatorUnitTest, 1, 2);
        AlignedSlotAllocatorUnitTest::allocate_unaligned(this as *mut AlignedSlotAllocatorUnitTest, 2, 3, 5, 6, 8);
        // Advance to leave 1- and 2- fragments below Size.
        AlignedSlotAllocatorUnitTest::allocate(this as *mut AlignedSlotAllocatorUnitTest, 4, 8);
        // allocate_unaligned should allocate at the end, and clear fragments.
        AlignedSlotAllocatorUnitTest::allocate_unaligned(this as *mut AlignedSlotAllocatorUnitTest, 0, 12, 12, 12, 12);
    }
}

pub static ALIGNED_SLOT_ALLOCATOR_UNIT_TEST_ALLOCATE_UNALIGNED_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_aligned_slot_allocator_unit_test_allocate_unaligned_test_test_info() {
    *ALIGNED_SLOT_ALLOCATOR_UNIT_TEST_ALLOCATE_UNALIGNED_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrAlignedSlotAllocatorUnitTestAllocateUnalignedTest);
        <basic_string<i8>>::construct_with_s(
            t.p(),
            c"AlignedSlotAllocatorUnitTest".as_ptr(),
            rt::zeroed!(allocator<i8>),
        );
        make_and_register_test_info(
            t.live(),
            c"AllocateUnaligned".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/codegen/aligned-slot-allocator-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    109,
                );
                t_2.live()
            },
            get_type_id_aligned_slot_allocator_unit_test(),
            SuiteApiResolver::<AlignedSlotAllocatorUnitTest>::get_set_up_case_or_suite(
                c"../../test/unittests/codegen/aligned-slot-allocator-unittest.cc".as_ptr(),
                109,
            ),
            SuiteApiResolver::<AlignedSlotAllocatorUnitTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/codegen/aligned-slot-allocator-unittest.cc".as_ptr(),
                109,
            ),
            UniquePtrAlignedSlotAllocatorUnitTestAllocateUnalignedTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<AlignedSlotAllocatorUnitTestAllocateUnalignedTest>>(TestFactoryImplVtable::<AlignedSlotAllocatorUnitTestAllocateUnalignedTest>::new_aligned_slot_allocator_unit_test_allocate_unaligned_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl AlignedSlotAllocatorUnitTestAllocateUnalignedTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        AlignedSlotAllocatorUnitTest::construct(this as *mut AlignedSlotAllocatorUnitTest);
        (*this).base.base.vptr =
            &raw const ALIGNED_SLOT_ALLOCATOR_UNIT_TEST_ALLOCATE_UNALIGNED_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        AlignedSlotAllocatorUnitTest::destroy(this as *mut AlignedSlotAllocatorUnitTest);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AlignedSlotAllocatorUnitTestAllocateUnalignedTestVtable {
    pub destroy: unsafe fn(*mut AlignedSlotAllocatorUnitTestAllocateUnalignedTest),
    pub delete: unsafe fn(*mut AlignedSlotAllocatorUnitTestAllocateUnalignedTest),
    pub set_up: unsafe fn(*mut AlignedSlotAllocatorUnitTestAllocateUnalignedTest),
    pub tear_down: unsafe fn(*mut AlignedSlotAllocatorUnitTestAllocateUnalignedTest),
    pub test_body: unsafe fn(*mut AlignedSlotAllocatorUnitTestAllocateUnalignedTest),
    pub setup: unsafe fn(*mut AlignedSlotAllocatorUnitTestAllocateUnalignedTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static ALIGNED_SLOT_ALLOCATOR_UNIT_TEST_ALLOCATE_UNALIGNED_TEST_VTABLE: rt::Const<(
    rt::VTable<AlignedSlotAllocatorUnitTestAllocateUnalignedTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: AlignedSlotAllocatorUnitTestAllocateUnalignedTestVtable {
        destroy: AlignedSlotAllocatorUnitTestAllocateUnalignedTest::destroy,
        delete: |p0| unsafe {
            AlignedSlotAllocatorUnitTestAllocateUnalignedTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: AlignedSlotAllocatorUnitTestAllocateUnalignedTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AlignedSlotAllocatorUnitTestLargeAllocateUnalignedTest {
    pub base: AlignedSlotAllocatorUnitTest,
}

impl AlignedSlotAllocatorUnitTestLargeAllocateUnalignedTest {
    pub unsafe fn test_body(this: *mut Self) {
        AlignedSlotAllocatorUnitTest::allocate_unaligned(this as *mut AlignedSlotAllocatorUnitTest, 11, 0, 11, 12, 12);
        AlignedSlotAllocatorUnitTest::allocate_unaligned(this as *mut AlignedSlotAllocatorUnitTest, 11, 11, 22, 22, 24);
        AlignedSlotAllocatorUnitTest::allocate_unaligned(this as *mut AlignedSlotAllocatorUnitTest, 13, 22, 35, 36, 36);
    }
}

pub static ALIGNED_SLOT_ALLOCATOR_UNIT_TEST_LARGE_ALLOCATE_UNALIGNED_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_aligned_slot_allocator_unit_test_large_allocate_unaligned_test_test_info() {
    *ALIGNED_SLOT_ALLOCATOR_UNIT_TEST_LARGE_ALLOCATE_UNALIGNED_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrAlignedSlotAllocatorUnitTestLargeAllocateUnalignedTest);
        <basic_string<i8>>::construct_with_s(
            t.p(),
            c"AlignedSlotAllocatorUnitTest".as_ptr(),
            rt::zeroed!(allocator<i8>),
        );
        make_and_register_test_info(
            t.live(),
            c"LargeAllocateUnaligned".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/codegen/aligned-slot-allocator-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    124,
                );
                t_2.live()
            },
            get_type_id_aligned_slot_allocator_unit_test(),
            SuiteApiResolver::<AlignedSlotAllocatorUnitTest>::get_set_up_case_or_suite(
                c"../../test/unittests/codegen/aligned-slot-allocator-unittest.cc".as_ptr(),
                124,
            ),
            SuiteApiResolver::<AlignedSlotAllocatorUnitTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/codegen/aligned-slot-allocator-unittest.cc".as_ptr(),
                124,
            ),
            UniquePtrAlignedSlotAllocatorUnitTestLargeAllocateUnalignedTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<AlignedSlotAllocatorUnitTestLargeAllocateUnalignedTest>>(TestFactoryImplVtable::<AlignedSlotAllocatorUnitTestLargeAllocateUnalignedTest>::new_aligned_slot_allocator_unit_test_large_allocate_unaligned_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl AlignedSlotAllocatorUnitTestLargeAllocateUnalignedTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        AlignedSlotAllocatorUnitTest::construct(this as *mut AlignedSlotAllocatorUnitTest);
        (*this).base.base.vptr =
            &raw const ALIGNED_SLOT_ALLOCATOR_UNIT_TEST_LARGE_ALLOCATE_UNALIGNED_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        AlignedSlotAllocatorUnitTest::destroy(this as *mut AlignedSlotAllocatorUnitTest);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AlignedSlotAllocatorUnitTestLargeAllocateUnalignedTestVtable {
    pub destroy: unsafe fn(*mut AlignedSlotAllocatorUnitTestLargeAllocateUnalignedTest),
    pub delete: unsafe fn(*mut AlignedSlotAllocatorUnitTestLargeAllocateUnalignedTest),
    pub set_up: unsafe fn(*mut AlignedSlotAllocatorUnitTestLargeAllocateUnalignedTest),
    pub tear_down: unsafe fn(*mut AlignedSlotAllocatorUnitTestLargeAllocateUnalignedTest),
    pub test_body: unsafe fn(*mut AlignedSlotAllocatorUnitTestLargeAllocateUnalignedTest),
    pub setup:
        unsafe fn(*mut AlignedSlotAllocatorUnitTestLargeAllocateUnalignedTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static ALIGNED_SLOT_ALLOCATOR_UNIT_TEST_LARGE_ALLOCATE_UNALIGNED_TEST_VTABLE: rt::Const<(
    rt::VTable<AlignedSlotAllocatorUnitTestLargeAllocateUnalignedTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: AlignedSlotAllocatorUnitTestLargeAllocateUnalignedTestVtable {
        destroy: AlignedSlotAllocatorUnitTestLargeAllocateUnalignedTest::destroy,
        delete: |p0| unsafe {
            AlignedSlotAllocatorUnitTestLargeAllocateUnalignedTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: AlignedSlotAllocatorUnitTestLargeAllocateUnalignedTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AlignedSlotAllocatorUnitTestSizeTest {
    pub base: AlignedSlotAllocatorUnitTest,
}

impl AlignedSlotAllocatorUnitTestSizeTest {
    pub unsafe fn test_body(this: *mut Self) {
        AlignedSlotAllocator::allocate(&raw mut (*this).base.allocator, 1);
        expect_eq_3!(
            a,
            &1,
            &(*this).base.allocator.size(),
            c"1",
            c"allocator_.Size()",
            c"../../test/unittests/codegen/aligned-slot-allocator-unittest.cc"
        );
        // Allocate 2, leaving a fragment at 1. Size should be at 4.
        AlignedSlotAllocator::allocate(&raw mut (*this).base.allocator, 2);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<i32, i32>(
                &raw mut gtest_ar,
                c"4".as_ptr(),
                c"allocator_.Size()".as_ptr(),
                &4,
                &(*this).base.allocator.size(),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/codegen/aligned-slot-allocator-unittest.cc".as_ptr(),
                        135,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        // Allocate should consume fragment.
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<i32, i32>(
                &raw mut gtest_ar,
                c"1".as_ptr(),
                c"allocator_.Allocate(1)".as_ptr(),
                &1,
                &AlignedSlotAllocator::allocate(&raw mut (*this).base.allocator, 1),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/codegen/aligned-slot-allocator-unittest.cc".as_ptr(),
                        137,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        // Size should still be 4.
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<i32, i32>(
                &raw mut gtest_ar,
                c"4".as_ptr(),
                c"allocator_.Size()".as_ptr(),
                &4,
                &(*this).base.allocator.size(),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/codegen/aligned-slot-allocator-unittest.cc".as_ptr(),
                        139,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }
}

pub static ALIGNED_SLOT_ALLOCATOR_UNIT_TEST_SIZE_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_aligned_slot_allocator_unit_test_size_test_test_info() {
    *ALIGNED_SLOT_ALLOCATOR_UNIT_TEST_SIZE_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrAlignedSlotAllocatorUnitTestSizeTest);
        <basic_string<i8>>::construct_with_s(
            t.p(),
            c"AlignedSlotAllocatorUnitTest".as_ptr(),
            rt::zeroed!(allocator<i8>),
        );
        make_and_register_test_info(
            t.live(),
            c"Size".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/codegen/aligned-slot-allocator-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    130,
                );
                t_2.live()
            },
            get_type_id_aligned_slot_allocator_unit_test(),
            SuiteApiResolver::<AlignedSlotAllocatorUnitTest>::get_set_up_case_or_suite(
                c"../../test/unittests/codegen/aligned-slot-allocator-unittest.cc".as_ptr(),
                130,
            ),
            SuiteApiResolver::<AlignedSlotAllocatorUnitTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/codegen/aligned-slot-allocator-unittest.cc".as_ptr(),
                130,
            ),
            UniquePtrAlignedSlotAllocatorUnitTestSizeTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<AlignedSlotAllocatorUnitTestSizeTest>>(TestFactoryImplVtable::<AlignedSlotAllocatorUnitTestSizeTest>::new_aligned_slot_allocator_unit_test_size_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl AlignedSlotAllocatorUnitTestSizeTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        AlignedSlotAllocatorUnitTest::construct(this as *mut AlignedSlotAllocatorUnitTest);
        (*this).base.base.vptr =
            &raw const ALIGNED_SLOT_ALLOCATOR_UNIT_TEST_SIZE_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        AlignedSlotAllocatorUnitTest::destroy(this as *mut AlignedSlotAllocatorUnitTest);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AlignedSlotAllocatorUnitTestSizeTestVtable {
    pub destroy: unsafe fn(*mut AlignedSlotAllocatorUnitTestSizeTest),
    pub delete: unsafe fn(*mut AlignedSlotAllocatorUnitTestSizeTest),
    pub set_up: unsafe fn(*mut AlignedSlotAllocatorUnitTestSizeTest),
    pub tear_down: unsafe fn(*mut AlignedSlotAllocatorUnitTestSizeTest),
    pub test_body: unsafe fn(*mut AlignedSlotAllocatorUnitTestSizeTest),
    pub setup: unsafe fn(*mut AlignedSlotAllocatorUnitTestSizeTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static ALIGNED_SLOT_ALLOCATOR_UNIT_TEST_SIZE_TEST_VTABLE: rt::Const<(
    rt::VTable<AlignedSlotAllocatorUnitTestSizeTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: AlignedSlotAllocatorUnitTestSizeTestVtable {
        destroy: AlignedSlotAllocatorUnitTestSizeTest::destroy,
        delete: |p0| unsafe {
            AlignedSlotAllocatorUnitTestSizeTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: AlignedSlotAllocatorUnitTestSizeTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AlignedSlotAllocatorUnitTestAlignTest {
    pub base: AlignedSlotAllocatorUnitTest,
}

impl AlignedSlotAllocatorUnitTestAlignTest {
    pub unsafe fn test_body(this: *mut Self) {
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<i32, i32>(
                &raw mut gtest_ar,
                c"0".as_ptr(),
                c"allocator_.Align(1)".as_ptr(),
                &0,
                &AlignedSlotAllocator::align(&raw mut (*this).base.allocator, 1),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/codegen/aligned-slot-allocator-unittest.cc".as_ptr(),
                        143,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<i32, i32>(
                &raw mut gtest_ar,
                c"0".as_ptr(),
                c"allocator_.Size()".as_ptr(),
                &0,
                &(*this).base.allocator.size(),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/codegen/aligned-slot-allocator-unittest.cc".as_ptr(),
                        144,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        // Allocate 1 to become misaligned.
        AlignedSlotAllocatorUnitTest::allocate(this as *mut AlignedSlotAllocatorUnitTest, 1, 0);
        // 4-align.
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<i32, i32>(
                &raw mut gtest_ar,
                c"3".as_ptr(),
                c"allocator_.Align(4)".as_ptr(),
                &3,
                &AlignedSlotAllocator::align(&raw mut (*this).base.allocator, 4),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/codegen/aligned-slot-allocator-unittest.cc".as_ptr(),
                        150,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<i32, i32>(
                &raw mut gtest_ar,
                c"4".as_ptr(),
                c"allocator_.NextSlot(1)".as_ptr(),
                &4,
                &AlignedSlotAllocator::next_slot(&raw const (*this).base.allocator, 1),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/codegen/aligned-slot-allocator-unittest.cc".as_ptr(),
                        151,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<i32, i32>(
                &raw mut gtest_ar,
                c"4".as_ptr(),
                c"allocator_.NextSlot(2)".as_ptr(),
                &4,
                &AlignedSlotAllocator::next_slot(&raw const (*this).base.allocator, 2),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/codegen/aligned-slot-allocator-unittest.cc".as_ptr(),
                        152,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<i32, i32>(
                &raw mut gtest_ar,
                c"4".as_ptr(),
                c"allocator_.NextSlot(4)".as_ptr(),
                &4,
                &AlignedSlotAllocator::next_slot(&raw const (*this).base.allocator, 4),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/codegen/aligned-slot-allocator-unittest.cc".as_ptr(),
                        153,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<i32, i32>(
                &raw mut gtest_ar,
                c"4".as_ptr(),
                c"allocator_.Size()".as_ptr(),
                &4,
                &(*this).base.allocator.size(),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/codegen/aligned-slot-allocator-unittest.cc".as_ptr(),
                        154,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        // Allocate 2 to become misaligned.
        AlignedSlotAllocatorUnitTest::allocate(this as *mut AlignedSlotAllocatorUnitTest, 2, 4);
        // 4-align.
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<i32, i32>(
                &raw mut gtest_ar,
                c"2".as_ptr(),
                c"allocator_.Align(4)".as_ptr(),
                &2,
                &AlignedSlotAllocator::align(&raw mut (*this).base.allocator, 4),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/codegen/aligned-slot-allocator-unittest.cc".as_ptr(),
                        160,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<i32, i32>(
                &raw mut gtest_ar,
                c"8".as_ptr(),
                c"allocator_.NextSlot(1)".as_ptr(),
                &8,
                &AlignedSlotAllocator::next_slot(&raw const (*this).base.allocator, 1),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/codegen/aligned-slot-allocator-unittest.cc".as_ptr(),
                        161,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<i32, i32>(
                &raw mut gtest_ar,
                c"8".as_ptr(),
                c"allocator_.NextSlot(2)".as_ptr(),
                &8,
                &AlignedSlotAllocator::next_slot(&raw const (*this).base.allocator, 2),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/codegen/aligned-slot-allocator-unittest.cc".as_ptr(),
                        162,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<i32, i32>(
                &raw mut gtest_ar,
                c"8".as_ptr(),
                c"allocator_.NextSlot(4)".as_ptr(),
                &8,
                &AlignedSlotAllocator::next_slot(&raw const (*this).base.allocator, 4),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/codegen/aligned-slot-allocator-unittest.cc".as_ptr(),
                        163,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<i32, i32>(
                &raw mut gtest_ar,
                c"8".as_ptr(),
                c"allocator_.Size()".as_ptr(),
                &8,
                &(*this).base.allocator.size(),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/codegen/aligned-slot-allocator-unittest.cc".as_ptr(),
                        164,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        // No change when we're already aligned.
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<i32, i32>(
                &raw mut gtest_ar,
                c"0".as_ptr(),
                c"allocator_.Align(2)".as_ptr(),
                &0,
                &AlignedSlotAllocator::align(&raw mut (*this).base.allocator, 2),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/codegen/aligned-slot-allocator-unittest.cc".as_ptr(),
                        167,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<i32, i32>(
                &raw mut gtest_ar,
                c"8".as_ptr(),
                c"allocator_.NextSlot(1)".as_ptr(),
                &8,
                &AlignedSlotAllocator::next_slot(&raw const (*this).base.allocator, 1),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/codegen/aligned-slot-allocator-unittest.cc".as_ptr(),
                        168,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<i32, i32>(
                &raw mut gtest_ar,
                c"8".as_ptr(),
                c"allocator_.NextSlot(2)".as_ptr(),
                &8,
                &AlignedSlotAllocator::next_slot(&raw const (*this).base.allocator, 2),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/codegen/aligned-slot-allocator-unittest.cc".as_ptr(),
                        169,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<i32, i32>(
                &raw mut gtest_ar,
                c"8".as_ptr(),
                c"allocator_.NextSlot(4)".as_ptr(),
                &8,
                &AlignedSlotAllocator::next_slot(&raw const (*this).base.allocator, 4),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/codegen/aligned-slot-allocator-unittest.cc".as_ptr(),
                        170,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<i32, i32>(
                &raw mut gtest_ar,
                c"8".as_ptr(),
                c"allocator_.Size()".as_ptr(),
                &8,
                &(*this).base.allocator.size(),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/codegen/aligned-slot-allocator-unittest.cc".as_ptr(),
                        171,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }
}

pub static ALIGNED_SLOT_ALLOCATOR_UNIT_TEST_ALIGN_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_aligned_slot_allocator_unit_test_align_test_test_info() {
    *ALIGNED_SLOT_ALLOCATOR_UNIT_TEST_ALIGN_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrAlignedSlotAllocatorUnitTestAlignTest);
        <basic_string<i8>>::construct_with_s(
            t.p(),
            c"AlignedSlotAllocatorUnitTest".as_ptr(),
            rt::zeroed!(allocator<i8>),
        );
        make_and_register_test_info(
            t.live(),
            c"Align".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/codegen/aligned-slot-allocator-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    142,
                );
                t_2.live()
            },
            get_type_id_aligned_slot_allocator_unit_test(),
            SuiteApiResolver::<AlignedSlotAllocatorUnitTest>::get_set_up_case_or_suite(
                c"../../test/unittests/codegen/aligned-slot-allocator-unittest.cc".as_ptr(),
                142,
            ),
            SuiteApiResolver::<AlignedSlotAllocatorUnitTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/codegen/aligned-slot-allocator-unittest.cc".as_ptr(),
                142,
            ),
            UniquePtrAlignedSlotAllocatorUnitTestAlignTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<AlignedSlotAllocatorUnitTestAlignTest>>(TestFactoryImplVtable::<AlignedSlotAllocatorUnitTestAlignTest>::new_aligned_slot_allocator_unit_test_align_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl AlignedSlotAllocatorUnitTestAlignTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        AlignedSlotAllocatorUnitTest::construct(this as *mut AlignedSlotAllocatorUnitTest);
        (*this).base.base.vptr =
            &raw const ALIGNED_SLOT_ALLOCATOR_UNIT_TEST_ALIGN_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        AlignedSlotAllocatorUnitTest::destroy(this as *mut AlignedSlotAllocatorUnitTest);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AlignedSlotAllocatorUnitTestAlignTestVtable {
    pub destroy: unsafe fn(*mut AlignedSlotAllocatorUnitTestAlignTest),
    pub delete: unsafe fn(*mut AlignedSlotAllocatorUnitTestAlignTest),
    pub set_up: unsafe fn(*mut AlignedSlotAllocatorUnitTestAlignTest),
    pub tear_down: unsafe fn(*mut AlignedSlotAllocatorUnitTestAlignTest),
    pub test_body: unsafe fn(*mut AlignedSlotAllocatorUnitTestAlignTest),
    pub setup: unsafe fn(*mut AlignedSlotAllocatorUnitTestAlignTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static ALIGNED_SLOT_ALLOCATOR_UNIT_TEST_ALIGN_TEST_VTABLE: rt::Const<(
    rt::VTable<AlignedSlotAllocatorUnitTestAlignTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: AlignedSlotAllocatorUnitTestAlignTestVtable {
        destroy: AlignedSlotAllocatorUnitTestAlignTest::destroy,
        delete: |p0| unsafe {
            AlignedSlotAllocatorUnitTestAlignTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: AlignedSlotAllocatorUnitTestAlignTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));
