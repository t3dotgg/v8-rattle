// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/codegen/aligned-slot-allocator-unittest.cc

use std::ptr;
use crate::lib::bit::bit_ceil;
use crate::lib::memory::{
    UniquePtrAlignedSlotAllocatorUnitTestAlignTest, UniquePtrAlignedSlotAllocatorUnitTestAllocate1Test,
    UniquePtrAlignedSlotAllocatorUnitTestAllocate2Test, UniquePtrAlignedSlotAllocatorUnitTestAllocate4Test,
    UniquePtrAlignedSlotAllocatorUnitTestAllocateUnalignedTest,
    UniquePtrAlignedSlotAllocatorUnitTestLargeAllocateUnalignedTest,
    UniquePtrAlignedSlotAllocatorUnitTestNumSlotsForWidthTest, UniquePtrAlignedSlotAllocatorUnitTestSizeTest,
    allocator, make_unique,
};
use crate::lib::string::string;
use crate::src::codegen::aligned_slot_allocator::AlignedSlotAllocator;
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::get_type_id_aligned_slot_allocator_unit_test;
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    Test, TestInfo, TestSetupShouldBeSpelledSetUp, expect_eq, expect_eq_2, expect_le_3,
};
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, SuiteApiResolver, TestFactoryImpl,
};
use crate::third_party::googletest::src::googletest::src::gtest::make_and_register_test_info;
use rt::{Place as _, Ptr, Text as _};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AlignedSlotAllocatorUnitTest {
    pub base: Test,
    pub allocator: AlignedSlotAllocator,
}

rt::derives!(AlignedSlotAllocatorUnitTest, base: Test);

impl AlignedSlotAllocatorUnitTest {
    #[inline]
    pub unsafe fn construct(&self) {
        Test::construct(self);
        self.m().vptr = Ptr::new(rt::table!(ALIGNED_SLOT_ALLOCATOR_UNIT_TEST_VTABLE));
        self.m().allocator = AlignedSlotAllocator::new();
    }

    #[inline]
    pub unsafe fn destroy(&self) { Test::destroy(self); }

    /// Helper method to test AlignedSlotAllocator::Allocate.
    #[inline]
    pub unsafe fn allocate(&self, size: i32, expected: i32) {
        let next = self.allocator.next_slot(size);
        let result = self.allocator.allocate(size);
        expect_eq!(
            next.p(),
            result.p(),
            i32,
            i32,
            c"next",
            c"result",
            c"../../test/unittests/codegen/aligned-slot-allocator-unittest.cc",
            23
        );
        expect_eq!(
            expected.p(),
            result.p(),
            i32,
            i32,
            c"expected",
            c"result",
            c"../../test/unittests/codegen/aligned-slot-allocator-unittest.cc",
            24
        );
        expect_eq!(
            Ptr::to(&mut 0),
            Ptr::to(&mut (result & size.wrapping_sub(1))),
            i32,
            i32,
            c"0",
            c"result & (size - 1)",
            c"../../test/unittests/codegen/aligned-slot-allocator-unittest.cc",
            25
        );
        let slot_end = result.wrapping_add(bit_ceil(size as u32) as i32);
        expect_le_3!(
            slot_end.p(),
            Ptr::to(&mut self.allocator.size()),
            c"slot_end",
            c"allocator_.Size()",
            c"../../test/unittests/codegen/aligned-slot-allocator-unittest.cc",
            27
        );
    }

