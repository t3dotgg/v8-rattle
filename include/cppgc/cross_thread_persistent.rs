// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From include/cppgc/cross-thread-persistent.h

use crate::include::cppgc::internal::persistent_node::{CrossThreadPersistentRegion, PersistentNode, PersistentRegionLock};
use crate::include::cppgc::internal::pointer_policies::{KeepLocationPolicy, WeakCrossThreadPersistentPolicy};
use crate::include::cppgc::persistent::PersistentBase;
use crate::include::cppgc::sentinel_pointer::{SENTINEL_POINTER, SentinelPointer};
use crate::include::cppgc::visitor::RootVisitor;
use crate::include::v8_source_location::SourceLocation;
use crate::lib::atomic::{AtomicBaseFalse, MEMORY_ORDER_RELEASE, __cxx_atomic_base_impl};
use crate::lib::memory::NewWithLoc;
use crate::lib::source_location::source_location_impl;
use rt::{Place as _, Ptr, Text as _};
use std::marker::PhantomData;
#[cfg(feature = "unittests")]
use crate::test_::unittests::heap::cppgc::{cross_thread_persistent_unittest, sweeper_unittest};
#[cfg(feature = "unittests")]
use crate::test_::unittests::heap::cppgc::heap_unittest::Cloner;
#[cfg(feature = "unittests")]
use crate::test_::unittests::heap::cppgc::persistent_family_unittest::{Child, DerivedGCed, GCed, Parent};
#[cfg(not(feature = "libv8.so"))]
use crate::include::cppgc::internal::pointer_policies::StrongCrossThreadPersistentPolicy;
#[cfg(not(feature = "libv8.so"))]
use crate::include::cppgc::member::BasicMember;
#[cfg(not(feature = "libv8.so"))]
use crate::lib::atomic::MEMORY_ORDER_ACQUIRE;
#[cfg(not(feature = "libv8.so"))]
use crate::lib::source_location::source_location;

/// Wrapper around PersistentBase that allows accessing poisoned memory when
/// using ASAN. This is needed as the GC of the heap that owns the value
/// of a CTP, may clear it (heap termination, weakness) while the object
/// holding the CTP may be poisoned as itself may be deemed dead.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct CrossThreadPersistentBase {
    pub base: PersistentBase,
}

rt::derives!(CrossThreadPersistentBase, base: PersistentBase);

impl CrossThreadPersistentBase {
    #[inline]
    pub unsafe fn new() -> Self { Self { base: PersistentBase::new() } }

    #[inline]
    pub unsafe fn with_raw(raw: Ptr<rt::c_void>) -> Self { Self { base: PersistentBase::with_raw(raw) } }

    #[inline]
    #[cfg_attr(sanitizer, sanitize(address = "off"))]
    pub unsafe fn get_value_from_gc(&self) -> Ptr<rt::c_void> { self.raw }

    #[inline]
    #[cfg_attr(sanitizer, sanitize(address = "off"))]
    pub unsafe fn get_node_from_gc(&self) -> Ptr<PersistentNode> { self.node }

    #[inline]
    #[cfg_attr(sanitizer, sanitize(address = "off"))]
    pub unsafe fn clear_from_gc(&self) {
        self.m().raw = Ptr::null();
        self.set_node_safe(Ptr::null());
    }

    /// get_node_safe() can be used for a thread-safe is_valid() check in a
    /// double-checked locking pattern. See ~BasicCrossThreadPersistent.
    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn get_node_safe(&self) -> Ptr<PersistentNode> {
        self.node
            .p()
            .cast::<AtomicBaseFalse<Ptr<PersistentNode>, __cxx_atomic_base_impl<Ptr<PersistentNode>>>>()
            .load(MEMORY_ORDER_ACQUIRE)
    }

