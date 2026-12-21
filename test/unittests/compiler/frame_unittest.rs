// Copyright 2021 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/compiler/frame-unittest.cc

use std::ptr;
use crate::lib::memory::{
    UniquePtrFrameTestAlignFrameTest, UniquePtrFrameTestAlignSavedCalleeRegisterSlotsTest,
    UniquePtrFrameTestAllocateSavedCalleeRegisterSlotsTest, UniquePtrFrameTestAllocateSpillSlotAlignedTest,
    UniquePtrFrameTestAllocateSpillSlotAlignedWithReturnsTest, UniquePtrFrameTestAllocateSpillSlotAndEndSpillAreaTest,
    UniquePtrFrameTestAllocateSpillSlotOverAlignedTest, UniquePtrFrameTestAllocateSpillSlotUnderAlignedTest,
    UniquePtrFrameTestConstructorTest, UniquePtrFrameTestEnsureReturnSlotsTest,
    UniquePtrFrameTestReserveSpillSlotsTest, allocator, make_unique,
};
use crate::lib::string::string;
use crate::src::codegen::aligned_slot_allocator::AlignedSlotAllocator;
use crate::src::compiler::frame::Frame;
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::get_type_id_frame_test;
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    Test, TestInfo, TestSetupShouldBeSpelledSetUp, expect_eq, expect_eq_2,
};
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, SuiteApiResolver, TestFactoryImpl,
};
use crate::third_party::googletest::src::googletest::src::gtest::make_and_register_test_info;
use rt::{Place as _, Ptr, Text as _};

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

rt::derives!(FrameTest, base: Test);

impl FrameTest {
    #[inline]
    pub unsafe fn construct(&self) {
        Test::construct(self);
        self.m().vptr = Ptr::new(rt::table!(FRAME_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { Test::destroy(self); }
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
    type_info: ptr::null(),
    slots: FrameTestVtable {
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
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FrameTestConstructorTest {
    pub base: FrameTest,
}

rt::derives!(FrameTestConstructorTest, base: FrameTest);

impl FrameTestConstructorTest {
    pub unsafe fn test_body(&self) {
        rt::local!(frame = Frame::construct(FIXED3, Ptr::null()));
        expect_eq!(
            FIXED3_STATIC.p(),
            Ptr::to(&mut frame.get_total_frame_slot_count()),
            i32,
            i32,
            c"kFixed3",
            c"frame.GetTotalFrameSlotCount()",
            c"../../test/unittests/compiler/frame-unittest.cc",
            29
        );
        expect_eq!(
            FIXED3_STATIC.p(),
            Ptr::to(&mut frame.get_fixed_slot_count()),
            i32,
            i32,
            c"kFixed3",
            c"frame.GetFixedSlotCount()",
            c"../../test/unittests/compiler/frame-unittest.cc",
            30
        );
        expect_eq!(
            Ptr::to(&mut 0),
            Ptr::to(&mut frame.get_spill_slot_count()),
            i32,
            i32,
            c"0",
            c"frame.GetSpillSlotCount()",
            c"../../test/unittests/compiler/frame-unittest.cc",
            31
        );
        expect_eq_2!(
            Ptr::to(&mut 0),
            Ptr::to(&mut frame.get_return_slot_count()),
            i32,
            i32,
            c"0",
            c"frame.GetReturnSlotCount()",
            c"../../test/unittests/compiler/frame-unittest.cc",
            32
        );
    }
}

pub static TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_test_info() {
    *TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"FrameTest".p(), rt::zeroed!(allocator<i8>))).0),
            c"Constructor".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/compiler/frame-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    27,
                ))
                .0,
            ),
            get_type_id_frame_test(),
            SuiteApiResolver::<FrameTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/frame-unittest.cc".p(),
                27,
            ),
            SuiteApiResolver::<FrameTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/frame-unittest.cc".p(),
                27,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrFrameTestConstructorTest>(TestFactoryImpl::<
                    FrameTestConstructorTest,
                >::new_frame_test_constructor_test(
                )))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

impl FrameTestConstructorTest {
    #[inline]
    pub unsafe fn construct(&self) {
        FrameTest::construct(self);
        self.m().vptr = Ptr::new(rt::table!(FRAME_TEST_CONSTRUCTOR_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { FrameTest::destroy(self); }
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
        type_info: ptr::null(),
        slots: FrameTestConstructorTestVtable {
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
pub struct FrameTestReserveSpillSlotsTest {
    pub base: FrameTest,
}

rt::derives!(FrameTestReserveSpillSlotsTest, base: FrameTest);

impl FrameTestReserveSpillSlotsTest {
    pub unsafe fn test_body(&self) {
        rt::local!(frame = Frame::construct(FIXED3, Ptr::null()));
        let reserve2: i32 = 2;
        frame.reserve_spill_slots(reserve2 as usize);
        expect_eq!(
            Ptr::to(&mut (FIXED3 + 2)),
            Ptr::to(&mut frame.get_total_frame_slot_count()),
            i32,
            i32,
            c"kFixed3 + kReserve2",
            c"frame.GetTotalFrameSlotCount()",
            c"../../test/unittests/compiler/frame-unittest.cc",
            40
        );
        expect_eq!(
            FIXED3_STATIC.p(),
            Ptr::to(&mut frame.get_fixed_slot_count()),
            i32,
            i32,
            c"kFixed3",
            c"frame.GetFixedSlotCount()",
            c"../../test/unittests/compiler/frame-unittest.cc",
            41
        );
        expect_eq!(
            reserve2.p(),
            Ptr::to(&mut frame.get_spill_slot_count()),
            i32,
            i32,
            c"kReserve2",
            c"frame.GetSpillSlotCount()",
            c"../../test/unittests/compiler/frame-unittest.cc",
            42
        );
        expect_eq_2!(
            Ptr::to(&mut 0),
            Ptr::to(&mut frame.get_return_slot_count()),
            i32,
            i32,
            c"0",
            c"frame.GetReturnSlotCount()",
            c"../../test/unittests/compiler/frame-unittest.cc",
            43
        );
    }
}

pub static FRAME_TEST_RESERVE_SPILL_SLOTS_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_frame_test_reserve_spill_slots_test_test_info() {
    *FRAME_TEST_RESERVE_SPILL_SLOTS_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"FrameTest".p(), rt::zeroed!(allocator<i8>))).0),
            c"ReserveSpillSlots".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/compiler/frame-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    35,
                ))
                .0,
            ),
            get_type_id_frame_test(),
            SuiteApiResolver::<FrameTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/frame-unittest.cc".p(),
                35,
            ),
            SuiteApiResolver::<FrameTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/frame-unittest.cc".p(),
                35,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrFrameTestReserveSpillSlotsTest>(
                    TestFactoryImpl::<FrameTestReserveSpillSlotsTest>::new_frame_test_reserve_spill_slots_test(),
                ))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

