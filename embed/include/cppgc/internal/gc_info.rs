// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From include/cppgc/internal/gc-info.h
// What libv8.so has in another form than include/cppgc/internal/gc_info.rs, or alone.

use super::*;
use crate::imports::HIDDEN_NAME;
use crate::include::cppgc::allocation::{Index, Index_2};
use crate::include::cppgc::internal::finalizer_trait::{
    FINALIZER_TRAIT_CALLBACK_CHANNEL_WRAPPER, FINALIZER_TRAIT_CALLBACK_CPP_GC_MANAGED_WRAPPER,
    FINALIZER_TRAIT_CALLBACK_EXTERNAL_STRING_RESOURCE_WRAPPER, FINALIZER_TRAIT_CALLBACK_MICROTASK_QUEUE,
    FINALIZER_TRAIT_CALLBACK_TASK_INFO, FINALIZER_TRAIT_CALLBACK_V8_CONSOLE,
    FINALIZER_TRAIT_CALLBACK_WASM_MEMORY_MAP_DESCRIPTOR,
};
use crate::include::cppgc::internal::name_trait::HeapObjectNameForUnnamedObject;
use crate::lib::atomic::{AtomicBaseTrue, MEMORY_ORDER_ACQUIRE, __atomic_base, atomic};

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
    pub unsafe fn ensure_index_g_ced_buffer(registered_index: *mut atomic<u16, AtomicBaseTrue<u16>>) -> u16 {
        EnsureGCInfoIndexTraitDispatch::<GCedBuffer>::call_g_ced_buffer(
            &mut EnsureGCInfoIndexTraitDispatch::<GCedBuffer> { _empty: 0, _of: PhantomData },
            registered_index,
        )
    }

    #[inline(always)]
    pub unsafe fn ensure_index_cpp_gc_managed_wrapper(registered_index: *mut atomic<u16, AtomicBaseTrue<u16>>) -> u16 {
        EnsureGCInfoIndexTraitDispatchTrue::<CppGCManagedWrapper>::call_cpp_gc_managed_wrapper(
            &mut EnsureGCInfoIndexTraitDispatchTrue::<CppGCManagedWrapper> { _empty: 0, _of: PhantomData },
            registered_index,
        )
    }

    #[inline(always)]
    pub unsafe fn ensure_index_embedder_data_slot_wrapper(
        registered_index: *mut atomic<u16, AtomicBaseTrue<u16>>,
    ) -> u16 {
        EnsureGCInfoIndexTraitDispatch::<EmbedderDataSlotWrapper>::call_embedder_data_slot_wrapper(
            &mut EnsureGCInfoIndexTraitDispatch::<EmbedderDataSlotWrapper> { _empty: 0, _of: PhantomData },
            registered_index,
        )
    }

    #[inline(always)]
    pub unsafe fn ensure_index_external_string_resource_wrapper(
        registered_index: *mut atomic<u16, AtomicBaseTrue<u16>>,
    ) -> u16 {
        EnsureGCInfoIndexTraitDispatchTrue::<ExternalStringResourceWrapper>::call_external_string_resource_wrapper(
            &mut EnsureGCInfoIndexTraitDispatchTrue::<ExternalStringResourceWrapper> { _empty: 0, _of: PhantomData },
            registered_index,
        )
    }

    #[inline(always)]
    pub unsafe fn ensure_index_microtask_queue(registered_index: *mut atomic<u16, AtomicBaseTrue<u16>>) -> u16 {
        EnsureGCInfoIndexTraitDispatchTrue::<MicrotaskQueue>::call_microtask_queue(
            &mut EnsureGCInfoIndexTraitDispatchTrue::<MicrotaskQueue> { _empty: 0, _of: PhantomData },
            registered_index,
        )
    }

    #[inline(always)]
    pub unsafe fn ensure_index_wasm_memory_map_descriptor(
        registered_index: *mut atomic<u16, AtomicBaseTrue<u16>>,
    ) -> u16 {
        EnsureGCInfoIndexTraitDispatchTrue::<WasmMemoryMapDescriptor>::call_wasm_memory_map_descriptor(
            &mut EnsureGCInfoIndexTraitDispatchTrue::<WasmMemoryMapDescriptor> { _empty: 0, _of: PhantomData },
            registered_index,
        )
    }

    #[inline(always)]
    pub unsafe fn ensure_index_channel_wrapper(registered_index: *mut atomic<u16, AtomicBaseTrue<u16>>) -> u16 {
        EnsureGCInfoIndexTraitDispatchTrue::<ChannelWrapper>::call_channel_wrapper(
            &mut EnsureGCInfoIndexTraitDispatchTrue::<ChannelWrapper> { _empty: 0, _of: PhantomData },
            registered_index,
        )
    }

    #[inline(always)]
    pub unsafe fn ensure_index_task_info(registered_index: *mut atomic<u16, AtomicBaseTrue<u16>>) -> u16 {
        EnsureGCInfoIndexTraitDispatchTrue::<TaskInfo>::call_task_info(
            &mut EnsureGCInfoIndexTraitDispatchTrue::<TaskInfo> { _empty: 0, _of: PhantomData },
            registered_index,
        )
    }

    #[inline(always)]
    pub unsafe fn ensure_index_command_line_api_data(registered_index: *mut atomic<u16, AtomicBaseTrue<u16>>) -> u16 {
        EnsureGCInfoIndexTraitDispatch::<CommandLineAPIData>::call_command_line_api_data(
            &mut EnsureGCInfoIndexTraitDispatch::<CommandLineAPIData> { _empty: 0, _of: PhantomData },
            registered_index,
        )
    }

    #[inline(always)]
    pub unsafe fn ensure_index_command_line_api_scope_data(
        registered_index: *mut atomic<u16, AtomicBaseTrue<u16>>,
    ) -> u16 {
        EnsureGCInfoIndexTraitDispatch::<CommandLineAPIScopeData>::call_command_line_api_scope_data(
            &mut EnsureGCInfoIndexTraitDispatch::<CommandLineAPIScopeData> { _empty: 0, _of: PhantomData },
            registered_index,
        )
    }

    #[inline(always)]
    pub unsafe fn ensure_index_v8_console(registered_index: *mut atomic<u16, AtomicBaseTrue<u16>>) -> u16 {
        EnsureGCInfoIndexTraitDispatchTrue::<V8Console>::call_v8_console(
            &mut EnsureGCInfoIndexTraitDispatchTrue::<V8Console> { _empty: 0, _of: PhantomData },
            registered_index,
        )
    }
}

