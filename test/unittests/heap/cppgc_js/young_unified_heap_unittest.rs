// Copyright 2022 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/heap/cppgc-js/young-unified-heap-unittest.cc

use std::ptr;
use crate::include::cppgc::allocation::{
    New, make_garbage_collected, make_garbage_collected_4, make_garbage_collected_allocation_handle,
};
use crate::include::cppgc::heap::HeapSweepingType;
use crate::include::cppgc::internal::pointer_policies::StrongPersistentPolicy;
use crate::include::cppgc::persistent::BasicPersistent;
use crate::include::cppgc::visitor::Visitor;
use crate::include::v8_cppgc::TraceTraitTracedReference;
use crate::include::v8_internal::ValueHelper;
use crate::include::v8_isolate::Isolate;
use crate::include::v8_local_handle::{HandleScope, Local};
use crate::include::v8_object::Object;
use crate::include::v8_source_location::SourceLocation;
use crate::include::v8_traced_handle::TracedReference;
use crate::lib::algorithm::{includes, set_intersection};
use crate::lib::functional::less;
use crate::lib::initializer_list::initializer_list;
use crate::lib::iterator::back_inserter;
use crate::lib::memory::{
    UniquePtrYoungUnifiedHeapTestCollectUnreachableCppGCObjectTest,
    UniquePtrYoungUnifiedHeapTestFindingCppGCToV8ReferenceTest,
    UniquePtrYoungUnifiedHeapTestFindingV8ToCppGCReferenceTest,
    UniquePtrYoungUnifiedHeapTestGenerationalBarrierCppGCToV8NoInitializingStoreBarrierTest,
    UniquePtrYoungUnifiedHeapTestGenerationalBarrierCppGCToV8ReferenceCopyTest,
    UniquePtrYoungUnifiedHeapTestGenerationalBarrierCppGCToV8ReferenceMoveTest,
    UniquePtrYoungUnifiedHeapTestGenerationalBarrierCppGCToV8ReferenceResetTest,
    UniquePtrYoungUnifiedHeapTestGenerationalBarrierV8ToCppGCReferenceTest, UniquePtrYoungUnifiedHeapTestOnlyGCTest,
    UniquePtrYoungUnifiedHeapTestRegress513324065Test, allocator, make_unique,
};
use crate::lib::set::SetUsizeAllocator;
use crate::lib::source_location::source_location;
use crate::lib::string::string;
use crate::lib::tree::__tree_node;
use crate::lib::vector::{VectorObjectTracedReference, vector};
use crate::src::api::api::Utils;
use crate::src::execution::isolate;
use crate::src::flags::flags::{FlagValues, V8_FLAGS};
use crate::src::heap::cppgc_internal::heap_object_header::HeapObjectHeader;
use crate::src::heap::heap_layout::HeapLayout;
use crate::src::objects::js_objects::JSReceiver;
use crate::src::objects::slots::{FullObjectSlot, SLOT_DATA_SIZE_USIZE};
use crate::src::objects::visitors::{Root, RootVisitor, SyncTag};
use crate::test_::common::flag_utils::FlagScope;
use crate::test_::unittests::copies::lib::source_location::{
    SOURCE_LOCATION_IMPL_178_VALUE, SOURCE_LOCATION_IMPL_31_VALUE, SOURCE_LOCATION_IMPL_404_VALUE,
};
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::get_type_id_young_unified_heap_test;
use crate::test_::unittests::heap::cppgc_js::unified_heap_utils::{UnifiedHeapTest, WrapperHelper};
use crate::test_::unittests::heap::heap_utils::{TestWithHeapInternals, WithCppHeap};
use crate::test_::unittests::test_utils::{
    CountersMode, TestWithHeapInternalsAndContext, TestWithPlatform, WithIsolateMixin,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    AssertHelper, EqHelper, Test, TestInfo, TestSetupShouldBeSpelledSetUp, expect_eq, expect_eq_2, expect_false,
    expect_ge_3, expect_true, expect_true_2,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::AssertionResult;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_test_part::TestPartResultType;
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, SuiteApiResolver, TestFactoryImpl,
};
use crate::third_party::googletest::src::googletest::src::gtest::make_and_register_test_info;
use rt::{Place as _, Ptr, Text as _};

pub unsafe fn is_heap_object_young(obj: Ptr<rt::c_void>) -> bool { HeapObjectHeader::from_object_mut(obj).is_young() }

pub unsafe fn is_heap_object_old(obj: Ptr<rt::c_void>) -> bool { !is_heap_object_young(obj) }

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Wrappable {
    pub wrapper: TracedReference<Object>,
}

impl Wrappable {
    #[inline]
    pub unsafe fn new() -> Self { Self { wrapper: TracedReference::new() } }

    #[inline]
    pub unsafe fn construct(&self, isolate: Ptr<Isolate>, local: Local<Object>) {
        self.wrapper.construct_with_isolate(isolate, local);
    }

    #[inline]
    pub unsafe fn construct_copy(&self, other: Ptr<Self>) { self.wrapper.construct_copy(other.wrapper.p()); }

    #[inline]
    pub unsafe fn construct_move(&self, other: Ptr<Self>) { self.wrapper.construct_move(other.wrapper.p()); }

    #[inline]
    pub unsafe fn assign(&self, other: Ptr<Self>) -> Ptr<Self> {
        self.wrapper.assign_rhs(other.wrapper.p());
        self.p()
    }

    #[inline]
    pub unsafe fn assign_move(&self, other: Ptr<Self>) -> Ptr<Self> {
        self.wrapper.assign_move(other.wrapper.p());
        self.p()
    }

    #[inline]
    pub unsafe fn destroy(&self) { *DESTRUCTOR_CALLCOUNT.p().m() = (*DESTRUCTOR_CALLCOUNT.p()).wrapping_add(1); }

    #[inline]
    pub unsafe fn trace(&self, visitor: Ptr<Visitor>) {
        visitor.trace_object::<_, TraceTraitTracedReference<TracedReference<Object>>>(self.wrapper.p());
    }

    #[inline]
    pub unsafe fn set_wrapper(&self, isolate: Ptr<Isolate>, wrapper: Local<Object>) {
        self.wrapper.reset(isolate, wrapper.p());
    }

    #[inline]
    pub unsafe fn wrapper(&self) -> Ptr<TracedReference<Object>> { self.wrapper.p() }
}

rt::forward!(Wrappable as New: new() -> Self = Self::new);

pub static DESTRUCTOR_CALLCOUNT: rt::Global<usize> = rt::Global::new(0);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MinorMSEnabler {
    pub minor_ms: FlagScope<bool>,
    pub cppgc_young_generation: FlagScope<bool>,
}

impl MinorMSEnabler {
    #[inline]
    pub unsafe fn destroy(&self) {
        self.cppgc_young_generation.destroy();
        self.minor_ms.destroy();
    }

