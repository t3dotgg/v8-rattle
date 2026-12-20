// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From include/cppgc/trace-trait.h

use crate::include::cppgc::trace_trait::{TraceDescriptor, TraceTraitBase, internal_TraceTraitImpl_14d4b};
use crate::include::cppgc::visitor::Visitor;
use crate::src::d8::d8_console::D8Console;

impl TraceTraitBase<D8Console> {
    /// *
    /// Accessor for retrieving a TraceDescriptor to process an object of type T.
    ///
    /// \param self The object to be processed.
    /// \returns a TraceDescriptor to process the object.
    #[inline]
    pub unsafe fn internal_GetTraceDescriptor_void_ptr_72c97(self_: *const rt::c_void) -> TraceDescriptor {
        internal_TraceTraitImpl_14d4b::<D8Console>::internal_GetTraceDescriptor_void_ptr_ff062(self_)
    }

    /// *
    /// Function invoking the tracing for an object of type T.
    ///
    /// \param visitor The visitor to dispatch to.
    /// \param self The object to invoke tracing on.
    #[inline]
    pub unsafe fn internal_Trace_Visitor_ptr_void_ptr_61f71(visitor: *mut Visitor, self_: *const rt::c_void) {
        D8Console::Trace(self_ as *const D8Console, visitor);
    }
}

impl internal_TraceTraitImpl_14d4b<D8Console> {
    #[inline]
    pub unsafe fn internal_GetTraceDescriptor_void_ptr_ff062(self_: *const rt::c_void) -> TraceDescriptor {
        TraceDescriptor {
            base_object_payload: self_,
            callback: Some(TraceTraitBase::<D8Console>::internal_Trace_Visitor_ptr_void_ptr_61f71),
        }
    }
}
