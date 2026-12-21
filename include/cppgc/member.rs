// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From include/cppgc/member.h

use crate::include::v8_maybe;
use crate::include::cppgc::internal::member_storage::{CompressedPointer, RawPointer};
use crate::include::cppgc::internal::pointer_policies::{DijkstraWriteBarrierPolicy, DisabledCheckingPolicy};
use crate::include::cppgc::sentinel_pointer::SentinelPointer;
use crate::lib::atomic::{AtomicBaseFalse, MEMORY_ORDER_RELAXED, __cxx_atomic_base_impl};
use crate::opaque::{Dummy, StrongMemberTag, WeakMemberTag};
use rt::{Place as _, Ptr, Text as _};
use std::marker::PhantomData;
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
    pub unsafe fn with_value(value: Ptr<rt::c_void>) -> Self
    where
        StorageType: NewWithPtr,
    {
        Self { raw: <StorageType as NewWithPtr>::new(value) }
    }

    #[inline(always)]
    pub unsafe fn get_raw_slot(&self) -> Ptr<Ptr<rt::c_void>> { self.p().cast() }

    #[inline(always)]
    pub unsafe fn get_raw_storage(&self) -> StorageType { self.raw }

    #[inline(always)]
    pub unsafe fn set_raw_storage_atomic(&self, other: StorageType) {
        self.raw
            .p()
            .cast::<AtomicBaseFalse<StorageType, __cxx_atomic_base_impl<StorageType>>>()
            .store(other, MEMORY_ORDER_RELAXED);
    }
}

impl MemberBase<CompressedPointer> {
    #[inline(always)]
    pub unsafe fn get_raw(&self) -> Ptr<rt::c_void> { self.raw.load() }

    #[inline(always)]
    pub unsafe fn get_raw_atomic(&self) -> Ptr<rt::c_void> { self.raw.load_atomic() }

    #[inline(always)]
    pub unsafe fn is_cleared(&self) -> bool { self.raw.is_cleared() }
}

pub trait New: Sized {
    unsafe fn new() -> Self;
}

pub trait NewWithPtr: Sized {
    unsafe fn new(ptr: Ptr<rt::c_void>) -> Self;
}

rt::forward!(MemberBase<CompressedPointer> as GetRaw: get_raw(&self) -> Ptr<rt::c_void> = Self::get_raw);
#[cfg(feature = "unittests")]
rt::forward!(MemberBase<RawPointer> as GetRaw: get_raw(&self) -> Ptr<rt::c_void> = Self::get_raw);
rt::forward!(MemberBase<CompressedPointer> as GetRawAtomic: get_raw_atomic(&self) -> Ptr<rt::c_void> = Self::get_raw_atomic);
#[cfg(feature = "unittests")]
rt::forward!(MemberBase<RawPointer> as GetRawAtomic: get_raw_atomic(&self) -> Ptr<rt::c_void> = Self::get_raw_atomic);
#[cfg(feature = "tests")]
rt::forward!(MemberBase<CompressedPointer> as SetRawAtomic: set_raw_atomic(&self, value: Ptr<rt::c_void>) = Self::set_raw_atomic);
#[cfg(feature = "unittests")]
rt::forward!(MemberBase<RawPointer> as SetRawAtomic: set_raw_atomic(&self, value: Ptr<rt::c_void>) = Self::set_raw_atomic);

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
    pub _of: PhantomData<(T, WeaknessTag, WriteBarrierPolicy, CheckingPolicy)>,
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
        Self { base: MemberBase::<StorageType>::new(), _of: PhantomData }
    }
}

