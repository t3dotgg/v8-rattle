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

use crate::lib::iterator::reverse_iterator;
use crate::lib::map::{
    JsonObject, MapAggregateType, MapAnnotationParameter, MapBitFieldStructDeclaration, MapClassType,
    MapConstIteratorJsonValue, MapDeclarable, MapExternMacro, MapInstanceTypeTree, MapIteratorInstanceTypeTreeI32,
    MapIteratorInstanceTypeTreeInstanceTypeTree, MapIteratorJsonValue, MapIteratorStringConst, MapIteratorSymbol,
    MapJsonObject, MapLocalValue, MapPerFileStreams, MapPublishDiagnosticsNotification, MapSourceId, MapSourceIdSet,
    MapSourcePosition, MapSourcePositionPair, MapStringBasicStringDefinitionLocation, MapStringBasicStringExternMacro,
    MapStringBasicStringString, MapStringMapSourcePosition, MapSymbolFn, MapSymbolString, MapVisitResult,
    MultimapInstanceTypeTree, ne_tree_const_iterator,
};
use crate::lib::memory::__static_fancy_pointer_cast;
use crate::lib::stdexcept::__throw_out_of_range;
use crate::lib::string::string;
use crate::lib::tree::{
    TreeNodeJsonValue, TreeNodeStringBasicStringExternMacro, TreeNodeStringConst, TreeNodeVisitResult,
    __tree_const_iterator, __tree_iterator,
};
use crate::lib::tuple::{forward_as_tuple, forward_as_tuple_2, forward_as_tuple_with_arg};
use crate::lib::utility::{PIECEWISE_CONSTRUCT_STATIC, PairI32ConstInstanceTypeTree, pair};
use crate::opaque::__value_type;
use crate::src::torque::declarable::ExternMacro;
use crate::src::torque::ls::json::JsonValue;
use crate::src::torque::types::VisitResult;
use rt::{Place as _, Ptr, Text as _};

impl MapIteratorSymbol {
    #[inline]
    pub unsafe fn dec_string(&self) -> Ptr<Self> {
        self.__i.dec_string();
        self.p()
    }
}

impl MapStringBasicStringString {
    #[inline]
    pub unsafe fn construct_copy_string(&self, __m: Ptr<Self>) { self.__tree.construct_copy_3(__m.__tree.p()); }

    #[inline]
    pub unsafe fn emplace_string_ref(
        &self,
        __args: Ptr<string>,
        __args_2: Ptr<string>,
    ) -> pair<MapIteratorStringConst, bool> {
        pair::<MapIteratorStringConst, bool>::from_pair::<
            __tree_iterator<__value_type<string, string>, Ptr<TreeNodeStringConst>>,
        >(self.__tree.__emplace_unique_string_ref(__args, __args_2))
    }

    #[inline]
    pub unsafe fn insert_string_basic_string(
        &self,
        __v: Ptr<pair<string, string>>,
    ) -> pair<MapIteratorStringConst, bool> {
        pair::<MapIteratorStringConst, bool>::from_pair::<
            __tree_iterator<__value_type<string, string>, Ptr<TreeNodeStringConst>>,
        >(self.__tree.__emplace_unique_string_value_type(__v))
    }

    #[inline]
    pub unsafe fn contains(&self, __k: Ptr<string>) -> bool {
        ne_tree_const_iterator::<string, string, TreeNodeStringConst>(self.find_string(__k), self.end_2())
    }

    pub unsafe fn index_copy_string_basic_string(&self, __k: Ptr<string>) -> Ptr<string> {
        self.__tree
            .__emplace_unique_string_tuple_string(
                PIECEWISE_CONSTRUCT_STATIC.p(),
                Ptr::to(&mut forward_as_tuple_with_arg(__k)),
                Ptr::to(&mut forward_as_tuple_2()),
            )
            .first
            .arrow()
            .second
            .p()
    }

    pub unsafe fn index_string(&self, __k: Ptr<string>) -> Ptr<string> {
        self.__tree
            .__emplace_unique_string_move(
                PIECEWISE_CONSTRUCT_STATIC.p(),
                Ptr::to(&mut forward_as_tuple(__k)),
                Ptr::to(&mut forward_as_tuple_2()),
            )
            .first
            .arrow()
            .second
            .p()
    }
}

