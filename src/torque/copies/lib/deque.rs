// -*- C++ -*-
//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/deque

use crate::imports::__libcpp_verbose_abort_87ddb;
use crate::lib::__memory::allocator::allocator_string;
use crate::lib::__memory::allocator_destructor::__allocator_destructor_allocator_string;
use crate::lib::__memory::allocator_traits::allocator_traits_allocator_string;
use crate::lib::__memory::pointer_traits::__to_address_string;
use crate::lib::__memory::unique_ptr::unique_ptr_string_ptr_7010;
use crate::lib::__split_buffer::{__split_buffer_pointer_layout_1e63, __split_buffer_string_ptr_3201};
use crate::lib::deque::{__deque_iterator_string_8526, deque_string};
use crate::lib::string::string;
use crate::src::torque::cfg::Block;
use crate::src::torque::copies::lib::__memory::allocator::allocator_Block_ptr;
use crate::src::torque::copies::lib::__memory::allocator_destructor::__allocator_destructor_allocator_Block_ptr;
use crate::src::torque::copies::lib::__memory::allocator_traits::allocator_traits_allocator_Block_ptr;
use crate::src::torque::copies::lib::__memory::unique_ptr::unique_ptr_Block_ptr_ptr_a2cc;
use crate::src::torque::copies::lib::__split_buffer::{
    __split_buffer_Block_ptr_ptr_7b24, __split_buffer_pointer_layout_d925,
};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __deque_iterator_Block_ptr_582e {
    pub __m_iter_: *const *mut *mut Block,
    pub __ptr_: *mut *mut Block,
}

impl __deque_iterator_string_8526 {
    #[inline]
    pub unsafe fn __Cr_op_deref_const_f20d8(self) -> *mut string { self.__ptr_ }
}

impl __deque_iterator_Block_ptr_582e {
    #[inline]
    pub unsafe fn op_deref(self) -> *mut *mut Block { self.__ptr_ }
}

impl __deque_iterator_string_8526 {
    #[inline]
    pub unsafe fn __Cr_op_inc_55d14(this: *mut Self) -> *mut Self {
        (*this).__ptr_ = (*this).__ptr_.add(1);
        if rt::ptr_diff((*this).__ptr_, *(*this).__m_iter_) == 21 {
            (*this).__m_iter_ = (*this).__m_iter_.add(1);
            (*this).__ptr_ = *(*this).__m_iter_;
        }
        this
    }
}

#[inline]
pub unsafe fn op_eq(__x: __deque_iterator_string_8526, __y: __deque_iterator_string_8526) -> bool {
    __x.__ptr_ == __y.__ptr_
}

impl __deque_iterator_string_8526 {
    #[inline]
    pub unsafe fn __Cr_new_string_ptr_ptr_string_ptr_85662(__m: *const *mut string, __p: *mut string) -> Self {
        Self { __m_iter_: __m, __ptr_: __p }
    }
}

impl __deque_iterator_Block_ptr_582e {
    #[inline]
    pub unsafe fn new(__m: *const *mut *mut Block, __p: *mut *mut Block) -> Self {
        Self { __m_iter_: __m, __ptr_: __p }
    }
}

