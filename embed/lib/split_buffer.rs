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
use crate::lib::memory::{AllocationResultFnPtr, DestroyAt, __uninitialized_allocator_relocate_fn};
use crate::lib::utility::{PairFn_3, swap_mut_7};

pub type SplitBufferSizeLayoutFn_2 = __split_buffer_size_layout<
    SplitBufferFn,
    PairFn_3<
        Option<unsafe extern "C" fn(*mut v8_isolate::Isolate, *mut EmbedderGraph, *mut rt::c_void)>,
        *mut rt::c_void,
    >,
>;

pub type SplitBufferSizeLayoutFn_3 = __split_buffer_size_layout<
    __split_buffer<PairFn_3<Option<unsafe extern "C" fn(*mut v8_isolate::Isolate, *mut rt::c_void)>, *mut rt::c_void>>,
    PairFn_3<Option<unsafe extern "C" fn(*mut v8_isolate::Isolate, *mut rt::c_void)>, *mut rt::c_void>,
>;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SplitBufferSizeLayoutFnAllocator {
    pub __front_cap: *mut Option<unsafe extern "C" fn(*mut v8_isolate::Isolate)>,
    pub __begin: *mut Option<unsafe extern "C" fn(*mut v8_isolate::Isolate)>,
    pub __size: usize,
    pub __cap: usize,
}

impl SplitBufferSizeLayoutFnAllocator {
    #[inline]
    pub unsafe fn new(__alloc: allocator<Option<unsafe extern "C" fn(*mut v8_isolate::Isolate)>>) -> Self {
        Self { __front_cap: ptr::null_mut(), __begin: ptr::null_mut(), __size: 0, __cap: 0 }
    }

    #[inline]
    pub unsafe fn __front_cap(this: *mut Self) -> *mut Option<unsafe extern "C" fn(*mut v8_isolate::Isolate)> {
        (*this).__front_cap
    }

    #[inline]
    pub unsafe fn begin(this: *mut Self) -> *mut Option<unsafe extern "C" fn(*mut v8_isolate::Isolate)> {
        (*this).__begin
    }

    #[inline]
    pub unsafe fn end(this: *mut Self) -> *mut Option<unsafe extern "C" fn(*mut v8_isolate::Isolate)> {
        (*this).__begin.add((*this).__size)
    }

    #[inline]
    pub unsafe fn capacity(this: *const Self) -> usize { (*this).__cap }

    #[inline]
    pub unsafe fn __get_allocator(
        this: *mut Self,
    ) -> *mut allocator<Option<unsafe extern "C" fn(*mut v8_isolate::Isolate)>> {
        &raw mut (*this).__front_cap as *mut allocator<Option<unsafe extern "C" fn(*mut v8_isolate::Isolate)>>
    }

    #[inline]
    pub unsafe fn __set_data(
        this: *mut Self,
        __new_first: *mut Option<unsafe extern "C" fn(*mut v8_isolate::Isolate)>,
    ) {
        (*this).__front_cap = __new_first;
    }

    #[inline]
    pub unsafe fn __set_valid_range(
        this: *mut Self,
        __new_begin: *mut Option<unsafe extern "C" fn(*mut v8_isolate::Isolate)>,
        __new_end: *mut Option<unsafe extern "C" fn(*mut v8_isolate::Isolate)>,
    ) {
        (*this).__begin = __new_begin;
        Self::__set_sentinel(this, __new_end);
    }

    #[inline]
    pub unsafe fn __set_sentinel(
        this: *mut Self,
        __new_end: *mut Option<unsafe extern "C" fn(*mut v8_isolate::Isolate)>,
    ) {
        (*this).__size = rt::ptr_diff(__new_end, (*this).__begin) as usize;
    }

    #[inline]
    pub unsafe fn __set_capacity(this: *mut Self, __new_capacity: usize) { (*this).__cap = __new_capacity; }

    #[inline]
    pub unsafe fn __swap_layouts(
        this: *mut Self,
        __begin: *mut *mut Option<unsafe extern "C" fn(*mut v8_isolate::Isolate)>,
        __size: *mut usize,
        __capacity: *mut usize,
    ) {
        swap_mut_7(&raw mut (*this).__begin, __begin);
        swap_mut(&raw mut (*this).__size, __size);
        swap_mut(&raw mut (*this).__cap, __capacity);
    }

    #[inline]
    pub unsafe fn __relocate(
        this: *mut Self,
        __first: *mut *mut Option<unsafe extern "C" fn(*mut v8_isolate::Isolate)>,
        __n: *mut usize,
        __capacity: *mut usize,
    ) {
        let new_begin = (*this).__begin.offset((*__n as isize).wrapping_neg());
        let last = (*__first).add(*__n);
        __uninitialized_allocator_relocate_fn(
            &raw mut (*this).__front_cap as *mut allocator<Option<unsafe extern "C" fn(*mut v8_isolate::Isolate)>>,
            *__first,
            last,
            new_begin,
        );
        Self::__set_valid_range(this, new_begin, Self::end(this));
        *__n = 0;
        Self::__swap_layouts(this, __first, __n, __capacity);
        (*this).__front_cap = (*this).__begin;
    }
}

