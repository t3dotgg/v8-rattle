// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/heap/cppgc/visitor-unittest.cc

use crate::include::cppgc::allocation::{
    CanContainMixins, MakeGarbageCollected, MakeGarbageCollectedTraitInternalAllocationDispatcher,
    make_garbage_collected, make_garbage_collected_4, make_garbage_collected_allocation_handle_3,
};
use crate::include::cppgc::garbage_collected::GarbageCollectedMixin;
use crate::include::cppgc::internal::member_storage::{CompressedPointer, RawPointer, StoreAtomic};
use crate::include::cppgc::internal::pointer_policies::{DijkstraWriteBarrierPolicy, DisabledCheckingPolicy};
use crate::include::cppgc::liveness_broker::LivenessBroker;
use crate::include::cppgc::member::{
    AssigningWriteBarrier, BasicMember, BasicMemberGCedMixin, BasicMemberGCedWeakMemberTag_7,
    BasicMemberGCedWithCompositeCompressedPointer, BasicMemberGCedWithCompositeRawPointer, GetRaw, MemberBase,
};
use crate::include::cppgc::trace_trait::{GetTraceDescriptor, TraceDescriptor, TraceTraitBase, TraceTraitImpl};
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
use crate::lib::string::basic_string;
use crate::opaque::StrongMemberTag;
use crate::src::d8::d8_console;
use crate::src::execution::microtask_queue::Construct;
use crate::src::heap::cppgc_internal::liveness_broker::LivenessBrokerFactory;
use crate::src::heap::cppgc_internal::object_allocator::AllocationHandle;
use crate::src::heap::cppgc_internal::visitor::VisitorBase;
use crate::src::objects::string::New;
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::gtest::{
    cmp_helper_ne_usize_u32, cmp_helper_ne_void_void,
};
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    get_type_id_trace_trait_test, get_type_id_visitor_test,
};
use crate::test_::unittests::heap::cppgc::concurrent_marking_unittest::Trace;
use crate::test_::unittests::heap::cppgc::minor_gc_unittest::CustomWeakCallbackMethod;
use crate::test_::unittests::heap::cppgc::tests::{TestSupportingAllocationOnly, TestWithHeap};
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    AssertHelper, EqHelper, Test, TestInfo, TestSetupShouldBeSpelledSetUp,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::AssertionResult;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_test_part::TestPartResultType;
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, SuiteApiResolver, TestFactoryBase, TestFactoryImplVtable,
};
use crate::third_party::googletest::src::googletest::src::gtest::make_and_register_test_info;
use rt::offset_of;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TraceTraitTest {
    pub base: TestSupportingAllocationOnly,
}

