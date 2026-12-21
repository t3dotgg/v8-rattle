// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/heap/cppgc/ephemeron-pair-unittest.cc

use std::ptr;
use crate::include::cppgc::allocation::{
    New, make_garbage_collected, make_garbage_collected_4, make_garbage_collected_allocation_handle,
};
use crate::include::cppgc::common::EmbedderStackState;
use crate::include::cppgc::garbage_collected::GarbageCollectedMixin;
use crate::include::cppgc::heap::{HeapMarkingType, HeapSweepingType};
use crate::include::cppgc::internal::pointer_policies::StrongPersistentPolicy;
use crate::include::cppgc::persistent::BasicPersistent;
use crate::include::cppgc::platform::Platform;
use crate::include::cppgc::trace_trait::Trace;
use crate::include::cppgc::visitor::{EphemeronPair, Visitor};
use crate::include::v8_source_location::SourceLocation;
use crate::lib::memory::{
    UniquePtrEphemeronPairGCTestEphemeronPairKeyAndValueAreClearedTest, UniquePtrEphemeronPairTestEmptyKeyTest,
    UniquePtrEphemeronPairTestEmptyValueTest, UniquePtrEphemeronPairTestEphemeronPairWithEmptyMixinValueTest,
    UniquePtrEphemeronPairTestEphemeronPairWithKeyInConstructionTest,
    UniquePtrEphemeronPairTestEphemeronPairWithMixinKeyTest, UniquePtrEphemeronPairTestTraceEphemeronDispatchTest,
    UniquePtrEphemeronPairTestValueMarkedWhenKeyIsMarkedTest, UniquePtrEphemeronPairTestValueNotMarkedBeforeKeyTest,
    UniquePtrEphemeronPairTestValueNotMarkedWhenKeyIsNotMarkedTest, allocator, default_delete, make_unique, unique_ptr,
};
use crate::lib::source_location::source_location;
use crate::lib::string::string;
use crate::src::copies::lib::memory::make_unique_marker;
use crate::src::heap::cppgc_internal::globals::AccessMode;
use crate::src::heap::cppgc_internal::heap::Heap;
use crate::src::heap::cppgc_internal::heap_base::HeapBase;
use crate::src::heap::cppgc_internal::heap_config::{CollectionType, IsForcedGC, MarkingConfig};
use crate::src::heap::cppgc_internal::heap_object_header::HeapObjectHeader;
use crate::src::heap::cppgc_internal::marker::Marker;
use crate::test_::unittests::copies::lib::source_location::{
    SOURCE_LOCATION_IMPL_104_VALUE, SOURCE_LOCATION_IMPL_18_VALUE, SOURCE_LOCATION_IMPL_193_VALUE,
    SOURCE_LOCATION_IMPL_225_VALUE, SOURCE_LOCATION_IMPL_372_VALUE, SOURCE_LOCATION_IMPL_373_VALUE,
    SOURCE_LOCATION_IMPL_382_VALUE, SOURCE_LOCATION_IMPL_471_VALUE, SOURCE_LOCATION_IMPL_581_VALUE,
    SOURCE_LOCATION_IMPL_596_VALUE,
};
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    get_type_id_ephemeron_pair_test, get_type_id_test_with_heap,
};
use crate::test_::unittests::heap::cppgc::tests::TestWithHeap;
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    AssertHelper, EqHelper, Test, TestInfo, TestSetupShouldBeSpelledSetUp, expect_eq_6, expect_false, expect_false_2,
    expect_ne_6, expect_true, expect_true_2,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::AssertionResult;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_test_part::TestPartResultType;
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, SuiteApiResolver, TestFactoryImpl,
};
use crate::third_party::googletest::src::googletest::src::gtest::make_and_register_test_info;
use rt::offset_of;
use rt::{Place as _, Ptr, Text as _};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GCed {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct EphemeronHolder {
    pub ephemeron_pair: EphemeronPair<GCed, GCed>,
}

impl EphemeronHolder {
    #[inline]
    pub unsafe fn construct(&self, key: Ptr<GCed>, value: Ptr<GCed>) { self.ephemeron_pair.construct(key, value); }

    #[inline]
    pub unsafe fn trace(&self, visitor: Ptr<Visitor>) { visitor.trace_ephemeron_pair(self.ephemeron_pair.p()); }

    #[inline]
    pub unsafe fn ephemeron_pair(&self) -> Ptr<EphemeronPair<GCed, GCed>> { self.ephemeron_pair.p() }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct EphemeronPairTest {
    pub base: TestWithHeap,
    pub marker: unique_ptr<Marker, default_delete<Marker>>,
}

rt::derives!(EphemeronPairTest, base: TestWithHeap);

impl EphemeronPairTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithHeap::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(EPHEMERON_PAIR_TEST_VTABLE));
        self.m().marker = unique_ptr::<Marker, default_delete<Marker>>::new();
    }

    #[inline]
    pub unsafe fn destroy(&self) {
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(EPHEMERON_PAIR_TEST_VTABLE));
        self.marker.destroy::<(), (), (), ()>();
        TestWithHeap::destroy(self);
    }

    pub const INCREMENTAL_PRECISE_MARKING_CONFIG: MarkingConfig = MarkingConfig {
        collection_type: CollectionType::Major,
        stack_state: EmbedderStackState::NoHeapPointers,
        marking_type: HeapMarkingType::Incremental,
        is_forced_gc: IsForcedGC::NotForced,
    };

    #[inline]
    pub unsafe fn finish_steps(&self) { while !self.single_step() {} }

    #[inline]
    pub unsafe fn finish_marking(&self) {
        self.marker.finish_marking(EmbedderStackState::NoHeapPointers);
        // Pretend do finish sweeping as StatsCollector verifies that Notify*
        // methods are called in the right order.
        Heap::from_mut(self.get_heap()).stats_collector().notify_sweeping_completed(HeapSweepingType::Incremental);
    }

    #[inline]
    pub unsafe fn initialize_marker(&self, heap: Ptr<HeapBase>, platform: Ptr<Platform>) {
        self.marker.assign_move::<(), (), ()>(Ptr::to(
            &mut rt::scoped(make_unique_marker(heap, platform, Self::INCREMENTAL_PRECISE_MARKING_CONFIG)).0,
        ));
        self.marker.start_marking();
    }

    #[inline]
    pub unsafe fn single_step(&self) -> bool {
        self.marker.incremental_marking_step_for_testing(EmbedderStackState::NoHeapPointers)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct EphemeronPairTestVtable {
    pub destroy: unsafe fn(*mut EphemeronPairTest),
    pub delete: unsafe fn(*mut EphemeronPairTest),
    pub set_up: unsafe fn(*mut EphemeronPairTest),
    pub tear_down: unsafe fn(*mut EphemeronPairTest),
    pub test_body: unsafe fn(*mut EphemeronPairTest),
    pub setup: unsafe fn(*mut EphemeronPairTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static EPHEMERON_PAIR_TEST_VTABLE: rt::Const<(rt::VTable<EphemeronPairTestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: EphemeronPairTestVtable {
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
pub struct EphemeronPairTestValueMarkedWhenKeyIsMarkedTest {
    pub base: EphemeronPairTest,
}

rt::derives!(EphemeronPairTestValueMarkedWhenKeyIsMarkedTest, base: EphemeronPairTest);

impl EphemeronPairTestValueMarkedWhenKeyIsMarkedTest {
    pub unsafe fn test_body(&self) {
        let mut key = make_garbage_collected::<GCed>(self.get_allocation_handle());
        let mut value = make_garbage_collected::<GCed>(self.get_allocation_handle());
        rt::object!(
            holder = BasicPersistent::<EphemeronHolder, StrongPersistentPolicy>::construct_ephemeron_holder(
                make_garbage_collected_allocation_handle::<EphemeronHolder, _, _, _, _>(
                    self.get_allocation_handle(),
                    key.p(),
                    value.p()
                ),
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_373_VALUE.p() })
            )
        );
        HeapObjectHeader::from_object_mut(key.cast()).try_mark_atomic();
        self.initialize_marker(
            Heap::from_mut(self.get_heap()).cast(),
            rt::scoped(self.get_platform_handle()).0.get().cast(),
        );
        self.finish_marking();
        expect_true_2!(
            HeapObjectHeader::from_object_mut(value.cast()).is_marked::<{ AccessMode::NonAtomic as u8 }>(),
            c"../../test/unittests/heap/cppgc/ephemeron-pair-unittest.cc",
            c"HeapObjectHeader::FromObject(value).IsMarked()",
            86
        );
    }
}

pub static TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_test_info() {
    *TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"EphemeronPairTest".p(), rt::zeroed!(allocator<i8>))).0), c"ValueMarkedWhenKeyIsMarked".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/heap/cppgc/ephemeron-pair-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 78)).0), get_type_id_ephemeron_pair_test(), SuiteApiResolver::<EphemeronPairTest>::get_set_up_case_or_suite_str(c"../../test/unittests/heap/cppgc/ephemeron-pair-unittest.cc".p(), 78), SuiteApiResolver::<EphemeronPairTest>::get_tear_down_case_or_suite_str(c"../../test/unittests/heap/cppgc/ephemeron-pair-unittest.cc".p(), 78), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrEphemeronPairTestValueMarkedWhenKeyIsMarkedTest>(TestFactoryImpl::<EphemeronPairTestValueMarkedWhenKeyIsMarkedTest>::new_ephemeron_pair_test_value_marked_when_key_is_marked_test())).0).release().cast())
    };
}

