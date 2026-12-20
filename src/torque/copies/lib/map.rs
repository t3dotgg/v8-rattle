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
    JsonObject, LazySynthThreeWayComparatorStringBasicStringExternMacro, MapAggregateType, MapAnnotationParameter,
    MapBitFieldStructDeclaration, MapClassType, MapConstIteratorJsonValue, MapDeclarable, MapExternMacro,
    MapInstanceTypeTree, MapIteratorInstanceTypeTreeI32, MapIteratorInstanceTypeTreeInstanceTypeTree,
    MapIteratorJsonValue, MapIteratorStringBasicStringDefinitionLocation, MapIteratorSymbol, MapJsonObject,
    MapLocalValue, MapPerFileStreams, MapPublishDiagnosticsNotification, MapSourceId, MapSourceIdSet,
    MapSourcePosition, MapSourcePositionPair, MapStringBasicStringDefinitionLocation, MapStringBasicStringExternMacro,
    MapStringBasicStringString, MapStringMapSourcePosition, MapSymbolFn, MapSymbolString,
    MapValueCompareStringVoidExternMacro, MapVisitResult, MultimapInstanceTypeTree, ne_tree_const_iterator,
};
use crate::lib::memory::{UniquePtrStringValueTypeString, __static_fancy_pointer_cast, allocator, unique_ptr_2};
use crate::lib::stdexcept::__throw_out_of_range;
use crate::lib::string::string;
use crate::lib::tree::{
    TreeAnnotationParameter, TreeClassType, TreeExternMacro, TreeInstanceTypeTreeI32,
    TreeInstanceTypeTreeInstanceTypeTree, TreeJsonObject, TreeJsonValue, TreeNodeJsonValue,
    TreeNodeStringBasicStringDefinitionLocation, TreeNodeStringBasicStringExternMacro, TreeNodeStringConst,
    TreeNodeStringMapSourcePosition, TreeNodeSymbolString, TreeNodeVisitResult, TreeSourceIdSet,
    TreeStringBasicStringDefinitionLocation, TreeStringBasicStringExternMacro, TreeStringBasicStringString,
    TreeStringMapSourcePosition, TreeVisitResult, __tree_const_iterator, __tree_iterator, __tree_node,
    __tree_node_base, __tree_node_destructor,
};
use crate::lib::tuple::{forward_as_tuple, forward_as_tuple_9, forward_as_tuple_move, tuple_1, tuple_1_2};
use crate::lib::utility::{PIECEWISE_CONSTRUCT_STATIC, PairI32ConstInstanceTypeTree, PairInstanceTypeTree, pair};
use crate::opaque::{ValueTypeInstanceTypeTreeInstanceTypeTree, __value_type};
use crate::src::torque::declarable::ExternMacro;
use crate::src::torque::earley_parser::Symbol;
use crate::src::torque::instructions::DefinitionLocation;
use crate::src::torque::ls::json::JsonValue;
use crate::src::torque::types::VisitResult;

impl MapIteratorSymbol {
    #[inline]
    pub unsafe fn dec_string(this: *mut Self) -> *mut Self {
        __tree_iterator::<__value_type<string, Symbol>, *mut TreeNodeSymbolString>::dec_string(&raw mut (*this).__i);
        this
    }
}

impl MapJsonObject {
    #[inline]
    pub unsafe fn assign_move_string(this: *mut Self, __m: *mut Self) -> *mut Self {
        TreeJsonObject::assign_move_string_value_type(&raw mut (*this).__tree, &raw mut (*__m).__tree);
        this
    }
}

impl MapStringMapSourcePosition {
    #[inline]
    pub unsafe fn destroy_string(this: *mut Self) {
        TreeStringMapSourcePosition::destroy_string(&raw mut (*this).__tree);
    }

    pub unsafe fn index_copy_string_map(this: *mut Self, __k: *const string) -> *mut MapSourcePosition {
        &raw mut (*__tree_iterator::<__value_type<string, MapSourcePosition>, *mut TreeNodeStringMapSourcePosition>::arrow(&TreeStringMapSourcePosition::__emplace_unique_string_tuple_string_map(&raw mut (*this).__tree, PIECEWISE_CONSTRUCT_STATIC.p(), &mut forward_as_tuple_9::<*const string, tuple_1<*const string>>(__k), &mut forward_as_tuple()).first)).second
    }
}

