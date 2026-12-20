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
    pub unsafe fn internal_Trace_Visitor_ptr_void_ptr_05fd7(visitor: *mut Visitor, self_: *const rt::c_void) {
        ManagedWrappableBase::Trace(self_ as *const ManagedWrappableBase, visitor);
    }
}

impl TraceTraitBase<ManagedWrappableValue> {
    #[inline]
    pub unsafe fn internal_Trace_Visitor_ptr_void_ptr_823db(visitor: *mut Visitor, self_: *const rt::c_void) {
        ManagedWrappableBase::Trace(self_ as *const ManagedWrappableBase, visitor);
    }
}
