// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From include/cppgc/internal/finalizer-trait.h

use crate::samples::cppgc::hello_world::Destroy;
use crate::src::execution::microtask_queue::MicrotaskQueue;
use crate::src::inspector::v8_console::{TaskInfo, TaskInfoVtable, V8Console};
use crate::src::inspector::v8_inspector_impl::{ChannelWrapper, ChannelWrapperVtable};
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
use crate::test_::unittests::heap::cppgc::concurrent_sweeper_unittest::{Finalizable, Finalizable_2};
#[cfg(feature = "unittests")]
use crate::test_::unittests::heap::cppgc::finalizer_trait_unittest::{
    FinalizeGarbageCollectedObject, TypeWithCustomFinalizationMethod, TypeWithCustomFinalizationMethodAtBase,
    TypeWithDestructor, TypeWithVirtualDestructorBase,
};
#[cfg(feature = "unittests")]
use crate::test_::unittests::heap::cppgc::minor_gc_unittest::{SimpleGCedVtable, SimpleGCedVtable_2};
#[cfg(feature = "unittests")]
use crate::test_::unittests::heap::cppgc::sweeper_unittest::{GCed, GCed_2};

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
    #[cfg(feature = "unittests")]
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
        T: Destroy,
    {
        <T as Destroy>::destroy(obj as *mut T);
    }
}

#[cfg(feature = "unittests")]
impl<const N: usize> FinalizerTraitImplDestructor<Finalizable<N>> {
    #[inline]
    pub unsafe fn call_void(obj: *mut rt::c_void) {
        ((**(obj as *const *const Finalizable_2<N>)).destroy)(obj as *mut Finalizable<N>);
    }
}

#[cfg(feature = "unittests")]
impl<const N: usize> FinalizerTraitImplDestructor<GCed<N>> {
    #[inline]
    pub unsafe fn call_void_2(obj: *mut rt::c_void) {
        ((**(obj as *const *const GCed_2<N>)).destroy)(obj as *mut GCed<N>);
    }
}

#[cfg(feature = "unittests")]
impl<const N: usize> FinalizerTraitImplDestructor<SimpleGCedVtable<N>> {
    #[inline]
    pub unsafe fn call_void_3(obj: *mut rt::c_void) {
        ((**(obj as *const *const SimpleGCedVtable_2<N>)).destroy)(obj as *mut SimpleGCedVtable<N>);
    }
}

impl FinalizerTraitImplDestructor<ChannelWrapper> {
    #[inline]
    pub unsafe fn call_channel_wrapper(obj: *mut rt::c_void) {
        ((**(obj as *const *const ChannelWrapperVtable)).destroy)(obj as *mut ChannelWrapper);
    }
}

impl FinalizerTraitImplDestructor<TaskInfo> {
    #[inline]
    pub unsafe fn call_task_info(obj: *mut rt::c_void) {
        ((**(obj as *const *const TaskInfoVtable)).destroy)(obj as *mut TaskInfo);
    }
}

impl<T: Copy> FinalizerTraitImpl<T> {
    #[inline]
    pub unsafe fn finalize(obj: *mut rt::c_void)
    where
        T: Destroy,
    {
        FinalizerTraitImplDestructor::<T>::call(obj);
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn finalize_void_4(obj: *mut rt::c_void)
    where
        T: FinalizeGarbageCollectedObject,
    {
        FinalizerTraitImplCustom::<T>::call(obj);
    }
}

#[cfg(feature = "unittests")]
impl<const N: usize> FinalizerTraitImpl<Finalizable<N>> {
    #[inline]
    pub unsafe fn finalize_void(obj: *mut rt::c_void) {
        FinalizerTraitImplDestructor::<Finalizable<N>>::call_void(obj);
    }
}

#[cfg(feature = "unittests")]
impl<const N: usize> FinalizerTraitImpl<GCed<N>> {
    #[inline]
    pub unsafe fn finalize_void_2(obj: *mut rt::c_void) { FinalizerTraitImplDestructor::<GCed<N>>::call_void_2(obj); }
}

#[cfg(feature = "unittests")]
impl<const N: usize> FinalizerTraitImpl<SimpleGCedVtable<N>> {
    #[inline]
    pub unsafe fn finalize_void_3(obj: *mut rt::c_void) {
        FinalizerTraitImplDestructor::<SimpleGCedVtable<N>>::call_void_3(obj);
    }
}

impl FinalizerTraitImpl<ChannelWrapper> {
    #[inline]
    pub unsafe fn finalize_channel_wrapper(obj: *mut rt::c_void) {
        FinalizerTraitImplDestructor::<ChannelWrapper>::call_channel_wrapper(obj);
    }
}

impl FinalizerTraitImpl<TaskInfo> {
    #[inline]
    pub unsafe fn finalize_task_info(obj: *mut rt::c_void) {
        FinalizerTraitImplDestructor::<TaskInfo>::call_task_info(obj);
    }
}

/// The FinalizerTrait is used to determine if a type requires finalization and
/// what finalization means.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct FinalizerTrait<T> {
    pub _empty: u8,
    pub _of: std::marker::PhantomData<T>,
}

