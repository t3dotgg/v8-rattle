// Copyright 2021 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/heap/marking-progress-tracker-unittest.cc

use std::ptr;
use crate::lib::memory::{
    UniquePtrMarkingProgressTrackerDefaultDisabledTest, UniquePtrMarkingProgressTrackerEnabledAfterExplicitEnableTest,
    UniquePtrMarkingProgressTrackerGetNextChunkToMarkIncrementsTest, UniquePtrMarkingProgressTrackerNumberOfChunksTest,
    UniquePtrMarkingProgressTrackerResetIfEnabledOnDisabledTest,
    UniquePtrMarkingProgressTrackerResetIfEnabledOnEnabledTest, UniquePtrMarkingProgressTrackerZerothChunkFirstTest,
    allocator, make_unique,
};
use crate::lib::string::string;
use crate::src::heap::marking_progress_tracker::MarkingProgressTracker;
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    Test, TestInfo, TestSetupShouldBeSpelledSetUp, assert_true, expect_eq_2, expect_false_2, expect_true_2,
};
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, SuiteApiResolver, TestFactoryImpl,
};
use crate::third_party::googletest::src::googletest::src::gtest::{get_test_type_id, make_and_register_test_info};
use rt::{Place as _, Ptr, Text as _};

pub const OBJECT_SIZE: usize = 1 << 18;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MarkingProgressTrackerDefaultDisabledTest {
    pub base: Test,
}

rt::derives!(MarkingProgressTrackerDefaultDisabledTest, base: Test);

impl MarkingProgressTrackerDefaultDisabledTest {
    pub unsafe fn test_body(&self) {
        let progress_tracker = MarkingProgressTracker::new();
        expect_false_2!(
            progress_tracker.is_enabled(),
            c"../../test/unittests/heap/marking-progress-tracker-unittest.cc",
            c"progress_tracker.IsEnabled()",
            16
        );
    }
}

pub static TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_test_info() {
    *TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"MarkingProgressTracker".p(), rt::zeroed!(allocator<i8>))).0), c"DefaultDisabled".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/heap/marking-progress-tracker-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 14)).0), get_test_type_id(), SuiteApiResolver::<Test>::get_set_up_case_or_suite(c"../../test/unittests/heap/marking-progress-tracker-unittest.cc".p(), 14), SuiteApiResolver::<Test>::get_tear_down_case_or_suite(c"../../test/unittests/heap/marking-progress-tracker-unittest.cc".p(), 14), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrMarkingProgressTrackerDefaultDisabledTest>(TestFactoryImpl::<MarkingProgressTrackerDefaultDisabledTest>::new_marking_progress_tracker_default_disabled_test())).0).release().cast())
    };
}

