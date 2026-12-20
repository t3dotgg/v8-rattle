// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From include/cppgc/internal/gc-info.h
// What libv8.so has in another form than include/cppgc/internal/gc_info.rs, or alone.

use super::*;
use crate::imports::HIDDEN_NAME;
use crate::include::cppgc::internal::finalizer_trait::{
    FINALIZER_TRAIT_CALLBACK_CHANNEL_WRAPPER, FINALIZER_TRAIT_CALLBACK_CPP_GC_MANAGED_WRAPPER,
    FINALIZER_TRAIT_CALLBACK_EXTERNAL_STRING_RESOURCE_WRAPPER, FINALIZER_TRAIT_CALLBACK_MICROTASK_QUEUE,
    FINALIZER_TRAIT_CALLBACK_TASK_INFO, FINALIZER_TRAIT_CALLBACK_V8_CONSOLE,
    FINALIZER_TRAIT_CALLBACK_WASM_MEMORY_MAP_DESCRIPTOR,
};
use crate::include::cppgc::internal::name_trait::HeapObjectNameForUnnamedObject;
use crate::lib::atomic::{AtomicBaseTrue, MEMORY_ORDER_ACQUIRE, __atomic_base, __cxx_atomic_base_impl, atomic};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GCInfo {
    pub finalize: Option<unsafe extern "C" fn(*mut rt::c_void)>,
    pub trace: Option<unsafe extern "C" fn(*mut Visitor, *const rt::c_void)>,
    pub name: Option<unsafe extern "C" fn(*const rt::c_void, u8) -> HeapObjectName>,
    pub padding: usize,
}

impl GCInfo {
    #[inline]
    pub unsafe fn new(
        finalize: Option<unsafe extern "C" fn(*mut rt::c_void)>,
        trace: Option<unsafe extern "C" fn(*mut Visitor, *const rt::c_void)>,
        name: Option<unsafe extern "C" fn(*const rt::c_void, u8) -> HeapObjectName>,
    ) -> Self {
        Self { finalize, trace, name, padding: 0 }
    }
}

#[inline]
pub unsafe fn get_hidden_name(
    p1: *const rt::c_void,
    name_retrieval_mode: HeapObjectNameForUnnamedObject,
) -> HeapObjectName {
    HeapObjectName {
        value: HIDDEN_NAME.p() as *const i8,
        name_was_hidden: matches!(name_retrieval_mode, HeapObjectNameForUnnamedObject::UseHiddenName),
    }
}

