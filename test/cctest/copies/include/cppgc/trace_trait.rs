// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From include/cppgc/trace-trait.h

use crate::include::cppgc::trace_trait::{TraceDescriptor, TraceTraitBase, TraceTraitImpl};
use crate::include::cppgc::visitor::Visitor;
use crate::test_::cctest::test_api::{GCedWithCppHeapExternalJSRef, TestGarbagedCollectedData};
use crate::test_::cctest::test_api_array_buffer::TestArrayBufferDetachCallbackWrappedWrapper;
use rt::{Place as _, Ptr, Text as _};

impl TraceTraitBase<GCedWithCppHeapExternalJSRef> {
    /// Function invoking the tracing for an object of type T.
    ///
    /// \param visitor The visitor to dispatch to.
    /// \param self The object to invoke tracing on.
    #[inline]
    pub unsafe fn trace_g_ced_with_cpp_heap_external_js_ref(visitor: Ptr<Visitor>, self_: Ptr<rt::c_void>) {
        self_.cast::<GCedWithCppHeapExternalJSRef>().trace(visitor);
    }

    pub unsafe fn trace_plain_g_ced_with_cpp_heap_external_js_ref(p0: *mut Visitor, p1: *const rt::c_void) {
        Self::trace_g_ced_with_cpp_heap_external_js_ref(Ptr::new(p0), Ptr::new(p1))
    }
}

impl TraceTraitBase<TestGarbagedCollectedData> {
    pub unsafe fn trace_plain_test_garbaged_collected_data(p0: *mut Visitor, p1: *const rt::c_void) {
        Self::trace(Ptr::new(p0), Ptr::new(p1))
    }
}

impl TraceTraitBase<TestArrayBufferDetachCallbackWrappedWrapper> {
    pub unsafe fn trace_plain_test_array_buffer_detach_callback_wrapped_wrapper(
        p0: *mut Visitor,
        p1: *const rt::c_void,
    ) {
        Self::trace_visitor::<TestArrayBufferDetachCallbackWrappedWrapper>(Ptr::new(p0), Ptr::new(p1))
    }
}

impl TraceTraitImpl<GCedWithCppHeapExternalJSRef> {
    #[inline]
    pub unsafe fn get_trace_descriptor_g_ced_with_cpp_heap_external_js_ref(self_: Ptr<rt::c_void>) -> TraceDescriptor {
        TraceDescriptor {
            base_object_payload: self_,
            callback: Some(
                TraceTraitBase::<GCedWithCppHeapExternalJSRef>::trace_plain_g_ced_with_cpp_heap_external_js_ref,
            ),
        }
    }
}

impl TraceTraitImpl<TestGarbagedCollectedData> {
    #[inline]
    pub unsafe fn get_trace_descriptor_test_garbaged_collected_data(self_: Ptr<rt::c_void>) -> TraceDescriptor {
        TraceDescriptor {
            base_object_payload: self_,
            callback: Some(TraceTraitBase::<TestGarbagedCollectedData>::trace_plain_test_garbaged_collected_data),
        }
    }
}
