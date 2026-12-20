// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From include/cppgc/visitor.h

use crate::include::cppgc::internal::pointer_policies::StrongPersistentPolicy;
use crate::include::cppgc::persistent::BasicPersistent;
use crate::include::cppgc::trace_trait::TraceTraitBase;
use crate::include::cppgc::visitor::{RootVisitor, RootVisitor_vtable};
use crate::test_::inspector::devtools_session::DevToolsSession;

impl RootVisitor {
    #[inline]
    pub unsafe fn Trace_49fa(this: *mut Self, p: *const BasicPersistent<DevToolsSession, StrongPersistentPolicy>) {
        let object = Self::internal_Extract_T_515_30285::<DevToolsSession, StrongPersistentPolicy>(p);
        if object.is_null() {
            return;
        }
        ((**(this as *const *const RootVisitor_vtable)).VisitRoot)(
            this,
            object,
            TraceTraitBase::<DevToolsSession>::internal_GetTraceDescriptor_void_ptr_2cba9(object),
            rt::same_bytes(Self::ExtractLocation::<DevToolsSession, StrongPersistentPolicy>(p)),
        );
    }
}
