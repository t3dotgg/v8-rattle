// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From include/cppgc/member.h

use crate::experimental::redline::base::json_parser::ConstructCopy;
use crate::experimental::redline::fast::scope;
use crate::include::cppgc::cross_thread_persistent::{ToBool, ToGCedPtr};
use crate::include::cppgc::internal::member_storage;
use crate::include::cppgc::internal::member_storage::{CompressedPointer, LoadAtomic, New, New_2, RawPointer, StoreAtomic};
use crate::include::cppgc::internal::pointer_policies::{
    AssigningBarrier, AssigningBarrier_2, DijkstraWriteBarrierPolicy, DisabledCheckingPolicy, NoWriteBarrierPolicy,
};
use crate::include::cppgc::persistent::BasicPersistent;
use crate::include::cppgc::sentinel_pointer::SentinelPointer;
use crate::lib::atomic::{MEMORY_ORDER_RELAXED, __atomic_base, __cxx_atomic_base_impl};
use crate::opaque::{Dummy, StrongMemberTag, UntracedMemberTag, WeakMemberTag};
use crate::samples::cppgc::hello_world::Rope;
use crate::src::inspector::v8_console::V8Console;
#[cfg(feature = "cppgc_benchmarks")]
use crate::test_::benchmarks::cpp::cppgc::binary_trees_perf::TreeNode;
#[cfg(feature = "cppgc_benchmarks")]
use crate::test_::benchmarks::cpp::cppgc::trace_perf::{GCedWithMixin, Mixin};
#[cfg(feature = "unittests")]
use crate::test_::unittests::copies::include::cppgc::member;
#[cfg(feature = "unittests")]
use crate::test_::unittests::copies::include::cppgc::member::MemberBaseAtomicInitializerTag;
#[cfg(feature = "unittests")]
use crate::test_::unittests::heap::cppgc::{
    concurrent_marking_unittest, ephemeron_pair_unittest, marker_unittest, marking_verifier_unittest,
    marking_visitor_unittest, persistent_family_unittest, visitor_unittest, write_barrier_unittest,
};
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
    NestedInConstructionWithYoungRef, SimpleGCedBase, SimpleGCedVtable,
};
#[cfg(feature = "unittests")]
use crate::test_::unittests::heap::cppgc::prefinalizer_unittest::LinkedNode;
#[cfg(feature = "unittests")]
use crate::test_::unittests::heap::cppgc::visitor_unittest::{GCedMixin, GCedWithComposite};
#[cfg(feature = "unittests")]
use crate::test_::unittests::heap::cppgc::workloads_unittest::{PointsBack, SubData, SuperClass};
#[cfg(feature = "unittests")]
use crate::test_::unittests::heap::cppgc_js::unified_heap_snapshot_unittest;
#[cfg(feature = "unittests")]
use crate::test_::unittests::heap::cppgc_js::unified_heap_snapshot_unittest::{
    BaseWithoutName, EphemeronContainerBacking, EphemeronKey, EphemeronValue,
};

/// MemberBase always refers to the object as const object and defers to
/// BasicMember on casting to the right type as needed.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct MemberBase<StorageType> {
    pub raw: StorageType,
}

impl<StorageType: Copy> MemberBase<StorageType> {
    #[inline(always)]
    pub unsafe fn new() -> Self
    where
        StorageType: New,
    {
        Self { raw: <StorageType as New>::new() }
    }

    #[inline(always)]
    pub unsafe fn with_value(value: *const rt::c_void) -> Self
    where
        StorageType: New_2,
    {
        Self { raw: <StorageType as New_2>::new(value) }
    }

    #[inline(always)]
    pub unsafe fn get_raw_slot(this: *const Self) -> *mut *const rt::c_void { this as *mut *const rt::c_void }

    #[inline(always)]
    pub unsafe fn get_raw_atomic(this: *const Self) -> *const rt::c_void
    where
        StorageType: LoadAtomic,
    {
        <StorageType as LoadAtomic>::load_atomic(&raw const (*(this as *mut Self)).raw)
    }

    #[inline(always)]
    pub unsafe fn set_raw_atomic(this: *mut Self, value: *const rt::c_void)
    where
        StorageType: StoreAtomic,
    {
        <StorageType as StoreAtomic>::store_atomic(&raw mut (*this).raw, value);
    }

    #[inline(always)]
    pub unsafe fn get_raw_storage(this: *const Self) -> StorageType { (*(this as *mut Self)).raw }

    #[inline(always)]
    pub unsafe fn set_raw_storage_atomic(this: *mut Self, other: StorageType) {
        __atomic_base::<StorageType, __cxx_atomic_base_impl<StorageType>>::store(
            &raw mut (*this).raw as *mut __atomic_base<StorageType, __cxx_atomic_base_impl<StorageType>>,
            other,
            MEMORY_ORDER_RELAXED,
        );
    }
}

impl MemberBase<CompressedPointer> {
    #[inline(always)]
    pub unsafe fn get_raw(this: *const Self) -> *const rt::c_void { (*(this as *mut Self)).raw.load() }

    #[inline(always)]
    pub unsafe fn is_cleared(this: *const Self) -> bool { (*(this as *mut Self)).raw.is_cleared() }
}

pub trait GetRaw: Sized {
    unsafe fn get_raw(this: *const Self) -> *const rt::c_void;
}

impl GetRaw for MemberBase<CompressedPointer> {
    #[inline(always)]
    unsafe fn get_raw(this: *const Self) -> *const rt::c_void { MemberBase::<CompressedPointer>::get_raw(this) }
}

#[cfg(feature = "unittests")]
impl GetRaw for MemberBase<RawPointer> {
    #[inline(always)]
    unsafe fn get_raw(this: *const Self) -> *const rt::c_void { MemberBase::<RawPointer>::get_raw(this) }
}

/// The basic class from which all Member classes are 'generated'.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct BasicMember<
    T,
    WeaknessTag,
    WriteBarrierPolicy,
    CheckingPolicy = DisabledCheckingPolicy,
    StorageType = CompressedPointer,
> {
    pub base: MemberBase<StorageType>,
    pub _of: std::marker::PhantomData<(T, WeaknessTag, WriteBarrierPolicy, CheckingPolicy)>,
}

#[cfg(feature = "cppgc_benchmarks")]
pub type BasicMemberTreeNode = BasicMember<TreeNode, StrongMemberTag, DijkstraWriteBarrierPolicy>;

pub type BasicMemberRope = BasicMember<Rope, StrongMemberTag, DijkstraWriteBarrierPolicy>;

#[cfg(feature = "unittests")]
pub type BasicMemberGCedConstStrongMemberTag = BasicMember<GCed, StrongMemberTag, DijkstraWriteBarrierPolicy>;

#[cfg(feature = "unittests")]
pub type BasicMemberGCedConstUntracedMemberTag = BasicMember<GCed, UntracedMemberTag, NoWriteBarrierPolicy>;

#[cfg(feature = "unittests")]
pub type BasicMemberGCedConstWeakMemberTag = BasicMember<GCed, WeakMemberTag, DijkstraWriteBarrierPolicy>;

