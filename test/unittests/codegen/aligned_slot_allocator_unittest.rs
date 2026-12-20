// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/codegen/aligned-slot-allocator-unittest.cc

use crate::lib::__bit::bit_ceil::bit_ceil_u32;
use crate::lib::__memory::allocator::allocator;
use crate::lib::__memory::unique_ptr::{
    __Cr_unique_ptr_5d23_a5d23, __Cr_unique_ptr_9737_29737, __Cr_unique_ptr_c676_6c676, make_unique_T_712,
    unique_ptr_0e18, unique_ptr_3984, unique_ptr_78f4, unique_ptr_80de, unique_ptr_f743,
};
use crate::lib::string::basic_string;
use crate::src::codegen::aligned_slot_allocator::AlignedSlotAllocator;
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::gtest::CmpHelperLE_i32_i32;
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::GetTypeId_AlignedSlotAllocatorUnitTest;
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    AssertHelper, EqHelper, Test, TestInfo, Test_Setup_should_be_spelled_SetUp,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::AssertionResult;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_test_part::TestPartResult;
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, SuiteApiResolver, TestFactoryBase, TestFactoryImpl,
};
use crate::third_party::googletest::src::googletest::src::gtest::MakeAndRegisterTestInfo;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AlignedSlotAllocatorUnitTest {
    pub base: Test,
    pub allocator_: AlignedSlotAllocator,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AlignedSlotAllocatorUnitTest_vtable {
    pub destroy: unsafe fn(*mut AlignedSlotAllocatorUnitTest),
    pub delete: unsafe fn(*mut AlignedSlotAllocatorUnitTest),
    pub SetUp: unsafe fn(*mut AlignedSlotAllocatorUnitTest),
    pub TearDown: unsafe fn(*mut AlignedSlotAllocatorUnitTest),
    pub TestBody: unsafe fn(*mut AlignedSlotAllocatorUnitTest),
    pub Setup: unsafe fn(*mut AlignedSlotAllocatorUnitTest) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static AlignedSlotAllocatorUnitTest_VTABLE: rt::Const<(rt::VTable<AlignedSlotAllocatorUnitTest_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: AlignedSlotAllocatorUnitTest_vtable {
            destroy: AlignedSlotAllocatorUnitTest::dtor,
            delete: |p0| unsafe {
                AlignedSlotAllocatorUnitTest::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
            TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
            TestBody: |p0| rt::pure_virtual(),
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        },
    },));

impl AlignedSlotAllocatorUnitTest {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Test::ctor(this as *mut Test);
        (*this).base.vptr = &raw const AlignedSlotAllocatorUnitTest_VTABLE.0.0.slots as *const rt::Table;
        (*this).allocator_ = AlignedSlotAllocator::new();
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Test::dtor(this as *mut Test); }

    /// Helper method to test AlignedSlotAllocator::Allocate.
    #[inline]
    pub unsafe fn Allocate(this: *mut Self, size: i32, expected: i32) {
        let next = AlignedSlotAllocator::NextSlot(&raw const (*this).allocator_, size);
        let result = AlignedSlotAllocator::Allocate(&raw mut (*this).allocator_, size);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(
                &raw mut gtest_ar,
                c"next".as_ptr(),
                c"result".as_ptr(),
                &raw const next,
                &raw const result,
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
                        c"../../test/unittests/codegen/aligned-slot-allocator-unittest.cc".as_ptr(),
                        23,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(
                &raw mut gtest_ar,
                c"expected".as_ptr(),
                c"result".as_ptr(),
                &raw const expected,
                &raw const result,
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
                        c"../../test/unittests/codegen/aligned-slot-allocator-unittest.cc".as_ptr(),
                        24,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_6.live(), a_5);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(
                &raw mut gtest_ar,
                c"0".as_ptr(),
                c"result & (size - 1)".as_ptr(),
                &0,
                &(result & size.wrapping_sub(1)),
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
                        c"../../test/unittests/codegen/aligned-slot-allocator-unittest.cc".as_ptr(),
                        25,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_9.live(), a_8);
                }
            }
        }
        let slot_end = result.wrapping_add(bit_ceil_u32(size as u32) as i32);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            CmpHelperLE_i32_i32(
                &raw mut gtest_ar,
                c"slot_end".as_ptr(),
                c"allocator_.Size()".as_ptr(),
                &raw const slot_end,
                &(*this).allocator_.Size(),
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
                        c"../../test/unittests/codegen/aligned-slot-allocator-unittest.cc".as_ptr(),
                        27,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_12.live(), a_11);
                }
            }
        }
    }

    /// Helper method to test AlignedSlotAllocator::AllocateUnaligned.
    #[inline]
    pub unsafe fn AllocateUnaligned(
        this: *mut Self,
        size: i32,
        expected: i32,
        expected1: i32,
        expected2: i32,
        expected4: i32,
    ) {
        let size_before = (*this).allocator_.Size();
        let result = AlignedSlotAllocator::AllocateUnaligned(&raw mut (*this).allocator_, size);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(
                &raw mut gtest_ar,
                c"size_before".as_ptr(),
                c"result".as_ptr(),
                &raw const size_before,
                &raw const result,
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
                        c"../../test/unittests/codegen/aligned-slot-allocator-unittest.cc".as_ptr(),
                        35,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(
                &raw mut gtest_ar,
                c"expected".as_ptr(),
                c"result".as_ptr(),
                &raw const expected,
                &raw const result,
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
                        c"../../test/unittests/codegen/aligned-slot-allocator-unittest.cc".as_ptr(),
                        36,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_6.live(), a_5);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(
                &raw mut gtest_ar,
                c"result + size".as_ptr(),
                c"allocator_.Size()".as_ptr(),
                &result.wrapping_add(size),
                &(*this).allocator_.Size(),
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
                        c"../../test/unittests/codegen/aligned-slot-allocator-unittest.cc".as_ptr(),
                        37,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_9.live(), a_8);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(
                &raw mut gtest_ar,
                c"expected1".as_ptr(),
                c"allocator_.NextSlot(1)".as_ptr(),
                &raw const expected1,
                &AlignedSlotAllocator::NextSlot(&raw const (*this).allocator_, 1),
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
                        c"../../test/unittests/codegen/aligned-slot-allocator-unittest.cc".as_ptr(),
                        38,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_12.live(), a_11);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(
                &raw mut gtest_ar,
                c"expected2".as_ptr(),
                c"allocator_.NextSlot(2)".as_ptr(),
                &raw const expected2,
                &AlignedSlotAllocator::NextSlot(&raw const (*this).allocator_, 2),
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
                        c"../../test/unittests/codegen/aligned-slot-allocator-unittest.cc".as_ptr(),
                        39,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_15.live(), a_14);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(
                &raw mut gtest_ar,
                c"expected4".as_ptr(),
                c"allocator_.NextSlot(4)".as_ptr(),
                &raw const expected4,
                &AlignedSlotAllocator::NextSlot(&raw const (*this).allocator_, 4),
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
                        c"../../test/unittests/codegen/aligned-slot-allocator-unittest.cc".as_ptr(),
                        40,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_18.live(), a_17);
                }
            }
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AlignedSlotAllocatorUnitTest_NumSlotsForWidth_Test {
    pub base: AlignedSlotAllocatorUnitTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AlignedSlotAllocatorUnitTest_NumSlotsForWidth_Test_vtable {
    pub destroy: unsafe fn(*mut AlignedSlotAllocatorUnitTest_NumSlotsForWidth_Test),
    pub delete: unsafe fn(*mut AlignedSlotAllocatorUnitTest_NumSlotsForWidth_Test),
    pub SetUp: unsafe fn(*mut AlignedSlotAllocatorUnitTest_NumSlotsForWidth_Test),
    pub TearDown: unsafe fn(*mut AlignedSlotAllocatorUnitTest_NumSlotsForWidth_Test),
    pub TestBody: unsafe fn(*mut AlignedSlotAllocatorUnitTest_NumSlotsForWidth_Test),
    pub Setup:
        unsafe fn(*mut AlignedSlotAllocatorUnitTest_NumSlotsForWidth_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static AlignedSlotAllocatorUnitTest_NumSlotsForWidth_Test_VTABLE: rt::Const<(
    rt::VTable<AlignedSlotAllocatorUnitTest_NumSlotsForWidth_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: AlignedSlotAllocatorUnitTest_NumSlotsForWidth_Test_vtable {
        destroy: AlignedSlotAllocatorUnitTest_NumSlotsForWidth_Test::dtor,
        delete: |p0| unsafe {
            AlignedSlotAllocatorUnitTest_NumSlotsForWidth_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: AlignedSlotAllocatorUnitTest_NumSlotsForWidth_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl AlignedSlotAllocatorUnitTest_NumSlotsForWidth_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        AlignedSlotAllocatorUnitTest::ctor(this as *mut AlignedSlotAllocatorUnitTest);
        (*this).base.base.vptr =
            &raw const AlignedSlotAllocatorUnitTest_NumSlotsForWidth_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let kSlotBytes = AlignedSlotAllocator::kSlotSize;
        let mut slot_size: i32 = 1;
        while slot_size <= 4 * AlignedSlotAllocator::kSlotSize {
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::Compare_i32_i32(
                    &raw mut gtest_ar,
                    c"AlignedSlotAllocator::NumSlotsForWidth(slot_size)".as_ptr(),
                    c"(slot_size + kSlotBytes - 1) / kSlotBytes".as_ptr(),
                    &AlignedSlotAllocator::NumSlotsForWidth(slot_size),
                    &(slot_size.wrapping_add(kSlotBytes).wrapping_sub(1) / kSlotBytes),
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
                            c"../../test/unittests/codegen/aligned-slot-allocator-unittest.cc".as_ptr(),
                            50,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_3.live(), a_2);
                    }
                }
            }
            slot_size = slot_size.wrapping_add(1);
        }
    }
}

pub static AlignedSlotAllocatorUnitTest_NumSlotsForWidth_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_AlignedSlotAllocatorUnitTest_NumSlotsForWidth_Test_test_info_() {
    *AlignedSlotAllocatorUnitTest_NumSlotsForWidth_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_78f4);
        <basic_string<i8>>::ctor_0(t_1.p(), c"AlignedSlotAllocatorUnitTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"NumSlotsForWidth".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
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
            GetTypeId_AlignedSlotAllocatorUnitTest(),
            SuiteApiResolver::<AlignedSlotAllocatorUnitTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/codegen/aligned-slot-allocator-unittest.cc".as_ptr(),
                46,
            ),
            SuiteApiResolver::<AlignedSlotAllocatorUnitTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/codegen/aligned-slot-allocator-unittest.cc".as_ptr(),
                46,
            ),
            unique_ptr_78f4::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<AlignedSlotAllocatorUnitTest_NumSlotsForWidth_Test>>(
                    TestFactoryImpl::<AlignedSlotAllocatorUnitTest_NumSlotsForWidth_Test>::internal_new_d3aa0(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl AlignedSlotAllocatorUnitTest_NumSlotsForWidth_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        AlignedSlotAllocatorUnitTest::dtor(this as *mut AlignedSlotAllocatorUnitTest);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AlignedSlotAllocatorUnitTest_Allocate1_Test {
    pub base: AlignedSlotAllocatorUnitTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AlignedSlotAllocatorUnitTest_Allocate1_Test_vtable {
    pub destroy: unsafe fn(*mut AlignedSlotAllocatorUnitTest_Allocate1_Test),
    pub delete: unsafe fn(*mut AlignedSlotAllocatorUnitTest_Allocate1_Test),
    pub SetUp: unsafe fn(*mut AlignedSlotAllocatorUnitTest_Allocate1_Test),
    pub TearDown: unsafe fn(*mut AlignedSlotAllocatorUnitTest_Allocate1_Test),
    pub TestBody: unsafe fn(*mut AlignedSlotAllocatorUnitTest_Allocate1_Test),
    pub Setup: unsafe fn(*mut AlignedSlotAllocatorUnitTest_Allocate1_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static AlignedSlotAllocatorUnitTest_Allocate1_Test_VTABLE: rt::Const<(
    rt::VTable<AlignedSlotAllocatorUnitTest_Allocate1_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: AlignedSlotAllocatorUnitTest_Allocate1_Test_vtable {
        destroy: AlignedSlotAllocatorUnitTest_Allocate1_Test::dtor,
        delete: |p0| unsafe {
            AlignedSlotAllocatorUnitTest_Allocate1_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: AlignedSlotAllocatorUnitTest_Allocate1_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl AlignedSlotAllocatorUnitTest_Allocate1_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        AlignedSlotAllocatorUnitTest::ctor(this as *mut AlignedSlotAllocatorUnitTest);
        (*this).base.base.vptr =
            &raw const AlignedSlotAllocatorUnitTest_Allocate1_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        AlignedSlotAllocatorUnitTest::Allocate(this as *mut AlignedSlotAllocatorUnitTest, 1, 0);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(
                &raw mut gtest_ar,
                c"2".as_ptr(),
                c"allocator_.NextSlot(2)".as_ptr(),
                &2,
                &AlignedSlotAllocator::NextSlot(&raw const (*this).base.allocator_, 2),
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
                        c"../../test/unittests/codegen/aligned-slot-allocator-unittest.cc".as_ptr(),
                        56,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(
                &raw mut gtest_ar,
                c"4".as_ptr(),
                c"allocator_.NextSlot(4)".as_ptr(),
                &4,
                &AlignedSlotAllocator::NextSlot(&raw const (*this).base.allocator_, 4),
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
                        c"../../test/unittests/codegen/aligned-slot-allocator-unittest.cc".as_ptr(),
                        57,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_6.live(), a_5);
                }
            }
        }
        AlignedSlotAllocatorUnitTest::Allocate(this as *mut AlignedSlotAllocatorUnitTest, 1, 1);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(
                &raw mut gtest_ar,
                c"2".as_ptr(),
                c"allocator_.NextSlot(2)".as_ptr(),
                &2,
                &AlignedSlotAllocator::NextSlot(&raw const (*this).base.allocator_, 2),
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
                        c"../../test/unittests/codegen/aligned-slot-allocator-unittest.cc".as_ptr(),
                        60,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_9.live(), a_8);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(
                &raw mut gtest_ar,
                c"4".as_ptr(),
                c"allocator_.NextSlot(4)".as_ptr(),
                &4,
                &AlignedSlotAllocator::NextSlot(&raw const (*this).base.allocator_, 4),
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
                        c"../../test/unittests/codegen/aligned-slot-allocator-unittest.cc".as_ptr(),
                        61,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_12.live(), a_11);
                }
            }
        }
        AlignedSlotAllocatorUnitTest::Allocate(this as *mut AlignedSlotAllocatorUnitTest, 1, 2);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(
                &raw mut gtest_ar,
                c"4".as_ptr(),
                c"allocator_.NextSlot(2)".as_ptr(),
                &4,
                &AlignedSlotAllocator::NextSlot(&raw const (*this).base.allocator_, 2),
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
                        c"../../test/unittests/codegen/aligned-slot-allocator-unittest.cc".as_ptr(),
                        64,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_15.live(), a_14);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(
                &raw mut gtest_ar,
                c"4".as_ptr(),
                c"allocator_.NextSlot(4)".as_ptr(),
                &4,
                &AlignedSlotAllocator::NextSlot(&raw const (*this).base.allocator_, 4),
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
                        c"../../test/unittests/codegen/aligned-slot-allocator-unittest.cc".as_ptr(),
                        65,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_18.live(), a_17);
                }
            }
        }
        AlignedSlotAllocatorUnitTest::Allocate(this as *mut AlignedSlotAllocatorUnitTest, 1, 3);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(
                &raw mut gtest_ar,
                c"4".as_ptr(),
                c"allocator_.NextSlot(2)".as_ptr(),
                &4,
                &AlignedSlotAllocator::NextSlot(&raw const (*this).base.allocator_, 2),
            );
            let _gtest_ar_7 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_19, Message);
                    rt::temp!(t_21, AssertHelper);
                    Message::ctor(t_19.p());
                    let a_20 = t_19.live() as *const Message;
                    AssertHelper::ctor(
                        t_21.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/codegen/aligned-slot-allocator-unittest.cc".as_ptr(),
                        68,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_21.live(), a_20);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(
                &raw mut gtest_ar,
                c"4".as_ptr(),
                c"allocator_.NextSlot(4)".as_ptr(),
                &4,
                &AlignedSlotAllocator::NextSlot(&raw const (*this).base.allocator_, 4),
            );
            let _gtest_ar_8 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_22, Message);
                    rt::temp!(t_24, AssertHelper);
                    Message::ctor(t_22.p());
                    let a_23 = t_22.live() as *const Message;
                    AssertHelper::ctor(
                        t_24.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/codegen/aligned-slot-allocator-unittest.cc".as_ptr(),
                        69,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_24.live(), a_23);
                }
            }
        }
        // Make sure we use 1-fragments.
        AlignedSlotAllocatorUnitTest::Allocate(this as *mut AlignedSlotAllocatorUnitTest, 1, 4);
        AlignedSlotAllocatorUnitTest::Allocate(this as *mut AlignedSlotAllocatorUnitTest, 2, 6);
        AlignedSlotAllocatorUnitTest::Allocate(this as *mut AlignedSlotAllocatorUnitTest, 1, 5);
        // Make sure we use 2-fragments.
        AlignedSlotAllocatorUnitTest::Allocate(this as *mut AlignedSlotAllocatorUnitTest, 2, 8);
        AlignedSlotAllocatorUnitTest::Allocate(this as *mut AlignedSlotAllocatorUnitTest, 1, 10);
        AlignedSlotAllocatorUnitTest::Allocate(this as *mut AlignedSlotAllocatorUnitTest, 1, 11);
    }
}