impl<T: Copy, WeaknessTag: Copy, WriteBarrierPolicy: Copy, StorageType: Copy>
    BasicMember<T, WeaknessTag, WriteBarrierPolicy, DisabledCheckingPolicy, StorageType>
{
    /// NOLINT
    #[inline(always)]
    pub unsafe fn from_ptrrtcvoid(p1: Ptr<rt::c_void>) -> Self
    where
        StorageType: New,
    {
        Self { base: MemberBase::<StorageType>::new(), _of: PhantomData }
    }

    #[inline(always)]
    pub unsafe fn construct(&self, raw: Ptr<T>)
    where
        StorageType: NewWithPtr,
    {
        *self.p().cast::<MemberBase<StorageType>>().m() = MemberBase::<StorageType>::with_value(raw.cast());
        // NOLINT
    }

    /// Copy assignment.
    #[inline(always)]
    pub unsafe fn assign(&self, other: Ptr<Self>) -> Ptr<Self>
    where
        Self: Assign<StorageType>,
    {
        <Self as Assign<StorageType>>::assign(self, other.get_raw_storage())
    }

    #[inline(always)]
    pub unsafe fn assign_ptr(&self, other: Ptr<T>) -> Ptr<Self>
    where
        MemberBase<StorageType>: SetRawAtomic,
        Self: AssigningWriteBarrier<T>,
    {
        <MemberBase<StorageType> as SetRawAtomic>::set_raw_atomic(
            &self.p().cast::<MemberBase<StorageType>>(),
            other.cast(),
        );
        <Self as AssigningWriteBarrier<T>>::assigning_write_barrier(self, other);
        self.p()
    }

    #[inline(always)]
    pub unsafe fn assign_ptrrtcvoid(&self, p1: Ptr<rt::c_void>) -> Ptr<Self>
    where
        StorageType: New,
    {
        self.clear();
        self.p()
    }

    #[inline(always)]
    pub unsafe fn to_ptr(&self) -> Ptr<T>
    where
        MemberBase<StorageType>: GetRaw,
    {
        self.get()
    }

    #[inline(always)]
    pub unsafe fn arrow(&self) -> Ptr<T>
    where
        MemberBase<StorageType>: GetRaw,
    {
        self.get()
    }

    /// CFI cast exemption to allow passing SentinelPointer through T* and support
    /// heterogeneous assignments between different Member and Persistent handles
    /// based on their actual types.
    #[inline(always)]
    pub unsafe fn get(&self) -> Ptr<T>
    where
        MemberBase<StorageType>: GetRaw,
    {
        // Executed by the mutator, hence non atomic load.
        //
        // The const_cast below removes the constness from MemberBase storage. The
        // following static_cast re-adds any constness if specified through the
        // user-visible template parameter T.
        <MemberBase<StorageType> as GetRaw>::get_raw(&self.p().cast::<MemberBase<StorageType>>()).cast()
    }

    #[inline(always)]
    pub unsafe fn clear(&self)
    where
        StorageType: New,
    {
        self.p().cast::<MemberBase<StorageType>>().set_raw_storage_atomic(<StorageType as New>::new());
    }

    #[inline(always)]
    pub unsafe fn get_raw_storage(&self) -> StorageType { self.p().cast::<MemberBase<StorageType>>().get_raw_storage() }

    #[inline(always)]
    pub unsafe fn assign_2(&self, other: StorageType) -> Ptr<Self>
    where
        WriteBarrierPolicy: AssigningBarrier<StorageType>,
    {
        self.p().cast::<MemberBase<StorageType>>().set_raw_storage_atomic(other);
        self.assigning_write_barrier();
        self.p()
    }

    #[inline(always)]
    pub unsafe fn assigning_write_barrier(&self)
    where
        WriteBarrierPolicy: AssigningBarrier<StorageType>,
    {
        <WriteBarrierPolicy as AssigningBarrier<StorageType>>::assigning_barrier(
            self.p().cast::<MemberBase<StorageType>>().get_raw_slot().cast(),
            self.p().cast::<MemberBase<StorageType>>().get_raw_storage(),
        );
    }
}

#[cfg(feature = "unittests")]
impl<WeaknessTag: Copy, WriteBarrierPolicy: Copy> BasicMember<GCed, WeaknessTag, WriteBarrierPolicy> {
    #[inline(always)]
    pub unsafe fn construct_ptrrtcvoid(&self, p1: Ptr<rt::c_void>, atomic: MemberBaseAtomicInitializerTag) {
        self.p().cast::<MemberBase<CompressedPointer>>().construct(Ptr::null(), atomic);
    }

    #[inline(always)]
    pub unsafe fn construct_with_value(&self, s: SentinelPointer, atomic: MemberBaseAtomicInitializerTag) {
        self.p().cast::<MemberBase<CompressedPointer>>().construct(s.to_ptr::<rt::c_void>(), atomic);
    }

    #[inline(always)]
    pub unsafe fn construct_g_ced(&self, raw: Ptr<GCed>, atomic: MemberBaseAtomicInitializerTag) {
        self.p().cast::<MemberBase<CompressedPointer>>().construct(raw.cast(), atomic);
    }

