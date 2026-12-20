// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From include/cppgc/member.h

use crate::include::cppgc::internal::member_storage;
use crate::include::cppgc::internal::member_storage::{
    CompressedPointer, CompressedPointerAtomicInitializerTag, RawPointer,
};
use crate::include::cppgc::internal::pointer_policies::{DijkstraWriteBarrierPolicy, NoWriteBarrierPolicy};
use crate::include::cppgc::member::{
    BasicMember, BasicMemberCompactableGCed, MemberBase, MemberWithCustomBarrier, MemberWithCustomChecking, eq_member,
};
use crate::include::cppgc::sentinel_pointer::SentinelPointer;
use crate::opaque::{StrongMemberTag, UntracedMemberTag, WeakMemberTag};
use crate::test_::unittests::heap::cppgc::compactor_unittest::CompactableGCed;
use crate::test_::unittests::heap::cppgc::member_unittest::{
    CustomCheckingPolicy, CustomWriteBarrierPolicy, DerivedGCed, DerivedMixin, GCed, GCedWithMembers,
};
use crate::test_::unittests::heap::cppgc::minor_gc_unittest::Small;
use crate::test_::unittests::heap::cppgc::prefinalizer_unittest::LinkedNode;
use crate::test_::unittests::heap::cppgc::workloads_unittest::SuperClass;
use crate::test_::unittests::heap::cppgc_js::unified_heap_snapshot_unittest::BaseWithoutName;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MemberBaseAtomicInitializerTag {
    pub _empty: u8,
}

impl MemberBase<CompressedPointer> {
    #[inline(always)]
    pub unsafe fn construct(this: *mut Self, value: *const rt::c_void, p2: MemberBaseAtomicInitializerTag) {
        CompressedPointer::construct(&raw mut (*this).raw, value, CompressedPointerAtomicInitializerTag { _empty: 0 });
    }

    #[inline(always)]
    pub unsafe fn with_raw(raw: CompressedPointer) -> Self { Self { raw } }

    #[inline(always)]
    pub unsafe fn clear_from_gc(this: *const Self) { CompressedPointer::clear(&raw mut (*(this as *mut Self)).raw); }
}

impl MemberBase<RawPointer> {
    #[inline(always)]
    pub unsafe fn get_raw(this: *const Self) -> *const rt::c_void { (*(this as *mut Self)).raw.load() }
}

impl BasicMember<GCedWithMembers, WeakMemberTag, DijkstraWriteBarrierPolicy> {
    #[inline(always)]
    pub unsafe fn construct_from_g_ced_with_members(this: *mut Self, raw: *const GCedWithMembers) {
        *(this as *mut MemberBase<CompressedPointer>) =
            MemberBase::<CompressedPointer>::with_value(raw as *const rt::c_void);
        // NOLINT
    }

    #[inline(always)]
    pub unsafe fn to_g_ced_with_members_ptr(this: *const Self) -> *const GCedWithMembers { Self::get_2(this) }

    #[inline(always)]
    pub unsafe fn get_from_gc_g_ced_with_members(this: *const Self) -> *const GCedWithMembers { Self::get_2(this) }
}

impl MemberWithCustomBarrier {
    #[inline(always)]
    pub unsafe fn construct_from_g_ced(this: *mut Self, raw: *mut GCed) {
        *(this as *mut MemberBase<CompressedPointer>) =
            MemberBase::<CompressedPointer>::with_value(raw as *const rt::c_void);
        // NOLINT
        Self::initializing_write_barrier(this, raw);
    }

    #[inline(always)]
    pub unsafe fn initializing_write_barrier(this: *const Self, value: *mut GCed) {
        CustomWriteBarrierPolicy::initializing_barrier(
            MemberBase::<CompressedPointer>::get_raw_slot(this as *const MemberBase<CompressedPointer>)
                as *const rt::c_void,
            value as *const rt::c_void,
        );
    }
}

impl BasicMember<BaseWithoutName, StrongMemberTag, DijkstraWriteBarrierPolicy> {
    #[inline(always)]
    pub unsafe fn construct_from_base_without_name(this: *mut Self, raw: *mut BaseWithoutName) {
        Self::construct(this, raw);
    }
}