impl<_Tp: Copy> __split_buffer_size_layout<__split_buffer<_Tp>, _Tp> {
    #[inline]
    pub unsafe fn __relocate_ptr_2(this: *mut Self, __first: *mut *mut _Tp, __n: *mut usize, __capacity: *mut usize)
    where
        *mut _Tp: DestroyAt<(), 0>,
        _Tp: Ctor<*mut _Tp, 0, (), (), (), (), (), (), (), (), (), ()>,
    {
        let new_begin = (*this).__begin.offset((*__n as isize).wrapping_neg());
        let last = (*__first).add(*__n);
        __uninitialized_allocator_relocate_allocator_2(
            &raw mut (*this).__front_cap as *mut allocator<_Tp>,
            *__first,
            last,
            new_begin,
        );
        Self::__set_valid_range(this, new_begin, Self::end(this));
        *__n = 0;
        Self::__swap_layouts(this, __first, __n, __capacity);
        (*this).__front_cap = (*this).__begin;
    }

    #[inline]
    pub unsafe fn __relocate_ptr(this: *mut Self, __first: *mut *mut _Tp, __n: *mut usize, __capacity: *mut usize)
    where
        *mut _Tp: DestroyAt<(), 0>,
        _Tp: NewWithZone<*mut _Tp, (), false, (), (), false>,
    {
        let new_begin = (*this).__begin.offset((*__n as isize).wrapping_neg());
        let last = (*__first).add(*__n);
        __uninitialized_allocator_relocate_allocator(
            &raw mut (*this).__front_cap as *mut allocator<_Tp>,
            *__first,
            last,
            new_begin,
        );
        Self::__set_valid_range(this, new_begin, Self::end(this));
        *__n = 0;
        Self::__swap_layouts(this, __first, __n, __capacity);
        (*this).__front_cap = (*this).__begin;
    }

    #[inline]
    pub unsafe fn __relocate_ptr_5(this: *mut Self, __first: *mut *mut _Tp, __n: *mut usize, __capacity: *mut usize)
    where
        _Tp: Ctor<*mut _Tp, 0, (), (), (), (), (), (), (), (), (), ()>,
        *mut _Tp: DestroyAt<(), 0>,
    {
        let new_begin = (*this).__begin.offset((*__n as isize).wrapping_neg());
        let last = (*__first).add(*__n);
        __uninitialized_allocator_relocate_allocator_6(
            &raw mut (*this).__front_cap as *mut allocator<_Tp>,
            *__first,
            last,
            new_begin,
        );
        Self::__set_valid_range(this, new_begin, Self::end(this));
        *__n = 0;
        Self::__swap_layouts(this, __first, __n, __capacity);
        (*this).__front_cap = (*this).__begin;
    }

    #[inline]
    pub unsafe fn __relocate_ptr_4(this: *mut Self, __first: *mut *mut _Tp, __n: *mut usize, __capacity: *mut usize)
    where
        _Tp: Ctor<*mut _Tp, 0, (), (), (), (), (), (), (), (), (), ()>,
        *mut _Tp: DestroyAt<(), 0>,
    {
        let new_begin = (*this).__begin.offset((*__n as isize).wrapping_neg());
        let last = (*__first).add(*__n);
        __uninitialized_allocator_relocate_allocator_5(
            &raw mut (*this).__front_cap as *mut allocator<_Tp>,
            *__first,
            last,
            new_begin,
        );
        Self::__set_valid_range(this, new_begin, Self::end(this));
        *__n = 0;
        Self::__swap_layouts(this, __first, __n, __capacity);
        (*this).__front_cap = (*this).__begin;
    }

    #[inline]
    pub unsafe fn __relocate_ptr_9<const N: usize>(
        this: *mut Self,
        __first: *mut *mut _Tp,
        __n: *mut usize,
        __capacity: *mut usize,
    ) where
        _Tp: Ctor<*mut _Tp, N, (), (), (), (), (), (), (), (), (), ()>,
        *mut _Tp: DestroyAt<(), 0>,
    {
        let new_begin = (*this).__begin.offset((*__n as isize).wrapping_neg());
        let last = (*__first).add(*__n);
        __uninitialized_allocator_relocate_allocator_9::<_, N>(
            &raw mut (*this).__front_cap as *mut allocator<_Tp>,
            *__first,
            last,
            new_begin,
        );
        Self::__set_valid_range(this, new_begin, Self::end(this));
        *__n = 0;
        Self::__swap_layouts(this, __first, __n, __capacity);
        (*this).__front_cap = (*this).__begin;
    }

    #[inline]
    pub unsafe fn __relocate_with_pivot_ptr_2(
        this: *mut Self,
        __pivot: *mut _Tp,
        __first: *mut *mut _Tp,
        __n: *mut usize,
        __capacity: *mut usize,
    ) -> *mut _Tp
    where
        *mut _Tp: DestroyAt<(), 0>,
        _Tp: Ctor<*mut _Tp, 0, (), (), (), (), (), (), (), (), (), ()>,
    {
        let result = (*this).__begin;
        let last = (*__first).add(*__n);
        // We relocate elements in reverse order to ensure that a throwing relocation operation leaves the
        // buffer in a valid state.
        __uninitialized_allocator_relocate_allocator_2(
            &raw mut (*this).__front_cap as *mut allocator<_Tp>,
            __pivot,
            last,
            Self::end(this),
        );
        let relocated_so_far: isize = rt::ptr_diff(last, __pivot);
        (*this).__size = (*this).__size.wrapping_add(relocated_so_far as usize);
        *__n = (*__n).wrapping_sub(relocated_so_far as usize); // The objects in [__pivot, __last) have been destroyed by relocating them.
        let new_begin = (*this).__begin.offset((*__n as isize).wrapping_neg());
        __uninitialized_allocator_relocate_allocator_2(
            &raw mut (*this).__front_cap as *mut allocator<_Tp>,
            *__first,
            __pivot,
            new_begin,
        );
        (*this).__begin = new_begin;
        (*this).__size = (*this).__size.wrapping_add(*__n);
        *__n = 0; // All the objects have been destroyed by relocating them.
        Self::__swap_layouts(this, __first, __n, __capacity);
        (*this).__front_cap = (*this).__begin;
        result
    }