    /// Helper method to test AlignedSlotAllocator::allocate_unaligned.
    #[inline]
    pub unsafe fn allocate_unaligned(&self, size: i32, expected: i32, expected1: i32, expected2: i32, expected4: i32) {
        let size_before = self.allocator.size();
        let result = self.allocator.allocate_unaligned(size);
        expect_eq!(
            size_before.p(),
            result.p(),
            i32,
            i32,
            c"size_before",
            c"result",
            c"../../test/unittests/codegen/aligned-slot-allocator-unittest.cc",
            35
        );
        expect_eq!(
            expected.p(),
            result.p(),
            i32,
            i32,
            c"expected",
            c"result",
            c"../../test/unittests/codegen/aligned-slot-allocator-unittest.cc",
            36
        );
        expect_eq!(
            Ptr::to(&mut result.wrapping_add(size)),
            Ptr::to(&mut self.allocator.size()),
            i32,
            i32,
            c"result + size",
            c"allocator_.Size()",
            c"../../test/unittests/codegen/aligned-slot-allocator-unittest.cc",
            37
        );
        expect_eq!(
            expected1.p(),
            Ptr::to(&mut self.allocator.next_slot(1)),
            i32,
            i32,
            c"expected1",
            c"allocator_.NextSlot(1)",
            c"../../test/unittests/codegen/aligned-slot-allocator-unittest.cc",
            38
        );
        expect_eq!(
            expected2.p(),
            Ptr::to(&mut self.allocator.next_slot(2)),
            i32,
            i32,
            c"expected2",
            c"allocator_.NextSlot(2)",
            c"../../test/unittests/codegen/aligned-slot-allocator-unittest.cc",
            39
        );
        expect_eq_2!(
            expected4.p(),
            Ptr::to(&mut self.allocator.next_slot(4)),
            i32,
            i32,
            c"expected4",
            c"allocator_.NextSlot(4)",
            c"../../test/unittests/codegen/aligned-slot-allocator-unittest.cc",
            40
        );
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
        type_info: ptr::null(),
        slots: AlignedSlotAllocatorUnitTestVtable {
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
pub struct AlignedSlotAllocatorUnitTestNumSlotsForWidthTest {
    pub base: AlignedSlotAllocatorUnitTest,
}

rt::derives!(AlignedSlotAllocatorUnitTestNumSlotsForWidthTest, base: AlignedSlotAllocatorUnitTest);

impl AlignedSlotAllocatorUnitTestNumSlotsForWidthTest {
    pub unsafe fn test_body(&self) {
        let slot_bytes = AlignedSlotAllocator::SLOT_SIZE;
        let mut slot_size: i32 = 1;
        while slot_size <= 4 * AlignedSlotAllocator::SLOT_SIZE {
            {
                expect_eq_2!(
                    Ptr::to(&mut AlignedSlotAllocator::num_slots_for_width(slot_size)),
                    Ptr::to(&mut ((slot_size + slot_bytes - 1) / slot_bytes)),
                    i32,
                    i32,
                    c"AlignedSlotAllocator::NumSlotsForWidth(slot_size)",
                    c"(slot_size + kSlotBytes - 1) / kSlotBytes",
                    c"../../test/unittests/codegen/aligned-slot-allocator-unittest.cc",
                    50
                );
            }
            slot_size += 1;
        }
    }
}

pub static TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_test_info() {
    *TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"AlignedSlotAllocatorUnitTest".p(), rt::zeroed!(allocator<i8>))).0), c"NumSlotsForWidth".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/codegen/aligned-slot-allocator-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 46)).0), get_type_id_aligned_slot_allocator_unit_test(), SuiteApiResolver::<AlignedSlotAllocatorUnitTest>::get_set_up_case_or_suite(c"../../test/unittests/codegen/aligned-slot-allocator-unittest.cc".p(), 46), SuiteApiResolver::<AlignedSlotAllocatorUnitTest>::get_tear_down_case_or_suite(c"../../test/unittests/codegen/aligned-slot-allocator-unittest.cc".p(), 46), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrAlignedSlotAllocatorUnitTestNumSlotsForWidthTest>(TestFactoryImpl::<AlignedSlotAllocatorUnitTestNumSlotsForWidthTest>::new_aligned_slot_allocator_unit_test_num_slots_for_width_test())).0).release().cast())
    };
}