impl FrameTestReserveSpillSlotsTest {
    #[inline]
    pub unsafe fn construct(&self) {
        FrameTest::construct(self);
        self.m().vptr = Ptr::new(rt::table!(FRAME_TEST_RESERVE_SPILL_SLOTS_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { FrameTest::destroy(self); }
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
        type_info: ptr::null(),
        slots: FrameTestReserveSpillSlotsTestVtable {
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
pub struct FrameTestEnsureReturnSlotsTest {
    pub base: FrameTest,
}

rt::derives!(FrameTestEnsureReturnSlotsTest, base: FrameTest);

impl FrameTestEnsureReturnSlotsTest {
    pub unsafe fn test_body(&self) {
        rt::local!(frame = Frame::construct(FIXED3, Ptr::null()));
        let return3: i32 = 3;
        let return5: i32 = 5;
        let return2: i32 = 2;
        frame.ensure_return_slots(return3);
        expect_eq!(
            Ptr::to(&mut (FIXED3 + 3)),
            Ptr::to(&mut frame.get_total_frame_slot_count()),
            i32,
            i32,
            c"kFixed3 + kReturn3",
            c"frame.GetTotalFrameSlotCount()",
            c"../../test/unittests/compiler/frame-unittest.cc",
            53
        );
        expect_eq!(
            FIXED3_STATIC.p(),
            Ptr::to(&mut frame.get_fixed_slot_count()),
            i32,
            i32,
            c"kFixed3",
            c"frame.GetFixedSlotCount()",
            c"../../test/unittests/compiler/frame-unittest.cc",
            54
        );
        expect_eq!(
            Ptr::to(&mut 0),
            Ptr::to(&mut frame.get_spill_slot_count()),
            i32,
            i32,
            c"0",
            c"frame.GetSpillSlotCount()",
            c"../../test/unittests/compiler/frame-unittest.cc",
            55
        );
        expect_eq!(
            return3.p(),
            Ptr::to(&mut frame.get_return_slot_count()),
            i32,
            i32,
            c"kReturn3",
            c"frame.GetReturnSlotCount()",
            c"../../test/unittests/compiler/frame-unittest.cc",
            56
        );
        // Returns should grow by 2 slots.
        frame.ensure_return_slots(return5);
        expect_eq!(
            Ptr::to(&mut (FIXED3 + 5)),
            Ptr::to(&mut frame.get_total_frame_slot_count()),
            i32,
            i32,
            c"kFixed3 + kReturn5",
            c"frame.GetTotalFrameSlotCount()",
            c"../../test/unittests/compiler/frame-unittest.cc",
            60
        );
        expect_eq!(
            FIXED3_STATIC.p(),
            Ptr::to(&mut frame.get_fixed_slot_count()),
            i32,
            i32,
            c"kFixed3",
            c"frame.GetFixedSlotCount()",
            c"../../test/unittests/compiler/frame-unittest.cc",
            61
        );
        expect_eq!(
            Ptr::to(&mut 0),
            Ptr::to(&mut frame.get_spill_slot_count()),
            i32,
            i32,
            c"0",
            c"frame.GetSpillSlotCount()",
            c"../../test/unittests/compiler/frame-unittest.cc",
            62
        );
        expect_eq!(
            return5.p(),
            Ptr::to(&mut frame.get_return_slot_count()),
            i32,
            i32,
            c"kReturn5",
            c"frame.GetReturnSlotCount()",
            c"../../test/unittests/compiler/frame-unittest.cc",
            63
        );
        // Returns shouldn't grow.
        frame.ensure_return_slots(return2);
        expect_eq!(
            Ptr::to(&mut (FIXED3 + 5)),
            Ptr::to(&mut frame.get_total_frame_slot_count()),
            i32,
            i32,
            c"kFixed3 + kReturn5",
            c"frame.GetTotalFrameSlotCount()",
            c"../../test/unittests/compiler/frame-unittest.cc",
            67
        );
        expect_eq!(
            FIXED3_STATIC.p(),
            Ptr::to(&mut frame.get_fixed_slot_count()),
            i32,
            i32,
            c"kFixed3",
            c"frame.GetFixedSlotCount()",
            c"../../test/unittests/compiler/frame-unittest.cc",
            68
        );
        expect_eq!(
            Ptr::to(&mut 0),
            Ptr::to(&mut frame.get_spill_slot_count()),
            i32,
            i32,
            c"0",
            c"frame.GetSpillSlotCount()",
            c"../../test/unittests/compiler/frame-unittest.cc",
            69
        );
        expect_eq_2!(
            return5.p(),
            Ptr::to(&mut frame.get_return_slot_count()),
            i32,
            i32,
            c"kReturn5",
            c"frame.GetReturnSlotCount()",
            c"../../test/unittests/compiler/frame-unittest.cc",
            70
        );
    }
}

pub static FRAME_TEST_ENSURE_RETURN_SLOTS_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_frame_test_ensure_return_slots_test_test_info() {
    *FRAME_TEST_ENSURE_RETURN_SLOTS_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"FrameTest".p(), rt::zeroed!(allocator<i8>))).0),
            c"EnsureReturnSlots".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/compiler/frame-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    46,
                ))
                .0,
            ),
            get_type_id_frame_test(),
            SuiteApiResolver::<FrameTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/frame-unittest.cc".p(),
                46,
            ),
            SuiteApiResolver::<FrameTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/frame-unittest.cc".p(),
                46,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrFrameTestEnsureReturnSlotsTest>(
                    TestFactoryImpl::<FrameTestEnsureReturnSlotsTest>::new_frame_test_ensure_return_slots_test(),
                ))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

