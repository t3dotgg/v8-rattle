// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/heap/cppgc/write-barrier-unittest.cc

use std::ptr;
use crate::include::cppgc::allocation::{New, make_garbage_collected, make_garbage_collected_4};
use crate::include::cppgc::common::EmbedderStackState;
use crate::include::cppgc::garbage_collected::{GarbageCollected, GarbageCollectedMixin};
use crate::include::cppgc::heap::HeapMarkingType;
use crate::include::cppgc::heap_consistency::HeapConsistency;
use crate::include::cppgc::internal::pointer_policies::DijkstraWriteBarrierPolicy;
use crate::include::cppgc::internal::write_barrier::{WriteBarrier, WriteBarrierParams, WriteBarrierType};
use crate::include::cppgc::member::BasicMember;
use crate::include::cppgc::sentinel_pointer::SENTINEL_POINTER;
use crate::include::cppgc::trace_trait::{Trace, TraceDescriptor, TraceTraitBase};
use crate::include::cppgc::visitor::Visitor;
use crate::lib::algorithm::{find_void, find_wrap_iter};
use crate::lib::initializer_list::initializer_list;
use crate::lib::iterator::{__wrap_iter, eq_wrap_iter};
use crate::lib::memory::{
    UniquePtrNoWriteBarrierTestBailoutWhenMarkingIsOffTest,
    UniquePtrNoWriteBarrierTestWriteBarrierBailoutWhenMarkingIsOffTest, UniquePtrWriteBarrierTestBailoutIfMarkedTest,
    UniquePtrWriteBarrierTestDijkstraWriteBarrierBailoutIfMarkedTest,
    UniquePtrWriteBarrierTestDijkstraWriteBarrierRangeBailoutIfMarkedTest,
    UniquePtrWriteBarrierTestDijkstraWriteBarrierRangeTriggersWhenMarkingIsOnTest,
    UniquePtrWriteBarrierTestDijkstraWriteBarrierTriggersWhenMarkingIsOnTest,
    UniquePtrWriteBarrierTestEnableDisableIncrementalMarkingTest,
    UniquePtrWriteBarrierTestMemberCopySentinelValueNoBarrierTest,
    UniquePtrWriteBarrierTestMemberInitializingStoreNoBarrierTest,
    UniquePtrWriteBarrierTestMemberReferenceAssignMemberTest,
    UniquePtrWriteBarrierTestMemberSetSentinelValueNoBarrierTest,
    UniquePtrWriteBarrierTestNoWriteBarrierOnMarkedMixinApplicationTest,
    UniquePtrWriteBarrierTestSteeleWriteBarrierTriggersEvenIfNotMarkedTest,
    UniquePtrWriteBarrierTestSteeleWriteBarrierTriggersWhenMarkingIsOnTest,
    UniquePtrWriteBarrierTestTriggersWhenMarkingIsOnTest,
    UniquePtrWriteBarrierTestWriteBarrierOnUnmarkedMixinApplicationTest, allocator, default_delete, make_unique,
    shared_ptr, unique_ptr,
};
use crate::lib::string::string;
use crate::lib::vector::{VectorHeapObjectHeader, vector};
use crate::opaque::StrongMemberTag;
use crate::src::copies::lib::memory::make_unique_marker;
use crate::src::heap::base::worklist::WorklistLocal;
use crate::src::heap::cppgc_internal::globals::AccessMode;
use crate::src::heap::cppgc_internal::heap::Heap;
use crate::src::heap::cppgc_internal::heap_config::{CollectionType, IsForcedGC, MarkingConfig};
use crate::src::heap::cppgc_internal::heap_object_header::HeapObjectHeader;
use crate::src::heap::cppgc_internal::marker::{Marker, MarkerBase};
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::gtest::cmp_helper_ne_void_void;
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    get_type_id_no_write_barrier_test, get_type_id_write_barrier_test,
};
use crate::test_::unittests::heap::cppgc::test_platform::TestPlatform;
use crate::test_::unittests::heap::cppgc::tests::TestWithHeap;
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    AssertHelper, Test, TestInfo, TestSetupShouldBeSpelledSetUp, expect_eq, expect_eq_2, expect_false, expect_false_2,
    expect_true, expect_true_2,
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
pub struct IncrementalMarkingScope {
    pub marker: Ptr<MarkerBase>,
}

impl IncrementalMarkingScope {
    #[inline]
    pub unsafe fn new(marker: Ptr<MarkerBase>) -> Self { Self { marker } }

    #[inline]
    pub unsafe fn destroy(&self) { self.marker.finish_marking(Self::INCREMENTAL_CONFIG.stack_state); }

    pub const INCREMENTAL_CONFIG: MarkingConfig = MarkingConfig {
        collection_type: CollectionType::Major,
        stack_state: EmbedderStackState::NoHeapPointers,
        marking_type: HeapMarkingType::Incremental,
        is_forced_gc: IsForcedGC::NotForced,
    };
}

