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

use crate::experimental::redline::copies::lib::__memory::allocator::{
    allocator_Binding, allocator_Scope, allocator_vector_ArgSpec,
};
use crate::experimental::redline::copies::lib::__memory::allocator_destructor::{
    __allocator_destructor_allocator_Binding, __allocator_destructor_allocator_Scope,
    __allocator_destructor_allocator_vector_ArgSpec,
};
use crate::experimental::redline::copies::lib::__memory::allocator_traits::{
    allocator_traits_allocator_Binding, allocator_traits_allocator_Scope, allocator_traits_allocator_vector_ArgSpec,
};
use crate::experimental::redline::copies::lib::__memory::unique_ptr::{
    unique_ptr_Binding_ptr_6dc5, unique_ptr_Scope_ptr_4bc0, unique_ptr_c74d,
};
use crate::experimental::redline::copies::lib::__split_buffer::{
    __split_buffer_055f, __split_buffer_Binding_ptr_da25, __split_buffer_Scope_ptr_1b29,
    __split_buffer_pointer_layout_2e45, __split_buffer_pointer_layout_6586, __split_buffer_pointer_layout_7672,
};
use crate::experimental::redline::copies::lib::__vector::vector::vector_ArgSpec;
use crate::experimental::redline::fast::scope::{Binding, Scope};
use crate::imports::__libcpp_verbose_abort_87ddb;
use crate::lib::__memory::allocator::allocator_string;
use crate::lib::__memory::allocator_destructor::__allocator_destructor_allocator_string;
use crate::lib::__memory::allocator_traits::allocator_traits_allocator_string;
use crate::lib::__memory::unique_ptr::unique_ptr_string_ptr_7010;
use crate::lib::__split_buffer::{__split_buffer_pointer_layout_1e63, __split_buffer_string_ptr_3201};
use crate::lib::deque::{__deque_iterator_string_8526, deque_string};
use crate::lib::string::string;
use crate::lib::string_view::string_view;
use crate::src::copies::lib::__memory::pointer_traits::__to_address_string;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __deque_iterator_Binding_76a0 {
    pub __m_iter_: *const *mut Binding,
    pub __ptr_: *mut Binding,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __deque_iterator_Scope_Scope_ptr_326b {
    pub __m_iter_: *const *mut Scope,
    pub __ptr_: *mut Scope,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __deque_iterator_vector_ArgSpec_881b {
    pub __m_iter_: *const *mut vector_ArgSpec,
    pub __ptr_: *mut vector_ArgSpec,
}

impl __deque_iterator_Binding_76a0 {
    #[inline]
    pub unsafe fn op_deref(self) -> *mut Binding { self.__ptr_ }
}

impl __deque_iterator_Scope_Scope_ptr_326b {
    #[inline]
    pub unsafe fn op_deref(self) -> *mut Scope { self.__ptr_ }
}

impl __deque_iterator_string_8526 {
    #[inline]
    pub unsafe fn __Cr_op_deref_const_7bb83(self) -> *mut string { self.__ptr_ }
}

impl __deque_iterator_vector_ArgSpec_881b {
    #[inline]
    pub unsafe fn op_deref(self) -> *mut vector_ArgSpec { self.__ptr_ }
}

impl __deque_iterator_Binding_76a0 {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        (*this).__ptr_ = (*this).__ptr_.add(1);
        if rt::ptr_diff((*this).__ptr_, *(*this).__m_iter_) == 4 {
            (*this).__m_iter_ = (*this).__m_iter_.add(1);
            (*this).__ptr_ = *(*this).__m_iter_;
        }
        this
    }
}

impl __deque_iterator_Scope_Scope_ptr_326b {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        (*this).__ptr_ = (*this).__ptr_.add(1);
        if rt::ptr_diff((*this).__ptr_, *(*this).__m_iter_) == 4 {
            (*this).__m_iter_ = (*this).__m_iter_.add(1);
            (*this).__ptr_ = *(*this).__m_iter_;
        }
        this
    }
}

impl __deque_iterator_string_8526 {
    #[inline]
    pub unsafe fn __Cr_op_inc_ee65f(this: *mut Self) -> *mut Self {
        (*this).__ptr_ = (*this).__ptr_.add(1);
        if rt::ptr_diff((*this).__ptr_, *(*this).__m_iter_) == 21 {
            (*this).__m_iter_ = (*this).__m_iter_.add(1);
            (*this).__ptr_ = *(*this).__m_iter_;
        }
        this
    }
}

impl __deque_iterator_vector_ArgSpec_881b {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        (*this).__ptr_ = (*this).__ptr_.add(1);
        if rt::ptr_diff((*this).__ptr_, *(*this).__m_iter_) == 21 {
            (*this).__m_iter_ = (*this).__m_iter_.add(1);
            (*this).__ptr_ = *(*this).__m_iter_;
        }
        this
    }
}

impl __deque_iterator_Binding_76a0 {
    #[inline]
    pub unsafe fn op_dec(this: *mut Self) -> *mut Self {
        if (*this).__ptr_ == *(*this).__m_iter_ {
            (*this).__m_iter_ = (*this).__m_iter_.sub(1);
            (*this).__ptr_ = (*(*this).__m_iter_).add(4);
        }
        (*this).__ptr_ = (*this).__ptr_.sub(1);
        this
    }
}

impl __deque_iterator_Scope_Scope_ptr_326b {
    #[inline]
    pub unsafe fn op_dec(this: *mut Self) -> *mut Self {
        if (*this).__ptr_ == *(*this).__m_iter_ {
            (*this).__m_iter_ = (*this).__m_iter_.sub(1);
            (*this).__ptr_ = (*(*this).__m_iter_).add(4);
        }
        (*this).__ptr_ = (*this).__ptr_.sub(1);
        this
    }
}

impl __deque_iterator_string_8526 {
    #[inline]
    pub unsafe fn op_dec(this: *mut Self) -> *mut Self {
        if (*this).__ptr_ == *(*this).__m_iter_ {
            (*this).__m_iter_ = (*this).__m_iter_.sub(1);
            (*this).__ptr_ = (*(*this).__m_iter_).add(21);
        }
        (*this).__ptr_ = (*this).__ptr_.sub(1);
        this
    }
}