pub static AlignedSlotAllocatorUnitTest_Allocate1_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_AlignedSlotAllocatorUnitTest_Allocate1_Test_test_info_() {
    *AlignedSlotAllocatorUnitTest_Allocate1_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, __Cr_unique_ptr_c676_6c676);
        <basic_string<i8>>::ctor_0(t_1.p(), c"AlignedSlotAllocatorUnitTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"Allocate1".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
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
            GetTypeId_AlignedSlotAllocatorUnitTest(),
            SuiteApiResolver::<AlignedSlotAllocatorUnitTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/codegen/aligned-slot-allocator-unittest.cc".as_ptr(),
                54,
            ),
            SuiteApiResolver::<AlignedSlotAllocatorUnitTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/codegen/aligned-slot-allocator-unittest.cc".as_ptr(),
                54,
            ),
            __Cr_unique_ptr_c676_6c676::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<AlignedSlotAllocatorUnitTest_Allocate1_Test>>(
                    TestFactoryImpl::<AlignedSlotAllocatorUnitTest_Allocate1_Test>::internal_new_7fc20(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl AlignedSlotAllocatorUnitTest_Allocate1_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        AlignedSlotAllocatorUnitTest::dtor(this as *mut AlignedSlotAllocatorUnitTest);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AlignedSlotAllocatorUnitTest_Allocate2_Test {
    pub base: AlignedSlotAllocatorUnitTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AlignedSlotAllocatorUnitTest_Allocate2_Test_vtable {
    pub destroy: unsafe fn(*mut AlignedSlotAllocatorUnitTest_Allocate2_Test),
    pub delete: unsafe fn(*mut AlignedSlotAllocatorUnitTest_Allocate2_Test),
    pub SetUp: unsafe fn(*mut AlignedSlotAllocatorUnitTest_Allocate2_Test),
    pub TearDown: unsafe fn(*mut AlignedSlotAllocatorUnitTest_Allocate2_Test),
    pub TestBody: unsafe fn(*mut AlignedSlotAllocatorUnitTest_Allocate2_Test),
    pub Setup: unsafe fn(*mut AlignedSlotAllocatorUnitTest_Allocate2_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static AlignedSlotAllocatorUnitTest_Allocate2_Test_VTABLE: rt::Const<(
    rt::VTable<AlignedSlotAllocatorUnitTest_Allocate2_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: AlignedSlotAllocatorUnitTest_Allocate2_Test_vtable {
        destroy: AlignedSlotAllocatorUnitTest_Allocate2_Test::dtor,
        delete: |p0| unsafe {
            AlignedSlotAllocatorUnitTest_Allocate2_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: AlignedSlotAllocatorUnitTest_Allocate2_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl AlignedSlotAllocatorUnitTest_Allocate2_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        AlignedSlotAllocatorUnitTest::ctor(this as *mut AlignedSlotAllocatorUnitTest);
        (*this).base.base.vptr =
            &raw const AlignedSlotAllocatorUnitTest_Allocate2_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        AlignedSlotAllocatorUnitTest::Allocate(this as *mut AlignedSlotAllocatorUnitTest, 2, 0);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(
                &raw mut gtest_ar,
                c"2".as_ptr(),
                c"allocator_.NextSlot(1)".as_ptr(),
                &2,
                &AlignedSlotAllocator::NextSlot(&raw const (*this).base.allocator_, 1),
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
                        c"../../test/unittests/codegen/aligned-slot-allocator-unittest.cc".as_ptr(),
                        84,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(
                &raw mut gtest_ar,
                c"4".as_ptr(),
                c"allocator_.NextSlot(4)".as_ptr(),
                &4,
                &AlignedSlotAllocator::NextSlot(&raw const (*this).base.allocator_, 4),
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
                        c"../../test/unittests/codegen/aligned-slot-allocator-unittest.cc".as_ptr(),
                        85,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_6.live(), a_5);
                }
            }
        }
        AlignedSlotAllocatorUnitTest::Allocate(this as *mut AlignedSlotAllocatorUnitTest, 2, 2);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(
                &raw mut gtest_ar,
                c"4".as_ptr(),
                c"allocator_.NextSlot(1)".as_ptr(),
                &4,
                &AlignedSlotAllocator::NextSlot(&raw const (*this).base.allocator_, 1),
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
                        c"../../test/unittests/codegen/aligned-slot-allocator-unittest.cc".as_ptr(),
                        88,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_9.live(), a_8);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(
                &raw mut gtest_ar,
                c"4".as_ptr(),
                c"allocator_.NextSlot(4)".as_ptr(),
                &4,
                &AlignedSlotAllocator::NextSlot(&raw const (*this).base.allocator_, 4),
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
                        c"../../test/unittests/codegen/aligned-slot-allocator-unittest.cc".as_ptr(),
                        89,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_12.live(), a_11);
                }
            }
        }
        // Make sure we use 2-fragments.
        AlignedSlotAllocatorUnitTest::Allocate(this as *mut AlignedSlotAllocatorUnitTest, 1, 4);
        AlignedSlotAllocatorUnitTest::Allocate(this as *mut AlignedSlotAllocatorUnitTest, 2, 6);
        AlignedSlotAllocatorUnitTest::Allocate(this as *mut AlignedSlotAllocatorUnitTest, 2, 8);
    }
}

pub static AlignedSlotAllocatorUnitTest_Allocate2_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_AlignedSlotAllocatorUnitTest_Allocate2_Test_test_info_() {
    *AlignedSlotAllocatorUnitTest_Allocate2_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_3984);
        <basic_string<i8>>::ctor_0(t_1.p(), c"AlignedSlotAllocatorUnitTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"Allocate2".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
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
            GetTypeId_AlignedSlotAllocatorUnitTest(),
            SuiteApiResolver::<AlignedSlotAllocatorUnitTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/codegen/aligned-slot-allocator-unittest.cc".as_ptr(),
                82,
            ),
            SuiteApiResolver::<AlignedSlotAllocatorUnitTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/codegen/aligned-slot-allocator-unittest.cc".as_ptr(),
                82,
            ),
            unique_ptr_3984::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<AlignedSlotAllocatorUnitTest_Allocate2_Test>>(
                    TestFactoryImpl::<AlignedSlotAllocatorUnitTest_Allocate2_Test>::internal_new_7e435(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl AlignedSlotAllocatorUnitTest_Allocate2_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        AlignedSlotAllocatorUnitTest::dtor(this as *mut AlignedSlotAllocatorUnitTest);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AlignedSlotAllocatorUnitTest_Allocate4_Test {
    pub base: AlignedSlotAllocatorUnitTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AlignedSlotAllocatorUnitTest_Allocate4_Test_vtable {
    pub destroy: unsafe fn(*mut AlignedSlotAllocatorUnitTest_Allocate4_Test),
    pub delete: unsafe fn(*mut AlignedSlotAllocatorUnitTest_Allocate4_Test),
    pub SetUp: unsafe fn(*mut AlignedSlotAllocatorUnitTest_Allocate4_Test),
    pub TearDown: unsafe fn(*mut AlignedSlotAllocatorUnitTest_Allocate4_Test),
    pub TestBody: unsafe fn(*mut AlignedSlotAllocatorUnitTest_Allocate4_Test),
    pub Setup: unsafe fn(*mut AlignedSlotAllocatorUnitTest_Allocate4_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static AlignedSlotAllocatorUnitTest_Allocate4_Test_VTABLE: rt::Const<(
    rt::VTable<AlignedSlotAllocatorUnitTest_Allocate4_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: AlignedSlotAllocatorUnitTest_Allocate4_Test_vtable {
        destroy: AlignedSlotAllocatorUnitTest_Allocate4_Test::dtor,
        delete: |p0| unsafe {
            AlignedSlotAllocatorUnitTest_Allocate4_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: AlignedSlotAllocatorUnitTest_Allocate4_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl AlignedSlotAllocatorUnitTest_Allocate4_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        AlignedSlotAllocatorUnitTest::ctor(this as *mut AlignedSlotAllocatorUnitTest);
        (*this).base.base.vptr =
            &raw const AlignedSlotAllocatorUnitTest_Allocate4_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        AlignedSlotAllocatorUnitTest::Allocate(this as *mut AlignedSlotAllocatorUnitTest, 4, 0);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(
                &raw mut gtest_ar,
                c"4".as_ptr(),
                c"allocator_.NextSlot(1)".as_ptr(),
                &4,
                &AlignedSlotAllocator::NextSlot(&raw const (*this).base.allocator_, 1),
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
                        c"../../test/unittests/codegen/aligned-slot-allocator-unittest.cc".as_ptr(),
                        99,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(
                &raw mut gtest_ar,
                c"4".as_ptr(),
                c"allocator_.NextSlot(2)".as_ptr(),
                &4,
                &AlignedSlotAllocator::NextSlot(&raw const (*this).base.allocator_, 2),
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
                        c"../../test/unittests/codegen/aligned-slot-allocator-unittest.cc".as_ptr(),
                        100,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_6.live(), a_5);
                }
            }
        }
        AlignedSlotAllocatorUnitTest::Allocate(this as *mut AlignedSlotAllocatorUnitTest, 1, 4);
        AlignedSlotAllocatorUnitTest::Allocate(this as *mut AlignedSlotAllocatorUnitTest, 4, 8);
        AlignedSlotAllocatorUnitTest::Allocate(this as *mut AlignedSlotAllocatorUnitTest, 2, 6);
        AlignedSlotAllocatorUnitTest::Allocate(this as *mut AlignedSlotAllocatorUnitTest, 4, 12);
    }
}

pub static AlignedSlotAllocatorUnitTest_Allocate4_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_AlignedSlotAllocatorUnitTest_Allocate4_Test_test_info_() {
    *AlignedSlotAllocatorUnitTest_Allocate4_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_f743);
        <basic_string<i8>>::ctor_0(t_1.p(), c"AlignedSlotAllocatorUnitTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"Allocate4".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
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
            GetTypeId_AlignedSlotAllocatorUnitTest(),
            SuiteApiResolver::<AlignedSlotAllocatorUnitTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/codegen/aligned-slot-allocator-unittest.cc".as_ptr(),
                97,
            ),
            SuiteApiResolver::<AlignedSlotAllocatorUnitTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/codegen/aligned-slot-allocator-unittest.cc".as_ptr(),
                97,
            ),
            unique_ptr_f743::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<AlignedSlotAllocatorUnitTest_Allocate4_Test>>(
                    TestFactoryImpl::<AlignedSlotAllocatorUnitTest_Allocate4_Test>::internal_new_e56cc(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl AlignedSlotAllocatorUnitTest_Allocate4_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        AlignedSlotAllocatorUnitTest::dtor(this as *mut AlignedSlotAllocatorUnitTest);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AlignedSlotAllocatorUnitTest_AllocateUnaligned_Test {
    pub base: AlignedSlotAllocatorUnitTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AlignedSlotAllocatorUnitTest_AllocateUnaligned_Test_vtable {
    pub destroy: unsafe fn(*mut AlignedSlotAllocatorUnitTest_AllocateUnaligned_Test),
    pub delete: unsafe fn(*mut AlignedSlotAllocatorUnitTest_AllocateUnaligned_Test),
    pub SetUp: unsafe fn(*mut AlignedSlotAllocatorUnitTest_AllocateUnaligned_Test),
    pub TearDown: unsafe fn(*mut AlignedSlotAllocatorUnitTest_AllocateUnaligned_Test),
    pub TestBody: unsafe fn(*mut AlignedSlotAllocatorUnitTest_AllocateUnaligned_Test),
    pub Setup:
        unsafe fn(*mut AlignedSlotAllocatorUnitTest_AllocateUnaligned_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static AlignedSlotAllocatorUnitTest_AllocateUnaligned_Test_VTABLE: rt::Const<(
    rt::VTable<AlignedSlotAllocatorUnitTest_AllocateUnaligned_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: AlignedSlotAllocatorUnitTest_AllocateUnaligned_Test_vtable {
        destroy: AlignedSlotAllocatorUnitTest_AllocateUnaligned_Test::dtor,
        delete: |p0| unsafe {
            AlignedSlotAllocatorUnitTest_AllocateUnaligned_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: AlignedSlotAllocatorUnitTest_AllocateUnaligned_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl AlignedSlotAllocatorUnitTest_AllocateUnaligned_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        AlignedSlotAllocatorUnitTest::ctor(this as *mut AlignedSlotAllocatorUnitTest);
        (*this).base.base.vptr =
            &raw const AlignedSlotAllocatorUnitTest_AllocateUnaligned_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        AlignedSlotAllocatorUnitTest::AllocateUnaligned(this as *mut AlignedSlotAllocatorUnitTest, 1, 0, 1, 2, 4);
        AlignedSlotAllocatorUnitTest::AllocateUnaligned(this as *mut AlignedSlotAllocatorUnitTest, 1, 1, 2, 2, 4);
        AlignedSlotAllocatorUnitTest::Allocate(this as *mut AlignedSlotAllocatorUnitTest, 1, 2);
        AlignedSlotAllocatorUnitTest::AllocateUnaligned(this as *mut AlignedSlotAllocatorUnitTest, 2, 3, 5, 6, 8);
        // Advance to leave 1- and 2- fragments below Size.
        AlignedSlotAllocatorUnitTest::Allocate(this as *mut AlignedSlotAllocatorUnitTest, 4, 8);
        // AllocateUnaligned should allocate at the end, and clear fragments.
        AlignedSlotAllocatorUnitTest::AllocateUnaligned(this as *mut AlignedSlotAllocatorUnitTest, 0, 12, 12, 12, 12);
    }
}

pub static AlignedSlotAllocatorUnitTest_AllocateUnaligned_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_AlignedSlotAllocatorUnitTest_AllocateUnaligned_Test_test_info_() {
    *AlignedSlotAllocatorUnitTest_AllocateUnaligned_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_0e18);
        <basic_string<i8>>::ctor_0(t_1.p(), c"AlignedSlotAllocatorUnitTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"AllocateUnaligned".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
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
            GetTypeId_AlignedSlotAllocatorUnitTest(),
            SuiteApiResolver::<AlignedSlotAllocatorUnitTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/codegen/aligned-slot-allocator-unittest.cc".as_ptr(),
                109,
            ),
            SuiteApiResolver::<AlignedSlotAllocatorUnitTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/codegen/aligned-slot-allocator-unittest.cc".as_ptr(),
                109,
            ),
            unique_ptr_0e18::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<AlignedSlotAllocatorUnitTest_AllocateUnaligned_Test>>(
                    TestFactoryImpl::<AlignedSlotAllocatorUnitTest_AllocateUnaligned_Test>::internal_new_37093(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl AlignedSlotAllocatorUnitTest_AllocateUnaligned_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        AlignedSlotAllocatorUnitTest::dtor(this as *mut AlignedSlotAllocatorUnitTest);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AlignedSlotAllocatorUnitTest_LargeAllocateUnaligned_Test {
    pub base: AlignedSlotAllocatorUnitTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AlignedSlotAllocatorUnitTest_LargeAllocateUnaligned_Test_vtable {
    pub destroy: unsafe fn(*mut AlignedSlotAllocatorUnitTest_LargeAllocateUnaligned_Test),
    pub delete: unsafe fn(*mut AlignedSlotAllocatorUnitTest_LargeAllocateUnaligned_Test),
    pub SetUp: unsafe fn(*mut AlignedSlotAllocatorUnitTest_LargeAllocateUnaligned_Test),
    pub TearDown: unsafe fn(*mut AlignedSlotAllocatorUnitTest_LargeAllocateUnaligned_Test),
    pub TestBody: unsafe fn(*mut AlignedSlotAllocatorUnitTest_LargeAllocateUnaligned_Test),
    pub Setup: unsafe fn(
        *mut AlignedSlotAllocatorUnitTest_LargeAllocateUnaligned_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static AlignedSlotAllocatorUnitTest_LargeAllocateUnaligned_Test_VTABLE: rt::Const<(
    rt::VTable<AlignedSlotAllocatorUnitTest_LargeAllocateUnaligned_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: AlignedSlotAllocatorUnitTest_LargeAllocateUnaligned_Test_vtable {
        destroy: AlignedSlotAllocatorUnitTest_LargeAllocateUnaligned_Test::dtor,
        delete: |p0| unsafe {
            AlignedSlotAllocatorUnitTest_LargeAllocateUnaligned_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: AlignedSlotAllocatorUnitTest_LargeAllocateUnaligned_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl AlignedSlotAllocatorUnitTest_LargeAllocateUnaligned_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        AlignedSlotAllocatorUnitTest::ctor(this as *mut AlignedSlotAllocatorUnitTest);
        (*this).base.base.vptr =
            &raw const AlignedSlotAllocatorUnitTest_LargeAllocateUnaligned_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        AlignedSlotAllocatorUnitTest::AllocateUnaligned(this as *mut AlignedSlotAllocatorUnitTest, 11, 0, 11, 12, 12);
        AlignedSlotAllocatorUnitTest::AllocateUnaligned(this as *mut AlignedSlotAllocatorUnitTest, 11, 11, 22, 22, 24);
        AlignedSlotAllocatorUnitTest::AllocateUnaligned(this as *mut AlignedSlotAllocatorUnitTest, 13, 22, 35, 36, 36);
    }
}

pub static AlignedSlotAllocatorUnitTest_LargeAllocateUnaligned_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_AlignedSlotAllocatorUnitTest_LargeAllocateUnaligned_Test_test_info_() {
    *AlignedSlotAllocatorUnitTest_LargeAllocateUnaligned_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, __Cr_unique_ptr_9737_29737);
        <basic_string<i8>>::ctor_0(t_1.p(), c"AlignedSlotAllocatorUnitTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"LargeAllocateUnaligned".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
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
            GetTypeId_AlignedSlotAllocatorUnitTest(),
            SuiteApiResolver::<AlignedSlotAllocatorUnitTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/codegen/aligned-slot-allocator-unittest.cc".as_ptr(),
                124,
            ),
            SuiteApiResolver::<AlignedSlotAllocatorUnitTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/codegen/aligned-slot-allocator-unittest.cc".as_ptr(),
                124,
            ),
            __Cr_unique_ptr_9737_29737::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<AlignedSlotAllocatorUnitTest_LargeAllocateUnaligned_Test>>(
                    TestFactoryImpl::<AlignedSlotAllocatorUnitTest_LargeAllocateUnaligned_Test>::internal_new_27d35(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl AlignedSlotAllocatorUnitTest_LargeAllocateUnaligned_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        AlignedSlotAllocatorUnitTest::dtor(this as *mut AlignedSlotAllocatorUnitTest);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AlignedSlotAllocatorUnitTest_Size_Test {
    pub base: AlignedSlotAllocatorUnitTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AlignedSlotAllocatorUnitTest_Size_Test_vtable {
    pub destroy: unsafe fn(*mut AlignedSlotAllocatorUnitTest_Size_Test),
    pub delete: unsafe fn(*mut AlignedSlotAllocatorUnitTest_Size_Test),
    pub SetUp: unsafe fn(*mut AlignedSlotAllocatorUnitTest_Size_Test),
    pub TearDown: unsafe fn(*mut AlignedSlotAllocatorUnitTest_Size_Test),
    pub TestBody: unsafe fn(*mut AlignedSlotAllocatorUnitTest_Size_Test),
    pub Setup: unsafe fn(*mut AlignedSlotAllocatorUnitTest_Size_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static AlignedSlotAllocatorUnitTest_Size_Test_VTABLE: rt::Const<(
    rt::VTable<AlignedSlotAllocatorUnitTest_Size_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: AlignedSlotAllocatorUnitTest_Size_Test_vtable {
        destroy: AlignedSlotAllocatorUnitTest_Size_Test::dtor,
        delete: |p0| unsafe {
            AlignedSlotAllocatorUnitTest_Size_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: AlignedSlotAllocatorUnitTest_Size_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl AlignedSlotAllocatorUnitTest_Size_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        AlignedSlotAllocatorUnitTest::ctor(this as *mut AlignedSlotAllocatorUnitTest);
        (*this).base.base.vptr = &raw const AlignedSlotAllocatorUnitTest_Size_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        AlignedSlotAllocator::Allocate(&raw mut (*this).base.allocator_, 1);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(
                &raw mut gtest_ar,
                c"1".as_ptr(),
                c"allocator_.Size()".as_ptr(),
                &1,
                &(*this).base.allocator_.Size(),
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
                        c"../../test/unittests/codegen/aligned-slot-allocator-unittest.cc".as_ptr(),
                        132,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
            }
        }
        // Allocate 2, leaving a fragment at 1. Size should be at 4.
        AlignedSlotAllocator::Allocate(&raw mut (*this).base.allocator_, 2);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(
                &raw mut gtest_ar,
                c"4".as_ptr(),
                c"allocator_.Size()".as_ptr(),
                &4,
                &(*this).base.allocator_.Size(),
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
                        c"../../test/unittests/codegen/aligned-slot-allocator-unittest.cc".as_ptr(),
                        135,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_6.live(), a_5);
                }
            }
        }
        // Allocate should consume fragment.
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(
                &raw mut gtest_ar,
                c"1".as_ptr(),
                c"allocator_.Allocate(1)".as_ptr(),
                &1,
                &AlignedSlotAllocator::Allocate(&raw mut (*this).base.allocator_, 1),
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
                        c"../../test/unittests/codegen/aligned-slot-allocator-unittest.cc".as_ptr(),
                        137,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_9.live(), a_8);
                }
            }
        }
        // Size should still be 4.
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(
                &raw mut gtest_ar,
                c"4".as_ptr(),
                c"allocator_.Size()".as_ptr(),
                &4,
                &(*this).base.allocator_.Size(),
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
                        c"../../test/unittests/codegen/aligned-slot-allocator-unittest.cc".as_ptr(),
                        139,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_12.live(), a_11);
                }
            }
        }
    }
}

pub static AlignedSlotAllocatorUnitTest_Size_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_AlignedSlotAllocatorUnitTest_Size_Test_test_info_() {
    *AlignedSlotAllocatorUnitTest_Size_Test_test_info_.start() =
        {
            rt::temp!(t_1, basic_string<i8>);
            rt::temp!(t_3, basic_string<i8>);
            rt::temp!(t_2, CodeLocation);
            rt::temp!(t_4, unique_ptr_80de);
            <basic_string<i8>>::ctor_0(t_1.p(), c"AlignedSlotAllocatorUnitTest".as_ptr(), rt::zeroed!(allocator<i8>));
            MakeAndRegisterTestInfo(
                t_1.live(),
                c"Size".as_ptr(),
                std::ptr::null::<i8>(),
                std::ptr::null::<i8>(),
                {
                    CodeLocation::ctor_string(
                        t_2.p(),
                        {
                            <basic_string<i8>>::ctor_0(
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
                GetTypeId_AlignedSlotAllocatorUnitTest(),
                SuiteApiResolver::<AlignedSlotAllocatorUnitTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                    c"../../test/unittests/codegen/aligned-slot-allocator-unittest.cc".as_ptr(),
                    130,
                ),
                SuiteApiResolver::<AlignedSlotAllocatorUnitTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                    c"../../test/unittests/codegen/aligned-slot-allocator-unittest.cc".as_ptr(),
                    130,
                ),
                unique_ptr_80de::release({
                    *t_4.p() = make_unique_T_712::<TestFactoryImpl<AlignedSlotAllocatorUnitTest_Size_Test>>(
                        TestFactoryImpl::<AlignedSlotAllocatorUnitTest_Size_Test>::internal_new_5501b(),
                    );
                    t_4.live()
                }) as *mut TestFactoryBase,
            )
        };
}

impl AlignedSlotAllocatorUnitTest_Size_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        AlignedSlotAllocatorUnitTest::dtor(this as *mut AlignedSlotAllocatorUnitTest);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AlignedSlotAllocatorUnitTest_Align_Test {
    pub base: AlignedSlotAllocatorUnitTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AlignedSlotAllocatorUnitTest_Align_Test_vtable {
    pub destroy: unsafe fn(*mut AlignedSlotAllocatorUnitTest_Align_Test),
    pub delete: unsafe fn(*mut AlignedSlotAllocatorUnitTest_Align_Test),
    pub SetUp: unsafe fn(*mut AlignedSlotAllocatorUnitTest_Align_Test),
    pub TearDown: unsafe fn(*mut AlignedSlotAllocatorUnitTest_Align_Test),
    pub TestBody: unsafe fn(*mut AlignedSlotAllocatorUnitTest_Align_Test),
    pub Setup: unsafe fn(*mut AlignedSlotAllocatorUnitTest_Align_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static AlignedSlotAllocatorUnitTest_Align_Test_VTABLE: rt::Const<(
    rt::VTable<AlignedSlotAllocatorUnitTest_Align_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: AlignedSlotAllocatorUnitTest_Align_Test_vtable {
        destroy: AlignedSlotAllocatorUnitTest_Align_Test::dtor,
        delete: |p0| unsafe {
            AlignedSlotAllocatorUnitTest_Align_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: AlignedSlotAllocatorUnitTest_Align_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl AlignedSlotAllocatorUnitTest_Align_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        AlignedSlotAllocatorUnitTest::ctor(this as *mut AlignedSlotAllocatorUnitTest);
        (*this).base.base.vptr =
            &raw const AlignedSlotAllocatorUnitTest_Align_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(
                &raw mut gtest_ar,
                c"0".as_ptr(),
                c"allocator_.Align(1)".as_ptr(),
                &0,
                &AlignedSlotAllocator::Align(&raw mut (*this).base.allocator_, 1),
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
                        c"../../test/unittests/codegen/aligned-slot-allocator-unittest.cc".as_ptr(),
                        143,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(
                &raw mut gtest_ar,
                c"0".as_ptr(),
                c"allocator_.Size()".as_ptr(),
                &0,
                &(*this).base.allocator_.Size(),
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
                        c"../../test/unittests/codegen/aligned-slot-allocator-unittest.cc".as_ptr(),
                        144,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_6.live(), a_5);
                }
            }
        }
        // Allocate 1 to become misaligned.
        AlignedSlotAllocatorUnitTest::Allocate(this as *mut AlignedSlotAllocatorUnitTest, 1, 0);
        // 4-align.
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(
                &raw mut gtest_ar,
                c"3".as_ptr(),
                c"allocator_.Align(4)".as_ptr(),
                &3,
                &AlignedSlotAllocator::Align(&raw mut (*this).base.allocator_, 4),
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
                        c"../../test/unittests/codegen/aligned-slot-allocator-unittest.cc".as_ptr(),
                        150,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_9.live(), a_8);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(
                &raw mut gtest_ar,
                c"4".as_ptr(),
                c"allocator_.NextSlot(1)".as_ptr(),
                &4,
                &AlignedSlotAllocator::NextSlot(&raw const (*this).base.allocator_, 1),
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
                        c"../../test/unittests/codegen/aligned-slot-allocator-unittest.cc".as_ptr(),
                        151,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_12.live(), a_11);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(
                &raw mut gtest_ar,
                c"4".as_ptr(),
                c"allocator_.NextSlot(2)".as_ptr(),
                &4,
                &AlignedSlotAllocator::NextSlot(&raw const (*this).base.allocator_, 2),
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
                        c"../../test/unittests/codegen/aligned-slot-allocator-unittest.cc".as_ptr(),
                        152,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_15.live(), a_14);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(
                &raw mut gtest_ar,
                c"4".as_ptr(),
                c"allocator_.NextSlot(4)".as_ptr(),
                &4,
                &AlignedSlotAllocator::NextSlot(&raw const (*this).base.allocator_, 4),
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
                        c"../../test/unittests/codegen/aligned-slot-allocator-unittest.cc".as_ptr(),
                        153,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_18.live(), a_17);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(
                &raw mut gtest_ar,
                c"4".as_ptr(),
                c"allocator_.Size()".as_ptr(),
                &4,
                &(*this).base.allocator_.Size(),
            );
            let _gtest_ar_7 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_19, Message);
                    rt::temp!(t_21, AssertHelper);
                    Message::ctor(t_19.p());
                    let a_20 = t_19.live() as *const Message;
                    AssertHelper::ctor(
                        t_21.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/codegen/aligned-slot-allocator-unittest.cc".as_ptr(),
                        154,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_21.live(), a_20);
                }
            }
        }
        // Allocate 2 to become misaligned.
        AlignedSlotAllocatorUnitTest::Allocate(this as *mut AlignedSlotAllocatorUnitTest, 2, 4);
        // 4-align.
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(
                &raw mut gtest_ar,
                c"2".as_ptr(),
                c"allocator_.Align(4)".as_ptr(),
                &2,
                &AlignedSlotAllocator::Align(&raw mut (*this).base.allocator_, 4),
            );
            let _gtest_ar_8 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_22, Message);
                    rt::temp!(t_24, AssertHelper);
                    Message::ctor(t_22.p());
                    let a_23 = t_22.live() as *const Message;
                    AssertHelper::ctor(
                        t_24.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/codegen/aligned-slot-allocator-unittest.cc".as_ptr(),
                        160,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_24.live(), a_23);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(
                &raw mut gtest_ar,
                c"8".as_ptr(),
                c"allocator_.NextSlot(1)".as_ptr(),
                &8,
                &AlignedSlotAllocator::NextSlot(&raw const (*this).base.allocator_, 1),
            );
            let _gtest_ar_9 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_25, Message);
                    rt::temp!(t_27, AssertHelper);
                    Message::ctor(t_25.p());
                    let a_26 = t_25.live() as *const Message;
                    AssertHelper::ctor(
                        t_27.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/codegen/aligned-slot-allocator-unittest.cc".as_ptr(),
                        161,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_27.live(), a_26);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(
                &raw mut gtest_ar,
                c"8".as_ptr(),
                c"allocator_.NextSlot(2)".as_ptr(),
                &8,
                &AlignedSlotAllocator::NextSlot(&raw const (*this).base.allocator_, 2),
            );
            let _gtest_ar_10 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_28, Message);
                    rt::temp!(t_30, AssertHelper);
                    Message::ctor(t_28.p());
                    let a_29 = t_28.live() as *const Message;
                    AssertHelper::ctor(
                        t_30.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/codegen/aligned-slot-allocator-unittest.cc".as_ptr(),
                        162,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_30.live(), a_29);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(
                &raw mut gtest_ar,
                c"8".as_ptr(),
                c"allocator_.NextSlot(4)".as_ptr(),
                &8,
                &AlignedSlotAllocator::NextSlot(&raw const (*this).base.allocator_, 4),
            );
            let _gtest_ar_11 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_31, Message);
                    rt::temp!(t_33, AssertHelper);
                    Message::ctor(t_31.p());
                    let a_32 = t_31.live() as *const Message;
                    AssertHelper::ctor(
                        t_33.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/codegen/aligned-slot-allocator-unittest.cc".as_ptr(),
                        163,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_33.live(), a_32);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(
                &raw mut gtest_ar,
                c"8".as_ptr(),
                c"allocator_.Size()".as_ptr(),
                &8,
                &(*this).base.allocator_.Size(),
            );
            let _gtest_ar_12 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_34, Message);
                    rt::temp!(t_36, AssertHelper);
                    Message::ctor(t_34.p());
                    let a_35 = t_34.live() as *const Message;
                    AssertHelper::ctor(
                        t_36.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/codegen/aligned-slot-allocator-unittest.cc".as_ptr(),
                        164,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_36.live(), a_35);
                }
            }
        }
        // No change when we're already aligned.
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(
                &raw mut gtest_ar,
                c"0".as_ptr(),
                c"allocator_.Align(2)".as_ptr(),
                &0,
                &AlignedSlotAllocator::Align(&raw mut (*this).base.allocator_, 2),
            );
            let _gtest_ar_13 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_37, Message);
                    rt::temp!(t_39, AssertHelper);
                    Message::ctor(t_37.p());
                    let a_38 = t_37.live() as *const Message;
                    AssertHelper::ctor(
                        t_39.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/codegen/aligned-slot-allocator-unittest.cc".as_ptr(),
                        167,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_39.live(), a_38);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(
                &raw mut gtest_ar,
                c"8".as_ptr(),
                c"allocator_.NextSlot(1)".as_ptr(),
                &8,
                &AlignedSlotAllocator::NextSlot(&raw const (*this).base.allocator_, 1),
            );
            let _gtest_ar_14 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_40, Message);
                    rt::temp!(t_42, AssertHelper);
                    Message::ctor(t_40.p());
                    let a_41 = t_40.live() as *const Message;
                    AssertHelper::ctor(
                        t_42.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/codegen/aligned-slot-allocator-unittest.cc".as_ptr(),
                        168,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_42.live(), a_41);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(
                &raw mut gtest_ar,
                c"8".as_ptr(),
                c"allocator_.NextSlot(2)".as_ptr(),
                &8,
                &AlignedSlotAllocator::NextSlot(&raw const (*this).base.allocator_, 2),
            );
            let _gtest_ar_15 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_43, Message);
                    rt::temp!(t_45, AssertHelper);
                    Message::ctor(t_43.p());
                    let a_44 = t_43.live() as *const Message;
                    AssertHelper::ctor(
                        t_45.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/codegen/aligned-slot-allocator-unittest.cc".as_ptr(),
                        169,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_45.live(), a_44);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(
                &raw mut gtest_ar,
                c"8".as_ptr(),
                c"allocator_.NextSlot(4)".as_ptr(),
                &8,
                &AlignedSlotAllocator::NextSlot(&raw const (*this).base.allocator_, 4),
            );
            let _gtest_ar_16 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_46, Message);
                    rt::temp!(t_48, AssertHelper);
                    Message::ctor(t_46.p());
                    let a_47 = t_46.live() as *const Message;
                    AssertHelper::ctor(
                        t_48.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/codegen/aligned-slot-allocator-unittest.cc".as_ptr(),
                        170,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_48.live(), a_47);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(
                &raw mut gtest_ar,
                c"8".as_ptr(),
                c"allocator_.Size()".as_ptr(),
                &8,
                &(*this).base.allocator_.Size(),
            );
            let _gtest_ar_17 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_49, Message);
                    rt::temp!(t_51, AssertHelper);
                    Message::ctor(t_49.p());
                    let a_50 = t_49.live() as *const Message;
                    AssertHelper::ctor(
                        t_51.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/codegen/aligned-slot-allocator-unittest.cc".as_ptr(),
                        171,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_51.live(), a_50);
                }
            }
        }
    }
}