    #[inline(always)]
    pub unsafe fn construct_g_ced_mut(&self, raw: Ptr<GCed>, atomic: MemberBaseAtomicInitializerTag) {
        self.construct_g_ced(raw, atomic);
    }

    /// Heterogeneous copy constructors. When the source pointer have a different
    /// type, perform a compress-decompress round, because the source pointer may
    /// need to be adjusted.
    #[inline(always)]
    pub unsafe fn construct_from_g_ced_copy<OtherBarrierPolicy: Copy, OtherWeaknessTag: Copy>(
        &self,
        other: Ptr<BasicMember<GCed, OtherWeaknessTag, OtherBarrierPolicy>>,
    ) {
        self.construct_from_compressed_pointer(other.get_raw_storage());
    }

    #[inline(always)]
    pub unsafe fn construct_from_derived_g_ced_copy<OtherBarrierPolicy: Copy, OtherWeaknessTag: Copy>(
        &self,
        other: Ptr<BasicMember<DerivedGCed, OtherWeaknessTag, OtherBarrierPolicy>>,
    ) {
        self.construct(other.get().cast());
    }

    /// Move ctor.
    #[inline(always)]
    pub unsafe fn construct_move(&self, other: Ptr<Self>) {
        self.construct_from_compressed_pointer(other.get_raw_storage());
        other.clear();
    }

    /// Heterogeneous move constructors. When the source pointer have a different
    /// type, perform a compress-decompress round, because the source pointer may
    /// need to be adjusted.
    #[inline(always)]
    pub unsafe fn construct_from_g_ced_2<OtherBarrierPolicy: Copy, OtherWeaknessTag: Copy>(
        &self,
        other: Ptr<BasicMember<GCed, OtherWeaknessTag, OtherBarrierPolicy>>,
    ) {
        self.construct_from_compressed_pointer(other.get_raw_storage());
        other.clear();
    }

    /// Construction from Persistent.
    #[inline(always)]
    pub unsafe fn construct_from_basic_persistent<PersistentWeaknessPolicy: Copy>(
        &self,
        p: Ptr<BasicPersistent<DerivedGCed, PersistentWeaknessPolicy>>,
    ) {
        self.construct(p.get().cast());
    }

    #[inline(always)]
    pub unsafe fn construct_from_basic_persistent_g_ced<PersistentWeaknessPolicy: Copy>(
        &self,
        p: Ptr<BasicPersistent<GCed, PersistentWeaknessPolicy>>,
    ) {
        self.construct(p.get());
    }

    /// Heterogeneous copy assignment. When the source pointer have a different
    /// type, perform a compress-decompress round, because the source pointer may
    /// need to be adjusted.
    #[inline(always)]
    pub unsafe fn assign_basic_member_copy_derived_g_ced<OtherWeaknessTag: Copy, OtherBarrierPolicy: Copy>(
        &self,
        other: Ptr<BasicMember<DerivedGCed, OtherWeaknessTag, OtherBarrierPolicy>>,
    ) -> Ptr<Self>
    where
        Self: AssignTreeNode<GCed>,
    {
        <Self as AssignTreeNode<GCed>>::assign(self, other.get().cast())
    }

    #[inline(always)]
    pub unsafe fn assign_basic_member_copy<OtherWeaknessTag: Copy, OtherBarrierPolicy: Copy>(
        &self,
        other: Ptr<BasicMember<GCed, OtherWeaknessTag, OtherBarrierPolicy>>,
    ) -> Ptr<Self>
    where
        Self: Assign<CompressedPointer>,
    {
        <Self as Assign<CompressedPointer>>::assign(self, other.get_raw_storage())
    }

    /// Heterogeneous move assignment. When the source pointer have a different
    /// type, perform a compress-decompress round, because the source pointer may
    /// need to be adjusted.
    #[inline(always)]
    pub unsafe fn assign_basic_member<OtherWeaknessTag: Copy, OtherBarrierPolicy: Copy>(
        &self,
        other: Ptr<BasicMember<GCed, OtherWeaknessTag, OtherBarrierPolicy>>,
    ) -> Ptr<Self>
    where
        Self: Assign<CompressedPointer>,
    {
        <Self as Assign<CompressedPointer>>::assign(self, other.get_raw_storage());
        other.clear();
        self.p()
    }

