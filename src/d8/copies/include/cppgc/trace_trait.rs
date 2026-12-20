// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From include/cppgc/trace-trait.h

use crate::include::cppgc::trace_trait::{TraceDescriptor, TraceTraitBase, TraceTraitImpl};
use crate::include::cppgc::visitor::Visitor;
use crate::src::d8::d8_console::D8Console;

impl TraceTraitBase<D8Console> {
    /// *
    /// Function invoking the tracing for an object of type T.
    ///
    /// \param visitor The visitor to dispatch to.
    /// \param self The object to invoke tracing on.
    #[inline]
    pub unsafe fn trace_d8_console(visitor: *mut Visitor, self_: *const rt::c_void) {
        D8Console::trace(self_ as *const D8Console, visitor);
    }
}

impl TraceTraitImpl<D8Console> {
    #[inline]
    pub unsafe fn get_trace_descriptor_d8_console(self_: *const rt::c_void) -> TraceDescriptor {
        TraceDescriptor { base_object_payload: self_, callback: Some(TraceTraitBase::<D8Console>::trace_d8_console) }
    }
}
