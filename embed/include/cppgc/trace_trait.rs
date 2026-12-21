// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From include/cppgc/trace-trait.h
// What libv8.so has in another form than include/cppgc/trace_trait.rs, or alone.

use super::*;
use crate::include::v8_inspector::ManagedChannelVtable;
use crate::include::v8_microtask_queue::MicrotaskQueueVtable;

/// Describes how to trace an object, i.e., how to visit all Oilpan-relevant
/// fields of an object.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct TraceDescriptor {
    /// Adjusted base pointer, i.e., the pointer to the class inheriting directly
    /// from GarbageCollected, of the object that is being traced.
    pub base_object_payload: Ptr<rt::c_void>,
    /// Callback for tracing the object.
    pub callback: Option<unsafe extern "C" fn(*mut Visitor, *const rt::c_void)>,
}

impl<T: Copy> TraceTraitBase<T> {
    /// Function invoking the tracing for an object of type T.
    ///
    /// \param visitor The visitor to dispatch to.
    /// \param self The object to invoke tracing on.
    #[inline]
    pub unsafe fn trace(visitor: Ptr<Visitor>, self_: Ptr<rt::c_void>) {}
}

impl TraceTraitBase<MicrotaskQueue> {
    #[inline]
    pub unsafe fn trace_microtask_queue(visitor: Ptr<Visitor>, self_: Ptr<rt::c_void>) {
        ((*self_.cast::<Ptr<MicrotaskQueueVtable>>()).trace)(self_.raw() as *const MicrotaskQueue, visitor.raw());
    }

    pub unsafe extern "C" fn trace_c_microtask_queue(p0: *mut Visitor, p1: *const rt::c_void) {
        Self::trace_microtask_queue(Ptr::new(p0), Ptr::new(p1))
    }
}

impl TraceTraitBase<GCedBuffer> {
    pub unsafe extern "C" fn trace_c_g_ced_buffer(p0: *mut Visitor, p1: *const rt::c_void) {
        Self::trace(Ptr::new(p0), Ptr::new(p1))
    }
}

impl TraceTraitBase<CppGCManagedWrapper> {
    pub unsafe extern "C" fn trace_c_cpp_gc_managed_wrapper(p0: *mut Visitor, p1: *const rt::c_void) {
        Self::trace(Ptr::new(p0), Ptr::new(p1))
    }
}

impl TraceTraitBase<EmbedderDataSlotWrapper> {
    pub unsafe extern "C" fn trace_c_embedder_data_slot_wrapper(p0: *mut Visitor, p1: *const rt::c_void) {
        Self::trace(Ptr::new(p0), Ptr::new(p1))
    }
}

impl TraceTraitBase<ExternalStringResourceWrapper> {
    pub unsafe extern "C" fn trace_c_external_string_resource_wrapper(p0: *mut Visitor, p1: *const rt::c_void) {
        Self::trace(Ptr::new(p0), Ptr::new(p1))
    }
}

impl TraceTraitBase<microtask_queue::MicrotaskQueue> {
    pub unsafe extern "C" fn trace_c_microtask_queue(p0: *mut Visitor, p1: *const rt::c_void) {
        Self::trace_microtask_queue(Ptr::new(p0), Ptr::new(p1))
    }
}

impl TraceTraitBase<WasmMemoryMapDescriptor> {
    pub unsafe extern "C" fn trace_c_wasm_memory_map_descriptor(p0: *mut Visitor, p1: *const rt::c_void) {
        Self::trace_wasm_memory_map_descriptor(Ptr::new(p0), Ptr::new(p1))
    }
}

impl TraceTraitBase<ChannelWrapper> {
    #[inline]
    pub unsafe fn trace_channel_wrapper(visitor: Ptr<Visitor>, self_: Ptr<rt::c_void>) {
        ((*self_.cast::<Ptr<ManagedChannelVtable>>()).trace)(self_.raw() as *const ManagedChannel, visitor.raw());
    }