impl MapAnnotationParameter {
    #[inline]
    pub unsafe fn destroy_annotation_parameter(this: *mut Self) {
        TreeAnnotationParameter::destroy_annotation_parameter(&raw mut (*this).__tree);
    }
}

impl MapExternMacro {
    #[inline]
    pub unsafe fn destroy_extern_macro(this: *mut Self) {
        TreeExternMacro::destroy_extern_macro(&raw mut (*this).__tree);
    }
}

impl MapInstanceTypeTree {
    #[inline]
    pub unsafe fn destroy_instance_type_tree(this: *mut Self) {
        TreeInstanceTypeTreeInstanceTypeTree::destroy_6(&raw mut (*this).__tree);
    }

    #[inline]
    pub unsafe fn insert_pair(
        this: *mut Self,
        __p: *mut PairInstanceTypeTree,
    ) -> pair<MapIteratorInstanceTypeTreeInstanceTypeTree, bool> {
        pair::<MapIteratorInstanceTypeTreeInstanceTypeTree, bool>::from_pair::<
            __tree_iterator<
                ValueTypeInstanceTypeTreeInstanceTypeTree,
                *mut __tree_node<ValueTypeInstanceTypeTreeInstanceTypeTree, PairInstanceTypeTree>,
            >,
        >(TreeInstanceTypeTreeInstanceTypeTree::__emplace_unique_instance_type_tree(
            &raw mut (*this).__tree,
            __p,
        ))
    }

    #[inline]
    pub unsafe fn erase_tree_iterator(
        this: *mut Self,
        __p: MapIteratorInstanceTypeTreeInstanceTypeTree,
    ) -> MapIteratorInstanceTypeTreeInstanceTypeTree {
        MapIteratorInstanceTypeTreeInstanceTypeTree::from___value_type(
            TreeInstanceTypeTreeInstanceTypeTree::erase_instance_type_tree(
                &raw mut (*this).__tree,
                __tree_const_iterator::<
                    ValueTypeInstanceTypeTreeInstanceTypeTree,
                    *mut __tree_node<ValueTypeInstanceTypeTreeInstanceTypeTree, PairInstanceTypeTree>,
                >::from___tree_iterator(__p.__i),
            ),
        )
    }
}

impl MapSourceIdSet {
    #[inline]
    pub unsafe fn destroy_source_id(this: *mut Self) { TreeSourceIdSet::destroy_source_id(&raw mut (*this).__tree); }
}

impl MapSymbolString {
    #[inline]
    pub unsafe fn rend(this: *mut Self) -> reverse_iterator<MapIteratorSymbol> {
        reverse_iterator::<MapIteratorSymbol>::new(Self::begin_mut(this))
    }
}

impl JsonObject {
    #[inline]
    pub unsafe fn insert_pair(this: *mut Self, __p: *mut pair<string, JsonValue>) -> pair<MapIteratorJsonValue, bool> {
        pair::<MapIteratorJsonValue, bool>::from_pair::<
            __tree_iterator<__value_type<string, JsonValue>, *mut TreeNodeJsonValue>,
        >(TreeJsonValue::__emplace_unique::<
            *mut pair<string, JsonValue>,
            pair<string, JsonValue>,
            unique_ptr_2<TreeNodeJsonValue, __tree_node_destructor<allocator<TreeNodeJsonValue>>>,
        >(&raw mut (*this).__tree, __p))
    }

    #[inline]
    pub unsafe fn find_less_i8(this: *const Self, __k: *const [i8; 7]) -> MapConstIteratorJsonValue {
        MapConstIteratorJsonValue::from___value_type(TreeJsonValue::find_value_type(&raw const (*this).__tree, __k))
    }