impl AlignedSlotAllocatorUnitTestNumSlotsForWidthTest {
    #[inline]
    pub unsafe fn construct(&self) {
        AlignedSlotAllocatorUnitTest::construct(self);
        self.m().vptr = Ptr::new(rt::table!(ALIGNED_SLOT_ALLOCATOR_UNIT_TEST_NUM_SLOTS_FOR_WIDTH_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { AlignedSlotAllocatorUnitTest::destroy(self); }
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
    type_info: ptr::null(),
    slots: AlignedSlotAllocatorUnitTestNumSlotsForWidthTestVtable {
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
pub struct AlignedSlotAllocatorUnitTestAllocate1Test {
    pub base: AlignedSlotAllocatorUnitTest,
}

rt::derives!(AlignedSlotAllocatorUnitTestAllocate1Test, base: AlignedSlotAllocatorUnitTest);

impl AlignedSlotAllocatorUnitTestAllocate1Test {
    pub unsafe fn test_body(&self) {
        self.allocate(1, 0);
        expect_eq!(
            Ptr::to(&mut 2),
            Ptr::to(&mut self.allocator.next_slot(2)),
            i32,
            i32,
            c"2",
            c"allocator_.NextSlot(2)",
            c"../../test/unittests/codegen/aligned-slot-allocator-unittest.cc",
            56
        );
        expect_eq!(
            Ptr::to(&mut 4),
            Ptr::to(&mut self.allocator.next_slot(4)),
            i32,
            i32,
            c"4",
            c"allocator_.NextSlot(4)",
            c"../../test/unittests/codegen/aligned-slot-allocator-unittest.cc",
            57
        );
        self.allocate(1, 1);
        expect_eq!(
            Ptr::to(&mut 2),
            Ptr::to(&mut self.allocator.next_slot(2)),
            i32,
            i32,
            c"2",
            c"allocator_.NextSlot(2)",
            c"../../test/unittests/codegen/aligned-slot-allocator-unittest.cc",
            60
        );
        expect_eq!(
            Ptr::to(&mut 4),
            Ptr::to(&mut self.allocator.next_slot(4)),
            i32,
            i32,
            c"4",
            c"allocator_.NextSlot(4)",
            c"../../test/unittests/codegen/aligned-slot-allocator-unittest.cc",
            61
        );
        self.allocate(1, 2);
        expect_eq!(
            Ptr::to(&mut 4),
            Ptr::to(&mut self.allocator.next_slot(2)),
            i32,
            i32,
            c"4",
            c"allocator_.NextSlot(2)",
            c"../../test/unittests/codegen/aligned-slot-allocator-unittest.cc",
            64
        );
        expect_eq!(
            Ptr::to(&mut 4),
            Ptr::to(&mut self.allocator.next_slot(4)),
            i32,
            i32,
            c"4",
            c"allocator_.NextSlot(4)",
            c"../../test/unittests/codegen/aligned-slot-allocator-unittest.cc",
            65
        );
        self.allocate(1, 3);
        expect_eq!(
            Ptr::to(&mut 4),
            Ptr::to(&mut self.allocator.next_slot(2)),
            i32,
            i32,
            c"4",
            c"allocator_.NextSlot(2)",
            c"../../test/unittests/codegen/aligned-slot-allocator-unittest.cc",
            68
        );
        expect_eq!(
            Ptr::to(&mut 4),
            Ptr::to(&mut self.allocator.next_slot(4)),
            i32,
            i32,
            c"4",
            c"allocator_.NextSlot(4)",
            c"../../test/unittests/codegen/aligned-slot-allocator-unittest.cc",
            69
        );
        // Make sure we use 1-fragments.
        self.allocate(1, 4);
        self.allocate(2, 6);
        self.allocate(1, 5);
        // Make sure we use 2-fragments.
        self.allocate(2, 8);
        self.allocate(1, 10);
        self.allocate(1, 11);
    }
}

pub static ALIGNED_SLOT_ALLOCATOR_UNIT_TEST_ALLOCATE1_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_aligned_slot_allocator_unit_test_allocate1_test_test_info() {
    *ALIGNED_SLOT_ALLOCATOR_UNIT_TEST_ALLOCATE1_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"AlignedSlotAllocatorUnitTest".p(), rt::zeroed!(allocator<i8>))).0), c"Allocate1".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/codegen/aligned-slot-allocator-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 54)).0), get_type_id_aligned_slot_allocator_unit_test(), SuiteApiResolver::<AlignedSlotAllocatorUnitTest>::get_set_up_case_or_suite(c"../../test/unittests/codegen/aligned-slot-allocator-unittest.cc".p(), 54), SuiteApiResolver::<AlignedSlotAllocatorUnitTest>::get_tear_down_case_or_suite(c"../../test/unittests/codegen/aligned-slot-allocator-unittest.cc".p(), 54), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrAlignedSlotAllocatorUnitTestAllocate1Test>(TestFactoryImpl::<AlignedSlotAllocatorUnitTestAllocate1Test>::new_aligned_slot_allocator_unit_test_allocate1_test())).0).release().cast())
    };
}

