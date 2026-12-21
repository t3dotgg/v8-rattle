// Copyright 2026 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/heap/pending-allocations-unittest.cc

use std::ptr;
use crate::lib::memory::{UniquePtrYoungPendingAllocationsTestBasicTrackingAndSnapshotTest, allocator, make_unique};
use crate::lib::string::string;
use crate::src::flags::flags::V8_FLAGS;
use crate::src::heap::pending_allocations::{YoungPendingAllocations, YoungPendingAllocationsSnapshot};
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::get_type_id_test_with_heap_internals;
use crate::test_::unittests::heap::heap_utils::TestWithHeapInternals;
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    Test, TestInfo, TestSetupShouldBeSpelledSetUp, expect_eq, expect_eq_2, expect_false, expect_true,
};
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, SuiteApiResolver, TestFactoryImpl,
};
use crate::third_party::googletest::src::googletest::src::gtest::make_and_register_test_info;
use rt::{Place as _, Ptr, Text as _};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct YoungPendingAllocationsTestBasicTrackingAndSnapshotTest {
    pub base: TestWithHeapInternals,
}

rt::derives!(YoungPendingAllocationsTestBasicTrackingAndSnapshotTest, base: TestWithHeapInternals);

impl YoungPendingAllocationsTestBasicTrackingAndSnapshotTest {
    pub unsafe fn test_body(&self) {
        if !V8_FLAGS.incremental_marking.to_value() {
            return;
        }
        self.simulate_incremental_marking(false);
        rt::object!(young = YoungPendingAllocations::construct(self.heap()));
        let mut snap = YoungPendingAllocationsSnapshot::new();
        young.update_snapshot_if_outdated(snap.p());
        expect_false!(
            snap.contains(100),
            c"../../test/unittests/heap/pending-allocations-unittest.cc",
            c"snap.Contains(100)",
            26
        );
        expect_false!(
            young.contains_synchronized(100),
            c"../../test/unittests/heap/pending-allocations-unittest.cc",
            c"young.ContainsSynchronized(100)",
            27
        );
        expect_eq!(
            snap.version.p(),
            Ptr::to(&mut 1),
            usize,
            u32,
            c"snap.version",
            c"1u",
            c"../../test/unittests/heap/pending-allocations-unittest.cc",
            28
        );
        young.update_lab(100, 200);
        young.update_snapshot_if_outdated(snap.p());
        expect_true!(
            snap.contains(100),
            c"../../test/unittests/heap/pending-allocations-unittest.cc",
            c"snap.Contains(100)",
            32
        );
        expect_true!(
            snap.contains(150),
            c"../../test/unittests/heap/pending-allocations-unittest.cc",
            c"snap.Contains(150)",
            33
        );
        expect_false!(
            snap.contains(200),
            c"../../test/unittests/heap/pending-allocations-unittest.cc",
            c"snap.Contains(200)",
            34
        );
        expect_true!(
            young.contains_synchronized(150),
            c"../../test/unittests/heap/pending-allocations-unittest.cc",
            c"young.ContainsSynchronized(150)",
            35
        );
        expect_eq!(
            snap.version.p(),
            Ptr::to(&mut 2),
            usize,
            u32,
            c"snap.version",
            c"2u",
            c"../../test/unittests/heap/pending-allocations-unittest.cc",
            36
        );
        young.update_large_object(300);
        young.update_snapshot_if_outdated(snap.p());
        expect_true!(
            snap.contains(150),
            c"../../test/unittests/heap/pending-allocations-unittest.cc",
            c"snap.Contains(150)",
            40
        );
        expect_true!(
            snap.contains(300),
            c"../../test/unittests/heap/pending-allocations-unittest.cc",
            c"snap.Contains(300)",
            41
        );
        expect_false!(
            snap.contains(301),
            c"../../test/unittests/heap/pending-allocations-unittest.cc",
            c"snap.Contains(301)",
            42
        );
        expect_true!(
            young.contains_synchronized(300),
            c"../../test/unittests/heap/pending-allocations-unittest.cc",
            c"young.ContainsSynchronized(300)",
            43
        );
        expect_eq!(
            snap.version.p(),
            Ptr::to(&mut 3),
            usize,
            u32,
            c"snap.version",
            c"3u",
            c"../../test/unittests/heap/pending-allocations-unittest.cc",
            44
        );
        young.remove_lab();
        young.update_snapshot_if_outdated(snap.p());
        expect_false!(
            snap.contains(150),
            c"../../test/unittests/heap/pending-allocations-unittest.cc",
            c"snap.Contains(150)",
            48
        );
        expect_true!(
            snap.contains(300),
            c"../../test/unittests/heap/pending-allocations-unittest.cc",
            c"snap.Contains(300)",
            49
        );
        expect_eq!(
            snap.version.p(),
            Ptr::to(&mut 4),
            usize,
            u32,
            c"snap.version",
            c"4u",
            c"../../test/unittests/heap/pending-allocations-unittest.cc",
            50
        );
        young.remove_large_object();
        young.update_snapshot_if_outdated(snap.p());
        expect_false!(
            snap.contains(300),
            c"../../test/unittests/heap/pending-allocations-unittest.cc",
            c"snap.Contains(300)",
            54
        );
        expect_false!(
            young.contains_synchronized(300),
            c"../../test/unittests/heap/pending-allocations-unittest.cc",
            c"young.ContainsSynchronized(300)",
            55
        );
        expect_eq_2!(
            snap.version.p(),
            Ptr::to(&mut 5),
            usize,
            u32,
            c"snap.version",
            c"5u",
            c"../../test/unittests/heap/pending-allocations-unittest.cc",
            56
        );
    }
}