    #[inline]
    pub unsafe fn __relocate_with_pivot_ptr(
        this: *mut Self,
        __pivot: *mut _Tp,
        __first: *mut *mut _Tp,
        __n: *mut usize,
        __capacity: *mut usize,
    ) -> *mut _Tp
    where
        *mut _Tp: DestroyAt<(), 0>,
        _Tp: NewWithZone<*mut _Tp, (), false, (), (), false>,
    {
        let result = (*this).__begin;
        let last = (*__first).add(*__n);
        // We relocate elements in reverse order to ensure that a throwing relocation operation leaves the
        // buffer in a valid state.
        __uninitialized_allocator_relocate_allocator(
            &raw mut (*this).__front_cap as *mut allocator<_Tp>,
            __pivot,
            last,
            Self::end(this),
        );
        let relocated_so_far: isize = rt::ptr_diff(last, __pivot);
        (*this).__size = (*this).__size.wrapping_add(relocated_so_far as usize);
        *__n = (*__n).wrapping_sub(relocated_so_far as usize); // The objects in [__pivot, __last) have been destroyed by relocating them.
        let new_begin = (*this).__begin.offset((*__n as isize).wrapping_neg());
        __uninitialized_allocator_relocate_allocator(
            &raw mut (*this).__front_cap as *mut allocator<_Tp>,
            *__first,
            __pivot,
            new_begin,
        );
        (*this).__begin = new_begin;
        (*this).__size = (*this).__size.wrapping_add(*__n);
        *__n = 0; // All the objects have been destroyed by relocating them.
        Self::__swap_layouts(this, __first, __n, __capacity);
        (*this).__front_cap = (*this).__begin;
        result
    }
}

pub type SplitBufferFn = __split_buffer<
    PairFn_3<
        Option<unsafe extern "C" fn(*mut v8_isolate::Isolate, *mut EmbedderGraph, *mut rt::c_void)>,
        *mut rt::c_void,
    >,
>;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SplitBufferFnAllocator {
    pub base: SplitBufferSizeLayoutFnAllocator,
}

impl<T: Copy> SplitBufferAllocator<*mut T> {
    #[inline]
    pub unsafe fn with_cap(mut __cap: usize, __start: usize, __a: allocator<*mut T>) -> Self {
        let mut this = Self { base: __split_buffer_pointer_layout::with_alloc(__a) };
        if __cap > 0 {
            let allocation = __allocate_at_least_mut::<_, __allocation_result<*mut *mut T>, _>(
                __split_buffer_pointer_layout::__get_allocator(
                    &raw mut this as *mut __split_buffer_pointer_layout<*mut T>,
                ),
                __cap,
            );
            __split_buffer_pointer_layout::__set_data(
                &raw mut this as *mut __split_buffer_pointer_layout<*mut T>,
                allocation.ptr,
            );
            __cap = allocation.count;
        }
        let begin =
            __split_buffer_pointer_layout::__front_cap(&raw mut this as *mut __split_buffer_pointer_layout<*mut T>)
                .add(__start);
        __split_buffer_pointer_layout::__set_valid_range(
            &raw mut this as *mut __split_buffer_pointer_layout<*mut T>,
            begin,
            begin,
        );
        __split_buffer_pointer_layout::__set_capacity(
            &raw mut this as *mut __split_buffer_pointer_layout<*mut T>,
            __cap,
        );
        this
    }
}

impl<T: Copy> SplitBufferRecyclingZoneAllocator<*mut T> {
    #[inline]
    pub unsafe fn with_cap(mut __cap: usize, __start: usize, __a: RecyclingZoneAllocator<*mut T>) -> Self {
        let mut this = Self { base: SplitBufferPointerLayoutPtrRecyclingZoneAllocator::new(__a) };
        if __cap > 0 {
            let allocation = __allocate_at_least_mut::<_, __allocation_result<*mut *mut T>, _>(
                SplitBufferPointerLayoutPtrRecyclingZoneAllocator::__get_allocator(
                    &raw mut this as *mut SplitBufferPointerLayoutPtrRecyclingZoneAllocator<*mut T>,
                ),
                __cap,
            );
            SplitBufferPointerLayoutPtrRecyclingZoneAllocator::__set_data(
                &raw mut this as *mut SplitBufferPointerLayoutPtrRecyclingZoneAllocator<*mut T>,
                allocation.ptr,
            );
            __cap = allocation.count;
        }
        let begin = SplitBufferPointerLayoutPtrRecyclingZoneAllocator::__front_cap(
            &raw mut this as *mut SplitBufferPointerLayoutPtrRecyclingZoneAllocator<*mut T>,
        )
        .add(__start);
        SplitBufferPointerLayoutPtrRecyclingZoneAllocator::__set_valid_range(
            &raw mut this as *mut SplitBufferPointerLayoutPtrRecyclingZoneAllocator<*mut T>,
            begin,
            begin,
        );
        SplitBufferPointerLayoutPtrRecyclingZoneAllocator::__set_capacity(
            &raw mut this as *mut SplitBufferPointerLayoutPtrRecyclingZoneAllocator<*mut T>,
            __cap,
        );
        this
    }
}

