// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From include/cppgc/trace-trait.h

use crate::include::cppgc::trace_trait::TraceTraitBase;
use crate::include::cppgc::visitor::Visitor;
use crate::test_::benchmarks::cpp::bindings::{ManagedGlobalWrappable, ManagedWrappableBase, ManagedWrappableValue};
use rt::{Place as _, Ptr, Text as _};

impl TraceTraitBase<ManagedGlobalWrappable> {
    pub unsafe fn trace_plain_managed_global_wrappable(p0: *mut Visitor, p1: *const rt::c_void) {
        Self::trace_visitor::<ManagedWrappableBase>(Ptr::new(p0), Ptr::new(p1))
    }
}

impl TraceTraitBase<ManagedWrappableValue> {
    pub unsafe fn trace_plain_managed_wrappable_value(p0: *mut Visitor, p1: *const rt::c_void) {
        Self::trace_visitor::<ManagedWrappableBase>(Ptr::new(p0), Ptr::new(p1))
    }
}
