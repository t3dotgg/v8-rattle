// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/heap/cppgc/marking-visitor-unittest.cc

use std::ptr;
use crate::include::cppgc::allocation::{ConstructWithCallback_2, New, make_garbage_collected, make_garbage_collected_4};
use crate::include::cppgc::garbage_collected::GarbageCollectedMixin;
use crate::include::cppgc::internal::gc_info::GCInfoTrait;
use crate::include::cppgc::internal::pointer_policies::{
    DijkstraWriteBarrierPolicy, StrongPersistentPolicy, WeakPersistentPolicy,
};
use crate::include::cppgc::liveness_broker::LivenessBroker;
use crate::include::cppgc::member::BasicMember;
use crate::include::cppgc::persistent::BasicPersistent;
use crate::include::cppgc::trace_trait::{Trace, TraceDescriptor};
use crate::include::cppgc::visitor::Visitor;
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
    UniquePtrMarkingVisitorTestStrongTracingMarksWeakMemberTest, allocator, default_delete, make_unique, shared_ptr,
    unique_ptr,
};
use crate::lib::source_location::source_location;
use crate::lib::string::string;
use crate::opaque::{StrongMemberTag, WeakMemberTag};
use crate::src::copies::lib::memory::make_unique_marker;
use crate::src::heap::cppgc_internal::globals::AccessMode;
use crate::src::heap::cppgc_internal::heap::Heap;
use crate::src::heap::cppgc_internal::heap_config::MarkingConfig;
use crate::src::heap::cppgc_internal::heap_object_header::HeapObjectHeader;
use crate::src::heap::cppgc_internal::marker::Marker;
use crate::src::heap::cppgc_internal::marking_state::{BasicMarkingState, MutatorMarkingState};
use crate::src::heap::cppgc_internal::marking_visitor::{MarkingVisitorBase, MutatorMarkingVisitor, RootMarkingVisitor};
use crate::src::heap::cppgc_internal::object_allocator::AllocationHandle;
use crate::test_::unittests::copies::lib::source_location::{
    SOURCE_LOCATION_IMPL_117_VALUE, SOURCE_LOCATION_IMPL_145_VALUE, SOURCE_LOCATION_IMPL_199_VALUE,
    SOURCE_LOCATION_IMPL_442_VALUE, SOURCE_LOCATION_IMPL_5_VALUE, SOURCE_LOCATION_IMPL_98_VALUE,
};
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    get_type_id_conservative_tracer_test, get_type_id_marking_visitor_test,
};
use crate::test_::unittests::heap::cppgc::test_platform::TestPlatform;
use crate::test_::unittests::heap::cppgc::tests::TestWithHeap;
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    Test, TestInfo, TestSetupShouldBeSpelledSetUp, expect_eq, expect_eq_2, expect_false, expect_false_2, expect_true,
    expect_true_2,
};
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, SuiteApiResolver, TestFactoryImpl,
};
use crate::third_party::googletest::src::googletest::src::gtest::make_and_register_test_info;
use rt::{Place as _, Ptr, Text as _};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MarkingVisitorTest {
    pub base: TestWithHeap,
    pub marker: unique_ptr<Marker, default_delete<Marker>>,
}

rt::derives!(MarkingVisitorTest, base: TestWithHeap);

impl MarkingVisitorTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithHeap::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(MARKING_VISITOR_TEST_VTABLE));
        self.m().marker = {
            let p = Heap::from_mut(self.get_heap());
            rt::scoped!(shared_ptr<TestPlatform>, t = self.get_platform_handle());
            make_unique_marker(p.cast(), t.get().cast(), MarkingConfig::default())
        };
        self.marker.start_marking();
    }

    #[inline]
    pub unsafe fn destroy(&self) {
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(MARKING_VISITOR_TEST_VTABLE));
        self.marker.clear_all_worklists_for_testing();
        self.marker.destroy::<(), (), (), ()>();
        TestWithHeap::destroy(self);
    }

    #[inline]
    pub unsafe fn get_marker(&self) -> Ptr<Marker> { self.marker.get() }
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
        type_info: ptr::null(),
        slots: MarkingVisitorTestVtable {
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
pub struct GCed {
    pub _empty: u8,
}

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
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MixinVtable {
    pub trace: unsafe fn(*const Mixin, *mut Visitor),
}

pub static MIXIN_VTABLE: rt::Const<(rt::VTable<MixinVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: MixinVtable { trace: |p0, p1| unsafe { Ptr::new(p0 as *mut GarbageCollectedMixin).trace(Ptr::new(p1)) } },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GCedWithMixin {
    pub base: Mixin,
}

rt::derives!(GCedWithMixin, base: Mixin);

impl GCedWithMixin {
    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self { base: Mixin::new() };
        this.vptr = Ptr::new(rt::table!(G_CED_WITH_MIXIN_VTABLE));
        this
    }
}

rt::forward!(GCedWithMixin as New: new() -> Self = Self::new);

impl GCedWithMixin {
    #[inline]
    pub unsafe fn trace(&self, p1: Ptr<Visitor>) {}
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GCedWithMixinVtable {
    pub trace: unsafe fn(*const GCedWithMixin, *mut Visitor),
}

pub static G_CED_WITH_MIXIN_VTABLE: rt::Const<(rt::VTable<GCedWithMixinVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: GCedWithMixinVtable { trace: |p0, p1| unsafe { (*p0).trace(Ptr::new(p1)) } },
},));

rt::forward!(GCedWithMixin as Trace: trace(&self, p1: Ptr<Visitor>) = Self::trace);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TestMarkingVisitor {
    pub base: MutatorMarkingVisitor,
}

rt::derives!(TestMarkingVisitor, base: MutatorMarkingVisitor);

impl TestMarkingVisitor {
    #[inline]
    pub unsafe fn construct(&self, marker: Ptr<Marker>) {
        MutatorMarkingVisitor::construct(self, marker.heap(), marker.mutator_marking_state_for_testing());
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(TEST_MARKING_VISITOR_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) {
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(TEST_MARKING_VISITOR_VTABLE));
        self.marking_state.dyn_publish();
        MutatorMarkingVisitor::destroy(self);
    }

    #[inline]
    pub unsafe fn marking_state(&self) -> Ptr<BasicMarkingState> { self.marking_state }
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
    pub handle_movable_reference: unsafe fn(*mut TestMarkingVisitor, *mut Ptr<rt::c_void>),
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
    unsafe fn destroy(this: *mut TestMarkingVisitor) { TestMarkingVisitor::destroy(&*this) }
}

pub static TEST_MARKING_VISITOR_VTABLE: rt::Const<(rt::VTable<TestMarkingVisitorVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: TestMarkingVisitorVtable {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            register_weak_callback: |p0, p1, p2| unsafe {
                Ptr::new(p0 as *mut MarkingVisitorBase).register_weak_callback(p1, Ptr::new(p2))
            },
            defer_trace_to_mutator_thread_if_concurrent: |p0, p1, p2, p3| unsafe {
                Ptr::new(p0 as *mut Visitor).defer_trace_to_mutator_thread_if_concurrent(Ptr::new(p1), p2, p3)
            },
            is_concurrent: |p0| unsafe { Ptr::new(p0 as *mut Visitor).is_concurrent() },
            visit: |p0, p1, p2| unsafe { Ptr::new(p0 as *mut MarkingVisitorBase).visit(Ptr::new(p1), p2) },
            visit_weak: |p0, p1, p2, p3, p4| unsafe {
                Ptr::new(p0 as *mut MarkingVisitorBase).visit_weak(Ptr::new(p1), p2, p3, Ptr::new(p4))
            },
            visit_ephemeron: |p0, p1, p2, p3| unsafe {
                Ptr::new(p0 as *mut MarkingVisitorBase).visit_ephemeron(Ptr::new(p1), Ptr::new(p2), p3)
            },
            visit_weak_container: |p0, p1, p2, p3, p4, p5| unsafe {
                Ptr::new(p0 as *mut MarkingVisitorBase).visit_weak_container(Ptr::new(p1), p2, p3, p4, Ptr::new(p5))
            },
            handle_movable_reference: |p0, p1| unsafe {
                Ptr::new(p0 as *mut MarkingVisitorBase).handle_movable_reference(Ptr::new(p1))
            },
            visit_multiple_uncompressed_member: |p0, p1, p2, p3| unsafe {
                Ptr::new(p0 as *mut MarkingVisitorBase).visit_multiple_uncompressed_member(Ptr::new(p1), p2, p3)
            },
            visit_multiple_compressed_member: |p0, p1, p2, p3| unsafe {
                Ptr::new(p0 as *mut MarkingVisitorBase).visit_multiple_compressed_member(Ptr::new(p1), p2, p3)
            },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TestRootMarkingVisitor {
    pub base: RootMarkingVisitor,
}

rt::derives!(TestRootMarkingVisitor, base: RootMarkingVisitor);

impl TestRootMarkingVisitor {
    #[inline]
    pub unsafe fn construct(&self, marker: Ptr<Marker>) {
        RootMarkingVisitor::construct(self, marker.mutator_marking_state_for_testing());
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(TEST_ROOT_MARKING_VISITOR_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) {
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(TEST_ROOT_MARKING_VISITOR_VTABLE));
        self.mutator_marking_state.publish();
        RootMarkingVisitor::destroy(self);
    }

    #[inline]
    pub unsafe fn marking_state(&self) -> Ptr<MutatorMarkingState> { self.mutator_marking_state }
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
    unsafe fn destroy(this: *mut TestRootMarkingVisitor) { TestRootMarkingVisitor::destroy(&*this) }
}

pub static TEST_ROOT_MARKING_VISITOR_VTABLE: rt::Const<(rt::VTable<TestRootMarkingVisitorVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: TestRootMarkingVisitorVtable {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            visit_root: |p0, p1, p2, p3| unsafe {
                Ptr::new(p0 as *mut RootMarkingVisitor).visit_root(Ptr::new(p1), p2, rt::same_bytes(p3))
            },
            visit_weak_root: |p0, p1, p2, p3, p4, p5| unsafe {
                Ptr::new(p0 as *mut RootMarkingVisitor).visit_weak_root(
                    Ptr::new(p1),
                    p2,
                    p3,
                    Ptr::new(p4),
                    rt::same_bytes(p5),
                )
            },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MarkingVisitorTestMarkedBytesAreInitiallyZeroTest {
    pub base: MarkingVisitorTest,
}

rt::derives!(MarkingVisitorTestMarkedBytesAreInitiallyZeroTest, base: MarkingVisitorTest);

impl MarkingVisitorTestMarkedBytesAreInitiallyZeroTest {
    pub unsafe fn test_body(&self) {
        expect_eq_2!(
            Ptr::to(&mut 0),
            Ptr::to(&mut self.get_marker().mutator_marking_state_for_testing().marked_bytes()),
            u32,
            usize,
            c"0u",
            c"GetMarker()->MutatorMarkingStateForTesting().marked_bytes()",
            c"../../test/unittests/heap/cppgc/marking-visitor-unittest.cc",
            72
        );
    }
}

pub static TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_test_info() {
    *TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"MarkingVisitorTest".p(), rt::zeroed!(allocator<i8>))).0), c"MarkedBytesAreInitiallyZero".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/heap/cppgc/marking-visitor-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 71)).0), get_type_id_marking_visitor_test(), SuiteApiResolver::<MarkingVisitorTest>::get_set_up_case_or_suite_str(c"../../test/unittests/heap/cppgc/marking-visitor-unittest.cc".p(), 71), SuiteApiResolver::<MarkingVisitorTest>::get_tear_down_case_or_suite_str(c"../../test/unittests/heap/cppgc/marking-visitor-unittest.cc".p(), 71), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrMarkingVisitorTestMarkedBytesAreInitiallyZeroTest>(TestFactoryImpl::<MarkingVisitorTestMarkedBytesAreInitiallyZeroTest>::new_marking_visitor_test_marked_bytes_are_initially_zero_test())).0).release().cast())
    };
}

