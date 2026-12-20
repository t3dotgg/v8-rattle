// Copyright 2025 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/maglev/maglev-known-node-aspects.cc, src/maglev/maglev-known-node-aspects.h

use crate::imports::cout;
use crate::lib::algorithm::any_of_const_iterator;
use crate::lib::array::{array, array_0_2};
use crate::lib::compare::{CmpUnspecifiedParam, lt_strong_ordering_2};
use crate::lib::memory::unique_ptr;
use crate::lib::ostream::print_str;
use crate::lib::set::{SetPropertyKey, SetValueNodeTuple, SetValueNodeZoneAllocator};
use crate::lib::tree::{__tree_const_iterator, __tree_node, ne_tree_const_iterator};
use crate::lib::tuple::{eq, forward_as_tuple, forward_as_tuple_6, tuple_0, tuple_4};
use crate::lib::utility::{make_pair, pair};
use crate::src::base::vector::ConstVector;
use crate::src::compiler::heap_refs::{MapRef, NameRef, WeakHomomorphicFixedArrayRef};
use crate::src::compiler::js_heap_broker::JSHeapBroker;
use crate::src::copies::lib::algorithm::{any_of_map_ref, find_const_iterator, find_map_ref};
use crate::src::copies::lib::tuple::{TupleValueNode, cmp_value_node, eq_i32, get_copy_value_node_0, get_copy_value_node_1};
use crate::src::flags::flags::V8_FLAGS;
use crate::src::maglev::maglev_interpreter_frame_state::LoopEffects;
use crate::src::maglev::maglev_ir::{
    CallBuiltin, CheckHomomorphicMap, CheckType, EnsureWritableFastElements, Float64ToSilencedFloat64,
    GetContinuationPreservedEmbedderData, MaybeGrowFastElements, NewConsString, Node, NodeBase, Opcode, PropertyKey,
    StoreMap, ValueNode,
};
use crate::src::maglev::maglev_kna_map::{
    DefaultMergeFunc, KnaMap, KnaMapConstIteratorAvailableExpression, KnaMapPropertyKey, KnaMapValueNode,
    NeverKeepLhsOnly,
};
use crate::src::maglev::maglev_known_node_aspects::{
    AvailableExpression, IgnoreListCursor, IsCompatibleWithLoopHeaderClosure, KNAPool, KnownMapsMerger,
    KnownNodeAspects, KnownNodeAspectsClearUnstableNodeAspectsForElementsTransitionClosure, KnownNodeAspectsDeleter,
    KnownNodeAspectsMergeForLoopClosure_13, KnownNodeAspectsMergeForLoopClosure_7,
    KnownNodeAspectsMergeForLoopClosure_8, KnownNodeAspectsMergeForLoopClosure_9, NodeInfo, RemapLoopHeaderPhisClosure,
    UnwrapIdentitiesAndPhisInKeysClosure, aspect_includes, same_value,
};
use crate::src::maglev::maglev_node_type::{
    NodeType, empty_node_type, is_instance_of_node_type, node_type, node_type_can_be,
};
use crate::src::zone::zone::Zone;
use crate::src::zone::zone_compact_set::{ZoneCompactSet, ZoneCompactSetConstIterator};

impl NodeInfo {
    #[inline]
    pub unsafe fn mark_maps_stale_if_any_closure(this: *mut Self, condition: impl Fn(MapRef) -> bool + Copy) -> bool {
        if !(*this).any_map_is_unstable {
            return false;
        }
        let mut begin = ZoneCompactSet::<MapRef>::begin(&raw const (*this).possible_maps);
        let end = ZoneCompactSet::<MapRef>::end(&raw const (*this).possible_maps);
        while begin.ne(end) {
            let map = begin.deref();
            if condition(map) {
                (*this).maps_are_stale = true;
                return true;
            }
            ZoneCompactSetConstIterator::inc(&raw mut begin);
        }
        false
    }

    #[inline]
    pub unsafe fn mark_maps_stale_if_any_clear_unstable_node_aspects_for_elements_transition_closure(
        this: *mut Self,
        condition: *const KnownNodeAspectsClearUnstableNodeAspectsForElementsTransitionClosure,
    ) -> bool {
        if !(*this).any_map_is_unstable {
            return false;
        }
        let mut begin = ZoneCompactSet::<MapRef>::begin(&raw const (*this).possible_maps);
        let end = ZoneCompactSet::<MapRef>::end(&raw const (*this).possible_maps);
        while begin.ne(end) {
            let map = begin.deref();
            if KnownNodeAspectsClearUnstableNodeAspectsForElementsTransitionClosure::call(condition, map) {
                (*this).maps_are_stale = true;
                return true;
            }
            ZoneCompactSetConstIterator::inc(&raw mut begin);
        }
        false
    }
}

impl KNAPool {
    #[inline]
    pub unsafe fn make_bool(
        this: *mut Self,
        args: *const KnownNodeAspects,
        args_2: *mut bool,
        args_3: *mut *mut LoopEffects,
    ) -> unique_ptr<KnownNodeAspects, KnownNodeAspectsDeleter> {
        let mem: *mut rt::c_void;
        if !(*this).free_kna.is_null() {
            mem = (*this).free_kna as *mut rt::c_void;
            (*this).free_kna = (*(*this).free_kna).next;
        } else {
            mem = Zone::allocate((*this).zone, size_of::<KnownNodeAspects>());
        }
        let p = mem as *mut KnownNodeAspects;
        KnownNodeAspects::construct_with_other(p, args, *args_2, *args_3);
        unique_ptr::with_p(p)
    }

    #[inline]
    pub unsafe fn make_known_node_aspects(
        this: *mut Self,
        args: *const KnownNodeAspects,
    ) -> unique_ptr<KnownNodeAspects, KnownNodeAspectsDeleter> {
        let mem: *mut rt::c_void;
        if !(*this).free_kna.is_null() {
            mem = (*this).free_kna as *mut rt::c_void;
            (*this).free_kna = (*(*this).free_kna).next;
        } else {
            mem = Zone::allocate((*this).zone, size_of::<KnownNodeAspects>());
        }
        let p = mem as *mut KnownNodeAspects;
        KnownNodeAspects::construct_copy(p, args);
        unique_ptr::with_p(p)
    }

    #[inline]
    pub unsafe fn make_kna_pool(
        this: *mut Self,
        args: *mut *mut Self,
    ) -> unique_ptr<KnownNodeAspects, KnownNodeAspectsDeleter> {
        let mem: *mut rt::c_void;
        if !(*this).free_kna.is_null() {
            mem = (*this).free_kna as *mut rt::c_void;
            (*this).free_kna = (*(*this).free_kna).next;
        } else {
            mem = Zone::allocate((*this).zone, size_of::<KnownNodeAspects>());
        }
        let p = mem as *mut KnownNodeAspects;
        KnownNodeAspects::construct(p, *args);
        unique_ptr::with_p(p)
    }
}

impl KnownNodeAspects {
    #[inline]
    pub unsafe fn mark_maps_stale_if_any_closure(this: *mut Self, condition: impl Fn(MapRef) -> bool + Copy) -> bool {
        if !(*this).side_effects_require_invalidation {
            return false;
        }
        let mut any_stale = false;
        KnaMap::<*mut ValueNode, NodeInfo, 8, 9>::mutate_values_closure(&raw mut (*this).node_infos, {
            let any_stale = &raw mut any_stale;
            move |_: *mut ValueNode, info: *mut NodeInfo| {
                *any_stale |= NodeInfo::mark_maps_stale_if_any_closure(info, condition);
            }
        });
        any_stale
    }

    #[inline]
    pub unsafe fn mark_maps_stale_if_any_clear_unstable_node_aspects_for_elements_transition_closure(
        this: *mut Self,
        condition: *const KnownNodeAspectsClearUnstableNodeAspectsForElementsTransitionClosure,
    ) -> bool {
        if !(*this).side_effects_require_invalidation {
            return false;
        }
        let mut any_stale = false;
        KnaMap::<*mut ValueNode, NodeInfo, 8, 9>::mutate_values_closure(&raw mut (*this).node_infos, {
            let any_stale = &raw mut any_stale;
            move |_: *mut ValueNode, info: *mut NodeInfo| {
                *any_stale |=
                    NodeInfo::mark_maps_stale_if_any_clear_unstable_node_aspects_for_elements_transition_closure(
                        info, condition,
                    );
            }
        });
        any_stale
    }

    #[inline]
    pub unsafe fn find_expression_check_homomorphic_map(
        this: *mut Self,
        hash: u32,
        inputs: *mut array<*mut ValueNode, 1>,
        args: *mut NameRef,
        args_2: *mut WeakHomomorphicFixedArrayRef,
        args_3: *mut i32,
        args_4: *mut CheckType,
    ) -> *mut CheckHomomorphicMap {
        let it =
            KnaMap::<u32, AvailableExpression, 8, 9>::find(&raw const (*this).available_expressions, &raw const hash);
        if KnaMapConstIteratorAvailableExpression::eq(
            &raw const it,
            &KnaMap::<u32, AvailableExpression, 8, 9>::end(&raw const (*this).available_expressions),
        ) {
            return std::ptr::null_mut::<CheckHomomorphicMap>();
        }
        let candidate = (*KnaMapConstIteratorAvailableExpression::arrow(&raw const it)).second.node;
        if NodeBase::is::<{ NodeBase::OPCODE_OF_IDENTITY as u16 }>(candidate) {
            // This expression was removed from the graph. Do not reuse it.
            KnaMap::<u32, AvailableExpression, 8, 9>::erase(&raw mut (*this).available_expressions, &raw const hash);
            return std::ptr::null_mut::<CheckHomomorphicMap>();
        }
        let sanity_check = NodeBase::is::<{ NodeBase::OPCODE_OF_CHECK_HOMOMORPHIC_MAP as u16 }>(candidate)
            && NodeBase::input_count(candidate) as usize == (*inputs).size();
        let epoch_check = !Node::needs_epoch_check(FIND_EXPRESSION_OP_CHECK_HOMOMORPHIC_MAP)
            || (*this).effect_epoch
                <= (*KnaMapConstIteratorAvailableExpression::arrow(&raw const it)).second.effect_epoch;
        if sanity_check && epoch_check {
            if eq::<
                *const tuple_4<NameRef, WeakHomomorphicFixedArrayRef, i32, CheckType>,
                *const tuple_4<*mut NameRef, *mut WeakHomomorphicFixedArrayRef, *mut i32, *mut CheckType>,
                4,
                tuple_4<NameRef, WeakHomomorphicFixedArrayRef, i32, CheckType>,
                tuple_4<*mut NameRef, *mut WeakHomomorphicFixedArrayRef, *mut i32, *mut CheckType>,
                (),
                (),
                (),
            >(
                &CheckHomomorphicMap::options(candidate as *const CheckHomomorphicMap),
                &forward_as_tuple_6::<*mut NameRef, *mut WeakHomomorphicFixedArrayRef, *mut i32, *mut CheckType>(
                    args, args_2, args_3, args_4,
                ),
            ) {
                let mut i: i32 = 0;
                for inp in rt::each(
                    array::<*mut ValueNode, 1>::begin_mut(inputs).__i,
                    array::<*mut ValueNode, 1>::end_mut(inputs).__i,
                ) {
                    if ValueNode::unwrap_identities_mut(*inp)
                        != ValueNode::unwrap_identities_mut(NodeBase::input_mut(candidate, i).node())
                    {
                        break;
                    }
                    i = i.wrapping_add(1);
                }
                if i as usize == (*inputs).size() {
                    return candidate as *mut CheckHomomorphicMap;
                }
            }
        }
        if !epoch_check {
            KnaMap::<u32, AvailableExpression, 8, 9>::erase(&raw mut (*this).available_expressions, &raw const hash);
        }
        std::ptr::null_mut::<CheckHomomorphicMap>()
    }