impl FrameTestEnsureReturnSlotsTest {
    #[inline]
    pub unsafe fn construct(&self) {
        FrameTest::construct(self);
        self.m().vptr = Ptr::new(rt::table!(FRAME_TEST_ENSURE_RETURN_SLOTS_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { FrameTest::destroy(self); }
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
        type_info: ptr::null(),
        slots: FrameTestEnsureReturnSlotsTestVtable {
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
pub struct FrameTestAllocateSavedCalleeRegisterSlotsTest {
    pub base: FrameTest,
}

rt::derives!(FrameTestAllocateSavedCalleeRegisterSlotsTest, base: FrameTest);

impl FrameTestAllocateSavedCalleeRegisterSlotsTest {
    pub unsafe fn test_body(&self) {
        rt::local!(frame = Frame::construct(FIXED3, Ptr::null()));
        let first_slots: i32 = 2;
        let second_slots: i32 = 3;
        frame.allocate_saved_callee_register_slots(first_slots);
        expect_eq!(
            Ptr::to(&mut (FIXED3 + 2)),
            Ptr::to(&mut frame.get_total_frame_slot_count()),
            i32,
            i32,
            c"kFixed3 + kFirstSlots",
            c"frame.GetTotalFrameSlotCount()",
            c"../../test/unittests/compiler/frame-unittest.cc",
            79
        );
        expect_eq!(
            FIXED3_STATIC.p(),
            Ptr::to(&mut frame.get_fixed_slot_count()),
            i32,
            i32,
            c"kFixed3",
            c"frame.GetFixedSlotCount()",
            c"../../test/unittests/compiler/frame-unittest.cc",
            80
        );
        expect_eq!(
            Ptr::to(&mut 0),
            Ptr::to(&mut frame.get_spill_slot_count()),
            i32,
            i32,
            c"0",
            c"frame.GetSpillSlotCount()",
            c"../../test/unittests/compiler/frame-unittest.cc",
            81
        );
        expect_eq!(
            Ptr::to(&mut 0),
            Ptr::to(&mut frame.get_return_slot_count()),
            i32,
            i32,
            c"0",
            c"frame.GetReturnSlotCount()",
            c"../../test/unittests/compiler/frame-unittest.cc",
            82
        );
        frame.allocate_saved_callee_register_slots(second_slots);
        expect_eq!(
            Ptr::to(&mut (FIXED3 + 2 + 3)),
            Ptr::to(&mut frame.get_total_frame_slot_count()),
            i32,
            i32,
            c"kFixed3 + kFirstSlots + kSecondSlots",
            c"frame.GetTotalFrameSlotCount()",
            c"../../test/unittests/compiler/frame-unittest.cc",
            86
        );
        expect_eq!(
            FIXED3_STATIC.p(),
            Ptr::to(&mut frame.get_fixed_slot_count()),
            i32,
            i32,
            c"kFixed3",
            c"frame.GetFixedSlotCount()",
            c"../../test/unittests/compiler/frame-unittest.cc",
            87
        );
        expect_eq!(
            Ptr::to(&mut 0),
            Ptr::to(&mut frame.get_spill_slot_count()),
            i32,
            i32,
            c"0",
            c"frame.GetSpillSlotCount()",
            c"../../test/unittests/compiler/frame-unittest.cc",
            88
        );
        expect_eq_2!(
            Ptr::to(&mut 0),
            Ptr::to(&mut frame.get_return_slot_count()),
            i32,
            i32,
            c"0",
            c"frame.GetReturnSlotCount()",
            c"../../test/unittests/compiler/frame-unittest.cc",
            89
        );
    }
}

pub static FRAME_TEST_ALLOCATE_SAVED_CALLEE_REGISTER_SLOTS_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_frame_test_allocate_saved_callee_register_slots_test_test_info() {
    *FRAME_TEST_ALLOCATE_SAVED_CALLEE_REGISTER_SLOTS_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"FrameTest".p(), rt::zeroed!(allocator<i8>))).0), c"AllocateSavedCalleeRegisterSlots".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/frame-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 73)).0), get_type_id_frame_test(), SuiteApiResolver::<FrameTest>::get_set_up_case_or_suite(c"../../test/unittests/compiler/frame-unittest.cc".p(), 73), SuiteApiResolver::<FrameTest>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/frame-unittest.cc".p(), 73), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrFrameTestAllocateSavedCalleeRegisterSlotsTest>(TestFactoryImpl::<FrameTestAllocateSavedCalleeRegisterSlotsTest>::new_frame_test_allocate_saved_callee_register_slots_test())).0).release().cast())
    };
}

impl FrameTestAllocateSavedCalleeRegisterSlotsTest {
    #[inline]
    pub unsafe fn construct(&self) {
        FrameTest::construct(self);
        self.m().vptr = Ptr::new(rt::table!(FRAME_TEST_ALLOCATE_SAVED_CALLEE_REGISTER_SLOTS_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { FrameTest::destroy(self); }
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
    type_info: ptr::null(),
    slots: FrameTestAllocateSavedCalleeRegisterSlotsTestVtable {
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
pub struct FrameTestAlignSavedCalleeRegisterSlotsTest {
    pub base: FrameTest,
}

rt::derives!(FrameTestAlignSavedCalleeRegisterSlotsTest, base: FrameTest);

impl FrameTestAlignSavedCalleeRegisterSlotsTest {
    pub unsafe fn test_body(&self) {
        rt::local!(frame = Frame::construct(FIXED3, Ptr::null()));
        let slots: i32 = 2; // An even number leaves the slots misaligned.
        frame.allocate_saved_callee_register_slots(slots);
        // Align, which should add 1 padding slot.
        frame.align_saved_callee_register_slots(2 * SLOT_SIZE);
        expect_eq!(
            Ptr::to(&mut (FIXED3 + 3)),
            Ptr::to(&mut frame.get_total_frame_slot_count()),
            i32,
            i32,
            c"kFixed3 + kSlots + 1",
            c"frame.GetTotalFrameSlotCount()",
            c"../../test/unittests/compiler/frame-unittest.cc",
            100
        );
        expect_eq!(
            FIXED3_STATIC.p(),
            Ptr::to(&mut frame.get_fixed_slot_count()),
            i32,
            i32,
            c"kFixed3",
            c"frame.GetFixedSlotCount()",
            c"../../test/unittests/compiler/frame-unittest.cc",
            101
        );
        expect_eq!(
            Ptr::to(&mut 1),
            Ptr::to(&mut frame.get_spill_slot_count()),
            i32,
            i32,
            c"1",
            c"frame.GetSpillSlotCount()",
            c"../../test/unittests/compiler/frame-unittest.cc",
            102
        );
        expect_eq!(
            Ptr::to(&mut 0),
            Ptr::to(&mut frame.get_return_slot_count()),
            i32,
            i32,
            c"0",
            c"frame.GetReturnSlotCount()",
            c"../../test/unittests/compiler/frame-unittest.cc",
            103
        );
        // Align again, which should not add a padding slot.
        frame.align_saved_callee_register_slots(2 * SLOT_SIZE);
        expect_eq!(
            Ptr::to(&mut (FIXED3 + 3)),
            Ptr::to(&mut frame.get_total_frame_slot_count()),
            i32,
            i32,
            c"kFixed3 + kSlots + 1",
            c"frame.GetTotalFrameSlotCount()",
            c"../../test/unittests/compiler/frame-unittest.cc",
            107
        );
        expect_eq!(
            FIXED3_STATIC.p(),
            Ptr::to(&mut frame.get_fixed_slot_count()),
            i32,
            i32,
            c"kFixed3",
            c"frame.GetFixedSlotCount()",
            c"../../test/unittests/compiler/frame-unittest.cc",
            108
        );
        expect_eq!(
            Ptr::to(&mut 1),
            Ptr::to(&mut frame.get_spill_slot_count()),
            i32,
            i32,
            c"1",
            c"frame.GetSpillSlotCount()",
            c"../../test/unittests/compiler/frame-unittest.cc",
            109
        );
        expect_eq_2!(
            Ptr::to(&mut 0),
            Ptr::to(&mut frame.get_return_slot_count()),
            i32,
            i32,
            c"0",
            c"frame.GetReturnSlotCount()",
            c"../../test/unittests/compiler/frame-unittest.cc",
            110
        );
    }
}

pub static FRAME_TEST_ALIGN_SAVED_CALLEE_REGISTER_SLOTS_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_frame_test_align_saved_callee_register_slots_test_test_info() {
    *FRAME_TEST_ALIGN_SAVED_CALLEE_REGISTER_SLOTS_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"FrameTest".p(), rt::zeroed!(allocator<i8>))).0), c"AlignSavedCalleeRegisterSlots".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/frame-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 92)).0), get_type_id_frame_test(), SuiteApiResolver::<FrameTest>::get_set_up_case_or_suite(c"../../test/unittests/compiler/frame-unittest.cc".p(), 92), SuiteApiResolver::<FrameTest>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/frame-unittest.cc".p(), 92), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrFrameTestAlignSavedCalleeRegisterSlotsTest>(TestFactoryImpl::<FrameTestAlignSavedCalleeRegisterSlotsTest>::new_frame_test_align_saved_callee_register_slots_test())).0).release().cast())
    };
}