impl rt::Destroy for IncrementalMarkingScope {
    #[inline(always)]
    unsafe fn destroy(this: *mut IncrementalMarkingScope) { IncrementalMarkingScope::destroy(&*this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ExpectWriteBarrierFires {
    pub base: IncrementalMarkingScope,
    pub marking_worklist: Ptr<WorklistLocal<TraceDescriptor, 512>>,
    pub write_barrier_worklist: Ptr<WorklistLocal<Ptr<HeapObjectHeader>, 64>>,
    pub retrace_marked_objects_worklist: Ptr<WorklistLocal<Ptr<HeapObjectHeader>, 16>>,
    pub objects: vector<Ptr<rt::c_void>, allocator<Ptr<rt::c_void>>>,
    pub headers: vector<Ptr<HeapObjectHeader>, allocator<Ptr<HeapObjectHeader>>>,
}

rt::derives!(ExpectWriteBarrierFires, base: IncrementalMarkingScope);

impl ExpectWriteBarrierFires {
    #[inline]
    pub unsafe fn construct(&self, marker: Ptr<MarkerBase>, objects: initializer_list<Ptr<rt::c_void>>) {
        *self.p().cast::<IncrementalMarkingScope>().m() = IncrementalMarkingScope::new(marker);
        self.m().marking_worklist = marker.mutator_marking_state_for_testing().marking_worklist();
        self.m().write_barrier_worklist = marker.mutator_marking_state_for_testing().write_barrier_worklist();
        self.m().retrace_marked_objects_worklist =
            marker.mutator_marking_state_for_testing().retrace_marked_objects_worklist();
        self.m().objects = vector::from_initializer_list(objects);
        self.m().headers = vector::<Ptr<HeapObjectHeader>, allocator<Ptr<HeapObjectHeader>>>::new();
        expect_true!(
            self.marking_worklist.is_global_empty(),
            c"../../test/unittests/heap/cppgc/write-barrier-unittest.cc",
            c"marking_worklist_.IsGlobalEmpty()",
            58
        );
        expect_true!(
            self.write_barrier_worklist.is_global_empty(),
            c"../../test/unittests/heap/cppgc/write-barrier-unittest.cc",
            c"write_barrier_worklist_.IsGlobalEmpty()",
            59
        );
        for object in rt::values(objects.begin(), objects.end()) {
            self.headers.push_back_move(HeapObjectHeader::from_object_mut(object));
            expect_false_2!(
                (*self.headers.back_mut()).is_marked::<{ AccessMode::NonAtomic as u8 }>(),
                c"../../test/unittests/heap/cppgc/write-barrier-unittest.cc",
                c"headers_.back()->IsMarked()",
                62
            );
        }
    }

    #[inline]
    pub unsafe fn destroy(&self) {
        {
            {
                let mut item = rt::room!(TraceDescriptor);
                while self.marking_worklist.pop(item.p()) {
                    let pos = find_wrap_iter::<_, _, *mut rt::c_void>(
                        self.objects.begin_mut(),
                        self.objects.end_mut(),
                        item.base_object_payload.p(),
                    );
                    if !eq_wrap_iter(pos, self.objects.end_mut()) {
                        self.objects.erase_ptr(__wrap_iter::from_ptr(pos));
                    }
                }
            }
            let mut item = Ptr::<HeapObjectHeader>::null();
            while self.write_barrier_worklist.pop(item.p()) {
                let pos =
                    find_void(self.objects.begin_mut(), self.objects.end_mut(), Ptr::to(&mut item.object_start()));
                if !eq_wrap_iter(pos, self.objects.end_mut()) {
                    self.objects.erase_ptr(__wrap_iter::from_ptr(pos));
                }
            }
            let mut item = Ptr::<HeapObjectHeader>::null();
            while self.retrace_marked_objects_worklist.pop(item.p()) {
                let pos =
                    find_void(self.objects.begin_mut(), self.objects.end_mut(), Ptr::to(&mut item.object_start()));
                if !eq_wrap_iter(pos, self.objects.end_mut()) {
                    self.objects.erase_ptr(__wrap_iter::from_ptr(pos));
                }
            }
            expect_true!(
                self.objects.empty(),
                c"../../test/unittests/heap/cppgc/write-barrier-unittest.cc",
                c"objects_.empty()",
                91
            );
            for header in rt::values(self.headers.begin_mut().__i, self.headers.end_mut().__i) {
                expect_true!(
                    header.is_marked::<{ AccessMode::NonAtomic as u8 }>(),
                    c"../../test/unittests/heap/cppgc/write-barrier-unittest.cc",
                    c"header->IsMarked()",
                    93
                );
                header.unmark::<{ AccessMode::NonAtomic as u8 }>();
            }
            expect_true!(
                self.marking_worklist.is_global_empty(),
                c"../../test/unittests/heap/cppgc/write-barrier-unittest.cc",
                c"marking_worklist_.IsGlobalEmpty()",
                96
            );
            expect_true_2!(
                self.write_barrier_worklist.is_global_empty(),
                c"../../test/unittests/heap/cppgc/write-barrier-unittest.cc",
                c"write_barrier_worklist_.IsGlobalEmpty()",
                97
            );
        }
        self.headers.destroy();
        self.objects.destroy();
        IncrementalMarkingScope::destroy(self);
    }
}

impl rt::Destroy for ExpectWriteBarrierFires {
    #[inline(always)]
    unsafe fn destroy(this: *mut ExpectWriteBarrierFires) { ExpectWriteBarrierFires::destroy(&*this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ExpectNoWriteBarrierFires {
    pub base: IncrementalMarkingScope,
    pub marking_worklist: Ptr<WorklistLocal<TraceDescriptor, 512>>,
    pub write_barrier_worklist: Ptr<WorklistLocal<Ptr<HeapObjectHeader>, 64>>,
    pub headers: VectorHeapObjectHeader,
}

rt::derives!(ExpectNoWriteBarrierFires, base: IncrementalMarkingScope);

impl ExpectNoWriteBarrierFires {
    #[inline]
    pub unsafe fn construct(&self, marker: Ptr<MarkerBase>, objects: initializer_list<Ptr<rt::c_void>>) {
        *self.p().cast::<IncrementalMarkingScope>().m() = IncrementalMarkingScope::new(marker);
        self.m().marking_worklist = marker.mutator_marking_state_for_testing().marking_worklist();
        self.m().write_barrier_worklist = marker.mutator_marking_state_for_testing().write_barrier_worklist();
        self.m().headers = VectorHeapObjectHeader::new();
        expect_true!(
            self.marking_worklist.is_global_empty(),
            c"../../test/unittests/heap/cppgc/write-barrier-unittest.cc",
            c"marking_worklist_.IsGlobalEmpty()",
            119
        );
        expect_true!(
            self.write_barrier_worklist.is_global_empty(),
            c"../../test/unittests/heap/cppgc/write-barrier-unittest.cc",
            c"write_barrier_worklist_.IsGlobalEmpty()",
            120
        );
        for object in rt::values(objects.begin(), objects.end()) {
            let header = HeapObjectHeader::from_object_mut(object);
            let a = header.is_marked::<{ AccessMode::NonAtomic as u8 }>();
            self.headers.emplace_back_with_2_args::<Ptr<Ptr<HeapObjectHeader>>, bool, _, _>(header, a);
        }
    }

    #[inline]
    pub unsafe fn destroy(&self) {
        expect_true!(
            self.marking_worklist.is_global_empty(),
            c"../../test/unittests/heap/cppgc/write-barrier-unittest.cc",
            c"marking_worklist_.IsGlobalEmpty()",
            128
        );
        expect_true!(
            self.write_barrier_worklist.is_global_empty(),
            c"../../test/unittests/heap/cppgc/write-barrier-unittest.cc",
            c"write_barrier_worklist_.IsGlobalEmpty()",
            129
        );
        for pair in rt::each(self.headers.begin_mut().__i, self.headers.end_mut().__i) {
            expect_eq_2!(
                pair.second.p(),
                Ptr::to(&mut pair.first.is_marked::<{ AccessMode::NonAtomic as u8 }>()),
                bool,
                bool,
                c"pair.second",
                c"pair.first->IsMarked()",
                c"../../test/unittests/heap/cppgc/write-barrier-unittest.cc",
                131
            );
        }
        self.headers.destroy();
        IncrementalMarkingScope::destroy(self);
    }
}

impl rt::Destroy for ExpectNoWriteBarrierFires {
    #[inline(always)]
    unsafe fn destroy(this: *mut ExpectNoWriteBarrierFires) { ExpectNoWriteBarrierFires::destroy(&*this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GCed {
    pub next: BasicMember<GCed, StrongMemberTag, DijkstraWriteBarrierPolicy>,
}

impl GCed {
    #[inline]
    pub unsafe fn new() -> Self { Self { next: BasicMember::from_ptrrtcvoid(Ptr::null()) } }

    #[inline]
    pub unsafe fn construct(&self, next: Ptr<Self>) { self.next.construct(next); }

    #[inline]
    pub unsafe fn trace(&self, v: Ptr<Visitor>) { v.trace(self.next.p()); }

    #[inline]
    pub unsafe fn is_marked(&self) -> bool {
        HeapObjectHeader::from_object(self.p().cast()).is_marked::<{ AccessMode::NonAtomic as u8 }>()
    }

    #[inline]
    pub unsafe fn set_next(&self, next: Ptr<Self>) { self.next.assign_ptr(next); }

    #[inline]
    pub unsafe fn next_ref(&self) -> Ptr<BasicMember<Self, StrongMemberTag, DijkstraWriteBarrierPolicy>> {
        self.next.p()
    }
}

rt::forward!(GCed as New: new() -> Self = Self::new);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WriteBarrierTest {
    pub base: TestWithHeap,
    pub internal_heap: Ptr<Heap>,
    pub marker: Ptr<MarkerBase>,
}

rt::derives!(WriteBarrierTest, base: TestWithHeap);

impl WriteBarrierTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithHeap::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(WRITE_BARRIER_TEST_VTABLE));
        self.m().internal_heap = Heap::from_mut(self.get_heap());
        // DCHECK_NULL(get_marker_ref().get());
        {
            let p = self.internal_heap;
            rt::scoped!(shared_ptr<TestPlatform>, t = self.get_platform_handle());
            rt::scoped!(unique_ptr<Marker, default_delete<Marker>>, t_2 = make_unique_marker(p.cast(), t.get().cast(), IncrementalMarkingScope::INCREMENTAL_CONFIG));
            self.get_marker_ref().assign(t_2.p());
        }
        self.m().marker = self.get_marker_ref().get();
        self.marker.start_marking();
    }

    #[inline]
    pub unsafe fn destroy(&self) {
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(WRITE_BARRIER_TEST_VTABLE));
        self.marker.clear_all_worklists_for_testing();
        self.get_marker_ref().reset::<(), (), (), ()>(Ptr::null());
        TestWithHeap::destroy(self);
    }

    #[inline]
    pub unsafe fn marker(&self) -> Ptr<MarkerBase> { self.marker }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WriteBarrierTestVtable {
    pub destroy: unsafe fn(*mut WriteBarrierTest),
    pub delete: unsafe fn(*mut WriteBarrierTest),
    pub set_up: unsafe fn(*mut WriteBarrierTest),
    pub tear_down: unsafe fn(*mut WriteBarrierTest),
    pub test_body: unsafe fn(*mut WriteBarrierTest),
    pub setup: unsafe fn(*mut WriteBarrierTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static WRITE_BARRIER_TEST_VTABLE: rt::Const<(rt::VTable<WriteBarrierTestVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: WriteBarrierTestVtable {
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
pub struct NoWriteBarrierTest {
    pub base: TestWithHeap,
}

rt::derives!(NoWriteBarrierTest, base: TestWithHeap);

impl NoWriteBarrierTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithHeap::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(NO_WRITE_BARRIER_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithHeap::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NoWriteBarrierTestVtable {
    pub destroy: unsafe fn(*mut NoWriteBarrierTest),
    pub delete: unsafe fn(*mut NoWriteBarrierTest),
    pub set_up: unsafe fn(*mut NoWriteBarrierTest),
    pub tear_down: unsafe fn(*mut NoWriteBarrierTest),
    pub test_body: unsafe fn(*mut NoWriteBarrierTest),
    pub setup: unsafe fn(*mut NoWriteBarrierTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static NO_WRITE_BARRIER_TEST_VTABLE: rt::Const<(rt::VTable<NoWriteBarrierTestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: NoWriteBarrierTestVtable {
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

// =============================================================================
// Basic support. ==============================================================
// =============================================================================

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WriteBarrierTestEnableDisableIncrementalMarkingTest {
    pub base: WriteBarrierTest,
}

rt::derives!(WriteBarrierTestEnableDisableIncrementalMarkingTest, base: WriteBarrierTest);

impl WriteBarrierTestEnableDisableIncrementalMarkingTest {
    pub unsafe fn test_body(&self) {
        let _scope = rt::scoped(IncrementalMarkingScope::new(self.marker()));
        expect_true_2!(
            WriteBarrier::is_enabled(),
            c"../../test/unittests/heap/cppgc/write-barrier-unittest.cc",
            c"WriteBarrier::IsEnabled()",
            194
        );
    }
}

pub static TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_test_info() {
    *TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"WriteBarrierTest".p(), rt::zeroed!(allocator<i8>))).0), c"EnableDisableIncrementalMarking".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/heap/cppgc/write-barrier-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 191)).0), get_type_id_write_barrier_test(), SuiteApiResolver::<WriteBarrierTest>::get_set_up_case_or_suite_str(c"../../test/unittests/heap/cppgc/write-barrier-unittest.cc".p(), 191), SuiteApiResolver::<WriteBarrierTest>::get_tear_down_case_or_suite_str(c"../../test/unittests/heap/cppgc/write-barrier-unittest.cc".p(), 191), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrWriteBarrierTestEnableDisableIncrementalMarkingTest>(TestFactoryImpl::<WriteBarrierTestEnableDisableIncrementalMarkingTest>::new_write_barrier_test_enable_disable_incremental_marking_test())).0).release().cast())
    };
}

impl WriteBarrierTestEnableDisableIncrementalMarkingTest {
    #[inline]
    pub unsafe fn construct(&self) {
        WriteBarrierTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(WRITE_BARRIER_TEST_ENABLE_DISABLE_INCREMENTAL_MARKING_TEST_VTABLE));
        // =============================================================================
        // Basic support. ==============================================================
        // =============================================================================
    }

    #[inline]
    pub unsafe fn destroy(&self) { WriteBarrierTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WriteBarrierTestEnableDisableIncrementalMarkingTestVtable {
    pub destroy: unsafe fn(*mut WriteBarrierTestEnableDisableIncrementalMarkingTest),
    pub delete: unsafe fn(*mut WriteBarrierTestEnableDisableIncrementalMarkingTest),
    pub set_up: unsafe fn(*mut WriteBarrierTestEnableDisableIncrementalMarkingTest),
    pub tear_down: unsafe fn(*mut WriteBarrierTestEnableDisableIncrementalMarkingTest),
    pub test_body: unsafe fn(*mut WriteBarrierTestEnableDisableIncrementalMarkingTest),
    pub setup:
        unsafe fn(*mut WriteBarrierTestEnableDisableIncrementalMarkingTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static WRITE_BARRIER_TEST_ENABLE_DISABLE_INCREMENTAL_MARKING_TEST_VTABLE: rt::Const<(
    rt::VTable<WriteBarrierTestEnableDisableIncrementalMarkingTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: WriteBarrierTestEnableDisableIncrementalMarkingTestVtable {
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
pub struct WriteBarrierTestTriggersWhenMarkingIsOnTest {
    pub base: WriteBarrierTest,
}

rt::derives!(WriteBarrierTestTriggersWhenMarkingIsOnTest, base: WriteBarrierTest);

impl WriteBarrierTestTriggersWhenMarkingIsOnTest {
    pub unsafe fn test_body(&self) {
        let object1 = make_garbage_collected::<GCed>(self.get_allocation_handle());
        let object2 = make_garbage_collected::<GCed>(self.get_allocation_handle());
        rt::object!(scope = ExpectWriteBarrierFires::construct(self.marker(), initializer_list::of(&[object1.cast()])));
        expect_false!(
            object1.is_marked(),
            c"../../test/unittests/heap/cppgc/write-barrier-unittest.cc",
            c"object1->IsMarked()",
            203
        );
        object2.set_next(object1);
        expect_true_2!(
            object1.is_marked(),
            c"../../test/unittests/heap/cppgc/write-barrier-unittest.cc",
            c"object1->IsMarked()",
            205
        );
    }
}

pub static WRITE_BARRIER_TEST_TRIGGERS_WHEN_MARKING_IS_ON_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_write_barrier_test_triggers_when_marking_is_on_test_test_info() {
    *WRITE_BARRIER_TEST_TRIGGERS_WHEN_MARKING_IS_ON_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"WriteBarrierTest".p(), rt::zeroed!(allocator<i8>))).0), c"TriggersWhenMarkingIsOn".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/heap/cppgc/write-barrier-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 198)).0), get_type_id_write_barrier_test(), SuiteApiResolver::<WriteBarrierTest>::get_set_up_case_or_suite_str(c"../../test/unittests/heap/cppgc/write-barrier-unittest.cc".p(), 198), SuiteApiResolver::<WriteBarrierTest>::get_tear_down_case_or_suite_str(c"../../test/unittests/heap/cppgc/write-barrier-unittest.cc".p(), 198), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrWriteBarrierTestTriggersWhenMarkingIsOnTest>(TestFactoryImpl::<WriteBarrierTestTriggersWhenMarkingIsOnTest>::new_write_barrier_test_triggers_when_marking_is_on_test())).0).release().cast())
    };
}

