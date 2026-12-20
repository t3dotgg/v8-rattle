// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From include/cppgc/persistent.h

use crate::include::cppgc::internal::persistent_node::PersistentRegion;
use crate::include::cppgc::internal::pointer_policies::{KeepLocationPolicy, StrongPersistentPolicy};
use crate::include::cppgc::persistent::{BasicPersistent, PersistentBase};
use crate::include::cppgc::visitor::RootVisitor;
use crate::include::v8_source_location::SourceLocation;
use crate::test_::inspector::devtools_session::DevToolsSession;

/// The basic class from which all Persistent classes are generated.
impl rt::Destroy for BasicPersistent<DevToolsSession, StrongPersistentPolicy> {
    #[inline(always)]
    unsafe fn destroy(this: *mut BasicPersistent<DevToolsSession, StrongPersistentPolicy>) {
        BasicPersistent::<DevToolsSession, StrongPersistentPolicy>::internal_dtor_5e6fd(this)
    }
}

impl BasicPersistent<DevToolsSession, StrongPersistentPolicy> {
    /// Raw value constructors.
    #[inline]
    pub unsafe fn ctor_DevToolsSession_ptr(this: *mut Self, raw: *mut DevToolsSession, loc: SourceLocation) {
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
                Some(Self::internal_TraceAsRoot_RootVisitor_ref_void_ptr_f6808),
            ),
        );
    }

    #[inline]
    pub unsafe fn internal_TraceAsRoot_RootVisitor_ref_void_ptr_f6808(
        root_visitor: *mut RootVisitor,
        ptr: *const rt::c_void,
    ) {
        RootVisitor::Trace_49fa(root_visitor, ptr as *const Self);
    }
}