impl AlignedSlotAllocatorUnitTestAllocate1Test {
    #[inline]
    pub unsafe fn construct(&self) {
        AlignedSlotAllocatorUnitTest::construct(self);
        self.m().vptr = Ptr::new(rt::table!(ALIGNED_SLOT_ALLOCATOR_UNIT_TEST_ALLOCATE1_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { AlignedSlotAllocatorUnitTest::destroy(self); }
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
    type_info: ptr::null(),
    slots: AlignedSlotAllocatorUnitTestAllocate1TestVtable {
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
pub struct AlignedSlotAllocatorUnitTestAllocate2Test {
    pub base: AlignedSlotAllocatorUnitTest,
}

rt::derives!(AlignedSlotAllocatorUnitTestAllocate2Test, base: AlignedSlotAllocatorUnitTest);

impl AlignedSlotAllocatorUnitTestAllocate2Test {
    pub unsafe fn test_body(&self) {
        self.allocate(2, 0);
        expect_eq!(
            Ptr::to(&mut 2),
            Ptr::to(&mut self.allocator.next_slot(1)),
            i32,
            i32,
            c"2",
            c"allocator_.NextSlot(1)",
            c"../../test/unittests/codegen/aligned-slot-allocator-unittest.cc",
            84
        );
        expect_eq!(
            Ptr::to(&mut 4),
            Ptr::to(&mut self.allocator.next_slot(4)),
            i32,
            i32,
            c"4",
            c"allocator_.NextSlot(4)",
            c"../../test/unittests/codegen/aligned-slot-allocator-unittest.cc",
            85
        );
        self.allocate(2, 2);
        expect_eq!(
            Ptr::to(&mut 4),
            Ptr::to(&mut self.allocator.next_slot(1)),
            i32,
            i32,
            c"4",
            c"allocator_.NextSlot(1)",
            c"../../test/unittests/codegen/aligned-slot-allocator-unittest.cc",
            88
        );
        expect_eq!(
            Ptr::to(&mut 4),
            Ptr::to(&mut self.allocator.next_slot(4)),
            i32,
            i32,
            c"4",
            c"allocator_.NextSlot(4)",
            c"../../test/unittests/codegen/aligned-slot-allocator-unittest.cc",
            89
        );
        // Make sure we use 2-fragments.
        self.allocate(1, 4);
        self.allocate(2, 6);
        self.allocate(2, 8);
    }
}

pub static ALIGNED_SLOT_ALLOCATOR_UNIT_TEST_ALLOCATE2_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_aligned_slot_allocator_unit_test_allocate2_test_test_info() {
    *ALIGNED_SLOT_ALLOCATOR_UNIT_TEST_ALLOCATE2_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"AlignedSlotAllocatorUnitTest".p(), rt::zeroed!(allocator<i8>))).0), c"Allocate2".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/codegen/aligned-slot-allocator-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 82)).0), get_type_id_aligned_slot_allocator_unit_test(), SuiteApiResolver::<AlignedSlotAllocatorUnitTest>::get_set_up_case_or_suite(c"../../test/unittests/codegen/aligned-slot-allocator-unittest.cc".p(), 82), SuiteApiResolver::<AlignedSlotAllocatorUnitTest>::get_tear_down_case_or_suite(c"../../test/unittests/codegen/aligned-slot-allocator-unittest.cc".p(), 82), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrAlignedSlotAllocatorUnitTestAllocate2Test>(TestFactoryImpl::<AlignedSlotAllocatorUnitTestAllocate2Test>::new_aligned_slot_allocator_unit_test_allocate2_test())).0).release().cast())
    };
}

impl AlignedSlotAllocatorUnitTestAllocate2Test {
    #[inline]
    pub unsafe fn construct(&self) {
        AlignedSlotAllocatorUnitTest::construct(self);
        self.m().vptr = Ptr::new(rt::table!(ALIGNED_SLOT_ALLOCATOR_UNIT_TEST_ALLOCATE2_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { AlignedSlotAllocatorUnitTest::destroy(self); }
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
    type_info: ptr::null(),
    slots: AlignedSlotAllocatorUnitTestAllocate2TestVtable {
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
pub struct AlignedSlotAllocatorUnitTestAllocate4Test {
    pub base: AlignedSlotAllocatorUnitTest,
}

rt::derives!(AlignedSlotAllocatorUnitTestAllocate4Test, base: AlignedSlotAllocatorUnitTest);

impl AlignedSlotAllocatorUnitTestAllocate4Test {
    pub unsafe fn test_body(&self) {
        self.allocate(4, 0);
        expect_eq!(
            Ptr::to(&mut 4),
            Ptr::to(&mut self.allocator.next_slot(1)),
            i32,
            i32,
            c"4",
            c"allocator_.NextSlot(1)",
            c"../../test/unittests/codegen/aligned-slot-allocator-unittest.cc",
            99
        );
        expect_eq!(
            Ptr::to(&mut 4),
            Ptr::to(&mut self.allocator.next_slot(2)),
            i32,
            i32,
            c"4",
            c"allocator_.NextSlot(2)",
            c"../../test/unittests/codegen/aligned-slot-allocator-unittest.cc",
            100
        );
        self.allocate(1, 4);
        self.allocate(4, 8);
        self.allocate(2, 6);
        self.allocate(4, 12);
    }
}

pub static ALIGNED_SLOT_ALLOCATOR_UNIT_TEST_ALLOCATE4_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_aligned_slot_allocator_unit_test_allocate4_test_test_info() {
    *ALIGNED_SLOT_ALLOCATOR_UNIT_TEST_ALLOCATE4_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"AlignedSlotAllocatorUnitTest".p(), rt::zeroed!(allocator<i8>))).0), c"Allocate4".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/codegen/aligned-slot-allocator-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 97)).0), get_type_id_aligned_slot_allocator_unit_test(), SuiteApiResolver::<AlignedSlotAllocatorUnitTest>::get_set_up_case_or_suite(c"../../test/unittests/codegen/aligned-slot-allocator-unittest.cc".p(), 97), SuiteApiResolver::<AlignedSlotAllocatorUnitTest>::get_tear_down_case_or_suite(c"../../test/unittests/codegen/aligned-slot-allocator-unittest.cc".p(), 97), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrAlignedSlotAllocatorUnitTestAllocate4Test>(TestFactoryImpl::<AlignedSlotAllocatorUnitTestAllocate4Test>::new_aligned_slot_allocator_unit_test_allocate4_test())).0).release().cast())
    };
}