impl FrameTestAlignSavedCalleeRegisterSlotsTest {
    #[inline]
    pub unsafe fn construct(&self) {
        FrameTest::construct(self);
        self.m().vptr = Ptr::new(rt::table!(FRAME_TEST_ALIGN_SAVED_CALLEE_REGISTER_SLOTS_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { FrameTest::destroy(self); }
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
    type_info: ptr::null(),
    slots: FrameTestAlignSavedCalleeRegisterSlotsTestVtable {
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
pub struct FrameTestAllocateSpillSlotAlignedTest {
    pub base: FrameTest,
}

rt::derives!(FrameTestAllocateSpillSlotAlignedTest, base: FrameTest);

impl FrameTestAllocateSpillSlotAlignedTest {
    pub unsafe fn test_body(&self) {
        rt::local!(frame = Frame::construct(FIXED1, Ptr::null()));
        // Allocate a quad slot, which must add 3 padding slots. Frame returns the
        // last index of the 4 slot allocation.
        let end = FIXED1 + 3 + 4;
        let mut slot = FIXED1 + 3 + 4 - 1;
        expect_eq!(
            slot.p(),
            Ptr::to(&mut frame.allocate_spill_slot(4 * SLOT_SIZE, 4 * SLOT_SIZE, false)),
            i32,
            i32,
            c"slot",
            c"frame.AllocateSpillSlot(4 * kSlotSize, 4 * kSlotSize)",
            c"../../test/unittests/compiler/frame-unittest.cc",
            120
        );
        expect_eq!(
            end.p(),
            Ptr::to(&mut frame.get_total_frame_slot_count()),
            i32,
            i32,
            c"end",
            c"frame.GetTotalFrameSlotCount()",
            c"../../test/unittests/compiler/frame-unittest.cc",
            121
        );
        expect_eq!(
            FIXED1_STATIC.p(),
            Ptr::to(&mut frame.get_fixed_slot_count()),
            i32,
            i32,
            c"kFixed1",
            c"frame.GetFixedSlotCount()",
            c"../../test/unittests/compiler/frame-unittest.cc",
            122
        );
        expect_eq!(
            Ptr::to(&mut end.wrapping_sub(FIXED1)),
            Ptr::to(&mut frame.get_spill_slot_count()),
            i32,
            i32,
            c"end - kFixed1",
            c"frame.GetSpillSlotCount()",
            c"../../test/unittests/compiler/frame-unittest.cc",
            123
        );
        expect_eq!(
            Ptr::to(&mut 0),
            Ptr::to(&mut frame.get_return_slot_count()),
            i32,
            i32,
            c"0",
            c"frame.GetReturnSlotCount()",
            c"../../test/unittests/compiler/frame-unittest.cc",
            124
        );
        // Allocate a double slot, which should leave the first padding slot and
        // take the last two slots of padding.
        slot = FIXED1 + 1 + 2 - 1;
        expect_eq!(
            slot.p(),
            Ptr::to(&mut frame.allocate_spill_slot(2 * SLOT_SIZE, 2 * SLOT_SIZE, false)),
            i32,
            i32,
            c"slot",
            c"frame.AllocateSpillSlot(2 * kSlotSize, 2 * kSlotSize)",
            c"../../test/unittests/compiler/frame-unittest.cc",
            129
        );
        expect_eq!(
            end.p(),
            Ptr::to(&mut frame.get_total_frame_slot_count()),
            i32,
            i32,
            c"end",
            c"frame.GetTotalFrameSlotCount()",
            c"../../test/unittests/compiler/frame-unittest.cc",
            130
        );
        expect_eq!(
            FIXED1_STATIC.p(),
            Ptr::to(&mut frame.get_fixed_slot_count()),
            i32,
            i32,
            c"kFixed1",
            c"frame.GetFixedSlotCount()",
            c"../../test/unittests/compiler/frame-unittest.cc",
            131
        );
        expect_eq!(
            Ptr::to(&mut end.wrapping_sub(FIXED1)),
            Ptr::to(&mut frame.get_spill_slot_count()),
            i32,
            i32,
            c"end - kFixed1",
            c"frame.GetSpillSlotCount()",
            c"../../test/unittests/compiler/frame-unittest.cc",
            132
        );
        expect_eq!(
            Ptr::to(&mut 0),
            Ptr::to(&mut frame.get_return_slot_count()),
            i32,
            i32,
            c"0",
            c"frame.GetReturnSlotCount()",
            c"../../test/unittests/compiler/frame-unittest.cc",
            133
        );
        // Allocate a single slot, which should take the last padding slot.
        slot = FIXED1;
        expect_eq!(
            slot.p(),
            Ptr::to(&mut frame.allocate_spill_slot(SLOT_SIZE, SLOT_SIZE, false)),
            i32,
            i32,
            c"slot",
            c"frame.AllocateSpillSlot(kSlotSize, kSlotSize)",
            c"../../test/unittests/compiler/frame-unittest.cc",
            137
        );
        expect_eq!(
            end.p(),
            Ptr::to(&mut frame.get_total_frame_slot_count()),
            i32,
            i32,
            c"end",
            c"frame.GetTotalFrameSlotCount()",
            c"../../test/unittests/compiler/frame-unittest.cc",
            138
        );
        expect_eq!(
            FIXED1_STATIC.p(),
            Ptr::to(&mut frame.get_fixed_slot_count()),
            i32,
            i32,
            c"kFixed1",
            c"frame.GetFixedSlotCount()",
            c"../../test/unittests/compiler/frame-unittest.cc",
            139
        );
        expect_eq!(
            Ptr::to(&mut end.wrapping_sub(FIXED1)),
            Ptr::to(&mut frame.get_spill_slot_count()),
            i32,
            i32,
            c"end - kFixed1",
            c"frame.GetSpillSlotCount()",
            c"../../test/unittests/compiler/frame-unittest.cc",
            140
        );
        expect_eq_2!(
            Ptr::to(&mut 0),
            Ptr::to(&mut frame.get_return_slot_count()),
            i32,
            i32,
            c"0",
            c"frame.GetReturnSlotCount()",
            c"../../test/unittests/compiler/frame-unittest.cc",
            141
        );
    }
}

pub static FRAME_TEST_ALLOCATE_SPILL_SLOT_ALIGNED_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_frame_test_allocate_spill_slot_aligned_test_test_info() {
    *FRAME_TEST_ALLOCATE_SPILL_SLOT_ALIGNED_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"FrameTest".p(), rt::zeroed!(allocator<i8>))).0), c"AllocateSpillSlotAligned".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/frame-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 113)).0), get_type_id_frame_test(), SuiteApiResolver::<FrameTest>::get_set_up_case_or_suite(c"../../test/unittests/compiler/frame-unittest.cc".p(), 113), SuiteApiResolver::<FrameTest>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/frame-unittest.cc".p(), 113), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrFrameTestAllocateSpillSlotAlignedTest>(TestFactoryImpl::<FrameTestAllocateSpillSlotAlignedTest>::new_frame_test_allocate_spill_slot_aligned_test())).0).release().cast())
    };
}