    #[inline]
    pub unsafe fn find_expression_float64_to_silenced_float64(
        this: *mut Self,
        hash: u32,
        inputs: *mut array<*mut ValueNode, 1>,
    ) -> *mut Float64ToSilencedFloat64 {
        let it =
            KnaMap::<u32, AvailableExpression, 8, 9>::find(&raw const (*this).available_expressions, &raw const hash);
        if KnaMapConstIteratorAvailableExpression::eq(
            &raw const it,
            &KnaMap::<u32, AvailableExpression, 8, 9>::end(&raw const (*this).available_expressions),
        ) {
            return std::ptr::null_mut::<Float64ToSilencedFloat64>();
        }
        let candidate = (*KnaMapConstIteratorAvailableExpression::arrow(&raw const it)).second.node;
        if NodeBase::is::<{ NodeBase::OPCODE_OF_IDENTITY as u16 }>(candidate) {
            // This expression was removed from the graph. Do not reuse it.
            KnaMap::<u32, AvailableExpression, 8, 9>::erase(&raw mut (*this).available_expressions, &raw const hash);
            return std::ptr::null_mut::<Float64ToSilencedFloat64>();
        }
        let sanity_check = NodeBase::is::<{ NodeBase::OPCODE_OF_FLOAT64_TO_SILENCED_FLOAT64 as u16 }>(candidate)
            && NodeBase::input_count(candidate) as usize == (*inputs).size();
        let epoch_check = true;
        if sanity_check && epoch_check {
            if eq::<tuple_0, tuple_0, 0, tuple_0, tuple_0, (), (), ()>(
                Float64ToSilencedFloat64::options(candidate as *const Float64ToSilencedFloat64),
                forward_as_tuple(),
            ) {
                let mut i: i32 = 0;
                for inp in rt::each(
                    array::<*mut ValueNode, 1>::begin_mut(inputs).__i,
                    array::<*mut ValueNode, 1>::end_mut(inputs).__i,
                ) {
                    if ValueNode::unwrap_identities_mut(*inp)
                        != ValueNode::unwrap_identities_mut(NodeBase::input_mut(candidate, i).node())
                    {
                        break;
                    }
                    i = i.wrapping_add(1);
                }
                if i as usize == (*inputs).size() {
                    return candidate as *mut Float64ToSilencedFloat64;
                }
            }
        }
        if !epoch_check {
            KnaMap::<u32, AvailableExpression, 8, 9>::erase(&raw mut (*this).available_expressions, &raw const hash);
        }
        std::ptr::null_mut::<Float64ToSilencedFloat64>()
    }

    #[inline]
    pub unsafe fn find_expression_get_continuation_preserved_embedder_data(
        this: *mut Self,
        hash: u32,
        inputs: *mut array_0_2<*mut ValueNode>,
    ) -> *mut GetContinuationPreservedEmbedderData {
        let it =
            KnaMap::<u32, AvailableExpression, 8, 9>::find(&raw const (*this).available_expressions, &raw const hash);
        if KnaMapConstIteratorAvailableExpression::eq(
            &raw const it,
            &KnaMap::<u32, AvailableExpression, 8, 9>::end(&raw const (*this).available_expressions),
        ) {
            return std::ptr::null_mut::<GetContinuationPreservedEmbedderData>();
        }
        let candidate = (*KnaMapConstIteratorAvailableExpression::arrow(&raw const it)).second.node;
        if NodeBase::is::<{ NodeBase::OPCODE_OF_IDENTITY as u16 }>(candidate) {
            // This expression was removed from the graph. Do not reuse it.
            KnaMap::<u32, AvailableExpression, 8, 9>::erase(&raw mut (*this).available_expressions, &raw const hash);
            return std::ptr::null_mut::<GetContinuationPreservedEmbedderData>();
        }
        let sanity_check =
            NodeBase::is::<{ NodeBase::OPCODE_OF_GET_CONTINUATION_PRESERVED_EMBEDDER_DATA as u16 }>(candidate)
                && NodeBase::input_count(candidate) as usize == (*inputs).size();
        let epoch_check = !Node::needs_epoch_check(FIND_EXPRESSION_OP_GET_CONTINUATION_PRESERVED_EMBEDDER_DATA)
            || (*this).effect_epoch
                <= (*KnaMapConstIteratorAvailableExpression::arrow(&raw const it)).second.effect_epoch;
        if sanity_check && epoch_check {
            if eq::<tuple_0, tuple_0, 0, tuple_0, tuple_0, (), (), ()>(NodeBase::options(candidate), forward_as_tuple())
            {
                let mut i: i32 = 0;
                for inp in rt::each(
                    array_0_2::<*mut ValueNode>::begin(inputs).__i,
                    array_0_2::<*mut ValueNode>::end(inputs).__i,
                ) {
                    if ValueNode::unwrap_identities_mut(*inp)
                        != ValueNode::unwrap_identities_mut(NodeBase::input_mut(candidate, i).node())
                    {
                        break;
                    }
                    i = i.wrapping_add(1);
                }
                if i as usize == (*inputs).size() {
                    return candidate as *mut GetContinuationPreservedEmbedderData;
                }
            }
        }
        if !epoch_check {
            KnaMap::<u32, AvailableExpression, 8, 9>::erase(&raw mut (*this).available_expressions, &raw const hash);
        }
        std::ptr::null_mut::<GetContinuationPreservedEmbedderData>()
    }

    #[inline]
    pub unsafe fn find_expression_new_cons_string(
        this: *mut Self,
        hash: u32,
        inputs: *mut array<*mut ValueNode, 3>,
    ) -> *mut NewConsString {
        let it =
            KnaMap::<u32, AvailableExpression, 8, 9>::find(&raw const (*this).available_expressions, &raw const hash);
        if KnaMapConstIteratorAvailableExpression::eq(
            &raw const it,
            &KnaMap::<u32, AvailableExpression, 8, 9>::end(&raw const (*this).available_expressions),
        ) {
            return std::ptr::null_mut::<NewConsString>();
        }
        let candidate = (*KnaMapConstIteratorAvailableExpression::arrow(&raw const it)).second.node;
        if NodeBase::is::<{ NodeBase::OPCODE_OF_IDENTITY as u16 }>(candidate) {
            // This expression was removed from the graph. Do not reuse it.
            KnaMap::<u32, AvailableExpression, 8, 9>::erase(&raw mut (*this).available_expressions, &raw const hash);
            return std::ptr::null_mut::<NewConsString>();
        }
        let sanity_check = NodeBase::is::<{ NodeBase::OPCODE_OF_NEW_CONS_STRING as u16 }>(candidate)
            && NodeBase::input_count(candidate) as usize == array::<*mut ValueNode, 3>::size_2(inputs);
        let epoch_check = true;
        if sanity_check && epoch_check {
            if eq::<tuple_0, tuple_0, 0, tuple_0, tuple_0, (), (), ()>(NodeBase::options(candidate), forward_as_tuple())
            {
                let mut i: i32 = 0;
                for inp in rt::each(
                    array::<*mut ValueNode, 3>::begin_mut(inputs).__i,
                    array::<*mut ValueNode, 3>::end_mut(inputs).__i,
                ) {
                    if ValueNode::unwrap_identities_mut(*inp)
                        != ValueNode::unwrap_identities_mut(NodeBase::input_mut(candidate, i).node())
                    {
                        break;
                    }
                    i = i.wrapping_add(1);
                }
                if i as usize == array::<*mut ValueNode, 3>::size_2(inputs) {
                    return candidate as *mut NewConsString;
                }
            }
        }
        if !epoch_check {
            KnaMap::<u32, AvailableExpression, 8, 9>::erase(&raw mut (*this).available_expressions, &raw const hash);
        }
        std::ptr::null_mut::<NewConsString>()
    }
}

pub const FIND_EXPRESSION_OP_LOAD_UNSIGNED_INT_CONSTANT_TYPED_ARRAY_ELEMENT: Opcode =
    NodeBase::OPCODE_OF_LOAD_UNSIGNED_INT_CONSTANT_TYPED_ARRAY_ELEMENT;

pub const FIND_EXPRESSION_OP_STRING_INDEX_OF: Opcode = NodeBase::OPCODE_OF_STRING_INDEX_OF;

pub const FIND_EXPRESSION_OP_LOAD_DATA_VIEW_BYTE_LENGTH: Opcode = NodeBase::OPCODE_OF_LOAD_DATA_VIEW_BYTE_LENGTH;

pub const FIND_EXPRESSION_OP_STRING_LENGTH: Opcode = NodeBase::OPCODE_OF_STRING_LENGTH;

pub const FIND_EXPRESSION_OP_LOAD_CONTEXT_SLOT_NO_CELLS: Opcode = NodeBase::OPCODE_OF_LOAD_CONTEXT_SLOT_NO_CELLS;

pub const FIND_EXPRESSION_OP_LOAD_SIGNED_INT_CONSTANT_TYPED_ARRAY_ELEMENT: Opcode =
    NodeBase::OPCODE_OF_LOAD_SIGNED_INT_CONSTANT_TYPED_ARRAY_ELEMENT;

pub const FIND_EXPRESSION_OP_ASSUME_MAP: Opcode = NodeBase::OPCODE_OF_ASSUME_MAP;

pub const FIND_EXPRESSION_OP_OBJECT_IS_ARRAY: Opcode = NodeBase::OPCODE_OF_OBJECT_IS_ARRAY;

pub const FIND_EXPRESSION_OP_BUILTIN_STRING_PROTOTYPE_CHAR_CODE_OR_CODE_POINT_AT: Opcode =
    NodeBase::OPCODE_OF_BUILTIN_STRING_PROTOTYPE_CHAR_CODE_OR_CODE_POINT_AT;

pub const FIND_EXPRESSION_OP_LOAD_SIGNED_INT_TYPED_ARRAY_ELEMENT: Opcode =
    NodeBase::OPCODE_OF_LOAD_SIGNED_INT_TYPED_ARRAY_ELEMENT;

pub const FIND_EXPRESSION_OP_STRING_SLICE: Opcode = NodeBase::OPCODE_OF_STRING_SLICE;

pub const FIND_EXPRESSION_OP_CHECK_MAGLEV_TYPE: Opcode = NodeBase::OPCODE_OF_CHECK_MAGLEV_TYPE;

pub const FIND_EXPRESSION_OP_LOAD_UINT32_DATA_VIEW_ELEMENT: Opcode = NodeBase::OPCODE_OF_LOAD_UINT32_DATA_VIEW_ELEMENT;

pub const FIND_EXPRESSION_OP_CHECK_TYPED_ARRAY_VALID: Opcode = NodeBase::OPCODE_OF_CHECK_TYPED_ARRAY_VALID;

pub const FIND_EXPRESSION_OP_CHECK_HOMOMORPHIC_MAP: Opcode = NodeBase::OPCODE_OF_CHECK_HOMOMORPHIC_MAP;

pub const FIND_EXPRESSION_OP_LOAD_FIXED_ARRAY_ELEMENT: Opcode = NodeBase::OPCODE_OF_LOAD_FIXED_ARRAY_ELEMENT;

pub const FIND_EXPRESSION_OP_LOAD_INT32_DATA_VIEW_ELEMENT: Opcode = NodeBase::OPCODE_OF_LOAD_INT32_DATA_VIEW_ELEMENT;

pub const FIND_EXPRESSION_OP_LOAD_FIXED_DOUBLE_ARRAY_ELEMENT: Opcode =
    NodeBase::OPCODE_OF_LOAD_FIXED_DOUBLE_ARRAY_ELEMENT;

