// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From include/cppgc/cross-thread-persistent.h

use crate::include::cppgc::internal::persistent_node::{CrossThreadPersistentRegion, PersistentNode, PersistentRegionLock};
use crate::include::cppgc::internal::pointer_policies::{KeepLocationPolicy, WeakCrossThreadPersistentPolicy};
use crate::include::cppgc::persistent::PersistentBase;
use crate::include::cppgc::sentinel_pointer::{SENTINEL_POINTER, SentinelPointer};
use crate::include::cppgc::visitor::GetFromGc;
use crate::include::v8_source_location::SourceLocation;
use crate::lib::atomic::{MEMORY_ORDER_RELEASE, __atomic_base, __cxx_atomic_base_impl};
use crate::lib::memory::NewWithLoc;
use crate::lib::source_location::source_location_impl;
use crate::src::heap::cppgc_internal::persistent_node::ClearFromGc;
use crate::src::heap::memory_pool::ConstructMove;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::ToBool;
#[cfg(feature = "unittests")]
use crate::lib::memory::ConstructCopyWithOther;
#[cfg(feature = "unittests")]
use crate::test_::unittests::heap::cppgc::{cross_thread_persistent_unittest, sweeper_unittest};
#[cfg(feature = "unittests")]
use crate::test_::unittests::heap::cppgc::heap_unittest::Cloner;
#[cfg(feature = "unittests")]
use crate::test_::unittests::heap::cppgc::persistent_family_unittest::{Child, DerivedGCed, GCed, Parent};
#[cfg(feature = "unittests")]
use crate::third_party::googletest::src::googletest::include::gtest::gtest_printers::ToDerivedGCedPtr;
#[cfg(not(feature = "libv8.so"))]
use crate::include::cppgc::internal::pointer_policies::StrongCrossThreadPersistentPolicy;
#[cfg(not(feature = "libv8.so"))]
use crate::include::cppgc::member::BasicMember;
#[cfg(not(feature = "libv8.so"))]
use crate::include::cppgc::visitor::GetFromGc_2;
#[cfg(not(feature = "libv8.so"))]
use crate::include::v8_maybe::Destroy;
#[cfg(not(feature = "libv8.so"))]
use crate::lib::atomic::MEMORY_ORDER_ACQUIRE;
#[cfg(not(feature = "libv8.so"))]
use crate::lib::source_location::source_location;
#[cfg(not(feature = "libv8.so"))]
use crate::third_party::googletest::src::googletest::include::gtest::gtest_printers::ToGCedPtr;

/// Wrapper around PersistentBase that allows accessing poisoned memory when
/// using ASAN. This is needed as the GC of the heap that owns the value
/// of a CTP, may clear it (heap termination, weakness) while the object
/// holding the CTP may be poisoned as itself may be deemed dead.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct CrossThreadPersistentBase {
    pub base: PersistentBase,
}

impl CrossThreadPersistentBase {
    #[inline]
    pub unsafe fn new() -> Self { Self { base: PersistentBase::new() } }

    #[inline]
    pub unsafe fn with_raw(raw: *const rt::c_void) -> Self { Self { base: PersistentBase::with_raw(raw) } }

    #[inline]
    pub unsafe fn get_value_from_gc(this: *const Self) -> *const rt::c_void {
        (*(&raw const (*this).base as *mut PersistentBase)).raw
    }

    #[inline]
    pub unsafe fn get_node_from_gc(this: *const Self) -> *mut PersistentNode {
        (*(&raw const (*this).base as *mut PersistentBase)).node
    }

    #[inline]
    pub unsafe fn clear_from_gc(this: *const Self) {
        (*(&raw const (*this).base as *mut PersistentBase)).raw = std::ptr::null::<rt::c_void>();
        Self::set_node_safe(this, std::ptr::null_mut::<PersistentNode>());
    }