impl TraceTraitTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        TestSupportingAllocationOnly::construct(this as *mut TestSupportingAllocationOnly);
        *(this as *mut *const rt::Table) = &raw const TRACE_TRAIT_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        TestSupportingAllocationOnly::destroy(this as *mut TestSupportingAllocationOnly);
    }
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
    type_info: std::ptr::null(),
    slots: TraceTraitTestVtable {
        destroy: TraceTraitTest::destroy,
        delete: |p0| unsafe {
            TraceTraitTest::destroy(p0);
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
pub struct VisitorTest {
    pub base: TestSupportingAllocationOnly,
}

impl VisitorTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        TestSupportingAllocationOnly::construct(this as *mut TestSupportingAllocationOnly);
        *(this as *mut *const rt::Table) = &raw const VISITOR_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        TestSupportingAllocationOnly::destroy(this as *mut TestSupportingAllocationOnly);
    }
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
    type_info: std::ptr::null(),
    slots: VisitorTestVtable {
        destroy: VisitorTest::destroy,
        delete: |p0| unsafe {
            VisitorTest::destroy(p0);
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
    pub vptr: *const rt::Table,
}

impl GCed {
    #[inline]
    pub unsafe fn new() -> Self {
        let this = Self { vptr: &raw const G_CED_VTABLE.0.0.slots as *const rt::Table };
        *TRACE_CALLCOUNT.p() = 0;
        this
    }

    #[inline]
    pub unsafe fn trace(this: *const Self, visitor: *mut Visitor) {
        *TRACE_CALLCOUNT.p() = (*TRACE_CALLCOUNT.p()).wrapping_add(1);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GCedVtable {
    pub trace: unsafe fn(*const GCed, *mut Visitor),
}

pub static G_CED_VTABLE: rt::Const<(rt::VTable<GCedVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: GCedVtable { trace: GCed::trace },
},));

impl New for GCed {
    #[inline(always)]
    unsafe fn new() -> Self { GCed::new() }
}

pub static TRACE_CALLCOUNT: rt::Global<usize> = rt::Global::zeroed();

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GCedMixin {
    pub base: GarbageCollectedMixin,
}

impl GCedMixin {
    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self { base: GarbageCollectedMixin::new() };
        this.base.vptr = &raw const G_CED_MIXIN_VTABLE.0.0.slots as *const rt::Table;
        *G_CED_MIXIN_TRACE_CALLCOUNT.p() = 0;
        this
    }

    #[inline]
    pub unsafe fn trace(this: *const Self, visitor: *mut Visitor) {
        *G_CED_MIXIN_TRACE_CALLCOUNT.p() = (*G_CED_MIXIN_TRACE_CALLCOUNT.p()).wrapping_add(1);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GCedMixinVtable {
    pub trace: unsafe fn(*const GCedMixin, *mut Visitor),
}

pub static G_CED_MIXIN_VTABLE: rt::Const<(rt::VTable<GCedMixinVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: GCedMixinVtable { trace: GCedMixin::trace },
},));

pub static G_CED_MIXIN_TRACE_CALLCOUNT: rt::Global<usize> = rt::Global::zeroed();

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OtherPayload {
    pub vptr: *const rt::Table,
}

impl OtherPayload {
    #[inline]
    pub unsafe fn new() -> Self { Self { vptr: &raw const OTHER_PAYLOAD_VTABLE.0.0.slots as *const rt::Table } }

    #[inline]
    pub unsafe fn get_dummy(this: *const Self) -> *mut rt::c_void { std::ptr::null_mut::<rt::c_void>() }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OtherPayloadVtable {
    pub get_dummy: unsafe fn(*const OtherPayload) -> *mut rt::c_void,
}

pub static OTHER_PAYLOAD_VTABLE: rt::Const<(rt::VTable<OtherPayloadVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: OtherPayloadVtable { get_dummy: OtherPayload::get_dummy },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GCedMixinApplication {
    pub base_g_ced: GCed,
    pub base_other_payload: OtherPayload,
    pub base_g_ced_mixin: GCedMixin,
}

impl GCedMixinApplication {
    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self {
            base_g_ced: GCed::new(),
            base_other_payload: OtherPayload::new(),
            base_g_ced_mixin: GCedMixin::new(),
        };
        this.base_g_ced.vptr = &raw const G_CED_MIXIN_APPLICATION_VTABLE.0.0.slots as *const rt::Table;
        this.base_other_payload.vptr = &raw const G_CED_MIXIN_APPLICATION_VTABLE.0.1.slots as *const rt::Table;
        this.base_g_ced_mixin.base.vptr = &raw const G_CED_MIXIN_APPLICATION_VTABLE.0.2.slots as *const rt::Table;
        this
    }
}

impl New for GCedMixinApplication {
    #[inline(always)]
    unsafe fn new() -> Self { GCedMixinApplication::new() }
}

impl GCedMixinApplication {
    #[inline]
    pub unsafe fn trace(this: *const Self, visitor: *mut Visitor) {
        GCed::trace(this as *const GCed, visitor);
        GCedMixin::trace(&raw const (*this).base_g_ced_mixin, visitor);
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
        type_info: std::ptr::null(),
        slots: GCedMixinApplicationVtable { trace: GCedMixinApplication::trace },
    },
    rt::VTable {
        offset_to_top: -(offset_of!(GCedMixinApplication, base_other_payload) as isize),
        type_info: std::ptr::null(),
        slots: OtherPayloadVtable { get_dummy: |p0| unsafe { OtherPayload::get_dummy(p0) } },
    },
    rt::VTable {
        offset_to_top: -(offset_of!(GCedMixinApplication, base_g_ced_mixin) as isize),
        type_info: std::ptr::null(),
        slots: GCedMixinVtable {
            trace: |p0, p1| unsafe {
                GCedMixinApplication::trace(
                    (p0 as *const u8).sub(offset_of!(GCedMixinApplication, base_g_ced_mixin))
                        as *const GCedMixinApplication,
                    p1,
                )
            },
        },
    },
));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TraceTraitTestGetObjectStartGCedTest {
    pub base: TraceTraitTest,
}

impl TraceTraitTestGetObjectStartGCedTest {
    pub unsafe fn test_body(this: *mut Self) {
        let gced = make_garbage_collected::<
            GCed,
            MakeGarbageCollectedTraitInternalAllocationDispatcher<GCed, { CanContainMixins::No as i32 }>,
            0,
        >(TestWithHeap::get_allocation_handle(&raw const (*this).base.base.base));
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<*mut GCed, *const rt::c_void>(
                &raw mut gtest_ar,
                c"gced".as_ptr(),
                c"TraceTrait<GCed>::GetTraceDescriptor(gced).base_object_payload".as_ptr(),
                &raw const gced,
                &TraceTraitBase::<GCed>::get_trace_descriptor(gced as *const rt::c_void).base_object_payload,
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
                        c"../../test/unittests/heap/cppgc/visitor-unittest.cc".as_ptr(),
                        66,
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
        rt::temp!(t_4, UniquePtrTraceTraitTestGetObjectStartGCedTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"TraceTraitTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"GetObjectStartGCed".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/heap/cppgc/visitor-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    63,
                );
                t_2.live()
            },
            get_type_id_trace_trait_test(),
            SuiteApiResolver::<TraceTraitTest>::get_set_up_case_or_suite_str(
                c"../../test/unittests/heap/cppgc/visitor-unittest.cc".as_ptr(),
                63,
            ),
            SuiteApiResolver::<TraceTraitTest>::get_tear_down_case_or_suite_str(
                c"../../test/unittests/heap/cppgc/visitor-unittest.cc".as_ptr(),
                63,
            ),
            UniquePtrTraceTraitTestGetObjectStartGCedTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<TraceTraitTestGetObjectStartGCedTest>>(TestFactoryImplVtable::<TraceTraitTestGetObjectStartGCedTest>::new_trace_trait_test_get_object_start_g_ced_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl TraceTraitTestGetObjectStartGCedTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        TraceTraitTest::construct(this as *mut TraceTraitTest);
        *(this as *mut *const rt::Table) =
            &raw const TRACE_TRAIT_TEST_GET_OBJECT_START_G_CED_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { TraceTraitTest::destroy(this as *mut TraceTraitTest); }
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
    type_info: std::ptr::null(),
    slots: TraceTraitTestGetObjectStartGCedTestVtable {
        destroy: TraceTraitTestGetObjectStartGCedTest::destroy,
        delete: |p0| unsafe {
            TraceTraitTestGetObjectStartGCedTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: TraceTraitTestGetObjectStartGCedTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TraceTraitTestGetObjectStartGCedMixinTest {
    pub base: TraceTraitTest,
}

impl TraceTraitTestGetObjectStartGCedMixinTest {
    pub unsafe fn test_body(this: *mut Self) {
        let gced_mixin_app = make_garbage_collected::<
            GCedMixinApplication,
            MakeGarbageCollectedTraitInternalAllocationDispatcher<
                GCedMixinApplication,
                { CanContainMixins::Yes as i32 },
            >,
            0,
        >(TestWithHeap::get_allocation_handle(&raw const (*this).base.base.base));
        let gced_mixin: *mut GCedMixin = if gced_mixin_app.is_null() {
            std::ptr::null_mut::<GCedMixin>()
        } else {
            &raw mut (*gced_mixin_app).base_g_ced_mixin
        };
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<*mut GCedMixinApplication, *const rt::c_void>(
                &raw mut gtest_ar,
                c"gced_mixin_app".as_ptr(),
                c"TraceTrait<GCedMixin>::GetTraceDescriptor(gced_mixin) .base_object_payload".as_ptr(),
                &raw const gced_mixin_app,
                &TraceTraitBase::<GCedMixin>::get_trace_descriptor_void(gced_mixin as *const rt::c_void)
                    .base_object_payload,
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
                        c"../../test/unittests/heap/cppgc/visitor-unittest.cc".as_ptr(),
                        75,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }
}

pub static TRACE_TRAIT_TEST_GET_OBJECT_START_G_CED_MIXIN_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_trace_trait_test_get_object_start_g_ced_mixin_test_test_info() {
    *TRACE_TRAIT_TEST_GET_OBJECT_START_G_CED_MIXIN_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrTraceTraitTestGetObjectStartGCedMixinTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"TraceTraitTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"GetObjectStartGCedMixin".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/heap/cppgc/visitor-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    69,
                );
                t_2.live()
            },
            get_type_id_trace_trait_test(),
            SuiteApiResolver::<TraceTraitTest>::get_set_up_case_or_suite_str(
                c"../../test/unittests/heap/cppgc/visitor-unittest.cc".as_ptr(),
                69,
            ),
            SuiteApiResolver::<TraceTraitTest>::get_tear_down_case_or_suite_str(
                c"../../test/unittests/heap/cppgc/visitor-unittest.cc".as_ptr(),
                69,
            ),
            UniquePtrTraceTraitTestGetObjectStartGCedMixinTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<TraceTraitTestGetObjectStartGCedMixinTest>>(TestFactoryImplVtable::<TraceTraitTestGetObjectStartGCedMixinTest>::new_trace_trait_test_get_object_start_g_ced_mixin_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl TraceTraitTestGetObjectStartGCedMixinTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        TraceTraitTest::construct(this as *mut TraceTraitTest);
        *(this as *mut *const rt::Table) =
            &raw const TRACE_TRAIT_TEST_GET_OBJECT_START_G_CED_MIXIN_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { TraceTraitTest::destroy(this as *mut TraceTraitTest); }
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
    type_info: std::ptr::null(),
    slots: TraceTraitTestGetObjectStartGCedMixinTestVtable {
        destroy: TraceTraitTestGetObjectStartGCedMixinTest::destroy,
        delete: |p0| unsafe {
            TraceTraitTestGetObjectStartGCedMixinTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: TraceTraitTestGetObjectStartGCedMixinTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TraceTraitTestTraceGCedTest {
    pub base: TraceTraitTest,
}

impl TraceTraitTestTraceGCedTest {
    pub unsafe fn test_body(this: *mut Self) {
        let gced = make_garbage_collected::<
            GCed,
            MakeGarbageCollectedTraitInternalAllocationDispatcher<GCed, { CanContainMixins::No as i32 }>,
            0,
        >(TestWithHeap::get_allocation_handle(&raw const (*this).base.base.base));
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<u32, usize>(
                &raw mut gtest_ar,
                c"0u".as_ptr(),
                c"GCed::trace_callcount".as_ptr(),
                &0,
                TRACE_CALLCOUNT.p(),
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
                        c"../../test/unittests/heap/cppgc/visitor-unittest.cc".as_ptr(),
                        80,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        TraceTraitBase::<GCed>::trace_g_ced(std::ptr::null_mut::<Visitor>(), gced as *const rt::c_void);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<u32, usize>(
                &raw mut gtest_ar,
                c"1u".as_ptr(),
                c"GCed::trace_callcount".as_ptr(),
                &1,
                TRACE_CALLCOUNT.p(),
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
                        c"../../test/unittests/heap/cppgc/visitor-unittest.cc".as_ptr(),
                        82,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }
}

pub static TRACE_TRAIT_TEST_TRACE_G_CED_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_trace_trait_test_trace_g_ced_test_test_info() {
    *TRACE_TRAIT_TEST_TRACE_G_CED_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrTraceTraitTestTraceGCedTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"TraceTraitTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"TraceGCed".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/heap/cppgc/visitor-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    78,
                );
                t_2.live()
            },
            get_type_id_trace_trait_test(),
            SuiteApiResolver::<TraceTraitTest>::get_set_up_case_or_suite_str(
                c"../../test/unittests/heap/cppgc/visitor-unittest.cc".as_ptr(),
                78,
            ),
            SuiteApiResolver::<TraceTraitTest>::get_tear_down_case_or_suite_str(
                c"../../test/unittests/heap/cppgc/visitor-unittest.cc".as_ptr(),
                78,
            ),
            UniquePtrTraceTraitTestTraceGCedTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<TraceTraitTestTraceGCedTest>>(
                    TestFactoryImplVtable::<TraceTraitTestTraceGCedTest>::new_trace_trait_test_trace_g_ced_test(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl TraceTraitTestTraceGCedTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        TraceTraitTest::construct(this as *mut TraceTraitTest);
        *(this as *mut *const rt::Table) =
            &raw const TRACE_TRAIT_TEST_TRACE_G_CED_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { TraceTraitTest::destroy(this as *mut TraceTraitTest); }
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
        type_info: std::ptr::null(),
        slots: TraceTraitTestTraceGCedTestVtable {
            destroy: TraceTraitTestTraceGCedTest::destroy,
            delete: |p0| unsafe {
                TraceTraitTestTraceGCedTest::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
            tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
            test_body: TraceTraitTestTraceGCedTest::test_body,
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TraceTraitTestTraceGCedMixinTest {
    pub base: TraceTraitTest,
}

impl TraceTraitTestTraceGCedMixinTest {
    pub unsafe fn test_body(this: *mut Self) {
        let gced_mixin_app = make_garbage_collected::<
            GCedMixinApplication,
            MakeGarbageCollectedTraitInternalAllocationDispatcher<
                GCedMixinApplication,
                { CanContainMixins::Yes as i32 },
            >,
            0,
        >(TestWithHeap::get_allocation_handle(&raw const (*this).base.base.base));
        let gced_mixin: *mut GCedMixin = if gced_mixin_app.is_null() {
            std::ptr::null_mut::<GCedMixin>()
        } else {
            &raw mut (*gced_mixin_app).base_g_ced_mixin
        };
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<u32, usize>(
                &raw mut gtest_ar,
                c"0u".as_ptr(),
                c"GCed::trace_callcount".as_ptr(),
                &0,
                TRACE_CALLCOUNT.p(),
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
                        c"../../test/unittests/heap/cppgc/visitor-unittest.cc".as_ptr(),
                        89,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        TraceTraitBase::<GCedMixin>::trace_g_ced_mixin(
            std::ptr::null_mut::<Visitor>(),
            gced_mixin as *const rt::c_void,
        );
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<u32, usize>(
                &raw mut gtest_ar,
                c"1u".as_ptr(),
                c"GCed::trace_callcount".as_ptr(),
                &1,
                TRACE_CALLCOUNT.p(),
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
                        c"../../test/unittests/heap/cppgc/visitor-unittest.cc".as_ptr(),
                        91,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }
}

pub static TRACE_TRAIT_TEST_TRACE_G_CED_MIXIN_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_trace_trait_test_trace_g_ced_mixin_test_test_info() {
    *TRACE_TRAIT_TEST_TRACE_G_CED_MIXIN_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrTraceTraitTestTraceGCedMixinTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"TraceTraitTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"TraceGCedMixin".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/heap/cppgc/visitor-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    85,
                );
                t_2.live()
            },
            get_type_id_trace_trait_test(),
            SuiteApiResolver::<TraceTraitTest>::get_set_up_case_or_suite_str(
                c"../../test/unittests/heap/cppgc/visitor-unittest.cc".as_ptr(),
                85,
            ),
            SuiteApiResolver::<TraceTraitTest>::get_tear_down_case_or_suite_str(
                c"../../test/unittests/heap/cppgc/visitor-unittest.cc".as_ptr(),
                85,
            ),
            UniquePtrTraceTraitTestTraceGCedMixinTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<TraceTraitTestTraceGCedMixinTest>>(TestFactoryImplVtable::<TraceTraitTestTraceGCedMixinTest>::new_trace_trait_test_trace_g_ced_mixin_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl TraceTraitTestTraceGCedMixinTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        TraceTraitTest::construct(this as *mut TraceTraitTest);
        *(this as *mut *const rt::Table) =
            &raw const TRACE_TRAIT_TEST_TRACE_G_CED_MIXIN_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { TraceTraitTest::destroy(this as *mut TraceTraitTest); }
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
    type_info: std::ptr::null(),
    slots: TraceTraitTestTraceGCedMixinTestVtable {
        destroy: TraceTraitTestTraceGCedMixinTest::destroy,
        delete: |p0| unsafe {
            TraceTraitTestTraceGCedMixinTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: TraceTraitTestTraceGCedMixinTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TraceTraitTestTraceGCedThroughTraceDescriptorTest {
    pub base: TraceTraitTest,
}

impl TraceTraitTestTraceGCedThroughTraceDescriptorTest {
    pub unsafe fn test_body(this: *mut Self) {
        let gced = make_garbage_collected::<
            GCed,
            MakeGarbageCollectedTraitInternalAllocationDispatcher<GCed, { CanContainMixins::No as i32 }>,
            0,
        >(TestWithHeap::get_allocation_handle(&raw const (*this).base.base.base));
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<u32, usize>(
                &raw mut gtest_ar,
                c"0u".as_ptr(),
                c"GCed::trace_callcount".as_ptr(),
                &0,
                TRACE_CALLCOUNT.p(),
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
                        c"../../test/unittests/heap/cppgc/visitor-unittest.cc".as_ptr(),
                        96,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        let desc = TraceTraitBase::<GCed>::get_trace_descriptor(gced as *const rt::c_void);
        rt::known(desc.callback)(std::ptr::null_mut::<Visitor>(), desc.base_object_payload);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<u32, usize>(
                &raw mut gtest_ar,
                c"1u".as_ptr(),
                c"GCed::trace_callcount".as_ptr(),
                &1,
                TRACE_CALLCOUNT.p(),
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
                        c"../../test/unittests/heap/cppgc/visitor-unittest.cc".as_ptr(),
                        99,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }
}

pub static TRACE_TRAIT_TEST_TRACE_G_CED_THROUGH_TRACE_DESCRIPTOR_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_trace_trait_test_trace_g_ced_through_trace_descriptor_test_test_info() {
    *TRACE_TRAIT_TEST_TRACE_G_CED_THROUGH_TRACE_DESCRIPTOR_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrTraceTraitTestTraceGCedThroughTraceDescriptorTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"TraceTraitTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"TraceGCedThroughTraceDescriptor".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/heap/cppgc/visitor-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    94,
                );
                t_2.live()
            },
            get_type_id_trace_trait_test(),
            SuiteApiResolver::<TraceTraitTest>::get_set_up_case_or_suite_str(
                c"../../test/unittests/heap/cppgc/visitor-unittest.cc".as_ptr(),
                94,
            ),
            SuiteApiResolver::<TraceTraitTest>::get_tear_down_case_or_suite_str(
                c"../../test/unittests/heap/cppgc/visitor-unittest.cc".as_ptr(),
                94,
            ),
            UniquePtrTraceTraitTestTraceGCedThroughTraceDescriptorTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<TraceTraitTestTraceGCedThroughTraceDescriptorTest>>(TestFactoryImplVtable::<TraceTraitTestTraceGCedThroughTraceDescriptorTest>::new_trace_trait_test_trace_g_ced_through_trace_descriptor_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl TraceTraitTestTraceGCedThroughTraceDescriptorTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        TraceTraitTest::construct(this as *mut TraceTraitTest);
        *(this as *mut *const rt::Table) =
            &raw const TRACE_TRAIT_TEST_TRACE_G_CED_THROUGH_TRACE_DESCRIPTOR_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { TraceTraitTest::destroy(this as *mut TraceTraitTest); }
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
    type_info: std::ptr::null(),
    slots: TraceTraitTestTraceGCedThroughTraceDescriptorTestVtable {
        destroy: TraceTraitTestTraceGCedThroughTraceDescriptorTest::destroy,
        delete: |p0| unsafe {
            TraceTraitTestTraceGCedThroughTraceDescriptorTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: TraceTraitTestTraceGCedThroughTraceDescriptorTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TraceTraitTestTraceGCedMixinThroughTraceDescriptorTest {
    pub base: TraceTraitTest,
}

impl TraceTraitTestTraceGCedMixinThroughTraceDescriptorTest {
    pub unsafe fn test_body(this: *mut Self) {
        let gced_mixin_app = make_garbage_collected::<
            GCedMixinApplication,
            MakeGarbageCollectedTraitInternalAllocationDispatcher<
                GCedMixinApplication,
                { CanContainMixins::Yes as i32 },
            >,
            0,
        >(TestWithHeap::get_allocation_handle(&raw const (*this).base.base.base));
        let gced_mixin: *mut GCedMixin = if gced_mixin_app.is_null() {
            std::ptr::null_mut::<GCedMixin>()
        } else {
            &raw mut (*gced_mixin_app).base_g_ced_mixin
        };
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<u32, usize>(
                &raw mut gtest_ar,
                c"0u".as_ptr(),
                c"GCed::trace_callcount".as_ptr(),
                &0,
                TRACE_CALLCOUNT.p(),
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
                        c"../../test/unittests/heap/cppgc/visitor-unittest.cc".as_ptr(),
                        106,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        let desc = TraceTraitBase::<GCedMixin>::get_trace_descriptor_void(gced_mixin as *const rt::c_void);
        rt::known(desc.callback)(std::ptr::null_mut::<Visitor>(), desc.base_object_payload);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<u32, usize>(
                &raw mut gtest_ar,
                c"1u".as_ptr(),
                c"GCed::trace_callcount".as_ptr(),
                &1,
                TRACE_CALLCOUNT.p(),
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
                        c"../../test/unittests/heap/cppgc/visitor-unittest.cc".as_ptr(),
                        109,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }
}

pub static TRACE_TRAIT_TEST_TRACE_G_CED_MIXIN_THROUGH_TRACE_DESCRIPTOR_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_trace_trait_test_trace_g_ced_mixin_through_trace_descriptor_test_test_info() {
    *TRACE_TRAIT_TEST_TRACE_G_CED_MIXIN_THROUGH_TRACE_DESCRIPTOR_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrTraceTraitTestTraceGCedMixinThroughTraceDescriptorTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"TraceTraitTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"TraceGCedMixinThroughTraceDescriptor".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/heap/cppgc/visitor-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    102,
                );
                t_2.live()
            },
            get_type_id_trace_trait_test(),
            SuiteApiResolver::<TraceTraitTest>::get_set_up_case_or_suite_str(
                c"../../test/unittests/heap/cppgc/visitor-unittest.cc".as_ptr(),
                102,
            ),
            SuiteApiResolver::<TraceTraitTest>::get_tear_down_case_or_suite_str(
                c"../../test/unittests/heap/cppgc/visitor-unittest.cc".as_ptr(),
                102,
            ),
            UniquePtrTraceTraitTestTraceGCedMixinThroughTraceDescriptorTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<TraceTraitTestTraceGCedMixinThroughTraceDescriptorTest>>(TestFactoryImplVtable::<TraceTraitTestTraceGCedMixinThroughTraceDescriptorTest>::new_trace_trait_test_trace_g_ced_mixin_through_trace_descriptor_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl TraceTraitTestTraceGCedMixinThroughTraceDescriptorTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        TraceTraitTest::construct(this as *mut TraceTraitTest);
        *(this as *mut *const rt::Table) =
            &raw const TRACE_TRAIT_TEST_TRACE_G_CED_MIXIN_THROUGH_TRACE_DESCRIPTOR_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { TraceTraitTest::destroy(this as *mut TraceTraitTest); }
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
    type_info: std::ptr::null(),
    slots: TraceTraitTestTraceGCedMixinThroughTraceDescriptorTestVtable {
        destroy: TraceTraitTestTraceGCedMixinThroughTraceDescriptorTest::destroy,
        delete: |p0| unsafe {
            TraceTraitTestTraceGCedMixinThroughTraceDescriptorTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: TraceTraitTestTraceGCedMixinThroughTraceDescriptorTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MixinInstanceWithoutTrace {
    pub base: GCedMixin,
}

impl MixinInstanceWithoutTrace {
    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self { base: GCedMixin::new() };
        this.base.base.vptr = &raw const MIXIN_INSTANCE_WITHOUT_TRACE_VTABLE.0.0.slots as *const rt::Table;
        this
    }
}

impl New for MixinInstanceWithoutTrace {
    #[inline(always)]
    unsafe fn new() -> Self { MixinInstanceWithoutTrace::new() }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MixinInstanceWithoutTraceVtable {
    pub trace: unsafe fn(*const MixinInstanceWithoutTrace, *mut Visitor),
}

pub static MIXIN_INSTANCE_WITHOUT_TRACE_VTABLE: rt::Const<(rt::VTable<MixinInstanceWithoutTraceVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: MixinInstanceWithoutTraceVtable {
            trace: |p0, p1| unsafe { GCedMixin::trace(p0 as *const GCedMixin, p1) },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TraceTraitTestMixinInstanceWithoutTraceTest {
    pub base: TraceTraitTest,
}

impl TraceTraitTestMixinInstanceWithoutTraceTest {
    pub unsafe fn test_body(this: *mut Self) {
        // Verify that a mixin instance without any traceable
        // references inherits the mixin's trace implementation.
        let mixin_without_trace = make_garbage_collected::<
            MixinInstanceWithoutTrace,
            MakeGarbageCollectedTraitInternalAllocationDispatcher<
                MixinInstanceWithoutTrace,
                { CanContainMixins::Yes as i32 },
            >,
            0,
        >(TestWithHeap::get_allocation_handle(&raw const (*this).base.base.base));
        let mixin = mixin_without_trace as *mut GCedMixin;
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<u32, usize>(
                &raw mut gtest_ar,
                c"0u".as_ptr(),
                c"GCedMixin::trace_callcount".as_ptr(),
                &0,
                G_CED_MIXIN_TRACE_CALLCOUNT.p(),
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
                        c"../../test/unittests/heap/cppgc/visitor-unittest.cc".as_ptr(),
                        124,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        let mixin_without_trace_desc =
            TraceTraitBase::<MixinInstanceWithoutTrace>::get_trace_descriptor(mixin_without_trace as *const rt::c_void);
        let mixin_desc = TraceTraitBase::<GCedMixin>::get_trace_descriptor_void(mixin as *const rt::c_void);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<
                Option<unsafe fn(*mut Visitor, *const rt::c_void)>,
                Option<unsafe fn(*mut Visitor, *const rt::c_void)>,
            >(
                &raw mut gtest_ar,
                c"mixin_without_trace_desc.callback".as_ptr(),
                c"mixin_desc.callback".as_ptr(),
                &raw const mixin_without_trace_desc.callback,
                &raw const mixin_desc.callback,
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
                        c"../../test/unittests/heap/cppgc/visitor-unittest.cc".as_ptr(),
                        129,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare_void_void(
                &raw mut gtest_ar,
                c"mixin_without_trace_desc.base_object_payload".as_ptr(),
                c"mixin_desc.base_object_payload".as_ptr(),
                &raw const mixin_without_trace_desc.base_object_payload,
                &raw const mixin_desc.base_object_payload,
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
                        c"../../test/unittests/heap/cppgc/visitor-unittest.cc".as_ptr(),
                        131,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        let desc =
            TraceTraitBase::<MixinInstanceWithoutTrace>::get_trace_descriptor(mixin_without_trace as *const rt::c_void);
        rt::known(desc.callback)(std::ptr::null_mut::<Visitor>(), desc.base_object_payload);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<u32, usize>(
                &raw mut gtest_ar,
                c"1u".as_ptr(),
                c"GCedMixin::trace_callcount".as_ptr(),
                &1,
                G_CED_MIXIN_TRACE_CALLCOUNT.p(),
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
                        c"../../test/unittests/heap/cppgc/visitor-unittest.cc".as_ptr(),
                        136,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }
}

pub static TRACE_TRAIT_TEST_MIXIN_INSTANCE_WITHOUT_TRACE_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_trace_trait_test_mixin_instance_without_trace_test_test_info() {
    *TRACE_TRAIT_TEST_MIXIN_INSTANCE_WITHOUT_TRACE_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrTraceTraitTestMixinInstanceWithoutTraceTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"TraceTraitTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"MixinInstanceWithoutTrace".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/heap/cppgc/visitor-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    118,
                );
                t_2.live()
            },
            get_type_id_trace_trait_test(),
            SuiteApiResolver::<TraceTraitTest>::get_set_up_case_or_suite_str(
                c"../../test/unittests/heap/cppgc/visitor-unittest.cc".as_ptr(),
                118,
            ),
            SuiteApiResolver::<TraceTraitTest>::get_tear_down_case_or_suite_str(
                c"../../test/unittests/heap/cppgc/visitor-unittest.cc".as_ptr(),
                118,
            ),
            UniquePtrTraceTraitTestMixinInstanceWithoutTraceTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<TraceTraitTestMixinInstanceWithoutTraceTest>>(TestFactoryImplVtable::<TraceTraitTestMixinInstanceWithoutTraceTest>::new_trace_trait_test_mixin_instance_without_trace_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl TraceTraitTestMixinInstanceWithoutTraceTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        TraceTraitTest::construct(this as *mut TraceTraitTest);
        *(this as *mut *const rt::Table) =
            &raw const TRACE_TRAIT_TEST_MIXIN_INSTANCE_WITHOUT_TRACE_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { TraceTraitTest::destroy(this as *mut TraceTraitTest); }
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
    type_info: std::ptr::null(),
    slots: TraceTraitTestMixinInstanceWithoutTraceTestVtable {
        destroy: TraceTraitTestMixinInstanceWithoutTraceTest::destroy,
        delete: |p0| unsafe {
            TraceTraitTestMixinInstanceWithoutTraceTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: TraceTraitTestMixinInstanceWithoutTraceTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DispatchingVisitor {
    pub base: VisitorBase,
}

impl DispatchingVisitor {
    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self { base: VisitorBase::new() };
        this.base.base.vptr = &raw const DISPATCHING_VISITOR_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { VisitorBase::destroy(this as *mut VisitorBase); }

    #[inline]
    pub unsafe fn trace_for_testing<T: Copy>(this: *mut Self, t: *mut T)
    where
        TraceTraitImpl<T>: GetTraceDescriptor,
    {
        VisitorBase::trace_raw_for_testing::<T>(&raw mut (*this).base.base, t);
    }

    #[inline]
    pub unsafe fn trace_for_testing_g_ced_mixin(this: *mut Self, t: *mut GCedMixin) {
        VisitorBase::trace_raw_for_testing_g_ced_mixin(&raw mut (*this).base.base, t);
    }

    #[inline]
    pub unsafe fn trace_for_testing_g_ced_with_composite(this: *mut Self, t: *mut GCedWithComposite) {
        VisitorBase::trace_raw_for_testing_g_ced_with_composite(&raw mut (*this).base.base, t);
    }

    #[inline]
    pub unsafe fn visit(this: *mut Self, t: *const rt::c_void, desc: TraceDescriptor) {
        rt::known(desc.callback)(&raw mut (*this).base.base, desc.base_object_payload);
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
    pub handle_movable_reference: unsafe fn(*mut DispatchingVisitor, *mut *const rt::c_void),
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
        type_info: std::ptr::null(),
        slots: DispatchingVisitorVtable {
            destroy: DispatchingVisitor::destroy,
            delete: |p0| unsafe {
                DispatchingVisitor::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            register_weak_callback: |p0, p1, p2| unsafe { Visitor::register_weak_callback(p0 as *mut Visitor, p1, p2) },
            defer_trace_to_mutator_thread_if_concurrent: |p0, p1, p2, p3| unsafe {
                Visitor::defer_trace_to_mutator_thread_if_concurrent(p0 as *mut Visitor, p1, p2, p3)
            },
            is_concurrent: |p0| unsafe { Visitor::is_concurrent(p0 as *const Visitor) },
            visit: DispatchingVisitor::visit,
            visit_weak: |p0, p1, p2, p3, p4| unsafe { Visitor::visit_weak(p0 as *mut Visitor, p1, p2, p3, p4) },
            visit_ephemeron: |p0, p1, p2, p3| unsafe { Visitor::visit_ephemeron(p0 as *mut Visitor, p1, p2, p3) },
            visit_weak_container: |p0, p1, p2, p3, p4, p5| unsafe {
                Visitor::visit_weak_container(p0 as *mut Visitor, p1, p2, p3, p4, p5)
            },
            handle_movable_reference: |p0, p1| unsafe { Visitor::handle_movable_reference(p0 as *mut Visitor, p1) },
            visit_multiple_uncompressed_member: |p0, p1, p2, p3| unsafe {
                Visitor::visit_multiple_uncompressed_member(p0 as *mut Visitor, p1, p2, p3)
            },
            visit_multiple_compressed_member: |p0, p1, p2, p3| unsafe {
                Visitor::visit_multiple_compressed_member(p0 as *mut Visitor, p1, p2, p3)
            },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CheckingVisitor {
    pub base: DispatchingVisitor,
    pub object: *const rt::c_void,
    pub payload: *const rt::c_void,
}

impl CheckingVisitor {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) { DispatchingVisitor::destroy(this as *mut DispatchingVisitor); }

    #[inline]
    pub unsafe fn new(object: *const rt::c_void) -> Self {
        let mut this = Self { base: DispatchingVisitor::new(), object, payload: object };
        *(&raw mut this as *mut *const rt::Table) = &raw const CHECKING_VISITOR_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn with_payload(object: *const rt::c_void, payload: *const rt::c_void) -> Self {
        let mut this = Self { base: DispatchingVisitor::new(), object, payload };
        *(&raw mut this as *mut *const rt::Table) = &raw const CHECKING_VISITOR_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn visit(this: *mut Self, t: *const rt::c_void, desc: TraceDescriptor) {
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare_void_void(
                &raw mut gtest_ar,
                c"object_".as_ptr(),
                c"t".as_ptr(),
                &raw const (*this).object,
                &raw const t,
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_2, Message);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t_2.p());
                    let a = t_2.live() as *const Message;
                    AssertHelper::construct(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/heap/cppgc/visitor-unittest.cc".as_ptr(),
                        165,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare_void_void(
                &raw mut gtest_ar,
                c"payload_".as_ptr(),
                c"desc.base_object_payload".as_ptr(),
                &raw const (*this).payload,
                &raw const desc.base_object_payload,
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_2, Message);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t_2.p());
                    let a = t_2.live() as *const Message;
                    AssertHelper::construct(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/heap/cppgc/visitor-unittest.cc".as_ptr(),
                        166,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
            }
        }
        rt::known(desc.callback)(&raw mut (*this).base.base.base, desc.base_object_payload);
    }

    #[inline]
    pub unsafe fn visit_weak(
        this: *mut Self,
        t: *const rt::c_void,
        desc: TraceDescriptor,
        callback: Option<unsafe fn(*const LivenessBroker, *const rt::c_void)>,
        weak_member: *const rt::c_void,
    ) {
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare_void_void(
                &raw mut gtest_ar,
                c"object_".as_ptr(),
                c"t".as_ptr(),
                &raw const (*this).object,
                &raw const t,
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_2, Message);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t_2.p());
                    let a = t_2.live() as *const Message;
                    AssertHelper::construct(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/heap/cppgc/visitor-unittest.cc".as_ptr(),
                        172,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare_void_void(
                &raw mut gtest_ar,
                c"payload_".as_ptr(),
                c"desc.base_object_payload".as_ptr(),
                &raw const (*this).payload,
                &raw const desc.base_object_payload,
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_2, Message);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t_2.p());
                    let a = t_2.live() as *const Message;
                    AssertHelper::construct(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/heap/cppgc/visitor-unittest.cc".as_ptr(),
                        173,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
            }
        }
        let broker = LivenessBrokerFactory::create();
        rt::known(callback)(&raw const broker, weak_member);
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
    pub handle_movable_reference: unsafe fn(*mut CheckingVisitor, *mut *const rt::c_void),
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
    type_info: std::ptr::null(),
    slots: CheckingVisitorVtable {
        destroy: CheckingVisitor::destroy,
        delete: |p0| unsafe {
            CheckingVisitor::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        register_weak_callback: |p0, p1, p2| unsafe { Visitor::register_weak_callback(p0 as *mut Visitor, p1, p2) },
        defer_trace_to_mutator_thread_if_concurrent: |p0, p1, p2, p3| unsafe {
            Visitor::defer_trace_to_mutator_thread_if_concurrent(p0 as *mut Visitor, p1, p2, p3)
        },
        is_concurrent: |p0| unsafe { Visitor::is_concurrent(p0 as *const Visitor) },
        visit: CheckingVisitor::visit,
        visit_weak: CheckingVisitor::visit_weak,
        visit_ephemeron: |p0, p1, p2, p3| unsafe { Visitor::visit_ephemeron(p0 as *mut Visitor, p1, p2, p3) },
        visit_weak_container: |p0, p1, p2, p3, p4, p5| unsafe {
            Visitor::visit_weak_container(p0 as *mut Visitor, p1, p2, p3, p4, p5)
        },
        handle_movable_reference: |p0, p1| unsafe { Visitor::handle_movable_reference(p0 as *mut Visitor, p1) },
        visit_multiple_uncompressed_member: |p0, p1, p2, p3| unsafe {
            Visitor::visit_multiple_uncompressed_member(p0 as *mut Visitor, p1, p2, p3)
        },
        visit_multiple_compressed_member: |p0, p1, p2, p3| unsafe {
            Visitor::visit_multiple_compressed_member(p0 as *mut Visitor, p1, p2, p3)
        },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct VisitorTestDispatchTraceGCedTest {
    pub base: VisitorTest,
}

impl VisitorTestDispatchTraceGCedTest {
    pub unsafe fn test_body(this: *mut Self) {
        let gced = make_garbage_collected::<
            GCed,
            MakeGarbageCollectedTraitInternalAllocationDispatcher<GCed, { CanContainMixins::No as i32 }>,
            0,
        >(TestWithHeap::get_allocation_handle(&raw const (*this).base.base.base));
        let mut visitor = CheckingVisitor::new(gced as *const rt::c_void);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<u32, usize>(
                &raw mut gtest_ar,
                c"0u".as_ptr(),
                c"GCed::trace_callcount".as_ptr(),
                &0,
                TRACE_CALLCOUNT.p(),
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
                        c"../../test/unittests/heap/cppgc/visitor-unittest.cc".as_ptr(),
                        188,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        DispatchingVisitor::trace_for_testing::<GCed>(&raw mut visitor.base, gced);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<u32, usize>(
                &raw mut gtest_ar,
                c"1u".as_ptr(),
                c"GCed::trace_callcount".as_ptr(),
                &1,
                TRACE_CALLCOUNT.p(),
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
                        c"../../test/unittests/heap/cppgc/visitor-unittest.cc".as_ptr(),
                        190,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }
}

pub static VISITOR_TEST_DISPATCH_TRACE_G_CED_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_visitor_test_dispatch_trace_g_ced_test_test_info() {
    *VISITOR_TEST_DISPATCH_TRACE_G_CED_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrVisitorTestDispatchTraceGCedTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"VisitorTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"DispatchTraceGCed".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/heap/cppgc/visitor-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    185,
                );
                t_2.live()
            },
            get_type_id_visitor_test(),
            SuiteApiResolver::<VisitorTest>::get_set_up_case_or_suite_str(
                c"../../test/unittests/heap/cppgc/visitor-unittest.cc".as_ptr(),
                185,
            ),
            SuiteApiResolver::<VisitorTest>::get_tear_down_case_or_suite_str(
                c"../../test/unittests/heap/cppgc/visitor-unittest.cc".as_ptr(),
                185,
            ),
            UniquePtrVisitorTestDispatchTraceGCedTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<VisitorTestDispatchTraceGCedTest>>(TestFactoryImplVtable::<VisitorTestDispatchTraceGCedTest>::new_visitor_test_dispatch_trace_g_ced_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl VisitorTestDispatchTraceGCedTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        VisitorTest::construct(this as *mut VisitorTest);
        *(this as *mut *const rt::Table) =
            &raw const VISITOR_TEST_DISPATCH_TRACE_G_CED_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { VisitorTest::destroy(this as *mut VisitorTest); }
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
    type_info: std::ptr::null(),
    slots: VisitorTestDispatchTraceGCedTestVtable {
        destroy: VisitorTestDispatchTraceGCedTest::destroy,
        delete: |p0| unsafe {
            VisitorTestDispatchTraceGCedTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: VisitorTestDispatchTraceGCedTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct VisitorTestDispatchTraceGCedMixinTest {
    pub base: VisitorTest,
}

impl VisitorTestDispatchTraceGCedMixinTest {
    pub unsafe fn test_body(this: *mut Self) {
        let gced_mixin_app = make_garbage_collected::<
            GCedMixinApplication,
            MakeGarbageCollectedTraitInternalAllocationDispatcher<
                GCedMixinApplication,
                { CanContainMixins::Yes as i32 },
            >,
            0,
        >(TestWithHeap::get_allocation_handle(&raw const (*this).base.base.base));
        let gced_mixin: *mut GCedMixin = if gced_mixin_app.is_null() {
            std::ptr::null_mut::<GCedMixin>()
        } else {
            &raw mut (*gced_mixin_app).base_g_ced_mixin
        };
        // Ensure that we indeed test dispatching an inner object.
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_ne_void_void(
                &raw mut gtest_ar,
                c"static_cast<void*>(gced_mixin_app)".as_ptr(),
                c"static_cast<void*>(gced_mixin)".as_ptr(),
                &(gced_mixin_app as *mut rt::c_void),
                &(gced_mixin as *mut rt::c_void),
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
                        c"../../test/unittests/heap/cppgc/visitor-unittest.cc".as_ptr(),
                        198,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        let mut visitor =
            CheckingVisitor::with_payload(gced_mixin as *const rt::c_void, gced_mixin_app as *const rt::c_void);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<u32, usize>(
                &raw mut gtest_ar,
                c"0u".as_ptr(),
                c"GCed::trace_callcount".as_ptr(),
                &0,
                TRACE_CALLCOUNT.p(),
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
                        c"../../test/unittests/heap/cppgc/visitor-unittest.cc".as_ptr(),
                        200,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        DispatchingVisitor::trace_for_testing_g_ced_mixin(&raw mut visitor.base, gced_mixin);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<u32, usize>(
                &raw mut gtest_ar,
                c"1u".as_ptr(),
                c"GCed::trace_callcount".as_ptr(),
                &1,
                TRACE_CALLCOUNT.p(),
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
                        c"../../test/unittests/heap/cppgc/visitor-unittest.cc".as_ptr(),
                        202,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }
}

pub static VISITOR_TEST_DISPATCH_TRACE_G_CED_MIXIN_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_visitor_test_dispatch_trace_g_ced_mixin_test_test_info() {
    *VISITOR_TEST_DISPATCH_TRACE_G_CED_MIXIN_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrVisitorTestDispatchTraceGCedMixinTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"VisitorTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"DispatchTraceGCedMixin".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/heap/cppgc/visitor-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    193,
                );
                t_2.live()
            },
            get_type_id_visitor_test(),
            SuiteApiResolver::<VisitorTest>::get_set_up_case_or_suite_str(
                c"../../test/unittests/heap/cppgc/visitor-unittest.cc".as_ptr(),
                193,
            ),
            SuiteApiResolver::<VisitorTest>::get_tear_down_case_or_suite_str(
                c"../../test/unittests/heap/cppgc/visitor-unittest.cc".as_ptr(),
                193,
            ),
            UniquePtrVisitorTestDispatchTraceGCedMixinTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<VisitorTestDispatchTraceGCedMixinTest>>(TestFactoryImplVtable::<VisitorTestDispatchTraceGCedMixinTest>::new_visitor_test_dispatch_trace_g_ced_mixin_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl VisitorTestDispatchTraceGCedMixinTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        VisitorTest::construct(this as *mut VisitorTest);
        *(this as *mut *const rt::Table) =
            &raw const VISITOR_TEST_DISPATCH_TRACE_G_CED_MIXIN_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { VisitorTest::destroy(this as *mut VisitorTest); }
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
    type_info: std::ptr::null(),
    slots: VisitorTestDispatchTraceGCedMixinTestVtable {
        destroy: VisitorTestDispatchTraceGCedMixinTest::destroy,
        delete: |p0| unsafe {
            VisitorTestDispatchTraceGCedMixinTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: VisitorTestDispatchTraceGCedMixinTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct VisitorTestDispatchTraceWeakGCedTest {
    pub base: VisitorTest,
}

impl VisitorTestDispatchTraceWeakGCedTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::local!(
            ref_ = BasicMemberGCedWeakMemberTag_7::construct(make_garbage_collected::<
                GCed,
                MakeGarbageCollectedTraitInternalAllocationDispatcher<GCed, { CanContainMixins::No as i32 }>,
                0,
            >(TestWithHeap::get_allocation_handle(
                &raw const (*this).base.base.base
            )))
        );
        let mut visitor = CheckingVisitor::with_payload(
            BasicMemberGCedWeakMemberTag_7::to_g_ced_ptr(ref_) as *const rt::c_void,
            BasicMemberGCedWeakMemberTag_7::to_g_ced_ptr(ref_) as *const rt::c_void,
        );
        Visitor::trace_g_ced_4(&raw mut visitor.base.base.base, ref_);
        // No marking, so reference should be cleared.
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare_mutrtcvoid::<GCed>(
                &raw mut gtest_ar,
                c"nullptr".as_ptr(),
                c"ref.Get()".as_ptr(),
                std::ptr::null_mut::<rt::c_void>(),
                BasicMemberGCedWeakMemberTag_7::get(ref_),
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
                        c"../../test/unittests/heap/cppgc/visitor-unittest.cc".as_ptr(),
                        210,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }
}

pub static VISITOR_TEST_DISPATCH_TRACE_WEAK_G_CED_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_visitor_test_dispatch_trace_weak_g_ced_test_test_info() {
    *VISITOR_TEST_DISPATCH_TRACE_WEAK_G_CED_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrVisitorTestDispatchTraceWeakGCedTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"VisitorTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"DispatchTraceWeakGCed".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/heap/cppgc/visitor-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    205,
                );
                t_2.live()
            },
            get_type_id_visitor_test(),
            SuiteApiResolver::<VisitorTest>::get_set_up_case_or_suite_str(
                c"../../test/unittests/heap/cppgc/visitor-unittest.cc".as_ptr(),
                205,
            ),
            SuiteApiResolver::<VisitorTest>::get_tear_down_case_or_suite_str(
                c"../../test/unittests/heap/cppgc/visitor-unittest.cc".as_ptr(),
                205,
            ),
            UniquePtrVisitorTestDispatchTraceWeakGCedTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<VisitorTestDispatchTraceWeakGCedTest>>(TestFactoryImplVtable::<VisitorTestDispatchTraceWeakGCedTest>::new_visitor_test_dispatch_trace_weak_g_ced_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl VisitorTestDispatchTraceWeakGCedTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        VisitorTest::construct(this as *mut VisitorTest);
        *(this as *mut *const rt::Table) =
            &raw const VISITOR_TEST_DISPATCH_TRACE_WEAK_G_CED_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { VisitorTest::destroy(this as *mut VisitorTest); }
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
    type_info: std::ptr::null(),
    slots: VisitorTestDispatchTraceWeakGCedTestVtable {
        destroy: VisitorTestDispatchTraceWeakGCedTest::destroy,
        delete: |p0| unsafe {
            VisitorTestDispatchTraceWeakGCedTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: VisitorTestDispatchTraceWeakGCedTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct VisitorTestDispatchTraceWeakGCedMixinTest {
    pub base: VisitorTest,
}

impl VisitorTestDispatchTraceWeakGCedMixinTest {
    pub unsafe fn test_body(this: *mut Self) {
        let gced_mixin_app = make_garbage_collected::<
            GCedMixinApplication,
            MakeGarbageCollectedTraitInternalAllocationDispatcher<
                GCedMixinApplication,
                { CanContainMixins::Yes as i32 },
            >,
            0,
        >(TestWithHeap::get_allocation_handle(&raw const (*this).base.base.base));
        let gced_mixin: *mut GCedMixin = if gced_mixin_app.is_null() {
            std::ptr::null_mut::<GCedMixin>()
        } else {
            &raw mut (*gced_mixin_app).base_g_ced_mixin
        };
        // Ensure that we indeed test dispatching an inner object.
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_ne_void_void(
                &raw mut gtest_ar,
                c"static_cast<void*>(gced_mixin_app)".as_ptr(),
                c"static_cast<void*>(gced_mixin)".as_ptr(),
                &(gced_mixin_app as *mut rt::c_void),
                &(gced_mixin as *mut rt::c_void),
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
                        c"../../test/unittests/heap/cppgc/visitor-unittest.cc".as_ptr(),
                        218,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        rt::local!(ref_ = BasicMemberGCedMixin::construct(gced_mixin));
        let mut visitor =
            CheckingVisitor::with_payload(gced_mixin as *const rt::c_void, gced_mixin_app as *const rt::c_void);
        Visitor::trace_g_ced_mixin(&raw mut visitor.base.base.base, ref_);
        // No marking, so reference should be cleared.
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare_mutrtcvoid::<GCedMixin>(
                &raw mut gtest_ar,
                c"nullptr".as_ptr(),
                c"ref.Get()".as_ptr(),
                std::ptr::null_mut::<rt::c_void>(),
                BasicMemberGCedMixin::get(ref_),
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
                        c"../../test/unittests/heap/cppgc/visitor-unittest.cc".as_ptr(),
                        223,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }
}

pub static VISITOR_TEST_DISPATCH_TRACE_WEAK_G_CED_MIXIN_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_visitor_test_dispatch_trace_weak_g_ced_mixin_test_test_info() {
    *VISITOR_TEST_DISPATCH_TRACE_WEAK_G_CED_MIXIN_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrVisitorTestDispatchTraceWeakGCedMixinTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"VisitorTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"DispatchTraceWeakGCedMixin".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/heap/cppgc/visitor-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    213,
                );
                t_2.live()
            },
            get_type_id_visitor_test(),
            SuiteApiResolver::<VisitorTest>::get_set_up_case_or_suite_str(
                c"../../test/unittests/heap/cppgc/visitor-unittest.cc".as_ptr(),
                213,
            ),
            SuiteApiResolver::<VisitorTest>::get_tear_down_case_or_suite_str(
                c"../../test/unittests/heap/cppgc/visitor-unittest.cc".as_ptr(),
                213,
            ),
            UniquePtrVisitorTestDispatchTraceWeakGCedMixinTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<VisitorTestDispatchTraceWeakGCedMixinTest>>(TestFactoryImplVtable::<VisitorTestDispatchTraceWeakGCedMixinTest>::new_visitor_test_dispatch_trace_weak_g_ced_mixin_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl VisitorTestDispatchTraceWeakGCedMixinTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        VisitorTest::construct(this as *mut VisitorTest);
        *(this as *mut *const rt::Table) =
            &raw const VISITOR_TEST_DISPATCH_TRACE_WEAK_G_CED_MIXIN_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { VisitorTest::destroy(this as *mut VisitorTest); }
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
    type_info: std::ptr::null(),
    slots: VisitorTestDispatchTraceWeakGCedMixinTestVtable {
        destroy: VisitorTestDispatchTraceWeakGCedMixinTest::destroy,
        delete: |p0| unsafe {
            VisitorTestDispatchTraceWeakGCedMixinTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: VisitorTestDispatchTraceWeakGCedMixinTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WeakCallbackVisitor {
    pub base: VisitorBase,
}

impl WeakCallbackVisitor {
    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self { base: VisitorBase::new() };
        this.base.base.vptr = &raw const WEAK_CALLBACK_VISITOR_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { VisitorBase::destroy(this as *mut VisitorBase); }

    #[inline]
    pub unsafe fn register_weak_callback(
        this: *mut Self,
        callback: Option<unsafe fn(*const LivenessBroker, *const rt::c_void)>,
        param: *const rt::c_void,
    ) {
        let broker = LivenessBrokerFactory::create();
        rt::known(callback)(&raw const broker, param);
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
    pub handle_movable_reference: unsafe fn(*mut WeakCallbackVisitor, *mut *const rt::c_void),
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
        type_info: std::ptr::null(),
        slots: WeakCallbackVisitorVtable {
            destroy: WeakCallbackVisitor::destroy,
            delete: |p0| unsafe {
                WeakCallbackVisitor::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            register_weak_callback: WeakCallbackVisitor::register_weak_callback,
            defer_trace_to_mutator_thread_if_concurrent: |p0, p1, p2, p3| unsafe {
                Visitor::defer_trace_to_mutator_thread_if_concurrent(p0 as *mut Visitor, p1, p2, p3)
            },
            is_concurrent: |p0| unsafe { Visitor::is_concurrent(p0 as *const Visitor) },
            visit: |p0, p1, p2| unsafe { Visitor::visit(p0 as *mut Visitor, p1, p2) },
            visit_weak: |p0, p1, p2, p3, p4| unsafe { Visitor::visit_weak(p0 as *mut Visitor, p1, p2, p3, p4) },
            visit_ephemeron: |p0, p1, p2, p3| unsafe { Visitor::visit_ephemeron(p0 as *mut Visitor, p1, p2, p3) },
            visit_weak_container: |p0, p1, p2, p3, p4, p5| unsafe {
                Visitor::visit_weak_container(p0 as *mut Visitor, p1, p2, p3, p4, p5)
            },
            handle_movable_reference: |p0, p1| unsafe { Visitor::handle_movable_reference(p0 as *mut Visitor, p1) },
            visit_multiple_uncompressed_member: |p0, p1, p2, p3| unsafe {
                Visitor::visit_multiple_uncompressed_member(p0 as *mut Visitor, p1, p2, p3)
            },
            visit_multiple_compressed_member: |p0, p1, p2, p3| unsafe {
                Visitor::visit_multiple_compressed_member(p0 as *mut Visitor, p1, p2, p3)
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
    pub unsafe fn setup(expected_param: *const rt::c_void) {
        *CALLBACK_CALLCOUNT.p() = 0;
        *CALLBACK_PARAM.p() = expected_param;
    }

    #[inline]
    pub unsafe fn call(broker: LivenessBroker, param: *const rt::c_void) {
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare_void_void(
                &raw mut gtest_ar,
                c"callback_param".as_ptr(),
                c"param".as_ptr(),
                CALLBACK_PARAM.p(),
                &raw const param,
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
                        c"../../test/unittests/heap/cppgc/visitor-unittest.cc".as_ptr(),
                        246,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        *CALLBACK_CALLCOUNT.p() = (*CALLBACK_CALLCOUNT.p()).wrapping_add(1);
    }

    pub unsafe fn call_plain(p0: *const LivenessBroker, p1: *const rt::c_void) { Self::call(*p0, p1) }
}

pub static CALLBACK_CALLCOUNT: rt::Global<usize> = rt::Global::zeroed();

pub static CALLBACK_PARAM: rt::Global<*const rt::c_void> = rt::Global::zeroed();

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GCedWithCustomWeakCallback {
    pub _empty: u8,
}

impl GCedWithCustomWeakCallback {
    #[inline]
    pub unsafe fn custom_weak_callback_method(this: *mut Self, broker: LivenessBroker) {
        WeakCallbackDispatcher::call(broker, this as *const rt::c_void);
    }

    #[inline]
    pub unsafe fn trace(this: *const Self, visitor: *mut Visitor) {
        Visitor::register_weak_callback_method_g_ced_with_custom_weak_callback(visitor, this);
    }
}

impl CustomWeakCallbackMethod for GCedWithCustomWeakCallback {
    #[inline(always)]
    unsafe fn custom_weak_callback_method(this: *mut Self, broker: LivenessBroker) {
        GCedWithCustomWeakCallback::custom_weak_callback_method(this, broker)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct VisitorTestDispatchRegisterWeakCallbackTest {
    pub base: VisitorTest,
}

impl VisitorTestDispatchRegisterWeakCallbackTest {
    pub unsafe fn test_body(this: *mut Self) {
        let mut visitor = WeakCallbackVisitor::new();
        WeakCallbackDispatcher::setup(&raw mut visitor as *const rt::c_void);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<u32, usize>(
                &raw mut gtest_ar,
                c"0u".as_ptr(),
                c"WeakCallbackDispatcher::callback_callcount".as_ptr(),
                &0,
                CALLBACK_CALLCOUNT.p(),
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
                        c"../../test/unittests/heap/cppgc/visitor-unittest.cc".as_ptr(),
                        273,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        WeakCallbackVisitor::register_weak_callback(
            &raw mut visitor,
            Some(WeakCallbackDispatcher::call_plain),
            &raw mut visitor as *const rt::c_void,
        );
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<u32, usize>(
                &raw mut gtest_ar,
                c"1u".as_ptr(),
                c"WeakCallbackDispatcher::callback_callcount".as_ptr(),
                &1,
                CALLBACK_CALLCOUNT.p(),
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
                        c"../../test/unittests/heap/cppgc/visitor-unittest.cc".as_ptr(),
                        275,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }
}

pub static VISITOR_TEST_DISPATCH_REGISTER_WEAK_CALLBACK_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_visitor_test_dispatch_register_weak_callback_test_test_info() {
    *VISITOR_TEST_DISPATCH_REGISTER_WEAK_CALLBACK_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrVisitorTestDispatchRegisterWeakCallbackTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"VisitorTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"DispatchRegisterWeakCallback".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/heap/cppgc/visitor-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    270,
                );
                t_2.live()
            },
            get_type_id_visitor_test(),
            SuiteApiResolver::<VisitorTest>::get_set_up_case_or_suite_str(
                c"../../test/unittests/heap/cppgc/visitor-unittest.cc".as_ptr(),
                270,
            ),
            SuiteApiResolver::<VisitorTest>::get_tear_down_case_or_suite_str(
                c"../../test/unittests/heap/cppgc/visitor-unittest.cc".as_ptr(),
                270,
            ),
            UniquePtrVisitorTestDispatchRegisterWeakCallbackTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<VisitorTestDispatchRegisterWeakCallbackTest>>(TestFactoryImplVtable::<VisitorTestDispatchRegisterWeakCallbackTest>::new_visitor_test_dispatch_register_weak_callback_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl VisitorTestDispatchRegisterWeakCallbackTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        VisitorTest::construct(this as *mut VisitorTest);
        *(this as *mut *const rt::Table) =
            &raw const VISITOR_TEST_DISPATCH_REGISTER_WEAK_CALLBACK_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { VisitorTest::destroy(this as *mut VisitorTest); }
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
    type_info: std::ptr::null(),
    slots: VisitorTestDispatchRegisterWeakCallbackTestVtable {
        destroy: VisitorTestDispatchRegisterWeakCallbackTest::destroy,
        delete: |p0| unsafe {
            VisitorTestDispatchRegisterWeakCallbackTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: VisitorTestDispatchRegisterWeakCallbackTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct VisitorTestDispatchRegisterWeakCallbackMethodTest {
    pub base: VisitorTest,
}

impl VisitorTestDispatchRegisterWeakCallbackMethodTest {
    pub unsafe fn test_body(this: *mut Self) {
        let mut visitor = WeakCallbackVisitor::new();
        let gced = make_garbage_collected_allocation_handle_3::<
            GCedWithCustomWeakCallback,
            MakeGarbageCollectedTraitInternalAllocationDispatcher<
                GCedWithCustomWeakCallback,
                { CanContainMixins::No as i32 },
            >,
            0,
        >(TestWithHeap::get_allocation_handle(&raw const (*this).base.base.base));
        WeakCallbackDispatcher::setup(gced as *const rt::c_void);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<u32, usize>(
                &raw mut gtest_ar,
                c"0u".as_ptr(),
                c"WeakCallbackDispatcher::callback_callcount".as_ptr(),
                &0,
                CALLBACK_CALLCOUNT.p(),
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
                        c"../../test/unittests/heap/cppgc/visitor-unittest.cc".as_ptr(),
                        283,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        GCedWithCustomWeakCallback::trace(gced, &raw mut visitor.base.base);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<u32, usize>(
                &raw mut gtest_ar,
                c"1u".as_ptr(),
                c"WeakCallbackDispatcher::callback_callcount".as_ptr(),
                &1,
                CALLBACK_CALLCOUNT.p(),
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
                        c"../../test/unittests/heap/cppgc/visitor-unittest.cc".as_ptr(),
                        285,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }
}

pub static VISITOR_TEST_DISPATCH_REGISTER_WEAK_CALLBACK_METHOD_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_visitor_test_dispatch_register_weak_callback_method_test_test_info() {
    *VISITOR_TEST_DISPATCH_REGISTER_WEAK_CALLBACK_METHOD_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrVisitorTestDispatchRegisterWeakCallbackMethodTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"VisitorTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"DispatchRegisterWeakCallbackMethod".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/heap/cppgc/visitor-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    278,
                );
                t_2.live()
            },
            get_type_id_visitor_test(),
            SuiteApiResolver::<VisitorTest>::get_set_up_case_or_suite_str(
                c"../../test/unittests/heap/cppgc/visitor-unittest.cc".as_ptr(),
                278,
            ),
            SuiteApiResolver::<VisitorTest>::get_tear_down_case_or_suite_str(
                c"../../test/unittests/heap/cppgc/visitor-unittest.cc".as_ptr(),
                278,
            ),
            UniquePtrVisitorTestDispatchRegisterWeakCallbackMethodTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<VisitorTestDispatchRegisterWeakCallbackMethodTest>>(TestFactoryImplVtable::<VisitorTestDispatchRegisterWeakCallbackMethodTest>::new_visitor_test_dispatch_register_weak_callback_method_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl VisitorTestDispatchRegisterWeakCallbackMethodTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        VisitorTest::construct(this as *mut VisitorTest);
        *(this as *mut *const rt::Table) =
            &raw const VISITOR_TEST_DISPATCH_REGISTER_WEAK_CALLBACK_METHOD_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { VisitorTest::destroy(this as *mut VisitorTest); }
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
    type_info: std::ptr::null(),
    slots: VisitorTestDispatchRegisterWeakCallbackMethodTestVtable {
        destroy: VisitorTestDispatchRegisterWeakCallbackMethodTest::destroy,
        delete: |p0| unsafe {
            VisitorTestDispatchRegisterWeakCallbackMethodTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: VisitorTestDispatchRegisterWeakCallbackMethodTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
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
        *COMPOSITE_CALLBACK_CALLCOUNT.p() = 0;
        this
    }

    #[inline]
    pub unsafe fn trace(self, visitor: *mut Visitor) {
        *COMPOSITE_CALLBACK_CALLCOUNT.p() = (*COMPOSITE_CALLBACK_CALLCOUNT.p()).wrapping_add(1);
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

impl New for GCedWithComposite {
    #[inline(always)]
    unsafe fn new() -> Self { GCedWithComposite::new() }
}

impl GCedWithComposite {
    pub const EXPECTED_TRACE_COUNT: usize = Composite::EXPECTED_TRACE_COUNT;
}

pub static EXPECTED_TRACE_COUNT_STATIC: rt::Const<usize> = rt::Const::new(GCedWithComposite::EXPECTED_TRACE_COUNT);

impl GCedWithComposite {
    #[inline]
    pub unsafe fn trace_count() -> usize { Composite::trace_count() }

    #[inline]
    pub unsafe fn trace(this: *const Self, visitor: *mut Visitor) {
        Visitor::trace_object_composite(visitor, &raw const (*this).composite);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct VirtualBase {
    pub vptr: *const rt::Table,
}

impl VirtualBase {
    #[inline]
    pub unsafe fn new() -> Self { Self { vptr: &raw const VIRTUAL_BASE_VTABLE.0.0.slots as *const rt::Table } }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {}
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
    type_info: std::ptr::null(),
    slots: VirtualBaseVtable {
        destroy: VirtualBase::destroy,
        delete: |p0| unsafe {
            VirtualBase::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        get_callback_count: |p0| rt::pure_virtual(),
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CompositeWithVtable {
    pub base: VirtualBase,
}

impl CompositeWithVtable {
    pub const EXPECTED_TRACE_COUNT: usize = 1;

    #[inline]
    pub unsafe fn trace_count() -> usize { *COMPOSITE_WITH_VTABLE_CALLBACK_CALLCOUNT.p() }

    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self { base: VirtualBase::new() };
        this.base.vptr = &raw const COMPOSITE_WITH_VTABLE_VTABLE.0.0.slots as *const rt::Table;
        *COMPOSITE_WITH_VTABLE_CALLBACK_CALLCOUNT.p() = 0;
        this
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { VirtualBase::destroy(this as *mut VirtualBase); }

    #[inline]
    pub unsafe fn trace(this: *const Self, visitor: *mut Visitor) {
        *COMPOSITE_WITH_VTABLE_CALLBACK_CALLCOUNT.p() = (*COMPOSITE_WITH_VTABLE_CALLBACK_CALLCOUNT.p()).wrapping_add(1);
    }

    #[inline]
    pub unsafe fn get_callback_count(this: *const Self) -> usize { *COMPOSITE_WITH_VTABLE_CALLBACK_CALLCOUNT.p() }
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
        type_info: std::ptr::null(),
        slots: CompositeWithVtableVtable {
            destroy: CompositeWithVtable::destroy,
            delete: |p0| unsafe {
                CompositeWithVtable::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            get_callback_count: CompositeWithVtable::get_callback_count,
        },
    },));

impl Trace for CompositeWithVtable {
    #[inline(always)]
    unsafe fn trace(this: *const Self, visitor: *mut Visitor) { CompositeWithVtable::trace(this, visitor) }
}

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

impl New for GCedWithCompositeWithVtable {
    #[inline(always)]
    unsafe fn new() -> Self { GCedWithCompositeWithVtable::new() }
}

impl GCedWithCompositeWithVtable {
    pub const EXPECTED_TRACE_COUNT: usize = 1;
}

pub static K_EXPECTED_TRACE_COUNT_STATIC: rt::Const<usize> =
    rt::Const::new(GCedWithCompositeWithVtable::EXPECTED_TRACE_COUNT);

impl GCedWithCompositeWithVtable {
    #[inline]
    pub unsafe fn trace_count() -> usize { *COMPOSITE_WITH_VTABLE_CALLBACK_CALLCOUNT.p() }

    #[inline]
    pub unsafe fn trace(this: *const Self, visitor: *mut Visitor) {
        Visitor::trace_object::<CompositeWithVtable, TraceTraitBase<CompositeWithVtable>>(
            visitor,
            &raw const (*this).composite,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct VisitorTestDispatchToCompositeObjectTest {
    pub base: VisitorTest,
}

impl VisitorTestDispatchToCompositeObjectTest {
    pub unsafe fn test_body(this: *mut Self) {
        let gced = make_garbage_collected::<
            GCedWithComposite,
            MakeGarbageCollectedTraitInternalAllocationDispatcher<GCedWithComposite, { CanContainMixins::No as i32 }>,
            0,
        >(TestWithHeap::get_allocation_handle(&raw const (*this).base.base.base));
        let mut visitor = CheckingVisitor::new(gced as *const rt::c_void);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<u32, usize>(
                &raw mut gtest_ar,
                c"0u".as_ptr(),
                c"GCedWithComposite::TraceCount()".as_ptr(),
                &0,
                &GCedWithComposite::trace_count(),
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
                        c"../../test/unittests/heap/cppgc/visitor-unittest.cc".as_ptr(),
                        348,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        DispatchingVisitor::trace_for_testing_g_ced_with_composite(&raw mut visitor.base, gced);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<usize, usize>(
                &raw mut gtest_ar,
                c"GCedWithComposite::kExpectedTraceCount".as_ptr(),
                c"GCedWithComposite::TraceCount()".as_ptr(),
                EXPECTED_TRACE_COUNT_STATIC.p(),
                &GCedWithComposite::trace_count(),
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
                        c"../../test/unittests/heap/cppgc/visitor-unittest.cc".as_ptr(),
                        351,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }
}

pub static VISITOR_TEST_DISPATCH_TO_COMPOSITE_OBJECT_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_visitor_test_dispatch_to_composite_object_test_test_info() {
    *VISITOR_TEST_DISPATCH_TO_COMPOSITE_OBJECT_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrVisitorTestDispatchToCompositeObjectTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"VisitorTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"DispatchToCompositeObject".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/heap/cppgc/visitor-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    345,
                );
                t_2.live()
            },
            get_type_id_visitor_test(),
            SuiteApiResolver::<VisitorTest>::get_set_up_case_or_suite_str(
                c"../../test/unittests/heap/cppgc/visitor-unittest.cc".as_ptr(),
                345,
            ),
            SuiteApiResolver::<VisitorTest>::get_tear_down_case_or_suite_str(
                c"../../test/unittests/heap/cppgc/visitor-unittest.cc".as_ptr(),
                345,
            ),
            UniquePtrVisitorTestDispatchToCompositeObjectTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<VisitorTestDispatchToCompositeObjectTest>>(TestFactoryImplVtable::<VisitorTestDispatchToCompositeObjectTest>::new_visitor_test_dispatch_to_composite_object_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl VisitorTestDispatchToCompositeObjectTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        VisitorTest::construct(this as *mut VisitorTest);
        *(this as *mut *const rt::Table) =
            &raw const VISITOR_TEST_DISPATCH_TO_COMPOSITE_OBJECT_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { VisitorTest::destroy(this as *mut VisitorTest); }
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
    type_info: std::ptr::null(),
    slots: VisitorTestDispatchToCompositeObjectTestVtable {
        destroy: VisitorTestDispatchToCompositeObjectTest::destroy,
        delete: |p0| unsafe {
            VisitorTestDispatchToCompositeObjectTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: VisitorTestDispatchToCompositeObjectTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct VisitorTestDispatchToCompositeObjectWithVtableTest {
    pub base: VisitorTest,
}

impl VisitorTestDispatchToCompositeObjectWithVtableTest {
    pub unsafe fn test_body(this: *mut Self) {
        let gced = make_garbage_collected::<
            GCedWithCompositeWithVtable,
            MakeGarbageCollectedTraitInternalAllocationDispatcher<
                GCedWithCompositeWithVtable,
                { CanContainMixins::No as i32 },
            >,
            0,
        >(TestWithHeap::get_allocation_handle(&raw const (*this).base.base.base));
        let mut visitor = CheckingVisitor::new(gced as *const rt::c_void);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<u32, usize>(
                &raw mut gtest_ar,
                c"0u".as_ptr(),
                c"GCedWithCompositeWithVtable::TraceCount()".as_ptr(),
                &0,
                &GCedWithCompositeWithVtable::trace_count(),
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
                        c"../../test/unittests/heap/cppgc/visitor-unittest.cc".as_ptr(),
                        358,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        DispatchingVisitor::trace_for_testing::<GCedWithCompositeWithVtable>(&raw mut visitor.base, gced);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<usize, usize>(
                &raw mut gtest_ar,
                c"GCedWithCompositeWithVtable::kExpectedTraceCount".as_ptr(),
                c"GCedWithCompositeWithVtable::TraceCount()".as_ptr(),
                K_EXPECTED_TRACE_COUNT_STATIC.p(),
                &GCedWithCompositeWithVtable::trace_count(),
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
                        c"../../test/unittests/heap/cppgc/visitor-unittest.cc".as_ptr(),
                        361,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }
}

pub static VISITOR_TEST_DISPATCH_TO_COMPOSITE_OBJECT_WITH_VTABLE_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_visitor_test_dispatch_to_composite_object_with_vtable_test_test_info() {
    *VISITOR_TEST_DISPATCH_TO_COMPOSITE_OBJECT_WITH_VTABLE_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrVisitorTestDispatchToCompositeObjectWithVtableTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"VisitorTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"DispatchToCompositeObjectWithVtable".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/heap/cppgc/visitor-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    354,
                );
                t_2.live()
            },
            get_type_id_visitor_test(),
            SuiteApiResolver::<VisitorTest>::get_set_up_case_or_suite_str(
                c"../../test/unittests/heap/cppgc/visitor-unittest.cc".as_ptr(),
                354,
            ),
            SuiteApiResolver::<VisitorTest>::get_tear_down_case_or_suite_str(
                c"../../test/unittests/heap/cppgc/visitor-unittest.cc".as_ptr(),
                354,
            ),
            UniquePtrVisitorTestDispatchToCompositeObjectWithVtableTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<VisitorTestDispatchToCompositeObjectWithVtableTest>>(TestFactoryImplVtable::<VisitorTestDispatchToCompositeObjectWithVtableTest>::new_visitor_test_dispatch_to_composite_object_with_vtable_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl VisitorTestDispatchToCompositeObjectWithVtableTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        VisitorTest::construct(this as *mut VisitorTest);
        *(this as *mut *const rt::Table) =
            &raw const VISITOR_TEST_DISPATCH_TO_COMPOSITE_OBJECT_WITH_VTABLE_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { VisitorTest::destroy(this as *mut VisitorTest); }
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
    type_info: std::ptr::null(),
    slots: VisitorTestDispatchToCompositeObjectWithVtableTestVtable {
        destroy: VisitorTestDispatchToCompositeObjectWithVtableTest::destroy,
        delete: |p0| unsafe {
            VisitorTestDispatchToCompositeObjectWithVtableTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: VisitorTestDispatchToCompositeObjectWithVtableTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

pub unsafe fn hash_combine<T: Copy>(seed: *mut usize, v: T) {
    let hasher = rt::room::<HashPtr<T>>();
    *seed ^= hasher.call(v).wrapping_add(0x9e3779b9).wrapping_add(*seed << 6).wrapping_add(*seed >> 2);
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HashingVisitor {
    pub base: DispatchingVisitor,
    pub hash: usize,
}

impl HashingVisitor {
    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self { base: DispatchingVisitor::new(), hash: 0 };
        *(&raw mut this as *mut *const rt::Table) = &raw const HASHING_VISITOR_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { DispatchingVisitor::destroy(this as *mut DispatchingVisitor); }

    #[inline]
    pub unsafe fn hash(this: *const Self) -> usize { (*this).hash }

    #[inline]
    pub unsafe fn visit(this: *mut Self, t: *const rt::c_void, desc: TraceDescriptor) {
        hash_combine::<*const rt::c_void>(&raw mut (*this).hash, desc.base_object_payload);
        rt::known(desc.callback)(&raw mut (*this).base.base.base, desc.base_object_payload);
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
    pub handle_movable_reference: unsafe fn(*mut HashingVisitor, *mut *const rt::c_void),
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
    type_info: std::ptr::null(),
    slots: HashingVisitorVtable {
        destroy: HashingVisitor::destroy,
        delete: |p0| unsafe {
            HashingVisitor::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        register_weak_callback: |p0, p1, p2| unsafe { Visitor::register_weak_callback(p0 as *mut Visitor, p1, p2) },
        defer_trace_to_mutator_thread_if_concurrent: |p0, p1, p2, p3| unsafe {
            Visitor::defer_trace_to_mutator_thread_if_concurrent(p0 as *mut Visitor, p1, p2, p3)
        },
        is_concurrent: |p0| unsafe { Visitor::is_concurrent(p0 as *const Visitor) },
        visit: HashingVisitor::visit,
        visit_weak: |p0, p1, p2, p3, p4| unsafe { Visitor::visit_weak(p0 as *mut Visitor, p1, p2, p3, p4) },
        visit_ephemeron: |p0, p1, p2, p3| unsafe { Visitor::visit_ephemeron(p0 as *mut Visitor, p1, p2, p3) },
        visit_weak_container: |p0, p1, p2, p3, p4, p5| unsafe {
            Visitor::visit_weak_container(p0 as *mut Visitor, p1, p2, p3, p4, p5)
        },
        handle_movable_reference: |p0, p1| unsafe { Visitor::handle_movable_reference(p0 as *mut Visitor, p1) },
        visit_multiple_uncompressed_member: |p0, p1, p2, p3| unsafe {
            Visitor::visit_multiple_uncompressed_member(p0 as *mut Visitor, p1, p2, p3)
        },
        visit_multiple_compressed_member: |p0, p1, p2, p3| unsafe {
            Visitor::visit_multiple_compressed_member(p0 as *mut Visitor, p1, p2, p3)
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
                rt::local!(v, [BasicMemberGCedWithCompositeCompressedPointer; 17]);
                rt::construct_array(v as *mut BasicMemberGCedWithCompositeCompressedPointer, rt::len(v), |e_2| {
                    *e_2 = BasicMemberGCedWithCompositeCompressedPointer::new()
                });
                *v
            },
        }
    }

    pub const EXPECTED_TRACE_COUNT: usize = NUM_ELEMENTS;

    #[inline]
    pub unsafe fn trace(this: *const Self, visitor: *mut Visitor) {
        Visitor::trace_multiple_2(
            visitor,
            &raw const (*this).fields as *const BasicMemberGCedWithCompositeCompressedPointer,
            NUM_ELEMENTS,
        );
    }
}

impl GCedWithMultipleMember<RawPointer> {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        rt::construct_array(
            &raw mut (*this).fields as *mut BasicMemberGCedWithCompositeRawPointer,
            rt::len(&raw const (*this).fields),
            |e_1| *e_1 = BasicMemberGCedWithCompositeRawPointer::new(),
        );
    }

    pub const EXPECTED_TRACE_COUNT: usize = NUM_ELEMENTS;

    #[inline]
    pub unsafe fn trace(this: *const Self, visitor: *mut Visitor) {
        Visitor::trace_multiple(
            visitor,
            &raw const (*this).fields as *const BasicMemberGCedWithCompositeRawPointer,
            NUM_ELEMENTS,
        );
    }
}

impl New for GCedWithMultipleMember<CompressedPointer> {
    #[inline(always)]
    unsafe fn new() -> Self { GCedWithMultipleMember::<CompressedPointer>::new() }
}

impl Construct for GCedWithMultipleMember<RawPointer> {
    #[inline(always)]
    unsafe fn construct(this: *mut Self) { GCedWithMultipleMember::<RawPointer>::construct(this) }
}

pub const NUM_ELEMENTS: usize = 17;

pub static K_EXPECTED_TRACE_COUNT_MEMBER_STATIC: rt::Const<usize> =
    rt::Const::new(GCedWithMultipleMember::<CompressedPointer>::EXPECTED_TRACE_COUNT);

pub static K_EXPECTED_TRACE_COUNT_UNCOMPRESSED_MEMBER_STATIC: rt::Const<usize> =
    rt::Const::new(GCedWithMultipleMember::<RawPointer>::EXPECTED_TRACE_COUNT);

impl<T: Copy> GCedWithMultipleMember<T> {
    #[inline]
    pub unsafe fn trace_count() -> usize { GCedWithComposite::trace_count() }
}

pub trait KExpectedTraceCount: Sized {
    unsafe fn value() -> &'static rt::Const<usize>;
}

impl KExpectedTraceCount for GCedWithMultipleMember<CompressedPointer> {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<usize> { &K_EXPECTED_TRACE_COUNT_MEMBER_STATIC }
}

impl KExpectedTraceCount for GCedWithMultipleMember<RawPointer> {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<usize> { &K_EXPECTED_TRACE_COUNT_UNCOMPRESSED_MEMBER_STATIC }
}

pub unsafe fn dispatch_multiple_member_test<T: Copy>(handle: *mut AllocationHandle)
where
    *mut AllocationHandle: MakeGarbageCollected<GCedWithMultipleMember<T>>,
    T: StoreAtomic,
    BasicMember<GCedWithComposite, StrongMemberTag, DijkstraWriteBarrierPolicy, DisabledCheckingPolicy, T>:
        AssigningWriteBarrier<GCedWithComposite>,
    MemberBase<T>: GetRaw,
    TraceTraitImpl<GCedWithMultipleMember<T>>: GetTraceDescriptor,
    GCedWithMultipleMember<T>: KExpectedTraceCount,
{
    let mut hash: usize = 0;
    let holder =
        <*mut AllocationHandle as MakeGarbageCollected<GCedWithMultipleMember<T>>>::make_garbage_collected(handle);
    hash_combine::<*mut GCedWithMultipleMember<T>>(&raw mut hash, holder);
    for i in 0..NUM_ELEMENTS as u32 {
        BasicMember::<GCedWithComposite, StrongMemberTag, DijkstraWriteBarrierPolicy, DisabledCheckingPolicy, T>::assign_ptr((&raw mut (*holder).fields as *mut BasicMember<GCedWithComposite, StrongMemberTag, DijkstraWriteBarrierPolicy, DisabledCheckingPolicy, T>).offset(i as isize), make_garbage_collected::<GCedWithComposite, MakeGarbageCollectedTraitInternalAllocationDispatcher<GCedWithComposite, { CanContainMixins::No as i32 }>, 0>(handle));
        hash_combine::<*mut GCedWithComposite>(&raw mut hash, BasicMember::<GCedWithComposite, StrongMemberTag, DijkstraWriteBarrierPolicy, DisabledCheckingPolicy, T>::get((&raw mut (*holder).fields as *mut BasicMember<GCedWithComposite, StrongMemberTag, DijkstraWriteBarrierPolicy, DisabledCheckingPolicy, T>).offset(i as isize)));
    }
    let mut visitor = HashingVisitor::new();
    {
        let mut gtest_ar = rt::room!(AssertionResult);
        EqHelper::compare::<u32, usize>(
            &raw mut gtest_ar,
            c"0u".as_ptr(),
            c"GCType::TraceCount()".as_ptr(),
            &0,
            &GCedWithMultipleMember::<T>::trace_count(),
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
                    c"../../test/unittests/heap/cppgc/visitor-unittest.cc".as_ptr(),
                    415,
                    AssertionResult::failure_message(&raw const gtest_ar),
                );
                AssertHelper::assign(t_2.live(), a);
            }
        }
    }
    DispatchingVisitor::trace_for_testing::<GCedWithMultipleMember<T>>(&raw mut visitor.base, holder);
    {
        let mut gtest_ar = rt::room!(AssertionResult);
        EqHelper::compare::<usize, usize>(
            &raw mut gtest_ar,
            c"GCType::kExpectedTraceCount".as_ptr(),
            c"GCType::TraceCount()".as_ptr(),
            <GCedWithMultipleMember<T> as KExpectedTraceCount>::value().p(),
            &GCedWithMultipleMember::<T>::trace_count(),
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
                    c"../../test/unittests/heap/cppgc/visitor-unittest.cc".as_ptr(),
                    417,
                    AssertionResult::failure_message(&raw const gtest_ar),
                );
                AssertHelper::assign(t_2.live(), a);
            }
        }
    }
    {
        let mut gtest_ar = rt::room!(AssertionResult);
        cmp_helper_ne_usize_u32(&raw mut gtest_ar, c"0u".as_ptr(), c"hash".as_ptr(), &0, &raw const hash);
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
                    c"../../test/unittests/heap/cppgc/visitor-unittest.cc".as_ptr(),
                    418,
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
            c"hash".as_ptr(),
            c"visitor.hash()".as_ptr(),
            &raw const hash,
            &HashingVisitor::hash(&raw const visitor),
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
                    c"../../test/unittests/heap/cppgc/visitor-unittest.cc".as_ptr(),
                    419,
                    AssertionResult::failure_message(&raw const gtest_ar),
                );
                AssertHelper::assign(t_2.live(), a);
            }
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct VisitorTestDispatchToMultipleMemberTest {
    pub base: VisitorTest,
}

impl VisitorTestDispatchToMultipleMemberTest {
    pub unsafe fn test_body(this: *mut Self) {
        dispatch_multiple_member_test::<CompressedPointer>(TestWithHeap::get_allocation_handle(
            &raw const (*this).base.base.base,
        ));
    }
}

pub static VISITOR_TEST_DISPATCH_TO_MULTIPLE_MEMBER_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_visitor_test_dispatch_to_multiple_member_test_test_info() {
    *VISITOR_TEST_DISPATCH_TO_MULTIPLE_MEMBER_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrVisitorTestDispatchToMultipleMemberTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"VisitorTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"DispatchToMultipleMember".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/heap/cppgc/visitor-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    424,
                );
                t_2.live()
            },
            get_type_id_visitor_test(),
            SuiteApiResolver::<VisitorTest>::get_set_up_case_or_suite_str(
                c"../../test/unittests/heap/cppgc/visitor-unittest.cc".as_ptr(),
                424,
            ),
            SuiteApiResolver::<VisitorTest>::get_tear_down_case_or_suite_str(
                c"../../test/unittests/heap/cppgc/visitor-unittest.cc".as_ptr(),
                424,
            ),
            UniquePtrVisitorTestDispatchToMultipleMemberTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<VisitorTestDispatchToMultipleMemberTest>>(TestFactoryImplVtable::<VisitorTestDispatchToMultipleMemberTest>::new_visitor_test_dispatch_to_multiple_member_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl VisitorTestDispatchToMultipleMemberTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        VisitorTest::construct(this as *mut VisitorTest);
        *(this as *mut *const rt::Table) =
            &raw const VISITOR_TEST_DISPATCH_TO_MULTIPLE_MEMBER_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { VisitorTest::destroy(this as *mut VisitorTest); }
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
    type_info: std::ptr::null(),
    slots: VisitorTestDispatchToMultipleMemberTestVtable {
        destroy: VisitorTestDispatchToMultipleMemberTest::destroy,
        delete: |p0| unsafe {
            VisitorTestDispatchToMultipleMemberTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: VisitorTestDispatchToMultipleMemberTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct VisitorTestDispatchToMultipleUncompressedMemberTest {
    pub base: VisitorTest,
}

impl VisitorTestDispatchToMultipleUncompressedMemberTest {
    pub unsafe fn test_body(this: *mut Self) {
        dispatch_multiple_member_test::<RawPointer>(TestWithHeap::get_allocation_handle(
            &raw const (*this).base.base.base,
        ));
    }
}

pub static VISITOR_TEST_DISPATCH_TO_MULTIPLE_UNCOMPRESSED_MEMBER_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_visitor_test_dispatch_to_multiple_uncompressed_member_test_test_info() {
    *VISITOR_TEST_DISPATCH_TO_MULTIPLE_UNCOMPRESSED_MEMBER_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrVisitorTestDispatchToMultipleUncompressedMemberTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"VisitorTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"DispatchToMultipleUncompressedMember".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/heap/cppgc/visitor-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    429,
                );
                t_2.live()
            },
            get_type_id_visitor_test(),
            SuiteApiResolver::<VisitorTest>::get_set_up_case_or_suite_str(
                c"../../test/unittests/heap/cppgc/visitor-unittest.cc".as_ptr(),
                429,
            ),
            SuiteApiResolver::<VisitorTest>::get_tear_down_case_or_suite_str(
                c"../../test/unittests/heap/cppgc/visitor-unittest.cc".as_ptr(),
                429,
            ),
            UniquePtrVisitorTestDispatchToMultipleUncompressedMemberTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<VisitorTestDispatchToMultipleUncompressedMemberTest>>(TestFactoryImplVtable::<VisitorTestDispatchToMultipleUncompressedMemberTest>::new_visitor_test_dispatch_to_multiple_uncompressed_member_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl VisitorTestDispatchToMultipleUncompressedMemberTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        VisitorTest::construct(this as *mut VisitorTest);
        *(this as *mut *const rt::Table) =
            &raw const VISITOR_TEST_DISPATCH_TO_MULTIPLE_UNCOMPRESSED_MEMBER_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { VisitorTest::destroy(this as *mut VisitorTest); }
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
    type_info: std::ptr::null(),
    slots: VisitorTestDispatchToMultipleUncompressedMemberTestVtable {
        destroy: VisitorTestDispatchToMultipleUncompressedMemberTest::destroy,
        delete: |p0| unsafe {
            VisitorTestDispatchToMultipleUncompressedMemberTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: VisitorTestDispatchToMultipleUncompressedMemberTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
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
                rt::construct_array(v as *mut Composite, rt::len(v), |e_2| _ = Composite::new());
                *v
            },
        }
    }
}

impl New for GCedWithMultipleComposite {
    #[inline(always)]
    unsafe fn new() -> Self { GCedWithMultipleComposite::new() }
}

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
    pub unsafe fn trace(this: *const Self, visitor: *mut Visitor) {
        Visitor::trace_multiple_ptr_composite(
            visitor,
            &raw const (*this).fields as *const Composite,
            Self::NUM_ELEMENTS,
        );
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
    pub unsafe fn construct(this: *mut Self, initialized_fields: usize) {
        rt::construct_array(
            &raw mut (*this).fields as *mut CompositeWithVtable,
            rt::len(&raw const (*this).fields),
            |e_1| *e_1 = CompositeWithVtable::new(),
        );
        // Clear some vtable pointers. Such objects should not be traced.
        rt::memset(
            (&raw mut (*this).fields as *mut CompositeWithVtable).add(initialized_fields) as *mut rt::c_void,
            0i32,
            size_of::<CompositeWithVtable>().wrapping_mul(Self::NUM_ELEMENTS.wrapping_sub(initialized_fields)),
        );
    }

    #[inline]
    pub unsafe fn trace(this: *const Self, visitor: *mut Visitor) {
        Visitor::trace_multiple_ptr_composite_with_vtable(
            visitor,
            &raw const (*this).fields as *const CompositeWithVtable,
            Self::NUM_ELEMENTS,
        );
    }
}

impl d8_console::Construct<usize> for GCedWithMultipleCompositeUninitializedVtable {
    #[inline(always)]
    unsafe fn construct(this: *mut Self, initialized_fields: usize) {
        GCedWithMultipleCompositeUninitializedVtable::construct(this, initialized_fields)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct VisitorTestDispatchToMultipleCompositeObjectsTest {
    pub base: VisitorTest,
}

impl VisitorTestDispatchToMultipleCompositeObjectsTest {
    pub unsafe fn test_body(this: *mut Self) {
        let holder = make_garbage_collected::<
            GCedWithMultipleComposite,
            MakeGarbageCollectedTraitInternalAllocationDispatcher<
                GCedWithMultipleComposite,
                { CanContainMixins::No as i32 },
            >,
            0,
        >(TestWithHeap::get_allocation_handle(&raw const (*this).base.base.base));
        let mut visitor = DispatchingVisitor::new();
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<u32, usize>(
                &raw mut gtest_ar,
                c"0u".as_ptr(),
                c"GCedWithMultipleComposite::TraceCount()".as_ptr(),
                &0,
                &GCedWithMultipleComposite::trace_count(),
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
                        c"../../test/unittests/heap/cppgc/visitor-unittest.cc".as_ptr(),
                        480,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        DispatchingVisitor::trace_for_testing::<GCedWithMultipleComposite>(&raw mut visitor, holder);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<usize, usize>(
                &raw mut gtest_ar,
                c"GCedWithMultipleComposite::kExpectedTraceCount".as_ptr(),
                c"GCedWithMultipleComposite::TraceCount()".as_ptr(),
                K_EXPECTED_TRACE_COUNT_2_STATIC.p(),
                &GCedWithMultipleComposite::trace_count(),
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
                        c"../../test/unittests/heap/cppgc/visitor-unittest.cc".as_ptr(),
                        483,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }
}

pub static VISITOR_TEST_DISPATCH_TO_MULTIPLE_COMPOSITE_OBJECTS_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_visitor_test_dispatch_to_multiple_composite_objects_test_test_info() {
    *VISITOR_TEST_DISPATCH_TO_MULTIPLE_COMPOSITE_OBJECTS_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrVisitorTestDispatchToMultipleCompositeObjectsTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"VisitorTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"DispatchToMultipleCompositeObjects".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/heap/cppgc/visitor-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    476,
                );
                t_2.live()
            },
            get_type_id_visitor_test(),
            SuiteApiResolver::<VisitorTest>::get_set_up_case_or_suite_str(
                c"../../test/unittests/heap/cppgc/visitor-unittest.cc".as_ptr(),
                476,
            ),
            SuiteApiResolver::<VisitorTest>::get_tear_down_case_or_suite_str(
                c"../../test/unittests/heap/cppgc/visitor-unittest.cc".as_ptr(),
                476,
            ),
            UniquePtrVisitorTestDispatchToMultipleCompositeObjectsTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<VisitorTestDispatchToMultipleCompositeObjectsTest>>(TestFactoryImplVtable::<VisitorTestDispatchToMultipleCompositeObjectsTest>::new_visitor_test_dispatch_to_multiple_composite_objects_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl VisitorTestDispatchToMultipleCompositeObjectsTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        VisitorTest::construct(this as *mut VisitorTest);
        *(this as *mut *const rt::Table) =
            &raw const VISITOR_TEST_DISPATCH_TO_MULTIPLE_COMPOSITE_OBJECTS_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { VisitorTest::destroy(this as *mut VisitorTest); }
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
    type_info: std::ptr::null(),
    slots: VisitorTestDispatchToMultipleCompositeObjectsTestVtable {
        destroy: VisitorTestDispatchToMultipleCompositeObjectsTest::destroy,
        delete: |p0| unsafe {
            VisitorTestDispatchToMultipleCompositeObjectsTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: VisitorTestDispatchToMultipleCompositeObjectsTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct VisitorTestDispatchMultipleInlinedObjectsWithClearedVtableTest {
    pub base: VisitorTest,
}

impl VisitorTestDispatchMultipleInlinedObjectsWithClearedVtableTest {
    pub unsafe fn test_body(this: *mut Self) {
        let holder = make_garbage_collected_4::<
            usize,
            GCedWithMultipleCompositeUninitializedVtable,
            { CanContainMixins::No as i32 },
        >(
            TestWithHeap::get_allocation_handle(&raw const (*this).base.base.base),
            &mut (GCedWithMultipleComposite::NUM_ELEMENTS / 2),
        );
        let mut visitor = DispatchingVisitor::new();
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<u32, usize>(
                &raw mut gtest_ar,
                c"0u".as_ptr(),
                c"GCedWithMultipleCompositeUninitializedVtable::TraceCount()".as_ptr(),
                &0,
                &GCedWithMultipleCompositeUninitializedVtable::trace_count(),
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
                        c"../../test/unittests/heap/cppgc/visitor-unittest.cc".as_ptr(),
                        491,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        DispatchingVisitor::trace_for_testing::<GCedWithMultipleCompositeUninitializedVtable>(&raw mut visitor, holder);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<usize, usize>(
                &raw mut gtest_ar,
                c"GCedWithMultipleCompositeUninitializedVtable::kExpectedTraceCount / 2".as_ptr(),
                c"GCedWithMultipleCompositeUninitializedVtable::TraceCount()".as_ptr(),
                &(GCedWithMultipleCompositeUninitializedVtable::EXPECTED_TRACE_COUNT / 2),
                &GCedWithMultipleCompositeUninitializedVtable::trace_count(),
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
                        c"../../test/unittests/heap/cppgc/visitor-unittest.cc".as_ptr(),
                        495,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }
}

pub static VISITOR_TEST_DISPATCH_MULTIPLE_INLINED_OBJECTS_WITH_CLEARED_VTABLE_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_visitor_test_dispatch_multiple_inlined_objects_with_cleared_vtable_test_test_info() {
    *VISITOR_TEST_DISPATCH_MULTIPLE_INLINED_OBJECTS_WITH_CLEARED_VTABLE_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrVisitorTestDispatchMultipleInlinedObjectsWithClearedVtableTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"VisitorTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"DispatchMultipleInlinedObjectsWithClearedVtable".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/heap/cppgc/visitor-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    486,
                );
                t_2.live()
            },
            get_type_id_visitor_test(),
            SuiteApiResolver::<VisitorTest>::get_set_up_case_or_suite_str(
                c"../../test/unittests/heap/cppgc/visitor-unittest.cc".as_ptr(),
                486,
            ),
            SuiteApiResolver::<VisitorTest>::get_tear_down_case_or_suite_str(
                c"../../test/unittests/heap/cppgc/visitor-unittest.cc".as_ptr(),
                486,
            ),
            UniquePtrVisitorTestDispatchMultipleInlinedObjectsWithClearedVtableTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<VisitorTestDispatchMultipleInlinedObjectsWithClearedVtableTest>>(TestFactoryImplVtable::<VisitorTestDispatchMultipleInlinedObjectsWithClearedVtableTest>::new_visitor_test_dispatch_multiple_inlined_objects_with_cleared_vtable_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl VisitorTestDispatchMultipleInlinedObjectsWithClearedVtableTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        VisitorTest::construct(this as *mut VisitorTest);
        *(this as *mut *const rt::Table) =
            &raw const VISITOR_TEST_DISPATCH_MULTIPLE_INLINED_OBJECTS_WITH_CLEARED_VTABLE_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { VisitorTest::destroy(this as *mut VisitorTest); }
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
    type_info: std::ptr::null(),
    slots: VisitorTestDispatchMultipleInlinedObjectsWithClearedVtableTestVtable {
        destroy: VisitorTestDispatchMultipleInlinedObjectsWithClearedVtableTest::destroy,
        delete: |p0| unsafe {
            VisitorTestDispatchMultipleInlinedObjectsWithClearedVtableTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: VisitorTestDispatchMultipleInlinedObjectsWithClearedVtableTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));
