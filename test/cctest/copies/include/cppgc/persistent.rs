// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From include/cppgc/persistent.h

use crate::include::cppgc::internal::persistent_node::{PersistentNode, PersistentRegion};
use crate::include::cppgc::internal::pointer_policies::{KeepLocationPolicy, StrongPersistentPolicy, WeakPersistentPolicy};
use crate::include::cppgc::persistent::PersistentBase;
use crate::include::cppgc::sentinel_pointer::kSentinelPointer;
use crate::include::cppgc::visitor::RootVisitor;
use crate::include::v8_source_location::SourceLocation;
use crate::test_::cctest::test_api::{GCedWithCppHeapExternalJSRef, TestGarbagedCollectedData};

// The basic class from which all Persistent classes are generated.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct BasicPersistent_b722 {
    pub base_PersistentBase: PersistentBase,
    pub base_KeepLocationPolicy: KeepLocationPolicy,
}

impl rt::Destroy for BasicPersistent_b722 {
    #[inline(always)]
    unsafe fn destroy(this: *mut BasicPersistent_b722) { BasicPersistent_b722::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BasicPersistent_d2e5 {
    pub base_PersistentBase: PersistentBase,
    pub base_KeepLocationPolicy: KeepLocationPolicy,
}

impl rt::Destroy for BasicPersistent_d2e5 {
    #[inline(always)]
    unsafe fn destroy(this: *mut BasicPersistent_d2e5) { BasicPersistent_d2e5::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BasicPersistent_06c3 {
    pub base_PersistentBase: PersistentBase,
    pub base_KeepLocationPolicy: KeepLocationPolicy,
}

impl rt::Destroy for BasicPersistent_06c3 {
    #[inline(always)]
    unsafe fn destroy(this: *mut BasicPersistent_06c3) { BasicPersistent_06c3::dtor(this) }
}

impl BasicPersistent_b722 {
    // Raw value constructors.
    #[inline]
    pub unsafe fn ctor(this: *mut Self, raw: *mut GCedWithCppHeapExternalJSRef, loc: SourceLocation) {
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
                Some(Self::TraceAsRoot),
            ),
        );
    }
}

impl BasicPersistent_d2e5 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, raw: *mut TestGarbagedCollectedData, loc: SourceLocation) {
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
                Some(Self::TraceAsRoot),
            ),
        );
    }
}

impl BasicPersistent_06c3 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, raw: *mut TestGarbagedCollectedData, loc: SourceLocation) {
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
                Some(Self::TraceAsRoot),
            ),
        );
    }
}

impl BasicPersistent_b722 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::Clear(this); }
}

impl BasicPersistent_d2e5 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::Clear(this); }
}

impl BasicPersistent_06c3 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::Clear(this); }
}

impl BasicPersistent_b722 {
    #[inline]
    pub unsafe fn op_arrow(this: *const Self) -> *mut GCedWithCppHeapExternalJSRef { Self::Get(this) }
}

impl BasicPersistent_06c3 {
    #[inline]
    pub unsafe fn op_arrow(this: *const Self) -> *mut TestGarbagedCollectedData { Self::Get(this) }
}

impl BasicPersistent_b722 {
    #[inline]
    pub unsafe fn Get(this: *const Self) -> *mut GCedWithCppHeapExternalJSRef {
        // The const_cast below removes the constness from PersistentBase storage.
        // The following static_cast re-adds any constness if specified through the
        // user-visible template parameter T.
        PersistentBase::GetValue(this as *const PersistentBase) as *mut GCedWithCppHeapExternalJSRef
    }
}

impl BasicPersistent_d2e5 {
    #[inline]
    pub unsafe fn Get(this: *const Self) -> *mut TestGarbagedCollectedData {
        // The const_cast below removes the constness from PersistentBase storage.
        // The following static_cast re-adds any constness if specified through the
        // user-visible template parameter T.
        PersistentBase::GetValue(this as *const PersistentBase) as *mut TestGarbagedCollectedData
    }
}

impl BasicPersistent_06c3 {
    #[inline]
    pub unsafe fn Get(this: *const Self) -> *mut TestGarbagedCollectedData {
        // The const_cast below removes the constness from PersistentBase storage.
        // The following static_cast re-adds any constness if specified through the
        // user-visible template parameter T.
        PersistentBase::GetValue(this as *const PersistentBase) as *mut TestGarbagedCollectedData
    }
}

impl BasicPersistent_b722 {
    #[inline]
    pub unsafe fn Clear(this: *mut Self) {
        // Simplified version of `Assign()` to allow calling without a complete type
        // `T`.
        if Self::IsValid(this) {
            PersistentRegion::FreeNode(
                StrongPersistentPolicy::GetPersistentRegion(PersistentBase::GetValue(this as *const PersistentBase)),
                PersistentBase::GetNode(this as *const PersistentBase),
            );
            PersistentBase::SetNode(this as *mut PersistentBase, std::ptr::null_mut::<PersistentNode>());
        }
        PersistentBase::SetValue(this as *mut PersistentBase, std::ptr::null::<rt::c_void>());
    }
}

