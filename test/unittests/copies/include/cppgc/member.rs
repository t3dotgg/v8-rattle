// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From include/cppgc/member.h

use crate::include::cppgc::internal::member_storage::{
    CompressedPointer, CompressedPointer_AtomicInitializerTag, RawPointer, op_eq, op_eq_CompressedPointer,
};
use crate::include::cppgc::internal::pointer_policies::DijkstraWriteBarrierPolicy;
use crate::include::cppgc::member::{
    BasicMember_24a8, BasicMember_BaseWithoutName_a71d, BasicMember_CompactableGCed_9dbc, BasicMember_DerivedGCed_3618,
    BasicMember_DerivedMixin_78f8, BasicMember_GCed_89ac, BasicMember_LinkedNode_fd3e, BasicMember_Small_7548,
    BasicMember_SuperClass_223c, BasicMember_const_GCed_a77d, MemberBase, MemberWithCustomBarrier,
    MemberWithCustomChecking,
};
use crate::include::cppgc::sentinel_pointer::SentinelPointer;
use crate::test_::unittests::heap::cppgc::compactor_unittest::CompactableGCed;
use crate::test_::unittests::heap::cppgc::member_unittest::{
    CustomCheckingPolicy, CustomWriteBarrierPolicy, DerivedGCed, DerivedMixin, GCed, GCedWithMembers,
};
use crate::test_::unittests::heap::cppgc::minor_gc_unittest::SimpleGCed;
use crate::test_::unittests::heap::cppgc::prefinalizer_unittest::LinkedNode;
use crate::test_::unittests::heap::cppgc::workloads_unittest::SuperClass;
use crate::test_::unittests::heap::cppgc_js::unified_heap_snapshot_unittest::BaseWithoutName;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MemberBase_CompressedPointer_AtomicInitializerTag {
    pub _empty: u8,
}

impl MemberBase<RawPointer> {
    #[inline(always)]
    pub unsafe fn internal_new_62f41() -> Self { Self { raw_: RawPointer::new() } }

    #[inline(always)]
    pub unsafe fn internal_new_void_ptr_52481(value: *const rt::c_void) -> Self {
        Self { raw_: RawPointer::new_void_ptr(value) }
    }

    #[inline(always)]
    pub unsafe fn internal_GetRaw_const_3e2e2(this: *const Self) -> *const rt::c_void {
        (*(this as *mut Self)).raw_.Load()
    }

    #[inline(always)]
    pub unsafe fn internal_GetRawAtomic_const_921d8(this: *const Self) -> *const rt::c_void {
        RawPointer::LoadAtomic(&raw const (*(this as *mut Self)).raw_)
    }

    #[inline(always)]
    pub unsafe fn internal_SetRawAtomic_void_ptr_8a1f4(this: *mut Self, value: *const rt::c_void) {
        RawPointer::StoreAtomic(&raw mut (*this).raw_, value);
    }
}

impl MemberBase<CompressedPointer> {
    #[inline(always)]
    pub unsafe fn ctor(
        this: *mut Self,
        value: *const rt::c_void,
        p2: MemberBase_CompressedPointer_AtomicInitializerTag,
    ) {
        CompressedPointer::ctor(&raw mut (*this).raw_, value, CompressedPointer_AtomicInitializerTag { _empty: 0 });
    }

    #[inline(always)]
    pub unsafe fn new_CompressedPointer(raw: CompressedPointer) -> Self { Self { raw_: raw } }

    #[inline(always)]
    pub unsafe fn ClearFromGC(this: *const Self) { CompressedPointer::Clear(&raw mut (*(this as *mut Self)).raw_); }
}

impl BasicMember_24a8 {
    #[inline(always)]
    pub unsafe fn ctor_GCedWithMembers_ptr(this: *mut Self, raw: *const GCedWithMembers) {
        *(this as *mut MemberBase<CompressedPointer>) =
            MemberBase::<CompressedPointer>::internal_new_void_ptr_686f1(raw as *const rt::c_void);
        // NOLINT
    }