impl EphemeronPairTestValueMarkedWhenKeyIsMarkedTest {
    #[inline]
    pub unsafe fn construct(&self) {
        EphemeronPairTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(EPHEMERON_PAIR_TEST_VALUE_MARKED_WHEN_KEY_IS_MARKED_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { EphemeronPairTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct EphemeronPairTestValueMarkedWhenKeyIsMarkedTestVtable {
    pub destroy: unsafe fn(*mut EphemeronPairTestValueMarkedWhenKeyIsMarkedTest),
    pub delete: unsafe fn(*mut EphemeronPairTestValueMarkedWhenKeyIsMarkedTest),
    pub set_up: unsafe fn(*mut EphemeronPairTestValueMarkedWhenKeyIsMarkedTest),
    pub tear_down: unsafe fn(*mut EphemeronPairTestValueMarkedWhenKeyIsMarkedTest),
    pub test_body: unsafe fn(*mut EphemeronPairTestValueMarkedWhenKeyIsMarkedTest),
    pub setup: unsafe fn(*mut EphemeronPairTestValueMarkedWhenKeyIsMarkedTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static EPHEMERON_PAIR_TEST_VALUE_MARKED_WHEN_KEY_IS_MARKED_TEST_VTABLE: rt::Const<(
    rt::VTable<EphemeronPairTestValueMarkedWhenKeyIsMarkedTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: EphemeronPairTestValueMarkedWhenKeyIsMarkedTestVtable {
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
pub struct EphemeronPairTestValueNotMarkedWhenKeyIsNotMarkedTest {
    pub base: EphemeronPairTest,
}

rt::derives!(EphemeronPairTestValueNotMarkedWhenKeyIsNotMarkedTest, base: EphemeronPairTest);

impl EphemeronPairTestValueNotMarkedWhenKeyIsNotMarkedTest {
    pub unsafe fn test_body(&self) {
        let mut key = make_garbage_collected::<GCed>(self.get_allocation_handle());
        let mut value = make_garbage_collected::<GCed>(self.get_allocation_handle());
        rt::object!(
            holder = BasicPersistent::<EphemeronHolder, StrongPersistentPolicy>::construct_ephemeron_holder(
                make_garbage_collected_allocation_handle::<EphemeronHolder, _, _, _, _>(
                    self.get_allocation_handle(),
                    key.p(),
                    value.p()
                ),
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_372_VALUE.p() })
            )
        );
        self.initialize_marker(
            Heap::from_mut(self.get_heap()).cast(),
            rt::scoped(self.get_platform_handle()).0.get().cast(),
        );
        self.finish_marking();
        expect_false!(
            HeapObjectHeader::from_object_mut(key.cast()).is_marked::<{ AccessMode::NonAtomic as u8 }>(),
            c"../../test/unittests/heap/cppgc/ephemeron-pair-unittest.cc",
            c"HeapObjectHeader::FromObject(key).IsMarked()",
            96
        );
        expect_false_2!(
            HeapObjectHeader::from_object_mut(value.cast()).is_marked::<{ AccessMode::NonAtomic as u8 }>(),
            c"../../test/unittests/heap/cppgc/ephemeron-pair-unittest.cc",
            c"HeapObjectHeader::FromObject(value).IsMarked()",
            97
        );
    }
}

pub static EPHEMERON_PAIR_TEST_VALUE_NOT_MARKED_WHEN_KEY_IS_NOT_MARKED_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_ephemeron_pair_test_value_not_marked_when_key_is_not_marked_test_test_info() {
    *EPHEMERON_PAIR_TEST_VALUE_NOT_MARKED_WHEN_KEY_IS_NOT_MARKED_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"EphemeronPairTest".p(), rt::zeroed!(allocator<i8>))).0), c"ValueNotMarkedWhenKeyIsNotMarked".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/heap/cppgc/ephemeron-pair-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 89)).0), get_type_id_ephemeron_pair_test(), SuiteApiResolver::<EphemeronPairTest>::get_set_up_case_or_suite_str(c"../../test/unittests/heap/cppgc/ephemeron-pair-unittest.cc".p(), 89), SuiteApiResolver::<EphemeronPairTest>::get_tear_down_case_or_suite_str(c"../../test/unittests/heap/cppgc/ephemeron-pair-unittest.cc".p(), 89), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrEphemeronPairTestValueNotMarkedWhenKeyIsNotMarkedTest>(TestFactoryImpl::<EphemeronPairTestValueNotMarkedWhenKeyIsNotMarkedTest>::new_ephemeron_pair_test_value_not_marked_when_key_is_not_marked_test())).0).release().cast())
    };
}