impl MarkingVisitorTestMarkedBytesAreInitiallyZeroTest {
    #[inline]
    pub unsafe fn construct(&self) {
        MarkingVisitorTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(MARKING_VISITOR_TEST_MARKED_BYTES_ARE_INITIALLY_ZERO_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { MarkingVisitorTest::destroy(self); }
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
    type_info: ptr::null(),
    slots: MarkingVisitorTestMarkedBytesAreInitiallyZeroTestVtable {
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

// Strong references are marked.

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MarkingVisitorTestMarkMemberTest {
    pub base: MarkingVisitorTest,
}

rt::derives!(MarkingVisitorTestMarkMemberTest, base: MarkingVisitorTest);

impl MarkingVisitorTestMarkMemberTest {
    pub unsafe fn test_body(&self) {
        rt::local!(BasicMember<GCed, StrongMemberTag, DijkstraWriteBarrierPolicy>, object = <BasicMember<GCed, StrongMemberTag, DijkstraWriteBarrierPolicy>>::construct(make_garbage_collected::<GCed>(self.get_allocation_handle())));
        let header = HeapObjectHeader::from_object_mut(object.to_ptr().cast());
        rt::object!(visitor = TestMarkingVisitor::construct(self.get_marker()));
        expect_false!(
            header.is_marked::<{ AccessMode::NonAtomic as u8 }>(),
            c"../../test/unittests/heap/cppgc/marking-visitor-unittest.cc",
            c"header.IsMarked()",
            83
        );
        visitor.trace::<GCed>(object);
        expect_true_2!(
            header.is_marked::<{ AccessMode::NonAtomic as u8 }>(),
            c"../../test/unittests/heap/cppgc/marking-visitor-unittest.cc",
            c"header.IsMarked()",
            87
        );
    }
}

pub static MARKING_VISITOR_TEST_MARK_MEMBER_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_marking_visitor_test_mark_member_test_test_info() {
    *MARKING_VISITOR_TEST_MARK_MEMBER_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"MarkingVisitorTest".p(), rt::zeroed!(allocator<i8>))).0),
            c"MarkMember".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/heap/cppgc/marking-visitor-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    77,
                ))
                .0,
            ),
            get_type_id_marking_visitor_test(),
            SuiteApiResolver::<MarkingVisitorTest>::get_set_up_case_or_suite_str(
                c"../../test/unittests/heap/cppgc/marking-visitor-unittest.cc".p(),
                77,
            ),
            SuiteApiResolver::<MarkingVisitorTest>::get_tear_down_case_or_suite_str(
                c"../../test/unittests/heap/cppgc/marking-visitor-unittest.cc".p(),
                77,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrMarkingVisitorTestMarkMemberTest>(
                    TestFactoryImpl::<MarkingVisitorTestMarkMemberTest>::new_marking_visitor_test_mark_member_test(),
                ))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

impl MarkingVisitorTestMarkMemberTest {
    #[inline]
    pub unsafe fn construct(&self) {
        MarkingVisitorTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(MARKING_VISITOR_TEST_MARK_MEMBER_TEST_VTABLE));
        // Strong references are marked.
    }

    #[inline]
    pub unsafe fn destroy(&self) { MarkingVisitorTest::destroy(self); }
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
    type_info: ptr::null(),
    slots: MarkingVisitorTestMarkMemberTestVtable {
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
pub struct MarkingVisitorTestMarkMemberMixinTest {
    pub base: MarkingVisitorTest,
}

rt::derives!(MarkingVisitorTestMarkMemberMixinTest, base: MarkingVisitorTest);

impl MarkingVisitorTestMarkMemberMixinTest {
    pub unsafe fn test_body(&self) {
        let object = make_garbage_collected::<GCedWithMixin>(self.get_allocation_handle());
        rt::local!(BasicMember<Mixin, StrongMemberTag, DijkstraWriteBarrierPolicy>, mixin = <BasicMember<Mixin, StrongMemberTag, DijkstraWriteBarrierPolicy>>::construct(object.cast()));
        let header = HeapObjectHeader::from_object_mut(object.cast());
        rt::object!(visitor = TestMarkingVisitor::construct(self.get_marker()));
        expect_false!(
            header.is_marked::<{ AccessMode::NonAtomic as u8 }>(),
            c"../../test/unittests/heap/cppgc/marking-visitor-unittest.cc",
            c"header.IsMarked()",
            98
        );
        visitor.trace_2::<Mixin>(mixin);
        expect_true_2!(
            header.is_marked::<{ AccessMode::NonAtomic as u8 }>(),
            c"../../test/unittests/heap/cppgc/marking-visitor-unittest.cc",
            c"header.IsMarked()",
            102
        );
    }
}

pub static MARKING_VISITOR_TEST_MARK_MEMBER_MIXIN_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_marking_visitor_test_mark_member_mixin_test_test_info() {
    *MARKING_VISITOR_TEST_MARK_MEMBER_MIXIN_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"MarkingVisitorTest".p(), rt::zeroed!(allocator<i8>))).0), c"MarkMemberMixin".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/heap/cppgc/marking-visitor-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 90)).0), get_type_id_marking_visitor_test(), SuiteApiResolver::<MarkingVisitorTest>::get_set_up_case_or_suite_str(c"../../test/unittests/heap/cppgc/marking-visitor-unittest.cc".p(), 90), SuiteApiResolver::<MarkingVisitorTest>::get_tear_down_case_or_suite_str(c"../../test/unittests/heap/cppgc/marking-visitor-unittest.cc".p(), 90), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrMarkingVisitorTestMarkMemberMixinTest>(TestFactoryImpl::<MarkingVisitorTestMarkMemberMixinTest>::new_marking_visitor_test_mark_member_mixin_test())).0).release().cast())
    };
}

impl MarkingVisitorTestMarkMemberMixinTest {
    #[inline]
    pub unsafe fn construct(&self) {
        MarkingVisitorTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(MARKING_VISITOR_TEST_MARK_MEMBER_MIXIN_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { MarkingVisitorTest::destroy(self); }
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
    type_info: ptr::null(),
    slots: MarkingVisitorTestMarkMemberMixinTestVtable {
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
pub struct MarkingVisitorTestMarkPersistentTest {
    pub base: MarkingVisitorTest,
}

rt::derives!(MarkingVisitorTestMarkPersistentTest, base: MarkingVisitorTest);

impl MarkingVisitorTestMarkPersistentTest {
    pub unsafe fn test_body(&self) {
        rt::object!(
            object = BasicPersistent::<GCed, StrongPersistentPolicy>::construct_g_ced_ptr(
                make_garbage_collected::<GCed>(self.get_allocation_handle()),
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_117_VALUE.p() })
            )
        );
        let header = HeapObjectHeader::from_object_mut(object.to_ptr().cast());
        rt::object!(visitor = TestRootMarkingVisitor::construct(self.get_marker()));
        expect_false!(
            header.is_marked::<{ AccessMode::NonAtomic as u8 }>(),
            c"../../test/unittests/heap/cppgc/marking-visitor-unittest.cc",
            c"header.IsMarked()",
            111
        );
        visitor.trace::<GCed>(object);
        expect_true_2!(
            header.is_marked::<{ AccessMode::NonAtomic as u8 }>(),
            c"../../test/unittests/heap/cppgc/marking-visitor-unittest.cc",
            c"header.IsMarked()",
            115
        );
    }
}

pub static MARKING_VISITOR_TEST_MARK_PERSISTENT_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_marking_visitor_test_mark_persistent_test_test_info() {
    *MARKING_VISITOR_TEST_MARK_PERSISTENT_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"MarkingVisitorTest".p(), rt::zeroed!(allocator<i8>))).0), c"MarkPersistent".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/heap/cppgc/marking-visitor-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 105)).0), get_type_id_marking_visitor_test(), SuiteApiResolver::<MarkingVisitorTest>::get_set_up_case_or_suite_str(c"../../test/unittests/heap/cppgc/marking-visitor-unittest.cc".p(), 105), SuiteApiResolver::<MarkingVisitorTest>::get_tear_down_case_or_suite_str(c"../../test/unittests/heap/cppgc/marking-visitor-unittest.cc".p(), 105), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrMarkingVisitorTestMarkPersistentTest>(TestFactoryImpl::<MarkingVisitorTestMarkPersistentTest>::new_marking_visitor_test_mark_persistent_test())).0).release().cast())
    };
}

