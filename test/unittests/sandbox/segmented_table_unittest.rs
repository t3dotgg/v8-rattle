// Copyright 2026 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/sandbox/segmented-table-unittest.cc

use std::ptr;
use crate::include::v8_internal::NULL_ADDRESS_STATIC;
use crate::lib::memory::{
    UniquePtrSegmentedTableBaseDeathTestAccessAfterTearDownCrashesTest,
    UniquePtrSegmentedTableBaseDeathTestAccessFreedSegmentWithOtherActiveSegmentsCrashesTest,
    UniquePtrSegmentedTableBaseDeathTestAllocateReadOnlySegmentBeyondLimitCrashesTest,
    UniquePtrSegmentedTableBaseDeathTestReadFromFreedSegmentAtEndCrashesTest,
    UniquePtrSegmentedTableBaseDeathTestReadFromFreedSegmentCrashesTest,
    UniquePtrSegmentedTableBaseDeathTestReadFromFreedSegmentInMiddleCrashesTest,
    UniquePtrSegmentedTableBaseDeathTestWriteAfterUnsealScopeExitCrashesTest,
    UniquePtrSegmentedTableBaseDeathTestWriteToFreedSegmentCrashesTest,
    UniquePtrSegmentedTableBaseDeathTestWriteToSealedReadOnlySegmentCrashesTest,
    UniquePtrSegmentedTableBaseTestAllocateAndFreeSegmentTest,
    UniquePtrSegmentedTableBaseTestAllocateMultipleSegmentsTest,
    UniquePtrSegmentedTableBaseTestInitializationAndTearDownTest,
    UniquePtrSegmentedTableBaseTestNewSegmentsAreZeroFilledTest, UniquePtrSegmentedTableBaseTestReadOnlySegmentsTest,
    UniquePtrSegmentedTableBaseTestSegmentBasePropertiesTest,
    UniquePtrSegmentedTableBaseTestUnsealReadOnlySegmentsScopeTest, allocator, default_delete, make_unique, unique_ptr,
};
use crate::lib::set::SetU32Allocator;
use crate::lib::string::string;
use crate::lib::vector::vector;
use crate::src::sandbox::segmented_table::{
    SEGMENT_SIZE_STATIC, SegmentedTableBase, SegmentedTableBaseSegmentBase, UnsealReadOnlySegmentScope,
};
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::gtest::{
    cmp_helper_ge_u32_usize, cmp_helper_lt_segment_base, cmp_helper_lt_usize_u32, cmp_helper_ne_segment_base,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    AssertHelper, Test, TestInfo, TestSetupShouldBeSpelledSetUp, assert_eq_2, assert_true, expect_eq, expect_eq_2,
    expect_eq_3, expect_false, expect_false_2, expect_ne_3, expect_true,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::AssertionResult;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_matchers::MatcherString;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_test_part::TestPartResultType;
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_death_test_internal::{
    DeathTest, DeathTestAbortReason, ReturnSentinel, TestRole, make_death_test_matcher,
};
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, SuiteApiResolver, TestFactoryImpl,
};
use crate::third_party::googletest::src::googletest::src::gtest::{
    always_true, get_test_type_id, make_and_register_test_info,
};
use crate::third_party::googletest::src::googletest::src::gtest_death_test::{
    DeathTestImpl, ForkingDeathTest, exited_unsuccessfully,
};
use rt::{Place as _, Ptr, Text as _};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TestSegmentedTable {
    pub base: SegmentedTableBase,
}

rt::derives!(TestSegmentedTable, base: SegmentedTableBase);

impl TestSegmentedTable {
    #[inline]
    pub unsafe fn new() -> Self { Self { base: SegmentedTableBase::new() } }

    #[inline]
    pub unsafe fn destroy(&self) {
        if self.is_initialized() {
            self.tear_down();
        }
    }
}

impl rt::Destroy for TestSegmentedTable {
    #[inline(always)]
    unsafe fn destroy(this: *mut TestSegmentedTable) { TestSegmentedTable::destroy(&*this) }
}

#[inline(never)]
pub unsafe fn read_memory(addr: usize) -> u8 { rt::load_volatile(Ptr::new(addr as *mut u8)) }

#[inline(never)]
pub unsafe fn write_memory(addr: usize, value: u8) { rt::store_volatile(Ptr::new(addr as *mut u8), value); }

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SegmentedTableBaseTestSegmentBasePropertiesTest {
    pub base: Test,
}

rt::derives!(SegmentedTableBaseTestSegmentBasePropertiesTest, base: Test);

impl SegmentedTableBaseTestSegmentBasePropertiesTest {
    pub unsafe fn test_body(&self) {
        let seg0 = SegmentedTableBaseSegmentBase::at(0);
        expect_eq_3!(
            Ptr::to(&mut 0),
            Ptr::to(&mut seg0.number()),
            c"0u",
            c"seg0.number()",
            c"../../test/unittests/sandbox/segmented-table-unittest.cc",
            59
        );
        expect_eq_3!(
            Ptr::to(&mut 0),
            Ptr::to(&mut seg0.offset()),
            c"0u",
            c"seg0.offset()",
            c"../../test/unittests/sandbox/segmented-table-unittest.cc",
            60
        );
        let seg1 = SegmentedTableBaseSegmentBase::at(SegmentedTableBase::SEGMENT_SIZE as u32);
        expect_eq_3!(
            Ptr::to(&mut 1),
            Ptr::to(&mut seg1.number()),
            c"1u",
            c"seg1.number()",
            c"../../test/unittests/sandbox/segmented-table-unittest.cc",
            64
        );
        expect_eq!(
            SEGMENT_SIZE_STATIC.p(),
            Ptr::to(&mut seg1.offset()),
            usize,
            u32,
            c"TestSegmentedTable::kSegmentSize",
            c"seg1.offset()",
            c"../../test/unittests/sandbox/segmented-table-unittest.cc",
            65
        );
        let seg3 = SegmentedTableBaseSegmentBase::at((3 * SegmentedTableBase::SEGMENT_SIZE) as u32);
        expect_eq_3!(
            Ptr::to(&mut 3),
            Ptr::to(&mut seg3.number()),
            c"3u",
            c"seg3.number()",
            c"../../test/unittests/sandbox/segmented-table-unittest.cc",
            69
        );
        expect_eq!(
            Ptr::to(&mut (3 * SegmentedTableBase::SEGMENT_SIZE)),
            Ptr::to(&mut seg3.offset()),
            usize,
            u32,
            c"3 * TestSegmentedTable::kSegmentSize",
            c"seg3.offset()",
            c"../../test/unittests/sandbox/segmented-table-unittest.cc",
            70
        );
        expect_eq!(
            seg0.p(),
            seg0.p(),
            SegmentedTableBaseSegmentBase,
            SegmentedTableBaseSegmentBase,
            c"seg0",
            c"seg0",
            c"../../test/unittests/sandbox/segmented-table-unittest.cc",
            72
        );
        {
            rt::object!(AssertionResult, mut gtest_ar = cmp_helper_ne_segment_base(c"seg0".p(), c"seg1".p(), seg0.p(), seg1.p()));
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/sandbox/segmented-table-unittest.cc".p(),
                        73,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        {
            rt::object!(AssertionResult, mut gtest_ar = cmp_helper_lt_segment_base(c"seg0".p(), c"seg1".p(), seg0.p(), seg1.p()));
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/sandbox/segmented-table-unittest.cc".p(),
                        74,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        expect_false!(seg1.lt(seg0), c"../../test/unittests/sandbox/segmented-table-unittest.cc", c"seg1 < seg0", 75);
        expect_false_2!(seg0.lt(seg0), c"../../test/unittests/sandbox/segmented-table-unittest.cc", c"seg0 < seg0", 76);
    }
}

pub static TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_test_info() {
    *TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"SegmentedTableBaseTest".p(), rt::zeroed!(allocator<i8>))).0), c"SegmentBaseProperties".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/sandbox/segmented-table-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 57)).0), get_test_type_id(), SuiteApiResolver::<Test>::get_set_up_case_or_suite(c"../../test/unittests/sandbox/segmented-table-unittest.cc".p(), 57), SuiteApiResolver::<Test>::get_tear_down_case_or_suite(c"../../test/unittests/sandbox/segmented-table-unittest.cc".p(), 57), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrSegmentedTableBaseTestSegmentBasePropertiesTest>(TestFactoryImpl::<SegmentedTableBaseTestSegmentBasePropertiesTest>::new_segmented_table_base_test_segment_base_properties_test())).0).release().cast())
    };
}

impl SegmentedTableBaseTestSegmentBasePropertiesTest {
    #[inline]
    pub unsafe fn construct(&self) {
        Test::construct(self);
        self.m().vptr = Ptr::new(rt::table!(SEGMENTED_TABLE_BASE_TEST_SEGMENT_BASE_PROPERTIES_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { Test::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SegmentedTableBaseTestSegmentBasePropertiesTestVtable {
    pub destroy: unsafe fn(*mut SegmentedTableBaseTestSegmentBasePropertiesTest),
    pub delete: unsafe fn(*mut SegmentedTableBaseTestSegmentBasePropertiesTest),
    pub set_up: unsafe fn(*mut SegmentedTableBaseTestSegmentBasePropertiesTest),
    pub tear_down: unsafe fn(*mut SegmentedTableBaseTestSegmentBasePropertiesTest),
    pub test_body: unsafe fn(*mut SegmentedTableBaseTestSegmentBasePropertiesTest),
    pub setup: unsafe fn(*mut SegmentedTableBaseTestSegmentBasePropertiesTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static SEGMENTED_TABLE_BASE_TEST_SEGMENT_BASE_PROPERTIES_TEST_VTABLE: rt::Const<(
    rt::VTable<SegmentedTableBaseTestSegmentBasePropertiesTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: SegmentedTableBaseTestSegmentBasePropertiesTestVtable {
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
pub struct SegmentedTableBaseTestInitializationAndTearDownTest {
    pub base: Test,
}

rt::derives!(SegmentedTableBaseTestInitializationAndTearDownTest, base: Test);

impl SegmentedTableBaseTestInitializationAndTearDownTest {
    pub unsafe fn test_body(&self) {
        rt::scoped!(TestSegmentedTable, table = TestSegmentedTable::new());
        expect_false!(
            table.is_initialized(),
            c"../../test/unittests/sandbox/segmented-table-unittest.cc",
            c"table.is_initialized()",
            81
        );
        expect_eq!(
            Ptr::to(&mut 0),
            Ptr::to(&mut SegmentedTableBase::base_offset()),
            u32,
            usize,
            c"0u",
            c"TestSegmentedTable::BaseOffset()",
            c"../../test/unittests/sandbox/segmented-table-unittest.cc",
            82
        );
        let reservation_size: usize = 4 * SegmentedTableBase::SEGMENT_SIZE;
        table.initialize(reservation_size, 0, false);
        expect_true!(
            table.is_initialized(),
            c"../../test/unittests/sandbox/segmented-table-unittest.cc",
            c"table.is_initialized()",
            86
        );
        expect_ne_3!(
            NULL_ADDRESS_STATIC.p(),
            Ptr::to(&mut table.base()),
            c"kNullAddress",
            c"table.base()",
            c"../../test/unittests/sandbox/segmented-table-unittest.cc",
            88
        );
        table.tear_down();
        expect_false!(
            table.is_initialized(),
            c"../../test/unittests/sandbox/segmented-table-unittest.cc",
            c"table.is_initialized()",
            94
        );
        // Can be re-initialized after tear_down.
        table.initialize(reservation_size, 0, false);
        expect_true!(
            table.is_initialized(),
            c"../../test/unittests/sandbox/segmented-table-unittest.cc",
            c"table.is_initialized()",
            98
        );
        expect_ne_3!(
            NULL_ADDRESS_STATIC.p(),
            Ptr::to(&mut table.base()),
            c"kNullAddress",
            c"table.base()",
            c"../../test/unittests/sandbox/segmented-table-unittest.cc",
            100
        );
        table.tear_down();
        expect_false_2!(
            table.is_initialized(),
            c"../../test/unittests/sandbox/segmented-table-unittest.cc",
            c"table.is_initialized()",
            105
        );
    }
}

pub static SEGMENTED_TABLE_BASE_TEST_INITIALIZATION_AND_TEAR_DOWN_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_segmented_table_base_test_initialization_and_tear_down_test_test_info() {
    *SEGMENTED_TABLE_BASE_TEST_INITIALIZATION_AND_TEAR_DOWN_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"SegmentedTableBaseTest".p(), rt::zeroed!(allocator<i8>))).0), c"InitializationAndTearDown".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/sandbox/segmented-table-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 79)).0), get_test_type_id(), SuiteApiResolver::<Test>::get_set_up_case_or_suite(c"../../test/unittests/sandbox/segmented-table-unittest.cc".p(), 79), SuiteApiResolver::<Test>::get_tear_down_case_or_suite(c"../../test/unittests/sandbox/segmented-table-unittest.cc".p(), 79), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrSegmentedTableBaseTestInitializationAndTearDownTest>(TestFactoryImpl::<SegmentedTableBaseTestInitializationAndTearDownTest>::new_segmented_table_base_test_initialization_and_tear_down_test())).0).release().cast())
    };
}

