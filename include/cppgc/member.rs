// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From include/cppgc/member.h

use crate::include::cppgc::internal::member_storage::{CompressedPointer, RawPointer, op_eq_CompressedPointer};
use crate::include::cppgc::internal::pointer_policies::{
    DijkstraWriteBarrierPolicy, DisabledCheckingPolicy, NoWriteBarrierPolicy,
};
use crate::include::cppgc::persistent::BasicPersistent;
use crate::include::cppgc::sentinel_pointer::SentinelPointer;
use crate::lib::__atomic::atomic::__Cr___atomic_base_65f19;
use crate::lib::__atomic::memory_order::memory_order_relaxed;
use crate::lib::__atomic::support::c11::__Cr___cxx_atomic_base_impl_4cd1b;
use crate::opaque::{Dummy, StrongMemberTag, UntracedMemberTag, WeakMemberTag};
use crate::src::inspector::v8_console::V8Console;
#[cfg(feature = "cppgc_benchmarks")]
use crate::test_::benchmarks::cpp::cppgc::binary_trees_perf::TreeNode;
#[cfg(feature = "cppgc_benchmarks")]
use crate::test_::benchmarks::cpp::cppgc::trace_perf::{GCedWithMixin, Mixin};
#[cfg(feature = "samples")]
use crate::samples::cppgc::hello_world::Rope;
#[cfg(feature = "unittests")]
use crate::test_::unittests::copies::include::cppgc::member::MemberBase_CompressedPointer_AtomicInitializerTag;
#[cfg(feature = "unittests")]
use crate::test_::unittests::heap::cppgc::allocation_unittest::MovableSampledGCed;
#[cfg(feature = "unittests")]
use crate::test_::unittests::heap::cppgc::compactor_unittest::CompactableGCed;
#[cfg(feature = "unittests")]
use crate::test_::unittests::heap::cppgc::concurrent_marking_unittest::{
    ConcurrentlyTraceable, NotConcurrentlyTraceable, WeakTableBacking,
};
#[cfg(feature = "unittests")]
use crate::test_::unittests::heap::cppgc::ephemeron_pair_unittest::KeyWithCallback;
#[cfg(feature = "unittests")]
use crate::test_::unittests::heap::cppgc::heap_unittest::GCedWithFinalizer;
#[cfg(feature = "unittests")]
use crate::test_::unittests::heap::cppgc::marker_unittest::{GCedWithCallback, SimpleObject};
#[cfg(feature = "unittests")]
use crate::test_::unittests::heap::cppgc::marking_verifier_unittest::GCedWithCallbackAndChild;
#[cfg(feature = "unittests")]
use crate::test_::unittests::heap::cppgc::marking_visitor_unittest::{
    GCedWithDestructor, GCedWithInConstructionCallback, MixinWithInConstructionCallback,
};
#[cfg(feature = "unittests")]
use crate::test_::unittests::heap::cppgc::member_unittest::{
    CustomCheckingPolicy, CustomWriteBarrierPolicy, DerivedGCed, DerivedMixin, GCed, GCedWithMembers,
};
#[cfg(feature = "unittests")]
use crate::test_::unittests::heap::cppgc::minor_gc_unittest::{
    NestedInConstructionWithYoungRef_0, SimpleGCed, SimpleGCedBase,
};
#[cfg(feature = "unittests")]
use crate::test_::unittests::heap::cppgc::prefinalizer_unittest::LinkedNode;
#[cfg(feature = "unittests")]
use crate::test_::unittests::heap::cppgc::visitor_unittest::{GCedMixin, GCedWithComposite};
#[cfg(feature = "unittests")]
use crate::test_::unittests::heap::cppgc::workloads_unittest::{PointsBack, SubData, SuperClass};
#[cfg(feature = "unittests")]
use crate::test_::unittests::heap::cppgc_js::unified_heap_snapshot_unittest::{
    BaseWithoutName, EphemeronContainerBacking, EphemeronKey, EphemeronValue,
};

/// MemberBase always refers to the object as const object and defers to
/// BasicMember on casting to the right type as needed.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct MemberBase<StorageType> {
    pub raw_: StorageType,
}

impl MemberBase<CompressedPointer> {
    #[inline(always)]
    pub unsafe fn internal_new_void_ptr_686f1(value: *const rt::c_void) -> Self {
        Self { raw_: CompressedPointer::new_void_ptr(value) }
    }

    #[inline(always)]
    pub unsafe fn internal_GetRaw_const_a1a07(this: *const Self) -> *const rt::c_void {
        (*(this as *mut Self)).raw_.Load()
    }

    #[inline(always)]
    pub unsafe fn internal_GetRawAtomic_const_ae8e3(this: *const Self) -> *const rt::c_void {
        CompressedPointer::LoadAtomic(&raw const (*(this as *mut Self)).raw_)
    }

    #[inline(always)]
    pub unsafe fn IsCleared(this: *const Self) -> bool { (*(this as *mut Self)).raw_.IsCleared() }
}

impl<StorageType: Copy> MemberBase<StorageType> {
    #[inline(always)]
    pub unsafe fn GetRawSlot(this: *const Self) -> *mut *const rt::c_void { this as *mut *const rt::c_void }

    #[inline(always)]
    pub unsafe fn GetRawStorage(this: *const Self) -> StorageType { (*(this as *mut Self)).raw_ }

    #[inline(always)]
    pub unsafe fn SetRawStorageAtomic(this: *mut Self, other: StorageType) {
        __Cr___atomic_base_65f19::<StorageType, __Cr___cxx_atomic_base_impl_4cd1b<StorageType>>::store(
            &raw mut (*this).raw_
                as *mut __Cr___atomic_base_65f19<StorageType, __Cr___cxx_atomic_base_impl_4cd1b<StorageType>>,
            other,
            memory_order_relaxed,
        );
    }
}

/// The basic class from which all Member classes are 'generated'.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct BasicMember<T, WeaknessTag, WriteBarrierPolicy, CheckingPolicy, StorageType> {
    pub base: MemberBase<StorageType>,
    pub _of: std::marker::PhantomData<(T, WeaknessTag, WriteBarrierPolicy, CheckingPolicy)>,
}

#[cfg(feature = "cppgc_benchmarks")]
pub type BasicMember_TreeNode_411a =
    BasicMember<TreeNode, StrongMemberTag, DijkstraWriteBarrierPolicy, DisabledCheckingPolicy, CompressedPointer>;

#[cfg(feature = "samples")]
pub type BasicMember_Rope_0d43 =
    BasicMember<Rope, StrongMemberTag, DijkstraWriteBarrierPolicy, DisabledCheckingPolicy, CompressedPointer>;

#[cfg(feature = "unittests")]
pub type BasicMember_const_GCed_a6c6 =
    BasicMember<GCed, StrongMemberTag, DijkstraWriteBarrierPolicy, DisabledCheckingPolicy, CompressedPointer>;

#[cfg(feature = "unittests")]
pub type BasicMember_const_GCed_a77d =
    BasicMember<GCed, UntracedMemberTag, NoWriteBarrierPolicy, DisabledCheckingPolicy, CompressedPointer>;

#[cfg(feature = "unittests")]
pub type BasicMember_const_GCed_e2ca =
    BasicMember<GCed, WeakMemberTag, DijkstraWriteBarrierPolicy, DisabledCheckingPolicy, CompressedPointer>;