impl AlignedSlotAllocatorUnitTestAllocate4Test {
    #[inline]
    pub unsafe fn construct(&self) {
        AlignedSlotAllocatorUnitTest::construct(self);
        self.m().vptr = Ptr::new(rt::table!(ALIGNED_SLOT_ALLOCATOR_UNIT_TEST_ALLOCATE4_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { AlignedSlotAllocatorUnitTest::destroy(self); }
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
    type_info: ptr::null(),
    slots: AlignedSlotAllocatorUnitTestAllocate4TestVtable {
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
pub struct AlignedSlotAllocatorUnitTestAllocateUnalignedTest {
    pub base: AlignedSlotAllocatorUnitTest,
}

rt::derives!(AlignedSlotAllocatorUnitTestAllocateUnalignedTest, base: AlignedSlotAllocatorUnitTest);

impl AlignedSlotAllocatorUnitTestAllocateUnalignedTest {
    pub unsafe fn test_body(&self) {
        self.allocate_unaligned(1, 0, 1, 2, 4);
        self.allocate_unaligned(1, 1, 2, 2, 4);
        self.allocate(1, 2);
        self.allocate_unaligned(2, 3, 5, 6, 8);
        // Advance to leave 1- and 2- fragments below Size.
        self.allocate(4, 8);
        // allocate_unaligned should allocate at the end, and clear fragments.
        self.allocate_unaligned(0, 12, 12, 12, 12);
    }
}

pub static ALIGNED_SLOT_ALLOCATOR_UNIT_TEST_ALLOCATE_UNALIGNED_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_aligned_slot_allocator_unit_test_allocate_unaligned_test_test_info() {
    *ALIGNED_SLOT_ALLOCATOR_UNIT_TEST_ALLOCATE_UNALIGNED_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"AlignedSlotAllocatorUnitTest".p(), rt::zeroed!(allocator<i8>))).0), c"AllocateUnaligned".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/codegen/aligned-slot-allocator-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 109)).0), get_type_id_aligned_slot_allocator_unit_test(), SuiteApiResolver::<AlignedSlotAllocatorUnitTest>::get_set_up_case_or_suite(c"../../test/unittests/codegen/aligned-slot-allocator-unittest.cc".p(), 109), SuiteApiResolver::<AlignedSlotAllocatorUnitTest>::get_tear_down_case_or_suite(c"../../test/unittests/codegen/aligned-slot-allocator-unittest.cc".p(), 109), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrAlignedSlotAllocatorUnitTestAllocateUnalignedTest>(TestFactoryImpl::<AlignedSlotAllocatorUnitTestAllocateUnalignedTest>::new_aligned_slot_allocator_unit_test_allocate_unaligned_test())).0).release().cast())
    };
}

