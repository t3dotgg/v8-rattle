// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From include/cppgc/cross-thread-persistent.h

use crate::include::cppgc::cross_thread_persistent::{
    BasicCrossThreadPersistent, BasicCrossThreadPersistent_GCed_1_1c30, BasicCrossThreadPersistent_GCed_1_85ff,
    BasicCrossThreadPersistent_UnsafeCtorTag, CrossThreadPersistentBase,
};
use crate::include::cppgc::internal::persistent_node::{CrossThreadPersistentRegion, PersistentNode, PersistentRegionLock};
use crate::include::cppgc::internal::pointer_policies::{
    KeepLocationPolicy, StrongCrossThreadPersistentPolicy, WeakCrossThreadPersistentPolicy,
};
use crate::include::cppgc::persistent::PersistentBase;
use crate::include::cppgc::sentinel_pointer::SentinelPointer;
use crate::include::cppgc::visitor::RootVisitor;
use crate::include::v8_source_location::SourceLocation;
use crate::lib::source_location::source_location;
use crate::opaque::IncompleteType;
use crate::test_::unittests::copies::lib::source_location::{
    __Cr_source_location___impl_value_342a6, __Cr_source_location___impl_value_7cff5,
    __Cr_source_location___impl_value_f0b83,
};
use crate::test_::unittests::heap::cppgc::heap_unittest::Cloner;
use crate::test_::unittests::heap::cppgc::persistent_family_unittest::{Child, DerivedGCed, GCed, Parent};

impl rt::Destroy for BasicCrossThreadPersistent<GCed, StrongCrossThreadPersistentPolicy> {
    #[inline(always)]
    unsafe fn destroy(this: *mut BasicCrossThreadPersistent<GCed, StrongCrossThreadPersistentPolicy>) {
        BasicCrossThreadPersistent::<GCed, StrongCrossThreadPersistentPolicy>::internal_dtor_cf0ff(this)
    }
}

impl rt::Destroy for BasicCrossThreadPersistent<GCed, WeakCrossThreadPersistentPolicy> {
    #[inline(always)]
    unsafe fn destroy(this: *mut BasicCrossThreadPersistent<GCed, WeakCrossThreadPersistentPolicy>) {
        BasicCrossThreadPersistent::<GCed, WeakCrossThreadPersistentPolicy>::internal_dtor_7466d(this)
    }
}

impl rt::Destroy for BasicCrossThreadPersistent<Child, StrongCrossThreadPersistentPolicy> {
    #[inline(always)]
    unsafe fn destroy(this: *mut BasicCrossThreadPersistent<Child, StrongCrossThreadPersistentPolicy>) {
        BasicCrossThreadPersistent::<Child, StrongCrossThreadPersistentPolicy>::internal_dtor_cf0ff(this)
    }
}

impl rt::Destroy for BasicCrossThreadPersistent<Child, WeakCrossThreadPersistentPolicy> {
    #[inline(always)]
    unsafe fn destroy(this: *mut BasicCrossThreadPersistent<Child, WeakCrossThreadPersistentPolicy>) {
        BasicCrossThreadPersistent::<Child, WeakCrossThreadPersistentPolicy>::internal_dtor_7466d(this)
    }
}

impl rt::Destroy for BasicCrossThreadPersistent<Cloner, StrongCrossThreadPersistentPolicy> {
    #[inline(always)]
    unsafe fn destroy(this: *mut BasicCrossThreadPersistent<Cloner, StrongCrossThreadPersistentPolicy>) {
        BasicCrossThreadPersistent::<Cloner, StrongCrossThreadPersistentPolicy>::internal_dtor_cf0ff(this)
    }
}

impl rt::Destroy for BasicCrossThreadPersistent<Cloner, WeakCrossThreadPersistentPolicy> {
    #[inline(always)]
    unsafe fn destroy(this: *mut BasicCrossThreadPersistent<Cloner, WeakCrossThreadPersistentPolicy>) {
        BasicCrossThreadPersistent::<Cloner, WeakCrossThreadPersistentPolicy>::internal_dtor_7466d(this)
    }
}

impl rt::Destroy for BasicCrossThreadPersistent<DerivedGCed, StrongCrossThreadPersistentPolicy> {
    #[inline(always)]
    unsafe fn destroy(this: *mut BasicCrossThreadPersistent<DerivedGCed, StrongCrossThreadPersistentPolicy>) {
        BasicCrossThreadPersistent::<DerivedGCed, StrongCrossThreadPersistentPolicy>::internal_dtor_cf0ff(this)
    }
}

impl rt::Destroy for BasicCrossThreadPersistent<DerivedGCed, WeakCrossThreadPersistentPolicy> {
    #[inline(always)]
    unsafe fn destroy(this: *mut BasicCrossThreadPersistent<DerivedGCed, WeakCrossThreadPersistentPolicy>) {
        BasicCrossThreadPersistent::<DerivedGCed, WeakCrossThreadPersistentPolicy>::internal_dtor_7466d(this)
    }
}

impl rt::Destroy
    for BasicCrossThreadPersistent<
        crate::test_::unittests::heap::cppgc::cross_thread_persistent_unittest::GCed,
        StrongCrossThreadPersistentPolicy,
    >
{
    #[inline(always)]
    unsafe fn destroy(
        this: *mut BasicCrossThreadPersistent<
            crate::test_::unittests::heap::cppgc::cross_thread_persistent_unittest::GCed,
            StrongCrossThreadPersistentPolicy,
        >,
    ) {
        BasicCrossThreadPersistent::<
            crate::test_::unittests::heap::cppgc::cross_thread_persistent_unittest::GCed,
            StrongCrossThreadPersistentPolicy,
        >::internal_dtor_cf0ff(this)
    }
}

impl rt::Destroy
    for BasicCrossThreadPersistent<
        crate::test_::unittests::heap::cppgc::cross_thread_persistent_unittest::GCed,
        WeakCrossThreadPersistentPolicy,
    >
{
    #[inline(always)]
    unsafe fn destroy(
        this: *mut BasicCrossThreadPersistent<
            crate::test_::unittests::heap::cppgc::cross_thread_persistent_unittest::GCed,
            WeakCrossThreadPersistentPolicy,
        >,
    ) {
        BasicCrossThreadPersistent::<
            crate::test_::unittests::heap::cppgc::cross_thread_persistent_unittest::GCed,
            WeakCrossThreadPersistentPolicy,
        >::internal_dtor_7466d(this)
    }
}

impl rt::Destroy for BasicCrossThreadPersistent<IncompleteType, StrongCrossThreadPersistentPolicy> {
    #[inline(always)]
    unsafe fn destroy(this: *mut BasicCrossThreadPersistent<IncompleteType, StrongCrossThreadPersistentPolicy>) {
        BasicCrossThreadPersistent::<IncompleteType, StrongCrossThreadPersistentPolicy>::internal_dtor_cf0ff(this)
    }
}

impl rt::Destroy for BasicCrossThreadPersistent<IncompleteType, WeakCrossThreadPersistentPolicy> {
    #[inline(always)]
    unsafe fn destroy(this: *mut BasicCrossThreadPersistent<IncompleteType, WeakCrossThreadPersistentPolicy>) {
        BasicCrossThreadPersistent::<IncompleteType, WeakCrossThreadPersistentPolicy>::internal_dtor_7466d(this)
    }
}

impl rt::Destroy for BasicCrossThreadPersistent<Parent, StrongCrossThreadPersistentPolicy> {
    #[inline(always)]
    unsafe fn destroy(this: *mut BasicCrossThreadPersistent<Parent, StrongCrossThreadPersistentPolicy>) {
        BasicCrossThreadPersistent::<Parent, StrongCrossThreadPersistentPolicy>::internal_dtor_cf0ff(this)
    }
}