#[cfg(feature = "unittests")]
pub type BasicMember_24a8 =
    BasicMember<GCedWithMembers, WeakMemberTag, DijkstraWriteBarrierPolicy, DisabledCheckingPolicy, CompressedPointer>;

#[cfg(feature = "unittests")]
pub type BasicMember_f489 =
    BasicMember<MovableSampledGCed, StrongMemberTag, DijkstraWriteBarrierPolicy, DisabledCheckingPolicy, RawPointer>;

#[cfg(feature = "unittests")]
pub type BasicMember_CompactableGCed_9dbc =
    BasicMember<CompactableGCed, StrongMemberTag, DijkstraWriteBarrierPolicy, DisabledCheckingPolicy, RawPointer>;

#[cfg(feature = "unittests")]
pub type BasicMember_cfe0 = BasicMember<
    ConcurrentlyTraceable,
    StrongMemberTag,
    DijkstraWriteBarrierPolicy,
    DisabledCheckingPolicy,
    CompressedPointer,
>;

#[cfg(feature = "unittests")]
pub type BasicMember_DerivedGCed_3618 =
    BasicMember<DerivedGCed, StrongMemberTag, DijkstraWriteBarrierPolicy, DisabledCheckingPolicy, CompressedPointer>;

#[cfg(feature = "unittests")]
pub type BasicMember_DerivedGCed_fc00 =
    BasicMember<DerivedGCed, UntracedMemberTag, NoWriteBarrierPolicy, DisabledCheckingPolicy, CompressedPointer>;

#[cfg(feature = "unittests")]
pub type BasicMember_DerivedGCed_b3a2 =
    BasicMember<DerivedGCed, WeakMemberTag, DijkstraWriteBarrierPolicy, DisabledCheckingPolicy, CompressedPointer>;

#[cfg(feature = "unittests")]
pub type BasicMember_DerivedMixin_78f8 =
    BasicMember<DerivedMixin, StrongMemberTag, DijkstraWriteBarrierPolicy, DisabledCheckingPolicy, CompressedPointer>;

#[cfg(feature = "unittests")]
pub type MemberWithCustomBarrier =
    BasicMember<GCed, StrongMemberTag, CustomWriteBarrierPolicy, DisabledCheckingPolicy, CompressedPointer>;

#[cfg(feature = "unittests")]
pub type MemberWithCustomChecking =
    BasicMember<GCed, StrongMemberTag, DijkstraWriteBarrierPolicy, CustomCheckingPolicy, CompressedPointer>;

#[cfg(feature = "unittests")]
pub type BasicMember_GCed_78d7 = BasicMember<
    crate::test_::unittests::heap::cppgc::ephemeron_pair_unittest::GCed,
    StrongMemberTag,
    DijkstraWriteBarrierPolicy,
    DisabledCheckingPolicy,
    CompressedPointer,
>;

#[cfg(feature = "unittests")]
pub type BasicMember_GCed_96c5 = BasicMember<
    crate::test_::unittests::heap::cppgc::marking_visitor_unittest::GCed,
    StrongMemberTag,
    DijkstraWriteBarrierPolicy,
    DisabledCheckingPolicy,
    CompressedPointer,
>;

#[cfg(feature = "unittests")]
pub type BasicMember_GCed_04ec = BasicMember<
    crate::test_::unittests::heap::cppgc::concurrent_marking_unittest::GCed,
    StrongMemberTag,
    DijkstraWriteBarrierPolicy,
    DisabledCheckingPolicy,
    CompressedPointer,
>;

#[cfg(feature = "unittests")]
pub type BasicMember_GCed_2600 = BasicMember<
    crate::test_::unittests::heap::cppgc::persistent_family_unittest::GCed,
    StrongMemberTag,
    DijkstraWriteBarrierPolicy,
    DisabledCheckingPolicy,
    CompressedPointer,
>;

#[cfg(feature = "unittests")]
pub type BasicMember_GCed_ddf7 = BasicMember<
    crate::test_::unittests::heap::cppgc::marker_unittest::GCed,
    StrongMemberTag,
    DijkstraWriteBarrierPolicy,
    DisabledCheckingPolicy,
    CompressedPointer,
>;

#[cfg(feature = "unittests")]
pub type BasicMember_GCed_ccab = BasicMember<
    crate::test_::unittests::heap::cppgc::write_barrier_unittest::GCed,
    StrongMemberTag,
    DijkstraWriteBarrierPolicy,
    DisabledCheckingPolicy,
    CompressedPointer,
>;

#[cfg(feature = "unittests")]
pub type BasicMember_GCed_3332 = BasicMember<
    crate::test_::unittests::heap::cppgc::marking_verifier_unittest::GCed,
    StrongMemberTag,
    DijkstraWriteBarrierPolicy,
    DisabledCheckingPolicy,
    CompressedPointer,
>;

#[cfg(feature = "unittests")]
pub type BasicMember_GCed_89ac =
    BasicMember<GCed, StrongMemberTag, DijkstraWriteBarrierPolicy, DisabledCheckingPolicy, RawPointer>;

#[cfg(feature = "unittests")]
pub type BasicMember_GCed_1d24 = BasicMember<
    crate::test_::unittests::heap::cppgc::persistent_family_unittest::GCed,
    UntracedMemberTag,
    NoWriteBarrierPolicy,
    DisabledCheckingPolicy,
    CompressedPointer,
>;

#[cfg(feature = "unittests")]
pub type BasicMember_GCed_5bc5 = BasicMember<
    crate::test_::unittests::heap::cppgc::marking_visitor_unittest::GCed,
    WeakMemberTag,
    DijkstraWriteBarrierPolicy,
    DisabledCheckingPolicy,
    CompressedPointer,
>;

#[cfg(feature = "unittests")]
pub type BasicMember_GCed_f324 = BasicMember<
    crate::test_::unittests::heap::cppgc::marker_unittest::GCed,
    WeakMemberTag,
    DijkstraWriteBarrierPolicy,
    DisabledCheckingPolicy,
    CompressedPointer,
>;

#[cfg(feature = "unittests")]
pub type BasicMember_GCed_adc7 = BasicMember<
    crate::test_::unittests::heap::cppgc::marking_verifier_unittest::GCed,
    WeakMemberTag,
    DijkstraWriteBarrierPolicy,
    DisabledCheckingPolicy,
    CompressedPointer,
>;

#[cfg(feature = "unittests")]
pub type BasicMember_GCed_d180 = BasicMember<
    crate::test_::unittests::heap::cppgc::persistent_family_unittest::GCed,
    WeakMemberTag,
    DijkstraWriteBarrierPolicy,
    DisabledCheckingPolicy,
    CompressedPointer,
>;

#[cfg(feature = "unittests")]
pub type BasicMember_GCed_673e = BasicMember<
    crate::test_::unittests::heap::cppgc::ephemeron_pair_unittest::GCed,
    WeakMemberTag,
    DijkstraWriteBarrierPolicy,
    DisabledCheckingPolicy,
    CompressedPointer,
>;

#[cfg(feature = "unittests")]
pub type BasicMember_GCed_06c3 = BasicMember<
    crate::test_::unittests::heap::cppgc::concurrent_marking_unittest::GCed,
    WeakMemberTag,
    DijkstraWriteBarrierPolicy,
    DisabledCheckingPolicy,
    CompressedPointer,
