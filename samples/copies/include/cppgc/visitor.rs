// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From include/cppgc/visitor.h

use crate::include::cppgc::visitor::{Visitor, Visitor_vtable};
use crate::samples::copies::include::cppgc::member::BasicMember_Rope_0d43;
use crate::samples::copies::include::cppgc::trace_trait::TraceTraitBase_Rope;
use crate::samples::cppgc::hello_world::Rope;

impl Visitor {
    // *
    // Trace method for Member.
    //
    // \param member Member reference retaining an object.
    #[inline]
    pub unsafe fn Trace_Rope(this: *mut Self, member: *const BasicMember_Rope_0d43) {
        let value = BasicMember_Rope_0d43::GetAtomic(member);
        Self::TraceImpl_Rope(this, value);
    }

    #[inline]
    pub unsafe fn TraceImpl_Rope(this: *mut Self, t: *const Rope) {
        if t.is_null() {
            return;
        }
        ((**(this as *const *const Visitor_vtable)).Visit)(
            this,
            t as *const rt::c_void,
            TraceTraitBase_Rope::GetTraceDescriptor(t as *const rt::c_void),
        );
    }
}
