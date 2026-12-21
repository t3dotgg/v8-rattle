// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/heap/cppgc/weak-container-unittest.cc

use std::ptr;
use crate::include::cppgc::allocation::{New, make_garbage_collected};
use crate::include::cppgc::common::EmbedderStackState;
use crate::include::cppgc::heap::{HeapMarkingType, HeapSweepingType};
use crate::include::cppgc::liveness_broker::LivenessBroker;
use crate::include::cppgc::trace_trait::{TraceDescriptor, TraceTraitBase};
use crate::include::cppgc::visitor::{GetWeakTraceDescriptor, Visitor};
use crate::lib::atomic::{MEMORY_ORDER_RELAXED, __atomic_base};
use crate::lib::memory::{
    UniquePtrWeakContainerTestConservativeGCTracesWeakContainerOnceTest,
    UniquePtrWeakContainerTestConservativeGCTracesWeakContainerTest,
    UniquePtrWeakContainerTestNonTraceableGCedNotTracedConservativelyTest,
    UniquePtrWeakContainerTestNonTraceableGCedNotTracedTest,
    UniquePtrWeakContainerTestPreciseGCTracesWeakContainerWhenTracedTest,
    UniquePtrWeakContainerTestTraceableGCedTracedTest, UniquePtrWeakContainerTestWeakContainerWeakCallbackCalledTest,
    allocator, default_delete, make_unique, shared_ptr, unique_ptr,
};
use crate::lib::string::string;
use crate::src::base::logging::check_eq;
use crate::src::base::macros::round_up;
use crate::src::copies::lib::memory::make_unique_marker;
use crate::src::heap::cppgc_internal::heap::Heap;
use crate::src::heap::cppgc_internal::heap_config::{CollectionType, IsForcedGC, MarkingConfig};
use crate::src::heap::cppgc_internal::heap_object_header::HeapObjectHeader;
use crate::src::heap::cppgc_internal::marker::Marker;
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::get_type_id_weak_container_test;
use crate::test_::unittests::heap::cppgc::test_platform::TestPlatform;
use crate::test_::unittests::heap::cppgc::tests::TestWithHeap;
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    AssertHelper, EqHelper, Test, TestInfo, TestSetupShouldBeSpelledSetUp, expect_eq, expect_eq_2, expect_ne_5,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::AssertionResult;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_test_part::TestPartResultType;
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, SuiteApiResolver, TestFactoryImpl,
};
use crate::third_party::googletest::src::googletest::src::gtest::make_and_register_test_info;
use rt::{Place as _, Ptr, Text as _};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WeakContainerTest {
    pub base: TestWithHeap,
    pub marked_bytes: usize,
}

rt::derives!(WeakContainerTest, base: TestWithHeap);