impl MarkingProgressTrackerDefaultDisabledTest {
    #[inline]
    pub unsafe fn construct(&self) {
        Test::construct(self);
        self.m().vptr = Ptr::new(rt::table!(MARKING_PROGRESS_TRACKER_DEFAULT_DISABLED_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { Test::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MarkingProgressTrackerDefaultDisabledTestVtable {
    pub destroy: unsafe fn(*mut MarkingProgressTrackerDefaultDisabledTest),
    pub delete: unsafe fn(*mut MarkingProgressTrackerDefaultDisabledTest),
    pub set_up: unsafe fn(*mut MarkingProgressTrackerDefaultDisabledTest),
    pub tear_down: unsafe fn(*mut MarkingProgressTrackerDefaultDisabledTest),
    pub test_body: unsafe fn(*mut MarkingProgressTrackerDefaultDisabledTest),
    pub setup: unsafe fn(*mut MarkingProgressTrackerDefaultDisabledTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static MARKING_PROGRESS_TRACKER_DEFAULT_DISABLED_TEST_VTABLE: rt::Const<(
    rt::VTable<MarkingProgressTrackerDefaultDisabledTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: MarkingProgressTrackerDefaultDisabledTestVtable {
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
pub struct MarkingProgressTrackerEnabledAfterExplicitEnableTest {
    pub base: Test,
}

rt::derives!(MarkingProgressTrackerEnabledAfterExplicitEnableTest, base: Test);

impl MarkingProgressTrackerEnabledAfterExplicitEnableTest {
    pub unsafe fn test_body(&self) {
        let progress_tracker = MarkingProgressTracker::new();
        progress_tracker.enable(OBJECT_SIZE);
        expect_true_2!(
            progress_tracker.is_enabled(),
            c"../../test/unittests/heap/marking-progress-tracker-unittest.cc",
            c"progress_tracker.IsEnabled()",
            22
        );
    }
}

pub static MARKING_PROGRESS_TRACKER_ENABLED_AFTER_EXPLICIT_ENABLE_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_marking_progress_tracker_enabled_after_explicit_enable_test_test_info() {
    *MARKING_PROGRESS_TRACKER_ENABLED_AFTER_EXPLICIT_ENABLE_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"MarkingProgressTracker".p(), rt::zeroed!(allocator<i8>))).0), c"EnabledAfterExplicitEnable".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/heap/marking-progress-tracker-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 19)).0), get_test_type_id(), SuiteApiResolver::<Test>::get_set_up_case_or_suite(c"../../test/unittests/heap/marking-progress-tracker-unittest.cc".p(), 19), SuiteApiResolver::<Test>::get_tear_down_case_or_suite(c"../../test/unittests/heap/marking-progress-tracker-unittest.cc".p(), 19), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrMarkingProgressTrackerEnabledAfterExplicitEnableTest>(TestFactoryImpl::<MarkingProgressTrackerEnabledAfterExplicitEnableTest>::new_marking_progress_tracker_enabled_after_explicit_enable_test())).0).release().cast())
    };
}

impl MarkingProgressTrackerEnabledAfterExplicitEnableTest {
    #[inline]
    pub unsafe fn construct(&self) {
        Test::construct(self);
        self.m().vptr = Ptr::new(rt::table!(MARKING_PROGRESS_TRACKER_ENABLED_AFTER_EXPLICIT_ENABLE_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { Test::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MarkingProgressTrackerEnabledAfterExplicitEnableTestVtable {
    pub destroy: unsafe fn(*mut MarkingProgressTrackerEnabledAfterExplicitEnableTest),
    pub delete: unsafe fn(*mut MarkingProgressTrackerEnabledAfterExplicitEnableTest),
    pub set_up: unsafe fn(*mut MarkingProgressTrackerEnabledAfterExplicitEnableTest),
    pub tear_down: unsafe fn(*mut MarkingProgressTrackerEnabledAfterExplicitEnableTest),
    pub test_body: unsafe fn(*mut MarkingProgressTrackerEnabledAfterExplicitEnableTest),
    pub setup:
        unsafe fn(*mut MarkingProgressTrackerEnabledAfterExplicitEnableTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static MARKING_PROGRESS_TRACKER_ENABLED_AFTER_EXPLICIT_ENABLE_TEST_VTABLE: rt::Const<(
    rt::VTable<MarkingProgressTrackerEnabledAfterExplicitEnableTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: MarkingProgressTrackerEnabledAfterExplicitEnableTestVtable {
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
pub struct MarkingProgressTrackerZerothChunkFirstTest {
    pub base: Test,
}

rt::derives!(MarkingProgressTrackerZerothChunkFirstTest, base: Test);

impl MarkingProgressTrackerZerothChunkFirstTest {
    pub unsafe fn test_body(&self) {
        let progress_tracker = MarkingProgressTracker::new();
        progress_tracker.enable(OBJECT_SIZE);
        assert_true!(
            progress_tracker.is_enabled(),
            c"../../test/unittests/heap/marking-progress-tracker-unittest.cc",
            c"progress_tracker.IsEnabled()",
            28
        );
        expect_eq_2!(
            Ptr::to(&mut 0),
            Ptr::to(&mut progress_tracker.get_next_chunk_to_mark()),
            u32,
            usize,
            c"0u",
            c"progress_tracker.GetNextChunkToMark()",
            c"../../test/unittests/heap/marking-progress-tracker-unittest.cc",
            29
        );
    }
}

pub static MARKING_PROGRESS_TRACKER_ZEROTH_CHUNK_FIRST_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_marking_progress_tracker_zeroth_chunk_first_test_test_info() {
    *MARKING_PROGRESS_TRACKER_ZEROTH_CHUNK_FIRST_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"MarkingProgressTracker".p(), rt::zeroed!(allocator<i8>))).0), c"ZerothChunkFirst".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/heap/marking-progress-tracker-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 25)).0), get_test_type_id(), SuiteApiResolver::<Test>::get_set_up_case_or_suite(c"../../test/unittests/heap/marking-progress-tracker-unittest.cc".p(), 25), SuiteApiResolver::<Test>::get_tear_down_case_or_suite(c"../../test/unittests/heap/marking-progress-tracker-unittest.cc".p(), 25), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrMarkingProgressTrackerZerothChunkFirstTest>(TestFactoryImpl::<MarkingProgressTrackerZerothChunkFirstTest>::new_marking_progress_tracker_zeroth_chunk_first_test())).0).release().cast())
    };
}