impl rt::Destroy for BasicCrossThreadPersistent<Parent, WeakCrossThreadPersistentPolicy> {
    #[inline(always)]
    unsafe fn destroy(this: *mut BasicCrossThreadPersistent<Parent, WeakCrossThreadPersistentPolicy>) {
        BasicCrossThreadPersistent::<Parent, WeakCrossThreadPersistentPolicy>::internal_dtor_7466d(this)
    }
}

impl rt::Destroy
    for BasicCrossThreadPersistent<
        crate::test_::unittests::heap::cppgc_js::unified_heap_snapshot_unittest::GCed,
        StrongCrossThreadPersistentPolicy,
    >
{
    #[inline(always)]
    unsafe fn destroy(
        this: *mut BasicCrossThreadPersistent<
            crate::test_::unittests::heap::cppgc_js::unified_heap_snapshot_unittest::GCed,
            StrongCrossThreadPersistentPolicy,
        >,
    ) {
        BasicCrossThreadPersistent::<
            crate::test_::unittests::heap::cppgc_js::unified_heap_snapshot_unittest::GCed,
            StrongCrossThreadPersistentPolicy,
        >::internal_dtor_cf0ff(this)
    }
}

impl BasicCrossThreadPersistent<GCed, StrongCrossThreadPersistentPolicy> {
    #[inline]
    pub unsafe fn internal_ctor_GCed_ptr_SourceLocation_27279(this: *mut Self, raw: *const GCed, loc: SourceLocation) {
        *(this as *mut CrossThreadPersistentBase) = CrossThreadPersistentBase::new_void_ptr(raw as *const rt::c_void);
        (*this).base_KeepLocationPolicy = KeepLocationPolicy::new_SourceLocation(loc);
        if !Self::IsValid(raw as *const rt::c_void) {
            return;
        }
        rt::local!(guard, PersistentRegionLock);
        PersistentRegionLock::ctor(guard);
        let _guard = rt::guard(guard);
        let region = StrongCrossThreadPersistentPolicy::GetPersistentRegion(raw as *const rt::c_void);
        PersistentBase::SetNode(
            &raw mut (*this).base_CrossThreadPersistentBase.base,
            CrossThreadPersistentRegion::AllocateNode(
                region,
                this as *mut rt::c_void,
                Some(Self::internal_TraceAsRoot_RootVisitor_ref_void_ptr_fc454),
            ),
        );
    }

    #[inline]
    pub unsafe fn internal_ctor_GCed_ptr_SourceLocation_a197e(this: *mut Self, raw: *mut GCed, loc: SourceLocation) {
        *(this as *mut CrossThreadPersistentBase) = CrossThreadPersistentBase::new_void_ptr(raw as *const rt::c_void);
        (*this).base_KeepLocationPolicy = KeepLocationPolicy::new_SourceLocation(loc);
        if !Self::IsValid(raw as *const rt::c_void) {
            return;
        }
        rt::local!(guard, PersistentRegionLock);
        PersistentRegionLock::ctor(guard);
        let _guard = rt::guard(guard);
        let region = StrongCrossThreadPersistentPolicy::GetPersistentRegion(raw as *const rt::c_void);
        PersistentBase::SetNode(
            &raw mut (*this).base_CrossThreadPersistentBase.base,
            CrossThreadPersistentRegion::AllocateNode(
                region,
                this as *mut rt::c_void,
                Some(Self::internal_TraceAsRoot_RootVisitor_ref_void_ptr_4d60f),
            ),
        );
    }

    #[inline]
    pub unsafe fn internal_ctor_GCed_ref_SourceLocation_18345(this: *mut Self, raw: *mut GCed, loc: SourceLocation) {
        Self::internal_ctor_GCed_ptr_SourceLocation_a197e(this, raw, loc);
    }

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

    /// Heterogeneous ctor.
    #[inline]
    pub unsafe fn ctor_DerivedGCed_be18(
        this: *mut Self,
        other: *const BasicCrossThreadPersistent<DerivedGCed, StrongCrossThreadPersistentPolicy>,
        loc: SourceLocation,
    ) {
        *this = Self::new(loc);
        Self::op_assign_DerivedGCed_8809(this, other);
    }

    #[inline]
    pub unsafe fn ctor_GCed_4221(
        this: *mut Self,
        other: *const BasicCrossThreadPersistent<GCed, WeakCrossThreadPersistentPolicy>,
        loc: SourceLocation,
    ) {
        *this = Self::new(loc);
        Self::op_assign_GCed_1ca2(this, other);
    }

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

    #[inline]
    pub unsafe fn internal_op_assign_BasicCrossThreadPersistent_GCed_69a7_ref_863ee(
        this: *mut Self,
        other: *const Self,
    ) -> *mut Self {
        rt::local!(guard, PersistentRegionLock);
        PersistentRegionLock::ctor(guard);
        let _guard = rt::guard(guard);
        Self::internal_AssignSafe_PersistentRegionLock_ref_GCed_ptr_1e29c(
            this,
            guard,
            Self::internal_Get_const_0c7f7(other),
        );
        this
    }

    #[inline]
    pub unsafe fn op_assign_DerivedGCed_8809(
        this: *mut Self,
        other: *const BasicCrossThreadPersistent<DerivedGCed, StrongCrossThreadPersistentPolicy>,
    ) -> *mut Self {
        rt::local!(guard, PersistentRegionLock);
        PersistentRegionLock::ctor(guard);
        let _guard = rt::guard(guard);
        Self::internal_AssignSafe_PersistentRegionLock_ref_GCed_ptr_1e29c(
            this,
            guard,
            BasicCrossThreadPersistent::<DerivedGCed, StrongCrossThreadPersistentPolicy>::internal_Get_const_0c7f7(
                other,
            ) as *mut GCed,
        );
        this
    }

    #[inline]
    pub unsafe fn op_assign_GCed_1ca2(
        this: *mut Self,
        other: *const BasicCrossThreadPersistent<GCed, WeakCrossThreadPersistentPolicy>,
    ) -> *mut Self {
        rt::local!(guard, PersistentRegionLock);
        PersistentRegionLock::ctor(guard);
        let _guard = rt::guard(guard);
        Self::internal_AssignSafe_PersistentRegionLock_ref_GCed_ptr_1e29c(
            this,
            guard,
            BasicCrossThreadPersistent::<GCed, WeakCrossThreadPersistentPolicy>::internal_Get_const_0c7f7(other),
        );
        this
    }

