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
    pub base_object_payload: *const rt::c_void,
    /// Callback for tracing the object.
    pub callback: Option<unsafe extern "C" fn(*mut Visitor, *const rt::c_void)>,
}

impl<T: Copy> TraceTraitBase<T> {
    #[inline]
    pub unsafe fn trace_compactable_g_ced(visitor: *mut Visitor, self_: *const rt::c_void) {}

    #[inline]
    pub unsafe fn trace_g_ced(visitor: *mut Visitor, self_: *const rt::c_void)
    where
        T: DynTrace,
    {
        <T as DynTrace>::dyn_trace(self_ as *const T, visitor);
    }
}

impl TraceTraitBase<MicrotaskQueue> {
    #[inline]
    pub unsafe fn trace_microtask_queue(visitor: *mut Visitor, self_: *const rt::c_void) {
        ((**(self_ as *const *const MicrotaskQueueVtable)).trace)(self_ as *const MicrotaskQueue, visitor);
    }

    pub unsafe extern "C" fn trace_c_microtask_queue(p0: *mut Visitor, p1: *const rt::c_void) {
        Self::trace_microtask_queue(p0, p1)
    }
}

impl TraceTraitBase<GCedBuffer> {
    pub unsafe extern "C" fn trace_c_g_ced_buffer(p0: *mut Visitor, p1: *const rt::c_void) {
        Self::trace_compactable_g_ced(p0, p1)
    }
}

impl TraceTraitBase<CppGCManagedWrapper> {
    pub unsafe extern "C" fn trace_c_cpp_gc_managed_wrapper(p0: *mut Visitor, p1: *const rt::c_void) {
        Self::trace_compactable_g_ced(p0, p1)
    }
}

impl TraceTraitBase<EmbedderDataSlotWrapper> {
    pub unsafe extern "C" fn trace_c_embedder_data_slot_wrapper(p0: *mut Visitor, p1: *const rt::c_void) {
        Self::trace_compactable_g_ced(p0, p1)
    }
}

impl TraceTraitBase<ExternalStringResourceWrapper> {
    pub unsafe extern "C" fn trace_c_external_string_resource_wrapper(p0: *mut Visitor, p1: *const rt::c_void) {
        Self::trace_compactable_g_ced(p0, p1)
    }
}

impl TraceTraitBase<microtask_queue::MicrotaskQueue> {
    pub unsafe extern "C" fn trace_c_microtask_queue(p0: *mut Visitor, p1: *const rt::c_void) { Self::trace(p0, p1) }
}

impl TraceTraitBase<WasmMemoryMapDescriptor> {
    pub unsafe extern "C" fn trace_c_wasm_memory_map_descriptor(p0: *mut Visitor, p1: *const rt::c_void) {
        Self::trace(p0, p1)
    }
}

impl TraceTraitBase<ChannelWrapper> {
    #[inline]
    pub unsafe fn trace_channel_wrapper(visitor: *mut Visitor, self_: *const rt::c_void) {
        ((**(self_ as *const *const ManagedChannelVtable)).trace)(self_ as *const ManagedChannel, visitor);
    }

    pub unsafe extern "C" fn trace_c_channel_wrapper(p0: *mut Visitor, p1: *const rt::c_void) {
        Self::trace_channel_wrapper(p0, p1)
    }
}

impl TraceTraitBase<TaskInfo> {
    pub unsafe extern "C" fn trace_c_task_info(p0: *mut Visitor, p1: *const rt::c_void) { Self::trace_g_ced(p0, p1) }
}

impl TraceTraitBase<CommandLineAPIData> {
    pub unsafe extern "C" fn trace_c_command_line_api_data(p0: *mut Visitor, p1: *const rt::c_void) {
        Self::trace(p0, p1)
    }
}

impl TraceTraitBase<CommandLineAPIScopeData> {
    pub unsafe extern "C" fn trace_c_command_line_api_scope_data(p0: *mut Visitor, p1: *const rt::c_void) {
        Self::trace(p0, p1)
    }
}

impl TraceTraitBase<V8Console> {
    pub unsafe extern "C" fn trace_c_v8_console(p0: *mut Visitor, p1: *const rt::c_void) { Self::trace(p0, p1) }
}

impl TraceTraitBase<ManagedChannel> {
    #[inline]
    pub unsafe fn trace_managed_channel(visitor: *mut Visitor, self_: *const rt::c_void) {
        ((**(self_ as *const *const ManagedChannelVtable)).trace)(self_ as *const ManagedChannel, visitor);
    }

    pub unsafe extern "C" fn trace_c_managed_channel(p0: *mut Visitor, p1: *const rt::c_void) {
        Self::trace_managed_channel(p0, p1)
    }
}

pub trait Trace: Sized {
    unsafe fn trace(this: *const Self, visitor: *mut Visitor);
}

pub trait DynTrace: Sized {
    unsafe fn dyn_trace(this: *const Self, visitor: *mut Visitor);
}

impl TraceTraitImpl<MicrotaskQueue> {
    #[inline]
    pub unsafe fn get_trace_descriptor_microtask_queue(self_: *const rt::c_void) -> TraceDescriptor {
        TraceDescriptor {
            base_object_payload: self_,
            callback: Some(TraceTraitBase::<MicrotaskQueue>::trace_c_microtask_queue),
        }
    }
}

impl TraceTraitImpl<microtask_queue::MicrotaskQueue> {
    #[inline]
    pub unsafe fn get_trace_descriptor_microtask_queue(self_: *const rt::c_void) -> TraceDescriptor {
        TraceDescriptor {
            base_object_payload: self_,
            callback: Some(TraceTraitBase::<microtask_queue::MicrotaskQueue>::trace_c_microtask_queue),
        }
    }
}

impl TraceTraitImpl<V8Console> {
    #[inline]
    pub unsafe fn get_trace_descriptor_v8_console(self_: *const rt::c_void) -> TraceDescriptor {
        TraceDescriptor { base_object_payload: self_, callback: Some(TraceTraitBase::<V8Console>::trace_c_v8_console) }
    }
}

impl TraceTraitImpl<CommandLineAPIScopeData> {
    #[inline]
    pub unsafe fn get_trace_descriptor_command_line_api_scope_data(self_: *const rt::c_void) -> TraceDescriptor {
        TraceDescriptor {
            base_object_payload: self_,
            callback: Some(TraceTraitBase::<CommandLineAPIScopeData>::trace_c_command_line_api_scope_data),
        }
    }
}

impl TraceTraitImpl<ManagedChannel> {
    #[inline]
    pub unsafe fn get_trace_descriptor_managed_channel(self_: *const rt::c_void) -> TraceDescriptor {
        TraceDescriptor {
            base_object_payload: self_,
            callback: Some(TraceTraitBase::<ManagedChannel>::trace_c_managed_channel),
        }
    }
}
