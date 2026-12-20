// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/heap/cppgc/marking-visitor-unittest.cc

use crate::include::cppgc::allocation::{
    AllocationDispatcher, CanContainMixins, ConstructWithCallback, New, make_garbage_collected,
    make_garbage_collected_3, make_garbage_collected_allocation_handle,
};
use crate::include::cppgc::garbage_collected::GarbageCollectedMixin;
use crate::include::cppgc::internal::finalizer_trait::DynDestroy;
use crate::include::cppgc::internal::gc_info::GCInfoTrait;
use crate::include::cppgc::internal::pointer_policies::{
    DijkstraWriteBarrierPolicy, StrongPersistentPolicy, WeakPersistentPolicy,
};
use crate::include::cppgc::liveness_broker::LivenessBroker;
use crate::include::cppgc::member::BasicMember;
use crate::include::cppgc::persistent::BasicPersistent;
use crate::include::cppgc::platform::Platform;
use crate::include::cppgc::trace_trait::TraceDescriptor;
use crate::include::cppgc::visitor::{RootVisitor, Visitor};
use crate::include::v8_source_location::SourceLocation;
use crate::lib::array::array_16;
use crate::lib::memory::{
    UniquePtrConservativeTracerTestTraceConservativelyInConstructionObjectTest,
    UniquePtrConservativeTracerTestTraceConservativelyStackTest,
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
    UniquePtrMarkingVisitorTestStrongTracingMarksWeakMemberTest, allocator, default_delete, make_unique, make_unique_8,
    shared_ptr, unique_ptr,
};
use crate::lib::source_location::source_location;
use crate::lib::string::string;
use crate::lib::string_view::string_view;
use crate::opaque::{StrongMemberTag, WeakMemberTag};
use crate::src::heap::cppgc_internal::globals::AccessMode;
use crate::src::heap::cppgc_internal::heap::Heap;
use crate::src::heap::cppgc_internal::heap_base::HeapBase;
use crate::src::heap::cppgc_internal::heap_config::MarkingConfig;
use crate::src::heap::cppgc_internal::heap_object_header::HeapObjectHeader;
use crate::src::heap::cppgc_internal::marker::{Marker, MarkerBase};
use crate::src::heap::cppgc_internal::marking_state::{BasicMarkingState, MarkingStateBase, MutatorMarkingState};
use crate::src::heap::cppgc_internal::marking_visitor::{MarkingVisitorBase, MutatorMarkingVisitor, RootMarkingVisitor};
use crate::src::heap::cppgc_internal::marking_worklists::ExternalMarkingWorklist;
use crate::src::heap::cppgc_internal::object_allocator::AllocationHandle;
use crate::test_::unittests::copies::include::cppgc::allocation::make_garbage_collected_g_ced_with_destructor;
use crate::test_::unittests::copies::lib::source_location::{
    SOURCE_LOCATION_IMPL_177_VALUE, SOURCE_LOCATION_IMPL_364_VALUE, SOURCE_LOCATION_IMPL_52_VALUE,
    SOURCE_LOCATION_IMPL_558_VALUE, SOURCE_LOCATION_IMPL_613_VALUE, SOURCE_LOCATION_IMPL_91_VALUE,
};
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    get_type_id_conservative_tracer_test, get_type_id_marking_visitor_test,
};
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
    CodeLocation, SuiteApiResolver, TestFactoryBase, TestFactoryImpl,
};
use crate::third_party::googletest::src::googletest::src::gtest::{
    get_bool_assertion_failure_message, make_and_register_test_info,
};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MarkingVisitorTest {
    pub base: TestWithHeap,
    pub marker: unique_ptr<Marker, default_delete<Marker>>,
}

impl MarkingVisitorTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        TestWithHeap::construct(this as *mut TestWithHeap);
        *(this as *mut *const rt::Table) = rt::table!(MARKING_VISITOR_TEST_VTABLE);
        (*this).marker = {
            rt::temp!(t, shared_ptr<TestPlatform>);
            let p = Heap::from_mut(TestWithHeap::get_heap(this as *const TestWithHeap));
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
        *(this as *mut *const rt::Table) = rt::table!(MARKING_VISITOR_TEST_VTABLE);
        MarkerBase::clear_all_worklists_for_testing((*this).marker.arrow() as *mut MarkerBase);
        unique_ptr::<Marker, default_delete<Marker>>::destroy::<(), (), ()>(&raw mut (*this).marker);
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
        this.base.vptr = rt::table!(MIXIN_VTABLE);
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
        this.base.base.vptr = rt::table!(G_CED_WITH_MIXIN_VTABLE);
        this
    }
}

rt::forward!(GCedWithMixin as New: new() -> Self = Self::new);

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
        *(this as *mut *const rt::Table) = rt::table!(TEST_MARKING_VISITOR_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        *(this as *mut *const rt::Table) = rt::table!(TEST_MARKING_VISITOR_VTABLE);
        BasicMarkingState::dyn_publish((*this).base.base.marking_state);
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
        *(this as *mut *const rt::Table) = rt::table!(TEST_ROOT_MARKING_VISITOR_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        *(this as *mut *const rt::Table) = rt::table!(TEST_ROOT_MARKING_VISITOR_VTABLE);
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
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"MarkingVisitorTest".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"MarkedBytesAreInitiallyZero".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/heap/cppgc/marking-visitor-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 71)).0, get_type_id_marking_visitor_test(), SuiteApiResolver::<MarkingVisitorTest>::get_set_up_case_or_suite_str(c"../../test/unittests/heap/cppgc/marking-visitor-unittest.cc".as_ptr(), 71), SuiteApiResolver::<MarkingVisitorTest>::get_tear_down_case_or_suite_str(c"../../test/unittests/heap/cppgc/marking-visitor-unittest.cc".as_ptr(), 71), UniquePtrMarkingVisitorTestMarkedBytesAreInitiallyZeroTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<MarkingVisitorTestMarkedBytesAreInitiallyZeroTest>, UniquePtrMarkingVisitorTestMarkedBytesAreInitiallyZeroTest>(TestFactoryImpl::<MarkingVisitorTestMarkedBytesAreInitiallyZeroTest>::new_marking_visitor_test_marked_bytes_are_initially_zero_test())).0) as *mut TestFactoryBase)
    };
}

