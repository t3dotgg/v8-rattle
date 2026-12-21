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
use rt::{Place as _, Ptr, Text as _};
use std::marker::PhantomData;
#[cfg(feature = "benchmarks")]
use crate::test_::benchmarks::cpp::bindings::{ManagedGlobalWrappable, ManagedWrappableValue};
#[cfg(feature = "samples")]
use crate::samples::cppgc::hello_world::Rope;
#[cfg(feature = "shell")]
use crate::src::d8::d8_console::D8Console;
#[cfg(feature = "testing")]
use crate::test_::inspector::devtools_session::DevToolsSession;
#[cfg(feature = "unittests")]
use crate::test_::unittests::copies::include::cppgc::internal::finalizer_trait::{
    FINALIZER_TRAIT_CALLBACK_TYPE_WITH_CUSTOM_FINALIZATION_METHOD,
    FINALIZER_TRAIT_CALLBACK_TYPE_WITH_CUSTOM_FINALIZATION_METHOD_AT_BASE,
    FINALIZER_TRAIT_CALLBACK_TYPE_WITH_DESTRUCTOR, FINALIZER_TRAIT_CALLBACK_TYPE_WITH_VIRTUAL_DESTRUCTOR_BASE,
};
#[cfg(feature = "unittests")]
use crate::test_::unittests::execution::thread_termination_unittest::ConsoleImpl;
#[cfg(feature = "unittests")]
use crate::test_::unittests::heap::cppgc::cross_thread_persistent_unittest;
#[cfg(feature = "unittests")]
use crate::test_::unittests::heap::cppgc::allocation_unittest::LargeObjectCheckingPayloadForZeroMemory;
#[cfg(feature = "unittests")]
use crate::test_::unittests::heap::cppgc::compactor_unittest::CompactableGCed;
#[cfg(feature = "unittests")]
use crate::test_::unittests::heap::cppgc::concurrent_sweeper_unittest::Finalizable;
#[cfg(feature = "unittests")]
use crate::test_::unittests::heap::cppgc::custom_spaces_unittest::{
    CustomGCed1, CustomGCed2, CustomGCedFinal1, CustomGCedFinal2,
};
#[cfg(feature = "unittests")]
use crate::test_::unittests::heap::cppgc::finalizer_trait_unittest::{
    Callback, TypeWithCustomFinalizationMethod, TypeWithCustomFinalizationMethodAtBase, TypeWithDestructor,
    TypeWithVirtualDestructorBase,
};
#[cfg(feature = "unittests")]
use crate::test_::unittests::heap::cppgc::gc_info_unittest::{BaseWithVirtualDestructor, ChildOfBaseWithVirtualDestructor};
#[cfg(feature = "unittests")]
use crate::test_::unittests::heap::cppgc::heap_unittest::{
    Cloner, ExpectAtomicPause, Foo, GCedExpectSweepingOnOwningThread, GCedWithFinalizer,
};
#[cfg(feature = "unittests")]
use crate::test_::unittests::heap::cppgc::marking_visitor_unittest::{
    GCedWithDestructor, GCedWithInConstructionCallbackWithMember,
};
#[cfg(feature = "unittests")]
use crate::test_::unittests::heap::cppgc::member_unittest::GCedWithMembers;
#[cfg(feature = "unittests")]
use crate::test_::unittests::heap::cppgc::minor_gc_unittest::SimpleGCed;
#[cfg(feature = "unittests")]
use crate::test_::unittests::heap::cppgc::persistent_family_unittest::DestructionCounter;
#[cfg(feature = "unittests")]
use crate::test_::unittests::heap::cppgc::sweeper_unittest::{AllocatingFinalizer, GCInDestructor, GCed, Holder};
#[cfg(feature = "unittests")]
use crate::test_::unittests::heap::cppgc::workloads_unittest::{PointsBack, SubClass, SubData, SuperClass};
#[cfg(feature = "unittests")]
use crate::test_::unittests::heap::cppgc_js::{unified_heap_snapshot_unittest, young_unified_heap_unittest};
#[cfg(feature = "unittests")]
use crate::test_::unittests::heap::cppgc_js::unified_heap_snapshot_unittest::{GCedWithDynamicName, WrappedContext};
#[cfg(feature = "unittests")]
use crate::test_::unittests::heap::cppgc_js::unified_heap_unittest::{ResetReferenceInDestructorObject, Wrappable};
#[cfg(feature = "unittests")]
use crate::test_::unittests::snapshot::serialize_unittest::DummyWrappable;
#[cfg(not(feature = "libv8.so"))]
use crate::test_::cctest::test_api_array_buffer::TestArrayBufferDetachCallbackWrappedWrapper;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FinalizerTraitImpl<T> {
    pub _empty: u8,
    pub _of: PhantomData<T>,
}

