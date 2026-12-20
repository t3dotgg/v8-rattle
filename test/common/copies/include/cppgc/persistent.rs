// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From include/cppgc/persistent.h

use crate::include::cppgc::internal::persistent_node::{PersistentNode, PersistentRegion};
use crate::include::cppgc::internal::pointer_policies::{KeepLocationPolicy, StrongPersistentPolicy};
use crate::include::cppgc::persistent::PersistentBase;
use crate::include::cppgc::sentinel_pointer::kSentinelPointer;
use crate::include::cppgc::visitor::RootVisitor;
use crate::include::v8_source_location::SourceLocation;
use crate::test_::inspector::devtools_session::DevToolsSession;

// The basic class from which all Persistent classes are generated.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct BasicPersistent_DevToolsSession_1dd3 {
    pub base_PersistentBase: PersistentBase,
    pub base_KeepLocationPolicy: KeepLocationPolicy,
}

impl rt::Destroy for BasicPersistent_DevToolsSession_1dd3 {
    #[inline(always)]
    unsafe fn destroy(this: *mut BasicPersistent_DevToolsSession_1dd3) {
        BasicPersistent_DevToolsSession_1dd3::dtor(this)
    }
}

impl BasicPersistent_DevToolsSession_1dd3 {
    // Null-state/sentinel constructors.
    #[inline]
    pub unsafe fn new(loc: SourceLocation) -> Self {
        Self {
            base_PersistentBase: PersistentBase::new(),
            base_KeepLocationPolicy: KeepLocationPolicy::new_SourceLocation(loc),
        }
    }

    // Raw value constructors.
    #[inline]
    pub unsafe fn ctor(this: *mut Self, raw: *mut DevToolsSession, loc: SourceLocation) {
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

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::Clear(this); }

    // Move assignment.
    #[inline]
    pub unsafe fn op_assign(this: *mut Self, other: *mut Self) -> *mut Self {
        if this == other {
            return this;
        }
        Self::Clear(this);
        *(this as *mut PersistentBase) = (*other).base_PersistentBase;
        (*this).base_KeepLocationPolicy = (*other).base_KeepLocationPolicy;
        if !Self::IsValid(this) {
            return this;
        }
        PersistentNode::UpdateOwner(PersistentBase::GetNode(this as *const PersistentBase), this as *mut rt::c_void);
        PersistentBase::SetValue(other as *mut PersistentBase, std::ptr::null::<rt::c_void>());
        PersistentBase::SetNode(other as *mut PersistentBase, std::ptr::null_mut::<PersistentNode>());
        this
    }

    #[inline]
    pub unsafe fn op_arrow(this: *const Self) -> *mut DevToolsSession { Self::Get(this) }

    #[inline]
    pub unsafe fn Get(this: *const Self) -> *mut DevToolsSession {
        // The const_cast below removes the constness from PersistentBase storage.
        // The following static_cast re-adds any constness if specified through the
        // user-visible template parameter T.
        PersistentBase::GetValue(this as *const PersistentBase) as *mut DevToolsSession
    }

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

    #[inline]
    pub unsafe fn TraceAsRoot(root_visitor: *mut RootVisitor, ptr: *const rt::c_void) {
        RootVisitor::Trace_49fa(root_visitor, ptr as *const Self);
    }

    #[inline]
    pub unsafe fn IsValid(this: *const Self) -> bool {
        // Ideally, handling kSentinelPointer would be done by the embedder. On the
        // other hand, having Persistent aware of it is beneficial since no node
        // gets wasted.
        !PersistentBase::GetValue(this as *const PersistentBase).is_null()
            && PersistentBase::GetValue(this as *const PersistentBase) != kSentinelPointer.to_void_ptr_const_void()
    }

    #[inline]
    pub unsafe fn GetFromGC(this: *const Self) -> *mut DevToolsSession {
        PersistentBase::GetValue(this as *const PersistentBase) as *mut DevToolsSession
    }
}
