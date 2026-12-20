// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From include/cppgc/allocation.h
// What libv8.so has in another form than include/cppgc/allocation.rs, or alone.

use super::*;
use crate::include::cppgc::internal::gc_info;
use crate::include::cppgc::internal::gc_info::{
    Call_2, EnsureGCInfoIndexTraitDispatch, EnsureGCInfoIndexTraitDispatchTrue, RegisteredIndex, RegisteredIndex_2,
};

impl<GCInfoType: Copy> AllocationDispatcher<GCInfoType, { CanContainMixins::No as i32 }> {
    #[inline]
    pub unsafe fn invoke_2_2(handle: *mut AllocationHandle, size: usize) -> *mut rt::c_void
    where
        GCInfoType: RegisteredIndex_2,
        EnsureGCInfoIndexTraitDispatchTrue<GCInfoType>: Call_2,
    {
        MakeGarbageCollectedTraitInternal::allocate(handle, size, GCInfoTrait::<GCInfoType>::index_2())
    }

    #[inline]
    pub unsafe fn invoke(handle: *mut AllocationHandle, size: usize) -> *mut rt::c_void
    where
        GCInfoType: RegisteredIndex,
        EnsureGCInfoIndexTraitDispatch<GCInfoType>: gc_info::Call,
    {
        MakeGarbageCollectedTraitInternal::allocate(handle, size, GCInfoTrait::<GCInfoType>::index())
    }
}

impl<GCInfoType: Copy> AllocationDispatcher<GCInfoType, { CanContainMixins::Yes as i32 }> {
    #[inline]
    pub unsafe fn invoke_2(handle: *mut AllocationHandle, size: usize) -> *mut rt::c_void
    where
        GCInfoType: RegisteredIndex,
        EnsureGCInfoIndexTraitDispatch<GCInfoType>: gc_info::Call,
    {
        MakeGarbageCollectedTraitInternal::allocate_with_mixin_tag(
            handle,
            size,
            GCInfoTrait::<GCInfoType>::index(),
            MakeGarbageCollectedTraitInternal::MIXIN_TAG,
        )
    }

    #[inline]
    pub unsafe fn invoke_4(handle: *mut AllocationHandle, size: usize) -> *mut rt::c_void
    where
        GCInfoType: RegisteredIndex_2,
        EnsureGCInfoIndexTraitDispatchTrue<GCInfoType>: Call_2,
    {
        MakeGarbageCollectedTraitInternal::allocate_with_mixin_tag(
            handle,
            size,
            GCInfoTrait::<GCInfoType>::index_2(),
            MakeGarbageCollectedTraitInternal::MIXIN_TAG,
        )
    }
}

impl<GCInfoType: Copy> AllocationDispatcherVoid<GCInfoType> {
    #[inline]
    pub unsafe fn invoke(handle: *mut AllocationHandle, size: usize) -> *mut rt::c_void
    where
        GCInfoType: RegisteredIndex,
        EnsureGCInfoIndexTraitDispatch<GCInfoType>: gc_info::Call,
    {
        MakeGarbageCollectedTraitInternal::allocate_align_val_t(handle, size, 16, GCInfoTrait::<GCInfoType>::index())
    }
}

impl<GCInfoType: Copy, CustomSpace: Copy> AllocationDispatcher_2<GCInfoType, CustomSpace> {
    #[inline]
    pub unsafe fn invoke_allocation_handle<const N: usize>(
        handle: *mut AllocationHandle,
        size: usize,
    ) -> *mut rt::c_void
    where
        GCInfoType: RegisteredIndex,
        EnsureGCInfoIndexTraitDispatch<GCInfoType>: gc_info::Call,
    {
        MakeGarbageCollectedTraitInternal::allocate_with_space_index(
            handle,
            size,
            GCInfoTrait::<GCInfoType>::index(),
            CustomSpaceIndex::new(N),
        )
    }

