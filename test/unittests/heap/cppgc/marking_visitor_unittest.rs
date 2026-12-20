// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/heap/cppgc/marking-visitor-unittest.cc

use crate::include::cppgc::garbage_collected::GarbageCollectedMixin;
use crate::include::cppgc::liveness_broker::LivenessBroker;
use crate::include::cppgc::trace_trait::TraceDescriptor;
use crate::include::cppgc::visitor::{RootVisitor, Visitor};
use crate::include::v8_source_location::SourceLocation;
use crate::lib::__memory::allocator::allocator_i8;
use crate::lib::source_location::source_location;
use crate::lib::string::string;
use crate::lib::string_view::string_view;
use crate::src::base::macros::Use;
use crate::src::copies::lib::__memory::unique_ptr::unique_ptr_Marker;
use crate::src::heap::cppgc_internal::heap::Heap;
use crate::src::heap::cppgc_internal::heap_object_header::HeapObjectHeader;
use crate::src::heap::cppgc_internal::marker::{Marker, MarkerBase};
use crate::src::heap::cppgc_internal::marking_state::{
    BasicMarkingState, BasicMarkingState_vtable, MarkingStateBase, MutatorMarkingState,
};
use crate::src::heap::cppgc_internal::marking_visitor::{MarkingVisitorBase, MutatorMarkingVisitor, RootMarkingVisitor};
use crate::src::heap::cppgc_internal::marking_worklists::MarkingWorklists_ExternalMarkingWorklist;
use crate::src::heap::cppgc_internal::object_allocator::AllocationHandle;
use crate::test_::unittests::copies::include::cppgc::allocation::{
    MakeGarbageCollected_4aa4, MakeGarbageCollected_5415, MakeGarbageCollected_654e, MakeGarbageCollected_90a8,
    MakeGarbageCollected_9c63, MakeGarbageCollected_GCedWithDestructor, MakeGarbageCollected_d313,
    MakeGarbageCollected_f1c1, cppgc_MakeGarbageCollected_GCedWithMixin_AllocationHandle_ref_336_f9891,
    cppgc_MakeGarbageCollected_GCed_AllocationHandle_ref_336_794d0,
};
use crate::test_::unittests::copies::include::cppgc::internal::gc_info::{GCInfoTrait_235a, GCInfoTrait_GCedWithDestructor};
use crate::test_::unittests::copies::include::cppgc::member::{
    BasicMember_3dfe, BasicMember_4353, BasicMember_GCed_5bc5, BasicMember_GCed_96c5, BasicMember_Mixin_4200,
    BasicMember_Mixin_5322, BasicMember_b5a8, BasicMember_b783, BasicMember_df47,
};
use crate::test_::unittests::copies::include::cppgc::persistent::{
    BasicPersistent_Mixin_StrongPersistentPolicy, BasicPersistent_Mixin_WeakPersistentPolicy, BasicPersistent_a65b,
    BasicPersistent_fa03, internal_BasicPersistent_GCed_StrongPersistentPolicy_67feb,
    internal_BasicPersistent_GCed_WeakPersistentPolicy_f4bba,
};
use crate::test_::unittests::copies::lib::__memory::unique_ptr::{
    __Cr_make_unique_ac98_712_0ac98, __Cr_make_unique_c0d4_712_bc0d4, __Cr_make_unique_ec63_712_cec63,
    __Cr_unique_ptr_20f1_920f1, __Cr_unique_ptr_f0ef_6f0ef, make_unique_051f, make_unique_09e7, make_unique_1c13,
    make_unique_1e98, make_unique_3561, make_unique_3cb1, make_unique_41ae, make_unique_5073, make_unique_555a,
    make_unique_690d, make_unique_781f, make_unique_8800, make_unique_9246, make_unique_973d,
    make_unique_Marker_Heap_ref_175e, make_unique_f780, unique_ptr_06eb, unique_ptr_0ab6, unique_ptr_19c9,
    unique_ptr_474a, unique_ptr_5c18, unique_ptr_66ea, unique_ptr_7c60, unique_ptr_8f3b, unique_ptr_9431,
    unique_ptr_96aa, unique_ptr_b14b, unique_ptr_b341, unique_ptr_bc27, unique_ptr_c3af, unique_ptr_e5bc,
    unique_ptr_f1a5,
};
use crate::test_::unittests::copies::lib::array::array_4c83;
use crate::test_::unittests::copies::lib::source_location::{
    __Cr_source_location___impl_value_018a3, __Cr_source_location___impl_value_0a73f,
    __Cr_source_location___impl_value_846a4, __Cr_source_location___impl_value_9948d,
    __Cr_source_location___impl_value_bb7ca, __Cr_source_location___impl_value_f091c,
};
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    GetTypeId_ConservativeTracerTest, GetTypeId_MarkingVisitorTest, SuiteApiResolver_ConservativeTracerTest,
    SuiteApiResolver_MarkingVisitorTest,
};
use crate::test_::unittests::heap::cppgc::tests::{TestWithHeap, TestWithPlatform};
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    AssertHelper, EqHelper, Test, TestInfo, Test_Setup_should_be_spelled_SetUp,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::{
    AssertionResult, AssertionResultExpectation,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_test_part::TestPartResult;
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, TestFactoryBase,
};
use crate::third_party::googletest::src::googletest::src::gtest::{GetBoolAssertionFailureMessage, MakeAndRegisterTestInfo};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MarkingVisitorTest {
    pub base: TestWithHeap,
    pub marker_: unique_ptr_Marker,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MarkingVisitorTest_vtable {
    pub destroy: unsafe fn(*mut MarkingVisitorTest),
    pub delete: unsafe fn(*mut MarkingVisitorTest),
    pub SetUp: unsafe fn(*mut MarkingVisitorTest),
    pub TearDown: unsafe fn(*mut MarkingVisitorTest),
    pub TestBody: unsafe fn(*mut MarkingVisitorTest),
    pub Setup: unsafe fn(*mut MarkingVisitorTest) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static MarkingVisitorTest_VTABLE: rt::Const<(rt::VTable<MarkingVisitorTest_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: MarkingVisitorTest_vtable {
            destroy: MarkingVisitorTest::dtor,
            delete: |p0| unsafe {
                MarkingVisitorTest::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
            TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
            TestBody: |p0| rt::pure_virtual(),
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        },
    },));

impl MarkingVisitorTest {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        TestWithHeap::ctor(this as *mut TestWithHeap);
        *(this as *mut *const rt::Table) = &raw const MarkingVisitorTest_VTABLE.0.0.slots as *const rt::Table;
        (*this).marker_ = {
            make_unique_Marker_Heap_ref_175e(
                Heap::internal_From_Heap_ptr_ec67b(TestWithHeap::GetHeap(this as *const TestWithHeap)),
                rt::scoped(TestWithPlatform::GetPlatformHandle(&raw const (*this).base.base)).0.get(),
            )
        };
        MarkerBase::StartMarking((*this).marker_.op_arrow() as *mut MarkerBase);
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        *(this as *mut *const rt::Table) = &raw const MarkingVisitorTest_VTABLE.0.0.slots as *const rt::Table;
        MarkerBase::ClearAllWorklistsForTesting((*this).marker_.op_arrow() as *mut MarkerBase);
        unique_ptr_Marker::dtor(&raw mut (*this).marker_);
        TestWithHeap::dtor(this as *mut TestWithHeap);
    }

    #[inline]
    pub unsafe fn GetMarker(this: *mut Self) -> *mut Marker { (*this).marker_.get() }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GCed {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Mixin_vtable {
    pub Trace: unsafe fn(*const Mixin, *mut Visitor),
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Mixin {
    pub base: GarbageCollectedMixin,
}

pub static Mixin_VTABLE: rt::Const<(rt::VTable<Mixin_vtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: Mixin_vtable {
        Trace: |p0, p1| unsafe { GarbageCollectedMixin::Trace(p0 as *const GarbageCollectedMixin, p1) },
    },
},));

impl Mixin {
    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self { base: GarbageCollectedMixin::new() };
        this.base.vptr = &raw const Mixin_VTABLE.0.0.slots as *const rt::Table;
        this
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GCedWithMixin_vtable {
    pub Trace: unsafe fn(*const GCedWithMixin, *mut Visitor),
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GCedWithMixin {
    pub base: Mixin,
}

pub static GCedWithMixin_VTABLE: rt::Const<(rt::VTable<GCedWithMixin_vtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: GCedWithMixin_vtable { Trace: GCedWithMixin::Trace },
},));

impl GCedWithMixin {
    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self { base: Mixin::new() };
        this.base.base.vptr = &raw const GCedWithMixin_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn Trace(this: *const Self, p1: *mut Visitor) {}
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TestMarkingVisitor {
    pub base: MutatorMarkingVisitor,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TestMarkingVisitor_vtable {
    pub destroy: unsafe fn(*mut TestMarkingVisitor),
    pub delete: unsafe fn(*mut TestMarkingVisitor),
    pub RegisterWeakCallback: unsafe fn(
        *mut TestMarkingVisitor,
        Option<unsafe fn(*const LivenessBroker, *const rt::c_void)>,
        *const rt::c_void,
    ),
    pub DeferTraceToMutatorThreadIfConcurrent: unsafe fn(
        *mut TestMarkingVisitor,
        *const rt::c_void,
        Option<unsafe fn(*mut Visitor, *const rt::c_void)>,
        usize,
    ) -> bool,
    pub IsConcurrent: unsafe fn(*const TestMarkingVisitor) -> bool,
    pub Visit: unsafe fn(*mut TestMarkingVisitor, *const rt::c_void, TraceDescriptor),
    pub VisitWeak: unsafe fn(
        *mut TestMarkingVisitor,
        *const rt::c_void,
        TraceDescriptor,
        Option<unsafe fn(*const LivenessBroker, *const rt::c_void)>,
        *const rt::c_void,
    ),
    pub VisitEphemeron: unsafe fn(*mut TestMarkingVisitor, *const rt::c_void, *const rt::c_void, TraceDescriptor),
    pub VisitWeakContainer: unsafe fn(
        *mut TestMarkingVisitor,
        *const rt::c_void,
        TraceDescriptor,
        TraceDescriptor,
        Option<unsafe fn(*const LivenessBroker, *const rt::c_void)>,
        *const rt::c_void,
    ),
    pub HandleMovableReference: unsafe fn(*mut TestMarkingVisitor, *mut *const rt::c_void),
    pub VisitMultipleUncompressedMember: unsafe fn(
        *mut TestMarkingVisitor,
        *const rt::c_void,
        usize,
        Option<unsafe fn(*const rt::c_void) -> TraceDescriptor>,
    ),
    pub VisitMultipleCompressedMember: unsafe fn(
        *mut TestMarkingVisitor,
        *const rt::c_void,
        usize,
        Option<unsafe fn(*const rt::c_void) -> TraceDescriptor>,
    ),
}

impl rt::Destroy for TestMarkingVisitor {
    #[inline(always)]
    unsafe fn destroy(this: *mut TestMarkingVisitor) { TestMarkingVisitor::dtor(this) }
}

pub static TestMarkingVisitor_VTABLE: rt::Const<(rt::VTable<TestMarkingVisitor_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: TestMarkingVisitor_vtable {
            destroy: TestMarkingVisitor::dtor,
            delete: |p0| unsafe {
                TestMarkingVisitor::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            RegisterWeakCallback: |p0, p1, p2| unsafe {
                MarkingVisitorBase::RegisterWeakCallback(p0 as *mut MarkingVisitorBase, p1, p2)
            },
            DeferTraceToMutatorThreadIfConcurrent: |p0, p1, p2, p3| unsafe {
                Visitor::DeferTraceToMutatorThreadIfConcurrent(p0 as *mut Visitor, p1, p2, p3)
            },
            IsConcurrent: |p0| unsafe { Visitor::IsConcurrent(p0 as *const Visitor) },
            Visit: |p0, p1, p2| unsafe { MarkingVisitorBase::Visit(p0 as *mut MarkingVisitorBase, p1, p2) },
            VisitWeak: |p0, p1, p2, p3, p4| unsafe {
                MarkingVisitorBase::VisitWeak(p0 as *mut MarkingVisitorBase, p1, p2, p3, p4)
            },
            VisitEphemeron: |p0, p1, p2, p3| unsafe {
                MarkingVisitorBase::VisitEphemeron(p0 as *mut MarkingVisitorBase, p1, p2, p3)
            },
            VisitWeakContainer: |p0, p1, p2, p3, p4, p5| unsafe {
                MarkingVisitorBase::VisitWeakContainer(p0 as *mut MarkingVisitorBase, p1, p2, p3, p4, p5)
            },
            HandleMovableReference: |p0, p1| unsafe {
                MarkingVisitorBase::HandleMovableReference(p0 as *mut MarkingVisitorBase, p1)
            },
            VisitMultipleUncompressedMember: |p0, p1, p2, p3| unsafe {
                MarkingVisitorBase::VisitMultipleUncompressedMember(p0 as *mut MarkingVisitorBase, p1, p2, p3)
            },
            VisitMultipleCompressedMember: |p0, p1, p2, p3| unsafe {
                MarkingVisitorBase::VisitMultipleCompressedMember(p0 as *mut MarkingVisitorBase, p1, p2, p3)
            },
        },
    },));

impl TestMarkingVisitor {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, marker: *mut Marker) {
        MutatorMarkingVisitor::ctor(
            this as *mut MutatorMarkingVisitor,
            MarkerBase::heap(marker as *mut MarkerBase),
            MarkerBase::MutatorMarkingStateForTesting(marker as *mut MarkerBase),
        );
        *(this as *mut *const rt::Table) = &raw const TestMarkingVisitor_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        *(this as *mut *const rt::Table) = &raw const TestMarkingVisitor_VTABLE.0.0.slots as *const rt::Table;
        ((**((*this).base.base.marking_state_ as *const *const BasicMarkingState_vtable)).Publish)(
            (*this).base.base.marking_state_,
        );
        MutatorMarkingVisitor::dtor(this as *mut MutatorMarkingVisitor);
    }

    #[inline]
    pub unsafe fn marking_state(this: *mut Self) -> *mut BasicMarkingState { (*this).base.base.marking_state_ }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TestRootMarkingVisitor {
    pub base: RootMarkingVisitor,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TestRootMarkingVisitor_vtable {
    pub destroy: unsafe fn(*mut TestRootMarkingVisitor),
    pub delete: unsafe fn(*mut TestRootMarkingVisitor),
    pub VisitRoot: unsafe fn(*mut TestRootMarkingVisitor, *const rt::c_void, TraceDescriptor, usize),
    pub VisitWeakRoot: unsafe fn(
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
    unsafe fn destroy(this: *mut TestRootMarkingVisitor) { TestRootMarkingVisitor::dtor(this) }
}

pub static TestRootMarkingVisitor_VTABLE: rt::Const<(rt::VTable<TestRootMarkingVisitor_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: TestRootMarkingVisitor_vtable {
            destroy: TestRootMarkingVisitor::dtor,
            delete: |p0| unsafe {
                TestRootMarkingVisitor::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            VisitRoot: |p0, p1, p2, p3| unsafe {
                RootMarkingVisitor::VisitRoot(p0 as *mut RootMarkingVisitor, p1, p2, rt::same_bytes(p3))
            },
            VisitWeakRoot: |p0, p1, p2, p3, p4, p5| unsafe {
                RootMarkingVisitor::VisitWeakRoot(p0 as *mut RootMarkingVisitor, p1, p2, p3, p4, rt::same_bytes(p5))
            },
        },
    },));

impl TestRootMarkingVisitor {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, marker: *mut Marker) {
        RootMarkingVisitor::ctor(
            this as *mut RootMarkingVisitor,
            MarkerBase::MutatorMarkingStateForTesting(marker as *mut MarkerBase),
        );
        *(this as *mut *const rt::Table) = &raw const TestRootMarkingVisitor_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        *(this as *mut *const rt::Table) = &raw const TestRootMarkingVisitor_VTABLE.0.0.slots as *const rt::Table;
        MutatorMarkingState::Publish((*this).base.mutator_marking_state_);
        RootMarkingVisitor::dtor(this as *mut RootMarkingVisitor);
    }

    #[inline]
    pub unsafe fn marking_state(this: *mut Self) -> *mut MutatorMarkingState { (*this).base.mutator_marking_state_ }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MarkingVisitorTest_MarkedBytesAreInitiallyZero_Test {
    pub base: MarkingVisitorTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MarkingVisitorTest_MarkedBytesAreInitiallyZero_Test_vtable {
    pub destroy: unsafe fn(*mut MarkingVisitorTest_MarkedBytesAreInitiallyZero_Test),
    pub delete: unsafe fn(*mut MarkingVisitorTest_MarkedBytesAreInitiallyZero_Test),
    pub SetUp: unsafe fn(*mut MarkingVisitorTest_MarkedBytesAreInitiallyZero_Test),
    pub TearDown: unsafe fn(*mut MarkingVisitorTest_MarkedBytesAreInitiallyZero_Test),
    pub TestBody: unsafe fn(*mut MarkingVisitorTest_MarkedBytesAreInitiallyZero_Test),
    pub Setup:
        unsafe fn(*mut MarkingVisitorTest_MarkedBytesAreInitiallyZero_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static MarkingVisitorTest_MarkedBytesAreInitiallyZero_Test_VTABLE: rt::Const<(
    rt::VTable<MarkingVisitorTest_MarkedBytesAreInitiallyZero_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: MarkingVisitorTest_MarkedBytesAreInitiallyZero_Test_vtable {
        destroy: MarkingVisitorTest_MarkedBytesAreInitiallyZero_Test::dtor,
        delete: |p0| unsafe {
            MarkingVisitorTest_MarkedBytesAreInitiallyZero_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: MarkingVisitorTest_MarkedBytesAreInitiallyZero_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl MarkingVisitorTest_MarkedBytesAreInitiallyZero_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        MarkingVisitorTest::ctor(this as *mut MarkingVisitorTest);
        *(this as *mut *const rt::Table) =
            &raw const MarkingVisitorTest_MarkedBytesAreInitiallyZero_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_u32_usize(
                &raw mut gtest_ar,
                c"0u".as_ptr(),
                c"GetMarker()->MutatorMarkingStateForTesting().marked_bytes()".as_ptr(),
                &0,
                &BasicMarkingState::marked_bytes(MarkerBase::MutatorMarkingStateForTesting(
                    MarkingVisitorTest::GetMarker(this as *mut MarkingVisitorTest) as *mut MarkerBase,
                ) as *const BasicMarkingState),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_1, Message);
                    rt::temp!(t_3, AssertHelper);
                    Message::ctor(t_1.p());
                    let a_2 = t_1.live() as *const Message;
                    AssertHelper::ctor(
                        t_3.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/heap/cppgc/marking-visitor-unittest.cc".as_ptr(),
                        72,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
            }
        }
    }
}

pub static MarkingVisitorTest_MarkedBytesAreInitiallyZero_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_MarkingVisitorTest_MarkedBytesAreInitiallyZero_Test_test_info_() {
    *MarkingVisitorTest_MarkedBytesAreInitiallyZero_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_bc27);
        string::ctor_0(t_1.p(), c"MarkingVisitorTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"MarkedBytesAreInitiallyZero".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/heap/cppgc/marking-visitor-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    71,
                );
                t_2.live()
            },
            GetTypeId_MarkingVisitorTest(),
            SuiteApiResolver_MarkingVisitorTest::GetSetUpCaseOrSuite(
                c"../../test/unittests/heap/cppgc/marking-visitor-unittest.cc".as_ptr(),
                71,
            ),
            SuiteApiResolver_MarkingVisitorTest::GetTearDownCaseOrSuite(
                c"../../test/unittests/heap/cppgc/marking-visitor-unittest.cc".as_ptr(),
                71,
            ),
            unique_ptr_bc27::release({
                *t_4.p() = make_unique_051f();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl MarkingVisitorTest_MarkedBytesAreInitiallyZero_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { MarkingVisitorTest::dtor(this as *mut MarkingVisitorTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MarkingVisitorTest_MarkMember_Test {
    pub base: MarkingVisitorTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MarkingVisitorTest_MarkMember_Test_vtable {
    pub destroy: unsafe fn(*mut MarkingVisitorTest_MarkMember_Test),
    pub delete: unsafe fn(*mut MarkingVisitorTest_MarkMember_Test),
    pub SetUp: unsafe fn(*mut MarkingVisitorTest_MarkMember_Test),
    pub TearDown: unsafe fn(*mut MarkingVisitorTest_MarkMember_Test),
    pub TestBody: unsafe fn(*mut MarkingVisitorTest_MarkMember_Test),
    pub Setup: unsafe fn(*mut MarkingVisitorTest_MarkMember_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static MarkingVisitorTest_MarkMember_Test_VTABLE: rt::Const<(
    rt::VTable<MarkingVisitorTest_MarkMember_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: MarkingVisitorTest_MarkMember_Test_vtable {
        destroy: MarkingVisitorTest_MarkMember_Test::dtor,
        delete: |p0| unsafe {
            MarkingVisitorTest_MarkMember_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: MarkingVisitorTest_MarkMember_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl MarkingVisitorTest_MarkMember_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        MarkingVisitorTest::ctor(this as *mut MarkingVisitorTest);
        *(this as *mut *const rt::Table) =
            &raw const MarkingVisitorTest_MarkMember_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let mut object = rt::room!(BasicMember_GCed_96c5);
        BasicMember_GCed_96c5::ctor(
            &raw mut object,
            cppgc_MakeGarbageCollected_GCed_AllocationHandle_ref_336_794d0(TestWithHeap::GetAllocationHandle(
                &raw const (*this).base.base,
            )),
        );
        let header: *mut HeapObjectHeader = HeapObjectHeader::internal_FromObject_void_ptr_e86a1(
            BasicMember_GCed_96c5::to_GCed_ptr(&raw const object) as *mut rt::c_void,
        );
        let mut visitor = rt::room!(TestMarkingVisitor);
        TestMarkingVisitor::ctor(&raw mut visitor, MarkingVisitorTest::GetMarker(this as *mut MarkingVisitorTest));
        let _visitor = rt::guard(&raw mut visitor);
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(HeapObjectHeader::IsMarked_0(header)),
                expected_result: false,
            };
            let _gtest_are_ = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_1, Message);
                    rt::temp!(t_4, string);
                    rt::temp!(t_3, AssertHelper);
                    Message::ctor(t_1.p());
                    let a_2 = t_1.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_3.p(),
                        TestPartResult::kNonFatalFailure,
                        string_view {
                            __data_: c"../../test/unittests/heap/cppgc/marking-visitor-unittest.cc".as_ptr(),
                            __size_: 59,
                        },
                        83,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_4.p(),
                                &raw const gtest_are_.assertion_result,
                                c"header.IsMarked()".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_4.live()
                        }),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
            }
        }
        Visitor::Trace_GCed_BasicMember_GCed_96c5_ref(&raw mut visitor.base.base.base.base, &raw const object);
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(HeapObjectHeader::IsMarked_0(header)),
                expected_result: true,
            };
            let _gtest_are__2 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_5, Message);
                    rt::temp!(t_8, string);
                    rt::temp!(t_7, AssertHelper);
                    Message::ctor(t_5.p());
                    let a_6 = t_5.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_7.p(),
                        TestPartResult::kNonFatalFailure,
                        string_view {
                            __data_: c"../../test/unittests/heap/cppgc/marking-visitor-unittest.cc".as_ptr(),
                            __size_: 59,
                        },
                        87,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_8.p(),
                                &raw const gtest_are_.assertion_result,
                                c"header.IsMarked()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_8.live()
                        }),
                    );
                    AssertHelper::op_assign(t_7.live(), a_6);
                }
            }
        }
    }
}

