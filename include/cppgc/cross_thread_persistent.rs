// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From include/cppgc/cross-thread-persistent.h

use crate::experimental::fuzztests::modules_fuzztest::Destroy;
use crate::experimental::redline::base::json_parser;
use crate::lib::atomic::{MEMORY_ORDER_ACQUIRE, MEMORY_ORDER_RELEASE};
#[cfg(feature = "unittests")]
use crate::test_::unittests::heap::cppgc::{cross_thread_persistent_unittest, persistent_family_unittest};
#[cfg(feature = "unittests")]
use crate::test_::unittests::heap::cppgc::heap_unittest::Cloner;
#[cfg(feature = "unittests")]
use crate::test_::unittests::heap::cppgc::persistent_family_unittest::{Child, DerivedGCed, Parent};
#[cfg(feature = "unittests")]
use crate::test_::unittests::heap::cppgc::sweeper_unittest::GCed;
#[cfg(feature = "v8")]
use crate::include::cppgc::internal::persistent_node::{CrossThreadPersistentRegion, PersistentNode, PersistentRegionLock};
#[cfg(feature = "v8")]
use crate::include::cppgc::internal::pointer_policies::{
    KeepLocationPolicy, StrongCrossThreadPersistentPolicy, WeakCrossThreadPersistentPolicy,
};
#[cfg(feature = "v8")]
use crate::include::cppgc::member::BasicMember;
#[cfg(feature = "v8")]
use crate::include::cppgc::persistent::PersistentBase;
#[cfg(feature = "v8")]
use crate::include::cppgc::sentinel_pointer::{SENTINEL_POINTER, SentinelPointer};
#[cfg(feature = "v8")]
use crate::include::v8_source_location::SourceLocation;
#[cfg(feature = "v8")]
use crate::lib::atomic::AtomicBasePersistentNode;
#[cfg(feature = "v8")]
use crate::lib::source_location::{ToValue_2, source_location};
#[cfg(feature = "v8")]
use crate::src::heap::cppgc_internal::pointer_policies::GetPersistentRegion_2;

/// Wrapper around PersistentBase that allows accessing poisoned memory when
/// using ASAN. This is needed as the GC of the heap that owns the value
/// of a CTP, may clear it (heap termination, weakness) while the object
/// holding the CTP may be poisoned as itself may be deemed dead.
#[cfg(feature = "v8")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct CrossThreadPersistentBase {
    pub base: PersistentBase,
}

#[cfg(feature = "v8")]
impl CrossThreadPersistentBase {
    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn new() -> Self { Self { base: PersistentBase::new() } }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn with_raw(raw: *const rt::c_void) -> Self { Self { base: PersistentBase::with_raw(raw) } }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn get_value_from_gc(this: *const Self) -> *const rt::c_void {
        (*(&raw const (*this).base as *mut PersistentBase)).raw
    }

    #[cfg(feature = "unittests")]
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
        AtomicBasePersistentNode::load(
            &raw mut (*(&raw const (*this).base as *mut PersistentBase)).node as *const AtomicBasePersistentNode,
            MEMORY_ORDER_ACQUIRE,
        )
    }

    /// The GC writes using set_node_safe() while holding the lock.
    #[inline]
    pub unsafe fn set_node_safe(this: *const Self, value: *mut PersistentNode) {
        // Non-ASAN builds can use atomics. This also covers MSVC which does not
        // have the __atomic_store intrinsic.
        AtomicBasePersistentNode::store(
            &raw mut (*(&raw const (*this).base as *mut PersistentBase)).node as *mut AtomicBasePersistentNode,
            value,
            MEMORY_ORDER_RELEASE,
        );
    }
}

pub trait ClearFromGc: Sized {
    unsafe fn clear_from_gc(this: *const Self);
}

#[cfg(feature = "v8")]
impl ClearFromGc for CrossThreadPersistentBase {
    #[inline(always)]
    unsafe fn clear_from_gc(this: *const Self) { CrossThreadPersistentBase::clear_from_gc(this) }
}