    #[inline]
    pub unsafe fn invoke<const N: usize>(handle: *mut AllocationHandle, size: usize) -> *mut rt::c_void
    where
        GCInfoType: RegisteredIndex_2,
        EnsureGCInfoIndexTraitDispatchTrue<GCInfoType>: Call_2,
    {
        MakeGarbageCollectedTraitInternal::allocate_with_space_index(
            handle,
            size,
            GCInfoTrait::<GCInfoType>::index_2(),
            CustomSpaceIndex::new(N),
        )
    }
}

impl<GCInfoType: Copy> Invoke<0> for AllocationDispatcher<GCInfoType, { CanContainMixins::No as i32 }>
where
    GCInfoType: RegisteredIndex,
    EnsureGCInfoIndexTraitDispatch<GCInfoType>: gc_info::Call,
{
    #[inline(always)]
    unsafe fn invoke(handle: *mut AllocationHandle, size: usize) -> *mut rt::c_void {
        AllocationDispatcher::<GCInfoType, { CanContainMixins::No as i32 }>::invoke(handle, size)
    }
}

impl<GCInfoType: Copy> Invoke<0> for AllocationDispatcher<GCInfoType, { CanContainMixins::Yes as i32 }>
where
    GCInfoType: RegisteredIndex,
    EnsureGCInfoIndexTraitDispatch<GCInfoType>: gc_info::Call,
{
    #[inline(always)]
    unsafe fn invoke(handle: *mut AllocationHandle, size: usize) -> *mut rt::c_void {
        AllocationDispatcher::<GCInfoType, { CanContainMixins::Yes as i32 }>::invoke_2(handle, size)
    }
}

impl<GCInfoType: Copy> Invoke<0> for AllocationDispatcherVoid<GCInfoType>
where
    GCInfoType: RegisteredIndex,
    EnsureGCInfoIndexTraitDispatch<GCInfoType>: gc_info::Call,
{
    #[inline(always)]
    unsafe fn invoke(handle: *mut AllocationHandle, size: usize) -> *mut rt::c_void {
        AllocationDispatcherVoid::<GCInfoType>::invoke(handle, size)
    }
}

impl<GCInfoType: Copy, CustomSpace: Copy, const N: usize> Invoke<N> for AllocationDispatcher_2<GCInfoType, CustomSpace>
where
    GCInfoType: RegisteredIndex_2,
    EnsureGCInfoIndexTraitDispatchTrue<GCInfoType>: Call_2,
{
    #[inline(always)]
    unsafe fn invoke(handle: *mut AllocationHandle, size: usize) -> *mut rt::c_void {
        AllocationDispatcher_2::<GCInfoType, CustomSpace>::invoke::<N>(handle, size)
    }
}

impl<T: Copy> MakeGarbageCollectedTraitBase<T> {
    /// Allocates memory for an object of type T.
    ///
    /// \param handle AllocationHandle identifying the heap to allocate the object
    ///  on.
    /// \param size The size that should be reserved for the object.
    /// \returns the memory to construct an object of type T on.
    #[inline(always)]
    pub unsafe fn allocate_2(handle: *mut AllocationHandle, size: usize) -> *mut rt::c_void
    where
        T: RegisteredIndex_2,
        EnsureGCInfoIndexTraitDispatchTrue<T>: Call_2,
    {
        AllocationDispatcher::<T, { CanContainMixins::No as i32 }>::invoke_2_2(handle, size)
    }

    #[inline(always)]
    pub unsafe fn allocate<U: Copy, const N: usize>(handle: *mut AllocationHandle, size: usize) -> *mut rt::c_void
    where
        U: Invoke<N>,
    {
        <U as Invoke<N>>::invoke(handle, size)
    }

    #[inline(always)]
    pub unsafe fn allocate_usize_3<U: Copy, const N: usize>(
        handle: *mut AllocationHandle,
        size: usize,
    ) -> *mut rt::c_void
    where
        T: RegisteredIndex,
        EnsureGCInfoIndexTraitDispatch<T>: gc_info::Call,
    {
        AllocationDispatcher_2::<T, U>::invoke_allocation_handle::<N>(handle, size)
    }