impl WriteBarrierTestTriggersWhenMarkingIsOnTest {
    #[inline]
    pub unsafe fn construct(&self) {
        WriteBarrierTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(WRITE_BARRIER_TEST_TRIGGERS_WHEN_MARKING_IS_ON_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { WriteBarrierTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WriteBarrierTestTriggersWhenMarkingIsOnTestVtable {
    pub destroy: unsafe fn(*mut WriteBarrierTestTriggersWhenMarkingIsOnTest),
    pub delete: unsafe fn(*mut WriteBarrierTestTriggersWhenMarkingIsOnTest),
    pub set_up: unsafe fn(*mut WriteBarrierTestTriggersWhenMarkingIsOnTest),
    pub tear_down: unsafe fn(*mut WriteBarrierTestTriggersWhenMarkingIsOnTest),
    pub test_body: unsafe fn(*mut WriteBarrierTestTriggersWhenMarkingIsOnTest),
    pub setup: unsafe fn(*mut WriteBarrierTestTriggersWhenMarkingIsOnTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static WRITE_BARRIER_TEST_TRIGGERS_WHEN_MARKING_IS_ON_TEST_VTABLE: rt::Const<(
    rt::VTable<WriteBarrierTestTriggersWhenMarkingIsOnTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: WriteBarrierTestTriggersWhenMarkingIsOnTestVtable {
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
pub struct NoWriteBarrierTestBailoutWhenMarkingIsOffTest {
    pub base: NoWriteBarrierTest,
}

rt::derives!(NoWriteBarrierTestBailoutWhenMarkingIsOffTest, base: NoWriteBarrierTest);

impl NoWriteBarrierTestBailoutWhenMarkingIsOffTest {
    pub unsafe fn test_body(&self) {
        let object1 = make_garbage_collected::<GCed>(self.get_allocation_handle());
        let object2 = make_garbage_collected::<GCed>(self.get_allocation_handle());
        expect_false!(
            object1.is_marked(),
            c"../../test/unittests/heap/cppgc/write-barrier-unittest.cc",
            c"object1->IsMarked()",
            212
        );
        object2.set_next(object1);
        expect_false_2!(
            object1.is_marked(),
            c"../../test/unittests/heap/cppgc/write-barrier-unittest.cc",
            c"object1->IsMarked()",
            214
        );
    }
}

pub static NO_WRITE_BARRIER_TEST_BAILOUT_WHEN_MARKING_IS_OFF_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_no_write_barrier_test_bailout_when_marking_is_off_test_test_info() {
    *NO_WRITE_BARRIER_TEST_BAILOUT_WHEN_MARKING_IS_OFF_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"NoWriteBarrierTest".p(), rt::zeroed!(allocator<i8>))).0), c"BailoutWhenMarkingIsOff".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/heap/cppgc/write-barrier-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 209)).0), get_type_id_no_write_barrier_test(), SuiteApiResolver::<NoWriteBarrierTest>::get_set_up_case_or_suite_str(c"../../test/unittests/heap/cppgc/write-barrier-unittest.cc".p(), 209), SuiteApiResolver::<NoWriteBarrierTest>::get_tear_down_case_or_suite_str(c"../../test/unittests/heap/cppgc/write-barrier-unittest.cc".p(), 209), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrNoWriteBarrierTestBailoutWhenMarkingIsOffTest>(TestFactoryImpl::<NoWriteBarrierTestBailoutWhenMarkingIsOffTest>::new_no_write_barrier_test_bailout_when_marking_is_off_test())).0).release().cast())
    };
}

impl NoWriteBarrierTestBailoutWhenMarkingIsOffTest {
    #[inline]
    pub unsafe fn construct(&self) {
        NoWriteBarrierTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(NO_WRITE_BARRIER_TEST_BAILOUT_WHEN_MARKING_IS_OFF_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { NoWriteBarrierTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NoWriteBarrierTestBailoutWhenMarkingIsOffTestVtable {
    pub destroy: unsafe fn(*mut NoWriteBarrierTestBailoutWhenMarkingIsOffTest),
    pub delete: unsafe fn(*mut NoWriteBarrierTestBailoutWhenMarkingIsOffTest),
    pub set_up: unsafe fn(*mut NoWriteBarrierTestBailoutWhenMarkingIsOffTest),
    pub tear_down: unsafe fn(*mut NoWriteBarrierTestBailoutWhenMarkingIsOffTest),
    pub test_body: unsafe fn(*mut NoWriteBarrierTestBailoutWhenMarkingIsOffTest),
    pub setup: unsafe fn(*mut NoWriteBarrierTestBailoutWhenMarkingIsOffTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static NO_WRITE_BARRIER_TEST_BAILOUT_WHEN_MARKING_IS_OFF_TEST_VTABLE: rt::Const<(
    rt::VTable<NoWriteBarrierTestBailoutWhenMarkingIsOffTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: NoWriteBarrierTestBailoutWhenMarkingIsOffTestVtable {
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
pub struct WriteBarrierTestBailoutIfMarkedTest {
    pub base: WriteBarrierTest,
}

rt::derives!(WriteBarrierTestBailoutIfMarkedTest, base: WriteBarrierTest);

impl WriteBarrierTestBailoutIfMarkedTest {
    pub unsafe fn test_body(&self) {
        let object1 = make_garbage_collected::<GCed>(self.get_allocation_handle());
        let object2 = make_garbage_collected::<GCed>(self.get_allocation_handle());
        expect_true!(
            HeapObjectHeader::from_object_mut(object1.cast()).try_mark_atomic(),
            c"../../test/unittests/heap/cppgc/write-barrier-unittest.cc",
            c"HeapObjectHeader::FromObject(object1).TryMarkAtomic()",
            220
        );
        rt::object!(
            scope = ExpectNoWriteBarrierFires::construct(self.marker(), initializer_list::of(&[object1.cast()]))
        );
        object2.set_next(object1);
    }
}

pub static WRITE_BARRIER_TEST_BAILOUT_IF_MARKED_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_write_barrier_test_bailout_if_marked_test_test_info() {
    *WRITE_BARRIER_TEST_BAILOUT_IF_MARKED_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"WriteBarrierTest".p(), rt::zeroed!(allocator<i8>))).0), c"BailoutIfMarked".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/heap/cppgc/write-barrier-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 217)).0), get_type_id_write_barrier_test(), SuiteApiResolver::<WriteBarrierTest>::get_set_up_case_or_suite_str(c"../../test/unittests/heap/cppgc/write-barrier-unittest.cc".p(), 217), SuiteApiResolver::<WriteBarrierTest>::get_tear_down_case_or_suite_str(c"../../test/unittests/heap/cppgc/write-barrier-unittest.cc".p(), 217), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrWriteBarrierTestBailoutIfMarkedTest>(TestFactoryImpl::<WriteBarrierTestBailoutIfMarkedTest>::new_write_barrier_test_bailout_if_marked_test())).0).release().cast())
    };
}

impl WriteBarrierTestBailoutIfMarkedTest {
    #[inline]
    pub unsafe fn construct(&self) {
        WriteBarrierTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(WRITE_BARRIER_TEST_BAILOUT_IF_MARKED_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { WriteBarrierTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WriteBarrierTestBailoutIfMarkedTestVtable {
    pub destroy: unsafe fn(*mut WriteBarrierTestBailoutIfMarkedTest),
    pub delete: unsafe fn(*mut WriteBarrierTestBailoutIfMarkedTest),
    pub set_up: unsafe fn(*mut WriteBarrierTestBailoutIfMarkedTest),
    pub tear_down: unsafe fn(*mut WriteBarrierTestBailoutIfMarkedTest),
    pub test_body: unsafe fn(*mut WriteBarrierTestBailoutIfMarkedTest),
    pub setup: unsafe fn(*mut WriteBarrierTestBailoutIfMarkedTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static WRITE_BARRIER_TEST_BAILOUT_IF_MARKED_TEST_VTABLE: rt::Const<(
    rt::VTable<WriteBarrierTestBailoutIfMarkedTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: WriteBarrierTestBailoutIfMarkedTestVtable {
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
pub struct WriteBarrierTestMemberInitializingStoreNoBarrierTest {
    pub base: WriteBarrierTest,
}

rt::derives!(WriteBarrierTestMemberInitializingStoreNoBarrierTest, base: WriteBarrierTest);

impl WriteBarrierTestMemberInitializingStoreNoBarrierTest {
    pub unsafe fn test_body(&self) {
        let mut object1 = make_garbage_collected::<GCed>(self.get_allocation_handle());
        rt::object!(
            scope = ExpectNoWriteBarrierFires::construct(self.marker(), initializer_list::of(&[object1.cast()]))
        );
        let object2 = make_garbage_collected_4::<GCed, _, _>(self.get_allocation_handle(), object1.p());
        let object2_header = HeapObjectHeader::from_object_mut(object2.cast());
        expect_false_2!(
            object2_header.is_marked::<{ AccessMode::NonAtomic as u8 }>(),
            c"../../test/unittests/heap/cppgc/write-barrier-unittest.cc",
            c"object2_header.IsMarked()",
            233
        );
    }
}

pub static WRITE_BARRIER_TEST_MEMBER_INITIALIZING_STORE_NO_BARRIER_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_write_barrier_test_member_initializing_store_no_barrier_test_test_info() {
    *WRITE_BARRIER_TEST_MEMBER_INITIALIZING_STORE_NO_BARRIER_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"WriteBarrierTest".p(), rt::zeroed!(allocator<i8>))).0), c"MemberInitializingStoreNoBarrier".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/heap/cppgc/write-barrier-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 227)).0), get_type_id_write_barrier_test(), SuiteApiResolver::<WriteBarrierTest>::get_set_up_case_or_suite_str(c"../../test/unittests/heap/cppgc/write-barrier-unittest.cc".p(), 227), SuiteApiResolver::<WriteBarrierTest>::get_tear_down_case_or_suite_str(c"../../test/unittests/heap/cppgc/write-barrier-unittest.cc".p(), 227), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrWriteBarrierTestMemberInitializingStoreNoBarrierTest>(TestFactoryImpl::<WriteBarrierTestMemberInitializingStoreNoBarrierTest>::new_write_barrier_test_member_initializing_store_no_barrier_test())).0).release().cast())
    };
}

impl WriteBarrierTestMemberInitializingStoreNoBarrierTest {
    #[inline]
    pub unsafe fn construct(&self) {
        WriteBarrierTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(WRITE_BARRIER_TEST_MEMBER_INITIALIZING_STORE_NO_BARRIER_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { WriteBarrierTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WriteBarrierTestMemberInitializingStoreNoBarrierTestVtable {
    pub destroy: unsafe fn(*mut WriteBarrierTestMemberInitializingStoreNoBarrierTest),
    pub delete: unsafe fn(*mut WriteBarrierTestMemberInitializingStoreNoBarrierTest),
    pub set_up: unsafe fn(*mut WriteBarrierTestMemberInitializingStoreNoBarrierTest),
    pub tear_down: unsafe fn(*mut WriteBarrierTestMemberInitializingStoreNoBarrierTest),
    pub test_body: unsafe fn(*mut WriteBarrierTestMemberInitializingStoreNoBarrierTest),
    pub setup:
        unsafe fn(*mut WriteBarrierTestMemberInitializingStoreNoBarrierTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static WRITE_BARRIER_TEST_MEMBER_INITIALIZING_STORE_NO_BARRIER_TEST_VTABLE: rt::Const<(
    rt::VTable<WriteBarrierTestMemberInitializingStoreNoBarrierTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: WriteBarrierTestMemberInitializingStoreNoBarrierTestVtable {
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
pub struct WriteBarrierTestMemberReferenceAssignMemberTest {
    pub base: WriteBarrierTest,
}

rt::derives!(WriteBarrierTestMemberReferenceAssignMemberTest, base: WriteBarrierTest);

impl WriteBarrierTestMemberReferenceAssignMemberTest {
    pub unsafe fn test_body(&self) {
        let obj = make_garbage_collected::<GCed>(self.get_allocation_handle());
        let ref_obj = make_garbage_collected::<GCed>(self.get_allocation_handle());
        let m2 = ref_obj.next_ref();
        rt::local!(BasicMember<GCed, StrongMemberTag, DijkstraWriteBarrierPolicy>, m3 = <BasicMember<GCed, StrongMemberTag, DijkstraWriteBarrierPolicy>>::construct(obj));
        rt::object!(scope = ExpectWriteBarrierFires::construct(self.marker(), initializer_list::of(&[obj.cast()])));
        m2.assign(m3);
    }
}

pub static WRITE_BARRIER_TEST_MEMBER_REFERENCE_ASSIGN_MEMBER_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_write_barrier_test_member_reference_assign_member_test_test_info() {
    *WRITE_BARRIER_TEST_MEMBER_REFERENCE_ASSIGN_MEMBER_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"WriteBarrierTest".p(), rt::zeroed!(allocator<i8>))).0), c"MemberReferenceAssignMember".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/heap/cppgc/write-barrier-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 237)).0), get_type_id_write_barrier_test(), SuiteApiResolver::<WriteBarrierTest>::get_set_up_case_or_suite_str(c"../../test/unittests/heap/cppgc/write-barrier-unittest.cc".p(), 237), SuiteApiResolver::<WriteBarrierTest>::get_tear_down_case_or_suite_str(c"../../test/unittests/heap/cppgc/write-barrier-unittest.cc".p(), 237), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrWriteBarrierTestMemberReferenceAssignMemberTest>(TestFactoryImpl::<WriteBarrierTestMemberReferenceAssignMemberTest>::new_write_barrier_test_member_reference_assign_member_test())).0).release().cast())
    };
}