impl SegmentedTableBaseTestInitializationAndTearDownTest {
    #[inline]
    pub unsafe fn construct(&self) {
        Test::construct(self);
        self.m().vptr = Ptr::new(rt::table!(SEGMENTED_TABLE_BASE_TEST_INITIALIZATION_AND_TEAR_DOWN_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { Test::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SegmentedTableBaseTestInitializationAndTearDownTestVtable {
    pub destroy: unsafe fn(*mut SegmentedTableBaseTestInitializationAndTearDownTest),
    pub delete: unsafe fn(*mut SegmentedTableBaseTestInitializationAndTearDownTest),
    pub set_up: unsafe fn(*mut SegmentedTableBaseTestInitializationAndTearDownTest),
    pub tear_down: unsafe fn(*mut SegmentedTableBaseTestInitializationAndTearDownTest),
    pub test_body: unsafe fn(*mut SegmentedTableBaseTestInitializationAndTearDownTest),
    pub setup:
        unsafe fn(*mut SegmentedTableBaseTestInitializationAndTearDownTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static SEGMENTED_TABLE_BASE_TEST_INITIALIZATION_AND_TEAR_DOWN_TEST_VTABLE: rt::Const<(
    rt::VTable<SegmentedTableBaseTestInitializationAndTearDownTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: SegmentedTableBaseTestInitializationAndTearDownTestVtable {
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
pub struct SegmentedTableBaseTestAllocateAndFreeSegmentTest {
    pub base: Test,
}

rt::derives!(SegmentedTableBaseTestAllocateAndFreeSegmentTest, base: Test);

impl SegmentedTableBaseTestAllocateAndFreeSegmentTest {
    pub unsafe fn test_body(&self) {
        rt::scoped!(TestSegmentedTable, table = TestSegmentedTable::new());
        let reservation_size: usize = 4 * SegmentedTableBase::SEGMENT_SIZE;
        table.initialize(reservation_size, 0, false);
        let segment_opt = table.try_allocate_segment();
        assert_true!(
            segment_opt.base.base.base.base.base.has_value(),
            c"../../test/unittests/sandbox/segmented-table-unittest.cc",
            c"segment_opt.has_value()",
            114
        );
        let segment = *segment_opt.deref_mut();
        expect_eq!(
            Ptr::to(&mut segment.offset()),
            Ptr::to(&mut (segment.number() as usize * SegmentedTableBase::SEGMENT_SIZE)),
            u32,
            usize,
            c"segment.offset()",
            c"segment.number() * TestSegmentedTable::kSegmentSize",
            c"../../test/unittests/sandbox/segmented-table-unittest.cc",
            117
        );
        {
            rt::object!(AssertionResult, mut gtest_ar = cmp_helper_lt_usize_u32(c"segment.offset()".p(), c"kReservationSize".p(), Ptr::to(&mut segment.offset()), reservation_size.p()));
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/sandbox/segmented-table-unittest.cc".p(),
                        119,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        let base_addr = table.base().wrapping_add(segment.offset() as usize);
        write_memory(base_addr, 0xAA);
        write_memory(base_addr.wrapping_add(SegmentedTableBase::SEGMENT_SIZE / 2), 0xBB);
        write_memory(base_addr.wrapping_add(SegmentedTableBase::SEGMENT_SIZE).wrapping_sub(1), 0xCC);
        expect_eq!(
            Ptr::to(&mut 0xAA),
            Ptr::to(&mut read_memory(base_addr)),
            i32,
            u8,
            c"0xAA",
            c"ReadMemory(base_addr)",
            c"../../test/unittests/sandbox/segmented-table-unittest.cc",
            127
        );
        expect_eq!(
            Ptr::to(&mut 0xBB),
            Ptr::to(&mut read_memory(base_addr.wrapping_add(SegmentedTableBase::SEGMENT_SIZE / 2))),
            i32,
            u8,
            c"0xBB",
            c"ReadMemory(base_addr + TestSegmentedTable::kSegmentSize / 2)",
            c"../../test/unittests/sandbox/segmented-table-unittest.cc",
            128
        );
        expect_eq!(
            Ptr::to(&mut 0xCC),
            Ptr::to(&mut read_memory(base_addr.wrapping_add(SegmentedTableBase::SEGMENT_SIZE).wrapping_sub(1))),
            i32,
            u8,
            c"0xCC",
            c"ReadMemory(base_addr + TestSegmentedTable::kSegmentSize - 1)",
            c"../../test/unittests/sandbox/segmented-table-unittest.cc",
            129
        );
        table.free_table_segment(segment);
    }
}

pub static SEGMENTED_TABLE_BASE_TEST_ALLOCATE_AND_FREE_SEGMENT_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_segmented_table_base_test_allocate_and_free_segment_test_test_info() {
    *SEGMENTED_TABLE_BASE_TEST_ALLOCATE_AND_FREE_SEGMENT_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"SegmentedTableBaseTest".p(), rt::zeroed!(allocator<i8>))).0), c"AllocateAndFreeSegment".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/sandbox/segmented-table-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 108)).0), get_test_type_id(), SuiteApiResolver::<Test>::get_set_up_case_or_suite(c"../../test/unittests/sandbox/segmented-table-unittest.cc".p(), 108), SuiteApiResolver::<Test>::get_tear_down_case_or_suite(c"../../test/unittests/sandbox/segmented-table-unittest.cc".p(), 108), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrSegmentedTableBaseTestAllocateAndFreeSegmentTest>(TestFactoryImpl::<SegmentedTableBaseTestAllocateAndFreeSegmentTest>::new_segmented_table_base_test_allocate_and_free_segment_test())).0).release().cast())
    };
}

impl SegmentedTableBaseTestAllocateAndFreeSegmentTest {
    #[inline]
    pub unsafe fn construct(&self) {
        Test::construct(self);
        self.m().vptr = Ptr::new(rt::table!(SEGMENTED_TABLE_BASE_TEST_ALLOCATE_AND_FREE_SEGMENT_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { Test::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SegmentedTableBaseTestAllocateAndFreeSegmentTestVtable {
    pub destroy: unsafe fn(*mut SegmentedTableBaseTestAllocateAndFreeSegmentTest),
    pub delete: unsafe fn(*mut SegmentedTableBaseTestAllocateAndFreeSegmentTest),
    pub set_up: unsafe fn(*mut SegmentedTableBaseTestAllocateAndFreeSegmentTest),
    pub tear_down: unsafe fn(*mut SegmentedTableBaseTestAllocateAndFreeSegmentTest),
    pub test_body: unsafe fn(*mut SegmentedTableBaseTestAllocateAndFreeSegmentTest),
    pub setup: unsafe fn(*mut SegmentedTableBaseTestAllocateAndFreeSegmentTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static SEGMENTED_TABLE_BASE_TEST_ALLOCATE_AND_FREE_SEGMENT_TEST_VTABLE: rt::Const<(
    rt::VTable<SegmentedTableBaseTestAllocateAndFreeSegmentTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: SegmentedTableBaseTestAllocateAndFreeSegmentTestVtable {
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
pub struct SegmentedTableBaseTestAllocateMultipleSegmentsTest {
    pub base: Test,
}

rt::derives!(SegmentedTableBaseTestAllocateMultipleSegmentsTest, base: Test);

impl SegmentedTableBaseTestAllocateMultipleSegmentsTest {
    pub unsafe fn test_body(&self) {
        rt::scoped!(TestSegmentedTable, table = TestSegmentedTable::new());
        let num_segments: usize = 4;
        let reservation_size: usize = 4 * SegmentedTableBase::SEGMENT_SIZE;
        table.initialize(reservation_size, 0, false);
        rt::scoped!(vector<SegmentedTableBaseSegmentBase, allocator<SegmentedTableBaseSegmentBase>>, segments = vector::<SegmentedTableBaseSegmentBase, allocator<SegmentedTableBaseSegmentBase>>::new());
        for _ in 0..num_segments {
            let seg = table.try_allocate_segment();
            assert_true!(
                seg.base.base.base.base.base.has_value(),
                c"../../test/unittests/sandbox/segmented-table-unittest.cc",
                c"seg.has_value()",
                144
            );
            segments.push_back_copy(*seg.deref_mut());
        }
        rt::object!(numbers = SetU32Allocator::construct());
        for s in rt::each(segments.begin_mut().__i, segments.end_mut().__i) {
            expect_true!(
                numbers.insert(Ptr::to(&mut s.number())).second,
                c"../../test/unittests/sandbox/segmented-table-unittest.cc",
                c"numbers.insert(s.number()).second",
                150
            );
            let addr = table.base().wrapping_add((*s).offset() as usize);
            write_memory(addr, s.number() as u8);
        }
        for s in rt::each(segments.begin_mut().__i, segments.end_mut().__i) {
            let addr = table.base().wrapping_add((*s).offset() as usize);
            expect_eq_2!(
                Ptr::to(&mut (s.number() as u8)),
                Ptr::to(&mut read_memory(addr)),
                u8,
                u8,
                c"static_cast<uint8_t>(s.number())",
                c"ReadMemory(addr)",
                c"../../test/unittests/sandbox/segmented-table-unittest.cc",
                157
            );
        }
        // On 64-bit with a fixed contiguous subspace, the reservation is full.
        expect_false!(
            table.try_allocate_segment().base.base.base.base.base.has_value(),
            c"../../test/unittests/sandbox/segmented-table-unittest.cc",
            c"table.TryAllocateSegment().has_value()",
            162
        );
        // Free one segment and reallocate into the newly available slot.
        table.free_table_segment(*segments.index_mut(0));
        let new_seg = table.try_allocate_segment();
        assert_true!(
            new_seg.base.base.base.base.base.has_value(),
            c"../../test/unittests/sandbox/segmented-table-unittest.cc",
            c"new_seg.has_value()",
            166
        );
        expect_eq!(
            segments.index_mut(0),
            new_seg.deref_mut(),
            SegmentedTableBaseSegmentBase,
            SegmentedTableBaseSegmentBase,
            c"segments[0]",
            c"*new_seg",
            c"../../test/unittests/sandbox/segmented-table-unittest.cc",
            167
        );
        for s in rt::each(segments.begin_mut().__i, segments.end_mut().__i) {
            table.free_table_segment(*s);
        }
    }
}

pub static SEGMENTED_TABLE_BASE_TEST_ALLOCATE_MULTIPLE_SEGMENTS_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_segmented_table_base_test_allocate_multiple_segments_test_test_info() {
    *SEGMENTED_TABLE_BASE_TEST_ALLOCATE_MULTIPLE_SEGMENTS_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"SegmentedTableBaseTest".p(), rt::zeroed!(allocator<i8>))).0), c"AllocateMultipleSegments".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/sandbox/segmented-table-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 134)).0), get_test_type_id(), SuiteApiResolver::<Test>::get_set_up_case_or_suite(c"../../test/unittests/sandbox/segmented-table-unittest.cc".p(), 134), SuiteApiResolver::<Test>::get_tear_down_case_or_suite(c"../../test/unittests/sandbox/segmented-table-unittest.cc".p(), 134), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrSegmentedTableBaseTestAllocateMultipleSegmentsTest>(TestFactoryImpl::<SegmentedTableBaseTestAllocateMultipleSegmentsTest>::new_segmented_table_base_test_allocate_multiple_segments_test())).0).release().cast())
    };
}

impl SegmentedTableBaseTestAllocateMultipleSegmentsTest {
    #[inline]
    pub unsafe fn construct(&self) {
        Test::construct(self);
        self.m().vptr = Ptr::new(rt::table!(SEGMENTED_TABLE_BASE_TEST_ALLOCATE_MULTIPLE_SEGMENTS_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { Test::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SegmentedTableBaseTestAllocateMultipleSegmentsTestVtable {
    pub destroy: unsafe fn(*mut SegmentedTableBaseTestAllocateMultipleSegmentsTest),
    pub delete: unsafe fn(*mut SegmentedTableBaseTestAllocateMultipleSegmentsTest),
    pub set_up: unsafe fn(*mut SegmentedTableBaseTestAllocateMultipleSegmentsTest),
    pub tear_down: unsafe fn(*mut SegmentedTableBaseTestAllocateMultipleSegmentsTest),
    pub test_body: unsafe fn(*mut SegmentedTableBaseTestAllocateMultipleSegmentsTest),
    pub setup: unsafe fn(*mut SegmentedTableBaseTestAllocateMultipleSegmentsTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static SEGMENTED_TABLE_BASE_TEST_ALLOCATE_MULTIPLE_SEGMENTS_TEST_VTABLE: rt::Const<(
    rt::VTable<SegmentedTableBaseTestAllocateMultipleSegmentsTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: SegmentedTableBaseTestAllocateMultipleSegmentsTestVtable {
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

/// ExternalEntityTable doesn't initialize new segments, so their memory must be
/// zero-filled, also where another segment was before.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct SegmentedTableBaseTestNewSegmentsAreZeroFilledTest {
    pub base: Test,
}

rt::derives!(SegmentedTableBaseTestNewSegmentsAreZeroFilledTest, base: Test);

impl SegmentedTableBaseTestNewSegmentsAreZeroFilledTest {
    pub unsafe fn test_body(&self) {
        rt::scoped!(TestSegmentedTable, table = TestSegmentedTable::new());
        let num_segments: usize = 4;
        table.initialize(4 * SegmentedTableBase::SEGMENT_SIZE, 0, false);
        for _ in 0..3i32 {
            rt::scoped!(vector<SegmentedTableBaseSegmentBase, allocator<SegmentedTableBaseSegmentBase>>, segments = vector::<SegmentedTableBaseSegmentBase, allocator<SegmentedTableBaseSegmentBase>>::new());
            for _ in 0..num_segments {
                let segment = table.try_allocate_segment();
                assert_true!(
                    segment.base.base.base.base.base.has_value(),
                    c"../../test/unittests/sandbox/segmented-table-unittest.cc",
                    c"segment.has_value()",
                    189
                );
                let start = table.base().wrapping_add((*segment.arrow_mut_2()).offset() as usize);
                for k in 0..SegmentedTableBase::SEGMENT_SIZE {
                    assert_eq_2!(
                        Ptr::to(&mut 0),
                        Ptr::to(&mut read_memory(start.wrapping_add(k))),
                        i32,
                        u8,
                        c"0",
                        c"ReadMemory(start + k)",
                        c"../../test/unittests/sandbox/segmented-table-unittest.cc",
                        192
                    );
                }
                rt::memset_inline(Ptr::new(start as *mut rt::c_void), 0xAAi32, SegmentedTableBase::SEGMENT_SIZE);
                segments.push_back_copy(*segment.deref_mut());
            }
            for segment in rt::values(segments.begin_mut().__i, segments.end_mut().__i) {
                table.free_table_segment(segment);
            }
        }
    }
}

pub static SEGMENTED_TABLE_BASE_TEST_NEW_SEGMENTS_ARE_ZERO_FILLED_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_segmented_table_base_test_new_segments_are_zero_filled_test_test_info() {
    *SEGMENTED_TABLE_BASE_TEST_NEW_SEGMENTS_ARE_ZERO_FILLED_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"SegmentedTableBaseTest".p(), rt::zeroed!(allocator<i8>))).0), c"NewSegmentsAreZeroFilled".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/sandbox/segmented-table-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 180)).0), get_test_type_id(), SuiteApiResolver::<Test>::get_set_up_case_or_suite(c"../../test/unittests/sandbox/segmented-table-unittest.cc".p(), 180), SuiteApiResolver::<Test>::get_tear_down_case_or_suite(c"../../test/unittests/sandbox/segmented-table-unittest.cc".p(), 180), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrSegmentedTableBaseTestNewSegmentsAreZeroFilledTest>(TestFactoryImpl::<SegmentedTableBaseTestNewSegmentsAreZeroFilledTest>::new_segmented_table_base_test_new_segments_are_zero_filled_test())).0).release().cast())
    };
}