#[cfg(feature = "unittests")]
pub type BasicMemberGCedWithMembersConst = BasicMember<GCedWithMembers, WeakMemberTag, DijkstraWriteBarrierPolicy>;

#[cfg(feature = "unittests")]
pub type BasicMemberMovableSampledGCed =
    BasicMember<MovableSampledGCed, StrongMemberTag, DijkstraWriteBarrierPolicy, DisabledCheckingPolicy, RawPointer>;

#[cfg(feature = "unittests")]
pub type BasicMemberCompactableGCed =
    BasicMember<CompactableGCed, StrongMemberTag, DijkstraWriteBarrierPolicy, DisabledCheckingPolicy, RawPointer>;

#[cfg(feature = "unittests")]
pub type BasicMemberConcurrentlyTraceable =
    BasicMember<ConcurrentlyTraceable, StrongMemberTag, DijkstraWriteBarrierPolicy>;

#[cfg(feature = "unittests")]
pub type BasicMemberDerivedGCedStrongMemberTag = BasicMember<DerivedGCed, StrongMemberTag, DijkstraWriteBarrierPolicy>;

#[cfg(feature = "unittests")]
pub type BasicMemberDerivedGCedUntracedMemberTag = BasicMember<DerivedGCed, UntracedMemberTag, NoWriteBarrierPolicy>;

#[cfg(feature = "unittests")]
pub type BasicMemberDerivedGCedWeakMemberTag = BasicMember<DerivedGCed, WeakMemberTag, DijkstraWriteBarrierPolicy>;

#[cfg(feature = "unittests")]
pub type BasicMemberDerivedMixin = BasicMember<DerivedMixin, StrongMemberTag, DijkstraWriteBarrierPolicy>;

#[cfg(feature = "unittests")]
pub type BasicMemberGCedStrongMemberTagCustomWriteBarrierPolicy =
    BasicMember<GCed, StrongMemberTag, CustomWriteBarrierPolicy>;

#[cfg(feature = "unittests")]
pub type BasicMemberGCedStrongMemberTagDijkstraWriteBarrierPolicy =
    BasicMember<GCed, StrongMemberTag, DijkstraWriteBarrierPolicy, CustomCheckingPolicy>;

#[cfg(feature = "unittests")]
pub type BasicMemberGCedStrongMemberTagDijkstraWriteBarrierPolicy_2 =
    BasicMember<ephemeron_pair_unittest::GCed, StrongMemberTag, DijkstraWriteBarrierPolicy>;

#[cfg(feature = "unittests")]
pub type BasicMemberGCedStrongMemberTagDijkstraWriteBarrierPolicy_3 =
    BasicMember<marking_visitor_unittest::GCed, StrongMemberTag, DijkstraWriteBarrierPolicy>;

#[cfg(feature = "unittests")]
pub type BasicMemberGCedStrongMemberTagDijkstraWriteBarrierPolicy_4 =
    BasicMember<concurrent_marking_unittest::GCed, StrongMemberTag, DijkstraWriteBarrierPolicy>;

#[cfg(feature = "unittests")]
pub type BasicMemberGCedStrongMemberTagDijkstraWriteBarrierPolicy_5 =
    BasicMember<persistent_family_unittest::GCed, StrongMemberTag, DijkstraWriteBarrierPolicy>;

#[cfg(feature = "unittests")]
pub type BasicMemberGCedStrongMemberTagDijkstraWriteBarrierPolicy_6 =
    BasicMember<marker_unittest::GCed, StrongMemberTag, DijkstraWriteBarrierPolicy>;

#[cfg(feature = "unittests")]
pub type BasicMemberGCedStrongMemberTagDijkstraWriteBarrierPolicy_7 =
    BasicMember<write_barrier_unittest::GCed, StrongMemberTag, DijkstraWriteBarrierPolicy>;

#[cfg(feature = "unittests")]
pub type BasicMemberGCedStrongMemberTagDijkstraWriteBarrierPolicy_8 =
    BasicMember<marking_verifier_unittest::GCed, StrongMemberTag, DijkstraWriteBarrierPolicy>;

#[cfg(feature = "unittests")]
pub type BasicMemberGCedStrongMemberTagDijkstraWriteBarrierPolicy_9 =
    BasicMember<GCed, StrongMemberTag, DijkstraWriteBarrierPolicy, DisabledCheckingPolicy, RawPointer>;

#[cfg(feature = "unittests")]
pub type BasicMemberGCedUntracedMemberTag =
    BasicMember<persistent_family_unittest::GCed, UntracedMemberTag, NoWriteBarrierPolicy>;

#[cfg(feature = "unittests")]
pub type BasicMemberGCedWeakMemberTag =
    BasicMember<marking_visitor_unittest::GCed, WeakMemberTag, DijkstraWriteBarrierPolicy>;

#[cfg(feature = "unittests")]
pub type BasicMemberGCedWeakMemberTag_2 = BasicMember<marker_unittest::GCed, WeakMemberTag, DijkstraWriteBarrierPolicy>;

#[cfg(feature = "unittests")]
pub type BasicMemberGCedWeakMemberTag_3 =
    BasicMember<marking_verifier_unittest::GCed, WeakMemberTag, DijkstraWriteBarrierPolicy>;

#[cfg(feature = "unittests")]
pub type BasicMemberGCedWeakMemberTag_4 =
    BasicMember<persistent_family_unittest::GCed, WeakMemberTag, DijkstraWriteBarrierPolicy>;

#[cfg(feature = "unittests")]
pub type BasicMemberGCedWeakMemberTag_5 =
    BasicMember<ephemeron_pair_unittest::GCed, WeakMemberTag, DijkstraWriteBarrierPolicy>;

#[cfg(feature = "unittests")]
pub type BasicMemberGCedWeakMemberTag_6 =
    BasicMember<concurrent_marking_unittest::GCed, WeakMemberTag, DijkstraWriteBarrierPolicy>;

#[cfg(feature = "unittests")]
pub type BasicMemberGCedWeakMemberTag_7 =
    BasicMember<visitor_unittest::GCed, WeakMemberTag, DijkstraWriteBarrierPolicy>;

#[cfg(feature = "unittests")]
pub type BasicMemberGCedMixin = BasicMember<GCedMixin, WeakMemberTag, DijkstraWriteBarrierPolicy>;

#[cfg(feature = "unittests")]
pub type BasicMemberGCedWithCallback = BasicMember<GCedWithCallback, StrongMemberTag, DijkstraWriteBarrierPolicy>;

#[cfg(feature = "unittests")]
pub type BasicMemberGCedWithCallback_2 =
    BasicMember<concurrent_marking_unittest::GCedWithCallback, StrongMemberTag, DijkstraWriteBarrierPolicy>;

#[cfg(feature = "unittests")]
pub type BasicMemberGCedWithCallbackAndChild =
    BasicMember<GCedWithCallbackAndChild, StrongMemberTag, DijkstraWriteBarrierPolicy>;

