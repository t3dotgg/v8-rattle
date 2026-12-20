// Copyright 2021 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/compiler/frame-unittest.cc

use crate::lib::memory::{
    UniquePtrFrameTestAlignFrameTest, UniquePtrFrameTestAlignSavedCalleeRegisterSlotsTest,
    UniquePtrFrameTestAllocateSavedCalleeRegisterSlotsTest, UniquePtrFrameTestAllocateSpillSlotAlignedTest,
    UniquePtrFrameTestAllocateSpillSlotAlignedWithReturnsTest, UniquePtrFrameTestAllocateSpillSlotAndEndSpillAreaTest,
    UniquePtrFrameTestAllocateSpillSlotOverAlignedTest, UniquePtrFrameTestAllocateSpillSlotUnderAlignedTest,
    UniquePtrFrameTestConstructorTest, UniquePtrFrameTestEnsureReturnSlotsTest,
    UniquePtrFrameTestReserveSpillSlotsTest, allocator, make_unique,
};
use crate::lib::string::basic_string;
use crate::src::codegen::aligned_slot_allocator::AlignedSlotAllocator;
use crate::src::compiler::frame::Frame;
use crate::src::zone::zone::Zone;
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::get_type_id_frame_test;
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    AssertHelper, EqHelper, Test, TestInfo, TestSetupShouldBeSpelledSetUp, expect_eq, expect_eq_2, expect_eq_3,
    expect_eq_4,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::AssertionResult;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_test_part::TestPartResultType;
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, SuiteApiResolver, TestFactoryBase, TestFactoryImplVtable,
};
use crate::third_party::googletest::src::googletest::src::gtest::make_and_register_test_info;

pub const SLOT_SIZE: i32 = AlignedSlotAllocator::SLOT_SIZE;

pub const FIXED1: i32 = 1;

pub static FIXED1_STATIC: rt::Const<i32> = rt::Const::new(FIXED1);

pub const FIXED3: i32 = 3;

pub static FIXED3_STATIC: rt::Const<i32> = rt::Const::new(FIXED3);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FrameTest {
    pub base: Test,
}

