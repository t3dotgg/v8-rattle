// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/heap/cppgc/visitor-unittest.cc

use std::ptr;
use crate::include::cppgc::allocation::{
    Call, MakeGarbageCollectedTrait, New, make_garbage_collected, make_garbage_collected_4,
};
use crate::include::cppgc::garbage_collected::{GarbageCollected, GarbageCollectedMixin};
use crate::include::cppgc::internal::member_storage::{CompressedPointer, RawPointer};
use crate::include::cppgc::internal::pointer_policies::{DijkstraWriteBarrierPolicy, DisabledCheckingPolicy};
use crate::include::cppgc::liveness_broker::LivenessBroker;
use crate::include::cppgc::member::{
    AssigningWriteBarrier, BasicMember, BasicMemberGCedWithComposite, GetRaw, MemberBase, SetRawAtomic,
};
use crate::include::cppgc::trace_trait::{
    DynTrace, GetTraceDescriptor, Trace, TraceDescriptor, TraceTraitBase, TraceTraitImpl, TraceWithVisitor,
};
use crate::include::cppgc::visitor::Visitor;
use crate::lib::functional::HashPtr;
use crate::lib::memory::{
    UniquePtrTraceTraitTestGetObjectStartGCedMixinTest, UniquePtrTraceTraitTestGetObjectStartGCedTest,
    UniquePtrTraceTraitTestMixinInstanceWithoutTraceTest, UniquePtrTraceTraitTestTraceGCedMixinTest,
    UniquePtrTraceTraitTestTraceGCedMixinThroughTraceDescriptorTest, UniquePtrTraceTraitTestTraceGCedTest,
    UniquePtrTraceTraitTestTraceGCedThroughTraceDescriptorTest,
    UniquePtrVisitorTestDispatchMultipleInlinedObjectsWithClearedVtableTest,
    UniquePtrVisitorTestDispatchRegisterWeakCallbackMethodTest, UniquePtrVisitorTestDispatchRegisterWeakCallbackTest,
    UniquePtrVisitorTestDispatchToCompositeObjectTest, UniquePtrVisitorTestDispatchToCompositeObjectWithVtableTest,
    UniquePtrVisitorTestDispatchToMultipleCompositeObjectsTest, UniquePtrVisitorTestDispatchToMultipleMemberTest,
    UniquePtrVisitorTestDispatchToMultipleUncompressedMemberTest, UniquePtrVisitorTestDispatchTraceGCedMixinTest,
    UniquePtrVisitorTestDispatchTraceGCedTest, UniquePtrVisitorTestDispatchTraceWeakGCedMixinTest,
    UniquePtrVisitorTestDispatchTraceWeakGCedTest, allocator, make_unique,
};
use crate::lib::string::string;
use crate::opaque::{StrongMemberTag, WeakMemberTag};
use crate::src::heap::cppgc_internal::liveness_broker::LivenessBrokerFactory;
use crate::src::heap::cppgc_internal::object_allocator::AllocationHandle;
use crate::src::heap::cppgc_internal::visitor::VisitorBase;
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::gtest::cmp_helper_ne_void_void;
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    get_type_id_trace_trait_test, get_type_id_visitor_test,
};
use crate::test_::unittests::heap::cppgc::tests::TestSupportingAllocationOnly;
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
use rt::offset_of;
use rt::{Place as _, Ptr, Text as _};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TraceTraitTest {
    pub base: TestSupportingAllocationOnly,
}

rt::derives!(TraceTraitTest, base: TestSupportingAllocationOnly);

impl TraceTraitTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestSupportingAllocationOnly::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(TRACE_TRAIT_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestSupportingAllocationOnly::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TraceTraitTestVtable {
    pub destroy: unsafe fn(*mut TraceTraitTest),
    pub delete: unsafe fn(*mut TraceTraitTest),
    pub set_up: unsafe fn(*mut TraceTraitTest),
    pub tear_down: unsafe fn(*mut TraceTraitTest),
    pub test_body: unsafe fn(*mut TraceTraitTest),
    pub setup: unsafe fn(*mut TraceTraitTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static TRACE_TRAIT_TEST_VTABLE: rt::Const<(rt::VTable<TraceTraitTestVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: TraceTraitTestVtable {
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
pub struct VisitorTest {
    pub base: TestSupportingAllocationOnly,
}

rt::derives!(VisitorTest, base: TestSupportingAllocationOnly);

impl VisitorTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestSupportingAllocationOnly::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(VISITOR_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestSupportingAllocationOnly::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct VisitorTestVtable {
    pub destroy: unsafe fn(*mut VisitorTest),
    pub delete: unsafe fn(*mut VisitorTest),
    pub set_up: unsafe fn(*mut VisitorTest),
    pub tear_down: unsafe fn(*mut VisitorTest),
    pub test_body: unsafe fn(*mut VisitorTest),
    pub setup: unsafe fn(*mut VisitorTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static VISITOR_TEST_VTABLE: rt::Const<(rt::VTable<VisitorTestVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: VisitorTestVtable {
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
    pub vptr: Ptr<rt::Table>,
}

impl GCed {
    #[inline]
    pub unsafe fn new() -> Self {
        let this = Self { vptr: Ptr::new(rt::table!(G_CED_VTABLE)) };
        *TRACE_CALLCOUNT.p().m() = 0;
        this
    }

    #[inline(always)]
    pub unsafe fn dyn_trace(&self, visitor: Ptr<Visitor>) {
        ((*self.p().cast::<Ptr<GCedVtable>>()).trace)(self.p().raw(), visitor.raw())
    }

    #[inline]
    pub unsafe fn trace(&self, visitor: Ptr<Visitor>) {
        *TRACE_CALLCOUNT.p().m() = (*TRACE_CALLCOUNT.p()).wrapping_add(1);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GCedVtable {
    pub trace: unsafe fn(*const GCed, *mut Visitor),
}

pub static G_CED_VTABLE: rt::Const<(rt::VTable<GCedVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: GCedVtable { trace: |p0, p1| unsafe { (*p0).trace(Ptr::new(p1)) } },
},));

rt::derives!(GCed as GarbageCollected<GCed>);

rt::forward!(GCed as New: new() -> Self = Self::new);
rt::forward!(GCed as DynTrace: dyn_trace(&self, visitor: Ptr<Visitor>) = Self::dyn_trace);

pub static TRACE_CALLCOUNT: rt::Global<usize> = rt::Global::zeroed();

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GCedMixin {
    pub base: GarbageCollectedMixin,
}

rt::derives!(GCedMixin, base: GarbageCollectedMixin);

impl GCedMixin {
    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self { base: GarbageCollectedMixin::new() };
        this.vptr = Ptr::new(rt::table!(G_CED_MIXIN_VTABLE));
        *G_CED_MIXIN_TRACE_CALLCOUNT.p().m() = 0;
        this
    }

    #[inline(always)]
    pub unsafe fn dyn_trace(&self, visitor: Ptr<Visitor>) {
        ((*self.p().cast::<Ptr<GCedMixinVtable>>()).trace)(self.p().raw(), visitor.raw())
    }

    #[inline]
    pub unsafe fn trace(&self, visitor: Ptr<Visitor>) {
        *G_CED_MIXIN_TRACE_CALLCOUNT.p().m() = (*G_CED_MIXIN_TRACE_CALLCOUNT.p()).wrapping_add(1);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GCedMixinVtable {
    pub trace: unsafe fn(*const GCedMixin, *mut Visitor),
}

pub static G_CED_MIXIN_VTABLE: rt::Const<(rt::VTable<GCedMixinVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: GCedMixinVtable { trace: |p0, p1| unsafe { (*p0).trace(Ptr::new(p1)) } },
},));

rt::forward!(GCedMixin as DynTrace: dyn_trace(&self, visitor: Ptr<Visitor>) = Self::dyn_trace);
rt::forward!(GCedMixin as Trace: trace(&self, visitor: Ptr<Visitor>) = Self::trace);

pub static G_CED_MIXIN_TRACE_CALLCOUNT: rt::Global<usize> = rt::Global::zeroed();

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OtherPayload {
    pub vptr: Ptr<rt::Table>,
}

impl OtherPayload {
    #[inline]
    pub unsafe fn new() -> Self { Self { vptr: Ptr::new(rt::table!(OTHER_PAYLOAD_VTABLE)) } }

    #[inline]
    pub unsafe fn get_dummy(&self) -> Ptr<rt::c_void> { Ptr::null() }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OtherPayloadVtable {
    pub get_dummy: unsafe fn(*const OtherPayload) -> *mut rt::c_void,
}

pub static OTHER_PAYLOAD_VTABLE: rt::Const<(rt::VTable<OtherPayloadVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: OtherPayloadVtable { get_dummy: |p0| unsafe { (*p0).get_dummy().raw() } },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GCedMixinApplication {
    pub base_g_ced: GCed,
    pub base_other_payload: OtherPayload,
    pub base_g_ced_mixin: GCedMixin,
}

rt::derives!(GCedMixinApplication, base_g_ced: GCed);

impl GCedMixinApplication {
    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self {
            base_g_ced: GCed::new(),
            base_other_payload: OtherPayload::new(),
            base_g_ced_mixin: GCedMixin::new(),
        };
        this.vptr = Ptr::new(rt::table!(G_CED_MIXIN_APPLICATION_VTABLE));
        this.base_other_payload.vptr = Ptr::new(rt::table!(G_CED_MIXIN_APPLICATION_VTABLE, 1));
        this.base_g_ced_mixin.vptr = Ptr::new(rt::table!(G_CED_MIXIN_APPLICATION_VTABLE, 2));
        this
    }
}

rt::forward!(GCedMixinApplication as New: new() -> Self = Self::new);

impl GCedMixinApplication {
    #[inline]
    pub unsafe fn trace(&self, visitor: Ptr<Visitor>) {
        GCed::trace(self, visitor);
        self.base_g_ced_mixin.trace(visitor);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GCedMixinApplicationVtable {
    pub trace: unsafe fn(*const GCedMixinApplication, *mut Visitor),
}

pub static G_CED_MIXIN_APPLICATION_VTABLE: rt::Const<(
    rt::VTable<GCedMixinApplicationVtable>,
    rt::VTable<OtherPayloadVtable>,
    rt::VTable<GCedMixinVtable>,
)> = rt::Const::new((
    rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: GCedMixinApplicationVtable { trace: |p0, p1| unsafe { (*p0).trace(Ptr::new(p1)) } },
    },
    rt::VTable {
        offset_to_top: -(offset_of!(GCedMixinApplication, base_other_payload) as isize),
        type_info: ptr::null(),
        slots: OtherPayloadVtable { get_dummy: |p0| unsafe { (*p0).get_dummy().raw() } },
    },
    rt::VTable {
        offset_to_top: -(offset_of!(GCedMixinApplication, base_g_ced_mixin) as isize),
        type_info: ptr::null(),
        slots: GCedMixinVtable {
            trace: |p0, p1| unsafe {
                Ptr::new(p0 as *mut u8)
                    .sub(offset_of!(GCedMixinApplication, base_g_ced_mixin))
                    .cast::<GCedMixinApplication>()
                    .trace(Ptr::new(p1))
            },
        },
    },
));

rt::forward!(GCedMixinApplication as Trace: trace(&self, visitor: Ptr<Visitor>) = Self::trace);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TraceTraitTestGetObjectStartGCedTest {
    pub base: TraceTraitTest,
}

rt::derives!(TraceTraitTestGetObjectStartGCedTest, base: TraceTraitTest);

impl TraceTraitTestGetObjectStartGCedTest {
    pub unsafe fn test_body(&self) {
        let gced = make_garbage_collected::<GCed>(self.get_allocation_handle());
        rt::object!(AssertionResult, mut gtest_ar = EqHelper::compare_ptr_void::<GCed>(c"gced".p(), c"TraceTrait<GCed>::GetTraceDescriptor(gced).base_object_payload".p(), gced.p(), Ptr::to(&mut TraceTraitBase::<GCed>::get_trace_descriptor(gced.cast()).base_object_payload)));
        if !gtest_ar.to_bool() {
            rt::object!(t = Message::construct());
            rt::object!(
                t_2 = AssertHelper::construct(
                    TestPartResultType::NonFatalFailure,
                    c"../../test/unittests/heap/cppgc/visitor-unittest.cc".p(),
                    66,
                    gtest_ar.failure_message()
                )
            );
            t_2.assign(t);
        }
    }
}

pub static TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_test_info() {
    *TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"TraceTraitTest".p(), rt::zeroed!(allocator<i8>))).0), c"GetObjectStartGCed".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/heap/cppgc/visitor-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 63)).0), get_type_id_trace_trait_test(), SuiteApiResolver::<TraceTraitTest>::get_set_up_case_or_suite_str(c"../../test/unittests/heap/cppgc/visitor-unittest.cc".p(), 63), SuiteApiResolver::<TraceTraitTest>::get_tear_down_case_or_suite_str(c"../../test/unittests/heap/cppgc/visitor-unittest.cc".p(), 63), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrTraceTraitTestGetObjectStartGCedTest>(TestFactoryImpl::<TraceTraitTestGetObjectStartGCedTest>::new_trace_trait_test_get_object_start_g_ced_test())).0).release().cast())
    };
}

impl TraceTraitTestGetObjectStartGCedTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TraceTraitTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(TRACE_TRAIT_TEST_GET_OBJECT_START_G_CED_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TraceTraitTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TraceTraitTestGetObjectStartGCedTestVtable {
    pub destroy: unsafe fn(*mut TraceTraitTestGetObjectStartGCedTest),
    pub delete: unsafe fn(*mut TraceTraitTestGetObjectStartGCedTest),
    pub set_up: unsafe fn(*mut TraceTraitTestGetObjectStartGCedTest),
    pub tear_down: unsafe fn(*mut TraceTraitTestGetObjectStartGCedTest),
    pub test_body: unsafe fn(*mut TraceTraitTestGetObjectStartGCedTest),
    pub setup: unsafe fn(*mut TraceTraitTestGetObjectStartGCedTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static TRACE_TRAIT_TEST_GET_OBJECT_START_G_CED_TEST_VTABLE: rt::Const<(
    rt::VTable<TraceTraitTestGetObjectStartGCedTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: TraceTraitTestGetObjectStartGCedTestVtable {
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
pub struct TraceTraitTestGetObjectStartGCedMixinTest {
    pub base: TraceTraitTest,
}

rt::derives!(TraceTraitTestGetObjectStartGCedMixinTest, base: TraceTraitTest);

impl TraceTraitTestGetObjectStartGCedMixinTest {
    pub unsafe fn test_body(&self) {
        let gced_mixin_app = make_garbage_collected::<GCedMixinApplication>(self.get_allocation_handle());
        let gced_mixin: Ptr<GCedMixin> =
            if gced_mixin_app.is_null() { Ptr::null() } else { gced_mixin_app.base_g_ced_mixin.p() };
        rt::object!(AssertionResult, mut gtest_ar = EqHelper::compare_ptr_void::<GCedMixinApplication>(c"gced_mixin_app".p(), c"TraceTrait<GCedMixin>::GetTraceDescriptor(gced_mixin) .base_object_payload".p(), gced_mixin_app.p(), Ptr::to(&mut TraceTraitBase::<GCedMixin>::get_trace_descriptor_2(gced_mixin.cast()).base_object_payload)));
        if !gtest_ar.to_bool() {
            rt::object!(t = Message::construct());
            rt::object!(
                t_2 = AssertHelper::construct(
                    TestPartResultType::NonFatalFailure,
                    c"../../test/unittests/heap/cppgc/visitor-unittest.cc".p(),
                    75,
                    gtest_ar.failure_message()
                )
            );
            t_2.assign(t);
        }
    }
}

pub static TRACE_TRAIT_TEST_GET_OBJECT_START_G_CED_MIXIN_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_trace_trait_test_get_object_start_g_ced_mixin_test_test_info() {
    *TRACE_TRAIT_TEST_GET_OBJECT_START_G_CED_MIXIN_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"TraceTraitTest".p(), rt::zeroed!(allocator<i8>))).0), c"GetObjectStartGCedMixin".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/heap/cppgc/visitor-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 69)).0), get_type_id_trace_trait_test(), SuiteApiResolver::<TraceTraitTest>::get_set_up_case_or_suite_str(c"../../test/unittests/heap/cppgc/visitor-unittest.cc".p(), 69), SuiteApiResolver::<TraceTraitTest>::get_tear_down_case_or_suite_str(c"../../test/unittests/heap/cppgc/visitor-unittest.cc".p(), 69), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrTraceTraitTestGetObjectStartGCedMixinTest>(TestFactoryImpl::<TraceTraitTestGetObjectStartGCedMixinTest>::new_trace_trait_test_get_object_start_g_ced_mixin_test())).0).release().cast())
    };
}

impl TraceTraitTestGetObjectStartGCedMixinTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TraceTraitTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(TRACE_TRAIT_TEST_GET_OBJECT_START_G_CED_MIXIN_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TraceTraitTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TraceTraitTestGetObjectStartGCedMixinTestVtable {
    pub destroy: unsafe fn(*mut TraceTraitTestGetObjectStartGCedMixinTest),
    pub delete: unsafe fn(*mut TraceTraitTestGetObjectStartGCedMixinTest),
    pub set_up: unsafe fn(*mut TraceTraitTestGetObjectStartGCedMixinTest),
    pub tear_down: unsafe fn(*mut TraceTraitTestGetObjectStartGCedMixinTest),
    pub test_body: unsafe fn(*mut TraceTraitTestGetObjectStartGCedMixinTest),
    pub setup: unsafe fn(*mut TraceTraitTestGetObjectStartGCedMixinTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static TRACE_TRAIT_TEST_GET_OBJECT_START_G_CED_MIXIN_TEST_VTABLE: rt::Const<(
    rt::VTable<TraceTraitTestGetObjectStartGCedMixinTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: TraceTraitTestGetObjectStartGCedMixinTestVtable {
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
pub struct TraceTraitTestTraceGCedTest {
    pub base: TraceTraitTest,
}

rt::derives!(TraceTraitTestTraceGCedTest, base: TraceTraitTest);

impl TraceTraitTestTraceGCedTest {
    pub unsafe fn test_body(&self) {
        let gced = make_garbage_collected::<GCed>(self.get_allocation_handle());
        expect_eq!(
            Ptr::to(&mut 0),
            TRACE_CALLCOUNT.p(),
            u32,
            usize,
            c"0u",
            c"GCed::trace_callcount",
            c"../../test/unittests/heap/cppgc/visitor-unittest.cc",
            80
        );
        TraceTraitBase::<GCed>::trace_visitor_2(Ptr::null(), gced.cast());
        expect_eq_2!(
            Ptr::to(&mut 1),
            TRACE_CALLCOUNT.p(),
            u32,
            usize,
            c"1u",
            c"GCed::trace_callcount",
            c"../../test/unittests/heap/cppgc/visitor-unittest.cc",
            82
        );
    }
}

pub static TRACE_TRAIT_TEST_TRACE_G_CED_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_trace_trait_test_trace_g_ced_test_test_info() {
    *TRACE_TRAIT_TEST_TRACE_G_CED_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"TraceTraitTest".p(), rt::zeroed!(allocator<i8>))).0),
            c"TraceGCed".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/heap/cppgc/visitor-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    78,
                ))
                .0,
            ),
            get_type_id_trace_trait_test(),
            SuiteApiResolver::<TraceTraitTest>::get_set_up_case_or_suite_str(
                c"../../test/unittests/heap/cppgc/visitor-unittest.cc".p(),
                78,
            ),
            SuiteApiResolver::<TraceTraitTest>::get_tear_down_case_or_suite_str(
                c"../../test/unittests/heap/cppgc/visitor-unittest.cc".p(),
                78,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrTraceTraitTestTraceGCedTest>(
                    TestFactoryImpl::<TraceTraitTestTraceGCedTest>::new_trace_trait_test_trace_g_ced_test(),
                ))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

impl TraceTraitTestTraceGCedTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TraceTraitTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(TRACE_TRAIT_TEST_TRACE_G_CED_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TraceTraitTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TraceTraitTestTraceGCedTestVtable {
    pub destroy: unsafe fn(*mut TraceTraitTestTraceGCedTest),
    pub delete: unsafe fn(*mut TraceTraitTestTraceGCedTest),
    pub set_up: unsafe fn(*mut TraceTraitTestTraceGCedTest),
    pub tear_down: unsafe fn(*mut TraceTraitTestTraceGCedTest),
    pub test_body: unsafe fn(*mut TraceTraitTestTraceGCedTest),
    pub setup: unsafe fn(*mut TraceTraitTestTraceGCedTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static TRACE_TRAIT_TEST_TRACE_G_CED_TEST_VTABLE: rt::Const<(rt::VTable<TraceTraitTestTraceGCedTestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: TraceTraitTestTraceGCedTestVtable {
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
pub struct TraceTraitTestTraceGCedMixinTest {
    pub base: TraceTraitTest,
}

rt::derives!(TraceTraitTestTraceGCedMixinTest, base: TraceTraitTest);

impl TraceTraitTestTraceGCedMixinTest {
    pub unsafe fn test_body(&self) {
        let gced_mixin_app = make_garbage_collected::<GCedMixinApplication>(self.get_allocation_handle());
        let gced_mixin: Ptr<GCedMixin> =
            if gced_mixin_app.is_null() { Ptr::null() } else { gced_mixin_app.base_g_ced_mixin.p() };
        expect_eq!(
            Ptr::to(&mut 0),
            TRACE_CALLCOUNT.p(),
            u32,
            usize,
            c"0u",
            c"GCed::trace_callcount",
            c"../../test/unittests/heap/cppgc/visitor-unittest.cc",
            89
        );
        TraceTraitBase::<GCedMixin>::trace_visitor_2(Ptr::null(), gced_mixin.cast());
        expect_eq_2!(
            Ptr::to(&mut 1),
            TRACE_CALLCOUNT.p(),
            u32,
            usize,
            c"1u",
            c"GCed::trace_callcount",
            c"../../test/unittests/heap/cppgc/visitor-unittest.cc",
            91
        );
    }
}

pub static TRACE_TRAIT_TEST_TRACE_G_CED_MIXIN_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_trace_trait_test_trace_g_ced_mixin_test_test_info() {
    *TRACE_TRAIT_TEST_TRACE_G_CED_MIXIN_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"TraceTraitTest".p(), rt::zeroed!(allocator<i8>))).0),
            c"TraceGCedMixin".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/heap/cppgc/visitor-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    85,
                ))
                .0,
            ),
            get_type_id_trace_trait_test(),
            SuiteApiResolver::<TraceTraitTest>::get_set_up_case_or_suite_str(
                c"../../test/unittests/heap/cppgc/visitor-unittest.cc".p(),
                85,
            ),
            SuiteApiResolver::<TraceTraitTest>::get_tear_down_case_or_suite_str(
                c"../../test/unittests/heap/cppgc/visitor-unittest.cc".p(),
                85,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrTraceTraitTestTraceGCedMixinTest>(
                    TestFactoryImpl::<TraceTraitTestTraceGCedMixinTest>::new_trace_trait_test_trace_g_ced_mixin_test(),
                ))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

impl TraceTraitTestTraceGCedMixinTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TraceTraitTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(TRACE_TRAIT_TEST_TRACE_G_CED_MIXIN_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TraceTraitTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TraceTraitTestTraceGCedMixinTestVtable {
    pub destroy: unsafe fn(*mut TraceTraitTestTraceGCedMixinTest),
    pub delete: unsafe fn(*mut TraceTraitTestTraceGCedMixinTest),
    pub set_up: unsafe fn(*mut TraceTraitTestTraceGCedMixinTest),
    pub tear_down: unsafe fn(*mut TraceTraitTestTraceGCedMixinTest),
    pub test_body: unsafe fn(*mut TraceTraitTestTraceGCedMixinTest),
    pub setup: unsafe fn(*mut TraceTraitTestTraceGCedMixinTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static TRACE_TRAIT_TEST_TRACE_G_CED_MIXIN_TEST_VTABLE: rt::Const<(
    rt::VTable<TraceTraitTestTraceGCedMixinTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: TraceTraitTestTraceGCedMixinTestVtable {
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
pub struct TraceTraitTestTraceGCedThroughTraceDescriptorTest {
    pub base: TraceTraitTest,
}

rt::derives!(TraceTraitTestTraceGCedThroughTraceDescriptorTest, base: TraceTraitTest);

impl TraceTraitTestTraceGCedThroughTraceDescriptorTest {
    pub unsafe fn test_body(&self) {
        let gced = make_garbage_collected::<GCed>(self.get_allocation_handle());
        expect_eq!(
            Ptr::to(&mut 0),
            TRACE_CALLCOUNT.p(),
            u32,
            usize,
            c"0u",
            c"GCed::trace_callcount",
            c"../../test/unittests/heap/cppgc/visitor-unittest.cc",
            96
        );
        let desc = TraceTraitBase::<GCed>::get_trace_descriptor(gced.cast());
        rt::known(desc.callback)(ptr::null_mut(), desc.base_object_payload.raw());
        expect_eq_2!(
            Ptr::to(&mut 1),
            TRACE_CALLCOUNT.p(),
            u32,
            usize,
            c"1u",
            c"GCed::trace_callcount",
            c"../../test/unittests/heap/cppgc/visitor-unittest.cc",
            99
        );
    }
}

pub static TRACE_TRAIT_TEST_TRACE_G_CED_THROUGH_TRACE_DESCRIPTOR_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_trace_trait_test_trace_g_ced_through_trace_descriptor_test_test_info() {
    *TRACE_TRAIT_TEST_TRACE_G_CED_THROUGH_TRACE_DESCRIPTOR_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"TraceTraitTest".p(), rt::zeroed!(allocator<i8>))).0), c"TraceGCedThroughTraceDescriptor".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/heap/cppgc/visitor-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 94)).0), get_type_id_trace_trait_test(), SuiteApiResolver::<TraceTraitTest>::get_set_up_case_or_suite_str(c"../../test/unittests/heap/cppgc/visitor-unittest.cc".p(), 94), SuiteApiResolver::<TraceTraitTest>::get_tear_down_case_or_suite_str(c"../../test/unittests/heap/cppgc/visitor-unittest.cc".p(), 94), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrTraceTraitTestTraceGCedThroughTraceDescriptorTest>(TestFactoryImpl::<TraceTraitTestTraceGCedThroughTraceDescriptorTest>::new_trace_trait_test_trace_g_ced_through_trace_descriptor_test())).0).release().cast())
    };
}

impl TraceTraitTestTraceGCedThroughTraceDescriptorTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TraceTraitTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(TRACE_TRAIT_TEST_TRACE_G_CED_THROUGH_TRACE_DESCRIPTOR_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TraceTraitTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TraceTraitTestTraceGCedThroughTraceDescriptorTestVtable {
    pub destroy: unsafe fn(*mut TraceTraitTestTraceGCedThroughTraceDescriptorTest),
    pub delete: unsafe fn(*mut TraceTraitTestTraceGCedThroughTraceDescriptorTest),
    pub set_up: unsafe fn(*mut TraceTraitTestTraceGCedThroughTraceDescriptorTest),
    pub tear_down: unsafe fn(*mut TraceTraitTestTraceGCedThroughTraceDescriptorTest),
    pub test_body: unsafe fn(*mut TraceTraitTestTraceGCedThroughTraceDescriptorTest),
    pub setup: unsafe fn(*mut TraceTraitTestTraceGCedThroughTraceDescriptorTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static TRACE_TRAIT_TEST_TRACE_G_CED_THROUGH_TRACE_DESCRIPTOR_TEST_VTABLE: rt::Const<(
    rt::VTable<TraceTraitTestTraceGCedThroughTraceDescriptorTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: TraceTraitTestTraceGCedThroughTraceDescriptorTestVtable {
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
pub struct TraceTraitTestTraceGCedMixinThroughTraceDescriptorTest {
    pub base: TraceTraitTest,
}

rt::derives!(TraceTraitTestTraceGCedMixinThroughTraceDescriptorTest, base: TraceTraitTest);

impl TraceTraitTestTraceGCedMixinThroughTraceDescriptorTest {
    pub unsafe fn test_body(&self) {
        let gced_mixin_app = make_garbage_collected::<GCedMixinApplication>(self.get_allocation_handle());
        let gced_mixin: Ptr<GCedMixin> =
            if gced_mixin_app.is_null() { Ptr::null() } else { gced_mixin_app.base_g_ced_mixin.p() };
        expect_eq!(
            Ptr::to(&mut 0),
            TRACE_CALLCOUNT.p(),
            u32,
            usize,
            c"0u",
            c"GCed::trace_callcount",
            c"../../test/unittests/heap/cppgc/visitor-unittest.cc",
            106
        );
        let desc = TraceTraitBase::<GCedMixin>::get_trace_descriptor_2(gced_mixin.cast());
        rt::known(desc.callback)(ptr::null_mut(), desc.base_object_payload.raw());
        expect_eq_2!(
            Ptr::to(&mut 1),
            TRACE_CALLCOUNT.p(),
            u32,
            usize,
            c"1u",
            c"GCed::trace_callcount",
            c"../../test/unittests/heap/cppgc/visitor-unittest.cc",
            109
        );
    }
}

pub static TRACE_TRAIT_TEST_TRACE_G_CED_MIXIN_THROUGH_TRACE_DESCRIPTOR_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_trace_trait_test_trace_g_ced_mixin_through_trace_descriptor_test_test_info() {
    *TRACE_TRAIT_TEST_TRACE_G_CED_MIXIN_THROUGH_TRACE_DESCRIPTOR_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"TraceTraitTest".p(), rt::zeroed!(allocator<i8>))).0), c"TraceGCedMixinThroughTraceDescriptor".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/heap/cppgc/visitor-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 102)).0), get_type_id_trace_trait_test(), SuiteApiResolver::<TraceTraitTest>::get_set_up_case_or_suite_str(c"../../test/unittests/heap/cppgc/visitor-unittest.cc".p(), 102), SuiteApiResolver::<TraceTraitTest>::get_tear_down_case_or_suite_str(c"../../test/unittests/heap/cppgc/visitor-unittest.cc".p(), 102), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrTraceTraitTestTraceGCedMixinThroughTraceDescriptorTest>(TestFactoryImpl::<TraceTraitTestTraceGCedMixinThroughTraceDescriptorTest>::new_trace_trait_test_trace_g_ced_mixin_through_trace_descriptor_test())).0).release().cast())
    };
}