impl SegmentedTableBaseTestNewSegmentsAreZeroFilledTest {
    #[inline]
    pub unsafe fn construct(&self) {
        Test::construct(self);
        self.m().vptr = Ptr::new(rt::table!(SEGMENTED_TABLE_BASE_TEST_NEW_SEGMENTS_ARE_ZERO_FILLED_TEST_VTABLE));
        // ExternalEntityTable doesn't initialize new segments, so their memory must be
        // zero-filled, also where another segment was before.
    }

    #[inline]
    pub unsafe fn destroy(&self) { Test::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SegmentedTableBaseTestNewSegmentsAreZeroFilledTestVtable {
    pub destroy: unsafe fn(*mut SegmentedTableBaseTestNewSegmentsAreZeroFilledTest),
    pub delete: unsafe fn(*mut SegmentedTableBaseTestNewSegmentsAreZeroFilledTest),
    pub set_up: unsafe fn(*mut SegmentedTableBaseTestNewSegmentsAreZeroFilledTest),
    pub tear_down: unsafe fn(*mut SegmentedTableBaseTestNewSegmentsAreZeroFilledTest),
    pub test_body: unsafe fn(*mut SegmentedTableBaseTestNewSegmentsAreZeroFilledTest),
    pub setup: unsafe fn(*mut SegmentedTableBaseTestNewSegmentsAreZeroFilledTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static SEGMENTED_TABLE_BASE_TEST_NEW_SEGMENTS_ARE_ZERO_FILLED_TEST_VTABLE: rt::Const<(
    rt::VTable<SegmentedTableBaseTestNewSegmentsAreZeroFilledTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: SegmentedTableBaseTestNewSegmentsAreZeroFilledTestVtable {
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
pub struct SegmentedTableBaseTestReadOnlySegmentsTest {
    pub base: Test,
}

rt::derives!(SegmentedTableBaseTestReadOnlySegmentsTest, base: Test);

impl SegmentedTableBaseTestReadOnlySegmentsTest {
    pub unsafe fn test_body(&self) {
        rt::scoped!(TestSegmentedTable, table = TestSegmentedTable::new());
        let num_read_only_segments: usize = 2;
        let read_only_size: usize = 2 * SegmentedTableBase::SEGMENT_SIZE;
        let reservation_size: usize = 6 * SegmentedTableBase::SEGMENT_SIZE;
        table.initialize(reservation_size, read_only_size, false);
        expect_eq_3!(
            Ptr::to(&mut 0),
            Ptr::to(&mut table.read_only_segments_used()),
            c"0u",
            c"table.read_only_segments_used()",
            c"../../test/unittests/sandbox/segmented-table-unittest.cc",
            212
        );
        expect_false!(
            table.read_only_segments_were_reset(),
            c"../../test/unittests/sandbox/segmented-table-unittest.cc",
            c"table.read_only_segments_were_reset()",
            214
        );
        let ro_seg0 = table.allocate_read_only_segment();
        expect_eq_3!(
            Ptr::to(&mut 0),
            Ptr::to(&mut ro_seg0.number()),
            c"0u",
            c"ro_seg0.number()",
            c"../../test/unittests/sandbox/segmented-table-unittest.cc",
            216
        );
        expect_eq_3!(
            Ptr::to(&mut 0),
            Ptr::to(&mut ro_seg0.offset()),
            c"0u",
            c"ro_seg0.offset()",
            c"../../test/unittests/sandbox/segmented-table-unittest.cc",
            217
        );
        expect_eq_3!(
            Ptr::to(&mut 1),
            Ptr::to(&mut table.read_only_segments_used()),
            c"1u",
            c"table.read_only_segments_used()",
            c"../../test/unittests/sandbox/segmented-table-unittest.cc",
            218
        );
        let ro_seg1 = table.allocate_read_only_segment();
        expect_eq_3!(
            Ptr::to(&mut 1),
            Ptr::to(&mut ro_seg1.number()),
            c"1u",
            c"ro_seg1.number()",
            c"../../test/unittests/sandbox/segmented-table-unittest.cc",
            221
        );
        expect_eq!(
            SEGMENT_SIZE_STATIC.p(),
            Ptr::to(&mut ro_seg1.offset()),
            usize,
            u32,
            c"TestSegmentedTable::kSegmentSize",
            c"ro_seg1.offset()",
            c"../../test/unittests/sandbox/segmented-table-unittest.cc",
            222
        );
        expect_eq_3!(
            Ptr::to(&mut 2),
            Ptr::to(&mut table.read_only_segments_used()),
            c"2u",
            c"table.read_only_segments_used()",
            c"../../test/unittests/sandbox/segmented-table-unittest.cc",
            223
        );
        expect_eq_3!(
            Ptr::to(&mut 2),
            Ptr::to(&mut table.reset_read_only_segments()),
            c"2u",
            c"table.ResetReadOnlySegments()",
            c"../../test/unittests/sandbox/segmented-table-unittest.cc",
            225
        );
        expect_eq_3!(
            Ptr::to(&mut 0),
            Ptr::to(&mut table.read_only_segments_used()),
            c"0u",
            c"table.read_only_segments_used()",
            c"../../test/unittests/sandbox/segmented-table-unittest.cc",
            226
        );
        expect_true!(
            table.read_only_segments_were_reset(),
            c"../../test/unittests/sandbox/segmented-table-unittest.cc",
            c"table.read_only_segments_were_reset()",
            227
        );
        let ro_seg_again = table.allocate_read_only_segment();
        expect_eq_3!(
            Ptr::to(&mut 0),
            Ptr::to(&mut ro_seg_again.number()),
            c"0u",
            c"ro_seg_again.number()",
            c"../../test/unittests/sandbox/segmented-table-unittest.cc",
            230
        );
        expect_eq_3!(
            Ptr::to(&mut 1),
            Ptr::to(&mut table.read_only_segments_used()),
            c"1u",
            c"table.read_only_segments_used()",
            c"../../test/unittests/sandbox/segmented-table-unittest.cc",
            231
        );
        // Regular segment allocation must not overlap with read-only segments.
        let normal_seg = table.try_allocate_segment();
        assert_true!(
            normal_seg.base.base.base.base.base.has_value(),
            c"../../test/unittests/sandbox/segmented-table-unittest.cc",
            c"normal_seg.has_value()",
            235
        );
        {
            rt::object!(AssertionResult, mut gtest_ar = cmp_helper_ge_u32_usize(c"normal_seg->number()".p(), c"kNumReadOnlySegments".p(), Ptr::to(&mut normal_seg.arrow_mut_2().number()), num_read_only_segments.p()));
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/sandbox/segmented-table-unittest.cc".p(),
                        236,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        {
            rt::object!(AssertionResult, mut gtest_ar = cmp_helper_ge_u32_usize(c"normal_seg->offset()".p(), c"kReadOnlySize".p(), Ptr::to(&mut (*normal_seg.arrow_mut_2()).offset()), read_only_size.p()));
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/sandbox/segmented-table-unittest.cc".p(),
                        237,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        table.free_table_segment(*normal_seg.deref_mut());
    }
}

pub static SEGMENTED_TABLE_BASE_TEST_READ_ONLY_SEGMENTS_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_segmented_table_base_test_read_only_segments_test_test_info() {
    *SEGMENTED_TABLE_BASE_TEST_READ_ONLY_SEGMENTS_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"SegmentedTableBaseTest".p(), rt::zeroed!(allocator<i8>))).0), c"ReadOnlySegments".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/sandbox/segmented-table-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 204)).0), get_test_type_id(), SuiteApiResolver::<Test>::get_set_up_case_or_suite(c"../../test/unittests/sandbox/segmented-table-unittest.cc".p(), 204), SuiteApiResolver::<Test>::get_tear_down_case_or_suite(c"../../test/unittests/sandbox/segmented-table-unittest.cc".p(), 204), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrSegmentedTableBaseTestReadOnlySegmentsTest>(TestFactoryImpl::<SegmentedTableBaseTestReadOnlySegmentsTest>::new_segmented_table_base_test_read_only_segments_test())).0).release().cast())
    };
}

impl SegmentedTableBaseTestReadOnlySegmentsTest {
    #[inline]
    pub unsafe fn construct(&self) {
        Test::construct(self);
        self.m().vptr = Ptr::new(rt::table!(SEGMENTED_TABLE_BASE_TEST_READ_ONLY_SEGMENTS_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { Test::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SegmentedTableBaseTestReadOnlySegmentsTestVtable {
    pub destroy: unsafe fn(*mut SegmentedTableBaseTestReadOnlySegmentsTest),
    pub delete: unsafe fn(*mut SegmentedTableBaseTestReadOnlySegmentsTest),
    pub set_up: unsafe fn(*mut SegmentedTableBaseTestReadOnlySegmentsTest),
    pub tear_down: unsafe fn(*mut SegmentedTableBaseTestReadOnlySegmentsTest),
    pub test_body: unsafe fn(*mut SegmentedTableBaseTestReadOnlySegmentsTest),
    pub setup: unsafe fn(*mut SegmentedTableBaseTestReadOnlySegmentsTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static SEGMENTED_TABLE_BASE_TEST_READ_ONLY_SEGMENTS_TEST_VTABLE: rt::Const<(
    rt::VTable<SegmentedTableBaseTestReadOnlySegmentsTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: SegmentedTableBaseTestReadOnlySegmentsTestVtable {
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
pub struct SegmentedTableBaseTestUnsealReadOnlySegmentsScopeTest {
    pub base: Test,
}

rt::derives!(SegmentedTableBaseTestUnsealReadOnlySegmentsScopeTest, base: Test);

impl SegmentedTableBaseTestUnsealReadOnlySegmentsScopeTest {
    pub unsafe fn test_body(&self) {
        rt::scoped!(TestSegmentedTable, table = TestSegmentedTable::new());
        let read_only_size: usize = 2 * SegmentedTableBase::SEGMENT_SIZE;
        let reservation_size: usize = 4 * SegmentedTableBase::SEGMENT_SIZE;
        table.initialize(reservation_size, read_only_size, false);
        let ro_seg = table.allocate_read_only_segment();
        let ro_addr = table.base().wrapping_add(ro_seg.offset() as usize);
        // Like other new segments, it is zero-filled.
        for i in 0..SegmentedTableBase::SEGMENT_SIZE {
            assert_eq_2!(
                Ptr::to(&mut 0),
                Ptr::to(&mut read_memory(ro_addr.wrapping_add(i))),
                i32,
                u8,
                c"0",
                c"ReadMemory(ro_addr + i)",
                c"../../test/unittests/sandbox/segmented-table-unittest.cc",
                253
            );
        }
        {
            let _scope = rt::scoped(UnsealReadOnlySegmentScope::new(table.p().cast()));
            write_memory(ro_addr, 0x42);
            write_memory(ro_addr.wrapping_add(100), 0x43);
            expect_eq!(
                Ptr::to(&mut 0x42),
                Ptr::to(&mut read_memory(ro_addr)),
                i32,
                u8,
                c"0x42",
                c"ReadMemory(ro_addr)",
                c"../../test/unittests/sandbox/segmented-table-unittest.cc",
                260
            );
            expect_eq_2!(
                Ptr::to(&mut 0x43),
                Ptr::to(&mut read_memory(ro_addr.wrapping_add(100))),
                i32,
                u8,
                c"0x43",
                c"ReadMemory(ro_addr + 100)",
                c"../../test/unittests/sandbox/segmented-table-unittest.cc",
                261
            );
        }
        // After sealing, reads still return the previously written values.
        expect_eq!(
            Ptr::to(&mut 0x42),
            Ptr::to(&mut read_memory(ro_addr)),
            i32,
            u8,
            c"0x42",
            c"ReadMemory(ro_addr)",
            c"../../test/unittests/sandbox/segmented-table-unittest.cc",
            265
        );
        expect_eq_2!(
            Ptr::to(&mut 0x43),
            Ptr::to(&mut read_memory(ro_addr.wrapping_add(100))),
            i32,
            u8,
            c"0x43",
            c"ReadMemory(ro_addr + 100)",
            c"../../test/unittests/sandbox/segmented-table-unittest.cc",
            266
        );
    }
}

pub static SEGMENTED_TABLE_BASE_TEST_UNSEAL_READ_ONLY_SEGMENTS_SCOPE_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_segmented_table_base_test_unseal_read_only_segments_scope_test_test_info() {
    *SEGMENTED_TABLE_BASE_TEST_UNSEAL_READ_ONLY_SEGMENTS_SCOPE_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"SegmentedTableBaseTest".p(), rt::zeroed!(allocator<i8>))).0), c"UnsealReadOnlySegmentsScope".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/sandbox/segmented-table-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 241)).0), get_test_type_id(), SuiteApiResolver::<Test>::get_set_up_case_or_suite(c"../../test/unittests/sandbox/segmented-table-unittest.cc".p(), 241), SuiteApiResolver::<Test>::get_tear_down_case_or_suite(c"../../test/unittests/sandbox/segmented-table-unittest.cc".p(), 241), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrSegmentedTableBaseTestUnsealReadOnlySegmentsScopeTest>(TestFactoryImpl::<SegmentedTableBaseTestUnsealReadOnlySegmentsScopeTest>::new_segmented_table_base_test_unseal_read_only_segments_scope_test())).0).release().cast())
    };
}