impl WriteBarrierTestMemberReferenceAssignMemberTest {
    #[inline]
    pub unsafe fn construct(&self) {
        WriteBarrierTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(WRITE_BARRIER_TEST_MEMBER_REFERENCE_ASSIGN_MEMBER_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { WriteBarrierTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WriteBarrierTestMemberReferenceAssignMemberTestVtable {
    pub destroy: unsafe fn(*mut WriteBarrierTestMemberReferenceAssignMemberTest),
    pub delete: unsafe fn(*mut WriteBarrierTestMemberReferenceAssignMemberTest),
    pub set_up: unsafe fn(*mut WriteBarrierTestMemberReferenceAssignMemberTest),
    pub tear_down: unsafe fn(*mut WriteBarrierTestMemberReferenceAssignMemberTest),
    pub test_body: unsafe fn(*mut WriteBarrierTestMemberReferenceAssignMemberTest),
    pub setup: unsafe fn(*mut WriteBarrierTestMemberReferenceAssignMemberTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static WRITE_BARRIER_TEST_MEMBER_REFERENCE_ASSIGN_MEMBER_TEST_VTABLE: rt::Const<(
    rt::VTable<WriteBarrierTestMemberReferenceAssignMemberTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: WriteBarrierTestMemberReferenceAssignMemberTestVtable {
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
pub struct WriteBarrierTestMemberSetSentinelValueNoBarrierTest {
    pub base: WriteBarrierTest,
}

rt::derives!(WriteBarrierTestMemberSetSentinelValueNoBarrierTest, base: WriteBarrierTest);

impl WriteBarrierTestMemberSetSentinelValueNoBarrierTest {
    pub unsafe fn test_body(&self) {
        let obj = make_garbage_collected::<GCed>(self.get_allocation_handle());
        let m = obj.next_ref();
        rt::object!(scope = ExpectNoWriteBarrierFires::construct(self.marker(), initializer_list::new()));
        m.assign_sentinel_pointer(SENTINEL_POINTER);
    }
}

pub static WRITE_BARRIER_TEST_MEMBER_SET_SENTINEL_VALUE_NO_BARRIER_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_write_barrier_test_member_set_sentinel_value_no_barrier_test_test_info() {
    *WRITE_BARRIER_TEST_MEMBER_SET_SENTINEL_VALUE_NO_BARRIER_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"WriteBarrierTest".p(), rt::zeroed!(allocator<i8>))).0), c"MemberSetSentinelValueNoBarrier".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/heap/cppgc/write-barrier-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 248)).0), get_type_id_write_barrier_test(), SuiteApiResolver::<WriteBarrierTest>::get_set_up_case_or_suite_str(c"../../test/unittests/heap/cppgc/write-barrier-unittest.cc".p(), 248), SuiteApiResolver::<WriteBarrierTest>::get_tear_down_case_or_suite_str(c"../../test/unittests/heap/cppgc/write-barrier-unittest.cc".p(), 248), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrWriteBarrierTestMemberSetSentinelValueNoBarrierTest>(TestFactoryImpl::<WriteBarrierTestMemberSetSentinelValueNoBarrierTest>::new_write_barrier_test_member_set_sentinel_value_no_barrier_test())).0).release().cast())
    };
}

impl WriteBarrierTestMemberSetSentinelValueNoBarrierTest {
    #[inline]
    pub unsafe fn construct(&self) {
        WriteBarrierTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(WRITE_BARRIER_TEST_MEMBER_SET_SENTINEL_VALUE_NO_BARRIER_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { WriteBarrierTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WriteBarrierTestMemberSetSentinelValueNoBarrierTestVtable {
    pub destroy: unsafe fn(*mut WriteBarrierTestMemberSetSentinelValueNoBarrierTest),
    pub delete: unsafe fn(*mut WriteBarrierTestMemberSetSentinelValueNoBarrierTest),
    pub set_up: unsafe fn(*mut WriteBarrierTestMemberSetSentinelValueNoBarrierTest),
    pub tear_down: unsafe fn(*mut WriteBarrierTestMemberSetSentinelValueNoBarrierTest),
    pub test_body: unsafe fn(*mut WriteBarrierTestMemberSetSentinelValueNoBarrierTest),
    pub setup:
        unsafe fn(*mut WriteBarrierTestMemberSetSentinelValueNoBarrierTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static WRITE_BARRIER_TEST_MEMBER_SET_SENTINEL_VALUE_NO_BARRIER_TEST_VTABLE: rt::Const<(
    rt::VTable<WriteBarrierTestMemberSetSentinelValueNoBarrierTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: WriteBarrierTestMemberSetSentinelValueNoBarrierTestVtable {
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
pub struct WriteBarrierTestMemberCopySentinelValueNoBarrierTest {
    pub base: WriteBarrierTest,
}

rt::derives!(WriteBarrierTestMemberCopySentinelValueNoBarrierTest, base: WriteBarrierTest);

impl WriteBarrierTestMemberCopySentinelValueNoBarrierTest {
    pub unsafe fn test_body(&self) {
        let obj1 = make_garbage_collected::<GCed>(self.get_allocation_handle());
        let m1 = obj1.next_ref();
        m1.assign_sentinel_pointer(SENTINEL_POINTER);
        rt::object!(scope = ExpectNoWriteBarrierFires::construct(self.marker(), initializer_list::new()));
        let obj2 = make_garbage_collected::<GCed>(self.get_allocation_handle());
        obj2.next_ref().assign(m1);
    }
}

pub static WRITE_BARRIER_TEST_MEMBER_COPY_SENTINEL_VALUE_NO_BARRIER_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_write_barrier_test_member_copy_sentinel_value_no_barrier_test_test_info() {
    *WRITE_BARRIER_TEST_MEMBER_COPY_SENTINEL_VALUE_NO_BARRIER_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"WriteBarrierTest".p(), rt::zeroed!(allocator<i8>))).0), c"MemberCopySentinelValueNoBarrier".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/heap/cppgc/write-barrier-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 257)).0), get_type_id_write_barrier_test(), SuiteApiResolver::<WriteBarrierTest>::get_set_up_case_or_suite_str(c"../../test/unittests/heap/cppgc/write-barrier-unittest.cc".p(), 257), SuiteApiResolver::<WriteBarrierTest>::get_tear_down_case_or_suite_str(c"../../test/unittests/heap/cppgc/write-barrier-unittest.cc".p(), 257), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrWriteBarrierTestMemberCopySentinelValueNoBarrierTest>(TestFactoryImpl::<WriteBarrierTestMemberCopySentinelValueNoBarrierTest>::new_write_barrier_test_member_copy_sentinel_value_no_barrier_test())).0).release().cast())
    };
}