#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct BasicCrossThreadPersistent<T, WeaknessPolicy> {
    pub base_cross_thread_persistent_base: CrossThreadPersistentBase,
    pub base_location_policy: KeepLocationPolicy,
    pub _of: std::marker::PhantomData<(T, WeaknessPolicy)>,
}

#[cfg(feature = "unittests")]
pub type BasicCrossThreadPersistentStrongCrossThreadPersistentPolicy =
    BasicCrossThreadPersistent<GCed<1>, StrongCrossThreadPersistentPolicy>;

#[cfg(feature = "unittests")]
pub type BasicCrossThreadPersistentWeakCrossThreadPersistentPolicy =
    BasicCrossThreadPersistent<GCed<1>, WeakCrossThreadPersistentPolicy>;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UnsafeCtorTag<WeaknessPolicy> {
    pub _empty: u8,
    pub _of: std::marker::PhantomData<WeaknessPolicy>,
}

#[cfg(feature = "unittests")]
impl<T: Copy, WeaknessPolicy: Copy> BasicCrossThreadPersistent<T, WeaknessPolicy> {
    #[inline]
    pub unsafe fn destroy(this: *mut Self)
    where
        WeaknessPolicy: GetPersistentRegion_2,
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
                let region = <WeaknessPolicy as GetPersistentRegion_2>::get_persistent_region(old_value);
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

    /// *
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

    /// *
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

    /// *
    /// Clears the stored object.
    #[inline]
    pub unsafe fn clear(this: *mut Self)
    where
        Self: AssignSafe<T>,
    {
        rt::object!(guard = PersistentRegionLock::construct());
        <Self as AssignSafe<T>>::assign_safe(this, guard, std::ptr::null_mut::<T>());
    }

    /// *
    /// Conversio to boolean.
    ///
    /// Note: **Not thread-safe.**
    ///
    /// \returns true if an actual object has been stored and false otherwise.
    #[inline]
    pub unsafe fn to_bool(this: *const Self) -> bool { !Self::get(this).is_null() }

    #[inline]
    pub unsafe fn is_valid(ptr: *const rt::c_void) -> bool {
        !ptr.is_null() && ptr != SENTINEL_POINTER.to_void_ptr_void_const()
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
impl<WeaknessPolicy: Copy> BasicCrossThreadPersistent<persistent_family_unittest::GCed, WeaknessPolicy> {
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
            base_cross_thread_persistent_base: CrossThreadPersistentBase::with_raw(s.to_void_ptr_void_const()),
            base_location_policy: KeepLocationPolicy::with_location(loc),
            _of: std::marker::PhantomData,
        }
    }

    #[inline]
    pub unsafe fn construct_with_member<MemberBarrierPolicy: Copy, MemberWeaknessTag: Copy>(
        this: *mut Self,
        member: BasicMember<persistent_family_unittest::GCed, MemberBarrierPolicy, MemberWeaknessTag>,
        loc: SourceLocation,
    ) where
        Self: Construct<persistent_family_unittest::GCed>,
    {
        <Self as Construct<persistent_family_unittest::GCed>>::construct(
            this,
            <BasicMember<persistent_family_unittest::GCed, MemberBarrierPolicy, MemberWeaknessTag>>::get(
                &raw const member,
            ),
            loc,
        );
    }

    #[inline]
    pub unsafe fn assign_other_g_ced<OtherWeaknessPolicy: Copy>(
        this: *mut Self,
        other: *const BasicCrossThreadPersistent<persistent_family_unittest::GCed, OtherWeaknessPolicy>,
    ) -> *mut Self
    where
        Self: AssignSafe<persistent_family_unittest::GCed>,
    {
        rt::object!(guard = PersistentRegionLock::construct());
        <Self as AssignSafe<persistent_family_unittest::GCed>>::assign_safe(
            this,
            guard,
            BasicCrossThreadPersistent::<persistent_family_unittest::GCed, OtherWeaknessPolicy>::get(other),
        );
        this
    }

