// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/utils/scoped-list.h

use crate::src::ast::ast::{Expression, ObjectLiteralProperty, Statement};
use crate::src::ast::variables::Variable;
use crate::src::base::vector::{
    Vector_const_Expression_ptr, Vector_const_ObjectLiteralProperty_ptr, Vector_const_PreparseDataBuilder_ptr,
    Vector_const_Statement_ptr,
};
use crate::src::copies::lib::__utility::pair::pair_VariableProxy_ptr_i32;
use crate::src::copies::lib::__vector::vector::{vector_pair_VariableProxy_ptr_i32, vector_void_ptr};
use crate::src::parsing::preparse_data::PreparseDataBuilder;

// ScopedList is a scope-lifetime list with a std::vector backing that can be
// reused between ScopedLists. Note that a ScopedList in an outer scope cannot
// add any entries if there is a ScopedList with the same backing in an inner
// scope.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ScopedList_pair_VariableProxy_ptr_i32 {
    pub buffer_: *mut vector_pair_VariableProxy_ptr_i32,
    pub start_: usize,
    pub end_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ScopedList_Expression_ptr_void_ptr {
    pub buffer_: *mut vector_void_ptr,
    pub start_: usize,
    pub end_: usize,
}

impl rt::Destroy for ScopedList_Expression_ptr_void_ptr {
    #[inline(always)]
    unsafe fn destroy(this: *mut ScopedList_Expression_ptr_void_ptr) { ScopedList_Expression_ptr_void_ptr::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ScopedList_6af2 {
    pub buffer_: *mut vector_void_ptr,
    pub start_: usize,
    pub end_: usize,
}

impl rt::Destroy for ScopedList_6af2 {
    #[inline(always)]
    unsafe fn destroy(this: *mut ScopedList_6af2) { ScopedList_6af2::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ScopedList_PreparseDataBuilder_ptr_void_ptr {
    pub buffer_: *mut vector_void_ptr,
    pub start_: usize,
    pub end_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ScopedList_Statement_ptr_void_ptr {
    pub buffer_: *mut vector_void_ptr,
    pub start_: usize,
    pub end_: usize,
}

impl rt::Destroy for ScopedList_Statement_ptr_void_ptr {
    #[inline(always)]
    unsafe fn destroy(this: *mut ScopedList_Statement_ptr_void_ptr) { ScopedList_Statement_ptr_void_ptr::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ScopedList_Variable_ptr_void_ptr {
    pub buffer_: *mut vector_void_ptr,
    pub start_: usize,
    pub end_: usize,
}

impl rt::Destroy for ScopedList_Variable_ptr_void_ptr {
    #[inline(always)]
    unsafe fn destroy(this: *mut ScopedList_Variable_ptr_void_ptr) { ScopedList_Variable_ptr_void_ptr::dtor(this) }
}

impl ScopedList_pair_VariableProxy_ptr_i32 {
    #[inline]
    pub unsafe fn new(buffer: *mut vector_pair_VariableProxy_ptr_i32) -> Self {
        Self {
            buffer_: buffer,
            start_: vector_pair_VariableProxy_ptr_i32::size(buffer),
            end_: vector_pair_VariableProxy_ptr_i32::size(buffer),
        }
    }
}

impl ScopedList_Expression_ptr_void_ptr {
    #[inline]
    pub unsafe fn new(buffer: *mut vector_void_ptr) -> Self {
        Self { buffer_: buffer, start_: vector_void_ptr::size(buffer), end_: vector_void_ptr::size(buffer) }
    }
}

impl ScopedList_6af2 {
    #[inline]
    pub unsafe fn new(buffer: *mut vector_void_ptr) -> Self {
        Self { buffer_: buffer, start_: vector_void_ptr::size(buffer), end_: vector_void_ptr::size(buffer) }
    }
}

impl ScopedList_PreparseDataBuilder_ptr_void_ptr {
    #[inline]
    pub unsafe fn new(buffer: *mut vector_void_ptr) -> Self {
        Self { buffer_: buffer, start_: vector_void_ptr::size(buffer), end_: vector_void_ptr::size(buffer) }
    }
}

impl ScopedList_Statement_ptr_void_ptr {
    #[inline]
    pub unsafe fn new(buffer: *mut vector_void_ptr) -> Self {
        Self { buffer_: buffer, start_: vector_void_ptr::size(buffer), end_: vector_void_ptr::size(buffer) }
    }
}

impl ScopedList_Variable_ptr_void_ptr {
    #[inline]
    pub unsafe fn new(buffer: *mut vector_void_ptr) -> Self {
        Self { buffer_: buffer, start_: vector_void_ptr::size(buffer), end_: vector_void_ptr::size(buffer) }
    }
}

impl ScopedList_pair_VariableProxy_ptr_i32 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::Rewind(this, 0); }
}

impl ScopedList_Expression_ptr_void_ptr {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::Rewind(this, 0); }
}

impl ScopedList_6af2 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::Rewind(this, 0); }
}

impl ScopedList_Statement_ptr_void_ptr {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::Rewind(this, 0); }
}

impl ScopedList_Variable_ptr_void_ptr {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::Rewind(this, 0); }
}

