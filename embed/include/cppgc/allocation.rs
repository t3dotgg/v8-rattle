// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From include/cppgc/allocation.h
// What libv8.so has in another form than include/cppgc/allocation.rs, or alone.

use super::*;

impl<GCInfoType: Copy> AllocationDispatcher<GCInfoType, { CanContainMixins::No as i32 }> {
    #[inline]
    pub unsafe fn invoke(handle: Ptr<AllocationHandle>, size: usize) -> Ptr<rt::c_void>
    where
        GCInfoTrait<GCInfoType>: Index,
    {
        MakeGarbageCollectedTraitInternal::allocate(handle, size, <GCInfoTrait<GCInfoType> as Index>::index())
    }
}

impl<GCInfoType: Copy> AllocationDispatcher<GCInfoType, { CanContainMixins::Yes as i32 }> {
    #[inline]
    pub unsafe fn invoke_2(handle: Ptr<AllocationHandle>, size: usize) -> Ptr<rt::c_void>
    where
        GCInfoTrait<GCInfoType>: Index_2,
    {
        MakeGarbageCollectedTraitInternal::allocate_with_mixin_tag(
            handle,
            size,
            <GCInfoTrait<GCInfoType> as Index_2>::index(),
            MakeGarbageCollectedTraitInternal::MIXIN_TAG,
        )
    }
}

impl<GCInfoType: Copy> AllocationDispatcherVoid<GCInfoType> {
    #[inline]
    pub unsafe fn invoke(handle: Ptr<AllocationHandle>, size: usize) -> Ptr<rt::c_void>
    where
        GCInfoTrait<GCInfoType>: Index_4,
    {
        MakeGarbageCollectedTraitInternal::allocate_align_val_t(
            handle,
            size,
            16,
            <GCInfoTrait<GCInfoType> as Index_4>::index(),
        )
    }
}

impl<GCInfoType: Copy, CustomSpace: Copy> AllocationDispatcher_2<GCInfoType, CustomSpace> {
    #[inline]
    pub unsafe fn invoke<const N: usize>(handle: Ptr<AllocationHandle>, size: usize) -> Ptr<rt::c_void>
    where
        GCInfoTrait<GCInfoType>: Index_3,
    {
        MakeGarbageCollectedTraitInternal::allocate_with_space_index(
            handle,
            size,
            <GCInfoTrait<GCInfoType> as Index_3>::index(),
            CustomSpaceIndex::new(N),
        )
    }
}

pub trait Index: Sized {
    unsafe fn index() -> u16;
}

pub trait Index_2: Sized {
    unsafe fn index() -> u16;
}

impl<GCInfoType: Copy> Invoke<0> for AllocationDispatcher<GCInfoType, { CanContainMixins::No as i32 }>
where
    GCInfoTrait<GCInfoType>: Index,
{
    #[inline(always)]
    unsafe fn invoke(handle: Ptr<AllocationHandle>, size: usize) -> Ptr<rt::c_void> {
        AllocationDispatcher::<GCInfoType, { CanContainMixins::No as i32 }>::invoke(handle, size)
    }
}

impl<GCInfoType: Copy> Invoke<0> for AllocationDispatcher<GCInfoType, { CanContainMixins::Yes as i32 }>
where
    GCInfoTrait<GCInfoType>: Index_2,
{
    #[inline(always)]
    unsafe fn invoke(handle: Ptr<AllocationHandle>, size: usize) -> Ptr<rt::c_void> {
        AllocationDispatcher::<GCInfoType, { CanContainMixins::Yes as i32 }>::invoke_2(handle, size)
    }
}

pub trait Index_4: Sized {
    unsafe fn index() -> u16;
}

impl<GCInfoType: Copy> Invoke<0> for AllocationDispatcherVoid<GCInfoType>
where
    GCInfoTrait<GCInfoType>: Index_4,
{
    #[inline(always)]
    unsafe fn invoke(handle: Ptr<AllocationHandle>, size: usize) -> Ptr<rt::c_void> {
        AllocationDispatcherVoid::<GCInfoType>::invoke(handle, size)
    }
}

pub trait Index_3: Sized {
    unsafe fn index() -> u16;
}