    #[inline]
    pub unsafe fn internal_op_assign_BasicCrossThreadPersistent_GCed_69a7_ref_59787(
        this: *mut Self,
        other: *mut Self,
    ) -> *mut Self {
        if this == other {
            return this;
        }
        Self::internal_Clear_abf06(this);
        rt::local!(guard, PersistentRegionLock);
        PersistentRegionLock::ctor(guard);
        let _guard = rt::guard(guard);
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

    /// *
    /// Assigns a raw pointer.
    ///
    /// Note: **Not thread-safe.**
    #[inline]
    pub unsafe fn internal_op_assign_GCed_ptr_870b3(this: *mut Self, other: *mut GCed) -> *mut Self {
        Self::internal_AssignUnsafe_GCed_ptr_cb17e(this, other);
        this
    }

    /// *
    /// Assigns a nullptr.
    ///
    /// \returns the handle.
    #[inline]
    pub unsafe fn internal_op_assign_mutrtcvoid_8822a(this: *mut Self, p1: *mut rt::c_void) -> *mut Self {
        Self::internal_Clear_abf06(this);
        this
    }

    /// *
    /// Assigns the sentinel pointer.
    ///
    /// \returns the handle.
    #[inline]
    pub unsafe fn internal_op_assign_SentinelPointer_f8730(this: *mut Self, s: SentinelPointer) -> *mut Self {
        rt::local!(guard, PersistentRegionLock);
        PersistentRegionLock::ctor(guard);
        let _guard = rt::guard(guard);
        Self::internal_AssignSafe_PersistentRegionLock_ref_GCed_ptr_1e29c(
            this,
            guard,
            s.internal_to_GCed_ptr_const_25_c5b67::<GCed>(),
        );
        this
    }

    /// *
    /// Clears the stored object.
    #[inline]
    pub unsafe fn internal_Clear_abf06(this: *mut Self) {
        rt::local!(guard, PersistentRegionLock);
        PersistentRegionLock::ctor(guard);
        let _guard = rt::guard(guard);
        Self::internal_AssignSafe_PersistentRegionLock_ref_GCed_ptr_1e29c(this, guard, std::ptr::null_mut::<GCed>());
    }

    /// *
    /// Returns a pointer to the stored object and releases it.
    ///
    /// Note: **Not thread-safe.**
    ///
    /// \returns a pointer to the stored object.
    #[inline]
    pub unsafe fn internal_Release_f92da(this: *mut Self) -> *mut GCed {
        let result = Self::internal_Get_const_0c7f7(this);
        Self::internal_Clear_abf06(this);
        result
    }

    #[inline]
    pub unsafe fn internal_TraceAsRoot_RootVisitor_ref_void_ptr_fc454(
        root_visitor: *mut RootVisitor,
        ptr: *const rt::c_void,
    ) {
        RootVisitor::Trace_a482(root_visitor, ptr as *const Self);
    }

    #[inline]
    pub unsafe fn internal_TraceAsRoot_RootVisitor_ref_void_ptr_4d60f(
        root_visitor: *mut RootVisitor,
        ptr: *const rt::c_void,
    ) {
        RootVisitor::Trace_8e30(root_visitor, ptr as *const Self);
    }

    #[inline]
    pub unsafe fn internal_AssignUnsafe_GCed_ptr_cb17e(this: *mut Self, ptr: *mut GCed) {
        let mut old_value = PersistentBase::GetValue(&raw const (*this).base_CrossThreadPersistentBase.base);
        if Self::IsValid(old_value) {
            rt::local!(guard, PersistentRegionLock);
            PersistentRegionLock::ctor(guard);
            let _guard = rt::guard(guard);
            old_value = PersistentBase::GetValue(&raw const (*this).base_CrossThreadPersistentBase.base);
            // The fast path check (IsValid()) does not acquire the lock. Reload
            // the value to ensure the reference has not been cleared.
            if Self::IsValid(old_value) {
                let region = StrongCrossThreadPersistentPolicy::GetPersistentRegion(old_value);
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
        rt::local!(guard, PersistentRegionLock);
        PersistentRegionLock::ctor(guard);
        let _guard_2 = rt::guard(guard);
        PersistentBase::SetNode(
            &raw mut (*this).base_CrossThreadPersistentBase.base,
            CrossThreadPersistentRegion::AllocateNode(
                StrongCrossThreadPersistentPolicy::GetPersistentRegion(ptr as *const rt::c_void),
                this as *mut rt::c_void,
                Some(Self::internal_TraceAsRoot_RootVisitor_ref_void_ptr_4d60f),
            ),
        );
    }

    #[inline]
    pub unsafe fn internal_AssignSafe_PersistentRegionLock_ref_GCed_ptr_1e29c(
        this: *mut Self,
        p1: *mut PersistentRegionLock,
        ptr: *mut GCed,
    ) {
        PersistentRegionLock::AssertLocked();
        let old_value = PersistentBase::GetValue(&raw const (*this).base_CrossThreadPersistentBase.base);
        if Self::IsValid(old_value) {
            let region = StrongCrossThreadPersistentPolicy::GetPersistentRegion(old_value);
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
                Some(Self::internal_TraceAsRoot_RootVisitor_ref_void_ptr_4d60f),
            ),
        );
    }
}

impl BasicCrossThreadPersistent<GCed, WeakCrossThreadPersistentPolicy> {
    #[inline]
    pub unsafe fn internal_ctor_GCed_ptr_SourceLocation_81e38(this: *mut Self, raw: *const GCed, loc: SourceLocation) {
        *(this as *mut CrossThreadPersistentBase) = CrossThreadPersistentBase::new_void_ptr(raw as *const rt::c_void);
        (*this).base_KeepLocationPolicy = KeepLocationPolicy::new_SourceLocation(loc);
        if !Self::IsValid(raw as *const rt::c_void) {
            return;
        }
        rt::local!(guard, PersistentRegionLock);
        PersistentRegionLock::ctor(guard);
        let _guard = rt::guard(guard);
        let region = WeakCrossThreadPersistentPolicy::GetPersistentRegion(raw as *const rt::c_void);
        PersistentBase::SetNode(
            &raw mut (*this).base_CrossThreadPersistentBase.base,
            CrossThreadPersistentRegion::AllocateNode(
                region,
                this as *mut rt::c_void,
                Some(Self::internal_TraceAsRoot_RootVisitor_ref_void_ptr_5ca96),
            ),
        );
    }

    #[inline]
    pub unsafe fn internal_ctor_GCed_ptr_SourceLocation_690d0(this: *mut Self, raw: *mut GCed, loc: SourceLocation) {
        *(this as *mut CrossThreadPersistentBase) = CrossThreadPersistentBase::new_void_ptr(raw as *const rt::c_void);
        (*this).base_KeepLocationPolicy = KeepLocationPolicy::new_SourceLocation(loc);
        if !Self::IsValid(raw as *const rt::c_void) {
            return;
        }
        rt::local!(guard, PersistentRegionLock);
        PersistentRegionLock::ctor(guard);
        let _guard = rt::guard(guard);
        let region = WeakCrossThreadPersistentPolicy::GetPersistentRegion(raw as *const rt::c_void);
        PersistentBase::SetNode(
            &raw mut (*this).base_CrossThreadPersistentBase.base,
            CrossThreadPersistentRegion::AllocateNode(
                region,
                this as *mut rt::c_void,
                Some(Self::internal_TraceAsRoot_RootVisitor_ref_void_ptr_9f747),
            ),
        );
    }

    #[inline]
    pub unsafe fn internal_ctor_GCed_ref_SourceLocation_68a8a(this: *mut Self, raw: *mut GCed, loc: SourceLocation) {
        Self::internal_ctor_GCed_ptr_SourceLocation_690d0(this, raw, loc);
    }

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

    #[inline]
    pub unsafe fn ctor_DerivedGCed_826d(
        this: *mut Self,
        other: *const BasicCrossThreadPersistent<DerivedGCed, WeakCrossThreadPersistentPolicy>,
        loc: SourceLocation,
    ) {
        *this = Self::new(loc);
        Self::op_assign_DerivedGCed_fed4(this, other);
    }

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

    #[inline]
    pub unsafe fn internal_op_assign_BasicCrossThreadPersistent_GCed_e4e9_ref_2aac9(
        this: *mut Self,
        other: *const Self,
    ) -> *mut Self {
        rt::local!(guard, PersistentRegionLock);
        PersistentRegionLock::ctor(guard);
        let _guard = rt::guard(guard);
        Self::internal_AssignSafe_PersistentRegionLock_ref_GCed_ptr_45a51(
            this,
            guard,
            Self::internal_Get_const_0c7f7(other),
        );
        this
    }

    #[inline]
    pub unsafe fn op_assign_DerivedGCed_fed4(
        this: *mut Self,
        other: *const BasicCrossThreadPersistent<DerivedGCed, WeakCrossThreadPersistentPolicy>,
    ) -> *mut Self {
        rt::local!(guard, PersistentRegionLock);
        PersistentRegionLock::ctor(guard);
        let _guard = rt::guard(guard);
        Self::internal_AssignSafe_PersistentRegionLock_ref_GCed_ptr_45a51(
            this,
            guard,
            BasicCrossThreadPersistent::<DerivedGCed, WeakCrossThreadPersistentPolicy>::internal_Get_const_0c7f7(other)
                as *mut GCed,
        );
        this
    }

    #[inline]
    pub unsafe fn op_assign_GCed_57cb(
        this: *mut Self,
        other: *const BasicCrossThreadPersistent<GCed, StrongCrossThreadPersistentPolicy>,
    ) -> *mut Self {
        rt::local!(guard, PersistentRegionLock);
        PersistentRegionLock::ctor(guard);
        let _guard = rt::guard(guard);
        Self::internal_AssignSafe_PersistentRegionLock_ref_GCed_ptr_45a51(
            this,
            guard,
            BasicCrossThreadPersistent::<GCed, StrongCrossThreadPersistentPolicy>::internal_Get_const_0c7f7(other),
        );
        this
    }

    #[inline]
    pub unsafe fn internal_op_assign_BasicCrossThreadPersistent_GCed_e4e9_ref_38d1d(
        this: *mut Self,
        other: *mut Self,
    ) -> *mut Self {
        if this == other {
            return this;
        }
        Self::internal_Clear_8e78e(this);
        rt::local!(guard, PersistentRegionLock);
        PersistentRegionLock::ctor(guard);
        let _guard = rt::guard(guard);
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

    #[inline]
    pub unsafe fn internal_op_assign_GCed_ptr_b89f4(this: *mut Self, other: *mut GCed) -> *mut Self {
        Self::internal_AssignUnsafe_GCed_ptr_62c3d(this, other);
        this
    }

    #[inline]
    pub unsafe fn internal_op_assign_mutrtcvoid_55672(this: *mut Self, p1: *mut rt::c_void) -> *mut Self {
        Self::internal_Clear_8e78e(this);
        this
    }

    #[inline]
    pub unsafe fn internal_op_assign_SentinelPointer_95e50(this: *mut Self, s: SentinelPointer) -> *mut Self {
        rt::local!(guard, PersistentRegionLock);
        PersistentRegionLock::ctor(guard);
        let _guard = rt::guard(guard);
        Self::internal_AssignSafe_PersistentRegionLock_ref_GCed_ptr_45a51(
            this,
            guard,
            s.internal_to_GCed_ptr_const_25_c5b67::<GCed>(),
        );
        this
    }

    #[inline]
    pub unsafe fn internal_Clear_8e78e(this: *mut Self) {
        rt::local!(guard, PersistentRegionLock);
        PersistentRegionLock::ctor(guard);
        let _guard = rt::guard(guard);
        Self::internal_AssignSafe_PersistentRegionLock_ref_GCed_ptr_45a51(this, guard, std::ptr::null_mut::<GCed>());
    }

    #[inline]
    pub unsafe fn internal_Release_37d03(this: *mut Self) -> *mut GCed {
        let result = Self::internal_Get_const_0c7f7(this);
        Self::internal_Clear_8e78e(this);
        result
    }

    #[inline]
    pub unsafe fn Lock_GCed_void(
        ret: *mut BasicCrossThreadPersistent<GCed, StrongCrossThreadPersistentPolicy>,
        this: *const Self,
    ) {
        BasicCrossThreadPersistent::<GCed, StrongCrossThreadPersistentPolicy>::ctor_GCed_4221(
            ret,
            this,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_342a6.p() }),
        );
    }

    #[inline]
    pub unsafe fn internal_TraceAsRoot_RootVisitor_ref_void_ptr_5ca96(
        root_visitor: *mut RootVisitor,
        ptr: *const rt::c_void,
    ) {
        RootVisitor::Trace_1cd1(root_visitor, ptr as *const Self);
    }

    #[inline]
    pub unsafe fn internal_TraceAsRoot_RootVisitor_ref_void_ptr_9f747(
        root_visitor: *mut RootVisitor,
        ptr: *const rt::c_void,
    ) {
        RootVisitor::Trace_0ad9(root_visitor, ptr as *const Self);
    }

    #[inline]
    pub unsafe fn internal_AssignUnsafe_GCed_ptr_62c3d(this: *mut Self, ptr: *mut GCed) {
        let mut old_value = PersistentBase::GetValue(&raw const (*this).base_CrossThreadPersistentBase.base);
        if Self::IsValid(old_value) {
            rt::local!(guard, PersistentRegionLock);
            PersistentRegionLock::ctor(guard);
            let _guard = rt::guard(guard);
            old_value = PersistentBase::GetValue(&raw const (*this).base_CrossThreadPersistentBase.base);
            // The fast path check (IsValid()) does not acquire the lock. Reload
            // the value to ensure the reference has not been cleared.
            if Self::IsValid(old_value) {
                let region = WeakCrossThreadPersistentPolicy::GetPersistentRegion(old_value);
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
        rt::local!(guard, PersistentRegionLock);
        PersistentRegionLock::ctor(guard);
        let _guard_2 = rt::guard(guard);
        PersistentBase::SetNode(
            &raw mut (*this).base_CrossThreadPersistentBase.base,
            CrossThreadPersistentRegion::AllocateNode(
                WeakCrossThreadPersistentPolicy::GetPersistentRegion(ptr as *const rt::c_void),
                this as *mut rt::c_void,
                Some(Self::internal_TraceAsRoot_RootVisitor_ref_void_ptr_9f747),
            ),
        );
    }

    #[inline]
    pub unsafe fn internal_AssignSafe_PersistentRegionLock_ref_GCed_ptr_45a51(
        this: *mut Self,
        p1: *mut PersistentRegionLock,
        ptr: *mut GCed,
    ) {
        PersistentRegionLock::AssertLocked();
        let old_value = PersistentBase::GetValue(&raw const (*this).base_CrossThreadPersistentBase.base);
        if Self::IsValid(old_value) {
            let region = WeakCrossThreadPersistentPolicy::GetPersistentRegion(old_value);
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
                Some(Self::internal_TraceAsRoot_RootVisitor_ref_void_ptr_9f747),
            ),
        );
    }
}

impl BasicCrossThreadPersistent<DerivedGCed, StrongCrossThreadPersistentPolicy> {
    #[inline]
    pub unsafe fn internal_ctor_DerivedGCed_ptr_SourceLocation_0c20d(
        this: *mut Self,
        raw: *mut DerivedGCed,
        loc: SourceLocation,
    ) {
        *(this as *mut CrossThreadPersistentBase) = CrossThreadPersistentBase::new_void_ptr(raw as *const rt::c_void);
        (*this).base_KeepLocationPolicy = KeepLocationPolicy::new_SourceLocation(loc);
        if !Self::IsValid(raw as *const rt::c_void) {
            return;
        }
        rt::local!(guard, PersistentRegionLock);
        PersistentRegionLock::ctor(guard);
        let _guard = rt::guard(guard);
        let region = StrongCrossThreadPersistentPolicy::GetPersistentRegion(raw as *const rt::c_void);
        PersistentBase::SetNode(
            &raw mut (*this).base_CrossThreadPersistentBase.base,
            CrossThreadPersistentRegion::AllocateNode(
                region,
                this as *mut rt::c_void,
                Some(Self::internal_TraceAsRoot_RootVisitor_ref_void_ptr_be686),
            ),
        );
    }

    #[inline]
    pub unsafe fn internal_TraceAsRoot_RootVisitor_ref_void_ptr_be686(
        root_visitor: *mut RootVisitor,
        ptr: *const rt::c_void,
    ) {
        RootVisitor::Trace_c955(root_visitor, ptr as *const Self);
    }
}

impl BasicCrossThreadPersistent<DerivedGCed, WeakCrossThreadPersistentPolicy> {
    #[inline]
    pub unsafe fn internal_ctor_DerivedGCed_ptr_SourceLocation_e2c5d(
        this: *mut Self,
        raw: *mut DerivedGCed,
        loc: SourceLocation,
    ) {
        *(this as *mut CrossThreadPersistentBase) = CrossThreadPersistentBase::new_void_ptr(raw as *const rt::c_void);
        (*this).base_KeepLocationPolicy = KeepLocationPolicy::new_SourceLocation(loc);
        if !Self::IsValid(raw as *const rt::c_void) {
            return;
        }
        rt::local!(guard, PersistentRegionLock);
        PersistentRegionLock::ctor(guard);
        let _guard = rt::guard(guard);
        let region = WeakCrossThreadPersistentPolicy::GetPersistentRegion(raw as *const rt::c_void);
        PersistentBase::SetNode(
            &raw mut (*this).base_CrossThreadPersistentBase.base,
            CrossThreadPersistentRegion::AllocateNode(
                region,
                this as *mut rt::c_void,
                Some(Self::internal_TraceAsRoot_RootVisitor_ref_void_ptr_fe9be),
            ),
        );
    }

    #[inline]
    pub unsafe fn internal_TraceAsRoot_RootVisitor_ref_void_ptr_fe9be(
        root_visitor: *mut RootVisitor,
        ptr: *const rt::c_void,
    ) {
        RootVisitor::Trace_6d0f(root_visitor, ptr as *const Self);
    }
}

impl
    BasicCrossThreadPersistent<
        crate::test_::unittests::heap::cppgc::cross_thread_persistent_unittest::GCed,
        StrongCrossThreadPersistentPolicy,
    >
{
    #[inline]
    pub unsafe fn internal_ctor_GCed_ptr_SourceLocation_1f276(
        this: *mut Self,
        raw: *mut crate::test_::unittests::heap::cppgc::cross_thread_persistent_unittest::GCed,
        loc: SourceLocation,
    ) {
        *(this as *mut CrossThreadPersistentBase) = CrossThreadPersistentBase::new_void_ptr(raw as *const rt::c_void);
        (*this).base_KeepLocationPolicy = KeepLocationPolicy::new_SourceLocation(loc);
        if !Self::IsValid(raw as *const rt::c_void) {
            return;
        }
        rt::local!(guard, PersistentRegionLock);
        PersistentRegionLock::ctor(guard);
        let _guard = rt::guard(guard);
        let region = StrongCrossThreadPersistentPolicy::GetPersistentRegion(raw as *const rt::c_void);
        PersistentBase::SetNode(
            &raw mut (*this).base_CrossThreadPersistentBase.base,
            CrossThreadPersistentRegion::AllocateNode(
                region,
                this as *mut rt::c_void,
                Some(Self::internal_TraceAsRoot_RootVisitor_ref_void_ptr_d1fa7),
            ),
        );
    }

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

    #[inline]
    pub unsafe fn internal_op_assign_BasicCrossThreadPersistent_GCed_9b4e_ref_894f2(
        this: *mut Self,
        other: *const Self,
    ) -> *mut Self {
        rt::local!(guard, PersistentRegionLock);
        PersistentRegionLock::ctor(guard);
        let _guard = rt::guard(guard);
        Self::internal_AssignSafe_PersistentRegionLock_ref_GCed_ptr_af6ba(
            this,
            guard,
            Self::internal_Get_const_0c7f7(other),
        );
        this
    }

    #[inline]
    pub unsafe fn internal_op_assign_BasicCrossThreadPersistent_GCed_9b4e_ref_2a58f(
        this: *mut Self,
        other: *mut Self,
    ) -> *mut Self {
        if this == other {
            return this;
        }
        Self::internal_Clear_7b81d(this);
        rt::local!(guard, PersistentRegionLock);
        PersistentRegionLock::ctor(guard);
        let _guard = rt::guard(guard);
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

    #[inline]
    pub unsafe fn internal_Clear_7b81d(this: *mut Self) {
        rt::local!(guard, PersistentRegionLock);
        PersistentRegionLock::ctor(guard);
        let _guard = rt::guard(guard);
        Self::internal_AssignSafe_PersistentRegionLock_ref_GCed_ptr_af6ba(
            this,
            guard,
            std::ptr::null_mut::<crate::test_::unittests::heap::cppgc::cross_thread_persistent_unittest::GCed>(),
        );
    }

    #[inline]
    pub unsafe fn internal_TraceAsRoot_RootVisitor_ref_void_ptr_d1fa7(
        root_visitor: *mut RootVisitor,
        ptr: *const rt::c_void,
    ) {
        RootVisitor::Trace_2a6b(root_visitor, ptr as *const Self);
    }

    #[inline]
    pub unsafe fn internal_AssignSafe_PersistentRegionLock_ref_GCed_ptr_af6ba(
        this: *mut Self,
        p1: *mut PersistentRegionLock,
        ptr: *mut crate::test_::unittests::heap::cppgc::cross_thread_persistent_unittest::GCed,
    ) {
        PersistentRegionLock::AssertLocked();
        let old_value = PersistentBase::GetValue(&raw const (*this).base_CrossThreadPersistentBase.base);
        if Self::IsValid(old_value) {
            let region = StrongCrossThreadPersistentPolicy::GetPersistentRegion(old_value);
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
                Some(Self::internal_TraceAsRoot_RootVisitor_ref_void_ptr_d1fa7),
            ),
        );
    }
}

impl
    BasicCrossThreadPersistent<
        crate::test_::unittests::heap::cppgc::cross_thread_persistent_unittest::GCed,
        WeakCrossThreadPersistentPolicy,
    >
{
    #[inline]
    pub unsafe fn internal_ctor_GCed_ptr_SourceLocation_ef699(
        this: *mut Self,
        raw: *mut crate::test_::unittests::heap::cppgc::cross_thread_persistent_unittest::GCed,
        loc: SourceLocation,
    ) {
        *(this as *mut CrossThreadPersistentBase) = CrossThreadPersistentBase::new_void_ptr(raw as *const rt::c_void);
        (*this).base_KeepLocationPolicy = KeepLocationPolicy::new_SourceLocation(loc);
        if !Self::IsValid(raw as *const rt::c_void) {
            return;
        }
        rt::local!(guard, PersistentRegionLock);
        PersistentRegionLock::ctor(guard);
        let _guard = rt::guard(guard);
        let region = WeakCrossThreadPersistentPolicy::GetPersistentRegion(raw as *const rt::c_void);
        PersistentBase::SetNode(
            &raw mut (*this).base_CrossThreadPersistentBase.base,
            CrossThreadPersistentRegion::AllocateNode(
                region,
                this as *mut rt::c_void,
                Some(Self::internal_TraceAsRoot_RootVisitor_ref_void_ptr_d308b),
            ),
        );
    }

    #[inline]
    pub unsafe fn internal_ctor_GCed_ref_SourceLocation_416cb(
        this: *mut Self,
        raw: *mut crate::test_::unittests::heap::cppgc::cross_thread_persistent_unittest::GCed,
        loc: SourceLocation,
    ) {
        Self::internal_ctor_GCed_ptr_SourceLocation_ef699(this, raw, loc);
    }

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

    #[inline]
    pub unsafe fn internal_op_assign_BasicCrossThreadPersistent_GCed_7daa_ref_a1e3e(
        this: *mut Self,
        other: *const Self,
    ) -> *mut Self {
        rt::local!(guard, PersistentRegionLock);
        PersistentRegionLock::ctor(guard);
        let _guard = rt::guard(guard);
        Self::internal_AssignSafe_PersistentRegionLock_ref_GCed_ptr_c649d(
            this,
            guard,
            Self::internal_Get_const_0c7f7(other),
        );
        this
    }

    #[inline]
    pub unsafe fn internal_op_assign_BasicCrossThreadPersistent_GCed_7daa_ref_b918d(
        this: *mut Self,
        other: *mut Self,
    ) -> *mut Self {
        if this == other {
            return this;
        }
        Self::internal_Clear_cfd29(this);
        rt::local!(guard, PersistentRegionLock);
        PersistentRegionLock::ctor(guard);
        let _guard = rt::guard(guard);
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

    #[inline]
    pub unsafe fn internal_Clear_cfd29(this: *mut Self) {
        rt::local!(guard, PersistentRegionLock);
        PersistentRegionLock::ctor(guard);
        let _guard = rt::guard(guard);
        Self::internal_AssignSafe_PersistentRegionLock_ref_GCed_ptr_c649d(
            this,
            guard,
            std::ptr::null_mut::<crate::test_::unittests::heap::cppgc::cross_thread_persistent_unittest::GCed>(),
        );
    }

    #[inline]
    pub unsafe fn op_deref(
        this: *const Self,
    ) -> *mut crate::test_::unittests::heap::cppgc::cross_thread_persistent_unittest::GCed {
        Self::internal_Get_const_0c7f7(this)
    }

    #[inline]
    pub unsafe fn internal_TraceAsRoot_RootVisitor_ref_void_ptr_d308b(
        root_visitor: *mut RootVisitor,
        ptr: *const rt::c_void,
    ) {
        RootVisitor::Trace_69cb(root_visitor, ptr as *const Self);
    }

    #[inline]
    pub unsafe fn internal_AssignSafe_PersistentRegionLock_ref_GCed_ptr_c649d(
        this: *mut Self,
        p1: *mut PersistentRegionLock,
        ptr: *mut crate::test_::unittests::heap::cppgc::cross_thread_persistent_unittest::GCed,
    ) {
        PersistentRegionLock::AssertLocked();
        let old_value = PersistentBase::GetValue(&raw const (*this).base_CrossThreadPersistentBase.base);
        if Self::IsValid(old_value) {
            let region = WeakCrossThreadPersistentPolicy::GetPersistentRegion(old_value);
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
                Some(Self::internal_TraceAsRoot_RootVisitor_ref_void_ptr_d308b),
            ),
        );
    }
}

impl BasicCrossThreadPersistent<Parent, StrongCrossThreadPersistentPolicy> {
    #[inline]
    pub unsafe fn internal_ctor_Parent_ptr_SourceLocation_cc160(
        this: *mut Self,
        raw: *mut Parent,
        loc: SourceLocation,
    ) {
        *(this as *mut CrossThreadPersistentBase) = CrossThreadPersistentBase::new_void_ptr(raw as *const rt::c_void);
        (*this).base_KeepLocationPolicy = KeepLocationPolicy::new_SourceLocation(loc);
        if !Self::IsValid(raw as *const rt::c_void) {
            return;
        }
        rt::local!(guard, PersistentRegionLock);
        PersistentRegionLock::ctor(guard);
        let _guard = rt::guard(guard);
        let region = StrongCrossThreadPersistentPolicy::GetPersistentRegion(raw as *const rt::c_void);
        PersistentBase::SetNode(
            &raw mut (*this).base_CrossThreadPersistentBase.base,
            CrossThreadPersistentRegion::AllocateNode(
                region,
                this as *mut rt::c_void,
                Some(Self::internal_TraceAsRoot_RootVisitor_ref_void_ptr_a93ad),
            ),
        );
    }

    #[inline]
    pub unsafe fn ctor_Child_022c(
        this: *mut Self,
        other: *const BasicCrossThreadPersistent<Child, StrongCrossThreadPersistentPolicy>,
        loc: SourceLocation,
    ) {
        *this = Self::new(loc);
        Self::op_assign_Child_1504(this, other);
    }

    #[inline]
    pub unsafe fn op_assign_Child_1504(
        this: *mut Self,
        other: *const BasicCrossThreadPersistent<Child, StrongCrossThreadPersistentPolicy>,
    ) -> *mut Self {
        rt::local!(guard, PersistentRegionLock);
        PersistentRegionLock::ctor(guard);
        let _guard = rt::guard(guard);
        Self::internal_AssignSafe_PersistentRegionLock_ref_Parent_ptr_66594(
            this,
            guard,
            BasicCrossThreadPersistent::<Child, StrongCrossThreadPersistentPolicy>::internal_Get_const_0c7f7(other)
                as *mut Parent,
        );
        this
    }

    #[inline]
    pub unsafe fn To_Child_fadc(
        ret: *mut BasicCrossThreadPersistent<Child, StrongCrossThreadPersistentPolicy>,
        this: *const Self,
    ) {
        rt::local!(guard, PersistentRegionLock);
        PersistentRegionLock::ctor(guard);
        let _guard = rt::guard(guard);
        BasicCrossThreadPersistent::<Child, StrongCrossThreadPersistentPolicy>::internal_ctor_UnsafeCtorTag_Child_ptr_SourceLocation_2ba0e(ret, rt::zeroed!(BasicCrossThreadPersistent_UnsafeCtorTag<StrongCrossThreadPersistentPolicy>), Self::internal_Get_const_0c7f7(this) as *mut Child, SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_f0b83.p() }));
    }