>;

#[cfg(feature = "unittests")]
pub type BasicMember_GCed_53e2 = BasicMember<
    crate::test_::unittests::heap::cppgc::visitor_unittest::GCed,
    WeakMemberTag,
    DijkstraWriteBarrierPolicy,
    DisabledCheckingPolicy,
    CompressedPointer,
>;

#[cfg(feature = "unittests")]
pub type BasicMember_GCedMixin_b234 =
    BasicMember<GCedMixin, WeakMemberTag, DijkstraWriteBarrierPolicy, DisabledCheckingPolicy, CompressedPointer>;

#[cfg(feature = "unittests")]
pub type BasicMember_GCedWithCallback_146f = BasicMember<
    GCedWithCallback,
    StrongMemberTag,
    DijkstraWriteBarrierPolicy,
    DisabledCheckingPolicy,
    CompressedPointer,
>;

#[cfg(feature = "unittests")]
pub type BasicMember_GCedWithCallback_1b63 = BasicMember<
    crate::test_::unittests::heap::cppgc::concurrent_marking_unittest::GCedWithCallback,
    StrongMemberTag,
    DijkstraWriteBarrierPolicy,
    DisabledCheckingPolicy,
    CompressedPointer,
>;

#[cfg(feature = "unittests")]
pub type BasicMember_9364 = BasicMember<
    GCedWithCallbackAndChild,
    StrongMemberTag,
    DijkstraWriteBarrierPolicy,
    DisabledCheckingPolicy,
    CompressedPointer,
>;

#[cfg(feature = "unittests")]
pub type BasicMember_501a = BasicMember<
    GCedWithComposite,
    StrongMemberTag,
    DijkstraWriteBarrierPolicy,
    DisabledCheckingPolicy,
    CompressedPointer,
>;

#[cfg(feature = "unittests")]
pub type BasicMember_22e9 =
    BasicMember<GCedWithComposite, StrongMemberTag, DijkstraWriteBarrierPolicy, DisabledCheckingPolicy, RawPointer>;

#[cfg(feature = "unittests")]
pub type BasicMember_df47 = BasicMember<
    GCedWithDestructor,
    StrongMemberTag,
    DijkstraWriteBarrierPolicy,
    DisabledCheckingPolicy,
    CompressedPointer,
>;

#[cfg(feature = "unittests")]
pub type BasicMember_2195 = BasicMember<
    GCedWithFinalizer,
    StrongMemberTag,
    DijkstraWriteBarrierPolicy,
    DisabledCheckingPolicy,
    CompressedPointer,
>;

#[cfg(feature = "unittests")]
pub type BasicMember_4353 = BasicMember<
    GCedWithInConstructionCallback,
    StrongMemberTag,
    DijkstraWriteBarrierPolicy,
    DisabledCheckingPolicy,
    CompressedPointer,
>;

#[cfg(feature = "unittests")]
pub type BasicMember_3dfe = BasicMember<
    GCedWithInConstructionCallback,
    WeakMemberTag,
    DijkstraWriteBarrierPolicy,
    DisabledCheckingPolicy,
    CompressedPointer,
>;

#[cfg(feature = "unittests")]
pub type BasicMember_GCedWithMembers_a876 = BasicMember<
    GCedWithMembers,
    StrongMemberTag,
    DijkstraWriteBarrierPolicy,
    DisabledCheckingPolicy,
    CompressedPointer,
>;

#[cfg(feature = "cppgc_benchmarks")]
pub type BasicMember_GCedWithMixin_bac0 =
    BasicMember<GCedWithMixin, StrongMemberTag, DijkstraWriteBarrierPolicy, DisabledCheckingPolicy, CompressedPointer>;

#[cfg(feature = "unittests")]
pub type BasicMember_KeyWithCallback_cbc6 =
    BasicMember<KeyWithCallback, WeakMemberTag, DijkstraWriteBarrierPolicy, DisabledCheckingPolicy, CompressedPointer>;

#[cfg(feature = "unittests")]
pub type BasicMember_LinkedNode_fd3e =
    BasicMember<LinkedNode, StrongMemberTag, DijkstraWriteBarrierPolicy, DisabledCheckingPolicy, CompressedPointer>;

#[cfg(feature = "cppgc_benchmarks")]
pub type BasicMember_Mixin_861e =
    BasicMember<Mixin, StrongMemberTag, DijkstraWriteBarrierPolicy, DisabledCheckingPolicy, CompressedPointer>;

#[cfg(feature = "unittests")]
pub type BasicMember_Mixin_5322 = BasicMember<
    crate::test_::unittests::heap::cppgc::marking_visitor_unittest::Mixin,
    StrongMemberTag,
    DijkstraWriteBarrierPolicy,
    DisabledCheckingPolicy,
    CompressedPointer,
>;

#[cfg(feature = "unittests")]
pub type BasicMember_Mixin_67a9 = BasicMember<
    crate::test_::unittests::heap::cppgc::write_barrier_unittest::Mixin,
    StrongMemberTag,
    DijkstraWriteBarrierPolicy,
    DisabledCheckingPolicy,
    CompressedPointer,
>;

#[cfg(feature = "unittests")]
pub type BasicMember_Mixin_c8b2 = BasicMember<
    crate::test_::unittests::heap::cppgc::ephemeron_pair_unittest::Mixin,
    StrongMemberTag,
    DijkstraWriteBarrierPolicy,
    DisabledCheckingPolicy,
    CompressedPointer,
>;

#[cfg(feature = "unittests")]
pub type BasicMember_Mixin_4b7b = BasicMember<
    crate::test_::unittests::heap::cppgc::concurrent_marking_unittest::Mixin,
    StrongMemberTag,
    DijkstraWriteBarrierPolicy,
    DisabledCheckingPolicy,
    CompressedPointer,
>;

#[cfg(feature = "unittests")]
pub type BasicMember_Mixin_e394 = BasicMember<
    crate::test_::unittests::heap::cppgc::ephemeron_pair_unittest::Mixin,
    WeakMemberTag,
    DijkstraWriteBarrierPolicy,
    DisabledCheckingPolicy,
    CompressedPointer,
>;

#[cfg(feature = "unittests")]
pub type BasicMember_Mixin_4200 = BasicMember<
    crate::test_::unittests::heap::cppgc::marking_visitor_unittest::Mixin,
    WeakMemberTag,
    DijkstraWriteBarrierPolicy,
    DisabledCheckingPolicy,
    CompressedPointer,
>;

#[cfg(feature = "unittests")]
pub type BasicMember_b783 = BasicMember<
    MixinWithInConstructionCallback,
    StrongMemberTag,
    DijkstraWriteBarrierPolicy,
    DisabledCheckingPolicy,
    CompressedPointer,
>;

#[cfg(feature = "unittests")]
pub type BasicMember_b5a8 = BasicMember<
    MixinWithInConstructionCallback,
    WeakMemberTag,
    DijkstraWriteBarrierPolicy,
    DisabledCheckingPolicy,
    CompressedPointer,
>;

#[cfg(feature = "unittests")]
pub type BasicMember_5294 = BasicMember<
    NestedInConstructionWithYoungRef_0,
    StrongMemberTag,
    DijkstraWriteBarrierPolicy,
    DisabledCheckingPolicy,
    CompressedPointer,