    #[inline]
    pub unsafe fn new() -> Self {
        let this = Self { minor_ms: rt::room!(FlagScope<bool>), cppgc_young_generation: rt::room!(FlagScope<bool>) };
        this.minor_ms.construct(V8_FLAGS.p().minor_ms.p(), true);
        this.cppgc_young_generation.construct(V8_FLAGS.p().cppgc_young_generation.p(), true);
        this
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct YoungWrapperCollector {
    pub base: RootVisitor,
    pub all_young_wrappers: SetUsizeAllocator,
}

rt::derives!(YoungWrapperCollector, base: RootVisitor);

impl YoungWrapperCollector {
    #[inline]
    pub unsafe fn construct(&self) {
        *self.p().cast::<RootVisitor>().m() = RootVisitor::new();
        self.m().vptr = Ptr::new(rt::table!(YOUNG_WRAPPER_COLLECTOR_VTABLE));
        self.all_young_wrappers.construct();
    }

    #[inline]
    pub unsafe fn destroy(&self) {
        self.m().vptr = Ptr::new(rt::table!(YOUNG_WRAPPER_COLLECTOR_VTABLE));
        self.all_young_wrappers.destroy();
        RootVisitor::destroy(self);
    }

    #[inline]
    pub unsafe fn visit_root_pointers(&self, root: Root, p2: Ptr<i8>, start: FullObjectSlot, end: FullObjectSlot) {
        let p = start;
        while p.lt(end.base) {
            self.all_young_wrappers.insert_copy_2(p.location());
            p.inc::<{ SLOT_DATA_SIZE_USIZE }>();
        }
    }

    #[inline]
    pub unsafe fn get_wrappers(&self, ret: Ptr<SetUsizeAllocator>) { ret.construct_move(self.all_young_wrappers.p()); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct YoungWrapperCollectorVtable {
    pub destroy: unsafe fn(*mut YoungWrapperCollector),
    pub delete: unsafe fn(*mut YoungWrapperCollector),
    pub visit_root_pointers: unsafe fn(*mut YoungWrapperCollector, i32, *const i8, usize, usize),
    pub visit_root_pointer: unsafe fn(*mut YoungWrapperCollector, i32, *const i8, usize),
    pub visit_compressed_root_pointers: unsafe fn(*mut YoungWrapperCollector, i32, *const i8, usize, usize),
    pub visit_running_code: unsafe fn(*mut YoungWrapperCollector, usize, usize),
    pub synchronize: unsafe fn(*mut YoungWrapperCollector, u32),
    pub collector: unsafe fn(*const YoungWrapperCollector) -> i32,
}

impl rt::Destroy for YoungWrapperCollector {
    #[inline(always)]
    unsafe fn destroy(this: *mut YoungWrapperCollector) { YoungWrapperCollector::destroy(&*this) }
}

pub static YOUNG_WRAPPER_COLLECTOR_VTABLE: rt::Const<(rt::VTable<YoungWrapperCollectorVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: YoungWrapperCollectorVtable {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            visit_root_pointers: |p0, p1, p2, p3, p4| unsafe {
                (*p0).visit_root_pointers(Root::from_raw(p1), Ptr::new(p2), rt::same_bytes(p3), rt::same_bytes(p4))
            },
            visit_root_pointer: |p0, p1, p2, p3| unsafe {
                Ptr::new(p0 as *mut RootVisitor).visit_root_pointer(
                    Root::from_raw(p1),
                    Ptr::new(p2),
                    rt::same_bytes(p3),
                )
            },
            visit_compressed_root_pointers: |p0, p1, p2, p3, p4| unsafe {
                Ptr::new(p0 as *mut RootVisitor).visit_compressed_root_pointers(
                    Root::from_raw(p1),
                    Ptr::new(p2),
                    rt::same_bytes(p3),
                    rt::same_bytes(p4),
                )
            },
            visit_running_code: |p0, p1, p2| unsafe {
                Ptr::new(p0 as *mut RootVisitor).visit_running_code(rt::same_bytes(p1), rt::same_bytes(p2))
            },
            synchronize: |p0, p1| unsafe { Ptr::new(p0 as *mut RootVisitor).synchronize(SyncTag::from_raw(p1)) },
            collector: |p0| unsafe { Ptr::new(p0 as *mut RootVisitor).collector() as i32 },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ExpectCppGCToV8GenerationalBarrierToFire {
    pub isolate: Ptr<isolate::Isolate>,
    pub expected_wrappers: SetUsizeAllocator,
    pub young_wrappers_before: SetUsizeAllocator,
}

impl ExpectCppGCToV8GenerationalBarrierToFire {
    #[inline]
    pub unsafe fn construct(&self, isolate: Ptr<Isolate>, expected_wrappers: initializer_list<usize>) {
        self.m().isolate = isolate.cast();
        self.expected_wrappers.construct_with_il(expected_wrappers, rt::zeroed!(less<usize>));
        self.young_wrappers_before.construct();
        rt::object!(visitor = YoungWrapperCollector::construct());
        self.isolate.traced_handles().iterate_young_roots_with_old_hosts_for_testing(visitor.cast());
        {
            rt::object!(SetUsizeAllocator, t = visitor.get_wrappers());
            self.young_wrappers_before.assign_move(t);
        }
        rt::scoped!(vector<usize, allocator<usize>>, diff = vector::<usize, allocator<usize>>::new());
        set_intersection(
            self.young_wrappers_before.begin_mut(),
            self.young_wrappers_before.end_mut(),
            self.expected_wrappers.begin_mut(),
            self.expected_wrappers.end_mut(),
            back_inserter(diff.p()),
        );
        expect_true_2!(
            diff.empty(),
            c"../../test/unittests/heap/cppgc-js/young-unified-heap-unittest.cc",
            c"diff.empty()",
            114
        );
    }

    #[inline]
    pub unsafe fn destroy(&self) {
        {
            rt::object!(visitor = YoungWrapperCollector::construct());
            self.isolate.traced_handles().iterate_young_roots_with_old_hosts_for_testing(visitor.cast());
            rt::object!(SetUsizeAllocator, mut young_wrappers_after = visitor.get_wrappers());
            expect_ge_3!(
                Ptr::to(&mut young_wrappers_after.size()),
                Ptr::to(&mut self.young_wrappers_before.size()),
                c"young_wrappers_after.size()",
                c"young_wrappers_before_.size()",
                c"../../test/unittests/heap/cppgc-js/young-unified-heap-unittest.cc",
                122
            );
            expect_true!(includes(young_wrappers_after.begin(), young_wrappers_after.end(), self.expected_wrappers.begin_mut(), self.expected_wrappers.end_mut()), c"../../test/unittests/heap/cppgc-js/young-unified-heap-unittest.cc", c"std::includes(young_wrappers_after.begin(), young_wrappers_after.end(), expected_wrappers_.begin(), expected_wrappers_.end())", 126);
            expect_eq_2!(
                Ptr::to(&mut self.expected_wrappers.size()),
                Ptr::to(&mut young_wrappers_after.size().wrapping_sub(self.young_wrappers_before.size())),
                usize,
                usize,
                c"expected_wrappers_.size()",
                c"young_wrappers_after.size() - young_wrappers_before_.size()",
                c"../../test/unittests/heap/cppgc-js/young-unified-heap-unittest.cc",
                128
            );
        }
        self.young_wrappers_before.destroy();
        self.expected_wrappers.destroy();
    }
}

impl rt::Destroy for ExpectCppGCToV8GenerationalBarrierToFire {
    #[inline(always)]
    unsafe fn destroy(this: *mut ExpectCppGCToV8GenerationalBarrierToFire) {
        ExpectCppGCToV8GenerationalBarrierToFire::destroy(&*this)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ExpectCppGCToV8NoGenerationalBarrier {
    pub isolate: Ptr<isolate::Isolate>,
    pub young_wrappers_before: SetUsizeAllocator,
}

impl ExpectCppGCToV8NoGenerationalBarrier {
    #[inline]
    pub unsafe fn construct(&self, isolate: Ptr<Isolate>) {
        self.m().isolate = isolate.cast();
        self.young_wrappers_before.construct();
        rt::object!(visitor = YoungWrapperCollector::construct());
        self.isolate.traced_handles().iterate_young_roots_with_old_hosts_for_testing(visitor.cast());
        rt::object!(SetUsizeAllocator, t = visitor.get_wrappers());
        self.young_wrappers_before.assign_move(t);
    }

    #[inline]
    pub unsafe fn destroy(&self) {
        {
            rt::object!(visitor = YoungWrapperCollector::construct());
            self.isolate.traced_handles().iterate_young_roots_with_old_hosts_for_testing(visitor.cast());
            rt::object!(SetUsizeAllocator, mut young_wrappers_after = visitor.get_wrappers());
            rt::object!(AssertionResult, mut gtest_ar = EqHelper::compare_set::<usize, __tree_node<usize, usize>>(c"young_wrappers_before_".p(), c"young_wrappers_after".p(), self.young_wrappers_before.p(), young_wrappers_after.p()));
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/heap/cppgc-js/young-unified-heap-unittest.cc".p(),
                        152,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        self.young_wrappers_before.destroy();
    }
}

impl rt::Destroy for ExpectCppGCToV8NoGenerationalBarrier {
    #[inline(always)]
    unsafe fn destroy(this: *mut ExpectCppGCToV8NoGenerationalBarrier) {
        ExpectCppGCToV8NoGenerationalBarrier::destroy(&*this)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct YoungUnifiedHeapTest {
    pub base_with_unified_heap: UnifiedHeapTest,
    pub base_minor_ms_enabler: MinorMSEnabler,
}

rt::derives!(YoungUnifiedHeapTest, base_with_unified_heap: UnifiedHeapTest);

impl YoungUnifiedHeapTest {
    #[inline]
    pub unsafe fn destroy(&self) {
        UnifiedHeapTest::destroy(self);
        self.base_minor_ms_enabler.destroy();
    }

    #[inline]
    pub unsafe fn construct(&self) {
        self.m().base_minor_ms_enabler = MinorMSEnabler::new();
        UnifiedHeapTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(YOUNG_UNIFIED_HEAP_TEST_VTABLE));
        // Enable young generation flag and run GC. After the first run the heap
        // will enable minor GC.
        self.collect_garbage_without_embedder_stack(HeapSweepingType::Atomic);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct YoungUnifiedHeapTestVtable {
    pub destroy: unsafe fn(*mut YoungUnifiedHeapTest),
    pub delete: unsafe fn(*mut YoungUnifiedHeapTest),
    pub set_up: unsafe fn(*mut YoungUnifiedHeapTest),
    pub tear_down: unsafe fn(*mut YoungUnifiedHeapTest),
    pub test_body: unsafe fn(*mut YoungUnifiedHeapTest),
    pub setup: unsafe fn(*mut YoungUnifiedHeapTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static YOUNG_UNIFIED_HEAP_TEST_VTABLE: rt::Const<(rt::VTable<YoungUnifiedHeapTestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: YoungUnifiedHeapTestVtable {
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
pub struct YoungUnifiedHeapTestOnlyGCTest {
    pub base: YoungUnifiedHeapTest,
}

rt::derives!(YoungUnifiedHeapTestOnlyGCTest, base: YoungUnifiedHeapTest);

impl YoungUnifiedHeapTestOnlyGCTest {
    pub unsafe fn test_body(&self) { self.collect_young_garbage_with_embedder_stack(HeapSweepingType::Atomic); }
}

pub static TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_test_info() {
    *TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"YoungUnifiedHeapTest".p(), rt::zeroed!(allocator<i8>))).0),
            c"OnlyGC".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/heap/cppgc-js/young-unified-heap-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    171,
                ))
                .0,
            ),
            get_type_id_young_unified_heap_test(),
            SuiteApiResolver::<YoungUnifiedHeapTest>::get_set_up_case_or_suite(
                c"../../test/unittests/heap/cppgc-js/young-unified-heap-unittest.cc".p(),
                171,
            ),
            SuiteApiResolver::<YoungUnifiedHeapTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/heap/cppgc-js/young-unified-heap-unittest.cc".p(),
                171,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrYoungUnifiedHeapTestOnlyGCTest>(
                    TestFactoryImpl::<YoungUnifiedHeapTestOnlyGCTest>::new_young_unified_heap_test_only_gc_test(),
                ))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

impl YoungUnifiedHeapTestOnlyGCTest {
    #[inline]
    pub unsafe fn construct(&self) {
        YoungUnifiedHeapTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(YOUNG_UNIFIED_HEAP_TEST_ONLY_GC_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { YoungUnifiedHeapTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct YoungUnifiedHeapTestOnlyGCTestVtable {
    pub destroy: unsafe fn(*mut YoungUnifiedHeapTestOnlyGCTest),
    pub delete: unsafe fn(*mut YoungUnifiedHeapTestOnlyGCTest),
    pub set_up: unsafe fn(*mut YoungUnifiedHeapTestOnlyGCTest),
    pub tear_down: unsafe fn(*mut YoungUnifiedHeapTestOnlyGCTest),
    pub test_body: unsafe fn(*mut YoungUnifiedHeapTestOnlyGCTest),
    pub setup: unsafe fn(*mut YoungUnifiedHeapTestOnlyGCTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static YOUNG_UNIFIED_HEAP_TEST_ONLY_GC_TEST_VTABLE: rt::Const<(rt::VTable<YoungUnifiedHeapTestOnlyGCTestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: YoungUnifiedHeapTestOnlyGCTestVtable {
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
pub struct YoungUnifiedHeapTestCollectUnreachableCppGCObjectTest {
    pub base: YoungUnifiedHeapTest,
}

rt::derives!(YoungUnifiedHeapTestCollectUnreachableCppGCObjectTest, base: YoungUnifiedHeapTest);

impl YoungUnifiedHeapTestCollectUnreachableCppGCObjectTest {
    pub unsafe fn test_body(&self) {
        make_garbage_collected::<Wrappable>(self.allocation_handle());
        let api_object = WrapperHelper::create_wrapper(
            TestWithHeapInternalsAndContext::context_test_with_heap_internals(self),
            Ptr::null(),
            Ptr::null(),
        );
        expect_false!(
            api_object.base.is_empty(),
            c"../../test/unittests/heap/cppgc-js/young-unified-heap-unittest.cc",
            c"api_object.IsEmpty()",
            177
        );
        *DESTRUCTOR_CALLCOUNT.p().m() = 0;
        self.collect_young_garbage_without_embedder_stack(HeapSweepingType::Atomic);
        expect_eq_2!(
            Ptr::to(&mut 1),
            DESTRUCTOR_CALLCOUNT.p(),
            u32,
            usize,
            c"1u",
            c"Wrappable::destructor_callcount",
            c"../../test/unittests/heap/cppgc-js/young-unified-heap-unittest.cc",
            181
        );
    }
}

pub static YOUNG_UNIFIED_HEAP_TEST_COLLECT_UNREACHABLE_CPP_GC_OBJECT_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_young_unified_heap_test_collect_unreachable_cpp_gc_object_test_test_info() {
    *YOUNG_UNIFIED_HEAP_TEST_COLLECT_UNREACHABLE_CPP_GC_OBJECT_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"YoungUnifiedHeapTest".p(), rt::zeroed!(allocator<i8>))).0), c"CollectUnreachableCppGCObject".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/heap/cppgc-js/young-unified-heap-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 173)).0), get_type_id_young_unified_heap_test(), SuiteApiResolver::<YoungUnifiedHeapTest>::get_set_up_case_or_suite(c"../../test/unittests/heap/cppgc-js/young-unified-heap-unittest.cc".p(), 173), SuiteApiResolver::<YoungUnifiedHeapTest>::get_tear_down_case_or_suite(c"../../test/unittests/heap/cppgc-js/young-unified-heap-unittest.cc".p(), 173), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrYoungUnifiedHeapTestCollectUnreachableCppGCObjectTest>(TestFactoryImpl::<YoungUnifiedHeapTestCollectUnreachableCppGCObjectTest>::new_young_unified_heap_test_collect_unreachable_cpp_gc_object_test())).0).release().cast())
    };
}

impl YoungUnifiedHeapTestCollectUnreachableCppGCObjectTest {
    #[inline]
    pub unsafe fn construct(&self) {
        YoungUnifiedHeapTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(YOUNG_UNIFIED_HEAP_TEST_COLLECT_UNREACHABLE_CPP_GC_OBJECT_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { YoungUnifiedHeapTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct YoungUnifiedHeapTestCollectUnreachableCppGCObjectTestVtable {
    pub destroy: unsafe fn(*mut YoungUnifiedHeapTestCollectUnreachableCppGCObjectTest),
    pub delete: unsafe fn(*mut YoungUnifiedHeapTestCollectUnreachableCppGCObjectTest),
    pub set_up: unsafe fn(*mut YoungUnifiedHeapTestCollectUnreachableCppGCObjectTest),
    pub tear_down: unsafe fn(*mut YoungUnifiedHeapTestCollectUnreachableCppGCObjectTest),
    pub test_body: unsafe fn(*mut YoungUnifiedHeapTestCollectUnreachableCppGCObjectTest),
    pub setup:
        unsafe fn(*mut YoungUnifiedHeapTestCollectUnreachableCppGCObjectTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static YOUNG_UNIFIED_HEAP_TEST_COLLECT_UNREACHABLE_CPP_GC_OBJECT_TEST_VTABLE: rt::Const<(
    rt::VTable<YoungUnifiedHeapTestCollectUnreachableCppGCObjectTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: YoungUnifiedHeapTestCollectUnreachableCppGCObjectTestVtable {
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
pub struct YoungUnifiedHeapTestFindingV8ToCppGCReferenceTest {
    pub base: YoungUnifiedHeapTest,
}

rt::derives!(YoungUnifiedHeapTestFindingV8ToCppGCReferenceTest, base: YoungUnifiedHeapTest);

impl YoungUnifiedHeapTestFindingV8ToCppGCReferenceTest {
    pub unsafe fn test_body(&self) {
        let wrappable_object = make_garbage_collected::<Wrappable>(self.allocation_handle());
        let api_object = WrapperHelper::create_wrapper(
            TestWithHeapInternalsAndContext::context_test_with_heap_internals(self),
            wrappable_object.cast(),
            Ptr::null(),
        );
        expect_false!(
            api_object.base.is_empty(),
            c"../../test/unittests/heap/cppgc-js/young-unified-heap-unittest.cc",
            c"api_object.IsEmpty()",
            189
        );
        // With direct locals, api_object may be invalid after a stackless GC.
        let handle_api_object = Utils::open_indirect_handle_object(api_object.deref());
        *DESTRUCTOR_CALLCOUNT.p().m() = 0;
        self.collect_young_garbage_without_embedder_stack(HeapSweepingType::Atomic);
        expect_eq!(
            Ptr::to(&mut 0),
            DESTRUCTOR_CALLCOUNT.p(),
            u32,
            usize,
            c"0u",
            c"Wrappable::destructor_callcount",
            c"../../test/unittests/heap/cppgc-js/young-unified-heap-unittest.cc",
            195
        );
        WrapperHelper::reset_wrappable_connection(
            WithIsolateMixin::<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>::v8_isolate(self),
            Utils::to_local::<JSReceiver, _, Object>(handle_api_object),
        );
        self.collect_garbage_without_embedder_stack(HeapSweepingType::Atomic);
        expect_eq_2!(
            Ptr::to(&mut 1),
            DESTRUCTOR_CALLCOUNT.p(),
            u32,
            usize,
            c"1u",
            c"Wrappable::destructor_callcount",
            c"../../test/unittests/heap/cppgc-js/young-unified-heap-unittest.cc",
            200
        );
    }
}

pub static YOUNG_UNIFIED_HEAP_TEST_FINDING_V8_TO_CPP_GC_REFERENCE_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_young_unified_heap_test_finding_v8_to_cpp_gc_reference_test_test_info() {
    *YOUNG_UNIFIED_HEAP_TEST_FINDING_V8_TO_CPP_GC_REFERENCE_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"YoungUnifiedHeapTest".p(), rt::zeroed!(allocator<i8>))).0), c"FindingV8ToCppGCReference".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/heap/cppgc-js/young-unified-heap-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 184)).0), get_type_id_young_unified_heap_test(), SuiteApiResolver::<YoungUnifiedHeapTest>::get_set_up_case_or_suite(c"../../test/unittests/heap/cppgc-js/young-unified-heap-unittest.cc".p(), 184), SuiteApiResolver::<YoungUnifiedHeapTest>::get_tear_down_case_or_suite(c"../../test/unittests/heap/cppgc-js/young-unified-heap-unittest.cc".p(), 184), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrYoungUnifiedHeapTestFindingV8ToCppGCReferenceTest>(TestFactoryImpl::<YoungUnifiedHeapTestFindingV8ToCppGCReferenceTest>::new_young_unified_heap_test_finding_v8_to_cpp_gc_reference_test())).0).release().cast())
    };
}

impl YoungUnifiedHeapTestFindingV8ToCppGCReferenceTest {
    #[inline]
    pub unsafe fn construct(&self) {
        YoungUnifiedHeapTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(YOUNG_UNIFIED_HEAP_TEST_FINDING_V8_TO_CPP_GC_REFERENCE_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { YoungUnifiedHeapTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct YoungUnifiedHeapTestFindingV8ToCppGCReferenceTestVtable {
    pub destroy: unsafe fn(*mut YoungUnifiedHeapTestFindingV8ToCppGCReferenceTest),
    pub delete: unsafe fn(*mut YoungUnifiedHeapTestFindingV8ToCppGCReferenceTest),
    pub set_up: unsafe fn(*mut YoungUnifiedHeapTestFindingV8ToCppGCReferenceTest),
    pub tear_down: unsafe fn(*mut YoungUnifiedHeapTestFindingV8ToCppGCReferenceTest),
    pub test_body: unsafe fn(*mut YoungUnifiedHeapTestFindingV8ToCppGCReferenceTest),
    pub setup: unsafe fn(*mut YoungUnifiedHeapTestFindingV8ToCppGCReferenceTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static YOUNG_UNIFIED_HEAP_TEST_FINDING_V8_TO_CPP_GC_REFERENCE_TEST_VTABLE: rt::Const<(
    rt::VTable<YoungUnifiedHeapTestFindingV8ToCppGCReferenceTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: YoungUnifiedHeapTestFindingV8ToCppGCReferenceTestVtable {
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
pub struct YoungUnifiedHeapTestFindingCppGCToV8ReferenceTest {
    pub base: YoungUnifiedHeapTest,
}

rt::derives!(YoungUnifiedHeapTestFindingCppGCToV8ReferenceTest, base: YoungUnifiedHeapTest);

impl YoungUnifiedHeapTestFindingCppGCToV8ReferenceTest {
    pub unsafe fn test_body(&self) {
        let wrappable_object = make_garbage_collected::<Wrappable>(self.allocation_handle());
        {
            let _inner_handle_scope = rt::scoped(HandleScope::new(WithIsolateMixin::<
                WithCppHeap<TestWithPlatform>,
                { CountersMode::NoCounters as u32 },
            >::v8_isolate(self)));
            let local = Object::make(WithIsolateMixin::<
                WithCppHeap<TestWithPlatform>,
                { CountersMode::NoCounters as u32 },
            >::v8_isolate(self));
            expect_true!(
                local.is_object(),
                c"../../test/unittests/heap/cppgc-js/young-unified-heap-unittest.cc",
                c"local->IsObject()",
                210
            );
            wrappable_object.set_wrapper(
                WithIsolateMixin::<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>::v8_isolate(
                    self,
                ),
                local,
            );
        }
        self.collect_young_garbage_with_embedder_stack(HeapSweepingType::Atomic);
        let local = wrappable_object
            .wrapper()
            .get(WithIsolateMixin::<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>::v8_isolate(
                self,
            ));
        expect_true_2!(
            local.is_object(),
            c"../../test/unittests/heap/cppgc-js/young-unified-heap-unittest.cc",
            c"local->IsObject()",
            216
        );
    }
}

pub static YOUNG_UNIFIED_HEAP_TEST_FINDING_CPP_GC_TO_V8_REFERENCE_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_young_unified_heap_test_finding_cpp_gc_to_v8_reference_test_test_info() {
    *YOUNG_UNIFIED_HEAP_TEST_FINDING_CPP_GC_TO_V8_REFERENCE_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"YoungUnifiedHeapTest".p(), rt::zeroed!(allocator<i8>))).0), c"FindingCppGCToV8Reference".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/heap/cppgc-js/young-unified-heap-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 203)).0), get_type_id_young_unified_heap_test(), SuiteApiResolver::<YoungUnifiedHeapTest>::get_set_up_case_or_suite(c"../../test/unittests/heap/cppgc-js/young-unified-heap-unittest.cc".p(), 203), SuiteApiResolver::<YoungUnifiedHeapTest>::get_tear_down_case_or_suite(c"../../test/unittests/heap/cppgc-js/young-unified-heap-unittest.cc".p(), 203), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrYoungUnifiedHeapTestFindingCppGCToV8ReferenceTest>(TestFactoryImpl::<YoungUnifiedHeapTestFindingCppGCToV8ReferenceTest>::new_young_unified_heap_test_finding_cpp_gc_to_v8_reference_test())).0).release().cast())
    };
}

impl YoungUnifiedHeapTestFindingCppGCToV8ReferenceTest {
    #[inline]
    pub unsafe fn construct(&self) {
        YoungUnifiedHeapTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(YOUNG_UNIFIED_HEAP_TEST_FINDING_CPP_GC_TO_V8_REFERENCE_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { YoungUnifiedHeapTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct YoungUnifiedHeapTestFindingCppGCToV8ReferenceTestVtable {
    pub destroy: unsafe fn(*mut YoungUnifiedHeapTestFindingCppGCToV8ReferenceTest),
    pub delete: unsafe fn(*mut YoungUnifiedHeapTestFindingCppGCToV8ReferenceTest),
    pub set_up: unsafe fn(*mut YoungUnifiedHeapTestFindingCppGCToV8ReferenceTest),
    pub tear_down: unsafe fn(*mut YoungUnifiedHeapTestFindingCppGCToV8ReferenceTest),
    pub test_body: unsafe fn(*mut YoungUnifiedHeapTestFindingCppGCToV8ReferenceTest),
    pub setup: unsafe fn(*mut YoungUnifiedHeapTestFindingCppGCToV8ReferenceTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static YOUNG_UNIFIED_HEAP_TEST_FINDING_CPP_GC_TO_V8_REFERENCE_TEST_VTABLE: rt::Const<(
    rt::VTable<YoungUnifiedHeapTestFindingCppGCToV8ReferenceTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: YoungUnifiedHeapTestFindingCppGCToV8ReferenceTestVtable {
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
pub struct YoungUnifiedHeapTestGenerationalBarrierV8ToCppGCReferenceTest {
    pub base: YoungUnifiedHeapTest,
}

rt::derives!(YoungUnifiedHeapTestGenerationalBarrierV8ToCppGCReferenceTest, base: YoungUnifiedHeapTest);

impl YoungUnifiedHeapTestGenerationalBarrierV8ToCppGCReferenceTest {
    pub unsafe fn test_body(&self) {
        if FlagValues::SINGLE_GENERATION.to_value() {
            return;
        }
        rt::object!(no_incremental_marking = FlagScope::<bool>::construct(V8_FLAGS.p().incremental_marking.p(), false));
        let api_object = WrapperHelper::create_wrapper(
            TestWithHeapInternalsAndContext::context_test_with_heap_internals(self),
            Ptr::null(),
            Ptr::null(),
        );
        // With direct locals, api_object may be invalid after a stackless GC.
        let handle_api_object = Utils::open_indirect_handle_object(api_object.deref());
        expect_true!(
            HeapLayout::in_young_generation_heap_object(handle_api_object.deref().base),
            c"../../test/unittests/heap/cppgc-js/young-unified-heap-unittest.cc",
            c"HeapLayout::InYoungGeneration(*handle_api_object)",
            229
        );
        TestWithHeapInternals::invoke_memory_reducing_major_gcs(self);
        expect_eq!(
            Ptr::to(&mut 0),
            DESTRUCTOR_CALLCOUNT.p(),
            u32,
            usize,
            c"0u",
            c"Wrappable::destructor_callcount",
            c"../../test/unittests/heap/cppgc-js/young-unified-heap-unittest.cc",
            231
        );
        expect_false!(
            HeapLayout::in_young_generation_heap_object(handle_api_object.deref().base),
            c"../../test/unittests/heap/cppgc-js/young-unified-heap-unittest.cc",
            c"HeapLayout::InYoungGeneration(*handle_api_object)",
            232
        );
        let wrappable = make_garbage_collected::<Wrappable>(self.allocation_handle());
        WrapperHelper::set_wrappable_connection(
            WithIsolateMixin::<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>::v8_isolate(self),
            Utils::to_local::<JSReceiver, _, Object>(handle_api_object),
            wrappable.cast(),
        );
        *DESTRUCTOR_CALLCOUNT.p().m() = 0;
        self.collect_young_garbage_without_embedder_stack(HeapSweepingType::Atomic);
        expect_eq_2!(
            Ptr::to(&mut 0),
            DESTRUCTOR_CALLCOUNT.p(),
            u32,
            usize,
            c"0u",
            c"Wrappable::destructor_callcount",
            c"../../test/unittests/heap/cppgc-js/young-unified-heap-unittest.cc",
            240
        );
    }
}

pub static YOUNG_UNIFIED_HEAP_TEST_GENERATIONAL_BARRIER_V8_TO_CPP_GC_REFERENCE_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_young_unified_heap_test_generational_barrier_v8_to_cpp_gc_reference_test_test_info() {
    *YOUNG_UNIFIED_HEAP_TEST_GENERATIONAL_BARRIER_V8_TO_CPP_GC_REFERENCE_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"YoungUnifiedHeapTest".p(), rt::zeroed!(allocator<i8>))).0), c"GenerationalBarrierV8ToCppGCReference".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/heap/cppgc-js/young-unified-heap-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 219)).0), get_type_id_young_unified_heap_test(), SuiteApiResolver::<YoungUnifiedHeapTest>::get_set_up_case_or_suite(c"../../test/unittests/heap/cppgc-js/young-unified-heap-unittest.cc".p(), 219), SuiteApiResolver::<YoungUnifiedHeapTest>::get_tear_down_case_or_suite(c"../../test/unittests/heap/cppgc-js/young-unified-heap-unittest.cc".p(), 219), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrYoungUnifiedHeapTestGenerationalBarrierV8ToCppGCReferenceTest>(TestFactoryImpl::<YoungUnifiedHeapTestGenerationalBarrierV8ToCppGCReferenceTest>::new_young_unified_heap_test_generational_barrier_v8_to_cpp_gc_reference_test())).0).release().cast())
    };
}

impl YoungUnifiedHeapTestGenerationalBarrierV8ToCppGCReferenceTest {
    #[inline]
    pub unsafe fn construct(&self) {
        YoungUnifiedHeapTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(YOUNG_UNIFIED_HEAP_TEST_GENERATIONAL_BARRIER_V8_TO_CPP_GC_REFERENCE_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { YoungUnifiedHeapTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct YoungUnifiedHeapTestGenerationalBarrierV8ToCppGCReferenceTestVtable {
    pub destroy: unsafe fn(*mut YoungUnifiedHeapTestGenerationalBarrierV8ToCppGCReferenceTest),
    pub delete: unsafe fn(*mut YoungUnifiedHeapTestGenerationalBarrierV8ToCppGCReferenceTest),
    pub set_up: unsafe fn(*mut YoungUnifiedHeapTestGenerationalBarrierV8ToCppGCReferenceTest),
    pub tear_down: unsafe fn(*mut YoungUnifiedHeapTestGenerationalBarrierV8ToCppGCReferenceTest),
    pub test_body: unsafe fn(*mut YoungUnifiedHeapTestGenerationalBarrierV8ToCppGCReferenceTest),
    pub setup: unsafe fn(
        *mut YoungUnifiedHeapTestGenerationalBarrierV8ToCppGCReferenceTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static YOUNG_UNIFIED_HEAP_TEST_GENERATIONAL_BARRIER_V8_TO_CPP_GC_REFERENCE_TEST_VTABLE: rt::Const<(
    rt::VTable<YoungUnifiedHeapTestGenerationalBarrierV8ToCppGCReferenceTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: YoungUnifiedHeapTestGenerationalBarrierV8ToCppGCReferenceTestVtable {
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
pub struct YoungUnifiedHeapTestGenerationalBarrierCppGCToV8NoInitializingStoreBarrierTest {
    pub base: YoungUnifiedHeapTest,
}

rt::derives!(YoungUnifiedHeapTestGenerationalBarrierCppGCToV8NoInitializingStoreBarrierTest, base: YoungUnifiedHeapTest);

impl YoungUnifiedHeapTestGenerationalBarrierCppGCToV8NoInitializingStoreBarrierTest {
    pub unsafe fn test_body(&self) {
        if FlagValues::SINGLE_GENERATION.to_value() {
            return;
        }
        rt::object!(no_incremental_marking = FlagScope::<bool>::construct(V8_FLAGS.p().incremental_marking.p(), false));
        let mut local = Object::make(WithIsolateMixin::<
            WithCppHeap<TestWithPlatform>,
            { CountersMode::NoCounters as u32 },
        >::v8_isolate(self));
        rt::object!(
            expect_no_barrier = ExpectCppGCToV8NoGenerationalBarrier::construct(WithIsolateMixin::<
                WithCppHeap<TestWithPlatform>,
                { CountersMode::NoCounters as u32 },
            >::v8_isolate(self))
        );
        let wrappable = make_garbage_collected_allocation_handle::<Wrappable, _, _, _, _>(
            self.allocation_handle(),
            Ptr::to(
                &mut WithIsolateMixin::<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>::v8_isolate(
                    self,
                ),
            ),
            local.p(),
        );
        make_garbage_collected_4::<Wrappable, Ptr<Wrappable>, _>(self.allocation_handle(), wrappable);
        make_garbage_collected_4::<Wrappable, Wrappable, _>(self.allocation_handle(), wrappable);
    }
}

pub static YOUNG_UNIFIED_HEAP_TEST_GENERATIONAL_BARRIER_CPP_GC_TO_V8_NO_INITIALIZING_STORE_BARRIER_TEST_TEST_INFO:
    rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_young_unified_heap_test_generational_barrier_cpp_gc_to_v8_no_initializing_store_barrier_test_test_info()
 {
    *YOUNG_UNIFIED_HEAP_TEST_GENERATIONAL_BARRIER_CPP_GC_TO_V8_NO_INITIALIZING_STORE_BARRIER_TEST_TEST_INFO
        .start()
        .m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"YoungUnifiedHeapTest".p(), rt::zeroed!(allocator<i8>))).0), c"GenerationalBarrierCppGCToV8NoInitializingStoreBarrier".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/heap/cppgc-js/young-unified-heap-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 244)).0), get_type_id_young_unified_heap_test(), SuiteApiResolver::<YoungUnifiedHeapTest>::get_set_up_case_or_suite(c"../../test/unittests/heap/cppgc-js/young-unified-heap-unittest.cc".p(), 244), SuiteApiResolver::<YoungUnifiedHeapTest>::get_tear_down_case_or_suite(c"../../test/unittests/heap/cppgc-js/young-unified-heap-unittest.cc".p(), 244), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrYoungUnifiedHeapTestGenerationalBarrierCppGCToV8NoInitializingStoreBarrierTest>(TestFactoryImpl::<YoungUnifiedHeapTestGenerationalBarrierCppGCToV8NoInitializingStoreBarrierTest>::new_young_unified_heap_test_generational_barrier_cpp_gc_to_v8_no_initializing_store_barrier_test())).0).release().cast())
    };
}