    /// Assignment from member.
    #[inline]
    pub unsafe fn assign_basic_member<MemberBarrierPolicy: Copy, MemberWeaknessTag: Copy>(
        this: *mut Self,
        member: BasicMember<persistent_family_unittest::GCed, MemberBarrierPolicy, MemberWeaknessTag>,
    ) -> *mut Self
    where
        Self: AssignUnsafe<persistent_family_unittest::GCed>,
    {
        Self::assign_ptr(
            this,
            <BasicMember<persistent_family_unittest::GCed, MemberBarrierPolicy, MemberWeaknessTag>>::get(
                &raw const member,
            ),
        )
    }

    /// *
    /// Assigns a nullptr.
    ///
    /// \returns the handle.
    #[inline]
    pub unsafe fn assign_mutrtcvoid(this: *mut Self, p1: *mut rt::c_void) -> *mut Self
    where
        Self: AssignSafe<persistent_family_unittest::GCed>,
    {
        Self::clear(this);
        this
    }

    /// *
    /// Assigns the sentinel pointer.
    ///
    /// \returns the handle.
    #[inline]
    pub unsafe fn assign_sentinel_pointer(this: *mut Self, s: SentinelPointer) -> *mut Self
    where
        Self: AssignSafe<persistent_family_unittest::GCed>,
    {
        rt::object!(guard = PersistentRegionLock::construct());
        <Self as AssignSafe<persistent_family_unittest::GCed>>::assign_safe(
            this,
            guard,
            s.to_g_ced_ptr::<persistent_family_unittest::GCed>(),
        );
        this
    }

    #[inline]
    pub unsafe fn get_2(this: *const Self) -> *const persistent_family_unittest::GCed {
        PersistentBase::get_value(&raw const (*this).base_cross_thread_persistent_base.base)
            as *const persistent_family_unittest::GCed
    }

    /// *
    /// Returns a pointer to the stored object and releases it.
    ///
    /// Note: **Not thread-safe.**
    ///
    /// \returns a pointer to the stored object.
    #[inline]
    pub unsafe fn release(this: *mut Self) -> *mut persistent_family_unittest::GCed
    where
        Self: AssignSafe<persistent_family_unittest::GCed>,
    {
        let result = Self::get(this);
        Self::clear(this);
        result
    }

    /// *
    /// Conversion to object of type T.
    ///
    /// Note: **Not thread-safe.**
    ///
    /// \returns the object.
    #[inline]
    pub unsafe fn to_g_ced_ptr(this: *const Self) -> *mut persistent_family_unittest::GCed { Self::get(this) }

