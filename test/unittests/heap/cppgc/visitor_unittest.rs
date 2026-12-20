// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/heap/cppgc/visitor-unittest.cc

use crate::include::cppgc::garbage_collected::GarbageCollectedMixin;
use crate::include::cppgc::internal::member_storage::{CompressedPointer, RawPointer};
use crate::include::cppgc::internal::pointer_policies::{DijkstraWriteBarrierPolicy, DisabledCheckingPolicy};
use crate::include::cppgc::liveness_broker::LivenessBroker;
use crate::include::cppgc::member::{
    BasicMember, BasicMember_22e9, BasicMember_501a, BasicMember_GCedMixin_b234, BasicMember_GCed_53e2,
};
use crate::include::cppgc::trace_trait::{TraceDescriptor, TraceTraitBase};
use crate::include::cppgc::visitor::Visitor;
use crate::lib::__functional::hash::__Cr_hash_1c9ed;
use crate::lib::__memory::allocator::allocator;
use crate::lib::__memory::unique_ptr::{
    __Cr_unique_ptr_2343_22343, __Cr_unique_ptr_5538_d5538, __Cr_unique_ptr_71d2_a71d2, __Cr_unique_ptr_7713_17713,
    __Cr_unique_ptr_a8a7_1a4a6f632a3ea8a7, __Cr_unique_ptr_fa69_1fa69, make_unique_T_712, unique_ptr_015c,
    unique_ptr_02e2, unique_ptr_1279, unique_ptr_1b53, unique_ptr_28f0, unique_ptr_3beb, unique_ptr_7c06,
    unique_ptr_831a, unique_ptr_9362, unique_ptr_b0d8, unique_ptr_bcb9, unique_ptr_cb30, unique_ptr_ec17,
};
use crate::lib::string::basic_string;
use crate::opaque::StrongMemberTag;
use crate::src::heap::cppgc_internal::liveness_broker::LivenessBrokerFactory;
use crate::src::heap::cppgc_internal::object_allocator::AllocationHandle;
use crate::src::heap::cppgc_internal::visitor::VisitorBase;
use crate::test_::unittests::copies::include::cppgc::allocation::{
    MakeGarbageCollected_8dcf, MakeGarbageCollected_GCedMixinApplication, MakeGarbageCollected_GCedWithComposite,
    MakeGarbageCollected_GCedWithCompositeWithVtable, MakeGarbageCollected_GCedWithMultipleComposite,
    MakeGarbageCollected_MixinInstanceWithoutTrace, MakeGarbageCollected_a270, MakeGarbageCollected_ab30,
    cppgc_MakeGarbageCollected_GCedWithCustomWeakCallback_AllocationHandle_ref_336_a2edc,
    cppgc_MakeGarbageCollected_GCed_AllocationHandle_ref_336_f4093,
};
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::gtest::{
    CmpHelperNE_u32_usize, CmpHelperNE_void_ptr_void_ptr,
};
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    GetTypeId_TraceTraitTest, GetTypeId_VisitorTest,
};
use crate::test_::unittests::heap::cppgc::tests::{TestSupportingAllocationOnly, TestWithHeap};
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    AssertHelper, EqHelper, Test, TestInfo, Test_Setup_should_be_spelled_SetUp,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::AssertionResult;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_test_part::TestPartResult;
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, SuiteApiResolver, TestFactoryBase, TestFactoryImpl,
};
use crate::third_party::googletest::src::googletest::src::gtest::MakeAndRegisterTestInfo;
use rt::offset_of;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TraceTraitTest {
    pub base: TestSupportingAllocationOnly,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TraceTraitTest_vtable {
    pub destroy: unsafe fn(*mut TraceTraitTest),
    pub delete: unsafe fn(*mut TraceTraitTest),
    pub SetUp: unsafe fn(*mut TraceTraitTest),
    pub TearDown: unsafe fn(*mut TraceTraitTest),
    pub TestBody: unsafe fn(*mut TraceTraitTest),
    pub Setup: unsafe fn(*mut TraceTraitTest) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static TraceTraitTest_VTABLE: rt::Const<(rt::VTable<TraceTraitTest_vtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TraceTraitTest_vtable {
        destroy: TraceTraitTest::dtor,
        delete: |p0| unsafe {
            TraceTraitTest::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: |p0| rt::pure_virtual(),
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl TraceTraitTest {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        TestSupportingAllocationOnly::ctor(this as *mut TestSupportingAllocationOnly);
        *(this as *mut *const rt::Table) = &raw const TraceTraitTest_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        TestSupportingAllocationOnly::dtor(this as *mut TestSupportingAllocationOnly);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct VisitorTest {
    pub base: TestSupportingAllocationOnly,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct VisitorTest_vtable {
    pub destroy: unsafe fn(*mut VisitorTest),
    pub delete: unsafe fn(*mut VisitorTest),
    pub SetUp: unsafe fn(*mut VisitorTest),
    pub TearDown: unsafe fn(*mut VisitorTest),
    pub TestBody: unsafe fn(*mut VisitorTest),
    pub Setup: unsafe fn(*mut VisitorTest) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static VisitorTest_VTABLE: rt::Const<(rt::VTable<VisitorTest_vtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: VisitorTest_vtable {
        destroy: VisitorTest::dtor,
        delete: |p0| unsafe {
            VisitorTest::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: |p0| rt::pure_virtual(),
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl VisitorTest {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        TestSupportingAllocationOnly::ctor(this as *mut TestSupportingAllocationOnly);
        *(this as *mut *const rt::Table) = &raw const VisitorTest_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        TestSupportingAllocationOnly::dtor(this as *mut TestSupportingAllocationOnly);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GCed_vtable {
    pub Trace: unsafe fn(*const GCed, *mut Visitor),
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GCed {
    pub vptr: *const rt::Table,
}

pub static GCed_VTABLE: rt::Const<(rt::VTable<GCed_vtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: GCed_vtable { Trace: GCed::Trace },
},));

impl GCed {
    #[inline]
    pub unsafe fn new() -> Self {
        let this = Self { vptr: &raw const GCed_VTABLE.0.0.slots as *const rt::Table };
        *GCed_trace_callcount.p() = 0;
        this
    }

    #[inline]
    pub unsafe fn Trace(this: *const Self, visitor: *mut Visitor) {
        *GCed_trace_callcount.p() = (*GCed_trace_callcount.p()).wrapping_add(1);
    }
}

pub static GCed_trace_callcount: rt::Global<usize> = rt::Global::zeroed();

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GCedMixin_vtable {
    pub Trace: unsafe fn(*const GCedMixin, *mut Visitor),
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GCedMixin {
    pub base: GarbageCollectedMixin,
}

pub static GCedMixin_VTABLE: rt::Const<(rt::VTable<GCedMixin_vtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: GCedMixin_vtable { Trace: GCedMixin::Trace },
},));

impl GCedMixin {
    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self { base: GarbageCollectedMixin::new() };
        this.base.vptr = &raw const GCedMixin_VTABLE.0.0.slots as *const rt::Table;
        *GCedMixin_trace_callcount.p() = 0;
        this
    }

    #[inline]
    pub unsafe fn Trace(this: *const Self, visitor: *mut Visitor) {
        *GCedMixin_trace_callcount.p() = (*GCedMixin_trace_callcount.p()).wrapping_add(1);
    }
}

pub static GCedMixin_trace_callcount: rt::Global<usize> = rt::Global::zeroed();

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OtherPayload_vtable {
    pub GetDummy: unsafe fn(*const OtherPayload) -> *mut rt::c_void,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OtherPayload {
    pub vptr: *const rt::Table,
}

pub static OtherPayload_VTABLE: rt::Const<(rt::VTable<OtherPayload_vtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: OtherPayload_vtable { GetDummy: OtherPayload::GetDummy },
},));

impl OtherPayload {
    #[inline]
    pub unsafe fn new() -> Self { Self { vptr: &raw const OtherPayload_VTABLE.0.0.slots as *const rt::Table } }

    #[inline]
    pub unsafe fn GetDummy(this: *const Self) -> *mut rt::c_void { std::ptr::null_mut::<rt::c_void>() }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GCedMixinApplication_vtable {
    pub Trace: unsafe fn(*const GCedMixinApplication, *mut Visitor),
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GCedMixinApplication {
    pub base_GCed: GCed,
    pub base_OtherPayload: OtherPayload,
    pub base_GCedMixin: GCedMixin,
}

pub static GCedMixinApplication_VTABLE: rt::Const<(
    rt::VTable<GCedMixinApplication_vtable>,
    rt::VTable<OtherPayload_vtable>,
    rt::VTable<GCedMixin_vtable>,
)> = rt::Const::new((
    rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: GCedMixinApplication_vtable { Trace: GCedMixinApplication::Trace },
    },
    rt::VTable {
        offset_to_top: -(offset_of!(GCedMixinApplication, base_OtherPayload) as isize),
        type_info: std::ptr::null(),
        slots: OtherPayload_vtable { GetDummy: |p0| unsafe { OtherPayload::GetDummy(p0) } },
    },
    rt::VTable {
        offset_to_top: -(offset_of!(GCedMixinApplication, base_GCedMixin) as isize),
        type_info: std::ptr::null(),
        slots: GCedMixin_vtable {
            Trace: |p0, p1| unsafe {
                GCedMixinApplication::Trace(
                    (p0 as *const u8).sub(offset_of!(GCedMixinApplication, base_GCedMixin))
                        as *const GCedMixinApplication,
                    p1,
                )
            },
        },
    },
));

impl GCedMixinApplication {
    #[inline]
    pub unsafe fn new() -> Self {
        let mut this =
            Self { base_GCed: GCed::new(), base_OtherPayload: OtherPayload::new(), base_GCedMixin: GCedMixin::new() };
        this.base_GCed.vptr = &raw const GCedMixinApplication_VTABLE.0.0.slots as *const rt::Table;
        this.base_OtherPayload.vptr = &raw const GCedMixinApplication_VTABLE.0.1.slots as *const rt::Table;
        this.base_GCedMixin.base.vptr = &raw const GCedMixinApplication_VTABLE.0.2.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn Trace(this: *const Self, visitor: *mut Visitor) {
        GCed::Trace(this as *const GCed, visitor);
        GCedMixin::Trace(&raw const (*this).base_GCedMixin, visitor);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TraceTraitTest_GetObjectStartGCed_Test {
    pub base: TraceTraitTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TraceTraitTest_GetObjectStartGCed_Test_vtable {
    pub destroy: unsafe fn(*mut TraceTraitTest_GetObjectStartGCed_Test),
    pub delete: unsafe fn(*mut TraceTraitTest_GetObjectStartGCed_Test),
    pub SetUp: unsafe fn(*mut TraceTraitTest_GetObjectStartGCed_Test),
    pub TearDown: unsafe fn(*mut TraceTraitTest_GetObjectStartGCed_Test),
    pub TestBody: unsafe fn(*mut TraceTraitTest_GetObjectStartGCed_Test),
    pub Setup: unsafe fn(*mut TraceTraitTest_GetObjectStartGCed_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static TraceTraitTest_GetObjectStartGCed_Test_VTABLE: rt::Const<(
    rt::VTable<TraceTraitTest_GetObjectStartGCed_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TraceTraitTest_GetObjectStartGCed_Test_vtable {
        destroy: TraceTraitTest_GetObjectStartGCed_Test::dtor,
        delete: |p0| unsafe {
            TraceTraitTest_GetObjectStartGCed_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: TraceTraitTest_GetObjectStartGCed_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl TraceTraitTest_GetObjectStartGCed_Test {
    pub unsafe fn TestBody(this: *mut Self) {
        let gced = cppgc_MakeGarbageCollected_GCed_AllocationHandle_ref_336_f4093(TestWithHeap::GetAllocationHandle(
            &raw const (*this).base.base.base,
        ));
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::internal_Compare_i8_ptr_i8_ptr_T_void_ptr_ref_1415_3f9ad::<GCed>(
                &raw mut gtest_ar,
                c"gced".as_ptr(),
                c"TraceTrait<GCed>::GetTraceDescriptor(gced).base_object_payload".as_ptr(),
                &raw const gced,
                &TraceTraitBase::<GCed>::internal_GetTraceDescriptor_void_ptr_b2bd3(gced as *const rt::c_void)
                    .base_object_payload,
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
                        c"../../test/unittests/heap/cppgc/visitor-unittest.cc".as_ptr(),
                        66,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
            }
        }
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        TraceTraitTest::ctor(this as *mut TraceTraitTest);
        *(this as *mut *const rt::Table) =
            &raw const TraceTraitTest_GetObjectStartGCed_Test_VTABLE.0.0.slots as *const rt::Table;
    }
}

pub static TraceTraitTest_GetObjectStartGCed_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_TraceTraitTest_GetObjectStartGCed_Test_test_info_() {
    *TraceTraitTest_GetObjectStartGCed_Test_test_info_.start() =
        {
            rt::temp!(t_1, basic_string<i8>);
            rt::temp!(t_3, basic_string<i8>);
            rt::temp!(t_2, CodeLocation);
            rt::temp!(t_4, unique_ptr_28f0);
            <basic_string<i8>>::ctor_0(t_1.p(), c"TraceTraitTest".as_ptr(), rt::zeroed!(allocator<i8>));
            MakeAndRegisterTestInfo(
                t_1.live(),
                c"GetObjectStartGCed".as_ptr(),
                std::ptr::null::<i8>(),
                std::ptr::null::<i8>(),
                {
                    CodeLocation::ctor_string(
                        t_2.p(),
                        {
                            <basic_string<i8>>::ctor_0(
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
                GetTypeId_TraceTraitTest(),
                SuiteApiResolver::<TraceTraitTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_7e335(
                    c"../../test/unittests/heap/cppgc/visitor-unittest.cc".as_ptr(),
                    63,
                ),
                SuiteApiResolver::<TraceTraitTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_6e967(
                    c"../../test/unittests/heap/cppgc/visitor-unittest.cc".as_ptr(),
                    63,
                ),
                unique_ptr_28f0::release({
                    *t_4.p() = make_unique_T_712::<TestFactoryImpl<TraceTraitTest_GetObjectStartGCed_Test>>(
                        TestFactoryImpl::<TraceTraitTest_GetObjectStartGCed_Test>::internal_new_4fb8a(),
                    );
                    t_4.live()
                }) as *mut TestFactoryBase,
            )
        };
}

impl TraceTraitTest_GetObjectStartGCed_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { TraceTraitTest::dtor(this as *mut TraceTraitTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TraceTraitTest_GetObjectStartGCedMixin_Test {
    pub base: TraceTraitTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TraceTraitTest_GetObjectStartGCedMixin_Test_vtable {
    pub destroy: unsafe fn(*mut TraceTraitTest_GetObjectStartGCedMixin_Test),
    pub delete: unsafe fn(*mut TraceTraitTest_GetObjectStartGCedMixin_Test),
    pub SetUp: unsafe fn(*mut TraceTraitTest_GetObjectStartGCedMixin_Test),
    pub TearDown: unsafe fn(*mut TraceTraitTest_GetObjectStartGCedMixin_Test),
    pub TestBody: unsafe fn(*mut TraceTraitTest_GetObjectStartGCedMixin_Test),
    pub Setup: unsafe fn(*mut TraceTraitTest_GetObjectStartGCedMixin_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static TraceTraitTest_GetObjectStartGCedMixin_Test_VTABLE: rt::Const<(
    rt::VTable<TraceTraitTest_GetObjectStartGCedMixin_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TraceTraitTest_GetObjectStartGCedMixin_Test_vtable {
        destroy: TraceTraitTest_GetObjectStartGCedMixin_Test::dtor,
        delete: |p0| unsafe {
            TraceTraitTest_GetObjectStartGCedMixin_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: TraceTraitTest_GetObjectStartGCedMixin_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl TraceTraitTest_GetObjectStartGCedMixin_Test {
    pub unsafe fn TestBody(this: *mut Self) {
        let gced_mixin_app = MakeGarbageCollected_GCedMixinApplication(TestWithHeap::GetAllocationHandle(
            &raw const (*this).base.base.base,
        ));
        let gced_mixin: *mut GCedMixin = if gced_mixin_app.is_null() {
            std::ptr::null_mut::<GCedMixin>()
        } else {
            &raw mut (*gced_mixin_app).base_GCedMixin
        };
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::internal_Compare_i8_ptr_i8_ptr_T_void_ptr_ref_1415_3f9ad::<GCedMixinApplication>(
                &raw mut gtest_ar,
                c"gced_mixin_app".as_ptr(),
                c"TraceTrait<GCedMixin>::GetTraceDescriptor(gced_mixin) .base_object_payload".as_ptr(),
                &raw const gced_mixin_app,
                &TraceTraitBase::<GCedMixin>::internal_GetTraceDescriptor_void_ptr_7fd75(
                    gced_mixin as *const rt::c_void,
                )
                .base_object_payload,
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
                        c"../../test/unittests/heap/cppgc/visitor-unittest.cc".as_ptr(),
                        75,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
            }
        }
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        TraceTraitTest::ctor(this as *mut TraceTraitTest);
        *(this as *mut *const rt::Table) =
            &raw const TraceTraitTest_GetObjectStartGCedMixin_Test_VTABLE.0.0.slots as *const rt::Table;
    }
}

pub static TraceTraitTest_GetObjectStartGCedMixin_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_TraceTraitTest_GetObjectStartGCedMixin_Test_test_info_() {
    *TraceTraitTest_GetObjectStartGCedMixin_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_015c);
        <basic_string<i8>>::ctor_0(t_1.p(), c"TraceTraitTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"GetObjectStartGCedMixin".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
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
            GetTypeId_TraceTraitTest(),
            SuiteApiResolver::<TraceTraitTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_7e335(
                c"../../test/unittests/heap/cppgc/visitor-unittest.cc".as_ptr(),
                69,
            ),
            SuiteApiResolver::<TraceTraitTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_6e967(
                c"../../test/unittests/heap/cppgc/visitor-unittest.cc".as_ptr(),
                69,
            ),
            unique_ptr_015c::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<TraceTraitTest_GetObjectStartGCedMixin_Test>>(
                    TestFactoryImpl::<TraceTraitTest_GetObjectStartGCedMixin_Test>::internal_new_655ec(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl TraceTraitTest_GetObjectStartGCedMixin_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { TraceTraitTest::dtor(this as *mut TraceTraitTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TraceTraitTest_TraceGCed_Test {
    pub base: TraceTraitTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TraceTraitTest_TraceGCed_Test_vtable {
    pub destroy: unsafe fn(*mut TraceTraitTest_TraceGCed_Test),
    pub delete: unsafe fn(*mut TraceTraitTest_TraceGCed_Test),
    pub SetUp: unsafe fn(*mut TraceTraitTest_TraceGCed_Test),
    pub TearDown: unsafe fn(*mut TraceTraitTest_TraceGCed_Test),
    pub TestBody: unsafe fn(*mut TraceTraitTest_TraceGCed_Test),
    pub Setup: unsafe fn(*mut TraceTraitTest_TraceGCed_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static TraceTraitTest_TraceGCed_Test_VTABLE: rt::Const<(rt::VTable<TraceTraitTest_TraceGCed_Test_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: TraceTraitTest_TraceGCed_Test_vtable {
            destroy: TraceTraitTest_TraceGCed_Test::dtor,
            delete: |p0| unsafe {
                TraceTraitTest_TraceGCed_Test::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
            TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
            TestBody: TraceTraitTest_TraceGCed_Test::TestBody,
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        },
    },));

impl TraceTraitTest_TraceGCed_Test {
    pub unsafe fn TestBody(this: *mut Self) {
        let gced = cppgc_MakeGarbageCollected_GCed_AllocationHandle_ref_336_f4093(TestWithHeap::GetAllocationHandle(
            &raw const (*this).base.base.base,
        ));
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_u32_usize(
                &raw mut gtest_ar,
                c"0u".as_ptr(),
                c"GCed::trace_callcount".as_ptr(),
                &0,
                GCed_trace_callcount.p(),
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
                        c"../../test/unittests/heap/cppgc/visitor-unittest.cc".as_ptr(),
                        80,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
            }
        }
        TraceTraitBase::<GCed>::internal_Trace_Visitor_ptr_void_ptr_020bf(
            std::ptr::null_mut::<Visitor>(),
            gced as *const rt::c_void,
        );
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_u32_usize(
                &raw mut gtest_ar,
                c"1u".as_ptr(),
                c"GCed::trace_callcount".as_ptr(),
                &1,
                GCed_trace_callcount.p(),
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
                        c"../../test/unittests/heap/cppgc/visitor-unittest.cc".as_ptr(),
                        82,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_6.live(), a_5);
                }
            }
        }
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        TraceTraitTest::ctor(this as *mut TraceTraitTest);
        *(this as *mut *const rt::Table) =
            &raw const TraceTraitTest_TraceGCed_Test_VTABLE.0.0.slots as *const rt::Table;
    }
}

pub static TraceTraitTest_TraceGCed_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_TraceTraitTest_TraceGCed_Test_test_info_() {
    *TraceTraitTest_TraceGCed_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_b0d8);
        <basic_string<i8>>::ctor_0(t_1.p(), c"TraceTraitTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"TraceGCed".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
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
            GetTypeId_TraceTraitTest(),
            SuiteApiResolver::<TraceTraitTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_7e335(
                c"../../test/unittests/heap/cppgc/visitor-unittest.cc".as_ptr(),
                78,
            ),
            SuiteApiResolver::<TraceTraitTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_6e967(
                c"../../test/unittests/heap/cppgc/visitor-unittest.cc".as_ptr(),
                78,
            ),
            unique_ptr_b0d8::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<TraceTraitTest_TraceGCed_Test>>(TestFactoryImpl::<
                    TraceTraitTest_TraceGCed_Test,
                >::internal_new_6d07e(
                ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl TraceTraitTest_TraceGCed_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { TraceTraitTest::dtor(this as *mut TraceTraitTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TraceTraitTest_TraceGCedMixin_Test {
    pub base: TraceTraitTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TraceTraitTest_TraceGCedMixin_Test_vtable {
    pub destroy: unsafe fn(*mut TraceTraitTest_TraceGCedMixin_Test),
    pub delete: unsafe fn(*mut TraceTraitTest_TraceGCedMixin_Test),
    pub SetUp: unsafe fn(*mut TraceTraitTest_TraceGCedMixin_Test),
    pub TearDown: unsafe fn(*mut TraceTraitTest_TraceGCedMixin_Test),
    pub TestBody: unsafe fn(*mut TraceTraitTest_TraceGCedMixin_Test),
    pub Setup: unsafe fn(*mut TraceTraitTest_TraceGCedMixin_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static TraceTraitTest_TraceGCedMixin_Test_VTABLE: rt::Const<(
    rt::VTable<TraceTraitTest_TraceGCedMixin_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TraceTraitTest_TraceGCedMixin_Test_vtable {
        destroy: TraceTraitTest_TraceGCedMixin_Test::dtor,
        delete: |p0| unsafe {
            TraceTraitTest_TraceGCedMixin_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: TraceTraitTest_TraceGCedMixin_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl TraceTraitTest_TraceGCedMixin_Test {
    pub unsafe fn TestBody(this: *mut Self) {
        let gced_mixin_app = MakeGarbageCollected_GCedMixinApplication(TestWithHeap::GetAllocationHandle(
            &raw const (*this).base.base.base,
        ));
        let gced_mixin: *mut GCedMixin = if gced_mixin_app.is_null() {
            std::ptr::null_mut::<GCedMixin>()
        } else {
            &raw mut (*gced_mixin_app).base_GCedMixin
        };
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_u32_usize(
                &raw mut gtest_ar,
                c"0u".as_ptr(),
                c"GCed::trace_callcount".as_ptr(),
                &0,
                GCed_trace_callcount.p(),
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
                        c"../../test/unittests/heap/cppgc/visitor-unittest.cc".as_ptr(),
                        89,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
            }
        }
        TraceTraitBase::<GCedMixin>::internal_Trace_Visitor_ptr_void_ptr_5100c(
            std::ptr::null_mut::<Visitor>(),
            gced_mixin as *const rt::c_void,
        );
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_u32_usize(
                &raw mut gtest_ar,
                c"1u".as_ptr(),
                c"GCed::trace_callcount".as_ptr(),
                &1,
                GCed_trace_callcount.p(),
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
                        c"../../test/unittests/heap/cppgc/visitor-unittest.cc".as_ptr(),
                        91,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_6.live(), a_5);
                }
            }
        }
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        TraceTraitTest::ctor(this as *mut TraceTraitTest);
        *(this as *mut *const rt::Table) =
            &raw const TraceTraitTest_TraceGCedMixin_Test_VTABLE.0.0.slots as *const rt::Table;
    }
}

pub static TraceTraitTest_TraceGCedMixin_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_TraceTraitTest_TraceGCedMixin_Test_test_info_() {
    *TraceTraitTest_TraceGCedMixin_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_1b53);
        <basic_string<i8>>::ctor_0(t_1.p(), c"TraceTraitTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"TraceGCedMixin".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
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
            GetTypeId_TraceTraitTest(),
            SuiteApiResolver::<TraceTraitTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_7e335(
                c"../../test/unittests/heap/cppgc/visitor-unittest.cc".as_ptr(),
                85,
            ),
            SuiteApiResolver::<TraceTraitTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_6e967(
                c"../../test/unittests/heap/cppgc/visitor-unittest.cc".as_ptr(),
                85,
            ),
            unique_ptr_1b53::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<TraceTraitTest_TraceGCedMixin_Test>>(TestFactoryImpl::<
                    TraceTraitTest_TraceGCedMixin_Test,
                >::internal_new_7d4ad(
                ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl TraceTraitTest_TraceGCedMixin_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { TraceTraitTest::dtor(this as *mut TraceTraitTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TraceTraitTest_TraceGCedThroughTraceDescriptor_Test {
    pub base: TraceTraitTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TraceTraitTest_TraceGCedThroughTraceDescriptor_Test_vtable {
    pub destroy: unsafe fn(*mut TraceTraitTest_TraceGCedThroughTraceDescriptor_Test),
    pub delete: unsafe fn(*mut TraceTraitTest_TraceGCedThroughTraceDescriptor_Test),
    pub SetUp: unsafe fn(*mut TraceTraitTest_TraceGCedThroughTraceDescriptor_Test),
    pub TearDown: unsafe fn(*mut TraceTraitTest_TraceGCedThroughTraceDescriptor_Test),
    pub TestBody: unsafe fn(*mut TraceTraitTest_TraceGCedThroughTraceDescriptor_Test),
    pub Setup:
        unsafe fn(*mut TraceTraitTest_TraceGCedThroughTraceDescriptor_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static TraceTraitTest_TraceGCedThroughTraceDescriptor_Test_VTABLE: rt::Const<(
    rt::VTable<TraceTraitTest_TraceGCedThroughTraceDescriptor_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TraceTraitTest_TraceGCedThroughTraceDescriptor_Test_vtable {
        destroy: TraceTraitTest_TraceGCedThroughTraceDescriptor_Test::dtor,
        delete: |p0| unsafe {
            TraceTraitTest_TraceGCedThroughTraceDescriptor_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: TraceTraitTest_TraceGCedThroughTraceDescriptor_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl TraceTraitTest_TraceGCedThroughTraceDescriptor_Test {
    pub unsafe fn TestBody(this: *mut Self) {
        let gced = cppgc_MakeGarbageCollected_GCed_AllocationHandle_ref_336_f4093(TestWithHeap::GetAllocationHandle(
            &raw const (*this).base.base.base,
        ));
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_u32_usize(
                &raw mut gtest_ar,
                c"0u".as_ptr(),
                c"GCed::trace_callcount".as_ptr(),
                &0,
                GCed_trace_callcount.p(),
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
                        c"../../test/unittests/heap/cppgc/visitor-unittest.cc".as_ptr(),
                        96,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
            }
        }
        let desc = TraceTraitBase::<GCed>::internal_GetTraceDescriptor_void_ptr_b2bd3(gced as *const rt::c_void);
        rt::known(desc.callback)(std::ptr::null_mut::<Visitor>(), desc.base_object_payload);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_u32_usize(
                &raw mut gtest_ar,
                c"1u".as_ptr(),
                c"GCed::trace_callcount".as_ptr(),
                &1,
                GCed_trace_callcount.p(),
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
                        c"../../test/unittests/heap/cppgc/visitor-unittest.cc".as_ptr(),
                        99,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_6.live(), a_5);
                }
            }
        }
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        TraceTraitTest::ctor(this as *mut TraceTraitTest);
        *(this as *mut *const rt::Table) =
            &raw const TraceTraitTest_TraceGCedThroughTraceDescriptor_Test_VTABLE.0.0.slots as *const rt::Table;
    }
}

pub static TraceTraitTest_TraceGCedThroughTraceDescriptor_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_TraceTraitTest_TraceGCedThroughTraceDescriptor_Test_test_info_() {
    *TraceTraitTest_TraceGCedThroughTraceDescriptor_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_bcb9);
        <basic_string<i8>>::ctor_0(t_1.p(), c"TraceTraitTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"TraceGCedThroughTraceDescriptor".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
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
            GetTypeId_TraceTraitTest(),
            SuiteApiResolver::<TraceTraitTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_7e335(
                c"../../test/unittests/heap/cppgc/visitor-unittest.cc".as_ptr(),
                94,
            ),
            SuiteApiResolver::<TraceTraitTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_6e967(
                c"../../test/unittests/heap/cppgc/visitor-unittest.cc".as_ptr(),
                94,
            ),
            unique_ptr_bcb9::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<TraceTraitTest_TraceGCedThroughTraceDescriptor_Test>>(
                    TestFactoryImpl::<TraceTraitTest_TraceGCedThroughTraceDescriptor_Test>::internal_new_0686d(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl TraceTraitTest_TraceGCedThroughTraceDescriptor_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { TraceTraitTest::dtor(this as *mut TraceTraitTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TraceTraitTest_TraceGCedMixinThroughTraceDescriptor_Test {
    pub base: TraceTraitTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TraceTraitTest_TraceGCedMixinThroughTraceDescriptor_Test_vtable {
    pub destroy: unsafe fn(*mut TraceTraitTest_TraceGCedMixinThroughTraceDescriptor_Test),
    pub delete: unsafe fn(*mut TraceTraitTest_TraceGCedMixinThroughTraceDescriptor_Test),
    pub SetUp: unsafe fn(*mut TraceTraitTest_TraceGCedMixinThroughTraceDescriptor_Test),
    pub TearDown: unsafe fn(*mut TraceTraitTest_TraceGCedMixinThroughTraceDescriptor_Test),
    pub TestBody: unsafe fn(*mut TraceTraitTest_TraceGCedMixinThroughTraceDescriptor_Test),
    pub Setup: unsafe fn(
        *mut TraceTraitTest_TraceGCedMixinThroughTraceDescriptor_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static TraceTraitTest_TraceGCedMixinThroughTraceDescriptor_Test_VTABLE: rt::Const<(
    rt::VTable<TraceTraitTest_TraceGCedMixinThroughTraceDescriptor_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TraceTraitTest_TraceGCedMixinThroughTraceDescriptor_Test_vtable {
        destroy: TraceTraitTest_TraceGCedMixinThroughTraceDescriptor_Test::dtor,
        delete: |p0| unsafe {
            TraceTraitTest_TraceGCedMixinThroughTraceDescriptor_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: TraceTraitTest_TraceGCedMixinThroughTraceDescriptor_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl TraceTraitTest_TraceGCedMixinThroughTraceDescriptor_Test {
    pub unsafe fn TestBody(this: *mut Self) {
        let gced_mixin_app = MakeGarbageCollected_GCedMixinApplication(TestWithHeap::GetAllocationHandle(
            &raw const (*this).base.base.base,
        ));
        let gced_mixin: *mut GCedMixin = if gced_mixin_app.is_null() {
            std::ptr::null_mut::<GCedMixin>()
        } else {
            &raw mut (*gced_mixin_app).base_GCedMixin
        };
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_u32_usize(
                &raw mut gtest_ar,
                c"0u".as_ptr(),
                c"GCed::trace_callcount".as_ptr(),
                &0,
                GCed_trace_callcount.p(),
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
                        c"../../test/unittests/heap/cppgc/visitor-unittest.cc".as_ptr(),
                        106,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
            }
        }
        let desc =
            TraceTraitBase::<GCedMixin>::internal_GetTraceDescriptor_void_ptr_7fd75(gced_mixin as *const rt::c_void);
        rt::known(desc.callback)(std::ptr::null_mut::<Visitor>(), desc.base_object_payload);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_u32_usize(
                &raw mut gtest_ar,
                c"1u".as_ptr(),
                c"GCed::trace_callcount".as_ptr(),
                &1,
                GCed_trace_callcount.p(),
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
                        c"../../test/unittests/heap/cppgc/visitor-unittest.cc".as_ptr(),
                        109,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_6.live(), a_5);
                }
            }
        }
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        TraceTraitTest::ctor(this as *mut TraceTraitTest);
        *(this as *mut *const rt::Table) =
            &raw const TraceTraitTest_TraceGCedMixinThroughTraceDescriptor_Test_VTABLE.0.0.slots as *const rt::Table;
    }
}

pub static TraceTraitTest_TraceGCedMixinThroughTraceDescriptor_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_TraceTraitTest_TraceGCedMixinThroughTraceDescriptor_Test_test_info_() {
    *TraceTraitTest_TraceGCedMixinThroughTraceDescriptor_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_3beb);
        <basic_string<i8>>::ctor_0(t_1.p(), c"TraceTraitTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"TraceGCedMixinThroughTraceDescriptor".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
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
            GetTypeId_TraceTraitTest(),
            SuiteApiResolver::<TraceTraitTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_7e335(
                c"../../test/unittests/heap/cppgc/visitor-unittest.cc".as_ptr(),
                102,
            ),
            SuiteApiResolver::<TraceTraitTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_6e967(
                c"../../test/unittests/heap/cppgc/visitor-unittest.cc".as_ptr(),
                102,
            ),
            unique_ptr_3beb::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<TraceTraitTest_TraceGCedMixinThroughTraceDescriptor_Test>>(
                    TestFactoryImpl::<TraceTraitTest_TraceGCedMixinThroughTraceDescriptor_Test>::internal_new_ffc34(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl TraceTraitTest_TraceGCedMixinThroughTraceDescriptor_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { TraceTraitTest::dtor(this as *mut TraceTraitTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MixinInstanceWithoutTrace_vtable {
    pub Trace: unsafe fn(*const MixinInstanceWithoutTrace, *mut Visitor),
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MixinInstanceWithoutTrace {
    pub base: GCedMixin,
}

pub static MixinInstanceWithoutTrace_VTABLE: rt::Const<(rt::VTable<MixinInstanceWithoutTrace_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: MixinInstanceWithoutTrace_vtable {
            Trace: |p0, p1| unsafe { GCedMixin::Trace(p0 as *const GCedMixin, p1) },
        },
    },));

impl MixinInstanceWithoutTrace {
    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self { base: GCedMixin::new() };
        this.base.base.vptr = &raw const MixinInstanceWithoutTrace_VTABLE.0.0.slots as *const rt::Table;
        this
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TraceTraitTest_MixinInstanceWithoutTrace_Test {
    pub base: TraceTraitTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TraceTraitTest_MixinInstanceWithoutTrace_Test_vtable {
    pub destroy: unsafe fn(*mut TraceTraitTest_MixinInstanceWithoutTrace_Test),
    pub delete: unsafe fn(*mut TraceTraitTest_MixinInstanceWithoutTrace_Test),
    pub SetUp: unsafe fn(*mut TraceTraitTest_MixinInstanceWithoutTrace_Test),
    pub TearDown: unsafe fn(*mut TraceTraitTest_MixinInstanceWithoutTrace_Test),
    pub TestBody: unsafe fn(*mut TraceTraitTest_MixinInstanceWithoutTrace_Test),
    pub Setup: unsafe fn(*mut TraceTraitTest_MixinInstanceWithoutTrace_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static TraceTraitTest_MixinInstanceWithoutTrace_Test_VTABLE: rt::Const<(
    rt::VTable<TraceTraitTest_MixinInstanceWithoutTrace_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TraceTraitTest_MixinInstanceWithoutTrace_Test_vtable {
        destroy: TraceTraitTest_MixinInstanceWithoutTrace_Test::dtor,
        delete: |p0| unsafe {
            TraceTraitTest_MixinInstanceWithoutTrace_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: TraceTraitTest_MixinInstanceWithoutTrace_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl TraceTraitTest_MixinInstanceWithoutTrace_Test {
    pub unsafe fn TestBody(this: *mut Self) {
        // Verify that a mixin instance without any traceable
        // references inherits the mixin's trace implementation.
        let mixin_without_trace = MakeGarbageCollected_MixinInstanceWithoutTrace(TestWithHeap::GetAllocationHandle(
            &raw const (*this).base.base.base,
        ));
        let mixin = mixin_without_trace as *mut GCedMixin;
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_u32_usize(
                &raw mut gtest_ar,
                c"0u".as_ptr(),
                c"GCedMixin::trace_callcount".as_ptr(),
                &0,
                GCedMixin_trace_callcount.p(),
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
                        c"../../test/unittests/heap/cppgc/visitor-unittest.cc".as_ptr(),
                        124,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
            }
        }
        let mixin_without_trace_desc =
            TraceTraitBase::<MixinInstanceWithoutTrace>::internal_GetTraceDescriptor_void_ptr_76967(
                mixin_without_trace as *const rt::c_void,
            );
        let mixin_desc =
            TraceTraitBase::<GCedMixin>::internal_GetTraceDescriptor_void_ptr_7fd75(mixin as *const rt::c_void);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::internal_Compare_fn_fn_i8_ptr_i8_ptr_fn_ref_fn_ref_1415_f413b(
                &raw mut gtest_ar,
                c"mixin_without_trace_desc.callback".as_ptr(),
                c"mixin_desc.callback".as_ptr(),
                &raw const mixin_without_trace_desc.callback,
                &raw const mixin_desc.callback,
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
                        c"../../test/unittests/heap/cppgc/visitor-unittest.cc".as_ptr(),
                        129,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_6.live(), a_5);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_const_void_ptr_const_void_ptr(
                &raw mut gtest_ar,
                c"mixin_without_trace_desc.base_object_payload".as_ptr(),
                c"mixin_desc.base_object_payload".as_ptr(),
                &raw const mixin_without_trace_desc.base_object_payload,
                &raw const mixin_desc.base_object_payload,
            );
            let _gtest_ar_3 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_7, Message);
                    rt::temp!(t_9, AssertHelper);
                    Message::ctor(t_7.p());
                    let a_8 = t_7.live() as *const Message;
                    AssertHelper::ctor(
                        t_9.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/heap/cppgc/visitor-unittest.cc".as_ptr(),
                        131,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_9.live(), a_8);
                }
            }
        }
        let desc = TraceTraitBase::<MixinInstanceWithoutTrace>::internal_GetTraceDescriptor_void_ptr_76967(
            mixin_without_trace as *const rt::c_void,
        );
        rt::known(desc.callback)(std::ptr::null_mut::<Visitor>(), desc.base_object_payload);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_u32_usize(
                &raw mut gtest_ar,
                c"1u".as_ptr(),
                c"GCedMixin::trace_callcount".as_ptr(),
                &1,
                GCedMixin_trace_callcount.p(),
            );
            let _gtest_ar_4 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_10, Message);
                    rt::temp!(t_12, AssertHelper);
                    Message::ctor(t_10.p());
                    let a_11 = t_10.live() as *const Message;
                    AssertHelper::ctor(
                        t_12.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/heap/cppgc/visitor-unittest.cc".as_ptr(),
                        136,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_12.live(), a_11);
                }
            }
        }
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        TraceTraitTest::ctor(this as *mut TraceTraitTest);
        *(this as *mut *const rt::Table) =
            &raw const TraceTraitTest_MixinInstanceWithoutTrace_Test_VTABLE.0.0.slots as *const rt::Table;
    }
}

pub static TraceTraitTest_MixinInstanceWithoutTrace_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_TraceTraitTest_MixinInstanceWithoutTrace_Test_test_info_() {
    *TraceTraitTest_MixinInstanceWithoutTrace_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, __Cr_unique_ptr_fa69_1fa69);
        <basic_string<i8>>::ctor_0(t_1.p(), c"TraceTraitTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"MixinInstanceWithoutTrace".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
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
            GetTypeId_TraceTraitTest(),
            SuiteApiResolver::<TraceTraitTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_7e335(
                c"../../test/unittests/heap/cppgc/visitor-unittest.cc".as_ptr(),
                118,
            ),
            SuiteApiResolver::<TraceTraitTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_6e967(
                c"../../test/unittests/heap/cppgc/visitor-unittest.cc".as_ptr(),
                118,
            ),
            __Cr_unique_ptr_fa69_1fa69::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<TraceTraitTest_MixinInstanceWithoutTrace_Test>>(
                    TestFactoryImpl::<TraceTraitTest_MixinInstanceWithoutTrace_Test>::internal_new_d8d0b(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl TraceTraitTest_MixinInstanceWithoutTrace_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { TraceTraitTest::dtor(this as *mut TraceTraitTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DispatchingVisitor {
    pub base: VisitorBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DispatchingVisitor_vtable {
    pub destroy: unsafe fn(*mut DispatchingVisitor),
    pub delete: unsafe fn(*mut DispatchingVisitor),
    pub RegisterWeakCallback: unsafe fn(
        *mut DispatchingVisitor,
        Option<unsafe fn(*const LivenessBroker, *const rt::c_void)>,
        *const rt::c_void,
    ),
    pub DeferTraceToMutatorThreadIfConcurrent: unsafe fn(
        *mut DispatchingVisitor,
        *const rt::c_void,
        Option<unsafe fn(*mut Visitor, *const rt::c_void)>,
        usize,
    ) -> bool,
    pub IsConcurrent: unsafe fn(*const DispatchingVisitor) -> bool,
    pub Visit: unsafe fn(*mut DispatchingVisitor, *const rt::c_void, TraceDescriptor),
    pub VisitWeak: unsafe fn(
        *mut DispatchingVisitor,
        *const rt::c_void,
        TraceDescriptor,
        Option<unsafe fn(*const LivenessBroker, *const rt::c_void)>,
        *const rt::c_void,
    ),
    pub VisitEphemeron: unsafe fn(*mut DispatchingVisitor, *const rt::c_void, *const rt::c_void, TraceDescriptor),
    pub VisitWeakContainer: unsafe fn(
        *mut DispatchingVisitor,
        *const rt::c_void,
        TraceDescriptor,
        TraceDescriptor,
        Option<unsafe fn(*const LivenessBroker, *const rt::c_void)>,
        *const rt::c_void,
    ),
    pub HandleMovableReference: unsafe fn(*mut DispatchingVisitor, *mut *const rt::c_void),
    pub VisitMultipleUncompressedMember: unsafe fn(
        *mut DispatchingVisitor,
        *const rt::c_void,
        usize,
        Option<unsafe fn(*const rt::c_void) -> TraceDescriptor>,
    ),
    pub VisitMultipleCompressedMember: unsafe fn(
        *mut DispatchingVisitor,
        *const rt::c_void,
        usize,
        Option<unsafe fn(*const rt::c_void) -> TraceDescriptor>,
    ),
}

pub static DispatchingVisitor_VTABLE: rt::Const<(rt::VTable<DispatchingVisitor_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: DispatchingVisitor_vtable {
            destroy: DispatchingVisitor::dtor,
            delete: |p0| unsafe {
                DispatchingVisitor::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            RegisterWeakCallback: |p0, p1, p2| unsafe { Visitor::RegisterWeakCallback(p0 as *mut Visitor, p1, p2) },
            DeferTraceToMutatorThreadIfConcurrent: |p0, p1, p2, p3| unsafe {
                Visitor::DeferTraceToMutatorThreadIfConcurrent(p0 as *mut Visitor, p1, p2, p3)
            },
            IsConcurrent: |p0| unsafe { Visitor::IsConcurrent(p0 as *const Visitor) },
            Visit: DispatchingVisitor::Visit,
            VisitWeak: |p0, p1, p2, p3, p4| unsafe { Visitor::VisitWeak(p0 as *mut Visitor, p1, p2, p3, p4) },
            VisitEphemeron: |p0, p1, p2, p3| unsafe { Visitor::VisitEphemeron(p0 as *mut Visitor, p1, p2, p3) },
            VisitWeakContainer: |p0, p1, p2, p3, p4, p5| unsafe {
                Visitor::VisitWeakContainer(p0 as *mut Visitor, p1, p2, p3, p4, p5)
            },
            HandleMovableReference: |p0, p1| unsafe { Visitor::HandleMovableReference(p0 as *mut Visitor, p1) },
            VisitMultipleUncompressedMember: |p0, p1, p2, p3| unsafe {
                Visitor::VisitMultipleUncompressedMember(p0 as *mut Visitor, p1, p2, p3)
            },
            VisitMultipleCompressedMember: |p0, p1, p2, p3| unsafe {
                Visitor::VisitMultipleCompressedMember(p0 as *mut Visitor, p1, p2, p3)
            },
        },
    },));

impl DispatchingVisitor {
    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self { base: VisitorBase::new() };
        this.base.base.vptr = &raw const DispatchingVisitor_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { VisitorBase::dtor(this as *mut VisitorBase); }

    #[inline]
    pub unsafe fn TraceForTesting_GCed(this: *mut Self, t: *mut GCed) {
        VisitorBase::TraceRawForTesting_GCed(&raw mut (*this).base.base, t);
    }

    #[inline]
    pub unsafe fn TraceForTesting_GCedMixin(this: *mut Self, t: *mut GCedMixin) {
        VisitorBase::TraceRawForTesting_GCedMixin(&raw mut (*this).base.base, t);
    }

    #[inline]
    pub unsafe fn TraceForTesting_GCedWithComposite(this: *mut Self, t: *mut GCedWithComposite) {
        VisitorBase::TraceRawForTesting_GCedWithComposite(&raw mut (*this).base.base, t);
    }

    #[inline]
    pub unsafe fn TraceForTesting_GCedWithCompositeWithVtable(this: *mut Self, t: *mut GCedWithCompositeWithVtable) {
        VisitorBase::TraceRawForTesting_GCedWithCompositeWithVtable(&raw mut (*this).base.base, t);
    }

    #[inline]
    pub unsafe fn TraceForTesting_GCedWithMultipleComposite(this: *mut Self, t: *mut GCedWithMultipleComposite) {
        VisitorBase::TraceRawForTesting_GCedWithMultipleComposite(&raw mut (*this).base.base, t);
    }

    #[inline]
    pub unsafe fn TraceForTesting_2589(this: *mut Self, t: *mut GCedWithMultipleCompositeUninitializedVtable) {
        VisitorBase::TraceRawForTesting_db89(&raw mut (*this).base.base, t);
    }

    #[inline]
    pub unsafe fn TraceForTesting_57f0(this: *mut Self, t: *mut GCedWithMultipleMember<CompressedPointer>) {
        VisitorBase::TraceRawForTesting_f88e(&raw mut (*this).base.base, t);
    }

    #[inline]
    pub unsafe fn TraceForTesting_8162(this: *mut Self, t: *mut GCedWithMultipleMember<RawPointer>) {
        VisitorBase::TraceRawForTesting_36a1(&raw mut (*this).base.base, t);
    }

    #[inline]
    pub unsafe fn Visit(this: *mut Self, t: *const rt::c_void, desc: TraceDescriptor) {
        rt::known(desc.callback)(&raw mut (*this).base.base, desc.base_object_payload);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CheckingVisitor {
    pub base: DispatchingVisitor,
    pub object_: *const rt::c_void,
    pub payload_: *const rt::c_void,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CheckingVisitor_vtable {
    pub destroy: unsafe fn(*mut CheckingVisitor),
    pub delete: unsafe fn(*mut CheckingVisitor),
    pub RegisterWeakCallback:
        unsafe fn(*mut CheckingVisitor, Option<unsafe fn(*const LivenessBroker, *const rt::c_void)>, *const rt::c_void),
    pub DeferTraceToMutatorThreadIfConcurrent: unsafe fn(
        *mut CheckingVisitor,
        *const rt::c_void,
        Option<unsafe fn(*mut Visitor, *const rt::c_void)>,
        usize,
    ) -> bool,
    pub IsConcurrent: unsafe fn(*const CheckingVisitor) -> bool,
    pub Visit: unsafe fn(*mut CheckingVisitor, *const rt::c_void, TraceDescriptor),
    pub VisitWeak: unsafe fn(
        *mut CheckingVisitor,
        *const rt::c_void,
        TraceDescriptor,
        Option<unsafe fn(*const LivenessBroker, *const rt::c_void)>,
        *const rt::c_void,
    ),
    pub VisitEphemeron: unsafe fn(*mut CheckingVisitor, *const rt::c_void, *const rt::c_void, TraceDescriptor),
    pub VisitWeakContainer: unsafe fn(
        *mut CheckingVisitor,
        *const rt::c_void,
        TraceDescriptor,
        TraceDescriptor,
        Option<unsafe fn(*const LivenessBroker, *const rt::c_void)>,
        *const rt::c_void,
    ),
    pub HandleMovableReference: unsafe fn(*mut CheckingVisitor, *mut *const rt::c_void),
    pub VisitMultipleUncompressedMember: unsafe fn(
        *mut CheckingVisitor,
        *const rt::c_void,
        usize,
        Option<unsafe fn(*const rt::c_void) -> TraceDescriptor>,
    ),
    pub VisitMultipleCompressedMember: unsafe fn(
        *mut CheckingVisitor,
        *const rt::c_void,
        usize,
        Option<unsafe fn(*const rt::c_void) -> TraceDescriptor>,
    ),
}

pub static CheckingVisitor_VTABLE: rt::Const<(rt::VTable<CheckingVisitor_vtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: CheckingVisitor_vtable {
        destroy: CheckingVisitor::dtor,
        delete: |p0| unsafe {
            CheckingVisitor::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        RegisterWeakCallback: |p0, p1, p2| unsafe { Visitor::RegisterWeakCallback(p0 as *mut Visitor, p1, p2) },
        DeferTraceToMutatorThreadIfConcurrent: |p0, p1, p2, p3| unsafe {
            Visitor::DeferTraceToMutatorThreadIfConcurrent(p0 as *mut Visitor, p1, p2, p3)
        },
        IsConcurrent: |p0| unsafe { Visitor::IsConcurrent(p0 as *const Visitor) },
        Visit: CheckingVisitor::Visit,
        VisitWeak: CheckingVisitor::VisitWeak,
        VisitEphemeron: |p0, p1, p2, p3| unsafe { Visitor::VisitEphemeron(p0 as *mut Visitor, p1, p2, p3) },
        VisitWeakContainer: |p0, p1, p2, p3, p4, p5| unsafe {
            Visitor::VisitWeakContainer(p0 as *mut Visitor, p1, p2, p3, p4, p5)
        },
        HandleMovableReference: |p0, p1| unsafe { Visitor::HandleMovableReference(p0 as *mut Visitor, p1) },
        VisitMultipleUncompressedMember: |p0, p1, p2, p3| unsafe {
            Visitor::VisitMultipleUncompressedMember(p0 as *mut Visitor, p1, p2, p3)
        },
        VisitMultipleCompressedMember: |p0, p1, p2, p3| unsafe {
            Visitor::VisitMultipleCompressedMember(p0 as *mut Visitor, p1, p2, p3)
        },
    },
},));

impl CheckingVisitor {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { DispatchingVisitor::dtor(this as *mut DispatchingVisitor); }

    #[inline]
    pub unsafe fn new(object: *const rt::c_void) -> Self {
        let mut this = Self { base: DispatchingVisitor::new(), object_: object, payload_: object };
        *(&raw mut this as *mut *const rt::Table) = &raw const CheckingVisitor_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn new_void_ptr(object: *const rt::c_void, payload: *const rt::c_void) -> Self {
        let mut this = Self { base: DispatchingVisitor::new(), object_: object, payload_: payload };
        *(&raw mut this as *mut *const rt::Table) = &raw const CheckingVisitor_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn Visit(this: *mut Self, t: *const rt::c_void, desc: TraceDescriptor) {
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_const_void_ptr_const_void_ptr(
                &raw mut gtest_ar,
                c"object_".as_ptr(),
                c"t".as_ptr(),
                &raw const (*this).object_,
                &raw const t,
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
                        c"../../test/unittests/heap/cppgc/visitor-unittest.cc".as_ptr(),
                        165,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_const_void_ptr_const_void_ptr(
                &raw mut gtest_ar,
                c"payload_".as_ptr(),
                c"desc.base_object_payload".as_ptr(),
                &raw const (*this).payload_,
                &raw const desc.base_object_payload,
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
                        c"../../test/unittests/heap/cppgc/visitor-unittest.cc".as_ptr(),
                        166,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_6.live(), a_5);
                }
            }
        }
        rt::known(desc.callback)(&raw mut (*this).base.base.base, desc.base_object_payload);
    }

    #[inline]
    pub unsafe fn VisitWeak(
        this: *mut Self,
        t: *const rt::c_void,
        desc: TraceDescriptor,
        callback: Option<unsafe fn(*const LivenessBroker, *const rt::c_void)>,
        weak_member: *const rt::c_void,
    ) {
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_const_void_ptr_const_void_ptr(
                &raw mut gtest_ar,
                c"object_".as_ptr(),
                c"t".as_ptr(),
                &raw const (*this).object_,
                &raw const t,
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
                        c"../../test/unittests/heap/cppgc/visitor-unittest.cc".as_ptr(),
                        172,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_const_void_ptr_const_void_ptr(
                &raw mut gtest_ar,
                c"payload_".as_ptr(),
                c"desc.base_object_payload".as_ptr(),
                &raw const (*this).payload_,
                &raw const desc.base_object_payload,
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
                        c"../../test/unittests/heap/cppgc/visitor-unittest.cc".as_ptr(),
                        173,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_6.live(), a_5);
                }
            }
        }
        let broker = LivenessBrokerFactory::Create();
        rt::known(callback)(&raw const broker, weak_member);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct VisitorTest_DispatchTraceGCed_Test {
    pub base: VisitorTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct VisitorTest_DispatchTraceGCed_Test_vtable {
    pub destroy: unsafe fn(*mut VisitorTest_DispatchTraceGCed_Test),
    pub delete: unsafe fn(*mut VisitorTest_DispatchTraceGCed_Test),
    pub SetUp: unsafe fn(*mut VisitorTest_DispatchTraceGCed_Test),
    pub TearDown: unsafe fn(*mut VisitorTest_DispatchTraceGCed_Test),
    pub TestBody: unsafe fn(*mut VisitorTest_DispatchTraceGCed_Test),
    pub Setup: unsafe fn(*mut VisitorTest_DispatchTraceGCed_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static VisitorTest_DispatchTraceGCed_Test_VTABLE: rt::Const<(
    rt::VTable<VisitorTest_DispatchTraceGCed_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: VisitorTest_DispatchTraceGCed_Test_vtable {
        destroy: VisitorTest_DispatchTraceGCed_Test::dtor,
        delete: |p0| unsafe {
            VisitorTest_DispatchTraceGCed_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: VisitorTest_DispatchTraceGCed_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl VisitorTest_DispatchTraceGCed_Test {
    pub unsafe fn TestBody(this: *mut Self) {
        let gced = cppgc_MakeGarbageCollected_GCed_AllocationHandle_ref_336_f4093(TestWithHeap::GetAllocationHandle(
            &raw const (*this).base.base.base,
        ));
        let mut visitor = CheckingVisitor::new(gced as *const rt::c_void);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_u32_usize(
                &raw mut gtest_ar,
                c"0u".as_ptr(),
                c"GCed::trace_callcount".as_ptr(),
                &0,
                GCed_trace_callcount.p(),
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
                        c"../../test/unittests/heap/cppgc/visitor-unittest.cc".as_ptr(),
                        188,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
            }
        }
        DispatchingVisitor::TraceForTesting_GCed(&raw mut visitor.base, gced);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_u32_usize(
                &raw mut gtest_ar,
                c"1u".as_ptr(),
                c"GCed::trace_callcount".as_ptr(),
                &1,
                GCed_trace_callcount.p(),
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
                        c"../../test/unittests/heap/cppgc/visitor-unittest.cc".as_ptr(),
                        190,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_6.live(), a_5);
                }
            }
        }
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        VisitorTest::ctor(this as *mut VisitorTest);
        *(this as *mut *const rt::Table) =
            &raw const VisitorTest_DispatchTraceGCed_Test_VTABLE.0.0.slots as *const rt::Table;
    }
}

pub static VisitorTest_DispatchTraceGCed_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_VisitorTest_DispatchTraceGCed_Test_test_info_() {
    *VisitorTest_DispatchTraceGCed_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, __Cr_unique_ptr_2343_22343);
        <basic_string<i8>>::ctor_0(t_1.p(), c"VisitorTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"DispatchTraceGCed".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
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
            GetTypeId_VisitorTest(),
            SuiteApiResolver::<VisitorTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_7e335(
                c"../../test/unittests/heap/cppgc/visitor-unittest.cc".as_ptr(),
                185,
            ),
            SuiteApiResolver::<VisitorTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_6e967(
                c"../../test/unittests/heap/cppgc/visitor-unittest.cc".as_ptr(),
                185,
            ),
            __Cr_unique_ptr_2343_22343::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<VisitorTest_DispatchTraceGCed_Test>>(TestFactoryImpl::<
                    VisitorTest_DispatchTraceGCed_Test,
                >::internal_new_4b5e1(
                ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl VisitorTest_DispatchTraceGCed_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { VisitorTest::dtor(this as *mut VisitorTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct VisitorTest_DispatchTraceGCedMixin_Test {
    pub base: VisitorTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct VisitorTest_DispatchTraceGCedMixin_Test_vtable {
    pub destroy: unsafe fn(*mut VisitorTest_DispatchTraceGCedMixin_Test),
    pub delete: unsafe fn(*mut VisitorTest_DispatchTraceGCedMixin_Test),
    pub SetUp: unsafe fn(*mut VisitorTest_DispatchTraceGCedMixin_Test),
    pub TearDown: unsafe fn(*mut VisitorTest_DispatchTraceGCedMixin_Test),
    pub TestBody: unsafe fn(*mut VisitorTest_DispatchTraceGCedMixin_Test),
    pub Setup: unsafe fn(*mut VisitorTest_DispatchTraceGCedMixin_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static VisitorTest_DispatchTraceGCedMixin_Test_VTABLE: rt::Const<(
    rt::VTable<VisitorTest_DispatchTraceGCedMixin_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: VisitorTest_DispatchTraceGCedMixin_Test_vtable {
        destroy: VisitorTest_DispatchTraceGCedMixin_Test::dtor,
        delete: |p0| unsafe {
            VisitorTest_DispatchTraceGCedMixin_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: VisitorTest_DispatchTraceGCedMixin_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl VisitorTest_DispatchTraceGCedMixin_Test {
    pub unsafe fn TestBody(this: *mut Self) {
        let gced_mixin_app = MakeGarbageCollected_GCedMixinApplication(TestWithHeap::GetAllocationHandle(
            &raw const (*this).base.base.base,
        ));
        let gced_mixin: *mut GCedMixin = if gced_mixin_app.is_null() {
            std::ptr::null_mut::<GCedMixin>()
        } else {
            &raw mut (*gced_mixin_app).base_GCedMixin
        };
        // Ensure that we indeed test dispatching an inner object.
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            CmpHelperNE_void_ptr_void_ptr(
                &raw mut gtest_ar,
                c"static_cast<void*>(gced_mixin_app)".as_ptr(),
                c"static_cast<void*>(gced_mixin)".as_ptr(),
                &(gced_mixin_app as *mut rt::c_void),
                &(gced_mixin as *mut rt::c_void),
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
                        c"../../test/unittests/heap/cppgc/visitor-unittest.cc".as_ptr(),
                        198,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
            }
        }
        let mut visitor =
            CheckingVisitor::new_void_ptr(gced_mixin as *const rt::c_void, gced_mixin_app as *const rt::c_void);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_u32_usize(
                &raw mut gtest_ar,
                c"0u".as_ptr(),
                c"GCed::trace_callcount".as_ptr(),
                &0,
                GCed_trace_callcount.p(),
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
                        c"../../test/unittests/heap/cppgc/visitor-unittest.cc".as_ptr(),
                        200,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_6.live(), a_5);
                }
            }
        }
        DispatchingVisitor::TraceForTesting_GCedMixin(&raw mut visitor.base, gced_mixin);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_u32_usize(
                &raw mut gtest_ar,
                c"1u".as_ptr(),
                c"GCed::trace_callcount".as_ptr(),
                &1,
                GCed_trace_callcount.p(),
            );
            let _gtest_ar_3 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_7, Message);
                    rt::temp!(t_9, AssertHelper);
                    Message::ctor(t_7.p());
                    let a_8 = t_7.live() as *const Message;
                    AssertHelper::ctor(
                        t_9.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/heap/cppgc/visitor-unittest.cc".as_ptr(),
                        202,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_9.live(), a_8);
                }
            }
        }
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        VisitorTest::ctor(this as *mut VisitorTest);
        *(this as *mut *const rt::Table) =
            &raw const VisitorTest_DispatchTraceGCedMixin_Test_VTABLE.0.0.slots as *const rt::Table;
    }
}

pub static VisitorTest_DispatchTraceGCedMixin_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_VisitorTest_DispatchTraceGCedMixin_Test_test_info_() {
    *VisitorTest_DispatchTraceGCedMixin_Test_test_info_.start() =
        {
            rt::temp!(t_1, basic_string<i8>);
            rt::temp!(t_3, basic_string<i8>);
            rt::temp!(t_2, CodeLocation);
            rt::temp!(t_4, __Cr_unique_ptr_71d2_a71d2);
            <basic_string<i8>>::ctor_0(t_1.p(), c"VisitorTest".as_ptr(), rt::zeroed!(allocator<i8>));
            MakeAndRegisterTestInfo(
                t_1.live(),
                c"DispatchTraceGCedMixin".as_ptr(),
                std::ptr::null::<i8>(),
                std::ptr::null::<i8>(),
                {
                    CodeLocation::ctor_string(
                        t_2.p(),
                        {
                            <basic_string<i8>>::ctor_0(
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
                GetTypeId_VisitorTest(),
                SuiteApiResolver::<VisitorTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_7e335(
                    c"../../test/unittests/heap/cppgc/visitor-unittest.cc".as_ptr(),
                    193,
                ),
                SuiteApiResolver::<VisitorTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_6e967(
                    c"../../test/unittests/heap/cppgc/visitor-unittest.cc".as_ptr(),
                    193,
                ),
                __Cr_unique_ptr_71d2_a71d2::release({
                    *t_4.p() = make_unique_T_712::<TestFactoryImpl<VisitorTest_DispatchTraceGCedMixin_Test>>(
                        TestFactoryImpl::<VisitorTest_DispatchTraceGCedMixin_Test>::internal_new_18309(),
                    );
                    t_4.live()
                }) as *mut TestFactoryBase,
            )
        };
}

impl VisitorTest_DispatchTraceGCedMixin_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { VisitorTest::dtor(this as *mut VisitorTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct VisitorTest_DispatchTraceWeakGCed_Test {
    pub base: VisitorTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct VisitorTest_DispatchTraceWeakGCed_Test_vtable {
    pub destroy: unsafe fn(*mut VisitorTest_DispatchTraceWeakGCed_Test),
    pub delete: unsafe fn(*mut VisitorTest_DispatchTraceWeakGCed_Test),
    pub SetUp: unsafe fn(*mut VisitorTest_DispatchTraceWeakGCed_Test),
    pub TearDown: unsafe fn(*mut VisitorTest_DispatchTraceWeakGCed_Test),
    pub TestBody: unsafe fn(*mut VisitorTest_DispatchTraceWeakGCed_Test),
    pub Setup: unsafe fn(*mut VisitorTest_DispatchTraceWeakGCed_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static VisitorTest_DispatchTraceWeakGCed_Test_VTABLE: rt::Const<(
    rt::VTable<VisitorTest_DispatchTraceWeakGCed_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: VisitorTest_DispatchTraceWeakGCed_Test_vtable {
        destroy: VisitorTest_DispatchTraceWeakGCed_Test::dtor,
        delete: |p0| unsafe {
            VisitorTest_DispatchTraceWeakGCed_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: VisitorTest_DispatchTraceWeakGCed_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl VisitorTest_DispatchTraceWeakGCed_Test {
    pub unsafe fn TestBody(this: *mut Self) {
        rt::local!(ref_, BasicMember_GCed_53e2);
        BasicMember_GCed_53e2::internal_ctor_T_5f805(
            ref_,
            cppgc_MakeGarbageCollected_GCed_AllocationHandle_ref_336_f4093(TestWithHeap::GetAllocationHandle(
                &raw const (*this).base.base.base,
            )),
        );
        let mut visitor = CheckingVisitor::new_void_ptr(
            BasicMember_GCed_53e2::to_GCed_ptr(ref_) as *const rt::c_void,
            BasicMember_GCed_53e2::to_GCed_ptr(ref_) as *const rt::c_void,
        );
        Visitor::Trace_GCed_BasicMember_GCed_53e2_ref(&raw mut visitor.base.base.base, ref_);
        // No marking, so reference should be cleared.
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::internal_Compare_i8_ptr_i8_ptr_mutrtcvoid_T_1434_1dfdb::<GCed>(
                &raw mut gtest_ar,
                c"nullptr".as_ptr(),
                c"ref.Get()".as_ptr(),
                std::ptr::null_mut::<rt::c_void>(),
                BasicMember_GCed_53e2::internal_Get_const_8bca7(ref_),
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
                        c"../../test/unittests/heap/cppgc/visitor-unittest.cc".as_ptr(),
                        210,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
            }
        }
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        VisitorTest::ctor(this as *mut VisitorTest);
        *(this as *mut *const rt::Table) =
            &raw const VisitorTest_DispatchTraceWeakGCed_Test_VTABLE.0.0.slots as *const rt::Table;
    }
}

pub static VisitorTest_DispatchTraceWeakGCed_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_VisitorTest_DispatchTraceWeakGCed_Test_test_info_() {
    *VisitorTest_DispatchTraceWeakGCed_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_1279);
        <basic_string<i8>>::ctor_0(t_1.p(), c"VisitorTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"DispatchTraceWeakGCed".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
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
            GetTypeId_VisitorTest(),
            SuiteApiResolver::<VisitorTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_7e335(
                c"../../test/unittests/heap/cppgc/visitor-unittest.cc".as_ptr(),
                205,
            ),
            SuiteApiResolver::<VisitorTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_6e967(
                c"../../test/unittests/heap/cppgc/visitor-unittest.cc".as_ptr(),
                205,
            ),
            unique_ptr_1279::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<VisitorTest_DispatchTraceWeakGCed_Test>>(
                    TestFactoryImpl::<VisitorTest_DispatchTraceWeakGCed_Test>::internal_new_92f396b6e50ec187(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl VisitorTest_DispatchTraceWeakGCed_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { VisitorTest::dtor(this as *mut VisitorTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct VisitorTest_DispatchTraceWeakGCedMixin_Test {
    pub base: VisitorTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct VisitorTest_DispatchTraceWeakGCedMixin_Test_vtable {
    pub destroy: unsafe fn(*mut VisitorTest_DispatchTraceWeakGCedMixin_Test),
    pub delete: unsafe fn(*mut VisitorTest_DispatchTraceWeakGCedMixin_Test),
    pub SetUp: unsafe fn(*mut VisitorTest_DispatchTraceWeakGCedMixin_Test),
    pub TearDown: unsafe fn(*mut VisitorTest_DispatchTraceWeakGCedMixin_Test),
    pub TestBody: unsafe fn(*mut VisitorTest_DispatchTraceWeakGCedMixin_Test),
    pub Setup: unsafe fn(*mut VisitorTest_DispatchTraceWeakGCedMixin_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static VisitorTest_DispatchTraceWeakGCedMixin_Test_VTABLE: rt::Const<(
    rt::VTable<VisitorTest_DispatchTraceWeakGCedMixin_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: VisitorTest_DispatchTraceWeakGCedMixin_Test_vtable {
        destroy: VisitorTest_DispatchTraceWeakGCedMixin_Test::dtor,
        delete: |p0| unsafe {
            VisitorTest_DispatchTraceWeakGCedMixin_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: VisitorTest_DispatchTraceWeakGCedMixin_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl VisitorTest_DispatchTraceWeakGCedMixin_Test {
    pub unsafe fn TestBody(this: *mut Self) {
        let gced_mixin_app = MakeGarbageCollected_GCedMixinApplication(TestWithHeap::GetAllocationHandle(
            &raw const (*this).base.base.base,
        ));
        let gced_mixin: *mut GCedMixin = if gced_mixin_app.is_null() {
            std::ptr::null_mut::<GCedMixin>()
        } else {
            &raw mut (*gced_mixin_app).base_GCedMixin
        };
        // Ensure that we indeed test dispatching an inner object.
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            CmpHelperNE_void_ptr_void_ptr(
                &raw mut gtest_ar,
                c"static_cast<void*>(gced_mixin_app)".as_ptr(),
                c"static_cast<void*>(gced_mixin)".as_ptr(),
                &(gced_mixin_app as *mut rt::c_void),
                &(gced_mixin as *mut rt::c_void),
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
                        c"../../test/unittests/heap/cppgc/visitor-unittest.cc".as_ptr(),
                        218,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
            }
        }
        rt::local!(ref_, BasicMember_GCedMixin_b234);
        BasicMember_GCedMixin_b234::internal_ctor_T_5f805(ref_, gced_mixin);
        let mut visitor =
            CheckingVisitor::new_void_ptr(gced_mixin as *const rt::c_void, gced_mixin_app as *const rt::c_void);
        Visitor::Trace_GCedMixin(&raw mut visitor.base.base.base, ref_);
        // No marking, so reference should be cleared.
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::internal_Compare_i8_ptr_i8_ptr_mutrtcvoid_T_1434_1dfdb::<GCedMixin>(
                &raw mut gtest_ar,
                c"nullptr".as_ptr(),
                c"ref.Get()".as_ptr(),
                std::ptr::null_mut::<rt::c_void>(),
                BasicMember_GCedMixin_b234::internal_Get_const_8bca7(ref_),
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
                        c"../../test/unittests/heap/cppgc/visitor-unittest.cc".as_ptr(),
                        223,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_6.live(), a_5);
                }
            }
        }
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        VisitorTest::ctor(this as *mut VisitorTest);
        *(this as *mut *const rt::Table) =
            &raw const VisitorTest_DispatchTraceWeakGCedMixin_Test_VTABLE.0.0.slots as *const rt::Table;
    }
}

pub static VisitorTest_DispatchTraceWeakGCedMixin_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_VisitorTest_DispatchTraceWeakGCedMixin_Test_test_info_() {
    *VisitorTest_DispatchTraceWeakGCedMixin_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_7c06);
        <basic_string<i8>>::ctor_0(t_1.p(), c"VisitorTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"DispatchTraceWeakGCedMixin".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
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
            GetTypeId_VisitorTest(),
            SuiteApiResolver::<VisitorTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_7e335(
                c"../../test/unittests/heap/cppgc/visitor-unittest.cc".as_ptr(),
                213,
            ),
            SuiteApiResolver::<VisitorTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_6e967(
                c"../../test/unittests/heap/cppgc/visitor-unittest.cc".as_ptr(),
                213,
            ),
            unique_ptr_7c06::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<VisitorTest_DispatchTraceWeakGCedMixin_Test>>(
                    TestFactoryImpl::<VisitorTest_DispatchTraceWeakGCedMixin_Test>::internal_new_9e14d(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl VisitorTest_DispatchTraceWeakGCedMixin_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { VisitorTest::dtor(this as *mut VisitorTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WeakCallbackVisitor {
    pub base: VisitorBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WeakCallbackVisitor_vtable {
    pub destroy: unsafe fn(*mut WeakCallbackVisitor),
    pub delete: unsafe fn(*mut WeakCallbackVisitor),
    pub RegisterWeakCallback: unsafe fn(
        *mut WeakCallbackVisitor,
        Option<unsafe fn(*const LivenessBroker, *const rt::c_void)>,
        *const rt::c_void,
    ),
    pub DeferTraceToMutatorThreadIfConcurrent: unsafe fn(
        *mut WeakCallbackVisitor,
        *const rt::c_void,
        Option<unsafe fn(*mut Visitor, *const rt::c_void)>,
        usize,
    ) -> bool,
    pub IsConcurrent: unsafe fn(*const WeakCallbackVisitor) -> bool,
    pub Visit: unsafe fn(*mut WeakCallbackVisitor, *const rt::c_void, TraceDescriptor),
    pub VisitWeak: unsafe fn(
        *mut WeakCallbackVisitor,
        *const rt::c_void,
        TraceDescriptor,
        Option<unsafe fn(*const LivenessBroker, *const rt::c_void)>,
        *const rt::c_void,
    ),
    pub VisitEphemeron: unsafe fn(*mut WeakCallbackVisitor, *const rt::c_void, *const rt::c_void, TraceDescriptor),
    pub VisitWeakContainer: unsafe fn(
        *mut WeakCallbackVisitor,
        *const rt::c_void,
        TraceDescriptor,
        TraceDescriptor,
        Option<unsafe fn(*const LivenessBroker, *const rt::c_void)>,
        *const rt::c_void,
    ),
    pub HandleMovableReference: unsafe fn(*mut WeakCallbackVisitor, *mut *const rt::c_void),
    pub VisitMultipleUncompressedMember: unsafe fn(
        *mut WeakCallbackVisitor,
        *const rt::c_void,
        usize,
        Option<unsafe fn(*const rt::c_void) -> TraceDescriptor>,
    ),
    pub VisitMultipleCompressedMember: unsafe fn(
        *mut WeakCallbackVisitor,
        *const rt::c_void,
        usize,
        Option<unsafe fn(*const rt::c_void) -> TraceDescriptor>,
    ),
}

pub static WeakCallbackVisitor_VTABLE: rt::Const<(rt::VTable<WeakCallbackVisitor_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: WeakCallbackVisitor_vtable {
            destroy: WeakCallbackVisitor::dtor,
            delete: |p0| unsafe {
                WeakCallbackVisitor::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            RegisterWeakCallback: WeakCallbackVisitor::RegisterWeakCallback,
            DeferTraceToMutatorThreadIfConcurrent: |p0, p1, p2, p3| unsafe {
                Visitor::DeferTraceToMutatorThreadIfConcurrent(p0 as *mut Visitor, p1, p2, p3)
            },
            IsConcurrent: |p0| unsafe { Visitor::IsConcurrent(p0 as *const Visitor) },
            Visit: |p0, p1, p2| unsafe { Visitor::Visit(p0 as *mut Visitor, p1, p2) },
            VisitWeak: |p0, p1, p2, p3, p4| unsafe { Visitor::VisitWeak(p0 as *mut Visitor, p1, p2, p3, p4) },
            VisitEphemeron: |p0, p1, p2, p3| unsafe { Visitor::VisitEphemeron(p0 as *mut Visitor, p1, p2, p3) },
            VisitWeakContainer: |p0, p1, p2, p3, p4, p5| unsafe {
                Visitor::VisitWeakContainer(p0 as *mut Visitor, p1, p2, p3, p4, p5)
            },
            HandleMovableReference: |p0, p1| unsafe { Visitor::HandleMovableReference(p0 as *mut Visitor, p1) },
            VisitMultipleUncompressedMember: |p0, p1, p2, p3| unsafe {
                Visitor::VisitMultipleUncompressedMember(p0 as *mut Visitor, p1, p2, p3)
            },
            VisitMultipleCompressedMember: |p0, p1, p2, p3| unsafe {
                Visitor::VisitMultipleCompressedMember(p0 as *mut Visitor, p1, p2, p3)
            },
        },
    },));

impl WeakCallbackVisitor {
    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self { base: VisitorBase::new() };
        this.base.base.vptr = &raw const WeakCallbackVisitor_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { VisitorBase::dtor(this as *mut VisitorBase); }

    #[inline]
    pub unsafe fn RegisterWeakCallback(
        this: *mut Self,
        callback: Option<unsafe fn(*const LivenessBroker, *const rt::c_void)>,
        param: *const rt::c_void,
    ) {
        let broker = LivenessBrokerFactory::Create();
        rt::known(callback)(&raw const broker, param);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WeakCallbackDispatcher {
    pub _empty: u8,
}

impl WeakCallbackDispatcher {
    #[inline]
    pub unsafe fn Setup(expected_param: *const rt::c_void) {
        *WeakCallbackDispatcher_callback_callcount.p() = 0;
        *WeakCallbackDispatcher_callback_param.p() = expected_param;
    }

    #[inline]
    pub unsafe fn Call(broker: LivenessBroker, param: *const rt::c_void) {
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_const_void_ptr_const_void_ptr(
                &raw mut gtest_ar,
                c"callback_param".as_ptr(),
                c"param".as_ptr(),
                WeakCallbackDispatcher_callback_param.p(),
                &raw const param,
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
                        c"../../test/unittests/heap/cppgc/visitor-unittest.cc".as_ptr(),
                        246,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
            }
        }
        *WeakCallbackDispatcher_callback_callcount.p() =
            (*WeakCallbackDispatcher_callback_callcount.p()).wrapping_add(1);
    }

    pub unsafe fn Call_plain(p0: *const LivenessBroker, p1: *const rt::c_void) { Self::Call(*p0, p1) }
}

pub static WeakCallbackDispatcher_callback_callcount: rt::Global<usize> = rt::Global::zeroed();

pub static WeakCallbackDispatcher_callback_param: rt::Global<*const rt::c_void> = rt::Global::zeroed();

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GCedWithCustomWeakCallback {
    pub _empty: u8,
}

impl GCedWithCustomWeakCallback {
    #[inline]
    pub unsafe fn CustomWeakCallbackMethod(this: *mut Self, broker: LivenessBroker) {
        WeakCallbackDispatcher::Call(broker, this as *const rt::c_void);
    }

    #[inline]
    pub unsafe fn Trace(this: *const Self, visitor: *mut Visitor) {
        Visitor::RegisterWeakCallbackMethod_b9ea(visitor, this);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct VisitorTest_DispatchRegisterWeakCallback_Test {
    pub base: VisitorTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct VisitorTest_DispatchRegisterWeakCallback_Test_vtable {
    pub destroy: unsafe fn(*mut VisitorTest_DispatchRegisterWeakCallback_Test),
    pub delete: unsafe fn(*mut VisitorTest_DispatchRegisterWeakCallback_Test),
    pub SetUp: unsafe fn(*mut VisitorTest_DispatchRegisterWeakCallback_Test),
    pub TearDown: unsafe fn(*mut VisitorTest_DispatchRegisterWeakCallback_Test),
    pub TestBody: unsafe fn(*mut VisitorTest_DispatchRegisterWeakCallback_Test),
    pub Setup: unsafe fn(*mut VisitorTest_DispatchRegisterWeakCallback_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static VisitorTest_DispatchRegisterWeakCallback_Test_VTABLE: rt::Const<(
    rt::VTable<VisitorTest_DispatchRegisterWeakCallback_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: VisitorTest_DispatchRegisterWeakCallback_Test_vtable {
        destroy: VisitorTest_DispatchRegisterWeakCallback_Test::dtor,
        delete: |p0| unsafe {
            VisitorTest_DispatchRegisterWeakCallback_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: VisitorTest_DispatchRegisterWeakCallback_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl VisitorTest_DispatchRegisterWeakCallback_Test {
    pub unsafe fn TestBody(this: *mut Self) {
        let mut visitor = WeakCallbackVisitor::new();
        WeakCallbackDispatcher::Setup(&raw mut visitor as *const rt::c_void);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_u32_usize(
                &raw mut gtest_ar,
                c"0u".as_ptr(),
                c"WeakCallbackDispatcher::callback_callcount".as_ptr(),
                &0,
                WeakCallbackDispatcher_callback_callcount.p(),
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
                        c"../../test/unittests/heap/cppgc/visitor-unittest.cc".as_ptr(),
                        273,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
            }
        }
        WeakCallbackVisitor::RegisterWeakCallback(
            &raw mut visitor,
            Some(WeakCallbackDispatcher::Call_plain),
            &raw mut visitor as *const rt::c_void,
        );
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_u32_usize(
                &raw mut gtest_ar,
                c"1u".as_ptr(),
                c"WeakCallbackDispatcher::callback_callcount".as_ptr(),
                &1,
                WeakCallbackDispatcher_callback_callcount.p(),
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
                        c"../../test/unittests/heap/cppgc/visitor-unittest.cc".as_ptr(),
                        275,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_6.live(), a_5);
                }
            }
        }
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        VisitorTest::ctor(this as *mut VisitorTest);
        *(this as *mut *const rt::Table) =
            &raw const VisitorTest_DispatchRegisterWeakCallback_Test_VTABLE.0.0.slots as *const rt::Table;
    }
}

pub static VisitorTest_DispatchRegisterWeakCallback_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_VisitorTest_DispatchRegisterWeakCallback_Test_test_info_() {
    *VisitorTest_DispatchRegisterWeakCallback_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_9362);
        <basic_string<i8>>::ctor_0(t_1.p(), c"VisitorTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"DispatchRegisterWeakCallback".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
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
            GetTypeId_VisitorTest(),
            SuiteApiResolver::<VisitorTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_7e335(
                c"../../test/unittests/heap/cppgc/visitor-unittest.cc".as_ptr(),
                270,
            ),
            SuiteApiResolver::<VisitorTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_6e967(
                c"../../test/unittests/heap/cppgc/visitor-unittest.cc".as_ptr(),
                270,
            ),
            unique_ptr_9362::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<VisitorTest_DispatchRegisterWeakCallback_Test>>(
                    TestFactoryImpl::<VisitorTest_DispatchRegisterWeakCallback_Test>::internal_new_c2836(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl VisitorTest_DispatchRegisterWeakCallback_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { VisitorTest::dtor(this as *mut VisitorTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct VisitorTest_DispatchRegisterWeakCallbackMethod_Test {
    pub base: VisitorTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct VisitorTest_DispatchRegisterWeakCallbackMethod_Test_vtable {
    pub destroy: unsafe fn(*mut VisitorTest_DispatchRegisterWeakCallbackMethod_Test),
    pub delete: unsafe fn(*mut VisitorTest_DispatchRegisterWeakCallbackMethod_Test),
    pub SetUp: unsafe fn(*mut VisitorTest_DispatchRegisterWeakCallbackMethod_Test),
    pub TearDown: unsafe fn(*mut VisitorTest_DispatchRegisterWeakCallbackMethod_Test),
    pub TestBody: unsafe fn(*mut VisitorTest_DispatchRegisterWeakCallbackMethod_Test),
    pub Setup:
        unsafe fn(*mut VisitorTest_DispatchRegisterWeakCallbackMethod_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static VisitorTest_DispatchRegisterWeakCallbackMethod_Test_VTABLE: rt::Const<(
    rt::VTable<VisitorTest_DispatchRegisterWeakCallbackMethod_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: VisitorTest_DispatchRegisterWeakCallbackMethod_Test_vtable {
        destroy: VisitorTest_DispatchRegisterWeakCallbackMethod_Test::dtor,
        delete: |p0| unsafe {
            VisitorTest_DispatchRegisterWeakCallbackMethod_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: VisitorTest_DispatchRegisterWeakCallbackMethod_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl VisitorTest_DispatchRegisterWeakCallbackMethod_Test {
    pub unsafe fn TestBody(this: *mut Self) {
        let mut visitor = WeakCallbackVisitor::new();
        let gced = cppgc_MakeGarbageCollected_GCedWithCustomWeakCallback_AllocationHandle_ref_336_a2edc(
            TestWithHeap::GetAllocationHandle(&raw const (*this).base.base.base),
        );
        WeakCallbackDispatcher::Setup(gced as *const rt::c_void);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_u32_usize(
                &raw mut gtest_ar,
                c"0u".as_ptr(),
                c"WeakCallbackDispatcher::callback_callcount".as_ptr(),
                &0,
                WeakCallbackDispatcher_callback_callcount.p(),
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
                        c"../../test/unittests/heap/cppgc/visitor-unittest.cc".as_ptr(),
                        283,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
            }
        }
        GCedWithCustomWeakCallback::Trace(gced, &raw mut visitor.base.base);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_u32_usize(
                &raw mut gtest_ar,
                c"1u".as_ptr(),
                c"WeakCallbackDispatcher::callback_callcount".as_ptr(),
                &1,
                WeakCallbackDispatcher_callback_callcount.p(),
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
                        c"../../test/unittests/heap/cppgc/visitor-unittest.cc".as_ptr(),
                        285,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_6.live(), a_5);
                }
            }
        }
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        VisitorTest::ctor(this as *mut VisitorTest);
        *(this as *mut *const rt::Table) =
            &raw const VisitorTest_DispatchRegisterWeakCallbackMethod_Test_VTABLE.0.0.slots as *const rt::Table;
    }
}

pub static VisitorTest_DispatchRegisterWeakCallbackMethod_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_VisitorTest_DispatchRegisterWeakCallbackMethod_Test_test_info_() {
    *VisitorTest_DispatchRegisterWeakCallbackMethod_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_02e2);
        <basic_string<i8>>::ctor_0(t_1.p(), c"VisitorTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"DispatchRegisterWeakCallbackMethod".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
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
            GetTypeId_VisitorTest(),
            SuiteApiResolver::<VisitorTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_7e335(
                c"../../test/unittests/heap/cppgc/visitor-unittest.cc".as_ptr(),
                278,
            ),
            SuiteApiResolver::<VisitorTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_6e967(
                c"../../test/unittests/heap/cppgc/visitor-unittest.cc".as_ptr(),
                278,
            ),
            unique_ptr_02e2::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<VisitorTest_DispatchRegisterWeakCallbackMethod_Test>>(
                    TestFactoryImpl::<VisitorTest_DispatchRegisterWeakCallbackMethod_Test>::internal_new_75026(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl VisitorTest_DispatchRegisterWeakCallbackMethod_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { VisitorTest::dtor(this as *mut VisitorTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Composite {
    pub _empty: u8,
}

impl Composite {
    pub const kExpectedTraceCount: usize = 1;

    #[inline]
    pub unsafe fn TraceCount() -> usize { *Composite_callback_callcount.p() }

    #[inline]
    pub unsafe fn new() -> Self {
        let this = Self { _empty: 0 };
        *Composite_callback_callcount.p() = 0;
        this
    }

    #[inline]
    pub unsafe fn Trace(self, visitor: *mut Visitor) {
        *Composite_callback_callcount.p() = (*Composite_callback_callcount.p()).wrapping_add(1);
    }
}

pub static Composite_callback_callcount: rt::Global<usize> = rt::Global::zeroed();

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GCedWithComposite {
    pub composite: Composite,
}

impl GCedWithComposite {
    #[inline]
    pub unsafe fn new() -> Self { Self { composite: Composite::new() } }

    pub const kExpectedTraceCount: usize = Composite::kExpectedTraceCount;
}

pub static GCedWithComposite_kExpectedTraceCount_: rt::Const<usize> =
    rt::Const::new(GCedWithComposite::kExpectedTraceCount);

impl GCedWithComposite {
    #[inline]
    pub unsafe fn TraceCount() -> usize { Composite::TraceCount() }

    #[inline]
    pub unsafe fn Trace(this: *const Self, visitor: *mut Visitor) {
        Visitor::Trace_Composite(visitor, &raw const (*this).composite);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct VirtualBase_vtable {
    pub destroy: unsafe fn(*mut VirtualBase),
    pub delete: unsafe fn(*mut VirtualBase),
    pub GetCallbackCount: unsafe fn(*const VirtualBase) -> usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct VirtualBase {
    pub vptr: *const rt::Table,
}

pub static VirtualBase_VTABLE: rt::Const<(rt::VTable<VirtualBase_vtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: VirtualBase_vtable {
        destroy: VirtualBase::dtor,
        delete: |p0| unsafe {
            VirtualBase::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        GetCallbackCount: |p0| rt::pure_virtual(),
    },
},));

impl VirtualBase {
    #[inline]
    pub unsafe fn new() -> Self { Self { vptr: &raw const VirtualBase_VTABLE.0.0.slots as *const rt::Table } }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {}
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CompositeWithVtable {
    pub base: VirtualBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CompositeWithVtable_vtable {
    pub destroy: unsafe fn(*mut CompositeWithVtable),
    pub delete: unsafe fn(*mut CompositeWithVtable),
    pub GetCallbackCount: unsafe fn(*const CompositeWithVtable) -> usize,
}

pub static CompositeWithVtable_VTABLE: rt::Const<(rt::VTable<CompositeWithVtable_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: CompositeWithVtable_vtable {
            destroy: CompositeWithVtable::dtor,
            delete: |p0| unsafe {
                CompositeWithVtable::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            GetCallbackCount: CompositeWithVtable::GetCallbackCount,
        },
    },));

impl CompositeWithVtable {
    pub const kExpectedTraceCount: usize = 1;

    #[inline]
    pub unsafe fn TraceCount() -> usize { *CompositeWithVtable_callback_callcount.p() }

    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self { base: VirtualBase::new() };
        this.base.vptr = &raw const CompositeWithVtable_VTABLE.0.0.slots as *const rt::Table;
        *CompositeWithVtable_callback_callcount.p() = 0;
        this
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { VirtualBase::dtor(this as *mut VirtualBase); }

    #[inline]
    pub unsafe fn Trace(this: *const Self, visitor: *mut Visitor) {
        *CompositeWithVtable_callback_callcount.p() = (*CompositeWithVtable_callback_callcount.p()).wrapping_add(1);
    }

    #[inline]
    pub unsafe fn GetCallbackCount(this: *const Self) -> usize { *CompositeWithVtable_callback_callcount.p() }
}

pub static CompositeWithVtable_callback_callcount: rt::Global<usize> = rt::Global::zeroed();

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GCedWithCompositeWithVtable {
    pub composite: CompositeWithVtable,
}

impl GCedWithCompositeWithVtable {
    #[inline]
    pub unsafe fn new() -> Self { Self { composite: CompositeWithVtable::new() } }

    pub const kExpectedTraceCount: usize = 1;
}

pub static GCedWithCompositeWithVtable_kExpectedTraceCount_: rt::Const<usize> =
    rt::Const::new(GCedWithCompositeWithVtable::kExpectedTraceCount);

impl GCedWithCompositeWithVtable {
    #[inline]
    pub unsafe fn TraceCount() -> usize { *CompositeWithVtable_callback_callcount.p() }

    #[inline]
    pub unsafe fn Trace(this: *const Self, visitor: *mut Visitor) {
        Visitor::Trace_CompositeWithVtable(visitor, &raw const (*this).composite);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct VisitorTest_DispatchToCompositeObject_Test {
    pub base: VisitorTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct VisitorTest_DispatchToCompositeObject_Test_vtable {
    pub destroy: unsafe fn(*mut VisitorTest_DispatchToCompositeObject_Test),
    pub delete: unsafe fn(*mut VisitorTest_DispatchToCompositeObject_Test),
    pub SetUp: unsafe fn(*mut VisitorTest_DispatchToCompositeObject_Test),
    pub TearDown: unsafe fn(*mut VisitorTest_DispatchToCompositeObject_Test),
    pub TestBody: unsafe fn(*mut VisitorTest_DispatchToCompositeObject_Test),
    pub Setup: unsafe fn(*mut VisitorTest_DispatchToCompositeObject_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static VisitorTest_DispatchToCompositeObject_Test_VTABLE: rt::Const<(
    rt::VTable<VisitorTest_DispatchToCompositeObject_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: VisitorTest_DispatchToCompositeObject_Test_vtable {
        destroy: VisitorTest_DispatchToCompositeObject_Test::dtor,
        delete: |p0| unsafe {
            VisitorTest_DispatchToCompositeObject_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: VisitorTest_DispatchToCompositeObject_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl VisitorTest_DispatchToCompositeObject_Test {
    pub unsafe fn TestBody(this: *mut Self) {
        let gced = MakeGarbageCollected_GCedWithComposite(TestWithHeap::GetAllocationHandle(
            &raw const (*this).base.base.base,
        ));
        let mut visitor = CheckingVisitor::new(gced as *const rt::c_void);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_u32_usize(
                &raw mut gtest_ar,
                c"0u".as_ptr(),
                c"GCedWithComposite::TraceCount()".as_ptr(),
                &0,
                &GCedWithComposite::TraceCount(),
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
                        c"../../test/unittests/heap/cppgc/visitor-unittest.cc".as_ptr(),
                        348,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
            }
        }
        DispatchingVisitor::TraceForTesting_GCedWithComposite(&raw mut visitor.base, gced);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_usize_usize(
                &raw mut gtest_ar,
                c"GCedWithComposite::kExpectedTraceCount".as_ptr(),
                c"GCedWithComposite::TraceCount()".as_ptr(),
                GCedWithComposite_kExpectedTraceCount_.p(),
                &GCedWithComposite::TraceCount(),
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
                        c"../../test/unittests/heap/cppgc/visitor-unittest.cc".as_ptr(),
                        351,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_6.live(), a_5);
                }
            }
        }
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        VisitorTest::ctor(this as *mut VisitorTest);
        *(this as *mut *const rt::Table) =
            &raw const VisitorTest_DispatchToCompositeObject_Test_VTABLE.0.0.slots as *const rt::Table;
    }
}

pub static VisitorTest_DispatchToCompositeObject_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_VisitorTest_DispatchToCompositeObject_Test_test_info_() {
    *VisitorTest_DispatchToCompositeObject_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, __Cr_unique_ptr_5538_d5538);
        <basic_string<i8>>::ctor_0(t_1.p(), c"VisitorTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"DispatchToCompositeObject".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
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
            GetTypeId_VisitorTest(),
            SuiteApiResolver::<VisitorTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_7e335(
                c"../../test/unittests/heap/cppgc/visitor-unittest.cc".as_ptr(),
                345,
            ),
            SuiteApiResolver::<VisitorTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_6e967(
                c"../../test/unittests/heap/cppgc/visitor-unittest.cc".as_ptr(),
                345,
            ),
            __Cr_unique_ptr_5538_d5538::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<VisitorTest_DispatchToCompositeObject_Test>>(
                    TestFactoryImpl::<VisitorTest_DispatchToCompositeObject_Test>::internal_new_48fe0(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl VisitorTest_DispatchToCompositeObject_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { VisitorTest::dtor(this as *mut VisitorTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct VisitorTest_DispatchToCompositeObjectWithVtable_Test {
    pub base: VisitorTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct VisitorTest_DispatchToCompositeObjectWithVtable_Test_vtable {
    pub destroy: unsafe fn(*mut VisitorTest_DispatchToCompositeObjectWithVtable_Test),
    pub delete: unsafe fn(*mut VisitorTest_DispatchToCompositeObjectWithVtable_Test),
    pub SetUp: unsafe fn(*mut VisitorTest_DispatchToCompositeObjectWithVtable_Test),
    pub TearDown: unsafe fn(*mut VisitorTest_DispatchToCompositeObjectWithVtable_Test),
    pub TestBody: unsafe fn(*mut VisitorTest_DispatchToCompositeObjectWithVtable_Test),
    pub Setup:
        unsafe fn(*mut VisitorTest_DispatchToCompositeObjectWithVtable_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static VisitorTest_DispatchToCompositeObjectWithVtable_Test_VTABLE: rt::Const<(
    rt::VTable<VisitorTest_DispatchToCompositeObjectWithVtable_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: VisitorTest_DispatchToCompositeObjectWithVtable_Test_vtable {
        destroy: VisitorTest_DispatchToCompositeObjectWithVtable_Test::dtor,
        delete: |p0| unsafe {
            VisitorTest_DispatchToCompositeObjectWithVtable_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: VisitorTest_DispatchToCompositeObjectWithVtable_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl VisitorTest_DispatchToCompositeObjectWithVtable_Test {
    pub unsafe fn TestBody(this: *mut Self) {
        let gced = MakeGarbageCollected_GCedWithCompositeWithVtable(TestWithHeap::GetAllocationHandle(
            &raw const (*this).base.base.base,
        ));
        let mut visitor = CheckingVisitor::new(gced as *const rt::c_void);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_u32_usize(
                &raw mut gtest_ar,
                c"0u".as_ptr(),
                c"GCedWithCompositeWithVtable::TraceCount()".as_ptr(),
                &0,
                &GCedWithCompositeWithVtable::TraceCount(),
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
                        c"../../test/unittests/heap/cppgc/visitor-unittest.cc".as_ptr(),
                        358,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
            }
        }
        DispatchingVisitor::TraceForTesting_GCedWithCompositeWithVtable(&raw mut visitor.base, gced);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_usize_usize(
                &raw mut gtest_ar,
                c"GCedWithCompositeWithVtable::kExpectedTraceCount".as_ptr(),
                c"GCedWithCompositeWithVtable::TraceCount()".as_ptr(),
                GCedWithCompositeWithVtable_kExpectedTraceCount_.p(),
                &GCedWithCompositeWithVtable::TraceCount(),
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
                        c"../../test/unittests/heap/cppgc/visitor-unittest.cc".as_ptr(),
                        361,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_6.live(), a_5);
                }
            }
        }
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        VisitorTest::ctor(this as *mut VisitorTest);
        *(this as *mut *const rt::Table) =
            &raw const VisitorTest_DispatchToCompositeObjectWithVtable_Test_VTABLE.0.0.slots as *const rt::Table;
    }
}

pub static VisitorTest_DispatchToCompositeObjectWithVtable_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_VisitorTest_DispatchToCompositeObjectWithVtable_Test_test_info_() {
    *VisitorTest_DispatchToCompositeObjectWithVtable_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_cb30);
        <basic_string<i8>>::ctor_0(t_1.p(), c"VisitorTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"DispatchToCompositeObjectWithVtable".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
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
            GetTypeId_VisitorTest(),
            SuiteApiResolver::<VisitorTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_7e335(
                c"../../test/unittests/heap/cppgc/visitor-unittest.cc".as_ptr(),
                354,
            ),
            SuiteApiResolver::<VisitorTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_6e967(
                c"../../test/unittests/heap/cppgc/visitor-unittest.cc".as_ptr(),
                354,
            ),
            unique_ptr_cb30::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<VisitorTest_DispatchToCompositeObjectWithVtable_Test>>(
                    TestFactoryImpl::<VisitorTest_DispatchToCompositeObjectWithVtable_Test>::internal_new_575e2(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl VisitorTest_DispatchToCompositeObjectWithVtable_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { VisitorTest::dtor(this as *mut VisitorTest); }
}

pub unsafe fn hash_combine<T: Copy>(seed: *mut usize, v: T) {
    let hasher = rt::room::<__Cr_hash_1c9ed<T>>();
    *seed ^= hasher.call(v).wrapping_add(0x9e3779b9).wrapping_add(*seed << 6).wrapping_add(*seed >> 2);
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HashingVisitor {
    pub base: DispatchingVisitor,
    pub hash_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HashingVisitor_vtable {
    pub destroy: unsafe fn(*mut HashingVisitor),
    pub delete: unsafe fn(*mut HashingVisitor),
    pub RegisterWeakCallback:
        unsafe fn(*mut HashingVisitor, Option<unsafe fn(*const LivenessBroker, *const rt::c_void)>, *const rt::c_void),
    pub DeferTraceToMutatorThreadIfConcurrent: unsafe fn(
        *mut HashingVisitor,
        *const rt::c_void,
        Option<unsafe fn(*mut Visitor, *const rt::c_void)>,
        usize,
    ) -> bool,
    pub IsConcurrent: unsafe fn(*const HashingVisitor) -> bool,
    pub Visit: unsafe fn(*mut HashingVisitor, *const rt::c_void, TraceDescriptor),
    pub VisitWeak: unsafe fn(
        *mut HashingVisitor,
        *const rt::c_void,
        TraceDescriptor,
        Option<unsafe fn(*const LivenessBroker, *const rt::c_void)>,
        *const rt::c_void,
    ),
    pub VisitEphemeron: unsafe fn(*mut HashingVisitor, *const rt::c_void, *const rt::c_void, TraceDescriptor),
    pub VisitWeakContainer: unsafe fn(
        *mut HashingVisitor,
        *const rt::c_void,
        TraceDescriptor,
        TraceDescriptor,
        Option<unsafe fn(*const LivenessBroker, *const rt::c_void)>,
        *const rt::c_void,
    ),
    pub HandleMovableReference: unsafe fn(*mut HashingVisitor, *mut *const rt::c_void),
    pub VisitMultipleUncompressedMember: unsafe fn(
        *mut HashingVisitor,
        *const rt::c_void,
        usize,
        Option<unsafe fn(*const rt::c_void) -> TraceDescriptor>,
    ),
    pub VisitMultipleCompressedMember: unsafe fn(
        *mut HashingVisitor,
        *const rt::c_void,
        usize,
        Option<unsafe fn(*const rt::c_void) -> TraceDescriptor>,
    ),
}

pub static HashingVisitor_VTABLE: rt::Const<(rt::VTable<HashingVisitor_vtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: HashingVisitor_vtable {
        destroy: HashingVisitor::dtor,
        delete: |p0| unsafe {
            HashingVisitor::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        RegisterWeakCallback: |p0, p1, p2| unsafe { Visitor::RegisterWeakCallback(p0 as *mut Visitor, p1, p2) },
        DeferTraceToMutatorThreadIfConcurrent: |p0, p1, p2, p3| unsafe {
            Visitor::DeferTraceToMutatorThreadIfConcurrent(p0 as *mut Visitor, p1, p2, p3)
        },
        IsConcurrent: |p0| unsafe { Visitor::IsConcurrent(p0 as *const Visitor) },
        Visit: HashingVisitor::Visit,
        VisitWeak: |p0, p1, p2, p3, p4| unsafe { Visitor::VisitWeak(p0 as *mut Visitor, p1, p2, p3, p4) },
        VisitEphemeron: |p0, p1, p2, p3| unsafe { Visitor::VisitEphemeron(p0 as *mut Visitor, p1, p2, p3) },
        VisitWeakContainer: |p0, p1, p2, p3, p4, p5| unsafe {
            Visitor::VisitWeakContainer(p0 as *mut Visitor, p1, p2, p3, p4, p5)
        },
        HandleMovableReference: |p0, p1| unsafe { Visitor::HandleMovableReference(p0 as *mut Visitor, p1) },
        VisitMultipleUncompressedMember: |p0, p1, p2, p3| unsafe {
            Visitor::VisitMultipleUncompressedMember(p0 as *mut Visitor, p1, p2, p3)
        },
        VisitMultipleCompressedMember: |p0, p1, p2, p3| unsafe {
            Visitor::VisitMultipleCompressedMember(p0 as *mut Visitor, p1, p2, p3)
        },
    },
},));

impl HashingVisitor {
    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self { base: DispatchingVisitor::new(), hash_: 0 };
        *(&raw mut this as *mut *const rt::Table) = &raw const HashingVisitor_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { DispatchingVisitor::dtor(this as *mut DispatchingVisitor); }

    #[inline]
    pub unsafe fn hash(this: *const Self) -> usize { (*this).hash_ }

    #[inline]
    pub unsafe fn Visit(this: *mut Self, t: *const rt::c_void, desc: TraceDescriptor) {
        hash_combine::<*const rt::c_void>(&raw mut (*this).hash_, desc.base_object_payload);
        rt::known(desc.callback)(&raw mut (*this).base.base.base, desc.base_object_payload);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GCedWithMultipleMember<T> {
    pub fields: [BasicMember<GCedWithComposite, StrongMemberTag, DijkstraWriteBarrierPolicy, DisabledCheckingPolicy, T>;
        kNumElements],
}

impl GCedWithMultipleMember<CompressedPointer> {
    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            fields: {
                rt::local!(v_1, [BasicMember_501a; 17]);
                rt::construct_array(v_1 as *mut BasicMember_501a, rt::len(v_1), |e_2| {
                    *e_2 = BasicMember_501a::internal_new_0c6a5()
                });
                *v_1
            },
        }
    }

    pub const local_kExpectedTraceCount_1cc19: usize = kNumElements;

    #[inline]
    pub unsafe fn local_Trace_Visitor_ptr_const_d04b6(this: *const Self, visitor: *mut Visitor) {
        Visitor::TraceMultiple_GCedWithComposite_BasicMember_501a_ptr(
            visitor,
            &raw const (*this).fields as *const BasicMember_501a,
            kNumElements,
        );
    }
}

impl GCedWithMultipleMember<RawPointer> {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        rt::construct_array(
            &raw mut (*this).fields as *mut BasicMember_22e9,
            rt::len(&raw const (*this).fields),
            |e_1| *e_1 = BasicMember_22e9::internal_new_484ef(),
        );
    }

    pub const local_kExpectedTraceCount_c8967: usize = kNumElements;

    #[inline]
    pub unsafe fn local_Trace_Visitor_ptr_const_7cc58(this: *const Self, visitor: *mut Visitor) {
        Visitor::TraceMultiple_GCedWithComposite(
            visitor,
            &raw const (*this).fields as *const BasicMember_22e9,
            kNumElements,
        );
    }
}

pub const kNumElements: usize = 17;

pub static GCedWithMultipleMember_Member_GCedWithComposite_kExpectedTraceCount_: rt::Const<usize> =
    rt::Const::new(GCedWithMultipleMember::<CompressedPointer>::local_kExpectedTraceCount_1cc19);

pub static GCedWithMultipleMember_d124_kExpectedTraceCount_: rt::Const<usize> =
    rt::Const::new(GCedWithMultipleMember::<RawPointer>::local_kExpectedTraceCount_c8967);

impl<T: Copy> GCedWithMultipleMember<T> {
    #[inline]
    pub unsafe fn TraceCount() -> usize { GCedWithComposite::TraceCount() }
}

pub unsafe fn DispatchMultipleMemberTest_6596(handle: *mut AllocationHandle) {
    let mut hash: usize = 0;
    let holder = MakeGarbageCollected_a270(handle);
    hash_combine::<*mut GCedWithMultipleMember<CompressedPointer>>(&raw mut hash, holder);
    for i in 0..kNumElements as u32 {
        BasicMember_501a::internal_op_assign_T_b2b1d(
            (&raw mut (*holder).fields as *mut BasicMember_501a).offset(i as isize),
            MakeGarbageCollected_GCedWithComposite(handle),
        );
        hash_combine::<*mut GCedWithComposite>(
            &raw mut hash,
            BasicMember_501a::internal_Get_const_8bca7(
                (&raw mut (*holder).fields as *mut BasicMember_501a).offset(i as isize),
            ),
        );
    }
    let mut visitor = HashingVisitor::new();
    {
        let mut gtest_ar = rt::room!(AssertionResult);
        EqHelper::Compare_u32_usize(
            &raw mut gtest_ar,
            c"0u".as_ptr(),
            c"GCType::TraceCount()".as_ptr(),
            &0,
            &GCedWithMultipleMember::<CompressedPointer>::TraceCount(),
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
                    c"../../test/unittests/heap/cppgc/visitor-unittest.cc".as_ptr(),
                    415,
                    AssertionResult::failure_message(&raw const gtest_ar),
                );
                AssertHelper::op_assign(t_3.live(), a_2);
            }
        }
    }
    DispatchingVisitor::TraceForTesting_57f0(&raw mut visitor.base, holder);
    {
        let mut gtest_ar = rt::room!(AssertionResult);
        EqHelper::Compare_usize_usize(
            &raw mut gtest_ar,
            c"GCType::kExpectedTraceCount".as_ptr(),
            c"GCType::TraceCount()".as_ptr(),
            GCedWithMultipleMember_Member_GCedWithComposite_kExpectedTraceCount_.p(),
            &GCedWithMultipleMember::<CompressedPointer>::TraceCount(),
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
                    c"../../test/unittests/heap/cppgc/visitor-unittest.cc".as_ptr(),
                    417,
                    AssertionResult::failure_message(&raw const gtest_ar),
                );
                AssertHelper::op_assign(t_6.live(), a_5);
            }
        }
    }
    {
        let mut gtest_ar = rt::room!(AssertionResult);
        CmpHelperNE_u32_usize(&raw mut gtest_ar, c"0u".as_ptr(), c"hash".as_ptr(), &0, &raw const hash);
        let _gtest_ar_3 = rt::guard(&raw mut gtest_ar);
        if !AssertionResult::to_bool(&raw const gtest_ar) {
            {
                rt::temp!(t_7, Message);
                rt::temp!(t_9, AssertHelper);
                Message::ctor(t_7.p());
                let a_8 = t_7.live() as *const Message;
                AssertHelper::ctor(
                    t_9.p(),
                    TestPartResult::kNonFatalFailure,
                    c"../../test/unittests/heap/cppgc/visitor-unittest.cc".as_ptr(),
                    418,
                    AssertionResult::failure_message(&raw const gtest_ar),
                );
                AssertHelper::op_assign(t_9.live(), a_8);
            }
        }
    }
    {
        let mut gtest_ar = rt::room!(AssertionResult);
        EqHelper::Compare_usize_usize(
            &raw mut gtest_ar,
            c"hash".as_ptr(),
            c"visitor.hash()".as_ptr(),
            &raw const hash,
            &HashingVisitor::hash(&raw const visitor),
        );
        let _gtest_ar_4 = rt::guard(&raw mut gtest_ar);
        if !AssertionResult::to_bool(&raw const gtest_ar) {
            {
                rt::temp!(t_10, Message);
                rt::temp!(t_12, AssertHelper);
                Message::ctor(t_10.p());
                let a_11 = t_10.live() as *const Message;
                AssertHelper::ctor(
                    t_12.p(),
                    TestPartResult::kNonFatalFailure,
                    c"../../test/unittests/heap/cppgc/visitor-unittest.cc".as_ptr(),
                    419,
                    AssertionResult::failure_message(&raw const gtest_ar),
                );
                AssertHelper::op_assign(t_12.live(), a_11);
            }
        }
    }
}

pub unsafe fn DispatchMultipleMemberTest_8114(handle: *mut AllocationHandle) {
    let mut hash: usize = 0;
    let holder = MakeGarbageCollected_ab30(handle);
    hash_combine::<*mut GCedWithMultipleMember<RawPointer>>(&raw mut hash, holder);
    for i in 0..kNumElements as u32 {
        BasicMember_22e9::internal_op_assign_T_4d667(
            (&raw mut (*holder).fields as *mut BasicMember_22e9).offset(i as isize),
            MakeGarbageCollected_GCedWithComposite(handle),
        );
        hash_combine::<*mut GCedWithComposite>(
            &raw mut hash,
            BasicMember_22e9::internal_Get_const_669eb(
                (&raw mut (*holder).fields as *mut BasicMember_22e9).offset(i as isize),
            ),
        );
    }
    let mut visitor = HashingVisitor::new();
    {
        let mut gtest_ar = rt::room!(AssertionResult);
        EqHelper::Compare_u32_usize(
            &raw mut gtest_ar,
            c"0u".as_ptr(),
            c"GCType::TraceCount()".as_ptr(),
            &0,
            &GCedWithMultipleMember::<RawPointer>::TraceCount(),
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
                    c"../../test/unittests/heap/cppgc/visitor-unittest.cc".as_ptr(),
                    415,
                    AssertionResult::failure_message(&raw const gtest_ar),
                );
                AssertHelper::op_assign(t_3.live(), a_2);
            }
        }
    }
    DispatchingVisitor::TraceForTesting_8162(&raw mut visitor.base, holder);
    {
        let mut gtest_ar = rt::room!(AssertionResult);
        EqHelper::Compare_usize_usize(
            &raw mut gtest_ar,
            c"GCType::kExpectedTraceCount".as_ptr(),
            c"GCType::TraceCount()".as_ptr(),
            GCedWithMultipleMember_d124_kExpectedTraceCount_.p(),
            &GCedWithMultipleMember::<RawPointer>::TraceCount(),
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
                    c"../../test/unittests/heap/cppgc/visitor-unittest.cc".as_ptr(),
                    417,
                    AssertionResult::failure_message(&raw const gtest_ar),
                );
                AssertHelper::op_assign(t_6.live(), a_5);
            }
        }
    }
    {
        let mut gtest_ar = rt::room!(AssertionResult);
        CmpHelperNE_u32_usize(&raw mut gtest_ar, c"0u".as_ptr(), c"hash".as_ptr(), &0, &raw const hash);
        let _gtest_ar_3 = rt::guard(&raw mut gtest_ar);
        if !AssertionResult::to_bool(&raw const gtest_ar) {
            {
                rt::temp!(t_7, Message);
                rt::temp!(t_9, AssertHelper);
                Message::ctor(t_7.p());
                let a_8 = t_7.live() as *const Message;
                AssertHelper::ctor(
                    t_9.p(),
                    TestPartResult::kNonFatalFailure,
                    c"../../test/unittests/heap/cppgc/visitor-unittest.cc".as_ptr(),
                    418,
                    AssertionResult::failure_message(&raw const gtest_ar),
                );
                AssertHelper::op_assign(t_9.live(), a_8);
            }
        }
    }
    {
        let mut gtest_ar = rt::room!(AssertionResult);
        EqHelper::Compare_usize_usize(
            &raw mut gtest_ar,
            c"hash".as_ptr(),
            c"visitor.hash()".as_ptr(),
            &raw const hash,
            &HashingVisitor::hash(&raw const visitor),
        );
        let _gtest_ar_4 = rt::guard(&raw mut gtest_ar);
        if !AssertionResult::to_bool(&raw const gtest_ar) {
            {
                rt::temp!(t_10, Message);
                rt::temp!(t_12, AssertHelper);
                Message::ctor(t_10.p());
                let a_11 = t_10.live() as *const Message;
                AssertHelper::ctor(
                    t_12.p(),
                    TestPartResult::kNonFatalFailure,
                    c"../../test/unittests/heap/cppgc/visitor-unittest.cc".as_ptr(),
                    419,
                    AssertionResult::failure_message(&raw const gtest_ar),
                );
                AssertHelper::op_assign(t_12.live(), a_11);
            }
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct VisitorTest_DispatchToMultipleMember_Test {
    pub base: VisitorTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct VisitorTest_DispatchToMultipleMember_Test_vtable {
    pub destroy: unsafe fn(*mut VisitorTest_DispatchToMultipleMember_Test),
    pub delete: unsafe fn(*mut VisitorTest_DispatchToMultipleMember_Test),
    pub SetUp: unsafe fn(*mut VisitorTest_DispatchToMultipleMember_Test),
    pub TearDown: unsafe fn(*mut VisitorTest_DispatchToMultipleMember_Test),
    pub TestBody: unsafe fn(*mut VisitorTest_DispatchToMultipleMember_Test),
    pub Setup: unsafe fn(*mut VisitorTest_DispatchToMultipleMember_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static VisitorTest_DispatchToMultipleMember_Test_VTABLE: rt::Const<(
    rt::VTable<VisitorTest_DispatchToMultipleMember_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: VisitorTest_DispatchToMultipleMember_Test_vtable {
        destroy: VisitorTest_DispatchToMultipleMember_Test::dtor,
        delete: |p0| unsafe {
            VisitorTest_DispatchToMultipleMember_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: VisitorTest_DispatchToMultipleMember_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl VisitorTest_DispatchToMultipleMember_Test {
    pub unsafe fn TestBody(this: *mut Self) {
        DispatchMultipleMemberTest_6596(TestWithHeap::GetAllocationHandle(&raw const (*this).base.base.base));
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        VisitorTest::ctor(this as *mut VisitorTest);
        *(this as *mut *const rt::Table) =
            &raw const VisitorTest_DispatchToMultipleMember_Test_VTABLE.0.0.slots as *const rt::Table;
    }
}

pub static VisitorTest_DispatchToMultipleMember_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_VisitorTest_DispatchToMultipleMember_Test_test_info_() {
    *VisitorTest_DispatchToMultipleMember_Test_test_info_.start() =
        {
            rt::temp!(t_1, basic_string<i8>);
            rt::temp!(t_3, basic_string<i8>);
            rt::temp!(t_2, CodeLocation);
            rt::temp!(t_4, __Cr_unique_ptr_7713_17713);
            <basic_string<i8>>::ctor_0(t_1.p(), c"VisitorTest".as_ptr(), rt::zeroed!(allocator<i8>));
            MakeAndRegisterTestInfo(
                t_1.live(),
                c"DispatchToMultipleMember".as_ptr(),
                std::ptr::null::<i8>(),
                std::ptr::null::<i8>(),
                {
                    CodeLocation::ctor_string(
                        t_2.p(),
                        {
                            <basic_string<i8>>::ctor_0(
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
                GetTypeId_VisitorTest(),
                SuiteApiResolver::<VisitorTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_7e335(
                    c"../../test/unittests/heap/cppgc/visitor-unittest.cc".as_ptr(),
                    424,
                ),
                SuiteApiResolver::<VisitorTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_6e967(
                    c"../../test/unittests/heap/cppgc/visitor-unittest.cc".as_ptr(),
                    424,
                ),
                __Cr_unique_ptr_7713_17713::release({
                    *t_4.p() = make_unique_T_712::<TestFactoryImpl<VisitorTest_DispatchToMultipleMember_Test>>(
                        TestFactoryImpl::<VisitorTest_DispatchToMultipleMember_Test>::internal_new_339e9(),
                    );
                    t_4.live()
                }) as *mut TestFactoryBase,
            )
        };
}

impl VisitorTest_DispatchToMultipleMember_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { VisitorTest::dtor(this as *mut VisitorTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct VisitorTest_DispatchToMultipleUncompressedMember_Test {
    pub base: VisitorTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct VisitorTest_DispatchToMultipleUncompressedMember_Test_vtable {
    pub destroy: unsafe fn(*mut VisitorTest_DispatchToMultipleUncompressedMember_Test),
    pub delete: unsafe fn(*mut VisitorTest_DispatchToMultipleUncompressedMember_Test),
    pub SetUp: unsafe fn(*mut VisitorTest_DispatchToMultipleUncompressedMember_Test),
    pub TearDown: unsafe fn(*mut VisitorTest_DispatchToMultipleUncompressedMember_Test),
    pub TestBody: unsafe fn(*mut VisitorTest_DispatchToMultipleUncompressedMember_Test),
    pub Setup: unsafe fn(
        *mut VisitorTest_DispatchToMultipleUncompressedMember_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static VisitorTest_DispatchToMultipleUncompressedMember_Test_VTABLE: rt::Const<(
    rt::VTable<VisitorTest_DispatchToMultipleUncompressedMember_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: VisitorTest_DispatchToMultipleUncompressedMember_Test_vtable {
        destroy: VisitorTest_DispatchToMultipleUncompressedMember_Test::dtor,
        delete: |p0| unsafe {
            VisitorTest_DispatchToMultipleUncompressedMember_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: VisitorTest_DispatchToMultipleUncompressedMember_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl VisitorTest_DispatchToMultipleUncompressedMember_Test {
    pub unsafe fn TestBody(this: *mut Self) {
        DispatchMultipleMemberTest_8114(TestWithHeap::GetAllocationHandle(&raw const (*this).base.base.base));
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        VisitorTest::ctor(this as *mut VisitorTest);
        *(this as *mut *const rt::Table) =
            &raw const VisitorTest_DispatchToMultipleUncompressedMember_Test_VTABLE.0.0.slots as *const rt::Table;
    }
}

pub static VisitorTest_DispatchToMultipleUncompressedMember_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_VisitorTest_DispatchToMultipleUncompressedMember_Test_test_info_() {
    *VisitorTest_DispatchToMultipleUncompressedMember_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, __Cr_unique_ptr_a8a7_1a4a6f632a3ea8a7);
        <basic_string<i8>>::ctor_0(t_1.p(), c"VisitorTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"DispatchToMultipleUncompressedMember".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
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
            GetTypeId_VisitorTest(),
            SuiteApiResolver::<VisitorTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_7e335(
                c"../../test/unittests/heap/cppgc/visitor-unittest.cc".as_ptr(),
                429,
            ),
            SuiteApiResolver::<VisitorTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_6e967(
                c"../../test/unittests/heap/cppgc/visitor-unittest.cc".as_ptr(),
                429,
            ),
            __Cr_unique_ptr_a8a7_1a4a6f632a3ea8a7::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<VisitorTest_DispatchToMultipleUncompressedMember_Test>>(
                    TestFactoryImpl::<VisitorTest_DispatchToMultipleUncompressedMember_Test>::internal_new_c7eb3(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl VisitorTest_DispatchToMultipleUncompressedMember_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { VisitorTest::dtor(this as *mut VisitorTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GCedWithMultipleComposite {
    pub fields: [Composite; GCedWithMultipleComposite::kNumElements],
}

impl GCedWithMultipleComposite {
    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            fields: {
                rt::local!(v_1, [Composite; 17]);
                rt::construct_array(v_1 as *mut Composite, rt::len(v_1), |e_2| _ = Composite::new());
                *v_1
            },
        }
    }

    pub const kNumElements: usize = 17;

    pub const kExpectedTraceCount: usize = Self::kNumElements * Composite::kExpectedTraceCount;
}

pub static GCedWithMultipleComposite_kExpectedTraceCount_: rt::Const<usize> =
    rt::Const::new(GCedWithMultipleComposite::kExpectedTraceCount);

impl GCedWithMultipleComposite {
    #[inline]
    pub unsafe fn TraceCount() -> usize { Composite::TraceCount() }

    #[inline]
    pub unsafe fn Trace(this: *const Self, visitor: *mut Visitor) {
        Visitor::TraceMultiple_Composite(visitor, &raw const (*this).fields as *const Composite, Self::kNumElements);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GCedWithMultipleCompositeUninitializedVtable {
    pub fields: [CompositeWithVtable; GCedWithMultipleCompositeUninitializedVtable::kNumElements],
}

impl GCedWithMultipleCompositeUninitializedVtable {
    pub const kNumElements: usize = 17;

    pub const kExpectedTraceCount: usize = Self::kNumElements * CompositeWithVtable::kExpectedTraceCount;

    #[inline]
    pub unsafe fn TraceCount() -> usize { CompositeWithVtable::TraceCount() }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, initialized_fields: usize) {
        rt::construct_array(
            &raw mut (*this).fields as *mut CompositeWithVtable,
            rt::len(&raw const (*this).fields),
            |e_1| *e_1 = CompositeWithVtable::new(),
        );
        // Clear some vtable pointers. Such objects should not be traced.
        rt::memset(
            (&raw mut (*this).fields as *mut CompositeWithVtable).add(initialized_fields) as *mut rt::c_void,
            0i32,
            size_of::<CompositeWithVtable>().wrapping_mul(Self::kNumElements.wrapping_sub(initialized_fields)),
        );
    }

    #[inline]
    pub unsafe fn Trace(this: *const Self, visitor: *mut Visitor) {
        Visitor::TraceMultiple_CompositeWithVtable(
            visitor,
            &raw const (*this).fields as *const CompositeWithVtable,
            Self::kNumElements,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct VisitorTest_DispatchToMultipleCompositeObjects_Test {
    pub base: VisitorTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct VisitorTest_DispatchToMultipleCompositeObjects_Test_vtable {
    pub destroy: unsafe fn(*mut VisitorTest_DispatchToMultipleCompositeObjects_Test),
    pub delete: unsafe fn(*mut VisitorTest_DispatchToMultipleCompositeObjects_Test),
    pub SetUp: unsafe fn(*mut VisitorTest_DispatchToMultipleCompositeObjects_Test),
    pub TearDown: unsafe fn(*mut VisitorTest_DispatchToMultipleCompositeObjects_Test),
    pub TestBody: unsafe fn(*mut VisitorTest_DispatchToMultipleCompositeObjects_Test),
    pub Setup:
        unsafe fn(*mut VisitorTest_DispatchToMultipleCompositeObjects_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static VisitorTest_DispatchToMultipleCompositeObjects_Test_VTABLE: rt::Const<(
    rt::VTable<VisitorTest_DispatchToMultipleCompositeObjects_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: VisitorTest_DispatchToMultipleCompositeObjects_Test_vtable {
        destroy: VisitorTest_DispatchToMultipleCompositeObjects_Test::dtor,
        delete: |p0| unsafe {
            VisitorTest_DispatchToMultipleCompositeObjects_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: VisitorTest_DispatchToMultipleCompositeObjects_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl VisitorTest_DispatchToMultipleCompositeObjects_Test {
    pub unsafe fn TestBody(this: *mut Self) {
        let holder = MakeGarbageCollected_GCedWithMultipleComposite(TestWithHeap::GetAllocationHandle(
            &raw const (*this).base.base.base,
        ));
        let mut visitor = DispatchingVisitor::new();
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_u32_usize(
                &raw mut gtest_ar,
                c"0u".as_ptr(),
                c"GCedWithMultipleComposite::TraceCount()".as_ptr(),
                &0,
                &GCedWithMultipleComposite::TraceCount(),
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
                        c"../../test/unittests/heap/cppgc/visitor-unittest.cc".as_ptr(),
                        480,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
            }
        }
        DispatchingVisitor::TraceForTesting_GCedWithMultipleComposite(&raw mut visitor, holder);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_usize_usize(
                &raw mut gtest_ar,
                c"GCedWithMultipleComposite::kExpectedTraceCount".as_ptr(),
                c"GCedWithMultipleComposite::TraceCount()".as_ptr(),
                GCedWithMultipleComposite_kExpectedTraceCount_.p(),
                &GCedWithMultipleComposite::TraceCount(),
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
                        c"../../test/unittests/heap/cppgc/visitor-unittest.cc".as_ptr(),
                        483,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_6.live(), a_5);
                }
            }
        }
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        VisitorTest::ctor(this as *mut VisitorTest);
        *(this as *mut *const rt::Table) =
            &raw const VisitorTest_DispatchToMultipleCompositeObjects_Test_VTABLE.0.0.slots as *const rt::Table;
    }
}

pub static VisitorTest_DispatchToMultipleCompositeObjects_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_VisitorTest_DispatchToMultipleCompositeObjects_Test_test_info_() {
    *VisitorTest_DispatchToMultipleCompositeObjects_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_ec17);
        <basic_string<i8>>::ctor_0(t_1.p(), c"VisitorTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"DispatchToMultipleCompositeObjects".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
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
            GetTypeId_VisitorTest(),
            SuiteApiResolver::<VisitorTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_7e335(
                c"../../test/unittests/heap/cppgc/visitor-unittest.cc".as_ptr(),
                476,
            ),
            SuiteApiResolver::<VisitorTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_6e967(
                c"../../test/unittests/heap/cppgc/visitor-unittest.cc".as_ptr(),
                476,
            ),
            unique_ptr_ec17::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<VisitorTest_DispatchToMultipleCompositeObjects_Test>>(
                    TestFactoryImpl::<VisitorTest_DispatchToMultipleCompositeObjects_Test>::internal_new_d322d(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl VisitorTest_DispatchToMultipleCompositeObjects_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { VisitorTest::dtor(this as *mut VisitorTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct VisitorTest_DispatchMultipleInlinedObjectsWithClearedVtable_Test {
    pub base: VisitorTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct VisitorTest_DispatchMultipleInlinedObjectsWithClearedVtable_Test_vtable {
    pub destroy: unsafe fn(*mut VisitorTest_DispatchMultipleInlinedObjectsWithClearedVtable_Test),
    pub delete: unsafe fn(*mut VisitorTest_DispatchMultipleInlinedObjectsWithClearedVtable_Test),
    pub SetUp: unsafe fn(*mut VisitorTest_DispatchMultipleInlinedObjectsWithClearedVtable_Test),
    pub TearDown: unsafe fn(*mut VisitorTest_DispatchMultipleInlinedObjectsWithClearedVtable_Test),
    pub TestBody: unsafe fn(*mut VisitorTest_DispatchMultipleInlinedObjectsWithClearedVtable_Test),
    pub Setup: unsafe fn(
        *mut VisitorTest_DispatchMultipleInlinedObjectsWithClearedVtable_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static VisitorTest_DispatchMultipleInlinedObjectsWithClearedVtable_Test_VTABLE: rt::Const<(
    rt::VTable<VisitorTest_DispatchMultipleInlinedObjectsWithClearedVtable_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: VisitorTest_DispatchMultipleInlinedObjectsWithClearedVtable_Test_vtable {
        destroy: VisitorTest_DispatchMultipleInlinedObjectsWithClearedVtable_Test::dtor,
        delete: |p0| unsafe {
            VisitorTest_DispatchMultipleInlinedObjectsWithClearedVtable_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: VisitorTest_DispatchMultipleInlinedObjectsWithClearedVtable_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl VisitorTest_DispatchMultipleInlinedObjectsWithClearedVtable_Test {
    pub unsafe fn TestBody(this: *mut Self) {
        let holder = MakeGarbageCollected_8dcf(
            TestWithHeap::GetAllocationHandle(&raw const (*this).base.base.base),
            &mut (GCedWithMultipleComposite::kNumElements / 2),
        );
        let mut visitor = DispatchingVisitor::new();
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_u32_usize(
                &raw mut gtest_ar,
                c"0u".as_ptr(),
                c"GCedWithMultipleCompositeUninitializedVtable::TraceCount()".as_ptr(),
                &0,
                &GCedWithMultipleCompositeUninitializedVtable::TraceCount(),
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
                        c"../../test/unittests/heap/cppgc/visitor-unittest.cc".as_ptr(),
                        491,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
            }
        }
        DispatchingVisitor::TraceForTesting_2589(&raw mut visitor, holder);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_usize_usize(
                &raw mut gtest_ar,
                c"GCedWithMultipleCompositeUninitializedVtable::kExpectedTraceCount / 2".as_ptr(),
                c"GCedWithMultipleCompositeUninitializedVtable::TraceCount()".as_ptr(),
                &(GCedWithMultipleCompositeUninitializedVtable::kExpectedTraceCount / 2),
                &GCedWithMultipleCompositeUninitializedVtable::TraceCount(),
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
                        c"../../test/unittests/heap/cppgc/visitor-unittest.cc".as_ptr(),
                        495,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_6.live(), a_5);
                }
            }
        }
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        VisitorTest::ctor(this as *mut VisitorTest);
        *(this as *mut *const rt::Table) =
            &raw const VisitorTest_DispatchMultipleInlinedObjectsWithClearedVtable_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }
}

pub static VisitorTest_DispatchMultipleInlinedObjectsWithClearedVtable_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_VisitorTest_DispatchMultipleInlinedObjectsWithClearedVtable_Test_test_info_() {
    *VisitorTest_DispatchMultipleInlinedObjectsWithClearedVtable_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_831a);
        <basic_string<i8>>::ctor_0(t_1.p(), c"VisitorTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"DispatchMultipleInlinedObjectsWithClearedVtable".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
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
            GetTypeId_VisitorTest(),
            SuiteApiResolver::<VisitorTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_7e335(
                c"../../test/unittests/heap/cppgc/visitor-unittest.cc".as_ptr(),
                486,
            ),
            SuiteApiResolver::<VisitorTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_6e967(
                c"../../test/unittests/heap/cppgc/visitor-unittest.cc".as_ptr(),
                486,
            ),
            unique_ptr_831a::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<VisitorTest_DispatchMultipleInlinedObjectsWithClearedVtable_Test>,
                >(TestFactoryImpl::<
                    VisitorTest_DispatchMultipleInlinedObjectsWithClearedVtable_Test,
                >::internal_new_303f7());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl VisitorTest_DispatchMultipleInlinedObjectsWithClearedVtable_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { VisitorTest::dtor(this as *mut VisitorTest); }
}
