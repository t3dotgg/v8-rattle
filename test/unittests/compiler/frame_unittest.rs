// Copyright 2021 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/compiler/frame-unittest.cc

use crate::lib::__memory::allocator::allocator;
use crate::lib::__memory::unique_ptr::{
    make_unique_T_712, unique_ptr_07d7, unique_ptr_11d9, unique_ptr_26b3, unique_ptr_33d6, unique_ptr_3e26,
    unique_ptr_5d2c, unique_ptr_6fe5, unique_ptr_a800, unique_ptr_b7c2, unique_ptr_da00, unique_ptr_e52d,
};
use crate::lib::string::basic_string;
use crate::src::codegen::aligned_slot_allocator::AlignedSlotAllocator;
use crate::src::compiler::frame::Frame;
use crate::src::zone::zone::Zone;
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::GetTypeId_FrameTest;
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

pub const kSlotSize: i32 = AlignedSlotAllocator::kSlotSize;

pub const kFixed1: i32 = 1;

pub static kFixed1_: rt::Const<i32> = rt::Const::new(kFixed1);

pub const kFixed3: i32 = 3;

pub static kFixed3_: rt::Const<i32> = rt::Const::new(kFixed3);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FrameTest {
    pub base: Test,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FrameTest_vtable {
    pub destroy: unsafe fn(*mut FrameTest),
    pub delete: unsafe fn(*mut FrameTest),
    pub SetUp: unsafe fn(*mut FrameTest),
    pub TearDown: unsafe fn(*mut FrameTest),
    pub TestBody: unsafe fn(*mut FrameTest),
    pub Setup: unsafe fn(*mut FrameTest) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static FrameTest_VTABLE: rt::Const<(rt::VTable<FrameTest_vtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: FrameTest_vtable {
        destroy: FrameTest::dtor,
        delete: |p0| unsafe {
            FrameTest::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: |p0| rt::pure_virtual(),
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl FrameTest {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Test::ctor(this as *mut Test);
        (*this).base.vptr = &raw const FrameTest_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Test::dtor(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FrameTest_Constructor_Test {
    pub base: FrameTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FrameTest_Constructor_Test_vtable {
    pub destroy: unsafe fn(*mut FrameTest_Constructor_Test),
    pub delete: unsafe fn(*mut FrameTest_Constructor_Test),
    pub SetUp: unsafe fn(*mut FrameTest_Constructor_Test),
    pub TearDown: unsafe fn(*mut FrameTest_Constructor_Test),
    pub TestBody: unsafe fn(*mut FrameTest_Constructor_Test),
    pub Setup: unsafe fn(*mut FrameTest_Constructor_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static FrameTest_Constructor_Test_VTABLE: rt::Const<(rt::VTable<FrameTest_Constructor_Test_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: FrameTest_Constructor_Test_vtable {
            destroy: FrameTest_Constructor_Test::dtor,
            delete: |p0| unsafe {
                FrameTest_Constructor_Test::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
            TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
            TestBody: FrameTest_Constructor_Test::TestBody,
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        },
    },));

impl FrameTest_Constructor_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        FrameTest::ctor(this as *mut FrameTest);
        (*this).base.base.vptr = &raw const FrameTest_Constructor_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        rt::local!(frame, Frame);
        Frame::ctor(frame, kFixed3, std::ptr::null_mut::<Zone>());
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(
                &raw mut gtest_ar,
                c"kFixed3".as_ptr(),
                c"frame.GetTotalFrameSlotCount()".as_ptr(),
                kFixed3_.p(),
                &Frame::GetTotalFrameSlotCount(frame),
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
                        c"../../test/unittests/compiler/frame-unittest.cc".as_ptr(),
                        29,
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
                c"kFixed3".as_ptr(),
                c"frame.GetFixedSlotCount()".as_ptr(),
                kFixed3_.p(),
                &Frame::GetFixedSlotCount(frame),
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
                        c"../../test/unittests/compiler/frame-unittest.cc".as_ptr(),
                        30,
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
                c"frame.GetSpillSlotCount()".as_ptr(),
                &0,
                &Frame::GetSpillSlotCount(frame),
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
                        c"../../test/unittests/compiler/frame-unittest.cc".as_ptr(),
                        31,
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
                c"0".as_ptr(),
                c"frame.GetReturnSlotCount()".as_ptr(),
                &0,
                &Frame::GetReturnSlotCount(frame),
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
                        c"../../test/unittests/compiler/frame-unittest.cc".as_ptr(),
                        32,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_12.live(), a_11);
                }
            }
        }
    }
}

pub static FrameTest_Constructor_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_FrameTest_Constructor_Test_test_info_() {
    *FrameTest_Constructor_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_a800);
        <basic_string<i8>>::ctor_0(t_1.p(), c"FrameTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"Constructor".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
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
            GetTypeId_FrameTest(),
            SuiteApiResolver::<FrameTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/frame-unittest.cc".as_ptr(),
                27,
            ),
            SuiteApiResolver::<FrameTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/frame-unittest.cc".as_ptr(),
                27,
            ),
            unique_ptr_a800::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<FrameTest_Constructor_Test>>(TestFactoryImpl::<
                    FrameTest_Constructor_Test,
                >::internal_new_9a34c(
                ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl FrameTest_Constructor_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { FrameTest::dtor(this as *mut FrameTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FrameTest_ReserveSpillSlots_Test {
    pub base: FrameTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FrameTest_ReserveSpillSlots_Test_vtable {
    pub destroy: unsafe fn(*mut FrameTest_ReserveSpillSlots_Test),
    pub delete: unsafe fn(*mut FrameTest_ReserveSpillSlots_Test),
    pub SetUp: unsafe fn(*mut FrameTest_ReserveSpillSlots_Test),
    pub TearDown: unsafe fn(*mut FrameTest_ReserveSpillSlots_Test),
    pub TestBody: unsafe fn(*mut FrameTest_ReserveSpillSlots_Test),
    pub Setup: unsafe fn(*mut FrameTest_ReserveSpillSlots_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static FrameTest_ReserveSpillSlots_Test_VTABLE: rt::Const<(rt::VTable<FrameTest_ReserveSpillSlots_Test_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: FrameTest_ReserveSpillSlots_Test_vtable {
            destroy: FrameTest_ReserveSpillSlots_Test::dtor,
            delete: |p0| unsafe {
                FrameTest_ReserveSpillSlots_Test::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
            TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
            TestBody: FrameTest_ReserveSpillSlots_Test::TestBody,
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        },
    },));

impl FrameTest_ReserveSpillSlots_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        FrameTest::ctor(this as *mut FrameTest);
        (*this).base.base.vptr = &raw const FrameTest_ReserveSpillSlots_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        rt::local!(frame, Frame);
        Frame::ctor(frame, kFixed3, std::ptr::null_mut::<Zone>());
        let kReserve2: i32 = 2;
        Frame::ReserveSpillSlots(frame, kReserve2 as usize);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(
                &raw mut gtest_ar,
                c"kFixed3 + kReserve2".as_ptr(),
                c"frame.GetTotalFrameSlotCount()".as_ptr(),
                &(kFixed3 + 2),
                &Frame::GetTotalFrameSlotCount(frame),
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
                        c"../../test/unittests/compiler/frame-unittest.cc".as_ptr(),
                        40,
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
                c"kFixed3".as_ptr(),
                c"frame.GetFixedSlotCount()".as_ptr(),
                kFixed3_.p(),
                &Frame::GetFixedSlotCount(frame),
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
                        c"../../test/unittests/compiler/frame-unittest.cc".as_ptr(),
                        41,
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
                c"kReserve2".as_ptr(),
                c"frame.GetSpillSlotCount()".as_ptr(),
                &raw const kReserve2,
                &Frame::GetSpillSlotCount(frame),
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
                        c"../../test/unittests/compiler/frame-unittest.cc".as_ptr(),
                        42,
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
                c"0".as_ptr(),
                c"frame.GetReturnSlotCount()".as_ptr(),
                &0,
                &Frame::GetReturnSlotCount(frame),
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
                        c"../../test/unittests/compiler/frame-unittest.cc".as_ptr(),
                        43,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_12.live(), a_11);
                }
            }
        }
    }
}

pub static FrameTest_ReserveSpillSlots_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_FrameTest_ReserveSpillSlots_Test_test_info_() {
    *FrameTest_ReserveSpillSlots_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_07d7);
        <basic_string<i8>>::ctor_0(t_1.p(), c"FrameTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"ReserveSpillSlots".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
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
            GetTypeId_FrameTest(),
            SuiteApiResolver::<FrameTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/frame-unittest.cc".as_ptr(),
                35,
            ),
            SuiteApiResolver::<FrameTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/frame-unittest.cc".as_ptr(),
                35,
            ),
            unique_ptr_07d7::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<FrameTest_ReserveSpillSlots_Test>>(TestFactoryImpl::<
                    FrameTest_ReserveSpillSlots_Test,
                >::internal_new_7c7fc(
                ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl FrameTest_ReserveSpillSlots_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { FrameTest::dtor(this as *mut FrameTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FrameTest_EnsureReturnSlots_Test {
    pub base: FrameTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FrameTest_EnsureReturnSlots_Test_vtable {
    pub destroy: unsafe fn(*mut FrameTest_EnsureReturnSlots_Test),
    pub delete: unsafe fn(*mut FrameTest_EnsureReturnSlots_Test),
    pub SetUp: unsafe fn(*mut FrameTest_EnsureReturnSlots_Test),
    pub TearDown: unsafe fn(*mut FrameTest_EnsureReturnSlots_Test),
    pub TestBody: unsafe fn(*mut FrameTest_EnsureReturnSlots_Test),
    pub Setup: unsafe fn(*mut FrameTest_EnsureReturnSlots_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static FrameTest_EnsureReturnSlots_Test_VTABLE: rt::Const<(rt::VTable<FrameTest_EnsureReturnSlots_Test_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: FrameTest_EnsureReturnSlots_Test_vtable {
            destroy: FrameTest_EnsureReturnSlots_Test::dtor,
            delete: |p0| unsafe {
                FrameTest_EnsureReturnSlots_Test::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
            TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
            TestBody: FrameTest_EnsureReturnSlots_Test::TestBody,
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        },
    },));

impl FrameTest_EnsureReturnSlots_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        FrameTest::ctor(this as *mut FrameTest);
        (*this).base.base.vptr = &raw const FrameTest_EnsureReturnSlots_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        rt::local!(frame, Frame);
        Frame::ctor(frame, kFixed3, std::ptr::null_mut::<Zone>());
        let kReturn3: i32 = 3;
        let kReturn5: i32 = 5;
        let kReturn2: i32 = 2;
        Frame::EnsureReturnSlots(frame, kReturn3);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(
                &raw mut gtest_ar,
                c"kFixed3 + kReturn3".as_ptr(),
                c"frame.GetTotalFrameSlotCount()".as_ptr(),
                &(kFixed3 + 3),
                &Frame::GetTotalFrameSlotCount(frame),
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
                        c"../../test/unittests/compiler/frame-unittest.cc".as_ptr(),
                        53,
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
                c"kFixed3".as_ptr(),
                c"frame.GetFixedSlotCount()".as_ptr(),
                kFixed3_.p(),
                &Frame::GetFixedSlotCount(frame),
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
                        c"../../test/unittests/compiler/frame-unittest.cc".as_ptr(),
                        54,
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
                c"frame.GetSpillSlotCount()".as_ptr(),
                &0,
                &Frame::GetSpillSlotCount(frame),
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
                        c"../../test/unittests/compiler/frame-unittest.cc".as_ptr(),
                        55,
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
                c"kReturn3".as_ptr(),
                c"frame.GetReturnSlotCount()".as_ptr(),
                &raw const kReturn3,
                &Frame::GetReturnSlotCount(frame),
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
                        c"../../test/unittests/compiler/frame-unittest.cc".as_ptr(),
                        56,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_12.live(), a_11);
                }
            }
        }
        // Returns should grow by 2 slots.
        Frame::EnsureReturnSlots(frame, kReturn5);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(
                &raw mut gtest_ar,
                c"kFixed3 + kReturn5".as_ptr(),
                c"frame.GetTotalFrameSlotCount()".as_ptr(),
                &(kFixed3 + 5),
                &Frame::GetTotalFrameSlotCount(frame),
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
                        c"../../test/unittests/compiler/frame-unittest.cc".as_ptr(),
                        60,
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
                c"kFixed3".as_ptr(),
                c"frame.GetFixedSlotCount()".as_ptr(),
                kFixed3_.p(),
                &Frame::GetFixedSlotCount(frame),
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
                        c"../../test/unittests/compiler/frame-unittest.cc".as_ptr(),
                        61,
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
                c"0".as_ptr(),
                c"frame.GetSpillSlotCount()".as_ptr(),
                &0,
                &Frame::GetSpillSlotCount(frame),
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
                        c"../../test/unittests/compiler/frame-unittest.cc".as_ptr(),
                        62,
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
                c"kReturn5".as_ptr(),
                c"frame.GetReturnSlotCount()".as_ptr(),
                &raw const kReturn5,
                &Frame::GetReturnSlotCount(frame),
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
                        c"../../test/unittests/compiler/frame-unittest.cc".as_ptr(),
                        63,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_24.live(), a_23);
                }
            }
        }
        // Returns shouldn't grow.
        Frame::EnsureReturnSlots(frame, kReturn2);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(
                &raw mut gtest_ar,
                c"kFixed3 + kReturn5".as_ptr(),
                c"frame.GetTotalFrameSlotCount()".as_ptr(),
                &(kFixed3 + 5),
                &Frame::GetTotalFrameSlotCount(frame),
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
                        c"../../test/unittests/compiler/frame-unittest.cc".as_ptr(),
                        67,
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
                c"kFixed3".as_ptr(),
                c"frame.GetFixedSlotCount()".as_ptr(),
                kFixed3_.p(),
                &Frame::GetFixedSlotCount(frame),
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
                        c"../../test/unittests/compiler/frame-unittest.cc".as_ptr(),
                        68,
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
                c"0".as_ptr(),
                c"frame.GetSpillSlotCount()".as_ptr(),
                &0,
                &Frame::GetSpillSlotCount(frame),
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
                        c"../../test/unittests/compiler/frame-unittest.cc".as_ptr(),
                        69,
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
                c"kReturn5".as_ptr(),
                c"frame.GetReturnSlotCount()".as_ptr(),
                &raw const kReturn5,
                &Frame::GetReturnSlotCount(frame),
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
                        c"../../test/unittests/compiler/frame-unittest.cc".as_ptr(),
                        70,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_36.live(), a_35);
                }
            }
        }
    }
}