impl MarkingVisitorTestMarkedBytesAreInitiallyZeroTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        MarkingVisitorTest::construct(this as *mut MarkingVisitorTest);
        *(this as *mut *const rt::Table) = rt::table!(MARKING_VISITOR_TEST_MARKED_BYTES_ARE_INITIALLY_ZERO_TEST_VTABLE);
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
        rt::local!(BasicMember<GCed, StrongMemberTag, DijkstraWriteBarrierPolicy>, object = <BasicMember<GCed, StrongMemberTag, DijkstraWriteBarrierPolicy>>::construct(make_garbage_collected_allocation_handle::<GCed, AllocationDispatcher<GCed, { CanContainMixins::No as i32 }>, 0>(TestWithHeap::get_allocation_handle(&raw const (*this).base.base))));
        let header = HeapObjectHeader::from_object_mut(
            <BasicMember<GCed, StrongMemberTag, DijkstraWriteBarrierPolicy>>::to_g_ced_ptr(object) as *mut rt::c_void,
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
                    rt::temp!(t_2, string);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        string_view::of(c"../../test/unittests/heap/cppgc/marking-visitor-unittest.cc"),
                        83,
                        string::to_string_view({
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
                    rt::temp!(t_2, string);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        string_view::of(c"../../test/unittests/heap/cppgc/marking-visitor-unittest.cc"),
                        87,
                        string::to_string_view({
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
        make_and_register_test_info(
            &mut rt::scoped(string::with_s(c"MarkingVisitorTest".as_ptr(), rt::zeroed!(allocator<i8>))).0,
            c"MarkMember".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            &mut rt::scoped(CodeLocation::new(
                &mut rt::scoped(string::with_s(
                    c"../../test/unittests/heap/cppgc/marking-visitor-unittest.cc".as_ptr(),
                    rt::zeroed!(allocator<i8>),
                ))
                .0,
                77,
            ))
            .0,
            get_type_id_marking_visitor_test(),
            SuiteApiResolver::<MarkingVisitorTest>::get_set_up_case_or_suite_str(
                c"../../test/unittests/heap/cppgc/marking-visitor-unittest.cc".as_ptr(),
                77,
            ),
            SuiteApiResolver::<MarkingVisitorTest>::get_tear_down_case_or_suite_str(
                c"../../test/unittests/heap/cppgc/marking-visitor-unittest.cc".as_ptr(),
                77,
            ),
            UniquePtrMarkingVisitorTestMarkMemberTest::release(
                &mut rt::scoped(make_unique::<
                    TestFactoryImpl<MarkingVisitorTestMarkMemberTest>,
                    UniquePtrMarkingVisitorTestMarkMemberTest,
                >(
                    TestFactoryImpl::<MarkingVisitorTestMarkMemberTest>::new_marking_visitor_test_mark_member_test(),
                ))
                .0,
            ) as *mut TestFactoryBase,
        )
    };
}

impl MarkingVisitorTestMarkMemberTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        MarkingVisitorTest::construct(this as *mut MarkingVisitorTest);
        *(this as *mut *const rt::Table) = rt::table!(MARKING_VISITOR_TEST_MARK_MEMBER_TEST_VTABLE);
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
            AllocationDispatcher<GCedWithMixin, { CanContainMixins::Yes as i32 }>,
            0,
        >(TestWithHeap::get_allocation_handle(&raw const (*this).base.base));
        rt::local!(BasicMember<Mixin, StrongMemberTag, DijkstraWriteBarrierPolicy>, mixin = <BasicMember<Mixin, StrongMemberTag, DijkstraWriteBarrierPolicy>>::construct(object as *mut Mixin));
        let header = HeapObjectHeader::from_object_mut(object as *mut rt::c_void);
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
                    rt::temp!(t_2, string);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        string_view::of(c"../../test/unittests/heap/cppgc/marking-visitor-unittest.cc"),
                        98,
                        string::to_string_view({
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
                    rt::temp!(t_2, string);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        string_view::of(c"../../test/unittests/heap/cppgc/marking-visitor-unittest.cc"),
                        102,
                        string::to_string_view({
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
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"MarkingVisitorTest".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"MarkMemberMixin".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/heap/cppgc/marking-visitor-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 90)).0, get_type_id_marking_visitor_test(), SuiteApiResolver::<MarkingVisitorTest>::get_set_up_case_or_suite_str(c"../../test/unittests/heap/cppgc/marking-visitor-unittest.cc".as_ptr(), 90), SuiteApiResolver::<MarkingVisitorTest>::get_tear_down_case_or_suite_str(c"../../test/unittests/heap/cppgc/marking-visitor-unittest.cc".as_ptr(), 90), UniquePtrMarkingVisitorTestMarkMemberMixinTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<MarkingVisitorTestMarkMemberMixinTest>, UniquePtrMarkingVisitorTestMarkMemberMixinTest>(TestFactoryImpl::<MarkingVisitorTestMarkMemberMixinTest>::new_marking_visitor_test_mark_member_mixin_test())).0) as *mut TestFactoryBase)
    };
}

impl MarkingVisitorTestMarkMemberMixinTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        MarkingVisitorTest::construct(this as *mut MarkingVisitorTest);
        *(this as *mut *const rt::Table) = rt::table!(MARKING_VISITOR_TEST_MARK_MEMBER_MIXIN_TEST_VTABLE);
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
            object = BasicPersistent::<GCed, StrongPersistentPolicy>::construct_g_ced_ptr(
                make_garbage_collected_allocation_handle::<
                    GCed,
                    AllocationDispatcher<GCed, { CanContainMixins::No as i32 }>,
                    0,
                >(TestWithHeap::get_allocation_handle(&raw const (*this).base.base)),
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_613_VALUE.p() })
            )
        );
        let header = HeapObjectHeader::from_object_mut(BasicPersistent::<GCed, StrongPersistentPolicy>::to_g_ced_ptr(
            object,
        ) as *mut rt::c_void);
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
                    rt::temp!(t_2, string);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        string_view::of(c"../../test/unittests/heap/cppgc/marking-visitor-unittest.cc"),
                        111,
                        string::to_string_view({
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
                    rt::temp!(t_2, string);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        string_view::of(c"../../test/unittests/heap/cppgc/marking-visitor-unittest.cc"),
                        115,
                        string::to_string_view({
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
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"MarkingVisitorTest".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"MarkPersistent".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/heap/cppgc/marking-visitor-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 105)).0, get_type_id_marking_visitor_test(), SuiteApiResolver::<MarkingVisitorTest>::get_set_up_case_or_suite_str(c"../../test/unittests/heap/cppgc/marking-visitor-unittest.cc".as_ptr(), 105), SuiteApiResolver::<MarkingVisitorTest>::get_tear_down_case_or_suite_str(c"../../test/unittests/heap/cppgc/marking-visitor-unittest.cc".as_ptr(), 105), UniquePtrMarkingVisitorTestMarkPersistentTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<MarkingVisitorTestMarkPersistentTest>, UniquePtrMarkingVisitorTestMarkPersistentTest>(TestFactoryImpl::<MarkingVisitorTestMarkPersistentTest>::new_marking_visitor_test_mark_persistent_test())).0) as *mut TestFactoryBase)
    };
}

impl MarkingVisitorTestMarkPersistentTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        MarkingVisitorTest::construct(this as *mut MarkingVisitorTest);
        *(this as *mut *const rt::Table) = rt::table!(MARKING_VISITOR_TEST_MARK_PERSISTENT_TEST_VTABLE);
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
            AllocationDispatcher<GCedWithMixin, { CanContainMixins::Yes as i32 }>,
            0,
        >(TestWithHeap::get_allocation_handle(&raw const (*this).base.base));
        rt::object!(
            mixin = BasicPersistent::<Mixin, StrongPersistentPolicy>::construct_mixin_ptr(
                object as *mut Mixin,
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_52_VALUE.p() })
            )
        );
        let header = HeapObjectHeader::from_object_mut(object as *mut rt::c_void);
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
                    rt::temp!(t_2, string);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        string_view::of(c"../../test/unittests/heap/cppgc/marking-visitor-unittest.cc"),
                        126,
                        string::to_string_view({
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
                    rt::temp!(t_2, string);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        string_view::of(c"../../test/unittests/heap/cppgc/marking-visitor-unittest.cc"),
                        130,
                        string::to_string_view({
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
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"MarkingVisitorTest".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"MarkPersistentMixin".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/heap/cppgc/marking-visitor-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 118)).0, get_type_id_marking_visitor_test(), SuiteApiResolver::<MarkingVisitorTest>::get_set_up_case_or_suite_str(c"../../test/unittests/heap/cppgc/marking-visitor-unittest.cc".as_ptr(), 118), SuiteApiResolver::<MarkingVisitorTest>::get_tear_down_case_or_suite_str(c"../../test/unittests/heap/cppgc/marking-visitor-unittest.cc".as_ptr(), 118), UniquePtrMarkingVisitorTestMarkPersistentMixinTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<MarkingVisitorTestMarkPersistentMixinTest>, UniquePtrMarkingVisitorTestMarkPersistentMixinTest>(TestFactoryImpl::<MarkingVisitorTestMarkPersistentMixinTest>::new_marking_visitor_test_mark_persistent_mixin_test())).0) as *mut TestFactoryBase)
    };
}

impl MarkingVisitorTestMarkPersistentMixinTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        MarkingVisitorTest::construct(this as *mut MarkingVisitorTest);
        *(this as *mut *const rt::Table) = rt::table!(MARKING_VISITOR_TEST_MARK_PERSISTENT_MIXIN_TEST_VTABLE);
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
        rt::local!(BasicMember<GCed, WeakMemberTag, DijkstraWriteBarrierPolicy>, object = <BasicMember<GCed, WeakMemberTag, DijkstraWriteBarrierPolicy>>::construct(make_garbage_collected_allocation_handle::<GCed, AllocationDispatcher<GCed, { CanContainMixins::No as i32 }>, 0>(TestWithHeap::get_allocation_handle(&raw const (*this).base.base))));
        let header = HeapObjectHeader::from_object_mut(
            <BasicMember<GCed, WeakMemberTag, DijkstraWriteBarrierPolicy>>::to_g_ced_ptr(object) as *mut rt::c_void,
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
                    rt::temp!(t_2, string);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        string_view::of(c"../../test/unittests/heap/cppgc/marking-visitor-unittest.cc"),
                        141,
                        string::to_string_view({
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
                    rt::temp!(t_2, string);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        string_view::of(c"../../test/unittests/heap/cppgc/marking-visitor-unittest.cc"),
                        145,
                        string::to_string_view({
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
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"MarkingVisitorTest".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"DontMarkWeakMember".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/heap/cppgc/marking-visitor-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 135)).0, get_type_id_marking_visitor_test(), SuiteApiResolver::<MarkingVisitorTest>::get_set_up_case_or_suite_str(c"../../test/unittests/heap/cppgc/marking-visitor-unittest.cc".as_ptr(), 135), SuiteApiResolver::<MarkingVisitorTest>::get_tear_down_case_or_suite_str(c"../../test/unittests/heap/cppgc/marking-visitor-unittest.cc".as_ptr(), 135), UniquePtrMarkingVisitorTestDontMarkWeakMemberTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<MarkingVisitorTestDontMarkWeakMemberTest>, UniquePtrMarkingVisitorTestDontMarkWeakMemberTest>(TestFactoryImpl::<MarkingVisitorTestDontMarkWeakMemberTest>::new_marking_visitor_test_dont_mark_weak_member_test())).0) as *mut TestFactoryBase)
    };
}

impl MarkingVisitorTestDontMarkWeakMemberTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        MarkingVisitorTest::construct(this as *mut MarkingVisitorTest);
        *(this as *mut *const rt::Table) = rt::table!(MARKING_VISITOR_TEST_DONT_MARK_WEAK_MEMBER_TEST_VTABLE);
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
            AllocationDispatcher<GCedWithMixin, { CanContainMixins::Yes as i32 }>,
            0,
        >(TestWithHeap::get_allocation_handle(&raw const (*this).base.base));
        rt::local!(BasicMember<Mixin, WeakMemberTag, DijkstraWriteBarrierPolicy>, mixin = <BasicMember<Mixin, WeakMemberTag, DijkstraWriteBarrierPolicy>>::construct(object as *mut Mixin));
        let header = HeapObjectHeader::from_object_mut(object as *mut rt::c_void);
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
                    rt::temp!(t_2, string);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        string_view::of(c"../../test/unittests/heap/cppgc/marking-visitor-unittest.cc"),
                        156,
                        string::to_string_view({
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
                    rt::temp!(t_2, string);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        string_view::of(c"../../test/unittests/heap/cppgc/marking-visitor-unittest.cc"),
                        160,
                        string::to_string_view({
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
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"MarkingVisitorTest".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"DontMarkWeakMemberMixin".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/heap/cppgc/marking-visitor-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 148)).0, get_type_id_marking_visitor_test(), SuiteApiResolver::<MarkingVisitorTest>::get_set_up_case_or_suite_str(c"../../test/unittests/heap/cppgc/marking-visitor-unittest.cc".as_ptr(), 148), SuiteApiResolver::<MarkingVisitorTest>::get_tear_down_case_or_suite_str(c"../../test/unittests/heap/cppgc/marking-visitor-unittest.cc".as_ptr(), 148), UniquePtrMarkingVisitorTestDontMarkWeakMemberMixinTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<MarkingVisitorTestDontMarkWeakMemberMixinTest>, UniquePtrMarkingVisitorTestDontMarkWeakMemberMixinTest>(TestFactoryImpl::<MarkingVisitorTestDontMarkWeakMemberMixinTest>::new_marking_visitor_test_dont_mark_weak_member_mixin_test())).0) as *mut TestFactoryBase)
    };
}