impl<_Tp: Copy> __split_buffer<_Tp> {
    #[inline]
    pub unsafe fn clear_2(this: *mut Self)
    where
        *mut _Tp: DestroyAt<(), 0>,
    {
        Self::__destruct_at_end_ptr(
            this,
            __split_buffer_size_layout::begin(this as *mut __split_buffer_size_layout<Self, _Tp>),
        );
    }

    #[inline]
    pub unsafe fn clear_3(this: *mut Self)
    where
        *mut _Tp: DestroyAt<(), 0>,
    {
        Self::__destruct_at_end_ptr_2(
            this,
            __split_buffer_size_layout::begin(this as *mut __split_buffer_size_layout<Self, _Tp>),
        );
    }

    #[inline]
    pub unsafe fn __destruct_at_end_ptr(this: *mut Self, __new_last: *mut _Tp)
    where
        *mut _Tp: DestroyAt<(), 0>,
    {
        Self::__destruct_at_end_with_false_type_ptr(this, __new_last, rt::zeroed!(false_type));
    }

    #[inline]
    pub unsafe fn __destruct_at_end_ptr_2(this: *mut Self, __new_last: *mut _Tp)
    where
        *mut _Tp: DestroyAt<(), 0>,
    {
        Self::__destruct_at_end_with_false_type_ptr_2(this, __new_last, rt::zeroed!(false_type));
    }

    #[inline]
    pub unsafe fn __destruct_at_end_with_false_type_ptr(this: *mut Self, __new_last: *mut _Tp, p2: false_type)
    where
        *mut _Tp: DestroyAt<(), 0>,
    {
        let mut end = __split_buffer_size_layout::end(this as *mut __split_buffer_size_layout<Self, _Tp>);
        // Updating begin at every iteration is unnecessary because destruction can't throw.
        while __new_last != end {
            end = end.sub(1);
            allocator_traits::<allocator<_Tp>>::destroy::<_, (), 0>(
                *__split_buffer_size_layout::__get_allocator(this as *mut __split_buffer_size_layout<Self, _Tp>),
                end,
            );
        }
        __split_buffer_size_layout::__set_sentinel(this as *mut __split_buffer_size_layout<Self, _Tp>, end);
    }

    #[inline]
    pub unsafe fn __destruct_at_end_with_false_type_ptr_2(this: *mut Self, __new_last: *mut _Tp, p2: false_type)
    where
        *mut _Tp: DestroyAt<(), 0>,
    {
        let mut end: *mut _Tp = __split_buffer_size_layout::end(this as *mut __split_buffer_size_layout<Self, _Tp>);
        // Updating begin at every iteration is unnecessary because destruction can't throw.
        while __new_last != end {
            end = end.sub(1);
            allocator_traits::<allocator<_Tp>>::destroy::<_, (), 0>(
                *__split_buffer_size_layout::__get_allocator(this as *mut __split_buffer_size_layout<Self, _Tp>),
                end,
            );
        }
        __split_buffer_size_layout::__set_sentinel(this as *mut __split_buffer_size_layout<Self, _Tp>, end);
    }

    #[inline]
    pub unsafe fn new(mut __cap: usize, __start: usize, __a: allocator<_Tp>) -> Self
    where
        allocator<_Tp>: Allocate<_Tp>,
    {
        let mut this = Self { base: __split_buffer_size_layout::new(__a) };
        if __cap > 0 {
            let allocation = __allocate_at_least_mut::<_, __allocation_result<*mut _Tp>, _>(
                __split_buffer_size_layout::__get_allocator(
                    &raw mut this as *mut __split_buffer_size_layout<Self, _Tp>,
                ),
                __cap,
            );
            __split_buffer_size_layout::__set_data(
                &raw mut this as *mut __split_buffer_size_layout<Self, _Tp>,
                allocation.ptr,
            );
            __cap = allocation.count;
        }
        let begin =
            __split_buffer_size_layout::__front_cap(&raw mut this as *mut __split_buffer_size_layout<Self, _Tp>)
                .add(__start);
        __split_buffer_size_layout::__set_valid_range(
            &raw mut this as *mut __split_buffer_size_layout<Self, _Tp>,
            begin,
            begin,
        );
        __split_buffer_size_layout::__set_capacity(&raw mut this as *mut __split_buffer_size_layout<Self, _Tp>, __cap);
        this
    }

    #[inline]
    pub unsafe fn destroy_2(this: *mut Self)
    where
        *mut _Tp: DestroyAt<(), 0>,
    {
        Self::clear_2(this);
        if !__split_buffer_size_layout::__front_cap(this as *mut __split_buffer_size_layout<Self, _Tp>).is_null() {
            allocator_traits::deallocate(
                __split_buffer_size_layout::__get_allocator(this as *mut __split_buffer_size_layout<Self, _Tp>),
                __split_buffer_size_layout::__front_cap(this as *mut __split_buffer_size_layout<Self, _Tp>),
                __split_buffer_size_layout::capacity(this as *const __split_buffer_size_layout<Self, _Tp>),
            );
        }
    }

    #[inline]
    pub unsafe fn destroy_4(this: *mut Self)
    where
        *mut _Tp: DestroyAt<(), 0>,
    {
        Self::clear_3(this);
        if !__split_buffer_size_layout::__front_cap(this as *mut __split_buffer_size_layout<Self, _Tp>).is_null() {
            allocator_traits::<allocator<_Tp>>::deallocate_allocator(
                __split_buffer_size_layout::__get_allocator(this as *mut __split_buffer_size_layout<Self, _Tp>),
                __split_buffer_size_layout::__front_cap(this as *mut __split_buffer_size_layout<Self, _Tp>),
                __split_buffer_size_layout::capacity(this as *const __split_buffer_size_layout<Self, _Tp>),
            );
        }
    }