    #[inline(always)]
    pub unsafe fn allocate_usize_2(handle: *mut AllocationHandle, size: usize) -> *mut rt::c_void
    where
        T: RegisteredIndex_2,
        EnsureGCInfoIndexTraitDispatchTrue<T>: Call_2,
    {
        AllocationDispatcher::<T, { CanContainMixins::Yes as i32 }>::invoke_4(handle, size)
    }
}

pub trait Invoke<const N: usize>: Sized {
    unsafe fn invoke(handle: *mut AllocationHandle, size: usize) -> *mut rt::c_void;
}

impl<T: Copy> MakeGarbageCollectedTrait<T> {
    #[inline]
    pub unsafe fn call_3_2(handle: *mut AllocationHandle) -> *mut T
    where
        T: RegisteredIndex_2 + New_2_2,
        EnsureGCInfoIndexTraitDispatchTrue<T>: Call_2,
    {
        let memory = MakeGarbageCollectedTraitBase::<T>::allocate_2(handle, size_of::<T>());
        let object = rt::new_at(memory as *mut T, <T as New_2_2>::new());
        MakeGarbageCollectedTraitBase::<T>::mark_object_as_fully_constructed(object as *const rt::c_void);
        object
    }

    #[inline]
    pub unsafe fn call_7<U: Copy, V: Copy>(handle: *mut AllocationHandle, args: *mut *mut U, args_2: *mut V) -> *mut T
    where
        T: RegisteredIndex + ConstructWithIsolate_2<U, V>,
        EnsureGCInfoIndexTraitDispatch<T>: gc_info::Call,
    {
        let memory = MakeGarbageCollectedTraitBase::<T>::allocate::<
            AllocationDispatcher<T, { CanContainMixins::No as i32 }>,
            0,
        >(handle, size_of::<T>());
        let object = memory as *mut T;
        <T as ConstructWithIsolate_2<U, V>>::construct(object, *args, *args_2);
        MakeGarbageCollectedTraitBase::<T>::mark_object_as_fully_constructed(object as *const rt::c_void);
        object
    }

    #[inline]
    pub unsafe fn call_allocation_handle_2(handle: *mut AllocationHandle, args: *mut AllocationHandle) -> *mut T
    where
        T: RegisteredIndex + ConstructWithAllocationHandle,
        EnsureGCInfoIndexTraitDispatch<T>: gc_info::Call,
    {
        let memory = MakeGarbageCollectedTraitBase::<T>::allocate::<
            AllocationDispatcher<T, { CanContainMixins::No as i32 }>,
            0,
        >(handle, size_of::<T>());
        let object = memory as *mut T;
        <T as ConstructWithAllocationHandle>::construct(object, args);
        MakeGarbageCollectedTraitBase::<T>::mark_object_as_fully_constructed(object as *const rt::c_void);
        object
    }

    #[inline]
    pub unsafe fn call_4<const N: i32>(handle: *mut AllocationHandle) -> *mut T
    where
        AllocationDispatcher<T, N>: Invoke<0>,
        T: Construct_3,
    {
        let memory =
            MakeGarbageCollectedTraitBase::<T>::allocate::<AllocationDispatcher<T, N>, 0>(handle, size_of::<T>());
        let object = memory as *mut T;
        <T as Construct_3>::construct(object);
        MakeGarbageCollectedTraitBase::<T>::mark_object_as_fully_constructed(object as *const rt::c_void);
        object
    }

    #[inline]
    pub unsafe fn call_9<U: Copy, const N: usize>(handle: *mut AllocationHandle) -> *mut T
    where
        T: RegisteredIndex,
        EnsureGCInfoIndexTraitDispatch<T>: gc_info::Call,
    {
        let memory = MakeGarbageCollectedTraitBase::<T>::allocate_usize_3::<U, N>(handle, size_of::<T>());
        let object = memory as *mut T;
        MakeGarbageCollectedTraitBase::<T>::mark_object_as_fully_constructed(object as *const rt::c_void);
        object
    }