pub static TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_test_info() {
    *TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"YoungPendingAllocationsTest".p(), rt::zeroed!(allocator<i8>))).0), c"BasicTrackingAndSnapshot".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/heap/pending-allocations-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 17)).0), get_type_id_test_with_heap_internals(), SuiteApiResolver::<TestWithHeapInternals>::get_set_up_case_or_suite(c"../../test/unittests/heap/pending-allocations-unittest.cc".p(), 17), SuiteApiResolver::<TestWithHeapInternals>::get_tear_down_case_or_suite(c"../../test/unittests/heap/pending-allocations-unittest.cc".p(), 17), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrYoungPendingAllocationsTestBasicTrackingAndSnapshotTest>(TestFactoryImpl::<YoungPendingAllocationsTestBasicTrackingAndSnapshotTest>::new_young_pending_allocations_test_basic_tracking_and_snapshot_test())).0).release().cast())
    };
}

impl YoungPendingAllocationsTestBasicTrackingAndSnapshotTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithHeapInternals::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(YOUNG_PENDING_ALLOCATIONS_TEST_BASIC_TRACKING_AND_SNAPSHOT_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithHeapInternals::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct YoungPendingAllocationsTestBasicTrackingAndSnapshotTestVtable {
    pub destroy: unsafe fn(*mut YoungPendingAllocationsTestBasicTrackingAndSnapshotTest),
    pub delete: unsafe fn(*mut YoungPendingAllocationsTestBasicTrackingAndSnapshotTest),
    pub set_up: unsafe fn(*mut YoungPendingAllocationsTestBasicTrackingAndSnapshotTest),
    pub tear_down: unsafe fn(*mut YoungPendingAllocationsTestBasicTrackingAndSnapshotTest),
    pub test_body: unsafe fn(*mut YoungPendingAllocationsTestBasicTrackingAndSnapshotTest),
    pub setup:
        unsafe fn(*mut YoungPendingAllocationsTestBasicTrackingAndSnapshotTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static YOUNG_PENDING_ALLOCATIONS_TEST_BASIC_TRACKING_AND_SNAPSHOT_TEST_VTABLE: rt::Const<(
    rt::VTable<YoungPendingAllocationsTestBasicTrackingAndSnapshotTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: YoungPendingAllocationsTestBasicTrackingAndSnapshotTestVtable {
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
