// -*- C++ -*-
//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__iterator/advance.h, third_party/libc++/src/include/__iterator/back_insert_iterator.h, third_party/libc++/src/include/__iterator/reverse_access.h, third_party/libc++/src/include/__iterator/reverse_iterator.h, third_party/libc++/src/include/__iterator/wrap_iter.h

use crate::lib::map;
use crate::lib::iterator::{__wrap_iter, back_insert_iterator, random_access_iterator_tag, reverse_iterator, sub_wrap_iter};
use crate::lib::map::{MapIteratorSymbol, MapSymbolString};
use crate::lib::memory::allocator;
use crate::lib::optional::optional_2;
use crate::lib::string::string;
use crate::lib::tree::TreeNodeSymbolString;
use crate::lib::utility::pair;
use crate::lib::vector::{VectorTypePtr, vector};
use crate::src::torque::ast::ClassFieldExpression;
use crate::src::torque::declarable::Method;
use crate::src::torque::earley_parser::Symbol;
use crate::src::torque::types::Type;
use rt::{Place as _, Ptr, Text as _};

#[inline]
pub unsafe fn __advance(
    __i: Ptr<reverse_iterator<__wrap_iter<Ptr<string>>>>,
    __n: isize,
    p3: random_access_iterator_tag,
) {
    __i.add_assign(__n);
}

impl back_insert_iterator<vector<ClassFieldExpression, allocator<ClassFieldExpression>>> {
    #[inline]
    pub unsafe fn assign_copy_class_field_expression(&self, __value: Ptr<ClassFieldExpression>) -> Ptr<Self> {
        self.container.push_back_copy_6(__value);
        self.p()
    }
}

impl back_insert_iterator<vector<Ptr<Method>, allocator<Ptr<Method>>>> {
    #[inline]
    pub unsafe fn assign_copy_method(&self, __value: Ptr<Method>) -> Ptr<Self> {
        self.container.push_back_copy_4(__value);
        self.p()
    }
}

impl back_insert_iterator<VectorTypePtr> {
    #[inline]
    pub unsafe fn assign_type(&self, __value: optional_2<Ptr<Type>>) -> Ptr<Self> {
        self.container.push_back_move_4(__value);
        self.p()
    }
}

impl back_insert_iterator<vector<string, allocator<string>>> {
    #[inline]
    pub unsafe fn assign_string(&self, __value: Ptr<string>) -> Ptr<Self> {
        self.container.push_back_move_3(__value);
        self.p()
    }
}

#[inline]
pub unsafe fn rbegin(__c: Ptr<MapSymbolString>) -> reverse_iterator<MapIteratorSymbol> {
    // --------
    __c.rbegin_mut()
}

#[inline]
pub unsafe fn rend(__c: Ptr<MapSymbolString>) -> reverse_iterator<MapIteratorSymbol> {
    // --------
    __c.rend()
}

impl reverse_iterator<MapIteratorSymbol> {
    #[inline]
    pub unsafe fn deref(self) -> Ptr<pair<string, Symbol>> {
        let tmp = self.current;
        (*tmp.dec_string()).deref()
    }

    #[inline]
    pub unsafe fn inc(&self) -> Ptr<Self> {
        self.current.dec_string();
        self.p()
    }
}

impl reverse_iterator<__wrap_iter<Ptr<string>>> {
    #[inline]
    pub unsafe fn add(self, __n: isize) -> Self { Self::new(self.current.sub(__n)) }

    #[inline]
    pub unsafe fn add_assign(&self, __n: isize) -> Ptr<Self> {
        self.current.sub_assign(__n);
        self.p()
    }
}

#[inline]
pub unsafe fn ne(__x: reverse_iterator<MapIteratorSymbol>, __y: reverse_iterator<MapIteratorSymbol>) -> bool {
    map::ne::<string, Symbol, TreeNodeSymbolString>(__x.base(), __y.base())
}

#[inline]
pub unsafe fn sub(
    __x: reverse_iterator<__wrap_iter<Ptr<string>>>,
    __y: reverse_iterator<__wrap_iter<Ptr<string>>>,
) -> isize {
    sub_wrap_iter::<string>(__y.base(), __x.base())
}

impl __wrap_iter<Ptr<string>> {
    #[inline]
    pub unsafe fn sub_assign(&self, __n: isize) -> Ptr<Self> {
        self.add_assign(__n.wrapping_neg());
        self.p()
    }
}