impl BasicMember<DerivedMixin, StrongMemberTag, DijkstraWriteBarrierPolicy> {
    #[inline(always)]
    pub unsafe fn construct_from_derived_g_ced_copy(
        this: *mut Self,
        other: *const BasicMember<DerivedGCed, StrongMemberTag, DijkstraWriteBarrierPolicy>,
    ) {
        let p_ = <BasicMember<DerivedGCed, StrongMemberTag, DijkstraWriteBarrierPolicy>>::get(other);
        Self::construct(
            this,
            if p_.is_null() { std::ptr::null_mut::<DerivedMixin>() } else { rt::base_after::<GCed, _, _>(p_) },
        );
    }

    #[inline(always)]
    pub unsafe fn construct_from_derived_g_ced(
        this: *mut Self,
        other: *mut BasicMember<DerivedGCed, StrongMemberTag, DijkstraWriteBarrierPolicy>,
    ) {
        let p_ = <BasicMember<DerivedGCed, StrongMemberTag, DijkstraWriteBarrierPolicy>>::get(other);
        Self::construct(
            this,
            if p_.is_null() { std::ptr::null_mut::<DerivedMixin>() } else { rt::base_after::<GCed, _, _>(p_) },
        );
        <BasicMember<DerivedGCed, StrongMemberTag, DijkstraWriteBarrierPolicy>>::clear(other);
    }

    /// Heterogeneous copy assignment. When the source pointer have a different
    /// type, perform a compress-decompress round, because the source pointer may
    /// need to be adjusted.
    #[inline(always)]
    pub unsafe fn assign_basic_member_copy(
        this: *mut Self,
        other: *const BasicMember<DerivedGCed, StrongMemberTag, DijkstraWriteBarrierPolicy>,
    ) -> *mut Self {
        let p_ = <BasicMember<DerivedGCed, StrongMemberTag, DijkstraWriteBarrierPolicy>>::get(other);
        Self::assign_ptr(
            this,
            if p_.is_null() { std::ptr::null_mut::<DerivedMixin>() } else { rt::base_after::<GCed, _, _>(p_) },
        )
    }

    /// Heterogeneous move assignment. When the source pointer have a different
    /// type, perform a compress-decompress round, because the source pointer may
    /// need to be adjusted.
    #[inline(always)]
    pub unsafe fn assign_basic_member(
        this: *mut Self,
        other: *mut BasicMember<DerivedGCed, StrongMemberTag, DijkstraWriteBarrierPolicy>,
    ) -> *mut Self {
        let p_ = <BasicMember<DerivedGCed, StrongMemberTag, DijkstraWriteBarrierPolicy>>::get(other);
        Self::assign_ptr(
            this,
            if p_.is_null() { std::ptr::null_mut::<DerivedMixin>() } else { rt::base_after::<GCed, _, _>(p_) },
        );
        <BasicMember<DerivedGCed, StrongMemberTag, DijkstraWriteBarrierPolicy>>::clear(other);
        this
    }
}

impl MemberWithCustomChecking {
    #[inline(always)]
    pub unsafe fn assign_ptr(this: *mut Self, other: *mut GCed) -> *mut Self {
        MemberBase::<CompressedPointer>::set_raw_atomic(
            this as *mut MemberBase<CompressedPointer>,
            other as *const rt::c_void,
        );
        Self::assigning_write_barrier_with_value(this, other);
        Self::check_pointer(this, other);
        this
    }

    #[inline(always)]
    pub unsafe fn check_pointer(this: *mut Self, value: *mut GCed) {
        CustomCheckingPolicy::check_pointer(this as *mut CustomCheckingPolicy, value);
    }
}

impl BasicMember<GCed, UntracedMemberTag, NoWriteBarrierPolicy> {
    #[inline(always)]
    pub unsafe fn assign_ptr_g_ced(this: *mut Self, other: *mut GCed) -> *mut Self {
        MemberBase::<CompressedPointer>::set_raw_atomic(
            this as *mut MemberBase<CompressedPointer>,
            other as *const rt::c_void,
        );
        this
    }

    #[inline(always)]
    pub unsafe fn assign_g_ced(this: *mut Self, other: CompressedPointer) -> *mut Self {
        MemberBase::<CompressedPointer>::set_raw_storage_atomic(this as *mut MemberBase<CompressedPointer>, other);
        this
    }
}