impl MarkingVisitorTestDontMarkWeakMemberMixinTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        MarkingVisitorTest::construct(this as *mut MarkingVisitorTest);
        *(this as *mut *const rt::Table) = rt::table!(MARKING_VISITOR_TEST_DONT_MARK_WEAK_MEMBER_MIXIN_TEST_VTABLE);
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
            object = BasicPersistent::<GCed, WeakPersistentPolicy>::construct_g_ced_ptr(
                make_garbage_collected_allocation_handle::<
                    GCed,
                    AllocationDispatcher<GCed, { CanContainMixins::No as i32 }>,
                    0,
                >(TestWithHeap::get_allocation_handle(&raw const (*this).base.base)),
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_91_VALUE.p() })
            )
        );
        let header = HeapObjectHeader::from_object_mut(BasicPersistent::<GCed, WeakPersistentPolicy>::to_g_ced_ptr(
            object,
        ) as *mut rt::c_void);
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
                    rt::temp!(t_2, string);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        string_view::of(c"../../test/unittests/heap/cppgc/marking-visitor-unittest.cc"),
                        170,
                        string::to_string_view({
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
                    rt::temp!(t_2, string);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        string_view::of(c"../../test/unittests/heap/cppgc/marking-visitor-unittest.cc"),
                        174,
                        string::to_string_view({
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
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"MarkingVisitorTest".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"DontMarkWeakPersistent".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/heap/cppgc/marking-visitor-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 163)).0, get_type_id_marking_visitor_test(), SuiteApiResolver::<MarkingVisitorTest>::get_set_up_case_or_suite_str(c"../../test/unittests/heap/cppgc/marking-visitor-unittest.cc".as_ptr(), 163), SuiteApiResolver::<MarkingVisitorTest>::get_tear_down_case_or_suite_str(c"../../test/unittests/heap/cppgc/marking-visitor-unittest.cc".as_ptr(), 163), UniquePtrMarkingVisitorTestDontMarkWeakPersistentTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<MarkingVisitorTestDontMarkWeakPersistentTest>, UniquePtrMarkingVisitorTestDontMarkWeakPersistentTest>(TestFactoryImpl::<MarkingVisitorTestDontMarkWeakPersistentTest>::new_marking_visitor_test_dont_mark_weak_persistent_test())).0) as *mut TestFactoryBase)
    };
}

impl MarkingVisitorTestDontMarkWeakPersistentTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        MarkingVisitorTest::construct(this as *mut MarkingVisitorTest);
        *(this as *mut *const rt::Table) = rt::table!(MARKING_VISITOR_TEST_DONT_MARK_WEAK_PERSISTENT_TEST_VTABLE);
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
            AllocationDispatcher<GCedWithMixin, { CanContainMixins::Yes as i32 }>,
            0,
        >(TestWithHeap::get_allocation_handle(&raw const (*this).base.base));
        rt::object!(
            mixin = BasicPersistent::<Mixin, WeakPersistentPolicy>::construct_mixin_ptr(
                object as *mut Mixin,
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_177_VALUE.p() })
            )
        );
        let header = HeapObjectHeader::from_object_mut(object as *mut rt::c_void);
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
                    rt::temp!(t_2, string);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        string_view::of(c"../../test/unittests/heap/cppgc/marking-visitor-unittest.cc"),
                        185,
                        string::to_string_view({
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
                    rt::temp!(t_2, string);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        string_view::of(c"../../test/unittests/heap/cppgc/marking-visitor-unittest.cc"),
                        189,
                        string::to_string_view({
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
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"MarkingVisitorTest".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"DontMarkWeakPersistentMixin".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/heap/cppgc/marking-visitor-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 177)).0, get_type_id_marking_visitor_test(), SuiteApiResolver::<MarkingVisitorTest>::get_set_up_case_or_suite_str(c"../../test/unittests/heap/cppgc/marking-visitor-unittest.cc".as_ptr(), 177), SuiteApiResolver::<MarkingVisitorTest>::get_tear_down_case_or_suite_str(c"../../test/unittests/heap/cppgc/marking-visitor-unittest.cc".as_ptr(), 177), UniquePtrMarkingVisitorTestDontMarkWeakPersistentMixinTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<MarkingVisitorTestDontMarkWeakPersistentMixinTest>, UniquePtrMarkingVisitorTestDontMarkWeakPersistentMixinTest>(TestFactoryImpl::<MarkingVisitorTestDontMarkWeakPersistentMixinTest>::new_marking_visitor_test_dont_mark_weak_persistent_mixin_test())).0) as *mut TestFactoryBase)
    };
}

impl MarkingVisitorTestDontMarkWeakPersistentMixinTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        MarkingVisitorTest::construct(this as *mut MarkingVisitorTest);
        *(this as *mut *const rt::Table) = rt::table!(MARKING_VISITOR_TEST_DONT_MARK_WEAK_PERSISTENT_MIXIN_TEST_VTABLE);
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
        Callback: CallGCedWithInConstructionCallback,
    {
        <Callback as CallGCedWithInConstructionCallback>::call(&raw const callback, this);
    }
}

pub trait CallGCedWithInConstructionCallback: Sized {
    unsafe fn call(this: *const Self, obj: *mut GCedWithInConstructionCallback);
}

impl<Callback: Copy> ConstructWithCallback<Callback> for GCedWithInConstructionCallback
where
    Callback: CallGCedWithInConstructionCallback,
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
        (*this).base.vptr = rt::table!(MIXIN_WITH_IN_CONSTRUCTION_CALLBACK_VTABLE);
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

pub trait Call: Sized {
    unsafe fn call(this: *const Self, obj: *mut MixinWithInConstructionCallback);
}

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
        (*this).base.base.vptr = rt::table!(G_CED_WITH_MIXIN_WITH_IN_CONSTRUCTION_CALLBACK_VTABLE);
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

