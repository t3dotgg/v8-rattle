// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From include/cppgc/trace-trait.h

use crate::include::cppgc::trace_trait::{TraceDescriptor, TraceTraitBase, internal_TraceTraitImpl_14d4b};
use crate::include::cppgc::visitor::Visitor;
use crate::test_::cctest::test_api::{GCedWithCppHeapExternalJSRef, TestGarbagedCollectedData};
use crate::test_::cctest::test_api_array_buffer::TestArrayBuffer_DetachCallback_Wrapped_Wrapper;

impl TraceTraitBase<GCedWithCppHeapExternalJSRef> {
    /// *
    /// Accessor for retrieving a TraceDescriptor to process an object of type T.
    ///
    /// \param self The object to be processed.
    /// \returns a TraceDescriptor to process the object.
    #[inline]
    pub unsafe fn internal_GetTraceDescriptor_void_ptr_de0a4(self_: *const rt::c_void) -> TraceDescriptor {
        internal_TraceTraitImpl_14d4b::<GCedWithCppHeapExternalJSRef>::internal_GetTraceDescriptor_void_ptr_82e62(self_)
    }

    /// *
    /// Function invoking the tracing for an object of type T.
    ///
    /// \param visitor The visitor to dispatch to.
    /// \param self The object to invoke tracing on.
    #[inline]
    pub unsafe fn internal_Trace_Visitor_ptr_void_ptr_94ba4(visitor: *mut Visitor, self_: *const rt::c_void) {
        GCedWithCppHeapExternalJSRef::Trace(self_ as *const GCedWithCppHeapExternalJSRef, visitor);
    }
}

impl TraceTraitBase<TestGarbagedCollectedData> {
    #[inline]
    pub unsafe fn internal_GetTraceDescriptor_void_ptr_60dcc(self_: *const rt::c_void) -> TraceDescriptor {
        internal_TraceTraitImpl_14d4b::<TestGarbagedCollectedData>::internal_GetTraceDescriptor_void_ptr_16f5c(self_)
    }

    #[inline]
    pub unsafe fn internal_Trace_Visitor_ptr_void_ptr_eb04e(visitor: *mut Visitor, self_: *const rt::c_void) {}
}

impl TraceTraitBase<TestArrayBuffer_DetachCallback_Wrapped_Wrapper> {
    #[inline]
    pub unsafe fn internal_Trace_Visitor_ptr_void_ptr_88d93(visitor: *mut Visitor, self_: *const rt::c_void) {
        TestArrayBuffer_DetachCallback_Wrapped_Wrapper::Trace(
            self_ as *const TestArrayBuffer_DetachCallback_Wrapped_Wrapper,
            visitor,
        );
    }
}

impl internal_TraceTraitImpl_14d4b<GCedWithCppHeapExternalJSRef> {
    #[inline]
    pub unsafe fn internal_GetTraceDescriptor_void_ptr_82e62(self_: *const rt::c_void) -> TraceDescriptor {
        TraceDescriptor {
            base_object_payload: self_,
            callback: Some(TraceTraitBase::<GCedWithCppHeapExternalJSRef>::internal_Trace_Visitor_ptr_void_ptr_94ba4),
        }
    }
}

impl internal_TraceTraitImpl_14d4b<TestGarbagedCollectedData> {
    #[inline]
    pub unsafe fn internal_GetTraceDescriptor_void_ptr_16f5c(self_: *const rt::c_void) -> TraceDescriptor {
        TraceDescriptor {
            base_object_payload: self_,
            callback: Some(TraceTraitBase::<TestGarbagedCollectedData>::internal_Trace_Visitor_ptr_void_ptr_eb04e),
        }
    }
}