    #[inline]
    pub unsafe fn call_7_2(handle: *mut AllocationHandle) -> *mut T
    where
        T: RegisteredIndex_2 + Construct,
        EnsureGCInfoIndexTraitDispatchTrue<T>: Call_2,
    {
        let memory = MakeGarbageCollectedTraitBase::<T>::allocate_2(handle, size_of::<T>());
        let object = memory as *mut T;
        <T as Construct>::construct(object);
        MakeGarbageCollectedTraitBase::<T>::mark_object_as_fully_constructed(object as *const rt::c_void);
        object
    }

    #[inline]
    pub unsafe fn call_6(handle: *mut AllocationHandle) -> *mut T
    where
        T: RegisteredIndex_2 + New_2,
        EnsureGCInfoIndexTraitDispatchTrue<T>: Call_2,
    {
        let memory = MakeGarbageCollectedTraitBase::<T>::allocate_2(handle, size_of::<T>());
        let object = memory as *mut T;
        _ = <T as New_2>::new();
        MakeGarbageCollectedTraitBase::<T>::mark_object_as_fully_constructed(object as *const rt::c_void);
        object
    }

    #[inline]
    pub unsafe fn call_allocation_handle_ref_2<U: Copy>(handle: *mut AllocationHandle, args: *mut U) -> *mut T
    where
        T: RegisteredIndex_2 + NewWithAllocationHandle<U>,
        EnsureGCInfoIndexTraitDispatchTrue<T>: Call_2,
    {
        let memory = MakeGarbageCollectedTraitBase::<T>::allocate_2(handle, size_of::<T>());
        let object = rt::new_at(memory as *mut T, <T as NewWithAllocationHandle<U>>::new(*args));
        MakeGarbageCollectedTraitBase::<T>::mark_object_as_fully_constructed(object as *const rt::c_void);
        object
    }

    #[inline]
    pub unsafe fn call_6_2(handle: *mut AllocationHandle) -> *mut T
    where
        T: RegisteredIndex_2 + Construct_2_2,
        EnsureGCInfoIndexTraitDispatchTrue<T>: Call_2,
    {
        let memory = MakeGarbageCollectedTraitBase::<T>::allocate_2(handle, size_of::<T>());
        let object = memory as *mut T;
        *object = rt::zeroed::<T>();
        <T as Construct_2_2>::construct(object);
        MakeGarbageCollectedTraitBase::<T>::mark_object_as_fully_constructed(object as *const rt::c_void);
        object
    }

    #[inline]
    pub unsafe fn call_allocation_handle<U: Copy>(handle: *mut AllocationHandle, args: *mut *mut U) -> *mut T
    where
        T: RegisteredIndex + ConstructWithObject<U>,
        EnsureGCInfoIndexTraitDispatch<T>: gc_info::Call,
    {
        let memory = MakeGarbageCollectedTraitBase::<T>::allocate::<
            AllocationDispatcher<T, { CanContainMixins::No as i32 }>,
            0,
        >(handle, size_of::<T>());
        let object = memory as *mut T;
        <T as ConstructWithObject<U>>::construct(object, *args);
        MakeGarbageCollectedTraitBase::<T>::mark_object_as_fully_constructed(object as *const rt::c_void);
        object
    }

    #[inline]
    pub unsafe fn call_move<Args0: Copy, Args1: Copy, U: Copy>(
        handle: *mut AllocationHandle,
        args: *mut Args0,
        args_2: *mut Args1,
    ) -> *mut T
    where
        T: RegisteredIndex + ConstructWithCallbackRegisterInConstructionObjectClosure<Args0, Args1, U>,
        EnsureGCInfoIndexTraitDispatch<T>: gc_info::Call,
    {
        let memory = MakeGarbageCollectedTraitBase::<T>::allocate::<
            AllocationDispatcher<T, { CanContainMixins::No as i32 }>,
            0,
        >(handle, size_of::<T>());
        let object = memory as *mut T;
        <T as ConstructWithCallbackRegisterInConstructionObjectClosure<Args0, Args1, U>>::construct(
            object, *args, *args_2,
        );
        MakeGarbageCollectedTraitBase::<T>::mark_object_as_fully_constructed(object as *const rt::c_void);
        object
    }