impl YoungUnifiedHeapTestGenerationalBarrierCppGCToV8NoInitializingStoreBarrierTest {
    #[inline]
    pub unsafe fn construct(&self) {
        YoungUnifiedHeapTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(
            YOUNG_UNIFIED_HEAP_TEST_GENERATIONAL_BARRIER_CPP_GC_TO_V8_NO_INITIALIZING_STORE_BARRIER_TEST_VTABLE
        ));
    }

    #[inline]
    pub unsafe fn destroy(&self) { YoungUnifiedHeapTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct YoungUnifiedHeapTestGenerationalBarrierCppGCToV8NoInitializingStoreBarrierTestVtable {
    pub destroy: unsafe fn(*mut YoungUnifiedHeapTestGenerationalBarrierCppGCToV8NoInitializingStoreBarrierTest),
    pub delete: unsafe fn(*mut YoungUnifiedHeapTestGenerationalBarrierCppGCToV8NoInitializingStoreBarrierTest),
    pub set_up: unsafe fn(*mut YoungUnifiedHeapTestGenerationalBarrierCppGCToV8NoInitializingStoreBarrierTest),
    pub tear_down: unsafe fn(*mut YoungUnifiedHeapTestGenerationalBarrierCppGCToV8NoInitializingStoreBarrierTest),
    pub test_body: unsafe fn(*mut YoungUnifiedHeapTestGenerationalBarrierCppGCToV8NoInitializingStoreBarrierTest),
    pub setup: unsafe fn(
        *mut YoungUnifiedHeapTestGenerationalBarrierCppGCToV8NoInitializingStoreBarrierTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static YOUNG_UNIFIED_HEAP_TEST_GENERATIONAL_BARRIER_CPP_GC_TO_V8_NO_INITIALIZING_STORE_BARRIER_TEST_VTABLE:
    rt::Const<(rt::VTable<YoungUnifiedHeapTestGenerationalBarrierCppGCToV8NoInitializingStoreBarrierTestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: YoungUnifiedHeapTestGenerationalBarrierCppGCToV8NoInitializingStoreBarrierTestVtable {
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
pub struct YoungUnifiedHeapTestGenerationalBarrierCppGCToV8ReferenceResetTest {
    pub base: YoungUnifiedHeapTest,
}

rt::derives!(YoungUnifiedHeapTestGenerationalBarrierCppGCToV8ReferenceResetTest, base: YoungUnifiedHeapTest);

impl YoungUnifiedHeapTestGenerationalBarrierCppGCToV8ReferenceResetTest {
    pub unsafe fn test_body(&self) {
        if FlagValues::SINGLE_GENERATION.to_value() {
            return;
        }
        rt::object!(no_incremental_marking = FlagScope::<bool>::construct(V8_FLAGS.p().incremental_marking.p(), false));
        rt::object!(
            wrappable_object = BasicPersistent::<Wrappable, StrongPersistentPolicy>::construct_wrappable(
                make_garbage_collected::<Wrappable>(self.allocation_handle()),
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_31_VALUE.p() })
            )
        );
        expect_true!(
            is_heap_object_young(wrappable_object.get().cast()),
            c"../../test/unittests/heap/cppgc-js/young-unified-heap-unittest.cc",
            c"IsHeapObjectYoung(wrappable_object.Get())",
            272
        );
        TestWithHeapInternals::invoke_memory_reducing_major_gcs(self);
        expect_eq!(
            Ptr::to(&mut 0),
            DESTRUCTOR_CALLCOUNT.p(),
            u32,
            usize,
            c"0u",
            c"Wrappable::destructor_callcount",
            c"../../test/unittests/heap/cppgc-js/young-unified-heap-unittest.cc",
            274
        );
        expect_true!(
            is_heap_object_old(wrappable_object.get().cast()),
            c"../../test/unittests/heap/cppgc-js/young-unified-heap-unittest.cc",
            c"IsHeapObjectOld(wrappable_object.Get())",
            275
        );
        {
            let _inner_handle_scope = rt::scoped(HandleScope::new(WithIsolateMixin::<
                WithCppHeap<TestWithPlatform>,
                { CountersMode::NoCounters as u32 },
            >::v8_isolate(self)));
            let local = Object::make(WithIsolateMixin::<
                WithCppHeap<TestWithPlatform>,
                { CountersMode::NoCounters as u32 },
            >::v8_isolate(self));
            expect_true!(
                local.is_object(),
                c"../../test/unittests/heap/cppgc-js/young-unified-heap-unittest.cc",
                c"local->IsObject()",
                280
            );
            rt::object!(
                expect_barrier = ExpectCppGCToV8GenerationalBarrierToFire::construct(
                    WithIsolateMixin::<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>::v8_isolate(
                        self
                    ),
                    initializer_list::of(&[ValueHelper::value_as_address(local.deref())])
                )
            );
            wrappable_object.set_wrapper(
                WithIsolateMixin::<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>::v8_isolate(
                    self,
                ),
                local,
            );
        }
        self.collect_young_garbage_without_embedder_stack(HeapSweepingType::Atomic);
        let local = wrappable_object
            .wrapper()
            .get(WithIsolateMixin::<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>::v8_isolate(
                self,
            ));
        expect_true_2!(
            local.is_object(),
            c"../../test/unittests/heap/cppgc-js/young-unified-heap-unittest.cc",
            c"local->IsObject()",
            290
        );
    }
}

pub static YOUNG_UNIFIED_HEAP_TEST_GENERATIONAL_BARRIER_CPP_GC_TO_V8_REFERENCE_RESET_TEST_TEST_INFO: rt::Late<
    Ptr<TestInfo>,
> = rt::Late::zeroed();

pub unsafe fn start_young_unified_heap_test_generational_barrier_cpp_gc_to_v8_reference_reset_test_test_info() {
    *YOUNG_UNIFIED_HEAP_TEST_GENERATIONAL_BARRIER_CPP_GC_TO_V8_REFERENCE_RESET_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"YoungUnifiedHeapTest".p(), rt::zeroed!(allocator<i8>))).0), c"GenerationalBarrierCppGCToV8ReferenceReset".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/heap/cppgc-js/young-unified-heap-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 264)).0), get_type_id_young_unified_heap_test(), SuiteApiResolver::<YoungUnifiedHeapTest>::get_set_up_case_or_suite(c"../../test/unittests/heap/cppgc-js/young-unified-heap-unittest.cc".p(), 264), SuiteApiResolver::<YoungUnifiedHeapTest>::get_tear_down_case_or_suite(c"../../test/unittests/heap/cppgc-js/young-unified-heap-unittest.cc".p(), 264), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrYoungUnifiedHeapTestGenerationalBarrierCppGCToV8ReferenceResetTest>(TestFactoryImpl::<YoungUnifiedHeapTestGenerationalBarrierCppGCToV8ReferenceResetTest>::new_young_unified_heap_test_generational_barrier_cpp_gc_to_v8_reference_reset_test())).0).release().cast())
    };
}