impl ScopedList_pair_VariableProxy_ptr_i32 {
    #[inline]
    pub unsafe fn Rewind(this: *mut Self, length: i32) {
        (*this).end_ = (*this).start_.wrapping_add(length as usize);
        vector_pair_VariableProxy_ptr_i32::resize((*this).buffer_, (*this).end_);
    }
}

impl ScopedList_Expression_ptr_void_ptr {
    #[inline]
    pub unsafe fn Rewind(this: *mut Self, length: i32) {
        (*this).end_ = (*this).start_.wrapping_add(length as usize);
        vector_void_ptr::resize((*this).buffer_, (*this).end_);
    }
}

impl ScopedList_6af2 {
    #[inline]
    pub unsafe fn Rewind(this: *mut Self, length: i32) {
        (*this).end_ = (*this).start_.wrapping_add(length as usize);
        vector_void_ptr::resize((*this).buffer_, (*this).end_);
    }
}

impl ScopedList_PreparseDataBuilder_ptr_void_ptr {
    #[inline]
    pub unsafe fn Rewind(this: *mut Self, length: i32) {
        (*this).end_ = (*this).start_.wrapping_add(length as usize);
        vector_void_ptr::resize((*this).buffer_, (*this).end_);
    }
}

impl ScopedList_Statement_ptr_void_ptr {
    #[inline]
    pub unsafe fn Rewind(this: *mut Self, length: i32) {
        (*this).end_ = (*this).start_.wrapping_add(length as usize);
        vector_void_ptr::resize((*this).buffer_, (*this).end_);
    }
}

impl ScopedList_Variable_ptr_void_ptr {
    #[inline]
    pub unsafe fn Rewind(this: *mut Self, length: i32) {
        (*this).end_ = (*this).start_.wrapping_add(length as usize);
        vector_void_ptr::resize((*this).buffer_, (*this).end_);
    }
}

impl ScopedList_pair_VariableProxy_ptr_i32 {
    #[inline]
    pub unsafe fn MergeInto(this: *mut Self, parent: *mut Self) {
        (*parent).end_ = (*this).end_;
        (*this).start_ = (*this).end_;
    }
}

impl ScopedList_Statement_ptr_void_ptr {
    #[inline]
    pub unsafe fn MergeInto(this: *mut Self, parent: *mut Self) {
        (*parent).end_ = (*this).end_;
        (*this).start_ = (*this).end_;
    }
}

impl ScopedList_pair_VariableProxy_ptr_i32 {
    #[inline]
    pub unsafe fn length(this: *const Self) -> i32 { (*this).end_.wrapping_sub((*this).start_) as i32 }
}