impl AlignedSlotAllocatorUnitTestAllocateUnalignedTest {
    #[inline]
    pub unsafe fn construct(&self) {
        AlignedSlotAllocatorUnitTest::construct(self);
        self.m().vptr = Ptr::new(rt::table!(ALIGNED_SLOT_ALLOCATOR_UNIT_TEST_ALLOCATE_UNALIGNED_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { AlignedSlotAllocatorUnitTest::destroy(self); }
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
    type_info: ptr::null(),
    slots: AlignedSlotAllocatorUnitTestAllocateUnalignedTestVtable {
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
pub struct AlignedSlotAllocatorUnitTestLargeAllocateUnalignedTest {
    pub base: AlignedSlotAllocatorUnitTest,
}

rt::derives!(AlignedSlotAllocatorUnitTestLargeAllocateUnalignedTest, base: AlignedSlotAllocatorUnitTest);

impl AlignedSlotAllocatorUnitTestLargeAllocateUnalignedTest {
    pub unsafe fn test_body(&self) {
        self.allocate_unaligned(11, 0, 11, 12, 12);
        self.allocate_unaligned(11, 11, 22, 22, 24);
        self.allocate_unaligned(13, 22, 35, 36, 36);
    }
}

pub static ALIGNED_SLOT_ALLOCATOR_UNIT_TEST_LARGE_ALLOCATE_UNALIGNED_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_aligned_slot_allocator_unit_test_large_allocate_unaligned_test_test_info() {
    *ALIGNED_SLOT_ALLOCATOR_UNIT_TEST_LARGE_ALLOCATE_UNALIGNED_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"AlignedSlotAllocatorUnitTest".p(), rt::zeroed!(allocator<i8>))).0), c"LargeAllocateUnaligned".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/codegen/aligned-slot-allocator-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 124)).0), get_type_id_aligned_slot_allocator_unit_test(), SuiteApiResolver::<AlignedSlotAllocatorUnitTest>::get_set_up_case_or_suite(c"../../test/unittests/codegen/aligned-slot-allocator-unittest.cc".p(), 124), SuiteApiResolver::<AlignedSlotAllocatorUnitTest>::get_tear_down_case_or_suite(c"../../test/unittests/codegen/aligned-slot-allocator-unittest.cc".p(), 124), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrAlignedSlotAllocatorUnitTestLargeAllocateUnalignedTest>(TestFactoryImpl::<AlignedSlotAllocatorUnitTestLargeAllocateUnalignedTest>::new_aligned_slot_allocator_unit_test_large_allocate_unaligned_test())).0).release().cast())
    };
}

impl AlignedSlotAllocatorUnitTestLargeAllocateUnalignedTest {
    #[inline]
    pub unsafe fn construct(&self) {
        AlignedSlotAllocatorUnitTest::construct(self);
        self.m().vptr = Ptr::new(rt::table!(ALIGNED_SLOT_ALLOCATOR_UNIT_TEST_LARGE_ALLOCATE_UNALIGNED_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { AlignedSlotAllocatorUnitTest::destroy(self); }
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
    type_info: ptr::null(),
    slots: AlignedSlotAllocatorUnitTestLargeAllocateUnalignedTestVtable {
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
pub struct AlignedSlotAllocatorUnitTestSizeTest {
    pub base: AlignedSlotAllocatorUnitTest,
}

rt::derives!(AlignedSlotAllocatorUnitTestSizeTest, base: AlignedSlotAllocatorUnitTest);

impl AlignedSlotAllocatorUnitTestSizeTest {
    pub unsafe fn test_body(&self) {
        self.allocator.allocate(1);
        expect_eq!(
            Ptr::to(&mut 1),
            Ptr::to(&mut self.allocator.size()),
            i32,
            i32,
            c"1",
            c"allocator_.Size()",
            c"../../test/unittests/codegen/aligned-slot-allocator-unittest.cc",
            132
        );
        // Allocate 2, leaving a fragment at 1. Size should be at 4.
        self.allocator.allocate(2);
        expect_eq!(
            Ptr::to(&mut 4),
            Ptr::to(&mut self.allocator.size()),
            i32,
            i32,
            c"4",
            c"allocator_.Size()",
            c"../../test/unittests/codegen/aligned-slot-allocator-unittest.cc",
            135
        );
        // Allocate should consume fragment.
        expect_eq!(
            Ptr::to(&mut 1),
            Ptr::to(&mut self.allocator.allocate(1)),
            i32,
            i32,
            c"1",
            c"allocator_.Allocate(1)",
            c"../../test/unittests/codegen/aligned-slot-allocator-unittest.cc",
            137
        );
        // Size should still be 4.
        expect_eq_2!(
            Ptr::to(&mut 4),
            Ptr::to(&mut self.allocator.size()),
            i32,
            i32,
            c"4",
            c"allocator_.Size()",
            c"../../test/unittests/codegen/aligned-slot-allocator-unittest.cc",
            139
        );
    }
}

pub static ALIGNED_SLOT_ALLOCATOR_UNIT_TEST_SIZE_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_aligned_slot_allocator_unit_test_size_test_test_info() {
    *ALIGNED_SLOT_ALLOCATOR_UNIT_TEST_SIZE_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"AlignedSlotAllocatorUnitTest".p(), rt::zeroed!(allocator<i8>))).0), c"Size".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/codegen/aligned-slot-allocator-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 130)).0), get_type_id_aligned_slot_allocator_unit_test(), SuiteApiResolver::<AlignedSlotAllocatorUnitTest>::get_set_up_case_or_suite(c"../../test/unittests/codegen/aligned-slot-allocator-unittest.cc".p(), 130), SuiteApiResolver::<AlignedSlotAllocatorUnitTest>::get_tear_down_case_or_suite(c"../../test/unittests/codegen/aligned-slot-allocator-unittest.cc".p(), 130), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrAlignedSlotAllocatorUnitTestSizeTest>(TestFactoryImpl::<AlignedSlotAllocatorUnitTestSizeTest>::new_aligned_slot_allocator_unit_test_size_test())).0).release().cast())
    };
}