>;

#[cfg(feature = "unittests")]
pub type BasicMember_992f = BasicMember<
    NotConcurrentlyTraceable,
    StrongMemberTag,
    DijkstraWriteBarrierPolicy,
    DisabledCheckingPolicy,
    CompressedPointer,
>;

#[cfg(feature = "unittests")]
pub type BasicMember_PointsBack_77e0 =
    BasicMember<PointsBack, StrongMemberTag, DijkstraWriteBarrierPolicy, DisabledCheckingPolicy, CompressedPointer>;

#[cfg(feature = "unittests")]
pub type BasicMember_Large_757b = BasicMember<
    SimpleGCed<131072>,
    StrongMemberTag,
    DijkstraWriteBarrierPolicy,
    DisabledCheckingPolicy,
    CompressedPointer,
>;

#[cfg(feature = "unittests")]
pub type BasicMember_Small_7548 =
    BasicMember<SimpleGCed<64>, StrongMemberTag, DijkstraWriteBarrierPolicy, DisabledCheckingPolicy, CompressedPointer>;

#[cfg(feature = "unittests")]
pub type BasicMember_SimpleGCedBase_9e4f =
    BasicMember<SimpleGCedBase, StrongMemberTag, DijkstraWriteBarrierPolicy, DisabledCheckingPolicy, CompressedPointer>;

#[cfg(feature = "unittests")]
pub type BasicMember_SimpleObject_8bcc =
    BasicMember<SimpleObject, StrongMemberTag, DijkstraWriteBarrierPolicy, DisabledCheckingPolicy, CompressedPointer>;

#[cfg(feature = "unittests")]
pub type BasicMember_SimpleObject_aa68 =
    BasicMember<SimpleObject, WeakMemberTag, DijkstraWriteBarrierPolicy, DisabledCheckingPolicy, CompressedPointer>;

#[cfg(feature = "unittests")]
pub type BasicMember_SubData_7dce =
    BasicMember<SubData, StrongMemberTag, DijkstraWriteBarrierPolicy, DisabledCheckingPolicy, CompressedPointer>;

#[cfg(feature = "unittests")]
pub type BasicMember_SuperClass_223c =
    BasicMember<SuperClass, WeakMemberTag, DijkstraWriteBarrierPolicy, DisabledCheckingPolicy, CompressedPointer>;

#[cfg(feature = "unittests")]
pub type BasicMember_WeakTableBacking_69b1 = BasicMember<
    WeakTableBacking,
    StrongMemberTag,
    DijkstraWriteBarrierPolicy,
    DisabledCheckingPolicy,
    CompressedPointer,
>;

pub type BasicMember_Dummy_831e =
    BasicMember<Dummy, StrongMemberTag, DijkstraWriteBarrierPolicy, DisabledCheckingPolicy, CompressedPointer>;

pub type BasicMember_Dummy_61b9 =
    BasicMember<Dummy, StrongMemberTag, DijkstraWriteBarrierPolicy, DisabledCheckingPolicy, RawPointer>;

#[cfg(feature = "unittests")]
pub type BasicMember_BaseWithoutName_a71d = BasicMember<
    BaseWithoutName,
    StrongMemberTag,
    DijkstraWriteBarrierPolicy,
    DisabledCheckingPolicy,
    CompressedPointer,
>;

#[cfg(feature = "unittests")]
pub type BasicMember_GCed_4522 = BasicMember<
    crate::test_::unittests::heap::cppgc_js::unified_heap_snapshot_unittest::GCed,
    WeakMemberTag,
    DijkstraWriteBarrierPolicy,
    DisabledCheckingPolicy,
    CompressedPointer,
>;

#[cfg(feature = "unittests")]
pub type BasicMember_CompactableGCed_056e = BasicMember<
    crate::test_::unittests::heap::cppgc_js::unified_heap_snapshot_unittest::CompactableGCed,
    StrongMemberTag,
    DijkstraWriteBarrierPolicy,
    DisabledCheckingPolicy,
    RawPointer,
>;

#[cfg(feature = "unittests")]
pub type BasicMember_6146 = BasicMember<
    EphemeronContainerBacking,
    UntracedMemberTag,
    NoWriteBarrierPolicy,
    DisabledCheckingPolicy,
    CompressedPointer,
>;

#[cfg(feature = "unittests")]
pub type BasicMember_EphemeronKey_9bf4 =
    BasicMember<EphemeronKey, WeakMemberTag, DijkstraWriteBarrierPolicy, DisabledCheckingPolicy, CompressedPointer>;

#[cfg(feature = "unittests")]
pub type BasicMember_EphemeronValue_a9bb =
    BasicMember<EphemeronValue, StrongMemberTag, DijkstraWriteBarrierPolicy, DisabledCheckingPolicy, CompressedPointer>;

pub type BasicMember_V8Console_93c9 =
    BasicMember<V8Console, StrongMemberTag, DijkstraWriteBarrierPolicy, DisabledCheckingPolicy, CompressedPointer>;

impl<T: Copy, WeaknessTag: Copy, WriteBarrierPolicy: Copy, CheckingPolicy: Copy>
    BasicMember<T, WeaknessTag, WriteBarrierPolicy, CheckingPolicy, CompressedPointer>
{
    #[cfg(feature = "tests")]
    #[inline(always)]
    pub unsafe fn internal_new_0c6a5() -> Self {
        Self { base: MemberBase::<CompressedPointer>::internal_new_7edf9(), _of: std::marker::PhantomData }
    }
}

impl<T: Copy> BasicMember<T, StrongMemberTag, DijkstraWriteBarrierPolicy, DisabledCheckingPolicy, RawPointer> {
    #[cfg(feature = "unittests")]
    #[inline(always)]
    pub unsafe fn internal_new_484ef() -> Self {
        Self { base: MemberBase::<RawPointer>::internal_new_62f41(), _of: std::marker::PhantomData }
    }

    /// NOLINT
    #[cfg(feature = "unittests")]
    #[inline(always)]
    pub unsafe fn internal_new_mutrtcvoid_b0961(p1: *mut rt::c_void) -> Self {
        Self { base: MemberBase::<RawPointer>::internal_new_62f41(), _of: std::marker::PhantomData }
    }

    #[cfg(feature = "unittests")]
    #[inline(always)]
    pub unsafe fn internal_op_assign_T_4d667(this: *mut Self, other: *mut T) -> *mut Self {
        MemberBase::<RawPointer>::internal_SetRawAtomic_void_ptr_8a1f4(
            this as *mut MemberBase<RawPointer>,
            other as *const rt::c_void,
        );
        Self::internal_AssigningWriteBarrier_T_const_05137(this, other);
        this
    }

    #[inline(always)]
    pub unsafe fn internal_op_assign_mutrtcvoid_72015(this: *mut Self, p1: *mut rt::c_void) -> *mut Self {
        Self::internal_Clear_564b3(this);
        this
    }

