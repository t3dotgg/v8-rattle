// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From include/cppgc/cross-thread-persistent.h

use crate::include::cppgc::cross_thread_persistent::CrossThreadPersistentBase;
use crate::include::cppgc::internal::persistent_node::{CrossThreadPersistentRegion, PersistentNode, PersistentRegionLock};
use crate::include::cppgc::internal::pointer_policies::{
    KeepLocationPolicy, StrongCrossThreadPersistentPolicy, WeakCrossThreadPersistentPolicy,
};
use crate::include::cppgc::persistent::PersistentBase;
use crate::include::cppgc::sentinel_pointer::{SentinelPointer, kSentinelPointer};
use crate::include::cppgc::visitor::RootVisitor;
use crate::include::v8_source_location::SourceLocation;
use crate::lib::source_location::source_location;
use crate::test_::unittests::copies::include::cppgc::member::{
    BasicMember_GCed_1d24, BasicMember_GCed_2600, BasicMember_GCed_d180,
};
use crate::test_::unittests::copies::lib::source_location::{
    __Cr_source_location___impl_value_342a6, __Cr_source_location___impl_value_7cff5,
    __Cr_source_location___impl_value_f0b83,
};
use crate::test_::unittests::heap::cppgc::heap_unittest::{Cloner_CrossThreadPersistent, Cloner_WeakCrossThreadPersistent};
use crate::test_::unittests::heap::cppgc::persistent_family_unittest::{Child, DerivedGCed, GCed, Parent};
use crate::test_::unittests::heap::cppgc::sweeper_unittest::GCed_1;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BasicCrossThreadPersistent_const_GCed_4fa2 {
    pub base_CrossThreadPersistentBase: CrossThreadPersistentBase,
    pub base_KeepLocationPolicy: KeepLocationPolicy,
}

