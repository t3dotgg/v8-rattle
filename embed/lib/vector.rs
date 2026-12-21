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
use crate::lib::memory::{AllocationResultFnPtr, __allocate_at_least_mut, __uninitialized_allocator_copy_fn};
use crate::lib::split_buffer::SplitBufferFnAllocator;
use crate::lib::utility::ExceptionGuardNoexceptionsDestroyVector_4;
#[cfg(feature = "v8")]
use crate::include::v8_callbacks::{GCCallbackFlags, GCType};
#[cfg(feature = "v8")]
use crate::src::heap::gc_callbacks::GCCallbacksInSafepointGCType;

pub type VectorLayoutFnPair =
    __vector_layout<PairFn<Option<unsafe extern "C" fn(*mut rt::c_void, usize, usize) -> usize>>, AllocatorFnPair>;

pub type VectorLayoutFn_2 = __vector_layout<
    PairFn<Option<unsafe extern "C" fn(*mut v8_isolate::Isolate, *mut EmbedderGraph, *mut rt::c_void)>>,
    allocator<PairFn<Option<unsafe extern "C" fn(*mut v8_isolate::Isolate, *mut EmbedderGraph, *mut rt::c_void)>>>,
>;

pub type VectorLayoutFn_3 = __vector_layout<
    PairFn<Option<unsafe extern "C" fn(*mut v8_isolate::Isolate, *mut rt::c_void)>>,
    allocator<PairFn<Option<unsafe extern "C" fn(*mut v8_isolate::Isolate, *mut rt::c_void)>>>,
>;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct VectorLayoutFn_4 {
    pub __begin: Ptr<Option<unsafe extern "C" fn(*mut v8_isolate::Isolate)>>,
    pub __size: usize,
    pub __capacity: usize,
}

impl VectorLayoutFn_4 {
    #[inline]
    pub unsafe fn new() -> Self { Self { __begin: Ptr::null(), __size: 0, __capacity: 0 } }

    #[inline]
    pub unsafe fn with_allocator(__a: allocator<Option<unsafe extern "C" fn(*mut v8_isolate::Isolate)>>) -> Self {
        Self { __begin: Ptr::null(), __size: 0, __capacity: 0 }
    }

    /// Returns a reference to the stored allocator.
    #[inline]
    pub unsafe fn __alloc_mut(&self) -> Ptr<allocator<Option<unsafe extern "C" fn(*mut v8_isolate::Isolate)>>> {
        self.__begin.p().cast()
    }

    #[inline]
    pub unsafe fn __alloc(&self) -> Ptr<allocator<Option<unsafe extern "C" fn(*mut v8_isolate::Isolate)>>> {
        self.__begin.p().cast()
    }

    /// Returns a pointer to the beginning of the buffer.
    ///
    /// `__begin_ptr()` is not called `data()` because `vector::data()` returns `T*`, but `__begin_`
    /// is allowed to be a fancy pointer.
    #[inline]
    pub unsafe fn __begin_ptr_mut(&self) -> Ptr<Option<unsafe extern "C" fn(*mut v8_isolate::Isolate)>> { self.__begin }

    #[inline]
    pub unsafe fn __begin_ptr(&self) -> Ptr<Option<unsafe extern "C" fn(*mut v8_isolate::Isolate)>> { self.__begin }

    #[inline]
    pub unsafe fn __change_size(&self, __more: isize) { self.m().__size = self.__size.wrapping_add(__more as usize); }

    /// Sets the member pointing to the first element in the vector to `__new_begin`, the member used
    /// to obtain the vector's bound to the equivalent of `__new_size`, and the member that represents
    /// the vector's capacity to the equivalent to `__new_capacity`.
    #[inline]
    pub unsafe fn __set_layout(
        &self,
        __new_begin: Ptr<Option<unsafe extern "C" fn(*mut v8_isolate::Isolate)>>,
        __new_size: usize,
        __new_capacity: usize,
    ) {
        self.m().__begin = __new_begin;
        self.m().__size = __new_size;
        self.m().__capacity = __new_capacity;
    }

    /// Sets the member used to obtain the vector's bound to the equivalent of `__ptr`.
    #[inline]
    pub unsafe fn __set_bound_using_pointer(&self, __ptr: Ptr<Option<unsafe extern "C" fn(*mut v8_isolate::Isolate)>>) {
        self.m().__size = rt::ptr_diff(__ptr, self.__begin) as usize;
    }

    #[inline]
    pub unsafe fn __relocate(&self, __buffer: Ptr<SplitBufferFnAllocator>) {
        __buffer.__relocate(self.__begin.p(), self.__size.p(), self.__capacity.p());
    }

    #[inline]
    pub unsafe fn __size(&self) -> usize { self.__size }

    #[inline]
    pub unsafe fn __capacity(&self) -> usize { self.__capacity }

    #[inline]
    pub unsafe fn __empty(&self) -> bool { self.__size == 0 }

    #[inline]
    pub unsafe fn __end_ptr_mut(&self) -> Ptr<Option<unsafe extern "C" fn(*mut v8_isolate::Isolate)>> {
        self.__begin.add(self.__size)
    }

    #[inline]
    pub unsafe fn __end_ptr(&self) -> Ptr<Option<unsafe extern "C" fn(*mut v8_isolate::Isolate)>> {
        self.__begin.add(self.__size)
    }
}

impl<_Tp: Copy, _Allocator: Copy> __vector_layout<_Tp, _Allocator> {
    #[inline]
    pub unsafe fn __alloc_mut(&self) -> Ptr<_Allocator> { self.__begin.p().cast() }

    #[inline]
    pub unsafe fn __begin_ptr_mut(&self) -> Ptr<_Tp> { self.__begin }

    #[inline]
    pub unsafe fn __set_layout(&self, __new_begin: Ptr<_Tp>, __new_size: usize, __new_capacity: usize) {
        self.m().__begin = __new_begin;
        self.m().__size = __new_size;
        self.m().__capacity = __new_capacity;
    }

    #[inline]
    pub unsafe fn __set_bound_using_pointer(&self, __ptr: Ptr<_Tp>) {
        self.m().__size = rt::ptr_diff(__ptr, self.__begin) as usize;
    }
}

pub type VectorFnPair =
    vector<PairFn<Option<unsafe extern "C" fn(*mut rt::c_void, usize, usize) -> usize>>, AllocatorFnPair>;

pub type VectorFn_2 = vector<
    PairFn<Option<unsafe extern "C" fn(*mut v8_isolate::Isolate, *mut EmbedderGraph, *mut rt::c_void)>>,
    allocator<PairFn<Option<unsafe extern "C" fn(*mut v8_isolate::Isolate, *mut EmbedderGraph, *mut rt::c_void)>>>,
>;

pub type VectorFn_3 = vector<
    PairFn<Option<unsafe extern "C" fn(*mut v8_isolate::Isolate, *mut rt::c_void)>>,
    allocator<PairFn<Option<unsafe extern "C" fn(*mut v8_isolate::Isolate, *mut rt::c_void)>>>,
>;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct VectorFn_4 {
    pub __layout: VectorLayoutFn_4,
}