#[inline]
pub unsafe fn op_sub(__x: __deque_iterator_string_8526, __y: __deque_iterator_string_8526) -> isize {
    if !op_eq(__x, __y) {
        return rt::ptr_diff(__x.__m_iter_, __y.__m_iter_)
            .wrapping_mul(21)
            .wrapping_add(rt::ptr_diff(__x.__ptr_, *__x.__m_iter_))
            .wrapping_sub(rt::ptr_diff(__y.__ptr_, *__y.__m_iter_));
    }
    0
}

#[inline]
pub unsafe fn op_eq(__x: __deque_iterator_string_8526, __y: __deque_iterator_string_8526) -> bool {
    __x.__ptr_ == __y.__ptr_
}

#[inline]
pub unsafe fn op_eq___deque_iterator_Scope_Scope_ptr_326b_ref(
    __x: __deque_iterator_Scope_Scope_ptr_326b,
    __y: __deque_iterator_Scope_Scope_ptr_326b,
) -> bool {
    __x.__ptr_ == __y.__ptr_
}

#[inline]
pub unsafe fn op_eq___deque_iterator_Binding_76a0_ref(
    __x: __deque_iterator_Binding_76a0,
    __y: __deque_iterator_Binding_76a0,
) -> bool {
    __x.__ptr_ == __y.__ptr_
}

#[inline]
pub unsafe fn op_eq___deque_iterator_vector_ArgSpec_881b_ref(
    __x: __deque_iterator_vector_ArgSpec_881b,
    __y: __deque_iterator_vector_ArgSpec_881b,
) -> bool {
    __x.__ptr_ == __y.__ptr_
}

impl __deque_iterator_Binding_76a0 {
    #[inline]
    pub unsafe fn new(__m: *const *mut Binding, __p: *mut Binding) -> Self { Self { __m_iter_: __m, __ptr_: __p } }
}

impl __deque_iterator_Scope_Scope_ptr_326b {
    #[inline]
    pub unsafe fn new(__m: *const *mut Scope, __p: *mut Scope) -> Self { Self { __m_iter_: __m, __ptr_: __p } }
}

impl __deque_iterator_string_8526 {
    #[inline]
    pub unsafe fn __Cr_new_string_ptr_ptr_string_ptr_e7445(__m: *const *mut string, __p: *mut string) -> Self {
        Self { __m_iter_: __m, __ptr_: __p }
    }
}

