// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From include/cppgc/internal/finalizer-trait.h

use crate::src::execution::microtask_queue::MicrotaskQueue;
use crate::src::inspector::v8_console::{TaskInfo, TaskInfo_vtable, V8Console};
use crate::src::inspector::v8_inspector_impl::{ChannelWrapper, ChannelWrapper_vtable};
use crate::src::objects::managed::CppGCManagedWrapper;
use crate::src::objects::string::ExternalStringResourceWrapper;
use crate::src::wasm::wasm_memory_map_descriptor::WasmMemoryMapDescriptor;
#[cfg(feature = "unittests")]
use crate::test_::unittests::heap::cppgc::concurrent_sweeper_unittest::{Finalizable, Finalizable_vtable};
#[cfg(feature = "unittests")]
use crate::test_::unittests::heap::cppgc::minor_gc_unittest::{SimpleGCed, SimpleGCed_vtable};
#[cfg(feature = "unittests")]
use crate::test_::unittests::heap::cppgc::sweeper_unittest::{GCed, GCed_vtable};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FinalizerTraitImpl<T> {
    pub _empty: u8,
    pub _of: std::marker::PhantomData<T>,
}

/// Dispatch to custom FinalizeGarbageCollectedObject().
#[repr(C)]
#[derive(Clone, Copy)]
pub struct FinalizerTraitImpl_Custom<T> {
    pub _empty: u8,
    pub _of: std::marker::PhantomData<T>,
}

/// Dispatch to regular destructor.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct FinalizerTraitImpl_Destructor<T> {
    pub _empty: u8,
    pub _of: std::marker::PhantomData<T>,
}

#[cfg(feature = "unittests")]
impl<const N: usize> FinalizerTraitImpl_Destructor<Finalizable<N>> {
    #[inline]
    pub unsafe fn internal_Call_void_ptr_65c73(obj: *mut rt::c_void) {
        ((**(obj as *const *const Finalizable_vtable<N>)).destroy)(obj as *mut Finalizable<N>);
    }
}

#[cfg(feature = "unittests")]
impl<const N: usize> FinalizerTraitImpl_Destructor<GCed<N>> {
    #[inline]
    pub unsafe fn internal_Call_void_ptr_9aec7(obj: *mut rt::c_void) {
        ((**(obj as *const *const GCed_vtable<N>)).destroy)(obj as *mut GCed<N>);
    }
}

#[cfg(feature = "unittests")]
impl<const N: usize> FinalizerTraitImpl_Destructor<SimpleGCed<N>> {
    #[inline]
    pub unsafe fn internal_Call_void_ptr_e96af(obj: *mut rt::c_void) {
        ((**(obj as *const *const SimpleGCed_vtable<N>)).destroy)(obj as *mut SimpleGCed<N>);
    }
}

impl FinalizerTraitImpl_Destructor<CppGCManagedWrapper> {
    #[inline]
    pub unsafe fn internal_Call_void_ptr_3a9c2(obj: *mut rt::c_void) {
        CppGCManagedWrapper::dtor(obj as *mut CppGCManagedWrapper);
    }
}

impl FinalizerTraitImpl_Destructor<ExternalStringResourceWrapper> {
    #[inline]
    pub unsafe fn internal_Call_void_ptr_1e13a(obj: *mut rt::c_void) {
        ExternalStringResourceWrapper::dtor(obj as *mut ExternalStringResourceWrapper);
    }
}

impl FinalizerTraitImpl_Destructor<MicrotaskQueue> {
    #[inline]
    pub unsafe fn internal_Call_void_ptr_77deb(obj: *mut rt::c_void) {
        MicrotaskQueue::dtor(obj as *mut MicrotaskQueue);
    }
}

impl FinalizerTraitImpl_Destructor<WasmMemoryMapDescriptor> {
    #[inline]
    pub unsafe fn internal_Call_void_ptr_3eeda(obj: *mut rt::c_void) {
        WasmMemoryMapDescriptor::dtor(obj as *mut WasmMemoryMapDescriptor);
    }
}

impl FinalizerTraitImpl_Destructor<ChannelWrapper> {
    #[inline]
    pub unsafe fn internal_Call_void_ptr_45232(obj: *mut rt::c_void) {
        ((**(obj as *const *const ChannelWrapper_vtable)).destroy)(obj as *mut ChannelWrapper);
    }
}

impl FinalizerTraitImpl_Destructor<TaskInfo> {
    #[inline]
    pub unsafe fn internal_Call_void_ptr_07315(obj: *mut rt::c_void) {
        ((**(obj as *const *const TaskInfo_vtable)).destroy)(obj as *mut TaskInfo);
    }
}

#[cfg(feature = "unittests")]
impl<const N: usize> FinalizerTraitImpl<Finalizable<N>> {
    #[inline]
    pub unsafe fn internal_Finalize_void_ptr_2ba99(obj: *mut rt::c_void) {
        FinalizerTraitImpl_Destructor::<Finalizable<N>>::internal_Call_void_ptr_65c73(obj);
    }
}

