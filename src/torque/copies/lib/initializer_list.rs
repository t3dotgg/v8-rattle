// -*- C++ -*-
//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/initializer_list

use crate::lib::__utility::pair::{pair_const_string_string, pair_string_string};
use crate::src::torque::ast::{Declaration, Expression, Statement, TypeExpression};
use crate::src::torque::copies::lib::map::JsonObject;
use crate::src::torque::cpp_builder::TemplateParameter;
use crate::src::torque::earley_parser::{Rule, Symbol};
use crate::src::torque::source_positions::SourceId;
use crate::src::torque::types::{Type, TypeChecker, VisitResult};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct initializer_list_const_JsonObject_ptr {
    pub __begin_: *const *const JsonObject,
    pub __size_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct initializer_list_const_Type_ptr {
    pub __begin_: *const *const Type,
    pub __size_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct initializer_list_pair_const_string_string {
    pub __begin_: *const pair_const_string_string,
    pub __size_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct initializer_list_pair_string_string {
    pub __begin_: *const pair_string_string,
    pub __size_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct initializer_list_Declaration_ptr {
    pub __begin_: *const *mut Declaration,
    pub __size_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct initializer_list_Expression_ptr {
    pub __begin_: *const *mut Expression,
    pub __size_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct initializer_list_Rule {
    pub __begin_: *const Rule,
    pub __size_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct initializer_list_SourceId {
    pub __begin_: *const SourceId,
    pub __size_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct initializer_list_Statement_ptr {
    pub __begin_: *const *mut Statement,
    pub __size_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct initializer_list_Symbol_ptr {
    pub __begin_: *const *mut Symbol,
    pub __size_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct initializer_list_TypeChecker {
    pub __begin_: *const TypeChecker,
    pub __size_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct initializer_list_TypeExpression_ptr {
    pub __begin_: *const *mut TypeExpression,
    pub __size_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct initializer_list_VisitResult {
    pub __begin_: *const VisitResult,
    pub __size_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct initializer_list_TemplateParameter {
    pub __begin_: *const TemplateParameter,
    pub __size_: usize,
}

impl initializer_list_Rule {
    #[inline]
    pub unsafe fn new() -> Self { Self { __begin_: std::ptr::null::<Rule>(), __size_: 0 } }
}

impl initializer_list_SourceId {
    #[inline]
    pub unsafe fn new() -> Self { Self { __begin_: std::ptr::null::<SourceId>(), __size_: 0 } }
}

impl initializer_list_const_JsonObject_ptr {
    #[inline]
    pub unsafe fn size(self) -> usize { self.__size_ }
}

impl initializer_list_const_Type_ptr {
    #[inline]
    pub unsafe fn size(self) -> usize { self.__size_ }
}

impl initializer_list_pair_string_string {
    #[inline]
    pub unsafe fn size(self) -> usize { self.__size_ }
}

impl initializer_list_Declaration_ptr {
    #[inline]
    pub unsafe fn size(self) -> usize { self.__size_ }
}

impl initializer_list_Expression_ptr {
    #[inline]
    pub unsafe fn size(self) -> usize { self.__size_ }
}

impl initializer_list_Statement_ptr {
    #[inline]
    pub unsafe fn size(self) -> usize { self.__size_ }
}

impl initializer_list_Symbol_ptr {
    #[inline]
    pub unsafe fn size(self) -> usize { self.__size_ }
}

impl initializer_list_TypeChecker {
    #[inline]
    pub unsafe fn size(self) -> usize { self.__size_ }
}

impl initializer_list_TypeExpression_ptr {
    #[inline]
    pub unsafe fn size(self) -> usize { self.__size_ }
}

impl initializer_list_VisitResult {
    #[inline]
    pub unsafe fn size(self) -> usize { self.__size_ }
}

impl initializer_list_TemplateParameter {
    #[inline]
    pub unsafe fn size(self) -> usize { self.__size_ }
}

impl initializer_list_const_JsonObject_ptr {
    #[inline]
    pub unsafe fn begin(self) -> *const *const JsonObject { self.__begin_ }
}

impl initializer_list_const_Type_ptr {
    #[inline]
    pub unsafe fn begin(self) -> *const *const Type { self.__begin_ }
}

impl initializer_list_pair_const_string_string {
    #[inline]
    pub unsafe fn begin(self) -> *const pair_const_string_string { self.__begin_ }
}

impl initializer_list_pair_string_string {
    #[inline]
    pub unsafe fn begin(self) -> *const pair_string_string { self.__begin_ }
}

impl initializer_list_Declaration_ptr {
    #[inline]
    pub unsafe fn begin(self) -> *const *mut Declaration { self.__begin_ }
}

impl initializer_list_Expression_ptr {
    #[inline]
    pub unsafe fn begin(self) -> *const *mut Expression { self.__begin_ }
}

impl initializer_list_Rule {
    #[inline]
    pub unsafe fn begin(self) -> *const Rule { self.__begin_ }
}

impl initializer_list_SourceId {
    #[inline]
    pub unsafe fn begin(self) -> *const SourceId { self.__begin_ }
}

impl initializer_list_Statement_ptr {
    #[inline]
    pub unsafe fn begin(self) -> *const *mut Statement { self.__begin_ }
}

impl initializer_list_Symbol_ptr {
    #[inline]
    pub unsafe fn begin(self) -> *const *mut Symbol { self.__begin_ }
}

impl initializer_list_TypeChecker {
    #[inline]
    pub unsafe fn begin(self) -> *const TypeChecker { self.__begin_ }
}

impl initializer_list_TypeExpression_ptr {
    #[inline]
    pub unsafe fn begin(self) -> *const *mut TypeExpression { self.__begin_ }
}

impl initializer_list_VisitResult {
    #[inline]
    pub unsafe fn begin(self) -> *const VisitResult { self.__begin_ }
}

impl initializer_list_TemplateParameter {
    #[inline]
    pub unsafe fn begin(self) -> *const TemplateParameter { self.__begin_ }
}

impl initializer_list_const_JsonObject_ptr {
    #[inline]
    pub unsafe fn end(self) -> *const *const JsonObject { self.__begin_.add(self.__size_) }
}

impl initializer_list_const_Type_ptr {
    #[inline]
    pub unsafe fn end(self) -> *const *const Type { self.__begin_.add(self.__size_) }
}

impl initializer_list_pair_const_string_string {
    #[inline]
    pub unsafe fn end(self) -> *const pair_const_string_string { self.__begin_.add(self.__size_) }
}

impl initializer_list_pair_string_string {
    #[inline]
    pub unsafe fn end(self) -> *const pair_string_string { self.__begin_.add(self.__size_) }
}

impl initializer_list_Declaration_ptr {
    #[inline]
    pub unsafe fn end(self) -> *const *mut Declaration { self.__begin_.add(self.__size_) }
}

impl initializer_list_Expression_ptr {
    #[inline]
    pub unsafe fn end(self) -> *const *mut Expression { self.__begin_.add(self.__size_) }
}

impl initializer_list_Rule {
    #[inline]
    pub unsafe fn end(self) -> *const Rule { self.__begin_.add(self.__size_) }
}

impl initializer_list_SourceId {
    #[inline]
    pub unsafe fn end(self) -> *const SourceId { self.__begin_.add(self.__size_) }
}

impl initializer_list_Statement_ptr {
    #[inline]
    pub unsafe fn end(self) -> *const *mut Statement { self.__begin_.add(self.__size_) }
}

impl initializer_list_Symbol_ptr {
    #[inline]
    pub unsafe fn end(self) -> *const *mut Symbol { self.__begin_.add(self.__size_) }
}

impl initializer_list_TypeChecker {
    #[inline]
    pub unsafe fn end(self) -> *const TypeChecker { self.__begin_.add(self.__size_) }
}

impl initializer_list_TypeExpression_ptr {
    #[inline]
    pub unsafe fn end(self) -> *const *mut TypeExpression { self.__begin_.add(self.__size_) }
}

impl initializer_list_VisitResult {
    #[inline]
    pub unsafe fn end(self) -> *const VisitResult { self.__begin_.add(self.__size_) }
}

impl initializer_list_TemplateParameter {
    #[inline]
    pub unsafe fn end(self) -> *const TemplateParameter { self.__begin_.add(self.__size_) }
}