pub static AlignedSlotAllocatorUnitTest_Align_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_AlignedSlotAllocatorUnitTest_Align_Test_test_info_() {
    *AlignedSlotAllocatorUnitTest_Align_Test_test_info_.start() =
        {
            rt::temp!(t_1, basic_string<i8>);
            rt::temp!(t_3, basic_string<i8>);
            rt::temp!(t_2, CodeLocation);
            rt::temp!(t_4, __Cr_unique_ptr_5d23_a5d23);
            <basic_string<i8>>::ctor_0(t_1.p(), c"AlignedSlotAllocatorUnitTest".as_ptr(), rt::zeroed!(allocator<i8>));
            MakeAndRegisterTestInfo(
                t_1.live(),
                c"Align".as_ptr(),
                std::ptr::null::<i8>(),
                std::ptr::null::<i8>(),
                {
                    CodeLocation::ctor_string(
                        t_2.p(),
                        {
                            <basic_string<i8>>::ctor_0(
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
                GetTypeId_AlignedSlotAllocatorUnitTest(),
                SuiteApiResolver::<AlignedSlotAllocatorUnitTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                    c"../../test/unittests/codegen/aligned-slot-allocator-unittest.cc".as_ptr(),
                    142,
                ),
                SuiteApiResolver::<AlignedSlotAllocatorUnitTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                    c"../../test/unittests/codegen/aligned-slot-allocator-unittest.cc".as_ptr(),
                    142,
                ),
                __Cr_unique_ptr_5d23_a5d23::release({
                    *t_4.p() = make_unique_T_712::<TestFactoryImpl<AlignedSlotAllocatorUnitTest_Align_Test>>(
                        TestFactoryImpl::<AlignedSlotAllocatorUnitTest_Align_Test>::internal_new_e90c1(),
                    );
                    t_4.live()
                }) as *mut TestFactoryBase,
            )
        };
}

impl AlignedSlotAllocatorUnitTest_Align_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        AlignedSlotAllocatorUnitTest::dtor(this as *mut AlignedSlotAllocatorUnitTest);
    }
}