impl SegmentedTableBaseTestUnsealReadOnlySegmentsScopeTest {
    #[inline]
    pub unsafe fn construct(&self) {
        Test::construct(self);
        self.m().vptr = Ptr::new(rt::table!(SEGMENTED_TABLE_BASE_TEST_UNSEAL_READ_ONLY_SEGMENTS_SCOPE_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { Test::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SegmentedTableBaseTestUnsealReadOnlySegmentsScopeTestVtable {
    pub destroy: unsafe fn(*mut SegmentedTableBaseTestUnsealReadOnlySegmentsScopeTest),
    pub delete: unsafe fn(*mut SegmentedTableBaseTestUnsealReadOnlySegmentsScopeTest),
    pub set_up: unsafe fn(*mut SegmentedTableBaseTestUnsealReadOnlySegmentsScopeTest),
    pub tear_down: unsafe fn(*mut SegmentedTableBaseTestUnsealReadOnlySegmentsScopeTest),
    pub test_body: unsafe fn(*mut SegmentedTableBaseTestUnsealReadOnlySegmentsScopeTest),
    pub setup:
        unsafe fn(*mut SegmentedTableBaseTestUnsealReadOnlySegmentsScopeTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static SEGMENTED_TABLE_BASE_TEST_UNSEAL_READ_ONLY_SEGMENTS_SCOPE_TEST_VTABLE: rt::Const<(
    rt::VTable<SegmentedTableBaseTestUnsealReadOnlySegmentsScopeTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: SegmentedTableBaseTestUnsealReadOnlySegmentsScopeTestVtable {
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

/// Tests that accessing freed segment memory immediately crashes.
/// This is critical for sandbox security: freed table segments must be rendered
/// inaccessible (e.g. PROT_NONE), preventing use-after-free exploits.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct SegmentedTableBaseDeathTestWriteToFreedSegmentCrashesTest {
    pub base: Test,
}

rt::derives!(SegmentedTableBaseDeathTestWriteToFreedSegmentCrashesTest, base: Test);

impl SegmentedTableBaseDeathTestWriteToFreedSegmentCrashesTest {
    pub unsafe fn test_body(&self) {
        let mut jump: i32 = 0;
        loop {
            if jump == 0 && always_true() {
                let mut gtest_dt = Ptr::<DeathTest>::null();
                if {
                    rt::object!(MatcherString, t = make_death_test_matcher(Ptr::new(rt::EMPTY.as_ptr())));
                    !DeathTest::create(c"{ TestSegmentedTable table; constexpr size_t kReservationSize = 4 * TestSegmentedTable::kSegmentSize; table.Initialize(kReservationSize, 0, false); auto segment = table.TryAllocateSegment(); switch (0) case 0: default: if (const ::testing::internal::AssertionResultExpectation gtest_are_ = { ::testing::AssertionResult(segment.has_value()), true}) ; else return ::testing::internal::AssertHelper(::testing::TestPartResult::kFatalFailure, \"../../test/unittests/sandbox/segmented-table-unittest.cc\", 282, ::testing::internal::GetBoolAssertionFailureMessage( gtest_are_.assertion_result, \"segment.has_value()\", \"false\", \"true\")) = ::testing::Message(); Address addr = table.base() + segment->offset(); WriteMemory(addr, 0x42); switch (0) case 0: default: if (const ::testing::AssertionResult gtest_ar = (::testing::internal::EqHelper::Compare(\"0x42\", \"ReadMemory(addr)\", 0x42, ReadMemory(addr)))) ; else ::testing::internal::AssertHelper(::testing::TestPartResult::kNonFatalFailure, \"../../test/unittests/sandbox/segmented-table-unittest.cc\", 285, gtest_ar.failure_message()) = ::testing::Message(); table.FreeTableSegment(*segment); WriteMemory(addr, 0x43); }".p(), t, c"../../test/unittests/sandbox/segmented-table-unittest.cc".p(), 289, gtest_dt.p())
                } {
                    jump = 1;
                    continue;
                }
                if !gtest_dt.is_null() {
                    let _gtest_dt_ptr =
                        rt::scoped(unique_ptr::<DeathTest, default_delete<DeathTest>>::with_ptr(gtest_dt));
                    match gtest_dt.assume_role() {
                        TestRole::OVERSEE_TEST => {
                            if !gtest_dt
                                .cast::<DeathTestImpl>()
                                .passed(exited_unsuccessfully(gtest_dt.cast::<ForkingDeathTest>().wait()))
                            {
                                jump = 1;
                                continue;
                            }
                        }
                        TestRole::EXECUTE_TEST => {
                            let _gtest_sentinel = rt::scoped(ReturnSentinel::new(gtest_dt));
                            if always_true() {
                                rt::scoped!(TestSegmentedTable, table = TestSegmentedTable::new());
                                let reservation_size: usize = 4 * SegmentedTableBase::SEGMENT_SIZE;
                                table.initialize(reservation_size, 0, false);
                                let segment = table.try_allocate_segment();
                                assert_true!(
                                    segment.base.base.base.base.base.has_value(),
                                    c"../../test/unittests/sandbox/segmented-table-unittest.cc",
                                    c"segment.has_value()",
                                    282
                                );
                                let addr = table.base().wrapping_add((*segment.arrow_mut_2()).offset() as usize);
                                write_memory(addr, 0x42);
                                expect_eq!(
                                    Ptr::to(&mut 0x42),
                                    Ptr::to(&mut read_memory(addr)),
                                    i32,
                                    u8,
                                    c"0x42",
                                    c"ReadMemory(addr)",
                                    c"../../test/unittests/sandbox/segmented-table-unittest.cc",
                                    285
                                );
                                table.free_table_segment(*segment.deref_mut());
                                write_memory(addr, 0x43);
                            }
                            gtest_dt.cast::<DeathTestImpl>().abort(DeathTestAbortReason::TEST_DID_NOT_DIE);
                        }
                    }
                }
            } else {
                jump = 0;
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/sandbox/segmented-table-unittest.cc".p(),
                        289,
                        DeathTest::last_message()
                    )
                );
                t_2.assign(t);
            }
            break;
        }
    }
}

pub static SEGMENTED_TABLE_BASE_DEATH_TEST_WRITE_TO_FREED_SEGMENT_CRASHES_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_segmented_table_base_death_test_write_to_freed_segment_crashes_test_test_info() {
    *SEGMENTED_TABLE_BASE_DEATH_TEST_WRITE_TO_FREED_SEGMENT_CRASHES_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"SegmentedTableBaseDeathTest".p(), rt::zeroed!(allocator<i8>))).0), c"WriteToFreedSegmentCrashes".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/sandbox/segmented-table-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 274)).0), get_test_type_id(), SuiteApiResolver::<Test>::get_set_up_case_or_suite(c"../../test/unittests/sandbox/segmented-table-unittest.cc".p(), 274), SuiteApiResolver::<Test>::get_tear_down_case_or_suite(c"../../test/unittests/sandbox/segmented-table-unittest.cc".p(), 274), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrSegmentedTableBaseDeathTestWriteToFreedSegmentCrashesTest>(TestFactoryImpl::<SegmentedTableBaseDeathTestWriteToFreedSegmentCrashesTest>::new_segmented_table_base_death_test_write_to_freed_segment_crashes_test())).0).release().cast())
    };
}

impl SegmentedTableBaseDeathTestWriteToFreedSegmentCrashesTest {
    #[inline]
    pub unsafe fn construct(&self) {
        Test::construct(self);
        self.m().vptr =
            Ptr::new(rt::table!(SEGMENTED_TABLE_BASE_DEATH_TEST_WRITE_TO_FREED_SEGMENT_CRASHES_TEST_VTABLE));
        // Tests that accessing freed segment memory immediately crashes.
        // This is critical for sandbox security: freed table segments must be rendered
        // inaccessible (e.g. PROT_NONE), preventing use-after-free exploits.
    }

    #[inline]
    pub unsafe fn destroy(&self) { Test::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SegmentedTableBaseDeathTestWriteToFreedSegmentCrashesTestVtable {
    pub destroy: unsafe fn(*mut SegmentedTableBaseDeathTestWriteToFreedSegmentCrashesTest),
    pub delete: unsafe fn(*mut SegmentedTableBaseDeathTestWriteToFreedSegmentCrashesTest),
    pub set_up: unsafe fn(*mut SegmentedTableBaseDeathTestWriteToFreedSegmentCrashesTest),
    pub tear_down: unsafe fn(*mut SegmentedTableBaseDeathTestWriteToFreedSegmentCrashesTest),
    pub test_body: unsafe fn(*mut SegmentedTableBaseDeathTestWriteToFreedSegmentCrashesTest),
    pub setup:
        unsafe fn(*mut SegmentedTableBaseDeathTestWriteToFreedSegmentCrashesTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static SEGMENTED_TABLE_BASE_DEATH_TEST_WRITE_TO_FREED_SEGMENT_CRASHES_TEST_VTABLE: rt::Const<(
    rt::VTable<SegmentedTableBaseDeathTestWriteToFreedSegmentCrashesTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: SegmentedTableBaseDeathTestWriteToFreedSegmentCrashesTestVtable {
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
pub struct SegmentedTableBaseDeathTestReadFromFreedSegmentCrashesTest {
    pub base: Test,
}

rt::derives!(SegmentedTableBaseDeathTestReadFromFreedSegmentCrashesTest, base: Test);

impl SegmentedTableBaseDeathTestReadFromFreedSegmentCrashesTest {
    pub unsafe fn test_body(&self) {
        let mut jump: i32 = 0;
        loop {
            if jump == 0 && always_true() {
                let mut gtest_dt = Ptr::<DeathTest>::null();
                if {
                    rt::object!(MatcherString, t = make_death_test_matcher(Ptr::new(rt::EMPTY.as_ptr())));
                    !DeathTest::create(c"{ TestSegmentedTable table; constexpr size_t kReservationSize = 4 * TestSegmentedTable::kSegmentSize; table.Initialize(kReservationSize, 0, false); auto segment = table.TryAllocateSegment(); switch (0) case 0: default: if (const ::testing::internal::AssertionResultExpectation gtest_are_ = { ::testing::AssertionResult(segment.has_value()), true}) ; else return ::testing::internal::AssertHelper(::testing::TestPartResult::kFatalFailure, \"../../test/unittests/sandbox/segmented-table-unittest.cc\", 300, ::testing::internal::GetBoolAssertionFailureMessage( gtest_are_.assertion_result, \"segment.has_value()\", \"false\", \"true\")) = ::testing::Message(); Address addr = table.base() + segment->offset(); WriteMemory(addr, 0x42); switch (0) case 0: default: if (const ::testing::AssertionResult gtest_ar = (::testing::internal::EqHelper::Compare(\"0x42\", \"ReadMemory(addr)\", 0x42, ReadMemory(addr)))) ; else ::testing::internal::AssertHelper(::testing::TestPartResult::kNonFatalFailure, \"../../test/unittests/sandbox/segmented-table-unittest.cc\", 303, gtest_ar.failure_message()) = ::testing::Message(); table.FreeTableSegment(*segment); ReadMemory(addr); }".p(), t, c"../../test/unittests/sandbox/segmented-table-unittest.cc".p(), 307, gtest_dt.p())
                } {
                    jump = 1;
                    continue;
                }
                if !gtest_dt.is_null() {
                    let _gtest_dt_ptr =
                        rt::scoped(unique_ptr::<DeathTest, default_delete<DeathTest>>::with_ptr(gtest_dt));
                    match gtest_dt.assume_role() {
                        TestRole::OVERSEE_TEST => {
                            if !gtest_dt
                                .cast::<DeathTestImpl>()
                                .passed(exited_unsuccessfully(gtest_dt.cast::<ForkingDeathTest>().wait()))
                            {
                                jump = 1;
                                continue;
                            }
                        }
                        TestRole::EXECUTE_TEST => {
                            let _gtest_sentinel = rt::scoped(ReturnSentinel::new(gtest_dt));
                            if always_true() {
                                rt::scoped!(TestSegmentedTable, table = TestSegmentedTable::new());
                                let reservation_size: usize = 4 * SegmentedTableBase::SEGMENT_SIZE;
                                table.initialize(reservation_size, 0, false);
                                let segment = table.try_allocate_segment();
                                assert_true!(
                                    segment.base.base.base.base.base.has_value(),
                                    c"../../test/unittests/sandbox/segmented-table-unittest.cc",
                                    c"segment.has_value()",
                                    300
                                );
                                let addr = table.base().wrapping_add((*segment.arrow_mut_2()).offset() as usize);
                                write_memory(addr, 0x42);
                                expect_eq!(
                                    Ptr::to(&mut 0x42),
                                    Ptr::to(&mut read_memory(addr)),
                                    i32,
                                    u8,
                                    c"0x42",
                                    c"ReadMemory(addr)",
                                    c"../../test/unittests/sandbox/segmented-table-unittest.cc",
                                    303
                                );
                                table.free_table_segment(*segment.deref_mut());
                                read_memory(addr);
                            }
                            gtest_dt.cast::<DeathTestImpl>().abort(DeathTestAbortReason::TEST_DID_NOT_DIE);
                        }
                    }
                }
            } else {
                jump = 0;
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/sandbox/segmented-table-unittest.cc".p(),
                        307,
                        DeathTest::last_message()
                    )
                );
                t_2.assign(t);
            }
            break;
        }
    }
}

pub static SEGMENTED_TABLE_BASE_DEATH_TEST_READ_FROM_FREED_SEGMENT_CRASHES_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_segmented_table_base_death_test_read_from_freed_segment_crashes_test_test_info() {
    *SEGMENTED_TABLE_BASE_DEATH_TEST_READ_FROM_FREED_SEGMENT_CRASHES_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"SegmentedTableBaseDeathTest".p(), rt::zeroed!(allocator<i8>))).0), c"ReadFromFreedSegmentCrashes".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/sandbox/segmented-table-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 292)).0), get_test_type_id(), SuiteApiResolver::<Test>::get_set_up_case_or_suite(c"../../test/unittests/sandbox/segmented-table-unittest.cc".p(), 292), SuiteApiResolver::<Test>::get_tear_down_case_or_suite(c"../../test/unittests/sandbox/segmented-table-unittest.cc".p(), 292), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrSegmentedTableBaseDeathTestReadFromFreedSegmentCrashesTest>(TestFactoryImpl::<SegmentedTableBaseDeathTestReadFromFreedSegmentCrashesTest>::new_segmented_table_base_death_test_read_from_freed_segment_crashes_test())).0).release().cast())
    };
}