    #[inline]
    pub unsafe fn emplace_back_2(this: *mut Self, __args: *const _Tp)
    where
        SplitBufferConstructTransaction<_Tp, allocator<_Tp>, Self>: rt::Destroy,
        Self: rt::Destroy,
        allocator<_Tp>: Allocate<_Tp>,
    {
        let mut end = __split_buffer_size_layout::end(this as *mut __split_buffer_size_layout<Self, _Tp>);
        if __split_buffer_size_layout::__back_spare(this as *const __split_buffer_size_layout<Self, _Tp>) == 0 {
            if __split_buffer_size_layout::__front_spare(this as *const __split_buffer_size_layout<Self, _Tp>) > 0 {
                let mut d =
                    __split_buffer_size_layout::__front_spare(this as *const __split_buffer_size_layout<Self, _Tp>)
                        as isize;
                d = d.wrapping_add(1) / 2;
                end = move_(
                    __split_buffer_size_layout::begin(this as *mut __split_buffer_size_layout<Self, _Tp>),
                    end,
                    __split_buffer_size_layout::begin(this as *mut __split_buffer_size_layout<Self, _Tp>)
                        .offset(d.wrapping_neg()),
                );
                __split_buffer_size_layout::__set_valid_range(
                    this as *mut __split_buffer_size_layout<Self, _Tp>,
                    __split_buffer_size_layout::begin(this as *mut __split_buffer_size_layout<Self, _Tp>)
                        .offset(d.wrapping_neg()),
                    end,
                );
            } else {
                let c: usize = 2usize
                    .wrapping_mul(__split_buffer_size_layout::capacity(
                        this as *const __split_buffer_size_layout<Self, _Tp>,
                    ))
                    .max(1);
                rt::scoped!(
                    Self,
                    t = Self::new(
                        c,
                        c / 4,
                        *__split_buffer_size_layout::__get_allocator(
                            this as *mut __split_buffer_size_layout<Self, _Tp>
                        )
                    )
                );
                Self::__construct_at_end_ptr(
                    &raw mut t,
                    move_iterator::new(__split_buffer_size_layout::begin(
                        this as *mut __split_buffer_size_layout<Self, _Tp>,
                    )),
                    move_iterator::new(end),
                );
                __split_buffer_size_layout::__swap_without_allocator(
                    this as *mut __split_buffer_size_layout<Self, _Tp>,
                    &raw mut t.base,
                );
            }
        }
        allocator_traits::<allocator<_Tp>>::construct_with_arg_ref(
            *__split_buffer_size_layout::__get_allocator(this as *mut __split_buffer_size_layout<Self, _Tp>),
            end,
            *__args,
        );
        end = end.add(1);
        __split_buffer_size_layout::__set_sentinel(this as *mut __split_buffer_size_layout<Self, _Tp>, end);
    }

    #[inline]
    pub unsafe fn emplace_back_move(this: *mut Self, __args: *mut _Tp)
    where
        SplitBufferConstructTransaction<_Tp, allocator<_Tp>, Self>: rt::Destroy,
        Self: rt::Destroy,
        allocator<_Tp>: Allocate<_Tp>,
    {
        let mut end = __split_buffer_size_layout::end(this as *mut __split_buffer_size_layout<Self, _Tp>);
        if __split_buffer_size_layout::__back_spare(this as *const __split_buffer_size_layout<Self, _Tp>) == 0 {
            if __split_buffer_size_layout::__front_spare(this as *const __split_buffer_size_layout<Self, _Tp>) > 0 {
                let mut d =
                    __split_buffer_size_layout::__front_spare(this as *const __split_buffer_size_layout<Self, _Tp>)
                        as isize;
                d = d.wrapping_add(1) / 2;
                end = move_(
                    __split_buffer_size_layout::begin(this as *mut __split_buffer_size_layout<Self, _Tp>),
                    end,
                    __split_buffer_size_layout::begin(this as *mut __split_buffer_size_layout<Self, _Tp>)
                        .offset(d.wrapping_neg()),
                );
                __split_buffer_size_layout::__set_valid_range(
                    this as *mut __split_buffer_size_layout<Self, _Tp>,
                    __split_buffer_size_layout::begin(this as *mut __split_buffer_size_layout<Self, _Tp>)
                        .offset(d.wrapping_neg()),
                    end,
                );
            } else {
                let c: usize = 2usize
                    .wrapping_mul(__split_buffer_size_layout::capacity(
                        this as *const __split_buffer_size_layout<Self, _Tp>,
                    ))
                    .max(1);
                rt::scoped!(
                    Self,
                    t = Self::new(
                        c,
                        c / 4,
                        *__split_buffer_size_layout::__get_allocator(
                            this as *mut __split_buffer_size_layout<Self, _Tp>
                        )
                    )
                );
                Self::__construct_at_end_ptr(
                    &raw mut t,
                    move_iterator::new(__split_buffer_size_layout::begin(
                        this as *mut __split_buffer_size_layout<Self, _Tp>,
                    )),
                    move_iterator::new(end),
                );
                __split_buffer_size_layout::__swap_without_allocator(
                    this as *mut __split_buffer_size_layout<Self, _Tp>,
                    &raw mut t.base,
                );
            }
        }
        allocator_traits::<allocator<_Tp>>::construct_with_arg_ref(
            *__split_buffer_size_layout::__get_allocator(this as *mut __split_buffer_size_layout<Self, _Tp>),
            end,
            *__args,
        );
        end = end.add(1);
        __split_buffer_size_layout::__set_sentinel(this as *mut __split_buffer_size_layout<Self, _Tp>, end);
    }

