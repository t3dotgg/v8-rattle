//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__vector/comparison.h, third_party/libc++/src/include/__vector/erase.h, third_party/libc++/src/include/__vector/layout.h, third_party/libc++/src/include/__vector/swap.h, third_party/libc++/src/include/__vector/vector.h, third_party/libc++/src/include/__vector/vector_bool.h
// What libv8.so has in another form than lib/vector.rs, or alone.

use super::*;
use crate::lib::algorithm::move_fn;
use crate::lib::iterator::{WrapIterFnPtr, eq_wrap_iter_ptr_fn, sub_wrap_iter_fn};
use crate::lib::memory::{AllocationResultFnPtr, DestroyAt, __uninitialized_allocator_copy_fn};
use crate::lib::split_buffer::{SplitBufferFnAllocator, SplitBufferSizeLayoutFnAllocator};
use crate::lib::tuple::TupleFlagPtr;
use crate::lib::utility::{ExceptionGuardNoexceptionsDestroyVector_4, PairFn_3};
#[cfg(feature = "v8")]
use crate::include::v8_callbacks::{GCCallbackFlags, GCType};
#[cfg(feature = "v8")]
use crate::src::flags::flags_impl;
#[cfg(feature = "v8")]
use crate::src::heap::gc_callbacks::GCCallbacksInSafepointGCType;
#[cfg(feature = "v8")]
use crate::src::regexp::regexp_flags::Flag;

#[inline]
pub unsafe fn erase_if<_Tp: Copy, T: Copy>(
    __c: *mut vector<_Tp, allocator<_Tp>>,
    __pred: impl Fn(T) -> bool + Copy,
) -> usize
where
    *mut _Tp: DestroyAt<(), 0>,
    _Tp: OpAssign<*mut _Tp, (), (), ()>,
    __wrap_iter<*mut _Tp>: RemoveIf<T>,
{
    let old_size = vector::size(__c);
    vector::<_Tp, allocator<_Tp>>::erase_wrap_iter_ptr___wrap_iter(
        __c,
        __wrap_iter::from_ptr(<__wrap_iter<*mut _Tp> as RemoveIf<T>>::remove_if(
            vector::begin_mut(__c),
            vector::end_mut(__c),
            __pred,
        )),
        __wrap_iter::from_ptr(vector::end_mut(__c)),
    );
    old_size.wrapping_sub(vector::size(__c))
}

pub type VectorLayoutFn_2 = __vector_layout<
    PairFn_3<
        Option<unsafe extern "C" fn(*mut v8_isolate::Isolate, *mut EmbedderGraph, *mut rt::c_void)>,
        *mut rt::c_void,
    >,
    AllocatorFnPair,
>;

pub type VectorLayoutFn_3 = __vector_layout<
    PairFn_3<Option<unsafe extern "C" fn(*mut v8_isolate::Isolate, *mut rt::c_void)>, *mut rt::c_void>,
    allocator<PairFn_3<Option<unsafe extern "C" fn(*mut v8_isolate::Isolate, *mut rt::c_void)>, *mut rt::c_void>>,
>;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct VectorLayoutFn_4 {
    pub __begin: *mut Option<unsafe extern "C" fn(*mut v8_isolate::Isolate)>,
    pub __size: usize,
    pub __capacity: usize,
}

impl<_Tp: Copy> __vector_layout<_Tp, allocator<_Tp>> {
    #[inline]
    pub unsafe fn __relocate_split_buffer_2(this: *mut Self, __buffer: *mut __split_buffer<_Tp>)
    where
        *mut _Tp: DestroyAt<(), 0>,
        _Tp: Ctor<*mut _Tp, 0, (), (), (), (), (), (), (), (), (), ()>,
    {
        __split_buffer_size_layout::<__split_buffer<_Tp>, _Tp>::__relocate_ptr_2(
            __buffer as *mut __split_buffer_size_layout<__split_buffer<_Tp>, _Tp>,
            &raw mut (*this).__begin,
            &raw mut (*this).__size,
            &raw mut (*this).__capacity,
        );
    }

    #[inline]
    pub unsafe fn __relocate_split_buffer(this: *mut Self, __buffer: *mut __split_buffer<_Tp>)
    where
        *mut _Tp: DestroyAt<(), 0>,
        _Tp: NewWithZone<*mut _Tp, (), false, (), (), false>,
    {
        __split_buffer_size_layout::<__split_buffer<_Tp>, _Tp>::__relocate_ptr(
            __buffer as *mut __split_buffer_size_layout<__split_buffer<_Tp>, _Tp>,
            &raw mut (*this).__begin,
            &raw mut (*this).__size,
            &raw mut (*this).__capacity,
        );
    }

    #[inline]
    pub unsafe fn __relocate_split_buffer_4(this: *mut Self, __buffer: *mut __split_buffer<_Tp>)
    where
        _Tp: Ctor<*mut _Tp, 0, (), (), (), (), (), (), (), (), (), ()>,
        *mut _Tp: DestroyAt<(), 0>,
    {
        __split_buffer_size_layout::<__split_buffer<_Tp>, _Tp>::__relocate_ptr_5(
            __buffer as *mut __split_buffer_size_layout<__split_buffer<_Tp>, _Tp>,
            &raw mut (*this).__begin,
            &raw mut (*this).__size,
            &raw mut (*this).__capacity,
        );
    }

    #[inline]
    pub unsafe fn __relocate_split_buffer_3(this: *mut Self, __buffer: *mut __split_buffer<_Tp>)
    where
        _Tp: Ctor<*mut _Tp, 0, (), (), (), (), (), (), (), (), (), ()>,
        *mut _Tp: DestroyAt<(), 0>,
    {
        __split_buffer_size_layout::<__split_buffer<_Tp>, _Tp>::__relocate_ptr_4(
            __buffer as *mut __split_buffer_size_layout<__split_buffer<_Tp>, _Tp>,
            &raw mut (*this).__begin,
            &raw mut (*this).__size,
            &raw mut (*this).__capacity,
        );
    }

    #[inline]
    pub unsafe fn __relocate_split_buffer_9<const N: usize>(this: *mut Self, __buffer: *mut __split_buffer<_Tp>)
    where
        _Tp: Ctor<*mut _Tp, N, (), (), (), (), (), (), (), (), (), ()>,
        *mut _Tp: DestroyAt<(), 0>,
    {
        __split_buffer_size_layout::<__split_buffer<_Tp>, _Tp>::__relocate_ptr_9::<N>(
            __buffer as *mut __split_buffer_size_layout<__split_buffer<_Tp>, _Tp>,
            &raw mut (*this).__begin,
            &raw mut (*this).__size,
            &raw mut (*this).__capacity,
        );
    }

    #[inline]
    pub unsafe fn __relocate_with_pivot_split_buffer_ref_3(
        this: *mut Self,
        __buffer: *mut __split_buffer<_Tp>,
        __pivot: *mut _Tp,
    ) -> *mut _Tp
    where
        *mut _Tp: DestroyAt<(), 0>,
        _Tp: Ctor<*mut _Tp, 0, (), (), (), (), (), (), (), (), (), ()>,
    {
        let result = __split_buffer_size_layout::<__split_buffer<_Tp>, _Tp>::__relocate_with_pivot_ptr_2(
            __buffer as *mut __split_buffer_size_layout<__split_buffer<_Tp>, _Tp>,
            __pivot,
            &raw mut (*this).__begin,
            &raw mut (*this).__size,
            &raw mut (*this).__capacity,
        );
        result
    }

    #[inline]
    pub unsafe fn __relocate_with_pivot_split_buffer_ref_2(
        this: *mut Self,
        __buffer: *mut __split_buffer<_Tp>,
        __pivot: *mut _Tp,
    ) -> *mut _Tp
    where
        *mut _Tp: DestroyAt<(), 0>,
        _Tp: NewWithZone<*mut _Tp, (), false, (), (), false>,
    {
        let result = __split_buffer_size_layout::<__split_buffer<_Tp>, _Tp>::__relocate_with_pivot_ptr(
            __buffer as *mut __split_buffer_size_layout<__split_buffer<_Tp>, _Tp>,
            __pivot,
            &raw mut (*this).__begin,
            &raw mut (*this).__size,
            &raw mut (*this).__capacity,
        );
        result
    }
}

impl VectorLayoutFn_4 {
    #[inline]
    pub unsafe fn new() -> Self { Self { __begin: ptr::null_mut(), __size: 0, __capacity: 0 } }

    #[inline]
    pub unsafe fn with_allocator(__a: allocator<Option<unsafe extern "C" fn(*mut v8_isolate::Isolate)>>) -> Self {
        Self { __begin: ptr::null_mut(), __size: 0, __capacity: 0 }
    }

    /// Returns a reference to the stored allocator.
    #[inline]
    pub unsafe fn __alloc_mut(
        this: *mut Self,
    ) -> *mut allocator<Option<unsafe extern "C" fn(*mut v8_isolate::Isolate)>> {
        &raw mut (*this).__begin as *mut allocator<Option<unsafe extern "C" fn(*mut v8_isolate::Isolate)>>
    }

    #[inline]
    pub unsafe fn __alloc(
        this: *const Self,
    ) -> *const allocator<Option<unsafe extern "C" fn(*mut v8_isolate::Isolate)>> {
        &raw const (*this).__begin as *const allocator<Option<unsafe extern "C" fn(*mut v8_isolate::Isolate)>>
    }

    /// Returns a pointer to the beginning of the buffer.
    ///
    /// `__begin_ptr()` is not called `data()` because `vector::data()` returns `T*`, but `__begin_`
    /// is allowed to be a fancy pointer.
    #[inline]
    pub unsafe fn __begin_ptr_mut(this: *mut Self) -> *mut Option<unsafe extern "C" fn(*mut v8_isolate::Isolate)> {
        (*this).__begin
    }

    #[inline]
    pub unsafe fn __begin_ptr(this: *const Self) -> *const Option<unsafe extern "C" fn(*mut v8_isolate::Isolate)> {
        (*this).__begin
    }

    #[inline]
    pub unsafe fn __change_size(this: *mut Self, __more: isize) {
        (*this).__size = (*this).__size.wrapping_add(__more as usize);
    }

    /// Sets the member pointing to the first element in the vector to `__new_begin`, the member used
    /// to obtain the vector's bound to the equivalent of `__new_size`, and the member that represents
    /// the vector's capacity to the equivalent to `__new_capacity`.
    #[inline]
    pub unsafe fn __set_layout(
        this: *mut Self,
        __new_begin: *mut Option<unsafe extern "C" fn(*mut v8_isolate::Isolate)>,
        __new_size: usize,
        __new_capacity: usize,
    ) {
        (*this).__begin = __new_begin;
        (*this).__size = __new_size;
        (*this).__capacity = __new_capacity;
    }

    /// Sets the member used to obtain the vector's bound to the equivalent of `__ptr`.
    #[inline]
    pub unsafe fn __set_bound_using_pointer(
        this: *mut Self,
        __ptr: *mut Option<unsafe extern "C" fn(*mut v8_isolate::Isolate)>,
    ) {
        (*this).__size = rt::ptr_diff(__ptr, (*this).__begin) as usize;
    }

    #[inline]
    pub unsafe fn __relocate(this: *mut Self, __buffer: *mut SplitBufferFnAllocator) {
        SplitBufferSizeLayoutFnAllocator::__relocate(
            __buffer as *mut SplitBufferSizeLayoutFnAllocator,
            &raw mut (*this).__begin,
            &raw mut (*this).__size,
            &raw mut (*this).__capacity,
        );
    }

    #[inline]
    pub unsafe fn __size(this: *const Self) -> usize { (*this).__size }

    #[inline]
    pub unsafe fn __capacity(this: *const Self) -> usize { (*this).__capacity }

    #[inline]
    pub unsafe fn __empty(this: *const Self) -> bool { (*this).__size == 0 }

    #[inline]
    pub unsafe fn __end_ptr_mut(this: *mut Self) -> *mut Option<unsafe extern "C" fn(*mut v8_isolate::Isolate)> {
        (*this).__begin.add((*this).__size)
    }

    #[inline]
    pub unsafe fn __end_ptr(this: *const Self) -> *const Option<unsafe extern "C" fn(*mut v8_isolate::Isolate)> {
        (*this).__begin.add((*this).__size)
    }
}

impl<_Tp: Copy, _Allocator: Copy> __vector_layout<_Tp, _Allocator> {
    #[inline]
    pub unsafe fn __alloc_mut(this: *mut Self) -> *mut _Allocator { &raw mut (*this).__begin as *mut _Allocator }

    #[inline]
    pub unsafe fn __begin_ptr_mut(this: *mut Self) -> *mut _Tp { (*this).__begin }

    #[inline]
    pub unsafe fn __set_layout(this: *mut Self, __new_begin: *mut _Tp, __new_size: usize, __new_capacity: usize) {
        (*this).__begin = __new_begin;
        (*this).__size = __new_size;
        (*this).__capacity = __new_capacity;
    }

    #[inline]
    pub unsafe fn __set_bound_using_pointer(this: *mut Self, __ptr: *mut _Tp) {
        (*this).__size = rt::ptr_diff(__ptr, (*this).__begin) as usize;
    }
}

pub type VectorFn_2 = vector<
    PairFn_3<
        Option<unsafe extern "C" fn(*mut v8_isolate::Isolate, *mut EmbedderGraph, *mut rt::c_void)>,
        *mut rt::c_void,
    >,
    AllocatorFnPair,
>;

pub type VectorFn_3 = vector<
    PairFn_3<Option<unsafe extern "C" fn(*mut v8_isolate::Isolate, *mut rt::c_void)>, *mut rt::c_void>,
    allocator<PairFn_3<Option<unsafe extern "C" fn(*mut v8_isolate::Isolate, *mut rt::c_void)>, *mut rt::c_void>>,
>;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct VectorFn_4 {
    pub __layout: VectorLayoutFn_4,
}

impl<_Tp: Copy> vector_destroy_vector<_Tp, allocator<_Tp>, vector<_Tp, allocator<_Tp>>> {
    #[inline]
    pub unsafe fn call_5(this: *mut Self)
    where
        *mut _Tp: DestroyAt<(), 0>,
    {
        if !__vector_layout::__begin_ptr_mut(&raw mut (*(*this).__vec).__layout).is_null() {
            vector::<_Tp, allocator<_Tp>>::clear_2((*this).__vec);
            allocator_traits::deallocate(
                __vector_layout::__alloc_mut(&raw mut (*(*this).__vec).__layout),
                __vector_layout::__begin_ptr_mut(&raw mut (*(*this).__vec).__layout),
                vector::capacity((*this).__vec),
            );
        }
    }

    #[inline]
    pub unsafe fn call_2(this: *mut Self)
    where
        *mut _Tp: DestroyAt<(), 0>,
    {
        if !__vector_layout::__begin_ptr_mut(&raw mut (*(*this).__vec).__layout).is_null() {
            vector::<_Tp, allocator<_Tp>>::clear_5((*this).__vec);
            allocator_traits::<allocator<_Tp>>::deallocate_allocator(
                __vector_layout::__alloc_mut(&raw mut (*(*this).__vec).__layout),
                __vector_layout::__begin_ptr_mut(&raw mut (*(*this).__vec).__layout),
                vector::capacity((*this).__vec),
            );
        }
    }
}

impl<T: Copy>
    vector_destroy_vector<
        vector<T, allocator<T>>,
        allocator<vector<T, allocator<T>>>,
        vector<vector<T, allocator<T>>, allocator<vector<T, allocator<T>>>>,
    >
{
    #[inline]
    pub unsafe fn call_3(this: *mut Self)
    where
        *mut T: DestroyAt<(), 0>,
    {
        if !__vector_layout::__begin_ptr_mut(&raw mut (*(*this).__vec).__layout).is_null() {
            vector::<vector<T, allocator<T>>, allocator<vector<T, allocator<T>>>>::clear_3((*this).__vec);
            allocator_traits::deallocate(
                __vector_layout::__alloc_mut(&raw mut (*(*this).__vec).__layout),
                __vector_layout::__begin_ptr_mut(&raw mut (*(*this).__vec).__layout),
                vector::capacity((*this).__vec),
            );
        }
    }
}