impl MarkingVisitorTestMarkPersistentTest {
    #[inline]
    pub unsafe fn construct(&self) {
        MarkingVisitorTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(MARKING_VISITOR_TEST_MARK_PERSISTENT_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { MarkingVisitorTest::destroy(self); }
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
    type_info: ptr::null(),
    slots: MarkingVisitorTestMarkPersistentTestVtable {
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
pub struct MarkingVisitorTestMarkPersistentMixinTest {
    pub base: MarkingVisitorTest,
}

rt::derives!(MarkingVisitorTestMarkPersistentMixinTest, base: MarkingVisitorTest);

impl MarkingVisitorTestMarkPersistentMixinTest {
    pub unsafe fn test_body(&self) {
        let object = make_garbage_collected::<GCedWithMixin>(self.get_allocation_handle());
        rt::object!(
            mixin = BasicPersistent::<Mixin, StrongPersistentPolicy>::construct_mixin_ptr(
                object.cast(),
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_145_VALUE.p() })
            )
        );
        let header = HeapObjectHeader::from_object_mut(object.cast());
        rt::object!(visitor = TestRootMarkingVisitor::construct(self.get_marker()));
        expect_false!(
            header.is_marked::<{ AccessMode::NonAtomic as u8 }>(),
            c"../../test/unittests/heap/cppgc/marking-visitor-unittest.cc",
            c"header.IsMarked()",
            126
        );
        visitor.trace_basic_persistent::<Mixin>(mixin);
        expect_true_2!(
            header.is_marked::<{ AccessMode::NonAtomic as u8 }>(),
            c"../../test/unittests/heap/cppgc/marking-visitor-unittest.cc",
            c"header.IsMarked()",
            130
        );
    }
}

pub static MARKING_VISITOR_TEST_MARK_PERSISTENT_MIXIN_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_marking_visitor_test_mark_persistent_mixin_test_test_info() {
    *MARKING_VISITOR_TEST_MARK_PERSISTENT_MIXIN_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"MarkingVisitorTest".p(), rt::zeroed!(allocator<i8>))).0), c"MarkPersistentMixin".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/heap/cppgc/marking-visitor-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 118)).0), get_type_id_marking_visitor_test(), SuiteApiResolver::<MarkingVisitorTest>::get_set_up_case_or_suite_str(c"../../test/unittests/heap/cppgc/marking-visitor-unittest.cc".p(), 118), SuiteApiResolver::<MarkingVisitorTest>::get_tear_down_case_or_suite_str(c"../../test/unittests/heap/cppgc/marking-visitor-unittest.cc".p(), 118), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrMarkingVisitorTestMarkPersistentMixinTest>(TestFactoryImpl::<MarkingVisitorTestMarkPersistentMixinTest>::new_marking_visitor_test_mark_persistent_mixin_test())).0).release().cast())
    };
}

impl MarkingVisitorTestMarkPersistentMixinTest {
    #[inline]
    pub unsafe fn construct(&self) {
        MarkingVisitorTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(MARKING_VISITOR_TEST_MARK_PERSISTENT_MIXIN_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { MarkingVisitorTest::destroy(self); }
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
    type_info: ptr::null(),
    slots: MarkingVisitorTestMarkPersistentMixinTestVtable {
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

// Weak references are not marked.

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MarkingVisitorTestDontMarkWeakMemberTest {
    pub base: MarkingVisitorTest,
}

rt::derives!(MarkingVisitorTestDontMarkWeakMemberTest, base: MarkingVisitorTest);

impl MarkingVisitorTestDontMarkWeakMemberTest {
    pub unsafe fn test_body(&self) {
        rt::local!(BasicMember<GCed, WeakMemberTag, DijkstraWriteBarrierPolicy>, object = <BasicMember<GCed, WeakMemberTag, DijkstraWriteBarrierPolicy>>::construct(make_garbage_collected::<GCed>(self.get_allocation_handle())));
        let header = HeapObjectHeader::from_object_mut(object.to_ptr().cast());
        rt::object!(visitor = TestMarkingVisitor::construct(self.get_marker()));
        expect_false!(
            header.is_marked::<{ AccessMode::NonAtomic as u8 }>(),
            c"../../test/unittests/heap/cppgc/marking-visitor-unittest.cc",
            c"header.IsMarked()",
            141
        );
        visitor.trace_g_ced(object);
        expect_false_2!(
            header.is_marked::<{ AccessMode::NonAtomic as u8 }>(),
            c"../../test/unittests/heap/cppgc/marking-visitor-unittest.cc",
            c"header.IsMarked()",
            145
        );
    }
}

pub static MARKING_VISITOR_TEST_DONT_MARK_WEAK_MEMBER_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_marking_visitor_test_dont_mark_weak_member_test_test_info() {
    *MARKING_VISITOR_TEST_DONT_MARK_WEAK_MEMBER_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"MarkingVisitorTest".p(), rt::zeroed!(allocator<i8>))).0), c"DontMarkWeakMember".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/heap/cppgc/marking-visitor-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 135)).0), get_type_id_marking_visitor_test(), SuiteApiResolver::<MarkingVisitorTest>::get_set_up_case_or_suite_str(c"../../test/unittests/heap/cppgc/marking-visitor-unittest.cc".p(), 135), SuiteApiResolver::<MarkingVisitorTest>::get_tear_down_case_or_suite_str(c"../../test/unittests/heap/cppgc/marking-visitor-unittest.cc".p(), 135), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrMarkingVisitorTestDontMarkWeakMemberTest>(TestFactoryImpl::<MarkingVisitorTestDontMarkWeakMemberTest>::new_marking_visitor_test_dont_mark_weak_member_test())).0).release().cast())
    };
}

impl MarkingVisitorTestDontMarkWeakMemberTest {
    #[inline]
    pub unsafe fn construct(&self) {
        MarkingVisitorTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(MARKING_VISITOR_TEST_DONT_MARK_WEAK_MEMBER_TEST_VTABLE));
        // Weak references are not marked.
    }

    #[inline]
    pub unsafe fn destroy(&self) { MarkingVisitorTest::destroy(self); }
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
    type_info: ptr::null(),
    slots: MarkingVisitorTestDontMarkWeakMemberTestVtable {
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
pub struct MarkingVisitorTestDontMarkWeakMemberMixinTest {
    pub base: MarkingVisitorTest,
}

rt::derives!(MarkingVisitorTestDontMarkWeakMemberMixinTest, base: MarkingVisitorTest);

impl MarkingVisitorTestDontMarkWeakMemberMixinTest {
    pub unsafe fn test_body(&self) {
        let object = make_garbage_collected::<GCedWithMixin>(self.get_allocation_handle());
        rt::local!(BasicMember<Mixin, WeakMemberTag, DijkstraWriteBarrierPolicy>, mixin = <BasicMember<Mixin, WeakMemberTag, DijkstraWriteBarrierPolicy>>::construct(object.cast()));
        let header = HeapObjectHeader::from_object_mut(object.cast());
        rt::object!(visitor = TestMarkingVisitor::construct(self.get_marker()));
        expect_false!(
            header.is_marked::<{ AccessMode::NonAtomic as u8 }>(),
            c"../../test/unittests/heap/cppgc/marking-visitor-unittest.cc",
            c"header.IsMarked()",
            156
        );
        visitor.trace_mixin(mixin);
        expect_false_2!(
            header.is_marked::<{ AccessMode::NonAtomic as u8 }>(),
            c"../../test/unittests/heap/cppgc/marking-visitor-unittest.cc",
            c"header.IsMarked()",
            160
        );
    }
}

pub static MARKING_VISITOR_TEST_DONT_MARK_WEAK_MEMBER_MIXIN_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_marking_visitor_test_dont_mark_weak_member_mixin_test_test_info() {
    *MARKING_VISITOR_TEST_DONT_MARK_WEAK_MEMBER_MIXIN_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"MarkingVisitorTest".p(), rt::zeroed!(allocator<i8>))).0), c"DontMarkWeakMemberMixin".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/heap/cppgc/marking-visitor-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 148)).0), get_type_id_marking_visitor_test(), SuiteApiResolver::<MarkingVisitorTest>::get_set_up_case_or_suite_str(c"../../test/unittests/heap/cppgc/marking-visitor-unittest.cc".p(), 148), SuiteApiResolver::<MarkingVisitorTest>::get_tear_down_case_or_suite_str(c"../../test/unittests/heap/cppgc/marking-visitor-unittest.cc".p(), 148), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrMarkingVisitorTestDontMarkWeakMemberMixinTest>(TestFactoryImpl::<MarkingVisitorTestDontMarkWeakMemberMixinTest>::new_marking_visitor_test_dont_mark_weak_member_mixin_test())).0).release().cast())
    };
}