pub const FIND_EXPRESSION_OP_LOAD_DOUBLE_TYPED_ARRAY_ELEMENT: Opcode =
    NodeBase::OPCODE_OF_LOAD_DOUBLE_TYPED_ARRAY_ELEMENT;

pub const FIND_EXPRESSION_OP_STRING_AT: Opcode = NodeBase::OPCODE_OF_STRING_AT;

pub const FIND_EXPRESSION_OP_CHECK_CACHE_INDICES_NOT_CLEARED: Opcode =
    NodeBase::OPCODE_OF_CHECK_CACHE_INDICES_NOT_CLEARED;

pub const FIND_EXPRESSION_OP_WEAK_MAP_PROTOTYPE_GET: Opcode = NodeBase::OPCODE_OF_WEAK_MAP_PROTOTYPE_GET;

pub const FIND_EXPRESSION_OP_CHECK_MAPS_WITH_ALREADY_LOADED_MAP: Opcode =
    NodeBase::OPCODE_OF_CHECK_MAPS_WITH_ALREADY_LOADED_MAP;

pub const FIND_EXPRESSION_OP_STRING_SUBSTRING: Opcode = NodeBase::OPCODE_OF_STRING_SUBSTRING;

pub const FIND_EXPRESSION_OP_LOAD_CONTEXT_SLOT: Opcode = NodeBase::OPCODE_OF_LOAD_CONTEXT_SLOT;

pub const FIND_EXPRESSION_OP_LOAD_INT32: Opcode = NodeBase::OPCODE_OF_LOAD_INT32;

pub const FIND_EXPRESSION_OP_LOAD_DATA_VIEW_DATA_POINTER: Opcode = NodeBase::OPCODE_OF_LOAD_DATA_VIEW_DATA_POINTER;

pub const FIND_EXPRESSION_OP_LOAD_HOLEY_FIXED_DOUBLE_ARRAY_ELEMENT: Opcode =
    NodeBase::OPCODE_OF_LOAD_HOLEY_FIXED_DOUBLE_ARRAY_ELEMENT;

pub const FIND_EXPRESSION_OP_LOAD_ENUM_CACHE_LENGTH: Opcode = NodeBase::OPCODE_OF_LOAD_ENUM_CACHE_LENGTH;

pub const FIND_EXPRESSION_OP_LOAD_TAGGED_FIELD: Opcode = NodeBase::OPCODE_OF_LOAD_TAGGED_FIELD;

pub const FIND_EXPRESSION_OP_LOAD_UNSIGNED_INT_TYPED_ARRAY_ELEMENT: Opcode =
    NodeBase::OPCODE_OF_LOAD_UNSIGNED_INT_TYPED_ARRAY_ELEMENT;

pub const FIND_EXPRESSION_OP_LOAD_DOUBLE_CONSTANT_TYPED_ARRAY_ELEMENT: Opcode =
    NodeBase::OPCODE_OF_LOAD_DOUBLE_CONSTANT_TYPED_ARRAY_ELEMENT;

pub const FIND_EXPRESSION_OP_LOAD_FLOAT64: Opcode = NodeBase::OPCODE_OF_LOAD_FLOAT64;

pub const FIND_EXPRESSION_OP_LOAD_TAGGED_FIELD_BY_FIELD_INDEX: Opcode =
    NodeBase::OPCODE_OF_LOAD_TAGGED_FIELD_BY_FIELD_INDEX;

pub const FIND_EXPRESSION_OP_LOAD_TYPED_ARRAY_LENGTH: Opcode = NodeBase::OPCODE_OF_LOAD_TYPED_ARRAY_LENGTH;

pub const FIND_EXPRESSION_OP_MAP_PROTOTYPE_GET_INT32_KEY: Opcode = NodeBase::OPCODE_OF_MAP_PROTOTYPE_GET_INT32_KEY;

pub const FIND_EXPRESSION_OP_GET_CONTINUATION_PRESERVED_EMBEDDER_DATA: Opcode =
    NodeBase::OPCODE_OF_GET_CONTINUATION_PRESERVED_EMBEDDER_DATA;

pub const FIND_EXPRESSION_OP_LOAD_DOUBLE_DATA_VIEW_ELEMENT: Opcode = NodeBase::OPCODE_OF_LOAD_DOUBLE_DATA_VIEW_ELEMENT;

pub const ADD_EXPRESSION_OP_FLOAT64_ROUND_TO_FLOAT32: Opcode = NodeBase::OPCODE_OF_FLOAT64_ROUND_TO_FLOAT32;

pub const ADD_EXPRESSION_OP_HOLEY_FLOAT64_TO_TAGGED: Opcode = NodeBase::OPCODE_OF_HOLEY_FLOAT64_TO_TAGGED;

pub const ADD_EXPRESSION_OP_INT32_COUNT_LEADING_ZEROS: Opcode = NodeBase::OPCODE_OF_INT32_COUNT_LEADING_ZEROS;

pub const ADD_EXPRESSION_OP_CHECK_DETECTABLE_CALLABLE: Opcode = NodeBase::OPCODE_OF_CHECK_DETECTABLE_CALLABLE;

pub const ADD_EXPRESSION_OP_INT32_BITWISE_AND: Opcode = NodeBase::OPCODE_OF_INT32_BITWISE_AND;

pub const ADD_EXPRESSION_OP_UNSAFE_SMI_TAG_FLOAT64: Opcode = NodeBase::OPCODE_OF_UNSAFE_SMI_TAG_FLOAT64;

pub const ADD_EXPRESSION_OP_CHECK_HEAP_OBJECT: Opcode = NodeBase::OPCODE_OF_CHECK_HEAP_OBJECT;

pub const ADD_EXPRESSION_OP_INT32_MULTIPLY: Opcode = NodeBase::OPCODE_OF_INT32_MULTIPLY;

pub const ADD_EXPRESSION_OP_INT32_TO_BOOLEAN: Opcode = NodeBase::OPCODE_OF_INT32_TO_BOOLEAN;

pub const ADD_EXPRESSION_OP_LOAD_UNSIGNED_INT_CONSTANT_TYPED_ARRAY_ELEMENT: Opcode =
    NodeBase::OPCODE_OF_LOAD_UNSIGNED_INT_CONSTANT_TYPED_ARRAY_ELEMENT;

pub const ADD_EXPRESSION_OP_ASSERT_INT32: Opcode = NodeBase::OPCODE_OF_ASSERT_INT32;

pub const ADD_EXPRESSION_OP_TRUNCATE_HOLEY_FLOAT64_TO_INT32: Opcode =
    NodeBase::OPCODE_OF_TRUNCATE_HOLEY_FLOAT64_TO_INT32;

pub const ADD_EXPRESSION_OP_NEW_CONS_STRING: Opcode = NodeBase::OPCODE_OF_NEW_CONS_STRING;

pub const ADD_EXPRESSION_OP_TO_BOOLEAN: Opcode = NodeBase::OPCODE_OF_TO_BOOLEAN;

pub const ADD_EXPRESSION_OP_CHECKED_NUMBER_TO_FLOAT64: Opcode = NodeBase::OPCODE_OF_CHECKED_NUMBER_TO_FLOAT64;

pub const ADD_EXPRESSION_OP_INT32_BITWISE_XOR: Opcode = NodeBase::OPCODE_OF_INT32_BITWISE_XOR;

pub const ADD_EXPRESSION_OP_UNWRAP_STRING_WRAPPER: Opcode = NodeBase::OPCODE_OF_UNWRAP_STRING_WRAPPER;

pub const ADD_EXPRESSION_OP_CHECKED_NUMBER_TO_INT32: Opcode = NodeBase::OPCODE_OF_CHECKED_NUMBER_TO_INT32;

pub const ADD_EXPRESSION_OP_UNSAFE_SMI_TAG_INT32: Opcode = NodeBase::OPCODE_OF_UNSAFE_SMI_TAG_INT32;

pub const ADD_EXPRESSION_OP_SMI_TO_STRING: Opcode = NodeBase::OPCODE_OF_SMI_TO_STRING;

pub const ADD_EXPRESSION_OP_BIGINT_COMPARE: Opcode = NodeBase::OPCODE_OF_BIGINT_COMPARE;

pub const ADD_EXPRESSION_OP_STRING_INDEX_OF: Opcode = NodeBase::OPCODE_OF_STRING_INDEX_OF;

pub const ADD_EXPRESSION_OP_TAGGED_EQUAL: Opcode = NodeBase::OPCODE_OF_TAGGED_EQUAL;

pub const ADD_EXPRESSION_OP_CHECK_NOT_UNDEFINED: Opcode = NodeBase::OPCODE_OF_CHECK_NOT_UNDEFINED;

pub const ADD_EXPRESSION_OP_UNSAFE_SMI_UNTAG: Opcode = NodeBase::OPCODE_OF_UNSAFE_SMI_UNTAG;

pub const ADD_EXPRESSION_OP_CHECKED_FLOAT64_TO_INT32: Opcode = NodeBase::OPCODE_OF_CHECKED_FLOAT64_TO_INT32;

pub const ADD_EXPRESSION_OP_FLOAT64_IEEE754_UNARY: Opcode = NodeBase::OPCODE_OF_FLOAT64_IEEE754_UNARY;

pub const ADD_EXPRESSION_OP_CHECK_STRING_OR_ODDBALL: Opcode = NodeBase::OPCODE_OF_CHECK_STRING_OR_ODDBALL;

pub const ADD_EXPRESSION_OP_FLOAT64_SPECULATE_SAFE_ADD: Opcode = NodeBase::OPCODE_OF_FLOAT64_SPECULATE_SAFE_ADD;

pub const ADD_EXPRESSION_OP_CHANGE_INT32_TO_FLOAT64: Opcode = NodeBase::OPCODE_OF_CHANGE_INT32_TO_FLOAT64;

pub const ADD_EXPRESSION_OP_FLOAT64_EXPONENTIATE: Opcode = NodeBase::OPCODE_OF_FLOAT64_EXPONENTIATE;

pub const ADD_EXPRESSION_OP_INT32_BITWISE_OR: Opcode = NodeBase::OPCODE_OF_INT32_BITWISE_OR;

pub const ADD_EXPRESSION_OP_CHECKED_HOLEY_FLOAT64_TO_SMI_SIZED_INT32: Opcode =
    NodeBase::OPCODE_OF_CHECKED_HOLEY_FLOAT64_TO_SMI_SIZED_INT32;

pub const ADD_EXPRESSION_OP_THROW_SUPER_ALREADY_CALLED_IF_NOT_TDZ_HOLE: Opcode =
    NodeBase::OPCODE_OF_THROW_SUPER_ALREADY_CALLED_IF_NOT_TDZ_HOLE;

pub const ADD_EXPRESSION_OP_THROW_REFERENCE_ERROR_IF_TDZ_HOLE: Opcode =
    NodeBase::OPCODE_OF_THROW_REFERENCE_ERROR_IF_TDZ_HOLE;

pub const ADD_EXPRESSION_OP_INT_PTR_TO_BOOLEAN: Opcode = NodeBase::OPCODE_OF_INT_PTR_TO_BOOLEAN;

pub const ADD_EXPRESSION_OP_TRUNCATE_CHECKED_NUMBER_OR_ODDBALL_TO_INT32: Opcode =
    NodeBase::OPCODE_OF_TRUNCATE_CHECKED_NUMBER_OR_ODDBALL_TO_INT32;

pub const ADD_EXPRESSION_OP_CHECKED_SMI_SIZED_INT32: Opcode = NodeBase::OPCODE_OF_CHECKED_SMI_SIZED_INT32;

pub const ADD_EXPRESSION_OP_CHECK_DYNAMIC_VALUE: Opcode = NodeBase::OPCODE_OF_CHECK_DYNAMIC_VALUE;