impl EphemeronPairTestValueNotMarkedWhenKeyIsNotMarkedTest {
    #[inline]
    pub unsafe fn construct(&self) {
        EphemeronPairTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(EPHEMERON_PAIR_TEST_VALUE_NOT_MARKED_WHEN_KEY_IS_NOT_MARKED_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { EphemeronPairTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct EphemeronPairTestValueNotMarkedWhenKeyIsNotMarkedTestVtable {
    pub destroy: unsafe fn(*mut EphemeronPairTestValueNotMarkedWhenKeyIsNotMarkedTest),
    pub delete: unsafe fn(*mut EphemeronPairTestValueNotMarkedWhenKeyIsNotMarkedTest),
    pub set_up: unsafe fn(*mut EphemeronPairTestValueNotMarkedWhenKeyIsNotMarkedTest),
    pub tear_down: unsafe fn(*mut EphemeronPairTestValueNotMarkedWhenKeyIsNotMarkedTest),
    pub test_body: unsafe fn(*mut EphemeronPairTestValueNotMarkedWhenKeyIsNotMarkedTest),
    pub setup:
        unsafe fn(*mut EphemeronPairTestValueNotMarkedWhenKeyIsNotMarkedTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static EPHEMERON_PAIR_TEST_VALUE_NOT_MARKED_WHEN_KEY_IS_NOT_MARKED_TEST_VTABLE: rt::Const<(
    rt::VTable<EphemeronPairTestValueNotMarkedWhenKeyIsNotMarkedTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: EphemeronPairTestValueNotMarkedWhenKeyIsNotMarkedTestVtable {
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
pub struct EphemeronPairTestValueNotMarkedBeforeKeyTest {
    pub base: EphemeronPairTest,
}

rt::derives!(EphemeronPairTestValueNotMarkedBeforeKeyTest, base: EphemeronPairTest);

impl EphemeronPairTestValueNotMarkedBeforeKeyTest {
    pub unsafe fn test_body(&self) {
        let mut key = make_garbage_collected::<GCed>(self.get_allocation_handle());
        let mut value = make_garbage_collected::<GCed>(self.get_allocation_handle());
        rt::object!(
            holder = BasicPersistent::<EphemeronHolder, StrongPersistentPolicy>::construct_ephemeron_holder(
                make_garbage_collected_allocation_handle::<EphemeronHolder, _, _, _, _>(
                    self.get_allocation_handle(),
                    key.p(),
                    value.p()
                ),
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_18_VALUE.p() })
            )
        );
        self.initialize_marker(
            Heap::from_mut(self.get_heap()).cast(),
            rt::scoped(self.get_platform_handle()).0.get().cast(),
        );
        self.finish_steps();
        expect_false!(
            HeapObjectHeader::from_object_mut(value.cast()).is_marked::<{ AccessMode::NonAtomic as u8 }>(),
            c"../../test/unittests/heap/cppgc/ephemeron-pair-unittest.cc",
            c"HeapObjectHeader::FromObject(value).IsMarked()",
            107
        );
        HeapObjectHeader::from_object_mut(key.cast()).try_mark_atomic();
        self.finish_marking();
        expect_true_2!(
            HeapObjectHeader::from_object_mut(value.cast()).is_marked::<{ AccessMode::NonAtomic as u8 }>(),
            c"../../test/unittests/heap/cppgc/ephemeron-pair-unittest.cc",
            c"HeapObjectHeader::FromObject(value).IsMarked()",
            110
        );
    }
}

pub static EPHEMERON_PAIR_TEST_VALUE_NOT_MARKED_BEFORE_KEY_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_ephemeron_pair_test_value_not_marked_before_key_test_test_info() {
    *EPHEMERON_PAIR_TEST_VALUE_NOT_MARKED_BEFORE_KEY_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"EphemeronPairTest".p(), rt::zeroed!(allocator<i8>))).0), c"ValueNotMarkedBeforeKey".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/heap/cppgc/ephemeron-pair-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 100)).0), get_type_id_ephemeron_pair_test(), SuiteApiResolver::<EphemeronPairTest>::get_set_up_case_or_suite_str(c"../../test/unittests/heap/cppgc/ephemeron-pair-unittest.cc".p(), 100), SuiteApiResolver::<EphemeronPairTest>::get_tear_down_case_or_suite_str(c"../../test/unittests/heap/cppgc/ephemeron-pair-unittest.cc".p(), 100), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrEphemeronPairTestValueNotMarkedBeforeKeyTest>(TestFactoryImpl::<EphemeronPairTestValueNotMarkedBeforeKeyTest>::new_ephemeron_pair_test_value_not_marked_before_key_test())).0).release().cast())
    };
}

impl EphemeronPairTestValueNotMarkedBeforeKeyTest {
    #[inline]
    pub unsafe fn construct(&self) {
        EphemeronPairTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(EPHEMERON_PAIR_TEST_VALUE_NOT_MARKED_BEFORE_KEY_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { EphemeronPairTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct EphemeronPairTestValueNotMarkedBeforeKeyTestVtable {
    pub destroy: unsafe fn(*mut EphemeronPairTestValueNotMarkedBeforeKeyTest),
    pub delete: unsafe fn(*mut EphemeronPairTestValueNotMarkedBeforeKeyTest),
    pub set_up: unsafe fn(*mut EphemeronPairTestValueNotMarkedBeforeKeyTest),
    pub tear_down: unsafe fn(*mut EphemeronPairTestValueNotMarkedBeforeKeyTest),
    pub test_body: unsafe fn(*mut EphemeronPairTestValueNotMarkedBeforeKeyTest),
    pub setup: unsafe fn(*mut EphemeronPairTestValueNotMarkedBeforeKeyTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static EPHEMERON_PAIR_TEST_VALUE_NOT_MARKED_BEFORE_KEY_TEST_VTABLE: rt::Const<(
    rt::VTable<EphemeronPairTestValueNotMarkedBeforeKeyTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: EphemeronPairTestValueNotMarkedBeforeKeyTestVtable {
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
pub struct EphemeronPairTestTraceEphemeronDispatchTest {
    pub base: EphemeronPairTest,
}

rt::derives!(EphemeronPairTestTraceEphemeronDispatchTest, base: EphemeronPairTest);

impl EphemeronPairTestTraceEphemeronDispatchTest {
    pub unsafe fn test_body(&self) {
        let mut key = make_garbage_collected::<GCed>(self.get_allocation_handle());
        let mut value = make_garbage_collected::<GCed>(self.get_allocation_handle());
        rt::object!(
            holder = BasicPersistent::<EphemeronHolder, StrongPersistentPolicy>::construct_ephemeron_holder(
                make_garbage_collected_allocation_handle::<EphemeronHolder, _, _, _, _>(
                    self.get_allocation_handle(),
                    key.p(),
                    value.p()
                ),
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_382_VALUE.p() })
            )
        );
        HeapObjectHeader::from_object_mut(key.cast()).try_mark_atomic();
        self.initialize_marker(
            Heap::from_mut(self.get_heap()).cast(),
            rt::scoped(self.get_platform_handle()).0.get().cast(),
        );
        self.finish_marking();
        expect_true_2!(
            HeapObjectHeader::from_object_mut(value.cast()).is_marked::<{ AccessMode::NonAtomic as u8 }>(),
            c"../../test/unittests/heap/cppgc/ephemeron-pair-unittest.cc",
            c"HeapObjectHeader::FromObject(value).IsMarked()",
            121
        );
    }
}

pub static EPHEMERON_PAIR_TEST_TRACE_EPHEMERON_DISPATCH_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_ephemeron_pair_test_trace_ephemeron_dispatch_test_test_info() {
    *EPHEMERON_PAIR_TEST_TRACE_EPHEMERON_DISPATCH_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"EphemeronPairTest".p(), rt::zeroed!(allocator<i8>))).0), c"TraceEphemeronDispatch".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/heap/cppgc/ephemeron-pair-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 113)).0), get_type_id_ephemeron_pair_test(), SuiteApiResolver::<EphemeronPairTest>::get_set_up_case_or_suite_str(c"../../test/unittests/heap/cppgc/ephemeron-pair-unittest.cc".p(), 113), SuiteApiResolver::<EphemeronPairTest>::get_tear_down_case_or_suite_str(c"../../test/unittests/heap/cppgc/ephemeron-pair-unittest.cc".p(), 113), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrEphemeronPairTestTraceEphemeronDispatchTest>(TestFactoryImpl::<EphemeronPairTestTraceEphemeronDispatchTest>::new_ephemeron_pair_test_trace_ephemeron_dispatch_test())).0).release().cast())
    };
}