impl MarkingVisitorTestDontMarkWeakMemberMixinTest {
    #[inline]
    pub unsafe fn construct(&self) {
        MarkingVisitorTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(MARKING_VISITOR_TEST_DONT_MARK_WEAK_MEMBER_MIXIN_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { MarkingVisitorTest::destroy(self); }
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
    type_info: ptr::null(),
    slots: MarkingVisitorTestDontMarkWeakMemberMixinTestVtable {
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
pub struct MarkingVisitorTestDontMarkWeakPersistentTest {
    pub base: MarkingVisitorTest,
}

rt::derives!(MarkingVisitorTestDontMarkWeakPersistentTest, base: MarkingVisitorTest);

impl MarkingVisitorTestDontMarkWeakPersistentTest {
    pub unsafe fn test_body(&self) {
        rt::object!(
            object = BasicPersistent::<GCed, WeakPersistentPolicy>::construct_g_ced_ptr(
                make_garbage_collected::<GCed>(self.get_allocation_handle()),
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_98_VALUE.p() })
            )
        );
        let header = HeapObjectHeader::from_object_mut(object.to_ptr().cast());
        rt::object!(visitor = TestRootMarkingVisitor::construct(self.get_marker()));
        expect_false!(
            header.is_marked::<{ AccessMode::NonAtomic as u8 }>(),
            c"../../test/unittests/heap/cppgc/marking-visitor-unittest.cc",
            c"header.IsMarked()",
            170
        );
        visitor.trace_g_ced_basic_persistent_4(object);
        expect_false_2!(
            header.is_marked::<{ AccessMode::NonAtomic as u8 }>(),
            c"../../test/unittests/heap/cppgc/marking-visitor-unittest.cc",
            c"header.IsMarked()",
            174
        );
    }
}

pub static MARKING_VISITOR_TEST_DONT_MARK_WEAK_PERSISTENT_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_marking_visitor_test_dont_mark_weak_persistent_test_test_info() {
    *MARKING_VISITOR_TEST_DONT_MARK_WEAK_PERSISTENT_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"MarkingVisitorTest".p(), rt::zeroed!(allocator<i8>))).0), c"DontMarkWeakPersistent".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/heap/cppgc/marking-visitor-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 163)).0), get_type_id_marking_visitor_test(), SuiteApiResolver::<MarkingVisitorTest>::get_set_up_case_or_suite_str(c"../../test/unittests/heap/cppgc/marking-visitor-unittest.cc".p(), 163), SuiteApiResolver::<MarkingVisitorTest>::get_tear_down_case_or_suite_str(c"../../test/unittests/heap/cppgc/marking-visitor-unittest.cc".p(), 163), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrMarkingVisitorTestDontMarkWeakPersistentTest>(TestFactoryImpl::<MarkingVisitorTestDontMarkWeakPersistentTest>::new_marking_visitor_test_dont_mark_weak_persistent_test())).0).release().cast())
    };
}

impl MarkingVisitorTestDontMarkWeakPersistentTest {
    #[inline]
    pub unsafe fn construct(&self) {
        MarkingVisitorTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(MARKING_VISITOR_TEST_DONT_MARK_WEAK_PERSISTENT_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { MarkingVisitorTest::destroy(self); }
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
    type_info: ptr::null(),
    slots: MarkingVisitorTestDontMarkWeakPersistentTestVtable {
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
pub struct MarkingVisitorTestDontMarkWeakPersistentMixinTest {
    pub base: MarkingVisitorTest,
}

rt::derives!(MarkingVisitorTestDontMarkWeakPersistentMixinTest, base: MarkingVisitorTest);

impl MarkingVisitorTestDontMarkWeakPersistentMixinTest {
    pub unsafe fn test_body(&self) {
        let object = make_garbage_collected::<GCedWithMixin>(self.get_allocation_handle());
        rt::object!(
            mixin = BasicPersistent::<Mixin, WeakPersistentPolicy>::construct_mixin_ptr(
                object.cast(),
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_199_VALUE.p() })
            )
        );
        let header = HeapObjectHeader::from_object_mut(object.cast());
        rt::object!(visitor = TestRootMarkingVisitor::construct(self.get_marker()));
        expect_false!(
            header.is_marked::<{ AccessMode::NonAtomic as u8 }>(),
            c"../../test/unittests/heap/cppgc/marking-visitor-unittest.cc",
            c"header.IsMarked()",
            185
        );
        visitor.trace_mixin(mixin);
        expect_false_2!(
            header.is_marked::<{ AccessMode::NonAtomic as u8 }>(),
            c"../../test/unittests/heap/cppgc/marking-visitor-unittest.cc",
            c"header.IsMarked()",
            189
        );
    }
}

pub static MARKING_VISITOR_TEST_DONT_MARK_WEAK_PERSISTENT_MIXIN_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_marking_visitor_test_dont_mark_weak_persistent_mixin_test_test_info() {
    *MARKING_VISITOR_TEST_DONT_MARK_WEAK_PERSISTENT_MIXIN_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"MarkingVisitorTest".p(), rt::zeroed!(allocator<i8>))).0), c"DontMarkWeakPersistentMixin".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/heap/cppgc/marking-visitor-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 177)).0), get_type_id_marking_visitor_test(), SuiteApiResolver::<MarkingVisitorTest>::get_set_up_case_or_suite_str(c"../../test/unittests/heap/cppgc/marking-visitor-unittest.cc".p(), 177), SuiteApiResolver::<MarkingVisitorTest>::get_tear_down_case_or_suite_str(c"../../test/unittests/heap/cppgc/marking-visitor-unittest.cc".p(), 177), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrMarkingVisitorTestDontMarkWeakPersistentMixinTest>(TestFactoryImpl::<MarkingVisitorTestDontMarkWeakPersistentMixinTest>::new_marking_visitor_test_dont_mark_weak_persistent_mixin_test())).0).release().cast())
    };
}