    #[inline]
    pub unsafe fn call_12<U: Copy, V: Copy>(handle: *mut AllocationHandle, args: *mut *mut U, args_2: *mut V) -> *mut T
    where
        T: RegisteredIndex_2 + ConstructWithIsolate<U, V>,
        EnsureGCInfoIndexTraitDispatchTrue<T>: Call_2,
    {
        let memory = MakeGarbageCollectedTraitBase::<T>::allocate_2(handle, size_of::<T>());
        let object = memory as *mut T;
        <T as ConstructWithIsolate<U, V>>::construct(object, *args, *args_2);
        MakeGarbageCollectedTraitBase::<T>::mark_object_as_fully_constructed(object as *const rt::c_void);
        object
    }

    #[inline]
    pub unsafe fn call_allocation_handle_2_2<U: Copy>(handle: *mut AllocationHandle, args: *mut *mut U) -> *mut T
    where
        T: RegisteredIndex_2 + ConstructWithInspector<U>,
        EnsureGCInfoIndexTraitDispatchTrue<T>: Call_2,
    {
        let memory = MakeGarbageCollectedTraitBase::<T>::allocate_usize_2(handle, size_of::<T>());
        let object = memory as *mut T;
        <T as ConstructWithInspector<U>>::construct(object, *args);
        MakeGarbageCollectedTraitBase::<T>::mark_object_as_fully_constructed(object as *const rt::c_void);
        object
    }

    #[inline]
    pub unsafe fn call_ref<U: Copy, V: Copy, W: Copy>(
        handle: *mut AllocationHandle,
        args: *mut U,
        args_2: *mut V,
        args_3: *mut W,
    ) -> *mut T
    where
        T: RegisteredIndex_2 + ConstructWithFd<U, V, W>,
        EnsureGCInfoIndexTraitDispatchTrue<T>: Call_2,
    {
        let memory = MakeGarbageCollectedTraitBase::<T>::allocate_2(handle, size_of::<T>());
        let object = memory as *mut T;
        <T as ConstructWithFd<U, V, W>>::construct(object, *args, *args_2, *args_3);
        MakeGarbageCollectedTraitBase::<T>::mark_object_as_fully_constructed(object as *const rt::c_void);
        object
    }

    #[inline]
    pub unsafe fn call_with_additional_bytes(handle: *mut AllocationHandle, additional_bytes: AdditionalBytes) -> *mut T
    where
        T: RegisteredIndex,
        EnsureGCInfoIndexTraitDispatch<T>: gc_info::Call,
    {
        let size_to_allocate: usize = size_of::<T>() + additional_bytes.value as usize;
        let memory = MakeGarbageCollectedTraitBase::<T>::allocate::<
            AllocationDispatcher<T, { CanContainMixins::No as i32 }>,
            0,
        >(handle, size_to_allocate);
        let object = memory as *mut T;
        MakeGarbageCollectedTraitBase::<T>::mark_object_as_fully_constructed(object as *const rt::c_void);
        object
    }

    #[inline]
    pub unsafe fn call_with_additional_bytes_allocation_handle(
        handle: *mut AllocationHandle,
        additional_bytes: AdditionalBytes,
    ) -> *mut T
    where
        T: RegisteredIndex_2 + New_2_2,
        EnsureGCInfoIndexTraitDispatchTrue<T>: Call_2,
    {
        let size_to_allocate: usize = size_of::<T>() + additional_bytes.value as usize;
        let memory = MakeGarbageCollectedTraitBase::<T>::allocate_2(handle, size_to_allocate);
        let object = rt::new_at(memory as *mut T, <T as New_2_2>::new());
        MakeGarbageCollectedTraitBase::<T>::mark_object_as_fully_constructed(object as *const rt::c_void);
        object
    }
}