pub const ADD_EXPRESSION_OP_INT32_MULTIPLY_WITH_OVERFLOW: Opcode = NodeBase::OPCODE_OF_INT32_MULTIPLY_WITH_OVERFLOW;

pub const ADD_EXPRESSION_OP_STRING_EQUAL: Opcode = NodeBase::OPCODE_OF_STRING_EQUAL;

pub const ADD_EXPRESSION_OP_ASSERT_RANGE_INT32: Opcode = NodeBase::OPCODE_OF_ASSERT_RANGE_INT32;

pub const ADD_EXPRESSION_OP_FLOAT64_SAME_VALUE: Opcode = NodeBase::OPCODE_OF_FLOAT64_SAME_VALUE;

pub const ADD_EXPRESSION_OP_TEST_UNDETECTABLE: Opcode = NodeBase::OPCODE_OF_TEST_UNDETECTABLE;

pub const ADD_EXPRESSION_OP_CHECK_INSTANCE_TYPE: Opcode = NodeBase::OPCODE_OF_CHECK_INSTANCE_TYPE;

pub const ADD_EXPRESSION_OP_CHECKED_SMI_UNTAG: Opcode = NodeBase::OPCODE_OF_CHECKED_SMI_UNTAG;

pub const ADD_EXPRESSION_OP_CHECK_HOLEY_FLOAT64_NOT_HOLE_OR_UNDEFINED: Opcode =
    NodeBase::OPCODE_OF_CHECK_HOLEY_FLOAT64_NOT_HOLE_OR_UNDEFINED;

pub const ADD_EXPRESSION_OP_LOAD_DATA_VIEW_BYTE_LENGTH: Opcode = NodeBase::OPCODE_OF_LOAD_DATA_VIEW_BYTE_LENGTH;

pub const ADD_EXPRESSION_OP_FLOAT64_ROUND: Opcode = NodeBase::OPCODE_OF_FLOAT64_ROUND;

pub const ADD_EXPRESSION_OP_INT32_DIVIDE: Opcode = NodeBase::OPCODE_OF_INT32_DIVIDE;

pub const ADD_EXPRESSION_OP_CHECKED_HOLEY_FLOAT64_TO_UINT32: Opcode =
    NodeBase::OPCODE_OF_CHECKED_HOLEY_FLOAT64_TO_UINT32;

pub const ADD_EXPRESSION_OP_CONVERT_HOLE_TO_UNDEFINED: Opcode = NodeBase::OPCODE_OF_CONVERT_HOLE_TO_UNDEFINED;

pub const ADD_EXPRESSION_OP_FLOAT64_SUBTRACT: Opcode = NodeBase::OPCODE_OF_FLOAT64_SUBTRACT;

pub const ADD_EXPRESSION_OP_CHECK_VALUE: Opcode = NodeBase::OPCODE_OF_CHECK_VALUE;

pub const ADD_EXPRESSION_OP_NUMBER_TO_STRING: Opcode = NodeBase::OPCODE_OF_NUMBER_TO_STRING;

pub const ADD_EXPRESSION_OP_FLOAT64_TO_TAGGED: Opcode = NodeBase::OPCODE_OF_FLOAT64_TO_TAGGED;

pub const ADD_EXPRESSION_OP_TAGGED_NOT_EQUAL: Opcode = NodeBase::OPCODE_OF_TAGGED_NOT_EQUAL;

pub const ADD_EXPRESSION_OP_UINT32_TO_UINT8_CLAMPED: Opcode = NodeBase::OPCODE_OF_UINT32_TO_UINT8_CLAMPED;

pub const ADD_EXPRESSION_OP_CHECK_CONSTRUCT_RESULT: Opcode = NodeBase::OPCODE_OF_CHECK_CONSTRUCT_RESULT;

pub const ADD_EXPRESSION_OP_CHECK_JS_DATA_VIEW_BOUNDS: Opcode = NodeBase::OPCODE_OF_CHECK_JS_DATA_VIEW_BOUNDS;

pub const ADD_EXPRESSION_OP_BIGINT_BINARY_OPERATION: Opcode = NodeBase::OPCODE_OF_BIGINT_BINARY_OPERATION;

pub const ADD_EXPRESSION_OP_TRUNCATE_UNSAFE_NUMBER_AS_SAFE_INT_TO_INT32: Opcode =
    NodeBase::OPCODE_OF_TRUNCATE_UNSAFE_NUMBER_AS_SAFE_INT_TO_INT32;

pub const ADD_EXPRESSION_OP_INT32_NEGATE_WITH_OVERFLOW: Opcode = NodeBase::OPCODE_OF_INT32_NEGATE_WITH_OVERFLOW;

pub const ADD_EXPRESSION_OP_UNSAFE_SMI_TAG_HOLEY_FLOAT64: Opcode = NodeBase::OPCODE_OF_UNSAFE_SMI_TAG_HOLEY_FLOAT64;

pub const ADD_EXPRESSION_OP_CHECKED_UINT32_TO_INT32: Opcode = NodeBase::OPCODE_OF_CHECKED_UINT32_TO_INT32;

pub const ADD_EXPRESSION_OP_STRING_LENGTH: Opcode = NodeBase::OPCODE_OF_STRING_LENGTH;

pub const ADD_EXPRESSION_OP_CHECKED_HOLEY_FLOAT64_TO_FLOAT64: Opcode =
    NodeBase::OPCODE_OF_CHECKED_HOLEY_FLOAT64_TO_FLOAT64;

pub const ADD_EXPRESSION_OP_UNSAFE_NUMBER_OR_ODDBALL_TO_HOLEY_FLOAT64: Opcode =
    NodeBase::OPCODE_OF_UNSAFE_NUMBER_OR_ODDBALL_TO_HOLEY_FLOAT64;

pub const ADD_EXPRESSION_OP_LOAD_CONTEXT_SLOT_NO_CELLS: Opcode = NodeBase::OPCODE_OF_LOAD_CONTEXT_SLOT_NO_CELLS;

pub const ADD_EXPRESSION_OP_LOAD_SIGNED_INT_CONSTANT_TYPED_ARRAY_ELEMENT: Opcode =
    NodeBase::OPCODE_OF_LOAD_SIGNED_INT_CONSTANT_TYPED_ARRAY_ELEMENT;

pub const ADD_EXPRESSION_OP_UNSAFE_HOLEY_FLOAT64_TO_INT32: Opcode = NodeBase::OPCODE_OF_UNSAFE_HOLEY_FLOAT64_TO_INT32;

pub const ADD_EXPRESSION_OP_TRUNCATE_HOLEY_FLOAT64_AS_SAFE_INT_TO_INT32: Opcode =
    NodeBase::OPCODE_OF_TRUNCATE_HOLEY_FLOAT64_AS_SAFE_INT_TO_INT32;

pub const ADD_EXPRESSION_OP_CHECKED_SMI_TAG_FLOAT64: Opcode = NodeBase::OPCODE_OF_CHECKED_SMI_TAG_FLOAT64;

pub const ADD_EXPRESSION_OP_ASSUME_MAP: Opcode = NodeBase::OPCODE_OF_ASSUME_MAP;

pub const ADD_EXPRESSION_OP_OBJECT_IS_ARRAY: Opcode = NodeBase::OPCODE_OF_OBJECT_IS_ARRAY;

pub const ADD_EXPRESSION_OP_CHECKED_NUMBER_OR_ODDBALL_TO_UINT8_CLAMPED: Opcode =
    NodeBase::OPCODE_OF_CHECKED_NUMBER_OR_ODDBALL_TO_UINT8_CLAMPED;

pub const ADD_EXPRESSION_OP_INT32_BITWISE_NOT: Opcode = NodeBase::OPCODE_OF_INT32_BITWISE_NOT;

pub const ADD_EXPRESSION_OP_UNSAFE_SMI_TAG_UINT32: Opcode = NodeBase::OPCODE_OF_UNSAFE_SMI_TAG_UINT32;

pub const ADD_EXPRESSION_OP_INT32_DECREMENT: Opcode = NodeBase::OPCODE_OF_INT32_DECREMENT;

pub const ADD_EXPRESSION_OP_INT32_SUBTRACT: Opcode = NodeBase::OPCODE_OF_INT32_SUBTRACT;

pub const ADD_EXPRESSION_OP_BUILTIN_STRING_PROTOTYPE_CHAR_CODE_OR_CODE_POINT_AT: Opcode =
    NodeBase::OPCODE_OF_BUILTIN_STRING_PROTOTYPE_CHAR_CODE_OR_CODE_POINT_AT;

pub const ADD_EXPRESSION_OP_LOAD_SIGNED_INT_TYPED_ARRAY_ELEMENT: Opcode =
    NodeBase::OPCODE_OF_LOAD_SIGNED_INT_TYPED_ARRAY_ELEMENT;

pub const ADD_EXPRESSION_OP_STRING_SLICE: Opcode = NodeBase::OPCODE_OF_STRING_SLICE;

pub const ADD_EXPRESSION_OP_CHECK_MAGLEV_TYPE: Opcode = NodeBase::OPCODE_OF_CHECK_MAGLEV_TYPE;

pub const ADD_EXPRESSION_OP_CHECKED_NUMBER_OR_ODDBALL_TO_FLOAT64: Opcode =
    NodeBase::OPCODE_OF_CHECKED_NUMBER_OR_ODDBALL_TO_FLOAT64;

pub const ADD_EXPRESSION_OP_INT32_SHIFT_LEFT: Opcode = NodeBase::OPCODE_OF_INT32_SHIFT_LEFT;

pub const ADD_EXPRESSION_OP_INT32_SUBTRACT_WITH_OVERFLOW: Opcode = NodeBase::OPCODE_OF_INT32_SUBTRACT_WITH_OVERFLOW;

pub const ADD_EXPRESSION_OP_UNSAFE_NUMBER_OR_ODDBALL_TO_FLOAT64: Opcode =
    NodeBase::OPCODE_OF_UNSAFE_NUMBER_OR_ODDBALL_TO_FLOAT64;

pub const ADD_EXPRESSION_OP_STRING_CONCAT: Opcode = NodeBase::OPCODE_OF_STRING_CONCAT;

pub const ADD_EXPRESSION_OP_TRAP: Opcode = NodeBase::OPCODE_OF_TRAP;

pub const ADD_EXPRESSION_OP_LOAD_UINT32_DATA_VIEW_ELEMENT: Opcode = NodeBase::OPCODE_OF_LOAD_UINT32_DATA_VIEW_ELEMENT;

pub const ADD_EXPRESSION_OP_TO_BOOLEAN_LOGICAL_NOT: Opcode = NodeBase::OPCODE_OF_TO_BOOLEAN_LOGICAL_NOT;

pub const ADD_EXPRESSION_OP_FLOAT64_ABS: Opcode = NodeBase::OPCODE_OF_FLOAT64_ABS;

pub const ADD_EXPRESSION_OP_THROW_IF_NOT_CALLABLE: Opcode = NodeBase::OPCODE_OF_THROW_IF_NOT_CALLABLE;

pub const ADD_EXPRESSION_OP_CHECK_TYPED_ARRAY_VALID: Opcode = NodeBase::OPCODE_OF_CHECK_TYPED_ARRAY_VALID;

pub const ADD_EXPRESSION_OP_CHECK_HOMOMORPHIC_MAP: Opcode = NodeBase::OPCODE_OF_CHECK_HOMOMORPHIC_MAP;

pub const ADD_EXPRESSION_OP_CHECKED_SMI_DECREMENT: Opcode = NodeBase::OPCODE_OF_CHECKED_SMI_DECREMENT;