impl MarkingVisitorTestDontMarkWeakPersistentMixinTest {
    #[inline]
    pub unsafe fn construct(&self) {
        MarkingVisitorTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(MARKING_VISITOR_TEST_DONT_MARK_WEAK_PERSISTENT_MIXIN_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { MarkingVisitorTest::destroy(self); }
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
    type_info: ptr::null(),
    slots: MarkingVisitorTestDontMarkWeakPersistentMixinTestVtable {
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

// In construction objects are not marked.

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GCedWithInConstructionCallback {
    pub _empty: u8,
}

impl GCedWithInConstructionCallback {
    #[inline]
    pub unsafe fn construct(&self, callback: MarkingVisitorTestMarkMemberInConstructionTestTestBodyClosure) {
        callback.call(self.p());
    }

    #[inline]
    pub unsafe fn construct_2(&self, callback: MarkingVisitorTestDontMarkWeakMemberInConstructionTestTestBodyClosure) {
        callback.call(self.p());
    }

    #[inline]
    pub unsafe fn construct_3(&self, callback: MarkingVisitorTestMarkPersistentInConstructionTestTestBodyClosure) {
        callback.call(self.p());
    }
}

rt::forward!(GCedWithInConstructionCallback as ConstructWithCallback_2<MarkingVisitorTestMarkMemberInConstructionTestTestBodyClosure>: construct(&self, callback: MarkingVisitorTestMarkMemberInConstructionTestTestBodyClosure) = Self::construct);
rt::forward!(GCedWithInConstructionCallback as ConstructWithCallback_2<MarkingVisitorTestDontMarkWeakMemberInConstructionTestTestBodyClosure>: construct(&self, callback: MarkingVisitorTestDontMarkWeakMemberInConstructionTestTestBodyClosure) = Self::construct_2);
rt::forward!(GCedWithInConstructionCallback as ConstructWithCallback_2<MarkingVisitorTestMarkPersistentInConstructionTestTestBodyClosure>: construct(&self, callback: MarkingVisitorTestMarkPersistentInConstructionTestTestBodyClosure) = Self::construct_3);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MixinWithInConstructionCallback {
    pub base: GarbageCollectedMixin,
}

rt::derives!(MixinWithInConstructionCallback, base: GarbageCollectedMixin);

impl MixinWithInConstructionCallback {
    #[inline]
    pub unsafe fn construct(&self, callback: MarkingVisitorTestMarkMemberMixinInConstructionTestTestBodyClosure) {
        *self.p().cast::<GarbageCollectedMixin>().m() = GarbageCollectedMixin::new();
        self.m().vptr = Ptr::new(rt::table!(MIXIN_WITH_IN_CONSTRUCTION_CALLBACK_VTABLE));
        callback.call(self.p());
    }

    #[inline]
    pub unsafe fn construct_2(
        &self,
        callback: MarkingVisitorTestDontMarkWeakMemberMixinInConstructionTestTestBodyClosure,
    ) {
        *self.p().cast::<GarbageCollectedMixin>().m() = GarbageCollectedMixin::new();
        self.m().vptr = Ptr::new(rt::table!(MIXIN_WITH_IN_CONSTRUCTION_CALLBACK_VTABLE));
        callback.call(self.p());
    }

    #[inline]
    pub unsafe fn construct_3(&self, callback: MarkingVisitorTestMarkPersistentMixinInConstructionTestTestBodyClosure) {
        *self.p().cast::<GarbageCollectedMixin>().m() = GarbageCollectedMixin::new();
        self.m().vptr = Ptr::new(rt::table!(MIXIN_WITH_IN_CONSTRUCTION_CALLBACK_VTABLE));
        callback.call(self.p());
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
        type_info: ptr::null(),
        slots: MixinWithInConstructionCallbackVtable {
            trace: |p0, p1| unsafe { Ptr::new(p0 as *mut GarbageCollectedMixin).trace(Ptr::new(p1)) },
        },
    },));

rt::forward!(MixinWithInConstructionCallback as Construct<MarkingVisitorTestMarkMemberMixinInConstructionTestTestBodyClosure>: construct(&self, callback: MarkingVisitorTestMarkMemberMixinInConstructionTestTestBodyClosure) = Self::construct);
rt::forward!(MixinWithInConstructionCallback as Construct<MarkingVisitorTestDontMarkWeakMemberMixinInConstructionTestTestBodyClosure>: construct(&self, callback: MarkingVisitorTestDontMarkWeakMemberMixinInConstructionTestTestBodyClosure) = Self::construct_2);
rt::forward!(MixinWithInConstructionCallback as Construct<MarkingVisitorTestMarkPersistentMixinInConstructionTestTestBodyClosure>: construct(&self, callback: MarkingVisitorTestMarkPersistentMixinInConstructionTestTestBodyClosure) = Self::construct_3);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GCedWithMixinWithInConstructionCallback {
    pub base: MixinWithInConstructionCallback,
}

rt::derives!(GCedWithMixinWithInConstructionCallback, base: MixinWithInConstructionCallback);

impl GCedWithMixinWithInConstructionCallback {
    #[inline]
    pub unsafe fn construct<Callback: Copy>(&self, callback: Callback)
    where
        MixinWithInConstructionCallback: Construct<Callback>,
    {
        <MixinWithInConstructionCallback as Construct<Callback>>::construct(self, callback);
        self.m().vptr = Ptr::new(rt::table!(G_CED_WITH_MIXIN_WITH_IN_CONSTRUCTION_CALLBACK_VTABLE));
    }

    #[inline]
    pub unsafe fn trace(&self, p1: Ptr<Visitor>) {}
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
    type_info: ptr::null(),
    slots: GCedWithMixinWithInConstructionCallbackVtable { trace: |p0, p1| unsafe { (*p0).trace(Ptr::new(p1)) } },
},));

pub trait Construct<Callback>: Sized {
    unsafe fn construct(&self, callback: Callback);
}

rt::forward!(GCedWithMixinWithInConstructionCallback as Trace: trace(&self, p1: Ptr<Visitor>) = Self::trace);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MarkingVisitorTestMarkMemberInConstructionTest {
    pub base: MarkingVisitorTest,
}

rt::derives!(MarkingVisitorTestMarkMemberInConstructionTest, base: MarkingVisitorTest);

impl MarkingVisitorTestMarkMemberInConstructionTest {
    pub unsafe fn test_body(&self) {
        rt::object!(visitor = TestMarkingVisitor::construct(self.get_marker()));
        let gced = make_garbage_collected_4::<GCedWithInConstructionCallback, _, _>(
            self.get_allocation_handle(),
            Ptr::to(&mut MarkingVisitorTestMarkMemberInConstructionTestTestBodyClosure { visitor }),
        );
        let header = HeapObjectHeader::from_object_mut(gced.cast());
        expect_true!(
            visitor.marking_state().not_fully_constructed_worklist().contains_non_atomic(header),
            c"../../test/unittests/heap/cppgc/marking-visitor-unittest.cc",
            c"visitor.marking_state().not_fully_constructed_worklist().Contains( &header)",
            236
        );
        expect_false_2!(
            header.is_marked::<{ AccessMode::NonAtomic as u8 }>(),
            c"../../test/unittests/heap/cppgc/marking-visitor-unittest.cc",
            c"header.IsMarked()",
            237
        );
    }
}

pub static MARKING_VISITOR_TEST_MARK_MEMBER_IN_CONSTRUCTION_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_marking_visitor_test_mark_member_in_construction_test_test_info() {
    *MARKING_VISITOR_TEST_MARK_MEMBER_IN_CONSTRUCTION_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"MarkingVisitorTest".p(), rt::zeroed!(allocator<i8>))).0), c"MarkMemberInConstruction".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/heap/cppgc/marking-visitor-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 225)).0), get_type_id_marking_visitor_test(), SuiteApiResolver::<MarkingVisitorTest>::get_set_up_case_or_suite_str(c"../../test/unittests/heap/cppgc/marking-visitor-unittest.cc".p(), 225), SuiteApiResolver::<MarkingVisitorTest>::get_tear_down_case_or_suite_str(c"../../test/unittests/heap/cppgc/marking-visitor-unittest.cc".p(), 225), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrMarkingVisitorTestMarkMemberInConstructionTest>(TestFactoryImpl::<MarkingVisitorTestMarkMemberInConstructionTest>::new_marking_visitor_test_mark_member_in_construction_test())).0).release().cast())
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MarkingVisitorTestMarkMemberInConstructionTestTestBodyClosure {
    pub visitor: Ptr<TestMarkingVisitor>,
}

impl MarkingVisitorTestMarkMemberInConstructionTestTestBodyClosure {
    #[inline]
    pub unsafe fn call(&self, obj: Ptr<GCedWithInConstructionCallback>) {
        rt::local!(BasicMember<GCedWithInConstructionCallback, StrongMemberTag, DijkstraWriteBarrierPolicy>, object = <BasicMember<GCedWithInConstructionCallback, StrongMemberTag, DijkstraWriteBarrierPolicy>>::construct(obj));
        self.visitor.trace::<GCedWithInConstructionCallback>(object);
    }
}

impl MarkingVisitorTestMarkMemberInConstructionTest {
    #[inline]
    pub unsafe fn construct(&self) {
        MarkingVisitorTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(MARKING_VISITOR_TEST_MARK_MEMBER_IN_CONSTRUCTION_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { MarkingVisitorTest::destroy(self); }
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
    type_info: ptr::null(),
    slots: MarkingVisitorTestMarkMemberInConstructionTestVtable {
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
pub struct MarkingVisitorTestMarkMemberMixinInConstructionTest {
    pub base: MarkingVisitorTest,
}

rt::derives!(MarkingVisitorTestMarkMemberMixinInConstructionTest, base: MarkingVisitorTest);

impl MarkingVisitorTestMarkMemberMixinInConstructionTest {
    pub unsafe fn test_body(&self) {
        rt::object!(visitor = TestMarkingVisitor::construct(self.get_marker()));
        let gced = make_garbage_collected_4::<GCedWithMixinWithInConstructionCallback, _, _>(
            self.get_allocation_handle(),
            Ptr::to(&mut MarkingVisitorTestMarkMemberMixinInConstructionTestTestBodyClosure { visitor }),
        );
        let header = HeapObjectHeader::from_object_mut(gced.cast());
        expect_true!(
            visitor.marking_state().not_fully_constructed_worklist().contains_non_atomic(header),
            c"../../test/unittests/heap/cppgc/marking-visitor-unittest.cc",
            c"visitor.marking_state().not_fully_constructed_worklist().Contains( &header)",
            251
        );
        expect_false_2!(
            header.is_marked::<{ AccessMode::NonAtomic as u8 }>(),
            c"../../test/unittests/heap/cppgc/marking-visitor-unittest.cc",
            c"header.IsMarked()",
            252
        );
    }
}

pub static MARKING_VISITOR_TEST_MARK_MEMBER_MIXIN_IN_CONSTRUCTION_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_marking_visitor_test_mark_member_mixin_in_construction_test_test_info() {
    *MARKING_VISITOR_TEST_MARK_MEMBER_MIXIN_IN_CONSTRUCTION_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"MarkingVisitorTest".p(), rt::zeroed!(allocator<i8>))).0), c"MarkMemberMixinInConstruction".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/heap/cppgc/marking-visitor-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 240)).0), get_type_id_marking_visitor_test(), SuiteApiResolver::<MarkingVisitorTest>::get_set_up_case_or_suite_str(c"../../test/unittests/heap/cppgc/marking-visitor-unittest.cc".p(), 240), SuiteApiResolver::<MarkingVisitorTest>::get_tear_down_case_or_suite_str(c"../../test/unittests/heap/cppgc/marking-visitor-unittest.cc".p(), 240), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrMarkingVisitorTestMarkMemberMixinInConstructionTest>(TestFactoryImpl::<MarkingVisitorTestMarkMemberMixinInConstructionTest>::new_marking_visitor_test_mark_member_mixin_in_construction_test())).0).release().cast())
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MarkingVisitorTestMarkMemberMixinInConstructionTestTestBodyClosure {
    pub visitor: Ptr<TestMarkingVisitor>,
}

impl MarkingVisitorTestMarkMemberMixinInConstructionTestTestBodyClosure {
    #[inline]
    pub unsafe fn call(&self, obj: Ptr<MixinWithInConstructionCallback>) {
        rt::local!(BasicMember<MixinWithInConstructionCallback, StrongMemberTag, DijkstraWriteBarrierPolicy>, mixin = <BasicMember<MixinWithInConstructionCallback, StrongMemberTag, DijkstraWriteBarrierPolicy>>::construct(obj));
        self.visitor.trace_2::<MixinWithInConstructionCallback>(mixin);
    }
}