#[cfg(feature = "unittests")]
pub type BasicMemberGCedWithCompositeCompressedPointer =
    BasicMember<GCedWithComposite, StrongMemberTag, DijkstraWriteBarrierPolicy>;

#[cfg(feature = "unittests")]
pub type BasicMemberGCedWithCompositeRawPointer =
    BasicMember<GCedWithComposite, StrongMemberTag, DijkstraWriteBarrierPolicy, DisabledCheckingPolicy, RawPointer>;

#[cfg(feature = "unittests")]
pub type BasicMemberGCedWithDestructor = BasicMember<GCedWithDestructor, StrongMemberTag, DijkstraWriteBarrierPolicy>;

#[cfg(feature = "unittests")]
pub type BasicMemberGCedWithFinalizer = BasicMember<GCedWithFinalizer, StrongMemberTag, DijkstraWriteBarrierPolicy>;

#[cfg(feature = "unittests")]
pub type BasicMemberGCedWithInConstructionCallbackStrongMemberTag =
    BasicMember<GCedWithInConstructionCallback, StrongMemberTag, DijkstraWriteBarrierPolicy>;

#[cfg(feature = "unittests")]
pub type BasicMemberGCedWithInConstructionCallbackWeakMemberTag =
    BasicMember<GCedWithInConstructionCallback, WeakMemberTag, DijkstraWriteBarrierPolicy>;

#[cfg(feature = "unittests")]
pub type BasicMemberGCedWithMembers = BasicMember<GCedWithMembers, StrongMemberTag, DijkstraWriteBarrierPolicy>;

#[cfg(feature = "cppgc_benchmarks")]
pub type BasicMemberGCedWithMixin = BasicMember<GCedWithMixin, StrongMemberTag, DijkstraWriteBarrierPolicy>;

#[cfg(feature = "unittests")]
pub type BasicMemberKeyWithCallback = BasicMember<KeyWithCallback, WeakMemberTag, DijkstraWriteBarrierPolicy>;

#[cfg(feature = "unittests")]
pub type BasicMemberLinkedNode = BasicMember<LinkedNode, StrongMemberTag, DijkstraWriteBarrierPolicy>;

#[cfg(feature = "cppgc_benchmarks")]
pub type BasicMemberMixinStrongMemberTag = BasicMember<Mixin, StrongMemberTag, DijkstraWriteBarrierPolicy>;

#[cfg(feature = "unittests")]
pub type BasicMemberMixinStrongMemberTag_2 =
    BasicMember<marking_visitor_unittest::Mixin, StrongMemberTag, DijkstraWriteBarrierPolicy>;

#[cfg(feature = "unittests")]
pub type BasicMemberMixinStrongMemberTag_3 =
    BasicMember<write_barrier_unittest::Mixin, StrongMemberTag, DijkstraWriteBarrierPolicy>;

#[cfg(feature = "unittests")]
pub type BasicMemberMixinStrongMemberTag_4 =
    BasicMember<ephemeron_pair_unittest::Mixin, StrongMemberTag, DijkstraWriteBarrierPolicy>;

#[cfg(feature = "unittests")]
pub type BasicMemberMixinStrongMemberTag_5 =
    BasicMember<concurrent_marking_unittest::Mixin, StrongMemberTag, DijkstraWriteBarrierPolicy>;

#[cfg(feature = "unittests")]
pub type BasicMemberMixinWeakMemberTag =
    BasicMember<ephemeron_pair_unittest::Mixin, WeakMemberTag, DijkstraWriteBarrierPolicy>;

#[cfg(feature = "unittests")]
pub type BasicMemberMixinWeakMemberTag_2 =
    BasicMember<marking_visitor_unittest::Mixin, WeakMemberTag, DijkstraWriteBarrierPolicy>;

#[cfg(feature = "unittests")]
pub type BasicMemberMixinWithInConstructionCallbackStrongMemberTag =
    BasicMember<MixinWithInConstructionCallback, StrongMemberTag, DijkstraWriteBarrierPolicy>;

#[cfg(feature = "unittests")]
pub type BasicMemberMixinWithInConstructionCallbackWeakMemberTag =
    BasicMember<MixinWithInConstructionCallback, WeakMemberTag, DijkstraWriteBarrierPolicy>;

#[cfg(feature = "unittests")]
pub type BasicMemberNestedInConstructionWithYoungRef =
    BasicMember<NestedInConstructionWithYoungRef, StrongMemberTag, DijkstraWriteBarrierPolicy>;

#[cfg(feature = "unittests")]
pub type BasicMemberNotConcurrentlyTraceable =
    BasicMember<NotConcurrentlyTraceable, StrongMemberTag, DijkstraWriteBarrierPolicy>;

#[cfg(feature = "unittests")]
pub type BasicMemberPointsBack = BasicMember<PointsBack, StrongMemberTag, DijkstraWriteBarrierPolicy>;

#[cfg(feature = "unittests")]
pub type BasicMemberLarge = BasicMember<SimpleGCedVtable<131072>, StrongMemberTag, DijkstraWriteBarrierPolicy>;

#[cfg(feature = "unittests")]
pub type BasicMemberSmall = BasicMember<SimpleGCedVtable<64>, StrongMemberTag, DijkstraWriteBarrierPolicy>;

#[cfg(feature = "unittests")]
pub type BasicMemberSimpleGCedBase = BasicMember<SimpleGCedBase, StrongMemberTag, DijkstraWriteBarrierPolicy>;

#[cfg(feature = "unittests")]
pub type BasicMemberSimpleObjectStrongMemberTag =
    BasicMember<SimpleObject, StrongMemberTag, DijkstraWriteBarrierPolicy>;

#[cfg(feature = "unittests")]
pub type BasicMemberSimpleObjectWeakMemberTag = BasicMember<SimpleObject, WeakMemberTag, DijkstraWriteBarrierPolicy>;

#[cfg(feature = "unittests")]
pub type BasicMemberSubData = BasicMember<SubData, StrongMemberTag, DijkstraWriteBarrierPolicy>;

#[cfg(feature = "unittests")]
pub type BasicMemberSuperClass = BasicMember<SuperClass, WeakMemberTag, DijkstraWriteBarrierPolicy>;

#[cfg(feature = "unittests")]
pub type BasicMemberWeakTableBacking = BasicMember<WeakTableBacking, StrongMemberTag, DijkstraWriteBarrierPolicy>;

pub type BasicMemberDummyCompressedPointer = BasicMember<Dummy, StrongMemberTag, DijkstraWriteBarrierPolicy>;

pub type BasicMemberDummyRawPointer =
    BasicMember<Dummy, StrongMemberTag, DijkstraWriteBarrierPolicy, DisabledCheckingPolicy, RawPointer>;

#[cfg(feature = "unittests")]
pub type BasicMemberBaseWithoutName = BasicMember<BaseWithoutName, StrongMemberTag, DijkstraWriteBarrierPolicy>;

#[cfg(feature = "unittests")]
pub type BasicMemberGCedWeakMemberTag_8 =
    BasicMember<unified_heap_snapshot_unittest::GCed, WeakMemberTag, DijkstraWriteBarrierPolicy>;