/// Dispatch to custom finalize_garbage_collected_object().
#[repr(C)]
#[derive(Clone, Copy)]
pub struct FinalizerTraitImplCustom<T> {
    pub _empty: u8,
    pub _of: PhantomData<T>,
}

/// Dispatch to regular destructor.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct FinalizerTraitImplDestructor<T> {
    pub _empty: u8,
    pub _of: PhantomData<T>,
}

#[cfg(feature = "unittests")]
impl<const N: usize> FinalizerTraitImplDestructor<Finalizable<N>> {
    #[inline]
    pub unsafe fn call(obj: Ptr<rt::c_void>) { obj.cast::<Finalizable<N>>().dyn_destroy(); }
}

#[cfg(feature = "unittests")]
impl<const N: usize> FinalizerTraitImplDestructor<GCed<N>> {
    #[inline]
    pub unsafe fn call(obj: Ptr<rt::c_void>) { obj.cast::<GCed<N>>().dyn_destroy(); }
}

#[cfg(feature = "unittests")]
impl<const N: usize> FinalizerTraitImplDestructor<SimpleGCed<N>> {
    #[inline]
    pub unsafe fn call(obj: Ptr<rt::c_void>) { obj.cast::<SimpleGCed<N>>().dyn_destroy(); }
}

impl FinalizerTraitImplDestructor<CppGCManagedWrapper> {
    #[inline]
    pub unsafe fn call(obj: Ptr<rt::c_void>) { obj.cast::<CppGCManagedWrapper>().destroy(); }
}

impl FinalizerTraitImplDestructor<ExternalStringResourceWrapper> {
    #[inline]
    pub unsafe fn call(obj: Ptr<rt::c_void>) { obj.cast::<ExternalStringResourceWrapper>().destroy(); }
}

impl FinalizerTraitImplDestructor<MicrotaskQueue> {
    #[inline]
    pub unsafe fn call(obj: Ptr<rt::c_void>) { obj.cast::<MicrotaskQueue>().destroy(); }
}

impl FinalizerTraitImplDestructor<WasmMemoryMapDescriptor> {
    #[inline]
    pub unsafe fn call(obj: Ptr<rt::c_void>) { obj.cast::<WasmMemoryMapDescriptor>().destroy(); }
}

#[cfg(not(feature = "libv8.so"))]
impl FinalizerTraitImplDestructor<ChannelWrapper> {
    #[inline]
    pub unsafe fn call(obj: Ptr<rt::c_void>) { obj.cast::<ChannelWrapper>().dyn_destroy(); }
}

impl FinalizerTraitImplDestructor<TaskInfo> {
    #[inline]
    pub unsafe fn call(obj: Ptr<rt::c_void>) { obj.cast::<TaskInfo>().dyn_destroy(); }
}

impl<T: Copy> FinalizerTraitImpl<T> {
    #[inline]
    pub unsafe fn finalize<U: Copy>(obj: Ptr<rt::c_void>)
    where
        U: Call,
    {
        <U as Call>::call(obj);
    }
}