impl EphemeronPairTestTraceEphemeronDispatchTest {
    #[inline]
    pub unsafe fn construct(&self) {
        EphemeronPairTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(EPHEMERON_PAIR_TEST_TRACE_EPHEMERON_DISPATCH_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { EphemeronPairTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct EphemeronPairTestTraceEphemeronDispatchTestVtable {
    pub destroy: unsafe fn(*mut EphemeronPairTestTraceEphemeronDispatchTest),
    pub delete: unsafe fn(*mut EphemeronPairTestTraceEphemeronDispatchTest),
    pub set_up: unsafe fn(*mut EphemeronPairTestTraceEphemeronDispatchTest),
    pub tear_down: unsafe fn(*mut EphemeronPairTestTraceEphemeronDispatchTest),
    pub test_body: unsafe fn(*mut EphemeronPairTestTraceEphemeronDispatchTest),
    pub setup: unsafe fn(*mut EphemeronPairTestTraceEphemeronDispatchTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static EPHEMERON_PAIR_TEST_TRACE_EPHEMERON_DISPATCH_TEST_VTABLE: rt::Const<(
    rt::VTable<EphemeronPairTestTraceEphemeronDispatchTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: EphemeronPairTestTraceEphemeronDispatchTestVtable {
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
pub struct EphemeronPairTestEmptyValueTest {
    pub base: EphemeronPairTest,
}

rt::derives!(EphemeronPairTestEmptyValueTest, base: EphemeronPairTest);

impl EphemeronPairTestEmptyValueTest {
    pub unsafe fn test_body(&self) {
        let mut key = make_garbage_collected::<GCed>(self.get_allocation_handle());
        rt::object!(
            holder = BasicPersistent::<EphemeronHolder, StrongPersistentPolicy>::construct_ephemeron_holder(
                make_garbage_collected_allocation_handle::<EphemeronHolder, Ptr<Ptr<GCed>>, Ptr<rt::c_void>, _, _>(
                    self.get_allocation_handle(),
                    key.p(),
                    Ptr::to(&mut Ptr::null())
                ),
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_581_VALUE.p() })
            )
        );
        HeapObjectHeader::from_object_mut(key.cast()).try_mark_atomic();
        self.initialize_marker(
            Heap::from_mut(self.get_heap()).cast(),
            rt::scoped(self.get_platform_handle()).0.get().cast(),
        );
        self.finish_marking();
    }
}

pub static EPHEMERON_PAIR_TEST_EMPTY_VALUE_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_ephemeron_pair_test_empty_value_test_test_info() {
    *EPHEMERON_PAIR_TEST_EMPTY_VALUE_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"EphemeronPairTest".p(), rt::zeroed!(allocator<i8>))).0),
            c"EmptyValue".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/heap/cppgc/ephemeron-pair-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    124,
                ))
                .0,
            ),
            get_type_id_ephemeron_pair_test(),
            SuiteApiResolver::<EphemeronPairTest>::get_set_up_case_or_suite_str(
                c"../../test/unittests/heap/cppgc/ephemeron-pair-unittest.cc".p(),
                124,
            ),
            SuiteApiResolver::<EphemeronPairTest>::get_tear_down_case_or_suite_str(
                c"../../test/unittests/heap/cppgc/ephemeron-pair-unittest.cc".p(),
                124,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrEphemeronPairTestEmptyValueTest>(
                    TestFactoryImpl::<EphemeronPairTestEmptyValueTest>::new_ephemeron_pair_test_empty_value_test(),
                ))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

impl EphemeronPairTestEmptyValueTest {
    #[inline]
    pub unsafe fn construct(&self) {
        EphemeronPairTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(EPHEMERON_PAIR_TEST_EMPTY_VALUE_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { EphemeronPairTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct EphemeronPairTestEmptyValueTestVtable {
    pub destroy: unsafe fn(*mut EphemeronPairTestEmptyValueTest),
    pub delete: unsafe fn(*mut EphemeronPairTestEmptyValueTest),
    pub set_up: unsafe fn(*mut EphemeronPairTestEmptyValueTest),
    pub tear_down: unsafe fn(*mut EphemeronPairTestEmptyValueTest),
    pub test_body: unsafe fn(*mut EphemeronPairTestEmptyValueTest),
    pub setup: unsafe fn(*mut EphemeronPairTestEmptyValueTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static EPHEMERON_PAIR_TEST_EMPTY_VALUE_TEST_VTABLE: rt::Const<
    (rt::VTable<EphemeronPairTestEmptyValueTestVtable>,),
> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: EphemeronPairTestEmptyValueTestVtable {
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
pub struct EphemeronPairTestEmptyKeyTest {
    pub base: EphemeronPairTest,
}

rt::derives!(EphemeronPairTestEmptyKeyTest, base: EphemeronPairTest);

impl EphemeronPairTestEmptyKeyTest {
    pub unsafe fn test_body(&self) {
        let mut value = make_garbage_collected::<GCed>(self.get_allocation_handle());
        rt::object!(
            holder = BasicPersistent::<EphemeronHolder, StrongPersistentPolicy>::construct_ephemeron_holder(
                make_garbage_collected_allocation_handle::<EphemeronHolder, Ptr<rt::c_void>, _, _, _>(
                    self.get_allocation_handle(),
                    Ptr::to(&mut Ptr::null()),
                    value.p()
                ),
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_193_VALUE.p() })
            )
        );
        self.initialize_marker(
            Heap::from_mut(self.get_heap()).cast(),
            rt::scoped(self.get_platform_handle()).0.get().cast(),
        );
        self.finish_marking();
        // Key is not alive and value should thus not be held alive.
        expect_false_2!(
            HeapObjectHeader::from_object_mut(value.cast()).is_marked::<{ AccessMode::NonAtomic as u8 }>(),
            c"../../test/unittests/heap/cppgc/ephemeron-pair-unittest.cc",
            c"HeapObjectHeader::FromObject(value).IsMarked()",
            140
        );
    }
}

pub static EPHEMERON_PAIR_TEST_EMPTY_KEY_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_ephemeron_pair_test_empty_key_test_test_info() {
    *EPHEMERON_PAIR_TEST_EMPTY_KEY_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"EphemeronPairTest".p(), rt::zeroed!(allocator<i8>))).0),
            c"EmptyKey".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/heap/cppgc/ephemeron-pair-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    133,
                ))
                .0,
            ),
            get_type_id_ephemeron_pair_test(),
            SuiteApiResolver::<EphemeronPairTest>::get_set_up_case_or_suite_str(
                c"../../test/unittests/heap/cppgc/ephemeron-pair-unittest.cc".p(),
                133,
            ),
            SuiteApiResolver::<EphemeronPairTest>::get_tear_down_case_or_suite_str(
                c"../../test/unittests/heap/cppgc/ephemeron-pair-unittest.cc".p(),
                133,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrEphemeronPairTestEmptyKeyTest>(
                    TestFactoryImpl::<EphemeronPairTestEmptyKeyTest>::new_ephemeron_pair_test_empty_key_test(),
                ))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

impl EphemeronPairTestEmptyKeyTest {
    #[inline]
    pub unsafe fn construct(&self) {
        EphemeronPairTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(EPHEMERON_PAIR_TEST_EMPTY_KEY_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { EphemeronPairTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct EphemeronPairTestEmptyKeyTestVtable {
    pub destroy: unsafe fn(*mut EphemeronPairTestEmptyKeyTest),
    pub delete: unsafe fn(*mut EphemeronPairTestEmptyKeyTest),
    pub set_up: unsafe fn(*mut EphemeronPairTestEmptyKeyTest),
    pub tear_down: unsafe fn(*mut EphemeronPairTestEmptyKeyTest),
    pub test_body: unsafe fn(*mut EphemeronPairTestEmptyKeyTest),
    pub setup: unsafe fn(*mut EphemeronPairTestEmptyKeyTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static EPHEMERON_PAIR_TEST_EMPTY_KEY_TEST_VTABLE: rt::Const<(rt::VTable<EphemeronPairTestEmptyKeyTestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: EphemeronPairTestEmptyKeyTestVtable {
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
pub struct EphemeronPairGCTestEphemeronPairKeyAndValueAreClearedTest {
    pub base: TestWithHeap,
}

rt::derives!(EphemeronPairGCTestEphemeronPairKeyAndValueAreClearedTest, base: TestWithHeap);

impl EphemeronPairGCTestEphemeronPairKeyAndValueAreClearedTest {
    pub unsafe fn test_body(&self) {
        let mut key = make_garbage_collected::<GCed>(self.get_allocation_handle());
        let mut value = make_garbage_collected::<GCed>(self.get_allocation_handle());
        rt::object!(
            holder = BasicPersistent::<EphemeronHolder, StrongPersistentPolicy>::construct_ephemeron_holder(
                make_garbage_collected_allocation_handle::<EphemeronHolder, _, _, _, _>(
                    self.get_allocation_handle(),
                    key.p(),
                    value.p()
                ),
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_104_VALUE.p() })
            )
        );
        // The precise GC will not find the `key` anywhere and thus clear the
        // ephemeron.
        self.precise_gc();
        expect_eq_6!(
            Ptr::null(),
            holder.ephemeron_pair().value.get(),
            GCed,
            c"holder->ephemeron_pair().value.Get()",
            c"../../test/unittests/heap/cppgc/ephemeron-pair-unittest.cc",
            153
        );
        rt::object!(AssertionResult, mut gtest_ar = EqHelper::compare_ptrrtcvoid::<GCed>(c"nullptr".p(), c"holder->ephemeron_pair().key.Get()".p(), Ptr::null(), holder.ephemeron_pair().key.get()));
        if !gtest_ar.to_bool() {
            rt::object!(t = Message::construct());
            rt::object!(
                t_2 = AssertHelper::construct(
                    TestPartResultType::NonFatalFailure,
                    c"../../test/unittests/heap/cppgc/ephemeron-pair-unittest.cc".p(),
                    154,
                    gtest_ar.failure_message()
                )
            );
            t_2.assign(t);
        }
    }
}

pub static EPHEMERON_PAIR_GC_TEST_EPHEMERON_PAIR_KEY_AND_VALUE_ARE_CLEARED_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_ephemeron_pair_gc_test_ephemeron_pair_key_and_value_are_cleared_test_test_info() {
    *EPHEMERON_PAIR_GC_TEST_EPHEMERON_PAIR_KEY_AND_VALUE_ARE_CLEARED_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"EphemeronPairGCTest".p(), rt::zeroed!(allocator<i8>))).0), c"EphemeronPairKeyAndValueAreCleared".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/heap/cppgc/ephemeron-pair-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 145)).0), get_type_id_test_with_heap(), SuiteApiResolver::<TestWithHeap>::get_set_up_case_or_suite_str(c"../../test/unittests/heap/cppgc/ephemeron-pair-unittest.cc".p(), 145), SuiteApiResolver::<TestWithHeap>::get_tear_down_case_or_suite_str(c"../../test/unittests/heap/cppgc/ephemeron-pair-unittest.cc".p(), 145), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrEphemeronPairGCTestEphemeronPairKeyAndValueAreClearedTest>(TestFactoryImpl::<EphemeronPairGCTestEphemeronPairKeyAndValueAreClearedTest>::new_ephemeron_pair_gc_test_ephemeron_pair_key_and_value_are_cleared_test())).0).release().cast())
    };
}