impl SegmentedTableBaseDeathTestReadFromFreedSegmentCrashesTest {
    #[inline]
    pub unsafe fn construct(&self) {
        Test::construct(self);
        self.m().vptr =
            Ptr::new(rt::table!(SEGMENTED_TABLE_BASE_DEATH_TEST_READ_FROM_FREED_SEGMENT_CRASHES_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { Test::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SegmentedTableBaseDeathTestReadFromFreedSegmentCrashesTestVtable {
    pub destroy: unsafe fn(*mut SegmentedTableBaseDeathTestReadFromFreedSegmentCrashesTest),
    pub delete: unsafe fn(*mut SegmentedTableBaseDeathTestReadFromFreedSegmentCrashesTest),
    pub set_up: unsafe fn(*mut SegmentedTableBaseDeathTestReadFromFreedSegmentCrashesTest),
    pub tear_down: unsafe fn(*mut SegmentedTableBaseDeathTestReadFromFreedSegmentCrashesTest),
    pub test_body: unsafe fn(*mut SegmentedTableBaseDeathTestReadFromFreedSegmentCrashesTest),
    pub setup: unsafe fn(
        *mut SegmentedTableBaseDeathTestReadFromFreedSegmentCrashesTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static SEGMENTED_TABLE_BASE_DEATH_TEST_READ_FROM_FREED_SEGMENT_CRASHES_TEST_VTABLE: rt::Const<(
    rt::VTable<SegmentedTableBaseDeathTestReadFromFreedSegmentCrashesTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: SegmentedTableBaseDeathTestReadFromFreedSegmentCrashesTestVtable {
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
pub struct SegmentedTableBaseDeathTestReadFromFreedSegmentAtEndCrashesTest {
    pub base: Test,
}

rt::derives!(SegmentedTableBaseDeathTestReadFromFreedSegmentAtEndCrashesTest, base: Test);

impl SegmentedTableBaseDeathTestReadFromFreedSegmentAtEndCrashesTest {
    pub unsafe fn test_body(&self) {
        let mut jump: i32 = 0;
        loop {
            if jump == 0 && always_true() {
                let mut gtest_dt = Ptr::<DeathTest>::null();
                if {
                    rt::object!(MatcherString, t = make_death_test_matcher(Ptr::new(rt::EMPTY.as_ptr())));
                    !DeathTest::create(c"{ TestSegmentedTable table; constexpr size_t kReservationSize = 4 * TestSegmentedTable::kSegmentSize; table.Initialize(kReservationSize, 0, false); auto segment = table.TryAllocateSegment(); switch (0) case 0: default: if (const ::testing::internal::AssertionResultExpectation gtest_are_ = { ::testing::AssertionResult(segment.has_value()), true}) ; else return ::testing::internal::AssertHelper(::testing::TestPartResult::kFatalFailure, \"../../test/unittests/sandbox/segmented-table-unittest.cc\", 318, ::testing::internal::GetBoolAssertionFailureMessage( gtest_are_.assertion_result, \"segment.has_value()\", \"false\", \"true\")) = ::testing::Message(); Address addr = table.base() + segment->offset() + TestSegmentedTable::kSegmentSize - 1; WriteMemory(addr, 0x42); switch (0) case 0: default: if (const ::testing::AssertionResult gtest_ar = (::testing::internal::EqHelper::Compare(\"0x42\", \"ReadMemory(addr)\", 0x42, ReadMemory(addr)))) ; else ::testing::internal::AssertHelper(::testing::TestPartResult::kNonFatalFailure, \"../../test/unittests/sandbox/segmented-table-unittest.cc\", 322, gtest_ar.failure_message()) = ::testing::Message(); table.FreeTableSegment(*segment); ReadMemory(addr); }".p(), t, c"../../test/unittests/sandbox/segmented-table-unittest.cc".p(), 326, gtest_dt.p())
                } {
                    jump = 1;
                    continue;
                }
                if !gtest_dt.is_null() {
                    let _gtest_dt_ptr =
                        rt::scoped(unique_ptr::<DeathTest, default_delete<DeathTest>>::with_ptr(gtest_dt));
                    match gtest_dt.assume_role() {
                        TestRole::OVERSEE_TEST => {
                            if !gtest_dt
                                .cast::<DeathTestImpl>()
                                .passed(exited_unsuccessfully(gtest_dt.cast::<ForkingDeathTest>().wait()))
                            {
                                jump = 1;
                                continue;
                            }
                        }
                        TestRole::EXECUTE_TEST => {
                            let _gtest_sentinel = rt::scoped(ReturnSentinel::new(gtest_dt));
                            if always_true() {
                                rt::scoped!(TestSegmentedTable, table = TestSegmentedTable::new());
                                let reservation_size: usize = 4 * SegmentedTableBase::SEGMENT_SIZE;
                                table.initialize(reservation_size, 0, false);
                                let segment = table.try_allocate_segment();
                                assert_true!(
                                    segment.base.base.base.base.base.has_value(),
                                    c"../../test/unittests/sandbox/segmented-table-unittest.cc",
                                    c"segment.has_value()",
                                    318
                                );
                                let addr = table
                                    .base()
                                    .wrapping_add((*segment.arrow_mut_2()).offset() as usize)
                                    .wrapping_add(SegmentedTableBase::SEGMENT_SIZE)
                                    .wrapping_sub(1);
                                write_memory(addr, 0x42);
                                expect_eq!(
                                    Ptr::to(&mut 0x42),
                                    Ptr::to(&mut read_memory(addr)),
                                    i32,
                                    u8,
                                    c"0x42",
                                    c"ReadMemory(addr)",
                                    c"../../test/unittests/sandbox/segmented-table-unittest.cc",
                                    322
                                );
                                table.free_table_segment(*segment.deref_mut());
                                read_memory(addr);
                            }
                            gtest_dt.cast::<DeathTestImpl>().abort(DeathTestAbortReason::TEST_DID_NOT_DIE);
                        }
                    }
                }
            } else {
                jump = 0;
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/sandbox/segmented-table-unittest.cc".p(),
                        326,
                        DeathTest::last_message()
                    )
                );
                t_2.assign(t);
            }
            break;
        }
    }
}

pub static SEGMENTED_TABLE_BASE_DEATH_TEST_READ_FROM_FREED_SEGMENT_AT_END_CRASHES_TEST_TEST_INFO: rt::Late<
    Ptr<TestInfo>,
> = rt::Late::zeroed();

pub unsafe fn start_segmented_table_base_death_test_read_from_freed_segment_at_end_crashes_test_test_info() {
    *SEGMENTED_TABLE_BASE_DEATH_TEST_READ_FROM_FREED_SEGMENT_AT_END_CRASHES_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"SegmentedTableBaseDeathTest".p(), rt::zeroed!(allocator<i8>))).0), c"ReadFromFreedSegmentAtEndCrashes".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/sandbox/segmented-table-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 310)).0), get_test_type_id(), SuiteApiResolver::<Test>::get_set_up_case_or_suite(c"../../test/unittests/sandbox/segmented-table-unittest.cc".p(), 310), SuiteApiResolver::<Test>::get_tear_down_case_or_suite(c"../../test/unittests/sandbox/segmented-table-unittest.cc".p(), 310), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrSegmentedTableBaseDeathTestReadFromFreedSegmentAtEndCrashesTest>(TestFactoryImpl::<SegmentedTableBaseDeathTestReadFromFreedSegmentAtEndCrashesTest>::new_segmented_table_base_death_test_read_from_freed_segment_at_end_crashes_test())).0).release().cast())
    };
}

impl SegmentedTableBaseDeathTestReadFromFreedSegmentAtEndCrashesTest {
    #[inline]
    pub unsafe fn construct(&self) {
        Test::construct(self);
        self.m().vptr =
            Ptr::new(rt::table!(SEGMENTED_TABLE_BASE_DEATH_TEST_READ_FROM_FREED_SEGMENT_AT_END_CRASHES_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { Test::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SegmentedTableBaseDeathTestReadFromFreedSegmentAtEndCrashesTestVtable {
    pub destroy: unsafe fn(*mut SegmentedTableBaseDeathTestReadFromFreedSegmentAtEndCrashesTest),
    pub delete: unsafe fn(*mut SegmentedTableBaseDeathTestReadFromFreedSegmentAtEndCrashesTest),
    pub set_up: unsafe fn(*mut SegmentedTableBaseDeathTestReadFromFreedSegmentAtEndCrashesTest),
    pub tear_down: unsafe fn(*mut SegmentedTableBaseDeathTestReadFromFreedSegmentAtEndCrashesTest),
    pub test_body: unsafe fn(*mut SegmentedTableBaseDeathTestReadFromFreedSegmentAtEndCrashesTest),
    pub setup: unsafe fn(
        *mut SegmentedTableBaseDeathTestReadFromFreedSegmentAtEndCrashesTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static SEGMENTED_TABLE_BASE_DEATH_TEST_READ_FROM_FREED_SEGMENT_AT_END_CRASHES_TEST_VTABLE: rt::Const<(
    rt::VTable<SegmentedTableBaseDeathTestReadFromFreedSegmentAtEndCrashesTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: SegmentedTableBaseDeathTestReadFromFreedSegmentAtEndCrashesTestVtable {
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
pub struct SegmentedTableBaseDeathTestReadFromFreedSegmentInMiddleCrashesTest {
    pub base: Test,
}

rt::derives!(SegmentedTableBaseDeathTestReadFromFreedSegmentInMiddleCrashesTest, base: Test);

impl SegmentedTableBaseDeathTestReadFromFreedSegmentInMiddleCrashesTest {
    pub unsafe fn test_body(&self) {
        let mut jump: i32 = 0;
        loop {
            if jump == 0 && always_true() {
                let mut gtest_dt = Ptr::<DeathTest>::null();
                if {
                    rt::object!(MatcherString, t = make_death_test_matcher(Ptr::new(rt::EMPTY.as_ptr())));
                    !DeathTest::create(c"{ TestSegmentedTable table; constexpr size_t kReservationSize = 4 * TestSegmentedTable::kSegmentSize; table.Initialize(kReservationSize, 0, false); auto segment = table.TryAllocateSegment(); switch (0) case 0: default: if (const ::testing::internal::AssertionResultExpectation gtest_are_ = { ::testing::AssertionResult(segment.has_value()), true}) ; else return ::testing::internal::AssertHelper(::testing::TestPartResult::kFatalFailure, \"../../test/unittests/sandbox/segmented-table-unittest.cc\", 337, ::testing::internal::GetBoolAssertionFailureMessage( gtest_are_.assertion_result, \"segment.has_value()\", \"false\", \"true\")) = ::testing::Message(); Address addr = table.base() + segment->offset() + TestSegmentedTable::kSegmentSize / 2; WriteMemory(addr, 0x42); switch (0) case 0: default: if (const ::testing::AssertionResult gtest_ar = (::testing::internal::EqHelper::Compare(\"0x42\", \"ReadMemory(addr)\", 0x42, ReadMemory(addr)))) ; else ::testing::internal::AssertHelper(::testing::TestPartResult::kNonFatalFailure, \"../../test/unittests/sandbox/segmented-table-unittest.cc\", 341, gtest_ar.failure_message()) = ::testing::Message(); table.FreeTableSegment(*segment); ReadMemory(addr); }".p(), t, c"../../test/unittests/sandbox/segmented-table-unittest.cc".p(), 345, gtest_dt.p())
                } {
                    jump = 1;
                    continue;
                }
                if !gtest_dt.is_null() {
                    let _gtest_dt_ptr =
                        rt::scoped(unique_ptr::<DeathTest, default_delete<DeathTest>>::with_ptr(gtest_dt));
                    match gtest_dt.assume_role() {
                        TestRole::OVERSEE_TEST => {
                            if !gtest_dt
                                .cast::<DeathTestImpl>()
                                .passed(exited_unsuccessfully(gtest_dt.cast::<ForkingDeathTest>().wait()))
                            {
                                jump = 1;
                                continue;
                            }
                        }
                        TestRole::EXECUTE_TEST => {
                            let _gtest_sentinel = rt::scoped(ReturnSentinel::new(gtest_dt));
                            if always_true() {
                                rt::scoped!(TestSegmentedTable, table = TestSegmentedTable::new());
                                let reservation_size: usize = 4 * SegmentedTableBase::SEGMENT_SIZE;
                                table.initialize(reservation_size, 0, false);
                                let segment = table.try_allocate_segment();
                                assert_true!(
                                    segment.base.base.base.base.base.has_value(),
                                    c"../../test/unittests/sandbox/segmented-table-unittest.cc",
                                    c"segment.has_value()",
                                    337
                                );
                                let addr = table
                                    .base()
                                    .wrapping_add((*segment.arrow_mut_2()).offset() as usize)
                                    .wrapping_add(SegmentedTableBase::SEGMENT_SIZE / 2);
                                write_memory(addr, 0x42);
                                expect_eq!(
                                    Ptr::to(&mut 0x42),
                                    Ptr::to(&mut read_memory(addr)),
                                    i32,
                                    u8,
                                    c"0x42",
                                    c"ReadMemory(addr)",
                                    c"../../test/unittests/sandbox/segmented-table-unittest.cc",
                                    341
                                );
                                table.free_table_segment(*segment.deref_mut());
                                read_memory(addr);
                            }
                            gtest_dt.cast::<DeathTestImpl>().abort(DeathTestAbortReason::TEST_DID_NOT_DIE);
                        }
                    }
                }
            } else {
                jump = 0;
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/sandbox/segmented-table-unittest.cc".p(),
                        345,
                        DeathTest::last_message()
                    )
                );
                t_2.assign(t);
            }
            break;
        }
    }
}

pub static SEGMENTED_TABLE_BASE_DEATH_TEST_READ_FROM_FREED_SEGMENT_IN_MIDDLE_CRASHES_TEST_TEST_INFO: rt::Late<
    Ptr<TestInfo>,
> = rt::Late::zeroed();

pub unsafe fn start_segmented_table_base_death_test_read_from_freed_segment_in_middle_crashes_test_test_info() {
    *SEGMENTED_TABLE_BASE_DEATH_TEST_READ_FROM_FREED_SEGMENT_IN_MIDDLE_CRASHES_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"SegmentedTableBaseDeathTest".p(), rt::zeroed!(allocator<i8>))).0), c"ReadFromFreedSegmentInMiddleCrashes".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/sandbox/segmented-table-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 329)).0), get_test_type_id(), SuiteApiResolver::<Test>::get_set_up_case_or_suite(c"../../test/unittests/sandbox/segmented-table-unittest.cc".p(), 329), SuiteApiResolver::<Test>::get_tear_down_case_or_suite(c"../../test/unittests/sandbox/segmented-table-unittest.cc".p(), 329), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrSegmentedTableBaseDeathTestReadFromFreedSegmentInMiddleCrashesTest>(TestFactoryImpl::<SegmentedTableBaseDeathTestReadFromFreedSegmentInMiddleCrashesTest>::new_segmented_table_base_death_test_read_from_freed_segment_in_middle_crashes_test())).0).release().cast())
    };
}

