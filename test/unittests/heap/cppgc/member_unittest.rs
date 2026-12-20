// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/heap/cppgc/member-unittest.cc

use crate::include::cppgc::garbage_collected::GarbageCollectedMixin;
use crate::include::cppgc::heap::Heap;
use crate::include::cppgc::internal::api_constants::{kCagedHeapMaxReservationSize, kPointerCompressionShift};
use crate::include::cppgc::internal::caged_heap::CagedHeapBase;
use crate::include::cppgc::internal::member_storage::CompressedPointer;
use crate::include::cppgc::sentinel_pointer::{SentinelPointer, kSentinelPointer, kSentinelPointer_};
use crate::include::cppgc::tagged_member::TaggedUncompressedMember_GCed_TestTag1_TestTag2;
use crate::include::cppgc::visitor::Visitor;
use crate::include::v8_source_location::SourceLocation;
use crate::lib::__memory::allocator::allocator_i8;
use crate::lib::source_location::source_location;
use crate::lib::string::string;
use crate::lib::string_view::string_view;
use crate::src::heap::cppgc_internal::globals::{kAllocationGranularity, kPageSize};
use crate::test_::unittests::copies::include::cppgc::allocation::{
    MakeGarbageCollected_9ae0, MakeGarbageCollected_GCedWithMembers, MakeGarbageCollected_GCedWithMembers_129e,
    MakeGarbageCollected_GCedWithMembers_c3b6, cppgc_MakeGarbageCollected_DerivedGCed_AllocationHandle_ref_336_a3195,
    cppgc_MakeGarbageCollected_GCed_AllocationHandle_ref_336_49947,
};
use crate::test_::unittests::copies::include::cppgc::member::{
    BasicMember_24a8, BasicMember_DerivedGCed_3618, BasicMember_DerivedGCed_b3a2, BasicMember_DerivedGCed_fc00,
    BasicMember_DerivedMixin_78f8, BasicMember_GCedWithMembers_3a38, BasicMember_GCedWithMembers_a876,
    BasicMember_GCed_4afd, BasicMember_GCed_50b4, BasicMember_GCed_990e, BasicMember_const_GCed_a6c6,
    BasicMember_const_GCed_a77d, BasicMember_const_GCed_e2ca, MemberBase_CompressedPointer_AtomicInitializerTag,
    MemberWithCustomBarrier, MemberWithCustomChecking, op_eq_DerivedGCed_91b8, op_eq_DerivedGCed_f26d,
    op_eq_DerivedMixin_186c, op_eq_GCed_0eb9, op_eq_GCed_27a0, op_eq_GCed_31bb, op_eq_GCed_6150, op_eq_GCed_66f9,
    op_eq_GCed_8276, op_eq_GCed_83f0, op_eq_GCed_8da3, op_eq_GCed_96e9, op_eq_GCed_bd47, op_eq_GCed_c6d0,
    op_eq_GCed_f12c, op_ne_DerivedGCed_1840, op_ne_DerivedGCed_c073, op_ne_DerivedMixin_4764, op_ne_GCed_018f,
    op_ne_GCed_060a, op_ne_GCed_1ce4, op_ne_GCed_1cef, op_ne_GCed_2cce, op_ne_GCed_3931, op_ne_GCed_4823,
    op_ne_GCed_5a35, op_ne_GCed_91cb, op_ne_GCed_a395, op_ne_GCed_b2df, op_ne_GCed_e64c,
};
use crate::test_::unittests::copies::include::cppgc::persistent::{
    BasicPersistent_84ec, BasicPersistent_DerivedGCed_56c6, BasicPersistent_GCedWithMembers_6f83, BasicPersistent_e05b,
    internal_BasicPersistent_DerivedGCed_WeakPersistentPolicy_63f23,
    internal_BasicPersistent_GCed_StrongPersistentPolicy_57466,
    internal_BasicPersistent_GCed_WeakPersistentPolicy_aa0c8,
};
use crate::test_::unittests::copies::lib::__algorithm::find::find_4e11;
use crate::test_::unittests::copies::lib::__iterator::wrap_iter::{__wrap_iter_7393, op_eq___wrap_iter_7393_ref};
use crate::test_::unittests::copies::lib::__memory::unique_ptr::{
    __Cr_make_unique_3ab0_712_e3ab0, __Cr_make_unique_ffa5_712_effa5, __Cr_unique_ptr_9924_59924,
    __Cr_unique_ptr_c39b_9c39b, __Cr_unique_ptr_f5d1_bf5d1, __Cr_unique_ptr_fccc_e7985fff2d8ffccc, make_unique_1a27,
    make_unique_1c35, make_unique_1d04, make_unique_1fd1, make_unique_43fd, make_unique_4fda, make_unique_5c4f,
    make_unique_9948, make_unique_a3d0, make_unique_a819, make_unique_a84a, make_unique_a879, make_unique_c748,
    make_unique_d415, make_unique_d496, make_unique_e689, unique_ptr_002e, unique_ptr_1161, unique_ptr_119b,
    unique_ptr_209e, unique_ptr_4b4c, unique_ptr_67b9, unique_ptr_80be, unique_ptr_979c, unique_ptr_c1e4,
    unique_ptr_c956, unique_ptr_dcf9, unique_ptr_eaa1, unique_ptr_eecf, unique_ptr_fbe7,
};
use crate::test_::unittests::copies::lib::__vector::vector::vector_646c;
use crate::test_::unittests::copies::lib::source_location::{
    __Cr_source_location___impl_value_1b26d, __Cr_source_location___impl_value_21897,
    __Cr_source_location___impl_value_21d0c, __Cr_source_location___impl_value_4b7c2,
    __Cr_source_location___impl_value_6740c, __Cr_source_location___impl_value_6f01b,
    __Cr_source_location___impl_value_75859, __Cr_source_location___impl_value_78a24,
    __Cr_source_location___impl_value_7c814, __Cr_source_location___impl_value_889e1,
    __Cr_source_location___impl_value_8b1ed, __Cr_source_location___impl_value_8d420,
    __Cr_source_location___impl_value_94f93, __Cr_source_location___impl_value_99575,
    __Cr_source_location___impl_value_9c96c, __Cr_source_location___impl_value_a0f13,
    __Cr_source_location___impl_value_b4d6a, __Cr_source_location___impl_value_c4f3f,
    __Cr_source_location___impl_value_d055d, __Cr_source_location___impl_value_d26ab,
    __Cr_source_location___impl_value_d5091, __Cr_source_location___impl_value_d53c8,
    __Cr_source_location___impl_value_dc662, __Cr_source_location___impl_value_dd049,
    __Cr_source_location___impl_value_dde0f, __Cr_source_location___impl_value_f3945,
    __Cr_source_location___impl_value_f4a6c, __Cr_source_location___impl_value_fd12f,
};
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::gtest::{
    CmpHelperNE_a86c, CmpHelperNE_void_ptr_void_ptr,
    internal_CmpHelperNE_mutrtcvoid_GCed_ptr_i8_ptr_i8_ptr_mutrtcvoid_ref_GCed_ptr_ref_1477_16a53,
};
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    GetTypeId_MemberHeapTest, GetTypeId_MemberTest, SuiteApiResolver_MemberHeapTest, SuiteApiResolver_MemberTest,
};
use crate::test_::unittests::heap::cppgc::tests::{TestSupportingAllocationOnly, TestWithHeap};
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
pub struct GCed_vtable {
    pub Trace: unsafe fn(*const GCed, *mut Visitor),
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GCed {
    pub vptr: *const rt::Table,
    pub d: f64,
}

pub static GCed_VTABLE: rt::Const<(rt::VTable<GCed_vtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: GCed_vtable { Trace: GCed::Trace },
},));

impl GCed {
    #[inline]
    pub unsafe fn new() -> Self { Self { vptr: &raw const GCed_VTABLE.0.0.slots as *const rt::Table, d: 0.0 } }

    #[inline]
    pub unsafe fn Trace(this: *const Self, p1: *mut Visitor) {}
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DerivedMixin_vtable {
    pub Trace: unsafe fn(*const DerivedMixin, *mut Visitor),
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DerivedMixin {
    pub base: GarbageCollectedMixin,
}

pub static DerivedMixin_VTABLE: rt::Const<(rt::VTable<DerivedMixin_vtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: DerivedMixin_vtable { Trace: DerivedMixin::Trace },
},));

impl DerivedMixin {
    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self { base: GarbageCollectedMixin::new() };
        this.base.vptr = &raw const DerivedMixin_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn Trace(this: *const Self, v: *mut Visitor) {}
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DerivedGCed_vtable {
    pub Trace: unsafe fn(*const DerivedGCed, *mut Visitor),
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DerivedGCed {
    pub base_GCed: GCed,
    pub base_DerivedMixin: DerivedMixin,
}

pub static DerivedGCed_VTABLE: rt::Const<(rt::VTable<DerivedGCed_vtable>, rt::VTable<DerivedMixin_vtable>)> =
    rt::Const::new((
        rt::VTable {
            offset_to_top: 0,
            type_info: std::ptr::null(),
            slots: DerivedGCed_vtable { Trace: DerivedGCed::Trace },
        },
        rt::VTable {
            offset_to_top: -16,
            type_info: std::ptr::null(),
            slots: DerivedMixin_vtable {
                Trace: |p0, p1| unsafe { DerivedGCed::Trace((p0 as *const u8).sub(16) as *const DerivedGCed, p1) },
            },
        },
    ));

impl DerivedGCed {
    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self { base_GCed: GCed::new(), base_DerivedMixin: DerivedMixin::new() };
        this.base_GCed.vptr = &raw const DerivedGCed_VTABLE.0.0.slots as *const rt::Table;
        this.base_DerivedMixin.base.vptr = &raw const DerivedGCed_VTABLE.0.1.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn Trace(this: *const Self, v: *mut Visitor) {}
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CustomWriteBarrierPolicy {
    pub _empty: u8,
}

impl CustomWriteBarrierPolicy {
    #[inline]
    pub unsafe fn InitializingBarrier(slot: *const rt::c_void, value: *const rt::c_void) {
        *CustomWriteBarrierPolicy_InitializingWriteBarriersTriggered.p() =
            (*CustomWriteBarrierPolicy_InitializingWriteBarriersTriggered.p()).wrapping_add(1);
    }

    #[inline]
    pub unsafe fn AssigningBarrier_0(slot: *const rt::c_void, value: *const rt::c_void) {
        *CustomWriteBarrierPolicy_AssigningWriteBarriersTriggered.p() =
            (*CustomWriteBarrierPolicy_AssigningWriteBarriersTriggered.p()).wrapping_add(1);
    }

    #[inline]
    pub unsafe fn AssigningBarrier_0_CompressedPointer(slot: *const rt::c_void, p2: CompressedPointer) {
        *CustomWriteBarrierPolicy_AssigningWriteBarriersTriggered.p() =
            (*CustomWriteBarrierPolicy_AssigningWriteBarriersTriggered.p()).wrapping_add(1);
    }
}

pub static CustomWriteBarrierPolicy_InitializingWriteBarriersTriggered: rt::Global<usize> = rt::Global::new(0);

pub static CustomWriteBarrierPolicy_AssigningWriteBarriersTriggered: rt::Global<usize> = rt::Global::new(0);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CustomCheckingPolicy {
    pub _empty: u8,
}

impl CustomCheckingPolicy {
    #[inline]
    pub unsafe fn CheckPointer_GCed(this: *mut Self, ptr: *const GCed) {
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            CmpHelperNE_a86c(
                &raw mut gtest_ar,
                c"Cached.cend()".as_ptr(),
                c"std::find(Cached.cbegin(), Cached.cend(), ptr)".as_ptr(),
                &vector_646c::cend(CustomCheckingPolicy_Cached.p()),
                &find_4e11(
                    vector_646c::cbegin(CustomCheckingPolicy_Cached.p()),
                    vector_646c::cend(CustomCheckingPolicy_Cached.p()),
                    &raw const ptr,
                ),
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
                        c"../../test/unittests/heap/cppgc/member-unittest.cc".as_ptr(),
                        128,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
            }
        }
        *CustomCheckingPolicy_ChecksTriggered.p() = (*CustomCheckingPolicy_ChecksTriggered.p()).wrapping_add(1);
    }
}

pub static CustomCheckingPolicy_Cached: rt::Global<vector_646c> = rt::Global::zeroed();

pub unsafe fn start_CustomCheckingPolicy_Cached() { rt::at_exit(CustomCheckingPolicy_Cached.p()); }

pub static CustomCheckingPolicy_ChecksTriggered: rt::Global<usize> = rt::Global::new(0);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MemberTest {
    pub base: TestSupportingAllocationOnly,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MemberTest_vtable {
    pub destroy: unsafe fn(*mut MemberTest),
    pub delete: unsafe fn(*mut MemberTest),
    pub SetUp: unsafe fn(*mut MemberTest),
    pub TearDown: unsafe fn(*mut MemberTest),
    pub TestBody: unsafe fn(*mut MemberTest),
    pub Setup: unsafe fn(*mut MemberTest) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static MemberTest_VTABLE: rt::Const<(rt::VTable<MemberTest_vtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: MemberTest_vtable {
        destroy: MemberTest::dtor,
        delete: |p0| unsafe {
            MemberTest::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: |p0| rt::pure_virtual(),
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl MemberTest {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        TestSupportingAllocationOnly::ctor(this as *mut TestSupportingAllocationOnly);
        *(this as *mut *const rt::Table) = &raw const MemberTest_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        TestSupportingAllocationOnly::dtor(this as *mut TestSupportingAllocationOnly);
    }
}

pub unsafe fn EmptyTest_Member() {
    let mut empty = BasicMember_GCed_990e::new();
    {
        let mut gtest_ar = rt::room!(AssertionResult);
        EqHelper::internal_Compare_GCed_i8_ptr_i8_ptr_mutrtcvoid_GCed_ptr_1434_a2f08(
            &raw mut gtest_ar,
            c"nullptr".as_ptr(),
            c"empty.Get()".as_ptr(),
            std::ptr::null_mut::<rt::c_void>(),
            BasicMember_GCed_990e::Get(&raw const empty),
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
                    c"../../test/unittests/heap/cppgc/member-unittest.cc".as_ptr(),
                    147,
                    AssertionResult::failure_message(&raw const gtest_ar),
                );
                AssertHelper::op_assign(t_3.live(), a_2);
            }
        }
    }
    {
        let mut gtest_ar = rt::room!(AssertionResult);
        EqHelper::internal_Compare_GCed_i8_ptr_i8_ptr_mutrtcvoid_GCed_ptr_1434_a2f08(
            &raw mut gtest_ar,
            c"nullptr".as_ptr(),
            c"empty.Release()".as_ptr(),
            std::ptr::null_mut::<rt::c_void>(),
            BasicMember_GCed_990e::Release(&raw mut empty),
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
                    c"../../test/unittests/heap/cppgc/member-unittest.cc".as_ptr(),
                    148,
                    AssertionResult::failure_message(&raw const gtest_ar),
                );
                AssertHelper::op_assign(t_6.live(), a_5);
            }
        }
    }
    let mut empty = BasicMember_GCed_990e::new_mutrtcvoid(std::ptr::null_mut::<rt::c_void>());
    {
        let mut gtest_ar = rt::room!(AssertionResult);
        EqHelper::internal_Compare_GCed_i8_ptr_i8_ptr_mutrtcvoid_GCed_ptr_1434_a2f08(
            &raw mut gtest_ar,
            c"nullptr".as_ptr(),
            c"empty.Get()".as_ptr(),
            std::ptr::null_mut::<rt::c_void>(),
            BasicMember_GCed_990e::Get(&raw const empty),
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
                    c"../../test/unittests/heap/cppgc/member-unittest.cc".as_ptr(),
                    152,
                    AssertionResult::failure_message(&raw const gtest_ar),
                );
                AssertHelper::op_assign(t_9.live(), a_8);
            }
        }
    }
    {
        let mut gtest_ar = rt::room!(AssertionResult);
        EqHelper::internal_Compare_GCed_i8_ptr_i8_ptr_mutrtcvoid_GCed_ptr_1434_a2f08(
            &raw mut gtest_ar,
            c"nullptr".as_ptr(),
            c"empty.Release()".as_ptr(),
            std::ptr::null_mut::<rt::c_void>(),
            BasicMember_GCed_990e::Release(&raw mut empty),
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
                    c"../../test/unittests/heap/cppgc/member-unittest.cc".as_ptr(),
                    153,
                    AssertionResult::failure_message(&raw const gtest_ar),
                );
                AssertHelper::op_assign(t_12.live(), a_11);
            }
        }
    }
    // Move-constructs empty from another Member that is created from nullptr.
    let mut empty = BasicMember_const_GCed_a6c6::new(std::ptr::null_mut::<rt::c_void>());
    {
        let mut gtest_ar = rt::room!(AssertionResult);
        EqHelper::Compare_const_GCed(
            &raw mut gtest_ar,
            c"nullptr".as_ptr(),
            c"empty.Get()".as_ptr(),
            std::ptr::null_mut::<rt::c_void>(),
            BasicMember_const_GCed_a6c6::Get(&raw const empty),
        );
        let _gtest_ar_5 = rt::guard(&raw mut gtest_ar);
        if !AssertionResult::to_bool(&raw const gtest_ar) {
            {
                rt::temp!(t_13, Message);
                rt::temp!(t_15, AssertHelper);
                Message::ctor(t_13.p());
                let a_14 = t_13.live() as *const Message;
                AssertHelper::ctor(
                    t_15.p(),
                    TestPartResult::kNonFatalFailure,
                    c"../../test/unittests/heap/cppgc/member-unittest.cc".as_ptr(),
                    158,
                    AssertionResult::failure_message(&raw const gtest_ar),
                );
                AssertHelper::op_assign(t_15.live(), a_14);
            }
        }
    }
    {
        let mut gtest_ar = rt::room!(AssertionResult);
        EqHelper::Compare_const_GCed(
            &raw mut gtest_ar,
            c"nullptr".as_ptr(),
            c"empty.Release()".as_ptr(),
            std::ptr::null_mut::<rt::c_void>(),
            BasicMember_const_GCed_a6c6::Release(&raw mut empty),
        );
        let _gtest_ar_6 = rt::guard(&raw mut gtest_ar);
        if !AssertionResult::to_bool(&raw const gtest_ar) {
            {
                rt::temp!(t_16, Message);
                rt::temp!(t_18, AssertHelper);
                Message::ctor(t_16.p());
                let a_17 = t_16.live() as *const Message;
                AssertHelper::ctor(
                    t_18.p(),
                    TestPartResult::kNonFatalFailure,
                    c"../../test/unittests/heap/cppgc/member-unittest.cc".as_ptr(),
                    159,
                    AssertionResult::failure_message(&raw const gtest_ar),
                );
                AssertHelper::op_assign(t_18.live(), a_17);
            }
        }
    }
}

pub unsafe fn EmptyTest_UntracedMember() {
    let mut empty = BasicMember_GCed_50b4::new();
    {
        let mut gtest_ar = rt::room!(AssertionResult);
        EqHelper::internal_Compare_GCed_i8_ptr_i8_ptr_mutrtcvoid_GCed_ptr_1434_a2f08(
            &raw mut gtest_ar,
            c"nullptr".as_ptr(),
            c"empty.Get()".as_ptr(),
            std::ptr::null_mut::<rt::c_void>(),
            BasicMember_GCed_50b4::Get(&raw const empty),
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
                    c"../../test/unittests/heap/cppgc/member-unittest.cc".as_ptr(),
                    147,
                    AssertionResult::failure_message(&raw const gtest_ar),
                );
                AssertHelper::op_assign(t_3.live(), a_2);
            }
        }
    }
    {
        let mut gtest_ar = rt::room!(AssertionResult);
        EqHelper::internal_Compare_GCed_i8_ptr_i8_ptr_mutrtcvoid_GCed_ptr_1434_a2f08(
            &raw mut gtest_ar,
            c"nullptr".as_ptr(),
            c"empty.Release()".as_ptr(),
            std::ptr::null_mut::<rt::c_void>(),
            BasicMember_GCed_50b4::Release(&raw mut empty),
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
                    c"../../test/unittests/heap/cppgc/member-unittest.cc".as_ptr(),
                    148,
                    AssertionResult::failure_message(&raw const gtest_ar),
                );
                AssertHelper::op_assign(t_6.live(), a_5);
            }
        }
    }
    let mut empty = BasicMember_GCed_50b4::new_mutrtcvoid(std::ptr::null_mut::<rt::c_void>());
    {
        let mut gtest_ar = rt::room!(AssertionResult);
        EqHelper::internal_Compare_GCed_i8_ptr_i8_ptr_mutrtcvoid_GCed_ptr_1434_a2f08(
            &raw mut gtest_ar,
            c"nullptr".as_ptr(),
            c"empty.Get()".as_ptr(),
            std::ptr::null_mut::<rt::c_void>(),
            BasicMember_GCed_50b4::Get(&raw const empty),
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
                    c"../../test/unittests/heap/cppgc/member-unittest.cc".as_ptr(),
                    152,
                    AssertionResult::failure_message(&raw const gtest_ar),
                );
                AssertHelper::op_assign(t_9.live(), a_8);
            }
        }
    }
    {
        let mut gtest_ar = rt::room!(AssertionResult);
        EqHelper::internal_Compare_GCed_i8_ptr_i8_ptr_mutrtcvoid_GCed_ptr_1434_a2f08(
            &raw mut gtest_ar,
            c"nullptr".as_ptr(),
            c"empty.Release()".as_ptr(),
            std::ptr::null_mut::<rt::c_void>(),
            BasicMember_GCed_50b4::Release(&raw mut empty),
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
                    c"../../test/unittests/heap/cppgc/member-unittest.cc".as_ptr(),
                    153,
                    AssertionResult::failure_message(&raw const gtest_ar),
                );
                AssertHelper::op_assign(t_12.live(), a_11);
            }
        }
    }
    // Move-constructs empty from another Member that is created from nullptr.
    let mut empty = BasicMember_const_GCed_a77d::new(std::ptr::null_mut::<rt::c_void>());
    {
        let mut gtest_ar = rt::room!(AssertionResult);
        EqHelper::Compare_const_GCed(
            &raw mut gtest_ar,
            c"nullptr".as_ptr(),
            c"empty.Get()".as_ptr(),
            std::ptr::null_mut::<rt::c_void>(),
            BasicMember_const_GCed_a77d::Get(&raw const empty),
        );
        let _gtest_ar_5 = rt::guard(&raw mut gtest_ar);
        if !AssertionResult::to_bool(&raw const gtest_ar) {
            {
                rt::temp!(t_13, Message);
                rt::temp!(t_15, AssertHelper);
                Message::ctor(t_13.p());
                let a_14 = t_13.live() as *const Message;
                AssertHelper::ctor(
                    t_15.p(),
                    TestPartResult::kNonFatalFailure,
                    c"../../test/unittests/heap/cppgc/member-unittest.cc".as_ptr(),
                    158,
                    AssertionResult::failure_message(&raw const gtest_ar),
                );
                AssertHelper::op_assign(t_15.live(), a_14);
            }
        }
    }
    {
        let mut gtest_ar = rt::room!(AssertionResult);
        EqHelper::Compare_const_GCed(
            &raw mut gtest_ar,
            c"nullptr".as_ptr(),
            c"empty.Release()".as_ptr(),
            std::ptr::null_mut::<rt::c_void>(),
            BasicMember_const_GCed_a77d::Release(&raw mut empty),
        );
        let _gtest_ar_6 = rt::guard(&raw mut gtest_ar);
        if !AssertionResult::to_bool(&raw const gtest_ar) {
            {
                rt::temp!(t_16, Message);
                rt::temp!(t_18, AssertHelper);
                Message::ctor(t_16.p());
                let a_17 = t_16.live() as *const Message;
                AssertHelper::ctor(
                    t_18.p(),
                    TestPartResult::kNonFatalFailure,
                    c"../../test/unittests/heap/cppgc/member-unittest.cc".as_ptr(),
                    159,
                    AssertionResult::failure_message(&raw const gtest_ar),
                );
                AssertHelper::op_assign(t_18.live(), a_17);
            }
        }
    }
}

pub unsafe fn EmptyTest_WeakMember() {
    let mut empty = BasicMember_GCed_4afd::new();
    {
        let mut gtest_ar = rt::room!(AssertionResult);
        EqHelper::internal_Compare_GCed_i8_ptr_i8_ptr_mutrtcvoid_GCed_ptr_1434_a2f08(
            &raw mut gtest_ar,
            c"nullptr".as_ptr(),
            c"empty.Get()".as_ptr(),
            std::ptr::null_mut::<rt::c_void>(),
            BasicMember_GCed_4afd::Get(&raw const empty),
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
                    c"../../test/unittests/heap/cppgc/member-unittest.cc".as_ptr(),
                    147,
                    AssertionResult::failure_message(&raw const gtest_ar),
                );
                AssertHelper::op_assign(t_3.live(), a_2);
            }
        }
    }
    {
        let mut gtest_ar = rt::room!(AssertionResult);
        EqHelper::internal_Compare_GCed_i8_ptr_i8_ptr_mutrtcvoid_GCed_ptr_1434_a2f08(
            &raw mut gtest_ar,
            c"nullptr".as_ptr(),
            c"empty.Release()".as_ptr(),
            std::ptr::null_mut::<rt::c_void>(),
            BasicMember_GCed_4afd::Release(&raw mut empty),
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
                    c"../../test/unittests/heap/cppgc/member-unittest.cc".as_ptr(),
                    148,
                    AssertionResult::failure_message(&raw const gtest_ar),
                );
                AssertHelper::op_assign(t_6.live(), a_5);
            }
        }
    }
    let mut empty = BasicMember_GCed_4afd::new_mutrtcvoid(std::ptr::null_mut::<rt::c_void>());
    {
        let mut gtest_ar = rt::room!(AssertionResult);
        EqHelper::internal_Compare_GCed_i8_ptr_i8_ptr_mutrtcvoid_GCed_ptr_1434_a2f08(
            &raw mut gtest_ar,
            c"nullptr".as_ptr(),
            c"empty.Get()".as_ptr(),
            std::ptr::null_mut::<rt::c_void>(),
            BasicMember_GCed_4afd::Get(&raw const empty),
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
                    c"../../test/unittests/heap/cppgc/member-unittest.cc".as_ptr(),
                    152,
                    AssertionResult::failure_message(&raw const gtest_ar),
                );
                AssertHelper::op_assign(t_9.live(), a_8);
            }
        }
    }
    {
        let mut gtest_ar = rt::room!(AssertionResult);
        EqHelper::internal_Compare_GCed_i8_ptr_i8_ptr_mutrtcvoid_GCed_ptr_1434_a2f08(
            &raw mut gtest_ar,
            c"nullptr".as_ptr(),
            c"empty.Release()".as_ptr(),
            std::ptr::null_mut::<rt::c_void>(),
            BasicMember_GCed_4afd::Release(&raw mut empty),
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
                    c"../../test/unittests/heap/cppgc/member-unittest.cc".as_ptr(),
                    153,
                    AssertionResult::failure_message(&raw const gtest_ar),
                );
                AssertHelper::op_assign(t_12.live(), a_11);
            }
        }
    }
    // Move-constructs empty from another Member that is created from nullptr.
    let mut empty = BasicMember_const_GCed_e2ca::new(std::ptr::null_mut::<rt::c_void>());
    {
        let mut gtest_ar = rt::room!(AssertionResult);
        EqHelper::Compare_const_GCed(
            &raw mut gtest_ar,
            c"nullptr".as_ptr(),
            c"empty.Get()".as_ptr(),
            std::ptr::null_mut::<rt::c_void>(),
            BasicMember_const_GCed_e2ca::Get(&raw const empty),
        );
        let _gtest_ar_5 = rt::guard(&raw mut gtest_ar);
        if !AssertionResult::to_bool(&raw const gtest_ar) {
            {
                rt::temp!(t_13, Message);
                rt::temp!(t_15, AssertHelper);
                Message::ctor(t_13.p());
                let a_14 = t_13.live() as *const Message;
                AssertHelper::ctor(
                    t_15.p(),
                    TestPartResult::kNonFatalFailure,
                    c"../../test/unittests/heap/cppgc/member-unittest.cc".as_ptr(),
                    158,
                    AssertionResult::failure_message(&raw const gtest_ar),
                );
                AssertHelper::op_assign(t_15.live(), a_14);
            }
        }
    }
    {
        let mut gtest_ar = rt::room!(AssertionResult);
        EqHelper::Compare_const_GCed(
            &raw mut gtest_ar,
            c"nullptr".as_ptr(),
            c"empty.Release()".as_ptr(),
            std::ptr::null_mut::<rt::c_void>(),
            BasicMember_const_GCed_e2ca::Release(&raw mut empty),
        );
        let _gtest_ar_6 = rt::guard(&raw mut gtest_ar);
        if !AssertionResult::to_bool(&raw const gtest_ar) {
            {
                rt::temp!(t_16, Message);
                rt::temp!(t_18, AssertHelper);
                Message::ctor(t_16.p());
                let a_17 = t_16.live() as *const Message;
                AssertHelper::ctor(
                    t_18.p(),
                    TestPartResult::kNonFatalFailure,
                    c"../../test/unittests/heap/cppgc/member-unittest.cc".as_ptr(),
                    159,
                    AssertionResult::failure_message(&raw const gtest_ar),
                );
                AssertHelper::op_assign(t_18.live(), a_17);
            }
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MemberTest_Empty_Test {
    pub base: MemberTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MemberTest_Empty_Test_vtable {
    pub destroy: unsafe fn(*mut MemberTest_Empty_Test),
    pub delete: unsafe fn(*mut MemberTest_Empty_Test),
    pub SetUp: unsafe fn(*mut MemberTest_Empty_Test),
    pub TearDown: unsafe fn(*mut MemberTest_Empty_Test),
    pub TestBody: unsafe fn(*mut MemberTest_Empty_Test),
    pub Setup: unsafe fn(*mut MemberTest_Empty_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static MemberTest_Empty_Test_VTABLE: rt::Const<(rt::VTable<MemberTest_Empty_Test_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: MemberTest_Empty_Test_vtable {
            destroy: MemberTest_Empty_Test::dtor,
            delete: |p0| unsafe {
                MemberTest_Empty_Test::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
            TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
            TestBody: MemberTest_Empty_Test::TestBody,
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        },
    },));

impl MemberTest_Empty_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        MemberTest::ctor(this as *mut MemberTest);
        *(this as *mut *const rt::Table) = &raw const MemberTest_Empty_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        EmptyTest_Member();
        EmptyTest_WeakMember();
        EmptyTest_UntracedMember();
    }
}

pub static MemberTest_Empty_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_MemberTest_Empty_Test_test_info_() {
    *MemberTest_Empty_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_67b9);
        string::ctor_0(t_1.p(), c"MemberTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"Empty".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/heap/cppgc/member-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    163,
                );
                t_2.live()
            },
            GetTypeId_MemberTest(),
            SuiteApiResolver_MemberTest::GetSetUpCaseOrSuite(
                c"../../test/unittests/heap/cppgc/member-unittest.cc".as_ptr(),
                163,
            ),
            SuiteApiResolver_MemberTest::GetTearDownCaseOrSuite(
                c"../../test/unittests/heap/cppgc/member-unittest.cc".as_ptr(),
                163,
            ),
            unique_ptr_67b9::release({
                *t_4.p() = make_unique_1d04();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl MemberTest_Empty_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { MemberTest::dtor(this as *mut MemberTest); }
}

pub unsafe fn AtomicCtorTest_Member(heap: *mut Heap) {
    {
        let gced = cppgc_MakeGarbageCollected_GCed_AllocationHandle_ref_336_49947(Heap::GetAllocationHandle(heap));
        let mut member = rt::room!(BasicMember_GCed_990e);
        BasicMember_GCed_990e::ctor_AtomicInitializerTag(
            &raw mut member,
            gced,
            rt::zeroed!(MemberBase_CompressedPointer_AtomicInitializerTag),
        );
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::internal_Compare_GCed_ptr_GCed_ptr_i8_ptr_i8_ptr_GCed_ptr_ref_GCed_ptr_ref_1415_c7d76(
                &raw mut gtest_ar,
                c"gced".as_ptr(),
                c"member.Get()".as_ptr(),
                &raw const gced,
                &BasicMember_GCed_990e::Get(&raw const member),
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
                        c"../../test/unittests/heap/cppgc/member-unittest.cc".as_ptr(),
                        175,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
            }
        }
    }
    {
        let gced = cppgc_MakeGarbageCollected_GCed_AllocationHandle_ref_336_49947(Heap::GetAllocationHandle(heap));
        let mut member = rt::room!(BasicMember_GCed_990e);
        BasicMember_GCed_990e::ctor_GCed_ref(
            &raw mut member,
            gced,
            rt::zeroed!(MemberBase_CompressedPointer_AtomicInitializerTag),
        );
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::internal_Compare_GCed_ptr_GCed_ptr_i8_ptr_i8_ptr_GCed_ptr_ref_GCed_ptr_ref_1415_c7d76(
                &raw mut gtest_ar,
                c"gced".as_ptr(),
                c"member.Get()".as_ptr(),
                &raw const gced,
                &BasicMember_GCed_990e::Get(&raw const member),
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
                        c"../../test/unittests/heap/cppgc/member-unittest.cc".as_ptr(),
                        181,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_6.live(), a_5);
                }
            }
        }
    }
    {
        let mut member = rt::room!(BasicMember_GCed_990e);
        BasicMember_GCed_990e::ctor_mutrtcvoid(
            &raw mut member,
            std::ptr::null_mut::<rt::c_void>(),
            rt::zeroed!(MemberBase_CompressedPointer_AtomicInitializerTag),
        );
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::testing_new_GCed_ptr_0_GCed_ptr_ref_168_11298(
                    BasicMember_GCed_990e::Get(&raw const member),
                ),
                expected_result: false,
            };
            let _gtest_are_ = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_7, Message);
                    rt::temp!(t_10, string);
                    rt::temp!(t_9, AssertHelper);
                    Message::ctor(t_7.p());
                    let a_8 = t_7.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_9.p(),
                        TestPartResult::kNonFatalFailure,
                        string_view {
                            __data_: c"../../test/unittests/heap/cppgc/member-unittest.cc".as_ptr(),
                            __size_: 50,
                        },
                        186,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_10.p(),
                                &raw const gtest_are_.assertion_result,
                                c"member.Get()".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_10.live()
                        }),
                    );
                    AssertHelper::op_assign(t_9.live(), a_8);
                }
            }
        }
    }
    {
        let s = rt::room!(SentinelPointer);
        let mut member = rt::room!(BasicMember_GCed_990e);
        BasicMember_GCed_990e::ctor_SentinelPointer(
            &raw mut member,
            s,
            rt::zeroed!(MemberBase_CompressedPointer_AtomicInitializerTag),
        );
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::internal_Compare_SentinelPointer_GCed_ptr_i8_ptr_i8_ptr_SentinelPointer_ref_GCed_ptr_ref__7a700(
                &raw mut gtest_ar,
                c"s".as_ptr(),
                c"member.Get()".as_ptr(),
                &raw const s,
                &BasicMember_GCed_990e::Get(&raw const member),
            );
            let _gtest_ar_3 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_11, Message);
                    rt::temp!(t_13, AssertHelper);
                    Message::ctor(t_11.p());
                    let a_12 = t_11.live() as *const Message;
                    AssertHelper::ctor(
                        t_13.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/heap/cppgc/member-unittest.cc".as_ptr(),
                        192,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_13.live(), a_12);
                }
            }
        }
    }
}

pub unsafe fn AtomicCtorTest_UntracedMember(heap: *mut Heap) {
    {
        let gced = cppgc_MakeGarbageCollected_GCed_AllocationHandle_ref_336_49947(Heap::GetAllocationHandle(heap));
        let mut member = rt::room!(BasicMember_GCed_50b4);
        BasicMember_GCed_50b4::ctor_AtomicInitializerTag(
            &raw mut member,
            gced,
            rt::zeroed!(MemberBase_CompressedPointer_AtomicInitializerTag),
        );
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::internal_Compare_GCed_ptr_GCed_ptr_i8_ptr_i8_ptr_GCed_ptr_ref_GCed_ptr_ref_1415_c7d76(
                &raw mut gtest_ar,
                c"gced".as_ptr(),
                c"member.Get()".as_ptr(),
                &raw const gced,
                &BasicMember_GCed_50b4::Get(&raw const member),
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
                        c"../../test/unittests/heap/cppgc/member-unittest.cc".as_ptr(),
                        175,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
            }
        }
    }
    {
        let gced = cppgc_MakeGarbageCollected_GCed_AllocationHandle_ref_336_49947(Heap::GetAllocationHandle(heap));
        let mut member = rt::room!(BasicMember_GCed_50b4);
        BasicMember_GCed_50b4::ctor_GCed_ref(
            &raw mut member,
            gced,
            rt::zeroed!(MemberBase_CompressedPointer_AtomicInitializerTag),
        );
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::internal_Compare_GCed_ptr_GCed_ptr_i8_ptr_i8_ptr_GCed_ptr_ref_GCed_ptr_ref_1415_c7d76(
                &raw mut gtest_ar,
                c"gced".as_ptr(),
                c"member.Get()".as_ptr(),
                &raw const gced,
                &BasicMember_GCed_50b4::Get(&raw const member),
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
                        c"../../test/unittests/heap/cppgc/member-unittest.cc".as_ptr(),
                        181,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_6.live(), a_5);
                }
            }
        }
    }
    {
        let mut member = rt::room!(BasicMember_GCed_50b4);
        BasicMember_GCed_50b4::ctor_mutrtcvoid(
            &raw mut member,
            std::ptr::null_mut::<rt::c_void>(),
            rt::zeroed!(MemberBase_CompressedPointer_AtomicInitializerTag),
        );
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::testing_new_GCed_ptr_0_GCed_ptr_ref_168_11298(
                    BasicMember_GCed_50b4::Get(&raw const member),
                ),
                expected_result: false,
            };
            let _gtest_are_ = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_7, Message);
                    rt::temp!(t_10, string);
                    rt::temp!(t_9, AssertHelper);
                    Message::ctor(t_7.p());
                    let a_8 = t_7.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_9.p(),
                        TestPartResult::kNonFatalFailure,
                        string_view {
                            __data_: c"../../test/unittests/heap/cppgc/member-unittest.cc".as_ptr(),
                            __size_: 50,
                        },
                        186,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_10.p(),
                                &raw const gtest_are_.assertion_result,
                                c"member.Get()".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_10.live()
                        }),
                    );
                    AssertHelper::op_assign(t_9.live(), a_8);
                }
            }
        }
    }
    {
        let s = rt::room!(SentinelPointer);
        let mut member = rt::room!(BasicMember_GCed_50b4);
        BasicMember_GCed_50b4::ctor_SentinelPointer(
            &raw mut member,
            s,
            rt::zeroed!(MemberBase_CompressedPointer_AtomicInitializerTag),
        );
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::internal_Compare_SentinelPointer_GCed_ptr_i8_ptr_i8_ptr_SentinelPointer_ref_GCed_ptr_ref__7a700(
                &raw mut gtest_ar,
                c"s".as_ptr(),
                c"member.Get()".as_ptr(),
                &raw const s,
                &BasicMember_GCed_50b4::Get(&raw const member),
            );
            let _gtest_ar_3 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_11, Message);
                    rt::temp!(t_13, AssertHelper);
                    Message::ctor(t_11.p());
                    let a_12 = t_11.live() as *const Message;
                    AssertHelper::ctor(
                        t_13.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/heap/cppgc/member-unittest.cc".as_ptr(),
                        192,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_13.live(), a_12);
                }
            }
        }
    }
}

pub unsafe fn AtomicCtorTest_WeakMember(heap: *mut Heap) {
    {
        let gced = cppgc_MakeGarbageCollected_GCed_AllocationHandle_ref_336_49947(Heap::GetAllocationHandle(heap));
        let mut member = rt::room!(BasicMember_GCed_4afd);
        BasicMember_GCed_4afd::ctor_AtomicInitializerTag(
            &raw mut member,
            gced,
            rt::zeroed!(MemberBase_CompressedPointer_AtomicInitializerTag),
        );
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::internal_Compare_GCed_ptr_GCed_ptr_i8_ptr_i8_ptr_GCed_ptr_ref_GCed_ptr_ref_1415_c7d76(
                &raw mut gtest_ar,
                c"gced".as_ptr(),
                c"member.Get()".as_ptr(),
                &raw const gced,
                &BasicMember_GCed_4afd::Get(&raw const member),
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
                        c"../../test/unittests/heap/cppgc/member-unittest.cc".as_ptr(),
                        175,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
            }
        }
    }
    {
        let gced = cppgc_MakeGarbageCollected_GCed_AllocationHandle_ref_336_49947(Heap::GetAllocationHandle(heap));
        let mut member = rt::room!(BasicMember_GCed_4afd);
        BasicMember_GCed_4afd::ctor_GCed_ref(
            &raw mut member,
            gced,
            rt::zeroed!(MemberBase_CompressedPointer_AtomicInitializerTag),
        );
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::internal_Compare_GCed_ptr_GCed_ptr_i8_ptr_i8_ptr_GCed_ptr_ref_GCed_ptr_ref_1415_c7d76(
                &raw mut gtest_ar,
                c"gced".as_ptr(),
                c"member.Get()".as_ptr(),
                &raw const gced,
                &BasicMember_GCed_4afd::Get(&raw const member),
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
                        c"../../test/unittests/heap/cppgc/member-unittest.cc".as_ptr(),
                        181,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_6.live(), a_5);
                }
            }
        }
    }
    {
        let mut member = rt::room!(BasicMember_GCed_4afd);
        BasicMember_GCed_4afd::ctor_mutrtcvoid(
            &raw mut member,
            std::ptr::null_mut::<rt::c_void>(),
            rt::zeroed!(MemberBase_CompressedPointer_AtomicInitializerTag),
        );
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::testing_new_GCed_ptr_0_GCed_ptr_ref_168_11298(
                    BasicMember_GCed_4afd::Get(&raw const member),
                ),
                expected_result: false,
            };
            let _gtest_are_ = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_7, Message);
                    rt::temp!(t_10, string);
                    rt::temp!(t_9, AssertHelper);
                    Message::ctor(t_7.p());
                    let a_8 = t_7.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_9.p(),
                        TestPartResult::kNonFatalFailure,
                        string_view {
                            __data_: c"../../test/unittests/heap/cppgc/member-unittest.cc".as_ptr(),
                            __size_: 50,
                        },
                        186,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_10.p(),
                                &raw const gtest_are_.assertion_result,
                                c"member.Get()".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_10.live()
                        }),
                    );
                    AssertHelper::op_assign(t_9.live(), a_8);
                }
            }
        }
    }
    {
        let s = rt::room!(SentinelPointer);
        let mut member = rt::room!(BasicMember_GCed_4afd);
        BasicMember_GCed_4afd::ctor_SentinelPointer(
            &raw mut member,
            s,
            rt::zeroed!(MemberBase_CompressedPointer_AtomicInitializerTag),
        );
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::internal_Compare_SentinelPointer_GCed_ptr_i8_ptr_i8_ptr_SentinelPointer_ref_GCed_ptr_ref__7a700(
                &raw mut gtest_ar,
                c"s".as_ptr(),
                c"member.Get()".as_ptr(),
                &raw const s,
                &BasicMember_GCed_4afd::Get(&raw const member),
            );
            let _gtest_ar_3 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_11, Message);
                    rt::temp!(t_13, AssertHelper);
                    Message::ctor(t_11.p());
                    let a_12 = t_11.live() as *const Message;
                    AssertHelper::ctor(
                        t_13.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/heap/cppgc/member-unittest.cc".as_ptr(),
                        192,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_13.live(), a_12);
                }
            }
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MemberTest_AtomicCtor_Test {
    pub base: MemberTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MemberTest_AtomicCtor_Test_vtable {
    pub destroy: unsafe fn(*mut MemberTest_AtomicCtor_Test),
    pub delete: unsafe fn(*mut MemberTest_AtomicCtor_Test),
    pub SetUp: unsafe fn(*mut MemberTest_AtomicCtor_Test),
    pub TearDown: unsafe fn(*mut MemberTest_AtomicCtor_Test),
    pub TestBody: unsafe fn(*mut MemberTest_AtomicCtor_Test),
    pub Setup: unsafe fn(*mut MemberTest_AtomicCtor_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static MemberTest_AtomicCtor_Test_VTABLE: rt::Const<(rt::VTable<MemberTest_AtomicCtor_Test_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: MemberTest_AtomicCtor_Test_vtable {
            destroy: MemberTest_AtomicCtor_Test::dtor,
            delete: |p0| unsafe {
                MemberTest_AtomicCtor_Test::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
            TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
            TestBody: MemberTest_AtomicCtor_Test::TestBody,
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        },
    },));

impl MemberTest_AtomicCtor_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        MemberTest::ctor(this as *mut MemberTest);
        *(this as *mut *const rt::Table) = &raw const MemberTest_AtomicCtor_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let heap = TestWithHeap::GetHeap(&raw const (*this).base.base.base);
        AtomicCtorTest_Member(heap);
        AtomicCtorTest_WeakMember(heap);
        AtomicCtorTest_UntracedMember(heap);
    }
}

pub static MemberTest_AtomicCtor_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_MemberTest_AtomicCtor_Test_test_info_() {
    *MemberTest_AtomicCtor_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, __Cr_unique_ptr_c39b_9c39b);
        string::ctor_0(t_1.p(), c"MemberTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"AtomicCtor".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/heap/cppgc/member-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    196,
                );
                t_2.live()
            },
            GetTypeId_MemberTest(),
            SuiteApiResolver_MemberTest::GetSetUpCaseOrSuite(
                c"../../test/unittests/heap/cppgc/member-unittest.cc".as_ptr(),
                196,
            ),
            SuiteApiResolver_MemberTest::GetTearDownCaseOrSuite(
                c"../../test/unittests/heap/cppgc/member-unittest.cc".as_ptr(),
                196,
            ),
            __Cr_unique_ptr_c39b_9c39b::release({
                *t_4.p() = make_unique_1a27();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl MemberTest_AtomicCtor_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { MemberTest::dtor(this as *mut MemberTest); }
}

pub unsafe fn ClearTest_Member(heap: *mut Heap) {
    let mut member = rt::room!(BasicMember_GCed_990e);
    BasicMember_GCed_990e::ctor(
        &raw mut member,
        cppgc_MakeGarbageCollected_GCed_AllocationHandle_ref_336_49947(Heap::GetAllocationHandle(heap)),
    );
    {
        let mut gtest_ar = rt::room!(AssertionResult);
        internal_CmpHelperNE_mutrtcvoid_GCed_ptr_i8_ptr_i8_ptr_mutrtcvoid_ref_GCed_ptr_ref_1477_16a53(
            &raw mut gtest_ar,
            c"nullptr".as_ptr(),
            c"member.Get()".as_ptr(),
            &std::ptr::null_mut::<rt::c_void>(),
            &BasicMember_GCed_990e::Get(&raw const member),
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
                    c"../../test/unittests/heap/cppgc/member-unittest.cc".as_ptr(),
                    207,
                    AssertionResult::failure_message(&raw const gtest_ar),
                );
                AssertHelper::op_assign(t_3.live(), a_2);
            }
        }
    }
    BasicMember_GCed_990e::Clear(&raw mut member);
    {
        let mut gtest_ar = rt::room!(AssertionResult);
        EqHelper::internal_Compare_GCed_i8_ptr_i8_ptr_mutrtcvoid_GCed_ptr_1434_a2f08(
            &raw mut gtest_ar,
            c"nullptr".as_ptr(),
            c"member.Get()".as_ptr(),
            std::ptr::null_mut::<rt::c_void>(),
            BasicMember_GCed_990e::Get(&raw const member),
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
                    c"../../test/unittests/heap/cppgc/member-unittest.cc".as_ptr(),
                    209,
                    AssertionResult::failure_message(&raw const gtest_ar),
                );
                AssertHelper::op_assign(t_6.live(), a_5);
            }
        }
    }
}

pub unsafe fn ClearTest_UntracedMember(heap: *mut Heap) {
    let mut member = rt::room!(BasicMember_GCed_50b4);
    BasicMember_GCed_50b4::ctor(
        &raw mut member,
        cppgc_MakeGarbageCollected_GCed_AllocationHandle_ref_336_49947(Heap::GetAllocationHandle(heap)),
    );
    {
        let mut gtest_ar = rt::room!(AssertionResult);
        internal_CmpHelperNE_mutrtcvoid_GCed_ptr_i8_ptr_i8_ptr_mutrtcvoid_ref_GCed_ptr_ref_1477_16a53(
            &raw mut gtest_ar,
            c"nullptr".as_ptr(),
            c"member.Get()".as_ptr(),
            &std::ptr::null_mut::<rt::c_void>(),
            &BasicMember_GCed_50b4::Get(&raw const member),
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
                    c"../../test/unittests/heap/cppgc/member-unittest.cc".as_ptr(),
                    207,
                    AssertionResult::failure_message(&raw const gtest_ar),
                );
                AssertHelper::op_assign(t_3.live(), a_2);
            }
        }
    }
    BasicMember_GCed_50b4::Clear(&raw mut member);
    {
        let mut gtest_ar = rt::room!(AssertionResult);
        EqHelper::internal_Compare_GCed_i8_ptr_i8_ptr_mutrtcvoid_GCed_ptr_1434_a2f08(
            &raw mut gtest_ar,
            c"nullptr".as_ptr(),
            c"member.Get()".as_ptr(),
            std::ptr::null_mut::<rt::c_void>(),
            BasicMember_GCed_50b4::Get(&raw const member),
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
                    c"../../test/unittests/heap/cppgc/member-unittest.cc".as_ptr(),
                    209,
                    AssertionResult::failure_message(&raw const gtest_ar),
                );
                AssertHelper::op_assign(t_6.live(), a_5);
            }
        }
    }
}

pub unsafe fn ClearTest_WeakMember(heap: *mut Heap) {
    let mut member = rt::room!(BasicMember_GCed_4afd);
    BasicMember_GCed_4afd::ctor(
        &raw mut member,
        cppgc_MakeGarbageCollected_GCed_AllocationHandle_ref_336_49947(Heap::GetAllocationHandle(heap)),
    );
    {
        let mut gtest_ar = rt::room!(AssertionResult);
        internal_CmpHelperNE_mutrtcvoid_GCed_ptr_i8_ptr_i8_ptr_mutrtcvoid_ref_GCed_ptr_ref_1477_16a53(
            &raw mut gtest_ar,
            c"nullptr".as_ptr(),
            c"member.Get()".as_ptr(),
            &std::ptr::null_mut::<rt::c_void>(),
            &BasicMember_GCed_4afd::Get(&raw const member),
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
                    c"../../test/unittests/heap/cppgc/member-unittest.cc".as_ptr(),
                    207,
                    AssertionResult::failure_message(&raw const gtest_ar),
                );
                AssertHelper::op_assign(t_3.live(), a_2);
            }
        }
    }
    BasicMember_GCed_4afd::Clear(&raw mut member);
    {
        let mut gtest_ar = rt::room!(AssertionResult);
        EqHelper::internal_Compare_GCed_i8_ptr_i8_ptr_mutrtcvoid_GCed_ptr_1434_a2f08(
            &raw mut gtest_ar,
            c"nullptr".as_ptr(),
            c"member.Get()".as_ptr(),
            std::ptr::null_mut::<rt::c_void>(),
            BasicMember_GCed_4afd::Get(&raw const member),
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
                    c"../../test/unittests/heap/cppgc/member-unittest.cc".as_ptr(),
                    209,
                    AssertionResult::failure_message(&raw const gtest_ar),
                );
                AssertHelper::op_assign(t_6.live(), a_5);
            }
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MemberTest_Clear_Test {
    pub base: MemberTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MemberTest_Clear_Test_vtable {
    pub destroy: unsafe fn(*mut MemberTest_Clear_Test),
    pub delete: unsafe fn(*mut MemberTest_Clear_Test),
    pub SetUp: unsafe fn(*mut MemberTest_Clear_Test),
    pub TearDown: unsafe fn(*mut MemberTest_Clear_Test),
    pub TestBody: unsafe fn(*mut MemberTest_Clear_Test),
    pub Setup: unsafe fn(*mut MemberTest_Clear_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static MemberTest_Clear_Test_VTABLE: rt::Const<(rt::VTable<MemberTest_Clear_Test_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: MemberTest_Clear_Test_vtable {
            destroy: MemberTest_Clear_Test::dtor,
            delete: |p0| unsafe {
                MemberTest_Clear_Test::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
            TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
            TestBody: MemberTest_Clear_Test::TestBody,
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        },
    },));

impl MemberTest_Clear_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        MemberTest::ctor(this as *mut MemberTest);
        *(this as *mut *const rt::Table) = &raw const MemberTest_Clear_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let heap = TestWithHeap::GetHeap(&raw const (*this).base.base.base);
        ClearTest_Member(heap);
        ClearTest_WeakMember(heap);
        ClearTest_UntracedMember(heap);
    }
}

pub static MemberTest_Clear_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_MemberTest_Clear_Test_test_info_() {
    *MemberTest_Clear_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_002e);
        string::ctor_0(t_1.p(), c"MemberTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"Clear".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/heap/cppgc/member-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    212,
                );
                t_2.live()
            },
            GetTypeId_MemberTest(),
            SuiteApiResolver_MemberTest::GetSetUpCaseOrSuite(
                c"../../test/unittests/heap/cppgc/member-unittest.cc".as_ptr(),
                212,
            ),
            SuiteApiResolver_MemberTest::GetTearDownCaseOrSuite(
                c"../../test/unittests/heap/cppgc/member-unittest.cc".as_ptr(),
                212,
            ),
            unique_ptr_002e::release({
                *t_4.p() = make_unique_c748();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl MemberTest_Clear_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { MemberTest::dtor(this as *mut MemberTest); }
}

pub unsafe fn ReleaseTest_Member(heap: *mut Heap) {
    let gced = cppgc_MakeGarbageCollected_GCed_AllocationHandle_ref_336_49947(Heap::GetAllocationHandle(heap));
    let mut member = rt::room!(BasicMember_GCed_990e);
    BasicMember_GCed_990e::ctor(&raw mut member, gced);
    {
        let mut gtest_ar = rt::room!(AssertionResult);
        internal_CmpHelperNE_mutrtcvoid_GCed_ptr_i8_ptr_i8_ptr_mutrtcvoid_ref_GCed_ptr_ref_1477_16a53(
            &raw mut gtest_ar,
            c"nullptr".as_ptr(),
            c"member.Get()".as_ptr(),
            &std::ptr::null_mut::<rt::c_void>(),
            &BasicMember_GCed_990e::Get(&raw const member),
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
                    c"../../test/unittests/heap/cppgc/member-unittest.cc".as_ptr(),
                    223,
                    AssertionResult::failure_message(&raw const gtest_ar),
                );
                AssertHelper::op_assign(t_3.live(), a_2);
            }
        }
    }
    let raw = BasicMember_GCed_990e::Release(&raw mut member);
    {
        let mut gtest_ar = rt::room!(AssertionResult);
        EqHelper::internal_Compare_GCed_ptr_GCed_ptr_i8_ptr_i8_ptr_GCed_ptr_ref_GCed_ptr_ref_1415_c7d76(
            &raw mut gtest_ar,
            c"gced".as_ptr(),
            c"raw".as_ptr(),
            &raw const gced,
            &raw const raw,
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
                    c"../../test/unittests/heap/cppgc/member-unittest.cc".as_ptr(),
                    225,
                    AssertionResult::failure_message(&raw const gtest_ar),
                );
                AssertHelper::op_assign(t_6.live(), a_5);
            }
        }
    }
    {
        let mut gtest_ar = rt::room!(AssertionResult);
        EqHelper::internal_Compare_GCed_i8_ptr_i8_ptr_mutrtcvoid_GCed_ptr_1434_a2f08(
            &raw mut gtest_ar,
            c"nullptr".as_ptr(),
            c"member.Get()".as_ptr(),
            std::ptr::null_mut::<rt::c_void>(),
            BasicMember_GCed_990e::Get(&raw const member),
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
                    c"../../test/unittests/heap/cppgc/member-unittest.cc".as_ptr(),
                    226,
                    AssertionResult::failure_message(&raw const gtest_ar),
                );
                AssertHelper::op_assign(t_9.live(), a_8);
            }
        }
    }
}

pub unsafe fn ReleaseTest_UntracedMember(heap: *mut Heap) {
    let gced = cppgc_MakeGarbageCollected_GCed_AllocationHandle_ref_336_49947(Heap::GetAllocationHandle(heap));
    let mut member = rt::room!(BasicMember_GCed_50b4);
    BasicMember_GCed_50b4::ctor(&raw mut member, gced);
    {
        let mut gtest_ar = rt::room!(AssertionResult);
        internal_CmpHelperNE_mutrtcvoid_GCed_ptr_i8_ptr_i8_ptr_mutrtcvoid_ref_GCed_ptr_ref_1477_16a53(
            &raw mut gtest_ar,
            c"nullptr".as_ptr(),
            c"member.Get()".as_ptr(),
            &std::ptr::null_mut::<rt::c_void>(),
            &BasicMember_GCed_50b4::Get(&raw const member),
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
                    c"../../test/unittests/heap/cppgc/member-unittest.cc".as_ptr(),
                    223,
                    AssertionResult::failure_message(&raw const gtest_ar),
                );
                AssertHelper::op_assign(t_3.live(), a_2);
            }
        }
    }
    let raw = BasicMember_GCed_50b4::Release(&raw mut member);
    {
        let mut gtest_ar = rt::room!(AssertionResult);
        EqHelper::internal_Compare_GCed_ptr_GCed_ptr_i8_ptr_i8_ptr_GCed_ptr_ref_GCed_ptr_ref_1415_c7d76(
            &raw mut gtest_ar,
            c"gced".as_ptr(),
            c"raw".as_ptr(),
            &raw const gced,
            &raw const raw,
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
                    c"../../test/unittests/heap/cppgc/member-unittest.cc".as_ptr(),
                    225,
                    AssertionResult::failure_message(&raw const gtest_ar),
                );
                AssertHelper::op_assign(t_6.live(), a_5);
            }
        }
    }
    {
        let mut gtest_ar = rt::room!(AssertionResult);
        EqHelper::internal_Compare_GCed_i8_ptr_i8_ptr_mutrtcvoid_GCed_ptr_1434_a2f08(
            &raw mut gtest_ar,
            c"nullptr".as_ptr(),
            c"member.Get()".as_ptr(),
            std::ptr::null_mut::<rt::c_void>(),
            BasicMember_GCed_50b4::Get(&raw const member),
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
                    c"../../test/unittests/heap/cppgc/member-unittest.cc".as_ptr(),
                    226,
                    AssertionResult::failure_message(&raw const gtest_ar),
                );
                AssertHelper::op_assign(t_9.live(), a_8);
            }
        }
    }
}

pub unsafe fn ReleaseTest_WeakMember(heap: *mut Heap) {
    let gced = cppgc_MakeGarbageCollected_GCed_AllocationHandle_ref_336_49947(Heap::GetAllocationHandle(heap));
    let mut member = rt::room!(BasicMember_GCed_4afd);
    BasicMember_GCed_4afd::ctor(&raw mut member, gced);
    {
        let mut gtest_ar = rt::room!(AssertionResult);
        internal_CmpHelperNE_mutrtcvoid_GCed_ptr_i8_ptr_i8_ptr_mutrtcvoid_ref_GCed_ptr_ref_1477_16a53(
            &raw mut gtest_ar,
            c"nullptr".as_ptr(),
            c"member.Get()".as_ptr(),
            &std::ptr::null_mut::<rt::c_void>(),
            &BasicMember_GCed_4afd::Get(&raw const member),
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
                    c"../../test/unittests/heap/cppgc/member-unittest.cc".as_ptr(),
                    223,
                    AssertionResult::failure_message(&raw const gtest_ar),
                );
                AssertHelper::op_assign(t_3.live(), a_2);
            }
        }
    }
    let raw = BasicMember_GCed_4afd::Release(&raw mut member);
    {
        let mut gtest_ar = rt::room!(AssertionResult);
        EqHelper::internal_Compare_GCed_ptr_GCed_ptr_i8_ptr_i8_ptr_GCed_ptr_ref_GCed_ptr_ref_1415_c7d76(
            &raw mut gtest_ar,
            c"gced".as_ptr(),
            c"raw".as_ptr(),
            &raw const gced,
            &raw const raw,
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
                    c"../../test/unittests/heap/cppgc/member-unittest.cc".as_ptr(),
                    225,
                    AssertionResult::failure_message(&raw const gtest_ar),
                );
                AssertHelper::op_assign(t_6.live(), a_5);
            }
        }
    }
    {
        let mut gtest_ar = rt::room!(AssertionResult);
        EqHelper::internal_Compare_GCed_i8_ptr_i8_ptr_mutrtcvoid_GCed_ptr_1434_a2f08(
            &raw mut gtest_ar,
            c"nullptr".as_ptr(),
            c"member.Get()".as_ptr(),
            std::ptr::null_mut::<rt::c_void>(),
            BasicMember_GCed_4afd::Get(&raw const member),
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
                    c"../../test/unittests/heap/cppgc/member-unittest.cc".as_ptr(),
                    226,
                    AssertionResult::failure_message(&raw const gtest_ar),
                );
                AssertHelper::op_assign(t_9.live(), a_8);
            }
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MemberTest_Release_Test {
    pub base: MemberTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MemberTest_Release_Test_vtable {
    pub destroy: unsafe fn(*mut MemberTest_Release_Test),
    pub delete: unsafe fn(*mut MemberTest_Release_Test),
    pub SetUp: unsafe fn(*mut MemberTest_Release_Test),
    pub TearDown: unsafe fn(*mut MemberTest_Release_Test),
    pub TestBody: unsafe fn(*mut MemberTest_Release_Test),
    pub Setup: unsafe fn(*mut MemberTest_Release_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static MemberTest_Release_Test_VTABLE: rt::Const<(rt::VTable<MemberTest_Release_Test_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: MemberTest_Release_Test_vtable {
            destroy: MemberTest_Release_Test::dtor,
            delete: |p0| unsafe {
                MemberTest_Release_Test::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
            TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
            TestBody: MemberTest_Release_Test::TestBody,
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        },
    },));

impl MemberTest_Release_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        MemberTest::ctor(this as *mut MemberTest);
        *(this as *mut *const rt::Table) = &raw const MemberTest_Release_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let heap = TestWithHeap::GetHeap(&raw const (*this).base.base.base);
        ReleaseTest_Member(heap);
        ReleaseTest_WeakMember(heap);
        ReleaseTest_UntracedMember(heap);
    }
}

pub static MemberTest_Release_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_MemberTest_Release_Test_test_info_() {
    *MemberTest_Release_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_c956);
        string::ctor_0(t_1.p(), c"MemberTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"Release".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/heap/cppgc/member-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    229,
                );
                t_2.live()
            },
            GetTypeId_MemberTest(),
            SuiteApiResolver_MemberTest::GetSetUpCaseOrSuite(
                c"../../test/unittests/heap/cppgc/member-unittest.cc".as_ptr(),
                229,
            ),
            SuiteApiResolver_MemberTest::GetTearDownCaseOrSuite(
                c"../../test/unittests/heap/cppgc/member-unittest.cc".as_ptr(),
                229,
            ),
            unique_ptr_c956::release({
                *t_4.p() = make_unique_d415();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl MemberTest_Release_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { MemberTest::dtor(this as *mut MemberTest); }
}

pub unsafe fn SwapTest_Member_Member(heap: *mut Heap) {
    let gced1 = cppgc_MakeGarbageCollected_GCed_AllocationHandle_ref_336_49947(Heap::GetAllocationHandle(heap));
    let gced2 = cppgc_MakeGarbageCollected_GCed_AllocationHandle_ref_336_49947(Heap::GetAllocationHandle(heap));
    let mut member1 = rt::room!(BasicMember_GCed_990e);
    BasicMember_GCed_990e::ctor(&raw mut member1, gced1);
    let mut member2 = rt::room!(BasicMember_GCed_990e);
    BasicMember_GCed_990e::ctor(&raw mut member2, gced2);
    {
        let mut gtest_ar = rt::room!(AssertionResult);
        EqHelper::internal_Compare_GCed_ptr_GCed_ptr_i8_ptr_i8_ptr_GCed_ptr_ref_GCed_ptr_ref_1415_c7d76(
            &raw mut gtest_ar,
            c"gced1".as_ptr(),
            c"member1.Get()".as_ptr(),
            &raw const gced1,
            &BasicMember_GCed_990e::Get(&raw const member1),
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
                    c"../../test/unittests/heap/cppgc/member-unittest.cc".as_ptr(),
                    243,
                    AssertionResult::failure_message(&raw const gtest_ar),
                );
                AssertHelper::op_assign(t_3.live(), a_2);
            }
        }
    }
    {
        let mut gtest_ar = rt::room!(AssertionResult);
        EqHelper::internal_Compare_GCed_ptr_GCed_ptr_i8_ptr_i8_ptr_GCed_ptr_ref_GCed_ptr_ref_1415_c7d76(
            &raw mut gtest_ar,
            c"gced2".as_ptr(),
            c"member2.Get()".as_ptr(),
            &raw const gced2,
            &BasicMember_GCed_990e::Get(&raw const member2),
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
                    c"../../test/unittests/heap/cppgc/member-unittest.cc".as_ptr(),
                    244,
                    AssertionResult::failure_message(&raw const gtest_ar),
                );
                AssertHelper::op_assign(t_6.live(), a_5);
            }
        }
    }
    BasicMember_GCed_990e::Swap_StrongMemberTag_d07b(&raw mut member1, &raw mut member2);
    {
        let mut gtest_ar = rt::room!(AssertionResult);
        EqHelper::internal_Compare_GCed_ptr_GCed_ptr_i8_ptr_i8_ptr_GCed_ptr_ref_GCed_ptr_ref_1415_c7d76(
            &raw mut gtest_ar,
            c"gced2".as_ptr(),
            c"member1.Get()".as_ptr(),
            &raw const gced2,
            &BasicMember_GCed_990e::Get(&raw const member1),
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
                    c"../../test/unittests/heap/cppgc/member-unittest.cc".as_ptr(),
                    246,
                    AssertionResult::failure_message(&raw const gtest_ar),
                );
                AssertHelper::op_assign(t_9.live(), a_8);
            }
        }
    }
    {
        let mut gtest_ar = rt::room!(AssertionResult);
        EqHelper::internal_Compare_GCed_ptr_GCed_ptr_i8_ptr_i8_ptr_GCed_ptr_ref_GCed_ptr_ref_1415_c7d76(
            &raw mut gtest_ar,
            c"gced1".as_ptr(),
            c"member2.Get()".as_ptr(),
            &raw const gced1,
            &BasicMember_GCed_990e::Get(&raw const member2),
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
                    c"../../test/unittests/heap/cppgc/member-unittest.cc".as_ptr(),
                    247,
                    AssertionResult::failure_message(&raw const gtest_ar),
                );
                AssertHelper::op_assign(t_12.live(), a_11);
            }
        }
    }
}

pub unsafe fn SwapTest_Member_UntracedMember(heap: *mut Heap) {
    let gced1 = cppgc_MakeGarbageCollected_GCed_AllocationHandle_ref_336_49947(Heap::GetAllocationHandle(heap));
    let gced2 = cppgc_MakeGarbageCollected_GCed_AllocationHandle_ref_336_49947(Heap::GetAllocationHandle(heap));
    let mut member1 = rt::room!(BasicMember_GCed_990e);
    BasicMember_GCed_990e::ctor(&raw mut member1, gced1);
    let mut member2 = rt::room!(BasicMember_GCed_50b4);
    BasicMember_GCed_50b4::ctor(&raw mut member2, gced2);
    {
        let mut gtest_ar = rt::room!(AssertionResult);
        EqHelper::internal_Compare_GCed_ptr_GCed_ptr_i8_ptr_i8_ptr_GCed_ptr_ref_GCed_ptr_ref_1415_c7d76(
            &raw mut gtest_ar,
            c"gced1".as_ptr(),
            c"member1.Get()".as_ptr(),
            &raw const gced1,
            &BasicMember_GCed_990e::Get(&raw const member1),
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
                    c"../../test/unittests/heap/cppgc/member-unittest.cc".as_ptr(),
                    243,
                    AssertionResult::failure_message(&raw const gtest_ar),
                );
                AssertHelper::op_assign(t_3.live(), a_2);
            }
        }
    }
    {
        let mut gtest_ar = rt::room!(AssertionResult);
        EqHelper::internal_Compare_GCed_ptr_GCed_ptr_i8_ptr_i8_ptr_GCed_ptr_ref_GCed_ptr_ref_1415_c7d76(
            &raw mut gtest_ar,
            c"gced2".as_ptr(),
            c"member2.Get()".as_ptr(),
            &raw const gced2,
            &BasicMember_GCed_50b4::Get(&raw const member2),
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
                    c"../../test/unittests/heap/cppgc/member-unittest.cc".as_ptr(),
                    244,
                    AssertionResult::failure_message(&raw const gtest_ar),
                );
                AssertHelper::op_assign(t_6.live(), a_5);
            }
        }
    }
    BasicMember_GCed_990e::Swap_3f04(&raw mut member1, &raw mut member2);
    {
        let mut gtest_ar = rt::room!(AssertionResult);
        EqHelper::internal_Compare_GCed_ptr_GCed_ptr_i8_ptr_i8_ptr_GCed_ptr_ref_GCed_ptr_ref_1415_c7d76(
            &raw mut gtest_ar,
            c"gced2".as_ptr(),
            c"member1.Get()".as_ptr(),
            &raw const gced2,
            &BasicMember_GCed_990e::Get(&raw const member1),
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
                    c"../../test/unittests/heap/cppgc/member-unittest.cc".as_ptr(),
                    246,
                    AssertionResult::failure_message(&raw const gtest_ar),
                );
                AssertHelper::op_assign(t_9.live(), a_8);
            }
        }
    }
    {
        let mut gtest_ar = rt::room!(AssertionResult);
        EqHelper::internal_Compare_GCed_ptr_GCed_ptr_i8_ptr_i8_ptr_GCed_ptr_ref_GCed_ptr_ref_1415_c7d76(
            &raw mut gtest_ar,
            c"gced1".as_ptr(),
            c"member2.Get()".as_ptr(),
            &raw const gced1,
            &BasicMember_GCed_50b4::Get(&raw const member2),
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
                    c"../../test/unittests/heap/cppgc/member-unittest.cc".as_ptr(),
                    247,
                    AssertionResult::failure_message(&raw const gtest_ar),
                );
                AssertHelper::op_assign(t_12.live(), a_11);
            }
        }
    }
}

pub unsafe fn SwapTest_Member_WeakMember(heap: *mut Heap) {
    let gced1 = cppgc_MakeGarbageCollected_GCed_AllocationHandle_ref_336_49947(Heap::GetAllocationHandle(heap));
    let gced2 = cppgc_MakeGarbageCollected_GCed_AllocationHandle_ref_336_49947(Heap::GetAllocationHandle(heap));
    let mut member1 = rt::room!(BasicMember_GCed_990e);
    BasicMember_GCed_990e::ctor(&raw mut member1, gced1);
    let mut member2 = rt::room!(BasicMember_GCed_4afd);
    BasicMember_GCed_4afd::ctor(&raw mut member2, gced2);
    {
        let mut gtest_ar = rt::room!(AssertionResult);
        EqHelper::internal_Compare_GCed_ptr_GCed_ptr_i8_ptr_i8_ptr_GCed_ptr_ref_GCed_ptr_ref_1415_c7d76(
            &raw mut gtest_ar,
            c"gced1".as_ptr(),
            c"member1.Get()".as_ptr(),
            &raw const gced1,
            &BasicMember_GCed_990e::Get(&raw const member1),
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
                    c"../../test/unittests/heap/cppgc/member-unittest.cc".as_ptr(),
                    243,
                    AssertionResult::failure_message(&raw const gtest_ar),
                );
                AssertHelper::op_assign(t_3.live(), a_2);
            }
        }
    }
    {
        let mut gtest_ar = rt::room!(AssertionResult);
        EqHelper::internal_Compare_GCed_ptr_GCed_ptr_i8_ptr_i8_ptr_GCed_ptr_ref_GCed_ptr_ref_1415_c7d76(
            &raw mut gtest_ar,
            c"gced2".as_ptr(),
            c"member2.Get()".as_ptr(),
            &raw const gced2,
            &BasicMember_GCed_4afd::Get(&raw const member2),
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
                    c"../../test/unittests/heap/cppgc/member-unittest.cc".as_ptr(),
                    244,
                    AssertionResult::failure_message(&raw const gtest_ar),
                );
                AssertHelper::op_assign(t_6.live(), a_5);
            }
        }
    }
    BasicMember_GCed_990e::Swap_WeakMemberTag_91cc(&raw mut member1, &raw mut member2);
    {
        let mut gtest_ar = rt::room!(AssertionResult);
        EqHelper::internal_Compare_GCed_ptr_GCed_ptr_i8_ptr_i8_ptr_GCed_ptr_ref_GCed_ptr_ref_1415_c7d76(
            &raw mut gtest_ar,
            c"gced2".as_ptr(),
            c"member1.Get()".as_ptr(),
            &raw const gced2,
            &BasicMember_GCed_990e::Get(&raw const member1),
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
                    c"../../test/unittests/heap/cppgc/member-unittest.cc".as_ptr(),
                    246,
                    AssertionResult::failure_message(&raw const gtest_ar),
                );
                AssertHelper::op_assign(t_9.live(), a_8);
            }
        }
    }
    {
        let mut gtest_ar = rt::room!(AssertionResult);
        EqHelper::internal_Compare_GCed_ptr_GCed_ptr_i8_ptr_i8_ptr_GCed_ptr_ref_GCed_ptr_ref_1415_c7d76(
            &raw mut gtest_ar,
            c"gced1".as_ptr(),
            c"member2.Get()".as_ptr(),
            &raw const gced1,
            &BasicMember_GCed_4afd::Get(&raw const member2),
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
                    c"../../test/unittests/heap/cppgc/member-unittest.cc".as_ptr(),
                    247,
                    AssertionResult::failure_message(&raw const gtest_ar),
                );
                AssertHelper::op_assign(t_12.live(), a_11);
            }
        }
    }
}

pub unsafe fn SwapTest_UntracedMember_Member(heap: *mut Heap) {
    let gced1 = cppgc_MakeGarbageCollected_GCed_AllocationHandle_ref_336_49947(Heap::GetAllocationHandle(heap));
    let gced2 = cppgc_MakeGarbageCollected_GCed_AllocationHandle_ref_336_49947(Heap::GetAllocationHandle(heap));
    let mut member1 = rt::room!(BasicMember_GCed_50b4);
    BasicMember_GCed_50b4::ctor(&raw mut member1, gced1);
    let mut member2 = rt::room!(BasicMember_GCed_990e);
    BasicMember_GCed_990e::ctor(&raw mut member2, gced2);
    {
        let mut gtest_ar = rt::room!(AssertionResult);
        EqHelper::internal_Compare_GCed_ptr_GCed_ptr_i8_ptr_i8_ptr_GCed_ptr_ref_GCed_ptr_ref_1415_c7d76(
            &raw mut gtest_ar,
            c"gced1".as_ptr(),
            c"member1.Get()".as_ptr(),
            &raw const gced1,
            &BasicMember_GCed_50b4::Get(&raw const member1),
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
                    c"../../test/unittests/heap/cppgc/member-unittest.cc".as_ptr(),
                    243,
                    AssertionResult::failure_message(&raw const gtest_ar),
                );
                AssertHelper::op_assign(t_3.live(), a_2);
            }
        }
    }
    {
        let mut gtest_ar = rt::room!(AssertionResult);
        EqHelper::internal_Compare_GCed_ptr_GCed_ptr_i8_ptr_i8_ptr_GCed_ptr_ref_GCed_ptr_ref_1415_c7d76(
            &raw mut gtest_ar,
            c"gced2".as_ptr(),
            c"member2.Get()".as_ptr(),
            &raw const gced2,
            &BasicMember_GCed_990e::Get(&raw const member2),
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
                    c"../../test/unittests/heap/cppgc/member-unittest.cc".as_ptr(),
                    244,
                    AssertionResult::failure_message(&raw const gtest_ar),
                );
                AssertHelper::op_assign(t_6.live(), a_5);
            }
        }
    }
    BasicMember_GCed_50b4::Swap_StrongMemberTag_89c7(&raw mut member1, &raw mut member2);
    {
        let mut gtest_ar = rt::room!(AssertionResult);
        EqHelper::internal_Compare_GCed_ptr_GCed_ptr_i8_ptr_i8_ptr_GCed_ptr_ref_GCed_ptr_ref_1415_c7d76(
            &raw mut gtest_ar,
            c"gced2".as_ptr(),
            c"member1.Get()".as_ptr(),
            &raw const gced2,
            &BasicMember_GCed_50b4::Get(&raw const member1),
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
                    c"../../test/unittests/heap/cppgc/member-unittest.cc".as_ptr(),
                    246,
                    AssertionResult::failure_message(&raw const gtest_ar),
                );
                AssertHelper::op_assign(t_9.live(), a_8);
            }
        }
    }
    {
        let mut gtest_ar = rt::room!(AssertionResult);
        EqHelper::internal_Compare_GCed_ptr_GCed_ptr_i8_ptr_i8_ptr_GCed_ptr_ref_GCed_ptr_ref_1415_c7d76(
            &raw mut gtest_ar,
            c"gced1".as_ptr(),
            c"member2.Get()".as_ptr(),
            &raw const gced1,
            &BasicMember_GCed_990e::Get(&raw const member2),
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
                    c"../../test/unittests/heap/cppgc/member-unittest.cc".as_ptr(),
                    247,
                    AssertionResult::failure_message(&raw const gtest_ar),
                );
                AssertHelper::op_assign(t_12.live(), a_11);
            }
        }
    }
}

pub unsafe fn SwapTest_UntracedMember_UntracedMember(heap: *mut Heap) {
    let gced1 = cppgc_MakeGarbageCollected_GCed_AllocationHandle_ref_336_49947(Heap::GetAllocationHandle(heap));
    let gced2 = cppgc_MakeGarbageCollected_GCed_AllocationHandle_ref_336_49947(Heap::GetAllocationHandle(heap));
    let mut member1 = rt::room!(BasicMember_GCed_50b4);
    BasicMember_GCed_50b4::ctor(&raw mut member1, gced1);
    let mut member2 = rt::room!(BasicMember_GCed_50b4);
    BasicMember_GCed_50b4::ctor(&raw mut member2, gced2);
    {
        let mut gtest_ar = rt::room!(AssertionResult);
        EqHelper::internal_Compare_GCed_ptr_GCed_ptr_i8_ptr_i8_ptr_GCed_ptr_ref_GCed_ptr_ref_1415_c7d76(
            &raw mut gtest_ar,
            c"gced1".as_ptr(),
            c"member1.Get()".as_ptr(),
            &raw const gced1,
            &BasicMember_GCed_50b4::Get(&raw const member1),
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
                    c"../../test/unittests/heap/cppgc/member-unittest.cc".as_ptr(),
                    243,
                    AssertionResult::failure_message(&raw const gtest_ar),
                );
                AssertHelper::op_assign(t_3.live(), a_2);
            }
        }
    }
    {
        let mut gtest_ar = rt::room!(AssertionResult);
        EqHelper::internal_Compare_GCed_ptr_GCed_ptr_i8_ptr_i8_ptr_GCed_ptr_ref_GCed_ptr_ref_1415_c7d76(
            &raw mut gtest_ar,
            c"gced2".as_ptr(),
            c"member2.Get()".as_ptr(),
            &raw const gced2,
            &BasicMember_GCed_50b4::Get(&raw const member2),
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
                    c"../../test/unittests/heap/cppgc/member-unittest.cc".as_ptr(),
                    244,
                    AssertionResult::failure_message(&raw const gtest_ar),
                );
                AssertHelper::op_assign(t_6.live(), a_5);
            }
        }
    }
    BasicMember_GCed_50b4::Swap_bb04(&raw mut member1, &raw mut member2);
    {
        let mut gtest_ar = rt::room!(AssertionResult);
        EqHelper::internal_Compare_GCed_ptr_GCed_ptr_i8_ptr_i8_ptr_GCed_ptr_ref_GCed_ptr_ref_1415_c7d76(
            &raw mut gtest_ar,
            c"gced2".as_ptr(),
            c"member1.Get()".as_ptr(),
            &raw const gced2,
            &BasicMember_GCed_50b4::Get(&raw const member1),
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
                    c"../../test/unittests/heap/cppgc/member-unittest.cc".as_ptr(),
                    246,
                    AssertionResult::failure_message(&raw const gtest_ar),
                );
                AssertHelper::op_assign(t_9.live(), a_8);
            }
        }
    }
    {
        let mut gtest_ar = rt::room!(AssertionResult);
        EqHelper::internal_Compare_GCed_ptr_GCed_ptr_i8_ptr_i8_ptr_GCed_ptr_ref_GCed_ptr_ref_1415_c7d76(
            &raw mut gtest_ar,
            c"gced1".as_ptr(),
            c"member2.Get()".as_ptr(),
            &raw const gced1,
            &BasicMember_GCed_50b4::Get(&raw const member2),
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
                    c"../../test/unittests/heap/cppgc/member-unittest.cc".as_ptr(),
                    247,
                    AssertionResult::failure_message(&raw const gtest_ar),
                );
                AssertHelper::op_assign(t_12.live(), a_11);
            }
        }
    }
}

pub unsafe fn SwapTest_UntracedMember_WeakMember(heap: *mut Heap) {
    let gced1 = cppgc_MakeGarbageCollected_GCed_AllocationHandle_ref_336_49947(Heap::GetAllocationHandle(heap));
    let gced2 = cppgc_MakeGarbageCollected_GCed_AllocationHandle_ref_336_49947(Heap::GetAllocationHandle(heap));
    let mut member1 = rt::room!(BasicMember_GCed_50b4);
    BasicMember_GCed_50b4::ctor(&raw mut member1, gced1);
    let mut member2 = rt::room!(BasicMember_GCed_4afd);
    BasicMember_GCed_4afd::ctor(&raw mut member2, gced2);
    {
        let mut gtest_ar = rt::room!(AssertionResult);
        EqHelper::internal_Compare_GCed_ptr_GCed_ptr_i8_ptr_i8_ptr_GCed_ptr_ref_GCed_ptr_ref_1415_c7d76(
            &raw mut gtest_ar,
            c"gced1".as_ptr(),
            c"member1.Get()".as_ptr(),
            &raw const gced1,
            &BasicMember_GCed_50b4::Get(&raw const member1),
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
                    c"../../test/unittests/heap/cppgc/member-unittest.cc".as_ptr(),
                    243,
                    AssertionResult::failure_message(&raw const gtest_ar),
                );
                AssertHelper::op_assign(t_3.live(), a_2);
            }
        }
    }
    {
        let mut gtest_ar = rt::room!(AssertionResult);
        EqHelper::internal_Compare_GCed_ptr_GCed_ptr_i8_ptr_i8_ptr_GCed_ptr_ref_GCed_ptr_ref_1415_c7d76(
            &raw mut gtest_ar,
            c"gced2".as_ptr(),
            c"member2.Get()".as_ptr(),
            &raw const gced2,
            &BasicMember_GCed_4afd::Get(&raw const member2),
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
                    c"../../test/unittests/heap/cppgc/member-unittest.cc".as_ptr(),
                    244,
                    AssertionResult::failure_message(&raw const gtest_ar),
                );
                AssertHelper::op_assign(t_6.live(), a_5);
            }
        }
    }
    BasicMember_GCed_50b4::Swap_WeakMemberTag_0b79(&raw mut member1, &raw mut member2);
    {
        let mut gtest_ar = rt::room!(AssertionResult);
        EqHelper::internal_Compare_GCed_ptr_GCed_ptr_i8_ptr_i8_ptr_GCed_ptr_ref_GCed_ptr_ref_1415_c7d76(
            &raw mut gtest_ar,
            c"gced2".as_ptr(),
            c"member1.Get()".as_ptr(),
            &raw const gced2,
            &BasicMember_GCed_50b4::Get(&raw const member1),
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
                    c"../../test/unittests/heap/cppgc/member-unittest.cc".as_ptr(),
                    246,
                    AssertionResult::failure_message(&raw const gtest_ar),
                );
                AssertHelper::op_assign(t_9.live(), a_8);
            }
        }
    }
    {
        let mut gtest_ar = rt::room!(AssertionResult);
        EqHelper::internal_Compare_GCed_ptr_GCed_ptr_i8_ptr_i8_ptr_GCed_ptr_ref_GCed_ptr_ref_1415_c7d76(
            &raw mut gtest_ar,
            c"gced1".as_ptr(),
            c"member2.Get()".as_ptr(),
            &raw const gced1,
            &BasicMember_GCed_4afd::Get(&raw const member2),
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
                    c"../../test/unittests/heap/cppgc/member-unittest.cc".as_ptr(),
                    247,
                    AssertionResult::failure_message(&raw const gtest_ar),
                );
                AssertHelper::op_assign(t_12.live(), a_11);
            }
        }
    }
}

pub unsafe fn SwapTest_WeakMember_Member(heap: *mut Heap) {
    let gced1 = cppgc_MakeGarbageCollected_GCed_AllocationHandle_ref_336_49947(Heap::GetAllocationHandle(heap));
    let gced2 = cppgc_MakeGarbageCollected_GCed_AllocationHandle_ref_336_49947(Heap::GetAllocationHandle(heap));
    let mut member1 = rt::room!(BasicMember_GCed_4afd);
    BasicMember_GCed_4afd::ctor(&raw mut member1, gced1);
    let mut member2 = rt::room!(BasicMember_GCed_990e);
    BasicMember_GCed_990e::ctor(&raw mut member2, gced2);
    {
        let mut gtest_ar = rt::room!(AssertionResult);
        EqHelper::internal_Compare_GCed_ptr_GCed_ptr_i8_ptr_i8_ptr_GCed_ptr_ref_GCed_ptr_ref_1415_c7d76(
            &raw mut gtest_ar,
            c"gced1".as_ptr(),
            c"member1.Get()".as_ptr(),
            &raw const gced1,
            &BasicMember_GCed_4afd::Get(&raw const member1),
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
                    c"../../test/unittests/heap/cppgc/member-unittest.cc".as_ptr(),
                    243,
                    AssertionResult::failure_message(&raw const gtest_ar),
                );
                AssertHelper::op_assign(t_3.live(), a_2);
            }
        }
    }
    {
        let mut gtest_ar = rt::room!(AssertionResult);
        EqHelper::internal_Compare_GCed_ptr_GCed_ptr_i8_ptr_i8_ptr_GCed_ptr_ref_GCed_ptr_ref_1415_c7d76(
            &raw mut gtest_ar,
            c"gced2".as_ptr(),
            c"member2.Get()".as_ptr(),
            &raw const gced2,
            &BasicMember_GCed_990e::Get(&raw const member2),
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
                    c"../../test/unittests/heap/cppgc/member-unittest.cc".as_ptr(),
                    244,
                    AssertionResult::failure_message(&raw const gtest_ar),
                );
                AssertHelper::op_assign(t_6.live(), a_5);
            }
        }
    }
    BasicMember_GCed_4afd::Swap_StrongMemberTag_1937(&raw mut member1, &raw mut member2);
    {
        let mut gtest_ar = rt::room!(AssertionResult);
        EqHelper::internal_Compare_GCed_ptr_GCed_ptr_i8_ptr_i8_ptr_GCed_ptr_ref_GCed_ptr_ref_1415_c7d76(
            &raw mut gtest_ar,
            c"gced2".as_ptr(),
            c"member1.Get()".as_ptr(),
            &raw const gced2,
            &BasicMember_GCed_4afd::Get(&raw const member1),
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
                    c"../../test/unittests/heap/cppgc/member-unittest.cc".as_ptr(),
                    246,
                    AssertionResult::failure_message(&raw const gtest_ar),
                );
                AssertHelper::op_assign(t_9.live(), a_8);
            }
        }
    }
    {
        let mut gtest_ar = rt::room!(AssertionResult);
        EqHelper::internal_Compare_GCed_ptr_GCed_ptr_i8_ptr_i8_ptr_GCed_ptr_ref_GCed_ptr_ref_1415_c7d76(
            &raw mut gtest_ar,
            c"gced1".as_ptr(),
            c"member2.Get()".as_ptr(),
            &raw const gced1,
            &BasicMember_GCed_990e::Get(&raw const member2),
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
                    c"../../test/unittests/heap/cppgc/member-unittest.cc".as_ptr(),
                    247,
                    AssertionResult::failure_message(&raw const gtest_ar),
                );
                AssertHelper::op_assign(t_12.live(), a_11);
            }
        }
    }
}

pub unsafe fn SwapTest_WeakMember_UntracedMember(heap: *mut Heap) {
    let gced1 = cppgc_MakeGarbageCollected_GCed_AllocationHandle_ref_336_49947(Heap::GetAllocationHandle(heap));
    let gced2 = cppgc_MakeGarbageCollected_GCed_AllocationHandle_ref_336_49947(Heap::GetAllocationHandle(heap));
    let mut member1 = rt::room!(BasicMember_GCed_4afd);
    BasicMember_GCed_4afd::ctor(&raw mut member1, gced1);
    let mut member2 = rt::room!(BasicMember_GCed_50b4);
    BasicMember_GCed_50b4::ctor(&raw mut member2, gced2);
    {
        let mut gtest_ar = rt::room!(AssertionResult);
        EqHelper::internal_Compare_GCed_ptr_GCed_ptr_i8_ptr_i8_ptr_GCed_ptr_ref_GCed_ptr_ref_1415_c7d76(
            &raw mut gtest_ar,
            c"gced1".as_ptr(),
            c"member1.Get()".as_ptr(),
            &raw const gced1,
            &BasicMember_GCed_4afd::Get(&raw const member1),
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
                    c"../../test/unittests/heap/cppgc/member-unittest.cc".as_ptr(),
                    243,
                    AssertionResult::failure_message(&raw const gtest_ar),
                );
                AssertHelper::op_assign(t_3.live(), a_2);
            }
        }
    }
    {
        let mut gtest_ar = rt::room!(AssertionResult);
        EqHelper::internal_Compare_GCed_ptr_GCed_ptr_i8_ptr_i8_ptr_GCed_ptr_ref_GCed_ptr_ref_1415_c7d76(
            &raw mut gtest_ar,
            c"gced2".as_ptr(),
            c"member2.Get()".as_ptr(),
            &raw const gced2,
            &BasicMember_GCed_50b4::Get(&raw const member2),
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
                    c"../../test/unittests/heap/cppgc/member-unittest.cc".as_ptr(),
                    244,
                    AssertionResult::failure_message(&raw const gtest_ar),
                );
                AssertHelper::op_assign(t_6.live(), a_5);
            }
        }
    }
    BasicMember_GCed_4afd::Swap_f1f1(&raw mut member1, &raw mut member2);
    {
        let mut gtest_ar = rt::room!(AssertionResult);
        EqHelper::internal_Compare_GCed_ptr_GCed_ptr_i8_ptr_i8_ptr_GCed_ptr_ref_GCed_ptr_ref_1415_c7d76(
            &raw mut gtest_ar,
            c"gced2".as_ptr(),
            c"member1.Get()".as_ptr(),
            &raw const gced2,
            &BasicMember_GCed_4afd::Get(&raw const member1),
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
                    c"../../test/unittests/heap/cppgc/member-unittest.cc".as_ptr(),
                    246,
                    AssertionResult::failure_message(&raw const gtest_ar),
                );
                AssertHelper::op_assign(t_9.live(), a_8);
            }
        }
    }
    {
        let mut gtest_ar = rt::room!(AssertionResult);
        EqHelper::internal_Compare_GCed_ptr_GCed_ptr_i8_ptr_i8_ptr_GCed_ptr_ref_GCed_ptr_ref_1415_c7d76(
            &raw mut gtest_ar,
            c"gced1".as_ptr(),
            c"member2.Get()".as_ptr(),
            &raw const gced1,
            &BasicMember_GCed_50b4::Get(&raw const member2),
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
                    c"../../test/unittests/heap/cppgc/member-unittest.cc".as_ptr(),
                    247,
                    AssertionResult::failure_message(&raw const gtest_ar),
                );
                AssertHelper::op_assign(t_12.live(), a_11);
            }
        }
    }
}

pub unsafe fn SwapTest_WeakMember_WeakMember(heap: *mut Heap) {
    let gced1 = cppgc_MakeGarbageCollected_GCed_AllocationHandle_ref_336_49947(Heap::GetAllocationHandle(heap));
    let gced2 = cppgc_MakeGarbageCollected_GCed_AllocationHandle_ref_336_49947(Heap::GetAllocationHandle(heap));
    let mut member1 = rt::room!(BasicMember_GCed_4afd);
    BasicMember_GCed_4afd::ctor(&raw mut member1, gced1);
    let mut member2 = rt::room!(BasicMember_GCed_4afd);
    BasicMember_GCed_4afd::ctor(&raw mut member2, gced2);
    {
        let mut gtest_ar = rt::room!(AssertionResult);
        EqHelper::internal_Compare_GCed_ptr_GCed_ptr_i8_ptr_i8_ptr_GCed_ptr_ref_GCed_ptr_ref_1415_c7d76(
            &raw mut gtest_ar,
            c"gced1".as_ptr(),
            c"member1.Get()".as_ptr(),
            &raw const gced1,
            &BasicMember_GCed_4afd::Get(&raw const member1),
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
                    c"../../test/unittests/heap/cppgc/member-unittest.cc".as_ptr(),
                    243,
                    AssertionResult::failure_message(&raw const gtest_ar),
                );
                AssertHelper::op_assign(t_3.live(), a_2);
            }
        }
    }
    {
        let mut gtest_ar = rt::room!(AssertionResult);
        EqHelper::internal_Compare_GCed_ptr_GCed_ptr_i8_ptr_i8_ptr_GCed_ptr_ref_GCed_ptr_ref_1415_c7d76(
            &raw mut gtest_ar,
            c"gced2".as_ptr(),
            c"member2.Get()".as_ptr(),
            &raw const gced2,
            &BasicMember_GCed_4afd::Get(&raw const member2),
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
                    c"../../test/unittests/heap/cppgc/member-unittest.cc".as_ptr(),
                    244,
                    AssertionResult::failure_message(&raw const gtest_ar),
                );
                AssertHelper::op_assign(t_6.live(), a_5);
            }
        }
    }
    BasicMember_GCed_4afd::Swap_WeakMemberTag_e0d5(&raw mut member1, &raw mut member2);
    {
        let mut gtest_ar = rt::room!(AssertionResult);
        EqHelper::internal_Compare_GCed_ptr_GCed_ptr_i8_ptr_i8_ptr_GCed_ptr_ref_GCed_ptr_ref_1415_c7d76(
            &raw mut gtest_ar,
            c"gced2".as_ptr(),
            c"member1.Get()".as_ptr(),
            &raw const gced2,
            &BasicMember_GCed_4afd::Get(&raw const member1),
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
                    c"../../test/unittests/heap/cppgc/member-unittest.cc".as_ptr(),
                    246,
                    AssertionResult::failure_message(&raw const gtest_ar),
                );
                AssertHelper::op_assign(t_9.live(), a_8);
            }
        }
    }
    {
        let mut gtest_ar = rt::room!(AssertionResult);
        EqHelper::internal_Compare_GCed_ptr_GCed_ptr_i8_ptr_i8_ptr_GCed_ptr_ref_GCed_ptr_ref_1415_c7d76(
            &raw mut gtest_ar,
            c"gced1".as_ptr(),
            c"member2.Get()".as_ptr(),
            &raw const gced1,
            &BasicMember_GCed_4afd::Get(&raw const member2),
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
                    c"../../test/unittests/heap/cppgc/member-unittest.cc".as_ptr(),
                    247,
                    AssertionResult::failure_message(&raw const gtest_ar),
                );
                AssertHelper::op_assign(t_12.live(), a_11);
            }
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MemberTest_Swap_Test {
    pub base: MemberTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MemberTest_Swap_Test_vtable {
    pub destroy: unsafe fn(*mut MemberTest_Swap_Test),
    pub delete: unsafe fn(*mut MemberTest_Swap_Test),
    pub SetUp: unsafe fn(*mut MemberTest_Swap_Test),
    pub TearDown: unsafe fn(*mut MemberTest_Swap_Test),
    pub TestBody: unsafe fn(*mut MemberTest_Swap_Test),
    pub Setup: unsafe fn(*mut MemberTest_Swap_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static MemberTest_Swap_Test_VTABLE: rt::Const<(rt::VTable<MemberTest_Swap_Test_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: MemberTest_Swap_Test_vtable {
            destroy: MemberTest_Swap_Test::dtor,
            delete: |p0| unsafe {
                MemberTest_Swap_Test::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
            TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
            TestBody: MemberTest_Swap_Test::TestBody,
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        },
    },));

impl MemberTest_Swap_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        MemberTest::ctor(this as *mut MemberTest);
        *(this as *mut *const rt::Table) = &raw const MemberTest_Swap_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let heap = TestWithHeap::GetHeap(&raw const (*this).base.base.base);
        SwapTest_Member_Member(heap);
        SwapTest_Member_WeakMember(heap);
        SwapTest_Member_UntracedMember(heap);
        SwapTest_WeakMember_Member(heap);
        SwapTest_WeakMember_WeakMember(heap);
        SwapTest_WeakMember_UntracedMember(heap);
        SwapTest_UntracedMember_Member(heap);
        SwapTest_UntracedMember_WeakMember(heap);
        SwapTest_UntracedMember_UntracedMember(heap);
    }
}

pub static MemberTest_Swap_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_MemberTest_Swap_Test_test_info_() {
    *MemberTest_Swap_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_eecf);
        string::ctor_0(t_1.p(), c"MemberTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"Swap".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/heap/cppgc/member-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    250,
                );
                t_2.live()
            },
            GetTypeId_MemberTest(),
            SuiteApiResolver_MemberTest::GetSetUpCaseOrSuite(
                c"../../test/unittests/heap/cppgc/member-unittest.cc".as_ptr(),
                250,
            ),
            SuiteApiResolver_MemberTest::GetTearDownCaseOrSuite(
                c"../../test/unittests/heap/cppgc/member-unittest.cc".as_ptr(),
                250,
            ),
            unique_ptr_eecf::release({
                *t_4.p() = make_unique_5c4f();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl MemberTest_Swap_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { MemberTest::dtor(this as *mut MemberTest); }
}

pub unsafe fn MoveTest_Member_Member(heap: *mut Heap) {
    {
        let gced1 = cppgc_MakeGarbageCollected_GCed_AllocationHandle_ref_336_49947(Heap::GetAllocationHandle(heap));
        let mut member1 = rt::room!(BasicMember_GCed_990e);
        BasicMember_GCed_990e::ctor(&raw mut member1, gced1);
        let mut member2 = rt::room!(BasicMember_GCed_990e);
        BasicMember_GCed_990e::internal_ctor_BasicMember_GCed_990e_ref_c9c2c(&raw mut member2, &raw mut member1);
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_80b6(&raw mut member1),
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
                            __data_: c"../../test/unittests/heap/cppgc/member-unittest.cc".as_ptr(),
                            __size_: 50,
                        },
                        271,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_4.p(),
                                &raw const gtest_are_.assertion_result,
                                c"member1".as_ptr(),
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
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::internal_Compare_GCed_ptr_GCed_ptr_i8_ptr_i8_ptr_GCed_ptr_ref_GCed_ptr_ref_1415_c7d76(
                &raw mut gtest_ar,
                c"gced1".as_ptr(),
                c"member2.Get()".as_ptr(),
                &raw const gced1,
                &BasicMember_GCed_990e::Get(&raw const member2),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_5, Message);
                    rt::temp!(t_7, AssertHelper);
                    Message::ctor(t_5.p());
                    let a_6 = t_5.live() as *const Message;
                    AssertHelper::ctor(
                        t_7.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/heap/cppgc/member-unittest.cc".as_ptr(),
                        272,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_7.live(), a_6);
                }
            }
        }
    }
    {
        let gced1 = cppgc_MakeGarbageCollected_GCed_AllocationHandle_ref_336_49947(Heap::GetAllocationHandle(heap));
        let mut member1 = rt::room!(BasicMember_GCed_990e);
        BasicMember_GCed_990e::ctor(&raw mut member1, gced1);
        let mut member2 = BasicMember_GCed_990e::new();
        BasicMember_GCed_990e::internal_op_assign_BasicMember_GCed_990e_ref_657a7(&raw mut member2, &raw mut member1);
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_80b6(&raw mut member1),
                expected_result: false,
            };
            let _gtest_are__2 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_8, Message);
                    rt::temp!(t_11, string);
                    rt::temp!(t_10, AssertHelper);
                    Message::ctor(t_8.p());
                    let a_9 = t_8.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_10.p(),
                        TestPartResult::kNonFatalFailure,
                        string_view {
                            __data_: c"../../test/unittests/heap/cppgc/member-unittest.cc".as_ptr(),
                            __size_: 50,
                        },
                        280,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_11.p(),
                                &raw const gtest_are_.assertion_result,
                                c"member1".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_11.live()
                        }),
                    );
                    AssertHelper::op_assign(t_10.live(), a_9);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::internal_Compare_GCed_ptr_GCed_ptr_i8_ptr_i8_ptr_GCed_ptr_ref_GCed_ptr_ref_1415_c7d76(
                &raw mut gtest_ar,
                c"gced1".as_ptr(),
                c"member2.Get()".as_ptr(),
                &raw const gced1,
                &BasicMember_GCed_990e::Get(&raw const member2),
            );
            let _gtest_ar_2 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_12, Message);
                    rt::temp!(t_14, AssertHelper);
                    Message::ctor(t_12.p());
                    let a_13 = t_12.live() as *const Message;
                    AssertHelper::ctor(
                        t_14.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/heap/cppgc/member-unittest.cc".as_ptr(),
                        281,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_14.live(), a_13);
                }
            }
        }
    }
}

pub unsafe fn MoveTest_Member_UntracedMember(heap: *mut Heap) {
    {
        let gced1 = cppgc_MakeGarbageCollected_GCed_AllocationHandle_ref_336_49947(Heap::GetAllocationHandle(heap));
        let mut member1 = rt::room!(BasicMember_GCed_990e);
        BasicMember_GCed_990e::ctor(&raw mut member1, gced1);
        let mut member2 = rt::room!(BasicMember_GCed_50b4);
        BasicMember_GCed_50b4::ctor_GCed_b97d(&raw mut member2, &raw mut member1);
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_80b6(&raw mut member1),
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
                            __data_: c"../../test/unittests/heap/cppgc/member-unittest.cc".as_ptr(),
                            __size_: 50,
                        },
                        271,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_4.p(),
                                &raw const gtest_are_.assertion_result,
                                c"member1".as_ptr(),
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
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::internal_Compare_GCed_ptr_GCed_ptr_i8_ptr_i8_ptr_GCed_ptr_ref_GCed_ptr_ref_1415_c7d76(
                &raw mut gtest_ar,
                c"gced1".as_ptr(),
                c"member2.Get()".as_ptr(),
                &raw const gced1,
                &BasicMember_GCed_50b4::Get(&raw const member2),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_5, Message);
                    rt::temp!(t_7, AssertHelper);
                    Message::ctor(t_5.p());
                    let a_6 = t_5.live() as *const Message;
                    AssertHelper::ctor(
                        t_7.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/heap/cppgc/member-unittest.cc".as_ptr(),
                        272,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_7.live(), a_6);
                }
            }
        }
    }
    {
        let gced1 = cppgc_MakeGarbageCollected_GCed_AllocationHandle_ref_336_49947(Heap::GetAllocationHandle(heap));
        let mut member1 = rt::room!(BasicMember_GCed_990e);
        BasicMember_GCed_990e::ctor(&raw mut member1, gced1);
        let mut member2 = BasicMember_GCed_50b4::new();
        BasicMember_GCed_50b4::op_assign_GCed_1960(&raw mut member2, &raw mut member1);
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_80b6(&raw mut member1),
                expected_result: false,
            };
            let _gtest_are__2 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_8, Message);
                    rt::temp!(t_11, string);
                    rt::temp!(t_10, AssertHelper);
                    Message::ctor(t_8.p());
                    let a_9 = t_8.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_10.p(),
                        TestPartResult::kNonFatalFailure,
                        string_view {
                            __data_: c"../../test/unittests/heap/cppgc/member-unittest.cc".as_ptr(),
                            __size_: 50,
                        },
                        280,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_11.p(),
                                &raw const gtest_are_.assertion_result,
                                c"member1".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_11.live()
                        }),
                    );
                    AssertHelper::op_assign(t_10.live(), a_9);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::internal_Compare_GCed_ptr_GCed_ptr_i8_ptr_i8_ptr_GCed_ptr_ref_GCed_ptr_ref_1415_c7d76(
                &raw mut gtest_ar,
                c"gced1".as_ptr(),
                c"member2.Get()".as_ptr(),
                &raw const gced1,
                &BasicMember_GCed_50b4::Get(&raw const member2),
            );
            let _gtest_ar_2 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_12, Message);
                    rt::temp!(t_14, AssertHelper);
                    Message::ctor(t_12.p());
                    let a_13 = t_12.live() as *const Message;
                    AssertHelper::ctor(
                        t_14.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/heap/cppgc/member-unittest.cc".as_ptr(),
                        281,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_14.live(), a_13);
                }
            }
        }
    }
}

pub unsafe fn MoveTest_Member_WeakMember(heap: *mut Heap) {
    {
        let gced1 = cppgc_MakeGarbageCollected_GCed_AllocationHandle_ref_336_49947(Heap::GetAllocationHandle(heap));
        let mut member1 = rt::room!(BasicMember_GCed_990e);
        BasicMember_GCed_990e::ctor(&raw mut member1, gced1);
        let mut member2 = rt::room!(BasicMember_GCed_4afd);
        BasicMember_GCed_4afd::ctor_GCed_7b81(&raw mut member2, &raw mut member1);
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_80b6(&raw mut member1),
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
                            __data_: c"../../test/unittests/heap/cppgc/member-unittest.cc".as_ptr(),
                            __size_: 50,
                        },
                        271,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_4.p(),
                                &raw const gtest_are_.assertion_result,
                                c"member1".as_ptr(),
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
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::internal_Compare_GCed_ptr_GCed_ptr_i8_ptr_i8_ptr_GCed_ptr_ref_GCed_ptr_ref_1415_c7d76(
                &raw mut gtest_ar,
                c"gced1".as_ptr(),
                c"member2.Get()".as_ptr(),
                &raw const gced1,
                &BasicMember_GCed_4afd::Get(&raw const member2),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_5, Message);
                    rt::temp!(t_7, AssertHelper);
                    Message::ctor(t_5.p());
                    let a_6 = t_5.live() as *const Message;
                    AssertHelper::ctor(
                        t_7.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/heap/cppgc/member-unittest.cc".as_ptr(),
                        272,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_7.live(), a_6);
                }
            }
        }
    }
    {
        let gced1 = cppgc_MakeGarbageCollected_GCed_AllocationHandle_ref_336_49947(Heap::GetAllocationHandle(heap));
        let mut member1 = rt::room!(BasicMember_GCed_990e);
        BasicMember_GCed_990e::ctor(&raw mut member1, gced1);
        let mut member2 = BasicMember_GCed_4afd::new();
        BasicMember_GCed_4afd::op_assign_GCed_4a32(&raw mut member2, &raw mut member1);
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_80b6(&raw mut member1),
                expected_result: false,
            };
            let _gtest_are__2 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_8, Message);
                    rt::temp!(t_11, string);
                    rt::temp!(t_10, AssertHelper);
                    Message::ctor(t_8.p());
                    let a_9 = t_8.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_10.p(),
                        TestPartResult::kNonFatalFailure,
                        string_view {
                            __data_: c"../../test/unittests/heap/cppgc/member-unittest.cc".as_ptr(),
                            __size_: 50,
                        },
                        280,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_11.p(),
                                &raw const gtest_are_.assertion_result,
                                c"member1".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_11.live()
                        }),
                    );
                    AssertHelper::op_assign(t_10.live(), a_9);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::internal_Compare_GCed_ptr_GCed_ptr_i8_ptr_i8_ptr_GCed_ptr_ref_GCed_ptr_ref_1415_c7d76(
                &raw mut gtest_ar,
                c"gced1".as_ptr(),
                c"member2.Get()".as_ptr(),
                &raw const gced1,
                &BasicMember_GCed_4afd::Get(&raw const member2),
            );
            let _gtest_ar_2 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_12, Message);
                    rt::temp!(t_14, AssertHelper);
                    Message::ctor(t_12.p());
                    let a_13 = t_12.live() as *const Message;
                    AssertHelper::ctor(
                        t_14.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/heap/cppgc/member-unittest.cc".as_ptr(),
                        281,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_14.live(), a_13);
                }
            }
        }
    }
}

pub unsafe fn MoveTest_UntracedMember_Member(heap: *mut Heap) {
    {
        let gced1 = cppgc_MakeGarbageCollected_GCed_AllocationHandle_ref_336_49947(Heap::GetAllocationHandle(heap));
        let mut member1 = rt::room!(BasicMember_GCed_50b4);
        BasicMember_GCed_50b4::ctor(&raw mut member1, gced1);
        let mut member2 = rt::room!(BasicMember_GCed_990e);
        BasicMember_GCed_990e::ctor_GCed_9dc0(&raw mut member2, &raw mut member1);
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_8128(&raw mut member1),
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
                            __data_: c"../../test/unittests/heap/cppgc/member-unittest.cc".as_ptr(),
                            __size_: 50,
                        },
                        271,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_4.p(),
                                &raw const gtest_are_.assertion_result,
                                c"member1".as_ptr(),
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
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::internal_Compare_GCed_ptr_GCed_ptr_i8_ptr_i8_ptr_GCed_ptr_ref_GCed_ptr_ref_1415_c7d76(
                &raw mut gtest_ar,
                c"gced1".as_ptr(),
                c"member2.Get()".as_ptr(),
                &raw const gced1,
                &BasicMember_GCed_990e::Get(&raw const member2),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_5, Message);
                    rt::temp!(t_7, AssertHelper);
                    Message::ctor(t_5.p());
                    let a_6 = t_5.live() as *const Message;
                    AssertHelper::ctor(
                        t_7.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/heap/cppgc/member-unittest.cc".as_ptr(),
                        272,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_7.live(), a_6);
                }
            }
        }
    }
    {
        let gced1 = cppgc_MakeGarbageCollected_GCed_AllocationHandle_ref_336_49947(Heap::GetAllocationHandle(heap));
        let mut member1 = rt::room!(BasicMember_GCed_50b4);
        BasicMember_GCed_50b4::ctor(&raw mut member1, gced1);
        let mut member2 = BasicMember_GCed_990e::new();
        BasicMember_GCed_990e::op_assign_GCed_e86b(&raw mut member2, &raw mut member1);
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_8128(&raw mut member1),
                expected_result: false,
            };
            let _gtest_are__2 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_8, Message);
                    rt::temp!(t_11, string);
                    rt::temp!(t_10, AssertHelper);
                    Message::ctor(t_8.p());
                    let a_9 = t_8.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_10.p(),
                        TestPartResult::kNonFatalFailure,
                        string_view {
                            __data_: c"../../test/unittests/heap/cppgc/member-unittest.cc".as_ptr(),
                            __size_: 50,
                        },
                        280,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_11.p(),
                                &raw const gtest_are_.assertion_result,
                                c"member1".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_11.live()
                        }),
                    );
                    AssertHelper::op_assign(t_10.live(), a_9);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::internal_Compare_GCed_ptr_GCed_ptr_i8_ptr_i8_ptr_GCed_ptr_ref_GCed_ptr_ref_1415_c7d76(
                &raw mut gtest_ar,
                c"gced1".as_ptr(),
                c"member2.Get()".as_ptr(),
                &raw const gced1,
                &BasicMember_GCed_990e::Get(&raw const member2),
            );
            let _gtest_ar_2 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_12, Message);
                    rt::temp!(t_14, AssertHelper);
                    Message::ctor(t_12.p());
                    let a_13 = t_12.live() as *const Message;
                    AssertHelper::ctor(
                        t_14.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/heap/cppgc/member-unittest.cc".as_ptr(),
                        281,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_14.live(), a_13);
                }
            }
        }
    }
}

pub unsafe fn MoveTest_UntracedMember_UntracedMember(heap: *mut Heap) {
    {
        let gced1 = cppgc_MakeGarbageCollected_GCed_AllocationHandle_ref_336_49947(Heap::GetAllocationHandle(heap));
        let mut member1 = rt::room!(BasicMember_GCed_50b4);
        BasicMember_GCed_50b4::ctor(&raw mut member1, gced1);
        let mut member2 = rt::room!(BasicMember_GCed_50b4);
        BasicMember_GCed_50b4::internal_ctor_BasicMember_GCed_50b4_ref_cb6a9(&raw mut member2, &raw mut member1);
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_8128(&raw mut member1),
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
                            __data_: c"../../test/unittests/heap/cppgc/member-unittest.cc".as_ptr(),
                            __size_: 50,
                        },
                        271,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_4.p(),
                                &raw const gtest_are_.assertion_result,
                                c"member1".as_ptr(),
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
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::internal_Compare_GCed_ptr_GCed_ptr_i8_ptr_i8_ptr_GCed_ptr_ref_GCed_ptr_ref_1415_c7d76(
                &raw mut gtest_ar,
                c"gced1".as_ptr(),
                c"member2.Get()".as_ptr(),
                &raw const gced1,
                &BasicMember_GCed_50b4::Get(&raw const member2),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_5, Message);
                    rt::temp!(t_7, AssertHelper);
                    Message::ctor(t_5.p());
                    let a_6 = t_5.live() as *const Message;
                    AssertHelper::ctor(
                        t_7.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/heap/cppgc/member-unittest.cc".as_ptr(),
                        272,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_7.live(), a_6);
                }
            }
        }
    }
    {
        let gced1 = cppgc_MakeGarbageCollected_GCed_AllocationHandle_ref_336_49947(Heap::GetAllocationHandle(heap));
        let mut member1 = rt::room!(BasicMember_GCed_50b4);
        BasicMember_GCed_50b4::ctor(&raw mut member1, gced1);
        let mut member2 = BasicMember_GCed_50b4::new();
        BasicMember_GCed_50b4::internal_op_assign_BasicMember_GCed_50b4_ref_bd141(&raw mut member2, &raw mut member1);
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_8128(&raw mut member1),
                expected_result: false,
            };
            let _gtest_are__2 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_8, Message);
                    rt::temp!(t_11, string);
                    rt::temp!(t_10, AssertHelper);
                    Message::ctor(t_8.p());
                    let a_9 = t_8.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_10.p(),
                        TestPartResult::kNonFatalFailure,
                        string_view {
                            __data_: c"../../test/unittests/heap/cppgc/member-unittest.cc".as_ptr(),
                            __size_: 50,
                        },
                        280,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_11.p(),
                                &raw const gtest_are_.assertion_result,
                                c"member1".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_11.live()
                        }),
                    );
                    AssertHelper::op_assign(t_10.live(), a_9);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::internal_Compare_GCed_ptr_GCed_ptr_i8_ptr_i8_ptr_GCed_ptr_ref_GCed_ptr_ref_1415_c7d76(
                &raw mut gtest_ar,
                c"gced1".as_ptr(),
                c"member2.Get()".as_ptr(),
                &raw const gced1,
                &BasicMember_GCed_50b4::Get(&raw const member2),
            );
            let _gtest_ar_2 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_12, Message);
                    rt::temp!(t_14, AssertHelper);
                    Message::ctor(t_12.p());
                    let a_13 = t_12.live() as *const Message;
                    AssertHelper::ctor(
                        t_14.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/heap/cppgc/member-unittest.cc".as_ptr(),
                        281,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_14.live(), a_13);
                }
            }
        }
    }
}

pub unsafe fn MoveTest_UntracedMember_WeakMember(heap: *mut Heap) {
    {
        let gced1 = cppgc_MakeGarbageCollected_GCed_AllocationHandle_ref_336_49947(Heap::GetAllocationHandle(heap));
        let mut member1 = rt::room!(BasicMember_GCed_50b4);
        BasicMember_GCed_50b4::ctor(&raw mut member1, gced1);
        let mut member2 = rt::room!(BasicMember_GCed_4afd);
        BasicMember_GCed_4afd::ctor_GCed_d458(&raw mut member2, &raw mut member1);
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_8128(&raw mut member1),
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
                            __data_: c"../../test/unittests/heap/cppgc/member-unittest.cc".as_ptr(),
                            __size_: 50,
                        },
                        271,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_4.p(),
                                &raw const gtest_are_.assertion_result,
                                c"member1".as_ptr(),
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
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::internal_Compare_GCed_ptr_GCed_ptr_i8_ptr_i8_ptr_GCed_ptr_ref_GCed_ptr_ref_1415_c7d76(
                &raw mut gtest_ar,
                c"gced1".as_ptr(),
                c"member2.Get()".as_ptr(),
                &raw const gced1,
                &BasicMember_GCed_4afd::Get(&raw const member2),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_5, Message);
                    rt::temp!(t_7, AssertHelper);
                    Message::ctor(t_5.p());
                    let a_6 = t_5.live() as *const Message;
                    AssertHelper::ctor(
                        t_7.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/heap/cppgc/member-unittest.cc".as_ptr(),
                        272,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_7.live(), a_6);
                }
            }
        }
    }
    {
        let gced1 = cppgc_MakeGarbageCollected_GCed_AllocationHandle_ref_336_49947(Heap::GetAllocationHandle(heap));
        let mut member1 = rt::room!(BasicMember_GCed_50b4);
        BasicMember_GCed_50b4::ctor(&raw mut member1, gced1);
        let mut member2 = BasicMember_GCed_4afd::new();
        BasicMember_GCed_4afd::op_assign_GCed_de07(&raw mut member2, &raw mut member1);
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_8128(&raw mut member1),
                expected_result: false,
            };
            let _gtest_are__2 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_8, Message);
                    rt::temp!(t_11, string);
                    rt::temp!(t_10, AssertHelper);
                    Message::ctor(t_8.p());
                    let a_9 = t_8.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_10.p(),
                        TestPartResult::kNonFatalFailure,
                        string_view {
                            __data_: c"../../test/unittests/heap/cppgc/member-unittest.cc".as_ptr(),
                            __size_: 50,
                        },
                        280,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_11.p(),
                                &raw const gtest_are_.assertion_result,
                                c"member1".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_11.live()
                        }),
                    );
                    AssertHelper::op_assign(t_10.live(), a_9);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::internal_Compare_GCed_ptr_GCed_ptr_i8_ptr_i8_ptr_GCed_ptr_ref_GCed_ptr_ref_1415_c7d76(
                &raw mut gtest_ar,
                c"gced1".as_ptr(),
                c"member2.Get()".as_ptr(),
                &raw const gced1,
                &BasicMember_GCed_4afd::Get(&raw const member2),
            );
            let _gtest_ar_2 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_12, Message);
                    rt::temp!(t_14, AssertHelper);
                    Message::ctor(t_12.p());
                    let a_13 = t_12.live() as *const Message;
                    AssertHelper::ctor(
                        t_14.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/heap/cppgc/member-unittest.cc".as_ptr(),
                        281,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_14.live(), a_13);
                }
            }
        }
    }
}

pub unsafe fn MoveTest_WeakMember_Member(heap: *mut Heap) {
    {
        let gced1 = cppgc_MakeGarbageCollected_GCed_AllocationHandle_ref_336_49947(Heap::GetAllocationHandle(heap));
        let mut member1 = rt::room!(BasicMember_GCed_4afd);
        BasicMember_GCed_4afd::ctor(&raw mut member1, gced1);
        let mut member2 = rt::room!(BasicMember_GCed_990e);
        BasicMember_GCed_990e::ctor_GCed_400a(&raw mut member2, &raw mut member1);
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_a3f8(&raw mut member1),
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
                            __data_: c"../../test/unittests/heap/cppgc/member-unittest.cc".as_ptr(),
                            __size_: 50,
                        },
                        271,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_4.p(),
                                &raw const gtest_are_.assertion_result,
                                c"member1".as_ptr(),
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
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::internal_Compare_GCed_ptr_GCed_ptr_i8_ptr_i8_ptr_GCed_ptr_ref_GCed_ptr_ref_1415_c7d76(
                &raw mut gtest_ar,
                c"gced1".as_ptr(),
                c"member2.Get()".as_ptr(),
                &raw const gced1,
                &BasicMember_GCed_990e::Get(&raw const member2),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_5, Message);
                    rt::temp!(t_7, AssertHelper);
                    Message::ctor(t_5.p());
                    let a_6 = t_5.live() as *const Message;
                    AssertHelper::ctor(
                        t_7.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/heap/cppgc/member-unittest.cc".as_ptr(),
                        272,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_7.live(), a_6);
                }
            }
        }
    }
    {
        let gced1 = cppgc_MakeGarbageCollected_GCed_AllocationHandle_ref_336_49947(Heap::GetAllocationHandle(heap));
        let mut member1 = rt::room!(BasicMember_GCed_4afd);
        BasicMember_GCed_4afd::ctor(&raw mut member1, gced1);
        let mut member2 = BasicMember_GCed_990e::new();
        BasicMember_GCed_990e::op_assign_GCed_a18b(&raw mut member2, &raw mut member1);
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_a3f8(&raw mut member1),
                expected_result: false,
            };
            let _gtest_are__2 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_8, Message);
                    rt::temp!(t_11, string);
                    rt::temp!(t_10, AssertHelper);
                    Message::ctor(t_8.p());
                    let a_9 = t_8.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_10.p(),
                        TestPartResult::kNonFatalFailure,
                        string_view {
                            __data_: c"../../test/unittests/heap/cppgc/member-unittest.cc".as_ptr(),
                            __size_: 50,
                        },
                        280,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_11.p(),
                                &raw const gtest_are_.assertion_result,
                                c"member1".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_11.live()
                        }),
                    );
                    AssertHelper::op_assign(t_10.live(), a_9);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::internal_Compare_GCed_ptr_GCed_ptr_i8_ptr_i8_ptr_GCed_ptr_ref_GCed_ptr_ref_1415_c7d76(
                &raw mut gtest_ar,
                c"gced1".as_ptr(),
                c"member2.Get()".as_ptr(),
                &raw const gced1,
                &BasicMember_GCed_990e::Get(&raw const member2),
            );
            let _gtest_ar_2 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_12, Message);
                    rt::temp!(t_14, AssertHelper);
                    Message::ctor(t_12.p());
                    let a_13 = t_12.live() as *const Message;
                    AssertHelper::ctor(
                        t_14.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/heap/cppgc/member-unittest.cc".as_ptr(),
                        281,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_14.live(), a_13);
                }
            }
        }
    }
}

pub unsafe fn MoveTest_WeakMember_UntracedMember(heap: *mut Heap) {
    {
        let gced1 = cppgc_MakeGarbageCollected_GCed_AllocationHandle_ref_336_49947(Heap::GetAllocationHandle(heap));
        let mut member1 = rt::room!(BasicMember_GCed_4afd);
        BasicMember_GCed_4afd::ctor(&raw mut member1, gced1);
        let mut member2 = rt::room!(BasicMember_GCed_50b4);
        BasicMember_GCed_50b4::ctor_GCed_d37d(&raw mut member2, &raw mut member1);
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_a3f8(&raw mut member1),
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
                            __data_: c"../../test/unittests/heap/cppgc/member-unittest.cc".as_ptr(),
                            __size_: 50,
                        },
                        271,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_4.p(),
                                &raw const gtest_are_.assertion_result,
                                c"member1".as_ptr(),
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
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::internal_Compare_GCed_ptr_GCed_ptr_i8_ptr_i8_ptr_GCed_ptr_ref_GCed_ptr_ref_1415_c7d76(
                &raw mut gtest_ar,
                c"gced1".as_ptr(),
                c"member2.Get()".as_ptr(),
                &raw const gced1,
                &BasicMember_GCed_50b4::Get(&raw const member2),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_5, Message);
                    rt::temp!(t_7, AssertHelper);
                    Message::ctor(t_5.p());
                    let a_6 = t_5.live() as *const Message;
                    AssertHelper::ctor(
                        t_7.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/heap/cppgc/member-unittest.cc".as_ptr(),
                        272,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_7.live(), a_6);
                }
            }
        }
    }
    {
        let gced1 = cppgc_MakeGarbageCollected_GCed_AllocationHandle_ref_336_49947(Heap::GetAllocationHandle(heap));
        let mut member1 = rt::room!(BasicMember_GCed_4afd);
        BasicMember_GCed_4afd::ctor(&raw mut member1, gced1);
        let mut member2 = BasicMember_GCed_50b4::new();
        BasicMember_GCed_50b4::op_assign_GCed_773b(&raw mut member2, &raw mut member1);
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_a3f8(&raw mut member1),
                expected_result: false,
            };
            let _gtest_are__2 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_8, Message);
                    rt::temp!(t_11, string);
                    rt::temp!(t_10, AssertHelper);
                    Message::ctor(t_8.p());
                    let a_9 = t_8.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_10.p(),
                        TestPartResult::kNonFatalFailure,
                        string_view {
                            __data_: c"../../test/unittests/heap/cppgc/member-unittest.cc".as_ptr(),
                            __size_: 50,
                        },
                        280,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_11.p(),
                                &raw const gtest_are_.assertion_result,
                                c"member1".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_11.live()
                        }),
                    );
                    AssertHelper::op_assign(t_10.live(), a_9);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::internal_Compare_GCed_ptr_GCed_ptr_i8_ptr_i8_ptr_GCed_ptr_ref_GCed_ptr_ref_1415_c7d76(
                &raw mut gtest_ar,
                c"gced1".as_ptr(),
                c"member2.Get()".as_ptr(),
                &raw const gced1,
                &BasicMember_GCed_50b4::Get(&raw const member2),
            );
            let _gtest_ar_2 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_12, Message);
                    rt::temp!(t_14, AssertHelper);
                    Message::ctor(t_12.p());
                    let a_13 = t_12.live() as *const Message;
                    AssertHelper::ctor(
                        t_14.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/heap/cppgc/member-unittest.cc".as_ptr(),
                        281,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_14.live(), a_13);
                }
            }
        }
    }
}

pub unsafe fn MoveTest_WeakMember_WeakMember(heap: *mut Heap) {
    {
        let gced1 = cppgc_MakeGarbageCollected_GCed_AllocationHandle_ref_336_49947(Heap::GetAllocationHandle(heap));
        let mut member1 = rt::room!(BasicMember_GCed_4afd);
        BasicMember_GCed_4afd::ctor(&raw mut member1, gced1);
        let mut member2 = rt::room!(BasicMember_GCed_4afd);
        BasicMember_GCed_4afd::internal_ctor_BasicMember_GCed_4afd_ref_54f95(&raw mut member2, &raw mut member1);
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_a3f8(&raw mut member1),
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
                            __data_: c"../../test/unittests/heap/cppgc/member-unittest.cc".as_ptr(),
                            __size_: 50,
                        },
                        271,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_4.p(),
                                &raw const gtest_are_.assertion_result,
                                c"member1".as_ptr(),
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
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::internal_Compare_GCed_ptr_GCed_ptr_i8_ptr_i8_ptr_GCed_ptr_ref_GCed_ptr_ref_1415_c7d76(
                &raw mut gtest_ar,
                c"gced1".as_ptr(),
                c"member2.Get()".as_ptr(),
                &raw const gced1,
                &BasicMember_GCed_4afd::Get(&raw const member2),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_5, Message);
                    rt::temp!(t_7, AssertHelper);
                    Message::ctor(t_5.p());
                    let a_6 = t_5.live() as *const Message;
                    AssertHelper::ctor(
                        t_7.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/heap/cppgc/member-unittest.cc".as_ptr(),
                        272,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_7.live(), a_6);
                }
            }
        }
    }
    {
        let gced1 = cppgc_MakeGarbageCollected_GCed_AllocationHandle_ref_336_49947(Heap::GetAllocationHandle(heap));
        let mut member1 = rt::room!(BasicMember_GCed_4afd);
        BasicMember_GCed_4afd::ctor(&raw mut member1, gced1);
        let mut member2 = BasicMember_GCed_4afd::new();
        BasicMember_GCed_4afd::internal_op_assign_BasicMember_GCed_4afd_ref_4e7f2(&raw mut member2, &raw mut member1);
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_a3f8(&raw mut member1),
                expected_result: false,
            };
            let _gtest_are__2 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_8, Message);
                    rt::temp!(t_11, string);
                    rt::temp!(t_10, AssertHelper);
                    Message::ctor(t_8.p());
                    let a_9 = t_8.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_10.p(),
                        TestPartResult::kNonFatalFailure,
                        string_view {
                            __data_: c"../../test/unittests/heap/cppgc/member-unittest.cc".as_ptr(),
                            __size_: 50,
                        },
                        280,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_11.p(),
                                &raw const gtest_are_.assertion_result,
                                c"member1".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_11.live()
                        }),
                    );
                    AssertHelper::op_assign(t_10.live(), a_9);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::internal_Compare_GCed_ptr_GCed_ptr_i8_ptr_i8_ptr_GCed_ptr_ref_GCed_ptr_ref_1415_c7d76(
                &raw mut gtest_ar,
                c"gced1".as_ptr(),
                c"member2.Get()".as_ptr(),
                &raw const gced1,
                &BasicMember_GCed_4afd::Get(&raw const member2),
            );
            let _gtest_ar_2 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_12, Message);
                    rt::temp!(t_14, AssertHelper);
                    Message::ctor(t_12.p());
                    let a_13 = t_12.live() as *const Message;
                    AssertHelper::ctor(
                        t_14.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/heap/cppgc/member-unittest.cc".as_ptr(),
                        281,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_14.live(), a_13);
                }
            }
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MemberTest_Move_Test {
    pub base: MemberTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MemberTest_Move_Test_vtable {
    pub destroy: unsafe fn(*mut MemberTest_Move_Test),
    pub delete: unsafe fn(*mut MemberTest_Move_Test),
    pub SetUp: unsafe fn(*mut MemberTest_Move_Test),
    pub TearDown: unsafe fn(*mut MemberTest_Move_Test),
    pub TestBody: unsafe fn(*mut MemberTest_Move_Test),
    pub Setup: unsafe fn(*mut MemberTest_Move_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static MemberTest_Move_Test_VTABLE: rt::Const<(rt::VTable<MemberTest_Move_Test_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: MemberTest_Move_Test_vtable {
            destroy: MemberTest_Move_Test::dtor,
            delete: |p0| unsafe {
                MemberTest_Move_Test::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
            TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
            TestBody: MemberTest_Move_Test::TestBody,
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        },
    },));

impl MemberTest_Move_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        MemberTest::ctor(this as *mut MemberTest);
        *(this as *mut *const rt::Table) = &raw const MemberTest_Move_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let heap = TestWithHeap::GetHeap(&raw const (*this).base.base.base);
        MoveTest_Member_Member(heap);
        MoveTest_Member_WeakMember(heap);
        MoveTest_Member_UntracedMember(heap);
        MoveTest_WeakMember_Member(heap);
        MoveTest_WeakMember_WeakMember(heap);
        MoveTest_WeakMember_UntracedMember(heap);
        MoveTest_UntracedMember_Member(heap);
        MoveTest_UntracedMember_WeakMember(heap);
        MoveTest_UntracedMember_UntracedMember(heap);
    }
}

pub static MemberTest_Move_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_MemberTest_Move_Test_test_info_() {
    *MemberTest_Move_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_1161);
        string::ctor_0(t_1.p(), c"MemberTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"Move".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/heap/cppgc/member-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    285,
                );
                t_2.live()
            },
            GetTypeId_MemberTest(),
            SuiteApiResolver_MemberTest::GetSetUpCaseOrSuite(
                c"../../test/unittests/heap/cppgc/member-unittest.cc".as_ptr(),
                285,
            ),
            SuiteApiResolver_MemberTest::GetTearDownCaseOrSuite(
                c"../../test/unittests/heap/cppgc/member-unittest.cc".as_ptr(),
                285,
            ),
            unique_ptr_1161::release({
                *t_4.p() = __Cr_make_unique_3ab0_712_e3ab0();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl MemberTest_Move_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { MemberTest::dtor(this as *mut MemberTest); }
}

pub unsafe fn HeterogeneousConversionTest_Member_Member(heap: *mut Heap) {
    {
        let mut member1 = rt::room!(BasicMember_GCed_990e);
        BasicMember_GCed_990e::ctor(
            &raw mut member1,
            cppgc_MakeGarbageCollected_GCed_AllocationHandle_ref_336_49947(Heap::GetAllocationHandle(heap)),
        );
        let mut member2 = rt::room!(BasicMember_GCed_990e);
        BasicMember_GCed_990e::internal_ctor_BasicMember_GCed_990e_ref_27c49(&raw mut member2, &raw const member1);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::internal_Compare_GCed_ptr_GCed_ptr_i8_ptr_i8_ptr_GCed_ptr_ref_GCed_ptr_ref_1415_c7d76(
                &raw mut gtest_ar,
                c"member1.Get()".as_ptr(),
                c"member2.Get()".as_ptr(),
                &BasicMember_GCed_990e::Get(&raw const member1),
                &BasicMember_GCed_990e::Get(&raw const member2),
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
                        c"../../test/unittests/heap/cppgc/member-unittest.cc".as_ptr(),
                        305,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
            }
        }
    }
    {
        let mut member1 = rt::room!(BasicMember_DerivedGCed_3618);
        BasicMember_DerivedGCed_3618::ctor(
            &raw mut member1,
            cppgc_MakeGarbageCollected_DerivedGCed_AllocationHandle_ref_336_a3195(Heap::GetAllocationHandle(heap)),
        );
        let mut member2 = rt::room!(BasicMember_GCed_990e);
        BasicMember_GCed_990e::ctor_DerivedGCed_63ca(&raw mut member2, &raw const member1);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::internal_Compare_DerivedGCed_ptr_GCed_ptr_i8_ptr_i8_ptr_DerivedGCed_ptr_ref_GCed_ptr_ref__a4974(
                &raw mut gtest_ar,
                c"member1.Get()".as_ptr(),
                c"member2.Get()".as_ptr(),
                &BasicMember_DerivedGCed_3618::Get(&raw const member1),
                &BasicMember_GCed_990e::Get(&raw const member2),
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
                        c"../../test/unittests/heap/cppgc/member-unittest.cc".as_ptr(),
                        311,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_6.live(), a_5);
                }
            }
        }
    }
    {
        let mut member1 = rt::room!(BasicMember_GCed_990e);
        BasicMember_GCed_990e::ctor(
            &raw mut member1,
            cppgc_MakeGarbageCollected_GCed_AllocationHandle_ref_336_49947(Heap::GetAllocationHandle(heap)),
        );
        let mut member2 = BasicMember_GCed_990e::new();
        BasicMember_GCed_990e::internal_op_assign_BasicMember_GCed_990e_ref_31e7a(&raw mut member2, &raw const member1);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::internal_Compare_GCed_ptr_GCed_ptr_i8_ptr_i8_ptr_GCed_ptr_ref_GCed_ptr_ref_1415_c7d76(
                &raw mut gtest_ar,
                c"member1.Get()".as_ptr(),
                c"member2.Get()".as_ptr(),
                &BasicMember_GCed_990e::Get(&raw const member1),
                &BasicMember_GCed_990e::Get(&raw const member2),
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
                        c"../../test/unittests/heap/cppgc/member-unittest.cc".as_ptr(),
                        318,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_9.live(), a_8);
                }
            }
        }
    }
    {
        let mut member1 = rt::room!(BasicMember_DerivedGCed_3618);
        BasicMember_DerivedGCed_3618::ctor(
            &raw mut member1,
            cppgc_MakeGarbageCollected_DerivedGCed_AllocationHandle_ref_336_a3195(Heap::GetAllocationHandle(heap)),
        );
        let mut member2 = BasicMember_GCed_990e::new();
        BasicMember_GCed_990e::op_assign_DerivedGCed_6de8(&raw mut member2, &raw const member1);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::internal_Compare_DerivedGCed_ptr_GCed_ptr_i8_ptr_i8_ptr_DerivedGCed_ptr_ref_GCed_ptr_ref__a4974(
                &raw mut gtest_ar,
                c"member1.Get()".as_ptr(),
                c"member2.Get()".as_ptr(),
                &BasicMember_DerivedGCed_3618::Get(&raw const member1),
                &BasicMember_GCed_990e::Get(&raw const member2),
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
                        c"../../test/unittests/heap/cppgc/member-unittest.cc".as_ptr(),
                        325,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_12.live(), a_11);
                }
            }
        }
    }
}

pub unsafe fn HeterogeneousConversionTest_Member_UntracedMember(heap: *mut Heap) {
    {
        let mut member1 = rt::room!(BasicMember_GCed_990e);
        BasicMember_GCed_990e::ctor(
            &raw mut member1,
            cppgc_MakeGarbageCollected_GCed_AllocationHandle_ref_336_49947(Heap::GetAllocationHandle(heap)),
        );
        let mut member2 = rt::room!(BasicMember_GCed_50b4);
        BasicMember_GCed_50b4::ctor_GCed_d7ea(&raw mut member2, &raw const member1);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::internal_Compare_GCed_ptr_GCed_ptr_i8_ptr_i8_ptr_GCed_ptr_ref_GCed_ptr_ref_1415_c7d76(
                &raw mut gtest_ar,
                c"member1.Get()".as_ptr(),
                c"member2.Get()".as_ptr(),
                &BasicMember_GCed_990e::Get(&raw const member1),
                &BasicMember_GCed_50b4::Get(&raw const member2),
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
                        c"../../test/unittests/heap/cppgc/member-unittest.cc".as_ptr(),
                        305,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
            }
        }
    }
    {
        let mut member1 = rt::room!(BasicMember_DerivedGCed_3618);
        BasicMember_DerivedGCed_3618::ctor(
            &raw mut member1,
            cppgc_MakeGarbageCollected_DerivedGCed_AllocationHandle_ref_336_a3195(Heap::GetAllocationHandle(heap)),
        );
        let mut member2 = rt::room!(BasicMember_GCed_50b4);
        BasicMember_GCed_50b4::ctor_DerivedGCed_ebbe(&raw mut member2, &raw const member1);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::internal_Compare_DerivedGCed_ptr_GCed_ptr_i8_ptr_i8_ptr_DerivedGCed_ptr_ref_GCed_ptr_ref__a4974(
                &raw mut gtest_ar,
                c"member1.Get()".as_ptr(),
                c"member2.Get()".as_ptr(),
                &BasicMember_DerivedGCed_3618::Get(&raw const member1),
                &BasicMember_GCed_50b4::Get(&raw const member2),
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
                        c"../../test/unittests/heap/cppgc/member-unittest.cc".as_ptr(),
                        311,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_6.live(), a_5);
                }
            }
        }
    }
    {
        let mut member1 = rt::room!(BasicMember_GCed_990e);
        BasicMember_GCed_990e::ctor(
            &raw mut member1,
            cppgc_MakeGarbageCollected_GCed_AllocationHandle_ref_336_49947(Heap::GetAllocationHandle(heap)),
        );
        let mut member2 = BasicMember_GCed_50b4::new();
        BasicMember_GCed_50b4::op_assign_GCed_ba90(&raw mut member2, &raw const member1);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::internal_Compare_GCed_ptr_GCed_ptr_i8_ptr_i8_ptr_GCed_ptr_ref_GCed_ptr_ref_1415_c7d76(
                &raw mut gtest_ar,
                c"member1.Get()".as_ptr(),
                c"member2.Get()".as_ptr(),
                &BasicMember_GCed_990e::Get(&raw const member1),
                &BasicMember_GCed_50b4::Get(&raw const member2),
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
                        c"../../test/unittests/heap/cppgc/member-unittest.cc".as_ptr(),
                        318,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_9.live(), a_8);
                }
            }
        }
    }
    {
        let mut member1 = rt::room!(BasicMember_DerivedGCed_3618);
        BasicMember_DerivedGCed_3618::ctor(
            &raw mut member1,
            cppgc_MakeGarbageCollected_DerivedGCed_AllocationHandle_ref_336_a3195(Heap::GetAllocationHandle(heap)),
        );
        let mut member2 = BasicMember_GCed_50b4::new();
        BasicMember_GCed_50b4::op_assign_DerivedGCed_639f(&raw mut member2, &raw const member1);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::internal_Compare_DerivedGCed_ptr_GCed_ptr_i8_ptr_i8_ptr_DerivedGCed_ptr_ref_GCed_ptr_ref__a4974(
                &raw mut gtest_ar,
                c"member1.Get()".as_ptr(),
                c"member2.Get()".as_ptr(),
                &BasicMember_DerivedGCed_3618::Get(&raw const member1),
                &BasicMember_GCed_50b4::Get(&raw const member2),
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
                        c"../../test/unittests/heap/cppgc/member-unittest.cc".as_ptr(),
                        325,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_12.live(), a_11);
                }
            }
        }
    }
}

pub unsafe fn HeterogeneousConversionTest_Member_WeakMember(heap: *mut Heap) {
    {
        let mut member1 = rt::room!(BasicMember_GCed_990e);
        BasicMember_GCed_990e::ctor(
            &raw mut member1,
            cppgc_MakeGarbageCollected_GCed_AllocationHandle_ref_336_49947(Heap::GetAllocationHandle(heap)),
        );
        let mut member2 = rt::room!(BasicMember_GCed_4afd);
        BasicMember_GCed_4afd::ctor_GCed_13e8(&raw mut member2, &raw const member1);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::internal_Compare_GCed_ptr_GCed_ptr_i8_ptr_i8_ptr_GCed_ptr_ref_GCed_ptr_ref_1415_c7d76(
                &raw mut gtest_ar,
                c"member1.Get()".as_ptr(),
                c"member2.Get()".as_ptr(),
                &BasicMember_GCed_990e::Get(&raw const member1),
                &BasicMember_GCed_4afd::Get(&raw const member2),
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
                        c"../../test/unittests/heap/cppgc/member-unittest.cc".as_ptr(),
                        305,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
            }
        }
    }
    {
        let mut member1 = rt::room!(BasicMember_DerivedGCed_3618);
        BasicMember_DerivedGCed_3618::ctor(
            &raw mut member1,
            cppgc_MakeGarbageCollected_DerivedGCed_AllocationHandle_ref_336_a3195(Heap::GetAllocationHandle(heap)),
        );
        let mut member2 = rt::room!(BasicMember_GCed_4afd);
        BasicMember_GCed_4afd::ctor_DerivedGCed_5ac0(&raw mut member2, &raw const member1);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::internal_Compare_DerivedGCed_ptr_GCed_ptr_i8_ptr_i8_ptr_DerivedGCed_ptr_ref_GCed_ptr_ref__a4974(
                &raw mut gtest_ar,
                c"member1.Get()".as_ptr(),
                c"member2.Get()".as_ptr(),
                &BasicMember_DerivedGCed_3618::Get(&raw const member1),
                &BasicMember_GCed_4afd::Get(&raw const member2),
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
                        c"../../test/unittests/heap/cppgc/member-unittest.cc".as_ptr(),
                        311,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_6.live(), a_5);
                }
            }
        }
    }
    {
        let mut member1 = rt::room!(BasicMember_GCed_990e);
        BasicMember_GCed_990e::ctor(
            &raw mut member1,
            cppgc_MakeGarbageCollected_GCed_AllocationHandle_ref_336_49947(Heap::GetAllocationHandle(heap)),
        );
        let mut member2 = BasicMember_GCed_4afd::new();
        BasicMember_GCed_4afd::op_assign_GCed_4d00(&raw mut member2, &raw const member1);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::internal_Compare_GCed_ptr_GCed_ptr_i8_ptr_i8_ptr_GCed_ptr_ref_GCed_ptr_ref_1415_c7d76(
                &raw mut gtest_ar,
                c"member1.Get()".as_ptr(),
                c"member2.Get()".as_ptr(),
                &BasicMember_GCed_990e::Get(&raw const member1),
                &BasicMember_GCed_4afd::Get(&raw const member2),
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
                        c"../../test/unittests/heap/cppgc/member-unittest.cc".as_ptr(),
                        318,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_9.live(), a_8);
                }
            }
        }
    }
    {
        let mut member1 = rt::room!(BasicMember_DerivedGCed_3618);
        BasicMember_DerivedGCed_3618::ctor(
            &raw mut member1,
            cppgc_MakeGarbageCollected_DerivedGCed_AllocationHandle_ref_336_a3195(Heap::GetAllocationHandle(heap)),
        );
        let mut member2 = BasicMember_GCed_4afd::new();
        BasicMember_GCed_4afd::op_assign_DerivedGCed_a9fa(&raw mut member2, &raw const member1);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::internal_Compare_DerivedGCed_ptr_GCed_ptr_i8_ptr_i8_ptr_DerivedGCed_ptr_ref_GCed_ptr_ref__a4974(
                &raw mut gtest_ar,
                c"member1.Get()".as_ptr(),
                c"member2.Get()".as_ptr(),
                &BasicMember_DerivedGCed_3618::Get(&raw const member1),
                &BasicMember_GCed_4afd::Get(&raw const member2),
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
                        c"../../test/unittests/heap/cppgc/member-unittest.cc".as_ptr(),
                        325,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_12.live(), a_11);
                }
            }
        }
    }
}

pub unsafe fn HeterogeneousConversionTest_UntracedMember_Member(heap: *mut Heap) {
    {
        let mut member1 = rt::room!(BasicMember_GCed_50b4);
        BasicMember_GCed_50b4::ctor(
            &raw mut member1,
            cppgc_MakeGarbageCollected_GCed_AllocationHandle_ref_336_49947(Heap::GetAllocationHandle(heap)),
        );
        let mut member2 = rt::room!(BasicMember_GCed_990e);
        BasicMember_GCed_990e::ctor_GCed_410b(&raw mut member2, &raw const member1);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::internal_Compare_GCed_ptr_GCed_ptr_i8_ptr_i8_ptr_GCed_ptr_ref_GCed_ptr_ref_1415_c7d76(
                &raw mut gtest_ar,
                c"member1.Get()".as_ptr(),
                c"member2.Get()".as_ptr(),
                &BasicMember_GCed_50b4::Get(&raw const member1),
                &BasicMember_GCed_990e::Get(&raw const member2),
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
                        c"../../test/unittests/heap/cppgc/member-unittest.cc".as_ptr(),
                        305,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
            }
        }
    }
    {
        let mut member1 = rt::room!(BasicMember_DerivedGCed_fc00);
        BasicMember_DerivedGCed_fc00::ctor(
            &raw mut member1,
            cppgc_MakeGarbageCollected_DerivedGCed_AllocationHandle_ref_336_a3195(Heap::GetAllocationHandle(heap)),
        );
        let mut member2 = rt::room!(BasicMember_GCed_990e);
        BasicMember_GCed_990e::ctor_DerivedGCed_e113(&raw mut member2, &raw const member1);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::internal_Compare_DerivedGCed_ptr_GCed_ptr_i8_ptr_i8_ptr_DerivedGCed_ptr_ref_GCed_ptr_ref__a4974(
                &raw mut gtest_ar,
                c"member1.Get()".as_ptr(),
                c"member2.Get()".as_ptr(),
                &BasicMember_DerivedGCed_fc00::Get(&raw const member1),
                &BasicMember_GCed_990e::Get(&raw const member2),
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
                        c"../../test/unittests/heap/cppgc/member-unittest.cc".as_ptr(),
                        311,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_6.live(), a_5);
                }
            }
        }
    }
    {
        let mut member1 = rt::room!(BasicMember_GCed_50b4);
        BasicMember_GCed_50b4::ctor(
            &raw mut member1,
            cppgc_MakeGarbageCollected_GCed_AllocationHandle_ref_336_49947(Heap::GetAllocationHandle(heap)),
        );
        let mut member2 = BasicMember_GCed_990e::new();
        BasicMember_GCed_990e::op_assign_GCed_9690(&raw mut member2, &raw const member1);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::internal_Compare_GCed_ptr_GCed_ptr_i8_ptr_i8_ptr_GCed_ptr_ref_GCed_ptr_ref_1415_c7d76(
                &raw mut gtest_ar,
                c"member1.Get()".as_ptr(),
                c"member2.Get()".as_ptr(),
                &BasicMember_GCed_50b4::Get(&raw const member1),
                &BasicMember_GCed_990e::Get(&raw const member2),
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
                        c"../../test/unittests/heap/cppgc/member-unittest.cc".as_ptr(),
                        318,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_9.live(), a_8);
                }
            }
        }
    }
    {
        let mut member1 = rt::room!(BasicMember_DerivedGCed_fc00);
        BasicMember_DerivedGCed_fc00::ctor(
            &raw mut member1,
            cppgc_MakeGarbageCollected_DerivedGCed_AllocationHandle_ref_336_a3195(Heap::GetAllocationHandle(heap)),
        );
        let mut member2 = BasicMember_GCed_990e::new();
        BasicMember_GCed_990e::op_assign_DerivedGCed_4a7f(&raw mut member2, &raw const member1);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::internal_Compare_DerivedGCed_ptr_GCed_ptr_i8_ptr_i8_ptr_DerivedGCed_ptr_ref_GCed_ptr_ref__a4974(
                &raw mut gtest_ar,
                c"member1.Get()".as_ptr(),
                c"member2.Get()".as_ptr(),
                &BasicMember_DerivedGCed_fc00::Get(&raw const member1),
                &BasicMember_GCed_990e::Get(&raw const member2),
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
                        c"../../test/unittests/heap/cppgc/member-unittest.cc".as_ptr(),
                        325,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_12.live(), a_11);
                }
            }
        }
    }
}

pub unsafe fn HeterogeneousConversionTest_UntracedMember_UntracedMember(heap: *mut Heap) {
    {
        let mut member1 = rt::room!(BasicMember_GCed_50b4);
        BasicMember_GCed_50b4::ctor(
            &raw mut member1,
            cppgc_MakeGarbageCollected_GCed_AllocationHandle_ref_336_49947(Heap::GetAllocationHandle(heap)),
        );
        let mut member2 = rt::room!(BasicMember_GCed_50b4);
        BasicMember_GCed_50b4::internal_ctor_BasicMember_GCed_50b4_ref_87ff8(&raw mut member2, &raw const member1);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::internal_Compare_GCed_ptr_GCed_ptr_i8_ptr_i8_ptr_GCed_ptr_ref_GCed_ptr_ref_1415_c7d76(
                &raw mut gtest_ar,
                c"member1.Get()".as_ptr(),
                c"member2.Get()".as_ptr(),
                &BasicMember_GCed_50b4::Get(&raw const member1),
                &BasicMember_GCed_50b4::Get(&raw const member2),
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
                        c"../../test/unittests/heap/cppgc/member-unittest.cc".as_ptr(),
                        305,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
            }
        }
    }
    {
        let mut member1 = rt::room!(BasicMember_DerivedGCed_fc00);
        BasicMember_DerivedGCed_fc00::ctor(
            &raw mut member1,
            cppgc_MakeGarbageCollected_DerivedGCed_AllocationHandle_ref_336_a3195(Heap::GetAllocationHandle(heap)),
        );
        let mut member2 = rt::room!(BasicMember_GCed_50b4);
        BasicMember_GCed_50b4::ctor_DerivedGCed_1d48(&raw mut member2, &raw const member1);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::internal_Compare_DerivedGCed_ptr_GCed_ptr_i8_ptr_i8_ptr_DerivedGCed_ptr_ref_GCed_ptr_ref__a4974(
                &raw mut gtest_ar,
                c"member1.Get()".as_ptr(),
                c"member2.Get()".as_ptr(),
                &BasicMember_DerivedGCed_fc00::Get(&raw const member1),
                &BasicMember_GCed_50b4::Get(&raw const member2),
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
                        c"../../test/unittests/heap/cppgc/member-unittest.cc".as_ptr(),
                        311,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_6.live(), a_5);
                }
            }
        }
    }
    {
        let mut member1 = rt::room!(BasicMember_GCed_50b4);
        BasicMember_GCed_50b4::ctor(
            &raw mut member1,
            cppgc_MakeGarbageCollected_GCed_AllocationHandle_ref_336_49947(Heap::GetAllocationHandle(heap)),
        );
        let mut member2 = BasicMember_GCed_50b4::new();
        BasicMember_GCed_50b4::internal_op_assign_BasicMember_GCed_50b4_ref_9fcd9(&raw mut member2, &raw const member1);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::internal_Compare_GCed_ptr_GCed_ptr_i8_ptr_i8_ptr_GCed_ptr_ref_GCed_ptr_ref_1415_c7d76(
                &raw mut gtest_ar,
                c"member1.Get()".as_ptr(),
                c"member2.Get()".as_ptr(),
                &BasicMember_GCed_50b4::Get(&raw const member1),
                &BasicMember_GCed_50b4::Get(&raw const member2),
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
                        c"../../test/unittests/heap/cppgc/member-unittest.cc".as_ptr(),
                        318,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_9.live(), a_8);
                }
            }
        }
    }
    {
        let mut member1 = rt::room!(BasicMember_DerivedGCed_fc00);
        BasicMember_DerivedGCed_fc00::ctor(
            &raw mut member1,
            cppgc_MakeGarbageCollected_DerivedGCed_AllocationHandle_ref_336_a3195(Heap::GetAllocationHandle(heap)),
        );
        let mut member2 = BasicMember_GCed_50b4::new();
        BasicMember_GCed_50b4::op_assign_DerivedGCed_e5f8(&raw mut member2, &raw const member1);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::internal_Compare_DerivedGCed_ptr_GCed_ptr_i8_ptr_i8_ptr_DerivedGCed_ptr_ref_GCed_ptr_ref__a4974(
                &raw mut gtest_ar,
                c"member1.Get()".as_ptr(),
                c"member2.Get()".as_ptr(),
                &BasicMember_DerivedGCed_fc00::Get(&raw const member1),
                &BasicMember_GCed_50b4::Get(&raw const member2),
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
                        c"../../test/unittests/heap/cppgc/member-unittest.cc".as_ptr(),
                        325,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_12.live(), a_11);
                }
            }
        }
    }
}

pub unsafe fn HeterogeneousConversionTest_UntracedMember_WeakMember(heap: *mut Heap) {
    {
        let mut member1 = rt::room!(BasicMember_GCed_50b4);
        BasicMember_GCed_50b4::ctor(
            &raw mut member1,
            cppgc_MakeGarbageCollected_GCed_AllocationHandle_ref_336_49947(Heap::GetAllocationHandle(heap)),
        );
        let mut member2 = rt::room!(BasicMember_GCed_4afd);
        BasicMember_GCed_4afd::ctor_GCed_7918(&raw mut member2, &raw const member1);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::internal_Compare_GCed_ptr_GCed_ptr_i8_ptr_i8_ptr_GCed_ptr_ref_GCed_ptr_ref_1415_c7d76(
                &raw mut gtest_ar,
                c"member1.Get()".as_ptr(),
                c"member2.Get()".as_ptr(),
                &BasicMember_GCed_50b4::Get(&raw const member1),
                &BasicMember_GCed_4afd::Get(&raw const member2),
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
                        c"../../test/unittests/heap/cppgc/member-unittest.cc".as_ptr(),
                        305,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
            }
        }
    }
    {
        let mut member1 = rt::room!(BasicMember_DerivedGCed_fc00);
        BasicMember_DerivedGCed_fc00::ctor(
            &raw mut member1,
            cppgc_MakeGarbageCollected_DerivedGCed_AllocationHandle_ref_336_a3195(Heap::GetAllocationHandle(heap)),
        );
        let mut member2 = rt::room!(BasicMember_GCed_4afd);
        BasicMember_GCed_4afd::ctor_DerivedGCed_3664(&raw mut member2, &raw const member1);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::internal_Compare_DerivedGCed_ptr_GCed_ptr_i8_ptr_i8_ptr_DerivedGCed_ptr_ref_GCed_ptr_ref__a4974(
                &raw mut gtest_ar,
                c"member1.Get()".as_ptr(),
                c"member2.Get()".as_ptr(),
                &BasicMember_DerivedGCed_fc00::Get(&raw const member1),
                &BasicMember_GCed_4afd::Get(&raw const member2),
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
                        c"../../test/unittests/heap/cppgc/member-unittest.cc".as_ptr(),
                        311,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_6.live(), a_5);
                }
            }
        }
    }
    {
        let mut member1 = rt::room!(BasicMember_GCed_50b4);
        BasicMember_GCed_50b4::ctor(
            &raw mut member1,
            cppgc_MakeGarbageCollected_GCed_AllocationHandle_ref_336_49947(Heap::GetAllocationHandle(heap)),
        );
        let mut member2 = BasicMember_GCed_4afd::new();
        BasicMember_GCed_4afd::op_assign_GCed_7651(&raw mut member2, &raw const member1);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::internal_Compare_GCed_ptr_GCed_ptr_i8_ptr_i8_ptr_GCed_ptr_ref_GCed_ptr_ref_1415_c7d76(
                &raw mut gtest_ar,
                c"member1.Get()".as_ptr(),
                c"member2.Get()".as_ptr(),
                &BasicMember_GCed_50b4::Get(&raw const member1),
                &BasicMember_GCed_4afd::Get(&raw const member2),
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
                        c"../../test/unittests/heap/cppgc/member-unittest.cc".as_ptr(),
                        318,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_9.live(), a_8);
                }
            }
        }
    }
    {
        let mut member1 = rt::room!(BasicMember_DerivedGCed_fc00);
        BasicMember_DerivedGCed_fc00::ctor(
            &raw mut member1,
            cppgc_MakeGarbageCollected_DerivedGCed_AllocationHandle_ref_336_a3195(Heap::GetAllocationHandle(heap)),
        );
        let mut member2 = BasicMember_GCed_4afd::new();
        BasicMember_GCed_4afd::op_assign_DerivedGCed_ab24(&raw mut member2, &raw const member1);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::internal_Compare_DerivedGCed_ptr_GCed_ptr_i8_ptr_i8_ptr_DerivedGCed_ptr_ref_GCed_ptr_ref__a4974(
                &raw mut gtest_ar,
                c"member1.Get()".as_ptr(),
                c"member2.Get()".as_ptr(),
                &BasicMember_DerivedGCed_fc00::Get(&raw const member1),
                &BasicMember_GCed_4afd::Get(&raw const member2),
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
                        c"../../test/unittests/heap/cppgc/member-unittest.cc".as_ptr(),
                        325,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_12.live(), a_11);
                }
            }
        }
    }
}

pub unsafe fn HeterogeneousConversionTest_WeakMember_Member(heap: *mut Heap) {
    {
        let mut member1 = rt::room!(BasicMember_GCed_4afd);
        BasicMember_GCed_4afd::ctor(
            &raw mut member1,
            cppgc_MakeGarbageCollected_GCed_AllocationHandle_ref_336_49947(Heap::GetAllocationHandle(heap)),
        );
        let mut member2 = rt::room!(BasicMember_GCed_990e);
        BasicMember_GCed_990e::ctor_GCed_1b41(&raw mut member2, &raw const member1);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::internal_Compare_GCed_ptr_GCed_ptr_i8_ptr_i8_ptr_GCed_ptr_ref_GCed_ptr_ref_1415_c7d76(
                &raw mut gtest_ar,
                c"member1.Get()".as_ptr(),
                c"member2.Get()".as_ptr(),
                &BasicMember_GCed_4afd::Get(&raw const member1),
                &BasicMember_GCed_990e::Get(&raw const member2),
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
                        c"../../test/unittests/heap/cppgc/member-unittest.cc".as_ptr(),
                        305,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
            }
        }
    }
    {
        let mut member1 = rt::room!(BasicMember_DerivedGCed_b3a2);
        BasicMember_DerivedGCed_b3a2::ctor(
            &raw mut member1,
            cppgc_MakeGarbageCollected_DerivedGCed_AllocationHandle_ref_336_a3195(Heap::GetAllocationHandle(heap)),
        );
        let mut member2 = rt::room!(BasicMember_GCed_990e);
        BasicMember_GCed_990e::ctor_DerivedGCed_bea3(&raw mut member2, &raw const member1);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::internal_Compare_DerivedGCed_ptr_GCed_ptr_i8_ptr_i8_ptr_DerivedGCed_ptr_ref_GCed_ptr_ref__a4974(
                &raw mut gtest_ar,
                c"member1.Get()".as_ptr(),
                c"member2.Get()".as_ptr(),
                &BasicMember_DerivedGCed_b3a2::Get(&raw const member1),
                &BasicMember_GCed_990e::Get(&raw const member2),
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
                        c"../../test/unittests/heap/cppgc/member-unittest.cc".as_ptr(),
                        311,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_6.live(), a_5);
                }
            }
        }
    }
    {
        let mut member1 = rt::room!(BasicMember_GCed_4afd);
        BasicMember_GCed_4afd::ctor(
            &raw mut member1,
            cppgc_MakeGarbageCollected_GCed_AllocationHandle_ref_336_49947(Heap::GetAllocationHandle(heap)),
        );
        let mut member2 = BasicMember_GCed_990e::new();
        BasicMember_GCed_990e::op_assign_GCed_21e0(&raw mut member2, &raw const member1);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::internal_Compare_GCed_ptr_GCed_ptr_i8_ptr_i8_ptr_GCed_ptr_ref_GCed_ptr_ref_1415_c7d76(
                &raw mut gtest_ar,
                c"member1.Get()".as_ptr(),
                c"member2.Get()".as_ptr(),
                &BasicMember_GCed_4afd::Get(&raw const member1),
                &BasicMember_GCed_990e::Get(&raw const member2),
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
                        c"../../test/unittests/heap/cppgc/member-unittest.cc".as_ptr(),
                        318,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_9.live(), a_8);
                }
            }
        }
    }
    {
        let mut member1 = rt::room!(BasicMember_DerivedGCed_b3a2);
        BasicMember_DerivedGCed_b3a2::ctor(
            &raw mut member1,
            cppgc_MakeGarbageCollected_DerivedGCed_AllocationHandle_ref_336_a3195(Heap::GetAllocationHandle(heap)),
        );
        let mut member2 = BasicMember_GCed_990e::new();
        BasicMember_GCed_990e::op_assign_DerivedGCed_7724(&raw mut member2, &raw const member1);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::internal_Compare_DerivedGCed_ptr_GCed_ptr_i8_ptr_i8_ptr_DerivedGCed_ptr_ref_GCed_ptr_ref__a4974(
                &raw mut gtest_ar,
                c"member1.Get()".as_ptr(),
                c"member2.Get()".as_ptr(),
                &BasicMember_DerivedGCed_b3a2::Get(&raw const member1),
                &BasicMember_GCed_990e::Get(&raw const member2),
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
                        c"../../test/unittests/heap/cppgc/member-unittest.cc".as_ptr(),
                        325,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_12.live(), a_11);
                }
            }
        }
    }
}

pub unsafe fn HeterogeneousConversionTest_WeakMember_UntracedMember(heap: *mut Heap) {
    {
        let mut member1 = rt::room!(BasicMember_GCed_4afd);
        BasicMember_GCed_4afd::ctor(
            &raw mut member1,
            cppgc_MakeGarbageCollected_GCed_AllocationHandle_ref_336_49947(Heap::GetAllocationHandle(heap)),
        );
        let mut member2 = rt::room!(BasicMember_GCed_50b4);
        BasicMember_GCed_50b4::ctor_GCed_1a63(&raw mut member2, &raw const member1);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::internal_Compare_GCed_ptr_GCed_ptr_i8_ptr_i8_ptr_GCed_ptr_ref_GCed_ptr_ref_1415_c7d76(
                &raw mut gtest_ar,
                c"member1.Get()".as_ptr(),
                c"member2.Get()".as_ptr(),
                &BasicMember_GCed_4afd::Get(&raw const member1),
                &BasicMember_GCed_50b4::Get(&raw const member2),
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
                        c"../../test/unittests/heap/cppgc/member-unittest.cc".as_ptr(),
                        305,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
            }
        }
    }
    {
        let mut member1 = rt::room!(BasicMember_DerivedGCed_b3a2);
        BasicMember_DerivedGCed_b3a2::ctor(
            &raw mut member1,
            cppgc_MakeGarbageCollected_DerivedGCed_AllocationHandle_ref_336_a3195(Heap::GetAllocationHandle(heap)),
        );
        let mut member2 = rt::room!(BasicMember_GCed_50b4);
        BasicMember_GCed_50b4::ctor_DerivedGCed_d09c(&raw mut member2, &raw const member1);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::internal_Compare_DerivedGCed_ptr_GCed_ptr_i8_ptr_i8_ptr_DerivedGCed_ptr_ref_GCed_ptr_ref__a4974(
                &raw mut gtest_ar,
                c"member1.Get()".as_ptr(),
                c"member2.Get()".as_ptr(),
                &BasicMember_DerivedGCed_b3a2::Get(&raw const member1),
                &BasicMember_GCed_50b4::Get(&raw const member2),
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
                        c"../../test/unittests/heap/cppgc/member-unittest.cc".as_ptr(),
                        311,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_6.live(), a_5);
                }
            }
        }
    }
    {
        let mut member1 = rt::room!(BasicMember_GCed_4afd);
        BasicMember_GCed_4afd::ctor(
            &raw mut member1,
            cppgc_MakeGarbageCollected_GCed_AllocationHandle_ref_336_49947(Heap::GetAllocationHandle(heap)),
        );
        let mut member2 = BasicMember_GCed_50b4::new();
        BasicMember_GCed_50b4::op_assign_GCed_b4c0(&raw mut member2, &raw const member1);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::internal_Compare_GCed_ptr_GCed_ptr_i8_ptr_i8_ptr_GCed_ptr_ref_GCed_ptr_ref_1415_c7d76(
                &raw mut gtest_ar,
                c"member1.Get()".as_ptr(),
                c"member2.Get()".as_ptr(),
                &BasicMember_GCed_4afd::Get(&raw const member1),
                &BasicMember_GCed_50b4::Get(&raw const member2),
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
                        c"../../test/unittests/heap/cppgc/member-unittest.cc".as_ptr(),
                        318,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_9.live(), a_8);
                }
            }
        }
    }
    {
        let mut member1 = rt::room!(BasicMember_DerivedGCed_b3a2);
        BasicMember_DerivedGCed_b3a2::ctor(
            &raw mut member1,
            cppgc_MakeGarbageCollected_DerivedGCed_AllocationHandle_ref_336_a3195(Heap::GetAllocationHandle(heap)),
        );
        let mut member2 = BasicMember_GCed_50b4::new();
        BasicMember_GCed_50b4::op_assign_DerivedGCed_5ac7(&raw mut member2, &raw const member1);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::internal_Compare_DerivedGCed_ptr_GCed_ptr_i8_ptr_i8_ptr_DerivedGCed_ptr_ref_GCed_ptr_ref__a4974(
                &raw mut gtest_ar,
                c"member1.Get()".as_ptr(),
                c"member2.Get()".as_ptr(),
                &BasicMember_DerivedGCed_b3a2::Get(&raw const member1),
                &BasicMember_GCed_50b4::Get(&raw const member2),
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
                        c"../../test/unittests/heap/cppgc/member-unittest.cc".as_ptr(),
                        325,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_12.live(), a_11);
                }
            }
        }
    }
}

pub unsafe fn HeterogeneousConversionTest_WeakMember_WeakMember(heap: *mut Heap) {
    {
        let mut member1 = rt::room!(BasicMember_GCed_4afd);
        BasicMember_GCed_4afd::ctor(
            &raw mut member1,
            cppgc_MakeGarbageCollected_GCed_AllocationHandle_ref_336_49947(Heap::GetAllocationHandle(heap)),
        );
        let mut member2 = rt::room!(BasicMember_GCed_4afd);
        BasicMember_GCed_4afd::internal_ctor_BasicMember_GCed_4afd_ref_1c81e(&raw mut member2, &raw const member1);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::internal_Compare_GCed_ptr_GCed_ptr_i8_ptr_i8_ptr_GCed_ptr_ref_GCed_ptr_ref_1415_c7d76(
                &raw mut gtest_ar,
                c"member1.Get()".as_ptr(),
                c"member2.Get()".as_ptr(),
                &BasicMember_GCed_4afd::Get(&raw const member1),
                &BasicMember_GCed_4afd::Get(&raw const member2),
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
                        c"../../test/unittests/heap/cppgc/member-unittest.cc".as_ptr(),
                        305,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
            }
        }
    }
    {
        let mut member1 = rt::room!(BasicMember_DerivedGCed_b3a2);
        BasicMember_DerivedGCed_b3a2::ctor(
            &raw mut member1,
            cppgc_MakeGarbageCollected_DerivedGCed_AllocationHandle_ref_336_a3195(Heap::GetAllocationHandle(heap)),
        );
        let mut member2 = rt::room!(BasicMember_GCed_4afd);
        BasicMember_GCed_4afd::ctor_DerivedGCed_ecef(&raw mut member2, &raw const member1);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::internal_Compare_DerivedGCed_ptr_GCed_ptr_i8_ptr_i8_ptr_DerivedGCed_ptr_ref_GCed_ptr_ref__a4974(
                &raw mut gtest_ar,
                c"member1.Get()".as_ptr(),
                c"member2.Get()".as_ptr(),
                &BasicMember_DerivedGCed_b3a2::Get(&raw const member1),
                &BasicMember_GCed_4afd::Get(&raw const member2),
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
                        c"../../test/unittests/heap/cppgc/member-unittest.cc".as_ptr(),
                        311,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_6.live(), a_5);
                }
            }
        }
    }
    {
        let mut member1 = rt::room!(BasicMember_GCed_4afd);
        BasicMember_GCed_4afd::ctor(
            &raw mut member1,
            cppgc_MakeGarbageCollected_GCed_AllocationHandle_ref_336_49947(Heap::GetAllocationHandle(heap)),
        );
        let mut member2 = BasicMember_GCed_4afd::new();
        BasicMember_GCed_4afd::internal_op_assign_BasicMember_GCed_4afd_ref_2a42c(&raw mut member2, &raw const member1);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::internal_Compare_GCed_ptr_GCed_ptr_i8_ptr_i8_ptr_GCed_ptr_ref_GCed_ptr_ref_1415_c7d76(
                &raw mut gtest_ar,
                c"member1.Get()".as_ptr(),
                c"member2.Get()".as_ptr(),
                &BasicMember_GCed_4afd::Get(&raw const member1),
                &BasicMember_GCed_4afd::Get(&raw const member2),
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
                        c"../../test/unittests/heap/cppgc/member-unittest.cc".as_ptr(),
                        318,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_9.live(), a_8);
                }
            }
        }
    }
    {
        let mut member1 = rt::room!(BasicMember_DerivedGCed_b3a2);
        BasicMember_DerivedGCed_b3a2::ctor(
            &raw mut member1,
            cppgc_MakeGarbageCollected_DerivedGCed_AllocationHandle_ref_336_a3195(Heap::GetAllocationHandle(heap)),
        );
        let mut member2 = BasicMember_GCed_4afd::new();
        BasicMember_GCed_4afd::op_assign_DerivedGCed_9da9(&raw mut member2, &raw const member1);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::internal_Compare_DerivedGCed_ptr_GCed_ptr_i8_ptr_i8_ptr_DerivedGCed_ptr_ref_GCed_ptr_ref__a4974(
                &raw mut gtest_ar,
                c"member1.Get()".as_ptr(),
                c"member2.Get()".as_ptr(),
                &BasicMember_DerivedGCed_b3a2::Get(&raw const member1),
                &BasicMember_GCed_4afd::Get(&raw const member2),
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
                        c"../../test/unittests/heap/cppgc/member-unittest.cc".as_ptr(),
                        325,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_12.live(), a_11);
                }
            }
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MemberTest_HeterogeneousInterface_Test {
    pub base: MemberTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MemberTest_HeterogeneousInterface_Test_vtable {
    pub destroy: unsafe fn(*mut MemberTest_HeterogeneousInterface_Test),
    pub delete: unsafe fn(*mut MemberTest_HeterogeneousInterface_Test),
    pub SetUp: unsafe fn(*mut MemberTest_HeterogeneousInterface_Test),
    pub TearDown: unsafe fn(*mut MemberTest_HeterogeneousInterface_Test),
    pub TestBody: unsafe fn(*mut MemberTest_HeterogeneousInterface_Test),
    pub Setup: unsafe fn(*mut MemberTest_HeterogeneousInterface_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static MemberTest_HeterogeneousInterface_Test_VTABLE: rt::Const<(
    rt::VTable<MemberTest_HeterogeneousInterface_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: MemberTest_HeterogeneousInterface_Test_vtable {
        destroy: MemberTest_HeterogeneousInterface_Test::dtor,
        delete: |p0| unsafe {
            MemberTest_HeterogeneousInterface_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: MemberTest_HeterogeneousInterface_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl MemberTest_HeterogeneousInterface_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        MemberTest::ctor(this as *mut MemberTest);
        *(this as *mut *const rt::Table) =
            &raw const MemberTest_HeterogeneousInterface_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let heap = TestWithHeap::GetHeap(&raw const (*this).base.base.base);
        HeterogeneousConversionTest_Member_Member(heap);
        HeterogeneousConversionTest_Member_WeakMember(heap);
        HeterogeneousConversionTest_Member_UntracedMember(heap);
        HeterogeneousConversionTest_WeakMember_Member(heap);
        HeterogeneousConversionTest_WeakMember_WeakMember(heap);
        HeterogeneousConversionTest_WeakMember_UntracedMember(heap);
        HeterogeneousConversionTest_UntracedMember_Member(heap);
        HeterogeneousConversionTest_UntracedMember_WeakMember(heap);
        HeterogeneousConversionTest_UntracedMember_UntracedMember(heap);
    }
}

pub static MemberTest_HeterogeneousInterface_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_MemberTest_HeterogeneousInterface_Test_test_info_() {
    *MemberTest_HeterogeneousInterface_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_dcf9);
        string::ctor_0(t_1.p(), c"MemberTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"HeterogeneousInterface".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/heap/cppgc/member-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    329,
                );
                t_2.live()
            },
            GetTypeId_MemberTest(),
            SuiteApiResolver_MemberTest::GetSetUpCaseOrSuite(
                c"../../test/unittests/heap/cppgc/member-unittest.cc".as_ptr(),
                329,
            ),
            SuiteApiResolver_MemberTest::GetTearDownCaseOrSuite(
                c"../../test/unittests/heap/cppgc/member-unittest.cc".as_ptr(),
                329,
            ),
            unique_ptr_dcf9::release({
                *t_4.p() = make_unique_e689();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl MemberTest_HeterogeneousInterface_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { MemberTest::dtor(this as *mut MemberTest); }
}

pub unsafe fn PersistentConversionTest_Member_Persistent(heap: *mut Heap) {
    {
        let mut persistent = rt::room!(internal_BasicPersistent_GCed_StrongPersistentPolicy_57466);
        internal_BasicPersistent_GCed_StrongPersistentPolicy_57466::ctor(
            &raw mut persistent,
            cppgc_MakeGarbageCollected_GCed_AllocationHandle_ref_336_49947(Heap::GetAllocationHandle(heap)),
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_8b1ed.p() }),
        );
        let _persistent = rt::guard(&raw mut persistent);
        let mut member = rt::room!(BasicMember_GCed_990e);
        BasicMember_GCed_990e::ctor_GCed_3172(&raw mut member, &raw const persistent);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::internal_Compare_GCed_ptr_GCed_ptr_i8_ptr_i8_ptr_GCed_ptr_ref_GCed_ptr_ref_1415_c7d76(
                &raw mut gtest_ar,
                c"persistent.Get()".as_ptr(),
                c"member.Get()".as_ptr(),
                &internal_BasicPersistent_GCed_StrongPersistentPolicy_57466::Get(&raw const persistent),
                &BasicMember_GCed_990e::Get(&raw const member),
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
                        c"../../test/unittests/heap/cppgc/member-unittest.cc".as_ptr(),
                        349,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
            }
        }
    }
    {
        let mut persistent = rt::room!(BasicPersistent_DerivedGCed_56c6);
        BasicPersistent_DerivedGCed_56c6::ctor(
            &raw mut persistent,
            cppgc_MakeGarbageCollected_DerivedGCed_AllocationHandle_ref_336_a3195(Heap::GetAllocationHandle(heap)),
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_8d420.p() }),
        );
        let _persistent_2 = rt::guard(&raw mut persistent);
        let mut member = rt::room!(BasicMember_GCed_990e);
        BasicMember_GCed_990e::ctor_DerivedGCed_c06b(&raw mut member, &raw const persistent);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::internal_Compare_DerivedGCed_ptr_GCed_ptr_i8_ptr_i8_ptr_DerivedGCed_ptr_ref_GCed_ptr_ref__a4974(
                &raw mut gtest_ar,
                c"persistent.Get()".as_ptr(),
                c"member.Get()".as_ptr(),
                &BasicPersistent_DerivedGCed_56c6::Get(&raw const persistent),
                &BasicMember_GCed_990e::Get(&raw const member),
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
                        c"../../test/unittests/heap/cppgc/member-unittest.cc".as_ptr(),
                        355,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_6.live(), a_5);
                }
            }
        }
    }
    {
        let mut persistent = rt::room!(internal_BasicPersistent_GCed_StrongPersistentPolicy_57466);
        internal_BasicPersistent_GCed_StrongPersistentPolicy_57466::ctor(
            &raw mut persistent,
            cppgc_MakeGarbageCollected_GCed_AllocationHandle_ref_336_49947(Heap::GetAllocationHandle(heap)),
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_f3945.p() }),
        );
        let _persistent_3 = rt::guard(&raw mut persistent);
        let mut member = BasicMember_GCed_990e::new();
        BasicMember_GCed_990e::op_assign_GCed_36bd(&raw mut member, &raw const persistent);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::internal_Compare_GCed_ptr_GCed_ptr_i8_ptr_i8_ptr_GCed_ptr_ref_GCed_ptr_ref_1415_c7d76(
                &raw mut gtest_ar,
                c"persistent.Get()".as_ptr(),
                c"member.Get()".as_ptr(),
                &internal_BasicPersistent_GCed_StrongPersistentPolicy_57466::Get(&raw const persistent),
                &BasicMember_GCed_990e::Get(&raw const member),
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
                        c"../../test/unittests/heap/cppgc/member-unittest.cc".as_ptr(),
                        362,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_9.live(), a_8);
                }
            }
        }
    }
    {
        let mut persistent = rt::room!(BasicPersistent_DerivedGCed_56c6);
        BasicPersistent_DerivedGCed_56c6::ctor(
            &raw mut persistent,
            cppgc_MakeGarbageCollected_DerivedGCed_AllocationHandle_ref_336_a3195(Heap::GetAllocationHandle(heap)),
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_21897.p() }),
        );
        let _persistent_4 = rt::guard(&raw mut persistent);
        let mut member = BasicMember_GCed_990e::new();
        BasicMember_GCed_990e::op_assign_DerivedGCed_fbd0(&raw mut member, &raw const persistent);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::internal_Compare_DerivedGCed_ptr_GCed_ptr_i8_ptr_i8_ptr_DerivedGCed_ptr_ref_GCed_ptr_ref__a4974(
                &raw mut gtest_ar,
                c"persistent.Get()".as_ptr(),
                c"member.Get()".as_ptr(),
                &BasicPersistent_DerivedGCed_56c6::Get(&raw const persistent),
                &BasicMember_GCed_990e::Get(&raw const member),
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
                        c"../../test/unittests/heap/cppgc/member-unittest.cc".as_ptr(),
                        369,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_12.live(), a_11);
                }
            }
        }
    }
}

pub unsafe fn PersistentConversionTest_Member_WeakPersistent(heap: *mut Heap) {
    {
        let mut persistent = rt::room!(internal_BasicPersistent_GCed_WeakPersistentPolicy_aa0c8);
        internal_BasicPersistent_GCed_WeakPersistentPolicy_aa0c8::ctor(
            &raw mut persistent,
            cppgc_MakeGarbageCollected_GCed_AllocationHandle_ref_336_49947(Heap::GetAllocationHandle(heap)),
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_21d0c.p() }),
        );
        let _persistent = rt::guard(&raw mut persistent);
        let mut member = rt::room!(BasicMember_GCed_990e);
        BasicMember_GCed_990e::ctor_GCed_9c87(&raw mut member, &raw const persistent);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::internal_Compare_GCed_ptr_GCed_ptr_i8_ptr_i8_ptr_GCed_ptr_ref_GCed_ptr_ref_1415_c7d76(
                &raw mut gtest_ar,
                c"persistent.Get()".as_ptr(),
                c"member.Get()".as_ptr(),
                &internal_BasicPersistent_GCed_WeakPersistentPolicy_aa0c8::Get(&raw const persistent),
                &BasicMember_GCed_990e::Get(&raw const member),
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
                        c"../../test/unittests/heap/cppgc/member-unittest.cc".as_ptr(),
                        349,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
            }
        }
    }
    {
        let mut persistent = rt::room!(internal_BasicPersistent_DerivedGCed_WeakPersistentPolicy_63f23);
        internal_BasicPersistent_DerivedGCed_WeakPersistentPolicy_63f23::ctor(
            &raw mut persistent,
            cppgc_MakeGarbageCollected_DerivedGCed_AllocationHandle_ref_336_a3195(Heap::GetAllocationHandle(heap)),
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_1b26d.p() }),
        );
        let _persistent_2 = rt::guard(&raw mut persistent);
        let mut member = rt::room!(BasicMember_GCed_990e);
        BasicMember_GCed_990e::ctor_DerivedGCed_a798(&raw mut member, &raw const persistent);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::internal_Compare_DerivedGCed_ptr_GCed_ptr_i8_ptr_i8_ptr_DerivedGCed_ptr_ref_GCed_ptr_ref__a4974(
                &raw mut gtest_ar,
                c"persistent.Get()".as_ptr(),
                c"member.Get()".as_ptr(),
                &internal_BasicPersistent_DerivedGCed_WeakPersistentPolicy_63f23::Get(&raw const persistent),
                &BasicMember_GCed_990e::Get(&raw const member),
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
                        c"../../test/unittests/heap/cppgc/member-unittest.cc".as_ptr(),
                        355,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_6.live(), a_5);
                }
            }
        }
    }
    {
        let mut persistent = rt::room!(internal_BasicPersistent_GCed_WeakPersistentPolicy_aa0c8);
        internal_BasicPersistent_GCed_WeakPersistentPolicy_aa0c8::ctor(
            &raw mut persistent,
            cppgc_MakeGarbageCollected_GCed_AllocationHandle_ref_336_49947(Heap::GetAllocationHandle(heap)),
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_fd12f.p() }),
        );
        let _persistent_3 = rt::guard(&raw mut persistent);
        let mut member = BasicMember_GCed_990e::new();
        BasicMember_GCed_990e::op_assign_GCed_8b87(&raw mut member, &raw const persistent);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::internal_Compare_GCed_ptr_GCed_ptr_i8_ptr_i8_ptr_GCed_ptr_ref_GCed_ptr_ref_1415_c7d76(
                &raw mut gtest_ar,
                c"persistent.Get()".as_ptr(),
                c"member.Get()".as_ptr(),
                &internal_BasicPersistent_GCed_WeakPersistentPolicy_aa0c8::Get(&raw const persistent),
                &BasicMember_GCed_990e::Get(&raw const member),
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
                        c"../../test/unittests/heap/cppgc/member-unittest.cc".as_ptr(),
                        362,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_9.live(), a_8);
                }
            }
        }
    }
    {
        let mut persistent = rt::room!(internal_BasicPersistent_DerivedGCed_WeakPersistentPolicy_63f23);
        internal_BasicPersistent_DerivedGCed_WeakPersistentPolicy_63f23::ctor(
            &raw mut persistent,
            cppgc_MakeGarbageCollected_DerivedGCed_AllocationHandle_ref_336_a3195(Heap::GetAllocationHandle(heap)),
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_b4d6a.p() }),
        );
        let _persistent_4 = rt::guard(&raw mut persistent);
        let mut member = BasicMember_GCed_990e::new();
        BasicMember_GCed_990e::op_assign_DerivedGCed_3a97(&raw mut member, &raw const persistent);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::internal_Compare_DerivedGCed_ptr_GCed_ptr_i8_ptr_i8_ptr_DerivedGCed_ptr_ref_GCed_ptr_ref__a4974(
                &raw mut gtest_ar,
                c"persistent.Get()".as_ptr(),
                c"member.Get()".as_ptr(),
                &internal_BasicPersistent_DerivedGCed_WeakPersistentPolicy_63f23::Get(&raw const persistent),
                &BasicMember_GCed_990e::Get(&raw const member),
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
                        c"../../test/unittests/heap/cppgc/member-unittest.cc".as_ptr(),
                        369,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_12.live(), a_11);
                }
            }
        }
    }
}

pub unsafe fn PersistentConversionTest_UntracedMember_Persistent(heap: *mut Heap) {
    {
        let mut persistent = rt::room!(internal_BasicPersistent_GCed_StrongPersistentPolicy_57466);
        internal_BasicPersistent_GCed_StrongPersistentPolicy_57466::ctor(
            &raw mut persistent,
            cppgc_MakeGarbageCollected_GCed_AllocationHandle_ref_336_49947(Heap::GetAllocationHandle(heap)),
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_99575.p() }),
        );
        let _persistent = rt::guard(&raw mut persistent);
        let mut member = rt::room!(BasicMember_GCed_50b4);
        BasicMember_GCed_50b4::ctor_GCed_8e59(&raw mut member, &raw const persistent);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::internal_Compare_GCed_ptr_GCed_ptr_i8_ptr_i8_ptr_GCed_ptr_ref_GCed_ptr_ref_1415_c7d76(
                &raw mut gtest_ar,
                c"persistent.Get()".as_ptr(),
                c"member.Get()".as_ptr(),
                &internal_BasicPersistent_GCed_StrongPersistentPolicy_57466::Get(&raw const persistent),
                &BasicMember_GCed_50b4::Get(&raw const member),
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
                        c"../../test/unittests/heap/cppgc/member-unittest.cc".as_ptr(),
                        349,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
            }
        }
    }
    {
        let mut persistent = rt::room!(BasicPersistent_DerivedGCed_56c6);
        BasicPersistent_DerivedGCed_56c6::ctor(
            &raw mut persistent,
            cppgc_MakeGarbageCollected_DerivedGCed_AllocationHandle_ref_336_a3195(Heap::GetAllocationHandle(heap)),
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_dd049.p() }),
        );
        let _persistent_2 = rt::guard(&raw mut persistent);
        let mut member = rt::room!(BasicMember_GCed_50b4);
        BasicMember_GCed_50b4::ctor_DerivedGCed_1875(&raw mut member, &raw const persistent);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::internal_Compare_DerivedGCed_ptr_GCed_ptr_i8_ptr_i8_ptr_DerivedGCed_ptr_ref_GCed_ptr_ref__a4974(
                &raw mut gtest_ar,
                c"persistent.Get()".as_ptr(),
                c"member.Get()".as_ptr(),
                &BasicPersistent_DerivedGCed_56c6::Get(&raw const persistent),
                &BasicMember_GCed_50b4::Get(&raw const member),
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
                        c"../../test/unittests/heap/cppgc/member-unittest.cc".as_ptr(),
                        355,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_6.live(), a_5);
                }
            }
        }
    }
    {
        let mut persistent = rt::room!(internal_BasicPersistent_GCed_StrongPersistentPolicy_57466);
        internal_BasicPersistent_GCed_StrongPersistentPolicy_57466::ctor(
            &raw mut persistent,
            cppgc_MakeGarbageCollected_GCed_AllocationHandle_ref_336_49947(Heap::GetAllocationHandle(heap)),
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_d5091.p() }),
        );
        let _persistent_3 = rt::guard(&raw mut persistent);
        let mut member = BasicMember_GCed_50b4::new();
        BasicMember_GCed_50b4::op_assign_GCed_8d59(&raw mut member, &raw const persistent);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::internal_Compare_GCed_ptr_GCed_ptr_i8_ptr_i8_ptr_GCed_ptr_ref_GCed_ptr_ref_1415_c7d76(
                &raw mut gtest_ar,
                c"persistent.Get()".as_ptr(),
                c"member.Get()".as_ptr(),
                &internal_BasicPersistent_GCed_StrongPersistentPolicy_57466::Get(&raw const persistent),
                &BasicMember_GCed_50b4::Get(&raw const member),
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
                        c"../../test/unittests/heap/cppgc/member-unittest.cc".as_ptr(),
                        362,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_9.live(), a_8);
                }
            }
        }
    }
    {
        let mut persistent = rt::room!(BasicPersistent_DerivedGCed_56c6);
        BasicPersistent_DerivedGCed_56c6::ctor(
            &raw mut persistent,
            cppgc_MakeGarbageCollected_DerivedGCed_AllocationHandle_ref_336_a3195(Heap::GetAllocationHandle(heap)),
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_dde0f.p() }),
        );
        let _persistent_4 = rt::guard(&raw mut persistent);
        let mut member = BasicMember_GCed_50b4::new();
        BasicMember_GCed_50b4::op_assign_DerivedGCed_7aed(&raw mut member, &raw const persistent);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::internal_Compare_DerivedGCed_ptr_GCed_ptr_i8_ptr_i8_ptr_DerivedGCed_ptr_ref_GCed_ptr_ref__a4974(
                &raw mut gtest_ar,
                c"persistent.Get()".as_ptr(),
                c"member.Get()".as_ptr(),
                &BasicPersistent_DerivedGCed_56c6::Get(&raw const persistent),
                &BasicMember_GCed_50b4::Get(&raw const member),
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
                        c"../../test/unittests/heap/cppgc/member-unittest.cc".as_ptr(),
                        369,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_12.live(), a_11);
                }
            }
        }
    }
}

pub unsafe fn PersistentConversionTest_UntracedMember_WeakPersistent(heap: *mut Heap) {
    {
        let mut persistent = rt::room!(internal_BasicPersistent_GCed_WeakPersistentPolicy_aa0c8);
        internal_BasicPersistent_GCed_WeakPersistentPolicy_aa0c8::ctor(
            &raw mut persistent,
            cppgc_MakeGarbageCollected_GCed_AllocationHandle_ref_336_49947(Heap::GetAllocationHandle(heap)),
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_6f01b.p() }),
        );
        let _persistent = rt::guard(&raw mut persistent);
        let mut member = rt::room!(BasicMember_GCed_50b4);
        BasicMember_GCed_50b4::ctor_GCed_2721(&raw mut member, &raw const persistent);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::internal_Compare_GCed_ptr_GCed_ptr_i8_ptr_i8_ptr_GCed_ptr_ref_GCed_ptr_ref_1415_c7d76(
                &raw mut gtest_ar,
                c"persistent.Get()".as_ptr(),
                c"member.Get()".as_ptr(),
                &internal_BasicPersistent_GCed_WeakPersistentPolicy_aa0c8::Get(&raw const persistent),
                &BasicMember_GCed_50b4::Get(&raw const member),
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
                        c"../../test/unittests/heap/cppgc/member-unittest.cc".as_ptr(),
                        349,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
            }
        }
    }
    {
        let mut persistent = rt::room!(internal_BasicPersistent_DerivedGCed_WeakPersistentPolicy_63f23);
        internal_BasicPersistent_DerivedGCed_WeakPersistentPolicy_63f23::ctor(
            &raw mut persistent,
            cppgc_MakeGarbageCollected_DerivedGCed_AllocationHandle_ref_336_a3195(Heap::GetAllocationHandle(heap)),
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_d53c8.p() }),
        );
        let _persistent_2 = rt::guard(&raw mut persistent);
        let mut member = rt::room!(BasicMember_GCed_50b4);
        BasicMember_GCed_50b4::ctor_DerivedGCed_c0de(&raw mut member, &raw const persistent);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::internal_Compare_DerivedGCed_ptr_GCed_ptr_i8_ptr_i8_ptr_DerivedGCed_ptr_ref_GCed_ptr_ref__a4974(
                &raw mut gtest_ar,
                c"persistent.Get()".as_ptr(),
                c"member.Get()".as_ptr(),
                &internal_BasicPersistent_DerivedGCed_WeakPersistentPolicy_63f23::Get(&raw const persistent),
                &BasicMember_GCed_50b4::Get(&raw const member),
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
                        c"../../test/unittests/heap/cppgc/member-unittest.cc".as_ptr(),
                        355,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_6.live(), a_5);
                }
            }
        }
    }
    {
        let mut persistent = rt::room!(internal_BasicPersistent_GCed_WeakPersistentPolicy_aa0c8);
        internal_BasicPersistent_GCed_WeakPersistentPolicy_aa0c8::ctor(
            &raw mut persistent,
            cppgc_MakeGarbageCollected_GCed_AllocationHandle_ref_336_49947(Heap::GetAllocationHandle(heap)),
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_a0f13.p() }),
        );
        let _persistent_3 = rt::guard(&raw mut persistent);
        let mut member = BasicMember_GCed_50b4::new();
        BasicMember_GCed_50b4::op_assign_GCed_ae9c(&raw mut member, &raw const persistent);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::internal_Compare_GCed_ptr_GCed_ptr_i8_ptr_i8_ptr_GCed_ptr_ref_GCed_ptr_ref_1415_c7d76(
                &raw mut gtest_ar,
                c"persistent.Get()".as_ptr(),
                c"member.Get()".as_ptr(),
                &internal_BasicPersistent_GCed_WeakPersistentPolicy_aa0c8::Get(&raw const persistent),
                &BasicMember_GCed_50b4::Get(&raw const member),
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
                        c"../../test/unittests/heap/cppgc/member-unittest.cc".as_ptr(),
                        362,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_9.live(), a_8);
                }
            }
        }
    }
    {
        let mut persistent = rt::room!(internal_BasicPersistent_DerivedGCed_WeakPersistentPolicy_63f23);
        internal_BasicPersistent_DerivedGCed_WeakPersistentPolicy_63f23::ctor(
            &raw mut persistent,
            cppgc_MakeGarbageCollected_DerivedGCed_AllocationHandle_ref_336_a3195(Heap::GetAllocationHandle(heap)),
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_75859.p() }),
        );
        let _persistent_4 = rt::guard(&raw mut persistent);
        let mut member = BasicMember_GCed_50b4::new();
        BasicMember_GCed_50b4::op_assign_DerivedGCed_49d3(&raw mut member, &raw const persistent);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::internal_Compare_DerivedGCed_ptr_GCed_ptr_i8_ptr_i8_ptr_DerivedGCed_ptr_ref_GCed_ptr_ref__a4974(
                &raw mut gtest_ar,
                c"persistent.Get()".as_ptr(),
                c"member.Get()".as_ptr(),
                &internal_BasicPersistent_DerivedGCed_WeakPersistentPolicy_63f23::Get(&raw const persistent),
                &BasicMember_GCed_50b4::Get(&raw const member),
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
                        c"../../test/unittests/heap/cppgc/member-unittest.cc".as_ptr(),
                        369,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_12.live(), a_11);
                }
            }
        }
    }
}

pub unsafe fn PersistentConversionTest_WeakMember_Persistent(heap: *mut Heap) {
    {
        let mut persistent = rt::room!(internal_BasicPersistent_GCed_StrongPersistentPolicy_57466);
        internal_BasicPersistent_GCed_StrongPersistentPolicy_57466::ctor(
            &raw mut persistent,
            cppgc_MakeGarbageCollected_GCed_AllocationHandle_ref_336_49947(Heap::GetAllocationHandle(heap)),
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_78a24.p() }),
        );
        let _persistent = rt::guard(&raw mut persistent);
        let mut member = rt::room!(BasicMember_GCed_4afd);
        BasicMember_GCed_4afd::ctor_GCed_ffe6(&raw mut member, &raw const persistent);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::internal_Compare_GCed_ptr_GCed_ptr_i8_ptr_i8_ptr_GCed_ptr_ref_GCed_ptr_ref_1415_c7d76(
                &raw mut gtest_ar,
                c"persistent.Get()".as_ptr(),
                c"member.Get()".as_ptr(),
                &internal_BasicPersistent_GCed_StrongPersistentPolicy_57466::Get(&raw const persistent),
                &BasicMember_GCed_4afd::Get(&raw const member),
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
                        c"../../test/unittests/heap/cppgc/member-unittest.cc".as_ptr(),
                        349,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
            }
        }
    }
    {
        let mut persistent = rt::room!(BasicPersistent_DerivedGCed_56c6);
        BasicPersistent_DerivedGCed_56c6::ctor(
            &raw mut persistent,
            cppgc_MakeGarbageCollected_DerivedGCed_AllocationHandle_ref_336_a3195(Heap::GetAllocationHandle(heap)),
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_7c814.p() }),
        );
        let _persistent_2 = rt::guard(&raw mut persistent);
        let mut member = rt::room!(BasicMember_GCed_4afd);
        BasicMember_GCed_4afd::ctor_DerivedGCed_2991(&raw mut member, &raw const persistent);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::internal_Compare_DerivedGCed_ptr_GCed_ptr_i8_ptr_i8_ptr_DerivedGCed_ptr_ref_GCed_ptr_ref__a4974(
                &raw mut gtest_ar,
                c"persistent.Get()".as_ptr(),
                c"member.Get()".as_ptr(),
                &BasicPersistent_DerivedGCed_56c6::Get(&raw const persistent),
                &BasicMember_GCed_4afd::Get(&raw const member),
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
                        c"../../test/unittests/heap/cppgc/member-unittest.cc".as_ptr(),
                        355,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_6.live(), a_5);
                }
            }
        }
    }
    {
        let mut persistent = rt::room!(internal_BasicPersistent_GCed_StrongPersistentPolicy_57466);
        internal_BasicPersistent_GCed_StrongPersistentPolicy_57466::ctor(
            &raw mut persistent,
            cppgc_MakeGarbageCollected_GCed_AllocationHandle_ref_336_49947(Heap::GetAllocationHandle(heap)),
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_6740c.p() }),
        );
        let _persistent_3 = rt::guard(&raw mut persistent);
        let mut member = BasicMember_GCed_4afd::new();
        BasicMember_GCed_4afd::op_assign_GCed_78c6(&raw mut member, &raw const persistent);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::internal_Compare_GCed_ptr_GCed_ptr_i8_ptr_i8_ptr_GCed_ptr_ref_GCed_ptr_ref_1415_c7d76(
                &raw mut gtest_ar,
                c"persistent.Get()".as_ptr(),
                c"member.Get()".as_ptr(),
                &internal_BasicPersistent_GCed_StrongPersistentPolicy_57466::Get(&raw const persistent),
                &BasicMember_GCed_4afd::Get(&raw const member),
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
                        c"../../test/unittests/heap/cppgc/member-unittest.cc".as_ptr(),
                        362,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_9.live(), a_8);
                }
            }
        }
    }
    {
        let mut persistent = rt::room!(BasicPersistent_DerivedGCed_56c6);
        BasicPersistent_DerivedGCed_56c6::ctor(
            &raw mut persistent,
            cppgc_MakeGarbageCollected_DerivedGCed_AllocationHandle_ref_336_a3195(Heap::GetAllocationHandle(heap)),
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_d055d.p() }),
        );
        let _persistent_4 = rt::guard(&raw mut persistent);
        let mut member = BasicMember_GCed_4afd::new();
        BasicMember_GCed_4afd::op_assign_DerivedGCed_47c7(&raw mut member, &raw const persistent);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::internal_Compare_DerivedGCed_ptr_GCed_ptr_i8_ptr_i8_ptr_DerivedGCed_ptr_ref_GCed_ptr_ref__a4974(
                &raw mut gtest_ar,
                c"persistent.Get()".as_ptr(),
                c"member.Get()".as_ptr(),
                &BasicPersistent_DerivedGCed_56c6::Get(&raw const persistent),
                &BasicMember_GCed_4afd::Get(&raw const member),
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
                        c"../../test/unittests/heap/cppgc/member-unittest.cc".as_ptr(),
                        369,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_12.live(), a_11);
                }
            }
        }
    }
}

pub unsafe fn PersistentConversionTest_WeakMember_WeakPersistent(heap: *mut Heap) {
    {
        let mut persistent = rt::room!(internal_BasicPersistent_GCed_WeakPersistentPolicy_aa0c8);
        internal_BasicPersistent_GCed_WeakPersistentPolicy_aa0c8::ctor(
            &raw mut persistent,
            cppgc_MakeGarbageCollected_GCed_AllocationHandle_ref_336_49947(Heap::GetAllocationHandle(heap)),
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_c4f3f.p() }),
        );
        let _persistent = rt::guard(&raw mut persistent);
        let mut member = rt::room!(BasicMember_GCed_4afd);
        BasicMember_GCed_4afd::ctor_GCed_6424(&raw mut member, &raw const persistent);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::internal_Compare_GCed_ptr_GCed_ptr_i8_ptr_i8_ptr_GCed_ptr_ref_GCed_ptr_ref_1415_c7d76(
                &raw mut gtest_ar,
                c"persistent.Get()".as_ptr(),
                c"member.Get()".as_ptr(),
                &internal_BasicPersistent_GCed_WeakPersistentPolicy_aa0c8::Get(&raw const persistent),
                &BasicMember_GCed_4afd::Get(&raw const member),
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
                        c"../../test/unittests/heap/cppgc/member-unittest.cc".as_ptr(),
                        349,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
            }
        }
    }
    {
        let mut persistent = rt::room!(internal_BasicPersistent_DerivedGCed_WeakPersistentPolicy_63f23);
        internal_BasicPersistent_DerivedGCed_WeakPersistentPolicy_63f23::ctor(
            &raw mut persistent,
            cppgc_MakeGarbageCollected_DerivedGCed_AllocationHandle_ref_336_a3195(Heap::GetAllocationHandle(heap)),
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_d26ab.p() }),
        );
        let _persistent_2 = rt::guard(&raw mut persistent);
        let mut member = rt::room!(BasicMember_GCed_4afd);
        BasicMember_GCed_4afd::ctor_DerivedGCed_51b3(&raw mut member, &raw const persistent);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::internal_Compare_DerivedGCed_ptr_GCed_ptr_i8_ptr_i8_ptr_DerivedGCed_ptr_ref_GCed_ptr_ref__a4974(
                &raw mut gtest_ar,
                c"persistent.Get()".as_ptr(),
                c"member.Get()".as_ptr(),
                &internal_BasicPersistent_DerivedGCed_WeakPersistentPolicy_63f23::Get(&raw const persistent),
                &BasicMember_GCed_4afd::Get(&raw const member),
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
                        c"../../test/unittests/heap/cppgc/member-unittest.cc".as_ptr(),
                        355,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_6.live(), a_5);
                }
            }
        }
    }
    {
        let mut persistent = rt::room!(internal_BasicPersistent_GCed_WeakPersistentPolicy_aa0c8);
        internal_BasicPersistent_GCed_WeakPersistentPolicy_aa0c8::ctor(
            &raw mut persistent,
            cppgc_MakeGarbageCollected_GCed_AllocationHandle_ref_336_49947(Heap::GetAllocationHandle(heap)),
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_889e1.p() }),
        );
        let _persistent_3 = rt::guard(&raw mut persistent);
        let mut member = BasicMember_GCed_4afd::new();
        BasicMember_GCed_4afd::op_assign_GCed_98d2(&raw mut member, &raw const persistent);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::internal_Compare_GCed_ptr_GCed_ptr_i8_ptr_i8_ptr_GCed_ptr_ref_GCed_ptr_ref_1415_c7d76(
                &raw mut gtest_ar,
                c"persistent.Get()".as_ptr(),
                c"member.Get()".as_ptr(),
                &internal_BasicPersistent_GCed_WeakPersistentPolicy_aa0c8::Get(&raw const persistent),
                &BasicMember_GCed_4afd::Get(&raw const member),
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
                        c"../../test/unittests/heap/cppgc/member-unittest.cc".as_ptr(),
                        362,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_9.live(), a_8);
                }
            }
        }
    }
    {
        let mut persistent = rt::room!(internal_BasicPersistent_DerivedGCed_WeakPersistentPolicy_63f23);
        internal_BasicPersistent_DerivedGCed_WeakPersistentPolicy_63f23::ctor(
            &raw mut persistent,
            cppgc_MakeGarbageCollected_DerivedGCed_AllocationHandle_ref_336_a3195(Heap::GetAllocationHandle(heap)),
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_dc662.p() }),
        );
        let _persistent_4 = rt::guard(&raw mut persistent);
        let mut member = BasicMember_GCed_4afd::new();
        BasicMember_GCed_4afd::op_assign_DerivedGCed_92ba(&raw mut member, &raw const persistent);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::internal_Compare_DerivedGCed_ptr_GCed_ptr_i8_ptr_i8_ptr_DerivedGCed_ptr_ref_GCed_ptr_ref__a4974(
                &raw mut gtest_ar,
                c"persistent.Get()".as_ptr(),
                c"member.Get()".as_ptr(),
                &internal_BasicPersistent_DerivedGCed_WeakPersistentPolicy_63f23::Get(&raw const persistent),
                &BasicMember_GCed_4afd::Get(&raw const member),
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
                        c"../../test/unittests/heap/cppgc/member-unittest.cc".as_ptr(),
                        369,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_12.live(), a_11);
                }
            }
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MemberTest_PersistentConversion_Test {
    pub base: MemberTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MemberTest_PersistentConversion_Test_vtable {
    pub destroy: unsafe fn(*mut MemberTest_PersistentConversion_Test),
    pub delete: unsafe fn(*mut MemberTest_PersistentConversion_Test),
    pub SetUp: unsafe fn(*mut MemberTest_PersistentConversion_Test),
    pub TearDown: unsafe fn(*mut MemberTest_PersistentConversion_Test),
    pub TestBody: unsafe fn(*mut MemberTest_PersistentConversion_Test),
    pub Setup: unsafe fn(*mut MemberTest_PersistentConversion_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static MemberTest_PersistentConversion_Test_VTABLE: rt::Const<(
    rt::VTable<MemberTest_PersistentConversion_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: MemberTest_PersistentConversion_Test_vtable {
        destroy: MemberTest_PersistentConversion_Test::dtor,
        delete: |p0| unsafe {
            MemberTest_PersistentConversion_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: MemberTest_PersistentConversion_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl MemberTest_PersistentConversion_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        MemberTest::ctor(this as *mut MemberTest);
        *(this as *mut *const rt::Table) =
            &raw const MemberTest_PersistentConversion_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let heap = TestWithHeap::GetHeap(&raw const (*this).base.base.base);
        PersistentConversionTest_Member_Persistent(heap);
        PersistentConversionTest_Member_WeakPersistent(heap);
        PersistentConversionTest_WeakMember_Persistent(heap);
        PersistentConversionTest_WeakMember_WeakPersistent(heap);
        PersistentConversionTest_UntracedMember_Persistent(heap);
        PersistentConversionTest_UntracedMember_WeakPersistent(heap);
    }
}

pub static MemberTest_PersistentConversion_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_MemberTest_PersistentConversion_Test_test_info_() {
    *MemberTest_PersistentConversion_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, __Cr_unique_ptr_fccc_e7985fff2d8ffccc);
        string::ctor_0(t_1.p(), c"MemberTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"PersistentConversion".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/heap/cppgc/member-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    373,
                );
                t_2.live()
            },
            GetTypeId_MemberTest(),
            SuiteApiResolver_MemberTest::GetSetUpCaseOrSuite(
                c"../../test/unittests/heap/cppgc/member-unittest.cc".as_ptr(),
                373,
            ),
            SuiteApiResolver_MemberTest::GetTearDownCaseOrSuite(
                c"../../test/unittests/heap/cppgc/member-unittest.cc".as_ptr(),
                373,
            ),
            __Cr_unique_ptr_fccc_e7985fff2d8ffccc::release({
                *t_4.p() = make_unique_1fd1();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl MemberTest_PersistentConversion_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { MemberTest::dtor(this as *mut MemberTest); }
}

pub unsafe fn EqualityTest_Member_Member(heap: *mut Heap) {
    {
        let gced = cppgc_MakeGarbageCollected_GCed_AllocationHandle_ref_336_49947(Heap::GetAllocationHandle(heap));
        let mut member1 = rt::room!(BasicMember_GCed_990e);
        BasicMember_GCed_990e::ctor(&raw mut member1, gced);
        let mut member2 = rt::room!(BasicMember_GCed_990e);
        BasicMember_GCed_990e::ctor(&raw mut member2, gced);
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(op_eq_GCed_83f0(&raw const member1, &raw const member2)),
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
                            __data_: c"../../test/unittests/heap/cppgc/member-unittest.cc".as_ptr(),
                            __size_: 50,
                        },
                        390,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_4.p(),
                                &raw const gtest_are_.assertion_result,
                                c"member1 == member2".as_ptr(),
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
                assertion_result: AssertionResult::new_bool_0(op_eq_GCed_0eb9(&raw const member1, gced)),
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
                            __data_: c"../../test/unittests/heap/cppgc/member-unittest.cc".as_ptr(),
                            __size_: 50,
                        },
                        391,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_8.p(),
                                &raw const gtest_are_.assertion_result,
                                c"member1 == gced".as_ptr(),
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
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(op_eq_GCed_0eb9(&raw const member2, gced)),
                expected_result: true,
            };
            let _gtest_are__3 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_9, Message);
                    rt::temp!(t_12, string);
                    rt::temp!(t_11, AssertHelper);
                    Message::ctor(t_9.p());
                    let a_10 = t_9.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_11.p(),
                        TestPartResult::kNonFatalFailure,
                        string_view {
                            __data_: c"../../test/unittests/heap/cppgc/member-unittest.cc".as_ptr(),
                            __size_: 50,
                        },
                        392,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_12.p(),
                                &raw const gtest_are_.assertion_result,
                                c"member2 == gced".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_12.live()
                        }),
                    );
                    AssertHelper::op_assign(t_11.live(), a_10);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(op_ne_GCed_1ce4(&raw const member1, &raw const member2)),
                expected_result: false,
            };
            let _gtest_are__4 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_13, Message);
                    rt::temp!(t_16, string);
                    rt::temp!(t_15, AssertHelper);
                    Message::ctor(t_13.p());
                    let a_14 = t_13.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_15.p(),
                        TestPartResult::kNonFatalFailure,
                        string_view {
                            __data_: c"../../test/unittests/heap/cppgc/member-unittest.cc".as_ptr(),
                            __size_: 50,
                        },
                        393,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_16.p(),
                                &raw const gtest_are_.assertion_result,
                                c"member1 != member2".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_16.live()
                        }),
                    );
                    AssertHelper::op_assign(t_15.live(), a_14);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(op_ne_GCed_5a35(&raw const member1, gced)),
                expected_result: false,
            };
            let _gtest_are__5 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_17, Message);
                    rt::temp!(t_20, string);
                    rt::temp!(t_19, AssertHelper);
                    Message::ctor(t_17.p());
                    let a_18 = t_17.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_19.p(),
                        TestPartResult::kNonFatalFailure,
                        string_view {
                            __data_: c"../../test/unittests/heap/cppgc/member-unittest.cc".as_ptr(),
                            __size_: 50,
                        },
                        394,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_20.p(),
                                &raw const gtest_are_.assertion_result,
                                c"member1 != gced".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_20.live()
                        }),
                    );
                    AssertHelper::op_assign(t_19.live(), a_18);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(op_ne_GCed_5a35(&raw const member2, gced)),
                expected_result: false,
            };
            let _gtest_are__6 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_21, Message);
                    rt::temp!(t_24, string);
                    rt::temp!(t_23, AssertHelper);
                    Message::ctor(t_21.p());
                    let a_22 = t_21.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_23.p(),
                        TestPartResult::kNonFatalFailure,
                        string_view {
                            __data_: c"../../test/unittests/heap/cppgc/member-unittest.cc".as_ptr(),
                            __size_: 50,
                        },
                        395,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_24.p(),
                                &raw const gtest_are_.assertion_result,
                                c"member2 != gced".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_24.live()
                        }),
                    );
                    AssertHelper::op_assign(t_23.live(), a_22);
                }
            }
        }
        BasicMember_GCed_990e::internal_op_assign_BasicMember_GCed_990e_ref_31e7a(&raw mut member2, &raw const member1);
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(op_eq_GCed_83f0(&raw const member1, &raw const member2)),
                expected_result: true,
            };
            let _gtest_are__7 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_25, Message);
                    rt::temp!(t_28, string);
                    rt::temp!(t_27, AssertHelper);
                    Message::ctor(t_25.p());
                    let a_26 = t_25.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_27.p(),
                        TestPartResult::kNonFatalFailure,
                        string_view {
                            __data_: c"../../test/unittests/heap/cppgc/member-unittest.cc".as_ptr(),
                            __size_: 50,
                        },
                        398,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_28.p(),
                                &raw const gtest_are_.assertion_result,
                                c"member1 == member2".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_28.live()
                        }),
                    );
                    AssertHelper::op_assign(t_27.live(), a_26);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(op_eq_GCed_0eb9(&raw const member1, gced)),
                expected_result: true,
            };
            let _gtest_are__8 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_29, Message);
                    rt::temp!(t_32, string);
                    rt::temp!(t_31, AssertHelper);
                    Message::ctor(t_29.p());
                    let a_30 = t_29.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_31.p(),
                        TestPartResult::kNonFatalFailure,
                        string_view {
                            __data_: c"../../test/unittests/heap/cppgc/member-unittest.cc".as_ptr(),
                            __size_: 50,
                        },
                        399,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_32.p(),
                                &raw const gtest_are_.assertion_result,
                                c"member1 == gced".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_32.live()
                        }),
                    );
                    AssertHelper::op_assign(t_31.live(), a_30);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(op_eq_GCed_0eb9(&raw const member2, gced)),
                expected_result: true,
            };
            let _gtest_are__9 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_33, Message);
                    rt::temp!(t_36, string);
                    rt::temp!(t_35, AssertHelper);
                    Message::ctor(t_33.p());
                    let a_34 = t_33.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_35.p(),
                        TestPartResult::kNonFatalFailure,
                        string_view {
                            __data_: c"../../test/unittests/heap/cppgc/member-unittest.cc".as_ptr(),
                            __size_: 50,
                        },
                        400,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_36.p(),
                                &raw const gtest_are_.assertion_result,
                                c"member2 == gced".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_36.live()
                        }),
                    );
                    AssertHelper::op_assign(t_35.live(), a_34);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(op_ne_GCed_1ce4(&raw const member1, &raw const member2)),
                expected_result: false,
            };
            let _gtest_are__10 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_37, Message);
                    rt::temp!(t_40, string);
                    rt::temp!(t_39, AssertHelper);
                    Message::ctor(t_37.p());
                    let a_38 = t_37.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_39.p(),
                        TestPartResult::kNonFatalFailure,
                        string_view {
                            __data_: c"../../test/unittests/heap/cppgc/member-unittest.cc".as_ptr(),
                            __size_: 50,
                        },
                        401,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_40.p(),
                                &raw const gtest_are_.assertion_result,
                                c"member1 != member2".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_40.live()
                        }),
                    );
                    AssertHelper::op_assign(t_39.live(), a_38);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(op_ne_GCed_5a35(&raw const member1, gced)),
                expected_result: false,
            };
            let _gtest_are__11 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_41, Message);
                    rt::temp!(t_44, string);
                    rt::temp!(t_43, AssertHelper);
                    Message::ctor(t_41.p());
                    let a_42 = t_41.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_43.p(),
                        TestPartResult::kNonFatalFailure,
                        string_view {
                            __data_: c"../../test/unittests/heap/cppgc/member-unittest.cc".as_ptr(),
                            __size_: 50,
                        },
                        402,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_44.p(),
                                &raw const gtest_are_.assertion_result,
                                c"member1 != gced".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_44.live()
                        }),
                    );
                    AssertHelper::op_assign(t_43.live(), a_42);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(op_ne_GCed_5a35(&raw const member2, gced)),
                expected_result: false,
            };
            let _gtest_are__12 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_45, Message);
                    rt::temp!(t_48, string);
                    rt::temp!(t_47, AssertHelper);
                    Message::ctor(t_45.p());
                    let a_46 = t_45.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_47.p(),
                        TestPartResult::kNonFatalFailure,
                        string_view {
                            __data_: c"../../test/unittests/heap/cppgc/member-unittest.cc".as_ptr(),
                            __size_: 50,
                        },
                        403,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_48.p(),
                                &raw const gtest_are_.assertion_result,
                                c"member2 != gced".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_48.live()
                        }),
                    );
                    AssertHelper::op_assign(t_47.live(), a_46);
                }
            }
        }
    }
    {
        let mut member1 = rt::room!(BasicMember_GCed_990e);
        BasicMember_GCed_990e::ctor(
            &raw mut member1,
            cppgc_MakeGarbageCollected_GCed_AllocationHandle_ref_336_49947(Heap::GetAllocationHandle(heap)),
        );
        let mut member2 = rt::room!(BasicMember_GCed_990e);
        BasicMember_GCed_990e::ctor(
            &raw mut member2,
            cppgc_MakeGarbageCollected_GCed_AllocationHandle_ref_336_49947(Heap::GetAllocationHandle(heap)),
        );
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(op_ne_GCed_1ce4(&raw const member1, &raw const member2)),
                expected_result: true,
            };
            let _gtest_are__13 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_49, Message);
                    rt::temp!(t_52, string);
                    rt::temp!(t_51, AssertHelper);
                    Message::ctor(t_49.p());
                    let a_50 = t_49.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_51.p(),
                        TestPartResult::kNonFatalFailure,
                        string_view {
                            __data_: c"../../test/unittests/heap/cppgc/member-unittest.cc".as_ptr(),
                            __size_: 50,
                        },
                        410,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_52.p(),
                                &raw const gtest_are_.assertion_result,
                                c"member1 != member2".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_52.live()
                        }),
                    );
                    AssertHelper::op_assign(t_51.live(), a_50);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(op_ne_GCed_5a35(
                    &raw const member1,
                    BasicMember_GCed_990e::Get(&raw const member2),
                )),
                expected_result: true,
            };
            let _gtest_are__14 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_53, Message);
                    rt::temp!(t_56, string);
                    rt::temp!(t_55, AssertHelper);
                    Message::ctor(t_53.p());
                    let a_54 = t_53.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_55.p(),
                        TestPartResult::kNonFatalFailure,
                        string_view {
                            __data_: c"../../test/unittests/heap/cppgc/member-unittest.cc".as_ptr(),
                            __size_: 50,
                        },
                        411,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_56.p(),
                                &raw const gtest_are_.assertion_result,
                                c"member1 != member2.Get()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_56.live()
                        }),
                    );
                    AssertHelper::op_assign(t_55.live(), a_54);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(op_eq_GCed_83f0(&raw const member1, &raw const member2)),
                expected_result: false,
            };
            let _gtest_are__15 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_57, Message);
                    rt::temp!(t_60, string);
                    rt::temp!(t_59, AssertHelper);
                    Message::ctor(t_57.p());
                    let a_58 = t_57.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_59.p(),
                        TestPartResult::kNonFatalFailure,
                        string_view {
                            __data_: c"../../test/unittests/heap/cppgc/member-unittest.cc".as_ptr(),
                            __size_: 50,
                        },
                        412,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_60.p(),
                                &raw const gtest_are_.assertion_result,
                                c"member1 == member2".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_60.live()
                        }),
                    );
                    AssertHelper::op_assign(t_59.live(), a_58);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(op_eq_GCed_0eb9(
                    &raw const member1,
                    BasicMember_GCed_990e::Get(&raw const member2),
                )),
                expected_result: false,
            };
            let _gtest_are__16 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_61, Message);
                    rt::temp!(t_64, string);
                    rt::temp!(t_63, AssertHelper);
                    Message::ctor(t_61.p());
                    let a_62 = t_61.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_63.p(),
                        TestPartResult::kNonFatalFailure,
                        string_view {
                            __data_: c"../../test/unittests/heap/cppgc/member-unittest.cc".as_ptr(),
                            __size_: 50,
                        },
                        413,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_64.p(),
                                &raw const gtest_are_.assertion_result,
                                c"member1 == member2.Get()".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_64.live()
                        }),
                    );
                    AssertHelper::op_assign(t_63.live(), a_62);
                }
            }
        }
    }
}

pub unsafe fn EqualityTest_Member_UntracedMember(heap: *mut Heap) {
    {
        let gced = cppgc_MakeGarbageCollected_GCed_AllocationHandle_ref_336_49947(Heap::GetAllocationHandle(heap));
        let mut member1 = rt::room!(BasicMember_GCed_990e);
        BasicMember_GCed_990e::ctor(&raw mut member1, gced);
        let mut member2 = rt::room!(BasicMember_GCed_50b4);
        BasicMember_GCed_50b4::ctor(&raw mut member2, gced);
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(op_eq_GCed_96e9(&raw const member1, &raw const member2)),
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
                            __data_: c"../../test/unittests/heap/cppgc/member-unittest.cc".as_ptr(),
                            __size_: 50,
                        },
                        390,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_4.p(),
                                &raw const gtest_are_.assertion_result,
                                c"member1 == member2".as_ptr(),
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
                assertion_result: AssertionResult::new_bool_0(op_eq_GCed_0eb9(&raw const member1, gced)),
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
                            __data_: c"../../test/unittests/heap/cppgc/member-unittest.cc".as_ptr(),
                            __size_: 50,
                        },
                        391,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_8.p(),
                                &raw const gtest_are_.assertion_result,
                                c"member1 == gced".as_ptr(),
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
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(op_eq_GCed_bd47(&raw const member2, gced)),
                expected_result: true,
            };
            let _gtest_are__3 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_9, Message);
                    rt::temp!(t_12, string);
                    rt::temp!(t_11, AssertHelper);
                    Message::ctor(t_9.p());
                    let a_10 = t_9.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_11.p(),
                        TestPartResult::kNonFatalFailure,
                        string_view {
                            __data_: c"../../test/unittests/heap/cppgc/member-unittest.cc".as_ptr(),
                            __size_: 50,
                        },
                        392,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_12.p(),
                                &raw const gtest_are_.assertion_result,
                                c"member2 == gced".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_12.live()
                        }),
                    );
                    AssertHelper::op_assign(t_11.live(), a_10);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(op_ne_GCed_4823(&raw const member1, &raw const member2)),
                expected_result: false,
            };
            let _gtest_are__4 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_13, Message);
                    rt::temp!(t_16, string);
                    rt::temp!(t_15, AssertHelper);
                    Message::ctor(t_13.p());
                    let a_14 = t_13.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_15.p(),
                        TestPartResult::kNonFatalFailure,
                        string_view {
                            __data_: c"../../test/unittests/heap/cppgc/member-unittest.cc".as_ptr(),
                            __size_: 50,
                        },
                        393,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_16.p(),
                                &raw const gtest_are_.assertion_result,
                                c"member1 != member2".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_16.live()
                        }),
                    );
                    AssertHelper::op_assign(t_15.live(), a_14);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(op_ne_GCed_5a35(&raw const member1, gced)),
                expected_result: false,
            };
            let _gtest_are__5 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_17, Message);
                    rt::temp!(t_20, string);
                    rt::temp!(t_19, AssertHelper);
                    Message::ctor(t_17.p());
                    let a_18 = t_17.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_19.p(),
                        TestPartResult::kNonFatalFailure,
                        string_view {
                            __data_: c"../../test/unittests/heap/cppgc/member-unittest.cc".as_ptr(),
                            __size_: 50,
                        },
                        394,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_20.p(),
                                &raw const gtest_are_.assertion_result,
                                c"member1 != gced".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_20.live()
                        }),
                    );
                    AssertHelper::op_assign(t_19.live(), a_18);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(op_ne_GCed_b2df(&raw const member2, gced)),
                expected_result: false,
            };
            let _gtest_are__6 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_21, Message);
                    rt::temp!(t_24, string);
                    rt::temp!(t_23, AssertHelper);
                    Message::ctor(t_21.p());
                    let a_22 = t_21.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_23.p(),
                        TestPartResult::kNonFatalFailure,
                        string_view {
                            __data_: c"../../test/unittests/heap/cppgc/member-unittest.cc".as_ptr(),
                            __size_: 50,
                        },
                        395,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_24.p(),
                                &raw const gtest_are_.assertion_result,
                                c"member2 != gced".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_24.live()
                        }),
                    );
                    AssertHelper::op_assign(t_23.live(), a_22);
                }
            }
        }
        BasicMember_GCed_50b4::op_assign_GCed_ba90(&raw mut member2, &raw const member1);
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(op_eq_GCed_96e9(&raw const member1, &raw const member2)),
                expected_result: true,
            };
            let _gtest_are__7 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_25, Message);
                    rt::temp!(t_28, string);
                    rt::temp!(t_27, AssertHelper);
                    Message::ctor(t_25.p());
                    let a_26 = t_25.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_27.p(),
                        TestPartResult::kNonFatalFailure,
                        string_view {
                            __data_: c"../../test/unittests/heap/cppgc/member-unittest.cc".as_ptr(),
                            __size_: 50,
                        },
                        398,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_28.p(),
                                &raw const gtest_are_.assertion_result,
                                c"member1 == member2".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_28.live()
                        }),
                    );
                    AssertHelper::op_assign(t_27.live(), a_26);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(op_eq_GCed_0eb9(&raw const member1, gced)),
                expected_result: true,
            };
            let _gtest_are__8 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_29, Message);
                    rt::temp!(t_32, string);
                    rt::temp!(t_31, AssertHelper);
                    Message::ctor(t_29.p());
                    let a_30 = t_29.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_31.p(),
                        TestPartResult::kNonFatalFailure,
                        string_view {
                            __data_: c"../../test/unittests/heap/cppgc/member-unittest.cc".as_ptr(),
                            __size_: 50,
                        },
                        399,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_32.p(),
                                &raw const gtest_are_.assertion_result,
                                c"member1 == gced".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_32.live()
                        }),
                    );
                    AssertHelper::op_assign(t_31.live(), a_30);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(op_eq_GCed_bd47(&raw const member2, gced)),
                expected_result: true,
            };
            let _gtest_are__9 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_33, Message);
                    rt::temp!(t_36, string);
                    rt::temp!(t_35, AssertHelper);
                    Message::ctor(t_33.p());
                    let a_34 = t_33.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_35.p(),
                        TestPartResult::kNonFatalFailure,
                        string_view {
                            __data_: c"../../test/unittests/heap/cppgc/member-unittest.cc".as_ptr(),
                            __size_: 50,
                        },
                        400,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_36.p(),
                                &raw const gtest_are_.assertion_result,
                                c"member2 == gced".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_36.live()
                        }),
                    );
                    AssertHelper::op_assign(t_35.live(), a_34);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(op_ne_GCed_4823(&raw const member1, &raw const member2)),
                expected_result: false,
            };
            let _gtest_are__10 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_37, Message);
                    rt::temp!(t_40, string);
                    rt::temp!(t_39, AssertHelper);
                    Message::ctor(t_37.p());
                    let a_38 = t_37.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_39.p(),
                        TestPartResult::kNonFatalFailure,
                        string_view {
                            __data_: c"../../test/unittests/heap/cppgc/member-unittest.cc".as_ptr(),
                            __size_: 50,
                        },
                        401,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_40.p(),
                                &raw const gtest_are_.assertion_result,
                                c"member1 != member2".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_40.live()
                        }),
                    );
                    AssertHelper::op_assign(t_39.live(), a_38);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(op_ne_GCed_5a35(&raw const member1, gced)),
                expected_result: false,
            };
            let _gtest_are__11 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_41, Message);
                    rt::temp!(t_44, string);
                    rt::temp!(t_43, AssertHelper);
                    Message::ctor(t_41.p());
                    let a_42 = t_41.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_43.p(),
                        TestPartResult::kNonFatalFailure,
                        string_view {
                            __data_: c"../../test/unittests/heap/cppgc/member-unittest.cc".as_ptr(),
                            __size_: 50,
                        },
                        402,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_44.p(),
                                &raw const gtest_are_.assertion_result,
                                c"member1 != gced".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_44.live()
                        }),
                    );
                    AssertHelper::op_assign(t_43.live(), a_42);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(op_ne_GCed_b2df(&raw const member2, gced)),
                expected_result: false,
            };
            let _gtest_are__12 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_45, Message);
                    rt::temp!(t_48, string);
                    rt::temp!(t_47, AssertHelper);
                    Message::ctor(t_45.p());
                    let a_46 = t_45.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_47.p(),
                        TestPartResult::kNonFatalFailure,
                        string_view {
                            __data_: c"../../test/unittests/heap/cppgc/member-unittest.cc".as_ptr(),
                            __size_: 50,
                        },
                        403,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_48.p(),
                                &raw const gtest_are_.assertion_result,
                                c"member2 != gced".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_48.live()
                        }),
                    );
                    AssertHelper::op_assign(t_47.live(), a_46);
                }
            }
        }
    }
    {
        let mut member1 = rt::room!(BasicMember_GCed_990e);
        BasicMember_GCed_990e::ctor(
            &raw mut member1,
            cppgc_MakeGarbageCollected_GCed_AllocationHandle_ref_336_49947(Heap::GetAllocationHandle(heap)),
        );
        let mut member2 = rt::room!(BasicMember_GCed_50b4);
        BasicMember_GCed_50b4::ctor(
            &raw mut member2,
            cppgc_MakeGarbageCollected_GCed_AllocationHandle_ref_336_49947(Heap::GetAllocationHandle(heap)),
        );
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(op_ne_GCed_4823(&raw const member1, &raw const member2)),
                expected_result: true,
            };
            let _gtest_are__13 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_49, Message);
                    rt::temp!(t_52, string);
                    rt::temp!(t_51, AssertHelper);
                    Message::ctor(t_49.p());
                    let a_50 = t_49.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_51.p(),
                        TestPartResult::kNonFatalFailure,
                        string_view {
                            __data_: c"../../test/unittests/heap/cppgc/member-unittest.cc".as_ptr(),
                            __size_: 50,
                        },
                        410,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_52.p(),
                                &raw const gtest_are_.assertion_result,
                                c"member1 != member2".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_52.live()
                        }),
                    );
                    AssertHelper::op_assign(t_51.live(), a_50);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(op_ne_GCed_5a35(
                    &raw const member1,
                    BasicMember_GCed_50b4::Get(&raw const member2),
                )),
                expected_result: true,
            };
            let _gtest_are__14 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_53, Message);
                    rt::temp!(t_56, string);
                    rt::temp!(t_55, AssertHelper);
                    Message::ctor(t_53.p());
                    let a_54 = t_53.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_55.p(),
                        TestPartResult::kNonFatalFailure,
                        string_view {
                            __data_: c"../../test/unittests/heap/cppgc/member-unittest.cc".as_ptr(),
                            __size_: 50,
                        },
                        411,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_56.p(),
                                &raw const gtest_are_.assertion_result,
                                c"member1 != member2.Get()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_56.live()
                        }),
                    );
                    AssertHelper::op_assign(t_55.live(), a_54);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(op_eq_GCed_96e9(&raw const member1, &raw const member2)),
                expected_result: false,
            };
            let _gtest_are__15 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_57, Message);
                    rt::temp!(t_60, string);
                    rt::temp!(t_59, AssertHelper);
                    Message::ctor(t_57.p());
                    let a_58 = t_57.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_59.p(),
                        TestPartResult::kNonFatalFailure,
                        string_view {
                            __data_: c"../../test/unittests/heap/cppgc/member-unittest.cc".as_ptr(),
                            __size_: 50,
                        },
                        412,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_60.p(),
                                &raw const gtest_are_.assertion_result,
                                c"member1 == member2".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_60.live()
                        }),
                    );
                    AssertHelper::op_assign(t_59.live(), a_58);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(op_eq_GCed_0eb9(
                    &raw const member1,
                    BasicMember_GCed_50b4::Get(&raw const member2),
                )),
                expected_result: false,
            };
            let _gtest_are__16 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_61, Message);
                    rt::temp!(t_64, string);
                    rt::temp!(t_63, AssertHelper);
                    Message::ctor(t_61.p());
                    let a_62 = t_61.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_63.p(),
                        TestPartResult::kNonFatalFailure,
                        string_view {
                            __data_: c"../../test/unittests/heap/cppgc/member-unittest.cc".as_ptr(),
                            __size_: 50,
                        },
                        413,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_64.p(),
                                &raw const gtest_are_.assertion_result,
                                c"member1 == member2.Get()".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_64.live()
                        }),
                    );
                    AssertHelper::op_assign(t_63.live(), a_62);
                }
            }
        }
    }
}

pub unsafe fn EqualityTest_Member_WeakMember(heap: *mut Heap) {
    {
        let gced = cppgc_MakeGarbageCollected_GCed_AllocationHandle_ref_336_49947(Heap::GetAllocationHandle(heap));
        let mut member1 = rt::room!(BasicMember_GCed_990e);
        BasicMember_GCed_990e::ctor(&raw mut member1, gced);
        let mut member2 = rt::room!(BasicMember_GCed_4afd);
        BasicMember_GCed_4afd::ctor(&raw mut member2, gced);
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(op_eq_GCed_f12c(&raw const member1, &raw const member2)),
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
                            __data_: c"../../test/unittests/heap/cppgc/member-unittest.cc".as_ptr(),
                            __size_: 50,
                        },
                        390,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_4.p(),
                                &raw const gtest_are_.assertion_result,
                                c"member1 == member2".as_ptr(),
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
                assertion_result: AssertionResult::new_bool_0(op_eq_GCed_0eb9(&raw const member1, gced)),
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
                            __data_: c"../../test/unittests/heap/cppgc/member-unittest.cc".as_ptr(),
                            __size_: 50,
                        },
                        391,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_8.p(),
                                &raw const gtest_are_.assertion_result,
                                c"member1 == gced".as_ptr(),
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
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(op_eq_GCed_8da3(&raw const member2, gced)),
                expected_result: true,
            };
            let _gtest_are__3 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_9, Message);
                    rt::temp!(t_12, string);
                    rt::temp!(t_11, AssertHelper);
                    Message::ctor(t_9.p());
                    let a_10 = t_9.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_11.p(),
                        TestPartResult::kNonFatalFailure,
                        string_view {
                            __data_: c"../../test/unittests/heap/cppgc/member-unittest.cc".as_ptr(),
                            __size_: 50,
                        },
                        392,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_12.p(),
                                &raw const gtest_are_.assertion_result,
                                c"member2 == gced".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_12.live()
                        }),
                    );
                    AssertHelper::op_assign(t_11.live(), a_10);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(op_ne_GCed_1cef(&raw const member1, &raw const member2)),
                expected_result: false,
            };
            let _gtest_are__4 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_13, Message);
                    rt::temp!(t_16, string);
                    rt::temp!(t_15, AssertHelper);
                    Message::ctor(t_13.p());
                    let a_14 = t_13.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_15.p(),
                        TestPartResult::kNonFatalFailure,
                        string_view {
                            __data_: c"../../test/unittests/heap/cppgc/member-unittest.cc".as_ptr(),
                            __size_: 50,
                        },
                        393,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_16.p(),
                                &raw const gtest_are_.assertion_result,
                                c"member1 != member2".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_16.live()
                        }),
                    );
                    AssertHelper::op_assign(t_15.live(), a_14);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(op_ne_GCed_5a35(&raw const member1, gced)),
                expected_result: false,
            };
            let _gtest_are__5 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_17, Message);
                    rt::temp!(t_20, string);
                    rt::temp!(t_19, AssertHelper);
                    Message::ctor(t_17.p());
                    let a_18 = t_17.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_19.p(),
                        TestPartResult::kNonFatalFailure,
                        string_view {
                            __data_: c"../../test/unittests/heap/cppgc/member-unittest.cc".as_ptr(),
                            __size_: 50,
                        },
                        394,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_20.p(),
                                &raw const gtest_are_.assertion_result,
                                c"member1 != gced".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_20.live()
                        }),
                    );
                    AssertHelper::op_assign(t_19.live(), a_18);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(op_ne_GCed_060a(&raw const member2, gced)),
                expected_result: false,
            };
            let _gtest_are__6 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_21, Message);
                    rt::temp!(t_24, string);
                    rt::temp!(t_23, AssertHelper);
                    Message::ctor(t_21.p());
                    let a_22 = t_21.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_23.p(),
                        TestPartResult::kNonFatalFailure,
                        string_view {
                            __data_: c"../../test/unittests/heap/cppgc/member-unittest.cc".as_ptr(),
                            __size_: 50,
                        },
                        395,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_24.p(),
                                &raw const gtest_are_.assertion_result,
                                c"member2 != gced".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_24.live()
                        }),
                    );
                    AssertHelper::op_assign(t_23.live(), a_22);
                }
            }
        }
        BasicMember_GCed_4afd::op_assign_GCed_4d00(&raw mut member2, &raw const member1);
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(op_eq_GCed_f12c(&raw const member1, &raw const member2)),
                expected_result: true,
            };
            let _gtest_are__7 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_25, Message);
                    rt::temp!(t_28, string);
                    rt::temp!(t_27, AssertHelper);
                    Message::ctor(t_25.p());
                    let a_26 = t_25.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_27.p(),
                        TestPartResult::kNonFatalFailure,
                        string_view {
                            __data_: c"../../test/unittests/heap/cppgc/member-unittest.cc".as_ptr(),
                            __size_: 50,
                        },
                        398,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_28.p(),
                                &raw const gtest_are_.assertion_result,
                                c"member1 == member2".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_28.live()
                        }),
                    );
                    AssertHelper::op_assign(t_27.live(), a_26);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(op_eq_GCed_0eb9(&raw const member1, gced)),
                expected_result: true,
            };
            let _gtest_are__8 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_29, Message);
                    rt::temp!(t_32, string);
                    rt::temp!(t_31, AssertHelper);
                    Message::ctor(t_29.p());
                    let a_30 = t_29.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_31.p(),
                        TestPartResult::kNonFatalFailure,
                        string_view {
                            __data_: c"../../test/unittests/heap/cppgc/member-unittest.cc".as_ptr(),
                            __size_: 50,
                        },
                        399,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_32.p(),
                                &raw const gtest_are_.assertion_result,
                                c"member1 == gced".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_32.live()
                        }),
                    );
                    AssertHelper::op_assign(t_31.live(), a_30);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(op_eq_GCed_8da3(&raw const member2, gced)),
                expected_result: true,
            };
            let _gtest_are__9 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_33, Message);
                    rt::temp!(t_36, string);
                    rt::temp!(t_35, AssertHelper);
                    Message::ctor(t_33.p());
                    let a_34 = t_33.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_35.p(),
                        TestPartResult::kNonFatalFailure,
                        string_view {
                            __data_: c"../../test/unittests/heap/cppgc/member-unittest.cc".as_ptr(),
                            __size_: 50,
                        },
                        400,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_36.p(),
                                &raw const gtest_are_.assertion_result,
                                c"member2 == gced".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_36.live()
                        }),
                    );
                    AssertHelper::op_assign(t_35.live(), a_34);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(op_ne_GCed_1cef(&raw const member1, &raw const member2)),
                expected_result: false,
            };
            let _gtest_are__10 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_37, Message);
                    rt::temp!(t_40, string);
                    rt::temp!(t_39, AssertHelper);
                    Message::ctor(t_37.p());
                    let a_38 = t_37.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_39.p(),
                        TestPartResult::kNonFatalFailure,
                        string_view {
                            __data_: c"../../test/unittests/heap/cppgc/member-unittest.cc".as_ptr(),
                            __size_: 50,
                        },
                        401,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_40.p(),
                                &raw const gtest_are_.assertion_result,
                                c"member1 != member2".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_40.live()
                        }),
                    );
                    AssertHelper::op_assign(t_39.live(), a_38);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(op_ne_GCed_5a35(&raw const member1, gced)),
                expected_result: false,
            };
            let _gtest_are__11 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_41, Message);
                    rt::temp!(t_44, string);
                    rt::temp!(t_43, AssertHelper);
                    Message::ctor(t_41.p());
                    let a_42 = t_41.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_43.p(),
                        TestPartResult::kNonFatalFailure,
                        string_view {
                            __data_: c"../../test/unittests/heap/cppgc/member-unittest.cc".as_ptr(),
                            __size_: 50,
                        },
                        402,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_44.p(),
                                &raw const gtest_are_.assertion_result,
                                c"member1 != gced".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_44.live()
                        }),
                    );
                    AssertHelper::op_assign(t_43.live(), a_42);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(op_ne_GCed_060a(&raw const member2, gced)),
                expected_result: false,
            };
            let _gtest_are__12 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_45, Message);
                    rt::temp!(t_48, string);
                    rt::temp!(t_47, AssertHelper);
                    Message::ctor(t_45.p());
                    let a_46 = t_45.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_47.p(),
                        TestPartResult::kNonFatalFailure,
                        string_view {
                            __data_: c"../../test/unittests/heap/cppgc/member-unittest.cc".as_ptr(),
                            __size_: 50,
                        },
                        403,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_48.p(),
                                &raw const gtest_are_.assertion_result,
                                c"member2 != gced".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_48.live()
                        }),
                    );
                    AssertHelper::op_assign(t_47.live(), a_46);
                }
            }
        }
    }
    {
        let mut member1 = rt::room!(BasicMember_GCed_990e);
        BasicMember_GCed_990e::ctor(
            &raw mut member1,
            cppgc_MakeGarbageCollected_GCed_AllocationHandle_ref_336_49947(Heap::GetAllocationHandle(heap)),
        );
        let mut member2 = rt::room!(BasicMember_GCed_4afd);
        BasicMember_GCed_4afd::ctor(
            &raw mut member2,
            cppgc_MakeGarbageCollected_GCed_AllocationHandle_ref_336_49947(Heap::GetAllocationHandle(heap)),
        );
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(op_ne_GCed_1cef(&raw const member1, &raw const member2)),
                expected_result: true,
            };
            let _gtest_are__13 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_49, Message);
                    rt::temp!(t_52, string);
                    rt::temp!(t_51, AssertHelper);
                    Message::ctor(t_49.p());
                    let a_50 = t_49.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_51.p(),
                        TestPartResult::kNonFatalFailure,
                        string_view {
                            __data_: c"../../test/unittests/heap/cppgc/member-unittest.cc".as_ptr(),
                            __size_: 50,
                        },
                        410,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_52.p(),
                                &raw const gtest_are_.assertion_result,
                                c"member1 != member2".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_52.live()
                        }),
                    );
                    AssertHelper::op_assign(t_51.live(), a_50);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(op_ne_GCed_5a35(
                    &raw const member1,
                    BasicMember_GCed_4afd::Get(&raw const member2),
                )),
                expected_result: true,
            };
            let _gtest_are__14 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_53, Message);
                    rt::temp!(t_56, string);
                    rt::temp!(t_55, AssertHelper);
                    Message::ctor(t_53.p());
                    let a_54 = t_53.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_55.p(),
                        TestPartResult::kNonFatalFailure,
                        string_view {
                            __data_: c"../../test/unittests/heap/cppgc/member-unittest.cc".as_ptr(),
                            __size_: 50,
                        },
                        411,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_56.p(),
                                &raw const gtest_are_.assertion_result,
                                c"member1 != member2.Get()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_56.live()
                        }),
                    );
                    AssertHelper::op_assign(t_55.live(), a_54);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(op_eq_GCed_f12c(&raw const member1, &raw const member2)),
                expected_result: false,
            };
            let _gtest_are__15 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_57, Message);
                    rt::temp!(t_60, string);
                    rt::temp!(t_59, AssertHelper);
                    Message::ctor(t_57.p());
                    let a_58 = t_57.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_59.p(),
                        TestPartResult::kNonFatalFailure,
                        string_view {
                            __data_: c"../../test/unittests/heap/cppgc/member-unittest.cc".as_ptr(),
                            __size_: 50,
                        },
                        412,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_60.p(),
                                &raw const gtest_are_.assertion_result,
                                c"member1 == member2".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_60.live()
                        }),
                    );
                    AssertHelper::op_assign(t_59.live(), a_58);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(op_eq_GCed_0eb9(
                    &raw const member1,
                    BasicMember_GCed_4afd::Get(&raw const member2),
                )),
                expected_result: false,
            };
            let _gtest_are__16 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_61, Message);
                    rt::temp!(t_64, string);
                    rt::temp!(t_63, AssertHelper);
                    Message::ctor(t_61.p());
                    let a_62 = t_61.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_63.p(),
                        TestPartResult::kNonFatalFailure,
                        string_view {
                            __data_: c"../../test/unittests/heap/cppgc/member-unittest.cc".as_ptr(),
                            __size_: 50,
                        },
                        413,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_64.p(),
                                &raw const gtest_are_.assertion_result,
                                c"member1 == member2.Get()".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_64.live()
                        }),
                    );
                    AssertHelper::op_assign(t_63.live(), a_62);
                }
            }
        }
    }
}

pub unsafe fn EqualityTest_UntracedMember_Member(heap: *mut Heap) {
    {
        let gced = cppgc_MakeGarbageCollected_GCed_AllocationHandle_ref_336_49947(Heap::GetAllocationHandle(heap));
        let mut member1 = rt::room!(BasicMember_GCed_50b4);
        BasicMember_GCed_50b4::ctor(&raw mut member1, gced);
        let mut member2 = rt::room!(BasicMember_GCed_990e);
        BasicMember_GCed_990e::ctor(&raw mut member2, gced);
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(op_eq_GCed_66f9(&raw const member1, &raw const member2)),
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
                            __data_: c"../../test/unittests/heap/cppgc/member-unittest.cc".as_ptr(),
                            __size_: 50,
                        },
                        390,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_4.p(),
                                &raw const gtest_are_.assertion_result,
                                c"member1 == member2".as_ptr(),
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
                assertion_result: AssertionResult::new_bool_0(op_eq_GCed_bd47(&raw const member1, gced)),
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
                            __data_: c"../../test/unittests/heap/cppgc/member-unittest.cc".as_ptr(),
                            __size_: 50,
                        },
                        391,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_8.p(),
                                &raw const gtest_are_.assertion_result,
                                c"member1 == gced".as_ptr(),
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
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(op_eq_GCed_0eb9(&raw const member2, gced)),
                expected_result: true,
            };
            let _gtest_are__3 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_9, Message);
                    rt::temp!(t_12, string);
                    rt::temp!(t_11, AssertHelper);
                    Message::ctor(t_9.p());
                    let a_10 = t_9.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_11.p(),
                        TestPartResult::kNonFatalFailure,
                        string_view {
                            __data_: c"../../test/unittests/heap/cppgc/member-unittest.cc".as_ptr(),
                            __size_: 50,
                        },
                        392,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_12.p(),
                                &raw const gtest_are_.assertion_result,
                                c"member2 == gced".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_12.live()
                        }),
                    );
                    AssertHelper::op_assign(t_11.live(), a_10);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(op_ne_GCed_018f(&raw const member1, &raw const member2)),
                expected_result: false,
            };
            let _gtest_are__4 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_13, Message);
                    rt::temp!(t_16, string);
                    rt::temp!(t_15, AssertHelper);
                    Message::ctor(t_13.p());
                    let a_14 = t_13.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_15.p(),
                        TestPartResult::kNonFatalFailure,
                        string_view {
                            __data_: c"../../test/unittests/heap/cppgc/member-unittest.cc".as_ptr(),
                            __size_: 50,
                        },
                        393,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_16.p(),
                                &raw const gtest_are_.assertion_result,
                                c"member1 != member2".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_16.live()
                        }),
                    );
                    AssertHelper::op_assign(t_15.live(), a_14);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(op_ne_GCed_b2df(&raw const member1, gced)),
                expected_result: false,
            };
            let _gtest_are__5 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_17, Message);
                    rt::temp!(t_20, string);
                    rt::temp!(t_19, AssertHelper);
                    Message::ctor(t_17.p());
                    let a_18 = t_17.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_19.p(),
                        TestPartResult::kNonFatalFailure,
                        string_view {
                            __data_: c"../../test/unittests/heap/cppgc/member-unittest.cc".as_ptr(),
                            __size_: 50,
                        },
                        394,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_20.p(),
                                &raw const gtest_are_.assertion_result,
                                c"member1 != gced".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_20.live()
                        }),
                    );
                    AssertHelper::op_assign(t_19.live(), a_18);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(op_ne_GCed_5a35(&raw const member2, gced)),
                expected_result: false,
            };
            let _gtest_are__6 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_21, Message);
                    rt::temp!(t_24, string);
                    rt::temp!(t_23, AssertHelper);
                    Message::ctor(t_21.p());
                    let a_22 = t_21.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_23.p(),
                        TestPartResult::kNonFatalFailure,
                        string_view {
                            __data_: c"../../test/unittests/heap/cppgc/member-unittest.cc".as_ptr(),
                            __size_: 50,
                        },
                        395,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_24.p(),
                                &raw const gtest_are_.assertion_result,
                                c"member2 != gced".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_24.live()
                        }),
                    );
                    AssertHelper::op_assign(t_23.live(), a_22);
                }
            }
        }
        BasicMember_GCed_990e::op_assign_GCed_9690(&raw mut member2, &raw const member1);
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(op_eq_GCed_66f9(&raw const member1, &raw const member2)),
                expected_result: true,
            };
            let _gtest_are__7 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_25, Message);
                    rt::temp!(t_28, string);
                    rt::temp!(t_27, AssertHelper);
                    Message::ctor(t_25.p());
                    let a_26 = t_25.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_27.p(),
                        TestPartResult::kNonFatalFailure,
                        string_view {
                            __data_: c"../../test/unittests/heap/cppgc/member-unittest.cc".as_ptr(),
                            __size_: 50,
                        },
                        398,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_28.p(),
                                &raw const gtest_are_.assertion_result,
                                c"member1 == member2".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_28.live()
                        }),
                    );
                    AssertHelper::op_assign(t_27.live(), a_26);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(op_eq_GCed_bd47(&raw const member1, gced)),
                expected_result: true,
            };
            let _gtest_are__8 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_29, Message);
                    rt::temp!(t_32, string);
                    rt::temp!(t_31, AssertHelper);
                    Message::ctor(t_29.p());
                    let a_30 = t_29.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_31.p(),
                        TestPartResult::kNonFatalFailure,
                        string_view {
                            __data_: c"../../test/unittests/heap/cppgc/member-unittest.cc".as_ptr(),
                            __size_: 50,
                        },
                        399,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_32.p(),
                                &raw const gtest_are_.assertion_result,
                                c"member1 == gced".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_32.live()
                        }),
                    );
                    AssertHelper::op_assign(t_31.live(), a_30);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(op_eq_GCed_0eb9(&raw const member2, gced)),
                expected_result: true,
            };
            let _gtest_are__9 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_33, Message);
                    rt::temp!(t_36, string);
                    rt::temp!(t_35, AssertHelper);
                    Message::ctor(t_33.p());
                    let a_34 = t_33.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_35.p(),
                        TestPartResult::kNonFatalFailure,
                        string_view {
                            __data_: c"../../test/unittests/heap/cppgc/member-unittest.cc".as_ptr(),
                            __size_: 50,
                        },
                        400,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_36.p(),
                                &raw const gtest_are_.assertion_result,
                                c"member2 == gced".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_36.live()
                        }),
                    );
                    AssertHelper::op_assign(t_35.live(), a_34);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(op_ne_GCed_018f(&raw const member1, &raw const member2)),
                expected_result: false,
            };
            let _gtest_are__10 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_37, Message);
                    rt::temp!(t_40, string);
                    rt::temp!(t_39, AssertHelper);
                    Message::ctor(t_37.p());
                    let a_38 = t_37.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_39.p(),
                        TestPartResult::kNonFatalFailure,
                        string_view {
                            __data_: c"../../test/unittests/heap/cppgc/member-unittest.cc".as_ptr(),
                            __size_: 50,
                        },
                        401,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_40.p(),
                                &raw const gtest_are_.assertion_result,
                                c"member1 != member2".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_40.live()
                        }),
                    );
                    AssertHelper::op_assign(t_39.live(), a_38);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(op_ne_GCed_b2df(&raw const member1, gced)),
                expected_result: false,
            };
            let _gtest_are__11 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_41, Message);
                    rt::temp!(t_44, string);
                    rt::temp!(t_43, AssertHelper);
                    Message::ctor(t_41.p());
                    let a_42 = t_41.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_43.p(),
                        TestPartResult::kNonFatalFailure,
                        string_view {
                            __data_: c"../../test/unittests/heap/cppgc/member-unittest.cc".as_ptr(),
                            __size_: 50,
                        },
                        402,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_44.p(),
                                &raw const gtest_are_.assertion_result,
                                c"member1 != gced".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_44.live()
                        }),
                    );
                    AssertHelper::op_assign(t_43.live(), a_42);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(op_ne_GCed_5a35(&raw const member2, gced)),
                expected_result: false,
            };
            let _gtest_are__12 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_45, Message);
                    rt::temp!(t_48, string);
                    rt::temp!(t_47, AssertHelper);
                    Message::ctor(t_45.p());
                    let a_46 = t_45.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_47.p(),
                        TestPartResult::kNonFatalFailure,
                        string_view {
                            __data_: c"../../test/unittests/heap/cppgc/member-unittest.cc".as_ptr(),
                            __size_: 50,
                        },
                        403,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_48.p(),
                                &raw const gtest_are_.assertion_result,
                                c"member2 != gced".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_48.live()
                        }),
                    );
                    AssertHelper::op_assign(t_47.live(), a_46);
                }
            }
        }
    }
    {
        let mut member1 = rt::room!(BasicMember_GCed_50b4);
        BasicMember_GCed_50b4::ctor(
            &raw mut member1,
            cppgc_MakeGarbageCollected_GCed_AllocationHandle_ref_336_49947(Heap::GetAllocationHandle(heap)),
        );
        let mut member2 = rt::room!(BasicMember_GCed_990e);
        BasicMember_GCed_990e::ctor(
            &raw mut member2,
            cppgc_MakeGarbageCollected_GCed_AllocationHandle_ref_336_49947(Heap::GetAllocationHandle(heap)),
        );
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(op_ne_GCed_018f(&raw const member1, &raw const member2)),
                expected_result: true,
            };
            let _gtest_are__13 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_49, Message);
                    rt::temp!(t_52, string);
                    rt::temp!(t_51, AssertHelper);
                    Message::ctor(t_49.p());
                    let a_50 = t_49.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_51.p(),
                        TestPartResult::kNonFatalFailure,
                        string_view {
                            __data_: c"../../test/unittests/heap/cppgc/member-unittest.cc".as_ptr(),
                            __size_: 50,
                        },
                        410,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_52.p(),
                                &raw const gtest_are_.assertion_result,
                                c"member1 != member2".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_52.live()
                        }),
                    );
                    AssertHelper::op_assign(t_51.live(), a_50);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(op_ne_GCed_b2df(
                    &raw const member1,
                    BasicMember_GCed_990e::Get(&raw const member2),
                )),
                expected_result: true,
            };
            let _gtest_are__14 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_53, Message);
                    rt::temp!(t_56, string);
                    rt::temp!(t_55, AssertHelper);
                    Message::ctor(t_53.p());
                    let a_54 = t_53.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_55.p(),
                        TestPartResult::kNonFatalFailure,
                        string_view {
                            __data_: c"../../test/unittests/heap/cppgc/member-unittest.cc".as_ptr(),
                            __size_: 50,
                        },
                        411,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_56.p(),
                                &raw const gtest_are_.assertion_result,
                                c"member1 != member2.Get()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_56.live()
                        }),
                    );
                    AssertHelper::op_assign(t_55.live(), a_54);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(op_eq_GCed_66f9(&raw const member1, &raw const member2)),
                expected_result: false,
            };
            let _gtest_are__15 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_57, Message);
                    rt::temp!(t_60, string);
                    rt::temp!(t_59, AssertHelper);
                    Message::ctor(t_57.p());
                    let a_58 = t_57.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_59.p(),
                        TestPartResult::kNonFatalFailure,
                        string_view {
                            __data_: c"../../test/unittests/heap/cppgc/member-unittest.cc".as_ptr(),
                            __size_: 50,
                        },
                        412,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_60.p(),
                                &raw const gtest_are_.assertion_result,
                                c"member1 == member2".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_60.live()
                        }),
                    );
                    AssertHelper::op_assign(t_59.live(), a_58);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(op_eq_GCed_bd47(
                    &raw const member1,
                    BasicMember_GCed_990e::Get(&raw const member2),
                )),
                expected_result: false,
            };
            let _gtest_are__16 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_61, Message);
                    rt::temp!(t_64, string);
                    rt::temp!(t_63, AssertHelper);
                    Message::ctor(t_61.p());
                    let a_62 = t_61.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_63.p(),
                        TestPartResult::kNonFatalFailure,
                        string_view {
                            __data_: c"../../test/unittests/heap/cppgc/member-unittest.cc".as_ptr(),
                            __size_: 50,
                        },
                        413,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_64.p(),
                                &raw const gtest_are_.assertion_result,
                                c"member1 == member2.Get()".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_64.live()
                        }),
                    );
                    AssertHelper::op_assign(t_63.live(), a_62);
                }
            }
        }
    }
}

pub unsafe fn EqualityTest_UntracedMember_UntracedMember(heap: *mut Heap) {
    {
        let gced = cppgc_MakeGarbageCollected_GCed_AllocationHandle_ref_336_49947(Heap::GetAllocationHandle(heap));
        let mut member1 = rt::room!(BasicMember_GCed_50b4);
        BasicMember_GCed_50b4::ctor(&raw mut member1, gced);
        let mut member2 = rt::room!(BasicMember_GCed_50b4);
        BasicMember_GCed_50b4::ctor(&raw mut member2, gced);
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(op_eq_GCed_8276(&raw const member1, &raw const member2)),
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
                            __data_: c"../../test/unittests/heap/cppgc/member-unittest.cc".as_ptr(),
                            __size_: 50,
                        },
                        390,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_4.p(),
                                &raw const gtest_are_.assertion_result,
                                c"member1 == member2".as_ptr(),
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
                assertion_result: AssertionResult::new_bool_0(op_eq_GCed_bd47(&raw const member1, gced)),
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
                            __data_: c"../../test/unittests/heap/cppgc/member-unittest.cc".as_ptr(),
                            __size_: 50,
                        },
                        391,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_8.p(),
                                &raw const gtest_are_.assertion_result,
                                c"member1 == gced".as_ptr(),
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
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(op_eq_GCed_bd47(&raw const member2, gced)),
                expected_result: true,
            };
            let _gtest_are__3 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_9, Message);
                    rt::temp!(t_12, string);
                    rt::temp!(t_11, AssertHelper);
                    Message::ctor(t_9.p());
                    let a_10 = t_9.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_11.p(),
                        TestPartResult::kNonFatalFailure,
                        string_view {
                            __data_: c"../../test/unittests/heap/cppgc/member-unittest.cc".as_ptr(),
                            __size_: 50,
                        },
                        392,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_12.p(),
                                &raw const gtest_are_.assertion_result,
                                c"member2 == gced".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_12.live()
                        }),
                    );
                    AssertHelper::op_assign(t_11.live(), a_10);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(op_ne_GCed_3931(&raw const member1, &raw const member2)),
                expected_result: false,
            };
            let _gtest_are__4 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_13, Message);
                    rt::temp!(t_16, string);
                    rt::temp!(t_15, AssertHelper);
                    Message::ctor(t_13.p());
                    let a_14 = t_13.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_15.p(),
                        TestPartResult::kNonFatalFailure,
                        string_view {
                            __data_: c"../../test/unittests/heap/cppgc/member-unittest.cc".as_ptr(),
                            __size_: 50,
                        },
                        393,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_16.p(),
                                &raw const gtest_are_.assertion_result,
                                c"member1 != member2".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_16.live()
                        }),
                    );
                    AssertHelper::op_assign(t_15.live(), a_14);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(op_ne_GCed_b2df(&raw const member1, gced)),
                expected_result: false,
            };
            let _gtest_are__5 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_17, Message);
                    rt::temp!(t_20, string);
                    rt::temp!(t_19, AssertHelper);
                    Message::ctor(t_17.p());
                    let a_18 = t_17.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_19.p(),
                        TestPartResult::kNonFatalFailure,
                        string_view {
                            __data_: c"../../test/unittests/heap/cppgc/member-unittest.cc".as_ptr(),
                            __size_: 50,
                        },
                        394,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_20.p(),
                                &raw const gtest_are_.assertion_result,
                                c"member1 != gced".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_20.live()
                        }),
                    );
                    AssertHelper::op_assign(t_19.live(), a_18);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(op_ne_GCed_b2df(&raw const member2, gced)),
                expected_result: false,
            };
            let _gtest_are__6 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_21, Message);
                    rt::temp!(t_24, string);
                    rt::temp!(t_23, AssertHelper);
                    Message::ctor(t_21.p());
                    let a_22 = t_21.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_23.p(),
                        TestPartResult::kNonFatalFailure,
                        string_view {
                            __data_: c"../../test/unittests/heap/cppgc/member-unittest.cc".as_ptr(),
                            __size_: 50,
                        },
                        395,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_24.p(),
                                &raw const gtest_are_.assertion_result,
                                c"member2 != gced".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_24.live()
                        }),
                    );
                    AssertHelper::op_assign(t_23.live(), a_22);
                }
            }
        }
        BasicMember_GCed_50b4::internal_op_assign_BasicMember_GCed_50b4_ref_9fcd9(&raw mut member2, &raw const member1);
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(op_eq_GCed_8276(&raw const member1, &raw const member2)),
                expected_result: true,
            };
            let _gtest_are__7 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_25, Message);
                    rt::temp!(t_28, string);
                    rt::temp!(t_27, AssertHelper);
                    Message::ctor(t_25.p());
                    let a_26 = t_25.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_27.p(),
                        TestPartResult::kNonFatalFailure,
                        string_view {
                            __data_: c"../../test/unittests/heap/cppgc/member-unittest.cc".as_ptr(),
                            __size_: 50,
                        },
                        398,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_28.p(),
                                &raw const gtest_are_.assertion_result,
                                c"member1 == member2".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_28.live()
                        }),
                    );
                    AssertHelper::op_assign(t_27.live(), a_26);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(op_eq_GCed_bd47(&raw const member1, gced)),
                expected_result: true,
            };
            let _gtest_are__8 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_29, Message);
                    rt::temp!(t_32, string);
                    rt::temp!(t_31, AssertHelper);
                    Message::ctor(t_29.p());
                    let a_30 = t_29.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_31.p(),
                        TestPartResult::kNonFatalFailure,
                        string_view {
                            __data_: c"../../test/unittests/heap/cppgc/member-unittest.cc".as_ptr(),
                            __size_: 50,
                        },
                        399,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_32.p(),
                                &raw const gtest_are_.assertion_result,
                                c"member1 == gced".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_32.live()
                        }),
                    );
                    AssertHelper::op_assign(t_31.live(), a_30);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(op_eq_GCed_bd47(&raw const member2, gced)),
                expected_result: true,
            };
            let _gtest_are__9 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_33, Message);
                    rt::temp!(t_36, string);
                    rt::temp!(t_35, AssertHelper);
                    Message::ctor(t_33.p());
                    let a_34 = t_33.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_35.p(),
                        TestPartResult::kNonFatalFailure,
                        string_view {
                            __data_: c"../../test/unittests/heap/cppgc/member-unittest.cc".as_ptr(),
                            __size_: 50,
                        },
                        400,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_36.p(),
                                &raw const gtest_are_.assertion_result,
                                c"member2 == gced".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_36.live()
                        }),
                    );
                    AssertHelper::op_assign(t_35.live(), a_34);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(op_ne_GCed_3931(&raw const member1, &raw const member2)),
                expected_result: false,
            };
            let _gtest_are__10 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_37, Message);
                    rt::temp!(t_40, string);
                    rt::temp!(t_39, AssertHelper);
                    Message::ctor(t_37.p());
                    let a_38 = t_37.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_39.p(),
                        TestPartResult::kNonFatalFailure,
                        string_view {
                            __data_: c"../../test/unittests/heap/cppgc/member-unittest.cc".as_ptr(),
                            __size_: 50,
                        },
                        401,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_40.p(),
                                &raw const gtest_are_.assertion_result,
                                c"member1 != member2".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_40.live()
                        }),
                    );
                    AssertHelper::op_assign(t_39.live(), a_38);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(op_ne_GCed_b2df(&raw const member1, gced)),
                expected_result: false,
            };
            let _gtest_are__11 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_41, Message);
                    rt::temp!(t_44, string);
                    rt::temp!(t_43, AssertHelper);
                    Message::ctor(t_41.p());
                    let a_42 = t_41.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_43.p(),
                        TestPartResult::kNonFatalFailure,
                        string_view {
                            __data_: c"../../test/unittests/heap/cppgc/member-unittest.cc".as_ptr(),
                            __size_: 50,
                        },
                        402,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_44.p(),
                                &raw const gtest_are_.assertion_result,
                                c"member1 != gced".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_44.live()
                        }),
                    );
                    AssertHelper::op_assign(t_43.live(), a_42);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(op_ne_GCed_b2df(&raw const member2, gced)),
                expected_result: false,
            };
            let _gtest_are__12 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_45, Message);
                    rt::temp!(t_48, string);
                    rt::temp!(t_47, AssertHelper);
                    Message::ctor(t_45.p());
                    let a_46 = t_45.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_47.p(),
                        TestPartResult::kNonFatalFailure,
                        string_view {
                            __data_: c"../../test/unittests/heap/cppgc/member-unittest.cc".as_ptr(),
                            __size_: 50,
                        },
                        403,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_48.p(),
                                &raw const gtest_are_.assertion_result,
                                c"member2 != gced".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_48.live()
                        }),
                    );
                    AssertHelper::op_assign(t_47.live(), a_46);
                }
            }
        }
    }
    {
        let mut member1 = rt::room!(BasicMember_GCed_50b4);
        BasicMember_GCed_50b4::ctor(
            &raw mut member1,
            cppgc_MakeGarbageCollected_GCed_AllocationHandle_ref_336_49947(Heap::GetAllocationHandle(heap)),
        );
        let mut member2 = rt::room!(BasicMember_GCed_50b4);
        BasicMember_GCed_50b4::ctor(
            &raw mut member2,
            cppgc_MakeGarbageCollected_GCed_AllocationHandle_ref_336_49947(Heap::GetAllocationHandle(heap)),
        );
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(op_ne_GCed_3931(&raw const member1, &raw const member2)),
                expected_result: true,
            };
            let _gtest_are__13 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_49, Message);
                    rt::temp!(t_52, string);
                    rt::temp!(t_51, AssertHelper);
                    Message::ctor(t_49.p());
                    let a_50 = t_49.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_51.p(),
                        TestPartResult::kNonFatalFailure,
                        string_view {
                            __data_: c"../../test/unittests/heap/cppgc/member-unittest.cc".as_ptr(),
                            __size_: 50,
                        },
                        410,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_52.p(),
                                &raw const gtest_are_.assertion_result,
                                c"member1 != member2".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_52.live()
                        }),
                    );
                    AssertHelper::op_assign(t_51.live(), a_50);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(op_ne_GCed_b2df(
                    &raw const member1,
                    BasicMember_GCed_50b4::Get(&raw const member2),
                )),
                expected_result: true,
            };
            let _gtest_are__14 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_53, Message);
                    rt::temp!(t_56, string);
                    rt::temp!(t_55, AssertHelper);
                    Message::ctor(t_53.p());
                    let a_54 = t_53.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_55.p(),
                        TestPartResult::kNonFatalFailure,
                        string_view {
                            __data_: c"../../test/unittests/heap/cppgc/member-unittest.cc".as_ptr(),
                            __size_: 50,
                        },
                        411,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_56.p(),
                                &raw const gtest_are_.assertion_result,
                                c"member1 != member2.Get()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_56.live()
                        }),
                    );
                    AssertHelper::op_assign(t_55.live(), a_54);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(op_eq_GCed_8276(&raw const member1, &raw const member2)),
                expected_result: false,
            };
            let _gtest_are__15 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_57, Message);
                    rt::temp!(t_60, string);
                    rt::temp!(t_59, AssertHelper);
                    Message::ctor(t_57.p());
                    let a_58 = t_57.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_59.p(),
                        TestPartResult::kNonFatalFailure,
                        string_view {
                            __data_: c"../../test/unittests/heap/cppgc/member-unittest.cc".as_ptr(),
                            __size_: 50,
                        },
                        412,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_60.p(),
                                &raw const gtest_are_.assertion_result,
                                c"member1 == member2".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_60.live()
                        }),
                    );
                    AssertHelper::op_assign(t_59.live(), a_58);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(op_eq_GCed_bd47(
                    &raw const member1,
                    BasicMember_GCed_50b4::Get(&raw const member2),
                )),
                expected_result: false,
            };
            let _gtest_are__16 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_61, Message);
                    rt::temp!(t_64, string);
                    rt::temp!(t_63, AssertHelper);
                    Message::ctor(t_61.p());
                    let a_62 = t_61.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_63.p(),
                        TestPartResult::kNonFatalFailure,
                        string_view {
                            __data_: c"../../test/unittests/heap/cppgc/member-unittest.cc".as_ptr(),
                            __size_: 50,
                        },
                        413,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_64.p(),
                                &raw const gtest_are_.assertion_result,
                                c"member1 == member2.Get()".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_64.live()
                        }),
                    );
                    AssertHelper::op_assign(t_63.live(), a_62);
                }
            }
        }
    }
}

pub unsafe fn EqualityTest_UntracedMember_WeakMember(heap: *mut Heap) {
    {
        let gced = cppgc_MakeGarbageCollected_GCed_AllocationHandle_ref_336_49947(Heap::GetAllocationHandle(heap));
        let mut member1 = rt::room!(BasicMember_GCed_50b4);
        BasicMember_GCed_50b4::ctor(&raw mut member1, gced);
        let mut member2 = rt::room!(BasicMember_GCed_4afd);
        BasicMember_GCed_4afd::ctor(&raw mut member2, gced);
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(op_eq_GCed_c6d0(&raw const member1, &raw const member2)),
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
                            __data_: c"../../test/unittests/heap/cppgc/member-unittest.cc".as_ptr(),
                            __size_: 50,
                        },
                        390,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_4.p(),
                                &raw const gtest_are_.assertion_result,
                                c"member1 == member2".as_ptr(),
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
                assertion_result: AssertionResult::new_bool_0(op_eq_GCed_bd47(&raw const member1, gced)),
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
                            __data_: c"../../test/unittests/heap/cppgc/member-unittest.cc".as_ptr(),
                            __size_: 50,
                        },
                        391,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_8.p(),
                                &raw const gtest_are_.assertion_result,
                                c"member1 == gced".as_ptr(),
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
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(op_eq_GCed_8da3(&raw const member2, gced)),
                expected_result: true,
            };
            let _gtest_are__3 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_9, Message);
                    rt::temp!(t_12, string);
                    rt::temp!(t_11, AssertHelper);
                    Message::ctor(t_9.p());
                    let a_10 = t_9.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_11.p(),
                        TestPartResult::kNonFatalFailure,
                        string_view {
                            __data_: c"../../test/unittests/heap/cppgc/member-unittest.cc".as_ptr(),
                            __size_: 50,
                        },
                        392,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_12.p(),
                                &raw const gtest_are_.assertion_result,
                                c"member2 == gced".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_12.live()
                        }),
                    );
                    AssertHelper::op_assign(t_11.live(), a_10);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(op_ne_GCed_2cce(&raw const member1, &raw const member2)),
                expected_result: false,
            };
            let _gtest_are__4 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_13, Message);
                    rt::temp!(t_16, string);
                    rt::temp!(t_15, AssertHelper);
                    Message::ctor(t_13.p());
                    let a_14 = t_13.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_15.p(),
                        TestPartResult::kNonFatalFailure,
                        string_view {
                            __data_: c"../../test/unittests/heap/cppgc/member-unittest.cc".as_ptr(),
                            __size_: 50,
                        },
                        393,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_16.p(),
                                &raw const gtest_are_.assertion_result,
                                c"member1 != member2".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_16.live()
                        }),
                    );
                    AssertHelper::op_assign(t_15.live(), a_14);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(op_ne_GCed_b2df(&raw const member1, gced)),
                expected_result: false,
            };
            let _gtest_are__5 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_17, Message);
                    rt::temp!(t_20, string);
                    rt::temp!(t_19, AssertHelper);
                    Message::ctor(t_17.p());
                    let a_18 = t_17.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_19.p(),
                        TestPartResult::kNonFatalFailure,
                        string_view {
                            __data_: c"../../test/unittests/heap/cppgc/member-unittest.cc".as_ptr(),
                            __size_: 50,
                        },
                        394,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_20.p(),
                                &raw const gtest_are_.assertion_result,
                                c"member1 != gced".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_20.live()
                        }),
                    );
                    AssertHelper::op_assign(t_19.live(), a_18);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(op_ne_GCed_060a(&raw const member2, gced)),
                expected_result: false,
            };
            let _gtest_are__6 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_21, Message);
                    rt::temp!(t_24, string);
                    rt::temp!(t_23, AssertHelper);
                    Message::ctor(t_21.p());
                    let a_22 = t_21.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_23.p(),
                        TestPartResult::kNonFatalFailure,
                        string_view {
                            __data_: c"../../test/unittests/heap/cppgc/member-unittest.cc".as_ptr(),
                            __size_: 50,
                        },
                        395,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_24.p(),
                                &raw const gtest_are_.assertion_result,
                                c"member2 != gced".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_24.live()
                        }),
                    );
                    AssertHelper::op_assign(t_23.live(), a_22);
                }
            }
        }
        BasicMember_GCed_4afd::op_assign_GCed_7651(&raw mut member2, &raw const member1);
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(op_eq_GCed_c6d0(&raw const member1, &raw const member2)),
                expected_result: true,
            };
            let _gtest_are__7 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_25, Message);
                    rt::temp!(t_28, string);
                    rt::temp!(t_27, AssertHelper);
                    Message::ctor(t_25.p());
                    let a_26 = t_25.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_27.p(),
                        TestPartResult::kNonFatalFailure,
                        string_view {
                            __data_: c"../../test/unittests/heap/cppgc/member-unittest.cc".as_ptr(),
                            __size_: 50,
                        },
                        398,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_28.p(),
                                &raw const gtest_are_.assertion_result,
                                c"member1 == member2".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_28.live()
                        }),
                    );
                    AssertHelper::op_assign(t_27.live(), a_26);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(op_eq_GCed_bd47(&raw const member1, gced)),
                expected_result: true,
            };
            let _gtest_are__8 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_29, Message);
                    rt::temp!(t_32, string);
                    rt::temp!(t_31, AssertHelper);
                    Message::ctor(t_29.p());
                    let a_30 = t_29.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_31.p(),
                        TestPartResult::kNonFatalFailure,
                        string_view {
                            __data_: c"../../test/unittests/heap/cppgc/member-unittest.cc".as_ptr(),
                            __size_: 50,
                        },
                        399,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_32.p(),
                                &raw const gtest_are_.assertion_result,
                                c"member1 == gced".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_32.live()
                        }),
                    );
                    AssertHelper::op_assign(t_31.live(), a_30);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(op_eq_GCed_8da3(&raw const member2, gced)),
                expected_result: true,
            };
            let _gtest_are__9 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_33, Message);
                    rt::temp!(t_36, string);
                    rt::temp!(t_35, AssertHelper);
                    Message::ctor(t_33.p());
                    let a_34 = t_33.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_35.p(),
                        TestPartResult::kNonFatalFailure,
                        string_view {
                            __data_: c"../../test/unittests/heap/cppgc/member-unittest.cc".as_ptr(),
                            __size_: 50,
                        },
                        400,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_36.p(),
                                &raw const gtest_are_.assertion_result,
                                c"member2 == gced".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_36.live()
                        }),
                    );
                    AssertHelper::op_assign(t_35.live(), a_34);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(op_ne_GCed_2cce(&raw const member1, &raw const member2)),
                expected_result: false,
            };
            let _gtest_are__10 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_37, Message);
                    rt::temp!(t_40, string);
                    rt::temp!(t_39, AssertHelper);
                    Message::ctor(t_37.p());
                    let a_38 = t_37.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_39.p(),
                        TestPartResult::kNonFatalFailure,
                        string_view {
                            __data_: c"../../test/unittests/heap/cppgc/member-unittest.cc".as_ptr(),
                            __size_: 50,
                        },
                        401,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_40.p(),
                                &raw const gtest_are_.assertion_result,
                                c"member1 != member2".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_40.live()
                        }),
                    );
                    AssertHelper::op_assign(t_39.live(), a_38);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(op_ne_GCed_b2df(&raw const member1, gced)),
                expected_result: false,
            };
            let _gtest_are__11 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_41, Message);
                    rt::temp!(t_44, string);
                    rt::temp!(t_43, AssertHelper);
                    Message::ctor(t_41.p());
                    let a_42 = t_41.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_43.p(),
                        TestPartResult::kNonFatalFailure,
                        string_view {
                            __data_: c"../../test/unittests/heap/cppgc/member-unittest.cc".as_ptr(),
                            __size_: 50,
                        },
                        402,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_44.p(),
                                &raw const gtest_are_.assertion_result,
                                c"member1 != gced".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_44.live()
                        }),
                    );
                    AssertHelper::op_assign(t_43.live(), a_42);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(op_ne_GCed_060a(&raw const member2, gced)),
                expected_result: false,
            };
            let _gtest_are__12 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_45, Message);
                    rt::temp!(t_48, string);
                    rt::temp!(t_47, AssertHelper);
                    Message::ctor(t_45.p());
                    let a_46 = t_45.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_47.p(),
                        TestPartResult::kNonFatalFailure,
                        string_view {
                            __data_: c"../../test/unittests/heap/cppgc/member-unittest.cc".as_ptr(),
                            __size_: 50,
                        },
                        403,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_48.p(),
                                &raw const gtest_are_.assertion_result,
                                c"member2 != gced".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_48.live()
                        }),
                    );
                    AssertHelper::op_assign(t_47.live(), a_46);
                }
            }
        }
    }
    {
        let mut member1 = rt::room!(BasicMember_GCed_50b4);
        BasicMember_GCed_50b4::ctor(
            &raw mut member1,
            cppgc_MakeGarbageCollected_GCed_AllocationHandle_ref_336_49947(Heap::GetAllocationHandle(heap)),
        );
        let mut member2 = rt::room!(BasicMember_GCed_4afd);
        BasicMember_GCed_4afd::ctor(
            &raw mut member2,
            cppgc_MakeGarbageCollected_GCed_AllocationHandle_ref_336_49947(Heap::GetAllocationHandle(heap)),
        );
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(op_ne_GCed_2cce(&raw const member1, &raw const member2)),
                expected_result: true,
            };
            let _gtest_are__13 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_49, Message);
                    rt::temp!(t_52, string);
                    rt::temp!(t_51, AssertHelper);
                    Message::ctor(t_49.p());
                    let a_50 = t_49.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_51.p(),
                        TestPartResult::kNonFatalFailure,
                        string_view {
                            __data_: c"../../test/unittests/heap/cppgc/member-unittest.cc".as_ptr(),
                            __size_: 50,
                        },
                        410,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_52.p(),
                                &raw const gtest_are_.assertion_result,
                                c"member1 != member2".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_52.live()
                        }),
                    );
                    AssertHelper::op_assign(t_51.live(), a_50);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(op_ne_GCed_b2df(
                    &raw const member1,
                    BasicMember_GCed_4afd::Get(&raw const member2),
                )),
                expected_result: true,
            };
            let _gtest_are__14 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_53, Message);
                    rt::temp!(t_56, string);
                    rt::temp!(t_55, AssertHelper);
                    Message::ctor(t_53.p());
                    let a_54 = t_53.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_55.p(),
                        TestPartResult::kNonFatalFailure,
                        string_view {
                            __data_: c"../../test/unittests/heap/cppgc/member-unittest.cc".as_ptr(),
                            __size_: 50,
                        },
                        411,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_56.p(),
                                &raw const gtest_are_.assertion_result,
                                c"member1 != member2.Get()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_56.live()
                        }),
                    );
                    AssertHelper::op_assign(t_55.live(), a_54);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(op_eq_GCed_c6d0(&raw const member1, &raw const member2)),
                expected_result: false,
            };
            let _gtest_are__15 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_57, Message);
                    rt::temp!(t_60, string);
                    rt::temp!(t_59, AssertHelper);
                    Message::ctor(t_57.p());
                    let a_58 = t_57.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_59.p(),
                        TestPartResult::kNonFatalFailure,
                        string_view {
                            __data_: c"../../test/unittests/heap/cppgc/member-unittest.cc".as_ptr(),
                            __size_: 50,
                        },
                        412,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_60.p(),
                                &raw const gtest_are_.assertion_result,
                                c"member1 == member2".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_60.live()
                        }),
                    );
                    AssertHelper::op_assign(t_59.live(), a_58);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(op_eq_GCed_bd47(
                    &raw const member1,
                    BasicMember_GCed_4afd::Get(&raw const member2),
                )),
                expected_result: false,
            };
            let _gtest_are__16 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_61, Message);
                    rt::temp!(t_64, string);
                    rt::temp!(t_63, AssertHelper);
                    Message::ctor(t_61.p());
                    let a_62 = t_61.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_63.p(),
                        TestPartResult::kNonFatalFailure,
                        string_view {
                            __data_: c"../../test/unittests/heap/cppgc/member-unittest.cc".as_ptr(),
                            __size_: 50,
                        },
                        413,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_64.p(),
                                &raw const gtest_are_.assertion_result,
                                c"member1 == member2.Get()".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_64.live()
                        }),
                    );
                    AssertHelper::op_assign(t_63.live(), a_62);
                }
            }
        }
    }
}

pub unsafe fn EqualityTest_WeakMember_Member(heap: *mut Heap) {
    {
        let gced = cppgc_MakeGarbageCollected_GCed_AllocationHandle_ref_336_49947(Heap::GetAllocationHandle(heap));
        let mut member1 = rt::room!(BasicMember_GCed_4afd);
        BasicMember_GCed_4afd::ctor(&raw mut member1, gced);
        let mut member2 = rt::room!(BasicMember_GCed_990e);
        BasicMember_GCed_990e::ctor(&raw mut member2, gced);
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(op_eq_GCed_31bb(&raw const member1, &raw const member2)),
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
                            __data_: c"../../test/unittests/heap/cppgc/member-unittest.cc".as_ptr(),
                            __size_: 50,
                        },
                        390,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_4.p(),
                                &raw const gtest_are_.assertion_result,
                                c"member1 == member2".as_ptr(),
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
                assertion_result: AssertionResult::new_bool_0(op_eq_GCed_8da3(&raw const member1, gced)),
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
                            __data_: c"../../test/unittests/heap/cppgc/member-unittest.cc".as_ptr(),
                            __size_: 50,
                        },
                        391,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_8.p(),
                                &raw const gtest_are_.assertion_result,
                                c"member1 == gced".as_ptr(),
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
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(op_eq_GCed_0eb9(&raw const member2, gced)),
                expected_result: true,
            };
            let _gtest_are__3 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_9, Message);
                    rt::temp!(t_12, string);
                    rt::temp!(t_11, AssertHelper);
                    Message::ctor(t_9.p());
                    let a_10 = t_9.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_11.p(),
                        TestPartResult::kNonFatalFailure,
                        string_view {
                            __data_: c"../../test/unittests/heap/cppgc/member-unittest.cc".as_ptr(),
                            __size_: 50,
                        },
                        392,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_12.p(),
                                &raw const gtest_are_.assertion_result,
                                c"member2 == gced".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_12.live()
                        }),
                    );
                    AssertHelper::op_assign(t_11.live(), a_10);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(op_ne_GCed_e64c(&raw const member1, &raw const member2)),
                expected_result: false,
            };
            let _gtest_are__4 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_13, Message);
                    rt::temp!(t_16, string);
                    rt::temp!(t_15, AssertHelper);
                    Message::ctor(t_13.p());
                    let a_14 = t_13.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_15.p(),
                        TestPartResult::kNonFatalFailure,
                        string_view {
                            __data_: c"../../test/unittests/heap/cppgc/member-unittest.cc".as_ptr(),
                            __size_: 50,
                        },
                        393,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_16.p(),
                                &raw const gtest_are_.assertion_result,
                                c"member1 != member2".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_16.live()
                        }),
                    );
                    AssertHelper::op_assign(t_15.live(), a_14);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(op_ne_GCed_060a(&raw const member1, gced)),
                expected_result: false,
            };
            let _gtest_are__5 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_17, Message);
                    rt::temp!(t_20, string);
                    rt::temp!(t_19, AssertHelper);
                    Message::ctor(t_17.p());
                    let a_18 = t_17.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_19.p(),
                        TestPartResult::kNonFatalFailure,
                        string_view {
                            __data_: c"../../test/unittests/heap/cppgc/member-unittest.cc".as_ptr(),
                            __size_: 50,
                        },
                        394,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_20.p(),
                                &raw const gtest_are_.assertion_result,
                                c"member1 != gced".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_20.live()
                        }),
                    );
                    AssertHelper::op_assign(t_19.live(), a_18);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(op_ne_GCed_5a35(&raw const member2, gced)),
                expected_result: false,
            };
            let _gtest_are__6 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_21, Message);
                    rt::temp!(t_24, string);
                    rt::temp!(t_23, AssertHelper);
                    Message::ctor(t_21.p());
                    let a_22 = t_21.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_23.p(),
                        TestPartResult::kNonFatalFailure,
                        string_view {
                            __data_: c"../../test/unittests/heap/cppgc/member-unittest.cc".as_ptr(),
                            __size_: 50,
                        },
                        395,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_24.p(),
                                &raw const gtest_are_.assertion_result,
                                c"member2 != gced".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_24.live()
                        }),
                    );
                    AssertHelper::op_assign(t_23.live(), a_22);
                }
            }
        }
        BasicMember_GCed_990e::op_assign_GCed_21e0(&raw mut member2, &raw const member1);
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(op_eq_GCed_31bb(&raw const member1, &raw const member2)),
                expected_result: true,
            };
            let _gtest_are__7 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_25, Message);
                    rt::temp!(t_28, string);
                    rt::temp!(t_27, AssertHelper);
                    Message::ctor(t_25.p());
                    let a_26 = t_25.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_27.p(),
                        TestPartResult::kNonFatalFailure,
                        string_view {
                            __data_: c"../../test/unittests/heap/cppgc/member-unittest.cc".as_ptr(),
                            __size_: 50,
                        },
                        398,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_28.p(),
                                &raw const gtest_are_.assertion_result,
                                c"member1 == member2".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_28.live()
                        }),
                    );
                    AssertHelper::op_assign(t_27.live(), a_26);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(op_eq_GCed_8da3(&raw const member1, gced)),
                expected_result: true,
            };
            let _gtest_are__8 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_29, Message);
                    rt::temp!(t_32, string);
                    rt::temp!(t_31, AssertHelper);
                    Message::ctor(t_29.p());
                    let a_30 = t_29.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_31.p(),
                        TestPartResult::kNonFatalFailure,
                        string_view {
                            __data_: c"../../test/unittests/heap/cppgc/member-unittest.cc".as_ptr(),
                            __size_: 50,
                        },
                        399,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_32.p(),
                                &raw const gtest_are_.assertion_result,
                                c"member1 == gced".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_32.live()
                        }),
                    );
                    AssertHelper::op_assign(t_31.live(), a_30);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(op_eq_GCed_0eb9(&raw const member2, gced)),
                expected_result: true,
            };
            let _gtest_are__9 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_33, Message);
                    rt::temp!(t_36, string);
                    rt::temp!(t_35, AssertHelper);
                    Message::ctor(t_33.p());
                    let a_34 = t_33.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_35.p(),
                        TestPartResult::kNonFatalFailure,
                        string_view {
                            __data_: c"../../test/unittests/heap/cppgc/member-unittest.cc".as_ptr(),
                            __size_: 50,
                        },
                        400,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_36.p(),
                                &raw const gtest_are_.assertion_result,
                                c"member2 == gced".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_36.live()
                        }),
                    );
                    AssertHelper::op_assign(t_35.live(), a_34);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(op_ne_GCed_e64c(&raw const member1, &raw const member2)),
                expected_result: false,
            };
            let _gtest_are__10 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_37, Message);
                    rt::temp!(t_40, string);
                    rt::temp!(t_39, AssertHelper);
                    Message::ctor(t_37.p());
                    let a_38 = t_37.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_39.p(),
                        TestPartResult::kNonFatalFailure,
                        string_view {
                            __data_: c"../../test/unittests/heap/cppgc/member-unittest.cc".as_ptr(),
                            __size_: 50,
                        },
                        401,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_40.p(),
                                &raw const gtest_are_.assertion_result,
                                c"member1 != member2".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_40.live()
                        }),
                    );
                    AssertHelper::op_assign(t_39.live(), a_38);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(op_ne_GCed_060a(&raw const member1, gced)),
                expected_result: false,
            };
            let _gtest_are__11 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_41, Message);
                    rt::temp!(t_44, string);
                    rt::temp!(t_43, AssertHelper);
                    Message::ctor(t_41.p());
                    let a_42 = t_41.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_43.p(),
                        TestPartResult::kNonFatalFailure,
                        string_view {
                            __data_: c"../../test/unittests/heap/cppgc/member-unittest.cc".as_ptr(),
                            __size_: 50,
                        },
                        402,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_44.p(),
                                &raw const gtest_are_.assertion_result,
                                c"member1 != gced".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_44.live()
                        }),
                    );
                    AssertHelper::op_assign(t_43.live(), a_42);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(op_ne_GCed_5a35(&raw const member2, gced)),
                expected_result: false,
            };
            let _gtest_are__12 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_45, Message);
                    rt::temp!(t_48, string);
                    rt::temp!(t_47, AssertHelper);
                    Message::ctor(t_45.p());
                    let a_46 = t_45.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_47.p(),
                        TestPartResult::kNonFatalFailure,
                        string_view {
                            __data_: c"../../test/unittests/heap/cppgc/member-unittest.cc".as_ptr(),
                            __size_: 50,
                        },
                        403,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_48.p(),
                                &raw const gtest_are_.assertion_result,
                                c"member2 != gced".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_48.live()
                        }),
                    );
                    AssertHelper::op_assign(t_47.live(), a_46);
                }
            }
        }
    }
    {
        let mut member1 = rt::room!(BasicMember_GCed_4afd);
        BasicMember_GCed_4afd::ctor(
            &raw mut member1,
            cppgc_MakeGarbageCollected_GCed_AllocationHandle_ref_336_49947(Heap::GetAllocationHandle(heap)),
        );
        let mut member2 = rt::room!(BasicMember_GCed_990e);
        BasicMember_GCed_990e::ctor(
            &raw mut member2,
            cppgc_MakeGarbageCollected_GCed_AllocationHandle_ref_336_49947(Heap::GetAllocationHandle(heap)),
        );
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(op_ne_GCed_e64c(&raw const member1, &raw const member2)),
                expected_result: true,
            };
            let _gtest_are__13 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_49, Message);
                    rt::temp!(t_52, string);
                    rt::temp!(t_51, AssertHelper);
                    Message::ctor(t_49.p());
                    let a_50 = t_49.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_51.p(),
                        TestPartResult::kNonFatalFailure,
                        string_view {
                            __data_: c"../../test/unittests/heap/cppgc/member-unittest.cc".as_ptr(),
                            __size_: 50,
                        },
                        410,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_52.p(),
                                &raw const gtest_are_.assertion_result,
                                c"member1 != member2".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_52.live()
                        }),
                    );
                    AssertHelper::op_assign(t_51.live(), a_50);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(op_ne_GCed_060a(
                    &raw const member1,
                    BasicMember_GCed_990e::Get(&raw const member2),
                )),
                expected_result: true,
            };
            let _gtest_are__14 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_53, Message);
                    rt::temp!(t_56, string);
                    rt::temp!(t_55, AssertHelper);
                    Message::ctor(t_53.p());
                    let a_54 = t_53.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_55.p(),
                        TestPartResult::kNonFatalFailure,
                        string_view {
                            __data_: c"../../test/unittests/heap/cppgc/member-unittest.cc".as_ptr(),
                            __size_: 50,
                        },
                        411,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_56.p(),
                                &raw const gtest_are_.assertion_result,
                                c"member1 != member2.Get()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_56.live()
                        }),
                    );
                    AssertHelper::op_assign(t_55.live(), a_54);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(op_eq_GCed_31bb(&raw const member1, &raw const member2)),
                expected_result: false,
            };
            let _gtest_are__15 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_57, Message);
                    rt::temp!(t_60, string);
                    rt::temp!(t_59, AssertHelper);
                    Message::ctor(t_57.p());
                    let a_58 = t_57.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_59.p(),
                        TestPartResult::kNonFatalFailure,
                        string_view {
                            __data_: c"../../test/unittests/heap/cppgc/member-unittest.cc".as_ptr(),
                            __size_: 50,
                        },
                        412,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_60.p(),
                                &raw const gtest_are_.assertion_result,
                                c"member1 == member2".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_60.live()
                        }),
                    );
                    AssertHelper::op_assign(t_59.live(), a_58);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(op_eq_GCed_8da3(
                    &raw const member1,
                    BasicMember_GCed_990e::Get(&raw const member2),
                )),
                expected_result: false,
            };
            let _gtest_are__16 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_61, Message);
                    rt::temp!(t_64, string);
                    rt::temp!(t_63, AssertHelper);
                    Message::ctor(t_61.p());
                    let a_62 = t_61.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_63.p(),
                        TestPartResult::kNonFatalFailure,
                        string_view {
                            __data_: c"../../test/unittests/heap/cppgc/member-unittest.cc".as_ptr(),
                            __size_: 50,
                        },
                        413,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_64.p(),
                                &raw const gtest_are_.assertion_result,
                                c"member1 == member2.Get()".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_64.live()
                        }),
                    );
                    AssertHelper::op_assign(t_63.live(), a_62);
                }
            }
        }
    }
}

pub unsafe fn EqualityTest_WeakMember_UntracedMember(heap: *mut Heap) {
    {
        let gced = cppgc_MakeGarbageCollected_GCed_AllocationHandle_ref_336_49947(Heap::GetAllocationHandle(heap));
        let mut member1 = rt::room!(BasicMember_GCed_4afd);
        BasicMember_GCed_4afd::ctor(&raw mut member1, gced);
        let mut member2 = rt::room!(BasicMember_GCed_50b4);
        BasicMember_GCed_50b4::ctor(&raw mut member2, gced);
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(op_eq_GCed_27a0(&raw const member1, &raw const member2)),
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
                            __data_: c"../../test/unittests/heap/cppgc/member-unittest.cc".as_ptr(),
                            __size_: 50,
                        },
                        390,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_4.p(),
                                &raw const gtest_are_.assertion_result,
                                c"member1 == member2".as_ptr(),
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
                assertion_result: AssertionResult::new_bool_0(op_eq_GCed_8da3(&raw const member1, gced)),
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
                            __data_: c"../../test/unittests/heap/cppgc/member-unittest.cc".as_ptr(),
                            __size_: 50,
                        },
                        391,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_8.p(),
                                &raw const gtest_are_.assertion_result,
                                c"member1 == gced".as_ptr(),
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
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(op_eq_GCed_bd47(&raw const member2, gced)),
                expected_result: true,
            };
            let _gtest_are__3 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_9, Message);
                    rt::temp!(t_12, string);
                    rt::temp!(t_11, AssertHelper);
                    Message::ctor(t_9.p());
                    let a_10 = t_9.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_11.p(),
                        TestPartResult::kNonFatalFailure,
                        string_view {
                            __data_: c"../../test/unittests/heap/cppgc/member-unittest.cc".as_ptr(),
                            __size_: 50,
                        },
                        392,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_12.p(),
                                &raw const gtest_are_.assertion_result,
                                c"member2 == gced".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_12.live()
                        }),
                    );
                    AssertHelper::op_assign(t_11.live(), a_10);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(op_ne_GCed_a395(&raw const member1, &raw const member2)),
                expected_result: false,
            };
            let _gtest_are__4 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_13, Message);
                    rt::temp!(t_16, string);
                    rt::temp!(t_15, AssertHelper);
                    Message::ctor(t_13.p());
                    let a_14 = t_13.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_15.p(),
                        TestPartResult::kNonFatalFailure,
                        string_view {
                            __data_: c"../../test/unittests/heap/cppgc/member-unittest.cc".as_ptr(),
                            __size_: 50,
                        },
                        393,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_16.p(),
                                &raw const gtest_are_.assertion_result,
                                c"member1 != member2".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_16.live()
                        }),
                    );
                    AssertHelper::op_assign(t_15.live(), a_14);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(op_ne_GCed_060a(&raw const member1, gced)),
                expected_result: false,
            };
            let _gtest_are__5 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_17, Message);
                    rt::temp!(t_20, string);
                    rt::temp!(t_19, AssertHelper);
                    Message::ctor(t_17.p());
                    let a_18 = t_17.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_19.p(),
                        TestPartResult::kNonFatalFailure,
                        string_view {
                            __data_: c"../../test/unittests/heap/cppgc/member-unittest.cc".as_ptr(),
                            __size_: 50,
                        },
                        394,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_20.p(),
                                &raw const gtest_are_.assertion_result,
                                c"member1 != gced".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_20.live()
                        }),
                    );
                    AssertHelper::op_assign(t_19.live(), a_18);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(op_ne_GCed_b2df(&raw const member2, gced)),
                expected_result: false,
            };
            let _gtest_are__6 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_21, Message);
                    rt::temp!(t_24, string);
                    rt::temp!(t_23, AssertHelper);
                    Message::ctor(t_21.p());
                    let a_22 = t_21.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_23.p(),
                        TestPartResult::kNonFatalFailure,
                        string_view {
                            __data_: c"../../test/unittests/heap/cppgc/member-unittest.cc".as_ptr(),
                            __size_: 50,
                        },
                        395,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_24.p(),
                                &raw const gtest_are_.assertion_result,
                                c"member2 != gced".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_24.live()
                        }),
                    );
                    AssertHelper::op_assign(t_23.live(), a_22);
                }
            }
        }
        BasicMember_GCed_50b4::op_assign_GCed_b4c0(&raw mut member2, &raw const member1);
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(op_eq_GCed_27a0(&raw const member1, &raw const member2)),
                expected_result: true,
            };
            let _gtest_are__7 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_25, Message);
                    rt::temp!(t_28, string);
                    rt::temp!(t_27, AssertHelper);
                    Message::ctor(t_25.p());
                    let a_26 = t_25.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_27.p(),
                        TestPartResult::kNonFatalFailure,
                        string_view {
                            __data_: c"../../test/unittests/heap/cppgc/member-unittest.cc".as_ptr(),
                            __size_: 50,
                        },
                        398,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_28.p(),
                                &raw const gtest_are_.assertion_result,
                                c"member1 == member2".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_28.live()
                        }),
                    );
                    AssertHelper::op_assign(t_27.live(), a_26);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(op_eq_GCed_8da3(&raw const member1, gced)),
                expected_result: true,
            };
            let _gtest_are__8 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_29, Message);
                    rt::temp!(t_32, string);
                    rt::temp!(t_31, AssertHelper);
                    Message::ctor(t_29.p());
                    let a_30 = t_29.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_31.p(),
                        TestPartResult::kNonFatalFailure,
                        string_view {
                            __data_: c"../../test/unittests/heap/cppgc/member-unittest.cc".as_ptr(),
                            __size_: 50,
                        },
                        399,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_32.p(),
                                &raw const gtest_are_.assertion_result,
                                c"member1 == gced".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_32.live()
                        }),
                    );
                    AssertHelper::op_assign(t_31.live(), a_30);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(op_eq_GCed_bd47(&raw const member2, gced)),
                expected_result: true,
            };
            let _gtest_are__9 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_33, Message);
                    rt::temp!(t_36, string);
                    rt::temp!(t_35, AssertHelper);
                    Message::ctor(t_33.p());
                    let a_34 = t_33.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_35.p(),
                        TestPartResult::kNonFatalFailure,
                        string_view {
                            __data_: c"../../test/unittests/heap/cppgc/member-unittest.cc".as_ptr(),
                            __size_: 50,
                        },
                        400,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_36.p(),
                                &raw const gtest_are_.assertion_result,
                                c"member2 == gced".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_36.live()
                        }),
                    );
                    AssertHelper::op_assign(t_35.live(), a_34);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(op_ne_GCed_a395(&raw const member1, &raw const member2)),
                expected_result: false,
            };
            let _gtest_are__10 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_37, Message);
                    rt::temp!(t_40, string);
                    rt::temp!(t_39, AssertHelper);
                    Message::ctor(t_37.p());
                    let a_38 = t_37.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_39.p(),
                        TestPartResult::kNonFatalFailure,
                        string_view {
                            __data_: c"../../test/unittests/heap/cppgc/member-unittest.cc".as_ptr(),
                            __size_: 50,
                        },
                        401,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_40.p(),
                                &raw const gtest_are_.assertion_result,
                                c"member1 != member2".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_40.live()
                        }),
                    );
                    AssertHelper::op_assign(t_39.live(), a_38);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(op_ne_GCed_060a(&raw const member1, gced)),
                expected_result: false,
            };
            let _gtest_are__11 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_41, Message);
                    rt::temp!(t_44, string);
                    rt::temp!(t_43, AssertHelper);
                    Message::ctor(t_41.p());
                    let a_42 = t_41.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_43.p(),
                        TestPartResult::kNonFatalFailure,
                        string_view {
                            __data_: c"../../test/unittests/heap/cppgc/member-unittest.cc".as_ptr(),
                            __size_: 50,
                        },
                        402,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_44.p(),
                                &raw const gtest_are_.assertion_result,
                                c"member1 != gced".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_44.live()
                        }),
                    );
                    AssertHelper::op_assign(t_43.live(), a_42);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(op_ne_GCed_b2df(&raw const member2, gced)),
                expected_result: false,
            };
            let _gtest_are__12 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_45, Message);
                    rt::temp!(t_48, string);
                    rt::temp!(t_47, AssertHelper);
                    Message::ctor(t_45.p());
                    let a_46 = t_45.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_47.p(),
                        TestPartResult::kNonFatalFailure,
                        string_view {
                            __data_: c"../../test/unittests/heap/cppgc/member-unittest.cc".as_ptr(),
                            __size_: 50,
                        },
                        403,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_48.p(),
                                &raw const gtest_are_.assertion_result,
                                c"member2 != gced".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_48.live()
                        }),
                    );
                    AssertHelper::op_assign(t_47.live(), a_46);
                }
            }
        }
    }
    {
        let mut member1 = rt::room!(BasicMember_GCed_4afd);
        BasicMember_GCed_4afd::ctor(
            &raw mut member1,
            cppgc_MakeGarbageCollected_GCed_AllocationHandle_ref_336_49947(Heap::GetAllocationHandle(heap)),
        );
        let mut member2 = rt::room!(BasicMember_GCed_50b4);
        BasicMember_GCed_50b4::ctor(
            &raw mut member2,
            cppgc_MakeGarbageCollected_GCed_AllocationHandle_ref_336_49947(Heap::GetAllocationHandle(heap)),
        );
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(op_ne_GCed_a395(&raw const member1, &raw const member2)),
                expected_result: true,
            };
            let _gtest_are__13 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_49, Message);
                    rt::temp!(t_52, string);
                    rt::temp!(t_51, AssertHelper);
                    Message::ctor(t_49.p());
                    let a_50 = t_49.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_51.p(),
                        TestPartResult::kNonFatalFailure,
                        string_view {
                            __data_: c"../../test/unittests/heap/cppgc/member-unittest.cc".as_ptr(),
                            __size_: 50,
                        },
                        410,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_52.p(),
                                &raw const gtest_are_.assertion_result,
                                c"member1 != member2".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_52.live()
                        }),
                    );
                    AssertHelper::op_assign(t_51.live(), a_50);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(op_ne_GCed_060a(
                    &raw const member1,
                    BasicMember_GCed_50b4::Get(&raw const member2),
                )),
                expected_result: true,
            };
            let _gtest_are__14 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_53, Message);
                    rt::temp!(t_56, string);
                    rt::temp!(t_55, AssertHelper);
                    Message::ctor(t_53.p());
                    let a_54 = t_53.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_55.p(),
                        TestPartResult::kNonFatalFailure,
                        string_view {
                            __data_: c"../../test/unittests/heap/cppgc/member-unittest.cc".as_ptr(),
                            __size_: 50,
                        },
                        411,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_56.p(),
                                &raw const gtest_are_.assertion_result,
                                c"member1 != member2.Get()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_56.live()
                        }),
                    );
                    AssertHelper::op_assign(t_55.live(), a_54);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(op_eq_GCed_27a0(&raw const member1, &raw const member2)),
                expected_result: false,
            };
            let _gtest_are__15 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_57, Message);
                    rt::temp!(t_60, string);
                    rt::temp!(t_59, AssertHelper);
                    Message::ctor(t_57.p());
                    let a_58 = t_57.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_59.p(),
                        TestPartResult::kNonFatalFailure,
                        string_view {
                            __data_: c"../../test/unittests/heap/cppgc/member-unittest.cc".as_ptr(),
                            __size_: 50,
                        },
                        412,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_60.p(),
                                &raw const gtest_are_.assertion_result,
                                c"member1 == member2".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_60.live()
                        }),
                    );
                    AssertHelper::op_assign(t_59.live(), a_58);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(op_eq_GCed_8da3(
                    &raw const member1,
                    BasicMember_GCed_50b4::Get(&raw const member2),
                )),
                expected_result: false,
            };
            let _gtest_are__16 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_61, Message);
                    rt::temp!(t_64, string);
                    rt::temp!(t_63, AssertHelper);
                    Message::ctor(t_61.p());
                    let a_62 = t_61.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_63.p(),
                        TestPartResult::kNonFatalFailure,
                        string_view {
                            __data_: c"../../test/unittests/heap/cppgc/member-unittest.cc".as_ptr(),
                            __size_: 50,
                        },
                        413,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_64.p(),
                                &raw const gtest_are_.assertion_result,
                                c"member1 == member2.Get()".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_64.live()
                        }),
                    );
                    AssertHelper::op_assign(t_63.live(), a_62);
                }
            }
        }
    }
}

pub unsafe fn EqualityTest_WeakMember_WeakMember(heap: *mut Heap) {
    {
        let gced = cppgc_MakeGarbageCollected_GCed_AllocationHandle_ref_336_49947(Heap::GetAllocationHandle(heap));
        let mut member1 = rt::room!(BasicMember_GCed_4afd);
        BasicMember_GCed_4afd::ctor(&raw mut member1, gced);
        let mut member2 = rt::room!(BasicMember_GCed_4afd);
        BasicMember_GCed_4afd::ctor(&raw mut member2, gced);
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(op_eq_GCed_6150(&raw const member1, &raw const member2)),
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
                            __data_: c"../../test/unittests/heap/cppgc/member-unittest.cc".as_ptr(),
                            __size_: 50,
                        },
                        390,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_4.p(),
                                &raw const gtest_are_.assertion_result,
                                c"member1 == member2".as_ptr(),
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
                assertion_result: AssertionResult::new_bool_0(op_eq_GCed_8da3(&raw const member1, gced)),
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
                            __data_: c"../../test/unittests/heap/cppgc/member-unittest.cc".as_ptr(),
                            __size_: 50,
                        },
                        391,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_8.p(),
                                &raw const gtest_are_.assertion_result,
                                c"member1 == gced".as_ptr(),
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
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(op_eq_GCed_8da3(&raw const member2, gced)),
                expected_result: true,
            };
            let _gtest_are__3 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_9, Message);
                    rt::temp!(t_12, string);
                    rt::temp!(t_11, AssertHelper);
                    Message::ctor(t_9.p());
                    let a_10 = t_9.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_11.p(),
                        TestPartResult::kNonFatalFailure,
                        string_view {
                            __data_: c"../../test/unittests/heap/cppgc/member-unittest.cc".as_ptr(),
                            __size_: 50,
                        },
                        392,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_12.p(),
                                &raw const gtest_are_.assertion_result,
                                c"member2 == gced".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_12.live()
                        }),
                    );
                    AssertHelper::op_assign(t_11.live(), a_10);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(op_ne_GCed_91cb(&raw const member1, &raw const member2)),
                expected_result: false,
            };
            let _gtest_are__4 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_13, Message);
                    rt::temp!(t_16, string);
                    rt::temp!(t_15, AssertHelper);
                    Message::ctor(t_13.p());
                    let a_14 = t_13.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_15.p(),
                        TestPartResult::kNonFatalFailure,
                        string_view {
                            __data_: c"../../test/unittests/heap/cppgc/member-unittest.cc".as_ptr(),
                            __size_: 50,
                        },
                        393,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_16.p(),
                                &raw const gtest_are_.assertion_result,
                                c"member1 != member2".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_16.live()
                        }),
                    );
                    AssertHelper::op_assign(t_15.live(), a_14);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(op_ne_GCed_060a(&raw const member1, gced)),
                expected_result: false,
            };
            let _gtest_are__5 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_17, Message);
                    rt::temp!(t_20, string);
                    rt::temp!(t_19, AssertHelper);
                    Message::ctor(t_17.p());
                    let a_18 = t_17.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_19.p(),
                        TestPartResult::kNonFatalFailure,
                        string_view {
                            __data_: c"../../test/unittests/heap/cppgc/member-unittest.cc".as_ptr(),
                            __size_: 50,
                        },
                        394,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_20.p(),
                                &raw const gtest_are_.assertion_result,
                                c"member1 != gced".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_20.live()
                        }),
                    );
                    AssertHelper::op_assign(t_19.live(), a_18);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(op_ne_GCed_060a(&raw const member2, gced)),
                expected_result: false,
            };
            let _gtest_are__6 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_21, Message);
                    rt::temp!(t_24, string);
                    rt::temp!(t_23, AssertHelper);
                    Message::ctor(t_21.p());
                    let a_22 = t_21.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_23.p(),
                        TestPartResult::kNonFatalFailure,
                        string_view {
                            __data_: c"../../test/unittests/heap/cppgc/member-unittest.cc".as_ptr(),
                            __size_: 50,
                        },
                        395,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_24.p(),
                                &raw const gtest_are_.assertion_result,
                                c"member2 != gced".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_24.live()
                        }),
                    );
                    AssertHelper::op_assign(t_23.live(), a_22);
                }
            }
        }
        BasicMember_GCed_4afd::internal_op_assign_BasicMember_GCed_4afd_ref_2a42c(&raw mut member2, &raw const member1);
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(op_eq_GCed_6150(&raw const member1, &raw const member2)),
                expected_result: true,
            };
            let _gtest_are__7 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_25, Message);
                    rt::temp!(t_28, string);
                    rt::temp!(t_27, AssertHelper);
                    Message::ctor(t_25.p());
                    let a_26 = t_25.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_27.p(),
                        TestPartResult::kNonFatalFailure,
                        string_view {
                            __data_: c"../../test/unittests/heap/cppgc/member-unittest.cc".as_ptr(),
                            __size_: 50,
                        },
                        398,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_28.p(),
                                &raw const gtest_are_.assertion_result,
                                c"member1 == member2".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_28.live()
                        }),
                    );
                    AssertHelper::op_assign(t_27.live(), a_26);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(op_eq_GCed_8da3(&raw const member1, gced)),
                expected_result: true,
            };
            let _gtest_are__8 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_29, Message);
                    rt::temp!(t_32, string);
                    rt::temp!(t_31, AssertHelper);
                    Message::ctor(t_29.p());
                    let a_30 = t_29.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_31.p(),
                        TestPartResult::kNonFatalFailure,
                        string_view {
                            __data_: c"../../test/unittests/heap/cppgc/member-unittest.cc".as_ptr(),
                            __size_: 50,
                        },
                        399,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_32.p(),
                                &raw const gtest_are_.assertion_result,
                                c"member1 == gced".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_32.live()
                        }),
                    );
                    AssertHelper::op_assign(t_31.live(), a_30);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(op_eq_GCed_8da3(&raw const member2, gced)),
                expected_result: true,
            };
            let _gtest_are__9 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_33, Message);
                    rt::temp!(t_36, string);
                    rt::temp!(t_35, AssertHelper);
                    Message::ctor(t_33.p());
                    let a_34 = t_33.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_35.p(),
                        TestPartResult::kNonFatalFailure,
                        string_view {
                            __data_: c"../../test/unittests/heap/cppgc/member-unittest.cc".as_ptr(),
                            __size_: 50,
                        },
                        400,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_36.p(),
                                &raw const gtest_are_.assertion_result,
                                c"member2 == gced".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_36.live()
                        }),
                    );
                    AssertHelper::op_assign(t_35.live(), a_34);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(op_ne_GCed_91cb(&raw const member1, &raw const member2)),
                expected_result: false,
            };
            let _gtest_are__10 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_37, Message);
                    rt::temp!(t_40, string);
                    rt::temp!(t_39, AssertHelper);
                    Message::ctor(t_37.p());
                    let a_38 = t_37.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_39.p(),
                        TestPartResult::kNonFatalFailure,
                        string_view {
                            __data_: c"../../test/unittests/heap/cppgc/member-unittest.cc".as_ptr(),
                            __size_: 50,
                        },
                        401,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_40.p(),
                                &raw const gtest_are_.assertion_result,
                                c"member1 != member2".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_40.live()
                        }),
                    );
                    AssertHelper::op_assign(t_39.live(), a_38);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(op_ne_GCed_060a(&raw const member1, gced)),
                expected_result: false,
            };
            let _gtest_are__11 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_41, Message);
                    rt::temp!(t_44, string);
                    rt::temp!(t_43, AssertHelper);
                    Message::ctor(t_41.p());
                    let a_42 = t_41.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_43.p(),
                        TestPartResult::kNonFatalFailure,
                        string_view {
                            __data_: c"../../test/unittests/heap/cppgc/member-unittest.cc".as_ptr(),
                            __size_: 50,
                        },
                        402,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_44.p(),
                                &raw const gtest_are_.assertion_result,
                                c"member1 != gced".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_44.live()
                        }),
                    );
                    AssertHelper::op_assign(t_43.live(), a_42);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(op_ne_GCed_060a(&raw const member2, gced)),
                expected_result: false,
            };
            let _gtest_are__12 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_45, Message);
                    rt::temp!(t_48, string);
                    rt::temp!(t_47, AssertHelper);
                    Message::ctor(t_45.p());
                    let a_46 = t_45.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_47.p(),
                        TestPartResult::kNonFatalFailure,
                        string_view {
                            __data_: c"../../test/unittests/heap/cppgc/member-unittest.cc".as_ptr(),
                            __size_: 50,
                        },
                        403,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_48.p(),
                                &raw const gtest_are_.assertion_result,
                                c"member2 != gced".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_48.live()
                        }),
                    );
                    AssertHelper::op_assign(t_47.live(), a_46);
                }
            }
        }
    }
    {
        let mut member1 = rt::room!(BasicMember_GCed_4afd);
        BasicMember_GCed_4afd::ctor(
            &raw mut member1,
            cppgc_MakeGarbageCollected_GCed_AllocationHandle_ref_336_49947(Heap::GetAllocationHandle(heap)),
        );
        let mut member2 = rt::room!(BasicMember_GCed_4afd);
        BasicMember_GCed_4afd::ctor(
            &raw mut member2,
            cppgc_MakeGarbageCollected_GCed_AllocationHandle_ref_336_49947(Heap::GetAllocationHandle(heap)),
        );
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(op_ne_GCed_91cb(&raw const member1, &raw const member2)),
                expected_result: true,
            };
            let _gtest_are__13 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_49, Message);
                    rt::temp!(t_52, string);
                    rt::temp!(t_51, AssertHelper);
                    Message::ctor(t_49.p());
                    let a_50 = t_49.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_51.p(),
                        TestPartResult::kNonFatalFailure,
                        string_view {
                            __data_: c"../../test/unittests/heap/cppgc/member-unittest.cc".as_ptr(),
                            __size_: 50,
                        },
                        410,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_52.p(),
                                &raw const gtest_are_.assertion_result,
                                c"member1 != member2".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_52.live()
                        }),
                    );
                    AssertHelper::op_assign(t_51.live(), a_50);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(op_ne_GCed_060a(
                    &raw const member1,
                    BasicMember_GCed_4afd::Get(&raw const member2),
                )),
                expected_result: true,
            };
            let _gtest_are__14 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_53, Message);
                    rt::temp!(t_56, string);
                    rt::temp!(t_55, AssertHelper);
                    Message::ctor(t_53.p());
                    let a_54 = t_53.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_55.p(),
                        TestPartResult::kNonFatalFailure,
                        string_view {
                            __data_: c"../../test/unittests/heap/cppgc/member-unittest.cc".as_ptr(),
                            __size_: 50,
                        },
                        411,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_56.p(),
                                &raw const gtest_are_.assertion_result,
                                c"member1 != member2.Get()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_56.live()
                        }),
                    );
                    AssertHelper::op_assign(t_55.live(), a_54);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(op_eq_GCed_6150(&raw const member1, &raw const member2)),
                expected_result: false,
            };
            let _gtest_are__15 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_57, Message);
                    rt::temp!(t_60, string);
                    rt::temp!(t_59, AssertHelper);
                    Message::ctor(t_57.p());
                    let a_58 = t_57.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_59.p(),
                        TestPartResult::kNonFatalFailure,
                        string_view {
                            __data_: c"../../test/unittests/heap/cppgc/member-unittest.cc".as_ptr(),
                            __size_: 50,
                        },
                        412,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_60.p(),
                                &raw const gtest_are_.assertion_result,
                                c"member1 == member2".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_60.live()
                        }),
                    );
                    AssertHelper::op_assign(t_59.live(), a_58);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(op_eq_GCed_8da3(
                    &raw const member1,
                    BasicMember_GCed_4afd::Get(&raw const member2),
                )),
                expected_result: false,
            };
            let _gtest_are__16 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_61, Message);
                    rt::temp!(t_64, string);
                    rt::temp!(t_63, AssertHelper);
                    Message::ctor(t_61.p());
                    let a_62 = t_61.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_63.p(),
                        TestPartResult::kNonFatalFailure,
                        string_view {
                            __data_: c"../../test/unittests/heap/cppgc/member-unittest.cc".as_ptr(),
                            __size_: 50,
                        },
                        413,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_64.p(),
                                &raw const gtest_are_.assertion_result,
                                c"member1 == member2.Get()".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_64.live()
                        }),
                    );
                    AssertHelper::op_assign(t_63.live(), a_62);
                }
            }
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MemberTest_EqualityTest_Test {
    pub base: MemberTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MemberTest_EqualityTest_Test_vtable {
    pub destroy: unsafe fn(*mut MemberTest_EqualityTest_Test),
    pub delete: unsafe fn(*mut MemberTest_EqualityTest_Test),
    pub SetUp: unsafe fn(*mut MemberTest_EqualityTest_Test),
    pub TearDown: unsafe fn(*mut MemberTest_EqualityTest_Test),
    pub TestBody: unsafe fn(*mut MemberTest_EqualityTest_Test),
    pub Setup: unsafe fn(*mut MemberTest_EqualityTest_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static MemberTest_EqualityTest_Test_VTABLE: rt::Const<(rt::VTable<MemberTest_EqualityTest_Test_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: MemberTest_EqualityTest_Test_vtable {
            destroy: MemberTest_EqualityTest_Test::dtor,
            delete: |p0| unsafe {
                MemberTest_EqualityTest_Test::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
            TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
            TestBody: MemberTest_EqualityTest_Test::TestBody,
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        },
    },));

impl MemberTest_EqualityTest_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        MemberTest::ctor(this as *mut MemberTest);
        *(this as *mut *const rt::Table) = &raw const MemberTest_EqualityTest_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let heap = TestWithHeap::GetHeap(&raw const (*this).base.base.base);
        EqualityTest_Member_Member(heap);
        EqualityTest_Member_WeakMember(heap);
        EqualityTest_Member_UntracedMember(heap);
        EqualityTest_WeakMember_Member(heap);
        EqualityTest_WeakMember_WeakMember(heap);
        EqualityTest_WeakMember_UntracedMember(heap);
        EqualityTest_UntracedMember_Member(heap);
        EqualityTest_UntracedMember_WeakMember(heap);
        EqualityTest_UntracedMember_UntracedMember(heap);
    }
}

pub static MemberTest_EqualityTest_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_MemberTest_EqualityTest_Test_test_info_() {
    *MemberTest_EqualityTest_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_119b);
        string::ctor_0(t_1.p(), c"MemberTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"EqualityTest".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/heap/cppgc/member-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    417,
                );
                t_2.live()
            },
            GetTypeId_MemberTest(),
            SuiteApiResolver_MemberTest::GetSetUpCaseOrSuite(
                c"../../test/unittests/heap/cppgc/member-unittest.cc".as_ptr(),
                417,
            ),
            SuiteApiResolver_MemberTest::GetTearDownCaseOrSuite(
                c"../../test/unittests/heap/cppgc/member-unittest.cc".as_ptr(),
                417,
            ),
            unique_ptr_119b::release({
                *t_4.p() = make_unique_43fd();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl MemberTest_EqualityTest_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { MemberTest::dtor(this as *mut MemberTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MemberTest_HeterogeneousEqualityTest_Test {
    pub base: MemberTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MemberTest_HeterogeneousEqualityTest_Test_vtable {
    pub destroy: unsafe fn(*mut MemberTest_HeterogeneousEqualityTest_Test),
    pub delete: unsafe fn(*mut MemberTest_HeterogeneousEqualityTest_Test),
    pub SetUp: unsafe fn(*mut MemberTest_HeterogeneousEqualityTest_Test),
    pub TearDown: unsafe fn(*mut MemberTest_HeterogeneousEqualityTest_Test),
    pub TestBody: unsafe fn(*mut MemberTest_HeterogeneousEqualityTest_Test),
    pub Setup: unsafe fn(*mut MemberTest_HeterogeneousEqualityTest_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static MemberTest_HeterogeneousEqualityTest_Test_VTABLE: rt::Const<(
    rt::VTable<MemberTest_HeterogeneousEqualityTest_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: MemberTest_HeterogeneousEqualityTest_Test_vtable {
        destroy: MemberTest_HeterogeneousEqualityTest_Test::dtor,
        delete: |p0| unsafe {
            MemberTest_HeterogeneousEqualityTest_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: MemberTest_HeterogeneousEqualityTest_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl MemberTest_HeterogeneousEqualityTest_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        MemberTest::ctor(this as *mut MemberTest);
        *(this as *mut *const rt::Table) =
            &raw const MemberTest_HeterogeneousEqualityTest_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let heap = TestWithHeap::GetHeap(&raw const (*this).base.base.base);
        let gced =
            cppgc_MakeGarbageCollected_DerivedGCed_AllocationHandle_ref_336_a3195(Heap::GetAllocationHandle(heap));
        let derived: *mut DerivedMixin =
            if gced.is_null() { std::ptr::null_mut::<DerivedMixin>() } else { &raw mut (*gced).base_DerivedMixin };
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            CmpHelperNE_void_ptr_void_ptr(
                &raw mut gtest_ar,
                c"reinterpret_cast<void*>(gced)".as_ptr(),
                c"reinterpret_cast<void*>(derived)".as_ptr(),
                &(gced as *mut rt::c_void),
                &(derived as *mut rt::c_void),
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
                        TestPartResult::kFatalFailure,
                        c"../../test/unittests/heap/cppgc/member-unittest.cc".as_ptr(),
                        435,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
                return;
            }
        }
        {
            let gced =
                cppgc_MakeGarbageCollected_DerivedGCed_AllocationHandle_ref_336_a3195(Heap::GetAllocationHandle(heap));
            let mut member = rt::room!(BasicMember_DerivedGCed_3618);
            BasicMember_DerivedGCed_3618::ctor(&raw mut member, gced);
            {
                // Construct from raw.
                let mut mixin = rt::room!(BasicMember_DerivedMixin_78f8);
                BasicMember_DerivedMixin_78f8::ctor(
                    &raw mut mixin,
                    if gced.is_null() {
                        std::ptr::null_mut::<DerivedMixin>()
                    } else {
                        &raw mut (*gced).base_DerivedMixin
                    },
                );
                {
                    let mut gtest_are_ = AssertionResultExpectation {
                        assertion_result: AssertionResult::new_bool_0(op_eq_DerivedGCed_f26d(
                            &raw const member,
                            &raw const mixin,
                        )),
                        expected_result: true,
                    };
                    let _gtest_are_ = rt::guard(&raw mut gtest_are_);
                    if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                        {
                            rt::temp!(t_4, Message);
                            rt::temp!(t_7, string);
                            rt::temp!(t_6, AssertHelper);
                            Message::ctor(t_4.p());
                            let a_5 = t_4.live() as *const Message;
                            AssertHelper::ctor_string_view(
                                t_6.p(),
                                TestPartResult::kNonFatalFailure,
                                string_view {
                                    __data_: c"../../test/unittests/heap/cppgc/member-unittest.cc".as_ptr(),
                                    __size_: 50,
                                },
                                450,
                                string::to_string_view({
                                    GetBoolAssertionFailureMessage(
                                        t_7.p(),
                                        &raw const gtest_are_.assertion_result,
                                        c"member == mixin".as_ptr(),
                                        c"false".as_ptr(),
                                        c"true".as_ptr(),
                                    );
                                    t_7.live()
                                }),
                            );
                            AssertHelper::op_assign(t_6.live(), a_5);
                        }
                    }
                }
                {
                    let mut gtest_are_ = AssertionResultExpectation {
                        assertion_result: AssertionResult::new_bool_0(op_eq_DerivedGCed_91b8(&raw const member, gced)),
                        expected_result: true,
                    };
                    let _gtest_are__2 = rt::guard(&raw mut gtest_are_);
                    if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                        {
                            rt::temp!(t_8, Message);
                            rt::temp!(t_11, string);
                            rt::temp!(t_10, AssertHelper);
                            Message::ctor(t_8.p());
                            let a_9 = t_8.live() as *const Message;
                            AssertHelper::ctor_string_view(
                                t_10.p(),
                                TestPartResult::kNonFatalFailure,
                                string_view {
                                    __data_: c"../../test/unittests/heap/cppgc/member-unittest.cc".as_ptr(),
                                    __size_: 50,
                                },
                                450,
                                string::to_string_view({
                                    GetBoolAssertionFailureMessage(
                                        t_11.p(),
                                        &raw const gtest_are_.assertion_result,
                                        c"member == gced".as_ptr(),
                                        c"false".as_ptr(),
                                        c"true".as_ptr(),
                                    );
                                    t_11.live()
                                }),
                            );
                            AssertHelper::op_assign(t_10.live(), a_9);
                        }
                    }
                }
                {
                    let mut gtest_are_ = AssertionResultExpectation {
                        assertion_result: AssertionResult::new_bool_0(op_eq_DerivedMixin_186c(&raw const mixin, gced)),
                        expected_result: true,
                    };
                    let _gtest_are__3 = rt::guard(&raw mut gtest_are_);
                    if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                        {
                            rt::temp!(t_12, Message);
                            rt::temp!(t_15, string);
                            rt::temp!(t_14, AssertHelper);
                            Message::ctor(t_12.p());
                            let a_13 = t_12.live() as *const Message;
                            AssertHelper::ctor_string_view(
                                t_14.p(),
                                TestPartResult::kNonFatalFailure,
                                string_view {
                                    __data_: c"../../test/unittests/heap/cppgc/member-unittest.cc".as_ptr(),
                                    __size_: 50,
                                },
                                450,
                                string::to_string_view({
                                    GetBoolAssertionFailureMessage(
                                        t_15.p(),
                                        &raw const gtest_are_.assertion_result,
                                        c"mixin == gced".as_ptr(),
                                        c"false".as_ptr(),
                                        c"true".as_ptr(),
                                    );
                                    t_15.live()
                                }),
                            );
                            AssertHelper::op_assign(t_14.live(), a_13);
                        }
                    }
                }
                {
                    let mut gtest_are_ = AssertionResultExpectation {
                        assertion_result: AssertionResult::new_bool_0(op_ne_DerivedGCed_c073(
                            &raw const member,
                            &raw const mixin,
                        )),
                        expected_result: false,
                    };
                    let _gtest_are__4 = rt::guard(&raw mut gtest_are_);
                    if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                        {
                            rt::temp!(t_16, Message);
                            rt::temp!(t_19, string);
                            rt::temp!(t_18, AssertHelper);
                            Message::ctor(t_16.p());
                            let a_17 = t_16.live() as *const Message;
                            AssertHelper::ctor_string_view(
                                t_18.p(),
                                TestPartResult::kNonFatalFailure,
                                string_view {
                                    __data_: c"../../test/unittests/heap/cppgc/member-unittest.cc".as_ptr(),
                                    __size_: 50,
                                },
                                450,
                                string::to_string_view({
                                    GetBoolAssertionFailureMessage(
                                        t_19.p(),
                                        &raw const gtest_are_.assertion_result,
                                        c"member != mixin".as_ptr(),
                                        c"true".as_ptr(),
                                        c"false".as_ptr(),
                                    );
                                    t_19.live()
                                }),
                            );
                            AssertHelper::op_assign(t_18.live(), a_17);
                        }
                    }
                }
                {
                    let mut gtest_are_ = AssertionResultExpectation {
                        assertion_result: AssertionResult::new_bool_0(op_ne_DerivedGCed_1840(&raw const member, gced)),
                        expected_result: false,
                    };
                    let _gtest_are__5 = rt::guard(&raw mut gtest_are_);
                    if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                        {
                            rt::temp!(t_20, Message);
                            rt::temp!(t_23, string);
                            rt::temp!(t_22, AssertHelper);
                            Message::ctor(t_20.p());
                            let a_21 = t_20.live() as *const Message;
                            AssertHelper::ctor_string_view(
                                t_22.p(),
                                TestPartResult::kNonFatalFailure,
                                string_view {
                                    __data_: c"../../test/unittests/heap/cppgc/member-unittest.cc".as_ptr(),
                                    __size_: 50,
                                },
                                450,
                                string::to_string_view({
                                    GetBoolAssertionFailureMessage(
                                        t_23.p(),
                                        &raw const gtest_are_.assertion_result,
                                        c"member != gced".as_ptr(),
                                        c"true".as_ptr(),
                                        c"false".as_ptr(),
                                    );
                                    t_23.live()
                                }),
                            );
                            AssertHelper::op_assign(t_22.live(), a_21);
                        }
                    }
                }
                {
                    let mut gtest_are_ = AssertionResultExpectation {
                        assertion_result: AssertionResult::new_bool_0(op_ne_DerivedMixin_4764(&raw const mixin, gced)),
                        expected_result: false,
                    };
                    let _gtest_are__6 = rt::guard(&raw mut gtest_are_);
                    if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                        {
                            rt::temp!(t_24, Message);
                            rt::temp!(t_27, string);
                            rt::temp!(t_26, AssertHelper);
                            Message::ctor(t_24.p());
                            let a_25 = t_24.live() as *const Message;
                            AssertHelper::ctor_string_view(
                                t_26.p(),
                                TestPartResult::kNonFatalFailure,
                                string_view {
                                    __data_: c"../../test/unittests/heap/cppgc/member-unittest.cc".as_ptr(),
                                    __size_: 50,
                                },
                                450,
                                string::to_string_view({
                                    GetBoolAssertionFailureMessage(
                                        t_27.p(),
                                        &raw const gtest_are_.assertion_result,
                                        c"mixin != gced".as_ptr(),
                                        c"true".as_ptr(),
                                        c"false".as_ptr(),
                                    );
                                    t_27.live()
                                }),
                            );
                            AssertHelper::op_assign(t_26.live(), a_25);
                        }
                    }
                }
            }
            {
                // Copy construct from member.
                let mut mixin = rt::room!(BasicMember_DerivedMixin_78f8);
                BasicMember_DerivedMixin_78f8::ctor_DerivedGCed_4b62(&raw mut mixin, &raw const member);
                {
                    let mut gtest_are_ = AssertionResultExpectation {
                        assertion_result: AssertionResult::new_bool_0(op_eq_DerivedGCed_f26d(
                            &raw const member,
                            &raw const mixin,
                        )),
                        expected_result: true,
                    };
                    let _gtest_are__7 = rt::guard(&raw mut gtest_are_);
                    if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                        {
                            rt::temp!(t_28, Message);
                            rt::temp!(t_31, string);
                            rt::temp!(t_30, AssertHelper);
                            Message::ctor(t_28.p());
                            let a_29 = t_28.live() as *const Message;
                            AssertHelper::ctor_string_view(
                                t_30.p(),
                                TestPartResult::kNonFatalFailure,
                                string_view {
                                    __data_: c"../../test/unittests/heap/cppgc/member-unittest.cc".as_ptr(),
                                    __size_: 50,
                                },
                                455,
                                string::to_string_view({
                                    GetBoolAssertionFailureMessage(
                                        t_31.p(),
                                        &raw const gtest_are_.assertion_result,
                                        c"member == mixin".as_ptr(),
                                        c"false".as_ptr(),
                                        c"true".as_ptr(),
                                    );
                                    t_31.live()
                                }),
                            );
                            AssertHelper::op_assign(t_30.live(), a_29);
                        }
                    }
                }
                {
                    let mut gtest_are_ = AssertionResultExpectation {
                        assertion_result: AssertionResult::new_bool_0(op_eq_DerivedGCed_91b8(&raw const member, gced)),
                        expected_result: true,
                    };
                    let _gtest_are__8 = rt::guard(&raw mut gtest_are_);
                    if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                        {
                            rt::temp!(t_32, Message);
                            rt::temp!(t_35, string);
                            rt::temp!(t_34, AssertHelper);
                            Message::ctor(t_32.p());
                            let a_33 = t_32.live() as *const Message;
                            AssertHelper::ctor_string_view(
                                t_34.p(),
                                TestPartResult::kNonFatalFailure,
                                string_view {
                                    __data_: c"../../test/unittests/heap/cppgc/member-unittest.cc".as_ptr(),
                                    __size_: 50,
                                },
                                455,
                                string::to_string_view({
                                    GetBoolAssertionFailureMessage(
                                        t_35.p(),
                                        &raw const gtest_are_.assertion_result,
                                        c"member == gced".as_ptr(),
                                        c"false".as_ptr(),
                                        c"true".as_ptr(),
                                    );
                                    t_35.live()
                                }),
                            );
                            AssertHelper::op_assign(t_34.live(), a_33);
                        }
                    }
                }
                {
                    let mut gtest_are_ = AssertionResultExpectation {
                        assertion_result: AssertionResult::new_bool_0(op_eq_DerivedMixin_186c(&raw const mixin, gced)),
                        expected_result: true,
                    };
                    let _gtest_are__9 = rt::guard(&raw mut gtest_are_);
                    if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                        {
                            rt::temp!(t_36, Message);
                            rt::temp!(t_39, string);
                            rt::temp!(t_38, AssertHelper);
                            Message::ctor(t_36.p());
                            let a_37 = t_36.live() as *const Message;
                            AssertHelper::ctor_string_view(
                                t_38.p(),
                                TestPartResult::kNonFatalFailure,
                                string_view {
                                    __data_: c"../../test/unittests/heap/cppgc/member-unittest.cc".as_ptr(),
                                    __size_: 50,
                                },
                                455,
                                string::to_string_view({
                                    GetBoolAssertionFailureMessage(
                                        t_39.p(),
                                        &raw const gtest_are_.assertion_result,
                                        c"mixin == gced".as_ptr(),
                                        c"false".as_ptr(),
                                        c"true".as_ptr(),
                                    );
                                    t_39.live()
                                }),
                            );
                            AssertHelper::op_assign(t_38.live(), a_37);
                        }
                    }
                }
                {
                    let mut gtest_are_ = AssertionResultExpectation {
                        assertion_result: AssertionResult::new_bool_0(op_ne_DerivedGCed_c073(
                            &raw const member,
                            &raw const mixin,
                        )),
                        expected_result: false,
                    };
                    let _gtest_are__10 = rt::guard(&raw mut gtest_are_);
                    if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                        {
                            rt::temp!(t_40, Message);
                            rt::temp!(t_43, string);
                            rt::temp!(t_42, AssertHelper);
                            Message::ctor(t_40.p());
                            let a_41 = t_40.live() as *const Message;
                            AssertHelper::ctor_string_view(
                                t_42.p(),
                                TestPartResult::kNonFatalFailure,
                                string_view {
                                    __data_: c"../../test/unittests/heap/cppgc/member-unittest.cc".as_ptr(),
                                    __size_: 50,
                                },
                                455,
                                string::to_string_view({
                                    GetBoolAssertionFailureMessage(
                                        t_43.p(),
                                        &raw const gtest_are_.assertion_result,
                                        c"member != mixin".as_ptr(),
                                        c"true".as_ptr(),
                                        c"false".as_ptr(),
                                    );
                                    t_43.live()
                                }),
                            );
                            AssertHelper::op_assign(t_42.live(), a_41);
                        }
                    }
                }
                {
                    let mut gtest_are_ = AssertionResultExpectation {
                        assertion_result: AssertionResult::new_bool_0(op_ne_DerivedGCed_1840(&raw const member, gced)),
                        expected_result: false,
                    };
                    let _gtest_are__11 = rt::guard(&raw mut gtest_are_);
                    if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                        {
                            rt::temp!(t_44, Message);
                            rt::temp!(t_47, string);
                            rt::temp!(t_46, AssertHelper);
                            Message::ctor(t_44.p());
                            let a_45 = t_44.live() as *const Message;
                            AssertHelper::ctor_string_view(
                                t_46.p(),
                                TestPartResult::kNonFatalFailure,
                                string_view {
                                    __data_: c"../../test/unittests/heap/cppgc/member-unittest.cc".as_ptr(),
                                    __size_: 50,
                                },
                                455,
                                string::to_string_view({
                                    GetBoolAssertionFailureMessage(
                                        t_47.p(),
                                        &raw const gtest_are_.assertion_result,
                                        c"member != gced".as_ptr(),
                                        c"true".as_ptr(),
                                        c"false".as_ptr(),
                                    );
                                    t_47.live()
                                }),
                            );
                            AssertHelper::op_assign(t_46.live(), a_45);
                        }
                    }
                }
                {
                    let mut gtest_are_ = AssertionResultExpectation {
                        assertion_result: AssertionResult::new_bool_0(op_ne_DerivedMixin_4764(&raw const mixin, gced)),
                        expected_result: false,
                    };
                    let _gtest_are__12 = rt::guard(&raw mut gtest_are_);
                    if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                        {
                            rt::temp!(t_48, Message);
                            rt::temp!(t_51, string);
                            rt::temp!(t_50, AssertHelper);
                            Message::ctor(t_48.p());
                            let a_49 = t_48.live() as *const Message;
                            AssertHelper::ctor_string_view(
                                t_50.p(),
                                TestPartResult::kNonFatalFailure,
                                string_view {
                                    __data_: c"../../test/unittests/heap/cppgc/member-unittest.cc".as_ptr(),
                                    __size_: 50,
                                },
                                455,
                                string::to_string_view({
                                    GetBoolAssertionFailureMessage(
                                        t_51.p(),
                                        &raw const gtest_are_.assertion_result,
                                        c"mixin != gced".as_ptr(),
                                        c"true".as_ptr(),
                                        c"false".as_ptr(),
                                    );
                                    t_51.live()
                                }),
                            );
                            AssertHelper::op_assign(t_50.live(), a_49);
                        }
                    }
                }
            }
            {
                // Move construct from member.
                let mut mixin = rt::room!(BasicMember_DerivedMixin_78f8);
                BasicMember_DerivedMixin_78f8::ctor_DerivedGCed_64d6(&raw mut mixin, &raw mut member);
                BasicMember_DerivedGCed_3618::op_assign(&raw mut member, gced);
                {
                    let mut gtest_are_ = AssertionResultExpectation {
                        assertion_result: AssertionResult::new_bool_0(op_eq_DerivedGCed_f26d(
                            &raw const member,
                            &raw const mixin,
                        )),
                        expected_result: true,
                    };
                    let _gtest_are__13 = rt::guard(&raw mut gtest_are_);
                    if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                        {
                            rt::temp!(t_52, Message);
                            rt::temp!(t_55, string);
                            rt::temp!(t_54, AssertHelper);
                            Message::ctor(t_52.p());
                            let a_53 = t_52.live() as *const Message;
                            AssertHelper::ctor_string_view(
                                t_54.p(),
                                TestPartResult::kNonFatalFailure,
                                string_view {
                                    __data_: c"../../test/unittests/heap/cppgc/member-unittest.cc".as_ptr(),
                                    __size_: 50,
                                },
                                461,
                                string::to_string_view({
                                    GetBoolAssertionFailureMessage(
                                        t_55.p(),
                                        &raw const gtest_are_.assertion_result,
                                        c"member == mixin".as_ptr(),
                                        c"false".as_ptr(),
                                        c"true".as_ptr(),
                                    );
                                    t_55.live()
                                }),
                            );
                            AssertHelper::op_assign(t_54.live(), a_53);
                        }
                    }
                }
                {
                    let mut gtest_are_ = AssertionResultExpectation {
                        assertion_result: AssertionResult::new_bool_0(op_eq_DerivedGCed_91b8(&raw const member, gced)),
                        expected_result: true,
                    };
                    let _gtest_are__14 = rt::guard(&raw mut gtest_are_);
                    if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                        {
                            rt::temp!(t_56, Message);
                            rt::temp!(t_59, string);
                            rt::temp!(t_58, AssertHelper);
                            Message::ctor(t_56.p());
                            let a_57 = t_56.live() as *const Message;
                            AssertHelper::ctor_string_view(
                                t_58.p(),
                                TestPartResult::kNonFatalFailure,
                                string_view {
                                    __data_: c"../../test/unittests/heap/cppgc/member-unittest.cc".as_ptr(),
                                    __size_: 50,
                                },
                                461,
                                string::to_string_view({
                                    GetBoolAssertionFailureMessage(
                                        t_59.p(),
                                        &raw const gtest_are_.assertion_result,
                                        c"member == gced".as_ptr(),
                                        c"false".as_ptr(),
                                        c"true".as_ptr(),
                                    );
                                    t_59.live()
                                }),
                            );
                            AssertHelper::op_assign(t_58.live(), a_57);
                        }
                    }
                }
                {
                    let mut gtest_are_ = AssertionResultExpectation {
                        assertion_result: AssertionResult::new_bool_0(op_eq_DerivedMixin_186c(&raw const mixin, gced)),
                        expected_result: true,
                    };
                    let _gtest_are__15 = rt::guard(&raw mut gtest_are_);
                    if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                        {
                            rt::temp!(t_60, Message);
                            rt::temp!(t_63, string);
                            rt::temp!(t_62, AssertHelper);
                            Message::ctor(t_60.p());
                            let a_61 = t_60.live() as *const Message;
                            AssertHelper::ctor_string_view(
                                t_62.p(),
                                TestPartResult::kNonFatalFailure,
                                string_view {
                                    __data_: c"../../test/unittests/heap/cppgc/member-unittest.cc".as_ptr(),
                                    __size_: 50,
                                },
                                461,
                                string::to_string_view({
                                    GetBoolAssertionFailureMessage(
                                        t_63.p(),
                                        &raw const gtest_are_.assertion_result,
                                        c"mixin == gced".as_ptr(),
                                        c"false".as_ptr(),
                                        c"true".as_ptr(),
                                    );
                                    t_63.live()
                                }),
                            );
                            AssertHelper::op_assign(t_62.live(), a_61);
                        }
                    }
                }
                {
                    let mut gtest_are_ = AssertionResultExpectation {
                        assertion_result: AssertionResult::new_bool_0(op_ne_DerivedGCed_c073(
                            &raw const member,
                            &raw const mixin,
                        )),
                        expected_result: false,
                    };
                    let _gtest_are__16 = rt::guard(&raw mut gtest_are_);
                    if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                        {
                            rt::temp!(t_64, Message);
                            rt::temp!(t_67, string);
                            rt::temp!(t_66, AssertHelper);
                            Message::ctor(t_64.p());
                            let a_65 = t_64.live() as *const Message;
                            AssertHelper::ctor_string_view(
                                t_66.p(),
                                TestPartResult::kNonFatalFailure,
                                string_view {
                                    __data_: c"../../test/unittests/heap/cppgc/member-unittest.cc".as_ptr(),
                                    __size_: 50,
                                },
                                461,
                                string::to_string_view({
                                    GetBoolAssertionFailureMessage(
                                        t_67.p(),
                                        &raw const gtest_are_.assertion_result,
                                        c"member != mixin".as_ptr(),
                                        c"true".as_ptr(),
                                        c"false".as_ptr(),
                                    );
                                    t_67.live()
                                }),
                            );
                            AssertHelper::op_assign(t_66.live(), a_65);
                        }
                    }
                }
                {
                    let mut gtest_are_ = AssertionResultExpectation {
                        assertion_result: AssertionResult::new_bool_0(op_ne_DerivedGCed_1840(&raw const member, gced)),
                        expected_result: false,
                    };
                    let _gtest_are__17 = rt::guard(&raw mut gtest_are_);
                    if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                        {
                            rt::temp!(t_68, Message);
                            rt::temp!(t_71, string);
                            rt::temp!(t_70, AssertHelper);
                            Message::ctor(t_68.p());
                            let a_69 = t_68.live() as *const Message;
                            AssertHelper::ctor_string_view(
                                t_70.p(),
                                TestPartResult::kNonFatalFailure,
                                string_view {
                                    __data_: c"../../test/unittests/heap/cppgc/member-unittest.cc".as_ptr(),
                                    __size_: 50,
                                },
                                461,
                                string::to_string_view({
                                    GetBoolAssertionFailureMessage(
                                        t_71.p(),
                                        &raw const gtest_are_.assertion_result,
                                        c"member != gced".as_ptr(),
                                        c"true".as_ptr(),
                                        c"false".as_ptr(),
                                    );
                                    t_71.live()
                                }),
                            );
                            AssertHelper::op_assign(t_70.live(), a_69);
                        }
                    }
                }
                {
                    let mut gtest_are_ = AssertionResultExpectation {
                        assertion_result: AssertionResult::new_bool_0(op_ne_DerivedMixin_4764(&raw const mixin, gced)),
                        expected_result: false,
                    };
                    let _gtest_are__18 = rt::guard(&raw mut gtest_are_);
                    if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                        {
                            rt::temp!(t_72, Message);
                            rt::temp!(t_75, string);
                            rt::temp!(t_74, AssertHelper);
                            Message::ctor(t_72.p());
                            let a_73 = t_72.live() as *const Message;
                            AssertHelper::ctor_string_view(
                                t_74.p(),
                                TestPartResult::kNonFatalFailure,
                                string_view {
                                    __data_: c"../../test/unittests/heap/cppgc/member-unittest.cc".as_ptr(),
                                    __size_: 50,
                                },
                                461,
                                string::to_string_view({
                                    GetBoolAssertionFailureMessage(
                                        t_75.p(),
                                        &raw const gtest_are_.assertion_result,
                                        c"mixin != gced".as_ptr(),
                                        c"true".as_ptr(),
                                        c"false".as_ptr(),
                                    );
                                    t_75.live()
                                }),
                            );
                            AssertHelper::op_assign(t_74.live(), a_73);
                        }
                    }
                }
            }
            // Copy assign from member.
            let mut mixin = BasicMember_DerivedMixin_78f8::new();
            BasicMember_DerivedMixin_78f8::op_assign_DerivedGCed_01d9(&raw mut mixin, &raw const member);
            {
                let mut gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::new_bool_0(op_eq_DerivedGCed_f26d(
                        &raw const member,
                        &raw const mixin,
                    )),
                    expected_result: true,
                };
                let _gtest_are__19 = rt::guard(&raw mut gtest_are_);
                if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                    {
                        rt::temp!(t_76, Message);
                        rt::temp!(t_79, string);
                        rt::temp!(t_78, AssertHelper);
                        Message::ctor(t_76.p());
                        let a_77 = t_76.live() as *const Message;
                        AssertHelper::ctor_string_view(
                            t_78.p(),
                            TestPartResult::kNonFatalFailure,
                            string_view {
                                __data_: c"../../test/unittests/heap/cppgc/member-unittest.cc".as_ptr(),
                                __size_: 50,
                            },
                            467,
                            string::to_string_view({
                                GetBoolAssertionFailureMessage(
                                    t_79.p(),
                                    &raw const gtest_are_.assertion_result,
                                    c"member == mixin".as_ptr(),
                                    c"false".as_ptr(),
                                    c"true".as_ptr(),
                                );
                                t_79.live()
                            }),
                        );
                        AssertHelper::op_assign(t_78.live(), a_77);
                    }
                }
            }
            {
                let mut gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::new_bool_0(op_eq_DerivedGCed_91b8(&raw const member, gced)),
                    expected_result: true,
                };
                let _gtest_are__20 = rt::guard(&raw mut gtest_are_);
                if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                    {
                        rt::temp!(t_80, Message);
                        rt::temp!(t_83, string);
                        rt::temp!(t_82, AssertHelper);
                        Message::ctor(t_80.p());
                        let a_81 = t_80.live() as *const Message;
                        AssertHelper::ctor_string_view(
                            t_82.p(),
                            TestPartResult::kNonFatalFailure,
                            string_view {
                                __data_: c"../../test/unittests/heap/cppgc/member-unittest.cc".as_ptr(),
                                __size_: 50,
                            },
                            467,
                            string::to_string_view({
                                GetBoolAssertionFailureMessage(
                                    t_83.p(),
                                    &raw const gtest_are_.assertion_result,
                                    c"member == gced".as_ptr(),
                                    c"false".as_ptr(),
                                    c"true".as_ptr(),
                                );
                                t_83.live()
                            }),
                        );
                        AssertHelper::op_assign(t_82.live(), a_81);
                    }
                }
            }
            {
                let mut gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::new_bool_0(op_eq_DerivedMixin_186c(&raw const mixin, gced)),
                    expected_result: true,
                };
                let _gtest_are__21 = rt::guard(&raw mut gtest_are_);
                if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                    {
                        rt::temp!(t_84, Message);
                        rt::temp!(t_87, string);
                        rt::temp!(t_86, AssertHelper);
                        Message::ctor(t_84.p());
                        let a_85 = t_84.live() as *const Message;
                        AssertHelper::ctor_string_view(
                            t_86.p(),
                            TestPartResult::kNonFatalFailure,
                            string_view {
                                __data_: c"../../test/unittests/heap/cppgc/member-unittest.cc".as_ptr(),
                                __size_: 50,
                            },
                            467,
                            string::to_string_view({
                                GetBoolAssertionFailureMessage(
                                    t_87.p(),
                                    &raw const gtest_are_.assertion_result,
                                    c"mixin == gced".as_ptr(),
                                    c"false".as_ptr(),
                                    c"true".as_ptr(),
                                );
                                t_87.live()
                            }),
                        );
                        AssertHelper::op_assign(t_86.live(), a_85);
                    }
                }
            }
            {
                let mut gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::new_bool_0(op_ne_DerivedGCed_c073(
                        &raw const member,
                        &raw const mixin,
                    )),
                    expected_result: false,
                };
                let _gtest_are__22 = rt::guard(&raw mut gtest_are_);
                if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                    {
                        rt::temp!(t_88, Message);
                        rt::temp!(t_91, string);
                        rt::temp!(t_90, AssertHelper);
                        Message::ctor(t_88.p());
                        let a_89 = t_88.live() as *const Message;
                        AssertHelper::ctor_string_view(
                            t_90.p(),
                            TestPartResult::kNonFatalFailure,
                            string_view {
                                __data_: c"../../test/unittests/heap/cppgc/member-unittest.cc".as_ptr(),
                                __size_: 50,
                            },
                            467,
                            string::to_string_view({
                                GetBoolAssertionFailureMessage(
                                    t_91.p(),
                                    &raw const gtest_are_.assertion_result,
                                    c"member != mixin".as_ptr(),
                                    c"true".as_ptr(),
                                    c"false".as_ptr(),
                                );
                                t_91.live()
                            }),
                        );
                        AssertHelper::op_assign(t_90.live(), a_89);
                    }
                }
            }
            {
                let mut gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::new_bool_0(op_ne_DerivedGCed_1840(&raw const member, gced)),
                    expected_result: false,
                };
                let _gtest_are__23 = rt::guard(&raw mut gtest_are_);
                if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                    {
                        rt::temp!(t_92, Message);
                        rt::temp!(t_95, string);
                        rt::temp!(t_94, AssertHelper);
                        Message::ctor(t_92.p());
                        let a_93 = t_92.live() as *const Message;
                        AssertHelper::ctor_string_view(
                            t_94.p(),
                            TestPartResult::kNonFatalFailure,
                            string_view {
                                __data_: c"../../test/unittests/heap/cppgc/member-unittest.cc".as_ptr(),
                                __size_: 50,
                            },
                            467,
                            string::to_string_view({
                                GetBoolAssertionFailureMessage(
                                    t_95.p(),
                                    &raw const gtest_are_.assertion_result,
                                    c"member != gced".as_ptr(),
                                    c"true".as_ptr(),
                                    c"false".as_ptr(),
                                );
                                t_95.live()
                            }),
                        );
                        AssertHelper::op_assign(t_94.live(), a_93);
                    }
                }
            }
            {
                let mut gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::new_bool_0(op_ne_DerivedMixin_4764(&raw const mixin, gced)),
                    expected_result: false,
                };
                let _gtest_are__24 = rt::guard(&raw mut gtest_are_);
                if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                    {
                        rt::temp!(t_96, Message);
                        rt::temp!(t_99, string);
                        rt::temp!(t_98, AssertHelper);
                        Message::ctor(t_96.p());
                        let a_97 = t_96.live() as *const Message;
                        AssertHelper::ctor_string_view(
                            t_98.p(),
                            TestPartResult::kNonFatalFailure,
                            string_view {
                                __data_: c"../../test/unittests/heap/cppgc/member-unittest.cc".as_ptr(),
                                __size_: 50,
                            },
                            467,
                            string::to_string_view({
                                GetBoolAssertionFailureMessage(
                                    t_99.p(),
                                    &raw const gtest_are_.assertion_result,
                                    c"mixin != gced".as_ptr(),
                                    c"true".as_ptr(),
                                    c"false".as_ptr(),
                                );
                                t_99.live()
                            }),
                        );
                        AssertHelper::op_assign(t_98.live(), a_97);
                    }
                }
            }
            // Move assign from member.
            let mut mixin = BasicMember_DerivedMixin_78f8::new();
            BasicMember_DerivedMixin_78f8::op_assign_DerivedGCed_9734(&raw mut mixin, &raw mut member);
            BasicMember_DerivedGCed_3618::op_assign(&raw mut member, gced);
            {
                let mut gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::new_bool_0(op_eq_DerivedGCed_f26d(
                        &raw const member,
                        &raw const mixin,
                    )),
                    expected_result: true,
                };
                let _gtest_are__25 = rt::guard(&raw mut gtest_are_);
                if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                    {
                        rt::temp!(t_100, Message);
                        rt::temp!(t_103, string);
                        rt::temp!(t_102, AssertHelper);
                        Message::ctor(t_100.p());
                        let a_101 = t_100.live() as *const Message;
                        AssertHelper::ctor_string_view(
                            t_102.p(),
                            TestPartResult::kNonFatalFailure,
                            string_view {
                                __data_: c"../../test/unittests/heap/cppgc/member-unittest.cc".as_ptr(),
                                __size_: 50,
                            },
                            474,
                            string::to_string_view({
                                GetBoolAssertionFailureMessage(
                                    t_103.p(),
                                    &raw const gtest_are_.assertion_result,
                                    c"member == mixin".as_ptr(),
                                    c"false".as_ptr(),
                                    c"true".as_ptr(),
                                );
                                t_103.live()
                            }),
                        );
                        AssertHelper::op_assign(t_102.live(), a_101);
                    }
                }
            }
            {
                let mut gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::new_bool_0(op_eq_DerivedGCed_91b8(&raw const member, gced)),
                    expected_result: true,
                };
                let _gtest_are__26 = rt::guard(&raw mut gtest_are_);
                if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                    {
                        rt::temp!(t_104, Message);
                        rt::temp!(t_107, string);
                        rt::temp!(t_106, AssertHelper);
                        Message::ctor(t_104.p());
                        let a_105 = t_104.live() as *const Message;
                        AssertHelper::ctor_string_view(
                            t_106.p(),
                            TestPartResult::kNonFatalFailure,
                            string_view {
                                __data_: c"../../test/unittests/heap/cppgc/member-unittest.cc".as_ptr(),
                                __size_: 50,
                            },
                            474,
                            string::to_string_view({
                                GetBoolAssertionFailureMessage(
                                    t_107.p(),
                                    &raw const gtest_are_.assertion_result,
                                    c"member == gced".as_ptr(),
                                    c"false".as_ptr(),
                                    c"true".as_ptr(),
                                );
                                t_107.live()
                            }),
                        );
                        AssertHelper::op_assign(t_106.live(), a_105);
                    }
                }
            }
            {
                let mut gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::new_bool_0(op_eq_DerivedMixin_186c(&raw const mixin, gced)),
                    expected_result: true,
                };
                let _gtest_are__27 = rt::guard(&raw mut gtest_are_);
                if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                    {
                        rt::temp!(t_108, Message);
                        rt::temp!(t_111, string);
                        rt::temp!(t_110, AssertHelper);
                        Message::ctor(t_108.p());
                        let a_109 = t_108.live() as *const Message;
                        AssertHelper::ctor_string_view(
                            t_110.p(),
                            TestPartResult::kNonFatalFailure,
                            string_view {
                                __data_: c"../../test/unittests/heap/cppgc/member-unittest.cc".as_ptr(),
                                __size_: 50,
                            },
                            474,
                            string::to_string_view({
                                GetBoolAssertionFailureMessage(
                                    t_111.p(),
                                    &raw const gtest_are_.assertion_result,
                                    c"mixin == gced".as_ptr(),
                                    c"false".as_ptr(),
                                    c"true".as_ptr(),
                                );
                                t_111.live()
                            }),
                        );
                        AssertHelper::op_assign(t_110.live(), a_109);
                    }
                }
            }
            {
                let mut gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::new_bool_0(op_ne_DerivedGCed_c073(
                        &raw const member,
                        &raw const mixin,
                    )),
                    expected_result: false,
                };
                let _gtest_are__28 = rt::guard(&raw mut gtest_are_);
                if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                    {
                        rt::temp!(t_112, Message);
                        rt::temp!(t_115, string);
                        rt::temp!(t_114, AssertHelper);
                        Message::ctor(t_112.p());
                        let a_113 = t_112.live() as *const Message;
                        AssertHelper::ctor_string_view(
                            t_114.p(),
                            TestPartResult::kNonFatalFailure,
                            string_view {
                                __data_: c"../../test/unittests/heap/cppgc/member-unittest.cc".as_ptr(),
                                __size_: 50,
                            },
                            474,
                            string::to_string_view({
                                GetBoolAssertionFailureMessage(
                                    t_115.p(),
                                    &raw const gtest_are_.assertion_result,
                                    c"member != mixin".as_ptr(),
                                    c"true".as_ptr(),
                                    c"false".as_ptr(),
                                );
                                t_115.live()
                            }),
                        );
                        AssertHelper::op_assign(t_114.live(), a_113);
                    }
                }
            }
            {
                let mut gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::new_bool_0(op_ne_DerivedGCed_1840(&raw const member, gced)),
                    expected_result: false,
                };
                let _gtest_are__29 = rt::guard(&raw mut gtest_are_);
                if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                    {
                        rt::temp!(t_116, Message);
                        rt::temp!(t_119, string);
                        rt::temp!(t_118, AssertHelper);
                        Message::ctor(t_116.p());
                        let a_117 = t_116.live() as *const Message;
                        AssertHelper::ctor_string_view(
                            t_118.p(),
                            TestPartResult::kNonFatalFailure,
                            string_view {
                                __data_: c"../../test/unittests/heap/cppgc/member-unittest.cc".as_ptr(),
                                __size_: 50,
                            },
                            474,
                            string::to_string_view({
                                GetBoolAssertionFailureMessage(
                                    t_119.p(),
                                    &raw const gtest_are_.assertion_result,
                                    c"member != gced".as_ptr(),
                                    c"true".as_ptr(),
                                    c"false".as_ptr(),
                                );
                                t_119.live()
                            }),
                        );
                        AssertHelper::op_assign(t_118.live(), a_117);
                    }
                }
            }
            {
                let mut gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::new_bool_0(op_ne_DerivedMixin_4764(&raw const mixin, gced)),
                    expected_result: false,
                };
                let _gtest_are__30 = rt::guard(&raw mut gtest_are_);
                if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                    {
                        rt::temp!(t_120, Message);
                        rt::temp!(t_123, string);
                        rt::temp!(t_122, AssertHelper);
                        Message::ctor(t_120.p());
                        let a_121 = t_120.live() as *const Message;
                        AssertHelper::ctor_string_view(
                            t_122.p(),
                            TestPartResult::kNonFatalFailure,
                            string_view {
                                __data_: c"../../test/unittests/heap/cppgc/member-unittest.cc".as_ptr(),
                                __size_: 50,
                            },
                            474,
                            string::to_string_view({
                                GetBoolAssertionFailureMessage(
                                    t_123.p(),
                                    &raw const gtest_are_.assertion_result,
                                    c"mixin != gced".as_ptr(),
                                    c"true".as_ptr(),
                                    c"false".as_ptr(),
                                );
                                t_123.live()
                            }),
                        );
                        AssertHelper::op_assign(t_122.live(), a_121);
                    }
                }
            }
        }
    }
}

pub static MemberTest_HeterogeneousEqualityTest_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_MemberTest_HeterogeneousEqualityTest_Test_test_info_() {
    *MemberTest_HeterogeneousEqualityTest_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_4b4c);
        string::ctor_0(t_1.p(), c"MemberTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"HeterogeneousEqualityTest".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/heap/cppgc/member-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    430,
                );
                t_2.live()
            },
            GetTypeId_MemberTest(),
            SuiteApiResolver_MemberTest::GetSetUpCaseOrSuite(
                c"../../test/unittests/heap/cppgc/member-unittest.cc".as_ptr(),
                430,
            ),
            SuiteApiResolver_MemberTest::GetTearDownCaseOrSuite(
                c"../../test/unittests/heap/cppgc/member-unittest.cc".as_ptr(),
                430,
            ),
            unique_ptr_4b4c::release({
                *t_4.p() = make_unique_9948();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl MemberTest_HeterogeneousEqualityTest_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { MemberTest::dtor(this as *mut MemberTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MemberTest_WriteBarrierTriggered_Test {
    pub base: MemberTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MemberTest_WriteBarrierTriggered_Test_vtable {
    pub destroy: unsafe fn(*mut MemberTest_WriteBarrierTriggered_Test),
    pub delete: unsafe fn(*mut MemberTest_WriteBarrierTriggered_Test),
    pub SetUp: unsafe fn(*mut MemberTest_WriteBarrierTriggered_Test),
    pub TearDown: unsafe fn(*mut MemberTest_WriteBarrierTriggered_Test),
    pub TestBody: unsafe fn(*mut MemberTest_WriteBarrierTriggered_Test),
    pub Setup: unsafe fn(*mut MemberTest_WriteBarrierTriggered_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static MemberTest_WriteBarrierTriggered_Test_VTABLE: rt::Const<(
    rt::VTable<MemberTest_WriteBarrierTriggered_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: MemberTest_WriteBarrierTriggered_Test_vtable {
        destroy: MemberTest_WriteBarrierTriggered_Test::dtor,
        delete: |p0| unsafe {
            MemberTest_WriteBarrierTriggered_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: MemberTest_WriteBarrierTriggered_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl MemberTest_WriteBarrierTriggered_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        MemberTest::ctor(this as *mut MemberTest);
        *(this as *mut *const rt::Table) =
            &raw const MemberTest_WriteBarrierTriggered_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        *CustomWriteBarrierPolicy_InitializingWriteBarriersTriggered.p() = 0;
        *CustomWriteBarrierPolicy_AssigningWriteBarriersTriggered.p() = 0;
        let gced = cppgc_MakeGarbageCollected_GCed_AllocationHandle_ref_336_49947(TestWithHeap::GetAllocationHandle(
            &raw const (*this).base.base.base,
        ));
        let mut member1 = rt::room!(MemberWithCustomBarrier);
        MemberWithCustomBarrier::ctor(&raw mut member1, gced);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_u32_usize(
                &raw mut gtest_ar,
                c"1u".as_ptr(),
                c"CustomWriteBarrierPolicy::InitializingWriteBarriersTriggered".as_ptr(),
                &1,
                CustomWriteBarrierPolicy_InitializingWriteBarriersTriggered.p(),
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
                        c"../../test/unittests/heap/cppgc/member-unittest.cc".as_ptr(),
                        485,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_u32_usize(
                &raw mut gtest_ar,
                c"0u".as_ptr(),
                c"CustomWriteBarrierPolicy::AssigningWriteBarriersTriggered".as_ptr(),
                &0,
                CustomWriteBarrierPolicy_AssigningWriteBarriersTriggered.p(),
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
                        c"../../test/unittests/heap/cppgc/member-unittest.cc".as_ptr(),
                        486,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_6.live(), a_5);
                }
            }
        }
        MemberWithCustomBarrier::op_assign(&raw mut member1, gced);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_u32_usize(
                &raw mut gtest_ar,
                c"1u".as_ptr(),
                c"CustomWriteBarrierPolicy::InitializingWriteBarriersTriggered".as_ptr(),
                &1,
                CustomWriteBarrierPolicy_InitializingWriteBarriersTriggered.p(),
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
                        c"../../test/unittests/heap/cppgc/member-unittest.cc".as_ptr(),
                        488,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_9.live(), a_8);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_u32_usize(
                &raw mut gtest_ar,
                c"1u".as_ptr(),
                c"CustomWriteBarrierPolicy::AssigningWriteBarriersTriggered".as_ptr(),
                &1,
                CustomWriteBarrierPolicy_AssigningWriteBarriersTriggered.p(),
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
                        c"../../test/unittests/heap/cppgc/member-unittest.cc".as_ptr(),
                        489,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_12.live(), a_11);
                }
            }
        }
        MemberWithCustomBarrier::op_assign_mutrtcvoid(&raw mut member1, std::ptr::null_mut::<rt::c_void>());
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_u32_usize(
                &raw mut gtest_ar,
                c"1u".as_ptr(),
                c"CustomWriteBarrierPolicy::InitializingWriteBarriersTriggered".as_ptr(),
                &1,
                CustomWriteBarrierPolicy_InitializingWriteBarriersTriggered.p(),
            );
            let _gtest_ar_5 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_13, Message);
                    rt::temp!(t_15, AssertHelper);
                    Message::ctor(t_13.p());
                    let a_14 = t_13.live() as *const Message;
                    AssertHelper::ctor(
                        t_15.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/heap/cppgc/member-unittest.cc".as_ptr(),
                        491,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_15.live(), a_14);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_u32_usize(
                &raw mut gtest_ar,
                c"1u".as_ptr(),
                c"CustomWriteBarrierPolicy::AssigningWriteBarriersTriggered".as_ptr(),
                &1,
                CustomWriteBarrierPolicy_AssigningWriteBarriersTriggered.p(),
            );
            let _gtest_ar_6 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_16, Message);
                    rt::temp!(t_18, AssertHelper);
                    Message::ctor(t_16.p());
                    let a_17 = t_16.live() as *const Message;
                    AssertHelper::ctor(
                        t_18.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/heap/cppgc/member-unittest.cc".as_ptr(),
                        492,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_18.live(), a_17);
                }
            }
        }
        let mut member2 = MemberWithCustomBarrier::new(std::ptr::null_mut::<rt::c_void>());
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_u32_usize(
                &raw mut gtest_ar,
                c"1u".as_ptr(),
                c"CustomWriteBarrierPolicy::InitializingWriteBarriersTriggered".as_ptr(),
                &1,
                CustomWriteBarrierPolicy_InitializingWriteBarriersTriggered.p(),
            );
            let _gtest_ar_7 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_19, Message);
                    rt::temp!(t_21, AssertHelper);
                    Message::ctor(t_19.p());
                    let a_20 = t_19.live() as *const Message;
                    AssertHelper::ctor(
                        t_21.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/heap/cppgc/member-unittest.cc".as_ptr(),
                        495,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_21.live(), a_20);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_u32_usize(
                &raw mut gtest_ar,
                c"1u".as_ptr(),
                c"CustomWriteBarrierPolicy::AssigningWriteBarriersTriggered".as_ptr(),
                &1,
                CustomWriteBarrierPolicy_AssigningWriteBarriersTriggered.p(),
            );
            let _gtest_ar_8 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_22, Message);
                    rt::temp!(t_24, AssertHelper);
                    Message::ctor(t_22.p());
                    let a_23 = t_22.live() as *const Message;
                    AssertHelper::ctor(
                        t_24.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/heap/cppgc/member-unittest.cc".as_ptr(),
                        496,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_24.live(), a_23);
                }
            }
        }
        MemberWithCustomBarrier::op_assign_SentinelPointer(&raw mut member2, kSentinelPointer);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::internal_Compare_SentinelPointer_GCed_ptr_i8_ptr_i8_ptr_SentinelPointer_ref_GCed_ptr_ref__7a700(
                &raw mut gtest_ar,
                c"kSentinelPointer".as_ptr(),
                c"member2.Get()".as_ptr(),
                kSentinelPointer_.p(),
                &MemberWithCustomBarrier::Get(&raw const member2),
            );
            let _gtest_ar_9 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_25, Message);
                    rt::temp!(t_27, AssertHelper);
                    Message::ctor(t_25.p());
                    let a_26 = t_25.live() as *const Message;
                    AssertHelper::ctor(
                        t_27.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/heap/cppgc/member-unittest.cc".as_ptr(),
                        498,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_27.live(), a_26);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_SentinelPointer_fe06(
                &raw mut gtest_ar,
                c"kSentinelPointer".as_ptr(),
                c"member2".as_ptr(),
                kSentinelPointer_.p(),
                &raw const member2,
            );
            let _gtest_ar_10 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_28, Message);
                    rt::temp!(t_30, AssertHelper);
                    Message::ctor(t_28.p());
                    let a_29 = t_28.live() as *const Message;
                    AssertHelper::ctor(
                        t_30.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/heap/cppgc/member-unittest.cc".as_ptr(),
                        499,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_30.live(), a_29);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_u32_usize(
                &raw mut gtest_ar,
                c"1u".as_ptr(),
                c"CustomWriteBarrierPolicy::InitializingWriteBarriersTriggered".as_ptr(),
                &1,
                CustomWriteBarrierPolicy_InitializingWriteBarriersTriggered.p(),
            );
            let _gtest_ar_11 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_31, Message);
                    rt::temp!(t_33, AssertHelper);
                    Message::ctor(t_31.p());
                    let a_32 = t_31.live() as *const Message;
                    AssertHelper::ctor(
                        t_33.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/heap/cppgc/member-unittest.cc".as_ptr(),
                        501,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_33.live(), a_32);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_u32_usize(
                &raw mut gtest_ar,
                c"1u".as_ptr(),
                c"CustomWriteBarrierPolicy::AssigningWriteBarriersTriggered".as_ptr(),
                &1,
                CustomWriteBarrierPolicy_AssigningWriteBarriersTriggered.p(),
            );
            let _gtest_ar_12 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_34, Message);
                    rt::temp!(t_36, AssertHelper);
                    Message::ctor(t_34.p());
                    let a_35 = t_34.live() as *const Message;
                    AssertHelper::ctor(
                        t_36.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/heap/cppgc/member-unittest.cc".as_ptr(),
                        502,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_36.live(), a_35);
                }
            }
        }
        MemberWithCustomBarrier::Swap_StrongMemberTag_4111(&raw mut member2, &raw mut member1);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_u32_usize(
                &raw mut gtest_ar,
                c"3u".as_ptr(),
                c"CustomWriteBarrierPolicy::AssigningWriteBarriersTriggered".as_ptr(),
                &3,
                CustomWriteBarrierPolicy_AssigningWriteBarriersTriggered.p(),
            );
            let _gtest_ar_13 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_37, Message);
                    rt::temp!(t_39, AssertHelper);
                    Message::ctor(t_37.p());
                    let a_38 = t_37.live() as *const Message;
                    AssertHelper::ctor(
                        t_39.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/heap/cppgc/member-unittest.cc".as_ptr(),
                        504,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_39.live(), a_38);
                }
            }
        }
    }
}

pub static MemberTest_WriteBarrierTriggered_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_MemberTest_WriteBarrierTriggered_Test_test_info_() {
    *MemberTest_WriteBarrierTriggered_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_979c);
        string::ctor_0(t_1.p(), c"MemberTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"WriteBarrierTriggered".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/heap/cppgc/member-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    480,
                );
                t_2.live()
            },
            GetTypeId_MemberTest(),
            SuiteApiResolver_MemberTest::GetSetUpCaseOrSuite(
                c"../../test/unittests/heap/cppgc/member-unittest.cc".as_ptr(),
                480,
            ),
            SuiteApiResolver_MemberTest::GetTearDownCaseOrSuite(
                c"../../test/unittests/heap/cppgc/member-unittest.cc".as_ptr(),
                480,
            ),
            unique_ptr_979c::release({
                *t_4.p() = __Cr_make_unique_ffa5_712_effa5();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl MemberTest_WriteBarrierTriggered_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { MemberTest::dtor(this as *mut MemberTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MemberTest_CheckingPolicy_Test {
    pub base: MemberTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MemberTest_CheckingPolicy_Test_vtable {
    pub destroy: unsafe fn(*mut MemberTest_CheckingPolicy_Test),
    pub delete: unsafe fn(*mut MemberTest_CheckingPolicy_Test),
    pub SetUp: unsafe fn(*mut MemberTest_CheckingPolicy_Test),
    pub TearDown: unsafe fn(*mut MemberTest_CheckingPolicy_Test),
    pub TestBody: unsafe fn(*mut MemberTest_CheckingPolicy_Test),
    pub Setup: unsafe fn(*mut MemberTest_CheckingPolicy_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static MemberTest_CheckingPolicy_Test_VTABLE: rt::Const<(rt::VTable<MemberTest_CheckingPolicy_Test_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: MemberTest_CheckingPolicy_Test_vtable {
            destroy: MemberTest_CheckingPolicy_Test::dtor,
            delete: |p0| unsafe {
                MemberTest_CheckingPolicy_Test::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
            TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
            TestBody: MemberTest_CheckingPolicy_Test::TestBody,
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        },
    },));

impl MemberTest_CheckingPolicy_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        MemberTest::ctor(this as *mut MemberTest);
        *(this as *mut *const rt::Table) =
            &raw const MemberTest_CheckingPolicy_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        *CustomCheckingPolicy_ChecksTriggered.p() = 0;
        for _ in 0..MemberTest_CheckingPolicy_Test_TestBody_kElements {
            {
                let mut t_1 = rt::room!(BasicMember_GCed_50b4);
                BasicMember_GCed_50b4::ctor(
                    &raw mut t_1,
                    cppgc_MakeGarbageCollected_GCed_AllocationHandle_ref_336_49947(TestWithHeap::GetAllocationHandle(
                        &raw const (*this).base.base.base,
                    )),
                );
                vector_646c::push_back(CustomCheckingPolicy_Cached.p(), &raw mut t_1);
            }
        }
        let mut member = MemberWithCustomChecking::new();
        let mut begin_1 = vector_646c::begin(CustomCheckingPolicy_Cached.p());
        let end_1 = vector_646c::end(CustomCheckingPolicy_Cached.p());
        while !op_eq___wrap_iter_7393_ref(begin_1, end_1) {
            let item = BasicMember_GCed_50b4::to_GCed_ptr(begin_1.op_deref());
            MemberWithCustomChecking::op_assign(&raw mut member, item);
            __wrap_iter_7393::op_inc(&raw mut begin_1);
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_usize_usize(
                &raw mut gtest_ar,
                c"CustomCheckingPolicy::Cached.size()".as_ptr(),
                c"CustomCheckingPolicy::ChecksTriggered".as_ptr(),
                &vector_646c::size(CustomCheckingPolicy_Cached.p()),
                CustomCheckingPolicy_ChecksTriggered.p(),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_2, Message);
                    rt::temp!(t_4, AssertHelper);
                    Message::ctor(t_2.p());
                    let a_3 = t_2.live() as *const Message;
                    AssertHelper::ctor(
                        t_4.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/heap/cppgc/member-unittest.cc".as_ptr(),
                        521,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_4.live(), a_3);
                }
            }
        }
    }
}

pub static MemberTest_CheckingPolicy_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_MemberTest_CheckingPolicy_Test_test_info_() {
    *MemberTest_CheckingPolicy_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_eaa1);
        string::ctor_0(t_1.p(), c"MemberTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"CheckingPolicy".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/heap/cppgc/member-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    507,
                );
                t_2.live()
            },
            GetTypeId_MemberTest(),
            SuiteApiResolver_MemberTest::GetSetUpCaseOrSuite(
                c"../../test/unittests/heap/cppgc/member-unittest.cc".as_ptr(),
                507,
            ),
            SuiteApiResolver_MemberTest::GetTearDownCaseOrSuite(
                c"../../test/unittests/heap/cppgc/member-unittest.cc".as_ptr(),
                507,
            ),
            unique_ptr_eaa1::release({
                *t_4.p() = make_unique_1c35();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl MemberTest_CheckingPolicy_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { MemberTest::dtor(this as *mut MemberTest); }
}

pub const MemberTest_CheckingPolicy_Test_TestBody_kElements: usize = 64;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MemberHeapTest {
    pub base: TestWithHeap,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MemberHeapTest_vtable {
    pub destroy: unsafe fn(*mut MemberHeapTest),
    pub delete: unsafe fn(*mut MemberHeapTest),
    pub SetUp: unsafe fn(*mut MemberHeapTest),
    pub TearDown: unsafe fn(*mut MemberHeapTest),
    pub TestBody: unsafe fn(*mut MemberHeapTest),
    pub Setup: unsafe fn(*mut MemberHeapTest) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static MemberHeapTest_VTABLE: rt::Const<(rt::VTable<MemberHeapTest_vtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: MemberHeapTest_vtable {
        destroy: MemberHeapTest::dtor,
        delete: |p0| unsafe {
            MemberHeapTest::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: |p0| rt::pure_virtual(),
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl MemberHeapTest {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        TestWithHeap::ctor(this as *mut TestWithHeap);
        *(this as *mut *const rt::Table) = &raw const MemberHeapTest_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { TestWithHeap::dtor(this as *mut TestWithHeap); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GCedWithMembers {
    pub strong_nested_: BasicMember_GCedWithMembers_a876,
    pub weak_nested_: BasicMember_GCedWithMembers_3a38,
}

impl GCedWithMembers {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Self::ctor_GCedWithMembers_ptr(this, std::ptr::null_mut::<Self>(), std::ptr::null_mut::<Self>());
    }

    #[inline]
    pub unsafe fn ctor_GCedWithMembers_ptr(this: *mut Self, strong: *mut Self, weak: *mut Self) {
        BasicMember_GCedWithMembers_a876::ctor(&raw mut (*this).strong_nested_, strong);
        BasicMember_GCedWithMembers_3a38::ctor(&raw mut (*this).weak_nested_, weak);
        *GCedWithMembers_live_count_.p() = (*GCedWithMembers_live_count_.p()).wrapping_add(1);
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        *GCedWithMembers_live_count_.p() = (*GCedWithMembers_live_count_.p()).wrapping_sub(1);
    }

    #[inline]
    pub unsafe fn Trace(this: *const Self, visitor: *mut Visitor) {
        Visitor::Trace_GCedWithMembers(visitor, &raw const (*this).strong_nested_);
        Visitor::Trace_GCedWithMembers_BasicMember_GCedWithMembers_3a38_ref(visitor, &raw const (*this).weak_nested_);
    }

    #[inline]
    pub unsafe fn WasNestedCleared(this: *const Self) -> bool {
        !BasicMember_GCedWithMembers_3a38::to_bool(&raw const (*this).weak_nested_)
    }
}

pub static GCedWithMembers_live_count_: rt::Global<usize> = rt::Global::new(0);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MemberHeapTest_MemberRetainsObject_Test {
    pub base: MemberHeapTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MemberHeapTest_MemberRetainsObject_Test_vtable {
    pub destroy: unsafe fn(*mut MemberHeapTest_MemberRetainsObject_Test),
    pub delete: unsafe fn(*mut MemberHeapTest_MemberRetainsObject_Test),
    pub SetUp: unsafe fn(*mut MemberHeapTest_MemberRetainsObject_Test),
    pub TearDown: unsafe fn(*mut MemberHeapTest_MemberRetainsObject_Test),
    pub TestBody: unsafe fn(*mut MemberHeapTest_MemberRetainsObject_Test),
    pub Setup: unsafe fn(*mut MemberHeapTest_MemberRetainsObject_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static MemberHeapTest_MemberRetainsObject_Test_VTABLE: rt::Const<(
    rt::VTable<MemberHeapTest_MemberRetainsObject_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: MemberHeapTest_MemberRetainsObject_Test_vtable {
        destroy: MemberHeapTest_MemberRetainsObject_Test::dtor,
        delete: |p0| unsafe {
            MemberHeapTest_MemberRetainsObject_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: MemberHeapTest_MemberRetainsObject_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl MemberHeapTest_MemberRetainsObject_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        MemberHeapTest::ctor(this as *mut MemberHeapTest);
        *(this as *mut *const rt::Table) =
            &raw const MemberHeapTest_MemberRetainsObject_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_u32_usize(
                &raw mut gtest_ar,
                c"0u".as_ptr(),
                c"GCedWithMembers::live_count_".as_ptr(),
                &0,
                GCedWithMembers_live_count_.p(),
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
                        c"../../test/unittests/heap/cppgc/member-unittest.cc".as_ptr(),
                        556,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
            }
        }
        {
            let mut nested_object =
                MakeGarbageCollected_GCedWithMembers(TestWithHeap::GetAllocationHandle(&raw const (*this).base.base));
            let mut gced_with_members = rt::room!(BasicPersistent_GCedWithMembers_6f83);
            BasicPersistent_GCedWithMembers_6f83::ctor(
                &raw mut gced_with_members,
                MakeGarbageCollected_GCedWithMembers_c3b6(
                    TestWithHeap::GetAllocationHandle(&raw const (*this).base.base),
                    &raw mut nested_object,
                    &raw mut nested_object,
                ),
                SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_f4a6c.p() }),
            );
            let _gced_with_members = rt::guard(&raw mut gced_with_members);
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::Compare_u32_usize(
                    &raw mut gtest_ar,
                    c"2u".as_ptr(),
                    c"GCedWithMembers::live_count_".as_ptr(),
                    &2,
                    GCedWithMembers_live_count_.p(),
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
                            c"../../test/unittests/heap/cppgc/member-unittest.cc".as_ptr(),
                            563,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_6.live(), a_5);
                    }
                }
            }
            TestWithHeap::PreciseGC(&raw mut (*this).base.base);
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::Compare_u32_usize(
                    &raw mut gtest_ar,
                    c"2u".as_ptr(),
                    c"GCedWithMembers::live_count_".as_ptr(),
                    &2,
                    GCedWithMembers_live_count_.p(),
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
                            c"../../test/unittests/heap/cppgc/member-unittest.cc".as_ptr(),
                            565,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_9.live(), a_8);
                    }
                }
            }
            {
                let mut gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::new_bool_0(GCedWithMembers::WasNestedCleared(
                        BasicPersistent_GCedWithMembers_6f83::op_arrow(&raw const gced_with_members),
                    )),
                    expected_result: false,
                };
                let _gtest_are_ = rt::guard(&raw mut gtest_are_);
                if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                    {
                        rt::temp!(t_10, Message);
                        rt::temp!(t_13, string);
                        rt::temp!(t_12, AssertHelper);
                        Message::ctor(t_10.p());
                        let a_11 = t_10.live() as *const Message;
                        AssertHelper::ctor_string_view(
                            t_12.p(),
                            TestPartResult::kNonFatalFailure,
                            string_view {
                                __data_: c"../../test/unittests/heap/cppgc/member-unittest.cc".as_ptr(),
                                __size_: 50,
                            },
                            566,
                            string::to_string_view({
                                GetBoolAssertionFailureMessage(
                                    t_13.p(),
                                    &raw const gtest_are_.assertion_result,
                                    c"gced_with_members->WasNestedCleared()".as_ptr(),
                                    c"true".as_ptr(),
                                    c"false".as_ptr(),
                                );
                                t_13.live()
                            }),
                        );
                        AssertHelper::op_assign(t_12.live(), a_11);
                    }
                }
            }
        }
        TestWithHeap::PreciseGC(&raw mut (*this).base.base);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_u32_usize(
                &raw mut gtest_ar,
                c"0u".as_ptr(),
                c"GCedWithMembers::live_count_".as_ptr(),
                &0,
                GCedWithMembers_live_count_.p(),
            );
            let _gtest_ar_4 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_14, Message);
                    rt::temp!(t_16, AssertHelper);
                    Message::ctor(t_14.p());
                    let a_15 = t_14.live() as *const Message;
                    AssertHelper::ctor(
                        t_16.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/heap/cppgc/member-unittest.cc".as_ptr(),
                        569,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_16.live(), a_15);
                }
            }
        }
        let mut nested_object =
            MakeGarbageCollected_GCedWithMembers(TestWithHeap::GetAllocationHandle(&raw const (*this).base.base));
        let mut gced_with_members = MakeGarbageCollected_GCedWithMembers_c3b6(
            TestWithHeap::GetAllocationHandle(&raw const (*this).base.base),
            &raw mut nested_object,
            &raw mut nested_object,
        );
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_u32_usize(
                &raw mut gtest_ar,
                c"2u".as_ptr(),
                c"GCedWithMembers::live_count_".as_ptr(),
                &2,
                GCedWithMembers_live_count_.p(),
            );
            let _gtest_ar_5 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_17, Message);
                    rt::temp!(t_19, AssertHelper);
                    Message::ctor(t_17.p());
                    let a_18 = t_17.live() as *const Message;
                    AssertHelper::ctor(
                        t_19.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/heap/cppgc/member-unittest.cc".as_ptr(),
                        575,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_19.live(), a_18);
                }
            }
        }
        TestWithHeap::ConservativeGC(&raw mut (*this).base.base);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_u32_usize(
                &raw mut gtest_ar,
                c"2u".as_ptr(),
                c"GCedWithMembers::live_count_".as_ptr(),
                &2,
                GCedWithMembers_live_count_.p(),
            );
            let _gtest_ar_6 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_20, Message);
                    rt::temp!(t_22, AssertHelper);
                    Message::ctor(t_20.p());
                    let a_21 = t_20.live() as *const Message;
                    AssertHelper::ctor(
                        t_22.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/heap/cppgc/member-unittest.cc".as_ptr(),
                        577,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_22.live(), a_21);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(GCedWithMembers::WasNestedCleared(gced_with_members)),
                expected_result: false,
            };
            let _gtest_are__2 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_23, Message);
                    rt::temp!(t_26, string);
                    rt::temp!(t_25, AssertHelper);
                    Message::ctor(t_23.p());
                    let a_24 = t_23.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_25.p(),
                        TestPartResult::kNonFatalFailure,
                        string_view {
                            __data_: c"../../test/unittests/heap/cppgc/member-unittest.cc".as_ptr(),
                            __size_: 50,
                        },
                        578,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_26.p(),
                                &raw const gtest_are_.assertion_result,
                                c"gced_with_members->WasNestedCleared()".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_26.live()
                        }),
                    );
                    AssertHelper::op_assign(t_25.live(), a_24);
                }
            }
        }
        TestWithHeap::PreciseGC(&raw mut (*this).base.base);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_u32_usize(
                &raw mut gtest_ar,
                c"0u".as_ptr(),
                c"GCedWithMembers::live_count_".as_ptr(),
                &0,
                GCedWithMembers_live_count_.p(),
            );
            let _gtest_ar_7 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_27, Message);
                    rt::temp!(t_29, AssertHelper);
                    Message::ctor(t_27.p());
                    let a_28 = t_27.live() as *const Message;
                    AssertHelper::ctor(
                        t_29.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/heap/cppgc/member-unittest.cc".as_ptr(),
                        581,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_29.live(), a_28);
                }
            }
        }
    }
}

pub static MemberHeapTest_MemberRetainsObject_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_MemberHeapTest_MemberRetainsObject_Test_test_info_() {
    *MemberHeapTest_MemberRetainsObject_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_209e);
        string::ctor_0(t_1.p(), c"MemberHeapTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"MemberRetainsObject".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/heap/cppgc/member-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    555,
                );
                t_2.live()
            },
            GetTypeId_MemberHeapTest(),
            SuiteApiResolver_MemberHeapTest::GetSetUpCaseOrSuite(
                c"../../test/unittests/heap/cppgc/member-unittest.cc".as_ptr(),
                555,
            ),
            SuiteApiResolver_MemberHeapTest::GetTearDownCaseOrSuite(
                c"../../test/unittests/heap/cppgc/member-unittest.cc".as_ptr(),
                555,
            ),
            unique_ptr_209e::release({
                *t_4.p() = make_unique_a3d0();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl MemberHeapTest_MemberRetainsObject_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { MemberHeapTest::dtor(this as *mut MemberHeapTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MemberHeapTest_WeakMemberDoesNotRetainObject_Test {
    pub base: MemberHeapTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MemberHeapTest_WeakMemberDoesNotRetainObject_Test_vtable {
    pub destroy: unsafe fn(*mut MemberHeapTest_WeakMemberDoesNotRetainObject_Test),
    pub delete: unsafe fn(*mut MemberHeapTest_WeakMemberDoesNotRetainObject_Test),
    pub SetUp: unsafe fn(*mut MemberHeapTest_WeakMemberDoesNotRetainObject_Test),
    pub TearDown: unsafe fn(*mut MemberHeapTest_WeakMemberDoesNotRetainObject_Test),
    pub TestBody: unsafe fn(*mut MemberHeapTest_WeakMemberDoesNotRetainObject_Test),
    pub Setup:
        unsafe fn(*mut MemberHeapTest_WeakMemberDoesNotRetainObject_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static MemberHeapTest_WeakMemberDoesNotRetainObject_Test_VTABLE: rt::Const<(
    rt::VTable<MemberHeapTest_WeakMemberDoesNotRetainObject_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: MemberHeapTest_WeakMemberDoesNotRetainObject_Test_vtable {
        destroy: MemberHeapTest_WeakMemberDoesNotRetainObject_Test::dtor,
        delete: |p0| unsafe {
            MemberHeapTest_WeakMemberDoesNotRetainObject_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: MemberHeapTest_WeakMemberDoesNotRetainObject_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl MemberHeapTest_WeakMemberDoesNotRetainObject_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        MemberHeapTest::ctor(this as *mut MemberHeapTest);
        *(this as *mut *const rt::Table) =
            &raw const MemberHeapTest_WeakMemberDoesNotRetainObject_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_u32_usize(
                &raw mut gtest_ar,
                c"0u".as_ptr(),
                c"GCedWithMembers::live_count_".as_ptr(),
                &0,
                GCedWithMembers_live_count_.p(),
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
                        c"../../test/unittests/heap/cppgc/member-unittest.cc".as_ptr(),
                        585,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
            }
        }
        let mut weak_nested =
            MakeGarbageCollected_GCedWithMembers(TestWithHeap::GetAllocationHandle(&raw const (*this).base.base));
        let mut gced_with_members = rt::room!(BasicPersistent_GCedWithMembers_6f83);
        BasicPersistent_GCedWithMembers_6f83::ctor(
            &raw mut gced_with_members,
            MakeGarbageCollected_GCedWithMembers_129e(
                TestWithHeap::GetAllocationHandle(&raw const (*this).base.base),
                &mut std::ptr::null_mut::<rt::c_void>(),
                &raw mut weak_nested,
            ),
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_4b7c2.p() }),
        );
        let _gced_with_members = rt::guard(&raw mut gced_with_members);
        TestWithHeap::PreciseGC(&raw mut (*this).base.base);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_u32_usize(
                &raw mut gtest_ar,
                c"1u".as_ptr(),
                c"GCedWithMembers::live_count_".as_ptr(),
                &1,
                GCedWithMembers_live_count_.p(),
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
                        c"../../test/unittests/heap/cppgc/member-unittest.cc".as_ptr(),
                        592,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_6.live(), a_5);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(GCedWithMembers::WasNestedCleared(
                    BasicPersistent_GCedWithMembers_6f83::op_arrow(&raw const gced_with_members),
                )),
                expected_result: true,
            };
            let _gtest_are_ = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_7, Message);
                    rt::temp!(t_10, string);
                    rt::temp!(t_9, AssertHelper);
                    Message::ctor(t_7.p());
                    let a_8 = t_7.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_9.p(),
                        TestPartResult::kNonFatalFailure,
                        string_view {
                            __data_: c"../../test/unittests/heap/cppgc/member-unittest.cc".as_ptr(),
                            __size_: 50,
                        },
                        593,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_10.p(),
                                &raw const gtest_are_.assertion_result,
                                c"gced_with_members->WasNestedCleared()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_10.live()
                        }),
                    );
                    AssertHelper::op_assign(t_9.live(), a_8);
                }
            }
        }
    }
}

pub static MemberHeapTest_WeakMemberDoesNotRetainObject_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_MemberHeapTest_WeakMemberDoesNotRetainObject_Test_test_info_() {
    *MemberHeapTest_WeakMemberDoesNotRetainObject_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_80be);
        string::ctor_0(t_1.p(), c"MemberHeapTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"WeakMemberDoesNotRetainObject".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/heap/cppgc/member-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    584,
                );
                t_2.live()
            },
            GetTypeId_MemberHeapTest(),
            SuiteApiResolver_MemberHeapTest::GetSetUpCaseOrSuite(
                c"../../test/unittests/heap/cppgc/member-unittest.cc".as_ptr(),
                584,
            ),
            SuiteApiResolver_MemberHeapTest::GetTearDownCaseOrSuite(
                c"../../test/unittests/heap/cppgc/member-unittest.cc".as_ptr(),
                584,
            ),
            unique_ptr_80be::release({
                *t_4.p() = make_unique_a819();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl MemberHeapTest_WeakMemberDoesNotRetainObject_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { MemberHeapTest::dtor(this as *mut MemberHeapTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GCedWithConstWeakMember {
    pub weak_member_: BasicMember_24a8,
}

impl GCedWithConstWeakMember {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, weak: *const GCedWithMembers) {
        BasicMember_24a8::ctor(&raw mut (*this).weak_member_, weak);
    }

    #[inline]
    pub unsafe fn Trace(this: *const Self, visitor: *mut Visitor) {
        Visitor::Trace_const_GCedWithMembers(visitor, &raw const (*this).weak_member_);
    }

    #[inline]
    pub unsafe fn weak_member(this: *const Self) -> *const GCedWithMembers {
        BasicMember_24a8::to_GCedWithMembers_ptr(&raw const (*this).weak_member_)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MemberHeapTest_ConstWeakRefIsClearedOnGC_Test {
    pub base: MemberHeapTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MemberHeapTest_ConstWeakRefIsClearedOnGC_Test_vtable {
    pub destroy: unsafe fn(*mut MemberHeapTest_ConstWeakRefIsClearedOnGC_Test),
    pub delete: unsafe fn(*mut MemberHeapTest_ConstWeakRefIsClearedOnGC_Test),
    pub SetUp: unsafe fn(*mut MemberHeapTest_ConstWeakRefIsClearedOnGC_Test),
    pub TearDown: unsafe fn(*mut MemberHeapTest_ConstWeakRefIsClearedOnGC_Test),
    pub TestBody: unsafe fn(*mut MemberHeapTest_ConstWeakRefIsClearedOnGC_Test),
    pub Setup: unsafe fn(*mut MemberHeapTest_ConstWeakRefIsClearedOnGC_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static MemberHeapTest_ConstWeakRefIsClearedOnGC_Test_VTABLE: rt::Const<(
    rt::VTable<MemberHeapTest_ConstWeakRefIsClearedOnGC_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: MemberHeapTest_ConstWeakRefIsClearedOnGC_Test_vtable {
        destroy: MemberHeapTest_ConstWeakRefIsClearedOnGC_Test::dtor,
        delete: |p0| unsafe {
            MemberHeapTest_ConstWeakRefIsClearedOnGC_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: MemberHeapTest_ConstWeakRefIsClearedOnGC_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl MemberHeapTest_ConstWeakRefIsClearedOnGC_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        MemberHeapTest::ctor(this as *mut MemberHeapTest);
        *(this as *mut *const rt::Table) =
            &raw const MemberHeapTest_ConstWeakRefIsClearedOnGC_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let mut weak_persistent = rt::room!(BasicPersistent_e05b);
        BasicPersistent_e05b::ctor(
            &raw mut weak_persistent,
            MakeGarbageCollected_GCedWithMembers(TestWithHeap::GetAllocationHandle(&raw const (*this).base.base)),
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_94f93.p() }),
        );
        let _weak_persistent = rt::guard(&raw mut weak_persistent);
        let mut persistent = rt::room!(BasicPersistent_84ec);
        BasicPersistent_84ec::ctor(
            &raw mut persistent,
            MakeGarbageCollected_9ae0(
                TestWithHeap::GetAllocationHandle(&raw const (*this).base.base),
                &raw const weak_persistent,
            ),
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_9c96c.p() }),
        );
        let _persistent = rt::guard(&raw mut persistent);
        TestWithHeap::PreciseGC(&raw mut (*this).base.base);
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_a365(&raw const weak_persistent),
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
                            __data_: c"../../test/unittests/heap/cppgc/member-unittest.cc".as_ptr(),
                            __size_: 50,
                        },
                        619,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_4.p(),
                                &raw const gtest_are_.assertion_result,
                                c"weak_persistent".as_ptr(),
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
                assertion_result: AssertionResult::new_const_GCedWithMembers_ptr_0(
                    GCedWithConstWeakMember::weak_member(BasicPersistent_84ec::op_arrow(&raw const persistent)),
                ),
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
                            __data_: c"../../test/unittests/heap/cppgc/member-unittest.cc".as_ptr(),
                            __size_: 50,
                        },
                        620,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_8.p(),
                                &raw const gtest_are_.assertion_result,
                                c"persistent->weak_member()".as_ptr(),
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

pub static MemberHeapTest_ConstWeakRefIsClearedOnGC_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_MemberHeapTest_ConstWeakRefIsClearedOnGC_Test_test_info_() {
    *MemberHeapTest_ConstWeakRefIsClearedOnGC_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_c1e4);
        string::ctor_0(t_1.p(), c"MemberHeapTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"ConstWeakRefIsClearedOnGC".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/heap/cppgc/member-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    612,
                );
                t_2.live()
            },
            GetTypeId_MemberHeapTest(),
            SuiteApiResolver_MemberHeapTest::GetSetUpCaseOrSuite(
                c"../../test/unittests/heap/cppgc/member-unittest.cc".as_ptr(),
                612,
            ),
            SuiteApiResolver_MemberHeapTest::GetTearDownCaseOrSuite(
                c"../../test/unittests/heap/cppgc/member-unittest.cc".as_ptr(),
                612,
            ),
            unique_ptr_c1e4::release({
                *t_4.p() = make_unique_a84a();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl MemberHeapTest_ConstWeakRefIsClearedOnGC_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { MemberHeapTest::dtor(this as *mut MemberHeapTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MemberTest_CompressedPointerFindCandidates_Test {
    pub base: MemberTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MemberTest_CompressedPointerFindCandidates_Test_vtable {
    pub destroy: unsafe fn(*mut MemberTest_CompressedPointerFindCandidates_Test),
    pub delete: unsafe fn(*mut MemberTest_CompressedPointerFindCandidates_Test),
    pub SetUp: unsafe fn(*mut MemberTest_CompressedPointerFindCandidates_Test),
    pub TearDown: unsafe fn(*mut MemberTest_CompressedPointerFindCandidates_Test),
    pub TestBody: unsafe fn(*mut MemberTest_CompressedPointerFindCandidates_Test),
    pub Setup:
        unsafe fn(*mut MemberTest_CompressedPointerFindCandidates_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static MemberTest_CompressedPointerFindCandidates_Test_VTABLE: rt::Const<(
    rt::VTable<MemberTest_CompressedPointerFindCandidates_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: MemberTest_CompressedPointerFindCandidates_Test_vtable {
        destroy: MemberTest_CompressedPointerFindCandidates_Test::dtor,
        delete: |p0| unsafe {
            MemberTest_CompressedPointerFindCandidates_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: MemberTest_CompressedPointerFindCandidates_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl MemberTest_CompressedPointerFindCandidates_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        MemberTest::ctor(this as *mut MemberTest);
        *(this as *mut *const rt::Table) =
            &raw const MemberTest_CompressedPointerFindCandidates_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let try_find = MemberTest_CompressedPointerFindCandidates_Test_TestBody_Lambda_710 { _empty: 0 };
        let compress_in_lower_halfword =
            MemberTest_CompressedPointerFindCandidates_Test_TestBody_Lambda_720 { _empty: 0 };
        let compress_in_upper_halfword =
            MemberTest_CompressedPointerFindCandidates_Test_TestBody_Lambda_724 { _empty: 0 };
        let decompress_partially = MemberTest_CompressedPointerFindCandidates_Test_TestBody_Lambda_729 { _empty: 0 };
        let base = CagedHeapBase::GetBase();
        // There's at least one page that is not used in the beginning of the cage.
        let begin_needle = base
            .wrapping_add(MemberTest_CompressedPointerFindCandidates_Test_TestBody_kAssumedCageRedZone)
            as *mut rt::c_void;
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(
                    MemberTest_CompressedPointerFindCandidates_Test_TestBody_Lambda_710::call(
                        &raw const try_find,
                        begin_needle,
                        begin_needle,
                    ),
                ),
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
                            __data_: c"../../test/unittests/heap/cppgc/member-unittest.cc".as_ptr(),
                            __size_: 50,
                        },
                        740,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_4.p(),
                                &raw const gtest_are_.assertion_result,
                                c"try_find(begin_needle, begin_needle)".as_ptr(),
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
                assertion_result: AssertionResult::new_bool_0(
                    MemberTest_CompressedPointerFindCandidates_Test_TestBody_Lambda_710::call(
                        &raw const try_find,
                        begin_needle,
                        MemberTest_CompressedPointerFindCandidates_Test_TestBody_Lambda_720::call(
                            &raw const compress_in_lower_halfword,
                            begin_needle,
                        ),
                    ),
                ),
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
                            __data_: c"../../test/unittests/heap/cppgc/member-unittest.cc".as_ptr(),
                            __size_: 50,
                        },
                        741,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_8.p(),
                                &raw const gtest_are_.assertion_result,
                                c"try_find(begin_needle, compress_in_lower_halfword(begin_needle))".as_ptr(),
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
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(
                    MemberTest_CompressedPointerFindCandidates_Test_TestBody_Lambda_710::call(
                        &raw const try_find,
                        begin_needle,
                        MemberTest_CompressedPointerFindCandidates_Test_TestBody_Lambda_724::call(
                            &raw const compress_in_upper_halfword,
                            begin_needle,
                        ),
                    ),
                ),
                expected_result: true,
            };
            let _gtest_are__3 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_9, Message);
                    rt::temp!(t_12, string);
                    rt::temp!(t_11, AssertHelper);
                    Message::ctor(t_9.p());
                    let a_10 = t_9.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_11.p(),
                        TestPartResult::kNonFatalFailure,
                        string_view {
                            __data_: c"../../test/unittests/heap/cppgc/member-unittest.cc".as_ptr(),
                            __size_: 50,
                        },
                        742,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_12.p(),
                                &raw const gtest_are_.assertion_result,
                                c"try_find(begin_needle, compress_in_upper_halfword(begin_needle))".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_12.live()
                        }),
                    );
                    AssertHelper::op_assign(t_11.live(), a_10);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(
                    MemberTest_CompressedPointerFindCandidates_Test_TestBody_Lambda_710::call(
                        &raw const try_find,
                        begin_needle,
                        MemberTest_CompressedPointerFindCandidates_Test_TestBody_Lambda_729::call(
                            &raw const decompress_partially,
                            begin_needle,
                        ),
                    ),
                ),
                expected_result: true,
            };
            let _gtest_are__4 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_13, Message);
                    rt::temp!(t_16, string);
                    rt::temp!(t_15, AssertHelper);
                    Message::ctor(t_13.p());
                    let a_14 = t_13.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_15.p(),
                        TestPartResult::kNonFatalFailure,
                        string_view {
                            __data_: c"../../test/unittests/heap/cppgc/member-unittest.cc".as_ptr(),
                            __size_: 50,
                        },
                        743,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_16.p(),
                                &raw const gtest_are_.assertion_result,
                                c"try_find(begin_needle, decompress_partially(begin_needle))".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_16.live()
                        }),
                    );
                    AssertHelper::op_assign(t_15.live(), a_14);
                }
            }
        }
        let end_needle = base
            .wrapping_add(MemberTest_CompressedPointerFindCandidates_Test_TestBody_kReservationSize)
            .wrapping_sub(kAllocationGranularity) as *mut rt::c_void;
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(
                    MemberTest_CompressedPointerFindCandidates_Test_TestBody_Lambda_710::call(
                        &raw const try_find,
                        end_needle,
                        end_needle,
                    ),
                ),
                expected_result: true,
            };
            let _gtest_are__5 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_17, Message);
                    rt::temp!(t_20, string);
                    rt::temp!(t_19, AssertHelper);
                    Message::ctor(t_17.p());
                    let a_18 = t_17.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_19.p(),
                        TestPartResult::kNonFatalFailure,
                        string_view {
                            __data_: c"../../test/unittests/heap/cppgc/member-unittest.cc".as_ptr(),
                            __size_: 50,
                        },
                        750,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_20.p(),
                                &raw const gtest_are_.assertion_result,
                                c"try_find(end_needle, end_needle)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_20.live()
                        }),
                    );
                    AssertHelper::op_assign(t_19.live(), a_18);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(
                    MemberTest_CompressedPointerFindCandidates_Test_TestBody_Lambda_710::call(
                        &raw const try_find,
                        end_needle,
                        MemberTest_CompressedPointerFindCandidates_Test_TestBody_Lambda_720::call(
                            &raw const compress_in_lower_halfword,
                            end_needle,
                        ),
                    ),
                ),
                expected_result: true,
            };
            let _gtest_are__6 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_21, Message);
                    rt::temp!(t_24, string);
                    rt::temp!(t_23, AssertHelper);
                    Message::ctor(t_21.p());
                    let a_22 = t_21.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_23.p(),
                        TestPartResult::kNonFatalFailure,
                        string_view {
                            __data_: c"../../test/unittests/heap/cppgc/member-unittest.cc".as_ptr(),
                            __size_: 50,
                        },
                        751,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_24.p(),
                                &raw const gtest_are_.assertion_result,
                                c"try_find(end_needle, compress_in_lower_halfword(end_needle))".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_24.live()
                        }),
                    );
                    AssertHelper::op_assign(t_23.live(), a_22);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(
                    MemberTest_CompressedPointerFindCandidates_Test_TestBody_Lambda_710::call(
                        &raw const try_find,
                        end_needle,
                        MemberTest_CompressedPointerFindCandidates_Test_TestBody_Lambda_724::call(
                            &raw const compress_in_upper_halfword,
                            end_needle,
                        ),
                    ),
                ),
                expected_result: true,
            };
            let _gtest_are__7 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_25, Message);
                    rt::temp!(t_28, string);
                    rt::temp!(t_27, AssertHelper);
                    Message::ctor(t_25.p());
                    let a_26 = t_25.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_27.p(),
                        TestPartResult::kNonFatalFailure,
                        string_view {
                            __data_: c"../../test/unittests/heap/cppgc/member-unittest.cc".as_ptr(),
                            __size_: 50,
                        },
                        752,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_28.p(),
                                &raw const gtest_are_.assertion_result,
                                c"try_find(end_needle, compress_in_upper_halfword(end_needle))".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_28.live()
                        }),
                    );
                    AssertHelper::op_assign(t_27.live(), a_26);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(
                    MemberTest_CompressedPointerFindCandidates_Test_TestBody_Lambda_710::call(
                        &raw const try_find,
                        end_needle,
                        MemberTest_CompressedPointerFindCandidates_Test_TestBody_Lambda_729::call(
                            &raw const decompress_partially,
                            end_needle,
                        ),
                    ),
                ),
                expected_result: true,
            };
            let _gtest_are__8 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_29, Message);
                    rt::temp!(t_32, string);
                    rt::temp!(t_31, AssertHelper);
                    Message::ctor(t_29.p());
                    let a_30 = t_29.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_31.p(),
                        TestPartResult::kNonFatalFailure,
                        string_view {
                            __data_: c"../../test/unittests/heap/cppgc/member-unittest.cc".as_ptr(),
                            __size_: 50,
                        },
                        753,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_32.p(),
                                &raw const gtest_are_.assertion_result,
                                c"try_find(end_needle, decompress_partially(end_needle))".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_32.live()
                        }),
                    );
                    AssertHelper::op_assign(t_31.live(), a_30);
                }
            }
        }
        let mid_needle =
            base.wrapping_add(MemberTest_CompressedPointerFindCandidates_Test_TestBody_kMidOffset) as *mut rt::c_void;
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(
                    MemberTest_CompressedPointerFindCandidates_Test_TestBody_Lambda_710::call(
                        &raw const try_find,
                        mid_needle,
                        mid_needle,
                    ),
                ),
                expected_result: true,
            };
            let _gtest_are__9 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_33, Message);
                    rt::temp!(t_36, string);
                    rt::temp!(t_35, AssertHelper);
                    Message::ctor(t_33.p());
                    let a_34 = t_33.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_35.p(),
                        TestPartResult::kNonFatalFailure,
                        string_view {
                            __data_: c"../../test/unittests/heap/cppgc/member-unittest.cc".as_ptr(),
                            __size_: 50,
                        },
                        758,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_36.p(),
                                &raw const gtest_are_.assertion_result,
                                c"try_find(mid_needle, mid_needle)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_36.live()
                        }),
                    );
                    AssertHelper::op_assign(t_35.live(), a_34);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(
                    MemberTest_CompressedPointerFindCandidates_Test_TestBody_Lambda_710::call(
                        &raw const try_find,
                        mid_needle,
                        MemberTest_CompressedPointerFindCandidates_Test_TestBody_Lambda_720::call(
                            &raw const compress_in_lower_halfword,
                            mid_needle,
                        ),
                    ),
                ),
                expected_result: true,
            };
            let _gtest_are__10 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_37, Message);
                    rt::temp!(t_40, string);
                    rt::temp!(t_39, AssertHelper);
                    Message::ctor(t_37.p());
                    let a_38 = t_37.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_39.p(),
                        TestPartResult::kNonFatalFailure,
                        string_view {
                            __data_: c"../../test/unittests/heap/cppgc/member-unittest.cc".as_ptr(),
                            __size_: 50,
                        },
                        759,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_40.p(),
                                &raw const gtest_are_.assertion_result,
                                c"try_find(mid_needle, compress_in_lower_halfword(mid_needle))".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_40.live()
                        }),
                    );
                    AssertHelper::op_assign(t_39.live(), a_38);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(
                    MemberTest_CompressedPointerFindCandidates_Test_TestBody_Lambda_710::call(
                        &raw const try_find,
                        mid_needle,
                        MemberTest_CompressedPointerFindCandidates_Test_TestBody_Lambda_724::call(
                            &raw const compress_in_upper_halfword,
                            mid_needle,
                        ),
                    ),
                ),
                expected_result: true,
            };
            let _gtest_are__11 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_41, Message);
                    rt::temp!(t_44, string);
                    rt::temp!(t_43, AssertHelper);
                    Message::ctor(t_41.p());
                    let a_42 = t_41.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_43.p(),
                        TestPartResult::kNonFatalFailure,
                        string_view {
                            __data_: c"../../test/unittests/heap/cppgc/member-unittest.cc".as_ptr(),
                            __size_: 50,
                        },
                        760,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_44.p(),
                                &raw const gtest_are_.assertion_result,
                                c"try_find(mid_needle, compress_in_upper_halfword(mid_needle))".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_44.live()
                        }),
                    );
                    AssertHelper::op_assign(t_43.live(), a_42);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(
                    MemberTest_CompressedPointerFindCandidates_Test_TestBody_Lambda_710::call(
                        &raw const try_find,
                        mid_needle,
                        MemberTest_CompressedPointerFindCandidates_Test_TestBody_Lambda_729::call(
                            &raw const decompress_partially,
                            mid_needle,
                        ),
                    ),
                ),
                expected_result: true,
            };
            let _gtest_are__12 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_45, Message);
                    rt::temp!(t_48, string);
                    rt::temp!(t_47, AssertHelper);
                    Message::ctor(t_45.p());
                    let a_46 = t_45.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_47.p(),
                        TestPartResult::kNonFatalFailure,
                        string_view {
                            __data_: c"../../test/unittests/heap/cppgc/member-unittest.cc".as_ptr(),
                            __size_: 50,
                        },
                        761,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_48.p(),
                                &raw const gtest_are_.assertion_result,
                                c"try_find(mid_needle, decompress_partially(mid_needle))".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_48.live()
                        }),
                    );
                    AssertHelper::op_assign(t_47.live(), a_46);
                }
            }
        }
    }
}

pub static MemberTest_CompressedPointerFindCandidates_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_MemberTest_CompressedPointerFindCandidates_Test_test_info_() {
    *MemberTest_CompressedPointerFindCandidates_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, __Cr_unique_ptr_9924_59924);
        string::ctor_0(t_1.p(), c"MemberTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"CompressedPointerFindCandidates".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/heap/cppgc/member-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    709,
                );
                t_2.live()
            },
            GetTypeId_MemberTest(),
            SuiteApiResolver_MemberTest::GetSetUpCaseOrSuite(
                c"../../test/unittests/heap/cppgc/member-unittest.cc".as_ptr(),
                709,
            ),
            SuiteApiResolver_MemberTest::GetTearDownCaseOrSuite(
                c"../../test/unittests/heap/cppgc/member-unittest.cc".as_ptr(),
                709,
            ),
            __Cr_unique_ptr_9924_59924::release({
                *t_4.p() = make_unique_d496();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl MemberTest_CompressedPointerFindCandidates_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { MemberTest::dtor(this as *mut MemberTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MemberTest_CompressedPointerFindCandidates_Test_TestBody_Lambda_710 {
    pub _empty: u8,
}

impl MemberTest_CompressedPointerFindCandidates_Test_TestBody_Lambda_710 {
    #[inline]
    pub unsafe fn call(this: *const Self, candidate: *const rt::c_void, needle: *const rt::c_void) -> bool {
        let mut found: bool = false;
        CompressedPointer::internal_VisitPossiblePointers_Lambda_void_ptr_Lambda_200_cd63e(
            needle,
            MemberTest_CompressedPointerFindCandidates_Test_TestBody_Lambda_call_Lambda {
                candidate,
                found: &raw mut found,
            },
        );
        found
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MemberTest_CompressedPointerFindCandidates_Test_TestBody_Lambda_call_Lambda {
    pub candidate: *const rt::c_void,
    pub found: *mut bool,
}

impl MemberTest_CompressedPointerFindCandidates_Test_TestBody_Lambda_call_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, address: *const rt::c_void) {
        if (*this).candidate == address {
            *(*this).found = true;
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MemberTest_CompressedPointerFindCandidates_Test_TestBody_Lambda_720 {
    pub _empty: u8,
}

impl MemberTest_CompressedPointerFindCandidates_Test_TestBody_Lambda_720 {
    #[inline]
    pub unsafe fn call(this: *const Self, address: *const rt::c_void) -> *mut rt::c_void {
        CompressedPointer::Compress(address) as usize as *mut rt::c_void
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MemberTest_CompressedPointerFindCandidates_Test_TestBody_Lambda_724 {
    pub _empty: u8,
}

impl MemberTest_CompressedPointerFindCandidates_Test_TestBody_Lambda_724 {
    #[inline]
    pub unsafe fn call(this: *const Self, address: *const rt::c_void) -> *mut rt::c_void {
        (CompressedPointer::Compress(address) as usize).wrapping_shl((size_of::<u32>() * 8) as u32) as *mut rt::c_void
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MemberTest_CompressedPointerFindCandidates_Test_TestBody_Lambda_729 {
    pub _empty: u8,
}

impl MemberTest_CompressedPointerFindCandidates_Test_TestBody_Lambda_729 {
    #[inline]
    pub unsafe fn call(this: *const Self, address: *const rt::c_void) -> *mut rt::c_void {
        (CompressedPointer::Compress(address) as usize).wrapping_shl(kPointerCompressionShift) as *mut rt::c_void
    }
}

// There's at least one page that is not used in the beginning of the cage.
pub const MemberTest_CompressedPointerFindCandidates_Test_TestBody_kAssumedCageRedZone: usize = kPageSize;

pub const MemberTest_CompressedPointerFindCandidates_Test_TestBody_kReservationSize: usize =
    kCagedHeapMaxReservationSize;

pub const MemberTest_CompressedPointerFindCandidates_Test_TestBody_kMidOffset: usize =
    MemberTest_CompressedPointerFindCandidates_Test_TestBody_kReservationSize / 2;

// Define two distinct tag types for TaggedUncompressedMember
#[repr(C)]
#[derive(Clone, Copy)]
pub struct TestTag1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TestTag2 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MemberTest_TaggedUncompressedMemberSetAsAndStateChange_Test {
    pub base: MemberTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MemberTest_TaggedUncompressedMemberSetAsAndStateChange_Test_vtable {
    pub destroy: unsafe fn(*mut MemberTest_TaggedUncompressedMemberSetAsAndStateChange_Test),
    pub delete: unsafe fn(*mut MemberTest_TaggedUncompressedMemberSetAsAndStateChange_Test),
    pub SetUp: unsafe fn(*mut MemberTest_TaggedUncompressedMemberSetAsAndStateChange_Test),
    pub TearDown: unsafe fn(*mut MemberTest_TaggedUncompressedMemberSetAsAndStateChange_Test),
    pub TestBody: unsafe fn(*mut MemberTest_TaggedUncompressedMemberSetAsAndStateChange_Test),
    pub Setup: unsafe fn(
        *mut MemberTest_TaggedUncompressedMemberSetAsAndStateChange_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static MemberTest_TaggedUncompressedMemberSetAsAndStateChange_Test_VTABLE: rt::Const<(
    rt::VTable<MemberTest_TaggedUncompressedMemberSetAsAndStateChange_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: MemberTest_TaggedUncompressedMemberSetAsAndStateChange_Test_vtable {
        destroy: MemberTest_TaggedUncompressedMemberSetAsAndStateChange_Test::dtor,
        delete: |p0| unsafe {
            MemberTest_TaggedUncompressedMemberSetAsAndStateChange_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: MemberTest_TaggedUncompressedMemberSetAsAndStateChange_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl MemberTest_TaggedUncompressedMemberSetAsAndStateChange_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        MemberTest::ctor(this as *mut MemberTest);
        *(this as *mut *const rt::Table) =
            &raw const MemberTest_TaggedUncompressedMemberSetAsAndStateChange_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let obj1 = cppgc_MakeGarbageCollected_GCed_AllocationHandle_ref_336_49947(TestWithHeap::GetAllocationHandle(
            &raw const (*this).base.base.base,
        ));
        let obj2 = cppgc_MakeGarbageCollected_GCed_AllocationHandle_ref_336_49947(TestWithHeap::GetAllocationHandle(
            &raw const (*this).base.base.base,
        ));
        let mut member = rt::room!(TaggedUncompressedMember_GCed_TestTag1_TestTag2);
        TaggedUncompressedMember_GCed_TestTag1_TestTag2::ctor(&raw mut member, TestTag1 { _empty: 0 }, obj1);
        // Change pointer, keep TestTag1.
        TaggedUncompressedMember_GCed_TestTag1_TestTag2::SetAs_TestTag1(&raw mut member, obj2);
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(
                    TaggedUncompressedMember_GCed_TestTag1_TestTag2::Is_TestTag1(&raw const member),
                ),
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
                            __data_: c"../../test/unittests/heap/cppgc/member-unittest.cc".as_ptr(),
                            __size_: 50,
                        },
                        778,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_4.p(),
                                &raw const gtest_are_.assertion_result,
                                c"member.Is<TestTag1>()".as_ptr(),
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
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::internal_Compare_GCed_ptr_GCed_ptr_i8_ptr_i8_ptr_GCed_ptr_ref_GCed_ptr_ref_1415_c7d76(
                &raw mut gtest_ar,
                c"obj2".as_ptr(),
                c"member.GetUntagged()".as_ptr(),
                &raw const obj2,
                &TaggedUncompressedMember_GCed_TestTag1_TestTag2::GetUntagged(&raw const member),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_5, Message);
                    rt::temp!(t_7, AssertHelper);
                    Message::ctor(t_5.p());
                    let a_6 = t_5.live() as *const Message;
                    AssertHelper::ctor(
                        t_7.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/heap/cppgc/member-unittest.cc".as_ptr(),
                        779,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_7.live(), a_6);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::internal_Compare_GCed_ptr_GCed_ptr_i8_ptr_i8_ptr_GCed_ptr_ref_GCed_ptr_ref_1415_c7d76(
                &raw mut gtest_ar,
                c"obj2".as_ptr(),
                c"member.GetAs<TestTag1>()".as_ptr(),
                &raw const obj2,
                &TaggedUncompressedMember_GCed_TestTag1_TestTag2::GetAs_TestTag1(&raw const member),
            );
            let _gtest_ar_2 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_8, Message);
                    rt::temp!(t_10, AssertHelper);
                    Message::ctor(t_8.p());
                    let a_9 = t_8.live() as *const Message;
                    AssertHelper::ctor(
                        t_10.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/heap/cppgc/member-unittest.cc".as_ptr(),
                        780,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_10.live(), a_9);
                }
            }
        }
        // Change to TestTag2 with obj1.
        TaggedUncompressedMember_GCed_TestTag1_TestTag2::SetAs_TestTag2(&raw mut member, obj1);
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(
                    TaggedUncompressedMember_GCed_TestTag1_TestTag2::Is_TestTag2(&raw const member),
                ),
                expected_result: true,
            };
            let _gtest_are__2 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_11, Message);
                    rt::temp!(t_14, string);
                    rt::temp!(t_13, AssertHelper);
                    Message::ctor(t_11.p());
                    let a_12 = t_11.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_13.p(),
                        TestPartResult::kNonFatalFailure,
                        string_view {
                            __data_: c"../../test/unittests/heap/cppgc/member-unittest.cc".as_ptr(),
                            __size_: 50,
                        },
                        784,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_14.p(),
                                &raw const gtest_are_.assertion_result,
                                c"member.Is<TestTag2>()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_14.live()
                        }),
                    );
                    AssertHelper::op_assign(t_13.live(), a_12);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(
                    TaggedUncompressedMember_GCed_TestTag1_TestTag2::Is_TestTag1(&raw const member),
                ),
                expected_result: false,
            };
            let _gtest_are__3 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_15, Message);
                    rt::temp!(t_18, string);
                    rt::temp!(t_17, AssertHelper);
                    Message::ctor(t_15.p());
                    let a_16 = t_15.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_17.p(),
                        TestPartResult::kNonFatalFailure,
                        string_view {
                            __data_: c"../../test/unittests/heap/cppgc/member-unittest.cc".as_ptr(),
                            __size_: 50,
                        },
                        785,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_18.p(),
                                &raw const gtest_are_.assertion_result,
                                c"member.Is<TestTag1>()".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_18.live()
                        }),
                    );
                    AssertHelper::op_assign(t_17.live(), a_16);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::internal_Compare_GCed_ptr_GCed_ptr_i8_ptr_i8_ptr_GCed_ptr_ref_GCed_ptr_ref_1415_c7d76(
                &raw mut gtest_ar,
                c"obj1".as_ptr(),
                c"member.GetUntagged()".as_ptr(),
                &raw const obj1,
                &TaggedUncompressedMember_GCed_TestTag1_TestTag2::GetUntagged(&raw const member),
            );
            let _gtest_ar_3 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_19, Message);
                    rt::temp!(t_21, AssertHelper);
                    Message::ctor(t_19.p());
                    let a_20 = t_19.live() as *const Message;
                    AssertHelper::ctor(
                        t_21.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/heap/cppgc/member-unittest.cc".as_ptr(),
                        786,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_21.live(), a_20);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::internal_Compare_GCed_ptr_GCed_ptr_i8_ptr_i8_ptr_GCed_ptr_ref_GCed_ptr_ref_1415_c7d76(
                &raw mut gtest_ar,
                c"obj1".as_ptr(),
                c"member.GetAs<TestTag2>()".as_ptr(),
                &raw const obj1,
                &TaggedUncompressedMember_GCed_TestTag1_TestTag2::GetAs_TestTag2(&raw const member),
            );
            let _gtest_ar_4 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_22, Message);
                    rt::temp!(t_24, AssertHelper);
                    Message::ctor(t_22.p());
                    let a_23 = t_22.live() as *const Message;
                    AssertHelper::ctor(
                        t_24.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/heap/cppgc/member-unittest.cc".as_ptr(),
                        787,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_24.live(), a_23);
                }
            }
        }
        // Change back to TestTag1 with obj2.
        TaggedUncompressedMember_GCed_TestTag1_TestTag2::SetAs_TestTag1(&raw mut member, obj2);
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(
                    TaggedUncompressedMember_GCed_TestTag1_TestTag2::Is_TestTag1(&raw const member),
                ),
                expected_result: true,
            };
            let _gtest_are__4 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_25, Message);
                    rt::temp!(t_28, string);
                    rt::temp!(t_27, AssertHelper);
                    Message::ctor(t_25.p());
                    let a_26 = t_25.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_27.p(),
                        TestPartResult::kNonFatalFailure,
                        string_view {
                            __data_: c"../../test/unittests/heap/cppgc/member-unittest.cc".as_ptr(),
                            __size_: 50,
                        },
                        791,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_28.p(),
                                &raw const gtest_are_.assertion_result,
                                c"member.Is<TestTag1>()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_28.live()
                        }),
                    );
                    AssertHelper::op_assign(t_27.live(), a_26);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::internal_Compare_GCed_ptr_GCed_ptr_i8_ptr_i8_ptr_GCed_ptr_ref_GCed_ptr_ref_1415_c7d76(
                &raw mut gtest_ar,
                c"obj2".as_ptr(),
                c"member.GetUntagged()".as_ptr(),
                &raw const obj2,
                &TaggedUncompressedMember_GCed_TestTag1_TestTag2::GetUntagged(&raw const member),
            );
            let _gtest_ar_5 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_29, Message);
                    rt::temp!(t_31, AssertHelper);
                    Message::ctor(t_29.p());
                    let a_30 = t_29.live() as *const Message;
                    AssertHelper::ctor(
                        t_31.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/heap/cppgc/member-unittest.cc".as_ptr(),
                        792,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_31.live(), a_30);
                }
            }
        }
    }
}

pub static MemberTest_TaggedUncompressedMemberSetAsAndStateChange_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_MemberTest_TaggedUncompressedMemberSetAsAndStateChange_Test_test_info_() {
    *MemberTest_TaggedUncompressedMemberSetAsAndStateChange_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_fbe7);
        string::ctor_0(t_1.p(), c"MemberTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"TaggedUncompressedMemberSetAsAndStateChange".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/heap/cppgc/member-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    770,
                );
                t_2.live()
            },
            GetTypeId_MemberTest(),
            SuiteApiResolver_MemberTest::GetSetUpCaseOrSuite(
                c"../../test/unittests/heap/cppgc/member-unittest.cc".as_ptr(),
                770,
            ),
            SuiteApiResolver_MemberTest::GetTearDownCaseOrSuite(
                c"../../test/unittests/heap/cppgc/member-unittest.cc".as_ptr(),
                770,
            ),
            unique_ptr_fbe7::release({
                *t_4.p() = make_unique_a879();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl MemberTest_TaggedUncompressedMemberSetAsAndStateChange_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { MemberTest::dtor(this as *mut MemberTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MemberTest_TaggedUncompressedMemberTryGetAs_Test {
    pub base: MemberTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MemberTest_TaggedUncompressedMemberTryGetAs_Test_vtable {
    pub destroy: unsafe fn(*mut MemberTest_TaggedUncompressedMemberTryGetAs_Test),
    pub delete: unsafe fn(*mut MemberTest_TaggedUncompressedMemberTryGetAs_Test),
    pub SetUp: unsafe fn(*mut MemberTest_TaggedUncompressedMemberTryGetAs_Test),
    pub TearDown: unsafe fn(*mut MemberTest_TaggedUncompressedMemberTryGetAs_Test),
    pub TestBody: unsafe fn(*mut MemberTest_TaggedUncompressedMemberTryGetAs_Test),
    pub Setup:
        unsafe fn(*mut MemberTest_TaggedUncompressedMemberTryGetAs_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static MemberTest_TaggedUncompressedMemberTryGetAs_Test_VTABLE: rt::Const<(
    rt::VTable<MemberTest_TaggedUncompressedMemberTryGetAs_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: MemberTest_TaggedUncompressedMemberTryGetAs_Test_vtable {
        destroy: MemberTest_TaggedUncompressedMemberTryGetAs_Test::dtor,
        delete: |p0| unsafe {
            MemberTest_TaggedUncompressedMemberTryGetAs_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: MemberTest_TaggedUncompressedMemberTryGetAs_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl MemberTest_TaggedUncompressedMemberTryGetAs_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        MemberTest::ctor(this as *mut MemberTest);
        *(this as *mut *const rt::Table) =
            &raw const MemberTest_TaggedUncompressedMemberTryGetAs_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let obj = cppgc_MakeGarbageCollected_GCed_AllocationHandle_ref_336_49947(TestWithHeap::GetAllocationHandle(
            &raw const (*this).base.base.base,
        ));
        // Constructed with TestTag1.
        let mut member_t1 = rt::room!(TaggedUncompressedMember_GCed_TestTag1_TestTag2);
        TaggedUncompressedMember_GCed_TestTag1_TestTag2::ctor(&raw mut member_t1, TestTag1 { _empty: 0 }, obj);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::internal_Compare_GCed_ptr_GCed_ptr_i8_ptr_i8_ptr_GCed_ptr_ref_GCed_ptr_ref_1415_c7d76(
                &raw mut gtest_ar,
                c"obj".as_ptr(),
                c"member_t1.TryGetAs<TestTag1>()".as_ptr(),
                &raw const obj,
                &TaggedUncompressedMember_GCed_TestTag1_TestTag2::TryGetAs_TestTag1(&raw const member_t1),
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
                        c"../../test/unittests/heap/cppgc/member-unittest.cc".as_ptr(),
                        801,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::internal_Compare_GCed_i8_ptr_i8_ptr_mutrtcvoid_GCed_ptr_1434_a2f08(
                &raw mut gtest_ar,
                c"nullptr".as_ptr(),
                c"member_t1.TryGetAs<TestTag2>()".as_ptr(),
                std::ptr::null_mut::<rt::c_void>(),
                TaggedUncompressedMember_GCed_TestTag1_TestTag2::TryGetAs_TestTag2(&raw const member_t1),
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
                        c"../../test/unittests/heap/cppgc/member-unittest.cc".as_ptr(),
                        802,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_6.live(), a_5);
                }
            }
        }
        // Constructed with TestTag2.
        let mut member_t2 = rt::room!(TaggedUncompressedMember_GCed_TestTag1_TestTag2);
        TaggedUncompressedMember_GCed_TestTag1_TestTag2::ctor_TestTag2(&raw mut member_t2, TestTag2 { _empty: 0 }, obj);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::internal_Compare_GCed_i8_ptr_i8_ptr_mutrtcvoid_GCed_ptr_1434_a2f08(
                &raw mut gtest_ar,
                c"nullptr".as_ptr(),
                c"member_t2.TryGetAs<TestTag1>()".as_ptr(),
                std::ptr::null_mut::<rt::c_void>(),
                TaggedUncompressedMember_GCed_TestTag1_TestTag2::TryGetAs_TestTag1(&raw const member_t2),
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
                        c"../../test/unittests/heap/cppgc/member-unittest.cc".as_ptr(),
                        807,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_9.live(), a_8);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::internal_Compare_GCed_ptr_GCed_ptr_i8_ptr_i8_ptr_GCed_ptr_ref_GCed_ptr_ref_1415_c7d76(
                &raw mut gtest_ar,
                c"obj".as_ptr(),
                c"member_t2.TryGetAs<TestTag2>()".as_ptr(),
                &raw const obj,
                &TaggedUncompressedMember_GCed_TestTag1_TestTag2::TryGetAs_TestTag2(&raw const member_t2),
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
                        c"../../test/unittests/heap/cppgc/member-unittest.cc".as_ptr(),
                        808,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_12.live(), a_11);
                }
            }
        }
        // Test with nullptr.
        let mut member_null = rt::room!(TaggedUncompressedMember_GCed_TestTag1_TestTag2);
        TaggedUncompressedMember_GCed_TestTag1_TestTag2::ctor(
            &raw mut member_null,
            TestTag1 { _empty: 0 },
            std::ptr::null_mut::<GCed>(),
        );
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::internal_Compare_GCed_i8_ptr_i8_ptr_mutrtcvoid_GCed_ptr_1434_a2f08(
                &raw mut gtest_ar,
                c"nullptr".as_ptr(),
                c"member_null.TryGetAs<TestTag1>()".as_ptr(),
                std::ptr::null_mut::<rt::c_void>(),
                TaggedUncompressedMember_GCed_TestTag1_TestTag2::TryGetAs_TestTag1(&raw const member_null),
            );
            let _gtest_ar_5 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_13, Message);
                    rt::temp!(t_15, AssertHelper);
                    Message::ctor(t_13.p());
                    let a_14 = t_13.live() as *const Message;
                    AssertHelper::ctor(
                        t_15.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/heap/cppgc/member-unittest.cc".as_ptr(),
                        813,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_15.live(), a_14);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::internal_Compare_GCed_i8_ptr_i8_ptr_mutrtcvoid_GCed_ptr_1434_a2f08(
                &raw mut gtest_ar,
                c"nullptr".as_ptr(),
                c"member_null.TryGetAs<TestTag2>()".as_ptr(),
                std::ptr::null_mut::<rt::c_void>(),
                TaggedUncompressedMember_GCed_TestTag1_TestTag2::TryGetAs_TestTag2(&raw const member_null),
            );
            let _gtest_ar_6 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_16, Message);
                    rt::temp!(t_18, AssertHelper);
                    Message::ctor(t_16.p());
                    let a_17 = t_16.live() as *const Message;
                    AssertHelper::ctor(
                        t_18.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/heap/cppgc/member-unittest.cc".as_ptr(),
                        814,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_18.live(), a_17);
                }
            }
        }
    }
}

pub static MemberTest_TaggedUncompressedMemberTryGetAs_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_MemberTest_TaggedUncompressedMemberTryGetAs_Test_test_info_() {
    *MemberTest_TaggedUncompressedMemberTryGetAs_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, __Cr_unique_ptr_f5d1_bf5d1);
        string::ctor_0(t_1.p(), c"MemberTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"TaggedUncompressedMemberTryGetAs".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/heap/cppgc/member-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    795,
                );
                t_2.live()
            },
            GetTypeId_MemberTest(),
            SuiteApiResolver_MemberTest::GetSetUpCaseOrSuite(
                c"../../test/unittests/heap/cppgc/member-unittest.cc".as_ptr(),
                795,
            ),
            SuiteApiResolver_MemberTest::GetTearDownCaseOrSuite(
                c"../../test/unittests/heap/cppgc/member-unittest.cc".as_ptr(),
                795,
            ),
            __Cr_unique_ptr_f5d1_bf5d1::release({
                *t_4.p() = make_unique_4fda();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl MemberTest_TaggedUncompressedMemberTryGetAs_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { MemberTest::dtor(this as *mut MemberTest); }
}