impl WeakContainerTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithHeap::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(WEAK_CONTAINER_TEST_VTABLE));
        self.m().marked_bytes = 0;
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithHeap::destroy(self); }

    #[inline]
    pub unsafe fn start_marking(&self) {
        check_eq!(
            0,
            Heap::from_mut(self.get_heap()).as_base_mut().stats_collector().marked_bytes(),
            c"0u == Heap::From(GetHeap())->AsBase().stats_collector()->marked_bytes()"
        );
        let config = MarkingConfig {
            collection_type: CollectionType::Major,
            stack_state: EmbedderStackState::NoHeapPointers,
            marking_type: HeapMarkingType::Incremental,
            is_forced_gc: IsForcedGC::NotForced,
        };
        {
            let p = Heap::from_mut(self.get_heap()).as_base_mut();
            rt::scoped!(shared_ptr<TestPlatform>, t = self.get_platform_handle());
            rt::scoped!(unique_ptr<Marker, default_delete<Marker>>, t_2 = make_unique_marker(p, t.get().cast(), config));
            self.get_marker_ref().assign(t_2.p());
        }
        self.get_marker_ref().start_marking();
    }

    #[inline]
    pub unsafe fn finish_marking(&self, stack_state: EmbedderStackState) {
        self.get_marker_ref().finish_marking(stack_state);
        self.m().marked_bytes = Heap::from_mut(self.get_heap()).as_base_mut().stats_collector().marked_bytes();
        self.get_marker_ref().reset::<(), (), (), ()>(Ptr::null());
        Heap::from_mut(self.get_heap()).stats_collector().notify_sweeping_completed(HeapSweepingType::Atomic);
    }

    #[inline]
    pub unsafe fn get_marked_bytes(&self) -> usize { self.marked_bytes }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WeakContainerTestVtable {
    pub destroy: unsafe fn(*mut WeakContainerTest),
    pub delete: unsafe fn(*mut WeakContainerTest),
    pub set_up: unsafe fn(*mut WeakContainerTest),
    pub tear_down: unsafe fn(*mut WeakContainerTest),
    pub test_body: unsafe fn(*mut WeakContainerTest),
    pub setup: unsafe fn(*mut WeakContainerTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static WEAK_CONTAINER_TEST_VTABLE: rt::Const<(rt::VTable<WeakContainerTestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: WeakContainerTestVtable {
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

#[inline]
pub unsafe fn size_of_<T: Copy>() -> usize { round_up::<8>(size_of::<T>() + size_of::<HeapObjectHeader>()) }

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TraceableGCed {
    pub n_trace_calls: usize,
}

impl TraceableGCed {
    #[inline]
    pub unsafe fn new() -> Self { Self { n_trace_calls: 0 } }
}

rt::forward!(TraceableGCed as New: new() -> Self = Self::new);

impl TraceableGCed {
    #[inline]
    pub unsafe fn trace(&self, p1: Ptr<Visitor>) {
        self.n_trace_calls.p().cast::<__atomic_base<usize>>().fetch_add(1, MEMORY_ORDER_RELAXED);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NonTraceableGCed {
    pub n_trace_calls: usize,
}

impl NonTraceableGCed {
    #[inline]
    pub unsafe fn new() -> Self { Self { n_trace_calls: 0 } }
}

rt::forward!(NonTraceableGCed as New: new() -> Self = Self::new);

impl NonTraceableGCed {
    #[inline]
    pub unsafe fn trace(&self, p1: Ptr<Visitor>) { self.m().n_trace_calls = self.n_trace_calls.wrapping_add(1); }
}

pub unsafe fn empty_weak_callback_plain(p0: *const LivenessBroker, p1: *const rt::c_void) {
    empty_weak_callback(*p0, Ptr::new(p1))
}

pub unsafe fn empty_weak_callback(p1: LivenessBroker, p2: Ptr<rt::c_void>) {}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TraceTraitTraceableGCed {
    pub _empty: u8,
}

impl TraceTraitTraceableGCed {
    #[inline]
    pub unsafe fn get_weak_trace_descriptor(self_: Ptr<rt::c_void>) -> TraceDescriptor {
        TraceDescriptor {
            base_object_payload: self_,
            callback: Some(TraceTraitBase::<TraceableGCed>::trace_plain_traceable_g_ced),
        }
    }
}

rt::forward!(TraceTraitTraceableGCed as GetWeakTraceDescriptor: get_weak_trace_descriptor(self_: Ptr<rt::c_void>) -> TraceDescriptor = Self::get_weak_trace_descriptor);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TraceTraitNonTraceableGCed {
    pub _empty: u8,
}

impl TraceTraitNonTraceableGCed {
    #[inline]
    pub unsafe fn get_weak_trace_descriptor(self_: Ptr<rt::c_void>) -> TraceDescriptor {
        TraceDescriptor { base_object_payload: self_, callback: None }
    }
}

rt::forward!(TraceTraitNonTraceableGCed as GetWeakTraceDescriptor: get_weak_trace_descriptor(self_: Ptr<rt::c_void>) -> TraceDescriptor = Self::get_weak_trace_descriptor);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WeakContainerTestTraceableGCedTracedTest {
    pub base: WeakContainerTest,
}

rt::derives!(WeakContainerTestTraceableGCedTracedTest, base: WeakContainerTest);

impl WeakContainerTestTraceableGCedTracedTest {
    pub unsafe fn test_body(&self) {
        let obj = make_garbage_collected::<TraceableGCed>(self.get_allocation_handle());
        obj.m().n_trace_calls = 0;
        self.start_marking();
        self.get_marker_ref()
            .visitor()
            .trace_weak_container::<_, TraceTraitBase<TraceableGCed>, TraceTraitTraceableGCed>(
                obj,
                Some(empty_weak_callback_plain),
                Ptr::null(),
            );
        self.finish_marking(EmbedderStackState::NoHeapPointers);
        expect_ne_5!(
            Ptr::to(&mut 0),
            obj.n_trace_calls.p(),
            c"obj->n_trace_calls",
            c"../../test/unittests/heap/cppgc/weak-container-unittest.cc",
            97
        );
        expect_eq_2!(
            Ptr::to(&mut size_of_::<TraceableGCed>()),
            Ptr::to(&mut self.get_marked_bytes()),
            usize,
            usize,
            c"SizeOf<TraceableGCed>()",
            c"GetMarkedBytes()",
            c"../../test/unittests/heap/cppgc/weak-container-unittest.cc",
            98
        );
    }
}

pub static TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_test_info() {
    *TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"WeakContainerTest".p(), rt::zeroed!(allocator<i8>))).0), c"TraceableGCedTraced".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/heap/cppgc/weak-container-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 90)).0), get_type_id_weak_container_test(), SuiteApiResolver::<WeakContainerTest>::get_set_up_case_or_suite_str(c"../../test/unittests/heap/cppgc/weak-container-unittest.cc".p(), 90), SuiteApiResolver::<WeakContainerTest>::get_tear_down_case_or_suite_str(c"../../test/unittests/heap/cppgc/weak-container-unittest.cc".p(), 90), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrWeakContainerTestTraceableGCedTracedTest>(TestFactoryImpl::<WeakContainerTestTraceableGCedTracedTest>::new_weak_container_test_traceable_g_ced_traced_test())).0).release().cast())
    };
}

