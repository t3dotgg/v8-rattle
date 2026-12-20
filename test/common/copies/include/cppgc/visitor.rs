// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From include/cppgc/visitor.h

use crate::include::cppgc::visitor::{RootVisitor, RootVisitor_vtable, Visitor};
use crate::include::v8_source_location::SourceLocation;
use crate::include::v8_traced_handle::TracedReference_Value;
use crate::test_::common::copies::include::cppgc::persistent::BasicPersistent_DevToolsSession_1dd3;
use crate::test_::common::copies::include::cppgc::trace_trait::TraceTraitBase_DevToolsSession;
use crate::test_::common::copies::include::v8_cppgc::TraceTrait_TracedReference_Value;

impl Visitor {
    // *
    // Trace method for inlined objects that are not allocated themselves but
    // otherwise follow managed heap layout and have a Trace() method.
    //
    // \param object reference of the inlined object.
    #[inline]
    pub unsafe fn Trace_TracedReference_Value(this: *mut Self, object: *const TracedReference_Value) {
        TraceTrait_TracedReference_Value::Trace(this, object as *const rt::c_void);
    }
}

impl RootVisitor {
    #[inline]
    pub unsafe fn Trace_49fa(this: *mut Self, p: *const BasicPersistent_DevToolsSession_1dd3) {
        let object = Self::Extract_d217(p);
        if object.is_null() {
            return;
        }
        ((**(this as *const *const RootVisitor_vtable)).VisitRoot)(
            this,
            object,
            TraceTraitBase_DevToolsSession::GetTraceDescriptor(object),
            rt::same_bytes(Self::ExtractLocation_1f6d(p)),
        );
    }

    #[inline]
    pub unsafe fn Extract_d217(p: *const BasicPersistent_DevToolsSession_1dd3) -> *const rt::c_void {
        BasicPersistent_DevToolsSession_1dd3::GetFromGC(p) as *const rt::c_void
    }

    #[inline]
    pub unsafe fn ExtractLocation_1f6d(p: *const BasicPersistent_DevToolsSession_1dd3) -> SourceLocation {
        (*p).base_KeepLocationPolicy.Location()
    }
}