#[cfg(feature = "unittests")]
rt::forward!(FinalizerTraitImplCustom<TypeWithCustomFinalizationMethod> as Call: call(obj: Ptr<rt::c_void>) = Self::call);
#[cfg(feature = "unittests")]
rt::forward!(FinalizerTraitImplCustom<TypeWithCustomFinalizationMethodAtBase> as Call: call(obj: Ptr<rt::c_void>) = Self::call);
#[cfg(feature = "benchmarks")]
rt::forward!(FinalizerTraitImplDestructor<ManagedGlobalWrappable> as Call: call(obj: Ptr<rt::c_void>) = Self::call);
#[cfg(feature = "benchmarks")]
rt::forward!(FinalizerTraitImplDestructor<ManagedWrappableValue> as Call: call(obj: Ptr<rt::c_void>) = Self::call);
#[cfg(feature = "samples")]
rt::forward!(FinalizerTraitImplDestructor<Rope> as Call: call(obj: Ptr<rt::c_void>) = Self::call);
#[cfg(feature = "cctest")]
rt::forward!(FinalizerTraitImplDestructor<TestArrayBufferDetachCallbackWrappedWrapper> as Call: call(obj: Ptr<rt::c_void>) = Self::call);
#[cfg(feature = "unittests")]
rt::forward!(FinalizerTraitImplDestructor<AllocatingFinalizer> as Call: call(obj: Ptr<rt::c_void>) = Self::call);
#[cfg(feature = "unittests")]
rt::forward!(FinalizerTraitImplDestructor<BaseWithVirtualDestructor> as Call: call(obj: Ptr<rt::c_void>) = Self::call);
#[cfg(feature = "unittests")]
rt::forward!(FinalizerTraitImplDestructor<ChildOfBaseWithVirtualDestructor> as Call: call(obj: Ptr<rt::c_void>) = Self::call);
#[cfg(feature = "unittests")]
rt::forward!(FinalizerTraitImplDestructor<Cloner> as Call: call(obj: Ptr<rt::c_void>) = Self::call);
#[cfg(feature = "unittests")]
rt::forward!(FinalizerTraitImplDestructor<CompactableGCed> as Call: call(obj: Ptr<rt::c_void>) = Self::call);
#[cfg(feature = "unittests")]
rt::forward!(FinalizerTraitImplDestructor<CustomGCed1> as Call: call(obj: Ptr<rt::c_void>) = Self::call);
#[cfg(feature = "unittests")]
rt::forward!(FinalizerTraitImplDestructor<CustomGCed2> as Call: call(obj: Ptr<rt::c_void>) = Self::call);
#[cfg(feature = "unittests")]
rt::forward!(FinalizerTraitImplDestructor<CustomGCedFinal1> as Call: call(obj: Ptr<rt::c_void>) = Self::call);
#[cfg(feature = "unittests")]
rt::forward!(FinalizerTraitImplDestructor<CustomGCedFinal2> as Call: call(obj: Ptr<rt::c_void>) = Self::call);
#[cfg(feature = "unittests")]
rt::forward!(FinalizerTraitImplDestructor<DestructionCounter> as Call: call(obj: Ptr<rt::c_void>) = Self::call);
#[cfg(feature = "unittests")]
rt::forward!(FinalizerTraitImplDestructor<ExpectAtomicPause> as Call: call(obj: Ptr<rt::c_void>) = Self::call);

#[cfg(feature = "unittests")]
impl<const N: usize> Call for FinalizerTraitImplDestructor<Finalizable<N>> {
    #[inline(always)]
    unsafe fn call(obj: Ptr<rt::c_void>) { FinalizerTraitImplDestructor::<Finalizable<N>>::call(obj) }
}

#[cfg(feature = "unittests")]
rt::forward!(FinalizerTraitImplDestructor<Foo> as Call: call(obj: Ptr<rt::c_void>) = Self::call);
#[cfg(feature = "unittests")]
rt::forward!(FinalizerTraitImplDestructor<GCInDestructor> as Call: call(obj: Ptr<rt::c_void>) = Self::call);
#[cfg(feature = "unittests")]
rt::forward!(FinalizerTraitImplDestructor<cross_thread_persistent_unittest::GCed> as Call: call(obj: Ptr<rt::c_void>) = Self::call);

#[cfg(feature = "unittests")]
impl<const N: usize> Call for FinalizerTraitImplDestructor<GCed<N>> {
    #[inline(always)]
    unsafe fn call(obj: Ptr<rt::c_void>) { FinalizerTraitImplDestructor::<GCed<N>>::call(obj) }
}

