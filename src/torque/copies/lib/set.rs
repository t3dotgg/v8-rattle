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
use crate::lib::set::{SetCppInclude, SetItem, SetSourceId, SetStringString, SetTorqueMacro, SetType};
use crate::lib::string::basic_string;
use crate::lib::tree::{
    TreeConstIteratorCppInclude, TreeConstIteratorSourceId, TreeConstIteratorStringBasicString, TreeConstIteratorType,
    TreeCppInclude, TreeI8CharTraitsString, TreeIteratorCppInclude, TreeIteratorI8CharTraits, TreeIteratorSourceId,
    TreeNodeI8CharTraitsString, TreeSourceIdSourceId, TreeTypeLess, ne_tree_const_iterator,
};
use crate::lib::utility::pair;
use crate::src::torque::global_context::CppInclude;
use crate::src::torque::source_positions::SourceId;
use crate::src::torque::types::{Type, TypeLess};

impl SetType {
    #[inline]
    pub unsafe fn construct_with_il_type_less(this: *mut Self, __il: initializer_list<*const Type>, __comp: TypeLess) {
        TreeTypeLess::construct(&raw mut (*this).__tree, __comp);

        Self::insert_with_last_type(this, __il.begin(), __il.end());
    }

    #[inline]
    pub unsafe fn insert_with_last_type(this: *mut Self, __first: *const *const Type, __last: *const *const Type) {
        TreeTypeLess::__insert_range_unique_type(&raw mut (*this).__tree, __first, __last);
    }

    #[inline]
    pub unsafe fn erase_type(this: *mut Self, __p: TreeConstIteratorType) -> TreeConstIteratorType {
        TreeConstIteratorType::from___tree_iterator(TreeTypeLess::erase_type(&raw mut (*this).__tree, __p))
    }
}

impl SetStringString {
    #[inline]
    pub unsafe fn construct_with_il_string(
        this: *mut Self,
        __il: initializer_list<basic_string<i8>>,
        __comp: less<basic_string<i8>>,
    ) {
        TreeI8CharTraitsString::construct(&raw mut (*this).__tree, __comp);

        Self::insert_with_last_string(this, __il.begin(), __il.end());
    }

    #[inline]
    pub unsafe fn insert_string(
        this: *mut Self,
        __v: *const basic_string<i8>,
    ) -> pair<TreeConstIteratorStringBasicString, bool> {
        pair::<TreeConstIteratorStringBasicString, bool>::from_pair_move::<TreeIteratorI8CharTraits>(
            TreeI8CharTraitsString::__emplace_unique_string_string(&raw mut (*this).__tree, __v),
        )
    }

    #[inline]
    pub unsafe fn insert_with_last_string(
        this: *mut Self,
        __first: *const basic_string<i8>,
        __last: *const basic_string<i8>,
    ) {
        TreeI8CharTraitsString::__insert_range_unique_string_ptr(&raw mut (*this).__tree, __first, __last);
    }

    #[inline]
    pub unsafe fn insert_move_string(
        this: *mut Self,
        __v: *mut basic_string<i8>,
    ) -> pair<TreeConstIteratorStringBasicString, bool> {
        pair::<TreeConstIteratorStringBasicString, bool>::from_pair_move::<TreeIteratorI8CharTraits>(
            TreeI8CharTraitsString::__emplace_unique_string_basic_string(&raw mut (*this).__tree, __v),
        )
    }

    #[inline]
    pub unsafe fn find_const_string(
        this: *const Self,
        __k: *const basic_string<i8>,
    ) -> TreeConstIteratorStringBasicString {
        TreeI8CharTraitsString::find_const_string_basic_string(&raw const (*this).__tree, __k)
    }

    #[inline]
    pub unsafe fn contains_string(this: *const Self, __k: *const basic_string<i8>) -> bool {
        ne_tree_const_iterator::<basic_string<i8>, TreeNodeI8CharTraitsString>(
            Self::find_const_string(this, __k),
            Self::end_const(this),
        )
    }
}

impl SetSourceId {
    #[inline]
    pub unsafe fn insert_source_id(this: *mut Self, __v: *const SourceId) -> pair<TreeConstIteratorSourceId, bool> {
        pair::<TreeConstIteratorSourceId, bool>::from_pair_move::<TreeIteratorSourceId>(
            TreeSourceIdSourceId::__emplace_unique_source_id_source_id(&raw mut (*this).__tree, __v),
        )
    }

    #[inline]
    pub unsafe fn insert_move_source_id(this: *mut Self, __v: *mut SourceId) -> pair<TreeConstIteratorSourceId, bool> {
        pair::<TreeConstIteratorSourceId, bool>::from_pair_move::<TreeIteratorSourceId>(
            TreeSourceIdSourceId::__emplace_unique_source_id_source_id_move(&raw mut (*this).__tree, __v),
        )
    }

    #[inline]
    pub unsafe fn count_source_id(this: *const Self, __k: *const SourceId) -> usize {
        TreeSourceIdSourceId::__count_unique_source_id(&raw const (*this).__tree, __k)
    }
}

impl SetCppInclude {
    #[inline]
    pub unsafe fn insert_move_cpp_include(
        this: *mut Self,
        __v: *mut CppInclude,
    ) -> pair<TreeConstIteratorCppInclude, bool> {
        pair::<TreeConstIteratorCppInclude, bool>::from_pair_move::<TreeIteratorCppInclude>(
            TreeCppInclude::__emplace_unique_cpp_include(&raw mut (*this).__tree, __v),
        )
    }
}

impl rt::Destroy for SetItem {
    #[inline(always)]
    unsafe fn destroy(this: *mut SetItem) { SetItem::destroy_4(this) }
}

impl rt::Destroy for SetType {
    #[inline(always)]
    unsafe fn destroy(this: *mut SetType) { SetType::destroy_4(this) }
}

impl rt::Destroy for SetTorqueMacro {
    #[inline(always)]
    unsafe fn destroy(this: *mut SetTorqueMacro) { SetTorqueMacro::destroy_4(this) }
}

impl rt::Destroy for SetCppInclude {
    #[inline(always)]
    unsafe fn destroy(this: *mut SetCppInclude) { SetCppInclude::destroy_6(this) }
}

impl rt::Destroy for SetSourceId {
    #[inline(always)]
    unsafe fn destroy(this: *mut SetSourceId) { SetSourceId::destroy_7(this) }
}