impl WeakContainerTestTraceableGCedTracedTest {
    #[inline]
    pub unsafe fn construct(&self) {
        WeakContainerTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(WEAK_CONTAINER_TEST_TRACEABLE_G_CED_TRACED_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { WeakContainerTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WeakContainerTestTraceableGCedTracedTestVtable {
    pub destroy: unsafe fn(*mut WeakContainerTestTraceableGCedTracedTest),
    pub delete: unsafe fn(*mut WeakContainerTestTraceableGCedTracedTest),
    pub set_up: unsafe fn(*mut WeakContainerTestTraceableGCedTracedTest),
    pub tear_down: unsafe fn(*mut WeakContainerTestTraceableGCedTracedTest),
    pub test_body: unsafe fn(*mut WeakContainerTestTraceableGCedTracedTest),
    pub setup: unsafe fn(*mut WeakContainerTestTraceableGCedTracedTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static WEAK_CONTAINER_TEST_TRACEABLE_G_CED_TRACED_TEST_VTABLE: rt::Const<(
    rt::VTable<WeakContainerTestTraceableGCedTracedTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: WeakContainerTestTraceableGCedTracedTestVtable {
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
pub struct WeakContainerTestNonTraceableGCedNotTracedTest {
    pub base: WeakContainerTest,
}

rt::derives!(WeakContainerTestNonTraceableGCedNotTracedTest, base: WeakContainerTest);

impl WeakContainerTestNonTraceableGCedNotTracedTest {
    pub unsafe fn test_body(&self) {
        let obj = make_garbage_collected::<NonTraceableGCed>(self.get_allocation_handle());
        obj.m().n_trace_calls = 0;
        self.start_marking();
        self.get_marker_ref()
            .visitor()
            .trace_weak_container::<_, TraceTraitBase<NonTraceableGCed>, TraceTraitNonTraceableGCed>(
                obj,
                Some(empty_weak_callback_plain),
                Ptr::null(),
            );
        self.finish_marking(EmbedderStackState::NoHeapPointers);
        expect_eq!(
            Ptr::to(&mut 0),
            obj.n_trace_calls.p(),
            u32,
            usize,
            c"0u",
            c"obj->n_trace_calls",
            c"../../test/unittests/heap/cppgc/weak-container-unittest.cc",
            108
        );
        expect_eq_2!(
            Ptr::to(&mut size_of_::<NonTraceableGCed>()),
            Ptr::to(&mut self.get_marked_bytes()),
            usize,
            usize,
            c"SizeOf<NonTraceableGCed>()",
            c"GetMarkedBytes()",
            c"../../test/unittests/heap/cppgc/weak-container-unittest.cc",
            109
        );
    }
}

pub static WEAK_CONTAINER_TEST_NON_TRACEABLE_G_CED_NOT_TRACED_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_weak_container_test_non_traceable_g_ced_not_traced_test_test_info() {
    *WEAK_CONTAINER_TEST_NON_TRACEABLE_G_CED_NOT_TRACED_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"WeakContainerTest".p(), rt::zeroed!(allocator<i8>))).0), c"NonTraceableGCedNotTraced".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/heap/cppgc/weak-container-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 101)).0), get_type_id_weak_container_test(), SuiteApiResolver::<WeakContainerTest>::get_set_up_case_or_suite_str(c"../../test/unittests/heap/cppgc/weak-container-unittest.cc".p(), 101), SuiteApiResolver::<WeakContainerTest>::get_tear_down_case_or_suite_str(c"../../test/unittests/heap/cppgc/weak-container-unittest.cc".p(), 101), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrWeakContainerTestNonTraceableGCedNotTracedTest>(TestFactoryImpl::<WeakContainerTestNonTraceableGCedNotTracedTest>::new_weak_container_test_non_traceable_g_ced_not_traced_test())).0).release().cast())
    };
}