impl MarkingVisitorTestMarkMemberMixinInConstructionTest {
    #[inline]
    pub unsafe fn construct(&self) {
        MarkingVisitorTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(MARKING_VISITOR_TEST_MARK_MEMBER_MIXIN_IN_CONSTRUCTION_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { MarkingVisitorTest::destroy(self); }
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
    type_info: ptr::null(),
    slots: MarkingVisitorTestMarkMemberMixinInConstructionTestVtable {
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
pub struct MarkingVisitorTestDontMarkWeakMemberInConstructionTest {
    pub base: MarkingVisitorTest,
}

rt::derives!(MarkingVisitorTestDontMarkWeakMemberInConstructionTest, base: MarkingVisitorTest);

impl MarkingVisitorTestDontMarkWeakMemberInConstructionTest {
    pub unsafe fn test_body(&self) {
        rt::object!(visitor = TestMarkingVisitor::construct(self.get_marker()));
        let gced = make_garbage_collected_4::<GCedWithInConstructionCallback, _, _>(
            self.get_allocation_handle(),
            Ptr::to(&mut MarkingVisitorTestDontMarkWeakMemberInConstructionTestTestBodyClosure { visitor }),
        );
        let header = HeapObjectHeader::from_object_mut(gced.cast());
        expect_false!(
            visitor.marking_state().not_fully_constructed_worklist().contains_non_atomic(header),
            c"../../test/unittests/heap/cppgc/marking-visitor-unittest.cc",
            c"visitor.marking_state().not_fully_constructed_worklist().Contains( &header)",
            267
        );
        expect_false_2!(
            header.is_marked::<{ AccessMode::NonAtomic as u8 }>(),
            c"../../test/unittests/heap/cppgc/marking-visitor-unittest.cc",
            c"header.IsMarked()",
            268
        );
    }
}

pub static MARKING_VISITOR_TEST_DONT_MARK_WEAK_MEMBER_IN_CONSTRUCTION_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_marking_visitor_test_dont_mark_weak_member_in_construction_test_test_info() {
    *MARKING_VISITOR_TEST_DONT_MARK_WEAK_MEMBER_IN_CONSTRUCTION_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"MarkingVisitorTest".p(), rt::zeroed!(allocator<i8>))).0), c"DontMarkWeakMemberInConstruction".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/heap/cppgc/marking-visitor-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 255)).0), get_type_id_marking_visitor_test(), SuiteApiResolver::<MarkingVisitorTest>::get_set_up_case_or_suite_str(c"../../test/unittests/heap/cppgc/marking-visitor-unittest.cc".p(), 255), SuiteApiResolver::<MarkingVisitorTest>::get_tear_down_case_or_suite_str(c"../../test/unittests/heap/cppgc/marking-visitor-unittest.cc".p(), 255), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrMarkingVisitorTestDontMarkWeakMemberInConstructionTest>(TestFactoryImpl::<MarkingVisitorTestDontMarkWeakMemberInConstructionTest>::new_marking_visitor_test_dont_mark_weak_member_in_construction_test())).0).release().cast())
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MarkingVisitorTestDontMarkWeakMemberInConstructionTestTestBodyClosure {
    pub visitor: Ptr<TestMarkingVisitor>,
}

impl MarkingVisitorTestDontMarkWeakMemberInConstructionTestTestBodyClosure {
    #[inline]
    pub unsafe fn call(&self, obj: Ptr<GCedWithInConstructionCallback>) {
        rt::local!(BasicMember<GCedWithInConstructionCallback, WeakMemberTag, DijkstraWriteBarrierPolicy>, object = <BasicMember<GCedWithInConstructionCallback, WeakMemberTag, DijkstraWriteBarrierPolicy>>::construct(obj));
        self.visitor.trace_g_ced_with_in_construction_callback(object);
    }
}

impl MarkingVisitorTestDontMarkWeakMemberInConstructionTest {
    #[inline]
    pub unsafe fn construct(&self) {
        MarkingVisitorTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(MARKING_VISITOR_TEST_DONT_MARK_WEAK_MEMBER_IN_CONSTRUCTION_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { MarkingVisitorTest::destroy(self); }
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
    type_info: ptr::null(),
    slots: MarkingVisitorTestDontMarkWeakMemberInConstructionTestVtable {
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
pub struct MarkingVisitorTestDontMarkWeakMemberMixinInConstructionTest {
    pub base: MarkingVisitorTest,
}

rt::derives!(MarkingVisitorTestDontMarkWeakMemberMixinInConstructionTest, base: MarkingVisitorTest);

impl MarkingVisitorTestDontMarkWeakMemberMixinInConstructionTest {
    pub unsafe fn test_body(&self) {
        rt::object!(visitor = TestMarkingVisitor::construct(self.get_marker()));
        let gced = make_garbage_collected_4::<GCedWithMixinWithInConstructionCallback, _, _>(
            self.get_allocation_handle(),
            Ptr::to(&mut MarkingVisitorTestDontMarkWeakMemberMixinInConstructionTestTestBodyClosure { visitor }),
        );
        let header = HeapObjectHeader::from_object_mut(gced.cast());
        expect_false!(
            visitor.marking_state().not_fully_constructed_worklist().contains_non_atomic(header),
            c"../../test/unittests/heap/cppgc/marking-visitor-unittest.cc",
            c"visitor.marking_state().not_fully_constructed_worklist().Contains( &header)",
            283
        );
        expect_false_2!(
            header.is_marked::<{ AccessMode::NonAtomic as u8 }>(),
            c"../../test/unittests/heap/cppgc/marking-visitor-unittest.cc",
            c"header.IsMarked()",
            284
        );
    }
}

pub static MARKING_VISITOR_TEST_DONT_MARK_WEAK_MEMBER_MIXIN_IN_CONSTRUCTION_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_marking_visitor_test_dont_mark_weak_member_mixin_in_construction_test_test_info() {
    *MARKING_VISITOR_TEST_DONT_MARK_WEAK_MEMBER_MIXIN_IN_CONSTRUCTION_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"MarkingVisitorTest".p(), rt::zeroed!(allocator<i8>))).0), c"DontMarkWeakMemberMixinInConstruction".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/heap/cppgc/marking-visitor-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 271)).0), get_type_id_marking_visitor_test(), SuiteApiResolver::<MarkingVisitorTest>::get_set_up_case_or_suite_str(c"../../test/unittests/heap/cppgc/marking-visitor-unittest.cc".p(), 271), SuiteApiResolver::<MarkingVisitorTest>::get_tear_down_case_or_suite_str(c"../../test/unittests/heap/cppgc/marking-visitor-unittest.cc".p(), 271), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrMarkingVisitorTestDontMarkWeakMemberMixinInConstructionTest>(TestFactoryImpl::<MarkingVisitorTestDontMarkWeakMemberMixinInConstructionTest>::new_marking_visitor_test_dont_mark_weak_member_mixin_in_construction_test())).0).release().cast())
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MarkingVisitorTestDontMarkWeakMemberMixinInConstructionTestTestBodyClosure {
    pub visitor: Ptr<TestMarkingVisitor>,
}

impl MarkingVisitorTestDontMarkWeakMemberMixinInConstructionTestTestBodyClosure {
    #[inline]
    pub unsafe fn call(&self, obj: Ptr<MixinWithInConstructionCallback>) {
        rt::local!(BasicMember<MixinWithInConstructionCallback, WeakMemberTag, DijkstraWriteBarrierPolicy>, mixin = <BasicMember<MixinWithInConstructionCallback, WeakMemberTag, DijkstraWriteBarrierPolicy>>::construct(obj));
        self.visitor.trace_mixin_with_in_construction_callback(mixin);
    }
}

impl MarkingVisitorTestDontMarkWeakMemberMixinInConstructionTest {
    #[inline]
    pub unsafe fn construct(&self) {
        MarkingVisitorTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(MARKING_VISITOR_TEST_DONT_MARK_WEAK_MEMBER_MIXIN_IN_CONSTRUCTION_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { MarkingVisitorTest::destroy(self); }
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
    type_info: ptr::null(),
    slots: MarkingVisitorTestDontMarkWeakMemberMixinInConstructionTestVtable {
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
pub struct MarkingVisitorTestMarkPersistentInConstructionTest {
    pub base: MarkingVisitorTest,
}

rt::derives!(MarkingVisitorTestMarkPersistentInConstructionTest, base: MarkingVisitorTest);

impl MarkingVisitorTestMarkPersistentInConstructionTest {
    pub unsafe fn test_body(&self) {
        rt::object!(visitor = TestRootMarkingVisitor::construct(self.get_marker()));
        let gced = make_garbage_collected_4::<GCedWithInConstructionCallback, _, _>(
            self.get_allocation_handle(),
            Ptr::to(&mut MarkingVisitorTestMarkPersistentInConstructionTestTestBodyClosure { visitor }),
        );
        let header = HeapObjectHeader::from_object_mut(gced.cast());
        expect_true!(
            visitor.marking_state().not_fully_constructed_worklist().contains_non_atomic(header),
            c"../../test/unittests/heap/cppgc/marking-visitor-unittest.cc",
            c"visitor.marking_state().not_fully_constructed_worklist().Contains( &header)",
            298
        );
        expect_false_2!(
            header.is_marked::<{ AccessMode::NonAtomic as u8 }>(),
            c"../../test/unittests/heap/cppgc/marking-visitor-unittest.cc",
            c"header.IsMarked()",
            299
        );
    }
}

pub static MARKING_VISITOR_TEST_MARK_PERSISTENT_IN_CONSTRUCTION_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_marking_visitor_test_mark_persistent_in_construction_test_test_info() {
    *MARKING_VISITOR_TEST_MARK_PERSISTENT_IN_CONSTRUCTION_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"MarkingVisitorTest".p(), rt::zeroed!(allocator<i8>))).0), c"MarkPersistentInConstruction".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/heap/cppgc/marking-visitor-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 287)).0), get_type_id_marking_visitor_test(), SuiteApiResolver::<MarkingVisitorTest>::get_set_up_case_or_suite_str(c"../../test/unittests/heap/cppgc/marking-visitor-unittest.cc".p(), 287), SuiteApiResolver::<MarkingVisitorTest>::get_tear_down_case_or_suite_str(c"../../test/unittests/heap/cppgc/marking-visitor-unittest.cc".p(), 287), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrMarkingVisitorTestMarkPersistentInConstructionTest>(TestFactoryImpl::<MarkingVisitorTestMarkPersistentInConstructionTest>::new_marking_visitor_test_mark_persistent_in_construction_test())).0).release().cast())
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MarkingVisitorTestMarkPersistentInConstructionTestTestBodyClosure {
    pub visitor: Ptr<TestRootMarkingVisitor>,
}

