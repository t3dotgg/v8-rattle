// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From include/cppgc/cross-thread-persistent.h

use crate::include::cppgc::internal::member_storage::CompressedPointer;
use crate::include::cppgc::internal::persistent_node::{CrossThreadPersistentRegion, PersistentNode, PersistentRegionLock};
use crate::include::cppgc::internal::pointer_policies::{
    DisabledCheckingPolicy, KeepLocationPolicy, StrongCrossThreadPersistentPolicy, WeakCrossThreadPersistentPolicy,
};
use crate::include::cppgc::member::BasicMember;
use crate::include::cppgc::persistent::PersistentBase;
use crate::include::cppgc::sentinel_pointer::{SentinelPointer, kSentinelPointer};
use crate::include::v8_source_location::SourceLocation;
use crate::lib::__atomic::atomic::__atomic_base_PersistentNode_ptr_0;
use crate::lib::__atomic::memory_order::{memory_order_acquire, memory_order_release};
#[cfg(feature = "unittests")]
use crate::test_::unittests::heap::cppgc::persistent_family_unittest::DerivedGCed;
#[cfg(feature = "unittests")]
use crate::test_::unittests::heap::cppgc::sweeper_unittest::GCed;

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
    pub unsafe fn new_void_ptr(raw: *const rt::c_void) -> Self { Self { base: PersistentBase::new_void_ptr(raw) } }

    #[inline]
    pub unsafe fn GetValueFromGC(this: *const Self) -> *const rt::c_void {
        (*(&raw const (*this).base as *mut PersistentBase)).raw_
    }

    #[inline]
    pub unsafe fn GetNodeFromGC(this: *const Self) -> *mut PersistentNode {
        (*(&raw const (*this).base as *mut PersistentBase)).node_
    }

    #[inline]
    pub unsafe fn ClearFromGC(this: *const Self) {
        (*(&raw const (*this).base as *mut PersistentBase)).raw_ = std::ptr::null::<rt::c_void>();
        Self::SetNodeSafe(this, std::ptr::null_mut::<PersistentNode>());
    }

    /// GetNodeSafe() can be used for a thread-safe IsValid() check in a
    /// double-checked locking pattern. See ~BasicCrossThreadPersistent.
    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn GetNodeSafe(this: *const Self) -> *mut PersistentNode {
        __atomic_base_PersistentNode_ptr_0::__Cr_load_memory_order_const_a0a8f(
            &raw mut (*(&raw const (*this).base as *mut PersistentBase)).node_
                as *const __atomic_base_PersistentNode_ptr_0,
            memory_order_acquire,
        )
    }

    /// The GC writes using SetNodeSafe() while holding the lock.
    #[inline]
    pub unsafe fn SetNodeSafe(this: *const Self, value: *mut PersistentNode) {
        // Non-ASAN builds can use atomics. This also covers MSVC which does not
        // have the __atomic_store intrinsic.
        __atomic_base_PersistentNode_ptr_0::store(
            &raw mut (*(&raw const (*this).base as *mut PersistentBase)).node_
                as *mut __atomic_base_PersistentNode_ptr_0,
            value,
            memory_order_release,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BasicCrossThreadPersistent<T, WeaknessPolicy> {
    pub base_CrossThreadPersistentBase: CrossThreadPersistentBase,
    pub base_KeepLocationPolicy: KeepLocationPolicy,
    pub _of: std::marker::PhantomData<(T, WeaknessPolicy)>,
}

#[cfg(feature = "unittests")]
pub type BasicCrossThreadPersistent_GCed_1_85ff =
    BasicCrossThreadPersistent<GCed<1>, StrongCrossThreadPersistentPolicy>;

#[cfg(feature = "unittests")]
pub type BasicCrossThreadPersistent_GCed_1_1c30 = BasicCrossThreadPersistent<GCed<1>, WeakCrossThreadPersistentPolicy>;

impl<T: Copy> BasicCrossThreadPersistent<T, StrongCrossThreadPersistentPolicy> {
    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn internal_dtor_cf0ff(this: *mut Self) {
        //  This implements fast path for destroying empty/sentinel.
        //
        // Simplified version of `AssignUnsafe()` to allow calling without a
        // complete type `T`. Uses double-checked locking with a simple thread-safe
        // check for a valid handle based on a node.
        if !CrossThreadPersistentBase::GetNodeSafe(this as *const CrossThreadPersistentBase).is_null() {
            rt::local!(guard, PersistentRegionLock);
            PersistentRegionLock::ctor(guard);
            let _guard = rt::guard(guard);
            let old_value = PersistentBase::GetValue(&raw const (*this).base_CrossThreadPersistentBase.base);
            // The fast path check (GetNodeSafe()) does not acquire the lock. Recheck
            // validity while holding the lock to ensure the reference has not been
            // cleared.
            if Self::IsValid(old_value) {
                let region = StrongCrossThreadPersistentPolicy::GetPersistentRegion(old_value);
                CrossThreadPersistentRegion::FreeNode(
                    region,
                    PersistentBase::GetNode(&raw const (*this).base_CrossThreadPersistentBase.base),
                );
                PersistentBase::SetNode(
                    &raw mut (*this).base_CrossThreadPersistentBase.base,
                    std::ptr::null_mut::<PersistentNode>(),
                );
            }
        }
        // No need to call SetValue() as the handle is not used anymore. This can
        // leave behind stale sentinel values but will always destroy the underlying
        // node.
    }
}

impl<T: Copy> BasicCrossThreadPersistent<T, WeakCrossThreadPersistentPolicy> {
    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn internal_dtor_7466d(this: *mut Self) {
        //  This implements fast path for destroying empty/sentinel.
        //
        // Simplified version of `AssignUnsafe()` to allow calling without a
        // complete type `T`. Uses double-checked locking with a simple thread-safe
        // check for a valid handle based on a node.
        if !CrossThreadPersistentBase::GetNodeSafe(this as *const CrossThreadPersistentBase).is_null() {
            rt::local!(guard, PersistentRegionLock);
            PersistentRegionLock::ctor(guard);
            let _guard = rt::guard(guard);
            let old_value = PersistentBase::GetValue(&raw const (*this).base_CrossThreadPersistentBase.base);
            // The fast path check (GetNodeSafe()) does not acquire the lock. Recheck
            // validity while holding the lock to ensure the reference has not been
            // cleared.
            if Self::IsValid(old_value) {
                let region = WeakCrossThreadPersistentPolicy::GetPersistentRegion(old_value);
                CrossThreadPersistentRegion::FreeNode(
                    region,
                    PersistentBase::GetNode(&raw const (*this).base_CrossThreadPersistentBase.base),
                );
                PersistentBase::SetNode(
                    &raw mut (*this).base_CrossThreadPersistentBase.base,
                    std::ptr::null_mut::<PersistentNode>(),
                );
            }
        }
        // No need to call SetValue() as the handle is not used anymore. This can
        // leave behind stale sentinel values but will always destroy the underlying
        // node.
    }

    #[inline]
    pub unsafe fn ClearFromGC(this: *const Self) {
        if Self::IsValid(CrossThreadPersistentBase::GetValueFromGC(this as *const CrossThreadPersistentBase)) {
            CrossThreadPersistentRegion::FreeNode(
                WeakCrossThreadPersistentPolicy::GetPersistentRegion(CrossThreadPersistentBase::GetValueFromGC(
                    this as *const CrossThreadPersistentBase,
                )),
                CrossThreadPersistentBase::GetNodeFromGC(this as *const CrossThreadPersistentBase),
            );
            CrossThreadPersistentBase::ClearFromGC(this as *const CrossThreadPersistentBase);
        }
    }
}

impl<T: Copy, WeaknessPolicy: Copy> BasicCrossThreadPersistent<T, WeaknessPolicy> {
    #[inline]
    pub unsafe fn new(loc: SourceLocation) -> Self {
        Self {
            base_CrossThreadPersistentBase: CrossThreadPersistentBase::new(),
            base_KeepLocationPolicy: KeepLocationPolicy::new_SourceLocation(loc),
            _of: std::marker::PhantomData,
        }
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
    pub unsafe fn internal_Get_const_0c7f7(this: *const Self) -> *mut T {
        PersistentBase::GetValue(&raw const (*this).base_CrossThreadPersistentBase.base) as *mut T
    }

    /// *
    /// Conversio to boolean.
    ///
    /// Note: **Not thread-safe.**
    ///
    /// \returns true if an actual object has been stored and false otherwise.
    #[inline]
    pub unsafe fn to_bool(this: *const Self) -> bool { !Self::internal_Get_const_0c7f7(this).is_null() }

    #[inline]
    pub unsafe fn IsValid(ptr: *const rt::c_void) -> bool {
        !ptr.is_null() && ptr != kSentinelPointer.to_void_ptr_const_void()
    }

    #[inline]
    pub unsafe fn LocationFromGC(this: *const Self) -> SourceLocation {
        (*this).base_KeepLocationPolicy.LocationFromGC()
    }

    /// See Get() for details.
    #[inline]
    pub unsafe fn internal_GetFromGC_const_48e9f(this: *const Self) -> *mut T {
        CrossThreadPersistentBase::GetValueFromGC(this as *const CrossThreadPersistentBase) as *mut T
    }
}

#[cfg(feature = "unittests")]
impl<WeaknessPolicy: Copy>
    BasicCrossThreadPersistent<crate::test_::unittests::heap::cppgc::persistent_family_unittest::GCed, WeaknessPolicy>
{
    #[inline]
    pub unsafe fn new_mutrtcvoid(p1: *mut rt::c_void, loc: SourceLocation) -> Self {
        Self {
            base_CrossThreadPersistentBase: CrossThreadPersistentBase::new(),
            base_KeepLocationPolicy: KeepLocationPolicy::new_SourceLocation(loc),
            _of: std::marker::PhantomData,
        }
    }

    #[inline]
    pub unsafe fn new_SentinelPointer(s: SentinelPointer, loc: SourceLocation) -> Self {
        Self {
            base_CrossThreadPersistentBase: CrossThreadPersistentBase::new_void_ptr(s.to_void_ptr_const_void()),
            base_KeepLocationPolicy: KeepLocationPolicy::new_SourceLocation(loc),
            _of: std::marker::PhantomData,
        }
    }

    #[inline]
    pub unsafe fn internal_Get_const_f6431(
        this: *const Self,
    ) -> *const crate::test_::unittests::heap::cppgc::persistent_family_unittest::GCed {
        PersistentBase::GetValue(&raw const (*this).base_CrossThreadPersistentBase.base)
            as *const crate::test_::unittests::heap::cppgc::persistent_family_unittest::GCed
    }

    /// *
    /// Conversion to object of type T.
    ///
    /// Note: **Not thread-safe.**
    ///
    /// \returns the object.
    #[inline]
    pub unsafe fn to_GCed_ptr(
        this: *const Self,
    ) -> *mut crate::test_::unittests::heap::cppgc::persistent_family_unittest::GCed {
        Self::internal_Get_const_0c7f7(this)
    }

    #[inline]
    pub unsafe fn internal_GetFromGC_const_8b067(
        this: *const Self,
    ) -> *const crate::test_::unittests::heap::cppgc::persistent_family_unittest::GCed {
        CrossThreadPersistentBase::GetValueFromGC(this as *const CrossThreadPersistentBase)
            as *const crate::test_::unittests::heap::cppgc::persistent_family_unittest::GCed
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BasicCrossThreadPersistent_UnsafeCtorTag<WeaknessPolicy> {
    pub _empty: u8,
    pub _of: std::marker::PhantomData<WeaknessPolicy>,
}

#[cfg(feature = "unittests")]
impl
    BasicCrossThreadPersistent<
        crate::test_::unittests::heap::cppgc::persistent_family_unittest::GCed,
        StrongCrossThreadPersistentPolicy,
    >
{
    #[inline]
    pub unsafe fn internal_ctor_T_SourceLocation_151_83485<MemberBarrierPolicy: Copy, MemberWeaknessTag: Copy>(
        this: *mut Self,
        member: BasicMember<
            crate::test_::unittests::heap::cppgc::persistent_family_unittest::GCed,
            MemberBarrierPolicy,
            MemberWeaknessTag,
            DisabledCheckingPolicy,
            CompressedPointer,
        >,
        loc: SourceLocation,
    ) {
        BasicCrossThreadPersistent::<
            crate::test_::unittests::heap::cppgc::persistent_family_unittest::GCed,
            StrongCrossThreadPersistentPolicy,
        >::internal_ctor_GCed_ptr_SourceLocation_a197e(
            this,
            BasicMember::<
                crate::test_::unittests::heap::cppgc::persistent_family_unittest::GCed,
                MemberBarrierPolicy,
                MemberWeaknessTag,
                DisabledCheckingPolicy,
                CompressedPointer,
            >::internal_Get_const_8bca7(&raw const member),
            loc,
        );
    }

    /// Assignment from member.
    #[inline]
    pub unsafe fn internal_op_assign_T_232_19e6b<MemberBarrierPolicy: Copy, MemberWeaknessTag: Copy>(
        this: *mut Self,
        member: BasicMember<
            crate::test_::unittests::heap::cppgc::persistent_family_unittest::GCed,
            MemberBarrierPolicy,
            MemberWeaknessTag,
            DisabledCheckingPolicy,
            CompressedPointer,
        >,
    ) -> *mut Self {
        BasicCrossThreadPersistent::<
            crate::test_::unittests::heap::cppgc::persistent_family_unittest::GCed,
            StrongCrossThreadPersistentPolicy,
        >::internal_op_assign_GCed_ptr_870b3(
            this,
            BasicMember::<
                crate::test_::unittests::heap::cppgc::persistent_family_unittest::GCed,
                MemberBarrierPolicy,
                MemberWeaknessTag,
                DisabledCheckingPolicy,
                CompressedPointer,
            >::internal_Get_const_8bca7(&raw const member),
        )
    }
}

#[cfg(feature = "unittests")]
impl
    BasicCrossThreadPersistent<
        crate::test_::unittests::heap::cppgc::persistent_family_unittest::GCed,
        WeakCrossThreadPersistentPolicy,
    >
{
    #[inline]
    pub unsafe fn internal_ctor_T_SourceLocation_151_ba1af<MemberBarrierPolicy: Copy, MemberWeaknessTag: Copy>(
        this: *mut Self,
        member: BasicMember<
            crate::test_::unittests::heap::cppgc::persistent_family_unittest::GCed,
            MemberBarrierPolicy,
            MemberWeaknessTag,
            DisabledCheckingPolicy,
            CompressedPointer,
        >,
        loc: SourceLocation,
    ) {
        BasicCrossThreadPersistent::<
            crate::test_::unittests::heap::cppgc::persistent_family_unittest::GCed,
            WeakCrossThreadPersistentPolicy,
        >::internal_ctor_GCed_ptr_SourceLocation_690d0(
            this,
            BasicMember::<
                crate::test_::unittests::heap::cppgc::persistent_family_unittest::GCed,
                MemberBarrierPolicy,
                MemberWeaknessTag,
                DisabledCheckingPolicy,
                CompressedPointer,
            >::internal_Get_const_8bca7(&raw const member),
            loc,
        );
    }

    #[inline]
    pub unsafe fn internal_op_assign_T_232_099e1<MemberBarrierPolicy: Copy, MemberWeaknessTag: Copy>(
        this: *mut Self,
        member: BasicMember<
            crate::test_::unittests::heap::cppgc::persistent_family_unittest::GCed,
            MemberBarrierPolicy,
            MemberWeaknessTag,
            DisabledCheckingPolicy,
            CompressedPointer,
        >,
    ) -> *mut Self {
        BasicCrossThreadPersistent::<
            crate::test_::unittests::heap::cppgc::persistent_family_unittest::GCed,
            WeakCrossThreadPersistentPolicy,
        >::internal_op_assign_GCed_ptr_b89f4(
            this,
            BasicMember::<
                crate::test_::unittests::heap::cppgc::persistent_family_unittest::GCed,
                MemberBarrierPolicy,
                MemberWeaknessTag,
                DisabledCheckingPolicy,
                CompressedPointer,
            >::internal_Get_const_8bca7(&raw const member),
        )
    }
}

#[cfg(feature = "unittests")]
impl<WeaknessPolicy: Copy> BasicCrossThreadPersistent<DerivedGCed, WeaknessPolicy> {
    #[inline]
    pub unsafe fn to_DerivedGCed_ptr(this: *const Self) -> *mut DerivedGCed { Self::internal_Get_const_0c7f7(this) }
}