impl __deque_iterator_vector_ArgSpec_881b {
    #[inline]
    pub unsafe fn new(__m: *const *mut vector_ArgSpec, __p: *mut vector_ArgSpec) -> Self {
        Self { __m_iter_: __m, __ptr_: __p }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct deque_Binding {
    pub __map_: __split_buffer_Binding_ptr_da25,
    pub __start_: usize,
    pub __size_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct deque_Scope {
    pub __map_: __split_buffer_Scope_ptr_1b29,
    pub __start_: usize,
    pub __size_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct deque_vector_ArgSpec {
    pub __map_: __split_buffer_055f,
    pub __start_: usize,
    pub __size_: usize,
}

impl deque_Binding {
    #[inline]
    pub unsafe fn new() -> Self { Self { __map_: __split_buffer_Binding_ptr_da25::new(), __start_: 0, __size_: 0 } }
}

impl deque_Scope {
    #[inline]
    pub unsafe fn new() -> Self { Self { __map_: __split_buffer_Scope_ptr_1b29::new(), __start_: 0, __size_: 0 } }
}

impl deque_string {
    #[inline]
    pub unsafe fn __Cr_new_0b963() -> Self {
        Self { __map_: __split_buffer_string_ptr_3201::__Cr_new_60851(), __start_: 0, __size_: 0 }
    }
}

impl deque_vector_ArgSpec {
    #[inline]
    pub unsafe fn new() -> Self { Self { __map_: __split_buffer_055f::new(), __start_: 0, __size_: 0 } }
}

impl deque_Binding {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        Self::clear(this);
        let mut i = __split_buffer_pointer_layout_7672::begin(&raw mut (*this).__map_.base);
        let e = __split_buffer_pointer_layout_7672::end(&raw mut (*this).__map_.base);
        while i != e {
            allocator_traits_allocator_Binding::deallocate(Self::__alloc(this), *i, 4);
            i = i.add(1);
        }
        __split_buffer_Binding_ptr_da25::dtor(&raw mut (*this).__map_);
    }
}

impl deque_Scope {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        Self::clear(this);
        let mut i = __split_buffer_pointer_layout_2e45::begin(&raw mut (*this).__map_.base);
        let e = __split_buffer_pointer_layout_2e45::end(&raw mut (*this).__map_.base);
        while i != e {
            allocator_traits_allocator_Scope::deallocate(Self::__alloc(this), *i, 4);
            i = i.add(1);
        }
        __split_buffer_Scope_ptr_1b29::dtor(&raw mut (*this).__map_);
    }
}

impl deque_string {
    #[inline]
    pub unsafe fn __Cr_dtor_ac387(this: *mut Self) {
        Self::__Cr_clear_84035(this);
        let mut i = __split_buffer_pointer_layout_1e63::__Cr_begin_14301(&raw mut (*this).__map_.base);
        let e = __split_buffer_pointer_layout_1e63::__Cr_end_b888b(&raw mut (*this).__map_.base);
        while i != e {
            allocator_traits_allocator_string::__Cr_deallocate_allocator_string_ref_string_ptr_usize_2e85b(
                Self::__Cr___alloc_ab975(this),
                *i,
                21,
            );
            i = i.add(1);
        }
        __split_buffer_string_ptr_3201::__Cr_dtor_e6752(&raw mut (*this).__map_);
    }
}

impl deque_vector_ArgSpec {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        Self::clear(this);
        let mut i = __split_buffer_pointer_layout_6586::begin(&raw mut (*this).__map_.base);
        let e = __split_buffer_pointer_layout_6586::end(&raw mut (*this).__map_.base);
        while i != e {
            allocator_traits_allocator_vector_ArgSpec::deallocate(Self::__alloc(this), *i, 21);
            i = i.add(1);
        }
        __split_buffer_055f::dtor(&raw mut (*this).__map_);
    }
}

impl deque_Binding {
    #[inline]
    pub unsafe fn __alloc(this: *mut Self) -> *mut allocator_Binding { this as *mut allocator_Binding }
}

impl deque_Scope {
    #[inline]
    pub unsafe fn __alloc(this: *mut Self) -> *mut allocator_Scope { this as *mut allocator_Scope }
}

impl deque_string {
    #[inline]
    pub unsafe fn __Cr___alloc_ab975(this: *mut Self) -> *mut allocator_string { this as *mut allocator_string }
}

impl deque_vector_ArgSpec {
    #[inline]
    pub unsafe fn __alloc(this: *mut Self) -> *mut allocator_vector_ArgSpec { this as *mut allocator_vector_ArgSpec }
}

impl deque_Binding {
    #[inline]
    pub unsafe fn begin(this: *mut Self) -> __deque_iterator_Binding_76a0 {
        let mp: *mut *mut Binding =
            __split_buffer_pointer_layout_7672::begin(&raw mut (*this).__map_.base).add((*this).__start_ / 4);
        __deque_iterator_Binding_76a0::new(
            mp,
            if __split_buffer_pointer_layout_7672::empty(&raw const (*this).__map_.base) {
                std::ptr::null_mut::<Binding>()
            } else {
                (*mp).add((*this).__start_ % 4)
            },
        )
    }
}

impl deque_Scope {
    #[inline]
    pub unsafe fn begin(this: *mut Self) -> __deque_iterator_Scope_Scope_ptr_326b {
        let mp: *mut *mut Scope =
            __split_buffer_pointer_layout_2e45::begin(&raw mut (*this).__map_.base).add((*this).__start_ / 4);
        __deque_iterator_Scope_Scope_ptr_326b::new(
            mp,
            if __split_buffer_pointer_layout_2e45::empty(&raw const (*this).__map_.base) {
                std::ptr::null_mut::<Scope>()
            } else {
                (*mp).add((*this).__start_ % 4)
            },
        )
    }
}

impl deque_string {
    #[inline]
    pub unsafe fn __Cr_begin_be175(this: *mut Self) -> __deque_iterator_string_8526 {
        let mp: *mut *mut string = __split_buffer_pointer_layout_1e63::__Cr_begin_14301(&raw mut (*this).__map_.base)
            .add((*this).__start_ / 21);
        __deque_iterator_string_8526::__Cr_new_string_ptr_ptr_string_ptr_e7445(
            mp,
            if __split_buffer_pointer_layout_1e63::__Cr_empty_const_e3530(&raw const (*this).__map_.base) {
                std::ptr::null_mut::<string>()
            } else {
                (*mp).add((*this).__start_ % 21)
            },
        )
    }
}

impl deque_vector_ArgSpec {
    #[inline]
    pub unsafe fn begin(this: *mut Self) -> __deque_iterator_vector_ArgSpec_881b {
        let mp: *mut *mut vector_ArgSpec =
            __split_buffer_pointer_layout_6586::begin(&raw mut (*this).__map_.base).add((*this).__start_ / 21);
        __deque_iterator_vector_ArgSpec_881b::new(
            mp,
            if __split_buffer_pointer_layout_6586::empty(&raw const (*this).__map_.base) {
                std::ptr::null_mut::<vector_ArgSpec>()
            } else {
                (*mp).add((*this).__start_ % 21)
            },
        )
    }
}

impl deque_Binding {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> __deque_iterator_Binding_76a0 {
        let p: usize = Self::size(this).wrapping_add((*this).__start_);
        let mp: *mut *mut Binding = __split_buffer_pointer_layout_7672::begin(&raw mut (*this).__map_.base).add(p / 4);
        __deque_iterator_Binding_76a0::new(
            mp,
            if __split_buffer_pointer_layout_7672::empty(&raw const (*this).__map_.base) {
                std::ptr::null_mut::<Binding>()
            } else {
                (*mp).add(p % 4)
            },
        )
    }
}

impl deque_Scope {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> __deque_iterator_Scope_Scope_ptr_326b {
        let p: usize = Self::size(this).wrapping_add((*this).__start_);
        let mp: *mut *mut Scope = __split_buffer_pointer_layout_2e45::begin(&raw mut (*this).__map_.base).add(p / 4);
        __deque_iterator_Scope_Scope_ptr_326b::new(
            mp,
            if __split_buffer_pointer_layout_2e45::empty(&raw const (*this).__map_.base) {
                std::ptr::null_mut::<Scope>()
            } else {
                (*mp).add(p % 4)
            },
        )
    }
}

impl deque_string {
    #[inline]
    pub unsafe fn __Cr_end_68496(this: *mut Self) -> __deque_iterator_string_8526 {
        let p: usize = Self::__Cr_size_const_43995(this).wrapping_add((*this).__start_);
        let mp: *mut *mut string =
            __split_buffer_pointer_layout_1e63::__Cr_begin_14301(&raw mut (*this).__map_.base).add(p / 21);
        __deque_iterator_string_8526::__Cr_new_string_ptr_ptr_string_ptr_e7445(
            mp,
            if __split_buffer_pointer_layout_1e63::__Cr_empty_const_e3530(&raw const (*this).__map_.base) {
                std::ptr::null_mut::<string>()
            } else {
                (*mp).add(p % 21)
            },
        )
    }
}

impl deque_vector_ArgSpec {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> __deque_iterator_vector_ArgSpec_881b {
        let p: usize = Self::size(this).wrapping_add((*this).__start_);
        let mp: *mut *mut vector_ArgSpec =
            __split_buffer_pointer_layout_6586::begin(&raw mut (*this).__map_.base).add(p / 21);
        __deque_iterator_vector_ArgSpec_881b::new(
            mp,
            if __split_buffer_pointer_layout_6586::empty(&raw const (*this).__map_.base) {
                std::ptr::null_mut::<vector_ArgSpec>()
            } else {
                (*mp).add(p % 21)
            },
        )
    }
}

impl deque_Binding {
    // capacity:
    #[inline]
    pub unsafe fn size(this: *const Self) -> usize { *Self::__size_const(this) }
}

impl deque_Scope {
    #[inline]
    pub unsafe fn size(this: *const Self) -> usize { *Self::__size_const(this) }
}

impl deque_string {
    #[inline]
    pub unsafe fn __Cr_size_const_43995(this: *const Self) -> usize { *Self::__Cr___size_const_a6040(this) }
}

impl deque_vector_ArgSpec {
    #[inline]
    pub unsafe fn size(this: *const Self) -> usize { *Self::__size_const(this) }
}

impl deque_Binding {
    #[inline]
    pub unsafe fn __size(this: *mut Self) -> *mut usize { &raw mut (*this).__size_ }
}

impl deque_Scope {
    #[inline]
    pub unsafe fn __size(this: *mut Self) -> *mut usize { &raw mut (*this).__size_ }
}

impl deque_string {
    #[inline]
    pub unsafe fn __Cr___size_094b0(this: *mut Self) -> *mut usize { &raw mut (*this).__size_ }
}

impl deque_vector_ArgSpec {
    #[inline]
    pub unsafe fn __size(this: *mut Self) -> *mut usize { &raw mut (*this).__size_ }
}

impl deque_Binding {
    #[inline]
    pub unsafe fn __size_const(this: *const Self) -> *const usize { &raw const (*this).__size_ }
}

impl deque_Scope {
    #[inline]
    pub unsafe fn __size_const(this: *const Self) -> *const usize { &raw const (*this).__size_ }
}

impl deque_string {
    #[inline]
    pub unsafe fn __Cr___size_const_a6040(this: *const Self) -> *const usize { &raw const (*this).__size_ }
}

impl deque_vector_ArgSpec {
    #[inline]
    pub unsafe fn __size_const(this: *const Self) -> *const usize { &raw const (*this).__size_ }
}

impl deque_string {
    #[inline]
    pub unsafe fn __Cr_empty_const_2762d(this: *const Self) -> bool { Self::__Cr_size_const_43995(this) == 0 }
}

impl deque_vector_ArgSpec {
    #[inline]
    pub unsafe fn empty(this: *const Self) -> bool { Self::size(this) == 0 }
}

impl deque_Binding {
    #[inline]
    pub unsafe fn __capacity(this: *const Self) -> usize {
        if __split_buffer_pointer_layout_7672::size(&raw const (*this).__map_.base) == 0 {
            0
        } else {
            __split_buffer_pointer_layout_7672::size(&raw const (*this).__map_.base).wrapping_mul(4).wrapping_sub(1)
        }
    }
}

impl deque_Scope {
    #[inline]
    pub unsafe fn __capacity(this: *const Self) -> usize {
        if __split_buffer_pointer_layout_2e45::size(&raw const (*this).__map_.base) == 0 {
            0
        } else {
            __split_buffer_pointer_layout_2e45::size(&raw const (*this).__map_.base).wrapping_mul(4).wrapping_sub(1)
        }
    }
}

impl deque_string {
    #[inline]
    pub unsafe fn __Cr___capacity_const_e1737(this: *const Self) -> usize {
        if __split_buffer_pointer_layout_1e63::__Cr_size_const_74c09(&raw const (*this).__map_.base) == 0 {
            0
        } else {
            __split_buffer_pointer_layout_1e63::__Cr_size_const_74c09(&raw const (*this).__map_.base)
                .wrapping_mul(21)
                .wrapping_sub(1)
        }
    }
}

impl deque_vector_ArgSpec {
    #[inline]
    pub unsafe fn __capacity(this: *const Self) -> usize {
        if __split_buffer_pointer_layout_6586::size(&raw const (*this).__map_.base) == 0 {
            0
        } else {
            __split_buffer_pointer_layout_6586::size(&raw const (*this).__map_.base).wrapping_mul(21).wrapping_sub(1)
        }
    }
}

impl deque_Binding {
    #[inline]
    pub unsafe fn __front_spare(this: *const Self) -> usize { (*this).__start_ }
}

impl deque_Scope {
    #[inline]
    pub unsafe fn __front_spare(this: *const Self) -> usize { (*this).__start_ }
}

impl deque_string {
    #[inline]
    pub unsafe fn __Cr___front_spare_const_91ca4(this: *const Self) -> usize { (*this).__start_ }
}

impl deque_vector_ArgSpec {
    #[inline]
    pub unsafe fn __front_spare(this: *const Self) -> usize { (*this).__start_ }
}

impl deque_string {
    #[inline]
    pub unsafe fn __front_spare_blocks(this: *const Self) -> usize { Self::__Cr___front_spare_const_91ca4(this) / 21 }
}

impl deque_Binding {
    #[inline]
    pub unsafe fn __back_spare(this: *const Self) -> usize {
        Self::__capacity(this).wrapping_sub((*this).__start_.wrapping_add(Self::size(this)))
    }
}

impl deque_Scope {
    #[inline]
    pub unsafe fn __back_spare(this: *const Self) -> usize {
        Self::__capacity(this).wrapping_sub((*this).__start_.wrapping_add(Self::size(this)))
    }
}

impl deque_string {
    #[inline]
    pub unsafe fn __Cr___back_spare_const_322b2(this: *const Self) -> usize {
        Self::__Cr___capacity_const_e1737(this)
            .wrapping_sub((*this).__start_.wrapping_add(Self::__Cr_size_const_43995(this)))
    }
}

impl deque_vector_ArgSpec {
    #[inline]
    pub unsafe fn __back_spare(this: *const Self) -> usize {
        Self::__capacity(this).wrapping_sub((*this).__start_.wrapping_add(Self::size(this)))
    }
}

impl deque_string {
    #[inline]
    pub unsafe fn __maybe_remove_front_spare(this: *mut Self, __keep_one: bool) -> bool {
        if Self::__front_spare_blocks(this) >= 2 || (!__keep_one && Self::__front_spare_blocks(this) != 0) {
            allocator_traits_allocator_string::__Cr_deallocate_allocator_string_ref_string_ptr_usize_2e85b(
                Self::__Cr___alloc_ab975(this),
                *__split_buffer_string_ptr_3201::__Cr_front_096a5(&raw mut (*this).__map_),
                21,
            );
            __split_buffer_string_ptr_3201::__Cr_pop_front_6d6f1(&raw mut (*this).__map_);
            (*this).__start_ = (*this).__start_.wrapping_sub(21);
            return true;
        }
        false
    }

