// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From include/cppgc/internal/finalizer-trait.h
// What libv8.so has in another form than include/cppgc/internal/finalizer_trait.rs, or alone.

use super::*;
use crate::src::inspector::v8_inspector_impl::ChannelWrapperVtable;

impl FinalizerTraitImplDestructor<ChannelWrapper> {
    #[inline]
    pub unsafe fn call_channel_wrapper(obj: *mut rt::c_void) {
        ((**(obj as *const *const ChannelWrapperVtable)).destroy)(obj as *mut ChannelWrapper);
    }
}

impl<T: Copy> FinalizerTraitImpl<T> {
    #[inline]
    pub unsafe fn finalize<U: Copy>(obj: *mut rt::c_void)
    where
        U: Call,
    {
        <U as Call>::call(obj);
    }
}

impl FinalizerTraitImpl<ChannelWrapper> {
    #[inline]
    pub unsafe fn finalize_channel_wrapper(obj: *mut rt::c_void) {
        FinalizerTraitImplDestructor::<ChannelWrapper>::call_channel_wrapper(obj);
    }
}

impl<T: Copy> Call for FinalizerTraitImplCustom<T>
where
    T: FinalizeGarbageCollectedObject,
{
    #[inline(always)]
    unsafe fn call(obj: *mut rt::c_void) { FinalizerTraitImplCustom::<T>::call(obj) }
}

impl<T: Copy> Call for FinalizerTraitImplDestructor<T>
where
    T: DynDestroy,
{
    #[inline(always)]
    unsafe fn call(obj: *mut rt::c_void) { FinalizerTraitImplDestructor::<T>::call(obj) }
}

pub trait Call: Sized {
    unsafe fn call(obj: *mut rt::c_void);
}

impl<T: Copy> FinalizerTrait<T> {
    #[inline]
    pub unsafe fn finalize_console_impl(obj: *mut rt::c_void)
    where
        T: DynDestroy,
    {
        FinalizerTraitImpl::<T>::finalize::<FinalizerTraitImplDestructor<T>>(obj);
    }

    #[inline]
    pub unsafe fn finalize_g_ced_with_weak_member(obj: *mut rt::c_void) {}

    #[inline]
    pub unsafe fn finalize_type_with_custom_finalization_method(obj: *mut rt::c_void)
    where
        T: FinalizeGarbageCollectedObject,
    {
        FinalizerTraitImpl::<T>::finalize::<FinalizerTraitImplCustom<T>>(obj);
    }
}

impl FinalizerTrait<CppGCManagedWrapper> {
    pub unsafe extern "C" fn finalize_c_cpp_gc_managed_wrapper(p0: *mut rt::c_void) { Self::finalize_console_impl(p0) }
}

impl FinalizerTrait<ExternalStringResourceWrapper> {
    pub unsafe extern "C" fn finalize_c_external_string_resource_wrapper(p0: *mut rt::c_void) {
        Self::finalize_console_impl(p0)
    }
}

impl FinalizerTrait<MicrotaskQueue> {
    pub unsafe extern "C" fn finalize_c_microtask_queue(p0: *mut rt::c_void) { Self::finalize_console_impl(p0) }
}

impl FinalizerTrait<WasmMemoryMapDescriptor> {
    pub unsafe extern "C" fn finalize_c_wasm_memory_map_descriptor(p0: *mut rt::c_void) {
        Self::finalize_console_impl(p0)
    }
}

impl FinalizerTrait<ChannelWrapper> {
    #[inline]
    pub unsafe fn finalize_channel_wrapper(obj: *mut rt::c_void) {
        FinalizerTraitImpl::<ChannelWrapper>::finalize_channel_wrapper(obj);
    }

    pub unsafe extern "C" fn finalize_c_channel_wrapper(p0: *mut rt::c_void) { Self::finalize_channel_wrapper(p0) }
}

impl FinalizerTrait<TaskInfo> {
    pub unsafe extern "C" fn finalize_c_task_info(p0: *mut rt::c_void) { Self::finalize_console_impl(p0) }
}

impl FinalizerTrait<V8Console> {
    pub unsafe extern "C" fn finalize_c_v8_console(p0: *mut rt::c_void) { Self::finalize_g_ced_with_weak_member(p0) }
}

/// The callback used to finalize an object of type T.
pub static FINALIZER_TRAIT_CALLBACK_CPP_GC_MANAGED_WRAPPER: rt::Const<Option<unsafe extern "C" fn(*mut rt::c_void)>> =
    rt::Const::new(Some(FinalizerTrait::<CppGCManagedWrapper>::finalize_c_cpp_gc_managed_wrapper));

pub static FINALIZER_TRAIT_CALLBACK_EXTERNAL_STRING_RESOURCE_WRAPPER: rt::Const<
    Option<unsafe extern "C" fn(*mut rt::c_void)>,
> = rt::Const::new(Some(FinalizerTrait::<ExternalStringResourceWrapper>::finalize_c_external_string_resource_wrapper));

pub static FINALIZER_TRAIT_CALLBACK_MICROTASK_QUEUE: rt::Const<Option<unsafe extern "C" fn(*mut rt::c_void)>> =
    rt::Const::new(Some(FinalizerTrait::<MicrotaskQueue>::finalize_c_microtask_queue));

pub static FINALIZER_TRAIT_CALLBACK_WASM_MEMORY_MAP_DESCRIPTOR: rt::Const<
    Option<unsafe extern "C" fn(*mut rt::c_void)>,
> = rt::Const::new(Some(FinalizerTrait::<WasmMemoryMapDescriptor>::finalize_c_wasm_memory_map_descriptor));

pub static FINALIZER_TRAIT_CALLBACK_CHANNEL_WRAPPER: rt::Const<Option<unsafe extern "C" fn(*mut rt::c_void)>> =
    rt::Const::new(Some(FinalizerTrait::<ChannelWrapper>::finalize_c_channel_wrapper));

pub static FINALIZER_TRAIT_CALLBACK_TASK_INFO: rt::Const<Option<unsafe extern "C" fn(*mut rt::c_void)>> =
    rt::Const::new(Some(FinalizerTrait::<TaskInfo>::finalize_c_task_info));

pub static FINALIZER_TRAIT_CALLBACK_V8_CONSOLE: rt::Const<Option<unsafe extern "C" fn(*mut rt::c_void)>> =
    rt::Const::new(Some(FinalizerTrait::<V8Console>::finalize_c_v8_console));