impl AlignedSlotAllocatorUnitTestSizeTest {
    #[inline]
    pub unsafe fn construct(&self) {
        AlignedSlotAllocatorUnitTest::construct(self);
        self.m().vptr = Ptr::new(rt::table!(ALIGNED_SLOT_ALLOCATOR_UNIT_TEST_SIZE_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { AlignedSlotAllocatorUnitTest::destroy(self); }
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
    type_info: ptr::null(),
    slots: AlignedSlotAllocatorUnitTestSizeTestVtable {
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
pub struct AlignedSlotAllocatorUnitTestAlignTest {
    pub base: AlignedSlotAllocatorUnitTest,
}

rt::derives!(AlignedSlotAllocatorUnitTestAlignTest, base: AlignedSlotAllocatorUnitTest);

impl AlignedSlotAllocatorUnitTestAlignTest {
    pub unsafe fn test_body(&self) {
        expect_eq!(
            Ptr::to(&mut 0),
            Ptr::to(&mut self.allocator.align(1)),
            i32,
            i32,
            c"0",
            c"allocator_.Align(1)",
            c"../../test/unittests/codegen/aligned-slot-allocator-unittest.cc",
            143
        );
        expect_eq!(
            Ptr::to(&mut 0),
            Ptr::to(&mut self.allocator.size()),
            i32,
            i32,
            c"0",
            c"allocator_.Size()",
            c"../../test/unittests/codegen/aligned-slot-allocator-unittest.cc",
            144
        );
        // Allocate 1 to become misaligned.
        self.allocate(1, 0);
        // 4-align.
        expect_eq!(
            Ptr::to(&mut 3),
            Ptr::to(&mut self.allocator.align(4)),
            i32,
            i32,
            c"3",
            c"allocator_.Align(4)",
            c"../../test/unittests/codegen/aligned-slot-allocator-unittest.cc",
            150
        );
        expect_eq!(
            Ptr::to(&mut 4),
            Ptr::to(&mut self.allocator.next_slot(1)),
            i32,
            i32,
            c"4",
            c"allocator_.NextSlot(1)",
            c"../../test/unittests/codegen/aligned-slot-allocator-unittest.cc",
            151
        );
        expect_eq!(
            Ptr::to(&mut 4),
            Ptr::to(&mut self.allocator.next_slot(2)),
            i32,
            i32,
            c"4",
            c"allocator_.NextSlot(2)",
            c"../../test/unittests/codegen/aligned-slot-allocator-unittest.cc",
            152
        );
        expect_eq!(
            Ptr::to(&mut 4),
            Ptr::to(&mut self.allocator.next_slot(4)),
            i32,
            i32,
            c"4",
            c"allocator_.NextSlot(4)",
            c"../../test/unittests/codegen/aligned-slot-allocator-unittest.cc",
            153
        );
        expect_eq!(
            Ptr::to(&mut 4),
            Ptr::to(&mut self.allocator.size()),
            i32,
            i32,
            c"4",
            c"allocator_.Size()",
            c"../../test/unittests/codegen/aligned-slot-allocator-unittest.cc",
            154
        );
        // Allocate 2 to become misaligned.
        self.allocate(2, 4);
        // 4-align.
        expect_eq!(
            Ptr::to(&mut 2),
            Ptr::to(&mut self.allocator.align(4)),
            i32,
            i32,
            c"2",
            c"allocator_.Align(4)",
            c"../../test/unittests/codegen/aligned-slot-allocator-unittest.cc",
            160
        );
        expect_eq!(
            Ptr::to(&mut 8),
            Ptr::to(&mut self.allocator.next_slot(1)),
            i32,
            i32,
            c"8",
            c"allocator_.NextSlot(1)",
            c"../../test/unittests/codegen/aligned-slot-allocator-unittest.cc",
            161
        );
        expect_eq!(
            Ptr::to(&mut 8),
            Ptr::to(&mut self.allocator.next_slot(2)),
            i32,
            i32,
            c"8",
            c"allocator_.NextSlot(2)",
            c"../../test/unittests/codegen/aligned-slot-allocator-unittest.cc",
            162
        );
        expect_eq!(
            Ptr::to(&mut 8),
            Ptr::to(&mut self.allocator.next_slot(4)),
            i32,
            i32,
            c"8",
            c"allocator_.NextSlot(4)",
            c"../../test/unittests/codegen/aligned-slot-allocator-unittest.cc",
            163
        );
        expect_eq!(
            Ptr::to(&mut 8),
            Ptr::to(&mut self.allocator.size()),
            i32,
            i32,
            c"8",
            c"allocator_.Size()",
            c"../../test/unittests/codegen/aligned-slot-allocator-unittest.cc",
            164
        );
        // No change when we're already aligned.
        expect_eq!(
            Ptr::to(&mut 0),
            Ptr::to(&mut self.allocator.align(2)),
            i32,
            i32,
            c"0",
            c"allocator_.Align(2)",
            c"../../test/unittests/codegen/aligned-slot-allocator-unittest.cc",
            167
        );
        expect_eq!(
            Ptr::to(&mut 8),
            Ptr::to(&mut self.allocator.next_slot(1)),
            i32,
            i32,
            c"8",
            c"allocator_.NextSlot(1)",
            c"../../test/unittests/codegen/aligned-slot-allocator-unittest.cc",
            168
        );
        expect_eq!(
            Ptr::to(&mut 8),
            Ptr::to(&mut self.allocator.next_slot(2)),
            i32,
            i32,
            c"8",
            c"allocator_.NextSlot(2)",
            c"../../test/unittests/codegen/aligned-slot-allocator-unittest.cc",
            169
        );
        expect_eq!(
            Ptr::to(&mut 8),
            Ptr::to(&mut self.allocator.next_slot(4)),
            i32,
            i32,
            c"8",
            c"allocator_.NextSlot(4)",
            c"../../test/unittests/codegen/aligned-slot-allocator-unittest.cc",
            170
        );
        expect_eq_2!(
            Ptr::to(&mut 8),
            Ptr::to(&mut self.allocator.size()),
            i32,
            i32,
            c"8",
            c"allocator_.Size()",
            c"../../test/unittests/codegen/aligned-slot-allocator-unittest.cc",
            171
        );
    }
}

pub static ALIGNED_SLOT_ALLOCATOR_UNIT_TEST_ALIGN_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_aligned_slot_allocator_unit_test_align_test_test_info() {
    *ALIGNED_SLOT_ALLOCATOR_UNIT_TEST_ALIGN_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"AlignedSlotAllocatorUnitTest".p(), rt::zeroed!(allocator<i8>))).0), c"Align".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/codegen/aligned-slot-allocator-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 142)).0), get_type_id_aligned_slot_allocator_unit_test(), SuiteApiResolver::<AlignedSlotAllocatorUnitTest>::get_set_up_case_or_suite(c"../../test/unittests/codegen/aligned-slot-allocator-unittest.cc".p(), 142), SuiteApiResolver::<AlignedSlotAllocatorUnitTest>::get_tear_down_case_or_suite(c"../../test/unittests/codegen/aligned-slot-allocator-unittest.cc".p(), 142), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrAlignedSlotAllocatorUnitTestAlignTest>(TestFactoryImpl::<AlignedSlotAllocatorUnitTestAlignTest>::new_aligned_slot_allocator_unit_test_align_test())).0).release().cast())
    };
}

impl AlignedSlotAllocatorUnitTestAlignTest {
    #[inline]
    pub unsafe fn construct(&self) {
        AlignedSlotAllocatorUnitTest::construct(self);
        self.m().vptr = Ptr::new(rt::table!(ALIGNED_SLOT_ALLOCATOR_UNIT_TEST_ALIGN_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { AlignedSlotAllocatorUnitTest::destroy(self); }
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
    type_info: ptr::null(),
    slots: AlignedSlotAllocatorUnitTestAlignTestVtable {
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