    #[inline]
    pub unsafe fn internal_TraceAsRoot_RootVisitor_ref_void_ptr_a93ad(
        root_visitor: *mut RootVisitor,
        ptr: *const rt::c_void,
    ) {
        RootVisitor::Trace_1fa7(root_visitor, ptr as *const Self);
    }

    #[inline]
    pub unsafe fn internal_AssignSafe_PersistentRegionLock_ref_Parent_ptr_66594(
        this: *mut Self,
        p1: *mut PersistentRegionLock,
        ptr: *mut Parent,
    ) {
        PersistentRegionLock::AssertLocked();
        let old_value = PersistentBase::GetValue(&raw const (*this).base_CrossThreadPersistentBase.base);
        if Self::IsValid(old_value) {
            let region = StrongCrossThreadPersistentPolicy::GetPersistentRegion(old_value);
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
                Some(Self::internal_TraceAsRoot_RootVisitor_ref_void_ptr_a93ad),
            ),
        );
    }
}

impl BasicCrossThreadPersistent<Parent, WeakCrossThreadPersistentPolicy> {
    #[inline]
    pub unsafe fn internal_ctor_Parent_ptr_SourceLocation_f5a94(
        this: *mut Self,
        raw: *mut Parent,
        loc: SourceLocation,
    ) {
        *(this as *mut CrossThreadPersistentBase) = CrossThreadPersistentBase::new_void_ptr(raw as *const rt::c_void);
        (*this).base_KeepLocationPolicy = KeepLocationPolicy::new_SourceLocation(loc);
        if !Self::IsValid(raw as *const rt::c_void) {
            return;
        }
        rt::local!(guard, PersistentRegionLock);
        PersistentRegionLock::ctor(guard);
        let _guard = rt::guard(guard);
        let region = WeakCrossThreadPersistentPolicy::GetPersistentRegion(raw as *const rt::c_void);
        PersistentBase::SetNode(
            &raw mut (*this).base_CrossThreadPersistentBase.base,
            CrossThreadPersistentRegion::AllocateNode(
                region,
                this as *mut rt::c_void,
                Some(Self::internal_TraceAsRoot_RootVisitor_ref_void_ptr_67020),
            ),
        );
    }

