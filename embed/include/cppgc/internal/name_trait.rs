// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From include/cppgc/internal/name-trait.h
// What libv8.so has in another form than include/cppgc/internal/name_trait.rs, or alone.

use super::*;
use crate::include::cppgc::name_provider::NameProviderVtable;

pub unsafe fn get_typename_10<T: Copy>() -> *const i8
where
    T: Buffer_15_2,
{
    // NameBuffer is an indirection that is needed to make sure that only a
    // substring of __PRETTY_FUNCTION__ gets materialized in the binary.
    &raw const (*<T as Buffer_15_2>::value().p()).name as *const i8
}

pub unsafe fn get_typename_18<T: Copy>() -> *const i8
where
    T: Buffer_23_2,
{
    // NameBuffer is an indirection that is needed to make sure that only a
    // substring of __PRETTY_FUNCTION__ gets materialized in the binary.
    &raw const (*<T as Buffer_23_2>::value().p()).name as *const i8
}

pub trait Buffer_15_2: Sized {
    unsafe fn value() -> &'static rt::Const<NameBuffer<65, 66>>;
}

pub trait Buffer_23_2: Sized {
    unsafe fn value() -> &'static rt::Const<NameBuffer<72, 73>>;
}

impl<T: Copy> NameTrait<T> {
    #[inline]
    pub unsafe fn get_name_void(
        obj: *const rt::c_void,
        name_retrieval_mode: HeapObjectNameForUnnamedObject,
    ) -> HeapObjectName
    where
        Self: GetNameFor,
    {
        <Self as GetNameFor>::get_name_for(obj as *const NameProvider, name_retrieval_mode)
    }

    #[inline]
    pub unsafe fn get_name_void_12(
        obj: *const rt::c_void,
        name_retrieval_mode: HeapObjectNameForUnnamedObject,
    ) -> HeapObjectName
    where
        T: Buffer_15_2,
    {
        Self::get_name_for_void_void_10(obj, name_retrieval_mode)
    }

    #[inline]
    pub unsafe fn get_name_void_19(
        obj: *const rt::c_void,
        name_retrieval_mode: HeapObjectNameForUnnamedObject,
    ) -> HeapObjectName
    where
        T: Buffer_23_2,
    {
        Self::get_name_for_void_void_18(obj, name_retrieval_mode)
    }

    #[inline]
    pub unsafe fn get_name_for_void_void_10(
        p1: *const rt::c_void,
        name_retrieval_mode: HeapObjectNameForUnnamedObject,
    ) -> HeapObjectName
    where
        T: Buffer_15_2,
    {
        if matches!(name_retrieval_mode, HeapObjectNameForUnnamedObject::UseHiddenName) {
            return HeapObjectName { value: HIDDEN_NAME.p() as *const i8, name_was_hidden: true };
        }
        HeapObjectName { value: get_typename_10::<T>(), name_was_hidden: false }
    }

    #[inline]
    pub unsafe fn get_name_for_void_void_18(
        p1: *const rt::c_void,
        name_retrieval_mode: HeapObjectNameForUnnamedObject,
    ) -> HeapObjectName
    where
        T: Buffer_23_2,
    {
        if matches!(name_retrieval_mode, HeapObjectNameForUnnamedObject::UseHiddenName) {
            return HeapObjectName { value: HIDDEN_NAME.p() as *const i8, name_was_hidden: true };
        }
        HeapObjectName { value: get_typename_18::<T>(), name_was_hidden: false }
    }
}

impl NameTrait<GCedBuffer> {
    pub unsafe extern "C" fn get_name_c_g_ced_buffer(p0: *const rt::c_void, p1: u8) -> HeapObjectName {
        Self::get_name_void_6(p0, HeapObjectNameForUnnamedObject::from_raw(p1))
    }
}

impl NameTrait<CppGCManagedWrapper> {
    pub unsafe extern "C" fn get_name_c_cpp_gc_managed_wrapper(p0: *const rt::c_void, p1: u8) -> HeapObjectName {
        Self::get_name_cpp_gc_managed_wrapper(p0, HeapObjectNameForUnnamedObject::from_raw(p1))
    }
}

impl NameTrait<EmbedderDataSlotWrapper> {
    pub unsafe extern "C" fn get_name_c_embedder_data_slot_wrapper(p0: *const rt::c_void, p1: u8) -> HeapObjectName {
        Self::get_name_embedder_data_slot_wrapper(p0, HeapObjectNameForUnnamedObject::from_raw(p1))
    }
}

impl NameTrait<ExternalStringResourceWrapper> {
    pub unsafe extern "C" fn get_name_c_external_string_resource_wrapper(
        p0: *const rt::c_void,
        p1: u8,
    ) -> HeapObjectName {
        Self::get_name_void_20(p0, HeapObjectNameForUnnamedObject::from_raw(p1))
    }
}