impl<GCInfoType: Copy, CustomSpace: Copy, const N: usize> Invoke<N> for AllocationDispatcher_2<GCInfoType, CustomSpace>
where
    GCInfoTrait<GCInfoType>: Index_3,
{
    #[inline(always)]
    unsafe fn invoke(handle: Ptr<AllocationHandle>, size: usize) -> Ptr<rt::c_void> {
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
    pub unsafe fn allocate<U: Copy, const N: usize>(handle: Ptr<AllocationHandle>, size: usize) -> Ptr<rt::c_void>
    where
        U: Invoke<N>,
    {
        <U as Invoke<N>>::invoke(handle, size)
    }
}

pub trait Invoke<const N: usize>: Sized {
    unsafe fn invoke(handle: Ptr<AllocationHandle>, size: usize) -> Ptr<rt::c_void>;
}

impl<T: Copy> MakeGarbageCollectedTrait<T> {
    #[inline]
    pub unsafe fn call_allocation_handle_4(handle: Ptr<AllocationHandle>) -> Ptr<T>
    where
        GCInfoTrait<T>: Index,
        T: New_2,
    {
        let memory = MakeGarbageCollectedTraitBase::<T>::allocate::<
            AllocationDispatcher<T, { CanContainMixins::No as i32 }>,
            0,
        >(handle, size_of::<T>());
        let object = memory.cast::<T>();
        _ = <T as New_2>::new();
        MakeGarbageCollectedTraitBase::<T>::mark_object_as_fully_constructed(object.cast());
        object
    }

    #[inline]
    pub unsafe fn call_ref_2<U: Copy>(handle: Ptr<AllocationHandle>, args: Ptr<U>) -> Ptr<T>
    where
        GCInfoTrait<T>: Index,
        T: NewWithAllocationHandle<U>,
    {
        let memory = MakeGarbageCollectedTraitBase::<T>::allocate::<
            AllocationDispatcher<T, { CanContainMixins::No as i32 }>,
            0,
        >(handle, size_of::<T>());
        let object = rt::new_at(memory.cast::<T>(), <T as NewWithAllocationHandle<U>>::new(*args));
        MakeGarbageCollectedTraitBase::<T>::mark_object_as_fully_constructed(object.cast());
        object
    }

    #[inline]
    pub unsafe fn call_with_additional_bytes(handle: Ptr<AllocationHandle>, additional_bytes: AdditionalBytes) -> Ptr<T>
    where
        GCInfoTrait<T>: Index,
    {
        let size_to_allocate: usize = size_of::<T>().wrapping_add(additional_bytes.value as usize);
        let memory = MakeGarbageCollectedTraitBase::<T>::allocate::<
            AllocationDispatcher<T, { CanContainMixins::No as i32 }>,
            0,
        >(handle, size_to_allocate);
        let object = memory.cast::<T>();
        MakeGarbageCollectedTraitBase::<T>::mark_object_as_fully_constructed(object.cast());
        object
    }

    #[inline]
    pub unsafe fn call_with_additional_bytes_allocation_handle(
        handle: Ptr<AllocationHandle>,
        additional_bytes: AdditionalBytes,
    ) -> Ptr<T>
    where
        GCInfoTrait<T>: Index,
        T: New,
    {
        let size_to_allocate: usize = size_of::<T>().wrapping_add(additional_bytes.value as usize);
        let memory = MakeGarbageCollectedTraitBase::<T>::allocate::<
            AllocationDispatcher<T, { CanContainMixins::No as i32 }>,
            0,
        >(handle, size_to_allocate);
        let object = rt::new_at(memory.cast::<T>(), <T as New>::new());
        MakeGarbageCollectedTraitBase::<T>::mark_object_as_fully_constructed(object.cast());
        object
    }
}

impl MakeGarbageCollectedTrait<CppGCManagedWrapper> {
    #[inline]
    pub unsafe fn call_managed_type_id<T: Copy>(
        handle: Ptr<AllocationHandle>,
        args: Ptr<ManagedTypeId>,
        args_2: Ptr<usize>,
        args_3: Ptr<Ptr<shared_ptr<T>>>,
        args_4: Option<unsafe extern "C" fn(*mut rt::c_void)>,
        args_5: Ptr<Ptr<Isolate>>,
        args_6: Ptr<shared_ptr<bool>>,
    ) -> Ptr<CppGCManagedWrapper> {
        let memory = MakeGarbageCollectedTraitBase::<CppGCManagedWrapper>::allocate::<
            AllocationDispatcher<CppGCManagedWrapper, { CanContainMixins::No as i32 }>,
            0,
        >(handle, size_of::<CppGCManagedWrapper>());
        let object = memory.cast::<CppGCManagedWrapper>();
        object.construct(*args, *args_2, (*args_3).cast(), args_4, *args_5, shared_ptr::new_move(args_6));
        MakeGarbageCollectedTraitBase::<CppGCManagedWrapper>::mark_object_as_fully_constructed(object.cast());
        object
    }
}

#[inline(always)]
pub unsafe fn make_garbage_collected_ref<T_2: Copy, T: Copy>(handle: Ptr<AllocationHandle>, args: Ptr<T>) -> Ptr<T_2>
where
    GCInfoTrait<T_2>: Index,
    T_2: NewWithAllocationHandle<T>,
{
    let object = MakeGarbageCollectedTrait::<T_2>::call_ref_2::<T>(handle, args);
    object
}

#[inline(always)]
pub unsafe fn make_garbage_collected_2<T: Copy, U: Copy>(handle: Ptr<AllocationHandle>) -> Ptr<T>
where
    GCInfoTrait<T>: Index,
    T: New,
    U: CallWithObject<T>,
{
    let object =
        MakeGarbageCollectedTrait::<T>::call::<AllocationDispatcher<T, { CanContainMixins::No as i32 }>, 0>(handle);
    <U as CallWithObject<T>>::call(object);
    object
}

#[inline(always)]
pub unsafe fn make_garbage_collected_shared_ptr<T: Copy>(
    handle: Ptr<AllocationHandle>,
    args: Ptr<ManagedTypeId>,
    args_2: Ptr<usize>,
    args_3: Ptr<Ptr<shared_ptr<T>>>,
    args_4: Option<unsafe extern "C" fn(*mut rt::c_void)>,
    args_5: Ptr<Ptr<Isolate>>,
    args_6: Ptr<shared_ptr<bool>>,
) -> Ptr<CppGCManagedWrapper> {
    let object = MakeGarbageCollectedTrait::call_managed_type_id(handle, args, args_2, args_3, args_4, args_5, args_6);
    object
}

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
    handle: Ptr<AllocationHandle>,
    additional_bytes: AdditionalBytes,
) -> Ptr<T>
where
    GCInfoTrait<T>: Index,
{
    let object = MakeGarbageCollectedTrait::<T>::call_with_additional_bytes(handle, additional_bytes);
    object
}

#[inline(always)]
pub unsafe fn make_garbage_collected_with_additional_bytes_2<T: Copy>(
    handle: Ptr<AllocationHandle>,
    additional_bytes: AdditionalBytes,
) -> Ptr<T>
where
    GCInfoTrait<T>: Index,
    T: New,
{
    let object = MakeGarbageCollectedTrait::<T>::call_with_additional_bytes_allocation_handle(handle, additional_bytes);
    object
}
