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

use crate::include::v8_isolate::Isolate;
use crate::lib::map::{MapCachedData, MapContextGlobalPair, MapFunction, MapModuleStringPair, __map_iterator};
use crate::lib::memory::shared_ptr;
use crate::lib::tree::{
    TreeCachedData, TreeConstIteratorStringPairValueType, TreeContextGlobalPair, TreeFunction,
    TreeIteratorContextGlobalPair, TreeIteratorModuleStringPairValueType, TreeModuleStringPairValueType,
};
use crate::lib::utility::{PairContextGlobalFunction, PairWorkerSharedPtrValueTypeTreeIteratorMapIterator};
use crate::src::d8::d8::Worker;

impl MapCachedData {
    #[inline]
    pub unsafe fn destroy_cached_data(this: *mut Self) { TreeCachedData::destroy_cached_data(&raw mut (*this).__tree); }

    #[inline]
    pub unsafe fn clear_string(this: *mut Self) { TreeCachedData::clear_string(&raw mut (*this).__tree); }
}

impl MapContextGlobalPair {
    #[inline]
    pub unsafe fn destroy_context(this: *mut Self) { TreeContextGlobalPair::destroy_context(&raw mut (*this).__tree); }

    #[inline]
    pub unsafe fn emplace_worker(
        this: *mut Self,
        __args: *const shared_ptr<Worker>,
        __args_2: *mut PairContextGlobalFunction,
    ) -> PairWorkerSharedPtrValueTypeTreeIteratorMapIterator {
        PairWorkerSharedPtrValueTypeTreeIteratorMapIterator::from_pair_move::<TreeIteratorContextGlobalPair>(
            TreeContextGlobalPair::__emplace_unique_worker(&raw mut (*this).__tree, __args, __args_2),
        )
    }

    #[inline]
    pub unsafe fn erase_k_worker(this: *mut Self, __k: *const shared_ptr<Worker>) -> usize {
        TreeContextGlobalPair::__erase_unique_worker(&raw mut (*this).__tree, __k)
    }
}

impl MapFunction {
    #[inline]
    pub unsafe fn destroy_function(this: *mut Self) { TreeFunction::destroy_function(&raw mut (*this).__tree); }

    #[inline]
    pub unsafe fn erase_k_isolate(this: *mut Self, __k: *const *mut Isolate) -> usize {
        TreeFunction::__erase_unique_isolate(&raw mut (*this).__tree, __k)
    }
}

impl MapModuleStringPair {
    #[inline]
    pub unsafe fn erase_tree_iterator_string(
        this: *mut Self,
        __p: __map_iterator<TreeIteratorModuleStringPairValueType>,
    ) -> __map_iterator<TreeIteratorModuleStringPairValueType> {
        __map_iterator::<TreeIteratorModuleStringPairValueType>::from___value_type(
            TreeModuleStringPairValueType::erase_string(
                &raw mut (*this).__tree,
                TreeConstIteratorStringPairValueType::from___tree_iterator(__p.__i),
            ),
        )
    }
}

impl rt::Destroy for MapCachedData {
    #[inline(always)]
    unsafe fn destroy(this: *mut MapCachedData) { MapCachedData::destroy_cached_data(this) }
}

impl rt::Destroy for MapFunction {
    #[inline(always)]
    unsafe fn destroy(this: *mut MapFunction) { MapFunction::destroy_function(this) }
}
