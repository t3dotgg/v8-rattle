// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From include/cppgc/trace-trait.h

use crate::include::cppgc::trace_trait::TraceDescriptor;
use crate::include::cppgc::visitor::Visitor;
use crate::test_::cctest::test_api::GCedWithCppHeapExternalJSRef;
use crate::test_::cctest::test_api_array_buffer::TestArrayBuffer_DetachCallback_Wrapped_Wrapper;

// *
// Trait specifying how the garbage collector processes an object of type T.
//
// Advanced users may override handling by creating a specialization for their
// type.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct TraceTraitBase_GCedWithCppHeapExternalJSRef {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TraceTraitBase_TestGarbagedCollectedData {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TraceTraitBase_Wrapper {
    pub _empty: u8,
}

impl TraceTraitBase_GCedWithCppHeapExternalJSRef {
    // *
    // Accessor for retrieving a TraceDescriptor to process an object of type T.
    //
    // \param self The object to be processed.
    // \returns a TraceDescriptor to process the object.
    #[inline]
    pub unsafe fn GetTraceDescriptor(self_: *const rt::c_void) -> TraceDescriptor {
        TraceTraitImpl_GCedWithCppHeapExternalJSRef_0::GetTraceDescriptor(self_)
    }
}

impl TraceTraitBase_TestGarbagedCollectedData {
    #[inline]
    pub unsafe fn GetTraceDescriptor(self_: *const rt::c_void) -> TraceDescriptor {
        TraceTraitImpl_TestGarbagedCollectedData_0::GetTraceDescriptor(self_)
    }
}

impl TraceTraitBase_GCedWithCppHeapExternalJSRef {
    // *
    // Function invoking the tracing for an object of type T.
    //
    // \param visitor The visitor to dispatch to.
    // \param self The object to invoke tracing on.
    #[inline]
    pub unsafe fn Trace(visitor: *mut Visitor, self_: *const rt::c_void) {
        GCedWithCppHeapExternalJSRef::Trace(self_ as *const GCedWithCppHeapExternalJSRef, visitor);
    }
}

impl TraceTraitBase_TestGarbagedCollectedData {
    #[inline]
    pub unsafe fn Trace(visitor: *mut Visitor, self_: *const rt::c_void) {}
}

impl TraceTraitBase_Wrapper {
    #[inline]
    pub unsafe fn Trace(visitor: *mut Visitor, self_: *const rt::c_void) {
        TestArrayBuffer_DetachCallback_Wrapped_Wrapper::Trace(
            self_ as *const TestArrayBuffer_DetachCallback_Wrapped_Wrapper,
            visitor,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TraceTraitImpl_GCedWithCppHeapExternalJSRef_0 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TraceTraitImpl_TestGarbagedCollectedData_0 {
    pub _empty: u8,
}

impl TraceTraitImpl_GCedWithCppHeapExternalJSRef_0 {
    #[inline]
    pub unsafe fn GetTraceDescriptor(self_: *const rt::c_void) -> TraceDescriptor {
        TraceDescriptor {
            base_object_payload: self_,
            callback: Some(TraceTraitBase_GCedWithCppHeapExternalJSRef::Trace),
        }
    }
}

impl TraceTraitImpl_TestGarbagedCollectedData_0 {
    #[inline]
    pub unsafe fn GetTraceDescriptor(self_: *const rt::c_void) -> TraceDescriptor {
        TraceDescriptor { base_object_payload: self_, callback: Some(TraceTraitBase_TestGarbagedCollectedData::Trace) }
    }
}