pub static FrameTest_EnsureReturnSlots_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_FrameTest_EnsureReturnSlots_Test_test_info_() {
    *FrameTest_EnsureReturnSlots_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_11d9);
        <basic_string<i8>>::ctor_0(t_1.p(), c"FrameTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"EnsureReturnSlots".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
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
            GetTypeId_FrameTest(),
            SuiteApiResolver::<FrameTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/frame-unittest.cc".as_ptr(),
                46,
            ),
            SuiteApiResolver::<FrameTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/frame-unittest.cc".as_ptr(),
                46,
            ),
            unique_ptr_11d9::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<FrameTest_EnsureReturnSlots_Test>>(TestFactoryImpl::<
                    FrameTest_EnsureReturnSlots_Test,
                >::internal_new_683fc(
                ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl FrameTest_EnsureReturnSlots_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { FrameTest::dtor(this as *mut FrameTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FrameTest_AllocateSavedCalleeRegisterSlots_Test {
    pub base: FrameTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FrameTest_AllocateSavedCalleeRegisterSlots_Test_vtable {
    pub destroy: unsafe fn(*mut FrameTest_AllocateSavedCalleeRegisterSlots_Test),
    pub delete: unsafe fn(*mut FrameTest_AllocateSavedCalleeRegisterSlots_Test),
    pub SetUp: unsafe fn(*mut FrameTest_AllocateSavedCalleeRegisterSlots_Test),
    pub TearDown: unsafe fn(*mut FrameTest_AllocateSavedCalleeRegisterSlots_Test),
    pub TestBody: unsafe fn(*mut FrameTest_AllocateSavedCalleeRegisterSlots_Test),
    pub Setup:
        unsafe fn(*mut FrameTest_AllocateSavedCalleeRegisterSlots_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static FrameTest_AllocateSavedCalleeRegisterSlots_Test_VTABLE: rt::Const<(
    rt::VTable<FrameTest_AllocateSavedCalleeRegisterSlots_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: FrameTest_AllocateSavedCalleeRegisterSlots_Test_vtable {
        destroy: FrameTest_AllocateSavedCalleeRegisterSlots_Test::dtor,
        delete: |p0| unsafe {
            FrameTest_AllocateSavedCalleeRegisterSlots_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: FrameTest_AllocateSavedCalleeRegisterSlots_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl FrameTest_AllocateSavedCalleeRegisterSlots_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        FrameTest::ctor(this as *mut FrameTest);
        (*this).base.base.vptr =
            &raw const FrameTest_AllocateSavedCalleeRegisterSlots_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        rt::local!(frame, Frame);
        Frame::ctor(frame, kFixed3, std::ptr::null_mut::<Zone>());
        let kFirstSlots: i32 = 2;
        let kSecondSlots: i32 = 3;
        Frame::AllocateSavedCalleeRegisterSlots(frame, kFirstSlots);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(
                &raw mut gtest_ar,
                c"kFixed3 + kFirstSlots".as_ptr(),
                c"frame.GetTotalFrameSlotCount()".as_ptr(),
                &(kFixed3 + 2),
                &Frame::GetTotalFrameSlotCount(frame),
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
                        c"../../test/unittests/compiler/frame-unittest.cc".as_ptr(),
                        79,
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
                c"kFixed3".as_ptr(),
                c"frame.GetFixedSlotCount()".as_ptr(),
                kFixed3_.p(),
                &Frame::GetFixedSlotCount(frame),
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
                        c"../../test/unittests/compiler/frame-unittest.cc".as_ptr(),
                        80,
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
                c"frame.GetSpillSlotCount()".as_ptr(),
                &0,
                &Frame::GetSpillSlotCount(frame),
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
                        c"../../test/unittests/compiler/frame-unittest.cc".as_ptr(),
                        81,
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
                c"0".as_ptr(),
                c"frame.GetReturnSlotCount()".as_ptr(),
                &0,
                &Frame::GetReturnSlotCount(frame),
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
                        c"../../test/unittests/compiler/frame-unittest.cc".as_ptr(),
                        82,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_12.live(), a_11);
                }
            }
        }
        Frame::AllocateSavedCalleeRegisterSlots(frame, kSecondSlots);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(
                &raw mut gtest_ar,
                c"kFixed3 + kFirstSlots + kSecondSlots".as_ptr(),
                c"frame.GetTotalFrameSlotCount()".as_ptr(),
                &(kFixed3 + 2 + 3),
                &Frame::GetTotalFrameSlotCount(frame),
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
                        c"../../test/unittests/compiler/frame-unittest.cc".as_ptr(),
                        86,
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
                c"kFixed3".as_ptr(),
                c"frame.GetFixedSlotCount()".as_ptr(),
                kFixed3_.p(),
                &Frame::GetFixedSlotCount(frame),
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
                        c"../../test/unittests/compiler/frame-unittest.cc".as_ptr(),
                        87,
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
                c"0".as_ptr(),
                c"frame.GetSpillSlotCount()".as_ptr(),
                &0,
                &Frame::GetSpillSlotCount(frame),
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
                        c"../../test/unittests/compiler/frame-unittest.cc".as_ptr(),
                        88,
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
                c"0".as_ptr(),
                c"frame.GetReturnSlotCount()".as_ptr(),
                &0,
                &Frame::GetReturnSlotCount(frame),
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
                        c"../../test/unittests/compiler/frame-unittest.cc".as_ptr(),
                        89,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_24.live(), a_23);
                }
            }
        }
    }
}

pub static FrameTest_AllocateSavedCalleeRegisterSlots_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_FrameTest_AllocateSavedCalleeRegisterSlots_Test_test_info_() {
    *FrameTest_AllocateSavedCalleeRegisterSlots_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_6fe5);
        <basic_string<i8>>::ctor_0(t_1.p(), c"FrameTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"AllocateSavedCalleeRegisterSlots".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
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
            GetTypeId_FrameTest(),
            SuiteApiResolver::<FrameTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/frame-unittest.cc".as_ptr(),
                73,
            ),
            SuiteApiResolver::<FrameTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/frame-unittest.cc".as_ptr(),
                73,
            ),
            unique_ptr_6fe5::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<FrameTest_AllocateSavedCalleeRegisterSlots_Test>>(
                    TestFactoryImpl::<FrameTest_AllocateSavedCalleeRegisterSlots_Test>::internal_new_f6c2f(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl FrameTest_AllocateSavedCalleeRegisterSlots_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { FrameTest::dtor(this as *mut FrameTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FrameTest_AlignSavedCalleeRegisterSlots_Test {
    pub base: FrameTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FrameTest_AlignSavedCalleeRegisterSlots_Test_vtable {
    pub destroy: unsafe fn(*mut FrameTest_AlignSavedCalleeRegisterSlots_Test),
    pub delete: unsafe fn(*mut FrameTest_AlignSavedCalleeRegisterSlots_Test),
    pub SetUp: unsafe fn(*mut FrameTest_AlignSavedCalleeRegisterSlots_Test),
    pub TearDown: unsafe fn(*mut FrameTest_AlignSavedCalleeRegisterSlots_Test),
    pub TestBody: unsafe fn(*mut FrameTest_AlignSavedCalleeRegisterSlots_Test),
    pub Setup: unsafe fn(*mut FrameTest_AlignSavedCalleeRegisterSlots_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static FrameTest_AlignSavedCalleeRegisterSlots_Test_VTABLE: rt::Const<(
    rt::VTable<FrameTest_AlignSavedCalleeRegisterSlots_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: FrameTest_AlignSavedCalleeRegisterSlots_Test_vtable {
        destroy: FrameTest_AlignSavedCalleeRegisterSlots_Test::dtor,
        delete: |p0| unsafe {
            FrameTest_AlignSavedCalleeRegisterSlots_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: FrameTest_AlignSavedCalleeRegisterSlots_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl FrameTest_AlignSavedCalleeRegisterSlots_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        FrameTest::ctor(this as *mut FrameTest);
        (*this).base.base.vptr =
            &raw const FrameTest_AlignSavedCalleeRegisterSlots_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        rt::local!(frame, Frame);
        Frame::ctor(frame, kFixed3, std::ptr::null_mut::<Zone>());
        let kSlots: i32 = 2; // An even number leaves the slots misaligned.
        Frame::AllocateSavedCalleeRegisterSlots(frame, kSlots);
        // Align, which should add 1 padding slot.
        Frame::AlignSavedCalleeRegisterSlots(frame, 2 * kSlotSize);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(
                &raw mut gtest_ar,
                c"kFixed3 + kSlots + 1".as_ptr(),
                c"frame.GetTotalFrameSlotCount()".as_ptr(),
                &(kFixed3 + 3),
                &Frame::GetTotalFrameSlotCount(frame),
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
                        c"../../test/unittests/compiler/frame-unittest.cc".as_ptr(),
                        100,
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
                c"kFixed3".as_ptr(),
                c"frame.GetFixedSlotCount()".as_ptr(),
                kFixed3_.p(),
                &Frame::GetFixedSlotCount(frame),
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
                        c"../../test/unittests/compiler/frame-unittest.cc".as_ptr(),
                        101,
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
                c"1".as_ptr(),
                c"frame.GetSpillSlotCount()".as_ptr(),
                &1,
                &Frame::GetSpillSlotCount(frame),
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
                        c"../../test/unittests/compiler/frame-unittest.cc".as_ptr(),
                        102,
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
                c"0".as_ptr(),
                c"frame.GetReturnSlotCount()".as_ptr(),
                &0,
                &Frame::GetReturnSlotCount(frame),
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
                        c"../../test/unittests/compiler/frame-unittest.cc".as_ptr(),
                        103,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_12.live(), a_11);
                }
            }
        }
        // Align again, which should not add a padding slot.
        Frame::AlignSavedCalleeRegisterSlots(frame, 2 * kSlotSize);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(
                &raw mut gtest_ar,
                c"kFixed3 + kSlots + 1".as_ptr(),
                c"frame.GetTotalFrameSlotCount()".as_ptr(),
                &(kFixed3 + 3),
                &Frame::GetTotalFrameSlotCount(frame),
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
                        c"../../test/unittests/compiler/frame-unittest.cc".as_ptr(),
                        107,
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
                c"kFixed3".as_ptr(),
                c"frame.GetFixedSlotCount()".as_ptr(),
                kFixed3_.p(),
                &Frame::GetFixedSlotCount(frame),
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
                        c"../../test/unittests/compiler/frame-unittest.cc".as_ptr(),
                        108,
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
                c"1".as_ptr(),
                c"frame.GetSpillSlotCount()".as_ptr(),
                &1,
                &Frame::GetSpillSlotCount(frame),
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
                        c"../../test/unittests/compiler/frame-unittest.cc".as_ptr(),
                        109,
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
                c"0".as_ptr(),
                c"frame.GetReturnSlotCount()".as_ptr(),
                &0,
                &Frame::GetReturnSlotCount(frame),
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
                        c"../../test/unittests/compiler/frame-unittest.cc".as_ptr(),
                        110,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_24.live(), a_23);
                }
            }
        }
    }
}

pub static FrameTest_AlignSavedCalleeRegisterSlots_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_FrameTest_AlignSavedCalleeRegisterSlots_Test_test_info_() {
    *FrameTest_AlignSavedCalleeRegisterSlots_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_b7c2);
        <basic_string<i8>>::ctor_0(t_1.p(), c"FrameTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"AlignSavedCalleeRegisterSlots".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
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
            GetTypeId_FrameTest(),
            SuiteApiResolver::<FrameTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/frame-unittest.cc".as_ptr(),
                92,
            ),
            SuiteApiResolver::<FrameTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/frame-unittest.cc".as_ptr(),
                92,
            ),
            unique_ptr_b7c2::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<FrameTest_AlignSavedCalleeRegisterSlots_Test>>(
                    TestFactoryImpl::<FrameTest_AlignSavedCalleeRegisterSlots_Test>::internal_new_3ca31(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl FrameTest_AlignSavedCalleeRegisterSlots_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { FrameTest::dtor(this as *mut FrameTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FrameTest_AllocateSpillSlotAligned_Test {
    pub base: FrameTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FrameTest_AllocateSpillSlotAligned_Test_vtable {
    pub destroy: unsafe fn(*mut FrameTest_AllocateSpillSlotAligned_Test),
    pub delete: unsafe fn(*mut FrameTest_AllocateSpillSlotAligned_Test),
    pub SetUp: unsafe fn(*mut FrameTest_AllocateSpillSlotAligned_Test),
    pub TearDown: unsafe fn(*mut FrameTest_AllocateSpillSlotAligned_Test),
    pub TestBody: unsafe fn(*mut FrameTest_AllocateSpillSlotAligned_Test),
    pub Setup: unsafe fn(*mut FrameTest_AllocateSpillSlotAligned_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static FrameTest_AllocateSpillSlotAligned_Test_VTABLE: rt::Const<(
    rt::VTable<FrameTest_AllocateSpillSlotAligned_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: FrameTest_AllocateSpillSlotAligned_Test_vtable {
        destroy: FrameTest_AllocateSpillSlotAligned_Test::dtor,
        delete: |p0| unsafe {
            FrameTest_AllocateSpillSlotAligned_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: FrameTest_AllocateSpillSlotAligned_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl FrameTest_AllocateSpillSlotAligned_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        FrameTest::ctor(this as *mut FrameTest);
        (*this).base.base.vptr =
            &raw const FrameTest_AllocateSpillSlotAligned_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        rt::local!(frame, Frame);
        Frame::ctor(frame, kFixed1, std::ptr::null_mut::<Zone>());
        // Allocate a quad slot, which must add 3 padding slots. Frame returns the
        // last index of the 4 slot allocation.
        let end = kFixed1 + 3 + 4;
        let mut slot = kFixed1 + 3 + 4 - 1;
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(
                &raw mut gtest_ar,
                c"slot".as_ptr(),
                c"frame.AllocateSpillSlot(4 * kSlotSize, 4 * kSlotSize)".as_ptr(),
                &raw const slot,
                &Frame::AllocateSpillSlot(frame, 4 * kSlotSize, 4 * kSlotSize, false),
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
                        c"../../test/unittests/compiler/frame-unittest.cc".as_ptr(),
                        120,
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
                c"end".as_ptr(),
                c"frame.GetTotalFrameSlotCount()".as_ptr(),
                &raw const end,
                &Frame::GetTotalFrameSlotCount(frame),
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
                        c"../../test/unittests/compiler/frame-unittest.cc".as_ptr(),
                        121,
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
                c"kFixed1".as_ptr(),
                c"frame.GetFixedSlotCount()".as_ptr(),
                kFixed1_.p(),
                &Frame::GetFixedSlotCount(frame),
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
                        c"../../test/unittests/compiler/frame-unittest.cc".as_ptr(),
                        122,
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
                c"end - kFixed1".as_ptr(),
                c"frame.GetSpillSlotCount()".as_ptr(),
                &end.wrapping_sub(kFixed1),
                &Frame::GetSpillSlotCount(frame),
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
                        c"../../test/unittests/compiler/frame-unittest.cc".as_ptr(),
                        123,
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
                c"0".as_ptr(),
                c"frame.GetReturnSlotCount()".as_ptr(),
                &0,
                &Frame::GetReturnSlotCount(frame),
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
                        c"../../test/unittests/compiler/frame-unittest.cc".as_ptr(),
                        124,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_15.live(), a_14);
                }
            }
        }
        // Allocate a double slot, which should leave the first padding slot and
        // take the last two slots of padding.
        slot = kFixed1 + 1 + 2 - 1;
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(
                &raw mut gtest_ar,
                c"slot".as_ptr(),
                c"frame.AllocateSpillSlot(2 * kSlotSize, 2 * kSlotSize)".as_ptr(),
                &raw const slot,
                &Frame::AllocateSpillSlot(frame, 2 * kSlotSize, 2 * kSlotSize, false),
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
                        c"../../test/unittests/compiler/frame-unittest.cc".as_ptr(),
                        129,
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
                c"end".as_ptr(),
                c"frame.GetTotalFrameSlotCount()".as_ptr(),
                &raw const end,
                &Frame::GetTotalFrameSlotCount(frame),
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
                        c"../../test/unittests/compiler/frame-unittest.cc".as_ptr(),
                        130,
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
                c"kFixed1".as_ptr(),
                c"frame.GetFixedSlotCount()".as_ptr(),
                kFixed1_.p(),
                &Frame::GetFixedSlotCount(frame),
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
                        c"../../test/unittests/compiler/frame-unittest.cc".as_ptr(),
                        131,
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
                c"end - kFixed1".as_ptr(),
                c"frame.GetSpillSlotCount()".as_ptr(),
                &end.wrapping_sub(kFixed1),
                &Frame::GetSpillSlotCount(frame),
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
                        c"../../test/unittests/compiler/frame-unittest.cc".as_ptr(),
                        132,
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
                c"0".as_ptr(),
                c"frame.GetReturnSlotCount()".as_ptr(),
                &0,
                &Frame::GetReturnSlotCount(frame),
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
                        c"../../test/unittests/compiler/frame-unittest.cc".as_ptr(),
                        133,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_30.live(), a_29);
                }
            }
        }
        // Allocate a single slot, which should take the last padding slot.
        slot = kFixed1;
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(
                &raw mut gtest_ar,
                c"slot".as_ptr(),
                c"frame.AllocateSpillSlot(kSlotSize, kSlotSize)".as_ptr(),
                &raw const slot,
                &Frame::AllocateSpillSlot(frame, kSlotSize, kSlotSize, false),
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
                        c"../../test/unittests/compiler/frame-unittest.cc".as_ptr(),
                        137,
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
                c"end".as_ptr(),
                c"frame.GetTotalFrameSlotCount()".as_ptr(),
                &raw const end,
                &Frame::GetTotalFrameSlotCount(frame),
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
                        c"../../test/unittests/compiler/frame-unittest.cc".as_ptr(),
                        138,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_36.live(), a_35);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(
                &raw mut gtest_ar,
                c"kFixed1".as_ptr(),
                c"frame.GetFixedSlotCount()".as_ptr(),
                kFixed1_.p(),
                &Frame::GetFixedSlotCount(frame),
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
                        c"../../test/unittests/compiler/frame-unittest.cc".as_ptr(),
                        139,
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
                c"end - kFixed1".as_ptr(),
                c"frame.GetSpillSlotCount()".as_ptr(),
                &end.wrapping_sub(kFixed1),
                &Frame::GetSpillSlotCount(frame),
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
                        c"../../test/unittests/compiler/frame-unittest.cc".as_ptr(),
                        140,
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
                c"0".as_ptr(),
                c"frame.GetReturnSlotCount()".as_ptr(),
                &0,
                &Frame::GetReturnSlotCount(frame),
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
                        c"../../test/unittests/compiler/frame-unittest.cc".as_ptr(),
                        141,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_45.live(), a_44);
                }
            }
        }
    }
}

pub static FrameTest_AllocateSpillSlotAligned_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_FrameTest_AllocateSpillSlotAligned_Test_test_info_() {
    *FrameTest_AllocateSpillSlotAligned_Test_test_info_.start() =
        {
            rt::temp!(t_1, basic_string<i8>);
            rt::temp!(t_3, basic_string<i8>);
            rt::temp!(t_2, CodeLocation);
            rt::temp!(t_4, unique_ptr_3e26);
            <basic_string<i8>>::ctor_0(t_1.p(), c"FrameTest".as_ptr(), rt::zeroed!(allocator<i8>));
            MakeAndRegisterTestInfo(
                t_1.live(),
                c"AllocateSpillSlotAligned".as_ptr(),
                std::ptr::null::<i8>(),
                std::ptr::null::<i8>(),
                {
                    CodeLocation::ctor_string(
                        t_2.p(),
                        {
                            <basic_string<i8>>::ctor_0(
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
                GetTypeId_FrameTest(),
                SuiteApiResolver::<FrameTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                    c"../../test/unittests/compiler/frame-unittest.cc".as_ptr(),
                    113,
                ),
                SuiteApiResolver::<FrameTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                    c"../../test/unittests/compiler/frame-unittest.cc".as_ptr(),
                    113,
                ),
                unique_ptr_3e26::release({
                    *t_4.p() = make_unique_T_712::<TestFactoryImpl<FrameTest_AllocateSpillSlotAligned_Test>>(
                        TestFactoryImpl::<FrameTest_AllocateSpillSlotAligned_Test>::internal_new_8c3e4(),
                    );
                    t_4.live()
                }) as *mut TestFactoryBase,
            )
        };
}

impl FrameTest_AllocateSpillSlotAligned_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { FrameTest::dtor(this as *mut FrameTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FrameTest_AllocateSpillSlotAlignedWithReturns_Test {
    pub base: FrameTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FrameTest_AllocateSpillSlotAlignedWithReturns_Test_vtable {
    pub destroy: unsafe fn(*mut FrameTest_AllocateSpillSlotAlignedWithReturns_Test),
    pub delete: unsafe fn(*mut FrameTest_AllocateSpillSlotAlignedWithReturns_Test),
    pub SetUp: unsafe fn(*mut FrameTest_AllocateSpillSlotAlignedWithReturns_Test),
    pub TearDown: unsafe fn(*mut FrameTest_AllocateSpillSlotAlignedWithReturns_Test),
    pub TestBody: unsafe fn(*mut FrameTest_AllocateSpillSlotAlignedWithReturns_Test),
    pub Setup:
        unsafe fn(*mut FrameTest_AllocateSpillSlotAlignedWithReturns_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static FrameTest_AllocateSpillSlotAlignedWithReturns_Test_VTABLE: rt::Const<(
    rt::VTable<FrameTest_AllocateSpillSlotAlignedWithReturns_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: FrameTest_AllocateSpillSlotAlignedWithReturns_Test_vtable {
        destroy: FrameTest_AllocateSpillSlotAlignedWithReturns_Test::dtor,
        delete: |p0| unsafe {
            FrameTest_AllocateSpillSlotAlignedWithReturns_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: FrameTest_AllocateSpillSlotAlignedWithReturns_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl FrameTest_AllocateSpillSlotAlignedWithReturns_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        FrameTest::ctor(this as *mut FrameTest);
        (*this).base.base.vptr =
            &raw const FrameTest_AllocateSpillSlotAlignedWithReturns_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        rt::local!(frame, Frame);
        Frame::ctor(frame, kFixed3, std::ptr::null_mut::<Zone>());
        let kReturn3: i32 = 3;
        let kReturn5: i32 = 5;
        Frame::EnsureReturnSlots(frame, kReturn3);
        // Allocate a double slot, which must add 1 padding slot. This should occupy
        // slots 4 and 5, and AllocateSpillSlot returns the last slot index.
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(
                &raw mut gtest_ar,
                c"kFixed3 + 2".as_ptr(),
                c"frame.AllocateSpillSlot(2 * kSlotSize, 2 * kSlotSize)".as_ptr(),
                &(kFixed3 + 2),
                &Frame::AllocateSpillSlot(frame, 2 * kSlotSize, 2 * kSlotSize, false),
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
                        c"../../test/unittests/compiler/frame-unittest.cc".as_ptr(),
                        153,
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
                c"kFixed3 + kReturn3 + 3".as_ptr(),
                c"frame.GetTotalFrameSlotCount()".as_ptr(),
                &(kFixed3 + 3 + 3),
                &Frame::GetTotalFrameSlotCount(frame),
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
                        c"../../test/unittests/compiler/frame-unittest.cc".as_ptr(),
                        154,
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
                c"kFixed3".as_ptr(),
                c"frame.GetFixedSlotCount()".as_ptr(),
                kFixed3_.p(),
                &Frame::GetFixedSlotCount(frame),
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
                        c"../../test/unittests/compiler/frame-unittest.cc".as_ptr(),
                        155,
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
                c"3".as_ptr(),
                c"frame.GetSpillSlotCount()".as_ptr(),
                &3,
                &Frame::GetSpillSlotCount(frame),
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
                        c"../../test/unittests/compiler/frame-unittest.cc".as_ptr(),
                        156,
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
                c"kReturn3".as_ptr(),
                c"frame.GetReturnSlotCount()".as_ptr(),
                &raw const kReturn3,
                &Frame::GetReturnSlotCount(frame),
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
                        c"../../test/unittests/compiler/frame-unittest.cc".as_ptr(),
                        157,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_15.live(), a_14);
                }
            }
        }
        Frame::EnsureReturnSlots(frame, kReturn5);
        // Allocate a single slot, which should take the padding slot.
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(
                &raw mut gtest_ar,
                c"kFixed3".as_ptr(),
                c"frame.AllocateSpillSlot(kSlotSize, kSlotSize)".as_ptr(),
                kFixed3_.p(),
                &Frame::AllocateSpillSlot(frame, kSlotSize, kSlotSize, false),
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
                        c"../../test/unittests/compiler/frame-unittest.cc".as_ptr(),
                        162,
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
                c"kFixed3 + kReturn5 + 3".as_ptr(),
                c"frame.GetTotalFrameSlotCount()".as_ptr(),
                &(kFixed3 + 5 + 3),
                &Frame::GetTotalFrameSlotCount(frame),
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
                        c"../../test/unittests/compiler/frame-unittest.cc".as_ptr(),
                        163,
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
                c"kFixed3".as_ptr(),
                c"frame.GetFixedSlotCount()".as_ptr(),
                kFixed3_.p(),
                &Frame::GetFixedSlotCount(frame),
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
                        c"../../test/unittests/compiler/frame-unittest.cc".as_ptr(),
                        164,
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
                c"3".as_ptr(),
                c"frame.GetSpillSlotCount()".as_ptr(),
                &3,
                &Frame::GetSpillSlotCount(frame),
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
                        c"../../test/unittests/compiler/frame-unittest.cc".as_ptr(),
                        165,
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
                c"kReturn5".as_ptr(),
                c"frame.GetReturnSlotCount()".as_ptr(),
                &raw const kReturn5,
                &Frame::GetReturnSlotCount(frame),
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
                        c"../../test/unittests/compiler/frame-unittest.cc".as_ptr(),
                        166,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_30.live(), a_29);
                }
            }
        }
    }
}

pub static FrameTest_AllocateSpillSlotAlignedWithReturns_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_FrameTest_AllocateSpillSlotAlignedWithReturns_Test_test_info_() {
    *FrameTest_AllocateSpillSlotAlignedWithReturns_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_33d6);
        <basic_string<i8>>::ctor_0(t_1.p(), c"FrameTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"AllocateSpillSlotAlignedWithReturns".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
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
            GetTypeId_FrameTest(),
            SuiteApiResolver::<FrameTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/frame-unittest.cc".as_ptr(),
                144,
            ),
            SuiteApiResolver::<FrameTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/frame-unittest.cc".as_ptr(),
                144,
            ),
            unique_ptr_33d6::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<FrameTest_AllocateSpillSlotAlignedWithReturns_Test>>(
                    TestFactoryImpl::<FrameTest_AllocateSpillSlotAlignedWithReturns_Test>::internal_new_5973b(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl FrameTest_AllocateSpillSlotAlignedWithReturns_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { FrameTest::dtor(this as *mut FrameTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FrameTest_AllocateSpillSlotAndEndSpillArea_Test {
    pub base: FrameTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FrameTest_AllocateSpillSlotAndEndSpillArea_Test_vtable {
    pub destroy: unsafe fn(*mut FrameTest_AllocateSpillSlotAndEndSpillArea_Test),
    pub delete: unsafe fn(*mut FrameTest_AllocateSpillSlotAndEndSpillArea_Test),
    pub SetUp: unsafe fn(*mut FrameTest_AllocateSpillSlotAndEndSpillArea_Test),
    pub TearDown: unsafe fn(*mut FrameTest_AllocateSpillSlotAndEndSpillArea_Test),
    pub TestBody: unsafe fn(*mut FrameTest_AllocateSpillSlotAndEndSpillArea_Test),
    pub Setup:
        unsafe fn(*mut FrameTest_AllocateSpillSlotAndEndSpillArea_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static FrameTest_AllocateSpillSlotAndEndSpillArea_Test_VTABLE: rt::Const<(
    rt::VTable<FrameTest_AllocateSpillSlotAndEndSpillArea_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: FrameTest_AllocateSpillSlotAndEndSpillArea_Test_vtable {
        destroy: FrameTest_AllocateSpillSlotAndEndSpillArea_Test::dtor,
        delete: |p0| unsafe {
            FrameTest_AllocateSpillSlotAndEndSpillArea_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: FrameTest_AllocateSpillSlotAndEndSpillArea_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl FrameTest_AllocateSpillSlotAndEndSpillArea_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        FrameTest::ctor(this as *mut FrameTest);
        (*this).base.base.vptr =
            &raw const FrameTest_AllocateSpillSlotAndEndSpillArea_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        rt::local!(frame, Frame);
        Frame::ctor(frame, kFixed3, std::ptr::null_mut::<Zone>());
        // Allocate a double slot, which must add 1 padding slot.
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(
                &raw mut gtest_ar,
                c"kFixed3 + 2".as_ptr(),
                c"frame.AllocateSpillSlot(2 * kSlotSize, 2 * kSlotSize)".as_ptr(),
                &(kFixed3 + 2),
                &Frame::AllocateSpillSlot(frame, 2 * kSlotSize, 2 * kSlotSize, false),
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
                        c"../../test/unittests/compiler/frame-unittest.cc".as_ptr(),
                        173,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
            }
        }
        // Allocate an unaligned double slot. This should be at the end.
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(
                &raw mut gtest_ar,
                c"kFixed3 + 4".as_ptr(),
                c"frame.AllocateSpillSlot(2 * kSlotSize)".as_ptr(),
                &(kFixed3 + 4),
                &Frame::AllocateSpillSlot(frame, 2 * kSlotSize, 0, false),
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
                        c"../../test/unittests/compiler/frame-unittest.cc".as_ptr(),
                        176,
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
                c"kFixed3 + 5".as_ptr(),
                c"frame.GetTotalFrameSlotCount()".as_ptr(),
                &(kFixed3 + 5),
                &Frame::GetTotalFrameSlotCount(frame),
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
                        c"../../test/unittests/compiler/frame-unittest.cc".as_ptr(),
                        177,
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
                c"kFixed3".as_ptr(),
                c"frame.GetFixedSlotCount()".as_ptr(),
                kFixed3_.p(),
                &Frame::GetFixedSlotCount(frame),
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
                        c"../../test/unittests/compiler/frame-unittest.cc".as_ptr(),
                        178,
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
                c"5".as_ptr(),
                c"frame.GetSpillSlotCount()".as_ptr(),
                &5,
                &Frame::GetSpillSlotCount(frame),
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
                        c"../../test/unittests/compiler/frame-unittest.cc".as_ptr(),
                        179,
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
                c"0".as_ptr(),
                c"frame.GetReturnSlotCount()".as_ptr(),
                &0,
                &Frame::GetReturnSlotCount(frame),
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
                        c"../../test/unittests/compiler/frame-unittest.cc".as_ptr(),
                        180,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_18.live(), a_17);
                }
            }
        }
        // Allocate a single slot. This should not be the padding slot, since that
        // area has been closed by the unaligned allocation.
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(
                &raw mut gtest_ar,
                c"kFixed3 + 5".as_ptr(),
                c"frame.AllocateSpillSlot(kSlotSize, kSlotSize)".as_ptr(),
                &(kFixed3 + 5),
                &Frame::AllocateSpillSlot(frame, kSlotSize, kSlotSize, false),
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
                        c"../../test/unittests/compiler/frame-unittest.cc".as_ptr(),
                        184,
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
                c"kFixed3 + 6".as_ptr(),
                c"frame.GetTotalFrameSlotCount()".as_ptr(),
                &(kFixed3 + 6),
                &Frame::GetTotalFrameSlotCount(frame),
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
                        c"../../test/unittests/compiler/frame-unittest.cc".as_ptr(),
                        185,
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
                c"kFixed3".as_ptr(),
                c"frame.GetFixedSlotCount()".as_ptr(),
                kFixed3_.p(),
                &Frame::GetFixedSlotCount(frame),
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
                        c"../../test/unittests/compiler/frame-unittest.cc".as_ptr(),
                        186,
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
                c"6".as_ptr(),
                c"frame.GetSpillSlotCount()".as_ptr(),
                &6,
                &Frame::GetSpillSlotCount(frame),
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
                        c"../../test/unittests/compiler/frame-unittest.cc".as_ptr(),
                        187,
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
                c"0".as_ptr(),
                c"frame.GetReturnSlotCount()".as_ptr(),
                &0,
                &Frame::GetReturnSlotCount(frame),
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
                        c"../../test/unittests/compiler/frame-unittest.cc".as_ptr(),
                        188,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_33.live(), a_32);
                }
            }
        }
    }
}

pub static FrameTest_AllocateSpillSlotAndEndSpillArea_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_FrameTest_AllocateSpillSlotAndEndSpillArea_Test_test_info_() {
    *FrameTest_AllocateSpillSlotAndEndSpillArea_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_da00);
        <basic_string<i8>>::ctor_0(t_1.p(), c"FrameTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"AllocateSpillSlotAndEndSpillArea".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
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
            GetTypeId_FrameTest(),
            SuiteApiResolver::<FrameTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/frame-unittest.cc".as_ptr(),
                169,
            ),
            SuiteApiResolver::<FrameTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/frame-unittest.cc".as_ptr(),
                169,
            ),
            unique_ptr_da00::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<FrameTest_AllocateSpillSlotAndEndSpillArea_Test>>(
                    TestFactoryImpl::<FrameTest_AllocateSpillSlotAndEndSpillArea_Test>::internal_new_63ee5(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl FrameTest_AllocateSpillSlotAndEndSpillArea_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { FrameTest::dtor(this as *mut FrameTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FrameTest_AllocateSpillSlotOverAligned_Test {
    pub base: FrameTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FrameTest_AllocateSpillSlotOverAligned_Test_vtable {
    pub destroy: unsafe fn(*mut FrameTest_AllocateSpillSlotOverAligned_Test),
    pub delete: unsafe fn(*mut FrameTest_AllocateSpillSlotOverAligned_Test),
    pub SetUp: unsafe fn(*mut FrameTest_AllocateSpillSlotOverAligned_Test),
    pub TearDown: unsafe fn(*mut FrameTest_AllocateSpillSlotOverAligned_Test),
    pub TestBody: unsafe fn(*mut FrameTest_AllocateSpillSlotOverAligned_Test),
    pub Setup: unsafe fn(*mut FrameTest_AllocateSpillSlotOverAligned_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static FrameTest_AllocateSpillSlotOverAligned_Test_VTABLE: rt::Const<(
    rt::VTable<FrameTest_AllocateSpillSlotOverAligned_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: FrameTest_AllocateSpillSlotOverAligned_Test_vtable {
        destroy: FrameTest_AllocateSpillSlotOverAligned_Test::dtor,
        delete: |p0| unsafe {
            FrameTest_AllocateSpillSlotOverAligned_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: FrameTest_AllocateSpillSlotOverAligned_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl FrameTest_AllocateSpillSlotOverAligned_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        FrameTest::ctor(this as *mut FrameTest);
        (*this).base.base.vptr =
            &raw const FrameTest_AllocateSpillSlotOverAligned_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        rt::local!(frame, Frame);
        Frame::ctor(frame, kFixed1, std::ptr::null_mut::<Zone>());
        // Allocate a 4-aligned double slot, which must add 3 padding slots. This
        // also terminates the slot area. Returns the starting slot in this case.
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(
                &raw mut gtest_ar,
                c"kFixed1 + 4".as_ptr(),
                c"frame.AllocateSpillSlot(2 * kSlotSize, 4 * kSlotSize)".as_ptr(),
                &(kFixed1 + 4),
                &Frame::AllocateSpillSlot(frame, 2 * kSlotSize, 4 * kSlotSize, false),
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
                        c"../../test/unittests/compiler/frame-unittest.cc".as_ptr(),
                        196,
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
                c"kFixed1 + 5".as_ptr(),
                c"frame.GetTotalFrameSlotCount()".as_ptr(),
                &(kFixed1 + 5),
                &Frame::GetTotalFrameSlotCount(frame),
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
                        c"../../test/unittests/compiler/frame-unittest.cc".as_ptr(),
                        197,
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
                c"kFixed1".as_ptr(),
                c"frame.GetFixedSlotCount()".as_ptr(),
                kFixed1_.p(),
                &Frame::GetFixedSlotCount(frame),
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
                        c"../../test/unittests/compiler/frame-unittest.cc".as_ptr(),
                        198,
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
                c"5".as_ptr(),
                c"frame.GetSpillSlotCount()".as_ptr(),
                &5,
                &Frame::GetSpillSlotCount(frame),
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
                        c"../../test/unittests/compiler/frame-unittest.cc".as_ptr(),
                        199,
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
                c"0".as_ptr(),
                c"frame.GetReturnSlotCount()".as_ptr(),
                &0,
                &Frame::GetReturnSlotCount(frame),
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
                        c"../../test/unittests/compiler/frame-unittest.cc".as_ptr(),
                        200,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_15.live(), a_14);
                }
            }
        }
        // Allocate a single slot. This should not use any padding slot.
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(
                &raw mut gtest_ar,
                c"kFixed1 + 5".as_ptr(),
                c"frame.AllocateSpillSlot(kSlotSize, kSlotSize)".as_ptr(),
                &(kFixed1 + 5),
                &Frame::AllocateSpillSlot(frame, kSlotSize, kSlotSize, false),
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
                        c"../../test/unittests/compiler/frame-unittest.cc".as_ptr(),
                        203,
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
                c"kFixed1 + 6".as_ptr(),
                c"frame.GetTotalFrameSlotCount()".as_ptr(),
                &(kFixed1 + 6),
                &Frame::GetTotalFrameSlotCount(frame),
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
                        c"../../test/unittests/compiler/frame-unittest.cc".as_ptr(),
                        204,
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
                c"kFixed1".as_ptr(),
                c"frame.GetFixedSlotCount()".as_ptr(),
                kFixed1_.p(),
                &Frame::GetFixedSlotCount(frame),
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
                        c"../../test/unittests/compiler/frame-unittest.cc".as_ptr(),
                        205,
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
                c"6".as_ptr(),
                c"frame.GetSpillSlotCount()".as_ptr(),
                &6,
                &Frame::GetSpillSlotCount(frame),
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
                        c"../../test/unittests/compiler/frame-unittest.cc".as_ptr(),
                        206,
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
                c"0".as_ptr(),
                c"frame.GetReturnSlotCount()".as_ptr(),
                &0,
                &Frame::GetReturnSlotCount(frame),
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
                        c"../../test/unittests/compiler/frame-unittest.cc".as_ptr(),
                        207,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_30.live(), a_29);
                }
            }
        }
    }
}

pub static FrameTest_AllocateSpillSlotOverAligned_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_FrameTest_AllocateSpillSlotOverAligned_Test_test_info_() {
    *FrameTest_AllocateSpillSlotOverAligned_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_e52d);
        <basic_string<i8>>::ctor_0(t_1.p(), c"FrameTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"AllocateSpillSlotOverAligned".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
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
            GetTypeId_FrameTest(),
            SuiteApiResolver::<FrameTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/frame-unittest.cc".as_ptr(),
                191,
            ),
            SuiteApiResolver::<FrameTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/frame-unittest.cc".as_ptr(),
                191,
            ),
            unique_ptr_e52d::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<FrameTest_AllocateSpillSlotOverAligned_Test>>(
                    TestFactoryImpl::<FrameTest_AllocateSpillSlotOverAligned_Test>::internal_new_a3e69(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl FrameTest_AllocateSpillSlotOverAligned_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { FrameTest::dtor(this as *mut FrameTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FrameTest_AllocateSpillSlotUnderAligned_Test {
    pub base: FrameTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FrameTest_AllocateSpillSlotUnderAligned_Test_vtable {
    pub destroy: unsafe fn(*mut FrameTest_AllocateSpillSlotUnderAligned_Test),
    pub delete: unsafe fn(*mut FrameTest_AllocateSpillSlotUnderAligned_Test),
    pub SetUp: unsafe fn(*mut FrameTest_AllocateSpillSlotUnderAligned_Test),
    pub TearDown: unsafe fn(*mut FrameTest_AllocateSpillSlotUnderAligned_Test),
    pub TestBody: unsafe fn(*mut FrameTest_AllocateSpillSlotUnderAligned_Test),
    pub Setup: unsafe fn(*mut FrameTest_AllocateSpillSlotUnderAligned_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static FrameTest_AllocateSpillSlotUnderAligned_Test_VTABLE: rt::Const<(
    rt::VTable<FrameTest_AllocateSpillSlotUnderAligned_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: FrameTest_AllocateSpillSlotUnderAligned_Test_vtable {
        destroy: FrameTest_AllocateSpillSlotUnderAligned_Test::dtor,
        delete: |p0| unsafe {
            FrameTest_AllocateSpillSlotUnderAligned_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: FrameTest_AllocateSpillSlotUnderAligned_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl FrameTest_AllocateSpillSlotUnderAligned_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        FrameTest::ctor(this as *mut FrameTest);
        (*this).base.base.vptr =
            &raw const FrameTest_AllocateSpillSlotUnderAligned_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        rt::local!(frame, Frame);
        Frame::ctor(frame, kFixed1, std::ptr::null_mut::<Zone>());
        // Allocate a 1-aligned double slot. This also terminates the slot area.
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(
                &raw mut gtest_ar,
                c"kFixed1 + 1".as_ptr(),
                c"frame.AllocateSpillSlot(2 * kSlotSize, kSlotSize)".as_ptr(),
                &(kFixed1 + 1),
                &Frame::AllocateSpillSlot(frame, 2 * kSlotSize, kSlotSize, false),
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
                        c"../../test/unittests/compiler/frame-unittest.cc".as_ptr(),
                        214,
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
                c"kFixed1 + 2".as_ptr(),
                c"frame.GetTotalFrameSlotCount()".as_ptr(),
                &(kFixed1 + 2),
                &Frame::GetTotalFrameSlotCount(frame),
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
                        c"../../test/unittests/compiler/frame-unittest.cc".as_ptr(),
                        215,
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
                c"kFixed1".as_ptr(),
                c"frame.GetFixedSlotCount()".as_ptr(),
                kFixed1_.p(),
                &Frame::GetFixedSlotCount(frame),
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
                        c"../../test/unittests/compiler/frame-unittest.cc".as_ptr(),
                        216,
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
                c"2".as_ptr(),
                c"frame.GetSpillSlotCount()".as_ptr(),
                &2,
                &Frame::GetSpillSlotCount(frame),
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
                        c"../../test/unittests/compiler/frame-unittest.cc".as_ptr(),
                        217,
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
                c"0".as_ptr(),
                c"frame.GetReturnSlotCount()".as_ptr(),
                &0,
                &Frame::GetReturnSlotCount(frame),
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
                        c"../../test/unittests/compiler/frame-unittest.cc".as_ptr(),
                        218,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_15.live(), a_14);
                }
            }
        }
    }
}

pub static FrameTest_AllocateSpillSlotUnderAligned_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_FrameTest_AllocateSpillSlotUnderAligned_Test_test_info_() {
    *FrameTest_AllocateSpillSlotUnderAligned_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_26b3);
        <basic_string<i8>>::ctor_0(t_1.p(), c"FrameTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"AllocateSpillSlotUnderAligned".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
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
            GetTypeId_FrameTest(),
            SuiteApiResolver::<FrameTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/frame-unittest.cc".as_ptr(),
                210,
            ),
            SuiteApiResolver::<FrameTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/frame-unittest.cc".as_ptr(),
                210,
            ),
            unique_ptr_26b3::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<FrameTest_AllocateSpillSlotUnderAligned_Test>>(
                    TestFactoryImpl::<FrameTest_AllocateSpillSlotUnderAligned_Test>::internal_new_902c6(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl FrameTest_AllocateSpillSlotUnderAligned_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { FrameTest::dtor(this as *mut FrameTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FrameTest_AlignFrame_Test {
    pub base: FrameTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FrameTest_AlignFrame_Test_vtable {
    pub destroy: unsafe fn(*mut FrameTest_AlignFrame_Test),
    pub delete: unsafe fn(*mut FrameTest_AlignFrame_Test),
    pub SetUp: unsafe fn(*mut FrameTest_AlignFrame_Test),
    pub TearDown: unsafe fn(*mut FrameTest_AlignFrame_Test),
    pub TestBody: unsafe fn(*mut FrameTest_AlignFrame_Test),
    pub Setup: unsafe fn(*mut FrameTest_AlignFrame_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static FrameTest_AlignFrame_Test_VTABLE: rt::Const<(rt::VTable<FrameTest_AlignFrame_Test_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: FrameTest_AlignFrame_Test_vtable {
            destroy: FrameTest_AlignFrame_Test::dtor,
            delete: |p0| unsafe {
                FrameTest_AlignFrame_Test::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
            TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
            TestBody: FrameTest_AlignFrame_Test::TestBody,
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        },
    },));

impl FrameTest_AlignFrame_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        FrameTest::ctor(this as *mut FrameTest);
        (*this).base.base.vptr = &raw const FrameTest_AlignFrame_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        rt::local!(frame, Frame);
        Frame::ctor(frame, kFixed3, std::ptr::null_mut::<Zone>());
        let kReturn3: i32 = 3;
        Frame::EnsureReturnSlots(frame, kReturn3);
        // Allocate two single slots, which leaves spill slots not 2-aligned.
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(
                &raw mut gtest_ar,
                c"kFixed3".as_ptr(),
                c"frame.AllocateSpillSlot(kSlotSize, kSlotSize)".as_ptr(),
                kFixed3_.p(),
                &Frame::AllocateSpillSlot(frame, kSlotSize, kSlotSize, false),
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
                        c"../../test/unittests/compiler/frame-unittest.cc".as_ptr(),
                        228,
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
                c"kFixed3 + 1".as_ptr(),
                c"frame.AllocateSpillSlot(kSlotSize, kSlotSize)".as_ptr(),
                &(kFixed3 + 1),
                &Frame::AllocateSpillSlot(frame, kSlotSize, kSlotSize, false),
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
                        c"../../test/unittests/compiler/frame-unittest.cc".as_ptr(),
                        229,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_6.live(), a_5);
                }
            }
        }
        // Align to 2 slots. This should pad the spill and return slot areas.
        Frame::AlignFrame(frame, 2 * kSlotSize);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(
                &raw mut gtest_ar,
                c"kFixed3 + 3 + kReturn3 + 1".as_ptr(),
                c"frame.GetTotalFrameSlotCount()".as_ptr(),
                &(kFixed3 + 3 + 4),
                &Frame::GetTotalFrameSlotCount(frame),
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
                        c"../../test/unittests/compiler/frame-unittest.cc".as_ptr(),
                        234,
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
                c"kFixed3".as_ptr(),
                c"frame.GetFixedSlotCount()".as_ptr(),
                kFixed3_.p(),
                &Frame::GetFixedSlotCount(frame),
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
                        c"../../test/unittests/compiler/frame-unittest.cc".as_ptr(),
                        235,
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
                c"3".as_ptr(),
                c"frame.GetSpillSlotCount()".as_ptr(),
                &3,
                &Frame::GetSpillSlotCount(frame),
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
                        c"../../test/unittests/compiler/frame-unittest.cc".as_ptr(),
                        236,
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
                c"kReturn3 + 1".as_ptr(),
                c"frame.GetReturnSlotCount()".as_ptr(),
                &kReturn3.wrapping_add(1),
                &Frame::GetReturnSlotCount(frame),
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
                        c"../../test/unittests/compiler/frame-unittest.cc".as_ptr(),
                        237,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_18.live(), a_17);
                }
            }
        }
    }
}

pub static FrameTest_AlignFrame_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_FrameTest_AlignFrame_Test_test_info_() {
    *FrameTest_AlignFrame_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_5d2c);
        <basic_string<i8>>::ctor_0(t_1.p(), c"FrameTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"AlignFrame".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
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
            GetTypeId_FrameTest(),
            SuiteApiResolver::<FrameTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/frame-unittest.cc".as_ptr(),
                221,
            ),
            SuiteApiResolver::<FrameTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/frame-unittest.cc".as_ptr(),
                221,
            ),
            unique_ptr_5d2c::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<FrameTest_AlignFrame_Test>>(TestFactoryImpl::<
                    FrameTest_AlignFrame_Test,
                >::internal_new_fd0c0(
                ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl FrameTest_AlignFrame_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { FrameTest::dtor(this as *mut FrameTest); }
}
