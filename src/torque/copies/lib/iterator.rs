// -*- C++ -*-
//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__iterator/back_insert_iterator.h, third_party/libc++/src/include/__iterator/reverse_iterator.h, third_party/libc++/src/include/__iterator/wrap_iter.h

use crate::lib::map;
use crate::lib::iterator::{
    ReverseIteratorString_2, __wrap_iter, back_insert_iterator, reverse_iterator, sub_wrap_iter_ptr_ptr___wrap_iter,
};
use crate::lib::map::__map_iterator;
use crate::lib::optional::optional;
use crate::lib::string::basic_string;
use crate::lib::tree::{TreeIteratorSymbolString, __tree_node};
use crate::lib::utility::PairStringBasicStringConstSymbol;
use crate::lib::vector::{VectorClassFieldExpression, VectorMethod, VectorStringAllocator, VectorTypePtrOptionalAllocator};
use crate::opaque::ValueTypeSymbolString;
use crate::src::torque::ast::ClassFieldExpression;
use crate::src::torque::declarable::Method;
use crate::src::torque::earley_parser::Symbol;
use crate::src::torque::types::Type;

impl back_insert_iterator<VectorClassFieldExpression> {
    #[inline]
    pub unsafe fn assign_class_field_expression(this: *mut Self, __value: *const ClassFieldExpression) -> *mut Self {
        VectorClassFieldExpression::push_back_8((*this).container, __value);
        this
    }
}

impl back_insert_iterator<VectorMethod> {
    #[inline]
    pub unsafe fn assign_method(this: *mut Self, __value: *mut Method) -> *mut Self {
        VectorMethod::push_back_4((*this).container, __value);
        this
    }
}

impl back_insert_iterator<VectorTypePtrOptionalAllocator> {
    #[inline]
    pub unsafe fn assign_move_type(this: *mut Self, __value: optional<*const Type>) -> *mut Self {
        VectorTypePtrOptionalAllocator::push_back_move_move_5((*this).container, __value);
        this
    }
}

impl back_insert_iterator<VectorStringAllocator> {
    #[inline]
    pub unsafe fn assign_move_string_vector(this: *mut Self, __value: *mut basic_string<i8>) -> *mut Self {
        VectorStringAllocator::push_back_move_move_8((*this).container, __value);
        this
    }
}

impl ReverseIteratorString_2 {
    #[inline]
    pub unsafe fn add(self, __n: isize) -> Self { Self::new(self.current.sub(__n)) }

    #[inline]
    pub unsafe fn add_assign(this: *mut Self, __n: isize) -> *mut Self {
        __wrap_iter::<*mut basic_string<i8>>::sub_assign(&raw mut (*this).current, __n);
        this
    }
}

#[inline]
pub unsafe fn ne(
    __x: reverse_iterator<__map_iterator<TreeIteratorSymbolString>>,
    __y: reverse_iterator<__map_iterator<TreeIteratorSymbolString>>,
) -> bool {
    map::ne::<basic_string<i8>, Symbol, __tree_node<ValueTypeSymbolString, PairStringBasicStringConstSymbol>>(
        __x.base(),
        __y.base(),
    )
}

#[inline]
pub unsafe fn sub(__x: ReverseIteratorString_2, __y: ReverseIteratorString_2) -> isize {
    sub_wrap_iter_ptr_ptr___wrap_iter::<basic_string<i8>>(__y.base(), __x.base())
}

impl __wrap_iter<*mut basic_string<i8>> {
    #[inline]
    pub unsafe fn sub_assign(this: *mut Self, __n: isize) -> *mut Self {
        Self::add_assign(this, __n.wrapping_neg());
        this
    }
}