    pub unsafe extern "C" fn trace_c_channel_wrapper(p0: *mut Visitor, p1: *const rt::c_void) {
        Self::trace_channel_wrapper(Ptr::new(p0), Ptr::new(p1))
    }
}

impl TraceTraitBase<TaskInfo> {
    #[inline]
    pub unsafe fn trace_task_info(visitor: Ptr<Visitor>, self_: Ptr<rt::c_void>) {
        self_.cast::<TaskInfo>().dyn_trace(visitor);
    }

    pub unsafe extern "C" fn trace_c_task_info(p0: *mut Visitor, p1: *const rt::c_void) {
        Self::trace_task_info(Ptr::new(p0), Ptr::new(p1))
    }
}

impl TraceTraitBase<CommandLineAPIData> {
    pub unsafe extern "C" fn trace_c_command_line_api_data(p0: *mut Visitor, p1: *const rt::c_void) {
        Self::trace_command_line_api_data(Ptr::new(p0), Ptr::new(p1))
    }
}

impl TraceTraitBase<CommandLineAPIScopeData> {
    pub unsafe extern "C" fn trace_c_command_line_api_scope_data(p0: *mut Visitor, p1: *const rt::c_void) {
        Self::trace_command_line_api_scope_data(Ptr::new(p0), Ptr::new(p1))
    }
}

impl TraceTraitBase<V8Console> {
    pub unsafe extern "C" fn trace_c_v8_console(p0: *mut Visitor, p1: *const rt::c_void) {
        Self::trace_v8_console(Ptr::new(p0), Ptr::new(p1))
    }
}

impl TraceTraitBase<ManagedChannel> {
    #[inline]
    pub unsafe fn trace_managed_channel(visitor: Ptr<Visitor>, self_: Ptr<rt::c_void>) {
        ((*self_.cast::<Ptr<ManagedChannelVtable>>()).trace)(self_.raw() as *const ManagedChannel, visitor.raw());
    }

    pub unsafe extern "C" fn trace_c_managed_channel(p0: *mut Visitor, p1: *const rt::c_void) {
        Self::trace_managed_channel(Ptr::new(p0), Ptr::new(p1))
    }
}

impl TraceTraitImpl<MicrotaskQueue> {
    #[inline]
    pub unsafe fn get_trace_descriptor_microtask_queue(self_: Ptr<rt::c_void>) -> TraceDescriptor {
        TraceDescriptor {
            base_object_payload: self_,
            callback: Some(TraceTraitBase::<MicrotaskQueue>::trace_c_microtask_queue),
        }
    }
}

impl TraceTraitImpl<microtask_queue::MicrotaskQueue> {
    #[inline]
    pub unsafe fn get_trace_descriptor_microtask_queue(self_: Ptr<rt::c_void>) -> TraceDescriptor {
        TraceDescriptor {
            base_object_payload: self_,
            callback: Some(TraceTraitBase::<microtask_queue::MicrotaskQueue>::trace_c_microtask_queue),
        }
    }
}

impl TraceTraitImpl<V8Console> {
    #[inline]
    pub unsafe fn get_trace_descriptor_v8_console(self_: Ptr<rt::c_void>) -> TraceDescriptor {
        TraceDescriptor { base_object_payload: self_, callback: Some(TraceTraitBase::<V8Console>::trace_c_v8_console) }
    }
}

impl TraceTraitImpl<CommandLineAPIScopeData> {
    #[inline]
    pub unsafe fn get_trace_descriptor_command_line_api_scope_data(self_: Ptr<rt::c_void>) -> TraceDescriptor {
        TraceDescriptor {
            base_object_payload: self_,
            callback: Some(TraceTraitBase::<CommandLineAPIScopeData>::trace_c_command_line_api_scope_data),
        }
    }
}

impl TraceTraitImpl<ManagedChannel> {
    #[inline]
    pub unsafe fn get_trace_descriptor_managed_channel(self_: Ptr<rt::c_void>) -> TraceDescriptor {
        TraceDescriptor {
            base_object_payload: self_,
            callback: Some(TraceTraitBase::<ManagedChannel>::trace_c_managed_channel),
        }
    }
}
