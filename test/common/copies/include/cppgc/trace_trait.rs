// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From include/cppgc/trace-trait.h

use crate::include::cppgc::trace_trait::{TraceDescriptor, TraceTraitBase, internal_TraceTraitImpl_14d4b};
use crate::include::cppgc::visitor::Visitor;
use crate::test_::inspector::devtools_session::DevToolsSession;

impl TraceTraitBase<DevToolsSession> {
    /// *
    /// Accessor for retrieving a TraceDescriptor to process an object of type T.
    ///
    /// \param self The object to be processed.
    /// \returns a TraceDescriptor to process the object.
    #[inline]
    pub unsafe fn internal_GetTraceDescriptor_void_ptr_2cba9(self_: *const rt::c_void) -> TraceDescriptor {
        internal_TraceTraitImpl_14d4b::<DevToolsSession>::internal_GetTraceDescriptor_void_ptr_8f4ae(self_)
    }

    /// *
    /// Function invoking the tracing for an object of type T.
    ///
    /// \param visitor The visitor to dispatch to.
    /// \param self The object to invoke tracing on.
    #[inline]
    pub unsafe fn internal_Trace_Visitor_ptr_void_ptr_a65ec(visitor: *mut Visitor, self_: *const rt::c_void) {
        DevToolsSession::Trace(self_ as *const DevToolsSession, visitor);
    }
}

impl internal_TraceTraitImpl_14d4b<DevToolsSession> {
    #[inline]
    pub unsafe fn internal_GetTraceDescriptor_void_ptr_8f4ae(self_: *const rt::c_void) -> TraceDescriptor {
        TraceDescriptor {
            base_object_payload: self_,
            callback: Some(TraceTraitBase::<DevToolsSession>::internal_Trace_Visitor_ptr_void_ptr_a65ec),
        }
    }
}