pub static MarkingVisitorTest_MarkMember_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_MarkingVisitorTest_MarkMember_Test_test_info_() {
    *MarkingVisitorTest_MarkMember_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_0ab6);
        string::ctor_0(t_1.p(), c"MarkingVisitorTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"MarkMember".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/heap/cppgc/marking-visitor-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    77,
                );
                t_2.live()
            },
            GetTypeId_MarkingVisitorTest(),
            SuiteApiResolver_MarkingVisitorTest::GetSetUpCaseOrSuite(
                c"../../test/unittests/heap/cppgc/marking-visitor-unittest.cc".as_ptr(),
                77,
            ),
            SuiteApiResolver_MarkingVisitorTest::GetTearDownCaseOrSuite(
                c"../../test/unittests/heap/cppgc/marking-visitor-unittest.cc".as_ptr(),
                77,
            ),
            unique_ptr_0ab6::release({
                *t_4.p() = make_unique_09e7();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl MarkingVisitorTest_MarkMember_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { MarkingVisitorTest::dtor(this as *mut MarkingVisitorTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MarkingVisitorTest_MarkMemberMixin_Test {
    pub base: MarkingVisitorTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MarkingVisitorTest_MarkMemberMixin_Test_vtable {
    pub destroy: unsafe fn(*mut MarkingVisitorTest_MarkMemberMixin_Test),
    pub delete: unsafe fn(*mut MarkingVisitorTest_MarkMemberMixin_Test),
    pub SetUp: unsafe fn(*mut MarkingVisitorTest_MarkMemberMixin_Test),
    pub TearDown: unsafe fn(*mut MarkingVisitorTest_MarkMemberMixin_Test),
    pub TestBody: unsafe fn(*mut MarkingVisitorTest_MarkMemberMixin_Test),
    pub Setup: unsafe fn(*mut MarkingVisitorTest_MarkMemberMixin_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static MarkingVisitorTest_MarkMemberMixin_Test_VTABLE: rt::Const<(
    rt::VTable<MarkingVisitorTest_MarkMemberMixin_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: MarkingVisitorTest_MarkMemberMixin_Test_vtable {
        destroy: MarkingVisitorTest_MarkMemberMixin_Test::dtor,
        delete: |p0| unsafe {
            MarkingVisitorTest_MarkMemberMixin_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: MarkingVisitorTest_MarkMemberMixin_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl MarkingVisitorTest_MarkMemberMixin_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        MarkingVisitorTest::ctor(this as *mut MarkingVisitorTest);
        *(this as *mut *const rt::Table) =
            &raw const MarkingVisitorTest_MarkMemberMixin_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let object = cppgc_MakeGarbageCollected_GCedWithMixin_AllocationHandle_ref_336_f9891(
            TestWithHeap::GetAllocationHandle(&raw const (*this).base.base),
        );
        let mut mixin = rt::room!(BasicMember_Mixin_5322);
        BasicMember_Mixin_5322::ctor(&raw mut mixin, object as *mut Mixin);
        let header: *mut HeapObjectHeader =
            HeapObjectHeader::internal_FromObject_void_ptr_e86a1(object as *mut rt::c_void);
        let mut visitor = rt::room!(TestMarkingVisitor);
        TestMarkingVisitor::ctor(&raw mut visitor, MarkingVisitorTest::GetMarker(this as *mut MarkingVisitorTest));
        let _visitor = rt::guard(&raw mut visitor);
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(HeapObjectHeader::IsMarked_0(header)),
                expected_result: false,
            };
            let _gtest_are_ = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_1, Message);
                    rt::temp!(t_4, string);
                    rt::temp!(t_3, AssertHelper);
                    Message::ctor(t_1.p());
                    let a_2 = t_1.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_3.p(),
                        TestPartResult::kNonFatalFailure,
                        string_view {
                            __data_: c"../../test/unittests/heap/cppgc/marking-visitor-unittest.cc".as_ptr(),
                            __size_: 59,
                        },
                        98,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_4.p(),
                                &raw const gtest_are_.assertion_result,
                                c"header.IsMarked()".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_4.live()
                        }),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
            }
        }
        Visitor::Trace_Mixin_BasicMember_Mixin_5322_ref(&raw mut visitor.base.base.base.base, &raw const mixin);
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(HeapObjectHeader::IsMarked_0(header)),
                expected_result: true,
            };
            let _gtest_are__2 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_5, Message);
                    rt::temp!(t_8, string);
                    rt::temp!(t_7, AssertHelper);
                    Message::ctor(t_5.p());
                    let a_6 = t_5.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_7.p(),
                        TestPartResult::kNonFatalFailure,
                        string_view {
                            __data_: c"../../test/unittests/heap/cppgc/marking-visitor-unittest.cc".as_ptr(),
                            __size_: 59,
                        },
                        102,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_8.p(),
                                &raw const gtest_are_.assertion_result,
                                c"header.IsMarked()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_8.live()
                        }),
                    );
                    AssertHelper::op_assign(t_7.live(), a_6);
                }
            }
        }
    }
}

