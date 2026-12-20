// -*- C++ -*-
//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/map

use crate::experimental::redline::core_::program::Program;
use crate::experimental::redline::core_::selection::SelectorRegistryEntry;
use crate::experimental::redline::engine::fuzzer::SignatureInfo;
use crate::experimental::redline::generators::generator::Generator;
use crate::experimental::redline::mutators::mutator::Mutator;
use crate::experimental::redline::mutators::probing::Hit;
use crate::lib::map::{
    MapConstIteratorStringConst, MapHit, MapI32StringView, MapSelectorRegistryEntry, MapSelectorRegistryEntry_2,
    MapSelectorRegistryEntry_3, MapSignatureInfo, MapStringConst, MapStringMapUsize, MapUsizeString, MapUsizeVector,
    MapValueCompareI8CharTraitsStringConst, __map_iterator,
};
use crate::lib::memory::allocator;
use crate::lib::string::string;
use crate::lib::tree::{
    TreeHit, TreeIteratorSelectorRegistryEntry, TreeIteratorSelectorRegistryEntry_2,
    TreeIteratorSelectorRegistryEntry_3, TreeNodeI32StringView, TreeNodeSignatureInfo, TreeNodeStringConst,
    TreeNodeStringMapUsize, TreeSelectorRegistryEntry, TreeSelectorRegistryEntry_2, TreeSelectorRegistryEntry_3,
    TreeSignatureInfo, TreeStringConst, TreeStringMapUsize, TreeUsizeVector, __tree_iterator, __tree_node,
};
use crate::lib::tuple::{forward_as_tuple, forward_as_tuple_9, forward_as_tuple_move, tuple_1, tuple_1_2};
use crate::lib::utility::{PIECEWISE_CONSTRUCT_STATIC, PairStringBasicStringHit, PairUsizeConstUsize, pair};
use crate::lib::vector::vector;
use crate::opaque::{ValueTypeHit, ValueTypeUsize, __value_type};

impl MapValueCompareI8CharTraitsStringConst {
    #[inline]
    pub unsafe fn assign_move(this: *mut Self, other: *mut Self) -> *mut Self { this }
}

impl MapStringMapUsize {
    #[inline]
    pub unsafe fn destroy_string(this: *mut Self) { TreeStringMapUsize::destroy_string(&raw mut (*this).__tree); }

    pub unsafe fn index_copy_string_map(this: *mut Self, __k: *const string) -> *mut MapUsizeString {
        &raw mut (*__tree_iterator::<__value_type<string, MapUsizeString>, *mut TreeNodeStringMapUsize>::arrow(
            &TreeStringMapUsize::__emplace_unique_string_tuple_string_map(
                &raw mut (*this).__tree,
                PIECEWISE_CONSTRUCT_STATIC.p(),
                &mut forward_as_tuple_9::<*const string, tuple_1<*const string>>(__k),
                &mut forward_as_tuple(),
            )
            .first,
        ))
        .second
    }
}

impl MapHit {
    #[inline]
    pub unsafe fn destroy_hit(this: *mut Self) { TreeHit::destroy_hit(&raw mut (*this).__tree); }

    pub unsafe fn index_copy_hit(this: *mut Self, __k: *const string) -> *mut vector<Hit, allocator<Hit>> {
        &raw mut (*__tree_iterator::<ValueTypeHit, *mut __tree_node<ValueTypeHit, PairStringBasicStringHit>>::arrow(
            &TreeHit::__emplace_unique_string_tuple_hit(
                &raw mut (*this).__tree,
                PIECEWISE_CONSTRUCT_STATIC.p(),
                &mut forward_as_tuple_9::<*const string, tuple_1<*const string>>(__k),
                &mut forward_as_tuple(),
            )
            .first,
        ))
        .second
    }
}

impl MapStringConst {
    #[inline]
    pub unsafe fn begin(this: *const Self) -> MapConstIteratorStringConst {
        MapConstIteratorStringConst::from___value_type(TreeStringConst::begin::<TreeNodeStringConst>(
            &raw const (*this).__tree,
        ))
    }

    pub unsafe fn index(this: *mut Self, __k: *mut string) -> *mut string {
        &raw mut (*__tree_iterator::<__value_type<string, string>, *mut TreeNodeStringConst>::arrow(
            &TreeStringConst::__emplace_unique_string_move(
                &raw mut (*this).__tree,
                PIECEWISE_CONSTRUCT_STATIC.p(),
                &mut forward_as_tuple_move::<*mut string, tuple_1_2<*mut string>, string>(__k),
                &mut forward_as_tuple(),
            )
            .first,
        ))
        .second
    }
}

