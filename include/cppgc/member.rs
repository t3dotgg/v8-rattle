// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From include/cppgc/member.h

use crate::include::v8_maybe;
use crate::include::cppgc::internal::member_storage::{CompressedPointer, RawPointer};
use crate::include::cppgc::internal::pointer_policies::{DijkstraWriteBarrierPolicy, DisabledCheckingPolicy};
use crate::include::cppgc::sentinel_pointer::SentinelPointer;
use crate::lib::atomic::{MEMORY_ORDER_RELAXED, __atomic_base, __cxx_atomic_base_impl};
use crate::opaque::{Dummy, StrongMemberTag, WeakMemberTag};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::ToBool;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_printers::ToGCedPtr;
#[cfg(feature = "unittests")]
use crate::test_::unittests::copies::include::cppgc::member;
#[cfg(feature = "unittests")]
use crate::test_::unittests::copies::include::cppgc::member::MemberBaseAtomicInitializerTag;
#[cfg(feature = "unittests")]
use crate::test_::unittests::heap::cppgc::allocation_unittest::MovableSampledGCed;
#[cfg(feature = "unittests")]
use crate::test_::unittests::heap::cppgc::compactor_unittest::CompactableGCed;
#[cfg(feature = "unittests")]
use crate::test_::unittests::heap::cppgc::concurrent_marking_unittest::WeakTableBacking;
#[cfg(feature = "unittests")]
use crate::test_::unittests::heap::cppgc::member_unittest::{
    CustomCheckingPolicy, CustomWriteBarrierPolicy, DerivedGCed, DerivedMixin, GCed, Swap,
};
#[cfg(feature = "unittests")]
use crate::test_::unittests::heap::cppgc::visitor_unittest::GCedWithComposite;
#[cfg(feature = "unittests")]
use crate::test_::unittests::heap::cppgc_js::unified_heap_snapshot_unittest;
#[cfg(not(feature = "libv8.so"))]
use crate::include::cppgc::internal::member_storage;
#[cfg(not(feature = "libv8.so"))]
use crate::include::cppgc::internal::pointer_policies::NoWriteBarrierPolicy;
#[cfg(not(feature = "libv8.so"))]
use crate::include::cppgc::persistent::BasicPersistent;
#[cfg(not(feature = "libv8.so"))]
use crate::opaque::UntracedMemberTag;
#[cfg(not(feature = "libv8.so"))]
use crate::src::heap::memory_pool::ConstructMove;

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
        StorageType: NewWithPtr,
    {
        Self { raw: <StorageType as NewWithPtr>::new(value) }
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

pub trait New: Sized {
    unsafe fn new() -> Self;
}

pub trait NewWithPtr: Sized {
    unsafe fn new(ptr: *const rt::c_void) -> Self;
}

rt::forward!(MemberBase<CompressedPointer> as GetRaw: get_raw(this: *const Self) -> *const rt::c_void = MemberBase::<CompressedPointer>::get_raw);
#[cfg(feature = "unittests")]
rt::forward!(MemberBase<RawPointer> as GetRaw: get_raw(this: *const Self) -> *const rt::c_void = MemberBase::<RawPointer>::get_raw);

pub trait LoadAtomic: Sized {
    unsafe fn load_atomic(this: *const Self) -> *const rt::c_void;
}

pub trait StoreAtomic: Sized {
    unsafe fn store_atomic(this: *mut Self, value: *const rt::c_void);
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

#[cfg(feature = "unittests")]
pub type BasicMemberMovableSampledGCed =
    BasicMember<MovableSampledGCed, StrongMemberTag, DijkstraWriteBarrierPolicy, DisabledCheckingPolicy, RawPointer>;

#[cfg(feature = "unittests")]
pub type BasicMemberCompactableGCed =
    BasicMember<CompactableGCed, StrongMemberTag, DijkstraWriteBarrierPolicy, DisabledCheckingPolicy, RawPointer>;

#[cfg(feature = "unittests")]
pub type MemberWithCustomBarrier = BasicMember<GCed, StrongMemberTag, CustomWriteBarrierPolicy>;

#[cfg(feature = "unittests")]
pub type MemberWithCustomChecking =
    BasicMember<GCed, StrongMemberTag, DijkstraWriteBarrierPolicy, CustomCheckingPolicy>;

#[cfg(feature = "unittests")]
pub type BasicMemberGCed =
    BasicMember<GCed, StrongMemberTag, DijkstraWriteBarrierPolicy, DisabledCheckingPolicy, RawPointer>;

#[cfg(feature = "unittests")]
pub type BasicMemberGCedWithComposite =
    BasicMember<GCedWithComposite, StrongMemberTag, DijkstraWriteBarrierPolicy, DisabledCheckingPolicy, RawPointer>;

pub type BasicMemberDummy =
    BasicMember<Dummy, StrongMemberTag, DijkstraWriteBarrierPolicy, DisabledCheckingPolicy, RawPointer>;

#[cfg(feature = "unittests")]
pub type BasicMemberCompactableGCed_2 = BasicMember<
    unified_heap_snapshot_unittest::CompactableGCed,
    StrongMemberTag,
    DijkstraWriteBarrierPolicy,
    DisabledCheckingPolicy,
    RawPointer,
>;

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
        StorageType: NewWithPtr,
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
            s.to_void_ptr_const(),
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
    pub unsafe fn construct_g_ced_mut(this: *mut Self, raw: *mut GCed, atomic: MemberBaseAtomicInitializerTag) {
        Self::construct_g_ced(this, raw, atomic);
    }

    /// Heterogeneous copy constructors. When the source pointer have a different
    /// type, perform a compress-decompress round, because the source pointer may
    /// need to be adjusted.
    #[inline(always)]
    pub unsafe fn construct_from_g_ced_copy<OtherWeaknessTag: Copy, OtherBarrierPolicy: Copy>(
        this: *mut Self,
        other: *const BasicMember<GCed, OtherWeaknessTag, OtherBarrierPolicy>,
    ) {
        Self::construct_from_compressed_pointer(
            this,
            <BasicMember<GCed, OtherWeaknessTag, OtherBarrierPolicy>>::get_raw_storage(other),
        );
    }

    #[inline(always)]
    pub unsafe fn construct_from_derived_g_ced_copy<OtherWeaknessTag: Copy, OtherBarrierPolicy: Copy>(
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
    pub unsafe fn construct_from_g_ced_2<OtherWeaknessTag: Copy, OtherBarrierPolicy: Copy>(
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
    pub unsafe fn assign_basic_member_copy_derived_g_ced<OtherWeaknessTag: Copy, OtherBarrierPolicy: Copy>(
        this: *mut Self,
        other: *const BasicMember<DerivedGCed, OtherWeaknessTag, OtherBarrierPolicy>,
    ) -> *mut Self
    where
        Self: AssignTreeNode<GCed>,
    {
        <Self as AssignTreeNode<GCed>>::assign(
            this,
            <BasicMember<DerivedGCed, OtherWeaknessTag, OtherBarrierPolicy>>::get(other) as *mut GCed,
        )
    }

    #[inline(always)]
    pub unsafe fn assign_basic_member_copy<OtherWeaknessTag: Copy, OtherBarrierPolicy: Copy>(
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
    pub unsafe fn assign_basic_member<OtherWeaknessTag: Copy, OtherBarrierPolicy: Copy>(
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
        Self: AssignTreeNode<GCed>,
    {
        <Self as AssignTreeNode<GCed>>::assign(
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
        Self: AssignTreeNode<GCed>,
    {
        <Self as AssignTreeNode<GCed>>::assign(this, BasicPersistent::<GCed, PersistentWeaknessPolicy>::get(other))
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
        Self::assign_basic_member_copy::<OtherWeaknessTag, OtherBarrierPolicy>(this, other);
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
            s.to_void_ptr_const(),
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
        WriteBarrierPolicy: AssigningBarrierWithValue,
    {
        <WriteBarrierPolicy as AssigningBarrierWithValue>::assigning_barrier(
            MemberBase::<CompressedPointer>::get_raw_slot(this as *const MemberBase<CompressedPointer>)
                as *const rt::c_void,
            value as *const rt::c_void,
        );
    }
}

#[cfg(not(feature = "libv8.so"))]
impl<T: Copy> BasicMember<T, StrongMemberTag, DijkstraWriteBarrierPolicy, DisabledCheckingPolicy, RawPointer> {
    #[cfg(feature = "unittests")]
    #[inline(always)]
    pub unsafe fn assigning_write_barrier_with_value(this: *const Self, value: *mut T) {
        DijkstraWriteBarrierPolicy::assigning_barrier_uncompressed(
            MemberBase::<RawPointer>::get_raw_slot(this as *const MemberBase<RawPointer>) as *const rt::c_void,
            value as *const rt::c_void,
        );
    }
}

#[cfg(not(feature = "libv8.so"))]
impl<T: Copy> BasicMember<T, WeakMemberTag, DijkstraWriteBarrierPolicy> {
    #[cfg(feature = "unittests")]
    #[inline(always)]
    pub unsafe fn clear_from_gc(this: *const Self) {
        MemberBase::<CompressedPointer>::clear_from_gc(this as *const MemberBase<CompressedPointer>);
    }

    #[inline(always)]
    pub unsafe fn get_from_gc(this: *const Self) -> *mut T { Self::get(this) }
}

impl<T: Copy, WeaknessTag: Copy, WriteBarrierPolicy: Copy, CheckingPolicy: Copy, StorageType: Copy> v8_maybe::New
    for BasicMember<T, WeaknessTag, WriteBarrierPolicy, CheckingPolicy, StorageType>
where
    StorageType: New,
{
    #[inline(always)]
    unsafe fn new() -> Self { BasicMember::<T, WeaknessTag, WriteBarrierPolicy, CheckingPolicy, StorageType>::new() }
}

#[cfg(feature = "unittests")]
impl<WeaknessTag: Copy, WriteBarrierPolicy: Copy>
    ConstructMove<*mut BasicMember<GCed, WeaknessTag, WriteBarrierPolicy>, 0, (), (), (), (), (), (), (), (), (), ()>
    for BasicMember<GCed, WeaknessTag, WriteBarrierPolicy>
{
    #[inline(always)]
    unsafe fn construct_move(this: *mut Self, other: *mut Self) {
        <BasicMember<GCed, WeaknessTag, WriteBarrierPolicy>>::construct_move(this, other)
    }
}

pub trait Assign<StorageType>: Sized {
    unsafe fn assign(this: *mut Self, other: StorageType) -> *mut Self;
}

pub trait AssignTreeNode<T>: Sized {
    unsafe fn assign(this: *mut Self, other: *mut T) -> *mut Self;
}

pub trait AssigningWriteBarrier<T>: Sized {
    unsafe fn assigning_write_barrier(this: *const Self, value: *mut T);
}

impl<T: Copy, U: Copy, V: Copy> AssignTreeNode<T> for BasicMember<T, StrongMemberTag, U, DisabledCheckingPolicy, V>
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
impl<T: Copy> AssignTreeNode<T> for BasicMember<T, WeakMemberTag, DijkstraWriteBarrierPolicy> {
    #[inline(always)]
    unsafe fn assign(this: *mut Self, other: *mut T) -> *mut Self {
        <BasicMember<T, WeakMemberTag, DijkstraWriteBarrierPolicy>>::assign_ptr(this, other)
    }
}

#[cfg(feature = "unittests")]
rt::forward!(BasicMember<GCed, UntracedMemberTag, NoWriteBarrierPolicy> as AssignTreeNode<GCed>: assign(this: *mut Self, other: *mut GCed) -> *mut Self = <BasicMember<GCed, UntracedMemberTag, NoWriteBarrierPolicy>>::assign_ptr_g_ced);

#[cfg(feature = "unittests")]
impl<T: Copy> Swap<GCed, StrongMemberTag, T> for BasicMember<GCed, StrongMemberTag, T>
where
    T: AssigningBarrier<CompressedPointer>,
{
    #[inline(always)]
    unsafe fn swap(this: *mut Self, other: *mut Self) { <BasicMember<GCed, StrongMemberTag, T>>::swap(this, other) }
}

#[cfg(feature = "unittests")]
rt::forward!(BasicMember<GCed, UntracedMemberTag, NoWriteBarrierPolicy> as Swap<GCed, UntracedMemberTag, NoWriteBarrierPolicy>: swap(this: *mut Self, other: *mut Self) = <BasicMember<GCed, UntracedMemberTag, NoWriteBarrierPolicy>>::swap);
#[cfg(feature = "unittests")]
rt::forward!(BasicMember<GCed, WeakMemberTag, DijkstraWriteBarrierPolicy> as Swap<GCed, WeakMemberTag, DijkstraWriteBarrierPolicy>: swap(this: *mut Self, other: *mut Self) = <BasicMember<GCed, WeakMemberTag, DijkstraWriteBarrierPolicy>>::swap);
#[cfg(feature = "unittests")]
rt::forward!(BasicMember<WeakTableBacking, StrongMemberTag, DijkstraWriteBarrierPolicy> as Swap<WeakTableBacking, StrongMemberTag, DijkstraWriteBarrierPolicy>: swap(this: *mut Self, other: *mut Self) = <BasicMember<WeakTableBacking, StrongMemberTag, DijkstraWriteBarrierPolicy>>::swap);
#[cfg(feature = "unittests")]
rt::forward!(BasicMember<GCed, StrongMemberTag, DijkstraWriteBarrierPolicy> as Swap<GCed, UntracedMemberTag, NoWriteBarrierPolicy>: swap(this: *mut Self, other: *mut BasicMember<GCed, UntracedMemberTag, NoWriteBarrierPolicy>) = <BasicMember<GCed, StrongMemberTag, DijkstraWriteBarrierPolicy>>::swap_g_ced::<UntracedMemberTag, NoWriteBarrierPolicy>);
#[cfg(feature = "unittests")]
rt::forward!(BasicMember<GCed, StrongMemberTag, DijkstraWriteBarrierPolicy> as Swap<GCed, WeakMemberTag, DijkstraWriteBarrierPolicy>: swap(this: *mut Self, other: *mut BasicMember<GCed, WeakMemberTag, DijkstraWriteBarrierPolicy>) = <BasicMember<GCed, StrongMemberTag, DijkstraWriteBarrierPolicy>>::swap_g_ced::<WeakMemberTag, DijkstraWriteBarrierPolicy>);

#[cfg(feature = "unittests")]
impl<T: Copy> Swap<GCed, T, DijkstraWriteBarrierPolicy> for BasicMember<GCed, UntracedMemberTag, NoWriteBarrierPolicy>
where
    BasicMember<GCed, T, DijkstraWriteBarrierPolicy>: Assign<CompressedPointer>,
{
    #[inline(always)]
    unsafe fn swap(this: *mut Self, other: *mut BasicMember<GCed, T, DijkstraWriteBarrierPolicy>) {
        <BasicMember<GCed, UntracedMemberTag, NoWriteBarrierPolicy>>::swap_g_ced::<T, DijkstraWriteBarrierPolicy>(
            this, other,
        )
    }
}

#[cfg(feature = "unittests")]
rt::forward!(BasicMember<GCed, WeakMemberTag, DijkstraWriteBarrierPolicy> as Swap<GCed, StrongMemberTag, DijkstraWriteBarrierPolicy>: swap(this: *mut Self, other: *mut BasicMember<GCed, StrongMemberTag, DijkstraWriteBarrierPolicy>) = <BasicMember<GCed, WeakMemberTag, DijkstraWriteBarrierPolicy>>::swap_g_ced::<StrongMemberTag, DijkstraWriteBarrierPolicy>);
#[cfg(feature = "unittests")]
rt::forward!(BasicMember<GCed, WeakMemberTag, DijkstraWriteBarrierPolicy> as Swap<GCed, UntracedMemberTag, NoWriteBarrierPolicy>: swap(this: *mut Self, other: *mut BasicMember<GCed, UntracedMemberTag, NoWriteBarrierPolicy>) = <BasicMember<GCed, WeakMemberTag, DijkstraWriteBarrierPolicy>>::swap_g_ced::<UntracedMemberTag, NoWriteBarrierPolicy>);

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

pub trait GetRaw: Sized {
    unsafe fn get_raw(this: *const Self) -> *const rt::c_void;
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

pub trait Get<T>: Sized {
    unsafe fn get(this: *const Self) -> T;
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
rt::forward!(BasicMember<GCed, WeakMemberTag, DijkstraWriteBarrierPolicy> as Assign<CompressedPointer>: assign(this: *mut Self, other: CompressedPointer) -> *mut Self = <BasicMember<GCed, WeakMemberTag, DijkstraWriteBarrierPolicy>>::assign_2);
#[cfg(feature = "unittests")]
rt::forward!(BasicMember<GCed, UntracedMemberTag, NoWriteBarrierPolicy> as Assign<CompressedPointer>: assign(this: *mut Self, other: CompressedPointer) -> *mut Self = <BasicMember<GCed, UntracedMemberTag, NoWriteBarrierPolicy>>::assign_g_ced);

pub trait AssigningBarrierWithValue: Sized {
    unsafe fn assigning_barrier(slot: *const rt::c_void, value: *const rt::c_void);
}

impl<T: Copy, WeaknessTag: Copy, WriteBarrierPolicy: Copy, CheckingPolicy: Copy> AssigningWriteBarrier<T>
    for BasicMember<T, WeaknessTag, WriteBarrierPolicy, CheckingPolicy>
where
    WriteBarrierPolicy: AssigningBarrierWithValue,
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
        BasicMember::<T, StrongMemberTag, DijkstraWriteBarrierPolicy, DisabledCheckingPolicy, RawPointer>::assigning_write_barrier_with_value(this, value)
    }
}

pub trait AssigningBarrier<T>: Sized {
    unsafe fn assigning_barrier(slot: *const rt::c_void, storage: T);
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
rt::forward!(*const BasicMember<DerivedGCed, StrongMemberTag, DijkstraWriteBarrierPolicy> as Eq<DerivedMixin, StrongMemberTag, DijkstraWriteBarrierPolicy>: eq(member1: Self, member2: *const BasicMember<DerivedMixin, StrongMemberTag, DijkstraWriteBarrierPolicy>) -> bool = member::eq);

#[cfg(feature = "unittests")]
impl<WeaknessTag2: Copy, WriteBarrierPolicy2: Copy, WeaknessTag1: Copy, WriteBarrierPolicy1: Copy>
    Eq<GCed, WeaknessTag2, WriteBarrierPolicy2> for *const BasicMember<GCed, WeaknessTag1, WriteBarrierPolicy1>
{
    #[inline(always)]
    unsafe fn eq(member1: Self, member2: *const BasicMember<GCed, WeaknessTag2, WriteBarrierPolicy2>) -> bool {
        eq::<WeaknessTag1, WriteBarrierPolicy1, WeaknessTag2, WriteBarrierPolicy2>(member1, member2)
    }
}

pub trait Eq<T2, WeaknessTag2, WriteBarrierPolicy2>: Sized {
    unsafe fn eq(member1: Self, member2: *const BasicMember<T2, WeaknessTag2, WriteBarrierPolicy2>) -> bool;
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

pub trait EqWithA: Sized {
    unsafe fn eq(a: Self, b: Self) -> bool;
}

/// Equality with raw pointers.
#[inline(always)]
pub unsafe fn eq_member<T: Copy, WeaknessTag: Copy, WriteBarrierPolicy: Copy, StorageType: Copy>(
    member: *const BasicMember<T, WeaknessTag, WriteBarrierPolicy, DisabledCheckingPolicy, StorageType>,
    raw: *mut T,
) -> bool
where
    StorageType: EqWithA + NewWithPtr,
{
    // Never allow comparison with erased pointers.
    // Check compressed pointers if types are the same.
    <StorageType as EqWithA>::eq(
        BasicMember::<T, WeaknessTag, WriteBarrierPolicy, DisabledCheckingPolicy, StorageType>::get_raw_storage(member),
        <StorageType as NewWithPtr>::new(raw as *const rt::c_void),
    )
}

#[inline(always)]
pub unsafe fn ne_ptr<T: Copy, WeaknessTag: Copy, WriteBarrierPolicy: Copy>(
    member: *const BasicMember<T, WeaknessTag, WriteBarrierPolicy>,
    raw: *mut T,
) -> bool {
    !eq_member::<T, WeaknessTag, WriteBarrierPolicy, CompressedPointer>(member, raw)
}

pub const SIZE_OF_UNCOMPRESSED_MEMBER: usize = size_of::<BasicMemberDummy>();

pub const SIZEOF_COMPRESSED_MEMBER: usize =
    size_of::<BasicMember<Dummy, StrongMemberTag, DijkstraWriteBarrierPolicy>>();

#[cfg(feature = "libv8.so")]
#[path = "../../embed/include/cppgc/member.rs"]
mod of_library;
#[cfg(feature = "libv8.so")]
pub use of_library::*;