    /// Assignment from Persistent.
    #[inline(always)]
    pub unsafe fn assign_basic_persistent<PersistentWeaknessPolicy: Copy>(
        &self,
        other: Ptr<BasicPersistent<DerivedGCed, PersistentWeaknessPolicy>>,
    ) -> Ptr<Self>
    where
        Self: AssignTreeNode<GCed>,
    {
        <Self as AssignTreeNode<GCed>>::assign(self, other.get().cast())
    }

    #[inline(always)]
    pub unsafe fn assign_basic_persistent_g_ced<PersistentWeaknessPolicy: Copy>(
        &self,
        other: Ptr<BasicPersistent<GCed, PersistentWeaknessPolicy>>,
    ) -> Ptr<Self>
    where
        Self: AssignTreeNode<GCed>,
    {
        <Self as AssignTreeNode<GCed>>::assign(self, other.get())
    }

    #[inline(always)]
    pub unsafe fn swap_g_ced<OtherWeaknessTag: Copy, OtherBarrierPolicy: Copy>(
        &self,
        other: Ptr<BasicMember<GCed, OtherWeaknessTag, OtherBarrierPolicy>>,
    ) where
        Self: Assign<CompressedPointer>,
        BasicMember<GCed, OtherWeaknessTag, OtherBarrierPolicy>: Assign<CompressedPointer>,
    {
        let tmp = self.get_raw_storage();
        self.assign_basic_member_copy::<OtherWeaknessTag, OtherBarrierPolicy>(other);
        <BasicMember<GCed, OtherWeaknessTag, OtherBarrierPolicy> as Assign<CompressedPointer>>::assign(&other, tmp);
    }

    #[inline(always)]
    pub unsafe fn release(&self) -> Ptr<GCed> {
        let result = self.get();
        self.clear();
        result
    }
}

impl<T: Copy, WeaknessTag: Copy, WriteBarrierPolicy: Copy> BasicMember<T, WeaknessTag, WriteBarrierPolicy> {
    /// Copy ctor.
    #[cfg(feature = "unittests")]
    #[inline(always)]
    pub unsafe fn construct_copy(&self, other: Ptr<Self>) {
        self.construct_from_compressed_pointer(other.get_raw_storage());
    }

    /// Move assignment.
    #[inline(always)]
    pub unsafe fn assign_move(&self, other: Ptr<Self>) -> Ptr<Self>
    where
        Self: Assign<CompressedPointer>,
    {
        <Self as Assign<CompressedPointer>>::assign(self, other.get_raw_storage());
        other.clear();
        self.p()
    }

    #[inline(always)]
    pub unsafe fn swap(&self, other: Ptr<Self>)
    where
        Self: Assign<CompressedPointer>,
    {
        let tmp = self.get_raw_storage();
        self.assign(other);
        <Self as Assign<CompressedPointer>>::assign(&other, tmp);
    }

    #[inline(always)]
    pub unsafe fn to_bool(&self) -> bool { !self.p().cast::<MemberBase<CompressedPointer>>().is_cleared() }

    #[cfg(feature = "unittests")]
    #[inline(always)]
    pub unsafe fn construct_from_compressed_pointer(&self, raw: CompressedPointer) {
        *self.p().cast::<MemberBase<CompressedPointer>>().m() = MemberBase::<CompressedPointer>::with_raw(raw);
    }
}

#[cfg(not(feature = "libv8.so"))]
impl<T: Copy, WriteBarrierPolicy: Copy> BasicMember<T, StrongMemberTag, WriteBarrierPolicy> {
    #[cfg(feature = "unittests")]
    #[inline(always)]
    pub unsafe fn assign_sentinel_pointer(&self, s: SentinelPointer) -> Ptr<Self> {
        self.p().cast::<MemberBase<CompressedPointer>>().set_raw_atomic(s.to_ptr::<rt::c_void>());
        self.p()
    }
}

impl<T: Copy, StorageType: Copy>
    BasicMember<T, StrongMemberTag, DijkstraWriteBarrierPolicy, DisabledCheckingPolicy, StorageType>
{
    #[inline(always)]
    pub unsafe fn get_slot_for_testing(&self) -> Ptr<Ptr<T>> {
        self.p().cast::<MemberBase<StorageType>>().get_raw_slot().cast()
    }
}