impl FrameTestAllocateSpillSlotAlignedTest {
    #[inline]
    pub unsafe fn construct(&self) {
        FrameTest::construct(self);
        self.m().vptr = Ptr::new(rt::table!(FRAME_TEST_ALLOCATE_SPILL_SLOT_ALIGNED_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { FrameTest::destroy(self); }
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
    type_info: ptr::null(),
    slots: FrameTestAllocateSpillSlotAlignedTestVtable {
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
pub struct FrameTestAllocateSpillSlotAlignedWithReturnsTest {
    pub base: FrameTest,
}

rt::derives!(FrameTestAllocateSpillSlotAlignedWithReturnsTest, base: FrameTest);

impl FrameTestAllocateSpillSlotAlignedWithReturnsTest {
    pub unsafe fn test_body(&self) {
        rt::local!(frame = Frame::construct(FIXED3, Ptr::null()));
        let return3: i32 = 3;
        let return5: i32 = 5;
        frame.ensure_return_slots(return3);
        // Allocate a double slot, which must add 1 padding slot. This should occupy
        // slots 4 and 5, and allocate_spill_slot returns the last slot index.
        expect_eq!(
            Ptr::to(&mut (FIXED3 + 2)),
            Ptr::to(&mut frame.allocate_spill_slot(2 * SLOT_SIZE, 2 * SLOT_SIZE, false)),
            i32,
            i32,
            c"kFixed3 + 2",
            c"frame.AllocateSpillSlot(2 * kSlotSize, 2 * kSlotSize)",
            c"../../test/unittests/compiler/frame-unittest.cc",
            153
        );
        expect_eq!(
            Ptr::to(&mut (FIXED3 + 3 + 3)),
            Ptr::to(&mut frame.get_total_frame_slot_count()),
            i32,
            i32,
            c"kFixed3 + kReturn3 + 3",
            c"frame.GetTotalFrameSlotCount()",
            c"../../test/unittests/compiler/frame-unittest.cc",
            154
        );
        expect_eq!(
            FIXED3_STATIC.p(),
            Ptr::to(&mut frame.get_fixed_slot_count()),
            i32,
            i32,
            c"kFixed3",
            c"frame.GetFixedSlotCount()",
            c"../../test/unittests/compiler/frame-unittest.cc",
            155
        );
        expect_eq!(
            Ptr::to(&mut 3),
            Ptr::to(&mut frame.get_spill_slot_count()),
            i32,
            i32,
            c"3",
            c"frame.GetSpillSlotCount()",
            c"../../test/unittests/compiler/frame-unittest.cc",
            156
        );
        expect_eq!(
            return3.p(),
            Ptr::to(&mut frame.get_return_slot_count()),
            i32,
            i32,
            c"kReturn3",
            c"frame.GetReturnSlotCount()",
            c"../../test/unittests/compiler/frame-unittest.cc",
            157
        );
        frame.ensure_return_slots(return5);
        // Allocate a single slot, which should take the padding slot.
        expect_eq!(
            FIXED3_STATIC.p(),
            Ptr::to(&mut frame.allocate_spill_slot(SLOT_SIZE, SLOT_SIZE, false)),
            i32,
            i32,
            c"kFixed3",
            c"frame.AllocateSpillSlot(kSlotSize, kSlotSize)",
            c"../../test/unittests/compiler/frame-unittest.cc",
            162
        );
        expect_eq!(
            Ptr::to(&mut (FIXED3 + 5 + 3)),
            Ptr::to(&mut frame.get_total_frame_slot_count()),
            i32,
            i32,
            c"kFixed3 + kReturn5 + 3",
            c"frame.GetTotalFrameSlotCount()",
            c"../../test/unittests/compiler/frame-unittest.cc",
            163
        );
        expect_eq!(
            FIXED3_STATIC.p(),
            Ptr::to(&mut frame.get_fixed_slot_count()),
            i32,
            i32,
            c"kFixed3",
            c"frame.GetFixedSlotCount()",
            c"../../test/unittests/compiler/frame-unittest.cc",
            164
        );
        expect_eq!(
            Ptr::to(&mut 3),
            Ptr::to(&mut frame.get_spill_slot_count()),
            i32,
            i32,
            c"3",
            c"frame.GetSpillSlotCount()",
            c"../../test/unittests/compiler/frame-unittest.cc",
            165
        );
        expect_eq_2!(
            return5.p(),
            Ptr::to(&mut frame.get_return_slot_count()),
            i32,
            i32,
            c"kReturn5",
            c"frame.GetReturnSlotCount()",
            c"../../test/unittests/compiler/frame-unittest.cc",
            166
        );
    }
}

pub static FRAME_TEST_ALLOCATE_SPILL_SLOT_ALIGNED_WITH_RETURNS_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_frame_test_allocate_spill_slot_aligned_with_returns_test_test_info() {
    *FRAME_TEST_ALLOCATE_SPILL_SLOT_ALIGNED_WITH_RETURNS_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"FrameTest".p(), rt::zeroed!(allocator<i8>))).0), c"AllocateSpillSlotAlignedWithReturns".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/frame-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 144)).0), get_type_id_frame_test(), SuiteApiResolver::<FrameTest>::get_set_up_case_or_suite(c"../../test/unittests/compiler/frame-unittest.cc".p(), 144), SuiteApiResolver::<FrameTest>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/frame-unittest.cc".p(), 144), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrFrameTestAllocateSpillSlotAlignedWithReturnsTest>(TestFactoryImpl::<FrameTestAllocateSpillSlotAlignedWithReturnsTest>::new_frame_test_allocate_spill_slot_aligned_with_returns_test())).0).release().cast())
    };
}