    #[inline]
    pub unsafe fn ctor_Child_be89(
        this: *mut Self,
        other: *const BasicCrossThreadPersistent<Child, WeakCrossThreadPersistentPolicy>,
        loc: SourceLocation,
    ) {
        *this = Self::new(loc);
        Self::op_assign_Child_1eb2(this, other);
    }

    #[inline]
    pub unsafe fn op_assign_Child_1eb2(
        this: *mut Self,
        other: *const BasicCrossThreadPersistent<Child, WeakCrossThreadPersistentPolicy>,
    ) -> *mut Self {
        rt::local!(guard, PersistentRegionLock);
        PersistentRegionLock::ctor(guard);
        let _guard = rt::guard(guard);
        Self::internal_AssignSafe_PersistentRegionLock_ref_Parent_ptr_1cca0(
            this,
            guard,
            BasicCrossThreadPersistent::<Child, WeakCrossThreadPersistentPolicy>::internal_Get_const_0c7f7(other)
                as *mut Parent,
        );
        this
    }

    #[inline]
    pub unsafe fn To_Child_b82d(
        ret: *mut BasicCrossThreadPersistent<Child, WeakCrossThreadPersistentPolicy>,
        this: *const Self,
    ) {
        rt::local!(guard, PersistentRegionLock);
        PersistentRegionLock::ctor(guard);
        let _guard = rt::guard(guard);
        BasicCrossThreadPersistent::<Child, WeakCrossThreadPersistentPolicy>::internal_ctor_UnsafeCtorTag_Child_ptr_SourceLocation_76047(ret, rt::zeroed!(BasicCrossThreadPersistent_UnsafeCtorTag<WeakCrossThreadPersistentPolicy>), Self::internal_Get_const_0c7f7(this) as *mut Child, SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_7cff5.p() }));
    }

    #[inline]
    pub unsafe fn internal_TraceAsRoot_RootVisitor_ref_void_ptr_67020(
        root_visitor: *mut RootVisitor,
        ptr: *const rt::c_void,
    ) {
        RootVisitor::Trace_bab6(root_visitor, ptr as *const Self);
    }

    #[inline]
    pub unsafe fn internal_AssignSafe_PersistentRegionLock_ref_Parent_ptr_1cca0(
        this: *mut Self,
        p1: *mut PersistentRegionLock,
        ptr: *mut Parent,
    ) {
        PersistentRegionLock::AssertLocked();
        let old_value = PersistentBase::GetValue(&raw const (*this).base_CrossThreadPersistentBase.base);
        if Self::IsValid(old_value) {
            let region = WeakCrossThreadPersistentPolicy::GetPersistentRegion(old_value);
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
                Some(Self::internal_TraceAsRoot_RootVisitor_ref_void_ptr_67020),
            ),
        );
    }
}

