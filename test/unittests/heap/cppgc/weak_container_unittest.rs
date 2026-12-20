// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/heap/cppgc/weak-container-unittest.cc

use crate::include::cppgc::allocation::{AllocationDispatcher, CanContainMixins, New, make_garbage_collected};
use crate::include::cppgc::common::EmbedderStackState;
use crate::include::cppgc::heap::{HeapMarkingType, HeapSweepingType};
use crate::include::cppgc::liveness_broker::LivenessBroker;
use crate::include::cppgc::platform::Platform;
use crate::include::cppgc::trace_trait::{TraceDescriptor, TraceTraitBase};
use crate::include::cppgc::visitor::{GetWeakTraceDescriptor, Visitor};
use crate::lib::atomic::{AtomicBaseTrue, MEMORY_ORDER_RELAXED};
use crate::lib::memory::{
    UniquePtrWeakContainerTestConservativeGCTracesWeakContainerOnceTest,
    UniquePtrWeakContainerTestConservativeGCTracesWeakContainerTest,
    UniquePtrWeakContainerTestNonTraceableGCedNotTracedConservativelyTest,
    UniquePtrWeakContainerTestNonTraceableGCedNotTracedTest,
    UniquePtrWeakContainerTestPreciseGCTracesWeakContainerWhenTracedTest,
    UniquePtrWeakContainerTestTraceableGCedTracedTest, UniquePtrWeakContainerTestWeakContainerWeakCallbackCalledTest,
    allocator, default_delete, make_unique, make_unique_8, shared_ptr, unique_ptr,
};
use crate::lib::string::string;
use crate::src::base::logging::v8_fatal;
use crate::src::base::macros::round_up;
use crate::src::copies::base::logging::cmp_eq_impl_u32;
use crate::src::heap::cppgc_internal::heap::Heap;
use crate::src::heap::cppgc_internal::heap_base::HeapBase;
use crate::src::heap::cppgc_internal::heap_config::{CollectionType, IsForcedGC, MarkingConfig};
use crate::src::heap::cppgc_internal::heap_object_header::HeapObjectHeader;
use crate::src::heap::cppgc_internal::marker::{Marker, MarkerBase};
use crate::src::heap::cppgc_internal::stats_collector::StatsCollector;
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::gtest::cmp_helper_ne_usize_u32;
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::get_type_id_weak_container_test;
use crate::test_::unittests::heap::cppgc::test_platform::TestPlatform;
use crate::test_::unittests::heap::cppgc::tests::{TestWithHeap, TestWithPlatform};
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    AssertHelper, EqHelper, Test, TestInfo, TestSetupShouldBeSpelledSetUp,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::AssertionResult;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_test_part::TestPartResultType;
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, SuiteApiResolver, TestFactoryBase, TestFactoryImpl,
};
use crate::third_party::googletest::src::googletest::src::gtest::make_and_register_test_info;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WeakContainerTest {
    pub base: TestWithHeap,
    pub marked_bytes: usize,
}