    #[inline]
    pub unsafe fn emplace_back_move_2<const N: usize>(this: *mut Self, __args: *mut _Tp)
    where
        SplitBufferConstructTransaction<_Tp, allocator<_Tp>, Self>: rt::Destroy,
        Self: rt::Destroy,
        allocator<_Tp>: Allocate<_Tp>,
    {
        let mut end = __split_buffer_size_layout::end(this as *mut __split_buffer_size_layout<Self, _Tp>);
        if __split_buffer_size_layout::__back_spare(this as *const __split_buffer_size_layout<Self, _Tp>) == 0 {
            if __split_buffer_size_layout::__front_spare(this as *const __split_buffer_size_layout<Self, _Tp>) > 0 {
                let mut d =
                    __split_buffer_size_layout::__front_spare(this as *const __split_buffer_size_layout<Self, _Tp>)
                        as isize;
                d = d.wrapping_add(1) / 2;
                end = move_ptr_2::<_, N>(
                    __split_buffer_size_layout::begin(this as *mut __split_buffer_size_layout<Self, _Tp>),
                    end,
                    __split_buffer_size_layout::begin(this as *mut __split_buffer_size_layout<Self, _Tp>)
                        .offset(d.wrapping_neg()),
                );
                __split_buffer_size_layout::__set_valid_range(
                    this as *mut __split_buffer_size_layout<Self, _Tp>,
                    __split_buffer_size_layout::begin(this as *mut __split_buffer_size_layout<Self, _Tp>)
                        .offset(d.wrapping_neg()),
                    end,
                );
            } else {
                let c: usize = 2usize
                    .wrapping_mul(__split_buffer_size_layout::capacity(
                        this as *const __split_buffer_size_layout<Self, _Tp>,
                    ))
                    .max(1);
                rt::scoped!(
                    Self,
                    t = Self::new(
                        c,
                        c / 4,
                        *__split_buffer_size_layout::__get_allocator(
                            this as *mut __split_buffer_size_layout<Self, _Tp>
                        )
                    )
                );
                Self::__construct_at_end_ptr_move_iterator_2(
                    &raw mut t,
                    move_iterator::new(__split_buffer_size_layout::begin(
                        this as *mut __split_buffer_size_layout<Self, _Tp>,
                    )),
                    move_iterator::new(end),
                );
                __split_buffer_size_layout::__swap_without_allocator(
                    this as *mut __split_buffer_size_layout<Self, _Tp>,
                    &raw mut t.base,
                );
            }
        }
        allocator_traits::<allocator<_Tp>>::construct_with_arg_ref_2(
            *__split_buffer_size_layout::__get_allocator(this as *mut __split_buffer_size_layout<Self, _Tp>),
            end,
            __args,
        );
        end = end.add(1);
        __split_buffer_size_layout::__set_sentinel(this as *mut __split_buffer_size_layout<Self, _Tp>, end);
    }

    #[inline]
    pub unsafe fn emplace_back(this: *mut Self, __args: *mut _Tp)
    where
        SplitBufferConstructTransaction<_Tp, allocator<_Tp>, Self>: rt::Destroy,
        Self: rt::Destroy,
        allocator<_Tp>: Allocate<_Tp>,
        _Tp: NewWithZone<*mut _Tp, (), false, (), (), false> + OpAssign<*mut _Tp, (), (), ()>,
    {
        let mut end = __split_buffer_size_layout::end(this as *mut __split_buffer_size_layout<Self, _Tp>);
        if __split_buffer_size_layout::__back_spare(this as *const __split_buffer_size_layout<Self, _Tp>) == 0 {
            if __split_buffer_size_layout::__front_spare(this as *const __split_buffer_size_layout<Self, _Tp>) > 0 {
                let mut d =
                    __split_buffer_size_layout::__front_spare(this as *const __split_buffer_size_layout<Self, _Tp>)
                        as isize;
                d = d.wrapping_add(1) / 2;
                end = move_ptr(
                    __split_buffer_size_layout::begin(this as *mut __split_buffer_size_layout<Self, _Tp>),
                    end,
                    __split_buffer_size_layout::begin(this as *mut __split_buffer_size_layout<Self, _Tp>)
                        .offset(d.wrapping_neg()),
                );
                __split_buffer_size_layout::__set_valid_range(
                    this as *mut __split_buffer_size_layout<Self, _Tp>,
                    __split_buffer_size_layout::begin(this as *mut __split_buffer_size_layout<Self, _Tp>)
                        .offset(d.wrapping_neg()),
                    end,
                );
            } else {
                let c: usize = 2usize
                    .wrapping_mul(__split_buffer_size_layout::capacity(
                        this as *const __split_buffer_size_layout<Self, _Tp>,
                    ))
                    .max(1);
                rt::scoped!(
                    Self,
                    t = Self::new(
                        c,
                        c / 4,
                        *__split_buffer_size_layout::__get_allocator(
                            this as *mut __split_buffer_size_layout<Self, _Tp>
                        )
                    )
                );
                Self::__construct_at_end_ptr_move_iterator(
                    &raw mut t,
                    move_iterator::new(__split_buffer_size_layout::begin(
                        this as *mut __split_buffer_size_layout<Self, _Tp>,
                    )),
                    move_iterator::new(end),
                );
                __split_buffer_size_layout::__swap_without_allocator(
                    this as *mut __split_buffer_size_layout<Self, _Tp>,
                    &raw mut t.base,
                );
            }
        }
        allocator_traits::construct_with_arg::<_, _, (), false, (), (), false>(
            *__split_buffer_size_layout::__get_allocator(this as *mut __split_buffer_size_layout<Self, _Tp>),
            end,
            __args,
        );
        end = end.add(1);
        __split_buffer_size_layout::__set_sentinel(this as *mut __split_buffer_size_layout<Self, _Tp>, end);
    }