pub static MarkingVisitorTest_MarkMemberMixin_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_MarkingVisitorTest_MarkMemberMixin_Test_test_info_() {
    *MarkingVisitorTest_MarkMemberMixin_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_e5bc);
        string::ctor_0(t_1.p(), c"MarkingVisitorTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"MarkMemberMixin".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/heap/cppgc/marking-visitor-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    90,
                );
                t_2.live()
            },
            GetTypeId_MarkingVisitorTest(),
            SuiteApiResolver_MarkingVisitorTest::GetSetUpCaseOrSuite(
                c"../../test/unittests/heap/cppgc/marking-visitor-unittest.cc".as_ptr(),
                90,
            ),
            SuiteApiResolver_MarkingVisitorTest::GetTearDownCaseOrSuite(
                c"../../test/unittests/heap/cppgc/marking-visitor-unittest.cc".as_ptr(),
                90,
            ),
            unique_ptr_e5bc::release({
                *t_4.p() = make_unique_1c13();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl MarkingVisitorTest_MarkMemberMixin_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { MarkingVisitorTest::dtor(this as *mut MarkingVisitorTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MarkingVisitorTest_MarkPersistent_Test {
    pub base: MarkingVisitorTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MarkingVisitorTest_MarkPersistent_Test_vtable {
    pub destroy: unsafe fn(*mut MarkingVisitorTest_MarkPersistent_Test),
    pub delete: unsafe fn(*mut MarkingVisitorTest_MarkPersistent_Test),
    pub SetUp: unsafe fn(*mut MarkingVisitorTest_MarkPersistent_Test),
    pub TearDown: unsafe fn(*mut MarkingVisitorTest_MarkPersistent_Test),
    pub TestBody: unsafe fn(*mut MarkingVisitorTest_MarkPersistent_Test),
    pub Setup: unsafe fn(*mut MarkingVisitorTest_MarkPersistent_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static MarkingVisitorTest_MarkPersistent_Test_VTABLE: rt::Const<(
    rt::VTable<MarkingVisitorTest_MarkPersistent_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: MarkingVisitorTest_MarkPersistent_Test_vtable {
        destroy: MarkingVisitorTest_MarkPersistent_Test::dtor,
        delete: |p0| unsafe {
            MarkingVisitorTest_MarkPersistent_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: MarkingVisitorTest_MarkPersistent_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl MarkingVisitorTest_MarkPersistent_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        MarkingVisitorTest::ctor(this as *mut MarkingVisitorTest);
        *(this as *mut *const rt::Table) =
            &raw const MarkingVisitorTest_MarkPersistent_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let mut object = rt::room!(internal_BasicPersistent_GCed_StrongPersistentPolicy_67feb);
        internal_BasicPersistent_GCed_StrongPersistentPolicy_67feb::ctor(
            &raw mut object,
            cppgc_MakeGarbageCollected_GCed_AllocationHandle_ref_336_794d0(TestWithHeap::GetAllocationHandle(
                &raw const (*this).base.base,
            )),
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_f091c.p() }),
        );
        let _object = rt::guard(&raw mut object);
        let header: *mut HeapObjectHeader = HeapObjectHeader::internal_FromObject_void_ptr_e86a1(
            internal_BasicPersistent_GCed_StrongPersistentPolicy_67feb::to_GCed_ptr(&raw const object)
                as *mut rt::c_void,
        );
        let mut visitor = rt::room!(TestRootMarkingVisitor);
        TestRootMarkingVisitor::ctor(&raw mut visitor, MarkingVisitorTest::GetMarker(this as *mut MarkingVisitorTest));
        let _visitor = rt::guard(&raw mut visitor);
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(HeapObjectHeader::IsMarked_0(header)),
                expected_result: false,
            };
            let _gtest_are_ = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_1, Message);
                    rt::temp!(t_4, string);
                    rt::temp!(t_3, AssertHelper);
                    Message::ctor(t_1.p());
                    let a_2 = t_1.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_3.p(),
                        TestPartResult::kNonFatalFailure,
                        string_view {
                            __data_: c"../../test/unittests/heap/cppgc/marking-visitor-unittest.cc".as_ptr(),
                            __size_: 59,
                        },
                        111,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_4.p(),
                                &raw const gtest_are_.assertion_result,
                                c"header.IsMarked()".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_4.live()
                        }),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
            }
        }
        RootVisitor::Trace_3206(&raw mut visitor.base.base.base, &raw const object);
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(HeapObjectHeader::IsMarked_0(header)),
                expected_result: true,
            };
            let _gtest_are__2 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_5, Message);
                    rt::temp!(t_8, string);
                    rt::temp!(t_7, AssertHelper);
                    Message::ctor(t_5.p());
                    let a_6 = t_5.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_7.p(),
                        TestPartResult::kNonFatalFailure,
                        string_view {
                            __data_: c"../../test/unittests/heap/cppgc/marking-visitor-unittest.cc".as_ptr(),
                            __size_: 59,
                        },
                        115,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_8.p(),
                                &raw const gtest_are_.assertion_result,
                                c"header.IsMarked()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_8.live()
                        }),
                    );
                    AssertHelper::op_assign(t_7.live(), a_6);
                }
            }
        }
    }
}

pub static MarkingVisitorTest_MarkPersistent_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_MarkingVisitorTest_MarkPersistent_Test_test_info_() {
    *MarkingVisitorTest_MarkPersistent_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_b341);
        string::ctor_0(t_1.p(), c"MarkingVisitorTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"MarkPersistent".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/heap/cppgc/marking-visitor-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    105,
                );
                t_2.live()
            },
            GetTypeId_MarkingVisitorTest(),
            SuiteApiResolver_MarkingVisitorTest::GetSetUpCaseOrSuite(
                c"../../test/unittests/heap/cppgc/marking-visitor-unittest.cc".as_ptr(),
                105,
            ),
            SuiteApiResolver_MarkingVisitorTest::GetTearDownCaseOrSuite(
                c"../../test/unittests/heap/cppgc/marking-visitor-unittest.cc".as_ptr(),
                105,
            ),
            unique_ptr_b341::release({
                *t_4.p() = make_unique_3cb1();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl MarkingVisitorTest_MarkPersistent_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { MarkingVisitorTest::dtor(this as *mut MarkingVisitorTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MarkingVisitorTest_MarkPersistentMixin_Test {
    pub base: MarkingVisitorTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MarkingVisitorTest_MarkPersistentMixin_Test_vtable {
    pub destroy: unsafe fn(*mut MarkingVisitorTest_MarkPersistentMixin_Test),
    pub delete: unsafe fn(*mut MarkingVisitorTest_MarkPersistentMixin_Test),
    pub SetUp: unsafe fn(*mut MarkingVisitorTest_MarkPersistentMixin_Test),
    pub TearDown: unsafe fn(*mut MarkingVisitorTest_MarkPersistentMixin_Test),
    pub TestBody: unsafe fn(*mut MarkingVisitorTest_MarkPersistentMixin_Test),
    pub Setup: unsafe fn(*mut MarkingVisitorTest_MarkPersistentMixin_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static MarkingVisitorTest_MarkPersistentMixin_Test_VTABLE: rt::Const<(
    rt::VTable<MarkingVisitorTest_MarkPersistentMixin_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: MarkingVisitorTest_MarkPersistentMixin_Test_vtable {
        destroy: MarkingVisitorTest_MarkPersistentMixin_Test::dtor,
        delete: |p0| unsafe {
            MarkingVisitorTest_MarkPersistentMixin_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: MarkingVisitorTest_MarkPersistentMixin_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl MarkingVisitorTest_MarkPersistentMixin_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        MarkingVisitorTest::ctor(this as *mut MarkingVisitorTest);
        *(this as *mut *const rt::Table) =
            &raw const MarkingVisitorTest_MarkPersistentMixin_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let object = cppgc_MakeGarbageCollected_GCedWithMixin_AllocationHandle_ref_336_f9891(
            TestWithHeap::GetAllocationHandle(&raw const (*this).base.base),
        );
        let mut mixin = rt::room!(BasicPersistent_Mixin_StrongPersistentPolicy);
        BasicPersistent_Mixin_StrongPersistentPolicy::ctor(
            &raw mut mixin,
            object as *mut Mixin,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_846a4.p() }),
        );
        let _mixin = rt::guard(&raw mut mixin);
        let header: *mut HeapObjectHeader =
            HeapObjectHeader::internal_FromObject_void_ptr_e86a1(object as *mut rt::c_void);
        let mut visitor = rt::room!(TestRootMarkingVisitor);
        TestRootMarkingVisitor::ctor(&raw mut visitor, MarkingVisitorTest::GetMarker(this as *mut MarkingVisitorTest));
        let _visitor = rt::guard(&raw mut visitor);
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(HeapObjectHeader::IsMarked_0(header)),
                expected_result: false,
            };
            let _gtest_are_ = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_1, Message);
                    rt::temp!(t_4, string);
                    rt::temp!(t_3, AssertHelper);
                    Message::ctor(t_1.p());
                    let a_2 = t_1.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_3.p(),
                        TestPartResult::kNonFatalFailure,
                        string_view {
                            __data_: c"../../test/unittests/heap/cppgc/marking-visitor-unittest.cc".as_ptr(),
                            __size_: 59,
                        },
                        126,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_4.p(),
                                &raw const gtest_are_.assertion_result,
                                c"header.IsMarked()".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_4.live()
                        }),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
            }
        }
        RootVisitor::Trace_e9ae(&raw mut visitor.base.base.base, &raw const mixin);
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(HeapObjectHeader::IsMarked_0(header)),
                expected_result: true,
            };
            let _gtest_are__2 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_5, Message);
                    rt::temp!(t_8, string);
                    rt::temp!(t_7, AssertHelper);
                    Message::ctor(t_5.p());
                    let a_6 = t_5.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_7.p(),
                        TestPartResult::kNonFatalFailure,
                        string_view {
                            __data_: c"../../test/unittests/heap/cppgc/marking-visitor-unittest.cc".as_ptr(),
                            __size_: 59,
                        },
                        130,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_8.p(),
                                &raw const gtest_are_.assertion_result,
                                c"header.IsMarked()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_8.live()
                        }),
                    );
                    AssertHelper::op_assign(t_7.live(), a_6);
                }
            }
        }
    }
}

pub static MarkingVisitorTest_MarkPersistentMixin_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_MarkingVisitorTest_MarkPersistentMixin_Test_test_info_() {
    *MarkingVisitorTest_MarkPersistentMixin_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_8f3b);
        string::ctor_0(t_1.p(), c"MarkingVisitorTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"MarkPersistentMixin".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/heap/cppgc/marking-visitor-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    118,
                );
                t_2.live()
            },
            GetTypeId_MarkingVisitorTest(),
            SuiteApiResolver_MarkingVisitorTest::GetSetUpCaseOrSuite(
                c"../../test/unittests/heap/cppgc/marking-visitor-unittest.cc".as_ptr(),
                118,
            ),
            SuiteApiResolver_MarkingVisitorTest::GetTearDownCaseOrSuite(
                c"../../test/unittests/heap/cppgc/marking-visitor-unittest.cc".as_ptr(),
                118,
            ),
            unique_ptr_8f3b::release({
                *t_4.p() = make_unique_1e98();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl MarkingVisitorTest_MarkPersistentMixin_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { MarkingVisitorTest::dtor(this as *mut MarkingVisitorTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MarkingVisitorTest_DontMarkWeakMember_Test {
    pub base: MarkingVisitorTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MarkingVisitorTest_DontMarkWeakMember_Test_vtable {
    pub destroy: unsafe fn(*mut MarkingVisitorTest_DontMarkWeakMember_Test),
    pub delete: unsafe fn(*mut MarkingVisitorTest_DontMarkWeakMember_Test),
    pub SetUp: unsafe fn(*mut MarkingVisitorTest_DontMarkWeakMember_Test),
    pub TearDown: unsafe fn(*mut MarkingVisitorTest_DontMarkWeakMember_Test),
    pub TestBody: unsafe fn(*mut MarkingVisitorTest_DontMarkWeakMember_Test),
    pub Setup: unsafe fn(*mut MarkingVisitorTest_DontMarkWeakMember_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static MarkingVisitorTest_DontMarkWeakMember_Test_VTABLE: rt::Const<(
    rt::VTable<MarkingVisitorTest_DontMarkWeakMember_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: MarkingVisitorTest_DontMarkWeakMember_Test_vtable {
        destroy: MarkingVisitorTest_DontMarkWeakMember_Test::dtor,
        delete: |p0| unsafe {
            MarkingVisitorTest_DontMarkWeakMember_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: MarkingVisitorTest_DontMarkWeakMember_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl MarkingVisitorTest_DontMarkWeakMember_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        MarkingVisitorTest::ctor(this as *mut MarkingVisitorTest);
        *(this as *mut *const rt::Table) =
            &raw const MarkingVisitorTest_DontMarkWeakMember_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let mut object = rt::room!(BasicMember_GCed_5bc5);
        BasicMember_GCed_5bc5::ctor(
            &raw mut object,
            cppgc_MakeGarbageCollected_GCed_AllocationHandle_ref_336_794d0(TestWithHeap::GetAllocationHandle(
                &raw const (*this).base.base,
            )),
        );
        let header: *mut HeapObjectHeader = HeapObjectHeader::internal_FromObject_void_ptr_e86a1(
            BasicMember_GCed_5bc5::to_GCed_ptr(&raw const object) as *mut rt::c_void,
        );
        let mut visitor = rt::room!(TestMarkingVisitor);
        TestMarkingVisitor::ctor(&raw mut visitor, MarkingVisitorTest::GetMarker(this as *mut MarkingVisitorTest));
        let _visitor = rt::guard(&raw mut visitor);
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(HeapObjectHeader::IsMarked_0(header)),
                expected_result: false,
            };
            let _gtest_are_ = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_1, Message);
                    rt::temp!(t_4, string);
                    rt::temp!(t_3, AssertHelper);
                    Message::ctor(t_1.p());
                    let a_2 = t_1.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_3.p(),
                        TestPartResult::kNonFatalFailure,
                        string_view {
                            __data_: c"../../test/unittests/heap/cppgc/marking-visitor-unittest.cc".as_ptr(),
                            __size_: 59,
                        },
                        141,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_4.p(),
                                &raw const gtest_are_.assertion_result,
                                c"header.IsMarked()".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_4.live()
                        }),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
            }
        }
        Visitor::Trace_GCed_BasicMember_GCed_5bc5_ref(&raw mut visitor.base.base.base.base, &raw const object);
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(HeapObjectHeader::IsMarked_0(header)),
                expected_result: false,
            };
            let _gtest_are__2 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_5, Message);
                    rt::temp!(t_8, string);
                    rt::temp!(t_7, AssertHelper);
                    Message::ctor(t_5.p());
                    let a_6 = t_5.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_7.p(),
                        TestPartResult::kNonFatalFailure,
                        string_view {
                            __data_: c"../../test/unittests/heap/cppgc/marking-visitor-unittest.cc".as_ptr(),
                            __size_: 59,
                        },
                        145,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_8.p(),
                                &raw const gtest_are_.assertion_result,
                                c"header.IsMarked()".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_8.live()
                        }),
                    );
                    AssertHelper::op_assign(t_7.live(), a_6);
                }
            }
        }
    }
}