impl TraceTraitTestTraceGCedMixinThroughTraceDescriptorTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TraceTraitTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(TRACE_TRAIT_TEST_TRACE_G_CED_MIXIN_THROUGH_TRACE_DESCRIPTOR_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TraceTraitTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TraceTraitTestTraceGCedMixinThroughTraceDescriptorTestVtable {
    pub destroy: unsafe fn(*mut TraceTraitTestTraceGCedMixinThroughTraceDescriptorTest),
    pub delete: unsafe fn(*mut TraceTraitTestTraceGCedMixinThroughTraceDescriptorTest),
    pub set_up: unsafe fn(*mut TraceTraitTestTraceGCedMixinThroughTraceDescriptorTest),
    pub tear_down: unsafe fn(*mut TraceTraitTestTraceGCedMixinThroughTraceDescriptorTest),
    pub test_body: unsafe fn(*mut TraceTraitTestTraceGCedMixinThroughTraceDescriptorTest),
    pub setup:
        unsafe fn(*mut TraceTraitTestTraceGCedMixinThroughTraceDescriptorTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static TRACE_TRAIT_TEST_TRACE_G_CED_MIXIN_THROUGH_TRACE_DESCRIPTOR_TEST_VTABLE: rt::Const<(
    rt::VTable<TraceTraitTestTraceGCedMixinThroughTraceDescriptorTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: TraceTraitTestTraceGCedMixinThroughTraceDescriptorTestVtable {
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
pub struct MixinInstanceWithoutTrace {
    pub base: GCedMixin,
}

rt::derives!(MixinInstanceWithoutTrace, base: GCedMixin);

impl MixinInstanceWithoutTrace {
    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self { base: GCedMixin::new() };
        this.vptr = Ptr::new(rt::table!(MIXIN_INSTANCE_WITHOUT_TRACE_VTABLE));
        this
    }
}

rt::forward!(MixinInstanceWithoutTrace as New: new() -> Self = Self::new);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MixinInstanceWithoutTraceVtable {
    pub trace: unsafe fn(*const MixinInstanceWithoutTrace, *mut Visitor),
}

pub static MIXIN_INSTANCE_WITHOUT_TRACE_VTABLE: rt::Const<(rt::VTable<MixinInstanceWithoutTraceVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: MixinInstanceWithoutTraceVtable {
            trace: |p0, p1| unsafe { Ptr::new(p0 as *mut GCedMixin).trace(Ptr::new(p1)) },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TraceTraitTestMixinInstanceWithoutTraceTest {
    pub base: TraceTraitTest,
}

rt::derives!(TraceTraitTestMixinInstanceWithoutTraceTest, base: TraceTraitTest);

impl TraceTraitTestMixinInstanceWithoutTraceTest {
    pub unsafe fn test_body(&self) {
        // Verify that a mixin instance without any traceable
        // references inherits the mixin's trace implementation.
        let mixin_without_trace = make_garbage_collected::<MixinInstanceWithoutTrace>(self.get_allocation_handle());
        let mixin = mixin_without_trace.cast::<GCedMixin>();
        expect_eq!(
            Ptr::to(&mut 0),
            G_CED_MIXIN_TRACE_CALLCOUNT.p(),
            u32,
            usize,
            c"0u",
            c"GCedMixin::trace_callcount",
            c"../../test/unittests/heap/cppgc/visitor-unittest.cc",
            124
        );
        let mixin_without_trace_desc =
            TraceTraitBase::<MixinInstanceWithoutTrace>::get_trace_descriptor(mixin_without_trace.cast());
        let mixin_desc = TraceTraitBase::<GCedMixin>::get_trace_descriptor_2(mixin.cast());
        {
            rt::object!(AssertionResult, mut gtest_ar = EqHelper::compare::<Option<unsafe fn(*mut Visitor, *const rt::c_void)>, Option<unsafe fn(*mut Visitor, *const rt::c_void)>, ()>(c"mixin_without_trace_desc.callback".p(), c"mixin_desc.callback".p(), mixin_without_trace_desc.callback.p(), mixin_desc.callback.p()));
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/heap/cppgc/visitor-unittest.cc".p(),
                        129,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        {
            rt::object!(AssertionResult, mut gtest_ar = EqHelper::compare_void_void(c"mixin_without_trace_desc.base_object_payload".p(), c"mixin_desc.base_object_payload".p(), mixin_without_trace_desc.base_object_payload.p(), mixin_desc.base_object_payload.p()));
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/heap/cppgc/visitor-unittest.cc".p(),
                        131,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        let desc = TraceTraitBase::<MixinInstanceWithoutTrace>::get_trace_descriptor(mixin_without_trace.cast());
        rt::known(desc.callback)(ptr::null_mut(), desc.base_object_payload.raw());
        expect_eq_2!(
            Ptr::to(&mut 1),
            G_CED_MIXIN_TRACE_CALLCOUNT.p(),
            u32,
            usize,
            c"1u",
            c"GCedMixin::trace_callcount",
            c"../../test/unittests/heap/cppgc/visitor-unittest.cc",
            136
        );
    }
}

pub static TRACE_TRAIT_TEST_MIXIN_INSTANCE_WITHOUT_TRACE_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_trace_trait_test_mixin_instance_without_trace_test_test_info() {
    *TRACE_TRAIT_TEST_MIXIN_INSTANCE_WITHOUT_TRACE_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"TraceTraitTest".p(), rt::zeroed!(allocator<i8>))).0), c"MixinInstanceWithoutTrace".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/heap/cppgc/visitor-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 118)).0), get_type_id_trace_trait_test(), SuiteApiResolver::<TraceTraitTest>::get_set_up_case_or_suite_str(c"../../test/unittests/heap/cppgc/visitor-unittest.cc".p(), 118), SuiteApiResolver::<TraceTraitTest>::get_tear_down_case_or_suite_str(c"../../test/unittests/heap/cppgc/visitor-unittest.cc".p(), 118), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrTraceTraitTestMixinInstanceWithoutTraceTest>(TestFactoryImpl::<TraceTraitTestMixinInstanceWithoutTraceTest>::new_trace_trait_test_mixin_instance_without_trace_test())).0).release().cast())
    };
}

impl TraceTraitTestMixinInstanceWithoutTraceTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TraceTraitTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(TRACE_TRAIT_TEST_MIXIN_INSTANCE_WITHOUT_TRACE_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TraceTraitTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TraceTraitTestMixinInstanceWithoutTraceTestVtable {
    pub destroy: unsafe fn(*mut TraceTraitTestMixinInstanceWithoutTraceTest),
    pub delete: unsafe fn(*mut TraceTraitTestMixinInstanceWithoutTraceTest),
    pub set_up: unsafe fn(*mut TraceTraitTestMixinInstanceWithoutTraceTest),
    pub tear_down: unsafe fn(*mut TraceTraitTestMixinInstanceWithoutTraceTest),
    pub test_body: unsafe fn(*mut TraceTraitTestMixinInstanceWithoutTraceTest),
    pub setup: unsafe fn(*mut TraceTraitTestMixinInstanceWithoutTraceTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static TRACE_TRAIT_TEST_MIXIN_INSTANCE_WITHOUT_TRACE_TEST_VTABLE: rt::Const<(
    rt::VTable<TraceTraitTestMixinInstanceWithoutTraceTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: TraceTraitTestMixinInstanceWithoutTraceTestVtable {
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
pub struct DispatchingVisitor {
    pub base: VisitorBase,
}

rt::derives!(DispatchingVisitor, base: VisitorBase);

impl DispatchingVisitor {
    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self { base: VisitorBase::new() };
        this.vptr = Ptr::new(rt::table!(DISPATCHING_VISITOR_VTABLE));
        this
    }

    #[inline]
    pub unsafe fn destroy(&self) { VisitorBase::destroy(self); }

    #[inline]
    pub unsafe fn trace_for_testing<T: Copy>(&self, t: Ptr<T>)
    where
        TraceTraitImpl<T>: GetTraceDescriptor,
    {
        VisitorBase::trace_raw_for_testing(self.base.base.p(), t);
    }

    #[inline]
    pub unsafe fn trace_for_testing_g_ced_mixin(&self, t: Ptr<GCedMixin>) {
        VisitorBase::trace_raw_for_testing_g_ced_mixin(self.base.base.p(), t);
    }

    #[inline]
    pub unsafe fn visit(&self, t: Ptr<rt::c_void>, desc: TraceDescriptor) {
        rt::known(desc.callback)(self.base.base.p().raw(), desc.base_object_payload.raw());
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DispatchingVisitorVtable {
    pub destroy: unsafe fn(*mut DispatchingVisitor),
    pub delete: unsafe fn(*mut DispatchingVisitor),
    pub register_weak_callback: unsafe fn(
        *mut DispatchingVisitor,
        Option<unsafe fn(*const LivenessBroker, *const rt::c_void)>,
        *const rt::c_void,
    ),
    pub defer_trace_to_mutator_thread_if_concurrent: unsafe fn(
        *mut DispatchingVisitor,
        *const rt::c_void,
        Option<unsafe fn(*mut Visitor, *const rt::c_void)>,
        usize,
    ) -> bool,
    pub is_concurrent: unsafe fn(*const DispatchingVisitor) -> bool,
    pub visit: unsafe fn(*mut DispatchingVisitor, *const rt::c_void, TraceDescriptor),
    pub visit_weak: unsafe fn(
        *mut DispatchingVisitor,
        *const rt::c_void,
        TraceDescriptor,
        Option<unsafe fn(*const LivenessBroker, *const rt::c_void)>,
        *const rt::c_void,
    ),
    pub visit_ephemeron: unsafe fn(*mut DispatchingVisitor, *const rt::c_void, *const rt::c_void, TraceDescriptor),
    pub visit_weak_container: unsafe fn(
        *mut DispatchingVisitor,
        *const rt::c_void,
        TraceDescriptor,
        TraceDescriptor,
        Option<unsafe fn(*const LivenessBroker, *const rt::c_void)>,
        *const rt::c_void,
    ),
    pub handle_movable_reference: unsafe fn(*mut DispatchingVisitor, *mut Ptr<rt::c_void>),
    pub visit_multiple_uncompressed_member: unsafe fn(
        *mut DispatchingVisitor,
        *const rt::c_void,
        usize,
        Option<unsafe fn(*const rt::c_void) -> TraceDescriptor>,
    ),
    pub visit_multiple_compressed_member: unsafe fn(
        *mut DispatchingVisitor,
        *const rt::c_void,
        usize,
        Option<unsafe fn(*const rt::c_void) -> TraceDescriptor>,
    ),
}

pub static DISPATCHING_VISITOR_VTABLE: rt::Const<(rt::VTable<DispatchingVisitorVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: DispatchingVisitorVtable {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            register_weak_callback: |p0, p1, p2| unsafe {
                Ptr::new(p0 as *mut Visitor).register_weak_callback(p1, Ptr::new(p2))
            },
            defer_trace_to_mutator_thread_if_concurrent: |p0, p1, p2, p3| unsafe {
                Ptr::new(p0 as *mut Visitor).defer_trace_to_mutator_thread_if_concurrent(Ptr::new(p1), p2, p3)
            },
            is_concurrent: |p0| unsafe { Ptr::new(p0 as *mut Visitor).is_concurrent() },
            visit: |p0, p1, p2| unsafe { (*p0).visit(Ptr::new(p1), p2) },
            visit_weak: |p0, p1, p2, p3, p4| unsafe {
                Ptr::new(p0 as *mut Visitor).visit_weak(Ptr::new(p1), p2, p3, Ptr::new(p4))
            },
            visit_ephemeron: |p0, p1, p2, p3| unsafe {
                Ptr::new(p0 as *mut Visitor).visit_ephemeron(Ptr::new(p1), Ptr::new(p2), p3)
            },
            visit_weak_container: |p0, p1, p2, p3, p4, p5| unsafe {
                Ptr::new(p0 as *mut Visitor).visit_weak_container(Ptr::new(p1), p2, p3, p4, Ptr::new(p5))
            },
            handle_movable_reference: |p0, p1| unsafe {
                Ptr::new(p0 as *mut Visitor).handle_movable_reference(Ptr::new(p1))
            },
            visit_multiple_uncompressed_member: |p0, p1, p2, p3| unsafe {
                Ptr::new(p0 as *mut Visitor).visit_multiple_uncompressed_member(Ptr::new(p1), p2, p3)
            },
            visit_multiple_compressed_member: |p0, p1, p2, p3| unsafe {
                Ptr::new(p0 as *mut Visitor).visit_multiple_compressed_member(Ptr::new(p1), p2, p3)
            },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CheckingVisitor {
    pub base: DispatchingVisitor,
    pub object: Ptr<rt::c_void>,
    pub payload: Ptr<rt::c_void>,
}

rt::derives!(CheckingVisitor, base: DispatchingVisitor);

impl CheckingVisitor {
    #[inline]
    pub unsafe fn destroy(&self) { DispatchingVisitor::destroy(self); }

    #[inline]
    pub unsafe fn new(object: Ptr<rt::c_void>) -> Self {
        let mut this = Self { base: DispatchingVisitor::new(), object, payload: object };
        *this.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(CHECKING_VISITOR_VTABLE));
        this
    }

    #[inline]
    pub unsafe fn with_payload(object: Ptr<rt::c_void>, payload: Ptr<rt::c_void>) -> Self {
        let mut this = Self { base: DispatchingVisitor::new(), object, payload };
        *this.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(CHECKING_VISITOR_VTABLE));
        this
    }

    #[inline]
    pub unsafe fn visit(&self, t: Ptr<rt::c_void>, desc: TraceDescriptor) {
        {
            rt::object!(AssertionResult, mut gtest_ar = EqHelper::compare_void_void(c"object_".p(), c"t".p(), self.object.p(), t.p()));
            if !gtest_ar.to_bool() {
                rt::object!(t_2 = Message::construct());
                rt::object!(
                    t_3 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/heap/cppgc/visitor-unittest.cc".p(),
                        165,
                        gtest_ar.failure_message()
                    )
                );
                t_3.assign(t_2);
            }
        }
        {
            rt::object!(AssertionResult, mut gtest_ar = EqHelper::compare_void_void(c"payload_".p(), c"desc.base_object_payload".p(), self.payload.p(), desc.base_object_payload.p()));
            if !gtest_ar.to_bool() {
                rt::object!(t_2 = Message::construct());
                rt::object!(
                    t_3 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/heap/cppgc/visitor-unittest.cc".p(),
                        166,
                        gtest_ar.failure_message()
                    )
                );
                t_3.assign(t_2);
            }
        }
        rt::known(desc.callback)(self.base.base.base.p().raw(), desc.base_object_payload.raw());
    }

    #[inline]
    pub unsafe fn visit_weak(
        &self,
        t: Ptr<rt::c_void>,
        desc: TraceDescriptor,
        callback: Option<unsafe fn(*const LivenessBroker, *const rt::c_void)>,
        weak_member: Ptr<rt::c_void>,
    ) {
        {
            rt::object!(AssertionResult, mut gtest_ar = EqHelper::compare_void_void(c"object_".p(), c"t".p(), self.object.p(), t.p()));
            if !gtest_ar.to_bool() {
                rt::object!(t_2 = Message::construct());
                rt::object!(
                    t_3 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/heap/cppgc/visitor-unittest.cc".p(),
                        172,
                        gtest_ar.failure_message()
                    )
                );
                t_3.assign(t_2);
            }
        }
        {
            rt::object!(AssertionResult, mut gtest_ar = EqHelper::compare_void_void(c"payload_".p(), c"desc.base_object_payload".p(), self.payload.p(), desc.base_object_payload.p()));
            if !gtest_ar.to_bool() {
                rt::object!(t_2 = Message::construct());
                rt::object!(
                    t_3 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/heap/cppgc/visitor-unittest.cc".p(),
                        173,
                        gtest_ar.failure_message()
                    )
                );
                t_3.assign(t_2);
            }
        }
        let broker = LivenessBrokerFactory::create();
        rt::known(callback)(broker.p().raw(), weak_member.raw());
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CheckingVisitorVtable {
    pub destroy: unsafe fn(*mut CheckingVisitor),
    pub delete: unsafe fn(*mut CheckingVisitor),
    pub register_weak_callback:
        unsafe fn(*mut CheckingVisitor, Option<unsafe fn(*const LivenessBroker, *const rt::c_void)>, *const rt::c_void),
    pub defer_trace_to_mutator_thread_if_concurrent: unsafe fn(
        *mut CheckingVisitor,
        *const rt::c_void,
        Option<unsafe fn(*mut Visitor, *const rt::c_void)>,
        usize,
    ) -> bool,
    pub is_concurrent: unsafe fn(*const CheckingVisitor) -> bool,
    pub visit: unsafe fn(*mut CheckingVisitor, *const rt::c_void, TraceDescriptor),
    pub visit_weak: unsafe fn(
        *mut CheckingVisitor,
        *const rt::c_void,
        TraceDescriptor,
        Option<unsafe fn(*const LivenessBroker, *const rt::c_void)>,
        *const rt::c_void,
    ),
    pub visit_ephemeron: unsafe fn(*mut CheckingVisitor, *const rt::c_void, *const rt::c_void, TraceDescriptor),
    pub visit_weak_container: unsafe fn(
        *mut CheckingVisitor,
        *const rt::c_void,
        TraceDescriptor,
        TraceDescriptor,
        Option<unsafe fn(*const LivenessBroker, *const rt::c_void)>,
        *const rt::c_void,
    ),
    pub handle_movable_reference: unsafe fn(*mut CheckingVisitor, *mut Ptr<rt::c_void>),
    pub visit_multiple_uncompressed_member: unsafe fn(
        *mut CheckingVisitor,
        *const rt::c_void,
        usize,
        Option<unsafe fn(*const rt::c_void) -> TraceDescriptor>,
    ),
    pub visit_multiple_compressed_member: unsafe fn(
        *mut CheckingVisitor,
        *const rt::c_void,
        usize,
        Option<unsafe fn(*const rt::c_void) -> TraceDescriptor>,
    ),
}

pub static CHECKING_VISITOR_VTABLE: rt::Const<(rt::VTable<CheckingVisitorVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: CheckingVisitorVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        register_weak_callback: |p0, p1, p2| unsafe {
            Ptr::new(p0 as *mut Visitor).register_weak_callback(p1, Ptr::new(p2))
        },
        defer_trace_to_mutator_thread_if_concurrent: |p0, p1, p2, p3| unsafe {
            Ptr::new(p0 as *mut Visitor).defer_trace_to_mutator_thread_if_concurrent(Ptr::new(p1), p2, p3)
        },
        is_concurrent: |p0| unsafe { Ptr::new(p0 as *mut Visitor).is_concurrent() },
        visit: |p0, p1, p2| unsafe { (*p0).visit(Ptr::new(p1), p2) },
        visit_weak: |p0, p1, p2, p3, p4| unsafe { (*p0).visit_weak(Ptr::new(p1), p2, p3, Ptr::new(p4)) },
        visit_ephemeron: |p0, p1, p2, p3| unsafe {
            Ptr::new(p0 as *mut Visitor).visit_ephemeron(Ptr::new(p1), Ptr::new(p2), p3)
        },
        visit_weak_container: |p0, p1, p2, p3, p4, p5| unsafe {
            Ptr::new(p0 as *mut Visitor).visit_weak_container(Ptr::new(p1), p2, p3, p4, Ptr::new(p5))
        },
        handle_movable_reference: |p0, p1| unsafe {
            Ptr::new(p0 as *mut Visitor).handle_movable_reference(Ptr::new(p1))
        },
        visit_multiple_uncompressed_member: |p0, p1, p2, p3| unsafe {
            Ptr::new(p0 as *mut Visitor).visit_multiple_uncompressed_member(Ptr::new(p1), p2, p3)
        },
        visit_multiple_compressed_member: |p0, p1, p2, p3| unsafe {
            Ptr::new(p0 as *mut Visitor).visit_multiple_compressed_member(Ptr::new(p1), p2, p3)
        },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct VisitorTestDispatchTraceGCedTest {
    pub base: VisitorTest,
}

rt::derives!(VisitorTestDispatchTraceGCedTest, base: VisitorTest);

impl VisitorTestDispatchTraceGCedTest {
    pub unsafe fn test_body(&self) {
        let gced = make_garbage_collected::<GCed>(self.get_allocation_handle());
        let visitor = CheckingVisitor::new(gced.cast());
        expect_eq!(
            Ptr::to(&mut 0),
            TRACE_CALLCOUNT.p(),
            u32,
            usize,
            c"0u",
            c"GCed::trace_callcount",
            c"../../test/unittests/heap/cppgc/visitor-unittest.cc",
            188
        );
        visitor.trace_for_testing::<GCed>(gced);
        expect_eq_2!(
            Ptr::to(&mut 1),
            TRACE_CALLCOUNT.p(),
            u32,
            usize,
            c"1u",
            c"GCed::trace_callcount",
            c"../../test/unittests/heap/cppgc/visitor-unittest.cc",
            190
        );
    }
}

pub static VISITOR_TEST_DISPATCH_TRACE_G_CED_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_visitor_test_dispatch_trace_g_ced_test_test_info() {
    *VISITOR_TEST_DISPATCH_TRACE_G_CED_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"VisitorTest".p(), rt::zeroed!(allocator<i8>))).0),
            c"DispatchTraceGCed".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/heap/cppgc/visitor-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    185,
                ))
                .0,
            ),
            get_type_id_visitor_test(),
            SuiteApiResolver::<VisitorTest>::get_set_up_case_or_suite_str(
                c"../../test/unittests/heap/cppgc/visitor-unittest.cc".p(),
                185,
            ),
            SuiteApiResolver::<VisitorTest>::get_tear_down_case_or_suite_str(
                c"../../test/unittests/heap/cppgc/visitor-unittest.cc".p(),
                185,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrVisitorTestDispatchTraceGCedTest>(
                    TestFactoryImpl::<VisitorTestDispatchTraceGCedTest>::new_visitor_test_dispatch_trace_g_ced_test(),
                ))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