    #[inline]
    pub unsafe fn emplace_back_move_3(this: *mut Self, __args: *mut _Tp)
    where
        SplitBufferConstructTransaction<_Tp, allocator<_Tp>, Self>: rt::Destroy,
        Self: rt::Destroy,
        allocator<_Tp>: Allocate<_Tp>,
        _Tp: Ctor<*mut _Tp, 0, (), (), (), (), (), (), (), (), (), ()> + OpAssign<*mut _Tp, (), (), ()>,
    {
        let mut end = __split_buffer_size_layout::end(this as *mut __split_buffer_size_layout<Self, _Tp>);
        if __split_buffer_size_layout::__back_spare(this as *const __split_buffer_size_layout<Self, _Tp>) == 0 {
            if __split_buffer_size_layout::__front_spare(this as *const __split_buffer_size_layout<Self, _Tp>) > 0 {
                let mut d =
                    __split_buffer_size_layout::__front_spare(this as *const __split_buffer_size_layout<Self, _Tp>)
                        as isize;
                d = d.wrapping_add(1) / 2;
                end = move_ptr(
                    __split_buffer_size_layout::begin(this as *mut __split_buffer_size_layout<Self, _Tp>),
                    end,
                    __split_buffer_size_layout::begin(this as *mut __split_buffer_size_layout<Self, _Tp>)
                        .offset(d.wrapping_neg()),
                );
                __split_buffer_size_layout::__set_valid_range(
                    this as *mut __split_buffer_size_layout<Self, _Tp>,
                    __split_buffer_size_layout::begin(this as *mut __split_buffer_size_layout<Self, _Tp>)
                        .offset(d.wrapping_neg()),
                    end,
                );
            } else {
                let c: usize = 2usize
                    .wrapping_mul(__split_buffer_size_layout::capacity(
                        this as *const __split_buffer_size_layout<Self, _Tp>,
                    ))
                    .max(1);
                rt::scoped!(
                    Self,
                    t = Self::new(
                        c,
                        c / 4,
                        *__split_buffer_size_layout::__get_allocator(
                            this as *mut __split_buffer_size_layout<Self, _Tp>
                        )
                    )
                );
                Self::__construct_at_end_ptr_move_iterator_3(
                    &raw mut t,
                    move_iterator::new(__split_buffer_size_layout::begin(
                        this as *mut __split_buffer_size_layout<Self, _Tp>,
                    )),
                    move_iterator::new(end),
                );
                __split_buffer_size_layout::__swap_without_allocator(
                    this as *mut __split_buffer_size_layout<Self, _Tp>,
                    &raw mut t.base,
                );
            }
        }
        allocator_traits::<allocator<_Tp>>::construct_with_arg_ref_3::<_, _, _, 0>(
            *__split_buffer_size_layout::__get_allocator(this as *mut __split_buffer_size_layout<Self, _Tp>),
            end,
            __args,
        );
        end = end.add(1);
        __split_buffer_size_layout::__set_sentinel(this as *mut __split_buffer_size_layout<Self, _Tp>, end);
    }
}

impl SplitBufferUsize {
    #[inline]
    pub unsafe fn new_2(mut __cap: usize, __start: usize, __a: allocator<usize>) -> Self {
        let mut this = Self { base: __split_buffer_size_layout::new(__a) };
        if __cap > 0 {
            let allocation = __allocate_at_least_mut::<_, __allocation_result<*mut usize>, _>(
                __split_buffer_size_layout::__get_allocator(
                    &raw mut this as *mut __split_buffer_size_layout<Self, usize>,
                ),
                __cap,
            );
            __split_buffer_size_layout::__set_data(
                &raw mut this as *mut __split_buffer_size_layout<Self, usize>,
                allocation.ptr,
            );
            __cap = allocation.count;
        }
        let begin =
            __split_buffer_size_layout::__front_cap(&raw mut this as *mut __split_buffer_size_layout<Self, usize>)
                .add(__start);
        __split_buffer_size_layout::__set_valid_range(
            &raw mut this as *mut __split_buffer_size_layout<Self, usize>,
            begin,
            begin,
        );
        __split_buffer_size_layout::__set_capacity(
            &raw mut this as *mut __split_buffer_size_layout<Self, usize>,
            __cap,
        );
        this
    }
}

impl SplitBufferFnAllocator {
    #[inline]
    pub unsafe fn clear(this: *mut Self) {
        Self::__destruct_at_end(
            this,
            SplitBufferSizeLayoutFnAllocator::begin(this as *mut SplitBufferSizeLayoutFnAllocator),
        );
    }

    #[inline]
    pub unsafe fn __destruct_at_end(
        this: *mut Self,
        __new_last: *mut Option<unsafe extern "C" fn(*mut v8_isolate::Isolate)>,
    ) {
        Self::__destruct_at_end_with_false_type(this, __new_last, rt::zeroed!(false_type));
    }