#[cfg(feature = "unittests")]
pub type BasicMemberCompactableGCed_2 = BasicMember<
    unified_heap_snapshot_unittest::CompactableGCed,
    StrongMemberTag,
    DijkstraWriteBarrierPolicy,
    DisabledCheckingPolicy,
    RawPointer,
>;

#[cfg(feature = "unittests")]
pub type BasicMemberEphemeronContainerBacking =
    BasicMember<EphemeronContainerBacking, UntracedMemberTag, NoWriteBarrierPolicy>;

#[cfg(feature = "unittests")]
pub type BasicMemberEphemeronKey = BasicMember<EphemeronKey, WeakMemberTag, DijkstraWriteBarrierPolicy>;

#[cfg(feature = "unittests")]
pub type BasicMemberEphemeronValue = BasicMember<EphemeronValue, StrongMemberTag, DijkstraWriteBarrierPolicy>;

pub type BasicMemberV8Console = BasicMember<V8Console, StrongMemberTag, DijkstraWriteBarrierPolicy>;

impl<T: Copy, WeaknessTag: Copy, WriteBarrierPolicy: Copy, CheckingPolicy: Copy, StorageType: Copy>
    BasicMember<T, WeaknessTag, WriteBarrierPolicy, CheckingPolicy, StorageType>
{
    #[inline(always)]
    pub unsafe fn new() -> Self
    where
        StorageType: New,
    {
        Self { base: MemberBase::<StorageType>::new(), _of: std::marker::PhantomData }
    }
}

impl<T: Copy, WeaknessTag: Copy, WriteBarrierPolicy: Copy, StorageType: Copy>
    BasicMember<T, WeaknessTag, WriteBarrierPolicy, DisabledCheckingPolicy, StorageType>
{
    /// NOLINT
    #[inline(always)]
    pub unsafe fn from_mutrtcvoid(p1: *mut rt::c_void) -> Self
    where
        StorageType: New,
    {
        Self { base: MemberBase::<StorageType>::new(), _of: std::marker::PhantomData }
    }

    #[inline(always)]
    pub unsafe fn construct(this: *mut Self, raw: *mut T)
    where
        StorageType: New_2,
    {
        *(this as *mut MemberBase<StorageType>) = MemberBase::<StorageType>::with_value(raw as *const rt::c_void);
        // NOLINT
    }

    /// Copy assignment.
    #[inline(always)]
    pub unsafe fn assign(this: *mut Self, other: *const Self) -> *mut Self
    where
        Self: Assign<StorageType>,
    {
        <Self as Assign<StorageType>>::assign(this, Self::get_raw_storage(other))
    }

    #[inline(always)]
    pub unsafe fn assign_ptr(this: *mut Self, other: *mut T) -> *mut Self
    where
        StorageType: StoreAtomic,
        Self: AssigningWriteBarrier<T>,
    {
        MemberBase::<StorageType>::set_raw_atomic(this as *mut MemberBase<StorageType>, other as *const rt::c_void);
        <Self as AssigningWriteBarrier<T>>::assigning_write_barrier(this, other);
        this
    }

    #[inline(always)]
    pub unsafe fn assign_mutrtcvoid(this: *mut Self, p1: *mut rt::c_void) -> *mut Self
    where
        StorageType: New,
    {
        Self::clear(this);
        this
    }

    #[inline(always)]
    pub unsafe fn arrow(this: *const Self) -> *mut T
    where
        MemberBase<StorageType>: GetRaw,
    {
        Self::get(this)
    }

    /// CFI cast exemption to allow passing SentinelPointer through T* and support
    /// heterogeneous assignments between different Member and Persistent handles
    /// based on their actual types.
    #[inline(always)]
    pub unsafe fn get(this: *const Self) -> *mut T
    where
        MemberBase<StorageType>: GetRaw,
    {
        // Executed by the mutator, hence non atomic load.
        //
        // The const_cast below removes the constness from MemberBase storage. The
        // following static_cast re-adds any constness if specified through the
        // user-visible template parameter T.
        <MemberBase<StorageType> as GetRaw>::get_raw(this as *const MemberBase<StorageType>) as *mut T
    }

    #[inline(always)]
    pub unsafe fn clear(this: *mut Self)
    where
        StorageType: New,
    {
        MemberBase::<StorageType>::set_raw_storage_atomic(
            this as *mut MemberBase<StorageType>,
            <StorageType as New>::new(),
        );
    }

    #[inline(always)]
    pub unsafe fn get_raw_storage(this: *const Self) -> StorageType {
        MemberBase::<StorageType>::get_raw_storage(this as *const MemberBase<StorageType>)
    }

    #[inline(always)]
    pub unsafe fn assign_2(this: *mut Self, other: StorageType) -> *mut Self
    where
        WriteBarrierPolicy: AssigningBarrier<StorageType>,
    {
        MemberBase::<StorageType>::set_raw_storage_atomic(this as *mut MemberBase<StorageType>, other);
        Self::assigning_write_barrier(this);
        this
    }

    #[inline(always)]
    pub unsafe fn assigning_write_barrier(this: *const Self)
    where
        WriteBarrierPolicy: AssigningBarrier<StorageType>,
    {
        <WriteBarrierPolicy as AssigningBarrier<StorageType>>::assigning_barrier(
            MemberBase::<StorageType>::get_raw_slot(this as *const MemberBase<StorageType>) as *const rt::c_void,
            MemberBase::<StorageType>::get_raw_storage(this as *const MemberBase<StorageType>),
        );
    }
}

#[cfg(feature = "unittests")]
impl<WeaknessTag: Copy, WriteBarrierPolicy: Copy> BasicMember<GCed, WeaknessTag, WriteBarrierPolicy> {
    #[inline(always)]
    pub unsafe fn construct_mutrtcvoid(this: *mut Self, p1: *mut rt::c_void, atomic: MemberBaseAtomicInitializerTag) {
        MemberBase::<CompressedPointer>::construct(
            this as *mut MemberBase<CompressedPointer>,
            std::ptr::null::<rt::c_void>(),
            atomic,
        );
    }

    #[inline(always)]
    pub unsafe fn construct_with_s(this: *mut Self, s: SentinelPointer, atomic: MemberBaseAtomicInitializerTag) {
        MemberBase::<CompressedPointer>::construct(
            this as *mut MemberBase<CompressedPointer>,
            s.to_void_ptr_void_const(),
            atomic,
        );
    }

    #[inline(always)]
    pub unsafe fn construct_g_ced(this: *mut Self, raw: *mut GCed, atomic: MemberBaseAtomicInitializerTag) {
        MemberBase::<CompressedPointer>::construct(
            this as *mut MemberBase<CompressedPointer>,
            raw as *const rt::c_void,
            atomic,
        );
    }

    #[inline(always)]
    pub unsafe fn construct_g_ced_ref(this: *mut Self, raw: *mut GCed, atomic: MemberBaseAtomicInitializerTag) {
        Self::construct_g_ced(this, raw, atomic);
    }