impl WriteBarrierTestMemberCopySentinelValueNoBarrierTest {
    #[inline]
    pub unsafe fn construct(&self) {
        WriteBarrierTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(WRITE_BARRIER_TEST_MEMBER_COPY_SENTINEL_VALUE_NO_BARRIER_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { WriteBarrierTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WriteBarrierTestMemberCopySentinelValueNoBarrierTestVtable {
    pub destroy: unsafe fn(*mut WriteBarrierTestMemberCopySentinelValueNoBarrierTest),
    pub delete: unsafe fn(*mut WriteBarrierTestMemberCopySentinelValueNoBarrierTest),
    pub set_up: unsafe fn(*mut WriteBarrierTestMemberCopySentinelValueNoBarrierTest),
    pub tear_down: unsafe fn(*mut WriteBarrierTestMemberCopySentinelValueNoBarrierTest),
    pub test_body: unsafe fn(*mut WriteBarrierTestMemberCopySentinelValueNoBarrierTest),
    pub setup:
        unsafe fn(*mut WriteBarrierTestMemberCopySentinelValueNoBarrierTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static WRITE_BARRIER_TEST_MEMBER_COPY_SENTINEL_VALUE_NO_BARRIER_TEST_VTABLE: rt::Const<(
    rt::VTable<WriteBarrierTestMemberCopySentinelValueNoBarrierTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: WriteBarrierTestMemberCopySentinelValueNoBarrierTestVtable {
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

// =============================================================================
// Mixin support. ==============================================================
// =============================================================================

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Mixin {
    pub base: GarbageCollectedMixin,
    pub next: BasicMember<GCed, StrongMemberTag, DijkstraWriteBarrierPolicy>,
}

rt::derives!(Mixin, base: GarbageCollectedMixin);

impl Mixin {
    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self { base: GarbageCollectedMixin::new(), next: BasicMember::new() };
        this.vptr = Ptr::new(rt::table!(MIXIN_VTABLE));
        this
    }

    #[inline]
    pub unsafe fn trace(&self, visitor: Ptr<Visitor>) { visitor.trace(self.next.p()); }

    #[inline]
    pub unsafe fn bar(&self) {}
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MixinVtable {
    pub trace: unsafe fn(*const Mixin, *mut Visitor),
    pub bar: unsafe fn(*mut Mixin),
}

pub static MIXIN_VTABLE: rt::Const<(rt::VTable<MixinVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: MixinVtable { trace: |p0, p1| unsafe { (*p0).trace(Ptr::new(p1)) }, bar: |p0| unsafe { (*p0).bar() } },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ClassWithVirtual {
    pub vptr: Ptr<rt::Table>,
}

impl ClassWithVirtual {
    #[inline]
    pub unsafe fn new() -> Self { Self { vptr: Ptr::new(rt::table!(CLASS_WITH_VIRTUAL_VTABLE)) } }

    #[inline]
    pub unsafe fn foo(&self) {}
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ClassWithVirtualVtable {
    pub foo: unsafe fn(*mut ClassWithVirtual),
}

pub static CLASS_WITH_VIRTUAL_VTABLE: rt::Const<(rt::VTable<ClassWithVirtualVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: ClassWithVirtualVtable { foo: |p0| unsafe { (*p0).foo() } },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Child {
    pub base_class_with_virtual: ClassWithVirtual,
    pub base_mixin: Mixin,
}

rt::derives!(Child, base_class_with_virtual: ClassWithVirtual);

impl Child {
    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self { base_class_with_virtual: ClassWithVirtual::new(), base_mixin: Mixin::new() };
        this.vptr = Ptr::new(rt::table!(CHILD_VTABLE));
        this.base_mixin.vptr = Ptr::new(rt::table!(CHILD_VTABLE, 1));
        this
    }

    #[inline]
    pub unsafe fn trace(&self, visitor: Ptr<Visitor>) { self.base_mixin.trace(visitor); }

    #[inline]
    pub unsafe fn foo(&self) {}

    #[inline]
    pub unsafe fn bar(&self) {}
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ChildVtable {
    pub foo: unsafe fn(*mut Child),
    pub trace: unsafe fn(*const Child, *mut Visitor),
    pub bar: unsafe fn(*mut Child),
}

pub static CHILD_VTABLE: rt::Const<(rt::VTable<ChildVtable>, rt::VTable<MixinVtable>)> = rt::Const::new((
    rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: ChildVtable {
            foo: |p0| unsafe { (*p0).foo() },
            trace: |p0, p1| unsafe { (*p0).trace(Ptr::new(p1)) },
            bar: |p0| unsafe { (*p0).bar() },
        },
    },
    rt::VTable {
        offset_to_top: -(offset_of!(Child, base_mixin) as isize),
        type_info: ptr::null(),
        slots: MixinVtable {
            trace: |p0, p1| unsafe {
                Ptr::new(p0 as *mut u8).sub(offset_of!(Child, base_mixin)).cast::<Child>().trace(Ptr::new(p1))
            },
            bar: |p0| unsafe { Ptr::new(p0 as *mut u8).sub(offset_of!(Child, base_mixin)).cast::<Child>().bar() },
        },
    },
));

rt::forward!(Child as New: new() -> Self = Self::new);
rt::forward!(Child as Trace: trace(&self, visitor: Ptr<Visitor>) = Self::trace);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ParentWithMixinPointer {
    pub vptr: Ptr<rt::Table>,
    pub mixin: BasicMember<Mixin, StrongMemberTag, DijkstraWriteBarrierPolicy>,
}

impl ParentWithMixinPointer {
    #[inline]
    pub unsafe fn new() -> Self {
        Self { vptr: Ptr::new(rt::table!(PARENT_WITH_MIXIN_POINTER_VTABLE)), mixin: BasicMember::new() }
    }

    #[inline]
    pub unsafe fn set_mixin(&self, mixin: Ptr<Mixin>) { self.mixin.assign_ptr(mixin); }

    #[inline]
    pub unsafe fn trace(&self, visitor: Ptr<Visitor>) { visitor.trace_2(self.mixin.p()); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ParentWithMixinPointerVtable {
    pub trace: unsafe fn(*const ParentWithMixinPointer, *mut Visitor),
}

pub static PARENT_WITH_MIXIN_POINTER_VTABLE: rt::Const<(rt::VTable<ParentWithMixinPointerVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: ParentWithMixinPointerVtable { trace: |p0, p1| unsafe { (*p0).trace(Ptr::new(p1)) } },
    },));

rt::derives!(ParentWithMixinPointer as GarbageCollected<ParentWithMixinPointer>);

rt::forward!(ParentWithMixinPointer as New: new() -> Self = Self::new);
rt::forward!(ParentWithMixinPointer as Trace: trace(&self, visitor: Ptr<Visitor>) = Self::trace);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WriteBarrierTestWriteBarrierOnUnmarkedMixinApplicationTest {
    pub base: WriteBarrierTest,
}

rt::derives!(WriteBarrierTestWriteBarrierOnUnmarkedMixinApplicationTest, base: WriteBarrierTest);

impl WriteBarrierTestWriteBarrierOnUnmarkedMixinApplicationTest {
    pub unsafe fn test_body(&self) {
        let parent = make_garbage_collected::<ParentWithMixinPointer>(self.get_allocation_handle());
        let child = make_garbage_collected::<Child>(self.get_allocation_handle());
        let mixin: Ptr<Mixin> =
            if child.is_null() { Ptr::null() } else { child.cast::<u8>().add(size_of::<ClassWithVirtual>()).cast() };
        {
            rt::object!(AssertionResult, mut gtest_ar = cmp_helper_ne_void_void(c"static_cast<void*>(child)".p(), c"static_cast<void*>(mixin)".p(), Ptr::to(&mut child.cast()), Ptr::to(&mut mixin.cast())));
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/heap/cppgc/write-barrier-unittest.cc".p(),
                        321,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        rt::object!(scope = ExpectWriteBarrierFires::construct(self.marker(), initializer_list::of(&[child.cast()])));
        parent.set_mixin(mixin);
    }
}

pub static WRITE_BARRIER_TEST_WRITE_BARRIER_ON_UNMARKED_MIXIN_APPLICATION_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_write_barrier_test_write_barrier_on_unmarked_mixin_application_test_test_info() {
    *WRITE_BARRIER_TEST_WRITE_BARRIER_ON_UNMARKED_MIXIN_APPLICATION_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"WriteBarrierTest".p(), rt::zeroed!(allocator<i8>))).0), c"WriteBarrierOnUnmarkedMixinApplication".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/heap/cppgc/write-barrier-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 316)).0), get_type_id_write_barrier_test(), SuiteApiResolver::<WriteBarrierTest>::get_set_up_case_or_suite_str(c"../../test/unittests/heap/cppgc/write-barrier-unittest.cc".p(), 316), SuiteApiResolver::<WriteBarrierTest>::get_tear_down_case_or_suite_str(c"../../test/unittests/heap/cppgc/write-barrier-unittest.cc".p(), 316), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrWriteBarrierTestWriteBarrierOnUnmarkedMixinApplicationTest>(TestFactoryImpl::<WriteBarrierTestWriteBarrierOnUnmarkedMixinApplicationTest>::new_write_barrier_test_write_barrier_on_unmarked_mixin_application_test())).0).release().cast())
    };
}

impl WriteBarrierTestWriteBarrierOnUnmarkedMixinApplicationTest {
    #[inline]
    pub unsafe fn construct(&self) {
        WriteBarrierTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(WRITE_BARRIER_TEST_WRITE_BARRIER_ON_UNMARKED_MIXIN_APPLICATION_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { WriteBarrierTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WriteBarrierTestWriteBarrierOnUnmarkedMixinApplicationTestVtable {
    pub destroy: unsafe fn(*mut WriteBarrierTestWriteBarrierOnUnmarkedMixinApplicationTest),
    pub delete: unsafe fn(*mut WriteBarrierTestWriteBarrierOnUnmarkedMixinApplicationTest),
    pub set_up: unsafe fn(*mut WriteBarrierTestWriteBarrierOnUnmarkedMixinApplicationTest),
    pub tear_down: unsafe fn(*mut WriteBarrierTestWriteBarrierOnUnmarkedMixinApplicationTest),
    pub test_body: unsafe fn(*mut WriteBarrierTestWriteBarrierOnUnmarkedMixinApplicationTest),
    pub setup: unsafe fn(
        *mut WriteBarrierTestWriteBarrierOnUnmarkedMixinApplicationTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static WRITE_BARRIER_TEST_WRITE_BARRIER_ON_UNMARKED_MIXIN_APPLICATION_TEST_VTABLE: rt::Const<(
    rt::VTable<WriteBarrierTestWriteBarrierOnUnmarkedMixinApplicationTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: WriteBarrierTestWriteBarrierOnUnmarkedMixinApplicationTestVtable {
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
pub struct WriteBarrierTestNoWriteBarrierOnMarkedMixinApplicationTest {
    pub base: WriteBarrierTest,
}

rt::derives!(WriteBarrierTestNoWriteBarrierOnMarkedMixinApplicationTest, base: WriteBarrierTest);

impl WriteBarrierTestNoWriteBarrierOnMarkedMixinApplicationTest {
    pub unsafe fn test_body(&self) {
        let parent = make_garbage_collected::<ParentWithMixinPointer>(self.get_allocation_handle());
        let child = make_garbage_collected::<Child>(self.get_allocation_handle());
        expect_true!(
            HeapObjectHeader::from_object_mut(child.cast()).try_mark_atomic(),
            c"../../test/unittests/heap/cppgc/write-barrier-unittest.cc",
            c"HeapObjectHeader::FromObject(child).TryMarkAtomic()",
            332
        );
        let mixin: Ptr<Mixin> =
            if child.is_null() { Ptr::null() } else { child.cast::<u8>().add(size_of::<ClassWithVirtual>()).cast() };
        {
            rt::object!(AssertionResult, mut gtest_ar = cmp_helper_ne_void_void(c"static_cast<void*>(child)".p(), c"static_cast<void*>(mixin)".p(), Ptr::to(&mut child.cast()), Ptr::to(&mut mixin.cast())));
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/heap/cppgc/write-barrier-unittest.cc".p(),
                        334,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        rt::object!(scope = ExpectNoWriteBarrierFires::construct(self.marker(), initializer_list::of(&[child.cast()])));
        parent.set_mixin(mixin);
    }
}

pub static WRITE_BARRIER_TEST_NO_WRITE_BARRIER_ON_MARKED_MIXIN_APPLICATION_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_write_barrier_test_no_write_barrier_on_marked_mixin_application_test_test_info() {
    *WRITE_BARRIER_TEST_NO_WRITE_BARRIER_ON_MARKED_MIXIN_APPLICATION_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"WriteBarrierTest".p(), rt::zeroed!(allocator<i8>))).0), c"NoWriteBarrierOnMarkedMixinApplication".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/heap/cppgc/write-barrier-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 328)).0), get_type_id_write_barrier_test(), SuiteApiResolver::<WriteBarrierTest>::get_set_up_case_or_suite_str(c"../../test/unittests/heap/cppgc/write-barrier-unittest.cc".p(), 328), SuiteApiResolver::<WriteBarrierTest>::get_tear_down_case_or_suite_str(c"../../test/unittests/heap/cppgc/write-barrier-unittest.cc".p(), 328), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrWriteBarrierTestNoWriteBarrierOnMarkedMixinApplicationTest>(TestFactoryImpl::<WriteBarrierTestNoWriteBarrierOnMarkedMixinApplicationTest>::new_write_barrier_test_no_write_barrier_on_marked_mixin_application_test())).0).release().cast())
    };
}