impl FrameTestAllocateSpillSlotAlignedWithReturnsTest {
    #[inline]
    pub unsafe fn construct(&self) {
        FrameTest::construct(self);
        self.m().vptr = Ptr::new(rt::table!(FRAME_TEST_ALLOCATE_SPILL_SLOT_ALIGNED_WITH_RETURNS_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { FrameTest::destroy(self); }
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
    type_info: ptr::null(),
    slots: FrameTestAllocateSpillSlotAlignedWithReturnsTestVtable {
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
pub struct FrameTestAllocateSpillSlotAndEndSpillAreaTest {
    pub base: FrameTest,
}

rt::derives!(FrameTestAllocateSpillSlotAndEndSpillAreaTest, base: FrameTest);

impl FrameTestAllocateSpillSlotAndEndSpillAreaTest {
    pub unsafe fn test_body(&self) {
        rt::local!(frame = Frame::construct(FIXED3, Ptr::null()));
        // Allocate a double slot, which must add 1 padding slot.
        expect_eq!(
            Ptr::to(&mut (FIXED3 + 2)),
            Ptr::to(&mut frame.allocate_spill_slot(2 * SLOT_SIZE, 2 * SLOT_SIZE, false)),
            i32,
            i32,
            c"kFixed3 + 2",
            c"frame.AllocateSpillSlot(2 * kSlotSize, 2 * kSlotSize)",
            c"../../test/unittests/compiler/frame-unittest.cc",
            173
        );
        // Allocate an unaligned double slot. This should be at the end.
        expect_eq!(
            Ptr::to(&mut (FIXED3 + 4)),
            Ptr::to(&mut frame.allocate_spill_slot(2 * SLOT_SIZE, 0, false)),
            i32,
            i32,
            c"kFixed3 + 4",
            c"frame.AllocateSpillSlot(2 * kSlotSize)",
            c"../../test/unittests/compiler/frame-unittest.cc",
            176
        );
        expect_eq!(
            Ptr::to(&mut (FIXED3 + 5)),
            Ptr::to(&mut frame.get_total_frame_slot_count()),
            i32,
            i32,
            c"kFixed3 + 5",
            c"frame.GetTotalFrameSlotCount()",
            c"../../test/unittests/compiler/frame-unittest.cc",
            177
        );
        expect_eq!(
            FIXED3_STATIC.p(),
            Ptr::to(&mut frame.get_fixed_slot_count()),
            i32,
            i32,
            c"kFixed3",
            c"frame.GetFixedSlotCount()",
            c"../../test/unittests/compiler/frame-unittest.cc",
            178
        );
        expect_eq!(
            Ptr::to(&mut 5),
            Ptr::to(&mut frame.get_spill_slot_count()),
            i32,
            i32,
            c"5",
            c"frame.GetSpillSlotCount()",
            c"../../test/unittests/compiler/frame-unittest.cc",
            179
        );
        expect_eq!(
            Ptr::to(&mut 0),
            Ptr::to(&mut frame.get_return_slot_count()),
            i32,
            i32,
            c"0",
            c"frame.GetReturnSlotCount()",
            c"../../test/unittests/compiler/frame-unittest.cc",
            180
        );
        // Allocate a single slot. This should not be the padding slot, since that
        // area has been closed by the unaligned allocation.
        expect_eq!(
            Ptr::to(&mut (FIXED3 + 5)),
            Ptr::to(&mut frame.allocate_spill_slot(SLOT_SIZE, SLOT_SIZE, false)),
            i32,
            i32,
            c"kFixed3 + 5",
            c"frame.AllocateSpillSlot(kSlotSize, kSlotSize)",
            c"../../test/unittests/compiler/frame-unittest.cc",
            184
        );
        expect_eq!(
            Ptr::to(&mut (FIXED3 + 6)),
            Ptr::to(&mut frame.get_total_frame_slot_count()),
            i32,
            i32,
            c"kFixed3 + 6",
            c"frame.GetTotalFrameSlotCount()",
            c"../../test/unittests/compiler/frame-unittest.cc",
            185
        );
        expect_eq!(
            FIXED3_STATIC.p(),
            Ptr::to(&mut frame.get_fixed_slot_count()),
            i32,
            i32,
            c"kFixed3",
            c"frame.GetFixedSlotCount()",
            c"../../test/unittests/compiler/frame-unittest.cc",
            186
        );
        expect_eq!(
            Ptr::to(&mut 6),
            Ptr::to(&mut frame.get_spill_slot_count()),
            i32,
            i32,
            c"6",
            c"frame.GetSpillSlotCount()",
            c"../../test/unittests/compiler/frame-unittest.cc",
            187
        );
        expect_eq_2!(
            Ptr::to(&mut 0),
            Ptr::to(&mut frame.get_return_slot_count()),
            i32,
            i32,
            c"0",
            c"frame.GetReturnSlotCount()",
            c"../../test/unittests/compiler/frame-unittest.cc",
            188
        );
    }
}

pub static FRAME_TEST_ALLOCATE_SPILL_SLOT_AND_END_SPILL_AREA_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_frame_test_allocate_spill_slot_and_end_spill_area_test_test_info() {
    *FRAME_TEST_ALLOCATE_SPILL_SLOT_AND_END_SPILL_AREA_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"FrameTest".p(), rt::zeroed!(allocator<i8>))).0), c"AllocateSpillSlotAndEndSpillArea".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/frame-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 169)).0), get_type_id_frame_test(), SuiteApiResolver::<FrameTest>::get_set_up_case_or_suite(c"../../test/unittests/compiler/frame-unittest.cc".p(), 169), SuiteApiResolver::<FrameTest>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/frame-unittest.cc".p(), 169), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrFrameTestAllocateSpillSlotAndEndSpillAreaTest>(TestFactoryImpl::<FrameTestAllocateSpillSlotAndEndSpillAreaTest>::new_frame_test_allocate_spill_slot_and_end_spill_area_test())).0).release().cast())
    };
}