    /// Heterogeneous copy constructors. When the source pointer have a different
    /// type, perform a compress-decompress round, because the source pointer may
    /// need to be adjusted.
    #[inline(always)]
    pub unsafe fn construct_from_g_ced_2<OtherWeaknessTag: Copy, OtherBarrierPolicy: Copy>(
        this: *mut Self,
        other: *const BasicMember<GCed, OtherWeaknessTag, OtherBarrierPolicy>,
    ) {
        Self::construct_from_compressed_pointer(
            this,
            <BasicMember<GCed, OtherWeaknessTag, OtherBarrierPolicy>>::get_raw_storage(other),
        );
    }

    #[inline(always)]
    pub unsafe fn construct_from_derived_g_ced<OtherWeaknessTag: Copy, OtherBarrierPolicy: Copy>(
        this: *mut Self,
        other: *const BasicMember<DerivedGCed, OtherWeaknessTag, OtherBarrierPolicy>,
    ) {
        Self::construct(
            this,
            <BasicMember<DerivedGCed, OtherWeaknessTag, OtherBarrierPolicy>>::get(other) as *mut GCed,
        );
    }

    /// Move ctor.
    #[inline(always)]
    pub unsafe fn construct_move(this: *mut Self, other: *mut Self) {
        Self::construct_from_compressed_pointer(this, Self::get_raw_storage(other));
        Self::clear(other);
    }

    /// Heterogeneous move constructors. When the source pointer have a different
    /// type, perform a compress-decompress round, because the source pointer may
    /// need to be adjusted.
    #[inline(always)]
    pub unsafe fn construct_from_g_ced_move<OtherWeaknessTag: Copy, OtherBarrierPolicy: Copy>(
        this: *mut Self,
        other: *mut BasicMember<GCed, OtherWeaknessTag, OtherBarrierPolicy>,
    ) {
        Self::construct_from_compressed_pointer(
            this,
            <BasicMember<GCed, OtherWeaknessTag, OtherBarrierPolicy>>::get_raw_storage(other),
        );
        <BasicMember<GCed, OtherWeaknessTag, OtherBarrierPolicy>>::clear(other);
    }

    /// Construction from Persistent.
    #[inline(always)]
    pub unsafe fn construct_from_basic_persistent<PersistentWeaknessPolicy: Copy>(
        this: *mut Self,
        p: *const BasicPersistent<DerivedGCed, PersistentWeaknessPolicy>,
    ) {
        Self::construct(this, BasicPersistent::<DerivedGCed, PersistentWeaknessPolicy>::get(p) as *mut GCed);
    }

    #[inline(always)]
    pub unsafe fn construct_from_basic_persistent_g_ced<PersistentWeaknessPolicy: Copy>(
        this: *mut Self,
        p: *const BasicPersistent<GCed, PersistentWeaknessPolicy>,
    ) {
        Self::construct(this, BasicPersistent::<GCed, PersistentWeaknessPolicy>::get(p));
    }

    /// Heterogeneous copy assignment. When the source pointer have a different
    /// type, perform a compress-decompress round, because the source pointer may
    /// need to be adjusted.
    #[inline(always)]
    pub unsafe fn assign_basic_member_derived_g_ced<OtherWeaknessTag: Copy, OtherBarrierPolicy: Copy>(
        this: *mut Self,
        other: *const BasicMember<DerivedGCed, OtherWeaknessTag, OtherBarrierPolicy>,
    ) -> *mut Self
    where
        Self: Assign_2<GCed>,
    {
        <Self as Assign_2<GCed>>::assign(
            this,
            <BasicMember<DerivedGCed, OtherWeaknessTag, OtherBarrierPolicy>>::get(other) as *mut GCed,
        )
    }

    #[inline(always)]
    pub unsafe fn assign_basic_member<OtherWeaknessTag: Copy, OtherBarrierPolicy: Copy>(
        this: *mut Self,
        other: *const BasicMember<GCed, OtherWeaknessTag, OtherBarrierPolicy>,
    ) -> *mut Self
    where
        Self: Assign<CompressedPointer>,
    {
        <Self as Assign<CompressedPointer>>::assign(
            this,
            <BasicMember<GCed, OtherWeaknessTag, OtherBarrierPolicy>>::get_raw_storage(other),
        )
    }

    /// Heterogeneous move assignment. When the source pointer have a different
    /// type, perform a compress-decompress round, because the source pointer may
    /// need to be adjusted.
    #[inline(always)]
    pub unsafe fn assign_basic_member_move<OtherWeaknessTag: Copy, OtherBarrierPolicy: Copy>(
        this: *mut Self,
        other: *mut BasicMember<GCed, OtherWeaknessTag, OtherBarrierPolicy>,
    ) -> *mut Self
    where
        Self: Assign<CompressedPointer>,
    {
        <Self as Assign<CompressedPointer>>::assign(
            this,
            <BasicMember<GCed, OtherWeaknessTag, OtherBarrierPolicy>>::get_raw_storage(other),
        );
        <BasicMember<GCed, OtherWeaknessTag, OtherBarrierPolicy>>::clear(other);
        this
    }

    /// Assignment from Persistent.
    #[inline(always)]
    pub unsafe fn assign_basic_persistent<PersistentWeaknessPolicy: Copy>(
        this: *mut Self,
        other: *const BasicPersistent<DerivedGCed, PersistentWeaknessPolicy>,
    ) -> *mut Self
    where
        Self: Assign_2<GCed>,
    {
        <Self as Assign_2<GCed>>::assign(
            this,
            BasicPersistent::<DerivedGCed, PersistentWeaknessPolicy>::get(other) as *mut GCed,
        )
    }

    #[inline(always)]
    pub unsafe fn assign_basic_persistent_g_ced<PersistentWeaknessPolicy: Copy>(
        this: *mut Self,
        other: *const BasicPersistent<GCed, PersistentWeaknessPolicy>,
    ) -> *mut Self
    where
        Self: Assign_2<GCed>,
    {
        <Self as Assign_2<GCed>>::assign(this, BasicPersistent::<GCed, PersistentWeaknessPolicy>::get(other))
    }

    #[inline(always)]
    pub unsafe fn swap_g_ced<OtherWeaknessTag: Copy, OtherBarrierPolicy: Copy>(
        this: *mut Self,
        other: *mut BasicMember<GCed, OtherWeaknessTag, OtherBarrierPolicy>,
    ) where
        Self: Assign<CompressedPointer>,
        BasicMember<GCed, OtherWeaknessTag, OtherBarrierPolicy>: Assign<CompressedPointer>,
    {
        let tmp = Self::get_raw_storage(this);
        Self::assign_basic_member::<OtherWeaknessTag, OtherBarrierPolicy>(this, other);
        <BasicMember<GCed, OtherWeaknessTag, OtherBarrierPolicy> as Assign<CompressedPointer>>::assign(other, tmp);
    }

    #[inline(always)]
    pub unsafe fn release<T: Copy>(this: *mut Self) -> T
    where
        Self: Get<T>,
    {
        let result = <Self as Get<T>>::get(this);
        Self::clear(this);
        result
    }
}