impl VisitorTestDispatchTraceGCedTest {
    #[inline]
    pub unsafe fn construct(&self) {
        VisitorTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(VISITOR_TEST_DISPATCH_TRACE_G_CED_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { VisitorTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct VisitorTestDispatchTraceGCedTestVtable {
    pub destroy: unsafe fn(*mut VisitorTestDispatchTraceGCedTest),
    pub delete: unsafe fn(*mut VisitorTestDispatchTraceGCedTest),
    pub set_up: unsafe fn(*mut VisitorTestDispatchTraceGCedTest),
    pub tear_down: unsafe fn(*mut VisitorTestDispatchTraceGCedTest),
    pub test_body: unsafe fn(*mut VisitorTestDispatchTraceGCedTest),
    pub setup: unsafe fn(*mut VisitorTestDispatchTraceGCedTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static VISITOR_TEST_DISPATCH_TRACE_G_CED_TEST_VTABLE: rt::Const<(
    rt::VTable<VisitorTestDispatchTraceGCedTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: VisitorTestDispatchTraceGCedTestVtable {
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
pub struct VisitorTestDispatchTraceGCedMixinTest {
    pub base: VisitorTest,
}

rt::derives!(VisitorTestDispatchTraceGCedMixinTest, base: VisitorTest);

impl VisitorTestDispatchTraceGCedMixinTest {
    pub unsafe fn test_body(&self) {
        let gced_mixin_app = make_garbage_collected::<GCedMixinApplication>(self.get_allocation_handle());
        let gced_mixin: Ptr<GCedMixin> =
            if gced_mixin_app.is_null() { Ptr::null() } else { gced_mixin_app.base_g_ced_mixin.p() };
        // Ensure that we indeed test dispatching an inner object.
        {
            rt::object!(AssertionResult, mut gtest_ar = cmp_helper_ne_void_void(c"static_cast<void*>(gced_mixin_app)".p(), c"static_cast<void*>(gced_mixin)".p(), Ptr::to(&mut gced_mixin_app.cast()), Ptr::to(&mut gced_mixin.cast())));
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/heap/cppgc/visitor-unittest.cc".p(),
                        198,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        let visitor = CheckingVisitor::with_payload(gced_mixin.cast(), gced_mixin_app.cast());
        expect_eq!(
            Ptr::to(&mut 0),
            TRACE_CALLCOUNT.p(),
            u32,
            usize,
            c"0u",
            c"GCed::trace_callcount",
            c"../../test/unittests/heap/cppgc/visitor-unittest.cc",
            200
        );
        visitor.trace_for_testing_g_ced_mixin(gced_mixin);
        expect_eq_2!(
            Ptr::to(&mut 1),
            TRACE_CALLCOUNT.p(),
            u32,
            usize,
            c"1u",
            c"GCed::trace_callcount",
            c"../../test/unittests/heap/cppgc/visitor-unittest.cc",
            202
        );
    }
}

pub static VISITOR_TEST_DISPATCH_TRACE_G_CED_MIXIN_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_visitor_test_dispatch_trace_g_ced_mixin_test_test_info() {
    *VISITOR_TEST_DISPATCH_TRACE_G_CED_MIXIN_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"VisitorTest".p(), rt::zeroed!(allocator<i8>))).0), c"DispatchTraceGCedMixin".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/heap/cppgc/visitor-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 193)).0), get_type_id_visitor_test(), SuiteApiResolver::<VisitorTest>::get_set_up_case_or_suite_str(c"../../test/unittests/heap/cppgc/visitor-unittest.cc".p(), 193), SuiteApiResolver::<VisitorTest>::get_tear_down_case_or_suite_str(c"../../test/unittests/heap/cppgc/visitor-unittest.cc".p(), 193), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrVisitorTestDispatchTraceGCedMixinTest>(TestFactoryImpl::<VisitorTestDispatchTraceGCedMixinTest>::new_visitor_test_dispatch_trace_g_ced_mixin_test())).0).release().cast())
    };
}

impl VisitorTestDispatchTraceGCedMixinTest {
    #[inline]
    pub unsafe fn construct(&self) {
        VisitorTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(VISITOR_TEST_DISPATCH_TRACE_G_CED_MIXIN_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { VisitorTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct VisitorTestDispatchTraceGCedMixinTestVtable {
    pub destroy: unsafe fn(*mut VisitorTestDispatchTraceGCedMixinTest),
    pub delete: unsafe fn(*mut VisitorTestDispatchTraceGCedMixinTest),
    pub set_up: unsafe fn(*mut VisitorTestDispatchTraceGCedMixinTest),
    pub tear_down: unsafe fn(*mut VisitorTestDispatchTraceGCedMixinTest),
    pub test_body: unsafe fn(*mut VisitorTestDispatchTraceGCedMixinTest),
    pub setup: unsafe fn(*mut VisitorTestDispatchTraceGCedMixinTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static VISITOR_TEST_DISPATCH_TRACE_G_CED_MIXIN_TEST_VTABLE: rt::Const<(
    rt::VTable<VisitorTestDispatchTraceGCedMixinTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: VisitorTestDispatchTraceGCedMixinTestVtable {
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
pub struct VisitorTestDispatchTraceWeakGCedTest {
    pub base: VisitorTest,
}

rt::derives!(VisitorTestDispatchTraceWeakGCedTest, base: VisitorTest);

impl VisitorTestDispatchTraceWeakGCedTest {
    pub unsafe fn test_body(&self) {
        rt::local!(BasicMember<GCed, WeakMemberTag, DijkstraWriteBarrierPolicy>, ref_ = <BasicMember<GCed, WeakMemberTag, DijkstraWriteBarrierPolicy>>::construct(make_garbage_collected::<GCed>(self.get_allocation_handle())));
        let visitor = CheckingVisitor::with_payload(ref_.to_ptr().cast(), ref_.to_ptr().cast());
        visitor.trace_g_ced_4(ref_);
        // No marking, so reference should be cleared.
        rt::object!(AssertionResult, mut gtest_ar = EqHelper::compare_ptrrtcvoid::<GCed>(c"nullptr".p(), c"ref.Get()".p(), Ptr::null(), ref_.get()));
        if !gtest_ar.to_bool() {
            rt::object!(t = Message::construct());
            rt::object!(
                t_2 = AssertHelper::construct(
                    TestPartResultType::NonFatalFailure,
                    c"../../test/unittests/heap/cppgc/visitor-unittest.cc".p(),
                    210,
                    gtest_ar.failure_message()
                )
            );
            t_2.assign(t);
        }
    }
}

pub static VISITOR_TEST_DISPATCH_TRACE_WEAK_G_CED_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_visitor_test_dispatch_trace_weak_g_ced_test_test_info() {
    *VISITOR_TEST_DISPATCH_TRACE_WEAK_G_CED_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"VisitorTest".p(), rt::zeroed!(allocator<i8>))).0), c"DispatchTraceWeakGCed".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/heap/cppgc/visitor-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 205)).0), get_type_id_visitor_test(), SuiteApiResolver::<VisitorTest>::get_set_up_case_or_suite_str(c"../../test/unittests/heap/cppgc/visitor-unittest.cc".p(), 205), SuiteApiResolver::<VisitorTest>::get_tear_down_case_or_suite_str(c"../../test/unittests/heap/cppgc/visitor-unittest.cc".p(), 205), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrVisitorTestDispatchTraceWeakGCedTest>(TestFactoryImpl::<VisitorTestDispatchTraceWeakGCedTest>::new_visitor_test_dispatch_trace_weak_g_ced_test())).0).release().cast())
    };
}