    #[inline(always)]
    pub unsafe fn to_GCedWithMembers_ptr(this: *const Self) -> *const GCedWithMembers {
        Self::internal_Get_const_d65c9(this)
    }

    #[inline(always)]
    pub unsafe fn internal_GetFromGC_const_0cdf0(this: *const Self) -> *const GCedWithMembers {
        Self::internal_Get_const_d65c9(this)
    }
}

impl MemberWithCustomBarrier {
    #[inline(always)]
    pub unsafe fn internal_ctor_GCed_ptr_353f4(this: *mut Self, raw: *mut GCed) {
        *(this as *mut MemberBase<CompressedPointer>) =
            MemberBase::<CompressedPointer>::internal_new_void_ptr_686f1(raw as *const rt::c_void);
        // NOLINT
        Self::InitializingWriteBarrier(this, raw);
    }

    /// Copy assignment.
    #[inline(always)]
    pub unsafe fn op_assign_MemberWithCustomBarrier_ref(this: *mut Self, other: *const Self) -> *mut Self {
        Self::internal_op_assign_CompressedPointer_2ded8(this, Self::GetRawStorage(other))
    }

    #[inline(always)]
    pub unsafe fn internal_op_assign_GCed_ptr_73851(this: *mut Self, other: *mut GCed) -> *mut Self {
        MemberBase::<CompressedPointer>::internal_SetRawAtomic_void_ptr_b31e3(
            this as *mut MemberBase<CompressedPointer>,
            other as *const rt::c_void,
        );
        Self::AssigningWriteBarrier_GCed_ptr(this, other);
        this
    }

    #[inline(always)]
    pub unsafe fn Swap_StrongMemberTag_4111(this: *mut Self, other: *mut Self) {
        let tmp = Self::GetRawStorage(this);
        Self::op_assign_MemberWithCustomBarrier_ref(this, other);
        Self::internal_op_assign_CompressedPointer_2ded8(other, tmp);
    }

    #[inline(always)]
    pub unsafe fn internal_op_assign_CompressedPointer_2ded8(this: *mut Self, other: CompressedPointer) -> *mut Self {
        MemberBase::<CompressedPointer>::SetRawStorageAtomic(this as *mut MemberBase<CompressedPointer>, other);
        Self::internal_AssigningWriteBarrier_const_2a38a(this);
        this
    }

    #[inline(always)]
    pub unsafe fn InitializingWriteBarrier(this: *const Self, value: *mut GCed) {
        CustomWriteBarrierPolicy::InitializingBarrier(
            MemberBase::<CompressedPointer>::GetRawSlot(this as *const MemberBase<CompressedPointer>)
                as *const rt::c_void,
            value as *const rt::c_void,
        );
    }

    #[inline(always)]
    pub unsafe fn AssigningWriteBarrier_GCed_ptr(this: *const Self, value: *mut GCed) {
        CustomWriteBarrierPolicy::AssigningBarrier_0(
            MemberBase::<CompressedPointer>::GetRawSlot(this as *const MemberBase<CompressedPointer>)
                as *const rt::c_void,
            value as *const rt::c_void,
        );
    }

    #[inline(always)]
    pub unsafe fn internal_AssigningWriteBarrier_const_2a38a(this: *const Self) {
        CustomWriteBarrierPolicy::AssigningBarrier_0_CompressedPointer(
            MemberBase::<CompressedPointer>::GetRawSlot(this as *const MemberBase<CompressedPointer>)
                as *const rt::c_void,
            MemberBase::<CompressedPointer>::GetRawStorage(this as *const MemberBase<CompressedPointer>),
        );
    }
}