    pub unsafe fn index_json_value(this: *mut Self, __k: *mut string) -> *mut JsonValue {
        &raw mut (*__tree_iterator::<__value_type<string, JsonValue>, *mut TreeNodeJsonValue>::arrow(
            &TreeJsonValue::__emplace_unique_tuple::<
                tuple_1_2<*mut string>,
                unique_ptr_2<TreeNodeJsonValue, __tree_node_destructor<allocator<TreeNodeJsonValue>>>,
                *mut string,
            >(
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

impl MapStringBasicStringDefinitionLocation {
    #[inline]
    pub unsafe fn insert_pair(
        this: *mut Self,
        __p: *mut pair<DefinitionLocation, string>,
    ) -> pair<MapIteratorStringBasicStringDefinitionLocation, bool> {
        pair::<MapIteratorStringBasicStringDefinitionLocation, bool>::from_pair::<
            __tree_iterator<__value_type<DefinitionLocation, string>, *mut TreeNodeStringBasicStringDefinitionLocation>,
        >(TreeStringBasicStringDefinitionLocation::__emplace_unique_definition_location(
            &raw mut (*this).__tree,
            __p,
        ))
    }
}

impl MapClassType {
    #[inline]
    pub unsafe fn count_string(this: *const Self, __k: *const string) -> usize {
        TreeClassType::__count_unique_string_value_type(&raw const (*this).__tree, __k)
    }
}

impl MapStringBasicStringString {
    #[inline]
    pub unsafe fn contains(this: *const Self, __k: *const string) -> bool {
        ne_tree_const_iterator::<string, string, TreeNodeStringConst>(Self::find_string(this, __k), Self::end_2(this))
    }

    pub unsafe fn index_copy_string_basic_string_string(this: *mut Self, __k: *const string) -> *mut string {
        &raw mut (*__tree_iterator::<__value_type<string, string>, *mut TreeNodeStringConst>::arrow(
            &TreeStringBasicStringString::__emplace_unique_tuple::<
                tuple_1<*const string>,
                UniquePtrStringValueTypeString,
                *const string,
            >(
                &raw mut (*this).__tree,
                PIECEWISE_CONSTRUCT_STATIC.p(),
                &mut forward_as_tuple_9::<*const string, tuple_1<*const string>>(__k),
                &mut forward_as_tuple(),
            )
            .first,
        ))
        .second
    }

    pub unsafe fn index_string(this: *mut Self, __k: *mut string) -> *mut string {
        &raw mut (*__tree_iterator::<__value_type<string, string>, *mut TreeNodeStringConst>::arrow(
            &TreeStringBasicStringString::__emplace_unique_tuple::<
                tuple_1_2<*mut string>,
                UniquePtrStringValueTypeString,
                *mut string,
            >(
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

impl rt::Destroy for MapSymbolFn {
    #[inline(always)]
    unsafe fn destroy(this: *mut MapSymbolFn) { MapSymbolFn::destroy_7(this) }
}

impl rt::Destroy for MapStringBasicStringExternMacro {
    #[inline(always)]
    unsafe fn destroy(this: *mut MapStringBasicStringExternMacro) { MapStringBasicStringExternMacro::destroy_7(this) }
}

impl rt::Destroy for MapJsonObject {
    #[inline(always)]
    unsafe fn destroy(this: *mut MapJsonObject) { MapJsonObject::destroy_4(this) }
}

impl rt::Destroy for MapAggregateType {
    #[inline(always)]
    unsafe fn destroy(this: *mut MapAggregateType) { MapAggregateType::destroy_4(this) }
}

impl rt::Destroy for MapClassType {
    #[inline(always)]
    unsafe fn destroy(this: *mut MapClassType) { MapClassType::destroy_4(this) }
}

impl rt::Destroy for MapStringMapSourcePosition {
    #[inline(always)]
    unsafe fn destroy(this: *mut MapStringMapSourcePosition) { MapStringMapSourcePosition::destroy_string(this) }
}

impl rt::Destroy for MapAnnotationParameter {
    #[inline(always)]
    unsafe fn destroy(this: *mut MapAnnotationParameter) { MapAnnotationParameter::destroy_annotation_parameter(this) }
}

impl rt::Destroy for MapExternMacro {
    #[inline(always)]
    unsafe fn destroy(this: *mut MapExternMacro) { MapExternMacro::destroy_extern_macro(this) }
}

impl rt::Destroy for MapBitFieldStructDeclaration {
    #[inline(always)]
    unsafe fn destroy(this: *mut MapBitFieldStructDeclaration) { MapBitFieldStructDeclaration::destroy_4(this) }
}

impl rt::Destroy for MapLocalValue {
    #[inline(always)]
    unsafe fn destroy(this: *mut MapLocalValue) { MapLocalValue::destroy_6(this) }
}

impl rt::Destroy for MapSourceId {
    #[inline(always)]
    unsafe fn destroy(this: *mut MapSourceId) { MapSourceId::destroy_4(this) }
}

impl rt::Destroy for MapSourcePosition {
    #[inline(always)]
    unsafe fn destroy(this: *mut MapSourcePosition) { MapSourcePosition::destroy_4(this) }
}

impl rt::Destroy for MapSymbolString {
    #[inline(always)]
    unsafe fn destroy(this: *mut MapSymbolString) { MapSymbolString::destroy_6(this) }
}

impl rt::Destroy for MapVisitResult {
    #[inline(always)]
    unsafe fn destroy(this: *mut MapVisitResult) { MapVisitResult::destroy_6(this) }
}

impl rt::Destroy for JsonObject {
    #[inline(always)]
    unsafe fn destroy(this: *mut JsonObject) { JsonObject::destroy_6(this) }
}

impl rt::Destroy for MapInstanceTypeTree {
    #[inline(always)]
    unsafe fn destroy(this: *mut MapInstanceTypeTree) { MapInstanceTypeTree::destroy_instance_type_tree(this) }
}

impl rt::Destroy for MapStringBasicStringDefinitionLocation {
    #[inline(always)]
    unsafe fn destroy(this: *mut MapStringBasicStringDefinitionLocation) {
        MapStringBasicStringDefinitionLocation::destroy_7(this)
    }
}

impl rt::Destroy for MapSourceIdSet {
    #[inline(always)]
    unsafe fn destroy(this: *mut MapSourceIdSet) { MapSourceIdSet::destroy_source_id(this) }
}

impl rt::Destroy for MapSourcePositionPair {
    #[inline(always)]
    unsafe fn destroy(this: *mut MapSourcePositionPair) { MapSourcePositionPair::destroy_4(this) }
}

impl rt::Destroy for MapDeclarable {
    #[inline(always)]
    unsafe fn destroy(this: *mut MapDeclarable) { MapDeclarable::destroy_4(this) }
}

impl rt::Destroy for MapPerFileStreams {
    #[inline(always)]
    unsafe fn destroy(this: *mut MapPerFileStreams) { MapPerFileStreams::destroy_7(this) }
}

impl rt::Destroy for MapPublishDiagnosticsNotification {
    #[inline(always)]
    unsafe fn destroy(this: *mut MapPublishDiagnosticsNotification) {
        MapPublishDiagnosticsNotification::destroy_7(this)
    }
}

impl MapStringBasicStringExternMacro {
    pub unsafe fn at_k(this: *mut Self, __k: *const *const ExternMacro) -> *mut string {
        let __child = TreeStringBasicStringExternMacro::__find_equal_mut_8::<
            *const ExternMacro,
            MapValueCompareStringVoidExternMacro,
            LazySynthThreeWayComparatorStringBasicStringExternMacro,
        >(&raw mut (*this).__tree, __k)
        .second;
        if (*__child).is_null() {
            {
                __throw_out_of_range(c"map::at:  key not found".as_ptr());
                return rt::nothing();
            };
        }
        &raw mut (*TreeNodeStringBasicStringExternMacro::__get_value(__static_fancy_pointer_cast::<
            __tree_node_base,
            TreeNodeStringBasicStringExternMacro,
        >(*__child)))
        .second
    }
}

impl MapVisitResult {
    pub unsafe fn at_string_string(this: *const Self, __k: *const string) -> *const VisitResult {
        let __child = TreeVisitResult::__find_equal_string(&raw const (*this).__tree, __k).second;
        if (*__child).is_null() {
            {
                __throw_out_of_range(c"map::at:  key not found".as_ptr());
                return rt::nothing();
            };
        }
        &raw const (*TreeNodeVisitResult::__get_value(__static_fancy_pointer_cast::<
            __tree_node_base,
            TreeNodeVisitResult,
        >(*__child)))
        .second
    }
}

impl MultimapInstanceTypeTree {
    #[inline]
    pub unsafe fn destroy_i32(this: *mut Self) { TreeInstanceTypeTreeI32::destroy_6(&raw mut (*this).__tree); }

    #[inline]
    pub unsafe fn insert(this: *mut Self, __p: *mut PairI32ConstInstanceTypeTree) -> MapIteratorInstanceTypeTreeI32 {
        MapIteratorInstanceTypeTreeI32::from___value_type(TreeInstanceTypeTreeI32::__emplace_multi(
            &raw mut (*this).__tree,
            __p,
        ))
    }
}

impl rt::Destroy for MultimapInstanceTypeTree {
    #[inline(always)]
    unsafe fn destroy(this: *mut MultimapInstanceTypeTree) { MultimapInstanceTypeTree::destroy_i32(this) }
}
