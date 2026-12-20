// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From include/cppgc/persistent.h

use crate::include::cppgc::internal::persistent_node::PersistentRegion;
use crate::include::cppgc::internal::pointer_policies::{KeepLocationPolicy, StrongPersistentPolicy, WeakPersistentPolicy};
use crate::include::cppgc::persistent::{BasicPersistent, PersistentBase};
use crate::include::cppgc::visitor::RootVisitor;
use crate::include::v8_source_location::SourceLocation;
use crate::test_::cctest::test_api::{GCedWithCppHeapExternalJSRef, TestGarbagedCollectedData};

/// The basic class from which all Persistent classes are generated.
impl rt::Destroy for BasicPersistent<GCedWithCppHeapExternalJSRef, StrongPersistentPolicy> {
    #[inline(always)]
    unsafe fn destroy(this: *mut BasicPersistent<GCedWithCppHeapExternalJSRef, StrongPersistentPolicy>) {
        BasicPersistent::<GCedWithCppHeapExternalJSRef, StrongPersistentPolicy>::internal_dtor_5e6fd(this)
    }
}

impl rt::Destroy for BasicPersistent<TestGarbagedCollectedData, StrongPersistentPolicy> {
    #[inline(always)]
    unsafe fn destroy(this: *mut BasicPersistent<TestGarbagedCollectedData, StrongPersistentPolicy>) {
        BasicPersistent::<TestGarbagedCollectedData, StrongPersistentPolicy>::internal_dtor_5e6fd(this)
    }
}

impl rt::Destroy for BasicPersistent<TestGarbagedCollectedData, WeakPersistentPolicy> {
    #[inline(always)]
    unsafe fn destroy(this: *mut BasicPersistent<TestGarbagedCollectedData, WeakPersistentPolicy>) {
        BasicPersistent::<TestGarbagedCollectedData, WeakPersistentPolicy>::internal_dtor_04591(this)
    }
}

impl BasicPersistent<GCedWithCppHeapExternalJSRef, StrongPersistentPolicy> {
    /// Raw value constructors.
    #[inline]
    pub unsafe fn internal_ctor_GCedWithCppHeapExternalJSRef_ptr_SourceLocation_9848e(
        this: *mut Self,
        raw: *mut GCedWithCppHeapExternalJSRef,
        loc: SourceLocation,
    ) {
        *(this as *mut PersistentBase) = PersistentBase::new_void_ptr(raw as *const rt::c_void);
        (*this).base_KeepLocationPolicy = KeepLocationPolicy::new_SourceLocation(loc);
        if !Self::IsValid(this) {
            return;
        }
        PersistentBase::SetNode(
            this as *mut PersistentBase,
            PersistentRegion::AllocateNode(
                StrongPersistentPolicy::GetPersistentRegion(PersistentBase::GetValue(this as *const PersistentBase)),
                this as *mut rt::c_void,
                Some(Self::internal_TraceAsRoot_RootVisitor_ref_void_ptr_08ee9),
            ),
        );
    }

    #[inline]
    pub unsafe fn internal_TraceAsRoot_RootVisitor_ref_void_ptr_08ee9(
        root_visitor: *mut RootVisitor,
        ptr: *const rt::c_void,
    ) {
        RootVisitor::Trace_a112(root_visitor, ptr as *const Self);
    }
}

impl BasicPersistent<TestGarbagedCollectedData, StrongPersistentPolicy> {
    #[inline]
    pub unsafe fn internal_ctor_TestGarbagedCollectedData_ptr_SourceLocation_2cf96(
        this: *mut Self,
        raw: *mut TestGarbagedCollectedData,
        loc: SourceLocation,
    ) {
        *(this as *mut PersistentBase) = PersistentBase::new_void_ptr(raw as *const rt::c_void);
        (*this).base_KeepLocationPolicy = KeepLocationPolicy::new_SourceLocation(loc);
        if !Self::IsValid(this) {
            return;
        }
        PersistentBase::SetNode(
            this as *mut PersistentBase,
            PersistentRegion::AllocateNode(
                StrongPersistentPolicy::GetPersistentRegion(PersistentBase::GetValue(this as *const PersistentBase)),
                this as *mut rt::c_void,
                Some(Self::internal_TraceAsRoot_RootVisitor_ref_void_ptr_25824),
            ),
        );
    }

    #[inline]
    pub unsafe fn internal_TraceAsRoot_RootVisitor_ref_void_ptr_25824(
        root_visitor: *mut RootVisitor,
        ptr: *const rt::c_void,
    ) {
        RootVisitor::Trace_f20e(root_visitor, ptr as *const Self);
    }
}

impl BasicPersistent<TestGarbagedCollectedData, WeakPersistentPolicy> {
    #[inline]
    pub unsafe fn internal_ctor_TestGarbagedCollectedData_ptr_SourceLocation_bb615(
        this: *mut Self,
        raw: *mut TestGarbagedCollectedData,
        loc: SourceLocation,
    ) {
        *(this as *mut PersistentBase) = PersistentBase::new_void_ptr(raw as *const rt::c_void);
        (*this).base_KeepLocationPolicy = KeepLocationPolicy::new_SourceLocation(loc);
        if !Self::IsValid(this) {
            return;
        }
        PersistentBase::SetNode(
            this as *mut PersistentBase,
            PersistentRegion::AllocateNode(
                WeakPersistentPolicy::GetPersistentRegion(PersistentBase::GetValue(this as *const PersistentBase)),
                this as *mut rt::c_void,
                Some(Self::internal_TraceAsRoot_RootVisitor_ref_void_ptr_6c1b7),
            ),
        );
    }

    #[inline]
    pub unsafe fn internal_TraceAsRoot_RootVisitor_ref_void_ptr_6c1b7(
        root_visitor: *mut RootVisitor,
        ptr: *const rt::c_void,
    ) {
        RootVisitor::Trace_ea60(root_visitor, ptr as *const Self);
    }
}