pub static MarkingVisitorTest_DontMarkWeakMember_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_MarkingVisitorTest_DontMarkWeakMember_Test_test_info_() {
    *MarkingVisitorTest_DontMarkWeakMember_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_b14b);
        string::ctor_0(t_1.p(), c"MarkingVisitorTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"DontMarkWeakMember".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/heap/cppgc/marking-visitor-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    135,
                );
                t_2.live()
            },
            GetTypeId_MarkingVisitorTest(),
            SuiteApiResolver_MarkingVisitorTest::GetSetUpCaseOrSuite(
                c"../../test/unittests/heap/cppgc/marking-visitor-unittest.cc".as_ptr(),
                135,
            ),
            SuiteApiResolver_MarkingVisitorTest::GetTearDownCaseOrSuite(
                c"../../test/unittests/heap/cppgc/marking-visitor-unittest.cc".as_ptr(),
                135,
            ),
            unique_ptr_b14b::release({
                *t_4.p() = make_unique_8800();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl MarkingVisitorTest_DontMarkWeakMember_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { MarkingVisitorTest::dtor(this as *mut MarkingVisitorTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MarkingVisitorTest_DontMarkWeakMemberMixin_Test {
    pub base: MarkingVisitorTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MarkingVisitorTest_DontMarkWeakMemberMixin_Test_vtable {
    pub destroy: unsafe fn(*mut MarkingVisitorTest_DontMarkWeakMemberMixin_Test),
    pub delete: unsafe fn(*mut MarkingVisitorTest_DontMarkWeakMemberMixin_Test),
    pub SetUp: unsafe fn(*mut MarkingVisitorTest_DontMarkWeakMemberMixin_Test),
    pub TearDown: unsafe fn(*mut MarkingVisitorTest_DontMarkWeakMemberMixin_Test),
    pub TestBody: unsafe fn(*mut MarkingVisitorTest_DontMarkWeakMemberMixin_Test),
    pub Setup:
        unsafe fn(*mut MarkingVisitorTest_DontMarkWeakMemberMixin_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static MarkingVisitorTest_DontMarkWeakMemberMixin_Test_VTABLE: rt::Const<(
    rt::VTable<MarkingVisitorTest_DontMarkWeakMemberMixin_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: MarkingVisitorTest_DontMarkWeakMemberMixin_Test_vtable {
        destroy: MarkingVisitorTest_DontMarkWeakMemberMixin_Test::dtor,
        delete: |p0| unsafe {
            MarkingVisitorTest_DontMarkWeakMemberMixin_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: MarkingVisitorTest_DontMarkWeakMemberMixin_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl MarkingVisitorTest_DontMarkWeakMemberMixin_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        MarkingVisitorTest::ctor(this as *mut MarkingVisitorTest);
        *(this as *mut *const rt::Table) =
            &raw const MarkingVisitorTest_DontMarkWeakMemberMixin_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let object = cppgc_MakeGarbageCollected_GCedWithMixin_AllocationHandle_ref_336_f9891(
            TestWithHeap::GetAllocationHandle(&raw const (*this).base.base),
        );
        let mut mixin = rt::room!(BasicMember_Mixin_4200);
        BasicMember_Mixin_4200::ctor(&raw mut mixin, object as *mut Mixin);
        let header: *mut HeapObjectHeader =
            HeapObjectHeader::internal_FromObject_void_ptr_e86a1(object as *mut rt::c_void);
        let mut visitor = rt::room!(TestMarkingVisitor);
        TestMarkingVisitor::ctor(&raw mut visitor, MarkingVisitorTest::GetMarker(this as *mut MarkingVisitorTest));
        let _visitor = rt::guard(&raw mut visitor);
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(HeapObjectHeader::IsMarked_0(header)),
                expected_result: false,
            };
            let _gtest_are_ = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_1, Message);
                    rt::temp!(t_4, string);
                    rt::temp!(t_3, AssertHelper);
                    Message::ctor(t_1.p());
                    let a_2 = t_1.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_3.p(),
                        TestPartResult::kNonFatalFailure,
                        string_view {
                            __data_: c"../../test/unittests/heap/cppgc/marking-visitor-unittest.cc".as_ptr(),
                            __size_: 59,
                        },
                        156,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_4.p(),
                                &raw const gtest_are_.assertion_result,
                                c"header.IsMarked()".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_4.live()
                        }),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
            }
        }
        Visitor::Trace_Mixin_BasicMember_Mixin_4200_ref(&raw mut visitor.base.base.base.base, &raw const mixin);
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(HeapObjectHeader::IsMarked_0(header)),
                expected_result: false,
            };
            let _gtest_are__2 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_5, Message);
                    rt::temp!(t_8, string);
                    rt::temp!(t_7, AssertHelper);
                    Message::ctor(t_5.p());
                    let a_6 = t_5.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_7.p(),
                        TestPartResult::kNonFatalFailure,
                        string_view {
                            __data_: c"../../test/unittests/heap/cppgc/marking-visitor-unittest.cc".as_ptr(),
                            __size_: 59,
                        },
                        160,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_8.p(),
                                &raw const gtest_are_.assertion_result,
                                c"header.IsMarked()".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_8.live()
                        }),
                    );
                    AssertHelper::op_assign(t_7.live(), a_6);
                }
            }
        }
    }
}

pub static MarkingVisitorTest_DontMarkWeakMemberMixin_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_MarkingVisitorTest_DontMarkWeakMemberMixin_Test_test_info_() {
    *MarkingVisitorTest_DontMarkWeakMemberMixin_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_c3af);
        string::ctor_0(t_1.p(), c"MarkingVisitorTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"DontMarkWeakMemberMixin".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/heap/cppgc/marking-visitor-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    148,
                );
                t_2.live()
            },
            GetTypeId_MarkingVisitorTest(),
            SuiteApiResolver_MarkingVisitorTest::GetSetUpCaseOrSuite(
                c"../../test/unittests/heap/cppgc/marking-visitor-unittest.cc".as_ptr(),
                148,
            ),
            SuiteApiResolver_MarkingVisitorTest::GetTearDownCaseOrSuite(
                c"../../test/unittests/heap/cppgc/marking-visitor-unittest.cc".as_ptr(),
                148,
            ),
            unique_ptr_c3af::release({
                *t_4.p() = make_unique_690d();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl MarkingVisitorTest_DontMarkWeakMemberMixin_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { MarkingVisitorTest::dtor(this as *mut MarkingVisitorTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MarkingVisitorTest_DontMarkWeakPersistent_Test {
    pub base: MarkingVisitorTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MarkingVisitorTest_DontMarkWeakPersistent_Test_vtable {
    pub destroy: unsafe fn(*mut MarkingVisitorTest_DontMarkWeakPersistent_Test),
    pub delete: unsafe fn(*mut MarkingVisitorTest_DontMarkWeakPersistent_Test),
    pub SetUp: unsafe fn(*mut MarkingVisitorTest_DontMarkWeakPersistent_Test),
    pub TearDown: unsafe fn(*mut MarkingVisitorTest_DontMarkWeakPersistent_Test),
    pub TestBody: unsafe fn(*mut MarkingVisitorTest_DontMarkWeakPersistent_Test),
    pub Setup:
        unsafe fn(*mut MarkingVisitorTest_DontMarkWeakPersistent_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static MarkingVisitorTest_DontMarkWeakPersistent_Test_VTABLE: rt::Const<(
    rt::VTable<MarkingVisitorTest_DontMarkWeakPersistent_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: MarkingVisitorTest_DontMarkWeakPersistent_Test_vtable {
        destroy: MarkingVisitorTest_DontMarkWeakPersistent_Test::dtor,
        delete: |p0| unsafe {
            MarkingVisitorTest_DontMarkWeakPersistent_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: MarkingVisitorTest_DontMarkWeakPersistent_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl MarkingVisitorTest_DontMarkWeakPersistent_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        MarkingVisitorTest::ctor(this as *mut MarkingVisitorTest);
        *(this as *mut *const rt::Table) =
            &raw const MarkingVisitorTest_DontMarkWeakPersistent_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let mut object = rt::room!(internal_BasicPersistent_GCed_WeakPersistentPolicy_f4bba);
        internal_BasicPersistent_GCed_WeakPersistentPolicy_f4bba::ctor(
            &raw mut object,
            cppgc_MakeGarbageCollected_GCed_AllocationHandle_ref_336_794d0(TestWithHeap::GetAllocationHandle(
                &raw const (*this).base.base,
            )),
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_018a3.p() }),
        );
        let _object = rt::guard(&raw mut object);
        let header: *mut HeapObjectHeader = HeapObjectHeader::internal_FromObject_void_ptr_e86a1(
            internal_BasicPersistent_GCed_WeakPersistentPolicy_f4bba::to_GCed_ptr(&raw const object) as *mut rt::c_void,
        );
        let mut visitor = rt::room!(TestRootMarkingVisitor);
        TestRootMarkingVisitor::ctor(&raw mut visitor, MarkingVisitorTest::GetMarker(this as *mut MarkingVisitorTest));
        let _visitor = rt::guard(&raw mut visitor);
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(HeapObjectHeader::IsMarked_0(header)),
                expected_result: false,
            };
            let _gtest_are_ = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_1, Message);
                    rt::temp!(t_4, string);
                    rt::temp!(t_3, AssertHelper);
                    Message::ctor(t_1.p());
                    let a_2 = t_1.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_3.p(),
                        TestPartResult::kNonFatalFailure,
                        string_view {
                            __data_: c"../../test/unittests/heap/cppgc/marking-visitor-unittest.cc".as_ptr(),
                            __size_: 59,
                        },
                        170,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_4.p(),
                                &raw const gtest_are_.assertion_result,
                                c"header.IsMarked()".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_4.live()
                        }),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
            }
        }
        RootVisitor::Trace_2267(&raw mut visitor.base.base.base, &raw const object);
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(HeapObjectHeader::IsMarked_0(header)),
                expected_result: false,
            };
            let _gtest_are__2 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_5, Message);
                    rt::temp!(t_8, string);
                    rt::temp!(t_7, AssertHelper);
                    Message::ctor(t_5.p());
                    let a_6 = t_5.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_7.p(),
                        TestPartResult::kNonFatalFailure,
                        string_view {
                            __data_: c"../../test/unittests/heap/cppgc/marking-visitor-unittest.cc".as_ptr(),
                            __size_: 59,
                        },
                        174,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_8.p(),
                                &raw const gtest_are_.assertion_result,
                                c"header.IsMarked()".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_8.live()
                        }),
                    );
                    AssertHelper::op_assign(t_7.live(), a_6);
                }
            }
        }
    }
}

pub static MarkingVisitorTest_DontMarkWeakPersistent_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_MarkingVisitorTest_DontMarkWeakPersistent_Test_test_info_() {
    *MarkingVisitorTest_DontMarkWeakPersistent_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, __Cr_unique_ptr_f0ef_6f0ef);
        string::ctor_0(t_1.p(), c"MarkingVisitorTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"DontMarkWeakPersistent".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/heap/cppgc/marking-visitor-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    163,
                );
                t_2.live()
            },
            GetTypeId_MarkingVisitorTest(),
            SuiteApiResolver_MarkingVisitorTest::GetSetUpCaseOrSuite(
                c"../../test/unittests/heap/cppgc/marking-visitor-unittest.cc".as_ptr(),
                163,
            ),
            SuiteApiResolver_MarkingVisitorTest::GetTearDownCaseOrSuite(
                c"../../test/unittests/heap/cppgc/marking-visitor-unittest.cc".as_ptr(),
                163,
            ),
            __Cr_unique_ptr_f0ef_6f0ef::release({
                *t_4.p() = make_unique_555a();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl MarkingVisitorTest_DontMarkWeakPersistent_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { MarkingVisitorTest::dtor(this as *mut MarkingVisitorTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MarkingVisitorTest_DontMarkWeakPersistentMixin_Test {
    pub base: MarkingVisitorTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MarkingVisitorTest_DontMarkWeakPersistentMixin_Test_vtable {
    pub destroy: unsafe fn(*mut MarkingVisitorTest_DontMarkWeakPersistentMixin_Test),
    pub delete: unsafe fn(*mut MarkingVisitorTest_DontMarkWeakPersistentMixin_Test),
    pub SetUp: unsafe fn(*mut MarkingVisitorTest_DontMarkWeakPersistentMixin_Test),
    pub TearDown: unsafe fn(*mut MarkingVisitorTest_DontMarkWeakPersistentMixin_Test),
    pub TestBody: unsafe fn(*mut MarkingVisitorTest_DontMarkWeakPersistentMixin_Test),
    pub Setup:
        unsafe fn(*mut MarkingVisitorTest_DontMarkWeakPersistentMixin_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static MarkingVisitorTest_DontMarkWeakPersistentMixin_Test_VTABLE: rt::Const<(
    rt::VTable<MarkingVisitorTest_DontMarkWeakPersistentMixin_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: MarkingVisitorTest_DontMarkWeakPersistentMixin_Test_vtable {
        destroy: MarkingVisitorTest_DontMarkWeakPersistentMixin_Test::dtor,
        delete: |p0| unsafe {
            MarkingVisitorTest_DontMarkWeakPersistentMixin_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: MarkingVisitorTest_DontMarkWeakPersistentMixin_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl MarkingVisitorTest_DontMarkWeakPersistentMixin_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        MarkingVisitorTest::ctor(this as *mut MarkingVisitorTest);
        *(this as *mut *const rt::Table) =
            &raw const MarkingVisitorTest_DontMarkWeakPersistentMixin_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let object = cppgc_MakeGarbageCollected_GCedWithMixin_AllocationHandle_ref_336_f9891(
            TestWithHeap::GetAllocationHandle(&raw const (*this).base.base),
        );
        let mut mixin = rt::room!(BasicPersistent_Mixin_WeakPersistentPolicy);
        BasicPersistent_Mixin_WeakPersistentPolicy::ctor(
            &raw mut mixin,
            object as *mut Mixin,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_bb7ca.p() }),
        );
        let _mixin = rt::guard(&raw mut mixin);
        let header: *mut HeapObjectHeader =
            HeapObjectHeader::internal_FromObject_void_ptr_e86a1(object as *mut rt::c_void);
        let mut visitor = rt::room!(TestRootMarkingVisitor);
        TestRootMarkingVisitor::ctor(&raw mut visitor, MarkingVisitorTest::GetMarker(this as *mut MarkingVisitorTest));
        let _visitor = rt::guard(&raw mut visitor);
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(HeapObjectHeader::IsMarked_0(header)),
                expected_result: false,
            };
            let _gtest_are_ = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_1, Message);
                    rt::temp!(t_4, string);
                    rt::temp!(t_3, AssertHelper);
                    Message::ctor(t_1.p());
                    let a_2 = t_1.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_3.p(),
                        TestPartResult::kNonFatalFailure,
                        string_view {
                            __data_: c"../../test/unittests/heap/cppgc/marking-visitor-unittest.cc".as_ptr(),
                            __size_: 59,
                        },
                        185,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_4.p(),
                                &raw const gtest_are_.assertion_result,
                                c"header.IsMarked()".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_4.live()
                        }),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
            }
        }
        RootVisitor::Trace_80fb(&raw mut visitor.base.base.base, &raw const mixin);
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(HeapObjectHeader::IsMarked_0(header)),
                expected_result: false,
            };
            let _gtest_are__2 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_5, Message);
                    rt::temp!(t_8, string);
                    rt::temp!(t_7, AssertHelper);
                    Message::ctor(t_5.p());
                    let a_6 = t_5.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_7.p(),
                        TestPartResult::kNonFatalFailure,
                        string_view {
                            __data_: c"../../test/unittests/heap/cppgc/marking-visitor-unittest.cc".as_ptr(),
                            __size_: 59,
                        },
                        189,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_8.p(),
                                &raw const gtest_are_.assertion_result,
                                c"header.IsMarked()".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_8.live()
                        }),
                    );
                    AssertHelper::op_assign(t_7.live(), a_6);
                }
            }
        }
    }
}