impl SegmentedTableBaseDeathTestReadFromFreedSegmentInMiddleCrashesTest {
    #[inline]
    pub unsafe fn construct(&self) {
        Test::construct(self);
        self.m().vptr =
            Ptr::new(rt::table!(SEGMENTED_TABLE_BASE_DEATH_TEST_READ_FROM_FREED_SEGMENT_IN_MIDDLE_CRASHES_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { Test::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SegmentedTableBaseDeathTestReadFromFreedSegmentInMiddleCrashesTestVtable {
    pub destroy: unsafe fn(*mut SegmentedTableBaseDeathTestReadFromFreedSegmentInMiddleCrashesTest),
    pub delete: unsafe fn(*mut SegmentedTableBaseDeathTestReadFromFreedSegmentInMiddleCrashesTest),
    pub set_up: unsafe fn(*mut SegmentedTableBaseDeathTestReadFromFreedSegmentInMiddleCrashesTest),
    pub tear_down: unsafe fn(*mut SegmentedTableBaseDeathTestReadFromFreedSegmentInMiddleCrashesTest),
    pub test_body: unsafe fn(*mut SegmentedTableBaseDeathTestReadFromFreedSegmentInMiddleCrashesTest),
    pub setup: unsafe fn(
        *mut SegmentedTableBaseDeathTestReadFromFreedSegmentInMiddleCrashesTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static SEGMENTED_TABLE_BASE_DEATH_TEST_READ_FROM_FREED_SEGMENT_IN_MIDDLE_CRASHES_TEST_VTABLE: rt::Const<(
    rt::VTable<SegmentedTableBaseDeathTestReadFromFreedSegmentInMiddleCrashesTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: SegmentedTableBaseDeathTestReadFromFreedSegmentInMiddleCrashesTestVtable {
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
pub struct SegmentedTableBaseDeathTestAccessFreedSegmentWithOtherActiveSegmentsCrashesTest {
    pub base: Test,
}

rt::derives!(SegmentedTableBaseDeathTestAccessFreedSegmentWithOtherActiveSegmentsCrashesTest, base: Test);

impl SegmentedTableBaseDeathTestAccessFreedSegmentWithOtherActiveSegmentsCrashesTest {
    pub unsafe fn test_body(&self) {
        let mut jump: i32 = 0;
        loop {
            if jump == 0 && always_true() {
                // Free seg1.
                // Accessing seg2 still works normally.
                // Accessing seg1 must crash.
                let mut gtest_dt = Ptr::<DeathTest>::null();
                if {
                    rt::object!(MatcherString, t = make_death_test_matcher(Ptr::new(rt::EMPTY.as_ptr())));
                    !DeathTest::create(c"{ TestSegmentedTable table; constexpr size_t kReservationSize = 4 * TestSegmentedTable::kSegmentSize; table.Initialize(kReservationSize, 0, false); auto seg1 = table.TryAllocateSegment(); auto seg2 = table.TryAllocateSegment(); switch (0) case 0: default: if (const ::testing::internal::AssertionResultExpectation gtest_are_ = { ::testing::AssertionResult(seg1.has_value()), true}) ; else return ::testing::internal::AssertHelper(::testing::TestPartResult::kFatalFailure, \"../../test/unittests/sandbox/segmented-table-unittest.cc\", 358, ::testing::internal::GetBoolAssertionFailureMessage( gtest_are_.assertion_result, \"seg1.has_value()\", \"false\", \"true\")) = ::testing::Message(); switch (0) case 0: default: if (const ::testing::internal::AssertionResultExpectation gtest_are_ = { ::testing::AssertionResult(seg2.has_value()), true}) ; else return ::testing::internal::AssertHelper(::testing::TestPartResult::kFatalFailure, \"../../test/unittests/sandbox/segmented-table-unittest.cc\", 359, ::testing::internal::GetBoolAssertionFailureMessage( gtest_are_.assertion_result, \"seg2.has_value()\", \"false\", \"true\")) = ::testing::Message(); Address addr1 = table.base() + seg1->offset(); Address addr2 = table.base() + seg2->offset(); WriteMemory(addr1, 0x11); WriteMemory(addr2, 0x22); switch (0) case 0: default: if (const ::testing::AssertionResult gtest_ar = (::testing::internal::EqHelper::Compare(\"0x11\", \"ReadMemory(addr1)\", 0x11, ReadMemory(addr1)))) ; else ::testing::internal::AssertHelper(::testing::TestPartResult::kNonFatalFailure, \"../../test/unittests/sandbox/segmented-table-unittest.cc\", 364, gtest_ar.failure_message()) = ::testing::Message(); switch (0) case 0: default: if (const ::testing::AssertionResult gtest_ar = (::testing::internal::EqHelper::Compare(\"0x22\", \"ReadMemory(addr2)\", 0x22, ReadMemory(addr2)))) ; else ::testing::internal::AssertHelper(::testing::TestPartResult::kNonFatalFailure, \"../../test/unittests/sandbox/segmented-table-unittest.cc\", 365, gtest_ar.failure_message()) = ::testing::Message(); table.FreeTableSegment(*seg1); switch (0) case 0: default: if (const ::testing::AssertionResult gtest_ar = (::testing::internal::EqHelper::Compare(\"0x22\", \"ReadMemory(addr2)\", 0x22, ReadMemory(addr2)))) ; else ::testing::internal::AssertHelper(::testing::TestPartResult::kNonFatalFailure, \"../../test/unittests/sandbox/segmented-table-unittest.cc\", 371, gtest_ar.failure_message()) = ::testing::Message(); WriteMemory(addr2, 0x33); switch (0) case 0: default: if (const ::testing::AssertionResult gtest_ar = (::testing::internal::EqHelper::Compare(\"0x33\", \"ReadMemory(addr2)\", 0x33, ReadMemory(addr2)))) ; else ::testing::internal::AssertHelper(::testing::TestPartResult::kNonFatalFailure, \"../../test/unittests/sandbox/segmented-table-unittest.cc\", 373, gtest_ar.failure_message()) = ::testing::Message(); ReadMemory(addr1); }".p(), t, c"../../test/unittests/sandbox/segmented-table-unittest.cc".p(), 378, gtest_dt.p())
                } {
                    jump = 1;
                    continue;
                }
                if !gtest_dt.is_null() {
                    let _gtest_dt_ptr =
                        rt::scoped(unique_ptr::<DeathTest, default_delete<DeathTest>>::with_ptr(gtest_dt));
                    match gtest_dt.assume_role() {
                        TestRole::OVERSEE_TEST => {
                            if !gtest_dt
                                .cast::<DeathTestImpl>()
                                .passed(exited_unsuccessfully(gtest_dt.cast::<ForkingDeathTest>().wait()))
                            {
                                jump = 1;
                                continue;
                            }
                        }
                        TestRole::EXECUTE_TEST => {
                            let _gtest_sentinel = rt::scoped(ReturnSentinel::new(gtest_dt));
                            if always_true() {
                                rt::scoped!(TestSegmentedTable, table = TestSegmentedTable::new());
                                let reservation_size: usize = 4 * SegmentedTableBase::SEGMENT_SIZE;
                                table.initialize(reservation_size, 0, false);
                                let seg1 = table.try_allocate_segment();
                                let seg2 = table.try_allocate_segment();
                                assert_true!(
                                    seg1.base.base.base.base.base.has_value(),
                                    c"../../test/unittests/sandbox/segmented-table-unittest.cc",
                                    c"seg1.has_value()",
                                    358
                                );
                                assert_true!(
                                    seg2.base.base.base.base.base.has_value(),
                                    c"../../test/unittests/sandbox/segmented-table-unittest.cc",
                                    c"seg2.has_value()",
                                    359
                                );
                                let addr1 = table.base().wrapping_add((*seg1.arrow_mut_2()).offset() as usize);
                                let addr2 = table.base().wrapping_add((*seg2.arrow_mut_2()).offset() as usize);
                                write_memory(addr1, 0x11);
                                write_memory(addr2, 0x22);
                                expect_eq!(
                                    Ptr::to(&mut 0x11),
                                    Ptr::to(&mut read_memory(addr1)),
                                    i32,
                                    u8,
                                    c"0x11",
                                    c"ReadMemory(addr1)",
                                    c"../../test/unittests/sandbox/segmented-table-unittest.cc",
                                    364
                                );
                                expect_eq!(
                                    Ptr::to(&mut 0x22),
                                    Ptr::to(&mut read_memory(addr2)),
                                    i32,
                                    u8,
                                    c"0x22",
                                    c"ReadMemory(addr2)",
                                    c"../../test/unittests/sandbox/segmented-table-unittest.cc",
                                    365
                                );
                                table.free_table_segment(*seg1.deref_mut());
                                expect_eq!(
                                    Ptr::to(&mut 0x22),
                                    Ptr::to(&mut read_memory(addr2)),
                                    i32,
                                    u8,
                                    c"0x22",
                                    c"ReadMemory(addr2)",
                                    c"../../test/unittests/sandbox/segmented-table-unittest.cc",
                                    371
                                );
                                write_memory(addr2, 0x33);
                                expect_eq!(
                                    Ptr::to(&mut 0x33),
                                    Ptr::to(&mut read_memory(addr2)),
                                    i32,
                                    u8,
                                    c"0x33",
                                    c"ReadMemory(addr2)",
                                    c"../../test/unittests/sandbox/segmented-table-unittest.cc",
                                    373
                                );
                                read_memory(addr1);
                            }
                            gtest_dt.cast::<DeathTestImpl>().abort(DeathTestAbortReason::TEST_DID_NOT_DIE);
                        }
                    }
                }
            } else {
                jump = 0;
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/sandbox/segmented-table-unittest.cc".p(),
                        378,
                        DeathTest::last_message()
                    )
                );
                t_2.assign(t);
            }
            break;
        }
    }
}

pub static SEGMENTED_TABLE_BASE_DEATH_TEST_ACCESS_FREED_SEGMENT_WITH_OTHER_ACTIVE_SEGMENTS_CRASHES_TEST_TEST_INFO:
    rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_segmented_table_base_death_test_access_freed_segment_with_other_active_segments_crashes_test_test_info()
 {
    *SEGMENTED_TABLE_BASE_DEATH_TEST_ACCESS_FREED_SEGMENT_WITH_OTHER_ACTIVE_SEGMENTS_CRASHES_TEST_TEST_INFO
        .start()
        .m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"SegmentedTableBaseDeathTest".p(), rt::zeroed!(allocator<i8>))).0), c"AccessFreedSegmentWithOtherActiveSegmentsCrashes".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/sandbox/segmented-table-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 349)).0), get_test_type_id(), SuiteApiResolver::<Test>::get_set_up_case_or_suite(c"../../test/unittests/sandbox/segmented-table-unittest.cc".p(), 349), SuiteApiResolver::<Test>::get_tear_down_case_or_suite(c"../../test/unittests/sandbox/segmented-table-unittest.cc".p(), 349), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrSegmentedTableBaseDeathTestAccessFreedSegmentWithOtherActiveSegmentsCrashesTest>(TestFactoryImpl::<SegmentedTableBaseDeathTestAccessFreedSegmentWithOtherActiveSegmentsCrashesTest>::new_segmented_table_base_death_test_access_freed_segment_with_other_active_segments_crashes_test())).0).release().cast())
    };
}

impl SegmentedTableBaseDeathTestAccessFreedSegmentWithOtherActiveSegmentsCrashesTest {
    #[inline]
    pub unsafe fn construct(&self) {
        Test::construct(self);
        self.m().vptr = Ptr::new(rt::table!(
            SEGMENTED_TABLE_BASE_DEATH_TEST_ACCESS_FREED_SEGMENT_WITH_OTHER_ACTIVE_SEGMENTS_CRASHES_TEST_VTABLE
        ));
    }