impl VisitorTestDispatchTraceWeakGCedTest {
    #[inline]
    pub unsafe fn construct(&self) {
        VisitorTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(VISITOR_TEST_DISPATCH_TRACE_WEAK_G_CED_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { VisitorTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct VisitorTestDispatchTraceWeakGCedTestVtable {
    pub destroy: unsafe fn(*mut VisitorTestDispatchTraceWeakGCedTest),
    pub delete: unsafe fn(*mut VisitorTestDispatchTraceWeakGCedTest),
    pub set_up: unsafe fn(*mut VisitorTestDispatchTraceWeakGCedTest),
    pub tear_down: unsafe fn(*mut VisitorTestDispatchTraceWeakGCedTest),
    pub test_body: unsafe fn(*mut VisitorTestDispatchTraceWeakGCedTest),
    pub setup: unsafe fn(*mut VisitorTestDispatchTraceWeakGCedTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static VISITOR_TEST_DISPATCH_TRACE_WEAK_G_CED_TEST_VTABLE: rt::Const<(
    rt::VTable<VisitorTestDispatchTraceWeakGCedTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: VisitorTestDispatchTraceWeakGCedTestVtable {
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
pub struct VisitorTestDispatchTraceWeakGCedMixinTest {
    pub base: VisitorTest,
}

rt::derives!(VisitorTestDispatchTraceWeakGCedMixinTest, base: VisitorTest);

impl VisitorTestDispatchTraceWeakGCedMixinTest {
    pub unsafe fn test_body(&self) {
        let gced_mixin_app = make_garbage_collected::<GCedMixinApplication>(self.get_allocation_handle());
        let gced_mixin: Ptr<GCedMixin> =
            if gced_mixin_app.is_null() { Ptr::null() } else { gced_mixin_app.base_g_ced_mixin.p() };
        // Ensure that we indeed test dispatching an inner object.
        {
            rt::object!(AssertionResult, mut gtest_ar = cmp_helper_ne_void_void(c"static_cast<void*>(gced_mixin_app)".p(), c"static_cast<void*>(gced_mixin)".p(), Ptr::to(&mut gced_mixin_app.cast()), Ptr::to(&mut gced_mixin.cast())));
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/heap/cppgc/visitor-unittest.cc".p(),
                        218,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        rt::local!(BasicMember<GCedMixin, WeakMemberTag, DijkstraWriteBarrierPolicy>, ref_ = <BasicMember<GCedMixin, WeakMemberTag, DijkstraWriteBarrierPolicy>>::construct(gced_mixin));
        let visitor = CheckingVisitor::with_payload(gced_mixin.cast(), gced_mixin_app.cast());
        visitor.trace_g_ced_mixin(ref_);
        // No marking, so reference should be cleared.
        rt::object!(AssertionResult, mut gtest_ar = EqHelper::compare_ptrrtcvoid::<GCedMixin>(c"nullptr".p(), c"ref.Get()".p(), Ptr::null(), ref_.get()));
        if !gtest_ar.to_bool() {
            rt::object!(t = Message::construct());
            rt::object!(
                t_2 = AssertHelper::construct(
                    TestPartResultType::NonFatalFailure,
                    c"../../test/unittests/heap/cppgc/visitor-unittest.cc".p(),
                    223,
                    gtest_ar.failure_message()
                )
            );
            t_2.assign(t);
        }
    }
}

pub static VISITOR_TEST_DISPATCH_TRACE_WEAK_G_CED_MIXIN_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_visitor_test_dispatch_trace_weak_g_ced_mixin_test_test_info() {
    *VISITOR_TEST_DISPATCH_TRACE_WEAK_G_CED_MIXIN_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"VisitorTest".p(), rt::zeroed!(allocator<i8>))).0), c"DispatchTraceWeakGCedMixin".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/heap/cppgc/visitor-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 213)).0), get_type_id_visitor_test(), SuiteApiResolver::<VisitorTest>::get_set_up_case_or_suite_str(c"../../test/unittests/heap/cppgc/visitor-unittest.cc".p(), 213), SuiteApiResolver::<VisitorTest>::get_tear_down_case_or_suite_str(c"../../test/unittests/heap/cppgc/visitor-unittest.cc".p(), 213), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrVisitorTestDispatchTraceWeakGCedMixinTest>(TestFactoryImpl::<VisitorTestDispatchTraceWeakGCedMixinTest>::new_visitor_test_dispatch_trace_weak_g_ced_mixin_test())).0).release().cast())
    };
}

