// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From include/cppgc/trace-trait.h

use crate::include::cppgc::visitor::Visitor;
use crate::include::v8_inspector::{V8Inspector_ManagedChannel, V8Inspector_ManagedChannel_vtable};
use crate::include::v8_microtask_queue::{MicrotaskQueue, MicrotaskQueue_vtable};
use crate::src::inspector::v8_console::{
    TaskInfo, V8Console, V8Console_CommandLineAPIData, V8Console_CommandLineAPIScope_Data,
};
use crate::src::wasm::wasm_memory_map_descriptor::WasmMemoryMapDescriptor;

// *
// Describes how to trace an object, i.e., how to visit all Oilpan-relevant
// fields of an object.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct TraceDescriptor {
    // *
    // Adjusted base pointer, i.e., the pointer to the class inheriting directly
    // from GarbageCollected, of the object that is being traced.
    pub base_object_payload: *const rt::c_void,
    // *
    // Callback for tracing the object.
    pub callback: Option<unsafe fn(*mut Visitor, *const rt::c_void)>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TraceTraitFromInnerAddressImpl {
    pub _empty: u8,
}

// *
// Trait specifying how the garbage collector processes an object of type T.
//
// Advanced users may override handling by creating a specialization for their
// type.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct internal_TraceTraitBase_MicrotaskQueue_b29bb {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TraceTraitBase_ConsoleDelegate {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TraceTraitBase_GCedBuffer {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TraceTraitBase_CppGCManagedWrapper {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TraceTraitBase_EmbedderDataSlotWrapper {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TraceTraitBase_ExternalStringResourceWrapper {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct internal_TraceTraitBase_MicrotaskQueue_5e31c {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TraceTraitBase_WasmMemoryMapDescriptor {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TraceTraitBase_ChannelWrapper {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TraceTraitBase_TaskInfo {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TraceTraitBase_CommandLineAPIData {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TraceTraitBase_Data {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TraceTraitBase_V8Console {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TraceTraitBase_ManagedChannel {
    pub _empty: u8,
}

impl internal_TraceTraitBase_MicrotaskQueue_b29bb {
    // *
    // Accessor for retrieving a TraceDescriptor to process an object of type T.
    //
    // \param self The object to be processed.
    // \returns a TraceDescriptor to process the object.
    #[inline]
    pub unsafe fn GetTraceDescriptor(self_: *const rt::c_void) -> TraceDescriptor {
        internal_TraceTraitImpl_MicrotaskQueue_0_9ddc4::GetTraceDescriptor(self_)
    }
}

impl TraceTraitBase_ConsoleDelegate {
    #[inline]
    pub unsafe fn GetTraceDescriptor(self_: *const rt::c_void) -> TraceDescriptor {
        TraceTraitImpl_ConsoleDelegate_1::GetTraceDescriptor(self_)
    }
}

impl internal_TraceTraitBase_MicrotaskQueue_5e31c {
    #[inline]
    pub unsafe fn GetTraceDescriptor(self_: *const rt::c_void) -> TraceDescriptor {
        internal_TraceTraitImpl_MicrotaskQueue_0_31e8e::GetTraceDescriptor(self_)
    }
}

impl TraceTraitBase_Data {
    #[inline]
    pub unsafe fn GetTraceDescriptor(self_: *const rt::c_void) -> TraceDescriptor {
        TraceTraitImpl_Data_0::GetTraceDescriptor(self_)
    }
}

impl TraceTraitBase_V8Console {
    #[inline]
    pub unsafe fn GetTraceDescriptor(self_: *const rt::c_void) -> TraceDescriptor {
        TraceTraitImpl_V8Console_0::GetTraceDescriptor(self_)
    }
}

impl TraceTraitBase_ManagedChannel {
    #[inline]
    pub unsafe fn GetTraceDescriptor(self_: *const rt::c_void) -> TraceDescriptor {
        TraceTraitImpl_ManagedChannel_0::GetTraceDescriptor(self_)
    }
}

impl internal_TraceTraitBase_MicrotaskQueue_b29bb {
    // *
    // Function invoking the tracing for an object of type T.
    //
    // \param visitor The visitor to dispatch to.
    // \param self The object to invoke tracing on.
    #[inline]
    pub unsafe fn Trace(visitor: *mut Visitor, self_: *const rt::c_void) {
        ((**(self_ as *const *const MicrotaskQueue_vtable)).Trace)(self_ as *const MicrotaskQueue, visitor);
    }
}

impl TraceTraitBase_GCedBuffer {
    #[inline]
    pub unsafe fn Trace(visitor: *mut Visitor, self_: *const rt::c_void) {}
}

impl TraceTraitBase_CppGCManagedWrapper {
    #[inline]
    pub unsafe fn Trace(visitor: *mut Visitor, self_: *const rt::c_void) {}
}

impl TraceTraitBase_EmbedderDataSlotWrapper {
    #[inline]
    pub unsafe fn Trace(visitor: *mut Visitor, self_: *const rt::c_void) {}
}

