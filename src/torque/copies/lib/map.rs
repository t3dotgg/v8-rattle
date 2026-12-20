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

use crate::lib::functional::less;
use crate::lib::iterator::reverse_iterator;
use crate::lib::map::{
    LazySynthThreeWayComparatorStringExternMacro, MapAggregateType, MapAnnotationParameter,
    MapBitFieldStructDeclaration, MapClassType, MapDeclarable, MapExternMacro, MapInstanceTypeTree, MapJsonObject,
    MapJsonValue, MapLocalValue, MapPerFileStreams, MapPublishDiagnosticsNotification, MapSourceId, MapSourceIdSet,
    MapSourcePosition, MapSourcePositionPairVector, MapStringBasicStringDefinitionLocation,
    MapStringBasicStringExternMacro, MapStringBasicStringString, MapStringMapSourcePosition, MapSymbolFn,
    MapSymbolString, MapValueCompareInstanceTypeTreeI32, MapValueCompareStringVoidExternMacro, MapVisitResult,
    MultimapInstanceTypeTree, __map_const_iterator, __map_iterator, ne_tree_const_iterator,
};
use crate::lib::memory::{UniquePtrInstanceTypeTree, __static_fancy_pointer_cast};
use crate::lib::stdexcept::__throw_out_of_range;
use crate::lib::string::basic_string;
use crate::lib::tree::{
    TreeAnnotationParameter, TreeClassType, TreeConstIteratorInstanceTypeTree,
    TreeConstIteratorStringValueTypeJsonValue, TreeExternMacro, TreeInstanceTypeTreeI32,
    TreeInstanceTypeTreeInstanceTypeTree, TreeIteratorInstanceTypeTreeI32,
    TreeIteratorInstanceTypeTreeInstanceTypeTree, TreeIteratorJsonValue, TreeIteratorStringBasicStringConst,
    TreeIteratorStringBasicStringDefinitionLocation, TreeIteratorSymbolString, TreeJsonObject, TreeJsonValue,
    TreeSourceIdSet, TreeStringBasicStringDefinitionLocation, TreeStringBasicStringExternMacro,
    TreeStringBasicStringString, TreeStringMapSourcePosition, TreeVisitResult, __tree_node, __tree_node_base,
};
use crate::lib::tuple::{forward_as_tuple, forward_as_tuple_10, forward_as_tuple_2};
use crate::lib::utility::{
    PIECEWISE_CONSTRUCT_STATIC, PairDefinitionLocationConst, PairDefinitionLocationValueTypeTreeIteratorMapIterator,
    PairExternMacroPtrConst, PairInstanceTypeTree, PairStringBasicStringConstJsonValue,
    PairStringBasicStringConstStringBasicStringConst, PairStringBasicStringConstVisitResult,
    PairStringValueTypeTreeIteratorMapIteratorJsonValue, pair,
};
use crate::opaque::{ValueTypeStringBasicStringConst, ValueTypeStringBasicStringExternMacro, ValueTypeVisitResult};
use crate::src::torque::declarable::ExternMacro;
use crate::src::torque::instance_type_generator::InstanceTypeTree;
use crate::src::torque::ls::json::JsonValue;
use crate::src::torque::types::VisitResult;

impl MapValueCompareInstanceTypeTreeI32 {
    #[inline]
    pub unsafe fn call(
        self,
        __x: pair<i32, UniquePtrInstanceTypeTree>,
        __y: pair<i32, UniquePtrInstanceTypeTree>,
    ) -> bool {
        less::<i32> { _empty: 0, _of: std::marker::PhantomData }.call_i32(__x.first, __y.first)
    }
}

impl __map_iterator<TreeIteratorSymbolString> {
    #[inline]
    pub unsafe fn dec_string(this: *mut Self) -> *mut Self {
        TreeIteratorSymbolString::dec_string(&raw mut (*this).__i);
        this
    }
}

impl MapStringBasicStringString {
    #[inline]
    pub unsafe fn construct_copy_string(this: *mut Self, __m: *const Self) {
        TreeStringBasicStringString::construct_copy_string(&raw mut (*this).__tree, &raw const (*__m).__tree);
    }