impl MapSymbolString {
    #[inline]
    pub unsafe fn rend(&self) -> reverse_iterator<MapIteratorSymbol> {
        reverse_iterator::<MapIteratorSymbol>::new(self.begin_mut())
    }
}

impl JsonObject {
    #[inline]
    pub unsafe fn insert_pair_string(&self, __p: Ptr<pair<string, JsonValue>>) -> pair<MapIteratorJsonValue, bool> {
        pair::<MapIteratorJsonValue, bool>::from_pair::<
            __tree_iterator<__value_type<string, JsonValue>, Ptr<TreeNodeJsonValue>>,
        >(self.__tree.__emplace_unique_string_pair(__p))
    }

    #[inline]
    pub unsafe fn find_less_i8(&self, __k: Ptr<[i8; 7]>) -> MapConstIteratorJsonValue {
        MapConstIteratorJsonValue::from___value_type(self.__tree.find_2(__k))
    }

    pub unsafe fn index_json_value(&self, __k: Ptr<string>) -> Ptr<JsonValue> {
        self.__tree
            .__emplace_unique_string_move(
                PIECEWISE_CONSTRUCT_STATIC.p(),
                Ptr::to(&mut forward_as_tuple(__k)),
                Ptr::to(&mut forward_as_tuple_2()),
            )
            .first
            .arrow()
            .second
            .p()
    }
}

impl MapInstanceTypeTree {
    #[inline]
    pub unsafe fn erase_tree_iterator(
        &self,
        __p: MapIteratorInstanceTypeTreeInstanceTypeTree,
    ) -> MapIteratorInstanceTypeTreeInstanceTypeTree {
        MapIteratorInstanceTypeTreeInstanceTypeTree::from___value_type(
            self.__tree.erase_instance_type_tree(__tree_const_iterator::from___tree_iterator(__p.__i)),
        )
    }
}

impl MapClassType {
    #[inline]
    pub unsafe fn count_string(&self, __k: Ptr<string>) -> usize { self.__tree.__count_unique_string_value_type(__k) }
}

impl rt::Destroy for MapSymbolFn {
    #[inline(always)]
    unsafe fn destroy(this: *mut MapSymbolFn) { MapSymbolFn::destroy_2(&*this) }
}

impl rt::Destroy for MapStringBasicStringExternMacro {
    #[inline(always)]
    unsafe fn destroy(this: *mut MapStringBasicStringExternMacro) { MapStringBasicStringExternMacro::destroy_2(&*this) }
}

impl rt::Destroy for MapJsonObject {
    #[inline(always)]
    unsafe fn destroy(this: *mut MapJsonObject) { MapJsonObject::destroy_2(&*this) }
}

impl rt::Destroy for MapAggregateType {
    #[inline(always)]
    unsafe fn destroy(this: *mut MapAggregateType) { MapAggregateType::destroy_2(&*this) }
}

impl rt::Destroy for MapClassType {
    #[inline(always)]
    unsafe fn destroy(this: *mut MapClassType) { MapClassType::destroy_2(&*this) }
}

impl rt::Destroy for MapStringMapSourcePosition {
    #[inline(always)]
    unsafe fn destroy(this: *mut MapStringMapSourcePosition) { MapStringMapSourcePosition::destroy_2(&*this) }
}

impl rt::Destroy for MapAnnotationParameter {
    #[inline(always)]
    unsafe fn destroy(this: *mut MapAnnotationParameter) { MapAnnotationParameter::destroy_2(&*this) }
}

impl rt::Destroy for MapExternMacro {
    #[inline(always)]
    unsafe fn destroy(this: *mut MapExternMacro) { MapExternMacro::destroy_2(&*this) }
}

impl rt::Destroy for MapBitFieldStructDeclaration {
    #[inline(always)]
    unsafe fn destroy(this: *mut MapBitFieldStructDeclaration) { MapBitFieldStructDeclaration::destroy_2(&*this) }
}

impl rt::Destroy for MapLocalValue {
    #[inline(always)]
    unsafe fn destroy(this: *mut MapLocalValue) { MapLocalValue::destroy_2(&*this) }
}