    /// get_node_safe() can be used for a thread-safe is_valid() check in a
    /// double-checked locking pattern. See ~BasicCrossThreadPersistent.
    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn get_node_safe(this: *const Self) -> *mut PersistentNode {
        __atomic_base::<*mut PersistentNode, __cxx_atomic_base_impl<*mut PersistentNode>>::load(
            &raw mut (*(&raw const (*this).base as *mut PersistentBase)).node
                as *const __atomic_base<*mut PersistentNode, __cxx_atomic_base_impl<*mut PersistentNode>>,
            MEMORY_ORDER_ACQUIRE,
        )
    }

    /// The GC writes using set_node_safe() while holding the lock.
    #[inline]
    pub unsafe fn set_node_safe(this: *const Self, value: *mut PersistentNode) {
        // Non-ASAN builds can use atomics. This also covers MSVC which does not
        // have the __atomic_store intrinsic.
        __atomic_base::<*mut PersistentNode, __cxx_atomic_base_impl<*mut PersistentNode>>::store(
            &raw mut (*(&raw const (*this).base as *mut PersistentBase)).node
                as *mut __atomic_base<*mut PersistentNode, __cxx_atomic_base_impl<*mut PersistentNode>>,
            value,
            MEMORY_ORDER_RELEASE,
        );
    }
}

