// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From include/cppgc/trace-trait.h

use crate::include::cppgc::trace_trait::TraceDescriptor;
use crate::include::cppgc::visitor::Visitor;
use crate::src::d8::d8_console::D8Console;

// *
// Trait specifying how the garbage collector processes an object of type T.
//
// Advanced users may override handling by creating a specialization for their
// type.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct TraceTraitBase_D8Console {
    pub _empty: u8,
}

impl TraceTraitBase_D8Console {
    // *
    // Accessor for retrieving a TraceDescriptor to process an object of type T.
    //
    // \param self The object to be processed.
    // \returns a TraceDescriptor to process the object.
    #[inline]
    pub unsafe fn GetTraceDescriptor(self_: *const rt::c_void) -> TraceDescriptor {
        TraceTraitImpl_D8Console_0::GetTraceDescriptor(self_)
    }

    // *
    // Function invoking the tracing for an object of type T.
    //
    // \param visitor The visitor to dispatch to.
    // \param self The object to invoke tracing on.
    #[inline]
    pub unsafe fn Trace(visitor: *mut Visitor, self_: *const rt::c_void) {
        D8Console::Trace(self_ as *const D8Console, visitor);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TraceTraitImpl_D8Console_0 {
    pub _empty: u8,
}

impl TraceTraitImpl_D8Console_0 {
    #[inline]
    pub unsafe fn GetTraceDescriptor(self_: *const rt::c_void) -> TraceDescriptor {
        TraceDescriptor { base_object_payload: self_, callback: Some(TraceTraitBase_D8Console::Trace) }
    }
}