    #[inline]
    pub unsafe fn contains(this: *const Self, __k: *const basic_string<i8>) -> bool {
        ne_tree_const_iterator::<
            basic_string<i8>,
            basic_string<i8>,
            __tree_node<ValueTypeStringBasicStringConst, PairStringBasicStringConstStringBasicStringConst>,
        >(Self::find_const_string(this, __k), Self::end_const_4(this))
    }

    pub unsafe fn index_move_string(this: *mut Self, __k: *mut basic_string<i8>) -> *mut basic_string<i8> {
        &raw mut (*TreeIteratorStringBasicStringConst::arrow(
            &TreeStringBasicStringString::__emplace_unique_piecewise_construct_t_string_3(
                &raw mut (*this).__tree,
                PIECEWISE_CONSTRUCT_STATIC.p(),
                &mut forward_as_tuple::<*mut basic_string<i8>>(__k),
                &mut forward_as_tuple_2(),
            )
            .first,
        ))
        .second
    }
}

impl MapJsonObject {
    #[inline]
    pub unsafe fn assign_move_string(this: *mut Self, __m: *mut Self) -> *mut Self {
        TreeJsonObject::assign_move_string___value_type(&raw mut (*this).__tree, &raw mut (*__m).__tree);
        this
    }
}

impl MapStringMapSourcePosition {
    #[inline]
    pub unsafe fn destroy_string(this: *mut Self) {
        TreeStringMapSourcePosition::destroy_string(&raw mut (*this).__tree);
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
    pub unsafe fn insert_instance_type_tree(
        this: *mut Self,
        __p: *mut pair<*mut InstanceTypeTree, UniquePtrInstanceTypeTree>,
    ) -> PairInstanceTypeTree {
        PairInstanceTypeTree::from_pair_move::<TreeIteratorInstanceTypeTreeInstanceTypeTree>(
            TreeInstanceTypeTreeInstanceTypeTree::__emplace_unique_instance_type_tree(&raw mut (*this).__tree, __p),
        )
    }

    #[inline]
    pub unsafe fn erase_tree_iterator_instance_type_tree(
        this: *mut Self,
        __p: __map_iterator<TreeIteratorInstanceTypeTreeInstanceTypeTree>,
    ) -> __map_iterator<TreeIteratorInstanceTypeTreeInstanceTypeTree> {
        __map_iterator::<TreeIteratorInstanceTypeTreeInstanceTypeTree>::from___value_type(
            TreeInstanceTypeTreeInstanceTypeTree::erase_instance_type_tree(
                &raw mut (*this).__tree,
                TreeConstIteratorInstanceTypeTree::from___tree_iterator(__p.__i),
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
    pub unsafe fn rend(this: *mut Self) -> reverse_iterator<__map_iterator<TreeIteratorSymbolString>> {
        reverse_iterator::<__map_iterator<TreeIteratorSymbolString>>::new(Self::begin(this))
    }
}

impl MapJsonValue {
    #[inline]
    pub unsafe fn insert_string(
        this: *mut Self,
        __p: *mut PairStringBasicStringConstJsonValue,
    ) -> PairStringValueTypeTreeIteratorMapIteratorJsonValue {
        PairStringValueTypeTreeIteratorMapIteratorJsonValue::from_pair_move::<TreeIteratorJsonValue>(
            TreeJsonValue::__emplace_unique_string_pair_string___value_type(&raw mut (*this).__tree, __p),
        )
    }

    #[inline]
    pub unsafe fn find_const_less_i8(
        this: *const Self,
        __k: *const [i8; 7],
    ) -> __map_const_iterator<TreeConstIteratorStringValueTypeJsonValue> {
        __map_const_iterator::<TreeConstIteratorStringValueTypeJsonValue>::from___value_type(
            TreeJsonValue::find_const_string___value_type(&raw const (*this).__tree, __k),
        )
    }

    pub unsafe fn index_string_basic_string(this: *mut Self, __k: *const basic_string<i8>) -> *mut JsonValue {
        &raw mut (*TreeIteratorJsonValue::arrow(
            &TreeJsonValue::__emplace_unique_piecewise_construct_t_json_value_string_tuple(
                &raw mut (*this).__tree,
                PIECEWISE_CONSTRUCT_STATIC.p(),
                &mut forward_as_tuple_10::<*const basic_string<i8>>(__k),
                &mut forward_as_tuple_2(),
            )
            .first,
        ))
        .second
    }

    pub unsafe fn index_move_json_value(this: *mut Self, __k: *mut basic_string<i8>) -> *mut JsonValue {
        &raw mut (*TreeIteratorJsonValue::arrow(
            &TreeJsonValue::__emplace_unique_piecewise_construct_t_json_value_string_move_tuple(
                &raw mut (*this).__tree,
                PIECEWISE_CONSTRUCT_STATIC.p(),
                &mut forward_as_tuple::<*mut basic_string<i8>>(__k),
                &mut forward_as_tuple_2(),
            )
            .first,
        ))
        .second
    }
}

impl MapStringBasicStringDefinitionLocation {
    #[inline]
    pub unsafe fn insert_definition_location(
        this: *mut Self,
        __p: *mut PairDefinitionLocationConst,
    ) -> PairDefinitionLocationValueTypeTreeIteratorMapIterator {
        PairDefinitionLocationValueTypeTreeIteratorMapIterator::from_pair_move::<
            TreeIteratorStringBasicStringDefinitionLocation,
        >(TreeStringBasicStringDefinitionLocation::__emplace_unique_definition_location(
            &raw mut (*this).__tree,
            __p,
        ))
    }
}

impl MapClassType {
    #[inline]
    pub unsafe fn count_class_type(this: *const Self, __k: *const basic_string<i8>) -> usize {
        TreeClassType::__count_unique_string___value_type(&raw const (*this).__tree, __k)
    }
}

impl rt::Destroy for MapSymbolFn {
    #[inline(always)]
    unsafe fn destroy(this: *mut MapSymbolFn) { MapSymbolFn::destroy_2(this) }
}

impl rt::Destroy for MapStringBasicStringExternMacro {
    #[inline(always)]
    unsafe fn destroy(this: *mut MapStringBasicStringExternMacro) { MapStringBasicStringExternMacro::destroy_2(this) }
}

impl rt::Destroy for MapJsonObject {
    #[inline(always)]
    unsafe fn destroy(this: *mut MapJsonObject) { MapJsonObject::destroy_9(this) }
}

impl rt::Destroy for MapAggregateType {
    #[inline(always)]
    unsafe fn destroy(this: *mut MapAggregateType) { MapAggregateType::destroy_9(this) }
}

impl rt::Destroy for MapClassType {
    #[inline(always)]
    unsafe fn destroy(this: *mut MapClassType) { MapClassType::destroy_9(this) }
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
    unsafe fn destroy(this: *mut MapBitFieldStructDeclaration) { MapBitFieldStructDeclaration::destroy_9(this) }
}

impl rt::Destroy for MapLocalValue {
    #[inline(always)]
    unsafe fn destroy(this: *mut MapLocalValue) { MapLocalValue::destroy_10(this) }
}

impl rt::Destroy for MapSourceId {
    #[inline(always)]
    unsafe fn destroy(this: *mut MapSourceId) { MapSourceId::destroy_9(this) }
}

impl rt::Destroy for MapSourcePosition {
    #[inline(always)]
    unsafe fn destroy(this: *mut MapSourcePosition) { MapSourcePosition::destroy_9(this) }
}

impl rt::Destroy for MapSymbolString {
    #[inline(always)]
    unsafe fn destroy(this: *mut MapSymbolString) { MapSymbolString::destroy_10(this) }
}

impl rt::Destroy for MapVisitResult {
    #[inline(always)]
    unsafe fn destroy(this: *mut MapVisitResult) { MapVisitResult::destroy_10(this) }
}

impl rt::Destroy for MapJsonValue {
    #[inline(always)]
    unsafe fn destroy(this: *mut MapJsonValue) { MapJsonValue::destroy_10(this) }
}

impl rt::Destroy for MapInstanceTypeTree {
    #[inline(always)]
    unsafe fn destroy(this: *mut MapInstanceTypeTree) { MapInstanceTypeTree::destroy_instance_type_tree(this) }
}

impl rt::Destroy for MapStringBasicStringDefinitionLocation {
    #[inline(always)]
    unsafe fn destroy(this: *mut MapStringBasicStringDefinitionLocation) {
        MapStringBasicStringDefinitionLocation::destroy_2(this)
    }
}

impl rt::Destroy for MapSourceIdSet {
    #[inline(always)]
    unsafe fn destroy(this: *mut MapSourceIdSet) { MapSourceIdSet::destroy_source_id(this) }
}

impl rt::Destroy for MapSourcePositionPairVector {
    #[inline(always)]
    unsafe fn destroy(this: *mut MapSourcePositionPairVector) { MapSourcePositionPairVector::destroy_12(this) }
}

impl rt::Destroy for MapDeclarable {
    #[inline(always)]
    unsafe fn destroy(this: *mut MapDeclarable) { MapDeclarable::destroy_12(this) }
}

impl rt::Destroy for MapPerFileStreams {
    #[inline(always)]
    unsafe fn destroy(this: *mut MapPerFileStreams) { MapPerFileStreams::destroy_2(this) }
}

impl rt::Destroy for MapPublishDiagnosticsNotification {
    #[inline(always)]
    unsafe fn destroy(this: *mut MapPublishDiagnosticsNotification) {
        MapPublishDiagnosticsNotification::destroy_2(this)
    }
}

impl MapStringBasicStringExternMacro {
    pub unsafe fn at_k_extern_macro(this: *mut Self, __k: *const *const ExternMacro) -> *mut basic_string<i8> {
        let __child = TreeStringBasicStringExternMacro::__find_equal_mut_3::<
            *const ExternMacro,
            MapValueCompareStringVoidExternMacro,
            LazySynthThreeWayComparatorStringExternMacro,
        >(&raw mut (*this).__tree, __k)
        .second;
        if (*__child).is_null() {
            {
                __throw_out_of_range(c"map::at:  key not found".as_ptr());
                return rt::nothing();
            };
        }
        &raw mut (*__tree_node::<ValueTypeStringBasicStringExternMacro, PairExternMacroPtrConst>::__get_value(
            __static_fancy_pointer_cast::<
                __tree_node_base,
                __tree_node<ValueTypeStringBasicStringExternMacro, PairExternMacroPtrConst>,
            >(*__child),
        ))
        .second
    }
}

impl MapVisitResult {
    pub unsafe fn at_string_string(this: *const Self, __k: *const basic_string<i8>) -> *const VisitResult {
        let __child = TreeVisitResult::__find_equal_string(&raw const (*this).__tree, __k).second;
        if (*__child).is_null() {
            {
                __throw_out_of_range(c"map::at:  key not found".as_ptr());
                return rt::nothing();
            };
        }
        &raw const (*__tree_node::<ValueTypeVisitResult, PairStringBasicStringConstVisitResult>::__get_value(
            __static_fancy_pointer_cast::<
                __tree_node_base,
                __tree_node<ValueTypeVisitResult, PairStringBasicStringConstVisitResult>,
            >(*__child),
        ))
        .second
    }
}

impl MultimapInstanceTypeTree {
    #[inline]
    pub unsafe fn destroy_i32(this: *mut Self) { TreeInstanceTypeTreeI32::destroy_6(&raw mut (*this).__tree); }

    #[inline]
    pub unsafe fn insert(
        this: *mut Self,
        __p: *mut pair<i32, UniquePtrInstanceTypeTree>,
    ) -> __map_iterator<TreeIteratorInstanceTypeTreeI32> {
        __map_iterator::<TreeIteratorInstanceTypeTreeI32>::from___value_type(
            TreeInstanceTypeTreeI32::__emplace_multi_i32(&raw mut (*this).__tree, __p),
        )
    }
}

impl rt::Destroy for MultimapInstanceTypeTree {
    #[inline(always)]
    unsafe fn destroy(this: *mut MultimapInstanceTypeTree) { MultimapInstanceTypeTree::destroy_i32(this) }
}