impl MarkingProgressTrackerZerothChunkFirstTest {
    #[inline]
    pub unsafe fn construct(&self) {
        Test::construct(self);
        self.m().vptr = Ptr::new(rt::table!(MARKING_PROGRESS_TRACKER_ZEROTH_CHUNK_FIRST_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { Test::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MarkingProgressTrackerZerothChunkFirstTestVtable {
    pub destroy: unsafe fn(*mut MarkingProgressTrackerZerothChunkFirstTest),
    pub delete: unsafe fn(*mut MarkingProgressTrackerZerothChunkFirstTest),
    pub set_up: unsafe fn(*mut MarkingProgressTrackerZerothChunkFirstTest),
    pub tear_down: unsafe fn(*mut MarkingProgressTrackerZerothChunkFirstTest),
    pub test_body: unsafe fn(*mut MarkingProgressTrackerZerothChunkFirstTest),
    pub setup: unsafe fn(*mut MarkingProgressTrackerZerothChunkFirstTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static MARKING_PROGRESS_TRACKER_ZEROTH_CHUNK_FIRST_TEST_VTABLE: rt::Const<(
    rt::VTable<MarkingProgressTrackerZerothChunkFirstTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: MarkingProgressTrackerZerothChunkFirstTestVtable {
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
pub struct MarkingProgressTrackerNumberOfChunksTest {
    pub base: Test,
}

rt::derives!(MarkingProgressTrackerNumberOfChunksTest, base: Test);

impl MarkingProgressTrackerNumberOfChunksTest {
    pub unsafe fn test_body(&self) {
        let progress_tracker = MarkingProgressTracker::new();
        progress_tracker.enable(OBJECT_SIZE);
        assert_true!(
            progress_tracker.is_enabled(),
            c"../../test/unittests/heap/marking-progress-tracker-unittest.cc",
            c"progress_tracker.IsEnabled()",
            35
        );
        expect_eq_2!(
            Ptr::to(&mut ((OBJECT_SIZE + MarkingProgressTracker::CHUNK_SIZE - 1) / MarkingProgressTracker::CHUNK_SIZE)),
            Ptr::to(&mut progress_tracker.total_number_of_chunks()),
            usize,
            usize,
            c"(kObjectSize + MarkingProgressTracker::kChunkSize - 1) / MarkingProgressTracker::kChunkSize",
            c"progress_tracker.TotalNumberOfChunks()",
            c"../../test/unittests/heap/marking-progress-tracker-unittest.cc",
            38
        );
    }
}

pub static MARKING_PROGRESS_TRACKER_NUMBER_OF_CHUNKS_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_marking_progress_tracker_number_of_chunks_test_test_info() {
    *MARKING_PROGRESS_TRACKER_NUMBER_OF_CHUNKS_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"MarkingProgressTracker".p(), rt::zeroed!(allocator<i8>))).0), c"NumberOfChunks".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/heap/marking-progress-tracker-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 32)).0), get_test_type_id(), SuiteApiResolver::<Test>::get_set_up_case_or_suite(c"../../test/unittests/heap/marking-progress-tracker-unittest.cc".p(), 32), SuiteApiResolver::<Test>::get_tear_down_case_or_suite(c"../../test/unittests/heap/marking-progress-tracker-unittest.cc".p(), 32), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrMarkingProgressTrackerNumberOfChunksTest>(TestFactoryImpl::<MarkingProgressTrackerNumberOfChunksTest>::new_marking_progress_tracker_number_of_chunks_test())).0).release().cast())
    };
}