    #[inline]
    pub unsafe fn front(this: *mut Self) -> *mut string {
        rt::check!(
            !Self::__Cr_empty_const_2762d(this),
            __libcpp_verbose_abort_87ddb(
                c"%s".as_ptr(),
                c"deque:1570: libc++ Hardening assertion !empty() failed: deque::front called on an empty deque\n"
                    .as_ptr()
            )
        );
        (*__split_buffer_pointer_layout_1e63::__Cr_begin_14301(&raw mut (*this).__map_.base).add((*this).__start_ / 21))
            .add((*this).__start_ % 21)
    }

    #[inline]
    pub unsafe fn __Cr_back_b0f31(this: *mut Self) -> *mut string {
        rt::check!(
            !Self::__Cr_empty_const_2762d(this),
            __libcpp_verbose_abort_87ddb(
                c"%s".as_ptr(),
                c"deque:1582: libc++ Hardening assertion !empty() failed: deque::back called on an empty deque\n"
                    .as_ptr()
            )
        );
        let p: usize = Self::__Cr_size_const_43995(this).wrapping_add((*this).__start_).wrapping_sub(1);
        (*__split_buffer_pointer_layout_1e63::__Cr_begin_14301(&raw mut (*this).__map_.base).add(p / 21)).add(p % 21)
    }
}

impl deque_vector_ArgSpec {
    #[inline]
    pub unsafe fn back(this: *mut Self) -> *mut vector_ArgSpec {
        rt::check!(
            !Self::empty(this),
            __libcpp_verbose_abort_87ddb(
                c"%s".as_ptr(),
                c"deque:1582: libc++ Hardening assertion !empty() failed: deque::back called on an empty deque\n"
                    .as_ptr()
            )
        );
        let p: usize = Self::size(this).wrapping_add((*this).__start_).wrapping_sub(1);
        (*__split_buffer_pointer_layout_6586::begin(&raw mut (*this).__map_.base).add(p / 21)).add(p % 21)
    }
}

impl deque_string {
    pub unsafe fn __Cr_push_back_string_ref_85029(this: *mut Self, __v: *const string) {
        let a: *mut allocator_string = Self::__Cr___alloc_ab975(this);
        if Self::__Cr___back_spare_const_322b2(this) == 0 {
            Self::__Cr___add_back_capacity_613ac(this);
        }
        // __back_spare() >= 1
        allocator_traits_allocator_string::__Cr_construct_string_string_ref_0_allocator_string_ref_string_ptr_string_ref_361_14228(*a, Self::__Cr_end_68496(this).__Cr_op_deref_const_7bb83(), __v);
        let p_1 = Self::__Cr___size_094b0(this);
        *p_1 = (*p_1).wrapping_add(1);
    }
}

impl deque_vector_ArgSpec {
    pub unsafe fn push_back(this: *mut Self, __v: *mut vector_ArgSpec) {
        let a: *mut allocator_vector_ArgSpec = Self::__alloc(this);
        if Self::__back_spare(this) == 0 {
            Self::__add_back_capacity(this);
        }
        // __back_spare() >= 1
        allocator_traits_allocator_vector_ArgSpec::construct_vector_ArgSpec_vector_ArgSpec_0(
            *a,
            Self::end(this).op_deref(),
            __v,
        );
        let p_1 = Self::__size(this);
        *p_1 = (*p_1).wrapping_add(1);
    }
}

impl deque_Binding {
    pub unsafe fn emplace_back(this: *mut Self) -> *mut Binding {
        let a: *mut allocator_Binding = Self::__alloc(this);
        if Self::__back_spare(this) == 0 {
            Self::__add_back_capacity(this);
        }
        // __back_spare() >= 1
        allocator_traits_allocator_Binding::construct_Binding_0(*a, Self::end(this).op_deref());
        let p_1 = Self::__size(this);
        *p_1 = (*p_1).wrapping_add(1);
        (*__deque_iterator_Binding_76a0::op_dec(&mut Self::end(this))).op_deref()
    }
}

impl deque_Scope {
    pub unsafe fn emplace_back(this: *mut Self) -> *mut Scope {
        let a: *mut allocator_Scope = Self::__alloc(this);
        if Self::__back_spare(this) == 0 {
            Self::__add_back_capacity(this);
        }
        // __back_spare() >= 1
        allocator_traits_allocator_Scope::construct_Scope_0(*a, Self::end(this).op_deref());
        let p_1 = Self::__size(this);
        *p_1 = (*p_1).wrapping_add(1);
        (*__deque_iterator_Scope_Scope_ptr_326b::op_dec(&mut Self::end(this))).op_deref()
    }
}

impl deque_string {
    pub unsafe fn emplace_back_string_view_ref(this: *mut Self, __args: *mut string_view) -> *mut string {
        let a: *mut allocator_string = Self::__Cr___alloc_ab975(this);
        if Self::__Cr___back_spare_const_322b2(this) == 0 {
            Self::__Cr___add_back_capacity_613ac(this);
        }
        // __back_spare() >= 1
        allocator_traits_allocator_string::__Cr_construct_string_string_view_ref_0_allocator_string_ref_string_ptr_string_view_ref_d2362(*a, Self::__Cr_end_68496(this).__Cr_op_deref_const_7bb83(), *__args);
        let p_1 = Self::__Cr___size_094b0(this);
        *p_1 = (*p_1).wrapping_add(1);
        (*__deque_iterator_string_8526::op_dec(&mut Self::__Cr_end_68496(this))).__Cr_op_deref_const_7bb83()
    }
}

impl deque_Binding {
    // Create back capacity for one block of elements.
    // Strong guarantee.  Either do it or don't touch anything.
    pub unsafe fn __add_back_capacity(this: *mut Self) {
        let a: *mut allocator_Binding = Self::__alloc(this);
        if Self::__front_spare(this) >= 4 {
            (*this).__start_ = (*this).__start_.wrapping_sub(4);
            let mut pt = *__split_buffer_Binding_ptr_da25::front(&raw mut (*this).__map_);
            __split_buffer_Binding_ptr_da25::pop_front(&raw mut (*this).__map_);
            __split_buffer_Binding_ptr_da25::emplace_back_Binding_ptr_ref(&raw mut (*this).__map_, &raw mut pt);
        } else if __split_buffer_pointer_layout_7672::size(&raw const (*this).__map_.base)
            < __split_buffer_pointer_layout_7672::capacity(&raw const (*this).__map_.base)
        {
            // until it is allocated.  If we throw, we don't need to fix
            // anything up (any added buffers are undetectible)
            if __split_buffer_pointer_layout_7672::__back_spare(&raw const (*this).__map_.base) != 0 {
                __split_buffer_Binding_ptr_da25::emplace_back_Binding_ptr(
                    &raw mut (*this).__map_,
                    &mut allocator_traits_allocator_Binding::allocate(a, 4),
                );
            } else {
                __split_buffer_Binding_ptr_da25::emplace_front_Binding_ptr(
                    &raw mut (*this).__map_,
                    &mut allocator_traits_allocator_Binding::allocate(a, 4),
                );
                // Done allocating, reorder capacity
                let mut pt_2 = *__split_buffer_Binding_ptr_da25::front(&raw mut (*this).__map_);
                __split_buffer_Binding_ptr_da25::pop_front(&raw mut (*this).__map_);
                __split_buffer_Binding_ptr_da25::emplace_back_Binding_ptr_ref(&raw mut (*this).__map_, &raw mut pt_2);
            }
        } else {
            let mut buf = rt::room!(__split_buffer_Binding_ptr_da25);
            __split_buffer_Binding_ptr_da25::ctor(
                &raw mut buf,
                2usize
                    .wrapping_mul(__split_buffer_pointer_layout_7672::capacity(&raw const (*this).__map_.base))
                    .max(1),
                __split_buffer_pointer_layout_7672::size(&raw const (*this).__map_.base),
                *__split_buffer_pointer_layout_7672::__get_allocator(&raw mut (*this).__map_.base),
            );
            let ___buf = rt::guard(&raw mut buf);
            let mut hold = unique_ptr_Binding_ptr_6dc5::new_d076(
                allocator_traits_allocator_Binding::allocate(a, 4),
                __allocator_destructor_allocator_Binding::new(a, 4),
            );
            let ___hold = rt::guard(&raw mut hold);
            __split_buffer_Binding_ptr_da25::emplace_back_Binding_ptr(
                &raw mut buf,
                &mut unique_ptr_Binding_ptr_6dc5::get(&raw const hold),
            );
            unique_ptr_Binding_ptr_6dc5::release(&raw mut hold);
            let mut i = __split_buffer_pointer_layout_7672::end(&raw mut (*this).__map_.base);
            while i != __split_buffer_pointer_layout_7672::begin(&raw mut (*this).__map_.base) {
                i = i.sub(1);
                __split_buffer_Binding_ptr_da25::emplace_front_Binding_ptr_ref(&raw mut buf, i);
            }
            __split_buffer_Binding_ptr_da25::__swap_without_allocator(&raw mut (*this).__map_, &raw mut buf);
        }
    }
}

impl deque_Scope {
    pub unsafe fn __add_back_capacity(this: *mut Self) {
        let a: *mut allocator_Scope = Self::__alloc(this);
        if Self::__front_spare(this) >= 4 {
            (*this).__start_ = (*this).__start_.wrapping_sub(4);
            let mut pt = *__split_buffer_Scope_ptr_1b29::front(&raw mut (*this).__map_);
            __split_buffer_Scope_ptr_1b29::pop_front(&raw mut (*this).__map_);
            __split_buffer_Scope_ptr_1b29::emplace_back_Scope_ptr_ref(&raw mut (*this).__map_, &raw mut pt);
        } else if __split_buffer_pointer_layout_2e45::size(&raw const (*this).__map_.base)
            < __split_buffer_pointer_layout_2e45::capacity(&raw const (*this).__map_.base)
        {
            // until it is allocated.  If we throw, we don't need to fix
            // anything up (any added buffers are undetectible)
            if __split_buffer_pointer_layout_2e45::__back_spare(&raw const (*this).__map_.base) != 0 {
                __split_buffer_Scope_ptr_1b29::emplace_back_Scope_ptr(
                    &raw mut (*this).__map_,
                    &mut allocator_traits_allocator_Scope::allocate(a, 4),
                );
            } else {
                __split_buffer_Scope_ptr_1b29::emplace_front_Scope_ptr(
                    &raw mut (*this).__map_,
                    &mut allocator_traits_allocator_Scope::allocate(a, 4),
                );
                // Done allocating, reorder capacity
                let mut pt_2 = *__split_buffer_Scope_ptr_1b29::front(&raw mut (*this).__map_);
                __split_buffer_Scope_ptr_1b29::pop_front(&raw mut (*this).__map_);
                __split_buffer_Scope_ptr_1b29::emplace_back_Scope_ptr_ref(&raw mut (*this).__map_, &raw mut pt_2);
            }
        } else {
            let mut buf = rt::room!(__split_buffer_Scope_ptr_1b29);
            __split_buffer_Scope_ptr_1b29::ctor(
                &raw mut buf,
                2usize
                    .wrapping_mul(__split_buffer_pointer_layout_2e45::capacity(&raw const (*this).__map_.base))
                    .max(1),
                __split_buffer_pointer_layout_2e45::size(&raw const (*this).__map_.base),
                *__split_buffer_pointer_layout_2e45::__get_allocator(&raw mut (*this).__map_.base),
            );
            let ___buf = rt::guard(&raw mut buf);
            let mut hold = unique_ptr_Scope_ptr_4bc0::new_30c8(
                allocator_traits_allocator_Scope::allocate(a, 4),
                __allocator_destructor_allocator_Scope::new(a, 4),
            );
            let ___hold = rt::guard(&raw mut hold);
            __split_buffer_Scope_ptr_1b29::emplace_back_Scope_ptr(
                &raw mut buf,
                &mut unique_ptr_Scope_ptr_4bc0::get(&raw const hold),
            );
            unique_ptr_Scope_ptr_4bc0::release(&raw mut hold);
            let mut i = __split_buffer_pointer_layout_2e45::end(&raw mut (*this).__map_.base);
            while i != __split_buffer_pointer_layout_2e45::begin(&raw mut (*this).__map_.base) {
                i = i.sub(1);
                __split_buffer_Scope_ptr_1b29::emplace_front_Scope_ptr_ref(&raw mut buf, i);
            }
            __split_buffer_Scope_ptr_1b29::__swap_without_allocator(&raw mut (*this).__map_, &raw mut buf);
        }
    }
}

impl deque_string {
    pub unsafe fn __Cr___add_back_capacity_613ac(this: *mut Self) {
        let a: *mut allocator_string = Self::__Cr___alloc_ab975(this);
        if Self::__Cr___front_spare_const_91ca4(this) >= 21 {
            (*this).__start_ = (*this).__start_.wrapping_sub(21);
            let mut pt = *__split_buffer_string_ptr_3201::__Cr_front_096a5(&raw mut (*this).__map_);
            __split_buffer_string_ptr_3201::__Cr_pop_front_6d6f1(&raw mut (*this).__map_);
            __split_buffer_string_ptr_3201::__Cr_emplace_back_string_ptr_ref_string_ptr_ref_943_e89df(
                &raw mut (*this).__map_,
                &raw mut pt,
            );
        } else if __split_buffer_pointer_layout_1e63::__Cr_size_const_74c09(&raw const (*this).__map_.base)
            < __split_buffer_pointer_layout_1e63::__Cr_capacity_const_a20d7(&raw const (*this).__map_.base)
        {
            // until it is allocated.  If we throw, we don't need to fix
            // anything up (any added buffers are undetectible)
            if __split_buffer_pointer_layout_1e63::__Cr___back_spare_const_cbd9f(&raw const (*this).__map_.base) != 0 {
                __split_buffer_string_ptr_3201::__Cr_emplace_back_string_ptr_string_ptr_ref_943_1d3ae(
                    &raw mut (*this).__map_,
                    &mut allocator_traits_allocator_string::__Cr_allocate_allocator_string_ref_usize_fde8b(a, 21),
                );
            } else {
                __split_buffer_string_ptr_3201::__Cr_emplace_front_string_ptr_string_ptr_ref_919_7be98(
                    &raw mut (*this).__map_,
                    &mut allocator_traits_allocator_string::__Cr_allocate_allocator_string_ref_usize_fde8b(a, 21),
                );
                // Done allocating, reorder capacity
                let mut pt_2 = *__split_buffer_string_ptr_3201::__Cr_front_096a5(&raw mut (*this).__map_);
                __split_buffer_string_ptr_3201::__Cr_pop_front_6d6f1(&raw mut (*this).__map_);
                __split_buffer_string_ptr_3201::__Cr_emplace_back_string_ptr_ref_string_ptr_ref_943_e89df(
                    &raw mut (*this).__map_,
                    &raw mut pt_2,
                );
            }
        } else {
            let mut buf = rt::room!(__split_buffer_string_ptr_3201);
            __split_buffer_string_ptr_3201::__Cr_ctor_usize_usize_allocator_string_ptr_ref_0f254(
                &raw mut buf,
                2usize
                    .wrapping_mul(__split_buffer_pointer_layout_1e63::__Cr_capacity_const_a20d7(
                        &raw const (*this).__map_.base,
                    ))
                    .max(1),
                __split_buffer_pointer_layout_1e63::__Cr_size_const_74c09(&raw const (*this).__map_.base),
                *__split_buffer_pointer_layout_1e63::__Cr___get_allocator_0a5ac(&raw mut (*this).__map_.base),
            );
            let ___buf = rt::guard(&raw mut buf);
            let mut hold = unique_ptr_string_ptr_7010::new_4b28(
                allocator_traits_allocator_string::__Cr_allocate_allocator_string_ref_usize_fde8b(a, 21),
                __allocator_destructor_allocator_string::__Cr_new_allocator_string_ref_usize_7cc5b(a, 21),
            );
            let ___hold = rt::guard(&raw mut hold);
            __split_buffer_string_ptr_3201::__Cr_emplace_back_string_ptr_string_ptr_ref_943_1d3ae(
                &raw mut buf,
                &mut unique_ptr_string_ptr_7010::__Cr_get_const_e57ec(&raw const hold),
            );
            unique_ptr_string_ptr_7010::__Cr_release_958f5(&raw mut hold);
            let mut i = __split_buffer_pointer_layout_1e63::__Cr_end_b888b(&raw mut (*this).__map_.base);
            while i != __split_buffer_pointer_layout_1e63::__Cr_begin_14301(&raw mut (*this).__map_.base) {
                i = i.sub(1);
                __split_buffer_string_ptr_3201::__Cr_emplace_front_string_ptr_ref_string_ptr_ref_919_916b0(
                    &raw mut buf,
                    i,
                );
            }
            __split_buffer_string_ptr_3201::__Cr___swap_without_allocator___split_buffer_string_ptr_3201_ref_bce8d(
                &raw mut (*this).__map_,
                &raw mut buf,
            );
        }
    }
}

impl deque_vector_ArgSpec {
    pub unsafe fn __add_back_capacity(this: *mut Self) {
        let a: *mut allocator_vector_ArgSpec = Self::__alloc(this);
        if Self::__front_spare(this) >= 21 {
            (*this).__start_ = (*this).__start_.wrapping_sub(21);
            let mut pt = *__split_buffer_055f::front(&raw mut (*this).__map_);
            __split_buffer_055f::pop_front(&raw mut (*this).__map_);
            __split_buffer_055f::emplace_back_vector_ArgSpec_ptr_ref(&raw mut (*this).__map_, &raw mut pt);
        } else if __split_buffer_pointer_layout_6586::size(&raw const (*this).__map_.base)
            < __split_buffer_pointer_layout_6586::capacity(&raw const (*this).__map_.base)
        {
            // until it is allocated.  If we throw, we don't need to fix
            // anything up (any added buffers are undetectible)
            if __split_buffer_pointer_layout_6586::__back_spare(&raw const (*this).__map_.base) != 0 {
                __split_buffer_055f::emplace_back_vector_ArgSpec_ptr(
                    &raw mut (*this).__map_,
                    &mut allocator_traits_allocator_vector_ArgSpec::allocate(a, 21),
                );
            } else {
                __split_buffer_055f::emplace_front_vector_ArgSpec_ptr(
                    &raw mut (*this).__map_,
                    &mut allocator_traits_allocator_vector_ArgSpec::allocate(a, 21),
                );
                // Done allocating, reorder capacity
                let mut pt_2 = *__split_buffer_055f::front(&raw mut (*this).__map_);
                __split_buffer_055f::pop_front(&raw mut (*this).__map_);
                __split_buffer_055f::emplace_back_vector_ArgSpec_ptr_ref(&raw mut (*this).__map_, &raw mut pt_2);
            }
        } else {
            let mut buf = rt::room!(__split_buffer_055f);
            __split_buffer_055f::ctor(
                &raw mut buf,
                2usize
                    .wrapping_mul(__split_buffer_pointer_layout_6586::capacity(&raw const (*this).__map_.base))
                    .max(1),
                __split_buffer_pointer_layout_6586::size(&raw const (*this).__map_.base),
                *__split_buffer_pointer_layout_6586::__get_allocator(&raw mut (*this).__map_.base),
            );
            let ___buf = rt::guard(&raw mut buf);
            let mut hold = unique_ptr_c74d::new_c614(
                allocator_traits_allocator_vector_ArgSpec::allocate(a, 21),
                __allocator_destructor_allocator_vector_ArgSpec::new(a, 21),
            );
            let ___hold = rt::guard(&raw mut hold);
            __split_buffer_055f::emplace_back_vector_ArgSpec_ptr(
                &raw mut buf,
                &mut unique_ptr_c74d::get(&raw const hold),
            );
            unique_ptr_c74d::release(&raw mut hold);
            let mut i = __split_buffer_pointer_layout_6586::end(&raw mut (*this).__map_.base);
            while i != __split_buffer_pointer_layout_6586::begin(&raw mut (*this).__map_.base) {
                i = i.sub(1);
                __split_buffer_055f::emplace_front_vector_ArgSpec_ptr_ref(&raw mut buf, i);
            }
            __split_buffer_055f::__swap_without_allocator(&raw mut (*this).__map_, &raw mut buf);
        }
    }
}

impl deque_string {
    pub unsafe fn pop_front(this: *mut Self) {
        rt::check!(
            !Self::__Cr_empty_const_2762d(this),
            __libcpp_verbose_abort_87ddb(
                c"%s".as_ptr(),
                c"deque:2192: libc++ Hardening assertion !empty() failed: deque::pop_front called on an empty deque\n"
                    .as_ptr()
            )
        );
        let old_sz = Self::__Cr_size_const_43995(this);
        let a: *mut allocator_string = Self::__Cr___alloc_ab975(this);
        allocator_traits_allocator_string::__Cr_destroy_string_0_allocator_string_ref_string_ptr_372_51522(
            *a,
            __to_address_string(
                (*__split_buffer_pointer_layout_1e63::__Cr_begin_14301(&raw mut (*this).__map_.base)
                    .add((*this).__start_ / 21))
                .add((*this).__start_ % 21),
            ),
        );
        let p_1 = Self::__Cr___size_094b0(this);
        *p_1 = (*p_1).wrapping_sub(1);
        (*this).__start_ = (*this).__start_.wrapping_add(1);
        Self::__maybe_remove_front_spare(this, true);
    }
}

impl deque_Binding {
    #[inline]
    pub unsafe fn clear(this: *mut Self) {
        let a: *mut allocator_Binding = Self::__alloc(this);
        let mut i = Self::begin(this);
        let e = Self::end(this);
        while !op_eq___deque_iterator_Binding_76a0_ref(i, e) {
            allocator_traits_allocator_Binding::destroy_Binding_0(*a, i.op_deref());
            __deque_iterator_Binding_76a0::op_inc(&raw mut i);
        }
        *Self::__size(this) = 0;
        while __split_buffer_pointer_layout_7672::size(&raw const (*this).__map_.base) > 2 {
            allocator_traits_allocator_Binding::deallocate(
                a,
                *__split_buffer_Binding_ptr_da25::front(&raw mut (*this).__map_),
                4,
            );
            __split_buffer_Binding_ptr_da25::pop_front(&raw mut (*this).__map_);
        }
        match __split_buffer_pointer_layout_7672::size(&raw const (*this).__map_.base) {
            1 => {
                (*this).__start_ = (4isize / 2) as usize;
            }
            2 => {
                (*this).__start_ = 4;
            }
            _ => {}
        }
    }
}

impl deque_Scope {
    #[inline]
    pub unsafe fn clear(this: *mut Self) {
        let a: *mut allocator_Scope = Self::__alloc(this);
        let mut i = Self::begin(this);
        let e = Self::end(this);
        while !op_eq___deque_iterator_Scope_Scope_ptr_326b_ref(i, e) {
            allocator_traits_allocator_Scope::destroy_Scope_0(*a, i.op_deref());
            __deque_iterator_Scope_Scope_ptr_326b::op_inc(&raw mut i);
        }
        *Self::__size(this) = 0;
        while __split_buffer_pointer_layout_2e45::size(&raw const (*this).__map_.base) > 2 {
            allocator_traits_allocator_Scope::deallocate(
                a,
                *__split_buffer_Scope_ptr_1b29::front(&raw mut (*this).__map_),
                4,
            );
            __split_buffer_Scope_ptr_1b29::pop_front(&raw mut (*this).__map_);
        }
        match __split_buffer_pointer_layout_2e45::size(&raw const (*this).__map_.base) {
            1 => {
                (*this).__start_ = (4isize / 2) as usize;
            }
            2 => {
                (*this).__start_ = 4;
            }
            _ => {}
        }
    }
}

impl deque_string {
    #[inline]
    pub unsafe fn __Cr_clear_84035(this: *mut Self) {
        let a: *mut allocator_string = Self::__Cr___alloc_ab975(this);
        let mut i = Self::__Cr_begin_be175(this);
        let e = Self::__Cr_end_68496(this);
        while !op_eq(i, e) {
            allocator_traits_allocator_string::__Cr_destroy_string_0_allocator_string_ref_string_ptr_372_51522(
                *a,
                i.__Cr_op_deref_const_7bb83(),
            );
            __deque_iterator_string_8526::__Cr_op_inc_ee65f(&raw mut i);
        }
        *Self::__Cr___size_094b0(this) = 0;
        while __split_buffer_pointer_layout_1e63::__Cr_size_const_74c09(&raw const (*this).__map_.base) > 2 {
            allocator_traits_allocator_string::__Cr_deallocate_allocator_string_ref_string_ptr_usize_2e85b(
                a,
                *__split_buffer_string_ptr_3201::__Cr_front_096a5(&raw mut (*this).__map_),
                21,
            );
            __split_buffer_string_ptr_3201::__Cr_pop_front_6d6f1(&raw mut (*this).__map_);
        }
        match __split_buffer_pointer_layout_1e63::__Cr_size_const_74c09(&raw const (*this).__map_.base) {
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

impl deque_vector_ArgSpec {
    #[inline]
    pub unsafe fn clear(this: *mut Self) {
        let a: *mut allocator_vector_ArgSpec = Self::__alloc(this);
        let mut i = Self::begin(this);
        let e = Self::end(this);
        while !op_eq___deque_iterator_vector_ArgSpec_881b_ref(i, e) {
            allocator_traits_allocator_vector_ArgSpec::destroy_vector_ArgSpec_0(*a, i.op_deref());
            __deque_iterator_vector_ArgSpec_881b::op_inc(&raw mut i);
        }
        *Self::__size(this) = 0;
        while __split_buffer_pointer_layout_6586::size(&raw const (*this).__map_.base) > 2 {
            allocator_traits_allocator_vector_ArgSpec::deallocate(
                a,
                *__split_buffer_055f::front(&raw mut (*this).__map_),
                21,
            );
            __split_buffer_055f::pop_front(&raw mut (*this).__map_);
        }
        match __split_buffer_pointer_layout_6586::size(&raw const (*this).__map_.base) {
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