impl YoungUnifiedHeapTestGenerationalBarrierCppGCToV8ReferenceResetTest {
    #[inline]
    pub unsafe fn construct(&self) {
        YoungUnifiedHeapTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(YOUNG_UNIFIED_HEAP_TEST_GENERATIONAL_BARRIER_CPP_GC_TO_V8_REFERENCE_RESET_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { YoungUnifiedHeapTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct YoungUnifiedHeapTestGenerationalBarrierCppGCToV8ReferenceResetTestVtable {
    pub destroy: unsafe fn(*mut YoungUnifiedHeapTestGenerationalBarrierCppGCToV8ReferenceResetTest),
    pub delete: unsafe fn(*mut YoungUnifiedHeapTestGenerationalBarrierCppGCToV8ReferenceResetTest),
    pub set_up: unsafe fn(*mut YoungUnifiedHeapTestGenerationalBarrierCppGCToV8ReferenceResetTest),
    pub tear_down: unsafe fn(*mut YoungUnifiedHeapTestGenerationalBarrierCppGCToV8ReferenceResetTest),
    pub test_body: unsafe fn(*mut YoungUnifiedHeapTestGenerationalBarrierCppGCToV8ReferenceResetTest),
    pub setup: unsafe fn(
        *mut YoungUnifiedHeapTestGenerationalBarrierCppGCToV8ReferenceResetTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static YOUNG_UNIFIED_HEAP_TEST_GENERATIONAL_BARRIER_CPP_GC_TO_V8_REFERENCE_RESET_TEST_VTABLE: rt::Const<(
    rt::VTable<YoungUnifiedHeapTestGenerationalBarrierCppGCToV8ReferenceResetTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: YoungUnifiedHeapTestGenerationalBarrierCppGCToV8ReferenceResetTestVtable {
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
pub struct YoungUnifiedHeapTestGenerationalBarrierCppGCToV8ReferenceCopyTest {
    pub base: YoungUnifiedHeapTest,
}

rt::derives!(YoungUnifiedHeapTestGenerationalBarrierCppGCToV8ReferenceCopyTest, base: YoungUnifiedHeapTest);

impl YoungUnifiedHeapTestGenerationalBarrierCppGCToV8ReferenceCopyTest {
    pub unsafe fn test_body(&self) {
        if FlagValues::SINGLE_GENERATION.to_value() {
            return;
        }
        rt::object!(no_incremental_marking = FlagScope::<bool>::construct(V8_FLAGS.p().incremental_marking.p(), false));
        rt::object!(
            wrappable_object = BasicPersistent::<Wrappable, StrongPersistentPolicy>::construct_wrappable(
                make_garbage_collected::<Wrappable>(self.allocation_handle()),
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_404_VALUE.p() })
            )
        );
        expect_true!(
            is_heap_object_young(wrappable_object.get().cast()),
            c"../../test/unittests/heap/cppgc-js/young-unified-heap-unittest.cc",
            c"IsHeapObjectYoung(wrappable_object.Get())",
            301
        );
        TestWithHeapInternals::invoke_memory_reducing_major_gcs(self);
        expect_eq!(
            Ptr::to(&mut 0),
            DESTRUCTOR_CALLCOUNT.p(),
            u32,
            usize,
            c"0u",
            c"Wrappable::destructor_callcount",
            c"../../test/unittests/heap/cppgc-js/young-unified-heap-unittest.cc",
            303
        );
        expect_true!(
            is_heap_object_old(wrappable_object.get().cast()),
            c"../../test/unittests/heap/cppgc-js/young-unified-heap-unittest.cc",
            c"IsHeapObjectOld(wrappable_object.Get())",
            304
        );
        {
            let _inner_handle_scope = rt::scoped(HandleScope::new(WithIsolateMixin::<
                WithCppHeap<TestWithPlatform>,
                { CountersMode::NoCounters as u32 },
            >::v8_isolate(self)));
            let local = Object::make(WithIsolateMixin::<
                WithCppHeap<TestWithPlatform>,
                { CountersMode::NoCounters as u32 },
            >::v8_isolate(self));
            expect_true!(
                local.is_object(),
                c"../../test/unittests/heap/cppgc-js/young-unified-heap-unittest.cc",
                c"local->IsObject()",
                309
            );
            let another_wrappable_object: Ptr<Wrappable>;
            {
                // Assign to young host and expect no barrier.
                rt::object!(
                    expect_no_barrier =
                        ExpectCppGCToV8NoGenerationalBarrier::construct(WithIsolateMixin::<
                            WithCppHeap<TestWithPlatform>,
                            { CountersMode::NoCounters as u32 },
                        >::v8_isolate(self))
                );
                another_wrappable_object = make_garbage_collected::<Wrappable>(self.allocation_handle());
                another_wrappable_object.set_wrapper(
                    WithIsolateMixin::<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>::v8_isolate(
                        self,
                    ),
                    local,
                );
            }
            // Assign to old object using TracedReference::operator= and expect
            // the barrier to trigger.
            rt::object!(
                expect_barrier = ExpectCppGCToV8GenerationalBarrierToFire::construct(
                    WithIsolateMixin::<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>::v8_isolate(
                        self
                    ),
                    initializer_list::of(&[ValueHelper::value_as_address(local.deref())])
                )
            );
            (*wrappable_object).deref().assign(another_wrappable_object);
        }
        self.collect_young_garbage_without_embedder_stack(HeapSweepingType::Atomic);
        let local = wrappable_object
            .wrapper()
            .get(WithIsolateMixin::<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>::v8_isolate(
                self,
            ));
        expect_true_2!(
            local.is_object(),
            c"../../test/unittests/heap/cppgc-js/young-unified-heap-unittest.cc",
            c"local->IsObject()",
            330
        );
    }
}

pub static YOUNG_UNIFIED_HEAP_TEST_GENERATIONAL_BARRIER_CPP_GC_TO_V8_REFERENCE_COPY_TEST_TEST_INFO: rt::Late<
    Ptr<TestInfo>,
> = rt::Late::zeroed();

pub unsafe fn start_young_unified_heap_test_generational_barrier_cpp_gc_to_v8_reference_copy_test_test_info() {
    *YOUNG_UNIFIED_HEAP_TEST_GENERATIONAL_BARRIER_CPP_GC_TO_V8_REFERENCE_COPY_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"YoungUnifiedHeapTest".p(), rt::zeroed!(allocator<i8>))).0), c"GenerationalBarrierCppGCToV8ReferenceCopy".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/heap/cppgc-js/young-unified-heap-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 293)).0), get_type_id_young_unified_heap_test(), SuiteApiResolver::<YoungUnifiedHeapTest>::get_set_up_case_or_suite(c"../../test/unittests/heap/cppgc-js/young-unified-heap-unittest.cc".p(), 293), SuiteApiResolver::<YoungUnifiedHeapTest>::get_tear_down_case_or_suite(c"../../test/unittests/heap/cppgc-js/young-unified-heap-unittest.cc".p(), 293), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrYoungUnifiedHeapTestGenerationalBarrierCppGCToV8ReferenceCopyTest>(TestFactoryImpl::<YoungUnifiedHeapTestGenerationalBarrierCppGCToV8ReferenceCopyTest>::new_young_unified_heap_test_generational_barrier_cpp_gc_to_v8_reference_copy_test())).0).release().cast())
    };
}