    #[inline]
    pub unsafe fn destroy(&self) { Test::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SegmentedTableBaseDeathTestAccessFreedSegmentWithOtherActiveSegmentsCrashesTestVtable {
    pub destroy: unsafe fn(*mut SegmentedTableBaseDeathTestAccessFreedSegmentWithOtherActiveSegmentsCrashesTest),
    pub delete: unsafe fn(*mut SegmentedTableBaseDeathTestAccessFreedSegmentWithOtherActiveSegmentsCrashesTest),
    pub set_up: unsafe fn(*mut SegmentedTableBaseDeathTestAccessFreedSegmentWithOtherActiveSegmentsCrashesTest),
    pub tear_down: unsafe fn(*mut SegmentedTableBaseDeathTestAccessFreedSegmentWithOtherActiveSegmentsCrashesTest),
    pub test_body: unsafe fn(*mut SegmentedTableBaseDeathTestAccessFreedSegmentWithOtherActiveSegmentsCrashesTest),
    pub setup: unsafe fn(
        *mut SegmentedTableBaseDeathTestAccessFreedSegmentWithOtherActiveSegmentsCrashesTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static SEGMENTED_TABLE_BASE_DEATH_TEST_ACCESS_FREED_SEGMENT_WITH_OTHER_ACTIVE_SEGMENTS_CRASHES_TEST_VTABLE:
    rt::Const<(rt::VTable<SegmentedTableBaseDeathTestAccessFreedSegmentWithOtherActiveSegmentsCrashesTestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: SegmentedTableBaseDeathTestAccessFreedSegmentWithOtherActiveSegmentsCrashesTestVtable {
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
pub struct SegmentedTableBaseDeathTestAccessAfterTearDownCrashesTest {
    pub base: Test,
}

rt::derives!(SegmentedTableBaseDeathTestAccessAfterTearDownCrashesTest, base: Test);

impl SegmentedTableBaseDeathTestAccessAfterTearDownCrashesTest {
    pub unsafe fn test_body(&self) {
        let mut jump: i32 = 0;
        loop {
            if jump == 0 && always_true() {
                let mut gtest_dt = Ptr::<DeathTest>::null();
                if {
                    rt::object!(MatcherString, t = make_death_test_matcher(Ptr::new(rt::EMPTY.as_ptr())));
                    !DeathTest::create(c"{ Address addr = kNullAddress; { TestSegmentedTable table; constexpr size_t kReservationSize = 4 * TestSegmentedTable::kSegmentSize; table.Initialize(kReservationSize, 0, false); auto seg = table.TryAllocateSegment(); switch (0) case 0: default: if (const ::testing::internal::AssertionResultExpectation gtest_are_ = { ::testing::AssertionResult(seg.has_value()), true}) ; else return ::testing::internal::AssertHelper(::testing::TestPartResult::kFatalFailure, \"../../test/unittests/sandbox/segmented-table-unittest.cc\", 393, ::testing::internal::GetBoolAssertionFailureMessage( gtest_are_.assertion_result, \"seg.has_value()\", \"false\", \"true\")) = ::testing::Message(); addr = table.base() + seg->offset(); WriteMemory(addr, 0x42); table.TearDown(); } ReadMemory(addr); }".p(), t, c"../../test/unittests/sandbox/segmented-table-unittest.cc".p(), 400, gtest_dt.p())
                } {
                    jump = 1;
                    continue;
                }
                if !gtest_dt.is_null() {
                    let _gtest_dt_ptr =
                        rt::scoped(unique_ptr::<DeathTest, default_delete<DeathTest>>::with_ptr(gtest_dt));
                    match gtest_dt.assume_role() {
                        TestRole::OVERSEE_TEST => {
                            if !gtest_dt
                                .cast::<DeathTestImpl>()
                                .passed(exited_unsuccessfully(gtest_dt.cast::<ForkingDeathTest>().wait()))
                            {
                                jump = 1;
                                continue;
                            }
                        }
                        TestRole::EXECUTE_TEST => {
                            let _gtest_sentinel = rt::scoped(ReturnSentinel::new(gtest_dt));
                            if always_true() {
                                let addr: usize;
                                {
                                    rt::scoped!(TestSegmentedTable, table = TestSegmentedTable::new());
                                    let reservation_size: usize = 4 * SegmentedTableBase::SEGMENT_SIZE;
                                    table.initialize(reservation_size, 0, false);
                                    let seg = table.try_allocate_segment();
                                    assert_true!(
                                        seg.base.base.base.base.base.has_value(),
                                        c"../../test/unittests/sandbox/segmented-table-unittest.cc",
                                        c"seg.has_value()",
                                        393
                                    );
                                    addr = table.base().wrapping_add((*seg.arrow_mut_2()).offset() as usize);
                                    write_memory(addr, 0x42);
                                    table.tear_down();
                                }
                                read_memory(addr);
                            }
                            gtest_dt.cast::<DeathTestImpl>().abort(DeathTestAbortReason::TEST_DID_NOT_DIE);
                        }
                    }
                }
            } else {
                jump = 0;
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/sandbox/segmented-table-unittest.cc".p(),
                        400,
                        DeathTest::last_message()
                    )
                );
                t_2.assign(t);
            }
            break;
        }
    }
}

pub static SEGMENTED_TABLE_BASE_DEATH_TEST_ACCESS_AFTER_TEAR_DOWN_CRASHES_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_segmented_table_base_death_test_access_after_tear_down_crashes_test_test_info() {
    *SEGMENTED_TABLE_BASE_DEATH_TEST_ACCESS_AFTER_TEAR_DOWN_CRASHES_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"SegmentedTableBaseDeathTest".p(), rt::zeroed!(allocator<i8>))).0), c"AccessAfterTearDownCrashes".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/sandbox/segmented-table-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 383)).0), get_test_type_id(), SuiteApiResolver::<Test>::get_set_up_case_or_suite(c"../../test/unittests/sandbox/segmented-table-unittest.cc".p(), 383), SuiteApiResolver::<Test>::get_tear_down_case_or_suite(c"../../test/unittests/sandbox/segmented-table-unittest.cc".p(), 383), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrSegmentedTableBaseDeathTestAccessAfterTearDownCrashesTest>(TestFactoryImpl::<SegmentedTableBaseDeathTestAccessAfterTearDownCrashesTest>::new_segmented_table_base_death_test_access_after_tear_down_crashes_test())).0).release().cast())
    };
}

impl SegmentedTableBaseDeathTestAccessAfterTearDownCrashesTest {
    #[inline]
    pub unsafe fn construct(&self) {
        Test::construct(self);
        self.m().vptr =
            Ptr::new(rt::table!(SEGMENTED_TABLE_BASE_DEATH_TEST_ACCESS_AFTER_TEAR_DOWN_CRASHES_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { Test::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SegmentedTableBaseDeathTestAccessAfterTearDownCrashesTestVtable {
    pub destroy: unsafe fn(*mut SegmentedTableBaseDeathTestAccessAfterTearDownCrashesTest),
    pub delete: unsafe fn(*mut SegmentedTableBaseDeathTestAccessAfterTearDownCrashesTest),
    pub set_up: unsafe fn(*mut SegmentedTableBaseDeathTestAccessAfterTearDownCrashesTest),
    pub tear_down: unsafe fn(*mut SegmentedTableBaseDeathTestAccessAfterTearDownCrashesTest),
    pub test_body: unsafe fn(*mut SegmentedTableBaseDeathTestAccessAfterTearDownCrashesTest),
    pub setup:
        unsafe fn(*mut SegmentedTableBaseDeathTestAccessAfterTearDownCrashesTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static SEGMENTED_TABLE_BASE_DEATH_TEST_ACCESS_AFTER_TEAR_DOWN_CRASHES_TEST_VTABLE: rt::Const<(
    rt::VTable<SegmentedTableBaseDeathTestAccessAfterTearDownCrashesTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: SegmentedTableBaseDeathTestAccessAfterTearDownCrashesTestVtable {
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
pub struct SegmentedTableBaseDeathTestWriteToSealedReadOnlySegmentCrashesTest {
    pub base: Test,
}

rt::derives!(SegmentedTableBaseDeathTestWriteToSealedReadOnlySegmentCrashesTest, base: Test);

impl SegmentedTableBaseDeathTestWriteToSealedReadOnlySegmentCrashesTest {
    pub unsafe fn test_body(&self) {
        let mut jump: i32 = 0;
        loop {
            if jump == 0 && always_true() {
                // Read is allowed on sealed segment.
                // Write to sealed segment must crash.
                let mut gtest_dt = Ptr::<DeathTest>::null();
                if {
                    rt::object!(MatcherString, t = make_death_test_matcher(Ptr::new(rt::EMPTY.as_ptr())));
                    !DeathTest::create(c"{ TestSegmentedTable table; constexpr size_t kReservationSize = 4 * TestSegmentedTable::kSegmentSize; constexpr size_t kReadOnlySize = 2 * TestSegmentedTable::kSegmentSize; table.Initialize(kReservationSize, kReadOnlySize, false); auto ro_seg = table.AllocateReadOnlySegment(); Address ro_addr = table.base() + ro_seg.offset(); ReadMemory(ro_addr); WriteMemory(ro_addr, 0x42); }".p(), t, c"../../test/unittests/sandbox/segmented-table-unittest.cc".p(), 418, gtest_dt.p())
                } {
                    jump = 1;
                    continue;
                }
                if !gtest_dt.is_null() {
                    let _gtest_dt_ptr =
                        rt::scoped(unique_ptr::<DeathTest, default_delete<DeathTest>>::with_ptr(gtest_dt));
                    match gtest_dt.assume_role() {
                        TestRole::OVERSEE_TEST => {
                            if !gtest_dt
                                .cast::<DeathTestImpl>()
                                .passed(exited_unsuccessfully(gtest_dt.cast::<ForkingDeathTest>().wait()))
                            {
                                jump = 1;
                                continue;
                            }
                        }
                        TestRole::EXECUTE_TEST => {
                            let _gtest_sentinel = rt::scoped(ReturnSentinel::new(gtest_dt));
                            if always_true() {
                                rt::scoped!(TestSegmentedTable, table = TestSegmentedTable::new());
                                let reservation_size: usize = 4 * SegmentedTableBase::SEGMENT_SIZE;
                                let read_only_size: usize = 2 * SegmentedTableBase::SEGMENT_SIZE;
                                table.initialize(reservation_size, read_only_size, false);
                                let ro_seg = table.allocate_read_only_segment();
                                let ro_addr = table.base().wrapping_add(ro_seg.offset() as usize);
                                read_memory(ro_addr);
                                write_memory(ro_addr, 0x42);
                            }
                            gtest_dt.cast::<DeathTestImpl>().abort(DeathTestAbortReason::TEST_DID_NOT_DIE);
                        }
                    }
                }
            } else {
                jump = 0;
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/sandbox/segmented-table-unittest.cc".p(),
                        418,
                        DeathTest::last_message()
                    )
                );
                t_2.assign(t);
            }
            break;
        }
    }
}

pub static SEGMENTED_TABLE_BASE_DEATH_TEST_WRITE_TO_SEALED_READ_ONLY_SEGMENT_CRASHES_TEST_TEST_INFO: rt::Late<
    Ptr<TestInfo>,
> = rt::Late::zeroed();

pub unsafe fn start_segmented_table_base_death_test_write_to_sealed_read_only_segment_crashes_test_test_info() {
    *SEGMENTED_TABLE_BASE_DEATH_TEST_WRITE_TO_SEALED_READ_ONLY_SEGMENT_CRASHES_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"SegmentedTableBaseDeathTest".p(), rt::zeroed!(allocator<i8>))).0), c"WriteToSealedReadOnlySegmentCrashes".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/sandbox/segmented-table-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 403)).0), get_test_type_id(), SuiteApiResolver::<Test>::get_set_up_case_or_suite(c"../../test/unittests/sandbox/segmented-table-unittest.cc".p(), 403), SuiteApiResolver::<Test>::get_tear_down_case_or_suite(c"../../test/unittests/sandbox/segmented-table-unittest.cc".p(), 403), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrSegmentedTableBaseDeathTestWriteToSealedReadOnlySegmentCrashesTest>(TestFactoryImpl::<SegmentedTableBaseDeathTestWriteToSealedReadOnlySegmentCrashesTest>::new_segmented_table_base_death_test_write_to_sealed_read_only_segment_crashes_test())).0).release().cast())
    };
}