    /// CFI cast exemption to allow passing SentinelPointer through T* and support
    /// heterogeneous assignments between different Member and Persistent handles
    /// based on their actual types.
    #[cfg(feature = "unittests")]
    #[inline(always)]
    pub unsafe fn internal_Get_const_669eb(this: *const Self) -> *mut T {
        // Executed by the mutator, hence non atomic load.
        //
        // The const_cast below removes the constness from MemberBase storage. The
        // following static_cast re-adds any constness if specified through the
        // user-visible template parameter T.
        MemberBase::<RawPointer>::internal_GetRaw_const_3e2e2(this as *const MemberBase<RawPointer>) as *mut T
    }

    #[inline(always)]
    pub unsafe fn internal_Clear_564b3(this: *mut Self) {
        MemberBase::<RawPointer>::SetRawStorageAtomic(this as *mut MemberBase<RawPointer>, RawPointer::new());
    }

    #[cfg(feature = "unittests")]
    #[inline(always)]
    pub unsafe fn internal_GetRawAtomic_const_d72f5(this: *const Self) -> *const rt::c_void {
        MemberBase::<RawPointer>::internal_GetRawAtomic_const_921d8(this as *const MemberBase<RawPointer>)
    }

    #[cfg(feature = "unittests")]
    #[inline(always)]
    pub unsafe fn internal_GetAtomic_const_a08d1(this: *const Self) -> *const T {
        Self::internal_GetRawAtomic_const_d72f5(this) as *const T
    }

    #[cfg(feature = "unittests")]
    #[inline(always)]
    pub unsafe fn internal_AssigningWriteBarrier_T_const_05137(this: *const Self, value: *mut T) {
        DijkstraWriteBarrierPolicy::AssigningBarrier_1(
            MemberBase::<RawPointer>::GetRawSlot(this as *const MemberBase<RawPointer>) as *const rt::c_void,
            value as *const rt::c_void,
        );
    }
}

impl<T: Copy, WeaknessTag: Copy, WriteBarrierPolicy: Copy>
    BasicMember<T, WeaknessTag, WriteBarrierPolicy, DisabledCheckingPolicy, CompressedPointer>
{
    #[cfg(feature = "unittests")]
    #[inline(always)]
    pub unsafe fn internal_new_mutrtcvoid_9c509(p1: *mut rt::c_void) -> Self {
        Self { base: MemberBase::<CompressedPointer>::internal_new_7edf9(), _of: std::marker::PhantomData }
    }

    #[inline(always)]
    pub unsafe fn internal_ctor_T_5f805(this: *mut Self, raw: *mut T) {
        *(this as *mut MemberBase<CompressedPointer>) =
            MemberBase::<CompressedPointer>::internal_new_void_ptr_686f1(raw as *const rt::c_void);
        // NOLINT
    }

    /// Copy ctor.
    #[cfg(feature = "unittests")]
    #[inline(always)]
    pub unsafe fn internal_ctor_T_eaf71(this: *mut Self, other: *const Self) {
        Self::ctor_CompressedPointer(this, Self::GetRawStorage(other));
    }

    #[inline(always)]
    pub unsafe fn internal_op_assign_mutrtcvoid_c920b(this: *mut Self, p1: *mut rt::c_void) -> *mut Self {
        Self::internal_Clear_57ac1(this);
        this
    }

    #[inline(always)]
    pub unsafe fn to_bool(this: *const Self) -> bool {
        !MemberBase::<CompressedPointer>::IsCleared(this as *const MemberBase<CompressedPointer>)
    }

    #[inline(always)]
    pub unsafe fn to_GCed_ptr(this: *const Self) -> *mut T { Self::internal_Get_const_8bca7(this) }

    #[inline(always)]
    pub unsafe fn internal_op_arrow_const_48e79(this: *const Self) -> *mut T { Self::internal_Get_const_8bca7(this) }

    #[inline(always)]
    pub unsafe fn internal_Get_const_8bca7(this: *const Self) -> *mut T {
        // Executed by the mutator, hence non atomic load.
        //
        // The const_cast below removes the constness from MemberBase storage. The
        // following static_cast re-adds any constness if specified through the
        // user-visible template parameter T.
        MemberBase::<CompressedPointer>::internal_GetRaw_const_a1a07(this as *const MemberBase<CompressedPointer>)
            as *mut T
    }

    #[inline(always)]
    pub unsafe fn internal_Get_const_d65c9(this: *const Self) -> *const T {
        // Executed by the mutator, hence non atomic load.
        //
        // The const_cast below removes the constness from MemberBase storage. The
        // following static_cast re-adds any constness if specified through the
        // user-visible template parameter T.
        MemberBase::<CompressedPointer>::internal_GetRaw_const_a1a07(this as *const MemberBase<CompressedPointer>)
            as *const T
    }

    #[inline(always)]
    pub unsafe fn internal_Clear_57ac1(this: *mut Self) {
        MemberBase::<CompressedPointer>::SetRawStorageAtomic(
            this as *mut MemberBase<CompressedPointer>,
            CompressedPointer::new(),
        );
    }

    #[cfg(feature = "unittests")]
    #[inline(always)]
    pub unsafe fn ctor_CompressedPointer(this: *mut Self, raw: CompressedPointer) {
        *(this as *mut MemberBase<CompressedPointer>) = MemberBase::<CompressedPointer>::new_CompressedPointer(raw);
    }
}