impl BasicMember_GCed_89ac {
    #[inline(always)]
    pub unsafe fn internal_ctor_GCed_ptr_3a504(this: *mut Self, raw: *mut GCed) {
        *(this as *mut MemberBase<RawPointer>) =
            MemberBase::<RawPointer>::internal_new_void_ptr_52481(raw as *const rt::c_void);
        // NOLINT
    }
}

impl BasicMember_BaseWithoutName_a71d {
    #[inline(always)]
    pub unsafe fn ctor_BaseWithoutName_ref(this: *mut Self, raw: *mut BaseWithoutName) {
        Self::internal_ctor_T_5f805(this, raw);
    }
}

impl BasicMember_DerivedMixin_78f8 {
    #[inline(always)]
    pub unsafe fn ctor_DerivedGCed_4b62(this: *mut Self, other: *const BasicMember_DerivedGCed_3618) {
        let p_ = BasicMember_DerivedGCed_3618::internal_Get_const_8bca7(other);
        Self::internal_ctor_T_5f805(
            this,
            if p_.is_null() { std::ptr::null_mut::<DerivedMixin>() } else { &raw mut (*p_).base_DerivedMixin },
        );
    }

    #[inline(always)]
    pub unsafe fn ctor_DerivedGCed_64d6(this: *mut Self, other: *mut BasicMember_DerivedGCed_3618) {
        let p_ = BasicMember_DerivedGCed_3618::internal_Get_const_8bca7(other);
        Self::internal_ctor_T_5f805(
            this,
            if p_.is_null() { std::ptr::null_mut::<DerivedMixin>() } else { &raw mut (*p_).base_DerivedMixin },
        );
        BasicMember_DerivedGCed_3618::internal_Clear_57ac1(other);
    }

    /// Heterogeneous copy assignment. When the source pointer have a different
    /// type, perform a compress-decompress round, because the source pointer may
    /// need to be adjusted.
    #[inline(always)]
    pub unsafe fn op_assign_DerivedGCed_01d9(this: *mut Self, other: *const BasicMember_DerivedGCed_3618) -> *mut Self {
        let p_ = BasicMember_DerivedGCed_3618::internal_Get_const_8bca7(other);
        Self::internal_op_assign_T_b2b1d(
            this,
            if p_.is_null() { std::ptr::null_mut::<DerivedMixin>() } else { &raw mut (*p_).base_DerivedMixin },
        )
    }

    /// Heterogeneous move assignment. When the source pointer have a different
    /// type, perform a compress-decompress round, because the source pointer may
    /// need to be adjusted.
    #[inline(always)]
    pub unsafe fn op_assign_DerivedGCed_9734(this: *mut Self, other: *mut BasicMember_DerivedGCed_3618) -> *mut Self {
        let p_ = BasicMember_DerivedGCed_3618::internal_Get_const_8bca7(other);
        Self::internal_op_assign_T_b2b1d(
            this,
            if p_.is_null() { std::ptr::null_mut::<DerivedMixin>() } else { &raw mut (*p_).base_DerivedMixin },
        );
        BasicMember_DerivedGCed_3618::internal_Clear_57ac1(other);
        this
    }
}

impl BasicMember_CompactableGCed_9dbc {
    #[inline(always)]
    pub unsafe fn op_assign_BasicMember_CompactableGCed_9dbc_ref(this: *mut Self, other: *const Self) -> *mut Self {
        Self::op_assign_RawPointer(this, Self::GetRawStorage(other))
    }

    #[inline(always)]
    pub unsafe fn to_CompactableGCed_ptr(this: *const Self) -> *mut CompactableGCed {
        Self::internal_Get_const_669eb(this)
    }

    #[inline(always)]
    pub unsafe fn internal_op_arrow_const_4eb02(this: *const Self) -> *mut CompactableGCed {
        Self::internal_Get_const_669eb(this)
    }

