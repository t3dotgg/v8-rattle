// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/heap/cppgc/marking-visitor-unittest.cc

use crate::include::cppgc::allocation::{
    CanContainMixins, MakeGarbageCollectedTraitInternalAllocationDispatcher, make_garbage_collected,
    make_garbage_collected_2, make_garbage_collected_allocation_handle_3,
};
use crate::include::cppgc::garbage_collected::GarbageCollectedMixin;
use crate::include::cppgc::internal::gc_info::GCInfoTrait;
use crate::include::cppgc::internal::pointer_policies::{StrongPersistentPolicy, WeakPersistentPolicy};
use crate::include::cppgc::liveness_broker::LivenessBroker;
use crate::include::cppgc::member::{
    BasicMemberGCedStrongMemberTagDijkstraWriteBarrierPolicy_3, BasicMemberGCedWeakMemberTag,
    BasicMemberGCedWithDestructor, BasicMemberGCedWithInConstructionCallbackStrongMemberTag,
    BasicMemberGCedWithInConstructionCallbackWeakMemberTag, BasicMemberMixinStrongMemberTag_2,
    BasicMemberMixinWeakMemberTag_2, BasicMemberMixinWithInConstructionCallbackStrongMemberTag,
    BasicMemberMixinWithInConstructionCallbackWeakMemberTag,
};
use crate::include::cppgc::persistent::BasicPersistent;
use crate::include::cppgc::platform::Platform;
use crate::include::cppgc::trace_trait::TraceDescriptor;
use crate::include::cppgc::visitor::{RootVisitor, Visitor};
use crate::include::v8_source_location::SourceLocation;
use crate::lib::array::array;
use crate::lib::memory::{
    UniquePtrConservativeTracerTestTraceConservativelyInConstructionObjectTest,
    UniquePtrConservativeTracerTestTraceConservativelyStackTest, UniquePtrMarker,
    UniquePtrMarkingVisitorTestDontMarkWeakMemberInConstructionTest,
    UniquePtrMarkingVisitorTestDontMarkWeakMemberMixinInConstructionTest,
    UniquePtrMarkingVisitorTestDontMarkWeakMemberMixinTest, UniquePtrMarkingVisitorTestDontMarkWeakMemberTest,
    UniquePtrMarkingVisitorTestDontMarkWeakPersistentMixinTest, UniquePtrMarkingVisitorTestDontMarkWeakPersistentTest,
    UniquePtrMarkingVisitorTestMarkMemberInConstructionTest,
    UniquePtrMarkingVisitorTestMarkMemberMixinInConstructionTest, UniquePtrMarkingVisitorTestMarkMemberMixinTest,
    UniquePtrMarkingVisitorTestMarkMemberTest, UniquePtrMarkingVisitorTestMarkPersistentInConstructionTest,
    UniquePtrMarkingVisitorTestMarkPersistentMixinInConstructionTest,
    UniquePtrMarkingVisitorTestMarkPersistentMixinTest, UniquePtrMarkingVisitorTestMarkPersistentTest,
    UniquePtrMarkingVisitorTestMarkedBytesAreInitiallyZeroTest,
    UniquePtrMarkingVisitorTestStrongTracingMarksWeakMemberTest, allocator, make_unique, make_unique_8, shared_ptr,
};
use crate::lib::source_location::source_location;
use crate::lib::string::{CharTraitsI8, basic_string};
use crate::lib::string_view::basic_string_view;
use crate::samples::cppgc::hello_world::Destroy;
use crate::src::heap::cppgc_internal::globals::AccessMode;
use crate::src::heap::cppgc_internal::heap::Heap;
use crate::src::heap::cppgc_internal::heap_base::HeapBase;
use crate::src::heap::cppgc_internal::heap_config::MarkingConfig;
use crate::src::heap::cppgc_internal::heap_object_header::HeapObjectHeader;
use crate::src::heap::cppgc_internal::marker::{Marker, MarkerBase};
use crate::src::heap::cppgc_internal::marking_state::{
    BasicMarkingState, BasicMarkingStateVtable, MarkingStateBase, MutatorMarkingState,
};
use crate::src::heap::cppgc_internal::marking_visitor::{MarkingVisitorBase, MutatorMarkingVisitor, RootMarkingVisitor};
use crate::src::heap::cppgc_internal::marking_worklists::ExternalMarkingWorklist;
use crate::src::heap::cppgc_internal::object_allocator::AllocationHandle;
use crate::src::objects::string::New;
use crate::test_::unittests::copies::include::cppgc::allocation::make_garbage_collected_g_ced_with_destructor;
use crate::test_::unittests::copies::lib::source_location::{
    SOURCE_LOCATION_IMPL_177_VALUE, SOURCE_LOCATION_IMPL_364_VALUE, SOURCE_LOCATION_IMPL_52_VALUE,
    SOURCE_LOCATION_IMPL_558_VALUE, SOURCE_LOCATION_IMPL_613_VALUE, SOURCE_LOCATION_IMPL_91_VALUE,
};
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    get_type_id_conservative_tracer_test, get_type_id_marking_visitor_test,
};
use crate::test_::unittests::heap::cppgc::concurrent_marking_unittest::Construct;
use crate::test_::unittests::heap::cppgc::test_platform::TestPlatform;
use crate::test_::unittests::heap::cppgc::tests::{TestWithHeap, TestWithPlatform};
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    AssertHelper, EqHelper, Test, TestInfo, TestSetupShouldBeSpelledSetUp,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::{
    AssertionResult, AssertionResultExpectation,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_test_part::TestPartResultType;
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, SuiteApiResolver, TestFactoryBase, TestFactoryImplVtable,
};
use crate::third_party::googletest::src::googletest::src::gtest::{
    get_bool_assertion_failure_message, make_and_register_test_info,
};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MarkingVisitorTest {
    pub base: TestWithHeap,
    pub marker: UniquePtrMarker,
}