#[cfg(feature = "unittests")]
impl<WeaknessTag: Copy, WriteBarrierPolicy: Copy>
    BasicMember<GCed, WeaknessTag, WriteBarrierPolicy, DisabledCheckingPolicy, CompressedPointer>
{
    #[inline(always)]
    pub unsafe fn ctor_mutrtcvoid(
        this: *mut Self,
        p1: *mut rt::c_void,
        atomic: MemberBase_CompressedPointer_AtomicInitializerTag,
    ) {
        MemberBase::<CompressedPointer>::ctor(
            this as *mut MemberBase<CompressedPointer>,
            std::ptr::null::<rt::c_void>(),
            atomic,
        );
    }

    #[inline(always)]
    pub unsafe fn ctor_SentinelPointer(
        this: *mut Self,
        s: SentinelPointer,
        atomic: MemberBase_CompressedPointer_AtomicInitializerTag,
    ) {
        MemberBase::<CompressedPointer>::ctor(
            this as *mut MemberBase<CompressedPointer>,
            s.to_void_ptr_const_void(),
            atomic,
        );
    }

    #[inline(always)]
    pub unsafe fn ctor_GCed_ptr_AtomicInitializerTag(
        this: *mut Self,
        raw: *mut GCed,
        atomic: MemberBase_CompressedPointer_AtomicInitializerTag,
    ) {
        MemberBase::<CompressedPointer>::ctor(
            this as *mut MemberBase<CompressedPointer>,
            raw as *const rt::c_void,
            atomic,
        );
    }

    #[inline(always)]
    pub unsafe fn ctor_GCed_ref(
        this: *mut Self,
        raw: *mut GCed,
        atomic: MemberBase_CompressedPointer_AtomicInitializerTag,
    ) {
        Self::ctor_GCed_ptr_AtomicInitializerTag(this, raw, atomic);
    }

    /// Heterogeneous copy constructors. When the source pointer have a different
    /// type, perform a compress-decompress round, because the source pointer may
    /// need to be adjusted.
    #[inline(always)]
    pub unsafe fn ctor_122<OtherWeaknessTag: Copy, OtherBarrierPolicy: Copy>(
        this: *mut Self,
        other: *const BasicMember<
            GCed,
            OtherWeaknessTag,
            OtherBarrierPolicy,
            DisabledCheckingPolicy,
            CompressedPointer,
        >,
    ) {
        Self::ctor_CompressedPointer(this, BasicMember::<GCed, OtherWeaknessTag, OtherBarrierPolicy, DisabledCheckingPolicy, CompressedPointer>::GetRawStorage(other));
    }

    #[inline(always)]
    pub unsafe fn ctor_130<OtherWeaknessTag: Copy, OtherBarrierPolicy: Copy>(
        this: *mut Self,
        other: *const BasicMember<
            DerivedGCed,
            OtherWeaknessTag,
            OtherBarrierPolicy,
            DisabledCheckingPolicy,
            CompressedPointer,
        >,
    ) {
        Self::internal_ctor_T_5f805(this, BasicMember::<DerivedGCed, OtherWeaknessTag, OtherBarrierPolicy, DisabledCheckingPolicy, CompressedPointer>::internal_Get_const_8bca7(other) as *mut GCed);
    }

    /// Move ctor.
    #[inline(always)]
    pub unsafe fn internal_ctor_T_c2f43(this: *mut Self, other: *mut Self) {
        Self::ctor_CompressedPointer(this, Self::GetRawStorage(other));
        Self::internal_Clear_57ac1(other);
    }

    /// Heterogeneous move constructors. When the source pointer have a different
    /// type, perform a compress-decompress round, because the source pointer may
    /// need to be adjusted.
    #[inline(always)]
    pub unsafe fn ctor_147<OtherWeaknessTag: Copy, OtherBarrierPolicy: Copy>(
        this: *mut Self,
        other: *mut BasicMember<GCed, OtherWeaknessTag, OtherBarrierPolicy, DisabledCheckingPolicy, CompressedPointer>,
    ) {
        Self::ctor_CompressedPointer(this, BasicMember::<GCed, OtherWeaknessTag, OtherBarrierPolicy, DisabledCheckingPolicy, CompressedPointer>::GetRawStorage(other));
        BasicMember::<GCed, OtherWeaknessTag, OtherBarrierPolicy, DisabledCheckingPolicy, CompressedPointer>::internal_Clear_57ac1(other);
    }

    /// Construction from Persistent.
    #[inline(always)]
    pub unsafe fn internal_ctor_T_169_88e01<PersistentWeaknessPolicy: Copy>(
        this: *mut Self,
        p: *const BasicPersistent<DerivedGCed, PersistentWeaknessPolicy>,
    ) {
        Self::internal_ctor_T_5f805(
            this,
            BasicPersistent::<DerivedGCed, PersistentWeaknessPolicy>::internal_Get_const_4bcfd(p) as *mut GCed,
        );
    }

    #[inline(always)]
    pub unsafe fn internal_ctor_T_169_3888b<PersistentWeaknessPolicy: Copy>(
        this: *mut Self,
        p: *const BasicPersistent<GCed, PersistentWeaknessPolicy>,
    ) {
        Self::internal_ctor_T_5f805(
            this,
            BasicPersistent::<GCed, PersistentWeaknessPolicy>::internal_Get_const_4bcfd(p),
        );
    }

    #[inline(always)]
    pub unsafe fn internal_Release_5175d(this: *mut Self) -> *const GCed {
        let result = Self::internal_Get_const_d65c9(this);
        Self::internal_Clear_57ac1(this);
        result
    }

    #[inline(always)]
    pub unsafe fn internal_Release_7b357(this: *mut Self) -> *mut GCed {
        let result = Self::internal_Get_const_8bca7(this);
        Self::internal_Clear_57ac1(this);
        result
    }
}

impl<T: Copy, WeaknessTag: Copy>
    BasicMember<T, WeaknessTag, DijkstraWriteBarrierPolicy, DisabledCheckingPolicy, CompressedPointer>
{
    /// Copy assignment.
    #[cfg(feature = "unittests")]
    #[inline(always)]
    pub unsafe fn internal_op_assign_T_585b9(this: *mut Self, other: *const Self) -> *mut Self {
        Self::internal_op_assign_CompressedPointer_5e0e3(this, Self::GetRawStorage(other))
    }

    /// Move assignment.
    #[cfg(feature = "unittests")]
    #[inline(always)]
    pub unsafe fn internal_op_assign_T_99281(this: *mut Self, other: *mut Self) -> *mut Self {
        Self::internal_op_assign_CompressedPointer_5e0e3(this, Self::GetRawStorage(other));
        Self::internal_Clear_57ac1(other);
        this
    }

    #[cfg(feature = "tests")]
    #[inline(always)]
    pub unsafe fn internal_op_assign_T_b2b1d(this: *mut Self, other: *mut T) -> *mut Self {
        MemberBase::<CompressedPointer>::internal_SetRawAtomic_void_ptr_b31e3(
            this as *mut MemberBase<CompressedPointer>,
            other as *const rt::c_void,
        );
        Self::internal_AssigningWriteBarrier_T_const_f0f59(this, other);
        this
    }

    #[cfg(feature = "unittests")]
    #[inline(always)]
    pub unsafe fn internal_Swap_T_250_74b93(this: *mut Self, other: *mut Self) {
        let tmp = Self::GetRawStorage(this);
        Self::internal_op_assign_T_585b9(this, other);
        Self::internal_op_assign_CompressedPointer_5e0e3(other, tmp);
    }

    #[cfg(feature = "unittests")]
    #[inline(always)]
    pub unsafe fn internal_op_assign_CompressedPointer_5e0e3(this: *mut Self, other: CompressedPointer) -> *mut Self {
        MemberBase::<CompressedPointer>::SetRawStorageAtomic(this as *mut MemberBase<CompressedPointer>, other);
        Self::internal_AssigningWriteBarrier_const_69e73(this);
        this
    }

    #[inline(always)]
    pub unsafe fn internal_GetRawAtomic_const_9ad1f(this: *const Self) -> *const rt::c_void {
        MemberBase::<CompressedPointer>::internal_GetRawAtomic_const_ae8e3(this as *const MemberBase<CompressedPointer>)
    }

    #[inline(always)]
    pub unsafe fn internal_GetAtomic_const_35b4d(this: *const Self) -> *const T {
        Self::internal_GetRawAtomic_const_9ad1f(this) as *const T
    }

    #[cfg(feature = "unittests")]
    #[inline(always)]
    pub unsafe fn internal_AssigningWriteBarrier_const_69e73(this: *const Self) {
        DijkstraWriteBarrierPolicy::AssigningBarrier_0_CompressedPointer(
            MemberBase::<CompressedPointer>::GetRawSlot(this as *const MemberBase<CompressedPointer>)
                as *const rt::c_void,
            MemberBase::<CompressedPointer>::GetRawStorage(this as *const MemberBase<CompressedPointer>),
        );
    }
}