impl EphemeronPairGCTestEphemeronPairKeyAndValueAreClearedTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithHeap::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(EPHEMERON_PAIR_GC_TEST_EPHEMERON_PAIR_KEY_AND_VALUE_ARE_CLEARED_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithHeap::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct EphemeronPairGCTestEphemeronPairKeyAndValueAreClearedTestVtable {
    pub destroy: unsafe fn(*mut EphemeronPairGCTestEphemeronPairKeyAndValueAreClearedTest),
    pub delete: unsafe fn(*mut EphemeronPairGCTestEphemeronPairKeyAndValueAreClearedTest),
    pub set_up: unsafe fn(*mut EphemeronPairGCTestEphemeronPairKeyAndValueAreClearedTest),
    pub tear_down: unsafe fn(*mut EphemeronPairGCTestEphemeronPairKeyAndValueAreClearedTest),
    pub test_body: unsafe fn(*mut EphemeronPairGCTestEphemeronPairKeyAndValueAreClearedTest),
    pub setup:
        unsafe fn(*mut EphemeronPairGCTestEphemeronPairKeyAndValueAreClearedTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static EPHEMERON_PAIR_GC_TEST_EPHEMERON_PAIR_KEY_AND_VALUE_ARE_CLEARED_TEST_VTABLE: rt::Const<(
    rt::VTable<EphemeronPairGCTestEphemeronPairKeyAndValueAreClearedTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: EphemeronPairGCTestEphemeronPairKeyAndValueAreClearedTestVtable {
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
pub struct Mixin {
    pub base: GarbageCollectedMixin,
}

rt::derives!(Mixin, base: GarbageCollectedMixin);

impl Mixin {
    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self { base: GarbageCollectedMixin::new() };
        this.vptr = Ptr::new(rt::table!(MIXIN_VTABLE));
        this
    }

    #[inline]
    pub unsafe fn trace(&self, v: Ptr<Visitor>) {}
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MixinVtable {
    pub trace: unsafe fn(*const Mixin, *mut Visitor),
}

pub static MIXIN_VTABLE: rt::Const<(rt::VTable<MixinVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: MixinVtable { trace: |p0, p1| unsafe { (*p0).trace(Ptr::new(p1)) } },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OtherMixin {
    pub base: GarbageCollectedMixin,
}

rt::derives!(OtherMixin, base: GarbageCollectedMixin);

impl OtherMixin {
    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self { base: GarbageCollectedMixin::new() };
        this.vptr = Ptr::new(rt::table!(OTHER_MIXIN_VTABLE));
        this
    }

    #[inline]
    pub unsafe fn trace(&self, v: Ptr<Visitor>) {}
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OtherMixinVtable {
    pub trace: unsafe fn(*const OtherMixin, *mut Visitor),
}

pub static OTHER_MIXIN_VTABLE: rt::Const<(rt::VTable<OtherMixinVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: OtherMixinVtable { trace: |p0, p1| unsafe { (*p0).trace(Ptr::new(p1)) } },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GCedWithMixin {
    pub base_other_mixin: OtherMixin,
    pub base_mixin: Mixin,
}

rt::derives!(GCedWithMixin, base_other_mixin: OtherMixin);

impl GCedWithMixin {
    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self { base_other_mixin: OtherMixin::new(), base_mixin: Mixin::new() };
        this.vptr = Ptr::new(rt::table!(G_CED_WITH_MIXIN_VTABLE));
        this.base_mixin.vptr = Ptr::new(rt::table!(G_CED_WITH_MIXIN_VTABLE, 1));
        this
    }
}

rt::forward!(GCedWithMixin as New: new() -> Self = Self::new);

impl GCedWithMixin {
    #[inline]
    pub unsafe fn trace(&self, v: Ptr<Visitor>) {}
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GCedWithMixinVtable {
    pub trace: unsafe fn(*const GCedWithMixin, *mut Visitor),
}

pub static G_CED_WITH_MIXIN_VTABLE: rt::Const<(rt::VTable<GCedWithMixinVtable>, rt::VTable<MixinVtable>)> =
    rt::Const::new((
        rt::VTable {
            offset_to_top: 0,
            type_info: ptr::null(),
            slots: GCedWithMixinVtable { trace: |p0, p1| unsafe { (*p0).trace(Ptr::new(p1)) } },
        },
        rt::VTable {
            offset_to_top: -(offset_of!(GCedWithMixin, base_mixin) as isize),
            type_info: ptr::null(),
            slots: MixinVtable {
                trace: |p0, p1| unsafe {
                    Ptr::new(p0 as *mut u8)
                        .sub(offset_of!(GCedWithMixin, base_mixin))
                        .cast::<GCedWithMixin>()
                        .trace(Ptr::new(p1))
                },
            },
        },
    ));

rt::forward!(GCedWithMixin as Trace: trace(&self, v: Ptr<Visitor>) = Self::trace);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct EphemeronHolderWithMixins {
    pub ephemeron_pair: EphemeronPair<Mixin, Mixin>,
}

impl EphemeronHolderWithMixins {
    #[inline]
    pub unsafe fn construct(&self, key: Ptr<Mixin>, value: Ptr<Mixin>) { self.ephemeron_pair.construct(key, value); }

    #[inline]
    pub unsafe fn trace(&self, visitor: Ptr<Visitor>) { visitor.trace_ephemeron_pair_mixin(self.ephemeron_pair.p()); }

    #[inline]
    pub unsafe fn ephemeron_pair(&self) -> Ptr<EphemeronPair<Mixin, Mixin>> { self.ephemeron_pair.p() }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct EphemeronPairTestEphemeronPairWithMixinKeyTest {
    pub base: EphemeronPairTest,
}

rt::derives!(EphemeronPairTestEphemeronPairWithMixinKeyTest, base: EphemeronPairTest);

impl EphemeronPairTestEphemeronPairWithMixinKeyTest {
    pub unsafe fn test_body(&self) {
        let mut key = make_garbage_collected::<GCedWithMixin>(self.get_allocation_handle());
        let mut value = make_garbage_collected::<GCedWithMixin>(self.get_allocation_handle());
        rt::object!(holder = BasicPersistent::<EphemeronHolderWithMixins, StrongPersistentPolicy>::construct_ephemeron_holder_with_mixins(make_garbage_collected_allocation_handle::<EphemeronHolderWithMixins, _, _, _, _>(self.get_allocation_handle(), key.p(), value.p()), SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_471_VALUE.p() })));
        expect_ne_6!(
            Ptr::to(&mut key.cast()),
            Ptr::to(&mut holder.ephemeron_pair().key.get()),
            Mixin,
            c"static_cast<void*>(key)",
            c"holder->ephemeron_pair().key.Get()",
            c"../../test/unittests/heap/cppgc/ephemeron-pair-unittest.cc",
            204
        );
        expect_ne_6!(
            Ptr::to(&mut value.cast()),
            Ptr::to(&mut holder.ephemeron_pair().value.get()),
            Mixin,
            c"static_cast<void*>(value)",
            c"holder->ephemeron_pair().value.Get()",
            c"../../test/unittests/heap/cppgc/ephemeron-pair-unittest.cc",
            205
        );
        self.initialize_marker(
            Heap::from_mut(self.get_heap()).cast(),
            rt::scoped(self.get_platform_handle()).0.get().cast(),
        );
        self.finish_steps();
        expect_false!(
            HeapObjectHeader::from_object_mut(value.cast()).is_marked::<{ AccessMode::NonAtomic as u8 }>(),
            c"../../test/unittests/heap/cppgc/ephemeron-pair-unittest.cc",
            c"HeapObjectHeader::FromObject(value).IsMarked()",
            208
        );
        expect_true!(
            HeapObjectHeader::from_object_mut(key.cast()).try_mark_atomic(),
            c"../../test/unittests/heap/cppgc/ephemeron-pair-unittest.cc",
            c"HeapObjectHeader::FromObject(key).TryMarkAtomic()",
            209
        );
        self.finish_marking();
        expect_true_2!(
            HeapObjectHeader::from_object_mut(value.cast()).is_marked::<{ AccessMode::NonAtomic as u8 }>(),
            c"../../test/unittests/heap/cppgc/ephemeron-pair-unittest.cc",
            c"HeapObjectHeader::FromObject(value).IsMarked()",
            211
        );
    }
}

pub static EPHEMERON_PAIR_TEST_EPHEMERON_PAIR_WITH_MIXIN_KEY_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_ephemeron_pair_test_ephemeron_pair_with_mixin_key_test_test_info() {
    *EPHEMERON_PAIR_TEST_EPHEMERON_PAIR_WITH_MIXIN_KEY_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"EphemeronPairTest".p(), rt::zeroed!(allocator<i8>))).0), c"EphemeronPairWithMixinKey".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/heap/cppgc/ephemeron-pair-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 196)).0), get_type_id_ephemeron_pair_test(), SuiteApiResolver::<EphemeronPairTest>::get_set_up_case_or_suite_str(c"../../test/unittests/heap/cppgc/ephemeron-pair-unittest.cc".p(), 196), SuiteApiResolver::<EphemeronPairTest>::get_tear_down_case_or_suite_str(c"../../test/unittests/heap/cppgc/ephemeron-pair-unittest.cc".p(), 196), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrEphemeronPairTestEphemeronPairWithMixinKeyTest>(TestFactoryImpl::<EphemeronPairTestEphemeronPairWithMixinKeyTest>::new_ephemeron_pair_test_ephemeron_pair_with_mixin_key_test())).0).release().cast())
    };
}

