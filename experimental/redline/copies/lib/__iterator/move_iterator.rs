// -*- C++ -*-
//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__iterator/move_iterator.h

use crate::experimental::redline::copies::lib::__vector::vector::vector_ArgSpec;
use crate::experimental::redline::core_::builder::Variable;
use crate::experimental::redline::fast::ast::{Expression, Node, Statement, SwitchCase};
use crate::experimental::redline::fast::scope::{Binding, Scope};
use crate::lib::__iterator::iter_move::iter_move;
use crate::lib::__iterator::move_iterator::move_iterator_string_ptr_ptr;
use crate::lib::string::string;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct move_iterator_Variable_ptr {
    pub __current_: *mut Variable,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct move_iterator_Binding_ptr_ptr {
    pub __current_: *mut *mut Binding,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct move_iterator_Expression_ptr_ptr {
    pub __current_: *mut *mut Expression,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct move_iterator_Node_ptr_ptr {
    pub __current_: *mut *mut Node,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct move_iterator_Scope_ptr_ptr {
    pub __current_: *mut *mut Scope,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct move_iterator_Statement_ptr_ptr {
    pub __current_: *mut *mut Statement,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct move_iterator_SwitchCase_ptr_ptr {
    pub __current_: *mut *mut SwitchCase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct move_iterator_vector_ArgSpec_ptr_ptr {
    pub __current_: *mut *mut vector_ArgSpec,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct move_iterator_usize_ptr {
    pub __current_: *mut usize,
}

impl move_iterator_Variable_ptr {
    #[inline]
    pub unsafe fn new(__i: *mut Variable) -> Self { Self { __current_: __i } }
}

impl move_iterator_Binding_ptr_ptr {
    #[inline]
    pub unsafe fn new(__i: *mut *mut Binding) -> Self { Self { __current_: __i } }
}

impl move_iterator_Expression_ptr_ptr {
    #[inline]
    pub unsafe fn new(__i: *mut *mut Expression) -> Self { Self { __current_: __i } }
}

impl move_iterator_Node_ptr_ptr {
    #[inline]
    pub unsafe fn new(__i: *mut *mut Node) -> Self { Self { __current_: __i } }
}

impl move_iterator_Scope_ptr_ptr {
    #[inline]
    pub unsafe fn new(__i: *mut *mut Scope) -> Self { Self { __current_: __i } }
}

impl move_iterator_Statement_ptr_ptr {
    #[inline]
    pub unsafe fn new(__i: *mut *mut Statement) -> Self { Self { __current_: __i } }
}

impl move_iterator_SwitchCase_ptr_ptr {
    #[inline]
    pub unsafe fn new(__i: *mut *mut SwitchCase) -> Self { Self { __current_: __i } }
}

impl move_iterator_string_ptr_ptr {
    #[inline]
    pub unsafe fn __Cr_new_string_ptr_ptr_9be13(__i: *mut *mut string) -> Self { Self { __current_: __i } }
}

impl move_iterator_vector_ArgSpec_ptr_ptr {
    #[inline]
    pub unsafe fn new(__i: *mut *mut vector_ArgSpec) -> Self { Self { __current_: __i } }
}

impl move_iterator_usize_ptr {
    #[inline]
    pub unsafe fn new(__i: *mut usize) -> Self { Self { __current_: __i } }
}

impl move_iterator_Variable_ptr {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        (*this).__current_ = (*this).__current_.add(1);
        this
    }
}

impl move_iterator_Binding_ptr_ptr {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        (*this).__current_ = (*this).__current_.add(1);
        this
    }
}

impl move_iterator_Expression_ptr_ptr {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        (*this).__current_ = (*this).__current_.add(1);
        this
    }
}

impl move_iterator_Node_ptr_ptr {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        (*this).__current_ = (*this).__current_.add(1);
        this
    }
}

impl move_iterator_Scope_ptr_ptr {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        (*this).__current_ = (*this).__current_.add(1);
        this
    }
}

impl move_iterator_Statement_ptr_ptr {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        (*this).__current_ = (*this).__current_.add(1);
        this
    }
}

impl move_iterator_SwitchCase_ptr_ptr {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        (*this).__current_ = (*this).__current_.add(1);
        this
    }
}

impl move_iterator_string_ptr_ptr {
    #[inline]
    pub unsafe fn __Cr_op_inc_ee0c2(this: *mut Self) -> *mut Self {
        (*this).__current_ = (*this).__current_.add(1);
        this
    }
}

impl move_iterator_vector_ArgSpec_ptr_ptr {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        (*this).__current_ = (*this).__current_.add(1);
        this
    }
}

