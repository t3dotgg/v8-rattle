// -*- C++ -*-
//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__split_buffer
// What libv8.so has in another form than lib/split_buffer.rs, or alone.

use super::*;
use crate::lib::memory::{Allocate, AllocationResultFnPtr, __uninitialized_allocator_relocate_fn};
use crate::lib::utility::{PairFn, swap_mut_3};

pub type SplitBufferSizeLayoutFnPair = __split_buffer_size_layout<
    SplitBufferFnPair,
    PairFn<Option<unsafe extern "C" fn(*mut rt::c_void, usize, usize) -> usize>>,
>;

pub type SplitBufferSizeLayoutFn_2 = __split_buffer_size_layout<
    __split_buffer<PairFn<Option<unsafe extern "C" fn(*mut v8_isolate::Isolate, *mut EmbedderGraph, *mut rt::c_void)>>>,
    PairFn<Option<unsafe extern "C" fn(*mut v8_isolate::Isolate, *mut EmbedderGraph, *mut rt::c_void)>>,
>;

pub type SplitBufferSizeLayoutFn_3 = __split_buffer_size_layout<
    __split_buffer<PairFn<Option<unsafe extern "C" fn(*mut v8_isolate::Isolate, *mut rt::c_void)>>>,
    PairFn<Option<unsafe extern "C" fn(*mut v8_isolate::Isolate, *mut rt::c_void)>>,
>;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SplitBufferSizeLayoutFnAllocator {
    pub __front_cap: Ptr<Option<unsafe extern "C" fn(*mut v8_isolate::Isolate)>>,
    pub __begin: Ptr<Option<unsafe extern "C" fn(*mut v8_isolate::Isolate)>>,
    pub __size: usize,
    pub __cap: usize,
}

impl SplitBufferSizeLayoutFnAllocator {
    #[inline]
    pub unsafe fn new(__alloc: allocator<Option<unsafe extern "C" fn(*mut v8_isolate::Isolate)>>) -> Self {
        Self { __front_cap: Ptr::null(), __begin: Ptr::null(), __size: 0, __cap: 0 }
    }

    #[inline]
    pub unsafe fn __front_cap(&self) -> Ptr<Option<unsafe extern "C" fn(*mut v8_isolate::Isolate)>> { self.__front_cap }

    #[inline]
    pub unsafe fn begin(&self) -> Ptr<Option<unsafe extern "C" fn(*mut v8_isolate::Isolate)>> { self.__begin }

    #[inline]
    pub unsafe fn end(&self) -> Ptr<Option<unsafe extern "C" fn(*mut v8_isolate::Isolate)>> {
        self.__begin.add(self.__size)
    }

    #[inline]
    pub unsafe fn capacity(&self) -> usize { self.__cap }

    #[inline]
    pub unsafe fn __get_allocator(&self) -> Ptr<allocator<Option<unsafe extern "C" fn(*mut v8_isolate::Isolate)>>> {
        self.__front_cap.p().cast()
    }

    #[inline]
    pub unsafe fn __set_data(&self, __new_first: Ptr<Option<unsafe extern "C" fn(*mut v8_isolate::Isolate)>>) {
        self.m().__front_cap = __new_first;
    }

    #[inline]
    pub unsafe fn __set_valid_range(
        &self,
        __new_begin: Ptr<Option<unsafe extern "C" fn(*mut v8_isolate::Isolate)>>,
        __new_end: Ptr<Option<unsafe extern "C" fn(*mut v8_isolate::Isolate)>>,
    ) {
        self.m().__begin = __new_begin;
        self.__set_sentinel(__new_end);
    }

    #[inline]
    pub unsafe fn __set_sentinel(&self, __new_end: Ptr<Option<unsafe extern "C" fn(*mut v8_isolate::Isolate)>>) {
        self.m().__size = rt::ptr_diff(__new_end, self.__begin) as usize;
    }

    #[inline]
    pub unsafe fn __set_capacity(&self, __new_capacity: usize) { self.m().__cap = __new_capacity; }

    #[inline]
    pub unsafe fn __swap_layouts(
        &self,
        __begin: Ptr<Ptr<Option<unsafe extern "C" fn(*mut v8_isolate::Isolate)>>>,
        __size: Ptr<usize>,
        __capacity: Ptr<usize>,
    ) {
        swap_mut_3(self.__begin.p(), __begin);
        swap_mut(self.__size.p(), __size);
        swap_mut(self.__cap.p(), __capacity);
    }

    #[inline]
    pub unsafe fn __relocate(
        &self,
        __first: Ptr<Ptr<Option<unsafe extern "C" fn(*mut v8_isolate::Isolate)>>>,
        __n: Ptr<usize>,
        __capacity: Ptr<usize>,
    ) {
        let new_begin = self.__begin.offset((*__n as isize).wrapping_neg());
        let last = (*__first).add(*__n);
        __uninitialized_allocator_relocate_fn(self.__front_cap.p().cast(), *__first, last, new_begin);
        self.__set_valid_range(new_begin, self.end());
        *__n.m() = 0;
        self.__swap_layouts(__first, __n, __capacity);
        self.m().__front_cap = self.__begin;
    }
}