impl MarkingProgressTrackerNumberOfChunksTest {
    #[inline]
    pub unsafe fn construct(&self) {
        Test::construct(self);
        self.m().vptr = Ptr::new(rt::table!(MARKING_PROGRESS_TRACKER_NUMBER_OF_CHUNKS_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { Test::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MarkingProgressTrackerNumberOfChunksTestVtable {
    pub destroy: unsafe fn(*mut MarkingProgressTrackerNumberOfChunksTest),
    pub delete: unsafe fn(*mut MarkingProgressTrackerNumberOfChunksTest),
    pub set_up: unsafe fn(*mut MarkingProgressTrackerNumberOfChunksTest),
    pub tear_down: unsafe fn(*mut MarkingProgressTrackerNumberOfChunksTest),
    pub test_body: unsafe fn(*mut MarkingProgressTrackerNumberOfChunksTest),
    pub setup: unsafe fn(*mut MarkingProgressTrackerNumberOfChunksTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static MARKING_PROGRESS_TRACKER_NUMBER_OF_CHUNKS_TEST_VTABLE: rt::Const<(
    rt::VTable<MarkingProgressTrackerNumberOfChunksTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: MarkingProgressTrackerNumberOfChunksTestVtable {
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
pub struct MarkingProgressTrackerGetNextChunkToMarkIncrementsTest {
    pub base: Test,
}

rt::derives!(MarkingProgressTrackerGetNextChunkToMarkIncrementsTest, base: Test);

impl MarkingProgressTrackerGetNextChunkToMarkIncrementsTest {
    pub unsafe fn test_body(&self) {
        let progress_tracker = MarkingProgressTracker::new();
        progress_tracker.enable(OBJECT_SIZE);
        let num_chunks = progress_tracker.total_number_of_chunks();
        assert_true!(
            progress_tracker.is_enabled(),
            c"../../test/unittests/heap/marking-progress-tracker-unittest.cc",
            c"progress_tracker.IsEnabled()",
            45
        );
        let mut i: usize = 0;
        while i < num_chunks {
            {
                expect_eq_2!(
                    Ptr::to(&mut progress_tracker.get_next_chunk_to_mark()),
                    i.p(),
                    usize,
                    usize,
                    c"progress_tracker.GetNextChunkToMark()",
                    c"i",
                    c"../../test/unittests/heap/marking-progress-tracker-unittest.cc",
                    47
                );
            }
            i = i.wrapping_add(1);
        }
    }
}

pub static MARKING_PROGRESS_TRACKER_GET_NEXT_CHUNK_TO_MARK_INCREMENTS_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_marking_progress_tracker_get_next_chunk_to_mark_increments_test_test_info() {
    *MARKING_PROGRESS_TRACKER_GET_NEXT_CHUNK_TO_MARK_INCREMENTS_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"MarkingProgressTracker".p(), rt::zeroed!(allocator<i8>))).0), c"GetNextChunkToMarkIncrements".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/heap/marking-progress-tracker-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 41)).0), get_test_type_id(), SuiteApiResolver::<Test>::get_set_up_case_or_suite(c"../../test/unittests/heap/marking-progress-tracker-unittest.cc".p(), 41), SuiteApiResolver::<Test>::get_tear_down_case_or_suite(c"../../test/unittests/heap/marking-progress-tracker-unittest.cc".p(), 41), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrMarkingProgressTrackerGetNextChunkToMarkIncrementsTest>(TestFactoryImpl::<MarkingProgressTrackerGetNextChunkToMarkIncrementsTest>::new_marking_progress_tracker_get_next_chunk_to_mark_increments_test())).0).release().cast())
    };
}

