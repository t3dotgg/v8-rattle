//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__vector/vector_bool.h

use crate::imports::__libcpp_verbose_abort_87ddb;
use crate::lib::__algorithm::copy_n::__Cr_copy_n_T_usize_T_85_60261;
use crate::lib::__algorithm::fill_n::{fill_n_T_usize_T_67, fill_n_T_usize_bool_ref_67};
use crate::lib::__bit_reference::{__bit_const_reference, __bit_iterator_vector_bool_0, __bit_reference};
use crate::lib::__memory::allocate_at_least::__Cr___allocate_at_least_T_usize_45_d375d;
use crate::lib::__memory::allocator::allocator;
use crate::lib::__memory::allocator_traits::allocator_traits;
use crate::lib::__utility::swap::__Cr_swap_T_T_41_4e003;
use crate::lib::stdexcept::__Cr___throw_length_error_i8_ptr_ab1ed;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct vector_bool {
    pub __begin_: *mut usize,
    pub __size_: usize,
    pub __cap_: usize,
}

impl rt::Destroy for vector_bool {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector_bool) { vector_bool::dtor(this) }
}

impl vector_bool {
    #[inline]
    pub unsafe fn __internal_cap_to_external(__n: usize) -> usize { __n.wrapping_mul(64) }

    #[inline]
    pub unsafe fn __external_cap_to_internal(__n: usize) -> usize {
        if __n > 0 { (__n.wrapping_sub(1) / 64).wrapping_add(1) } else { 0 }
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        vector_bool___destroy_vector::call(&mut vector_bool___destroy_vector::new(this));
    }

    #[inline]
    pub unsafe fn get_allocator(this: *const Self) -> allocator<bool> {
        allocator::<bool>::new::<usize>(allocator::<usize> { _empty: 0, _of: std::marker::PhantomData })
    }

    #[inline]
    pub unsafe fn capacity(this: *const Self) -> usize { Self::__internal_cap_to_external((*this).__cap_) }

    #[inline]
    pub unsafe fn size(this: *const Self) -> usize { (*this).__size_ }

    #[inline]
    pub unsafe fn empty(this: *const Self) -> bool { (*this).__size_ == 0 }

    #[inline]
    pub unsafe fn end(this: *mut Self) -> __bit_iterator_vector_bool_0 { Self::__make_iter(this, (*this).__size_) }