impl<T: Copy, WeaknessTag: Copy, StorageType: Copy>
    BasicMember<T, WeaknessTag, DijkstraWriteBarrierPolicy, DisabledCheckingPolicy, StorageType>
{
    #[inline(always)]
    pub unsafe fn get_raw_atomic(&self) -> Ptr<rt::c_void>
    where
        MemberBase<StorageType>: GetRawAtomic,
    {
        <MemberBase<StorageType> as GetRawAtomic>::get_raw_atomic(&self.p().cast::<MemberBase<StorageType>>())
    }

    #[inline(always)]
    pub unsafe fn get_atomic(&self) -> Ptr<T>
    where
        MemberBase<StorageType>: GetRawAtomic,
    {
        self.get_raw_atomic().cast()
    }
}

impl<T: Copy, WeaknessTag: Copy, WriteBarrierPolicy: Copy, CheckingPolicy: Copy>
    BasicMember<T, WeaknessTag, WriteBarrierPolicy, CheckingPolicy>
{
    #[inline(always)]
    pub unsafe fn assigning_write_barrier_with_value(&self, value: Ptr<T>)
    where
        WriteBarrierPolicy: AssigningBarrierWithValue,
    {
        <WriteBarrierPolicy as AssigningBarrierWithValue>::assigning_barrier(
            self.p().cast::<MemberBase<CompressedPointer>>().get_raw_slot().cast(),
            value.cast(),
        );
    }
}

#[cfg(not(feature = "libv8.so"))]
impl<T: Copy> BasicMember<T, StrongMemberTag, DijkstraWriteBarrierPolicy, DisabledCheckingPolicy, RawPointer> {
    #[cfg(feature = "unittests")]
    #[inline(always)]
    pub unsafe fn assigning_write_barrier_with_value(&self, value: Ptr<T>) {
        DijkstraWriteBarrierPolicy::assigning_barrier_uncompressed(
            self.p().cast::<MemberBase<RawPointer>>().get_raw_slot().cast(),
            value.cast(),
        );
    }
}

impl<T: Copy> BasicMember<T, WeakMemberTag, DijkstraWriteBarrierPolicy> {
    #[cfg(feature = "unittests")]
    #[inline(always)]
    pub unsafe fn clear_from_gc(&self) { self.p().cast::<MemberBase<CompressedPointer>>().clear_from_gc(); }

    #[inline(always)]
    pub unsafe fn get_from_gc(&self) -> Ptr<T> { self.get() }
}

rt::leads!([T: Copy, WeaknessTag: Copy, WriteBarrierPolicy: Copy, StorageType: Copy] BasicMember<T, WeaknessTag, WriteBarrierPolicy, DisabledCheckingPolicy, StorageType> => T, |this| this.arrow(), where MemberBase<StorageType>: GetRaw);

impl<T: Copy, WeaknessTag: Copy, WriteBarrierPolicy: Copy, CheckingPolicy: Copy, StorageType: Copy> v8_maybe::New
    for BasicMember<T, WeaknessTag, WriteBarrierPolicy, CheckingPolicy, StorageType>
where
    StorageType: New,
{
    #[inline(always)]
    unsafe fn new() -> Self { BasicMember::<T, WeaknessTag, WriteBarrierPolicy, CheckingPolicy, StorageType>::new() }
}

pub trait Assign<StorageType>: Sized {
    unsafe fn assign(&self, other: StorageType) -> Ptr<Self>;
}

pub trait AssignTreeNode<T>: Sized {
    unsafe fn assign(&self, other: Ptr<T>) -> Ptr<Self>;
}

pub trait SetRawAtomic: Sized {
    unsafe fn set_raw_atomic(&self, value: Ptr<rt::c_void>);
}

pub trait AssigningWriteBarrier<T>: Sized {
    unsafe fn assigning_write_barrier(&self, value: Ptr<T>);
}

impl<T: Copy, U: Copy, V: Copy> AssignTreeNode<T> for BasicMember<T, StrongMemberTag, U, DisabledCheckingPolicy, V>
where
    MemberBase<V>: SetRawAtomic,
    Self: AssigningWriteBarrier<T>,
{
    #[inline(always)]
    unsafe fn assign(&self, other: Ptr<T>) -> Ptr<BasicMember<T, StrongMemberTag, U, DisabledCheckingPolicy, V>> {
        BasicMember::<T, StrongMemberTag, U, DisabledCheckingPolicy, V>::assign_ptr(self, other)
    }
}