impl EphemeronPairTestEphemeronPairWithMixinKeyTest {
    #[inline]
    pub unsafe fn construct(&self) {
        EphemeronPairTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(EPHEMERON_PAIR_TEST_EPHEMERON_PAIR_WITH_MIXIN_KEY_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { EphemeronPairTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct EphemeronPairTestEphemeronPairWithMixinKeyTestVtable {
    pub destroy: unsafe fn(*mut EphemeronPairTestEphemeronPairWithMixinKeyTest),
    pub delete: unsafe fn(*mut EphemeronPairTestEphemeronPairWithMixinKeyTest),
    pub set_up: unsafe fn(*mut EphemeronPairTestEphemeronPairWithMixinKeyTest),
    pub tear_down: unsafe fn(*mut EphemeronPairTestEphemeronPairWithMixinKeyTest),
    pub test_body: unsafe fn(*mut EphemeronPairTestEphemeronPairWithMixinKeyTest),
    pub setup: unsafe fn(*mut EphemeronPairTestEphemeronPairWithMixinKeyTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static EPHEMERON_PAIR_TEST_EPHEMERON_PAIR_WITH_MIXIN_KEY_TEST_VTABLE: rt::Const<(
    rt::VTable<EphemeronPairTestEphemeronPairWithMixinKeyTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: EphemeronPairTestEphemeronPairWithMixinKeyTestVtable {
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
pub struct EphemeronPairTestEphemeronPairWithEmptyMixinValueTest {
    pub base: EphemeronPairTest,
}

rt::derives!(EphemeronPairTestEphemeronPairWithEmptyMixinValueTest, base: EphemeronPairTest);

impl EphemeronPairTestEphemeronPairWithEmptyMixinValueTest {
    pub unsafe fn test_body(&self) {
        let mut key = make_garbage_collected::<GCedWithMixin>(self.get_allocation_handle());
        rt::object!(holder = BasicPersistent::<EphemeronHolderWithMixins, StrongPersistentPolicy>::construct_ephemeron_holder_with_mixins(make_garbage_collected_allocation_handle::<EphemeronHolderWithMixins, Ptr<Ptr<GCedWithMixin>>, Ptr<rt::c_void>, _, _>(self.get_allocation_handle(), key.p(), Ptr::to(&mut Ptr::null())), SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_225_VALUE.p() })));
        expect_ne_6!(
            Ptr::to(&mut key.cast()),
            Ptr::to(&mut holder.ephemeron_pair().key.get()),
            Mixin,
            c"static_cast<void*>(key)",
            c"holder->ephemeron_pair().key.Get()",
            c"../../test/unittests/heap/cppgc/ephemeron-pair-unittest.cc",
            220
        );
        expect_true!(
            HeapObjectHeader::from_object_mut(key.cast()).try_mark_atomic(),
            c"../../test/unittests/heap/cppgc/ephemeron-pair-unittest.cc",
            c"HeapObjectHeader::FromObject(key).TryMarkAtomic()",
            221
        );
        self.initialize_marker(
            Heap::from_mut(self.get_heap()).cast(),
            rt::scoped(self.get_platform_handle()).0.get().cast(),
        );
        self.finish_steps();
        self.finish_marking();
    }
}

pub static EPHEMERON_PAIR_TEST_EPHEMERON_PAIR_WITH_EMPTY_MIXIN_VALUE_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_ephemeron_pair_test_ephemeron_pair_with_empty_mixin_value_test_test_info() {
    *EPHEMERON_PAIR_TEST_EPHEMERON_PAIR_WITH_EMPTY_MIXIN_VALUE_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"EphemeronPairTest".p(), rt::zeroed!(allocator<i8>))).0), c"EphemeronPairWithEmptyMixinValue".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/heap/cppgc/ephemeron-pair-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 214)).0), get_type_id_ephemeron_pair_test(), SuiteApiResolver::<EphemeronPairTest>::get_set_up_case_or_suite_str(c"../../test/unittests/heap/cppgc/ephemeron-pair-unittest.cc".p(), 214), SuiteApiResolver::<EphemeronPairTest>::get_tear_down_case_or_suite_str(c"../../test/unittests/heap/cppgc/ephemeron-pair-unittest.cc".p(), 214), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrEphemeronPairTestEphemeronPairWithEmptyMixinValueTest>(TestFactoryImpl::<EphemeronPairTestEphemeronPairWithEmptyMixinValueTest>::new_ephemeron_pair_test_ephemeron_pair_with_empty_mixin_value_test())).0).release().cast())
    };
}