impl WriteBarrierTestNoWriteBarrierOnMarkedMixinApplicationTest {
    #[inline]
    pub unsafe fn construct(&self) {
        WriteBarrierTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(WRITE_BARRIER_TEST_NO_WRITE_BARRIER_ON_MARKED_MIXIN_APPLICATION_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { WriteBarrierTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WriteBarrierTestNoWriteBarrierOnMarkedMixinApplicationTestVtable {
    pub destroy: unsafe fn(*mut WriteBarrierTestNoWriteBarrierOnMarkedMixinApplicationTest),
    pub delete: unsafe fn(*mut WriteBarrierTestNoWriteBarrierOnMarkedMixinApplicationTest),
    pub set_up: unsafe fn(*mut WriteBarrierTestNoWriteBarrierOnMarkedMixinApplicationTest),
    pub tear_down: unsafe fn(*mut WriteBarrierTestNoWriteBarrierOnMarkedMixinApplicationTest),
    pub test_body: unsafe fn(*mut WriteBarrierTestNoWriteBarrierOnMarkedMixinApplicationTest),
    pub setup: unsafe fn(
        *mut WriteBarrierTestNoWriteBarrierOnMarkedMixinApplicationTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static WRITE_BARRIER_TEST_NO_WRITE_BARRIER_ON_MARKED_MIXIN_APPLICATION_TEST_VTABLE: rt::Const<(
    rt::VTable<WriteBarrierTestNoWriteBarrierOnMarkedMixinApplicationTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: WriteBarrierTestNoWriteBarrierOnMarkedMixinApplicationTestVtable {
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
pub struct NoWriteBarrierTestWriteBarrierBailoutWhenMarkingIsOffTest {
    pub base: NoWriteBarrierTest,
}

rt::derives!(NoWriteBarrierTestWriteBarrierBailoutWhenMarkingIsOffTest, base: NoWriteBarrierTest);

impl NoWriteBarrierTestWriteBarrierBailoutWhenMarkingIsOffTest {
    pub unsafe fn test_body(&self) {
        let mut object1 = make_garbage_collected::<GCed>(self.get_allocation_handle());
        let object2 = make_garbage_collected_4::<GCed, _, _>(self.get_allocation_handle(), object1.p());
        expect_false!(
            object1.is_marked(),
            c"../../test/unittests/heap/cppgc/write-barrier-unittest.cc",
            c"object1->IsMarked()",
            353
        );
        let mut params = WriteBarrierParams::new();
        let expected: WriteBarrierType = if Heap::from_mut(self.get_heap()).generational_gc_supported() {
            WriteBarrierType::Generational
        } else {
            WriteBarrierType::None
        };
        expect_eq!(expected.p(), Ptr::to(&mut HeapConsistency::get_write_barrier_type_void_void(object2.next_ref().get_slot_for_testing().cast(), object2.next_ref().get().cast(), params.p())), WriteBarrierType, WriteBarrierType, c"expected", c"HeapConsistency::GetWriteBarrierType( object2->next_ref().GetSlotForTesting(), object2->next_ref().Get(), params)", c"../../test/unittests/heap/cppgc/write-barrier-unittest.cc", 361);
        expect_false_2!(
            object1.is_marked(),
            c"../../test/unittests/heap/cppgc/write-barrier-unittest.cc",
            c"object1->IsMarked()",
            362
        );
    }
}

pub static NO_WRITE_BARRIER_TEST_WRITE_BARRIER_BAILOUT_WHEN_MARKING_IS_OFF_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_no_write_barrier_test_write_barrier_bailout_when_marking_is_off_test_test_info() {
    *NO_WRITE_BARRIER_TEST_WRITE_BARRIER_BAILOUT_WHEN_MARKING_IS_OFF_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"NoWriteBarrierTest".p(), rt::zeroed!(allocator<i8>))).0), c"WriteBarrierBailoutWhenMarkingIsOff".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/heap/cppgc/write-barrier-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 349)).0), get_type_id_no_write_barrier_test(), SuiteApiResolver::<NoWriteBarrierTest>::get_set_up_case_or_suite_str(c"../../test/unittests/heap/cppgc/write-barrier-unittest.cc".p(), 349), SuiteApiResolver::<NoWriteBarrierTest>::get_tear_down_case_or_suite_str(c"../../test/unittests/heap/cppgc/write-barrier-unittest.cc".p(), 349), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrNoWriteBarrierTestWriteBarrierBailoutWhenMarkingIsOffTest>(TestFactoryImpl::<NoWriteBarrierTestWriteBarrierBailoutWhenMarkingIsOffTest>::new_no_write_barrier_test_write_barrier_bailout_when_marking_is_off_test())).0).release().cast())
    };
}

impl NoWriteBarrierTestWriteBarrierBailoutWhenMarkingIsOffTest {
    #[inline]
    pub unsafe fn construct(&self) {
        NoWriteBarrierTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(NO_WRITE_BARRIER_TEST_WRITE_BARRIER_BAILOUT_WHEN_MARKING_IS_OFF_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { NoWriteBarrierTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NoWriteBarrierTestWriteBarrierBailoutWhenMarkingIsOffTestVtable {
    pub destroy: unsafe fn(*mut NoWriteBarrierTestWriteBarrierBailoutWhenMarkingIsOffTest),
    pub delete: unsafe fn(*mut NoWriteBarrierTestWriteBarrierBailoutWhenMarkingIsOffTest),
    pub set_up: unsafe fn(*mut NoWriteBarrierTestWriteBarrierBailoutWhenMarkingIsOffTest),
    pub tear_down: unsafe fn(*mut NoWriteBarrierTestWriteBarrierBailoutWhenMarkingIsOffTest),
    pub test_body: unsafe fn(*mut NoWriteBarrierTestWriteBarrierBailoutWhenMarkingIsOffTest),
    pub setup:
        unsafe fn(*mut NoWriteBarrierTestWriteBarrierBailoutWhenMarkingIsOffTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static NO_WRITE_BARRIER_TEST_WRITE_BARRIER_BAILOUT_WHEN_MARKING_IS_OFF_TEST_VTABLE: rt::Const<(
    rt::VTable<NoWriteBarrierTestWriteBarrierBailoutWhenMarkingIsOffTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: NoWriteBarrierTestWriteBarrierBailoutWhenMarkingIsOffTestVtable {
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
pub struct WriteBarrierTestDijkstraWriteBarrierTriggersWhenMarkingIsOnTest {
    pub base: WriteBarrierTest,
}

rt::derives!(WriteBarrierTestDijkstraWriteBarrierTriggersWhenMarkingIsOnTest, base: WriteBarrierTest);

impl WriteBarrierTestDijkstraWriteBarrierTriggersWhenMarkingIsOnTest {
    pub unsafe fn test_body(&self) {
        let mut object1 = make_garbage_collected::<GCed>(self.get_allocation_handle());
        let object2 = make_garbage_collected_4::<GCed, _, _>(self.get_allocation_handle(), object1.p());
        rt::object!(scope = ExpectWriteBarrierFires::construct(self.marker(), initializer_list::of(&[object1.cast()])));
        expect_false!(
            object1.is_marked(),
            c"../../test/unittests/heap/cppgc/write-barrier-unittest.cc",
            c"object1->IsMarked()",
            371
        );
        let mut params = WriteBarrierParams::new();
        expect_eq!(Ptr::to(&mut WriteBarrierType::Marking), Ptr::to(&mut HeapConsistency::get_write_barrier_type_void_void(object2.next_ref().get_slot_for_testing().cast(), object2.next_ref().get().cast(), params.p())), WriteBarrierType, WriteBarrierType, c"WriteBarrierType::kMarking", c"HeapConsistency::GetWriteBarrierType( object2->next_ref().GetSlotForTesting(), object2->next_ref().Get(), params)", c"../../test/unittests/heap/cppgc/write-barrier-unittest.cc", 376);
        HeapConsistency::dijkstra_write_barrier(params.p(), object2.next_ref().get().cast());
        expect_true_2!(
            object1.is_marked(),
            c"../../test/unittests/heap/cppgc/write-barrier-unittest.cc",
            c"object1->IsMarked()",
            378
        );
    }
}

pub static WRITE_BARRIER_TEST_DIJKSTRA_WRITE_BARRIER_TRIGGERS_WHEN_MARKING_IS_ON_TEST_TEST_INFO: rt::Late<
    Ptr<TestInfo>,
> = rt::Late::zeroed();

pub unsafe fn start_write_barrier_test_dijkstra_write_barrier_triggers_when_marking_is_on_test_test_info() {
    *WRITE_BARRIER_TEST_DIJKSTRA_WRITE_BARRIER_TRIGGERS_WHEN_MARKING_IS_ON_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"WriteBarrierTest".p(), rt::zeroed!(allocator<i8>))).0), c"DijkstraWriteBarrierTriggersWhenMarkingIsOn".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/heap/cppgc/write-barrier-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 366)).0), get_type_id_write_barrier_test(), SuiteApiResolver::<WriteBarrierTest>::get_set_up_case_or_suite_str(c"../../test/unittests/heap/cppgc/write-barrier-unittest.cc".p(), 366), SuiteApiResolver::<WriteBarrierTest>::get_tear_down_case_or_suite_str(c"../../test/unittests/heap/cppgc/write-barrier-unittest.cc".p(), 366), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrWriteBarrierTestDijkstraWriteBarrierTriggersWhenMarkingIsOnTest>(TestFactoryImpl::<WriteBarrierTestDijkstraWriteBarrierTriggersWhenMarkingIsOnTest>::new_write_barrier_test_dijkstra_write_barrier_triggers_when_marking_is_on_test())).0).release().cast())
    };
}

impl WriteBarrierTestDijkstraWriteBarrierTriggersWhenMarkingIsOnTest {
    #[inline]
    pub unsafe fn construct(&self) {
        WriteBarrierTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(WRITE_BARRIER_TEST_DIJKSTRA_WRITE_BARRIER_TRIGGERS_WHEN_MARKING_IS_ON_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { WriteBarrierTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WriteBarrierTestDijkstraWriteBarrierTriggersWhenMarkingIsOnTestVtable {
    pub destroy: unsafe fn(*mut WriteBarrierTestDijkstraWriteBarrierTriggersWhenMarkingIsOnTest),
    pub delete: unsafe fn(*mut WriteBarrierTestDijkstraWriteBarrierTriggersWhenMarkingIsOnTest),
    pub set_up: unsafe fn(*mut WriteBarrierTestDijkstraWriteBarrierTriggersWhenMarkingIsOnTest),
    pub tear_down: unsafe fn(*mut WriteBarrierTestDijkstraWriteBarrierTriggersWhenMarkingIsOnTest),
    pub test_body: unsafe fn(*mut WriteBarrierTestDijkstraWriteBarrierTriggersWhenMarkingIsOnTest),
    pub setup: unsafe fn(
        *mut WriteBarrierTestDijkstraWriteBarrierTriggersWhenMarkingIsOnTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static WRITE_BARRIER_TEST_DIJKSTRA_WRITE_BARRIER_TRIGGERS_WHEN_MARKING_IS_ON_TEST_VTABLE: rt::Const<(
    rt::VTable<WriteBarrierTestDijkstraWriteBarrierTriggersWhenMarkingIsOnTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: WriteBarrierTestDijkstraWriteBarrierTriggersWhenMarkingIsOnTestVtable {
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
pub struct WriteBarrierTestDijkstraWriteBarrierBailoutIfMarkedTest {
    pub base: WriteBarrierTest,
}

rt::derives!(WriteBarrierTestDijkstraWriteBarrierBailoutIfMarkedTest, base: WriteBarrierTest);

impl WriteBarrierTestDijkstraWriteBarrierBailoutIfMarkedTest {
    pub unsafe fn test_body(&self) {
        let mut object1 = make_garbage_collected::<GCed>(self.get_allocation_handle());
        let object2 = make_garbage_collected_4::<GCed, _, _>(self.get_allocation_handle(), object1.p());
        expect_true!(
            HeapObjectHeader::from_object_mut(object1.cast()).try_mark_atomic(),
            c"../../test/unittests/heap/cppgc/write-barrier-unittest.cc",
            c"HeapObjectHeader::FromObject(object1).TryMarkAtomic()",
            385
        );
        rt::object!(
            scope = ExpectNoWriteBarrierFires::construct(self.marker(), initializer_list::of(&[object1.cast()]))
        );
        let mut params = WriteBarrierParams::new();
        expect_eq!(Ptr::to(&mut WriteBarrierType::Marking), Ptr::to(&mut HeapConsistency::get_write_barrier_type_void_void(object2.next_ref().get_slot_for_testing().cast(), object2.next_ref().get().cast(), params.p())), WriteBarrierType, WriteBarrierType, c"WriteBarrierType::kMarking", c"HeapConsistency::GetWriteBarrierType( object2->next_ref().GetSlotForTesting(), object2->next_ref().Get(), params)", c"../../test/unittests/heap/cppgc/write-barrier-unittest.cc", 392);
        HeapConsistency::dijkstra_write_barrier(params.p(), object2.next_ref().get().cast());
    }
}

pub static WRITE_BARRIER_TEST_DIJKSTRA_WRITE_BARRIER_BAILOUT_IF_MARKED_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_write_barrier_test_dijkstra_write_barrier_bailout_if_marked_test_test_info() {
    *WRITE_BARRIER_TEST_DIJKSTRA_WRITE_BARRIER_BAILOUT_IF_MARKED_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"WriteBarrierTest".p(), rt::zeroed!(allocator<i8>))).0), c"DijkstraWriteBarrierBailoutIfMarked".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/heap/cppgc/write-barrier-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 382)).0), get_type_id_write_barrier_test(), SuiteApiResolver::<WriteBarrierTest>::get_set_up_case_or_suite_str(c"../../test/unittests/heap/cppgc/write-barrier-unittest.cc".p(), 382), SuiteApiResolver::<WriteBarrierTest>::get_tear_down_case_or_suite_str(c"../../test/unittests/heap/cppgc/write-barrier-unittest.cc".p(), 382), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrWriteBarrierTestDijkstraWriteBarrierBailoutIfMarkedTest>(TestFactoryImpl::<WriteBarrierTestDijkstraWriteBarrierBailoutIfMarkedTest>::new_write_barrier_test_dijkstra_write_barrier_bailout_if_marked_test())).0).release().cast())
    };
}