impl MarkingVisitorTestMarkPersistentInConstructionTestTestBodyClosure {
    #[inline]
    pub unsafe fn call(&self, obj: Ptr<GCedWithInConstructionCallback>) {
        rt::object!(object = BasicPersistent::<GCedWithInConstructionCallback, StrongPersistentPolicy>::construct_g_ced_with_in_construction_callback(obj, SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_442_VALUE.p() })));
        self.visitor.trace::<GCedWithInConstructionCallback>(object);
    }
}

impl MarkingVisitorTestMarkPersistentInConstructionTest {
    #[inline]
    pub unsafe fn construct(&self) {
        MarkingVisitorTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(MARKING_VISITOR_TEST_MARK_PERSISTENT_IN_CONSTRUCTION_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { MarkingVisitorTest::destroy(self); }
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
    type_info: ptr::null(),
    slots: MarkingVisitorTestMarkPersistentInConstructionTestVtable {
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
pub struct MarkingVisitorTestMarkPersistentMixinInConstructionTest {
    pub base: MarkingVisitorTest,
}

rt::derives!(MarkingVisitorTestMarkPersistentMixinInConstructionTest, base: MarkingVisitorTest);

impl MarkingVisitorTestMarkPersistentMixinInConstructionTest {
    pub unsafe fn test_body(&self) {
        rt::object!(visitor = TestRootMarkingVisitor::construct(self.get_marker()));
        let gced = make_garbage_collected_4::<GCedWithMixinWithInConstructionCallback, _, _>(
            self.get_allocation_handle(),
            Ptr::to(&mut MarkingVisitorTestMarkPersistentMixinInConstructionTestTestBodyClosure { visitor }),
        );
        let header = HeapObjectHeader::from_object_mut(gced.cast());
        expect_true!(
            visitor.marking_state().not_fully_constructed_worklist().contains_non_atomic(header),
            c"../../test/unittests/heap/cppgc/marking-visitor-unittest.cc",
            c"visitor.marking_state().not_fully_constructed_worklist().Contains( &header)",
            313
        );
        expect_false_2!(
            header.is_marked::<{ AccessMode::NonAtomic as u8 }>(),
            c"../../test/unittests/heap/cppgc/marking-visitor-unittest.cc",
            c"header.IsMarked()",
            314
        );
    }
}

pub static MARKING_VISITOR_TEST_MARK_PERSISTENT_MIXIN_IN_CONSTRUCTION_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_marking_visitor_test_mark_persistent_mixin_in_construction_test_test_info() {
    *MARKING_VISITOR_TEST_MARK_PERSISTENT_MIXIN_IN_CONSTRUCTION_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"MarkingVisitorTest".p(), rt::zeroed!(allocator<i8>))).0), c"MarkPersistentMixinInConstruction".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/heap/cppgc/marking-visitor-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 302)).0), get_type_id_marking_visitor_test(), SuiteApiResolver::<MarkingVisitorTest>::get_set_up_case_or_suite_str(c"../../test/unittests/heap/cppgc/marking-visitor-unittest.cc".p(), 302), SuiteApiResolver::<MarkingVisitorTest>::get_tear_down_case_or_suite_str(c"../../test/unittests/heap/cppgc/marking-visitor-unittest.cc".p(), 302), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrMarkingVisitorTestMarkPersistentMixinInConstructionTest>(TestFactoryImpl::<MarkingVisitorTestMarkPersistentMixinInConstructionTest>::new_marking_visitor_test_mark_persistent_mixin_in_construction_test())).0).release().cast())
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MarkingVisitorTestMarkPersistentMixinInConstructionTestTestBodyClosure {
    pub visitor: Ptr<TestRootMarkingVisitor>,
}

impl MarkingVisitorTestMarkPersistentMixinInConstructionTestTestBodyClosure {
    #[inline]
    pub unsafe fn call(&self, obj: Ptr<MixinWithInConstructionCallback>) {
        rt::object!(mixin = BasicPersistent::<MixinWithInConstructionCallback, StrongPersistentPolicy>::construct_mixin_with_in_construction_callback(obj, SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_5_VALUE.p() })));
        self.visitor.trace_basic_persistent::<MixinWithInConstructionCallback>(mixin);
    }
}

impl MarkingVisitorTestMarkPersistentMixinInConstructionTest {
    #[inline]
    pub unsafe fn construct(&self) {
        MarkingVisitorTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(MARKING_VISITOR_TEST_MARK_PERSISTENT_MIXIN_IN_CONSTRUCTION_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { MarkingVisitorTest::destroy(self); }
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
    type_info: ptr::null(),
    slots: MarkingVisitorTestMarkPersistentMixinInConstructionTestVtable {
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
pub struct MarkingVisitorTestStrongTracingMarksWeakMemberTest {
    pub base: MarkingVisitorTest,
}

rt::derives!(MarkingVisitorTestStrongTracingMarksWeakMemberTest, base: MarkingVisitorTest);

impl MarkingVisitorTestStrongTracingMarksWeakMemberTest {
    pub unsafe fn test_body(&self) {
        rt::local!(BasicMember<GCed, WeakMemberTag, DijkstraWriteBarrierPolicy>, object = <BasicMember<GCed, WeakMemberTag, DijkstraWriteBarrierPolicy>>::construct(make_garbage_collected::<GCed>(self.get_allocation_handle())));
        let header = HeapObjectHeader::from_object_mut(object.to_ptr().cast());
        rt::object!(visitor = TestMarkingVisitor::construct(self.get_marker()));
        expect_false!(
            header.is_marked::<{ AccessMode::NonAtomic as u8 }>(),
            c"../../test/unittests/heap/cppgc/marking-visitor-unittest.cc",
            c"header.IsMarked()",
            323
        );
        visitor.trace_strongly::<GCed>(object);
        expect_true_2!(
            header.is_marked::<{ AccessMode::NonAtomic as u8 }>(),
            c"../../test/unittests/heap/cppgc/marking-visitor-unittest.cc",
            c"header.IsMarked()",
            327
        );
    }
}

pub static MARKING_VISITOR_TEST_STRONG_TRACING_MARKS_WEAK_MEMBER_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_marking_visitor_test_strong_tracing_marks_weak_member_test_test_info() {
    *MARKING_VISITOR_TEST_STRONG_TRACING_MARKS_WEAK_MEMBER_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"MarkingVisitorTest".p(), rt::zeroed!(allocator<i8>))).0), c"StrongTracingMarksWeakMember".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/heap/cppgc/marking-visitor-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 317)).0), get_type_id_marking_visitor_test(), SuiteApiResolver::<MarkingVisitorTest>::get_set_up_case_or_suite_str(c"../../test/unittests/heap/cppgc/marking-visitor-unittest.cc".p(), 317), SuiteApiResolver::<MarkingVisitorTest>::get_tear_down_case_or_suite_str(c"../../test/unittests/heap/cppgc/marking-visitor-unittest.cc".p(), 317), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrMarkingVisitorTestStrongTracingMarksWeakMemberTest>(TestFactoryImpl::<MarkingVisitorTestStrongTracingMarksWeakMemberTest>::new_marking_visitor_test_strong_tracing_marks_weak_member_test())).0).release().cast())
    };
}