pub type SplitBufferFnPair =
    __split_buffer<PairFn<Option<unsafe extern "C" fn(*mut rt::c_void, usize, usize) -> usize>>>;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SplitBufferFnAllocator {
    pub base: SplitBufferSizeLayoutFnAllocator,
}

rt::derives!(SplitBufferFnAllocator, base: SplitBufferSizeLayoutFnAllocator);

impl<T: Copy> SplitBufferAllocator<Ptr<T>> {
    #[inline]
    pub unsafe fn with_cap(mut __cap: usize, __start: usize, __a: allocator<Ptr<T>>) -> Self {
        let mut this = Self { base: __split_buffer_pointer_layout::with_alloc(__a) };
        if __cap > 0 {
            let allocation =
                __allocate_at_least_mut::<_, __allocation_result<Ptr<Ptr<T>>>>(this.__get_allocator(), __cap);
            this.__set_data(allocation.ptr);
            __cap = allocation.count;
        }
        let begin = this.__front_cap().add(__start);
        this.__set_valid_range(begin, begin);
        this.__set_capacity(__cap);
        this
    }
}

impl<_Tp: Copy> __split_buffer<_Tp> {
    #[inline]
    pub unsafe fn new(mut __cap: usize, __start: usize, __a: allocator<_Tp>) -> Self
    where
        allocator<_Tp>: Allocate<_Tp>,
    {
        let mut this = Self { base: __split_buffer_size_layout::new(__a) };
        if __cap > 0 {
            let allocation = __allocate_at_least_mut::<_, __allocation_result<Ptr<_Tp>>>(this.__get_allocator(), __cap);
            this.__set_data(allocation.ptr);
            __cap = allocation.count;
        }
        let begin = this.__front_cap().add(__start);
        this.__set_valid_range(begin, begin);
        this.__set_capacity(__cap);
        this
    }

    #[inline]
    pub unsafe fn emplace_back_2<_Args0: Copy>(&self, __args: Ptr<_Tp>)
    where
        SplitBufferConstructTransaction<_Tp, allocator<_Tp>, Self>: rt::Destroy,
        Self: rt::Destroy,
        allocator<_Tp>: Allocate<_Tp>,
        Ptr<_Tp>:
            ConstructAtChunkSourceChunk<_Tp, _Tp, 0, 0, false> + ConstructAtChunkSourceChunk<_Tp, _Args0, 0, 0, false>,
    {
        let mut end = self.end();
        if self.__back_spare() == 0 {
            if self.__front_spare() > 0 {
                let mut d = self.__front_spare() as isize;
                d = d.wrapping_add(1) / 2;
                end = move_(self.begin(), end, self.begin().offset(d.wrapping_neg()));
                self.__set_valid_range(self.begin().offset(d.wrapping_neg()), end);
            } else {
                let c: usize = 2usize.wrapping_mul(self.capacity()).max(1);
                rt::scoped!(Self, t = Self::new(c, c / 4, *self.__get_allocator()));
                t.__construct_at_end_ptr_move_iterator_2(move_iterator::new(self.begin()), move_iterator::new(end));
                __split_buffer_size_layout::<__split_buffer<_Tp>, _Tp>::__swap_without_allocator(self, t.base.p());
            }
        }
        allocator_traits::<allocator<_Tp>>::construct_with_arg::<_, _Args0, _, _, 0, 0, false>(
            *self.__get_allocator(),
            end,
            *__args,
        );
        end = end.add(1);
        self.__set_sentinel(end);
    }

    #[inline]
    pub unsafe fn emplace_back_move<const N: usize>(&self, __args: Ptr<_Tp>)
    where
        SplitBufferConstructTransaction<_Tp, allocator<_Tp>, Self>: rt::Destroy,
        Self: rt::Destroy,
        allocator<_Tp>: Allocate<_Tp>,
        Ptr<_Tp>: ConstructAtChunkSourceChunk<Ptr<_Tp>, _Tp, 0, 0, false>,
    {
        let mut end = self.end();
        if self.__back_spare() == 0 {
            if self.__front_spare() > 0 {
                let mut d = self.__front_spare() as isize;
                d = d.wrapping_add(1) / 2;
                end = move_ptr_2::<_, N>(self.begin(), end, self.begin().offset(d.wrapping_neg()));
                self.__set_valid_range(self.begin().offset(d.wrapping_neg()), end);
            } else {
                let c: usize = 2usize.wrapping_mul(self.capacity()).max(1);
                rt::scoped!(Self, t = Self::new(c, c / 4, *self.__get_allocator()));
                t.__construct_at_end_ptr(move_iterator::new(self.begin()), move_iterator::new(end));
                __split_buffer_size_layout::<__split_buffer<_Tp>, _Tp>::__swap_without_allocator(self, t.base.p());
            }
        }
        allocator_traits::<allocator<_Tp>>::construct_with_arg::<_, _Tp, _, _, 0, 0, false>(
            *self.__get_allocator(),
            end,
            __args,
        );
        end = end.add(1);
        self.__set_sentinel(end);
    }