/// ------------------------------------------------------- //
/// DISPATCH(has_finalizer, has_non_hidden_name, function)  //
/// ------------------------------------------------------- //
#[repr(C)]
#[derive(Clone, Copy)]
pub struct EnsureGCInfoIndexTraitDispatchTrue<T> {
    pub _empty: u8,
    pub _of: PhantomData<T>,
}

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
    pub _of: PhantomData<T>,
}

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

impl GCInfoTrait<GCedBuffer> {
    #[inline(always)]
    pub unsafe fn index() -> u16 {
        let mut index =
            __atomic_base::load(&raw const (*REGISTERED_INDEX_G_CED_BUFFER.p()).base.base, MEMORY_ORDER_ACQUIRE);
        if index == 0 {
            index = EnsureGCInfoIndexTrait::ensure_index_g_ced_buffer(REGISTERED_INDEX_G_CED_BUFFER.p());
        }
        index
    }
}

impl GCInfoTrait<CppGCManagedWrapper> {
    #[inline(always)]
    pub unsafe fn index() -> u16 {
        let mut index = __atomic_base::load(
            &raw const (*REGISTERED_INDEX_CPP_GC_MANAGED_WRAPPER.p()).base.base,
            MEMORY_ORDER_ACQUIRE,
        );
        if index == 0 {
            index = EnsureGCInfoIndexTrait::ensure_index_cpp_gc_managed_wrapper(
                REGISTERED_INDEX_CPP_GC_MANAGED_WRAPPER.p(),
            );
        }
        index
    }
}

impl GCInfoTrait<EmbedderDataSlotWrapper> {
    #[inline(always)]
    pub unsafe fn index() -> u16 {
        let mut index = __atomic_base::load(
            &raw const (*REGISTERED_INDEX_EMBEDDER_DATA_SLOT_WRAPPER.p()).base.base,
            MEMORY_ORDER_ACQUIRE,
        );
        if index == 0 {
            index = EnsureGCInfoIndexTrait::ensure_index_embedder_data_slot_wrapper(
                REGISTERED_INDEX_EMBEDDER_DATA_SLOT_WRAPPER.p(),
            );
        }
        index
    }
}

impl GCInfoTrait<ExternalStringResourceWrapper> {
    #[inline(always)]
    pub unsafe fn index() -> u16 {
        let mut index = __atomic_base::load(
            &raw const (*REGISTERED_INDEX_EXTERNAL_STRING_RESOURCE_WRAPPER.p()).base.base,
            MEMORY_ORDER_ACQUIRE,
        );
        if index == 0 {
            index = EnsureGCInfoIndexTrait::ensure_index_external_string_resource_wrapper(
                REGISTERED_INDEX_EXTERNAL_STRING_RESOURCE_WRAPPER.p(),
            );
        }
        index
    }
}

