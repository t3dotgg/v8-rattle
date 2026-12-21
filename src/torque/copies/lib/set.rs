// -*- C++ -*-
//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/set

use crate::lib::set::{SetCppInclude, SetItem, SetSourceId, SetStringString, SetTorqueMacro, SetType};
use crate::lib::string::string;
use crate::lib::tree::{__tree_const_iterator, __tree_iterator, __tree_node, ne_tree_const_iterator};
use crate::lib::utility::{PairCppIncludeTreeConstIterator, PairStringTreeConstIterator};
use crate::src::torque::global_context::CppInclude;
use crate::src::torque::source_positions::SourceId;
use crate::src::torque::types::Type;
use rt::{Place as _, Ptr, Text as _};

impl SetType {
    #[inline]
    pub unsafe fn construct_copy(&self, __s: Ptr<Self>) { self.__tree.construct_copy_3(__s.__tree.p()); }

    #[inline]
    pub unsafe fn erase_type(
        &self,
        __p: __tree_const_iterator<Ptr<Type>, Ptr<__tree_node<Ptr<Type>, Ptr<Type>>>>,
    ) -> __tree_const_iterator<Ptr<Type>, Ptr<__tree_node<Ptr<Type>, Ptr<Type>>>> {
        __tree_const_iterator::from___tree_iterator(self.__tree.erase_type(__p))
    }
}

impl SetStringString {
    #[inline]
    pub unsafe fn insert_copy_string(&self, __v: Ptr<string>) -> PairStringTreeConstIterator {
        PairStringTreeConstIterator::from_pair::<__tree_iterator<string, Ptr<__tree_node<string, string>>>>(
            self.__tree.__emplace_unique_string::<Ptr<string>>(__v),
        )
    }

    #[inline]
    pub unsafe fn insert_string(&self, __v: Ptr<string>) -> PairStringTreeConstIterator {
        PairStringTreeConstIterator::from_pair::<__tree_iterator<string, Ptr<__tree_node<string, string>>>>(
            self.__tree.__emplace_unique_string::<string>(__v),
        )
    }

    #[inline]
    pub unsafe fn find_string(
        &self,
        __k: Ptr<string>,
    ) -> __tree_const_iterator<string, Ptr<__tree_node<string, string>>> {
        self.__tree.find_string(__k)
    }

    #[inline]
    pub unsafe fn contains_string(&self, __k: Ptr<string>) -> bool {
        ne_tree_const_iterator::<string, __tree_node<string, string>>(self.find_string(__k), self.end())
    }
}

impl SetCppInclude {
    #[inline]
    pub unsafe fn insert_cpp_include(&self, __v: Ptr<CppInclude>) -> PairCppIncludeTreeConstIterator {
        PairCppIncludeTreeConstIterator::from_pair::<
            __tree_iterator<CppInclude, Ptr<__tree_node<CppInclude, CppInclude>>>,
        >(self.__tree.__emplace_unique_cpp_include(__v))
    }
}

impl SetSourceId {
    #[inline]
    pub unsafe fn count_source_id(&self, __k: Ptr<SourceId>) -> usize { self.__tree.__count_unique_source_id(__k) }
}

impl rt::Destroy for SetItem {
    #[inline(always)]
    unsafe fn destroy(this: *mut SetItem) { SetItem::destroy_5(&*this) }
}

impl rt::Destroy for SetType {
    #[inline(always)]
    unsafe fn destroy(this: *mut SetType) { SetType::destroy_5(&*this) }
}

impl rt::Destroy for SetTorqueMacro {
    #[inline(always)]
    unsafe fn destroy(this: *mut SetTorqueMacro) { SetTorqueMacro::destroy_5(&*this) }
}

impl rt::Destroy for SetCppInclude {
    #[inline(always)]
    unsafe fn destroy(this: *mut SetCppInclude) { SetCppInclude::destroy_4(&*this) }
}

impl rt::Destroy for SetSourceId {
    #[inline(always)]
    unsafe fn destroy(this: *mut SetSourceId) { SetSourceId::destroy_6(&*this) }
}