    /// The GC writes using set_node_safe() while holding the lock.
    #[inline]
    #[cfg_attr(sanitizer, sanitize(address = "off"))]
    pub unsafe fn set_node_safe(&self, value: Ptr<PersistentNode>) {
        // Non-ASAN builds can use atomics. This also covers MSVC which does not
        // have the __atomic_store intrinsic.
        self.node
            .p()
            .cast::<AtomicBaseFalse<Ptr<PersistentNode>, __cxx_atomic_base_impl<Ptr<PersistentNode>>>>()
            .store(value, MEMORY_ORDER_RELEASE);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BasicCrossThreadPersistent<T, WeaknessPolicy> {
    pub base_cross_thread_persistent_base: CrossThreadPersistentBase,
    pub base_location_policy: KeepLocationPolicy,
    pub _of: PhantomData<(T, WeaknessPolicy)>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UnsafeCtorTag<WeaknessPolicy> {
    pub _empty: u8,
    pub _of: PhantomData<WeaknessPolicy>,
}

impl<T: Copy, WeaknessPolicy: Copy> BasicCrossThreadPersistent<T, WeaknessPolicy> {
    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn destroy(&self)
    where
        WeaknessPolicy: GetPersistentRegion,
    {
        //  This implements fast path for destroying empty/sentinel.
        //
        // Simplified version of `AssignUnsafe()` to allow calling without a
        // complete type `T`. Uses double-checked locking with a simple thread-safe
        // check for a valid handle based on a node.
        if !self.p().cast::<CrossThreadPersistentBase>().get_node_safe().is_null() {
            rt::object!(guard = PersistentRegionLock::construct());
            let old_value = self.base_cross_thread_persistent_base.get_value();
            // The fast path check (get_node_safe()) does not acquire the lock. Recheck
            // validity while holding the lock to ensure the reference has not been
            // cleared.
            if Self::is_valid(old_value) {
                let region = <WeaknessPolicy as GetPersistentRegion>::get_persistent_region(old_value);
                region.free_node(self.base_cross_thread_persistent_base.get_node());
                self.base_cross_thread_persistent_base.set_node(Ptr::null());
            }
        }
        // No need to call SetValue() as the handle is not used anymore. This can
        // leave behind stale sentinel values but will always destroy the underlying
        // node.
    }

    #[inline]
    pub unsafe fn new(loc: SourceLocation) -> Self {
        Self {
            base_cross_thread_persistent_base: CrossThreadPersistentBase::new(),
            base_location_policy: KeepLocationPolicy::with_location(loc),
            _of: PhantomData,
        }
    }

    #[inline]
    pub unsafe fn construct_g_ced_2(&self, raw: Ptr<T>, loc: SourceLocation)
    where
        Self: Construct<T>,
    {
        <Self as Construct<T>>::construct(self, raw, loc);
    }

    #[inline]
    pub unsafe fn construct_copy(&self, other: Ptr<Self>, loc: SourceLocation)
    where
        Self: AssignSafe<T>,
    {
        *self.m() = Self::new(loc);
        // Invoke operator=.
        self.assign(other);
    }

    /// Heterogeneous ctor.
    #[inline]
    pub unsafe fn construct_with_other<U: Copy, OtherWeaknessPolicy: Copy>(
        &self,
        other: Ptr<BasicCrossThreadPersistent<U, OtherWeaknessPolicy>>,
        loc: SourceLocation,
    ) where
        Self: Assign<U, OtherWeaknessPolicy>,
    {
        *self.m() = Self::new(loc);
        <Self as Assign<U, OtherWeaknessPolicy>>::assign(self, other);
    }

    #[inline]
    pub unsafe fn construct_move(&self, other: Ptr<Self>)
    where
        Self: AssignSafe<T>,
    {
        *self.p().cast::<CrossThreadPersistentBase>().m() = CrossThreadPersistentBase::new();
        self.m().base_location_policy = KeepLocationPolicy::new();
        // Invoke operator=.
        self.assign_move(other);
    }

    #[inline]
    pub unsafe fn assign(&self, other: Ptr<Self>) -> Ptr<Self>
    where
        Self: AssignSafe<T>,
    {
        rt::object!(guard = PersistentRegionLock::construct());
        <Self as AssignSafe<T>>::assign_safe(self, guard, other.get());
        self.p()
    }

    #[inline]
    pub unsafe fn assign_other<U: Copy>(&self, other: Ptr<BasicCrossThreadPersistent<U, WeaknessPolicy>>) -> Ptr<Self>
    where
        Self: AssignSafe<T>,
    {
        rt::object!(guard = PersistentRegionLock::construct());
        <Self as AssignSafe<T>>::assign_safe(self, guard, other.get().cast());
        self.p()
    }

    #[inline]
    pub unsafe fn assign_move(&self, other: Ptr<Self>) -> Ptr<Self>
    where
        Self: AssignSafe<T>,
    {
        if self.p() == other {
            return self.p();
        }
        self.clear();
        rt::object!(guard = PersistentRegionLock::construct());
        self.m().base_cross_thread_persistent_base.base = other.base_cross_thread_persistent_base.base;
        self.m().base_location_policy = other.base_location_policy;
        if !Self::is_valid(self.base_cross_thread_persistent_base.get_value()) {
            return self.p();
        }
        self.base_cross_thread_persistent_base.get_node().update_owner(self.p().cast());
        other.base_cross_thread_persistent_base.set_value(Ptr::null());
        other.base_cross_thread_persistent_base.set_node(Ptr::null());
        self.p()
    }

    /// Assigns a raw pointer.
    ///
    /// Note: **Not thread-safe.**
    #[inline]
    pub unsafe fn assign_ptr(&self, other: Ptr<T>) -> Ptr<Self>
    where
        Self: AssignUnsafe<T>,
    {
        <Self as AssignUnsafe<T>>::assign_unsafe(self, other);
        self.p()
    }

    /// Returns a pointer to the stored object.
    ///
    /// Note: **Not thread-safe.**
    ///
    /// \returns a pointer to the stored object.
    /// /
    /// CFI cast exemption to allow passing SentinelPointer through T* and support
    /// heterogeneous assignments between different Member and Persistent handles
    /// based on their actual types.
    #[inline]
    pub unsafe fn get(&self) -> Ptr<T> { self.base_cross_thread_persistent_base.get_value().cast() }

    /// Clears the stored object.
    #[inline]
    pub unsafe fn clear(&self)
    where
        Self: AssignSafe<T>,
    {
        rt::object!(guard = PersistentRegionLock::construct());
        <Self as AssignSafe<T>>::assign_safe(self, guard, Ptr::null());
    }

    /// Conversio to boolean.
    ///
    /// Note: **Not thread-safe.**
    ///
    /// \returns true if an actual object has been stored and false otherwise.
    #[inline]
    pub unsafe fn to_bool(&self) -> bool { !self.get().is_null() }

    /// Conversion to object of type T.
    ///
    /// Note: **Not thread-safe.**
    ///
    /// \returns the object.
    #[inline]
    pub unsafe fn to_ptr(&self) -> Ptr<T> { self.get() }

    #[inline]
    pub unsafe fn is_valid(ptr: Ptr<rt::c_void>) -> bool {
        !ptr.is_null() && ptr != SENTINEL_POINTER.to_ptr::<rt::c_void>()
    }

    #[inline]
    pub unsafe fn trace_as_root(root_visitor: Ptr<RootVisitor>, ptr: Ptr<rt::c_void>)
    where
        RootVisitor: Trace<T, WeaknessPolicy>,
    {
        <RootVisitor as Trace<T, WeaknessPolicy>>::trace(&root_visitor, ptr.cast());
    }

    #[inline]
    pub unsafe fn location_from_gc(&self) -> SourceLocation { self.base_location_policy.location_from_gc() }

    /// See Get() for details.
    #[inline]
    pub unsafe fn get_from_gc(&self) -> Ptr<T> {
        self.p().cast::<CrossThreadPersistentBase>().get_value_from_gc().cast()
    }
}

#[cfg(feature = "unittests")]
impl<WeaknessPolicy: Copy> BasicCrossThreadPersistent<GCed, WeaknessPolicy> {
    #[inline]
    pub unsafe fn new_ptrrtcvoid(p1: Ptr<rt::c_void>, loc: SourceLocation) -> Self {
        Self {
            base_cross_thread_persistent_base: CrossThreadPersistentBase::new(),
            base_location_policy: KeepLocationPolicy::with_location(loc),
            _of: PhantomData,
        }
    }

    #[inline]
    pub unsafe fn with_value(s: SentinelPointer, loc: SourceLocation) -> Self {
        Self {
            base_cross_thread_persistent_base: CrossThreadPersistentBase::with_raw(s.to_ptr::<rt::c_void>()),
            base_location_policy: KeepLocationPolicy::with_location(loc),
            _of: PhantomData,
        }
    }

    #[inline]
    pub unsafe fn construct_with_member<MemberBarrierPolicy: Copy, MemberWeaknessTag: Copy>(
        &self,
        member: BasicMember<GCed, MemberBarrierPolicy, MemberWeaknessTag>,
        loc: SourceLocation,
    ) where
        Self: Construct<GCed>,
    {
        <Self as Construct<GCed>>::construct(self, member.get(), loc);
    }

    #[inline]
    pub unsafe fn assign_other_g_ced<OtherWeaknessPolicy: Copy>(
        &self,
        other: Ptr<BasicCrossThreadPersistent<GCed, OtherWeaknessPolicy>>,
    ) -> Ptr<Self>
    where
        Self: AssignSafe<GCed>,
    {
        rt::object!(guard = PersistentRegionLock::construct());
        <Self as AssignSafe<GCed>>::assign_safe(self, guard, other.get());
        self.p()
    }

    /// Assignment from member.
    #[inline]
    pub unsafe fn assign_basic_member<MemberBarrierPolicy: Copy, MemberWeaknessTag: Copy>(
        &self,
        member: BasicMember<GCed, MemberBarrierPolicy, MemberWeaknessTag>,
    ) -> Ptr<Self>
    where
        Self: AssignUnsafe<GCed>,
    {
        self.assign_ptr(member.get())
    }

    /// Assigns a nullptr.
    ///
    /// \returns the handle.
    #[inline]
    pub unsafe fn assign_ptrrtcvoid(&self, p1: Ptr<rt::c_void>) -> Ptr<Self>
    where
        Self: AssignSafe<GCed>,
    {
        self.clear();
        self.p()
    }

    /// Assigns the sentinel pointer.
    ///
    /// \returns the handle.
    #[inline]
    pub unsafe fn assign_sentinel_pointer(&self, s: SentinelPointer) -> Ptr<Self>
    where
        Self: AssignSafe<GCed>,
    {
        rt::object!(guard = PersistentRegionLock::construct());
        <Self as AssignSafe<GCed>>::assign_safe(self, guard, s.to_ptr::<GCed>());
        self.p()
    }

    /// Returns a pointer to the stored object and releases it.
    ///
    /// Note: **Not thread-safe.**
    ///
    /// \returns a pointer to the stored object.
    #[inline]
    pub unsafe fn release(&self) -> Ptr<GCed>
    where
        Self: AssignSafe<GCed>,
    {
        let result = self.get();
        self.clear();
        result
    }
}

#[cfg(feature = "unittests")]
impl<WeaknessPolicy: Copy> BasicCrossThreadPersistent<Parent, WeaknessPolicy> {
    #[inline]
    pub unsafe fn to(&self, ret: Ptr<BasicCrossThreadPersistent<Child, WeaknessPolicy>>)
    where
        BasicCrossThreadPersistent<Child, WeaknessPolicy>: ConstructUnsafeCtorTag<WeaknessPolicy>,
        Parent: ToValue<WeaknessPolicy>,
    {
        rt::object!(guard = PersistentRegionLock::construct());
        <BasicCrossThreadPersistent<Child, WeaknessPolicy> as ConstructUnsafeCtorTag<WeaknessPolicy>>::construct(
            &ret,
            rt::zeroed::<UnsafeCtorTag<WeaknessPolicy>>(),
            self.get().cast(),
            SourceLocation::current(source_location { __ptr: <Parent as ToValue<WeaknessPolicy>>::value().p() }),
        );
    }
}

impl<T: Copy> BasicCrossThreadPersistent<T, WeakCrossThreadPersistentPolicy> {
    #[inline]
    pub unsafe fn clear_from_gc(&self) {
        if Self::is_valid(self.p().cast::<CrossThreadPersistentBase>().get_value_from_gc()) {
            WeakCrossThreadPersistentPolicy::get_persistent_region(
                self.p().cast::<CrossThreadPersistentBase>().get_value_from_gc(),
            )
            .free_node(self.p().cast::<CrossThreadPersistentBase>().get_node_from_gc());
            self.p().cast::<CrossThreadPersistentBase>().clear_from_gc();
        }
    }
}

#[cfg(feature = "unittests")]
impl<T: Copy, WeaknessPolicy: Copy> rt::Destroy for BasicCrossThreadPersistent<T, WeaknessPolicy>
where
    WeaknessPolicy: GetPersistentRegion,
{
    #[inline(always)]
    unsafe fn destroy(this: *mut BasicCrossThreadPersistent<T, WeaknessPolicy>) {
        BasicCrossThreadPersistent::<T, WeaknessPolicy>::destroy(&*this)
    }
}

pub trait GetPersistentRegion: Sized {
    unsafe fn get_persistent_region(object: Ptr<rt::c_void>) -> Ptr<CrossThreadPersistentRegion>;
}

impl<T: Copy, WeaknessPolicy: Copy> NewWithLoc for BasicCrossThreadPersistent<T, WeaknessPolicy> {
    #[inline(always)]
    unsafe fn new(loc: SourceLocation) -> Self { BasicCrossThreadPersistent::<T, WeaknessPolicy>::new(loc) }
}

#[cfg(feature = "unittests")]
rt::forward!(BasicCrossThreadPersistent<GCed, StrongCrossThreadPersistentPolicy> as Construct<GCed>: construct(&self, raw: Ptr<GCed>, loc: SourceLocation) = Self::construct_g_ced);
#[cfg(feature = "unittests")]
rt::forward!(BasicCrossThreadPersistent<GCed, WeakCrossThreadPersistentPolicy> as Construct<GCed>: construct(&self, raw: Ptr<GCed>, loc: SourceLocation) = Self::construct_g_ced);
#[cfg(feature = "unittests")]
rt::forward!(BasicCrossThreadPersistent<cross_thread_persistent_unittest::GCed, WeakCrossThreadPersistentPolicy> as Construct<cross_thread_persistent_unittest::GCed>: construct(&self, raw: Ptr<cross_thread_persistent_unittest::GCed>, loc: SourceLocation) = Self::construct_g_ced);
#[cfg(feature = "unittests")]
rt::forward!(BasicCrossThreadPersistent<Child, StrongCrossThreadPersistentPolicy> as ConstructUnsafeCtorTag<StrongCrossThreadPersistentPolicy>: construct(&self, p1: UnsafeCtorTag<StrongCrossThreadPersistentPolicy>, raw: Ptr<Child>, loc: SourceLocation) = Self::construct_unsafe_ctor_tag);
#[cfg(feature = "unittests")]
rt::forward!(BasicCrossThreadPersistent<Child, WeakCrossThreadPersistentPolicy> as ConstructUnsafeCtorTag<WeakCrossThreadPersistentPolicy>: construct(&self, p1: UnsafeCtorTag<WeakCrossThreadPersistentPolicy>, raw: Ptr<Child>, loc: SourceLocation) = Self::construct_unsafe_ctor_tag);

pub trait Construct<T>: Sized {
    unsafe fn construct(&self, raw: Ptr<T>, loc: SourceLocation);
}

pub trait Assign<U, OtherWeaknessPolicy>: Sized {
    unsafe fn assign(&self, other: Ptr<BasicCrossThreadPersistent<U, OtherWeaknessPolicy>>) -> Ptr<Self>;
}

pub trait AssignSafe<T>: Sized {
    unsafe fn assign_safe(&self, p1: Ptr<PersistentRegionLock>, ptr: Ptr<T>);
}

#[cfg(feature = "unittests")]
impl<T: Copy> Assign<DerivedGCed, T> for BasicCrossThreadPersistent<GCed, T>
where
    Self: AssignSafe<GCed>,
{
    #[inline(always)]
    unsafe fn assign(
        &self,
        other: Ptr<BasicCrossThreadPersistent<DerivedGCed, T>>,
    ) -> Ptr<BasicCrossThreadPersistent<GCed, T>> {
        BasicCrossThreadPersistent::<GCed, T>::assign_other::<DerivedGCed>(self, other)
    }
}

#[cfg(feature = "unittests")]
impl<T: Copy> Assign<Child, T> for BasicCrossThreadPersistent<Parent, T>
where
    Self: AssignSafe<Parent>,
{
    #[inline(always)]
    unsafe fn assign(
        &self,
        other: Ptr<BasicCrossThreadPersistent<Child, T>>,
    ) -> Ptr<BasicCrossThreadPersistent<Parent, T>> {
        BasicCrossThreadPersistent::<Parent, T>::assign_other::<Child>(self, other)
    }
}

#[cfg(feature = "unittests")]
impl<OtherWeaknessPolicy: Copy, WeaknessPolicy: Copy> Assign<GCed, OtherWeaknessPolicy>
    for BasicCrossThreadPersistent<GCed, WeaknessPolicy>
where
    Self: AssignSafe<GCed>,
{
    #[inline(always)]
    unsafe fn assign(
        &self,
        other: Ptr<BasicCrossThreadPersistent<GCed, OtherWeaknessPolicy>>,
    ) -> Ptr<BasicCrossThreadPersistent<GCed, WeaknessPolicy>> {
        BasicCrossThreadPersistent::<GCed, WeaknessPolicy>::assign_other_g_ced::<OtherWeaknessPolicy>(self, other)
    }
}

pub trait AssignUnsafe<T>: Sized {
    unsafe fn assign_unsafe(&self, ptr: Ptr<T>);
}

#[cfg(feature = "unittests")]
pub trait ConstructUnsafeCtorTag<WeaknessPolicy>: Sized {
    unsafe fn construct(&self, p1: UnsafeCtorTag<WeaknessPolicy>, raw: Ptr<Child>, loc: SourceLocation);
}

pub trait ToValue<WeaknessPolicy>: Sized {
    unsafe fn value() -> &'static rt::Const<source_location_impl>;
}

pub trait Trace<T, U>: Sized {
    unsafe fn trace(&self, p: Ptr<BasicCrossThreadPersistent<T, U>>);
}

#[cfg(feature = "unittests")]
rt::forward!(BasicCrossThreadPersistent<Cloner, StrongCrossThreadPersistentPolicy> as AssignUnsafe<Cloner>: assign_unsafe(&self, ptr: Ptr<Cloner>) = Self::assign_unsafe);
#[cfg(feature = "unittests")]
rt::forward!(BasicCrossThreadPersistent<Cloner, WeakCrossThreadPersistentPolicy> as AssignUnsafe<Cloner>: assign_unsafe(&self, ptr: Ptr<Cloner>) = Self::assign_unsafe);
#[cfg(feature = "unittests")]
rt::forward!(BasicCrossThreadPersistent<GCed, StrongCrossThreadPersistentPolicy> as AssignUnsafe<GCed>: assign_unsafe(&self, ptr: Ptr<GCed>) = Self::assign_unsafe);
#[cfg(feature = "unittests")]
rt::forward!(BasicCrossThreadPersistent<GCed, WeakCrossThreadPersistentPolicy> as AssignUnsafe<GCed>: assign_unsafe(&self, ptr: Ptr<GCed>) = Self::assign_unsafe);
#[cfg(feature = "unittests")]
rt::forward!(BasicCrossThreadPersistent<sweeper_unittest::GCed<1>, StrongCrossThreadPersistentPolicy> as AssignUnsafe<sweeper_unittest::GCed<1>>: assign_unsafe(&self, ptr: Ptr<sweeper_unittest::GCed<1>>) = Self::assign_unsafe);
#[cfg(feature = "unittests")]
rt::forward!(BasicCrossThreadPersistent<sweeper_unittest::GCed<1>, WeakCrossThreadPersistentPolicy> as AssignUnsafe<sweeper_unittest::GCed<1>>: assign_unsafe(&self, ptr: Ptr<sweeper_unittest::GCed<1>>) = Self::assign_unsafe);
#[cfg(feature = "unittests")]
rt::forward!(BasicCrossThreadPersistent<GCed, StrongCrossThreadPersistentPolicy> as AssignSafe<GCed>: assign_safe(&self, p1: Ptr<PersistentRegionLock>, ptr: Ptr<GCed>) = Self::assign_safe);
#[cfg(feature = "unittests")]
rt::forward!(BasicCrossThreadPersistent<cross_thread_persistent_unittest::GCed, StrongCrossThreadPersistentPolicy> as AssignSafe<cross_thread_persistent_unittest::GCed>: assign_safe(&self, p1: Ptr<PersistentRegionLock>, ptr: Ptr<cross_thread_persistent_unittest::GCed>) = Self::assign_safe);
#[cfg(feature = "unittests")]
rt::forward!(BasicCrossThreadPersistent<GCed, WeakCrossThreadPersistentPolicy> as AssignSafe<GCed>: assign_safe(&self, p1: Ptr<PersistentRegionLock>, ptr: Ptr<GCed>) = Self::assign_safe);
#[cfg(feature = "unittests")]
rt::forward!(BasicCrossThreadPersistent<cross_thread_persistent_unittest::GCed, WeakCrossThreadPersistentPolicy> as AssignSafe<cross_thread_persistent_unittest::GCed>: assign_safe(&self, p1: Ptr<PersistentRegionLock>, ptr: Ptr<cross_thread_persistent_unittest::GCed>) = Self::assign_safe);
#[cfg(feature = "unittests")]
rt::forward!(BasicCrossThreadPersistent<Parent, StrongCrossThreadPersistentPolicy> as AssignSafe<Parent>: assign_safe(&self, p1: Ptr<PersistentRegionLock>, ptr: Ptr<Parent>) = Self::assign_safe);
#[cfg(feature = "unittests")]
rt::forward!(BasicCrossThreadPersistent<Parent, WeakCrossThreadPersistentPolicy> as AssignSafe<Parent>: assign_safe(&self, p1: Ptr<PersistentRegionLock>, ptr: Ptr<Parent>) = Self::assign_safe);