impl<T: Copy, WeaknessTag: Copy, WriteBarrierPolicy: Copy> BasicMember<T, WeaknessTag, WriteBarrierPolicy> {
    /// Copy ctor.
    #[cfg(feature = "unittests")]
    #[inline(always)]
    pub unsafe fn construct_copy(this: *mut Self, other: *const Self) {
        Self::construct_from_compressed_pointer(this, Self::get_raw_storage(other));
    }

    /// Move assignment.
    #[inline(always)]
    pub unsafe fn assign_move(this: *mut Self, other: *mut Self) -> *mut Self
    where
        Self: Assign<CompressedPointer>,
    {
        <Self as Assign<CompressedPointer>>::assign(this, Self::get_raw_storage(other));
        Self::clear(other);
        this
    }

    #[inline(always)]
    pub unsafe fn swap(this: *mut Self, other: *mut Self)
    where
        Self: Assign<CompressedPointer>,
    {
        let tmp = Self::get_raw_storage(this);
        Self::assign(this, other);
        <Self as Assign<CompressedPointer>>::assign(other, tmp);
    }

    #[inline(always)]
    pub unsafe fn to_bool(this: *const Self) -> bool {
        !MemberBase::<CompressedPointer>::is_cleared(this as *const MemberBase<CompressedPointer>)
    }

    #[inline(always)]
    pub unsafe fn to_g_ced_ptr(this: *const Self) -> *mut T { Self::get(this) }

    #[inline(always)]
    pub unsafe fn get_2(this: *const Self) -> *const T {
        // Executed by the mutator, hence non atomic load.
        //
        // The const_cast below removes the constness from MemberBase storage. The
        // following static_cast re-adds any constness if specified through the
        // user-visible template parameter T.
        MemberBase::<CompressedPointer>::get_raw(this as *const MemberBase<CompressedPointer>) as *const T
    }

    #[cfg(feature = "unittests")]
    #[inline(always)]
    pub unsafe fn construct_from_compressed_pointer(this: *mut Self, raw: CompressedPointer) {
        *(this as *mut MemberBase<CompressedPointer>) = MemberBase::<CompressedPointer>::with_raw(raw);
    }
}

impl<T: Copy, WriteBarrierPolicy: Copy> BasicMember<T, StrongMemberTag, WriteBarrierPolicy> {
    #[inline(always)]
    pub unsafe fn assign_sentinel_pointer(this: *mut Self, s: SentinelPointer) -> *mut Self {
        MemberBase::<CompressedPointer>::set_raw_atomic(
            this as *mut MemberBase<CompressedPointer>,
            s.to_void_ptr_void_const(),
        );
        this
    }
}

impl<T: Copy, StorageType: Copy>
    BasicMember<T, StrongMemberTag, DijkstraWriteBarrierPolicy, DisabledCheckingPolicy, StorageType>
{
    #[inline(always)]
    pub unsafe fn get_slot_for_testing(this: *const Self) -> *mut *const T {
        MemberBase::<StorageType>::get_raw_slot(this as *const MemberBase<StorageType>) as *mut *const T
    }
}

impl<T: Copy, WeaknessTag: Copy, StorageType: Copy>
    BasicMember<T, WeaknessTag, DijkstraWriteBarrierPolicy, DisabledCheckingPolicy, StorageType>
{
    #[inline(always)]
    pub unsafe fn get_raw_atomic(this: *const Self) -> *const rt::c_void
    where
        StorageType: LoadAtomic,
    {
        MemberBase::<StorageType>::get_raw_atomic(this as *const MemberBase<StorageType>)
    }

    #[inline(always)]
    pub unsafe fn get_atomic(this: *const Self) -> *const T
    where
        StorageType: LoadAtomic,
    {
        Self::get_raw_atomic(this) as *const T
    }
}

impl<T: Copy, WeaknessTag: Copy, WriteBarrierPolicy: Copy, CheckingPolicy: Copy>
    BasicMember<T, WeaknessTag, WriteBarrierPolicy, CheckingPolicy>
{
    #[inline(always)]
    pub unsafe fn assigning_write_barrier_with_value(this: *const Self, value: *mut T)
    where
        WriteBarrierPolicy: AssigningBarrier_2,
    {
        <WriteBarrierPolicy as AssigningBarrier_2>::assigning_barrier(
            MemberBase::<CompressedPointer>::get_raw_slot(this as *const MemberBase<CompressedPointer>)
                as *const rt::c_void,
            value as *const rt::c_void,
        );
    }
}

impl<T: Copy> BasicMember<T, StrongMemberTag, DijkstraWriteBarrierPolicy, DisabledCheckingPolicy, RawPointer> {
    #[cfg(feature = "unittests")]
    #[inline(always)]
    pub unsafe fn assigning_write_barrier_with_value_2(this: *const Self, value: *mut T) {
        DijkstraWriteBarrierPolicy::assigning_barrier_uncompressed(
            MemberBase::<RawPointer>::get_raw_slot(this as *const MemberBase<RawPointer>) as *const rt::c_void,
            value as *const rt::c_void,
        );
    }
}

impl<T: Copy> BasicMember<T, WeakMemberTag, DijkstraWriteBarrierPolicy> {
    #[cfg(feature = "unittests")]
    #[inline(always)]
    pub unsafe fn clear_from_gc(this: *const Self) {
        MemberBase::<CompressedPointer>::clear_from_gc(this as *const MemberBase<CompressedPointer>);
    }

    #[inline(always)]
    pub unsafe fn get_from_gc(this: *const Self) -> *mut T { Self::get(this) }
}

impl<T: Copy, WeaknessTag: Copy, WriteBarrierPolicy: Copy, CheckingPolicy: Copy, StorageType: Copy> scope::New
    for BasicMember<T, WeaknessTag, WriteBarrierPolicy, CheckingPolicy, StorageType>
where
    StorageType: New,
{
    #[inline(always)]
    unsafe fn new() -> Self { BasicMember::<T, WeaknessTag, WriteBarrierPolicy, CheckingPolicy, StorageType>::new() }
}

#[cfg(feature = "unittests")]
impl<WeaknessTag: Copy, WriteBarrierPolicy: Copy>
    ConstructCopy<*mut BasicMember<GCed, WeaknessTag, WriteBarrierPolicy>, 0, (), (), (), (), (), (), (), (), (), (), 0>
    for BasicMember<GCed, WeaknessTag, WriteBarrierPolicy>
{
    #[inline(always)]
    unsafe fn construct_copy(this: *mut Self, other: *mut Self) {
        <BasicMember<GCed, WeaknessTag, WriteBarrierPolicy>>::construct_move(this, other)
    }
}

pub trait Assign_2<T>: Sized {
    unsafe fn assign(this: *mut Self, other: *mut T) -> *mut Self;
}

impl<T: Copy, U: Copy, V: Copy> Assign_2<T> for BasicMember<T, StrongMemberTag, U, DisabledCheckingPolicy, V>
where
    V: StoreAtomic,
    Self: AssigningWriteBarrier<T>,
{
    #[inline(always)]
    unsafe fn assign(this: *mut Self, other: *mut T) -> *mut Self {
        BasicMember::<T, StrongMemberTag, U, DisabledCheckingPolicy, V>::assign_ptr(this, other)
    }
}