impl MakeGarbageCollectedTrait<CppGCManagedWrapper> {
    #[inline]
    pub unsafe fn call_usize_ref<T: Copy>(
        handle: *mut AllocationHandle,
        args: *const ManagedTypeId,
        args_2: *mut usize,
        args_3: *mut *mut shared_ptr<T>,
        args_4: Option<unsafe extern "C" fn(*mut rt::c_void)>,
        args_5: *mut *mut Isolate,
        args_6: *mut shared_ptr<bool>,
    ) -> *mut CppGCManagedWrapper {
        let memory =
            MakeGarbageCollectedTraitBase::<CppGCManagedWrapper>::allocate_2(handle, size_of::<CppGCManagedWrapper>());
        let object = memory as *mut CppGCManagedWrapper;
        CppGCManagedWrapper::construct(
            object,
            *args,
            *args_2,
            *args_3 as *mut rt::c_void,
            args_4,
            *args_5,
            <shared_ptr<bool>>::new_move(args_6),
        );
        MakeGarbageCollectedTraitBase::<CppGCManagedWrapper>::mark_object_as_fully_constructed(
            object as *const rt::c_void,
        );
        object
    }
}

pub trait ConstructWithInspector<T>: Sized {
    unsafe fn construct(this: *mut Self, inspector: *mut T);
}

pub trait ConstructWithIsolate_2<T, U>: Sized {
    unsafe fn construct(this: *mut Self, isolate: *mut T, object: U);
}

pub trait New_2_2: Sized {
    unsafe fn new() -> Self;
}

pub trait ConstructWithObject<T>: Sized {
    unsafe fn construct(this: *mut Self, object: *mut T);
}

pub trait ConstructWithAllocationHandle: Sized {
    unsafe fn construct(this: *mut Self, allocation_handle: *mut AllocationHandle);
}

pub trait Construct_3: Sized {
    unsafe fn construct(this: *mut Self);
}

pub trait Construct_2_2: Sized {
    unsafe fn construct(this: *mut Self);
}

impl<U: Copy, V: Copy, T: Copy, W: Copy, X: Copy> CallWithHandleIsolate<*mut *mut U, *mut V, T, *mut W, X>
    for MakeGarbageCollectedTrait<T>
where
    T: RegisteredIndex + ConstructWithIsolate_2<U, V>,
    EnsureGCInfoIndexTraitDispatch<T>: gc_info::Call,
{
    #[inline(always)]
    unsafe fn call(handle: *mut AllocationHandle, args: *mut *mut U, args_2: *mut V) -> *mut T {
        MakeGarbageCollectedTrait::<T>::call_7::<U, V>(handle, args, args_2)
    }
}

impl<U: Copy, V: Copy, W: Copy, T: Copy> CallWithHandleIsolateObject<U, V, W, T, *mut U, *mut V, *mut W>
    for MakeGarbageCollectedTrait<T>
where
    T: RegisteredIndex_2 + ConstructWithFd<U, V, W>,
    EnsureGCInfoIndexTraitDispatchTrue<T>: Call_2,
{
    #[inline(always)]
    unsafe fn call(handle: *mut AllocationHandle, args: *mut U, args_2: *mut V, args_3: *mut W) -> *mut T {
        MakeGarbageCollectedTrait::<T>::call_ref::<U, V, W>(handle, args, args_2, args_3)
    }
}

/// Constructs a managed object of type T where T transitively inherits from
/// GarbageCollected.
///
/// \param args List of arguments with which an instance of T will be
///  constructed.
/// \returns an instance of type T.
#[inline(always)]
pub unsafe fn make_garbage_collected_2_2<T: Copy>(handle: *mut AllocationHandle) -> *mut T
where
    T: RegisteredIndex_2 + New_2_2,
    EnsureGCInfoIndexTraitDispatchTrue<T>: Call_2,
{
    let object = MakeGarbageCollectedTrait::<T>::call_3_2(handle);
    object
}

#[inline(always)]
pub unsafe fn make_garbage_collected<T: Copy, U: Copy, const N: usize>(handle: *mut AllocationHandle) -> *mut T
where
    U: Invoke<N>,
    T: New,
{
    let object = MakeGarbageCollectedTrait::<T>::call::<U, N>(handle);
    object
}