impl<Callback: Copy> ConstructWithCallback<Callback> for GCedWithMixinWithInConstructionCallback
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
        let gced = make_garbage_collected_3::<
            *mut MarkingVisitorTestMarkMemberInConstructionTestTestBodyClosure,
            GCedWithInConstructionCallback,
            MarkingVisitorTestMarkMemberInConstructionTestTestBodyClosure,
            { CanContainMixins::No as i32 },
        >(
            TestWithHeap::get_allocation_handle(&raw const (*this).base.base),
            &mut MarkingVisitorTestMarkMemberInConstructionTestTestBodyClosure { visitor },
        );
        let header = HeapObjectHeader::from_object_mut(gced as *mut rt::c_void);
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
                    rt::temp!(t_2, string);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        string_view::of(c"../../test/unittests/heap/cppgc/marking-visitor-unittest.cc"),
                        236,
                        string::to_string_view({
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
                    rt::temp!(t_2, string);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        string_view::of(c"../../test/unittests/heap/cppgc/marking-visitor-unittest.cc"),
                        237,
                        string::to_string_view({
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
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"MarkingVisitorTest".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"MarkMemberInConstruction".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/heap/cppgc/marking-visitor-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 225)).0, get_type_id_marking_visitor_test(), SuiteApiResolver::<MarkingVisitorTest>::get_set_up_case_or_suite_str(c"../../test/unittests/heap/cppgc/marking-visitor-unittest.cc".as_ptr(), 225), SuiteApiResolver::<MarkingVisitorTest>::get_tear_down_case_or_suite_str(c"../../test/unittests/heap/cppgc/marking-visitor-unittest.cc".as_ptr(), 225), UniquePtrMarkingVisitorTestMarkMemberInConstructionTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<MarkingVisitorTestMarkMemberInConstructionTest>, UniquePtrMarkingVisitorTestMarkMemberInConstructionTest>(TestFactoryImpl::<MarkingVisitorTestMarkMemberInConstructionTest>::new_marking_visitor_test_mark_member_in_construction_test())).0) as *mut TestFactoryBase)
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
        rt::local!(BasicMember<GCedWithInConstructionCallback, StrongMemberTag, DijkstraWriteBarrierPolicy>, object = <BasicMember<GCedWithInConstructionCallback, StrongMemberTag, DijkstraWriteBarrierPolicy>>::construct(obj));
        Visitor::trace::<GCedWithInConstructionCallback>(&raw mut (*(*this).visitor).base.base.base.base, object);
    }
}

impl MarkingVisitorTestMarkMemberInConstructionTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        MarkingVisitorTest::construct(this as *mut MarkingVisitorTest);
        *(this as *mut *const rt::Table) = rt::table!(MARKING_VISITOR_TEST_MARK_MEMBER_IN_CONSTRUCTION_TEST_VTABLE);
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