impl VisitorTestDispatchTraceWeakGCedMixinTest {
    #[inline]
    pub unsafe fn construct(&self) {
        VisitorTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(VISITOR_TEST_DISPATCH_TRACE_WEAK_G_CED_MIXIN_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { VisitorTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct VisitorTestDispatchTraceWeakGCedMixinTestVtable {
    pub destroy: unsafe fn(*mut VisitorTestDispatchTraceWeakGCedMixinTest),
    pub delete: unsafe fn(*mut VisitorTestDispatchTraceWeakGCedMixinTest),
    pub set_up: unsafe fn(*mut VisitorTestDispatchTraceWeakGCedMixinTest),
    pub tear_down: unsafe fn(*mut VisitorTestDispatchTraceWeakGCedMixinTest),
    pub test_body: unsafe fn(*mut VisitorTestDispatchTraceWeakGCedMixinTest),
    pub setup: unsafe fn(*mut VisitorTestDispatchTraceWeakGCedMixinTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static VISITOR_TEST_DISPATCH_TRACE_WEAK_G_CED_MIXIN_TEST_VTABLE: rt::Const<(
    rt::VTable<VisitorTestDispatchTraceWeakGCedMixinTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: VisitorTestDispatchTraceWeakGCedMixinTestVtable {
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
pub struct WeakCallbackVisitor {
    pub base: VisitorBase,
}

rt::derives!(WeakCallbackVisitor, base: VisitorBase);

impl WeakCallbackVisitor {
    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self { base: VisitorBase::new() };
        this.vptr = Ptr::new(rt::table!(WEAK_CALLBACK_VISITOR_VTABLE));
        this
    }

    #[inline]
    pub unsafe fn destroy(&self) { VisitorBase::destroy(self); }

    #[inline]
    pub unsafe fn register_weak_callback(
        &self,
        callback: Option<unsafe fn(*const LivenessBroker, *const rt::c_void)>,
        param: Ptr<rt::c_void>,
    ) {
        let broker = LivenessBrokerFactory::create();
        rt::known(callback)(broker.p().raw(), param.raw());
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WeakCallbackVisitorVtable {
    pub destroy: unsafe fn(*mut WeakCallbackVisitor),
    pub delete: unsafe fn(*mut WeakCallbackVisitor),
    pub register_weak_callback: unsafe fn(
        *mut WeakCallbackVisitor,
        Option<unsafe fn(*const LivenessBroker, *const rt::c_void)>,
        *const rt::c_void,
    ),
    pub defer_trace_to_mutator_thread_if_concurrent: unsafe fn(
        *mut WeakCallbackVisitor,
        *const rt::c_void,
        Option<unsafe fn(*mut Visitor, *const rt::c_void)>,
        usize,
    ) -> bool,
    pub is_concurrent: unsafe fn(*const WeakCallbackVisitor) -> bool,
    pub visit: unsafe fn(*mut WeakCallbackVisitor, *const rt::c_void, TraceDescriptor),
    pub visit_weak: unsafe fn(
        *mut WeakCallbackVisitor,
        *const rt::c_void,
        TraceDescriptor,
        Option<unsafe fn(*const LivenessBroker, *const rt::c_void)>,
        *const rt::c_void,
    ),
    pub visit_ephemeron: unsafe fn(*mut WeakCallbackVisitor, *const rt::c_void, *const rt::c_void, TraceDescriptor),
    pub visit_weak_container: unsafe fn(
        *mut WeakCallbackVisitor,
        *const rt::c_void,
        TraceDescriptor,
        TraceDescriptor,
        Option<unsafe fn(*const LivenessBroker, *const rt::c_void)>,
        *const rt::c_void,
    ),
    pub handle_movable_reference: unsafe fn(*mut WeakCallbackVisitor, *mut Ptr<rt::c_void>),
    pub visit_multiple_uncompressed_member: unsafe fn(
        *mut WeakCallbackVisitor,
        *const rt::c_void,
        usize,
        Option<unsafe fn(*const rt::c_void) -> TraceDescriptor>,
    ),
    pub visit_multiple_compressed_member: unsafe fn(
        *mut WeakCallbackVisitor,
        *const rt::c_void,
        usize,
        Option<unsafe fn(*const rt::c_void) -> TraceDescriptor>,
    ),
}

pub static WEAK_CALLBACK_VISITOR_VTABLE: rt::Const<(rt::VTable<WeakCallbackVisitorVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: WeakCallbackVisitorVtable {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            register_weak_callback: |p0, p1, p2| unsafe { (*p0).register_weak_callback(p1, Ptr::new(p2)) },
            defer_trace_to_mutator_thread_if_concurrent: |p0, p1, p2, p3| unsafe {
                Ptr::new(p0 as *mut Visitor).defer_trace_to_mutator_thread_if_concurrent(Ptr::new(p1), p2, p3)
            },
            is_concurrent: |p0| unsafe { Ptr::new(p0 as *mut Visitor).is_concurrent() },
            visit: |p0, p1, p2| unsafe { Ptr::new(p0 as *mut Visitor).visit(Ptr::new(p1), p2) },
            visit_weak: |p0, p1, p2, p3, p4| unsafe {
                Ptr::new(p0 as *mut Visitor).visit_weak(Ptr::new(p1), p2, p3, Ptr::new(p4))
            },
            visit_ephemeron: |p0, p1, p2, p3| unsafe {
                Ptr::new(p0 as *mut Visitor).visit_ephemeron(Ptr::new(p1), Ptr::new(p2), p3)
            },
            visit_weak_container: |p0, p1, p2, p3, p4, p5| unsafe {
                Ptr::new(p0 as *mut Visitor).visit_weak_container(Ptr::new(p1), p2, p3, p4, Ptr::new(p5))
            },
            handle_movable_reference: |p0, p1| unsafe {
                Ptr::new(p0 as *mut Visitor).handle_movable_reference(Ptr::new(p1))
            },
            visit_multiple_uncompressed_member: |p0, p1, p2, p3| unsafe {
                Ptr::new(p0 as *mut Visitor).visit_multiple_uncompressed_member(Ptr::new(p1), p2, p3)
            },
            visit_multiple_compressed_member: |p0, p1, p2, p3| unsafe {
                Ptr::new(p0 as *mut Visitor).visit_multiple_compressed_member(Ptr::new(p1), p2, p3)
            },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WeakCallbackDispatcher {
    pub _empty: u8,
}

impl WeakCallbackDispatcher {
    #[inline]
    pub unsafe fn setup(expected_param: Ptr<rt::c_void>) {
        *CALLBACK_CALLCOUNT.p().m() = 0;
        *CALLBACK_PARAM.p().m() = expected_param;
    }

    #[inline]
    pub unsafe fn call(broker: LivenessBroker, param: Ptr<rt::c_void>) {
        {
            rt::object!(AssertionResult, mut gtest_ar = EqHelper::compare_void_void(c"callback_param".p(), c"param".p(), CALLBACK_PARAM.p(), param.p()));
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/heap/cppgc/visitor-unittest.cc".p(),
                        246,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        *CALLBACK_CALLCOUNT.p().m() = (*CALLBACK_CALLCOUNT.p()).wrapping_add(1);
    }

    pub unsafe fn call_plain(p0: *const LivenessBroker, p1: *const rt::c_void) { Self::call(*p0, Ptr::new(p1)) }
}

pub static CALLBACK_CALLCOUNT: rt::Global<usize> = rt::Global::zeroed();

pub static CALLBACK_PARAM: rt::Global<Ptr<rt::c_void>> = rt::Global::zeroed();

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GCedWithCustomWeakCallback {
    pub _empty: u8,
}

impl GCedWithCustomWeakCallback {
    #[inline]
    pub unsafe fn custom_weak_callback_method(&self, broker: LivenessBroker) {
        WeakCallbackDispatcher::call(broker, self.p().cast());
    }

    #[inline]
    pub unsafe fn trace(&self, visitor: Ptr<Visitor>) {
        visitor.register_weak_callback_method_g_ced_with_custom_weak_callback(self.p());
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct VisitorTestDispatchRegisterWeakCallbackTest {
    pub base: VisitorTest,
}

rt::derives!(VisitorTestDispatchRegisterWeakCallbackTest, base: VisitorTest);

impl VisitorTestDispatchRegisterWeakCallbackTest {
    pub unsafe fn test_body(&self) {
        let mut visitor = WeakCallbackVisitor::new();
        WeakCallbackDispatcher::setup(visitor.p().cast());
        expect_eq!(
            Ptr::to(&mut 0),
            CALLBACK_CALLCOUNT.p(),
            u32,
            usize,
            c"0u",
            c"WeakCallbackDispatcher::callback_callcount",
            c"../../test/unittests/heap/cppgc/visitor-unittest.cc",
            273
        );
        visitor.register_weak_callback(Some(WeakCallbackDispatcher::call_plain), visitor.p().cast());
        expect_eq_2!(
            Ptr::to(&mut 1),
            CALLBACK_CALLCOUNT.p(),
            u32,
            usize,
            c"1u",
            c"WeakCallbackDispatcher::callback_callcount",
            c"../../test/unittests/heap/cppgc/visitor-unittest.cc",
            275
        );
    }
}

pub static VISITOR_TEST_DISPATCH_REGISTER_WEAK_CALLBACK_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_visitor_test_dispatch_register_weak_callback_test_test_info() {
    *VISITOR_TEST_DISPATCH_REGISTER_WEAK_CALLBACK_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"VisitorTest".p(), rt::zeroed!(allocator<i8>))).0), c"DispatchRegisterWeakCallback".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/heap/cppgc/visitor-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 270)).0), get_type_id_visitor_test(), SuiteApiResolver::<VisitorTest>::get_set_up_case_or_suite_str(c"../../test/unittests/heap/cppgc/visitor-unittest.cc".p(), 270), SuiteApiResolver::<VisitorTest>::get_tear_down_case_or_suite_str(c"../../test/unittests/heap/cppgc/visitor-unittest.cc".p(), 270), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrVisitorTestDispatchRegisterWeakCallbackTest>(TestFactoryImpl::<VisitorTestDispatchRegisterWeakCallbackTest>::new_visitor_test_dispatch_register_weak_callback_test())).0).release().cast())
    };
}

impl VisitorTestDispatchRegisterWeakCallbackTest {
    #[inline]
    pub unsafe fn construct(&self) {
        VisitorTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(VISITOR_TEST_DISPATCH_REGISTER_WEAK_CALLBACK_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { VisitorTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct VisitorTestDispatchRegisterWeakCallbackTestVtable {
    pub destroy: unsafe fn(*mut VisitorTestDispatchRegisterWeakCallbackTest),
    pub delete: unsafe fn(*mut VisitorTestDispatchRegisterWeakCallbackTest),
    pub set_up: unsafe fn(*mut VisitorTestDispatchRegisterWeakCallbackTest),
    pub tear_down: unsafe fn(*mut VisitorTestDispatchRegisterWeakCallbackTest),
    pub test_body: unsafe fn(*mut VisitorTestDispatchRegisterWeakCallbackTest),
    pub setup: unsafe fn(*mut VisitorTestDispatchRegisterWeakCallbackTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static VISITOR_TEST_DISPATCH_REGISTER_WEAK_CALLBACK_TEST_VTABLE: rt::Const<(
    rt::VTable<VisitorTestDispatchRegisterWeakCallbackTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: VisitorTestDispatchRegisterWeakCallbackTestVtable {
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
pub struct VisitorTestDispatchRegisterWeakCallbackMethodTest {
    pub base: VisitorTest,
}

rt::derives!(VisitorTestDispatchRegisterWeakCallbackMethodTest, base: VisitorTest);

impl VisitorTestDispatchRegisterWeakCallbackMethodTest {
    pub unsafe fn test_body(&self) {
        let mut visitor = WeakCallbackVisitor::new();
        let gced = make_garbage_collected::<GCedWithCustomWeakCallback>(self.get_allocation_handle());
        WeakCallbackDispatcher::setup(gced.cast());
        expect_eq!(
            Ptr::to(&mut 0),
            CALLBACK_CALLCOUNT.p(),
            u32,
            usize,
            c"0u",
            c"WeakCallbackDispatcher::callback_callcount",
            c"../../test/unittests/heap/cppgc/visitor-unittest.cc",
            283
        );
        gced.trace(visitor.base.base.p());
        expect_eq_2!(
            Ptr::to(&mut 1),
            CALLBACK_CALLCOUNT.p(),
            u32,
            usize,
            c"1u",
            c"WeakCallbackDispatcher::callback_callcount",
            c"../../test/unittests/heap/cppgc/visitor-unittest.cc",
            285
        );
    }
}

pub static VISITOR_TEST_DISPATCH_REGISTER_WEAK_CALLBACK_METHOD_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_visitor_test_dispatch_register_weak_callback_method_test_test_info() {
    *VISITOR_TEST_DISPATCH_REGISTER_WEAK_CALLBACK_METHOD_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"VisitorTest".p(), rt::zeroed!(allocator<i8>))).0), c"DispatchRegisterWeakCallbackMethod".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/heap/cppgc/visitor-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 278)).0), get_type_id_visitor_test(), SuiteApiResolver::<VisitorTest>::get_set_up_case_or_suite_str(c"../../test/unittests/heap/cppgc/visitor-unittest.cc".p(), 278), SuiteApiResolver::<VisitorTest>::get_tear_down_case_or_suite_str(c"../../test/unittests/heap/cppgc/visitor-unittest.cc".p(), 278), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrVisitorTestDispatchRegisterWeakCallbackMethodTest>(TestFactoryImpl::<VisitorTestDispatchRegisterWeakCallbackMethodTest>::new_visitor_test_dispatch_register_weak_callback_method_test())).0).release().cast())
    };
}

impl VisitorTestDispatchRegisterWeakCallbackMethodTest {
    #[inline]
    pub unsafe fn construct(&self) {
        VisitorTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(VISITOR_TEST_DISPATCH_REGISTER_WEAK_CALLBACK_METHOD_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { VisitorTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct VisitorTestDispatchRegisterWeakCallbackMethodTestVtable {
    pub destroy: unsafe fn(*mut VisitorTestDispatchRegisterWeakCallbackMethodTest),
    pub delete: unsafe fn(*mut VisitorTestDispatchRegisterWeakCallbackMethodTest),
    pub set_up: unsafe fn(*mut VisitorTestDispatchRegisterWeakCallbackMethodTest),
    pub tear_down: unsafe fn(*mut VisitorTestDispatchRegisterWeakCallbackMethodTest),
    pub test_body: unsafe fn(*mut VisitorTestDispatchRegisterWeakCallbackMethodTest),
    pub setup: unsafe fn(*mut VisitorTestDispatchRegisterWeakCallbackMethodTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static VISITOR_TEST_DISPATCH_REGISTER_WEAK_CALLBACK_METHOD_TEST_VTABLE: rt::Const<(
    rt::VTable<VisitorTestDispatchRegisterWeakCallbackMethodTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: VisitorTestDispatchRegisterWeakCallbackMethodTestVtable {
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
pub struct Composite {
    pub _empty: u8,
}

impl Composite {
    pub const EXPECTED_TRACE_COUNT: usize = 1;

    #[inline]
    pub unsafe fn trace_count() -> usize { *COMPOSITE_CALLBACK_CALLCOUNT.p() }

    #[inline]
    pub unsafe fn new() -> Self {
        let this = Self { _empty: 0 };
        *COMPOSITE_CALLBACK_CALLCOUNT.p().m() = 0;
        this
    }

    #[inline]
    pub unsafe fn trace(self, visitor: Ptr<Visitor>) {
        *COMPOSITE_CALLBACK_CALLCOUNT.p().m() = (*COMPOSITE_CALLBACK_CALLCOUNT.p()).wrapping_add(1);
    }
}

pub static COMPOSITE_CALLBACK_CALLCOUNT: rt::Global<usize> = rt::Global::zeroed();

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GCedWithComposite {
    pub composite: Composite,
}

impl GCedWithComposite {
    #[inline]
    pub unsafe fn new() -> Self { Self { composite: Composite::new() } }
}

rt::forward!(GCedWithComposite as New: new() -> Self = Self::new);

impl GCedWithComposite {
    pub const EXPECTED_TRACE_COUNT: usize = Composite::EXPECTED_TRACE_COUNT;
}

pub static EXPECTED_TRACE_COUNT_STATIC: rt::Const<usize> = rt::Const::new(GCedWithComposite::EXPECTED_TRACE_COUNT);

impl GCedWithComposite {
    #[inline]
    pub unsafe fn trace_count() -> usize { Composite::trace_count() }

    #[inline]
    pub unsafe fn trace(&self, visitor: Ptr<Visitor>) {
        visitor.trace_object::<_, TraceTraitBase<Composite>>(self.composite.p());
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct VirtualBase {
    pub vptr: Ptr<rt::Table>,
}

impl VirtualBase {
    #[inline]
    pub unsafe fn new() -> Self { Self { vptr: Ptr::new(rt::table!(VIRTUAL_BASE_VTABLE)) } }

    #[inline]
    pub unsafe fn destroy(&self) {}
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct VirtualBaseVtable {
    pub destroy: unsafe fn(*mut VirtualBase),
    pub delete: unsafe fn(*mut VirtualBase),
    pub get_callback_count: unsafe fn(*const VirtualBase) -> usize,
}

pub static VIRTUAL_BASE_VTABLE: rt::Const<(rt::VTable<VirtualBaseVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: VirtualBaseVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        get_callback_count: |p0| rt::pure_virtual(),
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CompositeWithVtable {
    pub base: VirtualBase,
}

rt::derives!(CompositeWithVtable, base: VirtualBase);

impl CompositeWithVtable {
    pub const EXPECTED_TRACE_COUNT: usize = 1;

    #[inline]
    pub unsafe fn trace_count() -> usize { *COMPOSITE_WITH_VTABLE_CALLBACK_CALLCOUNT.p() }

    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self { base: VirtualBase::new() };
        this.vptr = Ptr::new(rt::table!(COMPOSITE_WITH_VTABLE_VTABLE));
        *COMPOSITE_WITH_VTABLE_CALLBACK_CALLCOUNT.p().m() = 0;
        this
    }

    #[inline]
    pub unsafe fn destroy(&self) { VirtualBase::destroy(self); }

    #[inline]
    pub unsafe fn trace(&self, visitor: Ptr<Visitor>) {
        *COMPOSITE_WITH_VTABLE_CALLBACK_CALLCOUNT.p().m() =
            (*COMPOSITE_WITH_VTABLE_CALLBACK_CALLCOUNT.p()).wrapping_add(1);
    }

    #[inline]
    pub unsafe fn get_callback_count(&self) -> usize { *COMPOSITE_WITH_VTABLE_CALLBACK_CALLCOUNT.p() }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CompositeWithVtableVtable {
    pub destroy: unsafe fn(*mut CompositeWithVtable),
    pub delete: unsafe fn(*mut CompositeWithVtable),
    pub get_callback_count: unsafe fn(*const CompositeWithVtable) -> usize,
}

pub static COMPOSITE_WITH_VTABLE_VTABLE: rt::Const<(rt::VTable<CompositeWithVtableVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: CompositeWithVtableVtable {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            get_callback_count: |p0| unsafe { (*p0).get_callback_count() },
        },
    },));

pub static COMPOSITE_WITH_VTABLE_CALLBACK_CALLCOUNT: rt::Global<usize> = rt::Global::zeroed();

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GCedWithCompositeWithVtable {
    pub composite: CompositeWithVtable,
}

impl GCedWithCompositeWithVtable {
    #[inline]
    pub unsafe fn new() -> Self { Self { composite: CompositeWithVtable::new() } }
}

rt::forward!(GCedWithCompositeWithVtable as New: new() -> Self = Self::new);

impl GCedWithCompositeWithVtable {
    pub const EXPECTED_TRACE_COUNT: usize = 1;
}

pub static K_EXPECTED_TRACE_COUNT_STATIC: rt::Const<usize> =
    rt::Const::new(GCedWithCompositeWithVtable::EXPECTED_TRACE_COUNT);

impl GCedWithCompositeWithVtable {
    #[inline]
    pub unsafe fn trace_count() -> usize { *COMPOSITE_WITH_VTABLE_CALLBACK_CALLCOUNT.p() }

    #[inline]
    pub unsafe fn trace(&self, visitor: Ptr<Visitor>) {
        visitor.trace_object::<_, TraceTraitBase<CompositeWithVtable>>(self.composite.p());
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct VisitorTestDispatchToCompositeObjectTest {
    pub base: VisitorTest,
}

rt::derives!(VisitorTestDispatchToCompositeObjectTest, base: VisitorTest);

impl VisitorTestDispatchToCompositeObjectTest {
    pub unsafe fn test_body(&self) {
        let gced = make_garbage_collected::<GCedWithComposite>(self.get_allocation_handle());
        let visitor = CheckingVisitor::new(gced.cast());
        expect_eq!(
            Ptr::to(&mut 0),
            Ptr::to(&mut GCedWithComposite::trace_count()),
            u32,
            usize,
            c"0u",
            c"GCedWithComposite::TraceCount()",
            c"../../test/unittests/heap/cppgc/visitor-unittest.cc",
            348
        );
        visitor.trace_for_testing::<GCedWithComposite>(gced);
        expect_eq_2!(
            EXPECTED_TRACE_COUNT_STATIC.p(),
            Ptr::to(&mut GCedWithComposite::trace_count()),
            usize,
            usize,
            c"GCedWithComposite::kExpectedTraceCount",
            c"GCedWithComposite::TraceCount()",
            c"../../test/unittests/heap/cppgc/visitor-unittest.cc",
            351
        );
    }
}

pub static VISITOR_TEST_DISPATCH_TO_COMPOSITE_OBJECT_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_visitor_test_dispatch_to_composite_object_test_test_info() {
    *VISITOR_TEST_DISPATCH_TO_COMPOSITE_OBJECT_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"VisitorTest".p(), rt::zeroed!(allocator<i8>))).0), c"DispatchToCompositeObject".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/heap/cppgc/visitor-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 345)).0), get_type_id_visitor_test(), SuiteApiResolver::<VisitorTest>::get_set_up_case_or_suite_str(c"../../test/unittests/heap/cppgc/visitor-unittest.cc".p(), 345), SuiteApiResolver::<VisitorTest>::get_tear_down_case_or_suite_str(c"../../test/unittests/heap/cppgc/visitor-unittest.cc".p(), 345), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrVisitorTestDispatchToCompositeObjectTest>(TestFactoryImpl::<VisitorTestDispatchToCompositeObjectTest>::new_visitor_test_dispatch_to_composite_object_test())).0).release().cast())
    };
}

impl VisitorTestDispatchToCompositeObjectTest {
    #[inline]
    pub unsafe fn construct(&self) {
        VisitorTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(VISITOR_TEST_DISPATCH_TO_COMPOSITE_OBJECT_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { VisitorTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct VisitorTestDispatchToCompositeObjectTestVtable {
    pub destroy: unsafe fn(*mut VisitorTestDispatchToCompositeObjectTest),
    pub delete: unsafe fn(*mut VisitorTestDispatchToCompositeObjectTest),
    pub set_up: unsafe fn(*mut VisitorTestDispatchToCompositeObjectTest),
    pub tear_down: unsafe fn(*mut VisitorTestDispatchToCompositeObjectTest),
    pub test_body: unsafe fn(*mut VisitorTestDispatchToCompositeObjectTest),
    pub setup: unsafe fn(*mut VisitorTestDispatchToCompositeObjectTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static VISITOR_TEST_DISPATCH_TO_COMPOSITE_OBJECT_TEST_VTABLE: rt::Const<(
    rt::VTable<VisitorTestDispatchToCompositeObjectTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: VisitorTestDispatchToCompositeObjectTestVtable {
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
pub struct VisitorTestDispatchToCompositeObjectWithVtableTest {
    pub base: VisitorTest,
}

rt::derives!(VisitorTestDispatchToCompositeObjectWithVtableTest, base: VisitorTest);

impl VisitorTestDispatchToCompositeObjectWithVtableTest {
    pub unsafe fn test_body(&self) {
        let gced = make_garbage_collected::<GCedWithCompositeWithVtable>(self.get_allocation_handle());
        let visitor = CheckingVisitor::new(gced.cast());
        expect_eq!(
            Ptr::to(&mut 0),
            Ptr::to(&mut GCedWithCompositeWithVtable::trace_count()),
            u32,
            usize,
            c"0u",
            c"GCedWithCompositeWithVtable::TraceCount()",
            c"../../test/unittests/heap/cppgc/visitor-unittest.cc",
            358
        );
        visitor.trace_for_testing::<GCedWithCompositeWithVtable>(gced);
        expect_eq_2!(
            K_EXPECTED_TRACE_COUNT_STATIC.p(),
            Ptr::to(&mut GCedWithCompositeWithVtable::trace_count()),
            usize,
            usize,
            c"GCedWithCompositeWithVtable::kExpectedTraceCount",
            c"GCedWithCompositeWithVtable::TraceCount()",
            c"../../test/unittests/heap/cppgc/visitor-unittest.cc",
            361
        );
    }
}

pub static VISITOR_TEST_DISPATCH_TO_COMPOSITE_OBJECT_WITH_VTABLE_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_visitor_test_dispatch_to_composite_object_with_vtable_test_test_info() {
    *VISITOR_TEST_DISPATCH_TO_COMPOSITE_OBJECT_WITH_VTABLE_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"VisitorTest".p(), rt::zeroed!(allocator<i8>))).0), c"DispatchToCompositeObjectWithVtable".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/heap/cppgc/visitor-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 354)).0), get_type_id_visitor_test(), SuiteApiResolver::<VisitorTest>::get_set_up_case_or_suite_str(c"../../test/unittests/heap/cppgc/visitor-unittest.cc".p(), 354), SuiteApiResolver::<VisitorTest>::get_tear_down_case_or_suite_str(c"../../test/unittests/heap/cppgc/visitor-unittest.cc".p(), 354), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrVisitorTestDispatchToCompositeObjectWithVtableTest>(TestFactoryImpl::<VisitorTestDispatchToCompositeObjectWithVtableTest>::new_visitor_test_dispatch_to_composite_object_with_vtable_test())).0).release().cast())
    };
}

impl VisitorTestDispatchToCompositeObjectWithVtableTest {
    #[inline]
    pub unsafe fn construct(&self) {
        VisitorTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(VISITOR_TEST_DISPATCH_TO_COMPOSITE_OBJECT_WITH_VTABLE_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { VisitorTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct VisitorTestDispatchToCompositeObjectWithVtableTestVtable {
    pub destroy: unsafe fn(*mut VisitorTestDispatchToCompositeObjectWithVtableTest),
    pub delete: unsafe fn(*mut VisitorTestDispatchToCompositeObjectWithVtableTest),
    pub set_up: unsafe fn(*mut VisitorTestDispatchToCompositeObjectWithVtableTest),
    pub tear_down: unsafe fn(*mut VisitorTestDispatchToCompositeObjectWithVtableTest),
    pub test_body: unsafe fn(*mut VisitorTestDispatchToCompositeObjectWithVtableTest),
    pub setup: unsafe fn(*mut VisitorTestDispatchToCompositeObjectWithVtableTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static VISITOR_TEST_DISPATCH_TO_COMPOSITE_OBJECT_WITH_VTABLE_TEST_VTABLE: rt::Const<(
    rt::VTable<VisitorTestDispatchToCompositeObjectWithVtableTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: VisitorTestDispatchToCompositeObjectWithVtableTestVtable {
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

pub unsafe fn hash_combine<T: Copy>(seed: Ptr<usize>, v: Ptr<T>) {
    let hasher = rt::room::<HashPtr<Ptr<T>>>();
    *seed.m() ^= hasher.call(v).wrapping_add(0x9e3779b9).wrapping_add(*seed << 6).wrapping_add(*seed >> 2);
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HashingVisitor {
    pub base: DispatchingVisitor,
    pub hash: usize,
}

rt::derives!(HashingVisitor, base: DispatchingVisitor);

impl HashingVisitor {
    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self { base: DispatchingVisitor::new(), hash: 0 };
        *this.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(HASHING_VISITOR_VTABLE));
        this
    }

    #[inline]
    pub unsafe fn destroy(&self) { DispatchingVisitor::destroy(self); }

    #[inline]
    pub unsafe fn hash(&self) -> usize { self.hash }

    #[inline]
    pub unsafe fn visit(&self, t: Ptr<rt::c_void>, desc: TraceDescriptor) {
        hash_combine(self.hash.p(), desc.base_object_payload);
        rt::known(desc.callback)(self.base.base.base.p().raw(), desc.base_object_payload.raw());
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HashingVisitorVtable {
    pub destroy: unsafe fn(*mut HashingVisitor),
    pub delete: unsafe fn(*mut HashingVisitor),
    pub register_weak_callback:
        unsafe fn(*mut HashingVisitor, Option<unsafe fn(*const LivenessBroker, *const rt::c_void)>, *const rt::c_void),
    pub defer_trace_to_mutator_thread_if_concurrent: unsafe fn(
        *mut HashingVisitor,
        *const rt::c_void,
        Option<unsafe fn(*mut Visitor, *const rt::c_void)>,
        usize,
    ) -> bool,
    pub is_concurrent: unsafe fn(*const HashingVisitor) -> bool,
    pub visit: unsafe fn(*mut HashingVisitor, *const rt::c_void, TraceDescriptor),
    pub visit_weak: unsafe fn(
        *mut HashingVisitor,
        *const rt::c_void,
        TraceDescriptor,
        Option<unsafe fn(*const LivenessBroker, *const rt::c_void)>,
        *const rt::c_void,
    ),
    pub visit_ephemeron: unsafe fn(*mut HashingVisitor, *const rt::c_void, *const rt::c_void, TraceDescriptor),
    pub visit_weak_container: unsafe fn(
        *mut HashingVisitor,
        *const rt::c_void,
        TraceDescriptor,
        TraceDescriptor,
        Option<unsafe fn(*const LivenessBroker, *const rt::c_void)>,
        *const rt::c_void,
    ),
    pub handle_movable_reference: unsafe fn(*mut HashingVisitor, *mut Ptr<rt::c_void>),
    pub visit_multiple_uncompressed_member: unsafe fn(
        *mut HashingVisitor,
        *const rt::c_void,
        usize,
        Option<unsafe fn(*const rt::c_void) -> TraceDescriptor>,
    ),
    pub visit_multiple_compressed_member: unsafe fn(
        *mut HashingVisitor,
        *const rt::c_void,
        usize,
        Option<unsafe fn(*const rt::c_void) -> TraceDescriptor>,
    ),
}

pub static HASHING_VISITOR_VTABLE: rt::Const<(rt::VTable<HashingVisitorVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: HashingVisitorVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        register_weak_callback: |p0, p1, p2| unsafe {
            Ptr::new(p0 as *mut Visitor).register_weak_callback(p1, Ptr::new(p2))
        },
        defer_trace_to_mutator_thread_if_concurrent: |p0, p1, p2, p3| unsafe {
            Ptr::new(p0 as *mut Visitor).defer_trace_to_mutator_thread_if_concurrent(Ptr::new(p1), p2, p3)
        },
        is_concurrent: |p0| unsafe { Ptr::new(p0 as *mut Visitor).is_concurrent() },
        visit: |p0, p1, p2| unsafe { (*p0).visit(Ptr::new(p1), p2) },
        visit_weak: |p0, p1, p2, p3, p4| unsafe {
            Ptr::new(p0 as *mut Visitor).visit_weak(Ptr::new(p1), p2, p3, Ptr::new(p4))
        },
        visit_ephemeron: |p0, p1, p2, p3| unsafe {
            Ptr::new(p0 as *mut Visitor).visit_ephemeron(Ptr::new(p1), Ptr::new(p2), p3)
        },
        visit_weak_container: |p0, p1, p2, p3, p4, p5| unsafe {
            Ptr::new(p0 as *mut Visitor).visit_weak_container(Ptr::new(p1), p2, p3, p4, Ptr::new(p5))
        },
        handle_movable_reference: |p0, p1| unsafe {
            Ptr::new(p0 as *mut Visitor).handle_movable_reference(Ptr::new(p1))
        },
        visit_multiple_uncompressed_member: |p0, p1, p2, p3| unsafe {
            Ptr::new(p0 as *mut Visitor).visit_multiple_uncompressed_member(Ptr::new(p1), p2, p3)
        },
        visit_multiple_compressed_member: |p0, p1, p2, p3| unsafe {
            Ptr::new(p0 as *mut Visitor).visit_multiple_compressed_member(Ptr::new(p1), p2, p3)
        },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GCedWithMultipleMember<T> {
    pub fields: [BasicMember<GCedWithComposite, StrongMemberTag, DijkstraWriteBarrierPolicy, DisabledCheckingPolicy, T>;
        NUM_ELEMENTS],
}

impl GCedWithMultipleMember<CompressedPointer> {
    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            fields: {
                rt::local!(v, [BasicMember<GCedWithComposite, StrongMemberTag, DijkstraWriteBarrierPolicy>; 17]);
                rt::construct_array(
                    v.cast::<BasicMember<GCedWithComposite, StrongMemberTag, DijkstraWriteBarrierPolicy>>(),
                    rt::len(v),
                    |e_2| {
                        *e_2.m() = <BasicMember<GCedWithComposite, StrongMemberTag, DijkstraWriteBarrierPolicy>>::new()
                    },
                );
                *v
            },
        }
    }

    pub const EXPECTED_TRACE_COUNT: usize = NUM_ELEMENTS;

    #[inline]
    pub unsafe fn trace(&self, visitor: Ptr<Visitor>) {
        visitor.trace_multiple_2(self.fields.p().cast(), NUM_ELEMENTS);
    }
}

impl GCedWithMultipleMember<RawPointer> {
    #[inline]
    pub unsafe fn construct(&self) {
        rt::construct_array(self.fields.p().cast::<BasicMemberGCedWithComposite>(), rt::len(self.fields.p()), |e_1| {
            *e_1.m() = BasicMemberGCedWithComposite::new()
        });
    }

    pub const EXPECTED_TRACE_COUNT: usize = NUM_ELEMENTS;

    #[inline]
    pub unsafe fn trace(&self, visitor: Ptr<Visitor>) { visitor.trace_multiple(self.fields.p().cast(), NUM_ELEMENTS); }
}

rt::forward!(GCedWithMultipleMember<CompressedPointer> as New: new() -> Self = Self::new);

pub const NUM_ELEMENTS: usize = 17;

pub static K_EXPECTED_TRACE_COUNT_MEMBER_STATIC: rt::Const<usize> =
    rt::Const::new(GCedWithMultipleMember::<CompressedPointer>::EXPECTED_TRACE_COUNT);

pub static K_EXPECTED_TRACE_COUNT_UNCOMPRESSED_MEMBER_STATIC: rt::Const<usize> =
    rt::Const::new(GCedWithMultipleMember::<RawPointer>::EXPECTED_TRACE_COUNT);

impl<T: Copy> GCedWithMultipleMember<T> {
    #[inline]
    pub unsafe fn trace_count() -> usize { GCedWithComposite::trace_count() }
}

rt::forward!(GCedWithMultipleMember<CompressedPointer> as ExpectedTraceCount: value() -> &'static rt::Const<usize> = &K_EXPECTED_TRACE_COUNT_MEMBER_STATIC);
rt::forward!(GCedWithMultipleMember<RawPointer> as ExpectedTraceCount: value() -> &'static rt::Const<usize> = &K_EXPECTED_TRACE_COUNT_UNCOMPRESSED_MEMBER_STATIC);
rt::forward!(GCedWithMultipleMember<CompressedPointer> as TraceWithVisitor: trace(&self, visitor: Ptr<Visitor>) = Self::trace);
rt::forward!(GCedWithMultipleMember<RawPointer> as TraceWithVisitor: trace(&self, visitor: Ptr<Visitor>) = Self::trace);

pub trait ExpectedTraceCount: Sized {
    unsafe fn value() -> &'static rt::Const<usize>;
}

pub unsafe fn dispatch_multiple_member_test<T: Copy>(handle: Ptr<AllocationHandle>)
where
    MakeGarbageCollectedTrait<GCedWithMultipleMember<T>>: Call<GCedWithMultipleMember<T>>,
    MemberBase<T>: SetRawAtomic + GetRaw,
    BasicMember<GCedWithComposite, StrongMemberTag, DijkstraWriteBarrierPolicy, DisabledCheckingPolicy, T>:
        AssigningWriteBarrier<GCedWithComposite>,
    TraceTraitImpl<GCedWithMultipleMember<T>>: GetTraceDescriptor,
    GCedWithMultipleMember<T>: ExpectedTraceCount,
{
    let mut hash: usize = 0;
    let holder = make_garbage_collected::<GCedWithMultipleMember<T>>(handle);
    hash_combine(hash.p(), holder);
    for i in 0..NUM_ELEMENTS as u32 {
        holder.fields.p().cast::<BasicMember<GCedWithComposite, StrongMemberTag, DijkstraWriteBarrierPolicy, DisabledCheckingPolicy, T>>().offset(i as isize).assign_ptr(make_garbage_collected::<GCedWithComposite>(handle));
        hash_combine(hash.p(), holder.fields.p().cast::<BasicMember<GCedWithComposite, StrongMemberTag, DijkstraWriteBarrierPolicy, DisabledCheckingPolicy, T>>().offset(i as isize).get());
    }
    let visitor = HashingVisitor::new();
    expect_eq!(
        Ptr::to(&mut 0),
        Ptr::to(&mut GCedWithMultipleMember::<T>::trace_count()),
        u32,
        usize,
        c"0u",
        c"GCType::TraceCount()",
        c"../../test/unittests/heap/cppgc/visitor-unittest.cc",
        415
    );
    visitor.trace_for_testing::<GCedWithMultipleMember<T>>(holder);
    expect_eq!(
        <GCedWithMultipleMember<T> as ExpectedTraceCount>::value().p(),
        Ptr::to(&mut GCedWithMultipleMember::<T>::trace_count()),
        usize,
        usize,
        c"GCType::kExpectedTraceCount",
        c"GCType::TraceCount()",
        c"../../test/unittests/heap/cppgc/visitor-unittest.cc",
        417
    );
    expect_ne_5!(Ptr::to(&mut 0), hash.p(), c"hash", c"../../test/unittests/heap/cppgc/visitor-unittest.cc", 418);
    expect_eq_2!(
        hash.p(),
        Ptr::to(&mut visitor.hash()),
        usize,
        usize,
        c"hash",
        c"visitor.hash()",
        c"../../test/unittests/heap/cppgc/visitor-unittest.cc",
        419
    );
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct VisitorTestDispatchToMultipleMemberTest {
    pub base: VisitorTest,
}

rt::derives!(VisitorTestDispatchToMultipleMemberTest, base: VisitorTest);

impl VisitorTestDispatchToMultipleMemberTest {
    pub unsafe fn test_body(&self) { dispatch_multiple_member_test::<CompressedPointer>(self.get_allocation_handle()); }
}

pub static VISITOR_TEST_DISPATCH_TO_MULTIPLE_MEMBER_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_visitor_test_dispatch_to_multiple_member_test_test_info() {
    *VISITOR_TEST_DISPATCH_TO_MULTIPLE_MEMBER_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"VisitorTest".p(), rt::zeroed!(allocator<i8>))).0), c"DispatchToMultipleMember".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/heap/cppgc/visitor-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 424)).0), get_type_id_visitor_test(), SuiteApiResolver::<VisitorTest>::get_set_up_case_or_suite_str(c"../../test/unittests/heap/cppgc/visitor-unittest.cc".p(), 424), SuiteApiResolver::<VisitorTest>::get_tear_down_case_or_suite_str(c"../../test/unittests/heap/cppgc/visitor-unittest.cc".p(), 424), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrVisitorTestDispatchToMultipleMemberTest>(TestFactoryImpl::<VisitorTestDispatchToMultipleMemberTest>::new_visitor_test_dispatch_to_multiple_member_test())).0).release().cast())
    };
}

impl VisitorTestDispatchToMultipleMemberTest {
    #[inline]
    pub unsafe fn construct(&self) {
        VisitorTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(VISITOR_TEST_DISPATCH_TO_MULTIPLE_MEMBER_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { VisitorTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct VisitorTestDispatchToMultipleMemberTestVtable {
    pub destroy: unsafe fn(*mut VisitorTestDispatchToMultipleMemberTest),
    pub delete: unsafe fn(*mut VisitorTestDispatchToMultipleMemberTest),
    pub set_up: unsafe fn(*mut VisitorTestDispatchToMultipleMemberTest),
    pub tear_down: unsafe fn(*mut VisitorTestDispatchToMultipleMemberTest),
    pub test_body: unsafe fn(*mut VisitorTestDispatchToMultipleMemberTest),
    pub setup: unsafe fn(*mut VisitorTestDispatchToMultipleMemberTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static VISITOR_TEST_DISPATCH_TO_MULTIPLE_MEMBER_TEST_VTABLE: rt::Const<(
    rt::VTable<VisitorTestDispatchToMultipleMemberTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: VisitorTestDispatchToMultipleMemberTestVtable {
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
pub struct VisitorTestDispatchToMultipleUncompressedMemberTest {
    pub base: VisitorTest,
}

rt::derives!(VisitorTestDispatchToMultipleUncompressedMemberTest, base: VisitorTest);

impl VisitorTestDispatchToMultipleUncompressedMemberTest {
    pub unsafe fn test_body(&self) { dispatch_multiple_member_test::<RawPointer>(self.get_allocation_handle()); }
}

pub static VISITOR_TEST_DISPATCH_TO_MULTIPLE_UNCOMPRESSED_MEMBER_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_visitor_test_dispatch_to_multiple_uncompressed_member_test_test_info() {
    *VISITOR_TEST_DISPATCH_TO_MULTIPLE_UNCOMPRESSED_MEMBER_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"VisitorTest".p(), rt::zeroed!(allocator<i8>))).0), c"DispatchToMultipleUncompressedMember".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/heap/cppgc/visitor-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 429)).0), get_type_id_visitor_test(), SuiteApiResolver::<VisitorTest>::get_set_up_case_or_suite_str(c"../../test/unittests/heap/cppgc/visitor-unittest.cc".p(), 429), SuiteApiResolver::<VisitorTest>::get_tear_down_case_or_suite_str(c"../../test/unittests/heap/cppgc/visitor-unittest.cc".p(), 429), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrVisitorTestDispatchToMultipleUncompressedMemberTest>(TestFactoryImpl::<VisitorTestDispatchToMultipleUncompressedMemberTest>::new_visitor_test_dispatch_to_multiple_uncompressed_member_test())).0).release().cast())
    };
}

impl VisitorTestDispatchToMultipleUncompressedMemberTest {
    #[inline]
    pub unsafe fn construct(&self) {
        VisitorTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(VISITOR_TEST_DISPATCH_TO_MULTIPLE_UNCOMPRESSED_MEMBER_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { VisitorTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct VisitorTestDispatchToMultipleUncompressedMemberTestVtable {
    pub destroy: unsafe fn(*mut VisitorTestDispatchToMultipleUncompressedMemberTest),
    pub delete: unsafe fn(*mut VisitorTestDispatchToMultipleUncompressedMemberTest),
    pub set_up: unsafe fn(*mut VisitorTestDispatchToMultipleUncompressedMemberTest),
    pub tear_down: unsafe fn(*mut VisitorTestDispatchToMultipleUncompressedMemberTest),
    pub test_body: unsafe fn(*mut VisitorTestDispatchToMultipleUncompressedMemberTest),
    pub setup:
        unsafe fn(*mut VisitorTestDispatchToMultipleUncompressedMemberTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static VISITOR_TEST_DISPATCH_TO_MULTIPLE_UNCOMPRESSED_MEMBER_TEST_VTABLE: rt::Const<(
    rt::VTable<VisitorTestDispatchToMultipleUncompressedMemberTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: VisitorTestDispatchToMultipleUncompressedMemberTestVtable {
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
pub struct GCedWithMultipleComposite {
    pub fields: [Composite; GCedWithMultipleComposite::NUM_ELEMENTS],
}

impl GCedWithMultipleComposite {
    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            fields: {
                rt::local!(v, [Composite; 17]);
                rt::construct_array(v.cast::<Composite>(), rt::len(v), |e_2| _ = Composite::new());
                *v
            },
        }
    }
}

rt::forward!(GCedWithMultipleComposite as New: new() -> Self = Self::new);

impl GCedWithMultipleComposite {
    pub const NUM_ELEMENTS: usize = 17;

    pub const EXPECTED_TRACE_COUNT: usize = Self::NUM_ELEMENTS * Composite::EXPECTED_TRACE_COUNT;
}

pub static K_EXPECTED_TRACE_COUNT_2_STATIC: rt::Const<usize> =
    rt::Const::new(GCedWithMultipleComposite::EXPECTED_TRACE_COUNT);

impl GCedWithMultipleComposite {
    #[inline]
    pub unsafe fn trace_count() -> usize { Composite::trace_count() }

    #[inline]
    pub unsafe fn trace(&self, visitor: Ptr<Visitor>) {
        visitor.trace_multiple_ptr_composite(self.fields.p().cast(), Self::NUM_ELEMENTS);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GCedWithMultipleCompositeUninitializedVtable {
    pub fields: [CompositeWithVtable; GCedWithMultipleCompositeUninitializedVtable::NUM_ELEMENTS],
}

impl GCedWithMultipleCompositeUninitializedVtable {
    pub const NUM_ELEMENTS: usize = 17;

    pub const EXPECTED_TRACE_COUNT: usize = Self::NUM_ELEMENTS * CompositeWithVtable::EXPECTED_TRACE_COUNT;

    #[inline]
    pub unsafe fn trace_count() -> usize { CompositeWithVtable::trace_count() }

    #[inline]
    pub unsafe fn construct(&self, initialized_fields: usize) {
        rt::construct_array(self.fields.p().cast::<CompositeWithVtable>(), rt::len(self.fields.p()), |e_1| {
            *e_1.m() = CompositeWithVtable::new()
        });
        // Clear some vtable pointers. Such objects should not be traced.
        rt::memset(
            self.fields.p().cast::<CompositeWithVtable>().add(initialized_fields).cast::<rt::c_void>(),
            0i32,
            size_of::<CompositeWithVtable>().wrapping_mul(Self::NUM_ELEMENTS.wrapping_sub(initialized_fields)),
        );
    }

    #[inline]
    pub unsafe fn trace(&self, visitor: Ptr<Visitor>) {
        visitor.trace_multiple_ptr_composite_with_vtable(self.fields.p().cast(), Self::NUM_ELEMENTS);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct VisitorTestDispatchToMultipleCompositeObjectsTest {
    pub base: VisitorTest,
}

rt::derives!(VisitorTestDispatchToMultipleCompositeObjectsTest, base: VisitorTest);

impl VisitorTestDispatchToMultipleCompositeObjectsTest {
    pub unsafe fn test_body(&self) {
        let holder = make_garbage_collected::<GCedWithMultipleComposite>(self.get_allocation_handle());
        let visitor = DispatchingVisitor::new();
        expect_eq!(
            Ptr::to(&mut 0),
            Ptr::to(&mut GCedWithMultipleComposite::trace_count()),
            u32,
            usize,
            c"0u",
            c"GCedWithMultipleComposite::TraceCount()",
            c"../../test/unittests/heap/cppgc/visitor-unittest.cc",
            480
        );
        visitor.trace_for_testing(holder);
        expect_eq_2!(
            K_EXPECTED_TRACE_COUNT_2_STATIC.p(),
            Ptr::to(&mut GCedWithMultipleComposite::trace_count()),
            usize,
            usize,
            c"GCedWithMultipleComposite::kExpectedTraceCount",
            c"GCedWithMultipleComposite::TraceCount()",
            c"../../test/unittests/heap/cppgc/visitor-unittest.cc",
            483
        );
    }
}

pub static VISITOR_TEST_DISPATCH_TO_MULTIPLE_COMPOSITE_OBJECTS_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_visitor_test_dispatch_to_multiple_composite_objects_test_test_info() {
    *VISITOR_TEST_DISPATCH_TO_MULTIPLE_COMPOSITE_OBJECTS_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"VisitorTest".p(), rt::zeroed!(allocator<i8>))).0), c"DispatchToMultipleCompositeObjects".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/heap/cppgc/visitor-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 476)).0), get_type_id_visitor_test(), SuiteApiResolver::<VisitorTest>::get_set_up_case_or_suite_str(c"../../test/unittests/heap/cppgc/visitor-unittest.cc".p(), 476), SuiteApiResolver::<VisitorTest>::get_tear_down_case_or_suite_str(c"../../test/unittests/heap/cppgc/visitor-unittest.cc".p(), 476), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrVisitorTestDispatchToMultipleCompositeObjectsTest>(TestFactoryImpl::<VisitorTestDispatchToMultipleCompositeObjectsTest>::new_visitor_test_dispatch_to_multiple_composite_objects_test())).0).release().cast())
    };
}

impl VisitorTestDispatchToMultipleCompositeObjectsTest {
    #[inline]
    pub unsafe fn construct(&self) {
        VisitorTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(VISITOR_TEST_DISPATCH_TO_MULTIPLE_COMPOSITE_OBJECTS_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { VisitorTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct VisitorTestDispatchToMultipleCompositeObjectsTestVtable {
    pub destroy: unsafe fn(*mut VisitorTestDispatchToMultipleCompositeObjectsTest),
    pub delete: unsafe fn(*mut VisitorTestDispatchToMultipleCompositeObjectsTest),
    pub set_up: unsafe fn(*mut VisitorTestDispatchToMultipleCompositeObjectsTest),
    pub tear_down: unsafe fn(*mut VisitorTestDispatchToMultipleCompositeObjectsTest),
    pub test_body: unsafe fn(*mut VisitorTestDispatchToMultipleCompositeObjectsTest),
    pub setup: unsafe fn(*mut VisitorTestDispatchToMultipleCompositeObjectsTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static VISITOR_TEST_DISPATCH_TO_MULTIPLE_COMPOSITE_OBJECTS_TEST_VTABLE: rt::Const<(
    rt::VTable<VisitorTestDispatchToMultipleCompositeObjectsTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: VisitorTestDispatchToMultipleCompositeObjectsTestVtable {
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
pub struct VisitorTestDispatchMultipleInlinedObjectsWithClearedVtableTest {
    pub base: VisitorTest,
}

rt::derives!(VisitorTestDispatchMultipleInlinedObjectsWithClearedVtableTest, base: VisitorTest);

impl VisitorTestDispatchMultipleInlinedObjectsWithClearedVtableTest {
    pub unsafe fn test_body(&self) {
        let holder = make_garbage_collected_4::<GCedWithMultipleCompositeUninitializedVtable, _, _>(
            self.get_allocation_handle(),
            Ptr::to(&mut (GCedWithMultipleComposite::NUM_ELEMENTS / 2)),
        );
        let visitor = DispatchingVisitor::new();
        expect_eq!(
            Ptr::to(&mut 0),
            Ptr::to(&mut GCedWithMultipleCompositeUninitializedVtable::trace_count()),
            u32,
            usize,
            c"0u",
            c"GCedWithMultipleCompositeUninitializedVtable::TraceCount()",
            c"../../test/unittests/heap/cppgc/visitor-unittest.cc",
            491
        );
        visitor.trace_for_testing(holder);
        expect_eq_2!(
            Ptr::to(&mut (GCedWithMultipleCompositeUninitializedVtable::EXPECTED_TRACE_COUNT / 2)),
            Ptr::to(&mut GCedWithMultipleCompositeUninitializedVtable::trace_count()),
            usize,
            usize,
            c"GCedWithMultipleCompositeUninitializedVtable::kExpectedTraceCount / 2",
            c"GCedWithMultipleCompositeUninitializedVtable::TraceCount()",
            c"../../test/unittests/heap/cppgc/visitor-unittest.cc",
            495
        );
    }
}

pub static VISITOR_TEST_DISPATCH_MULTIPLE_INLINED_OBJECTS_WITH_CLEARED_VTABLE_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_visitor_test_dispatch_multiple_inlined_objects_with_cleared_vtable_test_test_info() {
    *VISITOR_TEST_DISPATCH_MULTIPLE_INLINED_OBJECTS_WITH_CLEARED_VTABLE_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"VisitorTest".p(), rt::zeroed!(allocator<i8>))).0), c"DispatchMultipleInlinedObjectsWithClearedVtable".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/heap/cppgc/visitor-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 486)).0), get_type_id_visitor_test(), SuiteApiResolver::<VisitorTest>::get_set_up_case_or_suite_str(c"../../test/unittests/heap/cppgc/visitor-unittest.cc".p(), 486), SuiteApiResolver::<VisitorTest>::get_tear_down_case_or_suite_str(c"../../test/unittests/heap/cppgc/visitor-unittest.cc".p(), 486), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrVisitorTestDispatchMultipleInlinedObjectsWithClearedVtableTest>(TestFactoryImpl::<VisitorTestDispatchMultipleInlinedObjectsWithClearedVtableTest>::new_visitor_test_dispatch_multiple_inlined_objects_with_cleared_vtable_test())).0).release().cast())
    };
}