impl MarkingProgressTrackerGetNextChunkToMarkIncrementsTest {
    #[inline]
    pub unsafe fn construct(&self) {
        Test::construct(self);
        self.m().vptr = Ptr::new(rt::table!(MARKING_PROGRESS_TRACKER_GET_NEXT_CHUNK_TO_MARK_INCREMENTS_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { Test::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MarkingProgressTrackerGetNextChunkToMarkIncrementsTestVtable {
    pub destroy: unsafe fn(*mut MarkingProgressTrackerGetNextChunkToMarkIncrementsTest),
    pub delete: unsafe fn(*mut MarkingProgressTrackerGetNextChunkToMarkIncrementsTest),
    pub set_up: unsafe fn(*mut MarkingProgressTrackerGetNextChunkToMarkIncrementsTest),
    pub tear_down: unsafe fn(*mut MarkingProgressTrackerGetNextChunkToMarkIncrementsTest),
    pub test_body: unsafe fn(*mut MarkingProgressTrackerGetNextChunkToMarkIncrementsTest),
    pub setup:
        unsafe fn(*mut MarkingProgressTrackerGetNextChunkToMarkIncrementsTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static MARKING_PROGRESS_TRACKER_GET_NEXT_CHUNK_TO_MARK_INCREMENTS_TEST_VTABLE: rt::Const<(
    rt::VTable<MarkingProgressTrackerGetNextChunkToMarkIncrementsTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: MarkingProgressTrackerGetNextChunkToMarkIncrementsTestVtable {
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
pub struct MarkingProgressTrackerResetIfEnabledOnDisabledTest {
    pub base: Test,
}

rt::derives!(MarkingProgressTrackerResetIfEnabledOnDisabledTest, base: Test);

impl MarkingProgressTrackerResetIfEnabledOnDisabledTest {
    pub unsafe fn test_body(&self) {
        let progress_tracker = MarkingProgressTracker::new();
        progress_tracker.reset_if_enabled();
        expect_false_2!(
            progress_tracker.is_enabled(),
            c"../../test/unittests/heap/marking-progress-tracker-unittest.cc",
            c"progress_tracker.IsEnabled()",
            54
        );
    }
}

pub static MARKING_PROGRESS_TRACKER_RESET_IF_ENABLED_ON_DISABLED_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_marking_progress_tracker_reset_if_enabled_on_disabled_test_test_info() {
    *MARKING_PROGRESS_TRACKER_RESET_IF_ENABLED_ON_DISABLED_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"MarkingProgressTracker".p(), rt::zeroed!(allocator<i8>))).0), c"ResetIfEnabledOnDisabled".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/heap/marking-progress-tracker-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 51)).0), get_test_type_id(), SuiteApiResolver::<Test>::get_set_up_case_or_suite(c"../../test/unittests/heap/marking-progress-tracker-unittest.cc".p(), 51), SuiteApiResolver::<Test>::get_tear_down_case_or_suite(c"../../test/unittests/heap/marking-progress-tracker-unittest.cc".p(), 51), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrMarkingProgressTrackerResetIfEnabledOnDisabledTest>(TestFactoryImpl::<MarkingProgressTrackerResetIfEnabledOnDisabledTest>::new_marking_progress_tracker_reset_if_enabled_on_disabled_test())).0).release().cast())
    };
}

