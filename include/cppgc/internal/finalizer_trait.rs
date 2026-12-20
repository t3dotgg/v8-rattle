// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From include/cppgc/internal/finalizer-trait.h

use crate::src::execution::microtask_queue::MicrotaskQueue;
use crate::src::inspector::v8_console::{TaskInfo, V8Console};
use crate::src::inspector::v8_inspector_impl::ChannelWrapper;
use crate::src::objects::managed::CppGCManagedWrapper;
use crate::src::objects::string::ExternalStringResourceWrapper;
use crate::src::wasm::wasm_memory_map_descriptor::WasmMemoryMapDescriptor;
#[cfg(feature = "unittests")]
use crate::test_::unittests::copies::include::cppgc::internal::finalizer_trait::{
    FINALIZER_TRAIT_CALLBACK_TYPE_WITH_CUSTOM_FINALIZATION_METHOD,
    FINALIZER_TRAIT_CALLBACK_TYPE_WITH_CUSTOM_FINALIZATION_METHOD_AT_BASE,
    FINALIZER_TRAIT_CALLBACK_TYPE_WITH_DESTRUCTOR, FINALIZER_TRAIT_CALLBACK_TYPE_WITH_VIRTUAL_DESTRUCTOR_BASE,
};
#[cfg(feature = "unittests")]
use crate::test_::unittests::heap::cppgc::finalizer_trait_unittest::{
    Callback, TypeWithCustomFinalizationMethod, TypeWithCustomFinalizationMethodAtBase, TypeWithDestructor,
    TypeWithVirtualDestructorBase,
};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FinalizerTraitImpl<T> {
    pub _empty: u8,
    pub _of: std::marker::PhantomData<T>,
}

/// Dispatch to custom FinalizeGarbageCollectedObject().
#[repr(C)]
#[derive(Clone, Copy)]
pub struct FinalizerTraitImplCustom<T> {
    pub _empty: u8,
    pub _of: std::marker::PhantomData<T>,
}

impl<T: Copy> FinalizerTraitImplCustom<T> {
    #[inline]
    pub unsafe fn call(obj: *mut rt::c_void)
    where
        T: FinalizeGarbageCollectedObject,
    {
        <T as FinalizeGarbageCollectedObject>::finalize_garbage_collected_object(obj as *mut T);
    }
}

/// Dispatch to regular destructor.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct FinalizerTraitImplDestructor<T> {
    pub _empty: u8,
    pub _of: std::marker::PhantomData<T>,
}

impl<T: Copy> FinalizerTraitImplDestructor<T> {
    #[inline]
    pub unsafe fn call(obj: *mut rt::c_void)
    where
        T: DynDestroy,
    {
        <T as DynDestroy>::dyn_destroy(obj as *mut T);
    }
}

#[cfg(not(feature = "libv8.so"))]
impl<T: Copy> FinalizerTraitImpl<T> {
    #[inline]
    pub unsafe fn finalize(obj: *mut rt::c_void)
    where
        T: DynDestroy,
    {
        FinalizerTraitImplDestructor::<T>::call(obj);
    }

    #[inline]
    pub unsafe fn finalize_2(obj: *mut rt::c_void)
    where
        T: FinalizeGarbageCollectedObject,
    {
        FinalizerTraitImplCustom::<T>::call(obj);
    }
}

pub trait FinalizeGarbageCollectedObject: Sized {
    unsafe fn finalize_garbage_collected_object(this: *mut Self);
}

pub trait DynDestroy: Sized {
    unsafe fn dyn_destroy(this: *mut Self);
}

/// The FinalizerTrait is used to determine if a type requires finalization and
/// what finalization means.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct FinalizerTrait<T> {
    pub _empty: u8,
    pub _of: std::marker::PhantomData<T>,
}

#[cfg(not(feature = "libv8.so"))]
impl FinalizerTrait<CppGCManagedWrapper> {
    #[inline]
    pub unsafe fn finalize_cpp_gc_managed_wrapper(obj: *mut rt::c_void) {
        FinalizerTraitImpl::<CppGCManagedWrapper>::finalize(obj);
    }
}

#[cfg(not(feature = "libv8.so"))]
impl FinalizerTrait<ExternalStringResourceWrapper> {
    #[inline]
    pub unsafe fn finalize_external_string_resource_wrapper(obj: *mut rt::c_void) {
        FinalizerTraitImpl::<ExternalStringResourceWrapper>::finalize(obj);
    }
}

#[cfg(not(feature = "libv8.so"))]
impl FinalizerTrait<MicrotaskQueue> {
    #[inline]
    pub unsafe fn finalize_microtask_queue(obj: *mut rt::c_void) {
        FinalizerTraitImpl::<MicrotaskQueue>::finalize(obj);
    }
}

#[cfg(not(feature = "libv8.so"))]
impl FinalizerTrait<WasmMemoryMapDescriptor> {
    #[inline]
    pub unsafe fn finalize_wasm_memory_map_descriptor(obj: *mut rt::c_void) {
        FinalizerTraitImpl::<WasmMemoryMapDescriptor>::finalize(obj);
    }
}

#[cfg(not(feature = "libv8.so"))]
impl FinalizerTrait<ChannelWrapper> {
    #[inline]
    pub unsafe fn finalize_channel_wrapper(obj: *mut rt::c_void) {
        FinalizerTraitImpl::<ChannelWrapper>::finalize(obj);
    }
}

#[cfg(not(feature = "libv8.so"))]
impl FinalizerTrait<TaskInfo> {
    #[inline]
    pub unsafe fn finalize_task_info(obj: *mut rt::c_void) { FinalizerTraitImpl::<TaskInfo>::finalize(obj); }
}

#[cfg(not(feature = "libv8.so"))]
impl FinalizerTrait<V8Console> {
    #[inline]
    pub unsafe fn finalize_v8_console(obj: *mut rt::c_void) {}
}

#[cfg(feature = "unittests")]
rt::forward!(FinalizerTrait<TypeWithCustomFinalizationMethod> as Callback: value() -> &'static rt::Const<Option<unsafe fn(*mut rt::c_void)>> = &FINALIZER_TRAIT_CALLBACK_TYPE_WITH_CUSTOM_FINALIZATION_METHOD);
#[cfg(feature = "unittests")]
rt::forward!(FinalizerTrait<TypeWithCustomFinalizationMethodAtBase> as Callback: value() -> &'static rt::Const<Option<unsafe fn(*mut rt::c_void)>> = &FINALIZER_TRAIT_CALLBACK_TYPE_WITH_CUSTOM_FINALIZATION_METHOD_AT_BASE);
#[cfg(feature = "unittests")]
rt::forward!(FinalizerTrait<TypeWithDestructor> as Callback: value() -> &'static rt::Const<Option<unsafe fn(*mut rt::c_void)>> = &FINALIZER_TRAIT_CALLBACK_TYPE_WITH_DESTRUCTOR);
#[cfg(feature = "unittests")]
rt::forward!(FinalizerTrait<TypeWithVirtualDestructorBase> as Callback: value() -> &'static rt::Const<Option<unsafe fn(*mut rt::c_void)>> = &FINALIZER_TRAIT_CALLBACK_TYPE_WITH_VIRTUAL_DESTRUCTOR_BASE);

#[cfg(feature = "libv8.so")]
#[path = "../../../embed/include/cppgc/internal/finalizer_trait.rs"]
mod of_library;
#[cfg(feature = "libv8.so")]
pub use of_library::*;