    #[inline]
    pub unsafe fn __destruct_at_end_with_false_type(
        this: *mut Self,
        __new_last: *mut Option<unsafe extern "C" fn(*mut v8_isolate::Isolate)>,
        p2: false_type,
    ) {
        // Updating begin at every iteration is unnecessary because destruction can't throw.
        let end = __new_last;
        SplitBufferSizeLayoutFnAllocator::__set_sentinel(this as *mut SplitBufferSizeLayoutFnAllocator, end);
    }

    #[inline]
    pub unsafe fn new(
        mut __cap: usize,
        __start: usize,
        __a: allocator<Option<unsafe extern "C" fn(*mut v8_isolate::Isolate)>>,
    ) -> Self {
        let mut this = Self { base: SplitBufferSizeLayoutFnAllocator::new(__a) };
        if __cap > 0 {
            let allocation = __allocate_at_least_mut::<_, AllocationResultFnPtr, _>(
                SplitBufferSizeLayoutFnAllocator::__get_allocator(
                    &raw mut this as *mut SplitBufferSizeLayoutFnAllocator,
                ),
                __cap,
            );
            SplitBufferSizeLayoutFnAllocator::__set_data(
                &raw mut this as *mut SplitBufferSizeLayoutFnAllocator,
                allocation.ptr,
            );
            __cap = allocation.count;
        }
        let begin =
            SplitBufferSizeLayoutFnAllocator::__front_cap(&raw mut this as *mut SplitBufferSizeLayoutFnAllocator)
                .add(__start);
        SplitBufferSizeLayoutFnAllocator::__set_valid_range(
            &raw mut this as *mut SplitBufferSizeLayoutFnAllocator,
            begin,
            begin,
        );
        SplitBufferSizeLayoutFnAllocator::__set_capacity(&raw mut this as *mut SplitBufferSizeLayoutFnAllocator, __cap);
        this
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        Self::clear(this);
        if !SplitBufferSizeLayoutFnAllocator::__front_cap(this as *mut SplitBufferSizeLayoutFnAllocator).is_null() {
            allocator_traits::<allocator<Option<unsafe extern "C" fn(*mut v8_isolate::Isolate)>>>::deallocate_fn(
                SplitBufferSizeLayoutFnAllocator::__get_allocator(this as *mut SplitBufferSizeLayoutFnAllocator),
                SplitBufferSizeLayoutFnAllocator::__front_cap(this as *mut SplitBufferSizeLayoutFnAllocator),
                SplitBufferSizeLayoutFnAllocator::capacity(this as *const SplitBufferSizeLayoutFnAllocator),
            );
        }
    }
}

impl rt::Destroy for __split_buffer<SharedLibraryAddress> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<SharedLibraryAddress>) { __split_buffer::destroy_2(this) }
}

pub type SplitBufferConstructTransactionFn = SplitBufferConstructTransaction<
    *mut PairFn_3<Option<unsafe extern "C" fn(*mut v8_isolate::Isolate, *mut rt::c_void)>, *mut rt::c_void>,
    allocator<*mut PairFn_3<Option<unsafe extern "C" fn(*mut v8_isolate::Isolate, *mut rt::c_void)>, *mut rt::c_void>>,
    SplitBufferAllocator<
        *mut PairFn_3<Option<unsafe extern "C" fn(*mut v8_isolate::Isolate, *mut rt::c_void)>, *mut rt::c_void>,
    >,
>;

impl<_Allocator: Copy> __split_buffer_2<i32, _Allocator> {
    #[inline]
    pub unsafe fn new(mut __cap: usize, __start: usize, __a: _Allocator) -> Self
    where
        _Allocator: Allocate<i32>,
    {
        let mut this = Self { base: __split_buffer_size_layout_2::new(__a) };
        if __cap > 0 {
            let allocation = __allocate_at_least_mut::<_, __allocation_result<*mut i32>, _>(
                __split_buffer_size_layout_2::__get_allocator(
                    &raw mut this as *mut __split_buffer_size_layout_2<i32, _Allocator>,
                ),
                __cap,
            );
            __split_buffer_size_layout_2::__set_data(
                &raw mut this as *mut __split_buffer_size_layout_2<i32, _Allocator>,
                allocation.ptr,
            );
            __cap = allocation.count;
        }
        let begin = __split_buffer_size_layout_2::__front_cap(
            &raw mut this as *mut __split_buffer_size_layout_2<i32, _Allocator>,
        )
        .add(__start);
        __split_buffer_size_layout_2::__set_valid_range(
            &raw mut this as *mut __split_buffer_size_layout_2<i32, _Allocator>,
            begin,
            begin,
        );
        __split_buffer_size_layout_2::__set_capacity(
            &raw mut this as *mut __split_buffer_size_layout_2<i32, _Allocator>,
            __cap,
        );
        this
    }
}

impl<_Tp: Copy> crate::lib::vector::New<_Tp> for __split_buffer<_Tp>
where
    allocator<_Tp>: Allocate<_Tp>,
{
    #[inline(always)]
    unsafe fn new(__cap: usize, __start: usize, __a: allocator<_Tp>) -> Self {
        __split_buffer::<_Tp>::new(__cap, __start, __a)
    }
}

impl<_Tp: Copy> EmplaceBack<_Tp, *const _Tp> for __split_buffer<_Tp>
where
    SplitBufferConstructTransaction<_Tp, allocator<_Tp>, Self>: rt::Destroy,
    Self: rt::Destroy,
    allocator<_Tp>: Allocate<_Tp>,
{
    #[inline(always)]
    unsafe fn emplace_back(this: *mut Self, __args: *const _Tp) { __split_buffer::<_Tp>::emplace_back_2(this, __args) }
}