impl WeakContainerTestNonTraceableGCedNotTracedTest {
    #[inline]
    pub unsafe fn construct(&self) {
        WeakContainerTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(WEAK_CONTAINER_TEST_NON_TRACEABLE_G_CED_NOT_TRACED_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { WeakContainerTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WeakContainerTestNonTraceableGCedNotTracedTestVtable {
    pub destroy: unsafe fn(*mut WeakContainerTestNonTraceableGCedNotTracedTest),
    pub delete: unsafe fn(*mut WeakContainerTestNonTraceableGCedNotTracedTest),
    pub set_up: unsafe fn(*mut WeakContainerTestNonTraceableGCedNotTracedTest),
    pub tear_down: unsafe fn(*mut WeakContainerTestNonTraceableGCedNotTracedTest),
    pub test_body: unsafe fn(*mut WeakContainerTestNonTraceableGCedNotTracedTest),
    pub setup: unsafe fn(*mut WeakContainerTestNonTraceableGCedNotTracedTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static WEAK_CONTAINER_TEST_NON_TRACEABLE_G_CED_NOT_TRACED_TEST_VTABLE: rt::Const<(
    rt::VTable<WeakContainerTestNonTraceableGCedNotTracedTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: WeakContainerTestNonTraceableGCedNotTracedTestVtable {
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
pub struct WeakContainerTestNonTraceableGCedNotTracedConservativelyTest {
    pub base: WeakContainerTest,
}

rt::derives!(WeakContainerTestNonTraceableGCedNotTracedConservativelyTest, base: WeakContainerTest);

impl WeakContainerTestNonTraceableGCedNotTracedConservativelyTest {
    pub unsafe fn test_body(&self) {
        let obj = make_garbage_collected::<NonTraceableGCed>(self.get_allocation_handle());
        obj.m().n_trace_calls = 0;
        self.start_marking();
        self.get_marker_ref()
            .visitor()
            .trace_weak_container::<_, TraceTraitBase<NonTraceableGCed>, TraceTraitNonTraceableGCed>(
                obj,
                Some(empty_weak_callback_plain),
                Ptr::null(),
            );
        self.finish_marking(EmbedderStackState::MayContainHeapPointers);
        expect_ne_5!(
            Ptr::to(&mut 0),
            obj.n_trace_calls.p(),
            c"obj->n_trace_calls",
            c"../../test/unittests/heap/cppgc/weak-container-unittest.cc",
            119
        );
        expect_eq_2!(
            Ptr::to(&mut size_of_::<NonTraceableGCed>()),
            Ptr::to(&mut self.get_marked_bytes()),
            usize,
            usize,
            c"SizeOf<NonTraceableGCed>()",
            c"GetMarkedBytes()",
            c"../../test/unittests/heap/cppgc/weak-container-unittest.cc",
            120
        );
    }
}

pub static WEAK_CONTAINER_TEST_NON_TRACEABLE_G_CED_NOT_TRACED_CONSERVATIVELY_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_weak_container_test_non_traceable_g_ced_not_traced_conservatively_test_test_info() {
    *WEAK_CONTAINER_TEST_NON_TRACEABLE_G_CED_NOT_TRACED_CONSERVATIVELY_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"WeakContainerTest".p(), rt::zeroed!(allocator<i8>))).0), c"NonTraceableGCedNotTracedConservatively".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/heap/cppgc/weak-container-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 112)).0), get_type_id_weak_container_test(), SuiteApiResolver::<WeakContainerTest>::get_set_up_case_or_suite_str(c"../../test/unittests/heap/cppgc/weak-container-unittest.cc".p(), 112), SuiteApiResolver::<WeakContainerTest>::get_tear_down_case_or_suite_str(c"../../test/unittests/heap/cppgc/weak-container-unittest.cc".p(), 112), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrWeakContainerTestNonTraceableGCedNotTracedConservativelyTest>(TestFactoryImpl::<WeakContainerTestNonTraceableGCedNotTracedConservativelyTest>::new_weak_container_test_non_traceable_g_ced_not_traced_conservatively_test())).0).release().cast())
    };
}