#[cfg(feature = "unittests")]
impl<T: Copy> AssignTreeNode<T> for BasicMember<T, WeakMemberTag, DijkstraWriteBarrierPolicy> {
    #[inline(always)]
    unsafe fn assign(&self, other: Ptr<T>) -> Ptr<BasicMember<T, WeakMemberTag, DijkstraWriteBarrierPolicy>> {
        <BasicMember<T, WeakMemberTag, DijkstraWriteBarrierPolicy>>::assign_ptr(self, other)
    }
}

#[cfg(feature = "unittests")]
rt::forward!(BasicMember<GCed, UntracedMemberTag, NoWriteBarrierPolicy> as AssignTreeNode<GCed>: assign(&self, other: Ptr<GCed>) -> Ptr<BasicMember<GCed, UntracedMemberTag, NoWriteBarrierPolicy>> = Self::assign_ptr_g_ced);

#[cfg(feature = "unittests")]
impl<T: Copy> Swap<GCed, StrongMemberTag, T> for BasicMember<GCed, StrongMemberTag, T>
where
    T: AssigningBarrier<CompressedPointer>,
{
    #[inline(always)]
    unsafe fn swap(&self, other: Ptr<BasicMember<GCed, StrongMemberTag, T>>) {
        <BasicMember<GCed, StrongMemberTag, T>>::swap(self, other)
    }
}

#[cfg(feature = "unittests")]
rt::forward!(BasicMember<GCed, UntracedMemberTag, NoWriteBarrierPolicy> as Swap<GCed, UntracedMemberTag, NoWriteBarrierPolicy>: swap(&self, other: Ptr<BasicMember<GCed, UntracedMemberTag, NoWriteBarrierPolicy>>) = <BasicMember<GCed, UntracedMemberTag, NoWriteBarrierPolicy>>::swap);
#[cfg(feature = "unittests")]
rt::forward!(BasicMember<GCed, WeakMemberTag, DijkstraWriteBarrierPolicy> as Swap<GCed, WeakMemberTag, DijkstraWriteBarrierPolicy>: swap(&self, other: Ptr<BasicMember<GCed, WeakMemberTag, DijkstraWriteBarrierPolicy>>) = <BasicMember<GCed, WeakMemberTag, DijkstraWriteBarrierPolicy>>::swap);
#[cfg(feature = "unittests")]
rt::forward!(BasicMember<WeakTableBacking, StrongMemberTag, DijkstraWriteBarrierPolicy> as Swap<WeakTableBacking, StrongMemberTag, DijkstraWriteBarrierPolicy>: swap(&self, other: Ptr<BasicMember<WeakTableBacking, StrongMemberTag, DijkstraWriteBarrierPolicy>>) = <BasicMember<WeakTableBacking, StrongMemberTag, DijkstraWriteBarrierPolicy>>::swap);
#[cfg(feature = "unittests")]
rt::forward!(BasicMember<GCed, StrongMemberTag, DijkstraWriteBarrierPolicy> as Swap<GCed, UntracedMemberTag, NoWriteBarrierPolicy>: swap(&self, other: Ptr<BasicMember<GCed, UntracedMemberTag, NoWriteBarrierPolicy>>) = <BasicMember<GCed, StrongMemberTag, DijkstraWriteBarrierPolicy>>::swap_g_ced::<UntracedMemberTag, NoWriteBarrierPolicy>);
#[cfg(feature = "unittests")]
rt::forward!(BasicMember<GCed, StrongMemberTag, DijkstraWriteBarrierPolicy> as Swap<GCed, WeakMemberTag, DijkstraWriteBarrierPolicy>: swap(&self, other: Ptr<BasicMember<GCed, WeakMemberTag, DijkstraWriteBarrierPolicy>>) = <BasicMember<GCed, StrongMemberTag, DijkstraWriteBarrierPolicy>>::swap_g_ced::<WeakMemberTag, DijkstraWriteBarrierPolicy>);

#[cfg(feature = "unittests")]
impl<T: Copy> Swap<GCed, T, DijkstraWriteBarrierPolicy> for BasicMember<GCed, UntracedMemberTag, NoWriteBarrierPolicy>
where
    BasicMember<GCed, T, DijkstraWriteBarrierPolicy>: Assign<CompressedPointer>,
{
    #[inline(always)]
    unsafe fn swap(&self, other: Ptr<BasicMember<GCed, T, DijkstraWriteBarrierPolicy>>) {
        <BasicMember<GCed, UntracedMemberTag, NoWriteBarrierPolicy>>::swap_g_ced::<T, DijkstraWriteBarrierPolicy>(
            self, other,
        )
    }
}