#[inline(always)]
pub unsafe fn make_garbage_collected_4<T: Copy>(handle: *mut AllocationHandle, args: *mut AllocationHandle) -> *mut T
where
    T: RegisteredIndex + ConstructWithAllocationHandle,
    EnsureGCInfoIndexTraitDispatch<T>: gc_info::Call,
{
    let object = MakeGarbageCollectedTrait::<T>::call_allocation_handle_2(handle, args);
    object
}

#[inline(always)]
pub unsafe fn make_garbage_collected_allocation_handle_3<T: Copy, const N: i32>(handle: *mut AllocationHandle) -> *mut T
where
    AllocationDispatcher<T, N>: Invoke<0>,
    T: Construct_3,
{
    let object = MakeGarbageCollectedTrait::<T>::call_4::<N>(handle);
    object
}

#[inline(always)]
pub unsafe fn make_garbage_collected_10<T: Copy, U: Copy, const N: usize>(handle: *mut AllocationHandle) -> *mut T
where
    T: RegisteredIndex,
    EnsureGCInfoIndexTraitDispatch<T>: gc_info::Call,
{
    let object = MakeGarbageCollectedTrait::<T>::call_9::<U, N>(handle);
    object
}

#[inline(always)]
pub unsafe fn make_garbage_collected_7<T: Copy>(handle: *mut AllocationHandle) -> *mut T
where
    T: RegisteredIndex_2 + Construct,
    EnsureGCInfoIndexTraitDispatchTrue<T>: Call_2,
{
    let object = MakeGarbageCollectedTrait::<T>::call_7_2(handle);
    object
}

#[inline(always)]
pub unsafe fn make_garbage_collected_allocation_handle_5<T: Copy>(handle: *mut AllocationHandle) -> *mut T
where
    T: RegisteredIndex_2 + New_2,
    EnsureGCInfoIndexTraitDispatchTrue<T>: Call_2,
{
    let object = MakeGarbageCollectedTrait::<T>::call_6(handle);
    object
}

#[inline(always)]
pub unsafe fn make_garbage_collected_ref<T: Copy, T_2: Copy>(handle: *mut AllocationHandle, args: *mut T) -> *mut T_2
where
    T_2: RegisteredIndex_2 + NewWithAllocationHandle<T>,
    EnsureGCInfoIndexTraitDispatchTrue<T_2>: Call_2,
{
    let object = MakeGarbageCollectedTrait::<T_2>::call_allocation_handle_ref_2::<T>(handle, args);
    object
}

#[inline(always)]
pub unsafe fn make_garbage_collected_2<T: Copy, T_2: Copy>(handle: *mut AllocationHandle, args: *mut *mut T) -> *mut T_2
where
    T_2: RegisteredIndex + ConstructWithObject<T>,
    EnsureGCInfoIndexTraitDispatch<T_2>: gc_info::Call,
{
    let object = MakeGarbageCollectedTrait::<T_2>::call_allocation_handle::<T>(handle, args);
    object
}

#[inline(always)]
pub unsafe fn make_garbage_collected_4_2<T: Copy>(handle: *mut AllocationHandle) -> *mut T
where
    T: RegisteredIndex_2 + Construct_2_2,
    EnsureGCInfoIndexTraitDispatchTrue<T>: Call_2,
{
    let object = MakeGarbageCollectedTrait::<T>::call_6_2(handle);
    object
}

#[inline(always)]
pub unsafe fn make_garbage_collected_move<Args0: Copy, Args1: Copy, T: Copy, U: Copy>(
    handle: *mut AllocationHandle,
    args: *mut Args0,
    args_2: *mut Args1,
) -> *mut T
where
    T: RegisteredIndex + ConstructWithCallbackRegisterInConstructionObjectClosure<Args0, Args1, U>,
    EnsureGCInfoIndexTraitDispatch<T>: gc_info::Call,
{
    let object = MakeGarbageCollectedTrait::<T>::call_move::<Args0, Args1, U>(handle, args, args_2);
    object
}