#[cfg(feature = "unittests")]
impl<T: Copy> Assign_2<T> for BasicMember<T, WeakMemberTag, DijkstraWriteBarrierPolicy> {
    #[inline(always)]
    unsafe fn assign(this: *mut Self, other: *mut T) -> *mut Self {
        <BasicMember<T, WeakMemberTag, DijkstraWriteBarrierPolicy>>::assign_ptr(this, other)
    }
}

#[cfg(feature = "unittests")]
impl Assign_2<GCed> for BasicMemberGCedConstUntracedMemberTag {
    #[inline(always)]
    unsafe fn assign(this: *mut Self, other: *mut GCed) -> *mut Self {
        BasicMemberGCedConstUntracedMemberTag::assign_ptr_untraced_member_tag(this, other)
    }
}

pub trait Swap<T, OtherWeaknessTag, OtherBarrierPolicy>: Sized {
    unsafe fn swap(this: *mut Self, other: *mut BasicMember<T, OtherWeaknessTag, OtherBarrierPolicy>);
}

#[cfg(feature = "unittests")]
impl<T: Copy> Swap<GCed, StrongMemberTag, T> for BasicMember<GCed, StrongMemberTag, T>
where
    T: AssigningBarrier<CompressedPointer>,
{
    #[inline(always)]
    unsafe fn swap(this: *mut Self, other: *mut Self) { <BasicMember<GCed, StrongMemberTag, T>>::swap(this, other) }
}

#[cfg(feature = "unittests")]
impl Swap<GCed, UntracedMemberTag, NoWriteBarrierPolicy> for BasicMemberGCedConstUntracedMemberTag {
    #[inline(always)]
    unsafe fn swap(this: *mut Self, other: *mut Self) { BasicMemberGCedConstUntracedMemberTag::swap(this, other) }
}

#[cfg(feature = "unittests")]
impl Swap<GCed, WeakMemberTag, DijkstraWriteBarrierPolicy> for BasicMemberGCedConstWeakMemberTag {
    #[inline(always)]
    unsafe fn swap(this: *mut Self, other: *mut Self) { BasicMemberGCedConstWeakMemberTag::swap(this, other) }
}

#[cfg(feature = "unittests")]
impl Swap<WeakTableBacking, StrongMemberTag, DijkstraWriteBarrierPolicy> for BasicMemberWeakTableBacking {
    #[inline(always)]
    unsafe fn swap(this: *mut Self, other: *mut Self) { BasicMemberWeakTableBacking::swap(this, other) }
}

#[cfg(feature = "unittests")]
impl Swap<GCed, UntracedMemberTag, NoWriteBarrierPolicy> for BasicMemberGCedConstStrongMemberTag {
    #[inline(always)]
    unsafe fn swap(this: *mut Self, other: *mut BasicMemberGCedConstUntracedMemberTag) {
        BasicMemberGCedConstStrongMemberTag::swap_g_ced::<UntracedMemberTag, NoWriteBarrierPolicy>(this, other)
    }
}

#[cfg(feature = "unittests")]
impl Swap<GCed, WeakMemberTag, DijkstraWriteBarrierPolicy> for BasicMemberGCedConstStrongMemberTag {
    #[inline(always)]
    unsafe fn swap(this: *mut Self, other: *mut BasicMemberGCedConstWeakMemberTag) {
        BasicMemberGCedConstStrongMemberTag::swap_g_ced::<WeakMemberTag, DijkstraWriteBarrierPolicy>(this, other)
    }
}

#[cfg(feature = "unittests")]
impl<T: Copy> Swap<GCed, T, DijkstraWriteBarrierPolicy> for BasicMemberGCedConstUntracedMemberTag
where
    BasicMember<GCed, T, DijkstraWriteBarrierPolicy>: Assign<CompressedPointer>,
{
    #[inline(always)]
    unsafe fn swap(this: *mut Self, other: *mut BasicMember<GCed, T, DijkstraWriteBarrierPolicy>) {
        BasicMemberGCedConstUntracedMemberTag::swap_g_ced::<T, DijkstraWriteBarrierPolicy>(this, other)
    }
}

#[cfg(feature = "unittests")]
impl Swap<GCed, StrongMemberTag, DijkstraWriteBarrierPolicy> for BasicMemberGCedConstWeakMemberTag {
    #[inline(always)]
    unsafe fn swap(this: *mut Self, other: *mut BasicMemberGCedConstStrongMemberTag) {
        BasicMemberGCedConstWeakMemberTag::swap_g_ced::<StrongMemberTag, DijkstraWriteBarrierPolicy>(this, other)
    }
}

#[cfg(feature = "unittests")]
impl Swap<GCed, UntracedMemberTag, NoWriteBarrierPolicy> for BasicMemberGCedConstWeakMemberTag {
    #[inline(always)]
    unsafe fn swap(this: *mut Self, other: *mut BasicMemberGCedConstUntracedMemberTag) {
        BasicMemberGCedConstWeakMemberTag::swap_g_ced::<UntracedMemberTag, NoWriteBarrierPolicy>(this, other)
    }
}

impl<T: Copy, WeaknessTag: Copy, WriteBarrierPolicy: Copy> ToBool for BasicMember<T, WeaknessTag, WriteBarrierPolicy> {
    #[inline(always)]
    unsafe fn to_bool(this: *const Self) -> bool { <BasicMember<T, WeaknessTag, WriteBarrierPolicy>>::to_bool(this) }
}

impl<T: Copy, WeaknessTag: Copy, WriteBarrierPolicy: Copy> ToGCedPtr<T>
    for BasicMember<T, WeaknessTag, WriteBarrierPolicy>
{
    #[inline(always)]
    unsafe fn to_g_ced_ptr(this: *const Self) -> *mut T {
        <BasicMember<T, WeaknessTag, WriteBarrierPolicy>>::to_g_ced_ptr(this)
    }
}

pub trait Get<T>: Sized {
    unsafe fn get(this: *const Self) -> T;
}

impl<T: Copy, WeaknessTag: Copy, WriteBarrierPolicy: Copy, StorageType: Copy> Get<*mut T>
    for BasicMember<T, WeaknessTag, WriteBarrierPolicy, DisabledCheckingPolicy, StorageType>
where
    MemberBase<StorageType>: GetRaw,
{
    #[inline(always)]
    unsafe fn get(this: *const Self) -> *mut T {
        BasicMember::<T, WeaknessTag, WriteBarrierPolicy, DisabledCheckingPolicy, StorageType>::get(this)
    }
}

impl<T: Copy, WeaknessTag: Copy, WriteBarrierPolicy: Copy> Get<*const T>
    for BasicMember<T, WeaknessTag, WriteBarrierPolicy>
{
    #[inline(always)]
    unsafe fn get(this: *const Self) -> *const T { <BasicMember<T, WeaknessTag, WriteBarrierPolicy>>::get_2(this) }
}