#[cfg(feature = "unittests")]
rt::forward!(BasicMember<GCed, WeakMemberTag, DijkstraWriteBarrierPolicy> as Swap<GCed, StrongMemberTag, DijkstraWriteBarrierPolicy>: swap(&self, other: Ptr<BasicMember<GCed, StrongMemberTag, DijkstraWriteBarrierPolicy>>) = <BasicMember<GCed, WeakMemberTag, DijkstraWriteBarrierPolicy>>::swap_g_ced::<StrongMemberTag, DijkstraWriteBarrierPolicy>);
#[cfg(feature = "unittests")]
rt::forward!(BasicMember<GCed, WeakMemberTag, DijkstraWriteBarrierPolicy> as Swap<GCed, UntracedMemberTag, NoWriteBarrierPolicy>: swap(&self, other: Ptr<BasicMember<GCed, UntracedMemberTag, NoWriteBarrierPolicy>>) = <BasicMember<GCed, WeakMemberTag, DijkstraWriteBarrierPolicy>>::swap_g_ced::<UntracedMemberTag, NoWriteBarrierPolicy>);

pub trait GetRaw: Sized {
    unsafe fn get_raw(&self) -> Ptr<rt::c_void>;
}

impl<T: Copy, U: Copy, V: Copy> Assign<T> for BasicMember<U, StrongMemberTag, V, DisabledCheckingPolicy, T>
where
    V: AssigningBarrier<T>,
{
    #[inline(always)]
    unsafe fn assign(&self, other: T) -> Ptr<BasicMember<U, StrongMemberTag, V, DisabledCheckingPolicy, T>> {
        BasicMember::<U, StrongMemberTag, V, DisabledCheckingPolicy, T>::assign_2(self, other)
    }
}

#[cfg(feature = "unittests")]
rt::forward!(BasicMember<GCed, WeakMemberTag, DijkstraWriteBarrierPolicy> as Assign<CompressedPointer>: assign(&self, other: CompressedPointer) -> Ptr<BasicMember<GCed, WeakMemberTag, DijkstraWriteBarrierPolicy>> = <BasicMember<GCed, WeakMemberTag, DijkstraWriteBarrierPolicy>>::assign_2);
#[cfg(feature = "unittests")]
rt::forward!(BasicMember<GCed, UntracedMemberTag, NoWriteBarrierPolicy> as Assign<CompressedPointer>: assign(&self, other: CompressedPointer) -> Ptr<BasicMember<GCed, UntracedMemberTag, NoWriteBarrierPolicy>> = Self::assign_g_ced);

pub trait GetRawAtomic: Sized {
    unsafe fn get_raw_atomic(&self) -> Ptr<rt::c_void>;
}

pub trait AssigningBarrierWithValue: Sized {
    unsafe fn assigning_barrier(slot: Ptr<rt::c_void>, value: Ptr<rt::c_void>);
}

impl<T: Copy, WeaknessTag: Copy, WriteBarrierPolicy: Copy, CheckingPolicy: Copy> AssigningWriteBarrier<T>
    for BasicMember<T, WeaknessTag, WriteBarrierPolicy, CheckingPolicy>
where
    WriteBarrierPolicy: AssigningBarrierWithValue,
{
    #[inline(always)]
    unsafe fn assigning_write_barrier(&self, value: Ptr<T>) {
        <BasicMember<T, WeaknessTag, WriteBarrierPolicy, CheckingPolicy>>::assigning_write_barrier_with_value(
            self, value,
        )
    }
}

#[cfg(feature = "unittests")]
impl<T: Copy> AssigningWriteBarrier<T>
    for BasicMember<T, StrongMemberTag, DijkstraWriteBarrierPolicy, DisabledCheckingPolicy, RawPointer>
{
    #[inline(always)]
    unsafe fn assigning_write_barrier(&self, value: Ptr<T>) {
        BasicMember::<T, StrongMemberTag, DijkstraWriteBarrierPolicy, DisabledCheckingPolicy, RawPointer>::assigning_write_barrier_with_value(self, value)
    }
}