impl SegmentedTableBaseDeathTestWriteToSealedReadOnlySegmentCrashesTest {
    #[inline]
    pub unsafe fn construct(&self) {
        Test::construct(self);
        self.m().vptr =
            Ptr::new(rt::table!(SEGMENTED_TABLE_BASE_DEATH_TEST_WRITE_TO_SEALED_READ_ONLY_SEGMENT_CRASHES_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { Test::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SegmentedTableBaseDeathTestWriteToSealedReadOnlySegmentCrashesTestVtable {
    pub destroy: unsafe fn(*mut SegmentedTableBaseDeathTestWriteToSealedReadOnlySegmentCrashesTest),
    pub delete: unsafe fn(*mut SegmentedTableBaseDeathTestWriteToSealedReadOnlySegmentCrashesTest),
    pub set_up: unsafe fn(*mut SegmentedTableBaseDeathTestWriteToSealedReadOnlySegmentCrashesTest),
    pub tear_down: unsafe fn(*mut SegmentedTableBaseDeathTestWriteToSealedReadOnlySegmentCrashesTest),
    pub test_body: unsafe fn(*mut SegmentedTableBaseDeathTestWriteToSealedReadOnlySegmentCrashesTest),
    pub setup: unsafe fn(
        *mut SegmentedTableBaseDeathTestWriteToSealedReadOnlySegmentCrashesTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static SEGMENTED_TABLE_BASE_DEATH_TEST_WRITE_TO_SEALED_READ_ONLY_SEGMENT_CRASHES_TEST_VTABLE: rt::Const<(
    rt::VTable<SegmentedTableBaseDeathTestWriteToSealedReadOnlySegmentCrashesTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: SegmentedTableBaseDeathTestWriteToSealedReadOnlySegmentCrashesTestVtable {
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
pub struct SegmentedTableBaseDeathTestWriteAfterUnsealScopeExitCrashesTest {
    pub base: Test,
}

rt::derives!(SegmentedTableBaseDeathTestWriteAfterUnsealScopeExitCrashesTest, base: Test);

impl SegmentedTableBaseDeathTestWriteAfterUnsealScopeExitCrashesTest {
    pub unsafe fn test_body(&self) {
        let mut jump: i32 = 0;
        loop {
            if jump == 0 && always_true() {
                // After scope exit, reading still works.
                // But writing now must crash.
                let mut gtest_dt = Ptr::<DeathTest>::null();
                if {
                    rt::object!(MatcherString, t = make_death_test_matcher(Ptr::new(rt::EMPTY.as_ptr())));
                    !DeathTest::create(c"{ TestSegmentedTable table; constexpr size_t kReservationSize = 4 * TestSegmentedTable::kSegmentSize; constexpr size_t kReadOnlySize = 2 * TestSegmentedTable::kSegmentSize; table.Initialize(kReservationSize, kReadOnlySize, false); auto ro_seg = table.AllocateReadOnlySegment(); Address ro_addr = table.base() + ro_seg.offset(); { TestSegmentedTable::UnsealReadOnlySegmentScope unseal_scope(&table); WriteMemory(ro_addr, 0x55); switch (0) case 0: default: if (const ::testing::AssertionResult gtest_ar = (::testing::internal::EqHelper::Compare(\"0x55\", \"ReadMemory(ro_addr)\", 0x55, ReadMemory(ro_addr)))) ; else ::testing::internal::AssertHelper(::testing::TestPartResult::kNonFatalFailure, \"../../test/unittests/sandbox/segmented-table-unittest.cc\", 434, gtest_ar.failure_message()) = ::testing::Message(); } switch (0) case 0: default: if (const ::testing::AssertionResult gtest_ar = (::testing::internal::EqHelper::Compare(\"0x55\", \"ReadMemory(ro_addr)\", 0x55, ReadMemory(ro_addr)))) ; else ::testing::internal::AssertHelper(::testing::TestPartResult::kNonFatalFailure, \"../../test/unittests/sandbox/segmented-table-unittest.cc\", 437, gtest_ar.failure_message()) = ::testing::Message(); WriteMemory(ro_addr, 0x66); }".p(), t, c"../../test/unittests/sandbox/segmented-table-unittest.cc".p(), 441, gtest_dt.p())
                } {
                    jump = 1;
                    continue;
                }
                if !gtest_dt.is_null() {
                    let _gtest_dt_ptr =
                        rt::scoped(unique_ptr::<DeathTest, default_delete<DeathTest>>::with_ptr(gtest_dt));
                    match gtest_dt.assume_role() {
                        TestRole::OVERSEE_TEST => {
                            if !gtest_dt
                                .cast::<DeathTestImpl>()
                                .passed(exited_unsuccessfully(gtest_dt.cast::<ForkingDeathTest>().wait()))
                            {
                                jump = 1;
                                continue;
                            }
                        }
                        TestRole::EXECUTE_TEST => {
                            let _gtest_sentinel = rt::scoped(ReturnSentinel::new(gtest_dt));
                            if always_true() {
                                rt::scoped!(TestSegmentedTable, table = TestSegmentedTable::new());
                                let reservation_size: usize = 4 * SegmentedTableBase::SEGMENT_SIZE;
                                let read_only_size: usize = 2 * SegmentedTableBase::SEGMENT_SIZE;
                                table.initialize(reservation_size, read_only_size, false);
                                let ro_seg = table.allocate_read_only_segment();
                                let ro_addr = table.base().wrapping_add(ro_seg.offset() as usize);
                                {
                                    let _unseal_scope = rt::scoped(UnsealReadOnlySegmentScope::new(table.p().cast()));
                                    write_memory(ro_addr, 0x55);
                                    expect_eq_2!(
                                        Ptr::to(&mut 0x55),
                                        Ptr::to(&mut read_memory(ro_addr)),
                                        i32,
                                        u8,
                                        c"0x55",
                                        c"ReadMemory(ro_addr)",
                                        c"../../test/unittests/sandbox/segmented-table-unittest.cc",
                                        434
                                    );
                                }
                                expect_eq!(
                                    Ptr::to(&mut 0x55),
                                    Ptr::to(&mut read_memory(ro_addr)),
                                    i32,
                                    u8,
                                    c"0x55",
                                    c"ReadMemory(ro_addr)",
                                    c"../../test/unittests/sandbox/segmented-table-unittest.cc",
                                    437
                                );
                                write_memory(ro_addr, 0x66);
                            }
                            gtest_dt.cast::<DeathTestImpl>().abort(DeathTestAbortReason::TEST_DID_NOT_DIE);
                        }
                    }
                }
            } else {
                jump = 0;
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/sandbox/segmented-table-unittest.cc".p(),
                        441,
                        DeathTest::last_message()
                    )
                );
                t_2.assign(t);
            }
            break;
        }
    }
}

pub static SEGMENTED_TABLE_BASE_DEATH_TEST_WRITE_AFTER_UNSEAL_SCOPE_EXIT_CRASHES_TEST_TEST_INFO: rt::Late<
    Ptr<TestInfo>,
> = rt::Late::zeroed();

pub unsafe fn start_segmented_table_base_death_test_write_after_unseal_scope_exit_crashes_test_test_info() {
    *SEGMENTED_TABLE_BASE_DEATH_TEST_WRITE_AFTER_UNSEAL_SCOPE_EXIT_CRASHES_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"SegmentedTableBaseDeathTest".p(), rt::zeroed!(allocator<i8>))).0), c"WriteAfterUnsealScopeExitCrashes".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/sandbox/segmented-table-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 421)).0), get_test_type_id(), SuiteApiResolver::<Test>::get_set_up_case_or_suite(c"../../test/unittests/sandbox/segmented-table-unittest.cc".p(), 421), SuiteApiResolver::<Test>::get_tear_down_case_or_suite(c"../../test/unittests/sandbox/segmented-table-unittest.cc".p(), 421), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrSegmentedTableBaseDeathTestWriteAfterUnsealScopeExitCrashesTest>(TestFactoryImpl::<SegmentedTableBaseDeathTestWriteAfterUnsealScopeExitCrashesTest>::new_segmented_table_base_death_test_write_after_unseal_scope_exit_crashes_test())).0).release().cast())
    };
}

impl SegmentedTableBaseDeathTestWriteAfterUnsealScopeExitCrashesTest {
    #[inline]
    pub unsafe fn construct(&self) {
        Test::construct(self);
        self.m().vptr =
            Ptr::new(rt::table!(SEGMENTED_TABLE_BASE_DEATH_TEST_WRITE_AFTER_UNSEAL_SCOPE_EXIT_CRASHES_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { Test::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SegmentedTableBaseDeathTestWriteAfterUnsealScopeExitCrashesTestVtable {
    pub destroy: unsafe fn(*mut SegmentedTableBaseDeathTestWriteAfterUnsealScopeExitCrashesTest),
    pub delete: unsafe fn(*mut SegmentedTableBaseDeathTestWriteAfterUnsealScopeExitCrashesTest),
    pub set_up: unsafe fn(*mut SegmentedTableBaseDeathTestWriteAfterUnsealScopeExitCrashesTest),
    pub tear_down: unsafe fn(*mut SegmentedTableBaseDeathTestWriteAfterUnsealScopeExitCrashesTest),
    pub test_body: unsafe fn(*mut SegmentedTableBaseDeathTestWriteAfterUnsealScopeExitCrashesTest),
    pub setup: unsafe fn(
        *mut SegmentedTableBaseDeathTestWriteAfterUnsealScopeExitCrashesTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static SEGMENTED_TABLE_BASE_DEATH_TEST_WRITE_AFTER_UNSEAL_SCOPE_EXIT_CRASHES_TEST_VTABLE: rt::Const<(
    rt::VTable<SegmentedTableBaseDeathTestWriteAfterUnsealScopeExitCrashesTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: SegmentedTableBaseDeathTestWriteAfterUnsealScopeExitCrashesTestVtable {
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
pub struct SegmentedTableBaseDeathTestAllocateReadOnlySegmentBeyondLimitCrashesTest {
    pub base: Test,
}

rt::derives!(SegmentedTableBaseDeathTestAllocateReadOnlySegmentBeyondLimitCrashesTest, base: Test);

impl SegmentedTableBaseDeathTestAllocateReadOnlySegmentBeyondLimitCrashesTest {
    pub unsafe fn test_body(&self) {
        let mut jump: i32 = 0;
        loop {
            if jump == 0 && always_true() {
                // Second allocation exceeds kReadOnlySize (1 segment), must crash.
                let mut gtest_dt = Ptr::<DeathTest>::null();
                if {
                    rt::object!(MatcherString, t = make_death_test_matcher(Ptr::new(rt::EMPTY.as_ptr())));
                    !DeathTest::create(c"{ TestSegmentedTable table; constexpr size_t kReservationSize = 4 * TestSegmentedTable::kSegmentSize; constexpr size_t kReadOnlySize = 1 * TestSegmentedTable::kSegmentSize; table.Initialize(kReservationSize, kReadOnlySize, false); table.AllocateReadOnlySegment(); table.AllocateReadOnlySegment(); }".p(), t, c"../../test/unittests/sandbox/segmented-table-unittest.cc".p(), 456, gtest_dt.p())
                } {
                    jump = 1;
                    continue;
                }
                if !gtest_dt.is_null() {
                    let _gtest_dt_ptr =
                        rt::scoped(unique_ptr::<DeathTest, default_delete<DeathTest>>::with_ptr(gtest_dt));
                    match gtest_dt.assume_role() {
                        TestRole::OVERSEE_TEST => {
                            if !gtest_dt
                                .cast::<DeathTestImpl>()
                                .passed(exited_unsuccessfully(gtest_dt.cast::<ForkingDeathTest>().wait()))
                            {
                                jump = 1;
                                continue;
                            }
                        }
                        TestRole::EXECUTE_TEST => {
                            let _gtest_sentinel = rt::scoped(ReturnSentinel::new(gtest_dt));
                            if always_true() {
                                rt::scoped!(TestSegmentedTable, table = TestSegmentedTable::new());
                                let reservation_size: usize = 4 * SegmentedTableBase::SEGMENT_SIZE;
                                let read_only_size: usize = 1 * SegmentedTableBase::SEGMENT_SIZE;
                                table.initialize(reservation_size, read_only_size, false);
                                table.allocate_read_only_segment();
                                table.allocate_read_only_segment();
                            }
                            gtest_dt.cast::<DeathTestImpl>().abort(DeathTestAbortReason::TEST_DID_NOT_DIE);
                        }
                    }
                }
            } else {
                jump = 0;
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/sandbox/segmented-table-unittest.cc".p(),
                        456,
                        DeathTest::last_message()
                    )
                );
                t_2.assign(t);
            }
            break;
        }
    }
}

pub static SEGMENTED_TABLE_BASE_DEATH_TEST_ALLOCATE_READ_ONLY_SEGMENT_BEYOND_LIMIT_CRASHES_TEST_TEST_INFO: rt::Late<
    Ptr<TestInfo>,
> = rt::Late::zeroed();

pub unsafe fn start_segmented_table_base_death_test_allocate_read_only_segment_beyond_limit_crashes_test_test_info() {
    *SEGMENTED_TABLE_BASE_DEATH_TEST_ALLOCATE_READ_ONLY_SEGMENT_BEYOND_LIMIT_CRASHES_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"SegmentedTableBaseDeathTest".p(), rt::zeroed!(allocator<i8>))).0), c"AllocateReadOnlySegmentBeyondLimitCrashes".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/sandbox/segmented-table-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 444)).0), get_test_type_id(), SuiteApiResolver::<Test>::get_set_up_case_or_suite(c"../../test/unittests/sandbox/segmented-table-unittest.cc".p(), 444), SuiteApiResolver::<Test>::get_tear_down_case_or_suite(c"../../test/unittests/sandbox/segmented-table-unittest.cc".p(), 444), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrSegmentedTableBaseDeathTestAllocateReadOnlySegmentBeyondLimitCrashesTest>(TestFactoryImpl::<SegmentedTableBaseDeathTestAllocateReadOnlySegmentBeyondLimitCrashesTest>::new_segmented_table_base_death_test_allocate_read_only_segment_beyond_limit_crashes_test())).0).release().cast())
    };
}

impl SegmentedTableBaseDeathTestAllocateReadOnlySegmentBeyondLimitCrashesTest {
    #[inline]
    pub unsafe fn construct(&self) {
        Test::construct(self);
        self.m().vptr = Ptr::new(rt::table!(
            SEGMENTED_TABLE_BASE_DEATH_TEST_ALLOCATE_READ_ONLY_SEGMENT_BEYOND_LIMIT_CRASHES_TEST_VTABLE
        ));
    }

    #[inline]
    pub unsafe fn destroy(&self) { Test::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SegmentedTableBaseDeathTestAllocateReadOnlySegmentBeyondLimitCrashesTestVtable {
    pub destroy: unsafe fn(*mut SegmentedTableBaseDeathTestAllocateReadOnlySegmentBeyondLimitCrashesTest),
    pub delete: unsafe fn(*mut SegmentedTableBaseDeathTestAllocateReadOnlySegmentBeyondLimitCrashesTest),
    pub set_up: unsafe fn(*mut SegmentedTableBaseDeathTestAllocateReadOnlySegmentBeyondLimitCrashesTest),
    pub tear_down: unsafe fn(*mut SegmentedTableBaseDeathTestAllocateReadOnlySegmentBeyondLimitCrashesTest),
    pub test_body: unsafe fn(*mut SegmentedTableBaseDeathTestAllocateReadOnlySegmentBeyondLimitCrashesTest),
    pub setup: unsafe fn(
        *mut SegmentedTableBaseDeathTestAllocateReadOnlySegmentBeyondLimitCrashesTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static SEGMENTED_TABLE_BASE_DEATH_TEST_ALLOCATE_READ_ONLY_SEGMENT_BEYOND_LIMIT_CRASHES_TEST_VTABLE: rt::Const<(
    rt::VTable<SegmentedTableBaseDeathTestAllocateReadOnlySegmentBeyondLimitCrashesTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: SegmentedTableBaseDeathTestAllocateReadOnlySegmentBeyondLimitCrashesTestVtable {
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
