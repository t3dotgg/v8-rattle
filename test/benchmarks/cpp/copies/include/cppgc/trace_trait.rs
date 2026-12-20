// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From include/cppgc/trace-trait.h

use crate::include::cppgc::visitor::Visitor;
use crate::test_::benchmarks::cpp::bindings::ManagedWrappableBase;

// *
// Trait specifying how the garbage collector processes an object of type T.
//
// Advanced users may override handling by creating a specialization for their
// type.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct TraceTraitBase_ManagedGlobalWrappable {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TraceTraitBase_ManagedWrappableValue {
    pub _empty: u8,
}

impl TraceTraitBase_ManagedGlobalWrappable {
    // *
    // Function invoking the tracing for an object of type T.
    //
    // \param visitor The visitor to dispatch to.
    // \param self The object to invoke tracing on.
    #[inline]
    pub unsafe fn Trace(visitor: *mut Visitor, self_: *const rt::c_void) {
        ManagedWrappableBase::Trace(self_ as *const ManagedWrappableBase, visitor);
    }
}

impl TraceTraitBase_ManagedWrappableValue {
    #[inline]
    pub unsafe fn Trace(visitor: *mut Visitor, self_: *const rt::c_void) {
        ManagedWrappableBase::Trace(self_ as *const ManagedWrappableBase, visitor);
    }
}