impl WeakContainerTestNonTraceableGCedNotTracedConservativelyTest {
    #[inline]
    pub unsafe fn construct(&self) {
        WeakContainerTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(WEAK_CONTAINER_TEST_NON_TRACEABLE_G_CED_NOT_TRACED_CONSERVATIVELY_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { WeakContainerTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WeakContainerTestNonTraceableGCedNotTracedConservativelyTestVtable {
    pub destroy: unsafe fn(*mut WeakContainerTestNonTraceableGCedNotTracedConservativelyTest),
    pub delete: unsafe fn(*mut WeakContainerTestNonTraceableGCedNotTracedConservativelyTest),
    pub set_up: unsafe fn(*mut WeakContainerTestNonTraceableGCedNotTracedConservativelyTest),
    pub tear_down: unsafe fn(*mut WeakContainerTestNonTraceableGCedNotTracedConservativelyTest),
    pub test_body: unsafe fn(*mut WeakContainerTestNonTraceableGCedNotTracedConservativelyTest),
    pub setup: unsafe fn(
        *mut WeakContainerTestNonTraceableGCedNotTracedConservativelyTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static WEAK_CONTAINER_TEST_NON_TRACEABLE_G_CED_NOT_TRACED_CONSERVATIVELY_TEST_VTABLE: rt::Const<(
    rt::VTable<WeakContainerTestNonTraceableGCedNotTracedConservativelyTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: WeakContainerTestNonTraceableGCedNotTracedConservativelyTestVtable {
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
pub struct WeakContainerTestPreciseGCTracesWeakContainerWhenTracedTest {
    pub base: WeakContainerTest,
}

rt::derives!(WeakContainerTestPreciseGCTracesWeakContainerWhenTracedTest, base: WeakContainerTest);

impl WeakContainerTestPreciseGCTracesWeakContainerWhenTracedTest {
    pub unsafe fn test_body(&self) {
        let obj = make_garbage_collected::<TraceableGCed>(self.get_allocation_handle());
        obj.m().n_trace_calls = 0;
        self.start_marking();
        self.get_marker_ref()
            .visitor()
            .trace_weak_container::<_, TraceTraitBase<TraceableGCed>, TraceTraitTraceableGCed>(
                obj,
                Some(empty_weak_callback_plain),
                Ptr::null(),
            );
        self.finish_marking(EmbedderStackState::NoHeapPointers);
        expect_eq!(
            Ptr::to(&mut 1),
            obj.n_trace_calls.p(),
            u32,
            usize,
            c"1u",
            c"obj->n_trace_calls",
            c"../../test/unittests/heap/cppgc/weak-container-unittest.cc",
            130
        );
        expect_eq_2!(
            Ptr::to(&mut size_of_::<TraceableGCed>()),
            Ptr::to(&mut self.get_marked_bytes()),
            usize,
            usize,
            c"SizeOf<TraceableGCed>()",
            c"GetMarkedBytes()",
            c"../../test/unittests/heap/cppgc/weak-container-unittest.cc",
            131
        );
    }
}

pub static WEAK_CONTAINER_TEST_PRECISE_GC_TRACES_WEAK_CONTAINER_WHEN_TRACED_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_weak_container_test_precise_gc_traces_weak_container_when_traced_test_test_info() {
    *WEAK_CONTAINER_TEST_PRECISE_GC_TRACES_WEAK_CONTAINER_WHEN_TRACED_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"WeakContainerTest".p(), rt::zeroed!(allocator<i8>))).0), c"PreciseGCTracesWeakContainerWhenTraced".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/heap/cppgc/weak-container-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 123)).0), get_type_id_weak_container_test(), SuiteApiResolver::<WeakContainerTest>::get_set_up_case_or_suite_str(c"../../test/unittests/heap/cppgc/weak-container-unittest.cc".p(), 123), SuiteApiResolver::<WeakContainerTest>::get_tear_down_case_or_suite_str(c"../../test/unittests/heap/cppgc/weak-container-unittest.cc".p(), 123), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrWeakContainerTestPreciseGCTracesWeakContainerWhenTracedTest>(TestFactoryImpl::<WeakContainerTestPreciseGCTracesWeakContainerWhenTracedTest>::new_weak_container_test_precise_gc_traces_weak_container_when_traced_test())).0).release().cast())
    };
}