#[cfg(feature = "unittests")]
rt::forward!(FinalizerTraitImplDestructor<GCedExpectSweepingOnOwningThread> as Call: call(obj: Ptr<rt::c_void>) = Self::call);
#[cfg(feature = "unittests")]
rt::forward!(FinalizerTraitImplDestructor<GCedWithDestructor> as Call: call(obj: Ptr<rt::c_void>) = Self::call);
#[cfg(feature = "unittests")]
rt::forward!(FinalizerTraitImplDestructor<GCedWithFinalizer> as Call: call(obj: Ptr<rt::c_void>) = Self::call);
#[cfg(feature = "unittests")]
rt::forward!(FinalizerTraitImplDestructor<GCedWithInConstructionCallbackWithMember> as Call: call(obj: Ptr<rt::c_void>) = Self::call);
#[cfg(feature = "unittests")]
rt::forward!(FinalizerTraitImplDestructor<GCedWithMembers> as Call: call(obj: Ptr<rt::c_void>) = Self::call);
#[cfg(feature = "unittests")]
rt::forward!(FinalizerTraitImplDestructor<Holder> as Call: call(obj: Ptr<rt::c_void>) = Self::call);
#[cfg(feature = "unittests")]
rt::forward!(FinalizerTraitImplDestructor<LargeObjectCheckingPayloadForZeroMemory> as Call: call(obj: Ptr<rt::c_void>) = Self::call);
#[cfg(feature = "unittests")]
rt::forward!(FinalizerTraitImplDestructor<PointsBack> as Call: call(obj: Ptr<rt::c_void>) = Self::call);

#[cfg(feature = "unittests")]
impl<const N: usize> Call for FinalizerTraitImplDestructor<SimpleGCed<N>> {
    #[inline(always)]
    unsafe fn call(obj: Ptr<rt::c_void>) { FinalizerTraitImplDestructor::<SimpleGCed<N>>::call(obj) }
}

#[cfg(feature = "unittests")]
rt::forward!(FinalizerTraitImplDestructor<SubClass> as Call: call(obj: Ptr<rt::c_void>) = Self::call);
#[cfg(feature = "unittests")]
rt::forward!(FinalizerTraitImplDestructor<SubData> as Call: call(obj: Ptr<rt::c_void>) = Self::call);
#[cfg(feature = "unittests")]
rt::forward!(FinalizerTraitImplDestructor<SuperClass> as Call: call(obj: Ptr<rt::c_void>) = Self::call);
#[cfg(feature = "unittests")]
rt::forward!(FinalizerTraitImplDestructor<TypeWithDestructor> as Call: call(obj: Ptr<rt::c_void>) = Self::call);
#[cfg(feature = "unittests")]
rt::forward!(FinalizerTraitImplDestructor<TypeWithVirtualDestructorBase> as Call: call(obj: Ptr<rt::c_void>) = Self::call);
#[cfg(feature = "unittests")]
rt::forward!(FinalizerTraitImplDestructor<ConsoleImpl> as Call: call(obj: Ptr<rt::c_void>) = Self::call);
#[cfg(feature = "shell")]
rt::forward!(FinalizerTraitImplDestructor<D8Console> as Call: call(obj: Ptr<rt::c_void>) = Self::call);
#[cfg(feature = "unittests")]
rt::forward!(FinalizerTraitImplDestructor<GCedWithDynamicName> as Call: call(obj: Ptr<rt::c_void>) = Self::call);
#[cfg(feature = "unittests")]
rt::forward!(FinalizerTraitImplDestructor<ResetReferenceInDestructorObject> as Call: call(obj: Ptr<rt::c_void>) = Self::call);
#[cfg(feature = "unittests")]
rt::forward!(FinalizerTraitImplDestructor<Wrappable> as Call: call(obj: Ptr<rt::c_void>) = Self::call);
#[cfg(feature = "unittests")]
rt::forward!(FinalizerTraitImplDestructor<young_unified_heap_unittest::Wrappable> as Call: call(obj: Ptr<rt::c_void>) = Self::call);
#[cfg(feature = "unittests")]
rt::forward!(FinalizerTraitImplDestructor<WrappedContext> as Call: call(obj: Ptr<rt::c_void>) = Self::call);
#[cfg(feature = "unittests")]
rt::forward!(FinalizerTraitImplDestructor<unified_heap_snapshot_unittest::CompactableGCed> as Call: call(obj: Ptr<rt::c_void>) = Self::call);
rt::forward!(FinalizerTraitImplDestructor<CppGCManagedWrapper> as Call: call(obj: Ptr<rt::c_void>) = Self::call);
#[cfg(feature = "testing")]
rt::forward!(FinalizerTraitImplDestructor<DevToolsSession> as Call: call(obj: Ptr<rt::c_void>) = Self::call);
rt::forward!(FinalizerTraitImplDestructor<ExternalStringResourceWrapper> as Call: call(obj: Ptr<rt::c_void>) = Self::call);
rt::forward!(FinalizerTraitImplDestructor<MicrotaskQueue> as Call: call(obj: Ptr<rt::c_void>) = Self::call);
#[cfg(feature = "unittests")]
rt::forward!(FinalizerTraitImplDestructor<DummyWrappable> as Call: call(obj: Ptr<rt::c_void>) = Self::call);
rt::forward!(FinalizerTraitImplDestructor<WasmMemoryMapDescriptor> as Call: call(obj: Ptr<rt::c_void>) = Self::call);
rt::forward!(FinalizerTraitImplDestructor<ChannelWrapper> as Call: call(obj: Ptr<rt::c_void>) = Self::call);
rt::forward!(FinalizerTraitImplDestructor<TaskInfo> as Call: call(obj: Ptr<rt::c_void>) = Self::call);