impl EphemeronPairTestEphemeronPairWithEmptyMixinValueTest {
    #[inline]
    pub unsafe fn construct(&self) {
        EphemeronPairTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(EPHEMERON_PAIR_TEST_EPHEMERON_PAIR_WITH_EMPTY_MIXIN_VALUE_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { EphemeronPairTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct EphemeronPairTestEphemeronPairWithEmptyMixinValueTestVtable {
    pub destroy: unsafe fn(*mut EphemeronPairTestEphemeronPairWithEmptyMixinValueTest),
    pub delete: unsafe fn(*mut EphemeronPairTestEphemeronPairWithEmptyMixinValueTest),
    pub set_up: unsafe fn(*mut EphemeronPairTestEphemeronPairWithEmptyMixinValueTest),
    pub tear_down: unsafe fn(*mut EphemeronPairTestEphemeronPairWithEmptyMixinValueTest),
    pub test_body: unsafe fn(*mut EphemeronPairTestEphemeronPairWithEmptyMixinValueTest),
    pub setup:
        unsafe fn(*mut EphemeronPairTestEphemeronPairWithEmptyMixinValueTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static EPHEMERON_PAIR_TEST_EPHEMERON_PAIR_WITH_EMPTY_MIXIN_VALUE_TEST_VTABLE: rt::Const<(
    rt::VTable<EphemeronPairTestEphemeronPairWithEmptyMixinValueTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: EphemeronPairTestEphemeronPairWithEmptyMixinValueTestVtable {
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
pub struct KeyWithCallback {
    pub _empty: u8,
}

impl KeyWithCallback {
    #[inline]
    pub unsafe fn construct(&self, callback: EphemeronPairTestEphemeronPairWithKeyInConstructionTestTestBodyClosure) {
        callback.call(self.p());
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct EphemeronHolderForKeyWithCallback {
    pub ephemeron_pair: EphemeronPair<KeyWithCallback, GCed>,
}

impl EphemeronHolderForKeyWithCallback {
    #[inline]
    pub unsafe fn construct(&self, key: Ptr<KeyWithCallback>, value: Ptr<GCed>) {
        self.ephemeron_pair.construct(key, value);
    }

    #[inline]
    pub unsafe fn trace(&self, visitor: Ptr<Visitor>) { visitor.trace_ephemeron_pair(self.ephemeron_pair.p()); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct EphemeronPairTestEphemeronPairWithKeyInConstructionTest {
    pub base: EphemeronPairTest,
}

rt::derives!(EphemeronPairTestEphemeronPairWithKeyInConstructionTest, base: EphemeronPairTest);

impl EphemeronPairTestEphemeronPairWithKeyInConstructionTest {
    pub unsafe fn test_body(&self) {
        let value = make_garbage_collected::<GCed>(self.get_allocation_handle());
        rt::scoped!(BasicPersistent<EphemeronHolderForKeyWithCallback, StrongPersistentPolicy>, holder = BasicPersistent::<EphemeronHolderForKeyWithCallback, StrongPersistentPolicy>::new(SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_596_VALUE.p() })));
        self.initialize_marker(
            Heap::from_mut(self.get_heap()).cast(),
            rt::scoped(self.get_platform_handle()).0.get().cast(),
        );
        self.finish_steps();
        make_garbage_collected_4::<KeyWithCallback, _, _>(
            self.get_allocation_handle(),
            Ptr::to(&mut EphemeronPairTestEphemeronPairWithKeyInConstructionTestTestBodyClosure {
                this_: self.p(),
                holder: holder.p(),
                value,
            }),
        );
        expect_true_2!(
            HeapObjectHeader::from_object_mut(value.cast()).is_marked::<{ AccessMode::NonAtomic as u8 }>(),
            c"../../test/unittests/heap/cppgc/ephemeron-pair-unittest.cc",
            c"HeapObjectHeader::FromObject(value).IsMarked()",
            269
        );
    }
}

pub static EPHEMERON_PAIR_TEST_EPHEMERON_PAIR_WITH_KEY_IN_CONSTRUCTION_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_ephemeron_pair_test_ephemeron_pair_with_key_in_construction_test_test_info() {
    *EPHEMERON_PAIR_TEST_EPHEMERON_PAIR_WITH_KEY_IN_CONSTRUCTION_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"EphemeronPairTest".p(), rt::zeroed!(allocator<i8>))).0), c"EphemeronPairWithKeyInConstruction".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/heap/cppgc/ephemeron-pair-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 251)).0), get_type_id_ephemeron_pair_test(), SuiteApiResolver::<EphemeronPairTest>::get_set_up_case_or_suite_str(c"../../test/unittests/heap/cppgc/ephemeron-pair-unittest.cc".p(), 251), SuiteApiResolver::<EphemeronPairTest>::get_tear_down_case_or_suite_str(c"../../test/unittests/heap/cppgc/ephemeron-pair-unittest.cc".p(), 251), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrEphemeronPairTestEphemeronPairWithKeyInConstructionTest>(TestFactoryImpl::<EphemeronPairTestEphemeronPairWithKeyInConstructionTest>::new_ephemeron_pair_test_ephemeron_pair_with_key_in_construction_test())).0).release().cast())
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct EphemeronPairTestEphemeronPairWithKeyInConstructionTestTestBodyClosure {
    pub this_: Ptr<EphemeronPairTestEphemeronPairWithKeyInConstructionTest>,
    pub holder: Ptr<BasicPersistent<EphemeronHolderForKeyWithCallback, StrongPersistentPolicy>>,
    pub value: Ptr<GCed>,
}

impl EphemeronPairTestEphemeronPairWithKeyInConstructionTestTestBodyClosure {
    #[inline]
    pub unsafe fn call(&self, mut thiz: Ptr<KeyWithCallback>) {
        // The test doesn't use conservative stack scanning to retain key to
        // avoid retaining value as a side effect.
        expect_true!(
            HeapObjectHeader::from_object_mut(thiz.cast()).try_mark_atomic(),
            c"../../test/unittests/heap/cppgc/ephemeron-pair-unittest.cc",
            c"HeapObjectHeader::FromObject(thiz).TryMarkAtomic()",
            260
        );
        self.holder.assign_2(
            make_garbage_collected_allocation_handle::<EphemeronHolderForKeyWithCallback, _, _, _, _>(
                self.this_.get_allocation_handle(),
                thiz.p(),
                self.value.p(),
            ),
        );
        // Finishing marking at this point will leave an ephemeron pair
        // reachable where the key is still in construction. The GC needs to
        // mark the value for such pairs as live in the atomic pause as they key
        // is considered live.
        self.this_.finish_marking();
    }
}

impl EphemeronPairTestEphemeronPairWithKeyInConstructionTest {
    #[inline]
    pub unsafe fn construct(&self) {
        EphemeronPairTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(EPHEMERON_PAIR_TEST_EPHEMERON_PAIR_WITH_KEY_IN_CONSTRUCTION_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { EphemeronPairTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct EphemeronPairTestEphemeronPairWithKeyInConstructionTestVtable {
    pub destroy: unsafe fn(*mut EphemeronPairTestEphemeronPairWithKeyInConstructionTest),
    pub delete: unsafe fn(*mut EphemeronPairTestEphemeronPairWithKeyInConstructionTest),
    pub set_up: unsafe fn(*mut EphemeronPairTestEphemeronPairWithKeyInConstructionTest),
    pub tear_down: unsafe fn(*mut EphemeronPairTestEphemeronPairWithKeyInConstructionTest),
    pub test_body: unsafe fn(*mut EphemeronPairTestEphemeronPairWithKeyInConstructionTest),
    pub setup:
        unsafe fn(*mut EphemeronPairTestEphemeronPairWithKeyInConstructionTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static EPHEMERON_PAIR_TEST_EPHEMERON_PAIR_WITH_KEY_IN_CONSTRUCTION_TEST_VTABLE: rt::Const<(
    rt::VTable<EphemeronPairTestEphemeronPairWithKeyInConstructionTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: EphemeronPairTestEphemeronPairWithKeyInConstructionTestVtable {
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