impl GCInfoTrait<MicrotaskQueue> {
    #[inline(always)]
    pub unsafe fn index() -> u16 {
        let mut index =
            __atomic_base::load(&raw const (*REGISTERED_INDEX_MICROTASK_QUEUE.p()).base.base, MEMORY_ORDER_ACQUIRE);
        if index == 0 {
            index = EnsureGCInfoIndexTrait::ensure_index_microtask_queue(REGISTERED_INDEX_MICROTASK_QUEUE.p());
        }
        index
    }
}

impl GCInfoTrait<WasmMemoryMapDescriptor> {
    #[inline(always)]
    pub unsafe fn index() -> u16 {
        let mut index = __atomic_base::load(
            &raw const (*REGISTERED_INDEX_WASM_MEMORY_MAP_DESCRIPTOR.p()).base.base,
            MEMORY_ORDER_ACQUIRE,
        );
        if index == 0 {
            index = EnsureGCInfoIndexTrait::ensure_index_wasm_memory_map_descriptor(
                REGISTERED_INDEX_WASM_MEMORY_MAP_DESCRIPTOR.p(),
            );
        }
        index
    }
}

impl GCInfoTrait<ChannelWrapper> {
    #[inline(always)]
    pub unsafe fn index() -> u16 {
        let mut index =
            __atomic_base::load(&raw const (*REGISTERED_INDEX_CHANNEL_WRAPPER.p()).base.base, MEMORY_ORDER_ACQUIRE);
        if index == 0 {
            index = EnsureGCInfoIndexTrait::ensure_index_channel_wrapper(REGISTERED_INDEX_CHANNEL_WRAPPER.p());
        }
        index
    }
}

impl GCInfoTrait<TaskInfo> {
    #[inline(always)]
    pub unsafe fn index() -> u16 {
        let mut index =
            __atomic_base::load(&raw const (*REGISTERED_INDEX_TASK_INFO.p()).base.base, MEMORY_ORDER_ACQUIRE);
        if index == 0 {
            index = EnsureGCInfoIndexTrait::ensure_index_task_info(REGISTERED_INDEX_TASK_INFO.p());
        }
        index
    }
}

impl GCInfoTrait<CommandLineAPIData> {
    #[inline(always)]
    pub unsafe fn index() -> u16 {
        let mut index = __atomic_base::load(
            &raw const (*REGISTERED_INDEX_COMMAND_LINE_API_DATA.p()).base.base,
            MEMORY_ORDER_ACQUIRE,
        );
        if index == 0 {
            index =
                EnsureGCInfoIndexTrait::ensure_index_command_line_api_data(REGISTERED_INDEX_COMMAND_LINE_API_DATA.p());
        }
        index
    }
}

impl GCInfoTrait<CommandLineAPIScopeData> {
    #[inline(always)]
    pub unsafe fn index() -> u16 {
        let mut index = __atomic_base::load(
            &raw const (*REGISTERED_INDEX_COMMAND_LINE_API_SCOPE_DATA.p()).base.base,
            MEMORY_ORDER_ACQUIRE,
        );
        if index == 0 {
            index = EnsureGCInfoIndexTrait::ensure_index_command_line_api_scope_data(
                REGISTERED_INDEX_COMMAND_LINE_API_SCOPE_DATA.p(),
            );
        }
        index
    }
}

impl GCInfoTrait<V8Console> {
    #[inline(always)]
    pub unsafe fn index() -> u16 {
        let mut index =
            __atomic_base::load(&raw const (*REGISTERED_INDEX_V8_CONSOLE.p()).base.base, MEMORY_ORDER_ACQUIRE);
        if index == 0 {
            index = EnsureGCInfoIndexTrait::ensure_index_v8_console(REGISTERED_INDEX_V8_CONSOLE.p());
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

rt::forward!(GCInfoTrait<GCedBuffer> as Index: index() -> u16 = Self::index);

rt::forward!(GCInfoTrait<CppGCManagedWrapper> as Index: index() -> u16 = Self::index);

rt::forward!(GCInfoTrait<EmbedderDataSlotWrapper> as Index: index() -> u16 = Self::index);

rt::forward!(GCInfoTrait<ExternalStringResourceWrapper> as Index: index() -> u16 = Self::index);

rt::forward!(GCInfoTrait<MicrotaskQueue> as Index: index() -> u16 = Self::index);

rt::forward!(GCInfoTrait<WasmMemoryMapDescriptor> as Index: index() -> u16 = Self::index);

rt::forward!(GCInfoTrait<ChannelWrapper> as Index: index() -> u16 = Self::index);

rt::forward!(GCInfoTrait<TaskInfo> as Index: index() -> u16 = Self::index);

rt::forward!(GCInfoTrait<CommandLineAPIData> as Index: index() -> u16 = Self::index);

rt::forward!(GCInfoTrait<CommandLineAPIScopeData> as Index: index() -> u16 = Self::index);

rt::forward!(GCInfoTrait<V8Console> as Index_2: index() -> u16 = Self::index);