impl WeakContainerTestPreciseGCTracesWeakContainerWhenTracedTest {
    #[inline]
    pub unsafe fn construct(&self) {
        WeakContainerTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(WEAK_CONTAINER_TEST_PRECISE_GC_TRACES_WEAK_CONTAINER_WHEN_TRACED_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { WeakContainerTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WeakContainerTestPreciseGCTracesWeakContainerWhenTracedTestVtable {
    pub destroy: unsafe fn(*mut WeakContainerTestPreciseGCTracesWeakContainerWhenTracedTest),
    pub delete: unsafe fn(*mut WeakContainerTestPreciseGCTracesWeakContainerWhenTracedTest),
    pub set_up: unsafe fn(*mut WeakContainerTestPreciseGCTracesWeakContainerWhenTracedTest),
    pub tear_down: unsafe fn(*mut WeakContainerTestPreciseGCTracesWeakContainerWhenTracedTest),
    pub test_body: unsafe fn(*mut WeakContainerTestPreciseGCTracesWeakContainerWhenTracedTest),
    pub setup: unsafe fn(
        *mut WeakContainerTestPreciseGCTracesWeakContainerWhenTracedTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static WEAK_CONTAINER_TEST_PRECISE_GC_TRACES_WEAK_CONTAINER_WHEN_TRACED_TEST_VTABLE: rt::Const<(
    rt::VTable<WeakContainerTestPreciseGCTracesWeakContainerWhenTracedTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: WeakContainerTestPreciseGCTracesWeakContainerWhenTracedTestVtable {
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
pub struct WeakContainerTestConservativeGCTracesWeakContainerTest {
    pub base: WeakContainerTest,
}

rt::derives!(WeakContainerTestConservativeGCTracesWeakContainerTest, base: WeakContainerTest);

impl WeakContainerTestConservativeGCTracesWeakContainerTest {
    pub unsafe fn test_body(&self) {
        let obj = make_garbage_collected::<TraceableGCed>(self.get_allocation_handle());
        obj.m().n_trace_calls = 0;
        self.start_marking();
        self.get_marker_ref()
            .visitor()
            .trace_weak_container::<_, TraceTraitBase<TraceableGCed>, TraceTraitTraceableGCed>(
                obj,
                Some(empty_weak_callback_plain),
                Ptr::null(),
            );
        self.finish_marking(EmbedderStackState::MayContainHeapPointers);
        expect_eq!(
            Ptr::to(&mut 2),
            obj.n_trace_calls.p(),
            u32,
            usize,
            c"2u",
            c"obj->n_trace_calls",
            c"../../test/unittests/heap/cppgc/weak-container-unittest.cc",
            141
        );
        expect_eq_2!(
            Ptr::to(&mut size_of_::<TraceableGCed>()),
            Ptr::to(&mut self.get_marked_bytes()),
            usize,
            usize,
            c"SizeOf<TraceableGCed>()",
            c"GetMarkedBytes()",
            c"../../test/unittests/heap/cppgc/weak-container-unittest.cc",
            142
        );
    }
}

pub static WEAK_CONTAINER_TEST_CONSERVATIVE_GC_TRACES_WEAK_CONTAINER_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_weak_container_test_conservative_gc_traces_weak_container_test_test_info() {
    *WEAK_CONTAINER_TEST_CONSERVATIVE_GC_TRACES_WEAK_CONTAINER_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"WeakContainerTest".p(), rt::zeroed!(allocator<i8>))).0), c"ConservativeGCTracesWeakContainer".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/heap/cppgc/weak-container-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 134)).0), get_type_id_weak_container_test(), SuiteApiResolver::<WeakContainerTest>::get_set_up_case_or_suite_str(c"../../test/unittests/heap/cppgc/weak-container-unittest.cc".p(), 134), SuiteApiResolver::<WeakContainerTest>::get_tear_down_case_or_suite_str(c"../../test/unittests/heap/cppgc/weak-container-unittest.cc".p(), 134), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrWeakContainerTestConservativeGCTracesWeakContainerTest>(TestFactoryImpl::<WeakContainerTestConservativeGCTracesWeakContainerTest>::new_weak_container_test_conservative_gc_traces_weak_container_test())).0).release().cast())
    };
}