impl BasicPersistent_d2e5 {
    #[inline]
    pub unsafe fn Clear(this: *mut Self) {
        // Simplified version of `Assign()` to allow calling without a complete type
        // `T`.
        if Self::IsValid(this) {
            PersistentRegion::FreeNode(
                StrongPersistentPolicy::GetPersistentRegion(PersistentBase::GetValue(this as *const PersistentBase)),
                PersistentBase::GetNode(this as *const PersistentBase),
            );
            PersistentBase::SetNode(this as *mut PersistentBase, std::ptr::null_mut::<PersistentNode>());
        }
        PersistentBase::SetValue(this as *mut PersistentBase, std::ptr::null::<rt::c_void>());
    }
}

impl BasicPersistent_06c3 {
    #[inline]
    pub unsafe fn Clear(this: *mut Self) {
        // Simplified version of `Assign()` to allow calling without a complete type
        // `T`.
        if Self::IsValid(this) {
            PersistentRegion::FreeNode(
                WeakPersistentPolicy::GetPersistentRegion(PersistentBase::GetValue(this as *const PersistentBase)),
                PersistentBase::GetNode(this as *const PersistentBase),
            );
            PersistentBase::SetNode(this as *mut PersistentBase, std::ptr::null_mut::<PersistentNode>());
        }
        PersistentBase::SetValue(this as *mut PersistentBase, std::ptr::null::<rt::c_void>());
    }
}

impl BasicPersistent_b722 {
    #[inline]
    pub unsafe fn TraceAsRoot(root_visitor: *mut RootVisitor, ptr: *const rt::c_void) {
        RootVisitor::Trace_a112(root_visitor, ptr as *const Self);
    }
}

impl BasicPersistent_d2e5 {
    #[inline]
    pub unsafe fn TraceAsRoot(root_visitor: *mut RootVisitor, ptr: *const rt::c_void) {
        RootVisitor::Trace_f20e(root_visitor, ptr as *const Self);
    }
}

impl BasicPersistent_06c3 {
    #[inline]
    pub unsafe fn TraceAsRoot(root_visitor: *mut RootVisitor, ptr: *const rt::c_void) {
        RootVisitor::Trace_ea60(root_visitor, ptr as *const Self);
    }
}

impl BasicPersistent_b722 {
    #[inline]
    pub unsafe fn IsValid(this: *const Self) -> bool {
        // Ideally, handling kSentinelPointer would be done by the embedder. On the
        // other hand, having Persistent aware of it is beneficial since no node
        // gets wasted.
        !PersistentBase::GetValue(this as *const PersistentBase).is_null()
            && PersistentBase::GetValue(this as *const PersistentBase) != kSentinelPointer.to_void_ptr_const_void()
    }
}

impl BasicPersistent_d2e5 {
    #[inline]
    pub unsafe fn IsValid(this: *const Self) -> bool {
        // Ideally, handling kSentinelPointer would be done by the embedder. On the
        // other hand, having Persistent aware of it is beneficial since no node
        // gets wasted.
        !PersistentBase::GetValue(this as *const PersistentBase).is_null()
            && PersistentBase::GetValue(this as *const PersistentBase) != kSentinelPointer.to_void_ptr_const_void()
    }
}

impl BasicPersistent_06c3 {
    #[inline]
    pub unsafe fn IsValid(this: *const Self) -> bool {
        // Ideally, handling kSentinelPointer would be done by the embedder. On the
        // other hand, having Persistent aware of it is beneficial since no node
        // gets wasted.
        !PersistentBase::GetValue(this as *const PersistentBase).is_null()
            && PersistentBase::GetValue(this as *const PersistentBase) != kSentinelPointer.to_void_ptr_const_void()
    }

    #[inline]
    pub unsafe fn ClearFromGC(this: *const Self) {
        if Self::IsValid(this) {
            PersistentRegion::FreeNode(
                WeakPersistentPolicy::GetPersistentRegion(PersistentBase::GetValue(this as *const PersistentBase)),
                PersistentBase::GetNode(this as *const PersistentBase),
            );
            PersistentBase::ClearFromGC(this as *const PersistentBase);
        }
    }
}

impl BasicPersistent_b722 {
    #[inline]
    pub unsafe fn GetFromGC(this: *const Self) -> *mut GCedWithCppHeapExternalJSRef {
        PersistentBase::GetValue(this as *const PersistentBase) as *mut GCedWithCppHeapExternalJSRef
    }
}

impl BasicPersistent_d2e5 {
    #[inline]
    pub unsafe fn GetFromGC(this: *const Self) -> *mut TestGarbagedCollectedData {
        PersistentBase::GetValue(this as *const PersistentBase) as *mut TestGarbagedCollectedData
    }
}

impl BasicPersistent_06c3 {
    #[inline]
    pub unsafe fn GetFromGC(this: *const Self) -> *mut TestGarbagedCollectedData {
        PersistentBase::GetValue(this as *const PersistentBase) as *mut TestGarbagedCollectedData
    }
}