    #[inline(always)]
    pub unsafe fn op_assign_RawPointer(this: *mut Self, other: RawPointer) -> *mut Self {
        MemberBase::<RawPointer>::SetRawStorageAtomic(this as *mut MemberBase<RawPointer>, other);
        Self::internal_AssigningWriteBarrier_const_0f4a9(this);
        this
    }

    #[inline(always)]
    pub unsafe fn internal_AssigningWriteBarrier_const_0f4a9(this: *const Self) {
        DijkstraWriteBarrierPolicy::AssigningBarrier_1_RawPointer(
            MemberBase::<RawPointer>::GetRawSlot(this as *const MemberBase<RawPointer>) as *const rt::c_void,
            MemberBase::<RawPointer>::GetRawStorage(this as *const MemberBase<RawPointer>),
        );
    }
}

impl BasicMember_const_GCed_a77d {
    #[inline(always)]
    pub unsafe fn internal_op_assign_BasicMember_GCed_50b4_ref_9fcd9(this: *mut Self, other: *const Self) -> *mut Self {
        Self::internal_op_assign_CompressedPointer_85ba8(this, Self::GetRawStorage(other))
    }

    /// Move assignment.
    #[inline(always)]
    pub unsafe fn internal_op_assign_BasicMember_GCed_50b4_ref_bd141(this: *mut Self, other: *mut Self) -> *mut Self {
        Self::internal_op_assign_CompressedPointer_85ba8(this, Self::GetRawStorage(other));
        Self::internal_Clear_57ac1(other);
        this
    }

    #[inline(always)]
    pub unsafe fn internal_op_assign_GCed_ptr_f8ce3(this: *mut Self, other: *mut GCed) -> *mut Self {
        MemberBase::<CompressedPointer>::internal_SetRawAtomic_void_ptr_b31e3(
            this as *mut MemberBase<CompressedPointer>,
            other as *const rt::c_void,
        );
        this
    }

    #[inline(always)]
    pub unsafe fn Swap_bb04(this: *mut Self, other: *mut Self) {
        let tmp = Self::GetRawStorage(this);
        Self::internal_op_assign_BasicMember_GCed_50b4_ref_9fcd9(this, other);
        Self::internal_op_assign_CompressedPointer_85ba8(other, tmp);
    }

    #[inline(always)]
    pub unsafe fn internal_op_assign_CompressedPointer_85ba8(this: *mut Self, other: CompressedPointer) -> *mut Self {
        MemberBase::<CompressedPointer>::SetRawStorageAtomic(this as *mut MemberBase<CompressedPointer>, other);
        this
    }
}

impl MemberWithCustomChecking {
    #[inline(always)]
    pub unsafe fn internal_op_assign_GCed_ptr_58957(this: *mut Self, other: *mut GCed) -> *mut Self {
        MemberBase::<CompressedPointer>::internal_SetRawAtomic_void_ptr_b31e3(
            this as *mut MemberBase<CompressedPointer>,
            other as *const rt::c_void,
        );
        Self::internal_AssigningWriteBarrier_T_const_f0f59(this, other);
        Self::CheckPointer(this, other);
        this
    }

    #[inline(always)]
    pub unsafe fn CheckPointer(this: *mut Self, value: *mut GCed) {
        CustomCheckingPolicy::CheckPointer_GCed(this as *mut CustomCheckingPolicy, value);
    }
}

impl BasicMember_LinkedNode_fd3e {
    #[inline(always)]
    pub unsafe fn to_LinkedNode_ptr(this: *const Self) -> *mut LinkedNode { Self::internal_Get_const_8bca7(this) }
}

impl BasicMember_Small_7548 {
    #[inline(always)]
    pub unsafe fn to_Small_ptr(this: *const Self) -> *mut SimpleGCed<64> { Self::internal_Get_const_8bca7(this) }
}

impl BasicMember_SuperClass_223c {
    #[inline(always)]
    pub unsafe fn to_SuperClass_ptr(this: *const Self) -> *mut SuperClass { Self::internal_Get_const_8bca7(this) }
}