pub static MarkingVisitorTest_DontMarkWeakPersistentMixin_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_MarkingVisitorTest_DontMarkWeakPersistentMixin_Test_test_info_() {
    *MarkingVisitorTest_DontMarkWeakPersistentMixin_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_66ea);
        string::ctor_0(t_1.p(), c"MarkingVisitorTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"DontMarkWeakPersistentMixin".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/heap/cppgc/marking-visitor-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    177,
                );
                t_2.live()
            },
            GetTypeId_MarkingVisitorTest(),
            SuiteApiResolver_MarkingVisitorTest::GetSetUpCaseOrSuite(
                c"../../test/unittests/heap/cppgc/marking-visitor-unittest.cc".as_ptr(),
                177,
            ),
            SuiteApiResolver_MarkingVisitorTest::GetTearDownCaseOrSuite(
                c"../../test/unittests/heap/cppgc/marking-visitor-unittest.cc".as_ptr(),
                177,
            ),
            unique_ptr_66ea::release({
                *t_4.p() = __Cr_make_unique_c0d4_712_bc0d4();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl MarkingVisitorTest_DontMarkWeakPersistentMixin_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { MarkingVisitorTest::dtor(this as *mut MarkingVisitorTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GCedWithInConstructionCallback {
    pub _empty: u8,
}

impl GCedWithInConstructionCallback {
    #[inline]
    pub unsafe fn local_ctor_Lambda_Lambda_200_d28af(
        this: *mut Self,
        callback: MarkingVisitorTest_MarkMemberInConstruction_Test_TestBody_Lambda,
    ) {
        MarkingVisitorTest_MarkMemberInConstruction_Test_TestBody_Lambda::call(&raw const callback, this);
    }

    #[inline]
    pub unsafe fn local_ctor_Lambda_Lambda_200_2164a(
        this: *mut Self,
        callback: MarkingVisitorTest_DontMarkWeakMemberInConstruction_Test_TestBody_Lambda,
    ) {
        MarkingVisitorTest_DontMarkWeakMemberInConstruction_Test_TestBody_Lambda::call(&raw const callback, this);
    }

    #[inline]
    pub unsafe fn local_ctor_Lambda_Lambda_200_bdce8(
        this: *mut Self,
        callback: MarkingVisitorTest_MarkPersistentInConstruction_Test_TestBody_Lambda,
    ) {
        MarkingVisitorTest_MarkPersistentInConstruction_Test_TestBody_Lambda::call(&raw const callback, this);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MixinWithInConstructionCallback_vtable {
    pub Trace: unsafe fn(*const MixinWithInConstructionCallback, *mut Visitor),
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MixinWithInConstructionCallback {
    pub base: GarbageCollectedMixin,
}

pub static MixinWithInConstructionCallback_VTABLE: rt::Const<(rt::VTable<MixinWithInConstructionCallback_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: MixinWithInConstructionCallback_vtable {
            Trace: |p0, p1| unsafe { GarbageCollectedMixin::Trace(p0 as *const GarbageCollectedMixin, p1) },
        },
    },));

impl MixinWithInConstructionCallback {
    #[inline]
    pub unsafe fn local_ctor_Lambda_Lambda_209_c8b39(
        this: *mut Self,
        callback: MarkingVisitorTest_MarkMemberMixinInConstruction_Test_TestBody_Lambda,
    ) {
        *(this as *mut GarbageCollectedMixin) = GarbageCollectedMixin::new();
        (*this).base.vptr = &raw const MixinWithInConstructionCallback_VTABLE.0.0.slots as *const rt::Table;
        MarkingVisitorTest_MarkMemberMixinInConstruction_Test_TestBody_Lambda::call(&raw const callback, this);
    }

    #[inline]
    pub unsafe fn local_ctor_Lambda_Lambda_209_ea61d(
        this: *mut Self,
        callback: MarkingVisitorTest_DontMarkWeakMemberMixinInConstruction_Test_TestBody_Lambda,
    ) {
        *(this as *mut GarbageCollectedMixin) = GarbageCollectedMixin::new();
        (*this).base.vptr = &raw const MixinWithInConstructionCallback_VTABLE.0.0.slots as *const rt::Table;
        MarkingVisitorTest_DontMarkWeakMemberMixinInConstruction_Test_TestBody_Lambda::call(&raw const callback, this);
    }

    #[inline]
    pub unsafe fn local_ctor_Lambda_Lambda_209_e61a5(
        this: *mut Self,
        callback: MarkingVisitorTest_MarkPersistentMixinInConstruction_Test_TestBody_Lambda,
    ) {
        *(this as *mut GarbageCollectedMixin) = GarbageCollectedMixin::new();
        (*this).base.vptr = &raw const MixinWithInConstructionCallback_VTABLE.0.0.slots as *const rt::Table;
        MarkingVisitorTest_MarkPersistentMixinInConstruction_Test_TestBody_Lambda::call(&raw const callback, this);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GCedWithMixinWithInConstructionCallback_vtable {
    pub Trace: unsafe fn(*const GCedWithMixinWithInConstructionCallback, *mut Visitor),
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GCedWithMixinWithInConstructionCallback {
    pub base: MixinWithInConstructionCallback,
}

pub static GCedWithMixinWithInConstructionCallback_VTABLE: rt::Const<(
    rt::VTable<GCedWithMixinWithInConstructionCallback_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: GCedWithMixinWithInConstructionCallback_vtable { Trace: GCedWithMixinWithInConstructionCallback::Trace },
},));

impl GCedWithMixinWithInConstructionCallback {
    #[inline]
    pub unsafe fn local_ctor_Lambda_Lambda_218_cf279(
        this: *mut Self,
        callback: MarkingVisitorTest_MarkMemberMixinInConstruction_Test_TestBody_Lambda,
    ) {
        MixinWithInConstructionCallback::local_ctor_Lambda_Lambda_209_c8b39(
            this as *mut MixinWithInConstructionCallback,
            callback,
        );
        (*this).base.base.vptr =
            &raw const GCedWithMixinWithInConstructionCallback_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn local_ctor_Lambda_Lambda_218_1bba9(
        this: *mut Self,
        callback: MarkingVisitorTest_DontMarkWeakMemberMixinInConstruction_Test_TestBody_Lambda,
    ) {
        MixinWithInConstructionCallback::local_ctor_Lambda_Lambda_209_ea61d(
            this as *mut MixinWithInConstructionCallback,
            callback,
        );
        (*this).base.base.vptr =
            &raw const GCedWithMixinWithInConstructionCallback_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn local_ctor_Lambda_Lambda_218_64729(
        this: *mut Self,
        callback: MarkingVisitorTest_MarkPersistentMixinInConstruction_Test_TestBody_Lambda,
    ) {
        MixinWithInConstructionCallback::local_ctor_Lambda_Lambda_209_e61a5(
            this as *mut MixinWithInConstructionCallback,
            callback,
        );
        (*this).base.base.vptr =
            &raw const GCedWithMixinWithInConstructionCallback_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn Trace(this: *const Self, p1: *mut Visitor) {}
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MarkingVisitorTest_MarkMemberInConstruction_Test {
    pub base: MarkingVisitorTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MarkingVisitorTest_MarkMemberInConstruction_Test_vtable {
    pub destroy: unsafe fn(*mut MarkingVisitorTest_MarkMemberInConstruction_Test),
    pub delete: unsafe fn(*mut MarkingVisitorTest_MarkMemberInConstruction_Test),
    pub SetUp: unsafe fn(*mut MarkingVisitorTest_MarkMemberInConstruction_Test),
    pub TearDown: unsafe fn(*mut MarkingVisitorTest_MarkMemberInConstruction_Test),
    pub TestBody: unsafe fn(*mut MarkingVisitorTest_MarkMemberInConstruction_Test),
    pub Setup:
        unsafe fn(*mut MarkingVisitorTest_MarkMemberInConstruction_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static MarkingVisitorTest_MarkMemberInConstruction_Test_VTABLE: rt::Const<(
    rt::VTable<MarkingVisitorTest_MarkMemberInConstruction_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: MarkingVisitorTest_MarkMemberInConstruction_Test_vtable {
        destroy: MarkingVisitorTest_MarkMemberInConstruction_Test::dtor,
        delete: |p0| unsafe {
            MarkingVisitorTest_MarkMemberInConstruction_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: MarkingVisitorTest_MarkMemberInConstruction_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl MarkingVisitorTest_MarkMemberInConstruction_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        MarkingVisitorTest::ctor(this as *mut MarkingVisitorTest);
        *(this as *mut *const rt::Table) =
            &raw const MarkingVisitorTest_MarkMemberInConstruction_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let mut visitor = rt::room!(TestMarkingVisitor);
        TestMarkingVisitor::ctor(&raw mut visitor, MarkingVisitorTest::GetMarker(this as *mut MarkingVisitorTest));
        let _visitor = rt::guard(&raw mut visitor);
        let gced = MakeGarbageCollected_d313(
            TestWithHeap::GetAllocationHandle(&raw const (*this).base.base),
            &mut MarkingVisitorTest_MarkMemberInConstruction_Test_TestBody_Lambda { visitor: &raw mut visitor },
        );
        let header: *mut HeapObjectHeader =
            HeapObjectHeader::internal_FromObject_void_ptr_e86a1(gced as *mut rt::c_void);
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(MarkingWorklists_ExternalMarkingWorklist::Contains_0(
                    MarkingStateBase::not_fully_constructed_worklist(
                        TestMarkingVisitor::marking_state(&raw mut visitor) as *mut MarkingStateBase,
                    ),
                    header,
                )),
                expected_result: true,
            };
            let _gtest_are_ = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_1, Message);
                    rt::temp!(t_4, string);
                    rt::temp!(t_3, AssertHelper);
                    Message::ctor(t_1.p());
                    let a_2 = t_1.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_3.p(),
                        TestPartResult::kNonFatalFailure,
                        string_view {
                            __data_: c"../../test/unittests/heap/cppgc/marking-visitor-unittest.cc".as_ptr(),
                            __size_: 59,
                        },
                        236,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_4.p(),
                                &raw const gtest_are_.assertion_result,
                                c"visitor.marking_state().not_fully_constructed_worklist().Contains( &header)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_4.live()
                        }),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(HeapObjectHeader::IsMarked_0(header)),
                expected_result: false,
            };
            let _gtest_are__2 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_5, Message);
                    rt::temp!(t_8, string);
                    rt::temp!(t_7, AssertHelper);
                    Message::ctor(t_5.p());
                    let a_6 = t_5.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_7.p(),
                        TestPartResult::kNonFatalFailure,
                        string_view {
                            __data_: c"../../test/unittests/heap/cppgc/marking-visitor-unittest.cc".as_ptr(),
                            __size_: 59,
                        },
                        237,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_8.p(),
                                &raw const gtest_are_.assertion_result,
                                c"header.IsMarked()".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_8.live()
                        }),
                    );
                    AssertHelper::op_assign(t_7.live(), a_6);
                }
            }
        }
    }
}

pub static MarkingVisitorTest_MarkMemberInConstruction_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_MarkingVisitorTest_MarkMemberInConstruction_Test_test_info_() {
    *MarkingVisitorTest_MarkMemberInConstruction_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_474a);
        string::ctor_0(t_1.p(), c"MarkingVisitorTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"MarkMemberInConstruction".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/heap/cppgc/marking-visitor-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    225,
                );
                t_2.live()
            },
            GetTypeId_MarkingVisitorTest(),
            SuiteApiResolver_MarkingVisitorTest::GetSetUpCaseOrSuite(
                c"../../test/unittests/heap/cppgc/marking-visitor-unittest.cc".as_ptr(),
                225,
            ),
            SuiteApiResolver_MarkingVisitorTest::GetTearDownCaseOrSuite(
                c"../../test/unittests/heap/cppgc/marking-visitor-unittest.cc".as_ptr(),
                225,
            ),
            unique_ptr_474a::release({
                *t_4.p() = make_unique_781f();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl MarkingVisitorTest_MarkMemberInConstruction_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { MarkingVisitorTest::dtor(this as *mut MarkingVisitorTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MarkingVisitorTest_MarkMemberInConstruction_Test_TestBody_Lambda {
    pub visitor: *mut TestMarkingVisitor,
}

impl MarkingVisitorTest_MarkMemberInConstruction_Test_TestBody_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, obj: *mut GCedWithInConstructionCallback) {
        let mut object = rt::room!(BasicMember_4353);
        BasicMember_4353::ctor(&raw mut object, obj);
        Visitor::Trace_GCedWithInConstructionCallback(
            &raw mut (*(*this).visitor).base.base.base.base,
            &raw const object,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MarkingVisitorTest_MarkMemberMixinInConstruction_Test {
    pub base: MarkingVisitorTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MarkingVisitorTest_MarkMemberMixinInConstruction_Test_vtable {
    pub destroy: unsafe fn(*mut MarkingVisitorTest_MarkMemberMixinInConstruction_Test),
    pub delete: unsafe fn(*mut MarkingVisitorTest_MarkMemberMixinInConstruction_Test),
    pub SetUp: unsafe fn(*mut MarkingVisitorTest_MarkMemberMixinInConstruction_Test),
    pub TearDown: unsafe fn(*mut MarkingVisitorTest_MarkMemberMixinInConstruction_Test),
    pub TestBody: unsafe fn(*mut MarkingVisitorTest_MarkMemberMixinInConstruction_Test),
    pub Setup: unsafe fn(
        *mut MarkingVisitorTest_MarkMemberMixinInConstruction_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static MarkingVisitorTest_MarkMemberMixinInConstruction_Test_VTABLE: rt::Const<(
    rt::VTable<MarkingVisitorTest_MarkMemberMixinInConstruction_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: MarkingVisitorTest_MarkMemberMixinInConstruction_Test_vtable {
        destroy: MarkingVisitorTest_MarkMemberMixinInConstruction_Test::dtor,
        delete: |p0| unsafe {
            MarkingVisitorTest_MarkMemberMixinInConstruction_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: MarkingVisitorTest_MarkMemberMixinInConstruction_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl MarkingVisitorTest_MarkMemberMixinInConstruction_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        MarkingVisitorTest::ctor(this as *mut MarkingVisitorTest);
        *(this as *mut *const rt::Table) =
            &raw const MarkingVisitorTest_MarkMemberMixinInConstruction_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let mut visitor = rt::room!(TestMarkingVisitor);
        TestMarkingVisitor::ctor(&raw mut visitor, MarkingVisitorTest::GetMarker(this as *mut MarkingVisitorTest));
        let _visitor = rt::guard(&raw mut visitor);
        let gced = MakeGarbageCollected_f1c1(
            TestWithHeap::GetAllocationHandle(&raw const (*this).base.base),
            &mut MarkingVisitorTest_MarkMemberMixinInConstruction_Test_TestBody_Lambda { visitor: &raw mut visitor },
        );
        let header: *mut HeapObjectHeader =
            HeapObjectHeader::internal_FromObject_void_ptr_e86a1(gced as *mut rt::c_void);
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(MarkingWorklists_ExternalMarkingWorklist::Contains_0(
                    MarkingStateBase::not_fully_constructed_worklist(
                        TestMarkingVisitor::marking_state(&raw mut visitor) as *mut MarkingStateBase,
                    ),
                    header,
                )),
                expected_result: true,
            };
            let _gtest_are_ = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_1, Message);
                    rt::temp!(t_4, string);
                    rt::temp!(t_3, AssertHelper);
                    Message::ctor(t_1.p());
                    let a_2 = t_1.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_3.p(),
                        TestPartResult::kNonFatalFailure,
                        string_view {
                            __data_: c"../../test/unittests/heap/cppgc/marking-visitor-unittest.cc".as_ptr(),
                            __size_: 59,
                        },
                        251,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_4.p(),
                                &raw const gtest_are_.assertion_result,
                                c"visitor.marking_state().not_fully_constructed_worklist().Contains( &header)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_4.live()
                        }),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(HeapObjectHeader::IsMarked_0(header)),
                expected_result: false,
            };
            let _gtest_are__2 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_5, Message);
                    rt::temp!(t_8, string);
                    rt::temp!(t_7, AssertHelper);
                    Message::ctor(t_5.p());
                    let a_6 = t_5.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_7.p(),
                        TestPartResult::kNonFatalFailure,
                        string_view {
                            __data_: c"../../test/unittests/heap/cppgc/marking-visitor-unittest.cc".as_ptr(),
                            __size_: 59,
                        },
                        252,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_8.p(),
                                &raw const gtest_are_.assertion_result,
                                c"header.IsMarked()".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_8.live()
                        }),
                    );
                    AssertHelper::op_assign(t_7.live(), a_6);
                }
            }
        }
    }
}