impl YoungUnifiedHeapTestGenerationalBarrierCppGCToV8ReferenceCopyTest {
    #[inline]
    pub unsafe fn construct(&self) {
        YoungUnifiedHeapTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(YOUNG_UNIFIED_HEAP_TEST_GENERATIONAL_BARRIER_CPP_GC_TO_V8_REFERENCE_COPY_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { YoungUnifiedHeapTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct YoungUnifiedHeapTestGenerationalBarrierCppGCToV8ReferenceCopyTestVtable {
    pub destroy: unsafe fn(*mut YoungUnifiedHeapTestGenerationalBarrierCppGCToV8ReferenceCopyTest),
    pub delete: unsafe fn(*mut YoungUnifiedHeapTestGenerationalBarrierCppGCToV8ReferenceCopyTest),
    pub set_up: unsafe fn(*mut YoungUnifiedHeapTestGenerationalBarrierCppGCToV8ReferenceCopyTest),
    pub tear_down: unsafe fn(*mut YoungUnifiedHeapTestGenerationalBarrierCppGCToV8ReferenceCopyTest),
    pub test_body: unsafe fn(*mut YoungUnifiedHeapTestGenerationalBarrierCppGCToV8ReferenceCopyTest),
    pub setup: unsafe fn(
        *mut YoungUnifiedHeapTestGenerationalBarrierCppGCToV8ReferenceCopyTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static YOUNG_UNIFIED_HEAP_TEST_GENERATIONAL_BARRIER_CPP_GC_TO_V8_REFERENCE_COPY_TEST_VTABLE: rt::Const<(
    rt::VTable<YoungUnifiedHeapTestGenerationalBarrierCppGCToV8ReferenceCopyTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: YoungUnifiedHeapTestGenerationalBarrierCppGCToV8ReferenceCopyTestVtable {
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
pub struct YoungUnifiedHeapTestGenerationalBarrierCppGCToV8ReferenceMoveTest {
    pub base: YoungUnifiedHeapTest,
}

rt::derives!(YoungUnifiedHeapTestGenerationalBarrierCppGCToV8ReferenceMoveTest, base: YoungUnifiedHeapTest);

impl YoungUnifiedHeapTestGenerationalBarrierCppGCToV8ReferenceMoveTest {
    pub unsafe fn test_body(&self) {
        if FlagValues::SINGLE_GENERATION.to_value() {
            return;
        }
        rt::object!(no_incremental_marking = FlagScope::<bool>::construct(V8_FLAGS.p().incremental_marking.p(), false));
        rt::object!(
            wrappable_object = BasicPersistent::<Wrappable, StrongPersistentPolicy>::construct_wrappable(
                make_garbage_collected::<Wrappable>(self.allocation_handle()),
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_178_VALUE.p() })
            )
        );
        expect_true!(
            is_heap_object_young(wrappable_object.get().cast()),
            c"../../test/unittests/heap/cppgc-js/young-unified-heap-unittest.cc",
            c"IsHeapObjectYoung(wrappable_object.Get())",
            341
        );
        TestWithHeapInternals::invoke_memory_reducing_major_gcs(self);
        expect_eq!(
            Ptr::to(&mut 0),
            DESTRUCTOR_CALLCOUNT.p(),
            u32,
            usize,
            c"0u",
            c"Wrappable::destructor_callcount",
            c"../../test/unittests/heap/cppgc-js/young-unified-heap-unittest.cc",
            343
        );
        expect_true!(
            is_heap_object_old(wrappable_object.get().cast()),
            c"../../test/unittests/heap/cppgc-js/young-unified-heap-unittest.cc",
            c"IsHeapObjectOld(wrappable_object.Get())",
            344
        );
        {
            let _inner_handle_scope = rt::scoped(HandleScope::new(WithIsolateMixin::<
                WithCppHeap<TestWithPlatform>,
                { CountersMode::NoCounters as u32 },
            >::v8_isolate(self)));
            let local = Object::make(WithIsolateMixin::<
                WithCppHeap<TestWithPlatform>,
                { CountersMode::NoCounters as u32 },
            >::v8_isolate(self));
            expect_true!(
                local.is_object(),
                c"../../test/unittests/heap/cppgc-js/young-unified-heap-unittest.cc",
                c"local->IsObject()",
                349
            );
            let another_wrappable_object: Ptr<Wrappable>;
            {
                // Assign to young host and expect no barrier.
                rt::object!(
                    expect_no_barrier =
                        ExpectCppGCToV8NoGenerationalBarrier::construct(WithIsolateMixin::<
                            WithCppHeap<TestWithPlatform>,
                            { CountersMode::NoCounters as u32 },
                        >::v8_isolate(self))
                );
                another_wrappable_object = make_garbage_collected::<Wrappable>(self.allocation_handle());
                another_wrappable_object.set_wrapper(
                    WithIsolateMixin::<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>::v8_isolate(
                        self,
                    ),
                    local,
                );
            }
            // Assign to old object using TracedReference::operator= and expect
            // the barrier to trigger.
            rt::object!(
                expect_barrier = ExpectCppGCToV8GenerationalBarrierToFire::construct(
                    WithIsolateMixin::<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>::v8_isolate(
                        self
                    ),
                    initializer_list::of(&[ValueHelper::value_as_address(local.deref())])
                )
            );
            (*wrappable_object).deref().assign_move(another_wrappable_object);
        }
        self.collect_young_garbage_without_embedder_stack(HeapSweepingType::Atomic);
        let local = wrappable_object
            .wrapper()
            .get(WithIsolateMixin::<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>::v8_isolate(
                self,
            ));
        expect_true_2!(
            local.is_object(),
            c"../../test/unittests/heap/cppgc-js/young-unified-heap-unittest.cc",
            c"local->IsObject()",
            370
        );
    }
}

pub static YOUNG_UNIFIED_HEAP_TEST_GENERATIONAL_BARRIER_CPP_GC_TO_V8_REFERENCE_MOVE_TEST_TEST_INFO: rt::Late<
    Ptr<TestInfo>,
> = rt::Late::zeroed();

pub unsafe fn start_young_unified_heap_test_generational_barrier_cpp_gc_to_v8_reference_move_test_test_info() {
    *YOUNG_UNIFIED_HEAP_TEST_GENERATIONAL_BARRIER_CPP_GC_TO_V8_REFERENCE_MOVE_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"YoungUnifiedHeapTest".p(), rt::zeroed!(allocator<i8>))).0), c"GenerationalBarrierCppGCToV8ReferenceMove".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/heap/cppgc-js/young-unified-heap-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 333)).0), get_type_id_young_unified_heap_test(), SuiteApiResolver::<YoungUnifiedHeapTest>::get_set_up_case_or_suite(c"../../test/unittests/heap/cppgc-js/young-unified-heap-unittest.cc".p(), 333), SuiteApiResolver::<YoungUnifiedHeapTest>::get_tear_down_case_or_suite(c"../../test/unittests/heap/cppgc-js/young-unified-heap-unittest.cc".p(), 333), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrYoungUnifiedHeapTestGenerationalBarrierCppGCToV8ReferenceMoveTest>(TestFactoryImpl::<YoungUnifiedHeapTestGenerationalBarrierCppGCToV8ReferenceMoveTest>::new_young_unified_heap_test_generational_barrier_cpp_gc_to_v8_reference_move_test())).0).release().cast())
    };
}

