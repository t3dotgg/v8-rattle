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
use crate::opaque::{StrongMemberTag, UntracedMemberTag};
use crate::test_::unittests::heap::cppgc::compactor_unittest::CompactableGCed;
use crate::test_::unittests::heap::cppgc::member_unittest::{
    CustomCheckingPolicy, CustomWriteBarrierPolicy, DerivedGCed, DerivedMixin, GCed,
};
use crate::test_::unittests::heap::cppgc_js::unified_heap_snapshot_unittest::BaseWithoutName;
use rt::{Place as _, Ptr, Text as _};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MemberBaseAtomicInitializerTag {
    pub _empty: u8,
}

impl MemberBase<CompressedPointer> {
    #[inline(always)]
    pub unsafe fn construct(&self, value: Ptr<rt::c_void>, p2: MemberBaseAtomicInitializerTag) {
        self.raw.construct(value, CompressedPointerAtomicInitializerTag { _empty: 0 });
    }

    #[inline(always)]
    pub unsafe fn with_raw(raw: CompressedPointer) -> Self { Self { raw } }

    #[inline(always)]
    pub unsafe fn clear_from_gc(&self) { self.raw.clear(); }
}

impl MemberBase<RawPointer> {
    #[inline(always)]
    pub unsafe fn get_raw(&self) -> Ptr<rt::c_void> { self.raw.load() }

    #[inline(always)]
    pub unsafe fn get_raw_atomic(&self) -> Ptr<rt::c_void> { self.raw.load_atomic() }

    #[inline(always)]
    pub unsafe fn set_raw_atomic(&self, value: Ptr<rt::c_void>) { self.raw.store_atomic(value); }
}

impl MemberWithCustomBarrier {
    #[inline(always)]
    pub unsafe fn construct_from_g_ced(&self, raw: Ptr<GCed>) {
        *self.p().cast::<MemberBase<CompressedPointer>>().m() = MemberBase::with_value(raw.cast());
        // NOLINT
        self.initializing_write_barrier(raw);
    }

    #[inline(always)]
    pub unsafe fn initializing_write_barrier(&self, value: Ptr<GCed>) {
        CustomWriteBarrierPolicy::initializing_barrier(
            self.p().cast::<MemberBase<CompressedPointer>>().get_raw_slot().cast(),
            value.cast(),
        );
    }
}

impl BasicMember<BaseWithoutName, StrongMemberTag, DijkstraWriteBarrierPolicy> {
    #[inline(always)]
    pub unsafe fn construct_from_base_without_name(&self, raw: Ptr<BaseWithoutName>) { self.construct(raw); }
}

impl BasicMember<DerivedMixin, StrongMemberTag, DijkstraWriteBarrierPolicy> {
    #[inline(always)]
    pub unsafe fn construct_from_derived_g_ced_copy(
        &self,
        other: Ptr<BasicMember<DerivedGCed, StrongMemberTag, DijkstraWriteBarrierPolicy>>,
    ) {
        self.construct({
            let p_ = other.get();
            if p_.is_null() { Ptr::null() } else { p_.cast::<u8>().add(size_of::<GCed>()).cast() }
        });
    }

    #[inline(always)]
    pub unsafe fn construct_from_derived_g_ced(
        &self,
        other: Ptr<BasicMember<DerivedGCed, StrongMemberTag, DijkstraWriteBarrierPolicy>>,
    ) {
        self.construct({
            let p_ = other.get();
            if p_.is_null() { Ptr::null() } else { p_.cast::<u8>().add(size_of::<GCed>()).cast() }
        });
        other.clear();
    }

    /// Heterogeneous copy assignment. When the source pointer have a different
    /// type, perform a compress-decompress round, because the source pointer may
    /// need to be adjusted.
    #[inline(always)]
    pub unsafe fn assign_basic_member_copy(
        &self,
        other: Ptr<BasicMember<DerivedGCed, StrongMemberTag, DijkstraWriteBarrierPolicy>>,
    ) -> Ptr<Self> {
        self.assign_ptr({
            let p_ = other.get();
            if p_.is_null() { Ptr::null() } else { p_.cast::<u8>().add(size_of::<GCed>()).cast() }
        })
    }