pub const ADD_EXPRESSION_OP_CHANGE_UINT32_TO_HOLEY_FLOAT64: Opcode = NodeBase::OPCODE_OF_CHANGE_UINT32_TO_HOLEY_FLOAT64;

pub const ADD_EXPRESSION_OP_INT_PTR_TO_NUMBER: Opcode = NodeBase::OPCODE_OF_INT_PTR_TO_NUMBER;

pub const ADD_EXPRESSION_OP_FLOAT64_COMPARE: Opcode = NodeBase::OPCODE_OF_FLOAT64_COMPARE;

pub const ADD_EXPRESSION_OP_LOAD_FIXED_ARRAY_ELEMENT: Opcode = NodeBase::OPCODE_OF_LOAD_FIXED_ARRAY_ELEMENT;

pub const ADD_EXPRESSION_OP_CHECK_NUMBER: Opcode = NodeBase::OPCODE_OF_CHECK_NUMBER;

pub const ADD_EXPRESSION_OP_CHECK_INT_PTR_IS_SMI: Opcode = NodeBase::OPCODE_OF_CHECK_INT_PTR_IS_SMI;

pub const ADD_EXPRESSION_OP_LOAD_INT32_DATA_VIEW_ELEMENT: Opcode = NodeBase::OPCODE_OF_LOAD_INT32_DATA_VIEW_ELEMENT;

pub const ADD_EXPRESSION_OP_LOAD_FIXED_DOUBLE_ARRAY_ELEMENT: Opcode =
    NodeBase::OPCODE_OF_LOAD_FIXED_DOUBLE_ARRAY_ELEMENT;

pub const ADD_EXPRESSION_OP_THROW_SUPER_NOT_CALLED_IF_TDZ_HOLE: Opcode =
    NodeBase::OPCODE_OF_THROW_SUPER_NOT_CALLED_IF_TDZ_HOLE;

pub const ADD_EXPRESSION_OP_CHECKED_OBJECT_TO_INDEX: Opcode = NodeBase::OPCODE_OF_CHECKED_OBJECT_TO_INDEX;

pub const ADD_EXPRESSION_OP_FLOAT64_DIVIDE: Opcode = NodeBase::OPCODE_OF_FLOAT64_DIVIDE;

pub const ADD_EXPRESSION_OP_INT32_MULTIPLY_OVERFLOWN_BITS: Opcode = NodeBase::OPCODE_OF_INT32_MULTIPLY_OVERFLOWN_BITS;

pub const ADD_EXPRESSION_OP_INT32_COMPARE: Opcode = NodeBase::OPCODE_OF_INT32_COMPARE;

pub const ADD_EXPRESSION_OP_UINT32_TO_NUMBER: Opcode = NodeBase::OPCODE_OF_UINT32_TO_NUMBER;

pub const ADD_EXPRESSION_OP_LOAD_DOUBLE_TYPED_ARRAY_ELEMENT: Opcode =
    NodeBase::OPCODE_OF_LOAD_DOUBLE_TYPED_ARRAY_ELEMENT;

pub const ADD_EXPRESSION_OP_STRING_AT: Opcode = NodeBase::OPCODE_OF_STRING_AT;

pub const ADD_EXPRESSION_OP_FLOAT64_MULTIPLY: Opcode = NodeBase::OPCODE_OF_FLOAT64_MULTIPLY;

pub const ADD_EXPRESSION_OP_TURBOFAN_STATIC_ASSERT: Opcode = NodeBase::OPCODE_OF_TURBOFAN_STATIC_ASSERT;

pub const ADD_EXPRESSION_OP_FLOAT64_MIN: Opcode = NodeBase::OPCODE_OF_FLOAT64_MIN;

pub const ADD_EXPRESSION_OP_FLOAT64_SQRT: Opcode = NodeBase::OPCODE_OF_FLOAT64_SQRT;

pub const ADD_EXPRESSION_OP_CHECK_CACHE_INDICES_NOT_CLEARED: Opcode =
    NodeBase::OPCODE_OF_CHECK_CACHE_INDICES_NOT_CLEARED;

pub const ADD_EXPRESSION_OP_GAP_MOVE: Opcode = NodeBase::OPCODE_OF_GAP_MOVE;

pub const ADD_EXPRESSION_OP_WEAK_MAP_PROTOTYPE_GET: Opcode = NodeBase::OPCODE_OF_WEAK_MAP_PROTOTYPE_GET;

pub const ADD_EXPRESSION_OP_CHECK_MAPS_WITH_ALREADY_LOADED_MAP: Opcode =
    NodeBase::OPCODE_OF_CHECK_MAPS_WITH_ALREADY_LOADED_MAP;

pub const ADD_EXPRESSION_OP_INT32_ADD: Opcode = NodeBase::OPCODE_OF_INT32_ADD;

pub const ADD_EXPRESSION_OP_CHECK_DERIVED_CONSTRUCT_RESULT: Opcode = NodeBase::OPCODE_OF_CHECK_DERIVED_CONSTRUCT_RESULT;

pub const ADD_EXPRESSION_OP_TRUNCATE_CHECKED_NUMBER_AS_SAFE_INT_TO_INT32: Opcode =
    NodeBase::OPCODE_OF_TRUNCATE_CHECKED_NUMBER_AS_SAFE_INT_TO_INT32;

pub const ADD_EXPRESSION_OP_TRUNCATE_FLOAT64_TO_INT32: Opcode = NodeBase::OPCODE_OF_TRUNCATE_FLOAT64_TO_INT32;

pub const ADD_EXPRESSION_OP_FLOAT64_TO_BOOLEAN: Opcode = NodeBase::OPCODE_OF_FLOAT64_TO_BOOLEAN;

pub const ADD_EXPRESSION_OP_STRING_SUBSTRING: Opcode = NodeBase::OPCODE_OF_STRING_SUBSTRING;

pub const ADD_EXPRESSION_OP_CHECK_SYMBOL: Opcode = NodeBase::OPCODE_OF_CHECK_SYMBOL;

pub const ADD_EXPRESSION_OP_HOLEY_FLOAT64_IS_UNDEFINED_OR_HOLE: Opcode =
    NodeBase::OPCODE_OF_HOLEY_FLOAT64_IS_UNDEFINED_OR_HOLE;

pub const ADD_EXPRESSION_OP_INT32_TO_NUMBER: Opcode = NodeBase::OPCODE_OF_INT32_TO_NUMBER;

pub const ADD_EXPRESSION_OP_LOAD_CONTEXT_SLOT: Opcode = NodeBase::OPCODE_OF_LOAD_CONTEXT_SLOT;

pub const ADD_EXPRESSION_OP_CHECKED_SMI_INCREMENT: Opcode = NodeBase::OPCODE_OF_CHECKED_SMI_INCREMENT;

pub const ADD_EXPRESSION_OP_CHECK_INT32_CONDITION: Opcode = NodeBase::OPCODE_OF_CHECK_INT32_CONDITION;

pub const ADD_EXPRESSION_OP_CHECK_NOT_HOLE: Opcode = NodeBase::OPCODE_OF_CHECK_NOT_HOLE;

pub const ADD_EXPRESSION_OP_CONSTANT_GAP_MOVE: Opcode = NodeBase::OPCODE_OF_CONSTANT_GAP_MOVE;

pub const ADD_EXPRESSION_OP_CHECK_STRING_OR_STRING_WRAPPER: Opcode = NodeBase::OPCODE_OF_CHECK_STRING_OR_STRING_WRAPPER;

pub const ADD_EXPRESSION_OP_CHECKED_INTERNALIZED_STRING: Opcode = NodeBase::OPCODE_OF_CHECKED_INTERNALIZED_STRING;

pub const ADD_EXPRESSION_OP_CHECK_VALUE_EQUALS_INT32: Opcode = NodeBase::OPCODE_OF_CHECK_VALUE_EQUALS_INT32;

pub const ADD_EXPRESSION_OP_INT32_MODULUS_WITH_OVERFLOW: Opcode = NodeBase::OPCODE_OF_INT32_MODULUS_WITH_OVERFLOW;

pub const ADD_EXPRESSION_OP_INT32_INCREMENT_WITH_OVERFLOW: Opcode = NodeBase::OPCODE_OF_INT32_INCREMENT_WITH_OVERFLOW;

pub const ADD_EXPRESSION_OP_LOAD_INT32: Opcode = NodeBase::OPCODE_OF_LOAD_INT32;

pub const ADD_EXPRESSION_OP_CHECK_TYPED_ARRAY_BOUNDS: Opcode = NodeBase::OPCODE_OF_CHECK_TYPED_ARRAY_BOUNDS;

pub const ADD_EXPRESSION_OP_TRUNCATE_FLOAT64_AS_SAFE_INT_TO_INT32: Opcode =
    NodeBase::OPCODE_OF_TRUNCATE_FLOAT64_AS_SAFE_INT_TO_INT32;

pub const ADD_EXPRESSION_OP_CHANGE_INT_PTR_TO_FLOAT64: Opcode = NodeBase::OPCODE_OF_CHANGE_INT_PTR_TO_FLOAT64;

pub const ADD_EXPRESSION_OP_CHECKED_SMI_TAG_UINT32: Opcode = NodeBase::OPCODE_OF_CHECKED_SMI_TAG_UINT32;

pub const ADD_EXPRESSION_OP_CHECKED_FLOAT64_TO_UINT32: Opcode = NodeBase::OPCODE_OF_CHECKED_FLOAT64_TO_UINT32;

pub const ADD_EXPRESSION_OP_LOAD_DATA_VIEW_DATA_POINTER: Opcode = NodeBase::OPCODE_OF_LOAD_DATA_VIEW_DATA_POINTER;

pub const ADD_EXPRESSION_OP_INITIAL_VALUE: Opcode = NodeBase::OPCODE_OF_INITIAL_VALUE;

pub const ADD_EXPRESSION_OP_FLOAT64_TO_UINT8_CLAMPED: Opcode = NodeBase::OPCODE_OF_FLOAT64_TO_UINT8_CLAMPED;

pub const ADD_EXPRESSION_OP_UNSAFE_SMI_TAG_INT_PTR: Opcode = NodeBase::OPCODE_OF_UNSAFE_SMI_TAG_INT_PTR;

pub const ADD_EXPRESSION_OP_CONS_STRING_MAP: Opcode = NodeBase::OPCODE_OF_CONS_STRING_MAP;

pub const ADD_EXPRESSION_OP_LOAD_HOLEY_FIXED_DOUBLE_ARRAY_ELEMENT: Opcode =
    NodeBase::OPCODE_OF_LOAD_HOLEY_FIXED_DOUBLE_ARRAY_ELEMENT;

pub const ADD_EXPRESSION_OP_LOAD_ENUM_CACHE_LENGTH: Opcode = NodeBase::OPCODE_OF_LOAD_ENUM_CACHE_LENGTH;

pub const ADD_EXPRESSION_OP_LOAD_TAGGED_FIELD: Opcode = NodeBase::OPCODE_OF_LOAD_TAGGED_FIELD;

pub const ADD_EXPRESSION_OP_LOAD_UNSIGNED_INT_TYPED_ARRAY_ELEMENT: Opcode =
    NodeBase::OPCODE_OF_LOAD_UNSIGNED_INT_TYPED_ARRAY_ELEMENT;

pub const ADD_EXPRESSION_OP_UNSAFE_NUMBER_TO_FLOAT64: Opcode = NodeBase::OPCODE_OF_UNSAFE_NUMBER_TO_FLOAT64;

pub const ADD_EXPRESSION_OP_LOAD_DOUBLE_CONSTANT_TYPED_ARRAY_ELEMENT: Opcode =
    NodeBase::OPCODE_OF_LOAD_DOUBLE_CONSTANT_TYPED_ARRAY_ELEMENT;