impl NameTrait<MicrotaskQueue> {
    pub unsafe extern "C" fn get_name_c_microtask_queue(p0: *const rt::c_void, p1: u8) -> HeapObjectName {
        Self::get_name_void(p0, HeapObjectNameForUnnamedObject::from_raw(p1))
    }

    #[inline]
    pub unsafe fn get_name_for(
        name_provider: *const NameProvider,
        p2: HeapObjectNameForUnnamedObject,
    ) -> HeapObjectName {
        // Objects inheriting from `NameProvider` are not considered unnamed as
        // users already provided a name for them.
        HeapObjectName {
            value: ((**(name_provider as *const *const NameProviderVtable)).get_human_readable_name)(name_provider),
            name_was_hidden: false,
        }
    }
}

impl NameTrait<WasmMemoryMapDescriptor> {
    pub unsafe extern "C" fn get_name_c_wasm_memory_map_descriptor(p0: *const rt::c_void, p1: u8) -> HeapObjectName {
        Self::get_name_void(p0, HeapObjectNameForUnnamedObject::from_raw(p1))
    }

    #[inline]
    pub unsafe fn get_name_for(
        name_provider: *const NameProvider,
        p2: HeapObjectNameForUnnamedObject,
    ) -> HeapObjectName {
        // Objects inheriting from `NameProvider` are not considered unnamed as
        // users already provided a name for them.
        HeapObjectName {
            value: ((**(name_provider as *const *const NameProviderVtable)).get_human_readable_name)(name_provider),
            name_was_hidden: false,
        }
    }
}

impl NameTrait<ChannelWrapper> {
    pub unsafe extern "C" fn get_name_c_channel_wrapper(p0: *const rt::c_void, p1: u8) -> HeapObjectName {
        Self::get_name_void_2(p0, HeapObjectNameForUnnamedObject::from_raw(p1))
    }
}

impl NameTrait<TaskInfo> {
    pub unsafe extern "C" fn get_name_c_task_info(p0: *const rt::c_void, p1: u8) -> HeapObjectName {
        Self::get_name_void(p0, HeapObjectNameForUnnamedObject::from_raw(p1))
    }

    #[inline]
    pub unsafe fn get_name_for(
        name_provider: *const NameProvider,
        p2: HeapObjectNameForUnnamedObject,
    ) -> HeapObjectName {
        // Objects inheriting from `NameProvider` are not considered unnamed as
        // users already provided a name for them.
        HeapObjectName {
            value: ((**(name_provider as *const *const NameProviderVtable)).get_human_readable_name)(name_provider),
            name_was_hidden: false,
        }
    }
}

impl NameTrait<CommandLineAPIData> {
    pub unsafe extern "C" fn get_name_c_command_line_api_data(p0: *const rt::c_void, p1: u8) -> HeapObjectName {
        Self::get_name_void_20(p0, HeapObjectNameForUnnamedObject::from_raw(p1))
    }
}

impl NameTrait<CommandLineAPIScopeData> {
    pub unsafe extern "C" fn get_name_c_command_line_api_scope_data(p0: *const rt::c_void, p1: u8) -> HeapObjectName {
        Self::get_name_void_15(p0, HeapObjectNameForUnnamedObject::from_raw(p1))
    }
}

impl NameTrait<V8Console> {
    pub unsafe extern "C" fn get_name_c_v8_console(p0: *const rt::c_void, p1: u8) -> HeapObjectName {
        Self::get_name_v8_console(p0, HeapObjectNameForUnnamedObject::from_raw(p1))
    }
}

pub trait GetNameFor: Sized {
    unsafe fn get_name_for(name_provider: *const NameProvider, p2: HeapObjectNameForUnnamedObject) -> HeapObjectName;
}

rt::forward!(NameTrait<MicrotaskQueue> as GetNameFor: get_name_for(name_provider: *const NameProvider, p2: HeapObjectNameForUnnamedObject) -> HeapObjectName = NameTrait::<MicrotaskQueue>::get_name_for);

rt::forward!(NameTrait<WasmMemoryMapDescriptor> as GetNameFor: get_name_for(name_provider: *const NameProvider, p2: HeapObjectNameForUnnamedObject) -> HeapObjectName = NameTrait::<WasmMemoryMapDescriptor>::get_name_for);

rt::forward!(NameTrait<TaskInfo> as GetNameFor: get_name_for(name_provider: *const NameProvider, p2: HeapObjectNameForUnnamedObject) -> HeapObjectName = NameTrait::<TaskInfo>::get_name_for);