impl FrameTestAllocateSpillSlotAndEndSpillAreaTest {
    #[inline]
    pub unsafe fn construct(&self) {
        FrameTest::construct(self);
        self.m().vptr = Ptr::new(rt::table!(FRAME_TEST_ALLOCATE_SPILL_SLOT_AND_END_SPILL_AREA_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { FrameTest::destroy(self); }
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
    type_info: ptr::null(),
    slots: FrameTestAllocateSpillSlotAndEndSpillAreaTestVtable {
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
pub struct FrameTestAllocateSpillSlotOverAlignedTest {
    pub base: FrameTest,
}

rt::derives!(FrameTestAllocateSpillSlotOverAlignedTest, base: FrameTest);

impl FrameTestAllocateSpillSlotOverAlignedTest {
    pub unsafe fn test_body(&self) {
        rt::local!(frame = Frame::construct(FIXED1, Ptr::null()));
        // Allocate a 4-aligned double slot, which must add 3 padding slots. This
        // also terminates the slot area. Returns the starting slot in this case.
        expect_eq!(
            Ptr::to(&mut (FIXED1 + 4)),
            Ptr::to(&mut frame.allocate_spill_slot(2 * SLOT_SIZE, 4 * SLOT_SIZE, false)),
            i32,
            i32,
            c"kFixed1 + 4",
            c"frame.AllocateSpillSlot(2 * kSlotSize, 4 * kSlotSize)",
            c"../../test/unittests/compiler/frame-unittest.cc",
            196
        );
        expect_eq!(
            Ptr::to(&mut (FIXED1 + 5)),
            Ptr::to(&mut frame.get_total_frame_slot_count()),
            i32,
            i32,
            c"kFixed1 + 5",
            c"frame.GetTotalFrameSlotCount()",
            c"../../test/unittests/compiler/frame-unittest.cc",
            197
        );
        expect_eq!(
            FIXED1_STATIC.p(),
            Ptr::to(&mut frame.get_fixed_slot_count()),
            i32,
            i32,
            c"kFixed1",
            c"frame.GetFixedSlotCount()",
            c"../../test/unittests/compiler/frame-unittest.cc",
            198
        );
        expect_eq!(
            Ptr::to(&mut 5),
            Ptr::to(&mut frame.get_spill_slot_count()),
            i32,
            i32,
            c"5",
            c"frame.GetSpillSlotCount()",
            c"../../test/unittests/compiler/frame-unittest.cc",
            199
        );
        expect_eq!(
            Ptr::to(&mut 0),
            Ptr::to(&mut frame.get_return_slot_count()),
            i32,
            i32,
            c"0",
            c"frame.GetReturnSlotCount()",
            c"../../test/unittests/compiler/frame-unittest.cc",
            200
        );
        // Allocate a single slot. This should not use any padding slot.
        expect_eq!(
            Ptr::to(&mut (FIXED1 + 5)),
            Ptr::to(&mut frame.allocate_spill_slot(SLOT_SIZE, SLOT_SIZE, false)),
            i32,
            i32,
            c"kFixed1 + 5",
            c"frame.AllocateSpillSlot(kSlotSize, kSlotSize)",
            c"../../test/unittests/compiler/frame-unittest.cc",
            203
        );
        expect_eq!(
            Ptr::to(&mut (FIXED1 + 6)),
            Ptr::to(&mut frame.get_total_frame_slot_count()),
            i32,
            i32,
            c"kFixed1 + 6",
            c"frame.GetTotalFrameSlotCount()",
            c"../../test/unittests/compiler/frame-unittest.cc",
            204
        );
        expect_eq!(
            FIXED1_STATIC.p(),
            Ptr::to(&mut frame.get_fixed_slot_count()),
            i32,
            i32,
            c"kFixed1",
            c"frame.GetFixedSlotCount()",
            c"../../test/unittests/compiler/frame-unittest.cc",
            205
        );
        expect_eq!(
            Ptr::to(&mut 6),
            Ptr::to(&mut frame.get_spill_slot_count()),
            i32,
            i32,
            c"6",
            c"frame.GetSpillSlotCount()",
            c"../../test/unittests/compiler/frame-unittest.cc",
            206
        );
        expect_eq_2!(
            Ptr::to(&mut 0),
            Ptr::to(&mut frame.get_return_slot_count()),
            i32,
            i32,
            c"0",
            c"frame.GetReturnSlotCount()",
            c"../../test/unittests/compiler/frame-unittest.cc",
            207
        );
    }
}

pub static FRAME_TEST_ALLOCATE_SPILL_SLOT_OVER_ALIGNED_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_frame_test_allocate_spill_slot_over_aligned_test_test_info() {
    *FRAME_TEST_ALLOCATE_SPILL_SLOT_OVER_ALIGNED_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"FrameTest".p(), rt::zeroed!(allocator<i8>))).0), c"AllocateSpillSlotOverAligned".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/frame-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 191)).0), get_type_id_frame_test(), SuiteApiResolver::<FrameTest>::get_set_up_case_or_suite(c"../../test/unittests/compiler/frame-unittest.cc".p(), 191), SuiteApiResolver::<FrameTest>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/frame-unittest.cc".p(), 191), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrFrameTestAllocateSpillSlotOverAlignedTest>(TestFactoryImpl::<FrameTestAllocateSpillSlotOverAlignedTest>::new_frame_test_allocate_spill_slot_over_aligned_test())).0).release().cast())
    };
}