    #[inline]
    pub unsafe fn get_from_gc_2(this: *const Self) -> *const persistent_family_unittest::GCed {
        CrossThreadPersistentBase::get_value_from_gc(this as *const CrossThreadPersistentBase)
            as *const persistent_family_unittest::GCed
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
        BasicCrossThreadPersistent<Child, WeaknessPolicy>: Construct_2<WeaknessPolicy>,
        Parent: ToValue_2<WeaknessPolicy>,
    {
        rt::object!(guard = PersistentRegionLock::construct());
        <BasicCrossThreadPersistent<Child, WeaknessPolicy> as Construct_2<WeaknessPolicy>>::construct(
            ret,
            rt::zeroed::<UnsafeCtorTag<WeaknessPolicy>>(),
            Self::get(this) as *mut Child,
            SourceLocation::current(source_location { __ptr: <Parent as ToValue_2<WeaknessPolicy>>::value().p() }),
        );
    }
}

#[cfg(feature = "unittests")]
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
    WeaknessPolicy: GetPersistentRegion_2,
{
    #[inline(always)]
    unsafe fn destroy(this: *mut BasicCrossThreadPersistent<T, WeaknessPolicy>) {
        BasicCrossThreadPersistent::<T, WeaknessPolicy>::destroy(this)
    }
}

#[cfg(feature = "unittests")]
impl<T: Copy, WeaknessPolicy: Copy> Destroy<(), (), (), 0, 0, 0> for BasicCrossThreadPersistent<T, WeaknessPolicy>
where
    WeaknessPolicy: GetPersistentRegion_2,
{
    #[inline(always)]
    unsafe fn destroy(this: *mut Self) { BasicCrossThreadPersistent::<T, WeaknessPolicy>::destroy(this) }
}

#[cfg(feature = "v8")]
pub trait New: Sized {
    unsafe fn new(loc: SourceLocation) -> Self;
}

#[cfg(feature = "unittests")]
impl<T: Copy, WeaknessPolicy: Copy> New for BasicCrossThreadPersistent<T, WeaknessPolicy> {
    #[inline(always)]
    unsafe fn new(loc: SourceLocation) -> Self { BasicCrossThreadPersistent::<T, WeaknessPolicy>::new(loc) }
}

#[cfg(feature = "unittests")]
pub trait Construct<T>: Sized {
    unsafe fn construct(this: *mut Self, raw: *mut T, loc: SourceLocation);
}

#[cfg(feature = "unittests")]
impl Construct<persistent_family_unittest::GCed>
    for BasicCrossThreadPersistent<persistent_family_unittest::GCed, StrongCrossThreadPersistentPolicy>
{
    #[inline(always)]
    unsafe fn construct(this: *mut Self, raw: *mut persistent_family_unittest::GCed, loc: SourceLocation) {
        BasicCrossThreadPersistent::<persistent_family_unittest::GCed, StrongCrossThreadPersistentPolicy>::construct_g_ced(this, raw, loc)
    }
}

#[cfg(feature = "unittests")]
impl Construct<persistent_family_unittest::GCed>
    for BasicCrossThreadPersistent<persistent_family_unittest::GCed, WeakCrossThreadPersistentPolicy>
{
    #[inline(always)]
    unsafe fn construct(this: *mut Self, raw: *mut persistent_family_unittest::GCed, loc: SourceLocation) {
        BasicCrossThreadPersistent::<persistent_family_unittest::GCed, WeakCrossThreadPersistentPolicy>::construct_g_ced(
            this, raw, loc,
        )
    }
}

#[cfg(feature = "unittests")]
impl Construct<cross_thread_persistent_unittest::GCed>
    for BasicCrossThreadPersistent<cross_thread_persistent_unittest::GCed, WeakCrossThreadPersistentPolicy>
{
    #[inline(always)]
    unsafe fn construct(this: *mut Self, raw: *mut cross_thread_persistent_unittest::GCed, loc: SourceLocation) {
        BasicCrossThreadPersistent::<cross_thread_persistent_unittest::GCed, WeakCrossThreadPersistentPolicy>::construct_g_ced(this, raw, loc)
    }
}

#[cfg(feature = "unittests")]
pub trait Construct_2<WeaknessPolicy>: Sized {
    unsafe fn construct(this: *mut Self, p1: UnsafeCtorTag<WeaknessPolicy>, raw: *mut Child, loc: SourceLocation);
}

#[cfg(feature = "unittests")]
impl Construct_2<StrongCrossThreadPersistentPolicy>
    for BasicCrossThreadPersistent<Child, StrongCrossThreadPersistentPolicy>
{
    #[inline(always)]
    unsafe fn construct(
        this: *mut Self,
        p1: UnsafeCtorTag<StrongCrossThreadPersistentPolicy>,
        raw: *mut Child,
        loc: SourceLocation,
    ) {
        BasicCrossThreadPersistent::<Child, StrongCrossThreadPersistentPolicy>::construct_unsafe_ctor_tag(
            this, p1, raw, loc,
        )
    }
}

#[cfg(feature = "unittests")]
impl Construct_2<WeakCrossThreadPersistentPolicy>
    for BasicCrossThreadPersistent<Child, WeakCrossThreadPersistentPolicy>
{
    #[inline(always)]
    unsafe fn construct(
        this: *mut Self,
        p1: UnsafeCtorTag<WeakCrossThreadPersistentPolicy>,
        raw: *mut Child,
        loc: SourceLocation,
    ) {
        BasicCrossThreadPersistent::<Child, WeakCrossThreadPersistentPolicy>::construct_unsafe_ctor_tag(
            this, p1, raw, loc,
        )
    }
}

#[cfg(feature = "unittests")]
pub trait ConstructCopy: Sized {
    unsafe fn construct_copy(this: *mut Self, other: *const Self, loc: SourceLocation);
}

#[cfg(feature = "unittests")]
impl<T: Copy, WeaknessPolicy: Copy> ConstructCopy for BasicCrossThreadPersistent<T, WeaknessPolicy>
where
    Self: AssignSafe<T>,
{
    #[inline(always)]
    unsafe fn construct_copy(this: *mut Self, other: *const Self, loc: SourceLocation) {
        BasicCrossThreadPersistent::<T, WeaknessPolicy>::construct_copy(this, other, loc)
    }
}

#[cfg(feature = "unittests")]
impl<T: Copy, WeaknessPolicy: Copy>
    json_parser::ConstructCopy<
        *mut BasicCrossThreadPersistent<T, WeaknessPolicy>,
        0,
        (),
        (),
        (),
        (),
        (),
        (),
        (),
        (),
        (),
        (),
        0,
    > for BasicCrossThreadPersistent<T, WeaknessPolicy>
where
    Self: AssignSafe<T>,
{
    #[inline(always)]
    unsafe fn construct_copy(this: *mut Self, other: *mut Self) {
        BasicCrossThreadPersistent::<T, WeaknessPolicy>::construct_move(this, other)
    }
}

#[cfg(feature = "unittests")]
pub trait Assign<U, OtherWeaknessPolicy>: Sized {
    unsafe fn assign(this: *mut Self, other: *const BasicCrossThreadPersistent<U, OtherWeaknessPolicy>) -> *mut Self;
}

#[cfg(feature = "unittests")]
impl<T: Copy> Assign<DerivedGCed, T> for BasicCrossThreadPersistent<persistent_family_unittest::GCed, T>
where
    Self: AssignSafe<persistent_family_unittest::GCed>,
{
    #[inline(always)]
    unsafe fn assign(this: *mut Self, other: *const BasicCrossThreadPersistent<DerivedGCed, T>) -> *mut Self {
        BasicCrossThreadPersistent::<persistent_family_unittest::GCed, T>::assign_other::<DerivedGCed>(this, other)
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
impl<OtherWeaknessPolicy: Copy, WeaknessPolicy: Copy> Assign<persistent_family_unittest::GCed, OtherWeaknessPolicy>
    for BasicCrossThreadPersistent<persistent_family_unittest::GCed, WeaknessPolicy>
where
    Self: AssignSafe<persistent_family_unittest::GCed>,
{
    #[inline(always)]
    unsafe fn assign(
        this: *mut Self,
        other: *const BasicCrossThreadPersistent<persistent_family_unittest::GCed, OtherWeaknessPolicy>,
    ) -> *mut Self {
        BasicCrossThreadPersistent::<persistent_family_unittest::GCed, WeaknessPolicy>::assign_other_g_ced::<
            OtherWeaknessPolicy,
        >(this, other)
    }
}

pub trait ToBool: Sized {
    unsafe fn to_bool(this: *const Self) -> bool;
}

#[cfg(feature = "unittests")]
impl<T: Copy, WeaknessPolicy: Copy> ToBool for BasicCrossThreadPersistent<T, WeaknessPolicy> {
    #[inline(always)]
    unsafe fn to_bool(this: *const Self) -> bool { BasicCrossThreadPersistent::<T, WeaknessPolicy>::to_bool(this) }
}

#[cfg(feature = "unittests")]
pub trait ToDerivedGCedPtr: Sized {
    unsafe fn to_derived_g_ced_ptr(this: *const Self) -> *mut DerivedGCed;
}

pub trait ToGCedPtr<T>: Sized {
    unsafe fn to_g_ced_ptr(this: *const Self) -> *mut T;
}

#[cfg(feature = "unittests")]
impl<WeaknessPolicy: Copy> ToDerivedGCedPtr for BasicCrossThreadPersistent<DerivedGCed, WeaknessPolicy> {
    #[inline(always)]
    unsafe fn to_derived_g_ced_ptr(this: *const Self) -> *mut DerivedGCed {
        BasicCrossThreadPersistent::<DerivedGCed, WeaknessPolicy>::to_derived_g_ced_ptr(this)
    }
}

#[cfg(feature = "unittests")]
impl<WeaknessPolicy: Copy> ToGCedPtr<persistent_family_unittest::GCed>
    for BasicCrossThreadPersistent<persistent_family_unittest::GCed, WeaknessPolicy>
{
    #[inline(always)]
    unsafe fn to_g_ced_ptr(this: *const Self) -> *mut persistent_family_unittest::GCed {
        BasicCrossThreadPersistent::<persistent_family_unittest::GCed, WeaknessPolicy>::to_g_ced_ptr(this)
    }
}

pub trait AssignUnsafe<T>: Sized {
    unsafe fn assign_unsafe(this: *mut Self, ptr: *mut T);
}

#[cfg(feature = "unittests")]
impl AssignUnsafe<Cloner> for BasicCrossThreadPersistent<Cloner, StrongCrossThreadPersistentPolicy> {
    #[inline(always)]
    unsafe fn assign_unsafe(this: *mut Self, ptr: *mut Cloner) {
        BasicCrossThreadPersistent::<Cloner, StrongCrossThreadPersistentPolicy>::assign_unsafe(this, ptr)
    }
}

#[cfg(feature = "unittests")]
impl AssignUnsafe<Cloner> for BasicCrossThreadPersistent<Cloner, WeakCrossThreadPersistentPolicy> {
    #[inline(always)]
    unsafe fn assign_unsafe(this: *mut Self, ptr: *mut Cloner) {
        BasicCrossThreadPersistent::<Cloner, WeakCrossThreadPersistentPolicy>::assign_unsafe(this, ptr)
    }
}

#[cfg(feature = "unittests")]
impl AssignUnsafe<persistent_family_unittest::GCed>
    for BasicCrossThreadPersistent<persistent_family_unittest::GCed, StrongCrossThreadPersistentPolicy>
{
    #[inline(always)]
    unsafe fn assign_unsafe(this: *mut Self, ptr: *mut persistent_family_unittest::GCed) {
        BasicCrossThreadPersistent::<persistent_family_unittest::GCed, StrongCrossThreadPersistentPolicy>::assign_unsafe(
            this, ptr,
        )
    }
}

#[cfg(feature = "unittests")]
impl AssignUnsafe<persistent_family_unittest::GCed>
    for BasicCrossThreadPersistent<persistent_family_unittest::GCed, WeakCrossThreadPersistentPolicy>
{
    #[inline(always)]
    unsafe fn assign_unsafe(this: *mut Self, ptr: *mut persistent_family_unittest::GCed) {
        BasicCrossThreadPersistent::<persistent_family_unittest::GCed, WeakCrossThreadPersistentPolicy>::assign_unsafe(
            this, ptr,
        )
    }
}

#[cfg(feature = "unittests")]
impl AssignUnsafe<GCed<1>> for BasicCrossThreadPersistentStrongCrossThreadPersistentPolicy {
    #[inline(always)]
    unsafe fn assign_unsafe(this: *mut Self, ptr: *mut GCed<1>) {
        BasicCrossThreadPersistentStrongCrossThreadPersistentPolicy::assign_unsafe(this, ptr)
    }
}

#[cfg(feature = "unittests")]
impl AssignUnsafe<GCed<1>> for BasicCrossThreadPersistentWeakCrossThreadPersistentPolicy {
    #[inline(always)]
    unsafe fn assign_unsafe(this: *mut Self, ptr: *mut GCed<1>) {
        BasicCrossThreadPersistentWeakCrossThreadPersistentPolicy::assign_unsafe(this, ptr)
    }
}

#[cfg(feature = "unittests")]
pub trait AssignSafe<T>: Sized {
    unsafe fn assign_safe(this: *mut Self, p1: *mut PersistentRegionLock, ptr: *mut T);
}

#[cfg(feature = "unittests")]
impl AssignSafe<cross_thread_persistent_unittest::GCed>
    for BasicCrossThreadPersistent<cross_thread_persistent_unittest::GCed, StrongCrossThreadPersistentPolicy>
{
    #[inline(always)]
    unsafe fn assign_safe(
        this: *mut Self,
        p1: *mut PersistentRegionLock,
        ptr: *mut cross_thread_persistent_unittest::GCed,
    ) {
        BasicCrossThreadPersistent::<cross_thread_persistent_unittest::GCed, StrongCrossThreadPersistentPolicy>::assign_safe(this, p1, ptr)
    }
}

#[cfg(feature = "unittests")]
impl AssignSafe<persistent_family_unittest::GCed>
    for BasicCrossThreadPersistent<persistent_family_unittest::GCed, StrongCrossThreadPersistentPolicy>
{
    #[inline(always)]
    unsafe fn assign_safe(this: *mut Self, p1: *mut PersistentRegionLock, ptr: *mut persistent_family_unittest::GCed) {
        BasicCrossThreadPersistent::<persistent_family_unittest::GCed, StrongCrossThreadPersistentPolicy>::assign_safe(
            this, p1, ptr,
        )
    }
}

#[cfg(feature = "unittests")]
impl AssignSafe<persistent_family_unittest::GCed>
    for BasicCrossThreadPersistent<persistent_family_unittest::GCed, WeakCrossThreadPersistentPolicy>
{
    #[inline(always)]
    unsafe fn assign_safe(this: *mut Self, p1: *mut PersistentRegionLock, ptr: *mut persistent_family_unittest::GCed) {
        BasicCrossThreadPersistent::<persistent_family_unittest::GCed, WeakCrossThreadPersistentPolicy>::assign_safe(
            this, p1, ptr,
        )
    }
}

#[cfg(feature = "unittests")]
impl AssignSafe<cross_thread_persistent_unittest::GCed>
    for BasicCrossThreadPersistent<cross_thread_persistent_unittest::GCed, WeakCrossThreadPersistentPolicy>
{
    #[inline(always)]
    unsafe fn assign_safe(
        this: *mut Self,
        p1: *mut PersistentRegionLock,
        ptr: *mut cross_thread_persistent_unittest::GCed,
    ) {
        BasicCrossThreadPersistent::<cross_thread_persistent_unittest::GCed, WeakCrossThreadPersistentPolicy>::assign_safe(this, p1, ptr)
    }
}

#[cfg(feature = "unittests")]
impl AssignSafe<Parent> for BasicCrossThreadPersistent<Parent, StrongCrossThreadPersistentPolicy> {
    #[inline(always)]
    unsafe fn assign_safe(this: *mut Self, p1: *mut PersistentRegionLock, ptr: *mut Parent) {
        BasicCrossThreadPersistent::<Parent, StrongCrossThreadPersistentPolicy>::assign_safe(this, p1, ptr)
    }
}

#[cfg(feature = "unittests")]
impl AssignSafe<Parent> for BasicCrossThreadPersistent<Parent, WeakCrossThreadPersistentPolicy> {
    #[inline(always)]
    unsafe fn assign_safe(this: *mut Self, p1: *mut PersistentRegionLock, ptr: *mut Parent) {
        BasicCrossThreadPersistent::<Parent, WeakCrossThreadPersistentPolicy>::assign_safe(this, p1, ptr)
    }
}

pub trait GetFromGc_2<T>: Sized {
    unsafe fn get_from_gc(this: *const Self) -> *const T;
}

pub trait GetFromGc<T>: Sized {
    unsafe fn get_from_gc(this: *const Self) -> *mut T;
}

#[cfg(feature = "unittests")]
impl<WeaknessPolicy: Copy> GetFromGc_2<persistent_family_unittest::GCed>
    for BasicCrossThreadPersistent<persistent_family_unittest::GCed, WeaknessPolicy>
{
    #[inline(always)]
    unsafe fn get_from_gc(this: *const Self) -> *const persistent_family_unittest::GCed {
        BasicCrossThreadPersistent::<persistent_family_unittest::GCed, WeaknessPolicy>::get_from_gc_2(this)
    }
}

#[cfg(feature = "unittests")]
impl<T: Copy, WeaknessPolicy: Copy> GetFromGc<T> for BasicCrossThreadPersistent<T, WeaknessPolicy> {
    #[inline(always)]
    unsafe fn get_from_gc(this: *const Self) -> *mut T {
        BasicCrossThreadPersistent::<T, WeaknessPolicy>::get_from_gc(this)
    }
}