impl FrameTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Test::construct(this as *mut Test);
        (*this).base.vptr = &raw const FRAME_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Test::destroy(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FrameTestVtable {
    pub destroy: unsafe fn(*mut FrameTest),
    pub delete: unsafe fn(*mut FrameTest),
    pub set_up: unsafe fn(*mut FrameTest),
    pub tear_down: unsafe fn(*mut FrameTest),
    pub test_body: unsafe fn(*mut FrameTest),
    pub setup: unsafe fn(*mut FrameTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static FRAME_TEST_VTABLE: rt::Const<(rt::VTable<FrameTestVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: FrameTestVtable {
        destroy: FrameTest::destroy,
        delete: |p0| unsafe {
            FrameTest::destroy(p0);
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
pub struct FrameTestConstructorTest {
    pub base: FrameTest,
}

impl FrameTestConstructorTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::local!(frame = Frame::construct(FIXED3, std::ptr::null_mut::<Zone>()));
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<i32, i32>(
                &raw mut gtest_ar,
                c"kFixed3".as_ptr(),
                c"frame.GetTotalFrameSlotCount()".as_ptr(),
                FIXED3_STATIC.p(),
                &Frame::get_total_frame_slot_count(frame),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/compiler/frame-unittest.cc".as_ptr(),
                        29,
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
                c"kFixed3".as_ptr(),
                c"frame.GetFixedSlotCount()".as_ptr(),
                FIXED3_STATIC.p(),
                &Frame::get_fixed_slot_count(frame),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/compiler/frame-unittest.cc".as_ptr(),
                        30,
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
                c"frame.GetSpillSlotCount()".as_ptr(),
                &0,
                &Frame::get_spill_slot_count(frame),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/compiler/frame-unittest.cc".as_ptr(),
                        31,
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
                c"frame.GetReturnSlotCount()".as_ptr(),
                &0,
                &Frame::get_return_slot_count(frame),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/compiler/frame-unittest.cc".as_ptr(),
                        32,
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
        rt::temp!(t_4, UniquePtrFrameTestConstructorTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"FrameTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"Constructor".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/compiler/frame-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    27,
                );
                t_2.live()
            },
            get_type_id_frame_test(),
            SuiteApiResolver::<FrameTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/frame-unittest.cc".as_ptr(),
                27,
            ),
            SuiteApiResolver::<FrameTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/frame-unittest.cc".as_ptr(),
                27,
            ),
            UniquePtrFrameTestConstructorTest::release({
                *t_4.p() =
                    make_unique::<TestFactoryImplVtable<FrameTestConstructorTest>>(TestFactoryImplVtable::<
                        FrameTestConstructorTest,
                    >::new_frame_test_constructor_test(
                    ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl FrameTestConstructorTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        FrameTest::construct(this as *mut FrameTest);
        (*this).base.base.vptr = &raw const FRAME_TEST_CONSTRUCTOR_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { FrameTest::destroy(this as *mut FrameTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FrameTestConstructorTestVtable {
    pub destroy: unsafe fn(*mut FrameTestConstructorTest),
    pub delete: unsafe fn(*mut FrameTestConstructorTest),
    pub set_up: unsafe fn(*mut FrameTestConstructorTest),
    pub tear_down: unsafe fn(*mut FrameTestConstructorTest),
    pub test_body: unsafe fn(*mut FrameTestConstructorTest),
    pub setup: unsafe fn(*mut FrameTestConstructorTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static FRAME_TEST_CONSTRUCTOR_TEST_VTABLE: rt::Const<(rt::VTable<FrameTestConstructorTestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: FrameTestConstructorTestVtable {
            destroy: FrameTestConstructorTest::destroy,
            delete: |p0| unsafe {
                FrameTestConstructorTest::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
            tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
            test_body: FrameTestConstructorTest::test_body,
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FrameTestReserveSpillSlotsTest {
    pub base: FrameTest,
}

impl FrameTestReserveSpillSlotsTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::local!(frame = Frame::construct(FIXED3, std::ptr::null_mut::<Zone>()));
        let reserve2: i32 = 2;
        Frame::reserve_spill_slots(frame, reserve2 as usize);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<i32, i32>(
                &raw mut gtest_ar,
                c"kFixed3 + kReserve2".as_ptr(),
                c"frame.GetTotalFrameSlotCount()".as_ptr(),
                &(FIXED3 + 2),
                &Frame::get_total_frame_slot_count(frame),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/compiler/frame-unittest.cc".as_ptr(),
                        40,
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
                c"kFixed3".as_ptr(),
                c"frame.GetFixedSlotCount()".as_ptr(),
                FIXED3_STATIC.p(),
                &Frame::get_fixed_slot_count(frame),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/compiler/frame-unittest.cc".as_ptr(),
                        41,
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
                c"kReserve2".as_ptr(),
                c"frame.GetSpillSlotCount()".as_ptr(),
                &raw const reserve2,
                &Frame::get_spill_slot_count(frame),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/compiler/frame-unittest.cc".as_ptr(),
                        42,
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
                c"frame.GetReturnSlotCount()".as_ptr(),
                &0,
                &Frame::get_return_slot_count(frame),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/compiler/frame-unittest.cc".as_ptr(),
                        43,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }
}

pub static FRAME_TEST_RESERVE_SPILL_SLOTS_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_frame_test_reserve_spill_slots_test_test_info() {
    *FRAME_TEST_RESERVE_SPILL_SLOTS_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrFrameTestReserveSpillSlotsTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"FrameTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"ReserveSpillSlots".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/compiler/frame-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    35,
                );
                t_2.live()
            },
            get_type_id_frame_test(),
            SuiteApiResolver::<FrameTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/frame-unittest.cc".as_ptr(),
                35,
            ),
            SuiteApiResolver::<FrameTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/frame-unittest.cc".as_ptr(),
                35,
            ),
            UniquePtrFrameTestReserveSpillSlotsTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<FrameTestReserveSpillSlotsTest>>(
                    TestFactoryImplVtable::<FrameTestReserveSpillSlotsTest>::new_frame_test_reserve_spill_slots_test(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl FrameTestReserveSpillSlotsTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        FrameTest::construct(this as *mut FrameTest);
        (*this).base.base.vptr = &raw const FRAME_TEST_RESERVE_SPILL_SLOTS_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { FrameTest::destroy(this as *mut FrameTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FrameTestReserveSpillSlotsTestVtable {
    pub destroy: unsafe fn(*mut FrameTestReserveSpillSlotsTest),
    pub delete: unsafe fn(*mut FrameTestReserveSpillSlotsTest),
    pub set_up: unsafe fn(*mut FrameTestReserveSpillSlotsTest),
    pub tear_down: unsafe fn(*mut FrameTestReserveSpillSlotsTest),
    pub test_body: unsafe fn(*mut FrameTestReserveSpillSlotsTest),
    pub setup: unsafe fn(*mut FrameTestReserveSpillSlotsTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static FRAME_TEST_RESERVE_SPILL_SLOTS_TEST_VTABLE: rt::Const<(rt::VTable<FrameTestReserveSpillSlotsTestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: FrameTestReserveSpillSlotsTestVtable {
            destroy: FrameTestReserveSpillSlotsTest::destroy,
            delete: |p0| unsafe {
                FrameTestReserveSpillSlotsTest::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
            tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
            test_body: FrameTestReserveSpillSlotsTest::test_body,
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FrameTestEnsureReturnSlotsTest {
    pub base: FrameTest,
}

impl FrameTestEnsureReturnSlotsTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::local!(frame = Frame::construct(FIXED3, std::ptr::null_mut::<Zone>()));
        let return3: i32 = 3;
        let return5: i32 = 5;
        let return2: i32 = 2;
        Frame::ensure_return_slots(frame, return3);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<i32, i32>(
                &raw mut gtest_ar,
                c"kFixed3 + kReturn3".as_ptr(),
                c"frame.GetTotalFrameSlotCount()".as_ptr(),
                &(FIXED3 + 3),
                &Frame::get_total_frame_slot_count(frame),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/compiler/frame-unittest.cc".as_ptr(),
                        53,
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
                c"kFixed3".as_ptr(),
                c"frame.GetFixedSlotCount()".as_ptr(),
                FIXED3_STATIC.p(),
                &Frame::get_fixed_slot_count(frame),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/compiler/frame-unittest.cc".as_ptr(),
                        54,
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
                c"frame.GetSpillSlotCount()".as_ptr(),
                &0,
                &Frame::get_spill_slot_count(frame),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/compiler/frame-unittest.cc".as_ptr(),
                        55,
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
                c"kReturn3".as_ptr(),
                c"frame.GetReturnSlotCount()".as_ptr(),
                &raw const return3,
                &Frame::get_return_slot_count(frame),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/compiler/frame-unittest.cc".as_ptr(),
                        56,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        // Returns should grow by 2 slots.
        Frame::ensure_return_slots(frame, return5);
        expect_eq!(
            t,
            &(FIXED3 + 5),
            &Frame::get_total_frame_slot_count(frame),
            c"kFixed3 + kReturn5",
            c"frame.GetTotalFrameSlotCount()",
            c"../../test/unittests/compiler/frame-unittest.cc"
        );
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<i32, i32>(
                &raw mut gtest_ar,
                c"kFixed3".as_ptr(),
                c"frame.GetFixedSlotCount()".as_ptr(),
                FIXED3_STATIC.p(),
                &Frame::get_fixed_slot_count(frame),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/compiler/frame-unittest.cc".as_ptr(),
                        61,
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
                c"frame.GetSpillSlotCount()".as_ptr(),
                &0,
                &Frame::get_spill_slot_count(frame),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/compiler/frame-unittest.cc".as_ptr(),
                        62,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        expect_eq_2!(
            t,
            &raw const return5,
            &Frame::get_return_slot_count(frame),
            c"kReturn5",
            c"frame.GetReturnSlotCount()",
            c"../../test/unittests/compiler/frame-unittest.cc"
        );
        // Returns shouldn't grow.
        Frame::ensure_return_slots(frame, return2);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<i32, i32>(
                &raw mut gtest_ar,
                c"kFixed3 + kReturn5".as_ptr(),
                c"frame.GetTotalFrameSlotCount()".as_ptr(),
                &(FIXED3 + 5),
                &Frame::get_total_frame_slot_count(frame),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/compiler/frame-unittest.cc".as_ptr(),
                        67,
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
                c"kFixed3".as_ptr(),
                c"frame.GetFixedSlotCount()".as_ptr(),
                FIXED3_STATIC.p(),
                &Frame::get_fixed_slot_count(frame),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/compiler/frame-unittest.cc".as_ptr(),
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
                c"0".as_ptr(),
                c"frame.GetSpillSlotCount()".as_ptr(),
                &0,
                &Frame::get_spill_slot_count(frame),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/compiler/frame-unittest.cc".as_ptr(),
                        69,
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
                c"kReturn5".as_ptr(),
                c"frame.GetReturnSlotCount()".as_ptr(),
                &raw const return5,
                &Frame::get_return_slot_count(frame),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/compiler/frame-unittest.cc".as_ptr(),
                        70,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }
}

pub static FRAME_TEST_ENSURE_RETURN_SLOTS_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_frame_test_ensure_return_slots_test_test_info() {
    *FRAME_TEST_ENSURE_RETURN_SLOTS_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrFrameTestEnsureReturnSlotsTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"FrameTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"EnsureReturnSlots".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/compiler/frame-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    46,
                );
                t_2.live()
            },
            get_type_id_frame_test(),
            SuiteApiResolver::<FrameTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/frame-unittest.cc".as_ptr(),
                46,
            ),
            SuiteApiResolver::<FrameTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/frame-unittest.cc".as_ptr(),
                46,
            ),
            UniquePtrFrameTestEnsureReturnSlotsTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<FrameTestEnsureReturnSlotsTest>>(
                    TestFactoryImplVtable::<FrameTestEnsureReturnSlotsTest>::new_frame_test_ensure_return_slots_test(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl FrameTestEnsureReturnSlotsTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        FrameTest::construct(this as *mut FrameTest);
        (*this).base.base.vptr = &raw const FRAME_TEST_ENSURE_RETURN_SLOTS_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { FrameTest::destroy(this as *mut FrameTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FrameTestEnsureReturnSlotsTestVtable {
    pub destroy: unsafe fn(*mut FrameTestEnsureReturnSlotsTest),
    pub delete: unsafe fn(*mut FrameTestEnsureReturnSlotsTest),
    pub set_up: unsafe fn(*mut FrameTestEnsureReturnSlotsTest),
    pub tear_down: unsafe fn(*mut FrameTestEnsureReturnSlotsTest),
    pub test_body: unsafe fn(*mut FrameTestEnsureReturnSlotsTest),
    pub setup: unsafe fn(*mut FrameTestEnsureReturnSlotsTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static FRAME_TEST_ENSURE_RETURN_SLOTS_TEST_VTABLE: rt::Const<(rt::VTable<FrameTestEnsureReturnSlotsTestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: FrameTestEnsureReturnSlotsTestVtable {
            destroy: FrameTestEnsureReturnSlotsTest::destroy,
            delete: |p0| unsafe {
                FrameTestEnsureReturnSlotsTest::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
            tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
            test_body: FrameTestEnsureReturnSlotsTest::test_body,
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FrameTestAllocateSavedCalleeRegisterSlotsTest {
    pub base: FrameTest,
}

impl FrameTestAllocateSavedCalleeRegisterSlotsTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::local!(frame = Frame::construct(FIXED3, std::ptr::null_mut::<Zone>()));
        let first_slots: i32 = 2;
        let second_slots: i32 = 3;
        Frame::allocate_saved_callee_register_slots(frame, first_slots);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<i32, i32>(
                &raw mut gtest_ar,
                c"kFixed3 + kFirstSlots".as_ptr(),
                c"frame.GetTotalFrameSlotCount()".as_ptr(),
                &(FIXED3 + 2),
                &Frame::get_total_frame_slot_count(frame),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/compiler/frame-unittest.cc".as_ptr(),
                        79,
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
                c"kFixed3".as_ptr(),
                c"frame.GetFixedSlotCount()".as_ptr(),
                FIXED3_STATIC.p(),
                &Frame::get_fixed_slot_count(frame),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/compiler/frame-unittest.cc".as_ptr(),
                        80,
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
                c"frame.GetSpillSlotCount()".as_ptr(),
                &0,
                &Frame::get_spill_slot_count(frame),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/compiler/frame-unittest.cc".as_ptr(),
                        81,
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
                c"frame.GetReturnSlotCount()".as_ptr(),
                &0,
                &Frame::get_return_slot_count(frame),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/compiler/frame-unittest.cc".as_ptr(),
                        82,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        Frame::allocate_saved_callee_register_slots(frame, second_slots);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<i32, i32>(
                &raw mut gtest_ar,
                c"kFixed3 + kFirstSlots + kSecondSlots".as_ptr(),
                c"frame.GetTotalFrameSlotCount()".as_ptr(),
                &(FIXED3 + 2 + 3),
                &Frame::get_total_frame_slot_count(frame),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/compiler/frame-unittest.cc".as_ptr(),
                        86,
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
                c"kFixed3".as_ptr(),
                c"frame.GetFixedSlotCount()".as_ptr(),
                FIXED3_STATIC.p(),
                &Frame::get_fixed_slot_count(frame),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/compiler/frame-unittest.cc".as_ptr(),
                        87,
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
                c"frame.GetSpillSlotCount()".as_ptr(),
                &0,
                &Frame::get_spill_slot_count(frame),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/compiler/frame-unittest.cc".as_ptr(),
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
                c"0".as_ptr(),
                c"frame.GetReturnSlotCount()".as_ptr(),
                &0,
                &Frame::get_return_slot_count(frame),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/compiler/frame-unittest.cc".as_ptr(),
                        89,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }
}

pub static FRAME_TEST_ALLOCATE_SAVED_CALLEE_REGISTER_SLOTS_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_frame_test_allocate_saved_callee_register_slots_test_test_info() {
    *FRAME_TEST_ALLOCATE_SAVED_CALLEE_REGISTER_SLOTS_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrFrameTestAllocateSavedCalleeRegisterSlotsTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"FrameTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"AllocateSavedCalleeRegisterSlots".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/compiler/frame-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    73,
                );
                t_2.live()
            },
            get_type_id_frame_test(),
            SuiteApiResolver::<FrameTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/frame-unittest.cc".as_ptr(),
                73,
            ),
            SuiteApiResolver::<FrameTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/frame-unittest.cc".as_ptr(),
                73,
            ),
            UniquePtrFrameTestAllocateSavedCalleeRegisterSlotsTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<FrameTestAllocateSavedCalleeRegisterSlotsTest>>(TestFactoryImplVtable::<FrameTestAllocateSavedCalleeRegisterSlotsTest>::new_frame_test_allocate_saved_callee_register_slots_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl FrameTestAllocateSavedCalleeRegisterSlotsTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        FrameTest::construct(this as *mut FrameTest);
        (*this).base.base.vptr =
            &raw const FRAME_TEST_ALLOCATE_SAVED_CALLEE_REGISTER_SLOTS_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { FrameTest::destroy(this as *mut FrameTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FrameTestAllocateSavedCalleeRegisterSlotsTestVtable {
    pub destroy: unsafe fn(*mut FrameTestAllocateSavedCalleeRegisterSlotsTest),
    pub delete: unsafe fn(*mut FrameTestAllocateSavedCalleeRegisterSlotsTest),
    pub set_up: unsafe fn(*mut FrameTestAllocateSavedCalleeRegisterSlotsTest),
    pub tear_down: unsafe fn(*mut FrameTestAllocateSavedCalleeRegisterSlotsTest),
    pub test_body: unsafe fn(*mut FrameTestAllocateSavedCalleeRegisterSlotsTest),
    pub setup: unsafe fn(*mut FrameTestAllocateSavedCalleeRegisterSlotsTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static FRAME_TEST_ALLOCATE_SAVED_CALLEE_REGISTER_SLOTS_TEST_VTABLE: rt::Const<(
    rt::VTable<FrameTestAllocateSavedCalleeRegisterSlotsTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: FrameTestAllocateSavedCalleeRegisterSlotsTestVtable {
        destroy: FrameTestAllocateSavedCalleeRegisterSlotsTest::destroy,
        delete: |p0| unsafe {
            FrameTestAllocateSavedCalleeRegisterSlotsTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: FrameTestAllocateSavedCalleeRegisterSlotsTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FrameTestAlignSavedCalleeRegisterSlotsTest {
    pub base: FrameTest,
}

impl FrameTestAlignSavedCalleeRegisterSlotsTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::local!(frame = Frame::construct(FIXED3, std::ptr::null_mut::<Zone>()));
        let slots: i32 = 2; // An even number leaves the slots misaligned.
        Frame::allocate_saved_callee_register_slots(frame, slots);
        // Align, which should add 1 padding slot.
        Frame::align_saved_callee_register_slots(frame, 2 * SLOT_SIZE);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<i32, i32>(
                &raw mut gtest_ar,
                c"kFixed3 + kSlots + 1".as_ptr(),
                c"frame.GetTotalFrameSlotCount()".as_ptr(),
                &(FIXED3 + 3),
                &Frame::get_total_frame_slot_count(frame),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/compiler/frame-unittest.cc".as_ptr(),
                        100,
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
                c"kFixed3".as_ptr(),
                c"frame.GetFixedSlotCount()".as_ptr(),
                FIXED3_STATIC.p(),
                &Frame::get_fixed_slot_count(frame),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/compiler/frame-unittest.cc".as_ptr(),
                        101,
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
                c"1".as_ptr(),
                c"frame.GetSpillSlotCount()".as_ptr(),
                &1,
                &Frame::get_spill_slot_count(frame),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/compiler/frame-unittest.cc".as_ptr(),
                        102,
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
                c"frame.GetReturnSlotCount()".as_ptr(),
                &0,
                &Frame::get_return_slot_count(frame),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/compiler/frame-unittest.cc".as_ptr(),
                        103,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        // Align again, which should not add a padding slot.
        Frame::align_saved_callee_register_slots(frame, 2 * SLOT_SIZE);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<i32, i32>(
                &raw mut gtest_ar,
                c"kFixed3 + kSlots + 1".as_ptr(),
                c"frame.GetTotalFrameSlotCount()".as_ptr(),
                &(FIXED3 + 3),
                &Frame::get_total_frame_slot_count(frame),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/compiler/frame-unittest.cc".as_ptr(),
                        107,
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
                c"kFixed3".as_ptr(),
                c"frame.GetFixedSlotCount()".as_ptr(),
                FIXED3_STATIC.p(),
                &Frame::get_fixed_slot_count(frame),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/compiler/frame-unittest.cc".as_ptr(),
                        108,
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
                c"1".as_ptr(),
                c"frame.GetSpillSlotCount()".as_ptr(),
                &1,
                &Frame::get_spill_slot_count(frame),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/compiler/frame-unittest.cc".as_ptr(),
                        109,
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
                c"frame.GetReturnSlotCount()".as_ptr(),
                &0,
                &Frame::get_return_slot_count(frame),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/compiler/frame-unittest.cc".as_ptr(),
                        110,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }
}

pub static FRAME_TEST_ALIGN_SAVED_CALLEE_REGISTER_SLOTS_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_frame_test_align_saved_callee_register_slots_test_test_info() {
    *FRAME_TEST_ALIGN_SAVED_CALLEE_REGISTER_SLOTS_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrFrameTestAlignSavedCalleeRegisterSlotsTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"FrameTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"AlignSavedCalleeRegisterSlots".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/compiler/frame-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    92,
                );
                t_2.live()
            },
            get_type_id_frame_test(),
            SuiteApiResolver::<FrameTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/frame-unittest.cc".as_ptr(),
                92,
            ),
            SuiteApiResolver::<FrameTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/frame-unittest.cc".as_ptr(),
                92,
            ),
            UniquePtrFrameTestAlignSavedCalleeRegisterSlotsTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<FrameTestAlignSavedCalleeRegisterSlotsTest>>(TestFactoryImplVtable::<FrameTestAlignSavedCalleeRegisterSlotsTest>::new_frame_test_align_saved_callee_register_slots_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl FrameTestAlignSavedCalleeRegisterSlotsTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        FrameTest::construct(this as *mut FrameTest);
        (*this).base.base.vptr =
            &raw const FRAME_TEST_ALIGN_SAVED_CALLEE_REGISTER_SLOTS_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { FrameTest::destroy(this as *mut FrameTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FrameTestAlignSavedCalleeRegisterSlotsTestVtable {
    pub destroy: unsafe fn(*mut FrameTestAlignSavedCalleeRegisterSlotsTest),
    pub delete: unsafe fn(*mut FrameTestAlignSavedCalleeRegisterSlotsTest),
    pub set_up: unsafe fn(*mut FrameTestAlignSavedCalleeRegisterSlotsTest),
    pub tear_down: unsafe fn(*mut FrameTestAlignSavedCalleeRegisterSlotsTest),
    pub test_body: unsafe fn(*mut FrameTestAlignSavedCalleeRegisterSlotsTest),
    pub setup: unsafe fn(*mut FrameTestAlignSavedCalleeRegisterSlotsTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static FRAME_TEST_ALIGN_SAVED_CALLEE_REGISTER_SLOTS_TEST_VTABLE: rt::Const<(
    rt::VTable<FrameTestAlignSavedCalleeRegisterSlotsTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: FrameTestAlignSavedCalleeRegisterSlotsTestVtable {
        destroy: FrameTestAlignSavedCalleeRegisterSlotsTest::destroy,
        delete: |p0| unsafe {
            FrameTestAlignSavedCalleeRegisterSlotsTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: FrameTestAlignSavedCalleeRegisterSlotsTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FrameTestAllocateSpillSlotAlignedTest {
    pub base: FrameTest,
}

impl FrameTestAllocateSpillSlotAlignedTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::local!(frame = Frame::construct(FIXED1, std::ptr::null_mut::<Zone>()));
        // Allocate a quad slot, which must add 3 padding slots. Frame returns the
        // last index of the 4 slot allocation.
        let end = FIXED1 + 3 + 4;
        let mut slot = FIXED1 + 3 + 4 - 1;
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<i32, i32>(
                &raw mut gtest_ar,
                c"slot".as_ptr(),
                c"frame.AllocateSpillSlot(4 * kSlotSize, 4 * kSlotSize)".as_ptr(),
                &raw const slot,
                &Frame::allocate_spill_slot(frame, 4 * SLOT_SIZE, 4 * SLOT_SIZE, false),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/compiler/frame-unittest.cc".as_ptr(),
                        120,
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
                c"end".as_ptr(),
                c"frame.GetTotalFrameSlotCount()".as_ptr(),
                &raw const end,
                &Frame::get_total_frame_slot_count(frame),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/compiler/frame-unittest.cc".as_ptr(),
                        121,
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
                c"kFixed1".as_ptr(),
                c"frame.GetFixedSlotCount()".as_ptr(),
                FIXED1_STATIC.p(),
                &Frame::get_fixed_slot_count(frame),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/compiler/frame-unittest.cc".as_ptr(),
                        122,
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
                c"end - kFixed1".as_ptr(),
                c"frame.GetSpillSlotCount()".as_ptr(),
                &end.wrapping_sub(FIXED1),
                &Frame::get_spill_slot_count(frame),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/compiler/frame-unittest.cc".as_ptr(),
                        123,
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
                c"frame.GetReturnSlotCount()".as_ptr(),
                &0,
                &Frame::get_return_slot_count(frame),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/compiler/frame-unittest.cc".as_ptr(),
                        124,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        // Allocate a double slot, which should leave the first padding slot and
        // take the last two slots of padding.
        slot = FIXED1 + 1 + 2 - 1;
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<i32, i32>(
                &raw mut gtest_ar,
                c"slot".as_ptr(),
                c"frame.AllocateSpillSlot(2 * kSlotSize, 2 * kSlotSize)".as_ptr(),
                &raw const slot,
                &Frame::allocate_spill_slot(frame, 2 * SLOT_SIZE, 2 * SLOT_SIZE, false),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/compiler/frame-unittest.cc".as_ptr(),
                        129,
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
                c"end".as_ptr(),
                c"frame.GetTotalFrameSlotCount()".as_ptr(),
                &raw const end,
                &Frame::get_total_frame_slot_count(frame),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/compiler/frame-unittest.cc".as_ptr(),
                        130,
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
                c"kFixed1".as_ptr(),
                c"frame.GetFixedSlotCount()".as_ptr(),
                FIXED1_STATIC.p(),
                &Frame::get_fixed_slot_count(frame),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/compiler/frame-unittest.cc".as_ptr(),
                        131,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        expect_eq_3!(
            a,
            &end.wrapping_sub(FIXED1),
            &Frame::get_spill_slot_count(frame),
            c"end - kFixed1",
            c"frame.GetSpillSlotCount()",
            c"../../test/unittests/compiler/frame-unittest.cc"
        );
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<i32, i32>(
                &raw mut gtest_ar,
                c"0".as_ptr(),
                c"frame.GetReturnSlotCount()".as_ptr(),
                &0,
                &Frame::get_return_slot_count(frame),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/compiler/frame-unittest.cc".as_ptr(),
                        133,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        // Allocate a single slot, which should take the last padding slot.
        slot = FIXED1;
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<i32, i32>(
                &raw mut gtest_ar,
                c"slot".as_ptr(),
                c"frame.AllocateSpillSlot(kSlotSize, kSlotSize)".as_ptr(),
                &raw const slot,
                &Frame::allocate_spill_slot(frame, SLOT_SIZE, SLOT_SIZE, false),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/compiler/frame-unittest.cc".as_ptr(),
                        137,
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
                c"end".as_ptr(),
                c"frame.GetTotalFrameSlotCount()".as_ptr(),
                &raw const end,
                &Frame::get_total_frame_slot_count(frame),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/compiler/frame-unittest.cc".as_ptr(),
                        138,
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
                c"kFixed1".as_ptr(),
                c"frame.GetFixedSlotCount()".as_ptr(),
                FIXED1_STATIC.p(),
                &Frame::get_fixed_slot_count(frame),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/compiler/frame-unittest.cc".as_ptr(),
                        139,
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
                c"end - kFixed1".as_ptr(),
                c"frame.GetSpillSlotCount()".as_ptr(),
                &end.wrapping_sub(FIXED1),
                &Frame::get_spill_slot_count(frame),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/compiler/frame-unittest.cc".as_ptr(),
                        140,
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
                c"frame.GetReturnSlotCount()".as_ptr(),
                &0,
                &Frame::get_return_slot_count(frame),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/compiler/frame-unittest.cc".as_ptr(),
                        141,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }
}

pub static FRAME_TEST_ALLOCATE_SPILL_SLOT_ALIGNED_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_frame_test_allocate_spill_slot_aligned_test_test_info() {
    *FRAME_TEST_ALLOCATE_SPILL_SLOT_ALIGNED_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrFrameTestAllocateSpillSlotAlignedTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"FrameTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"AllocateSpillSlotAligned".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/compiler/frame-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    113,
                );
                t_2.live()
            },
            get_type_id_frame_test(),
            SuiteApiResolver::<FrameTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/frame-unittest.cc".as_ptr(),
                113,
            ),
            SuiteApiResolver::<FrameTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/frame-unittest.cc".as_ptr(),
                113,
            ),
            UniquePtrFrameTestAllocateSpillSlotAlignedTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<FrameTestAllocateSpillSlotAlignedTest>>(TestFactoryImplVtable::<FrameTestAllocateSpillSlotAlignedTest>::new_frame_test_allocate_spill_slot_aligned_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl FrameTestAllocateSpillSlotAlignedTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        FrameTest::construct(this as *mut FrameTest);
        (*this).base.base.vptr =
            &raw const FRAME_TEST_ALLOCATE_SPILL_SLOT_ALIGNED_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { FrameTest::destroy(this as *mut FrameTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FrameTestAllocateSpillSlotAlignedTestVtable {
    pub destroy: unsafe fn(*mut FrameTestAllocateSpillSlotAlignedTest),
    pub delete: unsafe fn(*mut FrameTestAllocateSpillSlotAlignedTest),
    pub set_up: unsafe fn(*mut FrameTestAllocateSpillSlotAlignedTest),
    pub tear_down: unsafe fn(*mut FrameTestAllocateSpillSlotAlignedTest),
    pub test_body: unsafe fn(*mut FrameTestAllocateSpillSlotAlignedTest),
    pub setup: unsafe fn(*mut FrameTestAllocateSpillSlotAlignedTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static FRAME_TEST_ALLOCATE_SPILL_SLOT_ALIGNED_TEST_VTABLE: rt::Const<(
    rt::VTable<FrameTestAllocateSpillSlotAlignedTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: FrameTestAllocateSpillSlotAlignedTestVtable {
        destroy: FrameTestAllocateSpillSlotAlignedTest::destroy,
        delete: |p0| unsafe {
            FrameTestAllocateSpillSlotAlignedTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: FrameTestAllocateSpillSlotAlignedTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FrameTestAllocateSpillSlotAlignedWithReturnsTest {
    pub base: FrameTest,
}

impl FrameTestAllocateSpillSlotAlignedWithReturnsTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::local!(frame = Frame::construct(FIXED3, std::ptr::null_mut::<Zone>()));
        let return3: i32 = 3;
        let return5: i32 = 5;
        Frame::ensure_return_slots(frame, return3);
        // Allocate a double slot, which must add 1 padding slot. This should occupy
        // slots 4 and 5, and allocate_spill_slot returns the last slot index.
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<i32, i32>(
                &raw mut gtest_ar,
                c"kFixed3 + 2".as_ptr(),
                c"frame.AllocateSpillSlot(2 * kSlotSize, 2 * kSlotSize)".as_ptr(),
                &(FIXED3 + 2),
                &Frame::allocate_spill_slot(frame, 2 * SLOT_SIZE, 2 * SLOT_SIZE, false),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/compiler/frame-unittest.cc".as_ptr(),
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
                c"kFixed3 + kReturn3 + 3".as_ptr(),
                c"frame.GetTotalFrameSlotCount()".as_ptr(),
                &(FIXED3 + 3 + 3),
                &Frame::get_total_frame_slot_count(frame),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/compiler/frame-unittest.cc".as_ptr(),
                        154,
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
                c"kFixed3".as_ptr(),
                c"frame.GetFixedSlotCount()".as_ptr(),
                FIXED3_STATIC.p(),
                &Frame::get_fixed_slot_count(frame),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/compiler/frame-unittest.cc".as_ptr(),
                        155,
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
                c"3".as_ptr(),
                c"frame.GetSpillSlotCount()".as_ptr(),
                &3,
                &Frame::get_spill_slot_count(frame),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/compiler/frame-unittest.cc".as_ptr(),
                        156,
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
                c"kReturn3".as_ptr(),
                c"frame.GetReturnSlotCount()".as_ptr(),
                &raw const return3,
                &Frame::get_return_slot_count(frame),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/compiler/frame-unittest.cc".as_ptr(),
                        157,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        Frame::ensure_return_slots(frame, return5);
        // Allocate a single slot, which should take the padding slot.
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<i32, i32>(
                &raw mut gtest_ar,
                c"kFixed3".as_ptr(),
                c"frame.AllocateSpillSlot(kSlotSize, kSlotSize)".as_ptr(),
                FIXED3_STATIC.p(),
                &Frame::allocate_spill_slot(frame, SLOT_SIZE, SLOT_SIZE, false),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/compiler/frame-unittest.cc".as_ptr(),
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
                c"kFixed3 + kReturn5 + 3".as_ptr(),
                c"frame.GetTotalFrameSlotCount()".as_ptr(),
                &(FIXED3 + 5 + 3),
                &Frame::get_total_frame_slot_count(frame),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/compiler/frame-unittest.cc".as_ptr(),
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
                c"kFixed3".as_ptr(),
                c"frame.GetFixedSlotCount()".as_ptr(),
                FIXED3_STATIC.p(),
                &Frame::get_fixed_slot_count(frame),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/compiler/frame-unittest.cc".as_ptr(),
                        164,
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
                c"3".as_ptr(),
                c"frame.GetSpillSlotCount()".as_ptr(),
                &3,
                &Frame::get_spill_slot_count(frame),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/compiler/frame-unittest.cc".as_ptr(),
                        165,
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
                c"kReturn5".as_ptr(),
                c"frame.GetReturnSlotCount()".as_ptr(),
                &raw const return5,
                &Frame::get_return_slot_count(frame),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/compiler/frame-unittest.cc".as_ptr(),
                        166,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }
}

pub static FRAME_TEST_ALLOCATE_SPILL_SLOT_ALIGNED_WITH_RETURNS_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_frame_test_allocate_spill_slot_aligned_with_returns_test_test_info() {
    *FRAME_TEST_ALLOCATE_SPILL_SLOT_ALIGNED_WITH_RETURNS_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrFrameTestAllocateSpillSlotAlignedWithReturnsTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"FrameTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"AllocateSpillSlotAlignedWithReturns".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/compiler/frame-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    144,
                );
                t_2.live()
            },
            get_type_id_frame_test(),
            SuiteApiResolver::<FrameTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/frame-unittest.cc".as_ptr(),
                144,
            ),
            SuiteApiResolver::<FrameTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/frame-unittest.cc".as_ptr(),
                144,
            ),
            UniquePtrFrameTestAllocateSpillSlotAlignedWithReturnsTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<FrameTestAllocateSpillSlotAlignedWithReturnsTest>>(TestFactoryImplVtable::<FrameTestAllocateSpillSlotAlignedWithReturnsTest>::new_frame_test_allocate_spill_slot_aligned_with_returns_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl FrameTestAllocateSpillSlotAlignedWithReturnsTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        FrameTest::construct(this as *mut FrameTest);
        (*this).base.base.vptr =
            &raw const FRAME_TEST_ALLOCATE_SPILL_SLOT_ALIGNED_WITH_RETURNS_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { FrameTest::destroy(this as *mut FrameTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FrameTestAllocateSpillSlotAlignedWithReturnsTestVtable {
    pub destroy: unsafe fn(*mut FrameTestAllocateSpillSlotAlignedWithReturnsTest),
    pub delete: unsafe fn(*mut FrameTestAllocateSpillSlotAlignedWithReturnsTest),
    pub set_up: unsafe fn(*mut FrameTestAllocateSpillSlotAlignedWithReturnsTest),
    pub tear_down: unsafe fn(*mut FrameTestAllocateSpillSlotAlignedWithReturnsTest),
    pub test_body: unsafe fn(*mut FrameTestAllocateSpillSlotAlignedWithReturnsTest),
    pub setup: unsafe fn(*mut FrameTestAllocateSpillSlotAlignedWithReturnsTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static FRAME_TEST_ALLOCATE_SPILL_SLOT_ALIGNED_WITH_RETURNS_TEST_VTABLE: rt::Const<(
    rt::VTable<FrameTestAllocateSpillSlotAlignedWithReturnsTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: FrameTestAllocateSpillSlotAlignedWithReturnsTestVtable {
        destroy: FrameTestAllocateSpillSlotAlignedWithReturnsTest::destroy,
        delete: |p0| unsafe {
            FrameTestAllocateSpillSlotAlignedWithReturnsTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: FrameTestAllocateSpillSlotAlignedWithReturnsTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FrameTestAllocateSpillSlotAndEndSpillAreaTest {
    pub base: FrameTest,
}

impl FrameTestAllocateSpillSlotAndEndSpillAreaTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::local!(frame = Frame::construct(FIXED3, std::ptr::null_mut::<Zone>()));
        // Allocate a double slot, which must add 1 padding slot.
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<i32, i32>(
                &raw mut gtest_ar,
                c"kFixed3 + 2".as_ptr(),
                c"frame.AllocateSpillSlot(2 * kSlotSize, 2 * kSlotSize)".as_ptr(),
                &(FIXED3 + 2),
                &Frame::allocate_spill_slot(frame, 2 * SLOT_SIZE, 2 * SLOT_SIZE, false),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/compiler/frame-unittest.cc".as_ptr(),
                        173,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        // Allocate an unaligned double slot. This should be at the end.
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<i32, i32>(
                &raw mut gtest_ar,
                c"kFixed3 + 4".as_ptr(),
                c"frame.AllocateSpillSlot(2 * kSlotSize)".as_ptr(),
                &(FIXED3 + 4),
                &Frame::allocate_spill_slot(frame, 2 * SLOT_SIZE, 0, false),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/compiler/frame-unittest.cc".as_ptr(),
                        176,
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
                c"kFixed3 + 5".as_ptr(),
                c"frame.GetTotalFrameSlotCount()".as_ptr(),
                &(FIXED3 + 5),
                &Frame::get_total_frame_slot_count(frame),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/compiler/frame-unittest.cc".as_ptr(),
                        177,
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
                c"kFixed3".as_ptr(),
                c"frame.GetFixedSlotCount()".as_ptr(),
                FIXED3_STATIC.p(),
                &Frame::get_fixed_slot_count(frame),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/compiler/frame-unittest.cc".as_ptr(),
                        178,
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
                c"5".as_ptr(),
                c"frame.GetSpillSlotCount()".as_ptr(),
                &5,
                &Frame::get_spill_slot_count(frame),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/compiler/frame-unittest.cc".as_ptr(),
                        179,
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
                c"frame.GetReturnSlotCount()".as_ptr(),
                &0,
                &Frame::get_return_slot_count(frame),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/compiler/frame-unittest.cc".as_ptr(),
                        180,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        // Allocate a single slot. This should not be the padding slot, since that
        // area has been closed by the unaligned allocation.
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<i32, i32>(
                &raw mut gtest_ar,
                c"kFixed3 + 5".as_ptr(),
                c"frame.AllocateSpillSlot(kSlotSize, kSlotSize)".as_ptr(),
                &(FIXED3 + 5),
                &Frame::allocate_spill_slot(frame, SLOT_SIZE, SLOT_SIZE, false),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/compiler/frame-unittest.cc".as_ptr(),
                        184,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        expect_eq_4!(
            a,
            &(FIXED3 + 6),
            &Frame::get_total_frame_slot_count(frame),
            c"kFixed3 + 6",
            c"frame.GetTotalFrameSlotCount()",
            c"../../test/unittests/compiler/frame-unittest.cc"
        );
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<i32, i32>(
                &raw mut gtest_ar,
                c"kFixed3".as_ptr(),
                c"frame.GetFixedSlotCount()".as_ptr(),
                FIXED3_STATIC.p(),
                &Frame::get_fixed_slot_count(frame),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/compiler/frame-unittest.cc".as_ptr(),
                        186,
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
                c"6".as_ptr(),
                c"frame.GetSpillSlotCount()".as_ptr(),
                &6,
                &Frame::get_spill_slot_count(frame),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/compiler/frame-unittest.cc".as_ptr(),
                        187,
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
                c"frame.GetReturnSlotCount()".as_ptr(),
                &0,
                &Frame::get_return_slot_count(frame),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/compiler/frame-unittest.cc".as_ptr(),
                        188,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }
}

pub static FRAME_TEST_ALLOCATE_SPILL_SLOT_AND_END_SPILL_AREA_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_frame_test_allocate_spill_slot_and_end_spill_area_test_test_info() {
    *FRAME_TEST_ALLOCATE_SPILL_SLOT_AND_END_SPILL_AREA_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrFrameTestAllocateSpillSlotAndEndSpillAreaTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"FrameTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"AllocateSpillSlotAndEndSpillArea".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/compiler/frame-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    169,
                );
                t_2.live()
            },
            get_type_id_frame_test(),
            SuiteApiResolver::<FrameTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/frame-unittest.cc".as_ptr(),
                169,
            ),
            SuiteApiResolver::<FrameTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/frame-unittest.cc".as_ptr(),
                169,
            ),
            UniquePtrFrameTestAllocateSpillSlotAndEndSpillAreaTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<FrameTestAllocateSpillSlotAndEndSpillAreaTest>>(TestFactoryImplVtable::<FrameTestAllocateSpillSlotAndEndSpillAreaTest>::new_frame_test_allocate_spill_slot_and_end_spill_area_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl FrameTestAllocateSpillSlotAndEndSpillAreaTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        FrameTest::construct(this as *mut FrameTest);
        (*this).base.base.vptr =
            &raw const FRAME_TEST_ALLOCATE_SPILL_SLOT_AND_END_SPILL_AREA_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { FrameTest::destroy(this as *mut FrameTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FrameTestAllocateSpillSlotAndEndSpillAreaTestVtable {
    pub destroy: unsafe fn(*mut FrameTestAllocateSpillSlotAndEndSpillAreaTest),
    pub delete: unsafe fn(*mut FrameTestAllocateSpillSlotAndEndSpillAreaTest),
    pub set_up: unsafe fn(*mut FrameTestAllocateSpillSlotAndEndSpillAreaTest),
    pub tear_down: unsafe fn(*mut FrameTestAllocateSpillSlotAndEndSpillAreaTest),
    pub test_body: unsafe fn(*mut FrameTestAllocateSpillSlotAndEndSpillAreaTest),
    pub setup: unsafe fn(*mut FrameTestAllocateSpillSlotAndEndSpillAreaTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static FRAME_TEST_ALLOCATE_SPILL_SLOT_AND_END_SPILL_AREA_TEST_VTABLE: rt::Const<(
    rt::VTable<FrameTestAllocateSpillSlotAndEndSpillAreaTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: FrameTestAllocateSpillSlotAndEndSpillAreaTestVtable {
        destroy: FrameTestAllocateSpillSlotAndEndSpillAreaTest::destroy,
        delete: |p0| unsafe {
            FrameTestAllocateSpillSlotAndEndSpillAreaTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: FrameTestAllocateSpillSlotAndEndSpillAreaTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FrameTestAllocateSpillSlotOverAlignedTest {
    pub base: FrameTest,
}

impl FrameTestAllocateSpillSlotOverAlignedTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::local!(frame = Frame::construct(FIXED1, std::ptr::null_mut::<Zone>()));
        // Allocate a 4-aligned double slot, which must add 3 padding slots. This
        // also terminates the slot area. Returns the starting slot in this case.
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<i32, i32>(
                &raw mut gtest_ar,
                c"kFixed1 + 4".as_ptr(),
                c"frame.AllocateSpillSlot(2 * kSlotSize, 4 * kSlotSize)".as_ptr(),
                &(FIXED1 + 4),
                &Frame::allocate_spill_slot(frame, 2 * SLOT_SIZE, 4 * SLOT_SIZE, false),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/compiler/frame-unittest.cc".as_ptr(),
                        196,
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
                c"kFixed1 + 5".as_ptr(),
                c"frame.GetTotalFrameSlotCount()".as_ptr(),
                &(FIXED1 + 5),
                &Frame::get_total_frame_slot_count(frame),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/compiler/frame-unittest.cc".as_ptr(),
                        197,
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
                c"kFixed1".as_ptr(),
                c"frame.GetFixedSlotCount()".as_ptr(),
                FIXED1_STATIC.p(),
                &Frame::get_fixed_slot_count(frame),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/compiler/frame-unittest.cc".as_ptr(),
                        198,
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
                c"5".as_ptr(),
                c"frame.GetSpillSlotCount()".as_ptr(),
                &5,
                &Frame::get_spill_slot_count(frame),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/compiler/frame-unittest.cc".as_ptr(),
                        199,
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
                c"frame.GetReturnSlotCount()".as_ptr(),
                &0,
                &Frame::get_return_slot_count(frame),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/compiler/frame-unittest.cc".as_ptr(),
                        200,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        // Allocate a single slot. This should not use any padding slot.
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<i32, i32>(
                &raw mut gtest_ar,
                c"kFixed1 + 5".as_ptr(),
                c"frame.AllocateSpillSlot(kSlotSize, kSlotSize)".as_ptr(),
                &(FIXED1 + 5),
                &Frame::allocate_spill_slot(frame, SLOT_SIZE, SLOT_SIZE, false),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/compiler/frame-unittest.cc".as_ptr(),
                        203,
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
                c"kFixed1 + 6".as_ptr(),
                c"frame.GetTotalFrameSlotCount()".as_ptr(),
                &(FIXED1 + 6),
                &Frame::get_total_frame_slot_count(frame),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/compiler/frame-unittest.cc".as_ptr(),
                        204,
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
                c"kFixed1".as_ptr(),
                c"frame.GetFixedSlotCount()".as_ptr(),
                FIXED1_STATIC.p(),
                &Frame::get_fixed_slot_count(frame),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/compiler/frame-unittest.cc".as_ptr(),
                        205,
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
                c"6".as_ptr(),
                c"frame.GetSpillSlotCount()".as_ptr(),
                &6,
                &Frame::get_spill_slot_count(frame),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/compiler/frame-unittest.cc".as_ptr(),
                        206,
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
                c"frame.GetReturnSlotCount()".as_ptr(),
                &0,
                &Frame::get_return_slot_count(frame),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/compiler/frame-unittest.cc".as_ptr(),
                        207,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }
}

pub static FRAME_TEST_ALLOCATE_SPILL_SLOT_OVER_ALIGNED_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_frame_test_allocate_spill_slot_over_aligned_test_test_info() {
    *FRAME_TEST_ALLOCATE_SPILL_SLOT_OVER_ALIGNED_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrFrameTestAllocateSpillSlotOverAlignedTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"FrameTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"AllocateSpillSlotOverAligned".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/compiler/frame-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    191,
                );
                t_2.live()
            },
            get_type_id_frame_test(),
            SuiteApiResolver::<FrameTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/frame-unittest.cc".as_ptr(),
                191,
            ),
            SuiteApiResolver::<FrameTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/frame-unittest.cc".as_ptr(),
                191,
            ),
            UniquePtrFrameTestAllocateSpillSlotOverAlignedTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<FrameTestAllocateSpillSlotOverAlignedTest>>(TestFactoryImplVtable::<FrameTestAllocateSpillSlotOverAlignedTest>::new_frame_test_allocate_spill_slot_over_aligned_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl FrameTestAllocateSpillSlotOverAlignedTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        FrameTest::construct(this as *mut FrameTest);
        (*this).base.base.vptr =
            &raw const FRAME_TEST_ALLOCATE_SPILL_SLOT_OVER_ALIGNED_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { FrameTest::destroy(this as *mut FrameTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FrameTestAllocateSpillSlotOverAlignedTestVtable {
    pub destroy: unsafe fn(*mut FrameTestAllocateSpillSlotOverAlignedTest),
    pub delete: unsafe fn(*mut FrameTestAllocateSpillSlotOverAlignedTest),
    pub set_up: unsafe fn(*mut FrameTestAllocateSpillSlotOverAlignedTest),
    pub tear_down: unsafe fn(*mut FrameTestAllocateSpillSlotOverAlignedTest),
    pub test_body: unsafe fn(*mut FrameTestAllocateSpillSlotOverAlignedTest),
    pub setup: unsafe fn(*mut FrameTestAllocateSpillSlotOverAlignedTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static FRAME_TEST_ALLOCATE_SPILL_SLOT_OVER_ALIGNED_TEST_VTABLE: rt::Const<(
    rt::VTable<FrameTestAllocateSpillSlotOverAlignedTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: FrameTestAllocateSpillSlotOverAlignedTestVtable {
        destroy: FrameTestAllocateSpillSlotOverAlignedTest::destroy,
        delete: |p0| unsafe {
            FrameTestAllocateSpillSlotOverAlignedTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: FrameTestAllocateSpillSlotOverAlignedTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FrameTestAllocateSpillSlotUnderAlignedTest {
    pub base: FrameTest,
}

impl FrameTestAllocateSpillSlotUnderAlignedTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::local!(frame = Frame::construct(FIXED1, std::ptr::null_mut::<Zone>()));
        // Allocate a 1-aligned double slot. This also terminates the slot area.
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<i32, i32>(
                &raw mut gtest_ar,
                c"kFixed1 + 1".as_ptr(),
                c"frame.AllocateSpillSlot(2 * kSlotSize, kSlotSize)".as_ptr(),
                &(FIXED1 + 1),
                &Frame::allocate_spill_slot(frame, 2 * SLOT_SIZE, SLOT_SIZE, false),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/compiler/frame-unittest.cc".as_ptr(),
                        214,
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
                c"kFixed1 + 2".as_ptr(),
                c"frame.GetTotalFrameSlotCount()".as_ptr(),
                &(FIXED1 + 2),
                &Frame::get_total_frame_slot_count(frame),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/compiler/frame-unittest.cc".as_ptr(),
                        215,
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
                c"kFixed1".as_ptr(),
                c"frame.GetFixedSlotCount()".as_ptr(),
                FIXED1_STATIC.p(),
                &Frame::get_fixed_slot_count(frame),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/compiler/frame-unittest.cc".as_ptr(),
                        216,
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
                c"2".as_ptr(),
                c"frame.GetSpillSlotCount()".as_ptr(),
                &2,
                &Frame::get_spill_slot_count(frame),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/compiler/frame-unittest.cc".as_ptr(),
                        217,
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
                c"frame.GetReturnSlotCount()".as_ptr(),
                &0,
                &Frame::get_return_slot_count(frame),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/compiler/frame-unittest.cc".as_ptr(),
                        218,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }
}

pub static FRAME_TEST_ALLOCATE_SPILL_SLOT_UNDER_ALIGNED_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_frame_test_allocate_spill_slot_under_aligned_test_test_info() {
    *FRAME_TEST_ALLOCATE_SPILL_SLOT_UNDER_ALIGNED_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrFrameTestAllocateSpillSlotUnderAlignedTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"FrameTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"AllocateSpillSlotUnderAligned".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/compiler/frame-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    210,
                );
                t_2.live()
            },
            get_type_id_frame_test(),
            SuiteApiResolver::<FrameTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/frame-unittest.cc".as_ptr(),
                210,
            ),
            SuiteApiResolver::<FrameTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/frame-unittest.cc".as_ptr(),
                210,
            ),
            UniquePtrFrameTestAllocateSpillSlotUnderAlignedTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<FrameTestAllocateSpillSlotUnderAlignedTest>>(TestFactoryImplVtable::<FrameTestAllocateSpillSlotUnderAlignedTest>::new_frame_test_allocate_spill_slot_under_aligned_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl FrameTestAllocateSpillSlotUnderAlignedTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        FrameTest::construct(this as *mut FrameTest);
        (*this).base.base.vptr =
            &raw const FRAME_TEST_ALLOCATE_SPILL_SLOT_UNDER_ALIGNED_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { FrameTest::destroy(this as *mut FrameTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FrameTestAllocateSpillSlotUnderAlignedTestVtable {
    pub destroy: unsafe fn(*mut FrameTestAllocateSpillSlotUnderAlignedTest),
    pub delete: unsafe fn(*mut FrameTestAllocateSpillSlotUnderAlignedTest),
    pub set_up: unsafe fn(*mut FrameTestAllocateSpillSlotUnderAlignedTest),
    pub tear_down: unsafe fn(*mut FrameTestAllocateSpillSlotUnderAlignedTest),
    pub test_body: unsafe fn(*mut FrameTestAllocateSpillSlotUnderAlignedTest),
    pub setup: unsafe fn(*mut FrameTestAllocateSpillSlotUnderAlignedTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static FRAME_TEST_ALLOCATE_SPILL_SLOT_UNDER_ALIGNED_TEST_VTABLE: rt::Const<(
    rt::VTable<FrameTestAllocateSpillSlotUnderAlignedTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: FrameTestAllocateSpillSlotUnderAlignedTestVtable {
        destroy: FrameTestAllocateSpillSlotUnderAlignedTest::destroy,
        delete: |p0| unsafe {
            FrameTestAllocateSpillSlotUnderAlignedTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: FrameTestAllocateSpillSlotUnderAlignedTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FrameTestAlignFrameTest {
    pub base: FrameTest,
}

impl FrameTestAlignFrameTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::local!(frame = Frame::construct(FIXED3, std::ptr::null_mut::<Zone>()));
        let return3: i32 = 3;
        Frame::ensure_return_slots(frame, return3);
        // Allocate two single slots, which leaves spill slots not 2-aligned.
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<i32, i32>(
                &raw mut gtest_ar,
                c"kFixed3".as_ptr(),
                c"frame.AllocateSpillSlot(kSlotSize, kSlotSize)".as_ptr(),
                FIXED3_STATIC.p(),
                &Frame::allocate_spill_slot(frame, SLOT_SIZE, SLOT_SIZE, false),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/compiler/frame-unittest.cc".as_ptr(),
                        228,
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
                c"kFixed3 + 1".as_ptr(),
                c"frame.AllocateSpillSlot(kSlotSize, kSlotSize)".as_ptr(),
                &(FIXED3 + 1),
                &Frame::allocate_spill_slot(frame, SLOT_SIZE, SLOT_SIZE, false),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/compiler/frame-unittest.cc".as_ptr(),
                        229,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        // Align to 2 slots. This should pad the spill and return slot areas.
        Frame::align_frame(frame, 2 * SLOT_SIZE);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<i32, i32>(
                &raw mut gtest_ar,
                c"kFixed3 + 3 + kReturn3 + 1".as_ptr(),
                c"frame.GetTotalFrameSlotCount()".as_ptr(),
                &(FIXED3 + 3 + 4),
                &Frame::get_total_frame_slot_count(frame),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/compiler/frame-unittest.cc".as_ptr(),
                        234,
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
                c"kFixed3".as_ptr(),
                c"frame.GetFixedSlotCount()".as_ptr(),
                FIXED3_STATIC.p(),
                &Frame::get_fixed_slot_count(frame),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/compiler/frame-unittest.cc".as_ptr(),
                        235,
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
                c"3".as_ptr(),
                c"frame.GetSpillSlotCount()".as_ptr(),
                &3,
                &Frame::get_spill_slot_count(frame),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/compiler/frame-unittest.cc".as_ptr(),
                        236,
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
                c"kReturn3 + 1".as_ptr(),
                c"frame.GetReturnSlotCount()".as_ptr(),
                &(return3 + 1),
                &Frame::get_return_slot_count(frame),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/compiler/frame-unittest.cc".as_ptr(),
                        237,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }
}

pub static FRAME_TEST_ALIGN_FRAME_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_frame_test_align_frame_test_test_info() {
    *FRAME_TEST_ALIGN_FRAME_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrFrameTestAlignFrameTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"FrameTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"AlignFrame".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/compiler/frame-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    221,
                );
                t_2.live()
            },
            get_type_id_frame_test(),
            SuiteApiResolver::<FrameTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/frame-unittest.cc".as_ptr(),
                221,
            ),
            SuiteApiResolver::<FrameTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/frame-unittest.cc".as_ptr(),
                221,
            ),
            UniquePtrFrameTestAlignFrameTest::release({
                *t_4.p() =
                    make_unique::<TestFactoryImplVtable<FrameTestAlignFrameTest>>(TestFactoryImplVtable::<
                        FrameTestAlignFrameTest,
                    >::new_frame_test_align_frame_test(
                    ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl FrameTestAlignFrameTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        FrameTest::construct(this as *mut FrameTest);
        (*this).base.base.vptr = &raw const FRAME_TEST_ALIGN_FRAME_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { FrameTest::destroy(this as *mut FrameTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FrameTestAlignFrameTestVtable {
    pub destroy: unsafe fn(*mut FrameTestAlignFrameTest),
    pub delete: unsafe fn(*mut FrameTestAlignFrameTest),
    pub set_up: unsafe fn(*mut FrameTestAlignFrameTest),
    pub tear_down: unsafe fn(*mut FrameTestAlignFrameTest),
    pub test_body: unsafe fn(*mut FrameTestAlignFrameTest),
    pub setup: unsafe fn(*mut FrameTestAlignFrameTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static FRAME_TEST_ALIGN_FRAME_TEST_VTABLE: rt::Const<(rt::VTable<FrameTestAlignFrameTestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: FrameTestAlignFrameTestVtable {
            destroy: FrameTestAlignFrameTest::destroy,
            delete: |p0| unsafe {
                FrameTestAlignFrameTest::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
            tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
            test_body: FrameTestAlignFrameTest::test_body,
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        },
    },));