impl FrameTestAllocateSpillSlotOverAlignedTest {
    #[inline]
    pub unsafe fn construct(&self) {
        FrameTest::construct(self);
        self.m().vptr = Ptr::new(rt::table!(FRAME_TEST_ALLOCATE_SPILL_SLOT_OVER_ALIGNED_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { FrameTest::destroy(self); }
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
    type_info: ptr::null(),
    slots: FrameTestAllocateSpillSlotOverAlignedTestVtable {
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
pub struct FrameTestAllocateSpillSlotUnderAlignedTest {
    pub base: FrameTest,
}

rt::derives!(FrameTestAllocateSpillSlotUnderAlignedTest, base: FrameTest);

impl FrameTestAllocateSpillSlotUnderAlignedTest {
    pub unsafe fn test_body(&self) {
        rt::local!(frame = Frame::construct(FIXED1, Ptr::null()));
        // Allocate a 1-aligned double slot. This also terminates the slot area.
        expect_eq!(
            Ptr::to(&mut (FIXED1 + 1)),
            Ptr::to(&mut frame.allocate_spill_slot(2 * SLOT_SIZE, SLOT_SIZE, false)),
            i32,
            i32,
            c"kFixed1 + 1",
            c"frame.AllocateSpillSlot(2 * kSlotSize, kSlotSize)",
            c"../../test/unittests/compiler/frame-unittest.cc",
            214
        );
        expect_eq!(
            Ptr::to(&mut (FIXED1 + 2)),
            Ptr::to(&mut frame.get_total_frame_slot_count()),
            i32,
            i32,
            c"kFixed1 + 2",
            c"frame.GetTotalFrameSlotCount()",
            c"../../test/unittests/compiler/frame-unittest.cc",
            215
        );
        expect_eq!(
            FIXED1_STATIC.p(),
            Ptr::to(&mut frame.get_fixed_slot_count()),
            i32,
            i32,
            c"kFixed1",
            c"frame.GetFixedSlotCount()",
            c"../../test/unittests/compiler/frame-unittest.cc",
            216
        );
        expect_eq!(
            Ptr::to(&mut 2),
            Ptr::to(&mut frame.get_spill_slot_count()),
            i32,
            i32,
            c"2",
            c"frame.GetSpillSlotCount()",
            c"../../test/unittests/compiler/frame-unittest.cc",
            217
        );
        expect_eq_2!(
            Ptr::to(&mut 0),
            Ptr::to(&mut frame.get_return_slot_count()),
            i32,
            i32,
            c"0",
            c"frame.GetReturnSlotCount()",
            c"../../test/unittests/compiler/frame-unittest.cc",
            218
        );
    }
}

pub static FRAME_TEST_ALLOCATE_SPILL_SLOT_UNDER_ALIGNED_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_frame_test_allocate_spill_slot_under_aligned_test_test_info() {
    *FRAME_TEST_ALLOCATE_SPILL_SLOT_UNDER_ALIGNED_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"FrameTest".p(), rt::zeroed!(allocator<i8>))).0), c"AllocateSpillSlotUnderAligned".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/frame-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 210)).0), get_type_id_frame_test(), SuiteApiResolver::<FrameTest>::get_set_up_case_or_suite(c"../../test/unittests/compiler/frame-unittest.cc".p(), 210), SuiteApiResolver::<FrameTest>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/frame-unittest.cc".p(), 210), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrFrameTestAllocateSpillSlotUnderAlignedTest>(TestFactoryImpl::<FrameTestAllocateSpillSlotUnderAlignedTest>::new_frame_test_allocate_spill_slot_under_aligned_test())).0).release().cast())
    };
}

impl FrameTestAllocateSpillSlotUnderAlignedTest {
    #[inline]
    pub unsafe fn construct(&self) {
        FrameTest::construct(self);
        self.m().vptr = Ptr::new(rt::table!(FRAME_TEST_ALLOCATE_SPILL_SLOT_UNDER_ALIGNED_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { FrameTest::destroy(self); }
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
    type_info: ptr::null(),
    slots: FrameTestAllocateSpillSlotUnderAlignedTestVtable {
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
pub struct FrameTestAlignFrameTest {
    pub base: FrameTest,
}

rt::derives!(FrameTestAlignFrameTest, base: FrameTest);

impl FrameTestAlignFrameTest {
    pub unsafe fn test_body(&self) {
        rt::local!(frame = Frame::construct(FIXED3, Ptr::null()));
        let return3: i32 = 3;
        frame.ensure_return_slots(return3);
        // Allocate two single slots, which leaves spill slots not 2-aligned.
        expect_eq!(
            FIXED3_STATIC.p(),
            Ptr::to(&mut frame.allocate_spill_slot(SLOT_SIZE, SLOT_SIZE, false)),
            i32,
            i32,
            c"kFixed3",
            c"frame.AllocateSpillSlot(kSlotSize, kSlotSize)",
            c"../../test/unittests/compiler/frame-unittest.cc",
            228
        );
        expect_eq!(
            Ptr::to(&mut (FIXED3 + 1)),
            Ptr::to(&mut frame.allocate_spill_slot(SLOT_SIZE, SLOT_SIZE, false)),
            i32,
            i32,
            c"kFixed3 + 1",
            c"frame.AllocateSpillSlot(kSlotSize, kSlotSize)",
            c"../../test/unittests/compiler/frame-unittest.cc",
            229
        );
        // Align to 2 slots. This should pad the spill and return slot areas.
        frame.align_frame(2 * SLOT_SIZE);
        expect_eq!(
            Ptr::to(&mut (FIXED3 + 3 + 4)),
            Ptr::to(&mut frame.get_total_frame_slot_count()),
            i32,
            i32,
            c"kFixed3 + 3 + kReturn3 + 1",
            c"frame.GetTotalFrameSlotCount()",
            c"../../test/unittests/compiler/frame-unittest.cc",
            234
        );
        expect_eq!(
            FIXED3_STATIC.p(),
            Ptr::to(&mut frame.get_fixed_slot_count()),
            i32,
            i32,
            c"kFixed3",
            c"frame.GetFixedSlotCount()",
            c"../../test/unittests/compiler/frame-unittest.cc",
            235
        );
        expect_eq!(
            Ptr::to(&mut 3),
            Ptr::to(&mut frame.get_spill_slot_count()),
            i32,
            i32,
            c"3",
            c"frame.GetSpillSlotCount()",
            c"../../test/unittests/compiler/frame-unittest.cc",
            236
        );
        expect_eq_2!(
            Ptr::to(&mut (return3 + 1)),
            Ptr::to(&mut frame.get_return_slot_count()),
            i32,
            i32,
            c"kReturn3 + 1",
            c"frame.GetReturnSlotCount()",
            c"../../test/unittests/compiler/frame-unittest.cc",
            237
        );
    }
}

pub static FRAME_TEST_ALIGN_FRAME_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_frame_test_align_frame_test_test_info() {
    *FRAME_TEST_ALIGN_FRAME_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"FrameTest".p(), rt::zeroed!(allocator<i8>))).0),
            c"AlignFrame".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/compiler/frame-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    221,
                ))
                .0,
            ),
            get_type_id_frame_test(),
            SuiteApiResolver::<FrameTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/frame-unittest.cc".p(),
                221,
            ),
            SuiteApiResolver::<FrameTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/frame-unittest.cc".p(),
                221,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrFrameTestAlignFrameTest>(TestFactoryImpl::<
                    FrameTestAlignFrameTest,
                >::new_frame_test_align_frame_test(
                )))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

impl FrameTestAlignFrameTest {
    #[inline]
    pub unsafe fn construct(&self) {
        FrameTest::construct(self);
        self.m().vptr = Ptr::new(rt::table!(FRAME_TEST_ALIGN_FRAME_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { FrameTest::destroy(self); }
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
        type_info: ptr::null(),
        slots: FrameTestAlignFrameTestVtable {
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