pub static MarkingVisitorTest_MarkMemberMixinInConstruction_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_MarkingVisitorTest_MarkMemberMixinInConstruction_Test_test_info_() {
    *MarkingVisitorTest_MarkMemberMixinInConstruction_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, __Cr_unique_ptr_20f1_920f1);
        string::ctor_0(t_1.p(), c"MarkingVisitorTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"MarkMemberMixinInConstruction".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/heap/cppgc/marking-visitor-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    240,
                );
                t_2.live()
            },
            GetTypeId_MarkingVisitorTest(),
            SuiteApiResolver_MarkingVisitorTest::GetSetUpCaseOrSuite(
                c"../../test/unittests/heap/cppgc/marking-visitor-unittest.cc".as_ptr(),
                240,
            ),
            SuiteApiResolver_MarkingVisitorTest::GetTearDownCaseOrSuite(
                c"../../test/unittests/heap/cppgc/marking-visitor-unittest.cc".as_ptr(),
                240,
            ),
            __Cr_unique_ptr_20f1_920f1::release({
                *t_4.p() = make_unique_973d();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl MarkingVisitorTest_MarkMemberMixinInConstruction_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { MarkingVisitorTest::dtor(this as *mut MarkingVisitorTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MarkingVisitorTest_MarkMemberMixinInConstruction_Test_TestBody_Lambda {
    pub visitor: *mut TestMarkingVisitor,
}

impl MarkingVisitorTest_MarkMemberMixinInConstruction_Test_TestBody_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, obj: *mut MixinWithInConstructionCallback) {
        let mut mixin = rt::room!(BasicMember_b783);
        BasicMember_b783::ctor(&raw mut mixin, obj);
        Visitor::Trace_MixinWithInConstructionCallback(
            &raw mut (*(*this).visitor).base.base.base.base,
            &raw const mixin,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MarkingVisitorTest_DontMarkWeakMemberInConstruction_Test {
    pub base: MarkingVisitorTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MarkingVisitorTest_DontMarkWeakMemberInConstruction_Test_vtable {
    pub destroy: unsafe fn(*mut MarkingVisitorTest_DontMarkWeakMemberInConstruction_Test),
    pub delete: unsafe fn(*mut MarkingVisitorTest_DontMarkWeakMemberInConstruction_Test),
    pub SetUp: unsafe fn(*mut MarkingVisitorTest_DontMarkWeakMemberInConstruction_Test),
    pub TearDown: unsafe fn(*mut MarkingVisitorTest_DontMarkWeakMemberInConstruction_Test),
    pub TestBody: unsafe fn(*mut MarkingVisitorTest_DontMarkWeakMemberInConstruction_Test),
    pub Setup: unsafe fn(
        *mut MarkingVisitorTest_DontMarkWeakMemberInConstruction_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static MarkingVisitorTest_DontMarkWeakMemberInConstruction_Test_VTABLE: rt::Const<(
    rt::VTable<MarkingVisitorTest_DontMarkWeakMemberInConstruction_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: MarkingVisitorTest_DontMarkWeakMemberInConstruction_Test_vtable {
        destroy: MarkingVisitorTest_DontMarkWeakMemberInConstruction_Test::dtor,
        delete: |p0| unsafe {
            MarkingVisitorTest_DontMarkWeakMemberInConstruction_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: MarkingVisitorTest_DontMarkWeakMemberInConstruction_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl MarkingVisitorTest_DontMarkWeakMemberInConstruction_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        MarkingVisitorTest::ctor(this as *mut MarkingVisitorTest);
        *(this as *mut *const rt::Table) =
            &raw const MarkingVisitorTest_DontMarkWeakMemberInConstruction_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let mut visitor = rt::room!(TestMarkingVisitor);
        TestMarkingVisitor::ctor(&raw mut visitor, MarkingVisitorTest::GetMarker(this as *mut MarkingVisitorTest));
        let _visitor = rt::guard(&raw mut visitor);
        let gced = MakeGarbageCollected_4aa4(
            TestWithHeap::GetAllocationHandle(&raw const (*this).base.base),
            &mut MarkingVisitorTest_DontMarkWeakMemberInConstruction_Test_TestBody_Lambda { visitor: &raw mut visitor },
        );
        let header: *mut HeapObjectHeader =
            HeapObjectHeader::internal_FromObject_void_ptr_e86a1(gced as *mut rt::c_void);
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(MarkingWorklists_ExternalMarkingWorklist::Contains_0(
                    MarkingStateBase::not_fully_constructed_worklist(
                        TestMarkingVisitor::marking_state(&raw mut visitor) as *mut MarkingStateBase,
                    ),
                    header,
                )),
                expected_result: false,
            };
            let _gtest_are_ = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_1, Message);
                    rt::temp!(t_4, string);
                    rt::temp!(t_3, AssertHelper);
                    Message::ctor(t_1.p());
                    let a_2 = t_1.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_3.p(),
                        TestPartResult::kNonFatalFailure,
                        string_view {
                            __data_: c"../../test/unittests/heap/cppgc/marking-visitor-unittest.cc".as_ptr(),
                            __size_: 59,
                        },
                        267,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_4.p(),
                                &raw const gtest_are_.assertion_result,
                                c"visitor.marking_state().not_fully_constructed_worklist().Contains( &header)".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_4.live()
                        }),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(HeapObjectHeader::IsMarked_0(header)),
                expected_result: false,
            };
            let _gtest_are__2 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_5, Message);
                    rt::temp!(t_8, string);
                    rt::temp!(t_7, AssertHelper);
                    Message::ctor(t_5.p());
                    let a_6 = t_5.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_7.p(),
                        TestPartResult::kNonFatalFailure,
                        string_view {
                            __data_: c"../../test/unittests/heap/cppgc/marking-visitor-unittest.cc".as_ptr(),
                            __size_: 59,
                        },
                        268,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_8.p(),
                                &raw const gtest_are_.assertion_result,
                                c"header.IsMarked()".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_8.live()
                        }),
                    );
                    AssertHelper::op_assign(t_7.live(), a_6);
                }
            }
        }
    }
}

pub static MarkingVisitorTest_DontMarkWeakMemberInConstruction_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_MarkingVisitorTest_DontMarkWeakMemberInConstruction_Test_test_info_() {
    *MarkingVisitorTest_DontMarkWeakMemberInConstruction_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_7c60);
        string::ctor_0(t_1.p(), c"MarkingVisitorTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"DontMarkWeakMemberInConstruction".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/heap/cppgc/marking-visitor-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    255,
                );
                t_2.live()
            },
            GetTypeId_MarkingVisitorTest(),
            SuiteApiResolver_MarkingVisitorTest::GetSetUpCaseOrSuite(
                c"../../test/unittests/heap/cppgc/marking-visitor-unittest.cc".as_ptr(),
                255,
            ),
            SuiteApiResolver_MarkingVisitorTest::GetTearDownCaseOrSuite(
                c"../../test/unittests/heap/cppgc/marking-visitor-unittest.cc".as_ptr(),
                255,
            ),
            unique_ptr_7c60::release({
                *t_4.p() = make_unique_5073();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl MarkingVisitorTest_DontMarkWeakMemberInConstruction_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { MarkingVisitorTest::dtor(this as *mut MarkingVisitorTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MarkingVisitorTest_DontMarkWeakMemberInConstruction_Test_TestBody_Lambda {
    pub visitor: *mut TestMarkingVisitor,
}

impl MarkingVisitorTest_DontMarkWeakMemberInConstruction_Test_TestBody_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, obj: *mut GCedWithInConstructionCallback) {
        let mut object = rt::room!(BasicMember_3dfe);
        BasicMember_3dfe::ctor(&raw mut object, obj);
        Visitor::Trace_GCedWithInConstructionCallback_BasicMember_3dfe_ref(
            &raw mut (*(*this).visitor).base.base.base.base,
            &raw const object,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MarkingVisitorTest_DontMarkWeakMemberMixinInConstruction_Test {
    pub base: MarkingVisitorTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MarkingVisitorTest_DontMarkWeakMemberMixinInConstruction_Test_vtable {
    pub destroy: unsafe fn(*mut MarkingVisitorTest_DontMarkWeakMemberMixinInConstruction_Test),
    pub delete: unsafe fn(*mut MarkingVisitorTest_DontMarkWeakMemberMixinInConstruction_Test),
    pub SetUp: unsafe fn(*mut MarkingVisitorTest_DontMarkWeakMemberMixinInConstruction_Test),
    pub TearDown: unsafe fn(*mut MarkingVisitorTest_DontMarkWeakMemberMixinInConstruction_Test),
    pub TestBody: unsafe fn(*mut MarkingVisitorTest_DontMarkWeakMemberMixinInConstruction_Test),
    pub Setup: unsafe fn(
        *mut MarkingVisitorTest_DontMarkWeakMemberMixinInConstruction_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static MarkingVisitorTest_DontMarkWeakMemberMixinInConstruction_Test_VTABLE: rt::Const<(
    rt::VTable<MarkingVisitorTest_DontMarkWeakMemberMixinInConstruction_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: MarkingVisitorTest_DontMarkWeakMemberMixinInConstruction_Test_vtable {
        destroy: MarkingVisitorTest_DontMarkWeakMemberMixinInConstruction_Test::dtor,
        delete: |p0| unsafe {
            MarkingVisitorTest_DontMarkWeakMemberMixinInConstruction_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: MarkingVisitorTest_DontMarkWeakMemberMixinInConstruction_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl MarkingVisitorTest_DontMarkWeakMemberMixinInConstruction_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        MarkingVisitorTest::ctor(this as *mut MarkingVisitorTest);
        *(this as *mut *const rt::Table) =
            &raw const MarkingVisitorTest_DontMarkWeakMemberMixinInConstruction_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let mut visitor = rt::room!(TestMarkingVisitor);
        TestMarkingVisitor::ctor(&raw mut visitor, MarkingVisitorTest::GetMarker(this as *mut MarkingVisitorTest));
        let _visitor = rt::guard(&raw mut visitor);
        let gced = MakeGarbageCollected_9c63(
            TestWithHeap::GetAllocationHandle(&raw const (*this).base.base),
            &mut MarkingVisitorTest_DontMarkWeakMemberMixinInConstruction_Test_TestBody_Lambda {
                visitor: &raw mut visitor,
            },
        );
        let header: *mut HeapObjectHeader =
            HeapObjectHeader::internal_FromObject_void_ptr_e86a1(gced as *mut rt::c_void);
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(MarkingWorklists_ExternalMarkingWorklist::Contains_0(
                    MarkingStateBase::not_fully_constructed_worklist(
                        TestMarkingVisitor::marking_state(&raw mut visitor) as *mut MarkingStateBase,
                    ),
                    header,
                )),
                expected_result: false,
            };
            let _gtest_are_ = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_1, Message);
                    rt::temp!(t_4, string);
                    rt::temp!(t_3, AssertHelper);
                    Message::ctor(t_1.p());
                    let a_2 = t_1.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_3.p(),
                        TestPartResult::kNonFatalFailure,
                        string_view {
                            __data_: c"../../test/unittests/heap/cppgc/marking-visitor-unittest.cc".as_ptr(),
                            __size_: 59,
                        },
                        283,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_4.p(),
                                &raw const gtest_are_.assertion_result,
                                c"visitor.marking_state().not_fully_constructed_worklist().Contains( &header)".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_4.live()
                        }),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(HeapObjectHeader::IsMarked_0(header)),
                expected_result: false,
            };
            let _gtest_are__2 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_5, Message);
                    rt::temp!(t_8, string);
                    rt::temp!(t_7, AssertHelper);
                    Message::ctor(t_5.p());
                    let a_6 = t_5.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_7.p(),
                        TestPartResult::kNonFatalFailure,
                        string_view {
                            __data_: c"../../test/unittests/heap/cppgc/marking-visitor-unittest.cc".as_ptr(),
                            __size_: 59,
                        },
                        284,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_8.p(),
                                &raw const gtest_are_.assertion_result,
                                c"header.IsMarked()".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_8.live()
                        }),
                    );
                    AssertHelper::op_assign(t_7.live(), a_6);
                }
            }
        }
    }
}

pub static MarkingVisitorTest_DontMarkWeakMemberMixinInConstruction_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_MarkingVisitorTest_DontMarkWeakMemberMixinInConstruction_Test_test_info_() {
    *MarkingVisitorTest_DontMarkWeakMemberMixinInConstruction_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_06eb);
        string::ctor_0(t_1.p(), c"MarkingVisitorTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"DontMarkWeakMemberMixinInConstruction".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/heap/cppgc/marking-visitor-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    271,
                );
                t_2.live()
            },
            GetTypeId_MarkingVisitorTest(),
            SuiteApiResolver_MarkingVisitorTest::GetSetUpCaseOrSuite(
                c"../../test/unittests/heap/cppgc/marking-visitor-unittest.cc".as_ptr(),
                271,
            ),
            SuiteApiResolver_MarkingVisitorTest::GetTearDownCaseOrSuite(
                c"../../test/unittests/heap/cppgc/marking-visitor-unittest.cc".as_ptr(),
                271,
            ),
            unique_ptr_06eb::release({
                *t_4.p() = __Cr_make_unique_ac98_712_0ac98();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl MarkingVisitorTest_DontMarkWeakMemberMixinInConstruction_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { MarkingVisitorTest::dtor(this as *mut MarkingVisitorTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MarkingVisitorTest_DontMarkWeakMemberMixinInConstruction_Test_TestBody_Lambda {
    pub visitor: *mut TestMarkingVisitor,
}

impl MarkingVisitorTest_DontMarkWeakMemberMixinInConstruction_Test_TestBody_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, obj: *mut MixinWithInConstructionCallback) {
        let mut mixin = rt::room!(BasicMember_b5a8);
        BasicMember_b5a8::ctor(&raw mut mixin, obj);
        Visitor::Trace_MixinWithInConstructionCallback_BasicMember_b5a8_ref(
            &raw mut (*(*this).visitor).base.base.base.base,
            &raw const mixin,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MarkingVisitorTest_MarkPersistentInConstruction_Test {
    pub base: MarkingVisitorTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MarkingVisitorTest_MarkPersistentInConstruction_Test_vtable {
    pub destroy: unsafe fn(*mut MarkingVisitorTest_MarkPersistentInConstruction_Test),
    pub delete: unsafe fn(*mut MarkingVisitorTest_MarkPersistentInConstruction_Test),
    pub SetUp: unsafe fn(*mut MarkingVisitorTest_MarkPersistentInConstruction_Test),
    pub TearDown: unsafe fn(*mut MarkingVisitorTest_MarkPersistentInConstruction_Test),
    pub TestBody: unsafe fn(*mut MarkingVisitorTest_MarkPersistentInConstruction_Test),
    pub Setup:
        unsafe fn(*mut MarkingVisitorTest_MarkPersistentInConstruction_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static MarkingVisitorTest_MarkPersistentInConstruction_Test_VTABLE: rt::Const<(
    rt::VTable<MarkingVisitorTest_MarkPersistentInConstruction_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: MarkingVisitorTest_MarkPersistentInConstruction_Test_vtable {
        destroy: MarkingVisitorTest_MarkPersistentInConstruction_Test::dtor,
        delete: |p0| unsafe {
            MarkingVisitorTest_MarkPersistentInConstruction_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: MarkingVisitorTest_MarkPersistentInConstruction_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl MarkingVisitorTest_MarkPersistentInConstruction_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        MarkingVisitorTest::ctor(this as *mut MarkingVisitorTest);
        *(this as *mut *const rt::Table) =
            &raw const MarkingVisitorTest_MarkPersistentInConstruction_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let mut visitor = rt::room!(TestRootMarkingVisitor);
        TestRootMarkingVisitor::ctor(&raw mut visitor, MarkingVisitorTest::GetMarker(this as *mut MarkingVisitorTest));
        let _visitor = rt::guard(&raw mut visitor);
        let gced = MakeGarbageCollected_5415(
            TestWithHeap::GetAllocationHandle(&raw const (*this).base.base),
            &mut MarkingVisitorTest_MarkPersistentInConstruction_Test_TestBody_Lambda { visitor: &raw mut visitor },
        );
        let header: *mut HeapObjectHeader =
            HeapObjectHeader::internal_FromObject_void_ptr_e86a1(gced as *mut rt::c_void);
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(MarkingWorklists_ExternalMarkingWorklist::Contains_0(
                    MarkingStateBase::not_fully_constructed_worklist(TestRootMarkingVisitor::marking_state(
                        &raw mut visitor,
                    ) as *mut MarkingStateBase),
                    header,
                )),
                expected_result: true,
            };
            let _gtest_are_ = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_1, Message);
                    rt::temp!(t_4, string);
                    rt::temp!(t_3, AssertHelper);
                    Message::ctor(t_1.p());
                    let a_2 = t_1.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_3.p(),
                        TestPartResult::kNonFatalFailure,
                        string_view {
                            __data_: c"../../test/unittests/heap/cppgc/marking-visitor-unittest.cc".as_ptr(),
                            __size_: 59,
                        },
                        298,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_4.p(),
                                &raw const gtest_are_.assertion_result,
                                c"visitor.marking_state().not_fully_constructed_worklist().Contains( &header)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_4.live()
                        }),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(HeapObjectHeader::IsMarked_0(header)),
                expected_result: false,
            };
            let _gtest_are__2 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_5, Message);
                    rt::temp!(t_8, string);
                    rt::temp!(t_7, AssertHelper);
                    Message::ctor(t_5.p());
                    let a_6 = t_5.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_7.p(),
                        TestPartResult::kNonFatalFailure,
                        string_view {
                            __data_: c"../../test/unittests/heap/cppgc/marking-visitor-unittest.cc".as_ptr(),
                            __size_: 59,
                        },
                        299,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_8.p(),
                                &raw const gtest_are_.assertion_result,
                                c"header.IsMarked()".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_8.live()
                        }),
                    );
                    AssertHelper::op_assign(t_7.live(), a_6);
                }
            }
        }
    }
}