impl BasicMemberCompactableGCed {
    #[inline(always)]
    pub unsafe fn to_compactable_g_ced_ptr(this: *const Self) -> *mut CompactableGCed { Self::get(this) }
}

impl BasicMember<LinkedNode, StrongMemberTag, DijkstraWriteBarrierPolicy> {
    #[inline(always)]
    pub unsafe fn to_linked_node_ptr(this: *const Self) -> *mut LinkedNode { Self::get(this) }
}

impl BasicMember<Small, StrongMemberTag, DijkstraWriteBarrierPolicy> {
    #[inline(always)]
    pub unsafe fn to_small_ptr(this: *const Self) -> *mut Small { Self::get(this) }
}

impl BasicMember<SuperClass, WeakMemberTag, DijkstraWriteBarrierPolicy> {
    #[inline(always)]
    pub unsafe fn to_super_class_ptr(this: *const Self) -> *mut SuperClass { Self::get(this) }
}

/// Member equality operators.
#[inline(always)]
pub unsafe fn eq(
    member1: *const BasicMember<DerivedGCed, StrongMemberTag, DijkstraWriteBarrierPolicy>,
    member2: *const BasicMember<DerivedMixin, StrongMemberTag, DijkstraWriteBarrierPolicy>,
) -> bool {
    // Otherwise, check decompressed pointers.
    let p_ = <BasicMember<DerivedGCed, StrongMemberTag, DijkstraWriteBarrierPolicy>>::get(member1);
    (if p_.is_null() { std::ptr::null_mut::<DerivedMixin>() } else { rt::base_after::<GCed, _, DerivedMixin>(p_) })
        == <BasicMember<DerivedMixin, StrongMemberTag, DijkstraWriteBarrierPolicy>>::get(member2)
}

/// Equality with raw pointers.
#[inline(always)]
pub unsafe fn eq_member_derived_mixin(
    member: *const BasicMember<DerivedMixin, StrongMemberTag, DijkstraWriteBarrierPolicy>,
    raw: *mut DerivedGCed,
) -> bool {
    // Never allow comparison with erased pointers.
    // Cast the raw pointer to T, which may adjust the pointer.
    member_storage::eq(
        <BasicMember<DerivedMixin, StrongMemberTag, DijkstraWriteBarrierPolicy>>::get_raw_storage(member),
        CompressedPointer::with_ptr(if raw.is_null() {
            std::ptr::null_mut::<DerivedMixin>()
        } else {
            rt::base_after::<GCed, _, DerivedMixin>(raw)
        } as *const rt::c_void),
    )
}

#[inline(always)]
pub unsafe fn eq_member_g_ced(
    member: *const BasicMember<GCed, UntracedMemberTag, NoWriteBarrierPolicy>,
    raw: *const GCed,
) -> bool {
    // Never allow comparison with erased pointers.
    // Check compressed pointers if types are the same.
    member_storage::eq(
        <BasicMember<GCed, UntracedMemberTag, NoWriteBarrierPolicy>>::get_raw_storage(member),
        CompressedPointer::with_ptr(raw as *const rt::c_void),
    )
}

#[inline(always)]
pub unsafe fn ne(
    member: *const BasicMember<DerivedMixin, StrongMemberTag, DijkstraWriteBarrierPolicy>,
    raw: *mut DerivedGCed,
) -> bool {
    !eq_member_derived_mixin(member, raw)
}

#[inline(always)]
pub unsafe fn eq_compactable_g_ced(raw: *mut CompactableGCed, member: *const BasicMemberCompactableGCed) -> bool {
    eq_member::<CompactableGCed, StrongMemberTag, DijkstraWriteBarrierPolicy, RawPointer>(member, raw)
}

#[inline(always)]
pub unsafe fn ne_compactable_g_ced(raw: *mut CompactableGCed, member: *const BasicMemberCompactableGCed) -> bool {
    !eq_compactable_g_ced(raw, member)
}

/// Equality with sentinel.
#[inline(always)]
pub unsafe fn eq_member_with_custom_barrier(member: *const MemberWithCustomBarrier, p2: SentinelPointer) -> bool {
    MemberWithCustomBarrier::get_raw_storage(member).is_sentinel()
}

#[inline(always)]
pub unsafe fn eq_sentinel_pointer(s: SentinelPointer, member: *const MemberWithCustomBarrier) -> bool {
    eq_member_with_custom_barrier(member, s)
}