#[cfg(feature = "unittests")]
impl<const N: usize> FinalizerTraitImpl<GCed<N>> {
    #[inline]
    pub unsafe fn internal_Finalize_void_ptr_2f61b(obj: *mut rt::c_void) {
        FinalizerTraitImpl_Destructor::<GCed<N>>::internal_Call_void_ptr_9aec7(obj);
    }
}

#[cfg(feature = "unittests")]
impl<const N: usize> FinalizerTraitImpl<SimpleGCed<N>> {
    #[inline]
    pub unsafe fn internal_Finalize_void_ptr_9551f(obj: *mut rt::c_void) {
        FinalizerTraitImpl_Destructor::<SimpleGCed<N>>::internal_Call_void_ptr_e96af(obj);
    }
}

impl FinalizerTraitImpl<CppGCManagedWrapper> {
    #[inline]
    pub unsafe fn internal_Finalize_void_ptr_95556(obj: *mut rt::c_void) {
        FinalizerTraitImpl_Destructor::<CppGCManagedWrapper>::internal_Call_void_ptr_3a9c2(obj);
    }
}

impl FinalizerTraitImpl<ExternalStringResourceWrapper> {
    #[inline]
    pub unsafe fn internal_Finalize_void_ptr_fcf14(obj: *mut rt::c_void) {
        FinalizerTraitImpl_Destructor::<ExternalStringResourceWrapper>::internal_Call_void_ptr_1e13a(obj);
    }
}

impl FinalizerTraitImpl<MicrotaskQueue> {
    #[inline]
    pub unsafe fn internal_Finalize_void_ptr_2b3f0(obj: *mut rt::c_void) {
        FinalizerTraitImpl_Destructor::<MicrotaskQueue>::internal_Call_void_ptr_77deb(obj);
    }
}

impl FinalizerTraitImpl<WasmMemoryMapDescriptor> {
    #[inline]
    pub unsafe fn internal_Finalize_void_ptr_30327(obj: *mut rt::c_void) {
        FinalizerTraitImpl_Destructor::<WasmMemoryMapDescriptor>::internal_Call_void_ptr_3eeda(obj);
    }
}

impl FinalizerTraitImpl<ChannelWrapper> {
    #[inline]
    pub unsafe fn internal_Finalize_void_ptr_e5809(obj: *mut rt::c_void) {
        FinalizerTraitImpl_Destructor::<ChannelWrapper>::internal_Call_void_ptr_45232(obj);
    }
}

impl FinalizerTraitImpl<TaskInfo> {
    #[inline]
    pub unsafe fn internal_Finalize_void_ptr_945ba(obj: *mut rt::c_void) {
        FinalizerTraitImpl_Destructor::<TaskInfo>::internal_Call_void_ptr_07315(obj);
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
    pub unsafe fn internal_Finalize_void_ptr_2e1b8(obj: *mut rt::c_void) {
        FinalizerTraitImpl::<CppGCManagedWrapper>::internal_Finalize_void_ptr_95556(obj);
    }
}

impl FinalizerTrait<ExternalStringResourceWrapper> {
    #[inline]
    pub unsafe fn internal_Finalize_void_ptr_b4072(obj: *mut rt::c_void) {
        FinalizerTraitImpl::<ExternalStringResourceWrapper>::internal_Finalize_void_ptr_fcf14(obj);
    }
}

impl FinalizerTrait<MicrotaskQueue> {
    #[inline]
    pub unsafe fn internal_Finalize_void_ptr_bf9b2(obj: *mut rt::c_void) {
        FinalizerTraitImpl::<MicrotaskQueue>::internal_Finalize_void_ptr_2b3f0(obj);
    }
}

impl FinalizerTrait<WasmMemoryMapDescriptor> {
    #[inline]
    pub unsafe fn internal_Finalize_void_ptr_487e1(obj: *mut rt::c_void) {
        FinalizerTraitImpl::<WasmMemoryMapDescriptor>::internal_Finalize_void_ptr_30327(obj);
    }
}

impl FinalizerTrait<ChannelWrapper> {
    #[inline]
    pub unsafe fn internal_Finalize_void_ptr_d4d3d(obj: *mut rt::c_void) {
        FinalizerTraitImpl::<ChannelWrapper>::internal_Finalize_void_ptr_e5809(obj);
    }
}

impl FinalizerTrait<TaskInfo> {
    #[inline]
    pub unsafe fn internal_Finalize_void_ptr_28c27(obj: *mut rt::c_void) {
        FinalizerTraitImpl::<TaskInfo>::internal_Finalize_void_ptr_945ba(obj);
    }
}

impl FinalizerTrait<V8Console> {
    #[inline]
    pub unsafe fn internal_Finalize_void_ptr_f3b89(obj: *mut rt::c_void) {}
}