impl WeakContainerTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        TestWithHeap::construct(this as *mut TestWithHeap);
        *(this as *mut *const rt::Table) = rt::table!(WEAK_CONTAINER_TEST_VTABLE);
        (*this).marked_bytes = 0;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { TestWithHeap::destroy(this as *mut TestWithHeap); }

    #[inline]
    pub unsafe fn start_marking(this: *mut Self) {
        let _cmp = cmp_eq_impl_u32(
            0,
            StatsCollector::marked_bytes(HeapBase::stats_collector(Heap::as_base_mut(Heap::from_mut(
                TestWithHeap::get_heap(this as *const TestWithHeap),
            )))),
        );
        rt::check!(_cmp, v8_fatal, c"0u == Heap::From(GetHeap())->AsBase().stats_collector()->marked_bytes()");
        let config = MarkingConfig {
            collection_type: CollectionType::Major,
            stack_state: EmbedderStackState::NoHeapPointers,
            marking_type: HeapMarkingType::Incremental,
            is_forced_gc: IsForcedGC::NotForced,
        };
        {
            rt::temp!(t, shared_ptr<TestPlatform>);
            rt::temp!(t_2, unique_ptr<Marker, default_delete<Marker>>);
            let p = Heap::as_base_mut(Heap::from_mut(TestWithHeap::get_heap(this as *const TestWithHeap)));
            *t.p() = TestWithPlatform::get_platform_handle(&raw const (*this).base.base);
            *t_2.p() = make_unique_8::<HeapBase, *mut Platform, MarkingConfig, Marker>(
                p,
                &raw mut (*(*t.live()).get()).base.base,
                config,
            );
            let a = t_2.live();
            unique_ptr::<MarkerBase, default_delete<MarkerBase>>::assign::<Marker, default_delete<Marker>>(
                TestWithHeap::get_marker_ref(this as *mut TestWithHeap),
                a,
            );
        }
        MarkerBase::start_marking((*TestWithHeap::get_marker_ref(this as *mut TestWithHeap)).arrow());
    }

    #[inline]
    pub unsafe fn finish_marking(this: *mut Self, stack_state: EmbedderStackState) {
        MarkerBase::finish_marking((*TestWithHeap::get_marker_ref(this as *mut TestWithHeap)).arrow(), stack_state);
        (*this).marked_bytes = StatsCollector::marked_bytes(HeapBase::stats_collector(Heap::as_base_mut(
            Heap::from_mut(TestWithHeap::get_heap(this as *const TestWithHeap)),
        )));
        unique_ptr::<MarkerBase, default_delete<MarkerBase>>::reset_ptr::<(), (), ()>(
            TestWithHeap::get_marker_ref(this as *mut TestWithHeap),
            std::ptr::null_mut::<MarkerBase>(),
        );
        StatsCollector::notify_sweeping_completed(
            HeapBase::stats_collector(
                Heap::from_mut(TestWithHeap::get_heap(this as *const TestWithHeap)) as *mut HeapBase
            ),
            HeapSweepingType::Atomic,
        );
    }

    #[inline]
    pub unsafe fn get_marked_bytes(this: *const Self) -> usize { (*this).marked_bytes }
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
        type_info: std::ptr::null(),
        slots: WeakContainerTestVtable {
            destroy: WeakContainerTest::destroy,
            delete: |p0| unsafe {
                WeakContainerTest::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
            tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
            test_body: |p0| rt::pure_virtual(),
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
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
    pub unsafe fn trace(this: *const Self, p1: *mut Visitor) {
        AtomicBaseTrue::<usize>::fetch_add(
            &raw mut (*(this as *mut Self)).n_trace_calls as *mut AtomicBaseTrue<usize>,
            1,
            MEMORY_ORDER_RELAXED,
        );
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
    pub unsafe fn trace(this: *const Self, p1: *mut Visitor) {
        (*(this as *mut Self)).n_trace_calls = (*(this as *mut Self)).n_trace_calls.wrapping_add(1);
    }
}

pub unsafe fn empty_weak_callback_plain(p0: *const LivenessBroker, p1: *const rt::c_void) {
    empty_weak_callback(*p0, p1)
}

pub unsafe fn empty_weak_callback(p1: LivenessBroker, p2: *const rt::c_void) {}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TraceTraitTraceableGCed {
    pub _empty: u8,
}

impl TraceTraitTraceableGCed {
    #[inline]
    pub unsafe fn get_weak_trace_descriptor(self_: *const rt::c_void) -> TraceDescriptor {
        TraceDescriptor {
            base_object_payload: self_,
            callback: Some(TraceTraitBase::<TraceableGCed>::trace_traceable_g_ced),
        }
    }
}

rt::forward!(TraceTraitTraceableGCed as GetWeakTraceDescriptor: get_weak_trace_descriptor(self_: *const rt::c_void) -> TraceDescriptor = Self::get_weak_trace_descriptor);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TraceTraitNonTraceableGCed {
    pub _empty: u8,
}

impl TraceTraitNonTraceableGCed {
    #[inline]
    pub unsafe fn get_weak_trace_descriptor(self_: *const rt::c_void) -> TraceDescriptor {
        TraceDescriptor { base_object_payload: self_, callback: None }
    }
}

rt::forward!(TraceTraitNonTraceableGCed as GetWeakTraceDescriptor: get_weak_trace_descriptor(self_: *const rt::c_void) -> TraceDescriptor = Self::get_weak_trace_descriptor);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WeakContainerTestTraceableGCedTracedTest {
    pub base: WeakContainerTest,
}

impl WeakContainerTestTraceableGCedTracedTest {
    pub unsafe fn test_body(this: *mut Self) {
        let obj = make_garbage_collected::<
            TraceableGCed,
            AllocationDispatcher<TraceableGCed, { CanContainMixins::No as i32 }>,
            0,
        >(TestWithHeap::get_allocation_handle(&raw const (*this).base.base));
        (*obj).n_trace_calls = 0;
        WeakContainerTest::start_marking(this as *mut WeakContainerTest);
        Visitor::trace_weak_container::<TraceableGCed, TraceTraitBase<TraceableGCed>, TraceTraitTraceableGCed>(
            MarkerBase::visitor((*TestWithHeap::get_marker_ref(&raw mut (*this).base.base)).arrow()),
            obj,
            Some(empty_weak_callback_plain),
            std::ptr::null::<rt::c_void>(),
        );
        WeakContainerTest::finish_marking(this as *mut WeakContainerTest, EmbedderStackState::NoHeapPointers);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_ne_usize_u32(
                &raw mut gtest_ar,
                c"0u".as_ptr(),
                c"obj->n_trace_calls".as_ptr(),
                &0,
                &raw const (*obj).n_trace_calls,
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
                        c"../../test/unittests/heap/cppgc/weak-container-unittest.cc".as_ptr(),
                        97,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<usize, usize>(
                &raw mut gtest_ar,
                c"SizeOf<TraceableGCed>()".as_ptr(),
                c"GetMarkedBytes()".as_ptr(),
                &size_of_::<TraceableGCed>(),
                &WeakContainerTest::get_marked_bytes(this as *const WeakContainerTest),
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
                        c"../../test/unittests/heap/cppgc/weak-container-unittest.cc".as_ptr(),
                        98,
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
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"WeakContainerTest".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"TraceableGCedTraced".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/heap/cppgc/weak-container-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 90)).0, get_type_id_weak_container_test(), SuiteApiResolver::<WeakContainerTest>::get_set_up_case_or_suite_str(c"../../test/unittests/heap/cppgc/weak-container-unittest.cc".as_ptr(), 90), SuiteApiResolver::<WeakContainerTest>::get_tear_down_case_or_suite_str(c"../../test/unittests/heap/cppgc/weak-container-unittest.cc".as_ptr(), 90), UniquePtrWeakContainerTestTraceableGCedTracedTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<WeakContainerTestTraceableGCedTracedTest>, UniquePtrWeakContainerTestTraceableGCedTracedTest>(TestFactoryImpl::<WeakContainerTestTraceableGCedTracedTest>::new_weak_container_test_traceable_g_ced_traced_test())).0) as *mut TestFactoryBase)
    };
}

impl WeakContainerTestTraceableGCedTracedTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WeakContainerTest::construct(this as *mut WeakContainerTest);
        *(this as *mut *const rt::Table) = rt::table!(WEAK_CONTAINER_TEST_TRACEABLE_G_CED_TRACED_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WeakContainerTest::destroy(this as *mut WeakContainerTest); }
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
    type_info: std::ptr::null(),
    slots: WeakContainerTestTraceableGCedTracedTestVtable {
        destroy: WeakContainerTestTraceableGCedTracedTest::destroy,
        delete: |p0| unsafe {
            WeakContainerTestTraceableGCedTracedTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: WeakContainerTestTraceableGCedTracedTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WeakContainerTestNonTraceableGCedNotTracedTest {
    pub base: WeakContainerTest,
}

impl WeakContainerTestNonTraceableGCedNotTracedTest {
    pub unsafe fn test_body(this: *mut Self) {
        let obj = make_garbage_collected::<
            NonTraceableGCed,
            AllocationDispatcher<NonTraceableGCed, { CanContainMixins::No as i32 }>,
            0,
        >(TestWithHeap::get_allocation_handle(&raw const (*this).base.base));
        (*obj).n_trace_calls = 0;
        WeakContainerTest::start_marking(this as *mut WeakContainerTest);
        Visitor::trace_weak_container::<NonTraceableGCed, TraceTraitBase<NonTraceableGCed>, TraceTraitNonTraceableGCed>(
            MarkerBase::visitor((*TestWithHeap::get_marker_ref(&raw mut (*this).base.base)).arrow()),
            obj,
            Some(empty_weak_callback_plain),
            std::ptr::null::<rt::c_void>(),
        );
        WeakContainerTest::finish_marking(this as *mut WeakContainerTest, EmbedderStackState::NoHeapPointers);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<u32, usize>(
                &raw mut gtest_ar,
                c"0u".as_ptr(),
                c"obj->n_trace_calls".as_ptr(),
                &0,
                &raw const (*obj).n_trace_calls,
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
                        c"../../test/unittests/heap/cppgc/weak-container-unittest.cc".as_ptr(),
                        108,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<usize, usize>(
                &raw mut gtest_ar,
                c"SizeOf<NonTraceableGCed>()".as_ptr(),
                c"GetMarkedBytes()".as_ptr(),
                &size_of_::<NonTraceableGCed>(),
                &WeakContainerTest::get_marked_bytes(this as *const WeakContainerTest),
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
                        c"../../test/unittests/heap/cppgc/weak-container-unittest.cc".as_ptr(),
                        109,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }
}

pub static WEAK_CONTAINER_TEST_NON_TRACEABLE_G_CED_NOT_TRACED_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_weak_container_test_non_traceable_g_ced_not_traced_test_test_info() {
    *WEAK_CONTAINER_TEST_NON_TRACEABLE_G_CED_NOT_TRACED_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"WeakContainerTest".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"NonTraceableGCedNotTraced".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/heap/cppgc/weak-container-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 101)).0, get_type_id_weak_container_test(), SuiteApiResolver::<WeakContainerTest>::get_set_up_case_or_suite_str(c"../../test/unittests/heap/cppgc/weak-container-unittest.cc".as_ptr(), 101), SuiteApiResolver::<WeakContainerTest>::get_tear_down_case_or_suite_str(c"../../test/unittests/heap/cppgc/weak-container-unittest.cc".as_ptr(), 101), UniquePtrWeakContainerTestNonTraceableGCedNotTracedTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<WeakContainerTestNonTraceableGCedNotTracedTest>, UniquePtrWeakContainerTestNonTraceableGCedNotTracedTest>(TestFactoryImpl::<WeakContainerTestNonTraceableGCedNotTracedTest>::new_weak_container_test_non_traceable_g_ced_not_traced_test())).0) as *mut TestFactoryBase)
    };
}