pub const ADD_EXPRESSION_OP_FLOAT64_TO_STRING: Opcode = NodeBase::OPCODE_OF_FLOAT64_TO_STRING;

pub const ADD_EXPRESSION_OP_CHECKED_NUMBER_OR_ODDBALL_TO_HOLEY_FLOAT64: Opcode =
    NodeBase::OPCODE_OF_CHECKED_NUMBER_OR_ODDBALL_TO_HOLEY_FLOAT64;

pub const ADD_EXPRESSION_OP_ASSERT_ESCAPE_ANALYSIS_ELIDED: Opcode = NodeBase::OPCODE_OF_ASSERT_ESCAPE_ANALYSIS_ELIDED;

pub const ADD_EXPRESSION_OP_CHECKED_FLOAT64_TO_SMI_SIZED_INT32: Opcode =
    NodeBase::OPCODE_OF_CHECKED_FLOAT64_TO_SMI_SIZED_INT32;

pub const ADD_EXPRESSION_OP_TAGGED_COUNT_LEADING_ZEROS: Opcode = NodeBase::OPCODE_OF_TAGGED_COUNT_LEADING_ZEROS;

pub const ADD_EXPRESSION_OP_CHECK_HOLEY_FLOAT64_IS_SMI: Opcode = NodeBase::OPCODE_OF_CHECK_HOLEY_FLOAT64_IS_SMI;

pub const ADD_EXPRESSION_OP_CHECKED_INT_PTR_TO_INT32: Opcode = NodeBase::OPCODE_OF_CHECKED_INT_PTR_TO_INT32;

pub const ADD_EXPRESSION_OP_CHANGE_FLOAT64_TO_HOLEY_FLOAT64: Opcode =
    NodeBase::OPCODE_OF_CHANGE_FLOAT64_TO_HOLEY_FLOAT64;

pub const ADD_EXPRESSION_OP_CHECKED_HOLEY_FLOAT64_TO_INT32: Opcode = NodeBase::OPCODE_OF_CHECKED_HOLEY_FLOAT64_TO_INT32;

pub const ADD_EXPRESSION_OP_INT32_SHIFT_RIGHT_LOGICAL: Opcode = NodeBase::OPCODE_OF_INT32_SHIFT_RIGHT_LOGICAL;

pub const ADD_EXPRESSION_OP_CHECK_UINT32_IS_SMI: Opcode = NodeBase::OPCODE_OF_CHECK_UINT32_IS_SMI;

pub const ADD_EXPRESSION_OP_CHANGE_UINT32_TO_FLOAT64: Opcode = NodeBase::OPCODE_OF_CHANGE_UINT32_TO_FLOAT64;

pub const ADD_EXPRESSION_OP_INT32_TO_STRING: Opcode = NodeBase::OPCODE_OF_INT32_TO_STRING;

pub const ADD_EXPRESSION_OP_CHECKED_INT32_TO_UINT32: Opcode = NodeBase::OPCODE_OF_CHECKED_INT32_TO_UINT32;

pub const ADD_EXPRESSION_OP_DEAD: Opcode = NodeBase::OPCODE_OF_DEAD;

pub const ADD_EXPRESSION_OP_ASSERT_RANGE_FLOAT64: Opcode = NodeBase::OPCODE_OF_ASSERT_RANGE_FLOAT64;

pub const ADD_EXPRESSION_OP_FLOAT64_TO_SILENCED_FLOAT64: Opcode = NodeBase::OPCODE_OF_FLOAT64_TO_SILENCED_FLOAT64;

pub const ADD_EXPRESSION_OP_REST_LENGTH: Opcode = NodeBase::OPCODE_OF_REST_LENGTH;

pub const ADD_EXPRESSION_OP_UNSAFE_FLOAT64_TO_INT32: Opcode = NodeBase::OPCODE_OF_UNSAFE_FLOAT64_TO_INT32;

pub const ADD_EXPRESSION_OP_LOAD_FLOAT64: Opcode = NodeBase::OPCODE_OF_LOAD_FLOAT64;

pub const ADD_EXPRESSION_OP_CHECKED_SMI_TAG_INT32: Opcode = NodeBase::OPCODE_OF_CHECKED_SMI_TAG_INT32;

pub const ADD_EXPRESSION_OP_LOAD_TAGGED_FIELD_BY_FIELD_INDEX: Opcode =
    NodeBase::OPCODE_OF_LOAD_TAGGED_FIELD_BY_FIELD_INDEX;

pub const ADD_EXPRESSION_OP_INT32_ABS_WITH_OVERFLOW: Opcode = NodeBase::OPCODE_OF_INT32_ABS_WITH_OVERFLOW;

pub const ADD_EXPRESSION_OP_CHECKED_SMI_TAG_INT_PTR: Opcode = NodeBase::OPCODE_OF_CHECKED_SMI_TAG_INT_PTR;

pub const ADD_EXPRESSION_OP_BIGINT_NEGATE: Opcode = NodeBase::OPCODE_OF_BIGINT_NEGATE;

pub const ADD_EXPRESSION_OP_INT32_ADD_WITH_OVERFLOW: Opcode = NodeBase::OPCODE_OF_INT32_ADD_WITH_OVERFLOW;

pub const ADD_EXPRESSION_OP_FLOAT64_COUNT_LEADING_ZEROS: Opcode = NodeBase::OPCODE_OF_FLOAT64_COUNT_LEADING_ZEROS;

pub const ADD_EXPRESSION_OP_FLOAT64_ADD: Opcode = NodeBase::OPCODE_OF_FLOAT64_ADD;

pub const ADD_EXPRESSION_OP_TRUNCATE_UNSAFE_NUMBER_OR_ODDBALL_TO_INT32: Opcode =
    NodeBase::OPCODE_OF_TRUNCATE_UNSAFE_NUMBER_OR_ODDBALL_TO_INT32;

pub const ADD_EXPRESSION_OP_LOAD_TYPED_ARRAY_LENGTH: Opcode = NodeBase::OPCODE_OF_LOAD_TYPED_ARRAY_LENGTH;

pub const ADD_EXPRESSION_OP_CHECK_FLOAT64_SAME_VALUE: Opcode = NodeBase::OPCODE_OF_CHECK_FLOAT64_SAME_VALUE;

pub const ADD_EXPRESSION_OP_MAP_PROTOTYPE_GET_INT32_KEY: Opcode = NodeBase::OPCODE_OF_MAP_PROTOTYPE_GET_INT32_KEY;

pub const ADD_EXPRESSION_OP_UNSAFE_INT32_TO_UINT32: Opcode = NodeBase::OPCODE_OF_UNSAFE_INT32_TO_UINT32;

pub const ADD_EXPRESSION_OP_CHECK_JS_RECEIVER_OR_NULL_OR_UNDEFINED: Opcode =
    NodeBase::OPCODE_OF_CHECK_JS_RECEIVER_OR_NULL_OR_UNDEFINED;

pub const ADD_EXPRESSION_OP_FLOAT64_IEEE754_BINARY: Opcode = NodeBase::OPCODE_OF_FLOAT64_IEEE754_BINARY;

pub const ADD_EXPRESSION_OP_ASSERT_PEELED: Opcode = NodeBase::OPCODE_OF_ASSERT_PEELED;

pub const ADD_EXPRESSION_OP_FLOAT64_MODULUS: Opcode = NodeBase::OPCODE_OF_FLOAT64_MODULUS;

pub const ADD_EXPRESSION_OP_INT32_SHIFT_RIGHT: Opcode = NodeBase::OPCODE_OF_INT32_SHIFT_RIGHT;

pub const ADD_EXPRESSION_OP_TEST_TYPE_OF: Opcode = NodeBase::OPCODE_OF_TEST_TYPE_OF;

pub const ADD_EXPRESSION_OP_GET_CONTINUATION_PRESERVED_EMBEDDER_DATA: Opcode =
    NodeBase::OPCODE_OF_GET_CONTINUATION_PRESERVED_EMBEDDER_DATA;

pub const ADD_EXPRESSION_OP_INT32_DIVIDE_WITH_OVERFLOW: Opcode = NodeBase::OPCODE_OF_INT32_DIVIDE_WITH_OVERFLOW;

pub const ADD_EXPRESSION_OP_CHECK_SMI: Opcode = NodeBase::OPCODE_OF_CHECK_SMI;

pub const ADD_EXPRESSION_OP_INT32_TO_UINT8_CLAMPED: Opcode = NodeBase::OPCODE_OF_INT32_TO_UINT8_CLAMPED;

pub const ADD_EXPRESSION_OP_BUILTIN_STRING_FROM_CHAR_CODE: Opcode = NodeBase::OPCODE_OF_BUILTIN_STRING_FROM_CHAR_CODE;

pub const ADD_EXPRESSION_OP_CHECKED_INT_PTR_TO_UINT32: Opcode = NodeBase::OPCODE_OF_CHECKED_INT_PTR_TO_UINT32;

pub const ADD_EXPRESSION_OP_LOGICAL_NOT: Opcode = NodeBase::OPCODE_OF_LOGICAL_NOT;

pub const ADD_EXPRESSION_OP_ARGUMENTS_LENGTH: Opcode = NodeBase::OPCODE_OF_ARGUMENTS_LENGTH;

pub const ADD_EXPRESSION_OP_CHECK_INT32_IS_SMI: Opcode = NodeBase::OPCODE_OF_CHECK_INT32_IS_SMI;

pub const ADD_EXPRESSION_OP_LOAD_DOUBLE_DATA_VIEW_ELEMENT: Opcode = NodeBase::OPCODE_OF_LOAD_DOUBLE_DATA_VIEW_ELEMENT;

pub const ADD_EXPRESSION_OP_FLOAT64_NEGATE: Opcode = NodeBase::OPCODE_OF_FLOAT64_NEGATE;

pub const ADD_EXPRESSION_OP_FLOAT64_MAX: Opcode = NodeBase::OPCODE_OF_FLOAT64_MAX;

pub const ADD_EXPRESSION_OP_INT32_DECREMENT_WITH_OVERFLOW: Opcode = NodeBase::OPCODE_OF_INT32_DECREMENT_WITH_OVERFLOW;

pub const ADD_EXPRESSION_OP_CHECKED_SMI_TAG_HOLEY_FLOAT64: Opcode = NodeBase::OPCODE_OF_CHECKED_SMI_TAG_HOLEY_FLOAT64;

pub const ADD_EXPRESSION_OP_CHECK_VALUE_EQUALS_STRING: Opcode = NodeBase::OPCODE_OF_CHECK_VALUE_EQUALS_STRING;

pub const ADD_EXPRESSION_OP_THROW_IF_NOT_SUPER_CONSTRUCTOR: Opcode = NodeBase::OPCODE_OF_THROW_IF_NOT_SUPER_CONSTRUCTOR;

pub const ADD_EXPRESSION_OP_CHECK_FLOAT64_IS_SMI: Opcode = NodeBase::OPCODE_OF_CHECK_FLOAT64_IS_SMI;

pub const ADD_EXPRESSION_OP_CHANGE_INT32_TO_HOLEY_FLOAT64: Opcode = NodeBase::OPCODE_OF_CHANGE_INT32_TO_HOLEY_FLOAT64;

pub const ADD_EXPRESSION_OP_INT32_INCREMENT: Opcode = NodeBase::OPCODE_OF_INT32_INCREMENT;

pub const ADD_EXPRESSION_OP_CHECK_STRING: Opcode = NodeBase::OPCODE_OF_CHECK_STRING;