rt::forward!(MarkingVisitorTestMarkMemberInConstructionTestTestBodyClosure as CallGCedWithInConstructionCallback: call(this: *const Self, obj: *mut GCedWithInConstructionCallback) = Self::call);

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
        let gced = make_garbage_collected_3::<
            *mut MarkingVisitorTestMarkMemberMixinInConstructionTestTestBodyClosure,
            GCedWithMixinWithInConstructionCallback,
            MarkingVisitorTestMarkMemberMixinInConstructionTestTestBodyClosure,
            { CanContainMixins::Yes as i32 },
        >(
            TestWithHeap::get_allocation_handle(&raw const (*this).base.base),
            &mut MarkingVisitorTestMarkMemberMixinInConstructionTestTestBodyClosure { visitor },
        );
        let header = HeapObjectHeader::from_object_mut(gced as *mut rt::c_void);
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
                    rt::temp!(t_2, string);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        string_view::of(c"../../test/unittests/heap/cppgc/marking-visitor-unittest.cc"),
                        251,
                        string::to_string_view({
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
                    rt::temp!(t_2, string);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        string_view::of(c"../../test/unittests/heap/cppgc/marking-visitor-unittest.cc"),
                        252,
                        string::to_string_view({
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
        make_and_register_test_info(
            &mut rt::scoped(string::with_s(c"MarkingVisitorTest".as_ptr(), rt::zeroed!(allocator<i8>))).0,
            c"MarkMemberMixinInConstruction".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            &mut rt::scoped(CodeLocation::new(
                &mut rt::scoped(string::with_s(
                    c"../../test/unittests/heap/cppgc/marking-visitor-unittest.cc".as_ptr(),
                    rt::zeroed!(allocator<i8>),
                ))
                .0,
                240,
            ))
            .0,
            get_type_id_marking_visitor_test(),
            SuiteApiResolver::<MarkingVisitorTest>::get_set_up_case_or_suite_str(
                c"../../test/unittests/heap/cppgc/marking-visitor-unittest.cc".as_ptr(),
                240,
            ),
            SuiteApiResolver::<MarkingVisitorTest>::get_tear_down_case_or_suite_str(
                c"../../test/unittests/heap/cppgc/marking-visitor-unittest.cc".as_ptr(),
                240,
            ),
            UniquePtrMarkingVisitorTestMarkMemberMixinInConstructionTest::release(
                &mut rt::scoped(make_unique::<
                    TestFactoryImpl<MarkingVisitorTestMarkMemberMixinInConstructionTest>,
                    UniquePtrMarkingVisitorTestMarkMemberMixinInConstructionTest,
                >(TestFactoryImpl::<
                    MarkingVisitorTestMarkMemberMixinInConstructionTest,
                >::new_marking_visitor_test_mark_member_mixin_in_construction_test(
                )))
                .0,
            ) as *mut TestFactoryBase,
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
        rt::local!(BasicMember<MixinWithInConstructionCallback, StrongMemberTag, DijkstraWriteBarrierPolicy>, mixin = <BasicMember<MixinWithInConstructionCallback, StrongMemberTag, DijkstraWriteBarrierPolicy>>::construct(obj));
        Visitor::trace_2::<MixinWithInConstructionCallback>(&raw mut (*(*this).visitor).base.base.base.base, mixin);
    }
}

impl MarkingVisitorTestMarkMemberMixinInConstructionTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        MarkingVisitorTest::construct(this as *mut MarkingVisitorTest);
        *(this as *mut *const rt::Table) =
            rt::table!(MARKING_VISITOR_TEST_MARK_MEMBER_MIXIN_IN_CONSTRUCTION_TEST_VTABLE);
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

rt::forward!(MarkingVisitorTestMarkMemberMixinInConstructionTestTestBodyClosure as Call: call(this: *const Self, obj: *mut MixinWithInConstructionCallback) = Self::call);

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
        let gced = make_garbage_collected_3::<
            *mut MarkingVisitorTestDontMarkWeakMemberInConstructionTestTestBodyClosure,
            GCedWithInConstructionCallback,
            MarkingVisitorTestDontMarkWeakMemberInConstructionTestTestBodyClosure,
            { CanContainMixins::No as i32 },
        >(
            TestWithHeap::get_allocation_handle(&raw const (*this).base.base),
            &mut MarkingVisitorTestDontMarkWeakMemberInConstructionTestTestBodyClosure { visitor },
        );
        let header = HeapObjectHeader::from_object_mut(gced as *mut rt::c_void);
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
                    rt::temp!(t_2, string);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        string_view::of(c"../../test/unittests/heap/cppgc/marking-visitor-unittest.cc"),
                        267,
                        string::to_string_view({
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
                    rt::temp!(t_2, string);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        string_view::of(c"../../test/unittests/heap/cppgc/marking-visitor-unittest.cc"),
                        268,
                        string::to_string_view({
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
        make_and_register_test_info(
            &mut rt::scoped(string::with_s(c"MarkingVisitorTest".as_ptr(), rt::zeroed!(allocator<i8>))).0,
            c"DontMarkWeakMemberInConstruction".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            &mut rt::scoped(CodeLocation::new(
                &mut rt::scoped(string::with_s(
                    c"../../test/unittests/heap/cppgc/marking-visitor-unittest.cc".as_ptr(),
                    rt::zeroed!(allocator<i8>),
                ))
                .0,
                255,
            ))
            .0,
            get_type_id_marking_visitor_test(),
            SuiteApiResolver::<MarkingVisitorTest>::get_set_up_case_or_suite_str(
                c"../../test/unittests/heap/cppgc/marking-visitor-unittest.cc".as_ptr(),
                255,
            ),
            SuiteApiResolver::<MarkingVisitorTest>::get_tear_down_case_or_suite_str(
                c"../../test/unittests/heap/cppgc/marking-visitor-unittest.cc".as_ptr(),
                255,
            ),
            UniquePtrMarkingVisitorTestDontMarkWeakMemberInConstructionTest::release(
                &mut rt::scoped(make_unique::<
                    TestFactoryImpl<MarkingVisitorTestDontMarkWeakMemberInConstructionTest>,
                    UniquePtrMarkingVisitorTestDontMarkWeakMemberInConstructionTest,
                >(TestFactoryImpl::<
                    MarkingVisitorTestDontMarkWeakMemberInConstructionTest,
                >::new_marking_visitor_test_dont_mark_weak_member_in_construction_test(
                )))
                .0,
            ) as *mut TestFactoryBase,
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
        rt::local!(BasicMember<GCedWithInConstructionCallback, WeakMemberTag, DijkstraWriteBarrierPolicy>, object = <BasicMember<GCedWithInConstructionCallback, WeakMemberTag, DijkstraWriteBarrierPolicy>>::construct(obj));
        Visitor::trace_g_ced_with_in_construction_callback(&raw mut (*(*this).visitor).base.base.base.base, object);
    }
}

impl MarkingVisitorTestDontMarkWeakMemberInConstructionTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        MarkingVisitorTest::construct(this as *mut MarkingVisitorTest);
        *(this as *mut *const rt::Table) =
            rt::table!(MARKING_VISITOR_TEST_DONT_MARK_WEAK_MEMBER_IN_CONSTRUCTION_TEST_VTABLE);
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

rt::forward!(MarkingVisitorTestDontMarkWeakMemberInConstructionTestTestBodyClosure as CallGCedWithInConstructionCallback: call(this: *const Self, obj: *mut GCedWithInConstructionCallback) = Self::call);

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
        let gced = make_garbage_collected_3::<
            *mut MarkingVisitorTestDontMarkWeakMemberMixinInConstructionTestTestBodyClosure,
            GCedWithMixinWithInConstructionCallback,
            MarkingVisitorTestDontMarkWeakMemberMixinInConstructionTestTestBodyClosure,
            { CanContainMixins::Yes as i32 },
        >(
            TestWithHeap::get_allocation_handle(&raw const (*this).base.base),
            &mut MarkingVisitorTestDontMarkWeakMemberMixinInConstructionTestTestBodyClosure { visitor },
        );
        let header = HeapObjectHeader::from_object_mut(gced as *mut rt::c_void);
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
                    rt::temp!(t_2, string);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        string_view::of(c"../../test/unittests/heap/cppgc/marking-visitor-unittest.cc"),
                        283,
                        string::to_string_view({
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
                    rt::temp!(t_2, string);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        string_view::of(c"../../test/unittests/heap/cppgc/marking-visitor-unittest.cc"),
                        284,
                        string::to_string_view({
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
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"MarkingVisitorTest".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"DontMarkWeakMemberMixinInConstruction".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/heap/cppgc/marking-visitor-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 271)).0, get_type_id_marking_visitor_test(), SuiteApiResolver::<MarkingVisitorTest>::get_set_up_case_or_suite_str(c"../../test/unittests/heap/cppgc/marking-visitor-unittest.cc".as_ptr(), 271), SuiteApiResolver::<MarkingVisitorTest>::get_tear_down_case_or_suite_str(c"../../test/unittests/heap/cppgc/marking-visitor-unittest.cc".as_ptr(), 271), UniquePtrMarkingVisitorTestDontMarkWeakMemberMixinInConstructionTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<MarkingVisitorTestDontMarkWeakMemberMixinInConstructionTest>, UniquePtrMarkingVisitorTestDontMarkWeakMemberMixinInConstructionTest>(TestFactoryImpl::<MarkingVisitorTestDontMarkWeakMemberMixinInConstructionTest>::new_marking_visitor_test_dont_mark_weak_member_mixin_in_construction_test())).0) as *mut TestFactoryBase)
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
        rt::local!(BasicMember<MixinWithInConstructionCallback, WeakMemberTag, DijkstraWriteBarrierPolicy>, mixin = <BasicMember<MixinWithInConstructionCallback, WeakMemberTag, DijkstraWriteBarrierPolicy>>::construct(obj));
        Visitor::trace_mixin_with_in_construction_callback(&raw mut (*(*this).visitor).base.base.base.base, mixin);
    }
}

impl MarkingVisitorTestDontMarkWeakMemberMixinInConstructionTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        MarkingVisitorTest::construct(this as *mut MarkingVisitorTest);
        *(this as *mut *const rt::Table) =
            rt::table!(MARKING_VISITOR_TEST_DONT_MARK_WEAK_MEMBER_MIXIN_IN_CONSTRUCTION_TEST_VTABLE);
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

rt::forward!(MarkingVisitorTestDontMarkWeakMemberMixinInConstructionTestTestBodyClosure as Call: call(this: *const Self, obj: *mut MixinWithInConstructionCallback) = Self::call);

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
        let gced = make_garbage_collected_3::<
            *mut MarkingVisitorTestMarkPersistentInConstructionTestTestBodyClosure,
            GCedWithInConstructionCallback,
            MarkingVisitorTestMarkPersistentInConstructionTestTestBodyClosure,
            { CanContainMixins::No as i32 },
        >(
            TestWithHeap::get_allocation_handle(&raw const (*this).base.base),
            &mut MarkingVisitorTestMarkPersistentInConstructionTestTestBodyClosure { visitor },
        );
        let header = HeapObjectHeader::from_object_mut(gced as *mut rt::c_void);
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
                    rt::temp!(t_2, string);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        string_view::of(c"../../test/unittests/heap/cppgc/marking-visitor-unittest.cc"),
                        298,
                        string::to_string_view({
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
                    rt::temp!(t_2, string);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        string_view::of(c"../../test/unittests/heap/cppgc/marking-visitor-unittest.cc"),
                        299,
                        string::to_string_view({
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
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"MarkingVisitorTest".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"MarkPersistentInConstruction".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/heap/cppgc/marking-visitor-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 287)).0, get_type_id_marking_visitor_test(), SuiteApiResolver::<MarkingVisitorTest>::get_set_up_case_or_suite_str(c"../../test/unittests/heap/cppgc/marking-visitor-unittest.cc".as_ptr(), 287), SuiteApiResolver::<MarkingVisitorTest>::get_tear_down_case_or_suite_str(c"../../test/unittests/heap/cppgc/marking-visitor-unittest.cc".as_ptr(), 287), UniquePtrMarkingVisitorTestMarkPersistentInConstructionTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<MarkingVisitorTestMarkPersistentInConstructionTest>, UniquePtrMarkingVisitorTestMarkPersistentInConstructionTest>(TestFactoryImpl::<MarkingVisitorTestMarkPersistentInConstructionTest>::new_marking_visitor_test_mark_persistent_in_construction_test())).0) as *mut TestFactoryBase)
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
        *(this as *mut *const rt::Table) = rt::table!(MARKING_VISITOR_TEST_MARK_PERSISTENT_IN_CONSTRUCTION_TEST_VTABLE);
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

rt::forward!(MarkingVisitorTestMarkPersistentInConstructionTestTestBodyClosure as CallGCedWithInConstructionCallback: call(this: *const Self, obj: *mut GCedWithInConstructionCallback) = Self::call);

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
        let gced = make_garbage_collected_3::<
            *mut MarkingVisitorTestMarkPersistentMixinInConstructionTestTestBodyClosure,
            GCedWithMixinWithInConstructionCallback,
            MarkingVisitorTestMarkPersistentMixinInConstructionTestTestBodyClosure,
            { CanContainMixins::Yes as i32 },
        >(
            TestWithHeap::get_allocation_handle(&raw const (*this).base.base),
            &mut MarkingVisitorTestMarkPersistentMixinInConstructionTestTestBodyClosure { visitor },
        );
        let header = HeapObjectHeader::from_object_mut(gced as *mut rt::c_void);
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
                    rt::temp!(t_2, string);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        string_view::of(c"../../test/unittests/heap/cppgc/marking-visitor-unittest.cc"),
                        313,
                        string::to_string_view({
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
                    rt::temp!(t_2, string);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        string_view::of(c"../../test/unittests/heap/cppgc/marking-visitor-unittest.cc"),
                        314,
                        string::to_string_view({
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
        make_and_register_test_info(
            &mut rt::scoped(string::with_s(c"MarkingVisitorTest".as_ptr(), rt::zeroed!(allocator<i8>))).0,
            c"MarkPersistentMixinInConstruction".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            &mut rt::scoped(CodeLocation::new(
                &mut rt::scoped(string::with_s(
                    c"../../test/unittests/heap/cppgc/marking-visitor-unittest.cc".as_ptr(),
                    rt::zeroed!(allocator<i8>),
                ))
                .0,
                302,
            ))
            .0,
            get_type_id_marking_visitor_test(),
            SuiteApiResolver::<MarkingVisitorTest>::get_set_up_case_or_suite_str(
                c"../../test/unittests/heap/cppgc/marking-visitor-unittest.cc".as_ptr(),
                302,
            ),
            SuiteApiResolver::<MarkingVisitorTest>::get_tear_down_case_or_suite_str(
                c"../../test/unittests/heap/cppgc/marking-visitor-unittest.cc".as_ptr(),
                302,
            ),
            UniquePtrMarkingVisitorTestMarkPersistentMixinInConstructionTest::release(
                &mut rt::scoped(make_unique::<
                    TestFactoryImpl<MarkingVisitorTestMarkPersistentMixinInConstructionTest>,
                    UniquePtrMarkingVisitorTestMarkPersistentMixinInConstructionTest,
                >(TestFactoryImpl::<
                    MarkingVisitorTestMarkPersistentMixinInConstructionTest,
                >::new_marking_visitor_test_mark_persistent_mixin_in_construction_test(
                )))
                .0,
            ) as *mut TestFactoryBase,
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
            rt::table!(MARKING_VISITOR_TEST_MARK_PERSISTENT_MIXIN_IN_CONSTRUCTION_TEST_VTABLE);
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

rt::forward!(MarkingVisitorTestMarkPersistentMixinInConstructionTestTestBodyClosure as Call: call(this: *const Self, obj: *mut MixinWithInConstructionCallback) = Self::call);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MarkingVisitorTestStrongTracingMarksWeakMemberTest {
    pub base: MarkingVisitorTest,
}

impl MarkingVisitorTestStrongTracingMarksWeakMemberTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::local!(BasicMember<GCed, WeakMemberTag, DijkstraWriteBarrierPolicy>, object = <BasicMember<GCed, WeakMemberTag, DijkstraWriteBarrierPolicy>>::construct(make_garbage_collected_allocation_handle::<GCed, AllocationDispatcher<GCed, { CanContainMixins::No as i32 }>, 0>(TestWithHeap::get_allocation_handle(&raw const (*this).base.base))));
        let header = HeapObjectHeader::from_object_mut(
            <BasicMember<GCed, WeakMemberTag, DijkstraWriteBarrierPolicy>>::to_g_ced_ptr(object) as *mut rt::c_void,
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
                    rt::temp!(t_2, string);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        string_view::of(c"../../test/unittests/heap/cppgc/marking-visitor-unittest.cc"),
                        323,
                        string::to_string_view({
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
                    rt::temp!(t_2, string);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        string_view::of(c"../../test/unittests/heap/cppgc/marking-visitor-unittest.cc"),
                        327,
                        string::to_string_view({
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
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"MarkingVisitorTest".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"StrongTracingMarksWeakMember".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/heap/cppgc/marking-visitor-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 317)).0, get_type_id_marking_visitor_test(), SuiteApiResolver::<MarkingVisitorTest>::get_set_up_case_or_suite_str(c"../../test/unittests/heap/cppgc/marking-visitor-unittest.cc".as_ptr(), 317), SuiteApiResolver::<MarkingVisitorTest>::get_tear_down_case_or_suite_str(c"../../test/unittests/heap/cppgc/marking-visitor-unittest.cc".as_ptr(), 317), UniquePtrMarkingVisitorTestStrongTracingMarksWeakMemberTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<MarkingVisitorTestStrongTracingMarksWeakMemberTest>, UniquePtrMarkingVisitorTestStrongTracingMarksWeakMemberTest>(TestFactoryImpl::<MarkingVisitorTestStrongTracingMarksWeakMemberTest>::new_marking_visitor_test_strong_tracing_marks_weak_member_test())).0) as *mut TestFactoryBase)
    };
}

impl MarkingVisitorTestStrongTracingMarksWeakMemberTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        MarkingVisitorTest::construct(this as *mut MarkingVisitorTest);
        *(this as *mut *const rt::Table) =
            rt::table!(MARKING_VISITOR_TEST_STRONG_TRACING_MARKS_WEAK_MEMBER_TEST_VTABLE);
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

rt::forward!(GCedWithDestructor as DynDestroy: dyn_destroy(this: *mut Self) = Self::destroy);

pub static G_FINALIZED: rt::Global<usize> = rt::Global::new(0);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GCedWithInConstructionCallbackWithMember {
    pub base: GCedWithDestructor,
    pub member: BasicMember<GCed, StrongMemberTag, DijkstraWriteBarrierPolicy>,
}

impl GCedWithInConstructionCallbackWithMember {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) { GCedWithDestructor::destroy(this as *mut GCedWithDestructor); }
}

rt::forward!(GCedWithInConstructionCallbackWithMember as DynDestroy: dyn_destroy(this: *mut Self) = Self::destroy);

impl GCedWithInConstructionCallbackWithMember {
    #[inline]
    pub unsafe fn construct(
        this: *mut Self,
        callback: ConservativeTracerTestTraceConservativelyInConstructionObjectTestTestBodyClosure,
    ) {
        *(this as *mut GCedWithDestructor) = GCedWithDestructor::new(true);
        (*this).member = <BasicMember<GCed, StrongMemberTag, DijkstraWriteBarrierPolicy>>::new();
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

rt::forward!(GCedWithInConstructionCallbackWithMember as ConstructWithCallback<ConservativeTracerTestTraceConservativelyInConstructionObjectTestTestBodyClosure>: construct(this: *mut Self, callback: ConservativeTracerTestTraceConservativelyInConstructionObjectTestTestBodyClosure) = Self::construct);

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
        *(this as *mut *const rt::Table) = rt::table!(CONSERVATIVE_TRACER_TEST_VTABLE);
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
            make_garbage_collected_3::<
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
                &HeapObjectHeader::get_gc_info_index::<{ AccessMode::NonAtomic as u8 }>(
                    HeapObjectHeader::from_object_mut(
                        rt::load_volatile::<*mut GCedWithInConstructionCallbackWithMember>(&raw mut gced)
                            as *mut rt::c_void,
                    ),
                ),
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
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"ConservativeTracerTest".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"TraceConservativelyInConstructionObject".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/heap/cppgc/marking-visitor-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 376)).0, get_type_id_conservative_tracer_test(), SuiteApiResolver::<ConservativeTracerTest>::get_set_up_case_or_suite_str(c"../../test/unittests/heap/cppgc/marking-visitor-unittest.cc".as_ptr(), 376), SuiteApiResolver::<ConservativeTracerTest>::get_tear_down_case_or_suite_str(c"../../test/unittests/heap/cppgc/marking-visitor-unittest.cc".as_ptr(), 376), UniquePtrConservativeTracerTestTraceConservativelyInConstructionObjectTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<ConservativeTracerTestTraceConservativelyInConstructionObjectTest>, UniquePtrConservativeTracerTestTraceConservativelyInConstructionObjectTest>(TestFactoryImpl::<ConservativeTracerTestTraceConservativelyInConstructionObjectTest>::new_conservative_tracer_test_trace_conservatively_in_construction_object_test())).0) as *mut TestFactoryBase)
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
        <BasicMember<GCed, StrongMemberTag, DijkstraWriteBarrierPolicy>>::assign_ptr(
            &raw mut (*obj).member,
            make_garbage_collected_allocation_handle::<
                GCed,
                AllocationDispatcher<GCed, { CanContainMixins::No as i32 }>,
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
            rt::table!(CONSERVATIVE_TRACER_TEST_TRACE_CONSERVATIVELY_IN_CONSTRUCTION_OBJECT_TEST_VTABLE);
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
        let mut members: array_16 = rt::zeroed!(array_16);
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
        rt::local!(BasicMember<GCedWithDestructor, StrongMemberTag, DijkstraWriteBarrierPolicy>, member = <BasicMember<GCedWithDestructor, StrongMemberTag, DijkstraWriteBarrierPolicy>>::construct_copy(array_16::index_mut(&raw mut members, 0)));
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<u16, u16>(
                &raw mut gtest_ar,
                c"HeapObjectHeader::FromObject(member.Get()).GetGCInfoIndex()".as_ptr(),
                c"GCInfoTrait<GCedWithDestructor>::Index()".as_ptr(),
                &HeapObjectHeader::get_gc_info_index::<{ AccessMode::NonAtomic as u8 }>(
                    HeapObjectHeader::from_object_mut(<BasicMember<
                        GCedWithDestructor,
                        StrongMemberTag,
                        DijkstraWriteBarrierPolicy,
                    >>::get(member) as *mut rt::c_void),
                ),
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
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"ConservativeTracerTest".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"TraceConservativelyStack".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/heap/cppgc/marking-visitor-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 398)).0, get_type_id_conservative_tracer_test(), SuiteApiResolver::<ConservativeTracerTest>::get_set_up_case_or_suite_str(c"../../test/unittests/heap/cppgc/marking-visitor-unittest.cc".as_ptr(), 398), SuiteApiResolver::<ConservativeTracerTest>::get_tear_down_case_or_suite_str(c"../../test/unittests/heap/cppgc/marking-visitor-unittest.cc".as_ptr(), 398), UniquePtrConservativeTracerTestTraceConservativelyStackTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<ConservativeTracerTestTraceConservativelyStackTest>, UniquePtrConservativeTracerTestTraceConservativelyStackTest>(TestFactoryImpl::<ConservativeTracerTestTraceConservativelyStackTest>::new_conservative_tracer_test_trace_conservatively_stack_test())).0) as *mut TestFactoryBase)
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConservativeTracerTestTraceConservativelyStackTestTestBodyClosure {
    pub this_: *mut ConservativeTracerTestTraceConservativelyStackTest,
}

impl ConservativeTracerTestTraceConservativelyStackTestTestBodyClosure {
    #[inline(never)]
    pub unsafe fn call(this: *const Self) -> array_16 {
        let mut members = array_16::new_2();
        for member in rt::each(array_16::begin_mut(&raw mut members).__i, array_16::end_mut(&raw mut members).__i) {
            <BasicMember<GCedWithDestructor, StrongMemberTag, DijkstraWriteBarrierPolicy>>::assign_ptr(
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
        *(this as *mut *const rt::Table) = rt::table!(CONSERVATIVE_TRACER_TEST_TRACE_CONSERVATIVELY_STACK_TEST_VTABLE);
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