/// Member equality operators.
#[inline(always)]
pub unsafe fn op_eq_DerivedGCed_f26d(
    member1: *const BasicMember_DerivedGCed_3618,
    member2: *const BasicMember_DerivedMixin_78f8,
) -> bool {
    // Otherwise, check decompressed pointers.
    let p_ = BasicMember_DerivedGCed_3618::internal_Get_const_8bca7(member1);
    (if p_.is_null() { std::ptr::null_mut::<DerivedMixin>() } else { &raw mut (*p_).base_DerivedMixin })
        == BasicMember_DerivedMixin_78f8::internal_Get_const_8bca7(member2)
}

#[inline(always)]
pub unsafe fn op_ne_DerivedGCed_c073(
    member1: *const BasicMember_DerivedGCed_3618,
    member2: *const BasicMember_DerivedMixin_78f8,
) -> bool {
    !op_eq_DerivedGCed_f26d(member1, member2)
}

/// Equality with raw pointers.
#[inline(always)]
pub unsafe fn op_eq_CompactableGCed_c2e9(
    member: *const BasicMember_CompactableGCed_9dbc,
    raw: *mut CompactableGCed,
) -> bool {
    // Never allow comparison with erased pointers.
    // Check compressed pointers if types are the same.
    op_eq(BasicMember_CompactableGCed_9dbc::GetRawStorage(member), RawPointer::new_void_ptr(raw as *const rt::c_void))
}

#[inline(always)]
pub unsafe fn op_eq_DerivedMixin_186c(member: *const BasicMember_DerivedMixin_78f8, raw: *mut DerivedGCed) -> bool {
    // Never allow comparison with erased pointers.
    // Cast the raw pointer to T, which may adjust the pointer.
    op_eq_CompressedPointer(
        BasicMember_DerivedMixin_78f8::GetRawStorage(member),
        CompressedPointer::new_void_ptr(if raw.is_null() {
            std::ptr::null_mut::<DerivedMixin>()
        } else {
            &raw mut (*raw).base_DerivedMixin
        } as *const rt::c_void),
    )
}

#[inline(always)]
pub unsafe fn op_eq_GCed_a9de(member: *const BasicMember_const_GCed_a77d, raw: *const GCed) -> bool {
    // Never allow comparison with erased pointers.
    // Check compressed pointers if types are the same.
    op_eq_CompressedPointer(
        BasicMember_const_GCed_a77d::GetRawStorage(member),
        CompressedPointer::new_void_ptr(raw as *const rt::c_void),
    )
}

#[inline(always)]
pub unsafe fn op_ne_DerivedMixin_4764(member: *const BasicMember_DerivedMixin_78f8, raw: *mut DerivedGCed) -> bool {
    !op_eq_DerivedMixin_186c(member, raw)
}

#[inline(always)]
pub unsafe fn op_eq_CompactableGCed_e623(
    raw: *mut CompactableGCed,
    member: *const BasicMember_CompactableGCed_9dbc,
) -> bool {
    op_eq_CompactableGCed_c2e9(member, raw)
}

#[inline(always)]
pub unsafe fn op_ne_CompactableGCed_3237(
    raw: *mut CompactableGCed,
    member: *const BasicMember_CompactableGCed_9dbc,
) -> bool {
    !op_eq_CompactableGCed_e623(raw, member)
}

/// Equality with sentinel.
#[inline(always)]
pub unsafe fn op_eq_GCed_8779(member: *const MemberWithCustomBarrier, p2: SentinelPointer) -> bool {
    MemberWithCustomBarrier::GetRawStorage(member).IsSentinel()
}

#[inline(always)]
pub unsafe fn op_eq_GCed_8c60(s: SentinelPointer, member: *const MemberWithCustomBarrier) -> bool {
    op_eq_GCed_8779(member, s)
}