#[cfg(feature = "unittests")]
impl<WeaknessTag: Copy>
    BasicMember<GCed, WeaknessTag, DijkstraWriteBarrierPolicy, DisabledCheckingPolicy, CompressedPointer>
{
    /// Heterogeneous copy assignment. When the source pointer have a different
    /// type, perform a compress-decompress round, because the source pointer may
    /// need to be adjusted.
    #[inline(always)]
    pub unsafe fn internal_op_assign_T_184_a3fd9<OtherWeaknessTag: Copy, OtherBarrierPolicy: Copy>(
        this: *mut Self,
        other: *const BasicMember<
            DerivedGCed,
            OtherWeaknessTag,
            OtherBarrierPolicy,
            DisabledCheckingPolicy,
            CompressedPointer,
        >,
    ) -> *mut Self {
        Self::internal_op_assign_T_b2b1d(this, BasicMember::<DerivedGCed, OtherWeaknessTag, OtherBarrierPolicy, DisabledCheckingPolicy, CompressedPointer>::internal_Get_const_8bca7(other) as *mut GCed)
    }

    #[inline(always)]
    pub unsafe fn internal_op_assign_T_184_ec667<OtherWeaknessTag: Copy, OtherBarrierPolicy: Copy>(
        this: *mut Self,
        other: *const BasicMember<
            GCed,
            OtherWeaknessTag,
            OtherBarrierPolicy,
            DisabledCheckingPolicy,
            CompressedPointer,
        >,
    ) -> *mut Self {
        Self::internal_op_assign_CompressedPointer_5e0e3(this, BasicMember::<GCed, OtherWeaknessTag, OtherBarrierPolicy, DisabledCheckingPolicy, CompressedPointer>::GetRawStorage(other))
    }

    /// Heterogeneous move assignment. When the source pointer have a different
    /// type, perform a compress-decompress round, because the source pointer may
    /// need to be adjusted.
    #[inline(always)]
    pub unsafe fn internal_op_assign_T_207_b00e7<OtherWeaknessTag: Copy, OtherBarrierPolicy: Copy>(
        this: *mut Self,
        other: *mut BasicMember<GCed, OtherWeaknessTag, OtherBarrierPolicy, DisabledCheckingPolicy, CompressedPointer>,
    ) -> *mut Self {
        Self::internal_op_assign_CompressedPointer_5e0e3(this, BasicMember::<GCed, OtherWeaknessTag, OtherBarrierPolicy, DisabledCheckingPolicy, CompressedPointer>::GetRawStorage(other));
        BasicMember::<GCed, OtherWeaknessTag, OtherBarrierPolicy, DisabledCheckingPolicy, CompressedPointer>::internal_Clear_57ac1(other);
        this
    }

    /// Assignment from Persistent.
    #[inline(always)]
    pub unsafe fn internal_op_assign_T_225_caf3f<PersistentWeaknessPolicy: Copy>(
        this: *mut Self,
        other: *const BasicPersistent<DerivedGCed, PersistentWeaknessPolicy>,
    ) -> *mut Self {
        Self::internal_op_assign_T_b2b1d(
            this,
            BasicPersistent::<DerivedGCed, PersistentWeaknessPolicy>::internal_Get_const_4bcfd(other) as *mut GCed,
        )
    }

    #[inline(always)]
    pub unsafe fn internal_op_assign_T_225_6ab21<PersistentWeaknessPolicy: Copy>(
        this: *mut Self,
        other: *const BasicPersistent<GCed, PersistentWeaknessPolicy>,
    ) -> *mut Self {
        Self::internal_op_assign_T_b2b1d(
            this,
            BasicPersistent::<GCed, PersistentWeaknessPolicy>::internal_Get_const_4bcfd(other),
        )
    }

    #[inline(always)]
    pub unsafe fn Swap_BasicMember_GCed_50b4_ref(this: *mut Self, other: *mut BasicMember_const_GCed_a77d) {
        let tmp = Self::GetRawStorage(this);
        Self::internal_op_assign_T_184_ec667::<UntracedMemberTag, NoWriteBarrierPolicy>(this, other);
        BasicMember_const_GCed_a77d::internal_op_assign_CompressedPointer_85ba8(other, tmp);
    }

    #[inline(always)]
    pub unsafe fn internal_Swap_T_250_4f249<OtherWeaknessTag: Copy>(
        this: *mut Self,
        other: *mut BasicMember<
            GCed,
            OtherWeaknessTag,
            DijkstraWriteBarrierPolicy,
            DisabledCheckingPolicy,
            CompressedPointer,
        >,
    ) {
        let tmp = Self::GetRawStorage(this);
        Self::internal_op_assign_T_184_ec667::<OtherWeaknessTag, DijkstraWriteBarrierPolicy>(this, other);
        BasicMember::<GCed, OtherWeaknessTag, DijkstraWriteBarrierPolicy, DisabledCheckingPolicy, CompressedPointer>::internal_op_assign_CompressedPointer_5e0e3(other, tmp);
    }
}

#[cfg(feature = "unittests")]
impl BasicMember_const_GCed_a77d {
    #[inline(always)]
    pub unsafe fn internal_op_assign_T_184_e0c11<OtherWeaknessTag: Copy, OtherBarrierPolicy: Copy>(
        this: *mut Self,
        other: *const BasicMember<
            DerivedGCed,
            OtherWeaknessTag,
            OtherBarrierPolicy,
            DisabledCheckingPolicy,
            CompressedPointer,
        >,
    ) -> *mut Self {
        BasicMember_const_GCed_a77d::internal_op_assign_GCed_ptr_f8ce3(this, BasicMember::<DerivedGCed, OtherWeaknessTag, OtherBarrierPolicy, DisabledCheckingPolicy, CompressedPointer>::internal_Get_const_8bca7(other) as *mut GCed)
    }

    #[inline(always)]
    pub unsafe fn internal_op_assign_T_184_fd155<OtherWeaknessTag: Copy>(
        this: *mut Self,
        other: *const BasicMember<
            GCed,
            OtherWeaknessTag,
            DijkstraWriteBarrierPolicy,
            DisabledCheckingPolicy,
            CompressedPointer,
        >,
    ) -> *mut Self {
        BasicMember_const_GCed_a77d::internal_op_assign_CompressedPointer_85ba8(this, BasicMember::<GCed, OtherWeaknessTag, DijkstraWriteBarrierPolicy, DisabledCheckingPolicy, CompressedPointer>::GetRawStorage(other))
    }

    #[inline(always)]
    pub unsafe fn internal_op_assign_T_207_79153<OtherWeaknessTag: Copy>(
        this: *mut Self,
        other: *mut BasicMember<
            GCed,
            OtherWeaknessTag,
            DijkstraWriteBarrierPolicy,
            DisabledCheckingPolicy,
            CompressedPointer,
        >,
    ) -> *mut Self {
        BasicMember_const_GCed_a77d::internal_op_assign_CompressedPointer_85ba8(this, BasicMember::<GCed, OtherWeaknessTag, DijkstraWriteBarrierPolicy, DisabledCheckingPolicy, CompressedPointer>::GetRawStorage(other));
        BasicMember::<GCed, OtherWeaknessTag, DijkstraWriteBarrierPolicy, DisabledCheckingPolicy, CompressedPointer>::internal_Clear_57ac1(other);
        this
    }

    #[inline(always)]
    pub unsafe fn internal_op_assign_T_225_2b535<PersistentWeaknessPolicy: Copy>(
        this: *mut Self,
        other: *const BasicPersistent<DerivedGCed, PersistentWeaknessPolicy>,
    ) -> *mut Self {
        BasicMember_const_GCed_a77d::internal_op_assign_GCed_ptr_f8ce3(
            this,
            BasicPersistent::<DerivedGCed, PersistentWeaknessPolicy>::internal_Get_const_4bcfd(other) as *mut GCed,
        )
    }