    #[inline]
    pub unsafe fn emplace_back(&self, __args: Ptr<_Tp>)
    where
        SplitBufferConstructTransaction<_Tp, allocator<_Tp>, Self>: rt::Destroy,
        Self: rt::Destroy,
        __move_impl: CallWithFirstMut<Ptr<_Tp>, Ptr<_Tp>>,
        allocator<_Tp>: Allocate<_Tp>,
        Ptr<_Tp>: ConstructAtChunkSourceChunk<Ptr<_Tp>, _Tp, 0, 0, false>,
    {
        let mut end = self.end();
        if self.__back_spare() == 0 {
            if self.__front_spare() > 0 {
                let mut d = self.__front_spare() as isize;
                d = d.wrapping_add(1) / 2;
                end = move_ptr::<_Tp>(self.begin(), end, self.begin().offset(d.wrapping_neg()));
                self.__set_valid_range(self.begin().offset(d.wrapping_neg()), end);
            } else {
                let c: usize = 2usize.wrapping_mul(self.capacity()).max(1);
                rt::scoped!(Self, t = Self::new(c, c / 4, *self.__get_allocator()));
                t.__construct_at_end_ptr(move_iterator::new(self.begin()), move_iterator::new(end));
                __split_buffer_size_layout::<__split_buffer<_Tp>, _Tp>::__swap_without_allocator(self, t.base.p());
            }
        }
        allocator_traits::<allocator<_Tp>>::construct_with_arg::<_, _Tp, _, _, 0, 0, false>(
            *self.__get_allocator(),
            end,
            __args,
        );
        end = end.add(1);
        self.__set_sentinel(end);
    }
}

impl SplitBufferUsize {
    #[inline]
    pub unsafe fn new_2(mut __cap: usize, __start: usize, __a: allocator<usize>) -> Self {
        let mut this = Self { base: __split_buffer_size_layout::new(__a) };
        if __cap > 0 {
            let allocation =
                __allocate_at_least_mut::<_, __allocation_result<Ptr<usize>>>(this.__get_allocator(), __cap);
            this.__set_data(allocation.ptr);
            __cap = allocation.count;
        }
        let begin = this.__front_cap().add(__start);
        this.__set_valid_range(begin, begin);
        this.__set_capacity(__cap);
        this
    }
}

impl SplitBufferFnAllocator {
    #[inline]
    pub unsafe fn clear(&self) { self.__destruct_at_end(self.begin()); }

    #[inline]
    pub unsafe fn __destruct_at_end(&self, __new_last: Ptr<Option<unsafe extern "C" fn(*mut v8_isolate::Isolate)>>) {
        self.__destruct_at_end_with_false_type(__new_last, rt::zeroed!(false_type));
    }

    #[inline]
    pub unsafe fn __destruct_at_end_with_false_type(
        &self,
        __new_last: Ptr<Option<unsafe extern "C" fn(*mut v8_isolate::Isolate)>>,
        p2: false_type,
    ) {
        // Updating begin at every iteration is unnecessary because destruction can't throw.
        let end = __new_last;
        self.__set_sentinel(end);
    }

    #[inline]
    pub unsafe fn new(
        mut __cap: usize,
        __start: usize,
        __a: allocator<Option<unsafe extern "C" fn(*mut v8_isolate::Isolate)>>,
    ) -> Self {
        let mut this = Self { base: SplitBufferSizeLayoutFnAllocator::new(__a) };
        if __cap > 0 {
            let allocation = __allocate_at_least_mut::<_, AllocationResultFnPtr>(this.__get_allocator(), __cap);
            this.__set_data(allocation.ptr);
            __cap = allocation.count;
        }
        let begin = this.__front_cap().add(__start);
        this.__set_valid_range(begin, begin);
        this.__set_capacity(__cap);
        this
    }

    #[inline]
    pub unsafe fn destroy(&self) {
        self.clear();
        if !self.__front_cap().is_null() {
            allocator_traits::<allocator<Option<unsafe extern "C" fn(*mut v8_isolate::Isolate)>>>::deallocate_fn(
                self.__get_allocator(),
                self.__front_cap(),
                self.capacity(),
            );
        }
    }
}

pub type SplitBufferConstructTransactionFn = SplitBufferConstructTransaction<
    Ptr<PairFn<Option<unsafe extern "C" fn(*mut v8_isolate::Isolate, *mut rt::c_void)>>>,
    allocator<Ptr<PairFn<Option<unsafe extern "C" fn(*mut v8_isolate::Isolate, *mut rt::c_void)>>>>,
    SplitBufferAllocator<Ptr<PairFn<Option<unsafe extern "C" fn(*mut v8_isolate::Isolate, *mut rt::c_void)>>>>,
>;
