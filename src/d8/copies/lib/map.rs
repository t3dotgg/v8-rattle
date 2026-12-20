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

use crate::include::v8_context::Context;
use crate::include::v8_function::Function;
use crate::include::v8_isolate::Isolate;
use crate::include::v8_persistent_handle::Global;
use crate::include::v8_script::{CachedData, ScriptType};
use crate::lib::map::{
    MapCachedData, MapContextPair, MapFunction, MapIteratorModule, MapIteratorObject, MapModuleStringPair, MapObject,
    MapValueCompareModuleTypeStringModule, MapValueCompareModuleTypeStringObject, MapValueCompareScriptTypeString,
    MapValueCompareWorker,
};
use crate::lib::memory::{allocator, default_delete, shared_ptr, unique_ptr};
use crate::lib::string::string;
use crate::lib::tree::{TreeFunction, __tree, __tree_const_iterator, __tree_iterator, __tree_node};
use crate::lib::tuple::{forward_as_tuple, forward_as_tuple_9, tuple_1};
use crate::lib::utility::{
    PIECEWISE_CONSTRUCT_STATIC, PairIsolateConstFunction, PairStringPairConstCachedData, PairStringPairConstModule,
    PairStringPairConstObject, PairWorkerConst, pair,
};
use crate::opaque::{ValueTypeCachedData, ValueTypeContext, ValueTypeFunction, ValueTypeModuleString, ValueTypeObject};
use crate::src::d8::d8::Worker;

impl MapCachedData {
    #[inline]
    pub unsafe fn destroy_cached_data(this: *mut Self) {
        __tree::<ValueTypeCachedData, MapValueCompareScriptTypeString, allocator<PairStringPairConstCachedData>>::destroy_cached_data(&raw mut (*this).__tree);
    }

    #[inline]
    pub unsafe fn clear_string(this: *mut Self) {
        __tree::<ValueTypeCachedData, MapValueCompareScriptTypeString, allocator<PairStringPairConstCachedData>>::clear_string(&raw mut (*this).__tree);
    }

    pub unsafe fn index_copy_cached_data(
        this: *mut Self,
        __k: *const pair<string, ScriptType>,
    ) -> *mut unique_ptr<CachedData, default_delete<CachedData>> {
        &raw mut (*__tree_iterator::<ValueTypeCachedData, *mut __tree_node<ValueTypeCachedData, PairStringPairConstCachedData>>::arrow(&__tree::<ValueTypeCachedData, MapValueCompareScriptTypeString, allocator<PairStringPairConstCachedData>>::__emplace_unique_string_pair_tuple(&raw mut (*this).__tree, PIECEWISE_CONSTRUCT_STATIC.p(), &mut forward_as_tuple_9::<*const pair<string, ScriptType>, tuple_1<*const pair<string, ScriptType>>>(__k), &mut forward_as_tuple()).first)).second
    }
}

impl MapContextPair {
    #[inline]
    pub unsafe fn destroy_context(this: *mut Self) {
        __tree::<ValueTypeContext, MapValueCompareWorker, allocator<PairWorkerConst>>::destroy_context(
            &raw mut (*this).__tree,
        );
    }

    #[inline]
    pub unsafe fn erase_k_worker(this: *mut Self, __k: *const shared_ptr<Worker>) -> usize {
        __tree::<ValueTypeContext, MapValueCompareWorker, allocator<PairWorkerConst>>::__erase_unique_worker_value_type(
            &raw mut (*this).__tree,
            __k,
        )
    }
}

impl MapFunction {
    #[inline]
    pub unsafe fn destroy_function(this: *mut Self) { TreeFunction::destroy_function(&raw mut (*this).__tree); }

    #[inline]
    pub unsafe fn erase_k_isolate(this: *mut Self, __k: *const *mut Isolate) -> usize {
        TreeFunction::__erase_unique_isolate(&raw mut (*this).__tree, __k)
    }

    pub unsafe fn index_copy_function(
        this: *mut Self,
        __k: *const *mut Isolate,
    ) -> *mut pair<Global<Function>, Global<Context>> {
        &raw mut (*__tree_iterator::<ValueTypeFunction, *mut __tree_node<ValueTypeFunction, PairIsolateConstFunction>>::arrow(&TreeFunction::__emplace_unique_isolate_tuple(&raw mut (*this).__tree, PIECEWISE_CONSTRUCT_STATIC.p(), &mut forward_as_tuple_9::<*const *mut Isolate, tuple_1<*const *mut Isolate>>(__k), &mut forward_as_tuple()).first)).second
    }
}

impl MapModuleStringPair {
    #[inline]
    pub unsafe fn insert_pair(this: *mut Self, __p: *mut PairStringPairConstModule) -> pair<MapIteratorModule, bool> {
        pair::<MapIteratorModule, bool>::from_pair::<
            __tree_iterator<ValueTypeModuleString, *mut __tree_node<ValueTypeModuleString, PairStringPairConstModule>>,
        >(__tree::<
            ValueTypeModuleString,
            MapValueCompareModuleTypeStringModule,
            allocator<PairStringPairConstModule>,
        >::__emplace_unique_string_pair_value_type(&raw mut (*this).__tree, __p))
    }

    #[inline]
    pub unsafe fn erase_tree_iterator_string(this: *mut Self, __p: MapIteratorModule) -> MapIteratorModule {
        MapIteratorModule::from___value_type(__tree::<
            ValueTypeModuleString,
            MapValueCompareModuleTypeStringModule,
            allocator<PairStringPairConstModule>,
        >::erase_string(
            &raw mut (*this).__tree,
            __tree_const_iterator::<
                ValueTypeModuleString,
                *mut __tree_node<ValueTypeModuleString, PairStringPairConstModule>,
            >::from___tree_iterator(__p.__i),
        ))
    }
}

impl MapObject {
    #[inline]
    pub unsafe fn insert_pair(this: *mut Self, __p: *mut PairStringPairConstObject) -> pair<MapIteratorObject, bool> {
        pair::<MapIteratorObject, bool>::from_pair::<__tree_iterator<ValueTypeObject, *mut __tree_node<ValueTypeObject, PairStringPairConstObject>>>(__tree::<ValueTypeObject, MapValueCompareModuleTypeStringObject, allocator<PairStringPairConstObject>>::__emplace_unique_string_pair_value_type(&raw mut (*this).__tree, __p))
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