pub trait Assign<StorageType>: Sized {
    unsafe fn assign(this: *mut Self, other: StorageType) -> *mut Self;
}

impl<T: Copy, U: Copy, V: Copy> Assign<T> for BasicMember<U, StrongMemberTag, V, DisabledCheckingPolicy, T>
where
    V: AssigningBarrier<T>,
{
    #[inline(always)]
    unsafe fn assign(this: *mut Self, other: T) -> *mut Self {
        BasicMember::<U, StrongMemberTag, V, DisabledCheckingPolicy, T>::assign_2(this, other)
    }
}

#[cfg(feature = "unittests")]
impl Assign<CompressedPointer> for BasicMemberGCedConstWeakMemberTag {
    #[inline(always)]
    unsafe fn assign(this: *mut Self, other: CompressedPointer) -> *mut Self {
        BasicMemberGCedConstWeakMemberTag::assign_2(this, other)
    }
}

#[cfg(feature = "unittests")]
impl Assign<CompressedPointer> for BasicMemberGCedConstUntracedMemberTag {
    #[inline(always)]
    unsafe fn assign(this: *mut Self, other: CompressedPointer) -> *mut Self {
        BasicMemberGCedConstUntracedMemberTag::assign_g_ced(this, other)
    }
}

pub trait AssigningWriteBarrier<T>: Sized {
    unsafe fn assigning_write_barrier(this: *const Self, value: *mut T);
}

impl<T: Copy, WeaknessTag: Copy, WriteBarrierPolicy: Copy, CheckingPolicy: Copy> AssigningWriteBarrier<T>
    for BasicMember<T, WeaknessTag, WriteBarrierPolicy, CheckingPolicy>
where
    WriteBarrierPolicy: AssigningBarrier_2,
{
    #[inline(always)]
    unsafe fn assigning_write_barrier(this: *const Self, value: *mut T) {
        <BasicMember<T, WeaknessTag, WriteBarrierPolicy, CheckingPolicy>>::assigning_write_barrier_with_value(
            this, value,
        )
    }
}

#[cfg(feature = "unittests")]
impl<T: Copy> AssigningWriteBarrier<T>
    for BasicMember<T, StrongMemberTag, DijkstraWriteBarrierPolicy, DisabledCheckingPolicy, RawPointer>
{
    #[inline(always)]
    unsafe fn assigning_write_barrier(this: *const Self, value: *mut T) {
        BasicMember::<T, StrongMemberTag, DijkstraWriteBarrierPolicy, DisabledCheckingPolicy, RawPointer>::assigning_write_barrier_with_value_2(this, value)
    }
}

pub trait Eq<T2, WeaknessTag2, WriteBarrierPolicy2>: Sized {
    unsafe fn eq(member1: Self, member2: *const BasicMember<T2, WeaknessTag2, WriteBarrierPolicy2>) -> bool;
}

/// Member equality operators.
#[cfg(feature = "unittests")]
#[inline(always)]
pub unsafe fn eq<WeaknessTag1: Copy, WriteBarrierPolicy1: Copy, WeaknessTag2: Copy, WriteBarrierPolicy2: Copy>(
    member1: *const BasicMember<GCed, WeaknessTag1, WriteBarrierPolicy1>,
    member2: *const BasicMember<GCed, WeaknessTag2, WriteBarrierPolicy2>,
) -> bool {
    // Check compressed pointers if types are the same.
    member_storage::eq(
        <BasicMember<GCed, WeaknessTag1, WriteBarrierPolicy1>>::get_raw_storage(member1),
        <BasicMember<GCed, WeaknessTag2, WriteBarrierPolicy2>>::get_raw_storage(member2),
    )
}

#[cfg(feature = "unittests")]
impl Eq<DerivedMixin, StrongMemberTag, DijkstraWriteBarrierPolicy> for *const BasicMemberDerivedGCedStrongMemberTag {
    #[inline(always)]
    unsafe fn eq(member1: Self, member2: *const BasicMemberDerivedMixin) -> bool { member::eq(member1, member2) }
}

#[cfg(feature = "unittests")]
impl<WeaknessTag2: Copy, WriteBarrierPolicy2: Copy, WeaknessTag1: Copy, WriteBarrierPolicy1: Copy>
    Eq<GCed, WeaknessTag2, WriteBarrierPolicy2> for *const BasicMember<GCed, WeaknessTag1, WriteBarrierPolicy1>
{
    #[inline(always)]
    unsafe fn eq(member1: Self, member2: *const BasicMember<GCed, WeaknessTag2, WriteBarrierPolicy2>) -> bool {
        eq::<WeaknessTag1, WriteBarrierPolicy1, WeaknessTag2, WriteBarrierPolicy2>(member1, member2)
    }
}

#[inline(always)]
pub unsafe fn ne<
    T1: Copy,
    WeaknessTag1: Copy,
    WriteBarrierPolicy1: Copy,
    T2: Copy,
    WeaknessTag2: Copy,
    WriteBarrierPolicy2: Copy,
>(
    member1: *const BasicMember<T1, WeaknessTag1, WriteBarrierPolicy1>,
    member2: *const BasicMember<T2, WeaknessTag2, WriteBarrierPolicy2>,
) -> bool
where
    *const BasicMember<T1, WeaknessTag1, WriteBarrierPolicy1>: Eq<T2, WeaknessTag2, WriteBarrierPolicy2>,
{
    !<*const BasicMember<T1, WeaknessTag1, WriteBarrierPolicy1> as Eq<T2, WeaknessTag2, WriteBarrierPolicy2>>::eq(
        member1, member2,
    )
}

/// Equality with raw pointers.
#[inline(always)]
pub unsafe fn eq_member<T: Copy, WeaknessTag: Copy, WriteBarrierPolicy: Copy, StorageType: Copy>(
    member: *const BasicMember<T, WeaknessTag, WriteBarrierPolicy, DisabledCheckingPolicy, StorageType>,
    raw: *mut T,
) -> bool
where
    StorageType: member_storage::Eq + New_2,
{
    // Never allow comparison with erased pointers.
    // Check compressed pointers if types are the same.
    <StorageType as member_storage::Eq>::eq(
        BasicMember::<T, WeaknessTag, WriteBarrierPolicy, DisabledCheckingPolicy, StorageType>::get_raw_storage(member),
        <StorageType as New_2>::new(raw as *const rt::c_void),
    )
}

#[inline(always)]
pub unsafe fn ne_ptr<T: Copy, WeaknessTag: Copy, WriteBarrierPolicy: Copy>(
    member: *const BasicMember<T, WeaknessTag, WriteBarrierPolicy>,
    raw: *mut T,
) -> bool {
    !eq_member::<T, WeaknessTag, WriteBarrierPolicy, CompressedPointer>(member, raw)
}

pub const SIZE_OF_UNCOMPRESSED_MEMBER: usize = size_of::<BasicMemberDummyRawPointer>();

pub const SIZEOF_COMPRESSED_MEMBER: usize = size_of::<BasicMemberDummyCompressedPointer>();