impl WriteBarrierTestDijkstraWriteBarrierBailoutIfMarkedTest {
    #[inline]
    pub unsafe fn construct(&self) {
        WriteBarrierTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(WRITE_BARRIER_TEST_DIJKSTRA_WRITE_BARRIER_BAILOUT_IF_MARKED_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { WriteBarrierTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WriteBarrierTestDijkstraWriteBarrierBailoutIfMarkedTestVtable {
    pub destroy: unsafe fn(*mut WriteBarrierTestDijkstraWriteBarrierBailoutIfMarkedTest),
    pub delete: unsafe fn(*mut WriteBarrierTestDijkstraWriteBarrierBailoutIfMarkedTest),
    pub set_up: unsafe fn(*mut WriteBarrierTestDijkstraWriteBarrierBailoutIfMarkedTest),
    pub tear_down: unsafe fn(*mut WriteBarrierTestDijkstraWriteBarrierBailoutIfMarkedTest),
    pub test_body: unsafe fn(*mut WriteBarrierTestDijkstraWriteBarrierBailoutIfMarkedTest),
    pub setup:
        unsafe fn(*mut WriteBarrierTestDijkstraWriteBarrierBailoutIfMarkedTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static WRITE_BARRIER_TEST_DIJKSTRA_WRITE_BARRIER_BAILOUT_IF_MARKED_TEST_VTABLE: rt::Const<(
    rt::VTable<WriteBarrierTestDijkstraWriteBarrierBailoutIfMarkedTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: WriteBarrierTestDijkstraWriteBarrierBailoutIfMarkedTestVtable {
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
pub struct InlinedObject {
    pub ref_: BasicMember<GCed, StrongMemberTag, DijkstraWriteBarrierPolicy>,
}

impl InlinedObject {
    #[inline]
    pub unsafe fn new() -> Self { Self { ref_: BasicMember::new() } }

    #[inline]
    pub unsafe fn trace(&self, v: Ptr<Visitor>) { v.trace(self.ref_.p()); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GCedWithInlinedArray {
    pub objects: [InlinedObject; GCedWithInlinedArray::NUM_REFERENCES],
}

impl GCedWithInlinedArray {
    pub const NUM_REFERENCES: usize = 4;

    #[inline]
    pub unsafe fn construct(&self, value2: Ptr<GCed>) {
        rt::construct_array(self.objects.p().cast::<InlinedObject>(), rt::len(self.objects.p()), |e_1| {
            *e_1.m() = InlinedObject::new()
        });
        self.objects[2].ref_.construct(value2);
    }

    #[inline]
    pub unsafe fn trace(&self, v: Ptr<Visitor>) {
        for i in 0..Self::NUM_REFERENCES {
            v.trace_object::<_, TraceTraitBase<InlinedObject>>(self.objects.p().cast::<InlinedObject>().add(i));
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WriteBarrierTestDijkstraWriteBarrierRangeTriggersWhenMarkingIsOnTest {
    pub base: WriteBarrierTest,
}

rt::derives!(WriteBarrierTestDijkstraWriteBarrierRangeTriggersWhenMarkingIsOnTest, base: WriteBarrierTest);

impl WriteBarrierTestDijkstraWriteBarrierRangeTriggersWhenMarkingIsOnTest {
    pub unsafe fn test_body(&self) {
        let mut object1 = make_garbage_collected::<GCed>(self.get_allocation_handle());
        let object2 = make_garbage_collected_4::<GCedWithInlinedArray, _, _>(self.get_allocation_handle(), object1.p());
        rt::object!(scope = ExpectWriteBarrierFires::construct(self.marker(), initializer_list::of(&[object1.cast()])));
        expect_false!(
            object1.is_marked(),
            c"../../test/unittests/heap/cppgc/write-barrier-unittest.cc",
            c"object1->IsMarked()",
            432
        );
        let mut params = WriteBarrierParams::new();
        expect_eq!(Ptr::to(&mut WriteBarrierType::Marking), Ptr::to(&mut HeapConsistency::get_write_barrier_type_void_with_callback(object2.objects.p().cast(), params.p(), move || self.get_heap().get_heap_handle())), WriteBarrierType, WriteBarrierType, c"WriteBarrierType::kMarking", c"HeapConsistency::GetWriteBarrierType( object2->objects, params, [this]() -> HeapHandle& { return GetHeap()->GetHeapHandle(); })", c"../../test/unittests/heap/cppgc/write-barrier-unittest.cc", 438);
        HeapConsistency::dijkstra_write_barrier_range(
            params.p(),
            object2.objects.p().cast(),
            size_of::<InlinedObject>(),
            4,
            Some(TraceTraitBase::<InlinedObject>::trace_plain_inlined_object),
        );
        expect_true_2!(
            object1.is_marked(),
            c"../../test/unittests/heap/cppgc/write-barrier-unittest.cc",
            c"object1->IsMarked()",
            442
        );
    }
}

pub static WRITE_BARRIER_TEST_DIJKSTRA_WRITE_BARRIER_RANGE_TRIGGERS_WHEN_MARKING_IS_ON_TEST_TEST_INFO: rt::Late<
    Ptr<TestInfo>,
> = rt::Late::zeroed();

pub unsafe fn start_write_barrier_test_dijkstra_write_barrier_range_triggers_when_marking_is_on_test_test_info() {
    *WRITE_BARRIER_TEST_DIJKSTRA_WRITE_BARRIER_RANGE_TRIGGERS_WHEN_MARKING_IS_ON_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"WriteBarrierTest".p(), rt::zeroed!(allocator<i8>))).0), c"DijkstraWriteBarrierRangeTriggersWhenMarkingIsOn".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/heap/cppgc/write-barrier-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 426)).0), get_type_id_write_barrier_test(), SuiteApiResolver::<WriteBarrierTest>::get_set_up_case_or_suite_str(c"../../test/unittests/heap/cppgc/write-barrier-unittest.cc".p(), 426), SuiteApiResolver::<WriteBarrierTest>::get_tear_down_case_or_suite_str(c"../../test/unittests/heap/cppgc/write-barrier-unittest.cc".p(), 426), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrWriteBarrierTestDijkstraWriteBarrierRangeTriggersWhenMarkingIsOnTest>(TestFactoryImpl::<WriteBarrierTestDijkstraWriteBarrierRangeTriggersWhenMarkingIsOnTest>::new_write_barrier_test_dijkstra_write_barrier_range_triggers_when_marking_is_on_test())).0).release().cast())
    };
}

impl WriteBarrierTestDijkstraWriteBarrierRangeTriggersWhenMarkingIsOnTest {
    #[inline]
    pub unsafe fn construct(&self) {
        WriteBarrierTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(
            WRITE_BARRIER_TEST_DIJKSTRA_WRITE_BARRIER_RANGE_TRIGGERS_WHEN_MARKING_IS_ON_TEST_VTABLE
        ));
    }

    #[inline]
    pub unsafe fn destroy(&self) { WriteBarrierTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WriteBarrierTestDijkstraWriteBarrierRangeTriggersWhenMarkingIsOnTestVtable {
    pub destroy: unsafe fn(*mut WriteBarrierTestDijkstraWriteBarrierRangeTriggersWhenMarkingIsOnTest),
    pub delete: unsafe fn(*mut WriteBarrierTestDijkstraWriteBarrierRangeTriggersWhenMarkingIsOnTest),
    pub set_up: unsafe fn(*mut WriteBarrierTestDijkstraWriteBarrierRangeTriggersWhenMarkingIsOnTest),
    pub tear_down: unsafe fn(*mut WriteBarrierTestDijkstraWriteBarrierRangeTriggersWhenMarkingIsOnTest),
    pub test_body: unsafe fn(*mut WriteBarrierTestDijkstraWriteBarrierRangeTriggersWhenMarkingIsOnTest),
    pub setup: unsafe fn(
        *mut WriteBarrierTestDijkstraWriteBarrierRangeTriggersWhenMarkingIsOnTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static WRITE_BARRIER_TEST_DIJKSTRA_WRITE_BARRIER_RANGE_TRIGGERS_WHEN_MARKING_IS_ON_TEST_VTABLE: rt::Const<(
    rt::VTable<WriteBarrierTestDijkstraWriteBarrierRangeTriggersWhenMarkingIsOnTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: WriteBarrierTestDijkstraWriteBarrierRangeTriggersWhenMarkingIsOnTestVtable {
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
pub struct WriteBarrierTestDijkstraWriteBarrierRangeBailoutIfMarkedTest {
    pub base: WriteBarrierTest,
}

rt::derives!(WriteBarrierTestDijkstraWriteBarrierRangeBailoutIfMarkedTest, base: WriteBarrierTest);

impl WriteBarrierTestDijkstraWriteBarrierRangeBailoutIfMarkedTest {
    pub unsafe fn test_body(&self) {
        let mut object1 = make_garbage_collected::<GCed>(self.get_allocation_handle());
        let object2 = make_garbage_collected_4::<GCedWithInlinedArray, _, _>(self.get_allocation_handle(), object1.p());
        expect_true!(
            HeapObjectHeader::from_object_mut(object1.cast()).try_mark_atomic(),
            c"../../test/unittests/heap/cppgc/write-barrier-unittest.cc",
            c"HeapObjectHeader::FromObject(object1).TryMarkAtomic()",
            450
        );
        rt::object!(
            scope = ExpectNoWriteBarrierFires::construct(self.marker(), initializer_list::of(&[object1.cast()]))
        );
        let mut params = WriteBarrierParams::new();
        expect_eq!(Ptr::to(&mut WriteBarrierType::Marking), Ptr::to(&mut HeapConsistency::get_write_barrier_type_void_with_callback(object2.objects.p().cast(), params.p(), move || self.get_heap().get_heap_handle())), WriteBarrierType, WriteBarrierType, c"WriteBarrierType::kMarking", c"HeapConsistency::GetWriteBarrierType( object2->objects, params, [this]() -> HeapHandle& { return GetHeap()->GetHeapHandle(); })", c"../../test/unittests/heap/cppgc/write-barrier-unittest.cc", 458);
        HeapConsistency::dijkstra_write_barrier_range(
            params.p(),
            object2.objects.p().cast(),
            size_of::<InlinedObject>(),
            4,
            Some(TraceTraitBase::<InlinedObject>::trace_plain_inlined_object),
        );
    }
}

pub static WRITE_BARRIER_TEST_DIJKSTRA_WRITE_BARRIER_RANGE_BAILOUT_IF_MARKED_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_write_barrier_test_dijkstra_write_barrier_range_bailout_if_marked_test_test_info() {
    *WRITE_BARRIER_TEST_DIJKSTRA_WRITE_BARRIER_RANGE_BAILOUT_IF_MARKED_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"WriteBarrierTest".p(), rt::zeroed!(allocator<i8>))).0), c"DijkstraWriteBarrierRangeBailoutIfMarked".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/heap/cppgc/write-barrier-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 446)).0), get_type_id_write_barrier_test(), SuiteApiResolver::<WriteBarrierTest>::get_set_up_case_or_suite_str(c"../../test/unittests/heap/cppgc/write-barrier-unittest.cc".p(), 446), SuiteApiResolver::<WriteBarrierTest>::get_tear_down_case_or_suite_str(c"../../test/unittests/heap/cppgc/write-barrier-unittest.cc".p(), 446), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrWriteBarrierTestDijkstraWriteBarrierRangeBailoutIfMarkedTest>(TestFactoryImpl::<WriteBarrierTestDijkstraWriteBarrierRangeBailoutIfMarkedTest>::new_write_barrier_test_dijkstra_write_barrier_range_bailout_if_marked_test())).0).release().cast())
    };
}

