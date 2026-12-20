// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From include/cppgc/trace-trait.h

use crate::include::cppgc::trace_trait::TraceTraitBase;
use crate::include::cppgc::visitor::Visitor;
use crate::test_::benchmarks::cpp::bindings::{ManagedGlobalWrappable, ManagedWrappableBase, ManagedWrappableValue};

impl TraceTraitBase<ManagedGlobalWrappable> {
    /// *
    /// Function invoking the tracing for an object of type T.
    ///
    /// \param visitor The visitor to dispatch to.
    /// \param self The object to invoke tracing on.
    #[inline]
    pub unsafe fn trace_managed_global_wrappable(visitor: *mut Visitor, self_: *const rt::c_void) {
        ManagedWrappableBase::trace(self_ as *const ManagedWrappableBase, visitor);
    }
}

impl TraceTraitBase<ManagedWrappableValue> {
    #[inline]
    pub unsafe fn trace_managed_wrappable_value(visitor: *mut Visitor, self_: *const rt::c_void) {
        ManagedWrappableBase::trace(self_ as *const ManagedWrappableBase, visitor);
    }
}