pub static MarkingVisitorTest_MarkPersistentInConstruction_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_MarkingVisitorTest_MarkPersistentInConstruction_Test_test_info_() {
    *MarkingVisitorTest_MarkPersistentInConstruction_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_f1a5);
        string::ctor_0(t_1.p(), c"MarkingVisitorTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"MarkPersistentInConstruction".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/heap/cppgc/marking-visitor-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    287,
                );
                t_2.live()
            },
            GetTypeId_MarkingVisitorTest(),
            SuiteApiResolver_MarkingVisitorTest::GetSetUpCaseOrSuite(
                c"../../test/unittests/heap/cppgc/marking-visitor-unittest.cc".as_ptr(),
                287,
            ),
            SuiteApiResolver_MarkingVisitorTest::GetTearDownCaseOrSuite(
                c"../../test/unittests/heap/cppgc/marking-visitor-unittest.cc".as_ptr(),
                287,
            ),
            unique_ptr_f1a5::release({
                *t_4.p() = make_unique_3561();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl MarkingVisitorTest_MarkPersistentInConstruction_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { MarkingVisitorTest::dtor(this as *mut MarkingVisitorTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MarkingVisitorTest_MarkPersistentInConstruction_Test_TestBody_Lambda {
    pub visitor: *mut TestRootMarkingVisitor,
}

impl MarkingVisitorTest_MarkPersistentInConstruction_Test_TestBody_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, obj: *mut GCedWithInConstructionCallback) {
        let mut object = rt::room!(BasicPersistent_fa03);
        BasicPersistent_fa03::ctor(
            &raw mut object,
            obj,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_9948d.p() }),
        );
        let _object = rt::guard(&raw mut object);
        RootVisitor::Trace_02bf(&raw mut (*(*this).visitor).base.base.base, &raw const object);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MarkingVisitorTest_MarkPersistentMixinInConstruction_Test {
    pub base: MarkingVisitorTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MarkingVisitorTest_MarkPersistentMixinInConstruction_Test_vtable {
    pub destroy: unsafe fn(*mut MarkingVisitorTest_MarkPersistentMixinInConstruction_Test),
    pub delete: unsafe fn(*mut MarkingVisitorTest_MarkPersistentMixinInConstruction_Test),
    pub SetUp: unsafe fn(*mut MarkingVisitorTest_MarkPersistentMixinInConstruction_Test),
    pub TearDown: unsafe fn(*mut MarkingVisitorTest_MarkPersistentMixinInConstruction_Test),
    pub TestBody: unsafe fn(*mut MarkingVisitorTest_MarkPersistentMixinInConstruction_Test),
    pub Setup: unsafe fn(
        *mut MarkingVisitorTest_MarkPersistentMixinInConstruction_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static MarkingVisitorTest_MarkPersistentMixinInConstruction_Test_VTABLE: rt::Const<(
    rt::VTable<MarkingVisitorTest_MarkPersistentMixinInConstruction_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: MarkingVisitorTest_MarkPersistentMixinInConstruction_Test_vtable {
        destroy: MarkingVisitorTest_MarkPersistentMixinInConstruction_Test::dtor,
        delete: |p0| unsafe {
            MarkingVisitorTest_MarkPersistentMixinInConstruction_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: MarkingVisitorTest_MarkPersistentMixinInConstruction_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl MarkingVisitorTest_MarkPersistentMixinInConstruction_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        MarkingVisitorTest::ctor(this as *mut MarkingVisitorTest);
        *(this as *mut *const rt::Table) =
            &raw const MarkingVisitorTest_MarkPersistentMixinInConstruction_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let mut visitor = rt::room!(TestRootMarkingVisitor);
        TestRootMarkingVisitor::ctor(&raw mut visitor, MarkingVisitorTest::GetMarker(this as *mut MarkingVisitorTest));
        let _visitor = rt::guard(&raw mut visitor);
        let gced = MakeGarbageCollected_90a8(
            TestWithHeap::GetAllocationHandle(&raw const (*this).base.base),
            &mut MarkingVisitorTest_MarkPersistentMixinInConstruction_Test_TestBody_Lambda {
                visitor: &raw mut visitor,
            },
        );
        let header: *mut HeapObjectHeader =
            HeapObjectHeader::internal_FromObject_void_ptr_e86a1(gced as *mut rt::c_void);
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(MarkingWorklists_ExternalMarkingWorklist::Contains_0(
                    MarkingStateBase::not_fully_constructed_worklist(TestRootMarkingVisitor::marking_state(
                        &raw mut visitor,
                    ) as *mut MarkingStateBase),
                    header,
                )),
                expected_result: true,
            };
            let _gtest_are_ = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_1, Message);
                    rt::temp!(t_4, string);
                    rt::temp!(t_3, AssertHelper);
                    Message::ctor(t_1.p());
                    let a_2 = t_1.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_3.p(),
                        TestPartResult::kNonFatalFailure,
                        string_view {
                            __data_: c"../../test/unittests/heap/cppgc/marking-visitor-unittest.cc".as_ptr(),
                            __size_: 59,
                        },
                        313,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_4.p(),
                                &raw const gtest_are_.assertion_result,
                                c"visitor.marking_state().not_fully_constructed_worklist().Contains( &header)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_4.live()
                        }),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(HeapObjectHeader::IsMarked_0(header)),
                expected_result: false,
            };
            let _gtest_are__2 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_5, Message);
                    rt::temp!(t_8, string);
                    rt::temp!(t_7, AssertHelper);
                    Message::ctor(t_5.p());
                    let a_6 = t_5.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_7.p(),
                        TestPartResult::kNonFatalFailure,
                        string_view {
                            __data_: c"../../test/unittests/heap/cppgc/marking-visitor-unittest.cc".as_ptr(),
                            __size_: 59,
                        },
                        314,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_8.p(),
                                &raw const gtest_are_.assertion_result,
                                c"header.IsMarked()".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_8.live()
                        }),
                    );
                    AssertHelper::op_assign(t_7.live(), a_6);
                }
            }
        }
    }
}

pub static MarkingVisitorTest_MarkPersistentMixinInConstruction_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_MarkingVisitorTest_MarkPersistentMixinInConstruction_Test_test_info_() {
    *MarkingVisitorTest_MarkPersistentMixinInConstruction_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_9431);
        string::ctor_0(t_1.p(), c"MarkingVisitorTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"MarkPersistentMixinInConstruction".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/heap/cppgc/marking-visitor-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    302,
                );
                t_2.live()
            },
            GetTypeId_MarkingVisitorTest(),
            SuiteApiResolver_MarkingVisitorTest::GetSetUpCaseOrSuite(
                c"../../test/unittests/heap/cppgc/marking-visitor-unittest.cc".as_ptr(),
                302,
            ),
            SuiteApiResolver_MarkingVisitorTest::GetTearDownCaseOrSuite(
                c"../../test/unittests/heap/cppgc/marking-visitor-unittest.cc".as_ptr(),
                302,
            ),
            unique_ptr_9431::release({
                *t_4.p() = make_unique_41ae();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl MarkingVisitorTest_MarkPersistentMixinInConstruction_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { MarkingVisitorTest::dtor(this as *mut MarkingVisitorTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MarkingVisitorTest_MarkPersistentMixinInConstruction_Test_TestBody_Lambda {
    pub visitor: *mut TestRootMarkingVisitor,
}

impl MarkingVisitorTest_MarkPersistentMixinInConstruction_Test_TestBody_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, obj: *mut MixinWithInConstructionCallback) {
        let mut mixin = rt::room!(BasicPersistent_a65b);
        BasicPersistent_a65b::ctor(
            &raw mut mixin,
            obj,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_0a73f.p() }),
        );
        let _mixin = rt::guard(&raw mut mixin);
        RootVisitor::Trace_84ff(&raw mut (*(*this).visitor).base.base.base, &raw const mixin);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MarkingVisitorTest_StrongTracingMarksWeakMember_Test {
    pub base: MarkingVisitorTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MarkingVisitorTest_StrongTracingMarksWeakMember_Test_vtable {
    pub destroy: unsafe fn(*mut MarkingVisitorTest_StrongTracingMarksWeakMember_Test),
    pub delete: unsafe fn(*mut MarkingVisitorTest_StrongTracingMarksWeakMember_Test),
    pub SetUp: unsafe fn(*mut MarkingVisitorTest_StrongTracingMarksWeakMember_Test),
    pub TearDown: unsafe fn(*mut MarkingVisitorTest_StrongTracingMarksWeakMember_Test),
    pub TestBody: unsafe fn(*mut MarkingVisitorTest_StrongTracingMarksWeakMember_Test),
    pub Setup:
        unsafe fn(*mut MarkingVisitorTest_StrongTracingMarksWeakMember_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static MarkingVisitorTest_StrongTracingMarksWeakMember_Test_VTABLE: rt::Const<(
    rt::VTable<MarkingVisitorTest_StrongTracingMarksWeakMember_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: MarkingVisitorTest_StrongTracingMarksWeakMember_Test_vtable {
        destroy: MarkingVisitorTest_StrongTracingMarksWeakMember_Test::dtor,
        delete: |p0| unsafe {
            MarkingVisitorTest_StrongTracingMarksWeakMember_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: MarkingVisitorTest_StrongTracingMarksWeakMember_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl MarkingVisitorTest_StrongTracingMarksWeakMember_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        MarkingVisitorTest::ctor(this as *mut MarkingVisitorTest);
        *(this as *mut *const rt::Table) =
            &raw const MarkingVisitorTest_StrongTracingMarksWeakMember_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let mut object = rt::room!(BasicMember_GCed_5bc5);
        BasicMember_GCed_5bc5::ctor(
            &raw mut object,
            cppgc_MakeGarbageCollected_GCed_AllocationHandle_ref_336_794d0(TestWithHeap::GetAllocationHandle(
                &raw const (*this).base.base,
            )),
        );
        let header: *mut HeapObjectHeader = HeapObjectHeader::internal_FromObject_void_ptr_e86a1(
            BasicMember_GCed_5bc5::to_GCed_ptr(&raw const object) as *mut rt::c_void,
        );
        let mut visitor = rt::room!(TestMarkingVisitor);
        TestMarkingVisitor::ctor(&raw mut visitor, MarkingVisitorTest::GetMarker(this as *mut MarkingVisitorTest));
        let _visitor = rt::guard(&raw mut visitor);
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(HeapObjectHeader::IsMarked_0(header)),
                expected_result: false,
            };
            let _gtest_are_ = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_1, Message);
                    rt::temp!(t_4, string);
                    rt::temp!(t_3, AssertHelper);
                    Message::ctor(t_1.p());
                    let a_2 = t_1.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_3.p(),
                        TestPartResult::kNonFatalFailure,
                        string_view {
                            __data_: c"../../test/unittests/heap/cppgc/marking-visitor-unittest.cc".as_ptr(),
                            __size_: 59,
                        },
                        323,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_4.p(),
                                &raw const gtest_are_.assertion_result,
                                c"header.IsMarked()".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_4.live()
                        }),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
            }
        }
        Visitor::TraceStrongly_GCed_BasicMember_GCed_5bc5_ref(&raw mut visitor.base.base.base.base, &raw const object);
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(HeapObjectHeader::IsMarked_0(header)),
                expected_result: true,
            };
            let _gtest_are__2 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_5, Message);
                    rt::temp!(t_8, string);
                    rt::temp!(t_7, AssertHelper);
                    Message::ctor(t_5.p());
                    let a_6 = t_5.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_7.p(),
                        TestPartResult::kNonFatalFailure,
                        string_view {
                            __data_: c"../../test/unittests/heap/cppgc/marking-visitor-unittest.cc".as_ptr(),
                            __size_: 59,
                        },
                        327,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_8.p(),
                                &raw const gtest_are_.assertion_result,
                                c"header.IsMarked()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_8.live()
                        }),
                    );
                    AssertHelper::op_assign(t_7.live(), a_6);
                }
            }
        }
    }
}