impl rt::Destroy for BasicCrossThreadPersistent_const_GCed_4fa2 {
    #[inline(always)]
    unsafe fn destroy(this: *mut BasicCrossThreadPersistent_const_GCed_4fa2) {
        BasicCrossThreadPersistent_const_GCed_4fa2::dtor(this)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BasicCrossThreadPersistent_const_GCed_1d10 {
    pub base_CrossThreadPersistentBase: CrossThreadPersistentBase,
    pub base_KeepLocationPolicy: KeepLocationPolicy,
}

impl rt::Destroy for BasicCrossThreadPersistent_const_GCed_1d10 {
    #[inline(always)]
    unsafe fn destroy(this: *mut BasicCrossThreadPersistent_const_GCed_1d10) {
        BasicCrossThreadPersistent_const_GCed_1d10::dtor(this)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BasicCrossThreadPersistent_Child_5888 {
    pub base_CrossThreadPersistentBase: CrossThreadPersistentBase,
    pub base_KeepLocationPolicy: KeepLocationPolicy,
}

impl rt::Destroy for BasicCrossThreadPersistent_Child_5888 {
    #[inline(always)]
    unsafe fn destroy(this: *mut BasicCrossThreadPersistent_Child_5888) {
        BasicCrossThreadPersistent_Child_5888::dtor(this)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BasicCrossThreadPersistent_Child_e950 {
    pub base_CrossThreadPersistentBase: CrossThreadPersistentBase,
    pub base_KeepLocationPolicy: KeepLocationPolicy,
}

impl rt::Destroy for BasicCrossThreadPersistent_Child_e950 {
    #[inline(always)]
    unsafe fn destroy(this: *mut BasicCrossThreadPersistent_Child_e950) {
        BasicCrossThreadPersistent_Child_e950::dtor(this)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BasicCrossThreadPersistent_cf97 {
    pub base_CrossThreadPersistentBase: CrossThreadPersistentBase,
    pub base_KeepLocationPolicy: KeepLocationPolicy,
}

impl rt::Destroy for BasicCrossThreadPersistent_cf97 {
    #[inline(always)]
    unsafe fn destroy(this: *mut BasicCrossThreadPersistent_cf97) { BasicCrossThreadPersistent_cf97::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BasicCrossThreadPersistent_3b10 {
    pub base_CrossThreadPersistentBase: CrossThreadPersistentBase,
    pub base_KeepLocationPolicy: KeepLocationPolicy,
}

impl rt::Destroy for BasicCrossThreadPersistent_3b10 {
    #[inline(always)]
    unsafe fn destroy(this: *mut BasicCrossThreadPersistent_3b10) { BasicCrossThreadPersistent_3b10::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BasicCrossThreadPersistent_DerivedGCed_74c2 {
    pub base_CrossThreadPersistentBase: CrossThreadPersistentBase,
    pub base_KeepLocationPolicy: KeepLocationPolicy,
}

impl rt::Destroy for BasicCrossThreadPersistent_DerivedGCed_74c2 {
    #[inline(always)]
    unsafe fn destroy(this: *mut BasicCrossThreadPersistent_DerivedGCed_74c2) {
        BasicCrossThreadPersistent_DerivedGCed_74c2::dtor(this)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BasicCrossThreadPersistent_DerivedGCed_7de3 {
    pub base_CrossThreadPersistentBase: CrossThreadPersistentBase,
    pub base_KeepLocationPolicy: KeepLocationPolicy,
}

impl rt::Destroy for BasicCrossThreadPersistent_DerivedGCed_7de3 {
    #[inline(always)]
    unsafe fn destroy(this: *mut BasicCrossThreadPersistent_DerivedGCed_7de3) {
        BasicCrossThreadPersistent_DerivedGCed_7de3::dtor(this)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BasicCrossThreadPersistent_GCed_9b4e {
    pub base_CrossThreadPersistentBase: CrossThreadPersistentBase,
    pub base_KeepLocationPolicy: KeepLocationPolicy,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BasicCrossThreadPersistent_GCed_69a7 {
    pub base_CrossThreadPersistentBase: CrossThreadPersistentBase,
    pub base_KeepLocationPolicy: KeepLocationPolicy,
}

impl rt::Destroy for BasicCrossThreadPersistent_GCed_9b4e {
    #[inline(always)]
    unsafe fn destroy(this: *mut BasicCrossThreadPersistent_GCed_9b4e) {
        BasicCrossThreadPersistent_GCed_9b4e::dtor(this)
    }
}

impl rt::Destroy for BasicCrossThreadPersistent_GCed_69a7 {
    #[inline(always)]
    unsafe fn destroy(this: *mut BasicCrossThreadPersistent_GCed_69a7) {
        BasicCrossThreadPersistent_GCed_69a7::dtor(this)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BasicCrossThreadPersistent_GCed_e4e9 {
    pub base_CrossThreadPersistentBase: CrossThreadPersistentBase,
    pub base_KeepLocationPolicy: KeepLocationPolicy,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BasicCrossThreadPersistent_GCed_7daa {
    pub base_CrossThreadPersistentBase: CrossThreadPersistentBase,
    pub base_KeepLocationPolicy: KeepLocationPolicy,
}

impl rt::Destroy for BasicCrossThreadPersistent_GCed_e4e9 {
    #[inline(always)]
    unsafe fn destroy(this: *mut BasicCrossThreadPersistent_GCed_e4e9) {
        BasicCrossThreadPersistent_GCed_e4e9::dtor(this)
    }
}

impl rt::Destroy for BasicCrossThreadPersistent_GCed_7daa {
    #[inline(always)]
    unsafe fn destroy(this: *mut BasicCrossThreadPersistent_GCed_7daa) {
        BasicCrossThreadPersistent_GCed_7daa::dtor(this)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BasicCrossThreadPersistent_GCed_1_85ff {
    pub base_CrossThreadPersistentBase: CrossThreadPersistentBase,
    pub base_KeepLocationPolicy: KeepLocationPolicy,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BasicCrossThreadPersistent_GCed_1_1c30 {
    pub base_CrossThreadPersistentBase: CrossThreadPersistentBase,
    pub base_KeepLocationPolicy: KeepLocationPolicy,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BasicCrossThreadPersistent_IncompleteType_40b0 {
    pub base_CrossThreadPersistentBase: CrossThreadPersistentBase,
    pub base_KeepLocationPolicy: KeepLocationPolicy,
}

impl rt::Destroy for BasicCrossThreadPersistent_IncompleteType_40b0 {
    #[inline(always)]
    unsafe fn destroy(this: *mut BasicCrossThreadPersistent_IncompleteType_40b0) {
        BasicCrossThreadPersistent_IncompleteType_40b0::dtor(this)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BasicCrossThreadPersistent_IncompleteType_162e {
    pub base_CrossThreadPersistentBase: CrossThreadPersistentBase,
    pub base_KeepLocationPolicy: KeepLocationPolicy,
}

impl rt::Destroy for BasicCrossThreadPersistent_IncompleteType_162e {
    #[inline(always)]
    unsafe fn destroy(this: *mut BasicCrossThreadPersistent_IncompleteType_162e) {
        BasicCrossThreadPersistent_IncompleteType_162e::dtor(this)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BasicCrossThreadPersistent_Parent_a029 {
    pub base_CrossThreadPersistentBase: CrossThreadPersistentBase,
    pub base_KeepLocationPolicy: KeepLocationPolicy,
}

impl rt::Destroy for BasicCrossThreadPersistent_Parent_a029 {
    #[inline(always)]
    unsafe fn destroy(this: *mut BasicCrossThreadPersistent_Parent_a029) {
        BasicCrossThreadPersistent_Parent_a029::dtor(this)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BasicCrossThreadPersistent_Parent_05db {
    pub base_CrossThreadPersistentBase: CrossThreadPersistentBase,
    pub base_KeepLocationPolicy: KeepLocationPolicy,
}

impl rt::Destroy for BasicCrossThreadPersistent_Parent_05db {
    #[inline(always)]
    unsafe fn destroy(this: *mut BasicCrossThreadPersistent_Parent_05db) {
        BasicCrossThreadPersistent_Parent_05db::dtor(this)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BasicCrossThreadPersistent_GCed_74bc {
    pub base_CrossThreadPersistentBase: CrossThreadPersistentBase,
    pub base_KeepLocationPolicy: KeepLocationPolicy,
}

impl rt::Destroy for BasicCrossThreadPersistent_GCed_74bc {
    #[inline(always)]
    unsafe fn destroy(this: *mut BasicCrossThreadPersistent_GCed_74bc) {
        BasicCrossThreadPersistent_GCed_74bc::dtor(this)
    }
}

impl BasicCrossThreadPersistent_const_GCed_4fa2 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        //  This implements fast path for destroying empty/sentinel.
        //
        // Simplified version of `AssignUnsafe()` to allow calling without a
        // complete type `T`. Uses double-checked locking with a simple thread-safe
        // check for a valid handle based on a node.
        if !CrossThreadPersistentBase::GetNodeSafe(this as *const CrossThreadPersistentBase).is_null() {
            let mut guard = rt::room!(PersistentRegionLock);
            PersistentRegionLock::ctor(&raw mut guard);
            let _guard = rt::guard(&raw mut guard);
            let old_value = PersistentBase::GetValue(&raw const (*this).base_CrossThreadPersistentBase.base);
            // The fast path check (GetNodeSafe()) does not acquire the lock. Recheck
            // validity while holding the lock to ensure the reference has not been
            // cleared.
            if Self::IsValid(old_value) {
                let region: *mut CrossThreadPersistentRegion =
                    StrongCrossThreadPersistentPolicy::GetPersistentRegion(old_value);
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
    }
}

impl BasicCrossThreadPersistent_const_GCed_1d10 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        //  This implements fast path for destroying empty/sentinel.
        //
        // Simplified version of `AssignUnsafe()` to allow calling without a
        // complete type `T`. Uses double-checked locking with a simple thread-safe
        // check for a valid handle based on a node.
        if !CrossThreadPersistentBase::GetNodeSafe(this as *const CrossThreadPersistentBase).is_null() {
            let mut guard = rt::room!(PersistentRegionLock);
            PersistentRegionLock::ctor(&raw mut guard);
            let _guard = rt::guard(&raw mut guard);
            let old_value = PersistentBase::GetValue(&raw const (*this).base_CrossThreadPersistentBase.base);
            // The fast path check (GetNodeSafe()) does not acquire the lock. Recheck
            // validity while holding the lock to ensure the reference has not been
            // cleared.
            if Self::IsValid(old_value) {
                let region: *mut CrossThreadPersistentRegion =
                    WeakCrossThreadPersistentPolicy::GetPersistentRegion(old_value);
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
    }
}

impl BasicCrossThreadPersistent_Child_5888 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        //  This implements fast path for destroying empty/sentinel.
        //
        // Simplified version of `AssignUnsafe()` to allow calling without a
        // complete type `T`. Uses double-checked locking with a simple thread-safe
        // check for a valid handle based on a node.
        if !CrossThreadPersistentBase::GetNodeSafe(this as *const CrossThreadPersistentBase).is_null() {
            let mut guard = rt::room!(PersistentRegionLock);
            PersistentRegionLock::ctor(&raw mut guard);
            let _guard = rt::guard(&raw mut guard);
            let old_value = PersistentBase::GetValue(&raw const (*this).base_CrossThreadPersistentBase.base);
            // The fast path check (GetNodeSafe()) does not acquire the lock. Recheck
            // validity while holding the lock to ensure the reference has not been
            // cleared.
            if Self::IsValid(old_value) {
                let region: *mut CrossThreadPersistentRegion =
                    StrongCrossThreadPersistentPolicy::GetPersistentRegion(old_value);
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
    }
}

impl BasicCrossThreadPersistent_Child_e950 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        //  This implements fast path for destroying empty/sentinel.
        //
        // Simplified version of `AssignUnsafe()` to allow calling without a
        // complete type `T`. Uses double-checked locking with a simple thread-safe
        // check for a valid handle based on a node.
        if !CrossThreadPersistentBase::GetNodeSafe(this as *const CrossThreadPersistentBase).is_null() {
            let mut guard = rt::room!(PersistentRegionLock);
            PersistentRegionLock::ctor(&raw mut guard);
            let _guard = rt::guard(&raw mut guard);
            let old_value = PersistentBase::GetValue(&raw const (*this).base_CrossThreadPersistentBase.base);
            // The fast path check (GetNodeSafe()) does not acquire the lock. Recheck
            // validity while holding the lock to ensure the reference has not been
            // cleared.
            if Self::IsValid(old_value) {
                let region: *mut CrossThreadPersistentRegion =
                    WeakCrossThreadPersistentPolicy::GetPersistentRegion(old_value);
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
    }
}

impl BasicCrossThreadPersistent_cf97 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        //  This implements fast path for destroying empty/sentinel.
        //
        // Simplified version of `AssignUnsafe()` to allow calling without a
        // complete type `T`. Uses double-checked locking with a simple thread-safe
        // check for a valid handle based on a node.
        if !CrossThreadPersistentBase::GetNodeSafe(this as *const CrossThreadPersistentBase).is_null() {
            let mut guard = rt::room!(PersistentRegionLock);
            PersistentRegionLock::ctor(&raw mut guard);
            let _guard = rt::guard(&raw mut guard);
            let old_value = PersistentBase::GetValue(&raw const (*this).base_CrossThreadPersistentBase.base);
            // The fast path check (GetNodeSafe()) does not acquire the lock. Recheck
            // validity while holding the lock to ensure the reference has not been
            // cleared.
            if Self::IsValid(old_value) {
                let region: *mut CrossThreadPersistentRegion =
                    StrongCrossThreadPersistentPolicy::GetPersistentRegion(old_value);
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
    }
}

impl BasicCrossThreadPersistent_3b10 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        //  This implements fast path for destroying empty/sentinel.
        //
        // Simplified version of `AssignUnsafe()` to allow calling without a
        // complete type `T`. Uses double-checked locking with a simple thread-safe
        // check for a valid handle based on a node.
        if !CrossThreadPersistentBase::GetNodeSafe(this as *const CrossThreadPersistentBase).is_null() {
            let mut guard = rt::room!(PersistentRegionLock);
            PersistentRegionLock::ctor(&raw mut guard);
            let _guard = rt::guard(&raw mut guard);
            let old_value = PersistentBase::GetValue(&raw const (*this).base_CrossThreadPersistentBase.base);
            // The fast path check (GetNodeSafe()) does not acquire the lock. Recheck
            // validity while holding the lock to ensure the reference has not been
            // cleared.
            if Self::IsValid(old_value) {
                let region: *mut CrossThreadPersistentRegion =
                    WeakCrossThreadPersistentPolicy::GetPersistentRegion(old_value);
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
    }
}

impl BasicCrossThreadPersistent_DerivedGCed_74c2 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        //  This implements fast path for destroying empty/sentinel.
        //
        // Simplified version of `AssignUnsafe()` to allow calling without a
        // complete type `T`. Uses double-checked locking with a simple thread-safe
        // check for a valid handle based on a node.
        if !CrossThreadPersistentBase::GetNodeSafe(this as *const CrossThreadPersistentBase).is_null() {
            let mut guard = rt::room!(PersistentRegionLock);
            PersistentRegionLock::ctor(&raw mut guard);
            let _guard = rt::guard(&raw mut guard);
            let old_value = PersistentBase::GetValue(&raw const (*this).base_CrossThreadPersistentBase.base);
            // The fast path check (GetNodeSafe()) does not acquire the lock. Recheck
            // validity while holding the lock to ensure the reference has not been
            // cleared.
            if Self::IsValid(old_value) {
                let region: *mut CrossThreadPersistentRegion =
                    StrongCrossThreadPersistentPolicy::GetPersistentRegion(old_value);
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
    }
}

impl BasicCrossThreadPersistent_DerivedGCed_7de3 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        //  This implements fast path for destroying empty/sentinel.
        //
        // Simplified version of `AssignUnsafe()` to allow calling without a
        // complete type `T`. Uses double-checked locking with a simple thread-safe
        // check for a valid handle based on a node.
        if !CrossThreadPersistentBase::GetNodeSafe(this as *const CrossThreadPersistentBase).is_null() {
            let mut guard = rt::room!(PersistentRegionLock);
            PersistentRegionLock::ctor(&raw mut guard);
            let _guard = rt::guard(&raw mut guard);
            let old_value = PersistentBase::GetValue(&raw const (*this).base_CrossThreadPersistentBase.base);
            // The fast path check (GetNodeSafe()) does not acquire the lock. Recheck
            // validity while holding the lock to ensure the reference has not been
            // cleared.
            if Self::IsValid(old_value) {
                let region: *mut CrossThreadPersistentRegion =
                    WeakCrossThreadPersistentPolicy::GetPersistentRegion(old_value);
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
    }
}

impl BasicCrossThreadPersistent_GCed_9b4e {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        //  This implements fast path for destroying empty/sentinel.
        //
        // Simplified version of `AssignUnsafe()` to allow calling without a
        // complete type `T`. Uses double-checked locking with a simple thread-safe
        // check for a valid handle based on a node.
        if !CrossThreadPersistentBase::GetNodeSafe(this as *const CrossThreadPersistentBase).is_null() {
            let mut guard = rt::room!(PersistentRegionLock);
            PersistentRegionLock::ctor(&raw mut guard);
            let _guard = rt::guard(&raw mut guard);
            let old_value = PersistentBase::GetValue(&raw const (*this).base_CrossThreadPersistentBase.base);
            // The fast path check (GetNodeSafe()) does not acquire the lock. Recheck
            // validity while holding the lock to ensure the reference has not been
            // cleared.
            if Self::IsValid(old_value) {
                let region: *mut CrossThreadPersistentRegion =
                    StrongCrossThreadPersistentPolicy::GetPersistentRegion(old_value);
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
    }
}

impl BasicCrossThreadPersistent_GCed_69a7 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        //  This implements fast path for destroying empty/sentinel.
        //
        // Simplified version of `AssignUnsafe()` to allow calling without a
        // complete type `T`. Uses double-checked locking with a simple thread-safe
        // check for a valid handle based on a node.
        if !CrossThreadPersistentBase::GetNodeSafe(this as *const CrossThreadPersistentBase).is_null() {
            let mut guard = rt::room!(PersistentRegionLock);
            PersistentRegionLock::ctor(&raw mut guard);
            let _guard = rt::guard(&raw mut guard);
            let old_value = PersistentBase::GetValue(&raw const (*this).base_CrossThreadPersistentBase.base);
            // The fast path check (GetNodeSafe()) does not acquire the lock. Recheck
            // validity while holding the lock to ensure the reference has not been
            // cleared.
            if Self::IsValid(old_value) {
                let region: *mut CrossThreadPersistentRegion =
                    StrongCrossThreadPersistentPolicy::GetPersistentRegion(old_value);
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
    }
}

impl BasicCrossThreadPersistent_GCed_e4e9 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        //  This implements fast path for destroying empty/sentinel.
        //
        // Simplified version of `AssignUnsafe()` to allow calling without a
        // complete type `T`. Uses double-checked locking with a simple thread-safe
        // check for a valid handle based on a node.
        if !CrossThreadPersistentBase::GetNodeSafe(this as *const CrossThreadPersistentBase).is_null() {
            let mut guard = rt::room!(PersistentRegionLock);
            PersistentRegionLock::ctor(&raw mut guard);
            let _guard = rt::guard(&raw mut guard);
            let old_value = PersistentBase::GetValue(&raw const (*this).base_CrossThreadPersistentBase.base);
            // The fast path check (GetNodeSafe()) does not acquire the lock. Recheck
            // validity while holding the lock to ensure the reference has not been
            // cleared.
            if Self::IsValid(old_value) {
                let region: *mut CrossThreadPersistentRegion =
                    WeakCrossThreadPersistentPolicy::GetPersistentRegion(old_value);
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
    }
}

impl BasicCrossThreadPersistent_GCed_7daa {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        //  This implements fast path for destroying empty/sentinel.
        //
        // Simplified version of `AssignUnsafe()` to allow calling without a
        // complete type `T`. Uses double-checked locking with a simple thread-safe
        // check for a valid handle based on a node.
        if !CrossThreadPersistentBase::GetNodeSafe(this as *const CrossThreadPersistentBase).is_null() {
            let mut guard = rt::room!(PersistentRegionLock);
            PersistentRegionLock::ctor(&raw mut guard);
            let _guard = rt::guard(&raw mut guard);
            let old_value = PersistentBase::GetValue(&raw const (*this).base_CrossThreadPersistentBase.base);
            // The fast path check (GetNodeSafe()) does not acquire the lock. Recheck
            // validity while holding the lock to ensure the reference has not been
            // cleared.
            if Self::IsValid(old_value) {
                let region: *mut CrossThreadPersistentRegion =
                    WeakCrossThreadPersistentPolicy::GetPersistentRegion(old_value);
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
    }
}

impl BasicCrossThreadPersistent_GCed_1_85ff {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        //  This implements fast path for destroying empty/sentinel.
        //
        // Simplified version of `AssignUnsafe()` to allow calling without a
        // complete type `T`. Uses double-checked locking with a simple thread-safe
        // check for a valid handle based on a node.
        if !CrossThreadPersistentBase::GetNodeSafe(this as *const CrossThreadPersistentBase).is_null() {
            let mut guard = rt::room!(PersistentRegionLock);
            PersistentRegionLock::ctor(&raw mut guard);
            let _guard = rt::guard(&raw mut guard);
            let old_value = PersistentBase::GetValue(&raw const (*this).base_CrossThreadPersistentBase.base);
            // The fast path check (GetNodeSafe()) does not acquire the lock. Recheck
            // validity while holding the lock to ensure the reference has not been
            // cleared.
            if Self::IsValid(old_value) {
                let region: *mut CrossThreadPersistentRegion =
                    StrongCrossThreadPersistentPolicy::GetPersistentRegion(old_value);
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
    }
}

impl BasicCrossThreadPersistent_GCed_1_1c30 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        //  This implements fast path for destroying empty/sentinel.
        //
        // Simplified version of `AssignUnsafe()` to allow calling without a
        // complete type `T`. Uses double-checked locking with a simple thread-safe
        // check for a valid handle based on a node.
        if !CrossThreadPersistentBase::GetNodeSafe(this as *const CrossThreadPersistentBase).is_null() {
            let mut guard = rt::room!(PersistentRegionLock);
            PersistentRegionLock::ctor(&raw mut guard);
            let _guard = rt::guard(&raw mut guard);
            let old_value = PersistentBase::GetValue(&raw const (*this).base_CrossThreadPersistentBase.base);
            // The fast path check (GetNodeSafe()) does not acquire the lock. Recheck
            // validity while holding the lock to ensure the reference has not been
            // cleared.
            if Self::IsValid(old_value) {
                let region: *mut CrossThreadPersistentRegion =
                    WeakCrossThreadPersistentPolicy::GetPersistentRegion(old_value);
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
    }
}

impl BasicCrossThreadPersistent_IncompleteType_40b0 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        //  This implements fast path for destroying empty/sentinel.
        //
        // Simplified version of `AssignUnsafe()` to allow calling without a
        // complete type `T`. Uses double-checked locking with a simple thread-safe
        // check for a valid handle based on a node.
        if !CrossThreadPersistentBase::GetNodeSafe(this as *const CrossThreadPersistentBase).is_null() {
            let mut guard = rt::room!(PersistentRegionLock);
            PersistentRegionLock::ctor(&raw mut guard);
            let _guard = rt::guard(&raw mut guard);
            let old_value = PersistentBase::GetValue(&raw const (*this).base_CrossThreadPersistentBase.base);
            // The fast path check (GetNodeSafe()) does not acquire the lock. Recheck
            // validity while holding the lock to ensure the reference has not been
            // cleared.
            if Self::IsValid(old_value) {
                let region: *mut CrossThreadPersistentRegion =
                    StrongCrossThreadPersistentPolicy::GetPersistentRegion(old_value);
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
    }
}

impl BasicCrossThreadPersistent_IncompleteType_162e {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        //  This implements fast path for destroying empty/sentinel.
        //
        // Simplified version of `AssignUnsafe()` to allow calling without a
        // complete type `T`. Uses double-checked locking with a simple thread-safe
        // check for a valid handle based on a node.
        if !CrossThreadPersistentBase::GetNodeSafe(this as *const CrossThreadPersistentBase).is_null() {
            let mut guard = rt::room!(PersistentRegionLock);
            PersistentRegionLock::ctor(&raw mut guard);
            let _guard = rt::guard(&raw mut guard);
            let old_value = PersistentBase::GetValue(&raw const (*this).base_CrossThreadPersistentBase.base);
            // The fast path check (GetNodeSafe()) does not acquire the lock. Recheck
            // validity while holding the lock to ensure the reference has not been
            // cleared.
            if Self::IsValid(old_value) {
                let region: *mut CrossThreadPersistentRegion =
                    WeakCrossThreadPersistentPolicy::GetPersistentRegion(old_value);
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
    }
}

impl BasicCrossThreadPersistent_Parent_a029 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        //  This implements fast path for destroying empty/sentinel.
        //
        // Simplified version of `AssignUnsafe()` to allow calling without a
        // complete type `T`. Uses double-checked locking with a simple thread-safe
        // check for a valid handle based on a node.
        if !CrossThreadPersistentBase::GetNodeSafe(this as *const CrossThreadPersistentBase).is_null() {
            let mut guard = rt::room!(PersistentRegionLock);
            PersistentRegionLock::ctor(&raw mut guard);
            let _guard = rt::guard(&raw mut guard);
            let old_value = PersistentBase::GetValue(&raw const (*this).base_CrossThreadPersistentBase.base);
            // The fast path check (GetNodeSafe()) does not acquire the lock. Recheck
            // validity while holding the lock to ensure the reference has not been
            // cleared.
            if Self::IsValid(old_value) {
                let region: *mut CrossThreadPersistentRegion =
                    StrongCrossThreadPersistentPolicy::GetPersistentRegion(old_value);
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
    }
}

impl BasicCrossThreadPersistent_Parent_05db {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        //  This implements fast path for destroying empty/sentinel.
        //
        // Simplified version of `AssignUnsafe()` to allow calling without a
        // complete type `T`. Uses double-checked locking with a simple thread-safe
        // check for a valid handle based on a node.
        if !CrossThreadPersistentBase::GetNodeSafe(this as *const CrossThreadPersistentBase).is_null() {
            let mut guard = rt::room!(PersistentRegionLock);
            PersistentRegionLock::ctor(&raw mut guard);
            let _guard = rt::guard(&raw mut guard);
            let old_value = PersistentBase::GetValue(&raw const (*this).base_CrossThreadPersistentBase.base);
            // The fast path check (GetNodeSafe()) does not acquire the lock. Recheck
            // validity while holding the lock to ensure the reference has not been
            // cleared.
            if Self::IsValid(old_value) {
                let region: *mut CrossThreadPersistentRegion =
                    WeakCrossThreadPersistentPolicy::GetPersistentRegion(old_value);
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
    }
}

impl BasicCrossThreadPersistent_GCed_74bc {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        //  This implements fast path for destroying empty/sentinel.
        //
        // Simplified version of `AssignUnsafe()` to allow calling without a
        // complete type `T`. Uses double-checked locking with a simple thread-safe
        // check for a valid handle based on a node.
        if !CrossThreadPersistentBase::GetNodeSafe(this as *const CrossThreadPersistentBase).is_null() {
            let mut guard = rt::room!(PersistentRegionLock);
            PersistentRegionLock::ctor(&raw mut guard);
            let _guard = rt::guard(&raw mut guard);
            let old_value = PersistentBase::GetValue(&raw const (*this).base_CrossThreadPersistentBase.base);
            // The fast path check (GetNodeSafe()) does not acquire the lock. Recheck
            // validity while holding the lock to ensure the reference has not been
            // cleared.
            if Self::IsValid(old_value) {
                let region: *mut CrossThreadPersistentRegion =
                    StrongCrossThreadPersistentPolicy::GetPersistentRegion(old_value);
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
    }
}

impl BasicCrossThreadPersistent_Child_5888 {
    #[inline]
    pub unsafe fn new(loc: SourceLocation) -> Self {
        Self {
            base_CrossThreadPersistentBase: CrossThreadPersistentBase::new(),
            base_KeepLocationPolicy: KeepLocationPolicy::new_SourceLocation(loc),
        }
    }
}

impl BasicCrossThreadPersistent_Child_e950 {
    #[inline]
    pub unsafe fn new(loc: SourceLocation) -> Self {
        Self {
            base_CrossThreadPersistentBase: CrossThreadPersistentBase::new(),
            base_KeepLocationPolicy: KeepLocationPolicy::new_SourceLocation(loc),
        }
    }
}

impl BasicCrossThreadPersistent_cf97 {
    #[inline]
    pub unsafe fn new(loc: SourceLocation) -> Self {
        Self {
            base_CrossThreadPersistentBase: CrossThreadPersistentBase::new(),
            base_KeepLocationPolicy: KeepLocationPolicy::new_SourceLocation(loc),
        }
    }
}

impl BasicCrossThreadPersistent_3b10 {
    #[inline]
    pub unsafe fn new(loc: SourceLocation) -> Self {
        Self {
            base_CrossThreadPersistentBase: CrossThreadPersistentBase::new(),
            base_KeepLocationPolicy: KeepLocationPolicy::new_SourceLocation(loc),
        }
    }
}

impl BasicCrossThreadPersistent_GCed_9b4e {
    #[inline]
    pub unsafe fn new(loc: SourceLocation) -> Self {
        Self {
            base_CrossThreadPersistentBase: CrossThreadPersistentBase::new(),
            base_KeepLocationPolicy: KeepLocationPolicy::new_SourceLocation(loc),
        }
    }
}

impl BasicCrossThreadPersistent_GCed_69a7 {
    #[inline]
    pub unsafe fn new(loc: SourceLocation) -> Self {
        Self {
            base_CrossThreadPersistentBase: CrossThreadPersistentBase::new(),
            base_KeepLocationPolicy: KeepLocationPolicy::new_SourceLocation(loc),
        }
    }
}

impl BasicCrossThreadPersistent_GCed_e4e9 {
    #[inline]
    pub unsafe fn new(loc: SourceLocation) -> Self {
        Self {
            base_CrossThreadPersistentBase: CrossThreadPersistentBase::new(),
            base_KeepLocationPolicy: KeepLocationPolicy::new_SourceLocation(loc),
        }
    }
}

impl BasicCrossThreadPersistent_GCed_7daa {
    #[inline]
    pub unsafe fn new(loc: SourceLocation) -> Self {
        Self {
            base_CrossThreadPersistentBase: CrossThreadPersistentBase::new(),
            base_KeepLocationPolicy: KeepLocationPolicy::new_SourceLocation(loc),
        }
    }
}

impl BasicCrossThreadPersistent_GCed_1_85ff {
    #[inline]
    pub unsafe fn new(loc: SourceLocation) -> Self {
        Self {
            base_CrossThreadPersistentBase: CrossThreadPersistentBase::new(),
            base_KeepLocationPolicy: KeepLocationPolicy::new_SourceLocation(loc),
        }
    }
}

impl BasicCrossThreadPersistent_GCed_1_1c30 {
    #[inline]
    pub unsafe fn new(loc: SourceLocation) -> Self {
        Self {
            base_CrossThreadPersistentBase: CrossThreadPersistentBase::new(),
            base_KeepLocationPolicy: KeepLocationPolicy::new_SourceLocation(loc),
        }
    }
}

impl BasicCrossThreadPersistent_IncompleteType_40b0 {
    #[inline]
    pub unsafe fn new(loc: SourceLocation) -> Self {
        Self {
            base_CrossThreadPersistentBase: CrossThreadPersistentBase::new(),
            base_KeepLocationPolicy: KeepLocationPolicy::new_SourceLocation(loc),
        }
    }
}

impl BasicCrossThreadPersistent_IncompleteType_162e {
    #[inline]
    pub unsafe fn new(loc: SourceLocation) -> Self {
        Self {
            base_CrossThreadPersistentBase: CrossThreadPersistentBase::new(),
            base_KeepLocationPolicy: KeepLocationPolicy::new_SourceLocation(loc),
        }
    }
}

impl BasicCrossThreadPersistent_Parent_a029 {
    #[inline]
    pub unsafe fn new(loc: SourceLocation) -> Self {
        Self {
            base_CrossThreadPersistentBase: CrossThreadPersistentBase::new(),
            base_KeepLocationPolicy: KeepLocationPolicy::new_SourceLocation(loc),
        }
    }
}

impl BasicCrossThreadPersistent_Parent_05db {
    #[inline]
    pub unsafe fn new(loc: SourceLocation) -> Self {
        Self {
            base_CrossThreadPersistentBase: CrossThreadPersistentBase::new(),
            base_KeepLocationPolicy: KeepLocationPolicy::new_SourceLocation(loc),
        }
    }
}

impl BasicCrossThreadPersistent_GCed_69a7 {
    #[inline]
    pub unsafe fn new_mutrtcvoid(p1: *mut rt::c_void, loc: SourceLocation) -> Self {
        Self {
            base_CrossThreadPersistentBase: CrossThreadPersistentBase::new(),
            base_KeepLocationPolicy: KeepLocationPolicy::new_SourceLocation(loc),
        }
    }
}

impl BasicCrossThreadPersistent_GCed_e4e9 {
    #[inline]
    pub unsafe fn new_mutrtcvoid(p1: *mut rt::c_void, loc: SourceLocation) -> Self {
        Self {
            base_CrossThreadPersistentBase: CrossThreadPersistentBase::new(),
            base_KeepLocationPolicy: KeepLocationPolicy::new_SourceLocation(loc),
        }
    }
}

impl BasicCrossThreadPersistent_GCed_69a7 {
    #[inline]
    pub unsafe fn new_SentinelPointer(s: SentinelPointer, loc: SourceLocation) -> Self {
        Self {
            base_CrossThreadPersistentBase: CrossThreadPersistentBase::new_void_ptr(s.to_void_ptr_const_void()),
            base_KeepLocationPolicy: KeepLocationPolicy::new_SourceLocation(loc),
        }
    }
}

impl BasicCrossThreadPersistent_GCed_e4e9 {
    #[inline]
    pub unsafe fn new_SentinelPointer(s: SentinelPointer, loc: SourceLocation) -> Self {
        Self {
            base_CrossThreadPersistentBase: CrossThreadPersistentBase::new_void_ptr(s.to_void_ptr_const_void()),
            base_KeepLocationPolicy: KeepLocationPolicy::new_SourceLocation(loc),
        }
    }
}

impl BasicCrossThreadPersistent_const_GCed_4fa2 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, raw: *const GCed, loc: SourceLocation) {
        *(this as *mut CrossThreadPersistentBase) = CrossThreadPersistentBase::new_void_ptr(raw as *const rt::c_void);
        (*this).base_KeepLocationPolicy = KeepLocationPolicy::new_SourceLocation(loc);
        if !Self::IsValid(raw as *const rt::c_void) {
            return;
        }
        let mut guard = rt::room!(PersistentRegionLock);
        PersistentRegionLock::ctor(&raw mut guard);
        let _guard = rt::guard(&raw mut guard);
        let region: *mut CrossThreadPersistentRegion =
            StrongCrossThreadPersistentPolicy::GetPersistentRegion(raw as *const rt::c_void);
        PersistentBase::SetNode(
            &raw mut (*this).base_CrossThreadPersistentBase.base,
            CrossThreadPersistentRegion::AllocateNode(region, this as *mut rt::c_void, Some(Self::TraceAsRoot)),
        );
    }
}

impl BasicCrossThreadPersistent_const_GCed_1d10 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, raw: *const GCed, loc: SourceLocation) {
        *(this as *mut CrossThreadPersistentBase) = CrossThreadPersistentBase::new_void_ptr(raw as *const rt::c_void);
        (*this).base_KeepLocationPolicy = KeepLocationPolicy::new_SourceLocation(loc);
        if !Self::IsValid(raw as *const rt::c_void) {
            return;
        }
        let mut guard = rt::room!(PersistentRegionLock);
        PersistentRegionLock::ctor(&raw mut guard);
        let _guard = rt::guard(&raw mut guard);
        let region: *mut CrossThreadPersistentRegion =
            WeakCrossThreadPersistentPolicy::GetPersistentRegion(raw as *const rt::c_void);
        PersistentBase::SetNode(
            &raw mut (*this).base_CrossThreadPersistentBase.base,
            CrossThreadPersistentRegion::AllocateNode(region, this as *mut rt::c_void, Some(Self::TraceAsRoot)),
        );
    }
}

impl BasicCrossThreadPersistent_DerivedGCed_74c2 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, raw: *mut DerivedGCed, loc: SourceLocation) {
        *(this as *mut CrossThreadPersistentBase) = CrossThreadPersistentBase::new_void_ptr(raw as *const rt::c_void);
        (*this).base_KeepLocationPolicy = KeepLocationPolicy::new_SourceLocation(loc);
        if !Self::IsValid(raw as *const rt::c_void) {
            return;
        }
        let mut guard = rt::room!(PersistentRegionLock);
        PersistentRegionLock::ctor(&raw mut guard);
        let _guard = rt::guard(&raw mut guard);
        let region: *mut CrossThreadPersistentRegion =
            StrongCrossThreadPersistentPolicy::GetPersistentRegion(raw as *const rt::c_void);
        PersistentBase::SetNode(
            &raw mut (*this).base_CrossThreadPersistentBase.base,
            CrossThreadPersistentRegion::AllocateNode(region, this as *mut rt::c_void, Some(Self::TraceAsRoot)),
        );
    }
}

impl BasicCrossThreadPersistent_DerivedGCed_7de3 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, raw: *mut DerivedGCed, loc: SourceLocation) {
        *(this as *mut CrossThreadPersistentBase) = CrossThreadPersistentBase::new_void_ptr(raw as *const rt::c_void);
        (*this).base_KeepLocationPolicy = KeepLocationPolicy::new_SourceLocation(loc);
        if !Self::IsValid(raw as *const rt::c_void) {
            return;
        }
        let mut guard = rt::room!(PersistentRegionLock);
        PersistentRegionLock::ctor(&raw mut guard);
        let _guard = rt::guard(&raw mut guard);
        let region: *mut CrossThreadPersistentRegion =
            WeakCrossThreadPersistentPolicy::GetPersistentRegion(raw as *const rt::c_void);
        PersistentBase::SetNode(
            &raw mut (*this).base_CrossThreadPersistentBase.base,
            CrossThreadPersistentRegion::AllocateNode(region, this as *mut rt::c_void, Some(Self::TraceAsRoot)),
        );
    }
}

impl BasicCrossThreadPersistent_GCed_9b4e {
    #[inline]
    pub unsafe fn ctor(
        this: *mut Self,
        raw: *mut crate::test_::unittests::heap::cppgc::cross_thread_persistent_unittest::GCed,
        loc: SourceLocation,
    ) {
        *(this as *mut CrossThreadPersistentBase) = CrossThreadPersistentBase::new_void_ptr(raw as *const rt::c_void);
        (*this).base_KeepLocationPolicy = KeepLocationPolicy::new_SourceLocation(loc);
        if !Self::IsValid(raw as *const rt::c_void) {
            return;
        }
        let mut guard = rt::room!(PersistentRegionLock);
        PersistentRegionLock::ctor(&raw mut guard);
        let _guard = rt::guard(&raw mut guard);
        let region: *mut CrossThreadPersistentRegion =
            StrongCrossThreadPersistentPolicy::GetPersistentRegion(raw as *const rt::c_void);
        PersistentBase::SetNode(
            &raw mut (*this).base_CrossThreadPersistentBase.base,
            CrossThreadPersistentRegion::AllocateNode(region, this as *mut rt::c_void, Some(Self::TraceAsRoot)),
        );
    }
}

impl BasicCrossThreadPersistent_GCed_69a7 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, raw: *mut GCed, loc: SourceLocation) {
        *(this as *mut CrossThreadPersistentBase) = CrossThreadPersistentBase::new_void_ptr(raw as *const rt::c_void);
        (*this).base_KeepLocationPolicy = KeepLocationPolicy::new_SourceLocation(loc);
        if !Self::IsValid(raw as *const rt::c_void) {
            return;
        }
        let mut guard = rt::room!(PersistentRegionLock);
        PersistentRegionLock::ctor(&raw mut guard);
        let _guard = rt::guard(&raw mut guard);
        let region: *mut CrossThreadPersistentRegion =
            StrongCrossThreadPersistentPolicy::GetPersistentRegion(raw as *const rt::c_void);
        PersistentBase::SetNode(
            &raw mut (*this).base_CrossThreadPersistentBase.base,
            CrossThreadPersistentRegion::AllocateNode(region, this as *mut rt::c_void, Some(Self::TraceAsRoot)),
        );
    }
}

impl BasicCrossThreadPersistent_GCed_e4e9 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, raw: *mut GCed, loc: SourceLocation) {
        *(this as *mut CrossThreadPersistentBase) = CrossThreadPersistentBase::new_void_ptr(raw as *const rt::c_void);
        (*this).base_KeepLocationPolicy = KeepLocationPolicy::new_SourceLocation(loc);
        if !Self::IsValid(raw as *const rt::c_void) {
            return;
        }
        let mut guard = rt::room!(PersistentRegionLock);
        PersistentRegionLock::ctor(&raw mut guard);
        let _guard = rt::guard(&raw mut guard);
        let region: *mut CrossThreadPersistentRegion =
            WeakCrossThreadPersistentPolicy::GetPersistentRegion(raw as *const rt::c_void);
        PersistentBase::SetNode(
            &raw mut (*this).base_CrossThreadPersistentBase.base,
            CrossThreadPersistentRegion::AllocateNode(region, this as *mut rt::c_void, Some(Self::TraceAsRoot)),
        );
    }
}

impl BasicCrossThreadPersistent_GCed_7daa {
    #[inline]
    pub unsafe fn ctor(
        this: *mut Self,
        raw: *mut crate::test_::unittests::heap::cppgc::cross_thread_persistent_unittest::GCed,
        loc: SourceLocation,
    ) {
        *(this as *mut CrossThreadPersistentBase) = CrossThreadPersistentBase::new_void_ptr(raw as *const rt::c_void);
        (*this).base_KeepLocationPolicy = KeepLocationPolicy::new_SourceLocation(loc);
        if !Self::IsValid(raw as *const rt::c_void) {
            return;
        }
        let mut guard = rt::room!(PersistentRegionLock);
        PersistentRegionLock::ctor(&raw mut guard);
        let _guard = rt::guard(&raw mut guard);
        let region: *mut CrossThreadPersistentRegion =
            WeakCrossThreadPersistentPolicy::GetPersistentRegion(raw as *const rt::c_void);
        PersistentBase::SetNode(
            &raw mut (*this).base_CrossThreadPersistentBase.base,
            CrossThreadPersistentRegion::AllocateNode(region, this as *mut rt::c_void, Some(Self::TraceAsRoot)),
        );
    }
}

impl BasicCrossThreadPersistent_Parent_a029 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, raw: *mut Parent, loc: SourceLocation) {
        *(this as *mut CrossThreadPersistentBase) = CrossThreadPersistentBase::new_void_ptr(raw as *const rt::c_void);
        (*this).base_KeepLocationPolicy = KeepLocationPolicy::new_SourceLocation(loc);
        if !Self::IsValid(raw as *const rt::c_void) {
            return;
        }
        let mut guard = rt::room!(PersistentRegionLock);
        PersistentRegionLock::ctor(&raw mut guard);
        let _guard = rt::guard(&raw mut guard);
        let region: *mut CrossThreadPersistentRegion =
            StrongCrossThreadPersistentPolicy::GetPersistentRegion(raw as *const rt::c_void);
        PersistentBase::SetNode(
            &raw mut (*this).base_CrossThreadPersistentBase.base,
            CrossThreadPersistentRegion::AllocateNode(region, this as *mut rt::c_void, Some(Self::TraceAsRoot)),
        );
    }
}

impl BasicCrossThreadPersistent_Parent_05db {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, raw: *mut Parent, loc: SourceLocation) {
        *(this as *mut CrossThreadPersistentBase) = CrossThreadPersistentBase::new_void_ptr(raw as *const rt::c_void);
        (*this).base_KeepLocationPolicy = KeepLocationPolicy::new_SourceLocation(loc);
        if !Self::IsValid(raw as *const rt::c_void) {
            return;
        }
        let mut guard = rt::room!(PersistentRegionLock);
        PersistentRegionLock::ctor(&raw mut guard);
        let _guard = rt::guard(&raw mut guard);
        let region: *mut CrossThreadPersistentRegion =
            WeakCrossThreadPersistentPolicy::GetPersistentRegion(raw as *const rt::c_void);
        PersistentBase::SetNode(
            &raw mut (*this).base_CrossThreadPersistentBase.base,
            CrossThreadPersistentRegion::AllocateNode(region, this as *mut rt::c_void, Some(Self::TraceAsRoot)),
        );
    }
}

impl BasicCrossThreadPersistent_GCed_74bc {
    #[inline]
    pub unsafe fn ctor(
        this: *mut Self,
        raw: *mut crate::test_::unittests::heap::cppgc_js::unified_heap_snapshot_unittest::GCed,
        loc: SourceLocation,
    ) {
        *(this as *mut CrossThreadPersistentBase) = CrossThreadPersistentBase::new_void_ptr(raw as *const rt::c_void);
        (*this).base_KeepLocationPolicy = KeepLocationPolicy::new_SourceLocation(loc);
        if !Self::IsValid(raw as *const rt::c_void) {
            return;
        }
        let mut guard = rt::room!(PersistentRegionLock);
        PersistentRegionLock::ctor(&raw mut guard);
        let _guard = rt::guard(&raw mut guard);
        let region: *mut CrossThreadPersistentRegion =
            StrongCrossThreadPersistentPolicy::GetPersistentRegion(raw as *const rt::c_void);
        PersistentBase::SetNode(
            &raw mut (*this).base_CrossThreadPersistentBase.base,
            CrossThreadPersistentRegion::AllocateNode(region, this as *mut rt::c_void, Some(Self::TraceAsRoot)),
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BasicCrossThreadPersistent_Child_5888_UnsafeCtorTag {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BasicCrossThreadPersistent_Child_e950_UnsafeCtorTag {
    pub _empty: u8,
}

impl BasicCrossThreadPersistent_Child_5888 {
    #[inline]
    pub unsafe fn ctor(
        this: *mut Self,
        p1: BasicCrossThreadPersistent_Child_5888_UnsafeCtorTag,
        raw: *mut Child,
        loc: SourceLocation,
    ) {
        *(this as *mut CrossThreadPersistentBase) = CrossThreadPersistentBase::new_void_ptr(raw as *const rt::c_void);
        (*this).base_KeepLocationPolicy = KeepLocationPolicy::new_SourceLocation(loc);
        if !Self::IsValid(raw as *const rt::c_void) {
            return;
        }
        let region: *mut CrossThreadPersistentRegion =
            StrongCrossThreadPersistentPolicy::GetPersistentRegion(raw as *const rt::c_void);
        PersistentBase::SetNode(
            &raw mut (*this).base_CrossThreadPersistentBase.base,
            CrossThreadPersistentRegion::AllocateNode(region, this as *mut rt::c_void, Some(Self::TraceAsRoot)),
        );
    }
}

impl BasicCrossThreadPersistent_Child_e950 {
    #[inline]
    pub unsafe fn ctor(
        this: *mut Self,
        p1: BasicCrossThreadPersistent_Child_e950_UnsafeCtorTag,
        raw: *mut Child,
        loc: SourceLocation,
    ) {
        *(this as *mut CrossThreadPersistentBase) = CrossThreadPersistentBase::new_void_ptr(raw as *const rt::c_void);
        (*this).base_KeepLocationPolicy = KeepLocationPolicy::new_SourceLocation(loc);
        if !Self::IsValid(raw as *const rt::c_void) {
            return;
        }
        let region: *mut CrossThreadPersistentRegion =
            WeakCrossThreadPersistentPolicy::GetPersistentRegion(raw as *const rt::c_void);
        PersistentBase::SetNode(
            &raw mut (*this).base_CrossThreadPersistentBase.base,
            CrossThreadPersistentRegion::AllocateNode(region, this as *mut rt::c_void, Some(Self::TraceAsRoot)),
        );
    }
}

impl BasicCrossThreadPersistent_GCed_69a7 {
    #[inline]
    pub unsafe fn ctor_GCed_ref(this: *mut Self, raw: *mut GCed, loc: SourceLocation) { Self::ctor(this, raw, loc); }
}

impl BasicCrossThreadPersistent_GCed_e4e9 {
    #[inline]
    pub unsafe fn ctor_GCed_ref(this: *mut Self, raw: *mut GCed, loc: SourceLocation) { Self::ctor(this, raw, loc); }
}

impl BasicCrossThreadPersistent_GCed_7daa {
    #[inline]
    pub unsafe fn ctor_GCed_ref(
        this: *mut Self,
        raw: *mut crate::test_::unittests::heap::cppgc::cross_thread_persistent_unittest::GCed,
        loc: SourceLocation,
    ) {
        Self::ctor(this, raw, loc);
    }
}

impl BasicCrossThreadPersistent_GCed_69a7 {
    #[inline]
    pub unsafe fn ctor_GCed_4b0a(this: *mut Self, member: BasicMember_GCed_2600, loc: SourceLocation) {
        Self::ctor(this, BasicMember_GCed_2600::Get(&raw const member), loc);
    }

    #[inline]
    pub unsafe fn ctor_GCed_6678(this: *mut Self, member: BasicMember_GCed_1d24, loc: SourceLocation) {
        Self::ctor(this, BasicMember_GCed_1d24::Get(&raw const member), loc);
    }

    #[inline]
    pub unsafe fn ctor_GCed_010a(this: *mut Self, member: BasicMember_GCed_d180, loc: SourceLocation) {
        Self::ctor(this, BasicMember_GCed_d180::Get(&raw const member), loc);
    }
}

impl BasicCrossThreadPersistent_GCed_e4e9 {
    #[inline]
    pub unsafe fn ctor_GCed_61cd(this: *mut Self, member: BasicMember_GCed_2600, loc: SourceLocation) {
        Self::ctor(this, BasicMember_GCed_2600::Get(&raw const member), loc);
    }

    #[inline]
    pub unsafe fn ctor_GCed_0bed(this: *mut Self, member: BasicMember_GCed_1d24, loc: SourceLocation) {
        Self::ctor(this, BasicMember_GCed_1d24::Get(&raw const member), loc);
    }

    #[inline]
    pub unsafe fn ctor_GCed_22db(this: *mut Self, member: BasicMember_GCed_d180, loc: SourceLocation) {
        Self::ctor(this, BasicMember_GCed_d180::Get(&raw const member), loc);
    }
}

impl BasicCrossThreadPersistent_GCed_9b4e {
    #[inline]
    pub unsafe fn internal_ctor_BasicCrossThreadPersistent_GCed_9b4e_ref_Source_5e2de(
        this: *mut Self,
        other: *const Self,
        loc: SourceLocation,
    ) {
        *this = Self::new(loc);
        // Invoke operator=.
        Self::internal_op_assign_BasicCrossThreadPersistent_GCed_9b4e_ref_894f2(this, other);
    }
}

impl BasicCrossThreadPersistent_GCed_69a7 {
    #[inline]
    pub unsafe fn internal_ctor_BasicCrossThreadPersistent_GCed_69a7_ref_Source_0b816(
        this: *mut Self,
        other: *const Self,
        loc: SourceLocation,
    ) {
        *this = Self::new(loc);
        // Invoke operator=.
        Self::internal_op_assign_BasicCrossThreadPersistent_GCed_69a7_ref_863ee(this, other);
    }
}

impl BasicCrossThreadPersistent_GCed_e4e9 {
    #[inline]
    pub unsafe fn internal_ctor_BasicCrossThreadPersistent_GCed_e4e9_ref_Source_c89b4(
        this: *mut Self,
        other: *const Self,
        loc: SourceLocation,
    ) {
        *this = Self::new(loc);
        // Invoke operator=.
        Self::internal_op_assign_BasicCrossThreadPersistent_GCed_e4e9_ref_2aac9(this, other);
    }
}

impl BasicCrossThreadPersistent_GCed_7daa {
    #[inline]
    pub unsafe fn internal_ctor_BasicCrossThreadPersistent_GCed_7daa_ref_Source_eccc5(
        this: *mut Self,
        other: *const Self,
        loc: SourceLocation,
    ) {
        *this = Self::new(loc);
        // Invoke operator=.
        Self::internal_op_assign_BasicCrossThreadPersistent_GCed_7daa_ref_a1e3e(this, other);
    }
}

impl BasicCrossThreadPersistent_GCed_69a7 {
    // Heterogeneous ctor.
    #[inline]
    pub unsafe fn ctor_DerivedGCed_be18(
        this: *mut Self,
        other: *const BasicCrossThreadPersistent_DerivedGCed_74c2,
        loc: SourceLocation,
    ) {
        *this = Self::new(loc);
        Self::op_assign_DerivedGCed_8809(this, other);
    }

    #[inline]
    pub unsafe fn ctor_GCed_4221(
        this: *mut Self,
        other: *const BasicCrossThreadPersistent_GCed_e4e9,
        loc: SourceLocation,
    ) {
        *this = Self::new(loc);
        Self::op_assign_GCed_1ca2(this, other);
    }
}

impl BasicCrossThreadPersistent_GCed_e4e9 {
    #[inline]
    pub unsafe fn ctor_DerivedGCed_826d(
        this: *mut Self,
        other: *const BasicCrossThreadPersistent_DerivedGCed_7de3,
        loc: SourceLocation,
    ) {
        *this = Self::new(loc);
        Self::op_assign_DerivedGCed_fed4(this, other);
    }
}

impl BasicCrossThreadPersistent_Parent_a029 {
    #[inline]
    pub unsafe fn ctor_Child_022c(
        this: *mut Self,
        other: *const BasicCrossThreadPersistent_Child_5888,
        loc: SourceLocation,
    ) {
        *this = Self::new(loc);
        Self::op_assign_Child_1504(this, other);
    }
}

impl BasicCrossThreadPersistent_Parent_05db {
    #[inline]
    pub unsafe fn ctor_Child_be89(
        this: *mut Self,
        other: *const BasicCrossThreadPersistent_Child_e950,
        loc: SourceLocation,
    ) {
        *this = Self::new(loc);
        Self::op_assign_Child_1eb2(this, other);
    }
}

impl BasicCrossThreadPersistent_GCed_9b4e {
    #[inline]
    pub unsafe fn internal_ctor_BasicCrossThreadPersistent_GCed_9b4e_ref_Source_e9311(
        this: *mut Self,
        other: *mut Self,
        loc: SourceLocation,
    ) {
        *(this as *mut CrossThreadPersistentBase) = CrossThreadPersistentBase::new();
        (*this).base_KeepLocationPolicy = KeepLocationPolicy::new();
        // Invoke operator=.
        Self::internal_op_assign_BasicCrossThreadPersistent_GCed_9b4e_ref_2a58f(this, other);
    }
}

impl BasicCrossThreadPersistent_GCed_69a7 {
    #[inline]
    pub unsafe fn internal_ctor_BasicCrossThreadPersistent_GCed_69a7_ref_Source_9968e(
        this: *mut Self,
        other: *mut Self,
        loc: SourceLocation,
    ) {
        *(this as *mut CrossThreadPersistentBase) = CrossThreadPersistentBase::new();
        (*this).base_KeepLocationPolicy = KeepLocationPolicy::new();
        // Invoke operator=.
        Self::internal_op_assign_BasicCrossThreadPersistent_GCed_69a7_ref_59787(this, other);
    }
}

impl BasicCrossThreadPersistent_GCed_e4e9 {
    #[inline]
    pub unsafe fn internal_ctor_BasicCrossThreadPersistent_GCed_e4e9_ref_Source_0f328(
        this: *mut Self,
        other: *mut Self,
        loc: SourceLocation,
    ) {
        *(this as *mut CrossThreadPersistentBase) = CrossThreadPersistentBase::new();
        (*this).base_KeepLocationPolicy = KeepLocationPolicy::new();
        // Invoke operator=.
        Self::internal_op_assign_BasicCrossThreadPersistent_GCed_e4e9_ref_38d1d(this, other);
    }
}

impl BasicCrossThreadPersistent_GCed_7daa {
    #[inline]
    pub unsafe fn internal_ctor_BasicCrossThreadPersistent_GCed_7daa_ref_Source_67350(
        this: *mut Self,
        other: *mut Self,
        loc: SourceLocation,
    ) {
        *(this as *mut CrossThreadPersistentBase) = CrossThreadPersistentBase::new();
        (*this).base_KeepLocationPolicy = KeepLocationPolicy::new();
        // Invoke operator=.
        Self::internal_op_assign_BasicCrossThreadPersistent_GCed_7daa_ref_b918d(this, other);
    }
}

impl BasicCrossThreadPersistent_GCed_9b4e {
    #[inline]
    pub unsafe fn internal_op_assign_BasicCrossThreadPersistent_GCed_9b4e_ref_894f2(
        this: *mut Self,
        other: *const Self,
    ) -> *mut Self {
        let mut guard = rt::room!(PersistentRegionLock);
        PersistentRegionLock::ctor(&raw mut guard);
        let _guard = rt::guard(&raw mut guard);
        Self::AssignSafe(this, &raw mut guard, Self::Get(other));
        this
    }
}

impl BasicCrossThreadPersistent_GCed_69a7 {
    #[inline]
    pub unsafe fn internal_op_assign_BasicCrossThreadPersistent_GCed_69a7_ref_863ee(
        this: *mut Self,
        other: *const Self,
    ) -> *mut Self {
        let mut guard = rt::room!(PersistentRegionLock);
        PersistentRegionLock::ctor(&raw mut guard);
        let _guard = rt::guard(&raw mut guard);
        Self::AssignSafe(this, &raw mut guard, Self::Get(other));
        this
    }
}

impl BasicCrossThreadPersistent_GCed_e4e9 {
    #[inline]
    pub unsafe fn internal_op_assign_BasicCrossThreadPersistent_GCed_e4e9_ref_2aac9(
        this: *mut Self,
        other: *const Self,
    ) -> *mut Self {
        let mut guard = rt::room!(PersistentRegionLock);
        PersistentRegionLock::ctor(&raw mut guard);
        let _guard = rt::guard(&raw mut guard);
        Self::AssignSafe(this, &raw mut guard, Self::Get(other));
        this
    }
}

impl BasicCrossThreadPersistent_GCed_7daa {
    #[inline]
    pub unsafe fn internal_op_assign_BasicCrossThreadPersistent_GCed_7daa_ref_a1e3e(
        this: *mut Self,
        other: *const Self,
    ) -> *mut Self {
        let mut guard = rt::room!(PersistentRegionLock);
        PersistentRegionLock::ctor(&raw mut guard);
        let _guard = rt::guard(&raw mut guard);
        Self::AssignSafe(this, &raw mut guard, Self::Get(other));
        this
    }
}

impl BasicCrossThreadPersistent_GCed_69a7 {
    #[inline]
    pub unsafe fn op_assign_DerivedGCed_8809(
        this: *mut Self,
        other: *const BasicCrossThreadPersistent_DerivedGCed_74c2,
    ) -> *mut Self {
        let mut guard = rt::room!(PersistentRegionLock);
        PersistentRegionLock::ctor(&raw mut guard);
        let _guard = rt::guard(&raw mut guard);
        Self::AssignSafe(this, &raw mut guard, BasicCrossThreadPersistent_DerivedGCed_74c2::Get(other) as *mut GCed);
        this
    }

    #[inline]
    pub unsafe fn op_assign_GCed_1ca2(
        this: *mut Self,
        other: *const BasicCrossThreadPersistent_GCed_e4e9,
    ) -> *mut Self {
        let mut guard = rt::room!(PersistentRegionLock);
        PersistentRegionLock::ctor(&raw mut guard);
        let _guard = rt::guard(&raw mut guard);
        Self::AssignSafe(this, &raw mut guard, BasicCrossThreadPersistent_GCed_e4e9::Get(other));
        this
    }
}

impl BasicCrossThreadPersistent_GCed_e4e9 {
    #[inline]
    pub unsafe fn op_assign_DerivedGCed_fed4(
        this: *mut Self,
        other: *const BasicCrossThreadPersistent_DerivedGCed_7de3,
    ) -> *mut Self {
        let mut guard = rt::room!(PersistentRegionLock);
        PersistentRegionLock::ctor(&raw mut guard);
        let _guard = rt::guard(&raw mut guard);
        Self::AssignSafe(this, &raw mut guard, BasicCrossThreadPersistent_DerivedGCed_7de3::Get(other) as *mut GCed);
        this
    }

    #[inline]
    pub unsafe fn op_assign_GCed_57cb(
        this: *mut Self,
        other: *const BasicCrossThreadPersistent_GCed_69a7,
    ) -> *mut Self {
        let mut guard = rt::room!(PersistentRegionLock);
        PersistentRegionLock::ctor(&raw mut guard);
        let _guard = rt::guard(&raw mut guard);
        Self::AssignSafe(this, &raw mut guard, BasicCrossThreadPersistent_GCed_69a7::Get(other));
        this
    }
}

impl BasicCrossThreadPersistent_Parent_a029 {
    #[inline]
    pub unsafe fn op_assign_Child_1504(
        this: *mut Self,
        other: *const BasicCrossThreadPersistent_Child_5888,
    ) -> *mut Self {
        let mut guard = rt::room!(PersistentRegionLock);
        PersistentRegionLock::ctor(&raw mut guard);
        let _guard = rt::guard(&raw mut guard);
        Self::AssignSafe(this, &raw mut guard, BasicCrossThreadPersistent_Child_5888::Get(other) as *mut Parent);
        this
    }
}

impl BasicCrossThreadPersistent_Parent_05db {
    #[inline]
    pub unsafe fn op_assign_Child_1eb2(
        this: *mut Self,
        other: *const BasicCrossThreadPersistent_Child_e950,
    ) -> *mut Self {
        let mut guard = rt::room!(PersistentRegionLock);
        PersistentRegionLock::ctor(&raw mut guard);
        let _guard = rt::guard(&raw mut guard);
        Self::AssignSafe(this, &raw mut guard, BasicCrossThreadPersistent_Child_e950::Get(other) as *mut Parent);
        this
    }
}

impl BasicCrossThreadPersistent_GCed_9b4e {
    #[inline]
    pub unsafe fn internal_op_assign_BasicCrossThreadPersistent_GCed_9b4e_ref_2a58f(
        this: *mut Self,
        other: *mut Self,
    ) -> *mut Self {
        if this == other {
            return this;
        }
        Self::Clear(this);
        let mut guard = rt::room!(PersistentRegionLock);
        PersistentRegionLock::ctor(&raw mut guard);
        let _guard = rt::guard(&raw mut guard);
        (*this).base_CrossThreadPersistentBase.base = (*other).base_CrossThreadPersistentBase.base;
        (*this).base_KeepLocationPolicy = (*other).base_KeepLocationPolicy;
        if !Self::IsValid(PersistentBase::GetValue(&raw const (*this).base_CrossThreadPersistentBase.base)) {
            return this;
        }
        PersistentNode::UpdateOwner(
            PersistentBase::GetNode(&raw const (*this).base_CrossThreadPersistentBase.base),
            this as *mut rt::c_void,
        );
        PersistentBase::SetValue(&raw mut (*other).base_CrossThreadPersistentBase.base, std::ptr::null::<rt::c_void>());
        PersistentBase::SetNode(
            &raw mut (*other).base_CrossThreadPersistentBase.base,
            std::ptr::null_mut::<PersistentNode>(),
        );
        this
    }
}

impl BasicCrossThreadPersistent_GCed_69a7 {
    #[inline]
    pub unsafe fn internal_op_assign_BasicCrossThreadPersistent_GCed_69a7_ref_59787(
        this: *mut Self,
        other: *mut Self,
    ) -> *mut Self {
        if this == other {
            return this;
        }
        Self::Clear(this);
        let mut guard = rt::room!(PersistentRegionLock);
        PersistentRegionLock::ctor(&raw mut guard);
        let _guard = rt::guard(&raw mut guard);
        (*this).base_CrossThreadPersistentBase.base = (*other).base_CrossThreadPersistentBase.base;
        (*this).base_KeepLocationPolicy = (*other).base_KeepLocationPolicy;
        if !Self::IsValid(PersistentBase::GetValue(&raw const (*this).base_CrossThreadPersistentBase.base)) {
            return this;
        }
        PersistentNode::UpdateOwner(
            PersistentBase::GetNode(&raw const (*this).base_CrossThreadPersistentBase.base),
            this as *mut rt::c_void,
        );
        PersistentBase::SetValue(&raw mut (*other).base_CrossThreadPersistentBase.base, std::ptr::null::<rt::c_void>());
        PersistentBase::SetNode(
            &raw mut (*other).base_CrossThreadPersistentBase.base,
            std::ptr::null_mut::<PersistentNode>(),
        );
        this
    }
}

impl BasicCrossThreadPersistent_GCed_e4e9 {
    #[inline]
    pub unsafe fn internal_op_assign_BasicCrossThreadPersistent_GCed_e4e9_ref_38d1d(
        this: *mut Self,
        other: *mut Self,
    ) -> *mut Self {
        if this == other {
            return this;
        }
        Self::Clear(this);
        let mut guard = rt::room!(PersistentRegionLock);
        PersistentRegionLock::ctor(&raw mut guard);
        let _guard = rt::guard(&raw mut guard);
        (*this).base_CrossThreadPersistentBase.base = (*other).base_CrossThreadPersistentBase.base;
        (*this).base_KeepLocationPolicy = (*other).base_KeepLocationPolicy;
        if !Self::IsValid(PersistentBase::GetValue(&raw const (*this).base_CrossThreadPersistentBase.base)) {
            return this;
        }
        PersistentNode::UpdateOwner(
            PersistentBase::GetNode(&raw const (*this).base_CrossThreadPersistentBase.base),
            this as *mut rt::c_void,
        );
        PersistentBase::SetValue(&raw mut (*other).base_CrossThreadPersistentBase.base, std::ptr::null::<rt::c_void>());
        PersistentBase::SetNode(
            &raw mut (*other).base_CrossThreadPersistentBase.base,
            std::ptr::null_mut::<PersistentNode>(),
        );
        this
    }
}

impl BasicCrossThreadPersistent_GCed_7daa {
    #[inline]
    pub unsafe fn internal_op_assign_BasicCrossThreadPersistent_GCed_7daa_ref_b918d(
        this: *mut Self,
        other: *mut Self,
    ) -> *mut Self {
        if this == other {
            return this;
        }
        Self::Clear(this);
        let mut guard = rt::room!(PersistentRegionLock);
        PersistentRegionLock::ctor(&raw mut guard);
        let _guard = rt::guard(&raw mut guard);
        (*this).base_CrossThreadPersistentBase.base = (*other).base_CrossThreadPersistentBase.base;
        (*this).base_KeepLocationPolicy = (*other).base_KeepLocationPolicy;
        if !Self::IsValid(PersistentBase::GetValue(&raw const (*this).base_CrossThreadPersistentBase.base)) {
            return this;
        }
        PersistentNode::UpdateOwner(
            PersistentBase::GetNode(&raw const (*this).base_CrossThreadPersistentBase.base),
            this as *mut rt::c_void,
        );
        PersistentBase::SetValue(&raw mut (*other).base_CrossThreadPersistentBase.base, std::ptr::null::<rt::c_void>());
        PersistentBase::SetNode(
            &raw mut (*other).base_CrossThreadPersistentBase.base,
            std::ptr::null_mut::<PersistentNode>(),
        );
        this
    }
}

impl BasicCrossThreadPersistent_cf97 {
    // *
    // Assigns a raw pointer.
    //
    // Note: **Not thread-safe.**
    #[inline]
    pub unsafe fn op_assign(this: *mut Self, other: *mut Cloner_CrossThreadPersistent) -> *mut Self {
        Self::AssignUnsafe(this, other);
        this
    }
}

impl BasicCrossThreadPersistent_3b10 {
    #[inline]
    pub unsafe fn op_assign(this: *mut Self, other: *mut Cloner_WeakCrossThreadPersistent) -> *mut Self {
        Self::AssignUnsafe(this, other);
        this
    }
}

impl BasicCrossThreadPersistent_GCed_69a7 {
    #[inline]
    pub unsafe fn op_assign(this: *mut Self, other: *mut GCed) -> *mut Self {
        Self::AssignUnsafe(this, other);
        this
    }
}

impl BasicCrossThreadPersistent_GCed_e4e9 {
    #[inline]
    pub unsafe fn op_assign(this: *mut Self, other: *mut GCed) -> *mut Self {
        Self::AssignUnsafe(this, other);
        this
    }
}

impl BasicCrossThreadPersistent_GCed_1_85ff {
    #[inline]
    pub unsafe fn op_assign(this: *mut Self, other: *mut GCed_1) -> *mut Self {
        Self::AssignUnsafe(this, other);
        this
    }
}

impl BasicCrossThreadPersistent_GCed_1_1c30 {
    #[inline]
    pub unsafe fn op_assign(this: *mut Self, other: *mut GCed_1) -> *mut Self {
        Self::AssignUnsafe(this, other);
        this
    }
}

impl BasicCrossThreadPersistent_GCed_69a7 {
    // Assignment from member.
    #[inline]
    pub unsafe fn op_assign_GCed_c1a5(this: *mut Self, member: BasicMember_GCed_2600) -> *mut Self {
        Self::op_assign(this, BasicMember_GCed_2600::Get(&raw const member))
    }

    #[inline]
    pub unsafe fn op_assign_GCed_c685(this: *mut Self, member: BasicMember_GCed_1d24) -> *mut Self {
        Self::op_assign(this, BasicMember_GCed_1d24::Get(&raw const member))
    }

    #[inline]
    pub unsafe fn op_assign_GCed_7cd0(this: *mut Self, member: BasicMember_GCed_d180) -> *mut Self {
        Self::op_assign(this, BasicMember_GCed_d180::Get(&raw const member))
    }
}

impl BasicCrossThreadPersistent_GCed_e4e9 {
    #[inline]
    pub unsafe fn op_assign_GCed_3bbb(this: *mut Self, member: BasicMember_GCed_2600) -> *mut Self {
        Self::op_assign(this, BasicMember_GCed_2600::Get(&raw const member))
    }

    #[inline]
    pub unsafe fn op_assign_GCed_249c(this: *mut Self, member: BasicMember_GCed_1d24) -> *mut Self {
        Self::op_assign(this, BasicMember_GCed_1d24::Get(&raw const member))
    }

    #[inline]
    pub unsafe fn op_assign_GCed_1478(this: *mut Self, member: BasicMember_GCed_d180) -> *mut Self {
        Self::op_assign(this, BasicMember_GCed_d180::Get(&raw const member))
    }
}

impl BasicCrossThreadPersistent_GCed_69a7 {
    // *
    // Assigns a nullptr.
    //
    // \returns the handle.
    #[inline]
    pub unsafe fn op_assign_mutrtcvoid(this: *mut Self, p1: *mut rt::c_void) -> *mut Self {
        Self::Clear(this);
        this
    }
}

impl BasicCrossThreadPersistent_GCed_e4e9 {
    #[inline]
    pub unsafe fn op_assign_mutrtcvoid(this: *mut Self, p1: *mut rt::c_void) -> *mut Self {
        Self::Clear(this);
        this
    }
}

impl BasicCrossThreadPersistent_GCed_69a7 {
    // *
    // Assigns the sentinel pointer.
    //
    // \returns the handle.
    #[inline]
    pub unsafe fn op_assign_SentinelPointer(this: *mut Self, s: SentinelPointer) -> *mut Self {
        let mut guard = rt::room!(PersistentRegionLock);
        PersistentRegionLock::ctor(&raw mut guard);
        let _guard = rt::guard(&raw mut guard);
        Self::AssignSafe(this, &raw mut guard, s.internal_to_GCed_ptr_GCed_const_25_09013());
        this
    }
}

impl BasicCrossThreadPersistent_GCed_e4e9 {
    #[inline]
    pub unsafe fn op_assign_SentinelPointer(this: *mut Self, s: SentinelPointer) -> *mut Self {
        let mut guard = rt::room!(PersistentRegionLock);
        PersistentRegionLock::ctor(&raw mut guard);
        let _guard = rt::guard(&raw mut guard);
        Self::AssignSafe(this, &raw mut guard, s.internal_to_GCed_ptr_GCed_const_25_09013());
        this
    }
}

impl BasicCrossThreadPersistent_const_GCed_4fa2 {
    #[inline]
    pub unsafe fn Get(this: *const Self) -> *const GCed {
        PersistentBase::GetValue(&raw const (*this).base_CrossThreadPersistentBase.base) as *const GCed
    }
}

impl BasicCrossThreadPersistent_const_GCed_1d10 {
    #[inline]
    pub unsafe fn Get(this: *const Self) -> *const GCed {
        PersistentBase::GetValue(&raw const (*this).base_CrossThreadPersistentBase.base) as *const GCed
    }
}

impl BasicCrossThreadPersistent_Child_5888 {
    #[inline]
    pub unsafe fn Get(this: *const Self) -> *mut Child {
        PersistentBase::GetValue(&raw const (*this).base_CrossThreadPersistentBase.base) as *mut Child
    }
}

impl BasicCrossThreadPersistent_Child_e950 {
    #[inline]
    pub unsafe fn Get(this: *const Self) -> *mut Child {
        PersistentBase::GetValue(&raw const (*this).base_CrossThreadPersistentBase.base) as *mut Child
    }
}

impl BasicCrossThreadPersistent_cf97 {
    #[inline]
    pub unsafe fn Get(this: *const Self) -> *mut Cloner_CrossThreadPersistent {
        PersistentBase::GetValue(&raw const (*this).base_CrossThreadPersistentBase.base)
            as *mut Cloner_CrossThreadPersistent
    }
}

impl BasicCrossThreadPersistent_3b10 {
    #[inline]
    pub unsafe fn Get(this: *const Self) -> *mut Cloner_WeakCrossThreadPersistent {
        PersistentBase::GetValue(&raw const (*this).base_CrossThreadPersistentBase.base)
            as *mut Cloner_WeakCrossThreadPersistent
    }
}

impl BasicCrossThreadPersistent_DerivedGCed_74c2 {
    #[inline]
    pub unsafe fn Get(this: *const Self) -> *mut DerivedGCed {
        PersistentBase::GetValue(&raw const (*this).base_CrossThreadPersistentBase.base) as *mut DerivedGCed
    }
}

impl BasicCrossThreadPersistent_DerivedGCed_7de3 {
    #[inline]
    pub unsafe fn Get(this: *const Self) -> *mut DerivedGCed {
        PersistentBase::GetValue(&raw const (*this).base_CrossThreadPersistentBase.base) as *mut DerivedGCed
    }
}

impl BasicCrossThreadPersistent_GCed_9b4e {
    #[inline]
    pub unsafe fn Get(
        this: *const Self,
    ) -> *mut crate::test_::unittests::heap::cppgc::cross_thread_persistent_unittest::GCed {
        PersistentBase::GetValue(&raw const (*this).base_CrossThreadPersistentBase.base)
            as *mut crate::test_::unittests::heap::cppgc::cross_thread_persistent_unittest::GCed
    }
}

impl BasicCrossThreadPersistent_GCed_69a7 {
    #[inline]
    pub unsafe fn Get(this: *const Self) -> *mut GCed {
        PersistentBase::GetValue(&raw const (*this).base_CrossThreadPersistentBase.base) as *mut GCed
    }
}

impl BasicCrossThreadPersistent_GCed_e4e9 {
    #[inline]
    pub unsafe fn Get(this: *const Self) -> *mut GCed {
        PersistentBase::GetValue(&raw const (*this).base_CrossThreadPersistentBase.base) as *mut GCed
    }
}

impl BasicCrossThreadPersistent_GCed_7daa {
    #[inline]
    pub unsafe fn Get(
        this: *const Self,
    ) -> *mut crate::test_::unittests::heap::cppgc::cross_thread_persistent_unittest::GCed {
        PersistentBase::GetValue(&raw const (*this).base_CrossThreadPersistentBase.base)
            as *mut crate::test_::unittests::heap::cppgc::cross_thread_persistent_unittest::GCed
    }
}

impl BasicCrossThreadPersistent_GCed_1_85ff {
    #[inline]
    pub unsafe fn Get(this: *const Self) -> *mut GCed_1 {
        PersistentBase::GetValue(&raw const (*this).base_CrossThreadPersistentBase.base) as *mut GCed_1
    }
}

impl BasicCrossThreadPersistent_GCed_1_1c30 {
    #[inline]
    pub unsafe fn Get(this: *const Self) -> *mut GCed_1 {
        PersistentBase::GetValue(&raw const (*this).base_CrossThreadPersistentBase.base) as *mut GCed_1
    }
}

impl BasicCrossThreadPersistent_Parent_a029 {
    #[inline]
    pub unsafe fn Get(this: *const Self) -> *mut Parent {
        PersistentBase::GetValue(&raw const (*this).base_CrossThreadPersistentBase.base) as *mut Parent
    }
}

impl BasicCrossThreadPersistent_Parent_05db {
    #[inline]
    pub unsafe fn Get(this: *const Self) -> *mut Parent {
        PersistentBase::GetValue(&raw const (*this).base_CrossThreadPersistentBase.base) as *mut Parent
    }
}

impl BasicCrossThreadPersistent_GCed_9b4e {
    // *
    // Clears the stored object.
    #[inline]
    pub unsafe fn Clear(this: *mut Self) {
        let mut guard = rt::room!(PersistentRegionLock);
        PersistentRegionLock::ctor(&raw mut guard);
        let _guard = rt::guard(&raw mut guard);
        Self::AssignSafe(
            this,
            &raw mut guard,
            std::ptr::null_mut::<crate::test_::unittests::heap::cppgc::cross_thread_persistent_unittest::GCed>(),
        );
    }
}

impl BasicCrossThreadPersistent_GCed_69a7 {
    #[inline]
    pub unsafe fn Clear(this: *mut Self) {
        let mut guard = rt::room!(PersistentRegionLock);
        PersistentRegionLock::ctor(&raw mut guard);
        let _guard = rt::guard(&raw mut guard);
        Self::AssignSafe(this, &raw mut guard, std::ptr::null_mut::<GCed>());
    }
}

impl BasicCrossThreadPersistent_GCed_e4e9 {
    #[inline]
    pub unsafe fn Clear(this: *mut Self) {
        let mut guard = rt::room!(PersistentRegionLock);
        PersistentRegionLock::ctor(&raw mut guard);
        let _guard = rt::guard(&raw mut guard);
        Self::AssignSafe(this, &raw mut guard, std::ptr::null_mut::<GCed>());
    }
}

impl BasicCrossThreadPersistent_GCed_7daa {
    #[inline]
    pub unsafe fn Clear(this: *mut Self) {
        let mut guard = rt::room!(PersistentRegionLock);
        PersistentRegionLock::ctor(&raw mut guard);
        let _guard = rt::guard(&raw mut guard);
        Self::AssignSafe(
            this,
            &raw mut guard,
            std::ptr::null_mut::<crate::test_::unittests::heap::cppgc::cross_thread_persistent_unittest::GCed>(),
        );
    }
}

impl BasicCrossThreadPersistent_GCed_69a7 {
    // *
    // Returns a pointer to the stored object and releases it.
    //
    // Note: **Not thread-safe.**
    //
    // \returns a pointer to the stored object.
    #[inline]
    pub unsafe fn Release(this: *mut Self) -> *mut GCed {
        let result = Self::Get(this);
        Self::Clear(this);
        result
    }
}

impl BasicCrossThreadPersistent_GCed_e4e9 {
    #[inline]
    pub unsafe fn Release(this: *mut Self) -> *mut GCed {
        let result = Self::Get(this);
        Self::Clear(this);
        result
    }
}

impl BasicCrossThreadPersistent_cf97 {
    // *
    // Conversio to boolean.
    //
    // Note: **Not thread-safe.**
    //
    // \returns true if an actual object has been stored and false otherwise.
    #[inline]
    pub unsafe fn to_bool(this: *const Self) -> bool { !Self::Get(this).is_null() }
}

impl BasicCrossThreadPersistent_3b10 {
    #[inline]
    pub unsafe fn to_bool(this: *const Self) -> bool { !Self::Get(this).is_null() }
}

impl BasicCrossThreadPersistent_GCed_9b4e {
    #[inline]
    pub unsafe fn to_bool(this: *const Self) -> bool { !Self::Get(this).is_null() }
}

impl BasicCrossThreadPersistent_GCed_7daa {
    #[inline]
    pub unsafe fn to_bool(this: *const Self) -> bool { !Self::Get(this).is_null() }
}

impl BasicCrossThreadPersistent_GCed_1_85ff {
    #[inline]
    pub unsafe fn to_bool(this: *const Self) -> bool { !Self::Get(this).is_null() }
}

impl BasicCrossThreadPersistent_GCed_1_1c30 {
    #[inline]
    pub unsafe fn to_bool(this: *const Self) -> bool { !Self::Get(this).is_null() }
}

impl BasicCrossThreadPersistent_DerivedGCed_74c2 {
    // *
    // Conversion to object of type T.
    //
    // Note: **Not thread-safe.**
    //
    // \returns the object.
    #[inline]
    pub unsafe fn to_DerivedGCed_ptr(this: *const Self) -> *mut DerivedGCed { Self::Get(this) }
}

impl BasicCrossThreadPersistent_DerivedGCed_7de3 {
    #[inline]
    pub unsafe fn to_DerivedGCed_ptr(this: *const Self) -> *mut DerivedGCed { Self::Get(this) }
}

impl BasicCrossThreadPersistent_GCed_69a7 {
    #[inline]
    pub unsafe fn to_GCed_ptr(this: *const Self) -> *mut GCed { Self::Get(this) }
}

impl BasicCrossThreadPersistent_GCed_e4e9 {
    #[inline]
    pub unsafe fn to_GCed_ptr(this: *const Self) -> *mut GCed { Self::Get(this) }
}

impl BasicCrossThreadPersistent_GCed_7daa {
    #[inline]
    pub unsafe fn op_deref(
        this: *const Self,
    ) -> *mut crate::test_::unittests::heap::cppgc::cross_thread_persistent_unittest::GCed {
        Self::Get(this)
    }
}

impl BasicCrossThreadPersistent_Parent_a029 {
    #[inline]
    pub unsafe fn To_Child_fadc(ret: *mut BasicCrossThreadPersistent_Child_5888, this: *const Self) {
        let mut guard = rt::room!(PersistentRegionLock);
        PersistentRegionLock::ctor(&raw mut guard);
        let _guard = rt::guard(&raw mut guard);
        BasicCrossThreadPersistent_Child_5888::ctor(
            ret,
            rt::zeroed!(BasicCrossThreadPersistent_Child_5888_UnsafeCtorTag),
            Self::Get(this) as *mut Child,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_f0b83.p() }),
        );
    }
}

impl BasicCrossThreadPersistent_Parent_05db {
    #[inline]
    pub unsafe fn To_Child_b82d(ret: *mut BasicCrossThreadPersistent_Child_e950, this: *const Self) {
        let mut guard = rt::room!(PersistentRegionLock);
        PersistentRegionLock::ctor(&raw mut guard);
        let _guard = rt::guard(&raw mut guard);
        BasicCrossThreadPersistent_Child_e950::ctor(
            ret,
            rt::zeroed!(BasicCrossThreadPersistent_Child_e950_UnsafeCtorTag),
            Self::Get(this) as *mut Child,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_7cff5.p() }),
        );
    }
}

impl BasicCrossThreadPersistent_GCed_e4e9 {
    #[inline]
    pub unsafe fn Lock_GCed_void(ret: *mut BasicCrossThreadPersistent_GCed_69a7, this: *const Self) {
        BasicCrossThreadPersistent_GCed_69a7::ctor_GCed_4221(
            ret,
            this,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_342a6.p() }),
        );
    }
}

impl BasicCrossThreadPersistent_const_GCed_4fa2 {
    #[inline]
    pub unsafe fn IsValid(ptr: *const rt::c_void) -> bool {
        !ptr.is_null() && ptr != kSentinelPointer.to_void_ptr_const_void()
    }
}

impl BasicCrossThreadPersistent_const_GCed_1d10 {
    #[inline]
    pub unsafe fn IsValid(ptr: *const rt::c_void) -> bool {
        !ptr.is_null() && ptr != kSentinelPointer.to_void_ptr_const_void()
    }
}

impl BasicCrossThreadPersistent_Child_5888 {
    #[inline]
    pub unsafe fn IsValid(ptr: *const rt::c_void) -> bool {
        !ptr.is_null() && ptr != kSentinelPointer.to_void_ptr_const_void()
    }
}

impl BasicCrossThreadPersistent_Child_e950 {
    #[inline]
    pub unsafe fn IsValid(ptr: *const rt::c_void) -> bool {
        !ptr.is_null() && ptr != kSentinelPointer.to_void_ptr_const_void()
    }
}

impl BasicCrossThreadPersistent_cf97 {
    #[inline]
    pub unsafe fn IsValid(ptr: *const rt::c_void) -> bool {
        !ptr.is_null() && ptr != kSentinelPointer.to_void_ptr_const_void()
    }
}

impl BasicCrossThreadPersistent_3b10 {
    #[inline]
    pub unsafe fn IsValid(ptr: *const rt::c_void) -> bool {
        !ptr.is_null() && ptr != kSentinelPointer.to_void_ptr_const_void()
    }
}

impl BasicCrossThreadPersistent_DerivedGCed_74c2 {
    #[inline]
    pub unsafe fn IsValid(ptr: *const rt::c_void) -> bool {
        !ptr.is_null() && ptr != kSentinelPointer.to_void_ptr_const_void()
    }
}

impl BasicCrossThreadPersistent_DerivedGCed_7de3 {
    #[inline]
    pub unsafe fn IsValid(ptr: *const rt::c_void) -> bool {
        !ptr.is_null() && ptr != kSentinelPointer.to_void_ptr_const_void()
    }
}

impl BasicCrossThreadPersistent_GCed_69a7 {
    #[inline]
    pub unsafe fn IsValid(ptr: *const rt::c_void) -> bool {
        !ptr.is_null() && ptr != kSentinelPointer.to_void_ptr_const_void()
    }
}

impl BasicCrossThreadPersistent_GCed_9b4e {
    #[inline]
    pub unsafe fn IsValid(ptr: *const rt::c_void) -> bool {
        !ptr.is_null() && ptr != kSentinelPointer.to_void_ptr_const_void()
    }
}

impl BasicCrossThreadPersistent_GCed_e4e9 {
    #[inline]
    pub unsafe fn IsValid(ptr: *const rt::c_void) -> bool {
        !ptr.is_null() && ptr != kSentinelPointer.to_void_ptr_const_void()
    }
}

impl BasicCrossThreadPersistent_GCed_7daa {
    #[inline]
    pub unsafe fn IsValid(ptr: *const rt::c_void) -> bool {
        !ptr.is_null() && ptr != kSentinelPointer.to_void_ptr_const_void()
    }
}

impl BasicCrossThreadPersistent_GCed_1_85ff {
    #[inline]
    pub unsafe fn IsValid(ptr: *const rt::c_void) -> bool {
        !ptr.is_null() && ptr != kSentinelPointer.to_void_ptr_const_void()
    }
}

impl BasicCrossThreadPersistent_GCed_1_1c30 {
    #[inline]
    pub unsafe fn IsValid(ptr: *const rt::c_void) -> bool {
        !ptr.is_null() && ptr != kSentinelPointer.to_void_ptr_const_void()
    }
}

impl BasicCrossThreadPersistent_IncompleteType_40b0 {
    #[inline]
    pub unsafe fn IsValid(ptr: *const rt::c_void) -> bool {
        !ptr.is_null() && ptr != kSentinelPointer.to_void_ptr_const_void()
    }
}

impl BasicCrossThreadPersistent_IncompleteType_162e {
    #[inline]
    pub unsafe fn IsValid(ptr: *const rt::c_void) -> bool {
        !ptr.is_null() && ptr != kSentinelPointer.to_void_ptr_const_void()
    }
}

impl BasicCrossThreadPersistent_Parent_a029 {
    #[inline]
    pub unsafe fn IsValid(ptr: *const rt::c_void) -> bool {
        !ptr.is_null() && ptr != kSentinelPointer.to_void_ptr_const_void()
    }
}

impl BasicCrossThreadPersistent_Parent_05db {
    #[inline]
    pub unsafe fn IsValid(ptr: *const rt::c_void) -> bool {
        !ptr.is_null() && ptr != kSentinelPointer.to_void_ptr_const_void()
    }
}

impl BasicCrossThreadPersistent_GCed_74bc {
    #[inline]
    pub unsafe fn IsValid(ptr: *const rt::c_void) -> bool {
        !ptr.is_null() && ptr != kSentinelPointer.to_void_ptr_const_void()
    }
}

impl BasicCrossThreadPersistent_const_GCed_4fa2 {
    #[inline]
    pub unsafe fn TraceAsRoot(root_visitor: *mut RootVisitor, ptr: *const rt::c_void) {
        RootVisitor::Trace_a482(root_visitor, ptr as *const Self);
    }
}

impl BasicCrossThreadPersistent_const_GCed_1d10 {
    #[inline]
    pub unsafe fn TraceAsRoot(root_visitor: *mut RootVisitor, ptr: *const rt::c_void) {
        RootVisitor::Trace_1cd1(root_visitor, ptr as *const Self);
    }
}

impl BasicCrossThreadPersistent_Child_5888 {
    #[inline]
    pub unsafe fn TraceAsRoot(root_visitor: *mut RootVisitor, ptr: *const rt::c_void) {
        RootVisitor::Trace_a42c(root_visitor, ptr as *const Self);
    }
}

impl BasicCrossThreadPersistent_Child_e950 {
    #[inline]
    pub unsafe fn TraceAsRoot(root_visitor: *mut RootVisitor, ptr: *const rt::c_void) {
        RootVisitor::Trace_6e8b(root_visitor, ptr as *const Self);
    }
}

impl BasicCrossThreadPersistent_cf97 {
    #[inline]
    pub unsafe fn TraceAsRoot(root_visitor: *mut RootVisitor, ptr: *const rt::c_void) {
        RootVisitor::Trace_26a1(root_visitor, ptr as *const Self);
    }
}

impl BasicCrossThreadPersistent_3b10 {
    #[inline]
    pub unsafe fn TraceAsRoot(root_visitor: *mut RootVisitor, ptr: *const rt::c_void) {
        RootVisitor::Trace_7ed1(root_visitor, ptr as *const Self);
    }
}

impl BasicCrossThreadPersistent_DerivedGCed_74c2 {
    #[inline]
    pub unsafe fn TraceAsRoot(root_visitor: *mut RootVisitor, ptr: *const rt::c_void) {
        RootVisitor::Trace_c955(root_visitor, ptr as *const Self);
    }
}

impl BasicCrossThreadPersistent_DerivedGCed_7de3 {
    #[inline]
    pub unsafe fn TraceAsRoot(root_visitor: *mut RootVisitor, ptr: *const rt::c_void) {
        RootVisitor::Trace_6d0f(root_visitor, ptr as *const Self);
    }
}

impl BasicCrossThreadPersistent_GCed_9b4e {
    #[inline]
    pub unsafe fn TraceAsRoot(root_visitor: *mut RootVisitor, ptr: *const rt::c_void) {
        RootVisitor::Trace_2a6b(root_visitor, ptr as *const Self);
    }
}

impl BasicCrossThreadPersistent_GCed_69a7 {
    #[inline]
    pub unsafe fn TraceAsRoot(root_visitor: *mut RootVisitor, ptr: *const rt::c_void) {
        RootVisitor::Trace_8e30(root_visitor, ptr as *const Self);
    }
}

impl BasicCrossThreadPersistent_GCed_e4e9 {
    #[inline]
    pub unsafe fn TraceAsRoot(root_visitor: *mut RootVisitor, ptr: *const rt::c_void) {
        RootVisitor::Trace_0ad9(root_visitor, ptr as *const Self);
    }
}

impl BasicCrossThreadPersistent_GCed_7daa {
    #[inline]
    pub unsafe fn TraceAsRoot(root_visitor: *mut RootVisitor, ptr: *const rt::c_void) {
        RootVisitor::Trace_69cb(root_visitor, ptr as *const Self);
    }
}

impl BasicCrossThreadPersistent_GCed_1_85ff {
    #[inline]
    pub unsafe fn TraceAsRoot(root_visitor: *mut RootVisitor, ptr: *const rt::c_void) {
        RootVisitor::Trace_a4e4(root_visitor, ptr as *const Self);
    }
}

impl BasicCrossThreadPersistent_GCed_1_1c30 {
    #[inline]
    pub unsafe fn TraceAsRoot(root_visitor: *mut RootVisitor, ptr: *const rt::c_void) {
        RootVisitor::Trace_1595(root_visitor, ptr as *const Self);
    }
}

impl BasicCrossThreadPersistent_Parent_a029 {
    #[inline]
    pub unsafe fn TraceAsRoot(root_visitor: *mut RootVisitor, ptr: *const rt::c_void) {
        RootVisitor::Trace_1fa7(root_visitor, ptr as *const Self);
    }
}

impl BasicCrossThreadPersistent_Parent_05db {
    #[inline]
    pub unsafe fn TraceAsRoot(root_visitor: *mut RootVisitor, ptr: *const rt::c_void) {
        RootVisitor::Trace_bab6(root_visitor, ptr as *const Self);
    }
}

impl BasicCrossThreadPersistent_GCed_74bc {
    #[inline]
    pub unsafe fn TraceAsRoot(root_visitor: *mut RootVisitor, ptr: *const rt::c_void) {
        RootVisitor::Trace_87cd(root_visitor, ptr as *const Self);
    }
}

impl BasicCrossThreadPersistent_cf97 {
    #[inline]
    pub unsafe fn AssignUnsafe(this: *mut Self, ptr: *mut Cloner_CrossThreadPersistent) {
        let mut old_value = PersistentBase::GetValue(&raw const (*this).base_CrossThreadPersistentBase.base);
        if Self::IsValid(old_value) {
            let mut guard = rt::room!(PersistentRegionLock);
            PersistentRegionLock::ctor(&raw mut guard);
            let _guard = rt::guard(&raw mut guard);
            old_value = PersistentBase::GetValue(&raw const (*this).base_CrossThreadPersistentBase.base);
            // The fast path check (IsValid()) does not acquire the lock. Reload
            // the value to ensure the reference has not been cleared.
            if Self::IsValid(old_value) {
                let region: *mut CrossThreadPersistentRegion =
                    StrongCrossThreadPersistentPolicy::GetPersistentRegion(old_value);
                if Self::IsValid(ptr as *const rt::c_void)
                    && region == StrongCrossThreadPersistentPolicy::GetPersistentRegion(ptr as *const rt::c_void)
                {
                    PersistentBase::SetValue(
                        &raw mut (*this).base_CrossThreadPersistentBase.base,
                        ptr as *const rt::c_void,
                    );
                    return;
                }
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
        PersistentBase::SetValue(&raw mut (*this).base_CrossThreadPersistentBase.base, ptr as *const rt::c_void);
        if !Self::IsValid(ptr as *const rt::c_void) {
            return;
        }
        let mut guard = rt::room!(PersistentRegionLock);
        PersistentRegionLock::ctor(&raw mut guard);
        let _guard_2 = rt::guard(&raw mut guard);
        PersistentBase::SetNode(
            &raw mut (*this).base_CrossThreadPersistentBase.base,
            CrossThreadPersistentRegion::AllocateNode(
                StrongCrossThreadPersistentPolicy::GetPersistentRegion(ptr as *const rt::c_void),
                this as *mut rt::c_void,
                Some(Self::TraceAsRoot),
            ),
        );
    }
}

impl BasicCrossThreadPersistent_3b10 {
    #[inline]
    pub unsafe fn AssignUnsafe(this: *mut Self, ptr: *mut Cloner_WeakCrossThreadPersistent) {
        let mut old_value = PersistentBase::GetValue(&raw const (*this).base_CrossThreadPersistentBase.base);
        if Self::IsValid(old_value) {
            let mut guard = rt::room!(PersistentRegionLock);
            PersistentRegionLock::ctor(&raw mut guard);
            let _guard = rt::guard(&raw mut guard);
            old_value = PersistentBase::GetValue(&raw const (*this).base_CrossThreadPersistentBase.base);
            // The fast path check (IsValid()) does not acquire the lock. Reload
            // the value to ensure the reference has not been cleared.
            if Self::IsValid(old_value) {
                let region: *mut CrossThreadPersistentRegion =
                    WeakCrossThreadPersistentPolicy::GetPersistentRegion(old_value);
                if Self::IsValid(ptr as *const rt::c_void)
                    && region == WeakCrossThreadPersistentPolicy::GetPersistentRegion(ptr as *const rt::c_void)
                {
                    PersistentBase::SetValue(
                        &raw mut (*this).base_CrossThreadPersistentBase.base,
                        ptr as *const rt::c_void,
                    );
                    return;
                }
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
        PersistentBase::SetValue(&raw mut (*this).base_CrossThreadPersistentBase.base, ptr as *const rt::c_void);
        if !Self::IsValid(ptr as *const rt::c_void) {
            return;
        }
        let mut guard = rt::room!(PersistentRegionLock);
        PersistentRegionLock::ctor(&raw mut guard);
        let _guard_2 = rt::guard(&raw mut guard);
        PersistentBase::SetNode(
            &raw mut (*this).base_CrossThreadPersistentBase.base,
            CrossThreadPersistentRegion::AllocateNode(
                WeakCrossThreadPersistentPolicy::GetPersistentRegion(ptr as *const rt::c_void),
                this as *mut rt::c_void,
                Some(Self::TraceAsRoot),
            ),
        );
    }
}

impl BasicCrossThreadPersistent_GCed_69a7 {
    #[inline]
    pub unsafe fn AssignUnsafe(this: *mut Self, ptr: *mut GCed) {
        let mut old_value = PersistentBase::GetValue(&raw const (*this).base_CrossThreadPersistentBase.base);
        if Self::IsValid(old_value) {
            let mut guard = rt::room!(PersistentRegionLock);
            PersistentRegionLock::ctor(&raw mut guard);
            let _guard = rt::guard(&raw mut guard);
            old_value = PersistentBase::GetValue(&raw const (*this).base_CrossThreadPersistentBase.base);
            // The fast path check (IsValid()) does not acquire the lock. Reload
            // the value to ensure the reference has not been cleared.
            if Self::IsValid(old_value) {
                let region: *mut CrossThreadPersistentRegion =
                    StrongCrossThreadPersistentPolicy::GetPersistentRegion(old_value);
                if Self::IsValid(ptr as *const rt::c_void)
                    && region == StrongCrossThreadPersistentPolicy::GetPersistentRegion(ptr as *const rt::c_void)
                {
                    PersistentBase::SetValue(
                        &raw mut (*this).base_CrossThreadPersistentBase.base,
                        ptr as *const rt::c_void,
                    );
                    return;
                }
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
        PersistentBase::SetValue(&raw mut (*this).base_CrossThreadPersistentBase.base, ptr as *const rt::c_void);
        if !Self::IsValid(ptr as *const rt::c_void) {
            return;
        }
        let mut guard = rt::room!(PersistentRegionLock);
        PersistentRegionLock::ctor(&raw mut guard);
        let _guard_2 = rt::guard(&raw mut guard);
        PersistentBase::SetNode(
            &raw mut (*this).base_CrossThreadPersistentBase.base,
            CrossThreadPersistentRegion::AllocateNode(
                StrongCrossThreadPersistentPolicy::GetPersistentRegion(ptr as *const rt::c_void),
                this as *mut rt::c_void,
                Some(Self::TraceAsRoot),
            ),
        );
    }
}

impl BasicCrossThreadPersistent_GCed_e4e9 {
    #[inline]
    pub unsafe fn AssignUnsafe(this: *mut Self, ptr: *mut GCed) {
        let mut old_value = PersistentBase::GetValue(&raw const (*this).base_CrossThreadPersistentBase.base);
        if Self::IsValid(old_value) {
            let mut guard = rt::room!(PersistentRegionLock);
            PersistentRegionLock::ctor(&raw mut guard);
            let _guard = rt::guard(&raw mut guard);
            old_value = PersistentBase::GetValue(&raw const (*this).base_CrossThreadPersistentBase.base);
            // The fast path check (IsValid()) does not acquire the lock. Reload
            // the value to ensure the reference has not been cleared.
            if Self::IsValid(old_value) {
                let region: *mut CrossThreadPersistentRegion =
                    WeakCrossThreadPersistentPolicy::GetPersistentRegion(old_value);
                if Self::IsValid(ptr as *const rt::c_void)
                    && region == WeakCrossThreadPersistentPolicy::GetPersistentRegion(ptr as *const rt::c_void)
                {
                    PersistentBase::SetValue(
                        &raw mut (*this).base_CrossThreadPersistentBase.base,
                        ptr as *const rt::c_void,
                    );
                    return;
                }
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
        PersistentBase::SetValue(&raw mut (*this).base_CrossThreadPersistentBase.base, ptr as *const rt::c_void);
        if !Self::IsValid(ptr as *const rt::c_void) {
            return;
        }
        let mut guard = rt::room!(PersistentRegionLock);
        PersistentRegionLock::ctor(&raw mut guard);
        let _guard_2 = rt::guard(&raw mut guard);
        PersistentBase::SetNode(
            &raw mut (*this).base_CrossThreadPersistentBase.base,
            CrossThreadPersistentRegion::AllocateNode(
                WeakCrossThreadPersistentPolicy::GetPersistentRegion(ptr as *const rt::c_void),
                this as *mut rt::c_void,
                Some(Self::TraceAsRoot),
            ),
        );
    }
}

impl BasicCrossThreadPersistent_GCed_1_85ff {
    #[inline]
    pub unsafe fn AssignUnsafe(this: *mut Self, ptr: *mut GCed_1) {
        let mut old_value = PersistentBase::GetValue(&raw const (*this).base_CrossThreadPersistentBase.base);
        if Self::IsValid(old_value) {
            let mut guard = rt::room!(PersistentRegionLock);
            PersistentRegionLock::ctor(&raw mut guard);
            let _guard = rt::guard(&raw mut guard);
            old_value = PersistentBase::GetValue(&raw const (*this).base_CrossThreadPersistentBase.base);
            // The fast path check (IsValid()) does not acquire the lock. Reload
            // the value to ensure the reference has not been cleared.
            if Self::IsValid(old_value) {
                let region: *mut CrossThreadPersistentRegion =
                    StrongCrossThreadPersistentPolicy::GetPersistentRegion(old_value);
                if Self::IsValid(ptr as *const rt::c_void)
                    && region == StrongCrossThreadPersistentPolicy::GetPersistentRegion(ptr as *const rt::c_void)
                {
                    PersistentBase::SetValue(
                        &raw mut (*this).base_CrossThreadPersistentBase.base,
                        ptr as *const rt::c_void,
                    );
                    return;
                }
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
        PersistentBase::SetValue(&raw mut (*this).base_CrossThreadPersistentBase.base, ptr as *const rt::c_void);
        if !Self::IsValid(ptr as *const rt::c_void) {
            return;
        }
        let mut guard = rt::room!(PersistentRegionLock);
        PersistentRegionLock::ctor(&raw mut guard);
        let _guard_2 = rt::guard(&raw mut guard);
        PersistentBase::SetNode(
            &raw mut (*this).base_CrossThreadPersistentBase.base,
            CrossThreadPersistentRegion::AllocateNode(
                StrongCrossThreadPersistentPolicy::GetPersistentRegion(ptr as *const rt::c_void),
                this as *mut rt::c_void,
                Some(Self::TraceAsRoot),
            ),
        );
    }
}

impl BasicCrossThreadPersistent_GCed_1_1c30 {
    #[inline]
    pub unsafe fn AssignUnsafe(this: *mut Self, ptr: *mut GCed_1) {
        let mut old_value = PersistentBase::GetValue(&raw const (*this).base_CrossThreadPersistentBase.base);
        if Self::IsValid(old_value) {
            let mut guard = rt::room!(PersistentRegionLock);
            PersistentRegionLock::ctor(&raw mut guard);
            let _guard = rt::guard(&raw mut guard);
            old_value = PersistentBase::GetValue(&raw const (*this).base_CrossThreadPersistentBase.base);
            // The fast path check (IsValid()) does not acquire the lock. Reload
            // the value to ensure the reference has not been cleared.
            if Self::IsValid(old_value) {
                let region: *mut CrossThreadPersistentRegion =
                    WeakCrossThreadPersistentPolicy::GetPersistentRegion(old_value);
                if Self::IsValid(ptr as *const rt::c_void)
                    && region == WeakCrossThreadPersistentPolicy::GetPersistentRegion(ptr as *const rt::c_void)
                {
                    PersistentBase::SetValue(
                        &raw mut (*this).base_CrossThreadPersistentBase.base,
                        ptr as *const rt::c_void,
                    );
                    return;
                }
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
        PersistentBase::SetValue(&raw mut (*this).base_CrossThreadPersistentBase.base, ptr as *const rt::c_void);
        if !Self::IsValid(ptr as *const rt::c_void) {
            return;
        }
        let mut guard = rt::room!(PersistentRegionLock);
        PersistentRegionLock::ctor(&raw mut guard);
        let _guard_2 = rt::guard(&raw mut guard);
        PersistentBase::SetNode(
            &raw mut (*this).base_CrossThreadPersistentBase.base,
            CrossThreadPersistentRegion::AllocateNode(
                WeakCrossThreadPersistentPolicy::GetPersistentRegion(ptr as *const rt::c_void),
                this as *mut rt::c_void,
                Some(Self::TraceAsRoot),
            ),
        );
    }
}

impl BasicCrossThreadPersistent_GCed_9b4e {
    #[inline]
    pub unsafe fn AssignSafe(
        this: *mut Self,
        p1: *mut PersistentRegionLock,
        ptr: *mut crate::test_::unittests::heap::cppgc::cross_thread_persistent_unittest::GCed,
    ) {
        PersistentRegionLock::AssertLocked();
        let old_value = PersistentBase::GetValue(&raw const (*this).base_CrossThreadPersistentBase.base);
        if Self::IsValid(old_value) {
            let region: *mut CrossThreadPersistentRegion =
                StrongCrossThreadPersistentPolicy::GetPersistentRegion(old_value);
            if Self::IsValid(ptr as *const rt::c_void)
                && region == StrongCrossThreadPersistentPolicy::GetPersistentRegion(ptr as *const rt::c_void)
            {
                PersistentBase::SetValue(
                    &raw mut (*this).base_CrossThreadPersistentBase.base,
                    ptr as *const rt::c_void,
                );
                return;
            }
            CrossThreadPersistentRegion::FreeNode(
                region,
                PersistentBase::GetNode(&raw const (*this).base_CrossThreadPersistentBase.base),
            );
            PersistentBase::SetNode(
                &raw mut (*this).base_CrossThreadPersistentBase.base,
                std::ptr::null_mut::<PersistentNode>(),
            );
        }
        PersistentBase::SetValue(&raw mut (*this).base_CrossThreadPersistentBase.base, ptr as *const rt::c_void);
        if !Self::IsValid(ptr as *const rt::c_void) {
            return;
        }
        PersistentBase::SetNode(
            &raw mut (*this).base_CrossThreadPersistentBase.base,
            CrossThreadPersistentRegion::AllocateNode(
                StrongCrossThreadPersistentPolicy::GetPersistentRegion(ptr as *const rt::c_void),
                this as *mut rt::c_void,
                Some(Self::TraceAsRoot),
            ),
        );
    }
}

impl BasicCrossThreadPersistent_GCed_69a7 {
    #[inline]
    pub unsafe fn AssignSafe(this: *mut Self, p1: *mut PersistentRegionLock, ptr: *mut GCed) {
        PersistentRegionLock::AssertLocked();
        let old_value = PersistentBase::GetValue(&raw const (*this).base_CrossThreadPersistentBase.base);
        if Self::IsValid(old_value) {
            let region: *mut CrossThreadPersistentRegion =
                StrongCrossThreadPersistentPolicy::GetPersistentRegion(old_value);
            if Self::IsValid(ptr as *const rt::c_void)
                && region == StrongCrossThreadPersistentPolicy::GetPersistentRegion(ptr as *const rt::c_void)
            {
                PersistentBase::SetValue(
                    &raw mut (*this).base_CrossThreadPersistentBase.base,
                    ptr as *const rt::c_void,
                );
                return;
            }
            CrossThreadPersistentRegion::FreeNode(
                region,
                PersistentBase::GetNode(&raw const (*this).base_CrossThreadPersistentBase.base),
            );
            PersistentBase::SetNode(
                &raw mut (*this).base_CrossThreadPersistentBase.base,
                std::ptr::null_mut::<PersistentNode>(),
            );
        }
        PersistentBase::SetValue(&raw mut (*this).base_CrossThreadPersistentBase.base, ptr as *const rt::c_void);
        if !Self::IsValid(ptr as *const rt::c_void) {
            return;
        }
        PersistentBase::SetNode(
            &raw mut (*this).base_CrossThreadPersistentBase.base,
            CrossThreadPersistentRegion::AllocateNode(
                StrongCrossThreadPersistentPolicy::GetPersistentRegion(ptr as *const rt::c_void),
                this as *mut rt::c_void,
                Some(Self::TraceAsRoot),
            ),
        );
    }
}

impl BasicCrossThreadPersistent_GCed_e4e9 {
    #[inline]
    pub unsafe fn AssignSafe(this: *mut Self, p1: *mut PersistentRegionLock, ptr: *mut GCed) {
        PersistentRegionLock::AssertLocked();
        let old_value = PersistentBase::GetValue(&raw const (*this).base_CrossThreadPersistentBase.base);
        if Self::IsValid(old_value) {
            let region: *mut CrossThreadPersistentRegion =
                WeakCrossThreadPersistentPolicy::GetPersistentRegion(old_value);
            if Self::IsValid(ptr as *const rt::c_void)
                && region == WeakCrossThreadPersistentPolicy::GetPersistentRegion(ptr as *const rt::c_void)
            {
                PersistentBase::SetValue(
                    &raw mut (*this).base_CrossThreadPersistentBase.base,
                    ptr as *const rt::c_void,
                );
                return;
            }
            CrossThreadPersistentRegion::FreeNode(
                region,
                PersistentBase::GetNode(&raw const (*this).base_CrossThreadPersistentBase.base),
            );
            PersistentBase::SetNode(
                &raw mut (*this).base_CrossThreadPersistentBase.base,
                std::ptr::null_mut::<PersistentNode>(),
            );
        }
        PersistentBase::SetValue(&raw mut (*this).base_CrossThreadPersistentBase.base, ptr as *const rt::c_void);
        if !Self::IsValid(ptr as *const rt::c_void) {
            return;
        }
        PersistentBase::SetNode(
            &raw mut (*this).base_CrossThreadPersistentBase.base,
            CrossThreadPersistentRegion::AllocateNode(
                WeakCrossThreadPersistentPolicy::GetPersistentRegion(ptr as *const rt::c_void),
                this as *mut rt::c_void,
                Some(Self::TraceAsRoot),
            ),
        );
    }
}

impl BasicCrossThreadPersistent_GCed_7daa {
    #[inline]
    pub unsafe fn AssignSafe(
        this: *mut Self,
        p1: *mut PersistentRegionLock,
        ptr: *mut crate::test_::unittests::heap::cppgc::cross_thread_persistent_unittest::GCed,
    ) {
        PersistentRegionLock::AssertLocked();
        let old_value = PersistentBase::GetValue(&raw const (*this).base_CrossThreadPersistentBase.base);
        if Self::IsValid(old_value) {
            let region: *mut CrossThreadPersistentRegion =
                WeakCrossThreadPersistentPolicy::GetPersistentRegion(old_value);
            if Self::IsValid(ptr as *const rt::c_void)
                && region == WeakCrossThreadPersistentPolicy::GetPersistentRegion(ptr as *const rt::c_void)
            {
                PersistentBase::SetValue(
                    &raw mut (*this).base_CrossThreadPersistentBase.base,
                    ptr as *const rt::c_void,
                );
                return;
            }
            CrossThreadPersistentRegion::FreeNode(
                region,
                PersistentBase::GetNode(&raw const (*this).base_CrossThreadPersistentBase.base),
            );
            PersistentBase::SetNode(
                &raw mut (*this).base_CrossThreadPersistentBase.base,
                std::ptr::null_mut::<PersistentNode>(),
            );
        }
        PersistentBase::SetValue(&raw mut (*this).base_CrossThreadPersistentBase.base, ptr as *const rt::c_void);
        if !Self::IsValid(ptr as *const rt::c_void) {
            return;
        }
        PersistentBase::SetNode(
            &raw mut (*this).base_CrossThreadPersistentBase.base,
            CrossThreadPersistentRegion::AllocateNode(
                WeakCrossThreadPersistentPolicy::GetPersistentRegion(ptr as *const rt::c_void),
                this as *mut rt::c_void,
                Some(Self::TraceAsRoot),
            ),
        );
    }
}

impl BasicCrossThreadPersistent_Parent_a029 {
    #[inline]
    pub unsafe fn AssignSafe(this: *mut Self, p1: *mut PersistentRegionLock, ptr: *mut Parent) {
        PersistentRegionLock::AssertLocked();
        let old_value = PersistentBase::GetValue(&raw const (*this).base_CrossThreadPersistentBase.base);
        if Self::IsValid(old_value) {
            let region: *mut CrossThreadPersistentRegion =
                StrongCrossThreadPersistentPolicy::GetPersistentRegion(old_value);
            if Self::IsValid(ptr as *const rt::c_void)
                && region == StrongCrossThreadPersistentPolicy::GetPersistentRegion(ptr as *const rt::c_void)
            {
                PersistentBase::SetValue(
                    &raw mut (*this).base_CrossThreadPersistentBase.base,
                    ptr as *const rt::c_void,
                );
                return;
            }
            CrossThreadPersistentRegion::FreeNode(
                region,
                PersistentBase::GetNode(&raw const (*this).base_CrossThreadPersistentBase.base),
            );
            PersistentBase::SetNode(
                &raw mut (*this).base_CrossThreadPersistentBase.base,
                std::ptr::null_mut::<PersistentNode>(),
            );
        }
        PersistentBase::SetValue(&raw mut (*this).base_CrossThreadPersistentBase.base, ptr as *const rt::c_void);
        if !Self::IsValid(ptr as *const rt::c_void) {
            return;
        }
        PersistentBase::SetNode(
            &raw mut (*this).base_CrossThreadPersistentBase.base,
            CrossThreadPersistentRegion::AllocateNode(
                StrongCrossThreadPersistentPolicy::GetPersistentRegion(ptr as *const rt::c_void),
                this as *mut rt::c_void,
                Some(Self::TraceAsRoot),
            ),
        );
    }
}

impl BasicCrossThreadPersistent_Parent_05db {
    #[inline]
    pub unsafe fn AssignSafe(this: *mut Self, p1: *mut PersistentRegionLock, ptr: *mut Parent) {
        PersistentRegionLock::AssertLocked();
        let old_value = PersistentBase::GetValue(&raw const (*this).base_CrossThreadPersistentBase.base);
        if Self::IsValid(old_value) {
            let region: *mut CrossThreadPersistentRegion =
                WeakCrossThreadPersistentPolicy::GetPersistentRegion(old_value);
            if Self::IsValid(ptr as *const rt::c_void)
                && region == WeakCrossThreadPersistentPolicy::GetPersistentRegion(ptr as *const rt::c_void)
            {
                PersistentBase::SetValue(
                    &raw mut (*this).base_CrossThreadPersistentBase.base,
                    ptr as *const rt::c_void,
                );
                return;
            }
            CrossThreadPersistentRegion::FreeNode(
                region,
                PersistentBase::GetNode(&raw const (*this).base_CrossThreadPersistentBase.base),
            );
            PersistentBase::SetNode(
                &raw mut (*this).base_CrossThreadPersistentBase.base,
                std::ptr::null_mut::<PersistentNode>(),
            );
        }
        PersistentBase::SetValue(&raw mut (*this).base_CrossThreadPersistentBase.base, ptr as *const rt::c_void);
        if !Self::IsValid(ptr as *const rt::c_void) {
            return;
        }
        PersistentBase::SetNode(
            &raw mut (*this).base_CrossThreadPersistentBase.base,
            CrossThreadPersistentRegion::AllocateNode(
                WeakCrossThreadPersistentPolicy::GetPersistentRegion(ptr as *const rt::c_void),
                this as *mut rt::c_void,
                Some(Self::TraceAsRoot),
            ),
        );
    }
}

impl BasicCrossThreadPersistent_const_GCed_1d10 {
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

impl BasicCrossThreadPersistent_Child_e950 {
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

impl BasicCrossThreadPersistent_3b10 {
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

impl BasicCrossThreadPersistent_DerivedGCed_7de3 {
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

impl BasicCrossThreadPersistent_GCed_e4e9 {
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

impl BasicCrossThreadPersistent_GCed_7daa {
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

impl BasicCrossThreadPersistent_GCed_1_1c30 {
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

impl BasicCrossThreadPersistent_Parent_05db {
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

impl BasicCrossThreadPersistent_const_GCed_4fa2 {
    #[inline]
    pub unsafe fn LocationFromGC(this: *const Self) -> SourceLocation {
        (*this).base_KeepLocationPolicy.LocationFromGC()
    }
}

impl BasicCrossThreadPersistent_const_GCed_1d10 {
    #[inline]
    pub unsafe fn LocationFromGC(this: *const Self) -> SourceLocation {
        (*this).base_KeepLocationPolicy.LocationFromGC()
    }
}

impl BasicCrossThreadPersistent_Child_5888 {
    #[inline]
    pub unsafe fn LocationFromGC(this: *const Self) -> SourceLocation {
        (*this).base_KeepLocationPolicy.LocationFromGC()
    }
}

impl BasicCrossThreadPersistent_Child_e950 {
    #[inline]
    pub unsafe fn LocationFromGC(this: *const Self) -> SourceLocation {
        (*this).base_KeepLocationPolicy.LocationFromGC()
    }
}

impl BasicCrossThreadPersistent_cf97 {
    #[inline]
    pub unsafe fn LocationFromGC(this: *const Self) -> SourceLocation {
        (*this).base_KeepLocationPolicy.LocationFromGC()
    }
}

impl BasicCrossThreadPersistent_3b10 {
    #[inline]
    pub unsafe fn LocationFromGC(this: *const Self) -> SourceLocation {
        (*this).base_KeepLocationPolicy.LocationFromGC()
    }
}

impl BasicCrossThreadPersistent_DerivedGCed_74c2 {
    #[inline]
    pub unsafe fn LocationFromGC(this: *const Self) -> SourceLocation {
        (*this).base_KeepLocationPolicy.LocationFromGC()
    }
}

impl BasicCrossThreadPersistent_DerivedGCed_7de3 {
    #[inline]
    pub unsafe fn LocationFromGC(this: *const Self) -> SourceLocation {
        (*this).base_KeepLocationPolicy.LocationFromGC()
    }
}

impl BasicCrossThreadPersistent_GCed_9b4e {
    #[inline]
    pub unsafe fn LocationFromGC(this: *const Self) -> SourceLocation {
        (*this).base_KeepLocationPolicy.LocationFromGC()
    }
}

impl BasicCrossThreadPersistent_GCed_69a7 {
    #[inline]
    pub unsafe fn LocationFromGC(this: *const Self) -> SourceLocation {
        (*this).base_KeepLocationPolicy.LocationFromGC()
    }
}

impl BasicCrossThreadPersistent_GCed_e4e9 {
    #[inline]
    pub unsafe fn LocationFromGC(this: *const Self) -> SourceLocation {
        (*this).base_KeepLocationPolicy.LocationFromGC()
    }
}

impl BasicCrossThreadPersistent_GCed_7daa {
    #[inline]
    pub unsafe fn LocationFromGC(this: *const Self) -> SourceLocation {
        (*this).base_KeepLocationPolicy.LocationFromGC()
    }
}

impl BasicCrossThreadPersistent_GCed_1_85ff {
    #[inline]
    pub unsafe fn LocationFromGC(this: *const Self) -> SourceLocation {
        (*this).base_KeepLocationPolicy.LocationFromGC()
    }
}

impl BasicCrossThreadPersistent_GCed_1_1c30 {
    #[inline]
    pub unsafe fn LocationFromGC(this: *const Self) -> SourceLocation {
        (*this).base_KeepLocationPolicy.LocationFromGC()
    }
}

impl BasicCrossThreadPersistent_Parent_a029 {
    #[inline]
    pub unsafe fn LocationFromGC(this: *const Self) -> SourceLocation {
        (*this).base_KeepLocationPolicy.LocationFromGC()
    }
}

impl BasicCrossThreadPersistent_Parent_05db {
    #[inline]
    pub unsafe fn LocationFromGC(this: *const Self) -> SourceLocation {
        (*this).base_KeepLocationPolicy.LocationFromGC()
    }
}

impl BasicCrossThreadPersistent_GCed_74bc {
    #[inline]
    pub unsafe fn LocationFromGC(this: *const Self) -> SourceLocation {
        (*this).base_KeepLocationPolicy.LocationFromGC()
    }
}

impl BasicCrossThreadPersistent_const_GCed_4fa2 {
    #[inline]
    pub unsafe fn GetFromGC(this: *const Self) -> *const GCed {
        CrossThreadPersistentBase::GetValueFromGC(this as *const CrossThreadPersistentBase) as *const GCed
    }
}

impl BasicCrossThreadPersistent_const_GCed_1d10 {
    #[inline]
    pub unsafe fn GetFromGC(this: *const Self) -> *const GCed {
        CrossThreadPersistentBase::GetValueFromGC(this as *const CrossThreadPersistentBase) as *const GCed
    }
}

impl BasicCrossThreadPersistent_Child_5888 {
    #[inline]
    pub unsafe fn GetFromGC(this: *const Self) -> *mut Child {
        CrossThreadPersistentBase::GetValueFromGC(this as *const CrossThreadPersistentBase) as *mut Child
    }
}

impl BasicCrossThreadPersistent_Child_e950 {
    #[inline]
    pub unsafe fn GetFromGC(this: *const Self) -> *mut Child {
        CrossThreadPersistentBase::GetValueFromGC(this as *const CrossThreadPersistentBase) as *mut Child
    }
}

impl BasicCrossThreadPersistent_cf97 {
    #[inline]
    pub unsafe fn GetFromGC(this: *const Self) -> *mut Cloner_CrossThreadPersistent {
        CrossThreadPersistentBase::GetValueFromGC(this as *const CrossThreadPersistentBase)
            as *mut Cloner_CrossThreadPersistent
    }
}

impl BasicCrossThreadPersistent_3b10 {
    #[inline]
    pub unsafe fn GetFromGC(this: *const Self) -> *mut Cloner_WeakCrossThreadPersistent {
        CrossThreadPersistentBase::GetValueFromGC(this as *const CrossThreadPersistentBase)
            as *mut Cloner_WeakCrossThreadPersistent
    }
}

impl BasicCrossThreadPersistent_DerivedGCed_74c2 {
    #[inline]
    pub unsafe fn GetFromGC(this: *const Self) -> *mut DerivedGCed {
        CrossThreadPersistentBase::GetValueFromGC(this as *const CrossThreadPersistentBase) as *mut DerivedGCed
    }
}

impl BasicCrossThreadPersistent_DerivedGCed_7de3 {
    #[inline]
    pub unsafe fn GetFromGC(this: *const Self) -> *mut DerivedGCed {
        CrossThreadPersistentBase::GetValueFromGC(this as *const CrossThreadPersistentBase) as *mut DerivedGCed
    }
}

impl BasicCrossThreadPersistent_GCed_9b4e {
    #[inline]
    pub unsafe fn GetFromGC(
        this: *const Self,
    ) -> *mut crate::test_::unittests::heap::cppgc::cross_thread_persistent_unittest::GCed {
        CrossThreadPersistentBase::GetValueFromGC(this as *const CrossThreadPersistentBase)
            as *mut crate::test_::unittests::heap::cppgc::cross_thread_persistent_unittest::GCed
    }
}

impl BasicCrossThreadPersistent_GCed_69a7 {
    #[inline]
    pub unsafe fn GetFromGC(this: *const Self) -> *mut GCed {
        CrossThreadPersistentBase::GetValueFromGC(this as *const CrossThreadPersistentBase) as *mut GCed
    }
}

impl BasicCrossThreadPersistent_GCed_e4e9 {
    #[inline]
    pub unsafe fn GetFromGC(this: *const Self) -> *mut GCed {
        CrossThreadPersistentBase::GetValueFromGC(this as *const CrossThreadPersistentBase) as *mut GCed
    }
}

impl BasicCrossThreadPersistent_GCed_7daa {
    #[inline]
    pub unsafe fn GetFromGC(
        this: *const Self,
    ) -> *mut crate::test_::unittests::heap::cppgc::cross_thread_persistent_unittest::GCed {
        CrossThreadPersistentBase::GetValueFromGC(this as *const CrossThreadPersistentBase)
            as *mut crate::test_::unittests::heap::cppgc::cross_thread_persistent_unittest::GCed
    }
}

impl BasicCrossThreadPersistent_GCed_1_85ff {
    #[inline]
    pub unsafe fn GetFromGC(this: *const Self) -> *mut GCed_1 {
        CrossThreadPersistentBase::GetValueFromGC(this as *const CrossThreadPersistentBase) as *mut GCed_1
    }
}

impl BasicCrossThreadPersistent_GCed_1_1c30 {
    #[inline]
    pub unsafe fn GetFromGC(this: *const Self) -> *mut GCed_1 {
        CrossThreadPersistentBase::GetValueFromGC(this as *const CrossThreadPersistentBase) as *mut GCed_1
    }
}

impl BasicCrossThreadPersistent_Parent_a029 {
    #[inline]
    pub unsafe fn GetFromGC(this: *const Self) -> *mut Parent {
        CrossThreadPersistentBase::GetValueFromGC(this as *const CrossThreadPersistentBase) as *mut Parent
    }
}

impl BasicCrossThreadPersistent_Parent_05db {
    #[inline]
    pub unsafe fn GetFromGC(this: *const Self) -> *mut Parent {
        CrossThreadPersistentBase::GetValueFromGC(this as *const CrossThreadPersistentBase) as *mut Parent
    }
}

impl BasicCrossThreadPersistent_GCed_74bc {
    #[inline]
    pub unsafe fn GetFromGC(
        this: *const Self,
    ) -> *mut crate::test_::unittests::heap::cppgc_js::unified_heap_snapshot_unittest::GCed {
        CrossThreadPersistentBase::GetValueFromGC(this as *const CrossThreadPersistentBase)
            as *mut crate::test_::unittests::heap::cppgc_js::unified_heap_snapshot_unittest::GCed
    }
}