impl WeakContainerTestNonTraceableGCedNotTracedTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WeakContainerTest::construct(this as *mut WeakContainerTest);
        *(this as *mut *const rt::Table) = rt::table!(WEAK_CONTAINER_TEST_NON_TRACEABLE_G_CED_NOT_TRACED_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WeakContainerTest::destroy(this as *mut WeakContainerTest); }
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
    type_info: std::ptr::null(),
    slots: WeakContainerTestNonTraceableGCedNotTracedTestVtable {
        destroy: WeakContainerTestNonTraceableGCedNotTracedTest::destroy,
        delete: |p0| unsafe {
            WeakContainerTestNonTraceableGCedNotTracedTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: WeakContainerTestNonTraceableGCedNotTracedTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WeakContainerTestNonTraceableGCedNotTracedConservativelyTest {
    pub base: WeakContainerTest,
}

impl WeakContainerTestNonTraceableGCedNotTracedConservativelyTest {
    pub unsafe fn test_body(this: *mut Self) {
        let obj = make_garbage_collected::<
            NonTraceableGCed,
            AllocationDispatcher<NonTraceableGCed, { CanContainMixins::No as i32 }>,
            0,
        >(TestWithHeap::get_allocation_handle(&raw const (*this).base.base));
        (*obj).n_trace_calls = 0;
        WeakContainerTest::start_marking(this as *mut WeakContainerTest);
        Visitor::trace_weak_container::<NonTraceableGCed, TraceTraitBase<NonTraceableGCed>, TraceTraitNonTraceableGCed>(
            MarkerBase::visitor((*TestWithHeap::get_marker_ref(&raw mut (*this).base.base)).arrow()),
            obj,
            Some(empty_weak_callback_plain),
            std::ptr::null::<rt::c_void>(),
        );
        WeakContainerTest::finish_marking(this as *mut WeakContainerTest, EmbedderStackState::MayContainHeapPointers);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_ne_usize_u32(
                &raw mut gtest_ar,
                c"0u".as_ptr(),
                c"obj->n_trace_calls".as_ptr(),
                &0,
                &raw const (*obj).n_trace_calls,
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
                        c"../../test/unittests/heap/cppgc/weak-container-unittest.cc".as_ptr(),
                        119,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<usize, usize>(
                &raw mut gtest_ar,
                c"SizeOf<NonTraceableGCed>()".as_ptr(),
                c"GetMarkedBytes()".as_ptr(),
                &size_of_::<NonTraceableGCed>(),
                &WeakContainerTest::get_marked_bytes(this as *const WeakContainerTest),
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
                        c"../../test/unittests/heap/cppgc/weak-container-unittest.cc".as_ptr(),
                        120,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }
}

pub static WEAK_CONTAINER_TEST_NON_TRACEABLE_G_CED_NOT_TRACED_CONSERVATIVELY_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_weak_container_test_non_traceable_g_ced_not_traced_conservatively_test_test_info() {
    *WEAK_CONTAINER_TEST_NON_TRACEABLE_G_CED_NOT_TRACED_CONSERVATIVELY_TEST_TEST_INFO.start() = {
        make_and_register_test_info(
            &mut rt::scoped(string::with_s(c"WeakContainerTest".as_ptr(), rt::zeroed!(allocator<i8>))).0,
            c"NonTraceableGCedNotTracedConservatively".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            &mut rt::scoped(CodeLocation::new(
                &mut rt::scoped(string::with_s(
                    c"../../test/unittests/heap/cppgc/weak-container-unittest.cc".as_ptr(),
                    rt::zeroed!(allocator<i8>),
                ))
                .0,
                112,
            ))
            .0,
            get_type_id_weak_container_test(),
            SuiteApiResolver::<WeakContainerTest>::get_set_up_case_or_suite_str(
                c"../../test/unittests/heap/cppgc/weak-container-unittest.cc".as_ptr(),
                112,
            ),
            SuiteApiResolver::<WeakContainerTest>::get_tear_down_case_or_suite_str(
                c"../../test/unittests/heap/cppgc/weak-container-unittest.cc".as_ptr(),
                112,
            ),
            UniquePtrWeakContainerTestNonTraceableGCedNotTracedConservativelyTest::release(
                &mut rt::scoped(
                    make_unique::<
                        TestFactoryImpl<WeakContainerTestNonTraceableGCedNotTracedConservativelyTest>,
                        UniquePtrWeakContainerTestNonTraceableGCedNotTracedConservativelyTest,
                    >(TestFactoryImpl::<
                        WeakContainerTestNonTraceableGCedNotTracedConservativelyTest,
                    >::new_weak_container_test_non_traceable_g_ced_not_traced_conservatively_test(
                    )),
                )
                .0,
            ) as *mut TestFactoryBase,
        )
    };
}

impl WeakContainerTestNonTraceableGCedNotTracedConservativelyTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WeakContainerTest::construct(this as *mut WeakContainerTest);
        *(this as *mut *const rt::Table) =
            rt::table!(WEAK_CONTAINER_TEST_NON_TRACEABLE_G_CED_NOT_TRACED_CONSERVATIVELY_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WeakContainerTest::destroy(this as *mut WeakContainerTest); }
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
    type_info: std::ptr::null(),
    slots: WeakContainerTestNonTraceableGCedNotTracedConservativelyTestVtable {
        destroy: WeakContainerTestNonTraceableGCedNotTracedConservativelyTest::destroy,
        delete: |p0| unsafe {
            WeakContainerTestNonTraceableGCedNotTracedConservativelyTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: WeakContainerTestNonTraceableGCedNotTracedConservativelyTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WeakContainerTestPreciseGCTracesWeakContainerWhenTracedTest {
    pub base: WeakContainerTest,
}

impl WeakContainerTestPreciseGCTracesWeakContainerWhenTracedTest {
    pub unsafe fn test_body(this: *mut Self) {
        let obj = make_garbage_collected::<
            TraceableGCed,
            AllocationDispatcher<TraceableGCed, { CanContainMixins::No as i32 }>,
            0,
        >(TestWithHeap::get_allocation_handle(&raw const (*this).base.base));
        (*obj).n_trace_calls = 0;
        WeakContainerTest::start_marking(this as *mut WeakContainerTest);
        Visitor::trace_weak_container::<TraceableGCed, TraceTraitBase<TraceableGCed>, TraceTraitTraceableGCed>(
            MarkerBase::visitor((*TestWithHeap::get_marker_ref(&raw mut (*this).base.base)).arrow()),
            obj,
            Some(empty_weak_callback_plain),
            std::ptr::null::<rt::c_void>(),
        );
        WeakContainerTest::finish_marking(this as *mut WeakContainerTest, EmbedderStackState::NoHeapPointers);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<u32, usize>(
                &raw mut gtest_ar,
                c"1u".as_ptr(),
                c"obj->n_trace_calls".as_ptr(),
                &1,
                &raw const (*obj).n_trace_calls,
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
                        c"../../test/unittests/heap/cppgc/weak-container-unittest.cc".as_ptr(),
                        130,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<usize, usize>(
                &raw mut gtest_ar,
                c"SizeOf<TraceableGCed>()".as_ptr(),
                c"GetMarkedBytes()".as_ptr(),
                &size_of_::<TraceableGCed>(),
                &WeakContainerTest::get_marked_bytes(this as *const WeakContainerTest),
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
                        c"../../test/unittests/heap/cppgc/weak-container-unittest.cc".as_ptr(),
                        131,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }
}

pub static WEAK_CONTAINER_TEST_PRECISE_GC_TRACES_WEAK_CONTAINER_WHEN_TRACED_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_weak_container_test_precise_gc_traces_weak_container_when_traced_test_test_info() {
    *WEAK_CONTAINER_TEST_PRECISE_GC_TRACES_WEAK_CONTAINER_WHEN_TRACED_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"WeakContainerTest".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"PreciseGCTracesWeakContainerWhenTraced".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/heap/cppgc/weak-container-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 123)).0, get_type_id_weak_container_test(), SuiteApiResolver::<WeakContainerTest>::get_set_up_case_or_suite_str(c"../../test/unittests/heap/cppgc/weak-container-unittest.cc".as_ptr(), 123), SuiteApiResolver::<WeakContainerTest>::get_tear_down_case_or_suite_str(c"../../test/unittests/heap/cppgc/weak-container-unittest.cc".as_ptr(), 123), UniquePtrWeakContainerTestPreciseGCTracesWeakContainerWhenTracedTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<WeakContainerTestPreciseGCTracesWeakContainerWhenTracedTest>, UniquePtrWeakContainerTestPreciseGCTracesWeakContainerWhenTracedTest>(TestFactoryImpl::<WeakContainerTestPreciseGCTracesWeakContainerWhenTracedTest>::new_weak_container_test_precise_gc_traces_weak_container_when_traced_test())).0) as *mut TestFactoryBase)
    };
}

impl WeakContainerTestPreciseGCTracesWeakContainerWhenTracedTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WeakContainerTest::construct(this as *mut WeakContainerTest);
        *(this as *mut *const rt::Table) =
            rt::table!(WEAK_CONTAINER_TEST_PRECISE_GC_TRACES_WEAK_CONTAINER_WHEN_TRACED_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WeakContainerTest::destroy(this as *mut WeakContainerTest); }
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
    type_info: std::ptr::null(),
    slots: WeakContainerTestPreciseGCTracesWeakContainerWhenTracedTestVtable {
        destroy: WeakContainerTestPreciseGCTracesWeakContainerWhenTracedTest::destroy,
        delete: |p0| unsafe {
            WeakContainerTestPreciseGCTracesWeakContainerWhenTracedTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: WeakContainerTestPreciseGCTracesWeakContainerWhenTracedTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WeakContainerTestConservativeGCTracesWeakContainerTest {
    pub base: WeakContainerTest,
}

impl WeakContainerTestConservativeGCTracesWeakContainerTest {
    pub unsafe fn test_body(this: *mut Self) {
        let obj = make_garbage_collected::<
            TraceableGCed,
            AllocationDispatcher<TraceableGCed, { CanContainMixins::No as i32 }>,
            0,
        >(TestWithHeap::get_allocation_handle(&raw const (*this).base.base));
        (*obj).n_trace_calls = 0;
        WeakContainerTest::start_marking(this as *mut WeakContainerTest);
        Visitor::trace_weak_container::<TraceableGCed, TraceTraitBase<TraceableGCed>, TraceTraitTraceableGCed>(
            MarkerBase::visitor((*TestWithHeap::get_marker_ref(&raw mut (*this).base.base)).arrow()),
            obj,
            Some(empty_weak_callback_plain),
            std::ptr::null::<rt::c_void>(),
        );
        WeakContainerTest::finish_marking(this as *mut WeakContainerTest, EmbedderStackState::MayContainHeapPointers);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<u32, usize>(
                &raw mut gtest_ar,
                c"2u".as_ptr(),
                c"obj->n_trace_calls".as_ptr(),
                &2,
                &raw const (*obj).n_trace_calls,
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
                        c"../../test/unittests/heap/cppgc/weak-container-unittest.cc".as_ptr(),
                        141,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<usize, usize>(
                &raw mut gtest_ar,
                c"SizeOf<TraceableGCed>()".as_ptr(),
                c"GetMarkedBytes()".as_ptr(),
                &size_of_::<TraceableGCed>(),
                &WeakContainerTest::get_marked_bytes(this as *const WeakContainerTest),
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
                        c"../../test/unittests/heap/cppgc/weak-container-unittest.cc".as_ptr(),
                        142,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }
}

pub static WEAK_CONTAINER_TEST_CONSERVATIVE_GC_TRACES_WEAK_CONTAINER_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_weak_container_test_conservative_gc_traces_weak_container_test_test_info() {
    *WEAK_CONTAINER_TEST_CONSERVATIVE_GC_TRACES_WEAK_CONTAINER_TEST_TEST_INFO.start() = {
        make_and_register_test_info(
            &mut rt::scoped(string::with_s(c"WeakContainerTest".as_ptr(), rt::zeroed!(allocator<i8>))).0,
            c"ConservativeGCTracesWeakContainer".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            &mut rt::scoped(CodeLocation::new(
                &mut rt::scoped(string::with_s(
                    c"../../test/unittests/heap/cppgc/weak-container-unittest.cc".as_ptr(),
                    rt::zeroed!(allocator<i8>),
                ))
                .0,
                134,
            ))
            .0,
            get_type_id_weak_container_test(),
            SuiteApiResolver::<WeakContainerTest>::get_set_up_case_or_suite_str(
                c"../../test/unittests/heap/cppgc/weak-container-unittest.cc".as_ptr(),
                134,
            ),
            SuiteApiResolver::<WeakContainerTest>::get_tear_down_case_or_suite_str(
                c"../../test/unittests/heap/cppgc/weak-container-unittest.cc".as_ptr(),
                134,
            ),
            UniquePtrWeakContainerTestConservativeGCTracesWeakContainerTest::release(
                &mut rt::scoped(make_unique::<
                    TestFactoryImpl<WeakContainerTestConservativeGCTracesWeakContainerTest>,
                    UniquePtrWeakContainerTestConservativeGCTracesWeakContainerTest,
                >(TestFactoryImpl::<
                    WeakContainerTestConservativeGCTracesWeakContainerTest,
                >::new_weak_container_test_conservative_gc_traces_weak_container_test(
                )))
                .0,
            ) as *mut TestFactoryBase,
        )
    };
}

impl WeakContainerTestConservativeGCTracesWeakContainerTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WeakContainerTest::construct(this as *mut WeakContainerTest);
        *(this as *mut *const rt::Table) =
            rt::table!(WEAK_CONTAINER_TEST_CONSERVATIVE_GC_TRACES_WEAK_CONTAINER_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WeakContainerTest::destroy(this as *mut WeakContainerTest); }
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
    type_info: std::ptr::null(),
    slots: WeakContainerTestConservativeGCTracesWeakContainerTestVtable {
        destroy: WeakContainerTestConservativeGCTracesWeakContainerTest::destroy,
        delete: |p0| unsafe {
            WeakContainerTestConservativeGCTracesWeakContainerTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: WeakContainerTestConservativeGCTracesWeakContainerTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WeakContainerTestConservativeGCTracesWeakContainerOnceTest {
    pub base: WeakContainerTest,
}

impl WeakContainerTestConservativeGCTracesWeakContainerOnceTest {
    pub unsafe fn test_body(this: *mut Self) {
        let obj = make_garbage_collected::<
            NonTraceableGCed,
            AllocationDispatcher<NonTraceableGCed, { CanContainMixins::No as i32 }>,
            0,
        >(TestWithHeap::get_allocation_handle(&raw const (*this).base.base));
        (*obj).n_trace_calls = 0;
        WeakContainerTest::start_marking(this as *mut WeakContainerTest);
        Visitor::trace_weak_container::<NonTraceableGCed, TraceTraitBase<NonTraceableGCed>, TraceTraitNonTraceableGCed>(
            MarkerBase::visitor((*TestWithHeap::get_marker_ref(&raw mut (*this).base.base)).arrow()),
            obj,
            Some(empty_weak_callback_plain),
            std::ptr::null::<rt::c_void>(),
        );
        WeakContainerTest::finish_marking(this as *mut WeakContainerTest, EmbedderStackState::MayContainHeapPointers);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<u32, usize>(
                &raw mut gtest_ar,
                c"1u".as_ptr(),
                c"obj->n_trace_calls".as_ptr(),
                &1,
                &raw const (*obj).n_trace_calls,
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
                        c"../../test/unittests/heap/cppgc/weak-container-unittest.cc".as_ptr(),
                        156,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<usize, usize>(
                &raw mut gtest_ar,
                c"SizeOf<NonTraceableGCed>()".as_ptr(),
                c"GetMarkedBytes()".as_ptr(),
                &size_of_::<NonTraceableGCed>(),
                &WeakContainerTest::get_marked_bytes(this as *const WeakContainerTest),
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
                        c"../../test/unittests/heap/cppgc/weak-container-unittest.cc".as_ptr(),
                        157,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }
}

pub static WEAK_CONTAINER_TEST_CONSERVATIVE_GC_TRACES_WEAK_CONTAINER_ONCE_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_weak_container_test_conservative_gc_traces_weak_container_once_test_test_info() {
    *WEAK_CONTAINER_TEST_CONSERVATIVE_GC_TRACES_WEAK_CONTAINER_ONCE_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"WeakContainerTest".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"ConservativeGCTracesWeakContainerOnce".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/heap/cppgc/weak-container-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 145)).0, get_type_id_weak_container_test(), SuiteApiResolver::<WeakContainerTest>::get_set_up_case_or_suite_str(c"../../test/unittests/heap/cppgc/weak-container-unittest.cc".as_ptr(), 145), SuiteApiResolver::<WeakContainerTest>::get_tear_down_case_or_suite_str(c"../../test/unittests/heap/cppgc/weak-container-unittest.cc".as_ptr(), 145), UniquePtrWeakContainerTestConservativeGCTracesWeakContainerOnceTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<WeakContainerTestConservativeGCTracesWeakContainerOnceTest>, UniquePtrWeakContainerTestConservativeGCTracesWeakContainerOnceTest>(TestFactoryImpl::<WeakContainerTestConservativeGCTracesWeakContainerOnceTest>::new_weak_container_test_conservative_gc_traces_weak_container_once_test())).0) as *mut TestFactoryBase)
    };
}

impl WeakContainerTestConservativeGCTracesWeakContainerOnceTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WeakContainerTest::construct(this as *mut WeakContainerTest);
        *(this as *mut *const rt::Table) =
            rt::table!(WEAK_CONTAINER_TEST_CONSERVATIVE_GC_TRACES_WEAK_CONTAINER_ONCE_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WeakContainerTest::destroy(this as *mut WeakContainerTest); }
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
    type_info: std::ptr::null(),
    slots: WeakContainerTestConservativeGCTracesWeakContainerOnceTestVtable {
        destroy: WeakContainerTestConservativeGCTracesWeakContainerOnceTest::destroy,
        delete: |p0| unsafe {
            WeakContainerTestConservativeGCTracesWeakContainerOnceTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: WeakContainerTestConservativeGCTracesWeakContainerOnceTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WeakCallback {
    pub _empty: u8,
}

impl WeakCallback {
    #[inline]
    pub unsafe fn callback(p1: LivenessBroker, data: *const rt::c_void) {
        *N_CALLBACK_CALLED.p() = (*N_CALLBACK_CALLED.p()).wrapping_add(1);
        *WEAK_CALLBACK_OBJ.p() = data;
    }

    pub unsafe fn callback_plain(p0: *const LivenessBroker, p1: *const rt::c_void) { Self::callback(*p0, p1) }
}

pub static N_CALLBACK_CALLED: rt::Global<usize> = rt::Global::new(0);

pub static WEAK_CALLBACK_OBJ: rt::Global<*const rt::c_void> = rt::Global::new(std::ptr::null::<rt::c_void>());

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WeakContainerTestWeakContainerWeakCallbackCalledTest {
    pub base: WeakContainerTest,
}

impl WeakContainerTestWeakContainerWeakCallbackCalledTest {
    pub unsafe fn test_body(this: *mut Self) {
        let obj = make_garbage_collected::<
            TraceableGCed,
            AllocationDispatcher<TraceableGCed, { CanContainMixins::No as i32 }>,
            0,
        >(TestWithHeap::get_allocation_handle(&raw const (*this).base.base));
        *N_CALLBACK_CALLED.p() = 0;
        *WEAK_CALLBACK_OBJ.p() = std::ptr::null::<rt::c_void>();
        WeakContainerTest::start_marking(this as *mut WeakContainerTest);
        Visitor::trace_weak_container::<TraceableGCed, TraceTraitBase<TraceableGCed>, TraceTraitTraceableGCed>(
            MarkerBase::visitor((*TestWithHeap::get_marker_ref(&raw mut (*this).base.base)).arrow()),
            obj,
            Some(WeakCallback::callback_plain),
            obj as *const rt::c_void,
        );
        WeakContainerTest::finish_marking(this as *mut WeakContainerTest, EmbedderStackState::MayContainHeapPointers);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_ne_usize_u32(
                &raw mut gtest_ar,
                c"0u".as_ptr(),
                c"WeakCallback::n_callback_called".as_ptr(),
                &0,
                N_CALLBACK_CALLED.p(),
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
                        c"../../test/unittests/heap/cppgc/weak-container-unittest.cc".as_ptr(),
                        184,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<usize, usize>(
                &raw mut gtest_ar,
                c"SizeOf<TraceableGCed>()".as_ptr(),
                c"GetMarkedBytes()".as_ptr(),
                &size_of_::<TraceableGCed>(),
                &WeakContainerTest::get_marked_bytes(this as *const WeakContainerTest),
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
                        c"../../test/unittests/heap/cppgc/weak-container-unittest.cc".as_ptr(),
                        185,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<*mut TraceableGCed, *const rt::c_void>(
                &raw mut gtest_ar,
                c"obj".as_ptr(),
                c"WeakCallback::obj".as_ptr(),
                &raw const obj,
                WEAK_CALLBACK_OBJ.p(),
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
                        c"../../test/unittests/heap/cppgc/weak-container-unittest.cc".as_ptr(),
                        186,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }
}

pub static WEAK_CONTAINER_TEST_WEAK_CONTAINER_WEAK_CALLBACK_CALLED_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_weak_container_test_weak_container_weak_callback_called_test_test_info() {
    *WEAK_CONTAINER_TEST_WEAK_CONTAINER_WEAK_CALLBACK_CALLED_TEST_TEST_INFO.start() = {
        make_and_register_test_info(
            &mut rt::scoped(string::with_s(c"WeakContainerTest".as_ptr(), rt::zeroed!(allocator<i8>))).0,
            c"WeakContainerWeakCallbackCalled".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            &mut rt::scoped(CodeLocation::new(
                &mut rt::scoped(string::with_s(
                    c"../../test/unittests/heap/cppgc/weak-container-unittest.cc".as_ptr(),
                    rt::zeroed!(allocator<i8>),
                ))
                .0,
                175,
            ))
            .0,
            get_type_id_weak_container_test(),
            SuiteApiResolver::<WeakContainerTest>::get_set_up_case_or_suite_str(
                c"../../test/unittests/heap/cppgc/weak-container-unittest.cc".as_ptr(),
                175,
            ),
            SuiteApiResolver::<WeakContainerTest>::get_tear_down_case_or_suite_str(
                c"../../test/unittests/heap/cppgc/weak-container-unittest.cc".as_ptr(),
                175,
            ),
            UniquePtrWeakContainerTestWeakContainerWeakCallbackCalledTest::release(
                &mut rt::scoped(make_unique::<
                    TestFactoryImpl<WeakContainerTestWeakContainerWeakCallbackCalledTest>,
                    UniquePtrWeakContainerTestWeakContainerWeakCallbackCalledTest,
                >(TestFactoryImpl::<
                    WeakContainerTestWeakContainerWeakCallbackCalledTest,
                >::new_weak_container_test_weak_container_weak_callback_called_test(
                )))
                .0,
            ) as *mut TestFactoryBase,
        )
    };
}

impl WeakContainerTestWeakContainerWeakCallbackCalledTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WeakContainerTest::construct(this as *mut WeakContainerTest);
        *(this as *mut *const rt::Table) =
            rt::table!(WEAK_CONTAINER_TEST_WEAK_CONTAINER_WEAK_CALLBACK_CALLED_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WeakContainerTest::destroy(this as *mut WeakContainerTest); }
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
    type_info: std::ptr::null(),
    slots: WeakContainerTestWeakContainerWeakCallbackCalledTestVtable {
        destroy: WeakContainerTestWeakContainerWeakCallbackCalledTest::destroy,
        delete: |p0| unsafe {
            WeakContainerTestWeakContainerWeakCallbackCalledTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: WeakContainerTestWeakContainerWeakCallbackCalledTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));