#[inline(always)]
pub unsafe fn make_garbage_collected_allocation_handle_3_2<T: Copy, U: Copy, T_2: Copy>(
    handle: *mut AllocationHandle,
    args: *mut *mut T,
    args_2: *mut U,
) -> *mut T_2
where
    T_2: RegisteredIndex_2 + ConstructWithIsolate<T, U>,
    EnsureGCInfoIndexTraitDispatchTrue<T_2>: Call_2,
{
    let object = MakeGarbageCollectedTrait::<T_2>::call_12::<T, U>(handle, args, args_2);
    object
}

#[inline(always)]
pub unsafe fn make_garbage_collected_allocation_handle_6<T: Copy, U: Copy>(handle: *mut AllocationHandle) -> *mut T
where
    T: RegisteredIndex + New,
    EnsureGCInfoIndexTraitDispatch<T>: gc_info::Call,
    U: Call<T>,
{
    let object =
        MakeGarbageCollectedTrait::<T>::call::<AllocationDispatcher<T, { CanContainMixins::No as i32 }>, 0>(handle);
    <U as Call<T>>::call(object);
    object
}

#[inline(always)]
pub unsafe fn make_garbage_collected_15<T: Copy, T_2: Copy>(
    handle: *mut AllocationHandle,
    args: *mut *mut T,
) -> *mut T_2
where
    T_2: RegisteredIndex_2 + ConstructWithInspector<T>,
    EnsureGCInfoIndexTraitDispatchTrue<T_2>: Call_2,
{
    let object = MakeGarbageCollectedTrait::<T_2>::call_allocation_handle_2_2::<T>(handle, args);
    object
}

#[inline(always)]
pub unsafe fn make_garbage_collected_fn<T: Copy>(
    handle: *mut AllocationHandle,
    args: *const ManagedTypeId,
    args_2: *mut usize,
    args_3: *mut *mut shared_ptr<T>,
    args_4: Option<unsafe extern "C" fn(*mut rt::c_void)>,
    args_5: *mut *mut Isolate,
    args_6: *mut shared_ptr<bool>,
) -> *mut CppGCManagedWrapper {
    let object = MakeGarbageCollectedTrait::<CppGCManagedWrapper>::call_usize_ref::<T>(
        handle, args, args_2, args_3, args_4, args_5, args_6,
    );
    object
}

rt::forward!(*mut AllocationHandle as MakeGarbageCollected<ExternalStringResourceWrapper>: make_garbage_collected(handle: Self) -> *mut ExternalStringResourceWrapper = make_garbage_collected_2_2::<ExternalStringResourceWrapper>);

/// Constructs a managed object of type T where T transitively inherits from
/// GarbageCollected. Created objects will have additional bytes appended to
/// it. Allocated memory would suffice for `sizeof(T) + additional_bytes`.
///
/// \param additional_bytes Denotes how many bytes to append to T.
/// \param args List of arguments with which an instance of T will be
///  constructed.
/// \returns an instance of type T.
#[inline(always)]
pub unsafe fn make_garbage_collected_with_additional_bytes<T: Copy>(
    handle: *mut AllocationHandle,
    additional_bytes: AdditionalBytes,
) -> *mut T
where
    T: RegisteredIndex,
    EnsureGCInfoIndexTraitDispatch<T>: gc_info::Call,
{
    let object = MakeGarbageCollectedTrait::<T>::call_with_additional_bytes(handle, additional_bytes);
    object
}

#[inline(always)]
pub unsafe fn make_garbage_collected_with_additional_bytes_2<T: Copy>(
    handle: *mut AllocationHandle,
    additional_bytes: AdditionalBytes,
) -> *mut T
where
    T: RegisteredIndex_2 + New_2_2,
    EnsureGCInfoIndexTraitDispatchTrue<T>: Call_2,
{
    let object = MakeGarbageCollectedTrait::<T>::call_with_additional_bytes_allocation_handle(handle, additional_bytes);
    object
}
