//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__memory/temp_value.h

use crate::experimental::redline::copies::lib::__memory::allocator::{
    allocator_Expression_ptr, allocator_Node_ptr, allocator_Statement_ptr, allocator_SwitchCase_ptr, allocator_Variable,
};
use crate::experimental::redline::copies::lib::__memory::allocator_traits::{
    allocator_traits_allocator_Expression_ptr, allocator_traits_allocator_Node_ptr,
    allocator_traits_allocator_Statement_ptr, allocator_traits_allocator_SwitchCase_ptr,
    allocator_traits_allocator_Variable,
};
use crate::experimental::redline::core_::builder::Variable;
use crate::experimental::redline::fast::ast::{Expression, Node, Statement, SwitchCase};
use crate::lib::__memory::allocator::allocator_usize;
use crate::lib::__memory::allocator_traits::allocator_traits_allocator_usize;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __temp_value_Variable_allocator_Variable {
    pub __v: Variable,
    pub __a: *mut allocator_Variable,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __temp_value_Expression_ptr_d5f4 {
    pub __v: *mut Expression,
    pub __a: *mut allocator_Expression_ptr,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __temp_value_Node_ptr_allocator_Node_ptr {
    pub __v: *mut Node,
    pub __a: *mut allocator_Node_ptr,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __temp_value_Statement_ptr_18ed {
    pub __v: *mut Statement,
    pub __a: *mut allocator_Statement_ptr,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __temp_value_SwitchCase_ptr_ca3a {
    pub __v: *mut SwitchCase,
    pub __a: *mut allocator_SwitchCase_ptr,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __temp_value_usize_allocator_usize {
    pub __v: usize,
    pub __a: *mut allocator_usize,
}

impl __temp_value_Variable_allocator_Variable {
    #[inline]
    pub unsafe fn __addr(this: *mut Self) -> *mut Variable { &raw mut (*this).__v }
}

impl __temp_value_Expression_ptr_d5f4 {
    #[inline]
    pub unsafe fn __addr(this: *mut Self) -> *mut *mut Expression { &raw mut (*this).__v }
}

impl __temp_value_Node_ptr_allocator_Node_ptr {
    #[inline]
    pub unsafe fn __addr(this: *mut Self) -> *mut *mut Node { &raw mut (*this).__v }
}

impl __temp_value_Statement_ptr_18ed {
    #[inline]
    pub unsafe fn __addr(this: *mut Self) -> *mut *mut Statement { &raw mut (*this).__v }
}

impl __temp_value_SwitchCase_ptr_ca3a {
    #[inline]
    pub unsafe fn __addr(this: *mut Self) -> *mut *mut SwitchCase { &raw mut (*this).__v }
}

impl __temp_value_usize_allocator_usize {
    #[inline]
    pub unsafe fn __addr(this: *mut Self) -> *mut usize { &raw mut (*this).__v }
}

impl __temp_value_Variable_allocator_Variable {
    #[inline]
    pub unsafe fn get(this: *mut Self) -> *mut Variable { Self::__addr(this) }
}

impl __temp_value_Expression_ptr_d5f4 {
    #[inline]
    pub unsafe fn get(this: *mut Self) -> *mut *mut Expression { Self::__addr(this) }
}

impl __temp_value_Node_ptr_allocator_Node_ptr {
    #[inline]
    pub unsafe fn get(this: *mut Self) -> *mut *mut Node { Self::__addr(this) }
}

impl __temp_value_Statement_ptr_18ed {
    #[inline]
    pub unsafe fn get(this: *mut Self) -> *mut *mut Statement { Self::__addr(this) }
}

impl __temp_value_SwitchCase_ptr_ca3a {
    #[inline]
    pub unsafe fn get(this: *mut Self) -> *mut *mut SwitchCase { Self::__addr(this) }
}

impl __temp_value_usize_allocator_usize {
    #[inline]
    pub unsafe fn get(this: *mut Self) -> *mut usize { Self::__addr(this) }
}

impl __temp_value_Variable_allocator_Variable {
    #[inline]
    pub unsafe fn ctor_Variable(this: *mut Self, __alloc: *mut allocator_Variable, __args: *mut Variable) {
        (*this).__a = __alloc;
        allocator_traits_allocator_Variable::construct_Variable_Variable_0(*(*this).__a, Self::__addr(this), __args);
    }
}

impl __temp_value_Expression_ptr_d5f4 {
    #[inline]
    pub unsafe fn ctor_Expression_ptr(
        this: *mut Self,
        __alloc: *mut allocator_Expression_ptr,
        __args: *mut Expression,
    ) {
        (*this).__a = __alloc;
        allocator_traits_allocator_Expression_ptr::construct_Expression_ptr_Expression_ptr_0(
            *(*this).__a,
            Self::__addr(this),
            __args,
        );
    }

    #[inline]
    pub unsafe fn ctor_Expression_ptr_ref(
        this: *mut Self,
        __alloc: *mut allocator_Expression_ptr,
        __args: *mut Expression,
    ) {
        (*this).__a = __alloc;
        allocator_traits_allocator_Expression_ptr::construct_Expression_ptr_3bd0(
            *(*this).__a,
            Self::__addr(this),
            __args,
        );
    }
}

impl __temp_value_Node_ptr_allocator_Node_ptr {
    #[inline]
    pub unsafe fn ctor_Node_ptr_ref(this: *mut Self, __alloc: *mut allocator_Node_ptr, __args: *mut Node) {
        (*this).__a = __alloc;
        allocator_traits_allocator_Node_ptr::__Cr_construct_Node_ptr_Node_ptr_ref_0_allocator_Node_ptr_ref_Node_ptr_ptr_Node_ptr_re_15d3f(*(*this).__a, Self::__addr(this), __args);
    }
}

impl __temp_value_Statement_ptr_18ed {
    #[inline]
    pub unsafe fn ctor_Statement_ptr(this: *mut Self, __alloc: *mut allocator_Statement_ptr, __args: *mut Statement) {
        (*this).__a = __alloc;
        allocator_traits_allocator_Statement_ptr::construct_Statement_ptr_Statement_ptr_0(
            *(*this).__a,
            Self::__addr(this),
            __args,
        );
    }

    #[inline]
    pub unsafe fn ctor_Statement_ptr_ref(
        this: *mut Self,
        __alloc: *mut allocator_Statement_ptr,
        __args: *mut Statement,
    ) {
        (*this).__a = __alloc;
        allocator_traits_allocator_Statement_ptr::construct_Statement_ptr_abc2(
            *(*this).__a,
            Self::__addr(this),
            __args,
        );
    }
}

impl __temp_value_SwitchCase_ptr_ca3a {
    #[inline]
    pub unsafe fn ctor_SwitchCase_ptr(
        this: *mut Self,
        __alloc: *mut allocator_SwitchCase_ptr,
        __args: *mut SwitchCase,
    ) {
        (*this).__a = __alloc;
        allocator_traits_allocator_SwitchCase_ptr::construct_SwitchCase_ptr_SwitchCase_ptr_0(
            *(*this).__a,
            Self::__addr(this),
            __args,
        );
    }
}

impl __temp_value_usize_allocator_usize {
    #[inline]
    pub unsafe fn ctor_usize_ref(this: *mut Self, __alloc: *mut allocator_usize, __args: usize) {
        (*this).__a = __alloc;
        allocator_traits_allocator_usize::__Cr_construct_usize_usize_ref_0_allocator_usize_ref_usize_ptr_usize_ref_361_d73a9(*(*this).__a, Self::__addr(this), __args);
    }
}