pub trait AssigningBarrier<T>: Sized {
    unsafe fn assigning_barrier(slot: Ptr<rt::c_void>, storage: T);
}

/// Member equality operators.
#[cfg(feature = "unittests")]
#[inline(always)]
pub unsafe fn eq<WeaknessTag1: Copy, WriteBarrierPolicy1: Copy, WeaknessTag2: Copy, WriteBarrierPolicy2: Copy>(
    member1: Ptr<BasicMember<GCed, WeaknessTag1, WriteBarrierPolicy1>>,
    member2: Ptr<BasicMember<GCed, WeaknessTag2, WriteBarrierPolicy2>>,
) -> bool {
    // Check compressed pointers if types are the same.
    member_storage::eq(member1.get_raw_storage(), member2.get_raw_storage())
}

#[cfg(feature = "unittests")]
rt::forward!(Ptr<BasicMember<DerivedGCed, StrongMemberTag, DijkstraWriteBarrierPolicy>> as Eq<DerivedMixin, StrongMemberTag, DijkstraWriteBarrierPolicy>: eq(member1: Self, member2: Ptr<BasicMember<DerivedMixin, StrongMemberTag, DijkstraWriteBarrierPolicy>>) -> bool = member::eq);

#[cfg(feature = "unittests")]
impl<WeaknessTag2: Copy, WriteBarrierPolicy2: Copy, WeaknessTag1: Copy, WriteBarrierPolicy1: Copy>
    Eq<GCed, WeaknessTag2, WriteBarrierPolicy2> for Ptr<BasicMember<GCed, WeaknessTag1, WriteBarrierPolicy1>>
{
    #[inline(always)]
    unsafe fn eq(member1: Self, member2: Ptr<BasicMember<GCed, WeaknessTag2, WriteBarrierPolicy2>>) -> bool {
        eq::<WeaknessTag1, WriteBarrierPolicy1, WeaknessTag2, WriteBarrierPolicy2>(member1, member2)
    }
}

pub trait Eq<T2, WeaknessTag2, WriteBarrierPolicy2>: Sized {
    unsafe fn eq(member1: Self, member2: Ptr<BasicMember<T2, WeaknessTag2, WriteBarrierPolicy2>>) -> bool;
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
    member1: Ptr<BasicMember<T1, WeaknessTag1, WriteBarrierPolicy1>>,
    member2: Ptr<BasicMember<T2, WeaknessTag2, WriteBarrierPolicy2>>,
) -> bool
where
    Ptr<BasicMember<T1, WeaknessTag1, WriteBarrierPolicy1>>: Eq<T2, WeaknessTag2, WriteBarrierPolicy2>,
{
    !<Ptr<BasicMember<T1, WeaknessTag1, WriteBarrierPolicy1>> as Eq<T2, WeaknessTag2, WriteBarrierPolicy2>>::eq(
        member1, member2,
    )
}

pub trait EqWithValue: Sized {
    unsafe fn eq(a: Self, b: Self) -> bool;
}

/// Equality with raw pointers.
#[inline(always)]
pub unsafe fn eq_member<T: Copy, WeaknessTag: Copy, WriteBarrierPolicy: Copy, StorageType: Copy>(
    member: Ptr<BasicMember<T, WeaknessTag, WriteBarrierPolicy, DisabledCheckingPolicy, StorageType>>,
    raw: Ptr<T>,
) -> bool
where
    StorageType: EqWithValue + NewWithPtr,
{
    // Never allow comparison with erased pointers.
    // Check compressed pointers if types are the same.
    <StorageType as EqWithValue>::eq(member.get_raw_storage(), <StorageType as NewWithPtr>::new(raw.cast()))
}

#[inline(always)]
pub unsafe fn ne_ptr<T: Copy, WeaknessTag: Copy, WriteBarrierPolicy: Copy>(
    member: Ptr<BasicMember<T, WeaknessTag, WriteBarrierPolicy>>,
    raw: Ptr<T>,
) -> bool {
    !eq_member(member, raw)
}

pub const SIZE_OF_UNCOMPRESSED_MEMBER: usize = size_of::<BasicMemberDummy>();

pub const SIZEOF_COMPRESSED_MEMBER: usize =
    size_of::<BasicMember<Dummy, StrongMemberTag, DijkstraWriteBarrierPolicy>>();