impl WeakContainerTestConservativeGCTracesWeakContainerTest {
    #[inline]
    pub unsafe fn construct(&self) {
        WeakContainerTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(WEAK_CONTAINER_TEST_CONSERVATIVE_GC_TRACES_WEAK_CONTAINER_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { WeakContainerTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WeakContainerTestConservativeGCTracesWeakContainerTestVtable {
    pub destroy: unsafe fn(*mut WeakContainerTestConservativeGCTracesWeakContainerTest),
    pub delete: unsafe fn(*mut WeakContainerTestConservativeGCTracesWeakContainerTest),
    pub set_up: unsafe fn(*mut WeakContainerTestConservativeGCTracesWeakContainerTest),
    pub tear_down: unsafe fn(*mut WeakContainerTestConservativeGCTracesWeakContainerTest),
    pub test_body: unsafe fn(*mut WeakContainerTestConservativeGCTracesWeakContainerTest),
    pub setup:
        unsafe fn(*mut WeakContainerTestConservativeGCTracesWeakContainerTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static WEAK_CONTAINER_TEST_CONSERVATIVE_GC_TRACES_WEAK_CONTAINER_TEST_VTABLE: rt::Const<(
    rt::VTable<WeakContainerTestConservativeGCTracesWeakContainerTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: WeakContainerTestConservativeGCTracesWeakContainerTestVtable {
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
pub struct WeakContainerTestConservativeGCTracesWeakContainerOnceTest {
    pub base: WeakContainerTest,
}

rt::derives!(WeakContainerTestConservativeGCTracesWeakContainerOnceTest, base: WeakContainerTest);

impl WeakContainerTestConservativeGCTracesWeakContainerOnceTest {
    pub unsafe fn test_body(&self) {
        let obj = make_garbage_collected::<NonTraceableGCed>(self.get_allocation_handle());
        obj.m().n_trace_calls = 0;
        self.start_marking();
        self.get_marker_ref()
            .visitor()
            .trace_weak_container::<_, TraceTraitBase<NonTraceableGCed>, TraceTraitNonTraceableGCed>(
                obj,
                Some(empty_weak_callback_plain),
                Ptr::null(),
            );
        self.finish_marking(EmbedderStackState::MayContainHeapPointers);
        expect_eq!(
            Ptr::to(&mut 1),
            obj.n_trace_calls.p(),
            u32,
            usize,
            c"1u",
            c"obj->n_trace_calls",
            c"../../test/unittests/heap/cppgc/weak-container-unittest.cc",
            156
        );
        expect_eq_2!(
            Ptr::to(&mut size_of_::<NonTraceableGCed>()),
            Ptr::to(&mut self.get_marked_bytes()),
            usize,
            usize,
            c"SizeOf<NonTraceableGCed>()",
            c"GetMarkedBytes()",
            c"../../test/unittests/heap/cppgc/weak-container-unittest.cc",
            157
        );
    }
}

pub static WEAK_CONTAINER_TEST_CONSERVATIVE_GC_TRACES_WEAK_CONTAINER_ONCE_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_weak_container_test_conservative_gc_traces_weak_container_once_test_test_info() {
    *WEAK_CONTAINER_TEST_CONSERVATIVE_GC_TRACES_WEAK_CONTAINER_ONCE_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"WeakContainerTest".p(), rt::zeroed!(allocator<i8>))).0), c"ConservativeGCTracesWeakContainerOnce".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/heap/cppgc/weak-container-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 145)).0), get_type_id_weak_container_test(), SuiteApiResolver::<WeakContainerTest>::get_set_up_case_or_suite_str(c"../../test/unittests/heap/cppgc/weak-container-unittest.cc".p(), 145), SuiteApiResolver::<WeakContainerTest>::get_tear_down_case_or_suite_str(c"../../test/unittests/heap/cppgc/weak-container-unittest.cc".p(), 145), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrWeakContainerTestConservativeGCTracesWeakContainerOnceTest>(TestFactoryImpl::<WeakContainerTestConservativeGCTracesWeakContainerOnceTest>::new_weak_container_test_conservative_gc_traces_weak_container_once_test())).0).release().cast())
    };
}