impl MarkingVisitorTestStrongTracingMarksWeakMemberTest {
    #[inline]
    pub unsafe fn construct(&self) {
        MarkingVisitorTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(MARKING_VISITOR_TEST_STRONG_TRACING_MARKS_WEAK_MEMBER_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { MarkingVisitorTest::destroy(self); }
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
    type_info: ptr::null(),
    slots: MarkingVisitorTestStrongTracingMarksWeakMemberTestVtable {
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
pub struct GCedWithDestructor {
    pub is_child: bool,
}

impl GCedWithDestructor {
    #[inline]
    pub unsafe fn new(is_child: bool) -> Self { Self { is_child } }

    #[inline]
    pub unsafe fn destroy(&self) { *G_FINALIZED.p().m() = (*G_FINALIZED.p()).wrapping_add(1); }
}

pub static G_FINALIZED: rt::Global<usize> = rt::Global::new(0);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GCedWithInConstructionCallbackWithMember {
    pub base: GCedWithDestructor,
    pub member: BasicMember<GCed, StrongMemberTag, DijkstraWriteBarrierPolicy>,
}

rt::derives!(GCedWithInConstructionCallbackWithMember, base: GCedWithDestructor);

impl GCedWithInConstructionCallbackWithMember {
    #[inline]
    pub unsafe fn destroy(&self) { GCedWithDestructor::destroy(self); }

    #[inline]
    pub unsafe fn construct(
        &self,
        callback: ConservativeTracerTestTraceConservativelyInConstructionObjectTestTestBodyClosure,
    ) {
        *self.p().cast::<GCedWithDestructor>().m() = GCedWithDestructor::new(true);
        self.m().member = <BasicMember<GCed, StrongMemberTag, DijkstraWriteBarrierPolicy>>::new();
        callback.call(self.p());
    }

    #[inline]
    pub unsafe fn trace_after_dispatch(&self, v: Ptr<Visitor>) { v.trace(self.member.p()); }
}

impl GCedWithDestructor {
    pub unsafe fn trace(&self, v: Ptr<Visitor>) {
        if self.is_child {
            self.p().cast::<GCedWithInConstructionCallbackWithMember>().trace_after_dispatch(v);
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConservativeTracerTest {
    pub base: TestWithHeap,
}

rt::derives!(ConservativeTracerTest, base: TestWithHeap);

impl ConservativeTracerTest {
    #[inline]
    pub unsafe fn destroy(&self) { TestWithHeap::destroy(self); }

    #[inline]
    pub unsafe fn construct(&self) {
        TestWithHeap::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(CONSERVATIVE_TRACER_TEST_VTABLE));
        *G_FINALIZED.p().m() = 0;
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
        type_info: ptr::null(),
        slots: ConservativeTracerTestVtable {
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
pub struct ConservativeTracerTestTraceConservativelyInConstructionObjectTest {
    pub base: ConservativeTracerTest,
}

rt::derives!(ConservativeTracerTestTraceConservativelyInConstructionObjectTest, base: ConservativeTracerTest);

impl ConservativeTracerTestTraceConservativelyInConstructionObjectTest {
    pub unsafe fn test_body(&self) {
        let mut gced: Ptr<GCedWithInConstructionCallbackWithMember> = Ptr::null();
        rt::store_volatile(
            gced.p(),
            make_garbage_collected_4::<GCedWithInConstructionCallbackWithMember, _, _>(
                self.get_allocation_handle(),
                Ptr::to(&mut ConservativeTracerTestTraceConservativelyInConstructionObjectTestTestBodyClosure {
                    this_: self.p(),
                }),
            ),
        );
        self.conservative_gc();
        expect_eq!(
            Ptr::to(&mut 0),
            G_FINALIZED.p(),
            u32,
            usize,
            c"0u",
            c"GCedWithDestructor::g_finalized",
            c"../../test/unittests/heap/cppgc/marking-visitor-unittest.cc",
            391
        );
        // Call into HoH::get_gc_info_index to prevent the compiler to optimize away the
        // stack variable.
        expect_eq_2!(
            Ptr::to(
                &mut HeapObjectHeader::from_object_mut(
                    rt::load_volatile::<Ptr<GCedWithInConstructionCallbackWithMember>>(gced.p()).cast()
                )
                .get_gc_info_index::<{ AccessMode::NonAtomic as u8 }>()
            ),
            Ptr::to(&mut GCInfoTrait::<GCedWithInConstructionCallbackWithMember>::index()),
            u16,
            u16,
            c"HeapObjectHeader::FromObject(gced).GetGCInfoIndex()",
            c"GCInfoTrait<GCedWithInConstructionCallbackWithMember>::Index()",
            c"../../test/unittests/heap/cppgc/marking-visitor-unittest.cc",
            395
        );
    }
}

pub static CONSERVATIVE_TRACER_TEST_TRACE_CONSERVATIVELY_IN_CONSTRUCTION_OBJECT_TEST_TEST_INFO: rt::Late<
    Ptr<TestInfo>,
> = rt::Late::zeroed();

pub unsafe fn start_conservative_tracer_test_trace_conservatively_in_construction_object_test_test_info() {
    *CONSERVATIVE_TRACER_TEST_TRACE_CONSERVATIVELY_IN_CONSTRUCTION_OBJECT_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"ConservativeTracerTest".p(), rt::zeroed!(allocator<i8>))).0), c"TraceConservativelyInConstructionObject".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/heap/cppgc/marking-visitor-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 376)).0), get_type_id_conservative_tracer_test(), SuiteApiResolver::<ConservativeTracerTest>::get_set_up_case_or_suite_str(c"../../test/unittests/heap/cppgc/marking-visitor-unittest.cc".p(), 376), SuiteApiResolver::<ConservativeTracerTest>::get_tear_down_case_or_suite_str(c"../../test/unittests/heap/cppgc/marking-visitor-unittest.cc".p(), 376), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrConservativeTracerTestTraceConservativelyInConstructionObjectTest>(TestFactoryImpl::<ConservativeTracerTestTraceConservativelyInConstructionObjectTest>::new_conservative_tracer_test_trace_conservatively_in_construction_object_test())).0).release().cast())
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConservativeTracerTestTraceConservativelyInConstructionObjectTestTestBodyClosure {
    pub this_: Ptr<ConservativeTracerTestTraceConservativelyInConstructionObjectTest>,
}

impl ConservativeTracerTestTraceConservativelyInConstructionObjectTestTestBodyClosure {
    #[inline(never)]
    pub unsafe fn call(&self, obj: Ptr<GCedWithInConstructionCallbackWithMember>) {
        ConservativeTracerTestTraceConservativelyInConstructionObjectTestTestBodyClosure_2 { _empty: 0 }
            .call(obj, self.this_.get_allocation_handle());
        self.this_.conservative_gc();
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConservativeTracerTestTraceConservativelyInConstructionObjectTestTestBodyClosure_2 {
    pub _empty: u8,
}

impl ConservativeTracerTestTraceConservativelyInConstructionObjectTestTestBodyClosure_2 {
    #[inline(never)]
    pub unsafe fn call(&self, obj: Ptr<GCedWithInConstructionCallbackWithMember>, handle: Ptr<AllocationHandle>) {
        obj.member.assign_ptr(make_garbage_collected::<GCed>(handle));
    }
}

impl ConservativeTracerTestTraceConservativelyInConstructionObjectTest {
    #[inline]
    pub unsafe fn construct(&self) {
        ConservativeTracerTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(CONSERVATIVE_TRACER_TEST_TRACE_CONSERVATIVELY_IN_CONSTRUCTION_OBJECT_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { ConservativeTracerTest::destroy(self); }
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
    type_info: ptr::null(),
    slots: ConservativeTracerTestTraceConservativelyInConstructionObjectTestVtable {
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
pub struct ConservativeTracerTestTraceConservativelyStackTest {
    pub base: ConservativeTracerTest,
}

rt::derives!(ConservativeTracerTestTraceConservativelyStackTest, base: ConservativeTracerTest);

impl ConservativeTracerTestTraceConservativelyStackTest {
    pub unsafe fn test_body(&self) {
        let mut members: array_16 = rt::zeroed!(array_16);
        rt::store_volatile(
            members.p(),
            ConservativeTracerTestTraceConservativelyStackTestTestBodyClosure { this_: self.p() }.call(),
        );
        self.conservative_gc();
        expect_eq!(
            Ptr::to(&mut 0),
            G_FINALIZED.p(),
            u32,
            usize,
            c"0u",
            c"GCedWithDestructor::g_finalized",
            c"../../test/unittests/heap/cppgc/marking-visitor-unittest.cc",
            412
        );
        // Call into HoH::get_gc_info_index to prevent the compiler to optimize away the
        // stack variable.
        rt::local!(BasicMember<GCedWithDestructor, StrongMemberTag, DijkstraWriteBarrierPolicy>, member = <BasicMember<GCedWithDestructor, StrongMemberTag, DijkstraWriteBarrierPolicy>>::construct_copy(members.index_mut(0)));
        expect_eq_2!(
            Ptr::to(
                &mut HeapObjectHeader::from_object_mut(member.get().cast())
                    .get_gc_info_index::<{ AccessMode::NonAtomic as u8 }>()
            ),
            Ptr::to(&mut GCInfoTrait::<GCedWithDestructor>::index()),
            u16,
            u16,
            c"HeapObjectHeader::FromObject(member.Get()).GetGCInfoIndex()",
            c"GCInfoTrait<GCedWithDestructor>::Index()",
            c"../../test/unittests/heap/cppgc/marking-visitor-unittest.cc",
            418
        );
    }
}

pub static CONSERVATIVE_TRACER_TEST_TRACE_CONSERVATIVELY_STACK_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_conservative_tracer_test_trace_conservatively_stack_test_test_info() {
    *CONSERVATIVE_TRACER_TEST_TRACE_CONSERVATIVELY_STACK_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"ConservativeTracerTest".p(), rt::zeroed!(allocator<i8>))).0), c"TraceConservativelyStack".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/heap/cppgc/marking-visitor-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 398)).0), get_type_id_conservative_tracer_test(), SuiteApiResolver::<ConservativeTracerTest>::get_set_up_case_or_suite_str(c"../../test/unittests/heap/cppgc/marking-visitor-unittest.cc".p(), 398), SuiteApiResolver::<ConservativeTracerTest>::get_tear_down_case_or_suite_str(c"../../test/unittests/heap/cppgc/marking-visitor-unittest.cc".p(), 398), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrConservativeTracerTestTraceConservativelyStackTest>(TestFactoryImpl::<ConservativeTracerTestTraceConservativelyStackTest>::new_conservative_tracer_test_trace_conservatively_stack_test())).0).release().cast())
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConservativeTracerTestTraceConservativelyStackTestTestBodyClosure {
    pub this_: Ptr<ConservativeTracerTestTraceConservativelyStackTest>,
}

impl ConservativeTracerTestTraceConservativelyStackTestTestBodyClosure {
    #[inline(never)]
    pub unsafe fn call(&self) -> array_16 {
        let members = array_16::new_2();
        for member in rt::each(members.begin_mut().__i, members.end_mut().__i) {
            member.assign_ptr(make_garbage_collected::<GCedWithDestructor>(self.this_.get_allocation_handle()));
        }
        members
    }
}

impl ConservativeTracerTestTraceConservativelyStackTest {
    #[inline]
    pub unsafe fn construct(&self) {
        ConservativeTracerTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(CONSERVATIVE_TRACER_TEST_TRACE_CONSERVATIVELY_STACK_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { ConservativeTracerTest::destroy(self); }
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
    type_info: ptr::null(),
    slots: ConservativeTracerTestTraceConservativelyStackTestVtable {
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
