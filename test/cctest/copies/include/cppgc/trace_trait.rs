// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From include/cppgc/trace-trait.h

use crate::include::cppgc::trace_trait::{TraceDescriptor, TraceTraitBase, TraceTraitImpl};
use crate::include::cppgc::visitor::Visitor;
use crate::test_::cctest::test_api::{GCedWithCppHeapExternalJSRef, TestGarbagedCollectedData};
use crate::test_::cctest::test_api_array_buffer::TestArrayBufferDetachCallbackWrappedWrapper;

impl TraceTraitBase<GCedWithCppHeapExternalJSRef> {
    /// *
    /// Function invoking the tracing for an object of type T.
    ///
    /// \param visitor The visitor to dispatch to.
    /// \param self The object to invoke tracing on.
    #[inline]
    pub unsafe fn trace_g_ced_with_cpp_heap_external_js_ref(visitor: *mut Visitor, self_: *const rt::c_void) {
        GCedWithCppHeapExternalJSRef::trace(self_ as *const GCedWithCppHeapExternalJSRef, visitor);
    }
}

impl TraceTraitBase<TestGarbagedCollectedData> {
    #[inline]
    pub unsafe fn trace_test_garbaged_collected_data(visitor: *mut Visitor, self_: *const rt::c_void) {}
}

impl TraceTraitBase<TestArrayBufferDetachCallbackWrappedWrapper> {
    #[inline]
    pub unsafe fn trace_test_array_buffer_detach_callback_wrapped_wrapper(
        visitor: *mut Visitor,
        self_: *const rt::c_void,
    ) {
        TestArrayBufferDetachCallbackWrappedWrapper::trace(
            self_ as *const TestArrayBufferDetachCallbackWrappedWrapper,
            visitor,
        );
    }
}

impl TraceTraitImpl<GCedWithCppHeapExternalJSRef> {
    #[inline]
    pub unsafe fn get_trace_descriptor_g_ced_with_cpp_heap_external_js_ref(
        self_: *const rt::c_void,
    ) -> TraceDescriptor {
        TraceDescriptor {
            base_object_payload: self_,
            callback: Some(TraceTraitBase::<GCedWithCppHeapExternalJSRef>::trace_g_ced_with_cpp_heap_external_js_ref),
        }
    }
}

impl TraceTraitImpl<TestGarbagedCollectedData> {
    #[inline]
    pub unsafe fn get_trace_descriptor_test_garbaged_collected_data(self_: *const rt::c_void) -> TraceDescriptor {
        TraceDescriptor {
            base_object_payload: self_,
            callback: Some(TraceTraitBase::<TestGarbagedCollectedData>::trace_test_garbaged_collected_data),
        }
    }
}