impl WeakContainerTestConservativeGCTracesWeakContainerOnceTest {
    #[inline]
    pub unsafe fn construct(&self) {
        WeakContainerTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(WEAK_CONTAINER_TEST_CONSERVATIVE_GC_TRACES_WEAK_CONTAINER_ONCE_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { WeakContainerTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WeakContainerTestConservativeGCTracesWeakContainerOnceTestVtable {
    pub destroy: unsafe fn(*mut WeakContainerTestConservativeGCTracesWeakContainerOnceTest),
    pub delete: unsafe fn(*mut WeakContainerTestConservativeGCTracesWeakContainerOnceTest),
    pub set_up: unsafe fn(*mut WeakContainerTestConservativeGCTracesWeakContainerOnceTest),
    pub tear_down: unsafe fn(*mut WeakContainerTestConservativeGCTracesWeakContainerOnceTest),
    pub test_body: unsafe fn(*mut WeakContainerTestConservativeGCTracesWeakContainerOnceTest),
    pub setup: unsafe fn(
        *mut WeakContainerTestConservativeGCTracesWeakContainerOnceTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static WEAK_CONTAINER_TEST_CONSERVATIVE_GC_TRACES_WEAK_CONTAINER_ONCE_TEST_VTABLE: rt::Const<(
    rt::VTable<WeakContainerTestConservativeGCTracesWeakContainerOnceTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: WeakContainerTestConservativeGCTracesWeakContainerOnceTestVtable {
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
pub struct WeakCallback {
    pub _empty: u8,
}

impl WeakCallback {
    #[inline]
    pub unsafe fn callback(p1: LivenessBroker, data: Ptr<rt::c_void>) {
        *N_CALLBACK_CALLED.p().m() = (*N_CALLBACK_CALLED.p()).wrapping_add(1);
        *WEAK_CALLBACK_OBJ.p().m() = data;
    }

    pub unsafe fn callback_plain(p0: *const LivenessBroker, p1: *const rt::c_void) { Self::callback(*p0, Ptr::new(p1)) }
}

pub static N_CALLBACK_CALLED: rt::Global<usize> = rt::Global::new(0);

pub static WEAK_CALLBACK_OBJ: rt::Global<Ptr<rt::c_void>> = rt::Global::new(Ptr::null());

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WeakContainerTestWeakContainerWeakCallbackCalledTest {
    pub base: WeakContainerTest,
}

rt::derives!(WeakContainerTestWeakContainerWeakCallbackCalledTest, base: WeakContainerTest);

impl WeakContainerTestWeakContainerWeakCallbackCalledTest {
    pub unsafe fn test_body(&self) {
        let obj = make_garbage_collected::<TraceableGCed>(self.get_allocation_handle());
        *N_CALLBACK_CALLED.p().m() = 0;
        *WEAK_CALLBACK_OBJ.p().m() = Ptr::null();
        self.start_marking();
        self.get_marker_ref()
            .visitor()
            .trace_weak_container::<_, TraceTraitBase<TraceableGCed>, TraceTraitTraceableGCed>(
                obj,
                Some(WeakCallback::callback_plain),
                obj.cast(),
            );
        self.finish_marking(EmbedderStackState::MayContainHeapPointers);
        expect_ne_5!(
            Ptr::to(&mut 0),
            N_CALLBACK_CALLED.p(),
            c"WeakCallback::n_callback_called",
            c"../../test/unittests/heap/cppgc/weak-container-unittest.cc",
            184
        );
        expect_eq!(
            Ptr::to(&mut size_of_::<TraceableGCed>()),
            Ptr::to(&mut self.get_marked_bytes()),
            usize,
            usize,
            c"SizeOf<TraceableGCed>()",
            c"GetMarkedBytes()",
            c"../../test/unittests/heap/cppgc/weak-container-unittest.cc",
            185
        );
        rt::object!(AssertionResult, mut gtest_ar = EqHelper::compare_ptr_void::<TraceableGCed>(c"obj".p(), c"WeakCallback::obj".p(), obj.p(), WEAK_CALLBACK_OBJ.p()));
        if !gtest_ar.to_bool() {
            rt::object!(t = Message::construct());
            rt::object!(
                t_2 = AssertHelper::construct(
                    TestPartResultType::NonFatalFailure,
                    c"../../test/unittests/heap/cppgc/weak-container-unittest.cc".p(),
                    186,
                    gtest_ar.failure_message()
                )
            );
            t_2.assign(t);
        }
    }
}

pub static WEAK_CONTAINER_TEST_WEAK_CONTAINER_WEAK_CALLBACK_CALLED_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_weak_container_test_weak_container_weak_callback_called_test_test_info() {
    *WEAK_CONTAINER_TEST_WEAK_CONTAINER_WEAK_CALLBACK_CALLED_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"WeakContainerTest".p(), rt::zeroed!(allocator<i8>))).0), c"WeakContainerWeakCallbackCalled".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/heap/cppgc/weak-container-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 175)).0), get_type_id_weak_container_test(), SuiteApiResolver::<WeakContainerTest>::get_set_up_case_or_suite_str(c"../../test/unittests/heap/cppgc/weak-container-unittest.cc".p(), 175), SuiteApiResolver::<WeakContainerTest>::get_tear_down_case_or_suite_str(c"../../test/unittests/heap/cppgc/weak-container-unittest.cc".p(), 175), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrWeakContainerTestWeakContainerWeakCallbackCalledTest>(TestFactoryImpl::<WeakContainerTestWeakContainerWeakCallbackCalledTest>::new_weak_container_test_weak_container_weak_callback_called_test())).0).release().cast())
    };
}

impl WeakContainerTestWeakContainerWeakCallbackCalledTest {
    #[inline]
    pub unsafe fn construct(&self) {
        WeakContainerTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(WEAK_CONTAINER_TEST_WEAK_CONTAINER_WEAK_CALLBACK_CALLED_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { WeakContainerTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WeakContainerTestWeakContainerWeakCallbackCalledTestVtable {
    pub destroy: unsafe fn(*mut WeakContainerTestWeakContainerWeakCallbackCalledTest),
    pub delete: unsafe fn(*mut WeakContainerTestWeakContainerWeakCallbackCalledTest),
    pub set_up: unsafe fn(*mut WeakContainerTestWeakContainerWeakCallbackCalledTest),
    pub tear_down: unsafe fn(*mut WeakContainerTestWeakContainerWeakCallbackCalledTest),
    pub test_body: unsafe fn(*mut WeakContainerTestWeakContainerWeakCallbackCalledTest),
    pub setup:
        unsafe fn(*mut WeakContainerTestWeakContainerWeakCallbackCalledTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static WEAK_CONTAINER_TEST_WEAK_CONTAINER_WEAK_CALLBACK_CALLED_TEST_VTABLE: rt::Const<(
    rt::VTable<WeakContainerTestWeakContainerWeakCallbackCalledTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: WeakContainerTestWeakContainerWeakCallbackCalledTestVtable {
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