impl MarkingVisitorTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        TestWithHeap::construct(this as *mut TestWithHeap);
        *(this as *mut *const rt::Table) = &raw const MARKING_VISITOR_TEST_VTABLE.0.0.slots as *const rt::Table;
        (*this).marker = {
            rt::temp!(t, shared_ptr<TestPlatform>);
            let p = Heap::from(TestWithHeap::get_heap(this as *const TestWithHeap));
            *t.p() = TestWithPlatform::get_platform_handle(&raw const (*this).base.base);
            make_unique_8::<HeapBase, *mut Platform, MarkingConfig, Marker>(
                p as *mut HeapBase,
                &raw mut (*(*t.live()).get()).base.base,
                MarkingConfig::default(),
            )
        };
        MarkerBase::start_marking((*this).marker.arrow() as *mut MarkerBase);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        *(this as *mut *const rt::Table) = &raw const MARKING_VISITOR_TEST_VTABLE.0.0.slots as *const rt::Table;
        MarkerBase::clear_all_worklists_for_testing((*this).marker.arrow() as *mut MarkerBase);
        UniquePtrMarker::destroy::<(), (), ()>(&raw mut (*this).marker);
        TestWithHeap::destroy(this as *mut TestWithHeap);
    }

    #[inline]
    pub unsafe fn get_marker(this: *mut Self) -> *mut Marker { (*this).marker.get() }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MarkingVisitorTestVtable {
    pub destroy: unsafe fn(*mut MarkingVisitorTest),
    pub delete: unsafe fn(*mut MarkingVisitorTest),
    pub set_up: unsafe fn(*mut MarkingVisitorTest),
    pub tear_down: unsafe fn(*mut MarkingVisitorTest),
    pub test_body: unsafe fn(*mut MarkingVisitorTest),
    pub setup: unsafe fn(*mut MarkingVisitorTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static MARKING_VISITOR_TEST_VTABLE: rt::Const<(rt::VTable<MarkingVisitorTestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: MarkingVisitorTestVtable {
            destroy: MarkingVisitorTest::destroy,
            delete: |p0| unsafe {
                MarkingVisitorTest::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
            tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
            test_body: |p0| rt::pure_virtual(),
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GCed {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Mixin {
    pub base: GarbageCollectedMixin,
}

impl Mixin {
    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self { base: GarbageCollectedMixin::new() };
        this.base.vptr = &raw const MIXIN_VTABLE.0.0.slots as *const rt::Table;
        this
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MixinVtable {
    pub trace: unsafe fn(*const Mixin, *mut Visitor),
}

pub static MIXIN_VTABLE: rt::Const<(rt::VTable<MixinVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: MixinVtable {
        trace: |p0, p1| unsafe { GarbageCollectedMixin::trace(p0 as *const GarbageCollectedMixin, p1) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GCedWithMixin {
    pub base: Mixin,
}

impl GCedWithMixin {
    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self { base: Mixin::new() };
        this.base.base.vptr = &raw const G_CED_WITH_MIXIN_VTABLE.0.0.slots as *const rt::Table;
        this
    }
}

impl New for GCedWithMixin {
    #[inline(always)]
    unsafe fn new() -> Self { GCedWithMixin::new() }
}

impl GCedWithMixin {
    #[inline]
    pub unsafe fn trace(this: *const Self, p1: *mut Visitor) {}
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GCedWithMixinVtable {
    pub trace: unsafe fn(*const GCedWithMixin, *mut Visitor),
}

pub static G_CED_WITH_MIXIN_VTABLE: rt::Const<(rt::VTable<GCedWithMixinVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: GCedWithMixinVtable { trace: GCedWithMixin::trace },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TestMarkingVisitor {
    pub base: MutatorMarkingVisitor,
}

impl TestMarkingVisitor {
    #[inline]
    pub unsafe fn construct(this: *mut Self, marker: *mut Marker) {
        MutatorMarkingVisitor::construct(
            this as *mut MutatorMarkingVisitor,
            MarkerBase::heap(marker as *mut MarkerBase),
            MarkerBase::mutator_marking_state_for_testing(marker as *mut MarkerBase),
        );
        *(this as *mut *const rt::Table) = &raw const TEST_MARKING_VISITOR_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        *(this as *mut *const rt::Table) = &raw const TEST_MARKING_VISITOR_VTABLE.0.0.slots as *const rt::Table;
        ((**((*this).base.base.marking_state as *const *const BasicMarkingStateVtable)).publish)(
            (*this).base.base.marking_state,
        );
        MutatorMarkingVisitor::destroy(this as *mut MutatorMarkingVisitor);
    }

    #[inline]
    pub unsafe fn marking_state(this: *mut Self) -> *mut BasicMarkingState { (*this).base.base.marking_state }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TestMarkingVisitorVtable {
    pub destroy: unsafe fn(*mut TestMarkingVisitor),
    pub delete: unsafe fn(*mut TestMarkingVisitor),
    pub register_weak_callback: unsafe fn(
        *mut TestMarkingVisitor,
        Option<unsafe fn(*const LivenessBroker, *const rt::c_void)>,
        *const rt::c_void,
    ),
    pub defer_trace_to_mutator_thread_if_concurrent: unsafe fn(
        *mut TestMarkingVisitor,
        *const rt::c_void,
        Option<unsafe fn(*mut Visitor, *const rt::c_void)>,
        usize,
    ) -> bool,
    pub is_concurrent: unsafe fn(*const TestMarkingVisitor) -> bool,
    pub visit: unsafe fn(*mut TestMarkingVisitor, *const rt::c_void, TraceDescriptor),
    pub visit_weak: unsafe fn(
        *mut TestMarkingVisitor,
        *const rt::c_void,
        TraceDescriptor,
        Option<unsafe fn(*const LivenessBroker, *const rt::c_void)>,
        *const rt::c_void,
    ),
    pub visit_ephemeron: unsafe fn(*mut TestMarkingVisitor, *const rt::c_void, *const rt::c_void, TraceDescriptor),
    pub visit_weak_container: unsafe fn(
        *mut TestMarkingVisitor,
        *const rt::c_void,
        TraceDescriptor,
        TraceDescriptor,
        Option<unsafe fn(*const LivenessBroker, *const rt::c_void)>,
        *const rt::c_void,
    ),
    pub handle_movable_reference: unsafe fn(*mut TestMarkingVisitor, *mut *const rt::c_void),
    pub visit_multiple_uncompressed_member: unsafe fn(
        *mut TestMarkingVisitor,
        *const rt::c_void,
        usize,
        Option<unsafe fn(*const rt::c_void) -> TraceDescriptor>,
    ),
    pub visit_multiple_compressed_member: unsafe fn(
        *mut TestMarkingVisitor,
        *const rt::c_void,
        usize,
        Option<unsafe fn(*const rt::c_void) -> TraceDescriptor>,
    ),
}

impl rt::Destroy for TestMarkingVisitor {
    #[inline(always)]
    unsafe fn destroy(this: *mut TestMarkingVisitor) { TestMarkingVisitor::destroy(this) }
}

pub static TEST_MARKING_VISITOR_VTABLE: rt::Const<(rt::VTable<TestMarkingVisitorVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: TestMarkingVisitorVtable {
            destroy: TestMarkingVisitor::destroy,
            delete: |p0| unsafe {
                TestMarkingVisitor::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            register_weak_callback: |p0, p1, p2| unsafe {
                MarkingVisitorBase::register_weak_callback(p0 as *mut MarkingVisitorBase, p1, p2)
            },
            defer_trace_to_mutator_thread_if_concurrent: |p0, p1, p2, p3| unsafe {
                Visitor::defer_trace_to_mutator_thread_if_concurrent(p0 as *mut Visitor, p1, p2, p3)
            },
            is_concurrent: |p0| unsafe { Visitor::is_concurrent(p0 as *const Visitor) },
            visit: |p0, p1, p2| unsafe { MarkingVisitorBase::visit(p0 as *mut MarkingVisitorBase, p1, p2) },
            visit_weak: |p0, p1, p2, p3, p4| unsafe {
                MarkingVisitorBase::visit_weak(p0 as *mut MarkingVisitorBase, p1, p2, p3, p4)
            },
            visit_ephemeron: |p0, p1, p2, p3| unsafe {
                MarkingVisitorBase::visit_ephemeron(p0 as *mut MarkingVisitorBase, p1, p2, p3)
            },
            visit_weak_container: |p0, p1, p2, p3, p4, p5| unsafe {
                MarkingVisitorBase::visit_weak_container(p0 as *mut MarkingVisitorBase, p1, p2, p3, p4, p5)
            },
            handle_movable_reference: |p0, p1| unsafe {
                MarkingVisitorBase::handle_movable_reference(p0 as *mut MarkingVisitorBase, p1)
            },
            visit_multiple_uncompressed_member: |p0, p1, p2, p3| unsafe {
                MarkingVisitorBase::visit_multiple_uncompressed_member(p0 as *mut MarkingVisitorBase, p1, p2, p3)
            },
            visit_multiple_compressed_member: |p0, p1, p2, p3| unsafe {
                MarkingVisitorBase::visit_multiple_compressed_member(p0 as *mut MarkingVisitorBase, p1, p2, p3)
            },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TestRootMarkingVisitor {
    pub base: RootMarkingVisitor,
}

impl TestRootMarkingVisitor {
    #[inline]
    pub unsafe fn construct(this: *mut Self, marker: *mut Marker) {
        RootMarkingVisitor::construct(
            this as *mut RootMarkingVisitor,
            MarkerBase::mutator_marking_state_for_testing(marker as *mut MarkerBase),
        );
        *(this as *mut *const rt::Table) = &raw const TEST_ROOT_MARKING_VISITOR_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        *(this as *mut *const rt::Table) = &raw const TEST_ROOT_MARKING_VISITOR_VTABLE.0.0.slots as *const rt::Table;
        MutatorMarkingState::publish((*this).base.mutator_marking_state);
        RootMarkingVisitor::destroy(this as *mut RootMarkingVisitor);
    }

    #[inline]
    pub unsafe fn marking_state(this: *mut Self) -> *mut MutatorMarkingState { (*this).base.mutator_marking_state }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TestRootMarkingVisitorVtable {
    pub destroy: unsafe fn(*mut TestRootMarkingVisitor),
    pub delete: unsafe fn(*mut TestRootMarkingVisitor),
    pub visit_root: unsafe fn(*mut TestRootMarkingVisitor, *const rt::c_void, TraceDescriptor, usize),
    pub visit_weak_root: unsafe fn(
        *mut TestRootMarkingVisitor,
        *const rt::c_void,
        TraceDescriptor,
        Option<unsafe fn(*const LivenessBroker, *const rt::c_void)>,
        *const rt::c_void,
        usize,
    ),
}

impl rt::Destroy for TestRootMarkingVisitor {
    #[inline(always)]
    unsafe fn destroy(this: *mut TestRootMarkingVisitor) { TestRootMarkingVisitor::destroy(this) }
}

pub static TEST_ROOT_MARKING_VISITOR_VTABLE: rt::Const<(rt::VTable<TestRootMarkingVisitorVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: TestRootMarkingVisitorVtable {
            destroy: TestRootMarkingVisitor::destroy,
            delete: |p0| unsafe {
                TestRootMarkingVisitor::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            visit_root: |p0, p1, p2, p3| unsafe {
                RootMarkingVisitor::visit_root(p0 as *mut RootMarkingVisitor, p1, p2, rt::same_bytes(p3))
            },
            visit_weak_root: |p0, p1, p2, p3, p4, p5| unsafe {
                RootMarkingVisitor::visit_weak_root(p0 as *mut RootMarkingVisitor, p1, p2, p3, p4, rt::same_bytes(p5))
            },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MarkingVisitorTestMarkedBytesAreInitiallyZeroTest {
    pub base: MarkingVisitorTest,
}

impl MarkingVisitorTestMarkedBytesAreInitiallyZeroTest {
    pub unsafe fn test_body(this: *mut Self) {
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<u32, usize>(
                &raw mut gtest_ar,
                c"0u".as_ptr(),
                c"GetMarker()->MutatorMarkingStateForTesting().marked_bytes()".as_ptr(),
                &0,
                &BasicMarkingState::marked_bytes(MarkerBase::mutator_marking_state_for_testing(
                    MarkingVisitorTest::get_marker(this as *mut MarkingVisitorTest) as *mut MarkerBase,
                ) as *const BasicMarkingState),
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
                        c"../../test/unittests/heap/cppgc/marking-visitor-unittest.cc".as_ptr(),
                        72,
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
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrMarkingVisitorTestMarkedBytesAreInitiallyZeroTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"MarkingVisitorTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"MarkedBytesAreInitiallyZero".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/heap/cppgc/marking-visitor-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    71,
                );
                t_2.live()
            },
            get_type_id_marking_visitor_test(),
            SuiteApiResolver::<MarkingVisitorTest>::get_set_up_case_or_suite_str(
                c"../../test/unittests/heap/cppgc/marking-visitor-unittest.cc".as_ptr(),
                71,
            ),
            SuiteApiResolver::<MarkingVisitorTest>::get_tear_down_case_or_suite_str(
                c"../../test/unittests/heap/cppgc/marking-visitor-unittest.cc".as_ptr(),
                71,
            ),
            UniquePtrMarkingVisitorTestMarkedBytesAreInitiallyZeroTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<MarkingVisitorTestMarkedBytesAreInitiallyZeroTest>>(TestFactoryImplVtable::<MarkingVisitorTestMarkedBytesAreInitiallyZeroTest>::new_marking_visitor_test_marked_bytes_are_initially_zero_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl MarkingVisitorTestMarkedBytesAreInitiallyZeroTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        MarkingVisitorTest::construct(this as *mut MarkingVisitorTest);
        *(this as *mut *const rt::Table) =
            &raw const MARKING_VISITOR_TEST_MARKED_BYTES_ARE_INITIALLY_ZERO_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { MarkingVisitorTest::destroy(this as *mut MarkingVisitorTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MarkingVisitorTestMarkedBytesAreInitiallyZeroTestVtable {
    pub destroy: unsafe fn(*mut MarkingVisitorTestMarkedBytesAreInitiallyZeroTest),
    pub delete: unsafe fn(*mut MarkingVisitorTestMarkedBytesAreInitiallyZeroTest),
    pub set_up: unsafe fn(*mut MarkingVisitorTestMarkedBytesAreInitiallyZeroTest),
    pub tear_down: unsafe fn(*mut MarkingVisitorTestMarkedBytesAreInitiallyZeroTest),
    pub test_body: unsafe fn(*mut MarkingVisitorTestMarkedBytesAreInitiallyZeroTest),
    pub setup: unsafe fn(*mut MarkingVisitorTestMarkedBytesAreInitiallyZeroTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static MARKING_VISITOR_TEST_MARKED_BYTES_ARE_INITIALLY_ZERO_TEST_VTABLE: rt::Const<(
    rt::VTable<MarkingVisitorTestMarkedBytesAreInitiallyZeroTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: MarkingVisitorTestMarkedBytesAreInitiallyZeroTestVtable {
        destroy: MarkingVisitorTestMarkedBytesAreInitiallyZeroTest::destroy,
        delete: |p0| unsafe {
            MarkingVisitorTestMarkedBytesAreInitiallyZeroTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: MarkingVisitorTestMarkedBytesAreInitiallyZeroTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

// Strong references are marked.

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MarkingVisitorTestMarkMemberTest {
    pub base: MarkingVisitorTest,
}

impl MarkingVisitorTestMarkMemberTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::local!(
            object = BasicMemberGCedStrongMemberTagDijkstraWriteBarrierPolicy_3::construct(
                make_garbage_collected_allocation_handle_3::<
                    GCed,
                    MakeGarbageCollectedTraitInternalAllocationDispatcher<GCed, { CanContainMixins::No as i32 }>,
                    0,
                >(TestWithHeap::get_allocation_handle(&raw const (*this).base.base))
            )
        );
        let header = HeapObjectHeader::from_object(
            BasicMemberGCedStrongMemberTagDijkstraWriteBarrierPolicy_3::to_g_ced_ptr(object) as *mut rt::c_void,
        );
        rt::object!(
            visitor = TestMarkingVisitor::construct(MarkingVisitorTest::get_marker(this as *mut MarkingVisitorTest))
        );
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(HeapObjectHeader::is_marked::<
                        { AccessMode::NonAtomic as u8 },
                    >(header)),
                    expected_result: false
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/heap/cppgc/marking-visitor-unittest.cc".as_ptr(),
                            __size: 59,
                            _of: std::marker::PhantomData,
                        },
                        83,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"header.IsMarked()".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
            }
        }
        Visitor::trace::<GCed>(&raw mut (*visitor).base.base.base.base, object);
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(HeapObjectHeader::is_marked::<
                        { AccessMode::NonAtomic as u8 },
                    >(header)),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/heap/cppgc/marking-visitor-unittest.cc".as_ptr(),
                            __size: 59,
                            _of: std::marker::PhantomData,
                        },
                        87,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"header.IsMarked()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
            }
        }
    }
}

pub static MARKING_VISITOR_TEST_MARK_MEMBER_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_marking_visitor_test_mark_member_test_test_info() {
    *MARKING_VISITOR_TEST_MARK_MEMBER_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrMarkingVisitorTestMarkMemberTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"MarkingVisitorTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"MarkMember".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/heap/cppgc/marking-visitor-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    77,
                );
                t_2.live()
            },
            get_type_id_marking_visitor_test(),
            SuiteApiResolver::<MarkingVisitorTest>::get_set_up_case_or_suite_str(
                c"../../test/unittests/heap/cppgc/marking-visitor-unittest.cc".as_ptr(),
                77,
            ),
            SuiteApiResolver::<MarkingVisitorTest>::get_tear_down_case_or_suite_str(
                c"../../test/unittests/heap/cppgc/marking-visitor-unittest.cc".as_ptr(),
                77,
            ),
            UniquePtrMarkingVisitorTestMarkMemberTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<MarkingVisitorTestMarkMemberTest>>(TestFactoryImplVtable::<MarkingVisitorTestMarkMemberTest>::new_marking_visitor_test_mark_member_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl MarkingVisitorTestMarkMemberTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        MarkingVisitorTest::construct(this as *mut MarkingVisitorTest);
        *(this as *mut *const rt::Table) =
            &raw const MARKING_VISITOR_TEST_MARK_MEMBER_TEST_VTABLE.0.0.slots as *const rt::Table;
        // Strong references are marked.
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { MarkingVisitorTest::destroy(this as *mut MarkingVisitorTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MarkingVisitorTestMarkMemberTestVtable {
    pub destroy: unsafe fn(*mut MarkingVisitorTestMarkMemberTest),
    pub delete: unsafe fn(*mut MarkingVisitorTestMarkMemberTest),
    pub set_up: unsafe fn(*mut MarkingVisitorTestMarkMemberTest),
    pub tear_down: unsafe fn(*mut MarkingVisitorTestMarkMemberTest),
    pub test_body: unsafe fn(*mut MarkingVisitorTestMarkMemberTest),
    pub setup: unsafe fn(*mut MarkingVisitorTestMarkMemberTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static MARKING_VISITOR_TEST_MARK_MEMBER_TEST_VTABLE: rt::Const<(
    rt::VTable<MarkingVisitorTestMarkMemberTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: MarkingVisitorTestMarkMemberTestVtable {
        destroy: MarkingVisitorTestMarkMemberTest::destroy,
        delete: |p0| unsafe {
            MarkingVisitorTestMarkMemberTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: MarkingVisitorTestMarkMemberTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MarkingVisitorTestMarkMemberMixinTest {
    pub base: MarkingVisitorTest,
}

impl MarkingVisitorTestMarkMemberMixinTest {
    pub unsafe fn test_body(this: *mut Self) {
        let object = make_garbage_collected::<
            GCedWithMixin,
            MakeGarbageCollectedTraitInternalAllocationDispatcher<GCedWithMixin, { CanContainMixins::Yes as i32 }>,
            0,
        >(TestWithHeap::get_allocation_handle(&raw const (*this).base.base));
        rt::local!(mixin = BasicMemberMixinStrongMemberTag_2::construct(object as *mut Mixin));
        let header = HeapObjectHeader::from_object(object as *mut rt::c_void);
        rt::object!(
            visitor = TestMarkingVisitor::construct(MarkingVisitorTest::get_marker(this as *mut MarkingVisitorTest))
        );
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(HeapObjectHeader::is_marked::<
                        { AccessMode::NonAtomic as u8 },
                    >(header)),
                    expected_result: false
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/heap/cppgc/marking-visitor-unittest.cc".as_ptr(),
                            __size: 59,
                            _of: std::marker::PhantomData,
                        },
                        98,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"header.IsMarked()".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
            }
        }
        Visitor::trace_2::<Mixin>(&raw mut (*visitor).base.base.base.base, mixin);
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(HeapObjectHeader::is_marked::<
                        { AccessMode::NonAtomic as u8 },
                    >(header)),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/heap/cppgc/marking-visitor-unittest.cc".as_ptr(),
                            __size: 59,
                            _of: std::marker::PhantomData,
                        },
                        102,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"header.IsMarked()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
            }
        }
    }
}

pub static MARKING_VISITOR_TEST_MARK_MEMBER_MIXIN_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_marking_visitor_test_mark_member_mixin_test_test_info() {
    *MARKING_VISITOR_TEST_MARK_MEMBER_MIXIN_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrMarkingVisitorTestMarkMemberMixinTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"MarkingVisitorTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"MarkMemberMixin".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/heap/cppgc/marking-visitor-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    90,
                );
                t_2.live()
            },
            get_type_id_marking_visitor_test(),
            SuiteApiResolver::<MarkingVisitorTest>::get_set_up_case_or_suite_str(
                c"../../test/unittests/heap/cppgc/marking-visitor-unittest.cc".as_ptr(),
                90,
            ),
            SuiteApiResolver::<MarkingVisitorTest>::get_tear_down_case_or_suite_str(
                c"../../test/unittests/heap/cppgc/marking-visitor-unittest.cc".as_ptr(),
                90,
            ),
            UniquePtrMarkingVisitorTestMarkMemberMixinTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<MarkingVisitorTestMarkMemberMixinTest>>(TestFactoryImplVtable::<MarkingVisitorTestMarkMemberMixinTest>::new_marking_visitor_test_mark_member_mixin_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl MarkingVisitorTestMarkMemberMixinTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        MarkingVisitorTest::construct(this as *mut MarkingVisitorTest);
        *(this as *mut *const rt::Table) =
            &raw const MARKING_VISITOR_TEST_MARK_MEMBER_MIXIN_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { MarkingVisitorTest::destroy(this as *mut MarkingVisitorTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MarkingVisitorTestMarkMemberMixinTestVtable {
    pub destroy: unsafe fn(*mut MarkingVisitorTestMarkMemberMixinTest),
    pub delete: unsafe fn(*mut MarkingVisitorTestMarkMemberMixinTest),
    pub set_up: unsafe fn(*mut MarkingVisitorTestMarkMemberMixinTest),
    pub tear_down: unsafe fn(*mut MarkingVisitorTestMarkMemberMixinTest),
    pub test_body: unsafe fn(*mut MarkingVisitorTestMarkMemberMixinTest),
    pub setup: unsafe fn(*mut MarkingVisitorTestMarkMemberMixinTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static MARKING_VISITOR_TEST_MARK_MEMBER_MIXIN_TEST_VTABLE: rt::Const<(
    rt::VTable<MarkingVisitorTestMarkMemberMixinTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: MarkingVisitorTestMarkMemberMixinTestVtable {
        destroy: MarkingVisitorTestMarkMemberMixinTest::destroy,
        delete: |p0| unsafe {
            MarkingVisitorTestMarkMemberMixinTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: MarkingVisitorTestMarkMemberMixinTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MarkingVisitorTestMarkPersistentTest {
    pub base: MarkingVisitorTest,
}

impl MarkingVisitorTestMarkPersistentTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::object!(
            object = BasicPersistent::<GCed, StrongPersistentPolicy>::construct_g_ced_ptr_g_ced(
                make_garbage_collected_allocation_handle_3::<
                    GCed,
                    MakeGarbageCollectedTraitInternalAllocationDispatcher<GCed, { CanContainMixins::No as i32 }>,
                    0,
                >(TestWithHeap::get_allocation_handle(&raw const (*this).base.base)),
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_613_VALUE.p() })
            )
        );
        let header = HeapObjectHeader::from_object(
            BasicPersistent::<GCed, StrongPersistentPolicy>::to_g_ced_ptr(object) as *mut rt::c_void,
        );
        rt::object!(
            visitor =
                TestRootMarkingVisitor::construct(MarkingVisitorTest::get_marker(this as *mut MarkingVisitorTest))
        );
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(HeapObjectHeader::is_marked::<
                        { AccessMode::NonAtomic as u8 },
                    >(header)),
                    expected_result: false
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/heap/cppgc/marking-visitor-unittest.cc".as_ptr(),
                            __size: 59,
                            _of: std::marker::PhantomData,
                        },
                        111,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"header.IsMarked()".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
            }
        }
        RootVisitor::trace::<GCed>(&raw mut (*visitor).base.base.base, object);
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(HeapObjectHeader::is_marked::<
                        { AccessMode::NonAtomic as u8 },
                    >(header)),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/heap/cppgc/marking-visitor-unittest.cc".as_ptr(),
                            __size: 59,
                            _of: std::marker::PhantomData,
                        },
                        115,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"header.IsMarked()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
            }
        }
    }
}

pub static MARKING_VISITOR_TEST_MARK_PERSISTENT_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_marking_visitor_test_mark_persistent_test_test_info() {
    *MARKING_VISITOR_TEST_MARK_PERSISTENT_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrMarkingVisitorTestMarkPersistentTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"MarkingVisitorTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"MarkPersistent".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/heap/cppgc/marking-visitor-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    105,
                );
                t_2.live()
            },
            get_type_id_marking_visitor_test(),
            SuiteApiResolver::<MarkingVisitorTest>::get_set_up_case_or_suite_str(
                c"../../test/unittests/heap/cppgc/marking-visitor-unittest.cc".as_ptr(),
                105,
            ),
            SuiteApiResolver::<MarkingVisitorTest>::get_tear_down_case_or_suite_str(
                c"../../test/unittests/heap/cppgc/marking-visitor-unittest.cc".as_ptr(),
                105,
            ),
            UniquePtrMarkingVisitorTestMarkPersistentTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<MarkingVisitorTestMarkPersistentTest>>(TestFactoryImplVtable::<MarkingVisitorTestMarkPersistentTest>::new_marking_visitor_test_mark_persistent_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl MarkingVisitorTestMarkPersistentTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        MarkingVisitorTest::construct(this as *mut MarkingVisitorTest);
        *(this as *mut *const rt::Table) =
            &raw const MARKING_VISITOR_TEST_MARK_PERSISTENT_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { MarkingVisitorTest::destroy(this as *mut MarkingVisitorTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MarkingVisitorTestMarkPersistentTestVtable {
    pub destroy: unsafe fn(*mut MarkingVisitorTestMarkPersistentTest),
    pub delete: unsafe fn(*mut MarkingVisitorTestMarkPersistentTest),
    pub set_up: unsafe fn(*mut MarkingVisitorTestMarkPersistentTest),
    pub tear_down: unsafe fn(*mut MarkingVisitorTestMarkPersistentTest),
    pub test_body: unsafe fn(*mut MarkingVisitorTestMarkPersistentTest),
    pub setup: unsafe fn(*mut MarkingVisitorTestMarkPersistentTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static MARKING_VISITOR_TEST_MARK_PERSISTENT_TEST_VTABLE: rt::Const<(
    rt::VTable<MarkingVisitorTestMarkPersistentTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: MarkingVisitorTestMarkPersistentTestVtable {
        destroy: MarkingVisitorTestMarkPersistentTest::destroy,
        delete: |p0| unsafe {
            MarkingVisitorTestMarkPersistentTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: MarkingVisitorTestMarkPersistentTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MarkingVisitorTestMarkPersistentMixinTest {
    pub base: MarkingVisitorTest,
}

impl MarkingVisitorTestMarkPersistentMixinTest {
    pub unsafe fn test_body(this: *mut Self) {
        let object = make_garbage_collected::<
            GCedWithMixin,
            MakeGarbageCollectedTraitInternalAllocationDispatcher<GCedWithMixin, { CanContainMixins::Yes as i32 }>,
            0,
        >(TestWithHeap::get_allocation_handle(&raw const (*this).base.base));
        rt::object!(
            mixin = BasicPersistent::<Mixin, StrongPersistentPolicy>::construct_mixin_ptr(
                object as *mut Mixin,
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_52_VALUE.p() })
            )
        );
        let header = HeapObjectHeader::from_object(object as *mut rt::c_void);
        rt::object!(
            visitor =
                TestRootMarkingVisitor::construct(MarkingVisitorTest::get_marker(this as *mut MarkingVisitorTest))
        );
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(HeapObjectHeader::is_marked::<
                        { AccessMode::NonAtomic as u8 },
                    >(header)),
                    expected_result: false
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/heap/cppgc/marking-visitor-unittest.cc".as_ptr(),
                            __size: 59,
                            _of: std::marker::PhantomData,
                        },
                        126,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"header.IsMarked()".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
            }
        }
        RootVisitor::trace_basic_persistent::<Mixin>(&raw mut (*visitor).base.base.base, mixin);
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(HeapObjectHeader::is_marked::<
                        { AccessMode::NonAtomic as u8 },
                    >(header)),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/heap/cppgc/marking-visitor-unittest.cc".as_ptr(),
                            __size: 59,
                            _of: std::marker::PhantomData,
                        },
                        130,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"header.IsMarked()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
            }
        }
    }
}

pub static MARKING_VISITOR_TEST_MARK_PERSISTENT_MIXIN_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_marking_visitor_test_mark_persistent_mixin_test_test_info() {
    *MARKING_VISITOR_TEST_MARK_PERSISTENT_MIXIN_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrMarkingVisitorTestMarkPersistentMixinTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"MarkingVisitorTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"MarkPersistentMixin".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/heap/cppgc/marking-visitor-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    118,
                );
                t_2.live()
            },
            get_type_id_marking_visitor_test(),
            SuiteApiResolver::<MarkingVisitorTest>::get_set_up_case_or_suite_str(
                c"../../test/unittests/heap/cppgc/marking-visitor-unittest.cc".as_ptr(),
                118,
            ),
            SuiteApiResolver::<MarkingVisitorTest>::get_tear_down_case_or_suite_str(
                c"../../test/unittests/heap/cppgc/marking-visitor-unittest.cc".as_ptr(),
                118,
            ),
            UniquePtrMarkingVisitorTestMarkPersistentMixinTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<MarkingVisitorTestMarkPersistentMixinTest>>(TestFactoryImplVtable::<MarkingVisitorTestMarkPersistentMixinTest>::new_marking_visitor_test_mark_persistent_mixin_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl MarkingVisitorTestMarkPersistentMixinTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        MarkingVisitorTest::construct(this as *mut MarkingVisitorTest);
        *(this as *mut *const rt::Table) =
            &raw const MARKING_VISITOR_TEST_MARK_PERSISTENT_MIXIN_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { MarkingVisitorTest::destroy(this as *mut MarkingVisitorTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MarkingVisitorTestMarkPersistentMixinTestVtable {
    pub destroy: unsafe fn(*mut MarkingVisitorTestMarkPersistentMixinTest),
    pub delete: unsafe fn(*mut MarkingVisitorTestMarkPersistentMixinTest),
    pub set_up: unsafe fn(*mut MarkingVisitorTestMarkPersistentMixinTest),
    pub tear_down: unsafe fn(*mut MarkingVisitorTestMarkPersistentMixinTest),
    pub test_body: unsafe fn(*mut MarkingVisitorTestMarkPersistentMixinTest),
    pub setup: unsafe fn(*mut MarkingVisitorTestMarkPersistentMixinTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static MARKING_VISITOR_TEST_MARK_PERSISTENT_MIXIN_TEST_VTABLE: rt::Const<(
    rt::VTable<MarkingVisitorTestMarkPersistentMixinTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: MarkingVisitorTestMarkPersistentMixinTestVtable {
        destroy: MarkingVisitorTestMarkPersistentMixinTest::destroy,
        delete: |p0| unsafe {
            MarkingVisitorTestMarkPersistentMixinTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: MarkingVisitorTestMarkPersistentMixinTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

// Weak references are not marked.

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MarkingVisitorTestDontMarkWeakMemberTest {
    pub base: MarkingVisitorTest,
}

impl MarkingVisitorTestDontMarkWeakMemberTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::local!(
            object = BasicMemberGCedWeakMemberTag::construct(make_garbage_collected_allocation_handle_3::<
                GCed,
                MakeGarbageCollectedTraitInternalAllocationDispatcher<GCed, { CanContainMixins::No as i32 }>,
                0,
            >(TestWithHeap::get_allocation_handle(
                &raw const (*this).base.base
            )))
        );
        let header =
            HeapObjectHeader::from_object(BasicMemberGCedWeakMemberTag::to_g_ced_ptr(object) as *mut rt::c_void);
        rt::object!(
            visitor = TestMarkingVisitor::construct(MarkingVisitorTest::get_marker(this as *mut MarkingVisitorTest))
        );
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(HeapObjectHeader::is_marked::<
                        { AccessMode::NonAtomic as u8 },
                    >(header)),
                    expected_result: false
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/heap/cppgc/marking-visitor-unittest.cc".as_ptr(),
                            __size: 59,
                            _of: std::marker::PhantomData,
                        },
                        141,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"header.IsMarked()".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
            }
        }
        Visitor::trace_g_ced(&raw mut (*visitor).base.base.base.base, object);
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(HeapObjectHeader::is_marked::<
                        { AccessMode::NonAtomic as u8 },
                    >(header)),
                    expected_result: false
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/heap/cppgc/marking-visitor-unittest.cc".as_ptr(),
                            __size: 59,
                            _of: std::marker::PhantomData,
                        },
                        145,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"header.IsMarked()".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
            }
        }
    }
}

pub static MARKING_VISITOR_TEST_DONT_MARK_WEAK_MEMBER_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_marking_visitor_test_dont_mark_weak_member_test_test_info() {
    *MARKING_VISITOR_TEST_DONT_MARK_WEAK_MEMBER_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrMarkingVisitorTestDontMarkWeakMemberTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"MarkingVisitorTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"DontMarkWeakMember".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/heap/cppgc/marking-visitor-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    135,
                );
                t_2.live()
            },
            get_type_id_marking_visitor_test(),
            SuiteApiResolver::<MarkingVisitorTest>::get_set_up_case_or_suite_str(
                c"../../test/unittests/heap/cppgc/marking-visitor-unittest.cc".as_ptr(),
                135,
            ),
            SuiteApiResolver::<MarkingVisitorTest>::get_tear_down_case_or_suite_str(
                c"../../test/unittests/heap/cppgc/marking-visitor-unittest.cc".as_ptr(),
                135,
            ),
            UniquePtrMarkingVisitorTestDontMarkWeakMemberTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<MarkingVisitorTestDontMarkWeakMemberTest>>(TestFactoryImplVtable::<MarkingVisitorTestDontMarkWeakMemberTest>::new_marking_visitor_test_dont_mark_weak_member_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl MarkingVisitorTestDontMarkWeakMemberTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        MarkingVisitorTest::construct(this as *mut MarkingVisitorTest);
        *(this as *mut *const rt::Table) =
            &raw const MARKING_VISITOR_TEST_DONT_MARK_WEAK_MEMBER_TEST_VTABLE.0.0.slots as *const rt::Table;
        // Weak references are not marked.
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { MarkingVisitorTest::destroy(this as *mut MarkingVisitorTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MarkingVisitorTestDontMarkWeakMemberTestVtable {
    pub destroy: unsafe fn(*mut MarkingVisitorTestDontMarkWeakMemberTest),
    pub delete: unsafe fn(*mut MarkingVisitorTestDontMarkWeakMemberTest),
    pub set_up: unsafe fn(*mut MarkingVisitorTestDontMarkWeakMemberTest),
    pub tear_down: unsafe fn(*mut MarkingVisitorTestDontMarkWeakMemberTest),
    pub test_body: unsafe fn(*mut MarkingVisitorTestDontMarkWeakMemberTest),
    pub setup: unsafe fn(*mut MarkingVisitorTestDontMarkWeakMemberTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static MARKING_VISITOR_TEST_DONT_MARK_WEAK_MEMBER_TEST_VTABLE: rt::Const<(
    rt::VTable<MarkingVisitorTestDontMarkWeakMemberTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: MarkingVisitorTestDontMarkWeakMemberTestVtable {
        destroy: MarkingVisitorTestDontMarkWeakMemberTest::destroy,
        delete: |p0| unsafe {
            MarkingVisitorTestDontMarkWeakMemberTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: MarkingVisitorTestDontMarkWeakMemberTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MarkingVisitorTestDontMarkWeakMemberMixinTest {
    pub base: MarkingVisitorTest,
}

impl MarkingVisitorTestDontMarkWeakMemberMixinTest {
    pub unsafe fn test_body(this: *mut Self) {
        let object = make_garbage_collected::<
            GCedWithMixin,
            MakeGarbageCollectedTraitInternalAllocationDispatcher<GCedWithMixin, { CanContainMixins::Yes as i32 }>,
            0,
        >(TestWithHeap::get_allocation_handle(&raw const (*this).base.base));
        rt::local!(mixin = BasicMemberMixinWeakMemberTag_2::construct(object as *mut Mixin));
        let header = HeapObjectHeader::from_object(object as *mut rt::c_void);
        rt::object!(
            visitor = TestMarkingVisitor::construct(MarkingVisitorTest::get_marker(this as *mut MarkingVisitorTest))
        );
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(HeapObjectHeader::is_marked::<
                        { AccessMode::NonAtomic as u8 },
                    >(header)),
                    expected_result: false
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/heap/cppgc/marking-visitor-unittest.cc".as_ptr(),
                            __size: 59,
                            _of: std::marker::PhantomData,
                        },
                        156,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"header.IsMarked()".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
            }
        }
        Visitor::trace_mixin(&raw mut (*visitor).base.base.base.base, mixin);
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(HeapObjectHeader::is_marked::<
                        { AccessMode::NonAtomic as u8 },
                    >(header)),
                    expected_result: false
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/heap/cppgc/marking-visitor-unittest.cc".as_ptr(),
                            __size: 59,
                            _of: std::marker::PhantomData,
                        },
                        160,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"header.IsMarked()".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
            }
        }
    }
}

pub static MARKING_VISITOR_TEST_DONT_MARK_WEAK_MEMBER_MIXIN_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_marking_visitor_test_dont_mark_weak_member_mixin_test_test_info() {
    *MARKING_VISITOR_TEST_DONT_MARK_WEAK_MEMBER_MIXIN_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrMarkingVisitorTestDontMarkWeakMemberMixinTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"MarkingVisitorTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"DontMarkWeakMemberMixin".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/heap/cppgc/marking-visitor-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    148,
                );
                t_2.live()
            },
            get_type_id_marking_visitor_test(),
            SuiteApiResolver::<MarkingVisitorTest>::get_set_up_case_or_suite_str(
                c"../../test/unittests/heap/cppgc/marking-visitor-unittest.cc".as_ptr(),
                148,
            ),
            SuiteApiResolver::<MarkingVisitorTest>::get_tear_down_case_or_suite_str(
                c"../../test/unittests/heap/cppgc/marking-visitor-unittest.cc".as_ptr(),
                148,
            ),
            UniquePtrMarkingVisitorTestDontMarkWeakMemberMixinTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<MarkingVisitorTestDontMarkWeakMemberMixinTest>>(TestFactoryImplVtable::<MarkingVisitorTestDontMarkWeakMemberMixinTest>::new_marking_visitor_test_dont_mark_weak_member_mixin_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl MarkingVisitorTestDontMarkWeakMemberMixinTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        MarkingVisitorTest::construct(this as *mut MarkingVisitorTest);
        *(this as *mut *const rt::Table) =
            &raw const MARKING_VISITOR_TEST_DONT_MARK_WEAK_MEMBER_MIXIN_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { MarkingVisitorTest::destroy(this as *mut MarkingVisitorTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MarkingVisitorTestDontMarkWeakMemberMixinTestVtable {
    pub destroy: unsafe fn(*mut MarkingVisitorTestDontMarkWeakMemberMixinTest),
    pub delete: unsafe fn(*mut MarkingVisitorTestDontMarkWeakMemberMixinTest),
    pub set_up: unsafe fn(*mut MarkingVisitorTestDontMarkWeakMemberMixinTest),
    pub tear_down: unsafe fn(*mut MarkingVisitorTestDontMarkWeakMemberMixinTest),
    pub test_body: unsafe fn(*mut MarkingVisitorTestDontMarkWeakMemberMixinTest),
    pub setup: unsafe fn(*mut MarkingVisitorTestDontMarkWeakMemberMixinTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static MARKING_VISITOR_TEST_DONT_MARK_WEAK_MEMBER_MIXIN_TEST_VTABLE: rt::Const<(
    rt::VTable<MarkingVisitorTestDontMarkWeakMemberMixinTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: MarkingVisitorTestDontMarkWeakMemberMixinTestVtable {
        destroy: MarkingVisitorTestDontMarkWeakMemberMixinTest::destroy,
        delete: |p0| unsafe {
            MarkingVisitorTestDontMarkWeakMemberMixinTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: MarkingVisitorTestDontMarkWeakMemberMixinTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MarkingVisitorTestDontMarkWeakPersistentTest {
    pub base: MarkingVisitorTest,
}

impl MarkingVisitorTestDontMarkWeakPersistentTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::object!(
            object = BasicPersistent::<GCed, WeakPersistentPolicy>::construct_g_ced_ptr_g_ced(
                make_garbage_collected_allocation_handle_3::<
                    GCed,
                    MakeGarbageCollectedTraitInternalAllocationDispatcher<GCed, { CanContainMixins::No as i32 }>,
                    0,
                >(TestWithHeap::get_allocation_handle(&raw const (*this).base.base)),
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_91_VALUE.p() })
            )
        );
        let header = HeapObjectHeader::from_object(
            BasicPersistent::<GCed, WeakPersistentPolicy>::to_g_ced_ptr(object) as *mut rt::c_void
        );
        rt::object!(
            visitor =
                TestRootMarkingVisitor::construct(MarkingVisitorTest::get_marker(this as *mut MarkingVisitorTest))
        );
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(HeapObjectHeader::is_marked::<
                        { AccessMode::NonAtomic as u8 },
                    >(header)),
                    expected_result: false
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/heap/cppgc/marking-visitor-unittest.cc".as_ptr(),
                            __size: 59,
                            _of: std::marker::PhantomData,
                        },
                        170,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"header.IsMarked()".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
            }
        }
        RootVisitor::trace_g_ced_basic_persistent_5(&raw mut (*visitor).base.base.base, object);
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(HeapObjectHeader::is_marked::<
                        { AccessMode::NonAtomic as u8 },
                    >(header)),
                    expected_result: false
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/heap/cppgc/marking-visitor-unittest.cc".as_ptr(),
                            __size: 59,
                            _of: std::marker::PhantomData,
                        },
                        174,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"header.IsMarked()".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
            }
        }
    }
}

pub static MARKING_VISITOR_TEST_DONT_MARK_WEAK_PERSISTENT_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_marking_visitor_test_dont_mark_weak_persistent_test_test_info() {
    *MARKING_VISITOR_TEST_DONT_MARK_WEAK_PERSISTENT_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrMarkingVisitorTestDontMarkWeakPersistentTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"MarkingVisitorTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"DontMarkWeakPersistent".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/heap/cppgc/marking-visitor-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    163,
                );
                t_2.live()
            },
            get_type_id_marking_visitor_test(),
            SuiteApiResolver::<MarkingVisitorTest>::get_set_up_case_or_suite_str(
                c"../../test/unittests/heap/cppgc/marking-visitor-unittest.cc".as_ptr(),
                163,
            ),
            SuiteApiResolver::<MarkingVisitorTest>::get_tear_down_case_or_suite_str(
                c"../../test/unittests/heap/cppgc/marking-visitor-unittest.cc".as_ptr(),
                163,
            ),
            UniquePtrMarkingVisitorTestDontMarkWeakPersistentTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<MarkingVisitorTestDontMarkWeakPersistentTest>>(TestFactoryImplVtable::<MarkingVisitorTestDontMarkWeakPersistentTest>::new_marking_visitor_test_dont_mark_weak_persistent_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl MarkingVisitorTestDontMarkWeakPersistentTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        MarkingVisitorTest::construct(this as *mut MarkingVisitorTest);
        *(this as *mut *const rt::Table) =
            &raw const MARKING_VISITOR_TEST_DONT_MARK_WEAK_PERSISTENT_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { MarkingVisitorTest::destroy(this as *mut MarkingVisitorTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MarkingVisitorTestDontMarkWeakPersistentTestVtable {
    pub destroy: unsafe fn(*mut MarkingVisitorTestDontMarkWeakPersistentTest),
    pub delete: unsafe fn(*mut MarkingVisitorTestDontMarkWeakPersistentTest),
    pub set_up: unsafe fn(*mut MarkingVisitorTestDontMarkWeakPersistentTest),
    pub tear_down: unsafe fn(*mut MarkingVisitorTestDontMarkWeakPersistentTest),
    pub test_body: unsafe fn(*mut MarkingVisitorTestDontMarkWeakPersistentTest),
    pub setup: unsafe fn(*mut MarkingVisitorTestDontMarkWeakPersistentTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static MARKING_VISITOR_TEST_DONT_MARK_WEAK_PERSISTENT_TEST_VTABLE: rt::Const<(
    rt::VTable<MarkingVisitorTestDontMarkWeakPersistentTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: MarkingVisitorTestDontMarkWeakPersistentTestVtable {
        destroy: MarkingVisitorTestDontMarkWeakPersistentTest::destroy,
        delete: |p0| unsafe {
            MarkingVisitorTestDontMarkWeakPersistentTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: MarkingVisitorTestDontMarkWeakPersistentTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MarkingVisitorTestDontMarkWeakPersistentMixinTest {
    pub base: MarkingVisitorTest,
}

impl MarkingVisitorTestDontMarkWeakPersistentMixinTest {
    pub unsafe fn test_body(this: *mut Self) {
        let object = make_garbage_collected::<
            GCedWithMixin,
            MakeGarbageCollectedTraitInternalAllocationDispatcher<GCedWithMixin, { CanContainMixins::Yes as i32 }>,
            0,
        >(TestWithHeap::get_allocation_handle(&raw const (*this).base.base));
        rt::object!(
            mixin = BasicPersistent::<Mixin, WeakPersistentPolicy>::construct_mixin_ptr(
                object as *mut Mixin,
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_177_VALUE.p() })
            )
        );
        let header = HeapObjectHeader::from_object(object as *mut rt::c_void);
        rt::object!(
            visitor =
                TestRootMarkingVisitor::construct(MarkingVisitorTest::get_marker(this as *mut MarkingVisitorTest))
        );
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(HeapObjectHeader::is_marked::<
                        { AccessMode::NonAtomic as u8 },
                    >(header)),
                    expected_result: false
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/heap/cppgc/marking-visitor-unittest.cc".as_ptr(),
                            __size: 59,
                            _of: std::marker::PhantomData,
                        },
                        185,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"header.IsMarked()".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
            }
        }
        RootVisitor::trace_mixin(&raw mut (*visitor).base.base.base, mixin);
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(HeapObjectHeader::is_marked::<
                        { AccessMode::NonAtomic as u8 },
                    >(header)),
                    expected_result: false
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/heap/cppgc/marking-visitor-unittest.cc".as_ptr(),
                            __size: 59,
                            _of: std::marker::PhantomData,
                        },
                        189,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"header.IsMarked()".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
            }
        }
    }
}

pub static MARKING_VISITOR_TEST_DONT_MARK_WEAK_PERSISTENT_MIXIN_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_marking_visitor_test_dont_mark_weak_persistent_mixin_test_test_info() {
    *MARKING_VISITOR_TEST_DONT_MARK_WEAK_PERSISTENT_MIXIN_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrMarkingVisitorTestDontMarkWeakPersistentMixinTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"MarkingVisitorTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"DontMarkWeakPersistentMixin".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/heap/cppgc/marking-visitor-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    177,
                );
                t_2.live()
            },
            get_type_id_marking_visitor_test(),
            SuiteApiResolver::<MarkingVisitorTest>::get_set_up_case_or_suite_str(
                c"../../test/unittests/heap/cppgc/marking-visitor-unittest.cc".as_ptr(),
                177,
            ),
            SuiteApiResolver::<MarkingVisitorTest>::get_tear_down_case_or_suite_str(
                c"../../test/unittests/heap/cppgc/marking-visitor-unittest.cc".as_ptr(),
                177,
            ),
            UniquePtrMarkingVisitorTestDontMarkWeakPersistentMixinTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<MarkingVisitorTestDontMarkWeakPersistentMixinTest>>(TestFactoryImplVtable::<MarkingVisitorTestDontMarkWeakPersistentMixinTest>::new_marking_visitor_test_dont_mark_weak_persistent_mixin_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl MarkingVisitorTestDontMarkWeakPersistentMixinTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        MarkingVisitorTest::construct(this as *mut MarkingVisitorTest);
        *(this as *mut *const rt::Table) =
            &raw const MARKING_VISITOR_TEST_DONT_MARK_WEAK_PERSISTENT_MIXIN_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { MarkingVisitorTest::destroy(this as *mut MarkingVisitorTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MarkingVisitorTestDontMarkWeakPersistentMixinTestVtable {
    pub destroy: unsafe fn(*mut MarkingVisitorTestDontMarkWeakPersistentMixinTest),
    pub delete: unsafe fn(*mut MarkingVisitorTestDontMarkWeakPersistentMixinTest),
    pub set_up: unsafe fn(*mut MarkingVisitorTestDontMarkWeakPersistentMixinTest),
    pub tear_down: unsafe fn(*mut MarkingVisitorTestDontMarkWeakPersistentMixinTest),
    pub test_body: unsafe fn(*mut MarkingVisitorTestDontMarkWeakPersistentMixinTest),
    pub setup: unsafe fn(*mut MarkingVisitorTestDontMarkWeakPersistentMixinTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static MARKING_VISITOR_TEST_DONT_MARK_WEAK_PERSISTENT_MIXIN_TEST_VTABLE: rt::Const<(
    rt::VTable<MarkingVisitorTestDontMarkWeakPersistentMixinTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: MarkingVisitorTestDontMarkWeakPersistentMixinTestVtable {
        destroy: MarkingVisitorTestDontMarkWeakPersistentMixinTest::destroy,
        delete: |p0| unsafe {
            MarkingVisitorTestDontMarkWeakPersistentMixinTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: MarkingVisitorTestDontMarkWeakPersistentMixinTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

// In construction objects are not marked.

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GCedWithInConstructionCallback {
    pub _empty: u8,
}

impl GCedWithInConstructionCallback {
    #[inline]
    pub unsafe fn construct<Callback: Copy>(this: *mut Self, callback: Callback)
    where
        Callback: Call_2,
    {
        <Callback as Call_2>::call(&raw const callback, this);
    }
}

impl<Callback: Copy> Construct<Callback> for GCedWithInConstructionCallback
where
    Callback: Call_2,
{
    #[inline(always)]
    unsafe fn construct(this: *mut Self, callback: Callback) {
        GCedWithInConstructionCallback::construct::<Callback>(this, callback)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MixinWithInConstructionCallback {
    pub base: GarbageCollectedMixin,
}

impl MixinWithInConstructionCallback {
    #[inline]
    pub unsafe fn construct<Callback: Copy>(this: *mut Self, callback: Callback)
    where
        Callback: Call,
    {
        *(this as *mut GarbageCollectedMixin) = GarbageCollectedMixin::new();
        (*this).base.vptr = &raw const MIXIN_WITH_IN_CONSTRUCTION_CALLBACK_VTABLE.0.0.slots as *const rt::Table;
        <Callback as Call>::call(&raw const callback, this);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MixinWithInConstructionCallbackVtable {
    pub trace: unsafe fn(*const MixinWithInConstructionCallback, *mut Visitor),
}

pub static MIXIN_WITH_IN_CONSTRUCTION_CALLBACK_VTABLE: rt::Const<(rt::VTable<MixinWithInConstructionCallbackVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: MixinWithInConstructionCallbackVtable {
            trace: |p0, p1| unsafe { GarbageCollectedMixin::trace(p0 as *const GarbageCollectedMixin, p1) },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GCedWithMixinWithInConstructionCallback {
    pub base: MixinWithInConstructionCallback,
}

impl GCedWithMixinWithInConstructionCallback {
    #[inline]
    pub unsafe fn construct<Callback: Copy>(this: *mut Self, callback: Callback)
    where
        Callback: Call,
    {
        MixinWithInConstructionCallback::construct::<Callback>(this as *mut MixinWithInConstructionCallback, callback);
        (*this).base.base.vptr =
            &raw const G_CED_WITH_MIXIN_WITH_IN_CONSTRUCTION_CALLBACK_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn trace(this: *const Self, p1: *mut Visitor) {}
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GCedWithMixinWithInConstructionCallbackVtable {
    pub trace: unsafe fn(*const GCedWithMixinWithInConstructionCallback, *mut Visitor),
}

pub static G_CED_WITH_MIXIN_WITH_IN_CONSTRUCTION_CALLBACK_VTABLE: rt::Const<(
    rt::VTable<GCedWithMixinWithInConstructionCallbackVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: GCedWithMixinWithInConstructionCallbackVtable { trace: GCedWithMixinWithInConstructionCallback::trace },
},));

impl<Callback: Copy> Construct<Callback> for GCedWithMixinWithInConstructionCallback
where
    Callback: Call,
{
    #[inline(always)]
    unsafe fn construct(this: *mut Self, callback: Callback) {
        GCedWithMixinWithInConstructionCallback::construct::<Callback>(this, callback)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MarkingVisitorTestMarkMemberInConstructionTest {
    pub base: MarkingVisitorTest,
}

impl MarkingVisitorTestMarkMemberInConstructionTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::object!(
            visitor = TestMarkingVisitor::construct(MarkingVisitorTest::get_marker(this as *mut MarkingVisitorTest))
        );
        let gced = make_garbage_collected_2::<
            *mut MarkingVisitorTestMarkMemberInConstructionTestTestBodyClosure,
            GCedWithInConstructionCallback,
            MarkingVisitorTestMarkMemberInConstructionTestTestBodyClosure,
            { CanContainMixins::No as i32 },
        >(
            TestWithHeap::get_allocation_handle(&raw const (*this).base.base),
            &mut MarkingVisitorTestMarkMemberInConstructionTestTestBodyClosure { visitor },
        );
        let header = HeapObjectHeader::from_object(gced as *mut rt::c_void);
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(ExternalMarkingWorklist::contains_non_atomic(
                        MarkingStateBase::not_fully_constructed_worklist(
                            TestMarkingVisitor::marking_state(visitor) as *mut MarkingStateBase
                        ),
                        header
                    )),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/heap/cppgc/marking-visitor-unittest.cc".as_ptr(),
                            __size: 59,
                            _of: std::marker::PhantomData,
                        },
                        236,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"visitor.marking_state().not_fully_constructed_worklist().Contains( &header)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(HeapObjectHeader::is_marked::<
                        { AccessMode::NonAtomic as u8 },
                    >(header)),
                    expected_result: false
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/heap/cppgc/marking-visitor-unittest.cc".as_ptr(),
                            __size: 59,
                            _of: std::marker::PhantomData,
                        },
                        237,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"header.IsMarked()".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
            }
        }
    }
}

pub static MARKING_VISITOR_TEST_MARK_MEMBER_IN_CONSTRUCTION_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_marking_visitor_test_mark_member_in_construction_test_test_info() {
    *MARKING_VISITOR_TEST_MARK_MEMBER_IN_CONSTRUCTION_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrMarkingVisitorTestMarkMemberInConstructionTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"MarkingVisitorTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"MarkMemberInConstruction".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/heap/cppgc/marking-visitor-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    225,
                );
                t_2.live()
            },
            get_type_id_marking_visitor_test(),
            SuiteApiResolver::<MarkingVisitorTest>::get_set_up_case_or_suite_str(
                c"../../test/unittests/heap/cppgc/marking-visitor-unittest.cc".as_ptr(),
                225,
            ),
            SuiteApiResolver::<MarkingVisitorTest>::get_tear_down_case_or_suite_str(
                c"../../test/unittests/heap/cppgc/marking-visitor-unittest.cc".as_ptr(),
                225,
            ),
            UniquePtrMarkingVisitorTestMarkMemberInConstructionTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<MarkingVisitorTestMarkMemberInConstructionTest>>(TestFactoryImplVtable::<MarkingVisitorTestMarkMemberInConstructionTest>::new_marking_visitor_test_mark_member_in_construction_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MarkingVisitorTestMarkMemberInConstructionTestTestBodyClosure {
    pub visitor: *mut TestMarkingVisitor,
}

impl MarkingVisitorTestMarkMemberInConstructionTestTestBodyClosure {
    #[inline]
    pub unsafe fn call(this: *const Self, obj: *mut GCedWithInConstructionCallback) {
        rt::local!(object = BasicMemberGCedWithInConstructionCallbackStrongMemberTag::construct(obj));
        Visitor::trace::<GCedWithInConstructionCallback>(&raw mut (*(*this).visitor).base.base.base.base, object);
    }
}

impl MarkingVisitorTestMarkMemberInConstructionTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        MarkingVisitorTest::construct(this as *mut MarkingVisitorTest);
        *(this as *mut *const rt::Table) =
            &raw const MARKING_VISITOR_TEST_MARK_MEMBER_IN_CONSTRUCTION_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { MarkingVisitorTest::destroy(this as *mut MarkingVisitorTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MarkingVisitorTestMarkMemberInConstructionTestVtable {
    pub destroy: unsafe fn(*mut MarkingVisitorTestMarkMemberInConstructionTest),
    pub delete: unsafe fn(*mut MarkingVisitorTestMarkMemberInConstructionTest),
    pub set_up: unsafe fn(*mut MarkingVisitorTestMarkMemberInConstructionTest),
    pub tear_down: unsafe fn(*mut MarkingVisitorTestMarkMemberInConstructionTest),
    pub test_body: unsafe fn(*mut MarkingVisitorTestMarkMemberInConstructionTest),
    pub setup: unsafe fn(*mut MarkingVisitorTestMarkMemberInConstructionTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static MARKING_VISITOR_TEST_MARK_MEMBER_IN_CONSTRUCTION_TEST_VTABLE: rt::Const<(
    rt::VTable<MarkingVisitorTestMarkMemberInConstructionTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: MarkingVisitorTestMarkMemberInConstructionTestVtable {
        destroy: MarkingVisitorTestMarkMemberInConstructionTest::destroy,
        delete: |p0| unsafe {
            MarkingVisitorTestMarkMemberInConstructionTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: MarkingVisitorTestMarkMemberInConstructionTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

pub trait Call_2: Sized {
    unsafe fn call(this: *const Self, obj: *mut GCedWithInConstructionCallback);
}

impl Call_2 for MarkingVisitorTestMarkMemberInConstructionTestTestBodyClosure {
    #[inline(always)]
    unsafe fn call(this: *const Self, obj: *mut GCedWithInConstructionCallback) {
        MarkingVisitorTestMarkMemberInConstructionTestTestBodyClosure::call(this, obj)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MarkingVisitorTestMarkMemberMixinInConstructionTest {
    pub base: MarkingVisitorTest,
}

impl MarkingVisitorTestMarkMemberMixinInConstructionTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::object!(
            visitor = TestMarkingVisitor::construct(MarkingVisitorTest::get_marker(this as *mut MarkingVisitorTest))
        );
        let gced = make_garbage_collected_2::<
            *mut MarkingVisitorTestMarkMemberMixinInConstructionTestTestBodyClosure,
            GCedWithMixinWithInConstructionCallback,
            MarkingVisitorTestMarkMemberMixinInConstructionTestTestBodyClosure,
            { CanContainMixins::Yes as i32 },
        >(
            TestWithHeap::get_allocation_handle(&raw const (*this).base.base),
            &mut MarkingVisitorTestMarkMemberMixinInConstructionTestTestBodyClosure { visitor },
        );
        let header = HeapObjectHeader::from_object(gced as *mut rt::c_void);
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(ExternalMarkingWorklist::contains_non_atomic(
                        MarkingStateBase::not_fully_constructed_worklist(
                            TestMarkingVisitor::marking_state(visitor) as *mut MarkingStateBase
                        ),
                        header
                    )),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/heap/cppgc/marking-visitor-unittest.cc".as_ptr(),
                            __size: 59,
                            _of: std::marker::PhantomData,
                        },
                        251,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"visitor.marking_state().not_fully_constructed_worklist().Contains( &header)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(HeapObjectHeader::is_marked::<
                        { AccessMode::NonAtomic as u8 },
                    >(header)),
                    expected_result: false
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/heap/cppgc/marking-visitor-unittest.cc".as_ptr(),
                            __size: 59,
                            _of: std::marker::PhantomData,
                        },
                        252,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"header.IsMarked()".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
            }
        }
    }
}

pub static MARKING_VISITOR_TEST_MARK_MEMBER_MIXIN_IN_CONSTRUCTION_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_marking_visitor_test_mark_member_mixin_in_construction_test_test_info() {
    *MARKING_VISITOR_TEST_MARK_MEMBER_MIXIN_IN_CONSTRUCTION_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrMarkingVisitorTestMarkMemberMixinInConstructionTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"MarkingVisitorTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"MarkMemberMixinInConstruction".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/heap/cppgc/marking-visitor-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    240,
                );
                t_2.live()
            },
            get_type_id_marking_visitor_test(),
            SuiteApiResolver::<MarkingVisitorTest>::get_set_up_case_or_suite_str(
                c"../../test/unittests/heap/cppgc/marking-visitor-unittest.cc".as_ptr(),
                240,
            ),
            SuiteApiResolver::<MarkingVisitorTest>::get_tear_down_case_or_suite_str(
                c"../../test/unittests/heap/cppgc/marking-visitor-unittest.cc".as_ptr(),
                240,
            ),
            UniquePtrMarkingVisitorTestMarkMemberMixinInConstructionTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<MarkingVisitorTestMarkMemberMixinInConstructionTest>>(TestFactoryImplVtable::<MarkingVisitorTestMarkMemberMixinInConstructionTest>::new_marking_visitor_test_mark_member_mixin_in_construction_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MarkingVisitorTestMarkMemberMixinInConstructionTestTestBodyClosure {
    pub visitor: *mut TestMarkingVisitor,
}

impl MarkingVisitorTestMarkMemberMixinInConstructionTestTestBodyClosure {
    #[inline]
    pub unsafe fn call(this: *const Self, obj: *mut MixinWithInConstructionCallback) {
        rt::local!(mixin = BasicMemberMixinWithInConstructionCallbackStrongMemberTag::construct(obj));
        Visitor::trace_2::<MixinWithInConstructionCallback>(&raw mut (*(*this).visitor).base.base.base.base, mixin);
    }
}

impl MarkingVisitorTestMarkMemberMixinInConstructionTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        MarkingVisitorTest::construct(this as *mut MarkingVisitorTest);
        *(this as *mut *const rt::Table) =
            &raw const MARKING_VISITOR_TEST_MARK_MEMBER_MIXIN_IN_CONSTRUCTION_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { MarkingVisitorTest::destroy(this as *mut MarkingVisitorTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MarkingVisitorTestMarkMemberMixinInConstructionTestVtable {
    pub destroy: unsafe fn(*mut MarkingVisitorTestMarkMemberMixinInConstructionTest),
    pub delete: unsafe fn(*mut MarkingVisitorTestMarkMemberMixinInConstructionTest),
    pub set_up: unsafe fn(*mut MarkingVisitorTestMarkMemberMixinInConstructionTest),
    pub tear_down: unsafe fn(*mut MarkingVisitorTestMarkMemberMixinInConstructionTest),
    pub test_body: unsafe fn(*mut MarkingVisitorTestMarkMemberMixinInConstructionTest),
    pub setup:
        unsafe fn(*mut MarkingVisitorTestMarkMemberMixinInConstructionTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static MARKING_VISITOR_TEST_MARK_MEMBER_MIXIN_IN_CONSTRUCTION_TEST_VTABLE: rt::Const<(
    rt::VTable<MarkingVisitorTestMarkMemberMixinInConstructionTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: MarkingVisitorTestMarkMemberMixinInConstructionTestVtable {
        destroy: MarkingVisitorTestMarkMemberMixinInConstructionTest::destroy,
        delete: |p0| unsafe {
            MarkingVisitorTestMarkMemberMixinInConstructionTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: MarkingVisitorTestMarkMemberMixinInConstructionTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

pub trait Call: Sized {
    unsafe fn call(this: *const Self, obj: *mut MixinWithInConstructionCallback);
}

impl Call for MarkingVisitorTestMarkMemberMixinInConstructionTestTestBodyClosure {
    #[inline(always)]
    unsafe fn call(this: *const Self, obj: *mut MixinWithInConstructionCallback) {
        MarkingVisitorTestMarkMemberMixinInConstructionTestTestBodyClosure::call(this, obj)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MarkingVisitorTestDontMarkWeakMemberInConstructionTest {
    pub base: MarkingVisitorTest,
}

impl MarkingVisitorTestDontMarkWeakMemberInConstructionTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::object!(
            visitor = TestMarkingVisitor::construct(MarkingVisitorTest::get_marker(this as *mut MarkingVisitorTest))
        );
        let gced = make_garbage_collected_2::<
            *mut MarkingVisitorTestDontMarkWeakMemberInConstructionTestTestBodyClosure,
            GCedWithInConstructionCallback,
            MarkingVisitorTestDontMarkWeakMemberInConstructionTestTestBodyClosure,
            { CanContainMixins::No as i32 },
        >(
            TestWithHeap::get_allocation_handle(&raw const (*this).base.base),
            &mut MarkingVisitorTestDontMarkWeakMemberInConstructionTestTestBodyClosure { visitor },
        );
        let header = HeapObjectHeader::from_object(gced as *mut rt::c_void);
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(ExternalMarkingWorklist::contains_non_atomic(
                        MarkingStateBase::not_fully_constructed_worklist(
                            TestMarkingVisitor::marking_state(visitor) as *mut MarkingStateBase
                        ),
                        header
                    )),
                    expected_result: false
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/heap/cppgc/marking-visitor-unittest.cc".as_ptr(),
                            __size: 59,
                            _of: std::marker::PhantomData,
                        },
                        267,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"visitor.marking_state().not_fully_constructed_worklist().Contains( &header)".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(HeapObjectHeader::is_marked::<
                        { AccessMode::NonAtomic as u8 },
                    >(header)),
                    expected_result: false
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/heap/cppgc/marking-visitor-unittest.cc".as_ptr(),
                            __size: 59,
                            _of: std::marker::PhantomData,
                        },
                        268,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"header.IsMarked()".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
            }
        }
    }
}

pub static MARKING_VISITOR_TEST_DONT_MARK_WEAK_MEMBER_IN_CONSTRUCTION_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_marking_visitor_test_dont_mark_weak_member_in_construction_test_test_info() {
    *MARKING_VISITOR_TEST_DONT_MARK_WEAK_MEMBER_IN_CONSTRUCTION_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrMarkingVisitorTestDontMarkWeakMemberInConstructionTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"MarkingVisitorTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"DontMarkWeakMemberInConstruction".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/heap/cppgc/marking-visitor-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    255,
                );
                t_2.live()
            },
            get_type_id_marking_visitor_test(),
            SuiteApiResolver::<MarkingVisitorTest>::get_set_up_case_or_suite_str(
                c"../../test/unittests/heap/cppgc/marking-visitor-unittest.cc".as_ptr(),
                255,
            ),
            SuiteApiResolver::<MarkingVisitorTest>::get_tear_down_case_or_suite_str(
                c"../../test/unittests/heap/cppgc/marking-visitor-unittest.cc".as_ptr(),
                255,
            ),
            UniquePtrMarkingVisitorTestDontMarkWeakMemberInConstructionTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<MarkingVisitorTestDontMarkWeakMemberInConstructionTest>>(TestFactoryImplVtable::<MarkingVisitorTestDontMarkWeakMemberInConstructionTest>::new_marking_visitor_test_dont_mark_weak_member_in_construction_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MarkingVisitorTestDontMarkWeakMemberInConstructionTestTestBodyClosure {
    pub visitor: *mut TestMarkingVisitor,
}

impl MarkingVisitorTestDontMarkWeakMemberInConstructionTestTestBodyClosure {
    #[inline]
    pub unsafe fn call(this: *const Self, obj: *mut GCedWithInConstructionCallback) {
        rt::local!(object = BasicMemberGCedWithInConstructionCallbackWeakMemberTag::construct(obj));
        Visitor::trace_g_ced_with_in_construction_callback(&raw mut (*(*this).visitor).base.base.base.base, object);
    }
}

impl MarkingVisitorTestDontMarkWeakMemberInConstructionTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        MarkingVisitorTest::construct(this as *mut MarkingVisitorTest);
        *(this as *mut *const rt::Table) =
            &raw const MARKING_VISITOR_TEST_DONT_MARK_WEAK_MEMBER_IN_CONSTRUCTION_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { MarkingVisitorTest::destroy(this as *mut MarkingVisitorTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MarkingVisitorTestDontMarkWeakMemberInConstructionTestVtable {
    pub destroy: unsafe fn(*mut MarkingVisitorTestDontMarkWeakMemberInConstructionTest),
    pub delete: unsafe fn(*mut MarkingVisitorTestDontMarkWeakMemberInConstructionTest),
    pub set_up: unsafe fn(*mut MarkingVisitorTestDontMarkWeakMemberInConstructionTest),
    pub tear_down: unsafe fn(*mut MarkingVisitorTestDontMarkWeakMemberInConstructionTest),
    pub test_body: unsafe fn(*mut MarkingVisitorTestDontMarkWeakMemberInConstructionTest),
    pub setup:
        unsafe fn(*mut MarkingVisitorTestDontMarkWeakMemberInConstructionTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static MARKING_VISITOR_TEST_DONT_MARK_WEAK_MEMBER_IN_CONSTRUCTION_TEST_VTABLE: rt::Const<(
    rt::VTable<MarkingVisitorTestDontMarkWeakMemberInConstructionTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: MarkingVisitorTestDontMarkWeakMemberInConstructionTestVtable {
        destroy: MarkingVisitorTestDontMarkWeakMemberInConstructionTest::destroy,
        delete: |p0| unsafe {
            MarkingVisitorTestDontMarkWeakMemberInConstructionTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: MarkingVisitorTestDontMarkWeakMemberInConstructionTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

impl Call_2 for MarkingVisitorTestDontMarkWeakMemberInConstructionTestTestBodyClosure {
    #[inline(always)]
    unsafe fn call(this: *const Self, obj: *mut GCedWithInConstructionCallback) {
        MarkingVisitorTestDontMarkWeakMemberInConstructionTestTestBodyClosure::call(this, obj)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MarkingVisitorTestDontMarkWeakMemberMixinInConstructionTest {
    pub base: MarkingVisitorTest,
}

impl MarkingVisitorTestDontMarkWeakMemberMixinInConstructionTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::object!(
            visitor = TestMarkingVisitor::construct(MarkingVisitorTest::get_marker(this as *mut MarkingVisitorTest))
        );
        let gced = make_garbage_collected_2::<
            *mut MarkingVisitorTestDontMarkWeakMemberMixinInConstructionTestTestBodyClosure,
            GCedWithMixinWithInConstructionCallback,
            MarkingVisitorTestDontMarkWeakMemberMixinInConstructionTestTestBodyClosure,
            { CanContainMixins::Yes as i32 },
        >(
            TestWithHeap::get_allocation_handle(&raw const (*this).base.base),
            &mut MarkingVisitorTestDontMarkWeakMemberMixinInConstructionTestTestBodyClosure { visitor },
        );
        let header = HeapObjectHeader::from_object(gced as *mut rt::c_void);
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(ExternalMarkingWorklist::contains_non_atomic(
                        MarkingStateBase::not_fully_constructed_worklist(
                            TestMarkingVisitor::marking_state(visitor) as *mut MarkingStateBase
                        ),
                        header
                    )),
                    expected_result: false
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/heap/cppgc/marking-visitor-unittest.cc".as_ptr(),
                            __size: 59,
                            _of: std::marker::PhantomData,
                        },
                        283,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"visitor.marking_state().not_fully_constructed_worklist().Contains( &header)".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(HeapObjectHeader::is_marked::<
                        { AccessMode::NonAtomic as u8 },
                    >(header)),
                    expected_result: false
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/heap/cppgc/marking-visitor-unittest.cc".as_ptr(),
                            __size: 59,
                            _of: std::marker::PhantomData,
                        },
                        284,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"header.IsMarked()".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
            }
        }
    }
}

pub static MARKING_VISITOR_TEST_DONT_MARK_WEAK_MEMBER_MIXIN_IN_CONSTRUCTION_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_marking_visitor_test_dont_mark_weak_member_mixin_in_construction_test_test_info() {
    *MARKING_VISITOR_TEST_DONT_MARK_WEAK_MEMBER_MIXIN_IN_CONSTRUCTION_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrMarkingVisitorTestDontMarkWeakMemberMixinInConstructionTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"MarkingVisitorTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"DontMarkWeakMemberMixinInConstruction".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/heap/cppgc/marking-visitor-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    271,
                );
                t_2.live()
            },
            get_type_id_marking_visitor_test(),
            SuiteApiResolver::<MarkingVisitorTest>::get_set_up_case_or_suite_str(
                c"../../test/unittests/heap/cppgc/marking-visitor-unittest.cc".as_ptr(),
                271,
            ),
            SuiteApiResolver::<MarkingVisitorTest>::get_tear_down_case_or_suite_str(
                c"../../test/unittests/heap/cppgc/marking-visitor-unittest.cc".as_ptr(),
                271,
            ),
            UniquePtrMarkingVisitorTestDontMarkWeakMemberMixinInConstructionTest::release({
                *t_4.p() = make_unique::<
                    TestFactoryImplVtable<MarkingVisitorTestDontMarkWeakMemberMixinInConstructionTest>,
                >(TestFactoryImplVtable::<
                    MarkingVisitorTestDontMarkWeakMemberMixinInConstructionTest,
                >::new_marking_visitor_test_dont_mark_weak_member_mixin_in_construction_test(
                ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MarkingVisitorTestDontMarkWeakMemberMixinInConstructionTestTestBodyClosure {
    pub visitor: *mut TestMarkingVisitor,
}

impl MarkingVisitorTestDontMarkWeakMemberMixinInConstructionTestTestBodyClosure {
    #[inline]
    pub unsafe fn call(this: *const Self, obj: *mut MixinWithInConstructionCallback) {
        rt::local!(mixin = BasicMemberMixinWithInConstructionCallbackWeakMemberTag::construct(obj));
        Visitor::trace_mixin_with_in_construction_callback(&raw mut (*(*this).visitor).base.base.base.base, mixin);
    }
}

impl MarkingVisitorTestDontMarkWeakMemberMixinInConstructionTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        MarkingVisitorTest::construct(this as *mut MarkingVisitorTest);
        *(this as *mut *const rt::Table) =
            &raw const MARKING_VISITOR_TEST_DONT_MARK_WEAK_MEMBER_MIXIN_IN_CONSTRUCTION_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { MarkingVisitorTest::destroy(this as *mut MarkingVisitorTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MarkingVisitorTestDontMarkWeakMemberMixinInConstructionTestVtable {
    pub destroy: unsafe fn(*mut MarkingVisitorTestDontMarkWeakMemberMixinInConstructionTest),
    pub delete: unsafe fn(*mut MarkingVisitorTestDontMarkWeakMemberMixinInConstructionTest),
    pub set_up: unsafe fn(*mut MarkingVisitorTestDontMarkWeakMemberMixinInConstructionTest),
    pub tear_down: unsafe fn(*mut MarkingVisitorTestDontMarkWeakMemberMixinInConstructionTest),
    pub test_body: unsafe fn(*mut MarkingVisitorTestDontMarkWeakMemberMixinInConstructionTest),
    pub setup: unsafe fn(
        *mut MarkingVisitorTestDontMarkWeakMemberMixinInConstructionTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static MARKING_VISITOR_TEST_DONT_MARK_WEAK_MEMBER_MIXIN_IN_CONSTRUCTION_TEST_VTABLE: rt::Const<(
    rt::VTable<MarkingVisitorTestDontMarkWeakMemberMixinInConstructionTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: MarkingVisitorTestDontMarkWeakMemberMixinInConstructionTestVtable {
        destroy: MarkingVisitorTestDontMarkWeakMemberMixinInConstructionTest::destroy,
        delete: |p0| unsafe {
            MarkingVisitorTestDontMarkWeakMemberMixinInConstructionTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: MarkingVisitorTestDontMarkWeakMemberMixinInConstructionTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

impl Call for MarkingVisitorTestDontMarkWeakMemberMixinInConstructionTestTestBodyClosure {
    #[inline(always)]
    unsafe fn call(this: *const Self, obj: *mut MixinWithInConstructionCallback) {
        MarkingVisitorTestDontMarkWeakMemberMixinInConstructionTestTestBodyClosure::call(this, obj)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MarkingVisitorTestMarkPersistentInConstructionTest {
    pub base: MarkingVisitorTest,
}

impl MarkingVisitorTestMarkPersistentInConstructionTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::object!(
            visitor =
                TestRootMarkingVisitor::construct(MarkingVisitorTest::get_marker(this as *mut MarkingVisitorTest))
        );
        let gced = make_garbage_collected_2::<
            *mut MarkingVisitorTestMarkPersistentInConstructionTestTestBodyClosure,
            GCedWithInConstructionCallback,
            MarkingVisitorTestMarkPersistentInConstructionTestTestBodyClosure,
            { CanContainMixins::No as i32 },
        >(
            TestWithHeap::get_allocation_handle(&raw const (*this).base.base),
            &mut MarkingVisitorTestMarkPersistentInConstructionTestTestBodyClosure { visitor },
        );
        let header = HeapObjectHeader::from_object(gced as *mut rt::c_void);
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(ExternalMarkingWorklist::contains_non_atomic(
                        MarkingStateBase::not_fully_constructed_worklist(
                            TestRootMarkingVisitor::marking_state(visitor) as *mut MarkingStateBase
                        ),
                        header
                    )),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/heap/cppgc/marking-visitor-unittest.cc".as_ptr(),
                            __size: 59,
                            _of: std::marker::PhantomData,
                        },
                        298,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"visitor.marking_state().not_fully_constructed_worklist().Contains( &header)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(HeapObjectHeader::is_marked::<
                        { AccessMode::NonAtomic as u8 },
                    >(header)),
                    expected_result: false
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/heap/cppgc/marking-visitor-unittest.cc".as_ptr(),
                            __size: 59,
                            _of: std::marker::PhantomData,
                        },
                        299,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"header.IsMarked()".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
            }
        }
    }
}

pub static MARKING_VISITOR_TEST_MARK_PERSISTENT_IN_CONSTRUCTION_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_marking_visitor_test_mark_persistent_in_construction_test_test_info() {
    *MARKING_VISITOR_TEST_MARK_PERSISTENT_IN_CONSTRUCTION_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrMarkingVisitorTestMarkPersistentInConstructionTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"MarkingVisitorTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"MarkPersistentInConstruction".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/heap/cppgc/marking-visitor-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    287,
                );
                t_2.live()
            },
            get_type_id_marking_visitor_test(),
            SuiteApiResolver::<MarkingVisitorTest>::get_set_up_case_or_suite_str(
                c"../../test/unittests/heap/cppgc/marking-visitor-unittest.cc".as_ptr(),
                287,
            ),
            SuiteApiResolver::<MarkingVisitorTest>::get_tear_down_case_or_suite_str(
                c"../../test/unittests/heap/cppgc/marking-visitor-unittest.cc".as_ptr(),
                287,
            ),
            UniquePtrMarkingVisitorTestMarkPersistentInConstructionTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<MarkingVisitorTestMarkPersistentInConstructionTest>>(TestFactoryImplVtable::<MarkingVisitorTestMarkPersistentInConstructionTest>::new_marking_visitor_test_mark_persistent_in_construction_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MarkingVisitorTestMarkPersistentInConstructionTestTestBodyClosure {
    pub visitor: *mut TestRootMarkingVisitor,
}

impl MarkingVisitorTestMarkPersistentInConstructionTestTestBodyClosure {
    #[inline]
    pub unsafe fn call(this: *const Self, obj: *mut GCedWithInConstructionCallback) {
        rt::object!(object = BasicPersistent::<GCedWithInConstructionCallback, StrongPersistentPolicy>::construct_g_ced_with_in_construction_callback(obj, SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_558_VALUE.p() })));
        RootVisitor::trace::<GCedWithInConstructionCallback>(&raw mut (*(*this).visitor).base.base.base, object);
    }
}

impl MarkingVisitorTestMarkPersistentInConstructionTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        MarkingVisitorTest::construct(this as *mut MarkingVisitorTest);
        *(this as *mut *const rt::Table) =
            &raw const MARKING_VISITOR_TEST_MARK_PERSISTENT_IN_CONSTRUCTION_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { MarkingVisitorTest::destroy(this as *mut MarkingVisitorTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MarkingVisitorTestMarkPersistentInConstructionTestVtable {
    pub destroy: unsafe fn(*mut MarkingVisitorTestMarkPersistentInConstructionTest),
    pub delete: unsafe fn(*mut MarkingVisitorTestMarkPersistentInConstructionTest),
    pub set_up: unsafe fn(*mut MarkingVisitorTestMarkPersistentInConstructionTest),
    pub tear_down: unsafe fn(*mut MarkingVisitorTestMarkPersistentInConstructionTest),
    pub test_body: unsafe fn(*mut MarkingVisitorTestMarkPersistentInConstructionTest),
    pub setup: unsafe fn(*mut MarkingVisitorTestMarkPersistentInConstructionTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static MARKING_VISITOR_TEST_MARK_PERSISTENT_IN_CONSTRUCTION_TEST_VTABLE: rt::Const<(
    rt::VTable<MarkingVisitorTestMarkPersistentInConstructionTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: MarkingVisitorTestMarkPersistentInConstructionTestVtable {
        destroy: MarkingVisitorTestMarkPersistentInConstructionTest::destroy,
        delete: |p0| unsafe {
            MarkingVisitorTestMarkPersistentInConstructionTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: MarkingVisitorTestMarkPersistentInConstructionTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

impl Call_2 for MarkingVisitorTestMarkPersistentInConstructionTestTestBodyClosure {
    #[inline(always)]
    unsafe fn call(this: *const Self, obj: *mut GCedWithInConstructionCallback) {
        MarkingVisitorTestMarkPersistentInConstructionTestTestBodyClosure::call(this, obj)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MarkingVisitorTestMarkPersistentMixinInConstructionTest {
    pub base: MarkingVisitorTest,
}

impl MarkingVisitorTestMarkPersistentMixinInConstructionTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::object!(
            visitor =
                TestRootMarkingVisitor::construct(MarkingVisitorTest::get_marker(this as *mut MarkingVisitorTest))
        );
        let gced = make_garbage_collected_2::<
            *mut MarkingVisitorTestMarkPersistentMixinInConstructionTestTestBodyClosure,
            GCedWithMixinWithInConstructionCallback,
            MarkingVisitorTestMarkPersistentMixinInConstructionTestTestBodyClosure,
            { CanContainMixins::Yes as i32 },
        >(
            TestWithHeap::get_allocation_handle(&raw const (*this).base.base),
            &mut MarkingVisitorTestMarkPersistentMixinInConstructionTestTestBodyClosure { visitor },
        );
        let header = HeapObjectHeader::from_object(gced as *mut rt::c_void);
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(ExternalMarkingWorklist::contains_non_atomic(
                        MarkingStateBase::not_fully_constructed_worklist(
                            TestRootMarkingVisitor::marking_state(visitor) as *mut MarkingStateBase
                        ),
                        header
                    )),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/heap/cppgc/marking-visitor-unittest.cc".as_ptr(),
                            __size: 59,
                            _of: std::marker::PhantomData,
                        },
                        313,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"visitor.marking_state().not_fully_constructed_worklist().Contains( &header)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(HeapObjectHeader::is_marked::<
                        { AccessMode::NonAtomic as u8 },
                    >(header)),
                    expected_result: false
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/heap/cppgc/marking-visitor-unittest.cc".as_ptr(),
                            __size: 59,
                            _of: std::marker::PhantomData,
                        },
                        314,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"header.IsMarked()".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
            }
        }
    }
}

pub static MARKING_VISITOR_TEST_MARK_PERSISTENT_MIXIN_IN_CONSTRUCTION_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_marking_visitor_test_mark_persistent_mixin_in_construction_test_test_info() {
    *MARKING_VISITOR_TEST_MARK_PERSISTENT_MIXIN_IN_CONSTRUCTION_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrMarkingVisitorTestMarkPersistentMixinInConstructionTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"MarkingVisitorTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"MarkPersistentMixinInConstruction".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/heap/cppgc/marking-visitor-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    302,
                );
                t_2.live()
            },
            get_type_id_marking_visitor_test(),
            SuiteApiResolver::<MarkingVisitorTest>::get_set_up_case_or_suite_str(
                c"../../test/unittests/heap/cppgc/marking-visitor-unittest.cc".as_ptr(),
                302,
            ),
            SuiteApiResolver::<MarkingVisitorTest>::get_tear_down_case_or_suite_str(
                c"../../test/unittests/heap/cppgc/marking-visitor-unittest.cc".as_ptr(),
                302,
            ),
            UniquePtrMarkingVisitorTestMarkPersistentMixinInConstructionTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<MarkingVisitorTestMarkPersistentMixinInConstructionTest>>(TestFactoryImplVtable::<MarkingVisitorTestMarkPersistentMixinInConstructionTest>::new_marking_visitor_test_mark_persistent_mixin_in_construction_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MarkingVisitorTestMarkPersistentMixinInConstructionTestTestBodyClosure {
    pub visitor: *mut TestRootMarkingVisitor,
}

impl MarkingVisitorTestMarkPersistentMixinInConstructionTestTestBodyClosure {
    #[inline]
    pub unsafe fn call(this: *const Self, obj: *mut MixinWithInConstructionCallback) {
        rt::object!(mixin = BasicPersistent::<MixinWithInConstructionCallback, StrongPersistentPolicy>::construct_mixin_with_in_construction_callback(obj, SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_364_VALUE.p() })));
        RootVisitor::trace_basic_persistent::<MixinWithInConstructionCallback>(
            &raw mut (*(*this).visitor).base.base.base,
            mixin,
        );
    }
}

impl MarkingVisitorTestMarkPersistentMixinInConstructionTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        MarkingVisitorTest::construct(this as *mut MarkingVisitorTest);
        *(this as *mut *const rt::Table) =
            &raw const MARKING_VISITOR_TEST_MARK_PERSISTENT_MIXIN_IN_CONSTRUCTION_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { MarkingVisitorTest::destroy(this as *mut MarkingVisitorTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MarkingVisitorTestMarkPersistentMixinInConstructionTestVtable {
    pub destroy: unsafe fn(*mut MarkingVisitorTestMarkPersistentMixinInConstructionTest),
    pub delete: unsafe fn(*mut MarkingVisitorTestMarkPersistentMixinInConstructionTest),
    pub set_up: unsafe fn(*mut MarkingVisitorTestMarkPersistentMixinInConstructionTest),
    pub tear_down: unsafe fn(*mut MarkingVisitorTestMarkPersistentMixinInConstructionTest),
    pub test_body: unsafe fn(*mut MarkingVisitorTestMarkPersistentMixinInConstructionTest),
    pub setup:
        unsafe fn(*mut MarkingVisitorTestMarkPersistentMixinInConstructionTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static MARKING_VISITOR_TEST_MARK_PERSISTENT_MIXIN_IN_CONSTRUCTION_TEST_VTABLE: rt::Const<(
    rt::VTable<MarkingVisitorTestMarkPersistentMixinInConstructionTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: MarkingVisitorTestMarkPersistentMixinInConstructionTestVtable {
        destroy: MarkingVisitorTestMarkPersistentMixinInConstructionTest::destroy,
        delete: |p0| unsafe {
            MarkingVisitorTestMarkPersistentMixinInConstructionTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: MarkingVisitorTestMarkPersistentMixinInConstructionTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

impl Call for MarkingVisitorTestMarkPersistentMixinInConstructionTestTestBodyClosure {
    #[inline(always)]
    unsafe fn call(this: *const Self, obj: *mut MixinWithInConstructionCallback) {
        MarkingVisitorTestMarkPersistentMixinInConstructionTestTestBodyClosure::call(this, obj)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MarkingVisitorTestStrongTracingMarksWeakMemberTest {
    pub base: MarkingVisitorTest,
}

impl MarkingVisitorTestStrongTracingMarksWeakMemberTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::local!(
            object = BasicMemberGCedWeakMemberTag::construct(make_garbage_collected_allocation_handle_3::<
                GCed,
                MakeGarbageCollectedTraitInternalAllocationDispatcher<GCed, { CanContainMixins::No as i32 }>,
                0,
            >(TestWithHeap::get_allocation_handle(
                &raw const (*this).base.base
            )))
        );
        let header =
            HeapObjectHeader::from_object(BasicMemberGCedWeakMemberTag::to_g_ced_ptr(object) as *mut rt::c_void);
        rt::object!(
            visitor = TestMarkingVisitor::construct(MarkingVisitorTest::get_marker(this as *mut MarkingVisitorTest))
        );
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(HeapObjectHeader::is_marked::<
                        { AccessMode::NonAtomic as u8 },
                    >(header)),
                    expected_result: false
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/heap/cppgc/marking-visitor-unittest.cc".as_ptr(),
                            __size: 59,
                            _of: std::marker::PhantomData,
                        },
                        323,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"header.IsMarked()".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
            }
        }
        Visitor::trace_strongly::<GCed>(&raw mut (*visitor).base.base.base.base, object);
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(HeapObjectHeader::is_marked::<
                        { AccessMode::NonAtomic as u8 },
                    >(header)),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/heap/cppgc/marking-visitor-unittest.cc".as_ptr(),
                            __size: 59,
                            _of: std::marker::PhantomData,
                        },
                        327,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"header.IsMarked()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
            }
        }
    }
}

pub static MARKING_VISITOR_TEST_STRONG_TRACING_MARKS_WEAK_MEMBER_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_marking_visitor_test_strong_tracing_marks_weak_member_test_test_info() {
    *MARKING_VISITOR_TEST_STRONG_TRACING_MARKS_WEAK_MEMBER_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrMarkingVisitorTestStrongTracingMarksWeakMemberTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"MarkingVisitorTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"StrongTracingMarksWeakMember".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/heap/cppgc/marking-visitor-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    317,
                );
                t_2.live()
            },
            get_type_id_marking_visitor_test(),
            SuiteApiResolver::<MarkingVisitorTest>::get_set_up_case_or_suite_str(
                c"../../test/unittests/heap/cppgc/marking-visitor-unittest.cc".as_ptr(),
                317,
            ),
            SuiteApiResolver::<MarkingVisitorTest>::get_tear_down_case_or_suite_str(
                c"../../test/unittests/heap/cppgc/marking-visitor-unittest.cc".as_ptr(),
                317,
            ),
            UniquePtrMarkingVisitorTestStrongTracingMarksWeakMemberTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<MarkingVisitorTestStrongTracingMarksWeakMemberTest>>(TestFactoryImplVtable::<MarkingVisitorTestStrongTracingMarksWeakMemberTest>::new_marking_visitor_test_strong_tracing_marks_weak_member_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl MarkingVisitorTestStrongTracingMarksWeakMemberTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        MarkingVisitorTest::construct(this as *mut MarkingVisitorTest);
        *(this as *mut *const rt::Table) =
            &raw const MARKING_VISITOR_TEST_STRONG_TRACING_MARKS_WEAK_MEMBER_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { MarkingVisitorTest::destroy(this as *mut MarkingVisitorTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MarkingVisitorTestStrongTracingMarksWeakMemberTestVtable {
    pub destroy: unsafe fn(*mut MarkingVisitorTestStrongTracingMarksWeakMemberTest),
    pub delete: unsafe fn(*mut MarkingVisitorTestStrongTracingMarksWeakMemberTest),
    pub set_up: unsafe fn(*mut MarkingVisitorTestStrongTracingMarksWeakMemberTest),
    pub tear_down: unsafe fn(*mut MarkingVisitorTestStrongTracingMarksWeakMemberTest),
    pub test_body: unsafe fn(*mut MarkingVisitorTestStrongTracingMarksWeakMemberTest),
    pub setup: unsafe fn(*mut MarkingVisitorTestStrongTracingMarksWeakMemberTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static MARKING_VISITOR_TEST_STRONG_TRACING_MARKS_WEAK_MEMBER_TEST_VTABLE: rt::Const<(
    rt::VTable<MarkingVisitorTestStrongTracingMarksWeakMemberTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: MarkingVisitorTestStrongTracingMarksWeakMemberTestVtable {
        destroy: MarkingVisitorTestStrongTracingMarksWeakMemberTest::destroy,
        delete: |p0| unsafe {
            MarkingVisitorTestStrongTracingMarksWeakMemberTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: MarkingVisitorTestStrongTracingMarksWeakMemberTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GCedWithDestructor {
    pub is_child: bool,
}

impl GCedWithDestructor {
    #[inline]
    pub unsafe fn new(is_child: bool) -> Self { Self { is_child } }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { *G_FINALIZED.p() = (*G_FINALIZED.p()).wrapping_add(1); }
}

impl Destroy for GCedWithDestructor {
    #[inline(always)]
    unsafe fn destroy(this: *mut Self) { GCedWithDestructor::destroy(this) }
}

pub static G_FINALIZED: rt::Global<usize> = rt::Global::new(0);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GCedWithInConstructionCallbackWithMember {
    pub base: GCedWithDestructor,
    pub member: BasicMemberGCedStrongMemberTagDijkstraWriteBarrierPolicy_3,
}

impl GCedWithInConstructionCallbackWithMember {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) { GCedWithDestructor::destroy(this as *mut GCedWithDestructor); }
}

impl Destroy for GCedWithInConstructionCallbackWithMember {
    #[inline(always)]
    unsafe fn destroy(this: *mut Self) { GCedWithInConstructionCallbackWithMember::destroy(this) }
}

impl GCedWithInConstructionCallbackWithMember {
    #[inline]
    pub unsafe fn construct(
        this: *mut Self,
        callback: ConservativeTracerTestTraceConservativelyInConstructionObjectTestTestBodyClosure,
    ) {
        *(this as *mut GCedWithDestructor) = GCedWithDestructor::new(true);
        (*this).member = BasicMemberGCedStrongMemberTagDijkstraWriteBarrierPolicy_3::new();
        ConservativeTracerTestTraceConservativelyInConstructionObjectTestTestBodyClosure::call(
            &raw const callback,
            this,
        );
    }

    #[inline]
    pub unsafe fn trace_after_dispatch(this: *const Self, v: *mut Visitor) {
        Visitor::trace::<GCed>(v, &raw const (*this).member);
    }
}

impl Construct<ConservativeTracerTestTraceConservativelyInConstructionObjectTestTestBodyClosure>
    for GCedWithInConstructionCallbackWithMember
{
    #[inline(always)]
    unsafe fn construct(
        this: *mut Self,
        callback: ConservativeTracerTestTraceConservativelyInConstructionObjectTestTestBodyClosure,
    ) {
        GCedWithInConstructionCallbackWithMember::construct(this, callback)
    }
}

impl GCedWithDestructor {
    pub unsafe fn trace(this: *const Self, v: *mut Visitor) {
        if (*this).is_child {
            GCedWithInConstructionCallbackWithMember::trace_after_dispatch(
                this as *const GCedWithInConstructionCallbackWithMember,
                v,
            );
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConservativeTracerTest {
    pub base: TestWithHeap,
}

impl ConservativeTracerTest {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) { TestWithHeap::destroy(this as *mut TestWithHeap); }

    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        TestWithHeap::construct(this as *mut TestWithHeap);
        *(this as *mut *const rt::Table) = &raw const CONSERVATIVE_TRACER_TEST_VTABLE.0.0.slots as *const rt::Table;
        *G_FINALIZED.p() = 0;
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConservativeTracerTestVtable {
    pub destroy: unsafe fn(*mut ConservativeTracerTest),
    pub delete: unsafe fn(*mut ConservativeTracerTest),
    pub set_up: unsafe fn(*mut ConservativeTracerTest),
    pub tear_down: unsafe fn(*mut ConservativeTracerTest),
    pub test_body: unsafe fn(*mut ConservativeTracerTest),
    pub setup: unsafe fn(*mut ConservativeTracerTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static CONSERVATIVE_TRACER_TEST_VTABLE: rt::Const<(rt::VTable<ConservativeTracerTestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: ConservativeTracerTestVtable {
            destroy: ConservativeTracerTest::destroy,
            delete: |p0| unsafe {
                ConservativeTracerTest::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
            tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
            test_body: |p0| rt::pure_virtual(),
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConservativeTracerTestTraceConservativelyInConstructionObjectTest {
    pub base: ConservativeTracerTest,
}

impl ConservativeTracerTestTraceConservativelyInConstructionObjectTest {
    pub unsafe fn test_body(this: *mut Self) {
        let mut gced: *mut GCedWithInConstructionCallbackWithMember =
            std::ptr::null_mut::<GCedWithInConstructionCallbackWithMember>();
        rt::store_volatile(
            &raw mut gced,
            make_garbage_collected_2::<
                *mut ConservativeTracerTestTraceConservativelyInConstructionObjectTestTestBodyClosure,
                GCedWithInConstructionCallbackWithMember,
                ConservativeTracerTestTraceConservativelyInConstructionObjectTestTestBodyClosure,
                { CanContainMixins::No as i32 },
            >(
                TestWithHeap::get_allocation_handle(&raw const (*this).base.base),
                &mut ConservativeTracerTestTraceConservativelyInConstructionObjectTestTestBodyClosure { this_: this },
            ),
        );
        TestWithHeap::conservative_gc(&raw mut (*this).base.base);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<u32, usize>(
                &raw mut gtest_ar,
                c"0u".as_ptr(),
                c"GCedWithDestructor::g_finalized".as_ptr(),
                &0,
                G_FINALIZED.p(),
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
                        c"../../test/unittests/heap/cppgc/marking-visitor-unittest.cc".as_ptr(),
                        391,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        // Call into HoH::get_gc_info_index to prevent the compiler to optimize away the
        // stack variable.
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<u16, u16>(
                &raw mut gtest_ar,
                c"HeapObjectHeader::FromObject(gced).GetGCInfoIndex()".as_ptr(),
                c"GCInfoTrait<GCedWithInConstructionCallbackWithMember>::Index()".as_ptr(),
                &HeapObjectHeader::get_gc_info_index::<{ AccessMode::NonAtomic as u8 }>(HeapObjectHeader::from_object(
                    rt::load_volatile::<*mut GCedWithInConstructionCallbackWithMember>(&raw mut gced)
                        as *mut rt::c_void,
                )),
                &GCInfoTrait::<GCedWithInConstructionCallbackWithMember>::index(),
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
                        c"../../test/unittests/heap/cppgc/marking-visitor-unittest.cc".as_ptr(),
                        395,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }
}

pub static CONSERVATIVE_TRACER_TEST_TRACE_CONSERVATIVELY_IN_CONSTRUCTION_OBJECT_TEST_TEST_INFO: rt::Late<
    *mut TestInfo,
> = rt::Late::zeroed();

pub unsafe fn start_conservative_tracer_test_trace_conservatively_in_construction_object_test_test_info() {
    *CONSERVATIVE_TRACER_TEST_TRACE_CONSERVATIVELY_IN_CONSTRUCTION_OBJECT_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrConservativeTracerTestTraceConservativelyInConstructionObjectTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"ConservativeTracerTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"TraceConservativelyInConstructionObject".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/heap/cppgc/marking-visitor-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    376,
                );
                t_2.live()
            },
            get_type_id_conservative_tracer_test(),
            SuiteApiResolver::<ConservativeTracerTest>::get_set_up_case_or_suite_str(
                c"../../test/unittests/heap/cppgc/marking-visitor-unittest.cc".as_ptr(),
                376,
            ),
            SuiteApiResolver::<ConservativeTracerTest>::get_tear_down_case_or_suite_str(
                c"../../test/unittests/heap/cppgc/marking-visitor-unittest.cc".as_ptr(),
                376,
            ),
            UniquePtrConservativeTracerTestTraceConservativelyInConstructionObjectTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<ConservativeTracerTestTraceConservativelyInConstructionObjectTest>>(TestFactoryImplVtable::<ConservativeTracerTestTraceConservativelyInConstructionObjectTest>::new_conservative_tracer_test_trace_conservatively_in_construction_object_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConservativeTracerTestTraceConservativelyInConstructionObjectTestTestBodyClosure {
    pub this_: *mut ConservativeTracerTestTraceConservativelyInConstructionObjectTest,
}

impl ConservativeTracerTestTraceConservativelyInConstructionObjectTestTestBodyClosure {
    #[inline(never)]
    pub unsafe fn call(this: *const Self, obj: *mut GCedWithInConstructionCallbackWithMember) {
        ConservativeTracerTestTraceConservativelyInConstructionObjectTestTestBodyClosure_2::call(
            &ConservativeTracerTestTraceConservativelyInConstructionObjectTestTestBodyClosure_2 { _empty: 0 },
            obj,
            TestWithHeap::get_allocation_handle(&raw const (*(*this).this_).base.base),
        );
        TestWithHeap::conservative_gc(&raw mut (*(*this).this_).base.base);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConservativeTracerTestTraceConservativelyInConstructionObjectTestTestBodyClosure_2 {
    pub _empty: u8,
}

impl ConservativeTracerTestTraceConservativelyInConstructionObjectTestTestBodyClosure_2 {
    #[inline(never)]
    pub unsafe fn call(
        this: *const Self,
        obj: *mut GCedWithInConstructionCallbackWithMember,
        handle: *mut AllocationHandle,
    ) {
        BasicMemberGCedStrongMemberTagDijkstraWriteBarrierPolicy_3::assign_ptr(
            &raw mut (*obj).member,
            make_garbage_collected_allocation_handle_3::<
                GCed,
                MakeGarbageCollectedTraitInternalAllocationDispatcher<GCed, { CanContainMixins::No as i32 }>,
                0,
            >(handle),
        );
    }
}

impl ConservativeTracerTestTraceConservativelyInConstructionObjectTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        ConservativeTracerTest::construct(this as *mut ConservativeTracerTest);
        *(this as *mut *const rt::Table) =
            &raw const CONSERVATIVE_TRACER_TEST_TRACE_CONSERVATIVELY_IN_CONSTRUCTION_OBJECT_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { ConservativeTracerTest::destroy(this as *mut ConservativeTracerTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConservativeTracerTestTraceConservativelyInConstructionObjectTestVtable {
    pub destroy: unsafe fn(*mut ConservativeTracerTestTraceConservativelyInConstructionObjectTest),
    pub delete: unsafe fn(*mut ConservativeTracerTestTraceConservativelyInConstructionObjectTest),
    pub set_up: unsafe fn(*mut ConservativeTracerTestTraceConservativelyInConstructionObjectTest),
    pub tear_down: unsafe fn(*mut ConservativeTracerTestTraceConservativelyInConstructionObjectTest),
    pub test_body: unsafe fn(*mut ConservativeTracerTestTraceConservativelyInConstructionObjectTest),
    pub setup: unsafe fn(
        *mut ConservativeTracerTestTraceConservativelyInConstructionObjectTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static CONSERVATIVE_TRACER_TEST_TRACE_CONSERVATIVELY_IN_CONSTRUCTION_OBJECT_TEST_VTABLE: rt::Const<(
    rt::VTable<ConservativeTracerTestTraceConservativelyInConstructionObjectTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: ConservativeTracerTestTraceConservativelyInConstructionObjectTestVtable {
        destroy: ConservativeTracerTestTraceConservativelyInConstructionObjectTest::destroy,
        delete: |p0| unsafe {
            ConservativeTracerTestTraceConservativelyInConstructionObjectTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: ConservativeTracerTestTraceConservativelyInConstructionObjectTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConservativeTracerTestTraceConservativelyStackTest {
    pub base: ConservativeTracerTest,
}

impl ConservativeTracerTestTraceConservativelyStackTest {
    pub unsafe fn test_body(this: *mut Self) {
        let mut members: array<BasicMemberGCedWithDestructor, 16> =
            rt::zeroed!(array<BasicMemberGCedWithDestructor, 16>);
        rt::store_volatile(
            &raw mut members,
            ConservativeTracerTestTraceConservativelyStackTestTestBodyClosure::call(
                &ConservativeTracerTestTraceConservativelyStackTestTestBodyClosure { this_: this },
            ),
        );
        TestWithHeap::conservative_gc(&raw mut (*this).base.base);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<u32, usize>(
                &raw mut gtest_ar,
                c"0u".as_ptr(),
                c"GCedWithDestructor::g_finalized".as_ptr(),
                &0,
                G_FINALIZED.p(),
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
                        c"../../test/unittests/heap/cppgc/marking-visitor-unittest.cc".as_ptr(),
                        412,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        // Call into HoH::get_gc_info_index to prevent the compiler to optimize away the
        // stack variable.
        rt::local!(
            member = BasicMemberGCedWithDestructor::construct_copy(array::<BasicMemberGCedWithDestructor, 16>::index(
                &raw mut members,
                0
            ))
        );
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<u16, u16>(
                &raw mut gtest_ar,
                c"HeapObjectHeader::FromObject(member.Get()).GetGCInfoIndex()".as_ptr(),
                c"GCInfoTrait<GCedWithDestructor>::Index()".as_ptr(),
                &HeapObjectHeader::get_gc_info_index::<{ AccessMode::NonAtomic as u8 }>(HeapObjectHeader::from_object(
                    BasicMemberGCedWithDestructor::get(member) as *mut rt::c_void,
                )),
                &GCInfoTrait::<GCedWithDestructor>::index(),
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
                        c"../../test/unittests/heap/cppgc/marking-visitor-unittest.cc".as_ptr(),
                        418,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }
}

pub static CONSERVATIVE_TRACER_TEST_TRACE_CONSERVATIVELY_STACK_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_conservative_tracer_test_trace_conservatively_stack_test_test_info() {
    *CONSERVATIVE_TRACER_TEST_TRACE_CONSERVATIVELY_STACK_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrConservativeTracerTestTraceConservativelyStackTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"ConservativeTracerTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"TraceConservativelyStack".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/heap/cppgc/marking-visitor-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    398,
                );
                t_2.live()
            },
            get_type_id_conservative_tracer_test(),
            SuiteApiResolver::<ConservativeTracerTest>::get_set_up_case_or_suite_str(
                c"../../test/unittests/heap/cppgc/marking-visitor-unittest.cc".as_ptr(),
                398,
            ),
            SuiteApiResolver::<ConservativeTracerTest>::get_tear_down_case_or_suite_str(
                c"../../test/unittests/heap/cppgc/marking-visitor-unittest.cc".as_ptr(),
                398,
            ),
            UniquePtrConservativeTracerTestTraceConservativelyStackTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<ConservativeTracerTestTraceConservativelyStackTest>>(TestFactoryImplVtable::<ConservativeTracerTestTraceConservativelyStackTest>::new_conservative_tracer_test_trace_conservatively_stack_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConservativeTracerTestTraceConservativelyStackTestTestBodyClosure {
    pub this_: *mut ConservativeTracerTestTraceConservativelyStackTest,
}

impl ConservativeTracerTestTraceConservativelyStackTestTestBodyClosure {
    #[inline(never)]
    pub unsafe fn call(this: *const Self) -> array<BasicMemberGCedWithDestructor, 16> {
        let mut members = array::<BasicMemberGCedWithDestructor, 16>::new_2();
        for member in rt::each(
            array::<BasicMemberGCedWithDestructor, 16>::begin(&raw mut members).__i,
            array::<BasicMemberGCedWithDestructor, 16>::end(&raw mut members).__i,
        ) {
            BasicMemberGCedWithDestructor::assign_ptr(
                member,
                make_garbage_collected_g_ced_with_destructor(TestWithHeap::get_allocation_handle(
                    &raw const (*(*this).this_).base.base,
                )),
            );
        }
        members
    }
}

impl ConservativeTracerTestTraceConservativelyStackTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        ConservativeTracerTest::construct(this as *mut ConservativeTracerTest);
        *(this as *mut *const rt::Table) =
            &raw const CONSERVATIVE_TRACER_TEST_TRACE_CONSERVATIVELY_STACK_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { ConservativeTracerTest::destroy(this as *mut ConservativeTracerTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConservativeTracerTestTraceConservativelyStackTestVtable {
    pub destroy: unsafe fn(*mut ConservativeTracerTestTraceConservativelyStackTest),
    pub delete: unsafe fn(*mut ConservativeTracerTestTraceConservativelyStackTest),
    pub set_up: unsafe fn(*mut ConservativeTracerTestTraceConservativelyStackTest),
    pub tear_down: unsafe fn(*mut ConservativeTracerTestTraceConservativelyStackTest),
    pub test_body: unsafe fn(*mut ConservativeTracerTestTraceConservativelyStackTest),
    pub setup: unsafe fn(*mut ConservativeTracerTestTraceConservativelyStackTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static CONSERVATIVE_TRACER_TEST_TRACE_CONSERVATIVELY_STACK_TEST_VTABLE: rt::Const<(
    rt::VTable<ConservativeTracerTestTraceConservativelyStackTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: ConservativeTracerTestTraceConservativelyStackTestVtable {
        destroy: ConservativeTracerTestTraceConservativelyStackTest::destroy,
        delete: |p0| unsafe {
            ConservativeTracerTestTraceConservativelyStackTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: ConservativeTracerTestTraceConservativelyStackTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));