impl rt::Destroy for MapSourceId {
    #[inline(always)]
    unsafe fn destroy(this: *mut MapSourceId) { MapSourceId::destroy_2(&*this) }
}

impl rt::Destroy for MapSourcePosition {
    #[inline(always)]
    unsafe fn destroy(this: *mut MapSourcePosition) { MapSourcePosition::destroy_2(&*this) }
}

impl rt::Destroy for MapSymbolString {
    #[inline(always)]
    unsafe fn destroy(this: *mut MapSymbolString) { MapSymbolString::destroy_2(&*this) }
}

impl rt::Destroy for MapVisitResult {
    #[inline(always)]
    unsafe fn destroy(this: *mut MapVisitResult) { MapVisitResult::destroy_2(&*this) }
}

impl rt::Destroy for JsonObject {
    #[inline(always)]
    unsafe fn destroy(this: *mut JsonObject) { JsonObject::destroy_2(&*this) }
}

impl rt::Destroy for MapInstanceTypeTree {
    #[inline(always)]
    unsafe fn destroy(this: *mut MapInstanceTypeTree) { MapInstanceTypeTree::destroy_2(&*this) }
}

impl rt::Destroy for MapStringBasicStringDefinitionLocation {
    #[inline(always)]
    unsafe fn destroy(this: *mut MapStringBasicStringDefinitionLocation) {
        MapStringBasicStringDefinitionLocation::destroy_2(&*this)
    }
}

impl rt::Destroy for MapSourceIdSet {
    #[inline(always)]
    unsafe fn destroy(this: *mut MapSourceIdSet) { MapSourceIdSet::destroy_2(&*this) }
}

impl rt::Destroy for MapSourcePositionPair {
    #[inline(always)]
    unsafe fn destroy(this: *mut MapSourcePositionPair) { MapSourcePositionPair::destroy_2(&*this) }
}

impl rt::Destroy for MapDeclarable {
    #[inline(always)]
    unsafe fn destroy(this: *mut MapDeclarable) { MapDeclarable::destroy_2(&*this) }
}

impl rt::Destroy for MapPerFileStreams {
    #[inline(always)]
    unsafe fn destroy(this: *mut MapPerFileStreams) { MapPerFileStreams::destroy_2(&*this) }
}

impl rt::Destroy for MapPublishDiagnosticsNotification {
    #[inline(always)]
    unsafe fn destroy(this: *mut MapPublishDiagnosticsNotification) {
        MapPublishDiagnosticsNotification::destroy_2(&*this)
    }
}

impl MapStringBasicStringExternMacro {
    pub unsafe fn at_value_extern_macro(&self, __k: Ptr<Ptr<ExternMacro>>) -> Ptr<string> {
        let __child = self.__tree.__find_equal_mut_8(__k).second;
        if (*__child).is_null() {
            {
                __throw_out_of_range(c"map::at:  key not found".p());
                return rt::nothing();
            };
        }
        __static_fancy_pointer_cast::<_, TreeNodeStringBasicStringExternMacro>(*__child).__get_value().second.p()
    }
}

impl MapVisitResult {
    pub unsafe fn at_string_string(&self, __k: Ptr<string>) -> Ptr<VisitResult> {
        let __child = self.__tree.__find_equal_2(__k).second;
        if (*__child).is_null() {
            {
                __throw_out_of_range(c"map::at:  key not found".p());
                return rt::nothing();
            };
        }
        __static_fancy_pointer_cast::<_, TreeNodeVisitResult>(*__child).__get_value().second.p()
    }
}

impl MultimapInstanceTypeTree {
    #[inline]
    pub unsafe fn destroy_i32(&self) { self.__tree.destroy(); }

    #[inline]
    pub unsafe fn insert(&self, __p: Ptr<PairI32ConstInstanceTypeTree>) -> MapIteratorInstanceTypeTreeI32 {
        MapIteratorInstanceTypeTreeI32::from___value_type(self.__tree.__emplace_multi_i32(__p))
    }
}

impl rt::Destroy for MultimapInstanceTypeTree {
    #[inline(always)]
    unsafe fn destroy(this: *mut MultimapInstanceTypeTree) { MultimapInstanceTypeTree::destroy_i32(&*this) }
}