    #[inline]
    pub unsafe fn op_index(this: *mut Self, __n: usize) -> __bit_reference<Self> {
        rt::check!(__n < Self::size(this), __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"vector_bool.h:296: libc++ Hardening assertion __n < size() failed: vector<bool>::operator[] index out of bounds\n".as_ptr()));
        Self::__make_ref(this, __n)
    }

    #[inline]
    pub unsafe fn op_index_const(this: *const Self, __n: usize) -> bool {
        rt::check!(__n < Self::size(this), __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"vector_bool.h:301: libc++ Hardening assertion __n < size() failed: vector<bool>::operator[] index out of bounds\n".as_ptr()));
        Self::__make_ref_const(this, __n)
    }

    #[inline]
    pub unsafe fn back(this: *mut Self) -> __bit_reference<Self> {
        rt::check!(!Self::empty(this), __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"vector_bool.h:316: libc++ Hardening assertion !empty() failed: vector<bool>::back() called on an empty vector\n".as_ptr()));
        Self::__make_ref(this, (*this).__size_.wrapping_sub(1))
    }

    #[inline]
    pub unsafe fn __throw_length_error() -> ! { __Cr___throw_length_error_i8_ptr_ab1ed(c"vector".as_ptr()) }

    ///  Allocate space for __n objects
    ///  throws length_error if __n > max_size()
    ///  throws (probably bad_alloc) if memory run out
    ///  Precondition:  __begin_ == __end_ == __cap_ == nullptr
    ///  Precondition:  __n > 0
    ///  Postcondition:  capacity() >= __n
    ///  Postcondition:  size() == 0
    #[inline]
    pub unsafe fn __vallocate(this: *mut Self, __n: usize) {
        if __n > Self::max_size(this) {
            Self::__throw_length_error();
        }
        let allocation = __Cr___allocate_at_least_T_usize_45_d375d::<usize>(
            this as *mut allocator<usize>,
            Self::__external_cap_to_internal(__n),
        );
        (*this).__begin_ = allocation.ptr;
        (*this).__size_ = 0;
        (*this).__cap_ = allocation.count;
    }

    #[inline]
    pub unsafe fn __align_it(__new_size: usize) -> usize { __new_size.wrapping_add((64u32 - 1) as usize) & !(64 - 1) }

    #[inline]
    pub unsafe fn __make_ref(this: *mut Self, __pos: usize) -> __bit_reference<Self> {
        __bit_reference::<Self>::new((*this).__begin_.add(__pos / 64), 1usize.wrapping_shl((__pos % 64) as u32))
    }

    #[inline]
    pub unsafe fn __make_ref_const(this: *const Self, __pos: usize) -> bool {
        __bit_const_reference::<Self>::new((*this).__begin_.add(__pos / 64), 1usize.wrapping_shl((__pos % 64) as u32))
            .to_bool()
    }

    #[inline]
    pub unsafe fn __make_iter(this: *mut Self, __pos: usize) -> __bit_iterator_vector_bool_0 {
        __bit_iterator_vector_bool_0::new((*this).__begin_.add(__pos / 64), (__pos % 64) as u32)
    }

    #[inline]
    pub unsafe fn max_size(this: *const Self) -> usize {
        let amax = allocator_traits::<allocator<usize>>::max_size::<allocator<usize>, usize>(allocator::<usize> {
            _empty: 0,
            _of: std::marker::PhantomData,
        });
        let nmax = isize::MAX as usize;
        if nmax / 64 <= amax { nmax } else { Self::__internal_cap_to_external(amax) }
    }

    ///  Precondition:  __new_size > capacity()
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
        2usize.wrapping_mul(cap).max(Self::__align_it(__new_size))
    }

    #[inline]
    pub unsafe fn new() -> Self { Self { __begin_: std::ptr::null_mut::<usize>(), __size_: 0, __cap_: 0 } }

    #[inline]
    pub unsafe fn new_allocator_bool_ref(__a: allocator<bool>) -> Self {
        let this = Self { __begin_: std::ptr::null_mut::<usize>(), __size_: 0, __cap_: 0 };
        _ = allocator::<usize>::new::<bool>(__a);
        this
    }

    #[inline]
    pub unsafe fn ctor_bool_ref(this: *mut Self, __n: usize, __x: *const bool) {
        (*this).__begin_ = std::ptr::null_mut::<usize>();
        (*this).__size_ = 0;
        (*this).__cap_ = 0;
        if __n > 0 {
            Self::__vallocate(this, __n);
            fill_n_T_usize_T_67::<usize>(
                (*this).__begin_,
                Self::__external_cap_to_internal(__n),
                &0usize.wrapping_sub(*__x as usize),
            );
            (*this).__size_ = __n;
        }
    }

    #[inline]
    pub unsafe fn reserve(this: *mut Self, __n: usize) {
        if __n > Self::capacity(this) {
            if __n > Self::max_size(this) {
                Self::__throw_length_error();
            }
            let mut v = Self::new_allocator_bool_ref(Self::get_allocator(this));
            let _v = rt::guard(&raw mut v);
            Self::__vallocate(&raw mut v, __n);
            v.__size_ = (*this).__size_;
            __Cr_copy_n_T_usize_T_85_60261::<usize>(
                (*this).__begin_,
                Self::__external_cap_to_internal((*this).__size_),
                v.__begin_,
            );
            Self::swap(this, &raw mut v);
        }
    }

    #[inline]
    pub unsafe fn push_back(this: *mut Self, __x: *const bool) {
        if (*this).__size_ == Self::capacity(this) {
            Self::reserve(this, Self::__recommend(this, (*this).__size_.wrapping_add(1)));
        }
        (*this).__size_ = (*this).__size_.wrapping_add(1);
        __bit_reference::<Self>::op_assign(&mut Self::back(this), *__x);
    }

    #[inline]
    pub unsafe fn swap(this: *mut Self, __x: *mut Self) {
        __Cr_swap_T_T_41_4e003::<*mut usize>(&raw mut (*this).__begin_, &raw mut (*__x).__begin_);
        __Cr_swap_T_T_41_4e003::<usize>(&raw mut (*this).__size_, &raw mut (*__x).__size_);
        __Cr_swap_T_T_41_4e003::<usize>(&raw mut (*this).__cap_, &raw mut (*__x).__cap_);
    }

    #[inline]
    pub unsafe fn resize(this: *mut Self, __new_size: usize, __x: bool) {
        let current_size = Self::size(this);
        if __new_size < current_size {
            (*this).__size_ = __new_size;
            return;
        }
        Self::reserve(this, __new_size);
        fill_n_T_usize_bool_ref_67::<Self>(Self::end(this), __new_size.wrapping_sub(current_size), &raw const __x);
        (*this).__size_ = __new_size;
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct vector_bool___destroy_vector {
    pub __vec_: *mut vector_bool,
}

impl vector_bool___destroy_vector {
    #[inline]
    pub unsafe fn new(__vec: *mut vector_bool) -> Self { Self { __vec_: __vec } }

    #[inline]
    pub unsafe fn call(this: *mut Self) {
        if !(*(*this).__vec_).__begin_.is_null() {
            allocator_traits::<allocator<usize>>::__Cr_deallocate_T_T_usize_3a201(
                (*this).__vec_ as *mut allocator<usize>,
                (*(*this).__vec_).__begin_,
                (*(*this).__vec_).__cap_,
            );
        }
    }
}
