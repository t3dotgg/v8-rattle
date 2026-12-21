// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From include/cppgc/trace-trait.h

use crate::include::cppgc::trace_trait::{TraceDescriptor, TraceTraitBase, TraceTraitImpl};
use crate::include::cppgc::visitor::Visitor;
use crate::src::d8::d8_console::D8Console;
use rt::{Place as _, Ptr, Text as _};

impl TraceTraitBase<D8Console> {
    pub unsafe fn trace_plain_d8_console(p0: *mut Visitor, p1: *const rt::c_void) {
        Self::trace_visitor::<D8Console>(Ptr::new(p0), Ptr::new(p1))
    }
}

impl TraceTraitImpl<D8Console> {
    #[inline]
    pub unsafe fn get_trace_descriptor_d8_console(self_: Ptr<rt::c_void>) -> TraceDescriptor {
        TraceDescriptor {
            base_object_payload: self_,
            callback: Some(TraceTraitBase::<D8Console>::trace_plain_d8_console),
        }
    }
}