pub unsafe extern "C" fn get_hidden_name_c(p0: *const rt::c_void, p1: u8) -> HeapObjectName {
    get_hidden_name(p0, HeapObjectNameForUnnamedObject::from_raw(p1))
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct EnsureGCInfoIndexTrait {
    pub _empty: u8,
}

impl EnsureGCInfoIndexTrait {
    /// Acquires a new GC info object and updates `registered_index` with the index
    /// that identifies that new info accordingly.
    #[inline(always)]
    pub unsafe fn ensure_index_2<T: Copy>(registered_index: *mut atomic<u16, AtomicBaseTrue<u16>>) -> u16
    where
        EnsureGCInfoIndexTraitDispatchTrue<T>: Call_2,
    {
        <EnsureGCInfoIndexTraitDispatchTrue<T> as Call_2>::call(
            &mut EnsureGCInfoIndexTraitDispatchTrue::<T> { _empty: 0, _of: std::marker::PhantomData },
            registered_index,
        )
    }

    #[inline(always)]
    pub unsafe fn ensure_index<T: Copy>(registered_index: *mut atomic<u16, AtomicBaseTrue<u16>>) -> u16
    where
        EnsureGCInfoIndexTraitDispatch<T>: Call,
    {
        <EnsureGCInfoIndexTraitDispatch<T> as Call>::call(
            &mut EnsureGCInfoIndexTraitDispatch::<T> { _empty: 0, _of: std::marker::PhantomData },
            registered_index,
        )
    }
}

pub trait Call_2: Sized {
    unsafe fn call(this: *mut Self, registered_index: *mut atomic<u16, AtomicBaseTrue<u16>>) -> u16;
}

pub trait Call: Sized {
    unsafe fn call(this: *mut Self, registered_index: *mut atomic<u16, AtomicBaseTrue<u16>>) -> u16;
}

/// ------------------------------------------------------- //
/// DISPATCH(has_finalizer, has_non_hidden_name, function)  //
/// ------------------------------------------------------- //
#[repr(C)]
#[derive(Clone, Copy)]
pub struct EnsureGCInfoIndexTraitDispatchTrue<T> {
    pub _empty: u8,
    pub _of: std::marker::PhantomData<T>,
}

rt::forward!(EnsureGCInfoIndexTraitDispatchTrue<CppGCManagedWrapper> as Call_2: call(this: *mut Self, registered_index: *mut atomic<u16, AtomicBaseTrue<u16>>) -> u16 = EnsureGCInfoIndexTraitDispatchTrue::<CppGCManagedWrapper>::call_cpp_gc_managed_wrapper);

rt::forward!(EnsureGCInfoIndexTraitDispatchTrue<ExternalStringResourceWrapper> as Call_2: call(this: *mut Self, registered_index: *mut atomic<u16, AtomicBaseTrue<u16>>) -> u16 = EnsureGCInfoIndexTraitDispatchTrue::<ExternalStringResourceWrapper>::call_external_string_resource_wrapper);

rt::forward!(EnsureGCInfoIndexTraitDispatchTrue<MicrotaskQueue> as Call_2: call(this: *mut Self, registered_index: *mut atomic<u16, AtomicBaseTrue<u16>>) -> u16 = EnsureGCInfoIndexTraitDispatchTrue::<MicrotaskQueue>::call_microtask_queue);

rt::forward!(EnsureGCInfoIndexTraitDispatchTrue<WasmMemoryMapDescriptor> as Call_2: call(this: *mut Self, registered_index: *mut atomic<u16, AtomicBaseTrue<u16>>) -> u16 = EnsureGCInfoIndexTraitDispatchTrue::<WasmMemoryMapDescriptor>::call_wasm_memory_map_descriptor);

rt::forward!(EnsureGCInfoIndexTraitDispatchTrue<ChannelWrapper> as Call_2: call(this: *mut Self, registered_index: *mut atomic<u16, AtomicBaseTrue<u16>>) -> u16 = EnsureGCInfoIndexTraitDispatchTrue::<ChannelWrapper>::call_channel_wrapper);

rt::forward!(EnsureGCInfoIndexTraitDispatchTrue<TaskInfo> as Call_2: call(this: *mut Self, registered_index: *mut atomic<u16, AtomicBaseTrue<u16>>) -> u16 = EnsureGCInfoIndexTraitDispatchTrue::<TaskInfo>::call_task_info);

rt::forward!(EnsureGCInfoIndexTraitDispatchTrue<V8Console> as Call_2: call(this: *mut Self, registered_index: *mut atomic<u16, AtomicBaseTrue<u16>>) -> u16 = EnsureGCInfoIndexTraitDispatchTrue::<V8Console>::call_v8_console);

impl EnsureGCInfoIndexTraitDispatchTrue<CppGCManagedWrapper> {
    #[inline(always)]
    pub unsafe fn call_cpp_gc_managed_wrapper(
        this: *mut Self,
        registered_index: *mut atomic<u16, AtomicBaseTrue<u16>>,
    ) -> u16 {
        //
        // ------------------------------------------------------- //
        // DISPATCH(has_finalizer, has_non_hidden_name, function)  //
        // ------------------------------------------------------- //
        //
        //
        //
        //
        EnsureGCInfoIndexTrait::ensure_gc_info_index_with_finalization_callback_and_name_callback(
            registered_index,
            Some(TraceTraitBase::<CppGCManagedWrapper>::trace_c_cpp_gc_managed_wrapper),
            *FINALIZER_TRAIT_CALLBACK_CPP_GC_MANAGED_WRAPPER.p(),
            Some(NameTrait::<CppGCManagedWrapper>::get_name_c_cpp_gc_managed_wrapper),
        )
    }
}

impl EnsureGCInfoIndexTraitDispatchTrue<ExternalStringResourceWrapper> {
    #[inline(always)]
    pub unsafe fn call_external_string_resource_wrapper(
        this: *mut Self,
        registered_index: *mut atomic<u16, AtomicBaseTrue<u16>>,
    ) -> u16 {
        //
        // ------------------------------------------------------- //
        // DISPATCH(has_finalizer, has_non_hidden_name, function)  //
        // ------------------------------------------------------- //
        //
        //
        //
        //
        EnsureGCInfoIndexTrait::ensure_gc_info_index_with_finalization_callback_and_name_callback(
            registered_index,
            Some(TraceTraitBase::<ExternalStringResourceWrapper>::trace_c_external_string_resource_wrapper),
            *FINALIZER_TRAIT_CALLBACK_EXTERNAL_STRING_RESOURCE_WRAPPER.p(),
            Some(NameTrait::<ExternalStringResourceWrapper>::get_name_c_external_string_resource_wrapper),
        )
    }
}

impl EnsureGCInfoIndexTraitDispatchTrue<MicrotaskQueue> {
    #[inline(always)]
    pub unsafe fn call_microtask_queue(
        this: *mut Self,
        registered_index: *mut atomic<u16, AtomicBaseTrue<u16>>,
    ) -> u16 {
        //
        // ------------------------------------------------------- //
        // DISPATCH(has_finalizer, has_non_hidden_name, function)  //
        // ------------------------------------------------------- //
        //
        //
        //
        //
        EnsureGCInfoIndexTrait::ensure_gc_info_index_with_finalization_callback_and_name_callback(
            registered_index,
            Some(TraceTraitBase::<MicrotaskQueue>::trace_c_microtask_queue),
            *FINALIZER_TRAIT_CALLBACK_MICROTASK_QUEUE.p(),
            Some(NameTrait::<MicrotaskQueue>::get_name_c_microtask_queue),
        )
    }
}

impl EnsureGCInfoIndexTraitDispatchTrue<WasmMemoryMapDescriptor> {
    #[inline(always)]
    pub unsafe fn call_wasm_memory_map_descriptor(
        this: *mut Self,
        registered_index: *mut atomic<u16, AtomicBaseTrue<u16>>,
    ) -> u16 {
        //
        // ------------------------------------------------------- //
        // DISPATCH(has_finalizer, has_non_hidden_name, function)  //
        // ------------------------------------------------------- //
        //
        //
        //
        //
        EnsureGCInfoIndexTrait::ensure_gc_info_index_with_finalization_callback_and_name_callback(
            registered_index,
            Some(TraceTraitBase::<WasmMemoryMapDescriptor>::trace_c_wasm_memory_map_descriptor),
            *FINALIZER_TRAIT_CALLBACK_WASM_MEMORY_MAP_DESCRIPTOR.p(),
            Some(NameTrait::<WasmMemoryMapDescriptor>::get_name_c_wasm_memory_map_descriptor),
        )
    }
}

impl EnsureGCInfoIndexTraitDispatchTrue<ChannelWrapper> {
    #[inline(always)]
    pub unsafe fn call_channel_wrapper(
        this: *mut Self,
        registered_index: *mut atomic<u16, AtomicBaseTrue<u16>>,
    ) -> u16 {
        //
        // ------------------------------------------------------- //
        // DISPATCH(has_finalizer, has_non_hidden_name, function)  //
        // ------------------------------------------------------- //
        //
        //
        //
        //
        EnsureGCInfoIndexTrait::ensure_gc_info_index_with_finalization_callback_and_name_callback(
            registered_index,
            Some(TraceTraitBase::<ChannelWrapper>::trace_c_channel_wrapper),
            *FINALIZER_TRAIT_CALLBACK_CHANNEL_WRAPPER.p(),
            Some(NameTrait::<ChannelWrapper>::get_name_c_channel_wrapper),
        )
    }
}

impl EnsureGCInfoIndexTraitDispatchTrue<TaskInfo> {
    #[inline(always)]
    pub unsafe fn call_task_info(this: *mut Self, registered_index: *mut atomic<u16, AtomicBaseTrue<u16>>) -> u16 {
        //
        // ------------------------------------------------------- //
        // DISPATCH(has_finalizer, has_non_hidden_name, function)  //
        // ------------------------------------------------------- //
        //
        //
        //
        //
        EnsureGCInfoIndexTrait::ensure_gc_info_index_with_finalization_callback_and_name_callback(
            registered_index,
            Some(TraceTraitBase::<TaskInfo>::trace_c_task_info),
            *FINALIZER_TRAIT_CALLBACK_TASK_INFO.p(),
            Some(NameTrait::<TaskInfo>::get_name_c_task_info),
        )
    }
}

impl EnsureGCInfoIndexTraitDispatchTrue<V8Console> {
    #[inline(always)]
    pub unsafe fn call_v8_console(this: *mut Self, registered_index: *mut atomic<u16, AtomicBaseTrue<u16>>) -> u16 {
        //
        // ------------------------------------------------------- //
        // DISPATCH(has_finalizer, has_non_hidden_name, function)  //
        // ------------------------------------------------------- //
        //
        //
        //
        //
        EnsureGCInfoIndexTrait::ensure_gc_info_index_with_finalization_callback_and_name_callback(
            registered_index,
            Some(TraceTraitBase::<V8Console>::trace_c_v8_console),
            *FINALIZER_TRAIT_CALLBACK_V8_CONSOLE.p(),
            Some(NameTrait::<V8Console>::get_name_c_v8_console),
        )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct EnsureGCInfoIndexTraitDispatch<T> {
    pub _empty: u8,
    pub _of: std::marker::PhantomData<T>,
}

rt::forward!(EnsureGCInfoIndexTraitDispatch<GCedBuffer> as Call: call(this: *mut Self, registered_index: *mut atomic<u16, AtomicBaseTrue<u16>>) -> u16 = EnsureGCInfoIndexTraitDispatch::<GCedBuffer>::call_g_ced_buffer);

rt::forward!(EnsureGCInfoIndexTraitDispatch<EmbedderDataSlotWrapper> as Call: call(this: *mut Self, registered_index: *mut atomic<u16, AtomicBaseTrue<u16>>) -> u16 = EnsureGCInfoIndexTraitDispatch::<EmbedderDataSlotWrapper>::call_embedder_data_slot_wrapper);

rt::forward!(EnsureGCInfoIndexTraitDispatch<CommandLineAPIData> as Call: call(this: *mut Self, registered_index: *mut atomic<u16, AtomicBaseTrue<u16>>) -> u16 = EnsureGCInfoIndexTraitDispatch::<CommandLineAPIData>::call_command_line_api_data);

rt::forward!(EnsureGCInfoIndexTraitDispatch<CommandLineAPIScopeData> as Call: call(this: *mut Self, registered_index: *mut atomic<u16, AtomicBaseTrue<u16>>) -> u16 = EnsureGCInfoIndexTraitDispatch::<CommandLineAPIScopeData>::call_command_line_api_scope_data);

impl EnsureGCInfoIndexTraitDispatch<GCedBuffer> {
    #[inline(always)]
    pub unsafe fn call_g_ced_buffer(this: *mut Self, registered_index: *mut atomic<u16, AtomicBaseTrue<u16>>) -> u16 {
        //
        //
        //
        //
        EnsureGCInfoIndexTrait::ensure_gc_info_index_with_name_callback(
            registered_index,
            Some(TraceTraitBase::<GCedBuffer>::trace_c_g_ced_buffer),
            Some(NameTrait::<GCedBuffer>::get_name_c_g_ced_buffer),
        )
    }
}

impl EnsureGCInfoIndexTraitDispatch<EmbedderDataSlotWrapper> {
    #[inline(always)]
    pub unsafe fn call_embedder_data_slot_wrapper(
        this: *mut Self,
        registered_index: *mut atomic<u16, AtomicBaseTrue<u16>>,
    ) -> u16 {
        //
        //
        //
        //
        EnsureGCInfoIndexTrait::ensure_gc_info_index_with_name_callback(
            registered_index,
            Some(TraceTraitBase::<EmbedderDataSlotWrapper>::trace_c_embedder_data_slot_wrapper),
            Some(NameTrait::<EmbedderDataSlotWrapper>::get_name_c_embedder_data_slot_wrapper),
        )
    }
}

impl EnsureGCInfoIndexTraitDispatch<CommandLineAPIData> {
    #[inline(always)]
    pub unsafe fn call_command_line_api_data(
        this: *mut Self,
        registered_index: *mut atomic<u16, AtomicBaseTrue<u16>>,
    ) -> u16 {
        //
        //
        //
        //
        EnsureGCInfoIndexTrait::ensure_gc_info_index_with_name_callback(
            registered_index,
            Some(TraceTraitBase::<CommandLineAPIData>::trace_c_command_line_api_data),
            Some(NameTrait::<CommandLineAPIData>::get_name_c_command_line_api_data),
        )
    }
}

impl EnsureGCInfoIndexTraitDispatch<CommandLineAPIScopeData> {
    #[inline(always)]
    pub unsafe fn call_command_line_api_scope_data(
        this: *mut Self,
        registered_index: *mut atomic<u16, AtomicBaseTrue<u16>>,
    ) -> u16 {
        //
        //
        //
        //
        EnsureGCInfoIndexTrait::ensure_gc_info_index_with_name_callback(
            registered_index,
            Some(TraceTraitBase::<CommandLineAPIScopeData>::trace_c_command_line_api_scope_data),
            Some(NameTrait::<CommandLineAPIScopeData>::get_name_c_command_line_api_scope_data),
        )
    }
}

impl<T: Copy> GCInfoTrait<T> {
    #[inline(always)]
    pub unsafe fn index_2() -> u16
    where
        T: RegisteredIndex_2,
        EnsureGCInfoIndexTraitDispatchTrue<T>: Call_2,
    {
        let mut index = __atomic_base::<u16, __cxx_atomic_base_impl<u16>>::load(
            &raw const (*<T as RegisteredIndex_2>::value().p()).base.base,
            MEMORY_ORDER_ACQUIRE,
        );
        if index == 0 {
            index = EnsureGCInfoIndexTrait::ensure_index_2::<T>(<T as RegisteredIndex_2>::value().p());
        }
        index
    }

    #[inline(always)]
    pub unsafe fn index() -> u16
    where
        T: RegisteredIndex,
        EnsureGCInfoIndexTraitDispatch<T>: Call,
    {
        let mut index = __atomic_base::<u16, __cxx_atomic_base_impl<u16>>::load(
            &raw const (*<T as RegisteredIndex>::value().p()).base.base,
            MEMORY_ORDER_ACQUIRE,
        );
        if index == 0 {
            index = EnsureGCInfoIndexTrait::ensure_index::<T>(<T as RegisteredIndex>::value().p());
        }
        index
    }
}

/// Uses zero initialization.
pub static REGISTERED_INDEX_TASK_INFO: rt::Global<atomic<u16, AtomicBaseTrue<u16>>> = rt::Global::zeroed();

pub static REGISTERED_INDEX_CHANNEL_WRAPPER: rt::Global<atomic<u16, AtomicBaseTrue<u16>>> = rt::Global::zeroed();

pub static REGISTERED_INDEX_EMBEDDER_DATA_SLOT_WRAPPER: rt::Global<atomic<u16, AtomicBaseTrue<u16>>> =
    rt::Global::zeroed();

pub static REGISTERED_INDEX_G_CED_BUFFER: rt::Global<atomic<u16, AtomicBaseTrue<u16>>> = rt::Global::zeroed();

pub static REGISTERED_INDEX_MICROTASK_QUEUE: rt::Global<atomic<u16, AtomicBaseTrue<u16>>> = rt::Global::zeroed();

pub static REGISTERED_INDEX_V8_CONSOLE: rt::Global<atomic<u16, AtomicBaseTrue<u16>>> = rt::Global::zeroed();

pub static REGISTERED_INDEX_COMMAND_LINE_API_SCOPE_DATA: rt::Global<atomic<u16, AtomicBaseTrue<u16>>> =
    rt::Global::zeroed();

pub static REGISTERED_INDEX_CPP_GC_MANAGED_WRAPPER: rt::Global<atomic<u16, AtomicBaseTrue<u16>>> = rt::Global::zeroed();

pub static REGISTERED_INDEX_EXTERNAL_STRING_RESOURCE_WRAPPER: rt::Global<atomic<u16, AtomicBaseTrue<u16>>> =
    rt::Global::zeroed();

pub static REGISTERED_INDEX_WASM_MEMORY_MAP_DESCRIPTOR: rt::Global<atomic<u16, AtomicBaseTrue<u16>>> =
    rt::Global::zeroed();

pub static REGISTERED_INDEX_COMMAND_LINE_API_DATA: rt::Global<atomic<u16, AtomicBaseTrue<u16>>> = rt::Global::zeroed();

pub trait RegisteredIndex: Sized {
    unsafe fn value() -> &'static rt::Global<atomic<u16, AtomicBaseTrue<u16>>>;
}

pub trait RegisteredIndex_2: Sized {
    unsafe fn value() -> &'static rt::Global<atomic<u16, AtomicBaseTrue<u16>>>;
}

rt::forward!(TaskInfo as RegisteredIndex_2: value() -> &'static rt::Global<atomic<u16, AtomicBaseTrue<u16>>> = &REGISTERED_INDEX_TASK_INFO);

rt::forward!(ChannelWrapper as RegisteredIndex_2: value() -> &'static rt::Global<atomic<u16, AtomicBaseTrue<u16>>> = &REGISTERED_INDEX_CHANNEL_WRAPPER);

rt::forward!(EmbedderDataSlotWrapper as RegisteredIndex: value() -> &'static rt::Global<atomic<u16, AtomicBaseTrue<u16>>> = &REGISTERED_INDEX_EMBEDDER_DATA_SLOT_WRAPPER);

rt::forward!(GCedBuffer as RegisteredIndex: value() -> &'static rt::Global<atomic<u16, AtomicBaseTrue<u16>>> = &REGISTERED_INDEX_G_CED_BUFFER);

rt::forward!(MicrotaskQueue as RegisteredIndex_2: value() -> &'static rt::Global<atomic<u16, AtomicBaseTrue<u16>>> = &REGISTERED_INDEX_MICROTASK_QUEUE);

rt::forward!(V8Console as RegisteredIndex_2: value() -> &'static rt::Global<atomic<u16, AtomicBaseTrue<u16>>> = &REGISTERED_INDEX_V8_CONSOLE);

rt::forward!(CommandLineAPIScopeData as RegisteredIndex: value() -> &'static rt::Global<atomic<u16, AtomicBaseTrue<u16>>> = &REGISTERED_INDEX_COMMAND_LINE_API_SCOPE_DATA);

rt::forward!(CppGCManagedWrapper as RegisteredIndex_2: value() -> &'static rt::Global<atomic<u16, AtomicBaseTrue<u16>>> = &REGISTERED_INDEX_CPP_GC_MANAGED_WRAPPER);

rt::forward!(ExternalStringResourceWrapper as RegisteredIndex_2: value() -> &'static rt::Global<atomic<u16, AtomicBaseTrue<u16>>> = &REGISTERED_INDEX_EXTERNAL_STRING_RESOURCE_WRAPPER);

rt::forward!(WasmMemoryMapDescriptor as RegisteredIndex_2: value() -> &'static rt::Global<atomic<u16, AtomicBaseTrue<u16>>> = &REGISTERED_INDEX_WASM_MEMORY_MAP_DESCRIPTOR);

rt::forward!(CommandLineAPIData as RegisteredIndex: value() -> &'static rt::Global<atomic<u16, AtomicBaseTrue<u16>>> = &REGISTERED_INDEX_COMMAND_LINE_API_DATA);