impl WriteBarrierTestDijkstraWriteBarrierRangeBailoutIfMarkedTest {
    #[inline]
    pub unsafe fn construct(&self) {
        WriteBarrierTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(WRITE_BARRIER_TEST_DIJKSTRA_WRITE_BARRIER_RANGE_BAILOUT_IF_MARKED_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { WriteBarrierTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WriteBarrierTestDijkstraWriteBarrierRangeBailoutIfMarkedTestVtable {
    pub destroy: unsafe fn(*mut WriteBarrierTestDijkstraWriteBarrierRangeBailoutIfMarkedTest),
    pub delete: unsafe fn(*mut WriteBarrierTestDijkstraWriteBarrierRangeBailoutIfMarkedTest),
    pub set_up: unsafe fn(*mut WriteBarrierTestDijkstraWriteBarrierRangeBailoutIfMarkedTest),
    pub tear_down: unsafe fn(*mut WriteBarrierTestDijkstraWriteBarrierRangeBailoutIfMarkedTest),
    pub test_body: unsafe fn(*mut WriteBarrierTestDijkstraWriteBarrierRangeBailoutIfMarkedTest),
    pub setup: unsafe fn(
        *mut WriteBarrierTestDijkstraWriteBarrierRangeBailoutIfMarkedTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static WRITE_BARRIER_TEST_DIJKSTRA_WRITE_BARRIER_RANGE_BAILOUT_IF_MARKED_TEST_VTABLE: rt::Const<(
    rt::VTable<WriteBarrierTestDijkstraWriteBarrierRangeBailoutIfMarkedTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: WriteBarrierTestDijkstraWriteBarrierRangeBailoutIfMarkedTestVtable {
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
pub struct WriteBarrierTestSteeleWriteBarrierTriggersWhenMarkingIsOnTest {
    pub base: WriteBarrierTest,
}

rt::derives!(WriteBarrierTestSteeleWriteBarrierTriggersWhenMarkingIsOnTest, base: WriteBarrierTest);

impl WriteBarrierTestSteeleWriteBarrierTriggersWhenMarkingIsOnTest {
    pub unsafe fn test_body(&self) {
        let mut object1 = make_garbage_collected::<GCed>(self.get_allocation_handle());
        let object2 = make_garbage_collected_4::<GCed, _, _>(self.get_allocation_handle(), object1.p());
        rt::object!(scope = ExpectWriteBarrierFires::construct(self.marker(), initializer_list::of(&[object1.cast()])));
        expect_true!(
            HeapObjectHeader::from_object_mut(object1.cast()).try_mark_atomic(),
            c"../../test/unittests/heap/cppgc/write-barrier-unittest.cc",
            c"HeapObjectHeader::FromObject(object1).TryMarkAtomic()",
            470
        );
        let mut params = WriteBarrierParams::new();
        expect_eq!(
            Ptr::to(&mut WriteBarrierType::Marking),
            Ptr::to(&mut HeapConsistency::get_write_barrier_type_void_void(
                object2.next_ref().cast(),
                object2.next_ref().get().cast(),
                params.p()
            )),
            WriteBarrierType,
            WriteBarrierType,
            c"WriteBarrierType::kMarking",
            c"HeapConsistency::GetWriteBarrierType( &object2->next_ref(), object2->next_ref().Get(), params)",
            c"../../test/unittests/heap/cppgc/write-barrier-unittest.cc",
            474
        );
        HeapConsistency::steele_write_barrier(params.p(), object2.next_ref().get().cast());
    }
}

pub static WRITE_BARRIER_TEST_STEELE_WRITE_BARRIER_TRIGGERS_WHEN_MARKING_IS_ON_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_write_barrier_test_steele_write_barrier_triggers_when_marking_is_on_test_test_info() {
    *WRITE_BARRIER_TEST_STEELE_WRITE_BARRIER_TRIGGERS_WHEN_MARKING_IS_ON_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"WriteBarrierTest".p(), rt::zeroed!(allocator<i8>))).0), c"SteeleWriteBarrierTriggersWhenMarkingIsOn".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/heap/cppgc/write-barrier-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 465)).0), get_type_id_write_barrier_test(), SuiteApiResolver::<WriteBarrierTest>::get_set_up_case_or_suite_str(c"../../test/unittests/heap/cppgc/write-barrier-unittest.cc".p(), 465), SuiteApiResolver::<WriteBarrierTest>::get_tear_down_case_or_suite_str(c"../../test/unittests/heap/cppgc/write-barrier-unittest.cc".p(), 465), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrWriteBarrierTestSteeleWriteBarrierTriggersWhenMarkingIsOnTest>(TestFactoryImpl::<WriteBarrierTestSteeleWriteBarrierTriggersWhenMarkingIsOnTest>::new_write_barrier_test_steele_write_barrier_triggers_when_marking_is_on_test())).0).release().cast())
    };
}

impl WriteBarrierTestSteeleWriteBarrierTriggersWhenMarkingIsOnTest {
    #[inline]
    pub unsafe fn construct(&self) {
        WriteBarrierTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(WRITE_BARRIER_TEST_STEELE_WRITE_BARRIER_TRIGGERS_WHEN_MARKING_IS_ON_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { WriteBarrierTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WriteBarrierTestSteeleWriteBarrierTriggersWhenMarkingIsOnTestVtable {
    pub destroy: unsafe fn(*mut WriteBarrierTestSteeleWriteBarrierTriggersWhenMarkingIsOnTest),
    pub delete: unsafe fn(*mut WriteBarrierTestSteeleWriteBarrierTriggersWhenMarkingIsOnTest),
    pub set_up: unsafe fn(*mut WriteBarrierTestSteeleWriteBarrierTriggersWhenMarkingIsOnTest),
    pub tear_down: unsafe fn(*mut WriteBarrierTestSteeleWriteBarrierTriggersWhenMarkingIsOnTest),
    pub test_body: unsafe fn(*mut WriteBarrierTestSteeleWriteBarrierTriggersWhenMarkingIsOnTest),
    pub setup: unsafe fn(
        *mut WriteBarrierTestSteeleWriteBarrierTriggersWhenMarkingIsOnTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static WRITE_BARRIER_TEST_STEELE_WRITE_BARRIER_TRIGGERS_WHEN_MARKING_IS_ON_TEST_VTABLE: rt::Const<(
    rt::VTable<WriteBarrierTestSteeleWriteBarrierTriggersWhenMarkingIsOnTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: WriteBarrierTestSteeleWriteBarrierTriggersWhenMarkingIsOnTestVtable {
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
pub struct WriteBarrierTestSteeleWriteBarrierTriggersEvenIfNotMarkedTest {
    pub base: WriteBarrierTest,
}

rt::derives!(WriteBarrierTestSteeleWriteBarrierTriggersEvenIfNotMarkedTest, base: WriteBarrierTest);

impl WriteBarrierTestSteeleWriteBarrierTriggersEvenIfNotMarkedTest {
    pub unsafe fn test_body(&self) {
        let mut object1 = make_garbage_collected::<GCed>(self.get_allocation_handle());
        let object2 = make_garbage_collected_4::<GCed, _, _>(self.get_allocation_handle(), object1.p());
        rt::object!(scope = ExpectWriteBarrierFires::construct(self.marker(), initializer_list::of(&[object1.cast()])));
        let mut params = WriteBarrierParams::new();
        expect_eq!(
            Ptr::to(&mut WriteBarrierType::Marking),
            Ptr::to(&mut HeapConsistency::get_write_barrier_type_void_void(
                object2.next_ref().cast(),
                object2.next_ref().get().cast(),
                params.p()
            )),
            WriteBarrierType,
            WriteBarrierType,
            c"WriteBarrierType::kMarking",
            c"HeapConsistency::GetWriteBarrierType( &object2->next_ref(), object2->next_ref().Get(), params)",
            c"../../test/unittests/heap/cppgc/write-barrier-unittest.cc",
            487
        );
        HeapConsistency::steele_write_barrier(params.p(), object2.next_ref().get().cast());
    }
}

pub static WRITE_BARRIER_TEST_STEELE_WRITE_BARRIER_TRIGGERS_EVEN_IF_NOT_MARKED_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_write_barrier_test_steele_write_barrier_triggers_even_if_not_marked_test_test_info() {
    *WRITE_BARRIER_TEST_STEELE_WRITE_BARRIER_TRIGGERS_EVEN_IF_NOT_MARKED_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"WriteBarrierTest".p(), rt::zeroed!(allocator<i8>))).0), c"SteeleWriteBarrierTriggersEvenIfNotMarked".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/heap/cppgc/write-barrier-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 479)).0), get_type_id_write_barrier_test(), SuiteApiResolver::<WriteBarrierTest>::get_set_up_case_or_suite_str(c"../../test/unittests/heap/cppgc/write-barrier-unittest.cc".p(), 479), SuiteApiResolver::<WriteBarrierTest>::get_tear_down_case_or_suite_str(c"../../test/unittests/heap/cppgc/write-barrier-unittest.cc".p(), 479), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrWriteBarrierTestSteeleWriteBarrierTriggersEvenIfNotMarkedTest>(TestFactoryImpl::<WriteBarrierTestSteeleWriteBarrierTriggersEvenIfNotMarkedTest>::new_write_barrier_test_steele_write_barrier_triggers_even_if_not_marked_test())).0).release().cast())
    };
}

impl WriteBarrierTestSteeleWriteBarrierTriggersEvenIfNotMarkedTest {
    #[inline]
    pub unsafe fn construct(&self) {
        WriteBarrierTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(WRITE_BARRIER_TEST_STEELE_WRITE_BARRIER_TRIGGERS_EVEN_IF_NOT_MARKED_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { WriteBarrierTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WriteBarrierTestSteeleWriteBarrierTriggersEvenIfNotMarkedTestVtable {
    pub destroy: unsafe fn(*mut WriteBarrierTestSteeleWriteBarrierTriggersEvenIfNotMarkedTest),
    pub delete: unsafe fn(*mut WriteBarrierTestSteeleWriteBarrierTriggersEvenIfNotMarkedTest),
    pub set_up: unsafe fn(*mut WriteBarrierTestSteeleWriteBarrierTriggersEvenIfNotMarkedTest),
    pub tear_down: unsafe fn(*mut WriteBarrierTestSteeleWriteBarrierTriggersEvenIfNotMarkedTest),
    pub test_body: unsafe fn(*mut WriteBarrierTestSteeleWriteBarrierTriggersEvenIfNotMarkedTest),
    pub setup: unsafe fn(
        *mut WriteBarrierTestSteeleWriteBarrierTriggersEvenIfNotMarkedTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static WRITE_BARRIER_TEST_STEELE_WRITE_BARRIER_TRIGGERS_EVEN_IF_NOT_MARKED_TEST_VTABLE: rt::Const<(
    rt::VTable<WriteBarrierTestSteeleWriteBarrierTriggersEvenIfNotMarkedTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: WriteBarrierTestSteeleWriteBarrierTriggersEvenIfNotMarkedTestVtable {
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
