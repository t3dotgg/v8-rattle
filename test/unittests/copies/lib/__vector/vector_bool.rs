//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__vector/vector_bool.h

use crate::lib::__memory::allocator::allocator_usize;
use crate::lib::__memory::allocator_traits::allocator_traits_allocator_usize;
use crate::lib::__utility::exchange::{__exchange_usize_i32, __exchange_usize_ptr_mutrtcvoid};
use crate::lib::__vector::vector_bool::{vector_bool, vector_bool___destroy_vector};
use crate::src::copies::lib::__algorithm::copy_n::copy_n_usize_ptr_usize_usize_ptr_0;
use crate::src::copies::lib::initializer_list::initializer_list_bool;
use crate::test_::unittests::copies::lib::__algorithm::copy::{__copy_const_bool_ptr_b7b7, __copy_d4a6};
use crate::test_::unittests::copies::lib::__algorithm::fill_n::fill_n_0ba8;
use crate::test_::unittests::copies::lib::__bit_reference::__bit_iterator_vector_bool_1;
use crate::test_::unittests::copies::lib::__iterator::distance::distance___bit_iterator_vector_bool_1;
use crate::test_::unittests::copies::lib::__utility::exception_guard::{
    __Cr___exception_guard_noexceptions___destroy_vector_f5692,
    __Cr___make_exception_guard___destroy_vector___destroy_vector_135_d8766,
};

impl vector_bool {
    #[inline]
    pub unsafe fn begin_const(this: *const Self) -> __bit_iterator_vector_bool_1 { Self::__make_iter_const(this, 0) }

    #[inline]
    pub unsafe fn end_const(this: *const Self) -> __bit_iterator_vector_bool_1 {
        Self::__make_iter_const(this, (*this).__size_)
    }

    #[inline]
    pub unsafe fn __init_with_size_bc76(
        this: *mut Self,
        __first: __bit_iterator_vector_bool_1,
        __last: __bit_iterator_vector_bool_1,
        __n: usize,
    ) {
        let mut guard = rt::room!(__Cr___exception_guard_noexceptions___destroy_vector_f5692);
        __Cr___make_exception_guard___destroy_vector___destroy_vector_135_d8766(
            &raw mut guard,
            vector_bool___destroy_vector::new(this),
        );
        if __n > 0 {
            Self::__vallocate(this, __n);
            Self::__construct_at_end_606c(this, __first, __last, __n);
        }
        __Cr___exception_guard_noexceptions___destroy_vector_f5692::__complete(&raw mut guard);
    }

    #[inline]
    pub unsafe fn __make_iter_const(this: *const Self, __pos: usize) -> __bit_iterator_vector_bool_1 {
        __bit_iterator_vector_bool_1::new((*this).__begin_.add(__pos / 64), (__pos % 64) as u32)
    }

    #[inline]
    pub unsafe fn __construct_at_end_const_bool_ptr_const_bool_ptr(
        this: *mut Self,
        __first: *const bool,
        __last: *const bool,
        __n: usize,
    ) {
        __copy_const_bool_ptr_b7b7(__first, __last, Self::end(this));
        (*this).__size_ = (*this).__size_.wrapping_add(__n);
        if Self::end(this).__ctz_ != 0 {
            fill_n_0ba8(Self::end(this), 64u32.wrapping_sub(Self::end(this).__ctz_), &0);
        }
    }

    #[inline]
    pub unsafe fn __construct_at_end_606c(
        this: *mut Self,
        __first: __bit_iterator_vector_bool_1,
        __last: __bit_iterator_vector_bool_1,
        __n: usize,
    ) {
        __copy_d4a6(__first, __last, Self::end(this));
        (*this).__size_ = (*this).__size_.wrapping_add(__n);
        if Self::end(this).__ctz_ != 0 {
            fill_n_0ba8(Self::end(this), 64u32.wrapping_sub(Self::end(this).__ctz_), &0);
        }
    }

    #[inline]
    pub unsafe fn ctor___bit_iterator_vector_bool_1_0(
        this: *mut Self,
        __first: __bit_iterator_vector_bool_1,
        __last: __bit_iterator_vector_bool_1,
    ) {
        (*this).__begin_ = std::ptr::null_mut::<usize>();
        (*this).__size_ = 0;
        (*this).__cap_ = 0;
        let n = distance___bit_iterator_vector_bool_1(__first, __last) as usize;
        Self::__init_with_size_bc76(this, __first, __last, n);
    }

    #[inline]
    pub unsafe fn ctor_initializer_list_bool(this: *mut Self, __il: initializer_list_bool) {
        (*this).__begin_ = std::ptr::null_mut::<usize>();
        (*this).__size_ = 0;
        (*this).__cap_ = 0;
        let n: usize = __il.size();
        if n > 0 {
            Self::__vallocate(this, n);
            Self::__construct_at_end_const_bool_ptr_const_bool_ptr(this, __il.begin(), __il.end(), n);
        }
    }

    #[inline]
    pub unsafe fn ctor_vector_bool_ref(this: *mut Self, __v: *const Self) {
        (*this).__begin_ = std::ptr::null_mut::<usize>();
        (*this).__size_ = 0;
        (*this).__cap_ = 0;
        _ = allocator_traits_allocator_usize::select_on_container_copy_construction_allocator_usize_0(
            *(__v as *const allocator_usize),
        );
        if Self::size(__v) > 0 {
            Self::__vallocate(this, Self::size(__v));
            copy_n_usize_ptr_usize_usize_ptr_0(
                (*__v).__begin_,
                Self::__external_cap_to_internal(Self::size(__v)),
                (*this).__begin_,
            );
            (*this).__size_ = Self::size(__v);
        }
    }

    #[inline]
    pub unsafe fn new_vector_bool_ref(__v: *mut Self) -> Self {
        Self {
            __begin_: __exchange_usize_ptr_mutrtcvoid(
                &raw mut (*__v).__begin_,
                &mut std::ptr::null_mut::<rt::c_void>(),
            ),
            __size_: __exchange_usize_i32(&raw mut (*__v).__size_, 0),
            __cap_: __exchange_usize_i32(&raw mut (*__v).__cap_, 0),
        }
    }
}