impl TraceTraitBase_ExternalStringResourceWrapper {
    #[inline]
    pub unsafe fn Trace(visitor: *mut Visitor, self_: *const rt::c_void) {}
}

impl internal_TraceTraitBase_MicrotaskQueue_5e31c {
    #[inline]
    pub unsafe fn Trace(visitor: *mut Visitor, self_: *const rt::c_void) {
        crate::src::execution::microtask_queue::MicrotaskQueue::Trace(
            self_ as *const crate::src::execution::microtask_queue::MicrotaskQueue,
            visitor,
        );
    }
}

impl TraceTraitBase_WasmMemoryMapDescriptor {
    #[inline]
    pub unsafe fn Trace(visitor: *mut Visitor, self_: *const rt::c_void) {
        WasmMemoryMapDescriptor::Trace(self_ as *const WasmMemoryMapDescriptor, visitor);
    }
}

impl TraceTraitBase_ChannelWrapper {
    #[inline]
    pub unsafe fn Trace(visitor: *mut Visitor, self_: *const rt::c_void) {
        V8Inspector_ManagedChannel::Trace(self_ as *const V8Inspector_ManagedChannel, visitor);
    }
}

impl TraceTraitBase_TaskInfo {
    #[inline]
    pub unsafe fn Trace(visitor: *mut Visitor, self_: *const rt::c_void) {
        TaskInfo::Trace(self_ as *const TaskInfo, visitor);
    }
}

impl TraceTraitBase_CommandLineAPIData {
    #[inline]
    pub unsafe fn Trace(visitor: *mut Visitor, self_: *const rt::c_void) {
        V8Console_CommandLineAPIData::Trace(self_ as *const V8Console_CommandLineAPIData, visitor);
    }
}

impl TraceTraitBase_Data {
    #[inline]
    pub unsafe fn Trace(visitor: *mut Visitor, self_: *const rt::c_void) {
        V8Console_CommandLineAPIScope_Data::Trace(self_ as *const V8Console_CommandLineAPIScope_Data, visitor);
    }
}

impl TraceTraitBase_V8Console {
    #[inline]
    pub unsafe fn Trace(visitor: *mut Visitor, self_: *const rt::c_void) {
        V8Console::Trace(self_ as *const V8Console, visitor);
    }
}

impl TraceTraitBase_ManagedChannel {
    #[inline]
    pub unsafe fn Trace(visitor: *mut Visitor, self_: *const rt::c_void) {
        ((**(self_ as *const *const V8Inspector_ManagedChannel_vtable)).Trace)(
            self_ as *const V8Inspector_ManagedChannel,
            visitor,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct internal_TraceTraitImpl_MicrotaskQueue_0_9ddc4 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct internal_TraceTraitImpl_MicrotaskQueue_0_31e8e {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TraceTraitImpl_V8Console_0 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TraceTraitImpl_Data_0 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TraceTraitImpl_ManagedChannel_0 {
    pub _empty: u8,
}

impl internal_TraceTraitImpl_MicrotaskQueue_0_9ddc4 {
    #[inline]
    pub unsafe fn GetTraceDescriptor(self_: *const rt::c_void) -> TraceDescriptor {
        TraceDescriptor {
            base_object_payload: self_,
            callback: Some(internal_TraceTraitBase_MicrotaskQueue_b29bb::Trace),
        }
    }
}

impl internal_TraceTraitImpl_MicrotaskQueue_0_31e8e {
    #[inline]
    pub unsafe fn GetTraceDescriptor(self_: *const rt::c_void) -> TraceDescriptor {
        TraceDescriptor {
            base_object_payload: self_,
            callback: Some(internal_TraceTraitBase_MicrotaskQueue_5e31c::Trace),
        }
    }
}

impl TraceTraitImpl_V8Console_0 {
    #[inline]
    pub unsafe fn GetTraceDescriptor(self_: *const rt::c_void) -> TraceDescriptor {
        TraceDescriptor { base_object_payload: self_, callback: Some(TraceTraitBase_V8Console::Trace) }
    }
}

impl TraceTraitImpl_Data_0 {
    #[inline]
    pub unsafe fn GetTraceDescriptor(self_: *const rt::c_void) -> TraceDescriptor {
        TraceDescriptor { base_object_payload: self_, callback: Some(TraceTraitBase_Data::Trace) }
    }
}

impl TraceTraitImpl_ManagedChannel_0 {
    #[inline]
    pub unsafe fn GetTraceDescriptor(self_: *const rt::c_void) -> TraceDescriptor {
        TraceDescriptor { base_object_payload: self_, callback: Some(TraceTraitBase_ManagedChannel::Trace) }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TraceTraitImpl_ConsoleDelegate_1 {
    pub _empty: u8,
}

impl TraceTraitImpl_ConsoleDelegate_1 {
    #[inline]
    pub unsafe fn GetTraceDescriptor(self_: *const rt::c_void) -> TraceDescriptor {
        TraceTraitFromInnerAddressImpl::GetTraceDescriptor(self_)
    }
}