impl
    BasicCrossThreadPersistent<
        crate::test_::unittests::heap::cppgc_js::unified_heap_snapshot_unittest::GCed,
        StrongCrossThreadPersistentPolicy,
    >
{
    #[inline]
    pub unsafe fn internal_ctor_GCed_ptr_SourceLocation_fc58c(
        this: *mut Self,
        raw: *mut crate::test_::unittests::heap::cppgc_js::unified_heap_snapshot_unittest::GCed,
        loc: SourceLocation,
    ) {
        *(this as *mut CrossThreadPersistentBase) = CrossThreadPersistentBase::new_void_ptr(raw as *const rt::c_void);
        (*this).base_KeepLocationPolicy = KeepLocationPolicy::new_SourceLocation(loc);
        if !Self::IsValid(raw as *const rt::c_void) {
            return;
        }
        rt::local!(guard, PersistentRegionLock);
        PersistentRegionLock::ctor(guard);
        let _guard = rt::guard(guard);
        let region = StrongCrossThreadPersistentPolicy::GetPersistentRegion(raw as *const rt::c_void);
        PersistentBase::SetNode(
            &raw mut (*this).base_CrossThreadPersistentBase.base,
            CrossThreadPersistentRegion::AllocateNode(
                region,
                this as *mut rt::c_void,
                Some(Self::internal_TraceAsRoot_RootVisitor_ref_void_ptr_9fbd5),
            ),
        );
    }

    #[inline]
    pub unsafe fn internal_TraceAsRoot_RootVisitor_ref_void_ptr_9fbd5(
        root_visitor: *mut RootVisitor,
        ptr: *const rt::c_void,
    ) {
        RootVisitor::Trace_87cd(root_visitor, ptr as *const Self);
    }
}

