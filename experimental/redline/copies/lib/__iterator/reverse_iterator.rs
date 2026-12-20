// -*- C++ -*-
//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__iterator/reverse_iterator.h

use crate::experimental::redline::copies::lib::__iterator::wrap_iter::{
    __wrap_iter_Destructor_ptr, __wrap_iter_pair_Slot_Statement_ptr_ptr, op_eq___wrap_iter_Destructor_ptr_ref,
    op_eq___wrap_iter_pair_Slot_Statement_ptr_ptr_ref,
};
use crate::experimental::redline::copies::lib::__utility::pair::pair_Slot_Statement_ptr;
use crate::experimental::redline::fast::arena::Arena_Destructor;
use crate::src::copies::lib::__iterator::wrap_iter::{__wrap_iter_u32_ptr, op_eq___wrap_iter_u32_ptr_ref};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct reverse_iterator___wrap_iter_Destructor_ptr {
    pub current: __wrap_iter_Destructor_ptr,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct reverse_iterator_5dc6 {
    pub current: __wrap_iter_pair_Slot_Statement_ptr_ptr,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct reverse_iterator___wrap_iter_u32_ptr {
    pub current: __wrap_iter_u32_ptr,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct reverse_iterator_pair_Slot_Statement_ptr_ptr {
    pub current: *mut pair_Slot_Statement_ptr,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct reverse_iterator_u32_ptr {
    pub current: *mut u32,
}

impl reverse_iterator___wrap_iter_Destructor_ptr {
    #[inline]
    pub unsafe fn new(__x: __wrap_iter_Destructor_ptr) -> Self { Self { current: __x } }
}

impl reverse_iterator_5dc6 {
    #[inline]
    pub unsafe fn new(__x: __wrap_iter_pair_Slot_Statement_ptr_ptr) -> Self { Self { current: __x } }
}

impl reverse_iterator___wrap_iter_u32_ptr {
    #[inline]
    pub unsafe fn new(__x: __wrap_iter_u32_ptr) -> Self { Self { current: __x } }
}

impl reverse_iterator_pair_Slot_Statement_ptr_ptr {
    #[inline]
    pub unsafe fn new(__x: *mut pair_Slot_Statement_ptr) -> Self { Self { current: __x } }
}

impl reverse_iterator_u32_ptr {
    #[inline]
    pub unsafe fn new(__x: *mut u32) -> Self { Self { current: __x } }
}

impl reverse_iterator___wrap_iter_Destructor_ptr {
    #[inline]
    pub unsafe fn base(self) -> __wrap_iter_Destructor_ptr { self.current }
}

impl reverse_iterator_5dc6 {
    #[inline]
    pub unsafe fn base(self) -> __wrap_iter_pair_Slot_Statement_ptr_ptr { self.current }
}

impl reverse_iterator___wrap_iter_u32_ptr {
    #[inline]
    pub unsafe fn base(self) -> __wrap_iter_u32_ptr { self.current }
}

impl reverse_iterator_pair_Slot_Statement_ptr_ptr {
    #[inline]
    pub unsafe fn base(self) -> *mut pair_Slot_Statement_ptr { self.current }
}

impl reverse_iterator_u32_ptr {
    #[inline]
    pub unsafe fn base(self) -> *mut u32 { self.current }
}

impl reverse_iterator_5dc6 {
    #[inline]
    pub unsafe fn op_deref(self) -> *mut pair_Slot_Statement_ptr {
        let mut tmp = self.current;
        (*__wrap_iter_pair_Slot_Statement_ptr_ptr::op_dec(&raw mut tmp)).op_deref()
    }
}

impl reverse_iterator___wrap_iter_u32_ptr {
    #[inline]
    pub unsafe fn op_deref(self) -> *mut u32 {
        let mut tmp = self.current;
        (*__wrap_iter_u32_ptr::op_dec(&raw mut tmp)).op_deref()
    }
}

impl reverse_iterator_pair_Slot_Statement_ptr_ptr {
    #[inline]
    pub unsafe fn op_deref(self) -> *mut pair_Slot_Statement_ptr {
        let mut tmp = self.current;
        tmp = tmp.sub(1);
        tmp
    }
}

impl reverse_iterator_u32_ptr {
    #[inline]
    pub unsafe fn op_deref(self) -> *mut u32 {
        let mut tmp = self.current;
        tmp = tmp.sub(1);
        tmp
    }
}

impl reverse_iterator___wrap_iter_Destructor_ptr {
    #[inline]
    pub unsafe fn op_arrow(self) -> *mut Arena_Destructor {
        let mut tmp = self.current;
        __wrap_iter_Destructor_ptr::op_dec(&raw mut tmp);
        tmp.op_arrow()
    }

    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        __wrap_iter_Destructor_ptr::op_dec(&raw mut (*this).current);
        this
    }
}

impl reverse_iterator_5dc6 {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        __wrap_iter_pair_Slot_Statement_ptr_ptr::op_dec(&raw mut (*this).current);
        this
    }
}

impl reverse_iterator___wrap_iter_u32_ptr {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        __wrap_iter_u32_ptr::op_dec(&raw mut (*this).current);
        this
    }
}

impl reverse_iterator_pair_Slot_Statement_ptr_ptr {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        (*this).current = (*this).current.sub(1);
        this
    }
}

impl reverse_iterator_u32_ptr {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        (*this).current = (*this).current.sub(1);
        this
    }
}

#[inline]
pub unsafe fn op_eq_847b(__x: reverse_iterator_5dc6, __y: reverse_iterator_5dc6) -> bool {
    op_eq___wrap_iter_pair_Slot_Statement_ptr_ptr_ref(__x.base(), __y.base())
}

#[inline]
pub unsafe fn op_eq_65f2(__x: reverse_iterator___wrap_iter_u32_ptr, __y: reverse_iterator___wrap_iter_u32_ptr) -> bool {
    op_eq___wrap_iter_u32_ptr_ref(__x.base(), __y.base())
}

#[inline]
pub unsafe fn op_ne_e5ec(
    __x: reverse_iterator___wrap_iter_Destructor_ptr,
    __y: reverse_iterator___wrap_iter_Destructor_ptr,
) -> bool {
    !op_eq___wrap_iter_Destructor_ptr_ref(__x.base(), __y.base())
}

#[inline]
pub unsafe fn op_ne_a3b7(
    __x: reverse_iterator_pair_Slot_Statement_ptr_ptr,
    __y: reverse_iterator_pair_Slot_Statement_ptr_ptr,
) -> bool {
    __x.base() != __y.base()
}

#[inline]
pub unsafe fn op_ne_u32_ptr_u32_ptr(__x: reverse_iterator_u32_ptr, __y: reverse_iterator_u32_ptr) -> bool {
    __x.base() != __y.base()
}