impl VisitorTestDispatchMultipleInlinedObjectsWithClearedVtableTest {
    #[inline]
    pub unsafe fn construct(&self) {
        VisitorTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(VISITOR_TEST_DISPATCH_MULTIPLE_INLINED_OBJECTS_WITH_CLEARED_VTABLE_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { VisitorTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct VisitorTestDispatchMultipleInlinedObjectsWithClearedVtableTestVtable {
    pub destroy: unsafe fn(*mut VisitorTestDispatchMultipleInlinedObjectsWithClearedVtableTest),
    pub delete: unsafe fn(*mut VisitorTestDispatchMultipleInlinedObjectsWithClearedVtableTest),
    pub set_up: unsafe fn(*mut VisitorTestDispatchMultipleInlinedObjectsWithClearedVtableTest),
    pub tear_down: unsafe fn(*mut VisitorTestDispatchMultipleInlinedObjectsWithClearedVtableTest),
    pub test_body: unsafe fn(*mut VisitorTestDispatchMultipleInlinedObjectsWithClearedVtableTest),
    pub setup: unsafe fn(
        *mut VisitorTestDispatchMultipleInlinedObjectsWithClearedVtableTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static VISITOR_TEST_DISPATCH_MULTIPLE_INLINED_OBJECTS_WITH_CLEARED_VTABLE_TEST_VTABLE: rt::Const<(
    rt::VTable<VisitorTestDispatchMultipleInlinedObjectsWithClearedVtableTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: VisitorTestDispatchMultipleInlinedObjectsWithClearedVtableTestVtable {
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