pub static MarkingVisitorTest_StrongTracingMarksWeakMember_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_MarkingVisitorTest_StrongTracingMarksWeakMember_Test_test_info_() {
    *MarkingVisitorTest_StrongTracingMarksWeakMember_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_5c18);
        string::ctor_0(t_1.p(), c"MarkingVisitorTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"StrongTracingMarksWeakMember".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/heap/cppgc/marking-visitor-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    317,
                );
                t_2.live()
            },
            GetTypeId_MarkingVisitorTest(),
            SuiteApiResolver_MarkingVisitorTest::GetSetUpCaseOrSuite(
                c"../../test/unittests/heap/cppgc/marking-visitor-unittest.cc".as_ptr(),
                317,
            ),
            SuiteApiResolver_MarkingVisitorTest::GetTearDownCaseOrSuite(
                c"../../test/unittests/heap/cppgc/marking-visitor-unittest.cc".as_ptr(),
                317,
            ),
            unique_ptr_5c18::release({
                *t_4.p() = make_unique_f780();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl MarkingVisitorTest_StrongTracingMarksWeakMember_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { MarkingVisitorTest::dtor(this as *mut MarkingVisitorTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GCedWithDestructor {
    pub is_child_: bool,
}

impl GCedWithDestructor {
    #[inline]
    pub unsafe fn new(is_child: bool) -> Self { Self { is_child_: is_child } }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        *GCedWithDestructor_g_finalized.p() = (*GCedWithDestructor_g_finalized.p()).wrapping_add(1);
    }
}

pub static GCedWithDestructor_g_finalized: rt::Global<usize> = rt::Global::new(0);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GCedWithInConstructionCallbackWithMember {
    pub base: GCedWithDestructor,
    pub member: BasicMember_GCed_96c5,
}

impl GCedWithInConstructionCallbackWithMember {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { GCedWithDestructor::dtor(this as *mut GCedWithDestructor); }

    #[inline]
    pub unsafe fn ctor_Lambda(
        this: *mut Self,
        callback: ConservativeTracerTest_TraceConservativelyInConstructionObject_Test_TestBody_Lambda,
    ) {
        *(this as *mut GCedWithDestructor) = GCedWithDestructor::new(true);
        (*this).member = BasicMember_GCed_96c5::new();
        ConservativeTracerTest_TraceConservativelyInConstructionObject_Test_TestBody_Lambda::call(
            &raw const callback,
            this,
        );
    }

    #[inline]
    pub unsafe fn TraceAfterDispatch(this: *const Self, v: *mut Visitor) {
        Visitor::Trace_GCed_BasicMember_GCed_96c5_ref(v, &raw const (*this).member);
    }
}

impl GCedWithDestructor {
    pub unsafe fn Trace(this: *const Self, v: *mut Visitor) {
        if (*this).is_child_ {
            GCedWithInConstructionCallbackWithMember::TraceAfterDispatch(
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

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConservativeTracerTest_vtable {
    pub destroy: unsafe fn(*mut ConservativeTracerTest),
    pub delete: unsafe fn(*mut ConservativeTracerTest),
    pub SetUp: unsafe fn(*mut ConservativeTracerTest),
    pub TearDown: unsafe fn(*mut ConservativeTracerTest),
    pub TestBody: unsafe fn(*mut ConservativeTracerTest),
    pub Setup: unsafe fn(*mut ConservativeTracerTest) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static ConservativeTracerTest_VTABLE: rt::Const<(rt::VTable<ConservativeTracerTest_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: ConservativeTracerTest_vtable {
            destroy: ConservativeTracerTest::dtor,
            delete: |p0| unsafe {
                ConservativeTracerTest::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
            TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
            TestBody: |p0| rt::pure_virtual(),
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        },
    },));

impl ConservativeTracerTest {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { TestWithHeap::dtor(this as *mut TestWithHeap); }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        TestWithHeap::ctor(this as *mut TestWithHeap);
        *(this as *mut *const rt::Table) = &raw const ConservativeTracerTest_VTABLE.0.0.slots as *const rt::Table;
        *GCedWithDestructor_g_finalized.p() = 0;
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConservativeTracerTest_TraceConservativelyInConstructionObject_Test {
    pub base: ConservativeTracerTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConservativeTracerTest_TraceConservativelyInConstructionObject_Test_vtable {
    pub destroy: unsafe fn(*mut ConservativeTracerTest_TraceConservativelyInConstructionObject_Test),
    pub delete: unsafe fn(*mut ConservativeTracerTest_TraceConservativelyInConstructionObject_Test),
    pub SetUp: unsafe fn(*mut ConservativeTracerTest_TraceConservativelyInConstructionObject_Test),
    pub TearDown: unsafe fn(*mut ConservativeTracerTest_TraceConservativelyInConstructionObject_Test),
    pub TestBody: unsafe fn(*mut ConservativeTracerTest_TraceConservativelyInConstructionObject_Test),
    pub Setup: unsafe fn(
        *mut ConservativeTracerTest_TraceConservativelyInConstructionObject_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static ConservativeTracerTest_TraceConservativelyInConstructionObject_Test_VTABLE: rt::Const<(
    rt::VTable<ConservativeTracerTest_TraceConservativelyInConstructionObject_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: ConservativeTracerTest_TraceConservativelyInConstructionObject_Test_vtable {
        destroy: ConservativeTracerTest_TraceConservativelyInConstructionObject_Test::dtor,
        delete: |p0| unsafe {
            ConservativeTracerTest_TraceConservativelyInConstructionObject_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: ConservativeTracerTest_TraceConservativelyInConstructionObject_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl ConservativeTracerTest_TraceConservativelyInConstructionObject_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        ConservativeTracerTest::ctor(this as *mut ConservativeTracerTest);
        *(this as *mut *const rt::Table) =
            &raw const ConservativeTracerTest_TraceConservativelyInConstructionObject_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let mut gced: *mut GCedWithInConstructionCallbackWithMember =
            std::ptr::null_mut::<GCedWithInConstructionCallbackWithMember>();
        rt::store_volatile(
            &raw mut gced,
            MakeGarbageCollected_654e(
                TestWithHeap::GetAllocationHandle(&raw const (*this).base.base),
                &mut ConservativeTracerTest_TraceConservativelyInConstructionObject_Test_TestBody_Lambda {
                    this_: this,
                },
            ),
        );
        {
            let unused_tmp_array_for_use_macro: [Use; 1] = [Use::new_632a(&raw mut gced)];
        }
        TestWithHeap::ConservativeGC(&raw mut (*this).base.base);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_u32_usize(
                &raw mut gtest_ar,
                c"0u".as_ptr(),
                c"GCedWithDestructor::g_finalized".as_ptr(),
                &0,
                GCedWithDestructor_g_finalized.p(),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_1, Message);
                    rt::temp!(t_3, AssertHelper);
                    Message::ctor(t_1.p());
                    let a_2 = t_1.live() as *const Message;
                    AssertHelper::ctor(
                        t_3.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/heap/cppgc/marking-visitor-unittest.cc".as_ptr(),
                        391,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_u16_u16(
                &raw mut gtest_ar,
                c"HeapObjectHeader::FromObject(gced).GetGCInfoIndex()".as_ptr(),
                c"GCInfoTrait<GCedWithInConstructionCallbackWithMember>::Index()".as_ptr(),
                &HeapObjectHeader::GetGCInfoIndex_0(HeapObjectHeader::internal_FromObject_void_ptr_e86a1(
                    rt::load_volatile::<*mut GCedWithInConstructionCallbackWithMember>(&raw mut gced)
                        as *mut rt::c_void,
                )),
                &GCInfoTrait_235a::Index(),
            );
            let _gtest_ar_2 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_4, Message);
                    rt::temp!(t_6, AssertHelper);
                    Message::ctor(t_4.p());
                    let a_5 = t_4.live() as *const Message;
                    AssertHelper::ctor(
                        t_6.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/heap/cppgc/marking-visitor-unittest.cc".as_ptr(),
                        395,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_6.live(), a_5);
                }
            }
        }
    }
}

pub static ConservativeTracerTest_TraceConservativelyInConstructionObject_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_ConservativeTracerTest_TraceConservativelyInConstructionObject_Test_test_info_() {
    *ConservativeTracerTest_TraceConservativelyInConstructionObject_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_96aa);
        string::ctor_0(t_1.p(), c"ConservativeTracerTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"TraceConservativelyInConstructionObject".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/heap/cppgc/marking-visitor-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    376,
                );
                t_2.live()
            },
            GetTypeId_ConservativeTracerTest(),
            SuiteApiResolver_ConservativeTracerTest::GetSetUpCaseOrSuite(
                c"../../test/unittests/heap/cppgc/marking-visitor-unittest.cc".as_ptr(),
                376,
            ),
            SuiteApiResolver_ConservativeTracerTest::GetTearDownCaseOrSuite(
                c"../../test/unittests/heap/cppgc/marking-visitor-unittest.cc".as_ptr(),
                376,
            ),
            unique_ptr_96aa::release({
                *t_4.p() = make_unique_9246();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl ConservativeTracerTest_TraceConservativelyInConstructionObject_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { ConservativeTracerTest::dtor(this as *mut ConservativeTracerTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConservativeTracerTest_TraceConservativelyInConstructionObject_Test_TestBody_Lambda {
    pub this_: *mut ConservativeTracerTest_TraceConservativelyInConstructionObject_Test,
}

impl ConservativeTracerTest_TraceConservativelyInConstructionObject_Test_TestBody_Lambda {
    #[inline(never)]
    pub unsafe fn call(this: *const Self, obj: *mut GCedWithInConstructionCallbackWithMember) {
        ConservativeTracerTest_TraceConservativelyInConstructionObject_Test_TestBody_Lambda_call_Lambda::call(
            &ConservativeTracerTest_TraceConservativelyInConstructionObject_Test_TestBody_Lambda_call_Lambda {
                _empty: 0,
            },
            obj,
            TestWithHeap::GetAllocationHandle(&raw const (*(*this).this_).base.base),
        );
        TestWithHeap::ConservativeGC(&raw mut (*(*this).this_).base.base);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConservativeTracerTest_TraceConservativelyInConstructionObject_Test_TestBody_Lambda_call_Lambda {
    pub _empty: u8,
}

impl ConservativeTracerTest_TraceConservativelyInConstructionObject_Test_TestBody_Lambda_call_Lambda {
    #[inline(never)]
    pub unsafe fn call(
        this: *const Self,
        obj: *mut GCedWithInConstructionCallbackWithMember,
        handle: *mut AllocationHandle,
    ) {
        BasicMember_GCed_96c5::op_assign(
            &raw mut (*obj).member,
            cppgc_MakeGarbageCollected_GCed_AllocationHandle_ref_336_794d0(handle),
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConservativeTracerTest_TraceConservativelyStack_Test {
    pub base: ConservativeTracerTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConservativeTracerTest_TraceConservativelyStack_Test_vtable {
    pub destroy: unsafe fn(*mut ConservativeTracerTest_TraceConservativelyStack_Test),
    pub delete: unsafe fn(*mut ConservativeTracerTest_TraceConservativelyStack_Test),
    pub SetUp: unsafe fn(*mut ConservativeTracerTest_TraceConservativelyStack_Test),
    pub TearDown: unsafe fn(*mut ConservativeTracerTest_TraceConservativelyStack_Test),
    pub TestBody: unsafe fn(*mut ConservativeTracerTest_TraceConservativelyStack_Test),
    pub Setup:
        unsafe fn(*mut ConservativeTracerTest_TraceConservativelyStack_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static ConservativeTracerTest_TraceConservativelyStack_Test_VTABLE: rt::Const<(
    rt::VTable<ConservativeTracerTest_TraceConservativelyStack_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: ConservativeTracerTest_TraceConservativelyStack_Test_vtable {
        destroy: ConservativeTracerTest_TraceConservativelyStack_Test::dtor,
        delete: |p0| unsafe {
            ConservativeTracerTest_TraceConservativelyStack_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: ConservativeTracerTest_TraceConservativelyStack_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl ConservativeTracerTest_TraceConservativelyStack_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        ConservativeTracerTest::ctor(this as *mut ConservativeTracerTest);
        *(this as *mut *const rt::Table) =
            &raw const ConservativeTracerTest_TraceConservativelyStack_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let mut members: array_4c83 = rt::zeroed!(array_4c83);
        rt::store_volatile(
            &raw mut members,
            ConservativeTracerTest_TraceConservativelyStack_Test_TestBody_Lambda::call(
                &ConservativeTracerTest_TraceConservativelyStack_Test_TestBody_Lambda { this_: this },
            ),
        );
        {
            let unused_tmp_array_for_use_macro: [Use; 1] = [Use::new_9b15(&raw mut members)];
        }
        TestWithHeap::ConservativeGC(&raw mut (*this).base.base);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_u32_usize(
                &raw mut gtest_ar,
                c"0u".as_ptr(),
                c"GCedWithDestructor::g_finalized".as_ptr(),
                &0,
                GCedWithDestructor_g_finalized.p(),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_1, Message);
                    rt::temp!(t_3, AssertHelper);
                    Message::ctor(t_1.p());
                    let a_2 = t_1.live() as *const Message;
                    AssertHelper::ctor(
                        t_3.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/heap/cppgc/marking-visitor-unittest.cc".as_ptr(),
                        412,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
            }
        }
        // Call into HoH::GetGCInfoIndex to prevent the compiler to optimize away the
        // stack variable.
        let mut member = rt::room!(BasicMember_df47);
        BasicMember_df47::ctor_BasicMember_df47_ref(&raw mut member, array_4c83::op_index(&raw mut members, 0));
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_u16_u16(
                &raw mut gtest_ar,
                c"HeapObjectHeader::FromObject(member.Get()).GetGCInfoIndex()".as_ptr(),
                c"GCInfoTrait<GCedWithDestructor>::Index()".as_ptr(),
                &HeapObjectHeader::GetGCInfoIndex_0(HeapObjectHeader::internal_FromObject_void_ptr_e86a1(
                    BasicMember_df47::Get(&raw const member) as *mut rt::c_void,
                )),
                &GCInfoTrait_GCedWithDestructor::Index(),
            );
            let _gtest_ar_2 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_4, Message);
                    rt::temp!(t_6, AssertHelper);
                    Message::ctor(t_4.p());
                    let a_5 = t_4.live() as *const Message;
                    AssertHelper::ctor(
                        t_6.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/heap/cppgc/marking-visitor-unittest.cc".as_ptr(),
                        418,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_6.live(), a_5);
                }
            }
        }
    }
}

pub static ConservativeTracerTest_TraceConservativelyStack_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_ConservativeTracerTest_TraceConservativelyStack_Test_test_info_() {
    *ConservativeTracerTest_TraceConservativelyStack_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_19c9);
        string::ctor_0(t_1.p(), c"ConservativeTracerTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"TraceConservativelyStack".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/heap/cppgc/marking-visitor-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    398,
                );
                t_2.live()
            },
            GetTypeId_ConservativeTracerTest(),
            SuiteApiResolver_ConservativeTracerTest::GetSetUpCaseOrSuite(
                c"../../test/unittests/heap/cppgc/marking-visitor-unittest.cc".as_ptr(),
                398,
            ),
            SuiteApiResolver_ConservativeTracerTest::GetTearDownCaseOrSuite(
                c"../../test/unittests/heap/cppgc/marking-visitor-unittest.cc".as_ptr(),
                398,
            ),
            unique_ptr_19c9::release({
                *t_4.p() = __Cr_make_unique_ec63_712_cec63();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl ConservativeTracerTest_TraceConservativelyStack_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { ConservativeTracerTest::dtor(this as *mut ConservativeTracerTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConservativeTracerTest_TraceConservativelyStack_Test_TestBody_Lambda {
    pub this_: *mut ConservativeTracerTest_TraceConservativelyStack_Test,
}

impl ConservativeTracerTest_TraceConservativelyStack_Test_TestBody_Lambda {
    #[inline(never)]
    pub unsafe fn call(this: *const Self) -> array_4c83 {
        let mut members = array_4c83::new();
        for member in rt::each(array_4c83::begin(&raw mut members).__i_, array_4c83::end(&raw mut members).__i_) {
            BasicMember_df47::op_assign(
                member,
                MakeGarbageCollected_GCedWithDestructor(TestWithHeap::GetAllocationHandle(
                    &raw const (*(*this).this_).base.base,
                )),
            );
        }
        members
    }
}