impl rt::Destroy for deque_string {
    #[inline(always)]
    unsafe fn destroy(this: *mut deque_string) { deque_string::__Cr_dtor_4743a(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct deque_Block_ptr {
    pub __map_: __split_buffer_Block_ptr_ptr_7b24,
    pub __start_: usize,
    pub __size_: usize,
}

impl rt::Destroy for deque_Block_ptr {
    #[inline(always)]
    unsafe fn destroy(this: *mut deque_Block_ptr) { deque_Block_ptr::dtor(this) }
}

impl deque_string {
    #[inline]
    pub unsafe fn __Cr_new_e148f() -> Self {
        Self { __map_: __split_buffer_string_ptr_3201::__Cr_new_0b6d6(), __start_: 0, __size_: 0 }
    }
}

impl deque_Block_ptr {
    #[inline]
    pub unsafe fn new() -> Self { Self { __map_: __split_buffer_Block_ptr_ptr_7b24::new(), __start_: 0, __size_: 0 } }
}

impl deque_string {
    #[inline]
    pub unsafe fn __Cr_dtor_4743a(this: *mut Self) {
        Self::__Cr_clear_b09f6(this);
        let mut i = __split_buffer_pointer_layout_1e63::__Cr_begin_bc6c6(&raw mut (*this).__map_.base);
        let e = __split_buffer_pointer_layout_1e63::__Cr_end_e8361(&raw mut (*this).__map_.base);
        while i != e {
            allocator_traits_allocator_string::__Cr_deallocate_allocator_string_ref_string_ptr_usize_77d68(
                Self::__Cr___alloc_15d60(this),
                *i,
                21,
            );
            i = i.add(1);
        }
        __split_buffer_string_ptr_3201::__Cr_dtor_7c424(&raw mut (*this).__map_);
    }
}

impl deque_Block_ptr {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        Self::clear(this);
        let mut i = __split_buffer_pointer_layout_d925::begin(&raw mut (*this).__map_.base);
        let e = __split_buffer_pointer_layout_d925::end(&raw mut (*this).__map_.base);
        while i != e {
            allocator_traits_allocator_Block_ptr::deallocate(Self::__alloc(this), *i, 64);
            i = i.add(1);
        }
        __split_buffer_Block_ptr_ptr_7b24::dtor(&raw mut (*this).__map_);
    }
}

impl deque_string {
    #[inline]
    pub unsafe fn __Cr___alloc_15d60(this: *mut Self) -> *mut allocator_string { this as *mut allocator_string }
}

impl deque_Block_ptr {
    #[inline]
    pub unsafe fn __alloc(this: *mut Self) -> *mut allocator_Block_ptr { this as *mut allocator_Block_ptr }
}

impl deque_string {
    #[inline]
    pub unsafe fn __Cr_begin_56054(this: *mut Self) -> __deque_iterator_string_8526 {
        let mp: *mut *mut string = __split_buffer_pointer_layout_1e63::__Cr_begin_bc6c6(&raw mut (*this).__map_.base)
            .add((*this).__start_ / 21);
        __deque_iterator_string_8526::__Cr_new_string_ptr_ptr_string_ptr_85662(
            mp,
            if __split_buffer_pointer_layout_1e63::__Cr_empty_const_ab63a(&raw const (*this).__map_.base) {
                std::ptr::null_mut::<string>()
            } else {
                (*mp).add((*this).__start_ % 21)
            },
        )
    }

    #[inline]
    pub unsafe fn __Cr_end_ea288(this: *mut Self) -> __deque_iterator_string_8526 {
        let p: usize = Self::__Cr_size_const_00b0c(this).wrapping_add((*this).__start_);
        let mp: *mut *mut string =
            __split_buffer_pointer_layout_1e63::__Cr_begin_bc6c6(&raw mut (*this).__map_.base).add(p / 21);
        __deque_iterator_string_8526::__Cr_new_string_ptr_ptr_string_ptr_85662(
            mp,
            if __split_buffer_pointer_layout_1e63::__Cr_empty_const_ab63a(&raw const (*this).__map_.base) {
                std::ptr::null_mut::<string>()
            } else {
                (*mp).add(p % 21)
            },
        )
    }
}

impl deque_Block_ptr {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> __deque_iterator_Block_ptr_582e {
        let p: usize = Self::size(this).wrapping_add((*this).__start_);
        let mp: *mut *mut *mut Block =
            __split_buffer_pointer_layout_d925::begin(&raw mut (*this).__map_.base).add(p / 64);
        __deque_iterator_Block_ptr_582e::new(
            mp,
            if __split_buffer_pointer_layout_d925::empty(&raw const (*this).__map_.base) {
                std::ptr::null_mut::<*mut Block>()
            } else {
                (*mp).add(p % 64)
            },
        )
    }
}

impl deque_string {
    // capacity:
    #[inline]
    pub unsafe fn __Cr_size_const_00b0c(this: *const Self) -> usize { *Self::__Cr___size_const_e2be7(this) }
}

impl deque_Block_ptr {
    #[inline]
    pub unsafe fn size(this: *const Self) -> usize { *Self::__size_const(this) }
}

impl deque_string {
    #[inline]
    pub unsafe fn __Cr___size_5f71d(this: *mut Self) -> *mut usize { &raw mut (*this).__size_ }
}

impl deque_Block_ptr {
    #[inline]
    pub unsafe fn __size(this: *mut Self) -> *mut usize { &raw mut (*this).__size_ }
}

impl deque_string {
    #[inline]
    pub unsafe fn __Cr___size_const_e2be7(this: *const Self) -> *const usize { &raw const (*this).__size_ }
}

impl deque_Block_ptr {
    #[inline]
    pub unsafe fn __size_const(this: *const Self) -> *const usize { &raw const (*this).__size_ }
}

impl deque_string {
    #[inline]
    pub unsafe fn __Cr_empty_const_5ad1b(this: *const Self) -> bool { Self::__Cr_size_const_00b0c(this) == 0 }
}

impl deque_Block_ptr {
    #[inline]
    pub unsafe fn empty(this: *const Self) -> bool { Self::size(this) == 0 }
}

impl deque_string {
    #[inline]
    pub unsafe fn __Cr___capacity_const_71ea2(this: *const Self) -> usize {
        if __split_buffer_pointer_layout_1e63::__Cr_size_const_47261(&raw const (*this).__map_.base) == 0 {
            0
        } else {
            __split_buffer_pointer_layout_1e63::__Cr_size_const_47261(&raw const (*this).__map_.base)
                .wrapping_mul(21)
                .wrapping_sub(1)
        }
    }
}

impl deque_Block_ptr {
    #[inline]
    pub unsafe fn __capacity(this: *const Self) -> usize {
        if __split_buffer_pointer_layout_d925::size(&raw const (*this).__map_.base) == 0 {
            0
        } else {
            __split_buffer_pointer_layout_d925::size(&raw const (*this).__map_.base).wrapping_mul(64).wrapping_sub(1)
        }
    }
}

impl deque_string {
    #[inline]
    pub unsafe fn __Cr___front_spare_const_b48fe(this: *const Self) -> usize { (*this).__start_ }
}

impl deque_Block_ptr {
    #[inline]
    pub unsafe fn __front_spare(this: *const Self) -> usize { (*this).__start_ }

    #[inline]
    pub unsafe fn __front_spare_blocks(this: *const Self) -> usize { Self::__front_spare(this) / 64 }
}

impl deque_string {
    #[inline]
    pub unsafe fn __Cr___back_spare_const_9b958(this: *const Self) -> usize {
        Self::__Cr___capacity_const_71ea2(this)
            .wrapping_sub((*this).__start_.wrapping_add(Self::__Cr_size_const_00b0c(this)))
    }
}

impl deque_Block_ptr {
    #[inline]
    pub unsafe fn __back_spare(this: *const Self) -> usize {
        Self::__capacity(this).wrapping_sub((*this).__start_.wrapping_add(Self::size(this)))
    }
}

impl deque_string {
    #[inline]
    pub unsafe fn __back_spare_blocks(this: *const Self) -> usize { Self::__Cr___back_spare_const_9b958(this) / 21 }
}

impl deque_Block_ptr {
    #[inline]
    pub unsafe fn __maybe_remove_front_spare(this: *mut Self, __keep_one: bool) -> bool {
        if Self::__front_spare_blocks(this) >= 2 || (!__keep_one && Self::__front_spare_blocks(this) != 0) {
            allocator_traits_allocator_Block_ptr::deallocate(
                Self::__alloc(this),
                *__split_buffer_Block_ptr_ptr_7b24::front(&raw mut (*this).__map_),
                64,
            );
            __split_buffer_Block_ptr_ptr_7b24::pop_front(&raw mut (*this).__map_);
            (*this).__start_ = (*this).__start_.wrapping_sub(64);
            return true;
        }
        false
    }
}

impl deque_string {
    #[inline]
    pub unsafe fn __maybe_remove_back_spare(this: *mut Self, __keep_one: bool) -> bool {
        if Self::__back_spare_blocks(this) >= 2 || (!__keep_one && Self::__back_spare_blocks(this) != 0) {
            allocator_traits_allocator_string::__Cr_deallocate_allocator_string_ref_string_ptr_usize_77d68(
                Self::__Cr___alloc_15d60(this),
                *__split_buffer_pointer_layout_1e63::back(&raw mut (*this).__map_.base),
                21,
            );
            __split_buffer_string_ptr_3201::pop_back(&raw mut (*this).__map_);
            return true;
        }
        false
    }
}

impl deque_Block_ptr {
    #[inline]
    pub unsafe fn front(this: *mut Self) -> *mut *mut Block {
        rt::check!(
            !Self::empty(this),
            __libcpp_verbose_abort_87ddb(
                c"%s".as_ptr(),
                c"deque:1570: libc++ Hardening assertion !empty() failed: deque::front called on an empty deque\n"
                    .as_ptr()
            )
        );
        (*__split_buffer_pointer_layout_d925::begin(&raw mut (*this).__map_.base).add((*this).__start_ / 64))
            .add((*this).__start_ % 64)
    }
}

impl deque_string {
    #[inline]
    pub unsafe fn __Cr_back_1598a(this: *mut Self) -> *mut string {
        rt::check!(
            !Self::__Cr_empty_const_5ad1b(this),
            __libcpp_verbose_abort_87ddb(
                c"%s".as_ptr(),
                c"deque:1582: libc++ Hardening assertion !empty() failed: deque::back called on an empty deque\n"
                    .as_ptr()
            )
        );
        let p: usize = Self::__Cr_size_const_00b0c(this).wrapping_add((*this).__start_).wrapping_sub(1);
        (*__split_buffer_pointer_layout_1e63::__Cr_begin_bc6c6(&raw mut (*this).__map_.base).add(p / 21)).add(p % 21)
    }
}

impl deque_Block_ptr {
    pub unsafe fn push_back(this: *mut Self, __v: *const *mut Block) {
        let a: *mut allocator_Block_ptr = Self::__alloc(this);
        if Self::__back_spare(this) == 0 {
            Self::__add_back_capacity(this);
        }
        // __back_spare() >= 1
        allocator_traits_allocator_Block_ptr::construct_Block_ptr_Block_ptr_ref_0(*a, Self::end(this).op_deref(), *__v);
        let p_1 = Self::__size(this);
        *p_1 = (*p_1).wrapping_add(1);
    }
}

impl deque_string {
    pub unsafe fn __Cr_push_back_string_ref_e2408(this: *mut Self, __v: *mut string) {
        let a: *mut allocator_string = Self::__Cr___alloc_15d60(this);
        if Self::__Cr___back_spare_const_9b958(this) == 0 {
            Self::__Cr___add_back_capacity_662ee(this);
        }
        // __back_spare() >= 1
        allocator_traits_allocator_string::__Cr_construct_string_string_0_allocator_string_ref_string_ptr_string_ref_361_fa6d3(*a, Self::__Cr_end_ea288(this).__Cr_op_deref_const_f20d8(), __v);
        let p_1 = Self::__Cr___size_5f71d(this);
        *p_1 = (*p_1).wrapping_add(1);
    }

    // Create back capacity for one block of elements.
    // Strong guarantee.  Either do it or don't touch anything.
    pub unsafe fn __Cr___add_back_capacity_662ee(this: *mut Self) {
        let a: *mut allocator_string = Self::__Cr___alloc_15d60(this);
        if Self::__Cr___front_spare_const_b48fe(this) >= 21 {
            (*this).__start_ = (*this).__start_.wrapping_sub(21);
            let mut pt = *__split_buffer_string_ptr_3201::__Cr_front_b605f(&raw mut (*this).__map_);
            __split_buffer_string_ptr_3201::__Cr_pop_front_bbdb7(&raw mut (*this).__map_);
            __split_buffer_string_ptr_3201::__Cr_emplace_back_string_ptr_ref_string_ptr_ref_943_6eb4f(
                &raw mut (*this).__map_,
                &raw mut pt,
            );
        } else if __split_buffer_pointer_layout_1e63::__Cr_size_const_47261(&raw const (*this).__map_.base)
            < __split_buffer_pointer_layout_1e63::__Cr_capacity_const_e39ed(&raw const (*this).__map_.base)
        {
            // until it is allocated.  If we throw, we don't need to fix
            // anything up (any added buffers are undetectible)
            if __split_buffer_pointer_layout_1e63::__Cr___back_spare_const_2dbde(&raw const (*this).__map_.base) != 0 {
                __split_buffer_string_ptr_3201::__Cr_emplace_back_string_ptr_string_ptr_ref_943_05558(
                    &raw mut (*this).__map_,
                    &mut allocator_traits_allocator_string::__Cr_allocate_allocator_string_ref_usize_e85f8(a, 21),
                );
            } else {
                __split_buffer_string_ptr_3201::__Cr_emplace_front_string_ptr_string_ptr_ref_919_881e3(
                    &raw mut (*this).__map_,
                    &mut allocator_traits_allocator_string::__Cr_allocate_allocator_string_ref_usize_e85f8(a, 21),
                );
                // Done allocating, reorder capacity
                let mut pt_2 = *__split_buffer_string_ptr_3201::__Cr_front_b605f(&raw mut (*this).__map_);
                __split_buffer_string_ptr_3201::__Cr_pop_front_bbdb7(&raw mut (*this).__map_);
                __split_buffer_string_ptr_3201::__Cr_emplace_back_string_ptr_ref_string_ptr_ref_943_6eb4f(
                    &raw mut (*this).__map_,
                    &raw mut pt_2,
                );
            }
        } else {
            let mut buf = rt::room!(__split_buffer_string_ptr_3201);
            __split_buffer_string_ptr_3201::__Cr_ctor_usize_usize_allocator_string_ptr_ref_7db5b(
                &raw mut buf,
                2usize
                    .wrapping_mul(__split_buffer_pointer_layout_1e63::__Cr_capacity_const_e39ed(
                        &raw const (*this).__map_.base,
                    ))
                    .max(1),
                __split_buffer_pointer_layout_1e63::__Cr_size_const_47261(&raw const (*this).__map_.base),
                *__split_buffer_pointer_layout_1e63::__Cr___get_allocator_69745(&raw mut (*this).__map_.base),
            );
            let ___buf = rt::guard(&raw mut buf);
            let mut hold = unique_ptr_string_ptr_7010::new_8e76(
                allocator_traits_allocator_string::__Cr_allocate_allocator_string_ref_usize_e85f8(a, 21),
                __allocator_destructor_allocator_string::__Cr_new_allocator_string_ref_usize_cbae2(a, 21),
            );
            let ___hold = rt::guard(&raw mut hold);
            __split_buffer_string_ptr_3201::__Cr_emplace_back_string_ptr_string_ptr_ref_943_05558(
                &raw mut buf,
                &mut unique_ptr_string_ptr_7010::__Cr_get_const_a8dab(&raw const hold),
            );
            unique_ptr_string_ptr_7010::__Cr_release_94a0d(&raw mut hold);
            let mut i = __split_buffer_pointer_layout_1e63::__Cr_end_e8361(&raw mut (*this).__map_.base);
            while i != __split_buffer_pointer_layout_1e63::__Cr_begin_bc6c6(&raw mut (*this).__map_.base) {
                i = i.sub(1);
                __split_buffer_string_ptr_3201::__Cr_emplace_front_string_ptr_ref_string_ptr_ref_919_20a8e(
                    &raw mut buf,
                    i,
                );
            }
            __split_buffer_string_ptr_3201::__Cr___swap_without_allocator___split_buffer_string_ptr_3201_ref_182f6(
                &raw mut (*this).__map_,
                &raw mut buf,
            );
        }
    }
}

impl deque_Block_ptr {
    pub unsafe fn __add_back_capacity(this: *mut Self) {
        let a: *mut allocator_Block_ptr = Self::__alloc(this);
        if Self::__front_spare(this) >= 64 {
            (*this).__start_ = (*this).__start_.wrapping_sub(64);
            let mut pt = *__split_buffer_Block_ptr_ptr_7b24::front(&raw mut (*this).__map_);
            __split_buffer_Block_ptr_ptr_7b24::pop_front(&raw mut (*this).__map_);
            __split_buffer_Block_ptr_ptr_7b24::emplace_back_Block_ptr_ptr_ref(&raw mut (*this).__map_, &raw mut pt);
        } else if __split_buffer_pointer_layout_d925::size(&raw const (*this).__map_.base)
            < __split_buffer_pointer_layout_d925::capacity(&raw const (*this).__map_.base)
        {
            // until it is allocated.  If we throw, we don't need to fix
            // anything up (any added buffers are undetectible)
            if __split_buffer_pointer_layout_d925::__back_spare(&raw const (*this).__map_.base) != 0 {
                __split_buffer_Block_ptr_ptr_7b24::emplace_back_Block_ptr_ptr(
                    &raw mut (*this).__map_,
                    &mut allocator_traits_allocator_Block_ptr::allocate(a, 64),
                );
            } else {
                __split_buffer_Block_ptr_ptr_7b24::emplace_front_Block_ptr_ptr(
                    &raw mut (*this).__map_,
                    &mut allocator_traits_allocator_Block_ptr::allocate(a, 64),
                );
                // Done allocating, reorder capacity
                let mut pt_2 = *__split_buffer_Block_ptr_ptr_7b24::front(&raw mut (*this).__map_);
                __split_buffer_Block_ptr_ptr_7b24::pop_front(&raw mut (*this).__map_);
                __split_buffer_Block_ptr_ptr_7b24::emplace_back_Block_ptr_ptr_ref(
                    &raw mut (*this).__map_,
                    &raw mut pt_2,
                );
            }
        } else {
            let mut buf = rt::room!(__split_buffer_Block_ptr_ptr_7b24);
            __split_buffer_Block_ptr_ptr_7b24::ctor(
                &raw mut buf,
                2usize
                    .wrapping_mul(__split_buffer_pointer_layout_d925::capacity(&raw const (*this).__map_.base))
                    .max(1),
                __split_buffer_pointer_layout_d925::size(&raw const (*this).__map_.base),
                *__split_buffer_pointer_layout_d925::__get_allocator(&raw mut (*this).__map_.base),
            );
            let ___buf = rt::guard(&raw mut buf);
            let mut hold = unique_ptr_Block_ptr_ptr_a2cc::new_522e(
                allocator_traits_allocator_Block_ptr::allocate(a, 64),
                __allocator_destructor_allocator_Block_ptr::new(a, 64),
            );
            let ___hold = rt::guard(&raw mut hold);
            __split_buffer_Block_ptr_ptr_7b24::emplace_back_Block_ptr_ptr(
                &raw mut buf,
                &mut unique_ptr_Block_ptr_ptr_a2cc::get(&raw const hold),
            );
            unique_ptr_Block_ptr_ptr_a2cc::release(&raw mut hold);
            let mut i = __split_buffer_pointer_layout_d925::end(&raw mut (*this).__map_.base);
            while i != __split_buffer_pointer_layout_d925::begin(&raw mut (*this).__map_.base) {
                i = i.sub(1);
                __split_buffer_Block_ptr_ptr_7b24::emplace_front_Block_ptr_ptr_ref(&raw mut buf, i);
            }
            __split_buffer_Block_ptr_ptr_7b24::__swap_without_allocator(&raw mut (*this).__map_, &raw mut buf);
        }
    }

    pub unsafe fn pop_front(this: *mut Self) {
        rt::check!(
            !Self::empty(this),
            __libcpp_verbose_abort_87ddb(
                c"%s".as_ptr(),
                c"deque:2192: libc++ Hardening assertion !empty() failed: deque::pop_front called on an empty deque\n"
                    .as_ptr()
            )
        );
        let old_sz = Self::size(this);
        let a: *mut allocator_Block_ptr = Self::__alloc(this);
        let p_1 = Self::__size(this);
        *p_1 = (*p_1).wrapping_sub(1);
        (*this).__start_ = (*this).__start_.wrapping_add(1);
        Self::__maybe_remove_front_spare(this, true);
    }
}

impl deque_string {
    pub unsafe fn pop_back(this: *mut Self) {
        rt::check!(
            !Self::__Cr_empty_const_5ad1b(this),
            __libcpp_verbose_abort_87ddb(
                c"%s".as_ptr(),
                c"deque:2206: libc++ Hardening assertion !empty() failed: deque::pop_back called on an empty deque\n"
                    .as_ptr()
            )
        );
        let old_sz = Self::__Cr_size_const_00b0c(this);
        let a: *mut allocator_string = Self::__Cr___alloc_15d60(this);
        let p: usize = Self::__Cr_size_const_00b0c(this).wrapping_add((*this).__start_).wrapping_sub(1);
        allocator_traits_allocator_string::__Cr_destroy_string_0_allocator_string_ref_string_ptr_372_d37c8(
            *a,
            __to_address_string(
                (*__split_buffer_pointer_layout_1e63::__Cr_begin_bc6c6(&raw mut (*this).__map_.base).add(p / 21))
                    .add(p % 21),
            ),
        );
        let p_1 = Self::__Cr___size_5f71d(this);
        *p_1 = (*p_1).wrapping_sub(1);
        Self::__maybe_remove_back_spare(this, true);
    }

    #[inline]
    pub unsafe fn __Cr_clear_b09f6(this: *mut Self) {
        let a: *mut allocator_string = Self::__Cr___alloc_15d60(this);
        let mut i = Self::__Cr_begin_56054(this);
        let e = Self::__Cr_end_ea288(this);
        while !op_eq(i, e) {
            allocator_traits_allocator_string::__Cr_destroy_string_0_allocator_string_ref_string_ptr_372_d37c8(
                *a,
                i.__Cr_op_deref_const_f20d8(),
            );
            __deque_iterator_string_8526::__Cr_op_inc_55d14(&raw mut i);
        }
        *Self::__Cr___size_5f71d(this) = 0;
        while __split_buffer_pointer_layout_1e63::__Cr_size_const_47261(&raw const (*this).__map_.base) > 2 {
            allocator_traits_allocator_string::__Cr_deallocate_allocator_string_ref_string_ptr_usize_77d68(
                a,
                *__split_buffer_string_ptr_3201::__Cr_front_b605f(&raw mut (*this).__map_),
                21,
            );
            __split_buffer_string_ptr_3201::__Cr_pop_front_bbdb7(&raw mut (*this).__map_);
        }
        match __split_buffer_pointer_layout_1e63::__Cr_size_const_47261(&raw const (*this).__map_.base) {
            1 => {
                (*this).__start_ = (21isize / 2) as usize;
            }
            2 => {
                (*this).__start_ = 21;
            }
            _ => {}
        }
    }
}

impl deque_Block_ptr {
    #[inline]
    pub unsafe fn clear(this: *mut Self) {
        let a: *mut allocator_Block_ptr = Self::__alloc(this);
        *Self::__size(this) = 0;
        while __split_buffer_pointer_layout_d925::size(&raw const (*this).__map_.base) > 2 {
            allocator_traits_allocator_Block_ptr::deallocate(
                a,
                *__split_buffer_Block_ptr_ptr_7b24::front(&raw mut (*this).__map_),
                64,
            );
            __split_buffer_Block_ptr_ptr_7b24::pop_front(&raw mut (*this).__map_);
        }
        match __split_buffer_pointer_layout_d925::size(&raw const (*this).__map_.base) {
            1 => {
                (*this).__start_ = (64isize / 2) as usize;
            }
            2 => {
                (*this).__start_ = 64;
            }
            _ => {}
        }
    }
}