impl MarkingProgressTrackerResetIfEnabledOnDisabledTest {
    #[inline]
    pub unsafe fn construct(&self) {
        Test::construct(self);
        self.m().vptr = Ptr::new(rt::table!(MARKING_PROGRESS_TRACKER_RESET_IF_ENABLED_ON_DISABLED_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { Test::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MarkingProgressTrackerResetIfEnabledOnDisabledTestVtable {
    pub destroy: unsafe fn(*mut MarkingProgressTrackerResetIfEnabledOnDisabledTest),
    pub delete: unsafe fn(*mut MarkingProgressTrackerResetIfEnabledOnDisabledTest),
    pub set_up: unsafe fn(*mut MarkingProgressTrackerResetIfEnabledOnDisabledTest),
    pub tear_down: unsafe fn(*mut MarkingProgressTrackerResetIfEnabledOnDisabledTest),
    pub test_body: unsafe fn(*mut MarkingProgressTrackerResetIfEnabledOnDisabledTest),
    pub setup: unsafe fn(*mut MarkingProgressTrackerResetIfEnabledOnDisabledTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static MARKING_PROGRESS_TRACKER_RESET_IF_ENABLED_ON_DISABLED_TEST_VTABLE: rt::Const<(
    rt::VTable<MarkingProgressTrackerResetIfEnabledOnDisabledTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: MarkingProgressTrackerResetIfEnabledOnDisabledTestVtable {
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
pub struct MarkingProgressTrackerResetIfEnabledOnEnabledTest {
    pub base: Test,
}

rt::derives!(MarkingProgressTrackerResetIfEnabledOnEnabledTest, base: Test);

impl MarkingProgressTrackerResetIfEnabledOnEnabledTest {
    pub unsafe fn test_body(&self) {
        let progress_tracker = MarkingProgressTracker::new();
        progress_tracker.enable(OBJECT_SIZE);
        progress_tracker.get_next_chunk_to_mark();
        progress_tracker.reset_if_enabled();
        assert_true!(
            progress_tracker.is_enabled(),
            c"../../test/unittests/heap/marking-progress-tracker-unittest.cc",
            c"progress_tracker.IsEnabled()",
            62
        );
        expect_eq_2!(
            Ptr::to(&mut 0),
            Ptr::to(&mut progress_tracker.get_next_chunk_to_mark()),
            u32,
            usize,
            c"0u",
            c"progress_tracker.GetNextChunkToMark()",
            c"../../test/unittests/heap/marking-progress-tracker-unittest.cc",
            63
        );
    }
}

pub static MARKING_PROGRESS_TRACKER_RESET_IF_ENABLED_ON_ENABLED_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_marking_progress_tracker_reset_if_enabled_on_enabled_test_test_info() {
    *MARKING_PROGRESS_TRACKER_RESET_IF_ENABLED_ON_ENABLED_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"MarkingProgressTracker".p(), rt::zeroed!(allocator<i8>))).0), c"ResetIfEnabledOnEnabled".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/heap/marking-progress-tracker-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 57)).0), get_test_type_id(), SuiteApiResolver::<Test>::get_set_up_case_or_suite(c"../../test/unittests/heap/marking-progress-tracker-unittest.cc".p(), 57), SuiteApiResolver::<Test>::get_tear_down_case_or_suite(c"../../test/unittests/heap/marking-progress-tracker-unittest.cc".p(), 57), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrMarkingProgressTrackerResetIfEnabledOnEnabledTest>(TestFactoryImpl::<MarkingProgressTrackerResetIfEnabledOnEnabledTest>::new_marking_progress_tracker_reset_if_enabled_on_enabled_test())).0).release().cast())
    };
}

impl MarkingProgressTrackerResetIfEnabledOnEnabledTest {
    #[inline]
    pub unsafe fn construct(&self) {
        Test::construct(self);
        self.m().vptr = Ptr::new(rt::table!(MARKING_PROGRESS_TRACKER_RESET_IF_ENABLED_ON_ENABLED_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { Test::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MarkingProgressTrackerResetIfEnabledOnEnabledTestVtable {
    pub destroy: unsafe fn(*mut MarkingProgressTrackerResetIfEnabledOnEnabledTest),
    pub delete: unsafe fn(*mut MarkingProgressTrackerResetIfEnabledOnEnabledTest),
    pub set_up: unsafe fn(*mut MarkingProgressTrackerResetIfEnabledOnEnabledTest),
    pub tear_down: unsafe fn(*mut MarkingProgressTrackerResetIfEnabledOnEnabledTest),
    pub test_body: unsafe fn(*mut MarkingProgressTrackerResetIfEnabledOnEnabledTest),
    pub setup: unsafe fn(*mut MarkingProgressTrackerResetIfEnabledOnEnabledTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static MARKING_PROGRESS_TRACKER_RESET_IF_ENABLED_ON_ENABLED_TEST_VTABLE: rt::Const<(
    rt::VTable<MarkingProgressTrackerResetIfEnabledOnEnabledTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: MarkingProgressTrackerResetIfEnabledOnEnabledTestVtable {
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