impl KnownNodeAspects {
    #[inline]
    pub unsafe fn mark_possible_side_effect_call_builtin(
        this: *mut Self,
        node: *mut CallBuiltin,
        broker: *mut JSHeapBroker,
        is_tracing_enabled: bool,
    ) {
        // Don't do anything for nodes without side effects.
        Self::increment_effect_epoch(this);
        KnaMapValueNode::clear(&raw mut (*this).loaded_tagged_keyed_properties);
        if !Self::builtin_invalidates_kna(CallBuiltin::builtin(node)) {
            return;
        }
        // Don't change known node aspects for simple field stores. The only
        // relevant side effect on these is writes to objects which invalidate
        // loaded properties and context slots, and we invalidate these already as
        // part of emitting the store.
        Self::clear_unstable_node_aspects(this, is_tracing_enabled);
    }

    #[inline]
    pub unsafe fn mark_possible_side_effect_ensure_writable_fast_elements(
        this: *mut Self,
        node: *mut EnsureWritableFastElements,
        broker: *mut JSHeapBroker,
        is_tracing_enabled: bool,
    ) {
        // Don't do anything for nodes without side effects.
        Self::increment_effect_epoch(this);
        KnaMapValueNode::clear(&raw mut (*this).loaded_tagged_keyed_properties);
        if Self::clear_loaded_properties_for_key(this, PropertyKey::elements()) {
            if V8_FLAGS.trace_maglev_kna.to_bool() && is_tracing_enabled {
                print_str(cout.p(), c"  * Removing non-constant cached [Elements]".as_ptr());
            }
        }
    }

    #[inline]
    pub unsafe fn mark_possible_side_effect_maybe_grow_fast_elements(
        this: *mut Self,
        node: *mut MaybeGrowFastElements,
        broker: *mut JSHeapBroker,
        is_tracing_enabled: bool,
    ) {
        // Don't do anything for nodes without side effects.
        Self::increment_effect_epoch(this);
        KnaMapValueNode::clear(&raw mut (*this).loaded_tagged_keyed_properties);
        if Self::clear_loaded_properties_for_key(this, PropertyKey::new(JSHeapBroker::length_string(broker).base.base))
        {
            if V8_FLAGS.trace_maglev_kna.to_bool() && is_tracing_enabled {
                print_str(cout.p(), c"  * Removing non-constant cached \"length\" property".as_ptr());
            }
        }
        if Self::clear_loaded_properties_for_key(this, PropertyKey::elements()) {
            if V8_FLAGS.trace_maglev_kna.to_bool() && is_tracing_enabled {
                print_str(cout.p(), c"  * Removing non-constant cached [Elements]".as_ptr());
            }
        }
    }

    #[inline]
    pub unsafe fn mark_possible_side_effect_store_map(
        this: *mut Self,
        node: *mut StoreMap,
        broker: *mut JSHeapBroker,
        is_tracing_enabled: bool,
    ) {
        // Don't do anything for nodes without side effects.
        Self::increment_effect_epoch(this);
        KnaMapValueNode::clear(&raw mut (*this).loaded_tagged_keyed_properties);
        Self::clear_unstable_node_aspects_for_store_map(this, node, is_tracing_enabled);
    }
}

impl KnownMapsMerger<ConstVector<MapRef>> {
    #[inline]
    pub unsafe fn intersect_with_known_node_aspects_vector(
        this: *mut Self,
        object: *mut ValueNode,
        known_node_aspects: *const KnownNodeAspects,
    ) {
        let node_info = KnownNodeAspects::try_get_info_for(known_node_aspects, object);
        let type_: NodeType = if !node_info.is_null() { NodeInfo::type_(node_info) } else { node_type::UNKNOWN };
        // KnownMapsMerger is for avoiding map checks that we've already done, so
        // only consider non-stale maps here.
        if !node_info.is_null() && NodeInfo::possible_maps_are_known(node_info) && !NodeInfo::maps_are_stale(node_info)
        {
            // TODO(v8:7700): Make intersection non-quadratic.
            let range = NodeInfo::possible_maps(node_info);
            let mut begin = ZoneCompactSet::<MapRef>::begin(range);
            let end = ZoneCompactSet::<MapRef>::end(range);
            while begin.ne(end) {
                let possible_map = begin.deref();
                if find_map_ref(
                    (*(*this).requested_maps).begin(),
                    (*(*this).requested_maps).end(),
                    &raw const possible_map,
                ) != (*(*this).requested_maps).end()
                {
                    // No need to add dependencies, we already have them for all known
                    // possible maps.
                    // Filter maps which are impossible given this objects type. Since we
                    // want to prove that an object with map `map` is not an instance of
                    // `type`, we cannot use `static_type_for_map`, as it only provides an
                    // approximation. This filtering is done to avoid creating
                    // non-sensical types later (e.g. if we think only a non-string map
                    // is possible, after a string check).
                    if is_instance_of_node_type(possible_map, type_, (*this).broker)
                        || (MapRef::is_heap_number_map(&raw const possible_map)
                            && node_type_can_be(type_, node_type::SMI))
                    {
                        Self::insert_map(this, possible_map);
                    }
                } else {
                    (*this).known_maps_are_subset_of_requested_maps = false;
                }
                ZoneCompactSetConstIterator::inc(&raw mut begin);
            }
            if (*this).intersect_set.is_empty() {
                // TODO(marja): Refactor to return false here explicitly.
                (*this).node_type = empty_node_type();
            }
        } else {
            // A missing entry here means the universal set, i.e., we don't know
            // anything about the possible maps of the object. Intersect with the
            // universal set, which means just insert all requested maps.
            (*this).known_maps_are_subset_of_requested_maps = false;
            (*this).existing_known_maps_found = false;
            for map in rt::values((*(*this).requested_maps).begin(), (*(*this).requested_maps).end()) {
                Self::insert_map(this, map);
            }
        }
    }

    #[inline]
    pub unsafe fn emit_check_with_migration(this: *const Self) -> bool { (*this).emit_check_with_migration }

    #[inline]
    pub unsafe fn requested_maps_admit_smis(this: *const Self) -> bool {
        any_of_map_ref((*(*this).requested_maps).begin(), (*(*this).requested_maps).end(), |map: MapRef| {
            MapRef::is_heap_number_map(&raw const map)
        })
    }
}

impl KnownMapsMerger<ZoneCompactSet<MapRef>> {
    #[inline]
    pub unsafe fn intersect_with_known_node_aspects_zone_compact_set(
        this: *mut Self,
        object: *mut ValueNode,
        known_node_aspects: *const KnownNodeAspects,
    ) {
        let node_info = KnownNodeAspects::try_get_info_for(known_node_aspects, object);
        let type_: NodeType = if !node_info.is_null() { NodeInfo::type_(node_info) } else { node_type::UNKNOWN };
        // KnownMapsMerger is for avoiding map checks that we've already done, so
        // only consider non-stale maps here.
        if !node_info.is_null() && NodeInfo::possible_maps_are_known(node_info) && !NodeInfo::maps_are_stale(node_info)
        {
            // TODO(v8:7700): Make intersection non-quadratic.
            let range = NodeInfo::possible_maps(node_info);
            let mut begin = ZoneCompactSet::<MapRef>::begin(range);
            let end = ZoneCompactSet::<MapRef>::end(range);
            while begin.ne(end) {
                let possible_map = begin.deref();
                if find_const_iterator(
                    ZoneCompactSet::<MapRef>::begin((*this).requested_maps),
                    ZoneCompactSet::<MapRef>::end((*this).requested_maps),
                    &raw const possible_map,
                )
                .ne(ZoneCompactSet::<MapRef>::end((*this).requested_maps))
                {
                    // No need to add dependencies, we already have them for all known
                    // possible maps.
                    // Filter maps which are impossible given this objects type. Since we
                    // want to prove that an object with map `map` is not an instance of
                    // `type`, we cannot use `static_type_for_map`, as it only provides an
                    // approximation. This filtering is done to avoid creating
                    // non-sensical types later (e.g. if we think only a non-string map
                    // is possible, after a string check).
                    if is_instance_of_node_type(possible_map, type_, (*this).broker)
                        || (MapRef::is_heap_number_map(&raw const possible_map)
                            && node_type_can_be(type_, node_type::SMI))
                    {
                        Self::insert_map(this, possible_map);
                    }
                } else {
                    (*this).known_maps_are_subset_of_requested_maps = false;
                }
                ZoneCompactSetConstIterator::inc(&raw mut begin);
            }
            if (*this).intersect_set.is_empty() {
                // TODO(marja): Refactor to return false here explicitly.
                (*this).node_type = empty_node_type();
            }
        } else {
            // A missing entry here means the universal set, i.e., we don't know
            // anything about the possible maps of the object. Intersect with the
            // universal set, which means just insert all requested maps.
            (*this).known_maps_are_subset_of_requested_maps = false;
            (*this).existing_known_maps_found = false;
            let mut begin = ZoneCompactSet::<MapRef>::begin((*this).requested_maps);
            let end = ZoneCompactSet::<MapRef>::end((*this).requested_maps);
            while begin.ne(end) {
                let map = begin.deref();
                Self::insert_map(this, map);
                ZoneCompactSetConstIterator::inc(&raw mut begin);
            }
        }
    }

    #[inline]
    pub unsafe fn requested_maps_admit_smis(this: *const Self) -> bool {
        any_of_const_iterator(
            ZoneCompactSet::<MapRef>::begin((*this).requested_maps),
            ZoneCompactSet::<MapRef>::end((*this).requested_maps),
            |map: MapRef| MapRef::is_heap_number_map(&raw const map),
        )
    }
}

/// Destructively merges the right map into the left map, such that the left
/// map is mutated to become the result. Values that are in both maps are
/// passed to `merge` to be merged with each other -- the LHS here is expected
/// to be mutated. Entries only in the left map are passed to `keep_lhs_only`,
/// which may also mutate the value and decides whether the entry survives;
/// entries only in the right map are dropped. Both functors see keys in
/// ascending order.
pub unsafe fn destructively_merge(
    lhs_map: *mut KnaMap<TupleValueNode, *mut ValueNode, 8, 9>,
    rhs_map: *const KnaMap<TupleValueNode, *mut ValueNode, 8, 9>,
    merge: *mut DefaultMergeFunc,
    keep_lhs_only: *mut NeverKeepLhsOnly,
) {
    KnaMap::<TupleValueNode, *mut ValueNode, 8, 9>::destructively_merge_with_i32(
        lhs_map,
        rhs_map,
        merge,
        keep_lhs_only,
    );
}

/// Destructively intersects the right map into the left map, such that the
/// left map is mutated to become the result of the intersection. Values that
/// are in both maps are passed to the merging function to be merged with each
/// other -- again, the LHS here is expected to be mutated.
pub unsafe fn destructively_intersect(
    lhs_map: *mut KnaMap<TupleValueNode, *mut ValueNode, 8, 9>,
    rhs_map: *const KnaMap<TupleValueNode, *mut ValueNode, 8, 9>,
    func: *mut DefaultMergeFunc,
) {
    destructively_merge(lhs_map, rhs_map, func, &mut rt::zeroed!(NeverKeepLhsOnly));
}

impl IgnoreListCursor<TupleValueNode> {
    #[inline]
    pub unsafe fn contains(this: *mut Self, key: *const TupleValueNode) -> bool {
        while ne_tree_const_iterator::<TupleValueNode, __tree_node<TupleValueNode, TupleValueNode>>(
            (*this).it,
            SetValueNodeTuple::end((*this).set as *const SetValueNodeTuple),
        ) && lt_strong_ordering_2(
            cmp_value_node(
                __tree_const_iterator::<TupleValueNode, *mut __tree_node<TupleValueNode, TupleValueNode>>::deref::<
                    TupleValueNode,
                >(&raw const (*this).it),
                key,
            ),
            CmpUnspecifiedParam { _empty: 0 },
        ) {
            __tree_const_iterator::<TupleValueNode, *mut __tree_node<TupleValueNode, TupleValueNode>>::inc(
                &raw mut (*this).it,
            );
        }
        ne_tree_const_iterator::<TupleValueNode, __tree_node<TupleValueNode, TupleValueNode>>(
            (*this).it,
            SetValueNodeTuple::end((*this).set as *const SetValueNodeTuple),
        ) && eq_i32(
            __tree_const_iterator::<TupleValueNode, *mut __tree_node<TupleValueNode, TupleValueNode>>::deref::<
                TupleValueNode,
            >(&raw const (*this).it),
            key,
        )
    }
}

