// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From include/cppgc/trace-trait.h

use crate::include::cppgc::trace_trait::{TraceDescriptor, TraceTraitBase, TraceTraitImpl};
use crate::include::cppgc::visitor::Visitor;
use crate::samples::cppgc::hello_world::Rope;
use rt::{Place as _, Ptr, Text as _};

impl TraceTraitBase<Rope> {
    /// Function invoking the tracing for an object of type T.
    ///
    /// \param visitor The visitor to dispatch to.
    /// \param self The object to invoke tracing on.
    #[inline]
    pub unsafe fn trace_rope(visitor: Ptr<Visitor>, self_: Ptr<rt::c_void>) { self_.cast::<Rope>().trace(visitor); }

    pub unsafe fn trace_plain_rope(p0: *mut Visitor, p1: *const rt::c_void) {
        Self::trace_rope(Ptr::new(p0), Ptr::new(p1))
    }
}

impl TraceTraitImpl<Rope> {
    #[inline]
    pub unsafe fn get_trace_descriptor_rope(self_: Ptr<rt::c_void>) -> TraceDescriptor {
        TraceDescriptor { base_object_payload: self_, callback: Some(TraceTraitBase::<Rope>::trace_plain_rope) }
    }
}