impl MapSelectorRegistryEntry {
    #[inline]
    pub unsafe fn emplace_selector_registry_entry(
        this: *mut Self,
        __args: *mut string,
        __args_2: *mut SelectorRegistryEntry<Program>,
    ) -> pair<__map_iterator<TreeIteratorSelectorRegistryEntry>, bool> {
        pair::<__map_iterator<TreeIteratorSelectorRegistryEntry>, bool>::from_pair::<TreeIteratorSelectorRegistryEntry>(
            TreeSelectorRegistryEntry::__emplace_unique_selector_registry_entry(
                &raw mut (*this).__tree,
                __args,
                __args_2,
            ),
        )
    }
}

impl MapSelectorRegistryEntry_2 {
    #[inline]
    pub unsafe fn emplace_selector_registry_entry(
        this: *mut Self,
        __args: *mut string,
        __args_2: *mut SelectorRegistryEntry<Generator>,
    ) -> pair<__map_iterator<TreeIteratorSelectorRegistryEntry_2>, bool> {
        pair::<__map_iterator<TreeIteratorSelectorRegistryEntry_2>, bool>::from_pair::<
            TreeIteratorSelectorRegistryEntry_2,
        >(TreeSelectorRegistryEntry_2::__emplace_unique_selector_registry_entry(
            &raw mut (*this).__tree,
            __args,
            __args_2,
        ))
    }
}

impl MapSelectorRegistryEntry_3 {
    #[inline]
    pub unsafe fn emplace_selector_registry_entry(
        this: *mut Self,
        __args: *mut string,
        __args_2: *mut SelectorRegistryEntry<Mutator>,
    ) -> pair<__map_iterator<TreeIteratorSelectorRegistryEntry_3>, bool> {
        pair::<__map_iterator<TreeIteratorSelectorRegistryEntry_3>, bool>::from_pair::<
            TreeIteratorSelectorRegistryEntry_3,
        >(TreeSelectorRegistryEntry_3::__emplace_unique_selector_registry_entry(
            &raw mut (*this).__tree,
            __args,
            __args_2,
        ))
    }
}

impl rt::Destroy for MapHit {
    #[inline(always)]
    unsafe fn destroy(this: *mut MapHit) { MapHit::destroy_hit(this) }
}

impl rt::Destroy for MapI32StringView {
    #[inline(always)]
    unsafe fn destroy(this: *mut MapI32StringView) {
        MapI32StringView::destroy_2::<allocator<TreeNodeI32StringView>>(this)
    }
}

impl rt::Destroy for MapUsizeVector {
    #[inline(always)]
    unsafe fn destroy(this: *mut MapUsizeVector) {
        MapUsizeVector::destroy::<__tree_node<ValueTypeUsize, PairUsizeConstUsize>, ()>(this)
    }
}

impl MapSignatureInfo {
    pub unsafe fn index_copy_signature_info(this: *mut Self, __k: *const usize) -> *mut SignatureInfo {
        &raw mut (*__tree_iterator::<__value_type<usize, SignatureInfo>, *mut TreeNodeSignatureInfo>::arrow(
            &TreeSignatureInfo::__emplace_unique_usize_tuple(
                &raw mut (*this).__tree,
                PIECEWISE_CONSTRUCT_STATIC.p(),
                &mut forward_as_tuple_9::<*const usize, tuple_1<*const usize>>(__k),
                &mut forward_as_tuple(),
            )
            .first,
        ))
        .second
    }
}

impl MapUsizeVector {
    pub unsafe fn index_usize(this: *mut Self, __k: *mut usize) -> *mut vector<usize, allocator<usize>> {
        &raw mut (*__tree_iterator::<ValueTypeUsize, *mut __tree_node<ValueTypeUsize, PairUsizeConstUsize>>::arrow(
            &TreeUsizeVector::__emplace_unique_usize_move(
                &raw mut (*this).__tree,
                PIECEWISE_CONSTRUCT_STATIC.p(),
                &mut forward_as_tuple_move::<*mut usize, tuple_1_2<*mut usize>, usize>(__k),
                &mut forward_as_tuple(),
            )
            .first,
        ))
        .second
    }
}