impl move_iterator_usize_ptr {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        (*this).__current_ = (*this).__current_.add(1);
        this
    }
}

impl move_iterator_Variable_ptr {
    #[inline]
    pub unsafe fn base(this: *const Self) -> *const *mut Variable { &raw const (*this).__current_ }
}

impl move_iterator_Binding_ptr_ptr {
    #[inline]
    pub unsafe fn base(this: *const Self) -> *const *mut *mut Binding { &raw const (*this).__current_ }
}

impl move_iterator_Expression_ptr_ptr {
    #[inline]
    pub unsafe fn base(this: *const Self) -> *const *mut *mut Expression { &raw const (*this).__current_ }
}

impl move_iterator_Node_ptr_ptr {
    #[inline]
    pub unsafe fn base(this: *const Self) -> *const *mut *mut Node { &raw const (*this).__current_ }
}

impl move_iterator_Scope_ptr_ptr {
    #[inline]
    pub unsafe fn base(this: *const Self) -> *const *mut *mut Scope { &raw const (*this).__current_ }
}

impl move_iterator_Statement_ptr_ptr {
    #[inline]
    pub unsafe fn base(this: *const Self) -> *const *mut *mut Statement { &raw const (*this).__current_ }
}

impl move_iterator_SwitchCase_ptr_ptr {
    #[inline]
    pub unsafe fn base(this: *const Self) -> *const *mut *mut SwitchCase { &raw const (*this).__current_ }
}

impl move_iterator_string_ptr_ptr {
    #[inline]
    pub unsafe fn __Cr_base_const_44b90(this: *const Self) -> *const *mut *mut string { &raw const (*this).__current_ }
}

impl move_iterator_vector_ArgSpec_ptr_ptr {
    #[inline]
    pub unsafe fn base(this: *const Self) -> *const *mut *mut vector_ArgSpec { &raw const (*this).__current_ }
}

impl move_iterator_usize_ptr {
    #[inline]
    pub unsafe fn base(this: *const Self) -> *const *mut usize { &raw const (*this).__current_ }
}

impl move_iterator_Variable_ptr {
    #[inline]
    pub unsafe fn op_deref(this: *const Self) -> *mut Variable { iter_move.call_Variable_ptr_ref((*this).__current_) }
}

impl move_iterator_Binding_ptr_ptr {
    #[inline]
    pub unsafe fn op_deref(this: *const Self) -> *mut *mut Binding {
        iter_move.call_Binding_ptr_ptr_ref((*this).__current_)
    }
}

impl move_iterator_Expression_ptr_ptr {
    #[inline]
    pub unsafe fn op_deref(this: *const Self) -> *mut *mut Expression {
        iter_move.call_Expression_ptr_ptr_ref((*this).__current_)
    }
}

impl move_iterator_Node_ptr_ptr {
    #[inline]
    pub unsafe fn op_deref(this: *const Self) -> *mut *mut Node {
        iter_move.__iter_move_call_Node_ptr_ptr_ref_Node_ptr_ptr_ref_const_73_4e698((*this).__current_)
    }
}

impl move_iterator_Scope_ptr_ptr {
    #[inline]
    pub unsafe fn op_deref(this: *const Self) -> *mut *mut Scope {
        iter_move.call_Scope_ptr_ptr_ref((*this).__current_)
    }
}

impl move_iterator_Statement_ptr_ptr {
    #[inline]
    pub unsafe fn op_deref(this: *const Self) -> *mut *mut Statement {
        iter_move.call_Statement_ptr_ptr_ref((*this).__current_)
    }
}

impl move_iterator_SwitchCase_ptr_ptr {
    #[inline]
    pub unsafe fn op_deref(this: *const Self) -> *mut *mut SwitchCase {
        iter_move.call_SwitchCase_ptr_ptr_ref((*this).__current_)
    }
}

impl move_iterator_string_ptr_ptr {
    #[inline]
    pub unsafe fn __Cr_op_deref_const_5c573(this: *const Self) -> *mut *mut string {
        iter_move.__iter_move_call_string_ptr_ptr_ref_string_ptr_ptr_ref_const_73_60b16((*this).__current_)
    }
}