    /// Heterogeneous move assignment. When the source pointer have a different
    /// type, perform a compress-decompress round, because the source pointer may
    /// need to be adjusted.
    #[inline(always)]
    pub unsafe fn assign_basic_member(
        &self,
        other: Ptr<BasicMember<DerivedGCed, StrongMemberTag, DijkstraWriteBarrierPolicy>>,
    ) -> Ptr<Self> {
        self.assign_ptr({
            let p_ = other.get();
            if p_.is_null() { Ptr::null() } else { p_.cast::<u8>().add(size_of::<GCed>()).cast() }
        });
        other.clear();
        self.p()
    }
}

impl MemberWithCustomChecking {
    #[inline(always)]
    pub unsafe fn assign_ptr(&self, other: Ptr<GCed>) -> Ptr<Self> {
        self.p().cast::<MemberBase<CompressedPointer>>().set_raw_atomic(other.cast());
        self.assigning_write_barrier_with_value(other);
        self.check_pointer(other);
        self.p()
    }

    #[inline(always)]
    pub unsafe fn check_pointer(&self, value: Ptr<GCed>) {
        self.p().cast::<CustomCheckingPolicy>().check_pointer(value);
    }
}

impl BasicMember<GCed, UntracedMemberTag, NoWriteBarrierPolicy> {
    #[inline(always)]
    pub unsafe fn assign_ptr_g_ced(&self, other: Ptr<GCed>) -> Ptr<Self> {
        self.p().cast::<MemberBase<CompressedPointer>>().set_raw_atomic(other.cast());
        self.p()
    }

    #[inline(always)]
    pub unsafe fn assign_g_ced(&self, other: CompressedPointer) -> Ptr<Self> {
        self.p().cast::<MemberBase<CompressedPointer>>().set_raw_storage_atomic(other);
        self.p()
    }
}

/// Member equality operators.
#[inline(always)]
pub unsafe fn eq(
    member1: Ptr<BasicMember<DerivedGCed, StrongMemberTag, DijkstraWriteBarrierPolicy>>,
    member2: Ptr<BasicMember<DerivedMixin, StrongMemberTag, DijkstraWriteBarrierPolicy>>,
) -> bool {
    // Otherwise, check decompressed pointers.
    let p_ = member1.get();
    (if p_.is_null() { Ptr::null() } else { p_.cast::<u8>().add(size_of::<GCed>()).cast() }) == member2.get()
}

/// Equality with raw pointers.
#[inline(always)]
pub unsafe fn eq_derived_mixin(
    member: Ptr<BasicMember<DerivedMixin, StrongMemberTag, DijkstraWriteBarrierPolicy>>,
    raw: Ptr<DerivedGCed>,
) -> bool {
    // Never allow comparison with erased pointers.
    // Cast the raw pointer to T, which may adjust the pointer.
    member_storage::eq(
        member.get_raw_storage(),
        CompressedPointer::with_ptr(
            (if raw.is_null() { Ptr::<DerivedMixin>::null() } else { rt::base_after!(raw, GCed, DerivedMixin) }).cast(),
        ),
    )
}

#[inline(always)]
pub unsafe fn ne(
    member: Ptr<BasicMember<DerivedMixin, StrongMemberTag, DijkstraWriteBarrierPolicy>>,
    raw: Ptr<DerivedGCed>,
) -> bool {
    !eq_derived_mixin(member, raw)
}

#[inline(always)]
pub unsafe fn eq_compactable_g_ced(raw: Ptr<CompactableGCed>, member: Ptr<BasicMemberCompactableGCed>) -> bool {
    eq_member(member, raw)
}

#[inline(always)]
pub unsafe fn ne_compactable_g_ced(raw: Ptr<CompactableGCed>, member: Ptr<BasicMemberCompactableGCed>) -> bool {
    !eq_compactable_g_ced(raw, member)
}

/// Equality with sentinel.
#[inline(always)]
pub unsafe fn eq_member_with_custom_barrier(member: Ptr<MemberWithCustomBarrier>, p2: SentinelPointer) -> bool {
    member.get_raw_storage().is_sentinel()
}

#[inline(always)]
pub unsafe fn eq_sentinel_pointer(s: SentinelPointer, member: Ptr<MemberWithCustomBarrier>) -> bool {
    eq_member_with_custom_barrier(member, s)
}