impl IgnoreListCursor<PropertyKey> {
    #[inline]
    pub unsafe fn contains(this: *mut Self, key: *const PropertyKey) -> bool {
        while ne_tree_const_iterator::<PropertyKey, __tree_node<PropertyKey, PropertyKey>>(
            (*this).it,
            SetPropertyKey::end((*this).set as *const SetPropertyKey),
        ) && (*__tree_const_iterator::<PropertyKey, *mut __tree_node<PropertyKey, PropertyKey>>::deref::<
            PropertyKey,
        >(&raw const (*this).it))
        .lt(*key)
        {
            __tree_const_iterator::<PropertyKey, *mut __tree_node<PropertyKey, PropertyKey>>::inc(&raw mut (*this).it);
        }
        ne_tree_const_iterator::<PropertyKey, __tree_node<PropertyKey, PropertyKey>>(
            (*this).it,
            SetPropertyKey::end((*this).set as *const SetPropertyKey),
        ) && (*__tree_const_iterator::<PropertyKey, *mut __tree_node<PropertyKey, PropertyKey>>::deref::<PropertyKey>(
            &raw const (*this).it,
        ))
        .eq(*key)
    }
}

impl IgnoreListCursor<*mut ValueNode> {
    #[inline]
    pub unsafe fn contains(this: *mut Self, key: *const *mut ValueNode) -> bool {
        while ne_tree_const_iterator::<*mut ValueNode, __tree_node<*mut ValueNode, *mut ValueNode>>(
            (*this).it,
            SetValueNodeZoneAllocator::end((*this).set as *const SetValueNodeZoneAllocator),
        ) && *__tree_const_iterator::<*mut ValueNode, *mut __tree_node<*mut ValueNode, *mut ValueNode>>::deref::<
            *mut ValueNode,
        >(&raw const (*this).it)
            < *key
        {
            __tree_const_iterator::<*mut ValueNode, *mut __tree_node<*mut ValueNode, *mut ValueNode>>::inc(
                &raw mut (*this).it,
            );
        }
        ne_tree_const_iterator::<*mut ValueNode, __tree_node<*mut ValueNode, *mut ValueNode>>(
            (*this).it,
            SetValueNodeZoneAllocator::end((*this).set as *const SetValueNodeZoneAllocator),
        ) && *__tree_const_iterator::<*mut ValueNode, *mut __tree_node<*mut ValueNode, *mut ValueNode>>::deref::<
            *mut ValueNode,
        >(&raw const (*this).it)
            == *key
    }

    #[inline]
    pub unsafe fn reset(this: *mut Self) {
        (*this).it = SetValueNodeZoneAllocator::begin((*this).set as *const SetValueNodeZoneAllocator);
    }
}

// LINT.ThenChange(:is_compatible_with_loop_header)

/// Takes two ordered maps and ensures that every element in `as` is
///  * also present in `bs` and
///  * `Compare(a, b)` holds for each value.
pub unsafe fn aspect_includes_property_key(
    as_: *const KnaMapPropertyKey,
    bs: *const KnaMapPropertyKey,
    compare: *const IsCompatibleWithLoopHeaderClosure,
    is_empty: MaybeEmptyAspectIncludesClosure,
) -> bool {
    KnaMapPropertyKey::includes(as_, bs, compare, is_empty)
}

pub unsafe fn aspect_includes_value_node(
    as_: *const KnaMap<*mut ValueNode, *mut ValueNode, 8, 9>,
    bs: *const KnaMap<*mut ValueNode, *mut ValueNode, 8, 9>,
    compare: Option<unsafe fn(*mut ValueNode, *mut ValueNode) -> bool>,
) -> bool {
    KnaMap::<*mut ValueNode, *mut ValueNode, 8, 9>::includes(as_, bs, compare)
}

/// Same as above but allows `as` to contain empty collections as values, which
/// do not need to be present in `bs`.
pub unsafe fn maybe_empty_aspect_includes(
    as_: *const KnaMapPropertyKey,
    bs: *const KnaMapPropertyKey,
    compare: *const IsCompatibleWithLoopHeaderClosure,
) -> bool {
    aspect_includes_property_key(as_, bs, compare, MaybeEmptyAspectIncludesClosure { _empty: 0 })
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MaybeEmptyAspectIncludesClosure {
    pub _empty: u8,
}

impl MaybeEmptyAspectIncludesClosure {
    #[inline]
    pub unsafe fn call(this: *const Self, x: *const KnaMap<*mut ValueNode, *mut ValueNode, 8, 9>) -> bool {
        KnaMap::<*mut ValueNode, *mut ValueNode, 8, 9>::empty(x)
    }
}

pub unsafe fn maybe_null_aspect_includes(
    as_: *const KnaMap<TupleValueNode, *mut ValueNode, 8, 9>,
    bs: *const KnaMap<TupleValueNode, *mut ValueNode, 8, 9>,
    compare: Option<unsafe fn(*mut ValueNode, *mut ValueNode) -> bool>,
) -> bool {
    aspect_includes::<TupleValueNode, *mut ValueNode, *mut ValueNode, MaybeNullAspectIncludesClosure>(
        as_,
        bs,
        compare,
        MaybeNullAspectIncludesClosure { _empty: 0 },
    )
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MaybeNullAspectIncludesClosure {
    pub _empty: u8,
}

impl MaybeNullAspectIncludesClosure {
    #[inline]
    pub unsafe fn call(this: *const Self, x: *mut ValueNode) -> bool { x.is_null() }
}

impl KnownNodeAspectsMergeForLoopClosure_8 {
    #[inline]
    pub unsafe fn call(this: *const Self, key: TupleValueNode, l: *mut ValueNode, r: *mut ValueNode) -> bool {
        l == r || KnownNodeAspectsMergeForLoopClosure_7::call((*this).same_load, l, r)
    }
}

impl KnownNodeAspectsMergeForLoopClosure_9 {
    #[inline]
    pub unsafe fn call(this: *const Self, key: TupleValueNode, l: *mut ValueNode, r: *mut ValueNode) -> bool {
        l == r
            || (KnownNodeAspectsMergeForLoopClosure_13::call((*this).context_slot_invariant, &raw const key)
                && KnownNodeAspectsMergeForLoopClosure_7::call((*this).same_load, l, r))
    }
}

impl KnownNodeAspects {
    pub unsafe fn remap_property_and_context_nodes_no_remap_values(
        this: *mut Self,
        remap: *mut UnwrapIdentitiesAndPhisInKeysClosure,
    ) {
        let remap_loaded_properties = move |map: *mut KnaMapPropertyKey| {
            KnaMapPropertyKey::mutate_values_closure(
                map,
                move |_: PropertyKey, objects: *mut KnaMap<*mut ValueNode, *mut ValueNode, 8, 9>| {
                    KnaMap::<*mut ValueNode, *mut ValueNode, 8, 9>::remap_keys::<UnwrapIdentitiesAndPhisInKeysClosure>(
                        objects, remap,
                    );
                },
            );
        };
        remap_loaded_properties(&raw mut (*this).loaded_properties);
        remap_loaded_properties(&raw mut (*this).loaded_constant_properties);
        KnaMapValueNode::remap_keys(
            &raw mut (*this).loaded_tagged_keyed_properties,
            move |key: pair<*mut ValueNode, *mut ValueNode>| {
                make_pair::<*mut ValueNode, *mut ValueNode>(
                    UnwrapIdentitiesAndPhisInKeysClosure::call(remap, key.first),
                    UnwrapIdentitiesAndPhisInKeysClosure::call(remap, key.second),
                )
            },
        );
        let remap_context_slots = move |m: *mut KnaMap<TupleValueNode, *mut ValueNode, 8, 9>| {
            KnaMap::<TupleValueNode, *mut ValueNode, 8, 9>::remap_keys(m, move |key: *const TupleValueNode| {
                TupleValueNode::new(
                    UnwrapIdentitiesAndPhisInKeysClosure::call(remap, *get_copy_value_node_0(key)),
                    *get_copy_value_node_1(key),
                )
            });
        };
        remap_context_slots(&raw mut (*this).loaded_context_constants);
        remap_context_slots(&raw mut (*this).loaded_context_slots);
    }

    pub unsafe fn remap_property_and_context_nodes_remap_values(
        this: *mut Self,
        remap: *mut RemapLoopHeaderPhisClosure,
    ) {
        let mut remap_value = RemapPropertyAndContextNodesClosure { remap };
        let remap_loaded_properties = {
            let remap_value = &raw mut remap_value;
            move |map: *mut KnaMapPropertyKey| {
                KnaMapPropertyKey::mutate_values_closure(
                    map,
                    move |_: PropertyKey, objects: *mut KnaMap<*mut ValueNode, *mut ValueNode, 8, 9>| {
                        KnaMap::<*mut ValueNode, *mut ValueNode, 8, 9>::remap_keys::<RemapLoopHeaderPhisClosure>(
                            objects, remap,
                        );
                        KnaMap::<*mut ValueNode, *mut ValueNode, 8, 9>::mutate_values::<
                            RemapPropertyAndContextNodesClosure,
                        >(objects, remap_value);
                    },
                );
            }
        };
        remap_loaded_properties(&raw mut (*this).loaded_properties);
        remap_loaded_properties(&raw mut (*this).loaded_constant_properties);
        KnaMapValueNode::remap_keys(
            &raw mut (*this).loaded_tagged_keyed_properties,
            move |key: pair<*mut ValueNode, *mut ValueNode>| {
                make_pair::<*mut ValueNode, *mut ValueNode>(
                    RemapLoopHeaderPhisClosure::call(remap, key.first),
                    RemapLoopHeaderPhisClosure::call(remap, key.second),
                )
            },
        );
        KnaMapValueNode::mutate_values::<RemapPropertyAndContextNodesClosure>(
            &raw mut (*this).loaded_tagged_keyed_properties,
            &raw mut remap_value,
        );
        let remap_value = &raw mut remap_value;
        let remap_context_slots = move |m: *mut KnaMap<TupleValueNode, *mut ValueNode, 8, 9>| {
            KnaMap::<TupleValueNode, *mut ValueNode, 8, 9>::remap_keys(m, move |key: *const TupleValueNode| {
                TupleValueNode::new(
                    RemapLoopHeaderPhisClosure::call(remap, *get_copy_value_node_0(key)),
                    *get_copy_value_node_1(key),
                )
            });
            KnaMap::<TupleValueNode, *mut ValueNode, 8, 9>::mutate_values::<RemapPropertyAndContextNodesClosure>(
                m,
                remap_value,
            );
        };
        remap_context_slots(&raw mut (*this).loaded_context_constants);
        remap_context_slots(&raw mut (*this).loaded_context_slots);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RemapPropertyAndContextNodesClosure {
    pub remap: *mut RemapLoopHeaderPhisClosure,
}

impl IsCompatibleWithLoopHeaderClosure {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        a: *const KnaMap<*mut ValueNode, *mut ValueNode, 8, 9>,
        b: *const KnaMap<*mut ValueNode, *mut ValueNode, 8, 9>,
    ) -> bool {
        aspect_includes_value_node(a, b, Some(same_value))
    }
}
