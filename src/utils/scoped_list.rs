// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/utils/scoped-list.h

use crate::lib::__memory::allocator::allocator;
use crate::lib::__utility::pair::pair;
use crate::lib::__vector::vector::{__Cr_vector_a38e9, vector_pair_VariableProxy_ptr_i32, vector_void_ptr};
use crate::src::ast::ast::{Expression, VariableProxy};
use crate::src::base::vector::base_Vector_d161b;

/// ScopedList is a scope-lifetime list with a std::vector backing that can be
/// reused between ScopedLists. Note that a ScopedList in an outer scope cannot
/// add any entries if there is a ScopedList with the same backing in an inner
/// scope.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ScopedList<T, TBacking> {
    pub buffer_: *mut __Cr_vector_a38e9<TBacking, allocator<TBacking>>,
    pub start_: usize,
    pub end_: usize,
    pub _of: std::marker::PhantomData<T>,
}

pub type ScopedList_pair_VariableProxy_ptr_i32 =
    ScopedList<pair<*mut VariableProxy, i32>, pair<*mut VariableProxy, i32>>;

impl<T: Copy> rt::Destroy for ScopedList<*mut T, *mut rt::c_void> {
    #[inline(always)]
    unsafe fn destroy(this: *mut ScopedList<*mut T, *mut rt::c_void>) {
        ScopedList::<*mut T, *mut rt::c_void>::internal_dtor_f7d9b(this)
    }
}

impl<T: Copy, TBacking: Copy> ScopedList<T, TBacking> {
    #[inline]
    pub unsafe fn new(buffer: *mut __Cr_vector_a38e9<TBacking, allocator<TBacking>>) -> Self {
        Self {
            buffer_: buffer,
            start_: __Cr_vector_a38e9::<TBacking, allocator<TBacking>>::size(buffer),
            end_: __Cr_vector_a38e9::<TBacking, allocator<TBacking>>::size(buffer),
            _of: std::marker::PhantomData,
        }
    }

    #[inline]
    pub unsafe fn MergeInto(this: *mut Self, parent: *mut Self) {
        (*parent).end_ = (*this).end_;
        (*this).start_ = (*this).end_;
    }

    #[inline]
    pub unsafe fn length(this: *const Self) -> i32 { (*this).end_.wrapping_sub((*this).start_) as i32 }
}

impl ScopedList_pair_VariableProxy_ptr_i32 {
    #[inline]
    pub unsafe fn internal_dtor_32a5b(this: *mut Self) { Self::internal_Rewind_i32_612ed(this, 0); }

    #[inline]
    pub unsafe fn internal_Rewind_i32_612ed(this: *mut Self, length: i32) {
        (*this).end_ = (*this).start_.wrapping_add(length as usize);
        vector_pair_VariableProxy_ptr_i32::__Cr_resize_usize_a52bd((*this).buffer_, (*this).end_);
    }

    #[inline]
    pub unsafe fn internal_at_i32_c8f19(this: *mut Self, i: i32) -> *mut pair<*mut VariableProxy, i32> {
        let index = (*this).start_.wrapping_add(i as usize);
        vector_pair_VariableProxy_ptr_i32::op_index((*this).buffer_, index)
    }

    #[inline]
    pub unsafe fn Add_pair_VariableProxy_ptr_i32_ref(this: *mut Self, value: pair<*mut VariableProxy, i32>) {
        vector_pair_VariableProxy_ptr_i32::__Cr_push_back_T_7444b((*this).buffer_, value);
        (*this).end_ = (*this).end_.wrapping_add(1);
    }

    #[inline]
    pub unsafe fn DropLast(this: *mut Self) {
        vector_pair_VariableProxy_ptr_i32::__Cr_pop_back_a6347((*this).buffer_);
        (*this).end_ = (*this).end_.wrapping_sub(1);
    }

    #[inline]
    pub unsafe fn begin(this: *mut Self) -> *mut pair<*mut VariableProxy, i32> {
        vector_pair_VariableProxy_ptr_i32::data((*this).buffer_).add((*this).start_)
    }

    #[inline]
    pub unsafe fn end(this: *mut Self) -> *mut pair<*mut VariableProxy, i32> {
        vector_pair_VariableProxy_ptr_i32::data((*this).buffer_).add((*this).end_)
    }
}

impl<T: Copy> ScopedList<*mut T, *mut rt::c_void> {
    #[inline]
    pub unsafe fn internal_dtor_f7d9b(this: *mut Self) { Self::internal_Rewind_i32_ffcaf(this, 0); }

    #[inline]
    pub unsafe fn internal_Rewind_i32_ffcaf(this: *mut Self, length: i32) {
        (*this).end_ = (*this).start_.wrapping_add(length as usize);
        vector_void_ptr::__Cr_resize_usize_7584b((*this).buffer_, (*this).end_);
    }

    #[inline]
    pub unsafe fn internal_at_i32_54f6f(this: *mut Self, i: i32) -> *mut *mut T {
        let index = (*this).start_.wrapping_add(i as usize);
        vector_void_ptr::op_index((*this).buffer_, index) as *mut *mut T
    }

    #[inline]
    pub unsafe fn ToConstVector(this: *const Self) -> base_Vector_d161b<*mut T> {
        let data = vector_void_ptr::data((*this).buffer_).add((*this).start_) as *mut *mut T;
        base_Vector_d161b::<*mut T>::new_T_usize(data, Self::length(this) as usize)
    }

    #[inline]
    pub unsafe fn Add(this: *mut Self, value: *mut T) {
        vector_void_ptr::__Cr_push_back_T_780bf((*this).buffer_, value as *mut rt::c_void);
        (*this).end_ = (*this).end_.wrapping_add(1);
    }
}

impl ScopedList<*mut Expression, *mut rt::c_void> {
    #[inline]
    pub unsafe fn at_const(this: *const Self, i: i32) -> *const *mut Expression {
        let index = (*this).start_.wrapping_add(i as usize);
        vector_void_ptr::op_index((*this).buffer_, index) as *const *mut Expression
    }

    #[inline]
    pub unsafe fn AddAll(this: *mut Self, list: base_Vector_d161b<*mut Expression>) {
        vector_void_ptr::__Cr_reserve_usize_4df19(
            (*this).buffer_,
            vector_void_ptr::size((*this).buffer_).wrapping_add(list.length() as usize),
        );
        let mut i: i32 = 0;
        while i < list.length() {
            vector_void_ptr::__Cr_push_back_T_780bf((*this).buffer_, *list.at(i as usize) as *mut rt::c_void);
            i = i.wrapping_add(1);
        }
        (*this).end_ = (*this).end_.wrapping_add(list.length() as usize);
    }
}