impl move_iterator_vector_ArgSpec_ptr_ptr {
    #[inline]
    pub unsafe fn op_deref(this: *const Self) -> *mut *mut vector_ArgSpec {
        iter_move.call_vector_ArgSpec_ptr_ptr_ref((*this).__current_)
    }
}

impl move_iterator_usize_ptr {
    #[inline]
    pub unsafe fn op_deref(this: *const Self) -> *mut usize { iter_move.call_usize_ptr_ref((*this).__current_) }
}

#[inline]
pub unsafe fn op_sub_Variable_ptr_Variable_ptr(
    __x: *const move_iterator_Variable_ptr,
    __y: *const move_iterator_Variable_ptr,
) -> isize {
    rt::ptr_diff(*move_iterator_Variable_ptr::base(__x), *move_iterator_Variable_ptr::base(__y))
}

#[inline]
pub unsafe fn op_sub_Binding_ptr_ptr_Binding_ptr_ptr(
    __x: *const move_iterator_Binding_ptr_ptr,
    __y: *const move_iterator_Binding_ptr_ptr,
) -> isize {
    rt::ptr_diff(*move_iterator_Binding_ptr_ptr::base(__x), *move_iterator_Binding_ptr_ptr::base(__y))
}

#[inline]
pub unsafe fn op_sub_4baa(
    __x: *const move_iterator_Expression_ptr_ptr,
    __y: *const move_iterator_Expression_ptr_ptr,
) -> isize {
    rt::ptr_diff(*move_iterator_Expression_ptr_ptr::base(__x), *move_iterator_Expression_ptr_ptr::base(__y))
}

#[inline]
pub unsafe fn op_sub_Node_ptr_ptr_Node_ptr_ptr(
    __x: *const move_iterator_Node_ptr_ptr,
    __y: *const move_iterator_Node_ptr_ptr,
) -> isize {
    rt::ptr_diff(*move_iterator_Node_ptr_ptr::base(__x), *move_iterator_Node_ptr_ptr::base(__y))
}

#[inline]
pub unsafe fn op_sub_Scope_ptr_ptr_Scope_ptr_ptr(
    __x: *const move_iterator_Scope_ptr_ptr,
    __y: *const move_iterator_Scope_ptr_ptr,
) -> isize {
    rt::ptr_diff(*move_iterator_Scope_ptr_ptr::base(__x), *move_iterator_Scope_ptr_ptr::base(__y))
}

#[inline]
pub unsafe fn op_sub_1cc4(
    __x: *const move_iterator_Statement_ptr_ptr,
    __y: *const move_iterator_Statement_ptr_ptr,
) -> isize {
    rt::ptr_diff(*move_iterator_Statement_ptr_ptr::base(__x), *move_iterator_Statement_ptr_ptr::base(__y))
}

#[inline]
pub unsafe fn op_sub_5923(
    __x: *const move_iterator_SwitchCase_ptr_ptr,
    __y: *const move_iterator_SwitchCase_ptr_ptr,
) -> isize {
    rt::ptr_diff(*move_iterator_SwitchCase_ptr_ptr::base(__x), *move_iterator_SwitchCase_ptr_ptr::base(__y))
}

#[inline]
pub unsafe fn op_sub_string_ptr_ptr_string_ptr_ptr(
    __x: *const move_iterator_string_ptr_ptr,
    __y: *const move_iterator_string_ptr_ptr,
) -> isize {
    rt::ptr_diff(
        *move_iterator_string_ptr_ptr::__Cr_base_const_44b90(__x),
        *move_iterator_string_ptr_ptr::__Cr_base_const_44b90(__y),
    )
}

#[inline]
pub unsafe fn op_sub_b1b4(
    __x: *const move_iterator_vector_ArgSpec_ptr_ptr,
    __y: *const move_iterator_vector_ArgSpec_ptr_ptr,
) -> isize {
    rt::ptr_diff(*move_iterator_vector_ArgSpec_ptr_ptr::base(__x), *move_iterator_vector_ArgSpec_ptr_ptr::base(__y))
}

#[inline]
pub unsafe fn op_sub_usize_ptr_usize_ptr(
    __x: *const move_iterator_usize_ptr,
    __y: *const move_iterator_usize_ptr,
) -> isize {
    rt::ptr_diff(*move_iterator_usize_ptr::base(__x), *move_iterator_usize_ptr::base(__y))
}
