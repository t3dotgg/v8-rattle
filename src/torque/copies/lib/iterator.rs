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
use crate::lib::iterator::{__wrap_iter, back_insert_iterator, reverse_iterator, sub_wrap_iter_ptr_ptr};
use crate::lib::map::MapIteratorSymbol;
use crate::lib::memory::allocator;
use crate::lib::optional::optional;
use crate::lib::string::string;
use crate::lib::tree::TreeNodeSymbolString;
use crate::lib::vector::{VectorTypePtr, vector};
use crate::src::torque::ast::ClassFieldExpression;
use crate::src::torque::declarable::Method;
use crate::src::torque::earley_parser::Symbol;
use crate::src::torque::types::Type;

impl back_insert_iterator<vector<ClassFieldExpression, allocator<ClassFieldExpression>>> {
    #[inline]
    pub unsafe fn assign_copy_class_field_expression(
        this: *mut Self,
        __value: *const ClassFieldExpression,
    ) -> *mut Self {
        vector::<ClassFieldExpression, allocator<ClassFieldExpression>>::push_back_copy_9((*this).container, __value);
        this
    }
}

impl back_insert_iterator<vector<*mut Method, allocator<*mut Method>>> {
    #[inline]
    pub unsafe fn assign_copy_method(this: *mut Self, __value: *mut Method) -> *mut Self {
        vector::<*mut Method, allocator<*mut Method>>::push_back_copy_5((*this).container, __value);
        this
    }
}

impl back_insert_iterator<VectorTypePtr> {
    #[inline]
    pub unsafe fn assign_type(this: *mut Self, __value: optional<*const Type>) -> *mut Self {
        VectorTypePtr::push_back_move_7((*this).container, __value);
        this
    }
}

impl back_insert_iterator<vector<string, allocator<string>>> {
    #[inline]
    pub unsafe fn assign_string(this: *mut Self, __value: *mut string) -> *mut Self {
        vector::<string, allocator<string>>::push_back_move_5((*this).container, __value);
        this
    }
}

impl reverse_iterator<__wrap_iter<*mut string>> {
    #[inline]
    pub unsafe fn add(self, __n: isize) -> Self { Self::new(self.current.sub(__n)) }

    #[inline]
    pub unsafe fn add_assign(this: *mut Self, __n: isize) -> *mut Self {
        __wrap_iter::<*mut string>::sub_assign(&raw mut (*this).current, __n);
        this
    }
}

#[inline]
pub unsafe fn ne(__x: reverse_iterator<MapIteratorSymbol>, __y: reverse_iterator<MapIteratorSymbol>) -> bool {
    map::ne::<string, Symbol, TreeNodeSymbolString>(__x.base(), __y.base())
}

#[inline]
pub unsafe fn sub(
    __x: reverse_iterator<__wrap_iter<*mut string>>,
    __y: reverse_iterator<__wrap_iter<*mut string>>,
) -> isize {
    sub_wrap_iter_ptr_ptr::<string>(__y.base(), __x.base())
}

impl __wrap_iter<*mut string> {
    #[inline]
    pub unsafe fn sub_assign(this: *mut Self, __n: isize) -> *mut Self {
        Self::add_assign(this, __n.wrapping_neg());
        this
    }
}