impl BasicCrossThreadPersistent<Child, StrongCrossThreadPersistentPolicy> {
    #[inline]
    pub unsafe fn internal_ctor_UnsafeCtorTag_Child_ptr_SourceLocation_2ba0e(
        this: *mut Self,
        p1: BasicCrossThreadPersistent_UnsafeCtorTag<StrongCrossThreadPersistentPolicy>,
        raw: *mut Child,
        loc: SourceLocation,
    ) {
        *(this as *mut CrossThreadPersistentBase) = CrossThreadPersistentBase::new_void_ptr(raw as *const rt::c_void);
        (*this).base_KeepLocationPolicy = KeepLocationPolicy::new_SourceLocation(loc);
        if !Self::IsValid(raw as *const rt::c_void) {
            return;
        }
        let region = StrongCrossThreadPersistentPolicy::GetPersistentRegion(raw as *const rt::c_void);
        PersistentBase::SetNode(
            &raw mut (*this).base_CrossThreadPersistentBase.base,
            CrossThreadPersistentRegion::AllocateNode(
                region,
                this as *mut rt::c_void,
                Some(Self::internal_TraceAsRoot_RootVisitor_ref_void_ptr_9f47c),
            ),
        );
    }

    #[inline]
    pub unsafe fn internal_TraceAsRoot_RootVisitor_ref_void_ptr_9f47c(
        root_visitor: *mut RootVisitor,
        ptr: *const rt::c_void,
    ) {
        RootVisitor::Trace_a42c(root_visitor, ptr as *const Self);
    }
}

impl BasicCrossThreadPersistent<Child, WeakCrossThreadPersistentPolicy> {
    #[inline]
    pub unsafe fn internal_ctor_UnsafeCtorTag_Child_ptr_SourceLocation_76047(
        this: *mut Self,
        p1: BasicCrossThreadPersistent_UnsafeCtorTag<WeakCrossThreadPersistentPolicy>,
        raw: *mut Child,
        loc: SourceLocation,
    ) {
        *(this as *mut CrossThreadPersistentBase) = CrossThreadPersistentBase::new_void_ptr(raw as *const rt::c_void);
        (*this).base_KeepLocationPolicy = KeepLocationPolicy::new_SourceLocation(loc);
        if !Self::IsValid(raw as *const rt::c_void) {
            return;
        }
        let region = WeakCrossThreadPersistentPolicy::GetPersistentRegion(raw as *const rt::c_void);
        PersistentBase::SetNode(
            &raw mut (*this).base_CrossThreadPersistentBase.base,
            CrossThreadPersistentRegion::AllocateNode(
                region,
                this as *mut rt::c_void,
                Some(Self::internal_TraceAsRoot_RootVisitor_ref_void_ptr_50641),
            ),
        );
    }

    #[inline]
    pub unsafe fn internal_TraceAsRoot_RootVisitor_ref_void_ptr_50641(
        root_visitor: *mut RootVisitor,
        ptr: *const rt::c_void,
    ) {
        RootVisitor::Trace_6e8b(root_visitor, ptr as *const Self);
    }
}

impl BasicCrossThreadPersistent<Cloner, StrongCrossThreadPersistentPolicy> {
    #[inline]
    pub unsafe fn op_assign_Cloner_CrossThreadPersistent_ptr(this: *mut Self, other: *mut Cloner) -> *mut Self {
        Self::AssignUnsafe_Cloner_CrossThreadPersistent_ptr(this, other);
        this
    }

    #[inline]
    pub unsafe fn internal_TraceAsRoot_RootVisitor_ref_void_ptr_9e8cf(
        root_visitor: *mut RootVisitor,
        ptr: *const rt::c_void,
    ) {
        RootVisitor::Trace_26a1(root_visitor, ptr as *const Self);
    }