impl FinalizerTrait<CppGCManagedWrapper> {
    #[inline]
    pub unsafe fn finalize_cpp_gc_managed_wrapper(obj: *mut rt::c_void) {
        FinalizerTraitImpl::<CppGCManagedWrapper>::finalize(obj);
    }
}

impl FinalizerTrait<ExternalStringResourceWrapper> {
    #[inline]
    pub unsafe fn finalize_external_string_resource_wrapper(obj: *mut rt::c_void) {
        FinalizerTraitImpl::<ExternalStringResourceWrapper>::finalize(obj);
    }
}

impl FinalizerTrait<MicrotaskQueue> {
    #[inline]
    pub unsafe fn finalize_microtask_queue(obj: *mut rt::c_void) {
        FinalizerTraitImpl::<MicrotaskQueue>::finalize(obj);
    }
}

impl FinalizerTrait<WasmMemoryMapDescriptor> {
    #[inline]
    pub unsafe fn finalize_wasm_memory_map_descriptor(obj: *mut rt::c_void) {
        FinalizerTraitImpl::<WasmMemoryMapDescriptor>::finalize(obj);
    }
}

impl FinalizerTrait<ChannelWrapper> {
    #[inline]
    pub unsafe fn finalize_channel_wrapper(obj: *mut rt::c_void) {
        FinalizerTraitImpl::<ChannelWrapper>::finalize_channel_wrapper(obj);
    }
}

impl FinalizerTrait<TaskInfo> {
    #[inline]
    pub unsafe fn finalize_task_info(obj: *mut rt::c_void) { FinalizerTraitImpl::<TaskInfo>::finalize_task_info(obj); }
}

impl FinalizerTrait<V8Console> {
    #[inline]
    pub unsafe fn finalize_v8_console(obj: *mut rt::c_void) {}
}

pub trait KCallback: Sized {
    unsafe fn value() -> &'static rt::Const<Option<unsafe fn(*mut rt::c_void)>>;
}

#[cfg(feature = "unittests")]
impl KCallback for FinalizerTrait<TypeWithCustomFinalizationMethod> {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<Option<unsafe fn(*mut rt::c_void)>> {
        &FINALIZER_TRAIT_CALLBACK_TYPE_WITH_CUSTOM_FINALIZATION_METHOD
    }
}

#[cfg(feature = "unittests")]
impl KCallback for FinalizerTrait<TypeWithCustomFinalizationMethodAtBase> {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<Option<unsafe fn(*mut rt::c_void)>> {
        &FINALIZER_TRAIT_CALLBACK_TYPE_WITH_CUSTOM_FINALIZATION_METHOD_AT_BASE
    }
}

#[cfg(feature = "unittests")]
impl KCallback for FinalizerTrait<TypeWithDestructor> {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<Option<unsafe fn(*mut rt::c_void)>> {
        &FINALIZER_TRAIT_CALLBACK_TYPE_WITH_DESTRUCTOR
    }
}

#[cfg(feature = "unittests")]
impl KCallback for FinalizerTrait<TypeWithVirtualDestructorBase> {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<Option<unsafe fn(*mut rt::c_void)>> {
        &FINALIZER_TRAIT_CALLBACK_TYPE_WITH_VIRTUAL_DESTRUCTOR_BASE
    }
}