impl ScopedList_Expression_ptr_void_ptr {
    #[inline]
    pub unsafe fn length(this: *const Self) -> i32 { (*this).end_.wrapping_sub((*this).start_) as i32 }
}

impl ScopedList_6af2 {
    #[inline]
    pub unsafe fn length(this: *const Self) -> i32 { (*this).end_.wrapping_sub((*this).start_) as i32 }
}

impl ScopedList_PreparseDataBuilder_ptr_void_ptr {
    #[inline]
    pub unsafe fn length(this: *const Self) -> i32 { (*this).end_.wrapping_sub((*this).start_) as i32 }
}

impl ScopedList_Statement_ptr_void_ptr {
    #[inline]
    pub unsafe fn length(this: *const Self) -> i32 { (*this).end_.wrapping_sub((*this).start_) as i32 }
}

impl ScopedList_Expression_ptr_void_ptr {
    #[inline]
    pub unsafe fn at(this: *const Self, i: i32) -> *const *mut Expression {
        let index: usize = (*this).start_.wrapping_add(i as usize);
        vector_void_ptr::op_index((*this).buffer_, index) as *const *mut Expression
    }
}

impl ScopedList_pair_VariableProxy_ptr_i32 {
    #[inline]
    pub unsafe fn at(this: *mut Self, i: i32) -> *mut pair_VariableProxy_ptr_i32 {
        let index: usize = (*this).start_.wrapping_add(i as usize);
        vector_pair_VariableProxy_ptr_i32::op_index((*this).buffer_, index)
    }
}

impl ScopedList_Statement_ptr_void_ptr {
    #[inline]
    pub unsafe fn at(this: *mut Self, i: i32) -> *mut *mut Statement {
        let index: usize = (*this).start_.wrapping_add(i as usize);
        vector_void_ptr::op_index((*this).buffer_, index) as *mut *mut Statement
    }
}

impl ScopedList_Variable_ptr_void_ptr {
    #[inline]
    pub unsafe fn at(this: *mut Self, i: i32) -> *mut *mut Variable {
        let index: usize = (*this).start_.wrapping_add(i as usize);
        vector_void_ptr::op_index((*this).buffer_, index) as *mut *mut Variable
    }
}

impl ScopedList_Expression_ptr_void_ptr {
    #[inline]
    pub unsafe fn ToConstVector(this: *const Self) -> Vector_const_Expression_ptr {
        let data = vector_void_ptr::data((*this).buffer_).add((*this).start_) as *mut *mut Expression;
        Vector_const_Expression_ptr::new(data, Self::length(this) as usize)
    }
}

impl ScopedList_6af2 {
    #[inline]
    pub unsafe fn ToConstVector(this: *const Self) -> Vector_const_ObjectLiteralProperty_ptr {
        let data = vector_void_ptr::data((*this).buffer_).add((*this).start_) as *mut *mut ObjectLiteralProperty;
        Vector_const_ObjectLiteralProperty_ptr::new(data, Self::length(this) as usize)
    }
}

impl ScopedList_PreparseDataBuilder_ptr_void_ptr {
    #[inline]
    pub unsafe fn ToConstVector(this: *const Self) -> Vector_const_PreparseDataBuilder_ptr {
        let data = vector_void_ptr::data((*this).buffer_).add((*this).start_) as *mut *mut PreparseDataBuilder;
        Vector_const_PreparseDataBuilder_ptr::new(data, Self::length(this) as usize)
    }
}

impl ScopedList_Statement_ptr_void_ptr {
    #[inline]
    pub unsafe fn ToConstVector(this: *const Self) -> Vector_const_Statement_ptr {
        let data = vector_void_ptr::data((*this).buffer_).add((*this).start_) as *mut *mut Statement;
        Vector_const_Statement_ptr::new(data, Self::length(this) as usize)
    }
}