    #[inline]
    pub unsafe fn AssignUnsafe_Cloner_CrossThreadPersistent_ptr(this: *mut Self, ptr: *mut Cloner) {
        let mut old_value = PersistentBase::GetValue(&raw const (*this).base_CrossThreadPersistentBase.base);
        if Self::IsValid(old_value) {
            rt::local!(guard, PersistentRegionLock);
            PersistentRegionLock::ctor(guard);
            let _guard = rt::guard(guard);
            old_value = PersistentBase::GetValue(&raw const (*this).base_CrossThreadPersistentBase.base);
            // The fast path check (IsValid()) does not acquire the lock. Reload
            // the value to ensure the reference has not been cleared.
            if Self::IsValid(old_value) {
                let region = StrongCrossThreadPersistentPolicy::GetPersistentRegion(old_value);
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
        rt::local!(guard, PersistentRegionLock);
        PersistentRegionLock::ctor(guard);
        let _guard_2 = rt::guard(guard);
        PersistentBase::SetNode(
            &raw mut (*this).base_CrossThreadPersistentBase.base,
            CrossThreadPersistentRegion::AllocateNode(
                StrongCrossThreadPersistentPolicy::GetPersistentRegion(ptr as *const rt::c_void),
                this as *mut rt::c_void,
                Some(Self::internal_TraceAsRoot_RootVisitor_ref_void_ptr_9e8cf),
            ),
        );
    }
}

impl BasicCrossThreadPersistent<Cloner, WeakCrossThreadPersistentPolicy> {
    #[inline]
    pub unsafe fn op_assign_Cloner_WeakCrossThreadPersistent_ptr(this: *mut Self, other: *mut Cloner) -> *mut Self {
        Self::AssignUnsafe_Cloner_WeakCrossThreadPersistent_ptr(this, other);
        this
    }

    #[inline]
    pub unsafe fn internal_TraceAsRoot_RootVisitor_ref_void_ptr_7289d(
        root_visitor: *mut RootVisitor,
        ptr: *const rt::c_void,
    ) {
        RootVisitor::Trace_7ed1(root_visitor, ptr as *const Self);
    }

    #[inline]
    pub unsafe fn AssignUnsafe_Cloner_WeakCrossThreadPersistent_ptr(this: *mut Self, ptr: *mut Cloner) {
        let mut old_value = PersistentBase::GetValue(&raw const (*this).base_CrossThreadPersistentBase.base);
        if Self::IsValid(old_value) {
            rt::local!(guard, PersistentRegionLock);
            PersistentRegionLock::ctor(guard);
            let _guard = rt::guard(guard);
            old_value = PersistentBase::GetValue(&raw const (*this).base_CrossThreadPersistentBase.base);
            // The fast path check (IsValid()) does not acquire the lock. Reload
            // the value to ensure the reference has not been cleared.
            if Self::IsValid(old_value) {
                let region = WeakCrossThreadPersistentPolicy::GetPersistentRegion(old_value);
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
        rt::local!(guard, PersistentRegionLock);
        PersistentRegionLock::ctor(guard);
        let _guard_2 = rt::guard(guard);
        PersistentBase::SetNode(
            &raw mut (*this).base_CrossThreadPersistentBase.base,
            CrossThreadPersistentRegion::AllocateNode(
                WeakCrossThreadPersistentPolicy::GetPersistentRegion(ptr as *const rt::c_void),
                this as *mut rt::c_void,
                Some(Self::internal_TraceAsRoot_RootVisitor_ref_void_ptr_7289d),
            ),
        );
    }
}

impl BasicCrossThreadPersistent_GCed_1_85ff {
    #[inline]
    pub unsafe fn internal_op_assign_GCed_1_ptr_68500(
        this: *mut Self,
        other: *mut crate::test_::unittests::heap::cppgc::sweeper_unittest::GCed<1>,
    ) -> *mut Self {
        Self::internal_AssignUnsafe_GCed_1_ptr_a1dbb(this, other);
        this
    }

    #[inline]
    pub unsafe fn internal_TraceAsRoot_RootVisitor_ref_void_ptr_e0a79(
        root_visitor: *mut RootVisitor,
        ptr: *const rt::c_void,
    ) {
        RootVisitor::Trace_a4e4(root_visitor, ptr as *const Self);
    }

    #[inline]
    pub unsafe fn internal_AssignUnsafe_GCed_1_ptr_a1dbb(
        this: *mut Self,
        ptr: *mut crate::test_::unittests::heap::cppgc::sweeper_unittest::GCed<1>,
    ) {
        let mut old_value = PersistentBase::GetValue(&raw const (*this).base_CrossThreadPersistentBase.base);
        if Self::IsValid(old_value) {
            rt::local!(guard, PersistentRegionLock);
            PersistentRegionLock::ctor(guard);
            let _guard = rt::guard(guard);
            old_value = PersistentBase::GetValue(&raw const (*this).base_CrossThreadPersistentBase.base);
            // The fast path check (IsValid()) does not acquire the lock. Reload
            // the value to ensure the reference has not been cleared.
            if Self::IsValid(old_value) {
                let region = StrongCrossThreadPersistentPolicy::GetPersistentRegion(old_value);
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
        rt::local!(guard, PersistentRegionLock);
        PersistentRegionLock::ctor(guard);
        let _guard_2 = rt::guard(guard);
        PersistentBase::SetNode(
            &raw mut (*this).base_CrossThreadPersistentBase.base,
            CrossThreadPersistentRegion::AllocateNode(
                StrongCrossThreadPersistentPolicy::GetPersistentRegion(ptr as *const rt::c_void),
                this as *mut rt::c_void,
                Some(Self::internal_TraceAsRoot_RootVisitor_ref_void_ptr_e0a79),
            ),
        );
    }
}

impl BasicCrossThreadPersistent_GCed_1_1c30 {
    #[inline]
    pub unsafe fn internal_op_assign_GCed_1_ptr_1e19f(
        this: *mut Self,
        other: *mut crate::test_::unittests::heap::cppgc::sweeper_unittest::GCed<1>,
    ) -> *mut Self {
        Self::internal_AssignUnsafe_GCed_1_ptr_997e6(this, other);
        this
    }

    #[inline]
    pub unsafe fn internal_TraceAsRoot_RootVisitor_ref_void_ptr_cbafc(
        root_visitor: *mut RootVisitor,
        ptr: *const rt::c_void,
    ) {
        RootVisitor::Trace_1595(root_visitor, ptr as *const Self);
    }

    #[inline]
    pub unsafe fn internal_AssignUnsafe_GCed_1_ptr_997e6(
        this: *mut Self,
        ptr: *mut crate::test_::unittests::heap::cppgc::sweeper_unittest::GCed<1>,
    ) {
        let mut old_value = PersistentBase::GetValue(&raw const (*this).base_CrossThreadPersistentBase.base);
        if Self::IsValid(old_value) {
            rt::local!(guard, PersistentRegionLock);
            PersistentRegionLock::ctor(guard);
            let _guard = rt::guard(guard);
            old_value = PersistentBase::GetValue(&raw const (*this).base_CrossThreadPersistentBase.base);
            // The fast path check (IsValid()) does not acquire the lock. Reload
            // the value to ensure the reference has not been cleared.
            if Self::IsValid(old_value) {
                let region = WeakCrossThreadPersistentPolicy::GetPersistentRegion(old_value);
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
        rt::local!(guard, PersistentRegionLock);
        PersistentRegionLock::ctor(guard);
        let _guard_2 = rt::guard(guard);
        PersistentBase::SetNode(
            &raw mut (*this).base_CrossThreadPersistentBase.base,
            CrossThreadPersistentRegion::AllocateNode(
                WeakCrossThreadPersistentPolicy::GetPersistentRegion(ptr as *const rt::c_void),
                this as *mut rt::c_void,
                Some(Self::internal_TraceAsRoot_RootVisitor_ref_void_ptr_cbafc),
            ),
        );
    }
}