    #[inline(always)]
    pub unsafe fn internal_op_assign_T_225_10469<PersistentWeaknessPolicy: Copy>(
        this: *mut Self,
        other: *const BasicPersistent<GCed, PersistentWeaknessPolicy>,
    ) -> *mut Self {
        BasicMember_const_GCed_a77d::internal_op_assign_GCed_ptr_f8ce3(
            this,
            BasicPersistent::<GCed, PersistentWeaknessPolicy>::internal_Get_const_4bcfd(other),
        )
    }

    #[inline(always)]
    pub unsafe fn internal_Swap_T_250_34aad<OtherWeaknessTag: Copy>(
        this: *mut Self,
        other: *mut BasicMember<
            GCed,
            OtherWeaknessTag,
            DijkstraWriteBarrierPolicy,
            DisabledCheckingPolicy,
            CompressedPointer,
        >,
    ) {
        let tmp = Self::GetRawStorage(this);
        Self::internal_op_assign_T_184_fd155::<OtherWeaknessTag>(this, other);
        BasicMember::<GCed, OtherWeaknessTag, DijkstraWriteBarrierPolicy, DisabledCheckingPolicy, CompressedPointer>::internal_op_assign_CompressedPointer_5e0e3(other, tmp);
    }
}

impl<T: Copy, WriteBarrierPolicy: Copy>
    BasicMember<T, StrongMemberTag, WriteBarrierPolicy, DisabledCheckingPolicy, CompressedPointer>
{
    #[cfg(feature = "unittests")]
    #[inline(always)]
    pub unsafe fn op_assign_SentinelPointer(this: *mut Self, s: SentinelPointer) -> *mut Self {
        MemberBase::<CompressedPointer>::internal_SetRawAtomic_void_ptr_b31e3(
            this as *mut MemberBase<CompressedPointer>,
            s.to_void_ptr_const_void(),
        );
        this
    }
}

impl<T: Copy, StorageType: Copy>
    BasicMember<T, StrongMemberTag, DijkstraWriteBarrierPolicy, DisabledCheckingPolicy, StorageType>
{
    #[inline(always)]
    pub unsafe fn GetSlotForTesting(this: *const Self) -> *mut *const T {
        MemberBase::<StorageType>::GetRawSlot(this as *const MemberBase<StorageType>) as *mut *const T
    }
}

impl<T: Copy, WeaknessTag: Copy, WriteBarrierPolicy: Copy, StorageType: Copy>
    BasicMember<T, WeaknessTag, WriteBarrierPolicy, DisabledCheckingPolicy, StorageType>
{
    #[inline(always)]
    pub unsafe fn GetRawStorage(this: *const Self) -> StorageType {
        MemberBase::<StorageType>::GetRawStorage(this as *const MemberBase<StorageType>)
    }
}

impl<T: Copy, WeaknessTag: Copy, CheckingPolicy: Copy>
    BasicMember<T, WeaknessTag, DijkstraWriteBarrierPolicy, CheckingPolicy, CompressedPointer>
{
    #[cfg(feature = "tests")]
    #[inline(always)]
    pub unsafe fn internal_AssigningWriteBarrier_T_const_f0f59(this: *const Self, value: *mut T) {
        DijkstraWriteBarrierPolicy::AssigningBarrier_0(
            MemberBase::<CompressedPointer>::GetRawSlot(this as *const MemberBase<CompressedPointer>)
                as *const rt::c_void,
            value as *const rt::c_void,
        );
    }
}

impl<T: Copy> BasicMember<T, WeakMemberTag, DijkstraWriteBarrierPolicy, DisabledCheckingPolicy, CompressedPointer> {
    #[cfg(feature = "unittests")]
    #[inline(always)]
    pub unsafe fn ClearFromGC(this: *const Self) {
        MemberBase::<CompressedPointer>::ClearFromGC(this as *const MemberBase<CompressedPointer>);
    }

    #[inline(always)]
    pub unsafe fn internal_GetFromGC_const_8f821(this: *const Self) -> *mut T { Self::internal_Get_const_8bca7(this) }
}

/// Member equality operators.
#[cfg(feature = "unittests")]
#[inline(always)]
pub unsafe fn op_eq<WeaknessTag1: Copy, WriteBarrierPolicy1: Copy, WeaknessTag2: Copy, WriteBarrierPolicy2: Copy>(
    member1: *const BasicMember<GCed, WeaknessTag1, WriteBarrierPolicy1, DisabledCheckingPolicy, CompressedPointer>,
    member2: *const BasicMember<GCed, WeaknessTag2, WriteBarrierPolicy2, DisabledCheckingPolicy, CompressedPointer>,
) -> bool {
    // Check compressed pointers if types are the same.
    op_eq_CompressedPointer(BasicMember::<GCed, WeaknessTag1, WriteBarrierPolicy1, DisabledCheckingPolicy, CompressedPointer>::GetRawStorage(member1), BasicMember::<GCed, WeaknessTag2, WriteBarrierPolicy2, DisabledCheckingPolicy, CompressedPointer>::GetRawStorage(member2))
}

#[cfg(feature = "unittests")]
#[inline(always)]
pub unsafe fn op_ne<WeaknessTag1: Copy, WriteBarrierPolicy1: Copy, WeaknessTag2: Copy, WriteBarrierPolicy2: Copy>(
    member1: *const BasicMember<GCed, WeaknessTag1, WriteBarrierPolicy1, DisabledCheckingPolicy, CompressedPointer>,
    member2: *const BasicMember<GCed, WeaknessTag2, WriteBarrierPolicy2, DisabledCheckingPolicy, CompressedPointer>,
) -> bool {
    !op_eq::<WeaknessTag1, WriteBarrierPolicy1, WeaknessTag2, WriteBarrierPolicy2>(member1, member2)
}

/// Equality with raw pointers.
#[inline(always)]
pub unsafe fn op_eq_380<T: Copy, WeaknessTag: Copy, WriteBarrierPolicy: Copy>(
    member: *const BasicMember<T, WeaknessTag, WriteBarrierPolicy, DisabledCheckingPolicy, CompressedPointer>,
    raw: *mut T,
) -> bool {
    // Never allow comparison with erased pointers.
    // Check compressed pointers if types are the same.
    op_eq_CompressedPointer(
        BasicMember::<T, WeaknessTag, WriteBarrierPolicy, DisabledCheckingPolicy, CompressedPointer>::GetRawStorage(
            member,
        ),
        CompressedPointer::new_void_ptr(raw as *const rt::c_void),
    )
}

#[inline(always)]
pub unsafe fn op_ne_401<T: Copy, WeaknessTag: Copy, WriteBarrierPolicy: Copy>(
    member: *const BasicMember<T, WeaknessTag, WriteBarrierPolicy, DisabledCheckingPolicy, CompressedPointer>,
    raw: *mut T,
) -> bool {
    !op_eq_380::<T, WeaknessTag, WriteBarrierPolicy>(member, raw)
}

pub const kSizeOfUncompressedMember: usize = size_of::<BasicMember_Dummy_61b9>();

pub const kSizeofCompressedMember: usize = size_of::<BasicMember_Dummy_831e>();
