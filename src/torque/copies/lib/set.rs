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

use crate::lib::functional::less;
use crate::lib::initializer_list::initializer_list;
use crate::lib::memory::allocator;
use crate::lib::set::{SetCppInclude, SetItem, SetSourceId, SetStringString, SetTorqueMacro, SetType};
use crate::lib::string::string;
use crate::lib::tree::{
    TreeCppInclude, TreeI8CharTraitsString, TreeSourceIdSourceId, __tree, __tree_const_iterator, __tree_iterator,
    __tree_node, ne_tree_const_iterator,
};
use crate::lib::utility::{PairCppIncludeTreeConstIterator, PairStringTreeConstIterator};
use crate::src::torque::global_context::CppInclude;
use crate::src::torque::source_positions::SourceId;
use crate::src::torque::types::{Type, TypeLess};

impl SetType {
    #[inline]
    pub unsafe fn construct_copy_type(this: *mut Self, __s: *const Self) {
        __tree::construct_copy_3(&raw mut (*this).__tree, &raw const (*__s).__tree);
    }

    #[inline]
    pub unsafe fn construct_with_il(this: *mut Self, __il: initializer_list<*const Type>, __comp: TypeLess) {
        __tree::construct(&raw mut (*this).__tree, __comp);

        Self::insert_copy_with_last_type(this, __il.begin(), __il.end());
    }

    #[inline]
    pub unsafe fn insert_copy_with_last_type(this: *mut Self, __first: *const *const Type, __last: *const *const Type) {
        __tree::<*const Type, TypeLess, allocator<*const Type>>::__insert_range_unique_type(
            &raw mut (*this).__tree,
            __first,
            __last,
        );
    }

    #[inline]
    pub unsafe fn erase_type(
        this: *mut Self,
        __p: __tree_const_iterator<*const Type, *mut __tree_node<*const Type, *const Type>>,
    ) -> __tree_const_iterator<*const Type, *mut __tree_node<*const Type, *const Type>> {
        __tree_const_iterator::from___tree_iterator(
            __tree::<*const Type, TypeLess, allocator<*const Type>>::erase_type(&raw mut (*this).__tree, __p),
        )
    }
}

impl SetStringString {
    #[inline]
    pub unsafe fn construct_with_il_string(this: *mut Self, __il: initializer_list<string>, __comp: less<string>) {
        TreeI8CharTraitsString::construct(&raw mut (*this).__tree, __comp);

        Self::insert_copy_with_last_string(this, __il.begin(), __il.end());
    }

    #[inline]
    pub unsafe fn insert_copy_string(this: *mut Self, __v: *const string) -> PairStringTreeConstIterator {
        PairStringTreeConstIterator::from_pair::<__tree_iterator<string, *mut __tree_node<string, string>>>(
            TreeI8CharTraitsString::__emplace_unique_6::<*const string, _, ()>(&raw mut (*this).__tree, __v),
        )
    }

    #[inline]
    pub unsafe fn insert_copy_with_last_string(this: *mut Self, __first: *const string, __last: *const string) {
        TreeI8CharTraitsString::__insert_range_unique_string_ptr(&raw mut (*this).__tree, __first, __last);
    }

    #[inline]
    pub unsafe fn insert_string(this: *mut Self, __v: *mut string) -> PairStringTreeConstIterator {
        PairStringTreeConstIterator::from_pair::<__tree_iterator<string, *mut __tree_node<string, string>>>(
            TreeI8CharTraitsString::__emplace_unique_string_basic_string(&raw mut (*this).__tree, __v),
        )
    }

    #[inline]
    pub unsafe fn find_string(
        this: *const Self,
        __k: *const string,
    ) -> __tree_const_iterator<string, *mut __tree_node<string, string>> {
        TreeI8CharTraitsString::find_string_basic_string(&raw const (*this).__tree, __k)
    }

    #[inline]
    pub unsafe fn contains_string(this: *const Self, __k: *const string) -> bool {
        ne_tree_const_iterator::<string, __tree_node<string, string>>(Self::find_string(this, __k), Self::end(this))
    }
}

impl SetCppInclude {
    #[inline]
    pub unsafe fn insert_cpp_include(this: *mut Self, __v: *mut CppInclude) -> PairCppIncludeTreeConstIterator {
        PairCppIncludeTreeConstIterator::from_pair::<
            __tree_iterator<CppInclude, *mut __tree_node<CppInclude, CppInclude>>,
        >(TreeCppInclude::__emplace_unique_cpp_include(&raw mut (*this).__tree, __v))
    }
}

impl SetSourceId {
    #[inline]
    pub unsafe fn count_source_id(this: *const Self, __k: *const SourceId) -> usize {
        TreeSourceIdSourceId::__count_unique_source_id(&raw const (*this).__tree, __k)
    }
}

impl rt::Destroy for SetItem {
    #[inline(always)]
    unsafe fn destroy(this: *mut SetItem) { SetItem::destroy_5(this) }
}

impl rt::Destroy for SetType {
    #[inline(always)]
    unsafe fn destroy(this: *mut SetType) { SetType::destroy_5(this) }
}

impl rt::Destroy for SetTorqueMacro {
    #[inline(always)]
    unsafe fn destroy(this: *mut SetTorqueMacro) { SetTorqueMacro::destroy_5(this) }
}

impl rt::Destroy for SetCppInclude {
    #[inline(always)]
    unsafe fn destroy(this: *mut SetCppInclude) { SetCppInclude::destroy_4(this) }
}

impl rt::Destroy for SetSourceId {
    #[inline(always)]
    unsafe fn destroy(this: *mut SetSourceId) { SetSourceId::destroy_6(this) }
}