impl
    vector_destroy_vector<
        Option<unsafe extern "C" fn(*mut v8_isolate::Isolate)>,
        allocator<Option<unsafe extern "C" fn(*mut v8_isolate::Isolate)>>,
        VectorFn_4,
    >
{
    #[inline]
    pub unsafe fn call_4(this: *mut Self) {
        if !VectorLayoutFn_4::__begin_ptr_mut(&raw mut (*(*this).__vec).__layout).is_null() {
            VectorFn_4::clear((*this).__vec);
            allocator_traits::<allocator<Option<unsafe extern "C" fn(*mut v8_isolate::Isolate)>>>::deallocate_fn(
                VectorLayoutFn_4::__alloc_mut(&raw mut (*(*this).__vec).__layout),
                VectorLayoutFn_4::__begin_ptr_mut(&raw mut (*(*this).__vec).__layout),
                VectorFn_4::capacity((*this).__vec),
            );
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct VectorConstructTransactionFnAllocator {
    pub __v: *mut VectorFn_4,
    pub __pos: *mut Option<unsafe extern "C" fn(*mut v8_isolate::Isolate)>,
    pub __new_end: *const Option<unsafe extern "C" fn(*mut v8_isolate::Isolate)>,
}

impl VectorConstructTransactionFnAllocator {
    #[inline]
    pub unsafe fn new(__v: *mut VectorFn_4, __n: usize) -> Self {
        let mut this =
            Self { __v, __pos: VectorLayoutFn_4::__end_ptr_mut(&raw mut (*__v).__layout), __new_end: ptr::null() };
        this.__new_end = this.__pos.add(__n);
        this
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        VectorLayoutFn_4::__set_bound_using_pointer(&raw mut (*(*this).__v).__layout, (*this).__pos);
    }
}

impl<_Tp: Copy> vector<_Tp, allocator<_Tp>> {
    #[inline]
    pub unsafe fn with_n(__n: usize) -> Self
    where
        VectorConstructTransaction<_Tp, allocator<_Tp>, Self>: rt::Destroy,
        allocator<_Tp>: Allocate<_Tp>,
        allocator_traits<allocator<_Tp>>: memory::Construct<allocator<_Tp>, _Tp>,
    {
        let mut this = Self { __layout: __vector_layout::new(), _of: PhantomData };
        let mut guard = rt::room::<
            __exception_guard_noexceptions<vector_destroy_vector<_Tp, allocator<_Tp>, vector<_Tp, allocator<_Tp>>>>,
        >();
        __make_exception_guard(
            &raw mut guard,
            vector_destroy_vector::<_Tp, allocator<_Tp>, vector<_Tp, allocator<_Tp>>>::new(&raw mut this),
        );
        if __n > 0 {
            Self::__vallocate(&raw mut this, __n);
            Self::__construct_at_end(&raw mut this, __n);
        }
        __exception_guard_noexceptions::__complete(&raw mut guard);
        this
    }

    #[inline]
    pub unsafe fn with_n_and_value_2(__n: usize, __x: *const _Tp) -> Self
    where
        VectorConstructTransaction<_Tp, allocator<_Tp>, Self>: rt::Destroy,
        allocator<_Tp>: Allocate<_Tp>,
    {
        let mut this = Self { __layout: __vector_layout::new(), _of: PhantomData };
        let mut guard = rt::room::<
            __exception_guard_noexceptions<vector_destroy_vector<_Tp, allocator<_Tp>, vector<_Tp, allocator<_Tp>>>>,
        >();
        __make_exception_guard(
            &raw mut guard,
            vector_destroy_vector::<_Tp, allocator<_Tp>, vector<_Tp, allocator<_Tp>>>::new(&raw mut this),
        );
        if __n > 0 {
            Self::__vallocate(&raw mut this, __n);
            Self::__construct_at_end_with_value(&raw mut this, __n, __x);
        }
        __exception_guard_noexceptions::__complete(&raw mut guard);
        this
    }

    #[inline]
    pub unsafe fn with_first_first_3<_ForwardIterator: Copy, T: Copy>(
        __first: _ForwardIterator,
        __last: _ForwardIterator,
    ) -> Self
    where
        VectorConstructTransaction<_Tp, allocator<_Tp>, Self>: rt::Destroy,
        _ForwardIterator: NeWithValue<T> + Inc_2 + UnwrapRange<_ForwardIterator>,
        allocator<_Tp>: Allocate<_Tp>,
        *mut allocator<_Tp>: UninitializedAllocatorCopyImpl<_ForwardIterator, _Tp, *mut _Tp>,
    {
        let mut this = Self { __layout: __vector_layout::new(), _of: PhantomData };
        let n = distance_4::<_, T>(__first, __last) as usize;
        Self::__init_with_size::<_ForwardIterator, _ForwardIterator>(&raw mut this, __first, __last, n);
        this
    }

    #[inline]
    pub unsafe fn with_first_first<_ForwardIterator: Copy, T: Copy>(
        __first: _ForwardIterator,
        __last: _ForwardIterator,
    ) -> Self
    where
        VectorConstructTransaction<_Tp, allocator<_Tp>, Self>: rt::Destroy,
        _ForwardIterator: Distance + UnwrapRange<T>,
        allocator<_Tp>: Allocate<_Tp>,
        T: UnwrapRange<T> + CopyTrivialImpl<_Tp>,
        __unwrap_iter_impl<T>: Rewrap<T, T>,
    {
        let mut this = Self { __layout: __vector_layout::new(), _of: PhantomData };
        let n = <_ForwardIterator as Distance>::distance(__first, __last) as usize;
        Self::__init_with_size_2::<_ForwardIterator, T>(&raw mut this, __first, __last, n);
        this
    }

    #[inline]
    pub unsafe fn with_first_first_2<_ForwardIterator: Copy, T: Copy>(
        __first: _ForwardIterator,
        __last: _ForwardIterator,
    ) -> Self
    where
        VectorConstructTransaction<_Tp, allocator<_Tp>, Self>: rt::Destroy,
        _ForwardIterator: Distance + UnwrapRange<T>,
        allocator<_Tp>: Allocate<_Tp>,
        *mut allocator<_Tp>: UninitializedAllocatorCopyImpl<T, _Tp, *mut _Tp>,
    {
        let mut this = Self { __layout: __vector_layout::new(), _of: PhantomData };
        let n = <_ForwardIterator as Distance>::distance(__first, __last) as usize;
        Self::__init_with_size::<_ForwardIterator, T>(&raw mut this, __first, __last, n);
        this
    }

    #[inline]
    pub unsafe fn with_first_first_2_raw_hash_set_iterators(
        __first: raw_hash_set_iterator<FlatHashSetPolicy<_Tp>, _Tp>,
        __last: raw_hash_set_iterator<FlatHashSetPolicy<_Tp>, _Tp>,
    ) -> Self
    where
        VectorConstructTransaction<_Tp, allocator<_Tp>, Self>: rt::Destroy,
        allocator<_Tp>: Allocate<_Tp>,
    {
        let mut this = Self { __layout: __vector_layout::new(), _of: PhantomData };
        let n = distance_3(__first, __last) as usize;
        Self::__init_with_size::<
            raw_hash_set_iterator<FlatHashSetPolicy<_Tp>, _Tp>,
            raw_hash_set_iterator<FlatHashSetPolicy<_Tp>, _Tp>,
        >(&raw mut this, __first, __last, n);
        this
    }

    #[inline]
    pub unsafe fn destroy_2(this: *mut Self)
    where
        *mut _Tp: DestroyAt<(), 0>,
    {
        vector_destroy_vector::<_Tp, allocator<_Tp>, vector<_Tp, allocator<_Tp>>>::call_5(
            &mut vector_destroy_vector::<_Tp, allocator<_Tp>, vector<_Tp, allocator<_Tp>>>::new(this),
        );
    }

    #[inline]
    pub unsafe fn destroy_4(this: *mut Self)
    where
        *mut _Tp: DestroyAt<(), 0>,
    {
        vector_destroy_vector::<_Tp, allocator<_Tp>, vector<_Tp, allocator<_Tp>>>::call_2(
            &mut vector_destroy_vector::<_Tp, allocator<_Tp>, vector<_Tp, allocator<_Tp>>>::new(this),
        );
    }

    #[inline]
    pub unsafe fn new_copy(__x: *const Self) -> Self
    where
        VectorConstructTransaction<_Tp, allocator<_Tp>, Self>: rt::Destroy,
        allocator<_Tp>: Allocate<_Tp>,
    {
        let mut this = Self {
            __layout: __vector_layout::with_allocator(allocator_traits::select_on_container_copy_construction(
                *__vector_layout::__alloc(&raw const (*__x).__layout),
            )),
            _of: PhantomData,
        };
        Self::__init_with_size_2::<*const _Tp, *const _Tp>(
            &raw mut this,
            __vector_layout::__begin_ptr(&raw const (*__x).__layout),
            __vector_layout::__end_ptr(&raw const (*__x).__layout),
            Self::size(__x),
        );
        this
    }

    #[inline]
    pub unsafe fn new_copy_vector(__x: *const Self) -> Self
    where
        VectorConstructTransaction<_Tp, allocator<_Tp>, Self>: rt::Destroy,
        allocator<_Tp>: Allocate<_Tp>,
        _Tp: NewWithZone<*const _Tp, (), false, (), (), false>,
    {
        let mut this = Self {
            __layout: __vector_layout::with_allocator(allocator_traits::select_on_container_copy_construction(
                *__vector_layout::__alloc(&raw const (*__x).__layout),
            )),
            _of: PhantomData,
        };
        Self::__init_with_size::<*const _Tp, *const _Tp>(
            &raw mut this,
            __vector_layout::__begin_ptr(&raw const (*__x).__layout),
            __vector_layout::__end_ptr(&raw const (*__x).__layout),
            Self::size(__x),
        );
        this
    }

    #[inline]
    pub unsafe fn new_copy_vector_2<const N: usize>(__x: *const Self) -> Self
    where
        VectorConstructTransaction<_Tp, allocator<_Tp>, Self>: rt::Destroy,
        allocator<_Tp>: Allocate<_Tp>,
    {
        let mut this = Self {
            __layout: __vector_layout::with_allocator(allocator_traits::select_on_container_copy_construction(
                *__vector_layout::__alloc(&raw const (*__x).__layout),
            )),
            _of: PhantomData,
        };
        Self::__init_with_size_ptr::<N>(
            &raw mut this,
            __vector_layout::__begin_ptr(&raw const (*__x).__layout),
            __vector_layout::__end_ptr(&raw const (*__x).__layout),
            Self::size(__x),
        );
        this
    }

    #[inline]
    pub unsafe fn new_copy_vector_6(__x: *const Self) -> Self
    where
        VectorConstructTransaction<_Tp, allocator<_Tp>, Self>: rt::Destroy,
        allocator<_Tp>: Allocate<_Tp>,
    {
        let mut this = Self {
            __layout: __vector_layout::with_allocator(allocator_traits::select_on_container_copy_construction(
                *__vector_layout::__alloc(&raw const (*__x).__layout),
            )),
            _of: PhantomData,
        };
        Self::__init_with_size_ptr_3(
            &raw mut this,
            __vector_layout::__begin_ptr(&raw const (*__x).__layout),
            __vector_layout::__end_ptr(&raw const (*__x).__layout),
            Self::size(__x),
        );
        this
    }

    #[inline]
    pub unsafe fn new_copy_vector_3(__x: *const Self) -> Self
    where
        VectorConstructTransaction<_Tp, allocator<_Tp>, Self>: rt::Destroy,
        allocator<_Tp>: Allocate<_Tp>,
    {
        let mut this = Self {
            __layout: __vector_layout::with_allocator(allocator_traits::select_on_container_copy_construction(
                *__vector_layout::__alloc(&raw const (*__x).__layout),
            )),
            _of: PhantomData,
        };
        Self::__init_with_size_ptr_2(
            &raw mut this,
            __vector_layout::__begin_ptr(&raw const (*__x).__layout),
            __vector_layout::__end_ptr(&raw const (*__x).__layout),
            Self::size(__x),
        );
        this
    }

    #[inline]
    pub unsafe fn from_initializer_list_initializer_list(__il: initializer_list<_Tp>) -> Self
    where
        VectorConstructTransaction<_Tp, allocator<_Tp>, Self>: rt::Destroy,
        allocator<_Tp>: Allocate<_Tp>,
        _Tp: NewWithZone<*const _Tp, (), false, (), (), false>,
    {
        let mut this = Self { __layout: __vector_layout::new(), _of: PhantomData };
        Self::__init_with_size::<*const _Tp, *const _Tp>(&raw mut this, __il.begin(), __il.end(), __il.size());
        this
    }

    #[inline]
    pub unsafe fn from_initializer_list(__il: initializer_list<_Tp>) -> Self
    where
        VectorConstructTransaction<_Tp, allocator<_Tp>, Self>: rt::Destroy,
        allocator<_Tp>: Allocate<_Tp>,
    {
        let mut this = Self { __layout: __vector_layout::new(), _of: PhantomData };
        Self::__init_with_size_2::<*const _Tp, *const _Tp>(&raw mut this, __il.begin(), __il.end(), __il.size());
        this
    }

    #[inline]
    pub unsafe fn from_initializer_list_initializer_list_3(__il: initializer_list<_Tp>) -> Self
    where
        VectorConstructTransaction<_Tp, allocator<_Tp>, Self>: rt::Destroy,
        allocator<_Tp>: Allocate<_Tp>,
    {
        let mut this = Self { __layout: __vector_layout::new(), _of: PhantomData };
        Self::__init_with_size_ptr_2(&raw mut this, __il.begin(), __il.end(), __il.size());
        this
    }

    #[inline]
    pub unsafe fn from_initializer_list_initializer_list_4(__il: initializer_list<_Tp>) -> Self
    where
        VectorConstructTransaction<_Tp, allocator<_Tp>, Self>: rt::Destroy,
        allocator<_Tp>: Allocate<_Tp>,
    {
        let mut this = Self { __layout: __vector_layout::new(), _of: PhantomData };
        Self::__init_with_size_ptr_3(&raw mut this, __il.begin(), __il.end(), __il.size());
        this
    }

    #[inline]
    pub unsafe fn assign_initializer_list(this: *mut Self, __il: initializer_list<_Tp>) -> *mut Self
    where
        VectorConstructTransaction<_Tp, allocator<_Tp>, Self>: rt::Destroy,
        allocator<_Tp>: Allocate<_Tp>,
    {
        Self::assign_first::<*const _Tp, *const _Tp>(this, __il.begin(), __il.end());
        this
    }

    #[inline]
    pub unsafe fn assign_initializer_list_initializer_list_2(this: *mut Self, __il: initializer_list<_Tp>) -> *mut Self
    where
        VectorConstructTransaction<_Tp, allocator<_Tp>, Self>: rt::Destroy,
        _Tp: OpAssign<*const _Tp, (), (), ()> + NewWithZone<*const _Tp, (), false, (), (), false>,
        *mut _Tp: DestroyAt<(), 0>,
        allocator<_Tp>: Allocate<_Tp>,
    {
        Self::assign_first_ptr_2(this, __il.begin(), __il.end());
        this
    }

    #[inline]
    pub unsafe fn assign_move_move(this: *mut Self, __x: *mut Self) -> *mut Self
    where
        *mut _Tp: DestroyAt<(), 0>,
    {
        Self::__move_assign_ref(this, __x, rt::zeroed!(false_type));
        this
    }

    #[inline]
    pub unsafe fn assign_move_vector(this: *mut Self, __x: *mut Self) -> *mut Self
    where
        *mut _Tp: DestroyAt<(), 0>,
    {
        Self::__move_assign_vector(this, __x, rt::zeroed!(false_type));
        this
    }

    #[inline]
    pub unsafe fn assign_first<_ForwardIterator: Copy, T: Copy>(
        this: *mut Self,
        __first: _ForwardIterator,
        __last: _ForwardIterator,
    ) where
        VectorConstructTransaction<_Tp, allocator<_Tp>, Self>: rt::Destroy,
        _ForwardIterator: CopyN<*mut _Tp> + UnwrapRange<T> + Distance,
        allocator<_Tp>: Allocate<_Tp>,
        T: CopyTrivialImpl<_Tp> + UnwrapRange<T>,
        __unwrap_iter_impl<_ForwardIterator>: Rewrap<_ForwardIterator, T>,
        __unwrap_iter_impl<T>: Rewrap<T, T>,
    {
        Self::__assign_with_size::<_ForwardIterator, T>(
            this,
            __first,
            __last,
            <_ForwardIterator as Distance>::distance(__first, __last),
        );
    }

    #[inline]
    pub unsafe fn assign_first_ptr_2(this: *mut Self, __first: *const _Tp, __last: *const _Tp)
    where
        VectorConstructTransaction<_Tp, allocator<_Tp>, Self>: rt::Destroy,
        _Tp: OpAssign<*const _Tp, (), (), ()> + NewWithZone<*const _Tp, (), false, (), (), false>,
        *mut _Tp: DestroyAt<(), 0>,
        allocator<_Tp>: Allocate<_Tp>,
    {
        Self::__assign_with_size_ptr_2(this, __first, __last, distance(__first, __last));
    }

    #[inline]
    pub unsafe fn assign_first_ptr_4(this: *mut Self, __first: *const _Tp, __last: *const _Tp)
    where
        VectorConstructTransaction<_Tp, allocator<_Tp>, Self>: rt::Destroy,
        _Tp: OpAssign<*const _Tp, (), (), ()>,
        allocator<_Tp>: Allocate<_Tp>,
    {
        Self::__assign_with_size_ptr_4(this, __first, __last, distance(__first, __last));
    }

    #[inline]
    pub unsafe fn push_back_copy_3(this: *mut Self, __x: *const _Tp)
    where
        __split_buffer<_Tp>: rt::Destroy,
        allocator<_Tp>: Allocate<_Tp>,
        *mut _Tp: DestroyAt<(), 0>,
        _Tp: NewWithZone<*const _Tp, (), false, (), (), false> + NewWithZone<*mut _Tp, (), false, (), (), false>,
    {
        Self::emplace_back_with_arg_4::<*const _Tp>(this, __x);
    }

    #[inline]
    pub unsafe fn push_back_copy(this: *mut Self, __x: _Tp)
    where
        __split_buffer<_Tp>: rt::Destroy,
        allocator<_Tp>: Allocate<_Tp>,
    {
        Self::emplace_back_with_arg_2(this, __x);
    }

    #[inline]
    pub unsafe fn push_back_copy_5(this: *mut Self, __x: *const _Tp)
    where
        __split_buffer<_Tp>: rt::Destroy,
        allocator<_Tp>: Allocate<_Tp>,
    {
        Self::emplace_back_with_arg_8(this, __x);
    }

    #[inline]
    pub unsafe fn push_back(this: *mut Self, __x: _Tp)
    where
        __split_buffer<_Tp>: rt::Destroy,
        allocator<_Tp>: Allocate<_Tp>,
    {
        Self::emplace_back_with_arg_2(this, __x);
    }

    #[inline]
    pub unsafe fn push_back_move_3(this: *mut Self, __x: *mut _Tp)
    where
        __split_buffer<_Tp>: rt::Destroy,
        allocator<_Tp>: Allocate<_Tp>,
    {
        Self::emplace_back_4(this, __x);
    }

    #[inline]
    pub unsafe fn push_back_move_2(this: *mut Self, __x: *mut _Tp)
    where
        __split_buffer<_Tp>: rt::Destroy,
        allocator<_Tp>: Allocate<_Tp>,
        *mut _Tp: DestroyAt<(), 0>,
        _Tp: Ctor<*mut _Tp, 0, (), (), (), (), (), (), (), (), (), ()>,
    {
        Self::emplace_back_with_arg_3::<*mut _Tp>(this, __x);
    }

    #[inline]
    pub unsafe fn push_back_move_5(this: *mut Self, __x: *mut _Tp)
    where
        __split_buffer<_Tp>: rt::Destroy,
        allocator<_Tp>: Allocate<_Tp>,
        *mut _Tp: DestroyAt<(), 0>,
        _Tp: NewWithZone<*mut _Tp, (), false, (), (), false>,
    {
        Self::emplace_back_with_arg_4::<*mut _Tp>(this, __x);
    }

    #[inline]
    pub unsafe fn push_back_move(this: *mut Self, __x: *mut _Tp)
    where
        __split_buffer<_Tp>: rt::Destroy,
        allocator<_Tp>: Allocate<_Tp>,
        _Tp: NewWithZone<*mut _Tp, (), false, (), (), false>,
    {
        Self::emplace_back_with_arg::<*mut _Tp>(this, __x);
    }

    #[inline]
    pub unsafe fn pop_back_2(this: *mut Self)
    where
        *mut _Tp: DestroyAt<(), 0>,
    {
        rt::check!(!Self::empty(this), __libcpp_verbose_abort(c"%s".as_ptr(), c"vector.h:504: libc++ Hardening assertion !empty() failed: vector::pop_back called on an empty vector\n".as_ptr()));
        allocator_traits::<allocator<_Tp>>::destroy::<_Tp, (), 0>(
            *__vector_layout::__alloc_mut(&raw mut (*this).__layout),
            __vector_layout::__end_ptr_mut(&raw mut (*this).__layout).sub(1),
        );
        __vector_layout::__change_size(&raw mut (*this).__layout, -1);
    }

    #[inline]
    pub unsafe fn insert_copy(
        this: *mut Self,
        __position: __wrap_iter<*const _Tp>,
        __x: *const _Tp,
    ) -> __wrap_iter<*mut _Tp>
    where
        VectorConstructTransaction<_Tp, allocator<_Tp>, Self>: rt::Destroy,
        __split_buffer<_Tp>: rt::Destroy,
        SplitBufferConstructTransaction<_Tp, allocator<_Tp>, __split_buffer<_Tp>>: rt::Destroy,
        allocator<_Tp>: Allocate<_Tp>,
    {
        Self::emplace::<__split_buffer<_Tp>>(this, __position, __x)
    }

    #[inline]
    pub unsafe fn insert(this: *mut Self, __position: __wrap_iter<*const _Tp>, __x: *mut _Tp) -> __wrap_iter<*mut _Tp>
    where
        VectorConstructTransaction<_Tp, allocator<_Tp>, Self>: rt::Destroy,
        SplitBufferConstructTransaction<_Tp, allocator<_Tp>, __split_buffer<_Tp>>: rt::Destroy,
        __split_buffer<_Tp>: rt::Destroy,
        allocator<_Tp>: Allocate<_Tp>,
    {
        Self::emplace_move(this, __position, __x)
    }

    #[inline]
    pub unsafe fn insert_wrap_iter_3<const N: usize>(
        this: *mut Self,
        __position: __wrap_iter<*const _Tp>,
        __x: *mut _Tp,
    ) -> __wrap_iter<*mut _Tp>
    where
        VectorConstructTransaction<_Tp, allocator<_Tp>, Self>: rt::Destroy,
        SplitBufferConstructTransaction<_Tp, allocator<_Tp>, __split_buffer<_Tp>>: rt::Destroy,
        __split_buffer<_Tp>: rt::Destroy,
        _Tp: OpAssign<*mut _Tp, (), (), ()>,
        allocator<_Tp>: Allocate<_Tp>,
    {
        Self::emplace_wrap_iter_2::<N>(this, __position, __x)
    }

    #[inline]
    pub unsafe fn insert_wrap_iter_2(
        this: *mut Self,
        __position: __wrap_iter<*const _Tp>,
        __x: *mut _Tp,
    ) -> __wrap_iter<*mut _Tp>
    where
        VectorConstructTransaction<_Tp, allocator<_Tp>, Self>: rt::Destroy,
        SplitBufferConstructTransaction<_Tp, allocator<_Tp>, __split_buffer<_Tp>>: rt::Destroy,
        __split_buffer<_Tp>: rt::Destroy,
        __temp_value<_Tp>: rt::Destroy,
        _Tp: OpAssign<*mut _Tp, (), (), ()> + Ctor<*mut _Tp, 0, (), (), (), (), (), (), (), (), (), ()>,
        allocator<_Tp>: Allocate<_Tp>,
        *mut _Tp: DestroyAt<(), 0>,
    {
        Self::emplace_wrap_iter_3(this, __position, __x)
    }

    #[inline]
    pub unsafe fn insert_copy_with_last_wrap_iter_2<_ForwardIterator: Copy>(
        this: *mut Self,
        __position: __wrap_iter<*const _Tp>,
        __first: _ForwardIterator,
        __last: _ForwardIterator,
    ) -> __wrap_iter<*mut _Tp>
    where
        VectorConstructTransaction<_Tp, allocator<_Tp>, Self>: rt::Destroy,
        __split_buffer<_Tp>: rt::Destroy + ConstructAtEndWithSizeI8<_ForwardIterator>,
        *mut _ForwardIterator: Advance,
        _ForwardIterator: UnwrapRange<*mut i8> + Distance,
        *mut allocator<_Tp>: UninitializedAllocatorCopyImpl<*mut i8, _Tp, *mut _Tp>,
        Self: InsertAssignNUnchecked<_ForwardIterator, _Tp>,
        allocator<_Tp>: Allocate<_Tp>,
    {
        Self::__insert_with_size_wrap_iter::<_ForwardIterator>(
            this,
            __position,
            __first,
            __last,
            <_ForwardIterator as Distance>::distance(__first, __last),
        )
    }

    #[inline]
    pub unsafe fn insert_copy_with_last_wrap_iter(
        this: *mut Self,
        __position: __wrap_iter<*const _Tp>,
        __first: *const _Tp,
        __last: *const _Tp,
    ) -> __wrap_iter<*mut _Tp>
    where
        VectorConstructTransaction<_Tp, allocator<_Tp>, Self>: rt::Destroy,
        __split_buffer<_Tp>: rt::Destroy,
        SplitBufferConstructTransaction<_Tp, allocator<_Tp>, __split_buffer<_Tp>>: rt::Destroy,
        allocator<_Tp>: Allocate<_Tp>,
    {
        Self::__insert_with_size::<*const _Tp, *const _Tp>(this, __position, __first, __last, distance(__first, __last))
    }

    #[inline]
    pub unsafe fn insert_copy_with_last(
        this: *mut Self,
        __position: __wrap_iter<*const _Tp>,
        __first: __wrap_iter<*mut _Tp>,
        __last: __wrap_iter<*mut _Tp>,
    ) -> __wrap_iter<*mut _Tp>
    where
        VectorConstructTransaction<_Tp, allocator<_Tp>, Self>: rt::Destroy,
        __split_buffer<_Tp>: rt::Destroy,
        SplitBufferConstructTransaction<_Tp, allocator<_Tp>, __split_buffer<_Tp>>: rt::Destroy,
        allocator<_Tp>: Allocate<_Tp>,
    {
        Self::__insert_with_size::<__wrap_iter<*mut _Tp>, *mut _Tp>(
            this,
            __position,
            __first,
            __last,
            distance_2(__first, __last),
        )
    }

    #[inline]
    pub unsafe fn insert_copy_with_last_2(
        this: *mut Self,
        __position: __wrap_iter<*const _Tp>,
        __first: __wrap_iter<*const _Tp>,
        __last: __wrap_iter<*const _Tp>,
    ) -> __wrap_iter<*mut _Tp>
    where
        VectorConstructTransaction<_Tp, allocator<_Tp>, Self>: rt::Destroy,
        __split_buffer<_Tp>: rt::Destroy,
        SplitBufferConstructTransaction<_Tp, allocator<_Tp>, __split_buffer<_Tp>>: rt::Destroy,
        allocator<_Tp>: Allocate<_Tp>,
    {
        Self::__insert_with_size::<__wrap_iter<*const _Tp>, *const _Tp>(
            this,
            __position,
            __first,
            __last,
            distance_2(__first, __last),
        )
    }

    #[inline]
    pub unsafe fn insert_copy_with_last_wrap_iter_4(
        this: *mut Self,
        __position: __wrap_iter<*const _Tp>,
        __first: move_iterator<__wrap_iter<*mut _Tp>>,
        __last: move_iterator<__wrap_iter<*mut _Tp>>,
    ) -> __wrap_iter<*mut _Tp>
    where
        VectorConstructTransaction<_Tp, allocator<_Tp>, Self>: rt::Destroy,
        SplitBufferConstructTransaction<_Tp, allocator<_Tp>, __split_buffer<_Tp>>: rt::Destroy,
        __split_buffer<_Tp>: rt::Destroy,
        _Tp: Ctor<*mut _Tp, 0, (), (), (), (), (), (), (), (), (), ()> + OpAssign<*mut _Tp, (), (), ()>,
        allocator<_Tp>: Allocate<_Tp>,
        *mut _Tp: DestroyAt<(), 0>,
    {
        Self::__insert_with_size_move_iterator(this, __position, __first, __last, distance(__first, __last))
    }

    #[inline]
    pub unsafe fn insert_copy_with_last_wrap_iter_3(
        this: *mut Self,
        __position: __wrap_iter<*const _Tp>,
        __first: move_iterator<__wrap_iter<*mut _Tp>>,
        __last: move_iterator<__wrap_iter<*mut _Tp>>,
    ) -> __wrap_iter<*mut _Tp>
    where
        VectorConstructTransaction<_Tp, allocator<_Tp>, Self>: rt::Destroy,
        SplitBufferConstructTransaction<_Tp, allocator<_Tp>, __split_buffer<_Tp>>: rt::Destroy,
        __split_buffer<_Tp>: rt::Destroy,
        _Tp: NewWithZone<*mut _Tp, (), false, (), (), false> + OpAssign<*mut _Tp, (), (), ()>,
        allocator<_Tp>: Allocate<_Tp>,
        *mut _Tp: DestroyAt<(), 0>,
    {
        Self::__insert_with_size_move_iterator_2(this, __position, __first, __last, distance(__first, __last))
    }

    #[inline]
    pub unsafe fn clear_2(this: *mut Self)
    where
        *mut _Tp: DestroyAt<(), 0>,
    {
        Self::__base_destruct_at_end(this, __vector_layout::__begin_ptr_mut(&raw mut (*this).__layout));
    }

    #[inline]
    pub unsafe fn clear_5(this: *mut Self)
    where
        *mut _Tp: DestroyAt<(), 0>,
    {
        Self::__base_destruct_at_end_ptr_2(this, __vector_layout::__begin_ptr_mut(&raw mut (*this).__layout));
    }

    ///  Allocate space for __n objects
    ///  throws length_error if __n > max_size()
    ///  throws (probably bad_alloc) if memory run out
    ///  Precondition:  begin() == nullptr
    ///  Precondition:  size() == 0
    ///  Precondition:  capacity() == 0
    ///  Precondition:  __n > 0
    ///  Postcondition:  capacity() >= __n
    ///  Postcondition:  size() == 0
    #[inline]
    pub unsafe fn __vallocate(this: *mut Self, __n: usize)
    where
        allocator<_Tp>: Allocate<_Tp>,
    {
        if __n > Self::max_size(this) {
            Self::__throw_length_error();
        }
        let allocation = __allocate_at_least_mut::<_, __allocation_result<*mut _Tp>, _>(
            __vector_layout::__alloc_mut(&raw mut (*this).__layout),
            __n,
        );
        __vector_layout::__set_layout(&raw mut (*this).__layout, allocation.ptr, 0, allocation.count);
    }

    #[inline]
    pub unsafe fn __init_with_size<_InputIterator: Copy, T: Copy>(
        this: *mut Self,
        __first: _InputIterator,
        __last: _InputIterator,
        __n: usize,
    ) where
        VectorConstructTransaction<_Tp, allocator<_Tp>, Self>: rt::Destroy,
        allocator<_Tp>: Allocate<_Tp>,
        _InputIterator: UnwrapRange<T>,
        *mut allocator<_Tp>: UninitializedAllocatorCopyImpl<T, _Tp, *mut _Tp>,
    {
        let mut guard = rt::room::<
            __exception_guard_noexceptions<vector_destroy_vector<_Tp, allocator<_Tp>, vector<_Tp, allocator<_Tp>>>>,
        >();
        __make_exception_guard(
            &raw mut guard,
            vector_destroy_vector::<_Tp, allocator<_Tp>, vector<_Tp, allocator<_Tp>>>::new(this),
        );
        if __n > 0 {
            Self::__vallocate(this, __n);
            Self::__construct_at_end_first_2::<_InputIterator, T>(this, __first, __last, __n);
        }
        __exception_guard_noexceptions::__complete(&raw mut guard);
    }

    #[inline]
    pub unsafe fn __init_with_size_2<_InputIterator: Copy, T: Copy>(
        this: *mut Self,
        __first: _InputIterator,
        __last: _InputIterator,
        __n: usize,
    ) where
        VectorConstructTransaction<_Tp, allocator<_Tp>, Self>: rt::Destroy,
        allocator<_Tp>: Allocate<_Tp>,
        _InputIterator: UnwrapRange<T>,
        T: UnwrapRange<T> + CopyTrivialImpl<_Tp>,
        __unwrap_iter_impl<T>: Rewrap<T, T>,
    {
        let mut guard = rt::room::<
            __exception_guard_noexceptions<vector_destroy_vector<_Tp, allocator<_Tp>, vector<_Tp, allocator<_Tp>>>>,
        >();
        __make_exception_guard(
            &raw mut guard,
            vector_destroy_vector::<_Tp, allocator<_Tp>, vector<_Tp, allocator<_Tp>>>::new(this),
        );
        if __n > 0 {
            Self::__vallocate(this, __n);
            Self::__construct_at_end_first::<_InputIterator, T>(this, __first, __last, __n);
        }
        __exception_guard_noexceptions::__complete(&raw mut guard);
    }

    #[inline]
    pub unsafe fn __init_with_size_ptr<const N: usize>(
        this: *mut Self,
        __first: *const _Tp,
        __last: *const _Tp,
        __n: usize,
    ) where
        VectorConstructTransaction<_Tp, allocator<_Tp>, Self>: rt::Destroy,
        allocator<_Tp>: Allocate<_Tp>,
    {
        let mut guard = rt::room::<
            __exception_guard_noexceptions<vector_destroy_vector<_Tp, allocator<_Tp>, vector<_Tp, allocator<_Tp>>>>,
        >();
        __make_exception_guard(
            &raw mut guard,
            vector_destroy_vector::<_Tp, allocator<_Tp>, vector<_Tp, allocator<_Tp>>>::new(this),
        );
        if __n > 0 {
            Self::__vallocate(this, __n);
            Self::__construct_at_end_first_6::<_, N>(this, __first, __last, __n);
        }
        __exception_guard_noexceptions::__complete(&raw mut guard);
    }

    #[inline]
    pub unsafe fn __init_with_size_ptr_3(this: *mut Self, __first: *const _Tp, __last: *const _Tp, __n: usize)
    where
        VectorConstructTransaction<_Tp, allocator<_Tp>, Self>: rt::Destroy,
        allocator<_Tp>: Allocate<_Tp>,
    {
        let mut guard = rt::room::<
            __exception_guard_noexceptions<vector_destroy_vector<_Tp, allocator<_Tp>, vector<_Tp, allocator<_Tp>>>>,
        >();
        __make_exception_guard(
            &raw mut guard,
            vector_destroy_vector::<_Tp, allocator<_Tp>, vector<_Tp, allocator<_Tp>>>::new(this),
        );
        if __n > 0 {
            Self::__vallocate(this, __n);
            Self::__construct_at_end_first_4(this, __first, __last, __n);
        }
        __exception_guard_noexceptions::__complete(&raw mut guard);
    }

    #[inline]
    pub unsafe fn __init_with_size_ptr_2(this: *mut Self, __first: *const _Tp, __last: *const _Tp, __n: usize)
    where
        VectorConstructTransaction<_Tp, allocator<_Tp>, Self>: rt::Destroy,
        allocator<_Tp>: Allocate<_Tp>,
    {
        let mut guard = rt::room::<
            __exception_guard_noexceptions<vector_destroy_vector<_Tp, allocator<_Tp>, vector<_Tp, allocator<_Tp>>>>,
        >();
        __make_exception_guard(
            &raw mut guard,
            vector_destroy_vector::<_Tp, allocator<_Tp>, vector<_Tp, allocator<_Tp>>>::new(this),
        );
        if __n > 0 {
            Self::__vallocate(this, __n);
            Self::__construct_at_end_first_ptr(this, __first, __last, __n);
        }
        __exception_guard_noexceptions::__complete(&raw mut guard);
    }

    #[inline]
    pub unsafe fn __destruct_at_end_ptr(this: *mut Self, __new_last: *mut _Tp)
    where
        *mut _Tp: DestroyAt<(), 0>,
    {
        Self::__base_destruct_at_end(this, __new_last);
    }

    #[inline]
    pub unsafe fn __destruct_at_end_ptr_2(this: *mut Self, __new_last: *mut _Tp)
    where
        *mut _Tp: DestroyAt<(), 0>,
    {
        Self::__base_destruct_at_end_ptr_2(this, __new_last);
    }

    #[inline]
    pub unsafe fn __base_destruct_at_end(this: *mut Self, __new_last: *mut _Tp)
    where
        *mut _Tp: DestroyAt<(), 0>,
    {
        let mut soon_to_be_end = __vector_layout::__end_ptr_mut(&raw mut (*this).__layout);
        while __new_last != soon_to_be_end {
            soon_to_be_end = soon_to_be_end.sub(1);
            allocator_traits::<allocator<_Tp>>::destroy::<_, (), 0>(
                *__vector_layout::__alloc_mut(&raw mut (*this).__layout),
                soon_to_be_end,
            );
        }
        __vector_layout::__set_bound_using_pointer(&raw mut (*this).__layout, __new_last);
    }

    #[inline]
    pub unsafe fn __base_destruct_at_end_ptr_2(this: *mut Self, __new_last: *mut _Tp)
    where
        *mut _Tp: DestroyAt<(), 0>,
    {
        let mut soon_to_be_end: *mut _Tp = __vector_layout::__end_ptr_mut(&raw mut (*this).__layout);
        while __new_last != soon_to_be_end {
            soon_to_be_end = soon_to_be_end.sub(1);
            allocator_traits::<allocator<_Tp>>::destroy::<_, (), 0>(
                *__vector_layout::__alloc_mut(&raw mut (*this).__layout),
                soon_to_be_end,
            );
        }
        __vector_layout::__set_bound_using_pointer(&raw mut (*this).__layout, __new_last);
    }

    #[inline]
    pub unsafe fn __vdeallocate_2(this: *mut Self)
    where
        *mut _Tp: DestroyAt<(), 0>,
    {
        if !__vector_layout::__begin_ptr_mut(&raw mut (*this).__layout).is_null() {
            Self::clear_2(this);
            allocator_traits::deallocate(
                __vector_layout::__alloc_mut(&raw mut (*this).__layout),
                __vector_layout::__begin_ptr_mut(&raw mut (*this).__layout),
                Self::capacity(this),
            );
            __vector_layout::__reset_without_allocator(&raw mut (*this).__layout);
        }
    }

    #[inline]
    pub unsafe fn __vdeallocate_4(this: *mut Self)
    where
        *mut _Tp: DestroyAt<(), 0>,
    {
        if !__vector_layout::__begin_ptr_mut(&raw mut (*this).__layout).is_null() {
            Self::clear_5(this);
            allocator_traits::<allocator<_Tp>>::deallocate_allocator(
                __vector_layout::__alloc_mut(&raw mut (*this).__layout),
                __vector_layout::__begin_ptr_mut(&raw mut (*this).__layout),
                Self::capacity(this),
            );
            __vector_layout::__reset_without_allocator(&raw mut (*this).__layout);
        }
    }

    #[inline]
    pub unsafe fn __move_assign_ref(this: *mut Self, __c: *mut Self, p2: false_type)
    where
        *mut _Tp: DestroyAt<(), 0>,
    {
        Self::__vdeallocate_2(this);
        Self::__move_assign_alloc(this, __c); // this can throw
        __vector_layout::__move_assign_without_allocator(&raw mut (*this).__layout, &raw mut (*__c).__layout);
    }

    #[inline]
    pub unsafe fn __move_assign_vector(this: *mut Self, __c: *mut Self, p2: false_type)
    where
        *mut _Tp: DestroyAt<(), 0>,
    {
        Self::__vdeallocate_4(this);
        Self::__move_assign_alloc(this, __c); // this can throw
        __vector_layout::__move_assign_without_allocator(&raw mut (*this).__layout, &raw mut (*__c).__layout);
    }

    #[inline]
    pub unsafe fn assign_value(this: *mut Self, __x: *const Self) -> *mut Self
    where
        VectorConstructTransaction<_Tp, allocator<_Tp>, Self>: rt::Destroy,
        allocator<_Tp>: Allocate<_Tp>,
    {
        if this as *const Self != __x {
            Self::assign_first::<*const _Tp, *const _Tp>(
                this,
                __vector_layout::__begin_ptr(&raw const (*__x).__layout),
                __vector_layout::__end_ptr(&raw const (*__x).__layout),
            );
        }
        this
    }

    #[inline]
    pub unsafe fn __assign_with_size<_Iterator: Copy, T: Copy>(
        this: *mut Self,
        __first: _Iterator,
        __last: _Iterator,
        __n: isize,
    ) where
        VectorConstructTransaction<_Tp, allocator<_Tp>, Self>: rt::Destroy,
        _Iterator: CopyN<*mut _Tp> + UnwrapRange<T>,
        allocator<_Tp>: Allocate<_Tp>,
        T: CopyTrivialImpl<_Tp> + UnwrapRange<T>,
        __unwrap_iter_impl<_Iterator>: Rewrap<_Iterator, T>,
        __unwrap_iter_impl<T>: Rewrap<T, T>,
    {
        let new_size = __n as usize;
        if new_size <= Self::capacity(this) {
            let size = Self::size(this);
            if new_size > size {
                let mid = <_Iterator as CopyN<*mut _Tp>>::__copy_n(
                    __first,
                    size as isize,
                    __vector_layout::__begin_ptr_mut(&raw mut (*this).__layout),
                )
                .__in;
                Self::__construct_at_end_first::<_Iterator, T>(this, mid, __last, new_size.wrapping_sub(size));
            } else {
                let m = __copy::<_, _, T>(__first, __last, __vector_layout::__begin_ptr_mut(&raw mut (*this).__layout))
                    .__out;
                Self::__destruct_at_end(this, m);
            }
        } else {
            Self::__vdeallocate(this);
            Self::__vallocate(this, Self::__recommend(this, new_size));
            Self::__construct_at_end_first::<_Iterator, T>(this, __first, __last, new_size);
        }
    }

    #[inline]
    pub unsafe fn __assign_with_size_ptr_2(this: *mut Self, __first: *const _Tp, __last: *const _Tp, __n: isize)
    where
        VectorConstructTransaction<_Tp, allocator<_Tp>, Self>: rt::Destroy,
        _Tp: OpAssign<*const _Tp, (), (), ()> + NewWithZone<*const _Tp, (), false, (), (), false>,
        *mut _Tp: DestroyAt<(), 0>,
        allocator<_Tp>: Allocate<_Tp>,
    {
        let new_size = __n as usize;
        if new_size <= Self::capacity(this) {
            let size = Self::size(this);
            if new_size > size {
                let mid =
                    __copy_n(__first, size as isize, __vector_layout::__begin_ptr_mut(&raw mut (*this).__layout)).__in;
                Self::__construct_at_end_first_2(this, mid, __last, new_size.wrapping_sub(size));
            } else {
                let m = __copy_4::<_, _, _, __unwrap_iter_impl<*const _Tp>>(
                    __first,
                    __last,
                    __vector_layout::__begin_ptr_mut(&raw mut (*this).__layout),
                )
                .__out;
                Self::__destruct_at_end_ptr(this, m);
            }
        } else {
            Self::__vdeallocate_2(this);
            Self::__vallocate(this, Self::__recommend(this, new_size));
            Self::__construct_at_end_first_2(this, __first, __last, new_size);
        }
    }

    #[inline]
    pub unsafe fn __assign_with_size_ptr_4(this: *mut Self, __first: *const _Tp, __last: *const _Tp, __n: isize)
    where
        VectorConstructTransaction<_Tp, allocator<_Tp>, Self>: rt::Destroy,
        _Tp: OpAssign<*const _Tp, (), (), ()>,
        allocator<_Tp>: Allocate<_Tp>,
    {
        let new_size = __n as usize;
        if new_size <= Self::capacity(this) {
            let size = Self::size(this);
            if new_size > size {
                let mid =
                    __copy_n(__first, size as isize, __vector_layout::__begin_ptr_mut(&raw mut (*this).__layout)).__in;
                Self::__construct_at_end_first_4(this, mid, __last, new_size.wrapping_sub(size));
            } else {
                let m = __copy_4::<_, _, _, __unwrap_iter_impl<*const _Tp>>(
                    __first,
                    __last,
                    __vector_layout::__begin_ptr_mut(&raw mut (*this).__layout),
                )
                .__out;
                Self::__destruct_at_end(this, m);
            }
        } else {
            Self::__vdeallocate(this);
            Self::__vallocate(this, Self::__recommend(this, new_size));
            Self::__construct_at_end_first_4(this, __first, __last, new_size);
        }
    }

    #[inline]
    pub unsafe fn assign_usize(this: *mut Self, __n: usize, __u: *const _Tp)
    where
        VectorConstructTransaction<_Tp, allocator<_Tp>, Self>: rt::Destroy,
        allocator<_Tp>: Allocate<_Tp>,
    {
        if __n <= Self::capacity(this) {
            let s = Self::size(this);
            fill_n(__vector_layout::__begin_ptr_mut(&raw mut (*this).__layout), __n.min(s), __u);
            if __n > s {
                Self::__construct_at_end_with_value(this, __n.wrapping_sub(s), __u);
            } else {
                Self::__destruct_at_end(this, __vector_layout::__begin_ptr_mut(&raw mut (*this).__layout).add(__n));
            }
        } else {
            Self::__vdeallocate(this);
            Self::__vallocate(this, Self::__recommend(this, __n));
            Self::__construct_at_end_with_value(this, __n, __u);
        }
    }

    #[inline]
    pub unsafe fn reserve(this: *mut Self, __n: usize)
    where
        __split_buffer<_Tp>: rt::Destroy,
        allocator<_Tp>: Allocate<_Tp>,
    {
        if __n > Self::capacity(this) {
            if __n > Self::max_size(this) {
                Self::__throw_length_error();
            }
            rt::scoped!(
                __split_buffer<_Tp>,
                v = __split_buffer::<_Tp>::new(
                    __n,
                    Self::size(this),
                    *__vector_layout::__alloc_mut(&raw mut (*this).__layout)
                )
            );
            __vector_layout::__relocate(&raw mut (*this).__layout, &raw mut v);
        }
    }

    #[inline]
    pub unsafe fn reserve_3(this: *mut Self, __n: usize)
    where
        __split_buffer<_Tp>: rt::Destroy,
        allocator<_Tp>: Allocate<_Tp>,
        *mut _Tp: DestroyAt<(), 0>,
        _Tp: Ctor<*mut _Tp, 0, (), (), (), (), (), (), (), (), (), ()>,
    {
        if __n > Self::capacity(this) {
            if __n > Self::max_size(this) {
                Self::__throw_length_error();
            }
            rt::scoped!(
                __split_buffer<_Tp>,
                v = __split_buffer::<_Tp>::new(
                    __n,
                    Self::size(this),
                    *__vector_layout::__alloc_mut(&raw mut (*this).__layout)
                )
            );
            __vector_layout::<_Tp, allocator<_Tp>>::__relocate_split_buffer_2(&raw mut (*this).__layout, &raw mut v);
        }
    }

    #[inline]
    pub unsafe fn reserve_2(this: *mut Self, __n: usize)
    where
        __split_buffer<_Tp>: rt::Destroy,
        allocator<_Tp>: Allocate<_Tp>,
        *mut _Tp: DestroyAt<(), 0>,
        _Tp: NewWithZone<*mut _Tp, (), false, (), (), false>,
    {
        if __n > Self::capacity(this) {
            if __n > Self::max_size(this) {
                Self::__throw_length_error();
            }
            rt::scoped!(
                __split_buffer<_Tp>,
                v = __split_buffer::<_Tp>::new(
                    __n,
                    Self::size(this),
                    *__vector_layout::__alloc_mut(&raw mut (*this).__layout)
                )
            );
            __vector_layout::<_Tp, allocator<_Tp>>::__relocate_split_buffer(&raw mut (*this).__layout, &raw mut v);
        }
    }

    #[inline]
    pub unsafe fn reserve_6(this: *mut Self, __n: usize)
    where
        __split_buffer<_Tp>: rt::Destroy,
        allocator<_Tp>: Allocate<_Tp>,
        _Tp: Ctor<*mut _Tp, 0, (), (), (), (), (), (), (), (), (), ()>,
        *mut _Tp: DestroyAt<(), 0>,
    {
        if __n > Self::capacity(this) {
            if __n > Self::max_size(this) {
                Self::__throw_length_error();
            }
            rt::scoped!(
                __split_buffer<_Tp>,
                v = __split_buffer::<_Tp>::new(
                    __n,
                    Self::size(this),
                    *__vector_layout::__alloc_mut(&raw mut (*this).__layout)
                )
            );
            __vector_layout::<_Tp, allocator<_Tp>>::__relocate_split_buffer_3(&raw mut (*this).__layout, &raw mut v);
        }
    }

    #[inline]
    pub unsafe fn shrink_to_fit(this: *mut Self)
    where
        __split_buffer<_Tp>: rt::Destroy,
        allocator<_Tp>: Allocate<_Tp>,
    {
        if Self::capacity(this) > Self::size(this) {
            rt::scoped!(
                __split_buffer<_Tp>,
                v = __split_buffer::<_Tp>::new(
                    Self::size(this),
                    Self::size(this),
                    *__vector_layout::__alloc_mut(&raw mut (*this).__layout)
                )
            );
            // The Standard mandates shrink_to_fit() does not increase the capacity.
            // With equal capacity keep the existing buffer. This avoids extra work
            // due to swapping the elements.
            if __split_buffer_size_layout::capacity(&raw const v.base) < Self::capacity(this) {
                __vector_layout::__relocate(&raw mut (*this).__layout, &raw mut v);
            }
        }
    }

    #[inline(never)]
    pub unsafe fn __emplace_back_slow_path_with_arg_2(this: *mut Self, __args: _Tp) -> *mut _Tp
    where
        __split_buffer<_Tp>: rt::Destroy,
        allocator<_Tp>: Allocate<_Tp>,
    {
        rt::scoped!(
            __split_buffer<_Tp>,
            v = __split_buffer::<_Tp>::new(
                Self::__recommend(this, Self::size(this).wrapping_add(1)),
                Self::size(this),
                *__vector_layout::__alloc_mut(&raw mut (*this).__layout)
            )
        );
        //    __v.emplace_back(std::forward<_Args>(__args)...);
        let mut end = __split_buffer_size_layout::end(&raw mut v.base);
        allocator_traits::<allocator<_Tp>>::construct_with_arg_ref(
            *__vector_layout::__alloc_mut(&raw mut (*this).__layout),
            end,
            __args,
        );
        end = end.add(1);
        __split_buffer_size_layout::__set_sentinel(&raw mut v.base, end);
        __vector_layout::__relocate(&raw mut (*this).__layout, &raw mut v);
        end
    }

    #[inline(never)]
    pub unsafe fn __emplace_back_slow_path(this: *mut Self, __args: *mut _Tp) -> *mut _Tp
    where
        __split_buffer<_Tp>: rt::Destroy,
        allocator<_Tp>: Allocate<_Tp>,
    {
        rt::scoped!(
            __split_buffer<_Tp>,
            v = __split_buffer::<_Tp>::new(
                Self::__recommend(this, Self::size(this).wrapping_add(1)),
                Self::size(this),
                *__vector_layout::__alloc_mut(&raw mut (*this).__layout)
            )
        );
        //    __v.emplace_back(std::forward<_Args>(__args)...);
        let mut end = __split_buffer_size_layout::end(&raw mut v.base);
        allocator_traits::<allocator<_Tp>>::construct_with_arg_ref_2(
            *__vector_layout::__alloc_mut(&raw mut (*this).__layout),
            end,
            __args,
        );
        end = end.add(1);
        __split_buffer_size_layout::__set_sentinel(&raw mut v.base, end);
        __vector_layout::__relocate(&raw mut (*this).__layout, &raw mut v);
        end
    }

    #[inline(never)]
    pub unsafe fn __emplace_back_slow_path_with_arg_7<T: Copy>(this: *mut Self, __args: T) -> *mut _Tp
    where
        __split_buffer<_Tp>: rt::Destroy,
        allocator<_Tp>: Allocate<_Tp>,
        *mut _Tp: DestroyAt<(), 0>,
        _Tp: Ctor<T, 0, (), (), (), (), (), (), (), (), (), ()>
            + Ctor<*mut _Tp, 0, (), (), (), (), (), (), (), (), (), ()>,
    {
        rt::scoped!(
            __split_buffer<_Tp>,
            v = __split_buffer::<_Tp>::new(
                Self::__recommend(this, Self::size(this).wrapping_add(1)),
                Self::size(this),
                *__vector_layout::__alloc_mut(&raw mut (*this).__layout)
            )
        );
        //    __v.emplace_back(std::forward<_Args>(__args)...);
        let mut end = __split_buffer_size_layout::end(&raw mut v.base);
        allocator_traits::<allocator<_Tp>>::construct_with_arg_ref_3::<_, _, _, 0>(
            *__vector_layout::__alloc_mut(&raw mut (*this).__layout),
            end,
            __args,
        );
        end = end.add(1);
        __split_buffer_size_layout::__set_sentinel(&raw mut v.base, end);
        __vector_layout::<_Tp, allocator<_Tp>>::__relocate_split_buffer_2(&raw mut (*this).__layout, &raw mut v);
        end
    }

    #[inline(never)]
    pub unsafe fn __emplace_back_slow_path_with_arg_4<T: Copy>(this: *mut Self, __args: T) -> *mut _Tp
    where
        __split_buffer<_Tp>: rt::Destroy,
        allocator<_Tp>: Allocate<_Tp>,
        *mut _Tp: DestroyAt<(), 0>,
        _Tp: NewWithZone<T, (), false, (), (), false> + NewWithZone<*mut _Tp, (), false, (), (), false>,
    {
        rt::scoped!(
            __split_buffer<_Tp>,
            v = __split_buffer::<_Tp>::new(
                Self::__recommend(this, Self::size(this).wrapping_add(1)),
                Self::size(this),
                *__vector_layout::__alloc_mut(&raw mut (*this).__layout)
            )
        );
        //    __v.emplace_back(std::forward<_Args>(__args)...);
        let mut end = __split_buffer_size_layout::end(&raw mut v.base);
        allocator_traits::construct_with_arg::<_, _, (), false, (), (), false>(
            *__vector_layout::__alloc_mut(&raw mut (*this).__layout),
            end,
            __args,
        );
        end = end.add(1);
        __split_buffer_size_layout::__set_sentinel(&raw mut v.base, end);
        __vector_layout::<_Tp, allocator<_Tp>>::__relocate_split_buffer(&raw mut (*this).__layout, &raw mut v);
        end
    }

    #[inline(never)]
    pub unsafe fn __emplace_back_slow_path_3(this: *mut Self) -> *mut _Tp
    where
        __split_buffer<_Tp>: rt::Destroy,
        allocator<_Tp>: Allocate<_Tp>,
        _Tp: v8_maybe::New + NewWithZone<*mut _Tp, (), false, (), (), false>,
        *mut _Tp: DestroyAt<(), 0>,
    {
        rt::scoped!(
            __split_buffer<_Tp>,
            v = __split_buffer::<_Tp>::new(
                Self::__recommend(this, Self::size(this).wrapping_add(1)),
                Self::size(this),
                *__vector_layout::__alloc_mut(&raw mut (*this).__layout)
            )
        );
        //    __v.emplace_back(std::forward<_Args>(__args)...);
        let mut end = __split_buffer_size_layout::end(&raw mut v.base);
        allocator_traits::<allocator<_Tp>>::construct(*__vector_layout::__alloc_mut(&raw mut (*this).__layout), end);
        end = end.add(1);
        __split_buffer_size_layout::__set_sentinel(&raw mut v.base, end);
        __vector_layout::<_Tp, allocator<_Tp>>::__relocate_split_buffer(&raw mut (*this).__layout, &raw mut v);
        end
    }

    #[inline(never)]
    pub unsafe fn __emplace_back_slow_path_4(this: *mut Self) -> *mut _Tp
    where
        __split_buffer<_Tp>: rt::Destroy,
        allocator<_Tp>: Allocate<_Tp>,
        allocator_traits<allocator<_Tp>>: memory::Construct<allocator<_Tp>, _Tp>,
        *mut _Tp: DestroyAt<(), 0>,
        _Tp: Ctor<*mut _Tp, 0, (), (), (), (), (), (), (), (), (), ()>,
    {
        rt::scoped!(
            __split_buffer<_Tp>,
            v = __split_buffer::<_Tp>::new(
                Self::__recommend(this, Self::size(this).wrapping_add(1)),
                Self::size(this),
                *__vector_layout::__alloc_mut(&raw mut (*this).__layout)
            )
        );
        //    __v.emplace_back(std::forward<_Args>(__args)...);
        let mut end = __split_buffer_size_layout::end(&raw mut v.base);
        <allocator_traits<allocator<_Tp>> as memory::Construct<allocator<_Tp>, _Tp>>::construct(
            *__vector_layout::__alloc_mut(&raw mut (*this).__layout),
            end,
        );
        end = end.add(1);
        __split_buffer_size_layout::__set_sentinel(&raw mut v.base, end);
        __vector_layout::<_Tp, allocator<_Tp>>::__relocate_split_buffer_2(&raw mut (*this).__layout, &raw mut v);
        end
    }

    #[inline(never)]
    pub unsafe fn __emplace_back_slow_path_with_arg<T: Copy>(this: *mut Self, __args: *mut T) -> *mut _Tp
    where
        __split_buffer<_Tp>: rt::Destroy,
        allocator<_Tp>: Allocate<_Tp>,
        _Tp: NewWithZone<T, (), false, (), (), false> + NewWithZone<*mut _Tp, (), false, (), (), false>,
        *mut _Tp: DestroyAt<(), 0>,
    {
        rt::scoped!(
            __split_buffer<_Tp>,
            v = __split_buffer::<_Tp>::new(
                Self::__recommend(this, Self::size(this).wrapping_add(1)),
                Self::size(this),
                *__vector_layout::__alloc_mut(&raw mut (*this).__layout)
            )
        );
        //    __v.emplace_back(std::forward<_Args>(__args)...);
        let mut end = __split_buffer_size_layout::end(&raw mut v.base);
        allocator_traits::construct_with_arg::<_, _, (), false, (), (), false>(
            *__vector_layout::__alloc_mut(&raw mut (*this).__layout),
            end,
            *__args,
        );
        end = end.add(1);
        __split_buffer_size_layout::__set_sentinel(&raw mut v.base, end);
        __vector_layout::<_Tp, allocator<_Tp>>::__relocate_split_buffer(&raw mut (*this).__layout, &raw mut v);
        end
    }

    #[inline(never)]
    pub unsafe fn __emplace_back_slow_path_2(this: *mut Self) -> *mut _Tp
    where
        __split_buffer<_Tp>: rt::Destroy,
        allocator<_Tp>: Allocate<_Tp>,
        allocator_traits<allocator<_Tp>>: memory::Construct<allocator<_Tp>, _Tp>,
    {
        rt::scoped!(
            __split_buffer<_Tp>,
            v = __split_buffer::<_Tp>::new(
                Self::__recommend(this, Self::size(this).wrapping_add(1)),
                Self::size(this),
                *__vector_layout::__alloc_mut(&raw mut (*this).__layout)
            )
        );
        //    __v.emplace_back(std::forward<_Args>(__args)...);
        let mut end = __split_buffer_size_layout::end(&raw mut v.base);
        <allocator_traits<allocator<_Tp>> as memory::Construct<allocator<_Tp>, _Tp>>::construct(
            *__vector_layout::__alloc_mut(&raw mut (*this).__layout),
            end,
        );
        end = end.add(1);
        __split_buffer_size_layout::__set_sentinel(&raw mut v.base, end);
        __vector_layout::__relocate(&raw mut (*this).__layout, &raw mut v);
        end
    }

    #[inline(never)]
    pub unsafe fn __emplace_back_slow_path_ref_ref_ref<T: Copy, U: Copy>(
        this: *mut Self,
        __args: *mut T,
        __args_2: *mut U,
    ) -> *mut _Tp
    where
        __split_buffer<_Tp>: rt::Destroy,
        allocator<_Tp>: Allocate<_Tp>,
        *mut _Tp: ConstructAt<T, U, *mut T, *mut U> + DestroyAt<(), 0>,
        _Tp: NewWithZone<*mut _Tp, (), false, (), (), false>,
    {
        rt::scoped!(
            __split_buffer<_Tp>,
            v = __split_buffer::<_Tp>::new(
                Self::__recommend(this, Self::size(this).wrapping_add(1)),
                Self::size(this),
                *__vector_layout::__alloc_mut(&raw mut (*this).__layout)
            )
        );
        //    __v.emplace_back(std::forward<_Args>(__args)...);
        let mut end = __split_buffer_size_layout::end(&raw mut v.base);
        allocator_traits::<allocator<_Tp>>::construct_with_2_args::<_Tp, *mut T, *mut U, allocator<_Tp>, T, U>(
            *__vector_layout::__alloc_mut(&raw mut (*this).__layout),
            end,
            *__args,
            *__args_2,
        );
        end = end.add(1);
        __split_buffer_size_layout::__set_sentinel(&raw mut v.base, end);
        __vector_layout::<_Tp, allocator<_Tp>>::__relocate_split_buffer(&raw mut (*this).__layout, &raw mut v);
        end
    }

    #[inline(never)]
    pub unsafe fn __emplace_back_slow_path_with_3_args_2<T: Copy, U: Copy, V: Copy>(
        this: *mut Self,
        __args: T,
        __args_2: U,
        __args_3: V,
    ) -> *mut _Tp
    where
        __split_buffer<_Tp>: rt::Destroy,
        allocator<_Tp>: Allocate<_Tp>,
        _Tp: NewWith3Values<T, U, V, (), ()>,
    {
        rt::scoped!(
            __split_buffer<_Tp>,
            v = __split_buffer::<_Tp>::new(
                Self::__recommend(this, Self::size(this).wrapping_add(1)),
                Self::size(this),
                *__vector_layout::__alloc_mut(&raw mut (*this).__layout)
            )
        );
        //    __v.emplace_back(std::forward<_Args>(__args)...);
        let mut end = __split_buffer_size_layout::end(&raw mut v.base);
        allocator_traits::<allocator<_Tp>>::construct_with_3_args_ref::<_, _, _, _, _, (), ()>(
            *__vector_layout::__alloc_mut(&raw mut (*this).__layout),
            end,
            __args,
            __args_2,
            __args_3,
        );
        end = end.add(1);
        __split_buffer_size_layout::__set_sentinel(&raw mut v.base, end);
        __vector_layout::__relocate(&raw mut (*this).__layout, &raw mut v);
        end
    }

    #[inline(never)]
    pub unsafe fn __emplace_back_slow_path_with_arg_8(this: *mut Self, __args: *const _Tp) -> *mut _Tp
    where
        __split_buffer<_Tp>: rt::Destroy,
        allocator<_Tp>: Allocate<_Tp>,
    {
        rt::scoped!(
            __split_buffer<_Tp>,
            v = __split_buffer::<_Tp>::new(
                Self::__recommend(this, Self::size(this).wrapping_add(1)),
                Self::size(this),
                *__vector_layout::__alloc_mut(&raw mut (*this).__layout)
            )
        );
        //    __v.emplace_back(std::forward<_Args>(__args)...);
        let mut end = __split_buffer_size_layout::end(&raw mut v.base);
        allocator_traits::<allocator<_Tp>>::construct_with_arg_ref_4(
            *__vector_layout::__alloc_mut(&raw mut (*this).__layout),
            end,
            __args,
        );
        end = end.add(1);
        __split_buffer_size_layout::__set_sentinel(&raw mut v.base, end);
        __vector_layout::__relocate(&raw mut (*this).__layout, &raw mut v);
        end
    }

    #[inline(never)]
    pub unsafe fn __emplace_back_slow_path_with_2_args<_Args0: Copy, _Args1: Copy, T: Copy, U: Copy>(
        this: *mut Self,
        __args: T,
        __args_2: U,
    ) -> *mut _Tp
    where
        __split_buffer<_Tp>: rt::Destroy,
        allocator<_Tp>: Allocate<_Tp>,
        *mut _Tp: ConstructAt<T, U, _Args0, _Args1>,
    {
        rt::scoped!(
            __split_buffer<_Tp>,
            v = __split_buffer::<_Tp>::new(
                Self::__recommend(this, Self::size(this).wrapping_add(1)),
                Self::size(this),
                *__vector_layout::__alloc_mut(&raw mut (*this).__layout)
            )
        );
        //    __v.emplace_back(std::forward<_Args>(__args)...);
        let mut end = __split_buffer_size_layout::end(&raw mut v.base);
        allocator_traits::<allocator<_Tp>>::construct_with_2_args::<_Tp, _Args0, _Args1, allocator<_Tp>, T, U>(
            *__vector_layout::__alloc_mut(&raw mut (*this).__layout),
            end,
            __args,
            __args_2,
        );
        end = end.add(1);
        __split_buffer_size_layout::__set_sentinel(&raw mut v.base, end);
        __vector_layout::__relocate(&raw mut (*this).__layout, &raw mut v);
        end
    }

    #[inline(never)]
    pub unsafe fn __emplace_back_slow_path_with_arg_3<T: Copy>(this: *mut Self, __args: T) -> *mut _Tp
    where
        __split_buffer<_Tp>: rt::Destroy,
        allocator<_Tp>: Allocate<_Tp>,
        _Tp: NewWithZone<T, (), false, (), (), false>,
    {
        rt::scoped!(
            __split_buffer<_Tp>,
            v = __split_buffer::<_Tp>::new(
                Self::__recommend(this, Self::size(this).wrapping_add(1)),
                Self::size(this),
                *__vector_layout::__alloc_mut(&raw mut (*this).__layout)
            )
        );
        //    __v.emplace_back(std::forward<_Args>(__args)...);
        let mut end = __split_buffer_size_layout::end(&raw mut v.base);
        allocator_traits::construct_with_arg::<_, _, (), false, (), (), false>(
            *__vector_layout::__alloc_mut(&raw mut (*this).__layout),
            end,
            __args,
        );
        end = end.add(1);
        __split_buffer_size_layout::__set_sentinel(&raw mut v.base, end);
        __vector_layout::__relocate(&raw mut (*this).__layout, &raw mut v);
        end
    }

    #[inline(never)]
    pub unsafe fn __emplace_back_slow_path_with_arg_6<T: Copy, U: Copy, V: Copy, W: Copy>(
        this: *mut Self,
        __args: *mut *mut T,
    ) -> *mut _Tp
    where
        __split_buffer<_Tp>: rt::Destroy,
        allocator<_Tp>: Allocate<_Tp>,
        _Tp: NewWithDynamicImportData<*mut T, U, V, W>,
    {
        rt::scoped!(
            __split_buffer<_Tp>,
            v = __split_buffer::<_Tp>::new(
                Self::__recommend(this, Self::size(this).wrapping_add(1)),
                Self::size(this),
                *__vector_layout::__alloc_mut(&raw mut (*this).__layout)
            )
        );
        //    __v.emplace_back(std::forward<_Args>(__args)...);
        let mut end = __split_buffer_size_layout::end(&raw mut v.base);
        allocator_traits::<allocator<_Tp>>::construct_with_arg_allocator_8::<T, U, V, W>(
            *__vector_layout::__alloc_mut(&raw mut (*this).__layout),
            end,
            *__args,
        );
        end = end.add(1);
        __split_buffer_size_layout::__set_sentinel(&raw mut v.base, end);
        __vector_layout::__relocate(&raw mut (*this).__layout, &raw mut v);
        end
    }

    #[inline(never)]
    pub unsafe fn __emplace_back_slow_path_ref_2(this: *mut Self, __args: *mut _Tp) -> *mut _Tp
    where
        __split_buffer<_Tp>: rt::Destroy,
        allocator<_Tp>: Allocate<_Tp>,
        _Tp: NewWithZone<_Tp, (), false, (), (), false>,
    {
        rt::scoped!(
            __split_buffer<_Tp>,
            v = __split_buffer::<_Tp>::new(
                Self::__recommend(this, Self::size(this).wrapping_add(1)),
                Self::size(this),
                *__vector_layout::__alloc_mut(&raw mut (*this).__layout)
            )
        );
        //    __v.emplace_back(std::forward<_Args>(__args)...);
        let mut end = __split_buffer_size_layout::end(&raw mut v.base);
        allocator_traits::construct_with_arg::<_, _, (), false, (), (), false>(
            *__vector_layout::__alloc_mut(&raw mut (*this).__layout),
            end,
            *__args,
        );
        end = end.add(1);
        __split_buffer_size_layout::__set_sentinel(&raw mut v.base, end);
        __vector_layout::__relocate(&raw mut (*this).__layout, &raw mut v);
        end
    }

    #[inline(never)]
    pub unsafe fn __emplace_back_slow_path_with_3_args<
        _Args0: Copy,
        _Args1: Copy,
        _Args2: Copy,
        T: Copy,
        U: Copy,
        V: Copy,
    >(
        this: *mut Self,
        __args: T,
        __args_2: U,
        __args_3: V,
    ) -> *mut _Tp
    where
        __split_buffer<_Tp>: rt::Destroy,
        allocator<_Tp>: Allocate<_Tp>,
        *mut _Tp: ConstructAtI32Pair<T, U, V, _Args0, _Args1, _Args2, (), 0>,
    {
        rt::scoped!(
            __split_buffer<_Tp>,
            v = __split_buffer::<_Tp>::new(
                Self::__recommend(this, Self::size(this).wrapping_add(1)),
                Self::size(this),
                *__vector_layout::__alloc_mut(&raw mut (*this).__layout)
            )
        );
        //    __v.emplace_back(std::forward<_Args>(__args)...);
        let mut end = __split_buffer_size_layout::end(&raw mut v.base);
        allocator_traits::<allocator<_Tp>>::construct_with_3_args::<_, _Args0, _Args1, _Args2, _, _, _, _, (), 0>(
            *__vector_layout::__alloc_mut(&raw mut (*this).__layout),
            end,
            __args,
            __args_2,
            __args_3,
        );
        end = end.add(1);
        __split_buffer_size_layout::__set_sentinel(&raw mut v.base, end);
        __vector_layout::__relocate(&raw mut (*this).__layout, &raw mut v);
        end
    }

    #[inline(never)]
    pub unsafe fn __emplace_back_slow_path_7(this: *mut Self, __args: *mut _Tp) -> *mut _Tp
    where
        __split_buffer<_Tp>: rt::Destroy,
        allocator<_Tp>: Allocate<_Tp>,
        _Tp: Ctor<*mut _Tp, 0, (), (), (), (), (), (), (), (), (), ()>,
        *mut _Tp: DestroyAt<(), 0>,
    {
        rt::scoped!(
            __split_buffer<_Tp>,
            v = __split_buffer::<_Tp>::new(
                Self::__recommend(this, Self::size(this).wrapping_add(1)),
                Self::size(this),
                *__vector_layout::__alloc_mut(&raw mut (*this).__layout)
            )
        );
        //    __v.emplace_back(std::forward<_Args>(__args)...);
        let mut end = __split_buffer_size_layout::end(&raw mut v.base);
        allocator_traits::<allocator<_Tp>>::construct_move_allocator(
            *__vector_layout::__alloc_mut(&raw mut (*this).__layout),
            end,
            __args,
        );
        end = end.add(1);
        __split_buffer_size_layout::__set_sentinel(&raw mut v.base, end);
        __vector_layout::<_Tp, allocator<_Tp>>::__relocate_split_buffer_3(&raw mut (*this).__layout, &raw mut v);
        end
    }

    #[inline(never)]
    pub unsafe fn __emplace_back_slow_path_8<_Args0: Copy, _Args2: Copy, T: Copy>(
        this: *mut Self,
        __args: _Args0,
        __args_2: *mut T,
        __args_3: _Args2,
    ) -> *mut _Tp
    where
        __split_buffer<_Tp>: rt::Destroy,
        allocator<_Tp>: Allocate<_Tp>,
        *mut _Tp: ConstructAtClassType<_Args0, *mut T, _Args2, _Args0, *mut T, _Args2> + DestroyAt<(), 0>,
        _Tp: NewWithZone<*mut _Tp, (), false, (), (), false>,
    {
        rt::scoped!(
            __split_buffer<_Tp>,
            v = __split_buffer::<_Tp>::new(
                Self::__recommend(this, Self::size(this).wrapping_add(1)),
                Self::size(this),
                *__vector_layout::__alloc_mut(&raw mut (*this).__layout)
            )
        );
        //    __v.emplace_back(std::forward<_Args>(__args)...);
        let mut end = __split_buffer_size_layout::end(&raw mut v.base);
        allocator_traits::construct_with_3_args_allocator::<_, _Args0, *mut T, _Args2, _, _, _>(
            *__vector_layout::__alloc_mut(&raw mut (*this).__layout),
            end,
            __args,
            __args_2,
            __args_3,
        );
        end = end.add(1);
        __split_buffer_size_layout::__set_sentinel(&raw mut v.base, end);
        __vector_layout::<_Tp, allocator<_Tp>>::__relocate_split_buffer(&raw mut (*this).__layout, &raw mut v);
        end
    }

    #[inline(never)]
    pub unsafe fn __emplace_back_slow_path_ref_3<_Args1: Copy, _Args2: Copy, T: Copy, U: Copy>(
        this: *mut Self,
        __args: *mut T,
        __args_2: *mut U,
        __args_3: *mut _Args2,
    ) -> *mut _Tp
    where
        __split_buffer<_Tp>: rt::Destroy,
        allocator<_Tp>: Allocate<_Tp>,
        *mut _Tp: ConstructAtClassType<T, U, *mut _Args2, *mut T, _Args1, _Args2> + DestroyAt<(), 0>,
        _Tp: NewWithZone<*mut _Tp, (), false, (), (), false>,
    {
        rt::scoped!(
            __split_buffer<_Tp>,
            v = __split_buffer::<_Tp>::new(
                Self::__recommend(this, Self::size(this).wrapping_add(1)),
                Self::size(this),
                *__vector_layout::__alloc_mut(&raw mut (*this).__layout)
            )
        );
        //    __v.emplace_back(std::forward<_Args>(__args)...);
        let mut end = __split_buffer_size_layout::end(&raw mut v.base);
        allocator_traits::construct_with_3_args_allocator::<_, *mut T, _Args1, _Args2, _, _, _>(
            *__vector_layout::__alloc_mut(&raw mut (*this).__layout),
            end,
            *__args,
            *__args_2,
            __args_3,
        );
        end = end.add(1);
        __split_buffer_size_layout::__set_sentinel(&raw mut v.base, end);
        __vector_layout::<_Tp, allocator<_Tp>>::__relocate_split_buffer(&raw mut (*this).__layout, &raw mut v);
        end
    }

    #[inline(never)]
    pub unsafe fn __emplace_back_slow_path_ref<
        _Args0: Copy,
        _Args1: Copy,
        _Args3: Copy,
        _Args4: Copy,
        T: Copy,
        U: Copy,
        V: Copy,
        W: Copy,
        X: Copy,
    >(
        this: *mut Self,
        __args: T,
        __args_2: U,
        __args_3: V,
        __args_4: W,
        __args_5: X,
    ) -> *mut _Tp
    where
        __split_buffer<_Tp>: rt::Destroy,
        allocator<_Tp>: Allocate<_Tp>,
        allocator_traits<allocator<_Tp>>:
            ConstructRelativeDateTimeFormatter<_Tp, T, U, V, W, X, _Args0, _Args1, *mut V, _Args3, _Args4>,
    {
        rt::scoped!(
            __split_buffer<_Tp>,
            v = __split_buffer::<_Tp>::new(
                Self::__recommend(this, Self::size(this).wrapping_add(1)),
                Self::size(this),
                *__vector_layout::__alloc_mut(&raw mut (*this).__layout)
            )
        );
        //    __v.emplace_back(std::forward<_Args>(__args)...);
        let mut end = __split_buffer_size_layout::end(&raw mut v.base);
        <allocator_traits<allocator<_Tp>> as ConstructRelativeDateTimeFormatter<
            _Tp,
            T,
            U,
            V,
            W,
            X,
            _Args0,
            _Args1,
            *mut V,
            _Args3,
            _Args4,
        >>::construct(
            *__vector_layout::__alloc_mut(&raw mut (*this).__layout),
            end,
            __args,
            __args_2,
            __args_3,
            __args_4,
            __args_5,
        );
        end = end.add(1);
        __split_buffer_size_layout::__set_sentinel(&raw mut v.base, end);
        __vector_layout::__relocate(&raw mut (*this).__layout, &raw mut v);
        end
    }

    #[inline(never)]
    pub unsafe fn __emplace_back_slow_path_ref_ref<T: Copy, U: Copy, V: Copy, W: Copy>(
        this: *mut Self,
        __args: T,
        __args_2: U,
        __args_3: V,
        __args_4: W,
    ) -> *mut _Tp
    where
        __split_buffer<_Tp>: rt::Destroy,
        allocator<_Tp>: Allocate<_Tp>,
        _Tp: NewWithIsolateAndState<T, U, V, W>,
    {
        rt::scoped!(
            __split_buffer<_Tp>,
            v = __split_buffer::<_Tp>::new(
                Self::__recommend(this, Self::size(this).wrapping_add(1)),
                Self::size(this),
                *__vector_layout::__alloc_mut(&raw mut (*this).__layout)
            )
        );
        //    __v.emplace_back(std::forward<_Args>(__args)...);
        let mut end = __split_buffer_size_layout::end(&raw mut v.base);
        allocator_traits::<allocator<_Tp>>::construct_with_4_args(
            *__vector_layout::__alloc_mut(&raw mut (*this).__layout),
            end,
            __args,
            __args_2,
            __args_3,
            __args_4,
        );
        end = end.add(1);
        __split_buffer_size_layout::__set_sentinel(&raw mut v.base, end);
        __vector_layout::__relocate(&raw mut (*this).__layout, &raw mut v);
        end
    }

    #[inline]
    pub unsafe fn emplace_back_with_arg_2(this: *mut Self, __args: _Tp) -> *mut _Tp
    where
        __split_buffer<_Tp>: rt::Destroy,
        allocator<_Tp>: Allocate<_Tp>,
    {
        if Self::size(this) != Self::capacity(this) {
            allocator_traits::<allocator<_Tp>>::construct_with_arg_ref(
                *__vector_layout::__alloc_mut(&raw mut (*this).__layout),
                __vector_layout::__end_ptr_mut(&raw mut (*this).__layout),
                __args,
            );
            __vector_layout::__change_size(&raw mut (*this).__layout, 1);
        } else {
            Self::__emplace_back_slow_path_with_arg_2(this, __args);
        }
        __vector_layout::__end_ptr_mut(&raw mut (*this).__layout).sub(1)
    }

    #[inline]
    pub unsafe fn emplace_back_4(this: *mut Self, __args: *mut _Tp) -> *mut _Tp
    where
        __split_buffer<_Tp>: rt::Destroy,
        allocator<_Tp>: Allocate<_Tp>,
    {
        if Self::size(this) != Self::capacity(this) {
            allocator_traits::<allocator<_Tp>>::construct_with_arg_ref_2(
                *__vector_layout::__alloc_mut(&raw mut (*this).__layout),
                __vector_layout::__end_ptr_mut(&raw mut (*this).__layout),
                __args,
            );
            __vector_layout::__change_size(&raw mut (*this).__layout, 1);
        } else {
            Self::__emplace_back_slow_path(this, __args);
        }
        __vector_layout::__end_ptr_mut(&raw mut (*this).__layout).sub(1)
    }

    #[inline]
    pub unsafe fn emplace_back_with_arg_3<T: Copy>(this: *mut Self, __args: T) -> *mut _Tp
    where
        __split_buffer<_Tp>: rt::Destroy,
        allocator<_Tp>: Allocate<_Tp>,
        *mut _Tp: DestroyAt<(), 0>,
        _Tp: Ctor<T, 0, (), (), (), (), (), (), (), (), (), ()>
            + Ctor<*mut _Tp, 0, (), (), (), (), (), (), (), (), (), ()>,
    {
        if Self::size(this) != Self::capacity(this) {
            allocator_traits::<allocator<_Tp>>::construct_with_arg_ref_3::<_, _, _, 0>(
                *__vector_layout::__alloc_mut(&raw mut (*this).__layout),
                __vector_layout::__end_ptr_mut(&raw mut (*this).__layout),
                __args,
            );
            __vector_layout::__change_size(&raw mut (*this).__layout, 1);
        } else {
            Self::__emplace_back_slow_path_with_arg_7::<T>(this, __args);
        }
        __vector_layout::__end_ptr_mut(&raw mut (*this).__layout).sub(1)
    }

    #[inline]
    pub unsafe fn emplace_back_with_arg_4<T: Copy>(this: *mut Self, __args: T) -> *mut _Tp
    where
        __split_buffer<_Tp>: rt::Destroy,
        allocator<_Tp>: Allocate<_Tp>,
        *mut _Tp: DestroyAt<(), 0>,
        _Tp: NewWithZone<T, (), false, (), (), false> + NewWithZone<*mut _Tp, (), false, (), (), false>,
    {
        if Self::size(this) != Self::capacity(this) {
            allocator_traits::construct_with_arg::<_, _, (), false, (), (), false>(
                *__vector_layout::__alloc_mut(&raw mut (*this).__layout),
                __vector_layout::__end_ptr_mut(&raw mut (*this).__layout),
                __args,
            );
            __vector_layout::__change_size(&raw mut (*this).__layout, 1);
        } else {
            Self::__emplace_back_slow_path_with_arg_4::<T>(this, __args);
        }
        __vector_layout::__end_ptr_mut(&raw mut (*this).__layout).sub(1)
    }

    #[inline]
    pub unsafe fn emplace_back_2(this: *mut Self) -> *mut _Tp
    where
        __split_buffer<_Tp>: rt::Destroy,
        _Tp: v8_maybe::New + NewWithZone<*mut _Tp, (), false, (), (), false>,
        allocator<_Tp>: Allocate<_Tp>,
        *mut _Tp: DestroyAt<(), 0>,
    {
        if Self::size(this) != Self::capacity(this) {
            allocator_traits::<allocator<_Tp>>::construct(
                *__vector_layout::__alloc_mut(&raw mut (*this).__layout),
                __vector_layout::__end_ptr_mut(&raw mut (*this).__layout),
            );
            __vector_layout::__change_size(&raw mut (*this).__layout, 1);
        } else {
            Self::__emplace_back_slow_path_3(this);
        }
        __vector_layout::__end_ptr_mut(&raw mut (*this).__layout).sub(1)
    }

    #[inline]
    pub unsafe fn emplace_back_3(this: *mut Self) -> *mut _Tp
    where
        __split_buffer<_Tp>: rt::Destroy,
        allocator_traits<allocator<_Tp>>: memory::Construct<allocator<_Tp>, _Tp>,
        allocator<_Tp>: Allocate<_Tp>,
        *mut _Tp: DestroyAt<(), 0>,
        _Tp: Ctor<*mut _Tp, 0, (), (), (), (), (), (), (), (), (), ()>,
    {
        if Self::size(this) != Self::capacity(this) {
            <allocator_traits<allocator<_Tp>> as memory::Construct<allocator<_Tp>, _Tp>>::construct(
                *__vector_layout::__alloc_mut(&raw mut (*this).__layout),
                __vector_layout::__end_ptr_mut(&raw mut (*this).__layout),
            );
            __vector_layout::__change_size(&raw mut (*this).__layout, 1);
        } else {
            Self::__emplace_back_slow_path_4(this);
        }
        __vector_layout::__end_ptr_mut(&raw mut (*this).__layout).sub(1)
    }

    #[inline]
    pub unsafe fn emplace_back(this: *mut Self) -> *mut _Tp
    where
        __split_buffer<_Tp>: rt::Destroy,
        allocator_traits<allocator<_Tp>>: memory::Construct<allocator<_Tp>, _Tp>,
        allocator<_Tp>: Allocate<_Tp>,
    {
        if Self::size(this) != Self::capacity(this) {
            <allocator_traits<allocator<_Tp>> as memory::Construct<allocator<_Tp>, _Tp>>::construct(
                *__vector_layout::__alloc_mut(&raw mut (*this).__layout),
                __vector_layout::__end_ptr_mut(&raw mut (*this).__layout),
            );
            __vector_layout::__change_size(&raw mut (*this).__layout, 1);
        } else {
            Self::__emplace_back_slow_path_2(this);
        }
        __vector_layout::__end_ptr_mut(&raw mut (*this).__layout).sub(1)
    }

    #[inline]
    pub unsafe fn emplace_back_with_3_args<T: Copy, U: Copy, V: Copy>(
        this: *mut Self,
        __args: T,
        __args_2: U,
        __args_3: V,
    ) -> *mut _Tp
    where
        __split_buffer<_Tp>: rt::Destroy,
        _Tp: NewWith3Values<T, U, V, (), ()>,
        allocator<_Tp>: Allocate<_Tp>,
    {
        if Self::size(this) != Self::capacity(this) {
            allocator_traits::<allocator<_Tp>>::construct_with_3_args_ref::<_, _, _, _, _, (), ()>(
                *__vector_layout::__alloc_mut(&raw mut (*this).__layout),
                __vector_layout::__end_ptr_mut(&raw mut (*this).__layout),
                __args,
                __args_2,
                __args_3,
            );
            __vector_layout::__change_size(&raw mut (*this).__layout, 1);
        } else {
            Self::__emplace_back_slow_path_with_3_args_2::<T, U, V>(this, __args, __args_2, __args_3);
        }
        __vector_layout::__end_ptr_mut(&raw mut (*this).__layout).sub(1)
    }

    #[inline]
    pub unsafe fn emplace_back_with_arg_8(this: *mut Self, __args: *const _Tp) -> *mut _Tp
    where
        __split_buffer<_Tp>: rt::Destroy,
        allocator<_Tp>: Allocate<_Tp>,
    {
        if Self::size(this) != Self::capacity(this) {
            allocator_traits::<allocator<_Tp>>::construct_with_arg_ref_4(
                *__vector_layout::__alloc_mut(&raw mut (*this).__layout),
                __vector_layout::__end_ptr_mut(&raw mut (*this).__layout),
                __args,
            );
            __vector_layout::__change_size(&raw mut (*this).__layout, 1);
        } else {
            Self::__emplace_back_slow_path_with_arg_8(this, __args);
        }
        __vector_layout::__end_ptr_mut(&raw mut (*this).__layout).sub(1)
    }

    #[inline]
    pub unsafe fn emplace_back_with_2_args<_Args0: Copy, _Args1: Copy, T: Copy, U: Copy>(
        this: *mut Self,
        __args: T,
        __args_2: U,
    ) -> *mut _Tp
    where
        __split_buffer<_Tp>: rt::Destroy,
        *mut _Tp: ConstructAt<T, U, _Args0, _Args1>,
        allocator<_Tp>: Allocate<_Tp>,
    {
        if Self::size(this) != Self::capacity(this) {
            allocator_traits::<allocator<_Tp>>::construct_with_2_args::<_Tp, _Args0, _Args1, allocator<_Tp>, T, U>(
                *__vector_layout::__alloc_mut(&raw mut (*this).__layout),
                __vector_layout::__end_ptr_mut(&raw mut (*this).__layout),
                __args,
                __args_2,
            );
            __vector_layout::__change_size(&raw mut (*this).__layout, 1);
        } else {
            Self::__emplace_back_slow_path_with_2_args::<_Args0, _Args1, T, U>(this, __args, __args_2);
        }
        __vector_layout::__end_ptr_mut(&raw mut (*this).__layout).sub(1)
    }

    #[inline]
    pub unsafe fn emplace_back_with_arg<T: Copy>(this: *mut Self, __args: T) -> *mut _Tp
    where
        __split_buffer<_Tp>: rt::Destroy,
        allocator<_Tp>: Allocate<_Tp>,
        _Tp: NewWithZone<T, (), false, (), (), false>,
    {
        if Self::size(this) != Self::capacity(this) {
            allocator_traits::construct_with_arg::<_, _, (), false, (), (), false>(
                *__vector_layout::__alloc_mut(&raw mut (*this).__layout),
                __vector_layout::__end_ptr_mut(&raw mut (*this).__layout),
                __args,
            );
            __vector_layout::__change_size(&raw mut (*this).__layout, 1);
        } else {
            Self::__emplace_back_slow_path_with_arg_3::<T>(this, __args);
        }
        __vector_layout::__end_ptr_mut(&raw mut (*this).__layout).sub(1)
    }

    #[inline]
    pub unsafe fn emplace_back_with_arg_5<T: Copy, U: Copy, V: Copy, W: Copy>(
        this: *mut Self,
        __args: *mut *mut T,
    ) -> *mut _Tp
    where
        __split_buffer<_Tp>: rt::Destroy,
        _Tp: NewWithDynamicImportData<*mut T, U, V, W>,
        allocator<_Tp>: Allocate<_Tp>,
    {
        if Self::size(this) != Self::capacity(this) {
            allocator_traits::<allocator<_Tp>>::construct_with_arg_allocator_8::<T, U, V, W>(
                *__vector_layout::__alloc_mut(&raw mut (*this).__layout),
                __vector_layout::__end_ptr_mut(&raw mut (*this).__layout),
                *__args,
            );
            __vector_layout::__change_size(&raw mut (*this).__layout, 1);
        } else {
            Self::__emplace_back_slow_path_with_arg_6::<T, U, V, W>(this, __args);
        }
        __vector_layout::__end_ptr_mut(&raw mut (*this).__layout).sub(1)
    }

    #[inline]
    pub unsafe fn emplace_back_6(this: *mut Self, __args: *mut _Tp) -> *mut _Tp
    where
        __split_buffer<_Tp>: rt::Destroy,
        _Tp: Ctor<*mut _Tp, 0, (), (), (), (), (), (), (), (), (), ()>,
        allocator<_Tp>: Allocate<_Tp>,
        *mut _Tp: DestroyAt<(), 0>,
    {
        if Self::size(this) != Self::capacity(this) {
            allocator_traits::<allocator<_Tp>>::construct_move_allocator(
                *__vector_layout::__alloc_mut(&raw mut (*this).__layout),
                __vector_layout::__end_ptr_mut(&raw mut (*this).__layout),
                __args,
            );
            __vector_layout::__change_size(&raw mut (*this).__layout, 1);
        } else {
            Self::__emplace_back_slow_path_7(this, __args);
        }
        __vector_layout::__end_ptr_mut(&raw mut (*this).__layout).sub(1)
    }

    #[inline]
    pub unsafe fn emplace_back_8<_Args0: Copy, _Args2: Copy, T: Copy>(
        this: *mut Self,
        __args: _Args0,
        __args_2: *mut T,
        __args_3: _Args2,
    ) -> *mut _Tp
    where
        __split_buffer<_Tp>: rt::Destroy,
        *mut _Tp: ConstructAtClassType<_Args0, *mut T, _Args2, _Args0, *mut T, _Args2> + DestroyAt<(), 0>,
        allocator<_Tp>: Allocate<_Tp>,
        _Tp: NewWithZone<*mut _Tp, (), false, (), (), false>,
    {
        if Self::size(this) != Self::capacity(this) {
            allocator_traits::construct_with_3_args_allocator::<_, _Args0, *mut T, _Args2, _, _, _>(
                *__vector_layout::__alloc_mut(&raw mut (*this).__layout),
                __vector_layout::__end_ptr_mut(&raw mut (*this).__layout),
                __args,
                __args_2,
                __args_3,
            );
            __vector_layout::__change_size(&raw mut (*this).__layout, 1);
        } else {
            Self::__emplace_back_slow_path_8::<_Args0, _Args2, T>(this, __args, __args_2, __args_3);
        }
        __vector_layout::__end_ptr_mut(&raw mut (*this).__layout).sub(1)
    }

    #[inline]
    pub unsafe fn emplace_back_ref_2<_Args1: Copy, _Args2: Copy, T: Copy, U: Copy>(
        this: *mut Self,
        __args: *mut T,
        __args_2: *mut U,
        __args_3: *mut _Args2,
    ) -> *mut _Tp
    where
        __split_buffer<_Tp>: rt::Destroy,
        *mut _Tp: ConstructAtClassType<T, U, *mut _Args2, *mut T, _Args1, _Args2> + DestroyAt<(), 0>,
        allocator<_Tp>: Allocate<_Tp>,
        _Tp: NewWithZone<*mut _Tp, (), false, (), (), false>,
    {
        if Self::size(this) != Self::capacity(this) {
            allocator_traits::construct_with_3_args_allocator::<_, *mut T, _Args1, _Args2, _, _, _>(
                *__vector_layout::__alloc_mut(&raw mut (*this).__layout),
                __vector_layout::__end_ptr_mut(&raw mut (*this).__layout),
                *__args,
                *__args_2,
                __args_3,
            );
            __vector_layout::__change_size(&raw mut (*this).__layout, 1);
        } else {
            Self::__emplace_back_slow_path_ref_3::<_Args1, _Args2, T, U>(this, __args, __args_2, __args_3);
        }
        __vector_layout::__end_ptr_mut(&raw mut (*this).__layout).sub(1)
    }

    #[inline]
    pub unsafe fn emplace_back_ref_ref<T: Copy, U: Copy, V: Copy, W: Copy>(
        this: *mut Self,
        __args: T,
        __args_2: U,
        __args_3: V,
        __args_4: W,
    ) -> *mut _Tp
    where
        __split_buffer<_Tp>: rt::Destroy,
        _Tp: NewWithIsolateAndState<T, U, V, W>,
        allocator<_Tp>: Allocate<_Tp>,
    {
        if Self::size(this) != Self::capacity(this) {
            allocator_traits::<allocator<_Tp>>::construct_with_4_args(
                *__vector_layout::__alloc_mut(&raw mut (*this).__layout),
                __vector_layout::__end_ptr_mut(&raw mut (*this).__layout),
                __args,
                __args_2,
                __args_3,
                __args_4,
            );
            __vector_layout::__change_size(&raw mut (*this).__layout, 1);
        } else {
            Self::__emplace_back_slow_path_ref_ref::<T, U, V, W>(this, __args, __args_2, __args_3, __args_4);
        }
        __vector_layout::__end_ptr_mut(&raw mut (*this).__layout).sub(1)
    }

    #[inline]
    pub unsafe fn erase(this: *mut Self, __position: __wrap_iter<*const _Tp>) -> __wrap_iter<*mut _Tp>
    where
        *mut _Tp: DestroyAt<(), 0>,
        _Tp: OpAssign<*mut _Tp, (), (), ()>,
    {
        rt::check!(!eq_wrap_iter_ptr(__position, Self::end_mut(this)), __libcpp_verbose_abort(c"%s".as_ptr(), c"vector.h:1104: libc++ Hardening assertion __position != end() failed: vector::erase(iterator) called with a non-dereferenceable iterator\n".as_ptr()));
        let ps = sub_wrap_iter(__position, Self::cbegin(this));
        let p = __vector_layout::__begin_ptr_mut(&raw mut (*this).__layout).offset(ps);
        Self::__destruct_at_end_ptr(
            this,
            move_ptr(p.add(1), __vector_layout::__end_ptr_mut(&raw mut (*this).__layout), p),
        );
        Self::__make_iter(this, p)
    }

    #[inline]
    pub unsafe fn erase_pair(this: *mut Self, __position: __wrap_iter<*const _Tp>) -> __wrap_iter<*mut _Tp>
    where
        _Tp: OpAssign<*mut _Tp, (), (), ()>,
    {
        rt::check!(!eq_wrap_iter_ptr(__position, Self::end_mut(this)), __libcpp_verbose_abort(c"%s".as_ptr(), c"vector.h:1104: libc++ Hardening assertion __position != end() failed: vector::erase(iterator) called with a non-dereferenceable iterator\n".as_ptr()));
        let ps = sub_wrap_iter(__position, Self::cbegin(this));
        let p = __vector_layout::__begin_ptr_mut(&raw mut (*this).__layout).offset(ps);
        Self::__destruct_at_end(this, move_ptr(p.add(1), __vector_layout::__end_ptr_mut(&raw mut (*this).__layout), p));
        Self::__make_iter(this, p)
    }

    #[inline]
    pub unsafe fn erase_wrap_iter_ptr___wrap_iter(
        this: *mut Self,
        __first: __wrap_iter<*const _Tp>,
        __last: __wrap_iter<*const _Tp>,
    ) -> __wrap_iter<*mut _Tp>
    where
        *mut _Tp: DestroyAt<(), 0>,
        _Tp: OpAssign<*mut _Tp, (), (), ()>,
    {
        rt::check!(le_2(iterator::cmp(__first, __last), CmpUnspecifiedParam { _empty: 0 }), __libcpp_verbose_abort(c"%s".as_ptr(), c"vector.h:1114: libc++ Hardening assertion __first <= __last failed: vector::erase(first, last) called with invalid range\n".as_ptr()));
        let p = __vector_layout::__begin_ptr_mut(&raw mut (*this).__layout)
            .offset(sub_wrap_iter_ptr_wrap_iter(__first, Self::begin_mut(this)));
        if !eq_wrap_iter_wrap_iter(__first, __last) {
            Self::__destruct_at_end_ptr(
                this,
                move_ptr(
                    p.offset(sub_wrap_iter(__last, __first)),
                    __vector_layout::__end_ptr_mut(&raw mut (*this).__layout),
                    p,
                ),
            );
        }
        Self::__make_iter(this, p)
    }

    #[inline]
    pub unsafe fn emplace_move(
        this: *mut Self,
        __position: __wrap_iter<*const _Tp>,
        __args: *mut _Tp,
    ) -> __wrap_iter<*mut _Tp>
    where
        VectorConstructTransaction<_Tp, allocator<_Tp>, Self>: rt::Destroy,
        SplitBufferConstructTransaction<_Tp, allocator<_Tp>, __split_buffer<_Tp>>: rt::Destroy,
        __split_buffer<_Tp>: rt::Destroy,
        allocator<_Tp>: Allocate<_Tp>,
    {
        let mut p = __vector_layout::__begin_ptr_mut(&raw mut (*this).__layout)
            .offset(sub_wrap_iter_ptr_wrap_iter(__position, Self::begin_mut(this)));
        if Self::size(this) != Self::capacity(this) {
            let end = __vector_layout::__end_ptr_mut(&raw mut (*this).__layout);
            if p == end {
                Self::__emplace_back_assume_capacity_move_2(this, __args);
            } else {
                rt::local!(
                    tmp = __temp_value::<_Tp>::construct(
                        __vector_layout::__alloc_mut(&raw mut (*this).__layout),
                        *__args
                    )
                );
                Self::__move_range(this, p, end, p.add(1));
                *p = *__temp_value::get(tmp);
            }
        } else {
            rt::scoped!(
                __split_buffer<_Tp>,
                v = __split_buffer::<_Tp>::new(
                    Self::__recommend(this, Self::size(this).wrapping_add(1)),
                    rt::ptr_diff(p, __vector_layout::__begin_ptr_mut(&raw mut (*this).__layout)) as usize,
                    *__vector_layout::__alloc_mut(&raw mut (*this).__layout)
                )
            );
            __split_buffer::<_Tp>::emplace_back_move(&raw mut v, __args);
            p = __vector_layout::__relocate_with_pivot(&raw mut (*this).__layout, &raw mut v, p);
        }
        Self::__make_iter(this, p)
    }

    #[inline]
    pub unsafe fn emplace_wrap_iter_2<const N: usize>(
        this: *mut Self,
        __position: __wrap_iter<*const _Tp>,
        __args: *mut _Tp,
    ) -> __wrap_iter<*mut _Tp>
    where
        VectorConstructTransaction<_Tp, allocator<_Tp>, Self>: rt::Destroy,
        SplitBufferConstructTransaction<_Tp, allocator<_Tp>, __split_buffer<_Tp>>: rt::Destroy,
        __split_buffer<_Tp>: rt::Destroy,
        _Tp: OpAssign<*mut _Tp, (), (), ()>,
        allocator<_Tp>: Allocate<_Tp>,
    {
        let mut p = __vector_layout::__begin_ptr_mut(&raw mut (*this).__layout)
            .offset(sub_wrap_iter_ptr_wrap_iter(__position, Self::begin_mut(this)));
        if Self::size(this) != Self::capacity(this) {
            let end = __vector_layout::__end_ptr_mut(&raw mut (*this).__layout);
            if p == end {
                Self::__emplace_back_assume_capacity_move(this, __args);
            } else {
                rt::local!(
                    tmp = __temp_value::<_Tp>::construct_allocator_2(
                        __vector_layout::__alloc_mut(&raw mut (*this).__layout),
                        __args
                    )
                );
                Self::__move_range_6::<N>(this, p, end, p.add(1));
                <_Tp as OpAssign<*mut _Tp, (), (), ()>>::op_assign(p, __temp_value::get(tmp));
            }
        } else {
            rt::scoped!(
                __split_buffer<_Tp>,
                v = __split_buffer::<_Tp>::new(
                    Self::__recommend(this, Self::size(this).wrapping_add(1)),
                    rt::ptr_diff(p, __vector_layout::__begin_ptr_mut(&raw mut (*this).__layout)) as usize,
                    *__vector_layout::__alloc_mut(&raw mut (*this).__layout)
                )
            );
            __split_buffer::<_Tp>::emplace_back_move_2::<N>(&raw mut v, __args);
            p = __vector_layout::__relocate_with_pivot(&raw mut (*this).__layout, &raw mut v, p);
        }
        Self::__make_iter(this, p)
    }

    #[inline]
    pub unsafe fn emplace_wrap_iter_3(
        this: *mut Self,
        __position: __wrap_iter<*const _Tp>,
        __args: *mut _Tp,
    ) -> __wrap_iter<*mut _Tp>
    where
        VectorConstructTransaction<_Tp, allocator<_Tp>, Self>: rt::Destroy,
        SplitBufferConstructTransaction<_Tp, allocator<_Tp>, __split_buffer<_Tp>>: rt::Destroy,
        __split_buffer<_Tp>: rt::Destroy,
        __temp_value<_Tp>: rt::Destroy,
        _Tp: OpAssign<*mut _Tp, (), (), ()> + Ctor<*mut _Tp, 0, (), (), (), (), (), (), (), (), (), ()>,
        allocator<_Tp>: Allocate<_Tp>,
        *mut _Tp: DestroyAt<(), 0>,
    {
        let mut p = __vector_layout::__begin_ptr_mut(&raw mut (*this).__layout)
            .offset(sub_wrap_iter_ptr_wrap_iter(__position, Self::begin_mut(this)));
        if Self::size(this) != Self::capacity(this) {
            let end = __vector_layout::__end_ptr_mut(&raw mut (*this).__layout);
            if p == end {
                Self::__emplace_back_assume_capacity_move_3(this, __args);
            } else {
                rt::object!(
                    tmp = __temp_value::<_Tp>::construct_allocator_3(
                        __vector_layout::__alloc_mut(&raw mut (*this).__layout),
                        __args
                    )
                );
                Self::__move_range_4(this, p, end, p.add(1));
                <_Tp as OpAssign<*mut _Tp, (), (), ()>>::op_assign(p, __temp_value::get(tmp));
            }
        } else {
            rt::scoped!(
                __split_buffer<_Tp>,
                v = __split_buffer::<_Tp>::new(
                    Self::__recommend(this, Self::size(this).wrapping_add(1)),
                    rt::ptr_diff(p, __vector_layout::__begin_ptr_mut(&raw mut (*this).__layout)) as usize,
                    *__vector_layout::__alloc_mut(&raw mut (*this).__layout)
                )
            );
            __split_buffer::<_Tp>::emplace_back_move_3(&raw mut v, __args);
            p = __vector_layout::<_Tp, allocator<_Tp>>::__relocate_with_pivot_split_buffer_ref_3(
                &raw mut (*this).__layout,
                &raw mut v,
                p,
            );
        }
        Self::__make_iter(this, p)
    }

    #[inline]
    pub unsafe fn __insert_with_size_wrap_iter<_Iterator: Copy>(
        this: *mut Self,
        __position: __wrap_iter<*const _Tp>,
        __first: _Iterator,
        __last: _Iterator,
        __n: isize,
    ) -> __wrap_iter<*mut _Tp>
    where
        VectorConstructTransaction<_Tp, allocator<_Tp>, Self>: rt::Destroy,
        __split_buffer<_Tp>: rt::Destroy + ConstructAtEndWithSizeI8<_Iterator>,
        *mut _Iterator: Advance,
        _Iterator: UnwrapRange<*mut i8>,
        *mut allocator<_Tp>: UninitializedAllocatorCopyImpl<*mut i8, _Tp, *mut _Tp>,
        Self: InsertAssignNUnchecked<_Iterator, _Tp>,
        allocator<_Tp>: Allocate<_Tp>,
    {
        let mut p = __vector_layout::__begin_ptr_mut(&raw mut (*this).__layout)
            .offset(sub_wrap_iter_ptr_wrap_iter(__position, Self::begin_mut(this)));
        if __n > 0 {
            if __n <= __vector_layout::__remaining_capacity(&raw const (*this).__layout) as isize {
                let end = __vector_layout::__end_ptr_mut(&raw mut (*this).__layout);
                let old_last = end;
                let dx: isize = rt::ptr_diff(end, p);
                if __n > dx {
                    let m = next(__first, dx);
                    Self::__construct_at_end_first_2::<_Iterator, *mut i8>(
                        this,
                        m,
                        __last,
                        __n.wrapping_sub(dx) as usize,
                    );
                    if dx > 0 {
                        Self::__move_range(this, p, old_last, p.offset(__n));
                        <Self as InsertAssignNUnchecked<_Iterator, _Tp>>::__insert_assign_n_unchecked(
                            this, __first, dx, p,
                        );
                    }
                } else {
                    Self::__move_range(this, p, old_last, p.offset(__n));
                    <Self as InsertAssignNUnchecked<_Iterator, _Tp>>::__insert_assign_n_unchecked(
                        this, __first, __n, p,
                    );
                }
            } else {
                rt::scoped!(
                    __split_buffer<_Tp>,
                    v = __split_buffer::<_Tp>::new(
                        Self::__recommend(this, Self::size(this).wrapping_add(__n as usize)),
                        rt::ptr_diff(p, __vector_layout::__begin_ptr_mut(&raw mut (*this).__layout)) as usize,
                        *__vector_layout::__alloc_mut(&raw mut (*this).__layout)
                    )
                );
                <__split_buffer<_Tp> as ConstructAtEndWithSizeI8<_Iterator>>::__construct_at_end_with_size(
                    &raw mut v,
                    __first,
                    __n as usize,
                );
                p = __vector_layout::__relocate_with_pivot(&raw mut (*this).__layout, &raw mut v, p);
            }
        }
        Self::__make_iter(this, p)
    }

    #[inline]
    pub unsafe fn __insert_with_size<_Iterator: Copy, T: Copy>(
        this: *mut Self,
        __position: __wrap_iter<*const _Tp>,
        __first: _Iterator,
        __last: _Iterator,
        __n: isize,
    ) -> __wrap_iter<*mut _Tp>
    where
        VectorConstructTransaction<_Tp, allocator<_Tp>, Self>: rt::Destroy,
        __split_buffer<_Tp>: rt::Destroy + ConstructAtEndWithSize<_Iterator>,
        *mut _Iterator: Advance,
        _Iterator: UnwrapRange<T> + CopyN<*mut _Tp>,
        allocator<_Tp>: Allocate<_Tp>,
        T: UnwrapRange<T> + CopyTrivialImpl<_Tp>,
        __unwrap_iter_impl<T>: Rewrap<T, T>,
    {
        let mut p = __vector_layout::__begin_ptr_mut(&raw mut (*this).__layout)
            .offset(sub_wrap_iter_ptr_wrap_iter(__position, Self::begin_mut(this)));
        if __n > 0 {
            if __n <= __vector_layout::__remaining_capacity(&raw const (*this).__layout) as isize {
                let end = __vector_layout::__end_ptr_mut(&raw mut (*this).__layout);
                let old_last = end;
                let dx: isize = rt::ptr_diff(end, p);
                if __n > dx {
                    let m = next(__first, dx);
                    Self::__construct_at_end_first::<_Iterator, T>(this, m, __last, __n.wrapping_sub(dx) as usize);
                    if dx > 0 {
                        Self::__move_range(this, p, old_last, p.offset(__n));
                        Self::__insert_assign_n_unchecked_3::<_Iterator>(this, __first, dx, p);
                    }
                } else {
                    Self::__move_range(this, p, old_last, p.offset(__n));
                    Self::__insert_assign_n_unchecked_3::<_Iterator>(this, __first, __n, p);
                }
            } else {
                rt::scoped!(
                    __split_buffer<_Tp>,
                    v = __split_buffer::<_Tp>::new(
                        Self::__recommend(this, Self::size(this).wrapping_add(__n as usize)),
                        rt::ptr_diff(p, __vector_layout::__begin_ptr_mut(&raw mut (*this).__layout)) as usize,
                        *__vector_layout::__alloc_mut(&raw mut (*this).__layout)
                    )
                );
                <__split_buffer<_Tp> as ConstructAtEndWithSize<_Iterator>>::__construct_at_end_with_size(
                    &raw mut v,
                    __first,
                    __n as usize,
                );
                p = __vector_layout::__relocate_with_pivot(&raw mut (*this).__layout, &raw mut v, p);
            }
        }
        Self::__make_iter(this, p)
    }

    #[inline]
    pub unsafe fn __insert_with_size_move_iterator(
        this: *mut Self,
        __position: __wrap_iter<*const _Tp>,
        __first: move_iterator<__wrap_iter<*mut _Tp>>,
        __last: move_iterator<__wrap_iter<*mut _Tp>>,
        __n: isize,
    ) -> __wrap_iter<*mut _Tp>
    where
        VectorConstructTransaction<_Tp, allocator<_Tp>, Self>: rt::Destroy,
        SplitBufferConstructTransaction<_Tp, allocator<_Tp>, __split_buffer<_Tp>>: rt::Destroy,
        __split_buffer<_Tp>: rt::Destroy,
        _Tp: Ctor<*mut _Tp, 0, (), (), (), (), (), (), (), (), (), ()> + OpAssign<*mut _Tp, (), (), ()>,
        allocator<_Tp>: Allocate<_Tp>,
        *mut _Tp: DestroyAt<(), 0>,
    {
        let mut p = __vector_layout::__begin_ptr_mut(&raw mut (*this).__layout)
            .offset(sub_wrap_iter_ptr_wrap_iter(__position, Self::begin_mut(this)));
        if __n > 0 {
            if __n <= __vector_layout::__remaining_capacity(&raw const (*this).__layout) as isize {
                let end = __vector_layout::__end_ptr_mut(&raw mut (*this).__layout);
                let old_last = end;
                let dx: isize = rt::ptr_diff(end, p);
                if __n > dx {
                    let m = next(__first, dx);
                    Self::__construct_at_end_first_ptr_wrap_iter(this, m, __last, __n.wrapping_sub(dx) as usize);
                    if dx > 0 {
                        Self::__move_range_4(this, p, old_last, p.offset(__n));
                        Self::__insert_assign_n_unchecked_2::<
                            _,
                            _,
                            UnwrapIterImplFalse<move_iterator<__wrap_iter<*mut _Tp>>>,
                        >(this, __first, dx, p);
                    }
                } else {
                    Self::__move_range_4(this, p, old_last, p.offset(__n));
                    Self::__insert_assign_n_unchecked_2::<
                        _,
                        _,
                        UnwrapIterImplFalse<move_iterator<__wrap_iter<*mut _Tp>>>,
                    >(this, __first, __n, p);
                }
            } else {
                rt::scoped!(
                    __split_buffer<_Tp>,
                    v = __split_buffer::<_Tp>::new(
                        Self::__recommend(this, Self::size(this).wrapping_add(__n as usize)),
                        rt::ptr_diff(p, __vector_layout::__begin_ptr_mut(&raw mut (*this).__layout)) as usize,
                        *__vector_layout::__alloc_mut(&raw mut (*this).__layout)
                    )
                );
                __split_buffer::<_Tp>::__construct_at_end_with_size_move_iterator_2::<__wrap_iter<*mut _Tp>>(
                    &raw mut v,
                    __first,
                    __n as usize,
                );
                p = __vector_layout::<_Tp, allocator<_Tp>>::__relocate_with_pivot_split_buffer_ref_3(
                    &raw mut (*this).__layout,
                    &raw mut v,
                    p,
                );
            }
        }
        Self::__make_iter(this, p)
    }

    #[inline]
    pub unsafe fn __insert_with_size_move_iterator_2(
        this: *mut Self,
        __position: __wrap_iter<*const _Tp>,
        __first: move_iterator<__wrap_iter<*mut _Tp>>,
        __last: move_iterator<__wrap_iter<*mut _Tp>>,
        __n: isize,
    ) -> __wrap_iter<*mut _Tp>
    where
        VectorConstructTransaction<_Tp, allocator<_Tp>, Self>: rt::Destroy,
        SplitBufferConstructTransaction<_Tp, allocator<_Tp>, __split_buffer<_Tp>>: rt::Destroy,
        __split_buffer<_Tp>: rt::Destroy,
        _Tp: NewWithZone<*mut _Tp, (), false, (), (), false> + OpAssign<*mut _Tp, (), (), ()>,
        allocator<_Tp>: Allocate<_Tp>,
        *mut _Tp: DestroyAt<(), 0>,
    {
        let mut p = __vector_layout::__begin_ptr_mut(&raw mut (*this).__layout)
            .offset(sub_wrap_iter_ptr_wrap_iter(__position, Self::begin_mut(this)));
        if __n > 0 {
            if __n <= __vector_layout::__remaining_capacity(&raw const (*this).__layout) as isize {
                let end = __vector_layout::__end_ptr_mut(&raw mut (*this).__layout);
                let old_last = end;
                let dx: isize = rt::ptr_diff(end, p);
                if __n > dx {
                    let m = next(__first, dx);
                    Self::__construct_at_end_first_2(this, m, __last, __n.wrapping_sub(dx) as usize);
                    if dx > 0 {
                        Self::__move_range_2(this, p, old_last, p.offset(__n));
                        Self::__insert_assign_n_unchecked_2::<
                            _,
                            _,
                            UnwrapIterImplFalse<move_iterator<__wrap_iter<*mut _Tp>>>,
                        >(this, __first, dx, p);
                    }
                } else {
                    Self::__move_range_2(this, p, old_last, p.offset(__n));
                    Self::__insert_assign_n_unchecked_2::<
                        _,
                        _,
                        UnwrapIterImplFalse<move_iterator<__wrap_iter<*mut _Tp>>>,
                    >(this, __first, __n, p);
                }
            } else {
                rt::scoped!(
                    __split_buffer<_Tp>,
                    v = __split_buffer::<_Tp>::new(
                        Self::__recommend(this, Self::size(this).wrapping_add(__n as usize)),
                        rt::ptr_diff(p, __vector_layout::__begin_ptr_mut(&raw mut (*this).__layout)) as usize,
                        *__vector_layout::__alloc_mut(&raw mut (*this).__layout)
                    )
                );
                __split_buffer::<_Tp>::__construct_at_end_with_size_move_iterator::<__wrap_iter<*mut _Tp>>(
                    &raw mut v,
                    __first,
                    __n as usize,
                );
                p = __vector_layout::<_Tp, allocator<_Tp>>::__relocate_with_pivot_split_buffer_ref_2(
                    &raw mut (*this).__layout,
                    &raw mut v,
                    p,
                );
            }
        }
        Self::__make_iter(this, p)
    }

    #[inline]
    pub unsafe fn resize(this: *mut Self, __new_size: usize)
    where
        VectorConstructTransaction<_Tp, allocator<_Tp>, Self>: rt::Destroy,
        SplitBufferConstructTransaction<_Tp, allocator<_Tp>, __split_buffer<_Tp>>: rt::Destroy,
        __split_buffer<_Tp>: rt::Destroy,
        allocator_traits<allocator<_Tp>>: memory::Construct<allocator<_Tp>, _Tp>,
        allocator<_Tp>: Allocate<_Tp>,
    {
        let current_size = Self::size(this);
        if current_size < __new_size {
            if __new_size <= Self::capacity(this) {
                Self::__construct_at_end(this, __new_size.wrapping_sub(current_size));
            } else {
                rt::scoped!(
                    __split_buffer<_Tp>,
                    v = __split_buffer::<_Tp>::new(
                        Self::__recommend(this, __new_size),
                        current_size,
                        *__vector_layout::__alloc_mut(&raw mut (*this).__layout)
                    )
                );
                __split_buffer::<_Tp>::__construct_at_end(&raw mut v, __new_size.wrapping_sub(current_size));
                __vector_layout::__relocate(&raw mut (*this).__layout, &raw mut v);
            }
        } else if current_size > __new_size {
            Self::__destruct_at_end(this, __vector_layout::__begin_ptr_mut(&raw mut (*this).__layout).add(__new_size));
        }
    }

    #[inline]
    pub unsafe fn resize_usize(this: *mut Self, __new_size: usize)
    where
        VectorConstructTransaction<_Tp, allocator<_Tp>, Self>: rt::Destroy,
        SplitBufferConstructTransaction<_Tp, allocator<_Tp>, __split_buffer<_Tp>>: rt::Destroy,
        __split_buffer<_Tp>: rt::Destroy,
        allocator_traits<allocator<_Tp>>: memory::Construct<allocator<_Tp>, _Tp>,
        allocator<_Tp>: Allocate<_Tp>,
        *mut _Tp: DestroyAt<(), 0>,
        _Tp: NewWithZone<*mut _Tp, (), false, (), (), false>,
    {
        let current_size = Self::size(this);
        if current_size < __new_size {
            if __new_size <= Self::capacity(this) {
                Self::__construct_at_end(this, __new_size.wrapping_sub(current_size));
            } else {
                rt::scoped!(
                    __split_buffer<_Tp>,
                    v = __split_buffer::<_Tp>::new(
                        Self::__recommend(this, __new_size),
                        current_size,
                        *__vector_layout::__alloc_mut(&raw mut (*this).__layout)
                    )
                );
                __split_buffer::<_Tp>::__construct_at_end(&raw mut v, __new_size.wrapping_sub(current_size));
                __vector_layout::<_Tp, allocator<_Tp>>::__relocate_split_buffer(&raw mut (*this).__layout, &raw mut v);
            }
        } else if current_size > __new_size {
            Self::__destruct_at_end_ptr(
                this,
                __vector_layout::__begin_ptr_mut(&raw mut (*this).__layout).add(__new_size),
            );
        }
    }

    #[inline]
    pub unsafe fn resize_with_value(this: *mut Self, __new_size: usize, __x: *const _Tp)
    where
        VectorConstructTransaction<_Tp, allocator<_Tp>, Self>: rt::Destroy,
        SplitBufferConstructTransaction<_Tp, allocator<_Tp>, __split_buffer<_Tp>>: rt::Destroy,
        __split_buffer<_Tp>: rt::Destroy,
        allocator<_Tp>: Allocate<_Tp>,
    {
        let current_size = Self::size(this);
        if current_size < __new_size {
            if __new_size <= Self::capacity(this) {
                Self::__construct_at_end_with_value(this, __new_size.wrapping_sub(current_size), __x);
            } else {
                rt::scoped!(
                    __split_buffer<_Tp>,
                    v = __split_buffer::<_Tp>::new(
                        Self::__recommend(this, __new_size),
                        current_size,
                        *__vector_layout::__alloc_mut(&raw mut (*this).__layout)
                    )
                );
                __split_buffer::__construct_at_end_with_value(&raw mut v, __new_size.wrapping_sub(current_size), __x);
                __vector_layout::__relocate(&raw mut (*this).__layout, &raw mut v);
            }
        } else if current_size > __new_size {
            Self::__destruct_at_end(this, __vector_layout::__begin_ptr_mut(&raw mut (*this).__layout).add(__new_size));
        }
    }
}

impl VectorFn_4 {
    #[inline]
    pub unsafe fn new() -> Self { Self { __layout: VectorLayoutFn_4::new() } }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        vector_destroy_vector::<
            Option<unsafe extern "C" fn(*mut v8_isolate::Isolate)>,
            allocator<Option<unsafe extern "C" fn(*mut v8_isolate::Isolate)>>,
            Self,
        >::call_4(&mut vector_destroy_vector::<
            Option<unsafe extern "C" fn(*mut v8_isolate::Isolate)>,
            allocator<Option<unsafe extern "C" fn(*mut v8_isolate::Isolate)>>,
            Self,
        >::new(this));
    }

    #[inline]
    pub unsafe fn new_copy(__x: *const Self) -> Self {
        let mut this = Self {
            __layout: VectorLayoutFn_4::with_allocator(allocator_traits::select_on_container_copy_construction(
                *VectorLayoutFn_4::__alloc(&raw const (*__x).__layout),
            )),
        };
        Self::__init_with_size_2(
            &raw mut this,
            VectorLayoutFn_4::__begin_ptr(&raw const (*__x).__layout),
            VectorLayoutFn_4::__end_ptr(&raw const (*__x).__layout),
            Self::size(__x),
        );
        this
    }

    #[inline]
    pub unsafe fn begin_mut(
        this: *mut Self,
    ) -> WrapIterFnPtr<*mut Option<unsafe extern "C" fn(*mut v8_isolate::Isolate)>> {
        Self::__make_iter(
            this,
            Self::__add_alignment_assumption(VectorLayoutFn_4::__begin_ptr_mut(&raw mut (*this).__layout)),
        )
    }

    #[inline]
    pub unsafe fn begin(
        this: *const Self,
    ) -> WrapIterFnPtr<*const Option<unsafe extern "C" fn(*mut v8_isolate::Isolate)>> {
        Self::__make_iter_value(
            this,
            Self::__add_alignment_assumption(VectorLayoutFn_4::__begin_ptr(&raw const (*this).__layout)),
        )
    }

    #[inline]
    pub unsafe fn end_mut(
        this: *mut Self,
    ) -> WrapIterFnPtr<*mut Option<unsafe extern "C" fn(*mut v8_isolate::Isolate)>> {
        Self::__make_iter(
            this,
            Self::__add_alignment_assumption(VectorLayoutFn_4::__end_ptr_mut(&raw mut (*this).__layout)),
        )
    }

    #[inline]
    pub unsafe fn cbegin(
        this: *const Self,
    ) -> WrapIterFnPtr<*const Option<unsafe extern "C" fn(*mut v8_isolate::Isolate)>> {
        Self::begin(this)
    }

    ///
    /// [vector.capacity], capacity
    #[inline]
    pub unsafe fn size(this: *const Self) -> usize { VectorLayoutFn_4::__size(&raw const (*this).__layout) }

    #[inline]
    pub unsafe fn capacity(this: *const Self) -> usize { VectorLayoutFn_4::__capacity(&raw const (*this).__layout) }

    #[inline]
    pub unsafe fn empty(this: *const Self) -> bool { VectorLayoutFn_4::__empty(&raw const (*this).__layout) }

    #[inline]
    pub unsafe fn max_size(this: *const Self) -> usize {
        allocator_traits::<allocator<Option<unsafe extern "C" fn(*mut v8_isolate::Isolate)>>>::max_size_fn(
            *VectorLayoutFn_4::__alloc(&raw const (*this).__layout),
        )
        .min(isize::MAX as usize)
    }

    #[inline]
    pub unsafe fn push_back_copy(this: *mut Self, __x: Option<unsafe extern "C" fn(*mut v8_isolate::Isolate)>) {
        Self::emplace_back_with_arg_2(this, __x);
    }

    #[inline]
    pub unsafe fn clear(this: *mut Self) {
        Self::__base_destruct_at_end_ptr(this, VectorLayoutFn_4::__begin_ptr_mut(&raw mut (*this).__layout));
    }

    #[inline]
    pub unsafe fn __vallocate(this: *mut Self, __n: usize) {
        if __n > Self::max_size(this) {
            Self::__throw_length_error();
        }
        let allocation = __allocate_at_least_mut::<_, AllocationResultFnPtr, _>(
            VectorLayoutFn_4::__alloc_mut(&raw mut (*this).__layout),
            __n,
        );
        VectorLayoutFn_4::__set_layout(&raw mut (*this).__layout, allocation.ptr, 0, allocation.count);
    }

    #[inline]
    pub unsafe fn __init_with_size_2(
        this: *mut Self,
        __first: *const Option<unsafe extern "C" fn(*mut v8_isolate::Isolate)>,
        __last: *const Option<unsafe extern "C" fn(*mut v8_isolate::Isolate)>,
        __n: usize,
    ) {
        let mut guard = rt::room!(ExceptionGuardNoexceptionsDestroyVector_4);
        __make_exception_guard(
            &raw mut guard,
            vector_destroy_vector::<
                Option<unsafe extern "C" fn(*mut v8_isolate::Isolate)>,
                allocator<Option<unsafe extern "C" fn(*mut v8_isolate::Isolate)>>,
                Self,
            >::new(this),
        );
        if __n > 0 {
            Self::__vallocate(this, __n);
            Self::__construct_at_end_first(this, __first, __last, __n);
        }
        ExceptionGuardNoexceptionsDestroyVector_4::__complete(&raw mut guard);
    }

    #[inline]
    pub unsafe fn __make_iter(
        this: *mut Self,
        __p: *mut Option<unsafe extern "C" fn(*mut v8_isolate::Isolate)>,
    ) -> WrapIterFnPtr<*mut Option<unsafe extern "C" fn(*mut v8_isolate::Isolate)>> {
        WrapIterFnPtr::with_value(__p)
    }

    #[inline]
    pub unsafe fn __make_iter_value(
        this: *const Self,
        __p: *const Option<unsafe extern "C" fn(*mut v8_isolate::Isolate)>,
    ) -> WrapIterFnPtr<*const Option<unsafe extern "C" fn(*mut v8_isolate::Isolate)>> {
        WrapIterFnPtr::with_value(__p)
    }

    #[inline]
    pub unsafe fn __destruct_at_end(
        this: *mut Self,
        __new_last: *mut Option<unsafe extern "C" fn(*mut v8_isolate::Isolate)>,
    ) {
        Self::__base_destruct_at_end_ptr(this, __new_last);
    }

    #[inline]
    pub unsafe fn __base_destruct_at_end_ptr(
        this: *mut Self,
        __new_last: *mut Option<unsafe extern "C" fn(*mut v8_isolate::Isolate)>,
    ) {
        let soon_to_be_end = __new_last;
        VectorLayoutFn_4::__set_bound_using_pointer(&raw mut (*this).__layout, __new_last);
    }

    #[inline]
    pub unsafe fn __throw_length_error() -> ! { __throw_length_error_2(c"vector".as_ptr()) }

    #[inline]
    pub unsafe fn __add_alignment_assumption<_Ptr: Copy>(__p: _Ptr) -> _Ptr { __p }

    #[inline]
    pub unsafe fn __recommend(this: *const Self, __new_size: usize) -> usize {
        let ms = Self::max_size(this);
        if __new_size > ms {
            Self::__throw_length_error();
        }
        let cap = Self::capacity(this);
        if cap >= ms / 2 {
            return ms;
        }
        (2 * cap).max(__new_size)
    }

    #[inline]
    pub unsafe fn __construct_at_end_first(
        this: *mut Self,
        __first: *const Option<unsafe extern "C" fn(*mut v8_isolate::Isolate)>,
        __last: *const Option<unsafe extern "C" fn(*mut v8_isolate::Isolate)>,
        __n: usize,
    ) {
        rt::scoped!(VectorConstructTransactionFnAllocator, tx = VectorConstructTransactionFnAllocator::new(this, __n));
        tx.__pos = __uninitialized_allocator_copy_fn(
            *VectorLayoutFn_4::__alloc_mut(&raw mut (*this).__layout),
            __first,
            __last,
            tx.__pos,
        );
    }

    #[inline(never)]
    pub unsafe fn __emplace_back_slow_path_with_arg_2(
        this: *mut Self,
        __args: Option<unsafe extern "C" fn(*mut v8_isolate::Isolate)>,
    ) -> *mut Option<unsafe extern "C" fn(*mut v8_isolate::Isolate)> {
        rt::scoped!(
            SplitBufferFnAllocator,
            v = SplitBufferFnAllocator::new(
                Self::__recommend(this, Self::size(this).wrapping_add(1)),
                Self::size(this),
                *VectorLayoutFn_4::__alloc_mut(&raw mut (*this).__layout)
            )
        );
        //    __v.emplace_back(std::forward<_Args>(__args)...);
        let mut end = SplitBufferSizeLayoutFnAllocator::end(&raw mut v.base);
        allocator_traits::<allocator<Option<unsafe extern "C" fn(*mut v8_isolate::Isolate)>>>::construct_fn_allocator(
            *VectorLayoutFn_4::__alloc_mut(&raw mut (*this).__layout),
            end,
            __args,
        );
        end = end.add(1);
        SplitBufferSizeLayoutFnAllocator::__set_sentinel(&raw mut v.base, end);
        VectorLayoutFn_4::__relocate(&raw mut (*this).__layout, &raw mut v);
        end
    }

    #[inline]
    pub unsafe fn emplace_back_with_arg_2(
        this: *mut Self,
        __args: Option<unsafe extern "C" fn(*mut v8_isolate::Isolate)>,
    ) -> *mut Option<unsafe extern "C" fn(*mut v8_isolate::Isolate)> {
        if Self::size(this) != Self::capacity(this) {
            allocator_traits::<allocator<Option<unsafe extern "C" fn(*mut v8_isolate::Isolate)>>>::construct_fn_allocator(*VectorLayoutFn_4::__alloc_mut(&raw mut (*this).__layout), VectorLayoutFn_4::__end_ptr_mut(&raw mut (*this).__layout), __args);
            VectorLayoutFn_4::__change_size(&raw mut (*this).__layout, 1);
        } else {
            Self::__emplace_back_slow_path_with_arg_2(this, __args);
        }
        VectorLayoutFn_4::__end_ptr_mut(&raw mut (*this).__layout).sub(1)
    }

    #[inline]
    pub unsafe fn erase_ptr(
        this: *mut Self,
        __position: WrapIterFnPtr<*const Option<unsafe extern "C" fn(*mut v8_isolate::Isolate)>>,
    ) -> WrapIterFnPtr<*mut Option<unsafe extern "C" fn(*mut v8_isolate::Isolate)>> {
        rt::check!(!eq_wrap_iter_ptr_fn(__position, Self::end_mut(this)), __libcpp_verbose_abort(c"%s".as_ptr(), c"vector.h:1104: libc++ Hardening assertion __position != end() failed: vector::erase(iterator) called with a non-dereferenceable iterator\n".as_ptr()));
        let ps = sub_wrap_iter_fn(__position, Self::cbegin(this));
        let p = VectorLayoutFn_4::__begin_ptr_mut(&raw mut (*this).__layout).offset(ps);
        Self::__destruct_at_end(this, move_fn(p.add(1), VectorLayoutFn_4::__end_ptr_mut(&raw mut (*this).__layout), p));
        Self::__make_iter(this, p)
    }
}

impl<_Tp: Copy, _Allocator: Copy> vector<_Tp, _Allocator> {
    #[inline]
    pub unsafe fn size(this: *const Self) -> usize { __vector_layout::__size(&raw const (*this).__layout) }
}

impl<T: Copy> vector<vector<T, allocator<T>>, allocator<vector<T, allocator<T>>>> {
    #[inline]
    pub unsafe fn with_n_and_value_vector(__n: usize, __x: *const vector<T, allocator<T>>) -> Self
    where
        VectorConstructTransaction<T, allocator<T>, vector<T, allocator<T>>>: rt::Destroy,
        VectorConstructTransaction<vector<T, allocator<T>>, allocator<vector<T, allocator<T>>>, Self>: rt::Destroy,
        allocator<T>: Allocate<T>,
    {
        let mut this = Self { __layout: __vector_layout::new(), _of: PhantomData };
        let mut guard = rt::room::<
            __exception_guard_noexceptions<
                vector_destroy_vector<
                    vector<T, allocator<T>>,
                    allocator<vector<T, allocator<T>>>,
                    vector<vector<T, allocator<T>>, allocator<vector<T, allocator<T>>>>,
                >,
            >,
        >();
        __make_exception_guard(
            &raw mut guard,
            vector_destroy_vector::<
                vector<T, allocator<T>>,
                allocator<vector<T, allocator<T>>>,
                vector<vector<T, allocator<T>>, allocator<vector<T, allocator<T>>>>,
            >::new(&raw mut this),
        );
        if __n > 0 {
            Self::__vallocate(&raw mut this, __n);
            Self::__construct_at_end_with_value_vector(&raw mut this, __n, __x);
        }
        __exception_guard_noexceptions::__complete(&raw mut guard);
        this
    }

    #[inline]
    pub unsafe fn destroy_5(this: *mut Self)
    where
        *mut T: DestroyAt<(), 0>,
    {
        vector_destroy_vector::<
            vector<T, allocator<T>>,
            allocator<vector<T, allocator<T>>>,
            vector<vector<T, allocator<T>>, allocator<vector<T, allocator<T>>>>,
        >::call_3(&mut vector_destroy_vector::<
            vector<T, allocator<T>>,
            allocator<vector<T, allocator<T>>>,
            vector<vector<T, allocator<T>>, allocator<vector<T, allocator<T>>>>,
        >::new(this));
    }

    #[inline]
    pub unsafe fn new_copy_vector_vector(__x: *const Self) -> Self
    where
        VectorConstructTransaction<T, allocator<T>, vector<T, allocator<T>>>: rt::Destroy,
        VectorConstructTransaction<vector<T, allocator<T>>, allocator<vector<T, allocator<T>>>, Self>: rt::Destroy,
        allocator<T>: Allocate<T>,
    {
        let mut this = Self {
            __layout: __vector_layout::with_allocator(allocator_traits::select_on_container_copy_construction(
                *__vector_layout::__alloc(&raw const (*__x).__layout),
            )),
            _of: PhantomData,
        };
        Self::__init_with_size_vector(
            &raw mut this,
            __vector_layout::__begin_ptr(&raw const (*__x).__layout),
            __vector_layout::__end_ptr(&raw const (*__x).__layout),
            Self::size(__x),
        );
        this
    }

    #[inline]
    pub unsafe fn from_initializer_list_vector(__il: initializer_list<vector<T, allocator<T>>>) -> Self
    where
        VectorConstructTransaction<T, allocator<T>, vector<T, allocator<T>>>: rt::Destroy,
        VectorConstructTransaction<vector<T, allocator<T>>, allocator<vector<T, allocator<T>>>, Self>: rt::Destroy,
        allocator<T>: Allocate<T>,
    {
        let mut this = Self { __layout: __vector_layout::new(), _of: PhantomData };
        Self::__init_with_size_vector(&raw mut this, __il.begin(), __il.end(), __il.size());
        this
    }

    #[inline]
    pub unsafe fn push_back_copy_vector(this: *mut Self, __x: *const vector<T, allocator<T>>)
    where
        VectorConstructTransaction<T, allocator<T>, vector<T, allocator<T>>>: rt::Destroy,
        __split_buffer<vector<T, allocator<T>>>: rt::Destroy,
        allocator<T>: Allocate<T>,
    {
        Self::emplace_back_vector(this, __x);
    }

    #[inline]
    pub unsafe fn clear_3(this: *mut Self)
    where
        *mut T: DestroyAt<(), 0>,
    {
        Self::__base_destruct_at_end_vector(this, __vector_layout::__begin_ptr_mut(&raw mut (*this).__layout));
    }

    #[inline]
    pub unsafe fn __init_with_size_vector(
        this: *mut Self,
        __first: *const vector<T, allocator<T>>,
        __last: *const vector<T, allocator<T>>,
        __n: usize,
    ) where
        VectorConstructTransaction<T, allocator<T>, vector<T, allocator<T>>>: rt::Destroy,
        VectorConstructTransaction<vector<T, allocator<T>>, allocator<vector<T, allocator<T>>>, Self>: rt::Destroy,
        allocator<T>: Allocate<T>,
    {
        let mut guard = rt::room::<
            __exception_guard_noexceptions<
                vector_destroy_vector<
                    vector<T, allocator<T>>,
                    allocator<vector<T, allocator<T>>>,
                    vector<vector<T, allocator<T>>, allocator<vector<T, allocator<T>>>>,
                >,
            >,
        >();
        __make_exception_guard(
            &raw mut guard,
            vector_destroy_vector::<
                vector<T, allocator<T>>,
                allocator<vector<T, allocator<T>>>,
                vector<vector<T, allocator<T>>, allocator<vector<T, allocator<T>>>>,
            >::new(this),
        );
        if __n > 0 {
            Self::__vallocate(this, __n);
            Self::__construct_at_end_first_vector(this, __first, __last, __n);
        }
        __exception_guard_noexceptions::__complete(&raw mut guard);
    }

    #[inline]
    pub unsafe fn __base_destruct_at_end_vector(this: *mut Self, __new_last: *mut vector<T, allocator<T>>)
    where
        *mut T: DestroyAt<(), 0>,
    {
        let mut soon_to_be_end = __vector_layout::__end_ptr_mut(&raw mut (*this).__layout);
        while __new_last != soon_to_be_end {
            soon_to_be_end = soon_to_be_end.sub(1);
            allocator_traits::<allocator<vector<T, allocator<T>>>>::destroy_vector(
                *__vector_layout::__alloc_mut(&raw mut (*this).__layout),
                soon_to_be_end,
            );
        }
        __vector_layout::__set_bound_using_pointer(&raw mut (*this).__layout, __new_last);
    }

    #[inline]
    pub unsafe fn __construct_at_end_with_value_vector(this: *mut Self, __n: usize, __x: *const vector<T, allocator<T>>)
    where
        VectorConstructTransaction<T, allocator<T>, vector<T, allocator<T>>>: rt::Destroy,
        VectorConstructTransaction<vector<T, allocator<T>>, allocator<vector<T, allocator<T>>>, Self>: rt::Destroy,
        allocator<T>: Allocate<T>,
    {
        rt::scoped!(
            VectorConstructTransaction<vector<T, allocator<T>>, allocator<vector<T, allocator<T>>>, Self>,
            tx = VectorConstructTransaction::<
                vector<T, allocator<T>>,
                allocator<vector<T, allocator<T>>>,
                vector<vector<T, allocator<T>>, allocator<vector<T, allocator<T>>>>,
            >::new(this, __n)
        );
        let new_end = tx.__new_end;
        let mut pos = tx.__pos;
        while pos as *const vector<T, allocator<T>> != new_end {
            allocator_traits::<allocator<vector<T, allocator<T>>>>::construct_vector(
                *__vector_layout::__alloc_mut(&raw mut (*this).__layout),
                pos,
                __x,
            );
            pos = pos.add(1);
            tx.__pos = pos;
        }
    }

    #[inline]
    pub unsafe fn __construct_at_end_first_vector(
        this: *mut Self,
        __first: *const vector<T, allocator<T>>,
        __last: *const vector<T, allocator<T>>,
        __n: usize,
    ) where
        VectorConstructTransaction<T, allocator<T>, vector<T, allocator<T>>>: rt::Destroy,
        VectorConstructTransaction<vector<T, allocator<T>>, allocator<vector<T, allocator<T>>>, Self>: rt::Destroy,
        allocator<T>: Allocate<T>,
    {
        rt::scoped!(
            VectorConstructTransaction<vector<T, allocator<T>>, allocator<vector<T, allocator<T>>>, Self>,
            tx = VectorConstructTransaction::<
                vector<T, allocator<T>>,
                allocator<vector<T, allocator<T>>>,
                vector<vector<T, allocator<T>>, allocator<vector<T, allocator<T>>>>,
            >::new(this, __n)
        );
        tx.__pos = __uninitialized_allocator_copy_vector(
            __vector_layout::__alloc_mut(&raw mut (*this).__layout),
            __first,
            __last,
            tx.__pos,
        );
    }

    #[inline(never)]
    pub unsafe fn __emplace_back_slow_path_6<_Args0: Copy, _Args1: Copy>(
        this: *mut Self,
        __args: *mut _Args1,
        __args_2: *mut _Args1,
    ) -> *mut vector<T, allocator<T>>
    where
        VectorConstructTransaction<T, allocator<T>, vector<T, allocator<T>>>: rt::Destroy,
        __split_buffer<vector<T, allocator<T>>>: rt::Destroy,
        _Args1: Distance + UnwrapRange<*const T>,
        allocator<T>: Allocate<T>,
    {
        rt::scoped!(
            __split_buffer<vector<T, allocator<T>>>,
            v = __split_buffer::<vector<T, allocator<T>>>::new(
                Self::__recommend(this, Self::size(this).wrapping_add(1)),
                Self::size(this),
                *__vector_layout::__alloc_mut(&raw mut (*this).__layout)
            )
        );
        //    __v.emplace_back(std::forward<_Args>(__args)...);
        let mut end = __split_buffer_size_layout::end(&raw mut v.base);
        allocator_traits::<allocator<vector<T, allocator<T>>>>::construct_with_2_args::<
            vector<T, allocator<T>>,
            _Args0,
            _Args1,
            allocator<vector<T, allocator<T>>>,
            _Args1,
            _Args1,
        >(*__vector_layout::__alloc_mut(&raw mut (*this).__layout), end, *__args, *__args_2);
        end = end.add(1);
        __split_buffer_size_layout::__set_sentinel(&raw mut v.base, end);
        __vector_layout::__relocate(&raw mut (*this).__layout, &raw mut v);
        end
    }

    #[inline(never)]
    pub unsafe fn __emplace_back_slow_path_vector(
        this: *mut Self,
        __args: *const vector<T, allocator<T>>,
    ) -> *mut vector<T, allocator<T>>
    where
        VectorConstructTransaction<T, allocator<T>, vector<T, allocator<T>>>: rt::Destroy,
        __split_buffer<vector<T, allocator<T>>>: rt::Destroy,
        allocator<T>: Allocate<T>,
    {
        rt::scoped!(
            __split_buffer<vector<T, allocator<T>>>,
            v = __split_buffer::<vector<T, allocator<T>>>::new(
                Self::__recommend(this, Self::size(this).wrapping_add(1)),
                Self::size(this),
                *__vector_layout::__alloc_mut(&raw mut (*this).__layout)
            )
        );
        //    __v.emplace_back(std::forward<_Args>(__args)...);
        let mut end = __split_buffer_size_layout::end(&raw mut v.base);
        allocator_traits::<allocator<vector<T, allocator<T>>>>::construct_vector(
            *__vector_layout::__alloc_mut(&raw mut (*this).__layout),
            end,
            __args,
        );
        end = end.add(1);
        __split_buffer_size_layout::__set_sentinel(&raw mut v.base, end);
        __vector_layout::__relocate(&raw mut (*this).__layout, &raw mut v);
        end
    }

    #[inline]
    pub unsafe fn emplace_back_vector(
        this: *mut Self,
        __args: *const vector<T, allocator<T>>,
    ) -> *mut vector<T, allocator<T>>
    where
        VectorConstructTransaction<T, allocator<T>, vector<T, allocator<T>>>: rt::Destroy,
        __split_buffer<vector<T, allocator<T>>>: rt::Destroy,
        allocator<T>: Allocate<T>,
    {
        if Self::size(this) != Self::capacity(this) {
            allocator_traits::<allocator<vector<T, allocator<T>>>>::construct_vector(
                *__vector_layout::__alloc_mut(&raw mut (*this).__layout),
                __vector_layout::__end_ptr_mut(&raw mut (*this).__layout),
                __args,
            );
            __vector_layout::__change_size(&raw mut (*this).__layout, 1);
        } else {
            Self::__emplace_back_slow_path_vector(this, __args);
        }
        __vector_layout::__end_ptr_mut(&raw mut (*this).__layout).sub(1)
    }
}

impl<_Tp: Copy, _Allocator: Copy> vector_2<_Tp, _Allocator> {
    #[inline]
    pub unsafe fn __vallocate(this: *mut Self, __n: usize)
    where
        _Allocator: Allocate<_Tp>,
    {
        if __n > Self::max_size(this) {
            Self::__throw_length_error();
        }
        let allocation = __allocate_at_least_mut::<_, __allocation_result<*mut _Tp>, _>(
            __vector_layout_2::__alloc_mut(&raw mut (*this).__layout),
            __n,
        );
        __vector_layout_2::__set_layout(&raw mut (*this).__layout, allocation.ptr, 0, allocation.count);
    }
}

impl<_Tp: Copy> NewWithN<usize> for vector<_Tp, allocator<_Tp>>
where
    VectorConstructTransaction<_Tp, allocator<_Tp>, Self>: rt::Destroy,
    allocator<_Tp>: Allocate<_Tp>,
    allocator_traits<allocator<_Tp>>: memory::Construct<allocator<_Tp>, _Tp>,
{
    #[inline(always)]
    unsafe fn new(__n: usize) -> Self { vector::<_Tp, allocator<_Tp>>::with_n(__n) }
}

pub type VectorDestroyVectorFnPair_3 = vector_destroy_vector<
    PairFn_3<
        Option<unsafe extern "C" fn(*mut v8_isolate::Isolate, *mut EmbedderGraph, *mut rt::c_void)>,
        *mut rt::c_void,
    >,
    AllocatorFnPair,
    VectorFn_2,
>;

pub type VectorDestroyVectorFnPair_4 = vector_destroy_vector<
    PairFn_3<Option<unsafe extern "C" fn(*mut v8_isolate::Isolate, *mut rt::c_void)>, *mut rt::c_void>,
    allocator<PairFn_3<Option<unsafe extern "C" fn(*mut v8_isolate::Isolate, *mut rt::c_void)>, *mut rt::c_void>>,
    VectorFn_3,
>;

pub type VectorDestroyVectorFlagTuplePtr =
    vector_destroy_vector<TupleFlagPtr, allocator<TupleFlagPtr>, vector<TupleFlagPtr, allocator<TupleFlagPtr>>>;

pub type VectorDestroyVectorFlagPtr = vector_destroy_vector<
    *mut flags_impl::Flag,
    allocator<*mut flags_impl::Flag>,
    vector<*mut flags_impl::Flag, allocator<*mut flags_impl::Flag>>,
>;

pub type VectorDestroyVectorFlag = vector_destroy_vector<
    flags_impl::Flag,
    allocator<flags_impl::Flag>,
    vector<flags_impl::Flag, allocator<flags_impl::Flag>>,
>;

impl<_Tp: Copy> PushBack<_Tp, 0> for vector<_Tp, allocator<_Tp>>
where
    __split_buffer<_Tp>: rt::Destroy,
    allocator<_Tp>: Allocate<_Tp>,
{
    #[inline(always)]
    unsafe fn push_back(this: *mut Self, __x: _Tp) { vector::<_Tp, allocator<_Tp>>::push_back(this, __x) }
}

impl<_Tp: Copy> Insert<_Tp, __wrap_iter<*const _Tp>> for vector<_Tp, allocator<_Tp>>
where
    VectorConstructTransaction<_Tp, allocator<_Tp>, Self>: rt::Destroy,
    __split_buffer<_Tp>: rt::Destroy,
    SplitBufferConstructTransaction<_Tp, allocator<_Tp>, __split_buffer<_Tp>>: rt::Destroy,
    allocator<_Tp>: Allocate<_Tp>,
{
    #[inline(always)]
    unsafe fn insert(
        this: *mut Self,
        __position: __wrap_iter<*const _Tp>,
        __first: __wrap_iter<*const _Tp>,
        __last: __wrap_iter<*const _Tp>,
    ) -> __wrap_iter<*mut _Tp> {
        vector::<_Tp, allocator<_Tp>>::insert_copy_with_last_2(this, __position, __first, __last)
    }
}

impl<_Tp: Copy> Vallocate for vector<_Tp, allocator<_Tp>>
where
    allocator<_Tp>: Allocate<_Tp>,
{
    #[inline(always)]
    unsafe fn __vallocate(this: *mut Self, __n: usize) { vector::<_Tp, allocator<_Tp>>::__vallocate(this, __n) }
}

pub type VectorConstructTransactionFnPair = VectorConstructTransaction<
    PairFn_3<Option<unsafe extern "C" fn(*mut v8_isolate::Isolate, *mut rt::c_void)>, *mut rt::c_void>,
    allocator<PairFn_3<Option<unsafe extern "C" fn(*mut v8_isolate::Isolate, *mut rt::c_void)>, *mut rt::c_void>>,
    VectorFn_3,
>;

pub type VectorConstructTransactionFlag = VectorConstructTransaction<
    flags_impl::Flag,
    allocator<flags_impl::Flag>,
    vector<flags_impl::Flag, allocator<flags_impl::Flag>>,
>;

impl<_Tp: Copy> OpAssign<*const vector<_Tp, allocator<_Tp>>, (), (), ()> for vector<_Tp, allocator<_Tp>>
where
    VectorConstructTransaction<_Tp, allocator<_Tp>, Self>: rt::Destroy,
    allocator<_Tp>: Allocate<_Tp>,
{
    #[inline(always)]
    unsafe fn op_assign(this: *mut Self, __x: *const Self) -> *mut Self {
        vector::<_Tp, allocator<_Tp>>::assign_value(this, __x)
    }
}

impl vector<GCCallbacksCallbackData, allocator<GCCallbacksCallbackData>> {
    #[inline(never)]
    pub unsafe fn __emplace_back_slow_path_fn(
        this: *mut Self,
        __args: Option<unsafe extern "C" fn(*mut v8_isolate::Isolate, GCType, GCCallbackFlags, *mut rt::c_void)>,
        __args_2: *mut v8_isolate::Isolate,
        __args_3: GCType,
        __args_4: *mut rt::c_void,
    ) -> *mut GCCallbacksCallbackData {
        rt::scoped!(
            __split_buffer<GCCallbacksCallbackData>,
            v = __split_buffer::new(
                Self::__recommend(this, Self::size(this).wrapping_add(1)),
                Self::size(this),
                *__vector_layout::__alloc_mut(&raw mut (*this).__layout)
            )
        );
        //    __v.emplace_back(std::forward<_Args>(__args)...);
        let mut end = __split_buffer_size_layout::end(&raw mut v.base);
        allocator_traits::<allocator<GCCallbacksCallbackData>>::construct_0_callback_data(
            *__vector_layout::__alloc_mut(&raw mut (*this).__layout),
            end,
            __args,
            __args_2,
            __args_3,
            __args_4,
        );
        end = end.add(1);
        __split_buffer_size_layout::__set_sentinel(&raw mut v.base, end);
        __vector_layout::__relocate(&raw mut (*this).__layout, &raw mut v);
        end
    }

    #[inline]
    pub unsafe fn emplace_back_fn(
        this: *mut Self,
        __args: Option<unsafe extern "C" fn(*mut v8_isolate::Isolate, GCType, GCCallbackFlags, *mut rt::c_void)>,
        __args_2: *mut v8_isolate::Isolate,
        __args_3: GCType,
        __args_4: *mut rt::c_void,
    ) -> *mut GCCallbacksCallbackData {
        if Self::size(this) != Self::capacity(this) {
            allocator_traits::<allocator<GCCallbacksCallbackData>>::construct_0_callback_data(
                *__vector_layout::__alloc_mut(&raw mut (*this).__layout),
                __vector_layout::__end_ptr_mut(&raw mut (*this).__layout),
                __args,
                __args_2,
                __args_3,
                __args_4,
            );
            __vector_layout::__change_size(&raw mut (*this).__layout, 1);
        } else {
            Self::__emplace_back_slow_path_fn(this, __args, __args_2, __args_3, __args_4);
        }
        __vector_layout::__end_ptr_mut(&raw mut (*this).__layout).sub(1)
    }
}

impl vector<GCCallbacksInSafepointCallbackData, allocator<GCCallbacksInSafepointCallbackData>> {
    #[inline(never)]
    pub unsafe fn __emplace_back_slow_path_fn(
        this: *mut Self,
        __args: Option<unsafe extern "C" fn(*mut rt::c_void)>,
        __args_2: *mut rt::c_void,
        __args_3: GCCallbacksInSafepointGCType,
    ) -> *mut GCCallbacksInSafepointCallbackData {
        rt::scoped!(
            __split_buffer<GCCallbacksInSafepointCallbackData>,
            v = __split_buffer::new(
                Self::__recommend(this, Self::size(this).wrapping_add(1)),
                Self::size(this),
                *__vector_layout::__alloc_mut(&raw mut (*this).__layout)
            )
        );
        //    __v.emplace_back(std::forward<_Args>(__args)...);
        let mut end = __split_buffer_size_layout::end(&raw mut v.base);
        allocator_traits::<allocator<GCCallbacksInSafepointCallbackData>>::construct_callback_data(
            *__vector_layout::__alloc_mut(&raw mut (*this).__layout),
            end,
            __args,
            __args_2,
            __args_3,
        );
        end = end.add(1);
        __split_buffer_size_layout::__set_sentinel(&raw mut v.base, end);
        __vector_layout::__relocate(&raw mut (*this).__layout, &raw mut v);
        end
    }

    #[inline]
    pub unsafe fn emplace_back_fn(
        this: *mut Self,
        __args: Option<unsafe extern "C" fn(*mut rt::c_void)>,
        __args_2: *mut rt::c_void,
        __args_3: GCCallbacksInSafepointGCType,
    ) -> *mut GCCallbacksInSafepointCallbackData {
        if Self::size(this) != Self::capacity(this) {
            allocator_traits::<allocator<GCCallbacksInSafepointCallbackData>>::construct_callback_data(
                *__vector_layout::__alloc_mut(&raw mut (*this).__layout),
                __vector_layout::__end_ptr_mut(&raw mut (*this).__layout),
                __args,
                __args_2,
                __args_3,
            );
            __vector_layout::__change_size(&raw mut (*this).__layout, 1);
        } else {
            Self::__emplace_back_slow_path_fn(this, __args, __args_2, __args_3);
        }
        __vector_layout::__end_ptr_mut(&raw mut (*this).__layout).sub(1)
    }
}

impl<T: Copy, U: Copy, V: Copy, W: Copy, X: Copy, Y: Copy> EmplaceBackSlowPathHeapObject<i32, T, U, V, W, X, Y>
    for vector<V, allocator<V>>
where
    __split_buffer<V>: rt::Destroy,
    allocator<V>: Allocate<V>,
    *mut V: ConstructAtI32Pair<i32, T, U, W, X, Y, (), 0>,
{
    #[inline(always)]
    unsafe fn __emplace_back_slow_path(this: *mut Self, __args: i32, __args_2: T, __args_3: U) -> *mut V {
        vector::<V, allocator<V>>::__emplace_back_slow_path_with_3_args::<W, X, Y, i32, T, U>(
            this, __args, __args_2, __args_3,
        )
    }
}

impl<_Args1: Copy, T: Copy, _Args0: Copy>
    EmplaceBackSlowPathIsolate<_Args1, _Args1, vector<T, allocator<T>>, _Args0, _Args1>
    for vector<vector<T, allocator<T>>, allocator<vector<T, allocator<T>>>>
where
    VectorConstructTransaction<T, allocator<T>, vector<T, allocator<T>>>: rt::Destroy,
    __split_buffer<vector<T, allocator<T>>>: rt::Destroy,
    _Args1: Distance + UnwrapRange<*const T>,
    allocator<T>: Allocate<T>,
{
    #[inline(always)]
    unsafe fn __emplace_back_slow_path(
        this: *mut Self,
        __args: *mut _Args1,
        __args_2: *mut _Args1,
    ) -> *mut vector<T, allocator<T>> {
        vector::<vector<T, allocator<T>>, allocator<vector<T, allocator<T>>>>::__emplace_back_slow_path_6::<
            _Args0,
            _Args1,
        >(this, __args, __args_2)
    }
}

impl<T: Copy, U: Copy, V: Copy, W: Copy, X: Copy, Y: Copy, Z: Copy>
    EmplaceBackSlowPathString<T, U, V, W, X, Y, *mut T, *mut U, *mut V, Z, X> for vector<Y, allocator<Y>>
where
    __split_buffer<Y>: rt::Destroy,
    allocator<Y>: Allocate<Y>,
    allocator_traits<allocator<Y>>: ConstructRelativeDateTimeFormatter<Y, T, U, V, W, X, *mut T, *mut U, *mut V, Z, X>,
{
    #[inline(always)]
    unsafe fn __emplace_back_slow_path(
        this: *mut Self,
        __args: T,
        __args_2: U,
        __args_3: V,
        __args_4: W,
        __args_5: X,
    ) -> *mut Y {
        vector::<Y, allocator<Y>>::__emplace_back_slow_path_ref::<*mut T, *mut U, Z, X, T, U, V, W, X>(
            this, __args, __args_2, __args_3, __args_4, __args_5,
        )
    }
}

impl<_Tp: Copy> Resize for vector<_Tp, allocator<_Tp>>
where
    VectorConstructTransaction<_Tp, allocator<_Tp>, Self>: rt::Destroy,
    SplitBufferConstructTransaction<_Tp, allocator<_Tp>, __split_buffer<_Tp>>: rt::Destroy,
    __split_buffer<_Tp>: rt::Destroy,
    allocator_traits<allocator<_Tp>>: memory::Construct<allocator<_Tp>, _Tp>,
    allocator<_Tp>: Allocate<_Tp>,
{
    #[inline(always)]
    unsafe fn resize(this: *mut Self, __new_size: usize) { vector::<_Tp, allocator<_Tp>>::resize(this, __new_size) }
}