pub trait Call: Sized {
    unsafe fn call(obj: Ptr<rt::c_void>);
}

/// The FinalizerTrait is used to determine if a type requires finalization and
/// what finalization means.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct FinalizerTrait<T> {
    pub _empty: u8,
    pub _of: PhantomData<T>,
}

impl<T: Copy> FinalizerTrait<T> {
    #[inline]
    pub unsafe fn finalize(obj: Ptr<rt::c_void>)
    where
        FinalizerTraitImplDestructor<T>: Call,
    {
        FinalizerTraitImpl::<T>::finalize::<FinalizerTraitImplDestructor<T>>(obj);
    }

    #[inline]
    pub unsafe fn finalize_2(obj: Ptr<rt::c_void>) {}

    #[inline]
    pub unsafe fn finalize_3(obj: Ptr<rt::c_void>)
    where
        FinalizerTraitImplCustom<T>: Call,
    {
        FinalizerTraitImpl::<T>::finalize::<FinalizerTraitImplCustom<T>>(obj);
    }
}

#[cfg(not(feature = "libv8.so"))]
impl FinalizerTrait<CppGCManagedWrapper> {
    pub unsafe fn finalize_plain_cpp_gc_managed_wrapper(p0: *mut rt::c_void) { Self::finalize(Ptr::new(p0)) }
}

#[cfg(not(feature = "libv8.so"))]
impl FinalizerTrait<ExternalStringResourceWrapper> {
    pub unsafe fn finalize_plain_external_string_resource_wrapper(p0: *mut rt::c_void) { Self::finalize(Ptr::new(p0)) }
}

#[cfg(not(feature = "libv8.so"))]
impl FinalizerTrait<MicrotaskQueue> {
    pub unsafe fn finalize_plain_microtask_queue(p0: *mut rt::c_void) { Self::finalize(Ptr::new(p0)) }
}

#[cfg(not(feature = "libv8.so"))]
impl FinalizerTrait<WasmMemoryMapDescriptor> {
    pub unsafe fn finalize_plain_wasm_memory_map_descriptor(p0: *mut rt::c_void) { Self::finalize(Ptr::new(p0)) }
}

#[cfg(not(feature = "libv8.so"))]
impl FinalizerTrait<ChannelWrapper> {
    pub unsafe fn finalize_plain_channel_wrapper(p0: *mut rt::c_void) { Self::finalize(Ptr::new(p0)) }
}

#[cfg(not(feature = "libv8.so"))]
impl FinalizerTrait<TaskInfo> {
    pub unsafe fn finalize_plain_task_info(p0: *mut rt::c_void) { Self::finalize(Ptr::new(p0)) }
}

#[cfg(not(feature = "libv8.so"))]
impl FinalizerTrait<V8Console> {
    pub unsafe fn finalize_plain_v8_console(p0: *mut rt::c_void) { Self::finalize_2(Ptr::new(p0)) }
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