impl
    vector_destroy_vector<
        Option<unsafe extern "C" fn(*mut v8_isolate::Isolate)>,
        allocator<Option<unsafe extern "C" fn(*mut v8_isolate::Isolate)>>,
        VectorFn_4,
    >
{
    #[inline]
    pub unsafe fn call_3(&self) {
        if !self.__vec.__layout.__begin_ptr_mut().is_null() {
            self.__vec.clear();
            allocator_traits::<allocator<Option<unsafe extern "C" fn(*mut v8_isolate::Isolate)>>>::deallocate_fn(
                self.__vec.__layout.__alloc_mut(),
                self.__vec.__layout.__begin_ptr_mut(),
                self.__vec.capacity(),
            );
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct VectorConstructTransactionFnAllocator {
    pub __v: Ptr<VectorFn_4>,
    pub __pos: Ptr<Option<unsafe extern "C" fn(*mut v8_isolate::Isolate)>>,
    pub __new_end: Ptr<Option<unsafe extern "C" fn(*mut v8_isolate::Isolate)>>,
}

impl VectorConstructTransactionFnAllocator {
    #[inline]
    pub unsafe fn new(__v: Ptr<VectorFn_4>, __n: usize) -> Self {
        let mut this = Self { __v, __pos: __v.__layout.__end_ptr_mut(), __new_end: Ptr::null() };
        this.__new_end = this.__pos.add(__n);
        this
    }

    #[inline]
    pub unsafe fn destroy(&self) { self.__v.__layout.__set_bound_using_pointer(self.__pos); }
}

impl<_Tp: Copy> vector<_Tp, allocator<_Tp>> {
    #[inline]
    pub unsafe fn with_n(__n: usize) -> Self
    where
        VectorConstructTransaction<_Tp, allocator<_Tp>, Self>: rt::Destroy,
        allocator<_Tp>: Allocate<_Tp>,
        Ptr<_Tp>: ConstructAt,
    {
        let mut this = Self { __layout: __vector_layout::new(), _of: PhantomData };
        rt::local!(__exception_guard_noexceptions<vector_destroy_vector<_Tp, allocator<_Tp>, Self>>, mut guard = __make_exception_guard::<vector_destroy_vector<_Tp, allocator<_Tp>, vector<_Tp, allocator<_Tp>>>, __exception_guard_noexceptions<vector_destroy_vector<_Tp, allocator<_Tp>, vector<_Tp, allocator<_Tp>>>>>(vector_destroy_vector::<_Tp, allocator<_Tp>, vector<_Tp, allocator<_Tp>>>::new(this.p())));
        if __n > 0 {
            this.__vallocate(__n);
            this.__construct_at_end(__n);
        }
        guard.__complete();
        this
    }

    #[inline]
    pub unsafe fn with_n_2(__n: usize) -> Self
    where
        VectorConstructTransaction<_Tp, allocator<_Tp>, Self>: rt::Destroy,
        allocator<_Tp>: Allocate<_Tp>,
        Ptr<_Tp>: ConstructAtType,
    {
        let mut this = Self { __layout: __vector_layout::new(), _of: PhantomData };
        rt::local!(__exception_guard_noexceptions<vector_destroy_vector<_Tp, allocator<_Tp>, Self>>, mut guard = __make_exception_guard::<vector_destroy_vector<_Tp, allocator<_Tp>, vector<_Tp, allocator<_Tp>>>, __exception_guard_noexceptions<vector_destroy_vector<_Tp, allocator<_Tp>, vector<_Tp, allocator<_Tp>>>>>(vector_destroy_vector::<_Tp, allocator<_Tp>, vector<_Tp, allocator<_Tp>>>::new(this.p())));
        if __n > 0 {
            this.__vallocate(__n);
            this.__construct_at_end_2(__n);
        }
        guard.__complete();
        this
    }

    #[inline]
    pub unsafe fn with_n_and_value_3(__n: usize, __x: Ptr<_Tp>) -> Self
    where
        VectorConstructTransaction<_Tp, allocator<_Tp>, Self>: rt::Destroy,
        allocator<_Tp>: Allocate<_Tp>,
        Ptr<_Tp>: ConstructAtChunkSourceChunk<Ptr<_Tp>, Ptr<_Tp>, 0, 0, false>,
    {
        let mut this = Self { __layout: __vector_layout::new(), _of: PhantomData };
        rt::local!(__exception_guard_noexceptions<vector_destroy_vector<_Tp, allocator<_Tp>, Self>>, mut guard = __make_exception_guard::<vector_destroy_vector<_Tp, allocator<_Tp>, vector<_Tp, allocator<_Tp>>>, __exception_guard_noexceptions<vector_destroy_vector<_Tp, allocator<_Tp>, vector<_Tp, allocator<_Tp>>>>>(vector_destroy_vector::<_Tp, allocator<_Tp>, vector<_Tp, allocator<_Tp>>>::new(this.p())));
        if __n > 0 {
            this.__vallocate(__n);
            this.__construct_at_end_with_value_2(__n, __x);
        }
        guard.__complete();
        this
    }

    #[inline]
    pub unsafe fn with_n_and_value_2(__n: usize, __x: Ptr<_Tp>) -> Self
    where
        VectorConstructTransaction<_Tp, allocator<_Tp>, Self>: rt::Destroy,
        allocator<_Tp>: Allocate<_Tp>,
        Ptr<_Tp>: ConstructAtChunkSourceChunk<_Tp, Ptr<_Tp>, 0, 0, false>,
    {
        let mut this = Self { __layout: __vector_layout::new(), _of: PhantomData };
        rt::local!(__exception_guard_noexceptions<vector_destroy_vector<_Tp, allocator<_Tp>, Self>>, mut guard = __make_exception_guard::<vector_destroy_vector<_Tp, allocator<_Tp>, vector<_Tp, allocator<_Tp>>>, __exception_guard_noexceptions<vector_destroy_vector<_Tp, allocator<_Tp>, vector<_Tp, allocator<_Tp>>>>>(vector_destroy_vector::<_Tp, allocator<_Tp>, vector<_Tp, allocator<_Tp>>>::new(this.p())));
        if __n > 0 {
            this.__vallocate(__n);
            this.__construct_at_end_with_value(__n, __x);
        }
        guard.__complete();
        this
    }

    #[inline]
    pub unsafe fn with_first_first_2<_ForwardIterator: Copy>(
        __first: _ForwardIterator,
        __last: _ForwardIterator,
    ) -> Self
    where
        VectorConstructTransaction<_Tp, allocator<_Tp>, Self>: rt::Destroy,
        _ForwardIterator: DistanceRawHashSetIterator + UnwrapRange<_ForwardIterator>,
        allocator<_Tp>: Allocate<_Tp>,
        Ptr<allocator<_Tp>>: UninitializedAllocatorCopyImpl<_ForwardIterator, _Tp, Ptr<_Tp>>,
    {
        let this = Self { __layout: __vector_layout::new(), _of: PhantomData };
        let n = distance_2(__first, __last) as usize;
        this.__init_with_size_2::<_ForwardIterator, _ForwardIterator>(__first, __last, n);
        this
    }

    #[inline]
    pub unsafe fn with_first_first_3<_ForwardIterator: Copy, T: Copy>(
        __first: _ForwardIterator,
        __last: _ForwardIterator,
    ) -> Self
    where
        VectorConstructTransaction<_Tp, allocator<_Tp>, Self>: rt::Destroy,
        _ForwardIterator: Distance + UnwrapRange<Ptr<T>>,
        allocator<_Tp>: Allocate<_Tp>,
        Ptr<_Tp>: ConstructAtChunkSourceChunk<T, Ptr<T>, 0, 0, false>,
    {
        let this = Self { __layout: __vector_layout::new(), _of: PhantomData };
        let n = distance(__first, __last) as usize;
        this.__init_with_size_3::<_ForwardIterator, T>(__first, __last, n);
        this
    }

    #[inline]
    pub unsafe fn with_first_first(__first: Ptr<_Tp>, __last: Ptr<_Tp>) -> Self
    where
        VectorConstructTransaction<_Tp, allocator<_Tp>, Self>: rt::Destroy,
        allocator<_Tp>: Allocate<_Tp>,
    {
        let this = Self { __layout: __vector_layout::new(), _of: PhantomData };
        let n = distance(__first, __last) as usize;
        this.__init_with_size::<Ptr<_Tp>>(__first, __last, n);
        this
    }

    #[inline]
    pub unsafe fn with_first_first_wrap_iter(__first: __wrap_iter<Ptr<_Tp>>, __last: __wrap_iter<Ptr<_Tp>>) -> Self
    where
        VectorConstructTransaction<_Tp, allocator<_Tp>, Self>: rt::Destroy,
        allocator<_Tp>: Allocate<_Tp>,
    {
        let this = Self { __layout: __vector_layout::new(), _of: PhantomData };
        let n = distance(__first, __last) as usize;
        this.__init_with_size::<__wrap_iter<Ptr<_Tp>>>(__first, __last, n);
        this
    }

    #[inline]
    pub unsafe fn with_first_first_4<_ForwardIterator: Copy, T: Copy>(
        __first: _ForwardIterator,
        __last: _ForwardIterator,
    ) -> Self
    where
        VectorConstructTransaction<_Tp, allocator<_Tp>, Self>: rt::Destroy,
        _ForwardIterator: Distance + UnwrapRange<T>,
        allocator<_Tp>: Allocate<_Tp>,
        Ptr<allocator<_Tp>>: UninitializedAllocatorCopyImpl<T, _Tp, Ptr<_Tp>>,
    {
        let this = Self { __layout: __vector_layout::new(), _of: PhantomData };
        let n = distance(__first, __last) as usize;
        this.__init_with_size_2::<_ForwardIterator, T>(__first, __last, n);
        this
    }

    #[inline]
    pub unsafe fn new_copy_vector_4(__x: Ptr<Self>) -> Self
    where
        VectorConstructTransaction<_Tp, allocator<_Tp>, Self>: rt::Destroy,
        allocator<_Tp>: Allocate<_Tp>,
        Ptr<_Tp>: ConstructAtJsonObject<Ptr<_Tp>, Ptr<_Tp>>,
    {
        let this = Self {
            __layout: __vector_layout::with_allocator(allocator_traits::select_on_container_copy_construction(
                *__x.__layout.__alloc(),
            )),
            _of: PhantomData,
        };
        this.__init_with_size_ptr_2(__x.__layout.__begin_ptr(), __x.__layout.__end_ptr(), __x.size());
        this
    }

    #[inline]
    pub unsafe fn new_copy(__x: Ptr<Self>) -> Self
    where
        VectorConstructTransaction<_Tp, allocator<_Tp>, Self>: rt::Destroy,
        allocator<_Tp>: Allocate<_Tp>,
    {
        let this = Self {
            __layout: __vector_layout::with_allocator(allocator_traits::select_on_container_copy_construction(
                *__x.__layout.__alloc(),
            )),
            _of: PhantomData,
        };
        this.__init_with_size::<Ptr<_Tp>>(__x.__layout.__begin_ptr(), __x.__layout.__end_ptr(), __x.size());
        this
    }

    #[inline]
    pub unsafe fn new_copy_vector(__x: Ptr<Self>) -> Self
    where
        VectorConstructTransaction<_Tp, allocator<_Tp>, Self>: rt::Destroy,
        allocator<_Tp>: Allocate<_Tp>,
        Ptr<_Tp>: ConstructAtChunkSourceChunk<Ptr<_Tp>, Ptr<_Tp>, 0, 0, false>,
    {
        let this = Self {
            __layout: __vector_layout::with_allocator(allocator_traits::select_on_container_copy_construction(
                *__x.__layout.__alloc(),
            )),
            _of: PhantomData,
        };
        this.__init_with_size_2::<Ptr<_Tp>, Ptr<_Tp>>(__x.__layout.__begin_ptr(), __x.__layout.__end_ptr(), __x.size());
        this
    }

    #[inline]
    pub unsafe fn new_copy_vector_2<const N: usize>(__x: Ptr<Self>) -> Self
    where
        VectorConstructTransaction<_Tp, allocator<_Tp>, Self>: rt::Destroy,
        allocator<_Tp>: Allocate<_Tp>,
    {
        let this = Self {
            __layout: __vector_layout::with_allocator(allocator_traits::select_on_container_copy_construction(
                *__x.__layout.__alloc(),
            )),
            _of: PhantomData,
        };
        this.__init_with_size_ptr::<N>(__x.__layout.__begin_ptr(), __x.__layout.__end_ptr(), __x.size());
        this
    }

    #[inline]
    pub unsafe fn new_copy_vector_3(__x: Ptr<Self>) -> Self
    where
        VectorConstructTransaction<_Tp, allocator<_Tp>, Self>: rt::Destroy,
        allocator<_Tp>: Allocate<_Tp>,
        Ptr<_Tp>: ConstructAtChunkSourceChunk<_Tp, Ptr<_Tp>, 0, 0, false>,
    {
        let this = Self {
            __layout: __vector_layout::with_allocator(allocator_traits::select_on_container_copy_construction(
                *__x.__layout.__alloc(),
            )),
            _of: PhantomData,
        };
        this.__init_with_size_3::<Ptr<_Tp>, _Tp>(__x.__layout.__begin_ptr(), __x.__layout.__end_ptr(), __x.size());
        this
    }

    #[inline]
    pub unsafe fn from_initializer_list_initializer_list(__il: initializer_list<_Tp>) -> Self
    where
        VectorConstructTransaction<_Tp, allocator<_Tp>, Self>: rt::Destroy,
        allocator<_Tp>: Allocate<_Tp>,
        Ptr<_Tp>: ConstructAtChunkSourceChunk<Ptr<_Tp>, Ptr<_Tp>, 0, 0, false>,
    {
        let this = Self { __layout: __vector_layout::new(), _of: PhantomData };
        this.__init_with_size_2::<Ptr<_Tp>, Ptr<_Tp>>(__il.begin(), __il.end(), __il.size());
        this
    }

    #[inline]
    pub unsafe fn from_initializer_list(__il: initializer_list<_Tp>) -> Self
    where
        VectorConstructTransaction<_Tp, allocator<_Tp>, Self>: rt::Destroy,
        allocator<_Tp>: Allocate<_Tp>,
    {
        let this = Self { __layout: __vector_layout::new(), _of: PhantomData };
        this.__init_with_size::<Ptr<_Tp>>(__il.begin(), __il.end(), __il.size());
        this
    }

    #[inline]
    pub unsafe fn from_initializer_list_initializer_list_3(__il: initializer_list<_Tp>) -> Self
    where
        VectorConstructTransaction<_Tp, allocator<_Tp>, Self>: rt::Destroy,
        allocator<_Tp>: Allocate<_Tp>,
        Ptr<_Tp>: ConstructAtChunkSourceChunk<_Tp, Ptr<_Tp>, 0, 0, false>,
    {
        let this = Self { __layout: __vector_layout::new(), _of: PhantomData };
        this.__init_with_size_3::<Ptr<_Tp>, _Tp>(__il.begin(), __il.end(), __il.size());
        this
    }

    #[inline]
    pub unsafe fn assign_initializer_list(&self, __il: initializer_list<_Tp>) -> Ptr<Self>
    where
        VectorConstructTransaction<_Tp, allocator<_Tp>, Self>: rt::Destroy,
        Ptr<_Tp>: CopyN<Ptr<_Tp>, ()>,
        allocator<_Tp>: Allocate<_Tp>,
    {
        self.assign_first::<Ptr<_Tp>, ()>(__il.begin(), __il.end());
        self.p()
    }

    #[inline]
    pub unsafe fn assign_initializer_list_initializer_list_2(&self, __il: initializer_list<_Tp>) -> Ptr<Self>
    where
        VectorConstructTransaction<_Tp, allocator<_Tp>, Self>: rt::Destroy,
        __copy_impl: CallWithFirst<Ptr<_Tp>, _Tp, Ptr<_Tp>>,
        Ptr<_Tp>: ConstructAtChunkSourceChunk<Ptr<_Tp>, Ptr<_Tp>, 0, 0, false> + DestroyAt<()>,
        allocator<_Tp>: Allocate<_Tp>,
    {
        self.assign_first_ptr(__il.begin(), __il.end());
        self.p()
    }

    #[inline]
    pub unsafe fn assign_first<_ForwardIterator: Copy, T: Copy>(
        &self,
        __first: _ForwardIterator,
        __last: _ForwardIterator,
    ) where
        VectorConstructTransaction<_Tp, allocator<_Tp>, Self>: rt::Destroy,
        _ForwardIterator: CopyN<Ptr<_Tp>, T> + UnwrapRange<Ptr<_Tp>> + Distance,
        allocator<_Tp>: Allocate<_Tp>,
        __unwrap_iter_impl<_ForwardIterator>: Rewrap<_ForwardIterator, Ptr<_Tp>>,
    {
        self.__assign_with_size::<_ForwardIterator, T>(__first, __last, distance(__first, __last));
    }

    #[inline]
    pub unsafe fn assign_first_ptr(&self, __first: Ptr<_Tp>, __last: Ptr<_Tp>)
    where
        VectorConstructTransaction<_Tp, allocator<_Tp>, Self>: rt::Destroy,
        __copy_impl: CallWithFirst<Ptr<_Tp>, _Tp, Ptr<_Tp>>,
        Ptr<_Tp>: ConstructAtChunkSourceChunk<Ptr<_Tp>, Ptr<_Tp>, 0, 0, false> + DestroyAt<()>,
        allocator<_Tp>: Allocate<_Tp>,
    {
        self.__assign_with_size_ptr(__first, __last, distance(__first, __last));
    }

    #[inline]
    pub unsafe fn assign_first_2<_ForwardIterator: Copy, const N: usize>(
        &self,
        __first: _ForwardIterator,
        __last: _ForwardIterator,
    ) where
        VectorConstructTransaction<_Tp, allocator<_Tp>, Self>: rt::Destroy,
        _ForwardIterator: CopyN<Ptr<_Tp>, ()> + UnwrapRange<Ptr<_Tp>> + Distance,
        __unwrap_iter_impl<_ForwardIterator>: Rewrap<_ForwardIterator, Ptr<_Tp>>,
        allocator<_Tp>: Allocate<_Tp>,
    {
        self.__assign_with_size_2::<_ForwardIterator, N>(__first, __last, distance(__first, __last));
    }

    #[inline]
    pub unsafe fn assign_first_ptr_3(&self, __first: Ptr<_Tp>, __last: Ptr<_Tp>)
    where
        VectorConstructTransaction<_Tp, allocator<_Tp>, Self>: rt::Destroy,
        __copy_impl: CallWithFirst<Ptr<_Tp>, _Tp, Ptr<_Tp>>,
        Ptr<_Tp>: ConstructAtChunkSourceChunk<Ptr<_Tp>, Ptr<_Tp>, 0, 0, false>,
        allocator<_Tp>: Allocate<_Tp>,
    {
        self.__assign_with_size_ptr_3(__first, __last, distance(__first, __last));
    }

    ///
    /// [vector.modifiers], modifiers
    #[inline]
    pub unsafe fn push_back_copy_2(&self, __x: Ptr<_Tp>)
    where
        __split_buffer<_Tp>: rt::Destroy,
        Ptr<_Tp>: ConstructAtChunkSourceChunk<Ptr<_Tp>, Ptr<_Tp>, 0, 0, false>
            + ConstructAtChunkSourceChunk<Ptr<_Tp>, _Tp, 0, 0, false>
            + DestroyAt<()>,
        allocator<_Tp>: Allocate<_Tp>,
    {
        self.emplace_back_with_arg_2::<Ptr<_Tp>, _Tp>(__x);
    }

    #[inline]
    pub unsafe fn push_back_copy(&self, __x: _Tp)
    where
        __split_buffer<_Tp>: rt::Destroy,
        Ptr<_Tp>: ConstructAtChunkSourceChunk<_Tp, Ptr<_Tp>, 0, 0, false>,
        allocator<_Tp>: Allocate<_Tp>,
    {
        self.emplace_back_with_arg::<Ptr<_Tp>, _Tp>(__x);
    }

    #[inline]
    pub unsafe fn push_back_copy_3(&self, __x: Ptr<_Tp>)
    where
        __split_buffer<_Tp>: rt::Destroy,
        Ptr<_Tp>: ConstructAtChunkSourceChunk<Ptr<_Tp>, Ptr<_Tp>, 0, 0, false>,
        allocator<_Tp>: Allocate<_Tp>,
    {
        self.emplace_back_with_arg::<Ptr<_Tp>, Ptr<_Tp>>(__x);
    }

    #[inline]
    pub unsafe fn push_back_move(&self, __x: _Tp)
    where
        __split_buffer<_Tp>: rt::Destroy,
        Ptr<_Tp>: ConstructAtChunkSourceChunk<_Tp, _Tp, 0, 0, false>,
        allocator<_Tp>: Allocate<_Tp>,
    {
        self.emplace_back_with_arg::<_Tp, _Tp>(__x);
    }

    #[inline]
    pub unsafe fn push_back(&self, __x: Ptr<_Tp>)
    where
        __split_buffer<_Tp>: rt::Destroy,
        Ptr<_Tp>: ConstructAtChunkSourceChunk<Ptr<_Tp>, _Tp, 0, 0, false>,
        allocator<_Tp>: Allocate<_Tp>,
    {
        self.emplace_back_with_arg::<_Tp, Ptr<_Tp>>(__x);
    }

    #[inline]
    pub unsafe fn push_back_move_2(&self, __x: Ptr<_Tp>)
    where
        __split_buffer<_Tp>: rt::Destroy,
        Ptr<_Tp>: ConstructAtChunkSourceChunk<Ptr<_Tp>, _Tp, 0, 0, false> + DestroyAt<()>,
        allocator<_Tp>: Allocate<_Tp>,
    {
        self.emplace_back_with_arg_2::<_Tp, _Tp>(__x);
    }

    #[inline]
    pub unsafe fn insert_copy_with_last_ptr(
        &self,
        __position: __wrap_iter<Ptr<_Tp>>,
        __first: Ptr<_Tp>,
        __last: Ptr<_Tp>,
    ) -> __wrap_iter<Ptr<_Tp>>
    where
        VectorConstructTransaction<_Tp, allocator<_Tp>, Self>: rt::Destroy,
        __split_buffer<_Tp>: rt::Destroy,
        SplitBufferConstructTransaction<_Tp, allocator<_Tp>, __split_buffer<_Tp>>: rt::Destroy,
        Ptr<_Tp>: ConstructAtChunkSourceChunk<_Tp, _Tp, 0, 0, false>
            + MoveBackward
            + CopyN<Ptr<_Tp>, ()>
            + ConstructAtChunkSourceChunk<_Tp, Ptr<_Tp>, 0, 0, false>,
        allocator<_Tp>: Allocate<_Tp>,
    {
        self.__insert_with_size::<Ptr<_Tp>, ()>(__position, __first, __last, distance(__first, __last))
    }

    #[inline]
    pub unsafe fn insert_copy_with_last_wrap_iter<T: Copy>(
        &self,
        __position: __wrap_iter<Ptr<_Tp>>,
        __first: Ptr<T>,
        __last: Ptr<T>,
    ) -> __wrap_iter<Ptr<_Tp>>
    where
        VectorConstructTransaction<_Tp, allocator<_Tp>, Self>: rt::Destroy,
        SplitBufferConstructTransaction<_Tp, allocator<_Tp>, __split_buffer<_Tp>>: rt::Destroy,
        __split_buffer<_Tp>: rt::Destroy,
        Ptr<_Tp>: ConstructAtChunkSourceChunk<T, Ptr<T>, 0, 0, false>
            + ConstructAtChunkSourceChunk<_Tp, _Tp, 0, 0, false>
            + MoveBackward,
        allocator<_Tp>: Allocate<_Tp>,
    {
        self.__insert_with_size_2::<T>(__position, __first, __last, distance(__first, __last))
    }

    #[inline]
    pub unsafe fn insert_copy_with_last(
        &self,
        __position: __wrap_iter<Ptr<_Tp>>,
        __first: __wrap_iter<Ptr<_Tp>>,
        __last: __wrap_iter<Ptr<_Tp>>,
    ) -> __wrap_iter<Ptr<_Tp>>
    where
        VectorConstructTransaction<_Tp, allocator<_Tp>, Self>: rt::Destroy,
        __split_buffer<_Tp>: rt::Destroy,
        SplitBufferConstructTransaction<_Tp, allocator<_Tp>, __split_buffer<_Tp>>: rt::Destroy,
        Ptr<_Tp>: ConstructAtChunkSourceChunk<_Tp, _Tp, 0, 0, false>
            + MoveBackward
            + ConstructAtChunkSourceChunk<_Tp, Ptr<_Tp>, 0, 0, false>,
        __wrap_iter<Ptr<_Tp>>: CopyN<Ptr<_Tp>, ()>,
        allocator<_Tp>: Allocate<_Tp>,
    {
        self.__insert_with_size::<__wrap_iter<Ptr<_Tp>>, ()>(__position, __first, __last, distance(__first, __last))
    }

    #[inline]
    pub unsafe fn insert_copy_with_last_wrap_iter_ptr_2(
        &self,
        __position: __wrap_iter<Ptr<_Tp>>,
        __first: __wrap_iter<Ptr<_Tp>>,
        __last: __wrap_iter<Ptr<_Tp>>,
    ) -> __wrap_iter<Ptr<_Tp>>
    where
        VectorConstructTransaction<_Tp, allocator<_Tp>, Self>: rt::Destroy,
        SplitBufferConstructTransaction<_Tp, allocator<_Tp>, __split_buffer<_Tp>>: rt::Destroy,
        __split_buffer<_Tp>: rt::Destroy,
        Ptr<_Tp>: ConstructAtChunkSourceChunk<Ptr<_Tp>, Ptr<_Tp>, 0, 0, false>
            + ConstructAtChunkSourceChunk<Ptr<_Tp>, _Tp, 0, 0, false>,
        __move_backward_impl: CallWithFirstString<_Tp, Ptr<_Tp>>,
        __copy_impl: CallWithFirst<Ptr<_Tp>, _Tp, Ptr<_Tp>>,
        allocator<_Tp>: Allocate<_Tp>,
    {
        self.__insert_with_size_ptr_3(__position, __first, __last, distance(__first, __last))
    }

    #[inline]
    pub unsafe fn insert_copy_with_last_wrap_iter_ptr_4(
        &self,
        __position: __wrap_iter<Ptr<_Tp>>,
        __first: __wrap_iter<Ptr<_Tp>>,
        __last: __wrap_iter<Ptr<_Tp>>,
    ) -> __wrap_iter<Ptr<_Tp>>
    where
        VectorConstructTransaction<_Tp, allocator<_Tp>, Self>: rt::Destroy,
        SplitBufferConstructTransaction<_Tp, allocator<_Tp>, __split_buffer<_Tp>>: rt::Destroy,
        __split_buffer<_Tp>: rt::Destroy,
        Ptr<_Tp>: ConstructAtChunkSourceChunk<Ptr<_Tp>, _Tp, 0, 0, false>
            + MoveBackward
            + ConstructAtChunkSourceChunk<Ptr<_Tp>, Ptr<_Tp>, 0, 0, false>,
        __wrap_iter<Ptr<_Tp>>: CopyN<Ptr<_Tp>, ()>,
        allocator<_Tp>: Allocate<_Tp>,
    {
        self.__insert_with_size_ptr_4(__position, __first, __last, distance(__first, __last))
    }

    #[inline]
    pub unsafe fn insert_copy_with_last_move_iterator(
        &self,
        __position: __wrap_iter<Ptr<_Tp>>,
        __first: move_iterator<__wrap_iter<Ptr<_Tp>>>,
        __last: move_iterator<__wrap_iter<Ptr<_Tp>>>,
    ) -> __wrap_iter<Ptr<_Tp>>
    where
        VectorConstructTransaction<_Tp, allocator<_Tp>, Self>: rt::Destroy,
        SplitBufferConstructTransaction<_Tp, allocator<_Tp>, __split_buffer<_Tp>>: rt::Destroy,
        __split_buffer<_Tp>: rt::Destroy,
        Ptr<_Tp>: ConstructAtChunkSourceChunk<Ptr<_Tp>, _Tp, 0, 0, false> + DestroyAt<()>,
        __move_backward_impl: CallWithFirstString<_Tp, Ptr<_Tp>>,
        __copy_impl: CallWithFirst<move_iterator<__wrap_iter<Ptr<_Tp>>>, _Tp, Ptr<_Tp>>,
        allocator<_Tp>: Allocate<_Tp>,
    {
        self.__insert_with_size_wrap_iter(__position, __first, __last, distance(__first, __last))
    }

    #[inline]
    pub unsafe fn __init_with_size_2<_InputIterator: Copy, T: Copy>(
        &self,
        __first: _InputIterator,
        __last: _InputIterator,
        __n: usize,
    ) where
        VectorConstructTransaction<_Tp, allocator<_Tp>, Self>: rt::Destroy,
        allocator<_Tp>: Allocate<_Tp>,
        _InputIterator: UnwrapRange<T>,
        Ptr<allocator<_Tp>>: UninitializedAllocatorCopyImpl<T, _Tp, Ptr<_Tp>>,
    {
        rt::local!(__exception_guard_noexceptions<vector_destroy_vector<_Tp, allocator<_Tp>, Self>>, mut guard = __make_exception_guard::<vector_destroy_vector<_Tp, allocator<_Tp>, vector<_Tp, allocator<_Tp>>>, __exception_guard_noexceptions<vector_destroy_vector<_Tp, allocator<_Tp>, vector<_Tp, allocator<_Tp>>>>>(vector_destroy_vector::<_Tp, allocator<_Tp>, vector<_Tp, allocator<_Tp>>>::new(self.p())));
        if __n > 0 {
            self.__vallocate(__n);
            self.__construct_at_end_first::<_InputIterator, T>(__first, __last, __n);
        }
        guard.__complete();
    }

    #[inline]
    pub unsafe fn __init_with_size<_InputIterator: Copy>(
        &self,
        __first: _InputIterator,
        __last: _InputIterator,
        __n: usize,
    ) where
        VectorConstructTransaction<_Tp, allocator<_Tp>, Self>: rt::Destroy,
        allocator<_Tp>: Allocate<_Tp>,
        _InputIterator: UnwrapRange<Ptr<_Tp>>,
    {
        rt::local!(__exception_guard_noexceptions<vector_destroy_vector<_Tp, allocator<_Tp>, Self>>, mut guard = __make_exception_guard::<vector_destroy_vector<_Tp, allocator<_Tp>, vector<_Tp, allocator<_Tp>>>, __exception_guard_noexceptions<vector_destroy_vector<_Tp, allocator<_Tp>, vector<_Tp, allocator<_Tp>>>>>(vector_destroy_vector::<_Tp, allocator<_Tp>, vector<_Tp, allocator<_Tp>>>::new(self.p())));
        if __n > 0 {
            self.__vallocate(__n);
            self.__construct_at_end_first_3::<_InputIterator>(__first, __last, __n);
        }
        guard.__complete();
    }

    #[inline]
    pub unsafe fn __init_with_size_ptr_2(&self, __first: Ptr<_Tp>, __last: Ptr<_Tp>, __n: usize)
    where
        VectorConstructTransaction<_Tp, allocator<_Tp>, Self>: rt::Destroy,
        allocator<_Tp>: Allocate<_Tp>,
        Ptr<_Tp>: ConstructAtJsonObject<Ptr<_Tp>, Ptr<_Tp>>,
    {
        rt::local!(__exception_guard_noexceptions<vector_destroy_vector<_Tp, allocator<_Tp>, Self>>, mut guard = __make_exception_guard::<vector_destroy_vector<_Tp, allocator<_Tp>, vector<_Tp, allocator<_Tp>>>, __exception_guard_noexceptions<vector_destroy_vector<_Tp, allocator<_Tp>, vector<_Tp, allocator<_Tp>>>>>(vector_destroy_vector::<_Tp, allocator<_Tp>, vector<_Tp, allocator<_Tp>>>::new(self.p())));
        if __n > 0 {
            self.__vallocate(__n);
            self.__construct_at_end_first_ptr(__first, __last, __n);
        }
        guard.__complete();
    }

    #[inline]
    pub unsafe fn __init_with_size_3<_InputIterator: Copy, T: Copy>(
        &self,
        __first: _InputIterator,
        __last: _InputIterator,
        __n: usize,
    ) where
        VectorConstructTransaction<_Tp, allocator<_Tp>, Self>: rt::Destroy,
        allocator<_Tp>: Allocate<_Tp>,
        _InputIterator: UnwrapRange<Ptr<T>>,
        Ptr<_Tp>: ConstructAtChunkSourceChunk<T, Ptr<T>, 0, 0, false>,
    {
        rt::local!(__exception_guard_noexceptions<vector_destroy_vector<_Tp, allocator<_Tp>, Self>>, mut guard = __make_exception_guard::<vector_destroy_vector<_Tp, allocator<_Tp>, vector<_Tp, allocator<_Tp>>>, __exception_guard_noexceptions<vector_destroy_vector<_Tp, allocator<_Tp>, vector<_Tp, allocator<_Tp>>>>>(vector_destroy_vector::<_Tp, allocator<_Tp>, vector<_Tp, allocator<_Tp>>>::new(self.p())));
        if __n > 0 {
            self.__vallocate(__n);
            self.__construct_at_end_first_2::<_InputIterator, T>(__first, __last, __n);
        }
        guard.__complete();
    }

    #[inline]
    pub unsafe fn __init_with_size_ptr<const N: usize>(&self, __first: Ptr<_Tp>, __last: Ptr<_Tp>, __n: usize)
    where
        VectorConstructTransaction<_Tp, allocator<_Tp>, Self>: rt::Destroy,
        allocator<_Tp>: Allocate<_Tp>,
    {
        rt::local!(__exception_guard_noexceptions<vector_destroy_vector<_Tp, allocator<_Tp>, Self>>, mut guard = __make_exception_guard::<vector_destroy_vector<_Tp, allocator<_Tp>, vector<_Tp, allocator<_Tp>>>, __exception_guard_noexceptions<vector_destroy_vector<_Tp, allocator<_Tp>, vector<_Tp, allocator<_Tp>>>>>(vector_destroy_vector::<_Tp, allocator<_Tp>, vector<_Tp, allocator<_Tp>>>::new(self.p())));
        if __n > 0 {
            self.__vallocate(__n);
            self.__construct_at_end_first_4::<_, N>(__first, __last, __n);
        }
        guard.__complete();
    }

    #[inline]
    pub unsafe fn assign_value(&self, __x: Ptr<Self>) -> Ptr<Self>
    where
        VectorConstructTransaction<_Tp, allocator<_Tp>, Self>: rt::Destroy,
        Ptr<_Tp>: CopyN<Ptr<_Tp>, ()>,
        allocator<_Tp>: Allocate<_Tp>,
    {
        if self.p() != __x {
            self.assign_first::<Ptr<_Tp>, ()>(__x.__layout.__begin_ptr(), __x.__layout.__end_ptr());
        }
        self.p()
    }

    #[inline]
    pub unsafe fn assign_value_vector(&self, __x: Ptr<Self>) -> Ptr<Self>
    where
        VectorConstructTransaction<_Tp, allocator<_Tp>, Self>: rt::Destroy,
        __copy_impl: CallWithFirst<Ptr<_Tp>, _Tp, Ptr<_Tp>>,
        Ptr<_Tp>: ConstructAtChunkSourceChunk<Ptr<_Tp>, Ptr<_Tp>, 0, 0, false> + DestroyAt<()>,
        allocator<_Tp>: Allocate<_Tp>,
    {
        if self.p() != __x {
            self.assign_first_ptr(__x.__layout.__begin_ptr(), __x.__layout.__end_ptr());
        }
        self.p()
    }

    #[inline]
    pub unsafe fn __assign_with_size<_Iterator: Copy, T: Copy>(&self, __first: _Iterator, __last: _Iterator, __n: isize)
    where
        VectorConstructTransaction<_Tp, allocator<_Tp>, Self>: rt::Destroy,
        _Iterator: CopyN<Ptr<_Tp>, T> + UnwrapRange<Ptr<_Tp>>,
        allocator<_Tp>: Allocate<_Tp>,
        __unwrap_iter_impl<_Iterator>: Rewrap<_Iterator, Ptr<_Tp>>,
    {
        let new_size = __n as usize;
        if new_size <= self.capacity() {
            let size = self.size();
            if new_size > size {
                let mid = <_Iterator as CopyN<Ptr<_Tp>, T>>::__copy_n(
                    __first,
                    size as isize,
                    self.__layout.__begin_ptr_mut(),
                )
                .__in;
                self.__construct_at_end_first_3::<_Iterator>(mid, __last, new_size.wrapping_sub(size));
            } else {
                let m = __copy_2::<_, _, _Tp>(__first, __last, self.__layout.__begin_ptr_mut()).__out;
                self.__destruct_at_end(m);
            }
        } else {
            self.__vdeallocate();
            self.__vallocate(self.__recommend(new_size));
            self.__construct_at_end_first_3::<_Iterator>(__first, __last, new_size);
        }
    }

    #[inline]
    pub unsafe fn __assign_with_size_ptr(&self, __first: Ptr<_Tp>, __last: Ptr<_Tp>, __n: isize)
    where
        VectorConstructTransaction<_Tp, allocator<_Tp>, Self>: rt::Destroy,
        __copy_impl: CallWithFirst<Ptr<_Tp>, _Tp, Ptr<_Tp>>,
        Ptr<_Tp>: ConstructAtChunkSourceChunk<Ptr<_Tp>, Ptr<_Tp>, 0, 0, false> + DestroyAt<()>,
        allocator<_Tp>: Allocate<_Tp>,
    {
        let new_size = __n as usize;
        if new_size <= self.capacity() {
            let size = self.size();
            if new_size > size {
                let mid = __copy_n_ptr(__first, size as isize, self.__layout.__begin_ptr_mut()).__in;
                self.__construct_at_end_first(mid, __last, new_size.wrapping_sub(size));
            } else {
                let m = __copy_ptr::<_, _, _, __unwrap_iter_impl<Ptr<_Tp>>>(
                    __first,
                    __last,
                    self.__layout.__begin_ptr_mut(),
                )
                .__out;
                self.__destruct_at_end_ptr(m);
            }
        } else {
            self.__vdeallocate_2();
            self.__vallocate(self.__recommend(new_size));
            self.__construct_at_end_first(__first, __last, new_size);
        }
    }

    #[inline]
    pub unsafe fn __assign_with_size_2<_Iterator: Copy, const N: usize>(
        &self,
        __first: _Iterator,
        __last: _Iterator,
        __n: isize,
    ) where
        VectorConstructTransaction<_Tp, allocator<_Tp>, Self>: rt::Destroy,
        _Iterator: CopyN<Ptr<_Tp>, ()> + UnwrapRange<Ptr<_Tp>>,
        __unwrap_iter_impl<_Iterator>: Rewrap<_Iterator, Ptr<_Tp>>,
        allocator<_Tp>: Allocate<_Tp>,
    {
        let new_size = __n as usize;
        if new_size <= self.capacity() {
            let size = self.size();
            if new_size > size {
                let mid = <_Iterator as CopyN<Ptr<_Tp>, ()>>::__copy_n(
                    __first,
                    size as isize,
                    self.__layout.__begin_ptr_mut(),
                )
                .__in;
                self.__construct_at_end_first_4::<_Iterator, N>(mid, __last, new_size.wrapping_sub(size));
            } else {
                let m = __copy_ptr_2::<_, _, N>(__first, __last, self.__layout.__begin_ptr_mut()).__out;
                self.__destruct_at_end(m);
            }
        } else {
            self.__vdeallocate();
            self.__vallocate(self.__recommend(new_size));
            self.__construct_at_end_first_4::<_Iterator, N>(__first, __last, new_size);
        }
    }

    #[inline]
    pub unsafe fn __assign_with_size_ptr_3(&self, __first: Ptr<_Tp>, __last: Ptr<_Tp>, __n: isize)
    where
        VectorConstructTransaction<_Tp, allocator<_Tp>, Self>: rt::Destroy,
        __copy_impl: CallWithFirst<Ptr<_Tp>, _Tp, Ptr<_Tp>>,
        Ptr<_Tp>: ConstructAtChunkSourceChunk<Ptr<_Tp>, Ptr<_Tp>, 0, 0, false>,
        allocator<_Tp>: Allocate<_Tp>,
    {
        let new_size = __n as usize;
        if new_size <= self.capacity() {
            let size = self.size();
            if new_size > size {
                let mid = __copy_n_ptr(__first, size as isize, self.__layout.__begin_ptr_mut()).__in;
                self.__construct_at_end_first(mid, __last, new_size.wrapping_sub(size));
            } else {
                let m = __copy_ptr::<_, _, _, __unwrap_iter_impl<Ptr<_Tp>>>(
                    __first,
                    __last,
                    self.__layout.__begin_ptr_mut(),
                )
                .__out;
                self.__destruct_at_end(m);
            }
        } else {
            self.__vdeallocate();
            self.__vallocate(self.__recommend(new_size));
            self.__construct_at_end_first(__first, __last, new_size);
        }
    }

    #[inline]
    pub unsafe fn assign_usize(&self, __n: usize, __u: Ptr<_Tp>)
    where
        VectorConstructTransaction<_Tp, allocator<_Tp>, Self>: rt::Destroy,
        Ptr<_Tp>: ConstructAtChunkSourceChunk<_Tp, Ptr<_Tp>, 0, 0, false>,
        allocator<_Tp>: Allocate<_Tp>,
    {
        if __n <= self.capacity() {
            let s = self.size();
            fill_n(self.__layout.__begin_ptr_mut(), __n.min(s), __u);
            if __n > s {
                self.__construct_at_end_with_value(__n.wrapping_sub(s), __u);
            } else {
                self.__destruct_at_end(self.__layout.__begin_ptr_mut().add(__n));
            }
        } else {
            self.__vdeallocate();
            self.__vallocate(self.__recommend(__n));
            self.__construct_at_end_with_value(__n, __u);
        }
    }

    #[inline]
    pub unsafe fn reserve(&self, __n: usize)
    where
        __split_buffer<_Tp>: rt::Destroy,
        allocator<_Tp>: Allocate<_Tp>,
    {
        if __n > self.capacity() {
            if __n > self.max_size() {
                Self::__throw_length_error();
            }
            rt::scoped!(
                __split_buffer<_Tp>,
                v = __split_buffer::<_Tp>::new(__n, self.size(), *self.__layout.__alloc_mut())
            );
            self.__layout.__relocate(v.p());
        }
    }

    #[inline]
    pub unsafe fn reserve_2(&self, __n: usize)
    where
        __split_buffer<_Tp>: rt::Destroy,
        allocator<_Tp>: Allocate<_Tp>,
        Ptr<_Tp>: ConstructAtChunkSourceChunk<Ptr<_Tp>, _Tp, 0, 0, false> + DestroyAt<()>,
    {
        if __n > self.capacity() {
            if __n > self.max_size() {
                Self::__throw_length_error();
            }
            rt::scoped!(
                __split_buffer<_Tp>,
                v = __split_buffer::<_Tp>::new(__n, self.size(), *self.__layout.__alloc_mut())
            );
            self.__layout.__relocate_split_buffer_ref(v.p());
        }
    }

    #[inline]
    pub unsafe fn shrink_to_fit(&self)
    where
        __split_buffer<_Tp>: rt::Destroy,
        allocator<_Tp>: Allocate<_Tp>,
    {
        if self.capacity() > self.size() {
            rt::scoped!(
                __split_buffer<_Tp>,
                v = __split_buffer::<_Tp>::new(self.size(), self.size(), *self.__layout.__alloc_mut())
            );
            // The Standard mandates shrink_to_fit() does not increase the capacity.
            // With equal capacity keep the existing buffer. This avoids extra work
            // due to swapping the elements.
            if v.capacity() < self.capacity() {
                self.__layout.__relocate(v.p());
            }
        }
    }

    #[inline(never)]
    pub unsafe fn __emplace_back_slow_path_with_arg_4<_Args0: Copy, T: Copy>(&self, __args: T) -> Ptr<_Tp>
    where
        __split_buffer<_Tp>: rt::Destroy,
        allocator<_Tp>: Allocate<_Tp>,
        Ptr<_Tp>: ConstructAtChunkSourceChunk<T, _Args0, 0, 0, false>,
    {
        rt::scoped!(
            __split_buffer<_Tp>,
            v = __split_buffer::<_Tp>::new(
                self.__recommend(self.size().wrapping_add(1)),
                self.size(),
                *self.__layout.__alloc_mut()
            )
        );
        //    __v.emplace_back(std::forward<_Args>(__args)...);
        let mut end = v.end();
        allocator_traits::<allocator<_Tp>>::construct_with_arg::<_, _Args0, _, _, 0, 0, false>(
            *self.__layout.__alloc_mut(),
            end,
            __args,
        );
        end = end.add(1);
        v.__set_sentinel(end);
        self.__layout.__relocate(v.p());
        end
    }

    #[inline(never)]
    pub unsafe fn __emplace_back_slow_path_with_arg_5<_Args0: Copy, T: Copy>(&self, __args: Ptr<T>) -> Ptr<_Tp>
    where
        __split_buffer<_Tp>: rt::Destroy,
        allocator<_Tp>: Allocate<_Tp>,
        Ptr<_Tp>: ConstructAtChunkSourceChunk<Ptr<T>, _Args0, 0, 0, false>
            + ConstructAtChunkSourceChunk<Ptr<_Tp>, _Tp, 0, 0, false>
            + DestroyAt<()>,
    {
        rt::scoped!(
            __split_buffer<_Tp>,
            v = __split_buffer::<_Tp>::new(
                self.__recommend(self.size().wrapping_add(1)),
                self.size(),
                *self.__layout.__alloc_mut()
            )
        );
        //    __v.emplace_back(std::forward<_Args>(__args)...);
        let mut end = v.end();
        allocator_traits::<allocator<_Tp>>::construct_with_arg::<_, _Args0, _, _, 0, 0, false>(
            *self.__layout.__alloc_mut(),
            end,
            __args,
        );
        end = end.add(1);
        v.__set_sentinel(end);
        self.__layout.__relocate_split_buffer_ref(v.p());
        end
    }

    #[inline(never)]
    pub unsafe fn __emplace_back_slow_path_3(&self) -> Ptr<_Tp>
    where
        __split_buffer<_Tp>: rt::Destroy,
        allocator<_Tp>: Allocate<_Tp>,
        Ptr<_Tp>: ConstructAt + ConstructAtChunkSourceChunk<Ptr<_Tp>, _Tp, 0, 0, false> + DestroyAt<()>,
    {
        rt::scoped!(
            __split_buffer<_Tp>,
            v = __split_buffer::<_Tp>::new(
                self.__recommend(self.size().wrapping_add(1)),
                self.size(),
                *self.__layout.__alloc_mut()
            )
        );
        //    __v.emplace_back(std::forward<_Args>(__args)...);
        let mut end = v.end();
        allocator_traits::<allocator<_Tp>>::construct::<_Tp, allocator<_Tp>>(*self.__layout.__alloc_mut(), end);
        end = end.add(1);
        v.__set_sentinel(end);
        self.__layout.__relocate_split_buffer_ref(v.p());
        end
    }

    #[inline(never)]
    pub unsafe fn __emplace_back_slow_path(&self) -> Ptr<_Tp>
    where
        __split_buffer<_Tp>: rt::Destroy,
        allocator<_Tp>: Allocate<_Tp>,
        Ptr<_Tp>: ConstructAtType + ConstructAtChunkSourceChunk<Ptr<_Tp>, _Tp, 0, 0, false> + DestroyAt<()>,
    {
        rt::scoped!(
            __split_buffer<_Tp>,
            v = __split_buffer::<_Tp>::new(
                self.__recommend(self.size().wrapping_add(1)),
                self.size(),
                *self.__layout.__alloc_mut()
            )
        );
        //    __v.emplace_back(std::forward<_Args>(__args)...);
        let mut end = v.end();
        allocator_traits::<allocator<_Tp>>::construct_allocator_ref(*self.__layout.__alloc_mut(), end);
        end = end.add(1);
        v.__set_sentinel(end);
        self.__layout.__relocate_split_buffer_ref(v.p());
        end
    }

    #[inline(never)]
    pub unsafe fn __emplace_back_slow_path_with_arg_3<_Args0: Copy, T: Copy>(&self, __args: Ptr<T>) -> Ptr<_Tp>
    where
        __split_buffer<_Tp>: rt::Destroy,
        allocator<_Tp>: Allocate<_Tp>,
        Ptr<_Tp>: ConstructAtChunkSourceChunk<T, _Args0, 0, 0, false>
            + ConstructAtChunkSourceChunk<Ptr<_Tp>, _Tp, 0, 0, false>
            + DestroyAt<()>,
    {
        rt::scoped!(
            __split_buffer<_Tp>,
            v = __split_buffer::<_Tp>::new(
                self.__recommend(self.size().wrapping_add(1)),
                self.size(),
                *self.__layout.__alloc_mut()
            )
        );
        //    __v.emplace_back(std::forward<_Args>(__args)...);
        let mut end = v.end();
        allocator_traits::<allocator<_Tp>>::construct_with_arg::<_, _Args0, _, _, 0, 0, false>(
            *self.__layout.__alloc_mut(),
            end,
            *__args,
        );
        end = end.add(1);
        v.__set_sentinel(end);
        self.__layout.__relocate_split_buffer_ref(v.p());
        end
    }

    #[inline(never)]
    pub unsafe fn __emplace_back_slow_path_with_arg_10<_Args0: Copy>(&self, __args: Ptr<_Tp>) -> Ptr<_Tp>
    where
        __split_buffer<_Tp>: rt::Destroy,
        allocator<_Tp>: Allocate<_Tp>,
        Ptr<_Tp>: ConstructAtChunkSourceChunk<Ptr<_Tp>, _Args0, 0, 0, false>
            + ConstructAtChunkSourceChunk<Ptr<_Tp>, _Tp, 0, 0, false>,
    {
        rt::scoped!(
            __split_buffer<_Tp>,
            v = __split_buffer::<_Tp>::new(
                self.__recommend(self.size().wrapping_add(1)),
                self.size(),
                *self.__layout.__alloc_mut()
            )
        );
        //    __v.emplace_back(std::forward<_Args>(__args)...);
        let mut end = v.end();
        allocator_traits::<allocator<_Tp>>::construct_with_arg::<_, _Args0, _, _, 0, 0, false>(
            *self.__layout.__alloc_mut(),
            end,
            __args,
        );
        end = end.add(1);
        v.__set_sentinel(end);
        self.__layout.__relocate_split_buffer_ref_2(v.p());
        end
    }

    #[inline(never)]
    pub unsafe fn __emplace_back_slow_path_with_arg_2<_Args0: Copy>(&self, __args: Ptr<_Tp>) -> Ptr<_Tp>
    where
        __split_buffer<_Tp>: rt::Destroy,
        allocator<_Tp>: Allocate<_Tp>,
        Ptr<_Tp>: ConstructAtJsonObject<Ptr<_Tp>, _Args0> + DestroyAt<()> + ConstructAtJsonObject<Ptr<_Tp>, _Tp>,
    {
        rt::scoped!(
            __split_buffer<_Tp>,
            v = __split_buffer::<_Tp>::new(
                self.__recommend(self.size().wrapping_add(1)),
                self.size(),
                *self.__layout.__alloc_mut()
            )
        );
        //    __v.emplace_back(std::forward<_Args>(__args)...);
        let mut end = v.end();
        allocator_traits::<allocator<_Tp>>::construct_with_arg_2::<_, _Args0, _, _>(
            *self.__layout.__alloc_mut(),
            end,
            __args,
        );
        end = end.add(1);
        v.__set_sentinel(end);
        self.__layout.__relocate_split_buffer_ref_4(v.p());
        end
    }

    #[inline(never)]
    pub unsafe fn __emplace_back_slow_path_2(&self) -> Ptr<_Tp>
    where
        __split_buffer<_Tp>: rt::Destroy,
        allocator<_Tp>: Allocate<_Tp>,
        Ptr<_Tp>: ConstructAt,
    {
        rt::scoped!(
            __split_buffer<_Tp>,
            v = __split_buffer::<_Tp>::new(
                self.__recommend(self.size().wrapping_add(1)),
                self.size(),
                *self.__layout.__alloc_mut()
            )
        );
        //    __v.emplace_back(std::forward<_Args>(__args)...);
        let mut end = v.end();
        allocator_traits::<allocator<_Tp>>::construct::<_Tp, allocator<_Tp>>(*self.__layout.__alloc_mut(), end);
        end = end.add(1);
        v.__set_sentinel(end);
        self.__layout.__relocate(v.p());
        end
    }

    #[inline(never)]
    pub unsafe fn __emplace_back_slow_path_ref_ref_2<T: Copy, U: Copy>(
        &self,
        __args: Ptr<T>,
        __args_2: Ptr<U>,
    ) -> Ptr<_Tp>
    where
        __split_buffer<_Tp>: rt::Destroy,
        allocator<_Tp>: Allocate<_Tp>,
        _Tp: NewWithObject<T, U>,
        Ptr<_Tp>: ConstructAtChunkSourceChunk<Ptr<_Tp>, _Tp, 0, 0, false> + DestroyAt<()>,
    {
        rt::scoped!(
            __split_buffer<_Tp>,
            v = __split_buffer::<_Tp>::new(
                self.__recommend(self.size().wrapping_add(1)),
                self.size(),
                *self.__layout.__alloc_mut()
            )
        );
        //    __v.emplace_back(std::forward<_Args>(__args)...);
        let mut end = v.end();
        allocator_traits::<allocator<_Tp>>::construct_with_2_args_ref(
            *self.__layout.__alloc_mut(),
            end,
            *__args,
            *__args_2,
        );
        end = end.add(1);
        v.__set_sentinel(end);
        self.__layout.__relocate_split_buffer_ref(v.p());
        end
    }

    #[inline(never)]
    pub unsafe fn __emplace_back_slow_path_with_3_args<T: Copy, U: Copy, V: Copy>(
        &self,
        __args: T,
        __args_2: U,
        __args_3: V,
    ) -> Ptr<_Tp>
    where
        __split_buffer<_Tp>: rt::Destroy,
        allocator<_Tp>: Allocate<_Tp>,
        _Tp: NewWith3Values<T, U, V>,
    {
        rt::scoped!(
            __split_buffer<_Tp>,
            v = __split_buffer::<_Tp>::new(
                self.__recommend(self.size().wrapping_add(1)),
                self.size(),
                *self.__layout.__alloc_mut()
            )
        );
        //    __v.emplace_back(std::forward<_Args>(__args)...);
        let mut end = v.end();
        allocator_traits::<allocator<_Tp>>::construct_with_3_args(
            *self.__layout.__alloc_mut(),
            end,
            __args,
            __args_2,
            __args_3,
        );
        end = end.add(1);
        v.__set_sentinel(end);
        self.__layout.__relocate(v.p());
        end
    }

    #[inline(never)]
    pub unsafe fn __emplace_back_slow_path_with_2_args<_Args0: Copy, _Args1: Copy, T: Copy, U: Copy>(
        &self,
        __args: T,
        __args_2: U,
    ) -> Ptr<_Tp>
    where
        __split_buffer<_Tp>: rt::Destroy,
        allocator<_Tp>: Allocate<_Tp>,
        _Tp: New<T, U, _Args0, _Args1>,
    {
        rt::scoped!(
            __split_buffer<_Tp>,
            v = __split_buffer::<_Tp>::new(
                self.__recommend(self.size().wrapping_add(1)),
                self.size(),
                *self.__layout.__alloc_mut()
            )
        );
        //    __v.emplace_back(std::forward<_Args>(__args)...);
        let mut end = v.end();
        allocator_traits::<allocator<_Tp>>::construct_with_2_args::<_, _Args0, _Args1, _, _, _>(
            *self.__layout.__alloc_mut(),
            end,
            __args,
            __args_2,
        );
        end = end.add(1);
        v.__set_sentinel(end);
        self.__layout.__relocate(v.p());
        end
    }

    #[inline(never)]
    pub unsafe fn __emplace_back_slow_path_with_arg<_Args0: Copy, T: Copy>(&self, __args: Ptr<T>) -> Ptr<_Tp>
    where
        __split_buffer<_Tp>: rt::Destroy,
        allocator<_Tp>: Allocate<_Tp>,
        Ptr<_Tp>: ConstructAtChunkSourceChunk<T, _Args0, 0, 0, false>,
    {
        rt::scoped!(
            __split_buffer<_Tp>,
            v = __split_buffer::<_Tp>::new(
                self.__recommend(self.size().wrapping_add(1)),
                self.size(),
                *self.__layout.__alloc_mut()
            )
        );
        //    __v.emplace_back(std::forward<_Args>(__args)...);
        let mut end = v.end();
        allocator_traits::<allocator<_Tp>>::construct_with_arg::<_, _Args0, _, _, 0, 0, false>(
            *self.__layout.__alloc_mut(),
            end,
            *__args,
        );
        end = end.add(1);
        v.__set_sentinel(end);
        self.__layout.__relocate(v.p());
        end
    }

    #[inline(never)]
    pub unsafe fn __emplace_back_slow_path_with_2_args_2<T: Copy, U: Copy>(&self, __args: T, __args_2: U) -> Ptr<_Tp>
    where
        __split_buffer<_Tp>: rt::Destroy,
        allocator<_Tp>: Allocate<_Tp>,
        _Tp: NewWithObject<T, U>,
    {
        rt::scoped!(
            __split_buffer<_Tp>,
            v = __split_buffer::<_Tp>::new(
                self.__recommend(self.size().wrapping_add(1)),
                self.size(),
                *self.__layout.__alloc_mut()
            )
        );
        //    __v.emplace_back(std::forward<_Args>(__args)...);
        let mut end = v.end();
        allocator_traits::<allocator<_Tp>>::construct_with_2_args_ref(
            *self.__layout.__alloc_mut(),
            end,
            __args,
            __args_2,
        );
        end = end.add(1);
        v.__set_sentinel(end);
        self.__layout.__relocate(v.p());
        end
    }

    #[inline(never)]
    pub unsafe fn __emplace_back_slow_path_with_3_args_2<
        _Args0: Copy,
        _Args1: Copy,
        _Args2: Copy,
        T: Copy,
        U: Copy,
        V: Copy,
    >(
        &self,
        __args: T,
        __args_2: U,
        __args_3: V,
    ) -> Ptr<_Tp>
    where
        __split_buffer<_Tp>: rt::Destroy,
        allocator<_Tp>: Allocate<_Tp>,
        allocator_traits<allocator<_Tp>>: Construct<_Tp, T, U, V, _Args0, _Args1, _Args2>,
    {
        rt::scoped!(
            __split_buffer<_Tp>,
            v = __split_buffer::<_Tp>::new(
                self.__recommend(self.size().wrapping_add(1)),
                self.size(),
                *self.__layout.__alloc_mut()
            )
        );
        //    __v.emplace_back(std::forward<_Args>(__args)...);
        let mut end = v.end();
        <allocator_traits<allocator<_Tp>> as Construct<_Tp, T, U, V, _Args0, _Args1, _Args2>>::construct(
            *self.__layout.__alloc_mut(),
            end,
            __args,
            __args_2,
            __args_3,
        );
        end = end.add(1);
        v.__set_sentinel(end);
        self.__layout.__relocate(v.p());
        end
    }

    #[inline(never)]
    pub unsafe fn __emplace_back_slow_path_with_2_args_4<T: Copy, U: Copy>(
        &self,
        __args: Ptr<T>,
        __args_2: Ptr<U>,
    ) -> Ptr<_Tp>
    where
        __split_buffer<_Tp>: rt::Destroy,
        allocator<_Tp>: Allocate<_Tp>,
        _Tp: NewWithObject<T, Ptr<U>>,
        Ptr<_Tp>: ConstructAtChunkSourceChunk<Ptr<_Tp>, _Tp, 0, 0, false> + DestroyAt<()>,
    {
        rt::scoped!(
            __split_buffer<_Tp>,
            v = __split_buffer::<_Tp>::new(
                self.__recommend(self.size().wrapping_add(1)),
                self.size(),
                *self.__layout.__alloc_mut()
            )
        );
        //    __v.emplace_back(std::forward<_Args>(__args)...);
        let mut end = v.end();
        allocator_traits::<allocator<_Tp>>::construct_with_2_args_ref(
            *self.__layout.__alloc_mut(),
            end,
            *__args,
            __args_2,
        );
        end = end.add(1);
        v.__set_sentinel(end);
        self.__layout.__relocate_split_buffer_ref(v.p());
        end
    }

    #[inline(never)]
    pub unsafe fn __emplace_back_slow_path_4<T: Copy, U: Copy, V: Copy>(
        &self,
        __args: Ptr<T>,
        __args_2: Ptr<U>,
        __args_3: Ptr<V>,
    ) -> Ptr<_Tp>
    where
        __split_buffer<_Tp>: rt::Destroy,
        allocator<_Tp>: Allocate<_Tp>,
        Ptr<_Tp>: ConstructAtFn<Ptr<T>, Ptr<U>, Ptr<V>, Ptr<T>, Ptr<U>, Ptr<V>>
            + ConstructAtChunkSourceChunk<Ptr<_Tp>, _Tp, 0, 0, false>
            + DestroyAt<()>,
    {
        rt::scoped!(
            __split_buffer<_Tp>,
            v = __split_buffer::<_Tp>::new(
                self.__recommend(self.size().wrapping_add(1)),
                self.size(),
                *self.__layout.__alloc_mut()
            )
        );
        //    __v.emplace_back(std::forward<_Args>(__args)...);
        let mut end = v.end();
        allocator_traits::<allocator<_Tp>>::construct_with_3_args_allocator_ref_2::<
            _Tp,
            Ptr<T>,
            Ptr<U>,
            Ptr<V>,
            Ptr<T>,
            Ptr<U>,
            Ptr<V>,
        >(*self.__layout.__alloc_mut(), end, __args, __args_2, __args_3);
        end = end.add(1);
        v.__set_sentinel(end);
        self.__layout.__relocate_split_buffer_ref(v.p());
        end
    }

    #[inline(never)]
    pub unsafe fn __emplace_back_slow_path_ref<_Args1: Copy, _Args2: Copy, T: Copy, U: Copy>(
        &self,
        __args: Ptr<T>,
        __args_2: Ptr<U>,
        __args_3: Ptr<_Args2>,
    ) -> Ptr<_Tp>
    where
        __split_buffer<_Tp>: rt::Destroy,
        allocator<_Tp>: Allocate<_Tp>,
        Ptr<_Tp>: ConstructAtFn<T, U, Ptr<_Args2>, Ptr<T>, _Args1, _Args2>
            + ConstructAtChunkSourceChunk<Ptr<_Tp>, _Tp, 0, 0, false>
            + DestroyAt<()>,
    {
        rt::scoped!(
            __split_buffer<_Tp>,
            v = __split_buffer::<_Tp>::new(
                self.__recommend(self.size().wrapping_add(1)),
                self.size(),
                *self.__layout.__alloc_mut()
            )
        );
        //    __v.emplace_back(std::forward<_Args>(__args)...);
        let mut end = v.end();
        allocator_traits::<allocator<_Tp>>::construct_with_3_args_allocator_ref_2::<
            _Tp,
            Ptr<T>,
            _Args1,
            _Args2,
            T,
            U,
            Ptr<_Args2>,
        >(*self.__layout.__alloc_mut(), end, *__args, *__args_2, __args_3);
        end = end.add(1);
        v.__set_sentinel(end);
        self.__layout.__relocate_split_buffer_ref(v.p());
        end
    }

    #[inline(never)]
    pub unsafe fn __emplace_back_slow_path_ref_2<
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
        &self,
        __args: T,
        __args_2: U,
        __args_3: V,
        __args_4: W,
        __args_5: X,
    ) -> Ptr<_Tp>
    where
        __split_buffer<_Tp>: rt::Destroy,
        allocator<_Tp>: Allocate<_Tp>,
        allocator_traits<allocator<_Tp>>:
            ConstructRelativeDateTimeFormatter<_Tp, T, U, V, W, X, _Args0, _Args1, Ptr<V>, _Args3, _Args4>,
    {
        rt::scoped!(
            __split_buffer<_Tp>,
            v = __split_buffer::<_Tp>::new(
                self.__recommend(self.size().wrapping_add(1)),
                self.size(),
                *self.__layout.__alloc_mut()
            )
        );
        //    __v.emplace_back(std::forward<_Args>(__args)...);
        let mut end = v.end();
        <allocator_traits<allocator<_Tp>> as ConstructRelativeDateTimeFormatter<
            _Tp,
            T,
            U,
            V,
            W,
            X,
            _Args0,
            _Args1,
            Ptr<V>,
            _Args3,
            _Args4,
        >>::construct(*self.__layout.__alloc_mut(), end, __args, __args_2, __args_3, __args_4, __args_5);
        end = end.add(1);
        v.__set_sentinel(end);
        self.__layout.__relocate(v.p());
        end
    }

    #[inline(never)]
    pub unsafe fn __emplace_back_slow_path_ref_ref<T: Copy, U: Copy, V: Copy, W: Copy>(
        &self,
        __args: T,
        __args_2: U,
        __args_3: V,
        __args_4: W,
    ) -> Ptr<_Tp>
    where
        __split_buffer<_Tp>: rt::Destroy,
        allocator<_Tp>: Allocate<_Tp>,
        _Tp: NewWithIsolateAndState<T, U, V, W>,
    {
        rt::scoped!(
            __split_buffer<_Tp>,
            v = __split_buffer::<_Tp>::new(
                self.__recommend(self.size().wrapping_add(1)),
                self.size(),
                *self.__layout.__alloc_mut()
            )
        );
        //    __v.emplace_back(std::forward<_Args>(__args)...);
        let mut end = v.end();
        allocator_traits::<allocator<_Tp>>::construct_with_4_args(
            *self.__layout.__alloc_mut(),
            end,
            __args,
            __args_2,
            __args_3,
            __args_4,
        );
        end = end.add(1);
        v.__set_sentinel(end);
        self.__layout.__relocate(v.p());
        end
    }

    #[inline]
    pub unsafe fn emplace_back_with_arg<_Args0: Copy, T: Copy>(&self, __args: T) -> Ptr<_Tp>
    where
        __split_buffer<_Tp>: rt::Destroy,
        Ptr<_Tp>: ConstructAtChunkSourceChunk<T, _Args0, 0, 0, false>,
        allocator<_Tp>: Allocate<_Tp>,
    {
        if self.size() != self.capacity() {
            allocator_traits::<allocator<_Tp>>::construct_with_arg::<_, _Args0, _, _, 0, 0, false>(
                *self.__layout.__alloc_mut(),
                self.__layout.__end_ptr_mut(),
                __args,
            );
            self.__layout.__change_size(1);
        } else {
            self.__emplace_back_slow_path_with_arg_4::<_Args0, T>(__args);
        }
        self.__layout.__end_ptr_mut().sub(1)
    }

    #[inline]
    pub unsafe fn emplace_back_with_arg_2<_Args0: Copy, T: Copy>(&self, __args: Ptr<T>) -> Ptr<_Tp>
    where
        __split_buffer<_Tp>: rt::Destroy,
        Ptr<_Tp>: ConstructAtChunkSourceChunk<Ptr<T>, _Args0, 0, 0, false>
            + ConstructAtChunkSourceChunk<Ptr<_Tp>, _Tp, 0, 0, false>
            + DestroyAt<()>,
        allocator<_Tp>: Allocate<_Tp>,
    {
        if self.size() != self.capacity() {
            allocator_traits::<allocator<_Tp>>::construct_with_arg::<_, _Args0, _, _, 0, 0, false>(
                *self.__layout.__alloc_mut(),
                self.__layout.__end_ptr_mut(),
                __args,
            );
            self.__layout.__change_size(1);
        } else {
            self.__emplace_back_slow_path_with_arg_5::<_Args0, T>(__args);
        }
        self.__layout.__end_ptr_mut().sub(1)
    }

    #[inline]
    pub unsafe fn emplace_back_2(&self) -> Ptr<_Tp>
    where
        __split_buffer<_Tp>: rt::Destroy,
        Ptr<_Tp>: ConstructAt + ConstructAtChunkSourceChunk<Ptr<_Tp>, _Tp, 0, 0, false> + DestroyAt<()>,
        allocator<_Tp>: Allocate<_Tp>,
    {
        if self.size() != self.capacity() {
            allocator_traits::<allocator<_Tp>>::construct::<_Tp, allocator<_Tp>>(
                *self.__layout.__alloc_mut(),
                self.__layout.__end_ptr_mut(),
            );
            self.__layout.__change_size(1);
        } else {
            self.__emplace_back_slow_path_3();
        }
        self.__layout.__end_ptr_mut().sub(1)
    }

    #[inline]
    pub unsafe fn emplace_back_with_arg_9<_Args0: Copy>(&self, __args: Ptr<_Tp>) -> Ptr<_Tp>
    where
        __split_buffer<_Tp>: rt::Destroy,
        Ptr<_Tp>: ConstructAtChunkSourceChunk<Ptr<_Tp>, _Args0, 0, 0, false>
            + ConstructAtChunkSourceChunk<Ptr<_Tp>, _Tp, 0, 0, false>,
        allocator<_Tp>: Allocate<_Tp>,
    {
        if self.size() != self.capacity() {
            allocator_traits::<allocator<_Tp>>::construct_with_arg::<_, _Args0, _, _, 0, 0, false>(
                *self.__layout.__alloc_mut(),
                self.__layout.__end_ptr_mut(),
                __args,
            );
            self.__layout.__change_size(1);
        } else {
            self.__emplace_back_slow_path_with_arg_10::<_Args0>(__args);
        }
        self.__layout.__end_ptr_mut().sub(1)
    }

    #[inline]
    pub unsafe fn emplace_back(&self) -> Ptr<_Tp>
    where
        __split_buffer<_Tp>: rt::Destroy,
        Ptr<_Tp>: ConstructAt,
        allocator<_Tp>: Allocate<_Tp>,
    {
        if self.size() != self.capacity() {
            allocator_traits::<allocator<_Tp>>::construct::<_Tp, allocator<_Tp>>(
                *self.__layout.__alloc_mut(),
                self.__layout.__end_ptr_mut(),
            );
            self.__layout.__change_size(1);
        } else {
            self.__emplace_back_slow_path_2();
        }
        self.__layout.__end_ptr_mut().sub(1)
    }

    #[inline]
    pub unsafe fn emplace_back_ref_ref_2<T: Copy, U: Copy>(&self, __args: Ptr<T>, __args_2: Ptr<U>) -> Ptr<_Tp>
    where
        __split_buffer<_Tp>: rt::Destroy,
        _Tp: NewWithObject<T, U>,
        allocator<_Tp>: Allocate<_Tp>,
        Ptr<_Tp>: ConstructAtChunkSourceChunk<Ptr<_Tp>, _Tp, 0, 0, false> + DestroyAt<()>,
    {
        if self.size() != self.capacity() {
            allocator_traits::<allocator<_Tp>>::construct_with_2_args_ref(
                *self.__layout.__alloc_mut(),
                self.__layout.__end_ptr_mut(),
                *__args,
                *__args_2,
            );
            self.__layout.__change_size(1);
        } else {
            self.__emplace_back_slow_path_ref_ref_2::<T, U>(__args, __args_2);
        }
        self.__layout.__end_ptr_mut().sub(1)
    }

    #[inline]
    pub unsafe fn emplace_back_with_3_args<T: Copy, U: Copy, V: Copy>(
        &self,
        __args: T,
        __args_2: U,
        __args_3: V,
    ) -> Ptr<_Tp>
    where
        __split_buffer<_Tp>: rt::Destroy,
        _Tp: NewWith3Values<T, U, V>,
        allocator<_Tp>: Allocate<_Tp>,
    {
        if self.size() != self.capacity() {
            allocator_traits::<allocator<_Tp>>::construct_with_3_args(
                *self.__layout.__alloc_mut(),
                self.__layout.__end_ptr_mut(),
                __args,
                __args_2,
                __args_3,
            );
            self.__layout.__change_size(1);
        } else {
            self.__emplace_back_slow_path_with_3_args::<T, U, V>(__args, __args_2, __args_3);
        }
        self.__layout.__end_ptr_mut().sub(1)
    }

    #[inline]
    pub unsafe fn emplace_back_with_2_args<_Args0: Copy, _Args1: Copy, T: Copy, U: Copy>(
        &self,
        __args: T,
        __args_2: U,
    ) -> Ptr<_Tp>
    where
        __split_buffer<_Tp>: rt::Destroy,
        _Tp: New<T, U, _Args0, _Args1>,
        allocator<_Tp>: Allocate<_Tp>,
    {
        if self.size() != self.capacity() {
            allocator_traits::<allocator<_Tp>>::construct_with_2_args::<_, _Args0, _Args1, _, _, _>(
                *self.__layout.__alloc_mut(),
                self.__layout.__end_ptr_mut(),
                __args,
                __args_2,
            );
            self.__layout.__change_size(1);
        } else {
            self.__emplace_back_slow_path_with_2_args::<_Args0, _Args1, T, U>(__args, __args_2);
        }
        self.__layout.__end_ptr_mut().sub(1)
    }

    #[inline]
    pub unsafe fn emplace_back_with_2_args_3<T: Copy, U: Copy>(&self, __args: T, __args_2: U) -> Ptr<_Tp>
    where
        __split_buffer<_Tp>: rt::Destroy,
        _Tp: NewWithObject<T, U>,
        allocator<_Tp>: Allocate<_Tp>,
    {
        if self.size() != self.capacity() {
            allocator_traits::<allocator<_Tp>>::construct_with_2_args_ref(
                *self.__layout.__alloc_mut(),
                self.__layout.__end_ptr_mut(),
                __args,
                __args_2,
            );
            self.__layout.__change_size(1);
        } else {
            self.__emplace_back_slow_path_with_2_args_2::<T, U>(__args, __args_2);
        }
        self.__layout.__end_ptr_mut().sub(1)
    }

    #[inline]
    pub unsafe fn emplace_back_with_3_args_2<_Args0: Copy, _Args1: Copy, _Args2: Copy, T: Copy, U: Copy, V: Copy>(
        &self,
        __args: T,
        __args_2: U,
        __args_3: V,
    ) -> Ptr<_Tp>
    where
        __split_buffer<_Tp>: rt::Destroy,
        allocator_traits<allocator<_Tp>>: Construct<_Tp, T, U, V, _Args0, _Args1, _Args2>,
        allocator<_Tp>: Allocate<_Tp>,
    {
        if self.size() != self.capacity() {
            <allocator_traits<allocator<_Tp>> as Construct<_Tp, T, U, V, _Args0, _Args1, _Args2>>::construct(
                *self.__layout.__alloc_mut(),
                self.__layout.__end_ptr_mut(),
                __args,
                __args_2,
                __args_3,
            );
            self.__layout.__change_size(1);
        } else {
            self.__emplace_back_slow_path_with_3_args_2::<_Args0, _Args1, _Args2, T, U, V>(__args, __args_2, __args_3);
        }
        self.__layout.__end_ptr_mut().sub(1)
    }

    #[inline]
    pub unsafe fn emplace_back_with_2_args_4<T: Copy, U: Copy>(&self, __args: Ptr<T>, __args_2: Ptr<U>) -> Ptr<_Tp>
    where
        __split_buffer<_Tp>: rt::Destroy,
        _Tp: NewWithObject<T, Ptr<U>>,
        allocator<_Tp>: Allocate<_Tp>,
        Ptr<_Tp>: ConstructAtChunkSourceChunk<Ptr<_Tp>, _Tp, 0, 0, false> + DestroyAt<()>,
    {
        if self.size() != self.capacity() {
            allocator_traits::<allocator<_Tp>>::construct_with_2_args_ref(
                *self.__layout.__alloc_mut(),
                self.__layout.__end_ptr_mut(),
                *__args,
                __args_2,
            );
            self.__layout.__change_size(1);
        } else {
            self.__emplace_back_slow_path_with_2_args_4::<T, U>(__args, __args_2);
        }
        self.__layout.__end_ptr_mut().sub(1)
    }

    #[inline]
    pub unsafe fn emplace_back_4<T: Copy, U: Copy, V: Copy>(
        &self,
        __args: Ptr<T>,
        __args_2: Ptr<U>,
        __args_3: Ptr<V>,
    ) -> Ptr<_Tp>
    where
        __split_buffer<_Tp>: rt::Destroy,
        Ptr<_Tp>: ConstructAtFn<Ptr<T>, Ptr<U>, Ptr<V>, Ptr<T>, Ptr<U>, Ptr<V>>
            + ConstructAtChunkSourceChunk<Ptr<_Tp>, _Tp, 0, 0, false>
            + DestroyAt<()>,
        allocator<_Tp>: Allocate<_Tp>,
    {
        if self.size() != self.capacity() {
            allocator_traits::<allocator<_Tp>>::construct_with_3_args_allocator_ref_2::<
                _Tp,
                Ptr<T>,
                Ptr<U>,
                Ptr<V>,
                Ptr<T>,
                Ptr<U>,
                Ptr<V>,
            >(*self.__layout.__alloc_mut(), self.__layout.__end_ptr_mut(), __args, __args_2, __args_3);
            self.__layout.__change_size(1);
        } else {
            self.__emplace_back_slow_path_4::<T, U, V>(__args, __args_2, __args_3);
        }
        self.__layout.__end_ptr_mut().sub(1)
    }

    #[inline]
    pub unsafe fn emplace_back_ref<_Args1: Copy, _Args2: Copy, T: Copy, U: Copy>(
        &self,
        __args: Ptr<T>,
        __args_2: Ptr<U>,
        __args_3: Ptr<_Args2>,
    ) -> Ptr<_Tp>
    where
        __split_buffer<_Tp>: rt::Destroy,
        Ptr<_Tp>: ConstructAtFn<T, U, Ptr<_Args2>, Ptr<T>, _Args1, _Args2>
            + ConstructAtChunkSourceChunk<Ptr<_Tp>, _Tp, 0, 0, false>
            + DestroyAt<()>,
        allocator<_Tp>: Allocate<_Tp>,
    {
        if self.size() != self.capacity() {
            allocator_traits::<allocator<_Tp>>::construct_with_3_args_allocator_ref_2::<
                _Tp,
                Ptr<T>,
                _Args1,
                _Args2,
                T,
                U,
                Ptr<_Args2>,
            >(*self.__layout.__alloc_mut(), self.__layout.__end_ptr_mut(), *__args, *__args_2, __args_3);
            self.__layout.__change_size(1);
        } else {
            self.__emplace_back_slow_path_ref::<_Args1, _Args2, T, U>(__args, __args_2, __args_3);
        }
        self.__layout.__end_ptr_mut().sub(1)
    }

    #[inline]
    pub unsafe fn emplace_back_ref_ref<T: Copy, U: Copy, V: Copy, W: Copy>(
        &self,
        __args: T,
        __args_2: U,
        __args_3: V,
        __args_4: W,
    ) -> Ptr<_Tp>
    where
        __split_buffer<_Tp>: rt::Destroy,
        _Tp: NewWithIsolateAndState<T, U, V, W>,
        allocator<_Tp>: Allocate<_Tp>,
    {
        if self.size() != self.capacity() {
            allocator_traits::<allocator<_Tp>>::construct_with_4_args(
                *self.__layout.__alloc_mut(),
                self.__layout.__end_ptr_mut(),
                __args,
                __args_2,
                __args_3,
                __args_4,
            );
            self.__layout.__change_size(1);
        } else {
            self.__emplace_back_slow_path_ref_ref::<T, U, V, W>(__args, __args_2, __args_3, __args_4);
        }
        self.__layout.__end_ptr_mut().sub(1)
    }

    #[inline]
    pub unsafe fn erase_pair(&self, __position: __wrap_iter<Ptr<_Tp>>) -> __wrap_iter<Ptr<_Tp>>
    where
        __move_impl: CallWithFirstMut<Ptr<_Tp>, Ptr<_Tp>>,
    {
        rt::check!(!eq_wrap_iter_ptr(__position, self.end_mut()), __libcpp_verbose_abort(c"%s".as_ptr(), c"vector.h:1104: libc++ Hardening assertion __position != end() failed: vector::erase(iterator) called with a non-dereferenceable iterator\n".as_ptr() as *mut i8));
        let ps = sub_wrap_iter(__position, self.cbegin());
        let p = self.__layout.__begin_ptr_mut().offset(ps);
        self.__destruct_at_end(move_ptr::<_Tp>(p.add(1), self.__layout.__end_ptr_mut(), p));
        self.__make_iter(p)
    }

    #[inline]
    pub unsafe fn emplace<_Args0: Copy>(
        &self,
        __position: __wrap_iter<Ptr<_Tp>>,
        __args: Ptr<_Tp>,
    ) -> __wrap_iter<Ptr<_Tp>>
    where
        VectorConstructTransaction<_Tp, allocator<_Tp>, Self>: rt::Destroy,
        SplitBufferConstructTransaction<_Tp, allocator<_Tp>, __split_buffer<_Tp>>: rt::Destroy,
        __split_buffer<_Tp>: rt::Destroy,
        Ptr<_Tp>: ConstructAtChunkSourceChunk<_Tp, _Args0, 0, 0, false>
            + ConstructAtChunkSourceChunk<_Tp, _Tp, 0, 0, false>
            + MoveBackward,
        allocator<_Tp>: Allocate<_Tp>,
    {
        let mut p = self.__layout.__begin_ptr_mut().offset(sub_wrap_iter(__position, self.begin_mut()));
        if self.size() != self.capacity() {
            let end = self.__layout.__end_ptr_mut();
            if p == end {
                self.__emplace_back_assume_capacity_2::<_Args0>(__args);
            } else {
                rt::local!(
                    __temp_value<_Tp>,
                    tmp = __temp_value::<_Tp>::construct::<_Args0, _Tp>(self.__layout.__alloc_mut(), *__args)
                );
                self.__move_range_2(p, end, p.add(1));
                *p.m() = *tmp.get();
            }
        } else {
            rt::scoped!(
                __split_buffer<_Tp>,
                v = __split_buffer::<_Tp>::new(
                    self.__recommend(self.size().wrapping_add(1)),
                    rt::ptr_diff(p, self.__layout.__begin_ptr_mut()) as usize,
                    *self.__layout.__alloc_mut()
                )
            );
            v.emplace_back_2::<_Args0>(__args);
            p = self.__layout.__relocate_with_pivot(v.p(), p);
        }
        self.__make_iter(p)
    }

    #[inline]
    pub unsafe fn __insert_with_size<_Iterator: Copy, T: Copy>(
        &self,
        __position: __wrap_iter<Ptr<_Tp>>,
        __first: _Iterator,
        __last: _Iterator,
        __n: isize,
    ) -> __wrap_iter<Ptr<_Tp>>
    where
        VectorConstructTransaction<_Tp, allocator<_Tp>, Self>: rt::Destroy,
        __split_buffer<_Tp>: rt::Destroy + ConstructAtEndWithSize<_Iterator>,
        Ptr<_Iterator>: Advance<random_access_iterator_tag>,
        _Iterator: UnwrapRange<Ptr<_Tp>> + CopyN<Ptr<_Tp>, T>,
        Ptr<_Tp>: ConstructAtChunkSourceChunk<_Tp, _Tp, 0, 0, false> + MoveBackward,
        allocator<_Tp>: Allocate<_Tp>,
    {
        let mut p = self.__layout.__begin_ptr_mut().offset(sub_wrap_iter(__position, self.begin_mut()));
        if __n > 0 {
            if __n <= self.__layout.__remaining_capacity() as isize {
                let end = self.__layout.__end_ptr_mut();
                let old_last = end;
                let dx: isize = rt::ptr_diff(end, p);
                if __n > dx {
                    let m = next::<_, random_access_iterator_tag>(__first, dx);
                    self.__construct_at_end_first_3::<_Iterator>(m, __last, __n.wrapping_sub(dx) as usize);
                    if dx > 0 {
                        self.__move_range_2(p, old_last, p.offset(__n));
                        self.__insert_assign_n_unchecked_2::<_Iterator, T>(__first, dx, p);
                    }
                } else {
                    self.__move_range_2(p, old_last, p.offset(__n));
                    self.__insert_assign_n_unchecked_2::<_Iterator, T>(__first, __n, p);
                }
            } else {
                rt::scoped!(
                    __split_buffer<_Tp>,
                    v = __split_buffer::<_Tp>::new(
                        self.__recommend(self.size().wrapping_add(__n as usize)),
                        rt::ptr_diff(p, self.__layout.__begin_ptr_mut()) as usize,
                        *self.__layout.__alloc_mut()
                    )
                );
                <__split_buffer<_Tp> as ConstructAtEndWithSize<_Iterator>>::__construct_at_end_with_size(
                    &v,
                    __first,
                    __n as usize,
                );
                p = self.__layout.__relocate_with_pivot(v.p(), p);
            }
        }
        self.__make_iter(p)
    }

    #[inline]
    pub unsafe fn __insert_with_size_2<T: Copy>(
        &self,
        __position: __wrap_iter<Ptr<_Tp>>,
        __first: Ptr<T>,
        __last: Ptr<T>,
        __n: isize,
    ) -> __wrap_iter<Ptr<_Tp>>
    where
        VectorConstructTransaction<_Tp, allocator<_Tp>, Self>: rt::Destroy,
        SplitBufferConstructTransaction<_Tp, allocator<_Tp>, __split_buffer<_Tp>>: rt::Destroy,
        __split_buffer<_Tp>: rt::Destroy,
        Ptr<_Tp>: ConstructAtChunkSourceChunk<T, Ptr<T>, 0, 0, false>
            + ConstructAtChunkSourceChunk<_Tp, _Tp, 0, 0, false>
            + MoveBackward,
        allocator<_Tp>: Allocate<_Tp>,
    {
        let mut p = self.__layout.__begin_ptr_mut().offset(sub_wrap_iter(__position, self.begin_mut()));
        if __n > 0 {
            if __n <= self.__layout.__remaining_capacity() as isize {
                let end = self.__layout.__end_ptr_mut();
                let old_last = end;
                let dx: isize = rt::ptr_diff(end, p);
                if __n > dx {
                    let m = next(__first, dx);
                    self.__construct_at_end_first_2::<Ptr<T>, T>(m, __last, __n.wrapping_sub(dx) as usize);
                    if dx > 0 {
                        self.__move_range_2(p, old_last, p.offset(__n));
                        self.__insert_assign_n_unchecked::<T>(__first, dx, p);
                    }
                } else {
                    self.__move_range_2(p, old_last, p.offset(__n));
                    self.__insert_assign_n_unchecked::<T>(__first, __n, p);
                }
            } else {
                rt::scoped!(
                    __split_buffer<_Tp>,
                    v = __split_buffer::<_Tp>::new(
                        self.__recommend(self.size().wrapping_add(__n as usize)),
                        rt::ptr_diff(p, self.__layout.__begin_ptr_mut()) as usize,
                        *self.__layout.__alloc_mut()
                    )
                );
                v.__construct_at_end_with_size::<T>(__first, __n as usize);
                p = self.__layout.__relocate_with_pivot(v.p(), p);
            }
        }
        self.__make_iter(p)
    }

    #[inline]
    pub unsafe fn __insert_with_size_ptr_3(
        &self,
        __position: __wrap_iter<Ptr<_Tp>>,
        __first: __wrap_iter<Ptr<_Tp>>,
        __last: __wrap_iter<Ptr<_Tp>>,
        __n: isize,
    ) -> __wrap_iter<Ptr<_Tp>>
    where
        VectorConstructTransaction<_Tp, allocator<_Tp>, Self>: rt::Destroy,
        SplitBufferConstructTransaction<_Tp, allocator<_Tp>, __split_buffer<_Tp>>: rt::Destroy,
        __split_buffer<_Tp>: rt::Destroy,
        Ptr<_Tp>: ConstructAtChunkSourceChunk<Ptr<_Tp>, Ptr<_Tp>, 0, 0, false>
            + ConstructAtChunkSourceChunk<Ptr<_Tp>, _Tp, 0, 0, false>,
        __move_backward_impl: CallWithFirstString<_Tp, Ptr<_Tp>>,
        __copy_impl: CallWithFirst<Ptr<_Tp>, _Tp, Ptr<_Tp>>,
        allocator<_Tp>: Allocate<_Tp>,
    {
        let mut p = self.__layout.__begin_ptr_mut().offset(sub_wrap_iter(__position, self.begin_mut()));
        if __n > 0 {
            if __n <= self.__layout.__remaining_capacity() as isize {
                let end = self.__layout.__end_ptr_mut();
                let old_last = end;
                let dx: isize = rt::ptr_diff(end, p);
                if __n > dx {
                    let m = next(__first, dx);
                    self.__construct_at_end_first(m, __last, __n.wrapping_sub(dx) as usize);
                    if dx > 0 {
                        self.__move_range(p, old_last, p.offset(__n));
                        self.__insert_assign_n_unchecked_ptr___wrap_iter(__first, dx, p);
                    }
                } else {
                    self.__move_range(p, old_last, p.offset(__n));
                    self.__insert_assign_n_unchecked_ptr___wrap_iter(__first, __n, p);
                }
            } else {
                rt::scoped!(
                    __split_buffer<_Tp>,
                    v = __split_buffer::<_Tp>::new(
                        self.__recommend(self.size().wrapping_add(__n as usize)),
                        rt::ptr_diff(p, self.__layout.__begin_ptr_mut()) as usize,
                        *self.__layout.__alloc_mut()
                    )
                );
                v.__construct_at_end_with_size_wrap_iter_2(__first, __n as usize);
                p = self.__layout.__relocate_with_pivot(v.p(), p);
            }
        }
        self.__make_iter(p)
    }

    #[inline]
    pub unsafe fn __insert_with_size_ptr_4(
        &self,
        __position: __wrap_iter<Ptr<_Tp>>,
        __first: __wrap_iter<Ptr<_Tp>>,
        __last: __wrap_iter<Ptr<_Tp>>,
        __n: isize,
    ) -> __wrap_iter<Ptr<_Tp>>
    where
        VectorConstructTransaction<_Tp, allocator<_Tp>, Self>: rt::Destroy,
        SplitBufferConstructTransaction<_Tp, allocator<_Tp>, __split_buffer<_Tp>>: rt::Destroy,
        __split_buffer<_Tp>: rt::Destroy,
        Ptr<_Tp>: ConstructAtChunkSourceChunk<Ptr<_Tp>, _Tp, 0, 0, false>
            + MoveBackward
            + ConstructAtChunkSourceChunk<Ptr<_Tp>, Ptr<_Tp>, 0, 0, false>,
        __wrap_iter<Ptr<_Tp>>: CopyN<Ptr<_Tp>, ()>,
        allocator<_Tp>: Allocate<_Tp>,
    {
        let mut p = self.__layout.__begin_ptr_mut().offset(sub_wrap_iter(__position, self.begin_mut()));
        if __n > 0 {
            if __n <= self.__layout.__remaining_capacity() as isize {
                let end = self.__layout.__end_ptr_mut();
                let old_last = end;
                let dx: isize = rt::ptr_diff(end, p);
                if __n > dx {
                    let m = next(__first, dx);
                    self.__construct_at_end_first_3(m, __last, __n.wrapping_sub(dx) as usize);
                    if dx > 0 {
                        self.__move_range_3(p, old_last, p.offset(__n));
                        self.__insert_assign_n_unchecked_2::<__wrap_iter<Ptr<_Tp>>, ()>(__first, dx, p);
                    }
                } else {
                    self.__move_range_3(p, old_last, p.offset(__n));
                    self.__insert_assign_n_unchecked_2::<__wrap_iter<Ptr<_Tp>>, ()>(__first, __n, p);
                }
            } else {
                rt::scoped!(
                    __split_buffer<_Tp>,
                    v = __split_buffer::<_Tp>::new(
                        self.__recommend(self.size().wrapping_add(__n as usize)),
                        rt::ptr_diff(p, self.__layout.__begin_ptr_mut()) as usize,
                        *self.__layout.__alloc_mut()
                    )
                );
                v.__construct_at_end_with_size_wrap_iter_2(__first, __n as usize);
                p = self.__layout.__relocate_with_pivot(v.p(), p);
            }
        }
        self.__make_iter(p)
    }

    #[inline]
    pub unsafe fn __insert_with_size_wrap_iter(
        &self,
        __position: __wrap_iter<Ptr<_Tp>>,
        __first: move_iterator<__wrap_iter<Ptr<_Tp>>>,
        __last: move_iterator<__wrap_iter<Ptr<_Tp>>>,
        __n: isize,
    ) -> __wrap_iter<Ptr<_Tp>>
    where
        VectorConstructTransaction<_Tp, allocator<_Tp>, Self>: rt::Destroy,
        SplitBufferConstructTransaction<_Tp, allocator<_Tp>, __split_buffer<_Tp>>: rt::Destroy,
        __split_buffer<_Tp>: rt::Destroy,
        Ptr<_Tp>: ConstructAtChunkSourceChunk<Ptr<_Tp>, _Tp, 0, 0, false> + DestroyAt<()>,
        __move_backward_impl: CallWithFirstString<_Tp, Ptr<_Tp>>,
        __copy_impl: CallWithFirst<move_iterator<__wrap_iter<Ptr<_Tp>>>, _Tp, Ptr<_Tp>>,
        allocator<_Tp>: Allocate<_Tp>,
    {
        let mut p = self.__layout.__begin_ptr_mut().offset(sub_wrap_iter(__position, self.begin_mut()));
        if __n > 0 {
            if __n <= self.__layout.__remaining_capacity() as isize {
                let end = self.__layout.__end_ptr_mut();
                let old_last = end;
                let dx: isize = rt::ptr_diff(end, p);
                if __n > dx {
                    let m = next(__first, dx);
                    self.__construct_at_end_first(m, __last, __n.wrapping_sub(dx) as usize);
                    if dx > 0 {
                        self.__move_range(p, old_last, p.offset(__n));
                        self.__insert_assign_n_unchecked_2::<_, ()>(__first, dx, p);
                    }
                } else {
                    self.__move_range(p, old_last, p.offset(__n));
                    self.__insert_assign_n_unchecked_2::<_, ()>(__first, __n, p);
                }
            } else {
                rt::scoped!(
                    __split_buffer<_Tp>,
                    v = __split_buffer::<_Tp>::new(
                        self.__recommend(self.size().wrapping_add(__n as usize)),
                        rt::ptr_diff(p, self.__layout.__begin_ptr_mut()) as usize,
                        *self.__layout.__alloc_mut()
                    )
                );
                v.__construct_at_end_with_size_move_iterator::<__wrap_iter<Ptr<_Tp>>>(__first, __n as usize);
                p = self.__layout.__relocate_with_pivot_split_buffer_ref(v.p(), p);
            }
        }
        self.__make_iter(p)
    }

    #[inline]
    pub unsafe fn resize(&self, __new_size: usize)
    where
        VectorConstructTransaction<_Tp, allocator<_Tp>, Self>: rt::Destroy,
        SplitBufferConstructTransaction<_Tp, allocator<_Tp>, __split_buffer<_Tp>>: rt::Destroy,
        __split_buffer<_Tp>: rt::Destroy,
        Ptr<_Tp>: ConstructAt,
        allocator<_Tp>: Allocate<_Tp>,
    {
        let current_size = self.size();
        if current_size < __new_size {
            if __new_size <= self.capacity() {
                self.__construct_at_end(__new_size.wrapping_sub(current_size));
            } else {
                rt::scoped!(
                    __split_buffer<_Tp>,
                    v = __split_buffer::<_Tp>::new(
                        self.__recommend(__new_size),
                        current_size,
                        *self.__layout.__alloc_mut()
                    )
                );
                v.__construct_at_end(__new_size.wrapping_sub(current_size));
                self.__layout.__relocate(v.p());
            }
        } else if current_size > __new_size {
            self.__destruct_at_end(self.__layout.__begin_ptr_mut().add(__new_size));
        }
    }

    #[inline]
    pub unsafe fn resize_usize_2(&self, __new_size: usize)
    where
        VectorConstructTransaction<_Tp, allocator<_Tp>, Self>: rt::Destroy,
        SplitBufferConstructTransaction<_Tp, allocator<_Tp>, __split_buffer<_Tp>>: rt::Destroy,
        __split_buffer<_Tp>: rt::Destroy,
        Ptr<_Tp>: ConstructAt + ConstructAtChunkSourceChunk<Ptr<_Tp>, _Tp, 0, 0, false> + DestroyAt<()>,
        allocator<_Tp>: Allocate<_Tp>,
    {
        let current_size = self.size();
        if current_size < __new_size {
            if __new_size <= self.capacity() {
                self.__construct_at_end(__new_size.wrapping_sub(current_size));
            } else {
                rt::scoped!(
                    __split_buffer<_Tp>,
                    v = __split_buffer::<_Tp>::new(
                        self.__recommend(__new_size),
                        current_size,
                        *self.__layout.__alloc_mut()
                    )
                );
                v.__construct_at_end(__new_size.wrapping_sub(current_size));
                self.__layout.__relocate_split_buffer_ref(v.p());
            }
        } else if current_size > __new_size {
            self.__destruct_at_end_ptr(self.__layout.__begin_ptr_mut().add(__new_size));
        }
    }

    #[inline]
    pub unsafe fn resize_usize(&self, __new_size: usize)
    where
        VectorConstructTransaction<_Tp, allocator<_Tp>, Self>: rt::Destroy,
        SplitBufferConstructTransaction<_Tp, allocator<_Tp>, __split_buffer<_Tp>>: rt::Destroy,
        __split_buffer<_Tp>: rt::Destroy,
        Ptr<_Tp>: ConstructAt + DestroyAt<()>,
        allocator<_Tp>: Allocate<_Tp>,
    {
        let current_size = self.size();
        if current_size < __new_size {
            if __new_size <= self.capacity() {
                self.__construct_at_end(__new_size.wrapping_sub(current_size));
            } else {
                rt::scoped!(
                    __split_buffer<_Tp>,
                    v = __split_buffer::<_Tp>::new(
                        self.__recommend(__new_size),
                        current_size,
                        *self.__layout.__alloc_mut()
                    )
                );
                v.__construct_at_end(__new_size.wrapping_sub(current_size));
                self.__layout.__relocate(v.p());
            }
        } else if current_size > __new_size {
            self.__destruct_at_end_ptr(self.__layout.__begin_ptr_mut().add(__new_size));
        }
    }

    #[inline]
    pub unsafe fn resize_with_value(&self, __new_size: usize, __x: Ptr<_Tp>)
    where
        VectorConstructTransaction<_Tp, allocator<_Tp>, Self>: rt::Destroy,
        SplitBufferConstructTransaction<_Tp, allocator<_Tp>, __split_buffer<_Tp>>: rt::Destroy,
        __split_buffer<_Tp>: rt::Destroy,
        Ptr<_Tp>: ConstructAtChunkSourceChunk<_Tp, Ptr<_Tp>, 0, 0, false>,
        allocator<_Tp>: Allocate<_Tp>,
    {
        let current_size = self.size();
        if current_size < __new_size {
            if __new_size <= self.capacity() {
                self.__construct_at_end_with_value(__new_size.wrapping_sub(current_size), __x);
            } else {
                rt::scoped!(
                    __split_buffer<_Tp>,
                    v = __split_buffer::<_Tp>::new(
                        self.__recommend(__new_size),
                        current_size,
                        *self.__layout.__alloc_mut()
                    )
                );
                v.__construct_at_end_with_value(__new_size.wrapping_sub(current_size), __x);
                self.__layout.__relocate(v.p());
            }
        } else if current_size > __new_size {
            self.__destruct_at_end(self.__layout.__begin_ptr_mut().add(__new_size));
        }
    }
}

impl VectorFn_4 {
    #[inline]
    pub unsafe fn new() -> Self { Self { __layout: VectorLayoutFn_4::new() } }

    #[inline]
    pub unsafe fn destroy(&self) {
        Ptr::to(&mut vector_destroy_vector::<
            Option<unsafe extern "C" fn(*mut v8_isolate::Isolate)>,
            allocator<Option<unsafe extern "C" fn(*mut v8_isolate::Isolate)>>,
            Self,
        >::new(self.p()))
        .call_3();
    }

    #[inline]
    pub unsafe fn new_copy(__x: Ptr<Self>) -> Self {
        let this = Self {
            __layout: VectorLayoutFn_4::with_allocator(allocator_traits::select_on_container_copy_construction(
                *__x.__layout.__alloc(),
            )),
        };
        this.__init_with_size(__x.__layout.__begin_ptr(), __x.__layout.__end_ptr(), __x.size());
        this
    }

    #[inline]
    pub unsafe fn begin_mut(&self) -> WrapIterFnPtr {
        self.__make_iter(Self::__add_alignment_assumption(self.__layout.__begin_ptr_mut()))
    }

    #[inline]
    pub unsafe fn begin(&self) -> WrapIterFnPtr {
        self.__make_iter_value(Self::__add_alignment_assumption(self.__layout.__begin_ptr()))
    }

    #[inline]
    pub unsafe fn end_mut(&self) -> WrapIterFnPtr {
        self.__make_iter(Self::__add_alignment_assumption(self.__layout.__end_ptr_mut()))
    }

    #[inline]
    pub unsafe fn cbegin(&self) -> WrapIterFnPtr { self.begin() }

    ///
    /// [vector.capacity], capacity
    #[inline]
    pub unsafe fn size(&self) -> usize { self.__layout.__size() }

    #[inline]
    pub unsafe fn capacity(&self) -> usize { self.__layout.__capacity() }

    #[inline]
    pub unsafe fn empty(&self) -> bool { self.__layout.__empty() }

    #[inline]
    pub unsafe fn max_size(&self) -> usize {
        allocator_traits::<allocator<Option<unsafe extern "C" fn(*mut v8_isolate::Isolate)>>>::max_size_fn(
            *self.__layout.__alloc(),
        )
        .min(isize::MAX as usize)
    }

    #[inline]
    pub unsafe fn push_back_copy(&self, __x: Option<unsafe extern "C" fn(*mut v8_isolate::Isolate)>) {
        self.emplace_back_with_arg(__x);
    }

    #[inline]
    pub unsafe fn clear(&self) { self.__base_destruct_at_end_ptr(self.__layout.__begin_ptr_mut()); }

    #[inline]
    pub unsafe fn __vallocate(&self, __n: usize) {
        if __n > self.max_size() {
            Self::__throw_length_error();
        }
        let allocation = __allocate_at_least_mut::<_, AllocationResultFnPtr>(self.__layout.__alloc_mut(), __n);
        self.__layout.__set_layout(allocation.ptr, 0, allocation.count);
    }

    #[inline]
    pub unsafe fn __init_with_size(
        &self,
        __first: Ptr<Option<unsafe extern "C" fn(*mut v8_isolate::Isolate)>>,
        __last: Ptr<Option<unsafe extern "C" fn(*mut v8_isolate::Isolate)>>,
        __n: usize,
    ) {
        rt::local!(ExceptionGuardNoexceptionsDestroyVector_4, mut guard = __make_exception_guard::<vector_destroy_vector<Option<unsafe extern "C" fn(*mut v8_isolate::Isolate)>, allocator<Option<unsafe extern "C" fn(*mut v8_isolate::Isolate)>>, Self>, ExceptionGuardNoexceptionsDestroyVector_4>(vector_destroy_vector::<Option<unsafe extern "C" fn(*mut v8_isolate::Isolate)>, allocator<Option<unsafe extern "C" fn(*mut v8_isolate::Isolate)>>, Self>::new(self.p())));
        if __n > 0 {
            self.__vallocate(__n);
            self.__construct_at_end_first_3(__first, __last, __n);
        }
        guard.__complete();
    }

    #[inline]
    pub unsafe fn __make_iter(
        &self,
        __p: Ptr<Option<unsafe extern "C" fn(*mut v8_isolate::Isolate)>>,
    ) -> WrapIterFnPtr {
        WrapIterFnPtr::with_value(__p)
    }

    #[inline]
    pub unsafe fn __make_iter_value(
        &self,
        __p: Ptr<Option<unsafe extern "C" fn(*mut v8_isolate::Isolate)>>,
    ) -> WrapIterFnPtr {
        WrapIterFnPtr::with_value(__p)
    }

    #[inline]
    pub unsafe fn __destruct_at_end(&self, __new_last: Ptr<Option<unsafe extern "C" fn(*mut v8_isolate::Isolate)>>) {
        self.__base_destruct_at_end_ptr(__new_last);
    }

    #[inline]
    pub unsafe fn __base_destruct_at_end_ptr(
        &self,
        __new_last: Ptr<Option<unsafe extern "C" fn(*mut v8_isolate::Isolate)>>,
    ) {
        let soon_to_be_end = __new_last;
        self.__layout.__set_bound_using_pointer(__new_last);
    }

    #[inline]
    pub unsafe fn __throw_length_error() -> ! { __throw_length_error_2(c"vector".p()) }

    #[inline]
    pub unsafe fn __add_alignment_assumption(
        __p: Ptr<Option<unsafe extern "C" fn(*mut v8_isolate::Isolate)>>,
    ) -> Ptr<Option<unsafe extern "C" fn(*mut v8_isolate::Isolate)>> {
        __p
    }

    #[inline]
    pub unsafe fn __recommend(&self, __new_size: usize) -> usize {
        let ms = self.max_size();
        if __new_size > ms {
            Self::__throw_length_error();
        }
        let cap = self.capacity();
        if cap >= ms / 2 {
            return ms;
        }
        (2 * cap).max(__new_size)
    }

    #[inline]
    pub unsafe fn __construct_at_end_first_3(
        &self,
        __first: Ptr<Option<unsafe extern "C" fn(*mut v8_isolate::Isolate)>>,
        __last: Ptr<Option<unsafe extern "C" fn(*mut v8_isolate::Isolate)>>,
        __n: usize,
    ) {
        rt::scoped!(
            VectorConstructTransactionFnAllocator,
            tx = VectorConstructTransactionFnAllocator::new(self.p(), __n)
        );
        tx.__pos = __uninitialized_allocator_copy_fn(*self.__layout.__alloc_mut(), __first, __last, tx.__pos);
    }

    #[inline(never)]
    pub unsafe fn __emplace_back_slow_path_with_arg_4(
        &self,
        __args: Option<unsafe extern "C" fn(*mut v8_isolate::Isolate)>,
    ) -> Ptr<Option<unsafe extern "C" fn(*mut v8_isolate::Isolate)>> {
        rt::scoped!(
            SplitBufferFnAllocator,
            v = SplitBufferFnAllocator::new(
                self.__recommend(self.size().wrapping_add(1)),
                self.size(),
                *self.__layout.__alloc_mut()
            )
        );
        //    __v.emplace_back(std::forward<_Args>(__args)...);
        let mut end = v.end();
        allocator_traits::<allocator<Option<unsafe extern "C" fn(*mut v8_isolate::Isolate)>>>::construct_fn_allocator(
            *self.__layout.__alloc_mut(),
            end,
            __args,
        );
        end = end.add(1);
        v.__set_sentinel(end);
        self.__layout.__relocate(v.p());
        end
    }

    #[inline]
    pub unsafe fn emplace_back_with_arg(
        &self,
        __args: Option<unsafe extern "C" fn(*mut v8_isolate::Isolate)>,
    ) -> Ptr<Option<unsafe extern "C" fn(*mut v8_isolate::Isolate)>> {
        if self.size() != self.capacity() {
            allocator_traits::<allocator<Option<unsafe extern "C" fn(*mut v8_isolate::Isolate)>>>::construct_fn_allocator(*self.__layout.__alloc_mut(), self.__layout.__end_ptr_mut(), __args);
            self.__layout.__change_size(1);
        } else {
            self.__emplace_back_slow_path_with_arg_4(__args);
        }
        self.__layout.__end_ptr_mut().sub(1)
    }

    #[inline]
    pub unsafe fn erase_ptr(&self, __position: WrapIterFnPtr) -> WrapIterFnPtr {
        rt::check!(!eq_wrap_iter_ptr_fn(__position, self.end_mut()), __libcpp_verbose_abort(c"%s".as_ptr(), c"vector.h:1104: libc++ Hardening assertion __position != end() failed: vector::erase(iterator) called with a non-dereferenceable iterator\n".as_ptr() as *mut i8));
        let ps = sub_wrap_iter_fn(__position, self.cbegin());
        let p = self.__layout.__begin_ptr_mut().offset(ps);
        self.__destruct_at_end(move_fn(p.add(1), self.__layout.__end_ptr_mut(), p));
        self.__make_iter(p)
    }
}

impl<_Tp: Copy, _Allocator: Copy> vector<_Tp, _Allocator> {
    #[inline]
    pub unsafe fn with_n_and_value(__n: usize, __a: _Allocator) -> Self
    where
        VectorConstructTransaction<_Tp, _Allocator, Self>: rt::Destroy,
        Ptr<_Allocator>: AllocateAtLeast<__allocation_result<Ptr<_Tp>>, allocator_traits<_Allocator>>,
        Ptr<_Tp>: ConstructAt,
    {
        let mut this = Self { __layout: __vector_layout::with_value(__a), _of: PhantomData };
        rt::local!(__exception_guard_noexceptions<vector_destroy_vector<_Tp, _Allocator, Self>>, mut guard = __make_exception_guard::<vector_destroy_vector<_Tp, _Allocator, vector<_Tp, _Allocator>>, __exception_guard_noexceptions<vector_destroy_vector<_Tp, _Allocator, vector<_Tp, _Allocator>>>>(vector_destroy_vector::<_Tp, _Allocator, vector<_Tp, _Allocator>>::new(this.p())));
        if __n > 0 {
            this.__vallocate(__n);
            this.__construct_at_end(__n);
        }
        guard.__complete();
        this
    }

    #[inline]
    pub unsafe fn size(&self) -> usize { self.__layout.__size() }

    #[inline]
    pub unsafe fn __vallocate(&self, __n: usize)
    where
        Ptr<_Allocator>: AllocateAtLeast<__allocation_result<Ptr<_Tp>>, allocator_traits<_Allocator>>,
    {
        if __n > self.max_size() {
            Self::__throw_length_error();
        }
        let allocation = <Ptr<_Allocator> as AllocateAtLeast<
            __allocation_result<Ptr<_Tp>>,
            allocator_traits<_Allocator>,
        >>::__allocate_at_least(self.__layout.__alloc_mut(), __n);
        self.__layout.__set_layout(allocation.ptr, 0, allocation.count);
    }
}

impl<T: Copy> vector<pair<string_view, T>, allocator<pair<string_view, T>>> {
    #[inline]
    pub unsafe fn assign_initializer_list_string_view(&self, __il: initializer_list<pair<string_view, T>>) -> Ptr<Self>
    where
        VectorConstructTransaction<pair<string_view, T>, allocator<pair<string_view, T>>, Self>: rt::Destroy,
        Ptr<pair<string_view, T>>:
            ConstructAtChunkSourceChunk<Ptr<pair<string_view, T>>, Ptr<pair<string_view, T>>, 0, 0, false>,
    {
        self.assign_first_ptr_3(__il.begin(), __il.end());
        self.p()
    }
}

impl<_Tp: Copy> NewWithN<usize> for vector<_Tp, allocator<_Tp>>
where
    VectorConstructTransaction<_Tp, allocator<_Tp>, Self>: rt::Destroy,
    allocator<_Tp>: Allocate<_Tp>,
    Ptr<_Tp>: ConstructAt,
{
    #[inline(always)]
    unsafe fn new(__n: usize) -> Self { vector::<_Tp, allocator<_Tp>>::with_n(__n) }
}

impl<_Tp: Copy> NewWithFirstAndFirst<Ptr<_Tp>> for vector<_Tp, allocator<_Tp>>
where
    VectorConstructTransaction<_Tp, allocator<_Tp>, Self>: rt::Destroy,
    allocator<_Tp>: Allocate<_Tp>,
{
    #[inline(always)]
    unsafe fn new(__first: Ptr<_Tp>, __last: Ptr<_Tp>) -> Self {
        vector::<_Tp, allocator<_Tp>>::with_first_first(__first, __last)
    }
}

impl<_Tp: Copy> NewWithFirstAndFirst<__wrap_iter<Ptr<_Tp>>> for vector<_Tp, allocator<_Tp>>
where
    VectorConstructTransaction<_Tp, allocator<_Tp>, Self>: rt::Destroy,
    allocator<_Tp>: Allocate<_Tp>,
{
    #[inline(always)]
    unsafe fn new(__first: __wrap_iter<Ptr<_Tp>>, __last: __wrap_iter<Ptr<_Tp>>) -> Self {
        vector::<_Tp, allocator<_Tp>>::with_first_first_wrap_iter(__first, __last)
    }
}

pub type VectorDestroyVectorFnPair = vector_destroy_vector<
    PairFn<Option<unsafe extern "C" fn(*mut rt::c_void, usize, usize) -> usize>>,
    AllocatorFnPair,
    VectorFnPair,
>;

pub type VectorDestroyVectorFnPair_3 = vector_destroy_vector<
    PairFn<Option<unsafe extern "C" fn(*mut v8_isolate::Isolate, *mut EmbedderGraph, *mut rt::c_void)>>,
    allocator<PairFn<Option<unsafe extern "C" fn(*mut v8_isolate::Isolate, *mut EmbedderGraph, *mut rt::c_void)>>>,
    VectorFn_2,
>;

pub type VectorDestroyVectorFnPair_4 = vector_destroy_vector<
    PairFn<Option<unsafe extern "C" fn(*mut v8_isolate::Isolate, *mut rt::c_void)>>,
    allocator<PairFn<Option<unsafe extern "C" fn(*mut v8_isolate::Isolate, *mut rt::c_void)>>>,
    VectorFn_3,
>;

impl<_Tp: Copy> NewWithZone<initializer_list<_Tp>, false, (), (), (), false> for vector<_Tp, allocator<_Tp>>
where
    VectorConstructTransaction<_Tp, allocator<_Tp>, Self>: rt::Destroy,
    allocator<_Tp>: Allocate<_Tp>,
    Ptr<_Tp>: ConstructAtChunkSourceChunk<Ptr<_Tp>, Ptr<_Tp>, 0, 0, false>,
{
    #[inline(always)]
    unsafe fn new(__il: initializer_list<_Tp>) -> Self {
        vector::<_Tp, allocator<_Tp>>::from_initializer_list_initializer_list(__il)
    }
}

pub trait AllocateAtLeast<T, _Traits>: Sized {
    unsafe fn __allocate_at_least(__alloc: Self, __n: usize) -> T;
}

pub type VectorConstructTransactionFnPair = VectorConstructTransaction<
    PairFn<Option<unsafe extern "C" fn(*mut v8_isolate::Isolate, *mut rt::c_void)>>,
    allocator<PairFn<Option<unsafe extern "C" fn(*mut v8_isolate::Isolate, *mut rt::c_void)>>>,
    VectorFn_3,
>;

impl vector<GCCallbacksCallbackData, allocator<GCCallbacksCallbackData>> {
    #[inline(never)]
    pub unsafe fn __emplace_back_slow_path_gc_type(
        &self,
        __args: Option<unsafe extern "C" fn(*mut v8_isolate::Isolate, GCType, GCCallbackFlags, *mut rt::c_void)>,
        __args_2: Ptr<v8_isolate::Isolate>,
        __args_3: GCType,
        __args_4: Ptr<rt::c_void>,
    ) -> Ptr<GCCallbacksCallbackData> {
        rt::scoped!(
            __split_buffer<GCCallbacksCallbackData>,
            v = __split_buffer::new(
                self.__recommend(self.size().wrapping_add(1)),
                self.size(),
                *self.__layout.__alloc_mut()
            )
        );
        //    __v.emplace_back(std::forward<_Args>(__args)...);
        let mut end = v.end();
        allocator_traits::<allocator<GCCallbacksCallbackData>>::construct_0_callback_data(
            *self.__layout.__alloc_mut(),
            end,
            __args,
            __args_2,
            __args_3,
            __args_4,
        );
        end = end.add(1);
        v.__set_sentinel(end);
        self.__layout.__relocate(v.p());
        end
    }

    #[inline]
    pub unsafe fn emplace_back_gc_type(
        &self,
        __args: Option<unsafe extern "C" fn(*mut v8_isolate::Isolate, GCType, GCCallbackFlags, *mut rt::c_void)>,
        __args_2: Ptr<v8_isolate::Isolate>,
        __args_3: GCType,
        __args_4: Ptr<rt::c_void>,
    ) -> Ptr<GCCallbacksCallbackData> {
        if self.size() != self.capacity() {
            allocator_traits::<allocator<GCCallbacksCallbackData>>::construct_0_callback_data(
                *self.__layout.__alloc_mut(),
                self.__layout.__end_ptr_mut(),
                __args,
                __args_2,
                __args_3,
                __args_4,
            );
            self.__layout.__change_size(1);
        } else {
            self.__emplace_back_slow_path_gc_type(__args, __args_2, __args_3, __args_4);
        }
        self.__layout.__end_ptr_mut().sub(1)
    }
}

impl vector<GCCallbacksInSafepointCallbackData, allocator<GCCallbacksInSafepointCallbackData>> {
    #[inline(never)]
    pub unsafe fn __emplace_back_slow_path_gc_type(
        &self,
        __args: Option<unsafe extern "C" fn(*mut rt::c_void)>,
        __args_2: Ptr<rt::c_void>,
        __args_3: GCCallbacksInSafepointGCType,
    ) -> Ptr<GCCallbacksInSafepointCallbackData> {
        rt::scoped!(
            __split_buffer<GCCallbacksInSafepointCallbackData>,
            v = __split_buffer::new(
                self.__recommend(self.size().wrapping_add(1)),
                self.size(),
                *self.__layout.__alloc_mut()
            )
        );
        //    __v.emplace_back(std::forward<_Args>(__args)...);
        let mut end = v.end();
        allocator_traits::<allocator<GCCallbacksInSafepointCallbackData>>::construct_callback_data(
            *self.__layout.__alloc_mut(),
            end,
            __args,
            __args_2,
            __args_3,
        );
        end = end.add(1);
        v.__set_sentinel(end);
        self.__layout.__relocate(v.p());
        end
    }

    #[inline]
    pub unsafe fn emplace_back_gc_type(
        &self,
        __args: Option<unsafe extern "C" fn(*mut rt::c_void)>,
        __args_2: Ptr<rt::c_void>,
        __args_3: GCCallbacksInSafepointGCType,
    ) -> Ptr<GCCallbacksInSafepointCallbackData> {
        if self.size() != self.capacity() {
            allocator_traits::<allocator<GCCallbacksInSafepointCallbackData>>::construct_callback_data(
                *self.__layout.__alloc_mut(),
                self.__layout.__end_ptr_mut(),
                __args,
                __args_2,
                __args_3,
            );
            self.__layout.__change_size(1);
        } else {
            self.__emplace_back_slow_path_gc_type(__args, __args_2, __args_3);
        }
        self.__layout.__end_ptr_mut().sub(1)
    }
}

impl<T: Copy, U: Copy, V: Copy, W: Copy, X: Copy, Y: Copy, Z: Copy>
    EmplaceBackSlowPathWith5Args<T, U, V, W, X, Y, Ptr<T>, Ptr<U>, Ptr<V>, Z, X> for vector<Y, allocator<Y>>
where
    __split_buffer<Y>: rt::Destroy,
    allocator<Y>: Allocate<Y>,
    allocator_traits<allocator<Y>>: ConstructRelativeDateTimeFormatter<Y, T, U, V, W, X, Ptr<T>, Ptr<U>, Ptr<V>, Z, X>,
{
    #[inline(always)]
    unsafe fn __emplace_back_slow_path(&self, __args: T, __args_2: U, __args_3: V, __args_4: W, __args_5: X) -> Ptr<Y> {
        vector::<Y, allocator<Y>>::__emplace_back_slow_path_ref_2::<Ptr<T>, Ptr<U>, Z, X, T, U, V, W, X>(
            self, __args, __args_2, __args_3, __args_4, __args_5,
        )
    }
}