rt::forward!(CrossThreadPersistentBase as ClearFromGc: clear_from_gc(this: *const Self) = Self::clear_from_gc);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BasicCrossThreadPersistent<T, WeaknessPolicy> {
    pub base_cross_thread_persistent_base: CrossThreadPersistentBase,
    pub base_location_policy: KeepLocationPolicy,
    pub _of: std::marker::PhantomData<(T, WeaknessPolicy)>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UnsafeCtorTag<WeaknessPolicy> {
    pub _empty: u8,
    pub _of: std::marker::PhantomData<WeaknessPolicy>,
}

impl<T: Copy, WeaknessPolicy: Copy> BasicCrossThreadPersistent<T, WeaknessPolicy> {
    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn destroy(this: *mut Self)
    where
        WeaknessPolicy: GetPersistentRegion,
    {
        //  This implements fast path for destroying empty/sentinel.
        //
        // Simplified version of `AssignUnsafe()` to allow calling without a
        // complete type `T`. Uses double-checked locking with a simple thread-safe
        // check for a valid handle based on a node.
        if !CrossThreadPersistentBase::get_node_safe(this as *const CrossThreadPersistentBase).is_null() {
            rt::object!(guard = PersistentRegionLock::construct());
            let old_value = PersistentBase::get_value(&raw const (*this).base_cross_thread_persistent_base.base);
            // The fast path check (get_node_safe()) does not acquire the lock. Recheck
            // validity while holding the lock to ensure the reference has not been
            // cleared.
            if Self::is_valid(old_value) {
                let region = <WeaknessPolicy as GetPersistentRegion>::get_persistent_region(old_value);
                CrossThreadPersistentRegion::free_node(
                    region,
                    PersistentBase::get_node(&raw const (*this).base_cross_thread_persistent_base.base),
                );
                PersistentBase::set_node(
                    &raw mut (*this).base_cross_thread_persistent_base.base,
                    std::ptr::null_mut::<PersistentNode>(),
                );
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
            _of: std::marker::PhantomData,
        }
    }

    #[inline]
    pub unsafe fn construct_g_ced_2(this: *mut Self, raw: *mut T, loc: SourceLocation)
    where
        Self: Construct<T>,
    {
        <Self as Construct<T>>::construct(this, raw, loc);
    }

    #[inline]
    pub unsafe fn construct_copy(this: *mut Self, other: *const Self, loc: SourceLocation)
    where
        Self: AssignSafe<T>,
    {
        *this = Self::new(loc);
        // Invoke operator=.
        Self::assign(this, other);
    }

    /// Heterogeneous ctor.
    #[inline]
    pub unsafe fn construct_with_other<U: Copy, OtherWeaknessPolicy: Copy>(
        this: *mut Self,
        other: *const BasicCrossThreadPersistent<U, OtherWeaknessPolicy>,
        loc: SourceLocation,
    ) where
        Self: Assign<U, OtherWeaknessPolicy>,
    {
        *this = Self::new(loc);
        <Self as Assign<U, OtherWeaknessPolicy>>::assign(this, other);
    }

    #[inline]
    pub unsafe fn construct_move(this: *mut Self, other: *mut Self)
    where
        Self: AssignSafe<T>,
    {
        *(this as *mut CrossThreadPersistentBase) = CrossThreadPersistentBase::new();
        (*this).base_location_policy = KeepLocationPolicy::new();
        // Invoke operator=.
        Self::assign_move(this, other);
    }

    #[inline]
    pub unsafe fn assign(this: *mut Self, other: *const Self) -> *mut Self
    where
        Self: AssignSafe<T>,
    {
        rt::object!(guard = PersistentRegionLock::construct());
        <Self as AssignSafe<T>>::assign_safe(this, guard, Self::get(other));
        this
    }

    #[inline]
    pub unsafe fn assign_other<U: Copy>(
        this: *mut Self,
        other: *const BasicCrossThreadPersistent<U, WeaknessPolicy>,
    ) -> *mut Self
    where
        Self: AssignSafe<T>,
    {
        rt::object!(guard = PersistentRegionLock::construct());
        <Self as AssignSafe<T>>::assign_safe(
            this,
            guard,
            BasicCrossThreadPersistent::<U, WeaknessPolicy>::get(other) as *mut T,
        );
        this
    }

    #[inline]
    pub unsafe fn assign_move(this: *mut Self, other: *mut Self) -> *mut Self
    where
        Self: AssignSafe<T>,
    {
        if this == other {
            return this;
        }
        Self::clear(this);
        rt::object!(guard = PersistentRegionLock::construct());
        (*this).base_cross_thread_persistent_base.base = (*other).base_cross_thread_persistent_base.base;
        (*this).base_location_policy = (*other).base_location_policy;
        if !Self::is_valid(PersistentBase::get_value(&raw const (*this).base_cross_thread_persistent_base.base)) {
            return this;
        }
        PersistentNode::update_owner(
            PersistentBase::get_node(&raw const (*this).base_cross_thread_persistent_base.base),
            this as *mut rt::c_void,
        );
        PersistentBase::set_value(
            &raw mut (*other).base_cross_thread_persistent_base.base,
            std::ptr::null::<rt::c_void>(),
        );
        PersistentBase::set_node(
            &raw mut (*other).base_cross_thread_persistent_base.base,
            std::ptr::null_mut::<PersistentNode>(),
        );
        this
    }

    /// Assigns a raw pointer.
    ///
    /// Note: **Not thread-safe.**
    #[inline]
    pub unsafe fn assign_ptr(this: *mut Self, other: *mut T) -> *mut Self
    where
        Self: AssignUnsafe<T>,
    {
        <Self as AssignUnsafe<T>>::assign_unsafe(this, other);
        this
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
    pub unsafe fn get(this: *const Self) -> *mut T {
        PersistentBase::get_value(&raw const (*this).base_cross_thread_persistent_base.base) as *mut T
    }

    /// Clears the stored object.
    #[inline]
    pub unsafe fn clear(this: *mut Self)
    where
        Self: AssignSafe<T>,
    {
        rt::object!(guard = PersistentRegionLock::construct());
        <Self as AssignSafe<T>>::assign_safe(this, guard, std::ptr::null_mut::<T>());
    }

    /// Conversio to boolean.
    ///
    /// Note: **Not thread-safe.**
    ///
    /// \returns true if an actual object has been stored and false otherwise.
    #[inline]
    pub unsafe fn to_bool(this: *const Self) -> bool { !Self::get(this).is_null() }

    #[inline]
    pub unsafe fn is_valid(ptr: *const rt::c_void) -> bool {
        !ptr.is_null() && ptr != SENTINEL_POINTER.to_void_ptr_const()
    }

    #[inline]
    pub unsafe fn location_from_gc(this: *const Self) -> SourceLocation {
        (*this).base_location_policy.location_from_gc()
    }

    /// See Get() for details.
    #[inline]
    pub unsafe fn get_from_gc(this: *const Self) -> *mut T {
        CrossThreadPersistentBase::get_value_from_gc(this as *const CrossThreadPersistentBase) as *mut T
    }
}

#[cfg(feature = "unittests")]
impl<WeaknessPolicy: Copy> BasicCrossThreadPersistent<GCed, WeaknessPolicy> {
    #[inline]
    pub unsafe fn new_mutrtcvoid(p1: *mut rt::c_void, loc: SourceLocation) -> Self {
        Self {
            base_cross_thread_persistent_base: CrossThreadPersistentBase::new(),
            base_location_policy: KeepLocationPolicy::with_location(loc),
            _of: std::marker::PhantomData,
        }
    }

    #[inline]
    pub unsafe fn with_s(s: SentinelPointer, loc: SourceLocation) -> Self {
        Self {
            base_cross_thread_persistent_base: CrossThreadPersistentBase::with_raw(s.to_void_ptr_const()),
            base_location_policy: KeepLocationPolicy::with_location(loc),
            _of: std::marker::PhantomData,
        }
    }

    #[inline]
    pub unsafe fn construct_with_member<MemberBarrierPolicy: Copy, MemberWeaknessTag: Copy>(
        this: *mut Self,
        member: BasicMember<GCed, MemberBarrierPolicy, MemberWeaknessTag>,
        loc: SourceLocation,
    ) where
        Self: Construct<GCed>,
    {
        <Self as Construct<GCed>>::construct(
            this,
            <BasicMember<GCed, MemberBarrierPolicy, MemberWeaknessTag>>::get(&raw const member),
            loc,
        );
    }

    #[inline]
    pub unsafe fn assign_other_g_ced<OtherWeaknessPolicy: Copy>(
        this: *mut Self,
        other: *const BasicCrossThreadPersistent<GCed, OtherWeaknessPolicy>,
    ) -> *mut Self
    where
        Self: AssignSafe<GCed>,
    {
        rt::object!(guard = PersistentRegionLock::construct());
        <Self as AssignSafe<GCed>>::assign_safe(
            this,
            guard,
            BasicCrossThreadPersistent::<GCed, OtherWeaknessPolicy>::get(other),
        );
        this
    }

    /// Assignment from member.
    #[inline]
    pub unsafe fn assign_basic_member<MemberBarrierPolicy: Copy, MemberWeaknessTag: Copy>(
        this: *mut Self,
        member: BasicMember<GCed, MemberBarrierPolicy, MemberWeaknessTag>,
    ) -> *mut Self
    where
        Self: AssignUnsafe<GCed>,
    {
        Self::assign_ptr(this, <BasicMember<GCed, MemberBarrierPolicy, MemberWeaknessTag>>::get(&raw const member))
    }

    /// Assigns a nullptr.
    ///
    /// \returns the handle.
    #[inline]
    pub unsafe fn assign_mutrtcvoid(this: *mut Self, p1: *mut rt::c_void) -> *mut Self
    where
        Self: AssignSafe<GCed>,
    {
        Self::clear(this);
        this
    }

    /// Assigns the sentinel pointer.
    ///
    /// \returns the handle.
    #[inline]
    pub unsafe fn assign_sentinel_pointer(this: *mut Self, s: SentinelPointer) -> *mut Self
    where
        Self: AssignSafe<GCed>,
    {
        rt::object!(guard = PersistentRegionLock::construct());
        <Self as AssignSafe<GCed>>::assign_safe(this, guard, s.to_g_ced_ptr::<GCed>());
        this
    }

    #[inline]
    pub unsafe fn get_2(this: *const Self) -> *const GCed {
        PersistentBase::get_value(&raw const (*this).base_cross_thread_persistent_base.base) as *const GCed
    }

    /// Returns a pointer to the stored object and releases it.
    ///
    /// Note: **Not thread-safe.**
    ///
    /// \returns a pointer to the stored object.
    #[inline]
    pub unsafe fn release(this: *mut Self) -> *mut GCed
    where
        Self: AssignSafe<GCed>,
    {
        let result = Self::get(this);
        Self::clear(this);
        result
    }

    /// Conversion to object of type T.
    ///
    /// Note: **Not thread-safe.**
    ///
    /// \returns the object.
    #[inline]
    pub unsafe fn to_g_ced_ptr(this: *const Self) -> *mut GCed { Self::get(this) }

    #[inline]
    pub unsafe fn get_from_gc_2(this: *const Self) -> *const GCed {
        CrossThreadPersistentBase::get_value_from_gc(this as *const CrossThreadPersistentBase) as *const GCed
    }
}

#[cfg(feature = "unittests")]
impl<WeaknessPolicy: Copy> BasicCrossThreadPersistent<DerivedGCed, WeaknessPolicy> {
    #[inline]
    pub unsafe fn to_derived_g_ced_ptr(this: *const Self) -> *mut DerivedGCed { Self::get(this) }
}

#[cfg(feature = "unittests")]
impl<WeaknessPolicy: Copy> BasicCrossThreadPersistent<Parent, WeaknessPolicy> {
    #[inline]
    pub unsafe fn to(ret: *mut BasicCrossThreadPersistent<Child, WeaknessPolicy>, this: *const Self)
    where
        BasicCrossThreadPersistent<Child, WeaknessPolicy>: ConstructUnsafeCtorTag<WeaknessPolicy>,
        Parent: ToValue<WeaknessPolicy>,
    {
        rt::object!(guard = PersistentRegionLock::construct());
        <BasicCrossThreadPersistent<Child, WeaknessPolicy> as ConstructUnsafeCtorTag<WeaknessPolicy>>::construct(
            ret,
            rt::zeroed::<UnsafeCtorTag<WeaknessPolicy>>(),
            Self::get(this) as *mut Child,
            SourceLocation::current(source_location { __ptr: <Parent as ToValue<WeaknessPolicy>>::value().p() }),
        );
    }
}

impl<T: Copy> BasicCrossThreadPersistent<T, WeakCrossThreadPersistentPolicy> {
    #[inline]
    pub unsafe fn clear_from_gc(this: *const Self) {
        if Self::is_valid(CrossThreadPersistentBase::get_value_from_gc(this as *const CrossThreadPersistentBase)) {
            CrossThreadPersistentRegion::free_node(
                WeakCrossThreadPersistentPolicy::get_persistent_region(CrossThreadPersistentBase::get_value_from_gc(
                    this as *const CrossThreadPersistentBase,
                )),
                CrossThreadPersistentBase::get_node_from_gc(this as *const CrossThreadPersistentBase),
            );
            CrossThreadPersistentBase::clear_from_gc(this as *const CrossThreadPersistentBase);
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
        BasicCrossThreadPersistent::<T, WeaknessPolicy>::destroy(this)
    }
}

pub trait GetPersistentRegion: Sized {
    unsafe fn get_persistent_region(object: *const rt::c_void) -> *mut CrossThreadPersistentRegion;
}

#[cfg(feature = "unittests")]
impl<T: Copy, WeaknessPolicy: Copy> Destroy<(), (), (), 0, 0, 0> for BasicCrossThreadPersistent<T, WeaknessPolicy>
where
    WeaknessPolicy: GetPersistentRegion,
{
    #[inline(always)]
    unsafe fn destroy(this: *mut Self) { BasicCrossThreadPersistent::<T, WeaknessPolicy>::destroy(this) }
}

impl<T: Copy, WeaknessPolicy: Copy> NewWithLoc for BasicCrossThreadPersistent<T, WeaknessPolicy> {
    #[inline(always)]
    unsafe fn new(loc: SourceLocation) -> Self { BasicCrossThreadPersistent::<T, WeaknessPolicy>::new(loc) }
}

#[cfg(feature = "unittests")]
rt::forward!(BasicCrossThreadPersistent<GCed, StrongCrossThreadPersistentPolicy> as Construct<GCed>: construct(this: *mut Self, raw: *mut GCed, loc: SourceLocation) = BasicCrossThreadPersistent::<GCed, StrongCrossThreadPersistentPolicy>::construct_g_ced);
#[cfg(feature = "unittests")]
rt::forward!(BasicCrossThreadPersistent<GCed, WeakCrossThreadPersistentPolicy> as Construct<GCed>: construct(this: *mut Self, raw: *mut GCed, loc: SourceLocation) = BasicCrossThreadPersistent::<GCed, WeakCrossThreadPersistentPolicy>::construct_g_ced);
#[cfg(feature = "unittests")]
rt::forward!(BasicCrossThreadPersistent<cross_thread_persistent_unittest::GCed, WeakCrossThreadPersistentPolicy> as Construct<cross_thread_persistent_unittest::GCed>: construct(this: *mut Self, raw: *mut cross_thread_persistent_unittest::GCed, loc: SourceLocation) = BasicCrossThreadPersistent::<cross_thread_persistent_unittest::GCed, WeakCrossThreadPersistentPolicy>::construct_g_ced);
#[cfg(feature = "unittests")]
rt::forward!(BasicCrossThreadPersistent<Child, StrongCrossThreadPersistentPolicy> as ConstructUnsafeCtorTag<StrongCrossThreadPersistentPolicy>: construct(this: *mut Self, p1: UnsafeCtorTag<StrongCrossThreadPersistentPolicy>, raw: *mut Child, loc: SourceLocation) = BasicCrossThreadPersistent::<Child, StrongCrossThreadPersistentPolicy>::construct_unsafe_ctor_tag);
#[cfg(feature = "unittests")]
rt::forward!(BasicCrossThreadPersistent<Child, WeakCrossThreadPersistentPolicy> as ConstructUnsafeCtorTag<WeakCrossThreadPersistentPolicy>: construct(this: *mut Self, p1: UnsafeCtorTag<WeakCrossThreadPersistentPolicy>, raw: *mut Child, loc: SourceLocation) = BasicCrossThreadPersistent::<Child, WeakCrossThreadPersistentPolicy>::construct_unsafe_ctor_tag);

pub trait Construct<T>: Sized {
    unsafe fn construct(this: *mut Self, raw: *mut T, loc: SourceLocation);
}

#[cfg(feature = "unittests")]
impl<T: Copy, WeaknessPolicy: Copy> ConstructCopyWithOther for BasicCrossThreadPersistent<T, WeaknessPolicy>
where
    Self: AssignSafe<T>,
{
    #[inline(always)]
    unsafe fn construct_copy(this: *mut Self, other: *const Self, loc: SourceLocation) {
        BasicCrossThreadPersistent::<T, WeaknessPolicy>::construct_copy(this, other, loc)
    }
}

pub trait Assign<U, OtherWeaknessPolicy>: Sized {
    unsafe fn assign(this: *mut Self, other: *const BasicCrossThreadPersistent<U, OtherWeaknessPolicy>) -> *mut Self;
}

impl<T: Copy, WeaknessPolicy: Copy>
    ConstructMove<*mut BasicCrossThreadPersistent<T, WeaknessPolicy>, 0, (), (), (), (), (), (), (), (), (), ()>
    for BasicCrossThreadPersistent<T, WeaknessPolicy>
where
    Self: AssignSafe<T>,
{
    #[inline(always)]
    unsafe fn construct_move(this: *mut Self, other: *mut Self) {
        BasicCrossThreadPersistent::<T, WeaknessPolicy>::construct_move(this, other)
    }
}

pub trait AssignSafe<T>: Sized {
    unsafe fn assign_safe(this: *mut Self, p1: *mut PersistentRegionLock, ptr: *mut T);
}

#[cfg(feature = "unittests")]
impl<T: Copy> Assign<DerivedGCed, T> for BasicCrossThreadPersistent<GCed, T>
where
    Self: AssignSafe<GCed>,
{
    #[inline(always)]
    unsafe fn assign(this: *mut Self, other: *const BasicCrossThreadPersistent<DerivedGCed, T>) -> *mut Self {
        BasicCrossThreadPersistent::<GCed, T>::assign_other::<DerivedGCed>(this, other)
    }
}

#[cfg(feature = "unittests")]
impl<T: Copy> Assign<Child, T> for BasicCrossThreadPersistent<Parent, T>
where
    Self: AssignSafe<Parent>,
{
    #[inline(always)]
    unsafe fn assign(this: *mut Self, other: *const BasicCrossThreadPersistent<Child, T>) -> *mut Self {
        BasicCrossThreadPersistent::<Parent, T>::assign_other::<Child>(this, other)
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
        this: *mut Self,
        other: *const BasicCrossThreadPersistent<GCed, OtherWeaknessPolicy>,
    ) -> *mut Self {
        BasicCrossThreadPersistent::<GCed, WeaknessPolicy>::assign_other_g_ced::<OtherWeaknessPolicy>(this, other)
    }
}

pub trait AssignUnsafe<T>: Sized {
    unsafe fn assign_unsafe(this: *mut Self, ptr: *mut T);
}

impl<T: Copy, WeaknessPolicy: Copy> ToBool for BasicCrossThreadPersistent<T, WeaknessPolicy> {
    #[inline(always)]
    unsafe fn to_bool(this: *const Self) -> bool { BasicCrossThreadPersistent::<T, WeaknessPolicy>::to_bool(this) }
}

#[cfg(feature = "unittests")]
impl<WeaknessPolicy: Copy> ToDerivedGCedPtr for BasicCrossThreadPersistent<DerivedGCed, WeaknessPolicy> {
    #[inline(always)]
    unsafe fn to_derived_g_ced_ptr(this: *const Self) -> *mut DerivedGCed {
        BasicCrossThreadPersistent::<DerivedGCed, WeaknessPolicy>::to_derived_g_ced_ptr(this)
    }
}

#[cfg(feature = "unittests")]
impl<WeaknessPolicy: Copy> ToGCedPtr<GCed> for BasicCrossThreadPersistent<GCed, WeaknessPolicy> {
    #[inline(always)]
    unsafe fn to_g_ced_ptr(this: *const Self) -> *mut GCed {
        BasicCrossThreadPersistent::<GCed, WeaknessPolicy>::to_g_ced_ptr(this)
    }
}

#[cfg(feature = "unittests")]
pub trait ConstructUnsafeCtorTag<WeaknessPolicy>: Sized {
    unsafe fn construct(this: *mut Self, p1: UnsafeCtorTag<WeaknessPolicy>, raw: *mut Child, loc: SourceLocation);
}

pub trait ToValue<WeaknessPolicy>: Sized {
    unsafe fn value() -> &'static rt::Const<source_location_impl>;
}

#[cfg(feature = "unittests")]
rt::forward!(BasicCrossThreadPersistent<Cloner, StrongCrossThreadPersistentPolicy> as AssignUnsafe<Cloner>: assign_unsafe(this: *mut Self, ptr: *mut Cloner) = BasicCrossThreadPersistent::<Cloner, StrongCrossThreadPersistentPolicy>::assign_unsafe);
#[cfg(feature = "unittests")]
rt::forward!(BasicCrossThreadPersistent<Cloner, WeakCrossThreadPersistentPolicy> as AssignUnsafe<Cloner>: assign_unsafe(this: *mut Self, ptr: *mut Cloner) = BasicCrossThreadPersistent::<Cloner, WeakCrossThreadPersistentPolicy>::assign_unsafe);
#[cfg(feature = "unittests")]
rt::forward!(BasicCrossThreadPersistent<GCed, StrongCrossThreadPersistentPolicy> as AssignUnsafe<GCed>: assign_unsafe(this: *mut Self, ptr: *mut GCed) = BasicCrossThreadPersistent::<GCed, StrongCrossThreadPersistentPolicy>::assign_unsafe);
#[cfg(feature = "unittests")]
rt::forward!(BasicCrossThreadPersistent<GCed, WeakCrossThreadPersistentPolicy> as AssignUnsafe<GCed>: assign_unsafe(this: *mut Self, ptr: *mut GCed) = BasicCrossThreadPersistent::<GCed, WeakCrossThreadPersistentPolicy>::assign_unsafe);
#[cfg(feature = "unittests")]
rt::forward!(BasicCrossThreadPersistent<sweeper_unittest::GCed<1>, StrongCrossThreadPersistentPolicy> as AssignUnsafe<sweeper_unittest::GCed<1>>: assign_unsafe(this: *mut Self, ptr: *mut sweeper_unittest::GCed<1>) = BasicCrossThreadPersistent::<sweeper_unittest::GCed<1>, StrongCrossThreadPersistentPolicy>::assign_unsafe);
#[cfg(feature = "unittests")]
rt::forward!(BasicCrossThreadPersistent<sweeper_unittest::GCed<1>, WeakCrossThreadPersistentPolicy> as AssignUnsafe<sweeper_unittest::GCed<1>>: assign_unsafe(this: *mut Self, ptr: *mut sweeper_unittest::GCed<1>) = BasicCrossThreadPersistent::<sweeper_unittest::GCed<1>, WeakCrossThreadPersistentPolicy>::assign_unsafe);
#[cfg(feature = "unittests")]
rt::forward!(BasicCrossThreadPersistent<cross_thread_persistent_unittest::GCed, StrongCrossThreadPersistentPolicy> as AssignSafe<cross_thread_persistent_unittest::GCed>: assign_safe(this: *mut Self, p1: *mut PersistentRegionLock, ptr: *mut cross_thread_persistent_unittest::GCed) = BasicCrossThreadPersistent::<cross_thread_persistent_unittest::GCed, StrongCrossThreadPersistentPolicy>::assign_safe);
#[cfg(feature = "unittests")]
rt::forward!(BasicCrossThreadPersistent<GCed, StrongCrossThreadPersistentPolicy> as AssignSafe<GCed>: assign_safe(this: *mut Self, p1: *mut PersistentRegionLock, ptr: *mut GCed) = BasicCrossThreadPersistent::<GCed, StrongCrossThreadPersistentPolicy>::assign_safe);
#[cfg(feature = "unittests")]
rt::forward!(BasicCrossThreadPersistent<GCed, WeakCrossThreadPersistentPolicy> as AssignSafe<GCed>: assign_safe(this: *mut Self, p1: *mut PersistentRegionLock, ptr: *mut GCed) = BasicCrossThreadPersistent::<GCed, WeakCrossThreadPersistentPolicy>::assign_safe);
#[cfg(feature = "unittests")]
rt::forward!(BasicCrossThreadPersistent<cross_thread_persistent_unittest::GCed, WeakCrossThreadPersistentPolicy> as AssignSafe<cross_thread_persistent_unittest::GCed>: assign_safe(this: *mut Self, p1: *mut PersistentRegionLock, ptr: *mut cross_thread_persistent_unittest::GCed) = BasicCrossThreadPersistent::<cross_thread_persistent_unittest::GCed, WeakCrossThreadPersistentPolicy>::assign_safe);
#[cfg(feature = "unittests")]
rt::forward!(BasicCrossThreadPersistent<Parent, StrongCrossThreadPersistentPolicy> as AssignSafe<Parent>: assign_safe(this: *mut Self, p1: *mut PersistentRegionLock, ptr: *mut Parent) = BasicCrossThreadPersistent::<Parent, StrongCrossThreadPersistentPolicy>::assign_safe);
#[cfg(feature = "unittests")]
rt::forward!(BasicCrossThreadPersistent<Parent, WeakCrossThreadPersistentPolicy> as AssignSafe<Parent>: assign_safe(this: *mut Self, p1: *mut PersistentRegionLock, ptr: *mut Parent) = BasicCrossThreadPersistent::<Parent, WeakCrossThreadPersistentPolicy>::assign_safe);

#[cfg(feature = "unittests")]
impl<WeaknessPolicy: Copy> GetFromGc_2<GCed> for BasicCrossThreadPersistent<GCed, WeaknessPolicy> {
    #[inline(always)]
    unsafe fn get_from_gc(this: *const Self) -> *const GCed {
        BasicCrossThreadPersistent::<GCed, WeaknessPolicy>::get_from_gc_2(this)
    }
}

impl<T: Copy, WeaknessPolicy: Copy> GetFromGc<T> for BasicCrossThreadPersistent<T, WeaknessPolicy> {
    #[inline(always)]
    unsafe fn get_from_gc(this: *const Self) -> *mut T {
        BasicCrossThreadPersistent::<T, WeaknessPolicy>::get_from_gc(this)
    }
}

#[cfg(feature = "libv8.so")]
#[path = "../../embed/include/cppgc/cross_thread_persistent.rs"]
mod of_library;
#[cfg(feature = "libv8.so")]
pub use of_library::*;