impl YoungUnifiedHeapTestGenerationalBarrierCppGCToV8ReferenceMoveTest {
    #[inline]
    pub unsafe fn construct(&self) {
        YoungUnifiedHeapTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(YOUNG_UNIFIED_HEAP_TEST_GENERATIONAL_BARRIER_CPP_GC_TO_V8_REFERENCE_MOVE_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { YoungUnifiedHeapTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct YoungUnifiedHeapTestGenerationalBarrierCppGCToV8ReferenceMoveTestVtable {
    pub destroy: unsafe fn(*mut YoungUnifiedHeapTestGenerationalBarrierCppGCToV8ReferenceMoveTest),
    pub delete: unsafe fn(*mut YoungUnifiedHeapTestGenerationalBarrierCppGCToV8ReferenceMoveTest),
    pub set_up: unsafe fn(*mut YoungUnifiedHeapTestGenerationalBarrierCppGCToV8ReferenceMoveTest),
    pub tear_down: unsafe fn(*mut YoungUnifiedHeapTestGenerationalBarrierCppGCToV8ReferenceMoveTest),
    pub test_body: unsafe fn(*mut YoungUnifiedHeapTestGenerationalBarrierCppGCToV8ReferenceMoveTest),
    pub setup: unsafe fn(
        *mut YoungUnifiedHeapTestGenerationalBarrierCppGCToV8ReferenceMoveTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static YOUNG_UNIFIED_HEAP_TEST_GENERATIONAL_BARRIER_CPP_GC_TO_V8_REFERENCE_MOVE_TEST_VTABLE: rt::Const<(
    rt::VTable<YoungUnifiedHeapTestGenerationalBarrierCppGCToV8ReferenceMoveTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: YoungUnifiedHeapTestGenerationalBarrierCppGCToV8ReferenceMoveTestVtable {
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
pub struct YoungUnifiedHeapTestRegress513324065Test {
    pub base: YoungUnifiedHeapTest,
}

rt::derives!(YoungUnifiedHeapTestRegress513324065Test, base: YoungUnifiedHeapTest);

impl YoungUnifiedHeapTestRegress513324065Test {
    pub unsafe fn test_body(&self) {
        // TracedNodeBlock::MIN_CAPACITY is 256 on 64-bit, 1 on ASAN.
        // With 1200 handles we'll have at least two blocks.
        let num_handles: usize = 1200;
        rt::scoped!(VectorObjectTracedReference, handles = VectorObjectTracedReference::new());
        handles.reserve_object(num_handles);
        let i_isolate =
            WithIsolateMixin::<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>::v8_isolate(self)
                .cast::<isolate::Isolate>();
        let traced_handles = i_isolate.traced_handles();
        let initial_used_nodes = traced_handles.used_node_count();
        {
            let _scope = rt::scoped(HandleScope::new(WithIsolateMixin::<
                WithCppHeap<TestWithPlatform>,
                { CountersMode::NoCounters as u32 },
            >::v8_isolate(self)));
            for _ in 0..num_handles {
                let obj = Object::make(WithIsolateMixin::<
                    WithCppHeap<TestWithPlatform>,
                    { CountersMode::NoCounters as u32 },
                >::v8_isolate(self));
                handles.emplace_back_object(
                    WithIsolateMixin::<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>::v8_isolate(
                        self,
                    ),
                    obj,
                );
            }
        }
        expect_eq!(
            Ptr::to(&mut initial_used_nodes.wrapping_add(num_handles)),
            Ptr::to(&mut traced_handles.used_node_count()),
            usize,
            usize,
            c"initial_used_nodes + kNumHandles",
            c"traced_handles->used_node_count()",
            c"../../test/unittests/heap/cppgc-js/young-unified-heap-unittest.cc",
            393
        );
        // Trigger a minor GC.
        self.collect_young_garbage_without_embedder_stack(HeapSweepingType::Atomic);
        // We expect all handles to be reset because they were all unreachable.
        let used_after_gc = traced_handles.used_node_count();
        expect_eq_2!(
            initial_used_nodes.p(),
            used_after_gc.p(),
            usize,
            usize,
            c"initial_used_nodes",
            c"used_after_gc",
            c"../../test/unittests/heap/cppgc-js/young-unified-heap-unittest.cc",
            401
        );
    }
}

pub static YOUNG_UNIFIED_HEAP_TEST_REGRESS_513324065_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_young_unified_heap_test_regress_513324065_test_test_info() {
    *YOUNG_UNIFIED_HEAP_TEST_REGRESS_513324065_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"YoungUnifiedHeapTest".p(), rt::zeroed!(allocator<i8>))).0), c"Regress_513324065".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/heap/cppgc-js/young-unified-heap-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 373)).0), get_type_id_young_unified_heap_test(), SuiteApiResolver::<YoungUnifiedHeapTest>::get_set_up_case_or_suite(c"../../test/unittests/heap/cppgc-js/young-unified-heap-unittest.cc".p(), 373), SuiteApiResolver::<YoungUnifiedHeapTest>::get_tear_down_case_or_suite(c"../../test/unittests/heap/cppgc-js/young-unified-heap-unittest.cc".p(), 373), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrYoungUnifiedHeapTestRegress513324065Test>(TestFactoryImpl::<YoungUnifiedHeapTestRegress513324065Test>::new_young_unified_heap_test_regress_513324065_test())).0).release().cast())
    };
}

impl YoungUnifiedHeapTestRegress513324065Test {
    #[inline]
    pub unsafe fn construct(&self) {
        YoungUnifiedHeapTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(YOUNG_UNIFIED_HEAP_TEST_REGRESS513324065_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { YoungUnifiedHeapTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct YoungUnifiedHeapTestRegress513324065TestVtable {
    pub destroy: unsafe fn(*mut YoungUnifiedHeapTestRegress513324065Test),
    pub delete: unsafe fn(*mut YoungUnifiedHeapTestRegress513324065Test),
    pub set_up: unsafe fn(*mut YoungUnifiedHeapTestRegress513324065Test),
    pub tear_down: unsafe fn(*mut YoungUnifiedHeapTestRegress513324065Test),
    pub test_body: unsafe fn(*mut YoungUnifiedHeapTestRegress513324065Test),
    pub setup: unsafe fn(*mut YoungUnifiedHeapTestRegress513324065Test) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static YOUNG_UNIFIED_HEAP_TEST_REGRESS513324065_TEST_VTABLE: rt::Const<(
    rt::VTable<YoungUnifiedHeapTestRegress513324065TestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: YoungUnifiedHeapTestRegress513324065TestVtable {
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