impl ScopedList_pair_VariableProxy_ptr_i32 {
    #[inline]
    pub unsafe fn Add(this: *mut Self, value: *const pair_VariableProxy_ptr_i32) {
        vector_pair_VariableProxy_ptr_i32::push_back((*this).buffer_, value);
        (*this).end_ = (*this).end_.wrapping_add(1);
    }
}

impl ScopedList_Expression_ptr_void_ptr {
    #[inline]
    pub unsafe fn Add(this: *mut Self, value: *mut Expression) {
        vector_void_ptr::__Cr_push_back_void_ptr_ref_08a49((*this).buffer_, &mut (value as *mut rt::c_void));
        (*this).end_ = (*this).end_.wrapping_add(1);
    }
}

impl ScopedList_6af2 {
    #[inline]
    pub unsafe fn Add(this: *mut Self, value: *mut ObjectLiteralProperty) {
        vector_void_ptr::__Cr_push_back_void_ptr_ref_08a49((*this).buffer_, &mut (value as *mut rt::c_void));
        (*this).end_ = (*this).end_.wrapping_add(1);
    }
}

impl ScopedList_PreparseDataBuilder_ptr_void_ptr {
    #[inline]
    pub unsafe fn Add(this: *mut Self, value: *mut PreparseDataBuilder) {
        vector_void_ptr::__Cr_push_back_void_ptr_ref_08a49((*this).buffer_, &mut (value as *mut rt::c_void));
        (*this).end_ = (*this).end_.wrapping_add(1);
    }
}

impl ScopedList_Statement_ptr_void_ptr {
    #[inline]
    pub unsafe fn Add(this: *mut Self, value: *mut Statement) {
        vector_void_ptr::__Cr_push_back_void_ptr_ref_08a49((*this).buffer_, &mut (value as *mut rt::c_void));
        (*this).end_ = (*this).end_.wrapping_add(1);
    }
}

impl ScopedList_Variable_ptr_void_ptr {
    #[inline]
    pub unsafe fn Add(this: *mut Self, value: *mut Variable) {
        vector_void_ptr::__Cr_push_back_void_ptr_ref_08a49((*this).buffer_, &mut (value as *mut rt::c_void));
        (*this).end_ = (*this).end_.wrapping_add(1);
    }
}

impl ScopedList_pair_VariableProxy_ptr_i32 {
    #[inline]
    pub unsafe fn DropLast(this: *mut Self) {
        vector_pair_VariableProxy_ptr_i32::pop_back((*this).buffer_);
        (*this).end_ = (*this).end_.wrapping_sub(1);
    }
}

impl ScopedList_Expression_ptr_void_ptr {
    #[inline]
    pub unsafe fn AddAll(this: *mut Self, list: Vector_const_Expression_ptr) {
        vector_void_ptr::reserve(
            (*this).buffer_,
            vector_void_ptr::size((*this).buffer_).wrapping_add(list.length() as usize),
        );
        let mut i: i32 = 0;
        while i < list.length() {
            vector_void_ptr::__Cr_push_back_void_ptr_ref_08a49(
                (*this).buffer_,
                &mut (*list.at(i as usize) as *mut rt::c_void),
            );
            i = i.wrapping_add(1);
        }
        (*this).end_ = (*this).end_.wrapping_add(list.length() as usize);
    }
}

impl ScopedList_pair_VariableProxy_ptr_i32 {
    #[inline]
    pub unsafe fn begin(this: *mut Self) -> *mut pair_VariableProxy_ptr_i32 {
        vector_pair_VariableProxy_ptr_i32::data((*this).buffer_).add((*this).start_)
    }

    #[inline]
    pub unsafe fn end(this: *mut Self) -> *mut pair_VariableProxy_ptr_i32 {
        vector_pair_VariableProxy_ptr_i32::data((*this).buffer_).add((*this).end_)
    }
}
